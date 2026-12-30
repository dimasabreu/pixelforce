//! Lê modelos 3D (.glb, .gltf, .obj): malha, cores, texturas e esqueleto. Tudo fica na pose
//! de repouso, a pose em que a malha foi presa ao esqueleto.

use glam::{Affine3A, Mat4, Vec2, Vec3};
use pf_core::{io, Res, Rgba};
use pf_motion::glb::Glb;
use std::collections::HashMap;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct Material3 {
    pub nome: String,
    /// Cor base em luz linear; multiplica a textura.
    pub cor: [f32; 3],
    pub metal: f32,
    pub textura: Option<usize>,
    /// Abaixo desta opacidade o texel não existe.
    pub recorte: f32,
}

/// Uma peça da malha, com os nós que a movem em cada vértice.
#[derive(Clone, Debug, Default)]
pub struct Objeto {
    pub nome: String,
    pub p: Vec<Vec3>,
    pub n: Vec<Vec3>,
    /// Vazio se o objeto não tem coordenadas de textura.
    pub uv: Vec<Vec2>,
    /// Cor por vértice em luz linear; vazio se não há.
    pub cor: Vec<[f32; 3]>,
    pub tri: Vec<[u32; 3]>,
    /// Material de cada triângulo.
    pub mat: Vec<u16>,
    pub j: Vec<[u16; 4]>,
    pub w: Vec<[f32; 4]>,
    /// Nó que carrega o objeto inteiro, quando ele não se deforma.
    pub rigido: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct No {
    pub nome: String,
    pub pai: Option<usize>,
    /// Posição global em repouso.
    pub rep: Affine3A,
}

#[derive(Default)]
pub struct Modelo3 {
    pub objetos: Vec<Objeto>,
    pub materiais: Vec<Material3>,
    pub texturas: Vec<Rgba>,
    pub nos: Vec<No>,
    /// Nós usados por algum esqueleto.
    pub juntas: Vec<bool>,
    /// Curvas de animação do próprio arquivo.
    pub glb: Option<Glb>,
}

impl Modelo3 {
    /// Nós com os pais antes dos filhos.
    pub fn ordem(&self) -> Vec<usize> {
        let mut v: Vec<usize> = (0..self.nos.len()).filter(|&i| self.nos[i].pai.is_none()).collect();
        let mut k = 0;
        while k < v.len() {
            let p = v[k];
            v.extend((0..self.nos.len()).filter(|&i| self.nos[i].pai == Some(p)));
            k += 1;
        }
        v
    }
}

pub fn abrir(p: &Path) -> Res<Modelo3> {
    let e = |m: String| format!("{}: {m}", p.display());
    let b = std::fs::read(p).map_err(|x| e(x.to_string()))?;
    let dir = p.parent().unwrap_or(Path::new(""));
    let m = match p.extension().and_then(|x| x.to_str()).unwrap_or("").to_lowercase().as_str() {
        "glb" | "gltf" | "vrm" => gltf(&b, dir),
        "obj" => obj(&String::from_utf8_lossy(&b), dir),
        "fbx" | "blend" | "dae" | "stl" => Err("formato não lido; abra no Blender e exporte como .glb (File > Export > glTF 2.0)".into()),
        x => Err(format!("'.{x}' não é modelo 3D conhecido; use .glb, .gltf ou .obj")),
    }
    .map_err(e)?;
    if m.objetos.iter().all(|o| o.tri.is_empty()) {
        return Err(e("nenhum triângulo no arquivo".into()));
    }
    Ok(m)
}

fn base64(s: &str) -> Res<Vec<u8>> {
    let (mut o, mut ac, mut n) = (Vec::with_capacity(s.len() * 3 / 4), 0u32, 0);
    for c in s.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=') {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return Err("base64 inválido".into()),
        };
        ac = ac << 6 | v as u32;
        n += 6;
        if n >= 8 {
            n -= 8;
            o.push((ac >> n) as u8);
        }
    }
    Ok(o)
}

fn ler_uri(u: &str, dir: &Path) -> Res<Vec<u8>> {
    if let Some(d) = u.strip_prefix("data:") {
        return base64(d.split_once(";base64,").ok_or("dados embutidos sem base64")?.1);
    }
    if u.contains("://") || Path::new(u).is_absolute() {
        return Err(format!("'{u}': só leio arquivos ao lado do modelo"));
    }
    // Nome com espaço vem como %20.
    let (b, mut nome, mut i) = (u.as_bytes(), vec![], 0);
    while i < b.len() {
        match (b[i], u.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())) {
            (b'%', Some(v)) => {
                nome.push(v);
                i += 3;
            }
            (c, _) => {
                nome.push(c);
                i += 1;
            }
        }
    }
    let f = dir.join(String::from_utf8_lossy(&nome).to_string());
    std::fs::read(&f).map_err(|e| format!("{}: {e}", f.display()))
}

/// Escala e giro em múltiplos de 90° mais próximos de `m`.
fn eixos(m: Affine3A) -> Affine3A {
    let e = m.matrix3.determinant().abs().cbrt();
    if !(1e-9..1e9).contains(&e) {
        return Affine3A::IDENTITY;
    }
    let c = [m.matrix3.x_axis, m.matrix3.y_axis, m.matrix3.z_axis].map(|v| Vec3::from(v) / e);
    let r = alinhar(c[0], c[1]);
    Affine3A::from_mat3(glam::Mat3::from_quat(r) * e)
}

/// Giro em múltiplos de 90° que leva os eixos X e Y para perto de `x` e `y`.
pub fn alinhar(x: Vec3, y: Vec3) -> glam::Quat {
    let maior = |v: Vec3, fora: Option<usize>| -> (usize, Vec3) {
        let i = (0..3).filter(|&i| Some(i) != fora).max_by(|&a, &b| v[a].abs().total_cmp(&v[b].abs())).unwrap_or(0);
        let mut o = Vec3::ZERO;
        o[i] = if v[i] < 0.0 { -1.0 } else { 1.0 };
        (i, o)
    };
    let (i, a) = maior(x, None);
    let (_, b) = maior(y, Some(i));
    glam::Quat::from_mat3(&glam::Mat3::from_cols(a, b, a.cross(b)))
}

/// Quanto o material é metal. O padrão do glTF é 1, então 1 sem mais nada não quer dizer metal.
fn metal(nome: &str, m: f32, aspero: f32, por_textura: bool) -> f32 {
    let n = nome.to_lowercase();
    let diz = ["metal", "steel", "iron", "gold", "silver", "chrome", "bronze", "aco", "aço", "ferro", "ouro", "prata"].iter().any(|k| n.contains(k));
    if m < 1.0 && !por_textura {
        m
    } else if diz || (aspero < 1.0 && !por_textura) {
        0.8
    } else {
        0.0
    }
}

fn gltf(bytes: &[u8], dir: &Path) -> Res<Modelo3> {
    let g = gltf::Gltf::from_slice(bytes).map_err(|e| format!("{e} (se o arquivo usa compressão Draco ou Meshopt, exporte sem ela)"))?;
    let blocos: Vec<Vec<u8>> = g
        .buffers()
        .map(|b| match b.source() {
            gltf::buffer::Source::Bin => g.blob.clone().ok_or_else(|| "bloco binário ausente".to_string()),
            gltf::buffer::Source::Uri(u) => ler_uri(u, dir),
        })
        .collect::<Res<_>>()?;
    let glb = Glb::novo(&g.document, &blocos)?;
    let dado = |b: gltf::Buffer| blocos.get(b.index()).map(|v| v.as_slice());
    let texturas = g
        .images()
        .map(|i| match i.source() {
            gltf::image::Source::View { view, .. } => {
                let b = blocos.get(view.buffer().index()).and_then(|b| b.get(view.offset()..view.offset() + view.length())).ok_or("textura fora do arquivo")?;
                io::decodificar(b)
            }
            gltf::image::Source::Uri { uri, .. } => io::decodificar(&ler_uri(uri, dir)?),
        })
        .collect::<Res<Vec<_>>>()?;
    let mut materiais: Vec<Material3> = g
        .materials()
        .map(|m| {
            let p = m.pbr_metallic_roughness();
            let c = p.base_color_factor();
            let tex = p.base_color_texture().map(|t| t.texture().source().index());
            let brilho = m.emissive_factor();
            // Sem cor nem textura, mas com brilho próprio: a cor visível é a do brilho.
            let vale = tex.is_none() && brilho.iter().any(|&v| v > 0.05);
            Material3 {
                nome: m.name().unwrap_or("").into(),
                cor: if vale { brilho } else { [c[0], c[1], c[2]] },
                metal: metal(m.name().unwrap_or(""), p.metallic_factor(), p.roughness_factor(), p.metallic_roughness_texture().is_some()),
                textura: tex,
                recorte: match m.alpha_mode() {
                    gltf::material::AlphaMode::Opaque => 0.0,
                    _ => m.alpha_cutoff().unwrap_or(0.5),
                },
            }
        })
        .collect();
    let padrao = materiais.len() as u16;
    materiais.push(Material3 { nome: "sem material".into(), cor: [0.6; 3], metal: 0.0, textura: None, recorte: 0.0 });

    // Pose de repouso: onde o esqueleto estava quando a malha foi presa a ele.
    let n = g.nodes().count();
    let repouso = glb.matrizes(None, 0.0);
    let mut rep: Vec<Option<Affine3A>> = vec![None; n];
    let mut juntas = vec![false; n];
    let mut peles: Vec<Vec<(usize, Affine3A)>> = vec![];
    for s in g.skins() {
        let l: Vec<usize> = s.joints().map(|j| j.index()).collect();
        let inv: Vec<Affine3A> = match s.reader(dado).read_inverse_bind_matrices() {
            Some(m) => m.map(|m| Affine3A::from_mat4(Mat4::from_cols_array_2d(&m))).collect(),
            None => l.iter().map(|&j| repouso[j].inverse()).collect(),
        };
        if inv.len() < l.len() || l.is_empty() {
            return Err("esqueleto incompleto".into());
        }
        // Escala e eixos da armação (Mixamo sai em centímetros, por exemplo).
        let x = eixos(repouso[l[0]] * inv[0]);
        for (&j, &m) in l.iter().zip(&inv) {
            juntas[j] = true;
            rep[j].get_or_insert(x * m.inverse());
        }
        peles.push(l.into_iter().zip(inv).collect());
    }
    let locais = glb.matrizes_locais(None, 0.0);
    let pais: Vec<Option<usize>> = glb.nos().map(|n| n.1).collect();
    for &i in glb.ordem() {
        if rep[i].is_none() {
            rep[i] = Some(match pais[i] {
                Some(p) => rep[p].unwrap_or(Affine3A::IDENTITY) * locais[i],
                None => locais[i],
            });
        }
    }
    let rep: Vec<Affine3A> = rep.into_iter().map(|m| m.unwrap_or(Affine3A::IDENTITY)).collect();

    let mut objetos = vec![];
    for no in g.nodes() {
        let Some(malha) = no.mesh() else { continue };
        let pele = no.skin().map(|s| &peles[s.index()]);
        let mut o = Objeto { nome: no.name().or(malha.name()).unwrap_or("objeto").into(), rigido: pele.is_none().then_some(no.index()), ..Default::default() };
        for prim in malha.primitives().filter(|p| p.mode() == gltf::mesh::Mode::Triangles) {
            let rd = prim.reader(dado);
            let base = o.p.len() as u32;
            let pos: Vec<Vec3> = rd.read_positions().ok_or("malha sem posições")?.map(Vec3::from).collect();
            let nv = pos.len();
            let tri: Vec<u32> = rd.read_indices().map_or_else(|| (0..nv as u32).collect(), |i| i.into_u32().collect());
            if tri.iter().any(|&i| i as usize >= nv) {
                return Err(format!("{}: índice fora da malha", o.nome));
            }
            let nor: Option<Vec<Vec3>> = rd.read_normals().map(|v| v.map(Vec3::from).collect());
            let set = prim.material().pbr_metallic_roughness().base_color_texture().map_or(0, |t| t.tex_coord());
            let uv: Option<Vec<Vec2>> = rd.read_tex_coords(set).map(|v| v.into_f32().map(Vec2::from).collect());
            let cor: Option<Vec<[f32; 3]>> = rd.read_colors(0).map(|v| v.into_rgb_f32().collect());
            let (jj, ww) = match (pele, rd.read_joints(0), rd.read_weights(0)) {
                (Some(l), Some(j), Some(w)) => {
                    let j: Vec<[u16; 4]> = j.into_u16().map(|v| v.map(|k| l.get(k as usize).map_or(l[0].0, |x| x.0) as u16)).collect();
                    let w: Vec<[f32; 4]> = w.into_f32().map(|v| { let s: f32 = v.iter().sum(); if s > 1e-6 { v.map(|x| x / s) } else { [1.0, 0.0, 0.0, 0.0] } }).collect();
                    (j, w)
                }
                _ => (vec![[no.index() as u16, 0, 0, 0]; nv], vec![[1.0, 0.0, 0.0, 0.0]; nv]),
            };
            // Para a pose de repouso comum a todos os esqueletos do arquivo.
            let inv: HashMap<usize, Affine3A> = pele.map(|l| l.iter().map(|&(j, m)| (j, rep[j] * m)).collect()).unwrap_or_default();
            let leva = |i: usize, v: Vec3, ponto: bool| -> Vec3 {
                if pele.is_none() {
                    return if ponto { rep[no.index()].transform_point3(v) } else { rep[no.index()].transform_vector3(v) };
                }
                (0..4).filter(|&k| ww[i][k] > 0.0).map(|k| { let m = &inv[&(jj[i][k] as usize)]; ww[i][k] * if ponto { m.transform_point3(v) } else { m.transform_vector3(v) } }).sum()
            };
            let mat = prim.material().index().map_or(padrao, |i| i as u16);
            let p2: Vec<Vec3> = (0..nv).map(|i| leva(i, pos[i], true)).collect();
            let tris: Vec<[u32; 3]> = tri.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
            let vazio_uv = !o.uv.is_empty() || o.p.is_empty();
            match nor {
                Some(nor) if nor.len() == nv => {
                    o.n.extend((0..nv).map(|i| leva(i, nor[i], false).normalize_or(Vec3::Y)));
                    o.p.extend(p2);
                    o.uv.extend(uv.unwrap_or_else(|| vec![Vec2::ZERO; if vazio_uv { nv } else { 0 }]));
                    o.cor.extend(cor.unwrap_or_else(|| vec![[1.0; 3]; nv]));
                    o.j.extend(jj);
                    o.w.extend(ww);
                    o.tri.extend(tris.iter().map(|t| t.map(|i| i + base)));
                }
                _ => {
                    // Sem normais: calcula, mantendo as quinas vivas.
                    let nn = normais(&p2, &tris);
                    for (k, t) in tris.iter().enumerate() {
                        for (c, &i) in t.iter().enumerate() {
                            let i = i as usize;
                            o.p.push(p2[i]);
                            o.n.push(nn[k][c]);
                            o.uv.push(uv.as_ref().map_or(Vec2::ZERO, |u| u[i]));
                            o.cor.push(cor.as_ref().map_or([1.0; 3], |u| u[i]));
                            o.j.push(jj[i]);
                            o.w.push(ww[i]);
                        }
                        o.tri.push([0, 1, 2].map(|c| base + (k * 3 + c) as u32));
                    }
                }
            }
            o.uv.resize(o.p.len(), Vec2::ZERO);
            o.mat.resize(o.tri.len(), mat);
        }
        if !o.tri.is_empty() {
            objetos.push(o);
        }
    }
    let nos = glb.nos().zip(rep).map(|((nome, pai), rep)| No { nome: nome.into(), pai, rep }).collect();
    Ok(Modelo3 { objetos, materiais, texturas, nos, juntas, glb: Some(glb) })
}

/// Normal de cada canto de cada triângulo: média das faces que se encontram ali em menos de 50°.
fn normais(p: &[Vec3], tri: &[[u32; 3]]) -> Vec<[Vec3; 3]> {
    let tam = p.iter().fold(0.0f32, |a, v| a.max(v.abs().max_element())).max(1e-9);
    let chave = |v: Vec3| (v / tam * 1e5).round().to_array().map(|x| x as i32);
    let face: Vec<Vec3> = tri.iter().map(|t| { let [a, b, c] = t.map(|i| p[i as usize]); (b - a).cross(c - a) }).collect();
    let mut em: HashMap<[i32; 3], Vec<usize>> = HashMap::new();
    for (k, t) in tri.iter().enumerate() {
        for &i in t {
            em.entry(chave(p[i as usize])).or_default().push(k);
        }
    }
    tri.iter()
        .enumerate()
        .map(|(k, t)| {
            let f = face[k].normalize_or(Vec3::Y);
            t.map(|i| em[&chave(p[i as usize])].iter().map(|&q| face[q]).filter(|q| q.normalize_or_zero().dot(f) > 0.64).sum::<Vec3>().normalize_or(f))
        })
        .collect()
}

fn obj(t: &str, dir: &Path) -> Res<Modelo3> {
    let (mut v, mut vc, mut vt, mut vn): (Vec<Vec3>, Vec<[f32; 3]>, Vec<Vec2>, Vec<Vec3>) = (vec![], vec![], vec![], vec![]);
    let mut materiais = vec![Material3 { nome: "sem material".into(), cor: [0.6; 3], metal: 0.0, textura: None, recorte: 0.0 }];
    let mut texturas = vec![];
    struct Cru {
        nome: String,
        tri: Vec<[[i64; 3]; 3]>,
        mat: Vec<u16>,
    }
    let mut crus: Vec<Cru> = vec![Cru { nome: "objeto".into(), tri: vec![], mat: vec![] }];
    let mut mat = 0u16;
    for (k, l) in t.lines().enumerate() {
        let mut it = l.split_whitespace();
        let Some(op) = it.next() else { continue };
        let resto = l.trim_start()[op.len()..].trim();
        let nums = || -> Vec<f32> { resto.split_whitespace().filter_map(|x| x.parse().ok()).collect() };
        let falta = || format!("linha {}: '{op}' incompleta", k + 1);
        match op {
            "v" => {
                let n = nums();
                v.push(Vec3::from_slice(n.get(..3).ok_or_else(falta)?));
                vc.push(n.get(3..6).map_or([1.0; 3], |c| [c[0], c[1], c[2]]));
            }
            // No OBJ, v cresce para cima; na textura, para baixo.
            "vt" => vt.push({ let n = nums(); Vec2::new(*n.first().ok_or_else(falta)?, 1.0 - n.get(1).copied().unwrap_or(0.0)) }),
            "vn" => vn.push(Vec3::from_slice(nums().get(..3).ok_or_else(falta)?)),
            "o" | "g" if !resto.is_empty() => crus.push(Cru { nome: resto.into(), tri: vec![], mat: vec![] }),
            "mtllib" => mtl(resto, dir, &mut materiais, &mut texturas)?,
            "usemtl" => {
                mat = match materiais.iter().position(|m| m.nome == resto) {
                    Some(i) => i as u16,
                    None => {
                        materiais.push(Material3 { nome: resto.into(), ..materiais[0].clone() });
                        materiais.len() as u16 - 1
                    }
                }
            }
            "f" => {
                let c: Vec<[i64; 3]> = it
                    .map(|x| {
                        let mut a = [0i64; 3];
                        for (k, (q, n)) in x.split('/').zip([v.len(), vt.len(), vn.len()]).enumerate() {
                            // Índice negativo conta do fim.
                            a[k] = q.parse::<i64>().map(|i| if i < 0 { n as i64 + 1 + i } else { i }).unwrap_or(0);
                        }
                        a
                    })
                    .collect();
                let u = crus.last_mut().ok_or("sem objeto")?;
                for i in 1..c.len().saturating_sub(1) {
                    u.tri.push([c[0], c[i], c[i + 1]]);
                    u.mat.push(mat);
                }
            }
            _ => {}
        }
    }
    let mut objetos = vec![];
    for c in crus.into_iter().filter(|c| !c.tri.is_empty()) {
        let mut o = Objeto { nome: c.nome, mat: c.mat, rigido: Some(0), ..Default::default() };
        let pega = |i: i64, n: usize| if i >= 1 && i as usize <= n { Some(i as usize - 1) } else { None };
        let mut cantos = vec![];
        for t in &c.tri {
            for q in t {
                let i = pega(q[0], v.len()).ok_or_else(|| format!("{}: face usa vértice {} que não existe", o.nome, q[0]))?;
                o.p.push(v[i]);
                o.cor.push(vc[i]);
                o.uv.push(pega(q[1], vt.len()).map_or(Vec2::ZERO, |i| vt[i]));
                cantos.push(pega(q[2], vn.len()));
            }
            let b = o.p.len() as u32 - 3;
            o.tri.push([b, b + 1, b + 2]);
        }
        let calc = normais(&o.p, &o.tri);
        o.n = cantos.iter().enumerate().map(|(i, c)| c.map_or(calc[i / 3][i % 3], |c| vn[c]).normalize_or(Vec3::Y)).collect();
        o.j = vec![[0; 4]; o.p.len()];
        o.w = vec![[1.0, 0.0, 0.0, 0.0]; o.p.len()];
        objetos.push(o);
    }
    Ok(Modelo3 { objetos, materiais, texturas, nos: vec![No { nome: "objeto".into(), pai: None, rep: Affine3A::IDENTITY }], juntas: vec![false], glb: None })
}

fn mtl(nome: &str, dir: &Path, m: &mut Vec<Material3>, tex: &mut Vec<Rgba>) -> Res<()> {
    // Sem o .mtl o modelo ainda serve, só perde as cores.
    let Ok(t) = std::fs::read(dir.join(nome)) else { return Ok(()) };
    for l in String::from_utf8_lossy(&t).lines() {
        let l = l.trim();
        let (op, r) = l.split_once(char::is_whitespace).unwrap_or((l, ""));
        let r = r.trim();
        let n: Vec<f32> = r.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        if op == "newmtl" {
            m.push(Material3 { nome: r.into(), cor: [0.6; 3], metal: 0.0, textura: None, recorte: 0.0 });
            continue;
        }
        let Some(u) = m.last_mut().filter(|_| !r.is_empty()) else { continue };
        match op {
            "Kd" if n.len() >= 3 && u.textura.is_none() => u.cor = [n[0], n[1], n[2]],
            "Pm" if !n.is_empty() => u.metal = n[0],
            "map_Kd" => {
                // Opções como "-s 1 1 1" vêm antes; o nome é o fim da linha.
                let arq = if r.starts_with('-') { r.rsplit(char::is_whitespace).next().unwrap_or(r) } else { r };
                tex.push(io::decodificar(&ler_uri(&arq.replace('\\', "/"), dir)?)?);
                u.textura = Some(tex.len() - 1);
                // Com textura, Kd costuma vir 0,8 ou 0 e só apagaria a imagem.
                u.cor = [1.0; 3];
            }
            _ => {}
        }
    }
    Ok(())
}
