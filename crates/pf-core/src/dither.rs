//! Dithering ordenado e ruído determinístico (ancorado à grade, estável entre frames).

pub const BAYER2: [[u8; 2]; 2] = [[0, 2], [3, 1]];
pub const BAYER4: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dither {
    Nenhum,
    /// Só o padrão 50% (xadrez): o mais usado em sprites.
    Xadrez,
    Bayer2,
    Bayer4,
}

impl Dither {
    pub fn parse(s: &str) -> Option<Dither> {
        Some(match s {
            "nenhum" | "none" | "0" => Dither::Nenhum,
            "xadrez" | "checker" => Dither::Xadrez,
            "bayer2" => Dither::Bayer2,
            "bayer4" => Dither::Bayer4,
            _ => return None,
        })
    }

    /// Dada a fração `t` (0..1) entre o tom escuro e o claro, diz se o pixel recebe o claro.
    #[inline]
    pub fn pick(self, t: f32, x: i32, y: i32) -> bool {
        match self {
            Dither::Nenhum => t >= 0.5,
            Dither::Xadrez => {
                if t < 0.34 {
                    false
                } else if t > 0.66 {
                    true
                } else {
                    (x + y).rem_euclid(2) == 0
                }
            }
            Dither::Bayer2 => t > (BAYER2[y.rem_euclid(2) as usize][x.rem_euclid(2) as usize] as f32 + 0.5) / 4.0,
            Dither::Bayer4 => t > (BAYER4[y.rem_euclid(4) as usize][x.rem_euclid(4) as usize] as f32 + 0.5) / 16.0,
        }
    }
}

/// Hash inteiro determinístico → 0..1.
#[inline]
pub fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / 16_777_216.0
}

/// Ruído de valor suave, 0..1.
pub fn noise(x: f32, y: f32, seed: u32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (xi, yi) = (xi as i32, yi as i32);
    let a = hash(xi, yi, seed) * (1.0 - sx) + hash(xi + 1, yi, seed) * sx;
    let b = hash(xi, yi + 1, seed) * (1.0 - sx) + hash(xi + 1, yi + 1, seed) * sx;
    a * (1.0 - sy) + b * sy
}

/// Ruído fractal, 0..1.
pub fn fbm(x: f32, y: f32, octaves: u32, seed: u32) -> f32 {
    let (mut s, mut a, mut n, mut f) = (0.0, 0.5, 0.0, 1.0);
    for o in 0..octaves {
        s += a * noise(x * f, y * f, seed.wrapping_add(o * 131));
        n += a;
        a *= 0.5;
        f *= 2.0;
    }
    s / n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn densidade_do_bayer_acompanha_t() {
        for k in 0..=16 {
            let t = k as f32 / 16.0;
            let n = (0..16).filter(|i| Dither::Bayer4.pick(t, i % 4, i / 4)).count();
            assert!((n as i32 - k).abs() <= 1, "t={t} n={n}");
        }
    }

    #[test]
    fn ruido_e_deterministico_e_limitado() {
        for i in 0..500 {
            let v = fbm(i as f32 * 0.37, i as f32 * -0.71, 4, 9);
            assert!((0.0..=1.0).contains(&v));
            assert_eq!(v, fbm(i as f32 * 0.37, i as f32 * -0.71, 4, 9));
        }
    }
}
