//! Pincéis dos objetos: tábua, pedra lavrada, telha, pano. As medidas entram na escala do tile 32 e saem em pixels
//! inteiros; o que precisa de 1 px para existir (fresta, contorno, brilho) tem 1 px em qualquer tamanho, então o tile
//! maior ganha detalhe em vez de ganhar pixel ampliado.
use crate::arte::{elipse, tom, zz};
use crate::biomas::Bioma;
use pf_core::{dither::hash, Rect, Sprite, N8};

/// Quem desenha: o bioma (rampas), o lado do tile e a semente do objeto.
pub struct Mao<'a> {
    pub b: &'a Bioma,
    pub t: i32,
    pub sd: u32,
}
impl Mao<'_> {
    /// Medida do tile 32 em pixels deste tile.
    pub fn u(&self, v: f32) -> i32 {
        (v * self.t as f32 / 32.0).round() as i32
    }
    /// O mesmo, sem arredondar.
    pub fn f(&self, v: f32) -> f32 {
        v * self.t as f32 / 32.0
    }
    /// Medida que nunca some: pelo menos `min` pixels.
    pub fn m(&self, v: f32, min: i32) -> i32 {
        self.u(v).max(min)
    }
    /// Tile grande o bastante para detalhe miúdo.
    pub fn fino(&self) -> bool {
        self.t >= 24
    }
    pub fn h(&self, a: i32, b: i32) -> f32 {
        hash(a, b, self.sd)
    }
    pub fn tela(&self, w: f32, h: f32) -> Sprite {
        Sprite::new(self.u(w).max(8) as usize, self.u(h).max(8) as usize)
    }
    /// Contorno de 1 px por fora, no tom mais escuro do material que ele cerca: colorido, nunca preto puro.
    pub fn contorno(&self, s: &mut Sprite) {
        let o = s.clone();
        for y in 0..s.h as i32 {
            for x in 0..s.w as i32 {
                if !o.opaque(x, y) {
                    // Quem está embaixo e à direita manda na cor: a borda escura pertence à forma, não ao fundo.
                    if let Some(v) = [(0, 1), (1, 0), (-1, 0), (0, -1)].iter().map(|&(a, b)| o.get(x + a, y + b)).find(|&v| v != 0) {
                        s.set(x, y, self.b.escuro[v as usize]);
                    }
                }
            }
        }
    }
    /// Sombra de contato: elipse achatada, um pouco para a direita e para baixo (a luz vem do alto à esquerda).
    pub fn com_sombra(&self, obj: &Sprite, cx: f32, cy: f32, rx: f32, ry: f32) -> Sprite {
        let mut s = Sprite::new(obj.w, obj.h);
        elipse(&mut s, cx + rx * 0.10, cy, rx, ry.max(1.4), tom(&self.b.sombra, 0));
        s.blit(obj, 0, 0);
        s
    }
}

/// Tira o pixel sem nenhum vizinho igual: vira a cor que mais aparece em volta.
pub fn limpa(s: &mut Sprite) {
    let o = s.clone();
    for y in 0..s.h as i32 {
        for x in 0..s.w as i32 {
            let v = o.get(x, y);
            if v == 0 {
                continue;
            }
            let viz = N8.map(|(a, b)| o.get(x + a, y + b));
            if viz.contains(&v) {
                continue;
            }
            let conta = |c: u8| viz.iter().filter(|&&k| k == c).count();
            s.set(x, y, viz.iter().copied().filter(|&c| c != 0).max_by_key(|&c| (conta(c), c)).unwrap_or(0));
        }
    }
}

/// Preenche o polígono (centro do pixel dentro) com a cor que `f` decidir; 0 deixa como está.
pub fn poligono(s: &mut Sprite, p: &[(f32, f32)], f: impl Fn(i32, i32) -> u8) {
    let (y0, y1) = p.iter().fold((f32::MAX, f32::MIN), |a, q| (a.0.min(q.1), a.1.max(q.1)));
    for y in y0.floor() as i32..=y1.ceil() as i32 {
        let yc = y as f32 + 0.5;
        let mut xs: Vec<f32> = (0..p.len())
            .filter_map(|i| {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                ((a.1 <= yc) != (b.1 <= yc)).then(|| a.0 + (yc - a.1) / (b.1 - a.1) * (b.0 - a.0))
            })
            .collect();
        xs.sort_by(f32::total_cmp);
        for q in xs.chunks_exact(2) {
            for x in (q[0] - 0.5).ceil() as i32..=(q[1] - 0.5).floor() as i32 {
                let c = f(x, y);
                if c != 0 {
                    s.set(x, y, c);
                }
            }
        }
    }
}

/// Placa com chanfro de 1 px: claro em cima e à esquerda, escuro embaixo e à direita.
pub fn placa(s: &mut Sprite, r: Rect, c: &[u8], k: i32) {
    for y in r.y0..r.y1 {
        for x in r.x0..r.x1 {
            let t = if y == r.y0 || (x == r.x0 && y < r.y1 - 1) { k + 1 } else if y == r.y1 - 1 || x == r.x1 - 1 { k - 1 } else { k };
            s.set(x, y, tom(c, t));
        }
    }
}

pub fn rect(x0: i32, y0: i32, x1: i32, y1: i32) -> Rect {
    Rect { x0, y0, x1, y1 }
}

/// Tábuas lado a lado. `em_pe`: tábuas na vertical. Cada uma tem o seu tom, um fio claro no lado da luz, a fresta
/// escura e poucos veios compridos.
pub fn tabuas(s: &mut Sprite, r: Rect, c: &[u8], larg: i32, em_pe: bool, k: i32, sd: u32) {
    for y in r.y0..r.y1 {
        for x in r.x0..r.x1 {
            let (a, b) = if em_pe { (x - r.x0, y - r.y0) } else { (y - r.y0, x - r.x0) };
            let (i, p) = (a / larg, a % larg);
            let h = hash(i, 5, sd);
            let base = if h < 0.22 { k - 1 } else if h > 0.86 { k + 1 } else { k };
            // Veio: risco de 3 a 7 px, uma vez a cada tanto, sempre no mesmo sentido da tábua.
            let veio = p > 0 && p < larg - 1 && hash(i * 7 + p, (b + (hash(i, p, sd) * 9.0) as i32) / 6, sd ^ 0x3C) < 0.13;
            let t = if p == larg - 1 { k - 2 } else if p == 0 { base + 1 } else if veio { base - 1 } else { base };
            s.set(x, y, tom(c, t));
        }
    }
}

/// Alvenaria de pedras desiguais: fiadas de altura `alt`, larguras sorteadas, uma ou outra pedra mais escura.
pub fn alvenaria(s: &mut Sprite, r: Rect, c: &[u8], alt: i32, k: i32, sd: u32) {
    let mut f = 0;
    let mut y = r.y0;
    while y < r.y1 {
        let y1 = (y + alt).min(r.y1);
        let mut x = r.x0 - (hash(f, 3, sd) * alt as f32) as i32;
        let mut i = 0;
        while x < r.x1 {
            let w = (alt as f32 * (1.15 + hash(i, f, sd) * 1.1)).round() as i32;
            let h = hash(i, f, sd ^ 0x51);
            let base = if h < 0.24 { k - 1 } else if h > 0.84 { k + 1 } else { k };
            for yy in y..y1 {
                for xx in x.max(r.x0)..(x + w).min(r.x1) {
                    let (p, q) = (xx - x, yy - y);
                    let quina = (p == 0 || p == w - 2) && (q == 0 || q == alt - 2);
                    let t = if p == w - 1 || q == alt - 1 { 0 } else if quina && alt > 4 { base - 1 } else if q == 0 || p == 0 { base + 1 } else if p == w - 2 || q == alt - 2 { base - 1 } else { base };
                    s.set(xx, yy, tom(c, t));
                }
            }
            x += w;
            i += 1;
        }
        y += alt;
        f += 1;
    }
}

/// Tom de uma telha no ponto (`a` ao longo da fiada, `b` descendo a água do telhado), em pixels. Fiada com sombra
/// embaixo, juntas desencontradas e algumas telhas de outro tom; nem toda junta aparece, para não virar grade.
pub fn telha(a: i32, b: i32, w: i32, h: i32, k: i32, sd: u32) -> i32 {
    let f = b.div_euclid(h);
    let q = b.rem_euclid(h);
    let des = f.rem_euclid(2) * w / 2 + (hash(f, 1, sd) * 2.0) as i32;
    let (i, p) = ((a + des).div_euclid(w), (a + des).rem_euclid(w));
    let n = hash(i, f, sd);
    let base = if n < 0.12 { k - 1 } else if n > 0.93 { k + 1 } else { k };
    if q == h - 1 {
        k - 2
    } else if p == 0 && (q > 0 || h < 5) {
        if hash(i, f, sd ^ 0x77) < 0.8 { base - 1 } else { base }
    } else if q == h - 2 && h > 4 && (p == 1 || p == w - 1) {
        base - 1
    } else if q == 0 && n > 0.35 {
        base + 1
    } else {
        base
    }
}

/// Cilindro em pé visto de frente: faixas de luz à esquerda do centro, sombra à direita. `f` ajusta o tom por ponto.
pub fn cilindro(s: &mut Sprite, cx: f32, y0: i32, y1: i32, r: impl Fn(i32) -> f32, c: &[u8], k: i32, f: impl Fn(i32, i32, f32) -> i32) {
    for y in y0..y1 {
        let raio = r(y);
        for x in (cx - raio).floor() as i32..=(cx + raio).ceil() as i32 {
            let v = (x as f32 + 0.5 - cx) / raio;
            if v.abs() > 1.0 {
                continue;
            }
            let t = if v < -0.72 { k } else if v < -0.28 { k + 1 } else if v < 0.28 { k } else if v < 0.70 { k - 1 } else { k - 2 };
            s.set(x, y, tom(c, t + f(x, y, v)));
        }
    }
}

/// Elipse em tons: `f` recebe a posição relativa (-1..1) e devolve o tom.
pub fn oval(s: &mut Sprite, cx: f32, cy: f32, rx: f32, ry: f32, c: &[u8], f: impl Fn(f32, f32) -> i32) {
    for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
        for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
            let (u, v) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
            if u * u + v * v <= 1.0 {
                s.set(x, y, tom(c, f(u, v)));
            }
        }
    }
}

/// Neve (ou musgo) assentada: cobre com `c` os primeiros pixels de cada coluna que olham para cima.
pub fn assenta(s: &mut Sprite, c: &[u8], alt: f32, chance: f32, sd: u32) {
    let o = s.clone();
    for x in 0..s.w as i32 {
        let cobre = hash(x / 5, 9, sd) < chance;
        for y in 0..s.h as i32 {
            if o.opaque(x, y) && !o.opaque(x, y - 1) && cobre {
                let n = (alt * (0.7 + 0.5 * zz(x as f32 / 3.0, sd))).round().max(1.0) as i32;
                for k in 0..n {
                    if o.opaque(x, y + k) {
                        s.set(x, y + k, tom(c, if k == n - 1 { 2 } else { 4 }));
                    }
                }
                break;
            }
        }
    }
}
