//! Desenho plano que ganha corpo: um contorno visto de frente vira um sólido com fio, quilha ou bojo. É como se
//! descreve o que tem silhueta própria e pouca grossura: lâmina, estrela, folha, coroa. Aqui também ficam os sólidos
//! de faces planas, como a gema.

use crate::malha::giro;
use crate::modelo::{v3, Forma};
use pf_motion::Vec3;
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;
use std::sync::Arc;

type P3 = [f32; 3];

/// Perfil da espessura de uma figura plana.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Vulto {
    /// Almofada: sobe da borda ao meio.
    Fofo(f32),
    /// Duas águas: sobe reto e deixa vinco no meio.
    Vinco(f32),
    /// Chapa de espessura e com a quina arredondada.
    Chapa(f32, f32),
    /// Quilha de pé no meio: a metade esquerda pega a luz e a direita fica na sombra.
    Quilha(f32),
}
impl Vulto {
    /// O mesmo relevo num desenho `k` vezes maior: só a chapa se mede em comprimento.
    pub(crate) fn vezes(self, k: f32) -> Vulto {
        if let Vulto::Chapa(e, b) = self { Vulto::Chapa(e * k, b * k) } else { self }
    }
}

pub(crate) type P2 = [f32; 2];

/// Contorno fechado de uma figura, escrito do jeito mais curto. Contorno dentro de contorno é furo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Contorno {
    /// Pontos ligados por retas.
    Reto(Vec<P2>),
    /// Curva macia pelos pontos.
    Macio(Vec<P2>),
    /// Tira de largura variável em volta de uma linha: [x, y, meia largura].
    Faixa(Vec<P3>),
    /// [x do centro, y do centro, raio x, raio y].
    Roda([f32; 4]),
}
impl Contorno {
    /// O mesmo desenho `k` vezes maior.
    pub(crate) fn vezes(&self, k: f32) -> Contorno {
        match self {
            Contorno::Reto(l) => Contorno::Reto(l.iter().map(|p| p.map(|v| v * k)).collect()),
            Contorno::Macio(l) => Contorno::Macio(l.iter().map(|p| p.map(|v| v * k)).collect()),
            Contorno::Faixa(l) => Contorno::Faixa(l.iter().map(|p| p.map(|v| v * k)).collect()),
            Contorno::Roda(r) => Contorno::Roda(r.map(|v| v * k)),
        }
    }
    /// O outro lado: esquerda vira direita.
    pub(crate) fn espelhar(&mut self) {
        match self {
            Contorno::Reto(l) | Contorno::Macio(l) => l.iter_mut().for_each(|p| p[0] = -p[0]),
            Contorno::Faixa(l) => l.iter_mut().for_each(|p| p[0] = -p[0]),
            Contorno::Roda(r) => r[0] = -r[0],
        }
    }
    pub(crate) fn pontos(&self) -> Vec<P2> {
        match self {
            Contorno::Reto(l) => l.clone(),
            Contorno::Macio(l) => curva(l),
            Contorno::Faixa(l) => tira(&l.iter().map(|p| ([p[0], p[1]], p[2])).collect::<Vec<_>>()),
            Contorno::Roda([cx, cy, rx, ry]) => (0..48).map(|i| { let (s, c) = (i as f32 / 48.0 * TAU).sin_cos(); [cx + c * rx, cy + s * ry] }).collect(),
        }
    }
}
impl From<Vec<P2>> for Contorno {
    fn from(l: Vec<P2>) -> Self {
        Contorno::Reto(l)
    }
}

/// Lâmina curva, pena, folha: (ponto, meia largura).
pub(crate) fn faixa(l: &[(P2, f32)]) -> Contorno {
    Contorno::Faixa(l.iter().map(|p| [p.0[0], p.0[1], p.1]).collect())
}
pub(crate) fn roda(cx: f32, cy: f32, rx: f32, ry: f32) -> Contorno {
    Contorno::Roda([cx, cy, rx, ry])
}
pub(crate) fn macia(l: &[P2]) -> Contorno {
    Contorno::Macio(l.to_vec())
}

fn tira(l: &[(P2, f32)]) -> Vec<P2> {
    // Mais pontos entre os dados, com curva macia.
    let n = l.len();
    let mut c: Vec<(P2, f32)> = vec![];
    for i in 0..n - 1 {
        let [a, b, d, e] = [l[i.saturating_sub(1)], l[i], l[i + 1], l[(i + 2).min(n - 1)]];
        for k in 0..8 {
            let t = k as f32 / 8.0;
            let f = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            c.push(([f(a.0[0], b.0[0], d.0[0], e.0[0]), f(a.0[1], b.0[1], d.0[1], e.0[1])], f(a.1, b.1, d.1, e.1).max(0.0)));
        }
    }
    c.push(l[n - 1]);
    let lado = |s: f32| -> Vec<P2> {
        (0..c.len()).map(|i| {
            let (a, b) = (c[i.saturating_sub(1)].0, c[(i + 1).min(c.len() - 1)].0);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let r = (dx * dx + dy * dy).sqrt().max(1e-6);
            [c[i].0[0] - dy / r * c[i].1 * s, c[i].0[1] + dx / r * c[i].1 * s]
        }).collect()
    };
    lado(1.0).into_iter().chain(lado(-1.0).into_iter().rev()).collect()
}

/// Curva fechada e macia pelos pontos (Catmull-Rom).
fn curva(l: &[P2]) -> Vec<P2> {
    let n = l.len();
    let mut o = vec![];
    for i in 0..n {
        let [a, b, c, d] = [l[(i + n - 1) % n], l[i], l[(i + 1) % n], l[(i + 2) % n]];
        for k in 0..8 {
            let t = k as f32 / 8.0;
            let f = |j: usize| 0.5 * (2.0 * b[j] + (c[j] - a[j]) * t + (2.0 * a[j] - 5.0 * b[j] + 4.0 * c[j] - d[j]) * t * t + (3.0 * b[j] - a[j] - 3.0 * c[j] + d[j]) * t * t * t);
            o.push([f(0), f(1)]);
        }
    }
    o
}

/// Distância à borda, positiva por dentro (par-ímpar: contorno dentro de contorno é furo).
fn dentro(l: &[Vec<P2>], x: f32, y: f32) -> (f32, P2) {
    let (mut d, mut perto, mut par) = (f32::MAX, [x, y], false);
    for c in l {
        for i in 0..c.len() {
            let (a, b) = (c[i], c[(i + 1) % c.len()]);
            if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
                par = !par;
            }
            let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
            let t = (((x - a[0]) * vx + (y - a[1]) * vy) / (vx * vx + vy * vy).max(1e-12)).clamp(0.0, 1.0);
            let q = [a[0] + vx * t, a[1] + vy * t];
            let e = ((x - q[0]).powi(2) + (y - q[1]).powi(2)).sqrt();
            if e < d {
                (d, perto) = (e, q);
            }
        }
    }
    (if par { d } else { -d }, perto)
}

/// Triângulos soltos no referencial do osso, com um tom a mais ou a menos em cada um.
pub(crate) struct Solido {
    pub p: Vec<Vec3>,
    pub n: Vec<Vec3>,
    pub tri: Arc<Vec<[u32; 3]>>,
    pub tom: Arc<Vec<(u8, i8)>>,
}

fn fechar(f: &Forma, p: Vec<Vec3>, n: Vec<Vec3>, tom: Vec<i8>) -> Solido {
    let (q, c) = (giro(f), v3(f.centro));
    Solido {
        tri: Arc::new((0..p.len() as u32 / 3).map(|i| [i * 3, i * 3 + 1, i * 3 + 2]).collect()),
        p: p.into_iter().map(|p| q * p + c).collect(),
        n: n.into_iter().map(|n| q * n).collect(),
        tom: Arc::new(tom.into_iter().map(|t| (0, t)).collect()),
    }
}

/// O sólido de uma forma `figura` ou `facetas`. `None`: é de outro tipo.
pub(crate) fn solido(f: &Forma) -> Option<Solido> {
    match f.tipo.as_str() {
        "figura" => Some(plana(f)),
        "facetas" => Some(facetas(f)),
        _ => None,
    }
}

/// Cantos por onde a forma passa, no referencial do osso, para medir até onde ela vai.
pub(crate) fn cantos(f: &Forma) -> Vec<Vec3> {
    let (q, c) = (giro(f), v3(f.centro));
    let l: Vec<Vec3> = if f.tipo == "figura" { f.contornos.iter().flat_map(|c| c.pontos()).map(|p| Vec3::new(p[0], p[1], 0.0)).collect() } else { f.faces.iter().flat_map(|f| &f.0).map(|&p| v3(p)).collect() };
    l.into_iter().map(|p| q * p + c).collect()
}

fn facetas(f: &Forma) -> Solido {
    let todos: Vec<Vec3> = f.faces.iter().flat_map(|f| f.0.iter().map(|&p| v3(p))).collect();
    let meio = todos.iter().copied().sum::<Vec3>() / todos.len().max(1) as f32;
    let (mut p, mut ns, mut tons) = (vec![], vec![], vec![]);
    for (l, tom) in &f.faces {
        let q: Vec<Vec3> = l.iter().map(|&p| v3(p)).collect();
        let mut n = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(Vec3::Z);
        if n.dot(q[0] - meio) < 0.0 {
            n = -n;
        }
        for i in 1..q.len() - 1 {
            p.extend([q[0], q[i], q[i + 1]]);
            ns.extend([n; 3]);
            tons.push((tom * 100.0) as i8);
        }
    }
    fechar(f, p, ns, tons)
}

/// Duas faces iguais, na frente e atrás do plano do desenho, que se encontram na borda. `chato`: a de trás é plana.
fn plana(f: &Forma) -> Solido {
    let l: Vec<Vec<P2>> = f.contornos.iter().map(|c| c.pontos()).collect();
    let l = &l[..];
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for p in l.iter().flatten() {
        (0..2).for_each(|i| { lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i]); });
    }
    // Grade um pouco mais fina que meio pixel, com um limite para desenhos enormes.
    let passo = 0.45f32.max((hi[0] - lo[0]).max(hi[1] - lo[1]) / 72.0);
    let (nx, ny) = (((hi[0] - lo[0]) / passo).ceil() as usize + 3, ((hi[1] - lo[1]) / passo).ceil() as usize + 3);
    let em = |i: usize, j: usize| [lo[0] + (i as f32 - 1.0) * passo, lo[1] + (j as f32 - 1.0) * passo];
    let d: Vec<(f32, P2)> = (0..nx * ny).map(|k| { let p = em(k % nx, k / nx); dentro(l, p[0], p[1]) }).collect();
    // Altura² no miolo: solução de Poisson (o círculo vira esfera) ou direto da distância.
    let mut h = vec![0.0f32; nx * ny];
    match f.vulto.unwrap_or(Vulto::Fofo(0.8)) {
        Vulto::Fofo(k) => {
            for _ in 0..(nx.max(ny) * 5) {
                for j in 1..ny - 1 {
                    for i in 1..nx - 1 {
                        let c = j * nx + i;
                        if d[c].0 > 0.0 {
                            let v = (h[c - 1] + h[c + 1] + h[c - nx] + h[c + nx]) * 0.25 + passo * passo;
                            h[c] += (v - h[c]) * 1.6;
                        }
                    }
                }
            }
            h.iter_mut().for_each(|v| *v = v.max(0.0).sqrt() * k);
        }
        Vulto::Quilha(k) => h.iter_mut().enumerate().for_each(|(i, v)| *v = if d[i].0 > 0.0 { k * (lo[0].abs().max(hi[0]) - (lo[0] + ((i % nx) as f32 - 1.0) * passo).abs()).max(0.0) } else { 0.0 }),
        Vulto::Vinco(k) => h.iter_mut().zip(&d).for_each(|(v, d)| *v = d.0.max(0.0) * k),
        Vulto::Chapa(e, b) => h.iter_mut().zip(&d).for_each(|(v, d)| { let t = 1.0 - (d.0.max(0.0) / b).min(1.0); *v = e * (1.0 - t * t).max(0.0).sqrt() }),
    }
    let normal = |i: usize, j: usize| {
        let c = j * nx + i;
        let q = |a: usize, b: usize| if d[a].0 > 0.0 && d[b].0 > 0.0 { (h[b] - h[a]) / (2.0 * passo) } else if d[b].0 > 0.0 { (h[b] - h[c]) / passo } else { (h[c] - h[a]) / passo };
        Vec3::new(-q(c - 1, c + 1), -q(c - nx, c + nx), 1.0).normalize()
    };
    let (mut p, mut n) = (vec![], vec![]);
    for j in 0..ny - 1 {
        for i in 0..nx - 1 {
            let k = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let id = k.map(|(a, b)| b * nx + a);
            if id.iter().all(|&c| d[c].0 <= 0.0) {
                continue;
            }
            let mut poli: Vec<(Vec3, Vec3)> = vec![];
            for e in 0..4 {
                let (a, b) = (e, (e + 1) % 4);
                let (da, db) = (d[id[a]].0, d[id[b]].0);
                let (pa, pb) = (em(k[a].0, k[a].1), em(k[b].0, k[b].1));
                if da > 0.0 {
                    poli.push((Vec3::new(pa[0], pa[1], h[id[a]]), normal(k[a].0, k[a].1)));
                }
                if (da > 0.0) != (db > 0.0) {
                    let t = da / (da - db);
                    let q = [pa[0] + (pb[0] - pa[0]) * t, pa[1] + (pb[1] - pa[1]) * t];
                    // Na borda a superfície vira para fora.
                    let (ia, ip) = if da > 0.0 { (id[a], pa) } else { (id[b], pb) };
                    let g = d[ia].1;
                    poli.push((Vec3::new(q[0], q[1], 0.0), Vec3::new(g[0] - ip[0], g[1] - ip[1], 0.35 * d[ia].0.abs()).normalize_or(Vec3::Z)));
                }
            }
            for lado in [1.0f32, -1.0] {
                let reto = f.chato && lado < 0.0;
                for t in 1..poli.len().max(2) - 1 {
                    for q in [poli[0], poli[t], poli[t + 1]] {
                        p.push(Vec3::new(q.0.x, q.0.y, if reto { 0.0 } else { q.0.z * lado }));
                        n.push(if reto { Vec3::NEG_Z } else { Vec3::new(q.1.x, q.1.y, q.1.z * lado) });
                    }
                }
            }
        }
    }
    let tom = vec![0; p.len() / 3];
    fechar(f, p, n, tom)
}
