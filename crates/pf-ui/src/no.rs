//! A tela como dados: a mesma árvore que o programa grava, relê e desenha, e que o motor do jogo monta.
//! Cada nó diz o que é (botão, grade, barra...) e onde fica, em pixels nativos, a partir do canto do pai.

use pf_core::Res;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

fn padrao<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

/// Uma tela inteira. As contagens (`selecionado`, `trancados`, `ativa`) começam em 0, como na Godot.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Tela {
    pub nome: String,
    pub tema: String,
    /// Cores trocadas do tema: moldura, fundo, destaque...
    #[serde(skip_serializing_if = "padrao")]
    pub cores: BTreeMap<String, String>,
    pub largura: i32,
    pub altura: i32,
    /// Atrás da interface: "" (liso), "cripta", "floresta:noite", "#rrggbb" ou um .png.
    pub fundo: String,
    /// Quanto o fundo escurece: 0 = como é, 1 = some.
    #[serde(skip_serializing_if = "padrao")]
    pub escurecer: f32,
    /// Ficha das peças, fontes e ícones usados aqui, na mesma pasta. Quem grava é o programa.
    #[serde(skip_serializing_if = "padrao")]
    pub atlas: String,
    pub nos: Vec<No>,
}

/// Um item numa casa de `grade`. No JSON também pode vir como "pocao_vida:5".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Posto {
    /// Nome do ícone; vazio deixa a casa vaga.
    pub item: String,
    #[serde(skip_serializing_if = "padrao")]
    pub quantidade: u32,
    /// Atalho escrito no alto da casa.
    #[serde(skip_serializing_if = "padrao")]
    pub tecla: String,
    /// Parte que falta recarregar, de 0 a 1.
    #[serde(skip_serializing_if = "padrao")]
    pub recarga: f32,
}

impl Posto {
    /// "pocao_vida:5" e "escudo:azul:ouro:2": o último pedaço só de algarismos é a quantidade.
    pub fn ler(t: &str) -> Posto {
        let t = t.trim();
        match t.rsplit_once(':') {
            Some((n, q)) if !q.trim().is_empty() && q.trim().bytes().all(|b| b.is_ascii_digit()) => {
                Posto { item: n.trim().into(), quantidade: q.trim().parse().unwrap_or(u32::MAX), ..Default::default() }
            }
            _ => Posto { item: t.into(), ..Default::default() },
        }
    }
}

/// Um nó da árvore. Só valem os campos do seu `tipo` (veja `TIPOS`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct No {
    pub tipo: String,
    /// Único na tela: vira o nome do nó na cena do jogo.
    pub nome: String,
    /// Sem x ou y, a posição sai da `ancora`.
    #[serde(skip_serializing_if = "padrao")]
    pub x: Option<i32>,
    #[serde(skip_serializing_if = "padrao")]
    pub y: Option<i32>,
    /// 0 = medida pelo conteúdo.
    pub w: i32,
    pub h: i32,
    /// Canto, lado ou centro do pai a que o nó se prende.
    #[serde(skip_serializing_if = "padrao")]
    pub ancora: String,
    /// Fica por cima do vizinho, ou passa da borda do pai, de propósito.
    #[serde(skip_serializing_if = "padrao")]
    pub sobre: bool,
    /// Peça do atlas: a que se desenha, ou o fundo do grupo.
    #[serde(skip_serializing_if = "padrao")]
    pub peca: String,
    #[serde(skip_serializing_if = "padrao")]
    pub estado: String,
    #[serde(skip_serializing_if = "padrao")]
    pub texto: String,
    #[serde(skip_serializing_if = "padrao")]
    pub fonte: String,
    /// Papel da cor (texto, apagado, titulo, ouro, bom, ruim...) ou #rrggbb.
    #[serde(skip_serializing_if = "padrao")]
    pub cor: String,
    /// Cor final da letra e da sombra. Quem calcula é o programa, a partir de `cor`, do tema e do que está atrás.
    #[serde(skip_serializing_if = "padrao")]
    pub rgb: String,
    #[serde(skip_serializing_if = "padrao")]
    pub rgb_sombra: String,
    #[serde(skip_serializing_if = "padrao")]
    pub alinha: String,
    #[serde(skip_serializing_if = "padrao")]
    pub vertical: String,
    #[serde(skip_serializing_if = "padrao")]
    pub efeito: String,
    #[serde(skip_serializing_if = "padrao")]
    pub quebra: bool,
    #[serde(skip_serializing_if = "padrao")]
    pub icone: String,
    #[serde(skip_serializing_if = "padrao")]
    pub quantidade: u32,
    #[serde(skip_serializing_if = "padrao")]
    pub tecla: String,
    #[serde(skip_serializing_if = "padrao")]
    pub recarga: f32,
    #[serde(skip_serializing_if = "padrao")]
    pub arquivo: String,
    /// Parte da imagem que aparece: x, y, largura, altura.
    #[serde(skip_serializing_if = "padrao")]
    pub recorte: Option<[i32; 4]>,
    #[serde(skip_serializing_if = "padrao")]
    pub colunas: i32,
    #[serde(skip_serializing_if = "padrao")]
    pub linhas: i32,
    /// Lado de cada casa da grade.
    #[serde(skip_serializing_if = "padrao")]
    pub lado: i32,
    #[serde(skip_serializing_if = "padrao")]
    pub espaco: i32,
    #[serde(skip_serializing_if = "padrao")]
    pub itens: Vec<Posto>,
    #[serde(skip_serializing_if = "padrao")]
    pub selecionado: Option<i32>,
    #[serde(skip_serializing_if = "padrao")]
    pub trancados: Vec<i32>,
    #[serde(skip_serializing_if = "padrao")]
    pub valor: f32,
    #[serde(skip_serializing_if = "padrao")]
    pub maximo: f32,
    /// Vida perdida há pouco, na mesma unidade do valor.
    #[serde(skip_serializing_if = "padrao")]
    pub dano: f32,
    #[serde(skip_serializing_if = "padrao")]
    pub rotulo: String,
    #[serde(skip_serializing_if = "padrao")]
    pub estilo: String,
    #[serde(skip_serializing_if = "padrao")]
    pub marcada: bool,
    #[serde(skip_serializing_if = "padrao")]
    pub abas: Vec<String>,
    #[serde(skip_serializing_if = "padrao")]
    pub ativa: i32,
    #[serde(skip_serializing_if = "padrao")]
    pub filhos: Vec<No>,
}

/// Campos que todo nó aceita.
const COMUNS: &str = "tipo nome x y w h ancora sobre rgb rgb_sombra";

/// (tipo, campos próprios, o que é, exemplo). É a gramática da tela: a leitura recusa campo fora daqui.
pub const TIPOS: [(&str, &str, &str, &str); 16] = [
    ("grupo", "peca estado filhos", "caixa com nós dentro; peca é o fundo (vazio = sem fundo)", r#"{"tipo":"grupo","nome":"janela","peca":"painel","x":16,"y":16,"w":160,"h":96,"filhos":[]}"#),
    ("peca", "peca estado", "uma peça do atlas", r#"{"tipo":"peca","nome":"risco","peca":"divisoria","x":8,"y":8,"w":80,"h":7}"#),
    ("texto", "texto fonte cor alinha vertical efeito quebra", "escrita; quebra=true divide em linhas na largura w", r#"{"tipo":"texto","nome":"fala","texto":"Olá!","fonte":"media","cor":"titulo","x":8,"y":8}"#),
    ("botao", "texto estado fonte", "botão com texto; estado: normal, foco, pressionado, desativado", r#"{"tipo":"botao","nome":"usar","texto":"Usar","estado":"foco","x":8,"y":8,"w":72}"#),
    ("slot", "icone quantidade estado tecla recarga", "casa de item; estado: vazio, ocupado, selecionado, bloqueado", r#"{"tipo":"slot","nome":"arma","icone":"espada","x":8,"y":8,"w":40,"h":40}"#),
    ("grade", "colunas linhas lado espaco itens selecionado trancados", "casas de item em linhas e colunas", r#"{"tipo":"grade","nome":"bolsa","colunas":4,"linhas":2,"lado":40,"espaco":2,"itens":["espada","pocao_vida:5"],"selecionado":0,"trancados":[7],"x":8,"y":8}"#),
    ("barra", "estilo valor maximo dano rotulo fonte", "medidor; estilo: vida, mana, vigor, xp, chefe", r#"{"tipo":"barra","nome":"vida","estilo":"vida","valor":82,"maximo":100,"dano":10,"rotulo":"82/100","x":8,"y":8,"w":120,"h":14}"#),
    ("marcas", "estilo valor maximo", "fila de corações ou estrelas; aceita meio (2.5)", r#"{"tipo":"marcas","nome":"vidas","estilo":"coracao","valor":2.5,"maximo":5,"x":8,"y":8}"#),
    ("imagem", "arquivo recorte", ".png em tamanho nativo; recorte = [x,y,largura,altura]", r#"{"tipo":"imagem","nome":"rosto","arquivo":"heroi.png","recorte":[0,0,48,48],"x":8,"y":8}"#),
    ("icone", "icone", "ícone de item solto, no tamanho w", r#"{"tipo":"icone","nome":"ouro","icone":"moeda","x":8,"y":8,"w":24,"h":24}"#),
    ("caixa", "estilo marcada estado", "liga e desliga; estilo: caixa, chave, opcao; estado: normal, foco", r#"{"tipo":"caixa","nome":"tela_cheia","estilo":"chave","marcada":true,"x":8,"y":8}"#),
    ("deslizante", "valor maximo estado", "controle deslizante; estado: normal, foco", r#"{"tipo":"deslizante","nome":"volume","valor":70,"maximo":100,"x":8,"y":8,"w":100}"#),
    ("abas", "abas ativa fonte", "fila de abas", r#"{"tipo":"abas","nome":"secoes","abas":["Comprar","Vender"],"ativa":0,"x":8,"y":8}"#),
    ("rolagem", "valor maximo", "barra de rolagem vertical; valor = começo do trecho à vista, maximo = total (à vista: 1)", r#"{"tipo":"rolagem","nome":"rolar","valor":0,"maximo":2.5,"x":8,"y":8,"h":80}"#),
    ("dica", "texto quebra estado fonte", "balão de dica; estado: baixo, cima ou solta (para onde a ponta aponta)", r#"{"tipo":"dica","nome":"ajuda","texto":"Abre a porta","estado":"baixo","x":8,"y":8}"#),
    ("tecla", "texto estado", "tecla ou botão de controle; estado: normal, pressionada", r#"{"tipo":"tecla","nome":"tecla_usar","texto":"E","x":8,"y":8}"#),
];

pub const ANCORAS: [&str; 9] = ["topo_esquerda", "topo", "topo_direita", "esquerda", "centro", "direita", "base_esquerda", "base", "base_direita"];

/// Tira acento, caixa e espaço: "Inventário" e "inventario" são o mesmo nome.
pub fn simples(t: &str) -> String {
    let troca = |c: char| match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        c if c.is_ascii_alphanumeric() => c,
        _ => '_',
    };
    let t: String = t.trim().to_lowercase().chars().map(troca).collect();
    t.split('_').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("_")
}

/// O nome mais parecido da lista, se for parecido o bastante para ser erro de digitação.
pub fn parecido<'a>(n: &str, l: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let a: Vec<char> = simples(n).chars().collect();
    l.into_iter()
        .map(|o| {
            let b: Vec<char> = simples(o).chars().collect();
            let mut fila: Vec<usize> = (0..=b.len()).collect();
            for (i, x) in a.iter().enumerate() {
                let mut canto = std::mem::replace(&mut fila[0], i + 1);
                for (j, y) in b.iter().enumerate() {
                    let novo = (canto + (x != y) as usize).min(fila[j] + 1).min(fila[j + 1] + 1);
                    canto = std::mem::replace(&mut fila[j + 1], novo);
                }
            }
            // Começo igual ("inv", "opc") vale mais que letra trocada.
            let comeco = a.len() >= 3 && b.starts_with(&a);
            (if comeco { 1 } else { fila[b.len()] }, o)
        })
        .min_by_key(|p| p.0)
        .filter(|&(d, o)| d <= 1 + o.chars().count().min(a.len()) / 4)
        .map(|p| p.1)
}

/// "'x' não existe. Quis dizer 'y'? Use a, b, c".
pub fn nao_existe(o_que: &str, n: &str, l: &[&str]) -> String {
    let dica = parecido(n, l.iter().copied()).map_or(String::new(), |p| format!(" Quis dizer '{p}'?"));
    format!("{o_que} '{n}' não existe.{dica} Use {}", l.join(", "))
}

/// Recusa chave que ninguém lê: erro de digitação não pode passar calado.
pub(crate) fn chaves(m: &Map<String, Value>, aceitas: &[&str], onde: &str) -> Res<()> {
    m.keys().find(|k| !aceitas.contains(&k.as_str())).map_or(Ok(()), |k| Err(format!("{onde}: campo {}", nao_existe("", k, aceitas).trim_start())))
}

/// Erro do serde em português: o que veio e o que se esperava.
pub(crate) fn traduzir(e: &serde_json::Error) -> String {
    let t = e.to_string();
    let Some((veio, quer)) = t.strip_prefix("invalid type: ").or(t.strip_prefix("invalid value: ")).and_then(|r| r.split_once(", expected ")) else { return t };
    let nome = |s: &str| {
        let par = [("string", "o texto"), ("integer", "o número"), ("floating point", "o número"), ("boolean", "o valor"), ("sequence", "uma lista"), ("map", "um objeto"), ("null", "null")];
        par.iter().find_map(|(a, b)| s.strip_prefix(a).map(|r| format!("{b}{r}"))).unwrap_or_else(|| s.into())
    };
    let quer = match quer.split(" at line").next().unwrap_or(quer) {
        "i32" | "u32" | "usize" => "um número inteiro",
        "f32" => "um número",
        "a boolean" => "true ou false",
        "a string" => "um texto entre aspas",
        "a sequence" => "uma lista [...]",
        q if q.starts_with("struct") || q == "a map" => "um objeto {...}",
        q => q,
    };
    format!("esperava {quer}, veio {}", nome(veio))
}

impl No {
    /// Confere os campos de um nó e dos filhos, e aceita item escrito como texto ("pocao_vida:5").
    fn preparar(v: &mut Value, onde: &str) -> Res<()> {
        let m = v.as_object_mut().ok_or_else(|| format!("{onde}: esperava um nó {{\"tipo\":...}}"))?;
        let nome = m.get("nome").and_then(Value::as_str).filter(|n| !n.is_empty()).map_or(onde.to_string(), |n| format!("nó '{n}'"));
        let nomes = TIPOS.map(|t| t.0);
        let tipo = m.get("tipo").and_then(Value::as_str).ok_or_else(|| format!("{nome}: falta 'tipo'. Use {}", nomes.join(", ")))?.to_string();
        let t = TIPOS.iter().find(|t| t.0 == tipo).ok_or_else(|| format!("{nome}: {}", nao_existe("tipo", &tipo, &nomes)))?;
        let aceitas: Vec<&str> = COMUNS.split(' ').chain(t.1.split(' ')).collect();
        chaves(m, &aceitas, &format!("{nome} ({tipo})")).map_err(|e| format!("{e}. Exemplo: {}", t.3))?;
        if let Some(Value::Array(l)) = m.get_mut("itens") {
            for p in l {
                if let Value::String(s) = p {
                    *p = json!(Posto::ler(s));
                }
                chaves(p.as_object().ok_or_else(|| format!("{nome}: em 'itens' use \"nome:quantidade\" ou {{\"item\":...}}"))?, &["item", "quantidade", "tecla", "recarga"], &format!("{nome}, em itens"))?;
            }
        }
        if let Some(Value::Array(l)) = m.get_mut("filhos") {
            for (i, f) in l.iter_mut().enumerate() {
                No::preparar(f, &format!("{nome}, filho {i}"))?;
            }
        }
        // Um campo por vez: o erro diz qual deles veio com o tipo errado.
        for (k, x) in m.iter().filter(|(k, _)| *k != "filhos") {
            serde_json::from_value::<No>(json!({k: x})).map_err(|e| format!("{nome}: campo '{k}': {}", traduzir(&e)))?;
        }
        Ok(())
    }

    /// Percorre o nó e os filhos.
    pub fn cada<'a>(&'a self, f: &mut dyn FnMut(&'a No)) {
        f(self);
        self.filhos.iter().for_each(|n| n.cada(f));
    }
    pub fn cada_mut(&mut self, f: &mut dyn FnMut(&mut No)) {
        f(self);
        self.filhos.iter_mut().for_each(|n| n.cada_mut(f));
    }
}

impl Tela {
    /// Lê a tela de um JSON, com erro que diz o nó, o campo e o que serve no lugar.
    pub fn ler(v: &Value) -> Res<Tela> {
        let mut v = v.clone();
        let m = v.as_object_mut().ok_or("tela: esperava um objeto {\"nome\",\"tema\",\"largura\",\"altura\",\"nos\":[...]}")?;
        chaves(m, &["nome", "tema", "cores", "largura", "altura", "fundo", "escurecer", "atlas", "nos"], "tela")?;
        if let Some(Value::Array(l)) = m.get_mut("nos") {
            for (i, f) in l.iter_mut().enumerate() {
                No::preparar(f, &format!("nó {i}"))?;
            }
        }
        for (k, x) in m.iter().filter(|(k, _)| *k != "nos") {
            serde_json::from_value::<Tela>(json!({k: x})).map_err(|e| format!("tela: campo '{k}': {}", traduzir(&e)))?;
        }
        serde_json::from_value(v).map_err(|e| format!("tela: {}", traduzir(&e)))
    }

    /// Todos os nós, do fundo para a frente.
    pub fn cada<'a>(&'a self, mut f: impl FnMut(&'a No)) {
        self.nos.iter().for_each(|n| n.cada(&mut f));
    }
    pub fn cada_mut(&mut self, mut f: impl FnMut(&mut No)) {
        self.nos.iter_mut().for_each(|n| n.cada_mut(&mut f));
    }
}
