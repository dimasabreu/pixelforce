//! Árvores e arbustos. A copa é feita de folhas: uma malha irregular de células de uns 4 px, cada uma de um tom só,
//! escolhido pela luz no maço a que pertence. A borda da copa é a borda das folhas, então ela nunca sai lisa.
use super::pincel::{limpa, rect, Mao};
use super::Arte;
use crate::arte::*;
use pf_core::{dither::hash, Sprite};

/// Maço de folhas: centro, raios e quanto ele é mais claro ou mais escuro que o resto.
#[derive(Clone, Copy)]
pub struct Maco {
    pub x: f32,
    pub y: f32,
    pub rx: f32,
    pub ry: f32,
    pub luz: f32,
}

/// Célula irregular que contém o ponto: centro e um sorteio só dela.
fn celula(x: f32, y: f32, tam: f32, sd: u32) -> (f32, f32, f32) {
    let (i, j) = ((x / tam).floor() as i32, (y / tam).floor() as i32);
    let mut m = (f32::MAX, 0.0, 0.0, 0.0);
    for b in -1..=1 {
        for a in -1..=1 {
            let (ci, cj) = (i + a, j + b);
            // Fileiras desencontradas: folha cobre a fresta das duas de baixo, como telha.
            let cx = (ci as f32 + 0.5 + if cj & 1 == 0 { 0.25 } else { -0.25 } + (hash(ci, cj, sd) - 0.5) * 0.55) * tam;
            let cy = (cj as f32 + 0.5 + (hash(ci, cj, sd ^ 0x9E) - 0.5) * 0.55) * tam;
            let d = (x - cx).powi(2) * 0.8 + (y - cy).powi(2) * 1.25;
            if d < m.0 {
                m = (d, cx, cy, hash(ci, cj, sd ^ 0x37));
            }
        }
    }
    (m.1, m.2, m.3)
}

/// Pinta os maços na ordem (os da frente por último). Cada um escurece um pouco o que tem embaixo antes de entrar.
pub fn copa(s: &mut Sprite, sd: u32, macos: &[Maco], c: &[u8], tam: f32) {
    let (w, h) = (s.w as i32, s.h as i32);
    let mut t = vec![-1i32; s.w * s.h];
    let em = |x: i32, y: i32| (y * w + x) as usize;
    for (i, m) in macos.iter().enumerate() {
        let k = sd ^ (i as u32).wrapping_mul(0x9E37);
        // A malha de cada maço tem a sua inclinação: folhas de maços vizinhos nunca formam fileira.
        let (gs, gc) = ((hash(i as i32, 71, sd) - 0.5) * 1.5).sin_cos();
        let gira = |x: f32, y: f32| ((x - m.x) * gc + (y - m.y) * gs, (y - m.y) * gc - (x - m.x) * gs);
        let folha = |x: f32, y: f32| { let (a, b) = gira(x, y); celula(a, b, tam, k) };
        let dentro = |x: f32, y: f32| {
            let (cx, cy, j) = folha(x, y);
            let (cx, cy) = (m.x + cx * gc - cy * gs, m.y + cy * gc + cx * gs);
            let (u, v) = ((cx - m.x) / m.rx, (cy - m.y) / m.ry);
            (u * u + v * v <= 1.0).then_some((u, v, j, cx, cy))
        };
        let faixa = |r: f32, c: f32, n: i32| ((c - r - tam).floor().max(0.0) as i32, ((c + r + tam).ceil() as i32).min(n - 1));
        let ((x0, x1), (y0, y1)) = (faixa(m.rx, m.x, w), faixa(m.ry, m.y, h));
        // Sombra que o maço joga nos de trás.
        let des = (tam * 0.40, tam * 0.85);
        for y in y0..=(y1 + 4).min(h - 1) {
            for x in x0..=(x1 + 3).min(w - 1) {
                if t[em(x, y)] > 0 && dentro(x as f32 + 0.5 - des.0, y as f32 + 0.5 - des.1).is_some() {
                    t[em(x, y)] = if t[em(x, y)] > 2 { 1 } else { 0 };
                }
            }
        }
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let Some((u, v, j, cx, cy)) = dentro(px, py) else { continue };
                let l = -(u * 0.58 + v * 0.80) + m.luz + (j - 0.5) * 0.62;
                let mut q = if l > 0.80 { 4 } else if l > 0.26 { 3 } else if l > -0.36 { 2 } else if l > -0.92 { 1 } else { 0 };
                // Fio de sombra embaixo de algumas folhas claras: dá relevo sem virar pelo.
                if q >= 3 && j > 0.45 {
                    let (bx, by) = (px - cx, py - cy);
                    let outra = dentro(px + 0.4, py + 1.0).is_none_or(|o| (o.3 - cx).abs() + (o.4 - cy).abs() > 0.1);
                    if outra && by > 0.0 && (bx < tam * 0.25 || q > 2) {
                        q -= 1;
                    }
                }
                t[em(x, y)] = q;
            }
        }
    }
    for y in 0..h {
        for x in 0..w {
            if t[em(x, y)] >= 0 {
                s.set(x, y, tom(c, t[em(x, y)]));
            }
        }
    }
    limpa(s);
}

/// Distribui maços de raio `r` numa copa elíptica, em fileiras desencontradas: as do alto atrás, as de baixo na frente.
fn macos(sd: u32, cx: f32, cy: f32, rx: f32, ry: f32, r: f32) -> Vec<Maco> {
    let mut g = Rng::novo(sd);
    let nj = ((ry * 2.0 - r * 1.1) / (r * 0.86)).round().max(1.0) as i32;
    // Miolo escuro por trás: fecha as frestas entre os maços.
    let mut v = vec![Maco { x: cx + r * 0.1, y: cy + r * 0.15, rx: rx - r * 0.55, ry: ry - r * 0.5, luz: -2.0 }];
    for j in 0..nj {
        let q = if nj == 1 { 0.0 } else { j as f32 / (nj - 1) as f32 * 2.0 - 1.0 };
        let y = cy + q * (ry - r * 0.80);
        let meia = (rx * (1.0 - ((y - cy) / ry).powi(2)).max(0.0).sqrt() - r * 0.62).max(0.0);
        let ni = ((meia * 2.0 / (r * 1.22)).round() as i32 + 1).max(1);
        let ordem = g.r(0.0, 1.0) < 0.5;
        for i in 0..ni {
            let i = if ordem { i } else { ni - 1 - i };
            let u = if ni == 1 { g.r(-0.3, 0.3) } else { i as f32 / (ni - 1) as f32 * 2.0 - 1.0 };
            let k = r * g.r(0.86, 1.16);
            let (x, y) = (cx + u * meia + g.r(-0.12, 0.12) * r, y + g.r(-0.16, 0.16) * r + u * u * r * 0.12);
            // Luz da copa inteira: o alto à esquerda recebe sol, o baixo à direita fica na sombra.
            v.push(Maco { x, y, rx: k * 1.06, ry: k * 0.92, luz: -((x - cx) / rx * 0.36 + (y - cy) / ry * 0.40) });
        }
    }
    v
}

/// Tronco com raízes abertas no pé. Devolve o sprite já com a casca.
fn pe(s: &mut Sprite, m: &Mao, cx: f32, base: f32, topo: f32, r: f32, c: &[u8]) {
    let mut g = Rng::novo(m.sd ^ 0x7E);
    let f = |v: f32| m.f(v);
    // Raízes atrás e dos lados, depois o fuste por cima.
    for (dx, dy, k) in [(-2.3, -0.2, 0.55), (2.4, 0.0, 0.55), (-1.3, 0.45, 0.6), (1.4, 0.5, 0.6)] {
        let j = g.r(0.85, 1.15);
        tronco(s, m.sd ^ 5, &[(cx + dx * r * 0.2, base - r * 1.2, r * k), (cx + dx * r * 0.62 * j, base - r * 0.35 + dy * r, r * k * 0.7), (cx + dx * r * j, base + dy * r * 0.8, f(0.9).max(0.7))], c);
    }
    let inc = g.r(-0.35, 0.35) * r;
    tronco(s, m.sd, &[(cx, base - r * 0.55, r * 1.15), (cx, base - r * 1.7, r * 0.92), (cx + inc, lerp(base, topo, 0.6), r * 0.82), (cx + inc, topo, r * 0.8)], c);
}

fn tam_folha(m: &Mao) -> f32 {
    if m.t >= 40 { 5.2 } else if m.t >= 24 { 4.4 } else { 3.2 }
}

/// Árvore de copa redonda. `(w, h)` da tela, copa `(cy, rx, ry)`, raio do tronco.
#[allow(clippy::too_many_arguments)]
fn frondosa(m: &Mao, w: f32, h: f32, cy: f32, rx: f32, ry: f32, r: f32, maco: f32, folha: &[u8], casca: &[u8]) -> (Sprite, Sprite, (f32, f32)) {
    let (w, cy) = (w + 16.0, cy + 6.0);
    let mut s = m.tela(w, h + 6.0);
    let (cx, base) = (m.f(w / 2.0), m.f(h - 1.0));
    pe(&mut s, m, cx, base, m.f(cy + ry * 0.5), m.f(r), casca);
    // Galhos que entram na copa.
    for (dx, dy) in [(-0.45, 0.35), (0.42, 0.28)] {
        tronco(&mut s, m.sd ^ 9, &[(cx, m.f(cy + ry * 0.95), m.f(r * 0.6)), (cx + m.f(rx * dx), m.f(cy + ry * dy), m.f(r * 0.35))], casca);
    }
    // A copa joga sombra no alto do tronco.
    let lim = m.f(cy + ry * 0.92 + 5.0) as i32;
    for y in 0..lim {
        for x in 0..s.w as i32 {
            if s.opaque(x, y) {
                s.set(x, y, tom(casca, if y > lim - m.m(3.0, 1) && x < cx as i32 { 1 } else { 0 }));
            }
        }
    }
    let mut c = Sprite::new(s.w, s.h);
    copa(&mut c, m.sd ^ 0x11, &macos(m.sd ^ 0x21, cx, m.f(cy), m.f(rx), m.f(ry), m.f(maco)), folha, tam_folha(m));
    (s, c, (cx, base))
}

/// Junta tronco e copa, contorna, põe sombra e a base sólida em volta do pé.
fn planta(m: &Mao, mut s: Sprite, c: &Sprite, p: (f32, f32), sombra: f32, r: f32) -> Arte {
    s.blit(c, 0, 0);
    m.contorno(&mut s);
    let s = m.com_sombra(&s, p.0, p.1, m.f(sombra), m.f(sombra * 0.26));
    let (x, y) = (p.0.round() as i32, p.1.round() as i32);
    let (dx, dy) = (m.m(r * 1.5, 3), m.m(r * 0.9, 2));
    Arte::nova(vec![s], 0, (x, y), vec![rect(x - dx, y - dy, x + dx, y + m.m(2.0, 1))])
}

pub fn carvalho(m: &Mao, v: usize) -> Arte {
    let (w, h, cy, rx, ry, r, n) = [
        (116.0, 136.0, 53.0, 51.0, 45.0, 8.0, 17.0),
        (108.0, 124.0, 48.0, 47.0, 40.0, 7.2, 16.0),
        (92.0, 122.0, 48.0, 39.0, 42.0, 6.6, 15.5),
        (82.0, 98.0, 38.0, 35.0, 31.0, 5.6, 14.0),
    ][v];
    let (s, c, p) = frondosa(m, w, h, cy, rx, ry, r, n, &m.b.folha, &m.b.madeira);
    planta(m, s, &c, p, rx * 0.66, r)
}

pub fn cerejeira(m: &Mao, v: usize) -> Arte {
    let (w, h, cy, rx, ry, r, n) = [(110.0, 122.0, 45.0, 48.0, 37.0, 6.4, 15.0), (98.0, 114.0, 43.0, 42.0, 35.0, 6.0, 14.0), (80.0, 96.0, 37.0, 34.0, 29.0, 5.0, 12.5)][v];
    let f = &m.b.flor;
    let (s, c, p) = frondosa(m, w, h, cy, rx, ry, r, n, f, &m.b.madeira);
    planta(m, s, &c, p, rx * 0.66, r)
}

pub fn macieira(m: &Mao, v: usize) -> Arte {
    let (w, h, cy, rx, ry, r, n) = [(88.0, 98.0, 38.0, 38.0, 31.0, 5.6, 14.0), (78.0, 92.0, 36.0, 33.0, 29.0, 5.2, 13.0), (98.0, 94.0, 35.0, 43.0, 27.0, 6.0, 12.5)][v];
    let (s, mut c, p) = frondosa(m, w, h, cy, rx, ry, r, n, &m.b.folha, &m.b.madeira);
    let mut g = Rng::novo(m.sd ^ 0x55);
    // Maçãs espalhadas em espiral, longe da borda: 3×3 com brilho.
    let q = 9 + g.i(3);
    for i in 0..q {
        let a = i as f32 * 2.4 + g.r(-0.3, 0.3);
        let d = (i as f32 + 0.6) / q as f32;
        let (x, y) = ((p.0 + a.cos() * m.f(rx) * 0.86 * d.sqrt()) as i32, (m.f(cy + 6.0) + a.sin() * m.f(ry) * 0.82 * d.sqrt()) as i32);
        let e = if m.fino() { 2 } else { 1 };
        for j in 0..=e + 1 {
            for k in 0..=e {
                if e == 1 || !((j == 0 || j == e + 1) && (k == 0 || k == e)) || (j == 0 && k == 1) {
                    c.set(x + k, y + j, tom(&m.b.verm, if k == 0 && j <= 1 { 1 } else if j > e || k == e { 0 } else { 1 }));
                }
            }
        }
        c.set(x + if e == 2 { 1 } else { 0 }, y + e - 1, tom(&m.b.flor, 3));
    }
    planta(m, s, &c, p, rx * 0.66, r)
}

pub fn betula(m: &Mao, v: usize) -> Arte {
    let (w, h, cy, rx, ry, r, n) = [(68.0, 134.0, 48.0, 29.0, 42.0, 4.4, 12.5), (60.0, 118.0, 42.0, 25.0, 37.0, 4.0, 11.5), (52.0, 102.0, 36.0, 22.0, 31.0, 3.6, 10.5)][v];
    // Casca branca com lentículas escuras; a folha usa o verde da grama, mais amarelo que o do carvalho.
    let casca = [m.b.pedra[1], m.b.pedra[2], m.b.reboco[2], m.b.reboco[3]];
    let folha = if m.b.nome == "outono" { vec![m.b.telha[0], m.b.folha[1], m.b.ouro[1], m.b.folha[4], m.b.ouro[2]] } else { m.b.verde().to_vec() };
    let (mut s, c, p) = frondosa(m, w, h, cy, rx, ry, r, n, &folha, &casca);
    let mut k = 0;
    let mut y = m.f(cy + ry * 0.95 + 11.0) as i32;
    while y < p.1 as i32 - m.m(3.0, 1) {
        let x = (p.0 + (m.h(k, 3) - 0.6) * m.f(r)) as i32;
        for i in 0..m.m(3.0, 1) + (m.h(k, 4) * 2.0) as i32 {
            if s.opaque(x + i, y) {
                s.set(x + i, y, tom(&m.b.madeira, 0));
            }
        }
        y += m.m(5.0, 3) + (m.h(k, 5) * m.f(4.0)) as i32;
        k += 1;
    }
    planta(m, s, &c, p, rx * 0.85, r)
}

/// Pinheiro: saias em leque, do pé para a ponta. Cada galho termina em bico e tem luz no lado esquerdo.
pub fn pinheiro(m: &Mao, v: usize) -> Arte {
    let (w, h, saias, larg) = [(100.0, 148.0, 6, 43.0), (90.0, 128.0, 6, 38.0), (76.0, 104.0, 5, 32.0), (60.0, 76.0, 4, 24.0)][v];
    let saias = if m.fino() { saias } else { saias - 1 };
    let mut s = m.tela(w, h);
    let (cx, base) = (m.f(w / 2.0), m.f(h - 6.0));
    let b = m.b;
    pe(&mut s, m, cx, base, base - m.f(20.0), m.f(4.4), &b.madeira);
    let mut copa = Sprite::new(s.w, s.h);
    let c = &b.pinho;
    let (alto, baixo) = (m.f(4.0), base - m.f(8.0));
    for k in 0..saias {
        // k = 0 é a saia de baixo.
        let f = k as f32 / saias as f32;
        let passo = (baixo - alto) / (saias as f32 + 0.9);
        let yb = baixo - passo * k as f32;
        let ya = (yb - passo * 2.0).max(alto - 1.0);
        let l = m.f(larg) * (1.0 - f).powf(0.86) + m.f(4.0) * f;
        let n = ((l * 2.0 / m.f(8.5).max(4.6)).round() as i32).max(3);
        let sd = m.sd ^ (k as u32 * 77);
        let torto = (hash(k, 1, sd) - 0.5) * m.f(2.6);
        for y in ya as i32 - 1..=(yb + 2.0) as i32 {
            for x in (cx - l - 2.0) as i32..=(cx + l + 2.0) as i32 {
                let (px, py) = (x as f32 + 0.5 - cx - torto, y as f32 + 0.5);
                let t = (py - ya) / (yb - ya);
                if t < 0.0 {
                    continue;
                }
                // Posição no leque: cada galho sai do eixo e cai para o seu lado.
                let q = px / (l * (0.10 + 0.90 * t.powf(1.25))).max(0.8);
                if q.abs() > 1.0 {
                    continue;
                }
                let g = (q + 1.0) * 0.5 * n as f32;
                let (gi, gf) = (g.floor() as i32, g.fract());
                let bico = (gf - 0.5).abs() * 2.0;
                let curto = hash(gi, k, sd) * 0.07;
                // A ponta do galho: bico no meio, reentrância entre galhos, e a saia sobe para os lados (cone visto de cima).
                if t > 1.0 - 0.17 * bico.powf(1.3) - 0.10 * q * q - curto {
                    continue;
                }
                let borda = 1.0 - 0.17 * bico.powf(1.3) - 0.10 * q * q - curto - t;
                let mut l1 = 2.35 - q * 1.05 + (t - 0.62) * 1.5;
                if gf < 0.16 && t > 0.45 {
                    l1 -= 1.3;
                } else if gf > 0.70 {
                    l1 -= 0.7;
                } else if gf < 0.52 && t > 0.62 {
                    l1 += 0.55;
                }
                // Agulhas: riscos curtos que acompanham a queda do galho.
                let ris = (py * 0.9 + (gf - 0.5).abs() * m.f(7.0)) as i32;
                if ris % 4 == 0 && hash(gi, ris, sd) < 0.55 && t < 0.92 {
                    l1 -= 0.9;
                }
                if borda * (yb - ya) < 1.1 {
                    l1 -= 0.8;
                }
                copa.set(x, y, tom(c, l1.round().clamp(0.0, 4.0) as i32));
            }
        }
        // Sombra da saia de cima sobre esta, no próximo passo: a faixa logo abaixo da borda dela.
        if k + 1 < saias {
            let l2 = m.f(larg) * (1.0 - (k + 1) as f32 / saias as f32).powf(0.86) + m.f(4.0) * (k + 1) as f32 / saias as f32;
            let y2 = yb - passo;
            for y in y2 as i32 - m.u(9.0)..=(y2 + m.f(1.2)) as i32 {
                for x in (cx - l2) as i32..=(cx + l2 + m.f(1.0)) as i32 {
                    let q = (x as f32 + 0.5 - cx) / l2;
                    if copa.opaque(x, y) && (y as f32) < y2 + m.f(1.2) - q * q * m.f(5.5) {
                        copa.set(x, y, tom(c, if q < -0.2 { 1 } else { 0 }));
                    }
                }
            }
        }
    }
    limpa(&mut copa);
    planta(m, s, &copa, (cx, base), larg * 0.62, 4.4)
}

/// Galhos nus, em forquilha.
fn galho(s: &mut Sprite, m: &Mao, g: &mut Rng, x: f32, y: f32, ang: f32, comp: f32, r: f32, n: i32) {
    let (sx, sy) = (x + ang.cos() * comp * 0.5 + g.r(-0.08, 0.08) * comp, y + ang.sin() * comp * 0.5);
    let (fx, fy) = (x + ang.cos() * comp, y + ang.sin() * comp - comp * 0.06);
    let c = &m.b.madeira[..4];
    if n > 0 {
        let ab = g.r(0.42, 0.72);
        let (la, lb) = (g.r(0.62, 0.80), g.r(0.62, 0.80));
        galho(s, m, g, fx, fy, ang - ab, comp * la, r * 0.66, n - 1);
        galho(s, m, g, fx, fy, ang + ab * 0.9, comp * lb, r * 0.66, n - 1);
    }
    tronco(s, m.sd ^ n as u32, &[(x, y, r), (sx, sy, r * 0.88), (fx, fy, (r * 0.68).max(0.6))], c);
}

pub fn seca(m: &Mao, v: usize) -> Arte {
    let (w, h, alto, r) = [(140.0, 126.0, 40.0, 6.6), (120.0, 110.0, 34.0, 5.8), (96.0, 86.0, 25.0, 4.8)][v];
    let mut s = m.tela(w, h);
    let (cx, base) = (m.f(w / 2.0), m.f(h - 7.0));
    let mut g = Rng::novo(m.sd ^ 0x99);
    let topo = base - m.f(alto);
    let niveis = if m.fino() { 3 } else { 2 };
    let l = m.f(alto * 0.72);
    galho(&mut s, m, &mut g, cx, topo + m.f(4.0), -2.18, l, m.f(r * 0.62), niveis);
    galho(&mut s, m, &mut g, cx, topo + m.f(4.0), -0.98, l * 0.92, m.f(r * 0.60), niveis);
    galho(&mut s, m, &mut g, cx + m.f(1.0), topo + m.f(13.0), -0.25, l * 0.55, m.f(r * 0.34), 1);
    pe(&mut s, m, cx, base, topo, m.f(r), &m.b.madeira[..4]);
    if m.fino() {
        // Oco: a marca de árvore velha.
        let (x, y) = (cx, base - m.f(alto * 0.52));
        elipse(&mut s, x, y, m.f(2.6), m.f(3.8), tom(&m.b.madeira, 0));
        for k in 0..m.u(4.0) {
            s.set((x + m.f(2.6)) as i32, y as i32 - m.u(2.0) + k, tom(&m.b.madeira, 4));
        }
    }
    if m.b.neve() {
        super::pincel::assenta(&mut s, &m.b.grama, m.f(2.4).max(1.0), 0.8, m.sd);
    }
    let vazio = Sprite::new(s.w, s.h);
    planta(m, s, &vazio, (cx, base), r * 3.4, r)
}

pub fn palmeira(m: &Mao, v: usize) -> Arte {
    let (w, h, inc, comp) = [(104.0, 128.0, 9.0, 40.0), (96.0, 112.0, -8.0, 36.0), (80.0, 90.0, 5.0, 30.0)][v];
    let mut s = m.tela(w, h);
    let b = m.b;
    let (cx, base) = (m.f(w / 2.0 - inc * 0.6), m.f(h - 6.0));
    let (tx, ty) = (m.f(w / 2.0 + inc * 0.6), m.f(comp * 0.92));
    let c = &b.madeira;
    // Estipe em anéis: cada anel tem luz em cima e fresta embaixo.
    let n = (base - ty) as i32;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let x = lerp(tx, cx, t.powf(1.6));
        let r = m.f(lerp(2.6, 4.2, t)) + if t > 0.93 { m.f(1.6) } else { 0.0 };
        let anel = i % m.m(5.0, 3);
        let abre = if anel == 0 { 0.7 } else { 0.0 };
        for px in (x - r - abre).round() as i32..(x + r + abre).round() as i32 {
            let u = (px as f32 + 0.5 - x) / r;
            let k = if u < -0.35 { 4 } else if u < 0.3 { 3 } else { 2 };
            s.set(px, ty as i32 + i, tom(c, if anel == m.m(5.0, 3) - 1 { 1 } else if anel == 0 { k } else { k - 1 }));
        }
    }
    // Folhas em arco, das de trás para as da frente, cada uma com nervura e recortes.
    let f = &b.folha;
    let mut fs: Vec<(f32, f32)> = (0..11).map(|i| (-1.12 + 5.38 * i as f32 / 10.0, 0.86 + m.h(i, 8) * 0.24)).collect();
    fs.sort_by(|a, b| a.0.sin().total_cmp(&b.0.sin()));
    let mut copa = Sprite::new(s.w, s.h);
    for (i, &(a, k)) in fs.iter().enumerate() {
        let l = m.f(comp) * k;
        let (dx, dy) = (a.cos(), a.sin());
        let passos = (l * 1.6) as i32;
        let claro = -(dx * 0.6 + dy * 0.6);
        for j in 0..=passos {
            let t = j as f32 / passos as f32;
            let x = tx + dx * l * t;
            let y = ty + dy * l * 0.42 * t - m.f(9.0) * (t * 3.1).sin() * (1.0 - dy.max(0.0) * 0.6) + m.f(20.0) * t * t * (0.7 + 0.3 * dx.abs());
            let meia = m.f(6.6) * (t * 3.0).sin().max(0.0).powf(0.6) * (1.0 - 0.35 * t) + 0.6;
            // Folíolos pendentes: a borda de baixo é serrilhada.
            for p in 0..=(meia * 1.5) as i32 {
                let den = (j / 2 + i as i32) % 4;
                if p as f32 > meia * [1.5, 1.2, 0.7, 1.3][den as usize] {
                    continue;
                }
                let q = if p == 0 { 3 } else if den == 2 { 0 } else if p as f32 > meia * 0.9 { 1 } else { 2 };
                let q = q + if claro > 0.25 { 1 } else if claro < -0.35 { -1 } else { 0 };
                copa.set(x as i32, y as i32 + p, tom(f, q));
            }
        }
    }
    limpa(&mut copa);
    let mut o = Sprite::new(s.w, s.h);
    for (dx, dy) in [(-3.4, 1.5), (3.0, 2.2), (0.0, 4.4)] {
        elipse(&mut o, tx + m.f(dx), ty + m.f(dy), m.f(3.2).max(1.4), m.f(3.2).max(1.4), tom(c, 1));
        elipse(&mut o, tx + m.f(dx - 0.8), ty + m.f(dy - 0.8), m.f(1.7).max(0.8), m.f(1.7).max(0.8), tom(c, 3));
    }
    copa.blit(&o, 0, 0);
    planta(m, s, &copa, (cx, base), comp * 0.62, 4.6)
}

pub fn cacto(m: &Mao, v: usize) -> Arte {
    let (w, h) = [(64.0, 98.0), (54.0, 80.0), (36.0, 60.0)][v];
    let mut s = m.tela(w, h);
    let (cx, base) = (m.f(w / 2.0), m.f(h - 5.0));
    let c = &m.b.folha;
    // Haste em gomos: cada gomo tem luz à esquerda e sulco escuro à direita, e acompanha a curva do braço.
    let haste = |s: &mut Sprite, nos: &[(f32, f32)], r: f32| {
        let (r, n) = (m.f(r), if r > 6.0 { 4 } else { 3 });
        let n = if m.fino() { n } else { n - 1 };
        for y in 0..s.h as i32 {
            for x in 0..s.w as i32 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let mut melhor = (f32::MAX, 0.0);
                for q in nos.windows(2) {
                    let ((x0, y0), (x1, y1)) = ((m.f(q[0].0), m.f(q[0].1)), (m.f(q[1].0), m.f(q[1].1)));
                    let (dx, dy) = (x1 - x0, y1 - y0);
                    let l2 = (dx * dx + dy * dy).max(0.01);
                    let t = (((px - x0) * dx + (py - y0) * dy) / l2).clamp(0.0, 1.0);
                    let (ax, ay) = (px - x0 - t * dx, py - y0 - t * dy);
                    let d = (ax * ax + ay * ay).sqrt();
                    // Lado: negativo para a luz (esquerda no trecho em pé, em cima no deitado).
                    let lado = if dy.abs() >= dx.abs() { ax } else { ay };
                    if d < melhor.0 {
                        melhor = (d, lado);
                    }
                }
                if melhor.0 > r {
                    continue;
                }
                let u = ((melhor.1 / r + 1.0) * 0.5).clamp(0.0, 0.999) * n as f32;
                let (g, f) = (u as i32, u.fract());
                let base = 4 - g * 4 / n;
                let k = if f > 0.72 { base - 2 } else if f < 0.3 { base } else { base - 1 };
                s.set(x, y, tom(c, k.max(0)));
            }
        }
    };
    let (b, meio) = (h - 5.0, w / 2.0);
    match v {
        0 => {
            haste(&mut s, &[(meio + 8.0, b - 34.0), (meio + 21.0, b - 36.0), (meio + 22.0, b - 58.0)], 5.2);
            haste(&mut s, &[(meio - 8.0, b - 26.0), (meio - 21.0, b - 28.0), (meio - 22.0, b - 48.0)], 5.2);
            haste(&mut s, &[(meio, b - 2.0), (meio, b - 80.0)], 9.0);
        }
        1 => {
            haste(&mut s, &[(meio + 6.0, b - 24.0), (meio + 17.0, b - 25.0), (meio + 18.0, b - 44.0)], 4.6);
            haste(&mut s, &[(meio, b - 2.0), (meio - 1.0, b - 64.0)], 8.0);
        }
        _ => {
            haste(&mut s, &[(meio + 5.0, b - 12.0), (meio + 9.0, b - 26.0)], 4.4);
            haste(&mut s, &[(meio, b - 2.0), (meio - 2.0, b - 44.0)], 7.0);
        }
    }
    // Espinhos: traços claros nos gomos, em fileiras desencontradas.
    let passo = m.m(8.0, 5);
    let o = s.clone();
    for j in 0..s.h as i32 / passo {
        for i in 0..s.w as i32 / passo.max(1) {
            let (x, y) = (i * passo + (j % 2) * passo / 2 + 2, j * passo + 3);
            if (-1..=1).all(|k| o.opaque(x + k, y) && o.opaque(x, y + k)) {
                s.set(x, y, tom(&m.b.reboco, 3));
                if m.fino() {
                    s.set(x + 1, y + 1, tom(&m.b.reboco, 2));
                }
            }
        }
    }
    // Flor no topo do mais alto.
    if v < 2 {
        let (x, y) = (cx as i32 - if v == 1 { m.u(1.0) } else { 0 }, (base - m.f([88.0, 71.0][v])) as i32);
        elipse(&mut s, x as f32, y as f32, m.f(4.0).max(1.6), m.f(2.8).max(1.2), tom(&m.b.flor, 2));
        elipse(&mut s, x as f32 - 0.6, y as f32 - 0.6, m.f(2.6).max(1.0), m.f(1.6).max(0.8), tom(&m.b.flor, 3));
        s.set(x - 1, y - 1, tom(&m.b.ouro, 2));
        s.set(x, y - 1, tom(&m.b.ouro, 2));
    }
    let vazio = Sprite::new(s.w, s.h);
    planta(m, s, &vazio, (cx, base), if v == 2 { 15.0 } else { 19.0 }, 6.0)
}

pub fn arbusto(m: &Mao, v: usize) -> Arte {
    let (w, h, rx, ry, n) = [(64.0, 50.0, 25.0, 17.0, 10.0), (54.0, 42.0, 20.0, 14.0, 9.0), (46.0, 36.0, 16.0, 11.0, 8.0)][v];
    let mut s = m.tela(w, h);
    let (cx, base) = (m.f(w / 2.0), m.f(h - 5.0));
    copa(&mut s, m.sd, &macos(m.sd ^ 3, cx, base - m.f(ry), m.f(rx), m.f(ry), m.f(n)), &m.b.folha, tam_folha(m) * 0.92);
    // Chato embaixo: o arbusto senta no chão em vez de flutuar.
    for y in base as i32 + m.m(1.0, 1)..s.h as i32 {
        for x in 0..s.w as i32 {
            s.set(x, y, 0);
        }
    }
    if v != 1 && !m.b.neve() {
        let mut g = Rng::novo(m.sd ^ 0x5A);
        for i in 0..5 {
            let a = i as f32 * 2.4;
            let (x, y) = ((cx + a.cos() * m.f(rx) * 0.66 * g.r(0.4, 1.0)) as i32, (base - m.f(ry) + a.sin() * m.f(ry) * 0.6 * g.r(0.4, 1.0)) as i32);
            if m.fino() {
                for (dx, dy, k) in [(0, 0, 1), (1, 0, 1), (0, 1, 1), (1, 1, 0)] {
                    s.set(x + dx, y + dy, tom(&m.b.verm, k));
                }
                s.set(x, y - 1, tom(&m.b.folha, 0));
            } else {
                s.set(x, y, tom(&m.b.verm, 1));
                s.set(x, y + 1, tom(&m.b.verm, 0));
            }
        }
    }
    let vazio = Sprite::new(s.w, s.h);
    planta(m, s, &vazio, (cx, base), rx * 0.98, rx * 0.44)
}
