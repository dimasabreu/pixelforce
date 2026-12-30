//! Usa as fotos e os modelos que vêm no projeto. Sem os modelos, só vale o caminho clássico.

use pf_neural::{converter, entender, pose, tem_mascara, tem_pose};
use pf_vision::PixelizeOpt;
use std::path::PathBuf;

fn assets() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

fn foto(nome: &str) -> pf_core::Rgba {
    pf_core::io::load_rgba(assets().join("refs").join(nome)).unwrap()
}

fn altura(p: &[pf_neural::Ponto], prefixo: &str) -> f32 {
    let l: Vec<f32> = p.iter().filter(|q| q.nome.starts_with(prefixo)).map(|q| q.y).collect();
    l.iter().sum::<f32>() / l.len() as f32
}

#[test]
fn acha_o_corpo_na_foto() {
    let a = assets();
    if !tem_pose(&a) || !tem_mascara(&a) {
        eprintln!("modelos ausentes: teste pulado");
        return;
    }
    for nome in ["cavaleiro_foto.jpg", "samurai_foto.jpg"] {
        let im = foto(nome);
        let e = entender(&a, &im).unwrap();
        assert_eq!(e.pontos.len(), 17, "{nome}: não achou a pessoa");
        assert!(e.confianca_da_pose > 0.3, "{nome}: {}", e.confianca_da_pose);
        // De cima para baixo: ombro, quadril, joelho, tornozelo.
        let y = ["ombro", "quadril", "joelho", "tornozelo"].map(|k| altura(&e.pontos, k));
        assert!(y.windows(2).all(|w| w[1] > w[0] + im.h as f32 * 0.04), "{nome}: {y:?}");
        // A máscara cobre o centro do corpo e larga os cantos de cima da foto.
        let on = |x: f32, y: f32| e.mascara[(y as usize).min(im.h - 1) * im.w + (x as usize).min(im.w - 1)];
        let q = |k: &str| e.pontos.iter().find(|p| p.nome == k).unwrap();
        let peito = ((q("ombro_esq").x + q("quadril_dir").x) / 2.0, (q("ombro_esq").y + q("quadril_dir").y) / 2.0);
        assert!(on(peito.0, peito.1), "{nome}: peito fora da máscara");
        assert!(!on(2.0, 2.0) && !on(im.w as f32 - 3.0, 2.0), "{nome}: canto dentro da máscara");
        let parte = e.mascara.iter().filter(|&&v| v).count() as f32 / e.mascara.len() as f32;
        assert!((0.08..0.7).contains(&parte), "{nome}: máscara cobre {parte}");
    }
}

#[test]
fn converte_e_leva_as_juntas_para_o_sprite() {
    let a = assets();
    if !tem_pose(&a) || !tem_mascara(&a) {
        eprintln!("modelos ausentes: teste pulado");
        return;
    }
    let opt = PixelizeOpt { height: Some(96), colors: 16, ..Default::default() };
    let (o, pts) = converter(&a, &foto("cavaleiro_foto.jpg"), &opt).unwrap();
    let s = &o.sprite;
    assert!((90..=100).contains(&s.h), "altura {}", s.h);
    assert_eq!(pts.len(), 17);
    // As juntas do tronco e das pernas caem em cima do desenho, em pixels do sprite.
    for (n, x, y, _) in pts.iter().filter(|p| ["ombro", "quadril", "joelho"].iter().any(|k| p.0.starts_with(k))) {
        let perto = (-2..=2).any(|dy| (-2..=2).any(|dx| s.get(*x as i32 + dx, *y as i32 + dy) != 0));
        assert!(perto, "{n} em {x},{y} caiu fora do desenho");
    }
    // Toda cor usada existe na paleta fechada.
    assert!(s.px.iter().all(|&i| (i as usize) <= o.palette.len()));
    assert!(o.palette.len() <= 17, "{} cores", o.palette.len());
}

#[test]
fn sem_modelos_segue_pelo_caminho_classico() {
    let vazio = std::env::temp_dir().join("pixelforce_sem_modelos_nao_existe");
    assert!(!tem_pose(&vazio) && !tem_mascara(&vazio));
    assert!(pose(&vazio, &foto("cavaleiro_foto.jpg"), None).is_err());
    let (o, pts) = converter(&vazio, &foto("cavaleiro_foto.jpg"), &PixelizeOpt::default()).unwrap();
    assert!(pts.is_empty());
    assert!(o.sprite.w > 40 && o.sprite.h > 80, "{}x{}", o.sprite.w, o.sprite.h);
}
