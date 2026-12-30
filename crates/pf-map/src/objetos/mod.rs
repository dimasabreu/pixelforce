//! Catálogo de objetos. Cada um é uma arte própria, desenhada no tamanho do tile, com pivô no centro da base e a
//! parte sólida em pixels do próprio sprite.
mod arvores;
mod casas;
pub mod interior;
pub mod liga;
mod moveis;
mod natureza;
pub mod pincel;
mod ruinas;

use crate::biomas::{self, Bioma};
use crate::{montar, nomes};
use pf_core::{Palette, Rect, Res, Sprite};
use pincel::Mao;
use rayon::prelude::*;

/// Um objeto pronto: quadros do mesmo tamanho, justos ao desenho.
#[derive(Clone, Debug, PartialEq)]
pub struct Arte {
    pub nome: String,
    pub quadros: Vec<Sprite>,
    pub ms: u32,
    /// Centro da base, em pixels do sprite.
    pub pivo: (i32, i32),
    /// Partes sólidas, em pixels do sprite. Vazio = o personagem passa.
    pub base: Vec<Rect>,
}
impl Arte {
    /// Recorta à caixa comum de todos os quadros e leva junto pivô e base.
    pub fn nova(quadros: Vec<Sprite>, ms: u32, pivo: (i32, i32), base: Vec<Rect>) -> Arte {
        let q = quadros.iter().filter_map(Sprite::bbox).reduce(|a, b| a.union(&b)).unwrap_or(Rect { x0: 0, y0: 0, x1: 1, y1: 1 });
        let (w, h) = (q.w(), q.h());
        let leva = |r: Rect| Rect { x0: (r.x0 - q.x0).max(0), y0: (r.y0 - q.y0).max(0), x1: (r.x1 - q.x0).min(w), y1: (r.y1 - q.y0).min(h) };
        Arte { nome: String::new(), quadros: quadros.iter().map(|s| s.crop(q)).collect(), ms, pivo: (pivo.0 - q.x0, pivo.1 - q.y0), base: base.into_iter().map(leva).collect() }
    }
}

type Desenho = fn(&Mao, usize) -> Arte;

/// Uma família de objetos: `nome_a`, `nome_b`... quando há mais de uma variante.
pub struct Familia {
    pub nome: &'static str,
    pub variantes: usize,
    pub desenho: Desenho,
}

pub const FAMILIAS: &[Familia] = &[
    Familia { nome: "carvalho", variantes: 4, desenho: arvores::carvalho },
    Familia { nome: "cerejeira", variantes: 3, desenho: arvores::cerejeira },
    Familia { nome: "macieira", variantes: 3, desenho: arvores::macieira },
    Familia { nome: "betula", variantes: 3, desenho: arvores::betula },
    Familia { nome: "pinheiro", variantes: 4, desenho: arvores::pinheiro },
    Familia { nome: "arvore_seca", variantes: 3, desenho: arvores::seca },
    Familia { nome: "palmeira", variantes: 3, desenho: arvores::palmeira },
    Familia { nome: "cacto", variantes: 3, desenho: arvores::cacto },
    Familia { nome: "arbusto", variantes: 3, desenho: arvores::arbusto },
    Familia { nome: "capim", variantes: 3, desenho: natureza::capim },
    Familia { nome: "flores", variantes: 4, desenho: natureza::flores },
    Familia { nome: "cogumelo", variantes: 3, desenho: natureza::cogumelo },
    Familia { nome: "samambaia", variantes: 2, desenho: natureza::samambaia },
    Familia { nome: "junco", variantes: 2, desenho: natureza::junco },
    Familia { nome: "vitoria_regia", variantes: 3, desenho: natureza::vitoria_regia },
    Familia { nome: "pedra_grande", variantes: 3, desenho: natureza::pedra_grande },
    Familia { nome: "pedra_media", variantes: 3, desenho: natureza::pedra_media },
    Familia { nome: "pedra_pequena", variantes: 3, desenho: natureza::pedra_pequena },
    Familia { nome: "tronco", variantes: 2, desenho: natureza::tronco_caido },
    Familia { nome: "toco", variantes: 2, desenho: natureza::toco },
    Familia { nome: "abobora", variantes: 2, desenho: natureza::abobora },
    Familia { nome: "cacto_bola", variantes: 2, desenho: natureza::cacto_bola },
    Familia { nome: "ossada", variantes: 2, desenho: natureza::ossada },
    Familia { nome: "boneco_neve", variantes: 1, desenho: natureza::boneco_neve },
    Familia { nome: "verdura", variantes: 3, desenho: natureza::verdura },
    Familia { nome: "bau", variantes: 1, desenho: moveis::bau },
    Familia { nome: "bau_aberto", variantes: 1, desenho: moveis::bau_aberto },
    Familia { nome: "barril", variantes: 2, desenho: moveis::barril },
    Familia { nome: "caixote", variantes: 2, desenho: moveis::caixote },
    Familia { nome: "saco", variantes: 2, desenho: moveis::saco },
    Familia { nome: "placa", variantes: 3, desenho: moveis::placa_madeira },
    Familia { nome: "lampiao", variantes: 2, desenho: moveis::lampiao },
    Familia { nome: "fogueira", variantes: 1, desenho: moveis::fogueira },
    Familia { nome: "poco", variantes: 1, desenho: moveis::poco },
    Familia { nome: "banco", variantes: 1, desenho: moveis::banco },
    Familia { nome: "lenha", variantes: 1, desenho: moveis::lenha },
    Familia { nome: "feno", variantes: 2, desenho: moveis::feno },
    Familia { nome: "espantalho", variantes: 1, desenho: moveis::espantalho },
    Familia { nome: "casa", variantes: 3, desenho: casas::casa },
    Familia { nome: "cabana", variantes: 2, desenho: casas::cabana },
    Familia { nome: "loja", variantes: 2, desenho: casas::loja },
    Familia { nome: "barraca", variantes: 2, desenho: casas::barraca },
    Familia { nome: "tenda", variantes: 2, desenho: casas::tenda },
    Familia { nome: "pilar", variantes: 2, desenho: ruinas::pilar },
    Familia { nome: "pilar_quebrado", variantes: 2, desenho: ruinas::pilar_quebrado },
    Familia { nome: "escombros", variantes: 2, desenho: ruinas::escombros },
    Familia { nome: "arco", variantes: 1, desenho: ruinas::arco },
    Familia { nome: "estatua", variantes: 2, desenho: ruinas::estatua },
    Familia { nome: "tumulo", variantes: 4, desenho: ruinas::tumulo },
    Familia { nome: "mausoleu", variantes: 1, desenho: ruinas::mausoleu },
    Familia { nome: "menir", variantes: 3, desenho: ruinas::menir },
    Familia { nome: "fonte", variantes: 1, desenho: ruinas::fonte },
    Familia { nome: "velas", variantes: 1, desenho: ruinas::velas },
    Familia { nome: "estante", variantes: 2, desenho: interior::estante },
    Familia { nome: "mesa", variantes: 2, desenho: interior::mesa },
    Familia { nome: "cadeira", variantes: 1, desenho: interior::cadeira },
    Familia { nome: "cama", variantes: 2, desenho: interior::cama },
    Familia { nome: "altar", variantes: 1, desenho: interior::altar },
    Familia { nome: "grade", variantes: 1, desenho: interior::grade },
    Familia { nome: "armadilha", variantes: 1, desenho: interior::armadilha },
    Familia { nome: "correntes", variantes: 2, desenho: interior::correntes },
    Familia { nome: "tocha", variantes: 1, desenho: interior::tocha },
    Familia { nome: "estandarte", variantes: 2, desenho: interior::estandarte },
    Familia { nome: "porta_masmorra", variantes: 1, desenho: interior::porta_masmorra },
    Familia { nome: "passagem", variantes: 1, desenho: |m, _| interior::porta_masmorra(m, 1) },
    Familia { nome: "alcapao", variantes: 1, desenho: interior::alcapao },
    Familia { nome: "vaso", variantes: 3, desenho: interior::vaso },
    Familia { nome: "caldeirao", variantes: 1, desenho: interior::caldeirao },
    Familia { nome: "trono", variantes: 1, desenho: interior::trono },
    Familia { nome: "portao", variantes: 1, desenho: liga::portao },
    Familia { nome: "porteira", variantes: 1, desenho: |m, _| liga::portao(m, 1) },
    Familia { nome: "corrimao_lo", variantes: 1, desenho: liga::corrimao },
    Familia { nome: "corrimao_ns", variantes: 1, desenho: |m, _| liga::corrimao(m, 1) },
    Familia { nome: "corrimao_oeste", variantes: 1, desenho: |m, _| liga::corrimao(m, 2) },
    Familia { nome: "corrimao_leste", variantes: 1, desenho: |m, _| liga::corrimao(m, 3) },
    Familia { nome: "corrimao_norte", variantes: 1, desenho: |m, _| liga::corrimao(m, 4) },
];

/// Nome da variante `v` de uma família.
pub fn nome_variante(f: &Familia, v: usize) -> String {
    if f.variantes == 1 { f.nome.into() } else { format!("{}_{}", f.nome, (b'a' + v as u8) as char) }
}

/// Nome de gente → nome do catálogo: a variante exata (`carvalho_b`) ou a família (`carvalho`), que o montador varia.
pub fn resolver(n: &str) -> Res<String> {
    let limpo = pf_volume::limpar_nome(n);
    if FAMILIAS.iter().any(|f| f.nome == limpo || (0..f.variantes).any(|v| nome_variante(f, v) == limpo)) {
        return Ok(limpo);
    }
    let familias: Vec<&'static str> = FAMILIAS.iter().map(|f| f.nome).collect();
    // Sinônimo que já aponta para uma variante ("cenoura" → "verdura_b").
    let variantes = ["verdura_a", "verdura_b", "verdura_c", "estatua_a"];
    nomes::achar(n, &familias).or_else(|| nomes::achar(n, &variantes)).map(String::from).ok_or_else(|| format!("objeto desconhecido: '{n}'. {}", nomes::sugestao(n, &familias)))
}

/// Desenha um objeto pelo nome completo (`carvalho_b`, `poco`).
pub fn desenhar(b: &Bioma, tile: usize, nome: &str) -> Option<Arte> {
    let sd = nome.bytes().fold(7u32, |a, c| a.wrapping_mul(31).wrapping_add(c as u32));
    let m = Mao { b, t: tile as i32, sd };
    // Cerca: uma peça por conjunto de lados ligados, todas com o mesmo veio.
    let mut a = if let Some(l) = (0..16).find(|&l| liga::nome_cerca(l) == nome) {
        liga::cerca(&Mao { sd: 77, ..m }, l)
    } else {
        let (f, v) = FAMILIAS.iter().find_map(|f| (0..f.variantes).find(|&v| nome_variante(f, v) == nome).map(|v| (f, v)))?;
        (f.desenho)(&m, v)
    };
    a.nome = nome.into();
    Some(a)
}

/// Nome e número de variantes de cada família do catálogo.
pub fn familias() -> Vec<(&'static str, usize)> {
    FAMILIAS.iter().map(|f| (f.nome, f.variantes)).collect()
}

/// Objetos fora do mapa, na paleta do bioma: "carvalho, poço" (a família traz todas as variantes), "cerca" ou "tudo".
pub fn soltos(bioma: &str, tile: usize, lista: &str) -> Res<(Palette, Vec<Arte>)> {
    let (pal, b) = biomas::montar(montar::receita(bioma));
    let mut nomes: Vec<String> = vec![];
    for n in lista.split([',', ';']).map(str::trim).filter(|n| !n.is_empty()) {
        let limpo = pf_volume::limpar_nome(n);
        let tudo = matches!(limpo.as_str(), "tudo" | "todos");
        if tudo || limpo.starts_with("cerca") {
            nomes.extend((0..16).map(liga::nome_cerca).filter(|c| tudo || limpo == "cerca" || limpo == *c));
        }
        if tudo {
            nomes.extend(FAMILIAS.iter().flat_map(|f| (0..f.variantes).map(|v| nome_variante(f, v))));
        } else if !limpo.starts_with("cerca") {
            let certo = resolver(n)?;
            match FAMILIAS.iter().find(|f| f.nome == certo) {
                Some(f) => nomes.extend((0..f.variantes).map(|v| nome_variante(f, v))),
                None => nomes.push(certo),
            }
        }
    }
    let mut unicos: Vec<String> = vec![];
    nomes.into_iter().for_each(|n| if !unicos.contains(&n) { unicos.push(n) });
    let artes = unicos.par_iter().filter_map(|n| desenhar(&b, tile, n)).collect();
    Ok((pal, artes))
}
