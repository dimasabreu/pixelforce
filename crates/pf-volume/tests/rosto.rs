//! O rosto tirado do modelo 3D: o mesmo personagem em todas as direções, ou uma recusa que diz o conserto.
use pf_volume::{Conjunto, Ficha, Mov, VolOpt, DIRECOES};
use std::path::Path;

const KAY: [&str; 3] = ["modelos3d/Knight.glb", "modelos3d/Barbarian.glb", "mocap/kaykit/Mage.glb"];

fn abre(arq: &str, altura: f32, muda: serde_json::Value) -> Conjunto {
    let mut v = serde_json::json!({"altura": altura, "corpo": {"arquivo": format!("{}/../../assets/{arq}", env!("CARGO_MANIFEST_DIR"))}});
    muda.as_object().unwrap().iter().for_each(|(k, x)| v[k] = x.clone());
    Conjunto::novo(&serde_json::from_value::<Ficha>(v).unwrap(), Path::new("")).unwrap()
}
fn nada() -> serde_json::Value {
    serde_json::json!({})
}

#[test]
fn rosto_achado_e_aprovado_em_varios_tamanhos_e_cameras() {
    for arq in KAY {
        for (altura, pitch) in [(32.0, 20.0), (72.0, 20.0), (72.0, 0.0), (96.0, 35.0), (96.0, 50.0), (110.0, 20.0), (143.0, 20.0)] {
            let c = abre(arq, altura, nada());
            assert!(c.rosto().is_some(), "{arq}: {}", c.sem_rosto);
            let d = c.conferir_rosto(&VolOpt { pitch, ..Default::default() });
            assert!(d.is_empty(), "{arq} com {altura} px e câmera a {pitch}: {d:?}");
        }
    }
}

#[test]
fn medidas_do_rosto_fazem_sentido() {
    for arq in KAY {
        let c = abre(arq, 72.0, nada());
        let (m, _) = c.rosto().unwrap();
        let w = m.meia;
        let (e, d) = (&m.olhos[0], &m.olhos[1]);
        // Um olho de cada lado do eixo, na mesma altura, dentro do rosto.
        assert!(e.meio().x > m.eixo + 0.15 * w && d.meio().x < m.eixo - 0.15 * w && e.fora[0] < m.eixo + w, "{arq}: {m:?}");
        assert!((e.meio().y - d.meio().y).abs() < 0.08 * w, "{arq}");
        // De cima para baixo: olhos, nariz, queixo. O nariz é o ponto mais à frente.
        assert!(e.baixo > m.nariz[1] - 0.2 * w && m.nariz[1] > m.queixo[1], "{arq}: {m:?}");
        assert!(m.nariz[2] > e.meio().z && m.nariz[2] >= m.queixo[2], "{arq}: {m:?}");
    }
}

#[test]
fn rosto_pequeno_demais_e_recusado_com_o_valor_que_resolve() {
    let c = abre(KAY[0], 14.0, nada());
    let d = c.conferir_rosto(&VolOpt::default());
    assert_eq!(d.len(), 1, "{d:?}");
    // O conserto diz a altura; com ela, passa.
    let altura: f32 = d[0].conserto.trim_start_matches("altura ").split(|c: char| !c.is_ascii_digit()).next().unwrap().parse().unwrap();
    assert!(altura > 14.0 && altura < 60.0, "{}", d[0].conserto);
    assert!(abre(KAY[0], altura, nada()).conferir_rosto(&VolOpt::default()).is_empty(), "altura {altura} não resolveu");
}

#[test]
fn caveira_nao_ganha_rosto_humano() {
    let c = abre("mocap/kaykit/Skeleton_Mage.glb", 72.0, nada());
    assert!(c.rosto().is_none() && c.sem_rosto.contains("caveira"), "{}", c.sem_rosto);
}

#[test]
fn desligar_o_rosto_e_mudar_a_cabeca() {
    let c = abre(KAY[1], 72.0, serde_json::json!({"rosto": "nao"}));
    assert!(c.rosto().is_none());
    let meia = |k: f32| abre(KAY[1], 72.0, serde_json::json!({"cabeca": k})).rosto().unwrap().0.meia;
    // A altura total é a mesma, então a cabeça maior encolhe o resto do corpo.
    assert!(meia(1.6) > meia(1.0) * 1.1, "{} {}", meia(1.6), meia(1.0));
    let e = serde_json::from_value::<Ficha>(serde_json::json!({"altura": 72, "rosto": "sim", "corpo": {"arquivo": format!("{}/../../assets/{}", env!("CARGO_MANIFEST_DIR"), KAY[1])}})).unwrap();
    assert!(Conjunto::novo(&e, Path::new("")).is_err_and(|e| e.contains("auto")));
}

/// Os olhos chegam ao sprite final: dois blocos iguais na mesma linha de frente, um de perfil, nenhum de costas.
#[test]
fn olhos_no_sprite_pronto() {
    let c = abre(KAY[2], 96.0, nada());
    let ([w, h], giros) = (c.rosto().unwrap().1, DIRECOES.map(|d| d.1));
    let r = c.animar("parado", &Mov::Parado, &giros, &VolOpt { pitch: 0.0, ..Default::default() }, false).unwrap();
    let branco = c.pal.colors.iter().position(|c| *c == [255, 255, 255]).unwrap() as u8;
    // O brilho do olho é o único branco puro deste modelo: conta um por olho.
    let brilhos = |i: usize| { let s = &r[i].completo.frames[0].sprite; (0..s.px.len()).filter(|&k| s.px[k] == branco).map(|k| ((k % s.w) as i32, (k / s.w) as i32)).collect::<Vec<_>>() };
    let f = brilhos(0);
    assert_eq!(f.len(), 2, "de frente: {f:?}");
    assert_eq!(f[0].1, f[1].1, "olhos na mesma linha");
    assert!((f[1].0 - f[0].0) > w, "separados: {f:?} com {w}x{h}");
    assert_eq!([2, 3, 4, 5, 6].map(|i| brilhos(i).len()), [1, 0, 0, 0, 1], "perfil e costas");
}
