//! Telas: as prontas saem aprovadas em toda resolução e tema, cada regra do veredito pega a falha dela e o JSON
//! gravado refaz os mesmos pixels.
use pf_core::{Palette, Sprite};
use pf_ui::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;

const RESOLUCOES: [(i32, i32); 6] = [(320, 180), (384, 216), (480, 270), (640, 360), (960, 540), (270, 480)];

fn liso(w: i32, h: i32) -> Arte {
    let mut s = Sprite::new(w as usize, h as usize);
    s.px.fill(1);
    (s, Palette::from_colors(&[[200, 160, 90]]))
}

/// Ícones e imagens de mentira, no tamanho que a tela pede: aqui se confere a montagem, não o desenho do item.
fn recursos(t: &mut Tela, k: &Kit) -> Recursos {
    arrumar(t, k, &Recursos::default());
    let mut r = Recursos { icones: pedidos(t).into_iter().map(|(n, l)| ((n, l), liso(l, l))).collect(), ..Default::default() };
    t.cada(|n| if n.tipo == "imagem" { r.imagens.insert(n.arquivo.clone(), liso(n.w, n.h)); });
    r
}

fn pronta(nome: &str, k: &Kit, (w, h): (i32, i32), d: &Dados) -> Montada {
    let mut t = tela_pronta(nome, k, w, h, None, d).unwrap();
    let r = recursos(&mut t, k);
    montar(&t, k, &r).unwrap()
}

#[test]
fn as_telas_prontas_passam_em_toda_resolucao_e_tema() {
    std::thread::scope(|s| {
        for (tema, _) in temas() {
            s.spawn(move || {
                let k = kit(tema).unwrap();
                for (nome, ..) in TELAS {
                    for r in RESOLUCOES {
                        let m = pronta(nome, &k, r, &Dados::exemplo(nome));
                        assert!(m.falhas.is_empty(), "{tema}/{nome} {r:?}: {:?}", m.falhas);
                        assert!((m.sprite.w as i32, m.sprite.h as i32) == r && m.sprite.px.iter().all(|&v| v != 0 && (v as usize) < m.palette.colors.len()), "{tema}/{nome} {r:?}: buraco no desenho");
                    }
                }
            });
        }
    });
}

/// Pouco ou muito de tudo o que um jogo põe de verdade: a tela se arruma sozinha.
#[test]
fn as_telas_prontas_se_ajustam_ao_conteudo_do_jogo() {
    let k = kit("pergaminho").unwrap();
    let itens = |n: usize| itens_com_ficha().take(n).map(|i| format!("{i}:3")).collect::<Vec<_>>().join(", ");
    let missao = |i: i32| json!({"nome": format!("Missão número {i}"), "tipo": "secundaria", "quem": "Bento", "texto": "Leve a carta até o farol antes que a maré suba e volte com a resposta.", "objetivos": ["Achar o barco", "Remar até o farol", "Entregar a carta", "Esperar a resposta", "Voltar: 0/1"], "recompensa": "moeda:99, gema, livro, anel"});
    for caso in [
        json!({"itens": itens(1), "selecionado": 9}),
        json!({"itens": itens(3)}),
        json!({"itens": itens(10)}),
        json!({"moedas": 9999999, "vida": [999, 999], "mana": [999, 999], "nivel": 99, "xp": [99999, 100000]}),
        json!({"moedas": 0, "vida": [1, 20], "mana": [0, 10], "nivel": 0, "xp": [0, 10]}),
        json!({"personagem": "Bartolomeu Vasconcelos", "classe": "Cavaleiro das Sombras", "lugar": "Floresta dos Ventos Uivantes", "chefe": {"nome": "Xarathul, o Soberano das Marés"}, "titulo": "Armazém do Porto Velho"}),
        json!({"respostas": ["Sim"], "opcoes": ["Jogar"], "abas": ["Tudo"], "missoes": [{"nome": "Um", "texto": "Dois.", "objetivos": ["Três"]}], "ajustes": [{"nome": "Som", "tipo": "chave", "valor": 1}], "estatisticas": [["Mortes", 3]], "atributos": [["Força", 3]]}),
        json!({"respostas": [], "opcoes": ["Jogar"], "missoes": [], "aviso": "", "lugar": "", "subtitulo": "", "estatisticas": [], "atributos": [], "equipados": [], "itens": []}),
        json!({"opcoes": ["Continuar", "Novo jogo", "Carregar", "Opções", "Créditos", "Sair"], "respostas": ["Sim, claro", "Não, obrigado", "Conte mais", "Até logo"], "estatisticas": [["Tempo", "2h"], ["Ouro", 12], ["Mortes", 3], ["Baús", "4/20"], ["Chefes", 2]]}),
        json!({"missoes": (0..8).map(missao).collect::<Vec<_>>(), "selecionado": 7}),
        json!({"atributos": (0..10).map(|i| json!([format!("Atributo {i}"), i * 11])).collect::<Vec<_>>(), "ajustes": (0..12).map(|i| json!({"nome": format!("Ajuste {i}"), "tipo": "deslizante", "valor": i * 8})).collect::<Vec<_>>(), "selecionado": 7}),
    ] {
        for (nome, ..) in TELAS {
            let d = Dados::exemplo(nome).trocar(&caso).unwrap();
            for r in RESOLUCOES {
                let m = pronta(nome, &k, r, &d);
                assert!(m.falhas.is_empty(), "{nome} {r:?} com {caso}: {:?}", m.falhas);
            }
        }
    }
}

/// Conteúdo vazio não derruba nada; o que não cabe vira falha, nunca pane nem letra cortada em silêncio.
#[test]
fn conteudo_vazio_ou_exagerado_nao_derruba_a_tela() {
    let k = kit("madeira").unwrap();
    let nome = "Extraordinariamente inconstitucionalissimamente";
    for (tela, ..) in TELAS {
        let exemplo = Dados::exemplo(tela);
        let muito = Dados {
            titulo: nome.repeat(3),
            personagem: nome.into(),
            itens: vec![Posto { item: "espada".into(), quantidade: 99_999_999, tecla: "Espaço".into(), recarga: 1.0 }; 90],
            opcoes: vec![nome.into(); 14],
            respostas: vec![nome.repeat(2); 7],
            abas: vec![nome.into(); 6],
            missoes: vec![Missao { nome: nome.into(), objetivos: vec![Objetivo { texto: nome.repeat(3), feito: false }; 12], ..Default::default() }; 12],
            falas: vec![Fala { quem: nome.into(), texto: nome.repeat(20), retrato: String::new() }],
            chefe: Chefe { nome: nome.repeat(3), vida: [5.0, 10.0], fases: 40, ..Default::default() },
            ..exemplo.clone()
        };
        for r in RESOLUCOES {
            pronta(tela, &k, r, &Dados::default());
            let m = pronta(tela, &k, r, &muito);
            // Status e opções só usam o título daqui; em tela grande cabe quase tudo.
            if !["status", "opcoes"].contains(&tela) && r.0 <= 480 {
                assert!(!m.falhas.is_empty(), "{tela} {r:?}: aceitou o que não cabe");
            }
        }
    }
}

#[test]
fn o_json_gravado_refaz_a_mesma_tela() {
    let k = kit_com("ferro", &BTreeMap::from([("moldura".to_string(), "#4a6a8a".to_string())])).unwrap();
    for (nome, ..) in TELAS {
        for r in [(320, 180), (270, 480)] {
            let mut t = tela_pronta(nome, &k, r.0, r.1, None, &Dados::exemplo(nome)).unwrap();
            let rec = recursos(&mut t, &k);
            let a = montar(&t, &k, &rec).unwrap();
            let escrito = serde_json::to_string_pretty(&a.tela).unwrap();
            let lida = Tela::ler(&serde_json::from_str(&escrito).unwrap()).unwrap();
            assert!(lida == a.tela, "{nome} {r:?}: o que se leu não é o que se gravou");
            let b = montar(&lida, &kit_com(&lida.tema, &lida.cores).unwrap(), &rec).unwrap();
            assert!(b.tela == a.tela && b.sprite == a.sprite && b.palette == a.palette, "{nome} {r:?}: refeita saiu outra");
        }
    }
}

#[test]
fn cada_exemplo_da_gramatica_monta_sem_falha() {
    let k = kit("madeira").unwrap();
    for (tipo, campos, _, exemplo) in TIPOS {
        let no: Value = serde_json::from_str(exemplo).unwrap();
        let mut t = Tela::ler(&json!({"nome": "t", "tema": "madeira", "largura": 320, "altura": 180, "nos": [no]})).unwrap();
        let mut r = recursos(&mut t, &k);
        r.imagens.insert("heroi.png".into(), liso(48, 48));
        let m = montar(&t, &k, &r).unwrap();
        assert!(m.falhas.is_empty(), "{tipo}: {:?}", m.falhas);
        // Campo anunciado que o nó não tem seria recusado na leitura.
        for c in campos.split(' ') {
            let e = serde_json::from_value::<No>(json!({ c: {"x": 0} })).unwrap_err().to_string();
            assert!(!e.starts_with("unknown field"), "{tipo}: o campo {c} não existe");
        }
    }
}

/// Monta os nós numa tela de 320x180 e devolve as falhas como o usuário as lê.
fn falhas(nos: Value, rec: &Recursos) -> Vec<String> {
    let t = Tela::ler(&json!({"nome": "teste", "tema": "madeira", "largura": 320, "altura": 180, "nos": nos})).unwrap();
    montar(&t, &kit("madeira").unwrap(), rec).unwrap().falhas.into_iter().map(|f| format!("{}: {}", f.no, f.erro)).collect()
}

/// A falha provocada aparece uma vez só, no nó certo, com o que mudar.
#[track_caller]
fn reprova(nos: Value, no: &str, trechos: &[&str]) {
    let l = falhas(nos, &Recursos::default());
    assert!(l.len() == 1 && l[0].starts_with(&format!("{no}: ")) && trechos.iter().all(|t| l[0].contains(t)), "esperava em '{no}' {trechos:?}; veio {l:#?}");
}

#[track_caller]
fn aprova(nos: Value) {
    let l = falhas(nos, &Recursos::default());
    assert!(l.is_empty(), "{l:#?}");
}

#[test]
fn reprova_texto_que_nao_cabe_com_os_pixels_que_faltam() {
    let frase = "Espada de duas mãos";
    let falta = format!("faltam {} px de largura (cabem 40)", largura(Fonte::Pequena, frase) - 40);
    reprova(json!([{"tipo": "texto", "nome": "item", "texto": frase, "x": 8, "y": 8, "w": 40}]), "item", &[&falta]);
    let botao = largura(Fonte::Pequena, "Continuar") + 16;
    reprova(json!([{"tipo": "botao", "nome": "ir", "texto": "Continuar", "x": 8, "y": 8, "w": botao - 3, "h": 22}]), "ir", &["faltam 3 px"]);
    aprova(json!([{"tipo": "botao", "nome": "ir", "texto": "Continuar", "x": 8, "y": 8, "w": botao, "h": 22}]));
    let alto = quebrar(Fonte::Pequena, frase, 40).len() as i32 * Fonte::Pequena.linha();
    let quebrado = |h: i32| json!([{"tipo": "texto", "nome": "item", "texto": frase, "quebra": true, "x": 8, "y": 8, "w": 40, "h": h}]);
    reprova(quebrado(alto - 5), "item", &["faltam 5 px de altura", &format!("aumente h para {alto}")]);
    aprova(quebrado(alto));
    reprova(json!([{"tipo": "texto", "nome": "nome_do_jogo", "texto": "Valdória", "fonte": "gigante", "x": 0, "y": 8, "w": 60, "h": 48}]), "nome_do_jogo", &["o título não cabe", "(cabem 60)"]);
}

#[test]
fn reprova_letra_que_nao_se_le() {
    let k = kit("madeira").unwrap();
    let fundo = pf_core::color::hex(k.palette.rgb(k.palette.ramp("fundo").unwrap().idx[2]));
    let com = |cor: &str| json!([{"tipo": "grupo", "nome": "caixa", "peca": "painel", "x": 8, "y": 8, "w": 160, "h": 60, "filhos": [{"tipo": "texto", "nome": "aviso", "texto": "Perigo", "cor": cor, "x": 16, "y": 20}]}]);
    reprova(com(&fundo), "aviso", &["contraste 1.", "o mínimo é 4.5", "Troque \"cor\" por \"texto\""]);
    // Os papéis de cor se ajustam ao que está atrás: todos se leem.
    for papel in ["texto", "apagado", "titulo", "ouro", "bom", "ruim"] {
        aprova(com(papel));
    }
}

#[test]
fn reprova_no_fora_do_lugar_e_o_conserto_resolve() {
    let em = |x: i32, y: i32| json!([{"tipo": "peca", "nome": "risco", "peca": "divisoria", "x": x, "y": y, "w": 80, "h": 7}]);
    reprova(em(260, 20), "risco", &["sai 20 px da tela, à direita", "x: 260 → 240"]);
    aprova(em(240, 20));
    reprova(em(20, -4), "risco", &["sai 4 px da tela, em cima", "y: -4 → 0"]);
    let dentro = |y: i32, w: i32, sobre: bool| json!([{"tipo": "grupo", "nome": "caixa", "peca": "painel", "x": 20, "y": 20, "w": 120, "h": 80, "filhos": [{"tipo": "peca", "nome": "risco", "peca": "divisoria", "x": 16, "y": y, "w": w, "h": 7, "sobre": sobre}]}]);
    reprova(dentro(78, 80, false), "risco", &["do espaço de 'caixa', embaixo", "y: 78 →"]);
    reprova(dentro(30, 130, false), "risco", &["não cabe em 'caixa'", "w: 130", "diminua w"]);
    // Placa presa na borda da janela é de propósito.
    aprova(dentro(78, 80, true));
}

#[test]
fn reprova_vizinhos_sobrepostos_e_nome_repetido() {
    let dois = |b: &str, x: i32, sobre: bool| json!([
        {"tipo": "slot", "nome": "a", "x": 10, "y": 10, "w": 40, "h": 40},
        {"tipo": "slot", "nome": b, "x": x, "y": 10, "w": 40, "h": 40, "sobre": sobre}
    ]);
    reprova(dois("b", 44, false), "b", &["cobre 'a' em 6x40 px", "x: 44 → 50", "\"sobre\": true"]);
    aprova(dois("b", 50, false));
    aprova(dois("b", 44, true));
    reprova(dois("a", 60, false), "a", &["nome repetido"]);
}

#[test]
fn reprova_icone_errado_ou_maior_que_a_casa() {
    let casa = json!([{"tipo": "slot", "nome": "arma", "icone": "espadda", "x": 10, "y": 10, "w": 40, "h": 40}]);
    reprova(casa.clone(), "arma", &["'espadda'", "32 px"]);
    let com = |a: Arte, motivo: &str| Recursos {
        icones: BTreeMap::from([(("espadda".to_string(), 32), a)]),
        motivos: if motivo.is_empty() { BTreeMap::new() } else { BTreeMap::from([("espadda".to_string(), motivo.to_string())]) },
        ..Default::default()
    };
    assert!(falhas(casa.clone(), &com(liso(32, 32), "")).is_empty());
    assert_eq!(falhas(casa.clone(), &com(liso(48, 48), "")), ["arma: o ícone 'espadda' tem 48x48 e não cabe na casa de 40. Use casa de 54 ou mais"]);
    assert_eq!(falhas(casa, &com(liso(32, 32), "o desenho está ampliado 2 vezes")), ["arma: item 'espadda': o desenho está ampliado 2 vezes"]);
    // Ícone e imagem soltos não se ampliam para encher o nó.
    let solto = json!([{"tipo": "imagem", "nome": "rosto", "arquivo": "rosto.png", "x": 0, "y": 0, "w": 96, "h": 96}]);
    let r = Recursos { imagens: BTreeMap::from([("rosto.png".to_string(), liso(48, 48))]), ..Default::default() };
    let l = falhas(solto.clone(), &r);
    assert!(l.len() == 1 && l[0].contains("48x48") && l[0].contains("96x96"), "{l:?}");
    reprova(solto, "rosto", &["não achei a imagem 'rosto.png'"]);
}

#[test]
fn reprova_letra_sem_desenho_e_conta_que_nao_fecha() {
    reprova(json!([{"tipo": "texto", "nome": "nome", "texto": "Olá 漢", "x": 8, "y": 8}]), "nome", &["'漢'", "pequena"]);
    reprova(json!([{"tipo": "barra", "nome": "vida", "valor": 120, "maximo": 100, "x": 8, "y": 8, "w": 100}]), "vida", &["valor 120", "máximo 100"]);
    reprova(json!([{"tipo": "grade", "nome": "bolsa", "colunas": 2, "linhas": 1, "lado": 40, "itens": ["", "", "", "", ""], "x": 8, "y": 8}]), "bolsa", &["5 itens para 2 casas", "linhas para 3"]);
    reprova(json!([{"tipo": "grade", "nome": "bolsa", "colunas": 2, "linhas": 1, "lado": 40, "trancados": [2], "x": 8, "y": 8}]), "bolsa", &["a casa 2 não existe", "0 a 1"]);
    reprova(json!([{"tipo": "abas", "nome": "secoes", "abas": ["Som", "Vídeo"], "ativa": 2, "x": 8, "y": 8}]), "secoes", &["ativa: 2", "contando do 0"]);
    reprova(json!([{"tipo": "peca", "nome": "fecho", "peca": "painel", "x": 8, "y": 8, "w": 12, "h": 12}]), "fecho", &["precisa de pelo menos"]);
}

#[test]
fn nome_errado_sugere_o_certo() {
    // Na árvore: tipo e campo param a leitura, porque sem eles não há o que desenhar.
    let ler = |no: Value| Tela::ler(&json!({"nome": "t", "largura": 320, "altura": 180, "nos": [no]})).unwrap_err();
    for (no, certo) in [
        (json!({"tipo": "botaoo", "nome": "a"}), "Quis dizer 'botao'"),
        (json!({"tipo": "texto", "nome": "a", "txto": "oi"}), "Quis dizer 'texto'"),
        (json!({"tipo": "texto", "nome": "a", "icone": "espada"}), "nó 'a' (texto)"),
        (json!({"tipo": "texto", "nome": "a", "x": "dez"}), "campo 'x': esperava um número inteiro"),
        (json!({"nome": "a"}), "falta 'tipo'"),
    ] {
        let e = ler(no);
        assert!(e.contains(certo), "{e}");
    }
    // No desenho: o resto sai e o nome errado vira falha.
    reprova(json!([{"tipo": "peca", "nome": "p", "peca": "paineu", "x": 8, "y": 8, "w": 64, "h": 48}]), "p", &["Quis dizer 'painel'"]);
    reprova(json!([{"tipo": "texto", "nome": "p", "texto": "Oi", "fonte": "medio", "x": 8, "y": 8}]), "p", &["Quis dizer 'media'"]);
    reprova(json!([{"tipo": "texto", "nome": "p", "texto": "Oi", "cor": "titlo", "x": 8, "y": 8}]), "p", &["Quis dizer 'titulo'", "#rrggbb"]);
    reprova(json!([{"tipo": "botao", "nome": "p", "texto": "Oi", "estado": "focado", "x": 8, "y": 8}]), "p", &["Quis dizer 'foco'"]);
    reprova(json!([{"tipo": "barra", "nome": "p", "estilo": "vidaa", "valor": 1, "maximo": 1, "x": 8, "y": 8}]), "p", &["Quis dizer 'vida'"]);
    let k = kit("gelo").unwrap();
    assert!(tela_pronta("inventaro", &k, 640, 360, None, &Dados::default()).unwrap_err().contains("Quis dizer 'inventario'"));
    assert!(kit("pergaminnho").unwrap_err().contains("Quis dizer 'pergaminho'"));
}

#[test]
fn cores_trocadas_valem_no_kit_inteiro() {
    let cores = |l: &[(&str, &str)]| l.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<BTreeMap<_, _>>();
    let (original, k) = (kit("madeira").unwrap(), kit_com("madeira", &cores(&[("moldura", "#4a6a8a"), ("Botão", "#7a3a6a")])).unwrap());
    for c in [[0x4a, 0x6a, 0x8a], [0x7a, 0x3a, 0x6a]] {
        assert!(k.palette.colors.contains(&c) && !original.palette.colors.contains(&c), "{c:?} não entrou");
    }
    assert!(k.itens == original.itens && k.atlas != original.atlas && k.defeitos().is_empty(), "{:?}", k.defeitos());
    // Papel claro num tema escuro: a letra escurece junto e as telas continuam aprovadas.
    let claro = kit_com("madeira", &cores(&[("fundo", "#e6d6b4")])).unwrap();
    let luz = |i: usize| claro.palette.rgb(claro.palette.ramp("texto").unwrap().idx[i]).iter().map(|&c| c as u32).sum::<u32>();
    assert!(luz(1) < 300 && claro.defeitos().is_empty(), "{} {:?}", luz(1), claro.defeitos());
    for (nome, ..) in TELAS {
        let m = pronta(nome, &claro, (640, 360), &Dados::exemplo(nome));
        assert!(m.falhas.is_empty(), "{nome}: {:?}", m.falhas);
    }
    assert!(kit_com("madeira", &cores(&[("mooldura", "#fff")])).unwrap_err().contains("Quis dizer 'moldura'"));
    assert!(kit_com("madeira", &cores(&[("moldura", "azul")])).unwrap_err().contains("#rrggbb"));
}

/// Quem não vê a imagem confia no veredito das cores: aceitas, todas as telas se leem; recusadas, a troca sugerida resolve.
#[test]
fn cor_aceita_se_le_em_toda_tela_e_a_recusada_diz_a_certa() {
    std::thread::scope(|s| {
        for (i, (tema, _)) in temas().into_iter().enumerate() {
            s.spawn(move || {
                let mut n = 0x9E37_79B9_7F4A_7C15u64 ^ i as u64;
                let mut sorte = |ate: u64| {
                    (n ^= n << 13, n ^= n >> 7, n ^= n << 17);
                    n % ate
                };
                let (mut aceitas, mut recusadas) = (0, 0);
                for _ in 0..14 {
                    let mut c: BTreeMap<String, String> = (0..1 + sorte(3)).map(|_| (CORES[sorte(12) as usize].0.to_string(), format!("#{:06x}", sorte(1 << 24)))).collect();
                    let k = kit_com(tema, &c).unwrap();
                    let d = k.defeitos();
                    if d.is_empty() {
                        aceitas += 1;
                        for (nome, ..) in TELAS {
                            let m = pronta(nome, &k, (640, 360), &Dados::exemplo(nome));
                            assert!(m.falhas.is_empty(), "{tema} {c:?} em {nome}: {:?}", m.falhas);
                        }
                        continue;
                    }
                    recusadas += 1;
                    for l in &d {
                        match l.split_once("Troque ").and_then(|(_, t)| t.split_once(" por ")) {
                            Some((nome, cor)) => drop(c.insert(nome.into(), cor.into())),
                            None => drop(c.remove("texto")),
                        }
                    }
                    assert!(kit_com(tema, &c).unwrap().defeitos().is_empty(), "{tema} {c:?}: {d:?} não resolve");
                }
                assert!(aceitas > 2 && recusadas > 2, "{tema}: sorteio não testa os dois lados ({aceitas}, {recusadas})");
            });
        }
    });
}

#[test]
fn dados_trocam_so_o_que_vem_escrito() {
    let d = Dados::exemplo("loja");
    let n = d.trocar(&json!({"titulo": "Armas do Zé", "itens": "espada, pocao_vida:5, escudo:azul:2", "fichas": {"espada": {"preco": 999}}, "falas": ["Bom dia!"]})).unwrap();
    assert_eq!((n.titulo.as_str(), n.abas.len(), n.itens.len()), ("Armas do Zé", d.abas.len(), 3));
    assert_eq!((n.itens[1].quantidade, n.itens[2].item.as_str(), n.itens[2].quantidade), (5, "escudo:azul", 2));
    // Só o preço muda; nome, tipo e descrição seguem os do catálogo.
    assert_eq!(n.ficha("espada"), Ficha { preco: 999, ..ficha("espada") });
    assert_eq!(n.falas[0].texto, "Bom dia!");
    for (v, certo) in [(json!({"titlo": "x"}), "Quis dizer 'titulo'"), (json!({"vida": "cheia"}), "campo 'vida'"), (json!({"fichas": {"espada": {"presso": 1}}}), "Quis dizer 'preco'")] {
        let e = d.trocar(&v).unwrap_err();
        assert!(e.contains(certo), "{e}");
    }
    // O que se grava volta inteiro.
    for (t, ..) in TELAS {
        let d = Dados::exemplo(t).com_fichas();
        assert!(Dados::default().trocar(&serde_json::to_value(&d).unwrap()).unwrap() == d, "{t}");
    }
    assert!(itens_com_ficha().all(|i| ficha(i).texto.len() > 5 && ficha(i).preco > 0));
}

/// O jogador aparece no mapinha esteja onde estiver, até no canto do mapa, que é quadrado.
#[test]
fn mapinha_mostra_o_jogador_ate_no_canto_do_mapa() {
    let k = kit("sombrio").unwrap();
    let (w, h, verde) = (90, 60, [60, 140, 60]);
    for (x, y) in [(45, 30), (0, 0), (89, 0), (0, 59), (89, 59), (45, 0), (88, 30)] {
        let m = Miniatura { w, h, cores: vec![verde; (w * h) as usize], marcas: vec![(Marca::Jogador, x, y)] };
        let (s, p) = minimapa_de(&k, 64, &m);
        let papel = &k.palette.ramp("papel").unwrap().idx;
        let cores = [papel[1], papel[3]].map(|i| k.palette.rgb(i));
        let l: Vec<(i32, i32)> = (0..64i32).flat_map(|j| (0..64i32).map(move |i| (i, j))).filter(|&(i, j)| s.opaque(i, j) && cores.contains(&p.rgb(s.get(i, j)))).collect();
        assert_eq!(l.len(), 12, "em ({x}, {y}): px do jogador");
        assert!(l.iter().all(|q| (q.0 - 32).pow(2) + (q.1 - 32).pow(2) <= 25 * 25), "em ({x}, {y}): marca cortada pela beira");
    }
}
