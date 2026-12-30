//! Ficha JSON do personagem volumétrico: formas simples presas aos ossos.
//! Medidas em pixels nativos; x = esquerda do personagem, y = para cima, z = para a frente.

use crate::cabeca3d::Cabeca3D;
use crate::figura::{Contorno, Vulto};
use pf_core::{Palette, Res};
use pf_motion::{Bone, Vec3};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

fn um() -> f32 {
    1.0
}
fn dois() -> f32 {
    2.0
}
fn tampas() -> [f32; 2] {
    [1.0, 1.0]
}
fn zero(v: &f32) -> bool {
    *v == 0.0
}

/// Proporções em comprimentos de perna (do quadril ao chão).
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Corpo {
    pub quadril: f32,
    pub espinha: f32,
    pub peito: f32,
    pub cabeca: f32,
    pub ombro: f32,
    pub braco: f32,
    pub antebraco: f32,
    pub mao: f32,
}
impl Default for Corpo {
    fn default() -> Self {
        Corpo { quadril: 0.11, espinha: 0.30, peito: 0.30, cabeca: 0.36, ombro: 0.21, braco: 0.34, antebraco: 0.29, mao: 0.08 }
    }
}

/// Desenho pixel a pixel colado na frente (z+) de uma forma: rosto, emblema, fivela.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decalque {
    /// Uma linha de texto por linha de pixels; '.' = nada, 1-9a-z = índice da paleta (a = 10).
    pub grade: Vec<String>,
    /// Centro do desenho no referencial da forma (x, y). Em `pano`, saia e tubo, y conta da ponta de baixo.
    #[serde(default)]
    pub em: [f32; 2],
}

/// Desenho repetido, sempre em pixels inteiros: não treme quando a peça se mexe.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Textura {
    /// malha | escama | pelo; ou, na cor da `orla`: listras (iguais), faixas (risco fino a cada passo) e tigre
    pub tipo: String,
    /// Tamanho do desenho em px: 2 na malha, 4 ou 5 na escama, a largura da faixa nas listras.
    pub passo: f32,
}

/// Cabeça desenhada à mão em cada direção, no lugar das formas da cabeça.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CabecaPintada {
    /// Formas que o desenho substitui: somem da imagem, mas continuam fazendo sombra no corpo.
    pub formas: Vec<String>,
    /// Chaves: `s` (de frente), `se`, `e`, `ne`, `n` (de costas), `no`, `o`, `so` e `cima` (alto da
    /// cabeça, testa para baixo). Faltando um lado, sai o outro espelhado; faltando os dois, as formas.
    pub vistas: BTreeMap<String, Vista>,
    /// Olhos fechados, pintados por cima da vista de mesmo nome: dano, morte e piscada.
    #[serde(default)]
    pub fechados: BTreeMap<String, Vista>,
    /// Formas que passam na frente do desenho em cada vista: o rabo de cavalo visto de costas.
    #[serde(default)]
    pub na_frente: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vista {
    /// Um caractere por pixel, como no decalque.
    pub grade: Vec<String>,
    /// Coluna e linha do desenho que caem na base do pescoço (começo do osso `head`). Na vista `cima`,
    /// as que caem no meio da cabeça.
    pub em: [f32; 2],
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Forma {
    pub nome: String,
    /// tubo | elipsoide | caixa | figura | facetas | saia | pano
    pub tipo: String,
    /// `tubo`: percorre os ossos na ordem. Demais: o primeiro osso carrega a forma.
    pub ossos: Vec<String>,
    /// `tubo` com caminho próprio (no referencial do primeiro osso). `pano`: linha central, do topo à barra.
    #[serde(default)]
    pub caminho: Vec<[f32; 3]>,
    /// [t 0..1, raio x, raio z] ao longo do tubo/saia; em `pano`, [t, meia largura, quanto abraça o corpo (0 = quase reto, 0.9 = até o lado)].
    #[serde(default)]
    pub perfil: Vec<[f32; 3]>,
    #[serde(default)]
    pub centro: [f32; 3],
    #[serde(default)]
    pub tamanho: [f32; 3],
    /// `figura`: desenho plano em px, no plano XY do osso, com o lado chato para +Z. Contorno dentro de contorno é
    /// furo.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contornos: Vec<Contorno>,
    /// `figura`: como o desenho ganha corpo. Padrão {"fofo": 0.8}.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vulto: Option<Vulto>,
    /// `figura`: só a frente (+Z) tem relevo, e atrás ela é plana: escudo, medalha, máscara.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub chato: bool,
    /// `facetas`: faces planas [[[x, y, z]...], tom a mais ou a menos].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub faces: Vec<(Vec<[f32; 3]>, f32)>,
    /// `facetas`: 0 = a luz desenha as faces; 1 = só o tom de cada uma.
    #[serde(default, skip_serializing_if = "zero")]
    pub liso: f32,
    /// Rotação em graus (x, y, z). Vale para elipsoide, caixa, figura, facetas e tubo com `caminho` (em torno do osso).
    #[serde(default)]
    pub gira: [f32; 3],
    pub rampa: String,
    /// Clareia (+) ou escurece (−) a forma toda: 0.1 é cerca de meio degrau.
    #[serde(default)]
    pub tom: f32,
    /// 0 = fosco, 1 = metal polido.
    #[serde(default)]
    pub metal: f32,
    /// Expoente da seção: 2 = elipse, 4 = quase caixa.
    #[serde(default = "dois")]
    pub quina: f32,
    /// Quantidade e profundidade (px) das dobras do tecido.
    #[serde(default)]
    pub dobras: f32,
    #[serde(default)]
    pub funda: f32,
    /// 0 = rígido; 1 = tecido bem solto (molas).
    #[serde(default)]
    pub mola: f32,
    /// Quantos graus o tecido solto pode se afastar da posição de repouso no osso; 0 = sem limite.
    #[serde(default)]
    pub prende: f32,
    /// Fechamento das pontas do tubo: 1 = arredondada, 0 = cortada.
    #[serde(default = "tampas")]
    pub tampa: [f32; 2],
    /// Flutua de propósito (auréola, pedra que orbita): não precisa encostar no corpo.
    #[serde(default)]
    pub solta: bool,
    /// Orla de outra rampa: (rampa, largura em px). Em tubo, largura negativa conta da ponta final.
    #[serde(default)]
    pub orla: Option<(String, f32)>,
    #[serde(default)]
    pub decalque: Option<Decalque>,
    /// Desenho que se repete na superfície: cota de malha, escamas, pelo ou listras.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub textura: Option<Textura>,
    /// Peça estreita (haste, lâmina, cordão): não some entre dois pixels.
    #[serde(default)]
    pub fino: bool,
    /// Cria a cópia do outro lado (troca _l por _r e inverte x).
    #[serde(default)]
    pub espelha: bool,
    /// Peça larga e chata presa à cabeça, como aba de chapéu: graus a mais em que ela é vista de cima.
    /// Com `cabeca_3d` o rosto é desenhado de frente, e sem isto a aba vira uma linha. 14 a 20 é o comum.
    #[serde(default)]
    pub aba: f32,
    /// Só existe nestas ações; vale o começo do nome ("attack" = todos os ataques). Vazio = em todas.
    #[serde(default)]
    pub acoes: Vec<String>,
    /// Arma de tiro: "corda" = o meio do caminho vai com a outra mão até o disparo; "municao" = some no disparo.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tiro: String,
    /// Peça vestida: ganha do corpo quando os dois ficam a menos disto (px).
    #[serde(skip)]
    pub frente: f32,
    /// Não aparece na imagem, só faz sombra: há um desenho no lugar dela.
    #[serde(skip)]
    pub oculta: bool,
    /// O que a mão segura: a linha de contorno passa por fora, como nos ícones. Por dentro ela comeria a lâmina.
    #[serde(skip)]
    pub por_fora: bool,
}
impl Forma {
    /// Segura-se na mão e tem grossura para levar contorno: corda de arco e linha de pesca são só um risco.
    fn na_mao(&self) -> bool {
        self.ossos.first().is_some_and(|o| o.starts_with("weapon")) && !(self.tipo == "tubo" && self.perfil.iter().all(|p| p[1].max(p[2]) < 0.6))
    }
}

/// Fogo, orbe ou clarão de tiro, com luz própria.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vivo {
    /// chama | orbe | disparo (o clarão na boca da arma, só na hora do tiro; aponta para +Y do osso)
    pub tipo: String,
    pub osso: String,
    pub em: [f32; 3],
    /// Pixels acima do ponto, sempre na vertical da tela (a chama não gira com a mão).
    #[serde(default)]
    pub acima: f32,
    pub raio: f32,
    pub rampa: String,
    /// Rampa usada nas superfícies que recebem esta luz, alcance em px e força.
    #[serde(default)]
    pub ilumina: Option<(String, f32, f32)>,
    /// Só existe nestas ações, como em `Forma::acoes`.
    #[serde(default)]
    pub acoes: Vec<String>,
}

/// Braço que mantém uma pose (segurando algo) enquanto o corpo anda.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Segura {
    /// Direções do braço e do antebraço no referencial do peito.
    pub braco: [f32; 3],
    pub antebraco: [f32; 3],
    #[serde(default)]
    pub arma: Option<[f32; 3]>,
    #[serde(default = "um")]
    pub peso: f32,
    /// Em cada direção, a lâmina mostra o lado chato e o punho se inclina só onde a arma sumiria ou taparia o
    /// rosto. Sem nada escrito, vale para armas e não para o que é largo como um escudo; `false` deixa como está
    /// escrito e `true` vira sempre.
    #[serde(default)]
    pub vira: Option<bool>,
    /// O que acompanha o olhar: "fio", "arco", "cano" ou "besta".
    #[serde(default, skip_serializing_if = "Aponta::e_fio")]
    pub aponta: Aponta,
    /// Outra pose em certas ações. A chave é o começo do nome: "attack" vale para todos os ataques.
    #[serde(default)]
    pub acoes: BTreeMap<String, PoseBraco>,
    /// Arma de duas mãos: onde a outra mão segura, no referencial da arma (+Y é a ponta), em pernas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outra: Option<[f32; 3]>,
    /// A outra mão só ajuda nos golpes: à espera, basta uma, como quem monta guarda com a lança em pé.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub outra_so_no_golpe: bool,
}

/// O que, numa arma, acompanha o olhar de quem a segura.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Aponta {
    /// O lado que corta.
    #[default]
    Fio,
    /// Arco: a madeira para fora e para baixo, a corda do lado do corpo.
    Arco,
    /// Arma de fogo: o cano, com o gatilho para baixo.
    Cano,
    /// Besta: a ponta do virote, com a corda à vista.
    Besta,
}
impl Aponta {
    pub fn e_fio(&self) -> bool {
        *self == Aponta::Fio
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PoseBraco {
    pub braco: [f32; 3],
    pub antebraco: [f32; 3],
    #[serde(default)]
    pub arma: Option<[f32; 3]>,
    #[serde(default = "um")]
    pub peso: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Modelo {
    pub nome: String,
    /// Comprimento da perna em pixels nativos: define o tamanho do personagem.
    pub perna: f32,
    #[serde(default)]
    pub corpo: Corpo,
    /// {"colors": ["#..."], "ramps": [{"name","idx"}]}
    pub paleta: Value,
    /// Rampa que mostra a cor do contorno externo (usa o tom mais escuro).
    #[serde(default)]
    pub contorno: String,
    pub formas: Vec<Forma>,
    /// Cabeça criada por descrição: raça, olhos, orelhas, cabelo, barba.
    #[serde(default)]
    pub cabeca_3d: Option<Cabeca3D>,
    #[serde(default)]
    pub cabeca_pintada: Option<CabecaPintada>,
    #[serde(default)]
    pub vivos: Vec<Vivo>,
    #[serde(default)]
    pub segura_l: Option<Segura>,
    #[serde(default)]
    pub segura_r: Option<Segura>,
    /// Índice da cor da sombra no chão (0 = sem sombra).
    #[serde(default)]
    pub sombra: u8,
    /// Ações que lançam magia usam a mão esquerda.
    #[serde(default)]
    pub conjura_l: bool,
    /// Luz de preenchimento, de 0 a 0.6: clareia o que está virado para a câmera. Padrão 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preenche: Option<f32>,
    /// Quanto uma parte do corpo escurece a outra ao fazer sombra, de 0 a 1. Padrão 0.85.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sombra_propria: Option<f32>,
    /// Rastro que a arma deixa no golpe: vazio = lua de aço; "pancada" = riscos finos, de arma sem corte; ou
    /// "fogo", "gelo", "raio", "arcano", "aura", "fumaca"; "nao" = sem rastro.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rastro: String,
    /// O que "attack" e "attack_2" querem dizer para este personagem: attack_axe, attack_spear. Padrão: attack_sword.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub golpes: Vec<String>,
}

/// Uma peça com `acoes` só existe nelas: a espada no ataque de espada, o arco no de arco.
pub fn na_acao(acoes: &[String], acao: &str) -> bool {
    acoes.is_empty() || acoes.iter().any(|p| acao.starts_with(p.as_str()))
}

/// Tira campos vazios e arredonda as medidas.
fn limpar(v: &mut Value) {
    match v {
        Value::Object(m) => {
            m.values_mut().for_each(limpar);
            m.retain(|_, x| !(x.is_null() || *x == "" || x.as_object().is_some_and(|o| o.is_empty()) || x.as_array().is_some_and(|a| a.is_empty())));
        }
        Value::Array(a) => a.iter_mut().for_each(limpar),
        Value::Number(n) if n.is_f64() => {
            // Medida em px: centésimos. Proporção (menor que 1): décimos de milésimo.
            let x = n.as_f64().unwrap_or(0.0);
            let k = if x.abs() < 1.0 { 1e4 } else { 1e2 };
            *v = Value::from((x * k).round() / k);
        }
        _ => {}
    }
}

fn troca(n: &str) -> String {
    if let Some(b) = n.strip_suffix("_l") {
        format!("{b}_r")
    } else if let Some(b) = n.strip_suffix("_r") {
        format!("{b}_l")
    } else {
        n.to_string()
    }
}

/// Rampas das formas com textura.
pub(crate) fn com_trama(formas: &[Forma]) -> impl Iterator<Item = &str> {
    formas.iter().filter(|f| f.textura.is_some()).map(|f| f.rampa.as_str())
}

impl Modelo {
    pub fn load(p: &std::path::Path) -> Res<Modelo> {
        let m: Modelo = serde_json::from_value(pf_core::io::read_json(p)?).map_err(|e| format!("{}: {e}", p.display()))?;
        m.validar().map_err(|e| format!("{}: {e}", p.display()))?;
        Ok(m)
    }

    pub fn palette(&self) -> Res<Palette> {
        Ok(Palette::from_json(&self.paleta)?.com_trama(com_trama(&self.formas)))
    }

    pub fn validar(&self) -> Res<()> {
        let pal = self.palette()?;
        if !(6.0..=400.0).contains(&self.perna) {
            return Err("perna: use de 6 a 400 px".into());
        }
        let rampa = |n: &str| if pal.ramps.iter().any(|r| r.name == n && !r.idx.is_empty()) { Ok(()) } else { Err(format!("rampa '{n}' não existe na paleta")) };
        let cores = |g: &[String]| match g.iter().flat_map(|l| l.chars()).find(|&c| c != '.' && c != ' ' && !(1..pal.colors.len()).contains(&(c.to_digit(36).unwrap_or(99) as usize))) {
            Some(c) => Err(format!("usa '{c}', que não é cor da paleta (1 a {}; a = 10, b = 11...)", pal.colors.len() - 1)),
            None => Ok(()),
        };
        if let Some(c) = &self.cabeca_3d {
            c.validar(&rampa)?;
            if self.cabeca_pintada.is_some() {
                return Err("use cabeca_3d ou cabeca_pintada, não as duas".into());
            }
            if let Some(f) = self.formas.iter().find(|f| f.decalque.is_some() && crate::cabeca3d::rigida(f)) {
                return Err(format!("forma '{}': decalque em peça da cabeça não aparece com cabeca_3d; faça o detalhe com uma forma pequena", f.nome));
            }
        }
        if let Some(c) = &self.cabeca_pintada {
            let e = |m: String| format!("cabeca_pintada: {m}");
            let nomes: Vec<String> = self.abertas().into_iter().map(|f| f.nome).collect();
            if let Some(n) = c.formas.iter().chain(c.na_frente.values().flatten()).find(|n| !nomes.contains(n)) {
                return Err(e(format!("não existe forma '{n}'")));
            }
            let vista = |k: &str| k == "cima" || crate::DIRECOES.iter().any(|d| d.0 == k);
            if let Some(k) = c.vistas.keys().chain(c.fechados.keys()).chain(c.na_frente.keys()).find(|k| !vista(k)) {
                return Err(e(format!("vista '{k}' desconhecida; use s, se, e, ne, n, no, o, so ou cima")));
            }
            if let Some(k) = c.fechados.keys().find(|k| !c.vistas.contains_key(*k)) {
                return Err(e(format!("fechados '{k}' não tem a vista de olhos abertos")));
            }
            for (k, v) in c.vistas.iter().chain(&c.fechados) {
                cores(&v.grade).map_err(|m| e(format!("vista '{k}' {m}")))?;
            }
        }
        for f in &self.formas {
            let e = |m: String| format!("forma '{}': {m}", f.nome);
            if !matches!(f.tipo.as_str(), "tubo" | "elipsoide" | "caixa" | "figura" | "facetas" | "saia" | "pano") {
                return Err(e(format!("tipo '{}' desconhecido; use tubo, elipsoide, caixa, figura, facetas, saia ou pano", f.tipo)));
            }
            if f.tipo == "figura" && (f.contornos.is_empty() || f.contornos.iter().any(|c| c.pontos().len() < 3)) {
                return Err(e("figura precisa de 'contornos' com 3 pontos ou mais".into()));
            }
            if f.tipo == "facetas" && (f.faces.is_empty() || f.faces.iter().any(|l| l.0.len() < 3)) {
                return Err(e("facetas precisa de 'faces' com 3 cantos ou mais".into()));
            }
            if f.ossos.is_empty() {
                return Err(e("sem ossos".into()));
            }
            for b in &f.ossos {
                Bone::parse(b).ok_or_else(|| e(format!("osso '{b}' não existe")))?;
            }
            rampa(&f.rampa).map_err(e)?;
            if let Some((r, _)) = &f.orla {
                rampa(r).map_err(e)?;
            }
            let gira = matches!(f.tipo.as_str(), "elipsoide" | "caixa" | "figura" | "facetas") || (f.tipo == "tubo" && f.caminho.len() >= 2);
            if f.gira != [0.0; 3] && !gira {
                return Err(e("'gira' só vale em elipsoide, caixa, figura, facetas e tubo com caminho; aqui, gire os pontos do caminho".into()));
            }
            if let Some(d) = &f.decalque {
                cores(&d.grade).map_err(|m| e(format!("decalque {m}")))?;
            }
            if let Some(t) = &f.textura {
                if !matches!(t.tipo.as_str(), "malha" | "escama" | "pelo" | "listras" | "faixas" | "tigre") {
                    return Err(e(format!("textura '{}' desconhecida; use malha, escama, pelo, listras, faixas ou tigre", t.tipo)));
                }
                if matches!(t.tipo.as_str(), "listras" | "faixas" | "tigre") && f.orla.is_none() {
                    return Err(e("listras usam a cor da orla: preencha orla (largura 0 = só as listras)".into()));
                }
            }
            if matches!(f.tipo.as_str(), "tubo" | "saia" | "pano") && f.perfil.len() < 2 {
                return Err(e("perfil precisa de 2 pontos ou mais".into()));
            }
            if matches!(f.tipo.as_str(), "saia" | "pano") && f.caminho.len() < 2 {
                return Err(e("caminho precisa de 2 pontos ou mais".into()));
            }
            if !matches!(f.tiro.as_str(), "" | "corda" | "municao") {
                return Err(e(format!("tiro '{}' desconhecido; use corda ou municao", f.tiro)));
            }
            if f.tiro == "corda" && (f.tipo != "tubo" || f.caminho.len() < 3) {
                return Err(e("tiro corda precisa de tubo com 3 pontos ou mais no caminho: ponta, meio, ponta".into()));
            }
            if matches!(f.tipo.as_str(), "elipsoide" | "caixa") && f.tamanho.iter().any(|&v| v <= 0.0) {
                return Err(e("tamanho precisa de 3 raios positivos".into()));
            }
        }
        if !self.contorno.is_empty() {
            rampa(&self.contorno).map_err(|e| format!("contorno: {e}"))?;
        }
        if self.sombra as usize >= pal.colors.len() {
            return Err(format!("sombra: a paleta vai até o índice {}", pal.colors.len() - 1));
        }
        for (n, s) in [("segura_l", &self.segura_l), ("segura_r", &self.segura_r)] {
            let Some(s) = s else { continue };
            let nulo = |v: &[f32; 3]| v3(*v).length() < 1e-3;
            let ruim = |b, a, w: &Option<[f32; 3]>| nulo(b) || nulo(a) || w.as_ref().is_some_and(nulo);
            if ruim(&s.braco, &s.antebraco, &s.arma) || s.acoes.values().any(|p| ruim(&p.braco, &p.antebraco, &p.arma)) {
                return Err(format!("{n}: braco, antebraco e arma são direções; [0,0,0] não aponta para lugar nenhum"));
            }
        }
        for v in &self.vivos {
            if !matches!(v.tipo.as_str(), "chama" | "orbe" | "disparo") {
                return Err(format!("vivo: tipo '{}' desconhecido; use chama, orbe ou disparo", v.tipo));
            }
            Bone::parse(&v.osso).ok_or_else(|| format!("vivo: osso '{}' não existe", v.osso))?;
            if let Some((r, ..)) = &v.ilumina {
                rampa(r)?;
            }
        }
        Ok(())
    }

    /// O mesmo personagem `k` vezes maior, refeito das formas. `None` quando a cabeça é pintada à mão, pixel a pixel.
    pub fn ampliar(&self, k: f32) -> Option<Modelo> {
        if self.cabeca_pintada.is_some() {
            return None;
        }
        let mut m = self.clone();
        m.perna *= k;
        m.formas.iter_mut().for_each(|f| crate::conjunto::escalar(f, k));
        if let Some(c) = &mut m.cabeca_3d {
            c.altura *= k;
            c.pescoco = c.pescoco.map(|p| p * k);
        }
        for v in &mut m.vivos {
            v.em.iter_mut().chain([&mut v.acima, &mut v.raio]).for_each(|x| *x *= k);
            if let Some(i) = &mut v.ilumina {
                i.1 *= k;
            }
        }
        Some(m)
    }

    /// A ficha em JSON só com o que foge do padrão, para uma pessoa ou IA ler e editar.
    pub fn enxuto(&self) -> Res<Value> {
        let mut v = serde_json::to_value(self).map_err(|e| e.to_string())?;
        let padrao = serde_json::json!({"caminho": [], "perfil": [], "centro": [0.0, 0.0, 0.0], "tamanho": [0.0, 0.0, 0.0], "gira": [0.0, 0.0, 0.0], "tom": 0.0, "metal": 0.0, "quina": 2.0,
            "dobras": 0.0, "funda": 0.0, "mola": 0.0, "prende": 0.0, "tampa": [1.0, 1.0], "orla": null, "decalque": null, "fino": false, "espelha": false, "aba": 0.0, "acoes": []});
        for f in v["formas"].as_array_mut().into_iter().flatten().filter_map(|f| f.as_object_mut()) {
            f.retain(|k, x| padrao.get(k) != Some(x));
        }
        limpar(&mut v);
        Ok(v)
    }

    /// Formas com os espelhos já criados.
    pub fn abertas(&self) -> Vec<Forma> {
        let mut v = vec![];
        for f in &self.formas {
            v.push(Forma { por_fora: f.na_mao(), ..f.clone() });
            if f.espelha {
                let mut g = v[v.len() - 1].clone();
                g.nome = format!("{}_r", f.nome);
                g.ossos = f.ossos.iter().map(|b| troca(b)).collect();
                g.centro[0] = -g.centro[0];
                g.gira[1] = -g.gira[1];
                g.gira[2] = -g.gira[2];
                g.caminho.iter_mut().chain(g.faces.iter_mut().flat_map(|f| &mut f.0)).for_each(|p| p[0] = -p[0]);
                g.contornos.iter_mut().for_each(Contorno::espelhar);
                if let Some(d) = &mut g.decalque {
                    d.em[0] = -d.em[0];
                    d.grade.iter_mut().for_each(|l| *l = l.chars().rev().collect());
                }
                v.push(g);
            }
        }
        v
    }
}

pub fn v3(a: [f32; 3]) -> Vec3 {
    Vec3::new(a[0], a[1], a[2])
}
