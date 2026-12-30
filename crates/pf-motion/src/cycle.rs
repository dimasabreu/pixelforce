//! Extrai um ciclo perfeito (andar, correr) de um trecho de mocap.
use crate::body::{mean_quat, mirror, pow, Rots};
use crate::retarget::{Pose, Track};
use crate::skeleton::BONES;
use glam::{Quat, Vec3};
use pf_core::Res;
use std::f32::consts::{PI, TAU};

/// Folga do pé (em comprimentos de perna) abaixo da qual ele conta como apoiado.
pub const TOUCH: f32 = 0.032;

/// Ciclo contínuo: `at(u)` com u em [0, 1), começando no toque do pé esquerdo.
#[derive(Clone, Debug)]
pub struct Cycle {
    poses: Vec<Pose>,
    /// Avanço de um ciclo completo (dois passos), em comprimentos de perna.
    pub stride: f32,
    /// Duração real do ciclo na captura, em segundos.
    pub period: f32,
    /// Erro médio (graus por osso) entre início e fim antes de distribuir o resíduo.
    pub residual_deg: f32,
}

/// Distância angular média entre poses, em radianos por osso. Mãos e armas não contam.
pub fn pose_dist(a: &Rots, b: &Rots) -> f32 {
    const IGNORE: [usize; 4] = [6, 9, 16, 17];
    let mut s = 0.0;
    for i in (0..BONES).filter(|i| !IGNORE.contains(i)) {
        s += a[i].angle_between(b[i]);
    }
    s / (BONES - IGNORE.len()) as f32
}

/// Vira o trecho para +Z usando o deslocamento do quadril; se quase parado, a orientação dele.
pub fn face_forward(t: &mut Track) {
    let (a, b) = (t.poses[0].hip, t.poses[t.poses.len() - 1].hip);
    let d = b - a;
    let yaw = if Vec3::new(d.x, 0.0, d.z).length() > 0.6 {
        d.x.atan2(d.z)
    } else {
        let f: Vec3 = t.poses.iter().map(|p| p.rot[0] * Vec3::Z).sum();
        f.x.atan2(f.z)
    };
    t.turn(-yaw);
}

impl Cycle {
    /// Procura o par (início, período) com a menor diferença de pose e velocidade.
    pub fn extract(src: &Track, tmin: f32, tmax: f32, symmetric: bool) -> Res<Cycle> {
        let n = src.poses.len();
        let (lo, hi) = ((tmin / src.dt) as usize, (tmax / src.dt) as usize);
        let mut best = (f32::MAX, 0, 0);
        for i in 1..n {
            for t in lo..=hi {
                if i + t + 1 >= n {
                    break;
                }
                let (p, q) = (&src.poses[i], &src.poses[i + t]);
                let vel = |k: usize| src.poses[k + 1].hip - src.poses[k - 1].hip;
                let d = pose_dist(&p.rot, &q.rot) + (p.hip.y - q.hip.y).abs() + 2.0 * (vel(i) - vel(i + t)).length();
                if d < best.0 {
                    best = (d, i, t);
                }
            }
        }
        if best.2 == 0 {
            return Err("trecho curto demais para conter um ciclo".into());
        }
        let (i0, len) = (best.1, best.2);
        let mut c = src.cut(i0 as f32 * src.dt, (i0 + len) as f32 * src.dt);
        let residual_deg = pose_dist(&c.poses[0].rot, &c.poses[len].rot).to_degrees();
        face_forward(&mut c);
        close(&mut c.poses);
        c.poses.pop(); // a última pose agora é idêntica à primeira
        let stride = {
            let (a, b) = (src.poses[i0].hip, src.poses[i0 + len].hip);
            Vec3::new(b.x - a.x, 0.0, b.z - a.z).length()
        };
        let mut cy = Cycle { poses: c.poses, stride, period: len as f32 * src.dt, residual_deg };
        // Média do quadril no zero (só o balanço fica) e gira o rumo médio do corpo para a frente.
        let m = cy.poses.iter().map(|p| p.hip).sum::<Vec3>() / len as f32;
        for p in &mut cy.poses {
            p.hip.x -= m.x;
            p.hip.z -= m.z;
        }
        if symmetric {
            cy = cy.symmetrize();
        }
        // Começa no instante em que o pé esquerdo toca o chão: o apoio que vem depois do balanço
        // mais longo (um quadro ruidoso no meio do apoio não conta).
        let k = 480;
        let (mut start, mut gap, mut air) = (0.0, 0, 0);
        for i in 0..2 * k {
            let u = i as f32 / k as f32;
            if !cy.touch(u)[0] {
                air += 1;
            } else {
                if air > gap {
                    (gap, start) = (air, u);
                }
                air = 0;
            }
        }
        let np: Vec<Pose> = (0..len).map(|i| cy.at(start + i as f32 / len as f32)).collect();
        cy.poses = np;
        Ok(cy)
    }

    /// Pose na fase `u` (qualquer real; dá a volta).
    pub fn at(&self, u: f32) -> Pose {
        let n = self.poses.len();
        let x = u.rem_euclid(1.0) * n as f32;
        let i = (x as usize) % n;
        let j = (i + 1) % n;
        lerp_pose(&self.poses[i], &self.poses[j], x - x.floor())
    }

    /// Pés [esquerdo, direito] apoiados na fase `u`: baixos E indo para trás junto com o chão.
    /// Só a altura não basta: na caminhada o pé em balanço passa rente ao piso.
    pub fn touch(&self, u: f32) -> [bool; 2] {
        const E: f32 = 0.012;
        let (a, m, b) = (self.at(u - E), self.at(u), self.at(u + E));
        [0, 1].map(|s: usize| {
            let v = ((b.ankle[s].z - b.hip.z) - (a.ankle[s].z - a.hip.z)) / (2.0 * E);
            m.clear[s] < TOUCH && v < -0.3 * self.stride
        })
    }

    /// Média do passo esquerdo com o direito espelhado: tira o mancar da captura.
    fn symmetrize(&self) -> Cycle {
        let n = self.poses.len();
        let poses = (0..n)
            .map(|i| {
                let a = self.poses[i];
                let b = self.at(i as f32 / n as f32 + 0.5);
                let mb = mirror(&b.rot);
                let mut p = a;
                for k in 0..BONES {
                    p.rot[k] = a.rot[k].slerp(mb[k], 0.5);
                }
                p.hip = (a.hip + b.hip * Vec3::new(-1.0, 1.0, 1.0)) * 0.5;
                for s in 0..2 {
                    p.clear[s] = 0.5 * (a.clear[s] + b.clear[1 - s]);
                    p.ankle[s] = (a.ankle[s] + b.ankle[1 - s] * Vec3::new(-1.0, 1.0, 1.0)) * 0.5;
                }
                p
            })
            .collect();
        Cycle { poses, ..self.clone() }
    }
}

pub fn lerp_pose(a: &Pose, b: &Pose, k: f32) -> Pose {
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

/// Tira o avanço médio e espalha o erro entre fim e início ao longo de todo o ciclo.
fn close(ps: &mut [Pose]) {
    let n = ps.len() - 1;
    let (first, last) = (ps[0], ps[n]);
    let drift = last.hip - first.hip;
    let err: Vec<Quat> = (0..BONES).map(|b| first.rot[b] * last.rot[b].inverse()).collect();
    for (i, p) in ps.iter_mut().enumerate() {
        let k = i as f32 / n as f32;
        for b in 0..BONES {
            p.rot[b] = (pow(err[b], k - 0.5) * p.rot[b]).normalize();
        }
        p.hip -= drift * (k - 0.5) + first.hip * Vec3::new(1.0, 0.0, 1.0);
        for s in 0..2 {
            p.ankle[s] -= drift * (k - 0.5) + first.hip * Vec3::new(1.0, 0.0, 1.0);
            p.clear[s] = (p.clear[s] - (last.clear[s] - first.clear[s]) * (k - 0.5)).max(0.0);
        }
    }
}

/// Postura média de um trecho calmo, virada para a frente.
pub fn mean_pose(t: &Track) -> Pose {
    let mut p = t.poses[0];
    let n = t.poses.len() as f32;
    for b in 0..BONES {
        p.rot[b] = mean_quat(t.poses.iter().map(|q| q.rot[b]));
    }
    p.hip = t.poses.iter().map(|q| q.hip).sum::<Vec3>() / n;
    for s in 0..2 {
        p.clear[s] = 0.0;
        p.ankle[s] = t.poses.iter().map(|q| q.ankle[s]).sum::<Vec3>() / n;
    }
    p
}

/// Onda suave de período 1 (0 no início, 1 na metade).
pub fn swell(u: f32) -> f32 {
    0.5 - 0.5 * (u * TAU).cos()
}

/// Seno de período 1.
pub fn wave(u: f32) -> f32 {
    (u * 2.0 * PI).sin()
}
