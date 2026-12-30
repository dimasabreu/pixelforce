//! Corpo de referência: proporções humanas em comprimentos de perna, cinemática direta e
//! apoio dos pés. Serve para medir contato, ponta da arma e para desenhar o boneco-palito.
use crate::skeleton::{Bone, BONES};
use glam::{Quat, Vec3};

/// Meia distância entre as juntas do quadril.
pub const HIP_W: f32 = 0.11;
pub const THIGH: f32 = 0.49;
pub const SHIN: f32 = 0.44;
/// Altura do tornozelo (THIGH + SHIN + ANKLE = 1).
pub const ANKLE: f32 = 0.07;
/// Do tornozelo à ponta do pé e ao calcanhar.
pub const TOE: f32 = 0.20;
pub const HEEL: f32 = 0.06;
pub const SPINE: f32 = 0.30;
pub const CHEST: f32 = 0.30;
pub const HEAD: f32 = 0.36;
/// Meia largura dos ombros.
pub const SHOULDER: f32 = 0.21;
pub const UPPER: f32 = 0.34;
pub const FORE: f32 = 0.29;
pub const HAND: f32 = 0.08;
pub const BLADE: f32 = 0.95;

/// Pontos do corpo; nos pares, [0] = esquerdo e [1] = direito.
#[derive(Clone, Copy, Debug)]
pub struct Joints {
    pub hip: Vec3,
    pub waist: Vec3,
    pub neck: Vec3,
    pub crown: Vec3,
    pub shoulder: [Vec3; 2],
    pub elbow: [Vec3; 2],
    pub wrist: [Vec3; 2],
    pub hand: [Vec3; 2],
    pub hipj: [Vec3; 2],
    pub knee: [Vec3; 2],
    pub ankle: [Vec3; 2],
    pub heel: [Vec3; 2],
    pub toe: [Vec3; 2],
    pub tip: [Vec3; 2],
}

pub type Rots = [Quat; BONES];

/// Ossos do lado esquerdo e direito, na mesma ordem.
pub const LEG: [[Bone; 3]; 2] = [[Bone::ThighL, Bone::ShinL, Bone::FootL], [Bone::ThighR, Bone::ShinR, Bone::FootR]];
pub const ARM: [[Bone; 4]; 2] = [
    [Bone::ArmL, Bone::ForearmL, Bone::HandL, Bone::WeaponL],
    [Bone::ArmR, Bone::ForearmR, Bone::HandR, Bone::WeaponR],
];

/// Posições do corpo de referência. `root` segue a convenção de `ClipFrame::root`
/// (zero = quadril a uma perna do chão).
pub fn joints(rot: &Rots, root: Vec3) -> Joints {
    let d = |b: Bone| rot[b as usize] * b.bind_dir();
    let hip = root + Vec3::Y;
    let waist = hip + d(Bone::Spine) * SPINE;
    let neck = waist + d(Bone::Chest) * CHEST;
    let mut j = Joints {
        hip,
        waist,
        neck,
        crown: neck + d(Bone::Head) * HEAD,
        shoulder: [neck; 2],
        elbow: [neck; 2],
        wrist: [neck; 2],
        hand: [neck; 2],
        hipj: [hip; 2],
        knee: [hip; 2],
        ankle: [hip; 2],
        heel: [hip; 2],
        toe: [hip; 2],
        tip: [neck; 2],
    };
    for s in 0..2 {
        let side = if s == 0 { 1.0 } else { -1.0 };
        let a = ARM[s];
        j.shoulder[s] = neck + rot[Bone::Chest as usize] * Vec3::new(side * SHOULDER, -0.03, 0.0);
        j.elbow[s] = j.shoulder[s] + d(a[0]) * UPPER;
        j.wrist[s] = j.elbow[s] + d(a[1]) * FORE;
        j.hand[s] = j.wrist[s] + d(a[2]) * HAND;
        j.tip[s] = j.hand[s] + d(a[3]) * BLADE;
        let l = LEG[s];
        j.hipj[s] = hip + rot[Bone::Hips as usize] * Vec3::new(side * HIP_W, 0.0, 0.0);
        j.knee[s] = j.hipj[s] + d(l[0]) * THIGH;
        j.ankle[s] = j.knee[s] + d(l[1]) * SHIN;
        let f = rot[l[2] as usize];
        j.heel[s] = j.ankle[s] + f * Vec3::new(0.0, -ANKLE, -HEEL);
        j.toe[s] = j.ankle[s] + f * Vec3::new(0.0, -ANKLE, TOE);
    }
    j
}

impl Joints {
    /// Altura do ponto mais baixo de cada pé.
    pub fn sole(&self) -> [f32; 2] {
        [self.heel[0].y.min(self.toe[0].y), self.heel[1].y.min(self.toe[1].y)]
    }
}

/// Espelha a pose (troca esquerda e direita).
pub fn mirror(rot: &Rots) -> Rots {
    let mut o = *rot;
    for b in Bone::ALL {
        let q = rot[swap(b) as usize];
        o[b as usize] = Quat::from_xyzw(q.x, -q.y, -q.z, q.w);
    }
    o
}

pub fn swap(b: Bone) -> Bone {
    use Bone::*;
    match b {
        ArmL => ArmR,
        ForearmL => ForearmR,
        HandL => HandR,
        WeaponL => WeaponR,
        ArmR => ArmL,
        ForearmR => ForearmL,
        HandR => HandL,
        WeaponR => WeaponL,
        ThighL => ThighR,
        ShinL => ShinR,
        FootL => FootR,
        ThighR => ThighL,
        ShinR => ShinL,
        FootR => FootL,
        o => o,
    }
}

/// Rotações relativas ao osso pai.
pub fn to_local(rot: &Rots) -> Rots {
    let mut o = *rot;
    for b in Bone::ALL {
        if let Some(p) = b.parent() {
            o[b as usize] = (rot[p as usize].inverse() * rot[b as usize]).normalize();
        }
    }
    o
}

/// Inverso de `to_local`.
pub fn to_global(loc: &Rots) -> Rots {
    let mut o = *loc;
    // A ordem do enum já põe o pai antes do filho, menos as armas, que vêm por último.
    for b in Bone::ALL {
        if let Some(p) = b.parent() {
            o[b as usize] = (o[p as usize] * loc[b as usize]).normalize();
        }
    }
    o
}

/// Leva o tornozelo do lado `s` até `target` dobrando o joelho no plano em que ele já dobra.
/// A orientação do pé não muda.
pub fn leg_ik(rot: &mut Rots, root: Vec3, s: usize, target: Vec3) {
    let j = joints(rot, root);
    let (h, k, a) = (j.hipj[s], j.knee[s], j.ankle[s]);
    let to = target - h;
    let dist = to.length().clamp((THIGH - SHIN).abs() + 0.05, (THIGH + SHIN) * 0.9995);
    if to.length() < 1e-4 {
        return;
    }
    let dir = to.normalize();
    let th = rot[LEG[s][0] as usize];
    // Frente do joelho: do desvio atual do joelho ou, com a perna reta, da própria coxa.
    let bend = (k - h) - (a - h) * ((k - h).dot(a - h) / (a - h).length_squared().max(1e-6));
    let front = th * Vec3::Z;
    let w = (bend.length() / 0.06).clamp(0.0, 1.0);
    let pole = front.normalize() * (1.0 - w) + bend.normalize_or_zero() * w;
    let pole = (pole - dir * pole.dot(dir)).normalize_or(front);
    let c = ((THIGH * THIGH + dist * dist - SHIN * SHIN) / (2.0 * THIGH * dist)).clamp(-1.0, 1.0);
    let knee = h + dir * (c * THIGH) + pole * ((1.0 - c * c).sqrt() * THIGH);
    let ank = h + dir * dist;
    aim(rot, LEG[s][0], knee - h);
    aim(rot, LEG[s][1], ank - knee);
}

/// Gira o osso pelo menor arco até apontar para `dir`, preservando a torção.
pub fn aim(rot: &mut Rots, b: Bone, dir: Vec3) {
    let i = b as usize;
    let cur = rot[i] * b.bind_dir();
    if dir.length_squared() > 1e-9 {
        rot[i] = (Quat::from_rotation_arc(cur.normalize(), dir.normalize()) * rot[i]).normalize();
    }
}

/// Média de quaternions próximos entre si.
pub fn mean_quat(it: impl Iterator<Item = Quat>) -> Quat {
    let mut acc = glam::Vec4::ZERO;
    for q in it {
        let v = glam::Vec4::from(q);
        acc += if acc.dot(v) < 0.0 { -v } else { v };
    }
    if acc.length_squared() < 1e-9 { Quat::IDENTITY } else { Quat::from_vec4(acc.normalize()) }
}

/// Potência fracionária de uma rotação (k = 0.5 é metade do giro).
pub fn pow(q: Quat, k: f32) -> Quat {
    let q = if q.w < 0.0 { -q } else { q };
    let (ax, an) = q.to_axis_angle();
    if an.abs() < 1e-6 { Quat::IDENTITY } else { Quat::from_axis_angle(ax, an * k) }
}

/// Rumo (giro em torno de Y) para onde a rotação aponta o +Z.
pub fn yaw(q: Quat) -> f32 {
    let f = q * Vec3::Z;
    f.x.atan2(f.z)
}
