//! Sprite indexado: cada pixel é um índice de paleta. Não existe RGB nem alfa parcial
//! aqui, então nenhuma operação consegue "misturar" cores e virar imagem HD reduzida.

use crate::palette::Palette;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sprite {
    pub w: usize,
    pub h: usize,
    /// Linha a linha; 0 = transparente.
    pub px: Vec<u8>,
}

/// Retângulo semiaberto `[x0, x1) × [y0, y1)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

impl Rect {
    pub fn w(&self) -> i32 {
        self.x1 - self.x0
    }
    pub fn h(&self) -> i32 {
        self.y1 - self.y0
    }
    pub fn union(&self, o: &Rect) -> Rect {
        Rect { x0: self.x0.min(o.x0), y0: self.y0.min(o.y0), x1: self.x1.max(o.x1), y1: self.y1.max(o.y1) }
    }
}

pub const N4: [(i32, i32); 4] = [(0, -1), (-1, 0), (1, 0), (0, 1)];
pub const N8: [(i32, i32); 8] = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];

impl Sprite {
    pub fn new(w: usize, h: usize) -> Self {
        Sprite { w, h, px: vec![0; w * h] }
    }

    /// Leitura segura: fora da área devolve 0 (transparente).
    #[inline]
    pub fn get(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 { 0 } else { self.px[y as usize * self.w + x as usize] }
    }

    #[inline]
    pub fn set(&mut self, x: i32, y: i32, v: u8) {
        if x >= 0 && y >= 0 && x < self.w as i32 && y < self.h as i32 {
            self.px[y as usize * self.w + x as usize] = v;
        }
    }

    #[inline]
    pub fn opaque(&self, x: i32, y: i32) -> bool {
        self.get(x, y) != 0
    }

    pub fn count_opaque(&self) -> usize {
        self.px.iter().filter(|&&p| p != 0).count()
    }

    /// Menor retângulo com pixels visíveis.
    pub fn bbox(&self) -> Option<Rect> {
        let mut r: Option<Rect> = None;
        for y in 0..self.h as i32 {
            for x in 0..self.w as i32 {
                if self.opaque(x, y) {
                    let c = Rect { x0: x, y0: y, x1: x + 1, y1: y + 1 };
                    r = Some(r.map_or(c, |r| r.union(&c)));
                }
            }
        }
        r
    }

    /// Recorta (ou expande, se o retângulo passar da borda).
    pub fn crop(&self, r: Rect) -> Sprite {
        let mut o = Sprite::new(r.w().max(0) as usize, r.h().max(0) as usize);
        for y in 0..o.h as i32 {
            for x in 0..o.w as i32 {
                o.set(x, y, self.get(x + r.x0, y + r.y0));
            }
        }
        o
    }

    /// Desenha `s` por cima, ignorando transparentes.
    pub fn blit(&mut self, s: &Sprite, dx: i32, dy: i32) {
        for y in 0..s.h as i32 {
            for x in 0..s.w as i32 {
                let v = s.get(x, y);
                if v != 0 {
                    self.set(x + dx, y + dy, v);
                }
            }
        }
    }

    /// Desenha `s` só onde ainda está transparente (vai para trás).
    pub fn blit_under(&mut self, s: &Sprite, dx: i32, dy: i32) {
        for y in 0..s.h as i32 {
            for x in 0..s.w as i32 {
                let v = s.get(x, y);
                if v != 0 && !self.opaque(x + dx, y + dy) {
                    self.set(x + dx, y + dy, v);
                }
            }
        }
    }

    /// Troca cada cor pela da tabela (0 continua transparente).
    pub fn trocar(&mut self, t: &[u8; 256]) {
        self.px.iter_mut().filter(|p| **p != 0).for_each(|p| *p = t[*p as usize]);
    }

    pub fn flip_h(&self) -> Sprite {
        let mut o = self.clone();
        for y in 0..self.h {
            o.px[y * self.w..(y + 1) * self.w].reverse();
        }
        o
    }

    /// Ampliação inteira por repetição (só para pré-visualização).
    pub fn scale_int(&self, k: usize) -> Sprite {
        let mut o = Sprite::new(self.w * k, self.h * k);
        for y in 0..o.h {
            for x in 0..o.w {
                o.px[y * o.w + x] = self.px[(y / k) * self.w + x / k];
            }
        }
        o
    }

    /// Scale2x/EPX: dobra a resolução adivinhando diagonais, sem criar cor nova.
    /// Aplicado antes de girar (princípio do RotSprite).
    pub fn scale2x(&self) -> Sprite {
        let mut o = Sprite::new(self.w * 2, self.h * 2);
        for y in 0..self.h as i32 {
            for x in 0..self.w as i32 {
                let p = self.get(x, y);
                // Borda da imagem repete o próprio pixel, para não corroer o contorno.
                let g = |dx: i32, dy: i32| {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= self.w as i32 || ny >= self.h as i32 { p } else { self.get(nx, ny) }
                };
                let (a, b, c, d) = (g(0, -1), g(1, 0), g(-1, 0), g(0, 1));
                let e0 = if c == a && c != d && a != b { a } else { p };
                let e1 = if a == b && a != c && b != d { b } else { p };
                let e2 = if d == c && d != b && c != a { c } else { p };
                let e3 = if b == d && b != a && d != c { d } else { p };
                o.set(2 * x, 2 * y, e0);
                o.set(2 * x + 1, 2 * y, e1);
                o.set(2 * x, 2 * y + 1, e2);
                o.set(2 * x + 1, 2 * y + 1, e3);
            }
        }
        o
    }

    /// Conjunto de cores usadas (sem o transparente), em ordem de índice.
    pub fn used(&self) -> Vec<u8> {
        let mut u = [false; 256];
        for &p in &self.px {
            u[p as usize] = true;
        }
        (1..=255u8).filter(|&i| u[i as usize]).collect()
    }

    /// Componentes conexos da mesma cor (4 ou 8 vizinhos). Devolve rótulo por pixel e tamanhos.
    pub fn clusters(&self, eight: bool) -> (Vec<u32>, Vec<u32>) {
        self.label(eight, |a, b| a == b)
    }

    /// Componentes conexos de pixels visíveis, sem olhar a cor.
    pub fn islands(&self) -> (Vec<u32>, Vec<u32>) {
        self.label(true, |a, b| (a != 0) == (b != 0))
    }

    fn label(&self, eight: bool, same: impl Fn(u8, u8) -> bool) -> (Vec<u32>, Vec<u32>) {
        let mut lab = vec![u32::MAX; self.px.len()];
        let mut size = vec![];
        let nb: &[(i32, i32)] = if eight { &N8 } else { &N4 };
        let mut st = vec![];
        for s in 0..self.px.len() {
            if lab[s] != u32::MAX {
                continue;
            }
            let id = size.len() as u32;
            let mut n = 0;
            lab[s] = id;
            st.push(s);
            while let Some(i) = st.pop() {
                n += 1;
                let (x, y) = ((i % self.w) as i32, (i / self.w) as i32);
                for &(dx, dy) in nb {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= self.w as i32 || ny >= self.h as i32 {
                        continue;
                    }
                    let j = ny as usize * self.w + nx as usize;
                    if lab[j] == u32::MAX && same(self.px[j], self.px[i]) {
                        lab[j] = id;
                        st.push(j);
                    }
                }
            }
            size.push(n);
        }
        (lab, size)
    }

    /// Texto legível por IA: cada pixel em 2 dígitos hex ("..": transparente).
    pub fn to_text(&self) -> String {
        let mut s = String::with_capacity(self.h * (self.w * 2 + 1));
        for y in 0..self.h {
            for x in 0..self.w {
                match self.px[y * self.w + x] {
                    0 => s.push_str(".."),
                    v => s.push_str(&format!("{v:02x}")),
                }
            }
            s.push('\n');
        }
        s
    }

    pub fn from_text(t: &str) -> Result<Sprite, String> {
        let rows: Vec<&str> = t.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
        let w = rows.first().map_or(0, |r| r.len() / 2);
        let mut o = Sprite::new(w, rows.len());
        for (y, r) in rows.iter().enumerate() {
            if !r.is_ascii() || r.len() != w * 2 {
                return Err(format!("linha {y}: esperado {} caracteres, veio {}", w * 2, r.len()));
            }
            for x in 0..w {
                let c = &r[x * 2..x * 2 + 2];
                o.px[y * w + x] = if c == ".." { 0 } else { u8::from_str_radix(c, 16).map_err(|_| format!("linha {y}, coluna {x}: '{c}' nao e hex"))? };
            }
        }
        Ok(o)
    }

    pub fn to_rgba(&self, pal: &Palette) -> Vec<u8> {
        let mut v = Vec::with_capacity(self.px.len() * 4);
        for &p in &self.px {
            if p == 0 {
                v.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                let c = pal.rgb(p);
                v.extend_from_slice(&[c[0], c[1], c[2], 255]);
            }
        }
        v
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub sprite: Sprite,
    pub ms: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnimEvent {
    pub frame: usize,
    /// "contato_e", "contato_d", "golpe", "projetil", "impacto"...
    pub name: String,
    /// Posição no quadro, em pixels nativos.
    pub x: i32,
    pub y: i32,
}

/// Animação pronta: todos os quadros têm o mesmo tamanho e o mesmo pivô (pés).
#[derive(Clone, Debug, PartialEq)]
pub struct Anim {
    pub name: String,
    pub frames: Vec<Frame>,
    pub looped: bool,
    pub events: Vec<AnimEvent>,
    /// Ponto do chão entre os pés, em pixels do quadro.
    pub pivot: (i32, i32),
    /// Deslocamento horizontal que o jogo deve aplicar por segundo para o pé não deslizar.
    pub speed_px_s: f32,
    /// De onde veio o movimento (mocap CMU, clipe KayKit, procedural...).
    pub source: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texto_ida_e_volta_e_erros() {
        let mut s = Sprite::new(5, 3);
        s.set(1, 1, 17);
        s.set(4, 2, 255);
        assert_eq!(Sprite::from_text(&s.to_text()).unwrap(), s);
        assert!(Sprite::from_text("0102\n01").is_err());
        assert!(Sprite::from_text("zz").is_err());
    }

    #[test]
    fn scale2x_nao_cria_cor_e_mantem_area() {
        let mut s = Sprite::new(8, 8);
        for i in 0..8 {
            for j in 0..=i {
                s.set(j, i, 3);
            }
        }
        let d = s.scale2x();
        assert_eq!((d.w, d.h), (16, 16));
        assert_eq!(d.used(), vec![3]);
    }

    #[test]
    fn clusters_e_bbox() {
        let mut s = Sprite::new(6, 6);
        s.set(1, 1, 2);
        s.set(2, 2, 2);
        s.set(4, 4, 5);
        assert_eq!(s.bbox(), Some(Rect { x0: 1, y0: 1, x1: 5, y1: 5 }));
        let (l4, z4) = s.clusters(false);
        assert_eq!(z4[l4[7] as usize], 1);
        let (l8, z8) = s.clusters(true);
        assert_eq!(z8[l8[7] as usize], 2);
    }
}
