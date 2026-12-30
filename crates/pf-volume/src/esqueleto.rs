//! Descobre os ossos de um modelo 3D pelo nome e pela hierarquia e move o esqueleto dele
//! com os movimentos da biblioteca. As proporções são sempre as do modelo.

use crate::importar::{alinhar, Modelo3};
use crate::malha::{segurar, Osso, Pose};
use crate::modelo::Segura;
use glam::{Affine3A, Mat3, Quat, Vec3};
use pf_core::Res;
use pf_motion::body::{joints, ANKLE, ARM, HIP_W, LEG, SHIN, THIGH};
use pf_motion::glb::GlbAnim;
use pf_motion::{Bone, Clip, BONES};
use std::collections::BTreeMap;

/// Parte um nome em palavras: "mixamorig:LeftForeArm" = left, fore, arm.
pub fn palavras(n: &str) -> Vec<String> {
    let (mut o, mut p): (Vec<String>, Option<char>) = (vec![String::new()], None);
    let c: Vec<char> = n.chars().collect();
    for (i, &k) in c.iter().enumerate() {
        let quebra = p.is_some_and(|p| {
            (p.is_lowercase() && k.is_uppercase()) || (p.is_alphabetic() != k.is_alphabetic()) || (p.is_uppercase() && k.is_uppercase() && c.get(i + 1).is_some_and(|q| q.is_lowercase()))
        });
        if quebra || !k.is_alphanumeric() {
            o.push(String::new());
        }
        if k.is_alphanumeric() {
            if let Some(u) = o.last_mut() {
                u.extend(k.to_lowercase());
            }
        }
        p = Some(k);
    }
    o.retain(|w| !w.is_empty());
    o
}

/// Lado do nome: 0 = esquerdo, 1 = direito.
pub fn lado(p: &[String]) -> Option<usize> {
    p.iter().find_map(|w| match w.as_str() {
        "l" | "left" | "esq" | "esquerda" | "esquerdo" => Some(0),
        "r" | "right" | "dir" | "direita" | "direito" => Some(1),
        _ => None,
    })
}

fn osso_do_nome(n: &str) -> Option<(&'static str, Option<usize>)> {
    if n.contains("IK") || n.contains("Pole") {
        return None;
    }
    let p = palavras(n);
    if p.iter().any(|w| ["ik", "fk", "control", "ctrl", "pole", "target", "twist", "roll", "mch", "org", "thumb", "index", "middle", "ring", "pinky", "finger", "toe", "toes", "ball", "end", "nub"].contains(&w.as_str())) {
        return None;
    }
    let l = lado(&p);
    let s: String = p.iter().filter(|w| lado(std::slice::from_ref(w)).is_none() && !["mixamorig", "def", "bip", "j", "c", "bone", "jnt", "joint", "rig", "valvebiped"].contains(&w.as_str()) && !w.chars().all(|c| c.is_numeric())).cloned().collect();
    let tem = |v: &[&str]| v.iter().any(|k| s.contains(k));
    let o = if l.is_some() {
        if tem(&["handslot", "weapon", "prop", "slot", "grip"]) || s == "arma" {
            "arma"
        } else if tem(&["forearm", "lowerarm", "armlower", "lowarm", "elbow", "antebra"]) {
            "antebraco"
        } else if tem(&["shoulder", "clavicle", "collar", "ombro"]) {
            "ombro"
        } else if tem(&["upperarm", "armupper", "uparm", "braco"]) || s == "arm" {
            "braco"
        } else if tem(&["hand", "palm"]) || s == "mao" {
            "mao"
        } else if tem(&["wrist", "punho"]) {
            "punho"
        } else if tem(&["upleg", "upperleg", "legupper", "thigh", "coxa", "hip"]) {
            "coxa"
        } else if tem(&["lowerleg", "leglower", "shin", "calf", "knee", "canela"]) || s == "leg" || s == "perna" {
            "canela"
        } else if tem(&["foot", "ankle"]) || s == "pe" {
            "pe"
        } else {
            return None;
        }
    } else if tem(&["hips", "pelvis", "quadril"]) || s == "hip" {
        "quadril"
    } else if s == "head" || s == "cabeca" {
        "cabeca"
    } else if tem(&["neck", "pescoco"]) {
        "pescoco"
    } else {
        return None;
    };
    Some((o, l))
}

/// Malha e esqueleto já em pixels: y = 0 no chão, personagem de frente para +Z.
pub struct Boneco {
    pub m: Modelo3,
    /// Do espaço do arquivo para pixels.
    pub norma: Affine3A,
    /// Altura total em pixels.
    pub altura: f32,
    /// Comprimento da perna em pixels.
    pub perna: f32,
    pub esq: Option<Esqueleto>,
}

#[derive(Clone, Debug)]
pub struct Esqueleto {
    /// Nó do arquivo que faz o papel de cada osso.
    pub no: [Option<usize>; BONES],
    /// Osso que move cada nó.
    pub de_no: Vec<usize>,
    /// Junta de cada osso em repouso, em pixels.
    pub pos: [Vec3; BONES],
    /// Giro do repouso do arquivo até a pose canônica.
    pub al: [Quat; BONES],
    /// Fim do osso em repouso.
    pub fim: [Vec3; BONES],
    pub tornozelo: f32,
}

/// Tamanho pedido: altura total ou comprimento da perna, em pixels.
#[derive(Clone, Copy, Debug)]
pub enum Medida {
    Altura(f32),
    Perna(f32),
    /// Já está em pixels: só vale para peça sem esqueleto.
    Escala(f32),
}

fn mapear(m: &Modelo3, forcado: &BTreeMap<String, String>) -> Res<Option<([Option<usize>; BONES], Vec<usize>)>> {
    let n = m.nos.len();
    let mut ach: BTreeMap<(&str, usize), usize> = BTreeMap::new();
    let ordem = m.ordem();
    let tem_pele = m.juntas.iter().any(|&j| j);
    for &i in &ordem {
        if tem_pele && !m.juntas[i] {
            continue;
        }
        if let Some((o, l)) = osso_do_nome(&m.nos[i].nome) {
            ach.entry((o, l.unwrap_or(0))).or_insert(i);
        }
    }
    let acha = |o: &'static str, l: usize| ach.get(&(o, l)).copied();
    let sobe = |i: usize| -> Vec<usize> {
        let mut v = vec![i];
        while let Some(p) = m.nos[v[v.len() - 1]].pai {
            v.push(p);
            if v.len() > n {
                break;
            }
        }
        v
    };
    // Primeiro ancestral comum de dois nós.
    let comum = |a: usize, b: usize| { let s = sobe(b); sobe(a).into_iter().find(|x| s.contains(x)) };
    let mut o = [None; BONES];
    for s in 0..2 {
        let braco = acha("braco", s).or_else(|| acha("ombro", s));
        for (k, v) in ARM[s].into_iter().zip([braco, acha("antebraco", s), acha("mao", s).or_else(|| acha("punho", s)), acha("arma", s)]) {
            o[k as usize] = v;
        }
        for (k, v) in LEG[s].into_iter().zip([acha("coxa", s), acha("canela", s), acha("pe", s)]) {
            o[k as usize] = v;
        }
    }
    o[Bone::Hips as usize] = acha("quadril", 0).or_else(|| comum(o[Bone::ThighL as usize]?, o[Bone::ThighR as usize]?));
    o[Bone::Chest as usize] = o[Bone::ArmL as usize].zip(o[Bone::ArmR as usize]).and_then(|(a, b)| comum(a, b)).filter(|&c| Some(c) != o[Bone::Hips as usize]);
    o[Bone::Head as usize] = acha("cabeca", 0).or_else(|| acha("pescoco", 0));
    if let (Some(c), Some(h)) = (o[Bone::Chest as usize], o[Bone::Hips as usize]) {
        // Primeiro osso da coluna, acima do quadril.
        let s = sobe(c);
        if let Some(k) = s.iter().position(|&x| x == h) {
            o[Bone::Spine as usize] = (k >= 2).then(|| s[k - 1]);
        }
    }
    for (b, nome) in forcado {
        let k = Bone::parse(b).ok_or_else(|| format!("ossos: '{b}' não existe; use {}", Bone::ALL.map(|b| b.name()).join(", ")))?;
        o[k as usize] = Some(m.nos.iter().position(|x| &x.nome == nome).ok_or_else(|| format!("ossos: o modelo não tem a junta '{nome}'"))?);
    }
    let preciso = [Bone::Hips, Bone::Head, Bone::ArmL, Bone::ForearmL, Bone::ArmR, Bone::ForearmR, Bone::ThighL, Bone::ShinL, Bone::FootL, Bone::ThighR, Bone::ShinR, Bone::FootR];
    if preciso.iter().any(|&b| o[b as usize].is_none()) {
        return Ok(None);
    }
    // Cada nó segue o osso mais próximo acima dele.
    let mut de = vec![Bone::Hips as usize; n];
    for &i in &ordem {
        de[i] = match o.iter().position(|&x| x == Some(i)) {
            Some(b) => b,
            None => m.nos[i].pai.map_or(Bone::Hips as usize, |p| de[p]),
        };
    }
    Ok(Some((o, de)))
}

/// Correção em graus (x, y, z) como giro.
pub fn giro(g: [f32; 3]) -> Quat {
    Quat::from_euler(glam::EulerRot::YXZ, g[1].to_radians(), g[0].to_radians(), g[2].to_radians())
}

/// O arquivo já traz um esqueleto humano que dá para reconhecer?
pub fn humano(m: &Modelo3, ossos: &BTreeMap<String, String>) -> Res<bool> {
    Ok(mapear(m, ossos)?.is_some())
}

/// Nomes de juntas que o usuário pode querer apontar à mão.
pub fn juntas(m: &Modelo3) -> Vec<String> {
    m.nos.iter().zip(&m.juntas).filter(|(_, &j)| j).map(|(n, _)| n.nome.clone()).collect()
}

impl Boneco {
    /// `gira`: correção em graus (x, y, z) para modelos que não estão em pé e de frente.
    /// `cabeca`: aumento da cabeça em torno da junta dela (1 = a do modelo).
    pub fn novo(mut m: Modelo3, medida: Medida, gira: [f32; 3], ossos: &BTreeMap<String, String>, cabeca: f32, conta: impl Fn(&str) -> bool) -> Res<Boneco> {
        let extra = giro(gira);
        let mapa = mapear(&m, ossos)?;
        if let (Some((o, de)), true) = (&mapa, (cabeca - 1.0).abs() > 1e-3) {
            let h = o[Bone::Head as usize].map(|i| Vec3::from(m.nos[i].rep.translation)).unwrap_or_default();
            for ob in &mut m.objetos {
                for i in 0..ob.p.len() {
                    let w: f32 = (0..4).filter(|&k| de[ob.j[i][k] as usize] == Bone::Head as usize).map(|k| ob.w[i][k]).sum();
                    ob.p[i] = ob.p[i] + (ob.p[i] - h) * (cabeca - 1.0) * w;
                }
            }
        }
        let at = |i: usize| Vec3::from(m.nos[i].rep.translation);
        // Em pé e de frente: o braço esquerdo aponta para +X e a cabeça para +Y.
        let giro = match &mapa {
            Some((o, _)) => {
                let p = |b: Bone| o[b as usize].map(at).unwrap_or_default();
                let (x, y) = (p(Bone::ThighL) - p(Bone::ThighR) + p(Bone::ArmL) - p(Bone::ArmR), p(Bone::Head) - p(Bone::Hips));
                extra * alinhar(x, y).inverse()
            }
            None => extra,
        };
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        let todos = m.objetos.iter().all(|o| !conta(&o.nome));
        for p in m.objetos.iter().filter(|o| todos || conta(&o.nome)).flat_map(|o| &o.p) {
            let q = giro * *p;
            lo = lo.min(q);
            hi = hi.max(q);
        }
        let tam = hi - lo;
        if !tam.is_finite() || tam.max_element() <= 0.0 {
            return Err("modelo sem volume".into());
        }
        let mut meio = Vec3::new((lo.x + hi.x) * 0.5, lo.y, (lo.z + hi.z) * 0.5);
        let mut perna = tam.y * 0.5;
        if let Some((o, _)) = &mapa {
            let q = [Bone::ThighL, Bone::ThighR].map(|b| giro * o[b as usize].map(at).unwrap_or_default());
            let c = (q[0] + q[1]) * 0.5;
            perna = c.y - lo.y;
            meio = Vec3::new(c.x, lo.y, c.z);
            if perna <= tam.y * 0.02 {
                return Err("as pernas do modelo não estão embaixo do quadril; corrija com 'gira'".into());
            }
        }
        let k = match medida {
            Medida::Altura(a) => a / if mapa.is_some() { tam.y } else { tam.max_element() },
            Medida::Perna(p) => p / perna,
            Medida::Escala(k) => k,
        };
        let norma = Affine3A::from_mat3_translation(Mat3::from_quat(giro) * k, -meio * k);
        for o in &mut m.objetos {
            o.p.iter_mut().for_each(|p| *p = norma.transform_point3(*p));
            o.n.iter_mut().for_each(|n| *n = giro * *n);
        }
        let perna = perna * k;
        let esq = mapa.map(|(no, de_no)| {
            let glob = |i: usize| norma * m.nos[i].rep;
            let p = |b: Bone| no[b as usize].map(|i| Vec3::from(glob(i).translation));
            let mut pos = [Vec3::ZERO; BONES];
            let hip = Vec3::Y * perna;
            pos[0] = hip;
            let peito = p(Bone::Chest).unwrap_or_else(|| hip.lerp(p(Bone::Head).unwrap_or(hip), 0.6));
            pos[Bone::Chest as usize] = peito;
            pos[Bone::Spine as usize] = p(Bone::Spine).unwrap_or_else(|| hip.lerp(peito, 0.5));
            for b in Bone::ALL.into_iter().skip(3) {
                let q = b.parent().map_or(hip, |q| pos[q as usize]);
                pos[b as usize] = p(b).unwrap_or(q);
            }
            for s in 0..2 {
                let [_, fa, ma, ar] = ARM[s].map(|b| b as usize);
                // Sem junta de mão: a ponta do antebraço, pela malha.
                if no[ma].is_none() {
                    pos[ma] = pos[fa] + (pos[fa] - pos[ARM[s][0] as usize]) * 0.85;
                }
                if no[ar].is_none() {
                    pos[ar] = pos[ma] + (pos[ma] - pos[fa]).normalize_or(Vec3::NEG_Y) * perna * 0.08;
                }
            }
            let mut al = [Quat::IDENTITY; BONES];
            let mut fim = pos;
            let topo = hi.y * k - lo.y * k;
            fim[0] = pos[Bone::Spine as usize];
            fim[Bone::Spine as usize] = pos[Bone::Chest as usize];
            fim[Bone::Chest as usize] = pos[Bone::Head as usize];
            fim[Bone::Head as usize] = Vec3::new(pos[Bone::Head as usize].x, topo.max(pos[Bone::Head as usize].y + 1.0), pos[Bone::Head as usize].z);
            for s in 0..2 {
                let [ua, fa, ma, ar] = ARM[s].map(|b| b as usize);
                let [th, sh, ft] = LEG[s].map(|b| b as usize);
                fim[ua] = pos[fa];
                fim[fa] = pos[ma];
                fim[ma] = pos[ma] + (pos[ma] - pos[fa]).normalize_or(Vec3::NEG_Y) * perna * 0.08;
                fim[ar] = pos[ar] + Vec3::Y * perna;
                fim[th] = pos[sh];
                fim[sh] = pos[ft];
                fim[ft] = Vec3::new(pos[ft].x, pos[ft].y * 0.3, pos[ft].z + perna * 0.25);
                for b in [ua, fa, th, sh] {
                    al[b] = Quat::from_rotation_arc((fim[b] - pos[b]).normalize_or(Vec3::NEG_Y), Vec3::NEG_Y);
                }
                al[ma] = al[fa];
                // A lâmina é o +Y do encaixe da mão.
                al[ar] = match no[ar] {
                    Some(i) => Quat::from_mat3(&Mat3::from(glob(i).matrix3 / k.max(1e-9)).orto()).inverse(),
                    None => al[fa],
                };
            }
            Esqueleto { no, de_no, pos, al, fim, tornozelo: 0.5 * (pos[Bone::FootL as usize].y + pos[Bone::FootR as usize].y) }
        });
        Ok(Boneco { altura: tam.y * k, m, norma, perna, esq })
    }

    /// Clipes que vêm dentro do arquivo.
    pub fn proprios(&self) -> Vec<(&str, f32)> {
        self.m.glb.iter().flat_map(|g| g.anims.iter().map(|a| (a.name.as_str(), a.duration))).collect()
    }

    /// Matriz de cada nó (do repouso à pose) num instante de um clipe do próprio arquivo.
    pub fn do_arquivo(&self, a: Option<&GlbAnim>, t: f32) -> Vec<Affine3A> {
        let Some(g) = &self.m.glb else { return vec![Affine3A::IDENTITY; self.m.nos.len()] };
        let volta = self.norma.inverse();
        g.matrizes(a, t).iter().zip(&self.m.nos).map(|(g, n)| self.norma * *g * n.rep.inverse() * volta).collect()
    }
}

trait Orto {
    fn orto(self) -> Mat3;
}
impl Orto for Mat3 {
    /// Tira escala e inclinação residuais.
    fn orto(self) -> Mat3 {
        let x = self.x_axis.normalize_or(Vec3::X);
        let y = (self.y_axis - x * x.dot(self.y_axis)).normalize_or(Vec3::Y);
        Mat3::from_cols(x, y, x.cross(y))
    }
}

impl Esqueleto {
    fn comp(&self, b: Bone) -> f32 {
        (self.fim[b as usize] - self.pos[b as usize]).length()
    }

    /// Fração do passo humano que cabe nesta perna (pé alto encurta a perna útil).
    pub fn passo(&self, perna: f32) -> f32 {
        (self.comp(Bone::ThighL) + self.comp(Bone::ShinL)) / ((THIGH + SHIN) * perna)
    }

    /// Posição de cada osso em cada quadro do clipe, com o chão em y = 0.
    pub fn posar(&self, perna: f32, clip: &Clip, seg: [&Option<Segura>; 2]) -> Vec<Pose> {
        let q = self.passo(perna) * perna;
        clip.frames
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let c = joints(&f.rot, f.root);
                let mut rot = f.rot;
                segurar(&mut rot, &clip.name, seg, false, crate::malha::firmeza(clip, i));
                let mut o = [Osso { a: Vec3::ZERO, b: Vec3::ZERO, r: Quat::IDENTITY }; BONES];
                let sobe = |y: f32| self.tornozelo + (y - ANKLE) * q;
                let hip = Vec3::new(f.root.x * q, sobe(1.0 + f.root.y), f.root.z * q);
                o[0].a = hip;
                // Juntas do tronco e dos braços: a distância é a do modelo, o giro é o do clipe.
                let junto = |o: &[Osso; BONES], rot: &[Quat; BONES], b: Bone, pai: Bone| {
                    let (i, p) = (b as usize, pai as usize);
                    o[p].a + rot[p] * self.al[p] * (self.pos[i] - self.pos[p])
                };
                for (b, p) in [(Bone::Spine, Bone::Hips), (Bone::Chest, Bone::Spine), (Bone::Head, Bone::Chest)] {
                    o[b as usize].a = junto(&o, &rot, b, p);
                }
                for s in 0..2 {
                    let [ua, fa, ma, ar] = ARM[s];
                    for (b, p) in [(ua, Bone::Chest), (fa, ua), (ma, fa), (ar, ma)] {
                        o[b as usize].a = junto(&o, &rot, b, p);
                    }
                    // Perna: o pé vai aonde o movimento manda; o joelho se resolve com as medidas do modelo.
                    let [th, sh, ft] = LEG[s];
                    let h = junto(&o, &rot, th, Bone::Hips);
                    let lado = if s == 0 { 1.0 } else { -1.0 };
                    let largura = self.pos[th as usize].x - lado * HIP_W * q;
                    let alvo = Vec3::new(c.ankle[s].x * q + largura, sobe(c.ankle[s].y), c.ankle[s].z * q);
                    let (l1, l2) = (self.comp(th), self.comp(sh));
                    let d = alvo - h;
                    let dist = d.length().clamp((l1 - l2).abs() + 0.01 * perna, (l1 + l2) * 0.9995);
                    let dir = d.normalize_or(Vec3::NEG_Y);
                    let frente = rot[th as usize] * Vec3::Z;
                    let polo = (frente - dir * frente.dot(dir)).normalize_or(Vec3::Z);
                    let a = (l1 * l1 - l2 * l2 + dist * dist) / (2.0 * dist);
                    let joelho = h + dir * a + polo * (l1 * l1 - a * a).max(0.0).sqrt();
                    let torn = h + dir * dist;
                    for (b, de, ate) in [(th, h, joelho), (sh, joelho, torn)] {
                        let r = &mut rot[b as usize];
                        *r = (Quat::from_rotation_arc((*r * Vec3::NEG_Y).normalize(), (ate - de).normalize_or(Vec3::NEG_Y)) * *r).normalize();
                        o[b as usize].a = de;
                    }
                    o[ft as usize].a = torn;
                }
                for b in Bone::ALL {
                    let i = b as usize;
                    o[i].r = rot[i];
                    o[i].b = o[i].a + rot[i] * self.al[i] * (self.fim[i] - self.pos[i]);
                }
                if let Some((s, seg)) = crate::bracos::de_duas_maos(seg) {
                    if let (Some(j), Some(p)) = (crate::bracos::ajuda(seg, clip, i), seg.outra) {
                        crate::bracos::juntar(&mut o, s, Vec3::from(p) * perna, j);
                    }
                }
                o
            })
            .collect()
    }

    /// Matriz de cada osso, do repouso deste modelo até a pose. A pose pode ser de outro corpo:
    /// então a peça estica só ao longo do osso, para caber no comprimento dele.
    pub fn matrizes(&self, p: &Pose, corpo: Option<&[f32; BONES]>) -> [Affine3A; BONES] {
        std::array::from_fn(|i| {
            let mut m = Mat3::from_quat(p[i].r * self.al[i]);
            if let (Some(c), true) = (corpo, (4..16).contains(&i)) {
                let d = self.fim[i] - self.pos[i];
                let (l, u) = (d.length(), d.normalize_or(Vec3::Y));
                let k = (c[i] / l.max(1e-3)).clamp(0.6, 1.7) - 1.0;
                m *= Mat3::IDENTITY + Mat3::from_cols(u * u.x, u * u.y, u * u.z) * k;
            }
            Affine3A::from_mat3_translation(m, p[i].a - m * self.pos[i])
        })
    }

    pub fn comprimentos(&self) -> [f32; BONES] {
        Bone::ALL.map(|b| self.comp(b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::importar::No;

    /// Esqueleto a partir de "nome>pai" em ordem.
    fn mapa(l: &[&str]) -> [Option<String>; BONES] {
        let nomes: Vec<&str> = l.iter().map(|s| s.split('>').next().unwrap()).collect();
        let nos: Vec<No> = l.iter().map(|s| No { nome: s.split('>').next().unwrap().into(), pai: s.split('>').nth(1).map(|p| nomes.iter().position(|n| *n == p).unwrap_or_else(|| panic!("pai {p}"))), rep: Affine3A::IDENTITY }).collect();
        let m = Modelo3 { objetos: vec![], materiais: vec![], texturas: vec![], juntas: vec![true; nos.len()], nos, glb: None };
        let (o, de) = mapear(&m, &BTreeMap::new()).unwrap().expect("humanoide não reconhecido");
        assert_eq!(de.len(), nomes.len());
        o.map(|i| i.map(|i| nomes[i].to_string()))
    }

    #[test]
    fn reconhece_os_nomes_dos_programas_mais_usados() {
        let esperado = |m: [Option<String>; BONES], l: [&str; 14]| {
            use Bone::*;
            for (b, n) in [Hips, Chest, Head, ArmL, ForearmL, HandL, ArmR, ForearmR, ThighL, ShinL, FootL, ThighR, ShinR, FootR].into_iter().zip(l) {
                assert_eq!(m[b as usize].as_deref(), Some(n), "{b:?}");
            }
        };
        let mix = |s: &str| s.replace("L_", "Left").replace("R_", "Right");
        let mixamo: Vec<String> = ["Hips", "Spine>Hips", "Spine1>Spine", "Spine2>Spine1", "Neck>Spine2", "Head>Neck", "HeadTop_End>Head", "L_Shoulder>Spine2", "L_Arm>L_Shoulder", "L_ForeArm>L_Arm", "L_Hand>L_ForeArm", "L_HandThumb1>L_Hand",
            "R_Shoulder>Spine2", "R_Arm>R_Shoulder", "R_ForeArm>R_Arm", "R_Hand>R_ForeArm", "L_UpLeg>Hips", "L_Leg>L_UpLeg", "L_Foot>L_Leg", "L_ToeBase>L_Foot", "R_UpLeg>Hips", "R_Leg>R_UpLeg", "R_Foot>R_Leg"]
            .iter().map(|s| s.split('>').map(|p| format!("mixamorig:{}", mix(p))).collect::<Vec<_>>().join(">")).collect();
        let r = mapa(&mixamo.iter().map(|s| s.as_str()).collect::<Vec<_>>());
        esperado(r, ["mixamorig:Hips", "mixamorig:Spine2", "mixamorig:Head", "mixamorig:LeftArm", "mixamorig:LeftForeArm", "mixamorig:LeftHand", "mixamorig:RightArm", "mixamorig:RightForeArm", "mixamorig:LeftUpLeg", "mixamorig:LeftLeg", "mixamorig:LeftFoot", "mixamorig:RightUpLeg", "mixamorig:RightLeg", "mixamorig:RightFoot"]);
        // Unreal
        let r = mapa(&["root", "pelvis>root", "spine_01>pelvis", "spine_02>spine_01", "spine_03>spine_02", "neck_01>spine_03", "head>neck_01", "clavicle_l>spine_03", "upperarm_l>clavicle_l", "upperarm_twist_01_l>upperarm_l", "lowerarm_l>upperarm_l", "hand_l>lowerarm_l", "index_01_l>hand_l",
            "clavicle_r>spine_03", "upperarm_r>clavicle_r", "lowerarm_r>upperarm_r", "hand_r>lowerarm_r", "thigh_l>pelvis", "calf_l>thigh_l", "foot_l>calf_l", "ball_l>foot_l", "thigh_r>pelvis", "calf_r>thigh_r", "foot_r>calf_r"]);
        esperado(r, ["pelvis", "spine_03", "head", "upperarm_l", "lowerarm_l", "hand_l", "upperarm_r", "lowerarm_r", "thigh_l", "calf_l", "foot_l", "thigh_r", "calf_r", "foot_r"]);
        // Rigify: quadril e peito não têm nome próprio.
        let r = mapa(&["DEF-spine", "DEF-spine.001>DEF-spine", "DEF-spine.002>DEF-spine.001", "DEF-spine.003>DEF-spine.002", "DEF-neck>DEF-spine.003", "DEF-head>DEF-neck", "DEF-shoulder.L>DEF-spine.003", "DEF-upper_arm.L>DEF-shoulder.L", "DEF-upper_arm.L.001>DEF-upper_arm.L", "DEF-forearm.L>DEF-upper_arm.L.001", "DEF-hand.L>DEF-forearm.L",
            "DEF-shoulder.R>DEF-spine.003", "DEF-upper_arm.R>DEF-shoulder.R", "DEF-forearm.R>DEF-upper_arm.R", "DEF-hand.R>DEF-forearm.R", "DEF-thigh.L>DEF-spine", "DEF-shin.L>DEF-thigh.L", "DEF-foot.L>DEF-shin.L", "DEF-thigh.R>DEF-spine", "DEF-shin.R>DEF-thigh.R", "DEF-foot.R>DEF-shin.R"]);
        esperado(r, ["DEF-spine", "DEF-spine.003", "DEF-head", "DEF-upper_arm.L", "DEF-forearm.L", "DEF-hand.L", "DEF-upper_arm.R", "DEF-forearm.R", "DEF-thigh.L", "DEF-shin.L", "DEF-foot.L", "DEF-thigh.R", "DEF-shin.R", "DEF-foot.R"]);
        // VRM (VRoid)
        let r = mapa(&["J_Bip_C_Hips", "J_Bip_C_Spine>J_Bip_C_Hips", "J_Bip_C_Chest>J_Bip_C_Spine", "J_Bip_C_UpperChest>J_Bip_C_Chest", "J_Bip_C_Neck>J_Bip_C_UpperChest", "J_Bip_C_Head>J_Bip_C_Neck", "J_Bip_L_Shoulder>J_Bip_C_UpperChest", "J_Bip_L_UpperArm>J_Bip_L_Shoulder", "J_Bip_L_LowerArm>J_Bip_L_UpperArm", "J_Bip_L_Hand>J_Bip_L_LowerArm",
            "J_Bip_R_Shoulder>J_Bip_C_UpperChest", "J_Bip_R_UpperArm>J_Bip_R_Shoulder", "J_Bip_R_LowerArm>J_Bip_R_UpperArm", "J_Bip_R_Hand>J_Bip_R_LowerArm", "J_Bip_L_UpperLeg>J_Bip_C_Hips", "J_Bip_L_LowerLeg>J_Bip_L_UpperLeg", "J_Bip_L_Foot>J_Bip_L_LowerLeg", "J_Bip_R_UpperLeg>J_Bip_C_Hips", "J_Bip_R_LowerLeg>J_Bip_R_UpperLeg", "J_Bip_R_Foot>J_Bip_R_LowerLeg"]);
        esperado(r, ["J_Bip_C_Hips", "J_Bip_C_UpperChest", "J_Bip_C_Head", "J_Bip_L_UpperArm", "J_Bip_L_LowerArm", "J_Bip_L_Hand", "J_Bip_R_UpperArm", "J_Bip_R_LowerArm", "J_Bip_L_UpperLeg", "J_Bip_L_LowerLeg", "J_Bip_L_Foot", "J_Bip_R_UpperLeg", "J_Bip_R_LowerLeg", "J_Bip_R_Foot"]);
        // 3ds Max Biped
        let r = mapa(&["Bip01", "Bip01 Pelvis>Bip01", "Bip01 Spine>Bip01 Pelvis", "Bip01 Spine1>Bip01 Spine", "Bip01 Neck>Bip01 Spine1", "Bip01 Head>Bip01 Neck", "Bip01 L Clavicle>Bip01 Spine1", "Bip01 L UpperArm>Bip01 L Clavicle", "Bip01 L Forearm>Bip01 L UpperArm", "Bip01 L Hand>Bip01 L Forearm",
            "Bip01 R Clavicle>Bip01 Spine1", "Bip01 R UpperArm>Bip01 R Clavicle", "Bip01 R Forearm>Bip01 R UpperArm", "Bip01 R Hand>Bip01 R Forearm", "Bip01 L Thigh>Bip01 Pelvis", "Bip01 L Calf>Bip01 L Thigh", "Bip01 L Foot>Bip01 L Calf", "Bip01 L Toe0>Bip01 L Foot", "Bip01 R Thigh>Bip01 Pelvis", "Bip01 R Calf>Bip01 R Thigh", "Bip01 R Foot>Bip01 R Calf"]);
        esperado(r, ["Bip01 Pelvis", "Bip01 Spine1", "Bip01 Head", "Bip01 L UpperArm", "Bip01 L Forearm", "Bip01 L Hand", "Bip01 R UpperArm", "Bip01 R Forearm", "Bip01 L Thigh", "Bip01 L Calf", "Bip01 L Foot", "Bip01 R Thigh", "Bip01 R Calf", "Bip01 R Foot"]);
    }
}
