//! Estima de onde vem a luz na imagem, comparando o brilho de cada pixel com a direção
//! da superfície que a silhueta "inflada" teria ali.

use pf_core::{Palette, Sprite};

/// Distância (aprox. euclidiana, chanfro 3-4) de cada pixel ligado até o mais próximo desligado.
pub fn distance(w: usize, h: usize, on: &[bool]) -> Vec<f32> {
    let big = 1e6f32;
    let mut d: Vec<f32> = on.iter().map(|&o| if o { big } else { 0.0 }).collect();
    let at = |d: &Vec<f32>, x: i32, y: i32| if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 { 0.0 } else { d[y as usize * w + x as usize] };
    for pass in 0..2 {
        for k in 0..w * h {
            let i = if pass == 0 { k } else { w * h - 1 - k };
            if d[i] == 0.0 {
                continue;
            }
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            let s = if pass == 0 { -1 } else { 1 };
            let v = (at(&d, x + s, y) + 1.0).min(at(&d, x, y + s) + 1.0).min(at(&d, x + s, y + s) + 1.414).min(at(&d, x - s, y + s) + 1.414);
            d[i] = d[i].min(v);
        }
    }
    d
}

/// Normal da superfície inflada (x para a direita, y para CIMA, z para o observador).
pub fn normals(w: usize, h: usize, on: &[bool], round: f32) -> Vec<[f32; 3]> {
    let d = distance(w, h, on);
    let ht: Vec<f32> = d.iter().map(|&v| { let t = (v / round).min(1.0); round * (1.0 - (1.0 - t) * (1.0 - t)).max(0.0).sqrt() }).collect();
    let blur = |src: &[f32]| -> Vec<f32> {
        (0..w * h)
            .map(|i| {
                let (x, y) = ((i % w) as i32, (i / w) as i32);
                let (mut s, mut n) = (0.0, 0.0);
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let (a, b) = (x + dx, y + dy);
                        if a >= 0 && b >= 0 && a < w as i32 && b < h as i32 {
                            s += src[b as usize * w + a as usize];
                        }
                        n += 1.0;
                    }
                }
                s / n
            })
            .collect()
    };
    let ht = blur(&blur(&ht));
    (0..w * h)
        .map(|i| {
            if !on[i] {
                return [0.0, 0.0, 1.0];
            }
            let (x, y) = (i % w, i / w);
            let g = |a: usize, b: usize| ht[b.min(h - 1) * w + a.min(w - 1)];
            let gx = (g(x + 1, y) - g(x.saturating_sub(1), y)) * 0.5;
            let gy = (g(x, y + 1) - g(x, y.saturating_sub(1))) * 0.5;
            let n = [-gx, gy, 1.0];
            let l = (n[0] * n[0] + n[1] * n[1] + 1.0f32).sqrt();
            [n[0] / l, n[1] / l, n[2] / l]
        })
        .collect()
}

/// (azimute, elevação, confiança). Azimute 0 = de frente, +90 = da direita da tela.
pub fn estimate(s: &Sprite, pal: &Palette) -> (f32, f32, f32) {
    let on: Vec<bool> = s.px.iter().map(|&p| p != 0).collect();
    let r = s.bbox().map_or(8.0, |b| b.w().min(b.h()) as f32 * 0.18).max(3.0);
    let n = normals(s.w, s.h, &on, r);
    // Regressão luma ~ a + b·nx + c·ny, longe da borda (que é contorno, não luz).
    let d = distance(s.w, s.h, &on);
    let (mut m, mut q) = ([0.0f64; 3], 0.0);
    let pts: Vec<(f64, f64, f64)> = (0..s.px.len()).filter(|&i| on[i] && d[i] > 1.6).map(|i| (n[i][0] as f64, n[i][1] as f64, pal.luma(s.px[i]) as f64)).collect();
    for p in &pts {
        m[0] += p.0;
        m[1] += p.1;
        m[2] += p.2;
        q += 1.0;
    }
    if q < 30.0 {
        return (0.0, 45.0, 0.0);
    }
    let m = m.map(|v| v / q);
    let (mut xx, mut yy, mut xy, mut xl, mut yl, mut ll) = (1e-9, 1e-9, 0.0, 0.0, 0.0, 1e-9);
    for p in &pts {
        let (x, y, l) = (p.0 - m[0], p.1 - m[1], p.2 - m[2]);
        xx += x * x;
        yy += y * y;
        xy += x * y;
        xl += x * l;
        yl += y * l;
        ll += l * l;
    }
    let det = xx * yy - xy * xy;
    let (b, c) = ((xl * yy - yl * xy) / det, (yl * xx - xl * xy) / det);
    let r2 = ((b * xl + c * yl) / ll).clamp(0.0, 1.0);
    let k = (b * b + c * c).sqrt().max(1e-9);
    let (lx, ly) = (b / k, c / k);
    // Assume luz ~50° fora do eixo da câmera, o usual em sprites.
    let v = [lx * 0.77, ly * 0.77, 0.64];
    ((v[0] as f32).atan2(v[2] as f32).to_degrees(), (v[1] as f32).asin().to_degrees(), (r2 as f32 * 4.0).sqrt().min(1.0))
}
