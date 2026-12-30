//! Objetos da masmorra: estante, mesa, cama, altar, grade, armadilha, correntes, tocha e portas. O que fica pendurado
//! na parede tem o pivô no pé dela, para se ordenar junto com o chão da sala.
use super::pincel::*;
use super::Arte;
use crate::arte::*;
use pf_core::{dither::hash, Rect, Sprite};
use std::f32::consts::TAU;

/// Altura da face da parede da masmorra, em tiles.
pub const PAREDE: i32 = 3;

fn posto(m: &Mao, mut s: Sprite, cx: f32, base: f32, sombra: f32, solido: Vec<Rect>) -> Arte {
    m.contorno(&mut s);
    let s = if sombra > 0.0 { m.com_sombra(&s, cx, base, m.f(sombra), m.f(sombra * 0.24)) } else { s };
    Arte::nova(vec![s], 0, (cx.round() as i32, base.round() as i32), solido)
}
fn pe(m: &Mao, cx: f32, base: f32, dx: f32, dy: f32) -> Rect {
    let (x, y) = (cx.round() as i32, base.round() as i32);
    rect(x - m.m(dx, 2), y - m.m(dy, 2), x + m.m(dx, 2), y + m.m(1.0, 1))
}

pub fn estante(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(80.0, 104.0);
    let b = m.b;
    let c = &b.madeira;
    let (x0, x1, y0, base) = (m.u(8.0), m.u(72.0), m.u(8.0), m.u(96.0));
    // Tampo visto de cima, laterais e fundo escuro.
    placa(&mut s, rect(x0 - m.u(2.0), y0, x1 + m.u(2.0), y0 + m.u(9.0)), c, 3);
    ret(&mut s, x0, y0 + m.u(9.0), x1, base, c[0]);
    let q = m.m(4.0, 2);
    placa(&mut s, rect(x0, y0 + m.u(9.0), x0 + q, base), c, 3);
    placa(&mut s, rect(x1 - q, y0 + m.u(9.0), x1, base), c, 2);
    let n = 3;
    let alt = (base - m.u(6.0) - y0 - m.u(9.0)) / n;
    let lombadas: [[u8; 3]; 6] = [
        [b.verm[0], b.verm[1], b.telha[3]], [b.agua[0], b.agua[1], b.agua[2]], [b.folha[0], b.folha[1], b.folha[2]],
        [b.madeira[1], b.madeira[3], b.madeira[4]], [b.flor[0], b.flor[1], b.flor[2]], [b.reboco[0], b.reboco[1], b.reboco[2]],
    ];
    for j in 0..n {
        let (a, z) = (y0 + m.u(9.0) + j * alt, y0 + m.u(9.0) + (j + 1) * alt);
        let mut x = x0 + q + 1;
        let mut i = 0;
        while x < x1 - q - m.m(3.0, 2) {
            let h = hash(i, j, m.sd ^ v as u32);
            let l = m.m(3.0 + h * 3.0, 2);
            // Vãos: um vaso ou um livro tombado de vez em quando.
            if h > 0.90 || v == 1 && (i + j * 3) % 7 == 5 {
                x += m.m(8.0, 4);
                if m.fino() && x < x1 - q - m.u(6.0) {
                    elipse(&mut s, x as f32 - m.f(4.0), z as f32 - m.f(7.0), m.f(3.4), m.f(3.4), b.ouro[1]);
                    ret(&mut s, x - m.u(5.0), z - m.u(5.0), x - m.u(3.0), z - m.m(3.0, 1), b.ouro[0]);
                    s.set(x - m.u(5.0), z - m.u(9.0), b.ouro[2]);
                }
                i += 1;
                continue;
            }
            let cor = lombadas[(hash(i, j, m.sd ^ 0x31) * 6.0) as usize % 6];
            let topo = a + m.m(4.0, 2) + (hash(i, j, m.sd ^ 0x62) * m.f(7.0)) as i32;
            for y in topo..z - m.m(3.0, 1) {
                for k in 0..l {
                    if x + k < x1 - q {
                        let faixa = m.fino() && (y == topo + 3 || y == z - m.u(7.0));
                        s.set(x + k, y, if faixa { b.ouro[1] } else if k == 0 { cor[2] } else if k == l - 1 { cor[0] } else { cor[1] });
                    }
                }
            }
            x += l;
            i += 1;
        }
        placa(&mut s, rect(x0 + q, z - m.m(3.0, 1), x1 - q, z + m.m(1.0, 1)), c, 3);
        for x in x0 + q..x1 - q {
            s.set(x, a + if j == 0 { 0 } else { m.m(1.0, 1) }, c[0]);
        }
    }
    placa(&mut s, rect(x0, base - m.u(6.0), x1, base), c, 2);
    posto(m, s, m.f(40.0), base as f32, 0.0, vec![rect(x0, base - m.u(20.0), x1, base)])
}

/// Tampo em perspectiva com pés: (largura, fundo, altura).
fn tampo(s: &mut Sprite, m: &Mao, x0: i32, x1: i32, y0: i32, y1: i32, base: i32) {
    let c = &m.b.madeira;
    for (x, k) in [(x0 + m.u(2.0), 2), (x1 - m.u(8.0), 1)] {
        ret(s, x, y1, x + m.m(6.0, 3), base, tom(c, k));
        ret(s, x, y1, x + m.m(2.0, 1), base, tom(c, k + 1));
    }
    tabuas(s, rect(x0, y0, x1, y1), c, m.m(7.0, 4), false, 3, m.sd);
    for x in x0..x1 {
        s.set(x, y0, c[4]);
    }
    placa(s, rect(x0, y1, x1, y1 + m.m(5.0, 2)), c, 2);
    ret(s, x0 + m.u(8.0), y1 + m.m(5.0, 2), x1 - m.u(8.0), y1 + m.m(7.0, 3), c[0]);
}

pub fn mesa(m: &Mao, v: usize) -> Arte {
    let larg = [78.0, 104.0][v];
    let mut s = m.tela(larg + 14.0, 70.0);
    let b = m.b;
    let (x0, x1, base) = (m.u(7.0), m.u(7.0 + larg), m.u(62.0));
    let (y0, y1) = (m.u(16.0), m.u(42.0));
    tampo(&mut s, m, x0, x1, y0, y1, base);
    let vela = |s: &mut Sprite, x: f32, y: f32| {
        ret(s, m.u(x) - m.m(2.0, 1), m.u(y) - m.u(9.0), m.u(x) + m.m(2.0, 1), m.u(y), b.reboco[3]);
        ret(s, m.u(x) + m.m(1.0, 0), m.u(y) - m.u(9.0), m.u(x) + m.m(2.0, 1), m.u(y), b.reboco[1]);
        elipse(s, m.f(x), m.f(y - 13.0), m.f(2.2).max(1.0), m.f(3.6).max(1.6), b.ouro[1]);
        elipse(s, m.f(x), m.f(y - 12.4), m.f(1.2).max(0.7), m.f(2.0).max(1.0), b.ouro[2]);
        ret(s, m.u(x) - m.m(4.0, 2), m.u(y), m.u(x) + m.m(4.0, 2), m.u(y) + m.m(2.0, 1), b.ouro[0]);
    };
    if v == 0 {
        // Livro aberto, tinteiro e vela.
        let (x, y) = (m.u(40.0), m.u(24.0));
        for d in [-1, 1] {
            for i in 0..m.u(12.0) {
                for j in 0..m.u(13.0) {
                    let k = if i < 1 { 1 } else if j == 0 { 3 } else if m.fino() && j % 3 == 0 && i > 2 && i < m.u(10.0) { 0 } else { 3 - (d > 0) as i32 };
                    s.set(x + d * i, y + j - (i > 1 && i < m.u(8.0)) as i32, tom(&b.reboco, k));
                }
            }
        }
        vela(&mut s, 67.0, 34.0);
        ret(&mut s, m.u(18.0), m.u(26.0), m.u(24.0), m.u(33.0), b.agua[0]);
        linha(&mut s, m.f(22.0), m.f(26.0), m.f(27.0), m.f(16.0), b.reboco[3]);
    } else {
        // Refeição: pão, pratos, caneca.
        for (x, y) in [(28.0, 28.0), (84.0, 30.0)] {
            oval(&mut s, m.f(x), m.f(y), m.f(9.0), m.f(5.4), &b.pedra, |u, w| if u * u + w * w > 0.6 { 4 } else { 3 });
            oval(&mut s, m.f(x), m.f(y - 1.0), m.f(4.6), m.f(3.0), &[b.telha[1], b.telha[2], b.telha[3]], |u, w| if u + w < 0.0 { 2 } else { 1 });
        }
        oval(&mut s, m.f(56.0), m.f(26.0), m.f(12.0), m.f(6.0), &b.madeira, |u, w| if (u * 2.4 + 9.0).fract() < 0.2 && w < 0.4 { 2 } else if u + w < -0.3 { 4 } else { 3 });
        cilindro(&mut s, m.f(102.0), m.u(22.0), m.u(33.0), |_| m.f(4.4), &b.pedra, 3, |_, _, _| 0);
        vela(&mut s, 69.0, 38.0);
    }
    posto(m, s, m.f(7.0 + larg / 2.0), base as f32, larg * 0.52, vec![rect(x0, base - m.u(26.0), x1, base)])
}

pub fn cadeira(m: &Mao, _: usize) -> Arte {
    let mut s = m.tela(40.0, 60.0);
    let c = &m.b.madeira;
    let (x0, x1, base) = (m.u(8.0), m.u(32.0), m.u(54.0));
    for x in [x0, x1 - m.m(4.0, 2)] {
        ret(&mut s, x, m.u(6.0), x + m.m(4.0, 2), base, c[2]);
        ret(&mut s, x, m.u(6.0), x + 1, base, c[3]);
    }
    for y in [10.0, 20.0] {
        placa(&mut s, rect(x0, m.u(y), x1, m.u(y) + m.m(6.0, 3)), c, 3);
    }
    placa(&mut s, rect(x0 - 1, m.u(33.0), x1 + 1, m.u(41.0)), c, 3);
    ret(&mut s, x0, m.u(41.0), x1, m.u(43.0), c[1]);
    posto(m, s, m.f(20.0), base as f32, 13.0, vec![pe(m, m.f(20.0), base as f32, 11.0, 12.0)])
}

pub fn cama(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(62.0, 100.0);
    let b = m.b;
    let c = &b.madeira;
    let (x0, x1, base) = (m.u(8.0), m.u(54.0), m.u(93.0));
    // Cabeceira, colchão, travesseiro, colcha dobrada e o pé da cama.
    placa(&mut s, rect(x0 - m.u(1.0), m.u(6.0), x1 + m.u(1.0), m.u(28.0)), c, 2);
    placa(&mut s, rect(x0 - m.u(3.0), m.u(4.0), x1 + m.u(3.0), m.u(9.0)), c, 3);
    ret(&mut s, x0, m.u(24.0), x1, m.u(80.0), b.reboco[2]);
    for y in m.u(24.0)..m.u(80.0) {
        ret(&mut s, x1 - m.m(3.0, 1), y, x1, y + 1, b.reboco[1]);
    }
    placa(&mut s, rect(x0 + m.u(6.0), m.u(25.0), x1 - m.u(6.0), m.u(38.0)), &b.reboco, 2);
    ret(&mut s, x0 + m.u(9.0), m.u(33.0), x1 - m.u(12.0), m.u(33.0) + 1, b.reboco[1]);
    let cor = if v == 0 { [b.verm[0], b.verm[0], b.verm[1], b.telha[3]] } else { [b.agua[0], b.agua[0], b.agua[1], b.agua[2]] };
    for y in m.u(43.0)..m.u(82.0) {
        for x in x0 - 1..x1 + 1 {
            let u = (x - x0) as f32 / (x1 - x0) as f32;
            let dobra = ((u * 5.0) + zz(y as f32 / m.f(9.0), m.sd) * 0.3).rem_euclid(1.0) < 0.12;
            let k = if y < m.u(49.0) { 3 } else if u > 0.86 { 0 } else if dobra { 1 } else { 2 };
            s.set(x, y, tom(&cor, k));
        }
    }
    ret(&mut s, x0 - 1, m.u(49.0), x1 + 1, m.u(49.0) + 1, cor[0]);
    placa(&mut s, rect(x0 - m.u(3.0), m.u(78.0), x1 + m.u(3.0), base - m.u(3.0)), c, 3);
    for x in [x0 - m.u(3.0), x1 - m.u(2.0)] {
        placa(&mut s, rect(x, m.u(74.0), x + m.m(5.0, 2), base), c, 3);
    }
    posto(m, s, m.f(31.0), base as f32, 0.0, vec![rect(x0 - m.u(3.0), base - m.u(68.0), x1 + m.u(3.0), base)])
}

/// Altar de pedra com toalha e velas; a chama vive em 4 quadros.
pub fn altar(m: &Mao, _: usize) -> Arte {
    let b = m.b;
    let (cx, base) = (m.f(56.0), m.u(76.0));
    let quadros = (0..4).map(|q| {
        let mut s = m.tela(112.0, 84.0);
        let c = &b.pedra;
        let (x0, x1) = (m.u(12.0), m.u(100.0));
        placa(&mut s, rect(x0 - m.u(5.0), base - m.u(8.0), x1 + m.u(5.0), base), c, 3);
        alvenaria(&mut s, rect(x0, m.u(46.0), x1, base - m.u(8.0)), c, m.m(11.0, 5), 2, m.sd);
        placa(&mut s, rect(x0 - m.u(4.0), m.u(28.0), x1 + m.u(4.0), m.u(48.0)), c, 4);
        ret(&mut s, x0 - m.u(4.0), m.u(43.0), x1 + m.u(4.0), m.u(48.0), c[2]);
        // Toalha que cai na frente, com barra dourada.
        let (a, z) = (cx as i32 - m.u(17.0), cx as i32 + m.u(17.0));
        for y in m.u(28.0)..m.u(65.0) {
            for x in a..z {
                let bic = (x - a).min(z - 1 - x);
                if y > m.u(58.0) && (y - m.u(58.0)) > bic {
                    continue;
                }
                let k = if x == a { b.telha[2] } else if x >= z - m.u(5.0) || y == m.u(47.0) { b.verm[0] } else { b.verm[1] };
                let barra = bic >= m.m(2.0, 1) && bic < m.m(4.0, 2);
                s.set(x, y, if barra { b.ouro[1] } else { k });
            }
        }
        let y = m.f(53.0);
        for (dx, dy) in [(0.0, -1.0), (0.0, 1.0), (-1.0, 0.0), (1.0, 0.0)] {
            for i in 0..m.m(5.0, 2) {
                ret(&mut s, (cx + dx * i as f32) as i32, (y + dy * i as f32) as i32, (cx + dx * i as f32) as i32 + m.m(2.0, 1), (y + dy * i as f32) as i32 + m.m(2.0, 1), b.ouro[2]);
            }
        }
        // Cálice no meio e castiçais nas pontas.
        cilindro(&mut s, cx, m.u(17.0), m.u(25.0), |q| m.f(6.0) - (q - m.u(17.0)) as f32 * 0.45, &[b.madeira[2], b.ouro[0], b.ouro[1], b.ouro[2]], 2, |_, _, _| 0);
        ret(&mut s, cx as i32 - m.m(1.0, 1), m.u(25.0), cx as i32 + m.m(2.0, 1), m.u(31.0), b.ouro[1]);
        ret(&mut s, cx as i32 - m.u(5.0), m.u(31.0), cx as i32 + m.u(5.0), m.u(33.0), b.ouro[0]);
        for (i, dx) in [-36.0f32, -27.0, 27.0, 36.0].into_iter().enumerate() {
            let (x, topo) = (cx + m.f(dx), m.f([16.0, 21.0, 21.0, 16.0][i]));
            ret(&mut s, x as i32 - m.m(3.0, 1), m.u(31.0), x as i32 + m.m(3.0, 1), m.u(34.0), b.ouro[1]);
            cilindro(&mut s, x, topo as i32, m.u(31.0), |_| m.f(2.4).max(1.1), &b.reboco, 2, |_, _, _| 0);
            pavio(&mut s, m, x, topo, q as f32 / 4.0 + i as f32 * 0.27);
        }
        m.contorno(&mut s);
        m.com_sombra(&s, cx, base as f32, m.f(52.0), m.f(6.0))
    }).collect();
    Arte::nova(quadros, 110, (cx as i32, base), vec![rect(m.u(7.0), base - m.u(30.0), m.u(105.0), base)])
}

/// Chama de vela.
fn pavio(s: &mut Sprite, m: &Mao, x: f32, topo: f32, fase: f32) {
    let a = TAU * fase;
    let h = m.f(6.4 + a.sin()).max(2.6);
    for j in 0..h as i32 {
        let t = j as f32 / h;
        let l = (m.f(2.2) * (1.0 - t).powf(0.7)).max(0.6);
        let px = x + a.cos() * m.f(0.9) * t;
        for k in (px - l).round() as i32..((px + l).round() as i32).max((px - l).round() as i32 + 1) {
            s.set(k, topo as i32 - 1 - j, if t < 0.45 { m.b.ouro[2] } else { m.b.ouro[1] });
        }
    }
}

/// Grade de cela: um tile de largura, encosta na vizinha.
pub fn grade(m: &Mao, _: usize) -> Arte {
    let mut s = m.tela(32.0, 84.0);
    let c = &m.b.pedra;
    let (w, base) = (m.t, m.u(80.0));
    let y0 = m.u(4.0);
    let p = m.m(8.0, 4);
    for i in 0..w / p {
        let x = i * p + p / 2 - m.m(1.5, 1);
        for y in y0..base {
            for q in 0..m.m(3.0, 2) {
                s.set(x + q, y, tom(c, if q == 0 { 4 } else if q == 1 { 2 } else { 1 }));
            }
        }
        // Ponta de lança.
        for j in 0..m.m(4.0, 2) {
            for q in -(m.m(4.0, 2) - j) / 2..=(m.m(4.0, 2) - j) / 2 {
                s.set(x + 1 + q, y0 - j, c[if q < 0 { 4 } else { 2 }]);
            }
        }
    }
    for y in [m.u(14.0), m.u(44.0), base - m.u(8.0)] {
        ret(&mut s, 0, y, w, y + m.m(4.0, 2), c[2]);
        ret(&mut s, 0, y, w, y + 1, c[4]);
        ret(&mut s, 0, y + m.m(4.0, 2) - 1, w, y + m.m(4.0, 2), c[0]);
    }
    posto(m, s, w as f32 / 2.0, base as f32, 0.0, vec![rect(0, base - m.u(8.0), w, base)])
}

/// Espetos que sobem do chão: oito quadros, os três primeiros recolhidos.
pub fn armadilha(m: &Mao, _: usize) -> Arte {
    let c = m.b.pedra.clone();
    let t = m.t;
    let quadros = [0.0f32, 0.0, 0.0, 0.35, 1.0, 1.0, 1.0, 0.45].iter().map(|&h| {
        let mut s = Sprite::new(t as usize, (t + m.u(14.0)) as usize);
        let y0 = m.u(14.0);
        // Placa de ferro rente ao chão, com os furos.
        for y in y0 + 1..y0 + t - 1 {
            for x in 1..t - 1 {
                let k = if y == y0 + 1 || x == 1 { 3 } else if y == y0 + t - 2 || x == t - 2 { 0 } else { 1 };
                s.set(x, y, c[k]);
            }
        }
        let p = t / 3;
        for j in 0..3 {
            for i in 0..3 {
                let (x, y) = (i * p + p / 2, y0 + j * p + p / 2 + m.u(2.0));
                elipse(&mut s, x as f32 + 0.5, y as f32, m.f(3.4).max(1.6), m.f(2.0).max(1.0), m.b.sombra[0]);
                let alt = (m.f(17.0) * h) as i32;
                for k in 0..alt {
                    let l = (m.f(2.6).max(1.1) * (1.0 - k as f32 / alt as f32)).max(0.4);
                    for q in (x as f32 - l).round() as i32..=(x as f32 + l).round() as i32 {
                        s.set(q, y - k, c[if q < x { 4 } else if q == x { 3 } else { 2 }]);
                    }
                }
            }
        }
        s
    }).collect();
    Arte::nova(quadros, 110, (t / 2, m.u(14.0) + t / 2), vec![])
}

/// Pendura um enfeite na parede: o pivô fica no pé dela, `alto` tiles abaixo do sprite.
fn na_parede(m: &Mao, quadros: Vec<Sprite>, ms: u32, cx: i32, y_teto: i32) -> Arte {
    Arte::nova(quadros, ms, (cx, y_teto + PAREDE * m.t), vec![])
}

pub fn correntes(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(40.0, 80.0);
    let c = &m.b.pedra;
    let elo = |s: &mut Sprite, x: i32, y: i32, i: i32| {
        // Elos alternados: um de frente, um de lado.
        if i % 2 == 0 {
            for (dx, dy, k) in [(0, 0, 4), (1, 0, 3), (-1, 1, 4), (2, 1, 2), (-1, 2, 3), (2, 2, 1), (0, 3, 2), (1, 3, 1)] {
                s.set(x + dx, y + dy, c[k]);
            }
        } else {
            for dy in 0..4 {
                s.set(x, y + dy, c[4]);
                s.set(x + 1, y + dy, c[1]);
            }
        }
    };
    let l: &[(f32, f32)] = [&[(10.0, 46.0), (28.0, 46.0)][..], &[(19.0, 56.0)][..]][v];
    for &(x, comp) in l {
        let (x, y0) = (m.u(x), m.u(10.0));
        placa(&mut s, rect(x - m.m(3.0, 2), y0 - m.u(5.0), x + m.m(5.0, 3), y0 + 1), c, 2);
        let n = m.u(comp) / 3;
        for i in 0..n {
            elo(&mut s, x, y0 + i * 3, i);
        }
        // Algema aberta.
        let y = y0 + n * 3;
        for i in 0..14 {
            let a = 0.6 + i as f32 / 14.0 * 5.0;
            ret(&mut s, (x as f32 + 0.5 + a.sin() * m.f(5.0).max(2.4)) as i32, (y as f32 + m.f(5.0).max(2.4) - a.cos() * m.f(5.0).max(2.4)) as i32, (x as f32 + 0.5 + a.sin() * m.f(5.0).max(2.4)) as i32 + m.m(2.0, 1), (y as f32 + m.f(5.0).max(2.4) - a.cos() * m.f(5.0).max(2.4)) as i32 + m.m(2.0, 1), c[if a > 3.0 { 4 } else { 2 }]);
        }
    }
    m.contorno(&mut s);
    na_parede(m, vec![s], 0, m.u(20.0), 0)
}

pub fn tocha(m: &Mao, _: usize) -> Arte {
    let b = m.b;
    let cx = m.f(16.0);
    let quadros = (0..8).map(|q| {
        let f = q as f32 / 8.0;
        let mut s = m.tela(32.0, 72.0);
        // Suporte de ferro e cabo.
        placa(&mut s, rect(m.u(12.0), m.u(48.0), m.u(20.0), m.u(60.0)), &b.pedra, 2);
        for y in m.u(34.0)..m.u(58.0) {
            for k in -m.m(2.0, 1)..m.m(2.0, 1) {
                s.set(cx as i32 + k, y, tom(&b.madeira, if k < 0 { 3 } else { 1 }));
            }
        }
        placa(&mut s, rect(cx as i32 - m.m(5.0, 2), m.u(32.0), cx as i32 + m.m(5.0, 2), m.u(38.0)), &b.pedra, 3);
        for (k, c) in [b.verm[1], b.telha[3], b.ouro[1], b.ouro[2]].into_iter().enumerate() {
            let e = [1.0, 0.8, 0.6, 0.34][k];
            for (dx, h, fa) in [(-0.42f32, 0.66f32, 0.0f32), (0.42, 0.74, 0.5), (0.0, 1.0, 0.25)] {
                let a = TAU * (f + fa);
                let alt = m.f(25.0) * h * e * (0.9 + 0.14 * a.sin());
                for j in 0..=alt as i32 {
                    let t = j as f32 / alt;
                    let l = m.f(6.0) * e.powf(0.8) * (1.0 - t).powf(0.8) * (0.75 + 0.7 * (t * 3.1).sin()) * if dx == 0.0 { 1.0 } else { 0.72 };
                    let x = cx + m.f(6.0) * dx * (1.0 - t * 0.4) + m.f(1.8) * (a + 1.0).cos() * t * t;
                    for px in (x - l).round() as i32..(x + l).round() as i32 {
                        s.set(px, m.u(33.0) - j, c);
                    }
                }
            }
        }
        m.contorno(&mut s);
        s
    }).collect();
    na_parede(m, quadros, 110, cx as i32, m.u(-6.0))
}

pub fn estandarte(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(48.0, 86.0);
    let b = m.b;
    let cor = if v == 0 { [b.verm[0], b.verm[0], b.verm[1], b.telha[3]] } else { [b.agua[0], b.agua[0], b.agua[1], b.agua[2]] };
    let (x0, x1) = (m.u(9.0), m.u(39.0));
    ret(&mut s, x0 - m.u(5.0), m.u(8.0), x1 + m.u(5.0), m.u(8.0) + m.m(4.0, 2), b.ouro[1]);
    ret(&mut s, x0 - m.u(5.0), m.u(8.0), x1 + m.u(5.0), m.u(8.0) + 1, b.ouro[2]);
    for x in x0..x1 {
        let u = (x - x0) as f32 / (x1 - x0) as f32;
        let fim = m.u(64.0) + (m.f(14.0) * (1.0 - (u * 2.0 - 1.0).abs())) as i32;
        for y in m.u(12.0)..fim {
            let barra = x < x0 + m.m(3.0, 1) || x >= x1 - m.m(3.0, 1) || y >= fim - m.m(4.0, 2);
            let k = if (u * 3.0 + zz(y as f32 / m.f(16.0), m.sd) * 0.2).rem_euclid(1.0) < 0.2 { 1 } else if u > 0.8 { 1 } else if y < m.u(15.0) { 0 } else { 2 };
            s.set(x, y, if barra { b.ouro[if u > 0.5 { 0 } else { 1 }] } else { tom(&cor, k) });
        }
    }
    // Emblema: losango com estrela.
    let (cx, cy) = (m.f(24.0), m.f(40.0));
    for y in -m.u(12.0)..=m.u(12.0) {
        for x in -m.u(9.0)..=m.u(9.0) {
            let d = x.abs() as f32 / m.f(9.0) + y.abs() as f32 / m.f(12.0);
            if d <= 1.0 {
                s.set(cx as i32 + x, cy as i32 + y, if d > 0.72 { b.ouro[1] } else if x.abs().min(y.abs()) < m.m(2.0, 1) && d < 0.6 { b.ouro[2] } else { cor[0] });
            }
        }
    }
    m.contorno(&mut s);
    na_parede(m, vec![s], 0, m.u(24.0), 0)
}

/// Porta dentro da face da parede: ocupa a altura inteira dela.
pub fn porta_masmorra(m: &Mao, v: usize) -> Arte {
    let b = m.b;
    let c = &b.pedra;
    let t = m.t;
    let mut s = Sprite::new(m.u(72.0) as usize, (PAREDE * t) as usize);
    let (cx, base) = (m.f(36.0), PAREDE * t);
    let (l, topo) = (m.f(21.0), m.f(10.0));
    for y in m.u(2.0)..base {
        for x in 0..s.w as i32 {
            let dx = x as f32 + 0.5 - cx;
            let arco = |r: f32, y0: f32| { let dy = (y as f32 + 0.5 - y0) / r; dy >= 0.0 && dx.abs() <= if dy < 1.0 { r * (1.0 - (1.0 - dy).powi(2)).sqrt() } else { r } };
            if arco(l, topo) {
                if v == 1 {
                    // Passagem aberta: escuro com os degraus sumindo.
                    let d = base - y;
                    s.set(x, y, if d < m.u(18.0) && d % m.m(6.0, 3) == 0 { c[1] } else if d < m.u(18.0) { c[0] } else { b.sombra[0] });
                } else {
                    let p = (dx + l) as i32 % m.m(8.0, 4);
                    let k = if p == m.m(8.0, 4) - 1 { 0 } else if p == 0 { 3 } else { 2 };
                    let f = [0.22, 0.70].iter().any(|f| { let q = y as f32 - topo - (base as f32 - topo) * f; q >= 0.0 && q < m.f(6.0) });
                    s.set(x, y, if f { tom(c, if p == 2 { 4 } else { 2 }) } else { tom(&b.madeira, if arco(l - m.f(2.4).max(1.0), topo + m.f(2.4)) { k } else { 0 }) });
                }
            } else if arco(l + m.f(9.0), topo - m.f(9.0)) {
                // Ombreira em aduelas.
                let a = if (y as f32) < topo + l { (dx.atan2(topo + l - y as f32) * 5.0).floor() as i32 } else { (y - base) / m.m(12.0, 6) };
                let junta = if (y as f32) < topo + l { (dx.atan2(topo + l - y as f32) * 5.0).rem_euclid(1.0) < 0.12 } else { (base - y) % m.m(12.0, 6) == 0 };
                let k = if junta { 0 } else if hash(a, 1, m.sd) < 0.3 { 2 } else { 3 };
                s.set(x, y, tom(c, k + if !junta && dx < 0.0 { 1 } else { 0 }));
            }
        }
    }
    if v == 0 {
        let (x, y) = ((cx + l * 0.55) as i32, base - m.u(38.0));
        elipse(&mut s, x as f32, y as f32, m.f(4.0).max(1.8), m.f(4.0).max(1.8), b.ouro[1]);
        elipse(&mut s, x as f32, y as f32, m.f(2.0).max(0.8), m.f(2.0).max(0.8), b.madeira[0]);
        s.set(x - m.u(2.0), y - m.u(3.0), b.ouro[2]);
    }
    m.contorno(&mut s);
    Arte::nova(vec![s], 0, (cx as i32, base), vec![])
}

/// Escada que desce: o fim de um andar.
pub fn alcapao(m: &Mao, _: usize) -> Arte {
    let c = &m.b.pedra;
    let mut s = m.tela(84.0, 68.0);
    let (x0, x1, y0, y1) = (m.u(6.0), m.u(78.0), m.u(6.0), m.u(62.0));
    placa(&mut s, rect(x0, y0, x1, y1), c, 3);
    let q = m.m(7.0, 3);
    ret(&mut s, x0 + q, y0 + q, x1 - q, y1 - m.m(3.0, 1), m.b.sombra[0]);
    let n = 5;
    let (a, z) = (y0 + q, y1 - m.m(3.0, 1));
    for i in 0..n {
        // Do degrau de baixo (perto, claro) ao de cima da tela (fundo, some no escuro).
        let (ya, yb) = (z - (i + 1) * (z - a) / n, z - i * (z - a) / n);
        let k = [4, 3, 2, 1, 0][i as usize];
        ret(&mut s, x0 + q, ya, x1 - q, yb, tom(c, k - 1));
        ret(&mut s, x0 + q, ya, x1 - q, ya + (yb - ya) / 2, tom(c, k));
    }
    Arte::nova(vec![s], 0, (m.u(42.0), y1), vec![rect(x0, y0, x0 + q, y1), rect(x1 - q, y0, x1, y1), rect(x0, y0, x1, y0 + q)])
}

pub fn vaso(m: &Mao, v: usize) -> Arte {
    let mut s = m.tela(40.0, 50.0);
    let b = m.b;
    let (cx, base) = (m.f(20.0), m.u(44.0));
    let c = [[b.madeira[1], b.telha[1], b.telha[2], b.telha[3]], [b.agua[0], b.agua[1], b.agua[2], b.agua[3]], [b.madeira[1], b.madeira[2], b.madeira[3], b.madeira[4]]][v];
    let (topo, bojo) = (m.u([8.0, 12.0, 14.0][v]), [13.0, 12.0, 14.0][v]);
    let perf = |y: i32| {
        let t = (y - topo) as f32 / (base - topo) as f32;
        m.f(if t < 0.12 { 7.4 } else if t < 0.24 { 5.4 } else { 6.4 + (bojo - 6.4) * ((t - 0.24) / 0.76 * 3.1416).sin().max(0.0).powf(0.7) })
    };
    cilindro(&mut s, cx, topo, base, perf, &c, 2, |_, y, _| {
        let t = (y - topo) as f32 / (base - topo) as f32;
        if (0.40..0.46).contains(&t) || (0.62..0.68).contains(&t) { -1 } else if t < 0.05 { 1 } else { 0 }
    });
    for i in 0..5 {
        // Friso pintado entre as duas linhas.
        let x = cx + m.f(-9.0 + i as f32 * 4.5);
        let y = topo + ((base - topo) as f32 * 0.54) as i32;
        if s.opaque(x as i32, y) {
            ret(&mut s, x as i32, y - 1, x as i32 + m.m(2.0, 1), y + m.m(1.0, 1), if v == 1 { b.reboco[3] } else { b.ouro[1] });
        }
    }
    oval(&mut s, cx, topo as f32, m.f(7.4), m.f(2.6), &c, |_, _| 3);
    oval(&mut s, cx, topo as f32, m.f(5.4), m.f(1.6), &[b.madeira[0]], |_, _| 0);
    let y = base as f32;
    posto(m, s, cx, y, 13.0, vec![pe(m, cx, y, 11.0, 8.0)])
}

pub fn caldeirao(m: &Mao, _: usize) -> Arte {
    let b = m.b;
    let (cx, base) = (m.f(30.0), m.u(58.0));
    let quadros = (0..8).map(|q| {
        let f = q as f32 / 8.0;
        let mut s = m.tela(60.0, 66.0);
        let c = [b.pedra[0], b.pedra[0], b.pedra[1], b.pedra[2]];
        for d in [-1.0f32, 0.0, 1.0] {
            ret(&mut s, (cx + d * m.f(13.0)) as i32 - m.m(2.0, 1), base - m.u(9.0), (cx + d * m.f(13.0)) as i32 + m.m(2.0, 1), base, b.pedra[1]);
        }
        oval(&mut s, cx, base as f32 - m.f(20.0), m.f(21.0), m.f(18.0), &c, |u, w| if u + w * 0.6 < -0.6 { 3 } else if u < 0.1 { 2 } else { 1 });
        let y = base as f32 - m.f(31.0);
        oval(&mut s, cx, y, m.f(20.0), m.f(7.4), &b.pedra, |u, w| if u + w < 0.0 { 3 } else { 1 });
        let g = [b.folha[1], b.folha[2], b.folha[3], b.folha[4]];
        oval(&mut s, cx, y, m.f(17.0), m.f(5.4), &g, |u, w| if w < -0.4 { 0 } else if ((u * 2.0 + w - f).rem_euclid(1.0)) < 0.2 { 2 } else { 1 });
        for i in 0..4 {
            let t = (f + i as f32 * 0.25).fract();
            let (x, yy) = (cx + m.f([-9.0, 5.0, -2.0, 10.0][i]), y - m.f(2.0) - m.f(16.0) * t);
            let r = m.f(3.0 * (1.0 - t * 0.6)).max(0.8);
            if t < 0.85 {
                elipse(&mut s, x, yy, r, r, g[2]);
                s.set((x - r * 0.4) as i32, (yy - r * 0.4) as i32, g[3]);
            }
        }
        m.contorno(&mut s);
        m.com_sombra(&s, cx, base as f32, m.f(22.0), m.f(6.0))
    }).collect();
    Arte::nova(quadros, 110, (cx as i32, base), vec![pe(m, cx, base as f32, 19.0, 14.0)])
}

pub fn trono(m: &Mao, _: usize) -> Arte {
    let mut s = m.tela(72.0, 112.0);
    let b = m.b;
    let c = &b.pedra;
    let (cx, base) = (m.u(36.0), m.u(104.0));
    let ou = [b.madeira[2], b.ouro[0], b.ouro[1], b.ouro[2]];
    // Espaldar alto com ponta, almofada vermelha, braços e degrau.
    poligono(&mut s, &[(m.f(14.0), m.f(24.0)), (m.f(36.0), m.f(6.0)), (m.f(58.0), m.f(24.0)), (m.f(58.0), m.f(92.0)), (m.f(14.0), m.f(92.0))], |x, _| tom(c, if x < cx - m.u(10.0) { 3 } else if x < cx + m.u(12.0) { 3 } else { 2 }));
    poligono(&mut s, &[(m.f(21.0), m.f(30.0)), (m.f(36.0), m.f(18.0)), (m.f(51.0), m.f(30.0)), (m.f(51.0), m.f(66.0)), (m.f(21.0), m.f(66.0))], |x, y| {
        let botao = (x - cx).rem_euclid(m.m(10.0, 5)) < m.m(2.0, 1) && y.rem_euclid(m.m(10.0, 5)) < m.m(2.0, 1);
        if botao { b.ouro[1] } else if x > cx + m.u(9.0) { b.verm[0] } else { b.verm[1] }
    });
    for x in [14.0, 54.0] {
        placa(&mut s, rect(m.u(x) - m.u(3.0), m.u(16.0), m.u(x) + m.u(7.0), m.u(24.0)), &ou, 2);
    }
    elipse(&mut s, m.f(36.0), m.f(10.0), m.f(5.0), m.f(5.0), b.ouro[1]);
    elipse(&mut s, m.f(35.0), m.f(9.0), m.f(2.4), m.f(2.4), b.verm[1]);
    placa(&mut s, rect(m.u(19.0), m.u(64.0), m.u(53.0), m.u(76.0)), &[b.verm[0], b.verm[0], b.verm[1], b.telha[3]], 2);
    placa(&mut s, rect(m.u(17.0), m.u(76.0), m.u(55.0), m.u(94.0)), c, 2);
    for x in [8.0, 53.0] {
        placa(&mut s, rect(m.u(x), m.u(56.0), m.u(x + 11.0), m.u(95.0)), c, 3);
        placa(&mut s, rect(m.u(x) - 1, m.u(53.0), m.u(x + 11.0) + 1, m.u(59.0)), &ou, 2);
    }
    placa(&mut s, rect(m.u(4.0), m.u(94.0), m.u(68.0), base), c, 3);
    posto(m, s, cx as f32, base as f32, 0.0, vec![rect(m.u(4.0), base - m.u(34.0), m.u(68.0), base)])
}
