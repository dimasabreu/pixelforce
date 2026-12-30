//! Orbe de energia: núcleo chapado, aro com pontas, corpo em blocos irregulares e fagulhas.
use crate::base::*;
use pf_core::Sprite;

pub fn orbe(out: &mut Sprite, ramp: &[u8], cx: f32, cy: f32, raio: f32, fase: f32, seed: u32) {
    if ramp.is_empty() || !(raio > 0.0) || !cx.is_finite() || !cy.is_finite() || !fase.is_finite() {
        return;
    }
    let r = raio.max(1.5);
    let t = fr(fase);
    let ph = sorte(seed, 3);
    let (w, h) = (out.w as i32, out.h as i32);
    let mut corpo = Sprite::new(out.w, out.h);
    let area = |k: f32| {
        let x0 = ((cx - k * r).floor() as i32).max(0);
        let x1 = ((cx + k * r).ceil() as i32 + 1).min(w);
        let y0 = ((cy - k * r).floor() as i32).max(0);
        let y1 = ((cy + k * r).ceil() as i32 + 1).min(h);
        (x0, x1, y0, y1)
    };
    // Setores que incham e murcham fora de compasso; o conjunto gira devagar.
    let ns = if r < 6.0 { 7 } else if r < 14.0 { 11 } else { 15 };
    let setor = |a: f32| -> f32 {
        let s = fr(a) * ns as f32;
        let j = (s as i32).min(ns - 1);
        0.5 + 0.5 * onda(t + sorte(seed, 60 + j))
    };
    let raio_corpo = |a: f32, d: f32| -> f32 {
        let g = a + 0.10 * d / r; // leve redemoinho
        r * (0.76 + 0.10 * onda(2.0 * g + t + ph) + 0.09 * onda(3.0 * g - t + ph * 1.9) + 0.17 * setor(g))
    };
    let (x0, x1, y0, y1) = area(1.5);
    for iy in y0..y1 {
        for ix in x0..x1 {
            let (dx, dy) = (ix as f32 + 0.5 - cx, iy as f32 + 0.5 - cy);
            let d = (dx * dx + dy * dy).sqrt();
            let a = dy.atan2(dx) / TAU;
            let rb = raio_corpo(a, d);
            // Tufos escuros por fora, só num lado que vai girando.
            let tufo = if r >= 5.0 { r * 0.30 * (onda(a - t + ph) - 0.15).max(0.0) * (0.35 + setor(a * 1.0 + 0.5)) } else { 0.0 };
            if d < rb {
                corpo.set(ix, iy, tom(ramp, 1, 4));
            } else if d < rb + tufo {
                corpo.set(ix, iy, tom(ramp, 0, 4));
            }
        }
    }
    limpar(&mut corpo, 3);

    // Núcleo e aro. O aro solta três braços que afinam em espiral e giram com o corpo.
    let pulso = onda(t + 0.1);
    let rn = (0.41 * r + 0.035 * r * pulso).max(1.0);
    let borda = (0.13 * r).max(1.0);
    let (x0, x1, y0, y1) = area(1.0);
    for iy in y0..y1 {
        for ix in x0..x1 {
            let (dx, dy) = (ix as f32 + 0.5 - cx, iy as f32 + 0.5 - cy);
            // Entre losango e círculo: cantos chanfrados, não bolinha mole.
            let d = (dx.abs().powf(1.75) + dy.abs().powf(1.75)).powf(1.0 / 1.75);
            let a = dy.atan2(dx) / TAU;
            let g = a - 0.16 * d / r;
            let irr = 1.0 + 0.30 * onda(3.0 * a + t + ph) + 0.20 * onda(5.0 * a - t);
            let braco = ((onda(3.0 * g - t + ph) - 0.45) / 0.55).max(0.0) * (0.75 + 0.25 * onda(a + t));
            let k = if d < rn * (1.0 + 0.05 * onda(4.0 * a - t)) {
                3
            } else if d < rn + borda * irr.max(0.5) + 0.40 * r * braco * braco {
                2
            } else {
                0
            };
            if k > 0 {
                corpo.set(ix, iy, tom(ramp, k, 4));
            }
        }
    }
    limpar(&mut corpo, if r < 6.0 { 2 } else { (r * r / 40.0).clamp(2.0, 20.0) as u32 });
    out.blit(&corpo, 0, 0);

    // Fagulhas em órbita: mesma esteira, com raio e brilho mudando ao longo do caminho.
    let nf = if r < 5.0 { 3 } else if r < 14.0 { 5 } else { 8 };
    for j in 0..nf {
        let p = (j as f32 + t) / nf as f32;
        let ang = (p + ph * 0.5) * TAU;
        // Em orbe pequeno a folga é em pixels: fagulha encostada no corpo vira ruído.
        let d = (r * (1.28 + 0.20 * onda(2.0 * p + ph))).max(r + 2.5);
        let (x, y) = (cx + d * ang.cos(), cy + d * ang.sin() * 0.95);
        let brilho = onda(3.0 * p + ph);
        if brilho < -0.72 {
            continue; // pisca
        }
        let c = tom(ramp, if brilho > 0.55 { 2 } else if brilho > -0.2 { 1 } else { 0 }, 4);
        let g = if r >= 14.0 { 2 } else { 1 };
        let comp = if brilho > 0.0 && r >= 5.0 { 2 * g } else { g };
        let vertical = ang.cos().abs() > 0.7;
        if r >= 14.0 {
            // Em tamanho grande a fagulha é uma lasca pontuda, não um tijolo.
            let l = r * lerp(0.10, 0.20, brilho * 0.5 + 0.5);
            let mut t = crate::pincel::Tela::nova(out.w, out.h, 0.0);
            crate::pincel::losango(&mut t, x, y, ang + TAU * 0.25, l, l * 0.34, c);
            out.blit(&t, 0, 0);
            continue;
        }
        for a in 0..comp {
            for b in 0..g {
                let (ox, oy) = if vertical { (b, a) } else { (a, b) };
                let (ix, iy) = (x.floor() as i32 + ox, y.floor() as i32 + oy);
                if !(-1..=1).any(|q| corpo.opaque(ix + q, iy) || corpo.opaque(ix, iy + q)) {
                    out.set(ix, iy, c);
                }
            }
        }
    }
}
