//! Recorte fino do personagem: junta um palpite de máscara (rede ou polígono), o esqueleto
//! (onde o corpo certamente está) e as cores da própria imagem num corte de grafo mínimo
//! ("GrabCut", Rother et al., 2004). Serve para fotos com fundo real.

use crate::redraw::shrink;
use pf_core::color::oklab;
use pf_core::{Rgba, N8};
use rayon::prelude::*;

/// Membro do corpo em pixels da imagem: pontas, raio de certeza e raio máximo plausível.
#[derive(Clone, Copy, Debug)]
pub struct Membro {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub certo: f32,
    pub limite: f32,
}

fn dist_seg(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
    ((p[0] - a[0] - dx * t).powi(2) + (p[1] - a[1] - dy * t).powi(2)).sqrt()
}

struct Mistura {
    g: Vec<([f32; 3], [f32; 3], f32)>, // média, 1/variância, ln(peso / desvio)
}

impl Mistura {
    fn nova(px: &[[f32; 3]], k: usize) -> Mistura {
        if px.is_empty() {
            return Mistura { g: vec![([0.5, 0.0, 0.0], [1.0; 3], -8.0)] };
        }
        // Sementes espalhadas por distância, depois k-médias.
        let d2 = |a: [f32; 3], b: [f32; 3]| (a[0] - b[0]).powi(2) + 3.0 * ((a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2));
        let passo = (px.len() / 3000).max(1);
        let am: Vec<[f32; 3]> = px.iter().copied().step_by(passo).collect();
        let mut c = vec![am[am.len() / 2]];
        while c.len() < k {
            let f = am.iter().max_by(|a, b| c.iter().map(|&q| d2(**a, q)).fold(f32::MAX, f32::min).total_cmp(&c.iter().map(|&q| d2(**b, q)).fold(f32::MAX, f32::min))).unwrap();
            c.push(*f);
        }
        let mut dono = vec![0usize; am.len()];
        for _ in 0..8 {
            for (o, &p) in dono.iter_mut().zip(&am) {
                *o = (0..c.len()).min_by(|&a, &b| d2(p, c[a]).total_cmp(&d2(p, c[b]))).unwrap();
            }
            for (j, c) in c.iter_mut().enumerate() {
                let (mut s, mut n) = ([0.0f32; 3], 0.0);
                for (&o, p) in dono.iter().zip(&am) {
                    if o == j {
                        (0..3).for_each(|q| s[q] += p[q]);
                        n += 1.0;
                    }
                }
                if n > 0.0 {
                    *c = s.map(|v| v / n);
                }
            }
        }
        let g = (0..c.len())
            .filter_map(|j| {
                let m: Vec<&[f32; 3]> = dono.iter().zip(&am).filter(|(o, _)| **o == j).map(|(_, p)| p).collect();
                if m.is_empty() {
                    return None;
                }
                let n = m.len() as f32;
                let v: [f32; 3] = std::array::from_fn(|q| m.iter().map(|p| (p[q] - c[j][q]).powi(2)).sum::<f32>() / n + if q == 0 { 9e-4 } else { 1.5e-4 });
                let ln = (n / am.len() as f32).ln() - 0.5 * (v[0] * v[1] * v[2]).ln();
                Some((c[j], v.map(|x| 1.0 / x), ln))
            })
            .collect();
        Mistura { g }
    }
    fn custo(&self, p: [f32; 3]) -> f32 {
        let m = self
            .g
            .iter()
            .map(|(c, iv, ln)| ln - 0.5 * (0..3).map(|q| (p[q] - c[q]).powi(2) * iv[q]).sum::<f32>())
            .fold(f32::MIN, f32::max);
        -m.max(-14.0)
    }
}

/// Corte mínimo em grade de 8 vizinhos (Dinic). `t` > 0 puxa para o personagem.
fn corte_minimo(w: usize, h: usize, mut t: Vec<f32>, mut cap: Vec<[f32; 8]>) -> Vec<bool> {
    let n = w * h;
    const E: f32 = 1e-4;
    let viz = |i: usize, d: usize| -> Option<usize> {
        let (x, y) = ((i % w) as i32 + N8[d].0, (i / w) as i32 + N8[d].1);
        (x >= 0 && y >= 0 && x < w as i32 && y < h as i32).then(|| y as usize * w + x as usize)
    };
    let mut nivel = vec![-1i32; n];
    loop {
        nivel.fill(-1);
        let mut fila: Vec<usize> = (0..n).filter(|&i| t[i] > E).collect();
        fila.iter().for_each(|&i| nivel[i] = 0);
        let (mut k, mut achou) = (0, false);
        while k < fila.len() {
            let i = fila[k];
            k += 1;
            if t[i] < -E {
                achou = true;
                continue;
            }
            for d in 0..8 {
                if cap[i][d] > E {
                    if let Some(j) = viz(i, d) {
                        if nivel[j] < 0 {
                            nivel[j] = nivel[i] + 1;
                            fila.push(j);
                        }
                    }
                }
            }
        }
        if !achou {
            return nivel.iter().map(|&l| l >= 0).collect();
        }
        let mut it = vec![0u8; n];
        let fontes: Vec<usize> = (0..n).filter(|&i| t[i] > E).collect();
        for s in fontes {
            'fonte: while t[s] > E {
                let mut via: Vec<(usize, usize)> = vec![];
                let mut i = s;
                loop {
                    if t[i] < -E {
                        let f = via.iter().map(|&(a, d)| cap[a][d]).fold(t[s].min(-t[i]), f32::min);
                        t[s] -= f;
                        t[i] += f;
                        for &(a, d) in &via {
                            cap[a][d] -= f;
                            let j = viz(a, d).unwrap();
                            cap[j][7 - d] += f;
                        }
                        break;
                    }
                    let mut foi = false;
                    while it[i] < 8 {
                        let d = it[i] as usize;
                        if cap[i][d] > E {
                            if let Some(j) = viz(i, d) {
                                if nivel[j] == nivel[i] + 1 {
                                    via.push((i, d));
                                    i = j;
                                    foi = true;
                                    break;
                                }
                            }
                        }
                        it[i] += 1;
                    }
                    if !foi {
                        nivel[i] = -2;
                        match via.pop() {
                            Some((a, _)) => {
                                it[a] += 1;
                                i = a;
                            }
                            None => break 'fonte,
                        }
                    }
                }
            }
        }
    }
}

/// `palpite`: 0..1 por pixel da imagem. Devolve a máscara no tamanho da imagem.
pub fn refinar(im: &Rgba, palpite: &[f32], membros: &[Membro]) -> Vec<bool> {
    let k = (im.w.max(im.h) as f32 / 260.0).max(1.0);
    let (w, h) = (((im.w as f32 / k) as usize).max(4), ((im.h as f32 / k) as usize).max(4));
    let s = shrink(im, w, h);
    let (fx, fy) = (im.w as f32 / w as f32, im.h as f32 / h as f32);
    let lab: Vec<[f32; 3]> = s.px.iter().map(|p| oklab([p[0], p[1], p[2]])).collect();
    // Palpite ajustado pelo esqueleto: certeza no miolo, dúvida crescente longe do corpo.
    let (mut p, mut certo) = (vec![0.0f32; w * h], vec![0i8; w * h]);
    // Perto do corpo a rede pode errar a borda: essa faixa não ensina a cor do fundo.
    let mut faixa = vec![false; w * h];
    for i in 0..w * h {
        let q = [((i % w) as f32 + 0.5) * fx, ((i / w) as f32 + 0.5) * fy];
        let mut v = palpite[((q[1] as usize).min(im.h - 1)) * im.w + (q[0] as usize).min(im.w - 1)];
        if !membros.is_empty() {
            let perto = membros.iter().map(|m| { let d = dist_seg(q, m.a, m.b); (d / m.certo, d / m.limite) }).fold((f32::MAX, f32::MAX), |a, b| (a.0.min(b.0), a.1.min(b.1)));
            faixa[i] = perto.1 < 1.0;
            if perto.0 < 1.0 {
                certo[i] = 1;
            } else if perto.1 > 1.0 {
                v *= (1.0 - (perto.1 - 1.0) * 1.6).clamp(0.03, 1.0);
                if perto.1 > 1.9 {
                    certo[i] = -1;
                }
            } else {
                v = 0.5 + (v - 0.5) * 0.94;
            }
        }
        p[i] = v.clamp(0.03, 0.97);
        if v < 0.02 && certo[i] == 0 {
            certo[i] = -1;
        }
    }
    let mut on: Vec<bool> = p.iter().zip(&certo).map(|(&v, &c)| c > 0 || (c == 0 && v > 0.5)).collect();
    // Diferença média entre vizinhos calibra o custo de cortar numa borda.
    let d2 = |a: [f32; 3], b: [f32; 3]| (a[0] - b[0]).powi(2) + 3.0 * ((a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2));
    let (mut soma, mut n) = (0.0, 0.0);
    for y in 0..h {
        for x in 0..w - 1 {
            soma += d2(lab[y * w + x], lab[y * w + x + 1]);
            n += 1.0;
        }
    }
    let beta = 1.0 / (2.0 * soma / n + 1e-6);
    let cap: Vec<[f32; 8]> = (0..w * h)
        .into_par_iter()
        .map(|i| {
            std::array::from_fn(|d| {
                let (x, y) = ((i % w) as i32 + N8[d].0, (i / w) as i32 + N8[d].1);
                if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                    return 0.0;
                }
                let l = if N8[d].0 != 0 && N8[d].1 != 0 { 0.707 } else { 1.0 };
                9.0 * l * (0.04 + 0.96 * (-beta * d2(lab[i], lab[y as usize * w + x as usize])).exp())
            })
        })
        .collect();
    for _ in 0..3 {
        let sep = |alvo: bool| -> Vec<[f32; 3]> {
            (0..w * h).filter(|&i| on[i] == alvo && (alvo || !faixa[i]) && (certo[i] != 0 || (p[i] - 0.5).abs() > 0.3)).map(|i| lab[i]).collect()
        };
        let (gf, gb) = (Mistura::nova(&sep(true), 6), Mistura::nova(&sep(false), 6));
        let t: Vec<f32> = (0..w * h)
            .into_par_iter()
            .map(|i| match certo[i] {
                1 => 1e3,
                -1 => -1e3,
                _ => (gb.custo(lab[i]) - gf.custo(lab[i])) + 5.0 * (p[i] / (1.0 - p[i])).ln(),
            })
            .collect();
        let novo = corte_minimo(w, h, t, cap.clone());
        let mudou = novo.iter().zip(&on).filter(|(a, b)| a != b).count();
        on = novo;
        if mudou * 500 < w * h {
            break;
        }
    }
    // Vãos entre braço e tronco: com fundo liso, a cor dele é inconfundível mesmo cercada pelo corpo.
    let fundo: Vec<[f32; 3]> = (0..w * h).filter(|&i| !on[i]).map(|i| lab[i]).collect();
    // Cores do corpo só do miolo garantido pelo esqueleto: sobra de chão não se defende sozinha.
    let miolo = certo.iter().filter(|&&c| c > 0).count() > 60;
    let corpo: Vec<[f32; 3]> = (0..w * h).filter(|&i| if miolo { certo[i] > 0 } else { on[i] }).map(|i| lab[i]).collect();
    let (gf, gb) = (Mistura::nova(&corpo, 8), Mistura::nova(&fundo, 6));
    let mut c: Vec<f32> = fundo.iter().map(|&p| gb.custo(p)).collect();
    c.sort_by(f32::total_cmp);
    let liso = c.get(c.len() * 9 / 10).copied().unwrap_or(0.0);
    if std::env::var_os("PF_CORTE").is_some() {
        eprintln!("fundo: custo p90 {liso:.2}");
    }
    if liso < -5.0 {
        let sus: Vec<bool> = (0..w * h).map(|i| on[i] && gb.custo(lab[i]) < liso + 1.0 && gf.custo(lab[i]) > gb.custo(lab[i]) + 1.5).collect();
        for i in 0..w * h {
            // Exige companhia: um brilho isolado no metal não é fundo.
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            let n = N8.iter().filter(|&&(dx, dy)| { let (a, b) = (x + dx, y + dy); a >= 0 && b >= 0 && a < w as i32 && b < h as i32 && (sus[b as usize * w + a as usize] || !on[b as usize * w + a as usize]) }).count();
            // Acima dos ombros ficam enfeites claros (chifres, plumas): ali não se apaga nada.
            let ombro = membros.get(2).map_or(0.0, |m| m.a[1] / fy);
            if sus[i] && n >= 5 && y as f32 > ombro {
                p[i] = -1.0;
            }
        }
        (0..w * h).filter(|&i| p[i] < 0.0).for_each(|i| on[i] = false);
    }
    crate::mask::keep_main(&mut on, w, h, 0.02);
    // Volta ao tamanho original com borda lisa (bilinear + limiar).
    let at = |x: i32, y: i32| on[y.clamp(0, h as i32 - 1) as usize * w + x.clamp(0, w as i32 - 1) as usize] as u8 as f32;
    (0..im.w * im.h)
        .into_par_iter()
        .map(|i| {
            let (u, v) = (((i % im.w) as f32 + 0.5) / fx - 0.5, ((i / im.w) as f32 + 0.5) / fy - 0.5);
            let (x, y) = (u.floor(), v.floor());
            let (a, b) = (u - x, v - y);
            let (x, y) = (x as i32, y as i32);
            (at(x, y) * (1.0 - a) + at(x + 1, y) * a) * (1.0 - b) + (at(x, y + 1) * (1.0 - a) + at(x + 1, y + 1) * a) * b > 0.5
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corrige_palpite_borrado_pela_cor() {
        let (w, h) = (200, 240);
        let mut im = Rgba::new(w, h);
        let mut palpite = vec![0.0; w * h];
        let dentro = |x: usize, y: usize| (70..130).contains(&x) && (40..200).contains(&y);
        for y in 0..h {
            for x in 0..w {
                let r = ((x * 31 + y * 17) % 13) as u8;
                im.px[y * w + x] = if dentro(x, y) { [40 + r, 30 + r, 60 + r, 255] } else { [170 + r, 160 + r, 140 + r, 255] };
                // Palpite deslocado 15 px e com uma mancha errada longe do corpo.
                palpite[y * w + x] = if dentro(x.wrapping_sub(15), y) || (x > 170 && y > 180) { 0.9 } else { 0.1 };
            }
        }
        let m = refinar(&im, &palpite, &[Membro { a: [100.0, 60.0], b: [100.0, 180.0], certo: 8.0, limite: 45.0 }]);
        let erro = (0..w * h).filter(|&i| m[i] != dentro(i % w, i / w)).count();
        assert!(erro < 400, "{erro} pixels errados");
    }
}
