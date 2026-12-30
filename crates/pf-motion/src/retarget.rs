//! Converte as fontes (BVH da CMU, GLB da KayKit) para o esqueleto canônico.
//!
//! Regra: rot = giro global da junta desde o repouso da fonte × alinhamento, onde o
//! alinhamento leva a direção canônica do osso à direção dele no repouso da fonte.
use crate::body::{Rots, ANKLE, HEEL, TOE};
use crate::bvh::Bvh;
use crate::glb::Glb;
use crate::skeleton::{Bone, BONES};
use glam::{Quat, Vec3};
use pf_core::Res;
use std::f32::consts::FRAC_PI_2;

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub rot: Rots,
    /// Centro das juntas do quadril no mundo, em comprimentos de perna (chão em y = 0).
    pub hip: Vec3,
    pub ankle: [Vec3; 2],
    /// Distância do ponto mais baixo de cada pé ao chão.
    pub clear: [f32; 2],
}

/// Movimento contínuo já no esqueleto canônico.
#[derive(Clone, Debug)]
pub struct Track {
    pub dt: f32,
    pub poses: Vec<Pose>,
}

impl Track {
    pub fn duration(&self) -> f32 {
        (self.poses.len().max(1) - 1) as f32 * self.dt
    }

    /// Pose interpolada no instante `t` (segundos).
    pub fn at(&self, t: f32) -> Pose {
        let x = (t / self.dt).clamp(0.0, (self.poses.len() - 1) as f32);
        let i = (x as usize).min(self.poses.len() - 1);
        let j = (i + 1).min(self.poses.len() - 1);
        let k = x - i as f32;
        let (a, b) = (&self.poses[i], &self.poses[j]);
        let mut p = *a;
        for n in 0..BONES {
            p.rot[n] = a.rot[n].slerp(b.rot[n], k);
        }
        p.hip = a.hip.lerp(b.hip, k);
        for s in 0..2 {
            p.ankle[s] = a.ankle[s].lerp(b.ankle[s], k);
            p.clear[s] = a.clear[s] + (b.clear[s] - a.clear[s]) * k;
        }
        p
    }

    /// Gira o mundo inteiro em torno de Y.
    pub fn turn(&mut self, yaw: f32) {
        let q = Quat::from_rotation_y(yaw);
        for p in &mut self.poses {
            for r in &mut p.rot {
                *r = (q * *r).normalize();
            }
            p.hip = q * p.hip;
            p.ankle = p.ankle.map(|a| q * a);
        }
    }

    /// Recorta o intervalo [a, b] (segundos).
    pub fn cut(&self, a: f32, b: f32) -> Track {
        let n = self.poses.len();
        let i = ((a / self.dt).round() as usize).min(n - 1);
        let j = ((b / self.dt).round() as usize).clamp(i, n - 1);
        Track { dt: self.dt, poses: self.poses[i..=j].to_vec() }
    }
}

/// Empunhadura natural: com o braço solto a lâmina sai para a frente, do lado do polegar.
pub fn grip(hand: Quat, tilt: f32) -> Quat {
    (hand * Quat::from_rotation_x(FRAC_PI_2 - tilt)).normalize()
}

const T_ARM: [f32; 2] = [FRAC_PI_2, -FRAC_PI_2];

/// Põe o chão em y = 0. `h` = altura do ponto mais baixo de cada pé na fonte.
///
/// O chão de cada pé é a altura mediana dele enquanto está baixo e quase parado (apoio). Um
/// mínimo simples não serve: marcador ruidoso e sola aproximada deslocam o chão em até 3% da
/// perna, o bastante para perder o contato.
fn settle(poses: &mut [Pose], h: &[[f32; 2]], dt: f32) {
    let n = poses.len();
    let w = ((0.025 / dt) as usize).max(1);
    let mut g = [0.0f32; 2];
    for s in 0..2 {
        let speed: Vec<f32> = (0..n)
            .map(|i| {
                let (a, b) = (i.saturating_sub(w), (i + w).min(n - 1));
                (poses[b].ankle[s] - poses[a].ankle[s]).length() / ((b - a).max(1) as f32 * dt)
            })
            .collect();
        let peak = speed.iter().copied().fold(0.0, f32::max);
        let mut all: Vec<f32> = h.iter().map(|x| x[s]).collect();
        all.sort_by(f32::total_cmp);
        let base = all[n * 3 / 100];
        let mut st: Vec<f32> = (0..n).filter(|&i| h[i][s] < base + 0.08 && speed[i] < (0.25 * peak).max(0.5)).map(|i| h[i][s]).collect();
        st.sort_by(f32::total_cmp);
        g[s] = if st.len() < 4 { base } else { st[st.len() / 2] };
    }
    for (p, h) in poses.iter_mut().zip(h) {
        p.hip.y -= 0.5 * (g[0] + g[1]);
        for s in 0..2 {
            p.ankle[s].y -= g[s];
            p.clear[s] = (h[s] - g[s]).max(0.0);
        }
    }
}

/// Altura do ponto mais baixo do pé: ponta ou calcanhar, com o tornozelo a `ankle_h` da sola.
fn sole_height(ankle: Vec3, foot: Quat, ankle_h: f32) -> f32 {
    let k = ankle_h / ANKLE;
    let h = |v: Vec3| (ankle + foot * (v * k)).y;
    h(Vec3::new(0.0, -ANKLE, TOE)).min(h(Vec3::new(0.0, -ANKLE, -HEEL)))
}

pub fn from_bvh(b: &Bvh) -> Res<Track> {
    let hips = b.joint("Hips")?;
    let lower = b.joint("LowerBack")?;
    let spine = b.joint("Spine")?;
    let chest = b.joint("Spine1")?;
    let head = b.joint("Head")?;
    let arm = [
        [b.joint("LeftArm")?, b.joint("LeftForeArm")?, b.joint("LeftHand")?],
        [b.joint("RightArm")?, b.joint("RightForeArm")?, b.joint("RightHand")?],
    ];
    let leg = [
        [b.joint("LeftUpLeg")?, b.joint("LeftLeg")?, b.joint("LeftFoot")?],
        [b.joint("RightUpLeg")?, b.joint("RightLeg")?, b.joint("RightFoot")?],
    ];
    // O repouso (rotações zero) tem braços exatamente em T e pernas abertas ~20 graus.
    for (s, x) in [(0, 1.0f32), (1, -1.0)] {
        let o = b.joints[arm[s][1]].offset.normalize();
        if o.x * x < 0.98 {
            return Err(format!("BVH: o repouso nao esta em T-pose (braco {o})"));
        }
    }
    // Quadro 0 = T-pose do conversor, com a cabeça corrigida para "olhar em frente".
    let tpose = b.globals(0);
    let head_fix = tpose.rot[head].inverse();
    let splay = [0, 1].map(|s: usize| {
        let o = b.joints[leg[s][1]].offset;
        Quat::from_rotation_z(o.x.atan2(-o.y))
    });
    let l = |i: usize| b.joints[i].offset.length();
    let ankle_u = 0.92; // altura do tornozelo nas unidades do arquivo
    let leg_len = 0.5 * (l(leg[0][1]) + l(leg[0][2]) + l(leg[1][1]) + l(leg[1][2])) + ankle_u;

    let mut poses = vec![];
    for f in 1..b.len() {
        let g = b.globals(f);
        let mut rot = [Quat::IDENTITY; BONES];
        let mut set = |b: Bone, q: Quat| rot[b as usize] = q.normalize();
        set(Bone::Hips, g.rot[hips]);
        set(Bone::Spine, g.rot[lower].slerp(g.rot[spine], 0.5));
        set(Bone::Chest, g.rot[chest]);
        set(Bone::Head, g.rot[head] * head_fix);
        for s in 0..2 {
            let t = Quat::from_rotation_z(T_ARM[s]);
            let a = crate::body::ARM[s];
            for k in 0..3 {
                set(a[k], g.rot[arm[s][k]] * t);
            }
            set(a[3], grip(g.rot[arm[s][2]] * t, 0.35));
            for k in 0..3 {
                set(crate::body::LEG[s][k], g.rot[leg[s][k]] * splay[s]);
            }
        }
        let ankle = [g.pos[leg[0][2]] / leg_len, g.pos[leg[1][2]] / leg_len];
        let hip = (g.pos[leg[0][0]] + g.pos[leg[1][0]]) * 0.5 / leg_len;
        poses.push(Pose { rot, hip, ankle, clear: [0.0; 2] });
    }
    let h: Vec<[f32; 2]> = poses.iter().map(|p| [0, 1].map(|s: usize| sole_height(p.ankle[s], p.rot[crate::body::LEG[s][2] as usize], ankle_u / leg_len))).collect();
    settle(&mut poses, &h, b.dt);
    Ok(Track { dt: b.dt, poses })
}

/// Os bonecos KayKit têm perna de criança (o corpo mede 3,4 pernas; um adulto, 2). Medido em
/// pernas, qualquer deslocamento deles sai grande demais para um corpo humano.
const KAY_TRAVEL: f32 = 0.6;

pub fn from_glb(g: &Glb, clip: &str) -> Res<Track> {
    let bind = g.globals(g.anim("T-Pose")?, 0.0);
    let a = g.anim(clip)?;
    let side = |n: &str| -> Res<[usize; 2]> { Ok([g.joint(&format!("{n}.l"))?, g.joint(&format!("{n}.r"))?]) };
    let trunk = [(Bone::Hips, g.joint("hips")?), (Bone::Spine, g.joint("spine")?), (Bone::Chest, g.joint("chest")?), (Bone::Head, g.joint("head")?)];
    let arm = [side("upperarm")?, side("lowerarm")?, side("hand")?];
    let slot = side("handslot")?;
    let leg = [side("upperleg")?, side("lowerleg")?, side("foot")?];
    let toes = side("toes")?;
    for (s, x) in [(0, 1.0f32), (1, -1.0)] {
        let d = (bind.pos[arm[1][s]] - bind.pos[arm[0][s]]).normalize();
        if d.x * x < 0.98 {
            return Err(format!("GLB: o clipe T-Pose nao esta em T (braco {d})"));
        }
    }
    let leg_len = (bind.pos[leg[0][0]].y + bind.pos[leg[0][1]].y) * 0.5;
    // Alinhamento das pernas: da vertical canônica até a direção real do osso no repouso.
    let al = |i: usize, j: usize| Quat::from_rotation_arc(Vec3::NEG_Y, (bind.pos[j] - bind.pos[i]).normalize());

    let n = ((a.duration * 60.0).round() as usize).max(1);
    let dt = if a.duration > 0.0 { a.duration / n as f32 } else { 1.0 / 60.0 };
    let mut poses = vec![];
    let mut low = vec![];
    for f in 0..=n {
        let q = g.globals(a, f as f32 * dt);
        let delta = |i: usize| q.rot[i] * bind.rot[i].inverse();
        let mut rot = [Quat::IDENTITY; BONES];
        let mut set = |b: Bone, q: Quat| rot[b as usize] = q.normalize();
        for (b, i) in trunk {
            set(b, delta(i));
        }
        for s in 0..2 {
            for k in 0..3 {
                set(crate::body::ARM[s][k], delta(arm[k][s]) * Quat::from_rotation_z(T_ARM[s]));
            }
            // A lâmina é o +Y local do encaixe da mão.
            set(crate::body::ARM[s][3], q.rot[slot[s]]);
            set(crate::body::LEG[s][0], delta(leg[0][s]) * al(leg[0][s], leg[1][s]));
            set(crate::body::LEG[s][1], delta(leg[1][s]) * al(leg[1][s], leg[2][s]));
            set(crate::body::LEG[s][2], delta(leg[2][s]));
        }
        let ankle = [q.pos[leg[2][0]] / leg_len, q.pos[leg[2][1]] / leg_len];
        let hip = (q.pos[leg[0][0]] + q.pos[leg[0][1]]) * 0.5 / leg_len;
        low.push([0, 1].map(|s: usize| {
            let heel = q.pos[leg[2][s]] + delta(leg[2][s]) * Vec3::new(0.0, -bind.pos[leg[2][s]].y, -0.04);
            let toe = q.pos[toes[s]].y - bind.pos[toes[s]].y;
            toe.min(heel.y) / leg_len
        }));
        poses.push(Pose { rot, hip, ankle, clear: [0.0; 2] });
    }
    settle(&mut poses, &low, dt);
    for p in &mut poses {
        p.hip = Vec3::new(p.hip.x * KAY_TRAVEL, p.hip.y, p.hip.z * KAY_TRAVEL);
        p.clear = p.clear.map(|c| c * KAY_TRAVEL);
    }
    if clip.contains("Ranged") {
        // Armas de tiro saem pelo +X do encaixe; na convenção canônica a arma aponta +Y.
        let q = Quat::from_rotation_z(-FRAC_PI_2);
        for p in &mut poses {
            for b in [Bone::WeaponR, Bone::WeaponL] {
                p.rot[b as usize] *= q;
            }
        }
    }
    Ok(Track { dt, poses })
}
