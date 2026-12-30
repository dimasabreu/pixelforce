//! Criaturas que não têm corpo de gente. Cada uma é uma receita: um plano de corpo (que dá o esqueleto e os
//! movimentos), medidas, partes 3D presas a ossos com nome, olhos e cores. O desenho das 8 direções é a
//! projeção desse mesmo corpo; a receita em JSON, passada de volta, refaz a criatura pixel a pixel.

mod conferir;
mod corpo;
mod desenho;
mod especies;
mod feitio;
mod feras;
mod frase;
mod miudos;
mod mover;
mod mover_patas;
mod mover_solto;
mod obra;
mod planos;

use pf_core::Res;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub use desenho::{animar_bicho, BichoOpt, MAX_CORES};
pub use especies::{criar_bicho, mudar_bicho, nomes_das_especies, PedidoBicho, ESPECIES, NIVEIS, PORTES_DE_BICHO, TIRAVEIS};
pub use feitio::{so_a_cabeca, ADORNOS};
pub(crate) use frase::especie_de;
pub use frase::{ler_frase_de_bicho, outros_nomes, temas, FraseBicho};
pub use planos::{medidas_do_plano, movimentos_do_plano, ossos_do_plano, PLANOS};

/// Receita de uma criatura. Tudo o que é comprimento conta em `altura`: 0,5 é metade dela.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Bicho {
    pub nome: String,
    /// Plano de corpo: esqueleto e movimentos.
    pub plano: String,
    /// Quantos px vale 1,0 (nos quadrúpedes, a altura da cernelha).
    pub altura: f32,
    /// Comprimentos e ângulos do esqueleto e do andar; o que faltar vale o padrão do plano.
    pub medidas: BTreeMap<String, f32>,
    /// Papel → cor (nome ou #rrggbb).
    pub cores: BTreeMap<String, String>,
    pub partes: Vec<Parte>,
    pub olhos: Vec<Olho>,
    pub riscos: Vec<Risco>,
    /// Ação do jogo → movimento do plano que a faz: "attack": "mordida".
    pub acoes: BTreeMap<String, String>,
}

/// Uma massa do corpo. Os eixos são os do bicho parado, olhando para +Z, com +Y para cima e +X à esquerda dele.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Parte {
    pub nome: String,
    /// tubo | bola | caixa | pontas | coroa | membrana | penas
    pub tipo: String,
    /// `tubo` e `pontas` percorrem os ossos na ordem ("-osso" = do fim para o começo); as demais usam o primeiro
    /// ("-osso" = medir a partir do fim dele).
    pub ossos: Vec<String>,
    pub cor: String,
    /// Linha própria, medida do começo do primeiro osso, em vez de seguir os ossos.
    pub caminho: Vec<[f32; 3]>,
    /// [t de 0 a 1, meia largura, meia altura]. Em `pontas`: [t, comprimento da ponta, meia largura da base].
    pub perfil: Vec<[f32; 3]>,
    pub centro: [f32; 3],
    /// Meias medidas (x, y, z) de `bola` e `caixa`; raio do anel em `coroa`.
    pub tamanho: [f32; 3],
    /// Graus em x, y, z. Em `pontas` e `coroa`, x deita as pontas para trás e z as abre para os lados.
    pub gira: [f32; 3],
    /// 2 = redondo, 4 = quase caixa.
    pub quina: f32,
    /// Fechamento das pontas do tubo: 1 = redondo, 0 = chato.
    pub tampa: [f32; 2],
    /// Clareia (+) ou escurece (−): 0,1 é meio degrau de tom.
    pub tom: f32,
    /// Brilho de coisa lisa ou molhada, 0 a 1.
    pub brilho: f32,
    /// Tamanho do reflexo branco; 0 = sem.
    pub lustro: f32,
    /// A pele continua na massa vizinha, sem emenda. Desligue em chifre, nariz, casco.
    pub funde: bool,
    /// Cores e marcas sobre a mesma massa, na ordem: a última que cobre o ponto vale.
    pub zonas: Vec<Zona>,
    pub textura: Option<crate::modelo::Textura>,
    /// Pregas em volta (pano, gomos): quantas e quão fundas.
    pub dobras: f32,
    pub funda: f32,
    /// Quantas pontas, em `pontas` e `coroa`; dedos extras em `penas`.
    pub n: usize,
    /// Balança: atrasa em relação ao osso, 0 a 1.
    pub mola: f32,
    /// A ponta ondula como chama ou fita: quanto, em altura do bicho.
    pub tremula: f32,
    /// Brilha com luz própria, como fogo: 1 = quase sem lado de sombra.
    pub aceso: f32,
    /// Peça estreita que não pode sumir entre dois pixels.
    pub fino: bool,
    /// Cria a do outro lado: troca _l por _r e inverte x.
    pub espelha: bool,
    /// Flutua de propósito: não precisa encostar no corpo.
    pub solta: bool,
    /// Só existe nestas ações; vazio = em todas.
    pub acoes: Vec<String>,
}
impl Default for Parte {
    fn default() -> Self {
        Parte { nome: String::new(), tipo: "bola".into(), ossos: vec![], cor: "corpo".into(), caminho: vec![], perfil: vec![], centro: [0.0; 3], tamanho: [0.0; 3], gira: [0.0; 3], quina: 2.0, tampa: [1.0; 2], tom: 0.0, brilho: 0.0, lustro: 0.0, funde: true, zonas: vec![], textura: None, dobras: 0.0, funda: 0.0, n: 0, mola: 0.0, tremula: 0.0, aceso: 0.0, fino: false, espelha: false, solta: false, acoes: vec![] }
    }
}

/// Pedaço da superfície com outra cor ou outro tom.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Zona {
    /// Papel de cor; vazio = a da parte, só mudando o tom.
    pub cor: String,
    /// baixo | cima | frente | tras | fora | dentro; vazio = em volta toda.
    pub lado: String,
    /// Quanto cobre a partir desse lado: 0,5 é metade da volta.
    pub ate: f32,
    /// Trecho da parte, de 0 a 1: ao longo do tubo, ou da base ao alto da bola.
    pub trecho: [f32; 2],
    /// Faixas dentro do trecho: quantas, e quanto de cada uma é pintado.
    pub listras: f32,
    pub cheio: f32,
    /// Manchas redondas: quantas, e o raio de cada uma.
    pub manchas: usize,
    pub raio: f32,
    /// Borda em dentes, como pelo: tamanho do dente, nas mesmas medidas de `ate`.
    pub dente: f32,
    pub tom: f32,
}
impl Default for Zona {
    fn default() -> Self {
        Zona { cor: String::new(), lado: String::new(), ate: 0.5, trecho: [0.0, 1.0], listras: 0.0, cheio: 0.5, manchas: 0, raio: 0.1, dente: 0.0, tom: 0.0 }
    }
}

/// Olho desenhado em pixels inteiros no lugar que o giro manda.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Olho {
    pub osso: String,
    pub em: [f32; 3],
    /// Para onde o olho aponta; some quando vira as costas.
    pub olha: [f32; 3],
    /// Largura e altura.
    pub tamanho: [f32; 2],
    /// fera | redondo | brasa | fenda | composto | vazio
    pub tipo: String,
    pub cor: String,
    pub espelha: bool,
}
impl Default for Olho {
    fn default() -> Self {
        Olho { osso: "cabeca".into(), em: [0.0; 3], olha: [0.4, 0.1, 0.9], tamanho: [0.06; 2], tipo: "fera".into(), cor: "olhos".into(), espelha: true }
    }
}

/// Linha sobre a superfície: boca, cicatriz, narina, marca acesa.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Risco {
    pub osso: String,
    pub pontos: Vec<[f32; 3]>,
    /// Papel de cor; vazio = o que está embaixo, `tom` degraus mais claro (+) ou mais escuro (−).
    pub cor: String,
    pub tom: i32,
    /// Grossura em altura do bicho; 0 = 1 px.
    pub largura: f32,
    pub espelha: bool,
    pub acoes: Vec<String>,
}

pub const TIPOS_DE_PARTE: [(&str, &str); 7] = [
    ("tubo", "segue os ossos (ou `caminho`) com a grossura de `perfil`: tronco, pescoço, pata, cauda, chifre"),
    ("bola", "massa redonda em `centro`, de meias medidas `tamanho`: cabeça, abdome, músculo"),
    ("caixa", "como bola, de cantos marcados por `quina`: baú, dente grande, sela"),
    ("pontas", "`n` pontas em fila ao longo dos ossos: espinhos, crina, dentes"),
    ("coroa", "`n` pontas em volta de um anel de raio `tamanho`: colarinho, chamas"),
    ("membrana", "asa de couro esticada entre os dedos, presa ao último osso"),
    ("penas", "asa ou leque de penas em volta dos ossos"),
];
const LADOS: [&str; 7] = ["", "baixo", "cima", "frente", "tras", "fora", "dentro"];
pub const TIPOS_DE_OLHO: [(&str, &str); 6] = [
    ("fera", "pálpebra pesada e íris acesa"),
    ("redondo", "conta escura com brilho: presa, bicho manso"),
    ("brasa", "aceso, sem pálpebra: chefe, monstro"),
    ("fenda", "como fera, de pupila em risco: réptil, gato"),
    ("composto", "de inseto, sem pupila"),
    ("vazio", "órbita escura com um ponto aceso: caveira, fantasma"),
];

/// "Quis dizer X?" quando há nome parecido.
fn quis(n: &str, l: &[&'static str]) -> String {
    crate::nomes::parecido(n, l).map(|x| format!(" Quis dizer '{x}'?")).unwrap_or_default()
}

impl Bicho {
    /// Lê a receita de um texto JSON.
    pub fn ler(v: serde_json::Value) -> Res<Bicho> {
        let b: Bicho = serde_json::from_value(v).map_err(|e| format!("modelo de bicho: {e}"))?;
        b.normal()
    }

    /// A receita com os números como ela é gravada (4 casas): é desta que se desenha, para o arquivo passado
    /// de volta dar os mesmos pixels.
    pub fn normal(&self) -> Res<Bicho> {
        let mut v = serde_json::to_value(self).map_err(|e| e.to_string())?;
        pf_core::io::arredondar(&mut v);
        let mut b: Bicho = serde_json::from_value(v).map_err(|e| e.to_string())?;
        if PLANOS.iter().any(|p| p.0 == b.plano) {
            for (n, x, _) in medidas_do_plano(&b.plano) {
                b.medidas.entry(n.to_string()).or_insert(*x);
            }
        }
        b.validar()?;
        Ok(b)
    }

    /// Receita sem os campos que valem o padrão.
    pub fn enxuto(&self) -> Res<serde_json::Value> {
        let tira = |v: &mut serde_json::Value, p: serde_json::Value| {
            for o in v.as_array_mut().into_iter().flatten().filter_map(|o| o.as_object_mut()) {
                o.retain(|k, x| p.get(k) != Some(x));
            }
        };
        let em = |x: Res<serde_json::Value>| x.unwrap_or_default();
        let mut v = serde_json::to_value(self).map_err(|e| e.to_string())?;
        for p in v["partes"].as_array_mut().into_iter().flatten() {
            tira(&mut p["zonas"], em(serde_json::to_value(Zona::default()).map_err(|e| e.to_string())));
        }
        tira(&mut v["partes"], em(serde_json::to_value(Parte { tipo: String::new(), cor: String::new(), ..Default::default() }).map_err(|e| e.to_string())));
        tira(&mut v["olhos"], em(serde_json::to_value(Olho { espelha: false, tipo: String::new(), cor: String::new(), ..Default::default() }).map_err(|e| e.to_string())));
        tira(&mut v["riscos"], em(serde_json::to_value(Risco::default()).map_err(|e| e.to_string())));
        pf_core::io::arredondar(&mut v);
        Ok(v)
    }

    fn validar(&self) -> Res<()> {
        let planos = PLANOS.map(|p| p.0);
        if !planos.contains(&self.plano.as_str()) {
            return Err(format!("plano: '{}' não existe.{} Use {}", self.plano, quis(&self.plano, &planos), planos.join(", ")));
        }
        if !(6.0..=400.0).contains(&self.altura) {
            return Err(format!("altura: {} px; use de 6 a 400", self.altura));
        }
        if self.partes.is_empty() {
            return Err("partes: a lista está vazia; comece pela receita de uma espécie (bicho --descreve lobo) e mude".into());
        }
        let med = medidas_do_plano(&self.plano);
        if let Some(k) = self.medidas.keys().find(|k| !med.iter().any(|m| m.0 == k.as_str())) {
            let l: Vec<&'static str> = med.iter().map(|m| m.0).collect();
            return Err(format!("medidas: '{k}' não existe no plano {}.{} Use {}", self.plano, quis(k, &l), l.join(", ")));
        }
        let papel = |onde: &str, c: &str| if self.cores.contains_key(c) { Ok(()) } else { Err(format!("{onde}: a cor '{c}' não está em cores; use {}", self.cores.keys().cloned().collect::<Vec<_>>().join(", "))) };
        for (n, c) in &self.cores {
            crate::criar::cor(c).map_err(|e| format!("cores.{n}: {e}"))?;
        }
        let e = planos::esqueleto(self);
        let osso = |onde: &str, o: &str| {
            let o = o.trim_start_matches('-');
            if e.nos.iter().any(|n| n.nome == o) { Ok(()) } else { Err(format!("{onde}: o osso '{o}' não existe neste corpo; use {}", e.nos.iter().map(|n| n.nome.as_str()).collect::<Vec<_>>().join(", "))) }
        };
        for p in &self.partes {
            let q = format!("parte '{}'", p.nome);
            let tipos = TIPOS_DE_PARTE.map(|t| t.0);
            if !tipos.contains(&p.tipo.as_str()) {
                return Err(format!("{q}: tipo '{}' desconhecido.{} Use {}", p.tipo, quis(&p.tipo, &tipos), tipos.join(", ")));
            }
            if p.ossos.is_empty() {
                return Err(format!("{q}: falta 'ossos', o osso que a carrega"));
            }
            p.ossos.iter().try_for_each(|o| osso(&q, o))?;
            papel(&q, &p.cor)?;
            let precisa = |sim: bool, campo: &str| if sim { Ok(()) } else { Err(format!("{q}: {} precisa de '{campo}'", p.tipo)) };
            match p.tipo.as_str() {
                "bola" | "caixa" => precisa(p.tamanho.iter().all(|&x| x > 0.0), "tamanho")?,
                "coroa" => { precisa(p.tamanho.iter().all(|&x| x >= 0.0) && p.tamanho != [0.0; 3], "tamanho")?; precisa(p.n > 0, "n")?; precisa(p.perfil.len() >= 2, "perfil")? }
                "pontas" => { precisa(p.n > 0, "n")?; precisa(p.perfil.len() >= 2, "perfil")? }
                "tubo" => precisa(p.perfil.len() >= 2, "perfil")?,
                _ => precisa(p.ossos.len() >= 3, "ossos (braço, antebraço, dedos e, por último, o do corpo)")?,
            }
            if p.perfil.windows(2).any(|w| w[1][0] < w[0][0]) {
                return Err(format!("{q}: em perfil, t tem de crescer de 0 a 1"));
            }
            if p.caminho.len() == 1 {
                return Err(format!("{q}: caminho precisa de 2 pontos ou mais"));
            }
            for z in &p.zonas {
                if !LADOS.contains(&z.lado.as_str()) {
                    return Err(format!("{q}, zonas: lado '{}' desconhecido; use {}", z.lado, LADOS[1..].join(", ")));
                }
                if !z.cor.is_empty() {
                    papel(&format!("{q}, zonas"), &z.cor)?;
                }
            }
        }
        for o in &self.olhos {
            osso("olhos", &o.osso)?;
            papel("olhos", &o.cor)?;
            let tipos = TIPOS_DE_OLHO.map(|t| t.0);
            if !tipos.contains(&o.tipo.as_str()) {
                return Err(format!("olhos: tipo '{}' desconhecido.{} Use {}", o.tipo, quis(&o.tipo, &tipos), tipos.join(", ")));
            }
        }
        for r in &self.riscos {
            osso("riscos", &r.osso)?;
            if !r.cor.is_empty() {
                papel("riscos", &r.cor)?;
            }
        }
        let mov = movimentos_do_plano(&self.plano);
        for (a, m) in &self.acoes {
            if !mov.iter().any(|x| x.0 == m) {
                let l: Vec<&'static str> = mov.iter().map(|x| x.0).collect();
                return Err(format!("acoes.{a}: o plano {} não tem o movimento '{m}'.{} Use {}", self.plano, quis(m, &l), l.join(", ")));
            }
        }
        Ok(())
    }

    /// Alguma coisa do bicho sai nesta cor, mesmo que seja só o que ele cospe?
    pub(crate) fn usa_cor(&self, c: &str) -> bool {
        self.lanca(c) || self.partes.iter().any(|p| p.cor == c || p.zonas.iter().any(|z| z.cor == c)) || self.olhos.iter().any(|o| o.cor == c) || self.riscos.iter().any(|r| r.cor == c)
    }

    /// Cor do que ele cospe, lança ou espalha.
    fn lanca(&self, c: &str) -> bool {
        self.acoes.values().any(|m| match c { "sopro" => ["sopro", "cospe", "conjura"].contains(&m.as_str()), "esporo" => m == "esporos", _ => false })
    }

    /// Medida pelo nome; o padrão do plano já foi preenchido em `normal`.
    fn med(&self, n: &str) -> f32 {
        self.medidas.get(n).copied().unwrap_or_else(|| medidas_do_plano(&self.plano).iter().find(|m| m.0 == n).map_or(0.0, |m| m.1))
    }
}
