//! Vegetação baixa, pedras e achados do chão.
use super::pincel::{assenta, cilindro, limpa, oval, rect, Mao};
use super::Arte;
use crate::arte::*;
use pf_core::{dither::hash, Rect, Sprite};
use std::f32::consts::TAU;

/// Fecha um objeto baixo: contorno, sombra de contato e a base sólida (ou nenhuma).
fn chao(m: &Mao, mut s: Sprite, cx: f32, base: f32, sombra: f32, solido: Option<Rect>) -> Arte {
    m.contorno(&mut s);
    let s = if sombra > 0.0 { m.com_sombra(&s, cx, base, m.f(sombra), m.f(sombra * 0.28)) } else { s };
    Arte::nova(vec![s], 0, (cx.round() as i32, base.round() as i32), solido.into_iter().collect())
}

/// Meia largura e altura da base sólida em volta do pivô.
fn pe(m: &Mao, cx: f32, base: f32, dx: f32, dy: f32) -> Option<Rect> {
    let (x, y) = (cx.round() as i32, base.round() as i32);
    Some(rect(x - m.m(dx, 2), y - m.m(dy, 2), x + m.m(dx, 2), y + m.m(2.0, 1)))
}

/// Lâmina de capim: curva que afina, com o lado da luz mais claro.
fn lamina(s: &mut Sprite, x: f32, y: f32, dx: f32, alt: f32, larg: f32, c: &[u8], k: i32) {
    let n = alt.ceil().max(2.0) as i32;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let (px, py) = (x + dx * t * t, y - alt * t);
        let l = (larg * (1.0 - t * 0.85)).max(0.5);
        for q in (px - l).round() as i32..=(px + l - 0.6).round() as i32 {
            s.set(q, py.round() as i32, tom(c, if (q as f32) < px - l * 0.2 || t > 0.8 { k + 1 } else { k }));
        }
    }
}

pub fn capim(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(36.0, 28.0);
    let (cx, base) = (m.f(18.0), m.f(23.0));
    let n = [7, 5, 9][v];
    let c = &m.b.grama;
    // De trás (alto, escuro) para a frente (baixo, claro).
    let k = if m.b.neve() || m.b.nome == "deserto" { &m.b.terra } else { c };
    for (i, passe) in [(0, 0), (1, 1)] {
        for j in 0..n {
            let u = (j as f32 + 0.5 + i as f32 * 0.4) / n as f32 * 2.0 - 1.0;
            let h = m.h(j, i + 3);
            lamina(&mut s, cx + u * m.f([7.0, 5.0, 10.0][v]), base + m.f(i as f32 * 1.5), u * m.f(8.0) + m.f(h * 3.0 - 1.5), m.f([13.0, 16.0, 10.0][v]) * (1.1 - u.abs() * 0.5) * (0.75 + h * 0.4) * if i == 0 { 1.0 } else { 0.72 }, m.f(1.4).max(0.6), k, passe + if i == 1 { 1 } else { 0 });
        }
    }
    Arte::nova(vec![s], 0, (cx as i32, base as i32), vec![])
}

pub fn flores(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(42.0, 34.0);
    let (cx, base) = (m.f(21.0), m.f(27.0));
    let b = m.b;
    let g = b.verde();
    // (pétala clara, pétala escura, miolo)
    let cor = match v {
        0 => (b.flor[3], b.flor[2], b.ouro[2]),
        1 => (b.ouro[2], b.ouro[1], b.ouro[0]),
        2 => (b.verm[2], b.reboco[1], b.ouro[1]),
        _ => (b.agua[3], b.agua[2], b.ouro[2]),
    };
    // No tile pequeno, menos flores: coladas, elas viram um risco só.
    let n = if m.fino() { [7, 6, 6, 5][v] } else { [4, 3, 4, 3][v] };
    let mut p: Vec<(f32, f32)> = (0..n).map(|i| {
        let a = i as f32 * 2.4 + v as f32;
        let d = (i as f32 + 0.5).sqrt() / (n as f32 + 0.3).sqrt();
        (cx + a.cos() * d * m.f(15.0), base - m.f(9.0) + a.sin() * d * m.f(8.0))
    }).collect();
    p.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (i, &(x, y)) in p.iter().enumerate() {
        let (x, y) = (x.round() as i32, y.round() as i32);
        let alt = m.m(6.0, 3);
        for k in 0..alt {
            s.set(x, y + 1 + k, tom(g, if k < alt / 2 { 1 } else { 0 }));
        }
        if m.fino() {
            for (dx, dy, t) in [(-1, 0, 2), (-2, -1, 2), (1, -1, 1), (2, -2, 1), (-1, 1, 1)] {
                s.set(x + dx, y + alt - 1 + dy, tom(g, t));
            }
            let h = hash(i as i32, 9, m.sd);
            let flor: &[(i32, i32, u8)] = if h < 0.7 {
                &[(-1, -2, cor.0), (0, -2, cor.0), (1, -2, cor.1), (-2, -1, cor.0), (-1, -1, cor.0), (0, -1, cor.0), (1, -1, cor.0), (2, -1, cor.1), (-2, 0, cor.0), (-1, 0, cor.0), (0, 0, cor.2), (1, 0, cor.1), (2, 0, cor.1), (-1, 1, cor.1), (0, 1, cor.1), (1, 1, cor.1), (0, -3, cor.0)]
            } else {
                &[(-1, -1, cor.0), (0, -1, cor.0), (1, -1, cor.1), (-1, 0, cor.0), (0, 0, cor.2), (1, 0, cor.1), (0, 1, cor.1), (0, -2, cor.0)]
            };
            for &(dx, dy, c) in flor {
                s.set(x + dx, y + dy, c);
            }
        } else {
            for (dx, dy, c) in [(0, -1, cor.0), (-1, 0, cor.0), (0, 0, cor.2), (1, 0, cor.1), (0, 1, cor.1)] {
                s.set(x + dx, y + dy, c);
            }
        }
    }
    Arte::nova(vec![s], 0, (cx as i32, base as i32), vec![])
}

pub fn cogumelo(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(38.0, 34.0);
    let b = m.b;
    let base = m.f(28.0);
    let c: &[u8] = if v == 2 { &[b.madeira[0], b.madeira[2], b.madeira[3], b.madeira[4]] } else { &[b.escuro[b.verm[0] as usize], b.verm[0], b.verm[1], b.telha[3]] };
    let lista: &[(f32, f32, f32)] = [&[(14.0, 0.0, 9.0), (26.0, 1.5, 6.0)][..], &[(19.0, -3.0, 7.0), (11.0, 1.0, 5.4), (27.0, 1.5, 5.0)][..], &[(16.0, 0.0, 8.0), (26.5, 1.0, 5.0)][..]][v];
    for &(x, dy, r) in lista {
        let (x, y, r) = (m.f(x), base + m.f(dy), m.f(r).max(2.6));
        // Pé claro, com sombra do chapéu no alto.
        let topo = y - r * 1.25;
        cilindro(&mut s, x, topo as i32, y as i32 + 1, |q| r * 0.34 + if q >= y as i32 { 0.6 } else { 0.0 }, &[b.reboco[0], b.reboco[1], b.reboco[2], b.reboco[3]], 2, |_, q, _| if (q as f32) < topo + r * 0.42 { -1 } else { 0 });
        // Chapéu: meia-laranja com borda enrolada.
        let alt = r * 1.12;
        for py in (topo - alt) as i32..=(topo + r * 0.30) as i32 {
            for px in (x - r - 1.0) as i32..=(x + r + 1.0) as i32 {
                let (u, w) = ((px as f32 + 0.5 - x) / r, (py as f32 + 0.5 - topo) / alt);
                let dentro = if w <= 0.0 { u * u + w * w <= 1.0 } else { u.abs() <= 1.0 - w * 0.8 && w < 0.26 };
                if dentro {
                    let l = -u * 0.7 - w * 0.9;
                    let k = if w > 0.06 { 0 } else if l > 0.88 { 3 } else if l > -0.05 { 2 } else { 1 };
                    s.set(px, py, tom(c, k));
                }
            }
        }
        // Pintas: maiores no meio, cortadas pela curva.
        if v < 2 {
            for (dx, dy, k) in [(-0.38, -0.50, 0.24), (0.28, -0.66, 0.20), (0.06, -0.20, 0.22), (0.66, -0.24, 0.15), (-0.72, -0.12, 0.14)] {
                let q = (r * k).max(0.5);
                for py in 0..(q * 1.7).round().max(1.0) as i32 {
                    for px in 0..(q * 2.0).round().max(1.0) as i32 {
                        let (a, d) = ((x + dx * r) as i32 + px, (topo + dy * alt) as i32 + py);
                        if s.opaque(a, d) {
                            s.set(a, d, if dx > 0.2 { b.reboco[2] } else { b.verm[2] });
                        }
                    }
                }
            }
        }
    }
    chao(m, s, m.f(19.0), base, 11.0, None)
}

/// Musgo (ou neve) nos ombros da pedra ou do tronco: manchas que escorrem.
fn musgo(m: &Mao, s: &mut Sprite, alt: f32, chance: f32) {
    if let Some(c) = m.b.musgo() {
        let c = c.to_vec();
        assenta(s, &c, m.f(alt).max(1.0), if m.b.neve() { 1.0 } else { chance }, m.sd ^ 0x4D);
    }
}

pub fn pedra_grande(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(84.0, 66.0);
    let base = m.f(58.0);
    let blocos: &[(f32, f32, f32, f32)] = [
        &[(48.0, 36.0, 21.0, 21.0), (26.0, 45.0, 15.0, 13.0), (63.0, 50.0, 10.0, 8.0)][..],
        &[(38.0, 37.0, 24.0, 20.0), (60.0, 47.0, 13.0, 11.0)][..],
        &[(42.0, 30.0, 17.0, 26.0), (25.0, 47.0, 12.0, 11.0), (58.0, 49.0, 11.0, 9.0)][..],
    ][v];
    for (i, &(x, y, rx, ry)) in blocos.iter().enumerate() {
        rocha(&mut s, m, m.sd ^ (i as u32 * 31 + 3), m.f(x), m.f(y), m.f(rx), m.f(ry));
    }
    musgo(m, &mut s, 3.2, 0.34);
    let (x0, x1) = ([12.0, 15.0, 14.0][v], [72.0, 72.0, 68.0][v]);
    let r = rect(m.u(x0), base as i32 - m.u(15.0), m.u(x1), base as i32 + m.m(1.0, 1));
    chao(m, s, m.f(42.0), base, 32.0, Some(r))
}

pub fn pedra_media(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(54.0, 44.0);
    let base = m.f(37.0);
    rocha(&mut s, m, m.sd ^ 7, m.f(27.0), m.f([24.0, 25.0, 26.0][v]), m.f([17.0, 15.0, 18.0][v]), m.f([14.0, 13.0, 11.5][v]));
    if v == 2 {
        rocha(&mut s, m, m.sd ^ 9, m.f(41.0), m.f(32.0), m.f(7.0), m.f(6.0));
    }
    musgo(m, &mut s, 2.6, 0.30);
    chao(m, s, m.f(27.0), base, 18.0, pe(m, m.f(27.0), base, 15.0, 9.0))
}

pub fn pedra_pequena(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(34.0, 26.0);
    let base = m.f(20.0);
    let l: &[(f32, f32, f32, f32)] = [&[(16.0, 14.0, 9.0, 7.0)][..], &[(13.0, 14.0, 7.0, 6.0), (24.0, 17.0, 4.6, 3.8)][..], &[(10.0, 16.0, 5.0, 4.2), (18.0, 13.5, 5.6, 4.8), (25.5, 17.0, 4.2, 3.6)][..]][v];
    for (i, &(x, y, rx, ry)) in l.iter().enumerate() {
        rocha(&mut s, m, m.sd ^ (i as u32 * 17), m.f(x), m.f(y), m.f(rx).max(2.4), m.f(ry).max(2.0));
    }
    chao(m, s, m.f(17.0), base, 10.0, if v == 0 { pe(m, m.f(16.0), base, 8.0, 5.0) } else { None })
}

/// Rocha em planos: contorno de quinas, topo iluminado, frente em meio-tom e lado direito na sombra. As arestas entre
/// planos são quebradas, e as fendas saem delas.
pub fn rocha(s: &mut Sprite, m: &Mao, sd: u32, cx: f32, cy: f32, rx: f32, ry: f32) {
    let c = &m.b.pedra;
    let mut g = Rng::novo(sd);
    const N: usize = 11;
    let raio: Vec<f32> = (0..N).map(|i| {
        let a = i as f32 / N as f32 * TAU;
        // Mais larga embaixo que em cima: pedra assenta.
        g.r(0.84, 1.05) * if a.sin() < 0.0 { 0.96 } else { 1.0 }
    }).collect();
    let topo = g.r(-0.42, -0.22);
    let quina = g.r(0.02, 0.34);
    let fresta = (g.r(-0.62, -0.18), g.r(-0.1, 0.25), g.r(0.45, 0.95));
    let fina = rx.min(ry);
    for y in (cy - ry - 1.0) as i32..=(cy + ry + 1.0) as i32 {
        for x in (cx - rx - 1.0) as i32..=(cx + rx + 1.0) as i32 {
            let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
            let a = (dy.atan2(dx) / TAU + 1.0).fract() * N as f32;
            let i = a as usize % N;
            let r = lerp(raio[i], raio[(i + 1) % N], a.fract());
            let d = (dx.abs().powf(2.3) + dy.abs().powf(2.3)).powf(1.0 / 2.3);
            if d > r || dy > 0.86 {
                continue;
            }
            let qx = quina + zz(dy * 3.2 + 7.0, sd) * 0.13;
            let ty = topo + zz(dx * 3.0 + 9.0, sd ^ 5) * 0.12 + dx * 0.16;
            let borda = (r - d) * fina;
            let mut k = if dy < ty {
                if dx < qx + 0.22 { 4 } else { 3 }
            } else if dx < qx {
                if dx < -0.55 && dy > ty + 0.2 { 2 } else { 3 }
            } else if dx < qx + 0.36 {
                2
            } else {
                1
            };
            // Aresta do topo: risco claro logo abaixo da quina, do lado da luz.
            if dy >= ty && dy < ty + 1.3 / ry && dx < qx {
                k = 4;
            }
            if dy > 0.52 && k > 1 && dx > -0.7 {
                k -= 1;
            }
            if fina > 7.0 {
                let f = fresta.0 + zz(dy * 5.0, sd ^ 9) * 0.10 + (dy - fresta.1) * 0.22;
                if (dx - f).abs() * rx < 0.62 && dy > ty + 0.08 && dy < fresta.2 {
                    k = 1;
                } else if (dx - f) * rx > 0.0 && (dx - f) * rx < 1.7 && dy > ty + 0.1 && dy < fresta.2 && k < 4 {
                    k += 1;
                }
                // Lascas: marcas de 2 a 4 px no sentido da face.
                let h = hash(x / 4, y / 3, sd ^ 0x71);
                if h < 0.07 && borda > 2.0 {
                    k -= 1;
                } else if h > 0.955 && borda > 2.0 && dy > ty {
                    k += 1;
                }
            }
            if borda < 1.2 && (dx > 0.1 || dy > 0.4) {
                k = k.min(1);
            }
            s.set(x, y, tom(c, k.clamp(0, 4)));
        }
    }
}

pub fn tronco_caido(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(96.0, 46.0);
    let c = &m.b.madeira;
    let vira = v == 1;
    let (x0, x1, cy, r) = (m.f(12.0), m.f(80.0), m.f(24.0), m.f(11.0));
    let base = cy + r;
    let n = (r * 2.0) as i32;
    for i in 0..n {
        for x in x0 as i32..x1 as i32 {
            // O volume ondula ao longo do tronco: nenhuma faixa de tom corre reta de ponta a ponta.
            let u = (i as f32 + 0.5) / r - 1.0 + zz(x as f32 / m.f(11.0), m.sd) * 0.13;
            let mut k = if u < -0.66 { 4 } else if u < -0.22 { 3 } else if u < 0.34 { 2 } else if u < 0.74 { 1 } else { 0 };
            // Fendas da casca: riscos de 4 a 8 px, desencontrados, com um fio de luz embaixo.
            let (l, c1) = (m.m(3.0, 2), m.m(8.0, 4));
            let (f, p) = (i / l, i % l);
            let des = (hash(f, 3, m.sd) * c1 as f32) as i32;
            let h = hash((x + des) / c1, f, m.sd ^ 0x2B);
            let dentro = (x + des) % c1 < c1 - 1 - (h * 3.0) as i32;
            if h < 0.42 && dentro && k > 0 {
                k += if p == 0 { -1 } else if p == 1 && h < 0.2 { 1 } else { 0 };
            }
            s.set(x, (cy - r) as i32 + i, tom(c, k));
        }
    }
    // Ponta quebrada de um lado, corte com anéis do outro.
    for i in 0..n {
        let u = (i as f32 + 0.5) / r - 1.0;
        let e = (hash(i / 2, 5, m.sd) * m.f(4.0) + m.f(6.0) * (1.0 - (1.0 - u * u).max(0.0).sqrt())) as i32;
        for x in x0 as i32..x0 as i32 + e {
            s.set(x, (cy - r) as i32 + i, 0);
        }
    }
    corte(&mut s, m, x1, cy, r * 0.62, r);
    // Toco de galho em cima.
    tronco(&mut s, m.sd, &[(m.f(34.0), cy - r * 0.6, m.f(3.4)), (m.f(29.0), cy - r * 1.5, m.f(2.4))], &c[..4]);
    let mut s = if vira { s.flip_h() } else { s };
    if vira {
        // Virado, a luz continua do alto à esquerda: só a ponta muda de lado, os tons são por altura.
        corte(&mut s, m, s_w(m, 96.0) - x1, cy, r * 0.62, r);
    }
    musgo(m, &mut s, 3.4, 0.45);
    let r = rect(m.u(12.0), base as i32 - m.u(12.0), m.u(86.0), base as i32 + 1);
    chao(m, s, m.f(48.0), base, 38.0, Some(r))
}

fn s_w(m: &Mao, w: f32) -> f32 {
    m.u(w).max(8) as f32
}

/// Topo ou ponta cortada, com casca em volta e anéis.
fn corte(s: &mut Sprite, m: &Mao, cx: f32, cy: f32, rx: f32, ry: f32) {
    let c = &m.b.madeira;
    oval(s, cx, cy, rx, ry, c, |_, _| 1);
    let q = m.m(1.6, 1) as f32;
    let (ax, ay) = (rx - q, ry - q);
    oval(s, cx, cy, ax, ay, c, |u, v| {
        let d = (u * u + v * v).sqrt();
        if m.fino() && (d * 3.4 + 0.2).fract() < 0.26 && d > 0.2 { 3 } else if d < 0.16 { 2 } else { 4 }
    });
}

pub fn toco(m: &Mao, v: usize) -> Arte {
    let (w, h, r, alt) = [(56.0, 44.0, 13.0, 15.0), (46.0, 38.0, 10.5, 12.0)][v];
    let mut s = m.tela(w, h);
    let (cx, base) = (m.f(w / 2.0), m.f(h - 7.0));
    let c = &m.b.madeira;
    let (r, alt) = (m.f(r), m.f(alt));
    for (dx, dy) in [(-1.55, 0.0), (1.6, 0.1), (-0.9, 0.35), (0.95, 0.4)] {
        tronco(&mut s, m.sd ^ 3, &[(cx + dx * r * 0.5, base - r * 0.5, r * 0.42), (cx + dx * r, base + dy * r * 0.5, m.f(1.2).max(0.7))], &c[..4]);
    }
    let sd = m.sd;
    cilindro(&mut s, cx, (base - alt) as i32, (base + r * 0.12) as i32, |_| r, c, 2, |x, y, _| {
        let h = hash(x / 2, y / m.m(5.0, 3), sd);
        if h < 0.24 { -1 } else if h > 0.92 { 1 } else { 0 }
    });
    corte(&mut s, m, cx, base - alt, r, r * 0.46);
    if v == 0 && m.b.musgo().is_some() {
        musgo(m, &mut s, 2.2, 0.22);
    }
    if m.b.neve() {
        oval(&mut s, cx, base - alt - 0.5, r * 0.9, r * 0.40, &m.b.grama, |u, q| if u + q * 1.5 > 0.7 { 2 } else { 4 });
    }
    chao(m, s, cx, base, r / m.f(1.0) * 1.5, pe(m, cx, base, 13.0, 8.0))
}

/// Fronde: sobe, dobra e cai, com folíolos dos dois lados que encurtam para a ponta.
fn fronde(s: &mut Sprite, m: &Mao, x: f32, y: f32, ang: f32, comp: f32, c: &[u8], k: i32) {
    let n = (comp * 1.7) as i32;
    let lado = ang.cos().signum();
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let (px, py) = (x + ang.cos() * comp * t, y + ang.sin() * comp * t + comp * 0.75 * t * t * ang.cos().abs());
        let l = m.f(5.0) * (1.0 - t).powf(0.6) * (0.45 + 0.55 * (t * 4.0).min(1.0)) + 0.6;
        if i % 3 != 2 {
            for j in 1..=l as i32 {
                let j1 = j as f32;
                s.set((px + 0.35 * j1 * lado) as i32, py as i32 - j, tom(c, if i % 3 == 0 { k + 1 } else { k }));
                s.set((px - 0.10 * j1 * lado) as i32, py as i32 + j, tom(c, if i % 3 == 0 { k } else { k - 1 }));
            }
        }
        s.set(px as i32, py as i32, tom(c, k + 1));
    }
}

pub fn samambaia(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(68.0, 52.0);
    let (cx, base) = (m.f(34.0), m.f(42.0));
    let comp = [26.0, 21.0][v];
    for (i, a) in [-1.35f32, -1.85, -0.35, -2.80, -0.80, -2.35, -1.57].into_iter().enumerate() {
        let l = if i < 2 { 0.80 } else if i == 6 { 0.62 } else { 1.0 };
        fronde(&mut s, m, cx, base - m.f(3.0), a, m.f(comp) * l * (0.92 + m.h(i as i32, 3) * 0.16), &m.b.folha, [1, 1, 2, 2, 2, 3, 2][i]);
    }
    limpa(&mut s);
    chao(m, s, cx, base, 11.0, None)
}

pub fn junco(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(36.0, 58.0);
    let (cx, base) = (m.f(18.0), m.f(53.0));
    let (c, md) = (&m.b.folha, &m.b.madeira);
    for i in 0..[8, 6][v] {
        let u = i as f32 / [7.0, 5.0][v] * 2.0 - 1.0;
        let h = m.h(i, 2);
        lamina(&mut s, cx + u * m.f(9.0), base - m.f(u * u * 2.0), u * m.f(6.0) + (h - 0.5) * m.f(4.0), m.f(26.0 + h * 14.0), m.f(1.3).max(0.6), c, 1 + i % 3);
    }
    // Taboas: haste fina e espiga marrom.
    for (dx, alt) in [(-6.0, 38.0), (3.0, 46.0), (8.0, 34.0)].into_iter().take([3, 2][v]) {
        let (x, topo) = ((cx + m.f(dx)) as i32, (base - m.f(alt)) as i32);
        for y in topo..base as i32 {
            s.set(x, y, tom(c, 3));
        }
        let (l, a) = (m.m(3.0, 2), m.m(10.0, 5));
        for y in 0..a {
            for q in 0..l {
                s.set(x - l / 2 + q, topo + m.m(3.0, 1) + y, tom(md, if q == 0 { 3 } else if q == l - 1 || y == a - 1 { 1 } else { 2 }));
            }
        }
    }
    m.contorno(&mut s);
    // Pé dentro da água: linha clara de contato em vez de sombra.
    let mut f = Sprite::new(s.w, s.h);
    elipse(&mut f, cx, base - 0.5, m.f(13.0), m.f(2.6).max(1.2), tom(&m.b.agua, 3));
    elipse(&mut f, cx, base - 0.5, m.f(11.4), m.f(1.7).max(0.8), tom(&m.b.agua, 1));
    f.blit(&s, 0, 0);
    Arte::nova(vec![f], 0, (cx as i32, base as i32), vec![])
}

pub fn vitoria_regia(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(60.0, 34.0);
    let b = m.b;
    let l: &[(f32, f32, f32)] = [&[(18.0, 15.0, 11.0), (37.0, 20.0, 9.0), (31.0, 9.0, 6.0)][..], &[(26.0, 16.0, 12.5)][..], &[(18.0, 19.0, 9.0), (35.0, 13.0, 10.0)][..]][v];
    for (i, &(x, y, r)) in l.iter().enumerate() {
        let (x, y, rx) = (m.f(x), m.f(y), m.f(r).max(3.4));
        let ry = rx * 0.58;
        let corte = 0.5 + m.h(i as i32, 1) * 1.4;
        // Sombra na água, depois a folha com a beirada clara e o corte em cunha.
        oval(&mut s, x + 0.6, y + m.f(1.6).max(1.0), rx, ry, &b.agua, |_, _| 0);
        for py in (y - ry) as i32 - 1..=(y + ry) as i32 + 1 {
            for px in (x - rx) as i32 - 1..=(x + rx) as i32 + 1 {
                let (u, w) = ((px as f32 + 0.5 - x) / rx, (py as f32 + 0.5 - y) / ry);
                let d = (u * u + w * w).sqrt();
                let a = (w.atan2(u) - corte).abs();
                if d > 1.0 || a < 0.26 && d > 0.12 {
                    continue;
                }
                let veia = m.fino() && ((w.atan2(u) - corte) / TAU * 7.0 + 7.0).fract() < 0.16 && d > 0.25 && d < 0.8;
                let k = if d > 0.80 && u + w < 0.1 { 4 } else if d > 0.84 { 1 } else if veia { 2 } else if u + w * 0.8 < -0.2 { 3 } else { 2 };
                s.set(px, py, tom(&b.folha, k));
            }
        }
    }
    if v == 1 {
        let (x, y) = (m.f(29.0), m.f(13.0));
        for (dx, dy, k) in [(-3.2, 0.6, 2), (3.2, 0.6, 1), (-1.9, -1.4, 3), (1.9, -1.4, 2), (0.0, -2.4, 4), (0.0, 1.2, 3)] {
            elipse(&mut s, x + m.f(dx), y + m.f(dy), m.f(2.2).max(1.0), m.f(1.8).max(0.9), tom(&b.flor, k));
        }
        s.set(x as i32, y as i32 - 1, b.ouro[2]);
        s.set(x as i32 - 1, y as i32 - 1, b.ouro[1]);
    }
    let (w, h) = (s.w as i32 / 2, s.h as i32 / 2);
    Arte::nova(vec![s], 0, (w, h), vec![])
}

pub fn abobora(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(48.0, 36.0);
    let b = m.b;
    let base = m.f(29.0);
    let c = [b.telha[0], b.telha[1], b.telha[2], b.ouro[1], b.ouro[2]];
    for &(x, r) in [&[(16.0, 11.0), (33.0, 8.0)][..], &[(24.0, 13.0)][..]][v] {
        let (x, r) = (m.f(x), m.f(r));
        let (ry, y) = (r * 0.78, base - r * 0.72);
        oval(&mut s, x, y, r, ry, &c, |u, w| {
            // Gomos: cada um é um cilindro estreito.
            let g = ((u.asin() / 1.5708 + 1.0) * 2.5).clamp(0.0, 4.99);
            let f = g.fract();
            let l = -u * 0.8 - w * 0.9;
            let k = if l > 0.75 { 4 } else if l > -0.1 { 3 } else if l > -0.8 { 2 } else { 1 };
            if f < 0.16 || f > 0.9 { k - 1 } else { k }
        });
        let t = m.m(4.0, 2);
        for i in 0..t {
            for q in 0..m.m(2.6, 2) {
                s.set(x as i32 + q - 1 + i / 3, (y - ry) as i32 + 1 - i, tom(&b.folha, if q == 0 { 3 } else { 1 }));
            }
        }
    }
    chao(m, s, m.f(24.0), base, 16.0, pe(m, m.f(24.0), base, 14.0, 8.0))
}

pub fn cacto_bola(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(46.0, 40.0);
    let b = m.b;
    let base = m.f(33.0);
    for &(x, r) in [&[(17.0, 11.5), (32.0, 8.0)][..], &[(23.0, 12.5)][..]][v] {
        let (x, r) = (m.f(x), m.f(r));
        let y = base - r * 0.86;
        oval(&mut s, x, y, r, r * 0.95, &b.folha, |u, w| {
            let f = ((u.asin() / 1.5708 + 1.0) * 3.0).fract();
            let l = -u * 0.8 - w * 0.8;
            let k = if l > 0.6 { 4 } else if l > -0.05 { 3 } else if l > -0.7 { 2 } else { 1 };
            if f > 0.72 { k - 1 } else { k }
        });
        let q = m.m(5.0, 4);
        for j in 0..(r * 2.0) as i32 / q {
            for i in 0..(r * 2.0) as i32 / q {
                let (px, py) = ((x - r) as i32 + i * q + 2 + (j % 2) * q / 2, (y - r) as i32 + j * q + 3);
                if s.opaque(px, py) && s.opaque(px + 2, py) && s.opaque(px, py + 2) {
                    s.set(px, py, b.reboco[3]);
                    if m.fino() {
                        s.set(px + 1, py, b.reboco[2]);
                    }
                }
            }
        }
        elipse(&mut s, x - 0.5, y - r * 0.92, m.f(3.4).max(1.5), m.f(2.4).max(1.1), b.flor[2]);
        elipse(&mut s, x - 1.0, y - r * 0.98, m.f(2.0).max(0.8), m.f(1.3).max(0.7), b.flor[3]);
    }
    chao(m, s, m.f(23.0), base, 15.0, pe(m, m.f(23.0), base, 12.0, 7.0))
}

pub fn ossada(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(64.0, 40.0);
    let c = [m.b.reboco[0], m.b.reboco[1], m.b.reboco[2], m.b.reboco[3]];
    let base = m.f(32.0);
    if v == 0 {
        // Costelas de bicho grande saindo da areia, com o crânio de chifres ao lado.
        for i in 0..4 {
            let x = m.f(28.0 + i as f32 * 8.0);
            let alt = m.f([17.0, 20.0, 18.0, 13.0][i]);
            for k in 0..=alt as i32 {
                let t = k as f32 / alt;
                let px = x + m.f(5.0) * (t * 2.6).sin();
                for q in 0..m.m(2.4, 1) {
                    s.set(px as i32 + q, (base - alt * t) as i32, tom(&c, if q == 0 { 3 } else { 1 }));
                }
            }
        }
        let (x, y) = (m.f(13.0), base - m.f(6.0));
        oval(&mut s, x, y - m.f(1.0), m.f(6.4), m.f(5.4), &c, |u, w| if u + w > 0.6 { 1 } else if u + w < -0.5 { 3 } else { 2 });
        oval(&mut s, x + m.f(0.6), y + m.f(4.0), m.f(3.8), m.f(3.4), &c, |u, _| if u > 0.3 { 1 } else { 2 });
        for (d, k) in [(-1.0f32, 3), (1.0, 2)] {
            for i in 0..=m.u(8.0) {
                let t = i as f32 / m.f(8.0);
                let (px, py) = (x + d * (m.f(5.0) + m.f(5.0) * t), y - m.f(3.0) - m.f(6.0) * t * t);
                s.set(px as i32, py as i32, tom(&c, k));
                s.set(px as i32, py as i32 + 1, tom(&c, k - 1));
            }
        }
        for d in [-2.6, 2.0] {
            elipse(&mut s, x + m.f(d), y - m.f(0.6), m.f(1.7).max(0.8), m.f(1.7).max(0.8), m.b.madeira[0]);
        }
    } else {
        // Ossos cruzados e um crânio pequeno de bicho.
        for (x0, y0, x1, y1) in [(26.0, 30.0, 48.0, 22.0), (28.0, 21.0, 47.0, 30.0)] {
            for q in 0..m.m(2.6, 1) {
                linha(&mut s, m.f(x0), m.f(y0) + q as f32, m.f(x1), m.f(y1) + q as f32, tom(&c, 3 - q.min(2)));
            }
            for (x, y) in [(x0, y0), (x1, y1)] {
                elipse(&mut s, m.f(x), m.f(y), m.f(2.2).max(1.1), m.f(2.4).max(1.1), tom(&c, 2));
            }
        }
        oval(&mut s, m.f(16.0), base - m.f(8.0), m.f(7.4), m.f(6.6), &c, |u, w| if u + w > 0.55 { 1 } else if u + w < -0.4 { 3 } else { 2 });
        oval(&mut s, m.f(17.0), base - m.f(2.8), m.f(4.6), m.f(3.2), &c, |u, _| if u > 0.3 { 1 } else { 2 });
        for d in [-3.0, 2.2] {
            elipse(&mut s, m.f(16.0 + d), base - m.f(7.4), m.f(1.9).max(0.9), m.f(2.0).max(0.9), m.b.madeira[0]);
        }
    }
    chao(m, s, m.f(32.0), base, 0.0, None)
}

pub fn boneco_neve(m: &Mao, _: usize) -> Arte {
    let mut s = m.tela(60.0, 84.0);
    let b = m.b;
    let (cx, base) = (m.f(30.0), m.f(76.0));
    // Fora da neve ele continua branco: a pedra clara, com o branco puro no alto.
    let r = if b.masmorra { &b.reboco } else { &b.pedra };
    let c = if b.neve() { b.grama.clone() } else { [&r[r.len() - 4..], &[b.verm[2]]].concat() };
    for (y, r) in [(58.0, 19.0), (35.0, 14.0), (17.0, 10.5)] {
        oval(&mut s, cx, m.f(y), m.f(r), m.f(r * 0.95), &c, |u, w| {
            let l = -u * 0.7 - w * 0.8;
            if l > 0.35 { 4 } else if l > -0.35 { 3 } else if l > -0.85 { 2 } else { 1 }
        });
    }
    for (d, k) in [(-1.0f32, 3), (1.0, 1)] {
        tronco(&mut s, m.sd, &[(cx + d * m.f(12.0), m.f(35.0), m.f(1.4)), (cx + d * m.f(24.0), m.f(26.0), m.f(1.0)), (cx + d * m.f(28.0), m.f(20.0), m.f(0.7))], &b.madeira[..=k]);
    }
    // Cachecol, cenoura, olhos e botões.
    for y in 0..m.m(5.0, 2) {
        for x in -m.u(11.0)..=m.u(11.0) {
            s.set(cx as i32 + x, m.u(26.0) + y - (x * x) / m.m(40.0, 12), tom(&b.verm, if y == 0 || x < 0 { 1 } else { 0 }));
        }
    }
    for y in 0..m.u(12.0) {
        for x in 0..m.m(5.0, 2) {
            s.set(cx as i32 + m.u(5.0) + x, m.u(28.0) + y, tom(&b.verm, if x == 0 { 1 } else { 0 }));
        }
    }
    for i in 0..m.m(7.0, 3) {
        for q in 0..(m.m(3.0, 2) - i / 3).max(1) {
            s.set(cx as i32 + i - 1, m.u(17.0) + q, if q == 0 { b.ouro[1] } else { b.telha[2] });
        }
    }
    let p = m.m(2.0, 1);
    for (x, y) in [(-4.0, 13.0), (4.0, 13.0), (0.0, 36.0), (0.0, 42.0), (0.0, 54.0)] {
        ret(&mut s, (cx + m.f(x)) as i32, m.u(y), (cx + m.f(x)) as i32 + p, m.u(y) + p, b.madeira[0]);
    }
    chao(m, s, cx, base, 20.0, pe(m, cx, base, 17.0, 10.0))
}

/// Hortaliças: um pé de cada, para plantar em fileira na terra arada.
pub fn verdura(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(34.0, 40.0);
    let b = m.b;
    let (cx, base) = (m.f(17.0), m.f(34.0));
    match v {
        0 => {
            // Repolho: folhas abertas em volta do miolo claro.
            for (dx, dy, r, k) in [(-7.0, -2.0, 6.0, 1), (7.0, -2.0, 6.0, 0), (-4.0, 1.0, 6.0, 2), (5.0, 1.5, 5.6, 1), (0.0, -7.0, 6.6, 1)] {
                oval(&mut s, cx + m.f(dx), base - m.f(5.0) + m.f(dy), m.f(r), m.f(r * 0.8), &b.folha, |u, w| k + if u + w < -0.5 { 1 } else { 0 });
            }
            oval(&mut s, cx, base - m.f(7.5), m.f(6.4), m.f(5.6), b.verde(), |u, w| if u + w < -0.3 { 4 } else if (u * 3.0 + w * 2.0).fract().abs() < 0.2 { 2 } else { 3 });
        }
        1 => {
            // Cenoura: rama alta e o ombro laranja aparecendo.
            for (i, a) in [-2.3f32, -0.85, -1.95, -1.2, -1.57].into_iter().enumerate() {
                fronde(&mut s, m, cx, base - m.f(5.0), a, m.f(13.0), b.verde(), 1 + i as i32 / 2);
            }
            oval(&mut s, cx, base - m.f(3.0), m.f(4.4), m.f(3.8), &[b.telha[1], b.telha[2], b.ouro[1], b.ouro[2]], |u, w| if u + w < -0.5 { 3 } else if u > 0.3 { 1 } else { 2 });
        }
        _ => {
            // Tomateiro na estaca.
            ret(&mut s, cx as i32, (base - m.f(28.0)) as i32, cx as i32 + m.m(2.0, 1), base as i32, b.madeira[3]);
            for (dx, dy, r) in [(-4.0, -20.0, 6.0), (4.5, -17.0, 6.0), (-4.5, -10.0, 6.4), (4.0, -7.0, 6.0), (0.0, -14.0, 6.0)] {
                oval(&mut s, cx + m.f(dx), base + m.f(dy), m.f(r), m.f(r * 0.85), &b.folha, |u, w| if u + w < -0.6 { 3 } else if u + w > 0.7 { 1 } else { 2 });
            }
            for (dx, dy) in [(-5.0, -17.0), (5.0, -13.0), (-2.0, -8.0), (6.0, -5.0)] {
                oval(&mut s, cx + m.f(dx), base + m.f(dy), m.f(2.4).max(1.1), m.f(2.4).max(1.1), &[b.verm[0], b.verm[1], b.telha[3]], |u, w| if u + w < -0.6 { 2 } else if u + w > 0.6 { 0 } else { 1 });
            }
        }
    }
    chao(m, s, cx, base, 9.0, None)
}
