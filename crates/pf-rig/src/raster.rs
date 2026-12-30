//! Quadro final: espalha as partes em grade 4×, volta ao tamanho nativo por voto de
//! maioria (nunca média), aplica luz por degraus de rampa e limpa pixels soltos.

use crate::pose::{up, Posed, Xf};
use crate::relief::{PartGeo, SS};
use crate::rig::Rig;
use pf_core::{Palette, Sprite};
use pf_motion::{Bone, Vec3};

pub struct Canvas {
    pub w: usize,
    pub h: usize,
    /// Posição do pixel (0,0) do sprite dentro do quadro.
    pub ox: i32,
    pub oy: i32,
}

pub struct Layer {
    idx: Vec<u8>,
    dep: Vec<f32>,
    lone: Vec<bool>,
    /// Segmento (osso ou elo de corrente) que venceu em cada subpixel; `u8::MAX` = nenhum.
    dono: Vec<u8>,
    w: usize,
    h: usize,
}

impl Layer {
    pub fn new(c: &Canvas) -> Self {
        let (w, h) = (c.w * SS, c.h * SS);
        Layer { idx: vec![0; w * h], dep: vec![f32::MIN; w * h], lone: vec![false; w * h], dono: vec![u8::MAX; w * h], w, h }
    }

    #[inline]
    fn put(&mut self, x: i32, y: i32, d: f32, i: u8, lone: bool, dono: u8) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let k = y as usize * self.w + x as usize;
        if d > self.dep[k] {
            self.dep[k] = d;
            self.idx[k] = i;
            self.lone[k] = lone;
            self.dono[k] = dono;
        }
    }
}

/// Pesos de cada texel nos segmentos da parte (dobra suave perto das juntas).
pub fn skin(g: &PartGeo, rig: &Rig, posed: &Posed) -> Vec<Vec<(usize, f32)>> {
    let part = &rig.parts[g.part];
    let ids: Vec<usize> = posed.segs.iter().enumerate().filter(|(_, s)| part.bones.contains(&s.name)).map(|(i, _)| i).collect();
    let tau = part.soft.max(0.3);
    g.tex
        .iter()
        .map(|t| {
            let p = [t.x as f32 + 0.5, t.y as f32 + 0.5];
            let d: Vec<f32> = ids
                .iter()
                .map(|&i| {
                    let (a, b) = (posed.segs[i].a, posed.segs[i].b);
                    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                    let u = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
                    ((p[0] - a[0] - dx * u).powi(2) + (p[1] - a[1] - dy * u).powi(2)).sqrt()
                })
                .collect();
            let m = d.iter().cloned().fold(f32::MAX, f32::min);
            let mut w: Vec<(usize, f32)> = ids.iter().zip(&d).map(|(&i, &v)| (i, (-(v - m) / tau).exp())).filter(|v| v.1 > 0.06).collect();
            let s: f32 = w.iter().map(|v| v.1).sum();
            w.iter_mut().for_each(|v| v.1 /= s);
            w
        })
        .collect()
}

pub struct Shade {
    pub light: Vec3,
    pub source: Vec3,
    pub strength: f32,
    pub sin_pitch: f32,
}

fn lambert(n: Vec3, l: Vec3) -> f32 {
    (n.dot(l) * 0.6 + 0.4).max(0.0)
}

fn main_seg(w: &[(usize, f32)]) -> usize {
    w.iter().max_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |v| v.0)
}

/// Atualiza o degrau de luz de cada texel. Histerese no espaço do objeto: a luz só muda
/// de degrau quando passa com folga do limiar, o que evita pixels piscando.
pub fn advance(g: &PartGeo, sk: &[Vec<(usize, f32)>], xf: &[Xf], sh: &Shade, hist: &mut [i8]) {
    for (k, t) in g.tex.iter().enumerate() {
        let n0 = Vec3::from(t.n);
        let n = xf[main_seg(&sk[k])].r * n0;
        let want = sh.strength * (lambert(n, sh.light) - lambert(n0, sh.source)) * 4.2;
        if (want - hist[k] as f32).abs() > 0.72 {
            hist[k] = want.round().clamp(-3.0, 3.0) as i8;
        }
    }
}

/// Desenha uma parte na grade 4×. `steps`: degrau de luz por texel. `face`: quanto o tronco
/// está de frente; de costas, a ordem das camadas se inverte (a capa passa à frente).
/// `atras`: braço esquerdo e direito cuja mão recuou para trás do corpo neste quadro.
#[allow(clippy::too_many_arguments)]
pub fn splat(l: &mut Layer, c: &Canvas, g: &PartGeo, sk: &[Vec<(usize, f32)>], posed: &Posed, f: usize, pal: &Palette, steps: &[i8], sin_pitch: f32, atras: [bool; 2]) {
    let s = SS as f32;
    let xf = &posed.xf[f];
    let order = g.z * 4.0 * if posed.face[f] < 0.0 { posed.face[f].min(-0.35) } else { posed.face[f].max(0.35) };
    // Tecido não atravessa o corpo: a capa não vem para a frente nem a saia vai para trás.
    let (near, far) = if g.z < 0.0 { (1.0, -9.0) } else { (9.0, -1.0) };
    for (k, t) in g.tex.iter().enumerate() {
        let w = &sk[k];
        let seg = main_seg(w);
        let dono = seg.min(u8::MAX as usize) as u8;
        // Do cotovelo para baixo, o braço que recua fica atrás do tronco e das pernas (e à frente
        // da capa). O de cima não muda de camada: o ombro continua inteiro.
        let baixo = |a: Bone, m: Bone| seg == a as usize || seg == m as usize;
        let recua = atras[0] && baixo(Bone::ForearmL, Bone::HandL) || atras[1] && baixo(Bone::ForearmR, Bone::HandR);
        let order = if recua { order.min(-2.4) } else { order };
        let r = xf[seg].r;
        let n = r * Vec3::from(t.n);
        let shift = steps[k] as i32;
        let turned = n.z < -0.05 && (r * Vec3::Z).z < 0.0;
        let still = w.iter().all(|v| xf[v.0].r.w.abs() > 0.99999);
        let (gx, gy) = ((t.x - g.area.x0) as usize * SS, (t.y - g.area.y0) as usize * SS);
        for sy in 0..SS {
            for sx in 0..SS {
                let i = g.hi.px[(gy + sy) * g.hi.w + gx + sx];
                if i == 0 {
                    continue;
                }
                let p2 = [t.x as f32 + (sx as f32 + 0.5) / s, t.y as f32 + (sy as f32 + 0.5) / s];
                let x0 = up(p2);
                let idx = pal.shift(i, t.ramp, shift - turned as i32);
                for back in [false, true] {
                    let z = if back { -t.z } else { t.z };
                    let xr = Vec3::new(x0.x, x0.y, z);
                    let mut x = Vec3::ZERO;
                    let mut hard = 0.0;
                    for &(b, a) in w {
                        let q = xf[b].at(xr);
                        x += q * a;
                        hard += a * posed.segs[b].carrier.map_or(q.z, |k| {
                            let h = xf[k].at(xr).z;
                            h + (q.z - h).clamp(far, near)
                        });
                    }
                    // Projeção: no repouso cai exatamente no pixel original; a inclinação da câmera
                    // só age sobre o deslocamento em profundidade.
                    let py = -x.y + (x.z - z) * sin_pitch;
                    let (fx, fy) = ((x.x + c.ox as f32) * s, (py + c.oy as f32) * s);
                    let (ix, iy) = (fx.floor() as i32, fy.floor() as i32);
                    let d = order + hard;
                    l.put(ix, iy, d, idx, t.lone, dono);
                    if !still {
                        // Tapa furos da rotação com prioridade menor.
                        l.put(ix + 1, iy, d - 0.35, idx, t.lone, dono);
                        l.put(ix, iy + 1, d - 0.35, idx, t.lone, dono);
                        l.put(ix + 1, iy + 1, d - 0.5, idx, t.lone, dono);
                    }
                    if still && !turned {
                        break; // parte parada: o verso nunca aparece
                    }
                }
            }
        }
    }
}

/// Voto de maioria por célula nativa. Subpixels centrais valem o dobro, o que evita
/// linhas engrossando quando caem entre duas células.
///
/// Devolve também o segmento que ficou visível em cada pixel.
pub fn resolve(l: &Layer, c: &Canvas, pal: &Palette) -> (Sprite, Vec<u8>) {
    let mut out = Sprite::new(c.w, c.h);
    let mut lone = vec![false; c.w * c.h];
    let mut dono = vec![u8::MAX; c.w * c.h];
    for y in 0..c.h {
        for x in 0..c.w {
            let mut v = [0u16; 256];
            let mut seen: Vec<u8> = Vec::with_capacity(8);
            let mut full = 0;
            let mut ln = 0;
            for sy in 0..SS {
                for sx in 0..SS {
                    let k = (y * SS + sy) * l.w + x * SS + sx;
                    let q = if (1..SS - 1).contains(&sx) && (1..SS - 1).contains(&sy) { 2 } else { 1 };
                    let i = l.idx[k];
                    if i != 0 {
                        full += q;
                        if v[i as usize] == 0 {
                            seen.push(i);
                        }
                        v[i as usize] += q;
                        ln += l.lone[k] as u16 * q;
                    }
                }
            }
            if full >= 10 {
                // Empate: fica o mais escuro, que costuma ser linha de contorno.
                let b = seen.iter().copied().max_by(|&a, &b| v[a as usize].cmp(&v[b as usize]).then(pal.luma(b).total_cmp(&pal.luma(a)))).unwrap();
                out.px[y * c.w + x] = b;
                lone[y * c.w + x] = ln >= 8;
                // Dono: o segmento do subpixel mais central entre os que têm a cor vencedora.
                let centro = [(1, 1), (2, 1), (1, 2), (2, 2)];
                let k = |sx: usize, sy: usize| (y * SS + sy) * l.w + x * SS + sx;
                dono[y * c.w + x] = centro
                    .into_iter()
                    .chain((0..SS * SS).map(|q| (q % SS, q / SS)))
                    .find(|&(sx, sy)| l.idx[k(sx, sy)] == b)
                    .map_or(u8::MAX, |(sx, sy)| l.dono[k(sx, sy)]);
            }
        }
    }
    clean(&mut out, &lone, pal);
    ilhas(&mut out, &lone);
    (out, dono)
}

/// Papel do segmento ao resolver quem tapa quem.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Papel {
    Resto,
    /// Cabeça e o que pende dela.
    Cabeca,
    /// Pernas e quadril, com o tecido que pende deles.
    Perna,
    /// Braço do lado 0 (esquerdo) ou 1 (direito); `true` = de cima, junto ao ombro.
    Braco(u8, bool),
}

/// Lascas de braço: o braço passa por trás do corpo e um pedaço da mão reaparece sozinho, entre as
/// pernas, por cima da coxa ou como um filete ao lado dela. Está certo na geometria e errado no desenho: solta do braço, a mão
/// não se lê. Devolve os pixels a refazer sem os braços. `lado_min`: largura a partir da qual o
/// pedaço ainda se lê como mão. `livre`: mão esquerda e direita sem objeto; na que segura algo, o
/// cabo separa os dedos do resto e eles não são lasca.
pub fn lascas(s: &Sprite, dono: &[u8], papel: &[Papel], livre: [bool; 2], lado_min: usize) -> Vec<usize> {
    let de = |i: usize| if s.px[i] == 0 { Papel::Resto } else { papel.get(dono[i] as usize).copied().unwrap_or(Papel::Resto) };
    let mut fora = vec![];
    for lado in [0u8, 1].into_iter().filter(|&l| livre[l as usize]) {
        let meu = |i: usize| matches!(de(i), Papel::Braco(l, _) if l == lado);
        let mut visto = vec![false; s.px.len()];
        let mut grupos: Vec<Vec<usize>> = vec![];
        for i in 0..s.px.len() {
            if visto[i] || !meu(i) {
                continue;
            }
            visto[i] = true;
            let (mut l, mut k) = (vec![i], 0);
            while k < l.len() {
                let (x, y) = ((l[k] % s.w) as i32, (l[k] / s.w) as i32);
                for (dx, dy) in pf_core::N8 {
                    if s.opaque(x + dx, y + dy) {
                        let j = (y + dy) as usize * s.w + (x + dx) as usize;
                        if !visto[j] && meu(j) {
                            visto[j] = true;
                            l.push(j);
                        }
                    }
                }
                k += 1;
            }
            grupos.push(l);
        }
        // O pedaço que continua preso ao ombro é o braço; sem ombro à vista, vale o maior.
        let Some(preso) = (0..grupos.len()).max_by_key(|&g| (grupos[g].iter().filter(|&&i| matches!(de(i), Papel::Braco(_, true))).count(), grupos[g].len())) else { continue };
        for (_, g) in grupos.iter().enumerate().filter(|(k, _)| *k != preso) {
            // Cercado: na mesma linha há perna dos dois lados do pedaço.
            let cercado = g.iter().filter(|&&i| {
                let y = i / s.w * s.w;
                (y..i).any(|j| de(j) == Papel::Perna) && (i + 1..y + s.w).any(|j| de(j) == Papel::Perna)
            });
            // Filete: fino demais para caber um quadrado de `lado_min` pixels.
            let meus: std::collections::HashSet<usize> = g.iter().copied().collect();
            let filete = !g.iter().any(|&i| (0..lado_min).all(|y| (0..lado_min).all(|x| meus.contains(&(i + y * s.w + x)))));
            if filete || cercado.count() * 10 >= g.len() * 7 {
                fora.extend(g);
            }
        }
    }
    fora
}

/// Apaga migalhas: grupos de até 4 pixels desligados do corpo que a imagem original não tinha
/// (sobra de contorno que ficou presa à parte errada).
fn ilhas(s: &mut Sprite, lone: &[bool]) {
    let mut visto = vec![false; s.px.len()];
    for i in 0..s.px.len() {
        if visto[i] || s.px[i] == 0 {
            continue;
        }
        visto[i] = true;
        let mut l = vec![i];
        let mut k = 0;
        while k < l.len() {
            let (x, y) = ((l[k] % s.w) as i32, (l[k] / s.w) as i32);
            for (dx, dy) in pf_core::N8 {
                if s.opaque(x + dx, y + dy) {
                    let j = (y + dy) as usize * s.w + (x + dx) as usize;
                    if !visto[j] {
                        visto[j] = true;
                        l.push(j);
                    }
                }
            }
            k += 1;
        }
        if l.len() <= 4 && l.iter().all(|&j| !lone[j]) {
            l.iter().for_each(|&j| s.px[j] = 0);
        }
    }
}

/// Remove pixels órfãos que a pose criou (os que já existiam na imagem ficam) e tampa furos.
fn clean(s: &mut Sprite, lone: &[bool], pal: &Palette) {
    let cur = s.clone();
    for y in 0..s.h as i32 {
        for x in 0..s.w as i32 {
            let v = cur.get(x, y);
            let nb: Vec<u8> = pf_core::N8.iter().map(|&(dx, dy)| cur.get(x + dx, y + dy)).collect();
            let n4 = pf_core::N4.iter().filter(|&&(dx, dy)| cur.opaque(x + dx, y + dy)).count();
            let solid: Vec<u8> = nb.iter().copied().filter(|&q| q != 0).collect();
            if v == 0 {
                if n4 == 4 {
                    s.set(x, y, common(&solid, pal, solid[0]));
                }
            } else if solid.is_empty() || (n4 == 0 && solid.len() <= 1) {
                if !lone[y as usize * s.w + x as usize] {
                    s.set(x, y, 0);
                }
            } else if !solid.contains(&v) && !lone[y as usize * s.w + x as usize] {
                s.set(x, y, common(&solid, pal, v));
            }
        }
    }
}

/// Cor mais frequente entre os vizinhos; no empate, a mais parecida com `v`.
fn common(nb: &[u8], pal: &Palette, v: u8) -> u8 {
    let lv = pal.luma(v);
    nb.iter().copied().max_by(|&a, &b| {
        let c = |q: u8| nb.iter().filter(|&&n| n == q).count();
        c(a).cmp(&c(b)).then((pal.luma(b) - lv).abs().total_cmp(&(pal.luma(a) - lv).abs()))
    }).unwrap_or(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lasca_e_so_o_pedaco_solto_da_mao_livre() {
        // Desenho em letras: O = ombro, b = antebraço ou mão, p = perna, . = vazio.
        let ler = |d: &[&str]| {
            let (w, h) = (d[0].len(), d.len());
            let mut s = Sprite::new(w, h);
            let mut dono = vec![u8::MAX; w * h];
            for (i, c) in d.iter().flat_map(|l| l.chars()).enumerate() {
                if let Some(k) = "Obp".find(c) {
                    s.px[i] = k as u8 + 1;
                    dono[i] = k as u8;
                }
            }
            (s, dono)
        };
        let papel = [Papel::Braco(0, true), Papel::Braco(0, false), Papel::Perna];
        let conta = |d: &[&str], livre: bool| { let (s, o) = ler(d); lascas(&s, &o, &papel, [livre, true], 3).len() };
        let entre = ["OOO.........", "OOO.........", "............", ".pppp..pppp.", ".pppp..pppp.", ".ppp.bb.ppp.", ".ppp.bb.ppp.", ".ppp....ppp."];
        assert_eq!(conta(&entre, true), 4, "pedaço de mão entre as pernas");
        assert_eq!(conta(&entre, false), 0, "mão que segura algo: são os dedos em volta do cabo");
        let filete = ["OOO.........", "OOO.........", "............", ".pppp..ppppb", ".pppp..ppppb", ".ppp....pppb", ".ppp....ppp.", ".ppp....ppp."];
        assert_eq!(conta(&filete, true), 3, "filete ao lado da coxa");
        let inteira = ["OOO.........", "OOO.........", "............", ".pppp.pppbbb", ".pppp.pppbbb", ".ppp...ppbbb", ".ppp...ppp..", ".ppp...ppp.."];
        assert_eq!(conta(&inteira, true), 0, "a mão inteira que reaparece fora do corpo fica");
        let presa = ["OOO.........", "OOO.........", "bbbbbbbb....", ".pppp.bppp..", ".pppp.bppp..", ".ppp..b.ppp.", ".ppp....ppp.", ".ppp....ppp."];
        assert_eq!(conta(&presa, true), 0, "ligada ao ombro, é o braço");
    }
}
