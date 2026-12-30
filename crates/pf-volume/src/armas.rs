//! O que vai nas mãos: que armas há, com que golpe cada uma se usa e como se segura. O desenho é sempre o da receita
//! do ícone: a espada da mochila, a do chão e a da mão são a mesma.

use crate::criar::{cor, paleta, papel, Atelie, Med, PADRAO, P3, SO_DITAS};
use crate::item::{formar, Bancada, ItemDescrito, NaMao, VivoDito};
use crate::figura::Vulto;
use crate::jeito::{self, Jeito, Molde};
use crate::modelo::{Aponta, Corpo, Forma, Modelo, PoseBraco, Segura, Vivo};
use crate::nomes::{achar, parecido};
use crate::racas::Materia;
use pf_core::color::{hex, Rgb};
use pf_core::Res;
use pf_motion::{Quat, Vec3};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::json;
use std::collections::BTreeMap;

/// Armas da mão direita, o que são e o ataque que combina.
pub const ARMAS: [(&str, &str, &str); 32] = [
    ("nenhuma", "mãos vazias", "attack_unarmed"),
    ("espada", "espada de uma mão", "attack_sword"),
    ("montante", "espadão de duas mãos", "attack_greatsword"),
    ("katana", "katana", "attack_sword"),
    ("adaga", "adaga", "attack_stab"),
    ("adagas", "uma adaga em cada mão", "attack_dagger"),
    ("machado", "machado de uma lâmina", "attack_axe"),
    ("machado_grande", "machado de duas lâminas", "attack_greatsword"),
    ("martelo", "martelo de guerra", "attack_greatsword"),
    ("maca", "maça com cabeça de metal", "attack_axe"),
    ("clava", "clava de madeira com pregos", "attack_axe"),
    ("lanca", "lança", "attack_spear"),
    ("tridente", "tridente", "attack_spear"),
    ("foice", "foice comprida", "attack_greatsword"),
    ("cajado", "cajado com cristal", "attack_staff"),
    ("varinha", "varinha", "cast"),
    ("cetro", "cetro curto de ouro com gema", "cast"),
    ("arco", "arco, na mão esquerda", "attack_bow"),
    ("besta", "besta, que atira virotes", "attack_crossbow"),
    ("picareta", "picareta de mineiro", "attack_greatsword"),
    ("tocha", "tocha acesa, que ilumina o corpo", "attack_sword"),
    ("cimitarra", "espada larga e curva, de um fio", "attack_sword"),
    ("florete", "espada fina de estocada, com copo na guarda", "attack_stab"),
    ("alabarda", "haste com lâmina de machado e ponta", "attack_greatsword"),
    ("bengala", "bengala de castão de ouro", "attack_sword"),
    ("vassoura", "vassoura de palha", "attack_staff"),
    ("chave_inglesa", "chave de ferro", "attack_axe"),
    ("vara_pesca", "vara de pescar, com linha e anzol", "attack_staff"),
    ("alaude", "alaúde tocado à frente do corpo", "cast"),
    ("pistola", "pistola", "attack_pistol"),
    ("mosquete", "espingarda antiga, de coronha de madeira", "attack_crossbow"),
    ("fuzil", "fuzil moderno", "attack_crossbow"),
];
/// O que vai na mão esquerda.
pub const ESCUDOS: [(&str, &str); 10] = [
    ("nenhum", "mão vazia"), ("escudo", "escudo de cavaleiro, em ponta"), ("redondo", "escudo redondo de madeira"), ("torre", "escudo alto retangular"), ("livro", "livro de magia"), ("chama", "fogo mágico na mão"),
    ("frasco", "frasco de poção"), ("lanterna", "lanterna acesa"), ("archote", "tocha na mão esquerda, com a arma na direita"), ("gancho", "gancho de pirata no lugar da mão"),
];

/// O que vai numa das mãos: um nome do catálogo ou outra coisa, descrita em formas. Em JSON é um texto ou um objeto.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Empunhado {
    /// Do catálogo: ele próprio, ou o de que o descrito tem o jeito de segurar e de golpear.
    nome: String,
    /// O que muda a forma dele: "espada longa quebrada".
    jeitos: Vec<Jeito>,
    descrito: Option<Box<ItemDescrito>>,
}
impl Empunhado {
    pub(crate) fn com(nome: &str, jeitos: Vec<Jeito>) -> Empunhado {
        Empunhado { nome: nome.into(), jeitos, descrito: None }
    }
    pub(crate) fn jeitos(&self) -> &[Jeito] {
        &self.jeitos
    }
    /// Uma em cada mão?
    pub(crate) fn par(&self) -> bool {
        self.jeitos.contains(&Jeito::Par)
    }
    pub fn descrito(&self) -> Option<&ItemDescrito> {
        self.descrito.as_deref()
    }
    /// A arma do catálogo de que esta tem a pose e os golpes: quem leva duas espadas luta como quem leva duas adagas.
    pub fn como(&self) -> &str {
        if self.par() && self.nome != "pistola" { "adagas" } else { &self.nome }
    }
    /// O nome com os adjetivos: "espada longa runica".
    pub fn escrito(&self) -> String {
        jeito::escrever(&self.nome, &self.jeitos)
    }
}
impl From<&str> for Empunhado {
    fn from(n: &str) -> Self {
        let (nome, jeitos) = jeito::ler(n);
        Empunhado { nome, jeitos, descrito: None }
    }
}
impl From<String> for Empunhado {
    fn from(n: String) -> Self {
        n.as_str().into()
    }
}
impl From<ItemDescrito> for Empunhado {
    fn from(d: ItemDescrito) -> Self {
        Empunhado { nome: d.na_mao.as_ref().map(|n| n.como.clone()).unwrap_or_default(), jeitos: vec![], descrito: Some(Box::new(d)) }
    }
}
impl std::ops::Deref for Empunhado {
    type Target = String;
    fn deref(&self) -> &String {
        &self.nome
    }
}
impl std::ops::DerefMut for Empunhado {
    fn deref_mut(&mut self) -> &mut String {
        &mut self.nome
    }
}
impl PartialEq<&str> for Empunhado {
    fn eq(&self, n: &&str) -> bool {
        self.nome == *n
    }
}
impl Serialize for Empunhado {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match &self.descrito { Some(d) => d.serialize(s), None => s.serialize_str(&self.escrito()) }
    }
}
impl<'a> Deserialize<'a> for Empunhado {
    fn deserialize<D: Deserializer<'a>>(d: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        Ok(match serde_json::Value::deserialize(d)? {
            serde_json::Value::String(n) => n.into(),
            v if v.is_object() => {
                let nome = v["nome"].as_str().unwrap_or("sem nome").to_string();
                serde_json::from_value::<ItemDescrito>(v).map_err(|e| D::Error::custom(format!("'{nome}': {e}")))?.into()
            }
            v => return Err(D::Error::custom(format!("na mão vai um nome do catálogo ou um item descrito em formas, e veio {v}"))),
        })
    }
}

/// Arma e escudo em formas soltas, para a mão de um modelo pronto. `altura`: a de quem segura.
/// Devolve um modelo só com as formas e a paleta, e as poses do braço esquerdo e do direito.
pub fn de_mao(altura: f32, na_direita: &Empunhado, na_esquerda: &Empunhado, cores: &BTreeMap<String, String>) -> Res<(Modelo, [Option<Segura>; 2])> {
    let mut a = Atelie { m: Med::de_mao(altura), formas: vec![], rampas: vec![], vivos: vec![], cores: BTreeMap::new(), materia: Materia::Carne };
    for (n, x) in PADRAO {
        a.cores.insert(n.into(), papel(cores, n, x)?);
    }
    for n in SO_DITAS.into_iter().filter(|n| cores.contains_key(*n)) {
        a.cores.insert(n.into(), papel(cores, n, "")?);
    }
    let (arma, escudo, _) = ocupar(na_direita, na_esquerda)?;
    let r = armar(&mut a, arma, na_direita, escudo == "nenhum")?;
    let l = escudar(&mut a, escudo, na_esquerda.descrito(), arma, na_direita.par())?;
    // Quem recebe a arma já traz a sua luz: o fogo aparece, mas não pinta o corpo.
    a.vivos.iter_mut().for_each(|v| v.ilumina = None);
    let usadas: Vec<(String, Rgb, f32)> = a.rampas.iter().filter(|r| a.formas.iter().any(|f| f.rampa == r.0 || f.orla.as_ref().is_some_and(|o| o.0 == r.0)) || a.vivos.iter().any(|v| v.rampa == r.0)).cloned().collect();
    let (colors, ramps) = paleta(&usadas, 5, 0.022, 1.0);
    let m = Modelo { nome: format!("{arma} {escudo}"), perna: a.m.p.max(6.0), corpo: Corpo::default(), paleta: json!({"colors": colors, "ramps": ramps}), contorno: String::new(), formas: a.formas, cabeca_3d: None, cabeca_pintada: None, vivos: a.vivos, segura_l: None, segura_r: None, sombra: 0, conjura_l: false, preenche: None, sombra_propria: None, rastro: rastro_de(na_direita, arma).into(), golpes: vec![] };
    Ok((m, [l, r]))
}

/// Nome e cor de cada forma da arma na mão, com o cristal e o fogo que ela tem.
#[cfg(test)]
pub(crate) fn pintada(d: &crate::criar::Pedido) -> Vec<(String, Rgb)> {
    let mut a = Atelie { m: Med::de_mao(80.0), formas: vec![], rampas: vec![], vivos: vec![], cores: BTreeMap::new(), materia: Materia::Carne };
    for (n, x) in PADRAO {
        a.cores.insert(n.into(), papel(&d.cores, n, x).unwrap());
    }
    for n in SO_DITAS.into_iter().filter(|n| d.cores.contains_key(*n)) {
        a.cores.insert(n.into(), papel(&d.cores, n, "").unwrap());
    }
    armar(&mut a, ocupar(&d.arma, &"".into()).unwrap().0, &d.arma, true).unwrap();
    let da = |r: &str| a.rampas.iter().find(|x| x.0 == r).map(|x| x.1);
    let vivo = |t: &str| match t { "orbe" => "cristal", t => t }.to_string();
    a.formas.iter().filter_map(|f| Some((f.nome.clone(), da(&f.rampa)?))).chain(a.vivos.iter().filter_map(|v| Some((vivo(&v.tipo), da(&v.rampa)?)))).collect()
}

/// Quem segura uma destas não leva nada na esquerda.
pub(crate) const DUAS_MAOS: [&str; 12] = ["arco", "besta", "adagas", "montante", "machado_grande", "foice", "alabarda", "vara_pesca", "vassoura", "alaude", "mosquete", "fuzil"];

/// Acha arma e escudo no catálogo e confere se cabem juntos nas mãos: (arma, escudo, ataque).
pub(crate) fn ocupar(arma: &Empunhado, escudo: &Empunhado) -> Res<(&'static str, &'static str, &'static str)> {
    let (armas, escudos) = (ARMAS.map(|x| x.0), ESCUDOS.map(|x| x.0));
    let acha = |o: &str, e: &Empunhado, vazio: &'static str, l: &[&'static str]| {
        let n = e.nome.trim();
        let mais_perto = || parecido(n, l).map(|x| format!(" Quis dizer '{x}'?")).unwrap_or_default();
        if let Some(d) = &e.descrito {
            return achar(n, l).filter(|x| *x != vazio).ok_or_else(|| {
                let erro = if n.is_empty() { "falta na_mao.como".to_string() } else { format!("na_mao.como '{n}' desconhecido.{}", mais_perto()) };
                format!("{o} '{}': {erro}. Diga de qual destes ele tem o jeito de segurar e de golpear: {}", d.nome, l[1..].join(", "))
            });
        }
        if n.is_empty() {
            return Ok(vazio);
        }
        achar(n, l).ok_or_else(|| format!("{o}: '{n}' desconhecido.{} Use {}. {}", mais_perto(), l.join(", "), fora_do_catalogo(o, l[1])))
    };
    let (par, dita) = (arma.par(), arma);
    // Quem leva duas iguais luta como quem leva duas adagas.
    let arma = acha("arma", arma, "nenhuma", &armas).map(|a| if par && a != "pistola" { "adagas" } else { a })?;
    let escudo = acha("escudo", escudo, "nenhum", &escudos)?;
    if escudo != "nenhum" && (par || DUAS_MAOS.contains(&arma)) {
        return Err(format!("a arma '{}' ocupa as duas mãos: tire o escudo ou troque a arma", dita.escrito().replace(" par", " em par")));
    }
    // Com a outra mão no escudo, a lança estoca por cima dele.
    let golpe = if escudo != "nenhum" && matches!(arma, "lanca" | "tridente") { "attack_stab" } else { golpe_da_arma(arma) };
    Ok((arma, escudo, golpe))
}

/// Como pôr na mão o que o catálogo não tem.
pub fn fora_do_catalogo(onde: &str, parecida: &str) -> String {
    format!("Outra qualquer se descreve em formas, e o mesmo arquivo dá o ícone e vai à mão: item --descreve {parecida} (a mais parecida) -o meu.json, mude as formas e passe --{onde} meu.json")
}

/// Ação que só faz sentido com algo na mão, e o que serve no catálogo.
pub fn pede_arma(acao: &str) -> Option<&'static str> {
    Some(match acao {
        "attack_sword" | "attack_sword_2" | "attack_stab" => "espada, katana, cimitarra, florete, adaga, machado, maca ou clava",
        "attack_axe" => "machado, maca, clava, chave_inglesa ou espada",
        "attack_greatsword" | "attack_spin" => "montante, machado_grande, martelo, alabarda ou foice",
        "attack_dagger" => "adagas",
        "attack_spear" => "lanca ou tridente",
        "attack_bow" => "arco",
        "attack_crossbow" => "besta, mosquete ou fuzil",
        "attack_pistol" => "pistola",
        "attack_staff" => "cajado",
        _ => return None,
    })
}

/// O que ela deixa no ar: fogo, riscos de vento quando não tem corte, ou a lua de aço da lâmina (vazio).
pub(crate) fn rastro_da_arma(arma: &str) -> &'static str {
    match arma {
        "tocha" => "fogo",
        "martelo" | "maca" | "clava" | "cajado" | "vassoura" | "bengala" | "chave_inglesa" | "vara_pesca" | "alaude" | "varinha" | "cetro" | "besta" | "pistola" | "mosquete" | "fuzil" => "pancada",
        _ => "",
    }
}

/// O que o golpe deixa no ar com esta na mão: a espada em chamas deixa fogo.
pub(crate) fn rastro_de(e: &Empunhado, arma: &str) -> &'static str {
    jeito::tema_de(&e.jeitos).map_or_else(|| rastro_da_arma(arma), |t| t.rastro)
}

/// O golpe próprio de uma arma do catálogo.
fn golpe_da_arma(arma: &str) -> &'static str {
    ARMAS.iter().find(|x| x.0 == arma).map_or("attack_unarmed", |x| x.2)
}

/// Segundo golpe, para combinar com o primeiro.
pub(crate) fn segundo_golpe(arma: &str) -> Option<&'static str> {
    Some(match arma {
        "espada" | "katana" | "cimitarra" | "bengala" => "attack_sword_2",
        "florete" | "adaga" | "machado" | "maca" | "clava" | "chave_inglesa" => "attack_sword",
        "montante" | "machado_grande" | "foice" | "alabarda" => "attack_spin",
        "nenhuma" => "attack_kick",
        _ => return None,
    })
}

/// O que "attack" e "attack_2" querem dizer para quem segura esta arma do catálogo.
pub fn golpes_da_arma(arma: &str) -> Vec<String> {
    let arma = do_catalogo(arma);
    [Some(golpe_da_arma(arma)), segundo_golpe(arma)].into_iter().flatten().map(String::from).collect()
}

/// O golpe se lê com esta arma do catálogo na mão? Arco e besta só atiram, e só eles atiram.
pub fn arma_serve(acao: &str, arma: &str) -> bool {
    let arma = do_catalogo(arma);
    let tiro = |a: &str| match a { "attack_bow" | "arco" => 1, "attack_crossbow" | "besta" | "mosquete" | "fuzil" => 2, "attack_pistol" | "pistola" => 3, _ => 0 };
    pede_arma(acao).is_none() || (arma != "nenhuma" && tiro(acao) == tiro(arma))
}

/// O nome que a arma tem no catálogo: "bow" é o arco.
fn do_catalogo(arma: &str) -> &'static str {
    achar(arma, &ARMAS.map(|a| a.0)).unwrap_or("nenhuma")
}

/// Como uma arma do catálogo vai à mão. O desenho vem da receita do ícone, e estas medidas também se dão nela.
struct Pega {
    osso: &'static str,
    /// Quantas pernas mede uma unidade da receita.
    k: f32,
    /// Onde a mão fecha.
    mao: P3,
    /// Giro (graus em x, y, z) que deixa a ponta em +Y, o fio em −X e o lado de cima da arma de tiro em −Z.
    gira: P3,
    /// Quantas vezes se estica o que fica abaixo da mão: a haste do ícone é curta para a ponta aparecer.
    estica: f32,
    /// Peças que só o ícone mostra.
    sem: &'static [&'static str],
}

const PEGA: Pega = Pega { osso: "weapon_r", k: 1.0, mao: [0.0; 3], gira: [0.0; 3], estica: 1.0, sem: &[] };

fn pega(arma: &str) -> Pega {
    match arma {
        "espada" => Pega { k: 1.08, mao: [0.0, -0.265, 0.0], ..PEGA },
        "montante" => Pega { k: 1.60, mao: [0.0, -0.17, 0.0], ..PEGA },
        "katana" => Pega { k: 1.15, mao: [0.005, -0.25, 0.0], ..PEGA },
        "adaga" => Pega { k: 0.80, mao: [0.0, -0.175, 0.0], ..PEGA },
        "machado" => Pega { k: 1.0, mao: [0.0, -0.36, 0.0], ..PEGA },
        "machado_grande" => Pega { k: 1.30, mao: [0.0, -0.15, 0.0], ..PEGA },
        "martelo" => Pega { k: 1.35, mao: [0.0, -0.14, 0.0], ..PEGA },
        "maca" => Pega { k: 0.85, mao: [0.0, -0.41, 0.0], ..PEGA },
        "clava" => Pega { k: 0.95, mao: [0.0, -0.40, 0.0], ..PEGA },
        "lanca" | "tridente" => Pega { k: 1.10, mao: [0.0, -0.15, 0.0], estica: 2.37, ..PEGA },
        "foice" => Pega { k: 1.25, mao: [0.01, -0.25, 0.0], estica: 2.87, ..PEGA },
        "alabarda" => Pega { k: 1.20, mao: [0.0, -0.15, 0.0], estica: 2.17, ..PEGA },
        "cajado" => Pega { k: 1.10, mao: [0.012, -0.05, 0.0], estica: 1.98, sem: &["cristal"], ..PEGA },
        "vassoura" => Pega { k: 1.15, mao: [0.0, 0.06, 0.0], gira: [0.0, 0.0, 180.0], estica: 1.93, ..PEGA },
        "picareta" => Pega { k: 1.15, mao: [0.0, -0.12, 0.0], ..PEGA },
        "varinha" => Pega { k: 0.62, mao: [0.0, -0.42, 0.0], ..PEGA },
        "cetro" => Pega { k: 0.62, mao: [0.0, -0.40, 0.0], ..PEGA },
        "tocha" => Pega { k: 0.72, mao: [0.0, -0.40, 0.0], sem: &["chama", "miolo", "brasa"], ..PEGA },
        "arco" => Pega { osso: "weapon_l", mao: [-0.17, 0.0, 0.0], gira: [0.0, 90.0, 0.0], sem: &["corda", "flecha", "ponta", "penas"], ..PEGA },
        "besta" => Pega { k: 0.80, mao: [0.0, -0.22, 0.0], gira: [0.0, 180.0, 0.0], ..PEGA },
        "mosquete" => Pega { k: 1.10, mao: [0.05, -0.24, 0.0], gira: [0.0, -90.0, 0.0], ..PEGA },
        "fuzil" => Pega { k: 0.90, mao: [-0.23, -0.18, 0.0], gira: [0.0, -90.0, 90.0], ..PEGA },
        "pistola" => Pega { k: 0.52, mao: [-0.27, -0.22, 0.0], gira: [0.0, -90.0, 90.0], ..PEGA },
        "cimitarra" => Pega { mao: [0.01, -0.30, 0.0], ..PEGA },
        "florete" => Pega { k: 0.95, mao: [0.0, -0.35, 0.0], ..PEGA },
        "bengala" => Pega { k: 0.80, mao: [0.0, 0.36, 0.0], gira: [0.0, 0.0, 180.0], ..PEGA },
        "chave_inglesa" => Pega { k: 0.62, mao: [0.0, -0.30, 0.0], ..PEGA },
        "vara_pesca" => Pega { k: 1.20, mao: [-0.40, -0.42, 0.0], gira: [0.0, 0.0, 40.6], sem: &["linha", "boia", "anzol"], ..PEGA },
        "alaude" => Pega { k: 0.72, mao: [0.0, -0.27, 0.20], ..PEGA },
        _ => PEGA,
    }
}

/// O que vive numa arma do catálogo, nas medidas da receita dela e já no molde do pedido.
fn vivos_de(nome: &str, m: Option<&Molde>, jeitos: &[Jeito]) -> Vec<VivoDito> {
    // No cajado de caveira não há cristal que pulse.
    if jeitos.contains(&Jeito::Caveira) {
        return vec![];
    }
    let mut l = vivos_da_receita(nome);
    if let Some(m) = m {
        l.iter_mut().for_each(|v| v.em = m.ponto(v.em, false));
        if jeitos.contains(&Jeito::Chamas) {
            l.extend(m.fogos().into_iter().map(|em| VivoDito { tipo: "chama".into(), em, raio: 0.050, ..Default::default() }));
        }
    }
    l
}
fn vivos_da_receita(nome: &str) -> Vec<VivoDito> {
    let v = |tipo: &str, em: P3, raio: f32| vec![VivoDito { tipo: tipo.into(), em, raio, ..Default::default() }];
    match nome {
        "cajado" => v("orbe", [0.0, 0.43, 0.02], 0.115),
        "tocha" | "archote" => v("chama", [0.0, 0.14, 0.0], 0.10 / pega("tocha").k),
        "lanterna" => vec![VivoDito { tipo: "orbe".into(), em: [0.0, -0.08, 0.0], raio: 0.050 / pega_l(nome).k, cor: FOGO.into(), luz: true }],
        "pistola" => v("disparo", [0.58, 0.13, 0.02], 0.115 / pega(nome).k),
        "mosquete" => v("disparo", [-0.045, 0.72, 0.05], 0.125 / pega(nome).k),
        "fuzil" => v("disparo", [0.70, 0.05, 0.03], 0.110 / pega(nome).k),
        _ => vec![],
    }
}
const FOGO: &str = "#fa9632";

/// Como uma arma ou um escudo do catálogo vai à mão, por escrito. `cor`: a que o pedido deu a ele.
pub(crate) fn na_mao_de(nome: &str, cor: &str, jeitos: &[Jeito]) -> Option<NaMao> {
    let esquerda = nome != "nenhum" && ESCUDOS.iter().any(|e| e.0 == nome);
    // O par de adagas é uma só, em cada mão: descreva uma e diga como: adagas.
    if !esquerda && (matches!(nome, "nenhuma" | "adagas") || !ARMAS.iter().any(|a| a.0 == nome)) {
        return None;
    }
    // O ícone de um par são duas cruzadas, e na mão vai uma em cada lado.
    if jeitos.contains(&Jeito::Par) {
        return None;
    }
    let m = if esquerda { None } else { Molde::novo(nome, jeitos) };
    let p = if esquerda { pega_l(nome) } else { pega(nome).no_molde(m.as_ref(), jeitos) };
    let curto = |v: f32| (v * 1e4).round() / 1e4;
    let vivos: Vec<VivoDito> = vivos_de(nome, m.as_ref(), jeitos).into_iter().map(|v| VivoDito { raio: curto(v.raio), cor: if v.tipo == "disparo" || cor.is_empty() { v.cor } else { cor.into() }, ..v }).collect();
    Some(NaMao {
        como: nome.into(),
        tamanho: curto(p.k * 0.42),
        mao: Some(p.mao),
        outra: if esquerda { None } else { outra_de(nome, &p, m.as_ref()) },
        gira: (p.gira != [0.0; 3]).then_some(p.gira),
        estica: if p.estica == 1.0 { 0.0 } else { p.estica },
        sem: (!p.sem.is_empty()).then(|| p.sem.iter().map(|s| s.to_string()).collect()),
        vivos: (!vivos.is_empty()).then_some(vivos),
    })
}

/// Onde a outra mão segura, na receita.
fn outra_de(arma: &str, eu: &Pega, m: Option<&Molde>) -> Option<P3> {
    let p = match arma {
        "montante" => Some([0.0, -0.30, 0.0]),
        "machado_grande" | "martelo" | "picareta" => Some([0.0, -0.42, 0.0]),
        "lanca" | "tridente" => Some([0.0, 0.13, 0.0]),
        "foice" | "alabarda" => Some([0.0, eu.mao[1] - 0.36 / (eu.k * eu.estica), 0.0]),
        "besta" => Some([0.0, 0.10, 0.0]),
        "mosquete" => Some([-0.02, 0.10, 0.0]),
        "fuzil" => Some([0.27, 0.0, 0.0]),
        "alaude" => Some([0.0, 0.30, 0.10]),
        _ => None,
    };
    p.map(|p| m.map_or(p, |m| m.ponto(p, false)))
}

impl Pega {
    /// A pega da arma que o pedido alongou, encurtou ou partiu.
    fn no_molde(mut self, m: Option<&Molde>, jeitos: &[Jeito]) -> Pega {
        let Some(m) = m else { return self };
        self.k *= m.k;
        self.mao = m.ponto(self.mao, false);
        if jeitos.contains(&Jeito::Quebrada) {
            self.estica = 1.0;
        } else if jeitos.contains(&Jeito::Curta) {
            self.estica = 1.0 + (self.estica - 1.0) * 0.3;
        }
        self
    }
    /// A mesma pega com o que a descrição muda nela.
    fn com(mut self, d: Option<&ItemDescrito>) -> Pega {
        if let Some(n) = d.and_then(|d| d.na_mao.as_ref()) {
            self.k = if n.tamanho > 0.0 { n.tamanho / 0.42 } else { self.k };
            self.mao = n.mao.unwrap_or(self.mao);
            self.gira = n.gira.unwrap_or(self.gira);
            self.estica = if n.estica > 0.0 { n.estica } else { self.estica };
        }
        self
    }
    /// Ponto da receita no referencial da mão, em px.
    fn em(&self, p: P3, perna: f32) -> P3 {
        let v = self.giro() * (Vec3::from(p) - Vec3::from(self.mao)) * self.k * perna;
        (if v.y < 0.0 { v * Vec3::new(1.0, self.estica, 1.0) } else { v }).to_array()
    }
    fn giro(&self) -> Quat {
        crate::malha::euler(self.gira)
    }
    /// Põe na mão o que a receita `nome` desenha, com as cores `c` e `d` dela (vazias: as de quem segura), ou o que a
    /// descrição `feito` traz.
    fn por(&self, a: &mut Atelie, nome: &str, [c, d]: [&str; 2], jeitos: &[Jeito], feito: Option<&ItemDescrito>) -> Res<()> {
        let (perna, n0) = (a.m.q, a.formas.len());
        let cabo = a.cores.get("cabo").copied();
        let mut b = Bancada::na_mao(a, self.k * perna);
        let r = match feito {
            Some(d) => formar(&mut b, d),
            None => {
                b.cabo(nome, cabo);
                jeito::com_jeito(&mut b, nome, c, d, jeitos).map(drop)
            }
        };
        *a = b.a;
        r?;
        let q = self.giro();
        let u = self.k * perna;
        let ditas = feito.and_then(|d| d.na_mao.as_ref()?.sem.as_ref());
        // O crânio não é o cristal que vive à parte.
        let fica = |n: &str| ditas.map_or_else(|| !self.sem.contains(&n), |l| !l.iter().any(|x| x == n));
        for mut f in a.formas.split_off(n0).into_iter().filter(|f| fica(&f.nome)) {
            let g = q * crate::malha::giro(&f);
            if f.caminho.is_empty() {
                f.centro = self.em(f.centro.map(|v| v / u), perna);
            } else {
                // O caminho sai pronto no referencial da mão: assim o que se estica é a haste, e não a grossura dela.
                f.caminho.iter_mut().for_each(|p| *p = self.em(p.map(|v| v / u), perna));
            }
            let (y, x, z) = g.to_euler(glam::EulerRot::YXZ);
            f.gira = if f.caminho.is_empty() { [x, y, z].map(|v| { let v = v.to_degrees(); if v.abs() < 1e-3 { 0.0 } else { v } }) } else { [0.0; 3] };
            (f.ossos, f.fino) = (vec![self.osso.into()], true);
            a.formas.push(f);
        }
        Ok(())
    }
}

/// Como uma peça do catálogo vai à mão esquerda, com a frente dela (+Z) para fora.
fn pega_l(escudo: &str) -> Pega {
    let e = Pega { osso: "weapon_l", ..PEGA };
    match escudo {
        "escudo" => Pega { k: 0.72, mao: [0.0, 0.10, -0.08], ..e },
        "torre" => Pega { k: 0.94, mao: [0.0, 0.10, -0.06], ..e },
        "redondo" => Pega { k: 0.62, mao: [0.0, 0.08, -0.09], ..e },
        "livro" => Pega { k: 0.40, mao: [0.0, -0.28, -0.12], ..e },
        "lanterna" => Pega { k: 0.46, mao: [0.0, 0.48, 0.0], sem: &["chama"], ..e },
        "archote" => Pega { osso: "weapon_l", ..pega("tocha") },
        // O copo veste a mão.
        "gancho" => Pega { k: 0.44, mao: [0.0, -0.30, 0.0], ..e },
        "frasco" => Pega { k: 0.30, ..e },
        _ => e,
    }
}

/// Que cores de quem segura pintam a arma: a da parte que o ícone pinta primeiro e a da segunda.
pub(crate) fn papeis(arma: &str) -> [&'static str; 2] {
    match arma {
        "cajado" | "varinha" => ["magia", "madeira"],
        "cetro" => ["magia", "guarda"],
        "besta" => ["madeira", "arma"],
        "arco" | "clava" | "bengala" | "alaude" | "vara_pesca" => ["madeira", "guarda"],
        "pistola" | "mosquete" | "fuzil" => ["arma", "cabo"],
        "picareta" | "tocha" | "vassoura" => ["arma", "madeira"],
        _ => ["arma", "guarda"],
    }
}

/// Guarda e anéis de uma arma desta cor, quando ninguém disse a deles: ouro sobre ouro apagaria o desenho.
pub(crate) fn realce(arma: &str, c: Rgb, guarda: Rgb) -> Option<&'static str> {
    (papeis(arma)[1] == "guarda" && crate::criar::longe(c, guarda, 1.0) < 0.09).then_some("#666e84")
}

/// As cores que a receita recebe: a que o pedido deu à arma vai na parte que o ícone também pintaria.
fn tintas(a: &Atelie, arma: &str) -> [String; 2] {
    let escrita = |papel: &str| {
        let c = a.cores.get(papel)?;
        let comum = match papel { "guarda" | "cabo" => "", "arma" => "aco", p => PADRAO.iter().find(|x| x.0 == p)?.1 };
        (cor(comum).ok() != Some(*c)).then(|| hex(*c))
    };
    let [p, s] = papeis(arma);
    // Aço, ouro, couro e madeira a bancada já tira de quem segura.
    let c = matches!(arma, "varinha" | "cetro" | "bengala" | "alaude" | "picareta" | "pistola" | "mosquete" | "fuzil" | "tocha" | "vassoura").then(|| escrita(p)).flatten();
    let d = (matches!(s, "guarda" | "cabo") || arma == "varinha").then(|| escrita(s)).flatten().or_else(|| (s == "cabo").then(|| escrita("madeira")).flatten());
    let d = d.or_else(|| realce(arma, *a.cores.get(p)?, a.cores["detalhe"]).map(String::from));
    [c.unwrap_or_default(), d.unwrap_or_default()]
}

/// Dá vida ao que a arma tem de vivo: o cristal pulsa, o fogo queima e o tiro clareia a boca do cano.
fn viver(a: &mut Atelie, eu: &Pega, l: &[VivoDito]) -> Res<()> {
    let p = a.m.q;
    for v in l {
        let dita = if v.cor.is_empty() { None } else { Some(cor(&v.cor).map_err(|e| format!("na_mao.vivos: {e}"))?) };
        let (em, raio) = (eu.em(v.em, p), v.raio * eu.k * p);
        let vivo = |rampa: String, acima: f32, raio: f32, ilumina: Option<(String, f32, f32)>, acoes: Vec<String>| Vivo { tipo: v.tipo.clone(), osso: eu.osso.into(), em, acima, raio, rampa, ilumina, acoes };
        let novo = match v.tipo.as_str() {
            "orbe" if v.luz => {
                let c = dita.unwrap_or(a.cores["magia"]);
                let (r, b) = (a.rampa("fogo", c, 0.0), a.rampa("brasa", if v.cor == FOGO { [240, 130, 60] } else { c }, 0.0));
                vivo(r, 0.0, raio.max(1.5), Some((b, 0.6 * p, 0.8)), vec![])
            }
            "orbe" => {
                let c = dita.unwrap_or(a.cores["magia"]);
                vivo(a.rampa("cristal", c, 0.0), 0.0, raio.max(2.0), None, vec![])
            }
            "chama" => {
                let dita = dita.or(a.cores.get("enfeite").copied());
                let (f, b) = (a.rampa("fogo", dita.unwrap_or([250, 150, 50]), 0.0), a.rampa("brasa", dita.unwrap_or([240, 130, 60]), 0.0));
                vivo(f, p * 0.05, raio.max(2.4), Some((b, p * 0.7, 0.8)), vec![])
            }
            "disparo" => vivo("fogo".into(), 0.0, raio.max(2.0), None, vec!["attack".into()]),
            t => return Err(format!("na_mao.vivos: tipo '{t}' desconhecido; use orbe, chama ou disparo")),
        };
        a.vivos.push(novo);
    }
    Ok(())
}

/// O que vive no que vai à mão: o que a descrição diz ou, sem ela, o da arma do catálogo com a cor `c`.
fn vida(nome: &str, c: &str, jeitos: &[Jeito], feito: Option<&ItemDescrito>) -> Vec<VivoDito> {
    feito.and_then(|d| d.na_mao.as_ref()?.vivos.clone()).unwrap_or_else(|| vivos_de(nome, Molde::novo(nome, jeitos).filter(|_| !jeitos.is_empty()).as_ref(), jeitos).into_iter().map(|v| VivoDito { cor: if v.tipo == "chama" { c.into() } else { v.cor }, ..v }).collect())
}

/// Põe a arma na mão e diz como se espera com ela. `arma`: a do catálogo de que ela tem a pose; `eu`: a do pedido.
/// `livre`: a outra mão não leva nada.
pub(crate) fn armar(a: &mut Atelie, arma: &str, pedida: &Empunhado, livre: bool) -> Res<Option<Segura>> {
    if arma == "nenhuma" {
        return Ok(None);
    }
    let (feita, jeitos) = (pedida.descrito(), pedida.jeitos());
    let par = pedida.par();
    let p = a.m.q;
    let g = (p * 0.022).max(0.9);
    // Duas espadas: a pose é a de duas adagas, e o desenho, o da espada.
    let uma = if feita.is_none() { do_catalogo(&pedida.nome) } else { arma };
    let uma = if uma == "adagas" { "adaga" } else { uma };
    let [c, d] = tintas(a, uma);
    let m = if jeitos.is_empty() { None } else { Molde::novo(uma, jeitos) };
    let pegar = || pega(uma).no_molde(m.as_ref(), jeitos).com(feita);
    let eu = pegar();
    let duas = arma == "adagas" || par;
    for osso in if duas { vec!["weapon_r", "weapon_l"] } else { vec![eu.osso] } {
        let (n0, eu) = (a.formas.len(), Pega { osso, ..pegar() });
        eu.por(a, uma, [&c, &d], jeitos, feita)?;
        viver(a, &eu, &vida(uma, &c, jeitos, feita))?;
        if duas && osso == "weapon_l" {
            a.formas[n0..].iter_mut().for_each(|f| f.nome += "_e");
        }
    }
    // A corda que se puxa e a linha que balança.
    match arma {
        "arco" => {
            let (me, co, pe) = (a.tinta("", "arma")?, a.tinta("creme", "detalhe")?, a.tinta("vermelho", "detalhe")?);
            // Vai de uma ponta à outra da corda do ícone, passando pela mão que puxa.
            let dita = feita.and_then(|d| d.formas.iter().find(|f| f.nome == "corda" && f.pontos.len() > 1 && f.pontos.iter().all(|q| q.len() == 3)));
            let em = |y: f32| { let q = [0.16, y, 0.0]; let q = m.map_or(q, |m| m.ponto(q, false)); [q[0], q[1]] };
            let [t, b] = dita.map_or_else(|| [em(0.56), em(-0.56)], |f| [&f.pontos[0], &f.pontos[f.pontos.len() - 1]].map(|q| [q[0], q[1]]));
            let ponto = [t, [(t[0] + b[0]) * 0.5, (t[1] + b[1]) * 0.5], b].map(|q| eu.em([q[0], q[1], 0.0], p));
            let f = a.via("corda", eu.osso, &co, &ponto, &[[0.0, 0.45, 0.45], [1.0, 0.45, 0.45]]);
            (f.fino, f.tiro) = (true, "corda".into());
            // Da mão que puxa até passar um pouco da mão do arco.
            for (n, r, de, ate, k, fim) in [("flecha", &co, 0.0f32, 0.72f32, 0.5f32, 0.5f32), ("flecha_penas", &pe, 0.0, 0.12, 1.15, 0.8), ("flecha_ponta", &me, 0.70, 0.84, 1.25, 0.1)] {
                let f = a.via(n, "weapon_r", r, &[[0.0, de * p, 0.0], [0.0, ate * p, 0.0]], &[[0.0, g * k, g * k], [1.0, g * fim, g * fim]]);
                (f.fino, f.acoes, f.tom, f.tiro) = (true, vec!["attack_bow".into()], 0.12, "municao".into());
            }
            return Ok(None);
        }
        "vara_pesca" => {
            let (l, b) = (a.tinta("branco", "detalhe")?, a.tinta("vermelho", "detalhe")?);
            let t = eu.em([0.40, 0.50, 0.0], p);
            // Pende da ponta, com a boia no fim: solta, cai sempre para o chão.
            let (n, r) = (6, (p * 0.040).max(1.3));
            let linha: Vec<P3> = (0..=n).map(|i| [t[0], t[1] - p * 0.80 * i as f32 / n as f32, t[2]]).collect();
            let f = a.via("linha", eu.osso, &l, &linha, &[[0.0, 0.42, 0.42], [0.90, 0.42, 0.42], [0.92, r, r], [1.0, r, r]]);
            (f.fino, f.mola, f.orla) = (true, 0.96, Some((b, -r * 1.9)));
        }
        "besta" => a.formas.iter_mut().filter(|f| matches!(f.nome.as_str(), "virote" | "ponta")).for_each(|f| f.tiro = "municao".into()),
        _ => {}
    }
    let outra = feita.and_then(|d| d.na_mao.as_ref()?.outra).or_else(|| outra_de(arma, &eu, m.as_ref()));
    Ok(Some(repouso(arma, livre, outra.map(|p| eu.em(p, a.m.q).map(|v| v / a.m.p)))))
}

/// Como se espera com cada arma na mão. `livre`: a outra mão não leva nada; `outra`: onde ela segura.
fn repouso(arma: &str, livre: bool, outra: Option<P3>) -> Segura {
    // Direções do braço, do antebraço e da ponta da arma, e quanto da pose vale contra o balanço do corpo.
    let (braco, antebraco, d, peso): (P3, P3, P3, f32) = match arma {
        // Pesada: atravessada na frente do corpo, a cabeça da arma por fora do ombro e o pé do cabo no outro quadril.
        "montante" | "machado_grande" | "martelo" | "picareta" if livre => ([-0.25, -0.90, -0.25], [0.20, -0.05, 1.0], [-0.65, 0.75, 0.10], 0.95),
        "montante" | "machado_grande" | "martelo" | "picareta" => ([-0.45, -0.85, 0.15], [-0.30, -0.10, 0.85], [-0.42, 1.0, -0.12], 0.85),
        // De tiro: colada ao corpo, o cano baixo e para a frente. A direção exata é a do olhar (ver `empunha`).
        "mosquete" | "fuzil" | "besta" => ([-0.30, -0.90, -0.20], [0.24, -0.30, 0.90], [0.45, -0.55, 0.70], 0.95),
        "pistola" => ([-0.28, -0.95, 0.02], [-0.14, -0.85, 0.50], [-0.16, -0.80, 0.58], 0.9),
        // Haste em pé ao lado, com o pé no chão.
        "cajado" | "lanca" | "tridente" | "foice" => ([-0.55, -0.80, 0.12], [-0.50, 0.05, 0.80], [-0.10, 1.0, 0.02], 0.85),
        "alabarda" | "vassoura" | "vara_pesca" => ([-0.55, -0.80, 0.12], [-0.50, 0.05, 0.80], [-0.10, 1.0, 0.04], 0.85),
        "bengala" => ([-0.40, -0.90, 0.10], [-0.35, -0.55, 0.75], [0.0, -1.0, 0.10], 0.9),
        "alaude" => ([-0.30, -0.90, 0.16], [0.50, -0.06, 0.84], [0.86, 0.50, 0.10], 0.95),
        "adaga" | "adagas" | "varinha" | "cetro" | "tocha" => ([-0.40, -0.88, 0.12], [-0.30, -0.10, 0.90], [-0.22, 1.0, 0.25], 0.8),
        // Um fio só: inclinada para fora, para que de frente e de costas também se veja para onde ela corta.
        "katana" | "cimitarra" | "machado" => ([-0.42, -0.90, 0.12], [-0.35, -0.30, 0.85], [-0.62, 0.88, 0.12], 0.9),
        // Lâmina erguida ao lado do corpo.
        _ => ([-0.42, -0.90, 0.12], [-0.35, -0.30, 0.85], [-0.28, 1.0, 0.10], 0.9),
    };
    Segura {
        braco,
        antebraco,
        arma: Some(d),
        peso,
        // Instrumento tem lado certo; o resto mostra o lado largo, mesmo a besta e o machado, largos como um escudo.
        vira: Some(arma != "alaude"),
        aponta: match arma {
            "mosquete" | "fuzil" | "pistola" => Aponta::Cano,
            "besta" => Aponta::Besta,
            _ => Aponta::Fio,
        },
        // Quem toca não larga o instrumento para lançar a magia.
        acoes: if arma == "alaude" { [("cast".to_string(), PoseBraco { braco, antebraco, arma: Some(d), peso: 0.9 })].into_iter().collect() } else { BTreeMap::new() },
        outra: outra.filter(|_| livre),
        outra_so_no_golpe: matches!(arma, "lanca" | "tridente" | "foice" | "alabarda"),
    }
}

/// Põe na mão esquerda o que `ESCUDOS` tem, ou o que a descrição `feito` traz com o jeito de um deles. `par`: a arma da
/// direita tem outra igual aqui.
pub(crate) fn escudar(a: &mut Atelie, escudo: &str, feito: Option<&ItemDescrito>, arma: &str, par: bool) -> Res<Option<Segura>> {
    let p = a.m.q;
    let eu = pega_l(escudo).com(feito);
    let em_pe = |k: f32| Segura {
        braco: [0.42, -0.88, 0.18],
        antebraco: [0.30, -0.15, 0.90],
        arma: Some([0.0, 1.0, 0.0]),
        peso: k,
        vira: Some(false),
        acoes: [
            ("block".to_string(), PoseBraco { braco: [0.10, -0.42, 0.90], antebraco: [-0.50, 0.42, 0.75], arma: Some([0.0, 1.0, 0.0]), peso: 1.0 }),
            ("attack".to_string(), PoseBraco { braco: [0.50, -0.80, 0.30], antebraco: [0.05, 0.05, 1.0], arma: Some([0.0, 1.0, 0.10]), peso: 0.95 }),
            ("hurt".to_string(), PoseBraco { braco: [0.30, -0.70, 0.60], antebraco: [-0.20, 0.20, 0.90], arma: Some([0.0, 1.0, 0.0]), peso: 0.9 }),
        ]
        .into_iter()
        .collect(),
        ..Default::default()
    };
    match escudo {
        // Com o braço baixo o arco fica deitado, a corda para cima; ao atirar, vale a pose do movimento.
        "nenhum" if arma == "arco" => Ok(Some(Segura {
            braco: [0.38, -0.90, 0.10],
            antebraco: [0.25, -0.60, 0.70],
            arma: Some([0.62, 0.57, 0.54]),
            peso: 0.85,
            vira: Some(true),
            aponta: Aponta::Arco,
            acoes: [("attack_bow".to_string(), PoseBraco { braco: [0.0, -1.0, 0.0], antebraco: [0.0, -1.0, 0.0], arma: None, peso: 0.0 })].into_iter().collect(),
            ..Default::default()
        })),
        "nenhum" if arma == "pistola" && par => Ok(Some(Segura {
            braco: [0.28, -0.95, 0.02],
            antebraco: [0.14, -0.85, 0.50],
            arma: Some([0.16, -0.80, 0.58]),
            peso: 0.9,
            vira: Some(true),
            aponta: Aponta::Cano,
            // As duas atiram juntas.
            acoes: [("attack_pistol".to_string(), PoseBraco { braco: [0.12, -0.28, 0.95], antebraco: [-0.04, 0.06, 1.0], arma: Some([-0.02, 0.03, 1.0]), peso: 0.95 })].into_iter().collect(),
            ..Default::default()
        })),
        "nenhum" => Ok((arma == "adagas" || par).then(|| Segura { braco: [0.40, -0.88, 0.12], antebraco: [0.30, -0.10, 0.90], arma: Some([0.22, 1.0, 0.25]), peso: 0.8, vira: None, ..Default::default() })),
        "frasco" | "chama" if feito.is_some() => {
            eu.por(a, escudo, ["", ""], &[], feito)?;
            viver(a, &eu, &vida(escudo, "", &[], feito))?;
            Ok(Some(Segura { braco: [0.34, -0.88, 0.30], antebraco: [0.22, 0.10, 0.95], arma: Some([0.05, 1.0, 0.0]), peso: 0.92, vira: Some(false), ..Default::default() }))
        }
        "frasco" => {
            let c = a.cores["magia"];
            let (r, o) = (a.rampa("pocao", c, 0.0), a.tinta("#dcecf2", "detalhe")?);
            let f = a.bola("frasco", "weapon_l", &r, [0.0, 0.05 * p, 0.0], [0.085 * p, 0.090 * p, 0.085 * p]);
            (f.metal, f.tom) = (0.6, 0.06);
            let f = a.via("frasco_gargalo", "weapon_l", &o, &[[0.0, 0.11 * p, 0.0], [0.0, 0.20 * p, 0.0]], &[[0.0, 0.030 * p, 0.030 * p], [0.7, 0.028 * p, 0.028 * p], [1.0, 0.040 * p, 0.040 * p]]);
            (f.fino, f.tom) = (true, 0.05);
            let q = a.tinta("", "madeira")?;
            a.bola("frasco_rolha", "weapon_l", &q, [0.0, 0.22 * p, 0.0], [0.030 * p, 0.028 * p, 0.030 * p]).fino = true;
            Ok(Some(Segura { braco: [0.34, -0.88, 0.30], antebraco: [0.22, 0.10, 0.95], arma: Some([0.05, 1.0, 0.0]), peso: 0.92, vira: Some(false), ..Default::default() }))
        }
        "lanterna" => {
            // Pende da mão erguida.
            eu.por(a, escudo, ["", ""], &[], feito)?;
            viver(a, &eu, &vida(escudo, "", &[], feito))?;
            Ok(Some(Segura { braco: [0.50, -0.70, 0.45], antebraco: [0.35, 0.45, 0.80], arma: Some([0.0, 1.0, 0.0]), peso: 0.92, vira: Some(false), ..Default::default() }))
        }
        "archote" => {
            eu.por(a, "tocha", ["", ""], &[], feito)?;
            viver(a, &eu, &vida(escudo, "", &[], feito))?;
            Ok(Some(Segura { braco: [0.45, -0.85, 0.20], antebraco: [0.45, 0.10, 0.85], arma: Some([0.20, 1.0, 0.15]), peso: 0.9, vira: None, ..Default::default() }))
        }
        "gancho" => {
            eu.por(a, escudo, ["", ""], &[], feito)?;
            Ok(Some(Segura { braco: [0.42, -0.90, 0.10], antebraco: [0.40, -0.40, 0.82], arma: Some([0.40, -0.25, 0.88]), peso: 0.85, vira: Some(true), ..Default::default() }))
        }
        "escudo" | "torre" | "redondo" => {
            // A borda é de aço e o campo da cor de quem o leva, a menos que o pedido diga outra coisa.
            let campo = a.cores.get("escudo").or(a.cores.get("principal").filter(|_| escudo != "redondo")).map(|c| hex(*c)).unwrap_or_default();
            let aro = a.cores.get("aro").map_or("aco".to_string(), |c| hex(*c));
            let n0 = a.formas.len();
            eu.por(a, escudo, [&campo, &aro], &[], feito)?;
            // Quem segura vê o avesso: tábua, e não a pintura da frente.
            let (u, w) = (eu.k * p, a.tinta("", "madeira")?);
            let mut avesso = vec![];
            for f in a.formas[n0..].iter_mut().filter(|f| matches!(f.nome.as_str(), "campo" | "tabuas")) {
                f.chato = true;
                avesso.push(Forma { nome: "avesso".into(), rampa: w.clone(), metal: 0.0, tom: -0.06, vulto: Some(Vulto::Chapa(0.025 * u, 0.02 * u)), centro: [f.centro[0], f.centro[1], f.centro[2] - 0.03 * u], ..f.clone() });
            }
            a.formas.extend(avesso);
            Ok(Some(em_pe(1.0)))
        }
        "livro" => {
            // Capa que se destaca da roupa: a do pedido ou, sem ela, vermelha; em quem já veste vermelho, azul.
            let capa = a.cores.get("escudo").map_or_else(|| if crate::criar::longe(cor("vermelho").unwrap_or_default(), a.cores["principal"], 1.0) > 0.16 { "vermelho".into() } else { "azul".into() }, |c| hex(*c));
            eu.por(a, escudo, [&capa, ""], &[], feito)?;
            Ok(Some(Segura { braco: [0.30, -0.85, 0.40], antebraco: [0.05, 0.05, 0.95], arma: Some([0.05, 1.0, 0.0]), peso: 0.95, vira: Some(false), ..Default::default() }))
        }
        _ => {
            // Fogo comum, ou da cor da magia de quem o segura.
            let c = if a.cores["magia"] == [90, 200, 230] { None } else { Some(a.cores["magia"]) };
            let (f, b) = (a.rampa("fogo", c.unwrap_or([250, 150, 50]), 0.0), a.rampa("brasa", c.unwrap_or([240, 130, 60]), 0.0));
            a.vivos.push(Vivo { tipo: "chama".into(), osso: "hand_l".into(), em: [0.0, -0.08 * p, 0.02 * p], acima: 0.16 * p, raio: (0.14 * p).max(2.6), rampa: f, ilumina: Some((b, 0.6 * p, 1.0)), acoes: vec![] });
            Ok(Some(Segura { braco: [0.62, -0.62, 0.30], antebraco: [0.72, 0.12, 0.62], arma: None, peso: 0.85, vira: Some(false), ..Default::default() }))
        }
    }
}
