//! O corpo posado: ossos com nome em número livre, patas que alcançam o chão e as malhas de cada parte.

use super::{Bicho, Parte, Zona};
use crate::malha::{normais, perfil, secao, Cor, Grade};
use crate::modelo::{v3, Forma};
use pf_core::dither::hash;
use pf_motion::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

/// Osso em repouso, em px do mundo: o chão é y = 0 e o bicho olha para +Z.
#[derive(Clone, Debug)]
pub struct No {
    pub nome: String,
    pub pai: Option<usize>,
    pub a: Vec3,
    pub b: Vec3,
    /// Escala das partes que ele carrega (cabeça maior no filhote).
    pub esc: f32,
    /// Giro que ele tem sempre, além do gesto: a cabeça que aponta o focinho para baixo.
    pub gira: Quat,
    /// Ponto, a partir de `a`, em torno do qual ele gira: o canto da boca, na mandíbula.
    pub gonzo: Vec3,
}

/// Pata que apoia: dois ossos longos que se dobram, o último trecho e os dedos.
#[derive(Clone, Debug)]
pub struct Perna {
    pub ossos: [usize; 4],
    /// Para onde a dobra do meio aponta: cotovelo para trás, joelho para a frente, aranha para cima.
    pub polo: Vec3,
    /// Ponto de apoio no chão, em repouso.
    pub pe: Vec3,
    pub tras: bool,
    /// Escápula e bacia: que parte do avanço da pata a raiz dela acompanha, e até quantos px. É daí que o
    /// mamífero tira a passada comprida; no inseto a raiz é fixa.
    pub corre: [f32; 2],
}

#[derive(Clone, Debug, Default)]
pub struct Esqueleto {
    pub nos: Vec<No>,
    pub pernas: Vec<Perna>,
}

impl Esqueleto {
    pub fn por(&mut self, nome: &str, pai: Option<usize>, a: Vec3, b: Vec3) -> usize {
        self.nos.push(No { nome: nome.into(), pai, a, b, esc: 1.0, gira: Quat::IDENTITY, gonzo: Vec3::ZERO });
        self.nos.len() - 1
    }
    pub fn osso(&self, nome: &str) -> Option<usize> {
        self.nos.iter().position(|n| n.nome == nome)
    }
    /// Ossos numerados de uma cadeia: cauda1, cauda2...
    pub fn cadeia(&self, nome: &str) -> Vec<usize> {
        (1..).map_while(|k| self.osso(&format!("{nome}{k}"))).collect()
    }
}

/// Osso posado: começo, fim, giro em relação ao repouso e quanto esticou.
#[derive(Clone, Copy, Debug)]
pub struct Junta {
    pub a: Vec3,
    pub b: Vec3,
    pub r: Quat,
    pub s: Vec3,
}

/// Onde a pata está num quadro.
#[derive(Clone, Copy, Debug)]
pub struct Pe {
    pub alvo: Vec3,
    /// Graus que o calcanhar sobe para a frente (+) ou fica para trás (−).
    pub calcanhar: f32,
    /// Graus que os dedos pendem.
    pub dedos: f32,
    /// O alvo acompanha o tronco (bicho caído, deitado ou no ar) em vez de ficar no chão.
    pub no_corpo: bool,
}

/// Gota, brasa ou lasca que se soltou do corpo: posição, raio em px e papel de cor.
#[derive(Clone, Debug)]
pub struct Solto {
    pub p: Vec3,
    pub r: f32,
    pub cor: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Olhar {
    Aberto,
    Fechado,
}

#[derive(Clone, Debug)]
pub struct Pose {
    pub raiz: Vec3,
    pub giro: Quat,
    pub rot: Vec<Quat>,
    pub esc: Vec<Vec3>,
    pub pes: Vec<Pe>,
    pub olhar: Olhar,
    pub soltos: Vec<Solto>,
    /// Parte do corpo que já se desfez, de baixo para cima (0 a 1).
    pub some: f32,
    /// Quanto as peças já se soltaram e caíram (0 a 1).
    pub cai: f32,
    /// Anda dentro do ciclo: move a barra do pano e as pregas.
    pub fase: f32,
    pub ms: u32,
}

impl Pose {
    pub fn parada(e: &Esqueleto) -> Pose {
        Pose {
            raiz: Vec3::ZERO,
            giro: Quat::IDENTITY,
            rot: vec![Quat::IDENTITY; e.nos.len()],
            esc: vec![Vec3::ONE; e.nos.len()],
            pes: e.pernas.iter().map(|p| Pe { alvo: p.pe, calcanhar: 0.0, dedos: 0.0, no_corpo: false }).collect(),
            olhar: Olhar::Aberto,
            soltos: vec![],
            some: 0.0,
            cai: 0.0,
            fase: 0.0,
            ms: 100,
        }
    }
}

pub fn rx(g: f32) -> Quat {
    Quat::from_rotation_x(g.to_radians())
}
pub fn ry(g: f32) -> Quat {
    Quat::from_rotation_y(g.to_radians())
}
pub fn rz(g: f32) -> Quat {
    Quat::from_rotation_z(g.to_radians())
}

fn arco(a: Vec3, b: Vec3) -> Quat {
    let (a, b) = (a.normalize_or(Vec3::NEG_Y), b.normalize_or(Vec3::NEG_Y));
    if a.dot(b) < -0.9995 { Quat::from_axis_angle(a.any_orthonormal_vector(), PI) } else { Quat::from_rotation_arc(a, b) }
}

/// Resolve a pose: do tronco para as pontas, e as patas até o alvo (ou até onde alcançam).
pub fn posar(e: &Esqueleto, p: &Pose) -> Vec<Junta> {
    let mut o: Vec<Junta> = Vec::with_capacity(e.nos.len());
    for (i, n) in e.nos.iter().enumerate() {
        let (a, r, s) = match n.pai {
            None => (n.a + p.raiz, p.giro * p.rot[i], p.esc[i]),
            Some(k) => {
                let q = &o[k];
                (q.a + q.r * ((n.a - e.nos[k].a + n.gonzo - p.rot[i] * n.gonzo) * q.s), q.r * p.rot[i] * n.gira, q.s * p.esc[i])
            }
        };
        o.push(Junta { a, b: a + r * ((n.b - n.a) * s), r, s });
    }
    for (l, pe) in e.pernas.iter().zip(&p.pes) {
        let [i1, i2, i3, i4] = l.ossos;
        let base = o[i1].r;
        // O tronco leva a pata junto quando ela não está no chão.
        let (alvo, chao) = if pe.no_corpo { (e.nos[0].a + p.raiz + p.giro * (pe.alvo - e.nos[0].a), p.giro) } else { (pe.alvo, giro_no_chao(p.giro)) };
        let v = |i: usize| e.nos[i].b - e.nos[i].a;
        let q3 = chao * rx(pe.calcanhar);
        let tornozelo = alvo - q3 * v(i3);
        let (mut h, l1, l2) = (o[i1].a, v(i1).length(), v(i2).length());
        if !pe.no_corpo {
            let fora = (pe.alvo - h - chao * (l.pe - e.nos[i1].a)).dot(chao * Vec3::Z);
            h += chao * Vec3::Z * (fora * l.corre[0]).clamp(-l.corre[1], l.corre[1]);
        }
        let d = tornozelo - h;
        let dist = d.length().clamp((l1 - l2).abs() + 0.01, (l1 + l2) * 0.999);
        let dir = d.normalize_or(Vec3::NEG_Y);
        let polo = chao * l.polo;
        let lado = (polo - dir * polo.dot(dir)).normalize_or(dir.any_orthonormal_vector());
        let x = (l1 * l1 - l2 * l2 + dist * dist) / (2.0 * dist);
        let joelho = h + dir * x + lado * (l1 * l1 - x * x).max(0.0).sqrt();
        let fim = h + dir * dist;
        let ponta = fim + q3 * v(i3);
        let mut por = |i: usize, a: Vec3, b: Vec3, base: Quat| {
            o[i] = Junta { a, b, r: arco(base * v(i), b - a) * base, s: Vec3::ONE };
        };
        por(i1, h, joelho, base);
        por(i2, joelho, fim, base);
        por(i3, fim, ponta, chao);
        let q4 = chao * rx(pe.dedos);
        o[i4] = Junta { a: ponta, b: ponta + q4 * v(i4), r: q4, s: Vec3::ONE };
    }
    o
}

/// Só a guinada do corpo: a pata no chão não se inclina com o tronco.
fn giro_no_chao(q: Quat) -> Quat {
    let f = q * Vec3::Z;
    Quat::from_rotation_y(f.x.atan2(f.z))
}

/// Parte já em px, com o lado resolvido e a cor de cada zona numa forma própria (é o que o pintor entende).
pub struct Peca {
    pub p: Parte,
    pub ossos: Vec<(usize, bool)>,
    /// Primeira forma; as zonas vêm logo depois, na ordem.
    pub forma: usize,
    /// +1 é o lado esquerdo do bicho, −1 o direito, 0 o meio.
    pub lado: f32,
    /// Onde fica cada mancha de cada zona: trecho, volta e raio. Sorteadas no bicho parado: se fossem a cada
    /// quadro, pulariam de lugar quando o corpo estica.
    manchas: Vec<Vec<[f32; 3]>>,
}

/// Raio mínimo, em px, para uma peça comprida não sumir na contagem dos subpixels.
const FINO: f32 = 0.9;

/// Abre os espelhos e prepara as formas do pintor. `rampa` dá o nome da rampa de cada papel de cor.
pub fn pecas(b: &Bicho, e: &Esqueleto, acao: &str) -> (Vec<Peca>, Vec<Forma>) {
    let (mut l, mut formas) = (vec![], vec![]);
    for p in b.partes.iter().filter(|p| crate::modelo::na_acao(&p.acoes, acao)) {
        for vira in if p.espelha { vec![false, true] } else { vec![false] } {
            let mut q = p.clone();
            if p.espelha {
                q.nome = format!("{}_{}", p.nome, if vira { "r" } else { "l" });
            }
            if vira {
                q.ossos.iter_mut().for_each(|o| *o = troca(o));
                q.caminho.iter_mut().for_each(|c| c[0] = -c[0]);
                (q.centro[0], q.gira[1], q.gira[2]) = (-q.centro[0], -q.gira[1], -q.gira[2]);
            }
            let ossos: Vec<(usize, bool)> = q.ossos.iter().filter_map(|n| Some((e.osso(n.trim_start_matches('-'))?, n.starts_with('-')))).collect();
            let lado = if vira { -1.0 } else if p.espelha { 1.0 } else { 0.0 };
            let forma = formas.len();
            let base = Forma { nome: q.nome.clone(), tipo: "malha".into(), ossos: q.ossos.clone(), rampa: q.cor.clone(), tom: q.tom, metal: q.brilho, quina: q.quina, tampa: q.tampa, textura: q.textura.clone(), fino: q.fino, solta: q.solta, ..Default::default() };
            formas.push(base.clone());
            formas.extend(q.zonas.iter().map(|z| Forma { rampa: if z.cor.is_empty() { q.cor.clone() } else { z.cor.clone() }, tom: q.tom + z.tom, ..base.clone() }));
            l.push(Peca { p: q, ossos, forma, lado, manchas: vec![] });
        }
    }
    let parado = posar(e, &Pose::parada(e));
    for pc in l.iter_mut().filter(|pc| pc.p.zonas.iter().any(|z| z.manchas > 0)) {
        if let Some((_, _, pts)) = massa(b, e, pc, &parado, None, 0.0) {
            pc.manchas = semear(&pc.p, b.altura, pc.lado, &pts);
        }
    }
    (l, formas)
}

pub fn troca(n: &str) -> String {
    if let Some(r) = n.strip_suffix("_l") { format!("{r}_r") } else if let Some(l) = n.strip_suffix("_r") { format!("{l}_l") } else { n.into() }
}

/// Um ponto da malha, com o que as zonas perguntam: a normal nos eixos do bicho parado e o trecho.
struct Ponto {
    /// Posição na própria superfície, sem a pose: as manchas não escorregam quando o bicho se mexe.
    l: Vec3,
    n: Vec3,
    t: f32,
    an: f32,
}

/// Sorteia onde cai cada mancha, sem deixar que se amontoem: entre doze lugares, fica o mais longe das outras.
fn semear(p: &Parte, k: f32, lado: f32, pts: &[Ponto]) -> Vec<Vec<[f32; 3]>> {
    let semente = semente(&p.nome);
    p.zonas
        .iter()
        .enumerate()
        .map(|(iz, z)| {
            let mut c: Vec<(Vec3, [f32; 3])> = vec![];
            let serve: Vec<&Ponto> = pts.iter().filter(|q| no_trecho(z, q.t) && do_lado(z, q, lado, 0.0)).collect();
            for i in 0..if serve.is_empty() { 0 } else { z.manchas.min(40) } {
                let longe = (0..12).map(|j| serve[((hash(i as i32 * 31 + j, iz as i32, semente) * serve.len() as f32) as usize).min(serve.len() - 1)]).max_by(|a, b| {
                    let d = |q: &Ponto| c.iter().map(|x| (x.0 - q.l).length()).fold(f32::MAX, f32::min);
                    d(a).total_cmp(&d(b))
                });
                c.extend(longe.map(|q| (q.l, [q.t, q.an, z.raio * k * (0.7 + 0.6 * hash(i as i32, 7 + iz as i32, semente))])));
            }
            c.into_iter().map(|x| x.1).collect()
        })
        .collect()
}

/// Cor (0 = a da parte, k = a da zona k) em cada quadrado da grade.
fn pintar_zonas(pc: &Peca, pts: &[Ponto], nu: usize, nv: usize) -> Option<Cor> {
    let (p, lado) = (&pc.p, pc.lado);
    if p.zonas.is_empty() {
        return None;
    }
    // A mancha vai para o ponto da pele em que nasceu, onde quer que ele esteja agora.
    let centros: Vec<Vec<(Vec3, f32)>> = pc
        .manchas
        .iter()
        .map(|l| {
            l.iter()
                .filter_map(|&[t, an, r]| {
                    let d = |q: &Ponto| (q.t - t).abs() + ((q.an - an + PI).rem_euclid(TAU) - PI).abs() / TAU;
                    pts.iter().min_by(|a, b| d(a).total_cmp(&d(b))).map(|q| (q.l, r))
                })
                .collect()
        })
        .collect();
    let cor = |q: &Ponto| -> (u8, i8) {
        let mut v = 0;
        for (iz, z) in p.zonas.iter().enumerate() {
            let dente = if z.dente > 0.0 { let x = (q.t * 9.0 + q.an / TAU * 7.0).fract(); z.dente * (1.0 - (2.0 * x - 1.0).abs() - 0.5) } else { 0.0 };
            let faixa = z.listras <= 0.0 || { let t = (q.t - z.trecho[0]) / (z.trecho[1] - z.trecho[0]).max(1e-3); (t * z.listras + dente).rem_euclid(1.0) < z.cheio };
            let mancha = z.manchas == 0 || centros.get(iz).is_some_and(|l| l.iter().any(|c| (c.0 - q.l).length() < c.1));
            if no_trecho(z, q.t + if z.lado.is_empty() { dente * 0.5 } else { 0.0 }) && do_lado(z, q, lado, dente) && faixa && mancha {
                v = iz + 1;
            }
        }
        (v as u8, 0)
    };
    // O quadrado leva a cor do canto: com a malha fina das partes com zona, a borda erra menos de 1 px.
    let mut o = Vec::with_capacity(nu * nv * 2);
    for v in 0..nv - 1 {
        for u in 0..nu {
            let c = cor(&pts[v * nu + u]);
            o.extend([c, c]);
        }
    }
    Some(Cor::Tri(Arc::new(o)))
}

fn no_trecho(z: &Zona, t: f32) -> bool {
    // As pontas valem até o fim da tampa.
    (t >= z.trecho[0] || (z.trecho[0] <= 0.0 && t < 0.02)) && (t <= z.trecho[1] || z.trecho[1] >= 1.0)
}

fn do_lado(z: &Zona, q: &Ponto, lado: f32, dente: f32) -> bool {
    let fora = Vec3::X * if lado < 0.0 { -1.0 } else { 1.0 };
    let d = match z.lado.as_str() {
        "baixo" => Vec3::NEG_Y,
        "cima" => Vec3::Y,
        "frente" => Vec3::Z,
        "tras" => Vec3::NEG_Z,
        "fora" => fora,
        "dentro" => -fora,
        _ => return true,
    };
    // Fração da volta → ângulo em torno do lado.
    q.n.dot(d) >= ((z.ate + dente).clamp(0.0, 1.0) * PI).cos()
}

/// Anel de um tubo: centro, os dois eixos da seção já divididos pelo raio, a direção e meia folga até o vizinho.
pub struct Anel {
    c: Vec3,
    x: Vec3,
    z: Vec3,
    tan: Vec3,
    folga: f32,
    raio: f32,
}

/// A massa vista como campo: 1 na superfície, mais para fora.
pub enum Campo {
    Tubo(Vec<Anel>),
    Bola { c: Vec3, r: Quat, raio: Vec3 },
}

impl Campo {
    /// Valor do campo em `p` e para onde ele cresce.
    fn em(&self, p: Vec3) -> (f32, Vec3) {
        match self {
            Campo::Bola { c, r, raio } => {
                let l = r.inverse() * (p - *c) / *raio;
                (l.length(), *r * (l / *raio))
            }
            Campo::Tubo(l) => {
                let Some(a) = l.iter().min_by(|a, b| (p - a.c).length_squared().total_cmp(&(p - b.c).length_squared())) else { return (f32::MAX, Vec3::ZERO) };
                let d = p - a.c;
                // Só além da ponta a distância ao longo do tubo conta.
                let t = d.dot(a.tan);
                let t = t.signum() * (t.abs() - a.folga).max(0.0) / a.raio;
                let (u, v) = (d.dot(a.x), d.dot(a.z));
                ((u * u + v * v + t * t).sqrt(), a.x * u + a.z * v + a.tan * (t / a.raio))
            }
        }
    }
}

/// Junta as massas numa pele só: perto da emenda a normal de uma vira aos poucos a da outra. Sem isto cada
/// ombro é uma bola encostada no tronco.
pub fn fundir(gs: &mut [(usize, Grade)], campos: &[(usize, Campo)], funde: &[bool]) {
    for (i, g) in gs.iter_mut().filter(|g| funde.get(g.0).copied().unwrap_or(false)) {
        let (lo, hi) = g.p.iter().fold((Vec3::MAX, Vec3::MIN), |a, &p| (a.0.min(p), a.1.max(p)));
        // Só as massas vizinhas interessam.
        let perto: Vec<&Campo> = campos
            .iter()
            .filter(|c| c.0 != *i && funde[c.0])
            .map(|c| &c.1)
            .filter(|c| match c {
                Campo::Bola { c, raio, .. } => (c.clamp(lo, hi) - *c).length() < raio.max_element() * 1.6,
                Campo::Tubo(l) => l.iter().any(|a| (a.c.clamp(lo, hi) - a.c).length() < a.raio * 2.4),
            })
            .collect();
        if perto.is_empty() {
            continue;
        }
        for (p, n) in g.p.iter().zip(g.n.iter_mut()) {
            let mut soma = *n;
            for c in &perto {
                let (f, d) = c.em(*p);
                if f < 1.7 {
                    soma += d.normalize_or_zero() * (-7.0 * (f - 1.0).max(-0.1)).exp();
                }
            }
            *n = soma.normalize_or(*n);
        }
    }
}

/// Raio com o mínimo que aparece; ponta que termina em zero continua ponta.
fn grosso(r: f32, k: f32, ponta: bool) -> f32 {
    let r = r * k;
    if ponta { r.max(0.35) } else { r.max(FINO) }
}

/// Tubo por uma linha de centros. `linha`: ponto, giro em relação ao repouso e quanto o raio cresce ali.
fn tubo(id: usize, p: &Parte, linha: &[(Vec3, Quat, f32)], raio: Vec3, k: f32, fase: f32) -> (Grade, Campo, Vec<Ponto>) {
    let mut ac = vec![0.0f32];
    for w in linha.windows(2) {
        ac.push(ac[ac.len() - 1] + (w[1].0 - w[0].0).length());
    }
    let total = ac[ac.len() - 1].max(1e-3);
    let ponto = |t: f32| -> (Vec3, Quat, f32) {
        let s = t.clamp(0.0, 1.0) * total;
        let i = ac.partition_point(|&a| a <= s).clamp(1, linha.len() - 1);
        let u = ((s - ac[i - 1]) / (ac[i] - ac[i - 1]).max(1e-6)).clamp(0.0, 1.0);
        let (a, b) = (linha[i - 1], linha[i]);
        (a.0.lerp(b.0, u), a.1.slerp(b.1, u * u * (3.0 - 2.0 * u)), a.2 + (b.2 - a.2) * u)
    };
    let fino = !p.zonas.is_empty();
    let grande = p.perfil.iter().map(|q| (q[1] * raio.x).max(q[2] * raio.y)).fold(0.0, f32::max);
    let nu = if fino { ((grande * 5.5) as usize).clamp(14, 120) } else { ((grande * 2.4) as usize).clamp(10, 44) }.max((p.dobras * 6.0) as usize);
    let n = ((total / if fino { 1.0 } else { 2.2 }) as usize).clamp(6, 140);
    // (t, escala do raio, avanço da tampa)
    let mut ts: Vec<(f32, f32, f32)> = (0..4).map(|i| { let a = i as f32 / 4.0 * FRAC_PI_2; (0.0, a.sin(), -a.cos() * p.tampa[0]) }).collect();
    ts.extend((0..=n).map(|i| (i as f32 / n as f32, 1.0, 0.0)));
    ts.extend((0..4).rev().map(|i| { let a = i as f32 / 4.0 * FRAC_PI_2; (1.0, a.sin(), a.cos() * p.tampa[1]) }));
    let nv = ts.len();
    let mut g = Grade { forma: id, nu, nv, volta: true, p: vec![], l: vec![], n: vec![], dois_lados: false, tri: None, cor: None };
    let (mut eixo, mut giros, mut antes) = (vec![], vec![], Vec3::ZERO);
    let (passo, mut campo) = (total / n as f32, vec![]);
    let pula = ((2.0 / passo) as usize).max(1);
    let pontudo = [p.perfil[0][1] < 0.012, p.perfil[p.perfil.len() - 1][1] < 0.012];
    for (it, &(t, esc, av)) in ts.iter().enumerate() {
        let (c, q, incha) = ponto(t);
        let tan = (ponto(t + 0.03).0 - ponto(t - 0.03).0).normalize_or(Vec3::Y);
        let (a, b) = perfil(&p.perfil, t);
        let ponta = (t < 0.5 && pontudo[0]) || (t > 0.5 && pontudo[1]);
        let (a, b) = (grosso(a, raio.x * incha, ponta), grosso(b, raio.y * incha, ponta));
        // Largura: o lado do bicho; em tubo deitado de lado (pata de aranha), a frente dele.
        let x = q * Vec3::X;
        let mut x = x - tan * x.dot(tan);
        if x.length() < 0.30 {
            let z = q * Vec3::Z;
            x = z - tan * z.dot(tan);
        }
        let mut x = x.normalize_or(Vec3::X);
        if x.dot(antes) < 0.0 {
            x = -x;
        }
        antes = x;
        let z = x.cross(tan);
        if av == 0.0 && esc == 1.0 && (it % pula == 0 || t == 0.0 || t == 1.0) {
            campo.push(Anel { c, x: x / a, z: z / b, tan, folga: passo * pula as f32, raio: a.min(b) });
        }
        let c = c + tan * av * a.min(b) * 0.9;
        let chata = if esc < 1.0 && av == 0.0 { if t < 0.5 { 0.5 } else { -0.5 } } else { 0.0 };
        eixo.push(c - tan * av * 0.5 + tan * chata * a.min(b));
        giros.push(q);
        for u in 0..nu {
            let an = u as f32 / nu as f32 * TAU;
            let (cx, cz) = secao(an, p.quina);
            let fd = if p.dobras > 0.0 { 1.0 + p.funda * k / a.max(1.0) * (p.dobras * an + fase * TAU).sin() * t } else { 1.0 };
            g.p.push(c + x * (cx * a * esc * fd) + z * (cz * b * esc * fd));
            g.l.push(Vec3::new(cx * a * esc, t * total + av * a.min(b) * 0.9, cz * b * esc));
        }
    }
    normais(&mut g, &eixo);
    let pts = (0..if fino { nu * nv } else { 0 }).map(|i| Ponto { l: g.l[i], n: giros[i / nu].inverse() * g.n[i], t: ts[i / nu].0, an: (i % nu) as f32 / nu as f32 * TAU }).collect();
    (g, Campo::Tubo(campo), pts)
}

/// Semente das manchas: o nome sem o lado, para os dois lados saírem iguais, espelhados.
fn semente(n: &str) -> u32 {
    n.trim_end_matches("_l").trim_end_matches("_r").bytes().fold(17u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32))
}

fn giro_da_parte(p: &Parte) -> Quat {
    Quat::from_euler(glam::EulerRot::YXZ, p.gira[1].to_radians(), p.gira[0].to_radians(), p.gira[2].to_radians())
}

fn bola(id: usize, p: &Parte, o: &Junta, esc: Vec3) -> (Grade, Campo, Vec<Ponto>) {
    let giro = giro_da_parte(p);
    let c = v3(p.centro) * esc;
    let q = if p.tipo == "caixa" { p.quina.max(6.0) } else { p.quina };
    let r = (v3(p.tamanho) * esc).max(Vec3::splat(FINO));
    let fino = !p.zonas.is_empty();
    let (nu, nv) = if fino { (((r.max_element() * 5.5) as usize).clamp(16, 120), ((r.max_element() * 3.0) as usize).clamp(12, 70)) } else { (((r.max_element() * 2.4) as usize).clamp(12, 44), ((r.max_element() * 1.2) as usize).clamp(9, 22)) };
    let mut g = Grade { forma: id, nu, nv, volta: true, p: vec![], l: vec![], n: vec![], dois_lados: false, tri: None, cor: None };
    let mut pts = vec![];
    for v in 0..nv {
        let b = (v as f32 / (nv - 1) as f32 - 0.5) * PI;
        let (cb, sb) = secao(b, q);
        for u in 0..nu {
            let an = u as f32 / nu as f32 * TAU;
            let (cx, cz) = secao(an, q);
            let l = Vec3::new(cx * cb.max(0.0), sb, cz * cb.max(0.0)) * r;
            // Normal exata da superelipsoide.
            let w = l / r;
            let e = q.clamp(1.2, 12.0) - 1.0;
            let n = giro * (Vec3::new(w.x.signum() * w.x.abs().powf(e), w.y.signum() * w.y.abs().powf(e), w.z.signum() * w.z.abs().powf(e)) / r).normalize_or(Vec3::Y);
            g.p.push(o.a + o.r * (c + giro * l));
            g.l.push(l);
            g.n.push((o.r * n).normalize_or(Vec3::Y));
            pts.push(Ponto { l, n, t: (sb + 1.0) * 0.5, an });
        }
    }
    (g, Campo::Bola { c: o.a + o.r * c, r: o.r * giro, raio: r }, pts)
}

/// Cone de pelo, espinho ou chifre pequeno.
fn ponta(id: usize, a: Vec3, b: Vec3, raio: f32) -> Grade {
    let (nu, nv) = (8, 5);
    let d = (b - a).normalize_or(Vec3::Y);
    let x = d.any_orthonormal_vector();
    let z = d.cross(x);
    let mut g = Grade { forma: id, nu, nv, volta: true, p: vec![], l: vec![Vec3::ZERO; nu * nv], n: vec![], dois_lados: false, tri: None, cor: None };
    let mut eixo = vec![];
    for v in 0..nv {
        let t = v as f32 / (nv - 1) as f32;
        let r = (raio.max(FINO) * (1.0 - t)).max(0.3);
        let c = a.lerp(b, t);
        eixo.push(c);
        for u in 0..nu {
            let (s, co) = (u as f32 / nu as f32 * TAU).sin_cos();
            g.p.push(c + x * (co * r) + z * (s * r));
        }
    }
    normais(&mut g, &eixo);
    g
}

/// Folha entre linhas de pontos: pano da asa, `linhas[v][u]`. É fina e deixa passar a luz: os dois lados são
/// iluminados como se vistos de cima, senão a asa vista por baixo sairia preta.
fn folha(id: usize, linhas: &[Vec<Vec3>]) -> Grade {
    let (nv, nu) = (linhas.len(), linhas[0].len());
    let mut g = Grade { forma: id, nu, nv, volta: false, p: linhas.iter().flatten().copied().collect(), l: vec![Vec3::ZERO; nu * nv], n: vec![], dois_lados: false, tri: None, cor: None };
    let eixo: Vec<Vec3> = linhas.iter().map(|l| l[nu / 2]).collect();
    normais(&mut g, &eixo);
    for n in &mut g.n {
        let cima = if n.y < 0.0 { -*n } else { *n };
        *n = (cima * 0.50 + Vec3::Y * 0.70).normalize_or(Vec3::Y);
    }
    g
}

/// Barriga da asa: quanto o pano, estufado para o lado das costas, sai da reta entre `a` e `b`. É o que a mantém
/// à vista quando ela aponta para quem olha.
fn barriga(a: Vec3, b: Vec3, vao: Vec3, lado: f32, quanto: f32) -> Vec3 {
    vao.cross(b - a).normalize_or(Vec3::ZERO) * lado * (b - a).length() * quanto
}

/// Pano esticado entre o braço, os dedos e o corpo, com a barra em curvas para dentro.
/// Ossos: braço, antebraço, dedos do mais aberto ao mais fechado e, por último, o do corpo, onde `centro` prende.
fn membrana(id: usize, pc: &Peca, o: &[Junta], esc: Vec3) -> Vec<Grade> {
    let p = &pc.p;
    let j: Vec<&Junta> = pc.ossos.iter().map(|x| &o[x.0]).collect();
    let (braco, ante, corpo) = (j[0], j[1], j[j.len() - 1]);
    let presa = corpo.a + corpo.r * (v3(p.centro) * esc);
    let punho = ante.b;
    let pontas: Vec<Vec3> = j[2..j.len() - 1].iter().map(|d| d.b).chain([presa]).collect();
    let funda = if p.funda > 0.0 { p.funda } else { 0.22 };
    let mut out = vec![];
    for (i, w) in pontas.windows(2).enumerate() {
        let ultimo = i + 2 == pontas.len();
        let (nu, nv) = (12, 12);
        let linhas: Vec<Vec<Vec3>> = (0..nv)
            .map(|v| {
                let r = v as f32 / (nv - 1) as f32;
                (0..nu)
                    .map(|u| {
                        let a = u as f32 / (nu - 1) as f32;
                        // Do lado do corpo, o pano nasce ao longo do braço; entre os dedos, do punho.
                        let dentro = if !ultimo { punho } else if a < 0.5 { punho.lerp(ante.a, a * 2.0) } else { ante.a.lerp(braco.a, a * 2.0 - 1.0) };
                        let barra = w[0].lerp(w[1], a);
                        let barra = barra + (dentro - barra) * funda * 4.0 * a * (1.0 - a);
                        dentro.lerp(barra, r) + barriga(dentro, barra, w[0] - w[1], pc.lado, 0.16 * (4.0 * a * (1.0 - a)).sqrt() * (PI * r).sin())
                    })
                    .collect()
            })
            .collect();
        out.push(folha(id, &linhas));
    }
    out
}

/// Asa de penas: o mesmo pano, com a barra em pontas arredondadas, uma linha escura entre as penas e as
/// coberturas (o terço da frente) na cor da parte; o resto leva a cor da primeira zona, se houver.
fn penas(id: usize, pc: &Peca, o: &[Junta], esc: Vec3) -> Vec<Grade> {
    let p = &pc.p;
    let j: Vec<&Junta> = pc.ossos.iter().map(|x| &o[x.0]).collect();
    let (braco, ante, corpo) = (j[0], j[1], j[j.len() - 1]);
    let presa = corpo.a + corpo.r * (v3(p.centro) * esc);
    let dedo = j[2];
    // Borda da frente, do ombro à ponta, e a de trás, do corpo à ponta.
    let frente = [braco.a, braco.b, ante.b, dedo.b];
    let tras: Vec<Vec3> = [presa].into_iter().chain(j[2..j.len() - 1].iter().rev().map(|d| d.b)).collect();
    let em = |l: &[Vec3], t: f32| -> Vec3 {
        let s = t.clamp(0.0, 1.0) * (l.len() - 1) as f32;
        let i = (s as usize).min(l.len() - 2);
        l[i].lerp(l[i + 1], s - i as f32)
    };
    let n = p.n.max(5);
    let (nu, nv) = (n * 6 + 1, 12);
    let funda = if p.funda > 0.0 { p.funda } else { 0.16 };
    let linhas: Vec<Vec<Vec3>> = (0..nv)
        .map(|v| {
            let r = v as f32 / (nv - 1) as f32;
            (0..nu)
                .map(|u| {
                    let t = u as f32 / (nu - 1) as f32;
                    let pena = (t * n as f32).fract();
                    let corte = 1.0 - funda * (1.0 - (PI * pena).sin().max(0.0).powf(0.6));
                    let (a, b) = (em(&frente, t), em(&tras, t));
                    a.lerp(b, r * corte) + barriga(a, b, dedo.b - braco.a, pc.lado, 0.14 * (PI * r).sin())
                })
                .collect()
        })
        .collect();
    let mut g = folha(id, &linhas);
    let resto = (!p.zonas.is_empty()) as u8;
    let mut cor = Vec::with_capacity((nu - 1) * (nv - 1) * 2);
    for v in 0..nv - 1 {
        for u in 0..nu - 1 {
            let longa = v * 5 >= (nv - 1) * 2;
            let risco = longa && u % 6 == 0;
            cor.extend([(if longa { resto } else { 0 }, if risco { -22 } else { 0 }); 2]);
        }
    }
    g.cor = Some(Cor::Tri(Arc::new(cor)));
    vec![g]
}

/// De onde a parte se mede e quanto ela cresce com o osso.
fn apoio(b: &Bicho, e: &Esqueleto, pc: &Peca, o: &[Junta]) -> (Junta, Vec3, Vec3) {
    let (i0, do_fim) = pc.ossos[0];
    // Numa peça solta sobre o osso, "-osso" mede a partir do fim dele.
    let do_fim = do_fim && (pc.p.tipo != "tubo" || pc.p.caminho.len() >= 2);
    let j0 = Junta { a: if do_fim { o[i0].b } else { o[i0].a }, ..o[i0] };
    let esc = j0.s * b.altura * e.nos[i0].esc;
    // Raio: largura (x) e a outra medida, que num osso em pé é a frente e num deitado é a altura.
    let v = e.nos[i0].b - e.nos[i0].a;
    (j0, esc, Vec3::new(esc.x, if v.y.abs() > v.z.abs() { esc.z } else { esc.y }, 0.0))
}

/// Balanço de chama ou fita no ponto `t` de uma ponta (0 = presa, 1 = solta). `q` desencontra uma da outra.
fn treme(p: &Parte, k: f32, t: f32, q: f32, fase: f32) -> Vec3 {
    let a = TAU * (fase * 2.0 - t * 0.6 + q);
    Vec3::new(a.sin(), 0.5 * (a + 1.0).sin(), 0.6 * a.cos()) * p.tremula * k * t * t
}

/// Linha de centros da parte: a própria, ou a dos ossos.
fn linha(b: &Bicho, e: &Esqueleto, pc: &Peca, o: &[Junta], antes: Option<&[Junta]>, fase: f32) -> Vec<(Vec3, Quat, f32)> {
    let (p, i0) = (&pc.p, pc.ossos[0].0);
    let (j0, esc, _) = apoio(b, e, pc, o);
    if p.caminho.len() >= 2 {
        // Mola: a ponta fica onde o osso estava no quadro anterior.
        let velha = antes.map(|a| apoio(b, e, pc, a).0.a);
        let atrasa = |q: Vec3, t: f32| -> Vec3 {
            let w = j0.a + j0.r * q;
            antes.zip(velha).map_or(w, |(a, v)| w.lerp(v + a[i0].r * q, p.mola * t))
        };
        // Em `pontas`, gira é a direção delas, não a da linha.
        let giro = if p.tipo == "pontas" { Quat::IDENTITY } else { giro_da_parte(p) };
        let (c0, n) = (v3(p.centro) * esc, (p.caminho.len() - 1) as f32);
        let mexe = p.tipo == "tubo" && p.tremula > 0.0;
        let q0 = semente(&p.nome) as f32 * 0.37 + pc.lado * 0.21;
        return (p.caminho.iter().enumerate())
            .map(|(i, &q)| {
                let t = i as f32 / n;
                (atrasa(c0 + giro * (v3(q) * esc), t) + if mexe { treme(p, b.altura, t, q0.fract(), fase) } else { Vec3::ZERO }, j0.r * giro, 1.0)
            })
            .collect();
    }
    let mut l: Vec<(Vec3, Quat, f32)> = vec![];
    for (n, &(i, tras)) in pc.ossos.iter().enumerate() {
        // Gomo que encolhe engorda: a escala de cada osso vale no trecho dele.
        let q = |i: usize| o[i].s.x / j0.s.x;
        let junta = pc.ossos.get(n + 1).map_or(q(i), |x| (q(i) + q(x.0)) * 0.5);
        let (a, z) = if tras { (o[i].b, o[i].a) } else { (o[i].a, o[i].b) };
        let prox = pc.ossos.get(n + 1).map_or(o[i].r, |x| o[i].r.slerp(o[x.0].r, 0.5));
        if n == 0 || (l[l.len() - 1].0 - a).length() > 0.5 {
            l.push((a, o[i].r, q(i)));
        }
        l.push((a.lerp(z, 0.5), o[i].r, q(i)));
        l.push((z, prox, junta));
    }
    let fora = v3(p.centro) * esc;
    l.iter_mut().for_each(|q| q.0 += q.1 * fora);
    l
}

/// Tubo, bola ou caixa: a malha, o campo da massa e, se há zonas de cor, os pontos da pele.
fn massa(b: &Bicho, e: &Esqueleto, pc: &Peca, o: &[Junta], antes: Option<&[Junta]>, fase: f32) -> Option<(Grade, Campo, Vec<Ponto>)> {
    let (j0, esc, raio) = apoio(b, e, pc, o);
    match pc.p.tipo.as_str() {
        "tubo" => Some(tubo(pc.forma, &pc.p, &linha(b, e, pc, o, antes, fase), raio, b.altura, fase)),
        "bola" | "caixa" => Some(bola(pc.forma, &pc.p, &j0, esc)),
        _ => None,
    }
}

/// As malhas de uma parte num quadro e o campo da massa, quando ela é uma.
pub fn malhas(b: &Bicho, e: &Esqueleto, pc: &Peca, o: &[Junta], antes: Option<&[Junta]>, fase: f32) -> (Vec<Grade>, Option<Campo>) {
    let (p, k) = (&pc.p, b.altura);
    let (j0, esc, raio) = apoio(b, e, pc, o);
    let (mut gs, campo) = if let Some((mut g, c, pts)) = massa(b, e, pc, o, antes, fase) {
        g.cor = pintar_zonas(pc, &pts, g.nu, g.nv);
        (vec![g], Some(c))
    } else {
        let gs = match p.tipo.as_str() {
            "pontas" => {
                let l = linha(b, e, pc, o, antes, fase);
                let q = |t: f32| { let s = t * (l.len() - 1) as f32; let i = (s as usize).min(l.len() - 2); (l[i].0.lerp(l[i + 1].0, s - i as f32), l[i].1.slerp(l[i + 1].1, s - i as f32)) };
                (0..p.n)
                    .map(|i| {
                        let t = if p.n == 1 { 0.0 } else { i as f32 / (p.n - 1) as f32 };
                        let (c, r) = q(t);
                        let (comp, larg) = perfil(&p.perfil, t);
                        let d = r * rz(-p.gira[2]) * rx(-p.gira[0]) * Vec3::Y;
                        ponta(pc.forma, c - d * larg * raio.x * 0.6, c + d * (comp * raio.x).max(1.4) + treme(p, k, 1.0, i as f32 * 0.37, fase), larg * raio.x)
                    })
                    .collect()
            }
            "coroa" => {
                // gira.x deita as pontas para trás em vez de girar o anel.
                let giro = Quat::from_euler(glam::EulerRot::YXZ, p.gira[1].to_radians(), 0.0, p.gira[2].to_radians());
                let (c, r) = (v3(p.centro) * esc, v3(p.tamanho) * esc);
                (0..p.n)
                    .map(|i| {
                        let an = (i as f32 + 0.5) / p.n as f32 * TAU;
                        let (s, co) = an.sin_cos();
                        let t = (co + 1.0) * 0.5;
                        let (comp, larg) = perfil(&p.perfil, 1.0 - t);
                        // Em volta do eixo Z do osso: 0 grau é em cima.
                        let fora = Vec3::new(s, co, 0.0);
                        let deita = p.gira[0].to_radians();
                        let d = giro * (fora * deita.cos() + Vec3::NEG_Z * deita.sin());
                        let a = c + giro * Vec3::new(s * r.x, co * r.y, 0.0);
                        let w = |q: Vec3| j0.a + j0.r * q;
                        ponta(pc.forma, w(a - d * larg * raio.x * 0.5), w(a + d * (comp * raio.x).max(1.4)) + treme(p, k, 1.0, i as f32 * 0.37, fase), larg * raio.x)
                    })
                    .collect()
            }
            "membrana" => membrana(pc.forma, pc, o, esc),
            _ => penas(pc.forma, pc, o, esc),
        };
        (gs, None)
    };
    if p.aceso > 0.0 {
        // Fogo não tem lado de sombra: as faces se viram para a luz, que vem de cima.
        gs.iter_mut().flat_map(|g| &mut g.n).for_each(|n| *n = n.lerp(Vec3::Y, p.aceso.min(1.0)).normalize_or(Vec3::Y));
    }
    (gs, campo)
}
