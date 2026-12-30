//! Provas do personagem volumétrico com o mago de demonstração.
use pf_motion::Bone;
use pf_volume::{animar, animar_e_conferir, Luz, Modelo, VolOpt};

fn lib() -> pf_motion::Library {
    pf_motion::Library::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets"))).unwrap()
}
fn clip(n: &str) -> pf_motion::Clip {
    lib().get(n, &Default::default()).unwrap()
}
fn mago() -> Modelo {
    Modelo::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../characters/mago_3d/modelo.json"))).unwrap()
}

#[test]
fn oito_direcoes_so_com_cores_da_paleta() {
    let m = mago();
    let giros: Vec<f32> = pf_volume::DIRECOES.iter().map(|d| d.1).collect();
    let (a, pal) = animar(&m, &clip("walk"), &giros, &VolOpt::default()).unwrap();
    assert_eq!(a.len(), 8);
    for an in &a {
        let (w, h) = (an.frames[0].sprite.w, an.frames[0].sprite.h);
        for f in &an.frames {
            assert_eq!((f.sprite.w, f.sprite.h), (w, h), "quadros do mesmo tamanho");
            assert!(f.sprite.px.iter().all(|&p| (p as usize) < pal.colors.len()));
            assert!(f.sprite.bbox().is_some());
        }
        assert!(an.pivot.0 > 0 && an.pivot.1 > 0);
    }
    // Frente e costas mostram desenhos diferentes.
    assert_ne!(a[0].frames[0].sprite.px, a[4].frames[0].sprite.px);
}

#[test]
fn mesma_entrada_mesmo_resultado() {
    let m = mago();
    let c = clip("attack_staff");
    let f = || animar(&m, &c, &[30.0], &VolOpt::default()).unwrap().0;
    let (a, b) = (f(), f());
    assert!(a[0].frames.iter().zip(&b[0].frames).all(|(x, y)| x.sprite.px == y.sprite.px));
}

#[test]
fn a_luz_muda_o_lado_claro() {
    let m = mago();
    let c = clip("idle");
    // Diferença de brilho entre a metade esquerda e a direita do manto.
    let lado = |az: f32| {
        let (a, pal) = animar(&m, &c, &[180.0], &VolOpt { luz: Luz { az, el: 25.0 }, pitch: 10.0, ..Default::default() }).unwrap();
        let s = &a[0].frames[0].sprite;
        let (cx, y0, y1) = (a[0].pivot.0, a[0].pivot.1 - 45, a[0].pivot.1 - 8);
        let soma = |r: std::ops::Range<i32>| {
            let v: Vec<f32> = r.flat_map(|x| (y0..y1).map(move |y| (x, y))).map(|(x, y)| s.get(x, y)).filter(|&p| p != 0).map(|p| pal.luma(p)).collect();
            v.iter().sum::<f32>() / v.len().max(1) as f32
        };
        soma(cx..cx + 16) - soma(cx - 16..cx)
    };
    let (esq, dir) = (lado(-75.0), lado(75.0));
    assert!(dir > esq + 0.02, "luz da direita deve clarear a direita: {dir} vs {esq}");
}

#[test]
fn todas_as_acoes_desenham() {
    let m = mago();
    let lib = lib();
    for (n, _) in lib.actions() {
        let c = lib.get(n, &Default::default()).unwrap();
        let (a, _) = animar(&m, &c, &[0.0, 90.0], &VolOpt::default()).unwrap_or_else(|e| panic!("{n}: {e}"));
        assert!(a.iter().all(|x| x.frames.iter().all(|f| f.sprite.count_opaque() > 400)), "{n}: quadro quase vazio");
    }
}

#[test]
fn ficha_errada_da_erro_explicado() {
    let mut m = mago();
    m.formas[0].ossos = vec!["cotovelo".into()];
    let e = m.validar().unwrap_err();
    assert!(e.contains("cotovelo"), "{e}");
    let mut m = mago();
    m.formas[0].rampa = "neon".into();
    assert!(m.validar().unwrap_err().contains("neon"));
    assert!(Bone::parse("weapon_r").is_some());
}

/// Troca um trecho da ficha do mago e devolve o erro de leitura.
fn erro_com(muda: impl Fn(&mut serde_json::Value)) -> String {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../characters/mago_3d/modelo.json");
    let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    muda(&mut v);
    let f = std::env::temp_dir().join(format!("pf_volume_{}_{:?}.json", std::process::id(), std::thread::current().id()));
    std::fs::write(&f, v.to_string()).unwrap();
    let r = Modelo::load(&f);
    std::fs::remove_file(&f).unwrap();
    r.err().unwrap_or_default()
}

#[test]
fn erro_de_digitacao_nao_passa_em_silencio() {
    use serde_json::json;
    assert!(erro_com(|_| ()).is_empty());
    assert!(erro_com(|v| v["formas"][0]["metall"] = json!(0.5)).contains("metall"));
    assert!(erro_com(|v| v["segura_L"] = json!({})).contains("segura_L"));
    assert!(erro_com(|v| v["corpo"]["pescoco"] = json!(1)).contains("pescoco"));
    assert!(erro_com(|v| v["sombra"] = json!(200)).contains("sombra"));
    assert!(erro_com(|v| v["contorno"] = json!("nada")).contains("contorno"));
    assert!(erro_com(|v| v["vivos"][0]["tipo"] = json!("fogo")).contains("chama"));
    assert!(erro_com(|v| v["formas"][0]["decalque"] = json!({"grade": ["1?1"]})).contains("'?'"));
    assert!(erro_com(|v| {
        let i = v["formas"].as_array().unwrap().iter().position(|f| f["tipo"] == "saia").unwrap();
        v["formas"][i]["gira"] = json!([0, 40, 0]);
    })
    .contains("gira"));
}

#[test]
fn pano_mede_em_pixels_e_tubo_gira() {
    let base = |forma: serde_json::Value| -> Modelo {
        serde_json::from_value(serde_json::json!({"nome": "prova", "perna": 40, "paleta": {"colors": ["#101018", "#304060", "#6080a0", "#a0c0d0", "#ff2020"], "ramps": [{"name": "r", "idx": [1, 2, 3, 4]}]},
            "formas": [{"nome": "tronco", "tipo": "tubo", "ossos": ["spine", "chest"], "rampa": "r", "perfil": [[0, 7, 5], [1, 7, 5]]}, forma]}))
        .unwrap()
    };
    let conta = |m: &Modelo, giro: f32| {
        let (a, pal) = animar(m, &clip("idle"), &[giro], &VolOpt { pitch: 0.0, ..Default::default() }).unwrap();
        let v = pal.nearest([255, 32, 32]);
        let s = &a[0].frames[0].sprite;
        (s.px.iter().filter(|&&p| p == v).count(), s.bbox().unwrap().w())
    };
    // Emblema de 5x5 num tabardo: 25 px desenhados, e não esmagados em dois pontos.
    let pano = base(serde_json::json!({"nome": "tabardo", "tipo": "pano", "ossos": ["chest"], "rampa": "r", "caminho": [[0, 10, 6], [0, -4, 7], [0, -18, 7]], "perfil": [[0, 6, 0], [1, 6, 0]],
        "decalque": {"em": [0, 16], "grade": ["55555", "55555", "55555", "55555", "55555"]}}));
    let n = conta(&pano, 0.0).0;
    assert!((16..=36).contains(&n), "emblema com {n} px");
    // Placa larga e fina na mão: girada 90 graus, some a largura.
    let placa = |g: f32| base(serde_json::json!({"nome": "placa", "tipo": "tubo", "ossos": ["chest"], "rampa": "r", "caminho": [[0, 0, 0], [0, 12, 0]], "perfil": [[0, 24, 1.5], [1, 24, 1.5]], "gira": [0, g, 0]}));
    let (reta, girada) = (conta(&placa(0.0), 0.0).1, conta(&placa(90.0), 0.0).1);
    assert!(reta >= girada + 14, "{reta} x {girada}");
}

#[test]
fn pose_propria_da_acao_move_o_braco() {
    let p = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../characters/cavaleiro_3d/modelo.json"));
    let com = Modelo::load(p).unwrap();
    let mut sem = com.clone();
    assert!(com.segura_l.as_ref().unwrap().acoes.contains_key("block"));
    sem.segura_l.as_mut().unwrap().acoes.clear();
    let f = |m: &Modelo, a: &str| animar(m, &clip(a), &[0.0], &VolOpt::default()).unwrap().0[0].frames[2].sprite.px.clone();
    assert_ne!(f(&com, "block"), f(&sem, "block"));
    assert_eq!(f(&com, "walk"), f(&sem, "walk"));
}

/// Boneco mínimo: tronco grosso, cabeça e braços do raio pedido.
fn palito(raio: f32, cabeca_y: f32) -> Modelo {
    serde_json::from_value(serde_json::json!({
        "nome": "palito", "perna": 30,
        "paleta": {"colors": ["#14101c", "#8a4a48", "#c67d5e", "#eab07f", "#ffdcae", "#23283a", "#434d64", "#a5b5c3"],
            "ramps": [{"name": "contorno", "idx": [1, 6]}, {"name": "pele", "idx": [1, 2, 3, 4, 5]}, {"name": "pano", "idx": [1, 6, 7, 8]}]},
        "contorno": "contorno",
        "formas": [
            {"nome": "tronco", "tipo": "tubo", "ossos": ["spine", "chest"], "rampa": "pano", "perfil": [[0.0, 6.0, 5.0], [1.0, 7.0, 5.0]]},
            {"nome": "cabeca", "tipo": "elipsoide", "ossos": ["head"], "rampa": "pele", "centro": [0.0, cabeca_y, 0.0], "tamanho": [6.0, 7.0, 6.0]},
            {"nome": "braco", "tipo": "tubo", "ossos": ["arm_l", "forearm_l", "hand_l"], "rampa": "pele", "perfil": [[0.0, raio, raio], [1.0, raio, raio]], "espelha": true}
        ]
    }))
    .unwrap()
}

#[test]
fn braco_fino_mostra_a_cor_dele_em_todas_as_direcoes() {
    let giros: Vec<f32> = pf_volume::DIRECOES.iter().map(|d| d.1).collect();
    for raio in [0.9, 1.3, 1.7] {
        for acao in ["walk", "hurt"] {
            // Sem o clarão do dano, que é branco de propósito.
            let mut c = clip(acao);
            c.events.retain(|e| e.name != "clarao");
            let (l, pal) = animar_e_conferir(&palito(raio, 4.0), &c, &giros, &VolOpt::default()).unwrap();
            let pele = &pal.ramps.iter().find(|r| r.name == "pele").unwrap().idx;
            for (d, (a, defeitos)) in l.iter().enumerate() {
                assert!(defeitos.is_empty(), "raio {raio}, {acao}, direção {d}: {defeitos:?}");
                // Fora do tronco e da cabeça há pele visível: o braço não é um risco preto.
                assert!(a.frames.iter().all(|f| f.sprite.px.iter().filter(|p| pele[1..].contains(p)).count() > 30), "raio {raio}, {acao}, direção {d}");
            }
        }
    }
}

#[test]
fn cabeca_no_ar_reprova_com_o_nome_da_parte() {
    let (l, _) = animar_e_conferir(&palito(1.7, 22.0), &clip("idle"), &[0.0, 90.0], &VolOpt::default()).unwrap();
    for (_, d) in &l {
        assert!(d.len() == 1 && d[0].defeito.starts_with("'cabeca' solta do corpo") && d[0].conserto.contains("aproxime"), "{d:?}");
    }
}
