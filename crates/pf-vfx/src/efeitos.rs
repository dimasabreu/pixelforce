//! Os efeitos prontos. Cada um desenha um quadro a partir de `t`; medidas em quadro de 64 px.
use crate::base::*;
use crate::pincel::*;
use crate::{chama::{chama, chama_para}, corte::corte, orbe::orbe, rampas, FxOpt};
use pf_core::{Anim, AnimEvent, Frame, Palette, Res};

pub struct Cena<'a> {
    s: &'a mut Tela,
    r: &'a [u8],
    /// Loop: fase i/n. Tomada única: progresso i/(n-1).
    t: f32,
    /// Escala (1 = 64 px).
    e: f32,
    seed: u32,
    /// Para onde o golpe vai, em graus: 0 = direita, 90 = baixo. O projétil não olha para isto: o papel dele já gira.
    giro: f32,
}

pub struct Def {
    pub nome: &'static str,
    pub desc: &'static str,
    pub rampa: &'static str,
    /// Duração de cada quadro na contagem padrão.
    pub ms: &'static [u32],
    pub looped: bool,
    pub pivo: (f32, f32),
    /// (nome, t, x, y)
    pub evento: Option<(&'static str, f32, f32, f32)>,
    f: fn(&mut Cena),
}

macro_rules! def {
    ($n:ident, $r:expr, $ms:expr, $l:expr, $p:expr, $ev:expr, $d:expr) => {
        Def { nome: stringify!($n), desc: $d, rampa: $r, ms: $ms, looped: $l, pivo: $p, evento: $ev, f: $n }
    };
}

const MEIO: (f32, f32) = (32.0, 32.0);
/// Chão padrão. Efeitos com chão próprio declaram o seu, para apoiar no pé do personagem.
const CHAO: (f32, f32) = (32.0, 56.0);

pub const TABELA: &[Def] = &[
    def!(fogo_conjurar, "fogo", &[70, 70, 70, 70, 70, 70, 70, 70, 60, 90], false, (32.0, 44.0), Some(("projetil", 1.0, 32.0, 36.0)), "brasas convergem, a chama acende, cresce e dispara"),
    def!(fogo_projetil, "fogo", &[60; 8], true, MEIO, None, "bola de fogo com cauda de línguas, em voo"),
    def!(fogo_impacto, "fogo", &[50, 60, 70, 70, 70, 80, 80, 80, 90, 90], false, MEIO, Some(("impacto", 0.0, 32.0, 32.0)), "explosão: clarão, bolas de fogo que abrem buracos e viram fumaça e brasa"),
    def!(gelo_conjurar, "gelo", &[70, 70, 70, 70, 70, 70, 70, 60, 60, 90], false, MEIO, Some(("projetil", 1.0, 32.0, 32.0)), "lascas giram para o centro e montam um cristal"),
    def!(gelo_projetil, "gelo", &[60; 8], true, MEIO, None, "lança de gelo facetada com rastro de lascas"),
    def!(gelo_impacto, "gelo", &[50, 50, 60, 90, 90, 80, 60, 60, 70, 80, 80, 90], false, (32.0, 57.0), Some(("impacto", 0.18, 32.0, 50.0)), "cristais brotam do chão, brilham e se estilhaçam"),
    def!(raio_conjurar, "raio", &[60, 60, 60, 60, 60, 60, 60, 60, 60, 80], false, MEIO, Some(("projetil", 1.0, 32.0, 32.0)), "arcos elétricos alimentam uma esfera"),
    def!(raio_projetil, "raio", &[50; 6], true, MEIO, None, "raio em ziguezague com ponta brilhante"),
    def!(raio_impacto, "raio", &[50, 50, 60, 60, 60, 60, 70, 70, 80, 90], false, (32.0, 55.0), Some(("impacto", 0.12, 32.0, 55.0)), "descarga desce com ramos, repica e espalha faíscas no chão"),
    def!(aura_loop, "aura", &[80; 10], true, (32.0, 52.0), None, "círculo no chão em perspectiva com luz e partículas subindo"),
    def!(aura_cura, "aura", &[70; 12], false, (32.0, 53.0), Some(("impacto", 0.45, 32.0, 40.0)), "cura: anel se abre, fitas sobem em espiral e cruzes aparecem"),
    def!(escudo, "arcano", &[80; 9], true, CHAO, None, "redoma de energia com brilho correndo pela borda"),
    def!(arcano_projetil, "arcano", &[60; 8], true, MEIO, None, "orbe arcano com cauda e fitas em hélice"),
    def!(arcano_impacto, "arcano", &[50, 50, 60, 70, 70, 70, 80, 80, 90], false, MEIO, Some(("impacto", 0.0, 32.0, 32.0)), "estouro arcano: clarão, anel que se parte e estilhaços"),
    def!(corte_horizontal, "aco", &[50, 50, 70, 50, 50, 60, 60], false, CHAO, Some(("golpe", 0.17, 56.0, 36.0)), "rastro de golpe horizontal, em perspectiva"),
    def!(corte_diagonal, "aco", &[50, 50, 70, 50, 50, 60, 60], false, CHAO, Some(("golpe", 0.17, 52.0, 34.0)), "rastro de golpe de cima para baixo"),
    def!(estocada, "aco", &[50, 60, 60, 50, 50, 60, 60], false, CHAO, Some(("golpe", 0.17, 60.0, 32.0)), "estocada reta com choque na ponta"),
    def!(impacto, "fogo", &[50, 60, 60, 60, 60, 70], false, MEIO, Some(("impacto", 0.0, 32.0, 32.0)), "faísca de acerto em estrela"),
    def!(poeira, "fumaca", &[50, 60, 70, 70, 80, 80, 90, 90], false, (32.0, 57.0), Some(("impacto", 0.0, 32.0, 56.0)), "poeira de pisada ou aterrissagem"),
    def!(fumaca, "fumaca", &[90; 10], true, (32.0, 59.0), None, "coluna de fumaça que sobe e se desfaz"),
];

pub fn render(nome: &str, pal: &mut Palette, opt: &FxOpt) -> Res<Anim> {
    let d = TABELA.iter().find(|d| d.nome == nome).ok_or_else(|| {
        let l: Vec<&str> = TABELA.iter().map(|d| d.nome).collect();
        format!("efeito desconhecido: {nome} (use {})", l.join(", "))
    })?;
    if !(16..=512).contains(&opt.size) {
        return Err(format!("tamanho de quadro invalido: {} (use de 16 a 512)", opt.size));
    }
    let n = opt.frames.unwrap_or(d.ms.len());
    if !(1..=120).contains(&n) {
        return Err(format!("numero de quadros invalido: {n} (use de 1 a 120)"));
    }
    let k = rampas::garantir(pal, opt.rampa.as_deref().unwrap_or(d.rampa))?;
    let r = pal.ramps[k].idx.clone();
    let e = opt.size as f32 / 64.0;
    // Os efeitos somam deslocamentos à semente; reduzida, nunca estoura o u32.
    let seed = opt.seed % 1_000_003;
    let quadros = (0..n)
        .map(|i| {
            let t = if d.looped { i as f32 / n as f32 } else { i as f32 / (n.max(2) - 1) as f32 };
            let reta = nome.ends_with("_projetil") || nome == "estocada";
            let mut s = Tela::nova(opt.size, opt.size, if reta { opt.giro } else { 0.0 });
            (d.f)(&mut Cena { s: &mut s, r: &r, t, e, seed, giro: opt.giro });
            let s = s.s;
            // Mudar a contagem de quadros conserva a duração total.
            let ms = d.ms[i * d.ms.len() / n] as f32 * d.ms.len() as f32 / n as f32;
            Frame { sprite: s, ms: (ms.round() as u32).clamp(20, 240) }
        })
        .collect();
    let px = |v: f32| (v * e).round() as i32;
    let events = d
        .evento
        .iter()
        .map(|&(evento, t, x, y)| {
            // O golpe acerta para o lado em que ele vai, contado do meio do quadro.
            let ([x, y], q) = if evento == "golpe" { (Tela::nova(64, 64, opt.giro).em([x, y]), 1) } else { ([x, y], 0) };
            AnimEvent { frame: ((t * (n - 1) as f32).round() as usize).min(n - 1), name: evento.into(), x: px(x).min(opt.size as i32 - q), y: px(y).min(opt.size as i32 - q) }
        })
        .collect();
    Ok(Anim { name: nome.into(), frames: quadros, looped: d.looped, events, pivot: (px(d.pivo.0), px(d.pivo.1)), speed_px_s: 0.0, source: "procedural (pf-vfx)".into() })
}

/// Interpola quadros-chave (t, valor).
fn chave(t: f32, ks: &[(f32, f32)]) -> f32 {
    for w in ks.windows(2) {
        if t <= w[1].0 {
            return lerp(w[0].1, w[1].1, ((t - w[0].0) / (w[1].0 - w[0].0).max(1e-4)).clamp(0.0, 1.0));
        }
    }
    ks.last().map_or(0.0, |k| k.1)
}
/// Sai rápido e freia.
fn freia(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}
/// Passa um pouco do alvo e volta (estalo).
fn estalo(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 + 2.4 * (t - 1.0).powi(3) + 1.4 * (t - 1.0).powi(2)
}

impl Cena<'_> {
    /// Limpeza com limiar em pixels de um quadro de 64: some o mesmo detalhe em qualquer
    /// tamanho, em vez de apagar formas inteiras nos quadros pequenos.
    fn limpa(&mut self, minimo: u32) {
        limpar(self.s, ((minimo as f32 * self.e * self.e).round() as u32).max(2));
    }
    fn c(&self, k: i32, de: usize) -> u8 {
        tom(self.r, k.clamp(0, de as i32 - 1) as usize, de)
    }
    /// Centelhas radiais com gravidade: cabeça clara, cauda na direção de onde veio.
    fn centelhas(&mut self, o: (f32, f32), n: i32, alcance: f32, abre: (f32, f32), grav: f32, t: f32, de: usize) {
        for j in 0..n {
            let q = sorte(self.seed, 700 + j);
            let vida = 0.62 + 0.38 * sorte(self.seed, 740 + j);
            if t <= 0.0 || t >= vida {
                continue;
            }
            let ang = TAU * lerp(abre.0, abre.1, (j as f32 + 0.5 + 0.6 * (sorte(self.seed, 780 + j) - 0.5)) / n as f32);
            let v = alcance * (0.55 + 0.45 * q);
            let em = |t: f32| [o.0 + v * freia(t) * ang.cos(), o.1 + v * freia(t) * ang.sin() + grav * t * t];
            let p = t / vida;
            let (a, b) = (em((t - 0.09 * (1.0 - p)).max(0.0)), em(t));
            let top = de as i32 - 1;
            let c = self.c(top - (p * (top as f32 + 0.5)) as i32, de);
            risco(self.s, a, b, 0.0, (1.3 * self.e * (1.0 - p)).max(0.3), c);
        }
    }
    /// Clarão em estrela com borda mais escura que o miolo.
    fn clarao(&mut self, x: f32, y: f32, pontas: &[(f32, f32, f32)], miolo: f32, tons: [i32; 3], de: usize) {
        for (i, k) in [1.0, 0.76, 0.52].into_iter().enumerate() {
            let c = self.c(tons[i], de);
            estrela(self.s, x, y, pontas, k, c);
            elipse(self.s, x, y, miolo * (0.55 + 0.45 * k), miolo * (0.55 + 0.45 * k), c);
        }
    }
}

fn pontas(n: i32, gira: f32, longa: f32, curta: f32, larg: f32, seed: u32) -> Vec<(f32, f32, f32)> {
    (0..n)
        .map(|j| {
            let l = if j % 2 == 0 { longa } else { curta };
            (TAU * (j as f32 / n as f32 + gira), l * (0.86 + 0.28 * sorte(seed, 300 + j)), larg)
        })
        .collect()
}

// ---------------------------------------------------------------- fogo

fn fogo_conjurar(c: &mut Cena) {
    let (e, t) = (c.e, c.t);
    let (cx, cy) = (32.0 * e, 46.0 * e);
    let foco = (cx, cy - 7.0 * e);
    // Brasas em gota, girando para dentro: crescem e esquentam ao chegar.
    for j in 0..14 {
        let p = (t + 0.10 - 0.036 * j as f32) / 0.40;
        if !(0.0..1.0).contains(&p) {
            continue;
        }
        let a = TAU * (j as f32 * 0.382 + 0.34 * p);
        let d = e * lerp(27.0, 4.0, p.powf(1.5));
        let (x, y) = (foco.0 + d * a.cos(), foco.1 + d * a.sin());
        let rumo = a + 2.2; // tangente puxada para o centro
        let l = e * lerp(1.6, 3.8, p);
        let k = 1 + (p * 3.4) as i32;
        let (fora, dentro) = (c.c(k - 1, 6), c.c(k + 1, 6));
        losango(c.s, x, y, rumo, l + 0.8 * e, 0.42 * l + 0.7 * e, fora);
        losango(c.s, x + 0.35 * l * rumo.cos(), y + 0.35 * l * rumo.sin(), rumo, l * 0.62, 0.30 * l, dentro);
    }
    let r = e * chave(t, &[(0.0, 1.8), (0.2, 3.0), (0.35, 4.4), (0.7, 9.0), (0.89, 7.6), (1.0, 12.0)]);
    chama(c.s, c.r, cx, cy, r, t * 2.2, c.seed, 1.0);
    if t > 0.92 {
        // Disparo: gotas de fogo arrancadas em volta e miolo estourado.
        for j in 0..9 {
            let a = TAU * (j as f32 / 9.0 + 0.03);
            let d = e * (19.0 + 5.0 * sorte(c.seed, 20 + j));
            let (x, y) = (foco.0 + d * a.cos(), foco.1 - 2.0 * e + d * a.sin());
            let (k1, k3, k4) = (c.c(1, 6), c.c(3, 6), c.c(4, 6));
            losango(c.s, x, y, a, 5.0 * e, 1.9 * e, k1);
            losango(c.s, x - 0.8 * e * a.cos(), y - 0.8 * e * a.sin(), a, 3.4 * e, 1.1 * e, k3);
            losango(c.s, x - 1.6 * e * a.cos(), y - 1.6 * e * a.sin(), a, 1.6 * e, 0.6 * e, k4);
        }
    }
}

fn fogo_projetil(c: &mut Cena) {
    let e = c.e;
    // A chama sobe; a bola de fogo é ela deitada, com a cauda para trás.
    let [x, y] = c.s.em([58.0 * e, 32.0 * e]);
    let [a, b] = c.s.em([0.0, 32.0 * e]);
    chama_para(c.s, c.r, x, y, 10.5 * e, c.t, c.seed, 1.30, [a - x, b - y]);
}

fn fogo_impacto(c: &mut Cena) {
    let (e, t) = (c.e, c.t);
    let (cx, cy) = (32.0 * e, 32.0 * e);
    if t < 0.05 {
        let p = pontas(12, 0.03, 27.0 * e, 19.0 * e, 7.5 * e, c.seed);
        c.clarao(cx, cy, &p, 13.0 * e, [3, 4, 5], 6);
        return;
    }
    let ab = freia(0.16 + t * 1.1);
    // Jatos que rasgam a massa: pontas desiguais, que afinam antes de a fumaça tomar conta.
    let jato = chave(t, &[(0.0, 1.0), (0.22, 1.0), (0.5, 0.45), (0.62, 0.0)]);
    if jato > 0.05 {
        let p: Vec<_> = (0..11).map(|j| {
            let q = sorte(c.seed, 420 + j);
            (TAU * (j as f32 / 11.0 + 0.055 * sorte2(c.seed, 440 + j)), e * (22.0 + 9.5 * q) * (0.45 + 0.55 * ab), e * (6.0 + 5.0 * sorte(c.seed, 460 + j)) * jato)
        }).collect();
        let k = chave(t, &[(0.0, 4.0), (0.2, 3.0), (0.5, 1.4), (1.0, 0.0)]).round() as i32;
        for (tom, escala) in [(k - 1, 1.0), (k, 0.84), (k + 1, 0.66)] {
            let cor = c.c(tom, 6);
            estrela(c.s, cx, cy, &p, escala, cor);
        }
    }
    // Baforadas: as de fora primeiro, as de dentro e mais quentes por cima. Embaralhadas e desiguais: em volta
    // regular, cada uma cobrindo a vizinha, elas viram as pétalas de uma flor.
    let mut ordem: Vec<i32> = (0..13).collect();
    ordem.sort_by(|a, b| (*a >= 8).cmp(&(*b >= 8)).then(sorte(c.seed, 480 + a).total_cmp(&sorte(c.seed, 480 + b))));
    for j in ordem {
        let fora = j < 8;
        let q = sorte(c.seed, 100 + j);
        let ang = TAU * (if fora { j as f32 / 8.0 } else { (j - 8) as f32 / 5.0 + 0.08 } + 0.085 * sorte2(c.seed, 130 + j));
        let dist = e * if fora { 14.5 } else { 7.5 } * (0.62 + 0.70 * q) * ab.max(0.25 + 0.95 * t);
        let r = e * if fora { 7.6 } else { 9.0 } * (0.62 + 0.76 * sorte(c.seed, 160 + j)) * chave(t, &[(0.0, 0.95), (0.25, 1.05), (0.6, 0.84), (1.0, 0.30)]);
        let calor = chave(t, &[(0.0, 6.0), (0.12, 5.0), (0.3, 3.7), (0.5, 2.3), (0.7, 1.1), (1.0, 0.2)]) + if fora { -0.5 } else { 0.6 } + 0.5 * (q - 0.5);
        let k = calor.round() as i32;
        // O buraco abre até virar lasca grossa; daí a bola encolhe em vez de virar fio.
        let furo = ((t - 0.34 - 0.10 * q) / 0.62).clamp(0.0, 0.66);
        let (ca, sa) = (ang.cos(), ang.sin());
        // Buraco vem do centro da explosão e um pouco de baixo. Direção sempre unitária:
        // se encurtasse, o furo ficaria no meio e a bola viraria um anel fechado.
        let (fx, fy) = (-ca * 0.7 + 0.12, -sa * 0.7 + 0.30);
        let fl = fx.hypot(fy).max(0.05);
        let b = Bola { x: cx + dist * ca, y: cy + dist * sa * 0.92 - 11.0 * e * t * t, r, luz: (-ca, -sa), furo, lf: (fx / fl, fy / fl) };
        let cores = [c.c(k - 2, 6), c.c(k - 1, 6), c.c(k, 6), c.c(k + 1, 6)];
        bola(c.s, &b, cores);
    }
    c.limpa(4);
    c.centelhas((cx, cy), 12, 31.0 * e, (0.0, 1.0), 9.0 * e, t, 6);
}

// ---------------------------------------------------------------- gelo

/// Gema vertical de quatro facetas, com contorno escuro no lado da sombra.
fn gema(c: &mut Cena, x: f32, y: f32, mx: f32, my: f32) {
    if my < 1.5 {
        ponto(c.s, x, y, c.c(4, 5));
        return;
    }
    let cs: Vec<u8> = (0..5).map(|k| c.c(k, 5)).collect();
    varre(c.s, x - mx, y - my, x + mx, y + my, |px, py| {
        let (dx, dy) = (px - x, py - y);
        let d = dx.abs() / mx + dy.abs() / my;
        if d >= 1.0 {
            return None;
        }
        let eixo = -0.18 * mx * (1.0 - dy.abs() / my);
        let cintura = -0.10 * my + 0.10 * my * (dx / mx).abs();
        Some(if (dx > 0.0 || dy > 0.0) && (1.0 - d) * mx < 1.1 {
            cs[0]
        } else if (dx - eixo).abs() < 0.6 && dy < cintura {
            cs[4]
        } else if dy < cintura {
            if dx < eixo { cs[4] } else { cs[2] }
        } else if dx < eixo {
            cs[3]
        } else {
            cs[1]
        })
    });
}

fn gelo_conjurar(c: &mut Cena) {
    let (e, t) = (c.e, c.t);
    let (cx, cy) = (32.0 * e, 32.0 * e);
    if t > 0.90 {
        let p: Vec<_> = (0..6).map(|j| (TAU * (j as f32 / 6.0 + 0.25), 29.0 * e, 4.2 * e)).collect();
        c.clarao(cx, cy, &p, 10.0 * e, [2, 3, 4], 5);
        // Ramos de floco de neve em cada braço.
        for j in 0..6 {
            let a = TAU * (j as f32 / 6.0 + 0.25);
            for (d, comp) in [(15.0, 7.0), (21.0, 4.5)] {
                for l in [-1.0f32, 1.0] {
                    let o = [cx + d * e * a.cos(), cy + d * e * a.sin()];
                    let b = a + l * 0.95;
                    let cor = c.c(3, 5);
                    risco(c.s, o, [o[0] + comp * e * b.cos(), o[1] + comp * e * b.sin()], 1.0 * e, 0.0, cor);
                }
            }
        }
    }
    let g = chave(t, &[(0.0, 0.16), (0.2, 0.30), (0.7, 0.85), (0.82, 1.14), (1.0, 1.0)]);
    // Seis lascas em espiral; todas encostam no cristal no mesmo instante.
    let p = (t / 0.76).clamp(0.0, 1.0);
    if p < 1.0 {
        for j in 0..6 {
            let em = |p: f32| {
                let a = TAU * (j as f32 / 6.0 + 0.55 * p * p);
                let d = e * lerp(27.0, 8.0, p.powf(1.5));
                (cx + d * a.cos(), cy + d * a.sin(), a)
            };
            let l = e * lerp(3.4, 6.4, p);
            // Rastro de geada: duas lasquinhas que ficam para trás.
            for (i, atras) in [0.20f32, 0.11].into_iter().enumerate() {
                if p > atras {
                    let (x, y, a) = em(p - atras);
                    let cor = c.c(1 + i as i32, 5);
                    losango(c.s, x, y, a, l * 0.42, l * 0.22, cor);
                }
            }
            let (x, y, a) = em(p);
            let (c0, c2, c3, c4) = (c.c(0, 5), c.c(2, 5), c.c(3, 5), c.c(4, 5));
            losango(c.s, x, y, a, l + 1.0, l * 0.40 + 1.0, c0);
            losango(c.s, x, y, a, l, l * 0.40, c2);
            losango(c.s, x - 0.5, y - 0.5, a, l * 0.8, l * 0.24, c3);
            losango(c.s, x - 0.6, y - 0.6, a, l * 0.4, 0.6, c4);
        }
    }
    gema(c, cx, cy, 7.5 * e * g, 14.0 * e * g);
}

fn gelo_projetil(c: &mut Cena) {
    let (e, t) = (c.e, c.t);
    let cy = 32.0 * e;
    // Névoa fria em esteira: três tufos por loop, cada um vira o seguinte.
    for j in (0..4).rev() {
        let p = (j as f32 + t) / 4.0;
        let f = Tufo { x: e * lerp(20.0, 3.0, p), y: cy + e * (2.5 * onda(p * 0.9 + 0.1) + 1.0), r: e * chave(p, &[(0.0, 0.5), (0.25, 7.2), (1.0, 0.9)]), ay: 0.8, furo: 0.0, lf: 0.0, seed: c.seed };
        let cores = [c.c(0, 5), c.c(1, 5), c.c(1, 5), c.c(2, 5)];
        tufo(c.s, &f, cores);
    }
    c.limpa(4);
    // Lascas que se soltam e ficam para trás.
    for j in 0..6 {
        let p = fr(t + j as f32 * 0.382);
        let l = if j % 2 == 0 { 1.0 } else { -1.0 };
        let (x, y) = (e * lerp(28.0, 3.0, p), cy + l * e * (8.0 + 4.0 * sorte(c.seed, 200 + j)) * (0.75 + 0.35 * p));
        let m = e * lerp(4.0, 1.4, p);
        let (a, b) = (c.c(1, 5), c.c(if p < 0.5 { 4 } else { 3 }, 5));
        losango(c.s, x, y + 0.6 * e, l * 0.2, m + 0.8 * e, m * 0.40 + 0.7 * e, a);
        losango(c.s, x, y, l * 0.2, m, m * 0.38, b);
    }
    // Ponta de gelo lapidada: facetas em diagonal, lascada atrás. Eixo em (0,0).
    let v = |x: f32, y: f32| [33.0 * e + x * e, cy + y * e];
    let (ponta, os, cs, es) = (v(28.0, 0.5), v(9.0, -8.0), v(-9.0, -5.5), v(-21.0, -10.0));
    let (fenda, ei, ci, oi) = (v(-14.0, -1.0), v(-23.0, 5.0), v(-7.0, 7.5), v(7.0, 6.5));
    let (r1, r2) = (v(5.0, -1.5), v(-6.0, 0.8));
    let meio = v(16.0, -0.4);
    // Reflexo que passa de trás para a frente: cada faceta sobe um tom na sua vez.
    let luz = |ini: f32| (fr(t - ini) < 0.25) as i32;
    let facetas: [(&[[f32; 2]], i32); 7] = [
        (&[cs, es, fenda, r2], 2 + luz(0.10)),
        (&[r2, fenda, ei, ci], 1),
        (&[os, cs, r2, r1], 3 + luz(0.25)),
        (&[r1, r2, ci, oi], 1),
        (&[os, r1, meio], 2 + luz(0.40)),
        (&[os, meio, ponta], 3 + luz(0.50)),
        (&[r1, oi, ponta, meio], 2),
    ];
    // Contorno escuro só no lado de baixo (luz vem de cima).
    let abaixo = |p: [f32; 2]| [p[0], p[1] + 1.2 * e];
    let cor = c.c(0, 5);
    poligono(c.s, &[r2, abaixo(ei), abaixo(ci), abaixo(oi), abaixo(ponta), ponta, r1], cor);
    for (f, k) in facetas {
        let cor = c.c(k, 5);
        poligono(c.s, f, cor);
    }
    let c4 = c.c(4, 5);
    let c2 = c.c(2, 5);
    linha(c.s, r1, oi, c2);
    linha(c.s, r2, ci, c2);
    linha(c.s, fenda, ei, c2);
    for (a, b) in [(es, cs), (cs, os), (os, ponta), (r1, ponta), (r2, r1)] {
        linha(c.s, a, b, c4);
    }
    // Aresta de baixo pega um pouco de luz refletida.
    let c3 = c.c(3, 5);
    linha(c.s, oi, ponta, c3);
}

/// (inclinação em graus, comprimento, meia largura, deslocamento na base, atraso)
const CRISTAIS: [(f32, f32, f32, f32, f32); 7] = [
    (-52.0, 20.0, 3.6, -9.0, 0.09),
    (54.0, 18.0, 3.4, 10.0, 0.11),
    (-30.0, 31.0, 4.8, -6.0, 0.05),
    (31.0, 29.0, 4.6, 7.0, 0.06),
    (12.0, 40.0, 5.4, 3.5, 0.03),
    (-8.0, 47.0, 6.4, -2.0, 0.0),
    (70.0, 11.0, 2.6, 13.0, 0.13),
];

fn gelo_impacto(c: &mut Cena) {
    let (e, t) = (c.e, c.t);
    let (cx, chao) = (32.0 * e, 57.0 * e);
    const QUEBRA: f32 = 0.52;
    // Geada no chão.
    let g = chave(t, &[(0.0, 0.7), (0.15, 1.0), (0.6, 1.0), (1.0, 0.55)]);
    for (k, m) in [(1, 1.0), (2, 0.74)] {
        let cor = c.c(k, 5);
        elipse(c.s, cx, chao, 27.0 * e * g * m, 4.6 * e * g * m, cor);
    }
    if t < 0.05 {
        let p: Vec<_> = [-0.25f32, -0.17, -0.33, -0.09, -0.41].iter().enumerate().map(|(i, &a)| (a * TAU, e * [26.0, 20.0, 19.0, 16.0, 15.0][i], 4.0 * e)).collect();
        c.clarao(cx, chao - 2.0 * e, &p, 7.0 * e, [2, 3, 4], 5);
        return;
    }
    if t < QUEBRA {
        // Lascas arrancadas na subida, atrás dos cristais.
        if t < 0.30 {
            c.centelhas((cx, chao - 6.0 * e), 8, 31.0 * e, (0.54, 0.96), 20.0 * e, 0.2 + t * 1.9, 5);
        }
        for (i, &(inc, comp, larg, dx, atraso)) in CRISTAIS.iter().enumerate() {
            let cresce = estalo((t - 0.02 - atraso) / 0.17);
            if t <= 0.02 + atraso {
                continue;
            }
            let ang = (inc - 90.0).to_radians();
            let brilho = lerp(-0.3, 1.3, (t - 0.24 - i as f32 * 0.012) / 0.22);
            cristal(c.s, c.r, cx + dx * e, chao, ang, comp * e * cresce, larg * e, brilho);
        }
        c.limpa(2);
        return;
    }
    // Estilhaço: cada cristal vira pedaços que voam e caem girando.
    let q = (t - QUEBRA) / (1.0 - QUEBRA);
    for (i, &(inc, comp, larg, dx, _)) in CRISTAIS.iter().enumerate() {
        let ang = (inc - 90.0).to_radians();
        let n = if comp > 28.0 { 4 } else { 2 };
        for j in 0..n {
            let id = (i * 5 + j) as i32;
            let f = (j as f32 + 0.6) / n as f32;
            let d = comp * f;
            let vx = (dx + d * ang.cos()) * 0.42 + 6.0 * sorte2(c.seed, 400 + id);
            let vy = -7.0 - 13.0 * sorte(c.seed, 430 + id);
            let x = cx + e * (dx + d * ang.cos() + vx * freia(q) * 0.9);
            let y = chao + e * (d * ang.sin() + vy * q * 1.6 + 46.0 * q * q);
            let y = y.min(chao - 1.0);
            let tam = e * larg * lerp(1.25, 0.30, q) * (0.7 + 0.5 * sorte(c.seed, 460 + id));
            if tam < 0.55 || q > 0.72 + 0.28 * sorte(c.seed, 490 + id) {
                continue;
            }
            let a = ang + 4.0 * sorte2(c.seed, 520 + id) * q;
            let (c0, c2, c4) = (c.c(1, 5), c.c(3, 5), c.c(4, 5));
            losango(c.s, x, y, a, tam * 1.5 + 0.8, tam * 0.62 + 0.8, c0);
            losango(c.s, x, y, a, tam * 1.5, tam * 0.62, c2);
            losango(c.s, x - 0.3 * tam, y - 0.3 * tam, a, tam * 0.7, tam * 0.3, c4);
        }
    }
    // Névoa fria que rola no chão: três tufos de cada lado, os de fora menores e à frente.
    for (j, &(r, x0, vel)) in [(7.5f32, 6.0f32, 7.0f32), (6.0, 13.0, 9.0), (4.2, 20.0, 9.0)].iter().enumerate() {
        for l in [-1.0f32, 1.0] {
            let sd = c.seed + 50 + j as u32 * 2 + (l > 0.0) as u32;
            let r = e * r * chave(q, &[(0.0, 0.45), (0.25, 1.0), (0.6, 0.95), (1.0, 0.40)]);
            let f = Tufo { x: cx + l * e * (x0 + vel * freia(q)), y: chao - r * 0.55 - e * 3.0 * q, r, ay: 0.8, furo: ((q - 0.40 - 0.06 * j as f32) / 0.55).clamp(0.0, 0.85), lf: -l, seed: sd };
            let cores = [c.c(1, 5), c.c(2, 5), c.c(3, 5), c.c(4, 5)];
            tufo(c.s, &f, cores);
        }
    }
    c.limpa(4);
}

// ---------------------------------------------------------------- raio

fn raio_conjurar(c: &mut Cena) {
    let (e, t) = (c.e, c.t);
    let (cx, cy) = (32.0 * e, 32.0 * e);
    if t > 0.93 {
        let p = pontas(8, 0.02, 29.0 * e, 18.0 * e, 5.0 * e, c.seed);
        c.clarao(cx, cy, &p, 11.0 * e, [1, 3, 4], 5);
    }
    // Cada arco vive três quadros com o mesmo desenho: acende, esfria, quebra.
    for j in 0..14 {
        let p = (t + 0.10 - 0.068 * j as f32) / 0.30;
        if !(0.0..1.0).contains(&p) {
            continue;
        }
        let a = TAU * (j as f32 * 0.382 + 0.1);
        let d = e * (23.0 + 6.0 * sorte(c.seed, 600 + j));
        let sd = c.seed + 31 * j as u32;
        let cam = caminho([cx + d * a.cos(), cy + d * a.sin()], [cx + 2.0 * e * a.cos(), cy + 2.0 * e * a.sin()], 0.30 * d, sd);
        let idade = (p * 3.0) as i32;
        arco(c.s, c.r, &cam, idade, sd, |u| idade == 2 && fr(u * 2.5 + 0.1) > 0.55);
        if idade == 0 {
            // Garfo curto no meio do caminho.
            let o = cam[cam.len() / 3];
            let b = a + if j % 2 == 0 { 0.9 } else { -0.9 };
            let g = caminho(o, [o[0] + 9.0 * e * b.cos(), o[1] + 9.0 * e * b.sin()], 2.6 * e, sd + 9);
            arco(c.s, c.r, &g, 1, sd + 3, |_| false);
        }
    }
    let r = e * chave(t, &[(0.0, 2.0), (0.6, 7.0), (0.85, 9.0), (1.0, 10.0)]);
    orbe(c.s, c.r, cx, cy, r, t * 2.0, c.seed);
}

fn raio_projetil(c: &mut Cena) {
    let (e, t) = (c.e, c.t);
    let cy = 32.0 * e;
    // Dentes irregulares em esteira: quatro alturas diferentes que andam um ciclo por loop.
    const DENTES: [[f32; 4]; 3] = [[1.0, -0.55, 0.45, -1.0], [-1.0, 0.35, -0.7, 0.9], [0.8, -1.0, 0.9, -0.4]];
    const PASSO: [f32; 4] = [0.0, 0.18, 0.52, 0.80];
    let dentado = |qual: usize, amp: f32, x1: f32, desvio: f32| -> Vec<[f32; 2]> {
        let mut v = vec![[50.0 * e, cy]];
        for k in -4i32..12 {
            // Posição em ciclos de 4 dentes a partir da ponta. k negativo = dente que ainda
            // vai sair dela; nasce com altura zero, então nada aparece de repente.
            let d = k.rem_euclid(4) as usize;
            let s = (k.div_euclid(4) as f32 + PASSO[d] + t) * 20.0;
            if s <= 0.0 {
                continue;
            }
            let x = 47.0 - s;
            if x < x1 {
                break;
            }
            let env = suave(s / 9.0) * lerp(1.0, 0.45, s / 46.0);
            v.push([x * e, cy + e * (desvio * suave(s / 14.0) + amp * env * DENTES[qual][d])]);
        }
        v
    };
    let (a, b) = (dentado(1, 5.0, 12.0, -7.5), dentado(2, 4.5, 16.0, 7.5));
    arco(c.s, c.r, &a, 1, c.seed + 1, |u| u > 0.85);
    arco(c.s, c.r, &b, 1, c.seed + 2, |u| u > 0.80);
    let tronco = dentado(0, 6.5, 3.0, 0.0);
    descarga(c.s, c.r, &tronco, 1.75 * e, 0.5 * e, c.seed, |_| false);
    // Ponta de lança: losangos encaixados e deslocados para a frente, com rebarbas.
    let g = 1.0 + 0.10 * onda(2.0 * t);
    let farpa: Vec<_> = [0.36f32, 0.64, 0.30, 0.70].iter().enumerate().map(|(i, &q)| (q * TAU, e * [15.0, 15.0, 9.0, 9.0][i] * (1.0 + 0.16 * onda(t + 0.3 * i as f32)), 3.0 * e)).collect();
    for (k, esc) in [(1, 1.0), (2, 0.8), (3, 0.6)] {
        let cor = c.c(k, 5);
        estrela(c.s, 49.0 * e, cy, &farpa, esc, cor);
    }
    for (k, l, m, dx) in [(1, 15.0, 7.6, 0.0), (2, 13.6, 6.2, 0.4), (3, 12.0, 4.8, 0.8), (4, 9.6, 3.3, 1.2)] {
        let cor = c.c(k, 5);
        losango(c.s, (47.5 + dx) * e, cy, 0.0, l * e * g, m * e, cor);
    }
    for j in 0..6 {
        let p = fr(t + j as f32 / 6.0);
        let y = cy + e * (8.0 + 5.0 * p) * if j % 2 == 0 { 1.0 } else { -1.0 } * (0.7 + 0.5 * sorte(c.seed, 640 + j));
        let k = c.c(if p < 0.4 { 3 } else if p < 0.75 { 2 } else { 1 }, 5);
        losango(c.s, e * lerp(44.0, 8.0, p), y, 0.0, e * lerp(3.0, 1.0, p), 0.6 * e, k);
    }
}

fn raio_impacto(c: &mut Cena) {
    let (e, t) = (c.e, c.t);
    let (cx, chao) = (32.0 * e, 55.0 * e);
    let sd = c.seed.wrapping_mul(7);
    let p1 = caminho([cx - 7.0 * e, -2.0], [cx, chao], 13.0 * e, sd + 3);
    let p2 = caminho([cx + 6.0 * e, -2.0], [cx, chao], 12.0 * e, sd + 58);
    // Clarão no chão, em perspectiva.
    let g = chave(t, &[(0.0, 0.0), (0.11, 1.0), (0.22, 0.74), (0.33, 0.88), (0.55, 0.5), (0.8, 0.28), (1.0, 0.12)]);
    let calor = chave(t, &[(0.0, 2.0), (0.11, 4.0), (0.33, 3.4), (0.55, 2.0), (1.0, 1.0)]).round() as i32;
    for (k, m) in [(calor - 2, 1.0), (calor - 1, 0.74), (calor, 0.5)] {
        let cor = c.c(k, 5);
        elipse(c.s, cx, chao, 25.0 * e * g * m, 5.6 * e * g * m, cor);
    }
    // Ramos finos que descem abertos a partir das quinas.
    let ramos = |c: &mut Cena, cam: &[[f32; 2]], idade: i32, sd: u32| {
        for j in 0..5u32 {
            let i = (cam.len() - 1) * (1 + j as usize) / 7;
            let o = cam[i];
            let l = if j % 2 == 0 { 1.0 } else { -1.0 };
            let d = e * (21.0 - 2.2 * j as f32);
            let b = caminho(o, [o[0] + l * d * 0.90, o[1] + d * 0.70], 5.0 * e, sd + 17 * j);
            arco(c.s, c.r, &b, idade, sd + j, |u| idade == 2 && fr(u * 2.0) > 0.5);
            if idade == 0 {
                let o = b[b.len() / 2];
                let f = caminho(o, [o[0] + l * 3.0 * e, o[1] + 10.0 * e], 2.5 * e, sd + 5 + 17 * j);
                arco(c.s, c.r, &f, 1, sd + j, |_| false);
            }
        }
    };
    let gomo = |u: f32| fr(u * 4.0 + 0.1);
    if t < 0.06 {
        // Líder: fio que ainda está descendo.
        arco(c.s, c.r, &p1, 0, c.seed, |u| u > 0.65);
    } else if t < 0.17 {
        ramos(c, &p1, 0, sd + 5);
        descarga(c.s, c.r, &p1, 2.3 * e, 2.6 * e, c.seed, |_| false);
        let p: Vec<_> = [-0.25f32, -0.09, -0.41, -0.02, -0.48, -0.16, -0.34].iter().enumerate().map(|(i, &a)| (a * TAU, e * [17.0, 18.0, 18.0, 25.0, 25.0, 13.0, 13.0][i], 4.6 * e)).collect();
        c.clarao(cx, chao, &p, 7.0 * e, [3, 4, 4], 5);
    } else if t < 0.28 {
        ramos(c, &p1, 1, sd + 5);
        descarga(c.s, c.r, &p1, 1.3 * e, 1.5 * e, c.seed, |_| false);
    } else if t < 0.39 {
        // Repique por outro caminho.
        ramos(c, &p2, 0, sd + 90);
        descarga(c.s, c.r, &p2, 1.7 * e, 2.0 * e, c.seed + 2, |_| false);
    } else if t < 0.5 {
        ramos(c, &p2, 2, sd + 90);
        descarga(c.s, c.r, &p2, 0.9 * e, 0.9 * e, c.seed + 2, |u| gomo(u) > 0.80);
    } else if t < 0.62 {
        arco(c.s, c.r, &p2, 1, c.seed + 2, |u| gomo(u) > 0.55);
    } else if t < 0.73 {
        arco(c.s, c.r, &p2, 2, c.seed + 2, |u| gomo(u) > 0.30);
    }
    // Arcos rasteiros: um de cada lado, correndo para fora e encurtando.
    if t > 0.12 && t < 0.90 {
        let p = (t - 0.12) / 0.78;
        for l in [-1.0f32, 1.0] {
            let d0 = e * lerp(6.0, 24.0, freia(p));
            let d1 = d0 + e * lerp(13.0, 4.0, p);
            let y = chao - 0.5 * e * l;
            let b = caminho([cx + l * d0, y], [cx + l * d1, y + 1.0 * e], 3.4 * e, sd + 200 + (l > 0.0) as u32 + 13 * (p * 4.0) as u32);
            arco(c.s, c.r, &b, (p * 3.0) as i32, c.seed, |u| p > 0.7 && u > 0.6);
        }
    }
    c.centelhas((cx, chao - 1.0), 12, 29.0 * e, (0.53, 0.97), 22.0 * e, (t - 0.08) * 1.05, 5);
}

// ---------------------------------------------------------------- aura

fn aura_loop(c: &mut Cena) {
    let (e, t) = (c.e, c.t);
    let (cx, cy) = (32.0 * e, 52.0 * e);
    let (rx, ry) = (28.0 * e, 9.5 * e);
    let (c0, c1, c2, c3, c4) = (c.c(0, 5), c.c(1, 5), c.c(2, 5), c.c(3, 5), c.c(4, 5));
    // Cortinas de luz que sobem da borda; as de trás primeiro.
    let feixe = |c: &mut Cena, frente: bool| {
        let n = 10;
        for j in 0..n {
            let a = TAU * (j as f32 + 0.03) / n as f32;
            if (a.sin() > 0.0) != frente {
                continue;
            }
            // Vizinhos em contratempo, para a cortina respirar em onda e não piscar junta.
            let p = fr(t + j as f32 * 0.3 + 0.1 * sorte(c.seed, 800 + j));
            let (x, y) = (cx + rx * 0.93 * a.cos(), cy + ry * 0.90 * a.sin());
            let alto = e * (if frente { 15.0 } else { 28.0 } + 9.0 * sorte(c.seed, 820 + j));
            // Cresce do chão, segura, solta e some por cima.
            let pe = alto * suave((p - 0.45) / 0.55);
            let topo = alto * freia(p * 1.6);
            let comp = topo - pe;
            if comp < 2.0 {
                continue;
            }
            let meia = e * lerp(2.6, 1.0, suave((p - 0.35) / 0.65));
            let frio = if p < 0.5 { 0 } else if p < 0.8 { 1 } else { 2 };
            varre(c.s, x - meia, y - topo, x + meia, y - pe + 1.0, |px, py| {
                let u = ((y - pe) - py) / comp; // 0 no pé, 1 no topo
                let d = (px - x).abs() / meia;
                // Lados acabam antes do centro: a ponta é uma agulha, não um tijolo.
                if u > 1.0 || d > 1.0 - 0.75 * u {
                    return None;
                }
                let k = if d < 0.42 { [(0.14, if frente { 3 } else { 4 }), (0.26, 3), (0.62, 2)] } else { [(0.30, 2), (0.70, 1), (2.0, 0)] };
                let k = k.iter().find(|q| u < q.0).map_or(1, |q| q.1) - frio;
                Some([c0, c1, c2, c3, c4][k.max(0) as usize])
            });
        }
    };
    feixe(c, false);
    // Círculo: borda escura, corpo e um fio claro, mais grosso na frente (perto da câmera).
    aro(c.s, cx, cy, rx, ry, 3.8 * e, c0, |_| false);
    aro(c.s, cx, cy, rx - 0.6 * e, ry - 0.4 * e, 2.6 * e, c1, |_| false);
    aro(c.s, cx, cy, rx - 0.6 * e, ry - 0.4 * e, 2.6 * e, c2, |v| v > 0.5);
    aro(c.s, cx, cy, rx * 0.66, ry * 0.62, 1.2 * e, c1, |_| false);
    // Dois brilhos correm no círculo, com cauda que esfria.
    for j in 0..2 {
        for q in 0..26 {
            let b = TAU * (j as f32 + t) / 2.0 + q as f32 * 0.035;
            let k = if q > 21 { c4 } else if q > 9 { c3 } else { c2 };
            let (x, y) = (cx + (rx - 1.7 * e) * b.cos(), cy + (ry - 1.2 * e) * b.sin());
            // Só pinta por cima do círculo já desenhado: nada vaza nas extremidades.
            for dx in [-0.8 * e, 0.0, 0.8 * e] {
                for dy in [0.0, if q > 12 { 0.9 * e } else { 0.0 }] {
                    if c.s.opaque((x + dx).floor() as i32, (y + dy).floor() as i32) {
                        ponto(c.s, x + dx, y + dy, k);
                    }
                }
            }
        }
    }
    for j in 0..6 {
        // Runas em esteira: seis marcas, cada uma toma o lugar da seguinte.
        let a = TAU * (j as f32 - t) / 6.0;
        let (x, y) = (cx + rx * 0.79 * a.cos(), cy + ry * 0.75 * a.sin());
        losango(c.s, x, y, 0.0, 3.6 * e, 1.9 * e, c1);
        losango(c.s, x, y, 0.0, 2.4 * e, 1.1 * e, c3);
    }
    feixe(c, true);
    c.limpa(2);
    // Partículas: losango com miolo, depois 2 px, depois 1 px.
    for j in 0..7 {
        let p = fr(t + j as f32 * 0.382);
        let x0 = 19.0 * sorte2(c.seed, 860 + j);
        let x = cx + e * (x0 * (1.0 - 0.25 * p) + 2.2 * onda(p * 1.5 + sorte(c.seed, 880 + j)));
        let y = cy - e * (6.0 + 42.0 * p * (0.75 + 0.25 * sorte(c.seed, 900 + j)));
        if p < 0.55 {
            losango(c.s, x, y, TAU * 0.25, 3.6 * e, 2.4 * e, c2);
            losango(c.s, x, y, TAU * 0.25, 2.2 * e, 1.3 * e, c4);
        } else if p < 0.85 {
            losango(c.s, x, y, TAU * 0.25, 1.8 * e, 1.0 * e, c3);
        } else {
            ponto(c.s, x, y, c2);
        }
    }
}

fn cruz(s: &mut Tela, x: f32, y: f32, b: f32, g: f32, c: u8) {
    let (x, y) = (x.floor(), y.floor());
    varre(s, x - b, y - b, x + b, y + b, |px, py| {
        let (dx, dy) = ((px - x).abs(), (py - y).abs());
        (dx < g && dy < b || dy < g && dx < b).then_some(c)
    });
}

fn aura_cura(c: &mut Cena) {
    let (e, t) = (c.e, c.t);
    let (cx, cy) = (32.0 * e, 53.0 * e);
    let (c1, c2, c3, c4) = (c.c(1, 5), c.c(2, 5), c.c(3, 5), c.c(4, 5));
    // Dois anéis que se abrem no chão.
    for (atraso, esc) in [(0.0, 1.0), (0.28, 0.8)] {
        let p = (t - atraso) / 0.62;
        if (0.0..1.0).contains(&p) {
            let r = e * lerp(5.0, 29.0, freia(p)) * esc;
            let esp = e * lerp(4.0, 1.0, p);
            let furo = move |v: f32| p > 0.55 && fr(v * 7.0 + 0.3) < (p - 0.55) * 1.7;
            aro(c.s, cx, cy, r, r * 0.33, esp, if p < 0.5 { c2 } else { c1 }, furo);
            aro(c.s, cx, cy, r - 0.4 * esp, (r - 0.4 * esp) * 0.33, (esp * 0.5).max(1.0), if p < 0.35 { c4 } else if p < 0.7 { c3 } else { c2 }, furo);
        }
    }
    // Duas fitas em hélice: a parte de trás é escura e fina, a da frente clara e larga.
    // A cauda encurta no fim, para a fita sumir para cima em vez de sobrar um risco.
    let rabo = chave(t, &[(0.0, 0.30), (0.5, 0.42), (0.75, 0.22), (0.9, 0.0)]);
    for frente in [false, true] {
        for f in 0..2 {
            let cab = t * 1.45 - 0.02;
            let n = 110;
            for i in 0..n {
                let idade = i as f32 / n as f32;
                let s = cab - rabo * (1.0 - idade);
                if !(0.0..=1.0).contains(&s) || rabo < 0.02 {
                    continue;
                }
                let a = TAU * (1.6 * s + 0.5 * f as f32);
                if (a.sin() > 0.0) != frente {
                    continue;
                }
                let r = e * lerp(21.0, 12.0, s);
                let (x, y) = (cx + r * a.cos(), cy + r * 0.34 * a.sin() - e * 47.0 * s);
                let m = e * if frente { 2.3 } else { 1.3 } * suave(idade * 1.5) * (1.0 - 0.3 * s);
                let k = if !frente { if idade > 0.6 { c2 } else { c1 } } else if idade > 0.80 { c4 } else if idade > 0.42 { c3 } else { c2 };
                elipse(c.s, x, y, m.max(0.6), m.max(0.6), k);
            }
        }
    }
    c.limpa(2);
    for j in 0..6 {
        let p = (t - 0.22 - 0.075 * j as f32) / 0.42;
        if !(0.0..1.0).contains(&p) {
            continue;
        }
        let x = cx + e * [-15.0, 13.0, -3.0, 19.0, -20.0, 5.0][j as usize];
        let y = cy - e * ([14.0, 20.0, 30.0, 8.0, 26.0, 12.0][j as usize] + 16.0 * freia(p));
        let b = e * chave(p, &[(0.0, 1.5), (0.2, 4.0), (0.6, 3.5), (1.0, 1.5)]);
        if p < 0.72 {
            cruz(c.s, x, y, b + 1.0, 1.0 * e + 1.0, c1);
            cruz(c.s, x, y, b, 1.0 * e, if p < 0.4 { c4 } else { c3 });
        } else {
            cruz(c.s, x, y, b, 0.6, c2);
        }
    }
}

// ---------------------------------------------------------------- arcano

fn escudo(c: &mut Cena) {
    let (e, t) = (c.e, c.t);
    let (cx, cy) = (32.0 * e, 31.0 * e);
    let (rx, ry) = (26.0 * e, 27.0 * e);
    let cs: Vec<u8> = (0..4).map(|k| c.c(k, 4)).collect();
    let passo = 11.0 * e;
    let mut cam = c.s.outra();
    varre(&mut cam, cx - rx, cy - ry, cx + rx, cy + ry, |x, y| {
        let (dx, dy) = ((x - cx) / rx, (y - cy) / ry);
        let d = (dx * dx + dy * dy).sqrt();
        if d >= 1.0 {
            return None;
        }
        let px = (1.0 - d) * rx; // distância da borda, em px
        let a = fr(dy.atan2(dx) / TAU);
        // Luz de cima e da esquerda manda na espessura e no tom da borda.
        let luz = 0.5 + 0.5 * ((a - 0.625) * TAU).cos();
        // Três realces correm pela borda; um terço de volta fecha o loop.
        let corre = onda(3.0 * a - t).max(0.0).powi(3);
        let esp = e * (1.3 + 2.4 * luz * luz + 1.3 * corre);
        if px < 1.0 {
            return Some(if luz > 0.55 || corre > 0.45 { cs[2] } else { cs[1] });
        }
        if px < esp {
            return Some(if luz > 0.72 && px > 1.0 || corre > 0.7 { cs[3] } else if luz > 0.4 || corre > 0.4 { cs[2] } else { cs[1] });
        }
        if px < esp + 1.6 * e * (0.5 + luz) {
            return Some(cs[if luz > 0.5 { 1 } else { 0 }]);
        }
        // Malha hexagonal curvada, só na faixa por onde o brilho passa.
        let varr = fr((x + 0.8 * y) / (110.0 * e) - t);
        if varr < 0.34 {
            let curva = 1.0 + 0.45 * d * d;
            let (hx, hy) = ((x - cx) * curva / passo, (y - cy) * curva / passo);
            let (q, r) = (hx * 1.1547, hy + if (hx * 1.1547).round() as i32 % 2 == 0 { 0.0 } else { 0.5 });
            let (fx, fy) = ((q - q.round()).abs(), (r - r.round()).abs());
            let b = (fx * 0.866 + fy * 0.5).max(fy);
            if b > 0.5 - 0.62 / passo {
                return Some(cs[if (0.12..0.24).contains(&varr) { 2 } else { 1 }]);
            }
        }
        None
    });
    limpar(&mut cam, 2);
    c.s.blit(&cam, 0, 0);
    // Reflexo de vidro no alto à esquerda.
    risco(c.s, [cx - 15.0 * e, cy - 7.0 * e], [cx - 8.0 * e, cy - 15.0 * e], 1.4 * e, 0.6 * e, cs[3]);
    risco(c.s, [cx - 15.0 * e, cy - 1.5 * e], [cx - 12.5 * e, cy - 4.5 * e], 0.9 * e, 0.4 * e, cs[2]);
}

fn arcano_projetil(c: &mut Cena) {
    let (e, t) = (c.e, c.t);
    let cy = 32.0 * e;
    let (c0, c1, c2) = (c.c(0, 4), c.c(1, 4), c.c(2, 4));
    // Cauda em esteira de baforadas que encolhem.
    let onda_y = |x: f32| cy + e * 2.4 * onda(x / (34.0 * e) + t) * ((46.0 * e - x) / (40.0 * e)).clamp(0.0, 1.0);
    for passo in 0..2 {
        for j in (0..9).rev() {
            let p = (j as f32 + t) / 9.0;
            let x = e * lerp(40.0, 3.0, p);
            let r = e * lerp(9.0, 1.0, p.powf(0.8));
            if passo == 0 {
                elipse(c.s, x, onda_y(x), r, r * 0.92, c0);
            } else if p < 0.72 {
                elipse(c.s, x + 1.5 * e, onda_y(x), r * 0.72, r * 0.62, c1);
            }
        }
    }
    c.limpa(4);
    // Duas fitas em hélice; só a metade da frente fica por cima.
    for frente in [false, true] {
        for f in 0..2 {
            for i in 0..120 {
                let x = e * lerp(44.0, 3.0, i as f32 / 119.0);
                let v = x / (26.0 * e) + t + 0.5 * f as f32;
                if (onda(v + 0.25) > 0.0) != frente {
                    continue;
                }
                let env = suave((x - 2.0 * e) / (20.0 * e));
                let y = cy + e * 9.5 * env * onda(v);
                ponto(c.s, x, y, if frente { c2 } else { c1 });
                if frente && env > 0.7 && e >= 0.9 {
                    ponto(c.s, x, y + 1.0, c2);
                }
            }
        }
    }
    let [x, y] = c.s.em([46.0 * e, cy]);
    orbe(c.s, c.r, x, y, 11.0 * e, t, c.seed);
}

fn arcano_impacto(c: &mut Cena) {
    let (e, t) = (c.e, c.t);
    let (cx, cy) = (32.0 * e, 32.0 * e);
    if t < 0.05 {
        let p = pontas(8, 0.0, 29.0 * e, 18.0 * e, 7.0 * e, c.seed);
        c.clarao(cx, cy, &p, 12.0 * e, [1, 2, 3], 4);
        return;
    }
    // Massa de energia que se abre em lóbulos e fura por dentro.
    let ab = freia(0.10 + t * 1.05);
    let n = 9;
    for j in 0..n {
        let q = sorte(c.seed, 920 + j);
        let a = TAU * (j as f32 / n as f32 + 0.05 * sorte2(c.seed, 930 + j)) + 0.9 * t;
        let d = e * (17.0 + 3.0 * q) * ab;
        let r = e * (8.0 + 2.5 * q) * chave(t, &[(0.0, 0.9), (0.25, 1.05), (0.6, 0.82), (1.0, 0.22)]);
        let k = chave(t, &[(0.0, 3.0), (0.2, 2.4), (0.4, 1.5), (0.7, 0.8), (1.0, 0.0)]).round() as i32;
        let furo = ((t - 0.16 - 0.10 * q) / 0.50).clamp(0.0, 0.68);
        let (ca, sa) = (a.cos(), a.sin());
        // O buraco entra de lado: as lascas que sobram parecem girar.
        let b = Bola { x: cx + d * ca, y: cy + d * sa, r, luz: (-ca, -sa), furo, lf: (-ca * 0.8 - sa * 0.6, -sa * 0.8 + ca * 0.6) };
        let cores = [c.c(k - 2, 4), c.c(k - 1, 4), c.c(k, 4), c.c(k + 1, 4)];
        bola(c.s, &b, cores);
    }
    c.limpa(4);
    // Miolo que implode numa estrela que gira.
    let g = chave(t, &[(0.05, 1.0), (0.35, 0.72), (0.7, 0.30), (0.8, 0.0)]);
    if g > 0.05 {
        let p = pontas(4, 0.10 * t, 23.0 * e * g, 23.0 * e * g, 5.0 * e * g, c.seed);
        c.clarao(cx, cy, &p, 7.5 * e * g, [1, 2, 3], 4);
    }
    // Estilhaços na frente da onda.
    for j in 0..10 {
        let q = sorte(c.seed, 940 + j);
        let vida = 0.72 + 0.28 * q;
        if t > vida {
            continue;
        }
        let p = t / vida;
        let a = TAU * (j as f32 / 10.0 + 0.03 * sorte2(c.seed, 960 + j)) + 0.6 * p;
        let d = e * lerp(13.0, 26.0 + 5.0 * q, freia(p));
        let l = e * lerp(5.6, 1.2, p);
        let k = if p < 0.35 { 3 } else if p < 0.7 { 2 } else { 1 };
        let (fora, dentro) = (c.c(k - 2, 4), c.c(k, 4));
        let (x, y) = (cx + d * a.cos(), cy + d * a.sin());
        losango(c.s, x, y, a, l + 1.0, l * 0.36 + 1.0, fora);
        losango(c.s, x, y, a, l, l * 0.36, dentro);
    }
}

// ---------------------------------------------------------------- lâmina e contato

/// Golpe a partir da posição da lâmina em função de `u` 0..1.
fn golpe(c: &mut Cena, lamina: impl Fn(f32) -> ([f32; 2], [f32; 2])) {
    let t = c.t;
    let u1 = chave(t, &[(0.0, 0.42), (0.17, 0.86), (0.33, 1.0), (1.0, 1.0)]);
    let u0 = chave(t, &[(0.0, 0.0), (0.17, 0.04), (0.33, 0.12), (0.5, 0.34), (0.67, 0.56), (0.83, 0.74), (1.0, 0.86)]);
    let fino = chave(t, &[(0.0, 0.30), (0.17, 0.0), (0.33, 0.0), (0.5, 0.30), (0.67, 0.55), (0.83, 0.74), (1.0, 0.86)]);
    let tr: Vec<_> = (0..14)
        .map(|i| {
            let (b, p) = lamina(lerp(u0, u1, i as f32 / 13.0));
            ([lerp(b[0], p[0], fino), lerp(b[1], p[1], fino)], p)
        })
        .collect();
    // O rastro esfria: perde o tom mais claro conforme se desfaz.
    let corta = if t > 0.9 { 2 } else if t > 0.6 { 1 } else { 0 };
    let n = (c.r.len() - corta.min(c.r.len() - 1)).max(1);
    corte(c.s, &c.r[..n], &tr);
    if t > 0.28 {
        let p = (t - 0.28) / 0.72;
        for j in 0..5 {
            let u = 0.50 + 0.12 * j as f32;
            let (b, a) = lamina(u.min(1.0));
            let (_, d) = lamina((u + 0.05).min(1.05));
            let (tx, ty) = (d[0] - a[0], d[1] - a[1]);
            let l = tx.hypot(ty).max(0.01);
            let q = sorte(c.seed, 980 + j);
            if p > 0.55 + 0.45 * q {
                continue;
            }
            let anda = c.e * (2.0 + 7.0 * freia(p) * (0.6 + 0.6 * q));
            let (rx, ry) = ((a[0] - b[0]), (a[1] - b[1]));
            let rl = rx.hypot(ry).max(0.01);
            let (x, y) = (a[0] + tx / l * anda + rx / rl * c.e * (0.5 + 2.5 * p), a[1] + ty / l * anda + ry / rl * c.e * (0.5 + 2.5 * p));
            let k = c.c(4 - (p * 3.6) as i32, 5);
            losango(c.s, x, y, ty.atan2(tx), c.e * lerp(3.2, 1.0, p), 0.6 * c.e, k);
        }
    }
}

/// O arco no chão, em perspectiva: girar é começar noutro ponto da mesma elipse.
fn corte_horizontal(c: &mut Cena) {
    let (e, giro) = (c.e, c.giro);
    golpe(c, |u| {
        let a = (lerp(-160.0f32, 118.0, u) + giro).to_radians();
        let (ca, sa) = (a.cos(), a.sin());
        ([e * (31.0 + 9.0 * ca), e * (35.0 + 4.0 * sa)], [e * (31.0 + 30.0 * ca), e * (36.0 + 15.0 * sa)])
    });
}

/// O arco em pé, de cima para baixo: de frente e de costas ele fica estreito e avança no chão.
fn corte_diagonal(c: &mut Cena) {
    let e = c.e;
    let (frente, lado) = c.giro.to_radians().sin_cos();
    let (lado, meio) = (if lado.abs() < 0.42 { 0.42 * if lado < -1e-3 { -1.0 } else { 1.0 } } else { lado }, 32.0 - 7.0 * lado);
    golpe(c, |u| {
        let a = lerp(-132.0f32, 52.0, u).to_radians();
        let (ca, sa) = (a.cos(), a.sin());
        let p = |r: f32, ry: f32| [e * (meio + r * ca * lado), e * (36.0 + ry * sa + 0.34 * r * ca * frente)];
        (p(8.0, 8.0), p(33.0, 31.0))
    });
}

fn estocada(c: &mut Cena) {
    let (e, t) = (c.e, c.t);
    let cy = 32.0 * e;
    let x0 = e * chave(t, &[(0.0, 2.0), (0.17, 2.0), (0.33, 8.0), (0.5, 22.0), (0.67, 36.0), (0.83, 47.0), (1.0, 55.0)]);
    let x1 = e * chave(t, &[(0.0, 36.0), (0.17, 62.0), (1.0, 63.0)]);
    let m = e * chave(t, &[(0.0, 4.2), (0.17, 8.6), (0.33, 6.6), (0.5, 4.4), (0.67, 2.8), (0.83, 1.7), (1.0, 1.0)]);
    let corta = if t > 0.9 { 2 } else if t > 0.6 { 1 } else { 0 };
    // Riscos de ar paralelos, em lente, que correm junto e encurtam.
    for (j, &(dy, ini, comp, atraso)) in [(-7.5f32, 8.0f32, 30.0f32, 0.06f32), (8.0, 3.0, 34.0, 0.10), (-12.5, 20.0, 19.0, 0.16), (13.0, 16.0, 21.0, 0.20)].iter().enumerate() {
        let p = (t - atraso) / 0.62;
        if !(0.0..1.0).contains(&p) {
            continue;
        }
        let l = e * comp * 0.5 * lerp(1.0, 0.22, p);
        let x = e * (ini + comp * 0.5 + 24.0 * freia(p));
        let y = cy + dy * e;
        let k = 2 - (p * 2.6) as i32;
        let (fora, dentro) = (c.c(k, 5), c.c(k + 1 + (p < 0.4) as i32, 5));
        // Lente de degraus limpos: linha longa e, encostada nela, outra mais curta.
        let grosso = if j < 2 { (2.0 * e).round() as i32 } else { e.round() as i32 }.max(1);
        for q in 0..grosso {
            let f = 1.0 - 0.45 * q as f32 / grosso as f32;
            let yy = y + q as f32 * dy.signum();
            linha(c.s, [x - l * f, yy], [x + l * f, yy], fora);
            if q * 2 < grosso {
                linha(c.s, [x + l * 0.1, yy], [x + l * f, yy], dentro);
            }
        }
    }
    // Lança de luz: cada tom começa mais à frente; o rabo se abre em mechas.
    let mut cam = c.s.outra();
    for (k, ini, esp) in [(0, 0.0, 1.0), (1, 0.06, 0.86), (2, 0.20, 0.66), (3, 0.36, 0.48), (4, 0.50, 0.30)] {
        let a = lerp(x0, x1, ini);
        let cor = c.c((k - corta).max(0), 5);
        let pico = lerp(a, x1, 0.62);
        varre(&mut cam, a, cy - m, x1, cy + m, |x, y| {
            let h = if x < pico { ((x - a) / (pico - a).max(0.1)).powf(0.7) } else { ((x1 - x) / (x1 - pico).max(0.1)).powf(0.85) };
            let dy = y - cy;
            let u = (x - x0) / (x1 - x0).max(0.1);
            // Falhas de pincel seco na metade de trás, em alturas fixas.
            let mecha = m > 2.5 * e && u < 0.46 && [-0.42f32, 0.30, 0.62].iter().enumerate().any(|(i, &v)| u < 0.46 - 0.09 * i as f32 && (dy - v * m * h).abs() < 0.55);
            (dy.abs() < (m * esp * h).max(0.55) && !mecha).then_some(cor)
        });
    }
    limpar(&mut cam, 3);
    c.s.blit(&cam, 0, 0);
    // Brilho seco na ponta, só no instante do contato.
    if (0.12..0.48).contains(&t) {
        let g = chave(t, &[(0.12, 1.0), (0.2, 1.0), (0.48, 0.45)]);
        let q: Vec<_> = [(0.25f32, 13.0f32), (0.75, 13.0), (0.0, 7.0), (0.13, 7.5), (0.87, 7.5)].iter().map(|&(a, l)| (a * TAU, l * e * g, 3.0 * e * g)).collect();
        c.clarao(55.0 * e, cy, &q, 4.6 * e * g, [2, 3, 4], 5);
    }
}

fn impacto(c: &mut Cena) {
    let (e, t) = (c.e, c.t);
    let (cx, cy) = (32.0 * e, 32.0 * e);
    let p = pontas(8, 0.045, 30.0 * e, 16.0 * e, 5.2 * e, c.seed);
    if t < 0.5 {
        let g = chave(t, &[(0.0, 0.72), (0.2, 1.0), (0.4, 0.92)]);
        let m = chave(t, &[(0.0, 11.0), (0.2, 9.0), (0.4, 5.0)]) * e;
        let fina: Vec<_> = p.iter().map(|q| (q.0, q.1 * g, q.2 * chave(t, &[(0.0, 1.15), (0.2, 1.0), (0.4, 0.6)]))).collect();
        c.clarao(cx, cy, &fina, m, if t < 0.1 { [4, 5, 5] } else if t < 0.3 { [2, 4, 5] } else { [1, 3, 4] }, 6);
        if t > 0.3 {
            elipse(c.s, cx, cy, 4.5 * e, 4.5 * e, 0);
        }
    } else {
        // Sobram só as pontas voando para fora, cada vez mais curtas e frias.
        let q = (t - 0.5) / 0.5;
        for (i, &(a, l, m)) in p.iter().enumerate() {
            if i % 2 == 1 && q > 0.5 {
                continue;
            }
            let (d0, d1) = (l * lerp(0.62, 0.92, q), l * lerp(1.0, 1.02, q));
            let (ca, sa) = (a.cos(), a.sin());
            let cor = c.c(if q < 0.3 { 3 } else if q < 0.7 { 2 } else { 1 }, 6);
            risco(c.s, [cx + d0 * ca, cy + d0 * sa], [cx + d1 * ca, cy + d1 * sa], m * lerp(0.30, 0.10, q), 0.0, cor);
        }
    }
    c.centelhas((cx, cy), 9, 27.0 * e, (0.03, 1.03), 7.0 * e, t, 6);
}

fn poeira(c: &mut Cena) {
    let (e, t) = (c.e, c.t);
    let (cx, chao) = (32.0 * e, 57.0 * e);
    let ab = freia(0.05 + t * 1.05);
    // Três tufos por lado. De dentro para fora: o da frente, menor e rasteiro, cobre o outro.
    for (j, &(r, vel, sobe)) in [(8.6f32, 9.0f32, 5.0f32), (6.6, 18.0, 2.5), (4.4, 26.0, 1.0)].iter().enumerate() {
        for l in [-1.0f32, 1.0] {
            let sd = c.seed + 60 + j as u32 * 2 + (l > 0.0) as u32;
            let q = sorte(sd, 5);
            let r = e * r * (0.88 + 0.24 * q) * chave(t, &[(0.0, 0.50), (0.18, 0.92), (0.4, 1.05), (0.7, 0.86), (0.86, 0.66), (1.0, 0.48)]);
            let furo = ((t - 0.40 - 0.05 * j as f32) / 0.66).clamp(0.0, 0.62);
            let f = Tufo { x: cx + l * e * (2.0 + vel * ab), y: chao - r * 0.50 - e * sobe * ab - e * 4.0 * t * t, r, ay: 0.84, furo, lf: -l, seed: sd };
            // Quadro de contato claro; depois a poeira assenta um tom.
            let k = (t < 0.1) as i32;
            let cores = [c.c(1 + k, 5), c.c(2 + k, 5), c.c(3 + k, 5), c.c(4, 5)];
            tufo(c.s, &f, cores);
        }
    }
    // Achata no chão.
    varre(c.s, 0.0, chao, 64.0 * e, 64.0 * e, |_, _| Some(0));
    c.limpa(4);
    // Pedrinhas.
    c.centelhas((cx, chao - 2.0 * e), 6, 29.0 * e, (0.56, 0.94), 22.0 * e, t * 1.1, 5);
}

fn fumaca(c: &mut Cena) {
    let (e, t) = (c.e, c.t);
    let (cx, chao) = (32.0 * e, 59.0 * e);
    // Esteira de tufos em três tipos: em um loop cada um sobe três lugares e ocupa o do
    // próximo do mesmo tipo, então a silhueta varia e o loop fecha sem salto.
    let n = 11;
    // Do alto (velhos, atrás) para a base (novos, na frente). Vagas negativas são os tufos
    // que nascem no meio do loop; sem elas a base sobe e volta de uma vez na emenda.
    for j in (-3i32..n).rev() {
        let p = (j as f32 + 3.0 * t) / n as f32;
        if !(0.0..1.0).contains(&p) {
            continue;
        }
        let tipo = j.rem_euclid(3);
        let lado = [-1.0f32, 0.85, -0.15][tipo as usize];
        let x = cx + e * (lado * 6.5 * suave(p * 1.5) + 3.0 * onda(0.9 * p - t) * p + 6.0 * p * p);
        let r = e * [1.0f32, 0.86, 1.12][tipo as usize] * chave(p, &[(0.0, 2.6), (0.12, 5.0), (0.36, 8.6), (0.62, 9.2), (0.84, 6.2), (1.0, 1.5)]);
        // O tufo novo incha encostado no chão e só depois sobe: a base fica parada.
        let y = chao - r * 0.86 - e * 48.0 * ((p - 0.08).max(0.0) / 0.92).powf(0.90);
        let furo = ((p - 0.56) / 0.44).clamp(0.0, 0.86);
        // Nasce densa e escura, clareia, e volta a um tom só ao se desfazer.
        let k = if p < 0.10 { 0 } else { 1 };
        let f = Tufo { x, y, r, ay: 0.92, furo, lf: if lado > 0.0 { 1.0 } else { -1.0 }, seed: c.seed + 7 * tipo as u32 };
        let cores = [c.c(k - 1, 5), c.c(k, 5), c.c(k + 1, 5), c.c(if p < 0.6 { k + 2 } else { k + 1 }, 5)];
        tufo(c.s, &f, cores);
    }
    c.limpa(5);
}
