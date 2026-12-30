//! Cabeça 3D criada por descrição: raça, olhos, orelhas, cabelo e barba. A forma do rosto vem de uma
//! cabeça de verdade (raio da pele medido em cada altura e ângulo) e se deforma para cada raça. O
//! desenho é feito pelo mesmo pintor dos modelos prontos (`rosto`): o rosto é igual nas 8 direções.
//!
//! Unidade: meia largura do rosto. A linha dos olhos é y = 0; x = esquerda do personagem; z = frente.

use crate::achar::{Classe, Cores, Marcos, Traco};
use crate::malha::Cor;
use crate::modelo::{v3, Forma};
use crate::racas::{self, Focinho};
use crate::rosto::{Estilo, FocinhoPx, Pedaco};
use glam::{Mat3, Vec3};
use pf_core::color::{oklch, oklch_to_rgb, parse_hex, Rgb};
use pf_core::Res;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Ângulos da tabela, em graus a partir da frente. Os dois lados são iguais.
const ANGULOS: [f32; 21] = [0.0, 3.0, 6.0, 10.0, 15.0, 20.0, 26.0, 33.0, 40.0, 48.0, 56.0, 65.0, 75.0, 85.0, 95.0, 105.0, 120.0, 135.0, 150.0, 165.0, 180.0];
/// Raio da pele em centésimos, de y = -1,1 a y = +1,7 de 0,1 em 0,1, medido na cabeça do modelo
/// Base_Female (CC0; veja assets/LICENCAS.md).
const RAIOS: [[u8; 21]; 29] = [
    [113, 111, 108, 98, 89, 80, 69, 57, 44, 44, 43, 43, 43, 43, 42, 42, 41, 41, 43, 45, 46], // -1.1
    [116, 116, 114, 111, 106, 99, 51, 48, 46, 45, 43, 42, 41, 41, 41, 41, 41, 42, 44, 46, 48], // -1.0
    [121, 121, 119, 116, 113, 109, 104, 95, 82, 52, 50, 47, 45, 44, 44, 45, 43, 48, 46, 48, 52], // -0.9
    [127, 126, 125, 121, 118, 115, 112, 107, 99, 89, 78, 55, 52, 50, 48, 49, 48, 50, 48, 49, 57], // -0.8
    [135, 133, 129, 126, 122, 120, 118, 115, 110, 102, 93, 84, 68, 56, 53, 53, 52, 54, 55, 58, 61], // -0.7
    [137, 134, 131, 128, 126, 124, 123, 121, 116, 109, 102, 93, 86, 74, 65, 62, 65, 66, 66, 68, 73], // -0.6
    [142, 136, 131, 129, 127, 127, 125, 124, 122, 115, 107, 99, 92, 87, 78, 76, 76, 76, 77, 79, 85], // -0.5
    [145, 135, 131, 128, 127, 126, 126, 125, 123, 118, 110, 103, 97, 97, 92, 86, 85, 85, 87, 89, 95], // -0.4
    [132, 129, 127, 125, 125, 125, 125, 125, 123, 120, 113, 106, 100, 98, 96, 93, 93, 92, 94, 97, 103], // -0.3
    [125, 124, 123, 122, 121, 120, 121, 122, 123, 121, 117, 109, 104, 101, 100, 98, 99, 100, 102, 105, 112], // -0.2
    [123, 122, 120, 119, 115, 113, 115, 118, 120, 123, 120, 113, 107, 104, 104, 103, 105, 107, 108, 112, 118], // -0.1
    [123, 121, 120, 118, 115, 116, 118, 120, 122, 124, 122, 115, 110, 107, 106, 106, 109, 111, 113, 116, 123], // +0.0
    [123, 122, 121, 119, 117, 118, 119, 121, 122, 126, 124, 117, 112, 109, 110, 110, 113, 114, 117, 121, 127], // +0.1
    [125, 123, 123, 122, 121, 120, 121, 123, 125, 128, 125, 119, 114, 111, 112, 113, 117, 118, 121, 125, 132], // +0.2
    [127, 126, 125, 125, 123, 123, 124, 126, 128, 129, 126, 121, 116, 113, 113, 114, 119, 120, 124, 129, 135], // +0.3
    [129, 128, 127, 127, 126, 126, 127, 129, 130, 131, 127, 122, 117, 115, 115, 116, 121, 122, 126, 130, 136], // +0.4
    [132, 130, 130, 129, 128, 128, 128, 130, 132, 132, 129, 123, 119, 116, 116, 118, 123, 124, 128, 132, 138], // +0.5
    [133, 132, 131, 130, 129, 129, 129, 132, 133, 133, 130, 124, 120, 117, 117, 118, 124, 126, 129, 134, 139], // +0.6
    [134, 132, 131, 130, 130, 129, 130, 131, 132, 133, 131, 125, 121, 118, 117, 119, 124, 126, 130, 134, 139], // +0.7
    [134, 133, 132, 131, 130, 130, 131, 130, 131, 131, 130, 125, 121, 119, 117, 119, 125, 127, 130, 134, 138], // +0.8
    [133, 132, 131, 130, 129, 129, 129, 129, 130, 130, 128, 124, 120, 118, 117, 119, 125, 127, 130, 133, 136], // +0.9
    [131, 130, 129, 128, 128, 127, 128, 127, 128, 127, 125, 122, 119, 117, 116, 118, 123, 126, 130, 132, 135], // +1.0
    [129, 128, 127, 126, 125, 125, 126, 124, 125, 124, 121, 119, 117, 115, 115, 117, 122, 124, 127, 129, 131], // +1.1
    [125, 124, 123, 122, 121, 120, 120, 120, 121, 121, 118, 114, 112, 111, 111, 114, 121, 122, 124, 126, 128], // +1.2
    [119, 118, 117, 116, 116, 115, 115, 115, 114, 115, 115, 110, 107, 106, 106, 109, 116, 119, 121, 122, 125], // +1.3
    [113, 112, 111, 110, 110, 109, 108, 109, 108, 109, 108, 105, 102, 101, 101, 104, 111, 114, 114, 116, 118], // +1.4
    [104, 103, 102, 101, 101, 101, 100, 102, 103, 101, 99, 97, 95, 96, 96, 99, 106, 107, 107, 108, 110], // +1.5
    [94, 93, 92, 92, 92, 92, 92, 92, 93, 91, 89, 86, 85, 84, 85, 89, 94, 97, 100, 101, 102], // +1.6
    [82, 81, 80, 79, 78, 79, 79, 79, 79, 79, 78, 76, 74, 73, 74, 77, 81, 85, 85, 88, 91], // +1.7
];
/// Alto do crânio e ponta do queixo na tabela.
const TOPO: f32 = 1.95;
const QUEIXO: f32 = -1.17;
/// Centro de onde o cabelo é medido.
const MEIO: Vec3 = Vec3::new(0.0, 0.55, 0.0);

/// Cabeça do personagem, por descrição. Campo vazio ou ausente vale o da raça.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Cabeca3D {
    /// Altura em px, do queixo ao alto do crânio, sem o cabelo. 0 = `corpo.cabeca` x `perna`.
    pub altura: f32,
    /// Pescoço à mostra, em px: do começo do osso `head` até o queixo.
    pub pescoco: Option<f32>,
    /// Um dos nomes de `racas`: humano, elfa, anao, lobisomem, esqueleto...
    pub raca: String,
    /// Rampa da pele, do escuro ao claro; a penúltima cor é a da pele na luz.
    pub pele: String,
    /// Rampa do focinho e do lado de dentro da orelha; vazio = a da pele.
    pub claro: String,
    pub olhos: Olhos,
    /// humana | elfo | goblin | pontuda | felina | lobo | raposa | urso | rato | coelho | porco | touro | nenhuma
    pub orelhas: String,
    pub cabelo: Cabelo,
    pub barba: Barba,
    /// neutra | sorriso | seria | aberta | presas | caninos | dentes | grade | nenhuma
    pub boca: String,
    /// neutra | brava | triste | alta | grossa | nenhuma
    pub sobrancelha: String,
    /// Bochecha corada.
    pub rubor: Option<bool>,
    /// Formas da cabeça, em vezes o normal (1).
    pub nariz: Option<f32>,
    /// Comprimento do focinho de quem o tem.
    pub focinho: Option<f32>,
    pub queixo: Option<f32>,
    pub mandibula: Option<f32>,
    pub cranio: Option<f32>,
    pub largura: Option<f32>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Olhos {
    /// Cor da íris (#rrggbb).
    pub cor: String,
    /// iris | ponto (escuro, de uma cor só) | brilho (aceso, de uma cor só) | caveira (órbita vazia com um ponto aceso)
    pub tipo: String,
    /// Em vezes o normal.
    pub tamanho: Option<f32>,
    pub afasta: Option<f32>,
    pub cilio: String,
    pub branco: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Cabelo {
    /// careca | raspado | curto | medio | longo | rabo | coque | trancas | moicano | espetado | afro | juba
    pub estilo: String,
    pub rampa: String,
    /// nenhuma | reta | lateral | dividida | cobre_olho
    pub franja: String,
    /// Mechas soltas na frente das orelhas.
    pub mechas: Option<bool>,
    /// Em vezes o normal do estilo.
    pub comprimento: Option<f32>,
    pub volume: Option<f32>,
    /// Rampa da fita ou do anel que prende rabo, coque e tranças.
    pub prende: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Barba {
    /// nenhuma | curta | bigode | cavanhaque | cheia | longa | trancada
    pub estilo: String,
    pub rampa: String,
    pub comprimento: Option<f32>,
}

const ORELHAS: [&str; 13] = ["humana", "elfo", "goblin", "pontuda", "felina", "lobo", "raposa", "urso", "rato", "coelho", "porco", "touro", "nenhuma"];
const CABELOS: [&str; 12] = ["careca", "raspado", "curto", "medio", "longo", "rabo", "coque", "trancas", "moicano", "espetado", "afro", "juba"];
const FRANJAS: [&str; 5] = ["nenhuma", "reta", "lateral", "dividida", "cobre_olho"];
const BARBAS: [&str; 7] = ["nenhuma", "curta", "bigode", "cavanhaque", "cheia", "longa", "trancada"];
const BOCAS: [&str; 9] = ["neutra", "sorriso", "seria", "aberta", "presas", "caninos", "dentes", "grade", "nenhuma"];
const CENHOS: [&str; 6] = ["neutra", "brava", "triste", "alta", "grossa", "nenhuma"];
const OLHOS: [&str; 4] = ["iris", "ponto", "brilho", "caveira"];

/// O que cada campo de `cabeca_3d` aceita.
pub fn opcoes() -> serde_json::Value {
    serde_json::json!({
        "raca": racas::nomes_das_racas(), "orelhas": ORELHAS, "boca": BOCAS, "sobrancelha": CENHOS, "rubor": "true ou false",
        "olhos": {"cor": "#rrggbb", "tipo": OLHOS, "tamanho": "0.5 a 1.6", "afasta": "0.7 a 1.3", "cilio": "#rrggbb", "branco": "#rrggbb"},
        "cabelo": {"estilo": CABELOS, "franja": FRANJAS, "mechas": "true = mechas soltas na frente das orelhas", "comprimento": "0.2 a 3", "volume": "0.4 a 2.5"},
        "barba": {"estilo": BARBAS, "comprimento": "0.3 a 3"},
        "nariz": "0 a 6", "focinho": "0.4 a 1.8, em quem tem focinho", "queixo": "0.6 a 1.8", "mandibula": "0.6 a 1.8", "cranio": "0.5 a 1.5", "largura": "0.6 a 1.6",
    })
}

/// Tudo decidido, sem campo vazio.
#[derive(Clone, Debug)]
struct Traje {
    nariz: f32,
    queixo: f32,
    mandibula: f32,
    cranio: f32,
    largura: f32,
    olho: f32,
    afasta: f32,
    tipo: String,
    cor: Rgb,
    branco: Option<Rgb>,
    cilio: Option<Rgb>,
    orelhas: String,
    boca: String,
    cenho: String,
    rubor: bool,
    focinho: Option<Focinho>,
    pelagem: &'static str,
    enfaixada: bool,
    /// 0 = crânio; 1 = caixa de cantos redondos: robô e golem.
    bloco: f32,
}

fn ou(a: &str, b: &str) -> String {
    if a.is_empty() { b.into() } else { a.into() }
}

fn hex(c: &str, campo: &str) -> Res<Rgb> {
    parse_hex(c).ok_or_else(|| format!("cabeca_3d.{campo}: '{c}' não é cor #rrggbb"))
}

impl Cabeca3D {
    fn traje(&self) -> Res<Traje> {
        let r = racas::raca(&self.raca).ok_or_else(|| format!("cabeca_3d.raca: '{}' desconhecida; use {}", self.raca, racas::nomes_das_racas().join(", ")))?;
        let c = &r.cara;
        // [nariz, queixo, mandíbula, crânio, largura, olho, afasta]
        let f = c.forma;
        let confere = |campo: &str, v: &str, l: &[&str]| if v.is_empty() || l.contains(&v) { Ok(()) } else { Err(format!("cabeca_3d.{campo}: '{v}' desconhecido; use {}", l.join(", "))) };
        confere("orelhas", &self.orelhas, &ORELHAS)?;
        confere("boca", &self.boca, &BOCAS)?;
        confere("sobrancelha", &self.sobrancelha, &CENHOS)?;
        confere("olhos.tipo", &self.olhos.tipo, &OLHOS)?;
        confere("cabelo.estilo", &self.cabelo.estilo, &CABELOS)?;
        confere("cabelo.franja", &self.cabelo.franja, &FRANJAS)?;
        confere("barba.estilo", &self.barba.estilo, &BARBAS)?;
        let n = |v: Option<f32>, p: f32, lo: f32, hi: f32| v.unwrap_or(p).clamp(lo, hi);
        let op = |c: &str, campo: &str| if c.is_empty() { Ok(None) } else { hex(c, campo).map(Some) };
        // Quem tem olho de bicho nasce com a esclera colorida.
        let branco = op(&self.olhos.branco, "olhos.branco")?.or(c.esclera);
        let focinho = c.focinho.map(|x| Focinho { comp: x.comp * n(self.focinho, 1.0, 0.4, 1.8), ..x });
        Ok(Traje {
            nariz: n(self.nariz, f[0], 0.0, 6.0),
            queixo: n(self.queixo, f[1], 0.6, 1.8),
            mandibula: n(self.mandibula, f[2], 0.6, 1.8),
            cranio: n(self.cranio, f[3], 0.5, 1.5),
            largura: n(self.largura, f[4], 0.6, 1.6),
            olho: n(self.olhos.tamanho, f[5], 0.5, 1.6),
            afasta: n(self.olhos.afasta, f[6], 0.7, 1.3),
            tipo: ou(&self.olhos.tipo, c.tipo),
            cor: hex(&ou(&self.olhos.cor, c.olho), "olhos.cor")?,
            branco,
            cilio: op(&self.olhos.cilio, "olhos.cilio")?,
            orelhas: ou(&self.orelhas, c.orelhas),
            boca: ou(&self.boca, c.boca),
            cenho: ou(&self.sobrancelha, c.cenho),
            rubor: self.rubor.unwrap_or(c.rubor),
            focinho,
            pelagem: r.pelagem,
            enfaixada: r.materia == racas::Materia::Faixas,
            bloco: match r.materia { racas::Materia::Lata => 1.0, racas::Materia::Pedra => 0.75, _ => 0.0 },
        })
    }

    pub fn validar(&self, rampa: &dyn Fn(&str) -> Res<()>) -> Res<()> {
        self.traje()?;
        let e = |c: &'static str| move |m: String| format!("cabeca_3d.{c}: {m}");
        rampa(&ou(&self.pele, "pele")).map_err(e("pele"))?;
        if !self.claro.is_empty() {
            rampa(&self.claro).map_err(e("claro"))?;
        }
        if !matches!(self.cabelo.estilo.as_str(), "" | "careca") {
            rampa(&ou(&self.cabelo.rampa, "cabelo")).map_err(e("cabelo.rampa"))?;
        }
        if !matches!(self.barba.estilo.as_str(), "" | "nenhuma") {
            rampa(&self.rampa_barba()).map_err(e("barba.rampa"))?;
        }
        if !self.cabelo.prende.is_empty() {
            rampa(&self.cabelo.prende).map_err(e("cabelo.prende"))?;
        }
        if self.altura != 0.0 && !(8.0..=400.0).contains(&self.altura) {
            return Err("cabeca_3d.altura: use de 8 a 400 px, ou 0 para seguir o corpo".into());
        }
        Ok(())
    }

    fn rampa_barba(&self) -> String {
        ou(&self.barba.rampa, &ou(&self.cabelo.rampa, "cabelo"))
    }
}

/// Raio da pele no ângulo `an` (graus, com sinal) e altura `y`. `nariz`: quanto ele se projeta.
fn raio(an: f32, y: f32, nariz: f32) -> f32 {
    let a = ((an + 180.0).rem_euclid(360.0) - 180.0).abs();
    let j = ANGULOS.partition_point(|&v| v <= a).clamp(1, 20);
    let ta = (a - ANGULOS[j - 1]) / (ANGULOS[j] - ANGULOS[j - 1]);
    let linha = |i: usize, j: usize| RAIOS[i][j] as f32 * 0.01;
    // Acima da última linha o crânio fecha como uma calota.
    let (yy, fecha) = if y > 1.7 { (1.7, (1.0 - ((y - 1.7) / (TOPO - 1.7)).clamp(0.0, 1.0).powf(1.7)).sqrt()) } else { (y, 1.0) };
    let v = ((yy + 1.1) * 10.0).clamp(0.0, 28.0);
    let i = (v as usize).min(27);
    let ty = v - i as f32;
    let col = |j: usize| linha(i, j) * (1.0 - ty) + linha(i + 1, j) * ty;
    let mut r = col(j - 1) * (1.0 - ta) + col(j) * ta;
    if a < 20.0 && y < 0.05 && y > -0.85 {
        // O que passa da face lisa (medida a 15 graus) é nariz.
        let liso = col(4).min(1.29);
        r = liso + (r - liso).max(0.0) * nariz + (r - liso).min(0.0);
    }
    r * fecha
}

/// Ponto da pele em (ângulo, altura), afastado `folga` dela na horizontal.
fn na_pele(an: f32, y: f32, folga: f32) -> Vec3 {
    let (s, c) = an.to_radians().sin_cos();
    let r = raio(an, y, 0.0) + folga;
    Vec3::new(s * r, y, c * r)
}

/// Ponto do crânio na direção (`fi` em volta, `psi` a partir do alto), afastado `folga`.
fn no_cranio(fi: f32, psi: f32, folga: f32) -> Vec3 {
    let (s, c) = psi.to_radians().sin_cos();
    let (mut a, mut b) = (0.0f32, 2.6f32);
    for _ in 0..18 {
        let m = (a + b) * 0.5;
        let y = MEIO.y + m * c;
        if y < TOPO && m * s < raio(fi, y.max(-1.1), 0.0) { a = m } else { b = m }
    }
    let (sf, cf) = fi.to_radians().sin_cos();
    MEIO + Vec3::new(sf * s, c, cf * s) * (a + folga)
}

/// `psi` do ponto do crânio que fica na altura `y`.
fn altura_psi(fi: f32, y: f32) -> f32 {
    raio(fi, y.min(1.9), 0.0).atan2(y - MEIO.y).to_degrees()
}

/// Uma mecha: caminho, largura, espessura e onde começa a afinar.
struct Fio {
    p: Vec<Vec3>,
    larg: f32,
    grossa: f32,
    raiz: f32,
    ponta: f32,
}

fn suave(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Mecha que sai de `de` (ângulo, psi), segue o crânio até `ate` (ângulo, altura) e depois cai.
#[derive(Clone, Copy)]
struct Penteado {
    de: (f32, f32),
    ate: (f32, f32),
    cai: f32,
    /// Curva da ponta: para fora (+) ou para dentro (-).
    abre: f32,
    larg: f32,
    grossa: f32,
    /// Folga sobre o crânio na raiz e no fim.
    folga: (f32, f32),
    ponta: f32,
}

impl Penteado {
    fn fio(&self) -> Fio {
        let fim = altura_psi(self.ate.0, self.ate.1);
        let mut p: Vec<Vec3> = (0..=10)
            .map(|k| {
                let t = k as f32 / 10.0;
                let volta = (self.ate.0 - self.de.0) * suave(t * 1.15);
                no_cranio(self.de.0 + volta, self.de.1 + (fim - self.de.1) * t, self.folga.0 + (self.folga.1 - self.folga.0) * suave(t * 1.4))
            })
            .collect();
        if self.cai > 0.0 {
            let (a, b) = (p[9], p[10]);
            let mut d = (b - a).normalize_or(Vec3::NEG_Y);
            let fora = Vec3::new(b.x, 0.0, b.z).normalize_or(Vec3::Z);
            let n = 9;
            let passo = self.cai / n as f32;
            let mut q = b;
            for k in 1..=n {
                let t = k as f32 / n as f32;
                d = (d.lerp(Vec3::NEG_Y, 0.45) + fora * (self.abre * t * t * 0.9)).normalize_or(Vec3::NEG_Y);
                q += d * passo;
                p.push(q);
            }
        }
        Fio { p, larg: self.larg, grossa: self.grossa, raiz: 0.55, ponta: self.ponta }
    }
}

/// Malha solta: posições, normais e triângulos.
#[derive(Default, Clone)]
struct Malha {
    p: Vec<Vec3>,
    n: Vec<Vec3>,
    t: Vec<[u32; 3]>,
}

impl Malha {
    /// Grade nu x nv; `volta` fecha em u.
    fn grade(nu: usize, nv: usize, volta: bool, f: impl Fn(usize, usize) -> Vec3) -> Malha {
        let mut m = Malha::default();
        for v in 0..nv {
            for u in 0..nu {
                m.p.push(f(u, v));
            }
        }
        let at = |u: usize, v: usize| (v * nu + u % nu) as u32;
        for v in 0..nv - 1 {
            for u in 0..if volta { nu } else { nu - 1 } {
                m.t.push([at(u, v), at(u + 1, v), at(u, v + 1)]);
                m.t.push([at(u + 1, v), at(u + 1, v + 1), at(u, v + 1)]);
            }
        }
        m.normais();
        m
    }
    fn normais(&mut self) {
        let mut n = vec![Vec3::ZERO; self.p.len()];
        for t in &self.t {
            let [a, b, c] = t.map(|i| self.p[i as usize]);
            let f = (b - a).cross(c - a);
            t.iter().for_each(|&i| n[i as usize] += f);
        }
        self.n = n.into_iter().map(|v| v.normalize_or(Vec3::Y)).collect();
    }
    /// Normais apontando para longe de `c`.
    fn para_fora(mut self, c: impl Fn(Vec3) -> Vec3) -> Malha {
        for (n, p) in self.n.iter_mut().zip(&self.p) {
            if n.dot(*p - c(*p)) < 0.0 {
                *n = -*n;
            }
        }
        self
    }
}

impl Fio {
    fn malha(&self) -> Malha {
        let n = self.p.len();
        let nu = 10;
        // Eixo em cada ponto: tangente, para fora e de lado.
        let q: Vec<(Vec3, Vec3, Vec3, f32)> = (0..n)
            .map(|i| {
                let t = (self.p[(i + 1).min(n - 1)] - self.p[i.saturating_sub(1)]).normalize_or(Vec3::NEG_Y);
                let c = Vec3::new(0.0, self.p[i].y.min(MEIO.y), 0.0);
                let f = self.p[i] - c;
                let f = (f - t * f.dot(t)).normalize_or(t.any_orthonormal_vector());
                let k = i as f32 / (n - 1) as f32;
                let abre = self.raiz + (1.0 - self.raiz) * suave(k / 0.4);
                let fecha = if k > self.ponta { 1.0 - ((k - self.ponta) / (1.0 - self.ponta)).powf(1.6) } else { 1.0 };
                (self.p[i], f, t.cross(f), (abre * fecha).max(0.02))
            })
            .collect();
        let m = Malha::grade(nu, n, true, |u, v| {
            let (s, c) = (u as f32 / nu as f32 * std::f32::consts::TAU).sin_cos();
            let (p, f, l, k) = q[v];
            p + l * (c * self.larg * k) + f * (s * self.grossa * k.sqrt() * if s < 0.0 { 0.4 } else { 1.0 })
        });
        let eixo = self.p.clone();
        m.para_fora(|p| eixo.iter().copied().min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p))).unwrap_or(p))
    }
}

/// Bola deformada.
fn bola(c: Vec3, r: Vec3, nu: usize, nv: usize) -> Malha {
    Malha::grade(nu, nv, true, |u, v| {
        let (sb, cb) = ((v as f32 / (nv - 1) as f32 - 0.5) * std::f32::consts::PI).sin_cos();
        let (s, k) = (u as f32 / nu as f32 * std::f32::consts::TAU).sin_cos();
        c + Vec3::new(k * cb, sb, s * cb) * r
    })
    .para_fora(|_| c)
}

/// Linha do cabelo: altura em que ele nasce em cada ângulo.
fn nascente(an: f32) -> f32 {
    const L: [(f32, f32); 11] = [(0.0, 0.98), (28.0, 0.98), (48.0, 0.86), (64.0, 0.56), (76.0, 0.12), (86.0, -0.20), (98.0, 0.26), (116.0, 0.02), (130.0, -0.45), (150.0, -0.66), (180.0, -0.72)];
    interpola(&L, an)
}
/// Alto da barba em cada ângulo.
fn barbeado(an: f32) -> f32 {
    const L: [(f32, f32); 8] = [(0.0, -0.93), (12.0, -0.90), (22.0, -0.76), (34.0, -0.62), (50.0, -0.46), (66.0, -0.18), (78.0, 0.12), (92.0, 0.20)];
    interpola(&L, an)
}
fn interpola(l: &[(f32, f32)], an: f32) -> f32 {
    let a = ((an + 180.0).rem_euclid(360.0) - 180.0).abs();
    let i = l.partition_point(|v| v.0 <= a).clamp(1, l.len() - 1);
    let (p, q) = (l[i - 1], l[i]);
    p.1 + (q.1 - p.1) * ((a - p.0) / (q.0 - p.0)).clamp(0.0, 1.0)
}

/// Casca que cobre a pele entre duas alturas, por ângulo.
fn casca(de: f32, ate: f32, baixo: impl Fn(f32) -> f32, alto: impl Fn(f32) -> f32, folga: impl Fn(f32) -> f32) -> Malha {
    let (nu, nv) = ((((ate - de) / 6.0) as usize).max(4) + 1, 16);
    Malha::grade(nu, nv, false, |u, v| {
        let an = de + (ate - de) * u as f32 / (nu - 1) as f32;
        let (a, b) = (baixo(an), alto(an));
        let t = v as f32 / (nv - 1) as f32;
        let y = a + (b - a) * t;
        // A beirada encosta na pele.
        na_pele(an, y, folga(t))
    })
    .para_fora(|p| Vec3::new(0.0, p.y.min(MEIO.y), 0.0))
}

/// Couro cabeludo: da linha do cabelo ao alto da cabeça, `folga` acima da pele.
fn gorro(folga: f32) -> Malha {
    let (nu, nv) = (61, 16);
    Malha::grade(nu, nv, false, |u, v| {
        let an = -180.0 + 6.0 * u as f32;
        let t = v as f32 / (nv - 1) as f32;
        no_cranio(an, altura_psi(an, nascente(an)) * (1.0 - t), folga * (t * 6.0).min(1.0))
    })
    .para_fora(|p| Vec3::new(0.0, p.y.min(MEIO.y), 0.0))
}

/// O mesmo ponto numa cabeça de caixa: a distância até a pele continua a mesma.
fn em_caixa(p: Vec3) -> Vec3 {
    let d = Vec3::new(p.x, 0.0, p.z);
    let r = d.length();
    if r < 1e-4 {
        return p;
    }
    let (s, c) = (p.x / r, p.z / r);
    let an = p.x.atan2(p.z).to_degrees();
    let fora = r - raio(an, p.y.clamp(-1.1, TOPO), 0.0);
    let v = ((p.y - (TOPO + QUEIXO) * 0.5) / ((TOPO - QUEIXO) * 0.5)).clamp(-1.0, 1.0);
    let caixa = (s.abs().powi(5) + (c / 1.06).abs().powi(5)).powf(-0.2) * (1.0 - v.abs().powi(7)).max(0.0).powf(1.0 / 7.0);
    // O pescoço, abaixo do queixo, fica como é.
    let k = if p.y < QUEIXO { 0.0 } else { 1.0 };
    let alvo = d / r * (caixa + fora.max(-0.2)).max(0.02);
    Vec3::new(p.x + (alvo.x - p.x) * k, p.y, p.z + (alvo.z - p.z) * k)
}

/// Estica o rosto para a raça. Vale para pele, cabelo, barba e marcas ao mesmo tempo.
fn deforma(t: &Traje, p: Vec3) -> Vec3 {
    let p = if t.bloco > 0.0 { p.lerp(em_caixa(p), t.bloco) } else { p };
    let mut q = p;
    let maxi = suave(-p.y / 0.8) * (1.0 - suave((-p.y - 1.25) / 0.6));
    q.x *= t.largura * (1.0 + (t.mandibula - 1.0) * maxi);
    if p.y > 0.3 {
        q.y = 0.3 + (p.y - 0.3) * t.cranio;
    } else if p.y < -0.35 {
        q.y = -0.35 + (p.y + 0.35) * t.queixo;
    }
    if let Some(f) = t.focinho.filter(|_| p.y > 0.25) {
        // Testa de bicho: da sobrancelha para trás, em vez de subir reta.
        q.z -= f.testa * (p.y.min(TOPO) - 0.25) * ((p.z + 0.3) / 1.3).clamp(0.0, 1.0);
    }
    if t.focinho.is_some() && q.z < 0.0 {
        // O pescoço de bicho sai de trás: não há nuca saliente.
        q.z *= 0.84;
    }
    q
}

/// O que a descrição vira: peças para o pintor, medidas do rosto e formas soltas (rabo de cavalo).
pub struct Montada {
    pub marcos: Marcos,
    pub cores: Cores,
    pub acesas: Acesas,
    pub estilo: Estilo,
    pub pecas: Vec<Pedaco>,
    /// Rampas na ordem dos números de `Pedaco::forma`.
    pub rampas: Vec<String>,
    /// Partes que balançam e o pescoço: vão para o desenho comum, no osso `head`.
    pub soltas: Vec<Forma>,
}

/// Cores que só alguns rostos têm.
#[derive(Clone, Copy, Debug, Default)]
pub struct Acesas {
    /// Olho que brilha, ou o ponto dentro da órbita da caveira.
    pub olho: Option<Rgb>,
    pub nariz: Option<Rgb>,
    pub argola: Option<Rgb>,
}

/// Número da rampa do focinho entre as da cabeça: depois de pele, cabelo, barba e fita.
pub const FOCINHO: usize = 4;

/// Junta malhas de uma mesma rampa num `Pedaco`, uma mecha por malha.
#[derive(Default)]
struct Junta {
    p: Vec<Vec3>,
    n: Vec<Vec3>,
    tri: Vec<[u32; 3]>,
    classe: Vec<Option<Classe>>,
    mecha: Vec<u32>,
    cor: Vec<(u8, i8)>,
    prox: u32,
}
impl Junta {
    fn poe(&mut self, m: Malha, c: Classe, tom: i8) {
        let b = self.p.len() as u32;
        self.p.extend(m.p);
        self.n.extend(m.n);
        self.tri.extend(m.t.iter().map(|t| t.map(|i| i + b)));
        self.classe.extend(m.t.iter().map(|_| Some(c)));
        self.mecha.extend(m.t.iter().map(|_| self.prox));
        self.cor.extend(m.t.iter().map(|_| (0, tom)));
        self.prox += 1;
    }
}

/// Meia largura do rosto, altura da linha dos olhos e do alto do crânio acima da junta da cabeça, em px.
/// Quem faz chapéu ou elmo mede por aqui.
pub fn medidas(d: &Cabeca3D, perna: f32) -> Res<(f32, f32, f32)> {
    let t = d.traje()?;
    let alto = |y: f32| deforma(&t, Vec3::new(0.0, y, 0.0)).y;
    let w = d.altura / (alto(TOPO) - alto(QUEIXO));
    let pescoco = d.pescoco.unwrap_or(perna * 0.05);
    Ok((w * t.largura, pescoco + (alto(0.0) - alto(QUEIXO)) * w, pescoco + d.altura))
}

/// `perna`: comprimento da perna em px. `cabeca`: tamanho da cabeça que o corpo pede, em px.
pub fn montar(d: &Cabeca3D, perna: f32, cabeca: f32) -> Res<Montada> {
    let t = d.traje()?;
    let alto = |y: f32| deforma(&t, Vec3::new(0.0, y, 0.0)).y;
    let total = alto(TOPO) - alto(QUEIXO);
    let w = (if d.altura > 0.0 { d.altura } else { cabeca }) / total;
    let pescoco = d.pescoco.unwrap_or(perna * 0.05);
    // Da unidade do rosto para px, com a junta (base do pescoço) na origem.
    let sobe = pescoco - alto(QUEIXO) * w;
    let px = |p: Vec3| { let q = deforma(&t, p) * w; Vec3::new(q.x, q.y + sobe, q.z) };
    let (mut pele, mut cab, mut barba, mut fita, mut foc) = (Junta::default(), Junta::default(), Junta::default(), Junta::default(), Junta::default());

    // Pele.
    let ys: Vec<f32> = (0..=28).map(|i| -1.25 + i as f32 * 0.1).chain([1.62, 1.70, 1.76, 1.82, 1.87, 1.91, 1.935, TOPO]).collect();
    let lados: Vec<f32> = ANGULOS.iter().rev().take(20).map(|a| -a).chain(ANGULOS.iter().copied().take(20)).collect();
    let rosto = Malha::grade(lados.len(), ys.len(), true, |u, v| {
        let (s, c) = lados[u].to_radians().sin_cos();
        let r = raio(lados[u], ys[v], t.nariz);
        Vec3::new(s * r, ys[v], c * r)
    })
    .para_fora(|p| Vec3::new(0.0, p.y.min(1.0), 0.0));
    pele.poe(rosto, Classe::Face, 0);
    if let Some(f) = &t.focinho {
        focinho(f, &mut foc);
    }
    // O crânio baixo dos bichos não encolhe as orelhas junto.
    let antes = [pele.p.len(), cab.p.len(), foc.p.len()];
    orelhas(&t.orelhas, if t.focinho.is_some() { 1.0 / t.cranio } else { 1.0 }, &mut pele, &mut cab, &mut foc);
    if let Some(f) = &t.focinho {
        // Nem as achata a testa que recua: a orelha vai para trás inteira. É a conta inversa da de `deforma`.
        for (j, n) in [&mut pele, &mut cab, &mut foc].into_iter().zip(antes) {
            for p in &mut j.p[n..] {
                let k = f.testa * (p.y.min(TOPO) - 0.25).max(0.0);
                let z = p.z - k * 0.23;
                let v = (z + 0.3 * k / 1.3) / (1.0 - k / 1.3);
                p.z = if v > -0.3 { v } else { z };
            }
        }
    }
    if t.pelagem == "listras" {
        listras(&mut cab);
    }

    // Cabelo e barba.
    let mut soltas: Vec<Forma> = vec![];
    let volume = d.cabelo.volume.unwrap_or(1.0).clamp(0.4, 2.5);
    let comp = d.cabelo.comprimento.unwrap_or(1.0).clamp(0.2, 3.0);
    let mut fios = vec![];
    cabelo(&d.cabelo, volume, comp, &mut fios, &mut cab, &mut fita);
    fios.iter().for_each(|f: &Fio| cab.poe(f.malha(), Classe::Cabelo, 0));
    let mut pelos = vec![];
    pelo_do_rosto(&d.barba, &mut pelos, &mut barba, &mut fita);
    pelos.iter().for_each(|f: &Fio| barba.poe(f.malha(), Classe::Cabelo, 0));
    let (r_pele, r_cab) = (ou(&d.pele, "pele"), ou(&d.cabelo.rampa, "cabelo"));
    let r_fita = ou(&d.cabelo.prende, &r_cab);
    caudas(&d.cabelo, volume, comp, &mut soltas, &px, w, &r_cab, &r_fita);
    // Pescoço: um tubo que sobe até dentro da cabeça.
    let rp = 0.46 * w * t.mandibula.max(0.9);
    soltas.push(Forma {
        nome: "pescoco_3d".into(),
        tipo: "tubo".into(),
        ossos: vec!["head".into()],
        caminho: vec![[0.0, -0.6 * pescoco - 0.15 * w, -0.05 * w], [0.0, pescoco + 0.35 * w, 0.0]],
        perfil: vec![[0.0, rp * 1.12, rp * 1.05], [1.0, rp, rp]],
        rampa: r_pele.clone(),
        quina: 2.0,
        // A sombra da cabeça já escurece o pescoço; sem isto ele sai quase da cor do contorno.
        tom: 0.10,
        ..Default::default()
    });
    soltas.iter_mut().for_each(|f| f.tampa = if f.nome == "pescoco_3d" { [0.0, 0.0] } else { f.tampa });

    // Medidas do rosto: na mesma superfície, com a mesma deformação.
    let ponto = |x: f32, y: f32| { let an = x.atan2(1.25).to_degrees(); let r = raio(an, y, 0.0); let z = (r * r - x * x).max(0.0).sqrt(); px(Vec3::new(x, y, z)).to_array() };
    let olho = |s: f32| {
        let (c, m) = (0.581 * t.afasta, 0.235 * t.olho);
        Traco { dentro: ponto(s * (c - m), 0.0), fora: ponto(s * (c + m), 0.0), alto: px(Vec3::new(0.0, 0.166 * t.olho, 0.0)).y, baixo: px(Vec3::new(0.0, -0.165 * t.olho, 0.0)).y }
    };
    let olhos = [olho(1.0), olho(-1.0)];
    let bicho = t.branco.is_some();
    let iris = [1.0, -1.0].map(|s| (ponto(s * 0.55 * t.afasta, 0.0), if t.tipo == "iris" { w * t.largura * t.olho * if bicho { 0.075 } else { 0.141 } } else { 0.0 }));
    // Sobrancelha: inclinação e altura contam o humor.
    let (dy0, dy1, y) = match t.cenho.as_str() { "brava" => (-0.13, 0.10, 0.36), "triste" => (0.10, -0.12, 0.42), "alta" => (0.02, 0.02, 0.58), "grossa" => (-0.02, 0.0, 0.40), _ => (0.0, 0.0, 0.46) };
    let y = y + 0.16 * (t.olho - 1.0);
    let cenho = |s: f32| {
        let mut a = ponto(s * 0.30 * t.afasta, y);
        let mut b = ponto(s * 0.88 * t.afasta, y);
        a[1] += dy0 * w;
        b[1] += dy1 * w;
        Traco { alto: a[1].max(b[1]), baixo: a[1].min(b[1]), dentro: a, fora: b }
    };
    let sobrancelhas = if t.cenho == "nenhuma" { [None, None] } else { [Some(cenho(1.0)), Some(cenho(-1.0))] };
    let lb = match t.boca.as_str() { "seria" | "caninos" => 0.20, "presas" => 0.30, "sorriso" => 0.22, "aberta" => 0.17, "dentes" | "grade" => 0.40, _ => 0.17 };
    let by = -0.76;
    let boca = Traco { dentro: ponto(-lb, by), fora: ponto(lb, by), alto: px(Vec3::new(0.0, by + 0.03, 0.0)).y, baixo: px(Vec3::new(0.0, by - 0.03, 0.0)).y };
    let ny = -0.43;
    let nariz = px(Vec3::new(0.0, ny, raio(0.0, ny, t.nariz))).to_array();
    let queixo = px(Vec3::new(0.0, QUEIXO, 1.077)).to_array();
    let marcos = Marcos { meia: w * t.largura, eixo: 0.0, olhos, iris, sobrancelhas, nariz, boca: Some(boca), queixo };

    // Cores: a íris vai do escuro (sombra da pálpebra) ao claro.
    let [l, c, h] = oklch(t.cor);
    let iris = if t.tipo == "iris" { vec![oklch_to_rgb(l * 0.6, c, h), t.cor, oklch_to_rgb((l + 0.2).min(0.9), c, h)] } else { vec![] };
    let cilio = t.cilio.unwrap_or([30, 20, 34]);
    let cores = Cores { pele: [0; 3], cilio, iris, branco: t.branco, sobrancelha: None, boca: [0; 3] };
    let acesas = Acesas { olho: matches!(t.tipo.as_str(), "brilho" | "caveira").then_some(t.cor), nariz: t.focinho.map(|f| f.cor), argola: t.focinho.filter(|f| f.argola).map(|_| [236, 184, 64]) };
    let no_px = t.focinho.map(|f| FocinhoPx {
        nariz: f.nariz,
        ponta: px(eixo_do_focinho(&f, 0.95) + Vec3::Y * (f.alto * f.fecha[1] * 0.62)),
        meia: f.larg * f.fecha[0] * t.largura * w,
        alto: f.alto * f.fecha[1] * w,
        boca: (0..=24).map(|k| px(boca_do_focinho(&f, k as f32 / 24.0))).collect(),
        presa: f.presa,
        argola: f.argola,
    });
    let estilo = Estilo { boca: t.boca.clone(), cenho: t.cenho.clone(), rubor: t.rubor, livre: true, caveira: t.tipo == "caveira", focinho: no_px, faixas: if t.enfaixada { w * 0.42 } else { 0.0 } };

    // Peças em px, uma por rampa.
    let mut pecas = vec![];
    let mut rampas = vec![];
    let r_foc = ou(&d.claro, &r_pele);
    for (j, r) in [(pele, r_pele), (cab, r_cab), (barba, d.rampa_barba()), (fita, r_fita), (foc, r_foc)] {
        if !j.tri.is_empty() {
            let mut m = Malha { p: j.p.into_iter().map(px).collect(), n: j.n, t: j.tri };
            m.n.iter_mut().for_each(|n| *n = Vec3::new(n.x / t.largura, n.y / t.cranio, n.z).normalize_or(Vec3::Z));
            pecas.push(Pedaco { camada: 0, forma: rampas.len(), p: m.p, n: m.n, tri: m.t, classe: j.classe, mecha: j.mecha, cor: Cor::Tri(Arc::new(j.cor)), corpo: true, aba: None });
        }
        rampas.push(r);
    }
    Ok(Montada { marcos, cores, acesas, estilo, pecas, rampas, soltas })
}

/// Linha do meio do focinho: `t` = 0 dentro do rosto, 1 na ponta.
fn eixo_do_focinho(f: &Focinho, t: f32) -> Vec3 {
    Vec3::new(0.0, f.y - f.cai * t * t, 0.62 + (0.60 + f.comp) * t)
}
/// Meia largura e meia altura em `t`; a ponta é arredondada.
fn grossura_do_focinho(f: &Focinho, t: f32) -> (f32, f32) {
    let k = suave((t - 0.25) / 0.75);
    let fim = if t > 0.86 { (1.0 - ((t - 0.86) / 0.14).powi(2)).max(0.0).sqrt() } else { 1.0 };
    (f.larg * (1.0 + (f.fecha[0] - 1.0) * k) * fim, f.alto * (1.0 + (f.fecha[1] - 1.0) * k) * fim)
}
fn focinho(f: &Focinho, foc: &mut Junta) {
    let (nu, nv) = (18, 15);
    let m = Malha::grade(nu, nv, true, |u, v| {
        let t = v as f32 / (nv - 1) as f32;
        let (cx, cy) = crate::malha::secao(u as f32 / nu as f32 * std::f32::consts::TAU, 2.5);
        let (l, a) = grossura_do_focinho(f, t);
        eixo_do_focinho(f, t) + Vec3::new(cx * l.max(0.01), cy * a.max(0.01), 0.0)
    })
    .para_fora(|p| eixo_do_focinho(f, ((p.z - 0.62) / (0.60 + f.comp)).clamp(0.0, 0.92)));
    foc.poe(m, Classe::Face, 0);
}
/// Risco da boca do lado esquerdo: do meio da ponta (`s` = 0) até a bochecha (1).
fn boca_do_focinho(f: &Focinho, s: f32) -> Vec3 {
    let t = 1.0 - 0.62 * s;
    let (l, a) = grossura_do_focinho(f, t.min(0.995));
    let sobe = if f.nariz == racas::Nariz::Nenhum { 0.0 } else { 0.22 * a * (s * 1.2 - 0.2).max(0.0) };
    eixo_do_focinho(f, t) + Vec3::new(l * 0.95, -0.36 * a + sobe, 0.0)
}

/// Riscos de tigre: três na testa e dois em cada bochecha, rentes à pele.
fn listras(cab: &mut Junta) {
    let risco = |p: Vec<Vec3>, larg: f32| Fio { p, larg, grossa: 0.05, raiz: 0.8, ponta: 0.35 };
    for (an, de, ate, l) in [(0.0f32, 12.0f32, 52.0f32, 0.11f32), (26.0, 16.0, 50.0, 0.10), (-26.0, 16.0, 50.0, 0.10), (180.0, 14.0, 60.0, 0.12), (150.0, 40.0, 84.0, 0.12), (-150.0, 40.0, 84.0, 0.12)] {
        cab.poe(risco((0..=8).map(|k| no_cranio(an, de + (ate - de) * k as f32 / 8.0, 0.02)).collect(), l).malha(), Classe::Cabelo, 0);
    }
    for s in [1.0f32, -1.0] {
        for (y, a, b) in [(-0.12f32, 104.0f32, 66.0f32), (-0.52, 98.0, 60.0), (0.30, 112.0, 74.0)] {
            cab.poe(risco((0..=8).map(|k| { let t = k as f32 / 8.0; na_pele(s * (a + (b - a) * t), y - 0.10 * t, 0.02) }).collect(), 0.10).malha(), Classe::Cabelo, 0);
        }
    }
}

/// `sobe`: vezes a altura, para desfazer o achatamento do crânio.
fn orelhas(tipo: &str, sobe: f32, pele: &mut Junta, cab: &mut Junta, foc: &mut Junta) {
    for s in [1.0f32, -1.0] {
        match tipo {
            "nenhuma" => {}
            "lobo" | "raposa" => {
                // Triângulo em pé, mais alto que o do gato; o da raposa tem a cor escura do cabelo.
                let (r, alto, abre) = if tipo == "raposa" { (0.50, 1.42 * sobe, 0.26) } else { (0.46, 1.22 * sobe, 0.16) };
                let cone = |r: f32, alto: f32, z: f32| {
                    let b = no_cranio(s * 90.0, 35.0, -0.08) + Vec3::Z * z;
                    let nu = 12;
                    Malha::grade(nu, 8, true, |u, v| {
                        let (sn, cs) = (u as f32 / nu as f32 * std::f32::consts::TAU).sin_cos();
                        let t = v as f32 / 7.0;
                        let l = r * (1.0 - t.powf(1.25)).max(0.02);
                        b + Vec3::new(s * abre * t + cs * l, alto * t, sn * l * 0.80 - 0.10 * t)
                    })
                    .para_fora(|p| Vec3::new(b.x, p.y, b.z))
                };
                if tipo == "raposa" { cab.poe(cone(r, alto, 0.0), Classe::Cabelo, 0) } else { pele.poe(cone(r, alto, 0.0), Classe::Orelha, 0) }
                foc.poe(cone(r * 0.56, alto * 0.74, r * 0.52), Classe::Orelha, -12);
            }
            "urso" | "rato" => {
                // Concha redonda: pequena no alto da cabeça, ou enorme de lado.
                let (r, psi, z) = if tipo == "rato" { (0.76, 50.0, -0.10) } else { (0.44, 42.0, 0.02) };
                let b = no_cranio(s * 90.0, psi, r * 0.52) + Vec3::new(0.0, r * 0.5 * (sobe - 1.0), z);
                // Virada um pouco para fora: é redonda de frente e de lado.
                let gira = Mat3::from_rotation_y(s * 40f32.to_radians());
                let concha = |c: Vec3, q: Vec3, nu: usize, nv: usize| {
                    let mut m = bola(Vec3::ZERO, q, nu, nv);
                    m.p.iter_mut().for_each(|p| *p = b + gira * (*p + c));
                    m.n.iter_mut().for_each(|n| *n = gira * *n);
                    m
                };
                pele.poe(concha(Vec3::ZERO, Vec3::new(r, r * sobe, r * 0.42), 14, 9), Classe::Orelha, 0);
                foc.poe(concha(Vec3::new(0.0, -0.04, r * 0.24), Vec3::new(r * 0.62, r * 0.62 * sobe, r * 0.28), 12, 7), Classe::Orelha, -12);
            }
            "coelho" => {
                let b = no_cranio(s * 90.0, 20.0, -0.10);
                let folha = |larg: f32, alto: f32, z: f32| {
                    Malha::grade(12, 10, true, |u, v| {
                        let (sn, cs) = (u as f32 / 12.0 * std::f32::consts::TAU).sin_cos();
                        let t = v as f32 / 9.0;
                        let l = larg * (0.62 + 0.75 * t).min(1.0) * (1.0 - t.powf(3.2)).max(0.03).sqrt();
                        b + Vec3::new(s * 0.42 * t * t + cs * l, alto * t, sn * l * 0.80 - 0.22 * t + z)
                    })
                    .para_fora(|p| { let t = ((p.y - b.y) / alto).clamp(0.0, 1.0); b + Vec3::new(s * 0.42 * t * t, alto * t, -0.22 * t + z) })
                };
                pele.poe(folha(0.34, 2.30 * sobe, 0.0), Classe::Orelha, 0);
                foc.poe(folha(0.18, 1.90 * sobe, 0.17), Classe::Orelha, -12);
            }
            "felina" => {
                // Cone oco em cima da cabeça, com o lado de dentro mais escuro.
                let cone = |r: f32, alto: f32, z: f32| {
                    let b = no_cranio(s * 90.0, 36.0, -0.05) + Vec3::Z * z;
                    let nu = 12;
                    Malha::grade(nu, 8, true, |u, v| {
                        let (sn, cs) = (u as f32 / nu as f32 * std::f32::consts::TAU).sin_cos();
                        let t = v as f32 / 7.0;
                        let l = r * (1.0 - t.powf(1.3)).max(0.02);
                        b + Vec3::new(s * 0.20 * t + cs * l, alto * t, sn * l * 0.45 - 0.05 * t)
                    })
                    .para_fora(|p| Vec3::new(b.x, p.y, b.z))
                };
                cab.poe(cone(0.46, 1.10, 0.0), Classe::Cabelo, 0);
                pele.poe(cone(0.26, 0.80, 0.14), Classe::Orelha, -12);
            }
            "humana" => {
                let b = na_pele(s * 93.0, -0.08, 0.05);
                pele.poe(bola(b + Vec3::new(s * 0.02, 0.0, 0.0), Vec3::new(0.10, 0.27, 0.17), 12, 9), Classe::Orelha, 0);
                pele.poe(bola(b + Vec3::new(s * 0.09, 0.02, 0.02), Vec3::new(0.05, 0.15, 0.08), 10, 7), Classe::Orelha, -20);
            }
            _ => {
                // Pontuda: folha achatada que sai da lateral para fora, para cima e para trás.
                let (longo, ergue, tras, larg) = match tipo { "goblin" => (1.45, 0.42, -0.75, 0.38), "pontuda" => (0.40, 0.42, -0.26, 0.25), "touro" => (0.98, -0.12, -0.20, 0.30), "porco" => (0.72, -0.06, 0.34, 0.36), _ => (1.10, 0.62, -0.62, 0.40) };
                let b = match tipo { "touro" => na_pele(s * 90.0, 0.62, -0.06), "porco" => no_cranio(s * 90.0, 44.0, -0.10), _ => na_pele(s * 90.0, -0.10, -0.06) };
                let folha = |k: f32, larg: f32, z: f32| {
                    let n = 9;
                    let p: Vec<Vec3> = (0..=n).map(|i| { let u = i as f32 / n as f32 * k; b + Vec3::new(s * longo * u, ergue * u.powf(1.25), tras * u + z) }).collect();
                    let nu = 10;
                    Malha::grade(nu, n + 1, true, |a, v| {
                        let (sn, cs) = (a as f32 / nu as f32 * std::f32::consts::TAU).sin_cos();
                        let u = v as f32 / n as f32;
                        // Mais larga logo depois da base, ponta fina.
                        let l = larg * (0.72 + 0.9 * u).min(1.0) * (1.0 - u.powf(2.6)).max(0.03);
                        p[v] + Vec3::new(0.0, cs * l, sn * l * 0.32)
                    })
                    .para_fora(|q| p.iter().copied().min_by(|a, b| a.distance_squared(q).total_cmp(&b.distance_squared(q))).unwrap_or(q))
                };
                pele.poe(folha(1.0, larg, 0.0), Classe::Orelha, 0);
                pele.poe(folha(0.66, larg * 0.40, 0.085), Classe::Orelha, -20);
            }
        }
    }
}

fn cabelo(c: &Cabelo, vol: f32, comp: f32, fios: &mut Vec<Fio>, cab: &mut Junta, fita: &mut Junta) {
    let estilo = ou(&c.estilo, "careca");
    if estilo == "careca" {
        return;
    }
    // Couro cabeludo: cobre as frestas entre as mechas.
    if estilo != "moicano" {
        cab.poe(gorro(if estilo == "raspado" { 0.035 } else { 0.07 }), Classe::Cabelo, -6);
    }
    let mut fios_malha: Vec<Malha> = vec![];
    let v = |f: f32| f * vol;
    let mut poe = |p: Penteado| fios.push(p.fio());
    let base = Penteado { de: (180.0, 8.0), ate: (0.0, 0.0), cai: 0.0, abre: 0.0, larg: 0.4, grossa: 0.13, folga: (v(0.12), v(0.18)), ponta: 0.55 };
    let preso = matches!(estilo.as_str(), "rabo" | "coque" | "trancas");
    match estilo.as_str() {
        "raspado" => return,
        "curto" => {
            // Volta da nuca às têmporas, cada mecha virada um pouco para um lado.
            for (k, an) in [180.0, 148.0, -148.0, 118.0, -118.0, 92.0, -92.0].into_iter().enumerate() {
                let fundo = nascente(an) - if k < 3 { 0.10 } else { 0.04 };
                let fundo = if an.abs() < 95.0 { 0.34 } else { fundo };
                poe(Penteado { de: (an * 0.9, 10.0), ate: (an + if k % 2 == 0 { 8.0 } else { -6.0 }, fundo), larg: 0.42, folga: (v(0.13), v(if k % 2 == 0 { 0.17 } else { 0.11 })), ..base });
            }
            for s in [1.0, -1.0] {
                poe(Penteado { de: (s * 66.0, 12.0), ate: (s * 70.0, 0.16), larg: 0.26, folga: (v(0.14), v(0.13)), ..base });
            }
        }
        "medio" | "longo" => {
            let longo = estilo == "longo";
            let cai = (if longo { 2.3 } else { 0.95 }) * comp;
            for (k, an) in [180.0, 152.0, -152.0, 126.0, -126.0, 102.0, -102.0].into_iter().enumerate() {
                let par = k % 2 == 0;
                poe(Penteado { de: (an * 0.92, 10.0), ate: (an, 0.05), cai: cai * if par { 1.0 } else { 0.9 }, abre: if longo { 0.05 } else { -0.22 }, larg: 0.46, grossa: 0.17, folga: (v(0.14), v(if par { 0.22 } else { 0.16 })), ponta: if longo { 0.62 } else { 0.72 } });
            }
        }
        "espetado" => {
            // Espinhos: cones que saem do crânio em fileiras; a franja aponta para a frente e para baixo.
            let l: [(f32, f32, Vec3, f32); 25] = [
                (0.0, 1.62, Vec3::new(0.0, 0.7, 0.2), 0.80), (62.0, 1.52, Vec3::new(0.3, 0.7, 0.0), 0.78), (-62.0, 1.52, Vec3::new(-0.3, 0.7, 0.0), 0.78), (125.0, 1.50, Vec3::new(0.2, 0.6, -0.5), 0.85), (-125.0, 1.50, Vec3::new(-0.2, 0.6, -0.5), 0.85), (180.0, 1.45, Vec3::new(0.0, 0.5, -0.7), 0.90),
                (88.0, 1.00, Vec3::new(0.6, 0.35, -0.2), 0.72), (-88.0, 1.00, Vec3::new(-0.6, 0.35, -0.2), 0.72), (128.0, 0.95, Vec3::new(0.4, 0.15, -0.6), 0.82), (-128.0, 0.95, Vec3::new(-0.4, 0.15, -0.6), 0.82), (180.0, 0.85, Vec3::new(0.0, 0.0, -0.8), 0.85),
                (104.0, 0.45, Vec3::new(0.5, -0.2, -0.4), 0.62), (-104.0, 0.45, Vec3::new(-0.5, -0.2, -0.4), 0.62), (146.0, 0.30, Vec3::new(0.2, -0.4, -0.5), 0.70), (-146.0, 0.30, Vec3::new(-0.2, -0.4, -0.5), 0.70), (180.0, 0.10, Vec3::new(0.0, -0.6, -0.4), 0.70),
                (160.0, -0.30, Vec3::new(0.1, -0.9, -0.1), 0.45), (-160.0, -0.30, Vec3::new(-0.1, -0.9, -0.1), 0.45),
                (4.0, 1.18, Vec3::new(0.0, -0.75, 0.30), 0.72), (26.0, 1.16, Vec3::new(0.15, -0.75, 0.25), 0.66), (-26.0, 1.16, Vec3::new(-0.15, -0.75, 0.25), 0.72), (50.0, 1.05, Vec3::new(0.25, -0.75, 0.10), 0.70), (-50.0, 1.05, Vec3::new(-0.25, -0.75, 0.10), 0.70), (74.0, 0.72, Vec3::new(0.12, -0.9, 0.05), 0.70), (-74.0, 0.72, Vec3::new(-0.12, -0.9, 0.05), 0.70),
            ];
            for (an, y, d, alt) in l {
                let b = na_pele(an, y, -0.04);
                let n = (b - MEIO).normalize_or(Vec3::Y);
                let d = (n * 0.55 + d).normalize_or(n);
                let alt = alt * vol * comp;
                fios.push(Fio { p: (0..=8).map(|k| { let t = k as f32 / 8.0; b + n * (0.20 * vol * (t * std::f32::consts::PI * 0.5).sin()) + d * (alt * t) }).collect(), larg: 0.31, grossa: 0.24, raiz: 1.0, ponta: 0.12 });
            }
            return;
        }
        "moicano" => {
            // Crista: leques sobrepostos pela linha do meio, da testa à nuca.
            for i in 0..11 {
                let psi = -58.0 + i as f32 * 15.0;
                let (fi, ps) = if psi < 0.0 { (0.0, -psi) } else { (180.0, psi) };
                let b = no_cranio(fi, ps, -0.05);
                let d = (b - MEIO).normalize_or(Vec3::Y);
                let alt = v(0.80) * comp * (1.0 - 0.5 * ((i as f32 - 4.0) / 6.5).powi(2)).max(0.45) * if i % 2 == 0 { 1.0 } else { 0.86 };
                let nu = 10;
                let n = 7;
                let lado = d.cross(Vec3::X).normalize_or(Vec3::Z);
                fios_malha.push(Malha::grade(nu, n + 1, true, |u, v| {
                    let (sn, cs) = (u as f32 / nu as f32 * std::f32::consts::TAU).sin_cos();
                    let t = v as f32 / n as f32;
                    let k = (1.0 - t.powf(1.8)).max(0.03);
                    b + d * (alt * t) + Vec3::NEG_Z * (0.40 * alt * t * t) + Vec3::X * (cs * 0.17 * k) + lado * (sn * 0.30 * k)
                }).para_fora(|p| { let t = ((p - b).dot(d) / alt).clamp(0.0, 1.0); b + d * (alt * t) + Vec3::NEG_Z * (0.40 * alt * t * t) }));
            }
            fios_malha.into_iter().for_each(|m| cab.poe(m, Classe::Cabelo, 0));
            return;
        }
        "juba" => {
            // Coroa de tufos em volta do rosto, outra atrás e a nuca coberta.
            for (n, raio, z, alt, dir) in [(15, 1.10f32, 0.18f32, 0.78f32, 0.10f32), (13, 1.05, -0.42, 0.92, -0.30), (9, 0.72, -1.02, 0.80, -0.85)] {
                for k in 0..n {
                    let an = (k as f32 + if n == 13 { 0.5 } else { 0.0 }) / n as f32 * std::f32::consts::TAU;
                    let (sn, cs) = an.sin_cos();
                    let b = Vec3::new(sn * raio, 0.22 + cs * (raio + 0.12), z);
                    let d = Vec3::new(sn, cs * 0.92 - 0.16, dir).normalize_or(Vec3::Y);
                    let l = v(alt) * comp * if k % 2 == 0 { 1.0 } else { 0.84 };
                    fios.push(Fio { p: (0..=7).map(|i| { let t = i as f32 / 7.0; b + d * (l * t) - Vec3::new(0.0, 0.10, 0.12) * (t * t) }).collect(), larg: 0.33, grossa: 0.26, raiz: 1.0, ponta: 0.22 });
                }
            }
            return;
        }
        "afro" => {
            // Bolinhas numa esfera de Fibonacci: cachos.
            let n = 90;
            let antes = cab.prox;
            for i in 0..n {
                let y = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32;
                let psi = y.clamp(-1.0, 1.0).acos().to_degrees();
                let fi = (i as f32 * 137.507_77).rem_euclid(360.0) - 180.0;
                let p = no_cranio(fi, psi, 0.0);
                if p.y < nascente(fi) + if fi.abs() < 80.0 { 0.12 } else { -0.02 } {
                    continue;
                }
                let q = no_cranio(fi, psi, v(0.34) * comp);
                cab.poe(bola(q, Vec3::splat(0.33 * vol.sqrt()), 9, 7), Classe::Cabelo, 0);
            }
            // Cachos são uma massa só: sem linha entre um e outro.
            cab.mecha.iter_mut().filter(|m| **m >= antes).for_each(|m| *m = antes);
            return;
        }
        _ => {}
    }
    if preso {
        // Cabelo puxado: da linha do cabelo para o nó.
        let no = match estilo.as_str() { "coque" => (180.0, 22.0), "rabo" => (180.0, 52.0), _ => (180.0, 60.0) };
        let nos: &[f32] = if estilo == "trancas" { &[1.0, -1.0] } else { &[0.0] };
        for &an in &[0.0f32, 24.0, -24.0, 48.0, -48.0, 74.0, -74.0, 104.0, -104.0, 134.0, -134.0, 162.0, -162.0] {
            let lado = if nos.len() == 1 { 0.0 } else if an == 0.0 { continue } else { an.signum() };
            let y0 = nascente(an) + 0.02;
            let (a0, p0) = (an, altura_psi(an, y0));
            let alvo = if lado == 0.0 { no } else { (lado * 112.0, altura_psi(112.0, -0.25)) };
            let f = |t: f32| {
                // Pela superfície, do ponto de saída ao nó.
                let d = |fi: f32, ps: f32| { let ((s, c), (sf, cf)) = (ps.to_radians().sin_cos(), fi.to_radians().sin_cos()); Vec3::new(sf * s, c, cf * s) };
                let (u, w) = (d(a0, p0), d(alvo.0, alvo.1));
                let q = (u.lerp(w, t) + Vec3::Y * (0.25 * (t * std::f32::consts::PI).sin() * if u.dot(w) < 0.2 { 1.0 } else { 0.0 })).normalize_or(Vec3::Y);
                no_cranio(q.x.atan2(q.z).to_degrees(), q.y.clamp(-1.0, 1.0).acos().to_degrees(), v(0.07) + v(0.09) * (t * 3.0).min(1.0))
            };
            fios.push(Fio { p: (0..=10).map(|k| f(k as f32 / 10.0)).collect(), larg: 0.34, grossa: 0.12, raiz: 0.8, ponta: 0.75 });
        }
        if estilo == "coque" {
            let r = 0.70 * vol.sqrt();
            let c = no_cranio(no.0, no.1, v(0.10) + r * 0.72);
            // Nó: gomos enrolados em volta do eixo que sai da cabeça.
            let eixo = (c - MEIO).normalize_or(Vec3::Y);
            let (a, b) = eixo.any_orthonormal_pair();
            for k in 0..5 {
                let g = k as f32 / 5.0 * std::f32::consts::TAU;
                fios.push(Fio { p: (0..=8).map(|i| { let u = i as f32 / 8.0; let an = g + u * 2.0; let alto = -0.5 + 1.15 * u; c + (a * an.cos() + b * an.sin()) * (r * 0.62 * (1.0 - alto * alto).max(0.05).sqrt()) + eixo * (r * 0.8 * alto) }).collect(), larg: r * 0.42, grossa: r * 0.34, raiz: 0.8, ponta: 0.6 });
            }
            cab.poe(bola(c, Vec3::splat(r * 0.86), 12, 9), Classe::Cabelo, -4);
            // Anel que prende.
            let q = no_cranio(no.0, no.1, v(0.10) + r * 0.16);
            fita.poe(anel(q, eixo, r * 0.78, 0.13), Classe::Enfeite, 0);
        }
    }
    franja(&ou(&c.franja, match estilo.as_str() { "curto" => "lateral", "medio" => "reta", "longo" => "dividida", _ => "nenhuma" }), fios, vol, preso);
    // Mechas soltas na frente das orelhas.
    if c.mechas.unwrap_or(matches!(estilo.as_str(), "medio" | "longo")) {
        let cai = match estilo.as_str() { "longo" => 1.75, "medio" => 0.75, _ => 1.60 } * comp;
        for s in [1.0, -1.0] {
            fios.push(Penteado { de: (s * 58.0, 22.0), ate: (s * if preso { 63.0 } else { 70.0 }, 0.15), cai, abre: if preso { -0.20 } else { -0.04 }, larg: if preso { 0.33 } else { 0.27 }, grossa: if preso { 0.27 } else { 0.15 }, folga: (v(0.18), v(if preso { 0.10 } else { 0.18 })), ponta: 0.68 }.fio());
        }
    }
}

fn franja(tipo: &str, fios: &mut Vec<Fio>, vol: f32, preso: bool) {
    let v = |f: f32| f * vol;
    let b = Penteado { de: (0.0, 10.0), ate: (0.0, 0.4), cai: 0.0, abre: 0.0, larg: 0.30, grossa: 0.12, folga: (v(0.16), v(0.15)), ponta: 0.5 };
    let l: Vec<Penteado> = match tipo {
        "reta" => [(-46.0, 0.30), (-24.0, 0.36), (0.0, 0.32), (24.0, 0.36), (46.0, 0.30)].iter().enumerate().map(|(k, &(a, y))| Penteado { de: (a * 0.5, 10.0), ate: (a, y), larg: 0.30, folga: (v(0.17), v(if k % 2 == 0 { 0.17 } else { 0.13 })), ponta: 0.72, ..b }).collect(),
        "lateral" => [(26.0, -58.0, 0.22, 0.30, 0.20), (24.0, -34.0, 0.42, 0.32, 0.15), (20.0, -8.0, 0.52, 0.30, 0.19), (30.0, 56.0, 0.36, 0.28, 0.16)].iter().map(|&(d, a, y, l, f)| Penteado { de: (d, 26.0), ate: (a, y), larg: l, folga: (v(0.15), v(f)), ponta: 0.45, ..b }).collect(),
        "dividida" => [(-1.0, 34.0, 0.62, 0.15), (1.0, 34.0, 0.62, 0.15), (-1.0, 60.0, 0.10, 0.21), (1.0, 60.0, 0.10, 0.21)].iter().map(|&(s, a, y, f)| Penteado { de: (s * 6.0, 24.0), ate: (s * a, y), larg: 0.28, folga: (v(0.16), v(f)), ponta: 0.5, ..b }).collect(),
        "cobre_olho" => [(24.0, -30.0, -0.55, 0.44, 0.24), (24.0, -58.0, -0.35, 0.34, 0.18), (22.0, -4.0, 0.34, 0.28, 0.19), (30.0, 54.0, 0.34, 0.28, 0.16)].iter().map(|&(d, a, y, l, f)| Penteado { de: (d, 26.0), ate: (a, y), larg: l, folga: (v(0.15), v(f)), ponta: 0.55, ..b }).collect(),
        // Sem franja: o cabelo solto vai para trás.
        _ if preso => vec![],
        _ => [(-38.0, 104.0), (-13.0, 150.0), (13.0, -150.0), (38.0, -104.0)].iter().map(|&(a, _)| { let mut f = b; f.de = (a, altura_psi(a, 0.95)); f.ate = (a.signum() * (180.0 - a.abs()), 1.5); f }).collect(),
    };
    fios.extend(l.iter().map(|p| p.fio()));
}

/// Anel (fita, argola) em torno de `eixo`.
fn anel(c: Vec3, eixo: Vec3, r: f32, g: f32) -> Malha {
    let (a, b) = eixo.any_orthonormal_pair();
    Malha::grade(16, 8, true, |u, v| {
        let (s, k) = (u as f32 / 16.0 * std::f32::consts::TAU).sin_cos();
        let (sv, kv) = (v as f32 / 7.0 * std::f32::consts::TAU).sin_cos();
        c + (a * k + b * s) * (r + g * kv) + eixo * (g * 1.3 * sv)
    })
    .para_fora(|p| { let q = p - c; let l = q - eixo * q.dot(eixo); c + l.normalize_or(a) * r })
}

/// O que balança: rabo de cavalo e tranças viram tubos com mola no osso da cabeça.
#[allow(clippy::too_many_arguments)]
fn caudas(c: &Cabelo, vol: f32, comp: f32, soltas: &mut Vec<Forma>, px: &dyn Fn(Vec3) -> Vec3, w: f32, rampa: &str, fita: &str) {
    let cauda = |soltas: &mut Vec<Forma>, nome: &str, pts: Vec<Vec3>, perfil: Vec<[f32; 3]>, r: &str, mola: f32| {
        soltas.push(Forma { nome: nome.into(), tipo: "tubo".into(), ossos: vec!["head".into()], caminho: pts.iter().map(|&p| px(p).to_array()).collect(), perfil: perfil.iter().map(|p| [p[0], p[1] * w, p[2] * w]).collect(), rampa: r.into(), quina: 2.0, mola, tampa: [1.0, 1.0], prende: 70.0, ..Default::default() })
    };
    let g = vol.sqrt();
    match c.estilo.as_str() {
        "rabo" => {
            let b = no_cranio(180.0, 52.0, 0.10 * vol);
            let pts: Vec<Vec3> = [(0.0, 0.0), (0.34, 0.16), (0.66, -0.12), (0.80, -0.72), (0.76, -1.40), (0.62, -2.05)].iter().map(|&(z, y)| b + Vec3::new(0.0, y * if y < 0.0 { comp } else { 1.0 }, -z)).collect();
            cauda(soltas, "rabo_3d", pts, vec![[0.0, 0.22 * g, 0.22 * g], [0.25, 0.42 * g, 0.36 * g], [0.60, 0.38 * g, 0.32 * g], [1.0, 0.06, 0.06]], rampa, 0.35);
            let d = Vec3::new(0.0, 0.55, -0.85).normalize();
            cauda(soltas, "rabo_fita_3d", vec![b + d * 0.04, b + d * 0.24], vec![[0.0, 0.25 * g, 0.25 * g], [1.0, 0.25 * g, 0.25 * g]], fita, 0.0);
        }
        "trancas" => {
            for s in [1.0f32, -1.0] {
                let b = na_pele(s * 104.0, -0.35, 0.10 * vol);
                let l = 2.2 * comp;
                // Sai de trás da orelha e cai para a frente do ombro.
                let pts: Vec<Vec3> = (0..=6).map(|i| { let t = i as f32 / 6.0; b + Vec3::new(s * 0.18 * t, -l * t, 0.95 * suave(t * 1.6)) }).collect();
                let gomos = (l / 0.52).round().max(3.0) as usize;
                let perfil: Vec<[f32; 3]> = (0..=gomos * 2).map(|i| { let t = i as f32 / (gomos * 2) as f32; let r = (if i % 2 == 0 { 0.17 } else { 0.29 }) * g * (1.0 - 0.30 * t); [t, r, r] }).collect();
                cauda(soltas, if s > 0.0 { "tranca_3d_l" } else { "tranca_3d_r" }, pts, perfil, rampa, 0.35);
                // A fita é a ponta da própria trança: balança com ela.
                if let Some(f) = soltas.last_mut().filter(|_| fita != rampa) {
                    f.orla = Some((fita.into(), -0.36 * w));
                }
            }
        }
        _ => {}
    }
}

fn pelo_do_rosto(b: &Barba, fios: &mut Vec<Fio>, j: &mut Junta, fita: &mut Junta) {
    let estilo = ou(&b.estilo, "nenhuma");
    let comp = b.comprimento.unwrap_or(1.0).clamp(0.3, 3.0);
    if estilo == "nenhuma" {
        return;
    }
    if matches!(estilo.as_str(), "curta" | "cheia" | "longa" | "trancada") {
        // Pelo rente, da costeleta ao queixo.
        let g = if estilo == "curta" { 0.05 } else { 0.10 };
        j.poe(casca(-92.0, 92.0, |an| interpola(&[(0.0, -1.13), (35.0, -1.13), (60.0, -0.90), (78.0, -0.48), (92.0, -0.15)], an), barbeado, |t| g * ((1.0 - t) * 5.0).min(1.0)), Classe::Cabelo, 0);
    }
    if matches!(estilo.as_str(), "cheia" | "longa" | "trancada") {
        // Mechas penduradas na linha da mandíbula; as do meio são as mais compridas.
        let l = if estilo == "cheia" { 0.55 } else { 1.35 } * comp;
        // Miolo: sem ele, de lado se vê o vão entre as mechas da frente e o pescoço.
        j.poe(bola(Vec3::new(0.0, -1.02 - l * 0.30, 0.80), Vec3::new(0.50, 0.30 + l * 0.42, 0.34), 12, 9), Classe::Cabelo, -4);
        for (k, an) in [70.0f32, -70.0, 48.0, -48.0, 27.0, -27.0, 9.0, -9.0].into_iter().enumerate() {
            let y0 = if an.abs() > 60.0 { -0.25 } else { barbeado(an) - 0.10 };
            let y1 = if an.abs() > 60.0 { -0.62 } else { -1.05 };
            let mut p: Vec<Vec3> = (0..=4).map(|i| na_pele(an, y0 + (y1 - y0) * i as f32 / 4.0, 0.10 + if k % 4 < 2 { 0.03 } else { 0.08 })).collect();
            let q = p[4];
            let cai = l * (1.0 - (an.abs() / 100.0).powi(2) * 1.2).max(0.18);
            // Fecha em ponta na direção do meio.
            (1..=7).for_each(|i| { let t = i as f32 / 7.0; p.push(q + Vec3::new(-q.x * 0.55 * t * (l / 1.35).min(1.0), -cai * t, -0.30 * t)) });
            fios.push(Fio { p, larg: 0.27, grossa: 0.15, raiz: 0.8, ponta: 0.45 });
        }
    }
    if estilo == "cavanhaque" {
        for s in [1.0f32, -1.0] {
            let q = na_pele(s * 6.0, -1.0, 0.06);
            fios.push(Fio { p: (0..=7).map(|i| { let t = i as f32 / 7.0; q + Vec3::new(-q.x * 0.6 * t, 0.10 - 0.62 * comp * t, 0.05 * t) }).collect(), larg: 0.15, grossa: 0.12, raiz: 0.8, ponta: 0.45 });
        }
    }
    if estilo != "curta" || comp > 1.2 {
        // Bigode: duas mechas que descem de baixo do nariz para os cantos da boca.
        let l = if estilo == "bigode" { 1.0 } else { 0.9 };
        for s in [1.0f32, -1.0] {
            fios.push(Fio { p: (0..=7).map(|i| { let t = i as f32 / 7.0; na_pele(s * (2.0 + 27.0 * l * t), -0.60 - 0.34 * t * t, 0.12) }).collect(), larg: 0.105, grossa: 0.10, raiz: 0.9, ponta: 0.5 });
        }
    }
    if estilo == "trancada" {
        let q = na_pele(0.0, -1.05, 0.12);
        fita.poe(anel(q + Vec3::new(0.0, -1.02 * comp, -0.08), Vec3::Y, 0.17, 0.08), Classe::Enfeite, 0);
    }
}

/// Forma rígida presa à cabeça (chapéu, elmo, óculos, chifre) como peça do pintor.
pub fn enfeite(f: &Forma, g: &crate::malha::Grade, forma: usize, mecha: u32) -> Pedaco {
    let mut tri: Vec<[u32; 3]> = vec![];
    let nu = g.nu as u32;
    for v in 0..g.nv as u32 - 1 {
        for u in 0..if g.volta { nu } else { nu - 1 } {
            let (a, b) = (v * nu + u, v * nu + (u + 1) % nu);
            tri.push([a, b, a + nu]);
            tri.push([b, b + nu, a + nu]);
        }
    }
    // A orla usa a segunda rampa da forma.
    let larg = f.orla.as_ref().map_or(f32::MIN, |o| if f.tipo == "tubo" { o.1.abs() } else { o.1 });
    let cor = tri.iter().map(|t| ((t.iter().map(|&i| g.l[i as usize].y).sum::<f32>() / 3.0 < larg) as u8, 0)).collect();
    Pedaco { camada: 0, forma, n: g.n.clone(), p: g.p.clone(), classe: vec![Some(Classe::Enfeite); tri.len()], mecha: vec![mecha; tri.len()], tri, cor: Cor::Tri(Arc::new(cor)), corpo: false, aba: (f.aba > 0.0).then(|| (g.p.iter().map(|p| p.y).sum::<f32>() / g.p.len().max(1) as f32, f.aba.min(60.0).to_radians())) }
}

/// Onde a reta que sai da origem na direção `d` cruza estes triângulos pela última vez (0 = não cruza).
fn ultimo_cruzamento(d: Vec3, tris: &[[Vec3; 3]]) -> f32 {
    let mut longe = 0.0f32;
    for [a, b, e] in tris {
        let (u, v) = (*b - *a, *e - *a);
        let h = d.cross(v);
        let det = u.dot(h);
        if det.abs() < 1e-6 {
            continue;
        }
        let s = -*a;
        let x = s.dot(h) / det;
        let k = s.cross(u);
        let y = d.dot(k) / det;
        if x >= -0.01 && y >= -0.01 && x + y <= 1.01 {
            longe = longe.max(v.dot(k) / det);
        }
    }
    longe
}

/// Parte em quatro cada triângulo que traz pontos novos para o meio das suas arestas.
fn dividir(q: &mut Pedaco, meios: &[Option<[Vec3; 3]>]) {
    let Cor::Tri(cor) = &mut q.cor else { return };
    let cor = Arc::make_mut(cor);
    for (j, m) in meios.iter().enumerate().filter_map(|(j, m)| m.map(|m| (j, m))) {
        let [a, b, c] = q.tri[j];
        let k = q.p.len() as u32;
        for (m, (x, y)) in m.iter().zip([(a, b), (b, c), (c, a)]) {
            q.p.push(*m);
            q.n.push((q.n[x as usize] + q.n[y as usize]).normalize_or(Vec3::Z));
        }
        q.tri[j] = [k, k + 1, k + 2];
        for t in [[a, k, k + 2], [k, b, k + 1], [k + 2, k + 1, c]] {
            q.tri.push(t);
            q.classe.push(q.classe[j]);
            q.mecha.push(q.mecha[j]);
            cor.push(cor[j]);
        }
    }
}

/// Chapéu e elmo amassam o cabelo: nenhum ponto dele passa da peça que o cobre, olhando do meio do crânio.
/// `olhos`: altura da linha dos olhos; `w`: meia largura do rosto.
pub fn amassar(pecas: &mut [Pedaco], olhos: f32, w: f32) {
    let c = Vec3::new(0.0, olhos + MEIO.y * w, 0.0);
    let em_volta = |q: &Pedaco, t: &[u32; 3]| t.map(|i| q.p[i as usize] - c);
    let tampa: Vec<[Vec3; 3]> = pecas.iter().filter(|q| !q.corpo).flat_map(|q| q.tri.iter().map(|t| em_volta(q, t)).collect::<Vec<_>>()).collect();
    if tampa.is_empty() {
        return;
    }
    // O crânio desta cabeça, já com a forma da raça: o do anão é mais largo e mais baixo que o de base.
    let pele: Vec<[Vec3; 3]> = pecas.iter().filter(|q| q.corpo).flat_map(|q| q.tri.iter().zip(&q.classe).filter(|(_, k)| **k == Some(Classe::Face)).map(|(t, _)| em_volta(q, t)).collect::<Vec<_>>()).collect();
    let aperta = |p: Vec3| {
        let v = p - c;
        let r = v.length();
        let d = v / r.max(1e-3);
        let longe = ultimo_cruzamento(d, &tampa);
        if longe <= 0.0 || r <= longe - 0.10 * w {
            return p;
        }
        let cranio = ultimo_cruzamento(d, &pele);
        // O que fica por dentro da cabeça (o fundo do chapéu) não aperta nada.
        if longe <= 0.92 * cranio {
            return p;
        }
        // Chapéu menor que a cabeça: melhor cabelo à mostra que careca.
        c + d * (longe - 0.10 * w).max(cranio * 1.04).min(r)
    };
    for q in pecas.iter_mut().filter(|q| q.corpo && q.classe.contains(&Some(Classe::Cabelo))) {
        q.p.par_iter_mut().for_each(|p| *p = aperta(*p));
        // Um triângulo com as pontas dentro ainda pode cortar o canto entre a copa e a aba: ali ele se divide.
        for _ in 0..2 {
            let meios: Vec<Option<[Vec3; 3]>> = q.tri.par_iter().map(|t| {
                let m = [0, 1, 2].map(|i| (q.p[t[i] as usize] + q.p[t[(i + 1) % 3] as usize]) * 0.5);
                let a = m.map(aperta);
                (0..3).any(|i| a[i].distance_squared(m[i]) > (0.02 * w).powi(2)).then_some(a)
            }).collect();
            dividir(q, &meios);
        }
    }
}

/// Centro de uma forma da cabeça, para saber se ela é rígida ou solta.
pub fn rigida(f: &Forma) -> bool {
    // Aro no ar sobre a cabeça: desenhado com ela viraria só contorno.
    f.mola <= 0.0 && !(f.solta && f.fino) && f.ossos.iter().all(|o| o == "head") && v3(f.gira).is_finite()
}
