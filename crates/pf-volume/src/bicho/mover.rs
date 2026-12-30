//! Movimento procedural de cada plano de corpo. Um ciclo é uma função da fase; um golpe é uma lista de
//! poses-chave com o tempo de cada uma. Quem arrasta (cauda, pescoço, asa) lê os mesmos canais com atraso.

use super::corpo::{posar, ry, rz, Esqueleto, Junta, Olhar, Pe, Perna, Pose, Solto};
use super::{mover_patas, mover_solto, Bicho};
use pf_core::Res;
use pf_motion::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// O que se mexe. Comprimentos em frações da altura, ângulos em graus.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(usize)]
pub enum C {
    X,
    Y,
    Z,
    /// Frente do corpo sobe (+).
    Arfa,
    /// Tomba para o lado direito dele (+), as patas viram para o esquerdo.
    Rola,
    Guina,
    /// Coluna: arqueia (+) ou estica (−).
    Dobra,
    Torce,
    Pescoco,
    PescocoY,
    Cabeca,
    CabecaY,
    CabecaR,
    Boca,
    Cauda,
    CaudaY,
    /// Orelhas para trás.
    Orelha,
    /// Asa sobe (+), fecha, e vai para a frente.
    Asa,
    AsaPonta,
    AsaFecha,
    AsaVarre,
    /// Altura a mais (+) ou a menos (−); a largura compensa.
    Estica,
    /// 1 = olhos fechados.
    Olho,
    /// Patas da frente (ou o par da frente) e as outras.
    FrenteZ,
    FrenteY,
    TrasZ,
    TrasY,
    /// Uma pata da frente só, a do lado de quem olha.
    MaoX,
    MaoY,
    MaoZ,
    /// 1 = as patas acompanham o tronco.
    Solta,
    /// 1 = patas encolhidas junto do corpo.
    Encolhe,
    /// Braços e asinhas: graus que sobem, vão para a frente e abrem a pinça.
    Braco,
    BracoZ,
    Garra,
    Lingua,
    /// Quanto o corpo ondula, a mais (+) ou a menos (−) que o normal.
    Onda,
    /// Respingos: quanto já se espalharam (0 = nenhum).
    Gotas,
    /// Sopro, cuspe ou nuvem: quanto já saiu (0 = nada).
    Sopro,
    /// O corpo se desfaz de baixo para cima.
    Desfaz,
    /// As peças se soltam e caem.
    Desaba,
}
const NC: usize = C::Desaba as usize + 1;

#[derive(Clone, Copy, Debug)]
pub struct Canais([f32; NC]);
impl Canais {
    pub fn de(l: &[(C, f32)]) -> Canais {
        let mut c = Canais([0.0; NC]);
        l.iter().for_each(|&(k, v)| c.0[k as usize] = v);
        c
    }
    /// Espelha o que é de um lado só.
    fn para(mut self, lado: f32) -> Canais {
        for k in [C::X, C::Rola, C::Guina, C::Torce, C::PescocoY, C::CabecaY, C::CabecaR, C::CaudaY, C::MaoX] {
            self.0[k as usize] *= lado;
        }
        self
    }
    fn misto(&self, o: &Canais, t: f32) -> Canais {
        Canais(std::array::from_fn(|i| self.0[i] + (o.0[i] - self.0[i]) * t))
    }
}
impl std::ops::Index<C> for Canais {
    type Output = f32;
    fn index(&self, k: C) -> &f32 {
        &self.0[k as usize]
    }
}

/// Os canais ao longo do tempo, e os instantes em que há quadro.
pub struct Roteiro {
    pub ciclo: bool,
    pub dur: f32,
    pub quadros: Vec<(f32, u32)>,
    em: Box<dyn Fn(f32) -> Canais>,
}
impl Roteiro {
    pub fn ciclo(n: usize, ms: u32, quer: Option<usize>, f: impl Fn(f32) -> Canais + 'static) -> Roteiro {
        let dur = n as f32 * ms as f32;
        let n = quer.unwrap_or(n).max(2);
        let ms = (dur / n as f32).round().max(20.0) as u32;
        let dur = n as f32 * ms as f32;
        Roteiro { ciclo: true, dur, quadros: (0..n).map(|i| (i as f32 * ms as f32, ms)).collect(), em: Box::new(move |t| f((t / dur).rem_euclid(1.0))) }
    }
    /// Cada chave é um quadro: (ms na tela, canais fora do repouso).
    pub fn chaves(l: &[(u32, &[(C, f32)])], quer: Option<usize>, exagero: f32) -> Roteiro {
        let mut t = 0.0;
        let mut q = vec![];
        for (ms, c) in l {
            let mut c = Canais::de(c);
            // O exagero abre os gestos; olhos, sumiço e boca não passam do que são.
            for k in 0..NC {
                if ![C::Olho, C::Boca, C::Desfaz, C::Desaba, C::Solta, C::Encolhe, C::Rola, C::Gotas, C::Sopro].map(|c| c as usize).contains(&k) {
                    c.0[k] *= exagero;
                }
            }
            q.push((t, *ms, c));
            t += *ms as f32;
        }
        let dur = t;
        let quadros = match quer {
            Some(n) if n != q.len() => { let ms = (dur / n.max(2) as f32).round().max(20.0) as u32; (0..n.max(2)).map(|i| (i as f32 / (n.max(2) - 1) as f32 * q[q.len() - 1].0, ms)).collect() }
            _ => q.iter().map(|x| (x.0, x.1)).collect(),
        };
        let em = move |t: f32| {
            let i = q.partition_point(|x| x.0 <= t).clamp(1, q.len());
            let a = &q[i - 1];
            q.get(i).map_or(a.2, |b| a.2.misto(&b.2, ((t - a.0) / (b.0 - a.0).max(1.0)).clamp(0.0, 1.0)))
        };
        Roteiro { ciclo: false, dur, quadros, em: Box::new(em) }
    }
    /// Quadro mostrado no instante da chave `k` da lista original.
    pub fn perto(&self, t: f32) -> usize {
        (0..self.quadros.len()).min_by(|&a, &b| (self.quadros[a].0 - t).abs().total_cmp(&(self.quadros[b].0 - t).abs())).unwrap_or(0)
    }
}

/// Uma ação pronta para desenhar.
pub struct Cena {
    pub quadros: Vec<Pose>,
    pub ciclo: bool,
    /// (quadro, nome, osso onde acontece)
    pub eventos: Vec<(usize, String, String)>,
    /// px por segundo.
    pub vel: f32,
    pub origem: String,
}

pub struct MovOpt {
    pub quadros: Option<usize>,
    pub exagero: f32,
    /// Para que lado do bicho vão os gestos de um lado só (cair, sacudir): +1 esquerdo, −1 direito.
    pub lado: f32,
}

pub fn onda(ph: f32, atraso: f32) -> f32 {
    (TAU * (ph - atraso)).sin()
}
pub fn suave(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Tempo de quadro com o ritmo da receita, dentro do que um jogo usa.
pub fn ms(q: f32, ritmo: f32) -> u32 {
    (q / ritmo.clamp(0.3, 3.0)).round().clamp(30.0, 400.0) as u32
}

/// Como as patas se revezam.
pub struct Marcha {
    /// Fase em que cada pata pisa, na ordem do esqueleto.
    pub fases: Vec<f32>,
    /// Fração do ciclo no chão, das dianteiras e das traseiras.
    pub apoio: [f32; 2],
    /// Menos apoio que isto vira outra marcha.
    pub menor: f32,
    /// Quanto o corpo anda por ciclo, em px.
    pub passada: f32,
    pub alto: f32,
    /// Quanto o calcanhar rola do toque ao empurrão: 1 = bicho de dedos, 0 = pata de inseto.
    pub rola: f32,
}

impl Marcha {
    /// Onde está a pata `i` na fase `ph`: no apoio ela recua na velocidade do corpo; no ar, volta para a frente.
    pub fn pe(&self, e: &Esqueleto, i: usize, ph: f32, giro: Quat) -> Pe {
        let l = &e.pernas[i];
        let ap = self.apoio[l.tras as usize];
        let s = (ph - self.fases[i]).rem_euclid(1.0);
        let meia = self.passada * ap * 0.5;
        let casa = giro * l.pe;
        if s < ap - 1e-4 {
            let u = s / ap;
            Pe { alvo: casa + Vec3::Z * (meia - self.passada * s), calcanhar: self.rola * (-8.0 + if l.tras { 34.0 } else { 26.0 } * suave((u - 0.35) / 0.65)), dedos: 0.0, no_corpo: false }
        } else {
            let u = (s - ap) / (1.0 - ap);
            let sobe = (PI * u.powf(0.8)).sin().max(0.0);
            let dobra = (PI * u.powf(0.65)).sin().max(0.0);
            Pe { alvo: casa + Vec3::new(0.0, self.alto * sobe, -meia + 2.0 * meia * suave(u)), calcanhar: self.rola * (26.0 * (1.0 - u) - 8.0 * u + if l.tras { 30.0 } else { 58.0 } * dobra), dedos: self.rola * 45.0 * dobra, no_corpo: false }
        }
    }
    /// Quadro em que cada pata pisa.
    pub fn pisadas(&self, e: &Esqueleto, n: usize) -> Vec<(usize, String, String)> {
        let mut o: Vec<(usize, String, String)> = (0..e.pernas.len())
            .map(|i| ((((self.fases[i] * n as f32) - 1e-3).ceil() as usize) % n, "pisada".to_string(), e.nos[e.pernas[i].ossos[3]].nome.clone()))
            .collect();
        o.sort();
        o
    }
}

/// Quanto a pata que apoia fica longe do lugar dela no chão, em px.
pub fn no_ar(p: &Pose, i: usize, l: &Perna, j: &[Junta]) -> f32 {
    let pe = &p.pes[i];
    if pe.no_corpo || pe.alvo.y > 0.01 { 0.0 } else { (j[l.ossos[3]].a - pe.alvo).length() }
}

/// O ciclo com a passada que cabe na perna. O corpo desce quando as patas se abrem, até `desce` px; se ainda
/// falta, a pata que não chega ao chão apoia por menos tempo (é o que faz quem corre mais); e no limite da
/// marcha a passada encurta, sem passar de um terço: daí em diante é a receita que está errada, e `conferir` diz.
pub fn ao_alcance(e: &Esqueleto, marcha: Option<Marcha>, desce: f32, monta: impl Fn(Option<&Marcha>) -> Vec<Pose>) -> (Option<Marcha>, Vec<Pose>) {
    // Desce cada pose o quanto precisa, e diz quanto ainda falta às dianteiras e às traseiras.
    let descer = |q: &mut [Pose]| {
        let mut falta = [0.0f32; 2];
        for p in q {
            let mut resta = [0.0f32; 2];
            for _ in 0..=desce.round() as i32 {
                let j = posar(e, p);
                resta = [0.0; 2];
                e.pernas.iter().enumerate().for_each(|(i, l)| resta[l.tras as usize] = resta[l.tras as usize].max(no_ar(p, i, l, &j)));
                if resta[0].max(resta[1]) < 0.5 {
                    break;
                }
                p.raiz.y -= 1.0;
            }
            falta = [falta[0].max(resta[0]), falta[1].max(resta[1])];
        }
        falta
    };
    let Some(mut a) = marcha else {
        let mut q = monta(None);
        descer(&mut q);
        return (None, q);
    };
    let menor = a.passada * 0.67;
    loop {
        let mut q = monta(Some(&a));
        let (passo, falta) = (q.len() as f32, descer(&mut q));
        let mut curta = false;
        for (ap, _) in a.apoio.iter_mut().zip(falta).filter(|x| x.1 >= 0.5) {
            if *ap - 0.02 >= a.menor { *ap -= 0.02 } else { curta = true }
        }
        if falta.iter().all(|&f| f < 0.5) || curta && a.passada - passo < menor {
            return (Some(a), q);
        }
        if curta {
            a.passada -= passo;
        }
    }
}

/// Px inteiros por quadro: de lado, a pata no chão não treme entre duas colunas.
pub fn passada_inteira(p: f32, n: usize) -> f32 {
    (p / n as f32).round().max(1.0) * n as f32
}

pub fn cena(b: &Bicho, e: &Esqueleto, acao: &str, o: &MovOpt) -> Res<Cena> {
    let mov = b.acoes.get(acao).ok_or_else(|| format!("'{}' não tem a ação '{acao}'; tem {}", b.nome, b.em_ordem().join(", ")))?;
    let mut c = match b.plano.as_str() {
        "quadrupede" => mover_patas::quadrupede(b, e, mov, o),
        "bipede" => mover_patas::bipede(b, e, mov, o),
        "artropode" => mover_patas::artropode(b, e, mov, o),
        "serpente" => mover_solto::serpente(b, e, mov, o),
        "gosma" => mover_solto::gosma(b, e, mov, o),
        "flutuante" => mover_solto::flutuante(b, e, mov, o),
        "planta" => mover_solto::planta(b, e, mov, o),
        "bau" => mover_solto::bau(b, e, mov, o),
        _ => mover_solto::voador(b, e, mov, o),
    };
    if mov == "dor" {
        // O golpe já aconteceu quando a ação começa: o primeiro quadro é o impacto, todo claro.
        c.eventos.insert(0, (0, "clarao".into(), e.nos[0].nome.clone()));
    }
    c.origem = format!("procedural: {mov}");
    Ok(c)
}

/// Pose a pose: `f(canais agora, canais há x ms, fase)`.
pub fn compor(r: &Roteiro, lado: f32, f: impl Fn(&Canais, &dyn Fn(f32) -> Canais, f32) -> Pose) -> Vec<Pose> {
    (0..r.quadros.len())
        .map(|i| {
            let (t, ms) = r.quadros[i];
            // Num golpe, os gestos de um lado só viram com a vista; no ciclo, os dois lados já se alternam.
            let em = |t: f32| if r.ciclo { (r.em)(t) } else { (r.em)(t).para(lado) };
            let c = em(t);
            let atras = |d: f32| em(if r.ciclo { t - d } else { (t - d).max(0.0) });
            let ph = t / r.dur.max(1.0);
            let mut p = f(&c, &atras, ph);
            (p.ms, p.fase) = (ms, ph);
            if c[C::Olho] > 0.5 {
                p.olhar = Olhar::Fechado;
            }
            (p.some, p.cai) = (c[C::Desfaz].clamp(0.0, 1.0), c[C::Desaba].clamp(0.0, 1.0));
            p
        })
        .collect()
}

/// Respingos em leque, subindo e caindo com o quanto já se espalharam.
pub fn gotas(t: f32, k: f32, raio: f32, em: Vec3, cor: &str) -> Vec<Solto> {
    if t <= 0.0 {
        return vec![];
    }
    (0..6)
        .map(|j| {
            let a = j as f32 / 6.0 * TAU + 0.5;
            let v = 0.75 + 0.35 * ((j * 7 % 5) as f32 / 4.0);
            let d = raio * (0.8 + 0.7 * t * v);
            let y = (0.10 + 1.5 * t * v - 1.7 * t * t) * k * 0.6;
            Solto { p: em * Vec3::new(1.0, 0.0, 1.0) + Vec3::new(a.sin() * d, y.max(0.06 * k), a.cos() * d * 0.8), r: (0.085 * k * (1.15 - 0.5 * t)).max(1.1), cor: cor.into() }
        })
        .collect()
}

/// Jato que sai da boca para onde a cabeça aponta: bolas que crescem e se afastam. `t` de 0 a 1 é quanto já
/// saiu; a mais antiga está mais longe. `alcance` e `raio` em px.
pub fn jato(e: &Esqueleto, p: &Pose, t: f32, alcance: f32, raio: f32, n: usize) -> Vec<Solto> {
    let (Some(c), true) = (e.osso("cabeca"), t > 0.0) else { return vec![] };
    let j = posar(e, p)[c];
    let d = (j.b - j.a).normalize_or(Vec3::Z);
    let lado = d.cross(Vec3::Y).normalize_or(Vec3::X);
    (0..n)
        .filter_map(|i| {
            let u = t * 1.25 - i as f32 / n as f32 * 0.9;
            if u <= 0.0 || u > 1.0 {
                return None;
            }
            let bate = [0.0, 0.7, -0.6, 0.3, -0.8, 0.5][i % 6] * u;
            Some(Solto { p: j.b + d * (0.12 + 0.88 * u) * alcance + (lado * bate + Vec3::Y * [0.2, -0.5, 0.5][i % 3] * u) * raio, r: (raio * (0.42 + 0.58 * (PI * u.powf(0.7)).sin())).max(1.2), cor: "sopro".into() })
        })
        .collect()
}

/// Bate, varre e dobra as duas asas. Dobrada: o cotovelo vai para trás, o punho sobe e os dedos se deitam ao
/// longo do corpo.
pub fn asas(e: &Esqueleto, p: &mut Pose, c: &Canais) {
    let f = c[C::AsaFecha].clamp(0.0, 1.0);
    for (n, s) in [("l", 1.0f32), ("r", -1.0)] {
        let i = |o: &str| e.osso(&format!("{o}_{n}"));
        let (Some(a1), Some(a2)) = (i("asa1"), i("asa2")) else { continue };
        // Giro do osso dentro do pai `q`: o gesto aberto, levado aos poucos até a direção `alvo`.
        let vira = |q: Quat, osso: usize, gesto: Quat, alvo: [f32; 3]| -> Quat {
            let aberto = q * gesto;
            let v = (aberto * (e.nos[osso].b - e.nos[osso].a)).normalize_or(Vec3::Y);
            let arco = Quat::from_rotation_arc(v, Vec3::new(alvo[0] * s, alvo[1], alvo[2]).normalize());
            q.inverse() * (Quat::IDENTITY.slerp(arco, f) * aberto)
        };
        p.rot[a1] = vira(Quat::IDENTITY, a1, ry(-s * c[C::AsaVarre]) * rz(s * c[C::Asa]), [0.30, 0.50, -0.82]);
        let q = p.rot[a1];
        p.rot[a2] = vira(q, a2, rz(s * c[C::AsaPonta]), [0.16, 0.74, 0.64]);
        let q = q * p.rot[a2];
        for (k, alvo) in [(1, [0.08, -0.26, -0.96]), (2, [0.06, -0.40, -0.91]), (3, [0.03, -0.56, -0.82])] {
            if let Some(d) = i(&format!("dedo{k}")) {
                p.rot[d] = vira(q, d, rz(s * c[C::AsaPonta] * 0.7), alvo);
            }
        }
    }
}
