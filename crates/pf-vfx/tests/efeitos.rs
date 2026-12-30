//! Garantias dos efeitos: paleta fechada, determinismo, loops e limpeza de clusters.
use pf_core::color::parse_hex;
use pf_core::{Palette, Sprite};
use pf_vfx::*;

fn mago() -> Palette {
    let h = [
        "#0f0c16", "#181730", "#312c53", "#3d3f52", "#4d7588", "#a5c8a2", "#fbf6e4", "#29151e", "#4f2c27", "#794633", "#75755e", "#735e6e", "#ca5349", "#e4813a", "#ecaa44", "#f6d965",
    ];
    Palette::from_colors(&h.map(|s| parse_hex(s).unwrap()))
}

fn diferenca(a: &Sprite, b: &Sprite) -> usize {
    a.px.iter().zip(&b.px).filter(|(x, y)| x != y).count()
}

/// Maior ilha do quadro (o corpo, sem faíscas soltas).
fn corpo(s: &Sprite) -> Sprite {
    let (lab, tam) = s.islands();
    let maior = (0..s.px.len()).filter(|&i| s.px[i] != 0).max_by_key(|&i| tam[lab[i] as usize]);
    let mut o = s.clone();
    if let Some(m) = maior {
        for i in 0..o.px.len() {
            if lab[i] != lab[m] {
                o.px[i] = 0;
            }
        }
    }
    o
}

/// Fração de pixels do corpo sem nenhum vizinho (8) da mesma cor.
fn orfaos(s: &Sprite) -> f32 {
    let c = corpo(s);
    let (lab, tam) = c.clusters(true);
    let n = (0..c.px.len()).filter(|&i| c.px[i] != 0 && tam[lab[i] as usize] == 1).count();
    n as f32 / c.count_opaque().max(1) as f32
}

#[test]
fn rampas_reusam_a_paleta_do_mago_e_sao_estaveis() {
    let mut p = mago();
    let antes = p.colors.len();
    let f = ensure_ramp(&mut p, "fogo").unwrap();
    let a = ensure_ramp(&mut p, "arcano").unwrap();
    assert_eq!(p.colors.len(), antes, "fogo e arcano ja existem na paleta do mago");
    assert_eq!(p.ramps[f].idx.len(), 6);
    assert_eq!(p.ramps[a].idx.len(), 4);
    for (pt, en) in [("fogo", "fire"), ("gelo", "ice"), ("raio", "lightning"), ("arcano", "arcane"), ("fumaca", "smoke"), ("aco", "steel"), ("aura", "heal"), ("sagrado", "Holy"), ("agua", "Water"), ("veneno", "poison"), ("sombra", "shadow"), ("terra", "earth"), ("fumaca", "Fumaça"), ("aco", "aço")] {
        let k = ensure_ramp(&mut p, pt).unwrap();
        let n = p.colors.len();
        assert_eq!(k, ensure_ramp(&mut p, en).unwrap(), "{en}");
        assert_eq!(n, p.colors.len(), "{en} nao pode criar cor de novo");
        let r = &p.ramps[k].idx;
        assert!(r.len() >= 4, "{pt}: {r:?}");
        assert!(r.windows(2).all(|w| p.luma(w[0]) < p.luma(w[1])), "{pt} fora de ordem");
    }
    assert!(ensure_ramp(&mut p, "queijo").is_err());
}

#[test]
fn todo_efeito_usa_so_a_propria_rampa_e_repete_igual() {
    assert_eq!(names().len(), 20);
    for (nome, desc) in names() {
        assert!(!desc.is_empty());
        for (tam, seed) in [(64, 7), (48, 1), (96, 99), (32, 5), (128, 7)] {
            let opt = FxOpt { size: tam, seed, ..Default::default() };
            // Com a paleta do mago e também partindo de uma paleta vazia.
            let nova = || if tam == 96 { Palette::default() } else { mago() };
            let (mut p, mut q) = (nova(), nova());
            let a = render(nome, &mut p, &opt).unwrap();
            assert_eq!(a, render(nome, &mut q, &opt).unwrap(), "{nome} nao e deterministico");
            assert_eq!(p, q);
            let r = p.ramp(element_of(nome).unwrap()).unwrap().idx.clone();
            for (i, f) in a.frames.iter().enumerate() {
                assert_eq!((f.sprite.w, f.sprite.h, f.sprite.px.len()), (tam, tam, tam * tam), "{nome} quadro {i}");
                assert!((40..=100).contains(&f.ms), "{nome} quadro {i}: {} ms", f.ms);
                for c in f.sprite.used() {
                    assert!(r.contains(&c), "{nome} quadro {i} usa a cor {c} fora da rampa {r:?}");
                }
                assert!(f.sprite.count_opaque() > 0, "{nome} quadro {i} vazio (tamanho {tam})");
            }
            for ev in &a.events {
                assert!(ev.frame < a.frames.len() && (0..tam as i32).contains(&ev.x) && (0..tam as i32).contains(&ev.y), "{nome}: evento fora");
            }
        }
    }
}

/// Magia pronta aponta para efeito e elemento que existem; toda cor muda o desenho e sobe em luz.
#[test]
fn cores_dos_efeitos() {
    let nomes: Vec<&str> = names().iter().map(|n| n.0).collect();
    for (n, base, cor, _) in TINGIDOS {
        assert!(!nomes.contains(&n) && nomes.contains(&base) && elemento(cor) == Some(cor), "{n}");
    }
    let sobe = |p: &Palette, r: &[u8], n: &str| assert!(r.len() >= 4 && r.windows(2).all(|w| p.luma(w[1]) > p.luma(w[0])), "{n}: {r:?}");
    let com = |cor: Option<&str>| { let mut p = Palette::default(); let a = render("fogo_impacto", &mut p, &FxOpt { rampa: cor.map(String::from), ..Default::default() }).unwrap(); (p, a) };
    let base = com(None);
    for e in elementos().into_iter().filter(|e| *e != "fogo") {
        let (p, a) = com(Some(e));
        sobe(&p, &p.ramps[0].idx, e);
        assert!(p.colors != base.0.colors && a.frames.len() == base.1.frames.len(), "{e}");
    }
    // Uma cor qualquer, até cinza e quase preta, vira rampa utilizável.
    for c in [[200, 40, 40], [30, 30, 30], [250, 250, 250], [120, 120, 125], [20, 40, 160], [230, 220, 30]] {
        let mut p = Palette::default();
        let k = p.add_ramp("minha", &rampa_da_cor(c), 0.05);
        sobe(&p, &p.ramps[k].idx, &format!("{c:?}"));
        let n = p.len();
        render("escudo", &mut p, &FxOpt { rampa: Some("minha".into()), ..Default::default() }).unwrap();
        assert_eq!(p.len(), n, "{c:?}: usou cor de fora da rampa pedida");
    }
    assert!(render("escudo", &mut Palette::default(), &FxOpt { rampa: Some("xis".into()), ..Default::default() }).is_err());
}

#[test]
fn loops_fecham_sem_salto() {
    const LOOPS: [&str; 7] = ["fogo_projetil", "gelo_projetil", "raio_projetil", "arcano_projetil", "aura_loop", "escudo", "fumaca"];
    for (nome, _) in names() {
        let a = render(nome, &mut mago(), &FxOpt::default()).unwrap();
        assert_eq!(a.looped, LOOPS.contains(&nome), "{nome}: marca de loop errada");
        if !a.looped {
            continue;
        }
        let q = a.frames.len();
        let d: Vec<usize> = (0..q).map(|i| diferenca(&a.frames[i].sprite, &a.frames[(i + 1) % q].sprite)).collect();
        let (fecho, resto) = (d[q - 1], &d[..q - 1]);
        let media = resto.iter().sum::<usize>() as f32 / resto.len() as f32;
        assert!(fecho as f32 <= media * 1.35 + 4.0, "{nome}: fecho {fecho}, media {media:.1} {d:?}");
        assert!(resto.iter().all(|&v| v > 0), "{nome} tem quadro parado: {d:?}");
    }
}

/// Com 120 quadros por volta, vizinhos quase não mudam; um salto na emenda (peça que nasce
/// ou some fora de hora) aparece como um pico, coisa que 8 ou 10 quadros escondem.
fn emenda(nome: &str, qs: &[Sprite]) {
    let n = qs.len();
    let mut d: Vec<usize> = (0..n).map(|i| diferenca(&qs[i], &qs[(i + 1) % n])).collect();
    let fecho = d.pop().unwrap();
    d.sort_unstable();
    let (p90, max) = (d[d.len() * 9 / 10], d[d.len() - 1]);
    println!("{nome}: emenda {fecho}, p90 {p90}, max {max}");
    assert!(fecho <= p90 * 2 + 6, "{nome}: salto na emenda do loop: {fecho} px (p90 {p90}, max {max})");
}

#[test]
fn emenda_do_loop_nao_salta_em_amostragem_fina() {
    let mut ruins = vec![];
    for (nome, _) in names() {
        for seed in [7, 1, 42] {
            let a = render(nome, &mut mago(), &FxOpt { frames: Some(120), seed, ..Default::default() }).unwrap();
            if a.looped {
                let qs: Vec<Sprite> = a.frames.into_iter().map(|f| f.sprite).collect();
                if std::panic::catch_unwind(|| emenda(nome, &qs)).is_err() {
                    ruins.push(format!("{nome} semente {seed}"));
                }
            }
        }
    }
    let mut p = mago();
    let k = ensure_ramp(&mut p, "fogo").unwrap();
    let r = p.ramps[k].idx.clone();
    for orbe in [false, true] {
        for raio in [4.0f32, 10.0, 24.0] {
            let qs: Vec<Sprite> = (0..120)
                .map(|i| {
                    let mut s = Sprite::new(112, 112);
                    let t = i as f32 / 120.0;
                    if orbe { draw_orb(&mut s, &r, 56.0, 56.0, raio, t, 7) } else { draw_flame(&mut s, &r, 56.0, 96.0, raio, t, 7) }
                    s
                })
                .collect();
            let nome = format!("{} raio {raio}", if orbe { "orbe" } else { "chama" });
            if std::panic::catch_unwind(|| emenda(&nome, &qs)).is_err() {
                ruins.push(nome);
            }
        }
    }
    assert!(ruins.is_empty(), "loops que saltam: {ruins:?}");
}

#[test]
fn base_da_fumaca_fica_parada() {
    let a = render("fumaca", &mut mago(), &FxOpt::default()).unwrap();
    let y: Vec<i32> = a.frames.iter().map(|f| f.sprite.bbox().unwrap().y1).collect();
    let (lo, hi) = (*y.iter().min().unwrap(), *y.iter().max().unwrap());
    assert!(hi - lo <= 2, "a base da fumaça anda: {y:?}");
}

#[test]
fn semente_extrema_nao_estoura() {
    let ruins: Vec<&str> = names()
        .iter()
        .map(|n| n.0)
        .filter(|&n| [u32::MAX, u32::MAX - 40, 1 << 31].iter().any(|&seed| std::panic::catch_unwind(|| render(n, &mut mago(), &FxOpt { seed, ..Default::default() }).unwrap()).is_err()))
        .collect();
    assert!(ruins.is_empty(), "estouram com semente grande: {ruins:?}");
}

#[test]
fn chama_e_orbe_fecham_loop_em_qualquer_raio() {
    let mut p = mago();
    let k = ensure_ramp(&mut p, "fogo").unwrap();
    let r = p.ramps[k].idx.clone();
    for raio in [3.0f32, 5.0, 8.0, 12.0, 20.0, 30.0] {
        for orbe in [false, true] {
            let quadro = |t: f32| {
                let mut s = Sprite::new(128, 128);
                if orbe { draw_orb(&mut s, &r, 64.0, 64.0, raio, t, 3) } else { draw_flame(&mut s, &r, 64.0, 112.0, raio, t, 3) }
                s
            };
            // Fase 1 é a mesma imagem da fase 0 (e negativos também valem).
            assert_eq!(quadro(0.0), quadro(1.0));
            assert_eq!(quadro(0.25), quadro(-0.75));
            let n = 8;
            let qs: Vec<Sprite> = (0..n).map(|i| quadro(i as f32 / n as f32)).collect();
            let d: Vec<usize> = (0..n).map(|i| diferenca(&qs[i], &qs[(i + 1) % n])).collect();
            let media = d[..n - 1].iter().sum::<usize>() as f32 / (n - 1) as f32;
            assert!(d[n - 1] as f32 <= media * 1.5 + 6.0, "raio {raio} orbe {orbe}: {d:?}");
            for (i, s) in qs.iter().enumerate() {
                // Numa tocha de ~30 px, um único pixel de ponta de língua já passa de 3%.
                let teto = (1.01 / corpo(s).count_opaque() as f32).max(0.03);
                assert!(orfaos(s) <= teto, "raio {raio} orbe {orbe} quadro {i}: {:.3}", orfaos(s));
                let b = s.bbox().unwrap();
                if !orbe {
                    let c = corpo(s).bbox().unwrap();
                    let alto = 112.0 - c.y0 as f32;
                    assert!((1.9 * raio..=3.5 * raio + 2.0).contains(&alto), "raio {raio}: chama com {alto} px");
                    assert!(b.y1 as f32 <= 112.0 + 0.6 * raio + 1.0);
                }
            }
        }
    }
}

#[test]
fn corpo_dos_efeitos_tem_poucos_orfaos() {
    for (nome, _) in names() {
        let a = render(nome, &mut mago(), &FxOpt::default()).unwrap();
        let mut soma = 0.0;
        let mut n = 0;
        for f in &a.frames {
            if corpo(&f.sprite).count_opaque() >= 60 {
                soma += orfaos(&f.sprite);
                n += 1;
            }
        }
        let m = soma / n.max(1) as f32;
        println!("{nome}: {:.2}% de orfaos em {n} quadros", m * 100.0);
        assert!(m <= 0.03, "{nome}: {:.1}% de orfaos", m * 100.0);
    }
}

#[test]
fn chama_nao_cobre_o_personagem_com_o_halo() {
    let mut p = mago();
    let k = ensure_ramp(&mut p, "fogo").unwrap();
    let r = p.ramps[k].idx.clone();
    let mut s = Sprite::new(64, 64);
    // "Mão" embaixo da base e "manga" ao lado, na área do halo.
    for x in 20..44 {
        s.set(x, 51, 1);
    }
    s.set(20, 40, 1);
    draw_flame(&mut s, &r, 32.0, 50.0, 10.0, 0.2, 7);
    assert!((20..44).all(|x| s.get(x, 51) == 1) && s.get(20, 40) == 1);
}

#[test]
fn entradas_ruins_nao_quebram() {
    let mut s = Sprite::new(32, 32);
    draw_flame(&mut s, &[], 16.0, 16.0, 5.0, 0.0, 1);
    draw_orb(&mut s, &[], 16.0, 16.0, 5.0, 0.0, 1);
    draw_slash(&mut s, &[], &[([0.0, 0.0], [9.0, 9.0]); 4]);
    draw_flame(&mut s, &[1, 2], f32::NAN, 16.0, 5.0, 0.0, 1);
    draw_flame(&mut s, &[1, 2], 16.0, 16.0, 0.0, 0.0, 1);
    draw_orb(&mut s, &[1, 2], 16.0, 16.0, -3.0, 0.0, 1);
    draw_slash(&mut s, &[1, 2], &[]);
    draw_slash(&mut s, &[1, 2], &[([1.0, 1.0], [9.0, 9.0])]);
    draw_slash(&mut s, &[1, 2], &[([1.0, 1.0], [9.0, 9.0]); 5]); // lâmina parada
    draw_slash(&mut s, &[1, 2], &[([f32::NAN, 1.0], [9.0, 9.0]), ([1.0, 1.0], [9.0, 9.0])]);
    assert_eq!(s.count_opaque(), 0);
    // Rampas curtas e desenho saindo da tela continuam válidos.
    for r in [&[3u8][..], &[3, 4], &[3, 4, 5]] {
        draw_flame(&mut s, r, 2.0, 40.0, 14.0, 0.4, 1);
        draw_orb(&mut s, r, 31.0, 0.0, 9.0, 0.4, 1);
        draw_slash(&mut s, r, &[([0.0, 0.0], [-20.0, 4.0]), ([4.0, 9.0], [50.0, 20.0]), ([4.0, 9.0], [10.0, 60.0])]);
        assert!(s.used().iter().all(|c| r.contains(c) || *c <= 5));
    }
    let mut p = mago();
    assert!(render("nada", &mut p, &FxOpt::default()).is_err());
    assert!(render("fumaca", &mut p, &FxOpt { size: 4, ..Default::default() }).is_err());
    assert!(render("fumaca", &mut p, &FxOpt { frames: Some(0), ..Default::default() }).is_err());
    for n in [1, 2, 5, 24] {
        for (nome, _) in names() {
            assert_eq!(render(nome, &mut p, &FxOpt { frames: Some(n), ..Default::default() }).unwrap().frames.len(), n);
        }
    }
}

#[test]
fn corte_e_mais_largo_no_lado_novo() {
    let mut p = mago();
    let k = ensure_ramp(&mut p, "aco").unwrap();
    let r = p.ramps[k].idx.clone();
    let tr: Vec<_> = (0..7)
        .map(|i| {
            let a = (-90.0 + 20.0 * i as f32).to_radians();
            ([32.0 + 8.0 * a.cos(), 32.0 + 8.0 * a.sin()], [32.0 + 28.0 * a.cos(), 32.0 + 28.0 * a.sin()])
        })
        .collect();
    let mut s = Sprite::new(64, 64);
    draw_slash(&mut s, &r, &tr);
    let conta = |de: f32, ate: f32| -> (usize, f32) {
        let (mut n, mut l) = (0, 0.0);
        for y in 0..64 {
            for x in 0..64 {
                let a = (y as f32 + 0.5 - 32.0).atan2(x as f32 + 0.5 - 32.0).to_degrees();
                if s.opaque(x, y) && a >= de && a < ate {
                    n += 1;
                    l += p.luma(s.get(x, y));
                }
            }
        }
        (n, l / n.max(1) as f32)
    };
    let (velho, novo) = (conta(-90.0, -55.0), conta(-15.0, 20.0));
    assert!(novo.0 > 2 * velho.0, "area velha {velho:?} nova {novo:?}");
    assert!(novo.1 > velho.1 + 0.1, "tom velho {velho:?} novo {novo:?}");
}

/// Todo efeito com lado é desenhado para cada rumo: a cabeça, mais cheia, vai na frente e a cauda fica atrás.
#[test]
fn projetil_aponta_para_onde_voa() {
    for nome in ["fogo_projetil", "arcano_projetil"] {
        assert!(tem_direcao(nome), "{nome}");
        for giro in [0.0f32, 45.0, 90.0, 135.0, 180.0, -135.0, -90.0, -45.0] {
            let a = render(nome, &mut mago(), &FxOpt { giro, ..Default::default() }).unwrap();
            let (s, c) = giro.to_radians().sin_cos();
            let peso: f32 = a.frames.iter().map(|f| {
                let (q, b) = (&f.sprite, f.sprite.bbox().unwrap());
                let l: Vec<(f32, f32)> = (0..q.px.len()).filter(|&i| q.px[i] != 0).map(|i| ((i % q.w) as f32 + 0.5, (i / q.w) as f32 + 0.5)).collect();
                let meio = |f: fn(&(f32, f32)) -> f32| l.iter().map(f).sum::<f32>() / l.len() as f32;
                (meio(|p| p.0) - (b.x0 + b.x1) as f32 * 0.5) * c + (meio(|p| p.1) - (b.y0 + b.y1) as f32 * 0.5) * s
            }).sum::<f32>() / a.frames.len() as f32;
            assert!(peso > 0.8, "{nome} a {giro}: {peso:.2}");
        }
    }
    assert!(!tem_direcao("fogo_impacto") && !tem_direcao("aura_loop"));
}
