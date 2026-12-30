//! A hora do mapa: um banho de cor sobre tudo e, onde há fogo, vela ou vidro aceso, luz em degraus somada por cima.
//! É a conta que os motores fazem (cor × ambiente + cor × luz), então a cena exportada repete o desenho com os nós dela.
//! Os tiles e os objetos saem com a cor do dia: o mesmo conjunto serve ao mapa de dia e de noite.
use crate::conferir::familia;
use crate::cores::{rgb, Hora};
use crate::montar::Mapa;
use pf_core::{Palette, Ramp, Res, Rgb, Sprite};
use std::f32::consts::TAU;

/// Alcance de quem está aceso, em pixels do mapa: a elipse do chão visto de cima.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Luz {
    pub x: i32,
    pub y: i32,
    pub rx: i32,
    pub ry: i32,
}

/// Até onde vai cada degrau, de fora para dentro, em fração do raio.
pub const RAIOS: [f32; 3] = [1.0, 0.76, 0.48];

pub struct Clima {
    pub hora: Hora,
    /// Cor que multiplica o mapa inteiro.
    pub ambiente: Rgb,
    /// Cor da luz e quanto dela chega em cada degrau de `RAIOS`. Tudo zero: ninguém acende.
    pub luz: Rgb,
    pub degraus: [f32; 3],
    pub luzes: Vec<Luz>,
    /// Paleta do mapa desenhado: as cores no banho e em cada degrau de luz, em blocos iguais.
    pub pal: Palette,
    n: u8,
}

/// Hora de um mapa. `None` = dia, sem banho nenhum.
pub fn hora(s: &str) -> Res<Option<Hora>> {
    Ok(if s.is_empty() { None } else { Some(Hora::ler(s)?).filter(|h| *h != Hora::Dia) })
}

/// Cor de `c` sob o ambiente e `k` partes de luz.
fn sob(c: Rgb, ambiente: Rgb, luz: Rgb, k: f32) -> Rgb {
    [0, 1, 2].map(|i| (c[i] as f32 * (ambiente[i] as f32 + luz[i] as f32 * k) / 255.0).round().min(255.0) as u8)
}

impl Clima {
    pub(crate) fn novo(hora: Hora, m: &Mapa) -> Clima {
        let mas = m.receita.masmorra;
        let (ambiente, luz, degraus) = match hora {
            // Debaixo da terra não há lua: escuro violeta, quase sem cor.
            Hora::Noite if mas => ("4b4870", "ffb057", [0.20, 0.50, 0.95]),
            Hora::Noite => ("5a6eba", "ffa748", [0.18, 0.44, 0.88]),
            Hora::Entardecer => ("ffcba6", "ffa748", [0.06, 0.14, 0.26]),
            Hora::Amanhecer => ("f2d2dc", "ffa748", [0.0; 3]),
            Hora::Dia => ("ffffff", "ffa748", [0.0; 3]),
        };
        let (ambiente, luz) = (rgb(ambiente), rgb(luz));
        let de = &m.tileset.palette;
        let n = de.len() as u8;
        let mut pal = Palette { colors: vec![de.colors[0]], ramps: vec![] };
        // Quatro blocos de até 63 cores: cabem no índice de um byte (`montar` só faz paletas de 60).
        let blocos = if degraus[0] > 0.0 { vec![0.0, degraus[0], degraus[1], degraus[2]] } else { vec![0.0] };
        for (b, k) in blocos.iter().enumerate() {
            pal.colors.extend(de.colors[1..].iter().map(|c| sob(*c, ambiente, luz, *k)));
            let fim = ["", "_luz_1", "_luz_2", "_luz_3"][b];
            pal.ramps.extend(de.ramps.iter().map(|r| Ramp { trama: r.trama, name: format!("{}{fim}", r.name), idx: r.idx.iter().map(|&i| if i == 0 { 0 } else { i + n * b as u8 }).collect() }));
        }
        let luzes = if degraus[0] > 0.0 { acesas(m) } else { vec![] };
        Clima { hora, ambiente, luz, degraus, luzes, pal, n }
    }

    /// Cor que `c` tem num ponto do mapa, com o fogo parado em `luzes`: é a de quem está ali.
    pub fn em(&self, c: Rgb, x: i32, y: i32) -> Rgb {
        let d = self.luzes.iter().map(|l| degrau(x - l.x, y - l.y, l.rx as f32, l.ry as f32)).max().unwrap_or(0);
        sob(c, self.ambiente, self.luz, if d == 0 { 0.0 } else { self.degraus[d as usize - 1] })
    }

    /// Acende o mapa desenhado. `t` é a volta do laço (0..1): a chama respira, e em 0 o alcance é o de `luzes`.
    pub(crate) fn banhar(&self, s: &mut Sprite, t: f32) {
        let (w, h) = (s.w as i32, s.h as i32);
        let mut nivel = vec![0u8; s.px.len()];
        for (i, l) in self.luzes.iter().enumerate() {
            let k = 1.0 + 0.035 * (TAU * (t + i as f32 * 0.37)).sin() - 0.035 * (TAU * i as f32 * 0.37).sin();
            let (rx, ry) = (l.rx as f32 * k, l.ry as f32 * k);
            for y in (l.y - l.ry * 11 / 10).max(0)..(l.y + l.ry * 11 / 10 + 1).min(h) {
                for x in (l.x - l.rx * 11 / 10).max(0)..(l.x + l.rx * 11 / 10 + 1).min(w) {
                    let d = degrau(x - l.x, y - l.y, rx, ry);
                    let v = &mut nivel[(y * w + x) as usize];
                    *v = d.max(*v);
                }
            }
        }
        for (p, d) in s.px.iter_mut().zip(nivel).filter(|(p, d)| *d > 0 && **p > 0) {
            *p += self.n * d;
        }
    }
}

/// Degrau da luz num ponto, contado do centro dela: 0 fora, 1 na beira, até 3 no miolo.
pub fn degrau(dx: i32, dy: i32, rx: f32, ry: f32) -> u8 {
    let (u, v) = ((dx as f32 + 0.5) / rx, (dy as f32 + 0.5) / ry);
    let d = u * u + v * v;
    RAIOS.iter().filter(|r| d <= *r * *r).count() as u8
}

/// Quem está aceso no mapa.
fn acesas(m: &Mapa) -> Vec<Luz> {
    let t = m.tileset.tile as f32;
    let luz = |x: f32, y: f32, rx: f32, ry: f32| Luz { x: x.round() as i32, y: y.round() as i32, rx: (rx * t).round() as i32, ry: (ry * t).round() as i32 };
    let mut v = vec![];
    for o in &m.objetos {
        let a = &m.artes[o.arte];
        let (x, y) = (o.pe.0 as f32, o.pe.1 as f32);
        match familia(&a.nome) {
            "fogueira" => v.push(luz(x, y - 0.45 * t, 4.0, 3.1)),
            // O vidro lá em cima e o que ele deita no chão.
            "lampiao" => {
                v.extend(vidros(m, o.arte).iter().map(|b| luz((m.canto(o).0 + b.0) as f32, (m.canto(o).1 + b.1) as f32, 1.4, 1.4)));
                v.push(luz(x, y - 0.1 * t, 3.0, 2.1));
            }
            "tocha" => v.push(luz(x, y - (a.pivo.1 as f32) * 0.62, 3.1, 3.0)),
            "velas" => v.push(luz(x, y - 0.3 * t, 1.7, 1.3)),
            "altar" => v.push(luz(x, y - 0.8 * t, 2.4, 1.9)),
            "casa" | "cabana" | "loja" => v.extend(vidros(m, o.arte).iter().map(|b| luz((m.canto(o).0 + b.0) as f32, (m.canto(o).1 + b.1) as f32 + 0.25 * t, 1.5, 1.4))),
            _ => {}
        }
    }
    v
}

/// Centro de cada vidro aceso de um objeto: mancha de amarelo cheia, do tamanho de uma janela ou de uma lanterna.
/// Telhado de palha é maior; ferragem e flor são menores.
fn vidros(m: &Mapa, arte: usize) -> Vec<(i32, i32)> {
    let s = &m.artes[arte].quadros[0];
    let Some(ouro) = m.tileset.palette.ramp("ouro") else { return vec![] };
    let t = m.tileset.tile as i32;
    let aceso = |x: i32, y: i32| x >= 0 && y >= 0 && x < s.w as i32 && y < s.h as i32 && ouro.idx[1..].contains(&s.get(x, y));
    // O caixilho corta o vidro: vale pular uns pixels.
    let salto = (t / 12).max(1);
    let mut visto = vec![false; s.px.len()];
    let mut v = vec![];
    for i in 0..s.px.len() as i32 {
        let p = (i % s.w as i32, i / s.w as i32);
        if visto[i as usize] || !aceso(p.0, p.1) {
            continue;
        }
        visto[i as usize] = true;
        let mut pilha = vec![p];
        let (mut n, mut c) = (0, (p.0, p.1, p.0, p.1));
        while let Some((x, y)) = pilha.pop() {
            n += 1;
            c = (c.0.min(x), c.1.min(y), c.2.max(x), c.3.max(y));
            for b in y - salto..=y + salto {
                for a in x - salto..=x + salto {
                    if aceso(a, b) && !std::mem::replace(&mut visto[(b * s.w as i32 + a) as usize], true) {
                        pilha.push((a, b));
                    }
                }
            }
        }
        let (w, h) = (c.2 - c.0 + 1, c.3 - c.1 + 1);
        if w * 4 >= t && h * 4 >= t && w * 2 <= t * 3 && h * 2 <= t * 3 && n * 10 >= w * h * 6 {
            v.push(((c.0 + c.2) / 2, (c.1 + c.3) / 2));
        }
    }
    v
}
