//! Criaturas: todo bicho do catálogo passa no próprio veredito, a receita em JSON desenha a mesma criatura, e o
//! que se estraga de propósito é reprovado com o campo certo a mudar.
use pf_core::{Anim, Palette};
use pf_volume::{animar_bicho, criar_bicho, ler_frase_de_bicho, mudar_bicho, Bicho, BichoOpt, PedidoBicho, ESPECIES, MAX_CORES};
use rayon::prelude::*;
use std::collections::BTreeSet;

const S: f32 = 0.0;
const SE: f32 = 45.0;
const E: f32 = 90.0;
const N: f32 = 180.0;

/// Uma espécie de cada plano de corpo, a menor que houver para a conta ser rápida.
const UMA_POR_PLANO: [&str; 9] = ["gosma", "raposa", "galinha", "morcego", "aranha", "cobra", "caveira", "planta", "mimico"];

fn pede(especie: &str, f: impl FnOnce(&mut PedidoBicho)) -> Bicho {
    let mut d = PedidoBicho { especie: especie.into(), ..Default::default() };
    f(&mut d);
    criar_bicho(&d).unwrap_or_else(|e| panic!("{especie}: {e}"))
}
fn puro(especie: &str) -> Bicho {
    pede(especie, |_| {})
}
fn anima(b: &Bicho, acao: &str, giros: &[f32], exagero: f32) -> (Vec<Anim>, Vec<String>, Palette) {
    let (l, pal) = animar_bicho(b, acao, giros, &BichoOpt { exagero, ..Default::default() }).unwrap_or_else(|e| panic!("{} {acao}: {e}", b.nome));
    let (a, d): (Vec<Anim>, Vec<_>) = l.into_iter().unzip();
    let d = d.into_iter().zip(giros).flat_map(|(d, g)| d.into_iter().map(move |x| format!("{acao} a {g}°: {} → {}", x.defeito, x.conserto))).collect();
    (a, d, pal)
}
/// O bicho estragado por `f` tem de ser reprovado com estas palavras, no defeito ou no conserto.
fn reprova(especie: &str, acao: &str, giro: f32, exagero: f32, palavras: [&str; 2], f: impl FnOnce(&mut Bicho)) {
    let mut b = puro(especie);
    assert_eq!(anima(&b, acao, &[giro], 1.0).1, Vec::<String>::new(), "{especie} inteiro tem de passar");
    f(&mut b);
    let d = anima(&b, acao, &[giro], exagero).1;
    assert!(d.iter().any(|x| palavras.iter().all(|p| x.contains(p))), "{especie}, {acao}: esperava {palavras:?}, veio {d:?}");
}
fn iguais(a: &[Anim], b: &[Anim]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.pivot == b.pivot && a.speed_px_s == b.speed_px_s && a.frames.len() == b.frames.len() && a.frames.iter().zip(&b.frames).all(|(x, y)| x.ms == y.ms && x.sprite.w == y.sprite.w && x.sprite.px == y.sprite.px))
}

#[test]
fn todo_bicho_do_catalogo_passa_no_proprio_veredito() {
    ESPECIES.par_iter().for_each(|e| {
        let b = puro(e.nome);
        for a in ["idle", "attack", "hurt", "death"] {
            assert!(b.acoes.contains_key(a), "{}: falta {a}", e.nome);
        }
        assert!(e.nome == "planta" || b.acoes.contains_key("walk"), "{}: não anda", e.nome);
        for a in b.acoes.keys().map(String::as_str) {
            let (l, d, pal) = anima(&b, a, &[S, SE, E], 1.0);
            assert_eq!(d, Vec::<String>::new(), "{}", e.nome);
            assert!(pal.len() <= MAX_CORES, "{}: {} cores", e.nome, pal.len());
            if !["idle", "walk", "run", "attack"].contains(&a) {
                continue;
            }
            let golpe = l[0].events.iter().any(|x| x.name == "golpe");
            assert_eq!(golpe, a == "attack", "{} {a}: o golpe avisa o jogo, e só ele", e.nome);
            assert_eq!(l[0].looped, a != "attack", "{} {a}", e.nome);
            assert_eq!(l[0].speed_px_s > 0.0, ["walk", "run"].contains(&a), "{} {a}", e.nome);
        }
    });
}

#[test]
fn elite_chefe_e_filhote_tambem_passam_e_se_distinguem_do_comum() {
    ESPECIES.par_iter().for_each(|e| {
        // Na mesma altura, para comparar a forma e as cores, e não o tamanho.
        let desenho = |f: &dyn Fn(&mut PedidoBicho)| {
            let b = pede(e.nome, |d| { f(d); d.altura = 48.0 });
            let (mut l, _, pal) = anima(&b, "idle", &[E], 1.0);
            let a = l.remove(0);
            let s = &a.frames[0].sprite;
            (0..s.px.len()).filter(|&i| s.px[i] != 0).map(|i| ((i % s.w) as i32 - a.pivot.0, (i / s.w) as i32 - a.pivot.1, pal.rgb(s.px[i]))).collect::<BTreeSet<_>>()
        };
        let comum = desenho(&|_| {});
        for f in [|d: &mut PedidoBicho| d.nivel = "chefe".into(), |d: &mut PedidoBicho| d.nivel = "elite".into(), |d: &mut PedidoBicho| d.filhote = true] {
            let b = pede(e.nome, f);
            let a = if b.acoes.contains_key("walk") { "walk" } else { "idle" };
            let (_, d, pal) = anima(&b, a, &[S, E], 1.0);
            assert_eq!(d, Vec::<String>::new(), "{} {} filhote={}", e.nome, b.altura, b.altura < e.altura);
            assert!(pal.len() <= MAX_CORES, "{}: {} cores", e.nome, pal.len());
            assert_eq!(b.altura > e.altura, b.altura != e.altura && !(b.altura < e.altura), "{}", e.nome);
            let muda = comum.symmetric_difference(&desenho(&f)).count() * 50 / comum.len();
            // O filhote de gosma é uma gosma pequena: nele basta o tamanho.
            let pede = if b.altura < e.altura { 0 } else if b.altura > e.altura * 1.3 { 40 } else { 25 };
            assert!(muda >= pede, "{} de {} px: só {muda}% do desenho muda", e.nome, b.altura);
        }
    });
}

#[test]
fn receita_em_json_desenha_a_mesma_criatura() {
    UMA_POR_PLANO.par_iter().for_each(|n| {
        let b = pede(n, |d| { d.nivel = "elite".into(); d.porte = "gordo".into(); });
        let volta: Bicho = serde_json::from_str(&serde_json::to_string(&b).unwrap()).unwrap();
        assert_eq!(volta, b, "{n}");
        // Sem pedido nenhum, a receita própria não muda.
        assert_eq!(mudar_bicho(&volta, &PedidoBicho::default()).unwrap(), b, "{n}");
        for a in ["idle", "attack"] {
            let ((x, _, p), (y, _, q)) = (anima(&b, a, &[SE, N], 1.0), anima(&volta, a, &[SE, N], 1.0));
            assert!(iguais(&x, &y) && p.colors == q.colors, "{n} {a}");
        }
    });
}

#[test]
fn o_que_se_estraga_e_reprovado_e_diz_o_campo_a_mudar() {
    fn parte<'a>(b: &'a mut Bicho, n: &str) -> &'a mut pf_volume::Parte {
        b.partes.iter_mut().find(|p| p.nome == n).unwrap_or_else(|| panic!("não há parte {n}"))
    }
    reprova("raposa", "idle", E, 1.0, ["focinho", "solta"], |b| parte(b, "focinho").caminho.iter_mut().for_each(|p| p[2] += 0.8));
    reprova("raposa", "walk", E, 1.0, ["1 px de largura", "perfil"], |b| ["pata_f", "pata_t", "coxa"].iter().for_each(|n| parte(b, n).perfil.iter_mut().for_each(|q| { q[1] *= 0.2; q[2] *= 0.2; })));
    reprova("cobra", "walk", S, 0.0, ["silhueta quase não muda", "medidas.passada"], |b| { b.medidas.insert("onda".into(), 0.0); });
    reprova("raposa", "walk", E, 1.0, ["a pata que apoia", "diminua medidas.passada"], |b| { b.medidas.insert("passada".into(), 4.0); });
    reprova("raposa", "idle", S, 1.0, ["nenhum olho", "olhos.olha"], |b| b.olhos.iter_mut().for_each(|o| o.olha = [0.0, 0.0, -1.0]));
    reprova("raposa", "idle", S, 1.0, ["olhos não se leem", "cores.olhos"], |b| { let pelo = b.cores["corpo"].clone(); b.cores.insert("olhos".into(), pelo); });
    reprova("gosma", "idle", S, 0.0, ["não se mexe", "--exagero"], |_| {});
    reprova("raposa", "walk", E, 1.0, ["a pata '", "aumente medidas.ombro e medidas.quadril"], |b| parte(b, "tronco").perfil.iter_mut().for_each(|q| { q[1] *= 3.0; q[2] *= 4.0; }));
}

#[test]
fn frase_diz_especie_nivel_cor_e_o_que_tirar() {
    let ler = |t: &str| { let f = ler_frase_de_bicho(t); assert!(f.sobrou.is_empty(), "{t}: sobrou {:?}", f.sobrou); f.pedido };
    let d = ler("lobo chefe sem chifres");
    assert_eq!((d.especie.as_str(), d.nivel.as_str(), d.sem), ("lobo", "chefe", vec!["chifres".to_string()]));
    let d = ler("olhos vermelhos, lobo negro gigante");
    assert_eq!((d.especie.as_str(), d.cores["olhos"].as_str(), d.cores.values().any(|c| c == "preto"), d.tamanho > 1.4), ("lobo", "vermelho", true, true), "{d:?}");
    let d = ler("filhote de dragão azul com chifres");
    assert!(d.filhote && d.especie == "dragao" && d.cores.values().any(|c| c == "azul"), "{d:?}");
    // O que ele nem teria já está atendido; o que ele tem, sai.
    assert_eq!(ler("lobo sem chifres").sem, Vec::<String>::new());
    assert_eq!(ler("leão sem juba").sem, ["juba"]);
    // Palavra que ninguém entende volta para quem pediu.
    assert_eq!(ler_frase_de_bicho("lobo psicodélico").sobrou, ["psicodélico"]);
    let tres = ler_frase_de_bicho("três lobos cinzentos");
    assert!(tres.varios && tres.sobrou.is_empty() && tres.pedido.especie == "lobo", "{tres:?}");
    // A quantia só vale na frente: três cabeças são outra coisa.
    assert_eq!(ler_frase_de_bicho("dragão de três cabeças").sobrou.len(), 2);
    let e = criar_bicho(&ler_frase_de_bicho("dois goblins").pedido).err().unwrap_or_default();
    assert!(e.contains("criar"), "{e}");
}

#[test]
fn o_que_se_tira_do_chefe_nao_aparece() {
    let nomes = |b: &Bicho| b.partes.iter().map(|p| p.nome.clone()).collect::<BTreeSet<_>>();
    let cheio = pede("lobo", |d| d.nivel = "chefe".into());
    let sem = pede("lobo", |d| { d.nivel = "chefe".into(); d.sem = vec!["chifres".into(), "espinhos".into()]; });
    let saiu: Vec<_> = nomes(&cheio).difference(&nomes(&sem)).cloned().collect();
    assert!(saiu.iter().any(|n| n.contains("chifre")) && saiu.iter().any(|n| n.contains("espinho")), "{saiu:?}");
    let e = criar_bicho(&PedidoBicho { especie: "lobo".into(), sem: vec!["juba".into()], ..Default::default() }).unwrap_err();
    assert!(e.contains("não tem juba"), "{e}");
}

#[test]
fn morre_inteiro_nas_oito_direcoes() {
    UMA_POR_PLANO.par_iter().for_each(|n| {
        let b = puro(n);
        let (l, d, _) = anima(&b, "death", &[S, SE, E, 135.0, N, -135.0, -E, -SE], 1.0);
        assert_eq!(d, Vec::<String>::new(), "{n}");
        for a in &l {
            let (vivo, morto) = (a.frames[0].sprite.count_opaque(), a.frames.last().unwrap().sprite.count_opaque());
            assert!(!a.looped && morto * 100 > vivo * 45, "{n}: de {vivo} px sobram {morto}");
        }
    });
}
