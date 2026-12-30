//! Composição automática: escreve um modelo com intenção (rio, ponte, trilha de borda a borda, peças ligadas por ramal,
//! mata em bolsões) e confere o resultado. O que falhar é consertado aqui, antes de chegar em quem pediu.
mod mata;
mod masmorra;
mod pecas;
mod vila;

use crate::arte::Rng;
use crate::biomas::{self, Bioma, Receita};
use crate::conferir::{refazer, Pronto};
use crate::modelo::{letras, Modelo, Posto, Solo};
use crate::montar;
use crate::nomes;
use crate::objetos::{self, nome_variante, FAMILIAS};
use pf_core::{dither::fbm, Res};
use rayon::prelude::*;
use std::cell::RefCell;
use std::collections::{BinaryHeap, HashMap};

/// O que se pode pedir em `com` e `sem`, e o que cada um faz.
pub const ELEMENTOS: &[(&str, &str)] = &[
    ("rio", "rio de borda a borda"),
    ("ponte", "a trilha cruza o rio por uma ponte com corrimão"),
    ("plato", "platô com barranco e escada, e um achado no alto"),
    ("lago", "lago com junco, vitória-régia e praia"),
    ("praca", "praça de pedra com fonte, estátua ou poço, no caminho da trilha"),
    ("acampamento", "clareira com fogueira, tenda e assentos"),
    ("ruinas", "ruína com arco, pilares e um baú"),
    ("casas", "casa ou cabana com quintal e caminho até a porta"),
    ("horta", "canteiro cercado com portão"),
    ("feira", "barracas com caixotes e barris"),
    ("pomar", "árvores de fruta em fileiras"),
    ("cemiterio", "túmulos cercados, com mausoléu"),
    ("circulo_de_pedras", "menires em roda"),
];
pub const ELEMENTOS_MASMORRA: &[(&str, &str)] = &[
    ("tochas", "tochas acesas nas paredes"),
    ("agua", "poço de água com ponte"),
    ("armadilhas", "placas de espinhos no caminho do tesouro"),
    ("capela", "sala com altar, tapete e bancos"),
    ("biblioteca", "sala de estantes, com mesa de leitura"),
    ("dormitorio", "sala de camas e baús"),
    ("deposito", "sala de barris, caixotes e sacos"),
    ("cela", "cela com grade, correntes e ossada"),
    ("tesouro", "sala do baú, com estátuas e vasos"),
    ("trono", "salão com trono, pilares e estandartes"),
    ("laboratorio", "sala do caldeirão"),
];

/// Em que elemento cada objeto costuma vir, ao ar livre e na masmorra: pedir a fonte é pedir a praça dela.
const MORADA: &[(&str, &str, &str)] = &[
    ("fonte", "praca", ""), ("estatua", "praca", "tesouro"), ("poco", "praca", ""), ("banco", "praca", "capela"), ("lampiao", "praca", ""), ("fogueira", "acampamento", ""), ("tenda", "acampamento", ""),
    ("barraca", "feira", ""), ("barril", "feira", "deposito"), ("caixote", "feira", "deposito"), ("saco", "", "deposito"), ("tumulo", "cemiterio", ""), ("mausoleu", "cemiterio", ""), ("menir", "circulo_de_pedras", ""),
    ("pilar", "ruinas", "trono"), ("arco", "ruinas", ""), ("altar", "ruinas", "capela"), ("bau", "ruinas", "tesouro"), ("casa", "casas", ""), ("cabana", "casas", ""), ("loja", "casas", ""), ("verdura", "horta", ""),
    ("espantalho", "horta", ""), ("macieira", "pomar", ""), ("estante", "", "biblioteca"), ("mesa", "", "biblioteca"), ("cama", "", "dormitorio"), ("grade", "", "cela"), ("correntes", "", "cela"), ("ossada", "", "cela"),
    ("vaso", "", "tesouro"), ("estandarte", "", "trono"), ("caldeirao", "", "laboratorio"), ("tocha", "", "tochas"), ("armadilha", "", "armadilhas"),
];
/// O que nasce sozinho, em touceiras: um pé só não é "com flores".
const NATUREZA: &[&str] = &["carvalho", "cerejeira", "macieira", "betula", "pinheiro", "arvore_seca", "palmeira", "cacto", "arbusto", "capim", "flores", "cogumelo", "samambaia", "junco", "vitoria_regia", "pedra_grande", "pedra_media", "pedra_pequena", "tronco", "toco", "abobora", "cacto_bola"];
pub(crate) const ARVORES: &[&str] = &["carvalho", "cerejeira", "macieira", "betula", "pinheiro", "arvore_seca", "palmeira"];
/// Só fazem sentido presos a outra coisa: ninguém os pede soltos.
const DE_LIGA: &[&str] = &["porta_masmorra", "passagem", "portao", "porteira", "corrimao_lo", "corrimao_ns", "corrimao_oeste", "corrimao_leste", "corrimao_norte"];

/// Um objeto do catálogo pelo nome que a pessoa usou, e o elemento em que ele vem neste tipo de mapa.
pub(crate) fn objeto(n: &str, masmorra: bool) -> Option<(&'static str, Option<&'static str>)> {
    let nomes: Vec<&'static str> = FAMILIAS.iter().map(|f| f.nome).filter(|n| !DE_LIGA.contains(n)).collect();
    let o = nomes::igual(n, &nomes)?;
    Some((o, MORADA.iter().find(|m| m.0 == o).map(|m| if masmorra { m.2 } else { m.1 }).filter(|m| !m.is_empty())))
}
/// "3", "três", "vários": quantos se pede. "Um" não entra: é artigo.
pub(crate) fn numero(p: &str) -> Option<usize> {
    const NOMES: &[(&str, usize)] = &[
        ("dois", 2), ("duas", 2), ("two", 2), ("tres", 3), ("three", 3), ("quatro", 4), ("four", 4), ("cinco", 5), ("five", 5), ("seis", 6), ("six", 6), ("sete", 7), ("oito", 8), ("nove", 9), ("dez", 10),
        ("alguns", 3), ("algumas", 3), ("varios", 3), ("varias", 3), ("several", 3), ("muitos", 6), ("muitas", 6), ("many", 6),
    ];
    NOMES.iter().find(|n| n.0 == p).map(|n| n.1).or_else(|| p.parse().ok().filter(|n| (1..=20).contains(n)))
}
/// "estatua" e "estatua_b" são da família "estatua"; "pilar_quebrado" não é da família "pilar".
pub fn da_familia(nome: &str, familia: &str) -> bool {
    nome == familia || nome.strip_prefix(familia).is_some_and(|r| r.len() == 2 && r.starts_with('_'))
}

/// O objeto atende a quem pediu `pedido`? Loja e cabana também são casa.
pub fn serve_de(nome: &str, pedido: &str) -> bool {
    da_familia(nome, pedido) || pedido == "casa" && (da_familia(nome, "loja") || da_familia(nome, "cabana"))
}

pub fn elementos(masmorra: bool) -> &'static [(&'static str, &'static str)] {
    if masmorra { ELEMENTOS_MASMORRA } else { ELEMENTOS }
}

/// O que uma lista pede: elementos, e objetos pelo nome.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Escolha {
    pub elementos: Vec<&'static str>,
    /// Os que ninguém disse: vieram com um objeto.
    pub vem: Vec<&'static str>,
    pub objetos: Vec<&'static str>,
}

/// Mapa automático: o que entra, e o tamanho.
#[derive(Clone, Debug, Default)]
pub struct Pedido {
    pub bioma: &'static str,
    pub tile: usize,
    pub w: usize,
    pub h: usize,
    pub semente: u32,
    /// Vazia = dia.
    pub hora: String,
    /// Exatamente o que entra (`None` = o sorteio do bioma) e o que fica de fora.
    pub com: Option<Vec<&'static str>>,
    pub sem: Vec<&'static str>,
    /// Elementos que só vieram junto com um objeto pedido ("barris" traz a feira): se o objeto aparece, não fazem falta.
    pub vem: Vec<&'static str>,
    /// Objetos que têm de aparecer (três vezes na lista = três deles), e os que não podem.
    pub quer: Vec<&'static str>,
    pub tira: Vec<&'static str>,
}

/// Lê "rio, ponte, fonte": nome errado vira erro com sugestão.
pub fn lista(t: &str, r: &Receita) -> Res<Escolha> {
    let nomes: Vec<&'static str> = elementos(r.masmorra).iter().map(|e| e.0).collect();
    let (mut v, mut objetos, mut vem) = (vec![], vec![], vec![]);
    for inteiro in t.split([',', ';']).map(str::trim).filter(|n| !n.is_empty()) {
        let (quantos, n) = inteiro.split_once(' ').and_then(|(a, b)| Some((Some(numero(&pf_volume::limpar_nome(a))?), b.trim()))).unwrap_or((None, inteiro));
        let limpo = pf_volume::limpar_nome(n);
        if limpo == "padrao" {
            v.extend(r.padrao.iter().map(|e| e.0));
        } else if matches!(limpo.as_str(), "trilha" | "caminho" | "arvore" | "arvores" | "mata" | "grama" | "sala" | "salas") {
            // Todo mapa já tem: pedir só isso é pedir mais nada.
        } else if let Some((o, mora)) = nomes::igual(n, &nomes).is_none().then(|| objeto(n, r.masmorra)).flatten() {
            objetos.extend(std::iter::repeat_n(o, quantos.unwrap_or(1)));
            vem.extend(mora);
        } else {
            let e = nomes::achar(n, &nomes).ok_or_else(|| format!("elemento desconhecido: '{n}'. {}", nomes::sugestao(n, &nomes)))?;
            v.push(e);
            match (quantos, objeto(n, r.masmorra)) {
                (Some(k), Some((o, _))) => objetos.extend(std::iter::repeat_n(o, k)),
                (Some(k), None) if k > 1 => return Err(format!("'{inteiro}': a quantidade de {e} é do sorteio. Peça só '{e}', ou desenhe os outros no .mapa.json")),
                _ => {}
            }
        }
    }
    let mut unicos: Vec<&'static str> = vec![];
    vem.retain(|n| !v.contains(n));
    v.into_iter().chain(vem.iter().copied()).for_each(|n| if !unicos.contains(&n) { unicos.push(n) });
    Ok(Escolha { elementos: unicos, vem, objetos })
}

/// Compõe, confere e conserta. Uma composição que não fecha dá lugar à próxima subsemente.
pub fn automatico(p: &Pedido) -> Res<Pronto> {
    let r = montar::receita(p.bioma);
    if r.masmorra && (p.w < 9 || p.h < 9) {
        return Err(format!("{}×{} tiles é pouco para uma sala com parede e chão: use pelo menos 9×9 na masmorra", p.w, p.h));
    }
    let (_, b) = biomas::montar(r);
    let medidas = RefCell::new(HashMap::new());
    let mut melhor: Option<(usize, Pronto)> = None;
    let mut pedidos: Vec<(&'static str, usize)> = vec![];
    for n in &p.quer {
        match pedidos.iter_mut().find(|x| x.0 == *n) { Some(x) => x.1 += 1, None => pedidos.push((n, 1)) }
    }
    let quantos_ha = |l: &[Posto], n: &str| l.iter().filter(|q| serve_de(&q.nome, n)).count();
    // Se nenhuma composição fecha, só a trilha e a mata: o que foi pedido vai para o conserto.
    let simples = Pedido { com: Some(vec![]), ..p.clone() };
    for k in 0..14u32 {
        let desistiu = k >= 12;
        if desistiu && melhor.is_some() {
            break;
        }
        let q = if desistiu { &simples } else { p };
        let mut o = Obra::nova(p, r, &b, &medidas, p.semente.wrapping_mul(2654435761).wrapping_add(k * 7919));
        let faltou = if r.masmorra { o.masmorra(q) } else if r.nome == "vila" { o.vila(q) } else { o.ar_livre(q) };
        let Some(mut faltou) = faltou else { continue };
        faltou.retain(|n| !p.vem.contains(&n.as_str()));
        if desistiu {
            faltou.extend(p.com.iter().flatten().map(|n| n.to_string()));
        }
        for (n, quantos) in &pedidos {
            let ha = quantos_ha(&o.objetos, n);
            // Mais de uma casa já saiu com quintal e caminho, no que coube: solta no mato não serve.
            if ha < *quantos && !(*n == "casa" && o.casas.is_some()) {
                o.avulso(n, (*quantos > 1).then_some(quantos - ha));
            }
        }
        let mut m = o.modelo(p);
        m.objetos.retain(|q| !p.tira.iter().any(|n| da_familia(&q.nome, n)));
        for volta in 0..4 {
            // Vai e volta pelo texto: o arquivo gravado refaz exatamente este mapa.
            m = Modelo::ler(&m.texto())?;
            let q = refazer(&m)?;
            let sem_lugar: Vec<(String, usize)> = pedidos.iter().map(|(n, k)| (n.to_string(), k.saturating_sub(quantos_ha(&m.objetos, n)))).filter(|x| x.1 > 0).collect();
            let nota = q.defeitos.len() * 10 + faltou.len() + sem_lugar.iter().map(|x| x.1).sum::<usize>();
            let consertos: Vec<(usize, Option<(f32, f32)>)> = q.defeitos.iter().filter_map(|d| d.mexer).collect();
            if melhor.as_ref().is_none_or(|x| nota < x.0) {
                melhor = Some((nota, Pronto { elementos: o.entrou.clone(), faltou: faltou.clone(), sem_lugar, ..q }));
            }
            if consertos.is_empty() || volta == 3 {
                break;
            }
            // Cada objeto uma vez; tirar por último, do fim para o começo, para não mudar os índices.
            let mut tirar = vec![];
            for (i, para) in consertos {
                match para {
                    Some((x, y)) => (m.objetos[i].x, m.objetos[i].y) = (x, y),
                    None => tirar.push(i),
                }
            }
            tirar.sort_unstable();
            tirar.dedup();
            tirar.iter().rev().for_each(|&i| { m.objetos.remove(i); });
        }
        // Do sorteio, o que não coube em quatro composições não cabe: vale a melhor delas.
        if melhor.as_ref().is_some_and(|q| q.0 == 0 || p.com.is_none() && k > 2 && q.0 < 10) {
            break;
        }
    }
    if let (Some(q), None) = (&mut melhor, &p.com) {
        q.1.faltou.clear();
    }
    melhor.map(|q| q.1).ok_or_else(|| format!("não consegui compor '{}' em {}×{} tiles: aumente largura e altura, peça menos coisas em 'com' ou troque a semente", p.bioma, p.w, p.h))
}

/// Tamanho de um objeto em tiles, medido do pé (pivô).
#[derive(Clone, Copy, Default)]
struct Medida {
    esq: f32,
    dir: f32,
    alto: f32,
    baixo: f32,
    /// Caixa sólida em volta do pé; sem ela, uma folga pequena.
    base: Option<[f32; 4]>,
}

impl Medida {
    fn junta(self, o: Medida) -> Medida {
        let base = match (self.base, o.base) {
            (Some(a), Some(b)) => Some([a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]),
            (a, b) => a.or(b),
        };
        Medida { esq: self.esq.max(o.esq), dir: self.dir.max(o.dir), alto: self.alto.max(o.alto), baixo: self.baixo.max(o.baixo), base }
    }
}

/// O mapa enquanto é composto.
struct Obra<'a> {
    r: &'static Receita,
    b: &'a Bioma,
    tile: usize,
    w: i32,
    h: i32,
    sd: u32,
    g: Rng,
    solo: Vec<Solo>,
    /// Terreno de uma peça, da ponte ou da escada: nada automático nasce ali.
    peca: Vec<bool>,
    /// O que nenhuma copa pode tapar.
    visto: Vec<bool>,
    objetos: Vec<Posto>,
    pontos: Vec<Posto>,
    bases: Vec<[f32; 4]>,
    centros: Vec<(f32, f32)>,
    /// Começo do caminho de cada peça até a trilha: (coluna, linha, largura).
    ramais: Vec<(i32, i32, i32)>,
    entrou: Vec<String>,
    /// Quantas casas foram pedidas, quando o número foi dito.
    casas: Option<usize>,
    medidas: &'a RefCell<HashMap<String, Medida>>,
}

impl<'a> Obra<'a> {
    fn nova(p: &Pedido, r: &'static Receita, b: &'a Bioma, medidas: &'a RefCell<HashMap<String, Medida>>, sd: u32) -> Self {
        let n = p.w * p.h;
        let chao = if r.masmorra { Solo::Parede } else { Solo::Grama };
        let o = Obra {
            r, b, tile: p.tile, w: p.w as i32, h: p.h as i32, sd, g: Rng::novo(sd), solo: vec![chao; n], peca: vec![false; n], visto: vec![false; n],
            objetos: vec![], pontos: vec![], bases: vec![], centros: vec![], ramais: vec![], entrou: vec![], medidas,
            casas: Some(p.quer.iter().filter(|n| **n == "casa").count()).filter(|n| *n > 1),
        };
        if medidas.borrow().is_empty() {
            // As árvores são as artes mais lentas: mede todas de uma vez, em paralelo.
            let nomes: Vec<String> = FAMILIAS.iter().filter(|f| r.arvores.iter().chain(r.sub).any(|a| a.0 == f.nome)).flat_map(|f| (0..f.variantes).map(|v| nome_variante(f, v))).collect();
            let v: Vec<Medida> = nomes.par_iter().map(|n| medir(b, p.tile, n)).collect();
            medidas.borrow_mut().extend(nomes.into_iter().zip(v));
        }
        o
    }

    fn i(&self, x: i32, y: i32) -> usize {
        (y * self.w + x) as usize
    }
    fn dentro(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }
    /// Fora do mapa o terreno continua o da borda.
    fn em(&self, x: i32, y: i32) -> Solo {
        self.solo[self.i(x.clamp(0, self.w - 1), y.clamp(0, self.h - 1))]
    }
    fn pinta(&mut self, x: i32, y: i32, s: Solo) {
        if self.dentro(x, y) {
            let i = self.i(x, y);
            self.solo[i] = s;
        }
    }
    fn reserva(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, visto: bool) {
        for y in y0.max(0)..=y1.min(self.h - 1) {
            for x in x0.max(0)..=x1.min(self.w - 1) {
                let i = self.i(x, y);
                self.peca[i] = true;
                self.visto[i] |= visto;
            }
        }
    }
    fn ruido(&self, x: f32, y: f32, f: f32, sal: u32) -> f32 {
        fbm(x * f, y * f, 3, self.sd ^ sal)
    }

    fn medida(&self, nome: &str) -> Medida {
        if let Some(m) = self.medidas.borrow().get(nome) {
            return *m;
        }
        // Família: a medida que serve a qualquer variante.
        let m = match FAMILIAS.iter().find(|f| f.nome == nome && f.variantes > 1) {
            Some(f) => (0..f.variantes).map(|v| self.medida(&nome_variante(f, v))).fold(Medida::default(), Medida::junta),
            None => medir(self.b, self.tile, nome),
        };
        self.medidas.borrow_mut().insert(nome.into(), m);
        m
    }

    /// Escolhe a variante mais longe das iguais, medindo em tamanhos da própria arte: pinheiro alto se repete de longe.
    fn variante(&self, nome: &str, x: f32, y: f32) -> String {
        montar::variante(nome, x, y, self.sd, |n| {
            let m = self.medida(n);
            let (l, a) = ((m.esq + m.dir) * 0.25, m.alto * 0.17);
            self.objetos.iter().filter(|o| o.nome == n).map(|o| ((o.x - x) / l).abs().max(((o.y - y) / a).abs())).fold(9.0, f32::min)
        })
    }

    /// Objeto pedido que nenhuma peça trouxe: onde couber, primeiro à beira do caminho.
    fn avulso(&mut self, n: &'static str, quantos: Option<usize>) {
        let quantos = quantos.unwrap_or(if NATUREZA.contains(&n) { 4 } else { 1 });
        let molhado = matches!(n, "junco" | "vitoria_regia");
        // Árvore cortada pela borda é mato que continua; casa cortada é erro.
        let m = self.medida(n);
        let inteiro = |x: f32, y: f32, w: i32| NATUREZA.contains(&n) || y >= m.alto && x >= m.esq && x + m.dir <= w as f32;
        let mut postos = 0;
        for volta in 0..2 {
            for _ in 0..600 {
                if postos == quantos {
                    return;
                }
                let (x, y) = (self.g.r(1.5, self.w as f32 - 1.5), self.g.r(2.0, self.h as f32 - 1.0));
                if !inteiro(x, y, self.w) {
                    continue;
                }
                let (c, l) = (x.round() as i32, y.round() as i32);
                let perto = || (-3..=3).any(|j| (-3..=3).any(|i| matches!(self.em(c + i, l + j), Solo::Trilha | Solo::Pedra | Solo::Piso)));
                if volta == 0 && !molhado && !perto() {
                    continue;
                }
                if self.r.masmorra {
                    postos += self.movel(n, x, y) as usize;
                } else if self.cabe(n, x, y, 0.3, &|s| if molhado { s == Solo::Agua } else { matches!(s, Solo::Grama | Solo::Mato | Solo::Terra) }) {
                    self.poe(n, x, y);
                    postos += 1;
                }
            }
        }
    }

    /// Põe sem perguntar: é a peça que sabe o lugar.
    fn poe(&mut self, nome: &str, x: f32, y: f32) {
        let (x, y) = ((x * 8.0).round() / 8.0, (y * 8.0).round() / 8.0);
        let nome = self.variante(nome, x, y);
        if let Some(b) = self.medida(&nome).base {
            self.bases.push([x + b[0], y + b[1], x + b[2], y + b[3]]);
        }
        self.objetos.push(Posto { nome, x, y });
    }
    /// Lugar com nome. O segundo baú é `bau_2`: no jogo, cada ponto se acha pelo nome.
    fn ponto(&mut self, nome: &str, x: f32, y: f32) {
        let usado = |n: &str| self.pontos.iter().any(|p| p.nome == n);
        let nome = if usado(nome) { (2..).map(|k| format!("{nome}_{k}")).find(|n| !usado(n)).unwrap() } else { nome.into() };
        self.pontos.push(Posto { nome, x, y });
    }

    /// A base cabe no chão permitido, sem encostar em outra, e a copa não tapa nada importante?
    fn cabe(&self, nome: &str, x: f32, y: f32, folga: f32, chao: &dyn Fn(Solo) -> bool) -> bool {
        let m = self.medida(nome);
        let b = m.base.unwrap_or([-0.25, -0.2, 0.25, 0.1]);
        let (x0, y0, x1, y1) = (x + b[0] - folga, y + b[1] - folga, x + b[2] + folga, y + b[3] + folga);
        if x < 0.2 || y < 0.6 || x > self.w as f32 - 0.2 || y > self.h as f32 - 0.1 {
            return false;
        }
        for l in y0.round() as i32..=y1.round() as i32 {
            for c in x0.round() as i32..=x1.round() as i32 {
                // O alto do platô é terreno de peça, mas ganha mata também.
                let s = self.em(c, l);
                if !chao(s) || s != Solo::Plato && self.dentro(c, l) && self.peca[self.i(c, l)] {
                    return false;
                }
            }
        }
        if self.bases.iter().any(|q| q[0] < x1 && q[2] > x0 && q[1] < y1 && q[3] > y0) {
            return false;
        }
        !self.tapa(&m, x, y)
    }

    /// A arte posta ali cobre alguma letra que tem de ficar à vista, ou mais que uma beirada da trilha?
    fn tapa(&self, m: &Medida, x: f32, y: f32) -> bool {
        let (x0, x1, y0, y1) = (x - m.esq + 0.3, x + m.dir - 0.3, y - m.alto + 0.25, y + m.baixo - 0.1);
        let mut via = 0;
        (y0.ceil() as i32..=y1.floor() as i32).any(|l| {
            (x0.ceil() as i32..=x1.floor() as i32).any(|c| {
                via += (self.dentro(c, l) && self.em(c, l) == Solo::Trilha) as i32;
                via > 2 || self.dentro(c, l) && self.visto[self.i(c, l)]
            })
        })
    }

    /// Lugar livre de `w`×`h` letras: longe das outras peças, com um pouco de acaso. `gosto` puxa para onde a peça fica bem.
    fn lugar(&mut self, w: i32, h: i32, gosto: &dyn Fn(f32, f32) -> f32) -> Option<(i32, i32)> {
        let sal = (self.g.f() * 1e6) as u32;
        let n = (self.w + 1) as usize;
        // Soma prefixada das letras ocupadas, para testar cada retângulo de uma vez.
        let mut s = vec![0u32; n * (self.h + 1) as usize];
        for y in 0..self.h {
            for x in 0..self.w {
                let i = self.i(x, y);
                let ruim = self.peca[i] || !matches!(self.solo[i], Solo::Grama | Solo::Mato);
                let k = (y as usize + 1) * n + x as usize + 1;
                s[k] = ruim as u32 + s[k - 1] + s[k - n] - s[k - n - 1];
            }
        }
        let mut melhor: Option<(f32, (i32, i32))> = None;
        for y in 1..self.h - h {
            for x in 1..self.w - w {
                let at = |a: i32, b: i32| s[b as usize * n + a as usize];
                let (x1, y1) = (x + w, y + h);
                if at(x1 + 1, y1 + 1) + at(x - 1, y - 1) > at(x - 1, y1 + 1) + at(x1 + 1, y - 1) {
                    continue;
                }
                let (cx, cy) = (x as f32 + w as f32 / 2.0, y as f32 + h as f32 / 2.0);
                let perto = self.centros.iter().map(|c| (c.0 - cx).hypot((c.1 - cy) * 1.2)).fold(18.0, f32::min);
                let nota = perto + gosto(cx, cy) + self.ruido(cx, cy, 0.3, sal) * 9.0;
                if melhor.is_none_or(|m| nota > m.0) {
                    melhor = Some((nota, (x, y)));
                }
            }
        }
        let p = melhor?.1;
        self.centros.push((p.0 as f32 + w as f32 / 2.0, p.1 as f32 + h as f32 / 2.0));
        Some(p)
    }

    /// Caminho mais natural (não o mais curto) de blocos `l`×`l` até onde `chegou` disser. Prefere trilha já aberta.
    fn rota(&self, de: (i32, i32), l: i32, chegou: &dyn Fn(i32, i32) -> bool) -> Option<Vec<(i32, i32)>> {
        let aberto = |x: i32, y: i32| {
            (0..l * l).all(|k| {
                let (c, r) = (x + k % l, y + k / l);
                self.dentro(c, r) && (matches!(self.em(c, r), Solo::Trilha | Solo::Ponte) || !self.peca[self.i(c, r)] && matches!(self.em(c, r), Solo::Grama | Solo::Mato | Solo::Terra))
            })
        };
        let custo = |x: i32, y: i32| {
            if self.em(x, y) == Solo::Trilha {
                return 25.0;
            }
            let beira = x.min(y).min(self.w - 1 - x).min(self.h - 1 - y);
            // Encostar em peça ou em água aperta o caminho.
            let aperto = [(-1, 0), (l, 0), (0, -1), (0, l)].iter().filter(|d| { let (c, r) = (x + d.0, y + d.1); self.dentro(c, r) && (self.peca[self.i(c, r)] || self.em(c, r) == Solo::Agua) }).count();
            100.0 + self.ruido(x as f32, y as f32, 0.17, 0x7717) * 420.0 + if beira < 2 { 260.0 } else { 0.0 } + aperto as f32 * 60.0
        };
        let ini = self.i(de.0, de.1);
        let mut dist = vec![(u32::MAX, usize::MAX); self.solo.len()];
        dist[ini] = (0, ini);
        let mut fila = BinaryHeap::from([std::cmp::Reverse((0u32, ini))]);
        while let Some(std::cmp::Reverse((d, i))) = fila.pop() {
            let (x, y) = (i as i32 % self.w, i as i32 / self.w);
            if d > dist[i].0 {
                continue;
            }
            if chegou(x, y) {
                let mut v = vec![(x, y)];
                let mut k = i;
                while dist[k].1 != k {
                    k = dist[k].1;
                    v.push((k as i32 % self.w, k as i32 / self.w));
                }
                v.reverse();
                return Some(v);
            }
            for dy in -1..=1 {
                for dx in -1..=1 {
                    // De um tile só, a diagonal cortaria o caminho.
                    if (dx, dy) == (0, 0) || l == 1 && dx * dy != 0 || !self.dentro(x + dx, y + dy) || !aberto(x + dx, y + dy) {
                        continue;
                    }
                    let c = d + (custo(x + dx, y + dy) * if dx * dy != 0 { 1.42 } else { 1.0 }) as u32;
                    let j = self.i(x + dx, y + dy);
                    if c < dist[j].0 {
                        dist[j] = (c, i);
                        fila.push(std::cmp::Reverse((c, j)));
                    }
                }
            }
        }
        None
    }

    fn abre(&mut self, v: &[(i32, i32)], l: i32) {
        for &(x, y) in v {
            for k in 0..l * l {
                let (c, r) = (x + k % l, y + k / l);
                if matches!(self.em(c, r), Solo::Grama | Solo::Mato | Solo::Terra) {
                    self.pinta(c, r, Solo::Trilha);
                }
            }
        }
    }

    /// Trilha, ponte e praça que já se alcançam da entrada.
    fn rede(&self) -> Vec<bool> {
        let mut v = vec![false; self.solo.len()];
        let mut pilha: Vec<(i32, i32)> = self.pontos.iter().filter(|p| p.nome == "entrada").map(|p| (p.x.round() as i32, p.y.round() as i32)).collect();
        while let Some((x, y)) = pilha.pop() {
            if self.dentro(x, y) && !v[self.i(x, y)] && matches!(self.em(x, y), Solo::Trilha | Solo::Ponte | Solo::Pedra) {
                let i = self.i(x, y);
                v[i] = true;
                pilha.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
            }
        }
        v
    }

    /// Liga cada peça à rede de trilhas pelo caminho mais natural. Falso = alguma ficou isolada.
    fn ligar(&mut self) -> bool {
        for (x, y, l) in std::mem::take(&mut self.ramais) {
            let rede = self.rede();
            let encosta = |a: i32, b: i32| (0..l).any(|k| [(a - 1, b + k), (a + l, b + k), (a + k, b - 1), (a + k, b + l)].iter().any(|q| self.dentro(q.0, q.1) && rede[self.i(q.0, q.1)] && self.em(q.0, q.1) != Solo::Ponte));
            let Some(v) = self.rota((x, y), l, &encosta) else { return false };
            self.abre(&v, l);
        }
        self.apara();
        true
    }

    /// Tira o que não chega a ser forma: tufo de grama ilhado entre a trilha e a água, e ponta de terra de uma letra só.
    fn apara(&mut self) {
        for _ in 0..2 {
            for i in 0..self.solo.len() {
                let (x, y) = (i as i32 % self.w, i as i32 / self.w);
                let viz = |f: &dyn Fn(Solo) -> bool| [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter(|d| f(self.em(x + d.0, y + d.1))).count();
                let via = viz(&|s| matches!(s, Solo::Trilha | Solo::Terra | Solo::Ponte));
                match self.solo[i] {
                    Solo::Grama if via >= 3 || via > 0 && viz(&|s| s == Solo::Agua) + via == 4 => self.solo[i] = Solo::Trilha,
                    Solo::Trilha | Solo::Terra if !self.peca[i] && viz(&|s| !matches!(s, Solo::Grama | Solo::Mato | Solo::Barranco)) <= 1 => self.solo[i] = Solo::Grama,
                    _ => {}
                }
            }
        }
    }

    /// O modelo em texto: letras só dos terrenos usados.
    fn modelo(&self, p: &Pedido) -> Modelo {
        let l = letras(self.r.masmorra);
        let letra = |s: Solo| l.iter().find(|x| x.2 == s).map_or('.', |x| x.0);
        let usada = |c: char| self.solo.iter().any(|&s| letra(s) == c);
        Modelo {
            bioma: p.bioma.into(),
            tile: p.tile,
            semente: p.semente,
            hora: p.hora.clone(),
            legenda: l.iter().filter(|x| usada(x.0)).map(|x| (x.0.to_string(), x.1.to_string())).collect(),
            desenho: self.solo.chunks(p.w).map(|q| q.iter().map(|&s| letra(s)).collect()).collect(),
            objetos: self.objetos.clone(),
            pontos: self.pontos.clone(),
        }
    }
}

fn medir(b: &Bioma, tile: usize, nome: &str) -> Medida {
    let Some(a) = objetos::desenhar(b, tile, nome) else { return Medida::default() };
    let t = tile as f32;
    let (px, py) = (a.pivo.0 as f32 / t, a.pivo.1 as f32 / t);
    let (w, h) = (a.quadros[0].w as f32 / t, a.quadros[0].h as f32 / t);
    let base = a.base.iter().copied().reduce(|p, q| p.union(&q)).map(|r| [r.x0 as f32 / t - px, r.y0 as f32 / t - py, r.x1 as f32 / t - px, r.y1 as f32 / t - py]);
    Medida { esq: px, dir: w - px, alto: py, baixo: h - py, base }
}
