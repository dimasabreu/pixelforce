//! Temas: cores (rampas do escuro ao claro) e acabamento. O desenho das peças é comum e
//! lê as cores pelo nome da rampa, então a paleta do kit já documenta o que é cada cor.
use pf_core::color::{oklch, oklch_to_rgb, parse_hex, srgb_to_linear};
use pf_core::{Palette, Rgb};

/// Acabamento do material das molduras e do fundo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Estilo {
    Metal,
    Madeira,
    Papel,
    Tec,
    /// Cantos redondos, bolinhas no fundo e corações.
    Fofo,
    /// Gelo claro: riscos de geada, pingentes e cristais.
    Gelo,
    /// Ferro batido: malha no fundo e cravos de pontas.
    Ferro,
}

pub(crate) struct Tema {
    pub nome: &'static str,
    pub desc: &'static str,
    pub estilo: Estilo,
    rampas: &'static str,
}

pub(crate) const TEMAS: &[Tema] = &[
    Tema {
        nome: "sombrio",
        desc: "fantasia escura: metal azul-arroxeado, filete de ouro e gemas (padrão)",
        estilo: Estilo::Metal,
        rampas: "contorno 0f0c16
moldura 181730 312c53 4a4280 6f66a8 a79fd6
ouro 4f2c27 794633 b97a35 ecaa44 f6d965 fbf6e4
fundo 0f0c16 181730 1e1c3a 2b2850
botao 241f4a 3b3478 5549a6 887eda beb7f4
gema 1c3350 4d7588 86c5c0 d8f6e4
papel 794633 c9ad84 eaddb8 fbf6e4
cinza 1e1d2c 2f2f42 45465a 62637a a0a2ba
texto 9d95c8 fbf6e4
titulo f6d965
sombra 0f0c16
tinta 29151e
fita 3a1024 6b1a34 9c2c42 cf5a55 f29a7c
letreiro 4f2c27 794633 b97a35 ecaa44 f6d965 fbf6e4",
    },
    Tema {
        nome: "madeira",
        desc: "taverna: tábuas de carvalho com cantoneiras de ferro",
        estilo: Estilo::Madeira,
        rampas: "contorno 1c0f0c
moldura 3a1f16 5e3522 875029 b3763c dca85f
ouro 24242e 42434f 6b6e7e 9da3b2 d0d6de ffffff
fundo 1c0f0c 2b1912 332016 462c1c
botao 4a2614 7c4420 9a5c28 d69a4e f6d08a
gema 5a1420 a3283a e4574c ffb59a
papel 7c5a38 c4a06c e8d2a0 fbf0d0
cinza 2a2422 3e3632 564c46 736860 b4aa9e
texto b89a74 fbf0d0
titulo f6d08a
sombra 1c0f0c
tinta 2b1912
fita 14301e 24532e 3b7838 74ae4e bfe07c
letreiro 3a1f16 7c4420 c47a2c f0b04a fbdc82 fff6d4",
    },
    Tema {
        nome: "pergaminho",
        desc: "mapa antigo: papel envelhecido, borda de couro e selo de cera",
        estilo: Estilo::Papel,
        rampas: "contorno 2e1a14
moldura 5a3420 84532e b27e46 d8ae6c f2d89c
ouro 4a1518 7c2426 b0402f d87245 f3ae72 ffe6bc
fundo b88f58 e8d09a dfc288 f6e6b8
botao 7a4a26 b98044 d4a562 ecce90 fdf0c8
gema 5c1220 a52432 dc4a40 ffab8c
papel 9a7448 d2b27a f0dfb0 fffbe4
cinza 4f4638 6e624e 85785f a69878 f4ecd6
texto 6a4a2a 2e1a14
titulo 7c2426
sombra f6e6b8
tinta 2e1a14
fita 4a1518 7c2426 b0402f d87245 f3ae72
letreiro 3c1014 7c2426 b0402f d87245 f3ae72 ffe6bc",
    },
    Tema {
        nome: "tecnologico",
        desc: "nave: aço escuro com filete de luz ciano",
        estilo: Estilo::Tec,
        rampas: "contorno 05080f
moldura 0f1a2a 1c3046 33506a 5c86a2 a6d0e2
ouro 06303f 0a5f78 129cb8 38dcea a0f8ff ffffff
fundo 05080f 0a1320 0e1b2c 163048
botao 0c2742 134c74 1a78a8 40b4e0 a0ecff
gema 5a2208 c25a10 ff9a2a ffe49a
papel 1c3046 5c86a2 c4e2ec f4fdff
cinza 141a24 222b38 354152 4e5c70 90a0b4
texto 6f9db4 e6fbff
titulo a0f8ff
sombra 05080f
tinta 0a1320
fita 5a2208 8a3c0c b8560e f08a24 ffd27a
letreiro 06303f 0a5f78 129cb8 38dcea a0f8ff ffffff",
    },
    Tema {
        nome: "fofo",
        desc: "fazendinha em tons pastel: moldura rosa de cantos redondos, bolinhas e corações",
        estilo: Estilo::Fofo,
        rampas: "contorno 5c3448
moldura 8c4a68 c4708e ee9ab0 fac4cc ffe6e4
ouro 7a4030 b8703c eaa44c fcd06c ffeca4 fffdf0
fundo e8c4b4 fff2de fde6d0 fffdf4
botao 2f7a72 5ab8a0 8adcbc baf2d4 e8ffee
gema 8c1f48 d84a74 ff8aa4 ffe0e4
papel c49a90 e8cabc fff2e4 fffdf8
cinza 5e5058 7c6c74 908088 b0a0a6 fffaf6
texto 8a5870 4a2238
titulo b03060
sombra fffdf4
tinta 4a2238
fita 6e1c40 9c2f5a c04470 ec8aa6 ffccd6
letreiro 8a2450 c04470 ec6a90 ff9ab0 ffd0d4 fff6ee",
    },
    Tema {
        nome: "gelo",
        desc: "reino de neve: painel claro, moldura de gelo com pingentes e cristais",
        estilo: Estilo::Gelo,
        rampas: "contorno 12284a
moldura 2c5c94 4e90c4 86c4e8 bce6fa f0fcff
ouro 28508a 4c86c0 7cbce8 b4e4fa e4f8ff ffffff
fundo 9cc8e4 e2f4fc d0eaf8 ffffff
botao 163f74 1f5a9c 2f74b8 6ab4ec c4ecff
gema 1a3a7a 3c78d8 84c4ff f4ffff
papel 8cb0cc c0dcec f0f9ff ffffff
cinza 4c5e72 647a90 788ea4 a0b4c6 ffffff
texto 3c6490 10243f
titulo 1c4c94
sombra ffffff
tinta 10243f
fita 14306a 1f4c94 2e6cc0 78b4f0 d4ecff
letreiro 163f74 2a6cb4 58aee8 a0dcfa e0f6ff ffffff",
    },
    Tema {
        nome: "ferro",
        desc: "fortaleza: ferro negro batido, filete carmim e cravos de pontas",
        estilo: Estilo::Ferro,
        rampas: "contorno 0c0a0c
moldura 1e1c22 34323a 524e58 7c7680 b4aeb4
ouro 3a0a12 6e1420 a8202c d84038 f47a5c ffd8c0
fundo 0e0b0e 1a1519 221b20 3a2a30
botao 2a0c12 581620 7e2028 dc6450 f8b494
gema 4a0814 a81c2c f04a44 ffc8a8
papel 5c5058 a89ca0 dcd2cc faf4ec
cinza 1c1a1e 2e2a30 46404a 6a626c a8a0a8
texto a8989c f4ece4
titulo f47a5c
sombra 0c0a0c
tinta 1a0a0c
fita 3a0a12 6e1420 9a2430 d85448 ffb08c
letreiro 2a2830 56525c 8c8690 c0bac0 e8e2e2 ffffff",
    },
];

/// Medidores: iguais em todos os temas, porque o jogador os reconhece pela cor.
const MEDIDORES: &str = "estrela 7a4a1a c8862c f6c945 fff4c4
perigo 3a0c1e 7a1a30 b02c3c e0484a ff8a70 ffd8c0
vida 4a1026 a3263c e0484a ffa088
mana 1a2560 2b50b0 4f93ea b0e6ff
vigor 17453a 2f8a4a 74c850 dcf596
xp 43206a 7e3fc0 bb7af2 f0d0ff
rastro ca5349 f6d965 fbf6e4";

pub(crate) fn achar(nome: &str) -> Option<&'static Tema> {
    TEMAS.iter().find(|t| t.nome == nome)
}

pub(crate) fn cores_hex(s: &str) -> Vec<Rgb> {
    s.split_whitespace().filter_map(parse_hex).collect()
}

impl Tema {
    pub fn paleta(&self) -> Palette {
        let mut p = Palette::default();
        for l in self.rampas.lines().chain(MEDIDORES.lines()) {
            if let Some((nome, cores)) = l.trim().split_once(' ') {
                p.add_ramp(nome, &cores_hex(cores), 0.0);
            }
        }
        let f: [u8; 4] = tons(&p, "fundo");
        p.add_ramp("painel", &self.painel(&f.map(|i| p.rgb(i))), 0.0);
        p
    }

    /// Tons do miolo das janelas, a partir da rampa do fundo: é sobre todos eles que a letra tem de se ler.
    pub fn painel(&self, f: &[Rgb]) -> Vec<Rgb> {
        let mut v = f[1..3].to_vec();
        // Só a tábua e a malha têm risco fundo. Em fundo claro ele cortaria a letra escura: fica a meio caminho.
        if matches!(self.estilo, Estilo::Madeira | Estilo::Ferro) {
            let ([a, croma, h], [b, ..]) = (oklch(f[1]), oklch(f[0]));
            v.push(if a > 0.6 { oklch_to_rgb(a + (b - a) * 0.35, croma, h) } else { f[0] });
        }
        v
    }
}

/// Tons de uma rampa pelo nome; rampa curta repete o último tom, ausente cai na primeira cor.
pub(crate) fn tons<const N: usize>(p: &Palette, nome: &str) -> [u8; N] {
    let r = p.ramp(nome).map_or(&[][..], |r| &r.idx);
    std::array::from_fn(|i| r.get(i).or(r.last()).copied().unwrap_or(p.len().min(1) as u8))
}

/// Cores do tema já resolvidas em índices.
pub(crate) struct Cores {
    pub k: u8,
    pub mol: [u8; 5],
    pub ouro: [u8; 6],
    pub fundo: [u8; 4],
    /// Miolo das janelas: base, risco claro e risco fundo.
    pub painel: [u8; 3],
    pub bot: [u8; 5],
    pub gema: [u8; 4],
    pub papel: [u8; 4],
    pub cinza: [u8; 5],
    pub fita: [u8; 5],
    /// Meio e borda do fundo das placas de título.
    pub placa: [u8; 2],
    /// Fundo e brilho da linha escolhida numa lista.
    pub linha: [u8; 2],
    pub perigo: [u8; 6],
    pub texto: u8,
    pub titulo: u8,
    pub sombra: u8,
    pub tinta: u8,
}

/// Papéis de cor que um texto aceita.
pub(crate) const PAPEIS: [&str; 14] = ["texto", "apagado", "titulo", "ouro", "claro", "tinta", "bom", "ruim", "info", "raro", "vida", "mana", "vigor", "xp"];

/// Contraste de luminância (1 a 21) entre dois índices, como nas regras de acessibilidade.
pub(crate) fn contraste(p: &Palette, a: u8, b: u8) -> f32 {
    let l = |i: u8| {
        let c = p.rgb(i).map(srgb_to_linear);
        0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2] + 0.05
    };
    (l(a) / l(b)).max(l(b) / l(a))
}

impl Cores {
    /// Cor do texto de um botão: clara ou escura, a que tiver mais contraste no pior dos
    /// dois tons da face.
    pub fn texto_botao(&self, p: &Palette, estado: &str) -> u8 {
        let b = &self.bot;
        let face = match estado {
            "desativado" => return self.cinza[4],
            "foco" => [b[3], b[4]],
            "pressionado" => [b[1], b[1]],
            _ => [b[2], b[1]],
        };
        let claro = self.papel[3];
        let pior = |c: u8| face.iter().map(|&f| contraste(p, c, f)).fold(f32::MAX, f32::min);
        if pior(claro) >= pior(self.tinta) { claro } else { self.tinta }
    }

    /// Tons que ficam atrás da letra em cada peça. None = a peça não muda o que há atrás.
    pub fn faces(&self, peca: &str, estado: &str) -> Option<Vec<u8>> {
        Some(match peca {
            "painel" | "painel_fino" => self.painel.to_vec(),
            "dica" => vec![self.fundo[1]],
            "recuo" => vec![self.fundo[0]],
            "linha_lista" if estado == "foco" => self.linha.to_vec(),
            "linha_lista" => vec![self.fundo[0]],
            "balao" | "tecla" => vec![self.papel[2]],
            "placa" | "placa_grande" => self.placa.to_vec(),
            "etiqueta" => vec![self.fita[2], self.fita[1]],
            "contorno" => vec![self.k],
            _ => return None,
        })
    }

    /// Cor de um papel (texto, titulo, bom...) sobre estes tons: a primeira da rampa que se lê bem ali.
    pub fn papel(&self, p: &Palette, papel: &str, faces: &[u8]) -> Option<u8> {
        let r = |n: &str, ordem: &[usize]| -> Vec<u8> {
            let i = p.ramp(n).map_or(&[][..], |r| &r.idx);
            ordem.iter().filter_map(|&k| i.get(k).copied()).collect()
        };
        let comum = vec![self.texto, self.papel[3], self.tinta];
        let c = match papel {
            "" | "texto" => comum.clone(),
            "apagado" => [r("texto", &[0]), vec![self.papel[3], self.tinta]].concat(),
            "titulo" => vec![self.titulo, self.ouro[4], self.ouro[5], self.papel[3], self.ouro[0], self.tinta],
            "ouro" => [r("estrela", &[2, 3, 1, 0]), vec![self.tinta]].concat(),
            "claro" => vec![self.papel[3]],
            "tinta" => vec![self.tinta],
            "bom" | "vigor" => [r("vigor", &[2, 3, 1, 0]), vec![self.tinta]].concat(),
            "ruim" | "vida" => [r("perigo", &[4, 3, 5, 2, 1, 0]), vec![self.tinta]].concat(),
            "info" | "mana" => [r("mana", &[2, 3, 1, 0]), vec![self.tinta]].concat(),
            "raro" | "xp" => [r("xp", &[2, 3, 1, 0]), vec![self.tinta]].concat(),
            _ => return None,
        };
        let pior = |v: u8| faces.iter().map(|&f| contraste(p, v, f)).fold(f32::MAX, f32::min);
        if papel == "apagado" && pior(c[0]) < 4.5 {
            // Sem a cor própria, serve a mais discreta que ainda se lê: tem de parecer menos que o texto comum.
            let l = [&self.cinza[2..], &self.mol[..], &self.papel[..], &self.bot[..]].concat();
            if let Some(v) = l.into_iter().filter(|&v| pior(v) >= 4.5).min_by(|&a, &b| pior(a).total_cmp(&pior(b))) {
                return Some(v);
            }
        }
        // Sem tom da rampa que se leia, a letra perde a cor, não a leitura.
        let l = [c, comum].concat();
        l.iter().copied().find(|&v| pior(v) >= 4.5).or_else(|| l.into_iter().max_by(|&a, &b| pior(a).total_cmp(&pior(b))))
    }

    /// Sombra de 1 px da letra: um degrau além do fundo, para o lado oposto ao da letra.
    pub fn sombra_de(&self, p: &Palette, peca: &str, letra: u8, faces: &[u8]) -> Option<u8> {
        let clara = p.luma(letra) > p.luma(*faces.first()?);
        let s = match peca {
            "balao" | "tecla" => return None,
            "etiqueta" => self.fita[0],
            "painel" | "painel_fino" | "dica" => self.sombra,
            _ if clara => self.k,
            _ => self.fundo[1],
        };
        // Sombra perto do tom da letra só borra.
        (contraste(p, letra, s) >= 4.5).then_some(s)
    }

    pub fn ler(p: &Palette) -> Cores {
        let t: [u8; 2] = tons(p, "texto");
        let (bot, fita, papel): ([u8; 5], [u8; 5], [u8; 4]) = (tons(p, "botao"), tons(p, "fita"), tons(p, "papel"));
        // Placa da cor do botão; em tema de botão claro o título sumiria nela, então vai a da fita.
        let escuro = contraste(p, papel[3], bot[1]) >= 4.5;
        let (placa, linha) = if escuro { ([bot[1], bot[0]], [bot[0], bot[1]]) } else { ([fita[1], fita[0]], [bot[2], bot[3]]) };
        Cores {
            k: tons::<1>(p, "contorno")[0],
            mol: tons(p, "moldura"),
            ouro: tons(p, "ouro"),
            fundo: tons(p, "fundo"),
            painel: tons(p, "painel"),
            bot,
            gema: tons(p, "gema"),
            papel,
            cinza: tons(p, "cinza"),
            fita,
            placa,
            linha,
            perigo: tons(p, "perigo"),
            texto: t[1],
            titulo: tons::<1>(p, "titulo")[0],
            sombra: tons::<1>(p, "sombra")[0],
            tinta: tons::<1>(p, "tinta")[0],
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn textos_tem_contraste_em_todos_os_temas() {
        for t in TEMAS {
            let p = t.paleta();
            let c = Cores::ler(&p);
            let [apagado, normal]: [u8; 2] = tons(&p, "texto");
            for (n, cor) in [("normal", normal), ("apagado", apagado), ("titulo", c.titulo)] {
                for f in c.painel {
                    let k = contraste(&p, cor, f);
                    assert!(k >= 4.5, "{}: texto {n} {k:.2}", t.nome);
                }
            }
            for e in ["normal", "foco", "pressionado", "desativado"] {
                let cor = c.texto_botao(&p, e);
                let face = match e {
                    "foco" => [c.bot[3], c.bot[4]],
                    "pressionado" => [c.bot[1]; 2],
                    "desativado" => [c.cinza[2], c.cinza[1]],
                    _ => [c.bot[2], c.bot[1]],
                };
                for f in face {
                    let k = contraste(&p, cor, f);
                    assert!(k >= if e == "desativado" { 3.0 } else { 4.5 }, "{}: botao {e} {k:.2}", t.nome);
                }
            }
        }
    }
}
