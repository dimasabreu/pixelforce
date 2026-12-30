//! Biomas: a paleta de cada um, por material, e o que nasce nele.
use crate::cores::rgb;
use pf_core::Palette;

/// Rampas do escuro ao claro. Quem desenha pede o tom pelo material, nunca uma cor.
pub struct Bioma {
    pub nome: &'static str,
    pub masmorra: bool,
    pub agua: Vec<u8>,
    pub terra: Vec<u8>,
    pub grama: Vec<u8>,
    pub pedra: Vec<u8>,
    pub rocha: Vec<u8>,
    pub folha: Vec<u8>,
    pub pinho: Vec<u8>,
    pub flor: Vec<u8>,
    pub madeira: Vec<u8>,
    pub verm: Vec<u8>,
    pub ouro: Vec<u8>,
    pub telha: Vec<u8>,
    pub reboco: Vec<u8>,
    pub sombra: Vec<u8>,
    /// Cor do contorno para cada índice: o tom mais escuro do mesmo material.
    pub escuro: Vec<u8>,
}
impl Bioma {
    pub fn neve(&self) -> bool {
        self.nome == "neve"
    }
    /// Verde de planta: a grama, ou a folha onde o chão não é verde (neve e areia).
    pub fn verde(&self) -> &[u8] {
        if matches!(self.nome, "neve" | "deserto") { &self.folha } else { &self.grama }
    }
    /// O que se assenta em cima de pedra e madeira: musgo, neve ou nada (no deserto e na masmorra).
    pub fn musgo(&self) -> Option<&[u8]> {
        match self.nome {
            "deserto" | "masmorra" => None,
            "neve" => Some(&self.grama),
            _ => Some(&self.grama[1..]),
        }
    }
}

/// (nome genérico, peso)
pub type Pesos = &'static [(&'static str, f32)];

pub struct Receita {
    pub nome: &'static str,
    pub desc: &'static str,
    /// Rampas do escuro ao claro, na ordem de `montar`.
    cores: [&'static str; 14],
    pub masmorra: bool,
    /// Cobertura de mata, de mato alto e de flores e miudezas do chão (0..1).
    pub mata: f32,
    pub mato: f32,
    pub miudo: f32,
    /// Árvores dos bosques: cada bosque puxa para uma espécie.
    pub arvores: Pesos,
    /// Vegetação baixa entre as árvores, pedras e achados soltos no campo.
    pub sub: Pesos,
    /// O que entra quando ninguém diz (veja `compor::ELEMENTOS`), com a chance de cada um.
    pub padrao: Pesos,
}

pub const RECEITAS: &[Receita] = &[
    Receita {
        nome: "campo",
        desc: "prado verde com rio, ponte, praça de pedra, bosques e platô",
        cores: [
            "1c4377 2763a3 3a89c4 6cbfdd d6f3ee", "5a3840 87563f b67f50 d6a76c eccb92", "1c5148 2a7446 4c9a44 82be4c c0dd66",
            "3b3f56 5f6479 898ea0 b3b6bc dbdad0", "2f2840 5a4450 87665a b18f6e dcc294", "15303f 1d5649 2f8145 64ad43 b2d655",
            "10273a 164548 22664e 3d8d54 84b860", "5a1f4e 96306a cc5584 f08ca6 ffcfd4", "2c1c2e 54343a 835040 ad7848 d6a66a", "7a1f35 c73a3b f5efe2",
            "85491f dd9b30 fae17b", "571f36 93373a c8603f ec9a5c", "7a6a6c b3a08c ddcaa4 f6ecd2", "1d3f4c",
        ],
        masmorra: false,
        mata: 0.42,
        mato: 0.34,
        miudo: 0.60,
        arvores: &[("carvalho", 3.0), ("pinheiro", 1.2), ("betula", 1.0), ("cerejeira", 0.5)],
        sub: &[("arbusto", 2.4), ("flores", 3.0), ("capim", 2.0), ("cogumelo", 0.5), ("toco", 0.4), ("tronco", 0.3)],
        padrao: &[("rio", 0.9), ("ponte", 1.0), ("plato", 0.9), ("praca", 0.65), ("acampamento", 0.7), ("ruinas", 0.5), ("casas", 0.4), ("lago", 0.3), ("circulo_de_pedras", 0.35), ("pomar", 0.25)],
    },
    Receita {
        nome: "floresta",
        desc: "mata fechada e úmida com clareiras, riacho, ponte, musgo e cogumelos",
        cores: [
            "14323f 1c4f5c 2b7480 5faea4 c4e8d4", "33262f 57403a 7a5d46 9b7d58 bfa274", "12363a 1d5440 32723f 5a9440 93b94c",
            "2c3440 4a5560 6e7a7c 95a094 c2c8ae", "221f30 443843 6a5650 907a5e bba67c", "0e2430 15413d 215f3e 40833c 82ae48",
            "0c2030 12393f 1b5545 367450 72a05c", "43204e 75346f a9568f d68fb4 f2c8d4", "221a28 46302f 6c4a38 94694a be9566", "6e1d33 bb3a36 f2e6cf",
            "7c4a1f cf8f32 f4d878", "4a1c33 7d3138 a9523c d08a58", "6a6062 a3937e ccba96 ece0c2", "142c3c",
        ],
        masmorra: false,
        mata: 0.66,
        mato: 0.46,
        miudo: 0.55,
        arvores: &[("carvalho", 2.6), ("pinheiro", 2.6), ("arvore_seca", 0.2), ("cerejeira", 0.15)],
        sub: &[("samambaia", 2.4), ("arbusto", 1.8), ("cogumelo", 2.0), ("capim", 1.0), ("flores", 0.8), ("tronco", 0.9), ("toco", 0.8)],
        padrao: &[("rio", 0.9), ("ponte", 1.0), ("plato", 0.85), ("acampamento", 0.75), ("ruinas", 0.7), ("casas", 0.35), ("lago", 0.35), ("circulo_de_pedras", 0.5), ("praca", 0.25)],
    },
    Receita {
        nome: "outono",
        desc: "bosque de folhas laranja e vermelhas, trilha coberta de folhas e pomar",
        cores: [
            "1b3a5c 28608a 3f8bab 7fc0c4 dcf0e0", "4c2f38 78503c a3764c c89f66 e6c88e", "2f3f34 55603a 86863e b5ab4c e0d47a",
            "3a3b4c 5d5f70 878a92 b1b2ac dbd8c4", "2c2333 56404a 836254 ad8a68 d8bc8c", "43192e 8a2f2f c65a2c ec9736 fbd268",
            "152c36 1e4a44 33684a 5b8a4c 9cb45c", "4e1f48 8a3560 c25c74 ec937f fdd0ba", "281a28 503234 7d4e3a a87548 d3a268", "701c30 c23c34 f6ecd8",
            "85491f dd9b30 fae17b", "471f3a 78384a a85a50 d6906c", "766668 ae9a86 d8c49e f4e8cc", "2f3340",
        ],
        masmorra: false,
        mata: 0.52,
        mato: 0.30,
        miudo: 0.60,
        arvores: &[("carvalho", 3.4), ("betula", 1.0), ("pinheiro", 1.0), ("arvore_seca", 0.5)],
        sub: &[("arbusto", 2.0), ("cogumelo", 1.6), ("capim", 1.6), ("flores", 0.8), ("toco", 0.8), ("tronco", 0.8), ("abobora", 0.4)],
        padrao: &[("rio", 0.85), ("ponte", 1.0), ("plato", 0.85), ("casas", 0.7), ("pomar", 0.45), ("praca", 0.5), ("acampamento", 0.55), ("ruinas", 0.3), ("lago", 0.3), ("horta", 0.3)],
    },
    Receita {
        nome: "neve",
        desc: "campo nevado com rio gelado, pinheiros carregados e cabana",
        cores: [
            "1f3f6e 356a9c 5c9cc4 9fd2e2 eefbfa", "3a3548 5f5566 857886 ab9fa4 cfc5c2", "5f79a8 8ba6cc b9cfe6 dfeaf4 ffffff",
            "363f5c 57648a 8391b0 b0bdd0 e2e9f0", "262a42 464e6c 6d7896 9aa6be cdd6e2", "16324a 215660 3b7f78 c4dcea ffffff",
            "14304a 1d4f5c 2f7270 b4d2e4 fbfdff", "45306a 6f50a0 9b7cc8 c6aee6 ece0fa", "2a2132 4c3540 74504a 9e7560 c99e7e", "7a1f35 c73a3b f5efe2",
            "85491f dd9b30 fae17b", "4a2140 7c3a4c a95c50 d08c68", "646a80 98a0ae c8c8c4 ecebe0", "4a6494",
        ],
        masmorra: false,
        mata: 0.48,
        mato: 0.16,
        miudo: 0.30,
        arvores: &[("pinheiro", 4.0), ("carvalho", 0.6), ("arvore_seca", 0.8)],
        sub: &[("arbusto", 1.6), ("toco", 1.0), ("tronco", 0.8), ("capim", 0.8), ("boneco_neve", 0.12)],
        padrao: &[("rio", 0.85), ("ponte", 1.0), ("plato", 0.9), ("casas", 0.8), ("acampamento", 0.6), ("praca", 0.45), ("ruinas", 0.4), ("lago", 0.35), ("circulo_de_pedras", 0.4)],
    },
    Receita {
        nome: "deserto",
        desc: "areia clara com oásis, palmeiras, cactos, tendas e ruínas de arenito",
        cores: [
            "155060 1f7f86 38aca4 86d8c0 e6faea", "6a3a3c 99593f c4854f dcab6b f1d08f", "a8683f cf9250 e9bd72 f6d795 fff0bd",
            "5a4550 85686a b0917f d3b89a f0dfba", "4a2838 7d443f ad6a48 d3965c f2c883", "173c3a 246048 45873e 86b03c cfd85a",
            "173a3c 235c48 3f8248 74a850 b8cc6a", "5f1e4a a0305a d85a70 f79a86 ffd8b8", "3a2230 5e3636 85503c b07a4a dcab6e", "7a1f35 c73a3b f5efe2",
            "85491f dd9b30 fae17b", "5e2038 9a3c3c cc6a44 f0a868", "9a6a58 cc9a70 ecc896 fdeac0", "8a5a4c",
        ],
        masmorra: false,
        mata: 0.26,
        mato: 0.0,
        miudo: 0.40,
        arvores: &[("palmeira", 1.6), ("cacto", 2.6)],
        sub: &[("cacto_bola", 1.4), ("capim", 1.6), ("ossada", 0.5), ("arvore_seca", 0.4), ("flores", 0.5)],
        padrao: &[("lago", 1.0), ("plato", 0.95), ("acampamento", 0.85), ("ruinas", 0.9), ("praca", 0.45), ("feira", 0.35), ("casas", 0.35), ("circulo_de_pedras", 0.3)],
    },
    Receita {
        nome: "vila",
        desc: "povoado com casas, loja, praça com poço, cercas, hortas e pomar",
        cores: [
            "1c4377 2763a3 3a89c4 6cbfdd d6f3ee", "55343c 82553f ae7c50 d0a46c e9ca94", "1e5046 2f7244 539544 88b94e c4da6c",
            "3d3f55 625f74 8c8896 b6b0b0 dcd6c8", "2f2840 5a4450 87665a b18f6e dcc294", "15303f 1d5649 34803f 6cab42 b6d458",
            "10273a 164548 24664c 428c50 8ab65e", "5a1f4e 96306a cc5584 f08ca6 ffcfd4", "2c1c2e 54343a 835040 ad7848 d6a66a", "7a1f35 c73a3b f5efe2",
            "85491f dd9b30 fae17b", "571f36 93373a c8603f ec9a5c", "7a6a6c b3a08c ddcaa4 f6ecd2", "1f4148",
        ],
        masmorra: false,
        mata: 0.34,
        mato: 0.10,
        miudo: 0.65,
        arvores: &[("carvalho", 2.0), ("macieira", 1.4), ("betula", 0.8), ("pinheiro", 0.6)],
        sub: &[("arbusto", 2.4), ("flores", 3.0), ("capim", 1.4), ("toco", 0.3)],
        padrao: &[("casas", 1.0), ("praca", 1.0), ("horta", 0.85), ("feira", 0.75), ("pomar", 0.6), ("lago", 0.6)],
    },
    Receita {
        nome: "cemiterio",
        desc: "colina escura com túmulos, mausoléu, cerca de ferro, árvores secas e lampiões",
        cores: [
            "16283c 20425a 356a7a 6fa8a6 c9e2d6", "2c2433 4a3c46 6c5a5a 8c7a6c b3a388", "16272f 21403c 345c48 54795a 8ba274",
            "2b2d40 474c63 6c7488 9aa2ac ccd0c6", "201d2e 3a3446 5a5060 7d7078 a79a94", "13232c 1d3f3c 33594a 577a50 8f9f62",
            "101f2b 17353a 27504a 41705a 6f9270", "3a2250 5c3a78 8561a4 b593c8 e6d4ea", "1c1824 3a2c34 5d4846 82695a ab927a", "5c1f38 a8343f efe6d4",
            "7a4f2a d39a3e f7dd86", "2b2340 4a3f63 6f6488 9d93ae", "4f4c5c 7d7a86 aaa8a6 d4d0c0", "101c26",
        ],
        masmorra: false,
        mata: 0.34,
        mato: 0.30,
        miudo: 0.30,
        arvores: &[("arvore_seca", 3.0), ("pinheiro", 1.6), ("carvalho", 0.5)],
        sub: &[("arbusto", 1.2), ("cogumelo", 1.0), ("capim", 2.0), ("ossada", 0.3), ("toco", 0.8)],
        padrao: &[("cemiterio", 1.0), ("ruinas", 0.6), ("lago", 0.55), ("plato", 0.6), ("casas", 0.45), ("circulo_de_pedras", 0.45)],
    },
    Receita {
        nome: "masmorra",
        desc: "salas de pedra com função: capela, biblioteca, dormitório, depósito, cela e tesouro",
        cores: [
            "13263a 1b4152 2b6a70 57a296 bfe8d0", "2a2230 45363e 63504c 86705c ab9676", "1a2e30 27483a 3f6a42 6b8f4c a2b862",
            "1b1a2a 33334a 474a64 5b6079 7d849a", "14121e 302b44 4e4866 726b8a a49fb8", "10242c 1c4440 2f6846 5c8e4a 9cb85c",
            "10242c 1c4440 2f6846 5c8e4a 9cb85c", "43204e 75346f a9568f d68fb4 f2c8d4", "1c1422 3c2830 63403a 8c5f44 b98a5c", "6a1b38 c0383c f5efe2",
            "a8501f f0a030 ffee9a", "3a1830 6e2740 a53c48 d8705c", "4a4460 7a7490 aaa6b4 dcd8d4", "0f0d18",
        ],
        masmorra: true,
        mata: 0.0,
        mato: 0.0,
        miudo: 0.4,
        arvores: &[],
        sub: &[("ossada", 1.0), ("pedra_pequena", 1.0), ("cogumelo", 0.6)],
        padrao: &[("tochas", 1.0), ("agua", 0.7), ("armadilhas", 0.8), ("capela", 0.8), ("biblioteca", 0.8), ("dormitorio", 0.7), ("deposito", 0.8), ("cela", 0.8), ("tesouro", 1.0), ("trono", 0.5), ("laboratorio", 0.6)],
    },
];

pub fn montar(r: &Receita) -> (Palette, Bioma) {
    let mut p = Palette::default();
    let nomes = ["agua", "terra", "grama", "pedra", "rocha", "folha", "pinho", "flor", "madeira", "vermelho", "ouro", "telha", "reboco", "sombra"];
    let mut v: Vec<Vec<u8>> = vec![];
    for (n, c) in nomes.iter().zip(r.cores) {
        let cs: Vec<_> = c.split(' ').map(rgb).collect();
        let k = p.add_ramp(n, &cs, 0.004);
        v.push(p.ramps[k].idx.clone());
    }
    // Contorno: o tom mais escuro do material; onde ele ainda é claro (reboco, ouro), vale o da madeira.
    let madeira = v[8][0];
    let mut escuro = vec![madeira; p.colors.len()];
    for (n, r) in nomes.iter().zip(&v) {
        let c = if p.luma(r[0]) > 0.36 || *n == "ouro" { madeira } else { r[0] };
        for &i in r {
            escuro[i as usize] = c;
        }
    }
    let mut it = v.into_iter();
    let mut n = || it.next().unwrap();
    let b = Bioma {
        nome: r.nome, masmorra: r.masmorra, agua: n(), terra: n(), grama: n(), pedra: n(), rocha: n(), folha: n(), pinho: n(), flor: n(),
        madeira: n(), verm: n(), ouro: n(), telha: n(), reboco: n(), sombra: n(), escuro,
    };
    (p, b)
}
