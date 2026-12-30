//! Tileset com autotile dual-grid de 16 máscaras, em camadas.
//!
//! Por que dual-grid: o terreno mora nos VÉRTICES da grade e cada tile olha só os seus 4 cantos (bits 1=NO, 2=NE,
//! 4=SO, 8=SE). São 16 casos, sem combinação inválida, contra 47 do blob. Cada terreno é uma camada recortada por cima
//! da anterior (água < terra < grama < pedra), então qualquer transição existe sem desenhar pares de terrenos.
//! A colisão sai da mesma curva do desenho.
use crate::arte::*;
use crate::biomas::Bioma;
use crate::colisao::{poligonos, Poligono};
use pf_core::{dither::hash, Palette, Sprite};
use rayon::prelude::*;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

/// Uma célula do atlas (id do tile = posição na lista).
#[derive(Clone, Debug, PartialEq)]
pub struct TileInfo {
    pub nome: String,
    pub terreno: String,
    /// Cantos cobertos: 1=NO, 2=NE, 4=SO, 8=SE. `None` em tiles sem autotile.
    pub mascara: Option<u8>,
    /// Quadros de animação em células seguidas a partir desta: 1 = parado, 0 = é um quadro da célula anterior.
    pub quadros: usize,
    pub ms: u32,
    /// Partes sólidas, em pixels do tile.
    pub colisao: Vec<Poligono>,
    /// Peso no sorteio entre variantes do mesmo canto (pincel de terreno do Tiled).
    pub peso: f32,
    /// Peça de encaixe que o montador escolhe (colisão recortada sob ponte e escada, beira junto a outra face): fica
    /// fora do pincel de terreno.
    pub recorte: bool,
}

#[derive(Clone, Debug)]
pub struct Tileset {
    pub atlas: Sprite,
    pub palette: Palette,
    pub tile: usize,
    pub colunas: usize,
    pub tiles: Vec<TileInfo>,
}
impl Tileset {
    pub fn origem(&self, id: usize) -> (i32, i32) {
        (((id % self.colunas) * self.tile) as i32, ((id / self.colunas) * self.tile) as i32)
    }
}

pub const COLUNAS: usize = 16;
pub const VAR_BORDA: usize = 3;
pub const VAR_CENTRO: usize = 8;
pub const QUADROS_AGUA: usize = 4;
pub const VAR_AGUA: usize = 4;
pub const VAR_FACE: usize = 4;
const MS_AGUA: u32 = 220;

/// Altura do barranco, em tiles.
pub fn altura_face(masmorra: bool) -> i32 {
    if masmorra { 3 } else { 2 }
}

/// Meia coluna da face: nada, rocha até embaixo, ou o pé com o recorte da quina de cima.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Meia {
    Nada,
    Cheia,
    /// Pé reto, no meio do tile.
    Pe,
    /// Pé que sobe para o lado de fora (canto saliente) ou desce (canto reentrante).
    PeSobe,
    PeDesce,
}
pub const MEIAS: [Meia; 5] = [Meia::Nada, Meia::Cheia, Meia::Pe, Meia::PeSobe, Meia::PeDesce];

/// Quina sul do platô em cada metade do tile, pela máscara: (esquerda, direita).
pub fn quinas(m: u8) -> (Meia, Meia) {
    let e = match m { 3 | 7 => Meia::Pe, 1 | 9 => Meia::PeSobe, 11 => Meia::PeDesce, _ => Meia::Nada };
    let d = match m { 3 | 11 => Meia::Pe, 2 | 6 => Meia::PeSobe, 7 => Meia::PeDesce, _ => Meia::Nada };
    (e, d)
}

/// Monta o atlas e guarda onde cada (terreno, máscara, variação) ficou.
pub struct Montador<'a> {
    pub b: &'a Bioma,
    pub t: usize,
    celulas: Vec<Sprite>,
    pub infos: Vec<TileInfo>,
    pub ids: HashMap<(String, u8, usize), u32>,
    solidos: HashMap<u32, Vec<bool>>,
    recortes: HashMap<(u32, Vec<bool>), u32>,
}

/// Sem semente própria: o atlas de um bioma é sempre o mesmo, qualquer que seja o mapa.
const SEMENTE: u32 = 7;

type Pecas = (Vec<Sprite>, Vec<TileInfo>, HashMap<(String, u8, usize), u32>, HashMap<u32, Vec<bool>>);
/// Terrenos já desenhados, por bioma e tile: para compor um mapa, ele é montado e conferido várias vezes.
static PRONTOS: Mutex<BTreeMap<(&'static str, usize), Arc<Pecas>>> = Mutex::new(BTreeMap::new());

/// Distância com sinal à borda do terreno (positivo = dentro). Todo cruzamento cai no meio do lado, então qualquer
/// vizinho encaixa. O expoente deixa a diagonal quase reta: com círculos, um rio enviesado vira escadinha.
fn dist(m: u8, x: f32, y: f32, t: f32) -> f32 {
    const P: f32 = 1.32;
    let r = t / 2.0;
    let d = |i: usize| {
        let (cx, cy) = ([0.0, t, 0.0, t][i], [0.0, 0.0, t, t][i]);
        ((x - cx).abs().powf(P) + (y - cy).abs().powf(P)).powf(1.0 / P)
    };
    match m {
        0 => -99.0,
        15 => 99.0,
        3 => r - y,
        12 => y - r,
        5 => r - x,
        10 => x - r,
        _ if m.count_ones() == 3 => d((!m & 15).trailing_zeros() as usize) - r,
        _ => (0..4).filter(|i| m >> i & 1 == 1).map(|i| r - d(i)).fold(-99.0, f32::max),
    }
}

/// O mesmo, com cantos retos: ponte, escada, tapete e parede de sala.
fn reta(m: u8, x: f32, y: f32, t: f32) -> f32 {
    let r = t / 2.0;
    let d = |i: usize| {
        let (ox, oy) = ((i & 1) as f32 * r, (i >> 1) as f32 * r);
        let (a, b) = ((ox - x).max(x - ox - r).max(0.0), (oy - y).max(y - oy - r).max(0.0));
        (a * a + b * b).sqrt()
    };
    let aqui = (x >= r) as usize | ((y >= r) as usize) << 1;
    if m >> aqui & 1 == 1 {
        (0..4).filter(|i| m >> i & 1 == 0).map(d).fold(99.0, f32::min)
    } else {
        -(0..4).filter(|i| m >> i & 1 == 1).map(d).fold(99.0, f32::min)
    }
}

impl<'a> Montador<'a> {
    pub fn novo(b: &'a Bioma, t: usize) -> Self {
        // O desenho corre fora do cadeado: quem espera por ele pode ser uma das linhas que desenham.
        let guardado = PRONTOS.lock().unwrap().get(&(b.nome, t)).cloned();
        let p = guardado.unwrap_or_else(|| {
            let mut m = Montador { b, t, celulas: vec![], infos: vec![], ids: HashMap::new(), solidos: HashMap::new(), recortes: HashMap::new() };
            m.terrenos();
            let p = Arc::new((m.celulas, m.infos, m.ids, m.solidos));
            PRONTOS.lock().unwrap().insert((b.nome, t), p.clone());
            p
        });
        let (celulas, infos, ids, solidos) = (*p).clone();
        Montador { b, t, celulas, infos, ids, solidos, recortes: HashMap::new() }
    }

    /// Medida do tile 32 em pixels deste tile, com mínimo.
    fn u(&self, v: f32, min: i32) -> i32 {
        ((v * self.t as f32 / 32.0).round() as i32).max(min)
    }
    fn f(&self, v: f32) -> f32 {
        v * self.t as f32 / 32.0
    }
    fn fino(&self) -> bool {
        self.t >= 24
    }
    fn cheio(&self, c: u8) -> Sprite {
        Sprite { w: self.t, h: self.t, px: vec![c; self.t * self.t] }
    }
    fn pinta(&self, f: impl Fn(i32, i32) -> u8) -> Sprite {
        let t = self.t as i32;
        Sprite { w: self.t, h: self.t, px: (0..t * t).map(|i| f(i % t, i / t)).collect() }
    }

    #[allow(clippy::too_many_arguments)]
    fn poe(&mut self, terreno: &str, mascara: Option<u8>, chave: u8, var: usize, quadros: Vec<Sprite>, ms: u32, solido: Option<Vec<bool>>, peso: f32) -> u32 {
        // Animação não pode quebrar de linha no meio: o atlas fica legível e o Godot lê os quadros em sequência.
        let n = quadros.len();
        while n > 1 && self.celulas.len() % COLUNAS + n > COLUNAS {
            self.vazio();
        }
        let id = self.celulas.len() as u32;
        let base = if mascara.is_some() || chave > 0 { format!("{terreno}_{chave:02}_{var}") } else { format!("{terreno}_{var}") };
        let colisao = solido.as_ref().map_or(vec![], |m| poligonos(m, self.t, (self.t / 4).max(4)));
        for (q, s) in quadros.into_iter().enumerate() {
            self.infos.push(TileInfo {
                nome: if q == 0 { base.clone() } else { format!("{base}#{q}") },
                terreno: terreno.into(),
                mascara,
                quadros: if q == 0 { n } else { 0 },
                ms: if n > 1 { ms } else { 0 },
                colisao: if q == 0 { colisao.clone() } else { vec![] },
                peso,
                recorte: false,
            });
            self.celulas.push(s);
        }
        if let Some(m) = solido.filter(|_| !colisao.is_empty()) {
            self.solidos.insert(id, m);
        }
        self.ids.insert((terreno.into(), chave, var), id);
        id
    }

    fn vazio(&mut self) {
        self.infos.push(TileInfo { nome: "vazio".into(), terreno: "vazio".into(), mascara: None, quadros: 1, ms: 0, colisao: vec![], peso: 1.0, recorte: false });
        self.celulas.push(Sprite::new(self.t, self.t));
    }

    fn fecha_linha(&mut self) {
        while self.celulas.len() % COLUNAS != 0 {
            self.vazio();
        }
    }

    /// Cópia de um tile sólido com um pedaço liberado (ponte ou escada por cima). Sem sólido no pedaço, devolve o mesmo.
    pub fn recortar(&mut self, id: u32, livre: &[bool]) -> u32 {
        let Some(s) = self.solidos.get(&id) else { return id };
        if !s.iter().zip(livre).any(|(a, b)| *a && *b) {
            return id;
        }
        let novo: Vec<bool> = s.iter().zip(livre).map(|(a, b)| *a && !*b).collect();
        if let Some(&k) = self.recortes.get(&(id, novo.clone())) {
            return k;
        }
        let i = id as usize;
        let n = self.infos[i].quadros;
        while n > 1 && self.celulas.len() % COLUNAS + n > COLUNAS {
            self.vazio();
        }
        let k = self.celulas.len() as u32;
        for q in 0..n {
            let mut f = self.infos[i + q].clone();
            f.nome = format!("{}_recorte{}{}", self.infos[i].nome, self.recortes.len(), if q == 0 { String::new() } else { format!("#{q}") });
            f.colisao = if q == 0 { poligonos(&novo, self.t, (self.t / 4).max(4)) } else { vec![] };
            f.recorte = true;
            self.infos.push(f);
            self.celulas.push(self.celulas[i + q].clone());
        }
        self.recortes.insert((id, novo), k);
        k
    }

    /// Carimba dando a volta na borda do tile: a textura sempre emenda.
    fn volta(&self, s: &mut Sprite, x: i32, y: i32, c: u8) {
        let t = self.t as i32;
        s.set(x.rem_euclid(t), y.rem_euclid(t), c);
    }

    /// Lugar da marca `i`, de até `w`×`h` pixels. A que cruza a beira do tile é a mesma em todas as variações, senão o
    /// vizinho a corta e sobra pixel solto; as de dentro mudam. O sorteio devolvido decide o resto da marca.
    fn marca(&self, sd: u32, var: usize, i: usize, w: i32, h: i32) -> (i32, i32, Rng) {
        let sd = SEMENTE ^ sd ^ (i as u32).wrapping_mul(7919);
        let mut g = Rng::novo(sd);
        let (x, y) = (g.i(self.t) as i32, g.i(self.t) as i32);
        let t = self.t as i32;
        if x + w > t || y + h > t {
            return (x, y, g);
        }
        let mut g = Rng::novo(sd ^ (var as u32 + 1).wrapping_mul(0x9E37));
        (g.i((t - w + 1) as usize) as i32, g.i((t - h + 1) as usize) as i32, g)
    }

    /// Água: fundo chapado com cristas curtas que deslizam 1 px e respiram em 4 tempos.
    fn agua(&self, var: usize, q: usize) -> Sprite {
        let t = self.t as i32;
        let c = &self.b.agua;
        let mut s = self.cheio(tom(c, 2));
        let maior = if self.fino() { 5 } else { 3 };
        let n = (self.t * self.t / 56).max(4);
        for i in 0..n {
            let (x, _, mut g) = self.marca(5, var, i, 3 + maior + 2, 1);
            // Altura em fileiras sorteadas: cristas espalhadas por igual, sem se empilhar.
            let y = (i as i32 * t / n as i32) + (hash(i as i32, 3, SEMENTE) * 2.0) as i32;
            let l0 = 3 + g.i(maior as usize) as i32;
            let f = (q + g.i(4)) % QUADROS_AGUA;
            let l = [l0 - 1, l0, l0 + 1, l0][f];
            let dx = [0, 0, 1, 1][f];
            let claro = i % 2 == 0;
            for k in 0..l.max(2) {
                self.volta(&mut s, x + dx + k, y, tom(c, if claro { 3 } else { 1 }));
            }
            // Faísca: rara, só numa variação, para não formar grade.
            if claro && f == 1 && i % 6 == 0 && var + 1 == VAR_AGUA && x + 4 < t {
                self.volta(&mut s, x + 1, y - 1, tom(c, 4));
                self.volta(&mut s, x + 2, y - 1, tom(c, 4));
            }
        }
        s
    }

    /// Tom de base do chão aberto: na neve ele é quase o mais claro.
    fn base_grama(&self) -> i32 {
        if self.b.neve() { 3 } else { 2 }
    }

    /// Textura cheia do terreno (periódica no tile). A variação 0 é a mais calma; as altas são enfeites.
    fn textura(&self, terreno: &str, var: usize) -> Sprite {
        let mut g = Rng::novo(SEMENTE ^ (var as u32 * 131 + terreno.len() as u32 * 7 + 11));
        match terreno {
            "pedra" | "piso" => self.lajes(&self.b.pedra, var),
            "terra" => self.chao_batido(var, &mut g),
            "arada" => self.sulcos(var),
            "grama_alta" => self.mato(var),
            _ if self.b.nome == "deserto" => self.areia(var, &mut g),
            _ => self.grama(var, &mut g),
        }
    }

    fn chao_batido(&self, var: usize, g: &mut Rng) -> Sprite {
        let c = &self.b.terra;
        let t = self.t as i32;
        let mut s = self.cheio(tom(c, 3));
        // Riscos curtos de pegada e, em algumas variações, seixos com luz em cima e sombra embaixo.
        for i in 0..self.t * self.t / 78 {
            let (x, y, mut q) = self.marca(0x7E, var, i, 5, 1);
            for k in 0..2 + q.i(4) as i32 {
                self.volta(&mut s, x + k, y, tom(c, if i % 3 == 0 { 4 } else { 2 }));
            }
        }
        for _ in 0..[0, 0, 1, 1, 2, 0, 3, 1][var % 8] {
            let (x, y) = (g.i(self.t - 5) as i32, g.i(self.t - 4) as i32);
            let grande = self.fino() && g.f() < 0.5;
            let px: &[(i32, i32, i32)] = if grande {
                &[(1, 0, 4), (2, 0, 4), (0, 1, 4), (1, 1, 4), (2, 1, 2), (3, 1, 2), (0, 2, 2), (1, 2, 2), (2, 2, 2), (3, 2, 1), (1, 3, 1), (2, 3, 1), (4, 2, 1), (3, 3, 1)]
            } else {
                &[(0, 0, 4), (1, 0, 4), (0, 1, 2), (1, 1, 2), (2, 1, 1), (0, 2, 1), (1, 2, 1)]
            };
            for &(dx, dy, k) in px {
                s.set(x + dx, y + dy, tom(c, k));
            }
        }
        if self.b.nome == "outono" && var >= 5 {
            self.folhas_secas(&mut s, g, 3 * t as usize / 32 + 1);
        }
        s
    }

    fn folhas_secas(&self, s: &mut Sprite, g: &mut Rng, n: usize) {
        for i in 0..n {
            let (x, y) = (g.i(self.t - 3) as i32, g.i(self.t - 2) as i32);
            let c = tom(&self.b.folha, 2 + (i % 3) as i32);
            for (dx, dy, k) in [(0, 0, c), (1, 0, c), (1, 1, c), (2, 1, tom(&self.b.folha, 1)), (0, 1, tom(&self.b.folha, 1))] {
                s.set(x + dx, y + dy, k);
            }
        }
    }

    /// Tufinho de três lâminas com o pé escuro.
    fn tufinho(&self, s: &mut Sprite, x: i32, y: i32, grande: bool, k: i32) {
        let c = &self.b.grama;
        let (claro, pe) = (tom(c, k + 1), tom(c, k - 1));
        let px: &[(i32, i32, bool)] = if grande && self.fino() {
            &[(0, 1, true), (0, 2, true), (2, 0, true), (2, 1, true), (2, 2, true), (4, 1, true), (4, 2, true), (1, 3, false), (2, 3, false), (3, 3, false), (1, 2, false), (3, 2, false)]
        } else {
            &[(0, 0, true), (0, 1, true), (2, 0, true), (2, 1, true), (1, 2, false), (1, 1, false)]
        };
        // Preso ao tile: tufo cortado na beira vira lasca.
        let (x, y) = (x.min(self.t as i32 - 5), y.min(self.t as i32 - 4));
        for &(dx, dy, l) in px {
            s.set(x + dx, y + dy, if l { claro } else { pe });
        }
    }

    fn grama(&self, var: usize, g: &mut Rng) -> Sprite {
        let c = &self.b.grama;
        let k = self.base_grama();
        let t = self.t as i32;
        let mut s = self.cheio(tom(c, k));
        // Riscos soltos, quase invisíveis: tiram a cara de plástico do fundo.
        for i in 0..if self.fino() { 4 } else { 1 } {
            let (x, y, _) = self.marca(0x3B, var, i, 3, 1);
            for j in 0..2 + i as i32 % 2 {
                self.volta(&mut s, x + j, y, tom(c, if i % 2 == 0 && !self.b.neve() { k + 1 } else { k - 1 }));
            }
        }
        // Tufos em grupos, com chão chapado entre eles: textura por igual vira ruído.
        let grupos = [0, 1, 1, 2, 1, 1, 1, 2][var % 8];
        for i in 0..grupos {
            let (x, y) = (g.i(self.t) as i32, g.i(self.t) as i32);
            for j in 0..[1, 1, 2, 3, 1, 1, 2, 3][var % 8] {
                self.tufinho(&mut s, (x + [0, 7, 3][j] + g.i(2) as i32) % t, (y + [0, 3, 7][j] * t / 32 + g.i(2) as i32) % t, (i + j) % 2 == 0, k);
            }
        }
        let b = self.b;
        match var % 8 {
            4 if !b.neve() => {
                // Florzinhas em grupo de três.
                let (x, y) = (g.i(self.t - 11) as i32, g.i(self.t - 11) as i32);
                for (j, (dx, dy)) in [(0, 0), (6, 3), (2, 7)].into_iter().enumerate() {
                    let (dx, dy) = (dx * t / 32 + (t < 24) as i32 * j as i32 * 2, dy * t / 32 + (t < 24) as i32 * j as i32);
                    let f = if j == 1 { [b.ouro[2], b.ouro[1]] } else { [b.flor[4], b.flor[3]] };
                    for (a, d, q) in [(0, 0, f[0]), (1, 0, f[0]), (0, 1, f[0]), (1, 1, f[1]), (1, 2, tom(c, 0)), (0, 2, tom(c, 0))] {
                        s.set(x + dx + a, y + dy + d, q);
                    }
                }
            }
            5 => {
                let (x, y) = (g.i(self.t - 4) as i32, g.i(self.t - 3) as i32);
                let p = &b.pedra;
                for (dx, dy, q) in [(1, 0, 4), (2, 0, 4), (0, 1, 3), (1, 1, 3), (2, 1, 3), (3, 1, 2), (0, 2, 1), (1, 2, 1), (2, 2, 1), (3, 2, 1)] {
                    s.set(x + dx, y + dy, tom(p, q));
                }
            }
            6 if matches!(b.nome, "outono" | "floresta") => self.folhas_secas(&mut s, g, if b.nome == "outono" { 4 } else { 2 }),
            _ => {}
        }
        s
    }

    /// Areia: ondulações do vento em arcos curtos.
    fn areia(&self, var: usize, g: &mut Rng) -> Sprite {
        let c = &self.b.grama;
        let mut s = self.cheio(tom(c, 2));
        let n = [1, 2, 3, 3, 2, 1, 4, 2][var % 8] * if self.fino() { 2 } else { 1 };
        for i in 0..n {
            let l = self.u(7.0 + g.r(0.0, 7.0), 4);
            // As que cruzam a beira cortariam no vizinho: ficam todas dentro.
            let (x, y) = (g.i((self.t as i32 - l) as usize) as i32, 1 + g.i(self.t - 2) as i32);
            for k in 0..l {
                let dy = (4 * k * (l - k) / (l * l).max(1)).min(1);
                s.set(x + k, y - dy, tom(c, if i % 3 == 2 { 1 } else { 3 }));
                if i % 3 != 2 && k > 1 && k < l - 1 {
                    s.set(x + k, y - dy + 1, tom(c, 1));
                }
            }
        }
        if var % 8 == 5 {
            let (x, y) = (g.i(self.t - 4) as i32, g.i(self.t - 3) as i32);
            for (dx, dy, q) in [(1, 0, 4), (2, 0, 4), (0, 1, 3), (1, 1, 3), (2, 1, 2), (3, 1, 1), (1, 2, 1), (2, 2, 1)] {
                s.set(x + dx, y + dy, tom(&self.b.pedra, q));
            }
        }
        s
    }

    /// Mato alto: lâminas em fileiras desencontradas, com fundo escuro.
    fn mato(&self, var: usize) -> Sprite {
        let c = &self.b.grama;
        let t = self.t as i32;
        let k = self.base_grama() - 1;
        let mut s = self.cheio(tom(c, k));
        let (cel, h) = (4, if self.fino() { 5 } else { 4 });
        let n = (t / cel).max(1);
        let m = (t / h).max(1);
        for j in 0..m {
            for i in 0..n {
                // Lâmina que passa da beira: a mesma em todas as variações.
                let beira = i == n - 1 || j == m - 1;
                let mut g = Rng::novo(SEMENTE ^ (i * 91 + j * 1777) as u32 ^ if beira { 0 } else { (var as u32 + 1) * 0x5B1 });
                if g.f() > if beira { 0.7 } else if var == 0 { 0.62 } else { 0.78 } {
                    continue;
                }
                let (x, y) = (i * cel + (j % 2) * 2 + g.i(2) as i32, j * t / m + g.i(2) as i32);
                let q = g.f();
                let luz = tom(c, if q < 0.10 { k + 2 } else if q < 0.70 { k + 1 } else { k - 1 });
                for d in 0..h - 1 {
                    self.volta(&mut s, x + (d == 0) as i32 * if q < 0.35 { 1 } else { 0 }, y + d, luz);
                }
                self.volta(&mut s, x + 1, y + h - 2, tom(c, k - 1));
            }
        }
        s
    }

    /// Terra arada: leiras deitadas com crista clara e sulco escuro.
    fn sulcos(&self, var: usize) -> Sprite {
        let c = &self.b.terra;
        let p = (self.t as i32 / 4).max(4);
        self.pinta(|x, y| {
            let q = (y + if self.fino() && hash(x / 6, y / p, SEMENTE ^ var as u32) < 0.3 { 1 } else { 0 }) % p;
            let k = if q == 0 { 0 } else if q == 1 { 2 } else if q == p - 1 { 1 } else if q <= p / 2 { 3 } else { 2 };
            let torrao = hash(x / 3, y / 2, SEMENTE ^ 0x91 ^ var as u32);
            tom(c, if k == 3 && torrao < 0.12 { 4 } else if k == 2 && torrao > 0.88 { 1 } else { k })
        })
    }

    /// Lajes irregulares com rejunte escuro, topo claro e base sombreada.
    fn lajes(&self, c: &[u8], var: usize) -> Sprite {
        let t = self.t as i32;
        let mut s = self.cheio(tom(c, 0));
        // Fiadas de uns 16 px; o corte vertical alterna, então o padrão nunca vira xadrez.
        let n = if t >= 40 { 3 } else { 2 };
        for f in 0..n {
            let des = f * t / n + if f % 2 == 1 { (t / 16).max(1) } else { 0 };
            let cortes: [i32; 3] = if (f as usize + var) % 2 == 0 { [0, t * 9 / 16, t] } else { [0, t * 7 / 16, t] };
            for k in 0..2 {
                let (x0, x1, y0, y1) = (cortes[k] + des, cortes[k + 1] + des, f * t / n, (f + 1) * t / n);
                let h = hash(k as i32 + f * 2, var as i32, SEMENTE ^ 0x1A);
                // A laje que atravessa a beira do tile é a mesma em todas as variações.
                let base = if k == 0 && h < 0.24 && var > 0 { 2 } else { 3 };
                for y in y0..y1 - 1 {
                    for x in x0..x1 - 1 {
                        let quina = (x == x0 || x == x1 - 2) && (y == y0 || y == y1 - 2);
                        let k = if quina { 1 } else if y == y0 || (x == x0 && y < y1 - 3) { base + 1 } else if y == y1 - 2 || x == x1 - 2 { base - 1 } else { base };
                        self.volta(&mut s, x, y, tom(c, k));
                    }
                }
                if h > 0.70 && k == 0 && self.fino() {
                    // Trinca em três lances.
                    let (x, y) = (x0 + 3, y0 + 1);
                    for (dx, dy) in [(0, 0), (1, 1), (1, 2), (2, 3), (3, 3), (4, 4), (4, 5)] {
                        self.volta(&mut s, x + dx, y + dy, tom(c, 1));
                    }
                }
            }
        }
        if var % 4 == 3 && !matches!(self.b.nome, "deserto") {
            // Capim (ou limo) brotando no rejunte.
            let y = t / n - 1;
            for (x, dy) in [(3, 0), (4, 0), (5, 0), (5, -1), (4, -1), (4, -2), (12, 0), (13, 0), (13, -1)] {
                self.volta(&mut s, x, y + dy, tom(&self.b.grama, if dy == 0 { 1 } else { 2 }));
            }
        }
        s
    }

    /// Ondulação da beira: zera nos lados do tile, onde o vizinho continua. A mesma para todos os terrenos de um canto:
    /// assim a grama acompanha a margem quando as duas mudam juntas.
    fn onda(&self, m: u8, var: usize, x: f32, y: f32) -> f32 {
        let t = self.t as f32;
        let sd = SEMENTE ^ (m as u32 * 53 + var as u32 * 977);
        let env = (x.min(y).min(t - x).min(t - y) / self.f(5.0).max(2.5)).clamp(0.0, 1.0);
        let p = self.f(5.0).max(2.6);
        (zz(x / p, sd) + zz(y / p, sd ^ 0x55)) * 0.5 * self.f(3.2) * env
    }

    /// Recorta a textura pela máscara e trata a borda conforme o terreno. Devolve também onde o tile é sólido.
    fn borda(&self, terreno: &str, m: u8, var: usize, q: usize) -> (Sprite, Vec<bool>) {
        let t = self.t as f32;
        let n = self.t as i32;
        let b = self.b;
        let tex = self.textura(terreno, 0);
        let quadrada = terreno == "tapete";
        let amp = match terreno { "pedra" | "arada" => 0.45, "piso" => 0.0, _ => 1.0 };
        let d = |x: i32, y: i32| {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            if quadrada { reta(m, px, py, t) } else { dist(m, px, py, t) + amp * self.onda(m, var, px, py) }
        };
        // Altura do barranco da margem: só onde a terra olha para o sul.
        let hb = self.u(6.0, 3);
        let mut s = Sprite::new(self.t, self.t);
        let mut solido = vec![false; self.t * self.t];
        let k0 = self.base_grama();
        for x in 0..n {
            let mut quina: Option<i32> = None;
            for y in 0..n {
                let v = d(x, y);
                let (gx, gy) = (d(x + 1, y) - d(x - 1, y), d(x, y + 1) - d(x, y - 1));
                // Quanto a beira olha para a luz (alto, à esquerda).
                let luz = (gx * 0.6 + gy * 0.8) / (gx * gx + gy * gy).sqrt().max(0.01);
                let (sul, norte) = (gy < -0.5, gy > 0.5);
                if v > 0.0 {
                    quina = Some(y);
                }
                let cor = match terreno {
                    "terra" | "piso" => {
                        let c = if terreno == "terra" { &b.terra } else { &b.pedra };
                        let p = quina.map_or(99, |q| y - q);
                        solido[(y * n + x) as usize] = v <= 0.0;
                        if v > 1.7 {
                            tex.get(x, y)
                        } else if v > 0.0 {
                            tom(c, if sul || luz > 0.2 { 4 } else if luz < -0.2 { 2 } else { 3 })
                        } else if p <= hb {
                            // Barranco: terra cortada, com raízes e pedras sugeridas por riscos em pé.
                            let h = hash((x + 60) / 3, var as i32, SEMENTE ^ 0x6A);
                            tom(c, if p == hb { 0 } else if p == 1 { 2 } else if h < 0.25 && p > 2 { 0 } else if h > 0.8 && p < hb - 1 { 2 } else { 1 })
                        } else {
                            // Fora: sombra de contato, água rasa e a linha de espuma que avança e recua.
                            let e = [0.0, 0.6, 1.2, 0.6][q % 4];
                            let fora = -v.max(d(x, y - hb));
                            let falha = hash((x + y * 2) / 5, (x - y + 90) / 7, SEMENTE ^ 0x3F) < 0.24;
                            if fora < 1.1 { tom(&b.agua, 0) }
                            else if fora < self.f(3.0).max(2.0) + e { tom(&b.agua, 3) }
                            else if fora < self.f(3.0).max(2.0) + 1.0 + e && !falha { tom(&b.agua, 4) }
                            else { 0 }
                        }
                    }
                    "pedra" => {
                        let c = &b.pedra;
                        if v > 1.2 { tex.get(x, y) }
                        else if v > 0.0 { tom(c, if luz > 0.1 { 4 } else { 2 }) }
                        else if sul && v > -self.f(3.4).max(2.0) { tom(c, if v > -self.f(2.2).max(1.0) { 1 } else { 0 }) }
                        else if v > -1.0 { tom(c, 0) }
                        else { 0 }
                    }
                    "tapete" => {
                        let c = [b.verm[0], b.verm[1], b.telha[3]];
                        if v <= 0.0 { if v > -1.0 && sul { b.sombra[0] } else { 0 } }
                        else if v <= self.f(2.0).max(1.0) { c[0] }
                        else if v <= self.f(4.6).max(2.0) { if luz > 0.0 { b.ouro[2] } else { b.ouro[1] } }
                        else if v <= self.f(6.4).max(3.0) { c[0] }
                        else {
                            // Losangos discretos na trama.
                            let p = (n / 2).max(8);
                            let (a, d) = ((x.rem_euclid(p) - p / 2).abs(), (y.rem_euclid(p) - p / 2).abs());
                            if a + d == p / 2 - 1 { c[0] } else if a + d < 2 { b.ouro[0] } else { c[1] }
                        }
                    }
                    "arada" => {
                        let c = &b.terra;
                        if v > 1.6 { tex.get(x, y) }
                        else if v > 0.0 { tom(c, if luz > 0.2 { 1 } else { 0 }) }
                        else if v > -1.6 && luz < 0.0 { tom(c, 2) }
                        else { 0 }
                    }
                    _ => {
                        let alta = terreno == "grama_alta";
                        // Lâminas: pendem na borda de baixo e sobem na de cima, em comprimentos desencontrados.
                        let h = hash(x.rem_euclid(n), var as i32, SEMENTE ^ 0x17);
                        let pend = if sul { h * self.f(4.4).max(2.2) } else if norte { h * h * self.f(if alta { 5.0 } else { 3.2 }).max(1.6) } else { (hash(y, var as i32, SEMENTE ^ 0x29) * 1.5).floor() };
                        let v = v + pend;
                        let k = if alta { k0 - 1 } else { k0 };
                        if v > 2.7 { tex.get(x, y) }
                        else if v > 1.3 { if luz > 0.25 { tom(&b.grama, k + 1) } else if luz < -0.25 { tom(&b.grama, k - 1) } else { tex.get(x, y) } }
                        else if v > 0.0 { tom(&b.grama, if luz > 0.25 { k } else if alta || k0 < 3 { 0 } else { k0 - 2 }) }
                        else if !alta && luz < 0.0 && v > -1.7 { tom(&b.terra, 1) }
                        else { 0 }
                    }
                };
                s.set(x, y, cor);
            }
        }
        (s, solido)
    }

    /// Rocha do barranco: blocos em pé, cada um com a face esquerda iluminada. Emenda em cima, embaixo e dos lados; as
    /// variações só mexem nos blocos do miolo.
    fn rocha(&self, x: i32, y: i32, var: usize) -> i32 {
        let t = self.t as i32;
        if self.b.masmorra {
            // Tijolo: fiadas e larguras que dividem o tile, amarradas.
            let (h, l) = (self.u(8.0, 4), self.u(16.0, 8));
            let f = y.rem_euclid(t) / h;
            let des = (f % 2) * l / 2;
            let (i, p, q) = ((x + des).rem_euclid(t) / l, (x + des).rem_euclid(t) % l, y.rem_euclid(t) % h);
            let r = hash(i, f, SEMENTE ^ if (x + des) >= l && (x + des) < t { var as u32 * 31 } else { 0 });
            let base = if r < 0.22 { 1 } else if r > 0.90 { 3 } else { 2 };
            return if q == h - 1 || p == l - 1 { 0 } else if q == 0 || p == 0 && self.fino() { base + 1 } else if q == h - 2 || p == l - 2 { base - 1 } else { base };
        }
        let (gx, gy) = (if t >= 40 { 6 } else if t >= 24 { 4 } else { 3 }, if t >= 40 { 3 } else { 2 });
        let (cw, ch) = (t as f32 / gx as f32, t as f32 / gy as f32);
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        let (mut a, mut b) = ((f32::MAX, 0.0, 0.0, 0), f32::MAX);
        let (ci, cj) = ((px / cw).floor() as i32, (py / ch).floor() as i32);
        for j in cj - 2..=cj + 2 {
            for i in ci - 2..=ci + 2 {
                let (wi, wj) = (i.rem_euclid(gx), j.rem_euclid(gy));
                // Colunas da beira iguais em todas as variações: qualquer tile casa com qualquer vizinho.
                let sd = SEMENTE ^ if wi == 0 || wi == gx - 1 { 0x700 } else { 0x700 + var as u32 * 37 };
                let cx = (i as f32 + 0.5 + (hash(wi, wj, sd) - 0.5) * 0.62) * cw;
                let cy = (j as f32 + 0.5 + (wi % 2) as f32 * 0.5 + (hash(wi, wj, sd ^ 0x9) - 0.5) * 0.5) * ch;
                let (dx, dy) = ((px - cx) / cw, (py - cy) / ch);
                // Métrica de quina dura: blocos facetados, não bolhas.
                let d = dx.abs() * 0.9 + dy.abs() * 0.8 + (dx * dx + dy * dy).sqrt() * 0.5;
                if d < a.0 {
                    b = a.0;
                    a = (d, dx, dy, wi * 7 + wj + if wi == 0 || wi == gx - 1 { 0 } else { var as i32 * 11 });
                } else if d < b {
                    b = d;
                }
            }
        }
        let (dx, dy) = (a.1, a.2);
        let fresta = (b - a.0) * cw;
        if fresta < 1.15 {
            return 0;
        }
        let r = hash(a.3, 3, SEMENTE ^ 0x44);
        let base = if r < 0.28 { 1 } else { 2 };
        // Dois planos por bloco: o da esquerda pega luz, o da direita não; quina de cima clara.
        let plano = dx + (r - 0.5) * 0.3 + dy * 0.12;
        let k = if plano < -0.06 { base + 1 } else if plano < 0.26 { base } else { base - 1 };
        let topo = dy < -0.36 && fresta < cw * 0.9;
        (if topo && plano < 0.2 { k + 1 } else if dy > 0.40 { k - 1 } else { k }).clamp(0, 4)
    }

    /// Tom da rocha com a sombra da aba de cima (`p` px abaixo da quina) e o escurecido do pé (`resta` px acima dele).
    fn face(&self, x: i32, y: i32, p: i32, resta: i32, var: usize) -> u8 {
        let k = self.rocha(x, y, var);
        let k = if p < self.u(3.0, 2) { k.min(1) - 1 } else if p < self.u(6.0, 3) { k - 1 } else { k };
        let k = if resta <= 1 { 0 } else if resta < self.u(7.0, 3) { k - 1 } else { k };
        tom(&self.b.rocha, k)
    }

    /// Tom da borda lateral da face, fora do meio do tile: 3 px do lado da luz, 4 do outro.
    fn aba(&self, x: i32) -> Option<i32> {
        let r = self.t as i32 / 2;
        let (d, esq) = if x < r { (r - x, true) } else { (x - r + 1, false) };
        let l = self.u(if esq { 3.0 } else { 4.0 }, 2);
        (d <= l).then_some(if d == l { 0 } else if esq { 2 } else { 1 })
    }

    fn quina_y(&self, forma: Meia, x: i32, direita: bool) -> Option<i32> {
        // A quina de cada meia coluna, achada na mesma curva do platô.
        let m = match (forma, direita) {
            (Meia::Pe, _) => 3,
            (Meia::PeSobe, false) => 1,
            (Meia::PeSobe, true) => 2,
            (Meia::PeDesce, false) => 11,
            (Meia::PeDesce, true) => 7,
            _ => return None,
        };
        (0..self.t as i32).rev().find(|&y| self.beira(m, x, y) > 0.0)
    }

    fn beira(&self, m: u8, x: i32, y: i32) -> f32 {
        let (px, py, t) = (x as f32 + 0.5, y as f32 + 0.5, self.t as f32);
        if self.b.masmorra { reta(m, px, py, t) } else { dist(m, px, py, t) }
    }

    /// Topo do platô (ou da parede), com o começo da face embutido. `coberto`: linhas em que a metade de fora já é face
    /// de um trecho mais alto; ali não entra borda nem sombra.
    fn plato(&self, m: u8, var: usize, coberto: i32) -> (Sprite, Vec<bool>) {
        let n = self.t as i32;
        let b = self.b;
        let k0 = self.base_grama();
        let tex = self.textura("grama", if m == 15 { var } else { 0 });
        let mut s = Sprite::new(self.t, self.t);
        let mut solido = vec![false; self.t * self.t];
        let capa = self.f(9.0).max(4.0);
        let (e, dir) = quinas(m);
        // Onde a face acaba de lado, a rocha avança até alinhar com a quina de cima.
        let sobra = |x: i32| self.aba(x).filter(|_| !b.masmorra && (if x < n / 2 { dir } else { e }) != Meia::Nada && (if x < n / 2 { e } else { dir }) == Meia::Nada);
        let alto = |x: i32| (0..n).rev().find(|&y| self.beira(m, x, y) > 0.0);
        for x in 0..n {
            let tem = if x < n / 2 { e } else { dir } != Meia::Nada;
            let mut quina: Option<i32> = None;
            for y in 0..n {
                let v = self.beira(m, x, y);
                let (gx, gy) = (self.beira(m, x + 1, y) - self.beira(m, x - 1, y), self.beira(m, x, y + 1) - self.beira(m, x, y - 1));
                let i = (y * n + x) as usize;
                if v > 0.0 {
                    quina = Some(y);
                    let luz = (gx * 0.6 + gy * 0.8) / (gx * gx + gy * gy).sqrt().max(0.01);
                    s.set(x, y, if b.masmorra {
                        solido[i] = true;
                        // Capa de pedra clara na beira; o miolo da parede é vazio escuro.
                        if v <= 1.0 { b.rocha[if gy < -0.3 || luz > 0.0 { 4 } else { 1 }] }
                        else if v <= capa { b.rocha[if hash((x + y * (gx.abs() > gy.abs()) as i32) / self.u(9.0, 5), var as i32, SEMENTE) < 0.12 { 2 } else { 3 }] }
                        else if v <= capa + 1.0 { b.rocha[1] }
                        else { b.rocha[0] }
                    } else {
                        solido[i] = v <= self.f(2.0).max(1.0);
                        if v <= 1.0 { tom(&b.grama, if gy < -0.4 || luz > 0.0 { 4 } else { 1 }) }
                        else if v <= self.f(3.0).max(2.0) && (gy < -0.4 || luz > 0.0) { tom(&b.grama, 3) }
                        else { tex.get(x, y) }
                    });
                } else if let Some(q) = quina.filter(|_| tem) {
                    // Aba de capim desigual sobre a quina, depois a rocha.
                    let p = y - q - 1;
                    let h = hash(x, var as i32, SEMENTE ^ 0x71);
                    let fr = if b.masmorra { 0 } else { (h * self.f(6.0).max(3.0)) as i32 + (h > 0.2) as i32 };
                    solido[i] = true;
                    s.set(x, y, if p < fr { tom(&b.grama, if p == fr - 1 { if k0 == 3 { 1 } else { 0 } } else if p == 0 { k0 } else { k0 - 1 }) } else { self.face(x, y, p, 99, var) });
                } else if !b.masmorra && y >= coberto {
                    // Lados e fundo: quina de rocha estreita, mais larga e com sombra no lado que não vê a luz.
                    let (leste, norte) = (gx < -0.4 && gy.abs() < gx.abs(), gy > 0.4 && gy.abs() >= gx.abs());
                    let l = self.f(if leste { 4.0 } else if norte { 1.6 } else { 3.0 }).max(1.4);
                    // A sombra afina conforme a beira vira para o norte, em vez de sumir de uma vez.
                    let cai = (-gx / (gx * gx + gy * gy).sqrt().max(0.01) * 1.25 - 0.25).clamp(0.0, 1.0) * self.f(5.0).max(2.0);
                    let c = if let Some(k) = sobra(x).filter(|_| v <= 0.0 && alto(if x < n / 2 { n / 2 } else { n / 2 - 1 }).is_some_and(|q| y > q)) {
                        solido[i] = true;
                        tom(&b.rocha, k)
                    } else if v > -l {
                        solido[i] = true;
                        tom(&b.rocha, if v > -1.0 { if leste { 2 } else { 3 } } else if v < -l + 1.1 { 0 } else if leste { 1 } else { 2 })
                    } else if v > -l - cai { tom(&b.grama, (k0 - 2).max(0)) } else { 0 };
                    s.set(x, y, c);
                } else if v > -1.0 && b.masmorra {
                    s.set(x, y, b.rocha[0]);
                }
            }
        }
        (s, solido)
    }

    /// Face da parede vertical, por meias colunas. A linha de cima da rocha fica no tile do platô.
    fn face_tile(&self, meias: (Meia, Meia), var: usize) -> (Sprite, Vec<bool>) {
        let n = self.t as i32;
        let b = self.b;
        let mut s = Sprite::new(self.t, self.t);
        let mut solido = vec![false; self.t * self.t];
        for x in 0..n {
            let dir = x >= n / 2;
            let f = if dir { meias.1 } else { meias.0 };
            let fim = match f {
                Meia::Nada => {
                    // O outro lado ainda é rocha: a borda alinha com a quina do platô.
                    let o = if dir { meias.0 } else { meias.1 };
                    let fim = match o { Meia::Nada => 0, Meia::Cheia => n, _ => self.quina_y(o, if dir { n / 2 - 1 } else { n / 2 }, !dir).map_or(0, |y| y + 1) };
                    if let Some(k) = self.aba(x).filter(|_| !b.masmorra) {
                        // Na quina arredondada do pé, a borda acaba em degrau de 1 px.
                        let fora = if x < n / 2 { n / 2 - x } else { x - n / 2 + 1 };
                        for y in 0..fim.max(if o == Meia::PeSobe { self.u(4.0, 2) - fora } else { 0 }) {
                            s.set(x, y, tom(&b.rocha, k));
                            solido[(y * n + x) as usize] = true;
                        }
                    }
                    continue;
                }
                Meia::Cheia => n + 99,
                _ => match self.quina_y(f, x, dir) { Some(y) => y + 1, None => 0 },
            };
            for y in 0..fim.min(n) {
                s.set(x, y, self.face(x, y, 99, fim - 1 - y, var));
                solido[(y * n + x) as usize] = true;
            }
            if fim >= n {
                continue;
            }
            // Sombra no chão, e moitinhas no pé do barranco que quebram a linha reta.
            for y in fim.max(0)..(fim + self.u(3.0, 2)).min(n) {
                s.set(x, y, if b.masmorra { b.sombra[0] } else { tom(&b.grama, (self.base_grama() - 2).max(0)) });
            }
            // Cada moita é um montinho: alta no meio, com lâminas desiguais.
            let l = self.u(9.0, 5);
            let (i, p) = ((x + n) / l, (x + n) % l);
            let h = hash(i, var as i32, SEMENTE ^ 0x23);
            if !b.masmorra && h < 0.46 && fim > 4 && (x / l) * l + l <= n {
                let v = (p as f32 + 0.5) / l as f32 * 2.0 - 1.0;
                let a = ((1.0 - v * v) * self.f(4.0 + h * 9.0).max(2.4) + hash(x, 7, SEMENTE) * 1.4).round() as i32;
                for k in 0..a {
                    s.set(x, fim - k + 1, tom(&b.grama, self.base_grama() + if k == a - 1 && v < 0.5 { 1 } else if k >= a / 2 { 0 } else { -1 }));
                }
            }
        }
        (s, solido)
    }

    /// Degraus de pedra com mureta dos lados. Desce para o sul.
    fn escada(&self, m: u8) -> (Sprite, Vec<bool>) {
        let n = self.t as i32;
        let c = &self.b.pedra;
        let p = if self.fino() { 8 } else { 4 };
        let mur = self.f(5.0).max(2.0);
        let mut solido = vec![false; self.t * self.t];
        let s = {
            let mut s = Sprite::new(self.t, self.t);
            for y in 0..n {
                for x in 0..n {
                    // O alto da escada avança 2 px sobre a beira do platô, para cobrir a aba de capim.
                    let v = reta(m, x as f32 + 0.5, y as f32 + 0.5, n as f32).max(if y < n - 2 { reta(m, x as f32 + 0.5, y as f32 + 2.5, n as f32) } else { -99.0 });
                    if v <= 0.0 {
                        continue;
                    }
                    // Distância só aos lados leste e oeste: a mureta não fecha o alto nem o pé.
                    let cols = |dx: usize| (0..2).any(|j| m >> (dx + j * 2) & 1 == 1);
                    let r = n as f32 / 2.0;
                    let lado = match (cols(0), cols(1)) { (true, false) => r - x as f32 - 0.5, (false, true) => x as f32 + 0.5 - r, _ => 99.0 };
                    let esq = cols(1) && !cols(0);
                    let q = y.rem_euclid(p);
                    let k = if lado < mur {
                        solido[(y * n + x) as usize] = true;
                        if lado < 1.0 { if esq { 4 } else { 1 } } else if lado > mur - 1.0 { if esq { 1 } else { 3 } } else { 3 }
                    } else if p == 8 {
                        let sombra = esq && lado < mur + self.f(3.0);
                        [4, 3, 3, 3, 3, 2, 1, 0][q as usize] - (sombra && q < 6) as i32
                    } else {
                        [4, 3, 2, 0][q as usize]
                    };
                    s.set(x, y, tom(c, k));
                }
            }
            s
        };
        (s, solido)
    }

    /// Tabuleiro da ponte. `ns`: a ponte liga norte e sul (tábuas deitadas); senão, leste e oeste (tábuas em pé).
    fn ponte(&self, m: u8, var: usize, ns: bool) -> Sprite {
        let n = self.t as i32;
        let b = self.b;
        let c = &b.madeira;
        let l = if self.t == 24 { 6 } else if self.fino() { 8 } else { 5 };
        let esp = self.u(6.0, 3);
        let mut s = Sprite::new(self.t, self.t);
        let v = |x: i32, y: i32| reta(m, x as f32 + 0.5, y as f32 + 0.5, n as f32);
        for y in 0..n {
            for x in 0..n {
                let d = v(x, y);
                if d > 0.0 {
                    let (a, q) = if ns { (y, x) } else { (x, y) };
                    let (i, p) = (a / l, a % l);
                    let h = hash(i, var as i32, SEMENTE ^ 0x5D);
                    let base = if h < 0.26 { 2 } else { 3 };
                    let ultimo = p == l - 1 || a == n - 1;
                    // Veio e um nó ou outro; prego perto da beira.
                    let veio = hash(i * 5 + p, (q + (h * 9.0) as i32) / 7, SEMENTE ^ var as u32) < 0.16 && p > 0 && !ultimo;
                    let mut k = if ultimo { 0 } else if p == 0 { base + 1 } else if veio { base - 1 } else { base };
                    let (dl, dn) = (v(x + 1, y) - v(x - 1, y), v(x, y + 1) - v(x, y - 1));
                    let lateral = if ns { dl.abs() > dn.abs() } else { dn.abs() > dl.abs() };
                    if d < self.f(4.0).max(1.6) && lateral {
                        k = if d < 1.0 { 1 } else { k - 1 };
                    } else if d < 1.0 {
                        k = 1;
                    } else if self.fino() && lateral && (self.f(7.0)..self.f(8.0) + 0.6).contains(&d) && p == l / 2 - 1 {
                        k = 0;
                    }
                    s.set(x, y, tom(c, k));
                } else {
                    // Espessura do tabuleiro na beira sul e a sombra dela na água.
                    let cima = (1..=esp + self.u(4.0, 2)).find(|&k| y - k >= 0 && v(x, y - k) > 0.0);
                    if let Some(p) = cima {
                        s.set(x, y, if p <= esp { tom(c, if p == 1 { 2 } else if p == esp { 0 } else if (x + n) % self.u(16.0, 8) < 2 { 0 } else { 1 }) } else { b.sombra[0] });
                    } else if ns && d > -self.f(4.0).max(2.0) && x > 0 && v(x - self.u(4.0, 2), y) > 0.0 {
                        s.set(x, y, b.sombra[0]);
                    }
                }
            }
        }
        s
    }

    /// Desenha as peças em paralelo; quem chama as põe no atlas nesta mesma ordem.
    fn pecas<T: Send>(&self, casos: impl Iterator<Item = (u8, usize)>, f: impl Fn(&Self, u8, usize) -> T + Sync) -> Vec<(u8, usize, T)> {
        casos.collect::<Vec<_>>().into_par_iter().map(|(m, v)| (m, v, f(self, m, v))).collect()
    }

    fn terrenos(&mut self) {
        let b = self.b;
        // Máscaras de borda, com variações; a vazia, uma vez só.
        let bordas = |vars: usize| (0..vars).flat_map(|v| ((v > 0) as u8..15).map(move |m| (m, v)));
        let tudo = vec![true; self.t * self.t];
        for v in 0..VAR_AGUA {
            let qs = (0..QUADROS_AGUA).map(|q| self.agua(v, q)).collect();
            self.poe("agua", Some(15), 15, v, qs, MS_AGUA, Some(tudo.clone()), if v + 1 == VAR_AGUA { 0.12 } else { 1.0 });
        }
        // Água que fica por baixo de uma margem: quem bloqueia ali é o polígono da margem.
        let qs = (0..QUADROS_AGUA).map(|q| self.agua(0, q)).collect();
        self.poe("agua_rasa", None, 0, 0, qs, MS_AGUA, None, 1.0);
        self.fecha_linha();
        let lista: &[&str] = if b.masmorra { &["piso", "tapete"] } else { &["terra", "grama", "grama_alta", "arada", "pedra"] };
        for &ter in lista {
            let centros = match ter { "tapete" => 1, "arada" => 3, "grama_alta" | "pedra" | "piso" => 4, _ => VAR_CENTRO };
            for v in 0..centros {
                let s = if ter == "tapete" { self.borda(ter, 15, 0, 0).0 } else { self.textura(ter, v) };
                self.poe(ter, Some(15), 15, v, vec![s], 0, None, PESOS_CENTRO[v]);
            }
            self.fecha_linha();
            let margem = matches!(ter, "terra" | "piso");
            let quadros = |m: u8| if margem && m > 0 { QUADROS_AGUA } else { 1 };
            for (m, v, qs) in self.pecas(bordas(if ter == "tapete" { 1 } else { VAR_BORDA }), |s, m, v| (0..quadros(m)).map(|q| s.borda(ter, m, v, q)).collect::<Vec<_>>()) {
                let (qs, sol): (Vec<_>, Vec<_>) = qs.into_iter().unzip();
                self.poe(ter, Some(m), m, v, qs, MS_AGUA, sol.into_iter().next().filter(|_| margem && m > 0), 1.0);
            }
            self.fecha_linha();
        }
        let alto = if b.masmorra { "parede" } else { "plato" };
        for v in 0..if b.masmorra { 1 } else { VAR_CENTRO } {
            let (s, sol) = self.plato(15, v, 0);
            self.poe(alto, Some(15), 15, v, vec![s], 0, Some(sol).filter(|_| b.masmorra), PESOS_CENTRO[v]);
        }
        self.fecha_linha();
        for (m, v, (s, sol)) in self.pecas(bordas(VAR_FACE), |s, m, v| s.plato(m, v, 0)) {
            self.poe(alto, Some(m), m, v, vec![s], 0, Some(sol).filter(|_| m > 0), 1.0);
        }
        self.fecha_linha();
        // Degrau no contorno: a beira do trecho de baixo encosta na face do de cima.
        let degraus = if b.masmorra { [].as_slice() } else { &[1u8, 5, 2, 10] }.iter().flat_map(|&m| (VAR_FACE..VAR_FACE * 3).map(move |v| (m, v)));
        for (m, v, (s, sol)) in self.pecas(degraus, |s, m, v| s.plato(m, v % VAR_FACE, (s.t * VAR_FACE / (v - v % VAR_FACE)) as i32)) {
            let id = self.poe(alto, Some(m), m, v, vec![s], 0, Some(sol), 1.0);
            self.infos[id as usize].recorte = true;
        }
        self.fecha_linha();
        // Chave da face: meia esquerda + 5 × meia direita.
        let meias = |c: u8| (MEIAS[c as usize % 5], MEIAS[c as usize / 5]);
        let quina = |m: Meia| matches!(m, Meia::PeSobe | Meia::PeDesce);
        let faces = (1..25u8).filter(|&c| !b.masmorra || !quina(meias(c).0) && !quina(meias(c).1)).flat_map(|c| (0..VAR_FACE).map(move |v| (c, v)));
        for (c, v, (s, sol)) in self.pecas(faces, |s, c, v| s.face_tile(meias(c), v)) {
            self.poe("face", None, c, v, vec![s], 0, Some(sol), 1.0);
        }
        self.fecha_linha();
        if !b.masmorra {
            for m in 1..16 {
                let (s, sol) = self.escada(m);
                self.poe("escada", Some(m), m, 0, vec![s], 0, Some(sol), 1.0);
            }
            self.fecha_linha();
        }
        for (k, ter) in ["ponte_lo", "ponte_ns"].into_iter().enumerate() {
            for m in 1..16 {
                for v in 0..2 {
                    let s = self.ponte(m, v, k == 1);
                    self.poe(ter, Some(m), m, v, vec![s], 0, None, 1.0);
                }
            }
            self.fecha_linha();
        }
    }

    pub fn fechar(mut self, palette: Palette) -> Tileset {
        self.fecha_linha();
        let t = self.t;
        let lin = self.celulas.len() / COLUNAS;
        let mut atlas = Sprite::new(COLUNAS * t, lin * t);
        for (i, c) in self.celulas.iter().enumerate() {
            atlas.blit(c, ((i % COLUNAS) * t) as i32, ((i / COLUNAS) * t) as i32);
        }
        Tileset { atlas, palette, tile: t, colunas: COLUNAS, tiles: self.infos }
    }
}

/// Peso de cada variação de centro: a calma domina, as enfeitadas são raras.
pub const PESOS_CENTRO: [f32; VAR_CENTRO] = [1.0, 0.6, 0.4, 0.2, 0.12, 0.08, 0.1, 0.12];

/// Pedaço do tile que a ponte cobre: ali a água de baixo não bloqueia.
pub fn livre_reto(m: u8, t: usize) -> Vec<bool> {
    (0..t * t).map(|i| reta(m, (i % t) as f32 + 0.5, (i / t) as f32 + 0.5, t as f32) > 0.0).collect()
}

/// Pedaço que a escada libera do barranco: ela inteira e a beira do platô logo acima do primeiro degrau.
pub fn livre_escada(m: u8, t: usize) -> Vec<bool> {
    let acima = (t / 8).max(3) as f32;
    (0..t * t).map(|i| [0.0, acima].iter().any(|d| reta(m, (i % t) as f32 + 0.5, (i / t) as f32 + 0.5 + d, t as f32) > 0.0)).collect()
}
