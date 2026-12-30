//! Peças que se encaixam na vizinha: cerca, portão e corrimão de ponte. Cada uma cobre um tile em volta da letra.
use super::pincel::*;
use super::Arte;
use crate::arte::*;
use pf_core::{dither::hash, Sprite};

/// Lados ligados de uma peça de cerca: 1=norte, 2=leste, 4=sul, 8=oeste.
pub fn nome_cerca(lados: u8) -> String {
    let l: String = "nlso".chars().enumerate().filter(|(i, _)| lados >> i & 1 == 1).map(|(_, c)| c).collect();
    format!("cerca_{}", if l.is_empty() { "poste" } else { &l })
}

pub fn cerca(m: &Mao, lados: u8) -> Arte {
    let ferro = m.b.nome == "cemiterio";
    let t = m.t;
    // Tela de 3 tiles: a peça do meio, com folga para a ripa que sobe até a vizinha do norte.
    let mut s = Sprite::new(t as usize * 2, t as usize * 3);
    let (cx, base) = (t, t * 2 + m.u(3.0));
    let c = if ferro { &m.b.pedra } else { &m.b.madeira };
    let (alto, h1, h2, e) = (m.u(31.0), m.u(24.0), m.u(12.0), m.m(5.0, 2));
    // O lado sul não aparece: é a peça de baixo que sobe até esta.
    let (n, l, o) = (lados & 1 > 0, lados & 2 > 0, lados & 8 > 0);
    if n {
        // Ripas vistas de topo: uma faixa que sobe até o poste de trás.
        let q = m.m(2.0, 1);
        for y in base - t - h1..base - h2 / 2 {
            for x in -q..q {
                let k = if x == -q { 4 } else if x == q - 1 { 1 } else { 3 };
                let emenda = !ferro && hash(y / m.m(8.0, 4), x, m.sd) < 0.12;
                s.set(cx + x, y, tom(c, if ferro { k - 1 } else { k - emenda as i32 }));
            }
        }
    }
    for (tem, x0, x1) in [(o, cx - t / 2, cx), (l, cx, cx + t / 2)] {
        if !tem {
            continue;
        }
        if ferro {
            for y in [h1, h2 / 2] {
                ret(&mut s, x0, base - y, x1, base - y + m.m(3.0, 1), c[1]);
                ret(&mut s, x0, base - y, x1, base - y + 1, c[3]);
            }
            let p = t / 4;
            for i in 0..2 {
                let x = x0 + i * p + p / 2;
                for y in base - alto + m.u(2.0)..base - m.u(2.0) {
                    ret(&mut s, x, y, x + m.m(2.0, 1), y + 1, c[1]);
                    s.set(x, y, c[2]);
                }
                for j in 0..m.m(4.0, 2) {
                    let q = (m.m(4.0, 2) - j) / 2;
                    ret(&mut s, x - q + (m.fino() as i32), base - alto + m.u(2.0) - j, x + q + 1, base - alto + m.u(2.0) - j + 1, c[3]);
                }
            }
        } else {
            for (y, k) in [(h1, 3), (h2, 3)] {
                for x in x0..x1 {
                    for q in 0..e {
                        let v = hash(x / m.m(8.0, 4), q + y, m.sd);
                        let z = if q == 0 { 4 } else if q == e - 1 { 1 } else if v < 0.2 { 2 } else { k };
                        s.set(x, base - y + q, tom(c, z));
                    }
                }
            }
        }
    }
    // Poste por cima de tudo.
    let q = m.m(if ferro { 2.6 } else { 3.4 }, 1);
    for y in base - alto..base {
        for x in -q..q {
            let v = hash(x, y / m.m(6.0, 3), m.sd ^ 9);
            let k = if x == -q { 4 } else if x < 0 { 3 } else if x == q - 1 { 1 } else { 2 };
            s.set(cx + x, y, tom(c, if y == base - alto { 4 } else if v < 0.14 && !ferro { k - 1 } else { k }));
        }
    }
    if ferro {
        elipse(&mut s, cx as f32, (base - alto) as f32 - m.f(2.0), m.f(3.6).max(1.6), m.f(3.6).max(1.6), c[3]);
        s.set(cx - 1, base - alto - m.u(3.0), c[4]);
    } else if m.b.neve() {
        ret(&mut s, cx - q, base - alto - 1, cx + q, base - alto + m.m(2.0, 1), m.b.grama[4]);
    }
    m.contorno(&mut s);
    // Ponta que encosta na vizinha não leva contorno: a ripa continua na peça seguinte.
    for y in 0..s.h as i32 {
        s.set(cx - t / 2 - 1, y, 0);
        s.set(cx + t / 2, y, 0);
    }
    let s = m.com_sombra(&s, cx as f32, base as f32, m.f(6.0), m.f(2.0));
    // Sólido: o miolo do poste e as metades que ligam às vizinhas. Fino, para o personagem encostar.
    let g = m.m(4.0, 2);
    let mut b = vec![rect(if o { cx - t / 2 } else { cx - g }, base - m.u(6.0), if l { cx + t / 2 } else { cx + g }, base)];
    if n {
        b.push(rect(cx - g, base - t, cx + g, base - m.u(6.0)));
    }
    Arte::nova(vec![s], 0, (cx, base - m.u(3.0)), b)
}

/// Portão aberto: dois mourões e a folha encostada. `v`: 0 = dois tiles de vão, 1 = um tile.
pub fn portao(m: &Mao, v: usize) -> Arte {
    let ferro = m.b.nome == "cemiterio";
    let c = if ferro { &m.b.pedra } else { &m.b.madeira };
    let t = m.t;
    let meia = if v == 0 { t } else { t / 2 };
    let (w, h) = (meia * 2 + m.u(20.0), m.u(74.0));
    let mut s = Sprite::new(w as usize, h as usize);
    let (cx, base) = (w / 2, m.u(66.0));
    let alto = m.u(44.0);
    for d in [-1, 1] {
        let x = cx + d * meia;
        // Folha aberta para dentro: vista de lado, estreita, em três ripas.
        let lf = m.u(if v == 0 { 13.0 } else { 9.0 });
        for i in 0..lf {
            let sobe = i * m.u(9.0) / lf.max(1);
            for (y, e) in [(m.u(30.0), m.m(4.0, 2)), (m.u(20.0), m.m(4.0, 2)), (m.u(10.0), m.m(4.0, 2))] {
                for q in 0..e {
                    s.set(x - d * i, base - y - sobe + q, tom(c, if q == 0 { 4 } else if q == e - 1 { 1 } else { 3 }));
                }
            }
            if i == lf - 1 || i == lf - 2 {
                ret(&mut s, x - d * i, base - m.u(33.0) - sobe, x - d * i + 1, base - m.u(6.0) - sobe, c[2]);
            }
        }
        let q = m.m(4.0, 2);
        for y in base - alto..base {
            for k in -q..q {
                s.set(x + k, y, tom(c, if k == -q { 4 } else if k < 0 { 3 } else if k == q - 1 { 1 } else { 2 }));
            }
        }
        placa(&mut s, rect(x - q - m.m(1.0, 1), base - alto - m.m(3.0, 1), x + q + m.m(1.0, 1), base - alto + m.m(1.0, 1)), c, 3);
        if m.b.neve() {
            ret(&mut s, x - q, base - alto - m.m(5.0, 2), x + q, base - alto - m.m(3.0, 1) + 1, m.b.grama[4]);
        }
    }
    m.contorno(&mut s);
    let g = m.m(4.0, 2);
    let y = base - m.u(3.0);
    let b = [-1, 1].iter().map(|d| rect(cx + d * meia - g, base - m.u(6.0), cx + d * meia + g, base)).collect();
    Arte::nova(vec![s], 0, (cx, y), b)
}

/// Corrimão da ponte. `v`: 0 = deitado (ponte leste-oeste), 1 = em pé (norte-sul), 2 e 3 = pontas oeste e leste do
/// deitado, 4 = ponta norte do em pé.
pub fn corrimao(m: &Mao, v: usize) -> Arte {
    let c = &m.b.madeira;
    // Metades com ripa: a ponta acaba no mourão.
    let (esq, dir) = (v != 2, v != 3);
    let deitado = matches!(v, 0 | 2 | 3);
    let t = m.t;
    let mut s = Sprite::new(t as usize + 8, t as usize * 3);
    let (cx, base) = (t / 2 + 4, t * 2);
    let (alto, e, q) = (m.u(27.0), m.m(5.0, 2), m.m(3.4, 1));
    let poste = |s: &mut Sprite, x: i32, b: i32| {
        for y in b - alto - m.u(3.0)..b {
            for k in -q..q {
                s.set(x + k, y, tom(c, if y == b - alto - m.u(3.0) { 4 } else if k == -q { 4 } else if k < 0 { 3 } else if k == q - 1 { 1 } else { 2 }));
            }
        }
    };
    if deitado {
        for (y, k) in [(alto, 3), (m.u(13.0), 2)] {
            for x in if esq { cx - t / 2 } else { cx }..if dir { cx + t / 2 } else { cx } {
                for j in 0..e {
                    let h = hash(x / m.m(9.0, 5), j + y, m.sd);
                    s.set(x, base - y + j, tom(c, if j == 0 { 4 } else if j == e - 1 { 1 } else if h < 0.2 { k - 1 } else { k }));
                }
            }
        }
        poste(&mut s, cx, base);
    } else {
        // Visto de topo: a faixa da ripa de cima e, atrás dela, a sombra da de baixo.
        for y in if v == 1 { base - alto - t } else { base - alto }..base - alto + e {
            for x in -q..q {
                s.set(cx + x, y, tom(c, if x == -q { 4 } else if x == q - 1 { 1 } else { 3 }));
            }
        }
        poste(&mut s, cx, base);
    }
    m.contorno(&mut s);
    // As pontas abertas não levam contorno: a peça seguinte continua dali.
    if deitado {
        for y in 0..s.h as i32 {
            s.set(cx - t / 2 - 1, y, 0);
            s.set(cx + t / 2, y, 0);
        }
    } else if v == 1 {
        for x in 0..s.w as i32 {
            s.set(x, base - alto - t - 1, 0);
        }
    }
    let g = m.m(2.0, 1);
    let b = match v {
        0 | 2 | 3 => rect(if esq { cx - t / 2 } else { cx - g }, base - m.m(4.0, 2), if dir { cx + t / 2 } else { cx + g }, base),
        1 => rect(cx - g, base - t, cx + g, base),
        _ => rect(cx - g, base - m.m(4.0, 2), cx + g, base),
    };
    Arte::nova(vec![s], 0, (cx, base), vec![b])
}
