//! Leitor de BVH (mocap da CMU).
use glam::{Quat, Vec3};
use pf_core::Res;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ch {
    Px,
    Py,
    Pz,
    Rx,
    Ry,
    Rz,
}

#[derive(Clone, Debug)]
pub struct Joint {
    pub name: String,
    pub parent: Option<usize>,
    pub offset: Vec3,
    ch: Vec<Ch>,
}

#[derive(Clone, Debug)]
pub struct Bvh {
    pub joints: Vec<Joint>,
    /// Segundos entre amostras.
    pub dt: f32,
    data: Vec<Vec<f32>>,
}

/// Posição e rotação globais de cada junta.
#[derive(Clone, Debug)]
pub struct Globals {
    pub pos: Vec<Vec3>,
    pub rot: Vec<Quat>,
}

impl Bvh {
    pub fn parse(txt: &str) -> Res<Bvh> {
        let (head, motion) = txt.split_once("MOTION").ok_or("BVH sem MOTION")?;
        let mut joints: Vec<Joint> = vec![];
        // Pilha de juntas abertas; None marca um "End Site" (não vira junta).
        let mut stack: Vec<Option<usize>> = vec![];
        let mut pend: Option<Option<usize>> = None;
        for l in head.lines() {
            let t: Vec<&str> = l.split_whitespace().collect();
            match t.first().copied() {
                Some("ROOT") | Some("JOINT") => {
                    let parent = stack.iter().rev().find_map(|s| *s);
                    joints.push(Joint { name: t.get(1).unwrap_or(&"?").to_string(), parent, offset: Vec3::ZERO, ch: vec![] });
                    pend = Some(Some(joints.len() - 1));
                }
                Some("End") => pend = Some(None),
                Some("{") => stack.push(pend.take().ok_or("BVH: chave sem junta")?),
                Some("}") => {
                    stack.pop().ok_or("BVH: chave a mais")?;
                }
                Some("OFFSET") => {
                    if let Some(Some(j)) = stack.last() {
                        joints[*j].offset = Vec3::new(num(&t, 1)?, num(&t, 2)?, num(&t, 3)?);
                    }
                }
                Some("CHANNELS") => {
                    let j = stack.last().copied().flatten().ok_or("BVH: CHANNELS fora de junta")?;
                    for c in &t[2..] {
                        joints[j].ch.push(match *c {
                            "Xposition" => Ch::Px,
                            "Yposition" => Ch::Py,
                            "Zposition" => Ch::Pz,
                            "Xrotation" => Ch::Rx,
                            "Yrotation" => Ch::Ry,
                            "Zrotation" => Ch::Rz,
                            o => return Err(format!("BVH: canal desconhecido {o}")),
                        });
                    }
                }
                _ => {}
            }
        }
        let n: usize = joints.iter().map(|j| j.ch.len()).sum();
        let mut dt = 1.0 / 120.0;
        let mut data = vec![];
        for l in motion.lines() {
            let l = l.trim();
            if l.is_empty() || l.starts_with("Frames") {
                continue;
            }
            if let Some(r) = l.strip_prefix("Frame Time:") {
                dt = r.trim().parse().map_err(|e| format!("BVH: Frame Time: {e}"))?;
                continue;
            }
            let v: Vec<f32> = l.split_whitespace().map(|x| x.parse::<f32>()).collect::<Result<_, _>>().map_err(|e| format!("BVH: numero invalido: {e}"))?;
            if v.len() != n {
                return Err(format!("BVH: quadro com {} valores, esperado {n}", v.len()));
            }
            data.push(v);
        }
        if data.len() < 2 || joints.is_empty() {
            return Err("BVH vazio".into());
        }
        Ok(Bvh { joints, dt, data })
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn joint(&self, name: &str) -> Res<usize> {
        self.joints.iter().position(|j| j.name == name).ok_or_else(|| format!("BVH sem a junta {name}"))
    }

    /// Cinemática direta do quadro `f`.
    pub fn globals(&self, f: usize) -> Globals {
        let v = &self.data[f];
        let mut g = Globals { pos: vec![], rot: vec![] };
        let mut k = 0;
        for j in &self.joints {
            let (mut p, mut q) = (Vec3::ZERO, Quat::IDENTITY);
            let mut has_pos = false;
            for c in &j.ch {
                let x = v[k];
                k += 1;
                match c {
                    Ch::Px => (p.x, has_pos) = (x, true),
                    Ch::Py => (p.y, has_pos) = (x, true),
                    Ch::Pz => (p.z, has_pos) = (x, true),
                    Ch::Rx => q *= Quat::from_rotation_x(x.to_radians()),
                    Ch::Ry => q *= Quat::from_rotation_y(x.to_radians()),
                    Ch::Rz => q *= Quat::from_rotation_z(x.to_radians()),
                }
            }
            let local = if has_pos { p } else { j.offset };
            let (gp, gq) = match j.parent {
                Some(i) => (g.pos[i] + g.rot[i] * local, g.rot[i] * q),
                None => (local, q),
            };
            g.pos.push(gp);
            g.rot.push(gq.normalize());
        }
        g
    }
}

fn num(t: &[&str], i: usize) -> Res<f32> {
    t.get(i).and_then(|s| s.parse().ok()).ok_or_else(|| "BVH: OFFSET invalido".to_string())
}
