//! O mapa em texto: um desenho com uma letra por tile, a lista de objetos e os pontos com nome. É o que o gerador
//! grava ao lado de todo mapa e o que ele lê de volta; a mesma entrada refaz os mesmos bytes.
//!
//! A letra na coluna `c`, linha `l` é o ponto (c, l) do mapa, em tiles: um objeto em `x: 5, y: 3` pisa exatamente na
//! letra da coluna 5, linha 3.
use crate::biomas::RECEITAS;
use crate::nomes::{achar, sugestao};
use pf_core::Res;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Chão de um ponto da grade.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Solo {
    Grama,
    Mato,
    Trilha,
    Terra,
    Pedra,
    Agua,
    Ponte,
    Plato,
    Escada,
    Barranco,
    Horta,
    Cerca,
    Portao,
    Piso,
    Parede,
    Tapete,
}

/// (letra, nome na legenda, solo) ao ar livre.
pub const LETRAS: &[(char, &str, Solo)] = &[
    ('.', "grama", Solo::Grama), (',', "mato", Solo::Mato), (':', "trilha", Solo::Trilha), ('_', "terra", Solo::Terra), ('#', "pedra", Solo::Pedra), ('~', "agua", Solo::Agua),
    ('=', "ponte", Solo::Ponte), ('^', "plato", Solo::Plato), ('/', "escada", Solo::Escada), ('|', "barranco", Solo::Barranco), ('%', "horta", Solo::Horta), ('f', "cerca", Solo::Cerca), ('p', "portao", Solo::Portao),
];
/// O mesmo dentro da masmorra.
pub const LETRAS_MASMORRA: &[(char, &str, Solo)] = &[
    ('.', "piso", Solo::Piso), ('#', "parede", Solo::Parede), ('|', "barranco", Solo::Barranco), (':', "tapete", Solo::Tapete), ('~', "agua", Solo::Agua), ('=', "ponte", Solo::Ponte),
];

/// O alfabeto do desenho.
pub fn letras(masmorra: bool) -> &'static [(char, &'static str, Solo)] {
    if masmorra { LETRAS_MASMORRA } else { LETRAS }
}

/// Modelo mínimo que mostra o formato inteiro: rio com ponte, trilha, platô com escada, praça, objetos e pontos.
pub const EXEMPLO: &str = r#"{
  "bioma": "campo",
  "tile": 48,
  "semente": 1,
  "legenda": {"C": "carvalho", "P": "pinheiro"},
  "desenho": [
    "...........~~~~...........",
    "..^^^^^^^..~~~~......P....",
    "..^^^^^^^...~~~~........C.",
    "..^^^^^^^...~~~~...P......",
    "..|//||||...~~~~..........",
    "..|//||||..~~~~.......C...",
    "...::......~~~~...........",
    "...::.....~~~~....####....",
    ":::::::::======:::####::::",
    ":::::::::======:::####::::",
    "..........~~~~....####....",
    ".........~~~~.............",
    ".C.......~~~~.............",
    "........~~~~............P."
  ],
  "objetos": [
    {"nome": "bau", "x": 6.5, "y": 2.5},
    {"nome": "placa", "x": 6, "y": 7.25},
    {"nome": "poco", "x": 19.5, "y": 8.5},
    {"nome": "fogueira", "x": 4.5, "y": 12}
  ],
  "pontos": [
    {"nome": "entrada", "x": 0.5, "y": 8.5},
    {"nome": "saida", "x": 25.5, "y": 8.5},
    {"nome": "bau", "x": 6.5, "y": 3}
  ]
}
"#;

/// Objeto ou ponto do mapa: `x`, `y` em tiles; no objeto, é o meio da base.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Posto {
    pub nome: String,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Modelo {
    pub bioma: String,
    pub tile: usize,
    pub semente: u32,
    /// Vazia ou `dia`: as cores do bioma. As outras banham o mapa e acendem fogo, vela e janela.
    pub hora: String,
    pub legenda: BTreeMap<String, String>,
    pub desenho: Vec<String>,
    pub objetos: Vec<Posto>,
    /// Lugares com nome: `entrada`, `saida`, `bau`...
    pub pontos: Vec<Posto>,
}

impl Default for Modelo {
    fn default() -> Self {
        Modelo { bioma: String::new(), tile: 32, semente: 7, hora: String::new(), legenda: BTreeMap::new(), desenho: vec![], objetos: vec![], pontos: vec![] }
    }
}

/// O desenho já lido: solo de cada letra e os objetos que nasceram de letras.
#[derive(Clone, Debug, PartialEq)]
pub struct Planta {
    pub w: usize,
    pub h: usize,
    pub solo: Vec<Solo>,
    pub semeados: Vec<Posto>,
    pub avisos: Vec<String>,
}
impl Planta {
    /// Fora da grade repete a borda: o terreno continua além do mapa.
    pub fn em(&self, x: i32, y: i32) -> Solo {
        self.solo[y.clamp(0, self.h as i32 - 1) as usize * self.w + x.clamp(0, self.w as i32 - 1) as usize]
    }
    pub fn dentro(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w as i32 && y < self.h as i32
    }
}

/// Mensagem do serde em português, com o lugar.
fn traduz(e: &serde_json::Error) -> String {
    let m = e.to_string();
    let lugar = format!("linha {}, coluna {}", e.line(), e.column());
    let entre: Vec<&str> = m.split('`').collect();
    let texto = if m.starts_with("unknown field") {
        let campos: Vec<&str> = entre.iter().skip(3).step_by(2).copied().collect();
        let n = entre.get(1).copied().unwrap_or("");
        format!("campo desconhecido '{n}'. Use: {}", campos.join(", "))
    } else if let Some(r) = m.strip_prefix("invalid type: ") {
        let r = r.split(" at line").next().unwrap_or(r);
        let (veio, quer) = r.split_once(", expected ").unwrap_or((r, "outro tipo"));
        let quer = match quer { "f32" => "um número", "a string" => "um texto entre aspas", "usize" | "u32" => "um número inteiro", "a sequence" => "uma lista [ ]", "a map" | "struct Modelo" | "struct Posto" => "um objeto { }", q => q };
        let veio = veio.replace("string", "o texto").replace("integer", "o número").replace("floating point", "o número").replace("sequence", "uma lista").replace("map", "um objeto").replace("null", "nada");
        format!("aqui vai {quer}, e veio {veio}")
    } else if m.starts_with("EOF") {
        "o JSON acaba no meio: falta fechar uma chave, um colchete ou aspas".into()
    } else if m.starts_with("trailing comma") {
        "vírgula sobrando antes de fechar".into()
    } else if m.starts_with("expected") {
        "JSON inválido: falta uma vírgula ou um dois-pontos logo antes daqui".into()
    } else {
        format!("JSON inválido ({})", m.split(" at line").next().unwrap_or(&m))
    };
    format!("mapa, {lugar}: {texto}")
}

impl Modelo {
    pub fn ler(t: &str) -> Res<Modelo> {
        let m: Modelo = serde_json::from_str(t).map_err(|e| traduz(&e))?;
        if m.desenho.is_empty() {
            return Err("o modelo do mapa não tem 'desenho': uma lista de linhas de mesmo comprimento, uma letra por tile, como [\"....~~..\", \"::::==::\"]".into());
        }
        Ok(m)
    }

    /// Nome do bioma como está no catálogo.
    pub fn bioma_certo(&self) -> Res<&'static str> {
        bioma(&self.bioma)
    }

    /// Lê o desenho com a legenda. Erro diz linha e coluna, contando de 0 como `x` e `y`.
    pub fn planta(&self) -> Res<Planta> {
        let nome = self.bioma_certo()?;
        let masmorra = RECEITAS.iter().any(|r| r.nome == nome && r.masmorra);
        let base = letras(masmorra);
        let solos: Vec<&'static str> = base.iter().map(|l| l.1).collect();
        let mut leg: BTreeMap<char, Result<Solo, String>> = base.iter().map(|l| (l.0, Ok(l.2))).collect();
        for (k, v) in &self.legenda {
            let mut cs = k.chars();
            let (Some(c), None) = (cs.next(), cs.next()) else {
                return Err(format!("legenda: '{k}' tem de ser uma letra só (um caractere por tile)"));
            };
            // Terreno tem preferência; o que não for terreno é nome de objeto.
            leg.insert(c, match achar(v, &solos) {
                Some(n) => Ok(base.iter().find(|l| l.1 == n).unwrap().2),
                None => Err(crate::objetos::resolver(v).map_err(|e| format!("legenda '{c}': {e}"))?),
            });
        }
        let w = self.desenho.iter().map(|l| l.chars().count()).max().unwrap_or(0);
        let h = self.desenho.len();
        if !(8..=200).contains(&w) || !(8..=200).contains(&h) {
            return Err(format!("o desenho tem {w}×{h} tiles; use de 8 a 200 letras por linha e de 8 a 200 linhas"));
        }
        let mut p = Planta { w, h, solo: vec![if masmorra { Solo::Parede } else { Solo::Grama }; w * h], semeados: vec![], avisos: vec![] };
        let chao = p.solo[0];
        let mut curtas = vec![];
        for (y, l) in self.desenho.iter().enumerate() {
            let n = l.chars().count();
            if n < w {
                curtas.push(format!("{y} ({n})"));
            }
            for (x, c) in l.chars().enumerate() {
                match leg.get(&c) {
                    Some(Ok(s)) => p.solo[y * w + x] = *s,
                    Some(Err(n)) => {
                        p.solo[y * w + x] = if masmorra { Solo::Piso } else { chao };
                        p.semeados.push(Posto { nome: n.clone(), x: x as f32, y: y as f32 });
                    }
                    None => {
                        let l: Vec<String> = base.iter().map(|l| format!("{} {}", l.0, l.1)).collect();
                        return Err(format!("desenho, linha {y}, coluna {x}: a letra '{c}' não está na legenda. Letras: {}. Para um objeto, ponha na legenda, como \"{c}\": \"carvalho\"", l.join(", ")));
                    }
                }
            }
        }
        if !curtas.is_empty() {
            p.avisos.push(format!("linhas mais curtas que {w} letras completadas com {}: {}", if masmorra { "parede" } else { "grama" }, curtas.into_iter().take(6).collect::<Vec<_>>().join(", ")));
        }
        Ok(p)
    }

    /// O arquivo como uma pessoa escreveria: o desenho em linhas alinhadas e um objeto por linha.
    pub fn texto(&self) -> String {
        let j = |s: &str| serde_json::Value::from(s).to_string();
        // Até três casas, sem zeros à toa: as posições são frações de tile.
        let n = |v: f32| { let t = format!("{v:.3}"); let t = t.trim_end_matches('0').trim_end_matches('.'); if t == "-0" { "0".to_string() } else { t.to_string() } };
        let lista = |v: Vec<String>| if v.is_empty() { "[]".into() } else { format!("[\n    {}\n  ]", v.join(",\n    ")) };
        let postos = |v: &[Posto]| lista(v.iter().map(|o| format!("{{\"nome\": {}, \"x\": {}, \"y\": {}}}", j(&o.nome), n(o.x), n(o.y))).collect());
        let leg: Vec<String> = self.legenda.iter().map(|(k, v)| format!("{}: {}", j(k), j(v))).collect();
        let hora = if self.hora.is_empty() { String::new() } else { format!("\n  \"hora\": {},", j(&self.hora)) };
        format!(
            "{{\n  \"bioma\": {},\n  \"tile\": {},\n  \"semente\": {},{hora}\n  \"legenda\": {{{}}},\n  \"desenho\": {},\n  \"objetos\": {},\n  \"pontos\": {}\n}}\n",
            j(&self.bioma), self.tile, self.semente, leg.join(", "), lista(self.desenho.iter().map(|l| j(l)).collect()), postos(&self.objetos), postos(&self.pontos)
        )
    }
}

pub fn bioma(n: &str) -> Res<&'static str> {
    let nomes: Vec<&'static str> = RECEITAS.iter().map(|r| r.nome).collect();
    achar(n, &nomes).ok_or_else(|| {
        let (dica, todos) = (sugestao(n, &nomes), format!("Use: {}", nomes.join(", ")));
        let inicio = if n.is_empty() { "diga o bioma".to_string() } else { format!("bioma desconhecido: '{n}'") };
        if dica == todos { format!("{inicio}. {todos}") } else { format!("{inicio}. {dica} {todos}") }
    })
}
