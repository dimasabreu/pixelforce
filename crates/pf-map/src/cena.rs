//! Paisagens laterais em camadas de parallax. Cada tema desenha todas as camadas em
//! função da fase (0..1); como todo movimento é cíclico em `fase`, o loop fecha sozinho.
use crate::arte::*;
use crate::cores::{compactar, montar, Cores, Hora};
use crate::marcos::{self, coluna};
use pf_core::{dither::{hash, noise}, Anim, Frame, Palette, Res, Sprite};
use rayon::prelude::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Debug)]
pub struct CenaOpt {
    pub w: usize,
    pub h: usize,
    pub seed: u32,
    pub tema: String,
    /// amanhecer | dia | entardecer | noite
    pub hora: String,
    pub quadros: usize,
    /// Construção em destaque (`marcos::MARCOS`); vazio = a do tema.
    pub marco: String,
    /// Árvore do primeiro plano (`ARVORES`); vazio = a do tema.
    pub arvore: String,
    /// Peças do tema que ficam de fora (`pecas`).
    pub sem: Vec<String>,
    /// Altura, em px, do chão firme e em nível na base da tela, por onde se anda; 0 = só a paisagem. A vista encolhe
    /// para caber inteira em cima dele.
    pub chao: usize,
}
impl Default for CenaOpt {
    fn default() -> Self {
        CenaOpt { w: 384, h: 216, seed: 7, tema: "montanha".into(), hora: "entardecer".into(), quadros: 8, marco: String::new(), arvore: String::new(), sem: vec![], chao: 0 }
    }
}

#[derive(Clone, Debug)]
pub struct CamadaCena {
    pub nome: String,
    /// 0 = parada no infinito, 1 = anda com a câmera.
    pub parallax: f32,
    /// Um quadro se a camada não se mexe; senão, os mesmos quadros da composição. Emenda na horizontal.
    pub quadros: Vec<Sprite>,
}

pub struct Cena {
    pub palette: Palette,
    /// Do fundo para a frente.
    pub camadas: Vec<CamadaCena>,
    pub marco: String,
    pub arvore: String,
    /// Linha em que os pés pisam, quando há chão firme.
    pub pisa: Option<i32>,
    /// Composição animada (água, folhas, pétalas, nuvens) em loop.
    pub anim: Anim,
}

/// Da beira do chão firme à linha em que os pés pisam.
pub const PISADA: usize = 9;
pub(crate) const CHAO_MINIMO: usize = 20;

type Pilha = Vec<(&'static str, f32, Faixa)>;
type Tema = (&'static str, &'static str, fn(&Ctx, f32) -> Pilha);

const TEMAS: &[Tema] = &[
    ("montanha", "lago entre montanhas nevadas, com um marco no penhasco e uma árvore em primeiro plano", montanha),
    ("floresta", "clareira com riacho, fileiras de pinheiros na bruma e troncos em moldura", floresta),
    ("costa", "mar com agulhas de rocha, promontório e palmeiras na praia", costa),
    ("deserto", "dunas, mesas de rocha e cactos", deserto),
    ("ruinas", "templo quebrado coberto de hera, aqueduto e serra ao fundo", ruinas),
];

/// Árvores do primeiro plano de `montanha` e `ruinas`.
pub const ARVORES: &[(&str, &str)] = &[
    ("cerejeira", "cerejeira em flor"),
    ("carvalho", "a mesma árvore com folhas verdes"),
    ("pinheiro", "pinheiros altos e escuros"),
    ("seca", "galhos sem folhas"),
    ("nenhuma", "sem árvore na frente"),
];

/// (nome, descrição) dos temas.
pub fn temas() -> Vec<(&'static str, &'static str)> {
    TEMAS.iter().map(|t| (t.0, t.1)).collect()
}

/// O que `sem` tira de cada tema. O marco e a árvore têm o seu próprio campo.
pub fn pecas(tema: &str) -> &'static [&'static str] {
    match tema {
        "montanha" => &["astro", "nuvens", "passaros", "agulha", "arbustos", "petalas"],
        "floresta" => &["astro", "nuvens", "passaros", "riacho", "cogumelos", "troncos", "petalas"],
        "costa" => &["astro", "nuvens", "passaros", "ilhas", "agulhas", "palmeiras", "casa"],
        "deserto" => &["astro", "nuvens", "passaros", "mesas", "cactos", "pedras", "petalas"],
        "ruinas" => &["astro", "nuvens", "passaros", "aqueduto", "coluna", "petalas"],
        _ => &[],
    }
}

/// Marco e árvore que o tema tem quando ninguém pede outro.
pub fn padrao(tema: &str) -> (&'static str, &'static str) {
    match tema {
        "montanha" => ("castelo", "pinheiro"),
        "costa" => ("farol", "nenhuma"),
        "ruinas" => ("templo", "cerejeira"),
        _ => ("nenhum", "nenhuma"),
    }
}

pub fn paisagem(o: &CenaOpt) -> Res<Cena> {
    let tema = TEMAS.iter().find(|t| t.0 == o.tema).ok_or_else(|| {
        format!("tema desconhecido: '{}' (use {})", o.tema, TEMAS.iter().map(|t| t.0).collect::<Vec<_>>().join(", "))
    })?;
    let hora = Hora::ler(&o.hora)?;
    if !(160..=1280).contains(&o.w) || !(96..=720).contains(&o.h) || !(1..=64).contains(&o.quadros) {
        return Err("tamanho deve ficar entre 160x96 e 1280x720, com 1 a 64 quadros".into());
    }
    if o.chao > 0 && !(CHAO_MINIMO..=o.h / 2).contains(&o.chao) {
        return Err(format!("chao: a altura do chão firme vai de {CHAO_MINIMO} a {} px (metade da tela); 0 tira", o.h / 2));
    }
    let dito = |pedido: &str, padrao: &'static str, l: &[(&'static str, &'static str)], que: &str| -> Res<&'static str> {
        if pedido.is_empty() {
            return Ok(padrao);
        }
        l.iter().find(|x| x.0 == pedido).map(|x| x.0).ok_or_else(|| format!("{que} desconhecido: '{pedido}' (use {})", l.iter().map(|x| x.0).collect::<Vec<_>>().join(", ")))
    };
    let (m, a) = padrao(tema.0);
    let marco = dito(&o.marco, m, marcos::MARCOS, "marco")?;
    let arvore = dito(&o.arvore, a, ARVORES, "tipo de árvore")?;
    if !matches!(tema.0, "montanha" | "ruinas") && arvore != "nenhuma" {
        return Err(format!("{} não tem árvore para trocar (só montanha e ruinas); o que dá para tirar com sem: {}", tema.0, pecas(tema.0).join(", ")));
    }
    if let Some(x) = o.sem.iter().find(|x| !pecas(tema.0).contains(&x.as_str())) {
        return Err(format!("sem: {} não tem '{x}'; dá para tirar {} (e marco nenhum{})", tema.0, pecas(tema.0).join(", "), if a == "nenhuma" { "" } else { ", arvore nenhuma" }));
    }
    let (mut palette, cores) = montar(hora);
    // O chão firme passa por cima da última faixa da vista.
    let vista = if o.chao == 0 { o.h } else { o.h + 3 - o.chao };
    let cx = Ctx { w: o.w, h: vista, fx: o.w as f32 / 384.0, fy: vista as f32 / 216.0, seed: o.seed, hora, c: cores, l: (0..palette.colors.len()).map(|i| palette.luma(i as u8)).collect(), marco, arvore, sem: o.sem.clone() };
    let mut quadros: Vec<Pilha> = (0..o.quadros).into_par_iter().map(|q| (tema.2)(&cx, q as f32 / o.quadros as f32)).collect();
    if o.chao > 0 {
        let chao = piso(&cx, tema.0, o.h, o.chao);
        for p in &mut quadros {
            p.iter_mut().for_each(|c| c.2.cresce(o.h));
            p.push(("chao", 1.0, chao.clone()));
        }
    }
    let mut comps: Vec<Sprite> = quadros.iter().map(|p| compor(o.w, o.h, p).tira()).collect();
    let mut camadas: Vec<CamadaCena> = quadros[0].iter().map(|(n, p, _)| CamadaCena { nome: n.to_string(), parallax: *p, quadros: vec![] }).collect();
    for p in quadros {
        for (k, (_, _, s)) in camadas.iter_mut().zip(p) {
            k.quadros.push(s.tira());
        }
    }
    // Camada que ficou vazia (peças tiradas) não vira arquivo; a parada guarda um quadro só.
    camadas.retain(|k| k.quadros.iter().any(|s| s.count_opaque() > 0));
    for k in &mut camadas {
        if k.quadros.windows(2).all(|q| q[0].px == q[1].px) {
            k.quadros.truncate(1);
        }
    }
    let mut refs: Vec<&mut Sprite> = comps.iter_mut().chain(camadas.iter_mut().flat_map(|c| c.quadros.iter_mut())).collect();
    compactar(&mut palette, &mut refs);
    let anim = Anim {
        name: format!("{}_{}", o.tema, o.hora),
        frames: comps.into_iter().map(|sprite| Frame { sprite, ms: 130 }).collect(),
        looped: true,
        events: vec![],
        pivot: (o.w as i32 / 2, o.h as i32 - 1),
        speed_px_s: 0.0,
        source: "procedural pf-map".into(),
    };
    Ok(Cena { palette, camadas, marco: marco.into(), arvore: arvore.into(), pisa: (o.chao > 0).then_some((o.h - o.chao + PISADA) as i32), anim })
}

/// A semente que guarda a composição de referência; as outras mudam o lugar de tudo.
const REFERENCIA: u32 = 7;

pub struct Ctx {
    w: usize,
    h: usize,
    /// Escala das posições em relação à tela base de 384×216.
    pub fx: f32,
    pub fy: f32,
    seed: u32,
    pub hora: Hora,
    pub c: Cores,
    /// Luminosidade Oklab por índice.
    l: Vec<f32>,
    pub marco: &'static str,
    arvore: &'static str,
    sem: Vec<String>,
}
impl Ctx {
    fn luma(&self, i: u8) -> f32 {
        self.l.get(i as usize).copied().unwrap_or(0.0)
    }
    fn novo(&self) -> Faixa {
        Faixa::nova(self.w, self.h)
    }
    fn tem(&self, peca: &str) -> bool {
        !self.sem.iter().any(|x| x == peca)
    }
    /// Sorteio da semente entre `a` e `b`; a composição de referência fica com `fixo`.
    fn entre(&self, k: i32, fixo: f32, a: f32, b: f32) -> f32 {
        if self.seed == REFERENCIA { fixo } else { a + (b - a) * hash(k, 4242, self.seed) }
    }
    /// Quanto a camada anda, em px de tela, para o que está em `x` cair entre `a` e `b` (posições na tela de 384).
    fn leva(&self, k: i32, x: f32, a: f32, b: f32) -> i32 {
        ((self.entre(k, x, a, b) - x) * self.fx).round() as i32
    }
    /// Astro perto de (x, y) da composição de referência.
    fn astro(&self, x: f32, y: f32) -> (f32, f32) {
        self.p(self.entre(90, x, 40.0, 344.0), y + self.entre(91, 0.0, -8.0, 12.0))
    }
    /// Cores da copa, do escuro ao brilho, conforme a árvore.
    fn copa(&self) -> Vec<u8> {
        let v = &self.c.verde;
        if self.arvore == "cerejeira" { self.c.flor.clone() } else { vec![v[0], v[0], v[1], v[2], v[3], v[4]] }
    }
    fn p(&self, x: f32, y: f32) -> (f32, f32) {
        (x * self.fx, y * self.fy)
    }
}

fn compor(w: usize, h: usize, p: &Pilha) -> Faixa {
    let mut s = Faixa::nova(w, h);
    for (_, _, c) in p {
        por_cima(&mut s, c);
    }
    s
}

fn por_cima(s: &mut Faixa, c: &Faixa) {
    for (i, &v) in c.px.iter().enumerate().filter(|x| *x.1 != 0) {
        s.set((i % c.w) as i32, (i / c.w) as i32, v);
    }
}

/// Seno cíclico do loop.
fn onda(fase: f32, desvio: f32) -> f32 {
    ((fase + desvio) * TAU).sin()
}

// ---------------------------------------------------------------- céu

/// Céu em faixas com xadrez nas transições e astro com halo em anéis.
fn ceu(cx: &Ctx, horiz: f32, astro: (f32, f32, f32), fase: f32) -> Faixa {
    let mut s = cx.novo();
    let c = &cx.c.ceu;
    let n = c.len() as f32 - 1.0;
    let (ax, ay, ar) = astro;
    let (tem, meia) = (cx.tem("astro"), cx.w as f32 * 0.5);
    for y in 0..cx.h as i32 {
        for x in 0..cx.w as i32 {
            let (xf, yf) = (x as f32, y as f32);
            let ond = zz_volta(xf, 5.0, cx.w, cx.seed) * 1.4 + zz_volta(xf, 37.0, cx.w, cx.seed ^ 3) * 4.0;
            let t = ((yf + ond) / horiz * n + 0.1).clamp(0.0, n);
            let xad = (x + y).rem_euclid(2) == 0;
            let faixa = |t: f32, m: f32| -> i32 {
                let (i, f) = (t.floor(), t.fract());
                let k = if f < 0.5 - m { 0 } else if f > 0.5 + m { 1 } else { xad as i32 };
                i as i32 + k
            };
            let mut v = tom(c, faixa(t, 0.24));
            // Halo: anéis que só aparecem onde clareiam o céu.
            let (dx, dy) = ((xf + 0.5 - ax + meia).rem_euclid(cx.w as f32) - meia, (yf + 0.5 - ay) * 0.92);
            let ang = dy.atan2(dx);
            // O disco é liso; só os anéis em volta têm a borda irregular.
            let d = (dx * dx + dy * dy).sqrt() / ar;
            let d = if d <= 1.0 { d } else { (d + zz(ang * 5.0 + 20.0, cx.seed ^ 8) * 0.10).max(1.01) };
            if !tem {
            } else if d <= 1.0 {
                v = tom(&cx.c.halo, 2);
            } else if d < 1.55 {
                v = tom(&cx.c.halo, 1);
            } else if d < 1.95 {
                v = tom(&cx.c.halo, if xad { 1 } else { 0 });
            } else if d < 2.6 {
                v = tom(&cx.c.halo, 0);
            } else if d < 5.2 {
                // Fora do disco, o halo é o próprio céu alguns tons adiante na faixa.
                let teto = if cx.hora == Hora::Entardecer { 3.0 } else { n - 0.6 };
                let alvo = (teto + 0.3 - (d - 2.6) * 0.9).min(teto).max(t);
                v = tom(c, faixa(alvo, 0.24));
            }
            s.set(x, y, v);
        }
    }
    if cx.hora == Hora::Noite {
        // Lua cheia com as manchas juntas de um lado só: espalhadas, viram um rosto.
        if tem {
            for (dx, dy, r) in [(0.36, 0.26, 0.24), (0.06, 0.56, 0.15), (0.58, -0.14, 0.12)] {
                elipse(&mut s, ax + dx * ar, ay + dy * ar, r * ar, r * ar * 0.8, tom(&cx.c.halo, 1));
            }
        }
        let mut g = Rng::novo(cx.seed ^ 0xE57);
        for _ in 0..(cx.w * cx.h / 900) {
            let (x, y) = (g.r(0.0, cx.w as f32), g.r(0.0, horiz * 0.8));
            let (d, tipo) = (((x - ax).powi(2) + (y - ay).powi(2)).sqrt(), g.f());
            if tem && d < ar * 4.5 {
                continue;
            }
            let (x, y) = (x as i32, y as i32);
            let forte = onda(fase, g.f()) > -0.3;
            if tipo > 0.9 {
                s.set(x, y, tom(&cx.c.halo, 2));
                if forte {
                    for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        s.set(x + a, y + b, tom(&cx.c.halo, 1));
                    }
                }
            } else if forte || tipo > 0.5 {
                s.set(x, y, tom(&cx.c.halo, if tipo > 0.55 { 1 } else { 0 }));
            }
        }
    }
    s
}

/// Nuvem baixa e comprida: bolotas sobre base reta, que "fervem" 1 px em círculo.
fn nuvem(s: &mut Faixa, seed: u32, x: f32, y: f32, larg: f32, alt: f32, c: [u8; 3], fase: f32) {
    let mut g = Rng::novo(seed);
    let n = (larg / (alt * 0.55)).max(4.0) as i32;
    let bols: Vec<(f32, f32, f32)> = (0..n)
        .map(|i| {
            let u = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let r = alt * (1.0 - u * u * 0.75) * g.r(0.42, 0.72);
            let d = g.f();
            (x + u * larg * 0.5 + onda(fase, d) * 0.8, y - r * g.r(0.4, 1.0) + onda(fase, d + 0.25) * 0.7, r)
        })
        .collect();
    let base = y as i32;
    for (k, cor) in [(0usize, c[0]), (1, c[1]), (2, c[2])] {
        for &(bx, by, r) in &bols {
            let (ox, oy, rr) = match k {
                0 => (0.0, 0.0, r),
                1 => (-r * 0.12, -r * 0.18, r * 0.86),
                _ => (-r * 0.28, -r * 0.36, r * 0.56),
            };
            for yy in (by + oy - rr) as i32 - 1..=(by + oy + rr) as i32 + 1 {
                if yy > base - [0, 1, 3][k] {
                    continue;
                }
                for xx in (bx + ox - rr) as i32 - 1..=(bx + ox + rr) as i32 + 1 {
                    let d = (xx as f32 + 0.5 - bx - ox).powi(2) + (yy as f32 + 0.5 - by - oy).powi(2);
                    if d <= rr * rr {
                        s.set(xx, yy, cor);
                    }
                }
            }
        }
    }
    // Fiapos horizontais soltos na base.
    for _ in 0..n {
        let fx = x + g.r(-0.62, 0.62) * larg;
        let l = g.r(4.0, 12.0);
        ret(s, fx as i32, base + g.i(3) as i32, (fx + l) as i32, base + 1 + g.i(2) as i32, c[g.i(2)]);
    }
}

// ---------------------------------------------------------------- serra

struct Pico {
    x: f32,
    y: f32,
    le: f32,
    ld: f32,
    base: f32,
    /// Até que fração da altura a neve cobre (0..1).
    neve: f32,
}

/// Montanha com arestas em leque: cada costela tem flanco claro à esquerda e escuro à
/// direita. As fronteiras escorrem na diagonal, como traço de pincel.
fn pico(s: &mut Faixa, seed: u32, p: &Pico, c: &[u8]) {
    let h = p.base - p.y;
    let larg = |d: f32, sd: u32| d.max(0.0).powf(0.92) * (1.0 + 0.16 * zz(d * 7.0, sd)) + 0.02 * zz(d * h / 2.5, sd ^ 2);
    let aresta = |d: f32| p.x + zz(d * h / 7.0, seed ^ 11) * (2.0 + 5.0 * d) + (d * 0.12) * p.ld;
    for y in p.y as i32..p.base as i32 {
        let d = (y as f32 + 0.5 - p.y) / h;
        let esq = p.x - p.le * larg(d, seed ^ 21) - 0.8;
        let dir = p.x + p.ld * larg(d, seed ^ 22) + 0.8;
        for x in esq as i32..=dir as i32 {
            // Traço: desliza ao longo de x+y constante (lado da luz) ou x−y (sombra).
            let lado = (x as f32) < aresta(d);
            let k = if lado { x + y } else { x - y };
            let tr = (hash(k, 3, seed) - 0.5) * 6.0;
            let dd = (d + if lado { -tr } else { tr } / h).clamp(0.0, 1.0);
            let xx = x as f32 + 0.5 + tr * 0.7;
            let ar = aresta(dd);
            let luz = xx < ar;
            let l = if luz { ar - p.x + p.le * larg(dd, seed ^ 21) } else { p.x + p.ld * larg(dd, seed ^ 22) - ar }.max(1.0);
            let u = ((xx - ar) / l).clamp(-1.2, 1.2);
            let v = u * 3.3 + zz(dd * h / 9.0, seed ^ 31) * 0.30 + 40.3;
            let v2 = u * 8.0 + zz(dd * h / 5.0, seed ^ 41) * 0.45 + 40.0;
            let (f1, f2) = (v.rem_euclid(1.0), v2.rem_euclid(1.0));
            let mut t = if luz {
                if f1 < 0.66 { 3.5 } else { 1.4 }
            } else if f1 < 0.26 {
                2.1
            } else {
                0.75
            };
            t += if f2 < 0.55 { 0.45 } else { -0.45 };
            // Neve rareia para baixo; o pé da serra some na bruma.
            t -= ((dd - p.neve) * 3.2).max(0.0).min(if luz { 2.4 } else { 1.0 });
            if luz && dd < 0.12 {
                t += 0.6;
            }
            s.set(x, y, tom(c, t.floor() as i32));
        }
    }
}

/// Riscos diagonais claros no pé da serra (encosta baixa com neve soprada).
fn riscos(s: &mut Faixa, seed: u32, x0: f32, x1: f32, y0: f32, y1: f32, c: &[u8]) {
    let mut g = Rng::novo(seed);
    let mut y = y0;
    while y < y1 {
        let mut x = x0 + g.r(0.0, 8.0);
        while x < x1 {
            let (l, yy) = (g.r(3.0, 8.0), y + g.r(-1.2, 1.2));
            let cor = c[g.i(c.len())];
            for i in 0..l as i32 {
                let (px, py) = ((x + i as f32) as i32, (yy - i as f32 * 0.5) as i32);
                if s.opaque(px, py) {
                    s.set(px, py, cor);
                }
            }
            x += l + g.r(2.0, 9.0);
        }
        y += 2.6;
    }
}

/// Agulha de rocha em colunas de basalto: cada coluna tem quina clara e fresta escura.
#[allow(clippy::too_many_arguments)]
fn agulha(s: &mut Faixa, seed: u32, cx: f32, topo: f32, base: f32, lt: f32, lb: f32, c: &[u8]) {
    let mut g = Rng::novo(seed);
    // Colunas do fundo (mais altas) para a frente (mais baixas).
    for camada in 0..3 {
        let f = camada as f32 / 2.0;
        let mut x = cx - lerp(lt * 0.8, lb, f);
        let fim = cx + lerp(lt * 0.8, lb, f);
        while x < fim {
            let w = g.r(3.0, 6.0).round();
            let rel = (x + w * 0.5 - cx) / lb;
            let sobe = ((x + w * 0.5 - cx).abs() / lb).powf(1.15);
            let y0 = topo + (base - topo) * (sobe * 0.62 + f * 0.30) + g.r(-3.0, 5.0);
            let y1 = base + g.r(-6.0, 3.0) - sobe * 4.0;
            let tb = if rel < -0.12 { 3 } else if rel < 0.18 { 2 } else { 1 };
            let mut quebra = y0 + g.r(5.0, 12.0);
            for y in y0 as i32..y1 as i32 {
                if y as f32 > quebra + 1.0 {
                    quebra += g.r(6.0, 14.0);
                }
                let nq = (quebra - y as f32).floor() as i32;
                for i in 0..w as i32 {
                    let mut t = tb;
                    if i == 0 {
                        t += 1;
                    }
                    if i >= w as i32 - 1 {
                        t = 0;
                    } else if i == w as i32 - 2 {
                        t -= 1;
                    }
                    if y == y0 as i32 {
                        t = tb + 1;
                    } else if nq == 0 && i > 0 {
                        t -= 2;
                    } else if nq == -1 {
                        t += 1;
                    }
                    s.set(x as i32 + i, y, tom(c, t));
                }
            }
            x += w - 1.0;
        }
    }
}

// ---------------------------------------------------------------- água

/// Lago com reflexo ondulado do que já foi composto, rastro do astro e marolas.
fn agua(cx: &Ctx, fundo: &Faixa, pal_l: &dyn Fn(u8) -> f32, hz: i32, astro_x: f32, fase: f32) -> Faixa {
    let mut s = cx.novo();
    let c = &cx.c.agua;
    let mapa: Vec<u8> = (0..=255u8).map(|i| {
        let l = pal_l(i);
        tom(c, if l < 0.36 { 0 } else if l < 0.47 { 1 } else if l < 0.80 { 2 } else { 3 })
    }).collect();
    let esc = if cx.hora == Hora::Noite { 0.62 } else { 1.0 };
    let mapa: Vec<u8> = if esc < 1.0 {
        (0..=255u8).map(|i| { let l = pal_l(i) / esc; tom(c, if l < 0.40 { 0 } else if l < 0.52 { 1 } else if l < 0.85 { 2 } else { 3 }) }).collect()
    } else { mapa };
    for y in hz..cx.h as i32 {
        let p = (y - hz) as f32 / (cx.h as i32 - hz) as f32;
        let amp = 0.6 + p * 3.4;
        let dx = onda(fase, y as f32 * 0.29) * amp + onda(fase, y as f32 * 0.113 + 0.4) * amp * 0.5;
        let fy = hz - 1 - ((y - hz) as f32 * 1.25) as i32;
        for x in 0..cx.w as i32 {
            let v = fundo.get(x + dx.round() as i32, fy.max(0));
            s.set(x, y, mapa[v as usize]);
        }
    }
    // Marolas: traços horizontais que esticam e encolhem no lugar.
    let mut g = Rng::novo(cx.seed ^ 0xA6A);
    let mut y = hz as f32 + 3.0;
    while y < cx.h as f32 {
        let p = (y - hz as f32) / (cx.h as f32 - hz as f32);
        let mut x = g.r(-10.0, 20.0);
        while x < cx.w as f32 {
            let l = g.r(5.0, 12.0) * (0.6 + p);
            let d = g.f();
            let ll = l * (0.65 + 0.35 * onda(fase, d));
            let yi = y as i32;
            let claro = g.f() < 0.6;
            for xx in (x - ll * 0.5) as i32..(x + ll * 0.5) as i32 {
                let v = s.get(xx, yi);
                if let Some(k) = c.iter().position(|&q| q == v) {
                    s.set(xx, yi, tom(&c[..4], k as i32 + if claro { 1 } else { -1 }));
                }
            }
            x += l + g.r(10.0, 34.0);
        }
        y += 2.0 + p * 4.0;
    }
    // Rastro do sol/lua: tracinhos empilhados que cintilam.
    for j in 0..if cx.tem("astro") { 16 } else { 0 } {
        let yi = hz + 2 + j * 2;
        let m = (2.0 + j as f32 * 0.55) * (0.72 + 0.28 * onda(fase, j as f32 * 0.37)) + if j < 5 { 5.0 - j as f32 } else { 0.0 };
        let ox = onda(fase, j as f32 * 0.21) * 1.2;
        ret(&mut s, (astro_x + ox - m * 1.6) as i32, yi, (astro_x + ox + m * 1.6) as i32, yi + 1, tom(c, 3));
        ret(&mut s, (astro_x + ox - m) as i32, yi, (astro_x + ox + m) as i32, yi + 1, tom(c, 4));
        if j < 7 {
            ret(&mut s, (astro_x + ox - m * 0.45) as i32, yi, (astro_x + ox + m * 0.45) as i32, yi + 1, tom(&cx.c.halo, 2));
        }
    }
    s
}

// ---------------------------------------------------------------- montanha (tema)

/// Pétalas em pistas: cada uma ocupa o lugar da próxima ao fim do loop, então a queda
/// é lenta e mesmo assim fecha.
fn petalas(s: &mut Faixa, seed: u32, pistas: i32, area: (f32, f32, f32, f32), queda: (f32, f32), cores: &[u8], fase: f32) {
    let mut g = Rng::novo(seed);
    let k = 9;
    for _ in 0..pistas {
        let (x, y, d) = (g.r(area.0, area.2), g.r(area.1, area.3), g.f());
        let cor = cores[g.i(cores.len())];
        for j in 0..k {
            let t = (j as f32 + fase) / k as f32;
            let px = x + queda.0 * t + ((t * 3.0 + d) * TAU).sin() * 5.0;
            let py = y + queda.1 * t;
            // Nem toda pista tem todas as pétalas: some nas pontas.
            if t < 0.06 || t > 0.94 {
                continue;
            }
            let (px, py) = (px.round() as i32, py.round() as i32);
            s.set(px, py, cor);
            if ((t * 3.0 + d) * TAU).cos() > 0.0 {
                s.set(px + 1, py, cor);
            } else {
                s.set(px, py + 1, cor);
            }
        }
    }
}

fn passaros(s: &mut Faixa, cx: &Ctx, seed: u32, x: f32, y: f32, n: i32, cor: u8, fase: f32) {
    let mut g = Rng::novo(seed);
    for _ in 0..n {
        let d = g.f();
        let px = (x + g.r(-55.0, 55.0) * cx.fx + onda(fase, d) * 2.0).round() as i32;
        let py = (y + g.r(-24.0, 24.0) * cx.fy + onda(fase, d + 0.25) * 1.5).round() as i32;
        let asa = onda(fase * 2.0, d) > 0.0;
        s.set(px, py, cor);
        let dy = if asa { -1 } else { 0 };
        s.set(px - 1, py + dy, cor);
        s.set(px + 1, py + dy, cor);
        if g.f() < 0.4 {
            s.set(px - 2, py + dy, cor);
            s.set(px + 2, py + dy, cor);
        }
    }
}

fn montanha(cx: &Ctx, fase: f32) -> Pilha {
    let c = &cx.c;
    let sd = cx.seed;
    let hz = (148.0 * cx.fy) as i32;
    let (sx, sy) = cx.astro(71.0, 27.0);
    // Com outra semente a árvore pode ir para a esquerda, e o penhasco procura o lado livre.
    let espelha = cx.entre(1, 0.0, 0.0, 1.0) > 0.5;
    let penhasco = if espelha { cx.leva(2, 262.0, 168.0, 300.0) } else { cx.leva(2, 262.0, 88.0, 236.0) };
    let copa = cx.copa();
    let mut pilha: Pilha = vec![];
    pilha.push(("ceu", 0.05, ceu(cx, hz as f32 * 0.86, (sx, sy, 8.5), fase)));

    // Nuvens finas junto às faixas quentes.
    let mut nv = cx.novo();
    let cn = [tom(&c.ceu, 2), tom(&c.ceu, 3), tom(&c.halo, 0)];
    for (i, (x, y, l, a)) in [(150.0, 58.0, 64.0, 5.0), (20.0, 74.0, 52.0, 4.0), (248.0, 82.0, 70.0, 5.0)].into_iter().enumerate() {
        let (x, y) = cx.p(x, y);
        nuvem(&mut nv, sd ^ (71 + i as u32), x, y, l * cx.fx, a, cn, fase);
    }
    if !cx.tem("nuvens") {
        nv = cx.novo();
    }
    if cx.tem("passaros") {
        passaros(&mut nv, cx, sd ^ 5, 62.0 * cx.fx, 62.0 * cx.fy, 26, tom(&c.neve, 0), fase);
    }
    nv.rola(cx.leva(3, 192.0, 0.0, 384.0));
    pilha.push(("nuvens", 0.1, nv));

    // Serra distante: só tons próximos do céu.
    let mut s = cx.novo();
    let longe = [tom(&c.neve, 0), tom(&c.neve, 1), tom(&c.neve, 1), tom(&c.neve, 2)];
    for (i, (x, y, a, b)) in [(-8.0, 100.0, 50.0, 60.0), (232.0, 94.0, 60.0, 50.0), (300.0, 90.0, 60.0, 70.0), (368.0, 98.0, 60.0, 60.0)].into_iter().enumerate() {
        let (x, y) = cx.p(x, y);
        let y = y + cx.entre(20 + i as i32, 0.0, -14.0, 12.0) * cx.fy;
        pico(&mut s, sd ^ (i as u32 * 17 + 3), &Pico { x, y, le: a * cx.fx, ld: b * cx.fx, base: hz as f32, neve: 0.35 }, &longe);
    }
    s.rola(cx.leva(4, 192.0, 0.0, 384.0));
    pilha.push(("serra_longe", 0.15, s));

    // Maciço nevado com a agulha de rocha.
    let mut s = cx.novo();
    // Cada pico sobe, desce e anda um pouco com a semente; a serra inteira roda junto.
    let px = |x: f32, y: f32, a: f32, b: f32, n: f32| {
        let k = 100 + (x * 3.0 + y) as i32;
        let (dx, dy) = (cx.entre(k, 0.0, -16.0, 16.0), cx.entre(k + 1, 0.0, -14.0, 16.0));
        Pico { x: (x + dx) * cx.fx, y: (y + dy) * cx.fy, le: a * cx.fx, ld: b * cx.fx, base: hz as f32 + 1.0, neve: n }
    };
    pico(&mut s, sd ^ 101, &px(188.0, 66.0, 60.0, 78.0, 0.55), &c.neve);
    pico(&mut s, sd ^ 102, &px(24.0, 97.0, 46.0, 50.0, 0.42), &c.neve);
    pico(&mut s, sd ^ 103, &px(60.0, 92.0, 52.0, 50.0, 0.42), &c.neve);
    pico(&mut s, sd ^ 104, &px(120.0, 62.0, 78.0, 80.0, 0.62), &c.neve);
    let (ax, ay) = cx.p(130.0, 28.0);
    let encosta = [tom(&c.rocha, 0), tom(&c.verde, 0), tom(&c.verde, 1), tom(&c.rocha, 1), tom(&c.rocha, 2)];
    let tem_agulha = cx.tem("agulha") && cx.entre(5, 0.0, 0.0, 1.0) < 0.6;
    if tem_agulha {
        pico(&mut s, sd ^ 110, &Pico { x: 138.0 * cx.fx, y: 38.0 * cx.fy, le: 34.0 * cx.fx, ld: 52.0 * cx.fx, base: hz as f32 + 1.0, neve: 0.2 }, &encosta);
        pico(&mut s, sd ^ 111, &px(112.0, 72.0, 40.0, 30.0, 0.75), &c.neve);
        agulha(&mut s, sd ^ 7, ax, ay, 96.0 * cx.fy, 9.0, 25.0, &c.rocha);
    }
    // Verde que escorre pela face direita e agarra nos degraus da esquerda.
    let mut g = Rng::novo(sd ^ 8);
    for i in 0..if tem_agulha { 64 } else { 0 } {
        // Desce em fileiras; a luz só pega nas bolhas do alto-esquerda.
        let t = (i / 4) as f32 / 15.0;
        let lat = (i % 4) as f32 / 3.0;
        let (vx, vy) = (ax + (12.0 + t * 26.0 + lat * (6.0 + t * 20.0)) * cx.fx + g.r(-3.0, 3.0), ay + (20.0 + t * 68.0) * cx.fy + g.r(-3.0, 3.0));
        bolha(&mut s, sd ^ (200 + i), vx, vy, g.r(3.2, 5.4), g.r(2.6, 4.0), if lat < 0.4 || g.f() < 0.25 { &c.verde[..4] } else { &c.verde[..3] });
    }
    for (i, (dx, dy)) in [(-6.0, 3.0), (-12.0, 14.0), (-17.0, 25.0), (-8.0, 34.0), (-22.0, 42.0), (4.0, -1.0), (-20.0, 60.0), (-8.0, 64.0)].into_iter().enumerate().filter(|_| tem_agulha) {
        bolha(&mut s, sd ^ (240 + i as u32), ax + dx * cx.fx, ay + dy * cx.fy, 3.6, 2.6, &c.verde);
    }
    pico(&mut s, sd ^ 105, &px(150.0, 104.0, 62.0, 64.0, 0.45), &c.neve);
    pico(&mut s, sd ^ 106, &px(96.0, 108.0, 60.0, 54.0, 0.40), &c.neve);
    riscos(&mut s, sd ^ 9, 0.0, cx.w as f32, hz as f32 - 22.0 * cx.fy, hz as f32, &[tom(&c.neve, 1), tom(&c.neve, 2), tom(&c.neve, 1)]);
    if tem_agulha && cx.marco == "pagode" {
        // Santuário no cume, irmão do pagode.
        let (tx, ty) = (ax as i32 + 2, ay as i32 - 1);
        ret(&mut s, tx - 4, ty - 2, tx + 5, ty, tom(&c.madeira, 1));
        ret(&mut s, tx - 5, ty - 3, tx + 6, ty - 2, tom(&c.madeira, 2));
        ret(&mut s, tx - 2, ty - 6, tx + 3, ty - 3, tom(&c.madeira, 0));
        ret(&mut s, tx - 3, ty - 7, tx + 4, ty - 6, tom(&c.madeira, 2));
    }
    s.rola(cx.leva(6, 130.0, 0.0, 384.0));
    pilha.push(("montanha", 0.22, s));

    let fundo = compor(cx.w, cx.h, &pilha);
    let mut ag = agua(cx, &fundo, &|i| cx.luma(i), hz, sx, fase);
    ret(&mut ag, 0, hz, cx.w as i32, hz + 1, tom(&c.agua, 3));
    pilha.push(("lago", 0.35, ag));

    // Margem média com cerejeiras baixas.
    let mut s = cx.novo();
    let marg = |x: f32| (177.0 + 5.0 * (x / cx.fx / 31.0).sin()) * cx.fy;
    // Afina nas duas pontas: a da esquerda dá a volta e some atrás do penhasco.
    for x in (-70.0 * cx.fx) as i32..(178.0 * cx.fx) as i32 {
        let fim = (1.0 - x as f32 / (178.0 * cx.fx)).min(1.0 + x as f32 / (70.0 * cx.fx)).clamp(0.0, 1.0).powf(0.4);
        let y0 = marg(x as f32) + zz(x as f32 / 5.0, sd) * 1.5 + (1.0 - fim) * 8.0;
        let y1 = y0 + 11.0 * fim + zz(x as f32 / 9.0, sd ^ 4) * 2.0;
        for y in y0 as i32..y1 as i32 {
            let k = if y as f32 > y1 - 2.0 { 0 } else if hash(x / 3, y / 2, sd) < 0.3 { 1 } else { 0 };
            s.set(x, y, tom(&c.verde, k));
        }
    }
    let mut g = Rng::novo(sd ^ 61);
    for i in 0..if cx.tem("arbustos") { 9 } else { 0 } {
        let x = (8.0 + i as f32 * 17.5 + g.r(-4.0, 4.0)) * cx.fx;
        if i == 4 {
            continue; // respiro entre os dois grupos
        }
        let alto = 1.0 - ((i as f32 - 2.0).abs().min((i as f32 - 6.5).abs()) / 3.0);
        for j in 0..3 {
            let y = marg(x) - 2.0 - (2 - j) as f32 * (4.0 + alto * 2.0) + g.r(-1.0, 1.0);
            let sw = onda(fase, i as f32 * 0.17 + j as f32 * 0.1) * 0.6;
            cacho(&mut s, sd ^ (300 + i * 7 + j), &Cacho { x: x + g.r(-6.0, 6.0) + sw, y, comp: g.r(16.0, 24.0), esp: 3.6, ang: g.r(-0.35, -0.12) }, &copa);
        }
    }
    for i in 0..15 {
        let x = g.r(4.0, 172.0) * cx.fx;
        let r = g.r(2.2, 4.6);
        pedra(&mut s, sd ^ (400 + i), x, marg(x) + 8.0 + g.r(-2.0, 2.0), r * 1.2, r, &c.rocha);
    }
    // Reflexo dos arbustos: espelha a margem em tons fundos, quebrado pela marola.
    let copia = s.clone();
    let esc: Vec<u8> = (0..=255u8).map(|i| if i == 0 { 0 } else if copa[3..].contains(&i) { tom(&copa, 2) } else if c.verde[1..].contains(&i) { tom(&c.verde, 1) } else { tom(&c.agua, 0) }).collect();
    for y in (186.0 * cx.fy) as i32..cx.h as i32 {
        let k = y - (186.0 * cx.fy) as i32;
        let dx = (onda(fase, y as f32 * 0.31) * (1.0 + k as f32 * 0.06)).round() as i32;
        for x in 0..cx.w as i32 {
            let v = copia.get(x + dx, (184.0 * cx.fy) as i32 - k);
            if v != 0 && !s.opaque(x, y) && (k < 5 || k % 3 == 0 || (k < 16 && hash(x / 6, y, sd) < 0.45)) {
                s.set(x, y, esc[v as usize]);
            }
        }
    }
    // Marolas azuis e verdes na água da frente.
    for i in 0..70 {
        let (x, y) = (g.r(-6.0, 186.0) * cx.fx, g.r(190.0, 215.0) * cx.fy);
        let l = g.r(4.0, 13.0) * (0.7 + 0.3 * onda(fase, g.f()));
        let cor = [tom(&c.verde, 1), tom(&c.verde, 0), tom(&c.agua, 3), tom(&c.agua, 0), tom(&c.verde, 0)][i % 5];
        ret(&mut s, x as i32, y as i32, (x + l) as i32, y as i32 + 1, cor);
    }
    s.rola(penhasco);
    pilha.push(("margem", 0.55, s));

    // Penhasco com escada e o marco no alto.
    let mut s = cx.novo();
    let (bx, by) = cx.p(262.0, 150.0);
    let crista = [(150.0, 218.0), (160.0, 204.0), (174.0, 190.0), (188.0, 174.0), (202.0, 160.0), (216.0, 151.0), (300.0, 150.0), (326.0, 151.0), (346.0, 160.0), (364.0, 182.0), (382.0, 218.0)].map(|(x, y)| cx.p(x, y));
    // Árvore debruçada atrás das pedras.
    if cx.arvore == "pinheiro" {
        for (i, (x, y, a)) in [(214.0, 158.0, 46.0), (200.0, 168.0, 38.0), (188.0, 180.0, 30.0)].into_iter().enumerate() {
            let (x, y) = cx.p(x, y);
            pinho(&mut s, sd ^ (500 + i as u32), x, y, a, &c.verde[..4]);
        }
    }
    let atras = matches!(cx.arvore, "cerejeira" | "carvalho");
    for (i, (x, y, l, e)) in [(206.0, 137.0, 34.0, 5.0), (192.0, 146.0, 28.0, 5.0), (210.0, 151.0, 28.0, 5.0), (182.0, 160.0, 26.0, 4.5), (200.0, 166.0, 26.0, 4.5)].into_iter().enumerate().filter(|_| atras) {
        let (x, y) = cx.p(x, y);
        let sw = onda(fase, i as f32 * 0.21) * 0.8;
        cacho(&mut s, sd ^ (500 + i as u32), &Cacho { x: x + sw, y, comp: l, esp: e, ang: -0.38 }, &copa);
    }
    for x in (crista[0].0) as i32..cx.w as i32 {
        for y in perfil(&crista, x as f32) as i32 + 3..cx.h as i32 {
            s.set(x, y, tom(&c.rocha, 0));
        }
    }
    let esc_x = |y: f32| { let t = (y - by) / (cx.h as f32 - by); bx - 14.0 * cx.fx - t * 62.0 * cx.fx + (t * PI * 1.6).sin() * 7.0 };
    // Sem marco não há caminho até ele.
    let caminho = cx.marco != "nenhum";
    let esc_m = |y: f32| if caminho { 7.0 + (y - by) / (cx.h as f32 - by) * 5.0 } else { -99.0 };
    let mut g = Rng::novo(sd ^ 0x9E);
    let mut j = 0;
    let mut y = by + 3.0;
    while y < cx.h as f32 + 8.0 {
        let mut x = crista[0].0 + g.r(-4.0, 4.0);
        while x < cx.w as f32 + 8.0 {
            let (rx, ry) = (g.r(5.0, 9.0), g.r(6.0, 11.0));
            let py = y + g.r(-3.0, 3.0);
            if py - ry * 0.6 > perfil(&crista, x) && (x - esc_x(py)).abs() > esc_m(py) + rx * 0.6 {
                let som = x > bx + 38.0 * cx.fx; // lado direito mergulha na sombra
                let rr: &[u8] = if som { &c.rocha[..3] } else { &c.rocha };
                pedra(&mut s, sd ^ (600 + j), x, py, rx, ry, rr);
                if noise(x / 26.0, py / 20.0, sd ^ 88) > 0.56 {
                    moita(&mut s, sd ^ (900 + j), x + g.r(-2.0, 2.0), py + ry * 0.2, rx * 1.5, 8.5, 3.3, if som { &c.verde[..3] } else { &c.verde });
                }
            }
            j += 1;
            x += rx * 1.75;
        }
        y += 11.0;
    }
    // Escada: espelho escuro, pisada clara, bordas irregulares.
    for y in by as i32..cx.h as i32 {
        let (m, e) = (esc_m(y as f32), esc_x(y as f32));
        let d = (y - by as i32) % 3;
        for x in (e - m + zz(y as f32 / 3.0, sd) * 1.2) as i32..(e + m + zz(y as f32 / 3.0, sd ^ 1) * 1.2) as i32 {
            let dir = x as f32 > e + m * 0.45;
            let t = match d { 0 => 3, 1 => 2, _ => 0 } - dir as i32;
            let falha = hash(x / 3, y / 3, sd) < 0.18;
            s.set(x, y, if d == 0 && !falha { tom(&c.casca, t) } else { tom(&c.rocha, t.max(0)) });
        }
    }
    for i in 0..if caminho { 9 } else { 0 } {
        let y = by + 4.0 + i as f32 * 7.5;
        for sg in [-1.0f32, 1.0] {
            moita(&mut s, sd ^ (1200 + i * 2 + (sg > 0.0) as u32), esc_x(y) + sg * (esc_m(y) + 3.5 + g.r(0.0, 2.0)), y + 3.0, g.r(4.0, 7.5), g.r(4.0, 6.0), 3.0, &c.verde);
        }
    }
    marcos::desenhar(&mut s, cx, sd, bx, by, fase, true);
    for i in 0..9 {
        let x = bx + (-34.0 + i as f32 * 10.0) * 1.0;
        if (x - esc_x(by)).abs() > 8.0 {
            moita(&mut s, sd ^ (1300 + i), x, by + 4.0 + g.r(-1.0, 1.5), g.r(5.0, 8.0), g.r(4.0, 6.5), 3.0, if i > 5 { &c.verde[..3] } else { &c.verde });
        }
    }
    s.rola(penhasco);
    pilha.push(("penhasco", 0.8, s));

    // Árvore grande em primeiro plano, de um lado ou do outro. A luz é a mesma: só o lugar das peças espelha.
    let mut s = cx.novo();
    let lado = |x: f32| if espelha { 384.0 - x } else { x };
    let q = |x: f32, y: f32| cx.p(lado(x), y);
    let vira = if espelha { -1.0 } else { 1.0 };
    let mut monte: Vec<(f32, f32)> = [(286.0, 218.0), (300.0, 176.0), (312.0, 150.0), (328.0, 134.0), (348.0, 126.0), (368.0, 126.0), (386.0, 136.0), (396.0, 158.0), (406.0, 190.0), (414.0, 218.0)].iter().map(|&(x, y)| q(x, y)).collect();
    monte.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (m0, m1) = (monte[0].0, monte[monte.len() - 1].0);
    if cx.arvore == "nenhuma" {
        return pilha;
    }
    let mut g = Rng::novo(sd ^ 0xF0);
    for x in m0 as i32..m1 as i32 {
        for y in (perfil(&monte, x as f32) + zz(x as f32 / 3.0, sd) * 2.0) as i32..cx.h as i32 {
            s.set(x, y, tom(&c.telha, 0));
        }
    }
    // Folhagem do monte: escamas em fileiras, só um tom acima do fundo.
    let mut y = 126.0 * cx.fy;
    let mut fil = 0;
    while y < cx.h as f32 {
        let mut x = m0 + (fil % 2) as f32 * 2.5;
        while x < m1 {
            let py = y + g.r(-0.8, 0.8);
            if py > perfil(&monte, x) + 1.0 {
                let k = g.i(8);
                let borda = py < perfil(&monte, x) + 9.0;
                if g.f() < if borda { 0.75 } else { 0.42 } {
                    tufo(&mut s, x + g.r(-0.8, 0.8), py, k, if borda && g.f() < 0.45 { copa[1] } else { tom(&c.telha, 1) });
                }
            }
            x += 5.0;
        }
        y += 3.4;
        fil += 1;
    }
    let no = |x: f32, y: f32, r: f32| { let p = q(x, y); (p.0, p.1, r) };
    if cx.arvore == "pinheiro" {
        for (i, (x, y, a)) in [(356.0, 142.0, 120.0), (318.0, 160.0, 146.0), (378.0, 160.0, 104.0), (342.0, 178.0, 92.0)].into_iter().enumerate() {
            let (x, y) = q(x, y);
            pinho(&mut s, sd ^ (1500 + i as u32), x, y, a * cx.fy, &[c.verde[0], c.verde[0], c.verde[1], c.verde[2]]);
        }
        s.rola(cx.leva(7, 0.0, -10.0, 10.0));
        pilha.push(("arvore", 0.95, s));
        return pilha;
    }
    // Copa do fundo antes do tronco.
    let copa_tras = [(318.0, 8.0, 40.0, 7.0), (350.0, 5.0, 40.0, 8.0), (376.0, 14.0, 34.0, 7.0), (332.0, 22.0, 34.0, 6.5), (362.0, 28.0, 36.0, 7.0), (380.0, 40.0, 24.0, 6.0), (300.0, 4.0, 30.0, 6.0)];
    let copa_frente = [
        (258.0, 6.0, 34.0, 5.5), (232.0, 9.0, 36.0, 6.0), (204.0, 12.0, 30.0, 5.0), (246.0, 22.0, 34.0, 6.0), (216.0, 25.0, 34.0, 5.5), (194.0, 32.0, 24.0, 4.5),
        (240.0, 37.0, 30.0, 5.5), (212.0, 42.0, 30.0, 5.0), (230.0, 52.0, 26.0, 4.8), (206.0, 57.0, 20.0, 4.0),
        (292.0, 28.0, 26.0, 5.0), (282.0, 38.0, 24.0, 4.6), (300.0, 46.0, 18.0, 4.0),
        (362.0, 58.0, 24.0, 5.0), (378.0, 70.0, 22.0, 5.0), (356.0, 74.0, 16.0, 4.0), (380.0, 88.0, 18.0, 4.5),
        (340.0, 40.0, 24.0, 5.0),
    ];
    let folhas = cx.arvore != "seca";
    let cachos = |s: &mut Faixa, l: &[(f32, f32, f32, f32)], b: u32| {
        for (i, &(x, y, comp, esp)) in l.iter().enumerate().filter(|_| folhas) {
            let (x, y) = q(x, y);
            let sw = onda(fase, i as f32 * 0.13 + x * 0.002) * 0.9;
            cacho(s, sd ^ (b + i as u32), &Cacho { x: x + sw, y, comp, esp, ang: (-0.42 + 0.12 * zz(i as f32 * 1.7, sd)) * vira }, &copa);
        }
    };
    cachos(&mut s, &copa_tras, 1500);
    if !folhas {
        // Galhos finos que a copa escondia.
        for (i, l) in [[no(337.0, 36.0, 1.8), no(318.0, 22.0, 1.2), no(306.0, 6.0, 0.7)], [no(350.0, 18.0, 1.6), no(368.0, 12.0, 1.1), no(380.0, 2.0, 0.6)], [no(288.0, 30.0, 1.2), no(276.0, 14.0, 0.9), no(262.0, 6.0, 0.6)], [no(350.0, 72.0, 1.4), no(360.0, 84.0, 1.0), no(374.0, 88.0, 0.6)], [no(236.0, 18.0, 0.9), no(222.0, 12.0, 0.7), no(208.0, 14.0, 0.5)]].iter().enumerate() {
            tronco(&mut s, sd ^ (30 + i as u32), l, &c.casca);
        }
    }
    tronco(&mut s, sd ^ 21, &[no(326.0, 50.0, 3.2), no(306.0, 38.0, 2.6), no(288.0, 30.0, 2.0), no(262.0, 20.0, 1.6), no(236.0, 18.0, 1.0)], &c.casca);
    tronco(&mut s, sd ^ 22, &[no(262.0, 20.0, 1.3), no(246.0, 32.0, 1.0), no(228.0, 38.0, 0.8)], &c.casca);
    tronco(&mut s, sd ^ 23, &[no(323.0, 88.0, 3.6), no(338.0, 84.0, 3.0), no(350.0, 72.0, 2.4), no(366.0, 66.0, 1.8), no(382.0, 62.0, 1.2)], &c.casca);
    tronco(&mut s, sd ^ 24, &[no(302.0, 170.0, 8.5), no(306.0, 152.0, 6.6), no(313.0, 132.0, 5.8), no(321.0, 112.0, 5.4), no(325.0, 92.0, 5.2), no(321.0, 74.0, 4.6), no(325.0, 54.0, 4.0), no(337.0, 36.0, 3.2), no(350.0, 18.0, 2.2), no(356.0, 4.0, 1.6)], &c.casca);
    for (dx, l) in [(-9.0, 7.0), (-4.0, 9.0), (6.0, 9.0), (11.0, 6.0)] {
        let (x, y) = q(302.0, 166.0);
        tronco(&mut s, sd ^ 25, &[(x + dx * 0.4, y - 4.0, 2.4), (x + dx, y + l, 1.2)], &c.casca);
    }
    for (i, (x, y)) in [(292.0, 172.0), (301.0, 176.0), (311.0, 174.0)].into_iter().enumerate() {
        let (x, y) = q(x, y);
        moita(&mut s, sd ^ (1450 + i as u32), x, y + 4.0, 7.0, 7.0, 3.2, if i == 2 { &c.verde[..3] } else { &c.verde });
    }
    cachos(&mut s, &copa_frente, 1600);
    pilha.push(("arvore", 0.95, s));

    let mut s = cx.novo();
    let perto = [(372.0, 186.0, 22.0, 5.0), (352.0, 192.0, 28.0, 5.5), (330.0, 199.0, 28.0, 5.5), (378.0, 200.0, 30.0, 6.0), (312.0, 208.0, 28.0, 5.5), (350.0, 209.0, 34.0, 6.5), (382.0, 213.0, 30.0, 6.0), (328.0, 217.0, 30.0, 6.0)];
    cachos(&mut s, &perto, 1700);
    if folhas && cx.tem("petalas") {
        petalas(&mut s, sd ^ 33, 7, (150.0 * cx.fx, 10.0 * cx.fy, 380.0 * cx.fx, 90.0 * cx.fy), (-70.0 * cx.fx, 120.0 * cx.fy), &[copa[4], copa[5], copa[3]], fase);
    }
    pilha.push(("primeiro_plano", 1.0, s));
    pilha
}

// ---------------------------------------------------------------- peças dos outros temas

/// Pinheiro de perfil: saias serrilhadas, luz à esquerda.
fn pinho(s: &mut Faixa, seed: u32, x: f32, base: f32, alt: f32, c: &[u8]) {
    let m = alt * 0.24;
    let n = (alt / 6.0).max(4.0);
    for j in 0..alt as i32 {
        let t = j as f32 / alt;
        let saia = (t * n).fract();
        let l = m * (0.12 + t * 0.88) * (0.45 + 0.55 * saia) + hash(j, 5, seed) * 1.4;
        for ix in (-l) as i32..=l as i32 {
            let u = ix as f32 / l.max(1.0);
            let v = 1.9 - u * 1.4 - (saia - 0.4) * 1.8 + (hash(ix / 2, j / 2, seed) - 0.5) * 0.9;
            s.set((x + ix as f32) as i32, (base - alt) as i32 + j, tom(c, v.floor().max(0.0) as i32));
        }
    }
    ret(s, x as i32 - 1, base as i32, x as i32 + 1, base as i32 + 3, tom(c, 0));
}

fn palmeira(s: &mut Faixa, cx: &Ctx, seed: u32, x: f32, base: f32, alt: f32, inc: f32, fase: f32) {
    let c = &cx.c;
    let nos: Vec<No> = (0..=5).map(|i| { let t = i as f32 / 5.0; (x + inc * t * t, base - alt * t, 2.6 - t * 1.2) }).collect();
    tronco(s, seed, &nos, &c.casca);
    let (tx, ty) = (x + inc, base - alt);
    for i in 0..9 {
        let a = -PI * (0.02 + i as f32 / 8.0 * 0.96) + onda(fase, i as f32 * 0.1) * 0.04;
        let l = alt * 0.42;
        for k in 0..l as i32 {
            let t = k as f32 / l;
            let (px, py) = (tx + a.cos() * k as f32, ty + a.sin() * k as f32 * 0.75 + t * t * l * 0.75);
            let folga = (1.0 - (t - 0.35).abs()) * 4.0;
            for f in 0..folga as i32 {
                let claro = a.cos() < 0.1;
                s.set(px as i32, py as i32 + f, tom(&c.verde, if f == 0 { if claro { 4 } else { 3 } } else if (k + f) % 3 == 0 { 0 } else if claro { 2 } else { 1 }));
            }
        }
    }
    for (dx, dy) in [(-2.0, 2.0), (1.5, 2.5)] {
        elipse(s, tx + dx, ty + dy, 1.8, 1.8, tom(&c.casca, 1));
    }
}

/// Duna: crista em S, face clara à esquerda e sombra à direita, com ondas de vento.
fn duna(s: &mut Faixa, seed: u32, pts: &[(f32, f32)], c: &[u8]) {
    let w = s.w;
    // Os pontos vão de 0 a `w` e as duas pontas têm a mesma altura: a crista dá a volta.
    let perfil = |pts: &[(f32, f32)], x: f32| perfil(pts, x.rem_euclid(w as f32));
    for x in 0..s.w as i32 {
        let y0 = perfil(pts, x as f32) + zz_volta(x as f32, 23.0, w, seed) * 2.0;
        let decl = perfil(pts, x as f32 + 5.0) - perfil(pts, x as f32 - 5.0);
        for y in y0.round() as i32..s.h as i32 {
            let p = y as f32 - y0;
            // A sombra escorre na diagonal a partir da crista que desce.
            let xx = x as f32 - p * 0.9 + (hash(x - y, 2, seed) - 0.5) * 5.0;
            let dd = perfil(pts, xx + 6.0) - perfil(pts, xx - 6.0);
            let onda_v = ((p * 0.55 + zz(x as f32 / 9.0, seed ^ 3) * 1.6) as i32) % 5 == 0 && hash(x / 6, y / 2, seed) < 0.55;
            let mut t = if dd > 1.2 { 1 } else { 3 };
            if p < 1.5 { t = if decl > 1.2 { 2 } else { 4 } } else if onda_v { t += if t == 1 { 1 } else { -1 } }
            s.set(x, y, tom(c, t));
        }
    }
}

/// Mesa de rocha: topo plano, estratos horizontais e canaletas verticais.
fn mesa(s: &mut Faixa, seed: u32, x: f32, topo: f32, base: f32, m: f32, c: &[u8]) {
    let h = base - topo;
    for y in topo as i32..base as i32 {
        let t = (y as f32 - topo) / h;
        let abre = if t < 0.62 { t * 0.06 } else { 0.04 + (t - 0.62) * 1.5 };
        let l = m * (1.0 + abre) + zz(y as f32 / 3.0, seed) * 1.6;
        for ix in (-l) as i32..=l as i32 {
            let u = ix as f32 / l;
            // Canaletas descem tortas; o estrato é um fio de 1 px que não atravessa tudo.
            let torto = ix as f32 + zz(y as f32 / 6.0, seed ^ 4) * 2.2 + zz((y + ix) as f32 / 3.0, seed ^ 6) * 1.2;
            let can = zz(torto / 3.2, seed ^ 2) * 0.75 + zz(torto / 8.0, seed ^ 3) * 0.7;
            let fio = hash(1, y, seed) < 0.13 && hash(ix.div_euclid(7), y, seed) < 0.6;
            let v = if u < 0.22 { 2.5 } else { 0.9 } + can - t * 0.5 + if y as f32 - topo < 2.0 { 1.4 } else { 0.0 } - if fio { 1.0 } else { 0.0 };
            s.set((x + ix as f32) as i32, y, tom(c, v.round() as i32));
        }
    }
}

fn cacto(s: &mut Faixa, x: f32, base: f32, alt: f32, c: &[u8]) {
    let mut braco = |x0: f32, y0: f32, y1: f32, r: f32| {
        for y in y0 as i32..y1 as i32 {
            for ix in (-r) as i32..=r as i32 {
                let k = if ix as f32 <= -r + 0.9 { 4 } else if ix < 0 { 3 } else if (ix as f32) < r - 0.9 { if y % 3 == 0 { 1 } else { 2 } } else { 0 };
                let topo = y - y0 as i32;
                if topo == 0 && ix.abs() as f32 > r * 0.5 { continue; }
                s.set((x0 + ix as f32) as i32, y, tom(c, k));
            }
        }
    };
    let r = (alt * 0.09).max(2.0);
    braco(x, base - alt, base, r);
    braco(x - r * 3.0, base - alt * 0.72, base - alt * 0.42, r * 0.7);
    braco(x - r * 1.8, base - alt * 0.48, base - alt * 0.40, r);
    braco(x + r * 3.0, base - alt * 0.60, base - alt * 0.30, r * 0.7);
    braco(x + r * 1.8, base - alt * 0.36, base - alt * 0.28, r);
}

/// Chão gramado: crista clara com capim e touceiras em fileiras.
fn chao(s: &mut Faixa, seed: u32, pts: &[(f32, f32)], c: &[u8]) {
    let mut g = Rng::novo(seed);
    for x in 0..s.w as i32 {
        let y0 = (perfil(pts, x as f32) + zz_volta(x as f32, 7.0, s.w, seed) * 1.6) as i32;
        for y in y0..s.h as i32 {
            let p = y - y0;
            s.set(x, y, tom(c, if p < 2 { 3 } else if p < 6 { 2 } else if p < 22 { 1 } else { 0 }));
        }
        // Capim na crista.
        if g.f() < 0.6 {
            for k in 0..1 + g.i(3) as i32 {
                s.set(x + k / 2, y0 - k, tom(c, 3));
            }
        }
    }
    // Touceiras em fileiras, mais escuras perto da borda de baixo.
    let mut y = 6.0;
    while y < s.h as f32 {
        let mut x = g.r(0.0, 9.0);
        while x < s.w as f32 {
            let yy = perfil(pts, x) + y;
            if yy < s.h as f32 && g.f() < 0.6 {
                let k = if y < 14.0 { 2 } else { 1 };
                for (dx, a) in [(0, 2), (1, 4), (2, 3), (3, 4), (4, 2)] {
                    for j in 0..a {
                        s.set(x as i32 + dx, yy as i32 - j, tom(c, k + (j == a - 1) as i32));
                    }
                }
            }
            x += g.r(7.0, 15.0);
        }
        y += 6.5;
    }
}

/// Chão firme e em nível na base da tela de altura `h`: a face de cima, onde se anda, e o corte da terra embaixo dela.
fn piso(cx: &Ctx, tema: &str, h: usize, alto: usize) -> Faixa {
    let (c, sd) = (&cx.c, cx.seed ^ 0xC4A0);
    let (w, y0, fim) = (cx.w, (h - alto) as i32, h as i32);
    let mut s = Faixa::nova(w, h);
    let areia = matches!(tema, "costa" | "deserto");
    let laje = tema == "ruinas";
    // Face de cima, da sombra ao brilho; e o corte, do fundo à beira.
    let cima: Vec<u8> = if areia { c.areia[1..].to_vec() } else if laje { c.rocha[1..].to_vec() } else { c.verde[..4].to_vec() };
    let corte: Vec<u8> = if areia { vec![c.areia[0], c.areia[0], c.areia[1], c.areia[2]] } else { vec![c.rocha[0], c.casca[0], c.casca[1], c.casca[1]] };
    let beira = |x: i32| y0 + if laje { 0 } else { (zz_volta(x as f32, 9.0, w, sd) * 1.4).round() as i32 };
    let borda = |x: i32| y0 + 15 + if laje { 0 } else { (zz_volta(x as f32, 5.0, w, sd ^ 1) * 2.0).round() as i32 };
    // Manchas que dão a volta na emenda.
    let volta = |x: i32, y: i32, e: f32, k: u32| {
        let a = x as f32 / w as f32;
        let (n, m) = (noise(x as f32 / e, y as f32 / e * 1.8, sd ^ k), noise((x - w as i32) as f32 / e, y as f32 / e * 1.8, sd ^ k));
        n * (1.0 - a) + m * a
    };
    for x in 0..w as i32 {
        let (b, f) = (beira(x), borda(x));
        for y in b..fim {
            let p = y - b;
            let v = if y < f {
                if p < 2 { tom(&cima, 3) } else if p < 4 || (!laje && y >= f - 2) { tom(&cima, 2) } else if areia || laje { tom(&cima, if volta(x, y, 9.0, 2) > 0.62 { 1 } else { 2 }) } else { tom(&cima, if volta(x, y, 7.0, 2) > 0.56 { 2 } else { 1 }) }
            } else {
                let q = y - f;
                let k = if q < 2 { 0 } else { 3 - q / 13 + (volta(x, y, 11.0, 3) > 0.60) as i32 - (volta(x, y, 8.0, 4) > 0.62) as i32 };
                tom(&corte, k.clamp(0, 3))
            };
            s.set(x, y, v);
        }
    }
    let mut g = Rng::novo(sd ^ 5);
    if laje {
        // Lajes em perspectiva e, embaixo, duas fiadas de bloco.
        let n = (w / 26).max(1) as i32;
        for i in 0..=n {
            let (x, passo) = (i * w as i32 / n, (i + 1) * w as i32 / n - i * w as i32 / n);
            linha(&mut s, x as f32, y0 as f32 + 2.0, x as f32 + 5.0, y0 as f32 + 14.0, tom(&c.rocha, 1));
            for (k, y) in [(0, y0 + 15), (1, y0 + 26)] {
                let x = x + k * 13;
                ret(&mut s, x + 1, y, x + passo, (y + 10).min(fim), tom(&c.rocha, 2 - k));
                ret(&mut s, x + 1, y, x + passo - 1, (y + 1).min(fim), tom(&c.rocha, 3 - k));
                ret(&mut s, x, y, x + 1, (y + 11).min(fim), tom(&c.rocha, 0));
            }
        }
        ret(&mut s, 0, y0 + 14, w as i32, y0 + 15, tom(&c.rocha, 4));
        ret(&mut s, 0, y0 + 25, w as i32, (y0 + 26).min(fim), tom(&c.rocha, 0));
        ret(&mut s, 0, y0 + 36, w as i32, (y0 + 37).min(fim), tom(&c.rocha, 0));
    }
    // Pedras presas no corte, em fiadas soltas.
    let mut y = y0 + if laje { 46 } else { 25 };
    while y < fim + 4 {
        let mut x = g.r(8.0, 30.0);
        while x < w as f32 - 12.0 {
            let r = g.r(2.2, 5.0);
            let p = if areia { &c.areia } else { &c.rocha };
            pedra(&mut s, sd ^ (x as u32 * 7 + y as u32), x, y as f32 + g.r(-3.0, 3.0), r * 1.4, r, &[p[0], p[1], p[1], p[2]]);
            x += g.r(24.0, 62.0);
        }
        y += 13;
    }
    // Na face de cima: capim, conchas ou musgo; o que passa da beira quebra a linha reta.
    for i in 0..(w / 9) as u32 {
        let x = g.r(3.0, w as f32 - 6.0);
        let yy = (beira(x as i32) + 3 + g.i(9) as i32) as f32;
        if areia {
            ret(&mut s, x as i32, yy as i32, x as i32 + 3 + g.i(5) as i32, yy as i32 + 1, tom(&cima, if i % 3 == 0 { 3 } else { 1 }));
        } else if !laje || i % 3 == 0 {
            for (dx, a) in [(0, 2), (1, 4), (2, 3), (3, 4), (4, 2)] {
                (0..a).for_each(|j| s.set(x as i32 + dx, yy as i32 - j, tom(&c.verde, 2 + (j == a - 1) as i32)));
            }
        }
    }
    for i in 0..(w / 48) as u32 {
        let x = g.r(8.0, w as f32 - 10.0);
        let (yy, r) = ((beira(x as i32) + 2) as f32, g.r(3.0, 6.0));
        if areia {
            pedra(&mut s, sd ^ (300 + i), x, yy, r * 1.2, r * 0.8, &[tom(&c.areia, 0), tom(&c.areia, 0), tom(&c.areia, 1), tom(&c.areia, 2)]);
        } else {
            moita(&mut s, sd ^ (300 + i), x, yy + 1.0, r * 1.5, r, 2.8, &c.verde[..4]);
        }
    }
    s
}

// ---------------------------------------------------------------- floresta

fn floresta(cx: &Ctx, fase: f32) -> Pilha {
    let (c, sd) = (&cx.c, cx.seed);
    let hz = 150.0 * cx.fy;
    let (sx, sy) = cx.astro(206.0, 46.0);
    // Riacho, clareira e marco andam juntos; o resto tem o seu próprio passo.
    let vale_x = cx.leva(2, 206.0, 130.0, 262.0);
    let mut pilha: Pilha = vec![("ceu", 0.05, ceu(cx, hz, (sx, sy, 9.0), fase))];
    let mut s = cx.novo();
    for (i, (x, y, l, a)) in [(70.0, 40.0, 80.0, 9.0), (318.0, 58.0, 90.0, 8.0)].into_iter().enumerate() {
        let (x, y) = cx.p(x, y);
        nuvem(&mut s, sd ^ (71 + i as u32), x, y, l * cx.fx, a, [tom(&c.ceu, 3), tom(&c.halo, 0), tom(&c.halo, 1)], fase);
    }
    if !cx.tem("nuvens") {
        s = cx.novo();
    }
    if cx.tem("passaros") {
        passaros(&mut s, cx, sd ^ 5, 250.0 * cx.fx, 70.0 * cx.fy, 12, tom(&c.neve, 0), fase);
    }
    s.rola(cx.leva(3, 192.0, 0.0, 384.0));
    pilha.push(("nuvens", 0.1, s));
    let mut s = cx.novo();
    let longe = [tom(&c.neve, 0), tom(&c.neve, 1), tom(&c.neve, 1), tom(&c.neve, 2), tom(&c.neve, 3)];
    for (i, (x, y, a, b)) in [(40.0, 74.0, 90.0, 90.0), (300.0, 66.0, 100.0, 100.0), (150.0, 92.0, 70.0, 80.0)].into_iter().enumerate() {
        let (x, y) = cx.p(x, y);
        pico(&mut s, sd ^ (i as u32 * 19 + 3), &Pico { x, y, le: a * cx.fx, ld: b * cx.fx, base: 160.0 * cx.fy, neve: 0.3 }, &longe);
    }
    s.rola(cx.leva(4, 192.0, 0.0, 384.0));
    pilha.push(("serra", 0.15, s));
    // Três fileiras de pinheiros: menos tons e menos croma quanto mais longe.
    let filas: [(&str, f32, f32, f32, f32, Vec<u8>); 3] = [
        ("pinhal_longe", 0.28, 140.0, 34.0, 9.0, vec![tom(&c.neve, 0), tom(&c.neve, 0), tom(&c.neve, 1)]),
        ("pinhal_meio", 0.42, 158.0, 52.0, 14.0, vec![tom(&c.verde, 0), tom(&c.verde, 1), tom(&c.verde, 1), tom(&c.telha, 2)]),
        ("pinhal_perto", 0.60, 178.0, 78.0, 23.0, c.verde[..4].to_vec()),
    ];
    for (k, (nome, par, base, alt, passo, cor)) in filas.into_iter().enumerate() {
        let mut s = cx.novo();
        let mut g = Rng::novo(sd ^ (500 + k as u32));
        let vale = |x: f32| if k == 0 { 0.0 } else { (1.0 - ((x / cx.w as f32 - 0.54).abs() * 3.4).min(1.0)) * [0.0, 16.0, 200.0][k] };
        // Construção grande fica ao longe, com o pé escondido pelos pinheiros; a cabana, na clareira.
        let grande = !matches!(cx.marco, "cabana" | "nenhum");
        if k == 1 && grande {
            marcos::desenhar(&mut s, cx, sd, 264.0 * cx.fx, 158.0 * cx.fy, fase, false);
        }
        let mut x = 0.0;
        while x < cx.w as f32 {
            let v = vale(x);
            if v < 60.0 {
                pinho(&mut s, sd ^ g.i(1 << 20) as u32, x, (base + g.r(-2.0, 3.0)) * cx.fy + v * 0.2, alt * g.r(0.72, 1.15) * cx.fy, &cor);
            }
            x += passo * g.r(0.7, 1.3);
        }
        let y0 = (base + 1.0) * cx.fy;
        if k == 2 {
            chao(&mut s, sd ^ 45, &[(0.0, y0), (150.0 * cx.fx, y0 + 5.0), (260.0 * cx.fx, y0 + 5.0), (cx.w as f32, y0)], &c.verde[..4]);
        } else if k == 1 {
            // Campina na sombra das árvores: escura junto delas, com capim mais claro para a frente.
            chao(&mut s, sd ^ 46, &[(0.0, y0), (cx.w as f32, y0)], &[tom(&c.verde, 1), tom(&c.verde, 1), tom(&c.verde, 1), tom(&c.verde, 2)]);
            for x in 0..cx.w as i32 {
                let sombra = y0 + 5.0 * cx.fy + zz_volta(x as f32, 9.0, cx.w, sd ^ 47) * 3.5 * cx.fy;
                (y0 as i32 - 4..sombra as i32).for_each(|y| s.set(x, y, tom(&c.verde, 0)));
            }
        } else {
            for x in 0..cx.w as i32 {
                for y in (y0 + zz_volta(x as f32, 6.0, cx.w, sd ^ k as u32) * 2.0) as i32..cx.h as i32 {
                    s.set(x, y, cor[0]);
                }
            }
        }
        if k == 2 && cx.marco == "cabana" {
            marcos::desenhar(&mut s, cx, sd, 278.0 * cx.fx, 187.0 * cx.fy, fase, false);
        }
        if k >= 1 && cx.tem("riacho") {
            // Clareira com riacho que reflete o céu.
            let ini = 159.0 * cx.fy;
            for y in (y0 as i32 + if k == 2 { 4 } else { 0 })..cx.h as i32 {
                let p = (y as f32 - ini) / (cx.h as f32 - ini);
                let (m, xc) = (4.0 + p.max(0.0).sqrt() * 14.0 + p * 49.0, 206.0 * cx.fx + (p * 5.0).sin() * 14.0);
                for x in (xc - m + zz(y as f32 / 3.0, sd) * 2.0) as i32..(xc + m + zz(y as f32 / 3.0, sd ^ 2) * 2.0) as i32 {
                    let r = hash(x / 7, y, sd ^ 3);
                    let br = r < 0.30 * (1.0 + 0.6 * onda(fase, hash(x / 7, y, sd ^ 4)));
                    s.set(x, y, if br { tom(&c.agua, 4 - (r * 14.0) as i32 % 2) } else { tom(&c.agua, if (x as f32 - xc).abs() > m * 0.72 { 1 } else { 3 }) });
                }
            }
        }
        s.rola(if k == 0 { cx.leva(6, 192.0, 0.0, 384.0) } else { vale_x });
        pilha.push((nome, par, s));
    }
    let mut s = cx.novo();
    let pts = [(0.0, 179.0), (70.0, 182.0), (128.0, 200.0), (170.0, 214.0), (250.0, 216.0), (290.0, 200.0), (340.0, 184.0), (384.0, 179.0)].map(|(x, y)| cx.p(x, y));
    chao(&mut s, sd ^ 40, &pts, &c.verde);
    let mut g = Rng::novo(sd ^ 41);
    for i in 0..12 {
        let x = if i % 2 == 0 { g.r(4.0, 130.0) } else { g.r(280.0, 380.0) } * cx.fx;
        let y = perfil(&pts, x) + g.r(4.0, 14.0);
        let r = g.r(4.0, 9.0);
        pedra(&mut s, sd ^ (700 + i), x, y, r * 1.2, r, &c.rocha);
        bolha(&mut s, sd ^ (720 + i), x - 1.0, y - r * 0.8, r * 0.9, 2.4, &c.verde[1..]);
    }
    for i in 0..if cx.tem("cogumelos") { 9 } else { 0 } {
        // Cogumelos claros, ponto quente do primeiro plano.
        let x = if i % 2 == 0 { g.r(30.0, 130.0) } else { g.r(285.0, 370.0) } * cx.fx;
        let y = perfil(&pts, x) + g.r(6.0, 16.0);
        ret(&mut s, x as i32, y as i32, x as i32 + 2, y as i32 + 5, tom(&c.casca, 3));
        elipse(&mut s, x + 1.0, y, 4.2, 2.8, tom(&c.flor, 3));
        ret(&mut s, x as i32 - 2, y as i32 - 2, x as i32 + 1, y as i32 - 1, tom(&c.flor, 5));
        ret(&mut s, x as i32 - 3, y as i32 + 1, x as i32 + 5, y as i32 + 2, tom(&c.flor, 2));
    }
    s.rola(vale_x);
    pilha.push(("clareira", 0.8, s));
    // Moldura: dois troncos grossos e copa escura no alto.
    let mut s = cx.novo();
    for (k, (x, b, r)) in [(26.0, 212.0, 13.0), (358.0, 214.0, 15.0), (72.0, 196.0, 7.0)].into_iter().enumerate().filter(|_| cx.tem("troncos")) {
        let x = x + cx.entre(30 + k as i32, 0.0, -22.0, 22.0);
        let (x, b) = cx.p(x, b);
        tronco(&mut s, sd ^ (60 + k as u32), &[(x, b, r * 1.35), (x + 2.0, b - 24.0 * cx.fy, r), (x - 3.0, b * 0.45, r * 0.82), (x + 3.0, -8.0, r * 0.72)], &c.casca);
        for sg in [-1.0f32, 1.0] {
            tronco(&mut s, sd ^ 63, &[(x + sg * r * 0.7, b - 6.0, r * 0.5), (x + sg * r * 1.7, b + 3.0, r * 0.2)], &c.casca);
            tronco(&mut s, sd ^ 64, &[(x, b * 0.40, r * 0.4), (x + sg * r * 2.2, b * 0.26, r * 0.25), (x + sg * r * 4.0, b * 0.2, 1.0)], &c.casca);
        }
        moita(&mut s, sd ^ (80 + k as u32), x - r, b + 3.0, r * 0.9, r * 0.6, 3.4, &c.verde);
    }
    for i in 0..if cx.tem("troncos") { 74 } else { 0 } {
        let u = g.f();
        let x = u * cx.w as f32;
        let bordo = ((u - 0.52).abs() * 2.0).powf(1.7);
        let y = g.r(-4.0, 10.0 + 62.0 * bordo) * cx.fy;
        let sw = onda(fase, i as f32 * 0.07) * 0.8;
        bolha(&mut s, sd ^ (800 + i), x + sw, y, g.r(8.0, 13.0), g.r(5.0, 8.0), if y < 20.0 * bordo * cx.fy + 4.0 { &c.verde[..3] } else { &c.verde[..4] });
    }
    let voa = if cx.hora == Hora::Noite { [tom(&c.luz, 0), tom(&c.luz, 1)] } else { [tom(&c.verde, 3), tom(&c.verde, 4)] };
    if cx.tem("petalas") {
        petalas(&mut s, sd ^ 33, 5, (90.0 * cx.fx, 30.0 * cx.fy, 340.0 * cx.fx, 110.0 * cx.fy), (-50.0 * cx.fx, 90.0 * cx.fy), &voa, fase);
    }
    pilha.push(("moldura", 1.0, s));
    pilha
}

// ---------------------------------------------------------------- costa

fn costa(cx: &Ctx, fase: f32) -> Pilha {
    let (c, sd) = (&cx.c, cx.seed);
    let hz = (124.0 * cx.fy) as i32;
    let (sx, sy) = cx.astro(118.0, 40.0);
    let cabo = cx.leva(2, 300.0, 96.0, 306.0);
    let mut pilha: Pilha = vec![("ceu", 0.05, ceu(cx, hz as f32, (sx, sy, 9.5), fase))];
    let mut s = cx.novo();
    for (i, (x, y, l, a)) in [(52.0, 86.0, 92.0, 15.0), (214.0, 72.0, 104.0, 13.0), (338.0, 44.0, 84.0, 11.0), (168.0, 104.0, 70.0, 7.0)].into_iter().enumerate() {
        let (x, y) = cx.p(x, y);
        nuvem(&mut s, sd ^ (71 + i as u32), x, y, l * cx.fx, a * cx.fy, [tom(&c.ceu, 2), tom(&c.halo, 0), tom(&c.halo, 1)], fase);
    }
    if !cx.tem("nuvens") {
        s = cx.novo();
    }
    if cx.tem("passaros") {
        passaros(&mut s, cx, sd ^ 5, 180.0 * cx.fx, 52.0 * cx.fy, 12, tom(&c.neve, 0), fase);
    }
    s.rola(cx.leva(3, 192.0, 0.0, 384.0));
    pilha.push(("nuvens", 0.1, s));
    let mut s = cx.novo();
    let ilha = [tom(&c.neve, 0), tom(&c.neve, 0), tom(&c.neve, 1), tom(&c.neve, 1), tom(&c.neve, 2)];
    for (i, (x, y, a, b)) in [(36.0, 104.0, 60.0, 74.0), (92.0, 112.0, 40.0, 50.0), (196.0, 114.0, 34.0, 46.0)].into_iter().enumerate().filter(|_| cx.tem("ilhas")) {
        let (x, y) = cx.p(x, y);
        pico(&mut s, sd ^ (i as u32 + 40), &Pico { x, y, le: a * cx.fx, ld: b * cx.fx, base: hz as f32 + 1.0, neve: 0.2 }, &ilha);
    }
    s.rola(cx.leva(4, 192.0, 0.0, 384.0));
    pilha.push(("ilhas", 0.2, s));
    let mut s = cx.novo();
    let (x, y) = cx.p(168.0, 92.0);
    let tem_agulhas = cx.tem("agulhas");
    agulha(&mut s, sd ^ 51, x, y, 132.0 * cx.fy, 5.0, 15.0 * cx.fx, &c.rocha);
    let (x, y) = cx.p(194.0, 108.0);
    agulha(&mut s, sd ^ 52, x, y, 132.0 * cx.fy, 4.0, 9.0 * cx.fx, &c.rocha);
    for (i, (x, y)) in [(166.0, 93.0), (160.0, 101.0), (173.0, 100.0), (193.0, 108.0)].into_iter().enumerate() {
        let (x, y) = cx.p(x, y);
        bolha(&mut s, sd ^ (53 + i as u32), x, y, 5.0, 2.8, &c.verde);
    }
    if !tem_agulhas {
        s = cx.novo();
    }
    let anda = cx.leva(6, 180.0, 0.0, 384.0);
    s.rola(anda);
    let fundo = { let mut f = compor(cx.w, cx.h, &pilha); por_cima(&mut f, &s); f };
    pilha.push(("mar", 0.3, agua(cx, &fundo, &|i| cx.luma(i), hz, sx, fase)));
    // Espuma ao pé das agulhas.
    for (x, l) in [(168.0, 19.0), (194.0, 12.0)].into_iter().filter(|_| tem_agulhas) {
        let m = l + onda(fase, x * 0.01) * 1.6;
        let x = x + anda as f32 / cx.fx;
        ret(&mut s, (x * cx.fx - m) as i32, (131.0 * cx.fy) as i32, (x * cx.fx + m) as i32, (131.0 * cx.fy) as i32 + 2, tom(&c.agua, 4));
        ret(&mut s, (x * cx.fx - m - 4.0) as i32, (134.0 * cx.fy) as i32, (x * cx.fx + m - 3.0) as i32, (134.0 * cx.fy) as i32 + 1, tom(&c.halo, 1));
    }
    pilha.push(("agulhas", 0.4, s));
    // Promontório com o marco no alto.
    let mut s = cx.novo();
    let pts = [(212.0, 220.0), (222.0, 180.0), (232.0, 146.0), (241.0, 118.0), (249.0, 110.0), (330.0, 106.0), (346.0, 110.0), (360.0, 126.0), (372.0, 164.0), (383.0, 220.0)].map(|(x, y)| cx.p(x, y));
    for x in pts[0].0 as i32..cx.w as i32 {
        for y in perfil(&pts, x as f32) as i32 + 2..cx.h as i32 {
            s.set(x, y, tom(&c.rocha, 0));
        }
    }
    let mut g = Rng::novo(sd ^ 91);
    let (mut y, mut j) = (112.0 * cx.fy, 0);
    while y < cx.h as f32 + 8.0 {
        let mut x = pts[0].0 + g.r(0.0, 6.0);
        while x < cx.w as f32 + 8.0 {
            let (rx, ry) = (g.r(6.0, 10.0), g.r(8.0, 13.0));
            if y - ry * 0.5 > perfil(&pts, x) {
                pedra(&mut s, sd ^ (600 + j), x, y + g.r(-3.0, 3.0), rx, ry, if x > 330.0 * cx.fx { &c.rocha[..4] } else { &c.rocha });
                if noise(x / 24.0, y / 16.0, sd ^ 5) > 0.66 {
                    moita(&mut s, sd ^ (900 + j), x, y, rx * 1.4, 7.0, 3.3, &c.verde);
                }
            }
            j += 1;
            x += rx * 1.7;
        }
        y += 12.0;
    }
    for i in 0..24 {
        let x = (244.0 + i as f32 * 4.9) * cx.fx;
        moita(&mut s, sd ^ (950 + i), x, perfil(&pts, x) + 7.0, 6.5, g.r(6.0, 9.0), 3.2, &c.verde);
    }
    let (fx, fb) = cx.p(296.0, 107.0);
    marcos::desenhar(&mut s, cx, sd, fx, fb, fase, false);
    if cx.marco == "farol" && cx.tem("casa") {
        // Casa do faroleiro.
        let (hx, hy) = cx.p(328.0, 108.0);
        marcos::casa(&mut s, cx, hx, hy);
    }
    s.rola(cabo);
    pilha.push(("promontorio", 0.7, s));
    // Praia, espuma que avança e palmeiras.
    let mut s = cx.novo();
    for y in (178.0 * cx.fy) as i32..cx.h as i32 {
        for x in 0..cx.w as i32 {
            let xf = x as f32 / cx.fx;
            // A linha da água dá a volta: desce diante do promontório e sobe de novo.
            let v = xf / 384.0 * TAU;
            let b = (195.0 - 11.0 * v.cos() + (v * 3.0).sin() * 2.6 + zz_volta(x as f32, 6.0, cx.w, sd) * 1.2 + onda(fase, xf / 128.0) * 2.0) * cx.fy;
            let p = y as f32 - b;
            let v = if p < 0.0 { 0 } else if p < 2.0 { tom(&c.halo, 2) } else if p < 3.5 { tom(&c.agua, 4) } else if p < 8.0 { tom(&c.areia, 2) } else if hash(x / 5, y, sd) < 0.10 { tom(&c.areia, 2) } else { tom(&c.areia, if hash(x / 7, y / 2, sd ^ 1) < 0.16 { 4 } else { 3 }) };
            s.set(x, y, v);
        }
    }
    for i in 0..7 {
        let (x, y) = (g.r(10.0, 200.0) * cx.fx, g.r(203.0, 214.0) * cx.fy);
        pedra(&mut s, sd ^ (1000 + i), x, y, g.r(3.0, 6.0), g.r(2.5, 4.5), &c.rocha);
    }
    for (i, (x, b, a, inc)) in [(30.0, 212.0, 104.0, 26.0), (64.0, 214.0, 78.0, -16.0), (12.0, 214.0, 70.0, -14.0)].into_iter().enumerate().filter(|_| cx.tem("palmeiras")) {
        let (x, b) = cx.p(x, b);
        elipse(&mut s, x + 6.0, b, 9.0, 2.0, tom(&c.areia, 1));
        palmeira(&mut s, cx, sd ^ (1100 + i as u32), x, b, a * cx.fy, inc * cx.fx, fase);
    }
    for i in 0..5 {
        moita(&mut s, sd ^ (1200 + i), (4.0 + i as f32 * 15.0) * cx.fx, cx.h as f32 + 2.0, 9.0, 9.0, 3.6, &c.verde);
    }
    s.rola(cabo);
    pilha.push(("praia", 1.0, s));
    pilha
}

// ---------------------------------------------------------------- deserto

fn deserto(cx: &Ctx, fase: f32) -> Pilha {
    let (c, sd) = (&cx.c, cx.seed);
    let hz = 150.0 * cx.fy;
    let (sx, sy) = cx.astro(108.0, 48.0);
    let mut pilha: Pilha = vec![("ceu", 0.05, ceu(cx, hz, (sx, sy, 13.0), fase))];
    let mut s = cx.novo();
    for (i, (x, y, l, a)) in [(260.0, 46.0, 110.0, 6.0), (60.0, 84.0, 80.0, 5.0), (340.0, 74.0, 70.0, 5.0)].into_iter().enumerate() {
        let (x, y) = cx.p(x, y);
        nuvem(&mut s, sd ^ (71 + i as u32), x, y, l * cx.fx, a, [tom(&c.ceu, 3), tom(&c.halo, 0), tom(&c.halo, 1)], fase);
    }
    if !cx.tem("nuvens") {
        s = cx.novo();
    }
    if cx.tem("passaros") {
        passaros(&mut s, cx, sd ^ 5, 230.0 * cx.fx, 66.0 * cx.fy, 7, tom(&c.areia, 0), fase);
    }
    s.rola(cx.leva(3, 192.0, 0.0, 384.0));
    pilha.push(("nuvens", 0.1, s));
    let mut s = cx.novo();
    let longe = [tom(&c.neve, 1), tom(&c.neve, 1), tom(&c.neve, 2), tom(&c.neve, 2)];
    for (i, (x, t, m)) in [(24.0, 116.0, 30.0), (86.0, 124.0, 18.0), (206.0, 112.0, 26.0), (372.0, 118.0, 30.0)].into_iter().enumerate().filter(|_| cx.tem("mesas")) {
        let t = t + cx.entre(30 + i as i32, 0.0, -10.0, 14.0);
        let (x, t) = cx.p(x, t);
        mesa(&mut s, sd ^ (30 + i as u32), x, t, 156.0 * cx.fy, m * cx.fx, &longe);
    }
    s.rola(cx.leva(4, 192.0, 0.0, 384.0));
    pilha.push(("mesas_longe", 0.18, s));
    let mut s = cx.novo();
    for (i, (x, t, m)) in [(292.0, 62.0, 34.0), (344.0, 86.0, 16.0), (150.0, 98.0, 15.0), (242.0, 100.0, 9.0)].into_iter().enumerate().filter(|_| cx.tem("mesas")) {
        let t = t + cx.entre(40 + i as i32, 0.0, -14.0, 22.0);
        let (x, t) = cx.p(x, t);
        mesa(&mut s, sd ^ (40 + i as u32), x, t, 170.0 * cx.fy, m * cx.fx, &c.areia[..4]);
    }
    s.rola(cx.leva(5, 292.0, 20.0, 364.0));
    pilha.push(("mesas", 0.32, s));
    let q = |l: &[(f32, f32)]| -> Vec<(f32, f32)> { l.iter().map(|&(x, y)| cx.p(x, y)).collect() };
    let mut s = cx.novo();
    marcos::desenhar(&mut s, cx, sd, 196.0 * cx.fx, 156.0 * cx.fy, fase, false);
    duna(&mut s, sd ^ 50, &q(&[(0.0, 156.0), (56.0, 141.0), (120.0, 158.0), (190.0, 150.0), (236.0, 160.0), (310.0, 149.0), (384.0, 156.0)]), &[tom(&c.areia, 1), tom(&c.areia, 2), tom(&c.areia, 2), tom(&c.areia, 3), tom(&c.areia, 4)]);
    s.rola(cx.leva(6, 196.0, 96.0, 288.0));
    pilha.push(("dunas_longe", 0.45, s));
    let mut s = cx.novo();
    duna(&mut s, sd ^ 51, &q(&[(0.0, 174.0), (40.0, 170.0), (128.0, 188.0), (214.0, 164.0), (300.0, 186.0), (384.0, 174.0)]), &c.areia);
    for (i, (x, y, a)) in [(238.0, 172.0, 30.0), (262.0, 182.0, 20.0), (30.0, 174.0, 26.0)].into_iter().enumerate().filter(|_| cx.tem("cactos")) {
        let (x, y) = cx.p(x, y);
        elipse(&mut s, x + a * 0.3, y, a * 0.42, 1.6, tom(&c.areia, 0));
        cacto(&mut s, x, y, a, &c.verde);
        pedra(&mut s, sd ^ (90 + i as u32), x - 8.0, y + 1.0, 4.0, 3.0, &c.areia[..4]);
    }
    s.rola(cx.leva(8, 192.0, 0.0, 384.0));
    pilha.push(("dunas", 0.65, s));
    let mut s = cx.novo();
    let pts = q(&[(0.0, 189.0), (50.0, 186.0), (110.0, 200.0), (180.0, 212.0), (260.0, 206.0), (330.0, 190.0), (384.0, 189.0)]);
    duna(&mut s, sd ^ 52, &pts, &c.areia);
    let mut g = Rng::novo(sd ^ 53);
    for i in 0..if cx.tem("pedras") { 11 } else { 0 } {
        let x = if i % 3 == 0 { g.r(280.0, 380.0) } else { g.r(0.0, 120.0) } * cx.fx;
        let r = g.r(3.0, 9.0);
        elipse(&mut s, x + r * 0.7, perfil(&pts, x) + 9.0 + r * 0.7, r * 1.5, r * 0.34, tom(&c.areia, 0));
        pedra(&mut s, sd ^ (700 + i), x, perfil(&pts, x) + 9.0, r * 1.2, r, &[tom(&c.areia, 0), tom(&c.areia, 0), tom(&c.areia, 1), tom(&c.areia, 2), tom(&c.areia, 3)]);
    }
    for (x, y, a) in [(346.0, 200.0, 74.0), (22.0, 204.0, 58.0)].into_iter().filter(|_| cx.tem("cactos")) {
        let (x, y) = cx.p(x, y);
        elipse(&mut s, x + a * 0.32, y, a * 0.4, 2.6, tom(&c.areia, 0));
        cacto(&mut s, x, y, a * cx.fy, &c.verde);
        s.set((x - a * 0.27) as i32, (y - a * 0.74 * cx.fy) as i32, tom(&c.flor, 4));
        ret(&mut s, x as i32 - 1, (y - a * cx.fy) as i32 - 2, x as i32 + 2, (y - a * cx.fy) as i32, tom(&c.flor, 3));
    }
    for i in 0..9 {
        // Capim seco.
        let x = g.r(0.0, 384.0) * cx.fx;
        let y = perfil(&pts, x) + g.r(5.0, 16.0);
        for k in -3..=3i32 {
            linha(&mut s, x, y, x + k as f32 * 1.6 + onda(fase, i as f32 * 0.1) * 0.6, y - 6.0 + k.abs() as f32, tom(&c.casca, if k < 0 { 3 } else { 1 }));
        }
    }
    if cx.tem("petalas") {
        petalas(&mut s, sd ^ 33, 4, (150.0 * cx.fx, 110.0 * cx.fy, 380.0 * cx.fx, 190.0 * cx.fy), (-120.0 * cx.fx, 14.0 * cx.fy), &[tom(&c.areia, 4), tom(&c.areia, 3)], fase);
    }
    s.rola(cx.leva(9, 0.0, -60.0, 60.0));
    pilha.push(("primeiro_plano", 1.0, s));
    pilha
}

// ---------------------------------------------------------------- ruínas

fn ruinas(cx: &Ctx, fase: f32) -> Pilha {
    let (c, sd) = (&cx.c, cx.seed);
    let hz = 146.0 * cx.fy;
    let (sx, sy) = cx.astro(250.0, 44.0);
    let templo = cx.leva(2, 196.0, 134.0, 250.0);
    let copa = cx.copa();
    let mut pilha: Pilha = vec![("ceu", 0.05, ceu(cx, hz, (sx, sy, 9.0), fase))];
    let mut s = cx.novo();
    for (i, (x, y, l, a)) in [(320.0, 74.0, 90.0, 8.0), (120.0, 40.0, 80.0, 7.0), (200.0, 92.0, 90.0, 6.0)].into_iter().enumerate() {
        let (x, y) = cx.p(x, y);
        nuvem(&mut s, sd ^ (71 + i as u32), x, y, l * cx.fx, a, [tom(&c.ceu, 2), tom(&c.ceu, 3), tom(&c.halo, 0)], fase);
    }
    if !cx.tem("nuvens") {
        s = cx.novo();
    }
    if cx.tem("passaros") {
        passaros(&mut s, cx, sd ^ 5, 300.0 * cx.fx, 62.0 * cx.fy, 16, tom(&c.neve, 0), fase);
    }
    s.rola(cx.leva(3, 192.0, 0.0, 384.0));
    pilha.push(("nuvens", 0.1, s));
    let mut s = cx.novo();
    let longe = [tom(&c.neve, 0), tom(&c.neve, 1), tom(&c.neve, 1), tom(&c.neve, 2), tom(&c.neve, 3)];
    for (i, (x, y, a, b)) in [(30.0, 88.0, 80.0, 90.0), (350.0, 78.0, 100.0, 80.0), (210.0, 98.0, 80.0, 90.0)].into_iter().enumerate() {
        let (x, y) = cx.p(x, y);
        pico(&mut s, sd ^ (i as u32 * 23 + 3), &Pico { x, y, le: a * cx.fx, ld: b * cx.fx, base: 162.0 * cx.fy, neve: 0.35 }, &longe);
    }
    s.rola(cx.leva(4, 192.0, 0.0, 384.0));
    pilha.push(("serra", 0.18, s));
    // Aqueduto distante, em dois tons.
    let mut s = cx.novo();
    let (ay, ab) = (112.0 * cx.fy, 162.0 * cx.fy);
    for x in 0..if cx.tem("aqueduto") { cx.w as i32 } else { 0 } {
        let xf = x as f32 / cx.fx;
        if (118.0..146.0).contains(&xf) || !(5.0..=330.0).contains(&xf) { continue; }
        for y in ay as i32..ab as i32 {
            let v = (xf.rem_euclid(26.0) - 13.0) / 9.0;
            let arco = y as f32 > ay + 9.0 + (1.0 - (1.0 - v * v).max(0.0).sqrt()) * 9.0 && v.abs() < 1.0;
            if !arco {
                let k = if y as f32 - ay < 2.0 { 2 } else if v > 1.1 || (y % 5 == 0) { 0 } else { 1 };
                s.set(x, y, tom(&c.neve, k));
            }
        }
    }
    let mut g = Rng::novo(sd ^ 41);
    for i in 0..34 {
        bolha(&mut s, sd ^ (300 + i), (i as f32 * 11.8 + g.r(-3.0, 3.0)) * cx.fx, 160.0 * cx.fy + g.r(-3.0, 4.0), g.r(6.0, 10.0), g.r(4.0, 6.5), &[tom(&c.verde, 0), tom(&c.verde, 1), tom(&c.verde, 1), tom(&c.telha, 2)]);
    }
    ret(&mut s, 0, (162.0 * cx.fy) as i32, cx.w as i32, cx.h as i32, tom(&c.verde, 0));
    s.rola(cx.leva(5, 192.0, 0.0, 384.0));
    pilha.push(("aqueduto", 0.35, s));
    // Templo quebrado.
    let mut s = cx.novo();
    let pts = [(0.0, 177.0), (90.0, 168.0), (180.0, 164.0), (300.0, 168.0), (384.0, 177.0)].map(|(x, y)| cx.p(x, y));
    chao(&mut s, sd ^ 42, &pts, &c.verde);
    let base = 170.0 * cx.fy;
    // Outro marco toma o lugar do templo quebrado.
    let quebrado = cx.marco == "templo";
    if !quebrado {
        marcos::desenhar(&mut s, cx, sd, 196.0 * cx.fx, base + 2.0, fase, false);
    }
    for k in 0..if quebrado { 4 } else { 0 } {
        let m = (92.0 - k as f32 * 5.0) * cx.fx;
        let y = base as i32 + 8 - k * 4;
        ret(&mut s, (196.0 * cx.fx - m) as i32, y, (196.0 * cx.fx + m) as i32, y + 4, tom(&c.rocha, 2));
        ret(&mut s, (196.0 * cx.fx - m) as i32, y, (196.0 * cx.fx + m) as i32, y + 1, tom(&c.rocha, 4));
        ret(&mut s, (196.0 * cx.fx + m * 0.5) as i32, y + 1, (196.0 * cx.fx + m) as i32, y + 4, tom(&c.rocha, 1));
        for j in 0..18 {
            let x = (196.0 * cx.fx - m + j as f32 * m / 9.0) as i32 + k % 2 * 4;
            ret(&mut s, x, y + 1, x + 1, y + 4, tom(&c.rocha, 1));
        }
    }
    let yb = base - 4.0;
    for (i, (x, a, qb)) in [(126.0, 76.0, false), (152.0, 76.0, false), (178.0, 76.0, false), (204.0, 48.0, true), (232.0, 62.0, true), (262.0, 28.0, true)].into_iter().enumerate().filter(|_| quebrado) {
        coluna(&mut s, sd ^ (60 + i as u32), x * cx.fx, yb, a * cx.fy, 6.0, qb, &c.rocha);
    }
    // Arquitrave sobre as três colunas inteiras, com quebra à direita.
    let (tx0, tx1, ty) = ((114.0 * cx.fx) as i32, (196.0 * cx.fx) as i32, (yb - 76.0 * cx.fy) as i32);
    for y in ty - 13..if quebrado { ty } else { ty - 13 } {
        for x in tx0..tx1 {
            if x > tx1 - 12 && zz(y as f32 / 2.5, sd) * 6.0 + 6.0 < (x - tx1 + 12) as f32 { continue; }
            let p = y - ty + 13;
            let k = if p < 2 { 4 } else if p == 2 { 1 } else if p < 9 { if (x - tx0) % 9 < 3 { 2 } else { 3 } } else if p == 9 { 1 } else { 2 };
            s.set(x, y, tom(&c.rocha, if x > tx0 + (tx1 - tx0) * 3 / 4 { k - 1 } else { k }));
        }
    }
    for i in 0..if quebrado { 20 } else { 0 } {
        // Hera que pende da arquitrave e sobe pelas colunas.
        let x = (112.0 + i as f32 * 4.4) * cx.fx;
        let l = g.r(3.0, 20.0) * if i % 6 == 0 { 1.9 } else { 1.0 };
        let sw = onda(fase, i as f32 * 0.09) * 0.7;
        let mut y = 0.0;
        while y < l {
            bolha(&mut s, sd ^ (1000 + i * 9 + y as u32), x + sw * y / l, ty as f32 - 12.0 + y, 3.2 - y / l * 1.4, 2.4, &c.verde);
            y += 3.0;
        }
    }
    for (i, (x, y, r)) in [(222.0, 172.0, 7.0), (246.0, 168.0, 6.0), (282.0, 176.0, 9.0), (108.0, 178.0, 7.0), (296.0, 180.0, 6.0)].into_iter().enumerate() {
        let (x, y) = cx.p(x, y);
        pedra(&mut s, sd ^ (1300 + i as u32), x, y, r * 1.3, r, &c.rocha);
        bolha(&mut s, sd ^ (1310 + i as u32), x, y + r * 0.6, r * 1.1, 2.8, &c.verde);
    }
    s.rola(templo);
    pilha.push(("templo", 0.65, s));
    let mut s = cx.novo();
    let pts = [(0.0, 187.0), (60.0, 194.0), (130.0, 206.0), (210.0, 212.0), (290.0, 204.0), (340.0, 190.0), (384.0, 187.0)].map(|(x, y)| cx.p(x, y));
    chao(&mut s, sd ^ 43, &pts, &c.verde);
    let (x, y) = cx.p(338.0, 204.0);
    let inteira = cx.tem("coluna");
    if inteira {
        coluna(&mut s, sd ^ 81, x, y, 116.0 * cx.fy, 12.0, true, &c.rocha);
    }
    for i in 0..if inteira { 15 } else { 0 } {
        let t = i as f32 / 14.0;
        bolha(&mut s, sd ^ (1400 + i), x + (t * 11.0).sin() * 11.0, y - t * 104.0 * cx.fy, 5.0 - t * 1.6, 3.4, &c.verde);
    }
    // Tambor de coluna tombado.
    let (tx, tyy) = cx.p(66.0, 198.0);
    for ix in -26..if inteira { 26i32 } else { -26 } {
        for iy in -10..=10i32 {
            let v = iy as f32 / 10.0;
            let mut k = if v < -0.55 { 4 } else if v < 0.0 { 3 } else if v < 0.5 { 2 } else { 1 };
            if (iy + 40) % 4 == 0 { k -= 1 }
            if (ix + 60) % 17 == 0 { k = 0 }
            s.set(tx as i32 + ix, tyy as i32 + iy + ix / 14, tom(&c.rocha, k));
        }
    }
    for (r, k) in [(10.5, 0), (9.6, 4), (8.0, 2), (6.4, 3), (2.4, 1)].into_iter().filter(|_| inteira) {
        elipse(&mut s, tx - 26.0, tyy - 1.0, r * 0.5, r, tom(&c.rocha, k));
    }
    for i in 0..13 {
        let x = if i < 8 { i as f32 * 15.0 } else { 296.0 + (i - 8) as f32 * 20.0 } * cx.fx;
        moita(&mut s, sd ^ (1500 + i), x, perfil(&pts, x) + 15.0, g.r(8.0, 12.0), g.r(7.0, 11.0), 3.8, &c.verde);
    }
    let nos: Vec<No> = [(10.0, 206.0, 7.0), (14.0, 180.0, 5.0), (22.0, 156.0, 4.4), (20.0, 134.0, 3.6), (30.0, 112.0, 2.6), (34.0, 96.0, 1.6)].iter().map(|&(x, y, r)| (x * cx.fx, y * cx.fy, r)).collect();
    match cx.arvore {
        "nenhuma" => {}
        "pinheiro" => {
            for (i, (x, y, a)) in [(40.0, 196.0, 96.0), (14.0, 204.0, 128.0)].into_iter().enumerate() {
                let (x, y) = cx.p(x, y);
                pinho(&mut s, sd ^ (82 + i as u32), x, y, a * cx.fy, &c.verde[..4]);
            }
        }
        _ => tronco(&mut s, sd ^ 82, &nos, &c.casca),
    }
    let folhas = matches!(cx.arvore, "cerejeira" | "carvalho");
    if !matches!(cx.arvore, "nenhuma" | "pinheiro") {
        for (i, l) in [[(24.0, 122.0, 2.0), (42.0, 112.0, 1.4), (58.0, 108.0, 0.8)], [(21.0, 142.0, 2.0), (6.0, 128.0, 1.3), (-6.0, 122.0, 0.7)]].iter().enumerate() {
            tronco(&mut s, sd ^ (83 + i as u32), &l.map(|(x, y, r)| (x * cx.fx, y * cx.fy, r)), &c.casca);
        }
    }
    // Copa no alto, com o tronco à mostra embaixo.
    for (i, (x, y, l, e)) in [(4.0, 116.0, 26.0, 5.0), (60.0, 104.0, 26.0, 5.0), (38.0, 82.0, 34.0, 6.0), (14.0, 92.0, 30.0, 6.0), (30.0, 100.0, 34.0, 6.0), (50.0, 92.0, 28.0, 5.5)].into_iter().enumerate().filter(|_| folhas) {
        let (x, y) = cx.p(x, y);
        let sw = onda(fase, i as f32 * 0.2) * 0.8;
        cacho(&mut s, sd ^ (1600 + i as u32), &Cacho { x: x + sw, y, comp: l, esp: e, ang: -0.22 }, &copa);
    }
    if folhas && cx.tem("petalas") {
        petalas(&mut s, sd ^ 33, 5, (30.0 * cx.fx, 60.0 * cx.fy, 330.0 * cx.fx, 120.0 * cx.fy), (70.0 * cx.fx, 90.0 * cx.fy), &[copa[4], copa[5]], fase);
    }
    s.rola(templo);
    pilha.push(("primeiro_plano", 1.0, s));
    pilha
}
