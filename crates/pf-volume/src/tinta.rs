//! Das cores do modelo às rampas: junta as cores das texturas em poucos materiais e dá a cada
//! um uma rampa com variação de matiz. Daqui para a frente só existem índices de paleta.

use crate::importar::{Modelo3, Objeto};
use glam::Vec2;
use pf_core::color::{hue_diff, linear_to_srgb, oklab, oklab_to_rgb, oklch, oklch_to_rgb, srgb_to_linear, Rgb};
use pf_core::Rgba;

/// Um material final: nome legível, cor de base e rampa do escuro ao claro.
#[derive(Clone, Debug)]
pub struct Tinta {
    pub nome: String,
    pub base: Rgb,
    pub(crate) lab: [f32; 3],
    pub metal: f32,
    pub tom: f32,
    pub rampa: Vec<Rgb>,
    /// Fração da superfície do modelo com esta cor.
    pub parte: f32,
    /// Superfície a que pertence: comum, pele ou cabelo. Cada uma só usa as próprias rampas.
    pub grupo: u8,
}

/// Grupos de `Tinta`.
pub const COMUM: u8 = 0;
pub const PELE: u8 = 1;
pub const CABELO: u8 = 2;

/// Textura já traduzida: material e tom (centésimos) de cada texel; material 255 = transparente.
pub struct Mapa {
    pub w: usize,
    pub h: usize,
    pub v: Vec<(u8, i8)>,
}

impl Mapa {
    #[inline]
    pub fn em(&self, uv: Vec2) -> (u8, i8) {
        self.v[texel(self.w, self.h, uv)]
    }
}

/// A mesma cor `k` mais clara: a parte acesa de um fogo, o miolo de um brilho.
pub(crate) fn clarear(c: Rgb, k: f32) -> Rgb {
    let [l, s, h] = oklch(c);
    oklch_to_rgb((l + k).min(0.94), s * 0.85, h)
}

pub(crate) fn texel(w: usize, h: usize, uv: Vec2) -> usize {
    let f = |v: f32, n: usize| if v.is_finite() { ((v.rem_euclid(1.0) * n as f32) as usize).min(n - 1) } else { 0 };
    f(uv.y, h) * w + f(uv.x, w)
}

/// Textura reduzida à escala em que o sprite a enxerga, em luz linear e já com a cor do material.
pub struct Lisa {
    w: usize,
    h: usize,
    cor: Vec<Option<[f32; 3]>>,
}

fn reduzir(t: &Rgba, k: usize, tinge: [f32; 3], recorte: f32) -> Lisa {
    let k = k.clamp(1, t.w.min(t.h).max(1));
    let (w, h) = ((t.w / k).max(1), (t.h / k).max(1));
    let lut: Vec<f32> = (0..=255u8).map(srgb_to_linear).collect();
    let mut cor = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let (mut c, mut a, mut n) = ([0.0f32; 3], 0.0, 0.0);
            for sy in y * k..((y + 1) * k).min(t.h) {
                for sx in x * k..((x + 1) * k).min(t.w) {
                    let p = t.at(sx, sy);
                    let al = if recorte > 0.0 { p[3] as f32 / 255.0 } else { 1.0 };
                    (0..3).for_each(|i| c[i] += lut[p[i] as usize] * al);
                    a += al;
                    n += 1.0;
                }
            }
            cor.push((a / n > recorte * 0.999).then(|| std::array::from_fn(|i| c[i] / a.max(1e-6) * tinge[i])));
        }
    }
    Lisa { w, h, cor }
}

fn lab(c: [f32; 3]) -> [f32; 3] {
    oklab(c.map(linear_to_srgb))
}

/// Texturas de cada material, na escala certa para `objs` (medidos em pixels).
pub fn lisas(m: &Modelo3, objs: &[&Objeto]) -> Vec<Option<Lisa>> {
    (0..m.materiais.len())
        .map(|k| {
            let mt = &m.materiais[k];
            let t = m.texturas.get(mt.textura?)?;
            // Quantos texels cabem num pixel do sprite (mediana por área).
            let mut d: Vec<(f32, f32)> = vec![];
            for o in objs {
                for (t3, _) in o.tri.iter().zip(&o.mat).filter(|(_, &q)| q as usize == k) {
                    let [a, b, c] = t3.map(|i| i as usize);
                    let px = (o.p[b] - o.p[a]).cross(o.p[c] - o.p[a]).length() * 0.5;
                    let uv = (o.uv[b] - o.uv[a]).perp_dot(o.uv[c] - o.uv[a]).abs() * 0.5 * (t.w * t.h) as f32;
                    if px > 1e-6 {
                        d.push((uv / px, px));
                    }
                }
            }
            if d.is_empty() {
                return None;
            }
            d.sort_by(|a, b| a.0.total_cmp(&b.0));
            let meta = d.iter().map(|x| x.1).sum::<f32>() * 0.5;
            let mut s = 0.0;
            let med = d.iter().find(|x| { s += x.1; s >= meta }).map_or(1.0, |x| x.0);
            Some(reduzir(t, (med.sqrt() / 2.5) as usize, mt.cor, mt.recorte))
        })
        .collect()
}

/// Cor (Lab), área e metal de um ponto da superfície.
pub type Amostra = ([f32; 3], f32, f32);

/// Pontos espalhados pela superfície dos objetos, só nos materiais em que `vale` é verdade.
pub fn amostrar(m: &Modelo3, l: &[Option<Lisa>], objs: &[&Objeto], vale: &dyn Fn(&Objeto, u16) -> bool, o: &mut Vec<Amostra>) {
    for ob in objs {
        for (t, &k) in ob.tri.iter().zip(&ob.mat).filter(|x| vale(ob, *x.1)) {
            let [a, b, c] = t.map(|i| i as usize);
            let area = (ob.p[b] - ob.p[a]).cross(ob.p[c] - ob.p[a]).length() * 0.5;
            let n = (area * 1.5).ceil().clamp(1.0, 48.0) as usize;
            let mt = &m.materiais[k as usize];
            for i in 0..n {
                // Sequência R2: pontos bem espalhados e sempre os mesmos.
                let (mut u, mut v) = ((0.5 + i as f32 * 0.754_877_7).fract(), (0.5 + i as f32 * 0.569_840_3).fract());
                if u + v > 1.0 {
                    (u, v) = (1.0 - u, 1.0 - v);
                }
                let w = [1.0 - u - v, u, v];
                let cor = match &l[k as usize] {
                    Some(x) => match x.cor[texel(x.w, x.h, ob.uv[a] * w[0] + ob.uv[b] * w[1] + ob.uv[c] * w[2])] {
                        Some(c) => c,
                        None => continue,
                    },
                    None => std::array::from_fn(|j| mt.cor[j] * (ob.cor[a][j] * w[0] + ob.cor[b][j] * w[1] + ob.cor[c][j] * w[2])),
                };
                o.push((lab(cor), area / n as f32, mt.metal));
            }
        }
    }
}

/// Distância que separa materiais: matiz pesa muito, claridade pouco (ela vira tom na rampa).
pub(crate) fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((0.32 * (a[0] - b[0])).powi(2) + (2.0 * (a[1] - b[1])).powi(2) + (2.0 * (a[2] - b[2])).powi(2)).sqrt()
}

fn nome_da_cor(c: [f32; 3]) -> &'static str {
    let [l, cr, h] = oklch(oklab_to_rgb(c));
    if cr < 0.028 {
        return if l < 0.32 { "preto" } else if l < 0.82 { "cinza" } else { "branco" };
    }
    match h {
        h if !(15.0..345.0).contains(&h) => "rosa",
        h if h < 45.0 && l > 0.68 && cr < 0.12 => "bege",
        h if h < 42.0 => if l < 0.42 { "vinho" } else { "vermelho" },
        h if h < 95.0 && l > 0.70 && cr < 0.115 => "bege",
        h if h < 88.0 && (l < 0.62 || cr < 0.09) => "marrom",
        h if h < 72.0 => "laranja",
        h if h < 116.0 => "amarelo",
        h if h < 165.0 => "verde",
        h if h < 215.0 => "ciano",
        h if h < 285.0 => "azul",
        _ => "roxo",
    }
}

/// Rampa do escuro ao claro: a cor do modelo é o tom de luz plena, sombras vão para o azul e
/// brilhos para o amarelo.
pub fn rampa(base: Rgb, n: usize, metal: f32) -> Vec<Rgb> {
    let [l, c, h] = oklch(base);
    let n = n.clamp(3, 9);
    let b = n - 2;
    let cinza = c < 0.02;
    // Vermelho clareado do jeito das outras cores vira salmão: sobe menos e guarda o pigmento.
    let rubro = (1.0 - hue_diff(h, 20.0).abs() / 32.0).clamp(0.0, 1.0) * ((c - 0.08) / 0.06).clamp(0.0, 1.0);
    (0..n)
        .map(|i| {
            if i <= b {
                let t = (b - i) as f32 / b as f32;
                let li = (l * (1.0 - 0.60 * t) - 0.03 * t).max(0.10);
                let hi = if cinza { 275.0 } else { h + hue_diff(h, 285.0).clamp(-30.0, 30.0) * t };
                let ci = c * (1.0 + 0.45 * t * (1.0 - t) - 0.22 * t) + if cinza { 0.028 * t } else { 0.0 };
                oklch_to_rgb(li, ci, hi)
            } else {
                // Metal polido (ícone): o brilho chega perto do branco, menos no ouro, que ficaria creme.
                let (k, teto) = if metal > 1.5 { (if c > 0.08 { 0.62 } else { 0.80 }, 0.5) } else { (0.45, if metal > 0.3 { 0.28 } else { 0.15 - 0.06 * rubro }) };
                let li = l + ((0.985 - l) * k).min(teto);
                oklch_to_rgb(li, c * (0.82 + 0.18 * rubro), h + hue_diff(h, 95.0).clamp(-14.0, 14.0 - 5.0 * rubro))
            }
        })
        .collect()
}

/// Até aqui duas cores são o mesmo tecido.
const MESMO_TECIDO: f32 = 0.075;
/// O mesmo só no matiz: um short roxo apagado está a 0,064 do cinza da capa, e são dois tecidos. Vale depois do
/// agrupamento e só para quem cobre área: no primeiro corte, o claro e o escuro do mesmo aço virariam dois
/// materiais, e trocar "o cinza" por ouro numa ficha douraria meia armadura.
const MESMO_MATIZ: f32 = 0.045;
/// Fração da superfície que uma cor precisa cobrir para ganhar material por causa do matiz.
const AREA_DO_MATIZ: f32 = 0.02;

fn matiz(a: [f32; 3], b: [f32; 3]) -> f32 {
    dist([0.0, a[1], a[2]], [0.0, b[1], b[2]])
}

/// Agrupa as cores em até `max` materiais. O resultado é sempre o mesmo para a mesma entrada.
pub fn agrupar(am: &[Amostra], max: usize, tons: usize) -> Vec<Tinta> {
    agrupar_ate(am, max, tons, MESMO_TECIDO)
}

/// `limite`: distância a partir da qual duas cores são materiais diferentes.
pub fn agrupar_ate(am: &[Amostra], max: usize, tons: usize, limite: f32) -> Vec<Tinta> {
    // Compacta em caixas finas.
    let mut cx: std::collections::BTreeMap<[i32; 3], ([f32; 3], f32, f32)> = Default::default();
    for (c, w, m) in am {
        let k = [(c[0] * 32.0).round() as i32, (c[1] * 90.0).round() as i32, (c[2] * 90.0).round() as i32];
        let e = cx.entry(k).or_insert(([0.0; 3], 0.0, 0.0));
        (0..3).for_each(|i| e.0[i] += c[i] * w);
        e.1 += w;
        e.2 += m * w;
    }
    let pts: Vec<([f32; 3], f32, f32)> = cx.into_values().map(|(c, w, m)| (c.map(|v| v / w), w, m / w)).collect();
    let total: f32 = pts.iter().map(|p| p.1).sum::<f32>().max(1e-6);
    let mut cen: Vec<[f32; 3]> = vec![];
    if let Some(p) = pts.iter().max_by(|a, b| a.1.total_cmp(&b.1)) {
        cen.push(p.0);
    }
    let perto = |cen: &[[f32; 3]], c: [f32; 3]| (0..cen.len()).map(|i| (i, dist(cen[i], c))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, 0.0));
    let assentar = |cen: &mut Vec<[f32; 3]>| {
        for _ in 0..6 {
            let mut s = vec![([0.0f32; 3], 0.0f32); cen.len()];
            for p in &pts {
                let i = perto(cen, p.0).0;
                (0..3).for_each(|k| s[i].0[k] += p.0[k] * p.1);
                s[i].1 += p.1;
            }
            for (c, s) in cen.iter_mut().zip(s).filter(|x| x.1 .1 > 0.0) {
                *c = s.0.map(|v| v / s.1);
            }
        }
    };
    while cen.len() < max.clamp(1, 24) {
        // O próximo centro é a cor mal representada que cobre mais área.
        let Some(p) = pts.iter().filter(|p| perto(&cen, p.0).1 > limite).max_by(|a, b| {
            let f = |p: &([f32; 3], f32, f32)| perto(&cen, p.0).1.powi(2) * (p.1 / total).max(0.002).sqrt();
            f(a).total_cmp(&f(b))
        }) else { break };
        cen.push(p.0);
        assentar(&mut cen);
    }
    // Centros que acabaram vizinhos são o mesmo material: viram um só.
    loop {
        let par = (0..cen.len()).flat_map(|i| (0..i).map(move |j| (j, i))).map(|(j, i)| (dist(cen[i], cen[j]), j, i)).min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, j, i)) = par.filter(|p| p.0 < limite) else { break };
        let peso = |k: usize| pts.iter().filter(|p| perto(&cen, p.0).0 == k).map(|p| p.1).sum::<f32>().max(1e-6);
        let (a, b) = (peso(j), peso(i));
        cen[j] = std::array::from_fn(|k| (cen[j][k] * a + cen[i][k] * b) / (a + b));
        cen.remove(i);
    }
    // Tecido de outro matiz que ficou junto de um parecido: ganha o seu material, se ainda há vaga.
    while cen.len() < max.clamp(1, 24) {
        // De cada material, o que destoa dele; vale a cor média do que cobre mais área, de um lado só do matiz.
        let mut melhor: Option<([f32; 3], f32)> = None;
        // Matiz que algum material já tem não conta: aço escuro que caiu no cinza quente continua aço.
        let nova = |c: [f32; 3]| cen.iter().all(|&k| matiz(k, c) > MESMO_MATIZ);
        for p in pts.iter().filter(|p| nova(p.0)) {
            let i = perto(&cen, p.0).0;
            let mut s = ([0.0f32; 3], 0.0f32);
            for q in pts.iter().filter(|q| perto(&cen, q.0).0 == i && nova(q.0) && matiz(p.0, q.0) < MESMO_MATIZ) {
                (0..3).for_each(|k| s.0[k] += q.0[k] * q.1);
                s.1 += q.1;
            }
            if melhor.is_none_or(|m| s.1 > m.1) {
                melhor = Some((s.0.map(|v| v / s.1), s.1));
            }
        }
        let Some((c, _)) = melhor.filter(|m| nova(m.0) && m.1 >= total * AREA_DO_MATIZ) else { break };
        cen.push(c);
        assentar(&mut cen);
    }
    // Claridade de base: acima da média, porque a base da rampa é a cor sob luz.
    let mut l: Vec<Tinta> = vec![];
    for i in 0..cen.len() {
        let mut meus: Vec<&([f32; 3], f32, f32)> = pts.iter().filter(|p| perto(&cen, p.0).0 == i).collect();
        let area: f32 = meus.iter().map(|p| p.1).sum();
        if area <= 0.0 {
            continue;
        }
        meus.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
        let mut s = 0.0;
        let claro = meus.iter().find(|p| { s += p.1; s >= area * 0.6 }).map_or(cen[i][0], |p| p.0[0]);
        let c = [claro, cen[i][1], cen[i][2]];
        let metal = meus.iter().map(|p| p.2 * p.1).sum::<f32>() / area;
        l.push(Tinta { nome: String::new(), base: oklab_to_rgb(c), lab: c, metal, tom: 0.0, rampa: rampa(oklab_to_rgb(c), tons, metal), parte: area / total, grupo: COMUM });
    }
    l.sort_by(|a, b| b.parte.total_cmp(&a.parte));
    for i in 0..l.len() {
        let n = nome_da_cor(l[i].lab);
        let k = l[..i].iter().filter(|t| t.nome == n || t.nome.starts_with(&format!("{n}_"))).count();
        l[i].nome = if k == 0 { n.into() } else { format!("{n}_{}", k + 1) };
    }
    l
}

/// Materiais de uma superfície que o modelo diz qual é (pele, cabelo). A primeira é a mais parecida com
/// `cor`, ou a maior. Cor parecida que cobre menos de 8% do grupo é detalhe da textura e não vira rampa;
/// a bem diferente (fita, tiara) fica a partir de 1,5%.
pub fn agrupar_como(am: &[Amostra], nome: &str, grupo: u8, cor: Option<Rgb>, max: usize, tons: usize) -> Vec<Tinta> {
    let mut l = agrupar(am, max, tons);
    if let Some(c) = cor.map(oklab) {
        l.sort_by(|a, b| dist(a.lab, c).total_cmp(&dist(b.lab, c)));
    }
    let Some(base) = l.first().map(|t| t.lab) else { return l };
    let mut i = 0;
    l.retain(|t| { i += 1; i == 1 || t.parte >= 0.08 || (t.parte >= 0.015 && dist(t.lab, base) > 0.16) });
    for (i, t) in l.iter_mut().enumerate() {
        t.grupo = grupo;
        t.nome = if i == 0 { nome.into() } else { format!("{nome}_{}", i + 1) };
    }
    l
}

/// Material e tom de uma cor, entre os materiais do grupo.
pub fn classificar(t: &[Tinta], c: [f32; 3], grupo: u8) -> (u8, i8) {
    let c = lab(c);
    let grupo = if t.iter().any(|t| t.grupo == grupo) { Some(grupo) } else { None };
    let i = (0..t.len()).filter(|&i| grupo.is_none_or(|g| t[i].grupo == g)).min_by(|&a, &b| dist(t[a].lab, c).total_cmp(&dist(t[b].lab, c))).unwrap_or(0);
    let l = t[i].lab[0].max(0.12);
    (i as u8, (((c[0] - l) * 0.95 / l).clamp(-0.32, 0.25) * 100.0) as i8)
}

pub fn mapa(l: &Lisa, t: &[Tinta], grupo: u8) -> Mapa {
    Mapa { w: l.w, h: l.h, v: l.cor.iter().map(|c| c.map_or((u8::MAX, 0), |c| classificar(t, c, grupo))).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Meia parda, capa azulada, short roxo e camisa ferrugem, todos apagados: a capa, o short e a camisa têm cada
    /// um a sua tinta, e do matiz certo.
    #[test]
    fn cores_apagadas_de_matiz_diferente_nao_viram_uma_so() {
        let cores: [Rgb; 4] = [[0x67, 0x50, 0x4a], [0x50, 0x4f, 0x56], [0x6b, 0x46, 0x56], [0x90, 0x4b, 0x41]];
        let am: Vec<Amostra> = cores.iter().map(|&c| (oklab(c), 1.0, 0.0)).collect();
        let t = agrupar(&am, 8, 5);
        let mut usadas: Vec<u8> = cores[1..].iter().map(|c| {
            let i = classificar(&t, c.map(srgb_to_linear), COMUM).0;
            assert!(matiz(t[i as usize].lab, oklab(*c)) <= MESMO_MATIZ, "{c:?} saiu como {:?}", t[i as usize]);
            i
        }).collect();
        usadas.sort();
        usadas.dedup();
        assert_eq!(usadas.len(), 3, "{t:?}");
        // O mesmo pano com um pouco de variação continua um material.
        let pano: Vec<Amostra> = [[0x6b, 0x46, 0x56], [0x70, 0x4a, 0x5a], [0x66, 0x43, 0x52]].map(|c| (oklab(c), 1.0, 0.0)).to_vec();
        assert_eq!(agrupar(&pano, 8, 5).len(), 1);
        // Aço claro e aço escuro também: quem separa os dois é a luz.
        let aco: Vec<Amostra> = [[0x7f, 0x89, 0x8e], [0x5e, 0x65, 0x69]].map(|c| (oklab(c), 1.0, 0.0)).to_vec();
        assert_eq!(agrupar(&aco, 8, 5).len(), 1);
    }
}
