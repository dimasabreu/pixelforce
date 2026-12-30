//! Coisas feitas por gente: baú, barril, placa, poço, lampião, fogueira, tenda, barraca de feira.
use super::pincel::*;
use super::Arte;
use crate::arte::*;
use pf_core::{dither::hash, Sprite};
use std::f32::consts::TAU;

/// Contorno, sombra de contato e base sólida em volta do pivô (meia largura, profundidade para trás), no tile 32.
fn posto(m: &Mao, mut s: Sprite, cx: f32, base: f32, sombra: f32, solido: (f32, f32)) -> Arte {
    m.contorno(&mut s);
    let s = if sombra > 0.0 { m.com_sombra(&s, cx, base, m.f(sombra), m.f(sombra * 0.26)) } else { s };
    let (x, y) = (cx.round() as i32, base.round() as i32);
    let b = if solido.0 > 0.0 { vec![rect(x - m.m(solido.0, 2), y - m.m(solido.1, 2), x + m.m(solido.0, 2), y + m.m(1.0, 1))] } else { vec![] };
    Arte::nova(vec![s], 0, (x, y), b)
}

/// Rampa de ferro: a da pedra, sem o tom mais claro (que fica para o brilho).
fn ferro(m: &Mao) -> [u8; 5] {
    let p = &m.b.pedra;
    [p[0], p[0], p[1], p[2], p[4]]
}

pub fn bau(m: &Mao, _: usize) -> Arte {
    let mut s = m.tela(48.0, 44.0);
    let b = m.b;
    let (x0, x1, base) = (m.u(6.0), m.u(42.0), m.u(37.0));
    let (topo, junta) = (m.u(8.0), m.u(20.0));
    // Tampa abaulada: a faixa de luz fica no alto da curva.
    for y in topo..junta {
        let t = (y - topo) as f32 / (junta - topo) as f32;
        let rec = if y == topo { m.m(2.0, 1) } else if y == topo + 1 && m.fino() { 1 } else { 0 };
        for x in x0 + rec..x1 - rec {
            let fresta = (x - x0) % m.m(8.0, 4) == 0 && t > 0.12;
            let k = if t < 0.14 { 3 } else if t < 0.42 { 4 } else if t < 0.78 { 3 } else { 2 };
            s.set(x, y, tom(&b.madeira, if fresta { k - 1 } else { k }));
        }
    }
    tabuas(&mut s, rect(x0, junta, x1, base), &b.madeira, m.m(5.0, 3), false, 2, m.sd);
    for x in x0..x1 {
        s.set(x, junta, tom(&b.madeira, 0));
        s.set(x, junta + 1, tom(&b.madeira, 1));
    }
    // Cantoneiras e cintas de metal, com rebites.
    let l = m.m(5.0, 2);
    for (x, d) in [(x0, 0), (x1 - l, -1)] {
        for y in topo..base {
            for q in 0..l {
                if s.opaque(x + q, y) {
                    let k = if q == 0 { 2 } else if q == l - 1 { 0 } else { 1 } + d;
                    s.set(x + q, y, tom(&b.ouro, if y == junta { 0 } else if y < topo + m.u(4.0) { k + 1 } else { k }));
                }
            }
        }
        if m.fino() {
            for y in [junta + 4, base - 4] {
                s.set(x + 2, y, b.ouro[2]);
                s.set(x + 3, y + 1, b.madeira[1]);
            }
        }
    }
    // Fechadura.
    let (fx, fl, fa) = (m.u(24.0), m.m(5.0, 2), m.m(9.0, 4));
    placa(&mut s, rect(fx - fl, junta - fa / 3, fx + fl, junta + fa), &b.ouro, 1);
    ret(&mut s, fx - m.m(1.0, 1), junta + fa / 4, fx + m.m(1.0, 0), junta + fa / 4 + m.m(3.0, 2), b.madeira[0]);
    posto(m, s, m.f(24.0), base as f32, 19.0, (18.0, 12.0))
}

pub fn bau_aberto(m: &Mao, _: usize) -> Arte {
    let mut s = m.tela(48.0, 56.0);
    let b = m.b;
    let (x0, x1, base) = (m.u(6.0), m.u(42.0), m.u(49.0));
    let (topo, boca, junta) = (m.u(6.0), m.u(24.0), m.u(33.0));
    // Tampa vista por dentro, tombada para trás.
    for y in topo..boca {
        let rec = if y < topo + m.m(2.0, 1) { m.m(2.0, 1) } else { 0 };
        for x in x0 + rec..x1 - rec {
            let aro = y < topo + m.m(3.0, 1) || x < x0 + m.m(3.0, 1) || x >= x1 - m.m(3.0, 1);
            let k = if aro { if y < topo + 1 { 4 } else if x >= x1 - m.m(3.0, 1) { 2 } else { 3 } } else if (y - topo) < m.u(8.0) { 0 } else { 1 };
            s.set(x, y, tom(&b.madeira, k));
        }
    }
    // Boca escura com moedas até a borda.
    ret(&mut s, x0, boca, x1, junta, b.madeira[0]);
    let mut g = Rng::novo(m.sd);
    for i in 0..m.u(26.0) {
        let u = g.r(-1.0, 1.0);
        let (x, y) = (m.f(24.0) + u * m.f(14.0), junta as f32 - m.f(2.0) - (1.0 - u * u) * m.f(7.0) * g.r(0.3, 1.0));
        elipse(&mut s, x, y, m.f(2.4).max(1.0), m.f(1.6).max(0.8), b.ouro[(i % 3) as usize]);
    }
    for (dx, dy, c) in [(-8.0, -4.0, b.verm[1]), (6.0, -6.0, b.agua[3]), (0.0, -8.0, b.ouro[2])] {
        elipse(&mut s, m.f(24.0 + dx), junta as f32 + m.f(dy), m.f(2.4).max(1.0), m.f(2.2).max(1.0), c);
        s.set(m.u(23.0 + dx), junta + m.u(dy - 1.0), b.verm[2]);
    }
    tabuas(&mut s, rect(x0, junta, x1, base), &b.madeira, m.m(5.0, 3), false, 2, m.sd);
    let l = m.m(5.0, 2);
    for x in [x0, x1 - l] {
        for y in junta..base {
            for q in 0..l {
                s.set(x + q, y, tom(&b.ouro, if q == 0 { 2 } else if q == l - 1 { 0 } else { 1 }));
            }
        }
    }
    let (fx, fl) = (m.u(24.0), m.m(5.0, 2));
    placa(&mut s, rect(fx - fl, junta, fx + fl, junta + m.m(7.0, 3)), &b.ouro, 1);
    posto(m, s, m.f(24.0), base as f32, 19.0, (18.0, 12.0))
}

pub fn barril(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(44.0, 54.0);
    let b = m.b;
    let (cx, topo, base) = (m.f(22.0), m.u(11.0), m.u(47.0));
    let r = |y: i32| { let t = (y - topo) as f32 / (base - topo) as f32; m.f(13.0) + m.f(3.4) * (t * 3.1416).sin() };
    let l = m.m(6.0, 3);
    let sd = m.sd;
    cilindro(&mut s, cx, topo, base, r, &b.madeira, 2, |x, y, u| {
        // Aduelas: a fresta aperta para os lados, como num cilindro de verdade.
        let a = u.clamp(-1.0, 1.0).asin() / 1.5708 * r(y) * 1.25 + 100.0;
        let p = a as i32 % l;
        if p == 0 { -1 } else if hash(a as i32 / l, (y - topo) / m.m(9.0, 5), sd) > 0.82 { 1 } else if p == l - 1 && x % 2 == 0 && y % 7 < 3 { -1 } else { 0 }
    });
    // Fundo arredondado, como a boca: a base do barril é uma elipse.
    for x in (cx - r(base)) as i32..=(cx + r(base)) as i32 {
        let u = (x as f32 + 0.5 - cx) / r(base);
        let d = ((1.0 - u * u).max(0.0).sqrt() * m.f(4.0)) as i32;
        for y in 0..d {
            let c = s.get(x, base - 1);
            s.set(x, base + y, if y == d - 1 { tom(&b.madeira, 0) } else { c });
        }
    }
    let f = ferro(m);
    for (y, h) in [(topo + m.u(7.0), m.m(4.0, 2)), (base - m.u(8.0), m.m(4.0, 2))] {
        for x in (cx - r(y) - 1.0) as i32..=(cx + r(y) + 1.0) as i32 {
            let u = (x as f32 + 0.5 - cx) / (r(y) + 0.5);
            if u.abs() > 1.0 {
                continue;
            }
            let d = ((1.0 - u * u).sqrt() * m.f(3.4)) as i32;
            for q in 0..h {
                let k = if u < -0.7 { 2 } else if u < -0.3 { 4 } else if u < 0.35 { 3 } else { 1 };
                s.set(x, y + d + q, tom(&f, if q == h - 1 { k - 1 } else { k }));
            }
        }
    }
    let (rx, ry) = (m.f(13.0), m.f(4.8));
    oval(&mut s, cx, topo as f32, rx, ry, &b.madeira, |u, _| if u < 0.0 { 4 } else { 3 });
    if v == 0 {
        oval(&mut s, cx, topo as f32, rx - m.f(1.8).max(1.0), ry - m.f(1.4).max(0.9), &b.madeira, |u, w| if ((u + 1.0) * rx) as i32 % l == 0 { 1 } else if w < -0.3 { 2 } else { 3 });
    } else {
        // Aberto, cheio de água da chuva.
        oval(&mut s, cx, topo as f32, rx - m.f(1.8).max(1.0), ry - m.f(1.4).max(0.9), &b.agua, |u, w| if w < -0.35 { 0 } else if u * 2.0 + w > 0.4 && u < 0.6 { 3 } else { 2 });
    }
    posto(m, s, cx, base as f32 + m.f(2.0), 16.0, (15.0, 9.0))
}

pub fn caixote(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(48.0, 54.0);
    let b = m.b;
    let (x0, x1, base) = (m.u(7.0), m.u(41.0), m.u(47.0));
    let (topo, meio) = (m.u(9.0), m.u(19.0));
    let c = &b.madeira;
    // Tampa em perspectiva: mais clara que a frente.
    tabuas(&mut s, rect(x0, topo, x1, meio), c, m.m(5.0, 3), false, 3, m.sd);
    tabuas(&mut s, rect(x0, meio, x1, base), c, m.m(7.0, 4), true, 2, m.sd ^ 3);
    let q = m.m(5.0, 2);
    let e = [rect(x0, meio, x1, meio + q), rect(x0, base - q, x1, base), rect(x0, meio, x0 + q, base), rect(x1 - q, meio, x1, base)];
    // Travessa em diagonal, com sombra embaixo.
    if v == 0 {
        let (h, w) = (base - meio - 2 * q, x1 - x0 - 2 * q);
        for i in 0..w {
            let y = meio + q + i * h / w;
            for k in -(q / 2 + 1)..=q / 2 + 1 {
                if y + k >= meio + q && y + k < base - q {
                    s.set(x0 + q + i, y + k, tom(c, if k == -(q / 2 + 1) { 4 } else if k == q / 2 + 1 { 0 } else { 3 }));
                }
            }
        }
    }
    for r in e {
        placa(&mut s, r, c, 3);
    }
    for x in x0..x1 {
        s.set(x, meio - 1, tom(c, 4));
        s.set(x, meio + q, if s.get(x, meio + q) == tom(c, 4) { tom(c, 3) } else { tom(c, 0) });
    }
    if m.fino() {
        for (x, y) in [(x0 + 2, meio + 2), (x1 - 3, meio + 2), (x0 + 2, base - 3), (x1 - 3, base - 3)] {
            s.set(x, y, b.pedra[1]);
        }
    }
    if v == 1 {
        // Aberto, com frutas.
        ret(&mut s, x0 + q - 1, topo + m.m(2.0, 1), x1 - q + 1, meio - 1, c[0]);
        let mut g = Rng::novo(m.sd);
        for i in 0..12 {
            let (x, y) = (lerp(x0 as f32 + m.f(7.0), x1 as f32 - m.f(7.0), (i % 6) as f32 / 5.0) + g.r(-1.0, 1.0), topo as f32 + m.f(if i < 6 { 3.5 } else { 7.0 }));
            let r = m.f(3.2).max(1.5);
            let cor = if g.f() < 0.7 { [b.verm[0], b.verm[1], b.telha[3]] } else { [b.verde()[1], b.verde()[2], b.verde()[4]] };
            oval(&mut s, x, y, r, r, &cor, |u, w| if u + w < -0.5 { 2 } else if u + w > 0.5 { 0 } else { 1 });
        }
    }
    posto(m, s, m.f(24.0), base as f32, 18.0, (17.0, 13.0))
}

pub fn saco(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(52.0, 42.0);
    let b = m.b;
    let base = m.f(35.0);
    let c = [b.reboco[0], b.reboco[1], b.reboco[2], b.reboco[3]];
    for &(x, y, r) in [&[(33.0, -2.0, 9.6), (17.0, 0.0, 11.0)][..], &[(26.0, 0.0, 12.0)][..]][v] {
        let (x, y, r) = (m.f(x), base + m.f(y) - m.f(r * 0.86), m.f(r));
        // Saco de pano: barriga caída, boca amarrada, dobras que saem do nó.
        oval(&mut s, x, y, r, r * 0.92, &c, |u, w| {
            let l = -u * 0.75 - w * 0.75;
            // Dobras: três vincos que descem do nó e somem na barriga.
            let dobra = m.fino() && w < -0.1 && [-0.42f32, 0.06, 0.5].iter().any(|d| (u - d * (1.4 + w)).abs() < 0.055);
            let k = if l > 0.55 { 3 } else if l > -0.25 { 2 } else { 1 };
            if dobra || w > 0.80 { k - 1 } else { k }
        });
        let t = (y - r * 0.92) as i32;
        for i in 0..m.m(5.0, 2) {
            let l = m.m(4.0, 2) - (i == 1) as i32 * m.m(1.0, 1) + (i > 2) as i32;
            ret(&mut s, x as i32 - l, t + 2 - i, x as i32 + l, t + 3 - i, tom(&c, if i > 2 { 3 } else { 2 }));
        }
        ret(&mut s, x as i32 - m.m(3.0, 1), t + 1, x as i32 + m.m(3.0, 1), t + 1 + m.m(2.0, 1), b.telha[1]);
    }
    posto(m, s, m.f(26.0), base, 18.0, (17.0, 9.0))
}

pub fn placa_madeira(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(52.0, 60.0);
    let b = m.b;
    let (cx, base) = (m.u(26.0), m.u(53.0));
    let c = &b.madeira;
    let l = m.m(3.0, 1);
    for y in m.u(8.0)..base {
        for x in -l..l {
            s.set(cx + x, y, tom(c, if x == -l { 3 } else if x < 0 { 2 } else { 1 }));
        }
    }
    // Quadro com uma ponta em seta (a, b) ou aviso retangular com linhas escritas (c).
    let (x0, x1, y0, y1) = (m.u(6.0), m.u(46.0), m.u(12.0), m.u(31.0));
    let bico = m.u(8.0);
    for y in y0..y1 {
        let t = ((y - y0) as f32 + 0.5) / (y1 - y0) as f32;
        let p = ((1.0 - (t * 2.0 - 1.0).abs()) * bico as f32) as i32;
        let (a, z) = match v { 0 => (x0, x1 - bico + p), 1 => (x0 + bico - p, x1), _ => (x0 + 1, x1 - 1) };
        for x in a..z {
            let f = (y - y0) % m.m(10.0, 5);
            let h = hash(x / m.m(7.0, 4), y / 2, m.sd);
            let k = if y == y0 { 4 } else if y == y1 - 1 || f == m.m(10.0, 5) - 1 { 1 } else if x == a { 4 } else if h < 0.12 { 2 } else { 3 };
            s.set(x, y, tom(c, k));
        }
    }
    // Entalhe: seta ou linhas de texto, sugeridas.
    let escuro = tom(c, 0);
    let my = (y0 + y1) / 2 - 1;
    if v < 2 {
        let d = if v == 0 { 1 } else { -1 };
        let cx = cx - d * m.u(1.0);
        ret(&mut s, cx - m.u(9.0), my, cx + m.u(8.0), my + m.m(2.0, 1), escuro);
        for i in 0..m.m(6.0, 3) {
            for e in [-1, 1] {
                for q in 0..m.m(2.0, 1) {
                    s.set(cx + d * (m.u(8.0) - i) - q, my + e * i + (e < 0) as i32, escuro);
                }
            }
        }
    } else {
        for (i, (a, z)) in [(11.0, 40.0), (11.0, 34.0), (11.0, 38.0)].into_iter().enumerate() {
            let y = y0 + m.u(4.0) + i as i32 * m.m(5.0, 2);
            for x in m.u(a)..m.u(z) {
                if hash(x / m.m(5.0, 3), i as i32, m.sd ^ 8) > 0.18 {
                    ret(&mut s, x, y, x + 1, y + m.m(1.6, 1), escuro);
                }
            }
        }
    }
    if m.fino() {
        s.set(cx, y0 + 3, b.pedra[3]);
        s.set(cx, y1 - 4, b.pedra[3]);
    }
    posto(m, s, m.f(26.0), base as f32, 8.0, (6.0, 5.0))
}

/// Poste com lampião aceso: haste de ferro no calçamento (a) ou de madeira com gancho (b).
pub fn lampiao(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(56.0, 126.0);
    let b = m.b;
    let (cx, base) = (m.f(28.0), m.u(120.0));
    let f = ferro(m);
    let (lx, ly) = if v == 0 {
        cilindro(&mut s, cx, m.u(36.0), base, |y| if y > base - m.u(5.0) { m.f(6.0) } else if y > base - m.u(16.0) { m.f(4.2) } else { m.f(2.2).max(1.2) }, &f, 2, |_, y, _| if y == base - m.u(5.0) || y == base - m.u(16.0) { 2 } else { 0 });
        for y in [m.u(36.0), m.u(72.0)] {
            cilindro(&mut s, cx, y, y + m.m(3.0, 2), |_| m.f(4.0).max(2.0), &f, 3, |_, _, _| 0);
        }
        (cx, m.f(24.0))
    } else {
        let c = &b.madeira;
        for y in m.u(8.0)..base {
            for x in -m.m(3.0, 1)..m.m(3.0, 1) {
                let h = hash(x, y / m.m(7.0, 4), m.sd);
                s.set(cx as i32 + x, y, tom(c, if x == -m.m(3.0, 1) { 4 } else if x < 0 { 3 } else { 1 } - (h < 0.2) as i32));
            }
        }
        // Braço com escora, e o lampião pendurado por uma corrente.
        let y = m.u(14.0);
        ret(&mut s, cx as i32, y, cx as i32 + m.u(20.0), y + m.m(4.0, 2), tom(c, 2));
        ret(&mut s, cx as i32, y, cx as i32 + m.u(20.0), y + 1, tom(c, 4));
        for i in 0..m.u(12.0) {
            for q in 0..m.m(3.0, 1) {
                s.set(cx as i32 + i, y + m.u(16.0) - i + q, tom(c, if q == 0 { 3 } else { 1 }));
            }
        }
        for i in 0..m.u(6.0) {
            s.set(cx as i32 + m.u(16.0) + i % 2, y + m.m(4.0, 2) + i, f[3]);
        }
        (cx + m.f(16.0), m.f(34.0))
    };
    // Lanterna: teto, vidro aceso entre montantes, fundo.
    let (l, a) = (m.f(7.0).max(3.0), m.f(9.0).max(4.0));
    let (x0, x1, y0, y1) = ((lx - l) as i32, (lx + l) as i32, (ly - a) as i32, (ly + a) as i32);
    for y in y0..y1 {
        let t = (y - y0) as f32 / (y1 - y0) as f32;
        let e = (t * m.f(2.0)) as i32;
        for x in x0 + e..=x1 - e {
            let u = (x as f32 - lx) / l;
            let c = if x == x0 + e || x == x1 - e { f[2] } else if m.fino() && x == lx as i32 { b.ouro[1] } else if u.abs() < 0.5 && (0.25..0.85).contains(&t) { b.ouro[2] } else { b.ouro[1] };
            s.set(x, y, c);
        }
    }
    ret(&mut s, x0 - 1, y1, x1 + 2, y1 + m.m(2.0, 1), f[2]);
    for i in 0..m.m(6.0, 3) {
        let e = i * (x1 - x0 + 4) / (2 * m.m(6.0, 3)) ;
        ret(&mut s, x0 - 2 + e, y0 - 1 - i, x1 + 3 - e, y0 - i, tom(&f, if i == 0 { 1 } else { 3 }));
    }
    s.set(lx as i32, y0 - m.m(6.0, 3) - 1, f[3]);
    posto(m, s, cx, base as f32, 9.0, (6.0, 5.0))
}

/// Chama: línguas que sobem de um leito comum. A altura e a inclinação de cada uma são ciclos inteiros do laço.
fn chama(s: &mut Sprite, m: &Mao, cx: f32, y: f32, larg: f32, alt: f32, q: f32) {
    let b = m.b;
    let cores = [b.verm[1], b.telha[3], b.ouro[1], b.ouro[2]];
    for (k, &c) in cores.iter().enumerate() {
        let e = [1.0, 0.80, 0.60, 0.34][k];
        for (i, (dx, h, f, n)) in [(-0.62f32, 0.60f32, 0.1f32, 1.0f32), (0.60, 0.70, 0.55, 2.0), (-0.04, 1.0, 0.3, 1.0)].into_iter().enumerate() {
            let a = TAU * (q * n + f);
            let ht = alt * h * (0.88 + 0.16 * a.sin()) * e;
            let bal = larg * 0.22 * (a + 1.2).cos();
            let l0 = larg * [0.40, 0.38, 0.50][i] * e.powf(0.8);
            for j in 0..=ht as i32 {
                let t = j as f32 / ht;
                // Gota: abre um pouco acima da base e fecha em ponta.
                let l = l0 * (1.0 - t).powf(0.85) * (0.78 + 0.85 * (t * 3.1416).sin());
                let x = cx + larg * dx * (1.0 - t * 0.35) + bal * t * t;
                for px in (x - l).round() as i32..(x + l).round() as i32 {
                    s.set(px, y as i32 - j, c);
                }
            }
        }
    }
}

pub fn fogueira(m: &Mao, _: usize) -> Arte {
    let b = m.b;
    let (cx, base) = (m.f(32.0), m.f(62.0));
    let mut chao = m.tela(64.0, 74.0);
    // Cinza, lenha cruzada e a roda de pedras.
    elipse(&mut chao, cx, base - m.f(1.0), m.f(21.0), m.f(8.0), b.madeira[0]);
    for (x0, y0, x1, y1) in [(-14.0, 2.0, 11.0, -7.0), (14.0, 2.0, -11.0, -7.0), (-3.0, 3.0, 2.0, -10.0)] {
        tronco(&mut chao, m.sd, &[(cx + m.f(x0), base + m.f(y0), m.f(2.8).max(1.2)), (cx + m.f(x1), base + m.f(y1), m.f(2.4).max(1.0))], &b.madeira[..4]);
    }
    let mut p: Vec<(f32, f32)> = (0..9).map(|i| { let a = TAU * (i as f32 + 0.25) / 9.0; (cx + a.cos() * m.f(20.0), base - m.f(0.5) + a.sin() * m.f(8.0)) }).collect();
    p.sort_by(|a, b| a.1.total_cmp(&b.1));
    let seixos = |s: &mut Sprite, de: usize, ate: usize| {
        for (i, &(x, y)) in p.iter().enumerate().take(ate).skip(de) {
            super::natureza::rocha(s, m, m.sd ^ (i as u32 * 13), x, y, m.f(5.4).max(2.2), m.f(4.4).max(1.8));
        }
    };
    let mut frente = Sprite::new(chao.w, chao.h);
    seixos(&mut chao, 0, 4);
    seixos(&mut frente, 4, 9);
    let quadros = (0..8).map(|q| {
        let mut s = chao.clone();
        let mut f = Sprite::new(s.w, s.h);
        chama(&mut f, m, cx, base + m.f(1.0), m.f(13.0), m.f(42.0), q as f32 / 8.0);
        s.blit(&f, 0, 0);
        // Fagulhas de 2 px que sobem e somem: uma volta do laço cada.
        for i in 0..if m.fino() { 4 } else { 2 } {
            let t = (q as f32 / 8.0 + i as f32 * 0.27).fract();
            let (x, y) = (cx + m.f([-9.0, 7.0, -3.0, 11.0][i]) + m.f(3.0) * (t * 6.0).sin(), base - m.f(24.0) - m.f(30.0) * t);
            if t < 0.8 {
                ret(&mut s, x as i32, y as i32, x as i32 + if m.fino() { 2 } else { 1 }, y as i32 + if t < 0.4 && m.fino() { 2 } else { 1 }, if t < 0.45 { b.ouro[2] } else { b.telha[3] });
            }
        }
        s.blit(&frente, 0, 0);
        m.contorno(&mut s);
        m.com_sombra(&s, cx, base + m.f(3.0), m.f(25.0), m.f(8.0))
    }).collect();
    let (x, y) = (cx as i32, base as i32 + m.u(5.0));
    Arte::nova(quadros, 110, (x, y), vec![rect(x - m.u(20.0), y - m.u(14.0), x + m.u(20.0), y)])
}

pub fn poco(m: &Mao, _: usize) -> Arte {
    let mut s = m.tela(88.0, 110.0);
    let b = m.b;
    let (cx, base) = (m.f(44.0), m.u(98.0));
    let (r, ry) = (m.f(28.0), m.f(11.0));
    let topo = base - m.u(26.0);
    // Montantes de trás da boca, depois a parede redonda de pedras, depois o telhado.
    let (sd, fiada, larg) = (m.sd, m.m(7.0, 4), m.m(11.0, 5));
    cilindro(&mut s, cx, topo, base, |_| r, &b.pedra, 2, |_, y, u| {
        // As fiadas acompanham a curva da boca.
        let v = y - topo - ((1.0 - u * u).sqrt() * ry) as i32 + 40;
        let (f, q) = (v / fiada, v % fiada);
        let a = (u.asin() / 1.5708 * r * 1.35) as i32 + 200 + (f % 2) * larg / 2;
        let n = hash(a / larg, f, sd);
        if q == fiada - 1 || a % larg == 0 { -2 } else if q == 0 { 1 } else if n < 0.25 { -1 } else if n > 0.85 { 1 } else { 0 }
    });
    for x in (cx - r) as i32..=(cx + r) as i32 {
        let u = (x as f32 + 0.5 - cx) / r;
        let d = ((1.0 - u * u).max(0.0).sqrt() * ry) as i32;
        for y in 0..d {
            let c = s.get(x, base - ry as i32 + y);
            s.set(x, base + y, if y >= d - 1 { b.pedra[0] } else { c });
        }
    }
    // Aro da boca e a água lá no fundo.
    oval(&mut s, cx, topo as f32, r + 1.0, ry + 1.0, &b.pedra, |u, w| if u + w < -0.2 { 4 } else if u > 0.5 { 2 } else { 3 });
    oval(&mut s, cx, topo as f32 + 0.5, r - m.f(5.0), ry - m.f(2.6), &b.pedra, |_, _| 0);
    oval(&mut s, cx, topo as f32 + m.f(2.0), r - m.f(7.0), ry - m.f(4.4), &b.agua, |u, w| if u < 0.1 && w > 0.1 { 2 } else { 0 });
    if m.fino() {
        for i in 0..14 {
            let a = TAU * i as f32 / 14.0;
            let (x, y) = (cx + a.cos() * (r - m.f(2.2)), topo as f32 + a.sin() * (ry - m.f(1.2)));
            s.set(x as i32, y as i32, b.pedra[1]);
            s.set(x as i32, y as i32 + a.sin().signum() as i32, b.pedra[1]);
        }
    }
    let c = &b.madeira;
    let yt = m.u(20.0);
    for d in [-1.0f32, 1.0] {
        let x = (cx + d * (r - m.f(3.0))) as i32;
        for y in yt..topo + m.u(2.0) {
            for q in -m.m(2.5, 1)..m.m(2.5, 1) {
                s.set(x + q, y, tom(c, if q < 0 { 3 } else { 1 } - (d > 0.0) as i32));
            }
        }
    }
    // Sarilho com corda e balde.
    let ye = m.u(44.0);
    for y in 0..m.m(5.0, 2) {
        for x in (cx - r + m.f(3.0)) as i32..(cx + r - m.f(3.0)) as i32 {
            s.set(x, ye + y, tom(c, if y == 0 { 4 } else if y == m.m(5.0, 2) - 1 { 1 } else { 2 }));
        }
    }
    ret(&mut s, cx as i32 - m.m(4.0, 2), ye - m.m(1.0, 0), cx as i32 + m.m(4.0, 2), ye + m.m(6.0, 3), b.reboco[1]);
    ret(&mut s, cx as i32, ye + m.m(5.0, 2), cx as i32 + m.m(1.0, 1), topo - m.u(9.0), b.reboco[2]);
    let bx = cx as i32;
    for y in 0..m.m(9.0, 4) {
        let l = m.m(5.0, 2) - y * m.m(1.6, 0) / m.m(9.0, 4);
        for x in -l..l {
            s.set(bx + x, topo - m.u(10.0) + y, tom(c, if y == 0 || y == m.m(6.0, 3) { 1 } else if x < 0 { 3 } else { 2 }));
        }
    }
    telhado_agua(&mut s, m, cx, m.u(4.0), m.u(30.0), m.f(20.0), m.f(38.0), &b.telha.clone());
    posto(m, s, cx, base as f32 + m.f(8.0), 33.0, (28.0, 22.0))
}

/// Água de telhado vista de frente: trapézio de telhas com beiral, cumeeira clara e sombra embaixo.
#[allow(clippy::too_many_arguments)]
pub fn telhado_agua(s: &mut Sprite, m: &Mao, cx: f32, y0: i32, y1: i32, meia0: f32, meia1: f32, c: &[u8]) {
    let (w, h) = (m.m(7.0, 4), m.m(6.0, 3));
    let beira = m.m(3.0, 1);
    for y in y0..y1 {
        let t = (y - y0) as f32 / (y1 - y0) as f32;
        let l = lerp(meia0, meia1, t);
        for x in (cx - l).round() as i32..(cx + l).round() as i32 {
            // As fiadas convergem para o alto, como a própria água.
            let u = (x as f32 + 0.5 - cx) / l;
            let a = (u * meia1) as i32 + 400;
            let k = telha(a, y - y0, w, h, 2, m.sd);
            let k = if y < y0 + beira { 3 } else if u < -0.93 { k + 1 } else if u > 0.80 { k - 1 } else { k };
            s.set(x, y, tom(c, if y >= y1 - 1 { 0 } else { k }));
        }
    }
}

pub fn banco(m: &Mao, _: usize) -> Arte {
    let mut s = m.tela(72.0, 40.0);
    let c = &m.b.madeira;
    let base = m.u(33.0);
    let (x0, x1) = (m.u(8.0), m.u(64.0));
    for x in [x0 + m.u(4.0), x1 - m.u(9.0)] {
        ret(&mut s, x, m.u(8.0), x + m.m(5.0, 2), base, tom(c, 1));
        ret(&mut s, x, m.u(8.0), x + m.m(2.0, 1), base, tom(c, 2));
    }
    for (y, h, k) in [(m.u(6.0), m.m(6.0, 3), 3), (m.u(20.0), m.m(4.0, 2), 4), (m.u(24.0), m.m(4.0, 2), 2)] {
        tabuas(&mut s, rect(x0, y, x1, y + h), c, h, false, k, m.sd ^ y as u32);
    }
    posto(m, s, m.f(36.0), base as f32, 30.0, (28.0, 10.0))
}

pub fn lenha(m: &Mao, _: usize) -> Arte {
    let mut s = m.tela(72.0, 48.0);
    let base = m.f(41.0);
    let r = m.f(6.4);
    // Pilha: toras de topo, em fileiras encaixadas.
    for (j, n) in [4, 3, 2].into_iter().enumerate() {
        for i in 0..n {
            let x = m.f(36.0) + (i as f32 - (n - 1) as f32 / 2.0) * r * 2.05;
            let y = base - r - j as f32 * r * 1.74;
            let c = &m.b.madeira;
            oval(&mut s, x, y, r, r, c, |u, w| if u + w > 0.4 { 0 } else { 1 });
            oval(&mut s, x - 0.3, y - 0.3, r - m.f(1.8).max(1.0), r - m.f(1.8).max(1.0), c, |u, w| {
                let d = (u * u + w * w).sqrt();
                if d < 0.24 { 2 } else if m.fino() && (0.55..0.72).contains(&d) { 3 } else { 4 - (u + w > 0.7) as i32 }
            });
        }
    }
    posto(m, s, m.f(36.0), base, 28.0, (27.0, 11.0))
}

pub fn feno(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(64.0, 52.0);
    let b = m.b;
    let base = m.f(44.0);
    let c = [b.madeira[2], b.ouro[0], b.madeira[4], b.ouro[1], b.ouro[2]];
    if v == 0 {
        // Fardo redondo deitado: espiral na ponta, palha comprida no corpo.
        let (r, x0, x1) = (m.f(16.0), m.f(20.0), m.f(48.0));
        for y in 0..(r * 2.0) as i32 {
            let u = (y as f32 + 0.5) / r - 1.0;
            // A ponta de trás acompanha a mesma elipse da frente.
            for x in x0 as i32..(x1 + r * 0.45 * (1.0 - u * u).max(0.0).sqrt()) as i32 {
                let h = hash(x / m.m(5.0, 3), y / 2, m.sd);
                let k = if u < -0.6 { 4 } else if u < 0.1 { 3 } else if u < 0.7 { 2 } else { 1 };
                let cinta = (x - x0 as i32) % m.m(14.0, 7) == m.m(8.0, 4);
                s.set(x, (base - r * 2.0) as i32 + y, tom(&c, if cinta { 0 } else if h < 0.22 { k - 1 } else if h > 0.86 { k + 1 } else { k }));
            }
        }
        oval(&mut s, x0, base - r, r * 0.62, r, &c, |u, w| {
            let (d, a) = ((u * u + w * w).sqrt(), w.atan2(u) / TAU);
            if (d * 3.2 - a).rem_euclid(1.0) < 0.28 { 1 } else if u + w < -0.4 { 4 } else { 3 }
        });
    } else {
        let (x0, x1, y0, ym) = (m.u(9.0), m.u(55.0), m.u(14.0), m.u(24.0));
        for y in y0..base as i32 {
            for x in x0..x1 {
                let h = hash(x / m.m(5.0, 3), y / 2, m.sd);
                let k = if y < ym { 4 } else if x > x1 - m.u(8.0) { 2 } else { 3 };
                let cinta = [m.u(20.0), m.u(42.0)].contains(&x);
                s.set(x, y, tom(&c, if cinta { 0 } else if y == ym { 1 } else if h < 0.24 { k - 1 } else { k }));
            }
        }
    }
    posto(m, s, m.f(32.0), base, 24.0, (22.0, 13.0))
}

pub fn espantalho(m: &Mao, _: usize) -> Arte {
    let mut s = m.tela(76.0, 96.0);
    let b = m.b;
    let (cx, base) = (m.f(38.0), m.u(89.0));
    let c = &b.madeira;
    for y in m.u(20.0)..base {
        ret(&mut s, cx as i32 - m.m(2.0, 1), y, cx as i32 + m.m(2.0, 1), y + 1, tom(c, 2));
        s.set(cx as i32 - m.m(2.0, 1), y, tom(c, 3));
    }
    // Braços de palha, camisa remendada, cabeça de saco e chapéu.
    let palha = [b.ouro[0], b.madeira[4], b.ouro[1], b.ouro[2]];
    for d in [-1.0f32, 1.0] {
        for i in 0..m.u(8.0) {
            for q in 0..m.m(7.0, 3) {
                if hash(i, q, m.sd) > i as f32 / m.f(12.0) {
                    s.set((cx + d * (m.f(24.0) + i as f32)) as i32, m.u(36.0) + q, tom(&palha, 1 + (q + i) % 3));
                }
            }
        }
        for i in 0..m.u(17.0) {
            for q in 0..m.m(10.0, 5) {
                let k = if q < 2 { 2 } else if q > m.m(10.0, 5) - 3 { 0 } else { 1 };
                s.set((cx + d * (m.f(8.0) + i as f32)) as i32, m.u(34.0) + q, tom(&b.verm[..2], if d > 0.0 { k - 1 } else { k }));
            }
        }
    }
    for y in m.u(33.0)..m.u(64.0) {
        let l = m.f(10.0) + (y - m.u(33.0)) as f32 * 0.10;
        for x in (cx - l) as i32..(cx + l) as i32 {
            let u = (x as f32 - cx) / l;
            let xadrez = (x / m.m(4.0, 2) + y / m.m(4.0, 2)) % 2 == 0;
            s.set(x, y, tom(&[b.escuro[b.verm[0] as usize], b.verm[0], b.verm[1], b.telha[2]], if u > 0.55 { 1 } else if xadrez { 2 } else { 1 + (u < -0.5) as i32 }));
        }
    }
    ret(&mut s, cx as i32 + m.u(1.0), m.u(46.0), cx as i32 + m.u(7.0), m.u(52.0), b.agua[1]);
    for i in 0..m.u(20.0) {
        let h = 3 + (hash(i, 7, m.sd) * m.f(6.0)) as i32;
        for q in 0..h {
            s.set((cx - m.f(10.0)) as i32 + i, m.u(63.0) + q, tom(&palha, (i + q) % 4));
        }
    }
    let r = [b.reboco[0], b.reboco[1], b.reboco[2], b.reboco[3]];
    oval(&mut s, cx, m.f(25.0), m.f(8.4), m.f(8.6), &r, |u, w| if u + w > 0.6 { 1 } else if u + w < -0.5 { 3 } else { 2 });
    for d in [-3.0, 3.0] {
        let p = m.m(2.0, 1);
        ret(&mut s, (cx + m.f(d)) as i32 - p / 2, m.u(24.0), (cx + m.f(d)) as i32 - p / 2 + p, m.u(24.0) + p, c[0]);
    }
    for i in -m.u(4.0)..=m.u(4.0) {
        s.set(cx as i32 + i, m.u(30.0) - (i * i) / m.m(8.0, 4), c[0]);
    }
    oval(&mut s, cx, m.f(18.0), m.f(15.0), m.f(3.4), &palha, |u, w| if u + w < 0.0 { 2 } else { 0 });
    for y in m.u(6.0)..m.u(18.0) {
        let l = m.f(5.0) + (y - m.u(6.0)) as f32 * 0.30;
        for x in (cx - l) as i32..(cx + l) as i32 {
            let u = (x as f32 - cx) / l;
            s.set(x, y, if y >= m.u(14.0) && y < m.u(17.0) { b.verm[0] } else { tom(&palha, if u < -0.2 { 3 } else if u < 0.5 { 2 } else { 1 }) });
        }
    }
    posto(m, s, cx, base as f32, 9.0, (6.0, 5.0))
}
