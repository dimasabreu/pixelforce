//! Itens: do nome ao ícone. Cada receita monta um objeto pequeno em formas 3D, medido no tamanho final do
//! ícone, e o mesmo pintor dos personagens o desenha. Daí saem luz, contorno e paleta iguais em toda a coleção.

use crate::armas::Empunhado;
use crate::criar::{self, paleta, Atelie, Item, Med, P3};
pub(crate) use crate::figura::{faixa, macia, roda, Contorno, Vulto, P2};
use crate::jeito::{self, Jeito};
use crate::malha::{self, Grade, Osso, Pose};
use crate::modelo::{Corpo, Forma, Modelo, Textura};
use crate::pintar::{self, Quadro, VAZIO};
use crate::nomes::{achar_com_cor, cor_de_coisa, em_ordem, liga, limpar, sem_quantia};
use crate::oficios::tema;
use crate::receitas::{desconhecido, ITENS};
use crate::{Luz, Traco, VolOpt};
use glam::{Mat3, Quat};
use pf_core::color::{hex, oklch, Rgb};
use pf_core::{Palette, Rect, Res, Sprite, N4};
use pf_motion::{Clip, Vec3, BONES};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug)]
pub struct ItemOpt {
    /// Lado do ícone em px.
    pub tamanho: usize,
    pub luz: Luz,
    /// Quadros de uma volta completa (0 = só o ícone parado).
    pub giro: usize,
}
impl Default for ItemOpt {
    fn default() -> Self {
        ItemOpt { tamanho: 32, luz: Luz { az: -40.0, el: 50.0 }, giro: 0 }
    }
}

/// Um item pronto.
pub struct Icone {
    pub nome: String,
    pub sprite: Sprite,
    pub giro: Vec<Sprite>,
    /// O que não coube em pixels neste tamanho, em palavras. Vazio = legível.
    pub defeitos: Vec<String>,
    /// Menor tamanho em que tudo cabe, quando este não serve.
    pub serve: Option<usize>,
}

/// De que lado se olha a receita e o que precisa aparecer.
pub(crate) struct Feitio {
    /// Graus: inclinação da câmera, giro em volta do eixo de pé e giro no plano da tela.
    pub olhar: P3,
    /// Partes sem as quais o item não se reconhece: começo do nome das formas.
    pub chave: Vec<String>,
    /// Precisa mostrar um furo.
    pub furo: bool,
}

/// Traço de 1 px por cima do desenho pronto: letra do pergaminho, veio da madeira, costura.
struct Risco {
    p: Vec<Vec3>,
    /// Degraus de tom a mais (+) ou a menos (−) que o desenho embaixo.
    passo: i32,
    /// Menor ícone em que ele cabe.
    min: usize,
}

/// Ponto de luz branca em superfície lisa: centro, raios em px e giro.
struct Brilho {
    c: Vec3,
    r: [f32; 2],
    gira: f32,
}

/// Uma forma de um item, como se escreve em JSON. Medidas em frações do item, +Y para cima e +Z para quem olha.
/// Cada `tipo` usa só os campos dele (ver `CAMPOS`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Passo {
    pub tipo: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub nome: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub cor: String,
    #[serde(skip_serializing_if = "falso")]
    pub metal: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pontos: Vec<Vec<f32>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub perfil: Vec<P3>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub contornos: Vec<Contorno>,
    /// (cantos do polígono, tons a mais ou a menos)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub faces: Vec<(Vec<P3>, f32)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub centro: Option<P3>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tamanho: Option<P3>,
    /// Raio mínimo em px: o que não pode sumir no ícone pequeno.
    #[serde(skip_serializing_if = "zero")]
    pub min: f32,
    #[serde(skip_serializing_if = "zero")]
    pub z: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vulto: Option<Vulto>,
    #[serde(skip_serializing_if = "zero")]
    pub liso: f32,
    /// Gira (graus em x, y, z) e desloca a figura ou as facetas.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vira: Option<[P3; 2]>,
    #[serde(skip_serializing_if = "zero")]
    pub tom: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quina: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tampa: Option<P2>,
    #[serde(skip_serializing_if = "falso")]
    pub fino: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gira: Option<P3>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub textura: Option<Textura>,
    /// Risco: degraus de tom a mais ou a menos, e o menor ícone em que ele cabe.
    #[serde(skip_serializing_if = "nada")]
    pub passo: i32,
    #[serde(skip_serializing_if = "nulo")]
    pub cabe_em: usize,
}
fn falso(v: &bool) -> bool {
    !v
}
fn zero(v: &f32) -> bool {
    *v == 0.0
}
fn nada(v: &i32) -> bool {
    *v == 0
}
fn nulo(v: &usize) -> bool {
    *v == 0
}

/// Item fora do catálogo, descrito em formas.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ItemDescrito {
    pub nome: String,
    /// Graus: inclinação da câmera, giro em volta do eixo de pé e giro no plano da tela.
    pub olhar: P3,
    /// Nomes das formas sem as quais o item não se reconhece. Vazio = todas.
    pub chave: Vec<String>,
    /// Precisa mostrar um furo (anel, argola da chave).
    pub furo: bool,
    pub formas: Vec<Passo>,
    /// Como ele vai à mão de um personagem. Sem isto é só um ícone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub na_mao: Option<NaMao>,
}

/// Como um item descrito vai à mão, nas medidas das formas dele. O que falta vale o de `como`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NaMao {
    /// Arma ou escudo do catálogo de que ele tem o jeito: a pose, o golpe e o risco no ar.
    pub como: String,
    /// Quanto mede um lado 1 das formas, em alturas de quem segura: 0.45 numa espada, 0.67 num montante.
    #[serde(skip_serializing_if = "zero")]
    pub tamanho: f32,
    /// Onde a mão fecha, e onde a outra segura.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mao: Option<P3>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outra: Option<P3>,
    /// Giro (graus em x, y, z) que deixa a ponta para cima e o fio para a esquerda.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gira: Option<P3>,
    /// Quantas vezes se estica o cabo para baixo da mão: no ícone ele é curto para a ponta aparecer.
    #[serde(skip_serializing_if = "zero")]
    pub estica: f32,
    /// Formas que só o ícone mostra.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sem: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vivos: Option<Vec<VivoDito>>,
}

/// O que cada campo de `na_mao` quer dizer.
pub const NA_MAO: &str = "como = arma ou escudo do catálogo de que ele tem a pose, o golpe e o risco no ar (adagas = um em cada mão); tamanho = quanto mede um lado 1 das formas, em alturas de quem segura (espada 0.45, montante 0.67); mao e outra = onde cada mão fecha, nas medidas das formas; estica = quantas vezes o cabo cresce para baixo da mão; sem = formas que só o ícone mostra; vivos = o que se mexe: {tipo: orbe | chama | disparo, em: [x, y, z], raio, cor}. O que falta vale o de como";

/// O que se mexe sozinho numa arma, no lugar dele nas formas.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct VivoDito {
    /// orbe (cristal que pulsa), chama (fogo) ou disparo (clarão na boca do cano, só na hora do tiro).
    pub tipo: String,
    pub em: P3,
    pub raio: f32,
    /// Vazia: a da magia de quem segura, ou a do fogo.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub cor: String,
    /// O orbe também ilumina quem o leva (a chama ilumina sempre).
    #[serde(skip_serializing_if = "falso")]
    pub luz: bool,
}

/// O que se pede: um nome do catálogo ou um item descrito.
#[derive(Clone, Debug)]
pub enum Pedir {
    Nome(Item),
    Descrito(ItemDescrito),
}
impl Pedir {
    /// Nome de arquivo que diz o que foi pedido: "pocao:azul" vira pocao_azul.
    pub fn arquivo(&self) -> String {
        match self {
            Pedir::Nome(i) => { let (n, c, d) = i.partes(); limpar([n, c, d].join(" ").trim()) }
            Pedir::Descrito(d) => limpar(&d.nome),
        }
    }
}
impl From<Item> for Pedir {
    fn from(i: Item) -> Self {
        Pedir::Nome(i)
    }
}

/// Campos que cada tipo de forma usa, além de nome, cor, metal, tom, quina, tampa, fino, gira e textura.
pub const CAMPOS: [(&str, &str, &str); 9] = [
    ("torno", "pontos min", "peça redonda de pé: pontos = [altura, raio] de baixo para cima"),
    ("via", "pontos perfil min", "tubo por um caminho: pontos = [x, y, z]; perfil = [t de 0 a 1, raio x, raio z]"),
    ("aro", "centro tamanho min", "aro de frente: tamanho = [raio x, raio y, grossura]"),
    ("bola", "centro tamanho", "elipsoide: tamanho = raios [x, y, z]"),
    ("caixa", "centro tamanho", "caixa: tamanho = meios lados [x, y, z]"),
    ("figura", "contornos z vulto vira", "desenho plano com volume: contornos = {reto|macio: [[x, y]...]}, {faixa: [[x, y, meia largura]...]} ou {roda: [cx, cy, rx, ry]}; vulto = {fofo: k}, {vinco: k}, {quilha: k} ou {chapa: [espessura, borda]}"),
    ("facetas", "faces liso vira", "faces planas: faces = [[[x, y, z]...], tom]; liso de 0 (a luz desenha) a 1 (só o tom)"),
    ("risco", "pontos passo cabe_em", "traço de 1 px por cima: passo = degraus de tom; cabe_em = menor ícone"),
    ("brilho", "centro tamanho gira", "ponto de luz branca: tamanho = [raio x, raio y, 0]"),
];

/// Bancada: as receitas escrevem em frações do item e a bancada converte para px.
pub(crate) struct Bancada {
    pub a: Atelie,
    pub u: f32,
    /// Aço, ouro, couro e madeira são os de quem segura, e não os do catálogo.
    veste: bool,
    /// Cor do cabo e o material que ela troca na receita.
    cabo: Option<(&'static str, Rgb)>,
    /// O que já foi feito, para sair em JSON: (escrita, forma que nasceu dela).
    feito: Vec<(Passo, Option<usize>)>,
    riscos: Vec<Risco>,
    brilhos: Vec<Brilho>,
}

impl Bancada {
    fn novo(u: f32) -> Res<Bancada> {
        let mut a = Atelie { m: Med::de_mao(u / 0.42), formas: vec![], rampas: vec![], vivos: vec![], cores: BTreeMap::new(), materia: crate::racas::Materia::Carne };
        for (n, x) in criar::PADRAO {
            a.cores.insert(n.into(), criar::cor(x)?);
        }
        Ok(Bancada { a, u, veste: false, cabo: None, feito: vec![], riscos: vec![], brilhos: vec![] })
    }
    /// A bancada de quem está sendo vestido, para o item ir na mão dele. Devolva-a com `*a = b.a`.
    pub fn na_mao(a: &mut Atelie, u: f32) -> Bancada {
        let vazio = Atelie { m: Med::de_mao(1.0), formas: vec![], rampas: vec![], vivos: vec![], cores: BTreeMap::new(), materia: a.materia };
        Bancada { a: std::mem::replace(a, vazio), u, veste: true, cabo: None, feito: vec![], riscos: vec![], brilhos: vec![] }
    }
    /// É o ícone, e não a mão de alguém?
    pub fn icone(&self) -> bool {
        !self.veste
    }
    /// Tira da bancada as formas feitas desde `n0` e devolve por escrito o que se fez.
    pub fn recolher(&mut self, n0: usize) -> Vec<Passo> {
        let l = escrever(std::mem::take(&mut self.feito), &self.a.formas);
        self.a.formas.truncate(n0);
        self.riscos.clear();
        self.brilhos.clear();
        l
    }
    /// Faz de novo o que está escrito.
    pub fn refazer(&mut self, l: &[Passo]) -> Res<()> {
        l.iter().try_for_each(|p| fazer(self, p))
    }
    /// Pinta o cabo de `nome` de outra cor.
    pub fn cabo(&mut self, nome: &str, c: Option<Rgb>) {
        let de = match nome { "espada" | "montante" | "adaga" | "adagas" | "cimitarra" | "florete" | "maca" => "couro", "katana" => "azul_escuro", "varinha" => "marrom_escuro", _ => "madeira" };
        self.cabo = c.map(|c| (de, c));
    }
    fn anota(&mut self, tipo: &str, nome: &str, rampa: &str, p: Passo) {
        let (cor, metal) = self.a.rampas.iter().find(|r| r.0 == rampa).map(|r| (criar::nome_da_cor(r.1), r.2 > 0.0)).unwrap_or_default();
        let forma = (!rampa.is_empty()).then(|| self.a.formas.len() - 1);
        self.feito.push((Passo { tipo: tipo.into(), nome: nome.into(), cor, metal, ..p }, forma));
    }
    fn px(&self, l: &[P3]) -> Vec<P3> {
        l.iter().map(|p| p.map(|v| v * self.u)).collect()
    }
    /// Perfil em frações, com espessura mínima em px.
    fn grosso(&self, l: &[P3], min: f32) -> Vec<P3> {
        l.iter().map(|p| [p[0], (p[1] * self.u).max(min), (p[2] * self.u).max(min)]).collect()
    }
    /// Torneado: `l` = (altura, raio), de baixo para cima.
    pub fn torno(&mut self, nome: &str, rampa: &str, l: &[P2]) -> &mut Forma {
        let (y0, y1) = (l[0][0], l[l.len() - 1][0]);
        let perfil: Vec<P3> = l.iter().map(|p| [(p[0] - y0) / (y1 - y0), p[1], p[1]]).collect();
        self.tubo(nome, rampa, &[[0.0, y0, 0.0], [0.0, y1, 0.0]], &perfil, 0.0);
        self.anota("torno", nome, rampa, Passo { pontos: l.iter().map(|p| p.to_vec()).collect(), ..Default::default() });
        self.ultima()
    }
    pub fn via(&mut self, nome: &str, rampa: &str, caminho: &[P3], perfil: &[P3], min: f32) -> &mut Forma {
        self.tubo(nome, rampa, caminho, perfil, min);
        self.anota("via", nome, rampa, Passo { pontos: caminho.iter().map(|p| p.to_vec()).collect(), perfil: perfil.to_vec(), min, ..Default::default() });
        self.ultima()
    }
    fn tubo(&mut self, nome: &str, rampa: &str, caminho: &[P3], perfil: &[P3], min: f32) {
        let (c, p) = (self.px(caminho), self.grosso(perfil, min));
        self.a.via(nome, "hips", rampa, &c, &p).tampa = [0.0, 0.0];
    }
    fn ultima(&mut self) -> &mut Forma {
        self.a.formas.last_mut().expect("acabou de entrar uma forma")
    }
    /// Aro fechado no plano da tela.
    pub fn aro(&mut self, nome: &str, rampa: &str, c: P3, r: P2, g: f32, min: f32) -> &mut Forma {
        let l: Vec<P3> = (0..=24).map(|i| { let (s, k) = (i as f32 / 24.0 * TAU).sin_cos(); [c[0] + k * r[0], c[1] + s * r[1], c[2]] }).collect();
        self.tubo(nome, rampa, &l, &[[0.0, g, g], [1.0, g, g]], min);
        self.anota("aro", nome, rampa, Passo { centro: Some(c), tamanho: Some([r[0], r[1], g]), min, ..Default::default() });
        self.ultima()
    }
    pub fn bola(&mut self, nome: &str, rampa: &str, c: P3, r: P3) -> &mut Forma {
        self.solido("bola", nome, rampa, c, r)
    }
    pub fn caixa(&mut self, nome: &str, rampa: &str, c: P3, r: P3) -> &mut Forma {
        let f = self.solido("caixa", nome, rampa, c, r);
        f.tipo = "caixa".into();
        f
    }
    fn solido(&mut self, tipo: &str, nome: &str, rampa: &str, c: P3, r: P3) -> &mut Forma {
        let (c1, r1) = (c.map(|v| v * self.u), r.map(|v| (v * self.u).max(0.35)));
        self.a.bola(nome, "hips", rampa, c1, r1);
        self.anota(tipo, nome, rampa, Passo { centro: Some(c), tamanho: Some(r), ..Default::default() });
        self.ultima()
    }
    /// Sólido de faces planas: cada face é um polígono convexo com um tom a mais ou a menos.
    /// `liso`: 0 = a luz desenha as faces; 1 = só o tom de cada uma (pedra que brilha por dentro).
    pub fn facetas(&mut self, nome: &str, rampa: &str, faces: &[(Vec<P3>, f32)], liso: f32) -> &mut Forma {
        let px = faces.iter().map(|(l, tom)| (self.px(l), *tom)).collect();
        self.a.poe(Forma { nome: nome.into(), tipo: "facetas".into(), ossos: vec!["hips".into()], rampa: rampa.into(), quina: 2.0, faces: px, liso, ..Default::default() });
        self.anota("facetas", nome, rampa, Passo { faces: faces.to_vec(), liso, ..Default::default() });
        self.ultima()
    }
    /// Figura plana com volume, na frente e atrás de `z`.
    pub fn figura<C: Into<Contorno> + Clone>(&mut self, nome: &str, rampa: &str, l: &[C], z: f32, vulto: Vulto) -> &mut Forma {
        let contornos: Vec<Contorno> = l.iter().cloned().map(Into::into).collect();
        let px = contornos.iter().map(|c| c.vezes(self.u)).collect();
        self.a.poe(Forma { nome: nome.into(), tipo: "figura".into(), ossos: vec!["hips".into()], rampa: rampa.into(), quina: 2.0, contornos: px, vulto: Some(vulto.vezes(self.u)), centro: [0.0, 0.0, z * self.u], ..Default::default() });
        self.anota("figura", nome, rampa, Passo { contornos, z, vulto: Some(vulto), ..Default::default() });
        self.ultima()
    }
    /// Gira (graus em x, y, z) e desloca a última `figura` ou `facetas`.
    pub fn vira(&mut self, g: P3, c: P3) {
        if let Some(p) = self.feito.last_mut() {
            p.0.vira = Some([g, c]);
        }
        let u = self.u;
        let f = self.ultima();
        f.gira = g;
        f.centro = (malha::giro(f) * Vec3::from(f.centro) + Vec3::from(c) * u).to_array();
    }
    pub fn brilho(&mut self, c: P3, r: P2, gira: f32) {
        self.anota("brilho", "", "", Passo { centro: Some(c), tamanho: Some([r[0], r[1], 0.0]), gira: (gira != 0.0).then_some([0.0, 0.0, gira]), ..Default::default() });
        self.brilhos.push(Brilho { c: Vec3::from(c) * self.u, r: r.map(|v| v * self.u), gira });
    }
    pub fn risco(&mut self, l: &[P3], passo: i32, min: usize) {
        self.anota("risco", "", "", Passo { pontos: l.iter().map(|p| p.to_vec()).collect(), passo, cabe_em: min, ..Default::default() });
        self.riscos.push(Risco { p: l.iter().map(|p| Vec3::from(*p) * self.u).collect(), passo, min });
    }
    /// Rampa da cor escrita ou, sem ela, da cor padrão do item.
    pub fn cor(&mut self, escrita: &str, padrao: &str, metal: bool) -> Res<String> {
        let n = if escrita.is_empty() { padrao } else { escrita };
        if let Some((_, c)) = self.cabo.filter(|k| escrita.is_empty() && k.0 == n) {
            return Ok(self.a.rampa("cabo", c, 0.0));
        }
        if let (true, true, Some(p)) = (self.veste, escrita.is_empty(), [("aco", "arma"), ("ouro", "detalhe"), ("couro", "couro"), ("madeira", "madeira")].iter().find(|x| x.0 == n)) {
            return self.a.tinta("", p.1);
        }
        let c = criar::cor(n)?;
        // O reflexo branco é do ícone: na mão, o metal é o mesmo do resto do personagem.
        let brilho = if !metal { 0.0 } else if self.veste { 1.0 } else { 2.0 };
        Ok(self.a.rampa(if n.starts_with('#') { "cor" } else { n }, c, brilho))
    }
}

/// O que se escreveu ao fazer cada forma, com o que a receita mudou nela depois.
fn escrever(feito: Vec<(Passo, Option<usize>)>, formas: &[Forma]) -> Vec<Passo> {
    feito
        .into_iter()
        .map(|(mut p, k)| {
            let Some(f) = k.map(|k| &formas[k]) else { return p };
            let tampa = if matches!(p.tipo.as_str(), "torno" | "via" | "aro") { [0.0, 0.0] } else { [1.0, 1.0] };
            p.tom = f.tom;
            p.quina = (f.quina != 2.0).then_some(f.quina);
            p.tampa = (f.tampa != tampa && !matches!(p.tipo.as_str(), "figura" | "facetas")).then_some(f.tampa);
            p.gira = (f.gira != [0.0; 3] && p.vira.is_none()).then_some(f.gira);
            p.fino = f.fino;
            p.textura = f.textura.clone();
            p
        })
        .collect()
}

/// Faz a forma escrita em JSON.
fn fazer(b: &mut Bancada, p: &Passo) -> Res<()> {
    let nome = if p.nome.is_empty() { &p.tipo } else { &p.nome };
    let onde = format!("forma '{nome}'");
    let Some((tipo, campos, uso)) = CAMPOS.iter().find(|c| c.0 == p.tipo) else {
        return Err(format!("{onde}: tipo '{}' desconhecido; use {}", p.tipo, CAMPOS.map(|c| c.0).join(", ")));
    };
    let sem_cor = matches!(*tipo, "risco" | "brilho");
    let comuns: &[&str] = if sem_cor { &["tipo"] } else { &["tipo", "nome", "cor", "metal", "tom", "quina", "tampa", "fino", "gira", "textura"] };
    let v = serde_json::to_value(p).map_err(|e| e.to_string())?;
    if let Some(k) = v.as_object().and_then(|o| o.keys().find(|k| !comuns.contains(&k.as_str()) && !campos.split(' ').any(|c| c == k.as_str()))) {
        return Err(format!("{onde}: '{k}' não é campo de {tipo}. {uso}"));
    }
    let trinca = |l: &[Vec<f32>], n: usize| -> Res<Vec<P3>> {
        l.iter().map(|q| if q.len() == n { Ok([q[0], q[1], q.get(2).copied().unwrap_or(0.0)]) } else { Err(format!("{onde}: cada ponto de {tipo} tem {n} números. {uso}")) }).collect()
    };
    let falta = |c: &str| format!("{onde}: falta '{c}'. {uso}");
    let pontos = |n: usize| -> Res<Vec<P3>> { if p.pontos.len() < 2 { Err(falta("pontos (2 ou mais)")) } else { trinca(&p.pontos, n) } };
    let (centro, tamanho) = (|| p.centro.ok_or_else(|| falta("centro")), || p.tamanho.ok_or_else(|| falta("tamanho")));
    if sem_cor {
        if *tipo == "brilho" {
            let r = tamanho()?;
            b.brilho(centro()?, [r[0], r[1]], p.gira.map_or(0.0, |g| g[2]));
        } else {
            let l = if p.pontos.is_empty() { return Err(falta("pontos")) } else { trinca(&p.pontos, 3)? };
            b.risco(&l, if p.passo == 0 { -1 } else { p.passo }, p.cabe_em);
        }
        return Ok(());
    }
    if p.cor.is_empty() {
        return Err(falta("cor"));
    }
    let r = b.cor(&p.cor, "", p.metal).map_err(|e| format!("{onde}: {e}"))?;
    match *tipo {
        "torno" => {
            let l: Vec<P2> = pontos(2)?.iter().map(|q| [q[0], q[1]]).collect();
            if l[l.len() - 1][0] <= l[0][0] {
                return Err(format!("{onde}: o torno sobe: a última altura tem de ser maior que a primeira"));
            }
            b.torno(nome, &r, &l);
        }
        "via" => {
            let l = pontos(3)?;
            if p.perfil.is_empty() {
                return Err(falta("perfil"));
            }
            b.via(nome, &r, &l, &p.perfil, p.min);
        }
        "aro" => {
            let t = tamanho()?;
            b.aro(nome, &r, centro()?, [t[0], t[1]], t[2], p.min);
        }
        "bola" => drop(b.bola(nome, &r, centro()?, tamanho()?)),
        "caixa" => drop(b.caixa(nome, &r, centro()?, tamanho()?)),
        "figura" => {
            if p.contornos.is_empty() || p.contornos.iter().any(|c| c.pontos().len() < 3) {
                return Err(falta("contornos (3 pontos ou mais)"));
            }
            b.figura(nome, &r, &p.contornos, p.z, p.vulto.unwrap_or(Vulto::Fofo(0.8)));
        }
        _ => {
            if p.faces.is_empty() || p.faces.iter().any(|f| f.0.len() < 3) {
                return Err(falta("faces (3 cantos ou mais)"));
            }
            b.facetas(nome, &r, &p.faces, p.liso);
        }
    }
    if let Some([g, c]) = p.vira {
        b.vira(g, c);
    }
    let f = b.ultima();
    f.tom = p.tom;
    f.quina = p.quina.unwrap_or(f.quina);
    f.tampa = p.tampa.unwrap_or(f.tampa);
    f.gira = p.gira.unwrap_or(f.gira);
    f.fino = p.fino;
    f.textura = p.textura.clone();
    Ok(())
}

/// Itens em que o metal ou a madeira é o detalhe: no anel, a primeira cor é a da pedra.
const MATERIAL_DEPOIS: &str = "cajado varinha cetro anel amuleto tocha archote flecha ampulheta livro";
/// Materiais que não são nome de cor.
const MATERIAIS: [(&str, &str); 11] = [
    ("pedra stone", "cinza"), ("vidro glass", "azul_claro"), ("wooden", "madeira"), ("leather", "couro"), ("obsidiana obsidian onix onyx", "#3a3350"), ("mithril mitral", "#a9dbe6"), ("marfim ivory", "osso"),
    ("jade", "#4fae7a"), ("platina platinum", "#d4dbe4"), ("latao brass", "#c9a24a"), ("adamantio adamantium adamantite", "#4f7f76"),
];
/// Elogio e uso, que não pedem desenho.
const NADA_PEDE: &str = "medieval rpg item icone arma jogo pixel art poderoso poderosa bonito bonita famoso famosa misterioso misteriosa batalha guerra combate luta fantasia battle war fantasy mighty";

/// De que parte da arma a frase está falando.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Parte {
    /// Lâmina, cano, ponta, cristal: o que leva a primeira cor.
    Principal,
    Guarda,
    Cabo,
    /// Runas, espinhos, caveira ou joia.
    Enfeite,
    /// O fogo de "chamas azuis": tinge tudo o que o tema tinha tingido.
    Tema(&'static str),
}

/// Um item como a frase o diz.
#[derive(Clone, Debug)]
pub struct ItemDito {
    pub nome: &'static str,
    pub cor: String,
    pub detalhe: String,
    /// Cor do cabo, da haste ou do punho.
    pub cabo: String,
    /// Cor das runas, das chamas, dos espinhos, da caveira ou da joia.
    pub enfeite: String,
    /// O risco que o golpe deixa, quando o tema da frase muda o dele.
    pub rastro: &'static str,
    /// O que muda a forma, e não só a cor: longa, quebrada, rúnica.
    pub jeitos: Vec<Jeito>,
    /// Palavras que não mudaram o desenho.
    pub sobrou: Vec<String>,
    parte: Option<Parte>,
}

impl ItemDito {
    pub(crate) fn novo(nome: &'static str) -> ItemDito {
        ItemDito { nome, cor: String::new(), detalhe: String::new(), cabo: String::new(), enfeite: String::new(), rastro: "", jeitos: vec![], sobrou: vec![], parte: None }
    }
    /// A arma com o que o próprio nome dela já diz: gládio é a espada curta e larga.
    pub(crate) fn chamado(nome: &'static str, palavra: &str) -> ItemDito {
        let mut d = ItemDito::novo(nome);
        for j in jeito::do_apelido(palavra) {
            jeito::juntar(nome, &mut d.jeitos, *j);
        }
        d
    }
    /// Dá a uma palavra o lugar dela: parte, cor, material ou tema. `false`: ela não muda este desenho. O ícone e a arma
    /// na mão leem as palavras por aqui, e por isso saem iguais.
    pub(crate) fn recebe(&mut self, palavra: &str) -> bool {
        let l = limpar(palavra);
        let um = |lista: &str| lista.split(' ').any(|x| x == l);
        if um(NADA_PEDE) {
            return true;
        }
        let nome = self.nome;
        let grupo = ITENS.iter().find(|i| i.0 == nome).map_or("", |i| i.1);
        let com_pedra = matches!(nome, "cajado" | "varinha" | "cetro" | "anel" | "amuleto");
        let parte = match () {
            _ if com_pedra && um("cristal orbe gema joia pedra crystal orb gem") => Some(Parte::Principal),
            _ if grupo != "arma" && grupo != "ferramenta" => None,
            _ if um("lamina laminas fio gume cano ponta blade barrel tip") => Some(Parte::Principal),
            _ if um("guarda pomo copo crossguard pommel hilt") => Some(Parte::Guarda),
            _ if um("cabo punho empunhadura haste coronha handle grip shaft stock") => Some(Parte::Cabo),
            _ => None,
        };
        if parte.is_some() {
            self.parte = parte;
            return true;
        }
        let material = um("ouro prata ferro aco bronze cobre madeira couro osso gold golden silver iron steel wooden leather bone dourado dourada prateado prateada marfim ivory latao brass platina platinum mithril mitral obsidiana obsidian");
        if let Some(c) = MATERIAIS.iter().find(|m| um(m.0)).map(|m| m.1).or_else(|| cor_de_coisa(&l)) {
            // Arma de fogo já é de aço, e varinha, de madeira: dizer isso não muda o tom delas.
            let natural = matches!((nome, c), ("pistola" | "mosquete" | "fuzil" | "picareta" | "vassoura", "aco" | "ferro") | ("varinha" | "bengala" | "cajado" | "arco" | "clava" | "vara_pesca" | "alaude" | "besta" | "vassoura", "madeira"));
            return natural || self.por(c, self.primeiro(c, material));
        }
        if let Some((_, c)) = achar_com_cor(&l, &ITENS.map(|i| i.0)).filter(|x| x.0 == "gema" && !x.1.is_empty()) {
            // "Anel de rubi": a pedra dá a cor.
            return self.por(c, true);
        }
        let falada = match l.as_str() { "magico" | "magica" | "encantado" | "encantada" | "magic" | "enchanted" => "arcano", "flaming" | "fiery" | "flamejantes" => "fogo", "frozen" | "icy" | "gelada" | "gelado" => "gelo", "electric" => "raio", x => x };
        let Some(t) = tema(falada) else {
            // "Lâmina larga", "cabo longo": a medida é da parte, e a arma toda se ajusta a ela.
            let j = jeito::jeito(&l).map(|j| match (self.parte, j) { (Some(Parte::Cabo), Jeito::Grande) => Jeito::Longa, (Some(Parte::Cabo), Jeito::Pequena) => Jeito::Curta, (_, j) => j });
            let coube = j.is_some_and(|j| jeito::juntar(nome, &mut self.jeitos, j));
            if coube {
                self.parte = jeito::e_coisa(&l).then_some(Parte::Enfeite);
            }
            return coube;
        };
        if matches!(grupo, "corpo" | "cabeca" | "maos" | "pernas" | "pes" | "costas" | "escudo") || matches!(nome, "couro" | "tecido" | "pena" | "livro" | "bau" | "osso" | "ovo") {
            return self.por(t.roupa, true) | self.por(t.detalhe, false);
        }
        let j = jeito::do_tema(t.nomes).filter(|j| jeito::cabe(nome, *j) && jeito::juntar(nome, &mut self.jeitos, *j));
        let tom = if j.is_some() { jeito::cor_do_tema(t) } else { t.magia };
        let pos = self.por(tom, !matches!(nome, "flecha" | "pergaminho" | "carta")) || j.is_some();
        if pos {
            self.rastro = t.rastro;
            self.parte = j.map(|_| Parte::Tema(tom));
        }
        pos
    }
    /// O que vai à mão, com os papéis de cor de quem segura.
    pub(crate) fn na_mao(&self, esquerda: bool) -> MaoDita {
        let [p, s] = if !esquerda { crate::armas::papeis(self.nome) } else if matches!(self.nome, "chama" | "frasco") { ["magia"; 2] } else { ["escudo", "aro"] };
        MaoDita {
            leva: Empunhado::com(self.nome, self.jeitos.clone()),
            cores: [(p, &self.cor), (s, &self.detalhe), ("cabo", &self.cabo), ("enfeite", &self.enfeite)].into_iter().filter(|c| !c.1.is_empty()).map(|c| (c.0, c.1.clone())).collect(),
            rastro: if matches!(self.nome, "cajado" | "varinha" | "cetro") { "" } else { self.rastro },
            sobrou: self.sobrou.clone(),
        }
    }
    /// Esta cor é da parte principal? Metal não pinta o cristal do cajado, e madeira não pinta o cano da pistola.
    fn primeiro(&self, cor: &str, material: bool) -> bool {
        let pau = matches!(cor, "madeira" | "marrom" | "marrom_escuro" | "osso" | "couro");
        match self.nome {
            "pistola" | "mosquete" | "fuzil" => !pau,
            "besta" => !material || pau,
            n => !(material && MATERIAL_DEPOIS.split(' ').any(|x| x == n)),
        }
    }
    /// Põe a cor na parte de que a frase fala ou, sem isso, no primeiro lugar livre: a principal antes, ou o detalhe antes.
    fn por(&mut self, c: &str, antes: bool) -> bool {
        let antes = match self.parte.take() {
            // Estas são uma peça só de madeira: o cabo é ela toda. Nas de fogo, é a coronha.
            Some(Parte::Cabo) if matches!(self.nome, "arco" | "clava" | "bengala" | "alaude" | "vara_pesca" | "besta") => true,
            Some(Parte::Cabo) if !matches!(self.nome, "pistola" | "mosquete" | "fuzil") => {
                self.cabo = c.into();
                return true;
            }
            Some(Parte::Enfeite) => {
                self.enfeite = c.into();
                return true;
            }
            Some(Parte::Tema(era)) => {
                // A lâmina é a parte mais quente do fogo: no mesmo tom das chamas ela sumiria nelas.
                let clara = criar::cor(c).map_or(c.to_string(), |c| hex(crate::tinta::clarear(c, 0.22)));
                [&mut self.cor, &mut self.detalhe].into_iter().filter(|x| *x == era).for_each(|x| *x = clara.clone());
                self.enfeite = c.into();
                return true;
            }
            Some(p) => p == Parte::Principal,
            None => antes,
        };
        let (a, b) = if antes { (&mut self.cor, &mut self.detalhe) } else { (&mut self.detalhe, &mut self.cor) };
        let v = if a.is_empty() { a } else { b };
        let livre = v.is_empty();
        if livre {
            *v = c.into();
        }
        livre
    }
}

/// "Anel de ouro", "espada flamejante", "poção grande de vida": acha o item entre as palavras e dá às outras o
/// lugar de cor, material ou tema. Nenhuma palavra é item = None.
pub fn entender_item(n: &str) -> Option<ItemDito> {
    entender(n, &ITENS.map(|i| i.0))
}

/// Uma das mãos como um texto a diz: "machado flamejante de cabo preto", "redondo azul".
#[derive(Clone, Debug)]
pub struct MaoDita {
    pub leva: Empunhado,
    /// Papéis de cor que o texto deu.
    pub cores: Vec<(&'static str, String)>,
    /// O risco que o golpe deixa, quando o tema muda o dele.
    pub rastro: &'static str,
    /// Palavras que não mudaram o desenho.
    pub sobrou: Vec<String>,
}

/// Lê o que vai na mão direita (arma) ou na esquerda (escudo). None: nenhuma palavra é nome do catálogo delas.
pub fn ler_na_mao(t: &str, esquerda: bool) -> Option<MaoDita> {
    let nomes: Vec<&'static str> = if esquerda { crate::armas::ESCUDOS.map(|e| e.0).to_vec() } else { crate::armas::ARMAS.map(|a| a.0).to_vec() };
    entender(t, &nomes).map(|x| x.na_mao(esquerda))
}

fn entender(n: &str, nomes: &[&'static str]) -> Option<ItemDito> {
    let ler = |i: &str| achar_com_cor(i, nomes);
    if let Some((nome, c)) = ler(n) {
        return Some(ItemDito { cor: c.into(), ..ItemDito::chamado(nome, n) });
    }
    let frase = em_ordem(sem_quantia(n).0, &|p| ler(p).is_some());
    let pal: Vec<&str> = frase.split(|c: char| c.is_whitespace() || c == ',').filter(|p| !p.is_empty() && !liga(&limpar(p))).take(8).collect();
    // O maior grupo de palavras que forma um nome; empate fica com o que está no catálogo e com o que vem antes.
    let junta = |g: u32| pal.iter().enumerate().filter(|(i, _)| g >> i & 1 == 1).map(|x| *x.1).collect::<Vec<_>>().join(" ");
    let mut grupos: Vec<u32> = (1..1u32 << pal.len()).collect();
    grupos.sort_by_key(|&g| (std::cmp::Reverse(g.count_ones()), !nomes.contains(&limpar(&junta(g)).as_str()), g.trailing_zeros(), g));
    let (g, (nome, tinge)) = grupos.into_iter().find_map(|g| ler(&junta(g)).map(|x| (g, x)))?;
    let mut d = ItemDito { cor: tinge.into(), ..ItemDito::chamado(nome, &junta(g)) };
    // "Duas espadas": a quantia de uma arma que se usa aos pares é o par.
    if n.split_whitespace().next().is_some_and(|p| jeito::jeito(p) == Some(Jeito::Par)) {
        jeito::juntar(nome, &mut d.jeitos, Jeito::Par);
    }
    // "Azul escuro" é uma cor só: palavras vizinhas valem juntas antes de valer sozinhas.
    let livre = |i: usize| i < pal.len() && g >> i & 1 == 0;
    let mut i = 0;
    while i < pal.len() {
        let n = (1..=3).rev().find(|&n| (i..i + n).all(livre) && d.recebe(&pal[i..i + n].join(" ")));
        if n.is_none() && livre(i) {
            d.sobrou.push(pal[i].to_string());
        }
        i += n.unwrap_or(1);
    }
    Some(d)
}

/// Catálogo ou descrição: monta as formas e diz como olhar.
fn seguir(b: &mut Bancada, p: &Pedir) -> Res<Feitio> {
    match p {
        Pedir::Nome(i) => {
            let (n, c, d) = i.partes();
            // "rubi" já diz a cor. A escrita depois dos dois-pontos vale mais que a da frase.
            let x = entender_item(&n).ok_or_else(|| desconhecido(&n))?;
            b.cabo(x.nome, if x.cabo.is_empty() { None } else { Some(criar::cor(&x.cabo)?) });
            if !x.enfeite.is_empty() {
                b.a.cores.insert("enfeite".into(), criar::cor(&x.enfeite)?);
            }
            let (c, d) = (if c.is_empty() { x.cor } else { c }, if d.is_empty() { x.detalhe } else { d });
            let e_arma = crate::armas::ARMAS.iter().any(|a| a.0 == x.nome);
            let d = if d.is_empty() && e_arma && !c.is_empty() { crate::armas::realce(x.nome, criar::cor(&c)?, criar::cor("ouro")?).unwrap_or("").to_string() } else { d };
            jeito::com_jeito(b, x.nome, &c, &d, &x.jeitos)
        }
        Pedir::Descrito(d) => {
            let em = |e: String| format!("item '{}': {e}", d.nome);
            formar(b, d)?;
            let mut chave = d.chave.clone();
            if chave.is_empty() {
                b.a.formas.iter().for_each(|f| if !chave.contains(&f.nome) { chave.push(f.nome.clone()) });
            } else if let Some(k) = chave.iter().find(|k| !b.a.formas.iter().any(|f| f.nome.starts_with(k.as_str()))) {
                return Err(em(format!("chave '{k}' não é nome de nenhuma forma")));
            }
            Ok(Feitio { olhar: d.olhar, chave, furo: d.furo })
        }
    }
}

/// Faz na bancada o que a descrição diz.
pub(crate) fn formar(b: &mut Bancada, d: &ItemDescrito) -> Res<()> {
    if d.formas.is_empty() {
        return Err(format!("item '{}': falta 'formas'", d.nome));
    }
    d.formas.iter().try_for_each(|p| fazer(b, p)).map_err(|e| format!("item '{}': {e}", d.nome))
}

/// Um item do catálogo escrito em formas: ponto de partida para o que o catálogo não tem.
pub fn descrever(i: &Item, tamanho: usize) -> Res<ItemDescrito> {
    let m = montar(&Pedir::Nome(i.clone()), tamanho as f32 - 2.0)?;
    let formas = escrever(m.feito, &m.formas);
    let (n, c, _) = i.partes();
    let na_mao = entender_item(&n).and_then(|x| crate::armas::na_mao_de(x.nome, if c.is_empty() { &x.cor } else { &c }, &x.jeitos));
    Ok(ItemDescrito { nome: m.nome, olhar: m.feitio.olhar, chave: m.feitio.chave, furo: m.feitio.furo, formas, na_mao })
}

const PARADO: Pose = [Osso { a: Vec3::ZERO, b: Vec3::Y, r: Quat::IDENTITY }; BONES];

/// Um item montado na escala final, à espera da paleta comum.
struct Montado {
    nome: String,
    feito: Vec<(Passo, Option<usize>)>,
    formas: Vec<Forma>,
    rampas: Vec<(String, Rgb, f32)>,
    grades: Vec<Grade>,
    riscos: Vec<Risco>,
    brilhos: Vec<Brilho>,
    feitio: Feitio,
}

fn camera(o: P3, giro: f32) -> Mat3 {
    Mat3::from_rotation_z(o[2].to_radians()) * Mat3::from_rotation_x(o[0].to_radians()) * Mat3::from_rotation_y((o[1] + giro).to_radians())
}

fn caixa_de(g: &[Grade], cam: Mat3) -> (Vec3, Vec3) {
    g.iter().flat_map(|g| &g.p).map(|&p| cam * p).fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, b), p| (a.min(p), b.max(p)))
}

/// Monta o item para caber em `lado` px.
fn montar(p: &Pedir, lado: f32) -> Res<Montado> {
    let nome = match p { Pedir::Nome(i) => limpar(&i.partes().0), Pedir::Descrito(d) => d.nome.clone() };
    let mut u = lado;
    let mut volta = 0;
    loop {
        let mut b = Bancada::novo(u)?;
        let feitio = seguir(&mut b, p)?;
        let m = Modelo { nome: nome.clone(), perna: u.max(6.0), corpo: Corpo::default(), paleta: json!({"colors": []}), contorno: String::new(), formas: vec![], cabeca_3d: None, cabeca_pintada: None, vivos: vec![], segura_l: None, segura_r: None, sombra: 0, conjura_l: false, preenche: None, sombra_propria: None, rastro: String::new(), golpes: vec![] };
        let quieto = Clip { name: "idle".into(), looped: false, frames: vec![Default::default()], events: vec![], speed: 0.0, source: String::new() };
        let grades = malha::montar(&b.a.formas, &m, &[PARADO], &quieto).pop().unwrap_or_default();
        let (lo, hi) = caixa_de(&grades, camera(feitio.olhar, 0.0));
        let mede = (hi.x - lo.x).max(hi.y - lo.y);
        if volta == 4 || (mede - lado).abs() < 0.15 {
            return Ok(Montado { nome, feito: b.feito, formas: b.a.formas, rampas: b.a.rampas, grades, riscos: b.riscos, brilhos: b.brilhos, feitio });
        }
        // Peças com espessura mínima não crescem na mesma proporção: aproxima em algumas voltas.
        u *= lado / mede.max(0.1);
        volta += 1;
    }
}

/// Desenha um montado visto com `giro` graus a mais.
fn desenhar(m: &Montado, giro: f32, o: &ItemOpt, pal: &Palette) -> (Sprite, Vec<u16>) {
    let cam = camera(m.feitio.olhar, giro);
    let (lo, hi) = caixa_de(&m.grades, cam);
    let t = o.tamanho;
    // Item simétrico fica com o eixo no meio do ícone; os outros, centrados pela caixa.
    let meio = |a: f32, b: f32| { let c = (a + b) * 0.5; if c.abs() < 0.6 { 0.0 } else { c } };
    let tela = pintar::Tela { w: t, h: t, ox: t as f32 * 0.5 - meio(lo.x, hi.x), oy: t as f32 * 0.5 + (lo.y + hi.y) * 0.5 };
    let opt = VolOpt { luz: o.luz, pitch: 0.0, sombra: 0.45, preenche: 0.16, traco: Traco { borda: false, degrau: 1.6, limpa: t >= 24 } };
    let mut q = pintar::quadro(&m.formas, &m.grades.iter().collect::<Vec<_>>(), cam, &tela, pal, &opt, &[], None, None);
    riscar(m, &mut q, cam, &tela, pal);
    // Contorno de 1 px por fora, na cor mais escura do material que ele cerca.
    let mut s = q.sprite.clone();
    for y in 0..t as i32 {
        for x in 0..t as i32 {
            if q.sprite.opaque(x, y) {
                continue;
            }
            let c = N4.iter().filter(|&&(a, b)| q.sprite.opaque(x + a, y + b)).filter_map(|&(a, b)| {
                let f = q.dono[(y + b) as usize * t + (x + a) as usize];
                let r = &pal.ramps.iter().find(|r| f != VAZIO && r.name == m.formas[f as usize].rampa)?.idx;
                r.first().copied()
            });
            if let Some(c) = c.min_by(|a, b| pal.luma(*a).total_cmp(&pal.luma(*b))) {
                s.set(x, y, c);
            }
        }
    }
    (s, q.dono)
}

/// Riscos e brilhos, já na grade final: detalhe de 1 px que o voto por célula apagaria.
fn riscar(m: &Montado, q: &mut Quadro, cam: Mat3, tela: &pintar::Tela, pal: &Palette) {
    let t = tela.w as i32;
    // À vista: dentro do desenho e não atrás dele.
    let ve = |q: &Quadro, x: i32, y: i32, z: f32| -> Option<usize> {
        let i = (y * t + x) as usize;
        (x >= 0 && y >= 0 && x < t && y < t && q.sprite.px[i] != 0 && q.dono[i] != VAZIO && z > q.z[i] - 2.5).then_some(i)
    };
    for r in m.riscos.iter().filter(|r| r.min <= tela.w) {
        let l: Vec<Vec3> = r.p.iter().map(|&p| { let c = cam * p; Vec3::new(c.x + tela.ox, tela.oy - c.y, c.z) }).collect();
        let mut feito: Vec<usize> = vec![];
        for w in if l.len() == 1 { vec![[l[0], l[0]]] } else { l.windows(2).map(|w| [w[0], w[1]]).collect::<Vec<_>>() } {
            let n = (w[1] - w[0]).truncate().abs().max_element().ceil().max(1.0) as i32;
            for k in 0..=n {
                let p = w[0].lerp(w[1], k as f32 / n as f32);
                let Some(i) = ve(q, p.x.floor() as i32, p.y.floor() as i32, p.z).filter(|i| !feito.contains(i)) else { continue };
                feito.push(i);
                let f = &m.formas[q.dono[i] as usize];
                // O pixel pode ser da orla, que é de outra rampa.
                let rampa = [Some(&f.rampa), f.orla.as_ref().map(|o| &o.0)].into_iter().flatten().filter_map(|n| pal.ramps.iter().position(|r| &r.name == n)).find(|&k| pal.ramps[k].idx.contains(&q.sprite.px[i]));
                q.sprite.px[i] = pal.shift(q.sprite.px[i], rampa, r.passo);
            }
        }
    }
    let branco = pal.nearest([246, 250, 255]);
    for b in &m.brilhos {
        let c = cam * b.c;
        let (cx, cy) = (c.x + tela.ox, tela.oy - c.y);
        // Nunca menos que um pixel, nem brilho que vire mancha em ícone pequeno.
        let (s, k) = b.gira.to_radians().sin_cos();
        let alcance = b.r[0].max(b.r[1]).ceil() as i32 + 1;
        let mut algum = false;
        for y in cy.floor() as i32 - alcance..=cy.floor() as i32 + alcance {
            for x in cx.floor() as i32 - alcance..=cx.floor() as i32 + alcance {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let (u, v) = (dx * k - dy * s, dx * s + dy * k);
                if (u / b.r[0].max(0.3)).powi(2) + (v / b.r[1].max(0.3)).powi(2) <= 1.0 {
                    if let Some(i) = ve(q, x, y, c.z) {
                        q.sprite.px[i] = branco;
                        algum = true;
                    }
                }
            }
        }
        if let (false, Some(i)) = (algum, ve(q, cx.floor() as i32, cy.floor() as i32, c.z)) {
            q.sprite.px[i] = branco;
        }
    }
}

/// O que não se lê neste tamanho.
fn conferir(m: &Montado, s: &Sprite, dono: &[u16], pal: &Palette) -> Vec<String> {
    let mut o = vec![];
    let area = s.count_opaque();
    for k in &m.feitio.chave {
        let meus: Vec<usize> = (0..dono.len()).filter(|&i| dono[i] != VAZIO && m.formas[dono[i] as usize].nome.starts_with(k.as_str())).collect();
        let min = (area as f32 * 0.012).max(4.0).ceil() as usize;
        if meus.len() < min {
            o.push(format!("'{k}' tem {} px e precisa de {min}", meus.len()));
            continue;
        }
        // Parte quase toda no tom do contorno: a silhueta está lá, mas não se vê de que é feita.
        // Vão (tom negativo: boca do capuz, olho da caveira) é escuro de propósito.
        let escuro = meus.iter().filter(|&&i| m.formas[dono[i] as usize].tom > -0.05).filter(|&&i| pal.ramp(&m.formas[dono[i] as usize].rampa).is_some_and(|r| r.idx[0] == s.px[i])).count();
        if escuro * 10 >= meus.len() * 7 {
            o.push(format!("'{k}' é uma mancha escura: {escuro} de {} px no tom do contorno", meus.len()));
        }
    }
    if m.feitio.furo && furo(s) == 0 {
        o.push("o furo fechou".into());
    }
    if s.bbox().is_none_or(|b: Rect| b.w().max(b.h()) + 3 < s.w as i32) {
        o.push("sobra espaço em volta".into());
    }
    o
}

/// Pixels vazios sem saída para fora.
fn furo(s: &Sprite) -> usize {
    let (w, h) = (s.w as i32, s.h as i32);
    let mut fora = vec![false; s.px.len()];
    let mut fila: Vec<(i32, i32)> = (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)])).collect();
    while let Some((x, y)) = fila.pop() {
        if x < 0 || y < 0 || x >= w || y >= h || s.opaque(x, y) || fora[(y * w + x) as usize] {
            continue;
        }
        fora[(y * w + x) as usize] = true;
        fila.extend(N4.iter().map(|&(a, b)| (x + a, y + b)));
    }
    s.px.iter().zip(&fora).filter(|(&p, &f)| p == 0 && !f).count()
}

/// Tamanhos comuns de ícone, para sugerir o menor que serve.
const TAMANHOS: [usize; 7] = [16, 20, 24, 32, 40, 48, 64];

/// Desenha a coleção toda com uma paleta só.
pub fn itens(l: &[Pedir], o: &ItemOpt) -> Res<(Vec<Icone>, Palette)> {
    if !(12..=256).contains(&o.tamanho) {
        return Err("tamanho: use de 12 a 256 px".into());
    }
    if l.is_empty() {
        return Err("diga ao menos um item".into());
    }
    let monta = |p: &Pedir, t: usize| montar(p, t as f32 - 2.0);
    let mut feitos: Vec<Montado> = l.par_iter().map(|p| monta(p, o.tamanho)).collect::<Res<Vec<_>>>()?;
    let tons = if o.tamanho < 24 { 4 } else { 5 };
    let pal = unir(&mut feitos, tons)?;
    let l = feitos
        .par_iter()
        .zip(l)
        .map(|(m, p)| {
            let (sprite, dono) = desenhar(m, 0.0, o, &pal);
            let defeitos = conferir(m, &sprite, &dono, &pal);
            // Um tamanho maior resolve? Procura o menor da lista.
            let serve = if defeitos.is_empty() { None } else {
                TAMANHOS.iter().copied().filter(|&t| t > o.tamanho).find(|&t| {
                    let Ok(m) = monta(p, t) else { return false };
                    let mut um = vec![m];
                    let Ok(pal) = unir(&mut um, 5) else { return false };
                    let (s, d) = desenhar(&um[0], 0.0, &ItemOpt { tamanho: t, ..*o }, &pal);
                    conferir(&um[0], &s, &d, &pal).is_empty()
                })
            };
            let giro = (0..o.giro).map(|k| desenhar(m, k as f32 * 360.0 / o.giro as f32, o, &pal).0).collect();
            Icone { nome: m.nome.clone(), sprite, giro, defeitos, serve }
        })
        .collect();
    Ok((l, pal))
}

/// Paleta comum: a mesma cor tem a mesma rampa em todos os itens.
fn unir(l: &mut [Montado], tons: usize) -> Res<Palette> {
    let mut todas: Vec<(String, Rgb, f32)> = vec![];
    for m in l.iter_mut() {
        let mut troca: BTreeMap<String, String> = BTreeMap::new();
        for r in &m.rampas {
            if !m.formas.iter().any(|f| f.rampa == r.0 || f.orla.as_ref().is_some_and(|o| o.0 == r.0)) {
                continue;
            }
            let k = todas.iter().position(|t| t.1 == r.1 && (t.2 > 0.0) == (r.2 > 0.0)).unwrap_or_else(|| {
                let mut n = r.0.clone();
                let mut i = 2;
                while todas.iter().any(|t| t.0 == n) {
                    n = format!("{}_{i}", r.0);
                    i += 1;
                }
                todas.push((n, r.1, r.2));
                todas.len() - 1
            });
            troca.insert(r.0.clone(), todas[k].0.clone());
        }
        for f in &mut m.formas {
            if let Some(n) = troca.get(&f.rampa) {
                f.rampa = n.clone();
            }
            if let Some(o) = &mut f.orla {
                if let Some(n) = troca.get(&o.0) {
                    o.0 = n.clone();
                }
            }
        }
    }
    // Dos neutros para os vivos, em ordem fixa: a paleta não depende da ordem dos itens, e aço e pedra ficam com
    // o próprio contorno em vez de herdar o de um verde.
    todas.sort_by(|a, b| oklch(a.1)[1].total_cmp(&oklch(b.1)[1]).then(a.1.cmp(&b.1)));
    // Muitos materiais na mesma folha: tons parecidos se juntam até caber na conta de uma coleção.
    let mut junta = 0.022;
    let (colors, ramps) = loop {
        let (c, r) = paleta(&todas, tons, junta, 3.0);
        if c.len() < CORES_NA_FOLHA || junta > 0.075 {
            break (c, r);
        }
        junta *= 1.15;
    };
    let mut pal = Palette::from_json(&json!({"colors": colors, "ramps": ramps}))?;
    if l.iter().any(|m| !m.brilhos.is_empty()) {
        pal.ensure([246, 250, 255], 0.03);
    }
    Ok(pal.com_trama(l.iter().flat_map(|m| crate::modelo::com_trama(&m.formas))))
}

/// Uma folha de ícones com mais cores que isto deixa de parecer uma coleção (e o lint reprova).
const CORES_NA_FOLHA: usize = 48;

#[cfg(test)]
mod testes {
    use super::*;
    use crate::armas::{self, ARMAS};
    use crate::frase::ler_frase;

    /// Cor de cada forma da arma: no ícone e na mão.
    fn no_icone(t: &str) -> BTreeMap<String, Rgb> {
        let m = montar(&Pedir::Nome(Item::Nome(t.into())), 46.0).unwrap();
        m.formas.iter().map(|f| (f.nome.clone(), m.rampas.iter().find(|r| r.0 == f.rampa).unwrap().1)).collect()
    }
    fn na_mao(t: &str) -> (BTreeMap<String, Rgb>, Vec<String>) {
        let f = ler_frase(&format!("homem com {t}"));
        (armas::pintada(&f.pedido).into_iter().collect(), f.sobrou)
    }

    #[test]
    fn a_palavra_pinta_igual_o_icone_e_a_mao() {
        // Toda cor, todo material e todo tema, em toda arma: o que a palavra muda no ícone ela muda na mão.
        let mut palavras: Vec<String> = criar::CORES.iter().map(|c| c.0.replace('_', " ")).chain(MATERIAIS.iter().map(|m| m.0.split(' ').next().unwrap().to_string())).collect();
        palavras.extend(crate::oficios::TEMAS.iter().map(|t| t.nomes.split(' ').next().unwrap().to_string()));
        let mut ruins: Vec<String> = ARMAS.par_iter().skip(1).filter(|a| a.0 != "adagas").flat_map_iter(|(arma, _, _)| {
            let mut ruins = vec![];
            let nome = arma.replace('_', " ");
            let (i0, m0) = (no_icone(&nome), na_mao(&nome).0);
            for x in palavras.iter().map(|p| format!("de {p}")).chain(["de cabo preto".into(), "com cabo de osso e lâmina azul".into(), "vermelha com guarda de prata".into(), "preta e dourada".into()]) {
                let frase = format!("{nome} {x}");
                let d = entender_item(&frase).unwrap();
                let (i, (m, sobrou)) = (no_icone(&frase), na_mao(&frase));
                if d.sobrou.is_empty() != sobrou.is_empty() {
                    ruins.push(format!("{frase}: o ícone deixou {:?} e a mão {:?}", d.sobrou, sobrou));
                    continue;
                }
                for (k, c) in &m {
                    let Some(ci) = i.get(k) else { continue };
                    if (i0.get(k) != Some(ci) || m0.get(k) != Some(c)) && ci != c {
                        ruins.push(format!("{frase}: {k} é {} no ícone e {} na mão", hex_(*ci), hex_(*c)));
                    }
                }
            }
            ruins
        }).collect();
        ruins.truncate(40);
        assert!(ruins.is_empty(), "{} diferenças:\n{}", ruins.len(), ruins.join("\n"));
    }

    /// Adjetivo que a arma aceita muda o desenho dela no ícone e na mão, e o ícone continua aprovado.
    #[test]
    fn o_adjetivo_muda_o_icone_e_a_mao() {
        let faz = |t: &str| { let (mut l, pal) = itens(&[Pedir::Nome(Item::Nome(t.into()))], &ItemOpt { tamanho: 32, ..Default::default() }).unwrap(); let i = l.remove(0); (i.sprite.px.iter().map(|p| if *p == 0 { [0; 3] } else { pal.rgb(*p) }).collect::<Vec<Rgb>>(), i.defeitos) };
        let mao = |t: &str| { let f = ler_frase(&format!("homem com {t}")); (f.sobrou, crate::criar(&f.pedido).unwrap_or_else(|e| panic!("{t}: {e}")).modelo.formas) };
        let casos: Vec<(&str, &str)> = ARMAS.iter().skip(1).flat_map(|a| jeito::adjetivos(a.0).into_iter().map(move |j| (a.0, j))).collect();
        let ruins: Vec<String> = casos.par_iter().flat_map_iter(|(a, j)| {
            let (j, nome) = (jeito::jeito(j.trim_start_matches("em ")).unwrap(), a.replace('_', " "));
            let t = if j == Jeito::Par { format!("duas {}s", nome.trim_end_matches('s')) } else { format!("{nome} {}", jeito::nome(j)) };
            let (i, (sobrou, m)) = (faz(&t), mao(&t));
            let mut ruins: Vec<String> = i.1.iter().map(|d| format!("{t}: {d}")).collect();
            if !sobrou.is_empty() || !entender_item(&t).unwrap().sobrou.is_empty() {
                ruins.push(format!("{t}: a mão deixou {sobrou:?}"));
            }
            if jeito::cabe(a, j) && !(*a == "adagas" && j == Jeito::Par) {
                if i.0 == faz(&nome).0 {
                    ruins.push(format!("{t}: o ícone é o mesmo"));
                }
                if serde_json::to_string(&m).unwrap() == serde_json::to_string(&mao(&nome).1).unwrap() {
                    ruins.push(format!("{t}: na mão é a mesma"));
                }
            }
            ruins
        }).collect();
        assert!(casos.len() > 300 && ruins.is_empty(), "{} de {}:\n{}", ruins.len(), casos.len(), ruins.join("\n"));
    }
    fn hex_(c: Rgb) -> String {
        criar::nome_da_cor(c)
    }
}
