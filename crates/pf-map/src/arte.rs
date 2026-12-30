//! Primitivas de desenho: carimbos de folha, cachos, pedras, troncos. Textura vem de
//! marcas de 2 a 5 px carimbadas em grade; ruído só decide forma grande.
use pf_core::{dither::hash, Sprite};
use std::f32::consts::TAU;

/// Onde as primitivas desenham.
pub trait Papel {
    fn set(&mut self, x: i32, y: i32, v: u8);
}
impl Papel for Sprite {
    fn set(&mut self, x: i32, y: i32, v: u8) {
        Sprite::set(self, x, y, v);
    }
}

/// Camada que dá a volta: o que sai por um lado entra pelo outro, e repetida lado a lado não mostra emenda.
#[derive(Clone)]
pub struct Faixa(Sprite);
impl Faixa {
    pub fn nova(w: usize, h: usize) -> Faixa {
        Faixa(Sprite::new(w, h))
    }
    pub fn get(&self, x: i32, y: i32) -> u8 {
        self.0.get(x.rem_euclid(self.0.w as i32), y)
    }
    pub fn set(&mut self, x: i32, y: i32, v: u8) {
        let w = self.0.w as i32;
        self.0.set(x.rem_euclid(w), y, v);
    }
    pub fn opaque(&self, x: i32, y: i32) -> bool {
        self.get(x, y) != 0
    }
    /// Anda com o desenho inteiro para o lado.
    pub fn rola(&mut self, dx: i32) {
        let w = self.0.w;
        let d = dx.rem_euclid(w as i32) as usize;
        self.0.px.chunks_mut(w).for_each(|l| l.rotate_right(d));
    }
    /// Ganha linhas vazias embaixo até `h`.
    pub fn cresce(&mut self, h: usize) {
        self.0.h = h;
        self.0.px.resize(self.0.w * h, 0);
    }
    pub fn tira(self) -> Sprite {
        self.0
    }
}
impl std::ops::Deref for Faixa {
    type Target = Sprite;
    fn deref(&self) -> &Sprite {
        &self.0
    }
}
impl Papel for Faixa {
    fn set(&mut self, x: i32, y: i32, v: u8) {
        Faixa::set(self, x, y, v);
    }
}

/// Sorteio determinístico em sequência.
pub struct Rng {
    seed: u32,
    n: i32,
}
impl Rng {
    pub fn novo(seed: u32) -> Self {
        Rng { seed, n: 0 }
    }
    pub fn f(&mut self) -> f32 {
        self.n += 1;
        hash(self.n, 977, self.seed)
    }
    pub fn r(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn i(&mut self, n: usize) -> usize {
        ((self.f() * n as f32) as usize).min(n.saturating_sub(1))
    }
}

/// Ruído anguloso (-1..1): valores sorteados ligados por retas, para quinas e facetas.
pub fn zz(t: f32, seed: u32) -> f32 {
    let i = t.floor();
    let f = t - i;
    (hash(i as i32, 31, seed) * (1.0 - f) + hash(i as i32 + 1, 31, seed) * f) * 2.0 - 1.0
}

/// O mesmo ruído numa faixa de largura `w` que dá a volta; `cel` = distância entre os valores sorteados.
pub fn zz_volta(x: f32, cel: f32, w: usize, seed: u32) -> f32 {
    let n = (w as f32 / cel).round().max(1.0);
    let t = x * n / w as f32;
    let (i, f) = (t.floor(), t - t.floor());
    let v = |i: f32| hash((i as i32).rem_euclid(n as i32), 31, seed);
    (v(i) * (1.0 - f) + v(i + 1.0) * f) * 2.0 - 1.0
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Tom seguro: prende o índice ao tamanho da rampa.
#[inline]
pub fn tom(c: &[u8], i: i32) -> u8 {
    c[i.clamp(0, c.len() as i32 - 1) as usize]
}

/// Carimbos de folha/flor 4×3 (bits por linha).
const TUFOS: [[u8; 3]; 8] = [
    [0b0100, 0b1110, 0b0110],
    [0b0110, 0b1110, 0b0100],
    [0b1100, 0b1110, 0b0011],
    [0b0101, 0b1111, 0b0110],
    [0b0110, 0b1111, 0b1010],
    [0b0010, 0b0110, 0b1100],
    [0b1000, 0b1110, 0b0110],
    [0b1010, 0b0111, 0b0100],
];

pub fn tufo<T: Papel>(s: &mut T, x: f32, y: f32, k: usize, c: u8) {
    let (x, y) = (x.round() as i32 - 1, y.round() as i32 - 1);
    for (j, l) in TUFOS[k % 8].iter().enumerate() {
        for i in 0..4 {
            if l >> (3 - i) & 1 == 1 {
                s.set(x + i, y + j as i32, c);
            }
        }
    }
}

/// Cacho alongado de flores (cerejeira): massa escura embaixo à direita, cor no corpo,
/// tufos claros no alto à esquerda. `c`: preto, anil, vinho, cor, claro, brilho.
pub struct Cacho {
    pub x: f32,
    pub y: f32,
    pub comp: f32,
    pub esp: f32,
    pub ang: f32,
}
pub fn cacho<T: Papel>(s: &mut T, seed: u32, b: &Cacho, c: &[u8]) {
    let mut g = Rng::novo(seed);
    let (sa, ca) = b.ang.sin_cos();
    let at = |t: f32, v: f32| (b.x + t * b.comp * 0.5 * ca - v * sa, b.y + t * b.comp * 0.5 * sa + v * ca);
    let fas = (seed % 97) as f32;
    let e = |t: f32| b.esp * (1.0 - t * t).max(0.0).sqrt() * (0.82 + 0.28 * (t * 6.0 + fas).sin());
    // Percorre o cacho em grade com jitter: cobre por igual, sem buraco nem nuvem de ruído.
    let passe = |s: &mut T, g: &mut Rng, t0: f32, t1: f32, v0: f32, v1: f32, passo: f32, chance: f32, off: (f32, f32), cor: u8| {
        let nt = ((t1 - t0) * b.comp * 0.5 / passo).ceil().max(1.0) as i32;
        for i in 0..=nt {
            let t = lerp(t0, t1, i as f32 / nt as f32);
            let ex = e(t);
            let nv = ((v1 - v0) * ex / passo).ceil().max(1.0) as i32;
            for j in 0..=nv {
                if g.f() > chance {
                    continue;
                }
                let v = lerp(v0, v1, j as f32 / nv as f32) * ex;
                let (px, py) = at(t, v);
                let k = g.i(8);
                tufo(s, px + off.0 + g.r(-0.9, 0.9), py + off.1 + g.r(-0.9, 0.9), k, cor);
            }
        }
    };
    let o = (b.esp * 0.55, b.esp * 0.85);
    passe(s, &mut g, -0.85, 1.05, -0.5, 1.2, 2.2, 0.95, o, tom(c, 0));
    passe(s, &mut g, 0.1, 1.1, 0.3, 1.2, 3.0, 0.42, (o.0 + 1.0, o.1 + 0.5), tom(c, 1));
    passe(s, &mut g, -0.9, 0.8, 0.1, 0.7, 2.6, 0.55, (0.5, 0.8), tom(c, 2));
    passe(s, &mut g, -1.0, 0.82, -1.0, 0.12, 2.0, 0.90, (0.0, 0.0), tom(c, 3));
    passe(s, &mut g, -1.0, 0.7, -1.15, -0.2, 2.9, 0.62, (-0.6, -0.6), tom(c, 4));
    for _ in 0..(b.comp * b.esp * 0.05) as i32 {
        let t = g.r(-0.95, 0.6);
        let (px, py) = at(t, g.r(-1.1, -0.45) * e(t));
        let (px, py) = (px as i32, py as i32);
        s.set(px, py, tom(c, 5));
        if g.f() < 0.5 {
            s.set(px + 1, py, tom(c, 5));
        }
    }
}

/// Bolha de folhagem com volume: escuro embaixo à direita, luz no alto à esquerda.
/// `c`: do escuro ao claro, 5 tons.
pub fn bolha<T: Papel>(s: &mut T, seed: u32, x: f32, y: f32, rx: f32, ry: f32, c: &[u8]) {
    let mut g = Rng::novo(seed);
    // (deslocamento da luz, raio relativo, tom, chance)
    let passes = [(0.10, 1.05, 0, 1.0), (0.0, 0.95, 1, 0.95), (-0.12, 0.80, 2, 0.95), (-0.28, 0.58, 3, 0.80), (-0.46, 0.34, 4, 0.55)];
    for (d, k, t, ch) in passes {
        let (cx, cy) = (x + d * rx, y + d * ry * 1.2);
        let (ax, ay) = ((rx * k).max(0.6), (ry * k).max(0.6));
        let (nx, ny) = ((ax * 2.0 / 2.2).ceil() as i32, (ay * 2.0 / 2.0).ceil() as i32);
        for j in 0..=ny {
            for i in 0..=nx {
                let (u, v) = (i as f32 / nx.max(1) as f32 * 2.0 - 1.0, j as f32 / ny.max(1) as f32 * 2.0 - 1.0);
                if u * u + v * v > 1.0 || g.f() > ch {
                    continue;
                }
                let kk = g.i(8);
                tufo(s, cx + u * (ax - 1.0).max(0.0) + g.r(-0.6, 0.6), cy + v * (ay - 1.0).max(0.0) + g.r(-0.6, 0.6), kk, tom(c, t));
            }
        }
    }
}

/// Moita: várias bolhas empilhadas de trás (alto) para a frente (baixo).
pub fn moita<T: Papel>(s: &mut T, seed: u32, cx: f32, base: f32, rx: f32, ry: f32, r: f32, c: &[u8]) {
    let mut g = Rng::novo(seed);
    let nj = (ry / (r * 0.8)).ceil().max(1.0) as i32;
    for j in 0..nj {
        let v = 1.0 - (j as f32 + 0.5) / nj as f32; // 1 = topo
        let lx = rx * (1.0 - v * v).max(0.05).sqrt();
        let ni = (lx * 2.0 / (r * 1.35)).ceil().max(1.0) as i32;
        for i in 0..ni {
            let u = if ni == 1 { 0.0 } else { i as f32 / (ni - 1) as f32 * 2.0 - 1.0 };
            let rr = r * g.r(0.8, 1.15);
            let sd = g.i(1 << 20) as u32 ^ seed;
            bolha(s, sd, cx + u * (lx - r * 0.6).max(0.0) + g.r(-1.2, 1.2), base - r * 0.7 - v * (ry - r) + g.r(-1.0, 1.0), rr, rr * 0.85, c);
        }
    }
}

/// Pedra com planos: topo claro, face esquerda clara, face direita escura, fendas.
pub fn pedra<T: Papel>(s: &mut T, seed: u32, cx: f32, cy: f32, rx: f32, ry: f32, c: &[u8]) {
    let mut g = Rng::novo(seed);
    const N: usize = 9;
    let rr: Vec<f32> = (0..N).map(|_| g.r(0.82, 1.06)).collect();
    let quina = g.r(-0.05, 0.35);
    let topo = g.r(-0.62, -0.38);
    let fenda = (g.r(-0.55, 0.1), g.r(-0.3, 0.2), g.r(0.4, 0.9));
    let bw = 1.15 / rx.min(ry);
    for y in (cy - ry - 1.0) as i32..=(cy + ry + 1.0) as i32 {
        for x in (cx - rx - 1.0) as i32..=(cx + rx + 1.0) as i32 {
            let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
            let d = (dx.abs().powf(2.5) + dy.abs().powf(2.5)).powf(0.4);
            let a = (dy.atan2(dx) / TAU + 0.5) * N as f32;
            let i = a as usize % N;
            let r = lerp(rr[i], rr[(i + 1) % N], a.fract());
            if d > r {
                continue;
            }
            let q = quina + zz(y as f32 / 4.0, seed) * 0.14;
            let tp = topo + zz(x as f32 / 4.0, seed ^ 5) * 0.12 + dx * 0.18;
            let mut t = if dy < tp && dx < q + 0.3 {
                4
            } else if dx < q - 0.26 {
                3
            } else if dx < q {
                2
            } else {
                1
            };
            if dy > 0.42 && t > 1 {
                t -= 1;
            }
            // Riscos verticais curtos: veios da rocha.
            let faixa = (y as f32 + hash(x, 7, seed) * 5.0) as i32 / 5;
            let hr = hash(x, faixa, seed ^ 77);
            if t == 3 && hr < 0.15 {
                t = 2;
            } else if t == 1 && hr < 0.13 {
                t = 2;
            } else if t == 1 && dx > q + 0.4 && hr > 0.6 {
                t = 0;
            }
            if (dx - fenda.0 - zz(y as f32 / 3.0, seed ^ 9) * 0.1).abs() < 0.55 / rx && dy > fenda.1 && dy < fenda.2 {
                t = 0;
            }
            if d > r - bw && (dx > 0.15 || dy > 0.35) {
                t = 0;
            }
            s.set(x, y, tom(c, t));
        }
    }
}

/// Ponto de tronco: x, y, raio.
pub type No = (f32, f32, f32);

/// Tronco ou galho por segmentos, com luz à esquerda/alto e nós de casca.
pub fn tronco<T: Papel>(s: &mut T, seed: u32, nos: &[No], c: &[u8]) {
    let mut acum = 0.0;
    for w in nos.windows(2) {
        let ((x0, y0, r0), (x1, y1, r1)) = (w[0], w[1]);
        let (dx, dy) = (x1 - x0, y1 - y0);
        let l = (dx * dx + dy * dy).sqrt().max(0.01);
        // Normal que aponta para a luz (alto-esquerda).
        let (mut nx, mut ny) = (-dy / l, dx / l);
        if nx * -0.8 + ny * -0.6 < 0.0 {
            nx = -nx;
            ny = -ny;
        }
        let m = r0.max(r1) + 1.0;
        for y in (y0.min(y1) - m) as i32..=(y0.max(y1) + m) as i32 {
            for x in (x0.min(x1) - m) as i32..=(x0.max(x1) + m) as i32 {
                let (px, py) = (x as f32 + 0.5 - x0, y as f32 + 0.5 - y0);
                let t = ((px * dx + py * dy) / (l * l)).clamp(0.0, 1.0);
                let r = lerp(r0, r1, t) + zz((acum + t * l) / 4.0, seed) * 0.5;
                let (qx, qy) = (px - t * dx, py - t * dy);
                let d = (qx * qx + qy * qy).sqrt();
                if d > r.max(0.55) {
                    continue;
                }
                let v = (qx * nx + qy * ny) / r.max(0.8); // 1 = lado da luz
                let mut k = if v > 0.4 { 3 } else if v > -0.1 { 2 } else if v > -0.55 { 1 } else { 0 };
                // Casca: marcas compridas no sentido do tronco.
                let along = ((acum + t * l) / 3.5 + v * 1.5) as i32;
                let h = hash(along, (v * r * 0.9 + 40.0) as i32, seed);
                if r > 2.0 && h < 0.24 {
                    k -= 1;
                } else if r > 2.0 && h > 0.9 {
                    k += 1;
                }
                s.set(x, y, tom(c, k));
            }
        }
        acum += l;
    }
}

/// Elipse cheia.
pub fn elipse<T: Papel>(s: &mut T, cx: f32, cy: f32, rx: f32, ry: f32, c: u8) {
    for y in (cy - ry) as i32 - 1..=(cy + ry) as i32 + 1 {
        for x in (cx - rx) as i32 - 1..=(cx + rx) as i32 + 1 {
            if ((x as f32 + 0.5 - cx) / rx).powi(2) + ((y as f32 + 0.5 - cy) / ry).powi(2) <= 1.0 {
                s.set(x, y, c);
            }
        }
    }
}

/// Retângulo cheio [x0,x1) × [y0,y1).
pub fn ret<T: Papel>(s: &mut T, x0: i32, y0: i32, x1: i32, y1: i32, c: u8) {
    for y in y0..y1 {
        for x in x0..x1 {
            s.set(x, y, c);
        }
    }
}

/// Linha de 1 px.
pub fn linha<T: Papel>(s: &mut T, x0: f32, y0: f32, x1: f32, y1: f32, c: u8) {
    let n = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0) as i32;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        s.set(lerp(x0, x1, t).round() as i32, lerp(y0, y1, t).round() as i32, c);
    }
}

/// Interpola uma linha quebrada y(x) definida por pontos em ordem de x.
pub fn perfil(p: &[(f32, f32)], x: f32) -> f32 {
    if x <= p[0].0 {
        return p[0].1;
    }
    for w in p.windows(2) {
        if x <= w[1].0 {
            return lerp(w[0].1, w[1].1, (x - w[0].0) / (w[1].0 - w[0].0).max(0.01));
        }
    }
    p[p.len() - 1].1
}
