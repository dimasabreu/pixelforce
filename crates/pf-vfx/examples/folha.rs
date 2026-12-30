//! Grava tiras PNG ampliadas 4x para inspeção visual dos efeitos.
//! Uso: cargo run -p pf-vfx --example folha -- [pasta] [base|efeito|efeito@tamanho ...]
use pf_core::color::parse_hex;
use pf_core::io::save_preview;
use pf_core::{Palette, Res, Sprite};
use pf_vfx::*;

/// Paleta do mago de referência: os efeitos têm de casar com ela.
fn mago() -> Palette {
    let h = [
        "#0f0c16", "#181730", "#312c53", "#3d3f52", "#4d7588", "#a5c8a2", "#fbf6e4", "#29151e", "#4f2c27", "#794633", "#75755e", "#735e6e", "#ca5349", "#e4813a", "#ecaa44", "#f6d965",
    ];
    Palette::from_colors(&h.map(|s| parse_hex(s).unwrap()))
}

/// Junta quadros em linhas curtas, para o PNG abrir sem redução.
fn folha(qs: &[Sprite], por_linha: usize) -> Sprite {
    let (w, h) = (qs[0].w + 2, qs[0].h + 2);
    let c = por_linha.min(qs.len()).max(1);
    let mut o = Sprite::new(w * c, h * qs.len().div_ceil(c));
    for (i, q) in qs.iter().enumerate() {
        o.blit(q, ((i % c) * w) as i32 + 1, ((i / c) * h) as i32 + 1);
    }
    o
}

fn salvar(dir: &str, nome: &str, qs: &[Sprite], pal: &Palette) -> Res<()> {
    let por_linha = (340 / (qs[0].w + 2)).max(1);
    let p = format!("{dir}/vfx_{nome}.png");
    save_preview(&p, &folha(qs, por_linha), pal, 4, parse_hex("#1b1a19"))?;
    println!("{p} ({} quadros)", qs.len());
    Ok(())
}

fn base(dir: &str) -> Res<()> {
    let mut pal = mago();
    let fogo = ensure_ramp(&mut pal, "fogo")?;
    let arc = ensure_ramp(&mut pal, "arcano")?;
    let aco = ensure_ramp(&mut pal, "aco")?;
    let r = |p: &Palette, k: usize| p.ramps[k].idx.clone();
    let (fogo, arc, aco) = (r(&pal, fogo), r(&pal, arc), r(&pal, aco));
    let quadros = |f: &dyn Fn(&mut Sprite, f32), n: usize, w: usize, h: usize| -> Vec<Sprite> {
        (0..n)
            .map(|i| {
                let mut s = Sprite::new(w, h);
                f(&mut s, i as f32 / n as f32);
                s
            })
            .collect()
    };
    salvar(dir, "base_chama", &quadros(&|s, t| draw_flame(s, &fogo, 20.0, 38.0, 10.0, t, 7), 8, 40, 44), &pal)?;
    salvar(dir, "base_orbe", &quadros(&|s, t| draw_orb(s, &arc, 16.0, 16.0, 8.0, t, 7), 8, 32, 32), &pal)?;
    // Ampliação forte de chama e orbe no tamanho da referência, para conferir pixel a pixel.
    let mut v = vec![];
    for t in [0.125, 0.5, 0.75] {
        let mut s = Sprite::new(34, 42);
        draw_flame(&mut s, &fogo, 17.0, 38.0, 10.0, t, 7);
        v.push(s);
    }
    for t in [0.0, 0.5] {
        let mut s = Sprite::new(34, 42);
        draw_orb(&mut s, &arc, 17.0, 20.0, 9.0, t, 7);
        v.push(s);
    }
    save_preview(format!("{dir}/vfx_base_zoom.png"), &folha(&v, 5), &pal, 8, parse_hex("#1b1a19"))?;
    // Varredura de raio, da tocha pequena à fogueira.
    let raios = [3.0f32, 5.0, 8.0, 12.0];
    let mut v = vec![];
    for t in [0.0, 0.3, 0.6] {
        for &q in &raios {
            let mut s = Sprite::new(44, 48);
            draw_flame(&mut s, &fogo, 22.0, 42.0, q, t, 11);
            v.push(s);
        }
        for &q in &raios {
            let mut s = Sprite::new(44, 48);
            draw_orb(&mut s, &arc, 22.0, 24.0, q, t, 11);
            v.push(s);
        }
    }
    salvar(dir, "base_raios", &v, &pal)?;
    let mut v = vec![];
    for q in [20.0f32, 30.0] {
        for t in [0.0, 0.5] {
            let mut s = Sprite::new(100, 112);
            draw_flame(&mut s, &fogo, 50.0, 102.0, q, t, 5);
            v.push(s);
        }
    }
    for t in [0.0, 0.5] {
        let mut s = Sprite::new(100, 112);
        draw_orb(&mut s, &arc, 50.0, 56.0, 28.0, t, 5);
        v.push(s);
    }
    salvar(dir, "base_grandes", &v, &pal)?;
    // Golpes: arco grande, arco curto e trilha esparsa de 3 pontos.
    let arco = |a0: f32, a1: f32, n: usize, r0: f32, r1: f32| -> Vec<([f32; 2], [f32; 2])> {
        (0..n)
            .map(|i| {
                let a = (a0 + (a1 - a0) * i as f32 / (n - 1) as f32).to_radians();
                ([32.0 + r0 * a.cos(), 34.0 + r0 * a.sin()], [32.0 + r1 * a.cos(), 34.0 + r1 * a.sin()])
            })
            .collect()
    };
    let mut v = vec![];
    for tr in [arco(-150.0, 20.0, 7, 7.0, 29.0), arco(-100.0, 40.0, 4, 6.0, 24.0), arco(200.0, 60.0, 5, 8.0, 28.0), arco(-120.0, 30.0, 3, 5.0, 16.0)] {
        for ramp in [&aco, &fogo] {
            let mut s = Sprite::new(64, 64);
            draw_slash(&mut s, ramp, &tr);
            v.push(s);
        }
    }
    salvar(dir, "base_corte", &v, &pal)?;
    // Do jeito que o pf-rig chama: mão que anda junto, 13 amostras, e a sobra em meia rampa.
    let mut v = vec![];
    for lam in [14.0f32, 22.0, 32.0] {
        let tr: Vec<_> = (0..13)
            .map(|i| {
                let t = i as f32 / 12.0;
                let a = (-140.0 + 190.0 * t).to_radians();
                let b = [26.0 + 10.0 * t, 30.0 + 6.0 * t];
                (b, [b[0] + lam * a.cos(), b[1] + lam * a.sin()])
            })
            .collect();
        for (r, t) in [(&aco[..], &tr[..]), (&aco[..aco.len().div_ceil(2)], &tr[5..])] {
            let mut s = Sprite::new(72, 72);
            draw_slash(&mut s, r, t);
            v.push(s);
        }
    }
    salvar(dir, "base_corte_rig", &v, &pal)
}

fn main() -> Res<()> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap_or_else(|| "out/vfx_folha".into());
    let mut quais: Vec<String> = args.collect();
    if quais.is_empty() {
        quais.push("base".into());
        quais.extend(names().iter().map(|n| n.0.to_string()));
    }
    for q in quais {
        if q == "base" {
            base(&dir)?;
            continue;
        }
        let mut pal = mago();
        let (nome, tam) = match q.split_once('@') {
            Some((n, t)) => (n, t.parse().map_err(|_| format!("tamanho invalido em '{q}'"))?),
            None => (q.as_str(), FxOpt::default().size),
        };
        let a = render(nome, &mut pal, &FxOpt { size: tam, ..Default::default() })?;
        let qs: Vec<Sprite> = a.frames.iter().map(|f| f.sprite.clone()).collect();
        salvar(&dir, &q.replace('@', "_"), &qs, &pal)?;
    }
    Ok(())
}
