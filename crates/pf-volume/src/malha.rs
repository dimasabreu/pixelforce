//! Esqueleto com as proporções do modelo e malhas em grade para cada forma.

use crate::bracos;
use crate::modelo::{na_acao, v3, Forma, Modelo, Segura};
use crate::tinta::Mapa;
use pf_motion::spring::{simulate, Anchor, ChainSpec};
use pf_motion::{Bone, Clip, Quat, Vec2, Vec3, BONES};
use std::sync::Arc;

/// Osso posado: começo, fim e rotação global.
#[derive(Clone, Copy, Debug)]
pub struct Osso {
    pub a: Vec3,
    pub b: Vec3,
    pub r: Quat,
}

pub type Pose = [Osso; BONES];

/// Cor de uma malha importada: qual material e que tom em cada ponto.
#[derive(Clone)]
pub enum Cor {
    Mapa { m: Arc<Mapa>, uv: Arc<Vec<Vec2>> },
    /// Um valor por triângulo.
    Tri(Arc<Vec<(u8, i8)>>),
}

/// Grade de vértices nu × nv. `volta`: fecha em u. Com `tri`, os vértices são livres e ligados
/// pelos triângulos (malha importada).
#[derive(Clone)]
pub struct Grade {
    pub forma: usize,
    pub nu: usize,
    pub nv: usize,
    pub volta: bool,
    pub p: Vec<Vec3>,
    /// Posição no referencial da forma (decalques, orla).
    pub l: Vec<Vec3>,
    pub n: Vec<Vec3>,
    /// Pano visto dos dois lados.
    pub dois_lados: bool,
    pub tri: Option<Arc<Vec<[u32; 3]>>>,
    pub cor: Option<Cor>,
}

pub(crate) fn calma(n: &str) -> bool {
    matches!(n, "idle" | "walk" | "run" | "float" | "fly" | "jump" | "hurt" | "dodge" | "dodge_left" | "dodge_right" | "dodge_forward" | "taunt")
}

fn arco(a: Vec3, b: Vec3) -> Quat {
    if a.dot(b) < -0.9995 { Quat::from_rotation_z(std::f32::consts::PI) } else { Quat::from_rotation_arc(a, b) }
}

/// Braços que seguram algo mantêm a pose, com um resto do balanço do clipe. `seg`: esquerdo, direito. `firme`:
/// quanto da pose vale neste quadro, quando não é o de costume.
pub fn segurar(rot: &mut [Quat; BONES], nome: &str, seg: [&Option<Segura>; 2], conjura_l: bool, firme: Option<f32>) {
    for (s, seg) in seg.into_iter().enumerate() {
        let Some(Segura { braco, antebraco, arma, peso, acoes, .. }) = seg else { continue };
        let conj = conjura_l == (s == 0) && (nome.starts_with("cast") || nome == "throw");
        let w = if calma(nome) { *peso } else if let Some(k) = firme { peso * k } else if conj || (s == 1 && nome.starts_with("attack")) { 0.0 } else { peso * 0.6 };
        // Pose escrita para esta ação vence a geral (a chave mais específica ganha).
        let propria = acoes.iter().filter(|(k, _)| nome.starts_with(k.as_str())).max_by_key(|(k, _)| k.len()).map(|(_, p)| p);
        let (braco, antebraco, arma, w) = propria.map_or((braco, antebraco, arma, w), |p| (&p.braco, &p.antebraco, &p.arma, p.peso));
        let ch = rot[Bone::Chest as usize];
        let ids = if s == 0 { [Bone::ArmL, Bone::ForearmL, Bone::HandL, Bone::WeaponL] } else { [Bone::ArmR, Bone::ForearmR, Bone::HandR, Bone::WeaponR] };
        let alvo = |d: &[f32; 3], b: Bone| arco(b.bind_dir(), (ch * v3(*d)).normalize_or(b.bind_dir()));
        let (qa, qf) = (alvo(braco, ids[0]), alvo(antebraco, ids[1]));
        rot[ids[0] as usize] = rot[ids[0] as usize].slerp(qa, w);
        rot[ids[1] as usize] = rot[ids[1] as usize].slerp(qf, w);
        rot[ids[2] as usize] = rot[ids[2] as usize].slerp(qf, w);
        if let Some(a) = arma {
            // Arma longa fica quase na vertical do mundo, não do peito.
            let q = arco(Vec3::Y, Quat::IDENTITY.slerp(ch, 0.4) * v3(*a).normalize());
            rot[ids[3] as usize] = rot[ids[3] as usize].slerp(q, w.max(if calma(nome) || firme.is_some_and(|k| k > 0.8) { 0.95 } else { 0.0 }));
        }
    }
}

/// O golpe sai da pose de espera e volta a ela, senão a arma salta de um quadro para o outro. Quem cai solta os
/// braços aos poucos.
pub(crate) fn firmeza(clip: &Clip, f: usize) -> Option<f32> {
    let n = clip.frames.len();
    if clip.name == "death" {
        Some(0.85 * (1.0 - f as f32 / (n as f32 * 0.55)).max(0.0))
    } else {
        (!clip.looped && n > 3 && (f == 0 || f + 1 == n)).then_some(0.85)
    }
}

/// Posição de todos os ossos em cada quadro, em pixels, com o chão em y = 0.
pub fn posar(m: &Modelo, clip: &Clip) -> Vec<Pose> {
    let c = &m.corpo;
    let k = m.perna;
    use pf_motion::body::{SHIN, THIGH};
    clip.frames
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let mut rot = f.rot;
            segurar(&mut rot, &clip.name, [&m.segura_l, &m.segura_r], m.conjura_l, firmeza(clip, i));
            let d = |b: Bone| rot[b as usize] * b.bind_dir();
            let hip = (f.root + Vec3::Y) * k;
            let mut o = [Osso { a: hip, b: hip, r: Quat::IDENTITY }; BONES];
            let mut put = |b: Bone, a: Vec3, len: f32| -> Vec3 {
                let e = a + d(b) * len * k;
                o[b as usize] = Osso { a, b: e, r: rot[b as usize] };
                e
            };
            let waist = put(Bone::Spine, hip, c.espinha);
            let neck = put(Bone::Chest, waist, c.peito);
            put(Bone::Head, neck, c.cabeca);
            for (s, ids) in [[Bone::ArmL, Bone::ForearmL, Bone::HandL, Bone::WeaponL], [Bone::ArmR, Bone::ForearmR, Bone::HandR, Bone::WeaponR]].into_iter().enumerate() {
                let lado = if s == 0 { 1.0 } else { -1.0 };
                let sh = neck + rot[Bone::Chest as usize] * Vec3::new(lado * c.ombro, -0.05, 0.0) * k;
                let el = put(ids[0], sh, c.braco);
                let wr = put(ids[1], el, c.antebraco);
                let ha = put(ids[2], wr, c.mao);
                put(ids[3], ha, 1.0);
            }
            for (s, ids) in [[Bone::ThighL, Bone::ShinL, Bone::FootL], [Bone::ThighR, Bone::ShinR, Bone::FootR]].into_iter().enumerate() {
                let lado = if s == 0 { 1.0 } else { -1.0 };
                let hj = hip + rot[Bone::Hips as usize] * Vec3::new(lado * c.quadril, 0.0, 0.0) * k;
                let kn = put(ids[0], hj, THIGH);
                let an = put(ids[1], kn, SHIN);
                put(ids[2], an, 0.2);
            }
            o[Bone::Hips as usize] = Osso { a: hip, b: waist, r: rot[Bone::Hips as usize] };
            if let Some((s, seg)) = bracos::de_duas_maos([&m.segura_l, &m.segura_r]) {
                if let (Some(j), Some(p)) = (bracos::ajuda(seg, clip, i), seg.outra) {
                    bracos::juntar(&mut o, s, v3(p) * k, j);
                }
            }
            acima_do_chao(m, &clip.name, &mut o);
            o
        })
        .collect()
}

/// Arma comprida não fura o chão: escorrega pela mão (ou sobe, se estiver deitada).
fn acima_do_chao(m: &Modelo, acao: &str, o: &mut Pose) {
    for b in [Bone::WeaponR, Bone::WeaponL] {
        let w = o[b as usize];
        let mut baixo = f32::MAX;
        for f in m.formas.iter().filter(|f| na_acao(&f.acoes, acao) && f.ossos.first().and_then(|n| Bone::parse(n)) == Some(b)) {
            if matches!(f.tipo.as_str(), "figura" | "facetas") {
                for p in crate::figura::cantos(f) {
                    baixo = baixo.min((w.a + w.r * p).y);
                }
            } else if f.caminho.is_empty() {
                let r = f.tamanho.iter().fold(0.0f32, |a, &b| a.max(b));
                baixo = baixo.min((w.a + w.r * v3(f.centro)).y - r);
            } else {
                for &p in &f.caminho {
                    baixo = baixo.min((w.a + w.r * v3(p)).y);
                }
            }
        }
        if baixo < 0.5 && baixo > -1e6 {
            let eixo = w.r * Vec3::Y;
            let sobe = 0.5 - baixo;
            let d = if eixo.y.abs() > 0.35 { eixo * eixo.y.signum() * (sobe / eixo.y.abs()).min(m.perna * 0.7) } else { Vec3::Y * sobe };
            o[b as usize].a += d;
            o[b as usize].b += d;
        }
    }
}

pub(crate) fn perfil(p: &[[f32; 3]], t: f32) -> (f32, f32) {
    let i = p.partition_point(|q| q[0] <= t).clamp(1, p.len() - 1);
    let (a, b) = (p[i - 1], p[i]);
    let s = ((t - a[0]) / (b[0] - a[0]).max(1e-6)).clamp(0.0, 1.0);
    let s = s * s * (3.0 - 2.0 * s) * 0.5 + s * 0.5;
    (a[1] + (b[1] - a[1]) * s, a[2] + (b[2] - a[2]) * s)
}

/// Seção superelíptica no ângulo `an`.
pub(crate) fn secao(an: f32, quina: f32) -> (f32, f32) {
    let (s, c) = an.sin_cos();
    let q = quina.clamp(1.2, 12.0);
    let k = (c.abs().powf(q) + s.abs().powf(q)).powf(-1.0 / q);
    (c * k, s * k)
}

pub(crate) fn normais(g: &mut Grade, eixo: &[Vec3]) {
    let (nu, nv) = (g.nu, g.nv);
    let at = |u: i32, v: i32| {
        let u = if g.volta { u.rem_euclid(nu as i32) } else { u.clamp(0, nu as i32 - 1) };
        g.p[v.clamp(0, nv as i32 - 1) as usize * nu + u as usize]
    };
    let mut n = vec![Vec3::Z; nu * nv];
    for v in 0..nv as i32 {
        for u in 0..nu as i32 {
            let du = at(u + 1, v) - at(u - 1, v);
            let dv = at(u, v + 1) - at(u, v - 1);
            let mut q = du.cross(dv).normalize_or_zero();
            let fora = at(u, v) - eixo[v as usize];
            if q == Vec3::ZERO {
                q = fora.normalize_or(Vec3::Y);
            } else if g.volta && q.dot(fora) < 0.0 {
                q = -q;
            }
            n[v as usize * nu + u as usize] = q;
        }
    }
    g.n = n;
}

/// Tubo por uma linha de centros com rotação por anel.
#[allow(clippy::too_many_arguments)]
fn tubo(id: usize, f: &Forma, linha: &[(Vec3, Quat)], nu: usize) -> Grade {
    // Reamostra a linha por comprimento.
    let mut ac = vec![0.0f32];
    for w in linha.windows(2) {
        ac.push(ac[ac.len() - 1] + (w[1].0 - w[0].0).length());
    }
    let total = ac[ac.len() - 1].max(1e-3);
    let ponto = |t: f32| -> (Vec3, Quat, Vec3) {
        let s = t.clamp(0.0, 1.0) * total;
        let i = ac.partition_point(|&a| a <= s).clamp(1, linha.len() - 1);
        let u = ((s - ac[i - 1]) / (ac[i] - ac[i - 1]).max(1e-6)).clamp(0.0, 1.0);
        let (a, b) = (linha[i - 1], linha[i]);
        // Junta macia: a rotação muda perto do encontro dos trechos.
        let q = a.1.slerp(b.1, u * u * (3.0 - 2.0 * u));
        (a.0.lerp(b.0, u), q, (b.0 - a.0).normalize_or(Vec3::Y))
    };
    let mut ts: Vec<(f32, f32, f32)> = vec![]; // (t, escala do raio, avanço da tampa)
    // Aro fechado precisa de mais lados, senão a volta sai em gomos.
    let aro = linha.len() > 12 && (linha[0].0 - linha[linha.len() - 1].0).length() < 0.01;
    let n = if aro { linha.len().max(48) } else { ((total / 2.5) as usize).clamp(6, 26) };
    for k in 0..3 {
        let a = k as f32 / 3.0 * std::f32::consts::FRAC_PI_2;
        ts.push((0.0, a.sin(), -a.cos() * f.tampa[0]));
    }
    for k in 0..=n {
        ts.push((k as f32 / n as f32, 1.0, 0.0));
    }
    for k in (0..3).rev() {
        let a = k as f32 / 3.0 * std::f32::consts::FRAC_PI_2;
        ts.push((1.0, a.sin(), a.cos() * f.tampa[1]));
    }
    let mut g = Grade { forma: id, nu, nv: ts.len(), volta: true, p: vec![], l: vec![], n: vec![], dois_lados: false, tri: None, cor: None };
    let mut eixo = vec![];
    let mut antes = Vec3::ZERO;
    for (t, esc, av) in ts {
        let (c, q, _) = ponto(t);
        let e = 0.03;
        let tan = (ponto(t + e).0 - ponto(t - e).0).normalize_or(Vec3::Y);
        let (rx, rz) = perfil(&f.perfil, t);
        // Raio x: na direção x do osso; em trecho deitado nessa direção, na vertical.
        let x = q * Vec3::X;
        let x = x - tan * x.dot(tan);
        let y = q * Vec3::Y;
        let x = if x.length() > 0.12 { x } else { y - tan * y.dot(tan) }.normalize_or(Vec3::X);
        // Anel virado ao contrário do anterior estrangularia o tubo na curva.
        let x = if x.dot(antes) < 0.0 { -x } else { x };
        antes = x;
        let mut z = x.cross(tan);
        if z.dot(q * Vec3::Z) < 0.0 {
            z = -z;
        }
        let c = c + tan * av * rx.min(rz) * 0.9;
        // Tampa chata: a normal sai do tubo, para cima ou para baixo, e não para o lado.
        let chata = if esc < 1.0 && av == 0.0 { if t < 0.5 { 0.5 } else { -0.5 } } else { 0.0 };
        eixo.push(c - tan * av * 0.5 + tan * chata * rx.min(rz));
        for k in 0..nu {
            let an = k as f32 / nu as f32 * std::f32::consts::TAU;
            let (cx, cz) = secao(an, f.quina);
            let fd = if f.dobras > 0.0 { 1.0 + f.funda / rx.max(1.0) * (f.dobras * an + 1.3 * (t * 2.0).sin()).sin() * t } else { 1.0 };
            g.p.push(c + x * (cx * rx * esc * fd) + z * (cz * rz * esc * fd));
            // Orla de largura negativa conta da ponta final.
            let y = if f.orla.as_ref().is_some_and(|o| o.1 < 0.0) { (1.0 - t) * total - av * rx.min(rz) * 0.9 } else { t * total + av * rx.min(rz) * 0.9 };
            g.l.push(Vec3::new(cx * rx * esc, y, cz * rz * esc));
        }
    }
    normais(&mut g, &eixo);
    g
}

/// Rotação própria da forma.
pub(crate) fn giro(f: &Forma) -> Quat {
    euler(f.gira)
}
/// Graus em x, y e z, na ordem em que as formas os escrevem.
pub(crate) fn euler(g: [f32; 3]) -> Quat {
    Quat::from_euler(glam::EulerRot::YXZ, g[1].to_radians(), g[0].to_radians(), g[2].to_radians())
}

fn bola(id: usize, f: &Forma, o: &Osso, nu: usize) -> Grade {
    let nv = 11;
    let giro = giro(f);
    let c = v3(f.centro);
    let q = if f.tipo == "caixa" { f.quina.max(6.0) } else { f.quina };
    let mut g = Grade { forma: id, nu, nv, volta: true, p: vec![], l: vec![], n: vec![], dois_lados: false, tri: None, cor: None };
    let r = v3(f.tamanho);
    for v in 0..nv {
        let b = (v as f32 / (nv - 1) as f32 - 0.5) * std::f32::consts::PI;
        let (cb, sb) = secao(b, q);
        for u in 0..nu {
            let (cx, cz) = secao(u as f32 / nu as f32 * std::f32::consts::TAU, q);
            let l = Vec3::new(cx * cb.max(0.0), sb, cz * cb.max(0.0)) * r;
            g.l.push(l);
            g.p.push(o.a + o.r * (c + giro * l));
        }
    }
    // Normal exata da superelipsoide (melhor que diferença finita em peças pequenas).
    g.n = g
        .l
        .iter()
        .map(|l| {
            let u = *l / r;
            let e = q.clamp(1.2, 12.0) - 1.0;
            let n = Vec3::new(u.x.signum() * u.x.abs().powf(e), u.y.signum() * u.y.abs().powf(e), u.z.signum() * u.z.abs().powf(e)) / r;
            (o.r * giro * n).normalize_or(Vec3::Y)
        })
        .collect();
    g
}

/// Cápsulas do corpo que empurram o tecido.
struct Corpo3 {
    caps: Vec<(Vec3, Vec3, f32)>,
    /// Superfície de cada saia neste quadro, da de dentro para a de fora: a seguinte e os panos passam por cima.
    saias: Vec<Roda>,
    /// Superfície do tronco, da cintura ao pescoço: quando ele se arqueia, a capa passa por cima.
    tronco: Option<Roda>,
}

/// Raio da saia (ou do tronco) por altura e ângulo, em torno da linha central.
struct Roda {
    ce: Vec<Vec3>,
    giro: Quat,
    nu: usize,
    r: Vec<f32>,
    /// Saia: cada anel é um plano que só segue o giro, mesmo com a linha central inclinada. No tronco o anel é
    /// perpendicular à linha.
    aneis: bool,
}

impl Roda {
    /// Mede o tronco nas malhas rígidas presas a ele.
    fn do_tronco(p: &Pose, malhas: &[Grade]) -> Option<Roda> {
        let (nu, nv) = (24usize, 14usize);
        let [h, e, t] = [Bone::Hips, Bone::Spine, Bone::Chest].map(|b| p[b as usize]);
        let ce: Vec<Vec3> = { let l = [h.a, e.b, t.b]; (0..nv).map(|v| meio(&l, v as f32 / (nv - 1) as f32)).collect() };
        let giro = e.r.slerp(t.r, 0.5);
        let (a, ab) = (ce[0], ce[nv - 1] - ce[0]);
        let mut r = vec![0.0f32; nu * nv];
        for g in malhas {
            let mu = if g.volta { g.nu } else { g.nu - 1 };
            for (v, u) in (0..g.nv - 1).flat_map(|v| (0..mu).map(move |u| (v, u))) {
                let k = [v * g.nu + u, v * g.nu + (u + 1) % g.nu, (v + 1) * g.nu + u, (v + 1) * g.nu + (u + 1) % g.nu].map(|i| g.p[i]);
                // Vértice, meio das arestas e meio do quadrado: as casas ficam cheias.
                for q in [k[0], (k[0] + k[1]) * 0.5, (k[0] + k[2]) * 0.5, (k[0] + k[3]) * 0.5] {
                    let t = (q - a).dot(ab) / ab.length_squared().max(1e-6);
                    if !(-0.04..=1.04).contains(&t) {
                        continue;
                    }
                    let l = giro.inverse() * (q - meio(&ce, t));
                    let u = (l.z.atan2(l.x).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU * nu as f32).round() as usize % nu;
                    let i = (t.clamp(0.0, 1.0) * (nv - 1) as f32).round() as usize * nu + u;
                    r[i] = r[i].max((l.x * l.x + l.z * l.z).sqrt());
                }
            }
        }
        // Casa vazia vale a média das vizinhas do mesmo anel, ou o anel de cima.
        for v in 0..nv {
            for u in 0..nu {
                if r[v * nu + u] == 0.0 {
                    let d = |k: usize| r[v * nu + (u + k) % nu];
                    let (x, y) = (d(1).max(d(2)), d(nu - 1).max(d(nu - 2)));
                    r[v * nu + u] = if x > 0.0 && y > 0.0 { (x + y) * 0.5 } else { x.max(y) };
                }
            }
        }
        r.iter().any(|&x| x > 0.0).then_some(Roda { ce, giro, nu, r, aneis: false })
    }

    /// Altura de `q` na linha central: 0 = cós, 1 = barra.
    fn altura(&self, q: Vec3) -> f32 {
        let n = self.ce.len() - 1;
        let (a, ab) = (self.ce[0], self.ce[n] - self.ce[0]);
        let cima = self.giro * Vec3::Y;
        let alto = -ab.dot(cima);
        if !self.aneis || alto < ab.length() * 0.3 {
            return (q - a).dot(ab) / ab.length_squared().max(1e-6);
        }
        // Quanto `q` está acima do plano de cada anel.
        let d = |v: usize| (q - self.ce[v]).dot(cima);
        if d(0) >= 0.0 {
            return -d(0) / alto;
        }
        match (0..n).find(|&v| d(v + 1) >= 0.0) {
            Some(v) => (v as f32 + d(v) / (d(v) - d(v + 1))) / n as f32,
            None => 1.0 - d(n) / alto,
        }
    }

    fn comprida(&self) -> f32 {
        (self.ce[self.ce.len() - 1] - self.ce[0]).length()
    }

    /// Empurra `q` para fora da saia, deixando `folga` px. `passo`: a distância, na altura da saia, até a linha
    /// vizinha do pano; entre as duas ele é reto e tem de passar por fora do que houver no meio. `para`: o lado do
    /// corpo em que o pano cai. Na beirada o empurrão é radial; quanto mais fundo o ponto, mais ele vai para esse
    /// lado: só radial, a folha se abriria no meio e a perna sairia pela fresta.
    fn fora(&self, q: Vec3, folga: f32, passo: f32, para: Vec3) -> Vec3 {
        let nv = self.ce.len();
        let alt = self.altura(q);
        let t = alt.clamp(0.0, 1.0) * (nv - 1) as f32;
        let c = meio(&self.ce, t / (nv - 1) as f32);
        let l = self.giro.inverse() * (q - c);
        let p = glam::Vec2::new(l.x, l.z);
        let raio = |p: glam::Vec2| {
            let u = p.y.atan2(p.x).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU * self.nu as f32;
            let u0 = u as usize;
            let fu = u - u0 as f32;
            let at = |v: usize, k: usize| self.r[v.min(nv - 1) * self.nu + k % self.nu];
            let em = |alt: f32| {
                let t = alt.clamp(0.0, 1.0) * (nv - 1) as f32;
                let (v0, fv) = (t as usize, t.fract());
                (at(v0, u0) * (1.0 - fu) + at(v0, u0 + 1) * fu) * (1.0 - fv) + (at(v0 + 1, u0) * (1.0 - fu) + at(v0 + 1, u0 + 1) * fu) * fv
            };
            folga + if passo > 0.0 { [-1.0f32, -0.5, 0.0, 0.5, 1.0].iter().map(|k| em(alt + k * passo)).fold(0.0, f32::max) } else { em(alt) }
        };
        let lado = self.giro.inverse() * para;
        let lado = glam::Vec2::new(lado.x, lado.z).normalize_or_zero();
        let (d, mut r) = (p.length(), raio(p));
        if d >= r || (d < 1e-3 && lado == glam::Vec2::ZERO) {
            return q;
        }
        let dir = (p / r + lado * (1.0 - d / r)).normalize_or(p / d.max(1e-3));
        // Onde a reta sai do anel, cujo raio muda com o ângulo.
        let mut sai = p;
        for _ in 0..5 {
            let b = p.dot(dir);
            sai = p + dir * (-b + (b * b - d * d + r * r).max(0.0).sqrt());
            r = raio(sai);
        }
        sai *= r / sai.length().max(1e-3);
        c + self.giro * Vec3::new(sai.x, l.y, sai.y)
    }

    /// O mesmo, só entre o cinto e o pescoço: fora desse trecho o pano cai livre.
    fn fora_do_tronco(&self, q: Vec3, folga: f32, passo: f32, para: Vec3) -> Vec3 {
        let (a, ab) = (self.ce[0], self.ce[self.ce.len() - 1] - self.ce[0]);
        let t = (q - a).dot(ab) / ab.length_squared().max(1e-6);
        // Nas pontas o empurrão entra e sai aos poucos.
        let k = ((t + 0.25) / 0.15).clamp(0.0, 1.0) * ((1.10 - t) / 0.15).clamp(0.0, 1.0);
        if k > 0.0 { q.lerp(self.fora(q, folga, passo, para), k) } else { q }
    }
}

/// Distância, na direção `d` a partir de `c`, em que o raio sai da última cápsula.
fn saida(caps: &[(Vec3, Vec3, f32)], c: Vec3, d: Vec3, ate: f32) -> f32 {
    let mut m = 0.0;
    let mut s = 1.0;
    while s < ate {
        let v = c + d * s;
        for &(a, b, r) in caps {
            let ab = b - a;
            let t = ((v - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
            if (v - (a + ab * t)).length_squared() < r * r {
                m = s;
            }
        }
        s += 1.0;
    }
    m
}

/// Pontos de uma corrente ao longo dos quadros (com molas se `mola` > 0).
fn corrente(f: &Forma, pts: &[Vec3], pose: &[Pose], osso: usize, clip: &Clip, segue: f32) -> Vec<Vec<Vec3>> {
    if f.mola <= 0.0 {
        return pose.iter().map(|p| pts.iter().map(|&q| p[osso].a + p[osso].r * q).collect()).collect();
    }
    // No giro completo o pano vai junto com o corpo e só atrasa um pouco: solto, ficaria um quarto de
    // volta para trás e atravessaria o tronco. `volta` tira quase todo o giro da simulação e o devolve.
    let volta: Vec<Quat> = if clip.name == "attack_spin" {
        let mut soma = 0.0;
        let mut ant = 0.0;
        pose.iter()
            .enumerate()
            .map(|(i, p)| {
                let f = p[Bone::Hips as usize].r * Vec3::Z;
                let y = f.x.atan2(f.z);
                if i > 0 {
                    soma += (y - ant + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                }
                ant = y;
                Quat::from_rotation_y(soma * 0.78)
            })
            .collect()
    } else {
        vec![]
    };
    let desvira = |i: usize| volta.get(i).map_or(Quat::IDENTITY, |q| q.inverse());
    let anchors: Vec<Anchor> = pose
        .iter()
        .zip(&clip.frames)
        .enumerate()
        .map(|(i, (p, cf))| Anchor { pos: desvira(i) * (p[osso].a + p[osso].r * pts[0]), rot: Quat::IDENTITY.slerp(desvira(i) * p[osso].r, segue), ms: cf.ms })
        .collect();
    let flow = match clip.name.as_str() {
        "fly" => 4.5,
        "float" => 0.5,
        "dodge" => -1.4,
        "dodge_forward" | "roll" => 1.4,
        _ => clip.speed * 0.75,
    };
    let spec = ChainSpec {
        rest: pts.iter().map(|&p| p - pts[0]).collect(),
        stiffness: (1.0 - f.mola).clamp(0.05, 1.0),
        damping: 0.5,
        force: Vec3::new(0.0, -2.2, 0.0) + Vec3::new(0.0, 0.10, -0.8) * flow * f.mola,
    };
    let mut s = simulate(&spec, &anchors, clip.looped);
    for (c, q) in s.iter_mut().zip(&volta) {
        c.iter_mut().for_each(|p| *p = *q * *p);
    }
    if f.prende > 0.0 {
        for (c, p) in s.iter_mut().zip(pose) {
            segurar_tecido(c, pts, p[osso].r, f.prende.to_radians());
        }
    }
    s
}

/// Traz cada elo de volta para no máximo `max` radianos da direção de repouso no osso.
fn segurar_tecido(c: &mut [Vec3], pts: &[Vec3], r: Quat, max: f32) {
    let livre = c.to_vec();
    for i in 1..c.len() {
        let elo = livre[i] - livre[i - 1];
        let (d, base) = (elo.normalize_or(Vec3::NEG_Y), (r * (pts[i] - pts[i - 1])).normalize_or(Vec3::NEG_Y));
        let an = d.angle_between(base);
        let d = if an > max { Quat::from_axis_angle(base.cross(d).normalize_or(base.any_orthonormal_vector()), max) * base } else { d };
        c[i] = c[i - 1] + d * elo.length();
    }
}

/// Tubo que sai da cabeça sem ser desenhado com ela: rabo de cavalo e a fita dele, trança, ponta de lenço.
/// Devolve o ponto em que ele nasce. O pescoço não entra: é do corpo.
pub fn pende_da_cabeca(f: &Forma) -> Option<Vec3> {
    (!f.oculta && f.tipo == "tubo" && f.caminho.len() >= 2 && f.nome != "pescoco_3d" && f.ossos.first().is_some_and(|o| o == "head")).then(|| giro(f) * v3(f.caminho[0]))
}

/// A outra mão puxa o meio da corda, quando está atrás dela e na altura dela.
fn puxar(l: &mut [(Vec3, Quat)], arco: Vec3, mao: Vec3) {
    let (a, b) = (l[0].0, l[l.len() - 1].0);
    let corda = b - a;
    let t = (mao - a).dot(corda) / corda.length_squared().max(1e-3);
    // Do punho do arco para a corda: é para lá que se puxa.
    let atras = ((a + b) * 0.5 - arco).normalize_or_zero();
    let v = mao - (a + corda * t);
    if (0.2..0.8).contains(&t) && v.dot(atras) > v.length() * 0.6 {
        l[1].0 = mao;
        l[2..].iter_mut().for_each(|p| p.0 = b);
    }
}

fn meio(p: &[Vec3], t: f32) -> Vec3 {
    let s = t.clamp(0.0, 1.0) * (p.len() - 1) as f32;
    let i = (s as usize).min(p.len() - 2);
    p[i].lerp(p[i + 1], s - i as f32)
}

/// Todas as malhas de todos os quadros (independem da câmera).
pub fn montar(formas: &[Forma], m: &Modelo, pose: &[Pose], clip: &Clip) -> Vec<Vec<Grade>> {
    let mut out: Vec<Vec<Grade>> = pose.iter().map(|_| vec![]).collect();
    let tiro = clip.events.iter().find(|e| e.name == "projetil").map(|e| e.frame);
    // O que pende da cabeça sai de onde ela é desenhada.
    let em_pe: Vec<Pose> = if m.cabeca_3d.is_some() || m.cabeca_pintada.is_some() { pose.iter().map(|p| { let mut p = *p; p[Bone::Head as usize].r = crate::cabeca::como_se_ve(p[Bone::Head as usize].r); p }).collect() } else { vec![] };
    // Raio de cada osso da perna medido nas peças que ele carrega.
    let raio = |b: Bone| -> f32 {
        formas
            .iter()
            .filter(|f| f.ossos.iter().any(|o| Bone::parse(o) == Some(b)) && !matches!(f.tipo.as_str(), "saia" | "pano"))
            .flat_map(|f| f.perfil.iter().map(|p| p[1].max(p[2])).chain([f.tamanho[0].max(f.tamanho[2])]))
            .fold(m.perna * 0.06, f32::max)
            .min(m.perna * 0.16)
            + 0.8
    };
    let raios = [Bone::ThighL, Bone::ShinL, Bone::FootL, Bone::ThighR, Bone::ShinR, Bone::FootR].map(|b| (b, raio(b)));
    let mut corpos: Vec<Corpo3> = pose
        .iter()
        .map(|p| {
            // O calcanhar sai para trás do tornozelo.
            let calcanhar = |b: Bone, r: f32| if matches!(b, Bone::FootL | Bone::FootR) { p[b as usize].r * Vec3::Z * r * 0.8 } else { Vec3::ZERO };
            Corpo3 { caps: raios.iter().map(|&(b, r)| (p[b as usize].a - calcanhar(b, r), p[b as usize].b, r)).collect(), saias: vec![], tronco: None }
        })
        .collect();
    if formas.iter().any(|f| f.tipo == "pano" && na_acao(&f.acoes, &clip.name)) {
        let do_tronco = |f: &Forma| !f.oculta && f.mola <= 0.0 && na_acao(&f.acoes, &clip.name) && matches!(f.tipo.as_str(), "elipsoide" | "caixa" | "tubo") && f.ossos.iter().all(|o| matches!(o.as_str(), "hips" | "spine" | "chest"));
        // O que foi posto por fora do pano, como a aljava sobre a capa, não o empurra.
        let por_fora = |f: &Forma| f.caminho.len() >= 2 && formas.iter().any(|c| {
            let fundo = |y: f32| c.caminho.windows(2).find(|s| y >= s[1][1]).map_or(c.caminho[c.caminho.len() - 1][2], |s| { let k = ((s[0][1] - y) / (s[0][1] - s[1][1]).max(1e-3)).clamp(0.0, 1.0); s[0][2] + (s[1][2] - s[0][2]) * k });
            c.tipo == "pano" && c.ossos == f.ossos && c.caminho[c.caminho.len() - 1][2] < 0.0 && f.caminho.iter().all(|q| q[2] < fundo(q[1]) - 0.5)
        });
        let rijas: Vec<Forma> = formas.iter().filter(|f| do_tronco(f) && !por_fora(f)).cloned().collect();
        if !rijas.is_empty() {
            for ((c, p), g) in corpos.iter_mut().zip(pose).zip(montar(&rijas, m, pose, clip)) {
                c.tronco = Roda::do_tronco(p, &g);
            }
        }
    }
    let tomba = matches!(clip.name.as_str(), "roll" | "death" | "fly" | "attack_spin");
    // Saias primeiro, na ordem da lista: cada uma veste por cima da anterior, e os panos, por cima de todas.
    let mut ordem: Vec<usize> = (0..formas.len()).filter(|&i| na_acao(&formas[i].acoes, &clip.name)).collect();
    ordem.sort_by_key(|&i| formas[i].tipo != "saia");
    for id in ordem {
        let f = &formas[id];
        let ossos: Vec<usize> = f.ossos.iter().filter_map(|b| Bone::parse(b)).map(|b| b as usize).collect();
        let o0 = ossos[0];
        let grande = f.perfil.iter().map(|p| p[1].max(p[2])).chain(f.tamanho).fold(0.0, f32::max);
        let nu = ((grande * 2.2) as usize).clamp(10, 40).max((f.dobras * 5.0) as usize);
        match f.tipo.as_str() {
            "elipsoide" | "caixa" => {
                for (g, p) in out.iter_mut().zip(pose) {
                    g.push(bola(id, f, &p[o0], nu.max(12)));
                }
            }
            "figura" | "facetas" => {
                let Some(s) = crate::figura::solido(f) else { continue };
                for (g, p) in out.iter_mut().zip(pose) {
                    let o = &p[o0];
                    g.push(Grade { forma: id, nu: 0, nv: 0, volta: false, p: s.p.iter().map(|&q| o.a + o.r * q).collect(), l: vec![], n: s.n.iter().map(|&n| o.r * n).collect(), dois_lados: true, tri: Some(s.tri.clone()), cor: Some(Cor::Tri(s.tom.clone())) });
                }
            }
            "tubo" if f.caminho.len() >= 2 => {
                let gira = giro(f);
                let pts: Vec<Vec3> = f.caminho.iter().map(|&q| gira * v3(q)).collect();
                let pose = if !em_pe.is_empty() && pende_da_cabeca(f).is_some() { &em_pe[..] } else { pose };
                let s = corrente(f, &pts, pose, o0, clip, 0.9);
                for (k, ((g, p), c)) in out.iter_mut().zip(pose).zip(&s).enumerate() {
                    let mut linha: Vec<(Vec3, Quat)> = c.iter().map(|&q| (q, p[o0].r * gira)).collect();
                    if f.tiro == "corda" && tiro.is_some_and(|t| k < t) {
                        puxar(&mut linha, p[o0].a, p[if o0 == Bone::WeaponL as usize { Bone::HandR } else { Bone::HandL } as usize].b);
                    }
                    g.push(tubo(id, f, &linha, nu));
                }
            }
            "tubo" => {
                for (g, p) in out.iter_mut().zip(pose) {
                    let mut linha = vec![(p[o0].a, p[o0].r)];
                    for (k, &b) in ossos.iter().enumerate() {
                        let prox = ossos.get(k + 1).map_or(p[b].r, |&n| p[b].r.slerp(p[n].r, 0.5));
                        linha.push((p[b].a.lerp(p[b].b, 0.5), p[b].r));
                        linha.push((p[b].b, prox));
                    }
                    g.push(tubo(id, f, &linha, nu));
                }
            }
            "saia" => {
                let pts: Vec<Vec3> = f.caminho.iter().map(|&q| v3(q)).collect();
                let s = corrente(f, &pts, pose, o0, clip, if tomba { 0.95 } else { 0.55 });
                let nv = 14;
                for (((g, p), c), corpo) in out.iter_mut().zip(pose).zip(&s).zip(corpos.iter_mut()) {
                    let mut gr = Grade { forma: id, nu, nv, volta: true, p: vec![], l: vec![], n: vec![], dois_lados: true, tri: None, cor: None };
                    // Só o giro do quadril; a inclinação já vem da linha central.
                    let r = p[o0].r;
                    let fr = (r * Vec3::Z) * Vec3::new(1.0, 0.0, 1.0);
                    let giro = if tomba { r } else { Quat::from_rotation_y(fr.x.atan2(fr.z)) };
                    let eixo: Vec<Vec3> = (0..nv).map(|v| meio(c, v as f32 / (nv - 1) as f32)).collect();
                    let alto = (c[0] - c[c.len() - 1]).length();
                    let dir: Vec<(f32, f32)> = (0..nu).map(|u| { let (s, c) = (u as f32 / nu as f32 * std::f32::consts::TAU).sin_cos(); (c, s) }).collect();
                    // Raio de cada ponto: perfil + dobras, ou por cima da perna se ela passar disso.
                    let mut roda = vec![0.0f32; nu * nv];
                    let mut livre = vec![0.0f32; nu * nv];
                    for v in 0..nv {
                        let t = v as f32 / (nv - 1) as f32;
                        let (rx, rz) = perfil(&f.perfil, t);
                        for (u, &(dx, dz)) in dir.iter().enumerate() {
                            let an = u as f32 / nu as f32 * std::f32::consts::TAU;
                            let q = f.quina.clamp(1.2, 12.0);
                            let base = ((dx / rx).abs().powf(q) + (dz / rz).abs().powf(q)).powf(-1.0 / q);
                            let fd = f.funda * (f.dobras * an + 0.8 * (an * 2.0).sin()).sin() * t.powf(0.7);
                            livre[v * nu + u] = base + fd;
                            let perna = if v == 0 { 0.0 } else { saida(&corpo.caps, eixo[v], giro * Vec3::new(dx, 0.0, dz), m.perna * 0.9) };
                            roda[v * nu + u] = (base + fd).max(perna);
                        }
                    }
                    // Tecido esticado: entre dois pontos altos ele não afunda.
                    for _ in 0..10 {
                        let o = roda.clone();
                        for v in 1..nv {
                            for u in 0..nu {
                                let h = (o[v * nu + (u + 1) % nu] + o[v * nu + (u + nu - 1) % nu]) * 0.5 - 0.35;
                                let w = if v + 1 < nv { (o[(v - 1) * nu + u] + o[(v + 1) * nu + u]) * 0.5 - 0.25 } else { o[(v - 1) * nu + u] - 0.6 };
                                let i = v * nu + u;
                                // Só acompanha onde a perna de fato empurrou; no resto as dobras ficam.
                                if h.max(w) > o[i] && h.max(w) > livre[i] + 0.8 {
                                    roda[i] = h.max(w);
                                }
                            }
                        }
                    }
                    for v in 0..nv {
                        for (u, &(dx, dz)) in dir.iter().enumerate() {
                            let raio = roda[v * nu + u];
                            let mut q = eixo[v] + giro * Vec3::new(dx * raio, 0.0, dz * raio);
                            for r in &corpo.saias {
                                let passo = alto / (nv - 1) as f32 / r.comprida().max(1.0);
                                if (-0.05..=1.0 + passo).contains(&r.altura(q)) {
                                    q = r.fora(q, 1.0, passo, Vec3::ZERO);
                                }
                            }
                            // No referencial do anel, que é onde quem passa por cima lê: com o corpo deitado, x e z do mundo encolhem.
                            let d = giro.inverse() * (q - eixo[v]);
                            roda[v * nu + u] = (d.x * d.x + d.z * d.z).sqrt();
                            q.y = q.y.max(0.4);
                            gr.p.push(q);
                            gr.l.push(Vec3::new(dx * raio, (1.0 - v as f32 / (nv - 1) as f32) * (c[0] - c[c.len() - 1]).length(), dz * raio));
                        }
                    }
                    normais(&mut gr, &eixo);
                    g.push(gr);
                    corpo.saias.push(Roda { ce: eixo, giro, nu, r: roda, aneis: true });
                }
            }
            "pano" => {
                // Três linhas de molas (esquerda, meio, direita) formam a folha.
                let base: Vec<Vec3> = f.caminho.iter().map(|&q| v3(q)).collect();
                let k = base.len();
                let lado = |s: f32| -> Vec<Vec3> { (0..k).map(|i| base[i] + Vec3::X * s * perfil(&f.perfil, i as f32 / (k - 1) as f32).0).collect() };
                let seg = if tomba { 0.95 } else { 0.6 };
                let sims: Vec<_> = [-1.0, 0.0, 1.0].iter().map(|&s| corrente(f, &lado(s), pose, o0, clip, seg)).collect();
                let (nu, nv) = (13usize, 15usize);
                let atras = base[k - 1].z < 0.0;
                let passo = base.windows(2).map(|w| (w[1] - w[0]).length()).sum::<f32>() / (nv - 1) as f32;
                // Comprimento do pano em repouso entre cada linha e a de cima.
                let resto: Vec<f32> = (0..nv).map(|v| { let q = |v: usize| meio(&base, v as f32 / (nv - 1) as f32); (q(v) - q(v.max(1) - 1)).length().max(0.5) }).collect();
                for (fi, (g, p)) in out.iter_mut().zip(pose).enumerate() {
                    let mut gr = Grade { forma: id, nu, nv, volta: false, p: vec![], l: vec![], n: vec![], dois_lados: true, tri: None, cor: None };
                    let mut eixo = vec![];
                    let fora = p[o0].r * if atras { Vec3::NEG_Z } else { Vec3::Z };
                    let mut folha = vec![Vec3::ZERO; nu * nv];
                    // Quanto cada ponto sai da folha solta para passar por fora do corpo, da saia e da perna erguida.
                    let mut sai = vec![0.0f32; nu * nv];
                    for v in 0..nv {
                        let t = v as f32 / (nv - 1) as f32;
                        let mut c: Vec<Vec3> = sims.iter().map(|s| meio(&s[fi], t)).collect();
                        // O terceiro número do perfil diz quanto o pano abraça o corpo; zero = quase reto.
                        let (meia, abraca) = perfil(&f.perfil, t);
                        let curva = if abraca > 0.0 { abraca } else { 0.28 * (1.0 - t * 0.6) };
                        // O pano não estica na largura quando as laterais escorrem para lados opostos.
                        for k in [0, 2] {
                            c[k] = c[1] + (c[k] - c[1]).clamp_length_max(meia.max(0.4) * 1.2);
                        }
                        eixo.push(c[1] - fora);
                        for u in 0..nu {
                            let s = u as f32 / (nu - 1) as f32 * 2.0 - 1.0;
                            let mut q = if s < 0.0 { c[1].lerp(c[0], -s) } else { c[1].lerp(c[2], s) };
                            // Curva em torno do corpo + dobras.
                            q -= fora * (s * s * meia * curva);
                            q += fora * (f.funda * t * (f.dobras * s * 2.2 + 1.1 * (t * 3.0).sin()).sin());
                            let solta = q;
                            // Abaixo da barra, o pano só se apoia na saia mais comprida.
                            let longa = corpos[fi].saias.iter().map(Roda::comprida).fold(0.0, f32::max);
                            for r in &corpos[fi].saias {
                                let h = r.altura(q);
                                // Acima do cós a saia não empurra: com o corpo inclinado, abriria o pano no ombro.
                                let k = (h / 0.3 + 1.0).clamp(0.0, 1.0);
                                let passo = resto[(v + 1).min(nv - 1)] / r.comprida().max(1.0);
                                if k > 0.0 && (r.comprida() >= longa || h <= 1.0 + passo) {
                                    q = q.lerp(r.fora(q, if atras { 1.6 } else { 0.9 }, passo, fora), k);
                                }
                            }
                            // O que pende do quadril nasce debaixo do cinto: a primeira linha fica onde está.
                            if let (Some(r), true) = (&corpos[fi].tronco, (atras || abraca > 0.0) && !(v == 0 && f.ossos[0] == "hips")) {
                                q = r.fora_do_tronco(q, 1.3, resto[(v + 1).min(nv - 1)] / r.comprida().max(1.0), fora);
                            }
                            let d = (q - solta).dot(fora).max(0.0);
                            folha[v * nu + u] = q - fora * d;
                            let s = if v > 0 { saida(&corpos[fi].caps, q, fora, m.perna * 0.9) } else { 0.0 };
                            sai[v * nu + u] = d + if s > 0.0 { s + 1.0 } else { 0.0 };
                        }
                    }
                    // Em volta do ponto empurrado o pano faz tenda: não há degrau.
                    let largo = 2.0 * perfil(&f.perfil, 0.5).0 / (nu - 1) as f32;
                    for _ in 0..2 {
                        for (d, inclina) in [(nu as i32, 0.7f32), (-(nu as i32), 0.85), (1, 0.9), (-1, 0.9)] {
                            let todos = 0..(nu * nv) as i32;
                            let l: Vec<i32> = if d > 0 { todos.collect() } else { todos.rev().collect() };
                            for i in l {
                                let k = i + d;
                                if (0..(nu * nv) as i32).contains(&k) && (d.abs() != 1 || k / nu as i32 == i / nu as i32) {
                                    let cai = inclina * if d.abs() == 1 { largo } else { resto[k.max(i) as usize / nu] };
                                    sai[k as usize] = sai[k as usize].max(sai[i as usize] - cai);
                                }
                            }
                        }
                    }
                    for v in 0..nv {
                        let t = v as f32 / (nv - 1) as f32;
                        let meia = perfil(&f.perfil, t).0;
                        for u in 0..nu {
                            let s = u as f32 / (nu - 1) as f32 * 2.0 - 1.0;
                            let mut q = folha[v * nu + u] + fora * sai[v * nu + u];
                            if v > 0 {
                                // Tecido quase não estica no comprimento.
                                let ant = gr.p[(v - 1) * nu + u];
                                q = ant + (q - ant).clamp_length_max(resto[v] * 1.45);
                            }
                            q.y = q.y.max(0.4);
                            gr.p.push(q);
                            gr.l.push(Vec3::new(s * meia, (1.0 - t) * passo * (nv - 1) as f32, meia));
                        }
                    }
                    normais(&mut gr, &eixo);
                    for (n, _) in gr.n.iter_mut().zip(0..) {
                        if n.dot(fora) < 0.0 {
                            *n = -*n;
                        }
                    }
                    g.push(gr);
                }
            }
            _ => {}
        }
    }
    // A flecha se foi.
    for g in out.iter_mut().skip(tiro.unwrap_or(usize::MAX)) {
        g.retain(|g| formas[g.forma].tiro != "municao");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pano_sai_da_saia_para_o_lado_dele_sem_abrir_no_meio() {
        // Saia redonda de raio 10, inclinada para a frente como no voo; o pano cai nas costas e afundou nela.
        let giro = Quat::from_rotation_x(0.9);
        let r = Roda { ce: (0..14).map(|v| giro * Vec3::new(0.0, -(v as f32) * 2.0, 0.0)).collect(), giro, nu: 24, r: vec![10.0; 24 * 14], aneis: true };
        let q: Vec<Vec3> = (-4..=4).map(|x| giro.inverse() * r.fora(giro * Vec3::new(x as f32 * 2.0, -12.0, -2.0), 1.5, 0.0, giro * Vec3::NEG_Z)).collect();
        assert!(q.iter().all(|q| (q.x.hypot(q.z) - 11.5).abs() < 0.05 && q.z < 0.0), "{q:?}");
        let vao = q.windows(2).map(|w| w[1].x - w[0].x).fold(0.0, f32::max);
        assert!(vao < 4.0, "vão de {vao} px");
        // Sem lado, o empurrão é radial; e quem já está fora não se mexe.
        let p = giro * Vec3::new(3.0, -12.0, -4.0);
        assert!((giro.inverse() * r.fora(p, 0.0, 0.0, Vec3::ZERO) - Vec3::new(6.0, -12.0, -8.0)).length() < 0.05);
        let longe = giro * Vec3::new(9.0, -12.0, -9.0);
        assert_eq!(r.fora(longe, 1.5, 0.0, giro * Vec3::NEG_Z), longe);
    }
}
