//! Redesenha uma imagem HD na grade nativa. Baseado em "Pixelated Image Abstraction"
//! (Gerstner et al., 2012): um superpixel por pixel final (m = 45, suavização laplaciana de
//! 40%), paleta otimizada junto e saturação ×1,1. Acréscimos nossos: cor do superpixel
//! ponderada pelo detalhe (linhas finas sobrevivem), curva de contraste, variação de matiz
//! nas rampas, limpeza de clusters por energia de Potts e contorno seletivo.

use pf_core::color::{cielab, cielab_to_rgb, dist_lab, hue_diff, oklab, oklch, oklch_to_rgb, srgb_to_linear, linear_to_srgb};
use pf_core::{Dither, Palette, Rect, Rgba, Sprite};
use rayon::prelude::*;

const M: f32 = 45.0;
const LAPLACE: f32 = 0.40;

/// Reduz por média em luz linear até a resolução de trabalho.
pub fn shrink(im: &Rgba, nw: usize, nh: usize) -> Rgba {
    if nw >= im.w || nh >= im.h {
        return im.clone();
    }
    let mut o = Rgba::new(nw, nh);
    o.px.par_chunks_mut(nw).enumerate().for_each(|(y, row)| {
        let (y0, y1) = (y * im.h / nh, ((y + 1) * im.h / nh).max(y * im.h / nh + 1));
        for (x, o) in row.iter_mut().enumerate() {
            let (x0, x1) = (x * im.w / nw, ((x + 1) * im.w / nw).max(x * im.w / nw + 1));
            let (mut s, mut a, mut n) = ([0.0f32; 3], 0.0, 0.0);
            for yy in y0..y1 {
                for xx in x0..x1 {
                    let p = im.at(xx, yy);
                    for k in 0..3 {
                        s[k] += srgb_to_linear(p[k]);
                    }
                    a += p[3] as f32;
                    n += 1.0;
                }
            }
            *o = [linear_to_srgb(s[0] / n), linear_to_srgb(s[1] / n), linear_to_srgb(s[2] / n), (a / n) as u8];
        }
    });
    o
}

/// Filtro de orientação rolante (Zhang et al., 2014): apaga estruturas menores que `sigma`
/// pixels (gravações, trama, ruído) e devolve nítidas as bordas grandes. É a "simplificação"
/// que um artista faz antes de desenhar em baixa resolução.
///
/// `valid` limita as amostras ao miolo do personagem (a luz do fundo não vaza na borda).
/// Na cor (não na luz), pixels vivos pesam mais: ouro gravado em aço continua ouro.
pub fn simplify(im: &Rgba, valid: Option<&[bool]>, sigma: f32, range: f32, iters: usize) -> Rgba {
    let (w, h) = (im.w, im.h);
    let lab: Vec<[f32; 3]> = im.px.par_iter().map(|p| oklab([p[0], p[1], p[2]])).collect();
    let viv: Vec<f32> = lab.iter().map(|l| (0.012 + (l[1] * l[1] + l[2] * l[2]).sqrt()).powf(1.3)).collect();
    let r = (sigma * 2.0).ceil() as i32;
    let step = (r / 5).max(1); // subamostra a janela: ~11x11 amostras bastam
    let off: Vec<(i32, i32, f32)> = (-r..=r)
        .step_by(step as usize)
        .flat_map(|dy| (-r..=r).step_by(step as usize).map(move |dx| (dx, dy)))
        .map(|(dx, dy)| (dx, dy, (-((dx * dx + dy * dy) as f32) / (2.0 * sigma * sigma)).exp()))
        .collect();
    let mut guide: Option<Vec<[f32; 3]>> = None; // a 1ª passada é um borrão gaussiano puro
    for _ in 0..=iters {
        let g = &guide;
        let next = (0..w * h)
            .into_par_iter()
            .map(|i| {
                let (x, y) = ((i % w) as i32, (i / w) as i32);
                let (mut a, mut q, mut qc) = ([0.0f32; 3], 0.0f32, 0.0f32);
                for &(dx, dy, ws) in &off {
                    let (u, v) = (x + dx, y + dy);
                    if u < 0 || v < 0 || u >= w as i32 || v >= h as i32 {
                        continue;
                    }
                    let j = v as usize * w + u as usize;
                    if valid.is_some_and(|m| !m[j]) {
                        continue;
                    }
                    let wr = g.as_ref().map_or(1.0, |g| { let d = dist_lab(g[i], g[j]); (-(d * d) / (2.0 * range * range)).exp() });
                    let k = ws * wr;
                    a[0] += lab[j][0] * k;
                    a[1] += lab[j][1] * k * viv[j];
                    a[2] += lab[j][2] * k * viv[j];
                    q += k;
                    qc += k * viv[j];
                }
                if q <= 1e-9 { lab[i] } else { [a[0] / q, a[1] / qc, a[2] / qc] }
            })
            .collect();
        guide = Some(next);
    }
    let g = guide.unwrap();
    Rgba { w, h, px: g.iter().zip(&im.px).map(|(&l, p)| { let c = pf_core::color::oklab_to_rgb(l); [c[0], c[1], c[2], p[3]] }).collect() }
}

/// Rosto na grade final: centro, raio e quanto preservar as feições (0 a 1).
#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub k: f32,
}
impl Face {
    pub fn dentro(&self, x: f32, y: f32) -> bool {
        (x - self.x).powi(2) + (y - self.y).powi(2) <= self.r * self.r
    }
    fn celula(f: Option<&Face>, i: usize, w: usize) -> f32 {
        f.map_or(0.0, |f| if f.dentro((i % w) as f32 + 0.5, (i / w) as f32 + 0.5) { f.k } else { 0.0 })
    }
}

/// Diferença de cor a partir da qual um detalhe pequeno do rosto fica (boca, narina, brilho do olho).
const TRACO: f32 = 0.06;

/// Realça as fronteiras entre volumes (sulcos entre placas, dobras) na grade final.
pub fn crisp(c: &mut Cells, amount: f32, face: Option<&Face>) {
    let src = c.lab.clone();
    for i in 0..c.w * c.h {
        let Some(p) = src[i] else { continue };
        let (x, y) = ((i % c.w) as i32, (i / c.w) as i32);
        let (mut s, mut n) = (0.0, 0.0);
        for dy in -2..=2 {
            for dx in -2..=2 {
                let (u, v) = (x + dx, y + dy);
                if u >= 0 && v >= 0 && u < c.w as i32 && v < c.h as i32 {
                    if let Some(q) = src[v as usize * c.w + u as usize] {
                        s += q[0];
                        n += 1.0;
                    }
                }
            }
        }
        let a = amount * (1.0 + 1.2 * Face::celula(face, i, c.w));
        let l = (p[0] + a * (p[0] - s / n)).clamp(0.03, 0.99);
        c.lab[i] = Some([l, p[1], p[2]]);
    }
}

/// Dobras e volumes que a imagem só insinua: em área lisa, a diferença entre o pixel e a média do
/// mesmo material em volta é ampliada até render um tom próprio. Desenho e render 3D costumam ser
/// lisos; foto já tem contraste local de sobra, e ali o realce só traria ruído, então não age.
pub fn relevo(c: &mut Cells) {
    let r = (c.h as i32 / 18).clamp(3, 9);
    let (w, h) = (c.w as i32, c.h as i32);
    let src = &c.lab;
    // Média e desvio da luz em volta, contando só o mesmo material: sem isso, a borda entre duas
    // roupas ganharia um halo.
    let perto: Vec<Option<(f32, f32)>> = (0..src.len())
        .into_par_iter()
        .map(|i| {
            let p = src[i]?;
            let (x, y) = (i as i32 % w, i as i32 / w);
            let (mut s, mut s2, mut n) = (0.0f32, 0.0f32, 0.0f32);
            for v in (y - r).max(0)..=(y + r).min(h - 1) {
                for u in (x - r).max(0)..=(x + r).min(w - 1) {
                    if (u - x).pow(2) + (v - y).pow(2) > r * r {
                        continue;
                    }
                    if let Some(q) = src[(v * w + u) as usize].filter(|q| dist_lab(*q, p) < 0.11) {
                        s += q[0];
                        s2 += q[0] * q[0];
                        n += 1.0;
                    }
                }
            }
            Some((s / n, (s2 / n - (s / n).powi(2)).max(0.0).sqrt()))
        })
        .collect();
    let mut d: Vec<f32> = perto.iter().flatten().map(|v| v.1).collect();
    if d.is_empty() {
        return;
    }
    d.sort_by(f32::total_cmp);
    // Medido: personagem 3D renderizado 0,020; fotos de armadura 0,048 e 0,054.
    let forca = 3.0 * ((0.045 - d[d.len() / 2]) / 0.020).clamp(0.0, 1.0);
    for (v, m) in c.lab.iter_mut().zip(&perto) {
        if let (Some(v), Some((media, desvio))) = (v, m) {
            let g = forca * ((0.050 - desvio) / 0.030).clamp(0.0, 1.0);
            v[0] = (v[0] + (g * (v[0] - media)).clamp(-0.07, 0.07)).clamp(0.03, 0.99);
        }
    }
}

/// Funde manchas menores que `min` pixels na cor vizinha mais próxima, salvo contraste alto.
pub fn merge_small(s: &mut Sprite, pal: &Palette, min: u32, keep: f32, face: Option<&Face>) {
    for _ in 0..3 {
        let (lab, size) = s.clusters(false);
        let mut votes: std::collections::HashMap<(u32, u8), u32> = Default::default();
        for y in 0..s.h as i32 {
            for x in 0..s.w as i32 {
                let l = lab[y as usize * s.w + x as usize];
                if s.get(x, y) == 0 || size[l as usize] >= min {
                    continue;
                }
                for &(dx, dy) in &pf_core::N4 {
                    let v = s.get(x + dx, y + dy);
                    if v != 0 && v != s.get(x, y) {
                        *votes.entry((l, v)).or_default() += 1;
                    }
                }
            }
        }
        let mut to: std::collections::HashMap<u32, (f32, u8)> = Default::default();
        let mut keys: Vec<_> = votes.into_iter().collect();
        keys.sort_unstable();
        let mut col = vec![0u8; size.len()];
        let mut fica = vec![0.0f32; size.len()];
        for (i, &l) in lab.iter().enumerate() {
            col[l as usize] = s.px[i];
            fica[l as usize] = fica[l as usize].max(Face::celula(face, i, s.w));
        }
        for ((l, v), n) in keys {
            let d = dist_lab(oklab(pal.rgb(v)), oklab(pal.rgb(col[l as usize])));
            if d < keep + (TRACO - keep) * fica[l as usize] {
                let sc = d - 0.012 * n as f32;
                let e = to.entry(l).or_insert((sc, v));
                if sc < e.0 {
                    *e = (sc, v);
                }
            }
        }
        if to.is_empty() {
            break;
        }
        for i in 0..s.px.len() {
            if let Some(&(_, v)) = to.get(&lab[i]) {
                s.px[i] = v;
            }
        }
    }
}

pub struct Cells {
    pub w: usize,
    pub h: usize,
    /// Cor Oklab de cada pixel final (None = transparente).
    pub lab: Vec<Option<[f32; 3]>>,
    /// Variação local (0 = área lisa), usada para decidir onde o dithering cabe.
    pub rough: Vec<f32>,
}

/// Superpixels: cada pixel final "procura" a região da imagem que melhor o representa.
/// `detail` 0 = média simples; ~0,85 = linhas finas e brilhos dominam a célula.
pub fn superpixels(im: &Rgba, on: Option<&[bool]>, r: Rect, w: usize, h: usize, detail: f32, face: Option<&Face>) -> Cells {
    let (rw, rh) = (r.w() as f32, r.h() as f32);
    let (sx, sy) = (rw / w as f32, rh / h as f32);
    let s = (sx * sy).sqrt();
    let (iw, ih) = (r.w() as usize, r.h() as usize);
    let lab: Vec<[f32; 3]> = (0..iw * ih).into_par_iter().map(|i| cielab(im.rgb(i % iw + r.x0 as usize, i / iw + r.y0 as usize))).collect();
    let act: Vec<bool> = (0..iw * ih).map(|i| on.is_none_or(|m| m[(i / iw + r.y0 as usize) * im.w + i % iw + r.x0 as usize])).collect();
    let n = w * h;
    let home: Vec<[f32; 2]> = (0..n).map(|k| [((k % w) as f32 + 0.5) * sx, ((k / w) as f32 + 0.5) * sy]).collect();
    // A silhueta vem da cobertura da célula original, não do superpixel (que se desloca).
    let cover: Vec<f32> = (0..n)
        .into_par_iter()
        .map(|k| {
            let (x0, y0) = (((k % w) as f32 * sx) as usize, ((k / w) as f32 * sy) as usize);
            let (x1, y1) = (((((k % w) + 1) as f32 * sx).ceil() as usize).min(iw), ((((k / w) + 1) as f32 * sy).ceil() as usize).min(ih));
            let mut c = 0;
            for y in y0..y1 {
                c += act[y * iw + x0..y * iw + x1].iter().filter(|&&a| a).count();
            }
            c as f32 / ((x1 - x0) * (y1 - y0)).max(1) as f32
        })
        .collect();
    let live: Vec<bool> = cover.iter().map(|&c| c >= 0.5).collect();
    let mut pos = home.clone();
    let mut col: Vec<[f32; 3]> = (0..n).map(|k| lab[(home[k][1] as usize).min(ih - 1) * iw + (home[k][0] as usize).min(iw - 1)]).collect();
    let mut own = vec![u32::MAX; iw * ih];
    for it in 0..8 {
        // Cada pixel escolhe entre os superpixels próximos da sua célula de origem.
        own = (0..iw * ih)
            .into_par_iter()
            .map(|i| {
                if !act[i] {
                    return u32::MAX;
                }
                let (x, y) = ((i % iw) as f32 + 0.5, (i / iw) as f32 + 0.5);
                let (cx, cy) = ((x / sx) as i32, (y / sy) as i32);
                let mut b = (f32::MAX, u32::MAX);
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let (gx, gy) = (cx + dx, cy + dy);
                        if gx < 0 || gy < 0 || gx >= w as i32 || gy >= h as i32 {
                            continue;
                        }
                        let k = gy as usize * w + gx as usize;
                        if !live[k] {
                            continue;
                        }
                        let dp = ((x - pos[k][0]).powi(2) + (y - pos[k][1]).powi(2)).sqrt();
                        let d = dist_lab(lab[i], col[k]) + M / s * dp;
                        if d < b.0 {
                            b = (d, k as u32);
                        }
                    }
                }
                b.1
            })
            .collect();
        let mut acc = vec![([0.0f32; 3], [0.0f32; 2], 0.0f32); n];
        for i in 0..iw * ih {
            if own[i] != u32::MAX {
                let a = &mut acc[own[i] as usize];
                for c in 0..3 {
                    a.0[c] += lab[i][c];
                }
                a.1[0] += (i % iw) as f32 + 0.5;
                a.1[1] += (i / iw) as f32 + 0.5;
                a.2 += 1.0;
            }
        }
        for k in 0..n {
            if acc[k].2 > 0.0 {
                let q = acc[k].2;
                col[k] = [acc[k].0[0] / q, acc[k].0[1] / q, acc[k].0[2] / q];
                pos[k] = [acc[k].1[0] / q, acc[k].1[1] / q];
            }
        }
        if it < 7 {
            // Suavização laplaciana mantém a vizinhança em grade (evita distorção de feições).
            let old = pos.clone();
            for k in 0..n {
                if !live[k] {
                    continue;
                }
                let (x, y) = (k % w, k / w);
                let (mut a, mut q) = ([0.0, 0.0], 0.0);
                for (ok, j) in [(x > 0, k.wrapping_sub(1)), (x + 1 < w, k + 1), (y > 0, k.wrapping_sub(w)), (y + 1 < h, k + w)] {
                    if ok && live[j] {
                        a[0] += old[j][0] - home[j][0];
                        a[1] += old[j][1] - home[j][1];
                        q += 1.0;
                    }
                }
                if q > 0.0 {
                    for c in 0..2 {
                        let target = home[k][c] + a[c] / q;
                        pos[k][c] = old[k][c] + (target - old[k][c]) * LAPLACE;
                    }
                }
            }
        }
    }
    // Cor final ponderada pelo detalhe: quem destoa da média da célula pesa mais (linhas, brilhos).
    let mut acc = vec![([0.0f32; 3], 0.0f32, 0.0f32, 0.0f32); n];
    for i in 0..iw * ih {
        if own[i] != u32::MAX {
            let k = own[i] as usize;
            let d = dist_lab(lab[i], col[k]);
            let wt = (d + 2.0).powf(detail + 0.7 * Face::celula(face, k, w));
            let a = &mut acc[k];
            for c in 0..3 {
                a.0[c] += lab[i][c] * wt;
            }
            a.1 += wt;
            a.2 += d;
            a.3 += 1.0;
        }
    }
    let mut out = Cells { w, h, lab: vec![None; n], rough: vec![0.0; n] };
    for k in 0..n {
        if live[k] {
            let a = &acc[k];
            let c = if a.1 > 0.0 { [a.0[0] / a.1, a.0[1] / a.1, a.0[2] / a.1] } else { col[k] };
            out.lab[k] = Some(oklab(cielab_to_rgb(c)));
            out.rough[k] = if a.3 > 0.0 { a.2 / a.3 / 100.0 } else { 0.0 };
        }
    }
    out
}

/// Abre o contraste: pixel art precisa usar a faixa inteira de valores.
/// `piso`: roupa escura que ocupa boa parte do personagem não desce até o preto. Ela precisa
/// ficar acima do contorno e ter degraus livres para a sombra.
pub fn contrast(c: &mut Cells, lo: f32, hi: f32, mix: f32, piso: bool) {
    let mut l: Vec<f32> = c.lab.iter().flatten().map(|v| v[0]).collect();
    if l.len() < 8 {
        return;
    }
    l.sort_by(f32::total_cmp);
    let (a, b) = (l[l.len() / 100], l[l.len() * 99 / 100]);
    if b - a < 0.02 {
        return;
    }
    let escuro = l.iter().filter(|&&v| v < 0.42).count() as f32 / l.len() as f32;
    let peso = if piso { ((escuro - 0.15) / 0.20).clamp(0.0, 1.0) } else { 0.0 };
    for v in c.lab.iter_mut().flatten() {
        let t = ((v[0] - a) / (b - a)).clamp(0.0, 1.0);
        let t = t + (t * t * (3.0 - 2.0 * t) - t) * 0.5; // S suave
        let k = v[0] + (lo + t * (hi - lo) - v[0]) * mix;
        let k = k + (v[0].min(0.36) - k).max(0.0) * peso;
        let g = (k / v[0].max(0.05)).clamp(0.7, 1.35);
        *v = [k, v[1] * g, v[2] * g];
    }
}

/// Reaviva cores lavadas: sprites usam croma alto em poucas áreas. O ganho sai do croma do
/// próprio assunto (percentil 92) e age mais em quem já tem alguma cor que em cinzas.
pub fn vivid(c: &mut Cells, amount: f32) {
    let mut ch: Vec<f32> = c.lab.iter().flatten().map(|v| v[1].hypot(v[2])).collect();
    if ch.len() < 8 {
        return;
    }
    ch.sort_by(f32::total_cmp);
    let p = ch[ch.len() * 92 / 100].max(0.004);
    let g = 1.0 + amount * ((0.115 / p).clamp(1.0, 3.2) - 1.0);
    if g < 1.02 {
        return;
    }
    let med = ch[ch.len() / 2];
    for v in c.lab.iter_mut().flatten() {
        let k = v[1].hypot(v[2]);
        let t = (k / (med + p) * 2.0).clamp(0.35, 1.0);
        let q = 1.0 + (g - 1.0) * t;
        v[1] *= q;
        v[2] *= q;
    }
}

/// Quanto a cor rara pesa a mais: 0 = todo pixel vale igual, 1 = toda cor vale igual.
const COR_RARA: f32 = 0.32;

/// k-médias em Oklab com sementes distantes: cores pequenas mas marcantes ganham lugar.
pub fn build_palette(c: &Cells, k: usize, saturation: f32, face: Option<&Face>) -> Vec<[f32; 3]> {
    let (px, no_rosto): (Vec<[f32; 3]>, Vec<bool>) = c.lab.iter().enumerate().filter_map(|(i, v)| Some(((*v)?, Face::celula(face, i, c.w) > 0.5))).unzip();
    if px.is_empty() {
        return vec![];
    }
    // Cor que ocupa pouca área pesa mais por pixel do que a que ocupa muita: sem isso, o céu leva a
    // paleta inteira e o telhado vermelho vira marrom. A ideia é do PAPify (apêndice C).
    let caixa = |p: &[f32; 3]| [(p[0] * 10.0).floor() as i32, (p[1] * 25.0).floor() as i32, (p[2] * 25.0).floor() as i32];
    let mut vizinhas: std::collections::HashMap<[i32; 3], f32> = Default::default();
    px.iter().for_each(|p| *vizinhas.entry(caixa(p)).or_default() += 1.0);
    // O rosto é pequeno e decide a leitura: suas cores contam mais.
    let peso: Vec<f32> = px.iter().zip(&no_rosto).map(|(p, &r)| vizinhas[&caixa(p)].powf(-COR_RARA) * if r { 2.0 } else { 1.0 }).collect();
    // Croma pesa mais que luz para que o vermelho do cinto não vire marrom.
    let wd = |a: [f32; 3], b: [f32; 3]| ((a[0] - b[0]).powi(2) + 2.2 * ((a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2))).sqrt();
    let mean = (0..3).map(|j| px.iter().map(|p| p[j]).sum::<f32>() / px.len() as f32).collect::<Vec<_>>();
    let mut cen = vec![*px.iter().min_by(|a, b| wd(**a, [mean[0], mean[1], mean[2]]).total_cmp(&wd(**b, [mean[0], mean[1], mean[2]]))).unwrap()];
    let mut near: Vec<f32> = px.iter().map(|&p| wd(p, cen[0])).collect();
    while cen.len() < k {
        // Semente: maior soma de erro local (distância ao quadrado somada numa vizinhança de cor).
        let mut b = (0.0, 0);
        for i in (0..px.len()).step_by((px.len() / 500).max(1)) {
            let s: f32 = px.iter().zip(&near).zip(&peso).step_by((px.len() / 1500).max(1)).filter(|((p, _), _)| wd(**p, px[i]) < 0.06).map(|((_, d), k)| d * d * k).sum::<f32>() * near[i];
            if s > b.0 {
                b = (s, i);
            }
        }
        if b.0 <= 1e-7 {
            break;
        }
        let c = px[b.1];
        cen.push(c);
        for (d, &p) in near.iter_mut().zip(&px) {
            *d = d.min(wd(p, c));
        }
        if cen.len() % 4 == 0 || cen.len() == k {
            for _ in 0..if cen.len() == k { 16 } else { 3 } {
                let mut acc = vec![([0.0f32; 3], 0.0f32); cen.len()];
                for (&p, &k) in px.iter().zip(&peso) {
                    let j = (0..cen.len()).min_by(|&a, &b| wd(p, cen[a]).total_cmp(&wd(p, cen[b]))).unwrap();
                    for q in 0..3 {
                        acc[j].0[q] += p[q] * k;
                    }
                    acc[j].1 += k;
                }
                for (c, a) in cen.iter_mut().zip(&acc) {
                    if a.1 > 0.0 {
                        *c = [a.0[0] / a.1, a.0[1] / a.1, a.0[2] / a.1];
                    }
                }
            }
            for (d, &p) in near.iter_mut().zip(&px) {
                *d = cen.iter().map(|&c| wd(p, c)).fold(f32::MAX, f32::min);
            }
        }
    }
    // Cores quase iguais desperdiçam paleta.
    let mut out: Vec<[f32; 3]> = vec![];
    for c in cen {
        if out.iter().all(|&o| dist_lab(o, c) > 0.022) {
            out.push(c);
        }
    }
    for c in &mut out {
        c[1] *= saturation;
        c[2] *= saturation;
    }
    out.sort_by(|a, b| a[0].total_cmp(&b[0]));
    out
}

/// Sombra puxa para o azul-violeta e luz para o amarelo, em vez de só escurecer.
pub fn hue_shift(cols: &[[f32; 3]], amount: f32) -> Vec<[u8; 3]> {
    cols.iter()
        .map(|&c| {
            let rgb = pf_core::color::oklab_to_rgb(c);
            let [l, ch, h] = oklch(rgb);
            let (target, k) = if l < 0.5 { (285.0, ((0.5 - l) / 0.5).powf(1.2)) } else { (95.0, ((l - 0.5) / 0.5).powf(1.4) * 0.6) };
            let d = hue_diff(h, target).clamp(-70.0, 70.0) * k * amount;
            // Sombra neutra ganha um pouco de croma frio: preto puro mata o volume.
            let c2 = if l < 0.4 { ch.max(0.022 * amount * k * 2.0) } else { ch };
            let h2 = if ch < 0.02 && l < 0.5 { 285.0 } else { h + d };
            oklch_to_rgb(l, c2, h2)
        })
        .collect()
}

/// Diferença máxima entre as duas cores do pontilhado: acima disso a malha aparece mais que o tom.
const PAR_MAX: f32 = 0.15;
/// Quantos dos 25 pixels em volta precisam alternar as mesmas duas cores para a malha valer.
const MALHA_MIN: i32 = 16;

/// Atribui índices minimizando erro de cor + custo de fronteira (Potts), o que forma clusters
/// limpos; em áreas lisas, opcionalmente alterna duas cores da paleta (dithering ordenado). Devolve
/// também onde ficou a malha do pontilhado, que a limpeza não pode tocar.
pub fn assign(c: &Cells, src: &[[f32; 3]], dither: Dither, beta: f32) -> (Sprite, Vec<bool>) {
    let (w, h) = (c.w, c.h);
    let mut s = Sprite::new(w, h);
    let k = src.len();
    if k == 0 {
        return (s, vec![false; w * h]);
    }
    let cost = |p: [f32; 3], i: usize| ((p[0] - src[i][0]).powi(2) + 1.8 * ((p[1] - src[i][1]).powi(2) + (p[2] - src[i][2]).powi(2))).sqrt();
    let mut two = vec![false; w * h]; // pixels resolvidos por dithering ficam fora da suavização
    let mut par = vec![(0u8, 0u8); w * h]; // as duas cores que o pixel alterna, a mais próxima na frente
    for i in 0..w * h {
        let Some(p) = c.lab[i] else { continue };
        let a = (0..k).min_by(|&a, &b| cost(p, a).total_cmp(&cost(p, b))).unwrap();
        s.px[i] = a as u8 + 1;
        if dither != Dither::Nenhum && c.rough[i] < 0.035 {
            // Melhor parceira: a que, misturada com `a`, mais se aproxima da cor pedida.
            let mut b = (cost(p, a) * 0.8, None);
            for j in 0..k {
                let d = [src[j][0] - src[a][0], src[j][1] - src[a][1], src[j][2] - src[a][2]];
                let l2 = d.iter().map(|v| v * v).sum::<f32>();
                if j == a || l2 > PAR_MAX * PAR_MAX {
                    continue; // contraste alto entre as duas cores vira ruído
                }
                let t = ((0..3).map(|q| (p[q] - src[a][q]) * d[q]).sum::<f32>() / l2).clamp(0.0, 1.0);
                let m = [src[a][0] + d[0] * t, src[a][1] + d[1] * t, src[a][2] + d[2] * t];
                let e = dist_lab(p, m) + l2.sqrt() * 0.08;
                if t > 0.12 && e < b.0 {
                    b = (e, Some((j, t)));
                }
            }
            if let Some((j, t)) = b.1 {
                let (lo, hi, t) = if src[a][0] <= src[j][0] { (a, j, t) } else { (j, a, 1.0 - t) };
                s.px[i] = if dither.pick(t, (i % w) as i32, (i / w) as i32) { hi } else { lo } as u8 + 1;
                two[i] = true;
                par[i] = (a as u8 + 1, j as u8 + 1);
            }
        }
    }
    // Pontilhado serve a degradê largo. Em mancha pequena ele não forma malha e lê como sujeira.
    let igual = |p: (u8, u8), q: (u8, u8)| p == q || (p.1, p.0) == q;
    let soltos: Vec<usize> = (0..w * h)
        .filter(|&i| two[i])
        .filter(|&i| {
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            let perto = (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (x + dx, y + dy))).filter(|&(u, v)| u >= 0 && v >= 0 && u < w as i32 && v < h as i32);
            let (mut n, mut m) = (0, 0);
            for (u, v) in perto {
                let k = v as usize * w + u as usize;
                n += 1;
                m += (two[k] && igual(par[k], par[i])) as i32;
            }
            m * 25 < n * MALHA_MIN
        })
        .collect();
    for i in soltos {
        two[i] = false;
        s.px[i] = par[i].0;
    }
    for _ in 0..5 {
        for parity in 0..2 {
            let cur = s.clone();
            for i in 0..w * h {
                let (x, y) = (i % w, i / w);
                if (x + y) % 2 != parity || two[i] {
                    continue;
                }
                let Some(p) = c.lab[i] else { continue };
                let mut nb = [(0u8, 0.0f32); 8];
                let mut n = 0;
                for (q, &(dx, dy)) in pf_core::N8.iter().enumerate() {
                    let v = cur.get(x as i32 + dx, y as i32 + dy);
                    if v != 0 {
                        let j = (y as i32 + dy) as usize * w + (x as i32 + dx) as usize;
                        let sim = c.lab[j].map_or(0.0, |o| (-dist_lab(o, p) / 0.07).exp());
                        nb[n] = (v, sim * if matches!(q, 1 | 3 | 4 | 6) { 1.0 } else { 0.55 });
                        n += 1;
                    }
                }
                let en = |v: u8| cost(p, v as usize - 1) + beta * nb[..n].iter().filter(|b| b.0 != v).map(|b| b.1).sum::<f32>();
                let mut b = (en(cur.px[i]), cur.px[i]);
                for q in 0..n {
                    let e = en(nb[q].0);
                    if e < b.0 - 1e-6 {
                        b = (e, nb[q].0);
                    }
                }
                s.px[i] = b.1;
            }
        }
    }
    // Ponto de dithering que ficou sozinho, onde a malha acabou, lê como sujeira: vira a cor
    // vizinha mais parecida com a da imagem.
    for _ in 0..2 {
        let cur = s.clone();
        for i in 0..w * h {
            if !two[i] {
                continue;
            }
            let Some(p) = c.lab[i] else { continue };
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            let nb: Vec<u8> = pf_core::N8.iter().map(|&(dx, dy)| cur.get(x + dx, y + dy)).filter(|&v| v != 0).collect();
            if !nb.contains(&cur.px[i]) {
                if let Some(v) = nb.into_iter().min_by(|&a, &b| cost(p, a as usize - 1).total_cmp(&cost(p, b as usize - 1))) {
                    s.px[i] = v;
                    two[i] = false;
                }
            }
        }
    }
    (s, two)
}

/// Remove pixels órfãos (sem vizinho da mesma cor), trocando pela cor mais próxima ao redor.
/// `keep`: contraste a partir do qual o órfão é detalhe proposital (brilho, olho). `malha`: pixels do
/// pontilhado, que ficam como estão.
pub fn despeckle(s: &mut Sprite, pal: &Palette, keep: f32, face: Option<&Face>, malha: &[bool]) -> usize {
    let mut n = 0;
    let cur = s.clone();
    for y in 0..s.h as i32 {
        for x in 0..s.w as i32 {
            let v = cur.get(x, y);
            if v == 0 || malha[y as usize * s.w + x as usize] {
                continue;
            }
            let nb: Vec<u8> = pf_core::N8.iter().map(|&(dx, dy)| cur.get(x + dx, y + dy)).filter(|&q| q != 0).collect();
            if nb.is_empty() || nb.contains(&v) {
                continue;
            }
            let l = oklab(pal.rgb(v));
            let b = nb.iter().copied().min_by(|&a, &b| dist_lab(oklab(pal.rgb(a)), l).total_cmp(&dist_lab(oklab(pal.rgb(b)), l))).unwrap();
            if dist_lab(oklab(pal.rgb(b)), l) < keep + (TRACO - keep) * Face::celula(face, y as usize * s.w + x as usize, s.w) {
                s.set(x, y, b);
                n += 1;
            }
        }
    }
    n
}

/// Acerta a silhueta: tira saliências e tampa entalhes de 1 pixel, que leem como serrilhado.
pub fn smooth_edge(s: &mut Sprite) {
    for _ in 0..2 {
        let cur = s.clone();
        for y in 0..s.h as i32 {
            for x in 0..s.w as i32 {
                let n4: Vec<u8> = pf_core::N4.iter().map(|&(dx, dy)| cur.get(x + dx, y + dy)).collect();
                let on = n4.iter().filter(|&&v| v != 0).count();
                let n8 = pf_core::N8.iter().filter(|&&(dx, dy)| cur.opaque(x + dx, y + dy)).count();
                if cur.opaque(x, y) && on <= 1 && n8 <= 3 {
                    s.set(x, y, 0);
                } else if !cur.opaque(x, y) && on >= 3 {
                    s.set(x, y, *n4.iter().find(|&&v| v != 0).unwrap());
                }
            }
        }
    }
}

/// Contorno seletivo: a borda desce na rampa da própria cor; do lado da luz desce menos.
pub fn selective_outline(s: &mut Sprite, pal: &Palette, light: [f32; 2]) {
    let cur = s.clone();
    for y in 0..s.h as i32 {
        for x in 0..s.w as i32 {
            let v = cur.get(x, y);
            if v == 0 {
                continue;
            }
            let (mut nx, mut ny, mut edge) = (0.0, 0.0, false);
            for &(dx, dy) in &pf_core::N8 {
                if !cur.opaque(x + dx, y + dy) {
                    nx += dx as f32;
                    ny += dy as f32;
                    edge |= dx == 0 || dy == 0;
                }
            }
            if !edge {
                continue;
            }
            let l = (nx * nx + ny * ny).sqrt().max(1e-3);
            let lit = (nx * light[0] + ny * light[1]) / l;
            let steps = if lit > 0.55 { 1 } else if lit > -0.2 { 2 } else { 4 };
            s.set(x, y, pal.shift(v, None, -steps));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn celulas(l: &[f32]) -> Cells {
        Cells { w: l.len(), h: 1, lab: l.iter().map(|&v| Some([v, 0.0, -0.03])).collect(), rough: vec![0.0; l.len()] }
    }

    #[test]
    fn roupa_escura_nao_vira_preto() {
        // Metade do personagem é azul-marinho; o resto, cabelo e pele claros.
        let l: Vec<f32> = (0..200).map(|i| if i < 100 { 0.30 + (i % 10) as f32 * 0.005 } else { 0.70 + (i % 20) as f32 * 0.01 }).collect();
        let (mut com, mut sem) = (celulas(&l), celulas(&l));
        contrast(&mut com, 0.14, 0.92, 0.75, true);
        contrast(&mut sem, 0.14, 0.92, 0.75, false);
        let min = |c: &Cells| c.lab.iter().flatten().map(|v| v[0]).fold(1.0f32, f32::min);
        assert!(min(&com) >= 0.299 && min(&sem) < 0.22, "{} {}", min(&com), min(&sem));
        // Poucos pixels escuros (olho, vinco) continuam livres para escurecer.
        let l: Vec<f32> = (0..200).map(|i| if i < 10 { 0.30 } else { 0.50 + (i % 40) as f32 * 0.01 }).collect();
        let mut c = celulas(&l);
        contrast(&mut c, 0.14, 0.92, 0.75, true);
        assert!(min(&c) < 0.24, "{}", min(&c));
    }

    #[test]
    fn relevo_amplia_area_lisa_e_poupa_foto() {
        // Onda suave: render de tecido. Textura sorteada: grão e gravura de foto.
        let faz = |tom: &dyn Fn(usize) -> f32| Cells { w: 40, h: 72, lab: (0..40 * 72).map(|i| Some([0.45 + tom(i), 0.0, -0.05])).collect(), rough: vec![0.0; 40 * 72] };
        let vao = |c: &Cells| { let v: Vec<f32> = c.lab.iter().flatten().map(|v| v[0]).collect(); v.iter().cloned().fold(0.0, f32::max) - v.iter().cloned().fold(1.0, f32::min) };
        let (mut liso, mut foto) = (faz(&|i| 0.012 * ((i % 40) as f32 * 0.5).sin()), faz(&|i| ((i * 7919 + i / 40 * 104_729) % 1000) as f32 / 1000.0 * 0.2 - 0.1));
        let (a, b) = (vao(&liso), vao(&foto));
        relevo(&mut liso);
        relevo(&mut foto);
        assert!(vao(&liso) > a * 2.0, "{} de {a}", vao(&liso));
        assert!((vao(&foto) - b).abs() < 1e-4, "{} de {b}", vao(&foto));
    }

    #[test]
    fn cor_pequena_e_marcante_ganha_lugar_na_paleta() {
        // Céu em degradê e pedra escura de muitos tons; na pedra, uma porta vermelha de 24 pixels (0,5%).
        let (w, h) = (80usize, 60usize);
        let vermelho = [0.36, 0.10, 0.06];
        let lab = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                let (t, g) = (y as f32 / h as f32, ((i * 7919 + y * 104_729) % 100) as f32 / 100.0);
                Some(match (x, y) {
                    (40..=45, 46..=49) => vermelho,
                    _ if y < 36 => [0.45 + 0.75 * t, -0.03 + 0.16 * t, -0.10 + 0.36 * t],
                    _ => [0.16 + 0.26 * g, 0.004 + 0.02 * g, 0.03 * g - 0.02],
                })
            })
            .collect();
        let c = Cells { w, h, lab, rough: vec![0.0; w * h] };
        let p = build_palette(&c, 8, 1.0, None);
        let longe = p.iter().map(|&q| dist_lab(q, vermelho)).fold(f32::MAX, f32::min);
        assert!(longe < 0.03, "o vermelho virou outra cor: {longe} em {p:?}");
    }

    #[test]
    fn pontilhado_so_em_area_larga_e_sem_pixel_solto_fora_dele() {
        // À esquerda, um degradê largo. À direita, manchas de 3x3 no tom do meio, que não formam malha.
        let (w, h) = (64usize, 40usize);
        let (a, b) = ([0.40f32, 0.0, -0.08], [0.52f32, 0.0, -0.08]);
        let tom = |t: f32| [a[0] + (b[0] - a[0]) * t, 0.0, -0.08];
        let lab = (0..w * h).map(|i| { let (x, y) = (i % w, i / w); Some(if x < 32 { tom(y as f32 / (h - 1) as f32) } else if x % 8 < 3 && y % 8 < 3 { tom(0.45) } else { a }) }).collect();
        let c = Cells { w, h, lab, rough: vec![0.0; w * h] };
        let (mut s, malha) = assign(&c, &[a, b], Dither::Xadrez, 0.007);
        let conta = |x0: usize, x1: usize| (0..w * h).filter(|&i| malha[i] && (x0..x1).contains(&(i % w))).count();
        assert!(conta(0, 32) > 200, "o degradê ficou sem pontilhado: {}", conta(0, 32));
        assert_eq!(conta(33, 64), 0);
        // A limpeza tira o solto e não encosta na malha.
        let pal = Palette::from_colors(&[[60, 80, 120], [100, 120, 165]]);
        s.set(50, 6, 2);
        let antes = s.clone();
        assert_eq!(despeckle(&mut s, &pal, 0.20, None, &malha), 1);
        assert_eq!(s.get(50, 6), 1);
        assert!((0..w * h).filter(|&i| malha[i]).all(|i| s.px[i] == antes.px[i]));
    }

    #[test]
    fn feicao_pequena_do_rosto_sobrevive_a_limpeza() {
        // Pele com uma boca de 2 pixels pouco mais escura: fora do rosto ela é ruído e some.
        let pal = Palette::from_colors(&[[214, 140, 122], [238, 186, 160]]);
        let mut s = Sprite::new(20, 20);
        s.px.fill(2);
        s.set(9, 12, 1);
        s.set(10, 12, 1);
        let f = Face { x: 10.0, y: 10.0, r: 8.0, k: 1.0 };
        let (mut com, mut sem) = (s.clone(), s.clone());
        merge_small(&mut com, &pal, 3, 0.20, Some(&f));
        merge_small(&mut sem, &pal, 3, 0.20, None);
        assert_eq!((com.get(9, 12), sem.get(9, 12)), (1, 2));
    }
}
