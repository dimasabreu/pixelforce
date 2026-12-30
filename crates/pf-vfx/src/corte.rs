//! Rastro de golpe em lua crescente, feito da trilha real da lâmina.
use crate::base::*;
use pf_core::Sprite;

type Par = ([f32; 2], [f32; 2]);

fn catmull(p: [[f32; 2]; 4], t: f32) -> [f32; 2] {
    let (t2, t3) = (t * t, t * t * t);
    std::array::from_fn(|k| {
        let [a, b, c, d] = [p[0][k], p[1][k], p[2][k], p[3][k]];
        0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2 + (3.0 * b - a - 3.0 * c + d) * t3)
    })
}

/// Posição (base, ponta) na trilha para `u` 0..1 (0 = mais antigo).
pub fn na_trilha(tr: &[Par], u: f32) -> Par {
    let n = tr.len();
    if n == 1 {
        return tr[0];
    }
    let s = u.clamp(0.0, 1.0) * (n - 1) as f32;
    let i = (s as usize).min(n - 2);
    let f = s - i as f32;
    // Pontos virtuais nas extremidades continuam a curva em reta.
    let pega = |k: i32, q: fn(&Par) -> [f32; 2]| -> [f32; 2] {
        let l = n as i32 - 1;
        let esp = |a: [f32; 2], b: [f32; 2]| [2.0 * a[0] - b[0], 2.0 * a[1] - b[1]];
        if k < 0 {
            esp(q(&tr[0]), q(&tr[1]))
        } else if k > l {
            esp(q(&tr[l as usize]), q(&tr[l as usize - 1]))
        } else {
            q(&tr[k as usize])
        }
    };
    let i = i as i32;
    let c = |q: fn(&Par) -> [f32; 2]| catmull([pega(i - 1, q), pega(i, q), pega(i + 1, q), pega(i + 2, q)], f);
    (c(|p| p.0), c(|p| p.1))
}

pub fn corte(out: &mut Sprite, ramp: &[u8], trilha: &[Par]) {
    let fundo = vec![[0.0; 2]; trilha.len()];
    if let Some((cam, _)) = com_fundo(out.w, out.h, ramp, trilha, &fundo) {
        out.blit(&cam, 0, 0);
    }
}

/// O rastro numa camada própria, com a profundidade de cada pixel. `fundo`: (z da base, z da ponta) de
/// cada ponto da trilha.
pub fn com_fundo(w: usize, h: usize, ramp: &[u8], trilha: &[Par], fundo: &[[f32; 2]]) -> Option<(Sprite, Vec<f32>)> {
    let (tr, fundo): (Vec<Par>, Vec<[f32; 2]>) = trilha.iter().copied().zip(fundo.iter().copied()).filter(|(p, _)| p.0.iter().chain(&p.1).all(|v| v.is_finite())).unzip();
    if ramp.is_empty() || tr.len() < 2 {
        return None;
    }
    // Comprimento do caminho da ponta decide a amostragem (≤ 0,5 px).
    let mut comp = 0.0;
    let mut ant = na_trilha(&tr, 0.0).1;
    for i in 1..=64 {
        let p = na_trilha(&tr, i as f32 / 64.0).1;
        comp += ((p[0] - ant[0]).powi(2) + (p[1] - ant[1]).powi(2)).sqrt();
        ant = p;
    }
    if comp < 2.0 {
        return None;
    }
    let nu = ((comp * 2.5) as usize).clamp(8, 4000);
    let mut cam = Sprite::new(w, h);
    let (w, h) = (w as i32, h as i32);
    // Para cada pixel, guarda a amostra mais próxima do centro: (distância², u, v relativo, largura px).
    let mut am: Vec<(f32, f32, f32, f32)> = vec![(f32::MAX, 0.0, 0.0, 0.0); cam.px.len()];
    let mut prof = vec![f32::MIN; cam.px.len()];
    for i in 0..=nu {
        let u = i as f32 / nu as f32;
        let (b, p) = na_trilha(&tr, u);
        let (zb, zp) = {
            let s = u * (fundo.len() - 1) as f32;
            let i = (s as usize).min(fundo.len() - 2);
            let (a, c, t) = (fundo[i], fundo[i + 1], s - i as f32);
            (lerp(a[0], c[0], t), lerp(a[1], c[1], t))
        };
        let lam = ((p[0] - b[0]).powi(2) + (p[1] - b[1]).powi(2)).sqrt();
        // Lua crescente: a borda de dentro corre para a ponta no lado antigo e recua só um
        // pouco na frente, onde está a lâmina.
        let frente = 1.0 - 0.42 * suave((u - 0.72) / 0.28);
        let larg = 0.60 * suave(u * 1.25).powf(0.85) * frente;
        let lpx = (larg * lam).max(0.9);
        let nv = ((lpx * 2.5) as usize).max(2);
        for j in 0..=nv {
            let q = j as f32 / nv as f32; // 0 = borda interna, 1 = ponta da lâmina
            let v = 1.0 - (1.0 - q) * lpx / lam.max(0.01);
            let (x, y) = (lerp(b[0], p[0], v), lerp(b[1], p[1], v));
            let (ix, iy) = (x.floor() as i32, y.floor() as i32);
            if ix < 0 || iy < 0 || ix >= w || iy >= h {
                continue;
            }
            let d = (x - ix as f32 - 0.5).powi(2) + (y - iy as f32 - 0.5).powi(2);
            let a = &mut am[(iy * w + ix) as usize];
            // Onde o golpe cruza a si mesmo, vence o trecho novo.
            if d < a.0 && u >= a.1 - 0.25 || u > a.1 + 0.25 {
                *a = (d, u, q, lpx);
                prof[(iy * w + ix) as usize] = lerp(zb, zp, v);
            }
        }
    }
    for (i, &(d, u, q, lpx)) in am.iter().enumerate() {
        if d == f32::MAX {
            continue;
        }
        // Traço seco: fios vazios contínuos que partem o rabo em mechas.
        let seco = |qc: f32, ate: f32| u < ate && (q - qc).abs() * lpx < 0.55 + 0.10 * lpx * (1.0 - u / ate);
        if lpx > 3.4 && (seco(0.34, 0.50) || lpx > 6.0 && seco(0.64, 0.36)) {
            continue;
        }
        // A cor corre ao longo do arco: clara por fora, escura por dentro e no rabo. Cada
        // pista de ~2 px termina num ponto diferente, como cerdas de pincel.
        let pista = (q * lpx / 2.0).floor() as i32;
        let cerda = (sorte(29, pista) - 0.5) * 0.20;
        let k = 0.52 * suave(u * 1.1) + 0.50 * q + cerda * (1.0 - q);
        let da_borda = (1.0 - q) * lpx;
        let fio = da_borda < (0.12 * lpx).clamp(1.0, 2.4) && u > 0.30;
        let n = if fio || k > 0.90 { 4 } else if k > 0.70 { 3 } else if k > 0.50 { 2 } else if k > 0.32 { 1 } else { 0 };
        cam.px[i] = tom(ramp, n, 5);
    }
    limpar(&mut cam, 3);
    Some((cam, prof))
}

/// Riscos de vento atrás de uma arma sem corte: três linhas finas que seguem a cabeça da arma, a de fora mais
/// comprida, e param antes de encostar nela.
pub fn vento(w: usize, h: usize, ramp: &[u8], trilha: &[Par], fundo: &[[f32; 2]]) -> Option<(Sprite, Vec<f32>)> {
    if ramp.is_empty() || trilha.len() < 2 || trilha.iter().any(|p| p.0.iter().chain(&p.1).any(|v| !v.is_finite())) {
        return None;
    }
    let mut cam = Sprite::new(w, h);
    let mut prof = vec![f32::MIN; cam.px.len()];
    // (distância da mão na faixa que risca, começo e fim no caminho)
    for (q, de, ate) in [(0.97f32, 0.10f32, 0.90f32), (0.60, 0.34, 0.86), (0.24, 0.54, 0.82)] {
        let em = |u: f32| { let (b, p) = na_trilha(trilha, u); [lerp(b[0], p[0], q), lerp(b[1], p[1], q)] };
        let fim = |u: f32| { let s = u * (fundo.len() - 1) as f32; let i = (s as usize).min(fundo.len() - 2); let z = |k: usize| lerp(fundo[k][0], fundo[k][1], q); lerp(z(i), z(i + 1), s - i as f32) };
        // Os pixels do caminho, sem repetir, e sem o canto que dobraria a linha.
        let mut l: Vec<(i32, i32, f32)> = vec![];
        for k in 0..=600 {
            let u = lerp(de, ate, k as f32 / 600.0);
            let p = em(u);
            let c = (p[0].floor() as i32, p[1].floor() as i32, u);
            if l.last().is_some_and(|x| (x.0, x.1) == (c.0, c.1)) {
                continue;
            }
            if l.len() >= 2 && { let a = l[l.len() - 2]; (a.0 - c.0).abs() <= 1 && (a.1 - c.1).abs() <= 1 } {
                l.pop();
            }
            l.push(c);
        }
        if l.len() < 5 {
            continue;
        }
        let n = l.len();
        for (k, &(x, y, u)) in l.iter().enumerate() {
            let t = k as f32 / (n - 1) as f32;
            let c = tom(ramp, if t > 0.72 { 4 } else if t > 0.40 { 3 } else if t > 0.16 { 2 } else { 1 }, 5);
            // A linha de fora engrossa na frente.
            let grossa = q > 0.9 && t > 0.55 && n > 9;
            let (b, p) = na_trilha(trilha, u);
            let d = if (p[0] - b[0]).abs() > (p[1] - b[1]).abs() { ((b[0] - p[0]).signum() as i32, 0) } else { (0, (b[1] - p[1]).signum() as i32) };
            for (x, y) in [Some((x, y)), grossa.then_some((x + d.0, y + d.1))].into_iter().flatten() {
                if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                    let i = y as usize * w + x as usize;
                    cam.px[i] = c;
                    prof[i] = fim(u);
                }
            }
        }
    }
    cam.px.iter().any(|&p| p != 0).then_some((cam, prof))
}

/// Risco reto de estocada, de `a` (rabo) até `b` (ponta), com até `meia` px para cada lado: afina nas duas
/// pontas e é mais largo perto da frente. Devolve a camada e a profundidade de cada pixel.
pub fn risco(w: usize, h: usize, ramp: &[u8], (a, za): ([f32; 2], f32), (b, zb): ([f32; 2], f32), meia: f32) -> Option<(Sprite, Vec<f32>)> {
    let v = [b[0] - a[0], b[1] - a[1]];
    let l = (v[0] * v[0] + v[1] * v[1]).sqrt();
    if ramp.is_empty() || !l.is_finite() || l < 3.0 {
        return None;
    }
    let d = [v[0] / l, v[1] / l];
    let mut cam = Sprite::new(w, h);
    let mut prof = vec![f32::MIN; cam.px.len()];
    let borda = meia.ceil() + 1.0;
    let faixa = |k: usize, n: usize| (((a[k].min(b[k]) - borda).floor().max(0.0)) as usize, ((a[k].max(b[k]) + borda).ceil().max(0.0) as usize).min(n));
    let ((x0, x1), (y0, y1)) = (faixa(0, w), faixa(1, h));
    for (x, y) in (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))) {
        let q = [x as f32 + 0.5 - a[0], y as f32 + 0.5 - a[1]];
        let (u, fora) = ((q[0] * d[0] + q[1] * d[1]) / l, (q[1] * d[0] - q[0] * d[1]).abs());
        if !(0.0..=1.0).contains(&u) {
            continue;
        }
        let m = meia * if u < 0.66 { (u / 0.66).powf(0.8) } else { ((1.0 - u) / 0.34).powf(0.7) };
        if fora >= m.max(0.55) {
            continue;
        }
        // Miolo claro e a frente mais clara que o rabo.
        let k = 1.0 - fora / m.max(0.55) + (u - 0.45) * 0.9;
        let i = y * w + x;
        cam.px[i] = tom(ramp, if k > 0.75 { 4 } else if k > 0.40 { 3 } else if k > 0.05 { 2 } else { 1 }, 5);
        prof[i] = lerp(za, zb, u);
    }
    limpar(&mut cam, 2);
    Some((cam, prof))
}
