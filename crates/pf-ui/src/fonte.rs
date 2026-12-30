//! Fonte bitmap proporcional com os acentos do português. Cada letra é um desenho;
//! as acentuadas são compostas por código (letra + marca), então nenhuma falta.
use crate::titulo;
use pf_core::Sprite;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fonte {
    /// Corpo de texto: maiúscula de 7 px, minúscula de 5 px.
    Pequena,
    /// Títulos: negrito com serifa curta, maiúscula de 9 px, minúscula de 6 px.
    Media,
    /// Letra de cartaz com serifa, maiúscula de 18 px; minúscula vira versalete.
    Titulo,
    /// O mesmo cartaz desenhado com maiúscula de 30 px, para tela de 960 px de largura.
    Gigante,
}

impl Fonte {
    pub const TODAS: [Fonte; 4] = [Fonte::Pequena, Fonte::Media, Fonte::Titulo, Fonte::Gigante];

    pub fn nome(self) -> &'static str {
        match self {
            Fonte::Pequena => "pequena",
            Fonte::Media => "media",
            Fonte::Titulo => "titulo",
            Fonte::Gigante => "gigante",
        }
    }
    pub fn achar(nome: &str) -> Option<Fonte> {
        Fonte::TODAS.into_iter().find(|f| f.nome() == nome)
    }
    /// Altura das maiúsculas.
    pub fn altura(self) -> i32 {
        match self {
            Fonte::Pequena => 7,
            Fonte::Media => 9,
            Fonte::Titulo => 18,
            Fonte::Gigante => 30,
        }
    }
    /// Espaço da linha acima das maiúsculas (acentos) e abaixo da base (perna do g, cedilha).
    pub fn sobra(self) -> (i32, i32) {
        match self {
            Fonte::Pequena | Fonte::Media => (3, 2),
            Fonte::Titulo => (6, 5),
            Fonte::Gigante => (10, 8),
        }
    }
    /// Altura da caixa de linha: o que o motor usa como altura da fonte.
    pub fn linha(self) -> i32 {
        let (a, b) = self.sobra();
        self.altura() + a + b
    }
    /// Vão entre letras. A de cartaz tem contorno, então precisa de 2 px.
    pub fn vao(self) -> i32 {
        if self.cartaz() { 2 } else { 1 }
    }
    /// Letra grande, que se pinta com degradê, espessura e contorno.
    pub fn cartaz(self) -> bool {
        matches!(self, Fonte::Titulo | Fonte::Gigante)
    }
}

pub(crate) struct Glifo {
    pub w: i32,
    pub px: Vec<(i32, i32)>,
}

/// (caractere, primeira linha, linhas separadas por espaço)
type Des = (char, i32, &'static str);

const PEQ: &[Des] = &[
    ('A', 0, ".###. #...# #...# ##### #...# #...# #...#"),
    ('B', 0, "####. #...# #...# ####. #...# #...# ####."),
    ('C', 0, ".###. #...# #.... #.... #.... #...# .###."),
    ('D', 0, "####. #...# #...# #...# #...# #...# ####."),
    ('E', 0, "#### #... #... ###. #... #... ####"),
    ('F', 0, "#### #... #... ###. #... #... #..."),
    ('G', 0, ".###. #...# #.... #.### #...# #...# .###."),
    ('H', 0, "#...# #...# #...# ##### #...# #...# #...#"),
    ('I', 0, "### .#. .#. .#. .#. .#. ###"),
    ('J', 0, "..## ...# ...# ...# ...# #..# .##."),
    ('K', 0, "#...# #..#. #.#.. ##... #.#.. #..#. #...#"),
    ('L', 0, "#... #... #... #... #... #... ####"),
    ('M', 0, "#...# ##.## #.#.# #.#.# #...# #...# #...#"),
    ('N', 0, "#...# ##..# ##..# #.#.# #..## #..## #...#"),
    ('O', 0, ".###. #...# #...# #...# #...# #...# .###."),
    ('P', 0, "####. #...# #...# ####. #.... #.... #...."),
    ('Q', 0, ".###. #...# #...# #...# #.#.# #..#. .##.#"),
    ('R', 0, "####. #...# #...# ####. #.#.. #..#. #...#"),
    ('S', 0, ".###. #...# #.... .###. ....# #...# .###."),
    ('T', 0, "##### ..#.. ..#.. ..#.. ..#.. ..#.. ..#.."),
    ('U', 0, "#...# #...# #...# #...# #...# #...# .###."),
    ('V', 0, "#...# #...# #...# #...# .#.#. .#.#. ..#.."),
    ('W', 0, "#...# #...# #...# #.#.# #.#.# ##.## #...#"),
    ('X', 0, "#...# #...# .#.#. ..#.. .#.#. #...# #...#"),
    ('Y', 0, "#...# #...# .#.#. ..#.. ..#.. ..#.. ..#.."),
    ('Z', 0, "##### ....# ...#. ..#.. .#... #.... #####"),
    ('a', 2, ".##. ...# .### #..# .###"),
    ('b', 0, "#... #... ###. #..# #..# #..# ###."),
    ('c', 2, ".### #... #... #... .###"),
    ('d', 0, "...# ...# .### #..# #..# #..# .###"),
    ('e', 2, ".##. #..# #### #... .###"),
    ('f', 0, ".## #.. ### #.. #.. #.. #.."),
    ('g', 2, ".### #..# #..# #..# .### ...# .##."),
    ('h', 0, "#... #... ###. #..# #..# #..# #..#"),
    ('i', 0, "# . # # # # #"),
    ('ı', 2, "# # # # #"),
    ('j', 0, ".# .. .# .# .# .# .# .# #."),
    ('k', 0, "#... #... #..# #.#. ##.. #.#. #..#"),
    ('l', 0, "#. #. #. #. #. #. .#"),
    ('m', 2, "####. #.#.# #.#.# #.#.# #.#.#"),
    ('n', 2, "###. #..# #..# #..# #..#"),
    ('o', 2, ".##. #..# #..# #..# .##."),
    ('p', 2, "###. #..# #..# #..# ###. #... #..."),
    ('q', 2, ".### #..# #..# #..# .### ...# ...#"),
    ('r', 2, "#.## ##.. #... #... #..."),
    ('s', 2, ".### #... .##. ...# ###."),
    ('t', 1, ".#. ### .#. .#. .#. ..#"),
    ('u', 2, "#..# #..# #..# #..# .###"),
    ('v', 2, "#...# #...# .#.#. .#.#. ..#.."),
    ('w', 2, "#...# #.#.# #.#.# #.#.# .#.#."),
    ('x', 2, "#..# #..# .##. #..# #..#"),
    ('y', 2, "#..# #..# #..# #..# .### ...# .##."),
    ('z', 2, "#### ...# .##. #... ####"),
    ('0', 0, ".##. #..# #..# #..# #..# #..# .##."),
    ('1', 0, ".#. ##. .#. .#. .#. .#. ###"),
    ('2', 0, ".##. #..# ...# ..#. .#.. #... ####"),
    ('3', 0, ".##. #..# ...# .##. ...# #..# .##."),
    ('4', 0, "..#. .##. #.#. #.#. #### ..#. ..#."),
    ('5', 0, "#### #... ###. ...# ...# #..# .##."),
    ('6', 0, ".##. #... #... ###. #..# #..# .##."),
    ('7', 0, "#### ...# ...# ..#. ..#. .#.. .#.."),
    ('8', 0, ".##. #..# #..# .##. #..# #..# .##."),
    ('9', 0, ".##. #..# #..# .### ...# ...# .##."),
    ('.', 6, "#"),
    (',', 6, ".# #."),
    ('!', 0, "# # # # # . #"),
    ('?', 0, ".##. #..# ...# ..#. .#.. .... .#.."),
    (':', 3, "# . . #"),
    (';', 3, ".# .. .. .# #."),
    ('\'', 0, "# #"),
    ('"', 0, "#.# #.#"),
    ('(', 0, ".# #. #. #. #. #. .#"),
    (')', 0, "#. .# .# .# .# .# #."),
    ('[', 0, "## #. #. #. #. #. ##"),
    (']', 0, "## .# .# .# .# .# ##"),
    ('{', 0, ".## .#. .#. #.. .#. .#. .##"),
    ('}', 0, "##. .#. .#. ..# .#. .#. ##."),
    ('-', 4, "###"),
    ('–', 4, "####"),
    ('—', 4, "######"),
    ('_', 7, "####"),
    ('+', 2, "..#.. ..#.. ##### ..#.. ..#.."),
    ('=', 3, "#### .... ####"),
    ('/', 0, "...# ..#. ..#. .#.. .#.. .#.. #..."),
    ('\\', 0, "#... .#.. .#.. ..#. ..#. ..#. ...#"),
    ('|', 0, "# # # # # # # #"),
    ('%', 0, "##..# ##..# ...#. ..#.. .#... #..## #..##"),
    ('*', 0, "#.# .#. #.#"),
    ('#', 1, ".#.#. ##### .#.#. ##### .#.#."),
    ('&', 0, ".#... #.#.. #.#.. .#... #.#.# #..#. .##.#"),
    ('@', 0, ".###. #...# #.### #.#.# #.### #.... .###."),
    ('$', 0, "..#.. .#### #.#.. .###. ..#.# ####. ..#.."),
    ('<', 1, "..# .#. #.. .#. ..#"),
    ('>', 1, "#.. .#. ..# .#. #.."),
    ('^', 0, ".#. #.#"),
    ('~', 3, ".#.# #.#."),
    ('`', 0, "#. .#"),
    ('°', 0, ".#. #.# .#."),
    ('º', 0, ".#. #.# .#. ... ###"),
    ('ª', 0, ".## #.# .## ... ###"),
    ('…', 6, "#.#.#"),
    ('×', 2, "#...# .#.#. ..#.. .#.#. #...#"),
    ('•', 3, "## ##"),
    ('“', 0, ".#.# #.#."),
    ('”', 0, "#.#. .#.#"),
    ('‘', 0, ".# #."),
    ('’', 0, "#. .#"),
    ('«', 2, "..#.# .#.#. #.#.. .#.#. ..#.#"),
    ('»', 2, "#.#.. .#.#. ..#.# .#.#. #.#.."),
];

const MED: &[Des] = &[
    ('A', 0, "...#... ..###.. ..#.##. .#..##. .#..##. .#####. #....## #....## ##..###"),
    ('B', 0, "######. .##..## .##..## .##..## .#####. .##..## .##..## .##..## ######."),
    ('C', 0, "..####. .##..## ##....# ##..... ##..... ##..... ##....# .##..## ..####."),
    ('D', 0, "#####.. .##.##. .##..## .##..## .##..## .##..## .##..## .##.##. #####.."),
    ('E', 0, "####### .##...# .##.... .##.#.. .####.. .##.#.. .##.... .##...# #######"),
    ('F', 0, "####### .##...# .##.... .##.#.. .####.. .##.#.. .##.... .##.... ####..."),
    ('G', 0, "..####. .##..## ##....# ##..... ##..... ##..### ##...## .##..## ..####."),
    ('H', 0, "###..### .##..##. .##..##. .##..##. .######. .##..##. .##..##. .##..##. ###..###"),
    ('I', 0, "#### .##. .##. .##. .##. .##. .##. .##. ####"),
    ('J', 0, "..#### ...##. ...##. ...##. ...##. ...##. #..##. ##.##. .###.."),
    ('K', 0, "###..## .##.##. .##.#.. .###... .###... .####.. .##.##. .##..## ###..##"),
    ('L', 0, "####... .##.... .##.... .##.... .##.... .##.... .##.... .##...# #######"),
    ('M', 0, "##.....## ###...### ###...### ####.#### ##.###.## ##.###.## ##..#..## ##.....## ##.....##"),
    ('N', 0, "##....# ###...# ####..# ##.##.# ##.##.# ##..### ##..### ##...## ##....#"),
    ('O', 0, "..###.. .##.##. ##...## ##...## ##...## ##...## ##...## .##.##. ..###.."),
    ('P', 0, "######. .##..## .##..## .##..## .#####. .##.... .##.... .##.... ####..."),
    ('Q', 0, "..###.. .##.##. ##...## ##...## ##...## ##.#.## ##..### .##.##. ..##.##"),
    ('R', 0, "######. .##..## .##..## .##..## .#####. .##.##. .##.##. .##..## ###..##"),
    ('S', 0, ".####. ##..## ##...# ###... .####. ...### #...## ##..## .####."),
    ('T', 0, "######## #..##..# ...##... ...##... ...##... ...##... ...##... ...##... ..####.."),
    ('U', 0, "##...## ##...## ##...## ##...## ##...## ##...## ##...## .##.##. ..###.."),
    ('V', 0, "##...## ##...## ##...## ##...## .##.##. .##.##. .##.##. ..###.. ...#..."),
    ('W', 0, "##.....## ##.....## ##..#..## ##.###.## ##.###.## ####.#### ###...### ###...### ##.....##"),
    ('X', 0, "##...## ##...## .##.##. .##.##. ..###.. .##.##. .##.##. ##...## ##...##"),
    ('Y', 0, "##..## ##..## ##..## .####. .####. ..##.. ..##.. ..##.. .####."),
    ('Z', 0, "####### ##..### #...##. ...##.. ..###.. ..##... .##...# ###..## #######"),
    ('a', 3, ".###. ...## .#### ##.## ##.## .####"),
    ('b', 0, "##... ##... ##... ####. ##.## ##.## ##.## ##.## ####."),
    ('c', 3, ".###. ##.## ##... ##... ##.## .###."),
    ('d', 0, "...## ...## ...## .#### ##.## ##.## ##.## ##.## .####"),
    ('e', 3, ".###. ##.## ##### ##... ##..# .###."),
    ('f', 0, ".### ##.. ##.. #### ##.. ##.. ##.. ##.. ##.."),
    ('g', 3, ".#### ##.## ##.## ##.## ##.## .#### ...## ####."),
    ('h', 0, "##... ##... ##... ####. ##.## ##.## ##.## ##.## ##.##"),
    ('i', 0, "## ## .. ## ## ## ## ## ##"),
    ('ı', 3, "## ## ## ## ## ##"),
    ('j', 0, ".## .## ... .## .## .## .## .## .## .## ##."),
    ('k', 0, "##... ##... ##... ##.## ####. ###.. ####. ##.## ##.##"),
    ('l', 0, "##. ##. ##. ##. ##. ##. ##. ##. .##"),
    ('m', 3, "#######. ##.##.## ##.##.## ##.##.## ##.##.## ##.##.##"),
    ('n', 3, "####. ##.## ##.## ##.## ##.## ##.##"),
    ('o', 3, ".###. ##.## ##.## ##.## ##.## .###."),
    ('p', 3, "####. ##.## ##.## ##.## ##.## ####. ##... ##..."),
    ('q', 3, ".#### ##.## ##.## ##.## ##.## .#### ...## ...##"),
    ('r', 3, "##.# #### ##.. ##.. ##.. ##.."),
    ('s', 3, ".#### ##... ####. .#### ...## ####."),
    ('t', 1, ".##. .##. #### .##. .##. .##. .##. ..##"),
    ('u', 3, "##.## ##.## ##.## ##.## ##.## .####"),
    ('v', 3, "##.## ##.## ##.## ##.## .###. ..#.."),
    ('w', 3, "##...## ##.#.## ##.#.## ##.#.## ####### .##.##."),
    ('x', 3, "##.## ##.## .###. .###. ##.## ##.##"),
    ('y', 3, "##.## ##.## ##.## ##.## ##.## .#### ...## ####."),
    ('z', 3, "##### ...## ..##. .##.. ##... #####"),
    ('0', 0, ".####. ##..## ##..## ##..## ##..## ##..## ##..## ##..## .####."),
    ('1', 0, "..##. .###. ####. ..##. ..##. ..##. ..##. ..##. .####"),
    ('2', 0, ".####. ##..## ....## ....## ...##. ..##.. .##... ##...# ######"),
    ('3', 0, ".####. ##..## ....## ....## ..###. ....## ....## ##..## .####."),
    ('4', 0, "...##. ..###. .####. ##.##. ##.##. ###### ...##. ...##. ...##."),
    ('5', 0, "###### ##.... ##.... #####. ....## ....## ....## ##..## .####."),
    ('6', 0, "..###. .##... ##.... #####. ##..## ##..## ##..## ##..## .####."),
    ('7', 0, "###### #...## ....## ...##. ...##. ..##.. ..##.. ..##.. ..##.."),
    ('8', 0, ".####. ##..## ##..## ##..## .####. ##..## ##..## ##..## .####."),
    ('9', 0, ".####. ##..## ##..## ##..## .##### ....## ....## ...##. .###.."),
    ('.', 7, "## ##"),
    (',', 7, "## ## #."),
    ('!', 0, "## ## ## ## ## ## .. ## ##"),
    ('?', 0, ".####. ##..## ....## ...##. ..##.. ..##.. ...... ..##.. ..##.."),
    (':', 3, "## ## .. .. ## ##"),
    ('-', 5, "#### ####"),
    ('+', 2, "..##.. ..##.. ###### ###### ..##.. ..##.."),
    ('/', 0, "...## ...## ..##. ..##. .##.. .##.. ##... ##... ##..."),
    ('\'', 0, "## ## #."),
    ('"', 0, "##.## ##.## #..#."),
    ('…', 7, "##.##.## ##.##.##"),
    ('#', 1, ".##.##. ####### .##.##. .##.##. ####### .##.##."),
];

const ACENTUADAS: &str = "áéíóúÁÉÍÓÚàèìòùÀÈÌÒÙâêîôûÂÊÎÔÛãõñÃÕÑäëïöüÄËÏÖÜçÇ";

/// Marcas de acento: (marca da pequena, marca da média).
fn marca(m: char) -> (&'static str, &'static str) {
    match m {
        '´' => (".# #.", "..## .##."),
        '`' => ("#. .#", "##.. .##."),
        '^' => (".#. #.#", ".##. #..#"),
        '~' => (".#.# #.#.", ".##.# #.##."),
        '¨' => ("... #.#", "##.## ##.##"),
        _ => ("..#. .#..", "..##. .##.."), // cedilha
    }
}

/// Letra acentuada → (letra base, marca).
pub(crate) fn decompor(c: char) -> Option<(char, char)> {
    const T: &[(&str, &str, char)] = &[
        ("áéíóúÁÉÍÓÚ", "aeıouAEIOU", '´'),
        ("àèìòùÀÈÌÒÙ", "aeıouAEIOU", '`'),
        ("âêîôûÂÊÎÔÛ", "aeıouAEIOU", '^'),
        ("ãõñÃÕÑ", "aonAON", '~'),
        ("äëïöüÄËÏÖÜ", "aeıouAEIOU", '¨'),
        ("çÇ", "cC", 'ç'),
    ];
    T.iter().find_map(|(de, para, m)| de.chars().position(|x| x == c).and_then(|i| para.chars().nth(i)).map(|b| (b, *m)))
}

fn ler(y0: i32, s: &str) -> Glifo {
    let mut g = Glifo { w: 0, px: vec![] };
    for (y, l) in s.split(' ').enumerate() {
        g.w = g.w.max(l.len() as i32);
        g.px.extend(l.bytes().enumerate().filter(|b| b.1 == b'#').map(|(x, _)| (x as i32, y0 + y as i32)));
    }
    g
}

fn montar(f: Fonte) -> HashMap<char, Glifo> {
    let mut t: HashMap<char, Glifo> = HashMap::new();
    if f.cartaz() {
        let l = PEQ.iter().map(|d| d.0).chain(ACENTUADAS.chars()).filter_map(|c| titulo::glifo(c, f.altura()).map(|(w, px)| (c, Glifo { w, px })));
        t.extend(l);
        t.insert(' ', Glifo { w: f.altura() / 3, px: vec![] });
        return t;
    }
    if f == Fonte::Media {
        // Pontuação rara vem da pequena, assentada na linha de base e engrossada para a
        // direita, menos quando isso taparia um vão de 1 px (viraria um borrão).
        for &(c, y, s) in PEQ {
            let mut g = ler(y + 2, s);
            if s.contains("#.#") {
                t.insert(c, g);
                continue;
            }
            let extra: Vec<_> = g.px.iter().map(|&(x, y)| (x + 1, y)).filter(|p| !g.px.contains(p)).collect();
            g.px.extend(extra);
            g.w += 1;
            t.insert(c, g);
        }
    }
    let tab = if f == Fonte::Media { MED } else { PEQ };
    for &(c, y, s) in tab {
        t.insert(c, ler(y, s));
    }
    t.insert(' ', Glifo { w: if f == Fonte::Media { 3 } else { 2 }, px: vec![] });
    for c in ACENTUADAS.chars() {
        let Some((b, m)) = decompor(c) else { continue };
        let Some(base) = t.get(&b) else { continue };
        let (p, md) = marca(m);
        let desenho = if f == Fonte::Media { md } else { p };
        let topo = base.px.iter().map(|p| p.1).min().unwrap_or(0);
        // Um pixel livre entre a letra e o acento; a cedilha encosta embaixo.
        let y = if m == 'ç' { f.altura() } else { topo - 3 };
        let mk = ler(y, desenho);
        let w = base.w.max(mk.w);
        let (db, dm) = ((w - base.w) / 2, (w - mk.w + if m == '´' { 1 } else { 0 }) / 2);
        let mut px: Vec<_> = base.px.iter().map(|&(x, y)| (x + db, y)).collect();
        px.extend(mk.px.iter().map(|&(x, y)| (x + dm, y)));
        t.insert(c, Glifo { w, px });
    }
    t
}

fn tabela(f: Fonte) -> &'static HashMap<char, Glifo> {
    static T: [OnceLock<HashMap<char, Glifo>>; 4] = [const { OnceLock::new() }; 4];
    T[f as usize].get_or_init(|| montar(f))
}

/// Todos os caracteres da fonte, em ordem de código.
pub fn caracteres(f: Fonte) -> Vec<char> {
    let mut v: Vec<char> = tabela(f).keys().copied().collect();
    v.sort_unstable();
    v
}

/// A fonte tem desenho próprio para o caractere?
pub fn tem_glifo(f: Fonte, c: char) -> bool {
    tabela(f).contains_key(&c)
}

pub(crate) fn glifo(f: Fonte, c: char) -> &'static Glifo {
    let t = tabela(f);
    t.get(&c).or_else(|| t.get(&'?')).expect("a fonte sempre tem '?'")
}

/// Largura do texto em pixels (sem o vão que sobraria depois da última letra).
pub fn largura(f: Fonte, s: &str) -> i32 {
    let n = s.chars().count() as i32;
    s.chars().map(|c| glifo(f, c).w).sum::<i32>() + (n - 1).max(0) * f.vao()
}

/// Escreve uma linha. `y` é o topo das maiúsculas; acentos sobem 3 px e a perna do g desce 2.
/// Devolve a largura desenhada.
pub fn texto(out: &mut Sprite, f: Fonte, x: i32, y: i32, s: &str, cor: u8, sombra: Option<u8>) -> i32 {
    if let Some(so) = sombra {
        passar(out, f, x + 1, y + 1, s, so);
    }
    passar(out, f, x, y, s, cor);
    largura(f, s)
}

/// Texto solto sobre o cenário: contorno de 1 px nos 8 vizinhos.
pub fn texto_contornado(out: &mut Sprite, f: Fonte, x: i32, y: i32, s: &str, cor: u8, contorno: u8) -> i32 {
    for (dx, dy) in pf_core::N8 {
        passar(out, f, x + dx, y + dy, s, contorno);
    }
    passar(out, f, x, y, s, cor);
    largura(f, s)
}

/// Uma letra de cartaz pronta: degradê por altura, bisel com luz do alto à esquerda, espessura para baixo e
/// contorno. `tons` vai do escuro ao claro. Devolve o desenho e o canto dele em relação à letra lisa.
pub(crate) fn letra_de_cartaz(f: Fonte, c: char, tons: &[u8; 6], k: u8) -> (Sprite, (i32, i32)) {
    let g = glifo(f, c);
    let prof = f.altura() / 9; // espessura: 2 px na de 18, 3 px na de 30
    let (y0, y1) = g.px.iter().fold((0, 0), |a, p| (a.0.min(p.1), a.1.max(p.1 + 1)));
    let (ox, oy) = (1, 1 - y0);
    let mut s = Sprite::new((g.w + 2) as usize, (y1 - y0 + prof + 2) as usize);
    let mut cheio = Sprite::new(s.w, s.h);
    g.px.iter().for_each(|&(x, y)| cheio.set(x + ox, y + oy, 1));
    for y in 0..s.h as i32 {
        for x in 0..s.w as i32 {
            let v = if cheio.opaque(x, y) {
                let t = (y - oy) as f32 / f.altura() as f32;
                let base = if t < 0.26 { 4 } else if t < 0.7 { 3 } else { 2 };
                let luz = !cheio.opaque(x, y - 1) || !cheio.opaque(x - 1, y);
                let sombra = !cheio.opaque(x, y + 1) || !cheio.opaque(x + 1, y);
                tons[(base + luz as i32 - sombra as i32) as usize]
            } else if (1..=prof).any(|d| cheio.opaque(x, y - d)) {
                tons[0]
            } else if (0..=prof).any(|d| pf_core::N8.iter().any(|&(a, b)| cheio.opaque(x + a, y + b - d))) {
                k
            } else {
                continue;
            };
            s.set(x, y, v);
        }
    }
    (s, (-ox, -oy))
}

/// Escreve com a letra de cartaz pintada. Devolve a largura, como `texto`.
pub fn cartaz(out: &mut Sprite, f: Fonte, mut x: i32, y: i32, s: &str, tons: &[u8; 6], k: u8) -> i32 {
    for c in s.chars() {
        let (l, (dx, dy)) = letra_de_cartaz(f, c, tons, k);
        out.blit(&l, x + dx, y + dy);
        x += glifo(f, c).w + f.vao();
    }
    largura(f, s)
}

fn passar(out: &mut Sprite, f: Fonte, mut x: i32, y: i32, s: &str, cor: u8) {
    for c in s.chars() {
        let g = glifo(f, c);
        for &(gx, gy) in &g.px {
            out.set(x + gx, y + gy, cor);
        }
        x += g.w + f.vao();
    }
}

/// Quebra o texto em linhas que cabem em `larg` pixels, sem partir palavra.
pub fn quebrar(f: Fonte, s: &str, larg: i32) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for par in s.split('\n') {
        let mut l = String::new();
        for p in par.split_whitespace() {
            let t = if l.is_empty() { p.to_string() } else { format!("{l} {p}") };
            if largura(f, &t) > larg && !l.is_empty() {
                v.push(std::mem::replace(&mut l, p.to_string()));
            } else {
                l = t;
            }
        }
        v.push(l);
    }
    v
}
