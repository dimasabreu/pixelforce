//! Os corpos que o `criar` sabe fazer: medidas, rosto, cores e roupa de partida de cada um. Aqui não há
//! desenho: gente, bicho em pé, osso, pedra e lata são linhas da mesma tabela.

use pf_core::color::Rgb;

/// De que o corpo é feito: decide que formas a pele à mostra vira.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Materia {
    Carne,
    Osso,
    Pedra,
    Lata,
    /// Enfaixado, como a múmia.
    Faixas,
}

/// Como a ponta do focinho termina.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nariz {
    /// Botão escuro de cão, gato, urso e coelho.
    Botao,
    /// Dois furos na própria pele: réptil.
    Furos,
    /// Disco com dois furos: porco e boi.
    Disco,
    /// Nada: bico.
    Nenhum,
}

/// Focinho ou bico. Medidas em meias larguras do rosto.
#[derive(Clone, Copy, Debug)]
pub struct Focinho {
    pub comp: f32,
    pub larg: f32,
    pub alto: f32,
    /// Quanto sobra da largura e da altura na ponta.
    pub fecha: [f32; 2],
    /// Altura do centro na base e quanto a ponta desce.
    pub y: f32,
    pub cai: f32,
    /// Quanto a testa recua da sobrancelha ao alto da cabeça.
    pub testa: f32,
    pub nariz: Nariz,
    pub cor: Rgb,
    /// 1 = presa que desce de cima, -1 = que sobe de baixo.
    pub presa: i8,
    pub argola: bool,
}

/// Rosto de partida.
#[derive(Clone, Copy, Debug)]
pub struct Cara {
    /// Nariz, queixo, mandíbula, crânio, largura, olho e distância entre os olhos, em vezes o normal.
    pub forma: [f32; 7],
    pub orelhas: &'static str,
    pub boca: &'static str,
    pub cenho: &'static str,
    /// iris | ponto | brilho | caveira
    pub tipo: &'static str,
    pub olho: &'static str,
    pub esclera: Option<Rgb>,
    pub rubor: bool,
    pub focinho: Option<Focinho>,
}

#[derive(Clone, Copy, Debug)]
pub struct Raca {
    pub nome: &'static str,
    /// Nomes na frase, no masculino e no feminino.
    pub m: &'static str,
    pub f: &'static str,
    pub sobre: &'static str,
    /// Px dos pés ao alto do crânio, para um elenco feito sem dizer altura sair em escala.
    pub altura: f32,
    /// Quantas cabeças a mais ou a menos que uma pessoa da mesma altura.
    pub cabecas: f32,
    /// Ombro, tronco, pernas, braço e grossura, em vezes o comum.
    pub corpo: [f32; 5],
    /// Quadril largo e cintura fina.
    pub curva: bool,
    pub materia: Materia,
    pub porte: &'static str,
    pub pele: &'static str,
    /// Focinho e barriga; vazio = a da pele.
    pub claro: &'static str,
    /// Desenho da pele, na cor do cabelo: "" ou "listras".
    pub pelagem: &'static str,
    pub cabelo: &'static str,
    /// Cor da roupa quando ninguém diz.
    pub principal: &'static str,
    /// Corte, franja e barba.
    pub penteado: [&'static str; 3],
    pub roupa: &'static [&'static str],
    /// Partes do corpo que ele tem com qualquer roupa: cauda, chifres, garras.
    pub partes: &'static [&'static str],
    /// Arma e escudo de quem é pedido só pelo nome da raça.
    pub arma: [&'static str; 2],
    /// "Goblin azul" fala da pele; "elfo azul", da roupa.
    pub da_pele: bool,
    pub cara: Cara,
}

const AMARELA: Option<Rgb> = Some([245, 214, 92]);

const GENTE: Raca = Raca {
    nome: "humano",
    m: "humano homem rapaz pessoa npc moco human man guy person",
    f: "",
    sobre: "homem",
    altura: crate::criar::PESSOA,
    cabecas: 0.0,
    corpo: [1.06, 1.0, 1.0, 1.0, 1.0],
    curva: false,
    materia: Materia::Carne,
    porte: "",
    pele: "clara",
    claro: "",
    pelagem: "",
    cabelo: "castanho",
    principal: "azul",
    penteado: ["curto", "", ""],
    roupa: &["tunica", "calca", "cinto", "botas"],
    partes: &[],
    arma: ["", ""],
    da_pele: false,
    cara: Cara { forma: [1.15, 1.04, 1.12, 0.95, 1.0, 0.95, 1.0], orelhas: "humana", boca: "seria", cenho: "grossa", tipo: "iris", olho: "#5a3a22", esclera: None, rubor: false, focinho: None },
};

/// Focinho de cão: os outros partem dele.
const CAO: Focinho = Focinho { comp: 1.10, larg: 0.54, alto: 0.58, fecha: [0.62, 0.50], y: -0.48, cai: 0.12, testa: 0.55, nariz: Nariz::Botao, cor: [38, 32, 42], presa: 1, argola: false };

/// Bicho em pé: pele é pelagem, e a cor dita é dela.
const FERA: Raca = Raca {
    da_pele: true,
    // Crânio baixo e queixo curto: na mesma altura de cabeça a cara sairia larga demais.
    cabecas: 0.80,
    penteado: ["careca", "", ""],
    cara: Cara { forma: [0.0, 0.66, 0.96, 0.56, 1.0, 0.86, 1.02], orelhas: "lobo", boca: "neutra", cenho: "nenhuma", tipo: "iris", olho: "#6a2a18", esclera: AMARELA, rubor: false, focinho: Some(CAO) },
    ..GENTE
};

pub static RACAS: &[Raca] = &[
    GENTE,
    Raca {
        nome: "humana", m: "", f: "humana mulher moca woman", sobre: "mulher", altura: 107.0, corpo: [0.92, 1.0, 1.0, 1.0, 0.92], curva: true, penteado: ["longo", "lateral", ""],
        cara: Cara { forma: [1.0, 1.0, 1.0, 1.0, 1.0, 1.05, 1.0], boca: "neutra", cenho: "neutra", olho: "#3f7d4a", rubor: true, ..GENTE.cara },
        ..GENTE
    },
    Raca {
        nome: "elfo", m: "elfo elf", sobre: "elfo de orelhas compridas", corpo: [1.0, 0.98, 1.0, 1.02, 0.94], cabelo: "loiro", penteado: ["longo", "nenhuma", ""], roupa: &["tunica:verde_escuro", "calca", "cinto", "botas_altas"],
        cara: Cara { forma: [1.1, 1.06, 1.04, 0.97, 0.98, 1.0, 1.0], orelhas: "elfo", cenho: "neutra", olho: "#2f8f6b", ..GENTE.cara },
        ..GENTE
    },
    Raca {
        nome: "elfa", m: "", f: "elfa", sobre: "elfa de orelhas compridas", altura: 107.0, corpo: [0.90, 0.98, 1.0, 1.0, 0.90], curva: true, cabelo: "prata", penteado: ["coque", "lateral", ""], roupa: &["tunica:azul", "calca", "cinto", "botas_altas"],
        cara: Cara { forma: [1.0, 1.0, 0.97, 1.0, 1.0, 1.15, 1.0], orelhas: "elfo", boca: "sorriso", cenho: "neutra", olho: "#226fd6", rubor: true, ..GENTE.cara },
        ..GENTE
    },
    Raca {
        nome: "anao", m: "anao dwarf", f: "ana", sobre: "anão largo e barbudo", altura: 88.0, cabecas: -0.55, corpo: [1.34, 1.42, 0.80, 1.05, 1.36], pele: "rosada", cabelo: "ruivo", penteado: ["medio", "nenhuma", "longa"],
        cara: Cara { forma: [2.0, 1.0, 1.25, 0.84, 1.08, 0.92, 1.0], olho: "#4a3020", rubor: true, ..GENTE.cara },
        ..GENTE
    },
    Raca {
        nome: "goblin", m: "goblin duende hobgoblin kobold", f: "goblina", sobre: "goblin de orelhas enormes", altura: 83.0, cabecas: -0.55, corpo: [0.98, 1.06, 0.86, 1.22, 0.86], pele: "#86b84e", principal: "marrom", penteado: ["careca", "", ""], roupa: &["regata:couro", "calcao", "cinto"], da_pele: true,
        cara: Cara { forma: [3.2, 0.92, 0.94, 0.80, 1.02, 1.12, 1.05], orelhas: "goblin", boca: "presas", cenho: "brava", olho: "#a3260e", esclera: AMARELA, ..GENTE.cara },
        ..GENTE
    },
    Raca {
        nome: "orc", m: "orc orque", f: "orca orquisa", sobre: "orc de presas", altura: 121.0, corpo: [1.42, 1.08, 0.96, 1.12, 1.34], pele: "#6f9a4a", cabelo: "preto", principal: "marrom", penteado: ["moicano", "", ""], roupa: &["armadura_couro", "calca", "cinto", "botas"], da_pele: true,
        cara: Cara { forma: [1.1, 1.12, 1.35, 0.80, 1.04, 0.85, 1.0], orelhas: "pontuda", boca: "presas", cenho: "brava", olho: "#b8341c", esclera: AMARELA, ..GENTE.cara },
        ..GENTE
    },
    Raca {
        nome: "morto", m: "morto zumbi morto_vivo undead zombie carnical ghoul", f: "morta morta_viva", sobre: "zumbi", corpo: [1.0, 1.0, 1.0, 1.04, 0.86], pele: "#a9bdb8", cabelo: "cinza", principal: "cinza_escuro", penteado: ["raspado", "", ""], roupa: &["camiseta:cinza_escuro", "calca:marrom_escuro"], da_pele: true,
        cara: Cara { forma: [0.9, 1.04, 1.0, 0.95, 0.98, 1.0, 1.0], cenho: "nenhuma", olho: "#7de0c0", ..GENTE.cara },
        ..GENTE
    },
    Raca {
        nome: "demonio", m: "demonio diabo tiefling demon devil", f: "demonia diaba succubus sucubo", sobre: "demônio de chifres", altura: 118.0, corpo: [1.14, 1.0, 1.0, 1.06, 1.04], pele: "#c8504a", cabelo: "preto", principal: "vinho", penteado: ["espetado", "", ""], roupa: &["regata:vinho", "calca:preto", "cinto", "botas"], partes: &["chifres"], da_pele: true,
        cara: Cara { forma: [1.1, 1.08, 1.08, 0.95, 1.0, 0.98, 1.0], orelhas: "pontuda", cenho: "brava", olho: "#ffb02e", esclera: AMARELA, ..GENTE.cara },
        ..GENTE
    },
    Raca {
        nome: "felino", m: "felino homem_gato", f: "felina mulher_gato catgirl nekomimi garota_gato", sobre: "pessoa com orelhas e cauda de gato", altura: 107.0, corpo: [0.96, 0.98, 1.0, 1.0, 0.92], curva: true, penteado: ["medio", "lateral", ""], partes: &["cauda_gato:cabelo"], da_pele: true,
        cara: Cara { forma: [0.7, 0.95, 1.0, 0.95, 1.02, 1.2, 1.04], orelhas: "felina", boca: "sorriso", cenho: "neutra", olho: "#d8a020", ..GENTE.cara },
        ..GENTE
    },
    // Gente de outros tamanhos e de outra vida.
    Raca {
        nome: "crianca", m: "crianca menino garoto kid boy child", f: "menina garota girl", sobre: "menino ou menina", altura: 74.0, corpo: [0.92, 1.02, 0.94, 0.98, 0.90], principal: "amarelo", roupa: &["camisa:amarelo", "calca:azul_escuro", "sapatos"],
        cara: Cara { forma: [0.8, 0.94, 0.94, 1.0, 1.0, 1.15, 1.0], boca: "sorriso", cenho: "neutra", rubor: true, ..GENTE.cara },
        ..GENTE
    },
    Raca {
        nome: "gnomo", m: "gnomo gnome", f: "gnoma gnomida", sobre: "gnomo de nariz grande e gorro pontudo", altura: 72.0, cabecas: -0.45, corpo: [1.10, 1.26, 0.82, 1.02, 1.10], pele: "rosada", cabelo: "branco", penteado: ["medio", "nenhuma", "cheia"], roupa: &["tunica:azul", "calca:marrom", "cinto", "botas", "chapeu_mago:vermelho"],
        cara: Cara { forma: [2.4, 0.95, 1.10, 0.84, 1.06, 1.05, 1.0], orelhas: "pontuda", boca: "sorriso", olho: "#3a62b0", rubor: true, ..GENTE.cara },
        ..GENTE
    },
    Raca {
        nome: "halfling", m: "halfling hobbit pequenino", f: "", sobre: "halfling descalço", altura: 77.0, cabecas: -0.20, corpo: [1.02, 1.12, 0.90, 1.0, 1.04], pele: "rosada", penteado: ["curto", "", ""], roupa: &["camisa:branco", "colete:verde", "calcao:marrom", "cinto"],
        cara: Cara { forma: [1.2, 0.98, 1.05, 0.95, 1.03, 1.05, 1.0], orelhas: "pontuda", boca: "sorriso", rubor: true, ..GENTE.cara },
        ..GENTE
    },
    Raca {
        nome: "vampiro", m: "vampiro vampire dracula", f: "vampira vampiress", sobre: "vampiro pálido, de capa e gola alta", altura: 113.0, corpo: [1.04, 1.0, 1.0, 1.0, 0.92], pele: "#dcd4e2", cabelo: "preto", principal: "vinho", penteado: ["curto", "nenhuma", ""], roupa: &["camisa:branco", "colete:vinho:ouro", "calca:preto", "cinto", "botas_altas:preto", "capa:preto:vermelho", "gola_alta:preto:vermelho"],
        cara: Cara { forma: [1.1, 1.08, 1.02, 0.95, 0.98, 1.0, 1.0], orelhas: "pontuda", boca: "caninos", cenho: "brava", olho: "#d42236", ..GENTE.cara },
        ..GENTE
    },
    Raca {
        nome: "troll", m: "troll trol", f: "", sobre: "troll de braços compridos e nariz enorme", altura: 138.0, corpo: [1.18, 1.06, 0.88, 1.30, 1.06], pele: "#5f9490", cabelo: "laranja", principal: "marrom", penteado: ["moicano", "", ""], roupa: &["regata:couro", "calcao", "cinto"], arma: ["clava", ""], da_pele: true,
        cara: Cara { forma: [3.0, 1.15, 1.14, 0.78, 1.0, 0.88, 0.96], orelhas: "goblin", boca: "presas", cenho: "brava", olho: "#b8341c", esclera: AMARELA, ..GENTE.cara },
        ..GENTE
    },
    Raca {
        nome: "ogro", m: "ogro ogre", f: "ogra", sobre: "ogro barrigudo", altura: 143.0, corpo: [1.40, 1.14, 0.88, 1.10, 1.36], porte: "gordo", pele: "#a8a058", cabelo: "marrom_escuro", principal: "marrom", penteado: ["careca", "", ""], roupa: &["regata:marrom_escuro", "calcao", "cinto", "bracadeiras"], arma: ["clava", ""], da_pele: true,
        cara: Cara { forma: [1.8, 1.05, 1.40, 0.78, 1.08, 0.82, 0.96], orelhas: "goblin", boca: "presas", cenho: "brava", olho: "#4a2a18", ..GENTE.cara },
        ..GENTE
    },
    Raca {
        nome: "mumia", m: "mumia mummy", f: "", sobre: "múmia enfaixada", corpo: [1.0, 1.0, 1.0, 1.04, 0.94], materia: Materia::Faixas, pele: "#dccda2", cabelo: "cinza", principal: "bege", penteado: ["careca", "", ""], roupa: &[], partes: &["tiras"], da_pele: true,
        cara: Cara { forma: [0.4, 1.0, 1.0, 0.95, 1.0, 1.0, 1.0], orelhas: "nenhuma", boca: "nenhuma", cenho: "nenhuma", tipo: "brilho", olho: "#e8483a", ..GENTE.cara },
        ..GENTE
    },
    // Sem carne.
    Raca {
        nome: "esqueleto", m: "esqueleto skeleton ossada", f: "", sobre: "esqueleto: ossos à mostra onde não há roupa", corpo: [1.04, 1.0, 1.0, 1.04, 0.84], materia: Materia::Osso, pele: "#ebe0bd", cabelo: "cinza", principal: "vinho", penteado: ["careca", "", ""], roupa: &["trapo:vinho", "cinto:marrom_escuro"], arma: ["espada", ""], da_pele: true,
        cara: Cara { forma: [0.0, 1.06, 0.94, 0.84, 0.98, 1.30, 0.98], orelhas: "nenhuma", boca: "dentes", cenho: "nenhuma", tipo: "caveira", olho: "#ff6a3c", ..GENTE.cara },
        ..GENTE
    },
    Raca {
        nome: "golem", m: "golem golem_pedra homem_pedra", f: "", sobre: "golem de blocos de pedra, com núcleo aceso", altura: 138.0, cabecas: 1.1, corpo: [1.85, 1.10, 0.84, 1.22, 2.0], materia: Materia::Pedra, pele: "#8f8c88", cabelo: "#4a793c", principal: "#46d0ce", penteado: ["careca", "", ""], roupa: &[], da_pele: true,
        cara: Cara { forma: [0.0, 0.76, 1.0, 0.56, 1.06, 1.05, 0.98], orelhas: "nenhuma", boca: "nenhuma", cenho: "brava", tipo: "brilho", olho: "#46d0ce", ..GENTE.cara },
        ..GENTE
    },
    Raca {
        nome: "robo", m: "robo robot androide automato android ciborgue cyborg mecha", f: "androida", sobre: "robô de lata, com antena e luz no peito", altura: 116.0, corpo: [1.22, 1.04, 0.92, 1.06, 1.24], materia: Materia::Lata, pele: "aco", cabelo: "cinza_escuro", principal: "#3ad8e8", penteado: ["careca", "", ""], roupa: &[], partes: &["antena"], da_pele: true,
        cara: Cara { forma: [0.0, 0.84, 1.0, 0.70, 1.02, 1.05, 0.98], orelhas: "nenhuma", boca: "grade", cenho: "nenhuma", tipo: "brilho", olho: "#4ae8f4", ..GENTE.cara },
        ..GENTE
    },
    // Bichos em pé.
    Raca {
        nome: "lobisomem", m: "lobisomem werewolf homem_lobo lobo_humanoide licantropo worgen", f: "loba_mulher mulher_lobo", sobre: "lobo em pé, de garras", altura: 127.0, corpo: [1.34, 1.02, 0.96, 1.18, 1.20], pele: "#6f6874", claro: "#b9afb0", cabelo: "#4a4452", principal: "marrom_escuro", roupa: &["calcao:marrom_escuro", "cinto"], partes: &["cauda_lobo", "garras", "gola_pele:cabelo"],
        ..FERA
    },
    Raca {
        nome: "raposa", m: "fox homem_raposa raposa_humanoide foxfolk vulpera", f: "mulher_raposa vixen", sobre: "raposa em pé, de cauda cheia", altura: 102.0, cabecas: 0.55, corpo: [0.96, 0.98, 1.0, 1.0, 0.92], pele: "#d9772f", claro: "#f6e8d2", cabelo: "#4a2c24", principal: "verde_escuro", roupa: &["tunica:verde_escuro", "calca", "cinto", "botas"], partes: &["cauda_raposa"],
        cara: Cara { forma: [0.0, 0.62, 0.90, 0.56, 1.0, 0.94, 1.02], orelhas: "raposa", olho: "#2f7a3a", esclera: None, focinho: Some(Focinho { comp: 1.05, larg: 0.46, alto: 0.52, fecha: [0.42, 0.34], y: -0.44, presa: 0, ..CAO }), ..FERA.cara },
        ..FERA
    },
    Raca {
        nome: "urso", m: "bear homem_urso urso_humanoide bearfolk pandaren", f: "mulher_urso ursa", sobre: "urso em pé", altura: 135.0, cabecas: 0.85, corpo: [1.46, 1.12, 0.88, 1.06, 1.46], pele: "#7d5438", claro: "#c9a47c", cabelo: "#54362a", principal: "azul_escuro", roupa: &["calcao:azul_escuro", "cinto"], partes: &["garras"],
        cara: Cara { forma: [0.0, 0.68, 1.08, 0.56, 1.06, 0.74, 0.92], orelhas: "urso", olho: "#2a1a18", esclera: None, tipo: "ponto", focinho: Some(Focinho { comp: 0.78, larg: 0.58, alto: 0.58, fecha: [0.80, 0.68], testa: 0.40, presa: 0, ..CAO }), ..FERA.cara },
        ..FERA
    },
    Raca {
        nome: "leao", m: "lion homem_leao leao_humanoide leonino leonin lionman", f: "mulher_leao leoa leonina lioness", sobre: "leão em pé, de juba", altura: 127.0, cabecas: 0.70, corpo: [1.30, 1.02, 0.96, 1.06, 1.16], pele: "#dba454", claro: "#f6e6c4", cabelo: "#9c5426", principal: "vermelho", penteado: ["juba", "nenhuma", ""], roupa: &["saia:vermelho:ouro", "cinto", "bracadeiras"], partes: &["cauda_leao", "garras"],
        cara: Cara { forma: [0.0, 0.76, 1.08, 0.60, 1.0, 0.82, 0.98], orelhas: "urso", olho: "#7a3a10", focinho: Some(Focinho { comp: 0.70, larg: 0.60, alto: 0.60, fecha: [0.80, 0.70], testa: 0.45, cor: [120, 52, 48], ..CAO }), ..FERA.cara },
        ..FERA
    },
    Raca {
        nome: "tigre", m: "tiger homem_tigre tigre_humanoide", f: "mulher_tigre tigresa tigress", sobre: "tigre em pé, listrado", altura: 124.0, cabecas: 0.75, corpo: [1.26, 1.02, 0.96, 1.06, 1.12], pele: "#e08a3a", claro: "#f8ecd8", cabelo: "#2e2830", pelagem: "listras", principal: "azul_escuro", roupa: &["calca:azul_escuro", "cinto", "bracadeiras"], partes: &["cauda_tigre", "garras"],
        cara: Cara { forma: [0.0, 0.76, 1.08, 0.58, 1.02, 0.84, 1.0], orelhas: "urso", olho: "#2f7a3a", focinho: Some(Focinho { comp: 0.64, larg: 0.60, alto: 0.58, fecha: [0.80, 0.70], testa: 0.40, cor: [196, 104, 108], ..CAO }), ..FERA.cara },
        ..FERA
    },
    // Pelo liso: onça e puma também são ele, noutra cor.
    Raca {
        nome: "pantera", m: "panther homem_pantera pantera_humanoide khajiit", f: "mulher_pantera", sobre: "pantera em pé, de pelo liso", altura: 121.0, cabecas: 0.75, corpo: [1.18, 1.0, 0.98, 1.06, 1.06], pele: "#4a4558", claro: "#7d7488", cabelo: "#2a2634", principal: "vinho", roupa: &["calca:vinho", "cinto", "bracadeiras"], partes: &["cauda_gato", "garras"],
        cara: Cara { forma: [0.0, 0.76, 1.04, 0.58, 1.0, 0.86, 1.0], orelhas: "urso", olho: "#7ab83a", focinho: Some(Focinho { comp: 0.60, larg: 0.56, alto: 0.54, fecha: [0.80, 0.70], testa: 0.40, cor: [44, 34, 48], ..CAO }), ..FERA.cara },
        ..FERA
    },
    Raca {
        nome: "gato", m: "cat catfolk tabaxi gato_humanoide", f: "gata", sobre: "gato em pé", altura: 96.0, cabecas: 0.35, corpo: [0.96, 0.98, 1.0, 1.0, 0.92], pele: "#8f8d99", claro: "#efe9e2", cabelo: "#5c5a68", principal: "azul", roupa: &["tunica:azul", "calca", "cinto", "botas"], partes: &["cauda_gato"],
        cara: Cara { forma: [0.0, 0.76, 1.04, 0.70, 1.02, 0.96, 1.02], orelhas: "felina", olho: "#4a8a2c", focinho: Some(Focinho { comp: 0.40, larg: 0.48, alto: 0.38, fecha: [0.80, 0.74], y: -0.50, testa: 0.16, cor: [214, 118, 128], presa: 0, ..CAO }), ..FERA.cara },
        ..FERA
    },
    Raca {
        nome: "cachorro", m: "cao dog hound mastim vira_lata homem_cachorro cachorro_humanoide", f: "cadela cachorra mulher_cachorro", sobre: "cachorro em pé", altura: 107.0, cabecas: 0.60, corpo: [1.08, 1.0, 0.98, 1.0, 1.0], pele: "#a8733f", claro: "#efdcbc", cabelo: "#5e3b24", principal: "vermelho", roupa: &["tunica:vermelho", "calca", "cinto", "botas"], partes: &["cauda_lobo"],
        cara: Cara { forma: [0.0, 0.72, 1.0, 0.60, 1.0, 0.88, 1.0], orelhas: "lobo", olho: "#3a2418", esclera: None, focinho: Some(Focinho { comp: 0.78, larg: 0.52, alto: 0.52, fecha: [0.72, 0.62], y: -0.46, testa: 0.36, presa: 0, ..CAO }), ..FERA.cara },
        ..FERA
    },
    Raca {
        nome: "rato", m: "rat mouse camundongo homem_rato rato_humanoide skaven ratfolk", f: "rata ratazana mulher_rato", sobre: "rato em pé, de cauda comprida", altura: 85.0, cabecas: 0.20, corpo: [1.02, 1.06, 0.88, 1.12, 1.06], pele: "#8d8280", claro: "#cfc0b8", cabelo: "#645a5c", principal: "marrom", roupa: &["regata:marrom", "calcao", "cinto"], partes: &["cauda_rato"],
        cara: Cara { forma: [0.0, 0.60, 0.86, 0.54, 0.98, 0.92, 1.0], orelhas: "rato", olho: "#a01c1c", tipo: "ponto", focinho: Some(Focinho { comp: 1.00, larg: 0.48, alto: 0.52, fecha: [0.32, 0.30], y: -0.42, cai: 0.20, cor: [222, 128, 132], ..CAO }), ..FERA.cara },
        ..FERA
    },
    Raca {
        nome: "coelho", m: "rabbit bunny hare lebre homem_coelho coelho_humanoide bunnyfolk usagi", f: "mulher_coelho coelha coelhinha", sobre: "coelho em pé, de orelhas compridas", altura: 96.0, cabecas: 0.35, corpo: [0.96, 0.98, 1.0, 1.0, 0.92], pele: "#eadfd2", claro: "#fffaf2", cabelo: "#c9b6a4", principal: "azul", roupa: &["tunica:azul", "calca", "cinto", "botas"], partes: &["cauda_coelho"],
        cara: Cara { forma: [0.0, 0.76, 1.0, 0.74, 1.04, 1.02, 1.04], orelhas: "coelho", olho: "#b03a4a", esclera: None, focinho: Some(Focinho { comp: 0.34, larg: 0.46, alto: 0.38, fecha: [0.80, 0.76], y: -0.52, testa: 0.14, cor: [226, 130, 140], presa: 0, ..CAO }), ..FERA.cara },
        ..FERA
    },
    Raca {
        nome: "javali", m: "boar homem_javali homem_porco porco_humanoide javali_humanoide pigman piglin quilboar", f: "javalina mulher_javali", sobre: "javali em pé, de presas", altura: 121.0, cabecas: 0.85, corpo: [1.38, 1.10, 0.88, 1.06, 1.36], pele: "#a06a54", claro: "#d89a84", cabelo: "#3e2a26", principal: "marrom_escuro", penteado: ["moicano", "", ""], roupa: &["calcao:marrom_escuro", "cinto", "ombreiras_couro"], arma: ["machado", ""], partes: &["cascos"],
        cara: Cara { forma: [0.0, 0.70, 1.16, 0.56, 1.04, 0.70, 0.98], orelhas: "porco", olho: "#5a1a10", focinho: Some(Focinho { comp: 0.94, larg: 0.54, alto: 0.60, fecha: [0.84, 0.68], y: -0.48, testa: 0.60, nariz: Nariz::Disco, cor: [70, 34, 36], presa: -1, ..CAO }), ..FERA.cara },
        ..FERA
    },
    Raca {
        nome: "minotauro", m: "minotauro minotaur homem_touro touro_humanoide tauren", f: "minotaura mulher_touro", sobre: "minotauro de chifres, argola e cascos", altura: 143.0, cabecas: 0.85, corpo: [1.50, 1.06, 0.92, 1.10, 1.44], pele: "#7d4c34", claro: "#b98a68", cabelo: "#3c2822", principal: "vinho", roupa: &["saia:vinho:ouro", "cinto", "bracadeiras"], arma: ["machado_grande", ""], partes: &["chifres_touro", "cauda_touro", "cascos", "gola_pele:cabelo"],
        cara: Cara { forma: [0.0, 0.74, 1.04, 0.58, 1.0, 0.72, 1.06], orelhas: "touro", olho: "#a0200c", focinho: Some(Focinho { comp: 0.98, larg: 0.58, alto: 0.62, fecha: [0.90, 0.76], y: -0.50, cai: 0.22, testa: 0.50, nariz: Nariz::Disco, cor: [44, 26, 30], presa: 0, argola: true }), ..FERA.cara },
        ..FERA
    },
    Raca {
        nome: "lagarto", m: "lizard homem_lagarto lagarto_humanoide lizardman lizardfolk reptiliano argoniano saurio homem_reptil", f: "mulher_lagarto", sobre: "homem-lagarto de crista e cauda grossa", altura: 121.0, cabecas: 0.85, corpo: [1.16, 1.04, 0.94, 1.06, 1.06], pele: "#549254", claro: "#d4d68e", cabelo: "#c25a2c", principal: "couro", roupa: &["saia:couro:osso", "cinto", "bracadeiras", "ombreiras_couro"], arma: ["lanca", ""], partes: &["cauda_lagarto", "garras", "crista"],
        cara: Cara { forma: [0.0, 0.60, 1.0, 0.46, 0.96, 0.84, 1.10], orelhas: "nenhuma", olho: "#2a1a10", focinho: Some(Focinho { comp: 1.20, larg: 0.60, alto: 0.52, fecha: [0.68, 0.50], y: -0.44, cai: 0.10, testa: 0.55, nariz: Nariz::Furos, cor: [30, 40, 32], ..CAO }), ..FERA.cara },
        ..FERA
    },
    Raca {
        nome: "draconato", m: "draconato dragonborn homem_dragao dragao_humanoide meio_dragao", f: "mulher_dragao draconata", sobre: "gente-dragão de chifres e escamas", altura: 129.0, cabecas: 0.85, corpo: [1.32, 1.04, 0.96, 1.06, 1.18], pele: "#ac3c2c", claro: "#eac47a", cabelo: "#5a2020", principal: "azul_escuro", roupa: &["escamas:ferro", "saia:azul_escuro:ouro", "cinto", "bracadeiras"], arma: ["montante", ""], partes: &["chifres_dragao", "cauda_lagarto", "garras"],
        cara: Cara { forma: [0.0, 0.66, 1.10, 0.52, 1.0, 0.82, 1.06], orelhas: "nenhuma", olho: "#301008", focinho: Some(Focinho { comp: 1.10, larg: 0.62, alto: 0.60, fecha: [0.74, 0.58], y: -0.46, cai: 0.14, testa: 0.50, nariz: Nariz::Furos, cor: [52, 18, 18], ..CAO }), ..FERA.cara },
        ..FERA
    },
    Raca {
        nome: "passaro", m: "bird ave homem_passaro homem_corvo corvo_humanoide passaro_humanoide kenku tengu aarakocra homem_aguia birdman", f: "mulher_passaro passara", sobre: "ave em pé, de bico e cauda de penas", altura: 110.0, cabecas: 0.55, corpo: [1.06, 1.0, 1.0, 1.02, 0.94], pele: "#454458", claro: "#e0a63c", cabelo: "#2c2a3a", principal: "vinho", penteado: ["espetado", "nenhuma", ""], roupa: &["tunica:vinho", "calca", "cinto", "botas_altas"], partes: &["cauda_pena:cabelo"],
        cara: Cara { forma: [0.0, 0.62, 0.90, 0.66, 0.98, 0.94, 1.04], orelhas: "nenhuma", olho: "#1c1018", focinho: Some(Focinho { comp: 1.10, larg: 0.36, alto: 0.44, fecha: [0.14, 0.16], y: -0.36, cai: 0.42, testa: 0.45, nariz: Nariz::Nenhum, cor: [60, 40, 20], presa: 0, argola: false }), ..FERA.cara },
        ..FERA
    },
];

/// A raça pelo nome da tabela; vazio = humano.
pub fn raca(n: &str) -> Option<&'static Raca> {
    let n = crate::nomes::limpar(n);
    RACAS.iter().find(|r| r.nome == n || (n.is_empty() && r.nome == "humano"))
}

pub fn nomes_das_racas() -> Vec<&'static str> {
    RACAS.iter().map(|r| r.nome).collect()
}

/// A raça pelo nome que se dá numa frase, e se ele diz que é mulher.
pub(crate) fn achar_raca(p: &str) -> Option<(&'static Raca, bool)> {
    let tem = |l: &str| l.split(' ').any(|x| !x.is_empty() && x == p);
    RACAS.iter().find_map(|r| if tem(r.f) { Some((r, true)) } else if r.nome == p || tem(r.m) { Some((r, false)) } else { None })
}
