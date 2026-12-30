//! Pedra lavrada: pilares, arco, estátuas, túmulos, mausoléu, fonte e menires.
use super::natureza::rocha;
use super::pincel::*;
use super::Arte;
use crate::arte::*;
use pf_core::{dither::hash, Rect, Sprite};
use std::f32::consts::TAU;

fn posto(m: &Mao, mut s: Sprite, cx: f32, base: f32, sombra: f32, solido: Vec<Rect>) -> Arte {
    m.contorno(&mut s);
    let s = if sombra > 0.0 { m.com_sombra(&s, cx, base, m.f(sombra), m.f(sombra * 0.27)) } else { s };
    Arte::nova(vec![s], 0, (cx.round() as i32, base.round() as i32), solido)
}

fn pe(m: &Mao, cx: f32, base: f32, dx: f32, dy: f32) -> Rect {
    let (x, y) = (cx.round() as i32, base.round() as i32);
    rect(x - m.m(dx, 2), y - m.m(dy, 2), x + m.m(dx, 2), y + m.m(1.0, 1))
}

/// Hera que desce em ramos pela pedra a partir de `topo`. O ramo nasce cheio, serpenteia e afina; as folhas saem em
/// pares alternados, claras do lado da luz.
fn hera(s: &mut Sprite, m: &Mao, x0: i32, x1: i32, topo: impl Fn(i32) -> i32, comp: f32, chance: f32) {
    if m.b.musgo().is_none() {
        return;
    }
    let c = if m.b.neve() { &m.b.grama } else { &m.b.folha };
    let passo = m.m(5.0, 3);
    let pedra = s.clone();
    for g in 0..(x1 - x0 + passo - 1) / passo {
        if hash(g, 2, m.sd ^ 0x8E) > chance {
            continue;
        }
        let x = x0 + g * passo + passo / 2;
        let n = (m.f(comp) * (0.35 + 0.65 * hash(g, 3, m.sd ^ 0x8E))).max(3.0);
        for i in 0..n as i32 {
            let t = i as f32 / n;
            let eixo = x + (zz(i as f32 / m.f(7.0), m.sd ^ g as u32) * m.f(1.6) * t).round() as i32;
            let meia = lerp(m.f(3.4), 0.0, t.powf(1.5)).round() as i32;
            // De duas em duas linhas a folha pula de lado.
            let salto = (i / 2 + g) % 2 * 2 - 1;
            let y = topo(x) + i;
            for q in -meia - (salto < 0) as i32..=meia + (salto > 0) as i32 {
                if !pedra.opaque(eixo + q, y) {
                    continue;
                }
                let ponta = q == -meia - 1 || q == meia + 1;
                let f = hash((eixo + q + i / 2 % 2) / 2, i / 2, m.sd ^ 0x2D ^ g as u32);
                let k = if t > 0.86 { 1 } else if ponta { if q < 0 { 3 } else { 1 } } else if f < 0.22 { 1 } else if q < 0 && f > 0.55 { 3 } else if f > 0.93 { 4 } else { 2 };
                s.set(eixo + q, y, tom(c, k));
            }
            // Fio de sombra à direita, na pedra: a hera tem espessura.
            let q = eixo + meia + 1 + (salto > 0) as i32;
            if pedra.opaque(q, y) && m.fino() && i % 4 < 3 {
                s.set(q, y, c[0]);
            }
        }
    }
}

/// Fuste canelado com anel no alto e base em degraus. `topo` é onde a pedra acaba (quebrada ou no capitel).
fn fuste(s: &mut Sprite, m: &Mao, cx: f32, base: i32, topo: i32, r: f32, quebrado: bool) {
    let c = &m.b.pedra;
    let sd = m.sd;
    let n = if m.fino() { 5.0 } else { 3.0 };
    cilindro(s, cx, topo, base - m.u(12.0), |_| r, c, 3, |x, y, u| {
        if quebrado && ((y - topo) as f32) < m.f(9.0) * hash((x + 60) / m.m(4.0, 2), 5, sd) + (u + 1.0) * m.f(3.0) {
            return -99;
        }
        let f = ((u.clamp(-1.0, 1.0).asin() / 1.5708 + 1.0) * 0.5 * n).fract();
        let junta = (y - base + 400) % m.m(26.0, 13) == 0;
        let lasca = hash(x / 3, y / 4, sd) < 0.05;
        if junta { -2 } else if f < 0.22 { -1 } else if lasca { -1 } else if f > 0.55 && f < 0.75 { 1 } else { 0 }
    });
    if quebrado {
        // Tira o que ficou marcado como ausente: `tom` prendeu em 0, então apaga pela mesma conta.
        for y in topo..topo + m.u(16.0) {
            for x in (cx - r) as i32 - 1..=(cx + r) as i32 + 1 {
                let u = (x as f32 + 0.5 - cx) / r;
                let q = m.f(9.0) * hash((x + 60) / m.m(4.0, 2), 5, sd) + (u + 1.0) * m.f(3.0);
                let d = (y - topo) as f32;
                if d < q {
                    s.set(x, y, 0);
                } else if d < q + m.f(3.0).max(1.0) && s.opaque(x, y) {
                    s.set(x, y, tom(c, 4));
                }
            }
        }
    }
    // Base: toro redondo sobre plinto quadrado.
    cilindro(s, cx, base - m.u(13.0), base - m.u(8.0), |_| r + m.f(2.6), c, 3, |_, y, _| if y == base - m.u(13.0) { 1 } else if y == base - m.u(8.0) - 1 { -2 } else { 0 });
    placa(s, rect((cx - r - m.f(5.0)) as i32, base - m.u(8.0), (cx + r + m.f(5.0)) as i32, base), c, 3);
    for x in (cx + r * 0.3) as i32..(cx + r + m.f(5.0)) as i32 {
        for y in base - m.u(8.0) + 1..base - 1 {
            s.set(x, y, tom(c, 2));
        }
    }
}

fn capitel(s: &mut Sprite, m: &Mao, cx: f32, y: i32, r: f32) {
    let c = &m.b.pedra;
    cilindro(s, cx, y + m.u(7.0), y + m.u(13.0), |q| r + m.f(1.0) + (y + m.u(13.0) - q) as f32 * 0.5, c, 3, |_, q, _| if q == y + m.u(13.0) - 1 { -2 } else { 0 });
    placa(s, rect((cx - r - m.f(5.0)) as i32, y, (cx + r + m.f(5.0)) as i32, y + m.u(7.0)), c, 3);
    if m.fino() {
        // Volutas.
        for d in [-1.0f32, 1.0] {
            let x = cx + d * (r + m.f(1.0));
            elipse(s, x, y as f32 + m.f(8.0), m.f(3.6), m.f(3.2), c[if d < 0.0 { 4 } else { 2 }]);
            elipse(s, x, y as f32 + m.f(8.0), m.f(1.5), m.f(1.4), c[0]);
        }
    }
}

pub fn pilar(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(52.0, 116.0);
    let (cx, base) = (m.f(26.0), m.u(108.0));
    let r = m.f(9.0);
    fuste(&mut s, m, cx, base, m.u(18.0), r, false);
    capitel(&mut s, m, cx, m.u(8.0), r);
    if v == 1 {
        hera(&mut s, m, m.u(11.0), m.u(41.0), |_| m.u(8.0), 44.0, 0.6);
    }
    posto(m, s, cx, base as f32, 17.0, vec![pe(m, cx, base as f32, 14.0, 10.0)])
}

pub fn pilar_quebrado(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(84.0, 84.0);
    let (cx, base) = (m.f(34.0), m.u(76.0));
    let alto = [52.0, 34.0][v];
    fuste(&mut s, m, cx, base, base - m.u(alto), m.f(9.0), true);
    hera(&mut s, m, m.u(24.0), m.u(44.0), |_| base - m.u(alto - 6.0), 24.0, 0.6);
    // Pedaço caído ao lado.
    let (x, y) = (m.f([62.0, 60.0][v]), base as f32 - m.f(3.0));
    for (i, (dx, dy, rx, ry)) in [(0.0, -2.0, 8.0, 6.0), (9.0, 2.0, 4.4, 3.4), (-9.0, 2.5, 4.0, 3.0)].into_iter().enumerate() {
        rocha(&mut s, m, m.sd ^ (i as u32 * 7), x + m.f(dx), y + m.f(dy), m.f(rx).max(2.0), m.f(ry).max(1.8));
    }
    let b = base as f32;
    posto(m, s, cx, b, 17.0, vec![pe(m, cx, b, 14.0, 10.0), pe(m, x, b, 7.0, 7.0)])
}

pub fn escombros(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(76.0, 44.0);
    let base = m.f(37.0);
    // Tambor de coluna tombado e lajes partidas.
    if v == 0 {
        let (r, x0, x1) = (m.f(10.0), m.f(20.0), m.f(48.0));
        let cy = base - r;
        for y in (cy - r) as i32..(cy + r) as i32 {
            let u = (y as f32 + 0.5 - cy) / r;
            let e = r * 0.42 * (1.0 - u * u).max(0.0).sqrt();
            for x in x0 as i32..(x1 + e) as i32 {
                let f = ((u.clamp(-1.0, 1.0).asin() / 1.5708 + 1.0) * 2.0).fract();
                let k = if u < -0.5 { 4 } else if u < 0.1 { 3 } else if u < 0.6 { 2 } else { 1 };
                s.set(x, y, tom(&m.b.pedra, if f < 0.22 { k - 1 } else { k }));
            }
        }
        oval(&mut s, x0, cy, r * 0.42, r, &m.b.pedra, |u, w| if u + w < 0.0 { 4 } else { 3 });
        oval(&mut s, x0, cy, r * 0.12, r * 0.28, &m.b.pedra, |_, _| 1);
    }
    let l: &[(f32, f32, f32, f32)] = [&[(60.0, 30.0, 7.0, 6.0), (10.0, 34.0, 4.4, 3.6)][..], &[(26.0, 26.0, 13.0, 10.0), (47.0, 29.0, 9.0, 7.6), (60.0, 33.0, 5.0, 4.0), (12.0, 33.0, 4.4, 3.6)][..]][v];
    for (i, &(x, y, rx, ry)) in l.iter().enumerate() {
        rocha(&mut s, m, m.sd ^ (i as u32 * 11), m.f(x), m.f(y), m.f(rx).max(2.2), m.f(ry).max(1.9));
    }
    posto(m, s, m.f(38.0), base, 28.0, vec![pe(m, m.f(36.0), base, 24.0, 12.0)])
}

/// Arco em ruína: passa-se por baixo dele.
pub fn arco(m: &Mao, _: usize) -> Arte {
    let mut s = m.tela(136.0, 132.0);
    let c = &m.b.pedra;
    let base = m.u(122.0);
    let (xe, xd) = (m.f(26.0), m.f(110.0));
    let (cx, cy) = (m.f(68.0), m.f(56.0));
    let (r0, r1) = (m.f(33.0), m.f(51.0));
    // Aduelas do arco, com um trecho caído do lado direito.
    for y in 0..cy as i32 {
        for x in 0..s.w as i32 {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let d = (dx * dx + dy * dy).sqrt();
            if d < r0 || d > r1 {
                continue;
            }
            let a = dy.atan2(dx) + std::f32::consts::PI;
            let n = a / std::f32::consts::PI * 11.0;
            if (6.0..8.0).contains(&n.floor()) && hash(n as i32, (d / m.f(5.0)) as i32, m.sd) < 0.9 || n.floor() == 8.0 && d > (r0 + r1) / 2.0 {
                continue;
            }
            let junta = n.fract() * d * 0.29 < 1.1;
            let k = if junta { 0 } else if d > r1 - m.f(2.0).max(1.0) { 4 } else if d < r0 + m.f(2.0).max(1.0) { 1 } else if hash(n as i32, 3, m.sd) < 0.3 { 2 } else { 3 };
            s.set(x, y, tom(c, if dx > 0.0 && k > 1 { k - 1 } else { k }));
        }
    }
    for (x, alto) in [(xe, cy as i32), (xd, cy as i32)] {
        let l = m.u(9.0);
        alvenaria(&mut s, rect(x as i32 - l, alto - m.u(2.0), x as i32 + l, base - m.u(8.0)), c, m.m(11.0, 5), 3, m.sd ^ x as u32);
        for y in alto..base - m.u(8.0) {
            for q in x as i32 + l - m.m(4.0, 2)..x as i32 + l {
                let p = c.iter().position(|&i| i == s.get(q, y)).unwrap_or(2);
                s.set(q, y, tom(c, p as i32 - 1));
            }
        }
        placa(&mut s, rect(x as i32 - l - m.u(3.0), alto - m.u(5.0), x as i32 + l + m.u(3.0), alto + m.u(1.0)), c, 3);
        placa(&mut s, rect(x as i32 - l - m.u(4.0), base - m.u(8.0), x as i32 + l + m.u(4.0), base), c, 3);
    }
    hera(&mut s, m, m.u(16.0), m.u(60.0), |_| m.u(8.0), 60.0, 0.5);
    let b = base as f32;
    posto(m, s, cx, b, 0.0, vec![pe(m, xe, b, 13.0, 10.0), pe(m, xd, b, 13.0, 10.0)])
}

fn pedestal(s: &mut Sprite, m: &Mao, cx: i32, base: i32, meia: i32, alt: i32) {
    let c = &m.b.pedra;
    placa(s, rect(cx - meia - m.u(4.0), base - m.u(6.0), cx + meia + m.u(4.0), base), c, 3);
    placa(s, rect(cx - meia, base - alt + m.u(5.0), cx + meia, base - m.u(6.0)), c, 2);
    placa(s, rect(cx - meia - m.u(3.0), base - alt, cx + meia + m.u(3.0), base - alt + m.u(5.0)), c, 3);
    // Placa com o nome, só sugerido.
    let (a, y) = (meia - m.u(5.0), base - alt + m.u(9.0));
    placa(s, rect(cx - a, y, cx + a, y + m.m(9.0, 4)), &m.b.ouro, 1);
    for i in 0..if m.fino() { 2 } else { 1 } {
        ret(s, cx - a + m.u(3.0), y + m.u(3.0) + i * 3, cx + a - m.u(3.0) - i * m.u(4.0), y + m.u(3.0) + i * 3 + 1, m.b.madeira[0]);
    }
}

/// Estátua: cavaleiro apoiado na espada (a) ou figura de manto com lanterna (b).
pub fn estatua(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(72.0, 128.0);
    let c = &m.b.pedra;
    let (cx, base) = (m.f(36.0), m.u(119.0));
    pedestal(&mut s, m, cx as i32, base, m.u(20.0), m.u(28.0));
    let pes = m.f(92.0);
    // Capa: massa atrás, aberta embaixo, com pregas verticais.
    let ombro = m.f(34.0);
    for y in ombro as i32..pes as i32 {
        let t = (y as f32 - ombro) / (pes - ombro);
        let l = m.f(lerp(12.0, [16.0, 18.0][v], t.powf(1.4)));
        for x in (cx - l) as i32..=(cx + l) as i32 {
            let u = (x as f32 + 0.5 - cx) / l;
            let prega = ((u * 2.6 + t * 0.5) + 6.0).fract();
            let k = if u < -0.55 { 3 } else if u < 0.35 { 2 } else { 1 };
            s.set(x, y, tom(c, if prega < 0.18 { k - 1 } else if prega > 0.8 && u < 0.3 { k + 1 } else { k }));
        }
    }
    if v == 0 {
        // Pernas, saiote e peito de armadura.
        for d in [-1.0f32, 1.0] {
            cilindro(&mut s, cx + d * m.f(5.4), m.f(66.0) as i32, pes as i32, |_| m.f(4.4), c, 3, |_, y, _| if y == m.u(78.0) { -2 } else { 0 });
            placa(&mut s, rect((cx + d * m.f(5.6) - m.f(5.4)) as i32, pes as i32 - m.u(4.0), (cx + d * m.f(5.6) + m.f(5.4)) as i32, pes as i32), c, 3);
        }
        for y in m.u(56.0)..m.u(69.0) {
            let l = m.f(9.5) + (y - m.u(56.0)) as f32 * 0.16;
            for x in (cx - l) as i32..=(cx + l) as i32 {
                let k = if (x - cx as i32 + 60) % m.m(5.0, 3) == 0 { 1 } else if (x as f32) < cx { 3 } else { 2 };
                s.set(x, y, tom(c, k));
            }
        }
        oval(&mut s, cx, m.f(46.0), m.f(11.5), m.f(13.0), c, |u, w| if u + w * 0.7 < -0.6 { 4 } else if u < 0.15 { 3 } else { 2 });
        for y in m.u(36.0)..m.u(57.0) {
            s.set(cx as i32, y, tom(c, 1));
        }
        // Ombreiras e braços que descem para o punho da espada.
        for d in [-1.0f32, 1.0] {
            tronco(&mut s, m.sd, &[(cx + d * m.f(12.0), m.f(40.0), m.f(3.8)), (cx + d * m.f(11.0), m.f(51.0), m.f(3.2)), (cx + d * m.f(2.0), m.f(55.0), m.f(2.8))], &c[1..]);
            oval(&mut s, cx + d * m.f(12.0), m.f(37.0), m.f(6.0), m.f(5.0), c, |u, w| if u + w < -0.4 { 4 } else if u + w < 0.5 { 3 } else { 1 });
        }
        // Espada: punho nas mãos, lâmina até o chão.
        for y in m.u(48.0)..pes as i32 {
            let l = if y < m.u(58.0) { m.m(1.6, 1) } else { m.m(3.0, 1) };
            for q in -l..l.max(1) {
                s.set(cx as i32 + q, y, tom(c, if q < 0 { 4 } else { 1 }));
            }
        }
        placa(&mut s, rect(cx as i32 - m.u(8.0), m.u(58.0), cx as i32 + m.u(8.0), m.u(58.0) + m.m(3.0, 1)), c, 3);
        // Elmo com fenda e penacho.
        oval(&mut s, cx, m.f(24.0), m.f(8.0), m.f(9.4), c, |u, w| if u + w < -0.5 { 4 } else if u < 0.25 { 3 } else { 2 });
        ret(&mut s, (cx - m.f(5.4)) as i32, m.u(24.0), (cx + m.f(5.4)) as i32, m.u(24.0) + m.m(2.0, 1), c[0]);
        ret(&mut s, cx as i32, m.u(24.0), cx as i32 + 1, m.u(31.0), c[0]);
        for i in 0..m.u(12.0) {
            let y = m.f(14.0) - m.f(5.0) * (i as f32 / m.f(12.0) * 3.0).sin();
            ret(&mut s, (cx - m.f(3.0)) as i32 + i, y as i32, (cx - m.f(3.0)) as i32 + i + 1, y as i32 + m.m(5.0, 2), tom(c, if i % 3 == 0 { 2 } else { 4 }));
        }
    } else {
        // Capuz fundo, mãos juntas e a lanterna acesa.
        oval(&mut s, cx, m.f(26.0), m.f(10.0), m.f(12.0), c, |u, w| if u + w < -0.5 { 4 } else if u < 0.3 { 3 } else { 1 });
        oval(&mut s, cx + m.f(0.6), m.f(29.0), m.f(5.8), m.f(7.4), c, |_, _| 0);
        for d in [-1.0f32, 1.0] {
            tronco(&mut s, m.sd, &[(cx + d * m.f(11.0), m.f(42.0), m.f(4.6)), (cx + d * m.f(10.0), m.f(54.0), m.f(4.4)), (cx + d * m.f(3.0), m.f(58.0), m.f(3.4))], &c[1..]);
        }
        let (x, y) = (cx as i32, m.u(60.0));
        ret(&mut s, x - m.m(4.0, 2), y, x + m.m(4.0, 2), y + m.m(12.0, 5), c[1]);
        ret(&mut s, x - m.m(3.0, 1), y + m.m(2.0, 1), x + m.m(3.0, 1), y + m.m(10.0, 4), m.b.ouro[1]);
        ret(&mut s, x - m.m(1.0, 1), y + m.m(3.0, 1), x + m.m(1.0, 1), y + m.m(8.0, 3), m.b.ouro[2]);
    }
    let b = base as f32;
    posto(m, s, cx, b, 27.0, vec![pe(m, cx, b, 24.0, 15.0)])
}

pub fn tumulo(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(52.0, 64.0);
    let c = &m.b.pedra;
    let (cx, base) = (m.f(26.0), m.u(56.0));
    let sd = m.sd;
    let risco = |x: i32, y: i32| if hash(x / 4, y / 3, sd) < 0.08 { -1 } else { 0 };
    match v {
        0 | 3 => {
            // Lápide de topo redondo, com espessura à direita.
            let (l, topo) = (m.f(13.0), m.f(8.0));
            for (des, frente) in [(m.f(3.4).max(1.0), false), (0.0, true)] {
                for y in topo as i32..base - m.u(5.0) {
                    let dy = (y as f32 + 0.5 - topo) / l;
                    let meia = if dy < 1.0 { l * (1.0 - (1.0 - dy).powi(2)).max(0.0).sqrt() } else { l };
                    for x in (cx - meia + des) as i32..(cx + meia + des) as i32 {
                        let u = (x as f32 + 0.5 - cx - des) / l;
                        // Quina lascada na variante velha.
                        if v == 3 && u > 0.1 && dy < 1.0 + zz(u * 4.0, sd) * 0.3 {
                            continue;
                        }
                        let borda = meia - (x as f32 + 0.5 - cx - des).abs() < m.f(2.0).max(1.0) || dy < 0.14;
                        s.set(x, y, tom(c, if !frente { 1 } else if borda { if u < 0.2 { 4 } else { 2 } } else { 3 + risco(x, y) }));
                    }
                }
            }
            for (i, (a, y)) in [(6.0, 22.0), (8.0, 27.0), (7.0, 32.0)].into_iter().enumerate() {
                ret(&mut s, (cx - m.f(a)) as i32, m.u(y), (cx + m.f(a - i as f32)) as i32, m.u(y) + m.m(1.6, 1), c[1]);
            }
        }
        1 => {
            let e = m.m(4.6, 2);
            let x = cx as i32;
            for (d, k) in [(m.m(3.0, 1), 1), (0, 3)] {
                for r in [rect(x - e + d, m.u(6.0), x + e + d, base - m.u(5.0)), rect(x - m.u(14.0) + d, m.u(17.0), x + m.u(14.0) + d, m.u(17.0) + e * 2)] {
                    if k == 1 {
                        ret(&mut s, r.x0, r.y0, r.x1, r.y1, c[1]);
                    } else {
                        placa(&mut s, r, c, 3);
                    }
                }
            }
            // Miolo sem emenda entre os braços.
            ret(&mut s, x - e + 1, m.u(17.0) - 1, x + e - 1, m.u(17.0) + e * 2 + 1, c[3]);
            oval(&mut s, cx, m.f(17.0) + e as f32, m.f(3.0).max(1.2), m.f(3.0).max(1.2), c, |u, w| if u + w < 0.0 { 4 } else { 1 });
        }
        _ => {
            // Laje inclinada, com a terra subida no pé.
            poligono(&mut s, &[(m.f(12.0), m.f(16.0)), (m.f(32.0), m.f(9.0)), (m.f(41.0), base as f32 - m.f(4.0)), (m.f(17.0), base as f32 - m.f(3.0))], |x, y| tom(c, 3 + risco(x, y)));
            poligono(&mut s, &[(m.f(32.0), m.f(9.0)), (m.f(36.0), m.f(11.0)), (m.f(45.0), base as f32 - m.f(4.0)), (m.f(41.0), base as f32 - m.f(4.0))], |_, _| c[1]);
            linha(&mut s, m.f(12.0), m.f(16.0), m.f(32.0), m.f(9.0), c[4]);
            linha(&mut s, m.f(12.0), m.f(16.0), m.f(17.0), base as f32 - m.f(4.0), c[4]);
            for (y, a) in [(22.0, 15.0), (28.0, 13.0), (34.0, 14.0)] {
                linha(&mut s, m.f(19.0), m.f(y + 2.0), m.f(19.0 + a), m.f(y - 2.0), c[1]);
            }
        }
    }
    hera(&mut s, m, m.u(12.0), m.u(42.0), |_| m.u(9.0), 18.0, 0.34);
    // Terra revolvida e um capinzinho no pé.
    let g = &m.b.grama;
    for i in 0..m.u(34.0) {
        let x = m.u(9.0) + i;
        let h = m.f(3.0) + m.f(3.0) * hash(i / 2, 6, sd);
        for y in 0..h as i32 {
            s.set(x, base - 1 - y, tom(g, if y as f32 > h - 2.0 { 3 } else { 1 + (i % 3 == 0) as i32 }));
        }
    }
    let b = base as f32;
    posto(m, s, cx, b, 17.0, vec![pe(m, cx, b, 15.0, 9.0)])
}

pub fn mausoleu(m: &Mao, _: usize) -> Arte {
    let mut s = m.tela(196.0, 206.0);
    let c = &m.b.pedra;
    let (cx, base) = (m.u(98.0), m.u(192.0));
    let (x0, x1) = (m.u(20.0), m.u(176.0));
    let y1 = m.u(84.0);
    alvenaria(&mut s, rect(x0, y1, x1, base - m.u(12.0)), c, m.m(13.0, 6), 2, m.sd);
    for y in y1..y1 + m.u(12.0) {
        for x in x0..x1 {
            let p = c.iter().position(|&i| i == s.get(x, y)).unwrap_or(2) as i32;
            s.set(x, y, tom(c, p - 1));
        }
    }
    // Telhado: as duas águas de laje fogem para o fundo, e por isso sobem na tela atrás do frontão.
    let (aba, alto, fuga) = (m.u(8.0), m.f(38.0), m.f(30.0));
    let l = (x1 - x0) as f32 / 2.0 + aba as f32;
    let beiral = |x: i32| alto + (x as f32 + 0.5 - cx as f32).abs() / l * (y1 as f32 - alto);
    for x in x0 - aba..x1 + aba {
        let d = (x as f32 + 0.5 - cx as f32).abs() as i32;
        let yb = beiral(x);
        for y in (yb - fuga) as i32..yb as i32 + 1 {
            let k = telha((yb - y as f32) as i32 + 1000, d, m.m(17.0, 7), m.m(14.0, 6), 2, m.sd ^ 9);
            s.set(x, y, tom(c, if x < cx { k + (k == 2) as i32 } else { k }));
        }
    }
    for y in (alto - fuga) as i32..alto as i32 {
        for q in -m.m(3.0, 1)..=m.m(3.0, 1) {
            s.set(cx + q, y + q.abs() / 2, tom(c, if q < 0 { 4 } else if q == 0 { 3 } else { 1 }));
        }
    }
    poligono(&mut s, &[(x0 as f32 - m.f(8.0), y1 as f32), (cx as f32, m.f(38.0)), (x1 as f32 + m.f(8.0), y1 as f32)], |x, y| {
        let l = (x1 - x0) as f32 / 2.0 + m.f(8.0);
        let d = (x as f32 - cx as f32).abs() / l * m.f(46.0);
        let prof = (y as f32 - m.f(38.0)) - d;
        tom(c, if prof < m.f(3.0).max(1.0) { 4 } else if prof < m.f(8.0) { if x < cx { 3 } else { 2 } } else if prof < m.f(10.0) { 0 } else if hash(x / 6, y / 4, m.sd) < 0.1 { 1 } else { 2 })
    });
    placa(&mut s, rect(x0 - m.u(9.0), y1 - m.u(3.0), x1 + m.u(9.0), y1 + m.u(5.0)), c, 3);
    oval(&mut s, cx as f32, m.f(68.0), m.f(9.0), m.f(9.0), c, |u, w| if u * u + w * w > 0.62 { if u + w < 0.0 { 1 } else { 4 } } else { 1 });
    // Porta de ferro em arco, funda.
    let (l, h) = (m.u(21.0), m.u(86.0));
    let topo = base - m.u(12.0) - h;
    for y in topo..base - m.u(12.0) {
        for x in cx - l - m.u(6.0)..cx + l + m.u(6.0) {
            let dx = (x as f32 + 0.5 - cx as f32).abs();
            let meia = |r: f32| { let dy = (y as f32 + 0.5 - topo as f32 + r - l as f32) / (r + 0.01); if dy < 1.0 { r * (1.0 - (1.0 - dy.max(0.0)).powi(2)).max(0.0).sqrt() } else { r } };
            if dx < meia(l as f32) {
                let barra = (x - cx + 200) % m.m(8.0, 4) < m.m(2.0, 1) || (y - topo) % m.m(30.0, 14) < m.m(2.0, 1);
                s.set(x, y, if barra { c[2] } else { m.b.madeira[0] });
            } else if dx < l as f32 + m.f(6.0) && (y as f32) > topo as f32 + m.f(6.0) || dx < meia(l as f32 + m.f(5.0)) {
                s.set(x, y, tom(c, if x < cx { 4 } else { 3 }));
            }
        }
    }
    s.set(cx, base - m.u(52.0), m.b.ouro[1]);
    // Colunas dos cantos e degraus largos.
    for x in [x0 + m.u(10.0), x1 - m.u(10.0)] {
        cilindro(&mut s, x as f32, y1 + m.u(5.0), base - m.u(12.0), |_| m.f(8.0), c, 3, |_, y, _| if y == y1 + m.u(5.0) { -3 } else { 0 });
        for y in [y1 + m.u(5.0), base - m.u(18.0)] {
            placa(&mut s, rect(x - m.u(11.0), y, x + m.u(11.0), y + m.u(6.0)), c, 3);
        }
    }
    for (i, d) in [0.0, 6.0].into_iter().enumerate() {
        placa(&mut s, rect(x0 - m.u(d), base - m.u(12.0) + i as i32 * m.u(6.0), x1 + m.u(d), base - m.u(6.0) + i as i32 * m.u(6.0)), c, 3);
    }
    let e = m.m(4.0, 2);
    placa(&mut s, rect(cx - e, m.u(5.0), cx + e, m.u(34.0)), c, 3);
    placa(&mut s, rect(cx - m.u(11.0), m.u(11.0), cx + m.u(11.0), m.u(11.0) + 2 * e), c, 3);
    ret(&mut s, cx - e + 1, m.u(11.0) - 1, cx + e - 1, m.u(11.0) + 2 * e + 1, c[3]);
    hera(&mut s, m, x0 - aba, x0 + m.u(52.0), |x| (beiral(x) - fuga) as i32, 58.0, 0.62);
    hera(&mut s, m, x1 - m.u(28.0), x1 + aba, |_| y1 - m.u(3.0), 46.0, 0.7);
    m.contorno(&mut s);
    // Sombra no chão, com o canto em diagonal: segue a luz.
    let mut o = Sprite::new(s.w, s.h);
    let (y, l) = (base as f32, m.f(12.0));
    poligono(&mut o, &[(x0 as f32, y), (x0 as f32 + l, y + m.f(5.0)), (x1 as f32 + l, y + m.f(5.0)), (x1 as f32 + l, y - m.f(12.0)), (x1 as f32, y - m.f(26.0))], |_, _| m.b.sombra[0]);
    o.blit(&s, 0, 0);
    Arte::nova(vec![o], 0, (cx, base), vec![rect(x0 - m.u(4.0), base - m.u(110.0), x1 + m.u(4.0), base)])
}

/// Menir com runa acesa: círculo de pedras.
pub fn menir(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(52.0, 96.0);
    let (cx, base) = (m.f(26.0), m.f(87.0));
    let (alto, rx) = [(72.0, 13.0), (58.0, 14.5), (64.0, 12.0)][v];
    let cy = base - m.f(alto * 0.46);
    rocha(&mut s, m, m.sd, cx, cy, m.f(rx), m.f(alto * 0.54));
    // Runa: traços de luz gravados na face.
    let c = [m.b.agua[2], m.b.agua[4]];
    let g: &[(f32, f32, f32, f32)] = [&[(0.0, -12.0, 0.0, 10.0), (0.0, -12.0, 5.0, -6.0), (0.0, -3.0, 5.0, -8.0)][..], &[(-4.0, -9.0, -4.0, 9.0), (4.0, -9.0, 4.0, 9.0), (-4.0, 3.0, 4.0, -3.0)][..], &[(0.0, -11.0, 0.0, 11.0), (-5.0, -4.0, 0.0, -11.0), (5.0, -4.0, 0.0, -11.0)][..]][v];
    for (k, d) in [(0, 1.0), (1, 0.0)] {
        for &(x0, y0, x1, y1) in g {
            linha(&mut s, cx - m.f(1.0) + m.f(x0) + d, cy + m.f(y0) + d, cx - m.f(1.0) + m.f(x1) + d, cy + m.f(y1) + d, c[k]);
        }
    }
    if let Some(mg) = m.b.musgo() {
        let mg = mg.to_vec();
        assenta(&mut s, &mg, m.f(3.0).max(1.0), 0.5, m.sd);
    }
    posto(m, s, cx, base, rx + 3.0, vec![pe(m, cx, base, rx - 1.0, 9.0)])
}

/// Fonte da praça: bacia redonda, coluna e fios de água em laço de 8 quadros.
pub fn fonte(m: &Mao, _: usize) -> Arte {
    let (w, h) = (136.0, 124.0);
    let (cx, base) = (m.f(68.0), m.f(110.0));
    let (rx, ry) = (m.f(56.0), m.f(22.0));
    let alt = m.f(15.0);
    let c = m.b.pedra.clone();
    let a = m.b.agua.clone();
    let boca = base - ry - alt;
    let quadros = (0..8).map(|q| {
        let f = q as f32 / 8.0;
        let mut s = m.tela(w, h);
        // Parede da bacia, borda e lâmina d'água.
        for x in (cx - rx) as i32..=(cx + rx) as i32 {
            let u = (x as f32 + 0.5 - cx) / rx;
            let d = (1.0 - u * u).max(0.0).sqrt() * ry;
            let (y0, y1) = ((boca + d) as i32, (base - ry + d) as i32);
            let bl = ((u.asin() / 1.5708 + 1.0) * 7.0).fract();
            for y in y0..y1 {
                let k = if u < -0.6 { 3 } else if u < 0.1 { 3 } else if u < 0.6 { 2 } else { 1 };
                s.set(x, y, tom(&c, if y >= y1 - 1 || bl < 0.07 { 0 } else if y < y0 + 2 { k + 1 } else if y > y1 - m.m(4.0, 2) { k - 1 } else { k }));
            }
        }
        oval(&mut s, cx, boca, rx, ry, &c, |u, w| if u + w < -0.3 { 4 } else { 3 });
        let (ax, ay) = (rx - m.f(6.0), ry - m.f(3.4));
        oval(&mut s, cx, boca, ax, ay, &a, |u, w| {
            // Ondas em anéis que se afastam da coluna.
            let d = (u * u + w * w).sqrt();
            let o = (d * 3.0 - f).rem_euclid(1.0);
            if w < -0.55 && d > 0.7 { 0 } else if o < 0.13 && d > 0.3 { 3 } else if o > 0.86 { 1 } else { 2 }
        });
        // Coluna, prato de cima e o fio que transborda.
        cilindro(&mut s, cx, m.u(36.0), boca as i32 + m.u(3.0), |y| m.f(5.4) + if y < m.u(44.0) { m.f(2.0) } else { 0.0 }, &c, 3, |_, y, _| if (y - m.u(36.0)) % m.m(16.0, 8) == 0 { -1 } else { 0 });
        let (py, px) = (m.f(36.0), m.f(21.0));
        for x in (cx - px) as i32..=(cx + px) as i32 {
            let u = (x as f32 + 0.5 - cx) / px;
            let d = (1.0 - u * u).max(0.0).sqrt();
            for y in py as i32..(py + d * m.f(11.0)) as i32 {
                s.set(x, y, tom(&c, if u < -0.3 { 3 } else if u < 0.4 { 2 } else { 1 }));
            }
        }
        oval(&mut s, cx, py, px, m.f(6.4), &c, |u, w| if u + w < 0.0 { 4 } else { 3 });
        oval(&mut s, cx, py, px - m.f(3.0), m.f(4.4), &a, |u, _| if u < -0.2 { 3 } else { 2 });
        for (i, d) in [-0.92f32, -0.5, 0.5, 0.92].into_iter().enumerate() {
            let x = cx + px * d;
            let (y0, y1) = (py + (1.0 - d * d).sqrt() * m.f(6.0), boca + (1.0 - d * d) * m.f(5.0));
            for y in y0 as i32..y1 as i32 {
                let t = (y as f32 / m.f(9.0) - f * 2.0 + i as f32 * 0.3).rem_euclid(1.0);
                for k in 0..m.m(3.0, 1) {
                    s.set(x as i32 + k - 1, y, tom(&a, if t < 0.3 { 4 } else if k == 0 { 3 } else { 2 }));
                }
            }
            for k in -m.m(4.0, 2)..=m.m(4.0, 2) {
                if (k + q as i32) % 3 != 0 {
                    s.set(x as i32 + k, y1 as i32 + (k + i as i32) % 2, a[4]);
                }
            }
        }
        // Jato do alto.
        for i in 0..if m.fino() { 9 } else { 5 } {
            let t = (f + i as f32 / if m.fino() { 9.0 } else { 5.0 }).fract();
            for d in [-1.0f32, 1.0] {
                let (x, y) = (cx + d * m.f(9.0) * t, py - m.f(4.0) - m.f(17.0) * (t * 3.1416).sin());
                let r = m.m(2.0, 1);
                ret(&mut s, x as i32, y as i32, x as i32 + r, y as i32 + r, tom(&a, if t < 0.5 { 4 } else { 3 }));
            }
        }
        m.contorno(&mut s);
        m.com_sombra(&s, cx + m.f(1.0), base - ry + m.f(4.0), rx + m.f(3.0), ry + m.f(1.0))
    }).collect();
    let (x, y) = (cx as i32, base as i32);
    Arte::nova(quadros, 110, (x, y), vec![rect(x - m.u(55.0), y - m.u(38.0), x + m.u(55.0), y - m.u(1.0)), rect(x - m.u(40.0), y - m.u(1.0), x + m.u(40.0), y)])
}

/// Brasas e velas do cemitério e da capela: três velas numa pedra baixa, chama viva.
pub fn velas(m: &Mao, _: usize) -> Arte {
    let (cx, base) = (m.f(18.0), m.f(30.0));
    let quadros = (0..4).map(|q| {
        let mut s = m.tela(36.0, 36.0);
        let b = m.b;
        for (i, (dx, alt)) in [(-7.0, 9.0), (0.0, 14.0), (7.0, 7.0)].into_iter().enumerate() {
            let x = cx + m.f(dx);
            let topo = base - m.f(alt);
            cilindro(&mut s, x, topo as i32, base as i32, |_| m.f(2.8).max(1.2), &[b.reboco[0], b.reboco[1], b.reboco[2], b.reboco[3]], 2, |_, _, _| 0);
            let a = TAU * (q as f32 / 4.0 + i as f32 * 0.3);
            let h = m.f(6.0 + a.sin()).max(2.0);
            for j in 0..h as i32 {
                let t = j as f32 / h;
                let l = m.f(1.9).max(0.8) * (1.0 - t).powf(0.7);
                let px = x + a.cos() * m.f(0.8) * t;
                for k in (px - l).round() as i32..(px + l).round().max((px - l).round() + 1.0) as i32 {
                    s.set(k, topo as i32 - 1 - j, if t < 0.4 { b.ouro[2] } else { b.ouro[1] });
                }
            }
        }
        m.contorno(&mut s);
        m.com_sombra(&s, cx, base, m.f(12.0), m.f(3.4))
    }).collect();
    Arte::nova(quadros, 110, (cx as i32, base as i32), vec![])
}
