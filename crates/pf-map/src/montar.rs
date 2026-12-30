//! Do modelo ao mapa pronto: camadas de tiles, objetos com a variante escolhida e o pé em pixels, e o desenho em
//! qualquer instante. Só existe este caminho: o mapa automático também passa por aqui, a partir do modelo que gravou.
use crate::biomas::{self, Receita, RECEITAS};
use crate::luz::{self, Clima};
use crate::modelo::{Modelo, Planta, Solo};
use crate::objetos::{self, liga, nome_variante, Arte, FAMILIAS};
use crate::tiles::*;
use pf_core::{dither::{fbm, hash}, Palette, Res, Sprite};
use rayon::prelude::*;

pub const TILES: [usize; 4] = [16, 24, 32, 48];
/// O tile de quem não disse: combina com a pessoa comum, de 110 px.
pub const TILE: usize = 48;

/// Tile em que uma pessoa dessa altura cabe nas portas e casas.
pub fn tile_para(altura: i64) -> usize {
    TILES.into_iter().min_by_key(|t| (*t as i64 * 110 - altura * TILE as i64).abs()).unwrap_or(TILE)
}

/// Altura de pessoa que combina com o tile.
pub fn altura_para(tile: i64) -> i64 {
    (tile * 110 + TILE as i64 / 2) / TILE as i64
}
/// O laço em que toda animação do mapa fecha: água, fogo, armadilha.
pub const LACO_MS: u32 = 880;

/// Camada de tiles, na ordem de desenho: id do tile + 1, 0 = vazio.
pub struct Camada {
    pub nome: &'static str,
    pub tiles: Vec<u32>,
}

/// De onde o objeto veio: é o que o veredito manda mexer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Origem {
    /// Posição na lista `objetos` do modelo.
    Lista(usize),
    /// Letra do desenho (coluna, linha): cerca, portão, corrimão da ponte ou letra da legenda.
    Letra(i32, i32),
}

/// Objeto no mapa. `pe` = pivô em pixels do mapa: é por ele que se ordena o que fica na frente.
#[derive(Clone, Copy, Debug)]
pub struct ObjetoMapa {
    pub arte: usize,
    pub pe: (i32, i32),
    pub origem: Origem,
}

/// Uma ponte inteira do desenho, em letras (colunas e linhas inclusivas).
#[derive(Clone, Debug, PartialEq)]
pub struct Ponte {
    /// Liga leste e oeste.
    pub deitada: bool,
    pub c0: i32,
    pub l0: i32,
    pub c1: i32,
    pub l1: i32,
    pub cheia: bool,
}

pub struct Mapa {
    pub receita: &'static Receita,
    pub modelo: Modelo,
    pub planta: Planta,
    pub pontes: Vec<Ponte>,
    pub tileset: Tileset,
    pub camadas: Vec<Camada>,
    pub artes: Vec<Arte>,
    /// De trás para a frente.
    pub objetos: Vec<ObjetoMapa>,
    /// Fora do dia: o banho de cor e as luzes acesas.
    pub clima: Option<Clima>,
}

pub fn receita(nome: &str) -> &'static Receita {
    RECEITAS.iter().find(|r| r.nome == nome).expect("nome do catálogo")
}

pub fn montar(m: &Modelo) -> Res<Mapa> {
    let r = receita(m.bioma_certo()?);
    if !TILES.contains(&m.tile) {
        return Err(format!("tile {}: use 16, 24, 32 ou 48 pixels (48 combina com personagem de 110 px; 32, com o de 73 a 80; 16, com o de 37 a 40)", m.tile));
    }
    let hora = luz::hora(&m.hora)?;
    let planta = m.planta()?;
    let (pal, b) = biomas::montar(r);
    let (pontes, vao) = pontes(&planta);
    let mut mt = Montador::novo(&b, m.tile);
    let camadas = Chao { p: &planta, vao: &vao, sd: m.semente, w: planta.w as i32, h: planta.h as i32 }.camadas(&mut mt);
    let tileset = mt.fechar(pal);

    let postos = colocar(m, &planta, &pontes)?;
    let mut nomes: Vec<&str> = postos.iter().map(|p| p.0.as_str()).collect();
    nomes.sort_unstable();
    nomes.dedup();
    let artes: Vec<Arte> = nomes.par_iter().map(|n| objetos::desenhar(&b, m.tile, n).ok_or_else(|| format!("objeto sem desenho: {n}"))).collect::<Res<_>>()?;
    let t = m.tile as f32;
    let mut objetos: Vec<ObjetoMapa> = postos
        .iter()
        .map(|(n, x, y, o)| ObjetoMapa { arte: nomes.binary_search(&n.as_str()).unwrap(), pe: ((x * t).round() as i32, (y * t).round() as i32), origem: *o })
        .collect();
    objetos.sort_by_key(|o| (o.pe.1, o.pe.0));
    let mut mapa = Mapa { receita: r, modelo: m.clone(), planta, pontes, tileset, camadas, artes, objetos, clima: None };
    mapa.clima = hora.map(|h| Clima::novo(h, &mapa));
    Ok(mapa)
}

/// O que há debaixo de cada letra de ponte: (deitada, água embaixo).
type Vao = Vec<Option<(bool, bool)>>;

/// Acha as pontes. A direção sai da água em volta: com água ao norte e ao sul, ela liga leste e oeste.
fn pontes(p: &Planta) -> (Vec<Ponte>, Vao) {
    let (w, h) = (p.w as i32, p.h as i32);
    let mut vao: Vao = vec![None; p.w * p.h];
    let mut lista = vec![];
    let eh = |x: i32, y: i32| p.dentro(x, y) && p.em(x, y) == Solo::Ponte;
    for i in 0..w * h {
        if !eh(i % w, i / w) || vao[i as usize].is_some() {
            continue;
        }
        let (mut fila, mut k) = (vec![(i % w, i / w)], 0);
        vao[i as usize] = Some((true, true));
        while k < fila.len() {
            let (x, y) = fila[k];
            k += 1;
            for (a, b) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if eh(a, b) && vao[(b * w + a) as usize].is_none() {
                    vao[(b * w + a) as usize] = Some((true, true));
                    fila.push((a, b));
                }
            }
        }
        let caixa = fila.iter().fold((w, h, 0, 0), |c, q| (c.0.min(q.0), c.1.min(q.1), c.2.max(q.0), c.3.max(q.1)));
        let molhado = |dx: i32, dy: i32| fila.iter().filter(|q| p.dentro(q.0 + dx, q.1 + dy) && p.em(q.0 + dx, q.1 + dy) == Solo::Agua).count();
        let (ns, lo) = (molhado(0, -1) + molhado(0, 1), molhado(-1, 0) + molhado(1, 0));
        let deitada = if ns == lo { caixa.2 - caixa.0 >= caixa.3 - caixa.1 } else { ns > lo };
        // Debaixo dela o rio continua: vale o que há no lado mais perto.
        for &(x, y) in &fila {
            let (dx, dy) = if deitada { (0, 1) } else { (1, 0) };
            let anda = |s: i32| (1..).find(|&k| !eh(x + dx * k * s, y + dy * k * s)).unwrap();
            let (a, b) = (anda(-1), anda(1));
            let s = if a <= b { -a } else { b };
            vao[(y * w + x) as usize] = Some((deitada, p.em(x + dx * s, y + dy * s) == Solo::Agua));
        }
        let cheia = fila.len() as i32 == (caixa.2 - caixa.0 + 1) * (caixa.3 - caixa.1 + 1);
        lista.push(Ponte { deitada, c0: caixa.0, l0: caixa.1, c1: caixa.2, l1: caixa.3, cheia });
    }
    (lista, vao)
}

struct Chao<'a> {
    p: &'a Planta,
    vao: &'a Vao,
    sd: u32,
    w: i32,
    h: i32,
}
impl Chao<'_> {
    fn solo(&self, x: i32, y: i32) -> Solo {
        self.p.em(x, y)
    }
    fn ponte(&self, x: i32, y: i32) -> Option<(bool, bool)> {
        self.vao[(y.clamp(0, self.h - 1) * self.w + x.clamp(0, self.w - 1)) as usize]
    }
    fn agua(&self, x: i32, y: i32) -> bool {
        self.solo(x, y) == Solo::Agua || self.ponte(x, y).is_some_and(|v| v.1)
    }
    /// Onde a grama entra por baixo. A pedra encostada em terra não leva: a calçada nasce direto da trilha.
    fn grama(&self, x: i32, y: i32) -> bool {
        match self.solo(x, y) {
            Solo::Agua | Solo::Ponte | Solo::Trilha | Solo::Terra | Solo::Portao => false,
            Solo::Pedra => ![(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| matches!(self.solo(x + d.0, y + d.1), Solo::Trilha | Solo::Terra | Solo::Agua | Solo::Ponte | Solo::Portao)),
            _ => true,
        }
    }
    fn plato(&self, x: i32, y: i32) -> bool {
        matches!(self.solo(x, y), Solo::Plato | Solo::Parede)
    }
    fn masc(&self, x: i32, y: i32, f: impl Fn(i32, i32) -> bool) -> u8 {
        (0..4).fold(0, |a, i| a | (f(x + (i & 1), y + (i >> 1)) as u8) << i)
    }

    /// Forma da face em cada metade do tile, contando do topo do platô para baixo.
    fn face(&self, x: i32, y: i32, alt: i32, reta: bool) -> (Meia, Meia) {
        let em = |j: i32| quinas(self.masc(x, y - j, |a, b| self.plato(a, b)));
        let lado = |k: usize| {
            let q = |j: i32| if k == 0 { em(j).0 } else { em(j).1 };
            if (1..alt).any(|j| q(j) != Meia::Nada) { Meia::Cheia } else { q(alt) }
        };
        // Parede de sala tem quina reta: o pé é sempre no meio do tile.
        let r = |m: Meia| if reta && matches!(m, Meia::PeSobe | Meia::PeDesce) { Meia::Pe } else { m };
        (r(lado(0)), r(lado(1)))
    }

    fn camadas(&self, mt: &mut Montador) -> Vec<Camada> {
        let (w, h, t, sd) = (self.w, self.h, mt.t, self.sd);
        let mas = mt.b.masmorra;
        let alt = altura_face(mas);
        // Variação da beira: a mesma em todos os terrenos do tile, para a grama acompanhar a margem.
        let borda = |x: i32, y: i32| (hash(x, y, sd ^ 0xB0) * VAR_BORDA as f32) as usize;
        // Rocha: uma variação por coluna, do topo ao pé.
        let coluna = |x: i32| (hash(x, 5, sd ^ 0xC1) * VAR_FACE as f32) as usize;
        let mut saida: Vec<Camada> = vec![];
        let mut camada = |mt: &mut Montador, nome: &'static str, f: &mut dyn FnMut(&mut Montador, i32, i32) -> Option<u32>| {
            let tiles: Vec<u32> = (0..w * h).map(|i| f(mt, i % w, i / w).map_or(0, |v| v + 1)).collect();
            if tiles.iter().any(|&v| v > 0) {
                saida.push(Camada { nome, tiles });
            }
        };
        // O que a ponte e a escada liberam da colisão de baixo.
        let livre = |x: i32, y: i32| {
            let p = self.masc(x, y, |a, b| self.ponte(a, b).is_some());
            (p > 0).then(|| livre_reto(p, t))
        };
        let degrau = |x: i32, y: i32| {
            let p = self.masc(x, y, |a, b| self.solo(a, b) == Solo::Escada);
            (p > 0).then(|| livre_escada(p, t))
        };
        let recorta = |mt: &mut Montador, id: u32, l: Option<Vec<bool>>| match l { Some(l) => mt.recortar(id, &l), None => id };

        camada(mt, "agua", &mut |mt, x, y| {
            let m = self.masc(x, y, |a, b| !self.agua(a, b));
            if m == 15 {
                return None;
            }
            if m > 0 {
                return Some(mt.ids[&("agua_rasa".to_string(), 0, 0)]);
            }
            let r = hash(x, y, sd ^ 0x0A);
            let v = if r > 0.95 { VAR_AGUA - 1 } else { (r / 0.95 * (VAR_AGUA - 1) as f32) as usize };
            Some(recorta(mt, mt.ids[&("agua".to_string(), 15, v)], livre(x, y)))
        });

        type Regra<'r> = &'r dyn Fn(i32, i32) -> bool;
        let terra = |x: i32, y: i32| !self.agua(x, y);
        let grama = |x: i32, y: i32| self.grama(x, y);
        let mato = |x: i32, y: i32| self.solo(x, y) == Solo::Mato;
        let horta = |x: i32, y: i32| self.solo(x, y) == Solo::Horta;
        let pedra = |x: i32, y: i32| self.solo(x, y) == Solo::Pedra;
        let tapete = |x: i32, y: i32| self.solo(x, y) == Solo::Tapete;
        let lista: &[(&'static str, &'static str, usize, Regra)] = if mas {
            &[("piso", "piso", 4, &terra), ("tapete", "tapete", 1, &tapete)]
        } else {
            &[("terra", "terra", VAR_CENTRO, &terra), ("grama", "grama", VAR_CENTRO, &grama), ("mato", "grama_alta", 4, &mato), ("horta", "arada", 3, &horta), ("pedra", "pedra", 4, &pedra)]
        };
        for (k, &(nome, ter, n, regra)) in lista.iter().enumerate() {
            let mut antes = vec![0usize; (w * h) as usize];
            camada(mt, nome, &mut |mt, x, y| {
                let m = self.masc(x, y, regra);
                match m {
                    0 => None,
                    15 => {
                        let i = (y * w + x) as usize;
                        let viz = [(x > 0).then(|| antes[i - 1]), (y > 0).then(|| antes[i - w as usize])];
                        let v = centro(x, y, n, sd ^ (k as u32 * 0x51), viz);
                        antes[i] = v;
                        Some(mt.ids[&(ter.to_string(), 15, v)])
                    }
                    _ => Some(recorta(mt, mt.ids[&(ter.to_string(), m, if ter == "tapete" { 0 } else { borda(x, y) })], livre(x, y))),
                }
            });
        }

        camada(mt, "ponte", &mut |mt, x, y| {
            let m = self.masc(x, y, |a, b| self.ponte(a, b).is_some());
            let deitada = (0..4).find_map(|i| self.ponte(x + (i & 1), y + (i >> 1))).is_some_and(|v| v.0);
            // A tábua atravessa a ponte inteira: a variação muda só ao longo do caminho.
            let v = (hash(if deitada { x } else { y }, 9, sd ^ 0x99) * 2.0) as usize;
            (m > 0).then(|| mt.ids[&(if deitada { "ponte_lo" } else { "ponte_ns" }.to_string(), m, v)])
        });
        camada(mt, "barranco", &mut |mt, x, y| {
            let (e, d) = self.face(x, y, alt, mas);
            let k = |m: Meia| MEIAS.iter().position(|q| *q == m).unwrap() as u8;
            let c = k(e) + 5 * k(d);
            (c > 0).then(|| recorta(mt, mt.ids[&("face".to_string(), c, coluna(x))], degrau(x, y)))
        });
        let mut antes = vec![0usize; (w * h) as usize];
        camada(mt, if mas { "parede" } else { "plato" }, &mut |mt, x, y| {
            let m = self.masc(x, y, |a, b| self.plato(a, b));
            let ter = if mas { "parede" } else { "plato" };
            let v = match m {
                0 => return None,
                15 if mas => 0,
                15 => {
                    let i = (y * w + x) as usize;
                    let viz = [(x > 0).then(|| antes[i - 1]), (y > 0).then(|| antes[i - w as usize])];
                    antes[i] = centro(x, y, VAR_CENTRO, sd ^ 0x7A3, viz);
                    antes[i]
                }
                // Metade de fora coberta pela face de um trecho mais alto: inteira ou só até o pé dela.
                _ => {
                    let f = self.face(x, y, alt, mas);
                    let lado = match m { 1 | 5 => f.1, 2 | 10 => f.0, _ => Meia::Nada };
                    coluna(x) + VAR_FACE * if mas { 0 } else { match lado { Meia::Nada => 0, Meia::Cheia => 1, _ => 2 } }
                }
            };
            Some(recorta(mt, mt.ids[&(ter.to_string(), m, v)], degrau(x, y)))
        });
        camada(mt, "escada", &mut |mt, x, y| {
            let m = self.masc(x, y, |a, b| self.solo(a, b) == Solo::Escada);
            (m > 0).then(|| mt.ids[&("escada".to_string(), m, 0)])
        });
        saida
    }
}

/// Variação do miolo do terreno. Enfeite nasce em ilhas de ruído, com chão calmo entre elas, e nunca igual ao vizinho.
fn centro(x: i32, y: i32, n: usize, sd: u32, viz: [Option<usize>; 2]) -> usize {
    let ilha = fbm(x as f32 * 0.17, y as f32 * 0.17, 2, sd ^ 0x31);
    let peso = |v: usize| {
        if v >= 3 && viz.contains(&Some(v)) { 0.0 } else { PESOS_CENTRO[v] * if v < 3 { 1.0 } else if ilha > 0.54 { 3.2 } else { 0.2 } }
    };
    let total: f32 = (0..n).map(peso).sum();
    let mut r = hash(x, y, sd ^ 0x77) * total;
    (0..n).find(|&v| { r -= peso(v); r < 0.0 }).unwrap_or(0)
}

/// Objetos do mapa: os que o desenho implica (corrimão, cerca, portão), os das letras e os da lista.
fn colocar(m: &Modelo, p: &Planta, pontes: &[Ponte]) -> Res<Vec<(String, f32, f32, Origem)>> {
    let mut v: Vec<(String, f32, f32, Origem)> = vec![];
    for q in pontes {
        for y in q.l0..=q.l1 {
            for x in q.c0..=q.c1 {
                let eh = |a: i32, b: i32| p.dentro(a, b) && p.em(a, b) == Solo::Ponte;
                if !eh(x, y) {
                    continue;
                }
                let o = Origem::Letra(x, y);
                let (fx, fy) = (x as f32, y as f32);
                // Peça do meio, ou ponta que acaba no mourão.
                if q.deitada {
                    let n = if !eh(x - 1, y) { "corrimao_oeste" } else if !eh(x + 1, y) { "corrimao_leste" } else { "corrimao_lo" };
                    for (d, tem) in [(-0.5, eh(x, y - 1)), (0.5, eh(x, y + 1))] {
                        if !tem {
                            v.push((n.into(), fx, fy + d, o));
                        }
                    }
                } else {
                    let n = if eh(x, y - 1) { "corrimao_ns" } else { "corrimao_norte" };
                    for (d, tem) in [(-0.5, eh(x - 1, y)), (0.5, eh(x + 1, y))] {
                        if !tem {
                            v.push((n.into(), fx + d, fy + 0.5, o));
                        }
                    }
                }
            }
        }
    }
    let e = |x: i32, y: i32, s: Solo| p.dentro(x, y) && p.em(x, y) == s;
    for y in 0..p.h as i32 {
        for x in 0..p.w as i32 {
            let o = Origem::Letra(x, y);
            match p.em(x, y) {
                Solo::Cerca => {
                    // Liga na cerca de qualquer lado e no portão ao lado; acima e abaixo do portão fica o vão.
                    let l = [(0, -1), (1, 0), (0, 1), (-1, 0)].iter().enumerate().fold(0u8, |a, (i, d)| a | ((e(x + d.0, y + d.1, Solo::Cerca) || d.1 == 0 && e(x + d.0, y, Solo::Portao)) as u8) << i);
                    v.push((liga::nome_cerca(l), x as f32, y as f32, o));
                }
                Solo::Portao if !e(x - 1, y, Solo::Portao) && !(e(x, y - 1, Solo::Portao) || e(x, y + 1, Solo::Portao)) => {
                    let n = (0..).take_while(|&k| e(x + k, y, Solo::Portao)).count();
                    match n {
                        1 => v.push(("porteira".into(), x as f32, y as f32, o)),
                        2 => v.push(("portao".into(), x as f32 + 0.5, y as f32, o)),
                        _ => return Err(format!("desenho, linha {y}, coluna {x}: portão de {n} letras; use 'p' (1 tile) ou 'pp' (2 tiles)")),
                    }
                }
                _ => {}
            }
        }
    }
    let letras = p.semeados.iter().map(|q| (q, Origem::Letra(q.x as i32, q.y as i32)));
    let lista = m.objetos.iter().enumerate().map(|(i, q)| (q, Origem::Lista(i)));
    for (q, o) in letras.chain(lista) {
        let nome = objetos::resolver(&q.nome).map_err(|e| match o { Origem::Lista(i) => format!("objetos[{i}]: {e}"), _ => e })?;
        let nome = variante(&nome, q.x, q.y, m.semente, |n| v.iter().filter(|o| o.0 == n).map(|o| (o.1 - q.x).hypot(o.2 - q.y)).fold(9.0, f32::min));
        v.push((nome, q.x, q.y, o));
    }
    Ok(v)
}

/// Nome de família vira uma variante, evitando a que está mais perto (`perto` = distância até a igual mais próxima).
pub fn variante(nome: &str, x: f32, y: f32, sd: u32, perto: impl Fn(&str) -> f32) -> String {
    let Some(f) = FAMILIAS.iter().find(|f| f.nome == nome && f.variantes > 1) else { return nome.into() };
    let nota = |k: usize| { let n = nome_variante(f, k); let v = perto(&n) + hash((x * 8.0) as i32 + k as i32 * 131, (y * 8.0) as i32, sd ^ 0x5E); (n, v) };
    (0..f.variantes).map(nota).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0
}

impl Mapa {
    pub fn largura_px(&self) -> usize {
        self.planta.w * self.tileset.tile
    }
    pub fn altura_px(&self) -> usize {
        self.planta.h * self.tileset.tile
    }
    /// Canto do sprite do objeto, em pixels do mapa.
    pub fn canto(&self, o: &ObjetoMapa) -> (i32, i32) {
        let a = &self.artes[o.arte];
        (o.pe.0 - a.pivo.0, o.pe.1 - a.pivo.1)
    }

    /// Paleta do mapa desenhado (a do tileset, ou a dela sob a hora).
    pub fn paleta(&self) -> &Palette {
        self.clima.as_ref().map_or(&self.tileset.palette, |c| &c.pal)
    }

    /// O mapa inteiro no instante `ms`, com a luz da hora.
    pub fn quadro(&self, ms: u32) -> Sprite {
        let mut s = self.quadro_de_dia(ms);
        if let Some(c) = &self.clima {
            c.banhar(&mut s, (ms % LACO_MS) as f32 / LACO_MS as f32);
        }
        s
    }

    /// Tiles e objetos, cada um no seu quadro, nas cores do tileset.
    pub(crate) fn quadro_de_dia(&self, ms: u32) -> Sprite {
        let (t, w) = (self.tileset.tile, self.largura_px());
        let mut s = Sprite::new(w, self.altura_px());
        // Uma faixa de tiles por vez: cada linha do mapa é independente.
        s.px.par_chunks_mut(w * t).enumerate().for_each(|(y, faixa)| {
            for c in &self.camadas {
                for x in 0..self.planta.w {
                    let v = c.tiles[y * self.planta.w + x] as usize;
                    if v == 0 {
                        continue;
                    }
                    let i = &self.tileset.tiles[v - 1];
                    let q = if i.quadros > 1 { (ms / i.ms) as usize % i.quadros } else { 0 };
                    let (ox, oy) = self.tileset.origem(v - 1 + q);
                    for j in 0..t {
                        let de = (oy as usize + j) * self.tileset.atlas.w + ox as usize;
                        for k in 0..t {
                            let c = self.tileset.atlas.px[de + k];
                            if c != 0 {
                                faixa[j * w + x * t + k] = c;
                            }
                        }
                    }
                }
            }
        });
        for o in &self.objetos {
            let a = &self.artes[o.arte];
            let q = if a.quadros.len() > 1 { (ms / a.ms.max(1)) as usize % a.quadros.len() } else { 0 };
            let (x, y) = self.canto(o);
            s.blit(&a.quadros[q], x, y);
        }
        s
    }
}
