//! Detecta se a imagem é pixel art ampliada (mesmo com escala fracionária e reamostragem)
//! e recupera o sprite nativo: um pixel por célula, pela cor dominante, nunca pela média.

use pf_core::color::{dist_lab, oklab};
use pf_core::{Palette, Rgba, Sprite};
use rayon::prelude::*;

#[derive(Clone, Copy, Debug)]
pub struct Grid {
    /// Lado da célula em pixels do arquivo (fracionário).
    pub px: f32,
    pub py: f32,
    /// Posição da primeira fronteira de célula.
    pub ox: f32,
    pub oy: f32,
    /// 0..1: quanto as bordas da imagem caem na grade. Foto fica perto de 0.
    pub score: f32,
}

/// Energia de borda entre a coluna (linha) i-1 e i, com teto para um contorno forte não dominar.
fn energy(im: &Rgba, vertical: bool) -> Vec<f32> {
    let n = if vertical { im.w } else { im.h };
    let m = if vertical { im.h } else { im.w };
    (0..n)
        .into_par_iter()
        .map(|i| {
            if i == 0 {
                return 0.0;
            }
            let mut s = 0.0;
            for j in 0..m {
                let (a, b) = if vertical { (im.rgb(i, j), im.rgb(i - 1, j)) } else { (im.rgb(j, i), im.rgb(j, i - 1)) };
                let d: i32 = (0..3).map(|k| (a[k] as i32 - b[k] as i32).abs()).sum();
                if d > 12 {
                    s += d.min(140) as f32;
                }
            }
            s
        })
        .collect()
}

/// Componente de Fourier da energia no período `p`: (magnitude normalizada 0..1, fase).
fn comb(e: &[f32], total: f32, p: f32) -> (f32, f32) {
    let w = std::f32::consts::TAU / p;
    let (mut re, mut im) = (0.0f64, 0.0f64);
    for (i, &v) in e.iter().enumerate() {
        if v > 0.0 {
            let (s, c) = (w * i as f32).sin_cos();
            re += (v * c) as f64;
            im += (v * s) as f64;
        }
    }
    (((re * re + im * im).sqrt() as f32) / total.max(1e-6), (im as f32).atan2(re as f32))
}

pub fn detect(im: &Rgba) -> Grid {
    let (ex, ey) = (energy(im, true), energy(im, false));
    let (tx, ty) = (ex.iter().sum::<f32>(), ey.iter().sum::<f32>());
    let len = im.w.max(im.h) as f32;
    let mut ps = vec![];
    let mut p = 1.9f32;
    while p < (len / 8.0).min(64.0) {
        ps.push(p);
        p += (p * p / (8.0 * len)).max(2e-4);
    }
    let sc: Vec<f32> = ps.par_iter().map(|&p| (comb(&ex, tx, p).0 * comb(&ey, ty, p).0).sqrt()).collect();
    let max = sc.iter().cloned().fold(0.0, f32::max);
    // Um pente de período p também responde em p/2, p/3...: a fundamental é o maior período forte.
    let mut best = (0.0, 1.0f32);
    for i in 1..ps.len().saturating_sub(1) {
        if sc[i] >= 0.62 * max && sc[i] >= sc[i - 1] && sc[i] >= sc[i + 1] {
            if ps[i] > best.1 * 1.15 || sc[i] > best.0 {
                best = (sc[i], ps[i]);
            }
        }
    }
    // Refino independente por eixo (a imagem pode ter sido esticada de leve).
    let refine = |e: &[f32], t: f32, p0: f32| {
        let mut b = (0.0, p0, 0.0);
        for k in -160..=160 {
            let p = p0 * (1.0 + k as f32 * 1e-4);
            let (m, ph) = comb(e, t, p);
            if m > b.0 {
                b = (m, p, ph);
            }
        }
        let o = b.2 / std::f32::consts::TAU * b.1;
        (b.0, b.1, o.rem_euclid(b.1))
    };
    let (mx, px, ox) = refine(&ex, tx, best.1);
    let (my, py, oy) = refine(&ey, ty, best.1);
    Grid { px, py, ox, oy, score: (mx * my).sqrt() }
}

/// Cor da célula = amostra mais central (medoide) do miolo; ignora a borda, onde há mistura.
pub fn recover(im: &Rgba, g: &Grid) -> Rgba {
    let i0 = if g.ox > g.px * 0.5 { -1 } else { 0 };
    let j0 = if g.oy > g.py * 0.5 { -1 } else { 0 };
    let nw = (((im.w as f32 - g.ox) / g.px + 0.5).floor() as i32 - i0).max(1) as usize;
    let nh = (((im.h as f32 - g.oy) / g.py + 0.5).floor() as i32 - j0).max(1) as usize;
    let span = |o: f32, p: f32, k: i32, n: usize| -> (usize, usize) {
        let c = o + (k as f32 + 0.5) * p;
        let r = (p * 0.30).max(0.5);
        let a = (c - r).ceil().max(0.0) as usize;
        let b = ((c + r).floor() as i64).clamp(a as i64, n as i64 - 1) as usize;
        (a.min(n - 1), b.max(a.min(n - 1)))
    };
    let mut out = Rgba::new(nw, nh);
    out.px.par_chunks_mut(nw).enumerate().for_each(|(j, row)| {
        let (y0, y1) = span(g.oy, g.py, j as i32 + j0, im.h);
        for (i, o) in row.iter_mut().enumerate() {
            let (x0, x1) = span(g.ox, g.px, i as i32 + i0, im.w);
            let s: Vec<[u8; 4]> = (y0..=y1).flat_map(|y| (x0..=x1).map(move |x| (x, y))).map(|(x, y)| im.at(x, y)).collect();
            let mut b = (i64::MAX, s[0]);
            for a in &s {
                let t: i64 = s.iter().map(|c| (0..4).map(|k| (a[k] as i64 - c[k] as i64).abs()).sum::<i64>()).sum();
                if t < b.0 {
                    b = (t, *a);
                }
            }
            *o = b.1;
        }
    });
    out
}

/// Fecha a paleta de um sprite nativo: junta variações de compressão/reamostragem na cor mais
/// frequente. Cores raras que ficam entre duas principais são resto de mistura e são absorvidas.
pub fn flatten(im: &Rgba, tol: f32, max_colors: usize) -> (Sprite, Palette) {
    let mut count: std::collections::HashMap<[u8; 3], u32> = Default::default();
    for p in &im.px {
        if p[3] >= 128 {
            *count.entry([p[0], p[1], p[2]]).or_default() += 1;
        }
    }
    let mut cols: Vec<([u8; 3], u32)> = count.into_iter().collect();
    cols.sort_by_key(|&(c, n)| (std::cmp::Reverse(n), c));
    let mut cl: Vec<([u8; 3], [f32; 3], u32)> = vec![];
    for (c, n) in &cols {
        let l = oklab(*c);
        match cl.iter_mut().map(|k| (dist_lab(k.1, l), k)).min_by(|a, b| a.0.total_cmp(&b.0)) {
            Some((d, k)) if d < tol => k.2 += n,
            _ => cl.push((*c, l, *n)),
        }
    }
    let area: u32 = cl.iter().map(|c| c.2).sum();
    let rare = (area as f32 * 0.0006).max(3.0) as u32;
    let main: Vec<[f32; 3]> = cl.iter().filter(|c| c.2 >= rare).map(|c| c.1).collect();
    cl.retain(|c| {
        c.2 >= rare || {
            // Distância ao segmento entre pares de cores principais.
            !main.iter().enumerate().any(|(i, a)| main[i + 1..].iter().any(|b| seg_dist(c.1, *a, *b) < 0.035)) && c.2 >= 2
        }
    });
    cl.sort_by_key(|c| std::cmp::Reverse(c.2));
    cl.truncate(max_colors.min(255));
    // Índices em ordem de luminância facilitam a leitura do `dump`.
    cl.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
    let pal = Palette::from_colors(&cl.iter().map(|c| c.0).collect::<Vec<_>>());
    let mut cache: std::collections::HashMap<[u8; 3], u8> = Default::default();
    let px = im
        .px
        .iter()
        .map(|p| if p[3] < 128 { 0 } else { *cache.entry([p[0], p[1], p[2]]).or_insert_with(|| pal.nearest([p[0], p[1], p[2]])) })
        .collect();
    (Sprite { w: im.w, h: im.h, px }, pal)
}

fn seg_dist(p: [f32; 3], a: [f32; 3], b: [f32; 3]) -> f32 {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let l2 = ab.iter().map(|v| v * v).sum::<f32>().max(1e-9);
    let t = ((0..3).map(|k| (p[k] - a[k]) * ab[k]).sum::<f32>() / l2).clamp(0.0, 1.0);
    dist_lab(p, [a[0] + ab[0] * t, a[1] + ab[1] * t, a[2] + ab[2] * t])
}

/// Torna o fundo transparente: cor dominante da moldura, inclusive ilhas internas dela.
/// Também descarta sujeira presa à borda do arquivo (recorte de print, texto).
pub fn drop_background(s: &mut Sprite) -> Option<u8> {
    let mut n = [0u32; 256];
    let (w, h) = (s.w as i32, s.h as i32);
    for x in 0..w {
        n[s.get(x, 0) as usize] += 1;
        n[s.get(x, 1) as usize] += 1;
        n[s.get(x, h - 2) as usize] += 1;
    }
    for y in 0..h {
        n[s.get(0, y) as usize] += 1;
        n[s.get(w - 1, y) as usize] += 1;
    }
    let (bg, cnt) = n.iter().enumerate().max_by_key(|v| v.1).map(|(i, c)| (i as u8, *c))?;
    if bg == 0 || (cnt as f32) < 0.45 * n.iter().sum::<u32>() as f32 {
        return None;
    }
    let (lab, size) = s.clusters(false);
    let mut border = vec![false; size.len()];
    for y in 0..h {
        for x in 0..w {
            if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                border[lab[(y * w + x) as usize] as usize] = true;
            }
        }
    }
    for i in 0..s.px.len() {
        let l = lab[i] as usize;
        if s.px[i] == bg && (border[l] || size[l] >= 3) {
            s.px[i] = 0;
        }
    }
    let (il, is) = s.islands();
    let mut touch = vec![false; is.len()];
    let mut solid = vec![false; is.len()];
    for y in 0..h {
        for x in 0..w {
            let k = (y * w + x) as usize;
            solid[il[k] as usize] = s.px[k] != 0;
            if x == 0 || y == 0 || x == w - 1 || y >= h - 2 {
                touch[il[k] as usize] = true;
            }
        }
    }
    let big = (0..is.len()).filter(|&i| solid[i]).map(|i| is[i]).max().unwrap_or(0);
    for i in 0..s.px.len() {
        let l = il[i] as usize;
        if s.px[i] != 0 && touch[l] && is[l] < big / 4 {
            s.px[i] = 0;
        }
    }
    Some(bg)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sprite sintético ampliado por fator fracionário, com vizinho mais próximo.
    fn ampliado(k: f32) -> (Sprite, Palette, Rgba) {
        let pal = Palette::from_colors(&[[20, 18, 40], [90, 60, 140], [200, 120, 60], [250, 230, 160]]);
        let mut s = Sprite::new(40, 48);
        for y in 0..48i32 {
            for x in 0..40i32 {
                s.set(x, y, 1 + ((x * 7 + y * 13 + (x / 3) * (y / 5)) % 4) as u8);
            }
        }
        let (w, h) = ((40.0 * k) as usize, (48.0 * k) as usize);
        let mut im = Rgba::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let c = pal.rgb(s.get(((x as f32 + 0.5) / k) as i32, ((y as f32 + 0.5) / k) as i32));
                im.px[y * w + x] = [c[0], c[1], c[2], 255];
            }
        }
        (s, pal, im)
    }

    #[test]
    fn recupera_grade_inteira_e_fracionaria() {
        for k in [3.0, 4.0, 4.55, 7.3] {
            let (s, pal, im) = ampliado(k);
            let g = detect(&im);
            assert!((g.px - k).abs() < 0.04 && (g.py - k).abs() < 0.04, "k={k} achou {g:?}");
            assert!(g.score > 0.3, "k={k} {g:?}");
            let (r, q) = flatten(&recover(&im, &g), 0.03, 32);
            assert_eq!(q.len(), 4);
            let (dx, dy) = ((r.w as i32 - s.w as i32).abs(), (r.h as i32 - s.h as i32).abs());
            assert!(dx <= 1 && dy <= 1, "k={k} tamanho {}x{}", r.w, r.h);
            let ok = (0..48).flat_map(|y| (0..40).map(move |x| (x, y))).filter(|&(x, y)| q.rgb(r.get(x, y)) == pal.rgb(s.get(x, y))).count();
            assert!(ok as f32 > 0.97 * 1920.0, "k={k} acertou {ok}/1920");
        }
    }
    #[test]
    fn grade_pedida_onde_nao_ha_grade() {
        let opt = crate::PixelizeOpt { mode: crate::Mode::Grid, subject: false, ..Default::default() };
        // Sprite que já está no tamanho nativo volta do mesmo tamanho.
        let (s, _, im) = ampliado(1.0);
        let r = crate::pixelize(&im, &opt).unwrap();
        assert!((r.sprite.w as i32 - s.w as i32).abs() <= 2 && (r.sprite.h as i32 - s.h as i32).abs() <= 2, "{}x{}", r.sprite.w, r.sprite.h);
        // Foto (muitas cores, sem período): erro claro em vez de um borrão de poucos pixels.
        let mut foto = Rgba::new(300, 260);
        for (i, p) in foto.px.iter_mut().enumerate() {
            let (x, y) = ((i % 300) as f32, (i / 300) as f32);
            let v = 120.0 + 60.0 * (x * 0.021 + y * 0.013).sin() + 40.0 * (x * 0.017 - y * 0.029).cos();
            *p = [v as u8, (v * 0.8 + x * 0.2) as u8, (200.0 - v * 0.5 + y * 0.1) as u8, 255];
        }
        assert!(crate::pixelize(&foto, &opt).is_err_and(|e| e.contains("grade não encontrada")));
    }
}
