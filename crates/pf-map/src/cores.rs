//! Paletas da paisagem: rampas por material e hora do dia. É o único lugar onde cor
//! é calculada; depois daqui só circulam índices.
use pf_core::{color::{oklab, oklab_to_rgb, parse_hex}, Palette, Res, Rgb, Sprite};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hora {
    Amanhecer,
    Dia,
    Entardecer,
    Noite,
}
impl Hora {
    pub fn ler(s: &str) -> Res<Hora> {
        Ok(match s {
            "amanhecer" => Hora::Amanhecer,
            "dia" => Hora::Dia,
            "entardecer" | "" => Hora::Entardecer,
            "noite" => Hora::Noite,
            _ => return Err(format!("hora desconhecida: '{s}' (use amanhecer, dia, entardecer ou noite)")),
        })
    }
}

/// Índices por material, do escuro ao claro (o céu vai do alto ao horizonte).
pub struct Cores {
    pub ceu: Vec<u8>,
    pub halo: Vec<u8>,
    pub neve: Vec<u8>,
    pub rocha: Vec<u8>,
    pub verde: Vec<u8>,
    pub flor: Vec<u8>,
    pub madeira: Vec<u8>,
    pub telha: Vec<u8>,
    pub agua: Vec<u8>,
    pub casca: Vec<u8>,
    pub areia: Vec<u8>,
    pub luz: Vec<u8>,
}

pub fn rgb(h: &str) -> Rgb {
    parse_hex(h).expect("hex valido")
}

/// Luz da hora sobre a cor do material.
fn banho(h: Hora, c: Rgb) -> Rgb {
    let [l, a, b] = oklab(c);
    oklab_to_rgb(match h {
        Hora::Entardecer => return c,
        Hora::Dia => [(l * 1.03 + 0.012).min(0.99), a * 1.02 - 0.004, b * 1.05 + 0.004],
        Hora::Amanhecer => [l * 0.97 + 0.02, a * 0.92 + 0.012, b * 0.92 - 0.002],
        Hora::Noite => [l * 0.60 + 0.035, a * 0.55 - 0.002, b * 0.55 - 0.035],
    })
}

pub fn montar(h: Hora) -> (Palette, Cores) {
    let mut p = Palette::default();
    let mut add = |nome: &str, hs: &[&str], h: Option<Hora>| -> Vec<u8> {
        let cs: Vec<Rgb> = hs.iter().map(|x| h.map_or(rgb(x), |h| banho(h, rgb(x)))).collect();
        let k = p.add_ramp(nome, &cs, 0.004);
        p.ramps[k].idx.clone()
    };
    let (ceu, halo): (&[&str], &[&str]) = match h {
        Hora::Entardecer => (&["46557a", "69728c", "8d8c93", "b0adb0", "f4b8a0", "fccf9f"], &["c5c4ca", "dedce0", "ffffff"]),
        Hora::Amanhecer => (&["39457c", "605f9c", "967ba8", "d294aa", "f8bb9b", "fde2ab"], &["f9cfa0", "fdf0c8", "ffffff"]),
        Hora::Dia => (&["2c68bb", "448ad4", "68abe4", "92c9ef", "bce1f4", "e2f3f2"], &["cfeaf4", "f2f8ec", "ffffff"]),
        Hora::Noite => (&["0c0f2c", "131a42", "1c285a", "293a74", "3b528b", "5672a0"], &["3f5790", "8398bf", "f6f2da"]),
    };
    let ceu = add("ceu", ceu, None);
    let halo = add("halo", halo, None);
    let m = Some(h);
    let neve = add("neve", &["4b5c7c", "62779f", "97a5bf", "d3d3d8", "f8f6f2"], m);
    let rocha = add("rocha", &["14161f", "373944", "68666d", "9d9693", "d6ccbe"], m);
    let verde = add("verde", &["0e2a2d", "145a3c", "2b8a34", "6eb32c", "bcdc4c"], m);
    let flor = add("flor", &["14161f", "2a2c62", "7c1d54", "e0316d", "ff74a6", "ffc3d6"], m);
    let madeira = add("madeira", &["14161f", "593326", "a9642e", "e8aa5c"], m);
    let telha = add("telha", &["14161f", "2b3347", "4b5c7c", "8093b6"], m);
    // De dia e ao amanhecer a água pega a cor do céu; nas outras horas, a da serra.
    let agua = match h {
        Hora::Dia => add("agua", &["1c4a85", "2965a8", "3a82c3", "63a8dc", "e0f7f4"], None),
        Hora::Amanhecer => add("agua", &["343f6e", "4a578a", "6f76a4", "a398bd", "fdebc9"], None),
        _ => add("agua", &["232f47", "364663", "4b5c7c", "62779f", "bfe4ea"], m),
    };
    let casca = add("casca", &["14161f", "593326", "a78464", "dfc29a"], m);
    let areia = add("areia", &["5a3a4a", "9a5b4c", "cf8d57", "ecbd78", "fbe3a8"], m);
    let luz = add("luz", &["ff9b3d", "ffdf7a"], None);
    (p, Cores { ceu, halo, neve, rocha, verde, flor, madeira, telha, agua, casca, areia, luz })
}

/// Tira da paleta o que nenhum sprite usa e renumera tudo (paleta fechada de verdade).
pub fn compactar(p: &mut Palette, ss: &mut [&mut Sprite]) {
    let mut usa = [false; 256];
    for s in ss.iter() {
        for &v in &s.px {
            usa[v as usize] = true;
        }
    }
    let mut novo = [0u8; 256];
    let mut cols = vec![p.colors[0]];
    for i in 1..p.colors.len() {
        if usa[i] {
            novo[i] = cols.len() as u8;
            cols.push(p.colors[i]);
        }
    }
    for s in ss.iter_mut() {
        for v in s.px.iter_mut() {
            *v = novo[*v as usize];
        }
    }
    p.colors = cols;
    for r in p.ramps.iter_mut() {
        r.idx = r.idx.iter().map(|&i| novo[i as usize]).filter(|&i| i != 0).collect();
    }
    p.ramps.retain(|r| !r.idx.is_empty());
}
