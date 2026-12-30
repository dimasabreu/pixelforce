//! Que cor tem cada parte do corpo na imagem: peito, cintura, perna, bota, mão, rosto e cabelo. As
//! juntas dizem onde olhar; a cor é a que cobre mais área ali, sem o brilho e sem a sombra.

use pf_core::color::{dist, oklab, oklab_to_rgb, Rgb};
use pf_core::Rgba;
use std::collections::{BTreeMap, HashSet};

/// Cor principal de uma parte e a segunda, quando há uma bem diferente ocupando espaço.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CorDaParte {
    pub cor: Rgb,
    pub outra: Option<Rgb>,
    /// Luz (Oklab) do tom mais claro que essa cor tem na figura; 1 em foto, onde o brilho não diz nada.
    pub claro: f32,
    /// Pixels da imagem que serviram de amostra.
    pub area: usize,
}

/// Juntas pelo nome, em pixels da imagem: nariz, olho_esq, ombro_dir, quadril_esq... e a certeza.
pub type Juntas<'a> = &'a [(String, f32, f32, f32)];

type P = [f32; 2];
fn ao_longo(p: P, a: P, b: P) -> (f32, f32) {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = (dx * dx + dy * dy).max(1e-6);
    let t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2;
    (t, ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx) / l2.sqrt())
}
fn meio(a: P, b: P) -> P {
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}

/// Amostras de uma parte: cor em Oklab.
#[derive(Default)]
struct Balde(Vec<[f32; 3]>);

/// O matiz decide se duas cores são da mesma peça; a luz só separa preto, cinza e branco.
fn perto(a: &[f32; 3], b: &[f32; 3]) -> bool {
    (a[1] - b[1]).hypot(a[2] - b[2]) + 0.22 * (a[0] - b[0]).abs() < 0.050
}

/// Casa da cor numa grade grossa: serve para lembrar todos os tons de um fundo em degradê.
fn casa(c: &[f32; 3]) -> [i32; 3] {
    [(c[0] / 0.06).floor() as i32, (c[1] / 0.022).floor() as i32, (c[2] / 0.022).floor() as i32]
}

/// Em pixel art os tons de uma peça vão longe na luz e no croma: o que os une é o matiz.
fn mesma_rampa(a: &[f32; 3], b: &[f32; 3]) -> bool {
    let (ca, cb) = (a[1].hypot(a[2]), b[1].hypot(b[2]));
    if ca < 0.030 || cb < 0.030 {
        return (a[1] - b[1]).hypot(a[2] - b[2]) + 0.22 * (a[0] - b[0]).abs() < 0.055;
    }
    let cos = (a[1] * b[1] + a[2] * b[2]) / (ca * cb);
    cos > 0.90 && (a[0] - b[0]).abs() < 0.36 && ca.max(cb) < 1.7 * ca.min(cb)
}

impl Balde {
    /// Tira o que tem a cor do fundo, se ainda sobrar o bastante para medir: no contorno da cabeça e dos
    /// ombros a máscara sempre deixa passar um pouco dele.
    fn sem_fundo(self, fundo: &HashSet<[i32; 3]>) -> Balde {
        let v: Vec<[f32; 3]> = self.0.iter().filter(|c| !fundo.contains(&casa(c))).copied().collect();
        if v.len() * 5 > self.0.len() { Balde(v) } else { self }
    }
    /// Cor que cobre mais área, sem o brilho e sem a sombra.
    fn cor(&self, luz: Luz) -> Option<CorDaParte> {
        let v = &self.0;
        if v.len() < 12 {
            return None;
        }
        let passo = (v.len() / 160).max(1);
        let perto = if let Luz::Arte = luz { mesma_rampa } else { perto };
        // Grupo com mais gente, contado em volta de amostras espalhadas.
        let grupo = |fora: Option<[f32; 3]>| -> Option<Vec<[f32; 3]>> {
            let sem = |c: &[f32; 3]| fora.is_none_or(|f| if let Luz::Arte = luz { !mesma_rampa(c, &f) } else { (c[1] - f[1]).hypot(c[2] - f[2]) + 0.35 * (c[0] - f[0]).abs() > 0.085 });
            let c = v.iter().step_by(passo).filter(|c| sem(c)).max_by_key(|c| v.iter().filter(|q| sem(q) && perto(c, q)).count())?;
            Some(v.iter().filter(|q| sem(q) && perto(c, q)).copied().collect())
        };
        let g = grupo(None)?;
        let c = resumo(&g, luz);
        let outra = grupo(Some(c)).filter(|o| o.len() * 6 > v.len() && o.len() >= 12).map(|o| pronta(resumo(&o, luz), luz));
        Some(CorDaParte { cor: pronta(c, luz), outra, claro: 1.0, area: g.len() })
    }
}

/// Pixel art já traz os tons prontos; foto vem mais escura e mais lavada, e ganha luz.
#[derive(Clone, Copy)]
enum Luz {
    Arte,
    Foto(f32),
}

fn quantil(g: &[[f32; 3]], k: usize, q: f32) -> f32 {
    let mut l: Vec<f32> = g.iter().map(|c| c[k]).collect();
    l.sort_by(f32::total_cmp);
    l[((l.len() - 1) as f32 * q) as usize]
}

/// Matiz do meio do grupo, na altura de luz de quem está iluminado. Em pixel art, o tom do meio, que é o
/// que cobre mais área.
fn resumo(g: &[[f32; 3]], luz: Luz) -> [f32; 3] {
    if let Luz::Arte = luz {
        let mut g = g.to_vec();
        g.sort_by(|a, b| a[0].total_cmp(&b[0]));
        return g[g.len() / 2];
    }
    [quantil(g, 0, 0.64), quantil(g, 1, 0.5), quantil(g, 2, 0.5)]
}

/// Foto é mais escura e mais lavada que sprite: abre a luz e firma a cor.
fn pronta(c: [f32; 3], luz: Luz) -> Rgb {
    let Luz::Foto(ganho) = luz else { return oklab_to_rgb(c) };
    let l = (c[0] * ganho).clamp(0.16, 0.96);
    let croma = c[1].hypot(c[2]);
    let k = (1.0 + 0.30 * (1.0 - (croma / 0.14).min(1.0)) * (croma / 0.02).min(1.0)) * (l / c[0].max(0.05)).min(1.25);
    oklab_to_rgb([l, c[1] * k, c[2] * k])
}

/// Cor da mancha de sombra desenhada no chão: só aparece na base da figura e é mais larga que os pés.
fn sombra_no_chao(im: &Rgba, on: &[bool]) -> Option<Rgb> {
    let ys = || (0..im.h).filter(|&y| on[y * im.w..(y + 1) * im.w].contains(&true));
    let (y0, y1) = (ys().next()?, ys().next_back()?);
    let base = y1 - (y1 - y0) * 18 / 100;
    // Onde cada cor aparece no pé do desenho, e quanto dela está ali: o mesmo cinza pode contornar o cabelo.
    let mut faixa: BTreeMap<Rgb, (usize, usize, usize, usize)> = BTreeMap::new();
    let mut total: BTreeMap<Rgb, usize> = BTreeMap::new();
    for i in (0..im.w * im.h).filter(|&i| on[i]) {
        let (x, y) = (i % im.w, i / im.w);
        *total.entry(im.rgb(x, y)).or_default() += 1;
        if y >= base {
            let f = faixa.entry(im.rgb(x, y)).or_insert((y, x, x, 0));
            *f = (f.0.min(y), f.1.min(x), f.2.max(x), f.3 + 1);
        }
    }
    // Largura do resto do desenho nas mesmas linhas.
    let largo = |c: Rgb, y: usize| { let v = (0..im.w).filter(|&x| (y..=y1).any(|y| on[y * im.w + x] && im.rgb(x, y) != c)); let (a, b) = (v.clone().next()?, v.last()?); Some(b - a + 1) };
    faixa.iter().find(|(c, f)| f.3 * 10 > total[*c] * 6 && largo(**c, f.0).is_none_or(|l| (f.2 - f.1 + 1) * 100 > l * 112)).map(|(c, _)| *c)
}

/// Cores das partes que aparecem. `on`: a máscara do personagem, um valor por pixel. `arte`: a imagem já é
/// pixel art, com contorno e tons escolhidos.
pub fn cores(im: &Rgba, on: &[bool], juntas: Juntas, arte: bool) -> BTreeMap<&'static str, CorDaParte> {
    let j = |n: &str| juntas.iter().find(|q| q.0 == n).map(|q| ([q.1, q.2], q.3));
    let par = |n: &str| Some((j(&format!("{n}_esq"))?.0, j(&format!("{n}_dir"))?.0));
    // Joelho e tornozelo que a rede não viu estão fora da foto: ela chuta um lugar, com certeza baixa.
    let visto = |n: &str| j(n).filter(|q| q.1 >= 0.20 && q.0[1] < im.h as f32).map(|q| q.0);
    let mut saida = BTreeMap::new();
    let (Some((oe, od)), Some((qe, qd)), Some(nariz)) = (par("ombro"), par("quadril"), j("nariz")) else { return saida };
    let (ombros, quadris) = (meio(oe, od), meio(qe, qd));
    let tronco = (quadris[0] - ombros[0]).hypot(quadris[1] - ombros[1]).max(4.0);
    let mut pernas: Vec<(P, Option<P>, Option<P>)> = [("esq", qe), ("dir", qd)].map(|(l, q)| (q, visto(&format!("joelho_{l}")), visto(&format!("tornozelo_{l}")))).to_vec();
    // Sprite de corpo inteiro: a máscara é exata, e o pé fica no fim dela. A rede, treinada em gente, põe a
    // perna de boneco cabeçudo curta demais.
    let linhas = || (0..im.h).filter(|&y| on[y * im.w..(y + 1) * im.w].contains(&true));
    if let (true, Some(y0), Some(y1)) = (arte, linhas().next(), linhas().next_back()) {
        let (chao, h) = (y1 as f32, (y1 - y0) as f32);
        for (q, k, m) in &mut pernas {
            if let Some(m) = m.as_mut().filter(|m| m[1] < chao - h * 0.12) {
                m[1] = chao - h * 0.10;
            }
            if let (Some(k), Some(m)) = (k.as_mut(), *m) {
                k[1] = k[1].clamp(q[1] + (m[1] - q[1]) * 0.42, q[1] + (m[1] - q[1]) * 0.66);
            }
        }
    }
    let pes = pernas.iter().filter_map(|p| p.2).map(|t| t[1]).reduce(f32::max);
    // Sem os pés à vista, a altura sai do tronco: 0,35 dela, medido em foto, desenho e pixel art.
    let alto = pes.map_or(tronco / 0.35, |y| (y - nariz.0[1]).abs() * 1.15).max(16.0);
    let chao = pes.unwrap_or(im.h as f32);
    // De perfil os ombros se sobrepõem: a largura sai do comprimento do tronco.
    let larg = ((oe[0] - od[0]).hypot(oe[1] - od[1]) * 0.5).max(tronco * 0.28);
    let olhos = par("olho").map_or(nariz.0, |(a, b)| meio(a, b));
    // Alto da cabeça: até onde a máscara sobe, em volta do nariz.
    let faixa = (larg * 0.55) as i32;
    let topo = (0..(olhos[1].max(0.0) as usize).min(im.h)).find(|&y| ((nariz.0[0] as i32 - faixa).max(0)..=(nariz.0[0] as i32 + faixa).min(im.w as i32 - 1)).filter(|&x| on[y * im.w + x as usize]).count() as i32 > faixa / 3).unwrap_or(0) as f32;
    let testa = (olhos[1] - topo).max(2.0);
    let mut membros = vec![(ombros, quadris, larg * 1.15), (oe, qe, alto * 0.05), (od, qd, alto * 0.05)];
    for &(q, k, m) in &pernas {
        membros.extend(k.map(|k| (q, k, alto * 0.085)));
        membros.extend(k.zip(m).map(|(k, m)| (k, m, alto * 0.07)));
    }
    let bracos: Vec<(P, P, P)> = ["esq", "dir"].iter().filter_map(|l| Some((j(&format!("ombro_{l}"))?.0, j(&format!("cotovelo_{l}"))?.0, j(&format!("pulso_{l}"))?.0))).collect();
    // Largura da cabeça em cada linha, do alto aos olhos: a beirada dela é o capuz, o elmo ou o cabelo.
    let beira: Vec<Option<(i32, i32)>> = (0..im.h).map(|y| {
        let (y0, xs) = (y as f32, (nariz.0[0] - testa * 1.6).max(0.0) as usize..((nariz.0[0] + testa * 1.6).max(0.0) as usize).min(im.w));
        if y0 < topo || y0 > olhos[1] { return None }
        let cheio = |x: &usize| on[y * im.w + x];
        Some((xs.clone().find(cheio)? as i32, xs.rev().find(cheio)? as i32))
    }).collect();
    let (pula, ate) = ((testa * 0.04) as i32 + arte as i32, (testa * 0.12).max(1.0).round() as i32 + arte as i32);
    let na_beira = |x: usize, y: usize| beira[y].is_some_and(|(e, d)| {
        let k = (x as i32 - e).min(d - x as i32).min(y as i32 - topo as i32);
        (pula..=ate).contains(&k)
    });
    // O contorno do sprite é escuro em toda peça: não conta como cor dela.
    let contorno = |x: usize, y: usize| arte && pf_core::N4.iter().any(|&(dx, dy)| { let (u, v) = (x as i32 + dx, y as i32 + dy); u < 0 || v < 0 || u >= im.w as i32 || v >= im.h as i32 || !on[v as usize * im.w + u as usize] });
    let sombra = if arte { sombra_no_chao(im, on) } else { None };
    // Área à esquerda e à direita do corpo: capa aparece dos dois lados, arma de um só.
    let mut lados = [Balde::default(), Balde::default()];
    let mut b: BTreeMap<&'static str, Balde> = BTreeMap::new();
    let (mut luz, mut fora, mut todas, mut abaixo) = (vec![], vec![], vec![], vec![]);
    // O fundo em volta da pessoa, da cabeça ao quadril.
    let volta = |x: usize, y: usize| (x as f32 - ombros[0]).abs() < larg * 2.4 && (y as f32) < quadris[1] && y as f32 > topo - testa * 0.5;
    let passo = ((im.w * im.h) as f32 / 260_000.0).sqrt().max(1.0) as usize;
    for y in (0..im.h).step_by(passo) {
        for x in (0..im.w).step_by(passo) {
            let i = y * im.w + x;
            if !on[i] || im.px[i][3] < 128 {
                if im.px[i][3] >= 128 && volta(x, y) {
                    fora.push(oklab(im.rgb(x, y)));
                }
                continue;
            }
            if contorno(x, y) || sombra == Some(im.rgb(x, y)) {
                continue;
            }
            let c = oklab(im.rgb(x, y));
            luz.push(c[0]);
            if arte {
                todas.push(c);
                if y as f32 > ombros[1] && (y as f32) < chao {
                    abaixo.push(c);
                }
            }
            let p = [x as f32 + 0.5, y as f32 + 0.5];
            let mut poe = |n: &'static str| b.entry(n).or_default().0.push(c);
            // Braço na frente do corpo não conta como peito.
            let mut no_braco = false;
            for &(o, k, m) in &bracos {
                let (t, d) = ao_longo(p, o, k);
                if (0.30..0.95).contains(&t) && d.abs() < alto * 0.030 {
                    poe("braco");
                    no_braco = true;
                } else if (0.0..0.30).contains(&t) && d.abs() < alto * 0.036 {
                    // A ombreira desce para o braço; em volta da junta há gola, pescoço e fundo.
                    poe("ombro");
                }
                let (t, d) = ao_longo(p, k, m);
                if (0.05..0.72).contains(&t) && d.abs() < alto * 0.026 {
                    poe("antebraco");
                    no_braco = true;
                } else if (1.02..1.45).contains(&t) && d.abs() < alto * 0.032 {
                    poe("mao");
                    no_braco = true;
                }
            }
            let (t, u) = ao_longo(p, ombros, quadris);
            if !no_braco && u.abs() < larg * 0.62 {
                if (0.12..0.66).contains(&t) {
                    poe("peito");
                } else if (0.72..1.08).contains(&t) {
                    poe("cintura");
                }
                if (1.0..1.25).contains(&t) {
                    poe("bacia");
                }
                // Listra, emblema ou barra no meio da roupa, do peito aos pés.
                if t > 0.35 && p[1] < chao && u.abs() < larg * 0.20 {
                    poe("meio");
                }
            }
            for &(q, k, m) in &pernas {
                let Some(k) = k else { continue };
                let (t, d) = ao_longo(p, q, k);
                if (0.50..0.95).contains(&t) && d.abs() < alto * 0.045 && !no_braco {
                    poe("coxa");
                }
                let Some(m) = m else { continue };
                let (t, d) = ao_longo(p, k, m);
                if (0.45..0.95).contains(&t) && d.abs() < alto * 0.038 {
                    poe("canela");
                } else if (1.0..1.30).contains(&t) && d.abs() < alto * 0.050 {
                    poe("pe");
                }
            }
            if nariz.1 > if arte { 0.15 } else { 0.35 } {
                let (dx, dy) = ((p[0] - nariz.0[0]).abs(), p[1] - nariz.0[1]);
                if dx < testa * 0.55 && (-testa * 0.10..testa * 0.42).contains(&dy) {
                    poe("rosto");
                } else if dx < testa * 0.55 && (testa * 0.42..testa * 0.95).contains(&dy) {
                    poe("queixo");
                }
            }
            if (p[0] - nariz.0[0]).abs() < testa * 0.85 && p[1] >= topo && p[1] < topo + testa * 0.55 {
                poe("cabeca");
            }
            if na_beira(x, y) {
                poe("aro");
            }
            // O que sobra ao lado do corpo, dos ombros para baixo, é capa ou manto.
            if p[1] > ombros[1] + tronco * 0.25 && p[1] < chao && !no_braco && membros.iter().all(|&(a, z, r)| { let (t, d) = ao_longo(p, a, z); !(-0.1..=1.1).contains(&t) || d.abs() > r }) && bracos.iter().all(|&(o, k, m)| [(o, k), (k, m)].iter().all(|&(a, z)| { let (t, d) = ao_longo(p, a, z); !(-0.15..=1.45).contains(&t) || d.abs() > alto * 0.055 })) {
                lados[(p[0] > ombros[0]) as usize].0.push(c);
            }
        }
    }
    if luz.is_empty() {
        return saida;
    }
    luz.sort_by(f32::total_cmp);
    // Foto escura: a parte mais clara do personagem sobe até o claro de um sprite.
    let ganho = if arte { Luz::Arte } else { Luz::Foto((0.78 / luz[luz.len() * 98 / 100].max(0.2)).clamp(1.0, 1.35)) };
    let cru = if arte { Luz::Arte } else { Luz::Foto(1.0) };
    let mut tons: BTreeMap<[i32; 3], usize> = BTreeMap::new();
    fora.iter().for_each(|c| *tons.entry(casa(c)).or_default() += 1);
    let fundo: HashSet<[i32; 3]> = tons.into_iter().filter(|(_, n)| n * 160 > fora.len()).map(|(c, _)| c).collect();
    for n in ["aro", "cabeca", "ombro", "mao", "pe"] {
        if let Some(v) = b.remove(n) {
            b.insert(n, v.sem_fundo(&fundo));
        }
    }
    let [e, d] = lados.map(|v| v.sem_fundo(&fundo));
    match (e.cor(ganho), d.cor(ganho)) {
        (Some(a), Some(c)) if dist(a.cor, c.cor) < 0.12 => {
            b.insert("lado", Balde([e.0, d.0].concat()));
        }
        // De um lado só, é capa ao vento se for grande; pequena, é arma ou cajado.
        (a, c) => {
            let area = |c: &Option<CorDaParte>| c.map_or(0, |c| c.area);
            let maior = if area(&a) >= area(&c) { e } else { d };
            if area(&a).max(area(&c)) * 10 > luz.len() {
                b.insert("lado", maior);
            }
        }
    }
    // Em sprite a máscara é exata, e a capa vista de frente é a tira de fora, dos dois lados das pernas. Se
    // a tira for da cor da roupa, é a barra dela.
    let crua = |b: &BTreeMap<&'static str, Balde>, n: &str| b.get(n).and_then(|v| v.cor(cru)).map(|c| oklab(c.cor));
    if arte {
        let roupa = [crua(&b, "coxa"), crua(&b, "peito"), crua(&b, "canela")];
        let mut tiras = [Balde::default(), Balde::default()];
        for y in (quadris[1].max(0.0) as usize..(chao.max(0.0) as usize).min(im.h)).filter(|y| on[y * im.w..(y + 1) * im.w].contains(&true)) {
            let cheia = |x: &usize| on[y * im.w + x] && !contorno(*x, y) && sombra != Some(im.rgb(*x, y));
            let tom = |x: usize| oklab(im.rgb(x, y));
            tiras[0].0.extend((0..im.w).filter(cheia).take(2).map(tom));
            tiras[1].0.extend((0..im.w).rev().filter(cheia).take(2).map(tom));
        }
        let livre = |v: &Balde| Balde(v.0.iter().filter(|c| roupa.iter().flatten().all(|r| !mesma_rampa(c, r))).copied().collect());
        let soltas = tiras.each_ref().map(livre);
        if let Some(c) = Balde([soltas[0].0.clone(), soltas[1].0.clone()].concat()).cor(cru).map(|c| oklab(c.cor)) {
            let desta = |v: &Balde| -> Vec<[f32; 3]> { v.0.iter().filter(|q| mesma_rampa(&c, q)).copied().collect() };
            let [e, d] = soltas.each_ref().map(desta);
            if e.len().min(d.len()) * 6 > tiras[0].0.len().max(tiras[1].0.len()) {
                b.insert("lado", Balde([e, d].concat()));
            }
        }
        // Roupa inteira, do peito à perna: o tom que cobre mais área é o da peça toda, não o do lado que se
        // vê na coxa.
        if let Some(r) = crua(&b, "coxa").filter(|r| ["peito", "braco", "antebraco"].iter().filter_map(|n| crua(&b, n)).any(|o| mesma_rampa(r, &o))) {
            b.insert("veste", Balde(abaixo.iter().filter(|c| mesma_rampa(&r, c)).copied().collect()));
        }
        // Cinto é uma faixa deitada que destoa do peito e da coxa. Em boneco cabeçudo a rede põe o quadril
        // alto demais, então vale a melhor faixa do meio do corpo.
        let (peito, coxa) = (crua(&b, "peito"), crua(&b, "coxa"));
        let (x0, x1) = ((ombros[0] - larg * 0.62).max(0.0) as usize, ((ombros[0] + larg * 0.62).max(0.0) as usize).min(im.w));
        let linha = |y: usize| -> Vec<[f32; 3]> { (x0..x1).filter(|&x| on[y * im.w + x]).map(|x| oklab(im.rgb(x, y))).filter(|c| [peito, coxa].iter().flatten().all(|o| !mesma_rampa(c, o))).collect() };
        let faixa = |y: usize| -> Option<Vec<[f32; 3]>> {
            let v = linha(y);
            let c = *v.iter().max_by_key(|c| v.iter().filter(|q| mesma_rampa(c, q)).count())?;
            Some(v.into_iter().filter(|q| mesma_rampa(&c, q)).collect::<Vec<_>>()).filter(|v| v.len() * 100 > (x1 - x0) * 55)
        };
        let ys = ((ombros[1] + tronco * 0.60).max(0.0) as usize)..((ombros[1] + tronco * 1.7).max(0.0) as usize).min(im.h);
        let cheias: Vec<(usize, Vec<[f32; 3]>)> = ys.filter_map(|y| Some((y, faixa(y)?))).collect();
        let grossa = ((alto * 0.09) as usize).max(2);
        // Faixa grossa demais é outra roupa.
        let grupos: Vec<&[(usize, Vec<[f32; 3]>)]> = cheias.chunk_by(|a, b| b.0 == a.0 + 1).filter(|g| g.len() <= grossa).collect();
        if let Some(g) = grupos.iter().max_by_key(|g| g.iter().map(|l| l.1.len()).sum::<usize>()) {
            b.insert("cintura", Balde(g.iter().flat_map(|l| l.1.clone()).collect()));
        }
    }
    for (n, v) in &b {
        // Cinto é o que destoa do que está em volta dele: a cor igual à do peito ou à da perna não conta.
        if matches!(*n, "cintura" | "bacia") {
            continue;
        }
        if let Some(c) = v.cor(ganho) {
            saida.insert(*n, c);
        }
    }
    if let Some(v) = b.get("cintura") {
        let (peito, coxa) = (crua(&b, "peito"), crua(&b, "coxa").or_else(|| crua(&b, "bacia")));
        let difere = Balde(v.0.iter().filter(|c| [peito, coxa].iter().flatten().all(|o| if arte { !mesma_rampa(c, o) } else { (c[1] - o[1]).hypot(c[2] - o[2]) + 0.35 * (c[0] - o[0]).abs() > 0.075 })).copied().collect());
        if let Some(c) = difere.cor(ganho).filter(|c| c.area * 12 > v.0.len()) {
            saida.insert("cintura", c);
        }
    }
    if arte {
        for c in saida.values_mut() {
            let eu = oklab(c.cor);
            let g: Vec<[f32; 3]> = todas.iter().filter(|q| mesma_rampa(&eu, q)).copied().collect();
            c.claro = if g.is_empty() { 1.0 } else { quantil(&g, 0, 0.97) };
        }
    }
    saida
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Boneco de cores chapadas, com sombra de um lado e fundo cinza.
    fn boneco() -> (Rgba, Vec<bool>, Vec<(String, f32, f32, f32)>) {
        let (w, h) = (200usize, 400usize);
        let mut im = Rgba::new(w, h);
        let mut on = vec![false; w * h];
        let mut caixa = |x0: usize, y0: usize, x1: usize, y1: usize, c: Rgb| {
            for y in y0..y1 {
                for x in x0..x1 {
                    // Metade da direita na sombra, e uma risca de brilho.
                    let k = if x > (x0 + x1) / 2 { 0.72 } else if x == x0 + 3 { 1.25 } else { 1.0 };
                    im.px[y * w + x] = [(c[0] as f32 * k).min(255.0) as u8, (c[1] as f32 * k).min(255.0) as u8, (c[2] as f32 * k).min(255.0) as u8, 255];
                    on[y * w + x] = true;
                }
            }
        };
        caixa(50, 90, 62, 330, [40, 110, 60]); // capa, dos dois lados
        caixa(138, 90, 150, 330, [40, 110, 60]);
        caixa(82, 20, 118, 45, [90, 50, 30]); // cabelo
        caixa(82, 45, 118, 78, [230, 180, 150]); // rosto
        caixa(72, 84, 128, 190, [60, 90, 170]); // túnica
        caixa(72, 176, 128, 188, [170, 40, 40]); // cinto
        caixa(62, 88, 74, 150, [60, 90, 170]);
        caixa(126, 88, 138, 150, [60, 90, 170]);
        caixa(58, 88, 78, 106, [150, 120, 50]); // ombreiras
        caixa(122, 88, 142, 106, [150, 120, 50]);
        caixa(62, 150, 74, 205, [120, 80, 45]); // luvas
        caixa(126, 150, 138, 205, [120, 80, 45]);
        caixa(74, 190, 98, 290, [70, 70, 78]); // calça
        caixa(102, 190, 126, 290, [70, 70, 78]);
        caixa(74, 290, 98, 372, [110, 66, 36]); // botas
        caixa(102, 290, 126, 372, [110, 66, 36]);
        im.px.iter_mut().zip(&on).filter(|(_, o)| !**o).for_each(|(p, _)| *p = [150, 150, 150, 255]);
        let j = [("nariz", 100.0, 60.0), ("olho_esq", 108.0, 52.0), ("olho_dir", 92.0, 52.0), ("ombro_esq", 128.0, 96.0), ("ombro_dir", 72.0, 96.0), ("cotovelo_esq", 132.0, 140.0), ("cotovelo_dir", 68.0, 140.0), ("pulso_esq", 132.0, 184.0), ("pulso_dir", 68.0, 184.0), ("quadril_esq", 114.0, 190.0), ("quadril_dir", 86.0, 190.0), ("joelho_esq", 114.0, 275.0), ("joelho_dir", 86.0, 275.0), ("tornozelo_esq", 114.0, 352.0), ("tornozelo_dir", 86.0, 352.0)];
        (im, on, j.iter().map(|q| (q.0.to_string(), q.1, q.2, 0.9)).collect())
    }

    #[test]
    fn cada_parte_sai_com_a_sua_cor() {
        let (im, on, j) = boneco();
        let c = cores(&im, &on, &j, false);
        // A luz sobe um pouco e a cor firma, mas o matiz é o da peça.
        for (n, quer) in [("peito", [60, 90, 170]), ("coxa", [70, 70, 78]), ("canela", [110, 66, 36]), ("pe", [110, 66, 36]), ("mao", [120, 80, 45]), ("rosto", [230, 180, 150]), ("cabeca", [90, 50, 30]), ("cintura", [170, 40, 40]), ("lado", [40, 110, 60]), ("ombro", [150, 120, 50]), ("braco", [60, 90, 170])] {
            let v = c.get(n).unwrap_or_else(|| panic!("faltou {n}: {c:?}")).cor;
            assert!(dist(v, quer) < 0.10, "{n}: {v:?}, a peça é {quer:?}");
        }
    }

    #[test]
    fn sem_cinto_a_cintura_nao_inventa_cor() {
        let (mut im, on, j) = boneco();
        for y in 176..188 {
            for x in 72..128 {
                im.px[y * 200 + x] = im.px[(y - 20) * 200 + x];
            }
        }
        assert_eq!(cores(&im, &on, &j, false).get("cintura"), None);
        // Fundo que vazou para dentro da máscara, em volta da cabeça, não vira a cor do cabelo.
        let (im, mut on, j) = boneco();
        (18..40).for_each(|y| (60..140).for_each(|x| on[y * 200 + x] = true));
        assert!(dist(cores(&im, &on, &j, false)["cabeca"].cor, [90, 50, 30]) < 0.10);
        // Sem as juntas do corpo não há o que medir.
        assert!(cores(&im, &on, &j[..3], false).is_empty());
    }

    #[test]
    fn foto_de_meio_corpo_so_nao_diz_a_cor_das_pernas() {
        // A mesma figura cortada logo abaixo do quadril: a rede chuta joelho e tornozelo na borda de baixo.
        let (im, on, j) = boneco();
        let h = 215;
        let meio = Rgba { w: im.w, h, px: im.px[..im.w * h].to_vec() };
        let j: Vec<_> = j.into_iter().map(|(n, x, y, c)| if y > h as f32 { (n, x, h as f32 - 2.0, 0.09) } else { (n, x, y, c) }).collect();
        let c = cores(&meio, &on[..im.w * h], &j, false);
        for (n, quer) in [("peito", [60, 90, 170]), ("cintura", [170, 40, 40]), ("rosto", [230, 180, 150]), ("cabeca", [90, 50, 30]), ("lado", [40, 110, 60])] {
            let v = c.get(n).unwrap_or_else(|| panic!("faltou {n}: {c:?}")).cor;
            assert!(dist(v, quer) < 0.10, "{n}: {v:?}, a peça é {quer:?}");
        }
        assert!(["coxa", "canela", "pe"].iter().all(|n| !c.contains_key(n)), "{c:?}");
    }
}
