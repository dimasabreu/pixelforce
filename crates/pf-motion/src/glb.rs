//! Leitor dos clipes de um GLB: só esqueleto e animações (a malha é lida em pf-volume).
use crate::bvh::Globals;
use glam::{Affine3A, Quat, Vec3};
use gltf::animation::util::ReadOutputs;
use pf_core::Res;

#[derive(Clone, Debug)]
struct Node {
    name: String,
    parent: Option<usize>,
    t: Vec3,
    r: Quat,
    s: Vec3,
}

#[derive(Clone, Debug)]
enum Curve {
    T(Vec<Vec3>),
    R(Vec<Quat>),
    S(Vec<Vec3>),
}

impl Curve {
    fn len(&self) -> usize {
        match self {
            Curve::T(v) | Curve::S(v) => v.len(),
            Curve::R(v) => v.len(),
        }
    }

    /// Curva cúbica guarda (tangente, valor, tangente) por tempo: fica só o valor.
    fn sem_tangentes(self, n: usize) -> Curve {
        if n == 0 || self.len() != 3 * n {
            return self;
        }
        fn meio<T: Copy>(v: Vec<T>) -> Vec<T> {
            v.chunks(3).map(|c| c[1]).collect()
        }
        match self {
            Curve::T(v) => Curve::T(meio(v)),
            Curve::S(v) => Curve::S(meio(v)),
            Curve::R(v) => Curve::R(meio(v)),
        }
    }
}

#[derive(Clone, Debug)]
struct Channel {
    node: usize,
    times: Vec<f32>,
    curve: Curve,
}

#[derive(Clone, Debug)]
pub struct GlbAnim {
    pub name: String,
    pub duration: f32,
    ch: Vec<Channel>,
}

pub struct Glb {
    nodes: Vec<Node>,
    /// Pais antes dos filhos.
    order: Vec<usize>,
    pub anims: Vec<GlbAnim>,
}

impl Glb {
    pub fn parse(bytes: &[u8]) -> Res<Glb> {
        let g = gltf::Gltf::from_slice(bytes).map_err(|e| format!("GLB: {e}"))?;
        let blob = g.blob.clone().ok_or("GLB sem bloco binario")?;
        Glb::novo(&g.document, &[blob])
    }

    /// A partir do documento já lido e dos seus blocos de dados.
    pub fn novo(g: &gltf::Document, blocos: &[Vec<u8>]) -> Res<Glb> {
        let mut nodes: Vec<Node> = g
            .nodes()
            .map(|n| {
                let (t, r, s) = n.transform().decomposed();
                Node { name: n.name().unwrap_or("").to_string(), parent: None, t: t.into(), r: Quat::from_array(r).normalize(), s: s.into() }
            })
            .collect();
        for n in g.nodes() {
            for c in n.children() {
                nodes[c.index()].parent = Some(n.index());
            }
        }
        let mut order = vec![];
        let mut st: Vec<usize> = (0..nodes.len()).filter(|&i| nodes[i].parent.is_none()).collect();
        while let Some(i) = st.pop() {
            order.push(i);
            st.extend((0..nodes.len()).filter(|&c| nodes[c].parent == Some(i)));
        }
        let mut anims = vec![];
        for a in g.animations() {
            let mut ch = vec![];
            let mut duration = 0.0f32;
            for c in a.channels() {
                let rd = c.reader(|b| blocos.get(b.index()).map(|v| v.as_slice()));
                let times: Vec<f32> = rd.read_inputs().ok_or("GLB: canal sem tempos")?.collect();
                duration = times.last().copied().unwrap_or(0.0).max(duration);
                let curve = match rd.read_outputs().ok_or("GLB: canal sem valores")? {
                    ReadOutputs::Translations(v) => Curve::T(v.map(Vec3::from).collect()),
                    ReadOutputs::Rotations(v) => Curve::R(v.into_f32().map(|q| Quat::from_array(q).normalize()).collect()),
                    ReadOutputs::Scales(v) => Curve::S(v.map(Vec3::from).collect()),
                    ReadOutputs::MorphTargetWeights(_) => continue,
                };
                let curve = curve.sem_tangentes(times.len());
                let n = curve.len();
                if n != times.len() || n == 0 {
                    return Err(format!("GLB: interpolacao nao suportada em {}", a.name().unwrap_or("?")));
                }
                ch.push(Channel { node: c.target().node().index(), times, curve });
            }
            anims.push(GlbAnim { name: a.name().unwrap_or("").to_string(), duration, ch });
        }
        Ok(Glb { nodes, order, anims })
    }

    pub fn joint(&self, name: &str) -> Res<usize> {
        self.nodes.iter().position(|n| n.name == name).ok_or_else(|| format!("GLB sem a junta {name}"))
    }

    pub fn anim(&self, name: &str) -> Res<&GlbAnim> {
        self.anims.iter().find(|a| a.name == name).ok_or_else(|| format!("GLB sem o clipe {name}"))
    }

    /// Nome e pai de cada nó.
    pub fn nos(&self) -> impl Iterator<Item = (&str, Option<usize>)> {
        self.nodes.iter().map(|n| (n.name.as_str(), n.parent))
    }

    /// Nós com os pais antes dos filhos.
    pub fn ordem(&self) -> &[usize] {
        &self.order
    }

    /// Transformação local de cada nó no instante `t`, ou em repouso.
    fn locais(&self, a: Option<&GlbAnim>, t: f32) -> Vec<(Vec3, Quat, Vec3)> {
        let mut loc: Vec<(Vec3, Quat, Vec3)> = self.nodes.iter().map(|n| (n.t, n.r, n.s)).collect();
        for c in a.iter().flat_map(|a| &a.ch) {
            let (i, j, k) = span(&c.times, t);
            let l = &mut loc[c.node];
            match &c.curve {
                Curve::T(v) => l.0 = v[i].lerp(v[j], k),
                Curve::R(v) => l.1 = v[i].slerp(v[j], k),
                Curve::S(v) => l.2 = v[i].lerp(v[j], k),
            }
        }
        loc
    }

    /// Matriz de cada nó em relação ao pai, com escala.
    pub fn matrizes_locais(&self, a: Option<&GlbAnim>, t: f32) -> Vec<Affine3A> {
        self.locais(a, t).into_iter().map(|(t, r, s)| Affine3A::from_scale_rotation_translation(s, r, t)).collect()
    }

    /// Matriz global de cada nó, com escala.
    pub fn matrizes(&self, a: Option<&GlbAnim>, t: f32) -> Vec<Affine3A> {
        let mut g = self.matrizes_locais(a, t);
        for &i in &self.order {
            if let Some(p) = self.nodes[i].parent {
                g[i] = g[p] * g[i];
            }
        }
        g
    }

    /// Pose global no instante `t` (segundos).
    pub fn globals(&self, a: &GlbAnim, t: f32) -> Globals {
        let loc = self.locais(Some(a), t);
        let n = self.nodes.len();
        let mut g = Globals { pos: vec![Vec3::ZERO; n], rot: vec![Quat::IDENTITY; n] };
        let mut sc = vec![Vec3::ONE; n];
        for &i in &self.order {
            let (t, r, s) = loc[i];
            match self.nodes[i].parent {
                Some(p) => {
                    g.pos[i] = g.pos[p] + g.rot[p] * (sc[p] * t);
                    g.rot[i] = (g.rot[p] * r).normalize();
                    sc[i] = sc[p] * s;
                }
                None => (g.pos[i], g.rot[i], sc[i]) = (t, r, s),
            }
        }
        g
    }
}

/// Intervalo que contém `t` e a fração dentro dele.
fn span(ts: &[f32], t: f32) -> (usize, usize, f32) {
    let j = ts.partition_point(|&x| x <= t);
    if j == 0 {
        return (0, 0, 0.0);
    }
    if j >= ts.len() {
        return (ts.len() - 1, ts.len() - 1, 0.0);
    }
    let (a, b) = (ts[j - 1], ts[j]);
    (j - 1, j, if b > a { (t - a) / (b - a) } else { 0.0 })
}
