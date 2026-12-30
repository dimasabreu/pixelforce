//! Ícones: todo item do catálogo se lê, o que não se lê é reprovado, e a receita em JSON desenha o mesmo ícone.
use pf_volume::{descrever, entender_item, itens, Item, ItemDescrito, ItemOpt, Pedir, ARMAS, CAMPOS, ESCUDOS, ITENS, PECAS};
use serde_json::json;
use std::collections::BTreeSet;

fn pede(l: &[&str]) -> Vec<Pedir> {
    l.iter().map(|n| Item::ler(n).into()).collect()
}
fn em(t: usize) -> ItemOpt {
    ItemOpt { tamanho: t, ..Default::default() }
}

#[test]
fn todo_item_do_catalogo_se_le_nos_tamanhos_de_jogo() {
    let nomes: Vec<&str> = ITENS.iter().map(|i| i.0).collect();
    assert_eq!(nomes.iter().collect::<BTreeSet<_>>().len(), nomes.len(), "nome repetido no catálogo");
    for t in [24, 32, 48] {
        let (l, pal) = itens(&pede(&nomes), &em(t)).unwrap();
        for i in &l {
            assert!(i.defeitos.is_empty() || t == 24, "{} em {t} px: {:?}", i.nome, i.defeitos);
            assert!(i.sprite.count_opaque() > t * t / 8, "{} em {t} px quase vazio", i.nome);
            assert!(i.sprite.px.iter().all(|&p| (p as usize) < pal.colors.len()));
        }
        // Em 24 px alguns não cabem; aí o programa diz qual tamanho serve.
        let ruins: Vec<_> = l.iter().filter(|i| !i.defeitos.is_empty()).map(|i| (&i.nome, i.serve, &i.defeitos)).collect();
        assert!(ruins.len() <= 10, "em {t} px: {ruins:?}");
        assert!(ruins.iter().all(|r| r.1.is_some()), "sem tamanho sugerido: {ruins:?}");
    }
}

/// Quem veste o personagem com `criar` pede o ícone da mesma peça com o mesmo nome. Só o que é parte do corpo, como
/// uma cauda, não vai para o inventário.
#[test]
fn o_que_criar_conhece_tem_icone_com_o_mesmo_nome() {
    let nomes: Vec<&str> = PECAS.iter().map(|p| p.0).chain(ARMAS.iter().map(|a| a.0)).chain(ESCUDOS.iter().map(|e| e.0)).filter(|n| !matches!(*n, "nenhuma" | "nenhum" | "cascos" | "garras" | "crista" | "antena") && !n.starts_with("cauda_")).collect();
    let (l, _) = itens(&pede(&nomes), &em(32)).unwrap();
    assert_eq!(l.len(), nomes.len());
}

#[test]
fn doze_itens_misturados_cabem_em_uma_paleta_de_colecao() {
    let (l, pal) = itens(&pede(&["pocao_vida", "pocao_mana", "espada", "machado", "arco", "escudo", "elmo", "botas", "anel", "pergaminho", "chave", "moeda"]), &em(32)).unwrap();
    let usadas: BTreeSet<u8> = l.iter().flat_map(|i| i.sprite.px.iter().copied()).filter(|&p| p != 0).collect();
    assert!(usadas.len() <= 48, "{} cores", usadas.len());
    assert!(pal.len() <= 56);
}

#[test]
fn pequeno_demais_reprova_e_diz_o_tamanho_que_serve() {
    let (l, _) = itens(&pede(&["chave"]), &em(12)).unwrap();
    assert!(!l[0].defeitos.is_empty(), "uma chave em 12 px não mostra o furo da argola");
    let t = l[0].serve.expect("tem de sugerir um tamanho");
    assert!(t > 12);
    assert!(itens(&pede(&["chave"]), &em(t)).unwrap().0[0].defeitos.is_empty());
}

#[test]
fn a_luz_vem_da_esquerda_em_toda_a_colecao() {
    let (l, pal) = itens(&pede(&["pocao", "fruta", "ovo", "escudo", "gota", "pedra", "bomba"]), &em(48)).unwrap();
    for i in &l {
        let s = &i.sprite;
        let b = s.bbox().unwrap();
        let meio = (b.x0 + b.x1) / 2;
        let luz = |de: i32, ate: i32| {
            let v: Vec<f32> = (de..ate).flat_map(|x| (b.y0 + 2..b.y1 - 2).map(move |y| (x, y))).filter(|&(x, y)| s.opaque(x, y)).map(|(x, y)| pal.luma(s.get(x, y))).collect();
            v.iter().sum::<f32>() / v.len().max(1) as f32
        };
        assert!(luz(b.x0 + 2, meio) > luz(meio, b.x1 - 2), "{}: o lado esquerdo tem de ser o mais claro", i.nome);
    }
}

#[test]
fn a_receita_em_json_desenha_o_mesmo_icone() {
    for i in ITENS {
        let um = Item::ler(i.0);
        let d = descrever(&um, 32).unwrap_or_else(|e| panic!("{}: {e}", i.0));
        let texto = serde_json::to_string(&d).unwrap();
        let volta: ItemDescrito = serde_json::from_str(&texto).unwrap_or_else(|e| panic!("{}: {e}", i.0));
        assert_eq!(d, volta);
        let (a, pa) = itens(&[um.into()], &em(32)).unwrap();
        let (b, pb) = itens(&[Pedir::Descrito(volta)], &em(32)).unwrap_or_else(|e| panic!("{e}"));
        let cor = |s: &pf_core::Sprite, p: &pf_core::Palette| s.px.iter().map(|&c| if c == 0 { [0, 0, 0] } else { p.rgb(c) }).collect::<Vec<_>>();
        let difere = cor(&a[0].sprite, &pa).iter().zip(cor(&b[0].sprite, &pb)).filter(|(x, y)| *x != y).count();
        assert!(difere == 0, "{}: a receita escrita desenha outra coisa em {difere} px", i.0);
        assert!(b[0].defeitos.is_empty(), "{}: {:?}", i.0, b[0].defeitos);
    }
}

#[test]
fn item_descrito_errado_explica_o_erro() {
    let erro = |v: serde_json::Value| -> String {
        match serde_json::from_value::<ItemDescrito>(v) {
            Err(e) => e.to_string(),
            Ok(d) => itens(&[Pedir::Descrito(d)], &em(32)).err().unwrap_or_default(),
        }
    };
    let caso = |f: serde_json::Value, quer: &str| {
        let e = erro(json!({"nome": "x", "formas": [f]}));
        assert!(e.contains(quer), "esperava '{quer}' em: {e}");
    };
    caso(json!({"tipo": "cubo", "cor": "ouro"}), "use torno, via");
    caso(json!({"tipo": "bola", "centro": [0, 0, 0], "tamanho": [0.4, 0.4, 0.4]}), "falta 'cor'");
    caso(json!({"tipo": "bola", "cor": "ouro", "tamanho": [0.4, 0.4, 0.4]}), "falta 'centro'");
    caso(json!({"tipo": "torno", "cor": "ouro", "pontos": [[0, 0, 0], [1, 1, 1]]}), "tem 2 números");
    caso(json!({"tipo": "torno", "cor": "ouro", "pontos": [[0.4, 0.1], [-0.4, 0.1]]}), "o torno sobe");
    caso(json!({"tipo": "bola", "cor": "ouro", "centro": [0, 0, 0], "tamanho": [0.4, 0.4, 0.4], "z": 0.3}), "'z' não é campo de bola");
    caso(json!({"tipo": "bola", "cor": "burro quando foge", "centro": [0, 0, 0], "tamanho": [0.4, 0.4, 0.4]}), "desconhecida");
    caso(json!({"tipo": "bola", "couleur": "ouro"}), "couleur");
    assert!(erro(json!({"nome": "x"})).contains("falta 'formas'"));
    assert!(erro(json!({"nome": "x", "chave": ["lamina"], "formas": [{"tipo": "bola", "cor": "ouro", "centro": [0, 0, 0], "tamanho": [0.4, 0.4, 0.4]}]})).contains("não é nome de nenhuma forma"));
    let e = itens(&pede(&["espda"]), &em(32)).err().unwrap();
    assert!(e.contains("Quis dizer 'espada'?"), "{e}");
    assert_eq!(CAMPOS.len(), 9);
}

/// Parte escondida ou grudada no tom do contorno tem de reprovar.
#[test]
fn item_descrito_com_parte_escondida_reprova() {
    let d: ItemDescrito = serde_json::from_value(json!({"nome": "cofre", "formas": [
        {"tipo": "caixa", "nome": "caixa", "cor": "madeira", "centro": [0, 0, 0], "tamanho": [0.5, 0.4, 0.3]},
        {"tipo": "bola", "nome": "fechadura", "cor": "ouro", "metal": true, "centro": [0, 0, 0], "tamanho": [0.1, 0.1, 0.1]}
    ]})).unwrap();
    let (l, _) = itens(&[Pedir::Descrito(d)], &em(32)).unwrap();
    assert!(l[0].defeitos.iter().any(|e| e.contains("fechadura")), "a fechadura está dentro da caixa: {:?}", l[0].defeitos);
}

/// A cor pedida aparece em todo item do catálogo: ninguém pede fogo azul e recebe laranja sem aviso.
/// Um pedido de verdade vem em palavras, não em nome:cor:detalhe.
#[test]
fn item_pedido_em_palavras() {
    let v = |t: &str| entender_item(t).map(|i| (i.nome, i.cor, i.detalhe, i.sobrou.join(" "))).unwrap_or(("", "".into(), "".into(), "".into()));
    for (t, nome, cor, detalhe, sobrou) in [
        ("espada de ferro", "espada", "ferro", "", ""),
        ("anel de ouro", "anel", "", "ouro", ""),
        ("anel de rubi", "anel", "vermelho", "", ""),
        ("poção verde", "pocao", "verde", "", ""),
        ("poção grande de vida", "pocao_vida", "", "", "grande"),
        ("três poções de mana", "pocao_mana", "", "", ""),
        ("elmo de ferro com chifres", "elmo_chifres", "ferro", "", ""),
        ("capa vermelha e dourada", "capa", "vermelho", "dourado", ""),
        ("golden key", "chave", "dourado", "", ""),
        ("arco élfico", "arco", "", "", ""),
        ("arco serrilhado", "arco", "", "", "serrilhado"),
        ("barril", "", "", "", ""),
    ] {
        assert_eq!(v(t), (nome, cor.into(), detalhe.into(), sobrou.into()), "{t}");
    }
    // O tema pinta a lâmina, a ponta da flecha e o tecido.
    assert!(v("espada flamejante").1.starts_with('#') && v("flecha de fogo").2.starts_with('#') && v("capa de gelo").2.starts_with('#'));
    // A cor escrita depois dos dois-pontos vale na lâmina; as chamas continuam lá.
    let (l, pal) = itens(&pede(&["espada flamejante:azul", "espada:azul"]), &em(32)).unwrap();
    let cor = |i: usize| l[i].sprite.px.iter().filter(|&&p| p != 0).map(|&p| pal.colors[p as usize]).collect::<std::collections::BTreeSet<_>>();
    let azul = |c: &&[u8; 3]| c[2] > 120 && c[2] > c[0].saturating_add(40);
    let desenho = |i: usize| &l[i].sprite.px;
    assert!(desenho(0) != desenho(1), "faltaram as chamas");
    assert!(cor(0).iter().filter(azul).count() >= 2 && cor(1).iter().filter(azul).count() >= 2, "{:?} {:?}", cor(0), cor(1));
}

#[test]
fn a_cor_pedida_aparece_em_todo_item() {
    use rayon::prelude::*;
    let cores = |t: String| {
        let (l, p) = itens(&[Item::ler(&t).into()], &ItemOpt::default()).unwrap();
        l[0].sprite.px.iter().map(|&i| if i == 0 { None } else { Some(p.rgb(i)) }).collect::<Vec<_>>()
    };
    let l: Vec<String> = ITENS.par_iter().filter_map(|i| {
        let (a, b) = (cores(format!("{}:azul", i.0)), cores(format!("{}:verde", i.0)));
        let n = a.iter().flatten().count().max(1);
        let m = a.iter().zip(&b).filter(|(x, y)| x != y).count() * 100 / n;
        (m < 8).then(|| format!("{} {m}%", i.0))
    }).collect();
    assert!(l.is_empty(), "sem efeito em {}: {l:?}", l.len());
}
