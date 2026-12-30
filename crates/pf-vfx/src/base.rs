//! Ferramentas comuns: ondas de fase inteira, mapeamento de tom e limpeza de clusters.
use pf_core::dither::hash;
use pf_core::{Sprite, N8};

pub const TAU: f32 = std::f32::consts::TAU;

/// Seno em voltas: `onda(x)` tem período 1, então `onda(a + n·fase)` fecha loop para n inteiro.
#[inline]
pub fn onda(x: f32) -> f32 {
    (TAU * x).sin()
}
#[inline]
pub fn fr(x: f32) -> f32 {
    x.rem_euclid(1.0)
}
#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// Curva suave 0..1 com saturação.
#[inline]
pub fn suave(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Número pseudoaleatório fixo 0..1 para o item `i` (não muda entre quadros).
#[inline]
pub fn sorte(seed: u32, i: i32) -> f32 {
    hash(i, 0x51, seed)
}
/// Igual a `sorte`, em -1..1.
#[inline]
pub fn sorte2(seed: u32, i: i32) -> f32 {
    sorte(seed, i) * 2.0 - 1.0
}

/// Tom semântico `k` (0..de) → índice da rampa, seja qual for o tamanho dela.
#[inline]
pub fn tom(ramp: &[u8], k: usize, de: usize) -> u8 {
    let n = ramp.len();
    if n == 0 {
        return 0;
    }
    if n == de {
        return ramp[k.min(n - 1)];
    }
    let i = ((k as f32 + 0.5) / de as f32 * n as f32) as usize;
    ramp[i.min(n - 1)]
}

/// Cor mais comum ao redor, sem contar a do próprio pixel. Vizinho de lado pesa o dobro.
fn maioria(s: &Sprite, x: i32, y: i32) -> u8 {
    let eu = s.get(x, y);
    let mut votos: Vec<(u8, i32)> = Vec::with_capacity(8);
    for (dx, dy) in N8 {
        let v = s.get(x + dx, y + dy);
        if v == eu {
            continue;
        }
        let p = if dx == 0 || dy == 0 { 2 } else { 1 };
        match votos.iter_mut().find(|q| q.0 == v) {
            Some(q) => q.1 += p,
            None => votos.push((v, p)),
        }
    }
    votos.iter().max_by_key(|q| (q.1, q.0)).map_or(eu, |q| q.0)
}

/// Limpeza de pixel art: grupo menor que `minimo` vira a cor vizinha dominante e furo
/// de 1 pixel é tapado. Rode antes de desenhar faíscas intencionais.
pub fn limpar(s: &mut Sprite, minimo: u32) {
    for _ in 0..4 {
        let (lab, tam) = s.clusters(true);
        let (lab4, tam4) = s.clusters(false);
        let mut o = s.clone();
        let mut mudou = false;
        for y in 0..s.h as i32 {
            for x in 0..s.w as i32 {
                let i = y as usize * s.w + x as usize;
                let troca = if s.px[i] == 0 { tam4[lab4[i] as usize] == 1 } else { tam[lab[i] as usize] < minimo };
                if troca {
                    let m = maioria(s, x, y);
                    if m != s.px[i] {
                        o.px[i] = m;
                        mudou = true;
                    }
                }
            }
        }
        *s = o;
        if !mudou {
            break;
        }
    }
}
