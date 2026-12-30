//! O que as telas prontas escrevem: nomes, falas, itens, preços, missões, ajustes. Tudo tem exemplo em
//! português; quem usa troca só o que quiser, no mesmo JSON que o programa grava ao lado da tela.

use crate::itens::{ficha, Ficha};
use crate::no::{chaves, traduzir, Posto};
use pf_core::Res;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Fala {
    pub quem: String,
    pub texto: String,
    /// Quem fala, como em `Dados::retrato`.
    pub retrato: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Objetivo {
    pub texto: String,
    pub feito: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Missao {
    pub nome: String,
    /// principal, secundaria ou concluida.
    pub tipo: String,
    pub quem: String,
    pub texto: String,
    pub objetivos: Vec<Objetivo>,
    pub recompensa: Vec<Posto>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Chefe {
    pub nome: String,
    /// Como o chefe é, para a imagem de exemplo.
    pub retrato: String,
    pub vida: [f32; 2],
    pub dano: f32,
    /// Em quantos trechos a barra se divide.
    pub fases: u32,
}

/// Uma linha da tela de opções.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Ajuste {
    pub nome: String,
    /// deslizante (valor de 0 a 100), chave (0 ou 1) ou opcao (valor = qual das escolhas, contando do 0).
    pub tipo: String,
    pub valor: f32,
    pub escolhas: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Dados {
    /// Nome do jogo no menu; nome da janela nas outras telas.
    pub titulo: String,
    pub subtitulo: String,
    pub personagem: String,
    /// Como o personagem é: uma frase ("anão guerreiro de barba ruiva"), um .png nativo ou um .json do programa.
    pub retrato: String,
    pub classe: String,
    pub nivel: u32,
    /// [atual, máximo]
    pub vida: [f32; 2],
    pub mana: [f32; 2],
    pub vigor: [f32; 2],
    pub xp: [f32; 2],
    /// Vida perdida agora há pouco: aparece como rastro claro na barra.
    pub dano: f32,
    pub moedas: u32,
    /// Pares [nome, valor], na ordem em que aparecem.
    pub atributos: Vec<(String, String)>,
    pub itens: Vec<Posto>,
    /// Cabeça, corpo, pés, arma, escudo e acessório; "" deixa vago.
    pub equipados: Vec<Posto>,
    pub selecionado: u32,
    /// Casas do fim da bolsa ainda trancadas.
    pub trancados: u32,
    /// Nome, tipo, preço e descrição que trocam os do catálogo.
    pub fichas: BTreeMap<String, Ficha>,
    pub falas: Vec<Fala>,
    pub respostas: Vec<String>,
    pub opcoes: Vec<String>,
    pub abas: Vec<String>,
    pub missoes: Vec<Missao>,
    pub ajustes: Vec<Ajuste>,
    /// Pares [nome, valor] do fim de jogo e da pausa.
    pub estatisticas: Vec<(String, String)>,
    pub chefe: Chefe,
    pub lugar: String,
    pub aviso: String,
    /// Quem mais aparece no cenário, além do herói: frases ("lobo cinza"), nomes de objeto ("bau"), pastas ou folhas do programa.
    pub cena: Vec<String>,
    /// O mapa do canto: uma frase ("floresta com lago") ou o .json do comando mapa. Vazio = o do lugar que está no fundo.
    pub minimapa: String,
}

fn textos<const N: usize>(l: [&str; N]) -> Vec<String> {
    l.map(String::from).to_vec()
}
fn pares<const N: usize>(l: [(&str, &str); N]) -> Vec<(String, String)> {
    l.map(|(a, b)| (a.to_string(), b.to_string())).to_vec()
}
/// "espada, pocao_vida:5" → casas.
pub(crate) fn postos(t: &str) -> Vec<Posto> {
    t.split(',').map(Posto::ler).collect()
}

impl Dados {
    /// Conteúdo de exemplo de uma tela, com cara de jogo pronto.
    pub fn exemplo(tela: &str) -> Dados {
        let base = Dados {
            personagem: "Brida".into(),
            retrato: "guerreira humana de cabelo longo ruivo, couraça, ombreiras, braçadeiras, calça, cinto, botas, capa vermelha e espada".into(),
            classe: "Guerreira".into(),
            nivel: 7,
            vida: [82.0, 100.0],
            mana: [35.0, 60.0],
            vigor: [48.0, 80.0],
            xp: [640.0, 1000.0],
            moedas: 1284,
            ..Default::default()
        };
        let itens = "pocao_vida:5, pocao_mana:3, machado_grande, arco, flecha:24, livro, pergaminho:2, chave, gema:azul, fruta:12, corda, bomba:4, mapa, runa";
        match tela {
            "inventario" => Dados {
                titulo: "Inventário".into(),
                itens: postos(itens),
                equipados: postos("elmo, couraca, botas, espada, escudo:azul, anel:verde"),
                selecionado: 2,
                trancados: 2,
                atributos: pares([("Ataque", "24"), ("Defesa", "18")]),
                ..base
            },
            "hud" => Dados {
                dano: 9.0,
                itens: [("fogo", 0, 0.0), ("gelo", 0, 0.55), ("raio", 0, 0.0), ("bomba", 4, 0.0), ("pocao_vida", 5, 0.0)]
                    .iter()
                    .enumerate()
                    .map(|(i, &(n, q, r))| Posto { item: n.into(), quantidade: q, tecla: (i + 1).to_string(), recarga: r })
                    .collect(),
                missoes: vec![Missao {
                    nome: "A última vela".into(),
                    tipo: "principal".into(),
                    objetivos: vec![Objetivo { texto: "Falar com o coveiro".into(), feito: true }, Objetivo { texto: "Corações de gelo: 1/3".into(), feito: false }],
                    ..Default::default()
                }],
                lugar: "Cripta de São Brás".into(),
                aviso: "Abrir o baú".into(),
                cena: textos(["bau"]),
                ..base
            },
            "dialogo" => Dados {
                falas: vec![Fala { quem: "Malthus, o arquimago".into(), texto: "As chamas não obedecem à coragem, e sim à paciência. Traga três corações de gelo antes que a última vela se apague, e então abrirei o portão para você.".into(), retrato: "mago humano de barba longa branca, robe roxo, cinto, botas, chapéu de mago e cajado".into() }],
                respostas: textos(["Aceito a missão", "Que portão é esse?", "Agora não"]),
                ..base
            },
            "loja" => Dados {
                titulo: "Loja da Tereza".into(),
                abas: textos(["Comprar", "Vender"]),
                falas: vec![Fala { quem: "Dona Tereza".into(), texto: "Tudo de primeira, e sem pechincha!".into(), retrato: "humana gorda de cabelo cinza em coque, vestido verde, avental branco e botas".into() }],
                itens: postos("pocao_vida, pocao_mana, espada, escudo:azul, botas, lanterna, corda, bomba, mapa, arco"),
                selecionado: 2,
                ..base
            },
            "menu" => Dados { titulo: "Sombras de Valdória".into(), opcoes: textos(["Continuar", "Novo jogo", "Opções", "Créditos", "Sair"]), aviso: "Versão 1.0".into(), ..base },
            "pausa" => Dados { titulo: "Pausa".into(), opcoes: textos(["Continuar", "Inventário", "Opções", "Salvar", "Sair para o menu"]), lugar: "Cripta de São Brás".into(), estatisticas: pares([("Tempo", "2h 14min")]), ..base },
            "status" => Dados {
                titulo: "Personagem".into(),
                atributos: pares([("Força", "16"), ("Destreza", "11"), ("Vigor", "14"), ("Magia", "7"), ("Sorte", "9"), ("Ataque", "24"), ("Defesa", "18"), ("Crítico", "12%")]),
                equipados: postos("elmo, couraca, botas, espada, escudo:azul, anel:verde"),
                ..base
            },
            "missoes" => Dados {
                titulo: "Missões".into(),
                missoes: vec![
                    Missao {
                        nome: "A última vela".into(),
                        tipo: "principal".into(),
                        quem: "Malthus".into(),
                        texto: "O farol da cripta está se apagando. Malthus pediu corações de gelo para manter a chama viva até o amanhecer.".into(),
                        objetivos: [("Falar com o coveiro", true), ("Entrar na cripta", true), ("Juntar corações de gelo: 1/3", false), ("Voltar ao arquimago", false)].map(|(t, f)| Objetivo { texto: t.into(), feito: f }).to_vec(),
                        recompensa: postos("moeda:250, amuleto, pocao_vida:2"),
                    },
                    Missao { nome: "O ferreiro sem ferro".into(), tipo: "secundaria".into(), quem: "Bruno".into(), texto: "Leve minério da mina velha até a forja.".into(), objetivos: vec![Objetivo { texto: "Minério: 4/10".into(), feito: false }], recompensa: postos("espada") },
                    Missao { nome: "Cartas perdidas".into(), tipo: "secundaria".into(), quem: "Lia".into(), texto: "O vento levou as cartas da estafeta.".into(), objetivos: vec![Objetivo { texto: "Cartas: 2/5".into(), feito: false }], recompensa: postos("moeda:80") },
                    Missao { nome: "Ratos no moinho".into(), tipo: "concluida".into(), quem: "Moleiro".into(), texto: "O moinho voltou a girar.".into(), objetivos: vec![Objetivo { texto: "Expulsar os ratos".into(), feito: true }], recompensa: postos("pao:6") },
                ],
                ..base
            },
            "opcoes" => Dados {
                titulo: "Opções".into(),
                abas: textos(["Som", "Vídeo", "Controles"]),
                ajustes: [("Música", "deslizante", 70.0), ("Efeitos", "deslizante", 85.0), ("Vozes", "deslizante", 60.0), ("Legendas", "chave", 1.0), ("Vibração", "chave", 0.0)]
                    .map(|(n, t, v)| Ajuste { nome: n.into(), tipo: t.into(), valor: v, escolhas: vec![] })
                    .into_iter()
                    .chain([Ajuste { nome: "Dificuldade".into(), tipo: "opcao".into(), valor: 1.0, escolhas: textos(["Fácil", "Normal", "Difícil"]) }])
                    .collect(),
                ..base
            },
            "fim_de_jogo" => Dados {
                titulo: "Fim de jogo".into(),
                subtitulo: "A última vela se apagou.".into(),
                opcoes: textos(["Tentar de novo", "Voltar ao menu"]),
                estatisticas: pares([("Tempo de jogo", "2h 14min"), ("Inimigos vencidos", "87"), ("Moedas", "1284")]),
                ..base
            },
            "barra_de_chefe" => Dados { chefe: Chefe { nome: "Grumok, o Devorador".into(), retrato: "orc forte de ombreiras de espinho, armadura de couro, braçadeiras, calça, botas, capa preta e machado de guerra".into(), vida: [640.0, 1000.0], dano: 110.0, fases: 3 }, ..base },
            "hotbar" => Dados {
                selecionado: 3,
                itens: ["espada", "arco", "picareta", "tocha", "bomba:4", "pocao_vida:5", "pocao_mana:3", "carne:8"]
                    .iter()
                    .enumerate()
                    .map(|(i, t)| Posto { tecla: (i + 1).to_string(), recarga: if i == 1 { 0.45 } else { 0.0 }, ..Posto::ler(t) })
                    .collect(),
                ..base
            },
            _ => base,
        }
    }

    /// Campos que ainda contam a história do exemplo, e a forma de cada um: quem não os troca entrega o texto de outro jogo.
    pub fn sobrou_do_exemplo(&self, tela: &str) -> Vec<(&'static str, Value)> {
        let e = Dados::exemplo(tela);
        let falas = |d: &Dados| d.falas.iter().map(|f| f.texto.clone()).collect::<Vec<_>>();
        let janela = !["menu", "loja"].contains(&tela);
        [
            ("personagem", self.personagem == e.personagem, json!("...")),
            ("retrato", self.retrato == e.retrato, json!("uma frase, ou a pasta do personagem")),
            ("titulo", !janela && !e.titulo.is_empty() && self.titulo == e.titulo, json!("...")),
            ("subtitulo", !e.subtitulo.is_empty() && self.subtitulo == e.subtitulo, json!("...")),
            ("lugar", !e.lugar.is_empty() && self.lugar == e.lugar, json!("...")),
            ("missoes", !e.missoes.is_empty() && self.missoes == e.missoes, json!([{"nome": "...", "objetivos": ["..."]}])),
            ("falas", !e.falas.is_empty() && falas(self) == falas(&e), json!([{"quem": "...", "texto": "...", "retrato": "uma frase"}])),
            ("respostas", !e.respostas.is_empty() && self.respostas == e.respostas, json!(["..."])),
            ("chefe", !e.chefe.nome.is_empty() && self.chefe.nome == e.chefe.nome, json!({"nome": "...", "retrato": "uma frase"})),
            ("aviso", tela == "hud" && self.aviso == e.aviso, json!("...")),
        ]
        .into_iter()
        .filter(|x| x.1)
        .map(|x| (x.0, x.2))
        .collect()
    }

    /// As frases de história de todos os exemplos.
    pub fn historia() -> BTreeSet<String> {
        let mut l = BTreeSet::new();
        for t in crate::TELAS.iter().map(|t| t.0) {
            let e = Dados::exemplo(t);
            l.extend([e.personagem, e.subtitulo, e.lugar, e.chefe.nome]);
            l.extend([("menu", &e.titulo), ("loja", &e.titulo), ("hud", &e.aviso)].into_iter().filter(|x| x.0 == t).map(|x| x.1.clone()));
            l.extend(e.falas.into_iter().flat_map(|f| [f.quem, f.texto]));
            l.extend(e.missoes.into_iter().flat_map(|m| [m.nome, m.texto].into_iter().chain(m.objetivos.into_iter().map(|o| o.texto))));
        }
        l.remove("");
        l
    }

    /// Troca neste conteúdo só o que o JSON traz. Itens aceitam "espada, pocao_vida:5".
    pub fn trocar(&self, v: &Value) -> Res<Dados> {
        let mut base = serde_json::to_value(self).map_err(|e| e.to_string())?;
        let mut novo = v.as_object().cloned().ok_or("dados: esperava um objeto {\"titulo\": ..., \"itens\": ...}")?;
        let aceitas: Vec<String> = base.as_object().map(|m| m.keys().cloned().collect()).unwrap_or_default();
        chaves(&novo, &aceitas.iter().map(String::as_str).collect::<Vec<_>>(), "dados")?;
        for k in ["itens", "equipados"] {
            if let Some(x) = novo.get_mut(k) {
                casas(x)?;
            }
        }
        if let Some(Value::Array(l)) = novo.get_mut("missoes") {
            for m in l {
                if let Some(x) = m.get_mut("recompensa") {
                    casas(x)?;
                }
                if let Some(Value::Array(o)) = m.get_mut("objetivos") {
                    o.iter_mut().filter(|x| x.is_string()).for_each(|x| *x = json!({"texto": x.clone(), "feito": false}));
                }
            }
        }
        // Ficha incompleta (só o preço, por exemplo) guarda o resto do catálogo.
        if let Some(Value::Object(f)) = novo.get_mut("fichas") {
            for (item, x) in f.iter_mut() {
                let n = x.as_object().cloned().ok_or_else(|| format!("dados: fichas: '{item}' é um objeto {{\"nome\", \"tipo\", \"preco\", \"texto\"}}"))?;
                chaves(&n, &["nome", "tipo", "preco", "texto"], &format!("dados: ficha de '{item}'"))?;
                let mut inteira = json!(self.ficha(item));
                inteira.as_object_mut().into_iter().for_each(|m| m.extend(n.clone()));
                *x = inteira;
            }
        }
        // Uma fala só pode vir como texto.
        if let Some(Value::Array(l)) = novo.get_mut("falas") {
            l.iter_mut().filter(|x| x.is_string()).for_each(|x| *x = json!({"texto": x.clone()}));
        }
        for k in ["atributos", "estatisticas"] {
            if let Some(x) = novo.get_mut(k) {
                duplas(x, k)?;
            }
        }
        for (k, x) in novo {
            // Objeto (chefe) troca campo a campo; o resto troca inteiro.
            match (base.get_mut(&k), x) {
                (Some(Value::Object(b)), Value::Object(n)) if k == "chefe" => b.extend(n),
                (_, x) => base[&k] = x,
            }
            serde_json::from_value::<Dados>(json!({&k: base[&k]})).map_err(|e| format!("dados: campo '{k}': {}", traduzir(&e)))?;
        }
        serde_json::from_value(base).map_err(|e| format!("dados: {}", traduzir(&e)))
    }

    /// Os mesmos dados com a ficha de cada item escrita por extenso, para quem for mudar nome, preço ou descrição.
    pub fn com_fichas(&self) -> Dados {
        let fichas = self.itens.iter().filter(|p| !p.item.is_empty()).map(|p| (p.item.clone(), self.ficha(&p.item))).chain(self.fichas.clone()).collect();
        Dados { fichas, ..self.clone() }
    }

    /// O que escrever sobre um item: a ficha do jogo, se houver; senão a do catálogo.
    pub fn ficha(&self, item: &str) -> Ficha {
        let nome = item.split(':').next().unwrap_or(item);
        self.fichas.get(item).or_else(|| self.fichas.get(nome)).cloned().unwrap_or_else(|| ficha(item))
    }
}

/// Lista de itens em qualquer das formas aceitas: "a, b:3", ["a", "b:3"] ou [{"item": "a"}].
fn casas(v: &mut Value) -> Res<()> {
    let l = match v {
        Value::String(s) => s.split(',').map(|t| json!(Posto::ler(t))).collect(),
        Value::Array(a) => a.iter().map(|x| x.as_str().map_or_else(|| x.clone(), |s| json!(Posto::ler(s)))).collect(),
        _ => return Err("dados: itens é \"espada, pocao_vida:5\" ou uma lista".into()),
    };
    *v = Value::Array(l);
    Ok(())
}

/// [["Força", 14]] ou {"Força": 14}, com valor em número ou texto.
fn duplas(v: &mut Value, k: &str) -> Res<()> {
    let texto = |x: &Value| x.as_str().map_or_else(|| x.to_string(), String::from);
    let l: Option<Vec<Value>> = match &*v {
        Value::Object(m) => Some(Map::iter(m).map(|(n, x)| json!([n, texto(x)])).collect()),
        Value::Array(a) => a.iter().map(|p| p.as_array().filter(|p| p.len() == 2).map(|p| json!([texto(&p[0]), texto(&p[1])]))).collect(),
        _ => None,
    };
    *v = Value::Array(l.ok_or_else(|| format!("dados: {k} é uma lista de pares [[\"Força\", 14], [\"Magia\", 7]]"))?);
    Ok(())
}
