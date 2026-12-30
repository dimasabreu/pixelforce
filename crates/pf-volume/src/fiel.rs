//! O sprite contra o modelo de onde ele veio. O modelo é desenhado de novo, sem luz, com a cor de cada
//! ponto lida direto da textura do arquivo, na mesma pose e na mesma câmera. O que se compara é a cor do
//! material que o sprite usou em cada pixel e se o pixel existe. Nada aqui passa pelo agrupamento de
//! cores: é ele que está sendo conferido.
//!
//! Não julga: a cabeça redesenhada, armas e peças descritas em texto, rastro, brilho e sombra no chão.

use crate::malha::Grade;
use crate::pintar::{varrer, Tela, VAZIO};
use crate::tinta::{self, Tinta};
use glam::{Mat3, Vec2, Vec3};
use pf_core::color::{hex, linear_to_srgb, oklab, srgb_to_linear, Rgb};
use pf_core::{Rgba, Sprite, N4};
use std::collections::BTreeMap;

const SS: usize = 4;
/// Diferença em que um tecido se vê como de outra cor, na medida de `erro`. É menor que a que o agrupamento
/// aceita juntar por engano: a régua não pode ter a folga do que ela mede.
const OUTRA_COR: f32 = 0.05;
/// Fração do corpo a partir da qual uma cor trocada reprova. Abaixo, é detalhe que a paleta curta não guarda.
const PARTE_MINIMA: f32 = 0.03;
/// Fração do contorno do modelo que pode faltar ou sobrar.
const CONTORNO: f32 = 0.06;

/// Quanto a cor `a` do modelo se afasta do material `b`. Matiz e saturação contam inteiros; claridade, só
/// além do que os tons da rampa alcançam.
fn erro(a: [f32; 3], b: [f32; 3]) -> f32 {
    let l = ((a[0] - b[0]).abs() - 0.22).max(0.0);
    tinta::dist([l, a[1], a[2]], [0.0, b[1], b[2]])
}

/// Como o arquivo pinta uma parte da malha.
pub struct Crua {
    pub textura: Option<usize>,
    pub cor: [f32; 3],
    pub recorte: f32,
    pub uv: Vec<Vec2>,
    /// Cor por vértice, em luz linear; vazia se não há.
    pub vertice: Vec<[f32; 3]>,
}

/// Uma malha do quadro. `crua` ausente: tapa o que está atrás, mas não é julgada.
pub struct Peca<'a> {
    pub grade: &'a Grade,
    pub crua: Option<(&'a Crua, Option<&'a Rgba>)>,
    pub frente: f32,
}

/// O que se viu num quadro.
#[derive(Clone, Default)]
pub struct Medida {
    /// (caixa de cor do modelo, material usado no sprite) -> soma da cor e número de pixels.
    pares: BTreeMap<([i32; 3], usize), ([f32; 3], f32)>,
    pub modelo: usize,
    pub falta: usize,
    pub sobra: usize,
}

/// Imagens de um quadro, para olhar: o modelo, o sprite e onde os dois discordam.
#[derive(Clone)]
pub struct Prova {
    pub modelo: Rgba,
    pub sprite: Sprite,
    pub erro: Rgba,
}

/// Cor do modelo que o sprite pintou com outra.
#[derive(Clone, Debug, serde::Serialize)]
pub struct CorTrocada {
    pub cor: String,
    pub nome: String,
    /// Fração do corpo à vista, na soma das direções.
    pub parte: f32,
    pub saiu_como: String,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct Relatorio {
    pub aprovado: bool,
    /// % do modelo à vista que saiu na cor certa.
    pub cor_certa_pct: f32,
    /// % da área do modelo que falta no sprite, ou que sobra nele, no pior quadro.
    pub falta_pct: f32,
    pub sobra_pct: f32,
    /// Onde o contorno mais difere: "walk_se, quadro 3".
    pub pior_contorno: String,
    pub cores_trocadas: Vec<CorTrocada>,
}

/// `material`: índice da tinta de uma forma, se ela veio do arquivo. `cabeca`: o pixel é da cabeça
/// redesenhada. `com_prova`: devolve também as imagens.
#[allow(clippy::too_many_arguments)]
pub fn quadro(pecas: &[Peca], cam: Mat3, t: &Tela, s: &Sprite, dono: &[u16], tintas: &[Tinta], material: &dyn Fn(u16) -> Option<usize>, cabeca: Option<&dyn Fn(usize) -> bool>, com_prova: bool) -> (Medida, Option<Prova>) {
    let (w, h) = (t.w * SS, t.h * SS);
    let mut z = vec![f32::MIN; w * h];
    // Cor linear; o quarto valor diz se o ponto é julgado.
    let mut cor = vec![[0.0f32; 4]; w * h];
    let lut: [f32; 256] = std::array::from_fn(|i| srgb_to_linear(i as u8));
    let e = SS as f32;
    for p in pecas {
        let g = p.grade;
        let q: Vec<Vec3> = g.p.iter().map(|&v| { let c = cam * v; Vec3::new((c.x + t.ox) * e, (t.oy - c.y) * e, c.z) }).collect();
        varrer(w, &[0, 0, w as i32 - 1, h as i32 - 1], &q, g, |i, zz, b, v, _| {
            if zz + p.frente <= z[i] {
                return;
            }
            let mut c = [0.0, 0.0, 0.0, 0.0];
            if let Some((k, tex)) = &p.crua {
                c = [k.cor[0], k.cor[1], k.cor[2], 1.0];
                if let Some(x) = tex {
                    let uv = k.uv[v[0]] * b[0] + k.uv[v[1]] * b[1] + k.uv[v[2]] * b[2];
                    let px = x.px[tinta::texel(x.w, x.h, uv)];
                    if k.recorte > 0.0 && px[3] as f32 / 255.0 <= k.recorte * 0.999 {
                        return;
                    }
                    (0..3).for_each(|j| c[j] *= lut[px[j] as usize]);
                } else if !k.vertice.is_empty() {
                    (0..3).for_each(|j| c[j] *= (0..3).map(|n| k.vertice[v[n]][j] * b[n]).sum::<f32>());
                }
            }
            (z[i], cor[i]) = (zz + p.frente, c);
        });
    }
    let mut m = Medida::default();
    let mut prova = com_prova.then(|| Prova { modelo: Rgba::new(t.w, t.h), sprite: s.clone(), erro: Rgba::new(t.w, t.h) });
    let mut falta = vec![false; t.w * t.h];
    let mut sobra = falta.clone();
    for i in 0..t.w * t.h {
        let (mut c, mut meus, mut cheio) = ([0.0f32; 3], 0, 0);
        for k in 0..SS * SS {
            let j = (i / t.w * SS + k / SS) * w + i % t.w * SS + k % SS;
            if z[j] > f32::MIN {
                cheio += 1;
                if cor[j][3] > 0.0 {
                    meus += 1;
                    (0..3).for_each(|n| c[n] += cor[j][n]);
                }
            }
        }
        let rgb: Rgb = c.map(|v| linear_to_srgb(v / meus.max(1) as f32));
        if let (Some(p), true) = (&mut prova, meus * 2 >= SS * SS) {
            p.modelo.px[i] = [rgb[0], rgb[1], rgb[2], 255];
        }
        let fora = cheio > meus || cabeca.is_some_and(|f| f(i));
        let tem = s.px[i] != 0;
        if fora {
            continue;
        }
        let ha = cheio * 2 >= SS * SS;
        m.modelo += ha as usize;
        falta[i] = ha && !tem;
        // Com a cabeça redesenhada, cabelo que passa do modelo não é erro.
        sobra[i] = tem && cheio == 0 && cabeca.is_none();
        let Some(k) = (ha && tem && dono[i] != VAZIO).then(|| material(dono[i])).flatten() else { continue };
        let l = oklab(rgb);
        let e = m.pares.entry(([(l[0] * 24.0).round() as i32, (l[1] * 90.0).round() as i32, (l[2] * 90.0).round() as i32], k)).or_insert(([0.0; 3], 0.0));
        (0..3).for_each(|j| e.0[j] += l[j]);
        e.1 += 1.0;
        if let Some(p) = &mut prova {
            let cinza = 60 + (l[0] * 70.0) as u8;
            p.erro.px[i] = if erro(l, tintas[k].lab) > OUTRA_COR { [240, 150, 40, 255] } else { [cinza, cinza, cinza, 255] };
        }
    }
    // Um pixel a mais ou a menos na beira é arredondamento; conta o que tem corpo.
    let corpo = |v: &[bool], i: usize| {
        let (x, y) = ((i % t.w) as i32, (i / t.w) as i32);
        v[i] && N4.iter().filter(|&&(dx, dy)| { let (a, b) = (x + dx, y + dy); a >= 0 && b >= 0 && (a as usize) < t.w && (b as usize) < t.h && v[b as usize * t.w + a as usize] }).count() >= 2
    };
    for i in 0..t.w * t.h {
        let (a, b) = (corpo(&falta, i), corpo(&sobra, i));
        m.falta += a as usize;
        m.sobra += b as usize;
        if let (Some(p), true) = (&mut prova, a || b) {
            p.erro.px[i] = if a { [230, 40, 50, 255] } else { [60, 120, 240, 255] };
        }
    }
    (m, prova)
}

/// Junta os quadros num veredito. Cada medida vem com o nome do lugar dela.
pub fn resumir(l: &[(String, Medida)], tintas: &[Tinta]) -> Option<Relatorio> {
    let mut pares: BTreeMap<([i32; 3], usize), ([f32; 3], f32)> = BTreeMap::new();
    for (k, v) in l.iter().flat_map(|m| &m.1.pares) {
        let e = pares.entry(*k).or_insert(([0.0; 3], 0.0));
        (0..3).for_each(|j| e.0[j] += v.0[j]);
        e.1 += v.1;
    }
    let total: f32 = pares.values().map(|v| v.1).sum();
    if total <= 0.0 {
        return None;
    }
    // As cores que o modelo mostra, separadas com mais rigor do que a paleta do sprite precisa.
    let am: Vec<tinta::Amostra> = pares.values().map(|v| (v.0.map(|x| x / v.1), v.1, 0.0)).collect();
    let familias = tinta::agrupar_ate(&am, 24, 5, 0.04);
    let mut usos = vec![vec![0.0f32; tintas.len()]; familias.len()];
    for ((_, t), a) in pares.keys().zip(&am) {
        let f = (0..familias.len()).min_by(|&x, &y| tinta::dist(familias[x].lab, a.0).total_cmp(&tinta::dist(familias[y].lab, a.0))).unwrap_or(0);
        usos[f][*t] += a.1;
    }
    let mut certa = 0.0;
    let mut trocadas = vec![];
    for (f, u) in familias.iter().zip(&usos) {
        let n: f32 = u.iter().sum();
        let errada = |t: usize| erro(f.lab, tintas[t].lab) > OUTRA_COR;
        let mal: f32 = (0..u.len()).filter(|&t| errada(t)).map(|t| u[t]).sum();
        certa += n - mal;
        // A família inteira tem de estar perdida: a beirada que pega a cor do vizinho não conta.
        if n / total >= PARTE_MINIMA && mal > n * 0.5 {
            let t = (0..u.len()).filter(|&t| errada(t)).max_by(|&a, &b| u[a].total_cmp(&u[b])).unwrap_or(0);
            trocadas.push(CorTrocada { cor: hex(f.base), nome: f.nome.clone(), parte: n / total, saiu_como: format!("{} {}", tintas[t].nome, hex(tintas[t].base)) });
        }
    }
    trocadas.sort_by(|a, b| b.parte.total_cmp(&a.parte));
    let pct = |n: usize, m: &Medida| n as f32 * 100.0 / m.modelo.max(1) as f32;
    let pior = l.iter().max_by(|a, b| pct(a.1.falta + a.1.sobra, &a.1).total_cmp(&pct(b.1.falta + b.1.sobra, &b.1)))?;
    let (falta, sobra) = (pct(pior.1.falta, &pior.1), pct(pior.1.sobra, &pior.1));
    Some(Relatorio {
        aprovado: trocadas.is_empty() && falta + sobra <= CONTORNO * 100.0,
        cor_certa_pct: certa * 100.0 / total,
        falta_pct: falta,
        sobra_pct: sobra,
        pior_contorno: pior.0.clone(),
        cores_trocadas: trocadas,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROXO: Rgb = [0x6b, 0x46, 0x56];
    const CINZA: Rgb = [0x5f, 0x4b, 0x4e];

    /// Um quadrado de 10x10 pixels, metade de cada cor, contra um sprite que pinta com os materiais `usa`.
    fn mede(usa: [usize; 2], fura: bool) -> Relatorio {
        let tintas: Vec<Tinta> = [CINZA, ROXO].iter().flat_map(|&c| tinta::agrupar(&[(oklab(c), 1.0, 0.0)], 1, 5)).collect();
        let p = vec![Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0), Vec3::new(10.0, 10.0, 0.0), Vec3::new(0.0, 10.0, 0.0)];
        let grade = Grade { forma: 0, nu: 0, nv: 0, volta: false, n: vec![Vec3::Z; 4], l: vec![], p, dois_lados: true, tri: Some(std::sync::Arc::new(vec![[0, 1, 2], [0, 2, 3]])), cor: None };
        let mut tex = Rgba::new(2, 1);
        tex.px = [CINZA, ROXO].map(|c| [c[0], c[1], c[2], 255]).to_vec();
        let crua = Crua { textura: Some(0), cor: [1.0; 3], recorte: 0.0, uv: vec![Vec2::ZERO, Vec2::new(0.999, 0.0), Vec2::new(0.999, 0.0), Vec2::ZERO], vertice: vec![] };
        let t = Tela { w: 12, h: 12, ox: 1.0, oy: 11.0 };
        let (mut s, mut dono) = (Sprite::new(12, 12), vec![VAZIO; 144]);
        for y in 1..11 {
            for x in (1..11).filter(|&x| !(fura && x > 7)) {
                (s.px[y * 12 + x], dono[y * 12 + x]) = (1, usa[(x > 5) as usize] as u16);
            }
        }
        let (m, prova) = quadro(&[Peca { grade: &grade, crua: Some((&crua, Some(&tex))), frente: 0.0 }], Mat3::IDENTITY, &t, &s, &dono, &tintas, &|f| Some(f as usize), None, true);
        assert_eq!(m.modelo, 100);
        assert_eq!(prova.unwrap().modelo.rgb(8, 5), ROXO);
        resumir(&[("s".into(), m)], &tintas).unwrap()
    }

    #[test]
    fn cor_certa_passa_e_roxo_pintado_de_cinza_reprova() {
        let r = mede([0, 1], false);
        assert!(r.aprovado && r.cor_certa_pct > 99.0, "{r:?}");
        let r = mede([0, 0], false);
        assert!(!r.aprovado && r.cores_trocadas.len() == 1 && (r.cores_trocadas[0].parte - 0.5).abs() < 0.02, "{r:?}");
    }

    #[test]
    fn pedaco_que_falta_reprova() {
        let r = mede([0, 1], true);
        assert!(!r.aprovado && r.cores_trocadas.is_empty() && r.falta_pct > 20.0, "{r:?}");
    }
}
