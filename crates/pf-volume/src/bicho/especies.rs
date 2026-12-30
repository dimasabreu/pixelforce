//! O catálogo e o caminho do pedido à receita.

use super::feitio::{self, ADORNOS};
use super::frase::{achar_especie, de_gente, papel_de, quase_especie};
use super::obra::Obra;
use super::{feras, miudos, Bicho};
use pf_core::Res;
use std::collections::BTreeMap;

pub struct Especie {
    pub nome: &'static str,
    /// Altura padrão em px, coerente com uma pessoa de 110.
    pub altura: f32,
    pub sobre: &'static str,
    /// Papel que recebe a cor dita sem dizer de quê: "gosma verde".
    pub principal: &'static str,
    /// O que a versão chefe ganha.
    pub chefe: &'static [&'static str],
    pub obra: fn() -> Obra,
}

/// Chefe de bicho de presa e chefe com ares de rei.
const FERA: &[&str] = &["espinhos", "chifres", "marcas", "cicatriz"];
const REI: &[&str] = &["coroa", "marcas", "cicatriz"];

const fn esp(nome: &'static str, altura: f32, sobre: &'static str, principal: &'static str, chefe: &'static [&'static str], obra: fn() -> Obra) -> Especie {
    Especie { nome, altura, sobre, principal, chefe, obra }
}

pub static ESPECIES: &[Especie] = &[
    esp("gosma", 41.0, "geleia que pula", "corpo", &["coroa"], miudos::gosma),
    esp("lobo", 55.0, "lobo de crina e cauda cheias", "corpo", FERA, feras::lobo),
    esp("cachorro", 44.0, "cachorro de orelha caída e coleira", "corpo", FERA, feras::cachorro),
    esp("raposa", 39.0, "raposa de cauda cheia e meias escuras", "corpo", FERA, feras::raposa),
    esp("gato", 28.0, "gato listrado de cauda em pé", "corpo", REI, feras::gato),
    esp("pantera", 52.0, "pantera de olhos claros", "corpo", FERA, feras::pantera),
    esp("tigre", 61.0, "tigre listrado", "corpo", FERA, feras::tigre),
    esp("leao", 63.0, "leão de juba", "corpo", &["chifres", "marcas", "cicatriz"], feras::leao),
    esp("urso", 74.0, "urso de corcova", "corpo", FERA, feras::urso),
    esp("javali", 50.0, "javali de presas e crina", "corpo", FERA, feras::javali),
    esp("porco", 44.0, "porco de rabo enrolado", "corpo", REI, feras::porco),
    esp("rato", 22.0, "ratazana de cauda comprida", "corpo", REI, feras::rato),
    esp("cavalo", 96.0, "cavalo selado", "corpo", FERA, feras::cavalo),
    esp("vaca", 74.0, "vaca malhada", "corpo", FERA, feras::vaca),
    esp("ovelha", 47.0, "ovelha de lã", "corpo", &["chifres", "marcas"], feras::ovelha),
    esp("cervo", 69.0, "cervo de galhada", "corpo", FERA, feras::cervo),
    esp("sapo", 33.0, "sapo que salta e estica a língua", "corpo", REI, feras::sapo),
    esp("tartaruga", 36.0, "tartaruga que se esconde no casco", "corpo", FERA, feras::tartaruga),
    esp("lagarto", 30.0, "lagarto de crista", "corpo", FERA, feras::lagarto),
    esp("dragao", 151.0, "dragão de quatro patas e asas", "corpo", FERA, feras::dragao),
    esp("galinha", 30.0, "galinha branca de crista", "corpo", &["coroa", "marcas"], miudos::galinha),
    esp("cogumelo", 44.0, "cogumelo andante que solta esporos", "chapeu", &["espinhos", "marcas", "cicatriz"], miudos::cogumelo),
    esp("corvo", 33.0, "corvo de asas abertas", "corpo", FERA, miudos::corvo),
    esp("morcego", 33.0, "morcego de orelhas grandes", "corpo", FERA, miudos::morcego),
    esp("abelha", 39.0, "abelha de ferrão", "corpo", &["coroa"], miudos::abelha),
    esp("olho_voador", 41.0, "olho com asas", "pele", &["espinhos", "chifres"], miudos::olho_voador),
    esp("aranha", 39.0, "aranha de abdome listrado", "corpo", &["espinhos", "marcas"], miudos::aranha),
    esp("escorpiao", 39.0, "escorpião de cauda armada", "corpo", &["espinhos", "marcas"], miudos::escorpiao),
    esp("caranguejo", 36.0, "caranguejo que anda de lado", "corpo", &["espinhos", "marcas"], miudos::caranguejo),
    esp("besouro", 36.0, "besouro de chifre", "corpo", &["chifres", "espinhos", "marcas"], miudos::besouro),
    esp("cobra", 44.0, "naja de capelo aberto", "corpo", FERA, miudos::cobra),
    esp("verme", 39.0, "verme de boca redonda com dentes", "corpo", &["espinhos", "chifres", "marcas"], miudos::verme),
    esp("fantasma", 63.0, "fantasma de manto", "corpo", REI, miudos::fantasma),
    esp("caveira", 47.0, "caveira flutuante em chamas", "fogo", &["chifres", "marcas", "cicatriz"], miudos::caveira),
    esp("elemental_fogo", 85.0, "elemental de fogo", "corpo", &["espinhos", "chifres", "marcas"], miudos::elemental_fogo),
    esp("elemental_gelo", 85.0, "elemental de gelo", "corpo", &["espinhos", "chifres", "marcas"], miudos::elemental_gelo),
    esp("elemental_pedra", 91.0, "elemental de pedra", "corpo", &["espinhos", "chifres", "marcas"], miudos::elemental_pedra),
    esp("planta", 66.0, "planta carnívora presa ao chão", "cabeca", &["espinhos", "chifres"], miudos::planta),
    esp("mimico", 44.0, "baú com dentes e língua", "madeira", &["chifres", "espinhos", "marcas"], miudos::mimico),
];

pub const PORTES_DE_BICHO: [&str; 4] = ["magro", "normal", "forte", "gordo"];
pub const NIVEIS: [&str; 3] = ["comum", "elite", "chefe"];
/// O que `sem` sabe tirar.
pub const TIRAVEIS: [&str; 17] = ["chifres", "espinhos", "coroa", "cicatriz", "juba", "crina", "crista", "asas", "cauda", "orelhas", "presas", "sela", "coleira", "marcas", "listras", "manchas", "ubere"];

/// O que se pede de uma criatura; vazio ou zero = o padrão da espécie.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PedidoBicho {
    pub nome: String,
    pub especie: String,
    pub altura: f32,
    /// 1 = o da espécie; a partir de 1,4 muda também a proporção.
    pub tamanho: f32,
    pub filhote: bool,
    pub porte: String,
    pub nivel: String,
    pub cores: BTreeMap<String, String>,
    /// Adornos a mais e peças a menos.
    pub com: Vec<String>,
    pub sem: Vec<String>,
}

pub fn nomes_das_especies() -> Vec<&'static str> {
    ESPECIES.iter().map(|e| e.nome).collect()
}

/// Uma escolha de lista curta; vazia = `padrao`.
fn escolha(campo: &str, n: &str, l: &[&'static str], padrao: &'static str) -> Res<&'static str> {
    if n.trim().is_empty() {
        return Ok(padrao);
    }
    crate::nomes::achar(n, l).ok_or_else(|| format!("{campo}: '{n}' não existe.{} Use {}", super::quis(n, l), l.join(", ")))
}

/// Do pedido à receita pronta para desenhar.
pub fn criar_bicho(d: &PedidoBicho) -> Res<Bicho> {
    let Some(e) = achar_especie(&d.especie).and_then(|n| ESPECIES.iter().find(|e| e.nome == n)) else {
        if d.especie.trim().is_empty() {
            return Err(format!("especie: falta dizer o bicho, por exemplo lobo. Use {}", nomes_das_especies().join(", ")));
        }
        if de_gente(&d.especie) {
            return Err(format!("especie: '{0}' tem corpo de gente, e isso é com outro comando: pixelforce criar \"{0}\" -o pasta", d.especie));
        }
        let quer = quase_especie(&d.especie).map(|x| format!(" Quis dizer '{x}'?")).unwrap_or_default();
        return Err(format!("especie: não conheço '{}'.{quer} Use {}", d.especie, nomes_das_especies().join(", ")));
    };
    let mut o = (e.obra)();
    o.0.altura = e.altura;
    montar(o, e.principal, e.chefe, d)
}

/// O mesmo pedido (cores, porte, nível, adornos, tamanho) sobre uma receita própria.
pub fn mudar_bicho(b: &Bicho, d: &PedidoBicho) -> Res<Bicho> {
    if *d == PedidoBicho::default() {
        return b.normal();
    }
    // A cor de quem ocupa mais corpo é a principal.
    let peso = |c: &str| b.partes.iter().filter(|p| p.cor == c).map(|p| p.perfil.iter().map(|q| q[1] * q[2]).fold(p.tamanho[0] * p.tamanho[1], f32::max)).sum::<f32>();
    let principal = if b.cores.contains_key("corpo") { "corpo".into() } else { b.cores.keys().max_by(|x, y| peso(x).total_cmp(&peso(y))).cloned().unwrap_or_default() };
    montar(Obra(b.clone()), &principal, FERA, d)
}

/// "Negro" é tom de pele nas pessoas; em bicho é preto.
pub(super) fn pelo(c: &str) -> String {
    if ["negro", "negra", "negros", "negras"].contains(&crate::nomes::limpar(c).as_str()) { "preto".into() } else { c.into() }
}

/// O que o nível acrescenta: coroa é de chefe; o elite mostra espinhos menores, ou chifres em quem não os leva,
/// e as marcas.
pub(super) fn do_nivel(plano: &str, do_chefe: &[&'static str], nivel: &str) -> Vec<&'static str> {
    let chefe = nivel == "chefe";
    if !chefe && nivel != "elite" {
        return vec![];
    }
    let mut l: Vec<_> = do_chefe.iter().copied().filter(|a| chefe || ["espinhos", "marcas"].contains(a)).collect();
    if !chefe && !do_chefe.contains(&"espinhos") {
        l.push(if plano == "gosma" { "espinhos" } else { "chifres" });
    }
    l
}

fn montar(mut o: Obra, principal: &str, do_chefe: &[&'static str], d: &PedidoBicho) -> Res<Bicho> {
    let quem = o.0.nome.clone();
    let porte = escolha("porte", &d.porte, &PORTES_DE_BICHO, "")?;
    let nivel = escolha("nivel", &d.nivel, &NIVEIS, "comum")?;
    let com = d.com.iter().map(|a| escolha("com", a, &ADORNOS.map(|x| x.0), "")).collect::<Res<Vec<_>>>()?;
    let sem = d.sem.iter().map(|a| escolha("sem", a, &TIRAVEIS, "")).collect::<Res<Vec<_>>>()?;
    if d.tamanho != 0.0 && !(0.3..=4.0).contains(&d.tamanho) {
        return Err(format!("tamanho: {} vezes o da espécie; use de 0,3 a 4", d.tamanho));
    }
    let papeis = o.0.cores.keys().cloned().collect::<Vec<_>>();
    // Papel escrito como gente fala: "barriga" no cachorro é o papel 'claro'.
    let mut ditas = BTreeMap::new();
    for (k, c) in &d.cores {
        crate::criar::cor(c).map_err(|x| format!("cores.{k}: {x}"))?;
        let papel = papel_de(k, &|p| papeis.iter().any(|x| x == p)).ok_or_else(|| format!("cores: '{k}' não existe em {quem}; use {}", papeis.join(", ")))?;
        ditas.insert(papel.to_string(), pelo(c));
    }
    let chefe = nivel == "chefe";
    let do_nivel = do_nivel(&o.0.plano, do_chefe, nivel);
    for s in sem.iter().filter(|s| !s.is_empty()) {
        if !feitio::tirar(&mut o, s) && !do_nivel.contains(s) {
            return Err(format!("sem: {quem} não tem {s}"));
        }
    }
    // As cores ditas entram antes, para os adornos nascerem com elas; a principal leva as da mesma pele junto.
    if let Some(c) = ditas.get(principal) {
        feitio::tingir(&mut o.0, principal, c, &ditas);
    }
    o.0.cores.extend(ditas.clone());
    let tamanho = if d.tamanho > 0.0 { d.tamanho } else { 1.0 };
    if d.filhote {
        feitio::remocar(&mut o);
    } else if tamanho >= 1.4 {
        feitio::agigantar(&mut o);
    }
    feitio::encorpar(&mut o, if porte.is_empty() && chefe { "forte" } else { porte });
    let mut postos: Vec<&str> = vec![];
    if nivel != "comum" {
        postos = do_nivel.into_iter().filter(|a| !sem.contains(a)).collect();
        feitio::subir_nivel(&mut o, chefe, principal, &postos, &ditas);
    }
    for a in com.iter().filter(|a| !a.is_empty()) {
        if !postos.contains(a) {
            let antes = o.0.clone();
            feitio::adornar(&mut o, principal, a, if chefe { 1.0 } else { 0.8 });
            if antes.partes == o.0.partes && antes.riscos == o.0.riscos {
                return Err(format!("com: {a} não serve em {quem}: {}", ADORNOS.iter().find(|x| x.0 == *a).map_or("", |x| x.1)));
            }
            postos.push(a);
        }
    }
    let mut b = o.0;
    if let Some(k) = ditas.keys().find(|k| !b.usa_cor(k)) {
        return Err(format!("cores: nada em {quem} usa '{k}'; use {}, ou acrescente o adorno que leva essa cor", papeis.join(", ")));
    }
    let usadas: Vec<String> = b.cores.keys().filter(|k| b.usa_cor(k)).cloned().collect();
    b.cores.retain(|k, _| usadas.contains(k));
    let k = tamanho * if d.filhote { 0.62 } else { 1.0 } * match nivel { "chefe" => 1.5, "elite" => 1.15, _ => 1.0 };
    // Filhote de bicho miúdo para em 14 px: menor que isso, olho e pata não cabem.
    b.altura = if d.altura > 0.0 { d.altura } else if k != 1.0 { (b.altura * k).round().max(b.altura.min(14.0)) } else { b.altura };
    if !d.nome.is_empty() {
        b.nome = d.nome.clone();
    }
    b.normal()
}
