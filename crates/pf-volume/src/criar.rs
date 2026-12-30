//! Do pedido ao personagem: raça, porte, roupa, cabeça e arma, em palavras, viram um `Modelo` completo.
//! Cada peça de roupa é uma receita de formas medida no corpo, para servir em anão, elfa ou orc.

use crate::adereco;
use crate::armas::{armar, escudar, ocupar, segundo_golpe, Empunhado};
use crate::cabeca3d::{self, Cabeca3D};
use crate::modelo::{Corpo, Forma, Modelo, Textura, Vivo};
use crate::nomes::{achar, limpar, parecido};
use crate::racas::{self, Materia, Raca};
use crate::tinta;
use pf_core::color::{hex, oklab, parse_hex, Rgb};
use pf_core::Res;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;

/// Uma peça de roupa: só o nome, ou nome com cores.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Item {
    Nome(String),
    Peca {
        peca: String,
        #[serde(default)]
        cor: String,
        #[serde(default)]
        detalhe: String,
    },
}
impl Item {
    /// "capa", "capa:verde" ou "capa:verde:ouro".
    pub fn ler(t: &str) -> Item {
        let v: Vec<&str> = t.split(':').map(|s| s.trim()).collect();
        if v.len() == 1 { Item::Nome(v[0].into()) } else { Item::Peca { peca: v[0].into(), cor: v[1].into(), detalhe: v.get(2).copied().unwrap_or("").into() } }
    }
    /// Nome e cor escritos, mesmo na forma "capa:verde".
    pub fn nome_e_cor(&self) -> Option<(String, String)> {
        let (n, c, _) = self.partes();
        (!n.is_empty()).then_some((n, c))
    }
    pub(crate) fn partes(&self) -> (String, String, String) {
        match self {
            Item::Nome(n) => match Item::ler(n) { Item::Nome(n) => (n, String::new(), String::new()), Item::Peca { peca, cor, detalhe } => (peca, cor, detalhe) },
            Item::Peca { peca, cor, detalhe } => (peca.clone(), cor.clone(), detalhe.clone()),
        }
    }
}

/// O pedido. Tudo é opcional: o que falta sai da raça.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Pedido {
    pub nome: String,
    pub raca: String,
    /// feminino | masculino; vazio = o da raça.
    pub genero: String,
    /// Dos pés ao alto do crânio, em px (padrão: a da raça).
    pub altura: f32,
    /// Quantas cabeças de altura: 3 = cabeçudo, 4 = médio, 6 = realista. 0 = pelo tamanho.
    pub cabecas: f32,
    /// magro | medio | atletico | forte | gordo
    pub porte: String,
    /// Cores por papel: pele, claro (focinho e barriga), cabelo, barba, principal, secundaria, detalhe, couro,
    /// metal, madeira, magia, arma, guarda, cabo, escudo, aro.
    pub cores: BTreeMap<String, String>,
    pub cabelo: String,
    pub franja: String,
    pub barba: String,
    /// Ajuste fino da cabeça: os campos de `cabeca_3d`.
    pub cabeca: Cabeca3D,
    pub roupa: Vec<Item>,
    /// Partes do corpo que a raça tem e este não: cauda, chifres, garras.
    pub sem: Vec<String>,
    /// Na mão direita e na esquerda: um nome do catálogo ou um item descrito em formas, com `na_mao`.
    pub arma: Empunhado,
    pub escudo: Empunhado,
    /// Do que é o risco do golpe: aco, fogo, gelo, raio, arcano ou aura; nao = sem risco.
    pub rastro: String,
}

pub const PORTES: [&str; 8] = ["magro", "medio", "atletico", "forte", "gordo", "esguio", "robusto", "atarracado"];
/// Peças de roupa e o que são.
pub const PECAS: [(&str, &str); 84] = [
    ("camisa", "camisa de manga comprida"),
    ("camiseta", "manga curta, antebraço à mostra"),
    ("regata", "sem manga"),
    ("tunica", "camisa com saia até o meio da coxa e barra colorida"),
    ("robe", "roupa de mago até os pés, mangas largas, faixa na frente"),
    ("vestido", "saia comprida e rodada, manga comprida"),
    ("sobretudo", "casaco aberto na frente até o joelho"),
    ("colete", "colete por cima da camisa"),
    ("cota", "cota de malha de metal, com saiote e meia manga"),
    ("couraca", "armadura de placas no tronco, com gorjal e saiote"),
    ("armadura_couro", "peitoral de couro com tiras e saiote"),
    ("escamas", "peitoral de escamas"),
    ("gola_pele", "gola de pele de bicho nos ombros"),
    ("tabardo", "pano sobre a armadura, na frente e atrás"),
    ("avental", "avental de trabalho"),
    ("cachecol", "cachecol com a ponta solta"),
    ("ombreiras", "ombreiras de metal"),
    ("ombreiras_couro", "ombreiras de couro"),
    ("ombreiras_espinho", "ombreiras de metal com espinhos"),
    ("bracadeiras", "proteção de couro no antebraço"),
    ("manoplas", "luvas de metal"),
    ("luvas", "luvas de pano ou couro"),
    ("calca", "calça comprida"),
    ("calcao", "calção até o joelho"),
    ("saia", "saia ou kilt até o joelho"),
    ("grevas", "placas na coxa, no joelho e na canela"),
    ("botas", "botas de couro até o meio da canela"),
    ("botas_altas", "botas até o joelho, com dobra"),
    ("botas_metal", "sapatos de placas"),
    ("sapatos", "sapatos baixos"),
    ("cinto", "cinto com fivela"),
    ("faixa", "faixa de pano na cintura, com ponta solta"),
    ("bolsa", "bolsinhas no cinto"),
    ("capa", "capa comprida nas costas, com gola"),
    ("capa_curta", "capa até a cintura"),
    ("mochila", "mochila nas costas"),
    ("aljava", "aljava com flechas nas costas"),
    ("asas", "asas de morcego"),
    ("elmo", "elmo aberto, com protetor de nariz"),
    ("elmo_chifres", "elmo aberto com chifres"),
    ("elmo_fechado", "elmo que cobre o rosto, com fenda"),
    ("kabuto", "elmo de samurai, com protetor de nuca e chifres de ouro na frente"),
    ("chapeu_mago", "chapéu pontudo de aba larga"),
    ("chapeu", "chapéu de aba, com fita"),
    ("capuz", "capuz com gola"),
    ("coroa", "coroa de pontas"),
    ("tiara", "tiara fina com gema"),
    ("bandana", "lenço que cobre o alto da cabeça, amarrado atrás"),
    ("faixa_testa", "faixa na testa, com as pontas soltas atrás"),
    ("pena", "pena comprida presa no chapéu ou no cabelo"),
    ("mascara", "pano que cobre nariz e boca"),
    ("tapa_olho", "tapa-olho"),
    ("chifres", "chifres saindo da testa"),
    ("gola_alta", "gola em pé atrás da cabeça, de vampiro ou de rei"),
    ("trapo", "pano rasgado preso na cintura, na frente e atrás"),
    ("asas_pena", "asas de penas, de anjo"),
    ("asas_fada", "dois pares de asas finas, de fada"),
    ("aureola", "aro de luz sobre a cabeça"),
    ("tiras", "pontas soltas de faixa no pulso, na cintura e na nuca"),
    ("elmo_crista", "elmo de legionário ou espartano, com crista e protetor de rosto"),
    ("elmo_alado", "elmo aberto com asas dos lados"),
    ("capacete_campanha", "capacete de campanha, liso, de aba curta"),
    ("capacete_visor", "capacete fechado de visor largo: astronauta, piloto"),
    ("chapeu_bobo", "gorro de bobo da corte, com três pontas e guizos"),
    ("oculos", "óculos de proteção erguidos na testa"),
    ("mascara_corvo", "máscara de bico de médico da peste"),
    ("chifres_touro", "chifres de touro, para os lados e para cima"),
    ("chifres_dragao", "chifres para trás"),
    ("chifres_carneiro", "chifres enrolados"),
    ("crista", "espinhos em fila na cabeça e nas costas"),
    ("antena", "antena e parafusos de robô"),
    ("garras", "garras nas mãos e nos pés"),
    ("cascos", "cascos no lugar dos pés"),
    ("cauda_lobo", "cauda peluda"),
    ("cauda_raposa", "cauda cheia de ponta clara"),
    ("cauda_gato", "cauda fina, de ponta erguida"),
    ("cauda_tigre", "cauda listrada"),
    ("cauda_leao", "cauda fina com tufo na ponta"),
    ("cauda_touro", "cauda caída com tufo na ponta"),
    ("cauda_lagarto", "cauda grossa que chega ao chão"),
    ("cauda_rato", "cauda fina e comprida"),
    ("cauda_coelho", "pompom"),
    ("cauda_pena", "cauda de penas"),
    ("cauda_demonio", "cauda fina com ponta de seta"),
];
/// Nomes de cor aceitos além de #rrggbb.
pub const CORES: [(&str, &str); 44] = [
    ("branco", "#e8ecf4"), ("preto", "#34323e"), ("cinza", "#8a8f9c"), ("cinza_escuro", "#555a68"), ("vermelho", "#c23a3a"), ("vinho", "#7d2740"), ("laranja", "#e07a30"), ("amarelo", "#edc443"), ("ouro", "#e8b040"), ("dourado", "#e8b040"), ("bronze", "#b5793a"), ("cobre", "#c06a42"), ("prata", "#c0c9d8"), ("aco", "#a9b6c8"), ("ferro", "#8b94a4"),
    ("verde", "#3f8f4a"), ("verde_escuro", "#2d6142"), ("verde_claro", "#8cc152"), ("oliva", "#7d8043"), ("ciano", "#3db6b4"), ("turquesa", "#2f9c95"), ("azul", "#3a62b0"), ("azul_escuro", "#2f3f7a"), ("azul_claro", "#7db4e4"), ("roxo", "#7348a8"), ("lilas", "#ab8ad8"), ("rosa", "#e07aa8"), ("magenta", "#b83a86"),
    ("marrom", "#80502f"), ("marrom_escuro", "#563524"), ("couro", "#94613a"), ("bege", "#d8bd92"), ("creme", "#f0dfbc"), ("madeira", "#96683c"), ("osso", "#e4dcc0"),
    ("clara", "#f7cfae"), ("rosada", "#f5bfa4"), ("media", "#e0a77c"), ("morena", "#b97a50"), ("escura", "#84523a"), ("negra", "#5f3b30"), ("ruivo", "#cc5a2c"), ("loiro", "#ecc65a"), ("castanho", "#86532f"),
];

/// Cor pelo nome ou em #rrggbb.
pub fn cor(c: &str) -> Res<Rgb> {
    let n = achar(c, &CORES.map(|x| x.0));
    CORES.iter().find(|x| Some(x.0) == n).and_then(|x| parse_hex(x.1)).or_else(|| parse_hex(c.trim())).ok_or_else(|| format!("cor '{c}' desconhecida; use #rrggbb ou um destes nomes: {}", CORES.map(|x| x.0).join(", ")))
}

/// Nome de uma cor da lista, ou #rrggbb.
pub(crate) fn nome_da_cor(c: Rgb) -> String {
    let h = hex(c);
    CORES.iter().find(|x| x.1 == h).map_or(h.clone(), |x| x.0.to_string())
}

/// Medidas do corpo em px.
pub(crate) struct Med {
    /// Perna.
    pub p: f32,
    /// Perna de um corpo comum da mesma altura: mede armas e escudos, iguais para anão e elfo.
    pub q: f32,
    /// Meia largura do rosto, altura da linha dos olhos e do alto do crânio acima da junta da cabeça.
    pub w: f32,
    pub olho: f32,
    pub topo: f32,
    pub esp: f32,
    pub pei: f32,
    pub braco: f32,
    pub ante: f32,
    pub mao: f32,
    pub omb: f32,
    /// Meia largura e meia profundidade do peito, da cintura e do quadril.
    pub pt: (f32, f32),
    pub ct: (f32, f32),
    pub qd: (f32, f32),
    /// Do meio do quadril à junta da coxa.
    pub jx: f32,
    /// Raio do braço, do antebraço, da coxa e da canela.
    pub br: f32,
    pub ab: f32,
    pub cx: f32,
    pub cn: f32,
    /// Quanto a barriga passa da cintura para a frente.
    pub barriga: f32,
}

/// Mesa de costura: junta formas, rampas e o que mais a roupa pede.
pub(crate) struct Atelie {
    pub m: Med,
    pub formas: Vec<Forma>,
    pub rampas: Vec<(String, Rgb, f32)>,
    pub vivos: Vec<Vivo>,
    pub cores: BTreeMap<String, Rgb>,
    pub materia: Materia,
}

pub(crate) type P3 = [f32; 3];

impl Atelie {
    /// Rampa para uma cor: a mesma cor usa sempre a mesma rampa.
    pub fn rampa(&mut self, papel: &str, c: Rgb, metal: f32) -> String {
        // "aco" é a rampa do risco do golpe: a peça cor de aço fica com outro nome, para não a escurecer.
        let papel = if papel == "aco" { "aco_da_peca" } else { papel };
        if let Some(r) = self.rampas.iter().find(|r| r.1 == c && (r.2 > 0.0) == (metal > 0.0)) {
            return r.0.clone();
        }
        let mut n = papel.to_string();
        let mut k = 2;
        while self.rampas.iter().any(|r| r.0 == n) {
            n = format!("{papel}_{k}");
            k += 1;
        }
        self.rampas.push((n.clone(), c, metal));
        n
    }
    /// Cor escrita na peça ou a do papel.
    pub fn tinta(&mut self, escrita: &str, papel: &str) -> Res<String> {
        // Papel que ninguém pintou segue o que lhe é mais próximo.
        let reserva = match papel { "arma" => "metal", "escudo" => "principal", "claro" => "pele", p => p };
        let c = if escrita.is_empty() { self.cores.get(papel).copied().unwrap_or_else(|| self.cores[reserva]) } else if let Some(c) = self.cores.get(escrita) { *c } else { cor(escrita)? };
        let fosco = [[0x96, 0x68, 0x3c], [0xe4, 0xdc, 0xc0], [0x80, 0x50, 0x2f]].contains(&c);
        let metal = (matches!(papel, "metal" | "detalhe") || (papel == "arma" && !fosco)) as u8 as f32;
        let nome = if escrita.is_empty() || escrita.starts_with('#') { papel } else { escrita };
        Ok(self.rampa(nome, c, metal))
    }
    /// Cor do friso de uma peça: a de detalhe, ou um tom fechado da própria peça quando as duas se
    /// confundem. Ouro sobre ouro apaga as placas.
    pub fn friso(&mut self, escrita: &str, base: &str) -> Res<String> {
        let Some(b) = self.rampas.iter().find(|r| r.0 == base).map(|r| r.1) else { return self.tinta(escrita, "detalhe") };
        if !escrita.is_empty() || longe(self.cores["detalhe"], b, 1.0) > 0.13 {
            return self.tinta(escrita, "detalhe");
        }
        let [l, c, h] = pf_core::color::oklch(b);
        Ok(self.rampa("friso", pf_core::color::oklch_to_rgb((l - 0.27).max(0.30), c * 0.80, h - 18.0), 1.0))
    }
    pub fn poe(&mut self, f: Forma) -> &mut Forma {
        self.formas.push(f);
        let k = self.formas.len() - 1;
        &mut self.formas[k]
    }
    pub fn tubo(&mut self, nome: &str, ossos: &[&str], rampa: &str, perfil: &[P3]) -> &mut Forma {
        self.poe(Forma { nome: nome.into(), tipo: "tubo".into(), ossos: ossos.iter().map(|o| o.to_string()).collect(), rampa: rampa.into(), perfil: perfil.to_vec(), quina: 2.0, tampa: [1.0, 1.0], espelha: ossos[0].ends_with("_l") && ossos[0] != "weapon_l", ..Default::default() })
    }
    pub fn via(&mut self, nome: &str, osso: &str, rampa: &str, caminho: &[P3], perfil: &[P3]) -> &mut Forma {
        let f = self.tubo(nome, &[osso], rampa, perfil);
        f.caminho = caminho.to_vec();
        f
    }
    pub fn bola(&mut self, nome: &str, osso: &str, rampa: &str, centro: P3, tamanho: P3) -> &mut Forma {
        self.poe(Forma { nome: nome.into(), tipo: "elipsoide".into(), ossos: vec![osso.into()], rampa: rampa.into(), centro, tamanho, quina: 2.0, tampa: [1.0, 1.0], espelha: osso.ends_with("_l") && osso != "weapon_l", ..Default::default() })
    }
    /// Leva pela barriga a faixa que desce o meio do peito, do peito ao cinto; em quem não tem barriga ela já está
    /// inteira.
    pub(crate) fn pela_barriga(&mut self, nome: &str, rampa: &str, meia: f32, g: f32) -> Option<&mut Forma> {
        let m = &self.m;
        if m.barriga <= 0.0 {
            return None;
        }
        // A faixa se curva como a barriga: o quanto ela recua na beirada é a fundura da peça.
        let k = (meia / (m.ct.0 * 0.95 + g)).min(0.98);
        let funda = 0.7 + (m.ct.1 * 0.60 + m.barriga + g) * (1.0 - (1.0 - k * k).sqrt());
        let l: Vec<P3> = (0..7).map(|i| { let y = m.esp * 1.12 + (m.p * 0.11 - m.esp * 1.12) * i as f32 / 6.0; [0.0, y, m.barriga_em(y, g) + 0.5 - funda] }).collect();
        Some(self.via(nome, "spine", rampa, &l, &[[0.0, meia, funda], [1.0, meia, funda]]))
    }
    pub fn caixa(&mut self, nome: &str, osso: &str, rampa: &str, centro: P3, tamanho: P3) -> &mut Forma {
        let f = self.bola(nome, osso, rampa, centro, tamanho);
        f.tipo = "caixa".into();
        f
    }
    /// Saia do quadril até `ate` (fração da perna), com roda `abre` vezes a do quadril.
    pub fn saia(&mut self, nome: &str, rampa: &str, de: f32, ate: f32, folga: f32, abre: f32, dobras: f32) -> &mut Forma {
        let (p, (qx, qz)) = (self.m.p, self.m.qd);
        let meio = (de - ate) * 0.5;
        self.poe(Forma {
            nome: nome.into(),
            tipo: "saia".into(),
            ossos: vec!["hips".into()],
            rampa: rampa.into(),
            caminho: vec![[0.0, de * p, 0.0], [0.0, meio * p, -0.005 * p], [0.0, -ate * p, -0.015 * p]],
            perfil: vec![[0.0, qx * 0.97 + folga, qz * 0.97 + folga], [0.35, qx * (1.0 + (abre - 1.0) * 0.5) + folga, qz * (1.0 + (abre - 1.0) * 0.6) + folga], [1.0, qx * abre + folga, qz * (abre * 1.08) + folga]],
            quina: 2.0,
            tampa: [1.0, 1.0],
            dobras,
            funda: if dobras > 0.0 { (p * 0.02).max(0.5) } else { 0.0 },
            mola: 0.45,
            ..Default::default()
        })
    }
    pub fn pano(&mut self, nome: &str, osso: &str, rampa: &str, caminho: &[P3], perfil: &[P3], mola: f32) -> &mut Forma {
        self.poe(Forma { nome: nome.into(), tipo: "pano".into(), ossos: vec![osso.into()], rampa: rampa.into(), caminho: caminho.to_vec(), perfil: perfil.to_vec(), mola, quina: 2.0, tampa: [1.0, 1.0], ..Default::default() })
    }
    /// Tronco: um tubo pela coluna, `f` px mais largo que o corpo, entre as frações `a` e `b`.
    pub fn tronco(&mut self, nome: &str, rampa: &str, f: f32) -> &mut Forma {
        let m = &self.m;
        let l = [[0.0, m.ct.0 * 1.04 + f, m.ct.1 * 1.04 + f], [0.25, m.ct.0 + f, m.ct.1 + f], [0.62, m.pt.0 + f, m.pt.1 + f], [0.86, m.pt.0 + f, m.pt.1 * 0.90 + f], [1.0, m.pt.0 * 0.78 + f * 0.6, m.pt.1 * 0.68 + f * 0.6]];
        self.tubo(nome, &["spine", "chest"], rampa, &l)
    }
    /// Manga do ombro até a fração `ate` do braço (1 = cotovelo, 2 = pulso).
    pub fn manga(&mut self, nome: &str, rampa: &str, ate: f32, f: f32, boca: f32) -> &mut Forma {
        let (br, ab, b, a) = (self.m.br + f, self.m.ab + f, self.m.braco, self.m.ante);
        if ate > 1.0 {
            self.tubo(nome, &["arm_l", "forearm_l"], rampa, &[[0.0, br * 0.74, br * 0.80], [0.14, br * 1.04, br * 1.04], [0.45, br * 0.88, br * 0.88], [0.7, (ab + br * 0.4) * 0.72 * (1.0 + (boca - 1.0) * 0.5), ab * (1.0 + (boca - 1.0) * 0.5)], [1.0, ab * 0.86 * boca, ab * 0.86 * boca]])
        } else {
            let _ = a;
            self.via(nome, "arm_l", rampa, &[[0.0, 0.0, 0.0], [0.0, -b * ate * 0.5, 0.0], [0.0, -b * ate, 0.0]], &[[0.0, br * 0.74, br * 0.80], [(0.28 / ate).min(0.6), br * 1.04, br * 1.04], [1.0, br * boca, br * boca]])
        }
    }
}

/// Cores do ofício que o pedido não diz.
pub(crate) const PADRAO: [(&str, &str); 7] = [("principal", "azul"), ("secundaria", "marrom_escuro"), ("detalhe", "ouro"), ("couro", "couro"), ("metal", "aco"), ("madeira", "madeira"), ("magia", "#5ac8e6")];
/// Papéis que só existem quando o pedido ou a raça os pinta.
pub(crate) const SO_DITAS: [&str; 7] = ["claro", "arma", "guarda", "cabo", "escudo", "aro", "enfeite"];

impl Med {
    /// Sem corpo: só a medida das armas e escudos, que depende da altura de quem segura.
    pub(crate) fn de_mao(altura: f32) -> Med {
        let q = altura * 0.42;
        Med { p: q, q, w: q * 0.24, olho: 0.0, topo: 0.0, esp: 0.0, pei: 0.0, braco: 0.0, ante: 0.0, mao: 0.0, omb: 0.0, pt: (0.0, 0.0), ct: (0.0, 0.0), qd: (0.0, 0.0), jx: 0.0, br: 0.0, ab: 0.0, cx: 0.0, cn: 0.0, barriga: 0.0 }
    }
    /// Até onde a barriga chega na frente, `y` px acima do quadril, com `g` px de roupa. Quem não tem devolve 0.
    fn barriga_em(&self, y: f32, g: f32) -> f32 {
        let t = (y - self.esp * 0.42) / (self.esp * 0.78 + g).max(1e-3);
        if self.barriga > 0.0 { self.ct.1 * 0.40 + (self.ct.1 * 0.60 + self.barriga + g) * (1.0 - t * t).max(0.0).sqrt() } else { 0.0 }
    }
    /// Onde passa o pano que cai por cima dela: do ponto mais saído para baixo, reto.
    pub(crate) fn pano_na_barriga(&self, y: f32, g: f32) -> f32 {
        self.barriga_em(y.max(self.esp * 0.42), g)
    }
}

/// Distância para juntar tons. `peso` do matiz e da saturação: acima de 1, azul-claro não vira cinza.
pub(crate) fn longe(a: Rgb, b: Rgb, peso: f32) -> f32 {
    let (a, b) = (oklab(a), oklab(b));
    ((a[0] - b[0]).powi(2) + peso * ((a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2))).sqrt()
}

/// Paleta com uma rampa por cor. Tons a menos de `junta` viram um só, com mais folga nos escuros, que são
/// contorno e sombra. No contorno o matiz conta mais: cabelo prateado não ganha o marrom da pele.
pub(crate) fn paleta(rampas: &[(String, Rgb, f32)], tons: usize, junta: f32, peso: f32) -> (Vec<String>, Vec<serde_json::Value>) {
    let (mut colors, mut cores): (Vec<String>, Vec<Rgb>) = (vec![], vec![]);
    let mut ramps = vec![];
    for (n, c, metal) in rampas {
        let idx: Vec<usize> = tinta::rampa(*c, tons, *metal)
            .iter()
            .enumerate()
            .map(|(k, &c)| {
                let (folga, peso) = if k == 0 { (junta * 2.5, peso.max(2.5)) } else { (junta, peso) };
                let perto = (0..colors.len()).map(|i| (i, longe(cores[i], c, peso))).filter(|x| x.1 < folga).min_by(|a, b| a.1.total_cmp(&b.1));
                perto.map(|x| x.0).unwrap_or_else(|| {
                    colors.push(hex(c));
                    cores.push(c);
                    colors.len() - 1
                }) + 1
            })
            .collect();
        ramps.push(json!({"name": n, "idx": idx}));
    }
    (colors, ramps)
}

/// `cores` como foi escrito → cor por papel e cor por peça de roupa ("capa=vermelho", "olhos=azul").
fn repartir_cores(d: &Pedido, papeis: &[&str]) -> Res<(BTreeMap<String, String>, BTreeMap<&'static str, String>)> {
    let pecas = PECAS.map(|p| p.0);
    let (mut por_papel, mut por_peca) = (BTreeMap::new(), BTreeMap::new());
    for (k, v) in &d.cores {
        let l = limpar(k);
        let k2 = match l.as_str() {
            "roupa" | "primaria" => "principal",
            "secundario" => "secundaria",
            "detalhes" | "borda" | "bordas" => "detalhe",
            "armadura" | "metais" | "armaduras" => "metal",
            "lamina" | "armas" => "arma",
            "cabelos" | "juba" | "crina" => "cabelo",
            "olho" => "olhos",
            "focinho" | "barriga" | "bico" => "claro",
            "cristal" | "orbe" | "feitico" => "magia",
            "borda_do_escudo" | "aro_do_escudo" => "aro",
            "pelo" | "pelagem" | "escama" | "corpo" => "pele",
            l => l,
        };
        if papeis.contains(&k2) || k2 == "olhos" {
            por_papel.insert(k2.to_string(), v.clone());
        } else if let Some(p) = achar(k, &pecas) {
            por_peca.insert(p, v.clone());
        } else {
            return Err(format!("cores: '{k}' não é papel nem peça de roupa. Papéis: olhos, {}. Ou o nome de uma peça que ele veste, como capa=vermelho", papeis.join(", ")));
        }
    }
    Ok((por_papel, por_peca))
}

pub(crate) fn papel(m: &BTreeMap<String, String>, n: &str, padrao: &str) -> Res<Rgb> {
    cor(m.get(n).map_or(padrao, |s| s.as_str())).map_err(|e| format!("cores.{n}: {e}"))
}

/// Personagem pronto: o modelo e as ações que combinam com a arma.
pub struct Criado {
    pub modelo: Modelo,
    /// Quantas cabeças de altura ficou.
    pub cabecas: f32,
    pub acoes: Vec<String>,
}

/// O que cada raça veste quando ninguém diz.
pub(crate) fn roupa_da_raca(raca: &str, mulher: bool) -> &'static [&'static str] {
    racas::raca(raca).map_or(&[], |r| if mulher { feminina(r).roupa } else { r.roupa })
}

/// Cor de pele que a raça tem quando ninguém diz outra.
pub fn pele_da_raca(raca: &str) -> Option<Rgb> {
    racas::raca(raca).and_then(|r| cor(r.pele).ok())
}

/// O que a raça do pedido veste quando ninguém diz a roupa.
pub fn roupa_comum(d: &Pedido) -> Vec<Item> {
    let mulher = matches!(limpar(&d.genero).as_str(), "feminino" | "mulher" | "f");
    roupa_da_raca(&d.raca, mulher).iter().map(|s| Item::ler(s)).collect()
}

/// Pessoa comum, dos pés ao alto da cabeça, em pixels: a medida das folhas de referência. Raças, espécies e o
/// tile padrão do mapa (48) seguem esta escala.
pub const PESSOA: f32 = 110.0;

/// Altura comum de cada raça em pixels, para um elenco feito sem dizer altura sair em escala.
pub fn altura_da_raca(raca: &str) -> f32 {
    racas::raca(raca).map_or(PESSOA, |r| r.altura)
}

/// A mesma raça em corpo de mulher: ombro e braço mais finos, traços mais leves, cabelo comprido.
fn feminina(r: &Raca) -> Raca {
    let mut f = *r;
    match r.nome {
        "humano" | "elfo" => return racas::raca(if r.nome == "elfo" { "elfa" } else { "humana" }).copied().unwrap_or(f),
        "humana" | "elfa" => return f,
        "crianca" => (f.penteado, f.roupa) = (["trancas", "reta", ""], &["vestido:vermelho:branco", "sapatos"]),
        "vampiro" => (f.penteado, f.roupa) = (["longo", "dividida", ""], &["vestido:vinho:preto", "cinto:preto", "capa:preto:vermelho", "gola_alta:preto:vermelho", "sapatos:preto"]),
        "anao" | "gnomo" => f.penteado = ["trancas", "nenhuma", ""],
        "orc" | "troll" => f.penteado = ["rabo", "", ""],
        "goblin" | "ogro" => f.penteado = ["coque", "", ""],
        "demonio" | "halfling" | "morto" => f.penteado = ["longo", "lateral", ""],
        // Leoa não tem juba.
        "leao" => f.penteado = ["careca", "nenhuma", ""],
        _ => {}
    }
    f.altura = (r.altura * 0.97).round();
    f.corpo[0] *= 0.90;
    f.corpo[4] *= 0.90;
    f.curva = r.materia == Materia::Carne && r.nome != "crianca";
    let leve = |v: f32, k: f32| 1.0 + (v - 1.0) * k;
    if r.cara.focinho.is_none() && r.materia == Materia::Carne {
        let c = &mut f.cara.forma;
        (c[0], c[1], c[2], c[5]) = (leve(c[0], 0.5), leve(c[1], 0.4), leve(c[2], 0.35), (c[5] * 1.06).max(0.96));
        f.cara.cenho = "neutra";
        f.cara.boca = if matches!(r.cara.boca, "presas" | "caninos") { r.cara.boca } else { "neutra" };
        f.cara.rubor |= !r.da_pele && r.nome != "vampiro";
    }
    f
}

pub fn criar(d: &Pedido) -> Res<Criado> {
    let achada = racas::raca(&d.raca).ok_or_else(|| format!("raca: '{}' desconhecida; use {}", d.raca, racas::nomes_das_racas().join(", ")))?;
    let mulher = match limpar(&d.genero).as_str() { "" | "masculino" | "homem" | "m" => false, "feminino" | "mulher" | "f" => true, g => return Err(format!("genero: '{g}' desconhecido; use feminino ou masculino")) };
    let ficha = if mulher { feminina(achada) } else { *achada };
    // Ombro, tronco (x tronco padrão), pernas curtas, braço, grossura.
    let (raca, prop) = (ficha.nome, ficha.corpo);
    if !d.porte.is_empty() && !PORTES.contains(&d.porte.as_str()) {
        return Err(format!("porte: '{}' desconhecido; use {}", d.porte, PORTES.join(", ")));
    }
    let porte = if d.porte.is_empty() { ficha.porte } else { d.porte.as_str() };
    // Largura do ombro, da cintura, grossura dos membros e cabeças a mais.
    let (po, pc, pg, pn) = match porte {
        "magro" => (0.90, 0.88, 0.84, 0.0),
        "esguio" => (0.92, 0.88, 0.86, 0.45),
        "atletico" => (1.08, 0.98, 1.08, 0.0),
        "forte" => (1.22, 1.04, 1.24, 0.0),
        "robusto" => (1.20, 1.24, 1.20, 0.0),
        "atarracado" => (1.10, 1.22, 1.14, -0.40),
        "gordo" => (1.06, 1.42, 1.12, 0.0),
        _ => (1.0, 1.0, 1.0, 0.0),
    };
    let curva = ficha.curva;
    let h = if d.altura > 0.0 { d.altura } else { ficha.altura };
    if !(24.0..=600.0).contains(&h) {
        return Err("altura: use de 24 a 600 px".into());
    }
    // Sprite pequeno pede cabeça grande, senão o rosto some.
    // Com menos de 14 px não cabem dois olhos e uma boca.
    let n = if d.cabecas > 0.0 { d.cabecas.clamp(1.7, 8.0) } else { ((2.2 + h / 70.0).clamp(2.6, 3.6) + ficha.cabecas + pn).min(h / 14.0) };
    // 1. Medidas.
    let mut cab = d.cabeca.clone();
    if cab.raca.is_empty() {
        cab.raca = raca.into();
    }
    if mulher && raca != "humana" && raca != "elfa" && cab.raca == raca {
        // A ficha da cabeça só guarda a raça: o que muda na mulher vai escrito.
        let c = &ficha.cara;
        cab.nariz = cab.nariz.or(Some(c.forma[0]));
        cab.queixo = cab.queixo.or(Some(c.forma[1]));
        cab.mandibula = cab.mandibula.or(Some(c.forma[2]));
        cab.olhos.tamanho = cab.olhos.tamanho.or(Some(c.forma[5]));
        cab.rubor = cab.rubor.or(Some(c.rubor));
        if cab.boca.is_empty() {
            cab.boca = c.boca.into();
        }
        if cab.sobrancelha.is_empty() {
            cab.sobrancelha = c.cenho.into();
        }
    }
    let hc = if cab.altura > 0.0 { cab.altura } else { h / n };
    let torso = 0.60 * prop[1] / prop[2];
    let p = (h - hc) / (1.0 + torso + 0.05);
    if p < 6.0 {
        return Err(format!("altura {h:.0} com {n:.1} cabeças não deixa espaço para as pernas: aumente altura ou cabecas"));
    }
    cab.altura = hc;
    cab.pescoco = Some(cab.pescoco.unwrap_or(0.05 * p));
    let (w, olho, topo) = cabeca3d::medidas(&cab, p)?;
    // A largura sai da altura, não da cabeça nem da perna: corpo de sprite é robusto com qualquer proporção.
    // Medido nas folhas de referência: ombros 38%, braço 9%, perna e bota 11% da altura.
    let contido = |x: f32| if x > 1.15 { 1.15 + (x - 1.15) * 0.5 } else { x };
    let osso = if ficha.materia == Materia::Osso { 0.76 } else { 1.0 };
    let omb = 0.137 * h * contido(prop[0]) * po * osso;
    let g = 0.046 * h * contido(prop[4]) * pg * osso;
    let braco = p * torso * 1.10 * prop[3];
    let corpo = Corpo { quadril: (omb * if curva { 0.60 } else { 0.52 } + 0.2) / p, espinha: torso * 0.5, peito: torso * 0.5, cabeca: hc / p, ombro: omb / p, braco: braco * 0.46 / p, antebraco: braco * 0.41 / p, mao: braco * 0.13 / p };
    let m = Med {
        p,
        q: h * 0.42,
        w,
        olho,
        topo,
        esp: corpo.espinha * p,
        pei: corpo.peito * p,
        braco: braco * 0.46,
        ante: braco * 0.41,
        mao: (0.55 * g + 0.028 * p).max(1.6),
        omb,
        pt: (omb * 0.90, omb * 0.62 * if porte == "gordo" { 1.2 } else { 1.0 }),
        ct: (omb * if curva { 0.70 } else { 0.76 } * pc, omb * 0.55 * pc),
        jx: corpo.quadril * p,
        qd: (omb * if curva { 0.88 } else { 0.80 } * (0.5 + 0.5 * pc), omb * 0.62 * (0.5 + 0.5 * pc)),
        br: g,
        ab: g * 0.88,
        cx: g * if porte == "gordo" { 1.80 } else { 1.42 },
        cn: g * if porte == "gordo" { 1.22 } else { 1.10 },
        barriga: if porte == "gordo" { omb * 0.55 * pc * 0.36 } else { 0.0 },
    };
    // 2. Cores.
    let (pele, cabelo) = (ficha.pele, ficha.cabelo);
    let mut cores = BTreeMap::new();
    let (ditas, mut da_peca) = repartir_cores(d, &["pele", "cabelo", "barba"].into_iter().chain(PADRAO.map(|p| p.0)).chain(SO_DITAS).collect::<Vec<_>>())?;
    if let Some(c) = ditas.get("olhos") {
        cab.olhos.cor = hex(cor(c).map_err(|e| format!("cores.olhos: {e}"))?);
    }
    // Azul de aldeão não combina com monstro.
    let principal = ficha.principal;
    // Quem só disse a cor da barba espera o cabelo igual.
    let cabelo = ditas.get("barba").map_or(cabelo, |c| c.as_str());
    for (n, x) in [("pele", pele), ("cabelo", cabelo)].into_iter().chain(PADRAO).map(|(n, x)| (n, if n == "principal" { principal } else { x })) {
        cores.insert(n.to_string(), papel(&ditas, n, x)?);
    }
    cores.insert("barba".into(), papel(&ditas, "barba", &hex(cores["cabelo"]))?);
    if !ficha.claro.is_empty() {
        cores.insert("claro".into(), cor(ficha.claro)?);
    }
    if ditas.contains_key("pele") && ficha.cara.focinho.is_some() {
        // Outra pelagem: o focinho clareia e a crina escurece junto.
        let [l, c, h] = pf_core::color::oklch(cores["pele"]);
        cores.insert("claro".into(), pf_core::color::oklch_to_rgb((l + 0.20).min(0.95), c * 0.55, h));
        if !ditas.contains_key("cabelo") {
            cores.insert("cabelo".into(), pf_core::color::oklch_to_rgb((l - 0.14).max(0.24), c * 0.9, h));
        }
    }
    for n in SO_DITAS.into_iter().filter(|n| ditas.contains_key(*n)) {
        cores.insert(n.into(), papel(&ditas, n, "")?);
    }
    // Lata: a luz do peito e a dos olhos acendem na mesma cor quando ela é dita.
    if let (Materia::Lata | Materia::Pedra, Some(c), true) = (ficha.materia, ditas.get("magia"), cab.olhos.cor.is_empty()) {
        cab.olhos.cor = hex(cor(c)?);
    }
    if ficha.materia == Materia::Pedra && !ditas.contains_key("magia") {
        cores.insert("magia".into(), cor(if cab.olhos.cor.is_empty() { ficha.cara.olho } else { &cab.olhos.cor })?);
    }
    let mut a = Atelie { m, formas: vec![], rampas: vec![], vivos: vec![], cores, materia: ficha.materia };
    let (rp, rc) = (a.tinta("", "pele")?, a.tinta("", "cabelo")?);
    let rb = if a.cores["barba"] == a.cores["cabelo"] { rc.clone() } else { a.tinta("", "barba")? };
    // 3. Cabeça: o que o pedido não diz vem da raça.
    let vazio = |s: &str, p: &str| if s.is_empty() { p.to_string() } else { s.to_string() };
    let [ec, ef, eb] = ficha.penteado;
    let pele_rampa = rp.clone();
    cab.pele = vazio(&cab.pele, &rp);
    if a.cores.contains_key("claro") && cab.claro.is_empty() {
        cab.claro = a.tinta("", "claro")?;
    }
    cab.cabelo.estilo = vazio(&cab.cabelo.estilo, &vazio(&d.cabelo, ec));
    cab.cabelo.franja = vazio(&cab.cabelo.franja, &vazio(&d.franja, if d.cabelo.is_empty() { ef } else { "" }));
    cab.cabelo.rampa = vazio(&cab.cabelo.rampa, &rc);
    cab.barba.estilo = vazio(&cab.barba.estilo, &vazio(&d.barba, eb));
    cab.barba.rampa = vazio(&cab.barba.rampa, &rb);
    if raca == "elfa" && cab.cabelo.mechas.is_none() && cab.cabelo.estilo == "coque" {
        cab.cabelo.mechas = Some(true);
    }
    if matches!(cab.cabelo.estilo.as_str(), "rabo" | "coque" | "trancas") && cab.cabelo.prende.is_empty() {
        cab.cabelo.prende = a.tinta("", "detalhe")?;
    }
    // 4. Roupa.
    let lista: Vec<(String, String, String)> = if d.roupa.is_empty() { ficha.roupa.iter().map(|s| Item::ler(s).partes()).collect() } else { d.roupa.iter().map(|i| i.partes()).collect() };
    let pecas = PECAS.map(|p| p.0);
    let lista = lista
        .into_iter()
        .map(|(n, c, x)| match achar(&n, &pecas) {
            Some(k) => Ok((k.to_string(), da_peca.remove(k).unwrap_or(c), x)),
            None => Err(format!("roupa: não existe a peça '{n}'.{} Use {}", parecido(&n, &pecas).map(|x| format!(" Quis dizer '{x}'?")).unwrap_or_default(), pecas.join(", "))),
        })
        .collect::<Res<Vec<_>>>()?;
    // O que é do corpo vem com qualquer roupa.
    let grupo = |n: &str| if n.starts_with("cauda") { "cauda".to_string() } else if n.starts_with("chifres") { "chifres".into() } else if n.starts_with("asas") { "asas".into() } else { n.to_string() };
    let sem: Vec<String> = d.sem.iter().map(|n| { let n = limpar(n); grupo(match n.as_str() { "chifre" => "chifres", "garra" => "garras", "casco" => "cascos", "rabo" => "cauda", n => n }) }).collect();
    let mut lista = lista;
    for x in ficha.partes {
        let (n, c, x) = Item::ler(x).partes();
        if !sem.contains(&grupo(&n)) && !lista.iter().any(|l| grupo(&l.0) == grupo(&n)) {
            let c = da_peca.remove(n.as_str()).unwrap_or(c);
            lista.push((n, c, x));
        }
    }
    lista.retain(|l| !(sem.contains(&grupo(&l.0)) && adereco::do_corpo(&l.0)));
    // Mulher e criança têm sempre a parte de cima.
    let cobre = ["camisa", "camiseta", "regata", "tunica", "robe", "vestido", "sobretudo", "cota", "couraca", "armadura_couro", "escamas", "colete"];
    if (curva || raca == "crianca") && ficha.materia == Materia::Carne && !lista.iter().any(|l| cobre.contains(&l.0.as_str())) {
        lista.push(("regata".into(), "secundaria".into(), String::new()));
    }
    let lista = lista;
    if let Some(k) = da_peca.keys().next() {
        return Err(format!("cores: ele não veste '{k}'. Veste {}; acrescente '{k}' em roupa ou use o nome de uma destas", lista.iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(", ")));
    }
    vestir(&mut a, &lista, &pele_rampa)?;
    if ficha.pelagem == "listras" {
        adereco::listrar(&mut a, &pele_rampa)?;
    }
    // 5. Mãos ocupadas.
    let (arma, escudo, ataque) = ocupar(&d.arma, &d.escudo)?;
    let segura_r = armar(&mut a, arma, &d.arma, escudo == "nenhum")?;
    let segura_l = escudar(&mut a, escudo, d.escudo.descrito(), arma, d.arma.par())?;
    // O risco de uma espada de chamas azuis é azul.
    let tinto = crate::jeito::tema_de(d.arma.jeitos()).and(a.cores.get("enfeite").copied()).map(|c| a.rampa("rastro", crate::tinta::clarear(c, 0.16), 0.0));
    // 6. Paleta: uma rampa por cor.
    let (mut colors, ramps) = paleta(&a.rampas, if h < 40.0 { 4 } else { 5 }, 0.022, 1.0);
    colors.push("#3a3d52".into());
    let modelo = Modelo {
        nome: if d.nome.is_empty() { raca.into() } else { d.nome.clone() },
        perna: (p * 100.0).round() / 100.0,
        corpo,
        paleta: json!({"colors": colors, "ramps": ramps}),
        contorno: String::new(),
        formas: a.formas,
        cabeca_3d: Some(cab),
        cabeca_pintada: None,
        vivos: a.vivos,
        segura_l,
        segura_r,
        sombra: colors.len() as u8,
        conjura_l: matches!(arma, "cajado" | "tocha" | "vassoura") || escudo == "chama",
        preenche: Some(0.15),
        sombra_propria: Some(0.60),
        rastro: match tinto { Some(r) if d.rastro != "nao" => r, _ if d.rastro.is_empty() => crate::armas::rastro_de(&d.arma, arma).into(), _ => d.rastro.clone() },
        golpes: [Some(ataque), segundo_golpe(arma)].into_iter().flatten().map(String::from).collect(),
    };
    modelo.validar().map_err(|e| format!("erro interno ao criar o personagem: {e}"))?;
    let mut acoes: Vec<&str> = vec!["idle", "walk", "run", "jump"];
    if ataque != "cast" {
        acoes.push("attack");
    }
    if segundo_golpe(arma).is_some() {
        acoes.push("attack_2");
    }
    if ataque == "cast" || arma == "cajado" || matches!(escudo, "livro" | "chama") {
        acoes.push("cast");
    }
    if arma == "cajado" {
        acoes.push("cast_raise");
    }
    if matches!(escudo, "escudo" | "redondo" | "torre") || matches!(arma, "espada" | "montante" | "katana" | "cimitarra") {
        acoes.push("block");
    }
    acoes.extend(["dodge", "hurt", "death"]);
    Ok(Criado { modelo, cabecas: n, acoes: acoes.into_iter().map(String::from).collect() })
}

/// Veste o corpo. A roupa de baixo decide a cor do próprio corpo; o resto vai por cima.
pub(crate) fn vestir(a: &mut Atelie, l: &[(String, String, String)], pele: &str) -> Res<()> {
    let tem = |n: &[&str]| l.iter().find(|x| n.contains(&x.0.as_str()));
    let (p, w) = (a.m.p, a.m.w);
    let e = (p * 0.012 + w * 0.05).max(0.4); // espessura de um pano
    // A armadura soma placa por cima do pano: sem apertar a cintura, o corpo vira um barril.
    if tem(&["couraca", "escamas"]).is_some() && a.m.barriga == 0.0 {
        a.m.ct = (a.m.ct.0 * 0.84, a.m.ct.1 * 0.88);
    }
    // Tronco e braços.
    // O casaco é a peça de fora: a camisa só aparece na abertura dele.
    let cima = tem(&["sobretudo"]).or_else(|| tem(&["camisa", "camiseta", "regata", "tunica", "robe", "vestido"]));
    let malha = tem(&["cota"]);
    let r_cima = match cima { Some(x) => a.tinta(&x.1, "principal")?, None if tem(&["cota", "couraca", "armadura_couro", "escamas", "colete"]).is_some() => a.tinta("", "secundaria")?, None => pele.to_string() };
    let nu = cima.is_none() && r_cima == pele;
    if !(nu && adereco::tronco_nu(a, pele)) {
        a.tronco("tronco", &r_cima, 0.0);
        // Do pescoço à ponta do ombro em descida: sem isto o braço parece encaixado por fora.
        let (omb, br, pei, pz) = (a.m.omb, a.m.br, a.m.pei, a.m.pt.1);
        let f = a.via("trapezio", "chest", &r_cima, &[[0.0, pei * 1.02, 0.0], [omb * 0.55, pei - 0.035 * p, 0.0], [omb * 1.02, pei - 0.075 * p, 0.0]], &[[0.0, 0.055 * p, pz * 0.55], [0.55, br * 0.80, pz * 0.58], [1.0, br * 0.80, br * 0.80]]);
        let mut o = f.clone();
        o.nome = "trapezio_r".into();
        o.caminho.iter_mut().for_each(|c| c[0] = -c[0]);
        a.poe(o);
        if nu {
            adereco::peito_claro(a)?;
            adereco::musculos(a, pele);
        }
    }
    // Camisa sem saia termina na cintura: do quadril para baixo já é calça.
    let curta = cima.is_some_and(|x| matches!(x.0.as_str(), "camisa" | "camiseta" | "regata")) || (cima.is_none() && tem(&["cota", "couraca", "armadura_couro", "escamas"]).is_none());
    let r_bacia = match tem(&["calca", "calcao", "saia"]) { Some(x) if curta => a.tinta(&x.1, if x.0 == "saia" { "principal" } else { "secundaria" })?, _ => r_cima.clone() };
    if !(nu && r_bacia == pele && adereco::bacia_nua(a, pele)) {
        let (mut qx, mut qz) = a.m.qd;
        if r_bacia != r_cima {
            // A ponta redonda do tronco fica dentro da calça; senão apareceria entre as pernas.
            let (cx, cz) = (a.m.ct.0 * 1.04, a.m.ct.1 * 1.04);
            (qx, qz) = (qx.max(cx + 0.4), qz.max(cz + 0.4));
            a.formas.iter_mut().filter(|f| f.nome == "tronco" && f.tipo == "tubo").for_each(|f| f.tampa[0] = (0.10 * p / (cx.min(cz) * 0.9)).min(1.0));
        }
        // Debaixo da placa apertada, o alto do quadril apareceria como um risco torto na cintura.
        let sob = if tem(&["couraca", "escamas"]).is_some() && a.m.barriga == 0.0 { 0.84 } else { 1.0 };
        a.bola("bacia", "hips", &r_bacia, [0.0, 0.01 * p, 0.0], [qx * sob, 0.13 * p * sob, qz * sob]);
    }
    if curta && cima.is_some() && r_bacia != r_cima && tem(&["cinto", "faixa"]).is_none() {
        // Sem cinto, a camisa cai por cima da calça.
        a.saia("camisa_barra", &r_cima, 0.09, 0.13, e, 1.08, 0.0).mola = 0.1;
    }
    let manga = match cima.map(|x| x.0.as_str()) { Some("camiseta") => 0.8, Some("regata") => 0.0, Some("robe") => 2.5, Some(_) => 2.0, None if malha.is_some() || tem(&["couraca"]).is_some() => 2.0, None => 0.0 };
    let (br, ab) = (a.m.br, a.m.ab);
    if manga < 2.0 && r_cima != pele {
        // Braço à mostra: o pano acaba antes dele, senão os dois se cruzam na ponta do ombro.
        for f in a.formas.iter_mut().filter(|f| f.nome.starts_with("trapezio")) {
            f.caminho[2][0] *= 0.76;
            (f.perfil[1][1], f.perfil[2]) = (br * 0.66, [1.0, br * 0.56, br * 0.60]);
        }
    }
    if manga < 2.0 && !adereco::braco_nu(a, pele) {
        a.tubo("braco", &["arm_l", "forearm_l"], pele, &[[0.0, br * 0.72, br * 0.78], [0.14, br * 1.02, br * 1.02], [0.45, br * 0.84, br * 0.84], [0.64, ab * 0.98, ab * 0.98], [1.0, ab * 0.72, ab * 0.72]]);
    }
    if manga == 2.5 {
        let f = a.manga("manga", &r_cima, 2.0, e, 1.9);
        (f.tampa, f.dobras, f.funda) = ([1.0, 0.0], 3.0, 0.4);
    } else if manga == 2.0 {
        a.manga("manga", &r_cima, 2.0, 0.0, 1.0);
    } else if manga > 0.0 {
        a.manga("manga", &r_cima, manga, e, 1.12).tampa = [1.0, 0.0];
    }
    let luva = tem(&["luvas", "manoplas"]);
    let r_mao = match luva { Some(x) => a.tinta(&x.1, if x.0 == "manoplas" { "metal" } else { "couro" })?, None => pele.to_string() };
    let mao = a.m.mao;
    if luva.is_some() || !adereco::mao_nua(a, pele) {
        a.bola("mao", "hand_l", &r_mao, [0.0, -mao * 0.75, mao * 0.12], [mao * 0.92, mao * 1.12, mao * 0.86]);
    }
    // Pernas e pés.
    let baixo = tem(&["calca", "calcao", "grevas"]);
    let (cx, cn) = (a.m.cx, a.m.cn);
    let r_perna = match baixo { Some(x) if x.0 != "grevas" => a.tinta(&x.1, "secundaria")?, Some(_) => a.tinta("", "secundaria")?, None => pele.to_string() };
    let nua = baixo.is_none() || baixo.is_some_and(|x| x.0 == "calcao");
    if !(nua && adereco::perna_nua(a, pele)) {
        a.tubo("perna", &["thigh_l", "shin_l"], if nua { pele } else { &r_perna }, &[[0.0, cx, cx * 1.04], [0.42, cx * 0.80, cx * 0.84], [0.62, cn, cn * 1.06], [1.0, cn * 0.78, cn * 0.82]]);
    }
    if baixo.is_some_and(|x| x.0 == "calcao") {
        a.via("calcao", "thigh_l", &r_perna, &[[0.0, 0.0, 0.0], [0.0, -0.24 * p, 0.0], [0.0, -0.46 * p, 0.0]], &[[0.0, cx + e, cx * 1.04 + e], [1.0, cx * 0.95 + e, cx + e]]).tampa = [1.0, 0.0];
    }
    if baixo.is_none() && cima.is_none_or(|x| matches!(x.0.as_str(), "camisa" | "camiseta" | "regata")) && tem(&["saia"]).is_none() && a.materia == Materia::Carne {
        // Ninguém sai sem calção.
        let r = a.tinta("", "secundaria")?;
        a.via("calcao", "thigh_l", &r, &[[0.0, 0.02 * p, 0.0], [0.0, -0.2 * p, 0.0], [0.0, -0.40 * p, 0.0]], &[[0.0, cx + e, cx * 1.04 + e], [1.0, cx * 0.95 + e, cx + e]]).tampa = [1.0, 0.0];
        a.bola("calcao_topo", "hips", &r, [0.0, 0.0, 0.0], [a.m.qd.0 + 0.3, 0.12 * p, a.m.qd.1 + 0.3]);
    }
    let bota = tem(&["botas", "botas_altas", "botas_metal", "sapatos"]);
    let r_pe = match bota { Some(x) => a.tinta(&x.1, if x.0 == "botas_metal" { "metal" } else { "couro" })?, None => pele.to_string() };
    let pe = (cn * 0.92).max(1.4);
    if bota.is_some() || !(tem(&["cascos"]).is_some() || adereco::pe_nu(a, pele)) {
        // Bico para fora: de frente se vê o comprimento do pé, não uma ponta virada para a câmera.
        let bico = 0.10 * p + pe * 0.8;
        let f = a.via("pe", "foot_l", &r_pe, &[[0.0, -0.01 * p, -pe * 0.55], [pe * 0.06, -0.016 * p, pe * 0.6], [bico * 0.14, -0.03 * p, bico]], &[[0.0, pe * 0.92, pe * 0.78], [0.5, pe * 1.02, pe * 0.74], [1.0, pe * 0.84, pe * 0.52]]);
        match bota {
            Some(x) if x.0 == "botas_metal" => f.metal = 0.5,
            // Virado para cima, o bico pegaria o tom mais claro do couro e pareceria pé descalço.
            Some(_) => f.tom = -0.22,
            None => {}
        }
    }
    if a.materia == Materia::Faixas {
        adereco::enfaixar(a, pele);
    }
    // O que amarra a cintura vai por último: a medida dele é a de tudo o que prende.
    let amarra = |x: &&(String, String, String)| x.0 == "cinto" || x.0 == "faixa";
    for x in l.iter().filter(|x| !amarra(x)) {
        // Casco e garra ficam dentro da bota e da luva.
        // O colete de quem veste casaco fica por dentro dele: aparece só na abertura.
        if !(x.0 == "cascos" && bota.is_some()) && !(x.0 == "colete" && tem(&["sobretudo"]).is_some()) {
            peca(a, x, e, pele)?;
        }
    }
    por_barriga(a);
    if tem(&["capa", "capa_curta"]).is_some() {
        // Por baixo da capa ele não aparece; só furaria.
        a.formas.retain(|f| f.nome != "tabardo_costas");
        // A aljava vai por cima dela.
        for f in a.formas.iter_mut().filter(|f| f.nome == "aljava" || f.nome.starts_with("flecha")) {
            f.caminho.iter_mut().for_each(|q| q[2] -= 0.066 * p);
        }
    }
    if a.formas.iter().any(|f| f.nome.starts_with("cauda")) {
        // A cauda sai por baixo do pano das costas, que acaba na cintura.
        a.formas.retain(|f| f.nome != "trapo_costas");
        for f in a.formas.iter_mut().filter(|f| f.nome == "tabardo_costas") {
            f.caminho.truncate(3);
            f.caminho[2][1] = -a.m.esp + 0.06 * p;
        }
    }
    for x in l.iter().filter(amarra) {
        peca(a, x, e, pele)?;
    }
    a.formas.retain(|f| !(f.nome.starts_with("garra_mao") && luva.is_some()) && !(f.nome.starts_with("garra_pe") && bota.is_some()));
    // A saia que vem depois na lista veste por cima: pano, malha, placa. O sobretudo cobre todas.
    let casaco = tem(&["sobretudo"]).is_some();
    if casaco {
        // Na abertura se vê o que está por baixo: a camisa no peito e a calça nas pernas.
        let camisa = tem(&["colete"]).or_else(|| tem(&["camisa", "camiseta", "regata", "tunica", "robe", "vestido"])).map(|x| a.tinta(&x.1, "secundaria")).transpose()?;
        for f in a.formas.iter_mut() {
            match f.nome.as_str() {
                "dentro" | "dentro_meio" => if let Some(c) = &camisa { f.rampa = c.clone() },
                "dentro_saia" if !nua => f.rampa = r_perna.clone(),
                _ => {}
            }
        }
    }
    let por_fora = |f: &Forma| match f.nome.as_str() {
        "camisa_barra" => 0,
        "saia" => if casaco { 9 } else { 1 },
        "colete_barra" | "cota_saia" => 2,
        "saiote2" => 4,
        _ => 3,
    };
    let onde: Vec<usize> = (0..a.formas.len()).filter(|&i| a.formas[i].tipo == "saia").collect();
    let mut saias: Vec<Forma> = onde.iter().map(|&i| a.formas[i].clone()).collect();
    saias.sort_by_key(por_fora);
    onde.into_iter().zip(saias).for_each(|(i, f)| a.formas[i] = f);
    Ok(())
}

/// A barriga acompanha cada camada do tronco, por baixo do que vem depois.
fn por_barriga(a: &mut Atelie) {
    let (esp, (cx, cz), fora) = (a.m.esp, a.m.ct, a.m.barriga);
    if fora <= 0.0 {
        return;
    }
    for k in (0..a.formas.len()).rev() {
        let f = &a.formas[k];
        if f.tipo == "tubo" && f.ossos == ["spine", "chest"] {
            let g = (f.perfil[1][1] - cx).max(0.0);
            let b = Forma { nome: format!("{}_barriga", f.nome), tipo: "elipsoide".into(), ossos: vec!["spine".into()], perfil: vec![], centro: [0.0, esp * 0.42, cz * 0.40], tamanho: [cx * 0.95 + g, esp * 0.78 + g, cz * 0.60 + fora + g], ..f.clone() };
            a.formas.insert(k + 1, b);
        }
    }
}

/// Tudo que veste a cintura entre `y - h` e `y + h`: meia largura e quanto passa para a frente e para trás.
fn cintura(a: &Atelie, y: f32, h: f32) -> (f32, f32, f32) {
    let ((cx, cz), (qx, qz)) = (a.m.ct, a.m.qd);
    let mut r = (qx.max(cx), qz.max(cz), qz.max(cz));
    for f in &a.formas {
        for (x, z, t) in [-1.0f32, -0.5, 0.0, 0.5, 1.0].iter().filter_map(|k| raio_em(f, &a.m, y + k * h)) {
            r = (r.0.max(x), r.1.max(z), r.2.max(t));
        }
    }
    r
}

/// Meia largura de uma peça do tronco ou do quadril na altura `y` contada do quadril, e quanto ela passa para a
/// frente e para trás.
fn raio_em(f: &Forma, m: &Med, y: f32) -> Option<(f32, f32, f32)> {
    let y0 = match f.ossos.first()?.as_str() { "hips" | "spine" => 0.0, "chest" => m.esp, _ => return None };
    let y = y - y0;
    match f.tipo.as_str() {
        "saia" => {
            let (a, b) = (f.caminho.first()?[1], f.caminho.last()?[1]);
            let t = (a - y) / (a - b);
            (-0.05..=1.0).contains(&t).then(|| no_perfil(&f.perfil, t.max(0.0))).map(|(x, z)| (x, z, z))
        }
        // Só o que veste o tronco inteiro: tira e correia ficam por cima do cinto.
        "tubo" if f.caminho.is_empty() && f.ossos.len() == 2 => {
            let t = y / (m.esp + m.pei);
            (-0.05..=1.0).contains(&t).then(|| no_perfil(&f.perfil, t.max(0.0))).map(|(x, z)| (x, z, z))
        }
        "elipsoide" if f.centro[0] == 0.0 && (f.centro[2].abs() < 0.1 || f.nome.ends_with("_barriga")) => {
            let t = ((y - f.centro[1]) / f.tamanho[1]).abs();
            (t < 1.0).then(|| { let k = (1.0 - t.powf(f.quina)).powf(1.0 / f.quina); (f.tamanho[0] * k, f.tamanho[2] * k + f.centro[2], f.tamanho[2] * k - f.centro[2]) })
        }
        _ => None,
    }
}

fn no_perfil(l: &[P3], t: f32) -> (f32, f32) {
    let k = l.iter().position(|p| p[0] >= t).unwrap_or(l.len() - 1).max(1);
    let (a, b) = (l[k - 1], l[k]);
    let s = ((t - a[0]) / (b[0] - a[0]).max(1e-6)).clamp(0.0, 1.0);
    (a[1] + (b[1] - a[1]) * s, a[2] + (b[2] - a[2]) * s)
}

pub(crate) fn peca(a: &mut Atelie, (nome, c, d): &(String, String, String), e: f32, pele: &str) -> Res<()> {
    let (p, w, olho, topo) = (a.m.p, a.m.w, a.m.olho, a.m.topo);
    let ((px, pz), cz, (qx, qz)) = (a.m.pt, a.m.ct.1, a.m.qd);
    let (br, ab, co, ca, omb, esp, pei) = (a.m.br, a.m.ab, a.m.cx, a.m.cn, a.m.omb, a.m.esp, a.m.pei);
    let (ante, braco) = (a.m.ante, a.m.braco);
    let orla = (p * 0.05).max(2.1);
    match nome.as_str() {
        "camisa" | "camiseta" => {
            let r = a.tinta(c, "principal")?;
            a.bola("gola", "chest", &r, [0.0, pei * 0.94, 0.0], [px * 0.60, p * 0.05 + 0.6, pz * 0.86]).tom = 0.05;
        }
        "tunica" => {
            let (r, o) = (a.tinta(c, "principal")?, a.tinta(d, "detalhe")?);
            let f = a.saia("saia", &r, 0.05, 0.42, e, 1.38, 6.0);
            f.orla = Some((o.clone(), orla));
            a.bola("gola", "chest", &o, [0.0, pei * 0.95, 0.0], [px * 0.60, p * 0.035 + 0.6, pz * 0.86]);
            // Punhos com a cor da barra.
            a.via("punho_manga", "forearm_l", &o, &[[0.0, -ante * 0.84, 0.0], [0.0, -ante * 1.0, 0.0]], &[[0.0, ab * 0.94 + 0.3, ab * 0.94 + 0.3], [1.0, ab * 0.94 + 0.3, ab * 0.94 + 0.3]]);
        }
        "vestido" => {
            let (r, o) = (a.tinta(c, "principal")?, a.tinta(d, "detalhe")?);
            a.saia("saia", &r, 0.05, 0.88, e, 1.95, 8.0).orla = Some((o.clone(), orla));
            a.bola("gola", "chest", &o, [0.0, pei * 0.95, 0.0], [px * 0.60, p * 0.03 + 0.5, pz * 0.86]);
        }
        "robe" => {
            let (r, o) = (a.tinta(c, "principal")?, a.tinta(d, "detalhe")?);
            a.saia("saia", &r, 0.05, 0.88, e, 1.72, 8.0).orla = Some((o.clone(), orla));
            // Faixa da frente, do peito à barra.
            let b = a.m.pano_na_barriga(0.0, 0.0);
            let f = a.pano("faixa_frente", "hips", &o, &[[0.0, 0.05 * p, b.max(qz + e) + 1.0], [0.0, -0.35 * p, b.max(qz * 1.45 + e) + 1.0], [0.0, -0.82 * p, b.max(qz * 1.80 + e) + 1.0]], &[[0.0, w * 0.16 + 0.6, 0.0], [1.0, w * 0.22 + 0.8, 0.0]], 0.4);
            f.fino = true;
            a.pela_barriga("faixa_meio", &o, w * 0.16 + 0.6, 0.0);
            a.bola("gola", "chest", &o, [0.0, pei * 0.95, 0.0], [px * 0.72, p * 0.045 + 0.6, pz * 0.98]);
            a.bola("faixa_peito", "chest", &o, [0.0, pei * 0.42, pz * 0.46], [w * 0.16 + 0.6, pei * 0.60, pz * 0.62]);
        }
        "sobretudo" => {
            let (r, o, dentro) = (a.tinta(c, "principal")?, a.tinta(d, "secundaria")?, a.tinta(if d.is_empty() { "creme" } else { d }, "secundaria")?);
            a.saia("saia", &r, 0.05, 0.62, e, 1.5, 5.0);
            // Frente aberta: a camisa aparece no peito e a calça embaixo.
            a.bola("dentro", "chest", &dentro, [0.0, pei * 0.28, pz * 0.44], [px * 0.36, pei * 0.86, pz * 0.66]);
            let b = a.m.pano_na_barriga(0.0, 0.0);
            a.pano("dentro_saia", "hips", &o, &[[0.0, 0.05 * p, b.max(qz + e) + 0.8], [0.0, -0.28 * p, b.max(qz * 1.25 + e) + 0.8], [0.0, -0.60 * p, b.max(qz * 1.5 + e) + 0.8]], &[[0.0, px * 0.26, 0.0], [1.0, px * 0.42, 0.0]], 0.4);
            a.pela_barriga("dentro_meio", &dentro, px * 0.28, 0.0);
            for s in [1.0f32, -1.0] {
                a.via(if s > 0.0 { "lapela" } else { "lapela_r" }, "chest", &r, &[[s * px * 0.36, pei * 0.98, pz * 0.62], [s * px * 0.40, pei * 0.6, pz * 0.98], [s * px * 0.22, pei * 0.05, pz * 1.02]], &[[0.0, px * 0.16, 0.9], [1.0, px * 0.07, 0.6]]).tom = 0.10;
            }
        }
        "colete" => {
            let (r, o) = (a.tinta(c, "couro")?, a.tinta(d, "detalhe")?);
            let f = a.tronco("colete", &r, e * 1.2);
            f.perfil[4] = [1.0, px * 0.70, pz * 0.74];
            a.saia("colete_barra", &r, -0.03, 0.10, e * 1.2, 1.06, 0.0).mola = 0.1;
            a.bola("colete_abertura", "chest", &o, [0.0, pei * 0.1, pz + e * 0.6], [0.8, pei * 0.75, e + 0.9]);
            a.pela_barriga("colete_meio", &o, 0.8, e * 1.2);
        }
        "cota" => {
            let r = a.tinta(c, "metal")?;
            let t = Some(Textura { tipo: "malha".into(), passo: (p * 0.030).max(2.0) });
            let f = a.tronco("cota", &r, e * 1.3);
            (f.metal, f.textura, f.tom) = (0.25, t.clone(), -0.04);
            let f = a.saia("cota_saia", &r, 0.05, 0.40, e * 1.3, 1.34, 0.0);
            (f.metal, f.textura, f.tom, f.mola) = (0.25, t.clone(), -0.04, 0.25);
            let f = a.manga("cota_manga", &r, 0.95, e * 1.2, 1.12);
            (f.metal, f.textura, f.tom, f.tampa) = (0.25, t, -0.04, [1.0, 0.0]);
        }
        "couraca" | "escamas" => {
            let r = a.tinta(c, "metal")?;
            let o = a.friso(d, &r)?;
            let esc = nome == "escamas";
            let t = esc.then(|| Textura { tipo: "escama".into(), passo: (p * 0.08).max(4.0) });
            let f = a.tronco("couraca", &r, e * 1.8);
            // Rente ao corpo na cintura, cheia no peito.
            (f.perfil[0][1], f.perfil[0][2]) = (f.perfil[0][1] - e, f.perfil[0][2] - e);
            (f.perfil[1][1], f.perfil[1][2]) = (f.perfil[1][1] - e, f.perfil[1][2] - e);
            // Entre a placa do peito e o saiote a cintura fica na sombra: é o que separa as duas.
            (f.metal, f.quina, f.textura, f.tom) = (if esc { 0.3 } else { 0.55 }, 2.3, t.clone(), if esc { 0.02 } else { -0.12 });
            if !esc {
                // Placa do peito com friso embaixo e vinco no meio, na frente e nas costas.
                for (n, s) in [("peitoral", 1.0f32), ("espaldar", -1.0)] {
                    let f = a.bola(n, "chest", &r, [0.0, pei * 0.34, s * pz * 0.40], [px * 0.96 + e, pei * 0.66, pz * 0.86 + e]);
                    (f.metal, f.quina, f.orla, f.tom) = (0.5, 2.2, Some((o.clone(), -pei * 0.66 + orla * 0.9)), 0.05);
                }
                let f = a.bola("peitoral_vinco", "chest", &r, [0.0, pei * 0.42, pz * 0.46], [(px * 0.05).max(0.5), pei * 0.50, pz * 0.86 + e]);
                (f.metal, f.tom, f.fino) = (0.3, 0.16, true);
            }
            let f = a.bola("gorjal", "chest", &o, [0.0, pei * 0.98, 0.0], [px * 0.68, p * 0.05 + 0.7, pz * 0.96]);
            f.metal = 0.5;
            // Saiote em duas lâminas, com a orla da outra cor.
            for (k, (de, ate)) in [(-0.06, 0.34), (0.06, 0.18)].into_iter().enumerate() {
                let f = a.saia(&format!("saiote{}", k + 1), &r, de, ate, e * (1.9 - 0.3 * k as f32), 1.24, 0.0);
                (f.metal, f.mola, f.orla, f.textura, f.tom) = (0.35, 0.1, Some((o.clone(), orla * 0.8)), t.clone(), -0.03 * k as f32);
            }
        }
        "armadura_couro" => {
            let (r, o) = (a.tinta(c, "couro")?, a.tinta(d, "metal")?);
            let f = a.tronco("peitoral_couro", &r, e * 1.5);
            (f.metal, f.quina) = (0.15, 2.2);
            let q = a.tinta("", "secundaria")?;
            for s in [1.0f32, -1.0] {
                a.via(if s > 0.0 { "tira" } else { "tira_r" }, "chest", &q, &[[s * px * 0.55, pei * 0.92, pz * 0.55], [s * px * 0.62, pei * 0.45, pz * 1.02 + e], [s * px * 0.50, -pei * 0.15, pz * 0.98 + e]], &[[0.0, w * 0.10 + 0.4, 0.8], [1.0, w * 0.10 + 0.4, 0.8]]).fino = true;
                a.bola(if s > 0.0 { "rebite" } else { "rebite_r" }, "chest", &o, [s * px * 0.62, pei * 0.45, pz * 1.04 + e], [w * 0.10 + 0.4, w * 0.10 + 0.4, 0.9]).metal = 0.6;
            }
            let f = a.saia("saiote_couro", &r, 0.05, 0.30, e * 1.5, 1.28, 9.0);
            (f.mola, f.metal) = (0.25, 0.1);
        }
        "gola_pele" => {
            let r = a.tinta(c, "secundaria")?;
            // Tufos em volta do pescoço.
            for k in 0..14 {
                let an = k as f32 / 14.0 * std::f32::consts::TAU;
                let alto = pei * (0.90 + 0.05 * (k % 2) as f32);
                a.bola(&format!("pelo{k}"), "chest", &r, [an.sin() * px * 0.80, alto, an.cos() * pz * 0.82], [px * 0.27, p * 0.055, px * 0.27]).tom = if k % 2 == 0 { 0.05 } else { -0.03 };
            }
        }
        "tabardo" => {
            let (r, o) = (a.tinta(c, "principal")?, a.tinta(d, "detalhe")?);
            for s in [1.0f32, -1.0] {
                let n = if s > 0.0 { "tabardo" } else { "tabardo_costas" };
                let mut l = vec![[0.0, pei * 0.92, pz * 0.80 + e * 2.0], [0.0, pei * 0.3, pz + e * 2.4], [0.0, -esp, qz + e * 2.6], [0.0, -esp - 0.42 * p, qz * 1.35 + e * 3.0]];
                if s > 0.0 && a.m.barriga > 0.0 {
                    // A barriga é redonda: em linha reta, o pano a atravessaria.
                    l.splice(2..2, [-0.12f32, -0.34, -0.58].map(|k| [0.0, esp * k, 0.0]));
                    l.iter_mut().for_each(|q| q[2] = q[2].max(a.m.pano_na_barriga(q[1] + esp, e * 1.8) + e));
                }
                l.iter_mut().for_each(|q| q[2] *= s);
                let f = a.pano(n, "chest", &r, &l, &[[0.0, px * 0.50, 0.28], [0.5, px * 0.56, 0.20], [1.0, px * 0.62, 0.11]], 0.35);
                f.orla = Some((o.clone(), orla * 0.8));
            }
        }
        "avental" => {
            let r = a.tinta(c, "couro")?;
            // Abraça a cintura: de lado ainda se vê a beirada dele.
            let z = cz.max(qz) + a.m.barriga + e * 2.0;
            a.pano("avental", "chest", &r, &[[0.0, pei * 0.55, pz + e * 1.6], [0.0, -esp * 0.75, z], [0.0, -esp - 0.10 * p, z], [0.0, -esp - 0.45 * p, z + 0.06 * p]], &[[0.0, px * 0.52, 0.35], [0.35, px * 0.90, 0.75], [1.0, px * 1.02, 0.55]], 0.3);
            // A tira que amarra atrás.
            let q = a.tinta("", "couro")?;
            let (y, h) = (esp * 0.22, (p * 0.016).max(0.7));
            let (rx, _, rz) = cintura(a, y, h);
            let f = a.via("avental_tira", "spine", if q == r { &r } else { &q }, &[[0.0, y + h, 0.0], [0.0, y - h, 0.0]], &[[0.0, rx + e, rz + e], [1.0, rx + e, rz + e]]);
            (f.tampa, f.tom) = ([0.0, 0.0], -0.05);
        }
        "cachecol" => {
            let r = a.tinta(c, "detalhe")?;
            a.bola("cachecol", "chest", &r, [0.0, pei * 1.02, 0.0], [px * 0.74, p * 0.06 + 0.8, pz * 1.10]).tom = 0.05;
            a.via("cachecol_ponta", "chest", &r, &[[px * 0.35, pei * 0.98, -pz * 0.8], [px * 0.45, pei * 0.6, -pz * 1.5], [px * 0.5, -pei * 0.2, -pz * 1.9], [px * 0.5, -pei * 0.9, -pz * 2.0]], &[[0.0, w * 0.26, w * 0.12], [1.0, w * 0.30, w * 0.10]]).mola = 0.6;
        }
        "ombreiras" | "ombreiras_couro" | "ombreiras_espinho" => {
            let couro = nome == "ombreiras_couro";
            let r = a.tinta(c, if couro { "couro" } else { "metal" })?;
            let o = a.friso(d, &r)?;
            let g = (br * 1.25 + e * 1.6 + 0.10 * omb).min(0.155 * p + 0.3);
            let f = a.bola("ombreira", "arm_l", &r, [br * 0.30, br * 0.15, 0.0], [g * 1.10, g * 0.92, g * 1.12]);
            (f.metal, f.tom) = (if couro { 0.1 } else { 0.55 }, -0.05);
            let f = a.bola("ombreira_borda", "arm_l", if couro { &r } else { &o }, [br * 0.42, -g * 0.55, 0.0], [g * 0.96, g * 0.34, g * 1.0]);
            (f.metal, f.tom) = (if couro { 0.1 } else { 0.5 }, if couro { -0.08 } else { 0.0 });
            if nome == "ombreiras_espinho" {
                for (k, (x, z)) in [(0.5f32, 0.0f32), (0.1, 0.5), (0.1, -0.5)].into_iter().enumerate() {
                    let f = a.via(&format!("espinho{k}"), "arm_l", &r, &[[g * (0.3 + x * 0.6), g * 0.6, g * z], [g * (0.5 + x * 1.5), g * 1.75, g * z * 1.6]], &[[0.0, g * 0.26, g * 0.26], [1.0, 0.3, 0.3]]);
                    (f.metal, f.fino, f.tom) = (0.4, true, 0.12);
                }
            }
        }
        "bracadeiras" => {
            let (r, o) = (a.tinta(c, "couro")?, a.tinta(d, "detalhe")?);
            a.via("bracadeira", "forearm_l", &r, &[[0.0, -ante * 0.30, 0.0], [0.0, -ante * 0.92, 0.0]], &[[0.0, ab + e, ab + e], [1.0, ab * 0.86 + e, ab * 0.86 + e]]).orla = Some((o, 1.0));
        }
        "manoplas" => {
            let r = a.tinta(c, "metal")?;
            let o = a.friso(d, &r)?;
            let f = a.via("manopla", "forearm_l", &r, &[[0.0, -ante * 0.28, 0.0], [0.0, -ante * 0.6, 0.0], [0.0, -ante * 1.0, 0.0]], &[[0.0, ab * 1.25 + e, ab * 1.25 + e], [0.4, ab + e, ab + e], [1.0, ab * 0.85 + e, ab * 0.85 + e]]);
            (f.metal, f.orla) = (0.5, Some((o, 1.0)));
        }
        "luvas" => {
            let r = a.tinta(c, "couro")?;
            a.via("luva_punho", "forearm_l", &r, &[[0.0, -ante * 0.72, 0.0], [0.0, -ante * 1.0, 0.0]], &[[0.0, ab + e * 1.2, ab + e * 1.2], [1.0, ab * 0.84 + e * 0.6, ab * 0.84 + e * 0.6]]);
        }
        "saia" => {
            let (r, o) = (a.tinta(c, "principal")?, a.tinta(d, "detalhe")?);
            a.saia("saia", &r, 0.05, 0.48, e, 1.45, 9.0).orla = Some((o, orla * 0.8));
        }
        "grevas" => {
            let r = a.tinta(c, "metal")?;
            let o = a.friso(d, &r)?;
            let (coxa, canela) = (pf_motion::body::THIGH * p, pf_motion::body::SHIN * p);
            let f = a.bola("coxote", "thigh_l", &r, [co * 0.10, -coxa * 0.52, co * 0.18], [co * 0.96 + e, coxa * 0.40, co * 0.96 + e]);
            f.metal = 0.5;
            let f = a.bola("joelheira", "shin_l", &o, [0.0, canela * 0.02, ca * 0.36], [ca * 0.90 + e * 0.6, ca * 0.86 + e * 0.6, ca * 0.90 + e * 0.6]);
            f.metal = 0.5;
            // Com o pé esticado o calcanhar sobe pela canela: debaixo da placa ele é mais curto.
            a.formas.iter_mut().filter(|f| f.nome == "pe").for_each(|f| f.caminho[0][2] *= 0.4);
            let f = a.via("greva", "shin_l", &r, &[[0.0, -canela * 0.14, 0.02 * p], [0.0, -canela * 0.5, 0.0], [0.0, -canela * 0.98, 0.0]], &[[0.0, ca + e, ca * 1.04 + e], [0.4, ca + e, ca * 1.06 + e], [1.0, ca * 0.74 + e, ca * 0.78 + e]]);
            f.metal = 0.5;
        }
        "botas" | "botas_altas" | "botas_metal" => {
            let metal = nome == "botas_metal";
            let r = a.tinta(c, if metal { "metal" } else { "couro" })?;
            let canela = pf_motion::body::SHIN * p;
            let de = if nome == "botas_altas" { 0.02 } else { 0.24 };
            let f = a.via("bota", "shin_l", &r, &[[0.0, -canela * de, 0.0], [0.0, -canela * 0.72, 0.0], [0.0, -canela * 1.0, 0.0]], &[[0.0, ca * 1.04 + e, ca * 1.10 + e], [0.6, ca * 0.88 + e, ca * 0.92 + e], [1.0, ca * 0.82 + e, ca * 0.88 + e]]);
            (f.metal, f.tampa) = (if metal { 0.5 } else { 0.08 }, [0.2, 0.0]);
            if !metal {
                // Dobra do cano, um tom mais clara.
                let q = if d.is_empty() { r } else { a.tinta(d, "couro")? };
                a.via("bota_dobra", "shin_l", &q, &[[0.0, -canela * (de - 0.02), 0.0], [0.0, -canela * (de + 0.13), 0.0]], &[[0.0, ca * 1.12 + e * 1.4, ca * 1.18 + e * 1.4], [1.0, ca * 1.08 + e * 1.4, ca * 1.14 + e * 1.4]]).tom = 0.14;
            }
        }
        "cinto" => {
            let (r, o) = (a.tinta(c, "couro")?, a.tinta(d, "detalhe")?);
            let (h, y) = ((p * 0.042).max(1.2), 0.07 * p);
            // Por fora de tudo o que ele prende, em toda a altura dele; na barriga, passa por cima dela.
            let (rx, frente, tras) = cintura(a, y, h);
            let g = e.max(0.7);
            let (rx, rz, z) = (rx + g, (frente + tras) * 0.5 + g, (frente - tras) * 0.5);
            // Tabardo e avental caem por cima dele.
            for f in a.formas.iter_mut().filter(|f| f.tipo == "pano" && (f.nome.starts_with("tabardo") || f.nome == "avental")) {
                let ate = if f.nome == "tabardo_costas" { tras } else { frente } + g + 1.0;
                f.caminho.iter_mut().filter(|c| c[1] < -esp * 0.5).for_each(|c| c[2] = c[2].signum() * c[2].abs().max(ate));
            }
            // Na barriga ele se inclina com ela; no quadril, sumiria debaixo dela a cada passada.
            let osso = if a.m.barriga > 0.0 { "spine" } else { "hips" };
            a.via("cinto", osso, &r, &[[0.0, y + h, z], [0.0, y - h, z]], &[[0.0, rx, rz], [1.0, rx, rz]]).tampa = [0.0, 0.0];
            // Coxa mais larga que o quadril: o alto do calção apareceria por cima do cinto, dos dois lados.
            let jx = a.m.jx;
            for f in a.formas.iter_mut().filter(|f| f.nome == "calcao" && f.perfil.first().is_some_and(|q| jx + q[1] > rx)) {
                f.tampa[0] = f.tampa[0].min(y / f.perfil[0][1]);
            }
            // Por baixo do tabardo e do avental a fivela só furaria o pano.
            if !a.formas.iter().any(|f| f.nome == "tabardo" || f.nome == "avental") {
                let f = a.caixa("fivela", osso, &o, [0.0, y, z + rz * 0.98], [h * 1.05, h * 1.05, h * 0.5]);
                (f.metal, f.tom) = (0.5, 0.12);
            }
        }
        "faixa" => {
            // Sobre o robe, que já tem a frente na cor de detalhe, a faixa vai na outra cor.
            let robe = a.formas.iter().any(|f| f.nome == "faixa_frente");
            let r = a.tinta(c, if robe { "secundaria" } else { "detalhe" })?;
            let (h, y) = ((p * 0.040).max(1.2), 0.07 * p);
            let (rx, frente, tras) = cintura(a, y, h);
            let (g, z) = (e.max(0.7), (frente - tras) * 0.5);
            let (rx, rz) = (rx + g, (frente + tras) * 0.5 + g);
            a.via("faixa", if a.m.barriga > 0.0 { "spine" } else { "hips" }, &r, &[[0.0, y + h, z], [0.0, y, z], [0.0, y - h, z]], &[[0.0, rx, rz], [0.5, rx + 0.4, rz + 0.4], [1.0, rx, rz]]).tampa = [0.0, 0.0];
            let cai = |v: f32| v.max(frente * 0.85 + g);
            a.pano("faixa_ponta", "hips", &r, &[[qx * 0.55, 0.07 * p, cai(qz * 0.9 + e * 2.0)], [qx * 0.6, -0.16 * p, cai(qz * 1.25 + e * 2.4)], [qx * 0.62, -0.36 * p, cai(qz * 1.4 + e * 2.6)]], &[[0.0, w * 0.18 + 0.4, 0.0], [1.0, w * 0.28 + 0.5, 0.0]], 0.5);
        }
        "bolsa" => {
            let (r, o) = (a.tinta(c, "couro")?, a.tinta(d, "detalhe")?);
            for (s, k) in [(1.0f32, 1.0f32), (-1.0, 0.85)] {
                let n = if s > 0.0 { "" } else { "_r" };
                a.bola(&format!("bolsa{n}"), "hips", &r, [s * (qx + e) * 0.84, -0.06 * p, qz * 0.80 + e], [w * 0.44 * k, w * 0.50 * k, w * 0.36 * k]).quina = 3.0;
                a.bola(&format!("bolsa_botao{n}"), "hips", &o, [s * (qx + e) * 0.84, -0.04 * p, qz * 0.80 + e + w * 0.34 * k], [0.9, 0.9, 0.7]).metal = 0.5;
            }
        }
        "capa" | "capa_curta" => {
            let (r, o) = (a.tinta(c, "principal")?, a.tinta(d, "detalhe")?);
            let fim = if nome == "capa" { -esp - 0.84 * p } else { -esp - 0.12 * p };
            let z = pz * 0.95 + e * 2.0;
            // Abraça os ombros e abre na barra: de lado ela tem corpo, e de frente aparece dos dois lados das pernas.
            let f = a.pano("capa", "chest", &r, &[[0.0, pei * 0.94, -z], [0.0, pei * 0.2, -z - 0.05 * p], [0.0, (fim + pei * 0.2) * 0.5, -z - 0.11 * p], [0.0, fim, -z - 0.17 * p]], &[[0.0, omb * 0.96, 0.40], [0.3, omb * 1.24, 0.44], [1.0, omb * if nome == "capa" { 1.85 } else { 1.50 }, 0.42]], 0.55);
            (f.dobras, f.funda) = (3.0, (p * 0.045).max(0.9));
            // Ela pousa nos ombros: a descida do pescoço ao braço é pano da capa.
            a.formas.iter_mut().filter(|f| f.nome.starts_with("trapezio")).for_each(|f| f.rampa = r.clone());
            let f = a.bola("capa_gola", "chest", &r, [0.0, pei * 0.97, -pz * 0.10], [px * 0.94, p * 0.085 + 0.8, pz * 1.06]);
            (f.tom, f.quina) = (0.05, 3.0);
            let f = a.bola("broche", "chest", &o, [0.0, pei * 0.84, pz * 0.96], [w * 0.14 + 0.5, w * 0.14 + 0.5, 0.9]);
            (f.metal, f.tom) = (0.5, 0.1);
        }
        "mochila" => {
            let (r, o) = (a.tinta(c, "couro")?, a.tinta(d, "secundaria")?);
            a.bola("mochila", "chest", &r, [0.0, pei * 0.25, -pz - w * 0.42], [px * 0.80, pei * 0.85, w * 0.52]).quina = 3.5;
            a.via("mochila_rolo", "chest", &o, &[[-px * 0.75, pei * 1.02, -pz - w * 0.35], [px * 0.75, pei * 1.02, -pz - w * 0.35]], &[[0.0, w * 0.26, w * 0.26], [1.0, w * 0.26, w * 0.26]]);
            for s in [1.0f32, -1.0] {
                a.via(if s > 0.0 { "alca" } else { "alca_r" }, "chest", &r, &[[s * px * 0.55, pei * 0.95, -pz * 0.4], [s * px * 0.58, pei * 0.9, pz * 0.7], [s * px * 0.66, pei * 0.05, pz * 0.95]], &[[0.0, w * 0.10 + 0.3, 0.8], [1.0, w * 0.10 + 0.3, 0.8]]).fino = true;
            }
        }
        "aljava" => {
            let (r, o) = (a.tinta(c, "couro")?, a.tinta(if d.is_empty() { "branco" } else { d }, "detalhe")?);
            let z = -pz - w * 0.36;
            a.via("aljava", "chest", &r, &[[px * 0.45, -pei * 0.45, z], [-px * 0.45, pei * 0.95, z]], &[[0.0, w * 0.26, w * 0.26], [1.0, w * 0.34, w * 0.34]]).tampa = [1.0, 0.2];
            for (k, x) in [-0.18f32, 0.0, 0.18].into_iter().enumerate() {
                let f = a.via(&format!("flecha{k}"), "chest", &o, &[[-px * 0.40 + x * w, pei * 0.9, z], [-px * 0.62 + x * w * 1.6, pei * 1.38, z]], &[[0.0, 0.6, 0.6], [0.5, 1.0, 0.8], [1.0, 1.0, 0.8]]);
                f.fino = true;
            }
            a.via("aljava_tira", "chest", &r, &[[-px * 0.6, pei * 0.95, pz * 0.45], [0.0, pei * 0.4, pz * 1.05 + e], [px * 0.72, -pei * 0.1, pz * 0.8 + e]], &[[0.0, w * 0.09 + 0.4, 0.8], [1.0, w * 0.09 + 0.4, 0.8]]).fino = true;
        }
        "asas" => {
            let (r, o) = (a.tinta(c, "secundaria")?, a.tinta(d, "principal")?);
            let z = -pz - 0.8;
            for s in [1.0f32, -1.0] {
                let n = if s > 0.0 { "" } else { "_r" };
                // Osso da frente, do ombro ao punho e à ponta; os dedos descem do punho, com a membrana.
                let (px1, py1, u) = (omb * 1.55, pei + 0.30 * p, 0.62 * p);
                let f = a.via(&format!("asa{n}"), "chest", &r, &[[s * px * 0.30, pei * 0.65, z], [s * px1, py1, z - 0.10 * p], [s * (px1 + u * 0.95), py1 - u * 0.42, z - 0.20 * p]], &[[0.0, w * 0.17 + 0.3, w * 0.17 + 0.3], [0.5, w * 0.14 + 0.3, w * 0.14 + 0.3], [1.0, 0.5, 0.5]]);
                (f.tom, f.fino) = (0.05, true);
                for (k, (x, y, l)) in [(0.92f32, -0.52f32, 0.20f32), (0.58, -0.98, 0.25), (0.14, -1.16, 0.25), (-0.30, -0.98, 0.20)].into_iter().enumerate() {
                    let q = z - 0.11 * p - 0.012 * p * k as f32;
                    let f = a.via(&format!("membrana{k}{n}"), "chest", &o, &[[s * px1, py1 - 0.02 * p, q], [s * (px1 + u * x * 0.55), py1 + u * (y * 0.46), q - 0.03 * p], [s * (px1 + u * x), py1 + u * y, q - 0.06 * p]], &[[0.0, u * 0.05, 0.6], [0.40, u * l, 0.7], [0.75, u * l * 0.72, 0.7], [1.0, 0.4, 0.4]]);
                    f.tom = if k % 2 == 0 { 0.0 } else { -0.07 };
                }
            }
        }
        // Na cabeça. As alturas contam da linha dos olhos.
        "elmo_fechado" => {
            let r = a.tinta(c, "metal")?;
            let (o, q) = (a.friso(d, &r)?, a.rampa("vazio", [38, 34, 48], 0.0));
            let y = |v: f32| olho + v * w;
            let (rx, rz, alto) = (1.34 * w, 1.44 * w, topo + 0.24 * w);
            // Casco: aperta no pescoço, abre na têmpora e fecha em cúpula.
            let (b, c) = (y(-1.10), y(0.75));
            let t = |v: f32| (v - b) / (alto - b);
            let mut perfil = vec![[0.0, rx * 0.78, rz * 0.78], [t(y(-0.55)), rx * 0.96, rz * 0.94], [t(c), rx, rz]];
            perfil.extend([0.25f32, 0.5, 0.7, 0.85, 0.95, 1.0].map(|k| { let g = (1.0 - k.powf(2.1)).max(0.012).sqrt(); [t(c + (alto - c) * k), rx * g, rz * g] }));
            let f = a.via("elmo", "head", &r, &[[0.0, b, 0.0], [0.0, c, 0.0], [0.0, alto, -0.03 * w]], &perfil);
            (f.metal, f.tampa) = (0.55, [0.0, 0.2]);
            // Viseira: chapa que cobre da fenda ao queixo e só avança um pouco, senão vira focinho.
            let f = a.via("viseira", "head", &r, &[[0.0, y(0.34), 0.05 * w], [0.0, y(-0.40), 0.10 * w], [0.0, y(-1.14), 0.10 * w]], &[[0.0, 1.30 * w, 1.42 * w], [0.45, 1.24 * w, 1.42 * w], [0.75, 0.98 * w, 1.22 * w], [1.0, 0.62 * w, 0.88 * w]]);
            (f.metal, f.tom, f.tampa) = (0.5, 0.03, [0.0, 0.2]);
            let f = a.via("viseira_vinco", "head", &r, &[[0.0, y(0.16), 1.50 * w], [0.0, y(-0.36), 1.54 * w], [0.0, y(-0.98), 1.16 * w]], &[[0.0, 0.07 * w, 0.07 * w], [1.0, 0.07 * w, 0.07 * w]]);
            (f.metal, f.tom, f.fino) = (0.3, 0.16, true);
            // A fenda acompanha a curva do casco: de perfil ela não passa da silhueta. Fica no meio da
            // altura do elmo, acima dos olhos de verdade, que ninguém vê.
            let arco = |v: f32, ate: f32, r: f32| -> Vec<P3> { (-4..=4).map(|k| { let g = (k as f32 * ate / 4.0).to_radians(); [g.sin() * rx * r, y(v), g.cos() * rz * r] }).collect() };
            let g = (0.15 * w).max(0.85);
            a.via("fenda", "head", &q, &arco(0.32, 56.0, 0.985), &[[0.0, g, g], [1.0, g, g]]).tom = -0.2;
            // Sobrancelha: o friso que segura a viseira.
            let f = a.via("elmo_friso", "head", &o, &arco(0.32 + (g + 0.7) / w, 78.0, 0.99), &[[0.0, 0.09 * w + 0.2, 0.09 * w + 0.2], [1.0, 0.09 * w + 0.2, 0.09 * w + 0.2]]);
            (f.metal, f.fino) = (0.5, true);
            // Crista baixa, da testa à nuca, colada na cúpula.
            let mut cr: Vec<P3> = [0.0f32, 0.35, 0.62, 0.82, 0.94].map(|k| [0.0, c + (alto - c) * k, rz * (1.0 - k.powf(2.1)).sqrt() + 0.03 * w]).to_vec();
            cr.push([0.0, alto + 0.04 * w, 0.0]);
            let volta: Vec<P3> = cr.iter().rev().skip(1).map(|p| [0.0, p[1], -p[2] - 0.03 * w]).collect();
            cr.extend(volta);
            let f = a.via("elmo_crista", "head", &o, &cr, &[[0.0, 0.06 * w + 0.35, 0.06 * w + 0.35], [0.5, 0.09 * w + 0.4, 0.12 * w + 0.4], [1.0, 0.06 * w + 0.35, 0.06 * w + 0.35]]);
            (f.metal, f.fino) = (0.5, true);
        }
        "elmo" | "elmo_chifres" => {
            let r = a.tinta(c, "metal")?;
            let o = a.friso(d, &r)?;
            let y = |v: f32| olho + v * w;
            let (rx, rz) = (1.40 * w, 1.52 * w);
            let alto = topo + 0.26 * w;
            // Parede reta até a altura da testa e, daí para cima, cúpula.
            let (b, c) = (y(0.40), y(0.85));
            let mut perfil = vec![[0.0, rx, rz], [(c - b) / (alto - b), rx, rz]];
            perfil.extend([0.25f32, 0.5, 0.7, 0.85, 0.95, 1.0].map(|t| { let k = (1.0 - t.powf(2.2)).max(0.012).sqrt(); [(c - b + (alto - c) * t) / (alto - b), rx * k, rz * k] }));
            let f = a.via("elmo", "head", &r, &[[0.0, b, 0.0], [0.0, c, 0.0], [0.0, alto, -0.03 * w]], &perfil);
            (f.metal, f.tampa) = (0.55, [0.0, 0.2]);
            let f = a.via("elmo_aro", "head", &o, &[[0.0, y(0.34), 0.0], [0.0, y(0.62), 0.0]], &[[0.0, rx + 0.05 * w, rz + 0.05 * w], [1.0, rx + 0.05 * w, rz + 0.05 * w]]);
            (f.metal, f.tampa) = (0.5, [0.0, 0.0]);
            let f = a.caixa("elmo_nariz", "head", &r, [0.0, y(0.14), 1.40 * w], [0.12 * w + 0.2, 0.40 * w, 0.12 * w]);
            f.metal = 0.4;
            if nome == "elmo_chifres" {
                let q = a.tinta("osso", "detalhe")?;
                for s in [1.0f32, -1.0] {
                    a.via(if s > 0.0 { "chifre" } else { "chifre_r" }, "head", &q, &[[s * rx * 0.86, y(0.95), 0.0], [s * rx * 1.45, y(1.25), 0.0], [s * rx * 1.72, y(2.0), 0.0], [s * rx * 1.52, y(2.6), 0.0]], &[[0.0, 0.34 * w, 0.34 * w], [0.5, 0.26 * w, 0.26 * w], [1.0, 0.05 * w, 0.05 * w]]);
                }
            }
        }
        "chapeu_mago" => {
            let (r, o) = (a.tinta(c, "principal")?, a.tinta(d, "detalhe")?);
            let y = |v: f32| olho + v * w;
            let f = a.via("aba", "head", &r, &[[0.0, y(1.00), 0.0], [0.0, y(1.24), 0.0]], &[[0.0, 2.45 * w, 2.35 * w], [1.0, 1.36 * w, 1.46 * w]]);
            // Quase todo o chapéu olha para a luz: rebaixado, a cor pedida cobre mais que a do brilho.
            (f.tampa, f.aba, f.tom) = ([0.0, 0.0], 15.0, -0.10);
            let f = a.via("copa", "head", &r, &[[0.0, y(1.02), 0.0], [0.0, y(2.05), -0.08 * w], [0.05 * w, y(3.05), -0.42 * w], [0.25 * w, y(3.80), -1.15 * w]], &[[0.0, 1.46 * w, 1.54 * w], [0.34, 1.12 * w, 1.16 * w], [0.70, 0.55 * w, 0.55 * w], [1.0, 0.10 * w, 0.10 * w]]);
            (f.tampa, f.tom) = ([0.0, 1.0], -0.10);
            let f = a.via("chapeu_fita", "head", &o, &[[0.0, y(1.10), 0.0], [0.0, y(1.40), 0.0]], &[[0.0, 1.50 * w, 1.58 * w], [1.0, 1.42 * w, 1.48 * w]]);
            f.tampa = [0.0, 0.0];
        }
        "chapeu" => {
            let (r, o) = (a.tinta(c, "couro")?, a.tinta(d, "detalhe")?);
            let y = |v: f32| olho + v * w;
            let f = a.via("aba", "head", &r, &[[0.0, y(0.98), 0.0], [0.0, y(1.20), 0.0]], &[[0.0, 2.25 * w, 2.30 * w], [1.0, 1.40 * w, 1.50 * w]]);
            (f.tampa, f.aba, f.tom) = ([0.0, 0.0], 15.0, -0.12);
            let f = a.via("copa", "head", &r, &[[0.0, y(1.00), 0.0], [0.0, topo + 0.05 * w, 0.0], [0.0, topo + 0.32 * w, 0.0]], &[[0.0, 1.46 * w, 1.54 * w], [0.7, 1.30 * w, 1.36 * w], [1.0, 1.02 * w, 1.06 * w]]);
            (f.tampa, f.tom) = ([0.0, 0.35], -0.12);
            a.via("chapeu_fita", "head", &o, &[[0.0, y(1.08), 0.0], [0.0, y(1.36), 0.0]], &[[0.0, 1.50 * w, 1.58 * w], [1.0, 1.48 * w, 1.55 * w]]).tampa = [0.0, 0.0];
        }
        "capuz" => {
            let r = a.tinta(c, "principal")?;
            let y = |v: f32| olho + v * w;
            a.bola("capuz", "head", &r, [0.0, y(0.42), -0.42 * w], [1.52 * w, topo - olho + 0.05 * w, 1.52 * w]);
            // A ponta cai pelas costas: esticada para trás, de costas ela seria uma argola no meio da cabeça.
            a.via("capuz_ponta", "head", &r, &[[0.0, y(1.25), -0.90 * w], [0.0, y(1.38), -1.62 * w], [0.0, y(0.62), -2.12 * w], [0.0, y(-0.35), -2.22 * w]], &[[0.0, 0.95 * w, 0.85 * w], [0.5, 0.52 * w, 0.44 * w], [1.0, 0.10 * w, 0.10 * w]]);
            a.bola("capuz_gola", "chest", &r, [0.0, pei * 0.98, -pz * 0.05], [px * 0.98, p * 0.07 + 0.8, pz * 1.16]).tom = 0.04;
        }
        "coroa" | "tiara" => {
            let (r, o) = (a.tinta(c, "detalhe")?, a.tinta(if d.is_empty() { "vermelho" } else { d }, "principal")?);
            let y = |v: f32| olho + v * w;
            let coroa = nome == "coroa";
            let (de, ate, g) = if coroa { (0.95, 1.30, 1.40) } else { (0.74, 0.90, 1.34) };
            let f = a.via(nome, "head", &r, &[[0.0, y(de), 0.0], [0.0, y(ate), 0.0]], &[[0.0, g * w, (g + 0.12) * w], [1.0, g * w * 1.02, (g + 0.13) * w]]);
            (f.metal, f.tampa) = (0.5, [0.0, 0.0]);
            if coroa {
                for k in 0..8 {
                    let an = k as f32 / 8.0 * std::f32::consts::TAU;
                    let (s, q) = (an.sin() * g * w, an.cos() * (g + 0.12) * w);
                    let f = a.via(&format!("coroa_ponta{k}"), "head", &r, &[[s, y(1.18), q], [s * 1.06, y(1.82), q * 1.06]], &[[0.0, 0.30 * w, 0.18 * w], [1.0, 0.07 * w, 0.07 * w]]);
                    f.metal = 0.5;
                }
            }
            let f = a.bola("gema", "head", &o, [0.0, y((de + ate) * 0.5), (g + 0.12) * w], [0.17 * w, 0.18 * w, 0.12 * w]);
            (f.metal, f.tom) = (0.4, 0.15);
        }
        "bandana" | "faixa_testa" => {
            let r = a.tinta(c, "detalhe")?;
            let y = |v: f32| olho + v * w;
            let (rx, rz) = (1.40 * w, 1.50 * w);
            let lenco = nome == "bandana";
            if lenco {
                // Lenço esticado sobre o crânio, com a barra dobrada na testa.
                let (b, c, alto) = (y(0.62), y(0.85), topo + 0.20 * w);
                let mut perfil = vec![[0.0, rx * 0.99, rz * 0.99], [(c - b) / (alto - b), rx, rz]];
                perfil.extend([0.25f32, 0.5, 0.7, 0.85, 0.95, 1.0].map(|t| { let k = (1.0 - t.powf(2.0)).max(0.012).sqrt(); [(c - b + (alto - c) * t) / (alto - b), rx * k, rz * k] }));
                a.via("bandana", "head", &r, &[[0.0, b, 0.0], [0.0, c, 0.0], [0.0, alto, -0.05 * w]], &perfil).tampa = [0.0, 0.2];
            }
            let f = a.via(if lenco { "bandana_barra" } else { "faixa_testa" }, "head", &r, &[[0.0, y(0.54), 0.0], [0.0, y(if lenco { 0.80 } else { 0.92 }), 0.0]], &[[0.0, rx + 0.02 * w, rz + 0.02 * w], [1.0, rx + 0.04 * w, rz + 0.04 * w]]);
            (f.tampa, f.tom) = ([0.0, 0.0], if lenco { 0.10 } else { 0.0 });
            // O nó, e as pontas saindo dele: finas demais elas somem de perfil e parecem voar.
            a.bola("bandana_no", "head", &r, [0.0, y(0.66), -rz - 0.06 * w], [(0.28 * w).max(1.2), (0.24 * w).max(1.1), (0.24 * w).max(1.1)]).tom = 0.05;
            for s in [1.0f32, -1.0] {
                let g = (0.17 * w).max(0.9);
                let f = a.via(if s > 0.0 { "bandana_ponta" } else { "bandana_ponta_r" }, "head", &r, &[[s * 0.06 * w, y(0.66), -rz - 0.02 * w], [s * 0.28 * w, y(0.30), -rz - 0.50 * w], [s * 0.42 * w, y(-0.32), -rz - 0.86 * w]], &[[0.0, g, g], [1.0, g * 1.25, g * 0.85]]);
                (f.mola, f.prende) = (0.55, 55.0);
            }
        }
        "pena" => {
            let r = a.tinta(if c.is_empty() { "branco" } else { c }, "detalhe")?;
            let y = |v: f32| olho + v * w;
            // Nasce dentro da cabeça, para tocar também a careca, sai do lado da fita, sobe e tomba para trás.
            let f = a.via("pena", "head", &r, &[[0.88 * w, y(0.98), 0.36 * w], [1.48 * w, y(1.50), 0.18 * w], [1.88 * w, y(2.40), -0.45 * w], [1.68 * w, y(3.15), -1.35 * w]], &[[0.0, 0.12 * w, 0.16 * w], [0.30, (0.27 * w).max(1.2), 0.42 * w], [0.70, (0.27 * w).max(1.2), 0.42 * w], [1.0, 0.08 * w, 0.10 * w]]);
            f.tom = 0.05;
        }
        "kabuto" => {
            let (r, o) = (a.tinta(c, "metal")?, a.tinta(d, "detalhe")?);
            let y = |v: f32| olho + v * w;
            let (rx, rz) = (1.42 * w, 1.54 * w);
            let (b, c, alto) = (y(0.52), y(0.90), topo + 0.30 * w);
            let mut perfil = vec![[0.0, rx, rz], [(c - b) / (alto - b), rx, rz]];
            perfil.extend([0.25f32, 0.5, 0.7, 0.85, 0.95, 1.0].map(|t| { let k = (1.0 - t.powf(2.2)).max(0.012).sqrt(); [(c - b + (alto - c) * t) / (alto - b), rx * k, rz * k] }));
            let f = a.via("kabuto", "head", &r, &[[0.0, b, 0.0], [0.0, c, 0.0], [0.0, alto, -0.04 * w]], &perfil);
            (f.metal, f.tampa) = (0.45, [0.0, 0.2]);
            // Aba curta sobre os olhos.
            let f = a.bola("kabuto_aba", "head", &o, [0.0, y(0.60), 1.18 * w], [1.02 * w, 0.13 * w, 0.72 * w]);
            (f.metal, f.tom) = (0.4, 0.05);
            // Protetor de nuca em três lâminas, aberto no rosto.
            for k in 0..3 {
                let (q, de) = (k as f32, y(0.60 - 0.42 * k as f32));
                let g = 0.20 * w * q;
                a.via(&format!("nuca{k}"), "head", &r, &[[-rx - g, de - 0.20 * w, 0.30 * w], [-rx * 0.80 - g, de - 0.22 * w, -rz * 0.75 - g], [0.0, de - 0.24 * w, -rz - 0.10 * w - g], [rx * 0.80 + g, de - 0.22 * w, -rz * 0.75 - g], [rx + g, de - 0.20 * w, 0.30 * w]], &[[0.0, 0.20 * w, 0.30 * w], [1.0, 0.20 * w, 0.30 * w]]).tom = if k % 2 == 0 { 0.02 } else { -0.10 };
            }
            // Chifres chatos de ouro em V, presos na testa.
            for s in [1.0f32, -1.0] {
                let f = a.via(if s > 0.0 { "kabuto_chifre" } else { "kabuto_chifre_r" }, "head", &o, &[[s * 0.10 * w, y(0.95), rz + 0.04 * w], [s * 0.62 * w, y(1.50), rz + 0.02 * w], [s * 1.05 * w, y(2.15), rz * 0.92], [s * 1.16 * w, y(2.75), rz * 0.80]], &[[0.0, (0.20 * w).max(0.9), 0.14 * w], [0.6, (0.22 * w).max(1.1), 0.16 * w], [1.0, (0.12 * w).max(0.7), 0.12 * w]]);
                (f.metal, f.fino, f.tom) = (0.4, true, 0.10);
            }
            let f = a.bola("kabuto_disco", "head", &o, [0.0, y(1.02), rz + 0.05 * w], [0.26 * w, 0.26 * w, 0.12 * w]);
            (f.metal, f.tom) = (0.4, 0.14);
        }
        "mascara" => {
            let r = a.tinta(c, "principal")?;
            a.bola("mascara", "head", &r, [0.0, olho - 0.76 * w, 0.42 * w], [1.02 * w, 0.52 * w, 1.00 * w]);
        }
        "tapa_olho" => {
            let r = a.tinta(if c.is_empty() { "preto" } else { c }, "secundaria")?;
            a.bola("tapa_olho", "head", &r, [-0.58 * w, olho + 0.02 * w, 1.0 * w], [0.36 * w, 0.32 * w, 0.24 * w]);
            a.via("tapa_olho_tira", "head", &r, &[[0.0, olho + 0.40 * w, 0.0], [0.0, olho + 0.52 * w, 0.0]], &[[0.0, 1.24 * w, 1.34 * w], [1.0, 1.24 * w, 1.34 * w]]).tampa = [0.0, 0.0];
        }
        "chifres" => {
            let r = a.tinta(if c.is_empty() { "osso" } else { c }, "detalhe")?;
            for s in [1.0f32, -1.0] {
                a.via(if s > 0.0 { "chifre" } else { "chifre_r" }, "head", &r, &[[s * 0.62 * w, olho + 1.15 * w, 0.75 * w], [s * 0.95 * w, olho + 1.95 * w, 0.85 * w], [s * 0.88 * w, olho + 2.70 * w, 0.35 * w]], &[[0.0, 0.26 * w, 0.26 * w], [0.5, 0.18 * w, 0.18 * w], [1.0, 0.04 * w, 0.04 * w]]);
            }
        }
        n => {
            adereco::aderecar(a, n, c, d, e)?;
        }
    }
    let _ = (pele, braco);
    Ok(())
}
