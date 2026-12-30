//! Separa o personagem do fundo sem rede neural: modela o fundo como superfície suave
//! ajustada às bordas da foto e inunda a partir da moldura.

use pf_core::color::{dist_lab, oklab};
use pf_core::Rgba;
use rayon::prelude::*;

pub struct Mask {
    pub on: Vec<bool>,
    /// 0..1: separação entre fundo e personagem. Abaixo de ~0.4 vale conferir ou dar polígono.
    pub confidence: f32,
}

fn basis(x: f32, y: f32) -> [f64; 6] {
    let (x, y) = (x as f64, y as f64);
    [1.0, x, y, x * x, x * y, y * y]
}

/// Resolve o sistema 6×6 com 3 lados direitos (canais L, a, b).
fn solve(mut m: [[f64; 9]; 6]) -> [[f64; 3]; 6] {
    for c in 0..6 {
        let p = (c..6).max_by(|&a, &b| m[a][c].abs().total_cmp(&m[b][c].abs())).unwrap();
        m.swap(c, p);
        let d = if m[c][c].abs() < 1e-12 { 1e-12 } else { m[c][c] };
        for k in c..9 {
            m[c][k] /= d;
        }
        for r in 0..6 {
            if r != c {
                let f = m[r][c];
                for k in c..9 {
                    m[r][k] -= f * m[c][k];
                }
            }
        }
    }
    let mut o = [[0.0; 3]; 6];
    for r in 0..6 {
        o[r].copy_from_slice(&m[r][6..9]);
    }
    o
}

pub fn subject(im: &Rgba) -> Mask {
    let (w, h) = (im.w, im.h);
    let alpha = im.px.iter().filter(|p| p[3] < 128).count();
    if alpha * 100 > w * h {
        return Mask { on: im.px.iter().map(|p| p[3] >= 128).collect(), confidence: 1.0 };
    }
    let lab: Vec<[f32; 3]> = im.px.par_iter().map(|p| oklab([p[0], p[1], p[2]])).collect();
    let (mx, my) = ((w / 14).max(2), (h / 18).max(2));
    let mut smp = vec![];
    let step = (w * h / 60_000).max(1);
    for y in 0..h {
        for x in 0..w {
            if (x < mx || x >= w - mx || y < my || y >= h - my) && (x * 7 + y * 13) % step == 0 {
                smp.push((x, y));
            }
        }
    }
    let nx = |x: usize| x as f32 / w as f32 * 2.0 - 1.0;
    let ny = |y: usize| y as f32 / h as f32 * 2.0 - 1.0;
    let mut co = [[0.0f64; 3]; 6];
    let mut wt = vec![1.0f64; smp.len()];
    let mut sigma = 0.0f64;
    for _ in 0..6 {
        let mut m = [[0.0f64; 9]; 6];
        for (k, &(x, y)) in smp.iter().enumerate() {
            let b = basis(nx(x), ny(y));
            let l = lab[y * w + x];
            for i in 0..6 {
                for j in 0..6 {
                    m[i][j] += wt[k] * b[i] * b[j];
                }
                for c in 0..3 {
                    m[i][6 + c] += wt[k] * b[i] * l[c] as f64;
                }
            }
        }
        co = solve(m);
        let mut r: Vec<f64> = smp.iter().map(|&(x, y)| dist_lab(lab[y * w + x], model(&co, nx(x), ny(y))) as f64).collect();
        for (k, v) in r.iter().enumerate() {
            wt[k] = 1.0 / (1.0 + (v / 0.02).powi(2));
        }
        r.sort_by(f64::total_cmp);
        sigma = r[r.len() * 7 / 10];
    }
    let d: Vec<f32> = (0..w * h).into_par_iter().map(|i| dist_lab(lab[i], model(&co, nx(i % w), ny(i / w)))).collect();
    let thr = (sigma as f32 * 3.0).clamp(0.030, 0.10);
    // Inundação: fundo é o que parece com o modelo; sombras suaves entram se não houver borda.
    let mut bg = vec![false; w * h];
    let mut st = vec![];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if (x == 0 || y == 0 || x == w - 1 || y == h - 1) && d[i] < thr * 2.5 {
                bg[i] = true;
                st.push(i);
            }
        }
    }
    let flood = |bg: &mut Vec<bool>, st: &mut Vec<usize>| {
        while let Some(i) = st.pop() {
            let (x, y) = (i % w, i / w);
            let mut go = |j: usize| {
                if !bg[j] && (d[j] < thr || (d[j] < thr * 3.2 && dist_lab(lab[i], lab[j]) < 0.010)) {
                    bg[j] = true;
                    st.push(j);
                }
            };
            if x > 0 { go(i - 1) }
            if x + 1 < w { go(i + 1) }
            if y > 0 { go(i - w) }
            if y + 1 < h { go(i + w) }
        }
    };
    flood(&mut bg, &mut st);
    // Vãos internos (entre braço e tronco, entre as pernas) também são fundo.
    let mut seen = bg.clone();
    for s in 0..w * h {
        if seen[s] || d[s] >= thr * 0.75 {
            continue;
        }
        let mut comp = vec![s];
        seen[s] = true;
        let mut k = 0;
        while k < comp.len() {
            let i = comp[k];
            k += 1;
            let (x, y) = (i % w, i / w);
            for (ok, j) in [(x > 0, i.wrapping_sub(1)), (x + 1 < w, i + 1), (y > 0, i.wrapping_sub(w)), (y + 1 < h, i + w)] {
                if ok && !seen[j] && d[j] < thr * 0.75 {
                    seen[j] = true;
                    comp.push(j);
                }
            }
        }
        if comp.len() * 2500 > w * h {
            for &i in &comp {
                bg[i] = true;
            }
            st.extend_from_slice(&comp);
        }
    }
    let mut on: Vec<bool> = bg.iter().map(|b| !b).collect();
    for _ in 0..2 {
        on = majority(&on, w, h);
    }
    keep_main(&mut on, w, h, 0.015);
    let (mut di, mut ni, mut db, mut nb) = (0.0, 0.0, 0.0, 0.0);
    for i in 0..w * h {
        if on[i] { di += d[i]; ni += 1.0 } else { db += d[i]; nb += 1.0 }
    }
    let sep = (di / f32::max(ni, 1.0)) / (di / f32::max(ni, 1.0) + 3.0 * db / f32::max(nb, 1.0) + 0.02);
    let frac = ni / (w * h) as f32;
    let confidence = if (0.02..0.85).contains(&frac) { sep.clamp(0.0, 1.0) } else { 0.1 };
    Mask { on, confidence }
}

fn model(c: &[[f64; 3]; 6], x: f32, y: f32) -> [f32; 3] {
    let b = basis(x, y);
    let mut o = [0.0f32; 3];
    for (k, v) in o.iter_mut().enumerate() {
        *v = (0..6).map(|i| b[i] * c[i][k]).sum::<f64>() as f32;
    }
    o
}

/// Encolhe a máscara em `r` pixels.
pub fn erode(on: &[bool], w: usize, h: usize, r: f32) -> Vec<bool> {
    crate::light::distance(w, h, on).iter().map(|&d| d > r).collect()
}

fn majority(m: &[bool], w: usize, h: usize) -> Vec<bool> {
    (0..w * h)
        .into_par_iter()
        .map(|i| {
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            let mut n = 0;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (a, b) = (x + dx, y + dy);
                    if a >= 0 && b >= 0 && a < w as i32 && b < h as i32 && m[b as usize * w + a as usize] {
                        n += 1;
                    }
                }
            }
            n >= 5
        })
        .collect()
}

/// Mantém só os componentes com pelo menos `frac` da área do maior.
pub fn keep_main(on: &mut [bool], w: usize, h: usize, frac: f32) {
    let mut lab = vec![0u32; w * h];
    let mut size = vec![0usize];
    for s in 0..w * h {
        if !on[s] || lab[s] != 0 {
            continue;
        }
        let id = size.len() as u32;
        size.push(0);
        lab[s] = id;
        let mut st = vec![s];
        while let Some(i) = st.pop() {
            size[id as usize] += 1;
            let (x, y) = (i % w, i / w);
            for (ok, j) in [(x > 0, i.wrapping_sub(1)), (x + 1 < w, i + 1), (y > 0, i.wrapping_sub(w)), (y + 1 < h, i + w)] {
                if ok && on[j] && lab[j] == 0 {
                    lab[j] = id;
                    st.push(j);
                }
            }
        }
    }
    let big = size.iter().copied().max().unwrap_or(0) as f32;
    for i in 0..w * h {
        if on[i] && (size[lab[i] as usize] as f32) < big * frac {
            on[i] = false;
        }
    }
}

/// Polígono (em fração 0..1 da imagem) dado por quem olhou a imagem.
pub fn from_polygon(w: usize, h: usize, poly: &[[f32; 2]]) -> Vec<bool> {
    (0..w * h)
        .into_par_iter()
        .map(|i| inside(poly, ((i % w) as f32 + 0.5) / w as f32, ((i / w) as f32 + 0.5) / h as f32))
        .collect()
}

pub fn inside(p: &[[f32; 2]], x: f32, y: f32) -> bool {
    let mut c = false;
    let mut j = p.len().wrapping_sub(1);
    for i in 0..p.len() {
        if (p[i][1] > y) != (p[j][1] > y) && x < (p[j][0] - p[i][0]) * (y - p[i][1]) / (p[j][1] - p[i][1]) + p[i][0] {
            c = !c;
        }
        j = i;
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separa_figura_de_fundo_em_degrade_e_fura_vaos() {
        let (w, h) = (160, 200);
        let mut im = Rgba::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let g = 120 + (y / 4) as i32 + ((x as i32 - 80).abs() / 6);
                im.px[y * w + x] = [g as u8, g as u8, g as u8, 255];
                let anel = (40..120).contains(&x) && (40..180).contains(&y) && !((60..100).contains(&x) && (80..140).contains(&y));
                if anel {
                    im.px[y * w + x] = [140, 60 + (x % 9) as u8 * 6, 20, 255];
                }
            }
        }
        let m = subject(&im);
        let at = |x: usize, y: usize| m.on[y * w + x];
        assert!(at(50, 60) && at(110, 170));
        assert!(!at(10, 10) && !at(150, 190) && !at(80, 110), "fundo ou vao marcado como figura");
        assert!(m.confidence > 0.4, "{}", m.confidence);
    }
}
