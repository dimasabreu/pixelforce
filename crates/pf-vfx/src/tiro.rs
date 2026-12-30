//! Clarão na boca da arma: língua de fogo para onde o cano aponta, com pontas abertas em leque e miolo branco.
use crate::base::*;
use crate::pincel::{elipse, estrela, Tela};
use pf_core::Sprite;

pub fn disparo(out: &mut Sprite, ramp: &[u8], cx: f32, cy: f32, raio: f32, rumo: [f32; 2], depois: bool) {
    let r = raio.max(1.5);
    let forte = rumo[0].hypot(rumo[1]).min(1.0);
    if ramp.is_empty() || !(cx + cy + r + forte).is_finite() {
        return;
    }
    let a = rumo[1].atan2(rumo[0]);
    let d = [a.cos() * forte, a.sin() * forte];
    let mut t = Tela::nova(out.w, out.h, 0.0);
    if depois {
        // Fumaça que sobe da boca, e uma brasa que ainda não se apagou.
        for (k, sobe, tam) in [(0.35f32, 0.25f32, 0.62f32), (0.95, 0.75, 0.46)] {
            elipse(&mut t, cx + d[0] * r * k, cy + d[1] * r * k - r * sobe, r * tam, r * tam * 0.85, tom(ramp, 0, 5));
        }
        limpar(&mut t.s, 3);
        out.blit(&t.s, 0, 0);
        return;
    }
    // Apontado para quem olha, o clarão é uma estrela; de lado, uma língua com duas pontas ao lado dela.
    let lingua = r * (1.0 + 1.5 * forte);
    let mut pontas = vec![(a, lingua, r * 0.62)];
    for (k, g) in [(-1.0f32, 0.95f32), (1.0, 0.95), (-1.0, 1.95), (1.0, 1.95), (0.0, 3.14)] {
        let abre = if k == 0.0 { g } else { k * g };
        let tam = if g < 1.0 { 1.25 } else { 1.05 - 0.55 * forte };
        pontas.push((a + abre, r * tam, r * 0.42));
    }
    let (mx, my) = (cx + d[0] * r * 0.25, cy + d[1] * r * 0.25);
    for (escala, cor) in [(1.0f32, 1), (0.74, 3), (0.44, 4)] {
        elipse(&mut t, mx, my, r * 0.62 * escala, r * 0.62 * escala, tom(ramp, cor, 5));
        estrela(&mut t, mx, my, &pontas, escala, tom(ramp, cor, 5));
    }
    limpar(&mut t.s, 3);
    out.blit(&t.s, 0, 0);
}
