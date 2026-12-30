//! Acha o rosto num modelo 3D: onde ficam os olhos, o nariz, a boca e o queixo, e de que cor são.
//! Primeiro pelos nomes dos materiais; sem nomes, pelo que se vê de frente: dois borrões iguais, um de
//! cada lado, cercados de pele. Tudo em pixels, em relação à junta da cabeça, com a frente em +Z.

use crate::esqueleto::palavras;
use crate::importar::{Modelo3, Objeto};
use glam::{Mat3, Vec3};
use pf_core::color::{linear_to_srgb, oklab, oklab_to_rgb, oklch, oklch_to_rgb, Rgb};
use serde::{Deserialize, Serialize};

/// O que um pedaço da cabeça é, para quem vai desenhar.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Classe {
    Pele,
    Cabelo,
    Olho,
    Cilio,
    Sobrancelha,
    Boca,
    /// Só em cabeças descritas, que já dizem o que cada pele é.
    Face,
    Orelha,
    /// Chapéu, elmo, fita.
    Enfeite,
}

/// Classe que o nome do material ou do objeto indica. O material fala mais alto.
pub fn classe_do_nome(material: &str, objeto: &str) -> Option<Classe> {
    let um = |n: &str| -> Option<Classe> {
        let p = palavras(n);
        // Com * vale também dentro da palavra ("eyebrow"); sem *, só a palavra inteira ("barba" não é "barbarian").
        let tem = |l: &[&str]| p.iter().any(|w| l.iter().any(|k| k.strip_suffix('*').map_or(w == k, |k| w.contains(k))));
        Some(if tem(&["brow*", "sobrancelha*"]) {
            Classe::Sobrancelha
        } else if tem(&["lash", "eyelash*", "eyeline*", "cilio", "cilios"]) {
            Classe::Cilio
        } else if tem(&["eye", "eyes", "eyeball*", "iris*", "pupil*", "sclera*", "cornea*", "olho", "olhos"]) {
            Classe::Olho
        } else if tem(&["mouth*", "lip", "lips", "teeth", "tooth", "tongue", "boca", "labio", "labios", "dente", "dentes"]) {
            Classe::Boca
        } else if tem(&["hair*", "bangs", "fringe", "ponytail*", "braid*", "cabelo*", "franja", "beard", "barba", "mustache", "moustache", "bigode"]) {
            Classe::Cabelo
        } else if tem(&["skin", "pele"]) {
            Classe::Pele
        } else {
            return None;
        })
    };
    um(material).or_else(|| um(objeto))
}

/// Um traço do rosto: as duas pontas, do lado do nariz para fora, e a altura.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Traco {
    pub dentro: [f32; 3],
    pub fora: [f32; 3],
    pub alto: f32,
    pub baixo: f32,
}
impl Traco {
    pub fn a(&self) -> Vec3 {
        Vec3::from(self.dentro)
    }
    pub fn b(&self) -> Vec3 {
        Vec3::from(self.fora)
    }
    pub fn meio(&self) -> Vec3 {
        (self.a() + self.b()) * 0.5
    }
    pub fn larg(&self) -> f32 {
        (self.fora[0] - self.dentro[0]).abs()
    }
}

/// Medidas do rosto. `olhos[0]` é o esquerdo do personagem (+X, à direita de quem olha).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Marcos {
    /// Meia largura do rosto entre o nariz e a boca, sem as orelhas.
    pub meia: f32,
    /// Plano de simetria.
    pub eixo: f32,
    pub olhos: [Traco; 2],
    /// Centro e meia largura da íris em cada olho. Meia largura 0 = olho de uma cor só.
    pub iris: [([f32; 3], f32); 2],
    pub sobrancelhas: [Option<Traco>; 2],
    pub nariz: [f32; 3],
    pub boca: Option<Traco>,
    pub queixo: [f32; 3],
}
impl Marcos {
    /// Meio do rosto, um pouco para dentro da ponta do nariz: de lado e de três quartos, os olhos ficam atrás dela.
    pub fn meio_do_rosto(&self) -> Vec3 {
        Vec3::from(self.nariz) * Vec3::new(1.0, 1.0, 0.65)
    }
}

/// Cores tiradas do modelo.
#[derive(Clone, Debug, PartialEq)]
pub struct Cores {
    pub pele: Rgb,
    pub cilio: Rgb,
    /// Íris de cima (na sombra da pálpebra), do meio e de baixo. Vazio = olho de uma cor só.
    pub iris: Vec<Rgb>,
    pub branco: Option<Rgb>,
    pub sobrancelha: Option<Rgb>,
    pub boca: Rgb,
}

/// Um objeto do modelo, só com os triângulos que a cabeça move.
pub struct Entrada<'a> {
    pub m: &'a Modelo3,
    pub o: &'a Objeto,
    pub tri: Vec<u32>,
    pub junta: Vec3,
    /// Do corpo (e não chapéu, óculos ou elmo).
    pub corpo: bool,
}

/// Foto de frente sem luz: quem aparece em cada ponto, a que profundidade e de que cor.
struct Foto {
    w: i32,
    h: i32,
    k: f32,
    lo: Vec3,
    z: Vec<f32>,
    cor: Vec<[f32; 3]>,
    classe: Vec<Option<Classe>>,
    iris: Vec<bool>,
}

const NADA: f32 = f32::MIN;

fn cor_em(m: &Modelo3, o: &Objeto, t: usize, w: [f32; 3]) -> Option<[f32; 3]> {
    let mt = &m.materiais[o.mat[t] as usize];
    let v = o.tri[t].map(|i| i as usize);
    if let Some(x) = mt.textura.and_then(|x| m.texturas.get(x)) {
        let uv = o.uv[v[0]] * w[0] + o.uv[v[1]] * w[1] + o.uv[v[2]] * w[2];
        let f = |a: f32, n: usize| if a.is_finite() { ((a.rem_euclid(1.0) * n as f32) as usize).min(n - 1) } else { 0 };
        let p = x.at(f(uv.x, x.w), f(uv.y, x.h));
        if mt.recorte > 0.0 && (p[3] as f32 / 255.0) < mt.recorte {
            return None;
        }
        return Some(std::array::from_fn(|i| pf_core::color::srgb_to_linear(p[i]) * mt.cor[i]));
    }
    Some(std::array::from_fn(|i| mt.cor[i] * (0..3).map(|k| o.cor[v[k]][i] * w[k]).sum::<f32>()))
}

pub fn lab(c: [f32; 3]) -> [f32; 3] {
    oklab(c.map(linear_to_srgb))
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((0.6 * (a[0] - b[0])).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

impl Foto {
    fn nova(es: &[Entrada], k: f32, usa: &dyn Fn(Option<Classe>, bool) -> bool) -> Option<Foto> {
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for e in es.iter().filter(|e| e.corpo) {
            for &t in &e.tri {
                for &i in &e.o.tri[t as usize] {
                    let p = e.o.p[i as usize] - e.junta;
                    lo = lo.min(p);
                    hi = hi.max(p);
                }
            }
        }
        if lo.x >= hi.x {
            return None;
        }
        let (w, h) = (((hi.x - lo.x) * k) as i32 + 3, ((hi.y - lo.y) * k) as i32 + 3);
        if w > 1600 || h > 2400 {
            return None;
        }
        let n = (w * h) as usize;
        let lo = Vec3::new(lo.x - 1.0 / k, lo.y - 1.0 / k, lo.z);
        let mut f = Foto { w, h, k, lo, z: vec![NADA; n], cor: vec![[0.0; 3]; n], classe: vec![None; n], iris: vec![false; n] };
        for e in es {
            for &t in &e.tri {
                let t = t as usize;
                let nome = &e.m.materiais[e.o.mat[t] as usize].nome;
                let c = classe_do_nome(nome, &e.o.nome);
                if !usa(c, e.corpo) {
                    continue;
                }
                let iris = c == Some(Classe::Olho) && palavras(nome).iter().any(|w| w.contains("iris") || w.contains("pupil"));
                let q = e.o.tri[t].map(|i| (e.o.p[i as usize] - e.junta - lo) * k);
                let area = (q[1].x - q[0].x) * (q[2].y - q[0].y) - (q[2].x - q[0].x) * (q[1].y - q[0].y);
                if area.abs() < 1e-7 {
                    continue;
                }
                let faixa = |a: f32, b: f32, c: f32, n: i32| ((a.min(b).min(c).floor() as i32).max(0), (a.max(b).max(c).ceil() as i32).min(n - 1));
                let ((x0, x1), (y0, y1)) = (faixa(q[0].x, q[1].x, q[2].x, w), faixa(q[0].y, q[1].y, q[2].y, h));
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        let w1 = ((px - q[0].x) * (q[2].y - q[0].y) - (q[2].x - q[0].x) * (py - q[0].y)) / area;
                        let w2 = ((q[1].x - q[0].x) * (py - q[0].y) - (px - q[0].x) * (q[1].y - q[0].y)) / area;
                        let w0 = 1.0 - w1 - w2;
                        if w0 < -1e-4 || w1 < -1e-4 || w2 < -1e-4 {
                            continue;
                        }
                        // Linha 0 no alto.
                        let i = ((h - 1 - y) * w + x) as usize;
                        let z = (w0 * q[0].z + w1 * q[1].z + w2 * q[2].z) / k + lo.z;
                        if z > f.z[i] {
                            if let Some(cor) = cor_em(e.m, e.o, t, [w0, w1, w2]) {
                                (f.z[i], f.cor[i], f.classe[i], f.iris[i]) = (z, lab(cor), c, iris);
                            }
                        }
                    }
                }
            }
        }
        Some(f)
    }

    fn x(&self, c: f32) -> f32 {
        c / self.k + self.lo.x
    }
    fn y(&self, l: f32) -> f32 {
        (self.h as f32 - l) / self.k + self.lo.y
    }
    fn col(&self, x: f32) -> i32 {
        ((x - self.lo.x) * self.k) as i32
    }
    fn lin(&self, y: f32) -> i32 {
        (self.h as f32 - (y - self.lo.y) * self.k) as i32
    }
    fn i(&self, c: i32, l: i32) -> Option<usize> {
        (c >= 0 && l >= 0 && c < self.w && l < self.h).then(|| (l * self.w + c) as usize).filter(|&i| self.z[i] > NADA)
    }

    /// Profundidade perto de um ponto: mediana de uma janela, para não cair num buraco.
    fn fundo(&self, x: f32, y: f32, r: f32, vale: &dyn Fn(usize) -> bool) -> Option<f32> {
        let (c, l, n) = (self.col(x), self.lin(y), (r * self.k).ceil() as i32);
        let mut v: Vec<f32> = (-n..=n).flat_map(|b| (-n..=n).map(move |a| (a, b))).filter_map(|(a, b)| self.i(c + a, l + b)).filter(|&i| vale(i)).map(|i| self.z[i]).collect();
        v.sort_by(f32::total_cmp);
        v.get(v.len() / 2).copied()
    }

    /// Manchas de pontos vizinhos que passam no teste.
    fn manchas(&self, vale: &dyn Fn(usize) -> bool) -> Vec<Mancha> {
        let mut visto = vec![false; self.z.len()];
        let mut o = vec![];
        for s in 0..self.z.len() {
            if visto[s] || self.z[s] == NADA || !vale(s) {
                continue;
            }
            visto[s] = true;
            let (mut pilha, mut m) = (vec![s], Mancha { pts: vec![], c: [i32::MAX, i32::MIN], l: [i32::MAX, i32::MIN] });
            while let Some(i) = pilha.pop() {
                let (c, l) = (i as i32 % self.w, i as i32 / self.w);
                m.c = [m.c[0].min(c), m.c[1].max(c)];
                m.l = [m.l[0].min(l), m.l[1].max(l)];
                m.pts.push(i);
                for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if let Some(j) = self.i(c + a, l + b) {
                        if !visto[j] && vale(j) {
                            visto[j] = true;
                            pilha.push(j);
                        }
                    }
                }
            }
            o.push(m);
        }
        o
    }

    fn media(&self, pts: &[usize]) -> [f32; 3] {
        let n = pts.len().max(1) as f32;
        pts.iter().fold([0.0; 3], |a, &i| std::array::from_fn(|k| a[k] + self.cor[i][k] / n))
    }
}

struct Mancha {
    pts: Vec<usize>,
    /// Colunas e linhas, da primeira à última.
    c: [i32; 2],
    l: [i32; 2],
}
impl Mancha {
    fn larg(&self) -> f32 {
        (self.c[1] - self.c[0] + 1) as f32
    }
    fn alt(&self) -> f32 {
        (self.l[1] - self.l[0] + 1) as f32
    }
}

/// Cor mais comum entre os pontos: caixas finas em Lab, e a média da caixa vencedora com as vizinhas.
fn moda(f: &Foto, pts: &[usize]) -> Option<[f32; 3]> {
    let mut h: std::collections::BTreeMap<[i32; 3], Vec<usize>> = Default::default();
    for &i in pts {
        h.entry(f.cor[i].map(|v| (v * 24.0).round() as i32)).or_default().push(i);
    }
    let m = h.values().max_by_key(|v| v.len())?;
    let c = f.media(m);
    let perto: Vec<usize> = pts.iter().copied().filter(|&i| dist(f.cor[i], c) < 0.05).collect();
    Some(f.media(if perto.is_empty() { m } else { &perto }))
}

fn parece_pele(c: [f32; 3]) -> bool {
    let [l, k, h] = oklch(oklab_to_rgb(c));
    l > 0.33 && (0.025..0.17).contains(&k) && (20.0..90.0).contains(&h)
}

/// Procura o rosto. `Err` diz por que não achou, em palavras para o usuário.
pub fn achar(es: &[Entrada]) -> Result<(Marcos, Cores), String> {
    let alt = {
        let l = es.iter().filter(|e| e.corpo).flat_map(|e| e.tri.iter().flat_map(|&t| e.o.tri[t as usize]).map(|i| (e.o.p[i as usize] - e.junta).y)).fold((f32::MAX, f32::MIN), |a, y| (a.0.min(y), a.1.max(y)));
        l.1 - l.0
    };
    if alt <= 0.5 {
        return Err("a cabeça do modelo não tem malha própria".into());
    }
    // Caveira tem órbita, não olho: pintar rosto humano nela seria trocar o personagem.
    let osso = |n: &str| palavras(n).iter().any(|w| ["skeleton", "skull", "esqueleto", "caveira", "undead"].contains(&w.as_str()));
    if es.iter().any(|e| e.corpo && (osso(&e.o.nome) || e.tri.iter().any(|&t| osso(&e.m.materiais[e.o.mat[t as usize] as usize].nome)))) {
        return Err("é uma caveira: a cabeça fica com a conversão comum, sem rosto humano".into());
    }
    let com_nome = es.iter().any(|e| e.corpo && e.tri.iter().any(|&t| classe_do_nome(&e.m.materiais[e.o.mat[t as usize] as usize].nome, &e.o.nome) == Some(Classe::Olho)));
    // Sem cabelo na frente quando dá para saber o que é cabelo pelo nome; chapéu nunca entra.
    let f = Foto::nova(es, 360.0 / alt, &|c, corpo| corpo && c != Some(Classe::Cabelo)).ok_or("não consegui ver a cabeça de frente")?;
    let marca = if com_nome { por_nome(&f) } else { por_cor(&f) }?;
    completar(&f, marca)
}

/// Olhos e, se der, boca e sobrancelhas, ainda em pontos da foto.
struct Marca {
    pele: [f32; 3],
    olhos: [Mancha; 2],
    boca: Option<Mancha>,
    sobr: [Option<Mancha>; 2],
    /// Onde é pele (para medir o contorno).
    e_pele: Vec<bool>,
}

fn juntar(f: &Foto, vale: &dyn Fn(usize) -> bool) -> Option<Mancha> {
    let mut l = f.manchas(vale);
    let maior = l.iter().map(|m| m.pts.len()).max()?;
    // Um olho aberto costuma vir em vários pedaços: branco, íris e brilho.
    l.retain(|m| m.pts.len() * 12 >= maior);
    let mut o = l.pop()?;
    for m in l {
        o.c = [o.c[0].min(m.c[0]), o.c[1].max(m.c[1])];
        o.l = [o.l[0].min(m.l[0]), o.l[1].max(m.l[1])];
        o.pts.extend(m.pts);
    }
    Some(o)
}

fn por_nome(f: &Foto) -> Result<Marca, String> {
    let meio = f.col(0.0);
    let lado = |s: usize, i: usize| ((i as i32 % f.w) >= meio) == (s == 0);
    let olho = |s: usize| juntar(f, &|i| f.classe[i] == Some(Classe::Olho) && lado(s, i));
    let (Some(a), Some(b)) = (olho(0), olho(1)) else { return Err("há material de olho, mas os dois olhos não aparecem de frente".into()) };
    let e_pele: Vec<bool> = (0..f.z.len()).map(|i| f.z[i] > NADA && matches!(f.classe[i], None | Some(Classe::Pele))).collect();
    let pts: Vec<usize> = (0..f.z.len()).filter(|&i| e_pele[i] && (a.l[0]..a.l[1] + a.alt() as i32 * 2).contains(&(i as i32 / f.w)) && (b.c[0]..a.c[1]).contains(&(i as i32 % f.w))).collect();
    let pele = moda(f, &pts).ok_or("não achei a pele em volta dos olhos")?;
    let sobr = |s: usize| juntar(f, &|i| f.classe[i] == Some(Classe::Sobrancelha) && lado(s, i));
    Ok(Marca { pele, sobr: [sobr(0), sobr(1)], boca: juntar(f, &|i| f.classe[i] == Some(Classe::Boca)), olhos: [a, b], e_pele })
}

fn por_cor(f: &Foto) -> Result<Marca, String> {
    // Pele: a cor mais comum do miolo da cabeça, de preferência com cara de pele.
    let meia = f.w as f32 * 0.5;
    let eixo = f.col(0.0) as f32;
    let miolo: Vec<usize> = (0..f.z.len()).filter(|&i| f.z[i] > NADA && ((i as i32 % f.w) as f32 - eixo).abs() < meia * 0.5 && (0.25..0.85).contains(&((i as i32 / f.w) as f32 / f.h as f32))).collect();
    let da_pele: Vec<usize> = miolo.iter().copied().filter(|&i| parece_pele(f.cor[i])).collect();
    let pele = moda(f, if da_pele.len() * 8 > miolo.len() { &da_pele } else { &miolo }).ok_or("a cabeça não tem frente visível")?;
    let e_pele: Vec<bool> = (0..f.z.len()).map(|i| f.z[i] > NADA && dist(f.cor[i], pele) < 0.10).collect();
    let rosto = f.manchas(&|i| e_pele[i]).into_iter().max_by_key(|m| m.pts.len()).ok_or("não achei a pele do rosto")?;
    let (w, h) = (rosto.larg(), rosto.alt());
    // Traços: o que não é pele, cercado de pele por todos os lados.
    let cand: Vec<Mancha> = f
        .manchas(&|i| !e_pele[i])
        .into_iter()
        .filter(|m| {
            let (cw, ch) = (m.larg(), m.alt());
            if cw * ch < w * h * 0.0006 || cw > w * 0.75 || ch > h * 0.6 {
                return false;
            }
            // Anel em volta: quase todo de pele e na mesma profundidade.
            let (mut n, mut p) = (0, 0);
            for c in m.c[0] - 2..=m.c[1] + 2 {
                for l in m.l[0] - 2..=m.l[1] + 2 {
                    if c == m.c[0] - 2 || c == m.c[1] + 2 || l == m.l[0] - 2 || l == m.l[1] + 2 {
                        n += 1;
                        p += f.i(c, l).is_some_and(|i| e_pele[i]) as i32;
                    }
                }
            }
            p * 100 >= n * 62
        })
        .collect();
    let cx = |m: &Mancha| (m.c[0] + m.c[1]) as f32 * 0.5;
    let cy = |m: &Mancha| (m.l[0] + m.l[1]) as f32 * 0.5;
    let mut melhor: Option<(f32, usize, usize)> = None;
    for a in 0..cand.len() {
        for b in 0..cand.len() {
            let (p, q) = (&cand[a], &cand[b]);
            if cx(p) <= cx(q) {
                continue;
            }
            let (ax, bx) = (cx(p) - eixo, eixo - cx(q));
            let r = (p.pts.len() as f32 / q.pts.len() as f32).max(q.pts.len() as f32 / p.pts.len() as f32);
            if ax < w * 0.06 || bx < w * 0.06 || (ax - bx).abs() > w * 0.10 || (cy(p) - cy(q)).abs() > h * 0.07 || r > 2.2 {
                continue;
            }
            // Olho é mais alto que uma sobrancelha e contrasta com a pele.
            let forma = (p.alt() / p.larg()).min(q.alt() / q.larg());
            if forma < 0.28 {
                continue;
            }
            let contraste = dist(f.media(&p.pts), pele).min(dist(f.media(&q.pts), pele));
            let nota = ((p.pts.len() + q.pts.len()) as f32).sqrt() * contraste * forma.min(1.0).sqrt() * (1.0 - (ax - bx).abs() / (w * 0.2));
            if melhor.is_none_or(|m| nota > m.0) {
                melhor = Some((nota, a, b));
            }
        }
    }
    let Some((_, a, b)) = melhor else { return Err("não achei dois olhos cercados de pele na frente da cabeça".into()) };
    let (oy, ob) = ((cy(&cand[a]) + cy(&cand[b])) * 0.5, cand[a].l[1].max(cand[b].l[1]));
    let oh = cand[a].alt().max(cand[b].alt());
    let mut cand: Vec<Option<Mancha>> = cand.into_iter().map(Some).collect();
    let (Some(ma), Some(mb)) = (cand[a].take(), cand[b].take()) else { return Err("olhos repetidos".into()) };
    let mut pega = |vale: &dyn Fn(&Mancha) -> bool| -> Option<Mancha> { let k = (0..cand.len()).filter(|&k| cand[k].as_ref().is_some_and(vale)).max_by_key(|&k| cand[k].as_ref().map_or(0, |m| m.pts.len()))?; cand[k].take() };
    let boca = pega(&|m| (cx(m) - eixo).abs() < w * 0.12 && m.l[0] > ob + (oh * 0.4) as i32 && m.larg() > m.alt() * 0.9);
    let sobr = [0, 1].map(|s| { let x = if s == 0 { cx(&ma) } else { cx(&mb) }; pega(&|m| (cx(m) - x).abs() < w * 0.14 && cy(m) < oy - oh * 0.5 && m.larg() > m.alt() * 1.2) });
    Ok(Marca { pele, olhos: [ma, mb], boca, sobr, e_pele })
}

fn completar(f: &Foto, k: Marca) -> Result<(Marcos, Cores), String> {
    let [oe, od] = &k.olhos;
    let cx = |m: &Mancha| f.x((m.c[0] + m.c[1] + 1) as f32 * 0.5);
    let eixo = (cx(oe) + cx(od)) * 0.5;
    let (yt, yb) = (f.y(oe.l[0].min(od.l[0]) as f32), f.y((oe.l[1].max(od.l[1]) + 1) as f32));
    let ym = (yt + yb) * 0.5;
    let vao = cx(oe) - cx(od);
    let pele = |i: usize| k.e_pele[i];
    let toda = |_: usize| true;
    // Nariz: o ponto mais saliente do meio, entre os olhos e mais um vão abaixo.
    let passo = 0.5 / f.k;
    let linha = |de: f32, ate: f32| { let n = ((de - ate) / passo).max(1.0) as i32; (0..=n).map(move |i| de - i as f32 * passo) };
    let nariz = linha(ym, yb - vao * 0.75)
        .filter_map(|y| f.fundo(eixo, y, 1.5 / f.k, &pele).map(|z| Vec3::new(eixo, y, z)))
        .max_by(|a, b| a.z.total_cmp(&b.z))
        .ok_or("não achei pele no meio do rosto")?;
    // Queixo: desce pelo meio até a superfície fugir para trás (pescoço) ou acabar.
    let mut queixo = nariz;
    let mut antes = f32::MIN;
    for y in linha(nariz.y - vao * 0.25, f.lo.y) {
        let Some(z) = f.fundo(eixo, y, 1.0 / f.k, &toda) else { break };
        if z < nariz.z - vao * 0.62 || z < antes - vao * 0.10 {
            break;
        }
        antes = z;
        queixo = Vec3::new(eixo, y, z);
    }
    if nariz.y - queixo.y < vao * 0.12 {
        return Err("o rosto não tem queixo reconhecível".into());
    }
    // Meia largura na altura das maçãs, do olho ao nariz. O que recua demais já é orelha ou nuca.
    let mut l: Vec<f32> = linha(ym, nariz.y.min(ym - vao * 0.1))
        .filter_map(|y| {
            let r = f.lin(y);
            let borda = |s: i32| { let mut c = f.col(eixo); while f.i(c + s, r).is_some_and(|i| f.z[i] > nariz.z - vao * 1.05) { c += s; } c };
            let (a, b) = (borda(-1), borda(1));
            (b > a).then(|| (b - a + 1) as f32 * 0.5 / f.k)
        })
        .collect();
    l.sort_by(f32::total_cmp);
    let meia = l.get(l.len() / 2).copied().ok_or("não consegui medir a largura do rosto")?;
    let traco = |m: &Mancha, s: usize, vale: &dyn Fn(usize) -> bool| -> Traco {
        let (a, b) = (f.x(m.c[0] as f32), f.x((m.c[1] + 1) as f32));
        let (dentro, fora) = if s == 0 { (a, b) } else { (b, a) };
        let (alto, baixo) = (f.y(m.l[0] as f32), f.y((m.l[1] + 1) as f32));
        let y = (alto + baixo) * 0.5;
        let r = (b - a).max(2.0 / f.k) * 0.12;
        let z = |x: f32| f.fundo(x, y, r, vale).unwrap_or(nariz.z - vao * 0.2);
        Traco { dentro: [dentro, y, z(dentro)], fora: [fora, y, z(fora)], alto, baixo }
    };
    let mut olhos = [traco(oe, 0, &toda), traco(od, 1, &toda)];
    // Os dois olhos têm a mesma altura e o mesmo tamanho: a diferença entre eles é erro de medida.
    let (alto, baixo) = ((olhos[0].alto + olhos[1].alto) * 0.5, (olhos[0].baixo + olhos[1].baixo) * 0.5);
    let media = |g: &dyn Fn(&Traco) -> f32| (g(&olhos[0]) + g(&olhos[1])) * 0.5;
    let (d, e, zd, ze) = (media(&|t| (t.dentro[0] - eixo).abs()), media(&|t| (t.fora[0] - eixo).abs()), media(&|t| t.dentro[2]), media(&|t| t.fora[2]));
    for (s, sg) in [(0, 1.0), (1, -1.0)] {
        olhos[s] = Traco { dentro: [eixo + sg * d, (alto + baixo) * 0.5, zd], fora: [eixo + sg * e, (alto + baixo) * 0.5, ze], alto, baixo };
    }
    // Íris: pelo nome, ou o que é escuro ou colorido dentro do olho; com quase nada de branco, o olho é uma cor só.
    let da_iris = |m: &Mancha| -> Vec<usize> {
        let n: Vec<usize> = m.pts.iter().copied().filter(|&i| f.iris[i]).collect();
        if n.len() * 10 > m.pts.len() { n } else { m.pts.iter().copied().filter(|&i| { let c = f.cor[i]; c[0] < 0.72 || (c[1] * c[1] + c[2] * c[2]).sqrt() > 0.07 }).collect() }
    };
    let ir = [da_iris(oe), da_iris(od)];
    let todos: Vec<usize> = oe.pts.iter().chain(&od.pts).copied().collect();
    let claros: Vec<usize> = todos.iter().copied().filter(|&i| { let c = f.cor[i]; c[0] > 0.78 && (c[1] * c[1] + c[2] * c[2]).sqrt() < 0.06 }).collect();
    let mut juntos: Vec<usize> = ir.iter().flatten().copied().collect();
    let cor = f.media(&juntos);
    let solido = juntos.is_empty() || (cor[0] < 0.36 && (cor[1] * cor[1] + cor[2] * cor[2]).sqrt() < 0.05 && claros.len() * 12 < todos.len());
    let mut iris = [([0.0; 3], 0.0); 2];
    if !solido {
        // Meia largura e afastamento do eixo, iguais dos dois lados.
        let caixa = |v: &[usize]| { let mut c: Vec<i32> = v.iter().map(|&i| i as i32 % f.w).collect(); c.sort(); let q = |a: f32| c[((c.len() - 1) as f32 * a) as usize] as f32; (f.x(q(0.03)), f.x(q(0.97) + 1.0)) };
        let (a, b) = (caixa(if ir[0].is_empty() { &juntos } else { &ir[0] }), caixa(if ir[1].is_empty() { &juntos } else { &ir[1] }));
        let af = ((a.0 + a.1) * 0.5 - eixo + eixo - (b.0 + b.1) * 0.5) * 0.5;
        let r = ((a.1 - a.0) + (b.1 - b.0)) * 0.25;
        for (s, sg) in [(0, 1.0), (1, -1.0)] {
            let x = eixo + sg * af;
            iris[s] = ([x, (alto + baixo) * 0.5, f.fundo(x, (alto + baixo) * 0.5, r * 0.3, &toda).unwrap_or(zd)], r);
        }
    }
    // Cores da íris, de cima para baixo, sem o brilho branco.
    juntos.retain(|&i| f.cor[i][0] < 0.88);
    juntos.sort_by_key(|&i| i as i32 / f.w);
    let terco = |a: usize| { let n = juntos.len(); f.media(&juntos[n * a / 3..(n * (a + 1) / 3).max(n * a / 3 + 1).min(n)]) };
    let cor_iris: Vec<Rgb> = if solido || juntos.len() < 3 { vec![] } else { (0..3).map(|a| oklab_to_rgb(terco(a))).collect() };
    let cil: Vec<usize> = (0..f.z.len()).filter(|&i| f.classe[i] == Some(Classe::Cilio)).collect();
    let cilio = if cil.is_empty() {
        if solido { oklab_to_rgb(f.media(&todos)) } else { oklch_to_rgb(0.20, 0.03, 290.0) }
    } else {
        moda(f, &cil).map_or([24, 20, 32], oklab_to_rgb)
    };
    let boca = k.boca.as_ref().map(|m| {
        // O eixo manda: boca torta na foto é erro de medida.
        let t = traco(m, 0, &toda);
        let r = t.larg() * 0.5;
        Traco { dentro: [eixo - r, t.dentro[1], t.dentro[2]], fora: [eixo + r, t.dentro[1], t.fora[2]], ..t }
    });
    let sobr = [0, 1].map(|s| k.sobr[s].as_ref().map(|m| traco(m, s, &toda)));
    let cores = Cores {
        pele: oklab_to_rgb(k.pele),
        cilio,
        iris: cor_iris,
        branco: (!solido && claros.len() * 25 > todos.len()).then(|| oklab_to_rgb(f.media(&claros))),
        sobrancelha: k.sobr.iter().flatten().next().and_then(|m| moda(f, &m.pts)).map(oklab_to_rgb),
        boca: k.boca.as_ref().and_then(|m| moda(f, &m.pts)).map_or_else(|| { let [l, c, h] = oklch(oklab_to_rgb(k.pele)); oklch_to_rgb(l * 0.62, c * 1.25, h - 14.0) }, oklab_to_rgb),
    };
    Ok((Marcos { meia, eixo, olhos, iris, sobrancelhas: sobr, nariz: nariz.into(), boca, queixo: queixo.into() }, cores))
}

/// Giro da cabeça em relação à câmera: rosto para a direita da tela com `giro` positivo.
pub fn camera(giro: f32, inclina: f32) -> Mat3 {
    Mat3::from_rotation_x(inclina.to_radians()) * Mat3::from_rotation_y(giro.to_radians())
}
