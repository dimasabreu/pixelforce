//! Pincéis de forma: tudo é silhueta chapada em índices de paleta.
use crate::base::*;
use pf_core::Sprite;
use std::ops::{Deref, DerefMut};

/// O papel dos pincéis: um sprite e quanto o desenho gira em volta do meio dele. Quem gira é a forma, antes de virar
/// pixel; por isso o efeito na diagonal é tão limpo quanto o reto.
pub struct Tela {
    pub s: Sprite,
    ca: f32,
    sa: f32,
    /// Do desenho deitado para o deitado do outro lado: a luz de cima continua em cima.
    vira: bool,
}
impl Deref for Tela {
    type Target = Sprite;
    fn deref(&self) -> &Sprite {
        &self.s
    }
}
impl DerefMut for Tela {
    fn deref_mut(&mut self) -> &mut Sprite {
        &mut self.s
    }
}
impl Tela {
    /// `giro` em graus: 0 = para a direita, 90 = para baixo.
    pub fn nova(w: usize, h: usize, giro: f32) -> Tela {
        let g = giro.rem_euclid(360.0);
        // Para a esquerda, espelha em vez de virar de cabeça para baixo.
        let vira = g > 90.0 + 1e-3 && g < 270.0 - 1e-3;
        let (sa, ca) = (if vira { 180.0 - g } else { g }).to_radians().sin_cos();
        // Ângulo reto tem de ser exato, senão um pixel de borda cai para o lado errado.
        let reto = |v: f32| if v.abs() < 1e-4 { 0.0 } else if v.abs() > 1.0 - 1e-6 { v.signum() } else { v };
        Tela { s: Sprite::new(w, h), ca: reto(ca), sa: reto(sa), vira }
    }
    /// Outro papel do mesmo tamanho, girado igual.
    pub fn outra(&self) -> Tela {
        Tela { s: Sprite::new(self.s.w, self.s.h), ..*self }
    }
    pub fn girada(&self) -> bool {
        self.sa != 0.0 || self.vira
    }
    /// Do desenho para o papel.
    pub fn em(&self, p: [f32; 2]) -> [f32; 2] {
        if !self.girada() {
            return p;
        }
        let (mx, my) = (self.s.w as f32 * 0.5, self.s.h as f32 * 0.5);
        let (x, y) = (p[0] - mx, p[1] - my);
        let (a, b) = (x * self.ca - y * self.sa, x * self.sa + y * self.ca);
        [mx + if self.vira { -a } else { a }, my + b]
    }
    /// Do papel para o desenho.
    pub fn de(&self, p: [f32; 2]) -> [f32; 2] {
        if !self.girada() {
            return p;
        }
        let (mx, my) = (self.s.w as f32 * 0.5, self.s.h as f32 * 0.5);
        let (a, b) = (if self.vira { mx - p[0] } else { p[0] - mx }, p[1] - my);
        [mx + a * self.ca + b * self.sa, my - a * self.sa + b * self.ca]
    }
}

/// Visita os pixels da caixa com o centro de cada um, em coordenadas do desenho; `Some(cor)` pinta.
pub fn varre(s: &mut Tela, x0: f32, y0: f32, x1: f32, y1: f32, mut f: impl FnMut(f32, f32) -> Option<u8>) {
    let (w, h) = (s.w as i32, s.h as i32);
    let (mut lo, mut hi) = ([x0, y0], [x1, y1]);
    if s.girada() {
        let q = [[x0, y0], [x1, y0], [x0, y1], [x1, y1]].map(|p| s.em(p));
        lo = std::array::from_fn(|k| q.iter().map(|p| p[k]).fold(f32::MAX, f32::min));
        hi = std::array::from_fn(|k| q.iter().map(|p| p[k]).fold(f32::MIN, f32::max));
    }
    for iy in (lo[1].floor() as i32).max(0)..(hi[1].ceil() as i32).min(h) {
        for ix in (lo[0].floor() as i32).max(0)..(hi[0].ceil() as i32).min(w) {
            let [x, y] = s.de([ix as f32 + 0.5, iy as f32 + 0.5]);
            if let Some(c) = f(x, y) {
                s.set(ix, iy, c);
            }
        }
    }
}

/// Pinta o pixel que contém o ponto.
pub fn ponto(s: &mut Tela, x: f32, y: f32, c: u8) {
    if c != 0 && x.is_finite() && y.is_finite() {
        let [x, y] = s.em([x, y]);
        s.set(x.floor() as i32, y.floor() as i32, c);
    }
}

/// Elipse cheia.
pub fn elipse(s: &mut Tela, cx: f32, cy: f32, rx: f32, ry: f32, c: u8) {
    if rx <= 0.0 || ry <= 0.0 {
        return;
    }
    varre(s, cx - rx, cy - ry, cx + rx, cy + ry, |x, y| (((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) < 1.0).then_some(c));
}

/// Aro elíptico de espessura `esp` px; `corta(volta)` abre falhas (volta = 0..1).
pub fn aro(s: &mut Tela, cx: f32, cy: f32, rx: f32, ry: f32, esp: f32, c: u8, corta: impl Fn(f32) -> bool) {
    if rx <= 0.0 || ry <= 0.0 {
        return;
    }
    // A espessura achata junto com a perspectiva, mas nunca some.
    let ey = (esp * (ry / rx).sqrt()).max(1.0);
    let (ix, iy) = ((rx - esp).max(0.01), (ry - ey).max(0.01));
    varre(s, cx - rx, cy - ry, cx + rx, cy + ry, |x, y| {
        let (dx, dy) = (x - cx, y - cy);
        let fora = (dx / rx).powi(2) + (dy / ry).powi(2) < 1.0;
        let dentro = (dx / ix).powi(2) + (dy / iy).powi(2) < 1.0;
        (fora && !dentro && !corta(fr((dy / ry).atan2(dx / rx) / TAU))).then_some(c)
    });
}

/// Baforada com volume: aro, meio, luz e miolo deslocados para o lado `luz`.
/// `furo` 0..1 come a forma a partir do lado `lf` até sobrar uma lasca.
pub struct Bola {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub luz: (f32, f32),
    pub furo: f32,
    pub lf: (f32, f32),
}

pub fn bola(s: &mut Tela, b: &Bola, cores: [u8; 4]) {
    if b.r < 0.5 {
        return;
    }
    varre(s, b.x - b.r, b.y - b.r, b.x + b.r, b.y + b.r, |x, y| {
        let (dx, dy) = ((x - b.x) / b.r, (y - b.y) / b.r);
        let dist = |k: f32| ((dx - b.luz.0 * k).powi(2) + (dy - b.luz.1 * k).powi(2)).sqrt();
        if dx * dx + dy * dy > 1.0 {
            return None;
        }
        if b.furo > 0.0 {
            let k = 1.05 - 0.75 * b.furo;
            let d = ((dx - b.lf.0 * k).powi(2) + (dy - b.lf.1 * k).powi(2)).sqrt();
            if d < b.furo * 1.16 {
                return None;
            }
        }
        Some(if dist(0.46) < 0.36 {
            cores[3]
        } else if dist(0.32) < 0.62 {
            cores[2]
        } else if dist(0.14) < 0.86 {
            cores[1]
        } else {
            cores[0]
        })
    });
}

/// Tufo de fumaça: uma massa grande com lóbulos pequenos em volta. Só a massa e os lóbulos
/// do lado da luz clareiam, então a silhueta é irregular e o miolo fica limpo.
pub struct Tufo {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    /// Achatamento vertical (1 = redondo).
    pub ay: f32,
    /// 0..1: come o tufo por baixo, do lado `lf`.
    pub furo: f32,
    pub lf: f32,
    pub seed: u32,
}

pub fn tufo(s: &mut Tela, f: &Tufo, cores: [u8; 4]) {
    if f.r < 1.0 {
        return;
    }
    let n = if f.r < 4.0 { 4 } else { 7 };
    let mut bs = vec![(0.0f32, 0.05f32, 0.74f32, true)];
    for j in 0..n {
        let a = TAU * (j as f32 / n as f32 + 0.07 * sorte2(f.seed, j) + sorte(f.seed, 77));
        let q = sorte(f.seed, 30 + j);
        let (ca, sa) = (a.cos(), a.sin());
        bs.push((ca * 0.60, sa * 0.60, 0.30 + 0.14 * q, -0.55 * ca - 0.83 * sa > 0.25));
    }
    let q = f.r + 1.0;
    varre(s, f.x - q, f.y - q, f.x + q, f.y + q, |x, y| {
        let (dx, dy) = ((x - f.x) / f.r, (y - f.y) / (f.r * f.ay));
        // Mordida que sobe por baixo e deixa só a crista.
        if f.furo > 0.0 {
            let k = 1.25 - 0.85 * f.furo;
            let d = ((dx - f.lf * 0.55 * k).powi(2) + (dy - k).powi(2)).sqrt();
            if d < 1.05 * f.furo {
                return None;
            }
        }
        let mut nivel = -1i32;
        for &(bx, by, br, claro) in &bs {
            let (ex, ey) = ((dx - bx) / br, (dy - by) / br);
            if ex * ex + ey * ey > 1.0 {
                continue;
            }
            let dist = |k: f32| ((ex + 0.50 * k).powi(2) + (ey + 0.80 * k).powi(2)).sqrt();
            // Lóbulo do lado da sombra nunca passa do meio-tom.
            let k = if claro && dist(0.52) < 0.40 {
                3
            } else if claro && dist(0.36) < 0.66 {
                2
            } else if dist(0.20) < 0.86 {
                1
            } else {
                0
            };
            nivel = nivel.max(k);
        }
        (nivel >= 0).then(|| cores[nivel as usize])
    });
}

/// Polígono cheio (regra par-ímpar no centro do pixel).
pub fn poligono(s: &mut Tela, v: &[[f32; 2]], c: u8) {
    let f = |k: usize, m: fn(f32, f32) -> f32, i: f32| v.iter().map(|p| p[k]).fold(i, m);
    let (x0, x1) = (f(0, f32::min, f32::MAX), f(0, f32::max, f32::MIN));
    let (y0, y1) = (f(1, f32::min, f32::MAX), f(1, f32::max, f32::MIN));
    varre(s, x0, y0, x1, y1, |x, y| {
        let mut d = false;
        for i in 0..v.len() {
            let (a, b) = (v[i], v[(i + 1) % v.len()]);
            if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
                d = !d;
            }
        }
        d.then_some(c)
    });
}

/// Losango alongado (lasca, centelha): meio comprimento `l`, meia largura `m`.
pub fn losango(s: &mut Tela, cx: f32, cy: f32, ang: f32, l: f32, m: f32, c: u8) {
    let (sa, ca) = ang.sin_cos();
    let q = l.max(m) + 1.0;
    let mut n = 0;
    varre(s, cx - q, cy - q, cx + q, cy + q, |x, y| {
        let (dx, dy) = (x - cx, y - cy);
        let (a, b) = (dx * ca + dy * sa, -dx * sa + dy * ca);
        let ok = a.abs() / l.max(0.5) + b.abs() / m.max(0.5) < 1.0;
        n += ok as i32;
        ok.then_some(c)
    });
    if n == 0 {
        ponto(s, cx, cy, c);
    }
}

/// Traço que afina de `m0` (início) a `m1` (fim), meias larguras em px. Abaixo de meio
/// pixel vira linha de 1 px sem cotovelos.
pub fn risco(s: &mut Tela, a: [f32; 2], b: [f32; 2], m0: f32, m1: f32, c: u8) {
    linha(s, a, b, c);
    let mm = m0.max(m1);
    if mm < 0.6 {
        return;
    }
    let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = (vx * vx + vy * vy).max(1e-6);
    varre(s, a[0].min(b[0]) - mm, a[1].min(b[1]) - mm, a[0].max(b[0]) + mm, a[1].max(b[1]) + mm, |x, y| {
        let k = (((x - a[0]) * vx + (y - a[1]) * vy) / l2).clamp(0.0, 1.0);
        let d = ((x - a[0] - vx * k).powi(2) + (y - a[1] - vy * k).powi(2)).sqrt();
        (d < lerp(m0, m1, k)).then_some(c)
    });
}

/// Linha de 1 px (Bresenham), sem pixels duplos.
pub fn linha(s: &mut Tela, a: [f32; 2], b: [f32; 2], c: u8) {
    if !(a[0] + a[1] + b[0] + b[1]).is_finite() || c == 0 {
        return;
    }
    let (a, b) = (s.em(a), s.em(b));
    let (mut x, mut y) = (a[0].floor() as i32, a[1].floor() as i32);
    let (x1, y1) = (b[0].floor() as i32, b[1].floor() as i32);
    let (dx, dy) = ((x1 - x).abs(), -(y1 - y).abs());
    let (sx, sy) = ((x1 - x).signum(), (y1 - y).signum());
    let mut e = dx + dy;
    for _ in 0..4096 {
        s.set(x, y, c);
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * e;
        if e2 >= dy {
            e += dy;
            x += sx;
        }
        if e2 <= dx {
            e += dx;
            y += sy;
        }
    }
}

/// Estrela de pontas (ângulo, comprimento, meia largura na raiz), com lados côncavos.
pub fn estrela(s: &mut Tela, cx: f32, cy: f32, pontas: &[(f32, f32, f32)], escala: f32, c: u8) {
    for &(ang, comp, larg) in pontas {
        let (l, m) = (comp * escala, larg * escala);
        if l < 0.7 {
            continue;
        }
        let (sa, ca) = ang.sin_cos();
        let q = l + 1.0;
        varre(s, cx - q, cy - q, cx + q, cy + q, |x, y| {
            let (dx, dy) = (x - cx, y - cy);
            let (a, b) = (dx * ca + dy * sa, (-dx * sa + dy * ca).abs());
            (a > -m * 0.5 && a < l && b < (m * (1.0 - a.max(0.0) / l).powf(1.35)).max(0.5)).then_some(c)
        });
    }
}

/// Cristal facetado que nasce em (bx, by) e aponta para `ang`. Rampa de 5 tons.
/// `brilho` 0..1 é a posição de um reflexo que corre pela aresta (fora disso, nenhum).
#[allow(clippy::too_many_arguments)]
pub fn cristal(s: &mut Tela, ramp: &[u8], bx: f32, by: f32, ang: f32, comp: f32, larg: f32, brilho: f32) {
    if comp < 2.0 {
        return;
    }
    let (sa, ca) = ang.sin_cos();
    // Luz de cima e da esquerda: decide qual faceta é a clara.
    let lado = if (-0.6 * sa + 0.8 * ca) > 0.0 { -1.0 } else { 1.0 };
    let q = comp + larg + 2.0;
    let meia = |a: f32| -> f32 {
        let u = a / comp;
        let ponta = ((1.0 - u) / 0.36).min(1.0);
        larg * ponta * lerp(0.72, 1.0, (u / 0.35).min(1.0))
    };
    varre(s, bx - q, by - q, bx + q, by + q, |x, y| {
        let (dx, dy) = (x - bx, y - by);
        let (a, b) = (dx * ca + dy * sa, (-dx * sa + dy * ca) * lado);
        if a < 0.0 || a > comp {
            return None;
        }
        let m = meia(a).max(0.5);
        if b.abs() > m {
            return None;
        }
        let aresta = -0.18 * larg * ((1.0 - a / comp) / 0.36).min(1.0);
        // `b` positivo = lado da luz depois da troca de sinal.
        let k = if m >= 1.6 && b < -m + 1.0 {
            0
        } else if (a / comp - brilho).abs() < 0.07 && b > aresta {
            4
        } else if (b - aresta).abs() < 0.55 && larg > 2.0 {
            4
        } else if b > aresta {
            if m >= 2.6 && b > m - 1.0 { 4 } else { 3 }
        } else if a / comp > 0.72 {
            2
        } else {
            1
        };
        Some(tom(ramp, k, 5))
    });
}

/// Caminho de descarga: deslocamento do ponto médio até trechos curtos.
pub fn caminho(a: [f32; 2], b: [f32; 2], amp: f32, seed: u32) -> Vec<[f32; 2]> {
    let mut v = vec![a, b];
    let mut am = amp;
    let mut k = 0;
    for _ in 0..5 {
        let maior = v.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).fold(0.0, f32::max);
        if maior < 8.0 {
            break;
        }
        let mut n = Vec::with_capacity(v.len() * 2);
        for w in v.windows(2) {
            let (dx, dy) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
            let l = dx.hypot(dy).max(0.01);
            n.push(w[0]);
            // Trecho curto fica reto: raio é quina e reta, não curva.
            if l > 6.0 {
                let q = sorte2(seed, k);
                let q = q.signum() * (0.55 + 0.45 * q.abs());
                k += 1;
                let f = 0.32 + 0.36 * sorte(seed, k + 500);
                n.push([w[0][0] + dx * f - dy / l * am * q, w[0][1] + dy * f + dx / l * am * q]);
            }
        }
        n.push(*v.last().unwrap());
        v = n;
        am *= 0.62;
    }
    v
}

/// Fio elétrico fino: linha de 1 px clara com brilho só de um lado e só em alguns trechos.
/// `idade` 0 = recém-aceso (branco), 1 = esfriando, 2 = resto violeta.
pub fn arco(s: &mut Tela, ramp: &[u8], cam: &[[f32; 2]], idade: i32, seed: u32, falha: impl Fn(f32) -> bool) {
    let n = cam.len().saturating_sub(1).max(1) as f32;
    let tons: [usize; 3] = [[4, 3, 2], [3, 2, 1], [2, 2, 1]][idade.clamp(0, 2) as usize];
    for passo in 0..2 {
        for (i, w) in cam.windows(2).enumerate() {
            if falha((i as f32 + 0.5) / n) {
                continue;
            }
            let q = sorte(seed, 40 + i as i32);
            if passo == 0 {
                // Brilho por baixo do fio, mais forte perto da origem.
                let (ox, oy) = if (w[1][0] - w[0][0]).abs() > (w[1][1] - w[0][1]).abs() { (0.0, 1.0) } else { (1.0, 0.0) };
                let c = tom(ramp, if q > 0.45 { tons[2] } else { tons[2].saturating_sub(1).max(1) }, 5);
                linha(s, [w[0][0] + ox, w[0][1] + oy], [w[1][0] + ox, w[1][1] + oy], c);
                if q > 0.6 && idade == 0 {
                    linha(s, [w[0][0] - ox, w[0][1] - oy], [w[1][0] - ox, w[1][1] - oy], tom(ramp, 1, 5));
                }
            } else {
                linha(s, w[0], w[1], tom(ramp, if q > 0.3 { tons[0] } else { tons[1] }, 5));
            }
        }
    }
}

/// Descarga grossa: miolo branco, fio amarelo e capa violeta de largura irregular, com
/// farpas nas quinas. A meia largura vai de `esp` a `esp_fim` ao longo do caminho.
pub fn descarga(s: &mut Tela, ramp: &[u8], cam: &[[f32; 2]], esp: f32, esp_fim: f32, seed: u32, falha: impl Fn(f32) -> bool) {
    if cam.len() < 2 {
        return;
    }
    let total: f32 = cam.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum::<f32>().max(0.01);
    let q = 3.0 * esp.max(esp_fim) + 3.0;
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in cam {
        x0 = x0.min(p[0]);
        y0 = y0.min(p[1]);
        x1 = x1.max(p[0]);
        y1 = y1.max(p[1]);
    }
    let mut cs = s.outra();
    varre(&mut cs, x0 - q, y0 - q, x1 + q, y1 + q, |x, y| {
        let mut m = (f32::MAX, 0.0, 0.0);
        let mut ac = 0.0;
        for w in cam.windows(2) {
            let (vx, vy) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
            let l = vx.hypot(vy).max(0.01);
            let k = (((x - w[0][0]) * vx + (y - w[0][1]) * vy) / (l * l)).clamp(0.0, 1.0);
            let (ex, ey) = (x - w[0][0] - vx * k, y - w[0][1] - vy * k);
            // Distância entre círculo e losango: quinas secas em vez de tubo arredondado.
            let d = 0.5 * ex.hypot(ey) + 0.5 * (ex.abs() + ey.abs()) * 0.80;
            if d < m.0 {
                m = (d, ac + k * l, ex + ey);
            }
            ac += l;
        }
        let (d, onde, lado) = m;
        if falha(onde / total) {
            return None;
        }
        let e = lerp(esp, esp_fim, onde / total);
        let irr = sorte(seed, (onde / 5.0) as i32 * 2 + (lado > 0.0) as i32);
        let k = if d < 0.62 * e {
            4
        } else if d < 1.15 * e {
            3
        } else if d < 1.15 * e + 0.35 + 0.9 * irr {
            2
        } else if d < 1.15 * e + 0.5 + 1.9 * irr * e.min(1.4) {
            1
        } else {
            return None;
        };
        Some(tom(ramp, k, 5))
    });
    limpar(&mut cs, 3);
    // Farpas saindo por fora de cada quina.
    let mut ac = 0.0;
    for (i, w) in cam.windows(3).enumerate() {
        ac += (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        let e = lerp(esp, esp_fim, ac / total);
        let (bx, by) = (2.0 * w[1][0] - w[0][0] - w[2][0], 2.0 * w[1][1] - w[0][1] - w[2][1]);
        let l = bx.hypot(by);
        if l < 2.5 || e < 0.8 || falha(ac / total) || sorte(seed, 90 + i as i32) < 0.35 {
            continue;
        }
        let c = 1.15 * e + 1.5 + 2.0 * e * sorte(seed, 120 + i as i32);
        let p = |d: f32| [w[1][0] + bx / l * d, w[1][1] + by / l * d];
        risco(&mut cs, p(0.9 * e), p(c), 0.8, 0.0, tom(ramp, 2, 5));
    }
    for (i, w) in cam.windows(2).enumerate() {
        if !falha((i as f32 + 0.5) / (cam.len() - 1) as f32) {
            linha(&mut cs, w[0], w[1], tom(ramp, 4, 5));
        }
    }
    s.blit(&cs, 0, 0);
}
