//! Espaços de cor. Toda decisão de cor da ferramenta é tomada em Oklab
//! (perceptual); CIELAB só é usado pelo algoritmo de Gerstner, cujas constantes
//! (m = 45, T_f = 1) foram calibradas naquele espaço.

pub type Rgb = [u8; 3];

#[inline]
pub fn srgb_to_linear(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

#[inline]
pub fn linear_to_srgb(c: f32) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let s = if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0 + 0.5) as u8
}

/// Oklab: `[L 0..1, a, b]`.
pub fn oklab(c: Rgb) -> [f32; 3] {
    let (r, g, b) = (srgb_to_linear(c[0]), srgb_to_linear(c[1]), srgb_to_linear(c[2]));
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

pub fn oklab_to_rgb(c: [f32; 3]) -> Rgb {
    let l = (c[0] + 0.396_337_78 * c[1] + 0.215_803_76 * c[2]).powi(3);
    let m = (c[0] - 0.105_561_346 * c[1] - 0.063_854_17 * c[2]).powi(3);
    let s = (c[0] - 0.089_484_18 * c[1] - 1.291_485_5 * c[2]).powi(3);
    [
        linear_to_srgb(4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s),
        linear_to_srgb(-1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s),
        linear_to_srgb(-0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s),
    ]
}

/// Oklch: `[L, C, h em graus 0..360]`.
pub fn oklch(c: Rgb) -> [f32; 3] {
    let o = oklab(c);
    [o[0], (o[1] * o[1] + o[2] * o[2]).sqrt(), o[2].atan2(o[1]).to_degrees().rem_euclid(360.0)]
}

/// Converte Oklch para sRGB, reduzindo croma até caber no gamut.
pub fn oklch_to_rgb(l: f32, c: f32, h: f32) -> Rgb {
    let (s, co) = h.to_radians().sin_cos();
    let mut c = c.max(0.0);
    for _ in 0..24 {
        let lab = [l, c * co, c * s];
        let rgb = oklab_to_rgb(lab);
        let back = oklab(rgb);
        if (back[0] - lab[0]).abs() + (back[1] - lab[1]).abs() + (back[2] - lab[2]).abs() < 0.02 {
            return rgb;
        }
        c *= 0.9;
    }
    oklab_to_rgb([l, 0.0, 0.0])
}

/// Distância perceptual (Oklab euclidiano). Referência: 0.02 é quase invisível, 0.1 é clara.
#[inline]
pub fn dist(a: Rgb, b: Rgb) -> f32 {
    dist_lab(oklab(a), oklab(b))
}

#[inline]
pub fn dist_lab(x: [f32; 3], y: [f32; 3]) -> f32 {
    let (d0, d1, d2) = (x[0] - y[0], x[1] - y[1], x[2] - y[2]);
    (d0 * d0 + d1 * d1 + d2 * d2).sqrt()
}

/// Diferença angular de matiz em graus, com sinal, em (-180, 180].
pub fn hue_diff(a: f32, b: f32) -> f32 {
    let d = (b - a).rem_euclid(360.0);
    if d > 180.0 { d - 360.0 } else { d }
}

const WHITE: [f32; 3] = [0.950_47, 1.0, 1.088_83];

pub fn cielab(c: Rgb) -> [f32; 3] {
    let (r, g, b) = (srgb_to_linear(c[0]), srgb_to_linear(c[1]), srgb_to_linear(c[2]));
    let xyz = [
        0.412_456_4 * r + 0.357_576_1 * g + 0.180_437_5 * b,
        0.212_672_9 * r + 0.715_152_2 * g + 0.072_175 * b,
        0.019_333_9 * r + 0.119_192 * g + 0.950_304_1 * b,
    ];
    let f = |t: f32| if t > 0.008_856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
    let (x, y, z) = (f(xyz[0] / WHITE[0]), f(xyz[1] / WHITE[1]), f(xyz[2] / WHITE[2]));
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

pub fn cielab_to_rgb(c: [f32; 3]) -> Rgb {
    let y = (c[0] + 16.0) / 116.0;
    let (x, z) = (y + c[1] / 500.0, y - c[2] / 200.0);
    let f = |t: f32| if t * t * t > 0.008_856 { t * t * t } else { (t - 16.0 / 116.0) / 7.787 };
    let (x, y, z) = (f(x) * WHITE[0], f(y) * WHITE[1], f(z) * WHITE[2]);
    [
        linear_to_srgb(3.240_454_2 * x - 1.537_138_5 * y - 0.498_531_4 * z),
        linear_to_srgb(-0.969_266 * x + 1.876_010_8 * y + 0.041_556 * z),
        linear_to_srgb(0.055_643_4 * x - 0.204_025_9 * y + 1.057_225_2 * z),
    ]
}

pub fn hex(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

pub fn parse_hex(s: &str) -> Option<Rgb> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let p = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok();
    Some([p(0)?, p(2)?, p(4)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_e_volta_dos_espacos_de_cor() {
        for c in [[0, 0, 0], [255, 255, 255], [27, 26, 25], [228, 129, 58], [49, 44, 83], [165, 200, 162]] {
            for back in [oklab_to_rgb(oklab(c)), cielab_to_rgb(cielab(c))] {
                for k in 0..3 {
                    assert!((back[k] as i32 - c[k] as i32).abs() <= 2, "{c:?} -> {back:?}");
                }
            }
        }
        assert_eq!(parse_hex(&hex([1, 200, 33])), Some([1, 200, 33]));
        assert!((hue_diff(350.0, 10.0) - 20.0).abs() < 1e-3);
    }
}
