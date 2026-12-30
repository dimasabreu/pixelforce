//! Do pedido em palavras ao personagem: tudo o que o catálogo oferece tem de sair aprovado e à vista.
use pf_volume::{altura_da_raca, animar, conferir_rosto, criar, descrever, golpes_da_arma, nomes_das_racas, Empunhado, Item, Modelo, Pedido, VolOpt, ARMAS, DIRECOES, ESCUDOS, PECAS, PORTES};
use rayon::prelude::*;

const CABELOS: [&str; 11] = ["careca", "raspado", "curto", "medio", "longo", "rabo", "coque", "trancas", "moicano", "espetado", "afro"];

fn clip(n: &str) -> pf_motion::Clip {
    pf_motion::Library::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets"))).unwrap().get(n, &Default::default()).unwrap()
}
fn parado() -> pf_motion::Clip {
    let mut c = clip("idle");
    c.frames.truncate(1);
    c
}
fn pede(f: impl FnOnce(&mut Pedido)) -> Pedido {
    let mut d = Pedido { raca: "humano".into(), ..Default::default() };
    f(&mut d);
    d
}
/// Defeitos do rosto nas 8 direções.
fn rosto(m: &Modelo) -> Vec<String> {
    conferir_rosto(m, &VolOpt::default(), None).unwrap().expect("tem rosto").2.iter().map(|d| format!("{}: {} → {}", d.direcao, d.defeito, d.conserto)).collect()
}
fn vistas(m: &Modelo) -> Vec<Vec<u8>> {
    let giros: Vec<f32> = DIRECOES.iter().map(|d| d.1).collect();
    animar(m, &parado(), &giros, &VolOpt { pitch: 0.0, ..Default::default() }).unwrap().0.into_iter().map(|a| a.frames[0].sprite.px.clone()).collect()
}

#[test]
fn toda_raca_nasce_aprovada_em_varios_tamanhos() {
    let l: Vec<(&str, f32)> = nomes_das_racas().into_iter().flat_map(|r| [0.0, 28.0, 40.0, 64.0, 96.0, 140.0].map(|h| (r, h))).collect();
    l.par_iter().for_each(|&(r, h)| {
        let c = criar(&pede(|d| (d.raca, d.altura) = (r.into(), h))).unwrap_or_else(|e| panic!("{r} {h}: {e}"));
        assert_eq!(rosto(&c.modelo), Vec::<String>::new(), "{r} com {h} px");
        // A altura pedida é a que sai, do chão ao alto do crânio. Sem pedir, a da raça.
        let h = if h > 0.0 { h } else { altura_da_raca(r) };
        let m = &c.modelo;
        let total = m.perna * (1.0 + m.corpo.espinha + m.corpo.peito + 0.05) + m.cabeca_3d.as_ref().unwrap().altura;
        assert!((total - h).abs() < 1.0, "{r}: pediu {h}, saiu {total}");
    });
}

#[test]
fn todo_corte_de_cabelo_e_barba_deixa_o_rosto_legivel() {
    let mut l: Vec<Pedido> = vec![];
    for r in ["elfa", "anao", "orc"] {
        for c in CABELOS {
            l.push(pede(|d| (d.raca, d.cabelo) = (r.into(), c.into())));
        }
        for b in ["nenhuma", "curta", "bigode", "cavanhaque", "cheia", "longa", "trancada"] {
            l.push(pede(|d| (d.raca, d.barba) = (r.into(), b.into())));
        }
    }
    l.par_iter().for_each(|d| assert_eq!(rosto(&criar(d).unwrap().modelo), Vec::<String>::new(), "{} {} {}", d.raca, d.cabelo, d.barba));
}

#[test]
fn toda_peca_de_roupa_aparece() {
    let base = pede(|d| d.roupa = vec![Item::ler("camisa:bege")]);
    let nua = vistas(&criar(&base).unwrap().modelo);
    PECAS.par_iter().filter(|p| p.0 != "camisa").for_each(|(p, _)| {
        let mut d = base.clone();
        // Roupa de cima troca a camisa; o resto vai por cima.
        if ["camiseta", "regata", "tunica", "robe", "vestido", "sobretudo"].contains(p) {
            d.roupa.clear();
        }
        d.roupa.push(Item::ler(&format!("{p}:#c81e5a")));
        let c = criar(&d).unwrap_or_else(|e| panic!("{p}: {e}"));
        let v = vistas(&c.modelo);
        // Quadro de outro tamanho já é diferença: a peça passa da silhueta.
        let muda = nua.iter().zip(&v).filter(|(a, b)| a.len() != b.len() || a.iter().zip(b.iter()).filter(|(x, y)| x != y).count() > 6).count();
        assert!(muda >= 4, "{p}: só muda a imagem em {muda} das 8 direções");
        if !["elmo_fechado", "mascara", "mascara_corvo", "capacete_visor"].contains(p) {
            assert_eq!(rosto(&c.modelo), Vec::<String>::new(), "{p}");
        }
    });
}

#[test]
fn toda_arma_tem_golpe_proprio_e_aparece() {
    let base = pede(|d| d.altura = 72.0);
    let vazia = vistas(&criar(&base).unwrap().modelo);
    let muda = |m: &Modelo| vazia.iter().zip(vistas(m)).filter(|(a, b)| a.len() != b.len() || a.iter().zip(b.iter()).filter(|(x, y)| x != y).count() > 8).count();
    ARMAS.par_iter().filter(|a| a.0 != "nenhuma").for_each(|(a, _, golpe)| {
        let c = criar(&pede(|d| (d.altura, *d.arma) = (72.0, a.to_string()))).unwrap();
        // O golpe se chama sempre `attack`; qual movimento é depende da arma. Só quem conjura fica com `cast`.
        assert!(c.acoes.iter().any(|x| x == if *golpe == "cast" { "cast" } else { "attack" }), "{a}: {:?}", c.acoes);
        assert_eq!(golpes_da_arma(a)[0], *golpe, "{a}");
        assert!(muda(&c.modelo) >= 6, "{a}: aparece em {} direções", muda(&c.modelo));
        // O golpe se mexe e cabe no quadro.
        let (q, _) = animar(&c.modelo, &clip(golpe), &[45.0], &VolOpt::default()).unwrap_or_else(|e| panic!("{a}: {e}"));
        assert!(q[0].frames.windows(2).any(|w| w[0].sprite.px != w[1].sprite.px), "{a}");
    });
    ESCUDOS.par_iter().filter(|e| e.0 != "nenhum").for_each(|(e, _)| {
        let c = criar(&pede(|d| (d.altura, *d.escudo) = (72.0, e.to_string()))).unwrap();
        assert!(muda(&c.modelo) >= 5, "{e}: aparece em {} direções", muda(&c.modelo));
    });
}

/// Quem descreve uma arma nova parte do que o catálogo desenha: escrita em JSON, a receita volta à mão igual.
#[test]
fn arma_e_escudo_descritos_vao_a_mao_como_os_do_catalogo() {
    let descreve = |n: &str| -> Empunhado { serde_json::from_str(&serde_json::to_string(&descrever(&Item::ler(n), 32).unwrap()).unwrap()).unwrap_or_else(|e| panic!("{n}: {e}")) };
    // Em cores, e não em índices: a ordem da paleta pode ser outra.
    let ve = |d: &Pedido, golpe: &str| -> Vec<Vec<[u8; 3]>> {
        let m = criar(d).unwrap_or_else(|e| panic!("{}: {e}", *d.arma)).modelo;
        let pal = m.palette().unwrap();
        let (l, _) = animar(&m, &clip(golpe), &[0.0, 90.0, 225.0], &VolOpt::default()).unwrap();
        l.iter().flat_map(|a| a.frames.iter().step_by(3)).map(|f| f.sprite.px.iter().map(|&p| if p == 0 { [0; 3] } else { pal.rgb(p) }).collect()).collect()
    };
    let armas = ARMAS.iter().filter(|a| !["nenhuma", "adagas"].contains(&a.0)).map(|a| (a.0, a.2, true));
    let escudos = ESCUDOS.iter().filter(|e| !["nenhum", "chama", "frasco"].contains(&e.0)).map(|e| (e.0, "block", false));
    armas.chain(escudos).collect::<Vec<_>>().par_iter().for_each(|&(n, golpe, arma)| {
        // O escudo e o livro do catálogo tomam a cor da roupa; o descrito é da cor que está escrita nele.
        let campo = match n { "torre" | "livro" => "vermelho", "redondo" => "madeira", _ => "azul" };
        let faz = |e: Empunhado| pede(|d| if arma { d.arma = e } else { d.escudo = e; d.cores.insert("escudo".into(), campo.into()); });
        let (a, b) = (ve(&faz(n.into()), golpe), ve(&faz(descreve(n)), golpe));
        // Tons parecidos se juntam pela ordem em que entram na paleta, e a da descrição pode ser outra: conta o que se vê.
        let outra = |p: &[u8; 3], q: &[u8; 3]| p.iter().zip(q).any(|(a, b)| a.abs_diff(*b) > 18);
        let dif: usize = a.iter().zip(&b).map(|(x, y)| if x.len() != y.len() { 9999 } else { x.iter().zip(y).filter(|(p, q)| outra(p, q)).count() }).sum();
        let total: usize = a.iter().flatten().filter(|p| **p != [0; 3]).count();
        assert!(dif * 200 <= total, "{n}: {dif} de {total} pixels diferentes");
    });
}

#[test]
fn todo_porte_muda_a_largura() {
    let larg = |p: &str| {
        let c = criar(&pede(|d| (d.porte, d.altura) = (p.into(), 80.0))).unwrap();
        assert_eq!(rosto(&c.modelo), Vec::<String>::new(), "{p}");
        let (a, _) = animar(&c.modelo, &parado(), &[0.0], &VolOpt::default()).unwrap();
        a[0].frames[0].sprite.px.iter().filter(|&&p| p != 0).count()
    };
    let l = PORTES.map(larg);
    assert!(l[0] < l[1] && l[1] < l[2] && l[2] < l[3] && l[1] < l[4], "{PORTES:?} {l:?}");
}

#[test]
fn pedido_errado_diz_o_que_existe() {
    let erra = |f: fn(&mut Pedido)| criar(&pede(f)).err().expect("devia recusar");
    assert!(erra(|d| d.raca = "centauro".into()).contains("anao"));
    assert!(erra(|d| d.arma = "bazuca".into()).contains("machado"));
    assert!(erra(|d| d.escudo = "porta".into()).contains("redondo"));
    assert!(erra(|d| d.roupa = vec![Item::ler("smoking")]).contains("tunica"));
    assert!(erra(|d| d.roupa = vec![Item::ler("capa:furtacor")]).contains("verde"));
    assert!(erra(|d| d.porte = "enorme".into()).contains("gordo"));
    assert!(erra(|d| d.cabelo = "topete".into()).contains("moicano"));
    assert!(erra(|d| { d.cores.insert("nariz".into(), "azul".into()); }).contains("principal"));
    assert!(erra(|d| { d.cores.insert("capa".into(), "vermelho".into()); }).contains("não veste 'capa'"));
    assert!(erra(|d| (d.arma, d.escudo) = ("montante".into(), "torre".into())).contains("duas mãos"));
    assert!(erra(|d| d.altura = 9.0).contains("24"));
}

/// A cor pode ser dita pelo nome da peça, e vale mais que a escrita na roupa.
#[test]
fn cor_pelo_nome_da_peca() {
    let veste = |r: &[&str], c: &[(&str, &str)]| {
        let d = pede(|d| { d.roupa = r.iter().map(|t| Item::ler(t)).collect(); d.cores = c.iter().map(|x| (x.0.to_string(), x.1.to_string())).collect(); });
        criar(&d).unwrap_or_else(|e| panic!("{c:?}: {e}")).modelo.enxuto().unwrap()
    };
    let pronta = veste(&["tunica", "calca:preto", "capa:vermelho", "botas"], &[]);
    assert!(veste(&["tunica", "calca:preto", "capa:verde", "botas"], &[("capa", "vermelho")]) == pronta, "capa");
    assert!(veste(&["tunica", "calca", "capa", "botas"], &[("Calças", "preto"), ("capa", "vermelho")]) == pronta, "calça");
    assert!(veste(&["tunica"], &[("barba", "preto")]) == veste(&["tunica"], &[("barba", "preto"), ("cabelo", "preto")]), "cabelo segue a barba");
    let olho = veste(&["tunica"], &[("olhos", "#226fd6")]);
    assert_eq!(olho["cabeca_3d"]["olhos"]["cor"], "#226fd6");
}

#[test]
fn a_ficha_gravada_refaz_o_mesmo_desenho() {
    let c = criar(&pede(|d| {
        (d.raca, d.arma, d.barba) = ("anao".into(), "machado".into(), "longa".into());
        d.roupa = ["cota", "capa:verde", "botas", "cinto", "elmo_chifres"].map(Item::ler).to_vec();
    }))
    .unwrap();
    let m: Modelo = serde_json::from_value(c.modelo.enxuto().unwrap()).unwrap();
    m.validar().unwrap();
    let (a, b) = (vistas(&c.modelo), vistas(&m));
    let (n, dif) = a.iter().zip(&b).fold((0, 0), |t, (x, y)| { assert_eq!(x.len(), y.len()); (t.0 + x.iter().filter(|&&p| p != 0).count(), t.1 + x.iter().zip(y).filter(|(p, q)| p != q).count()) });
    assert!(dif * 50 < n, "{dif} de {n} pixels mudaram com o arredondamento da ficha");
}

#[test]
fn cabeca_3d_recusa_o_que_nao_combina() {
    let c = criar(&pede(|_| {})).unwrap();
    let muda = |f: &dyn Fn(&mut serde_json::Value)| { let mut v = c.modelo.enxuto().unwrap(); f(&mut v); serde_json::from_value::<Modelo>(v).map_err(|e| e.to_string()).and_then(|m| m.validar()).unwrap_err() };
    assert!(muda(&|v| v["cabeca_pintada"] = serde_json::json!({"formas": [], "vistas": {}})).contains("não as duas"));
    assert!(muda(&|v| v["cabeca_3d"]["raca"] = "dragao".into()).contains("felino"));
    assert!(muda(&|v| v["cabeca_3d"]["olhos"] = serde_json::json!({"cor": "azulado"})).contains("#rrggbb"));
    assert!(muda(&|v| v["formas"][0]["textura"] = serde_json::json!({"tipo": "bolinha", "passo": 2})).contains("escama"));
}
