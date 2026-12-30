//! Cena viva: água, folhagem, pétalas e cintilação sobre uma imagem já convertida.
//! Tudo em loop perfeito e só com cores da paleta: nenhum pixel é misturado, apenas trocado de
//! lugar ou de degrau na rampa.

use pf_core::dither::{hash, noise};
use pf_core::{color, Anim, Frame, Palette, Res, Sprite};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

fn um() -> f32 {
    1.0
}

/// Uma parte da imagem que se mexe.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Regiao {
    /// agua | folhas | petalas | cintila
    pub tipo: String,
    /// Polígono em pixels nativos; vazio = imagem inteira.
    pub area: Vec<[f32; 2]>,
    /// Só mexe nestas cores (hex; vale a mais próxima da paleta). Vazio = todas.
    /// Em `petalas`, são as cores das pétalas.
    pub cores: Vec<String>,
    #[serde(default = "um")]
    pub forca: f32,
    /// `petalas`: quantidade no ar ao mesmo tempo.
    pub n: usize,
    /// `petalas`: deslocamento em px por quadro.
    pub vento: [f32; 2],
    pub semente: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Viva {
    pub quadros: usize,
    pub ms: u32,
    pub regioes: Vec<Regiao>,
}
impl Default for Viva {
    fn default() -> Self {
        Viva { quadros: 16, ms: 110, regioes: vec![] }
    }
}

fn dentro(p: &[[f32; 2]], x: f32, y: f32) -> bool {
    if p.len() < 3 {
        return true;
    }
    let mut d = false;
    let mut j = p.len() - 1;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[j]);
        if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
            d = !d;
        }
        j = i;
    }
    d
}

pub fn animar_cena(base: &Sprite, pal: &Palette, v: &Viva) -> Res<Anim> {
    let n = v.quadros;
    if !(2..=64).contains(&n) {
        return Err("quadros: use de 2 a 64".into());
    }
    let (w, h) = (base.w as i32, base.h as i32);
    let mut quadros: Vec<Sprite> = vec![base.clone(); n];
    for (ri, r) in v.regioes.iter().enumerate() {
        let sem = r.semente.wrapping_add(ri as u32 * 977);
        let cores: Vec<u8> = r
            .cores
            .iter()
            .map(|c| color::parse_hex(c).map(|c| pal.nearest(c)).ok_or_else(|| format!("cor inválida: {c}")))
            .collect::<Res<_>>()?;
        let masc: Vec<bool> = (0..base.px.len())
            .map(|i| {
                let (x, y) = (i as i32 % w, i as i32 / w);
                let p = base.px[i];
                p != 0 && (r.tipo == "petalas" || cores.is_empty() || cores.contains(&p)) && dentro(&r.area, x as f32 + 0.5, y as f32 + 0.5)
            })
            .collect();
        let em = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && masc[(y * w + x) as usize];
        match r.tipo.as_str() {
            "agua" | "folhas" | "cintila" => {
                for (f, q) in quadros.iter_mut().enumerate() {
                    let t = f as f32 / n as f32 * TAU;
                    let antes = q.clone();
                    for y in 0..h {
                        for x in 0..w {
                            if !em(x, y) {
                                continue;
                            }
                            let (dx, dy) = match r.tipo.as_str() {
                                // Cada linha da água escorrega sozinha: ondas curtas perto, longas longe.
                                "agua" => ((1.25 * r.forca * (t + y as f32 * 1.1 + 0.8 * (y as f32 * 0.37).sin()).sin()).round() as i32, 0),
                                // Rajada que atravessa a copa: vizinhos se movem quase juntos.
                                "folhas" => {
                                    let fase = t + 5.0 * noise(x as f32 * 0.035, y as f32 * 0.05, sem) - x as f32 * 0.02;
                                    let s = fase.sin() + 0.45 * (2.0 * fase + 1.3).sin();
                                    ((0.95 * r.forca * s).round() as i32, (0.55 * r.forca * (fase + 1.9).sin()).round() as i32)
                                }
                                _ => (0, 0),
                            };
                            // Origem fora da região: fica o pixel original, sem buraco.
                            let mut c = if em(x + dx, y + dy) { antes.get(x + dx, y + dy) } else { antes.get(x, y) };
                            if r.tipo != "folhas" {
                                // Reflexos acendem e apagam em traços horizontais.
                                let (bx, larg) = (x / 3, hash(x / 9, y, sem ^ 5) * 0.5 + 0.5);
                                let a = hash(bx, y, sem);
                                if a > 1.0 - 0.10 * r.forca * larg {
                                    let k = (f as i32 + (hash(bx, y, sem ^ 77) * n as f32) as i32) % n as i32;
                                    let sobe = match k { 0 | 3 => 1, 1 | 2 => 2, _ => 0 };
                                    c = pal.shift(c, None, sobe);
                                }
                            }
                            q.set(x, y, c);
                        }
                    }
                }
            }
            "petalas" => {
                if cores.is_empty() {
                    return Err("petalas: informe 'cores'".into());
                }
                let vento = if r.vento == [0.0, 0.0] { [-1.0, 0.7] } else { r.vento };
                // Pontos de partida: pixels da região com alguma das cores pedidas.
                let mut fonte: Vec<(i32, i32)> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|&(x, y)| em(x, y) && cores.contains(&base.get(x, y))).collect();
                if fonte.is_empty() {
                    fonte = (0..w).map(|x| (x, 0)).collect();
                }
                let voltas = 4usize;
                for i in 0..(r.n.max(1)).div_ceil(voltas) {
                    let a = |k: u32| hash(i as i32, k as i32, sem ^ 0x51);
                    let p0 = fonte[((a(0) * fonte.len() as f32) as usize).min(fonte.len() - 1)];
                    let vel = [vento[0] * (0.7 + 0.7 * a(1)), vento[1] * (0.7 + 0.7 * a(2))];
                    let (fase, amp, giro) = (a(3) * TAU, 1.5 + 3.0 * a(4), a(5) * 6.0);
                    for (f, q) in quadros.iter_mut().enumerate() {
                        // Várias cópias defasadas de uma volta: no fim do loop, uma assume o lugar da outra.
                        for j in 0..voltas {
                            let t = (f + j * n) as f32 + a(6) * n as f32;
                            if t >= (voltas * n) as f32 {
                                continue;
                            }
                            let x = p0.0 as f32 + vel[0] * t + amp * (t * 0.22 + fase).sin();
                            let y = p0.1 as f32 + vel[1] * t + amp * 0.35 * (t * 0.44 + fase).cos();
                            let (x, y) = (x.round() as i32, y.round() as i32);
                            let forma = ((t * 0.35 + giro) as usize) % 4;
                            let clara = cores[(i + 1) % cores.len()];
                            let escura = cores[i % cores.len()];
                            let px: &[(i32, i32, bool)] = match forma {
                                0 => &[(0, 0, true), (1, 0, false)],
                                1 => &[(0, 0, true), (1, 1, false)],
                                2 => &[(0, 0, true)],
                                _ => &[(0, 0, true), (0, 1, false)],
                            };
                            for &(dx, dy, c) in px {
                                if q.opaque(x + dx, y + dy) {
                                    q.set(x + dx, y + dy, if c { clara } else { escura });
                                }
                            }
                        }
                    }
                }
            }
            o => return Err(format!("região '{o}' desconhecida; use agua, folhas, petalas ou cintila")),
        }
    }
    Ok(Anim {
        name: "viva".into(),
        frames: quadros.into_iter().map(|sprite| Frame { sprite, ms: v.ms }).collect(),
        looped: true,
        events: vec![],
        pivot: (w / 2, h),
        speed_px_s: 0.0,
        source: "procedural".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cena() -> (Sprite, Palette) {
        let mut p = Palette::from_colors(&[[20, 30, 60], [50, 80, 130], [120, 160, 210], [230, 240, 250], [200, 40, 90], [250, 110, 160]]);
        p.build_ramps();
        let mut s = Sprite::new(80, 60);
        for y in 0..60 {
            for x in 0..80 {
                s.set(x, y, if y > 40 { 1 + (hash(x / 4, y, 3) * 2.0) as u8 } else if (x - 60).pow(2) + (y - 14).pow(2) < 90 { 5 + (hash(x, y, 9) * 2.0) as u8 } else { 4 });
            }
        }
        (s, p)
    }

    #[test]
    fn so_paleta_loop_e_o_resto_parado() {
        let (s, p) = cena();
        let v = Viva {
            quadros: 12,
            ms: 100,
            regioes: vec![
                Regiao { tipo: "agua".into(), area: vec![[0.0, 41.0], [80.0, 41.0], [80.0, 60.0], [0.0, 60.0]], forca: 1.0, ..Default::default() },
                Regiao { tipo: "folhas".into(), cores: vec!["#c8285a".into(), "#fa6ea0".into()], forca: 1.0, ..Default::default() },
            ],
        };
        let a = animar_cena(&s, &p, &v).unwrap();
        assert_eq!(a.frames.len(), 12);
        let mudou = |a: &Sprite, b: &Sprite| a.px.iter().zip(&b.px).filter(|(x, y)| x != y).count();
        // A emenda do loop não pode saltar mais que os passos internos.
        let passos: Vec<usize> = (0..11).map(|i| mudou(&a.frames[i].sprite, &a.frames[i + 1].sprite)).collect();
        let emenda = mudou(&a.frames[11].sprite, &a.frames[0].sprite);
        assert!(passos.iter().sum::<usize>() > 50, "cena parada");
        assert!(emenda as f32 <= *passos.iter().max().unwrap() as f32 * 1.25, "emenda {emenda} vs {passos:?}");
        for f in &a.frames {
            assert!(f.sprite.px.iter().all(|&c| c > 0 && (c as usize) < p.colors.len()));
            // Céu intacto.
            for x in 0..40 {
                assert_eq!(f.sprite.get(x, 10), 4);
            }
        }
    }

    #[test]
    fn petalas_voam_e_erros_sao_claros() {
        let (s, p) = cena();
        let r = |tipo: &str, cores: Vec<String>| Viva { regioes: vec![Regiao { tipo: tipo.into(), cores, n: 12, forca: 1.0, ..Default::default() }], ..Default::default() };
        let a = animar_cena(&s, &p, &r("petalas", vec!["#fa6ea0".into()])).unwrap();
        assert!(a.frames.iter().all(|f| f.sprite != s));
        assert!(animar_cena(&s, &p, &r("petalas", vec![])).is_err());
        assert!(animar_cena(&s, &p, &r("lava", vec![])).unwrap_err().contains("lava"));
    }
}
