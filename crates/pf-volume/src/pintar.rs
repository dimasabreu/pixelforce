//! Da malha ao pixel: z-buffer em subpixels, sombra projetada, luz pontual do fogo, tom por
//! degraus de rampa, voto por célula, contorno seletivo e limpeza. Nunca mistura cores.

use crate::malha::{Cor, Grade};
use crate::modelo::{Forma, Textura};
use crate::VolOpt;
use pf_core::{Palette, Sprite, N4, N8};
use glam::Mat3;
use pf_motion::Vec3;
use rayon::prelude::*;
use std::cell::RefCell;

const SS: usize = 4;
pub const VAZIO: u16 = u16::MAX;

#[derive(Clone)]
pub struct Tela {
    pub w: usize,
    pub h: usize,
    /// Pixel onde cai a origem do mundo (chão, entre os pés).
    pub ox: f32,
    pub oy: f32,
}

/// Memória de trabalho reaproveitada entre quadros: alocar e zerar tudo custava mais que desenhar.
/// Guardada sempre limpa: `sombra` e `z` no mínimo, `forma` vazia.
#[derive(Default)]
struct Mesa {
    sombra: Vec<f32>,
    forma: Vec<u16>,
    z: Vec<f32>,
    n: Vec<Vec3>,
    l: Vec<Vec3>,
    /// Clareia ou escurece pela textura (centésimos).
    tom: Vec<i8>,
}
thread_local! {
    // Pilha, e não uma mesa só: o rayon pode começar outro quadro na mesma linha de execução.
    static MESAS: RefCell<Vec<Mesa>> = const { RefCell::new(Vec::new()) };
}

/// Retângulo [x0, y0, x1, y1], com as pontas incluídas.
pub(crate) type Janela = [i32; 4];

fn limites(q: &[Vec3], j: &Janela, r: &mut Janela) {
    for p in q {
        *r = [r[0].min((p.x.floor() as i32).max(j[0])), r[1].min((p.y.floor() as i32).max(j[1])), r[2].max((p.x.ceil() as i32).min(j[2])), r[3].max((p.y.ceil() as i32).min(j[3]))];
    }
}

fn apagar<T: Copy>(v: &mut [T], w: usize, r: &Janela, x: T) {
    if r[0] <= r[2] {
        (r[1]..=r[3]).for_each(|y| v[y as usize * w + r[0] as usize..=y as usize * w + r[2] as usize].fill(x));
    }
}

/// Percorre os triângulos de uma malha já projetada. `f(indice, z, pesos, [ids], triângulo)`.
pub(crate) fn varrer(w: usize, jan: &Janela, q: &[Vec3], g: &Grade, mut f: impl FnMut(usize, f32, [f32; 3], [usize; 3], usize)) {
    let mut um = |t: [usize; 3], k: usize| {
        let (p0, p1, p2) = (q[t[0]], q[t[1]], q[t[2]]);
        let area = (p1.x - p0.x) * (p2.y - p0.y) - (p2.x - p0.x) * (p1.y - p0.y);
        if area.abs() < 1e-7 {
            return;
        }
        let x0 = p0.x.min(p1.x).min(p2.x).floor().max(jan[0] as f32) as i32;
        let x1 = (p0.x.max(p1.x).max(p2.x).ceil() as i32).min(jan[2]);
        let y0 = p0.y.min(p1.y).min(p2.y).floor().max(jan[1] as f32) as i32;
        let y1 = (p0.y.max(p1.y).max(p2.y).ceil() as i32).min(jan[3]);
        let inv = 1.0 / area;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let w1 = ((px - p0.x) * (p2.y - p0.y) - (p2.x - p0.x) * (py - p0.y)) * inv;
                let w2 = ((p1.x - p0.x) * (py - p0.y) - (px - p0.x) * (p1.y - p0.y)) * inv;
                let w0 = 1.0 - w1 - w2;
                if w0 < -1e-4 || w1 < -1e-4 || w2 < -1e-4 {
                    continue;
                }
                f(y as usize * w + x as usize, w0 * p0.z + w1 * p1.z + w2 * p2.z, [w0, w1, w2], t, k);
            }
        }
    };
    if let Some(l) = &g.tri {
        l.iter().enumerate().for_each(|(k, t)| um(t.map(|i| i as usize), k));
        return;
    }
    let mu = if g.volta { g.nu } else { g.nu - 1 };
    for v in 0..g.nv - 1 {
        for u in 0..mu {
            let (a, b) = (v * g.nu + u, v * g.nu + (u + 1) % g.nu);
            let (c, d) = (a + g.nu, b + g.nu);
            // Numa grade pintada por triângulo (`Cor::Tri`), cada quadrado tem os seus dois.
            um([a, b, c], 2 * (v * mu + u));
            um([b, d, c], 2 * (v * mu + u) + 1);
        }
    }
}

/// Pano visto de perfil continua com a grossura de um pixel, e mostra só a beirada mais próxima: abaixo disso ele
/// sairia picado e com as cores da frente, da barra e do avesso misturadas numa linha só.
fn engrossar(q: &mut [Vec3], n: &mut [Vec3], loc: &mut [Vec3], nu: usize) {
    // Com menos que isto, ao passar de uma coluna para a outra nenhuma das duas ficaria com meio pixel.
    let minimo = SS as f32 * 1.3;
    let meio: Vec<Vec3> = q.chunks(nu).map(|l| l.iter().sum::<Vec3>() / nu as f32).collect();
    let mut face = |v: usize, k: usize| {
        let r = v * nu..(v + 1) * nu;
        let media = n[r.clone()].iter().map(|&n| if n.z < 0.0 { -n } else { n }).sum::<Vec3>().normalize_or(Vec3::Z);
        n[r.clone()].fill(media);
        let beira = loc[v * nu + k];
        loc[r].fill(beira);
    };
    let lados: Vec<Vec3> = (0..meio.len()).map(|v| { let d = meio[(v + 1).min(meio.len() - 1)] - meio[v.max(1) - 1]; Vec3::new(-d.y, d.x, 0.0).normalize_or(Vec3::X) }).collect();
    // Todas as linhas abrem para o mesmo lado: trocando de uma para outra, a fita sairia torcida, com um vão.
    let vai = if q.chunks(nu).zip(&lados).map(|(l, &d)| (l[nu - 1] - l[0]).dot(d)).sum::<f32>() >= 0.0 { minimo } else { -minimo };
    for (v, (linha, &lado)) in q.chunks_mut(nu).zip(&lados).enumerate() {
        let (a, b) = linha.iter().map(|p| p.dot(lado)).fold((f32::MAX, f32::MIN), |(a, b), d| (a.min(d), b.max(d)));
        if b - a < minimo {
            face(v, if linha[0].z > linha[nu - 1].z { 0 } else { nu - 1 });
            for (u, p) in linha.iter_mut().enumerate() {
                *p += lado * ((a + b) * 0.5 + (u as f32 / (nu - 1) as f32 - 0.5) * vai - p.dot(lado));
            }
        }
    }
}

/// Luz pontual (fogo na mão), já no espaço da câmera e em pixels.
pub struct Ponto {
    pub p: Vec3,
    pub rampa: usize,
    pub alcance: f32,
    pub forca: f32,
}

pub struct Quadro {
    pub sprite: Sprite,
    /// Profundidade por pixel (maior = mais perto da câmera).
    pub z: Vec<f32>,
    /// Forma que venceu em cada pixel (`VAZIO` onde não há nada).
    pub dono: Vec<u16>,
}

fn base_luz(l: Vec3) -> (Vec3, Vec3) {
    let r = l.cross(Vec3::Y).normalize_or(Vec3::X);
    (r, l.cross(r))
}

/// `foco`: só interessa o desenho em volta destas grades (índices em `grades`); o resto pode sair incompleto.
#[allow(clippy::too_many_arguments)]
pub fn quadro(formas: &[Forma], grades: &[&Grade], cam: Mat3, tela: &Tela, pal: &Palette, opt: &VolOpt, pontos: &[Ponto], contorno: Option<usize>, foco: Option<&dyn Fn(usize) -> bool>) -> Quadro {
    let s = SS as f32;
    let (w, h) = (tela.w * SS, tela.h * SS);
    let cheia: Janela = [0, 0, w as i32 - 1, h as i32 - 1];
    let nada: Janela = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
    let l = opt.luz.direcao();
    let (lr, lu) = base_luz(l);
    // Mapa de sombra: 2 amostras por pixel, visto da luz.
    const LS: f32 = 2.0;
    let raio = (tela.w.max(tela.h) as f32 * 1.5) as i32;
    let lado = (raio as f32 * 2.0 * LS) as usize;
    let mut am = MESAS.with_borrow_mut(|m| m.pop()).unwrap_or_default();
    if am.sombra.len() < lado * lado {
        am.sombra.resize(lado * lado, f32::MIN);
    }
    if am.forma.len() < w * h {
        am.forma.resize(w * h, VAZIO);
        am.z.resize(w * h, f32::MIN);
        am.n.resize(w * h, Vec3::Z);
        am.l.resize(w * h, Vec3::ZERO);
        am.tom.resize(w * h, 0);
    }
    let (mut suja_l, mut suja) = (nada, nada);
    let na_tela = |c: &Vec3| Vec3::new((c.x + tela.ox) * s, (tela.oy - c.y) * s, c.z);
    // Margem de 9 pixels: oclusão alcança 3, a limpeza mais 3, e sobra.
    let jan = foco.map_or(cheia, |f| {
        let mut r = nada;
        for (_, g) in grades.iter().enumerate().filter(|(i, _)| f(*i)) {
            limites(&g.p.iter().map(|&p| na_tela(&(cam * p))).collect::<Vec<_>>(), &cheia, &mut r);
        }
        let m = 9 * SS as i32;
        // Alinha à grade de pixels para nenhuma célula ficar pela metade.
        let a = |v: i32| v.div_euclid(SS as i32) * SS as i32;
        if r[0] > r[2] { r } else { [a(r[0] - m).max(0), a(r[1] - m).max(0), (a(r[2] + m) + SS as i32 - 1).min(cheia[2]), (a(r[3] + m) + SS as i32 - 1).min(cheia[3])] }
    });
    let meio = Vec3::new(0.0, tela.oy * 0.5, 0.0);
    let na_luz = |c: Vec3| { let d = c - meio; Vec3::new((d.dot(lr) + raio as f32) * LS, (d.dot(lu) + raio as f32) * LS, d.dot(l)) };
    for g in grades {
        let c: Vec<Vec3> = g.p.iter().map(|&p| cam * p).collect();
        let q: Vec<Vec3> = c.iter().map(|&c| na_luz(c)).collect();
        let toda: Janela = [0, 0, lado as i32 - 1, lado as i32 - 1];
        limites(&q, &toda, &mut suja_l);
        varrer(lado, &toda, &q, g, |i, z, _, _, _| {
            if z > am.sombra[i] {
                am.sombra[i] = z;
            }
        });
        if formas[g.forma].oculta {
            continue;
        }
        let mut tela_q: Vec<Vec3> = c.iter().map(na_tela).collect();
        let mut n: Vec<Vec3> = g.n.iter().map(|&n| cam * n).collect();
        let liso = formas[g.forma].liso;
        if liso > 0.0 {
            n.iter_mut().for_each(|n| *n = n.lerp(Vec3::Z, liso).normalize_or(Vec3::Z));
        }
        let mut loc = std::borrow::Cow::from(&g.l);
        if g.dois_lados && !g.volta && g.tri.is_none() {
            engrossar(&mut tela_q, &mut n, loc.to_mut(), g.nu);
        }
        let mut minha = nada;
        limites(&tela_q, &jan, &mut minha);
        if minha[0] > minha[2] || minha[1] > minha[3] {
            continue;
        }
        suja = [suja[0].min(minha[0]), suja[1].min(minha[1]), suja[2].max(minha[2]), suja[3].max(minha[3])];
        // Peças finas ganham um triz de prioridade para não sumirem atrás do tecido que tocam.
        let bias = if formas[g.forma].fino { 0.6 } else { formas[g.forma].frente };
        // Malha importada: o avesso vem da face, porque a normal suavizada engana na silhueta.
        let costas: Vec<bool> = g.tri.iter().flat_map(|l| l.iter()).map(|t| {
            let [a, b, d] = t.map(|i| i as usize);
            let f = (c[b] - c[a]).cross(c[d] - c[a]);
            (if f.dot(n[a] + n[b] + n[d]) < 0.0 { -f.z } else { f.z }) < 0.0
        }).collect();
        // Pano das costas visto por fora: a perna e a barra da saia logo atrás dele não aparecem por um triz.
        let capa = formas[g.forma].tipo == "pano" && formas[g.forma].caminho.last().is_some_and(|q| q[2] < 0.0);
        varrer(w, &jan, &tela_q, g, |i, z, b, t, k| {
            let bias = if capa { bias + 2.2 * (2.0 * (n[t[0]].z * b[0] + n[t[1]].z * b[1] + n[t[2]].z * b[2])).clamp(0.0, 1.0) } else { bias };
            if z + bias > am.z[i] {
                let (mut forma, mut tom) = (g.forma as u16, 0);
                if let Some(c) = &g.cor {
                    let (id, tt) = match c {
                        Cor::Mapa { m, uv } => m.em(uv[t[0]] * b[0] + uv[t[1]] * b[1] + uv[t[2]] * b[2]),
                        Cor::Tri(v) => v[k],
                    };
                    if id == u8::MAX {
                        return; // recorte transparente da textura
                    }
                    forma += id as u16;
                    tom = tt;
                }
                am.z[i] = z + bias;
                am.forma[i] = forma;
                am.tom[i] = tom;
                let mut nn = (n[t[0]] * b[0] + n[t[1]] * b[1] + n[t[2]] * b[2]).normalize_or(Vec3::Z);
                if g.tri.is_some() {
                    let av = costas[k];
                    nn = if av { -nn } else { nn };
                    nn.z = nn.z.max(0.0);
                    am.n[i] = nn.normalize_or(Vec3::Z);
                    am.l[i] = Vec3::Z * if av { -2000.0 } else { 0.0 };
                    return;
                }
                let mut ll = loc[t[0]] * b[0] + loc[t[1]] * b[1] + loc[t[2]] * b[2];
                if nn.z < 0.0 && g.dois_lados {
                    // Avesso do tecido: marca com z local deslocado, para escurecer.
                    nn = -nn;
                    ll.z -= 2000.0;
                }
                am.n[i] = nn;
                am.l[i] = ll;
            }
        });
    }
    // Origem do desenho repetido de cada peça: anda com ela em pixels inteiros.
    let mut origem = vec![[0i32; 2]; formas.len()];
    for g in grades.iter().filter(|g| formas[g.forma].textura.is_some()) {
        let c = g.p.iter().map(|&p| na_tela(&(cam * p))).sum::<Vec3>() / g.p.len().max(1) as f32 / SS as f32;
        origem[g.forma] = [c.x.round() as i32, c.y.round() as i32];
    }
    let sombreado = |p: Vec3, n: Vec3| -> f32 {
        // Média de 4 leituras vizinhas (0..1), com folga na direção da normal.
        let q = na_luz(p + n * 0.9);
        let mut f = 0.0;
        for (dx, dy) in [(-0.6, -0.6), (0.6, -0.6), (-0.6, 0.6), (0.6, 0.6)] {
            let (x, y) = ((q.x + dx) as i32, (q.y + dy) as i32);
            if x >= 0 && y >= 0 && x < lado as i32 && y < lado as i32 && am.sombra[y as usize * lado + x as usize] > q.z + 1.1 {
                f += 0.25;
            }
        }
        f
    };
    // Resolve cada pixel nativo: forma vencedora e tom médio dela.
    #[derive(Clone, Copy)]
    struct Cel {
        forma: u16,
        t: f32,
        z: f32,
        n: Vec3,
        fixo: u8,
        quente: f32,
        rampa_q: usize,
        orla: bool,
        avesso: bool,
    }
    let vazio = Cel { forma: VAZIO, t: 0.0, z: f32::MIN, n: Vec3::Z, fixo: 0, quente: 0.0, rampa_q: 0, orla: false, avesso: false };
    // Células da área tocada; fora dela não há nada.
    let ss = SS as i32;
    let (cx, cy) = (suja[0].min(cheia[2]) / ss, suja[1].min(cheia[3]) / ss);
    let (cw, ch) = if suja[0] > suja[2] { (0, 0) } else { ((suja[2] / ss - cx + 1) as usize, (suja[3] / ss - cy + 1) as usize) };
    let cel: Vec<Cel> = (0..cw * ch)
        .into_par_iter()
        .with_min_len(2048)
        .map(|i| {
            let (x, y) = (i % cw + cx as usize, i / cw + cy as usize);
            let mut votos: [(u16, f32, u32); 6] = [(VAZIO, 0.0, 0); 6];
            let mut cheio = 0;
            for sy in 0..SS {
                for sx in 0..SS {
                    let k = (y * SS + sy) * w + x * SS + sx;
                    let f = am.forma[k];
                    if f == VAZIO {
                        continue;
                    }
                    cheio += 1;
                    // Peça vestida ganha com menos área que o corpo: não abre fresta na emenda.
                    let fo = &formas[f as usize];
                    let peso = if fo.fino { 2.0 } else if fo.frente > 0.0 { 1.7 } else { 1.0 };
                    for v in votos.iter_mut() {
                        if v.0 == f || v.0 == VAZIO {
                            *v = (f, v.1 + peso, v.2 + 1);
                            break;
                        }
                    }
                }
            }
            let win = votos.iter().filter(|v| v.0 != VAZIO).max_by(|a, b| a.1.total_cmp(&b.1));
            let Some(&(f, _, qt)) = win else { return vazio };
            let fm = &formas[f as usize];
            if cheio < if fm.fino { 5 } else { 8 } {
                return vazio;
            }
            let mut c = Cel { forma: f, z: 0.0, ..vazio };
            let (mut tn, mut or, mut av) = (Vec3::ZERO, 0, 0);
            let mut dec = [0u8; 16];
            let mut nd = 0;
            for sy in 0..SS {
                for sx in 0..SS {
                    let k = (y * SS + sy) * w + x * SS + sx;
                    if am.forma[k] != f {
                        continue;
                    }
                    let (n, mut loc, z) = (am.n[k], am.l[k], am.z[k]);
                    let p = Vec3::new((x * SS + sx) as f32 / s + 0.125 - tela.ox, tela.oy - (y * SS + sy) as f32 / s - 0.125, z);
                    let costas = loc.z < -900.0;
                    if costas {
                        loc.z += 2000.0;
                    }
                    let ndl = n.dot(l);
                    let lum = ndl.max(0.0) * (1.0 - opt.sombra * sombreado(p, n));
                    let mut t = 0.10 + 0.17 * (0.5 + 0.5 * n.y) + (0.10 + opt.preenche) * n.z.max(0.0) + 0.62 * lum;
                    if fm.metal > 0.0 {
                        let hv = (l + Vec3::Z).normalize();
                        let e = n.dot(hv).max(0.0);
                        // Metal: contraste alto, faixa refletida e brilho pontual.
                        let faixa = 0.10 * (n.y * 7.0 + n.x * 3.0).sin();
                        t += fm.metal * (-0.10 + faixa + 0.55 * e.powf(18.0) + 0.12 * (ndl.max(0.0) - 0.4));
                    }
                    if costas {
                        t = t * 0.62 + 0.03;
                    }
                    c.t += t + fm.tom + am.tom[k] as f32 * 0.01;
                    c.z += z;
                    tn += n;
                    av += costas as u32;
                    if let Some((_, larg)) = &fm.orla {
                        let na_orla = match fm.tipo.as_str() {
                            "pano" => loc.z - loc.x.abs() < *larg || loc.y < *larg,
                            "tubo" => loc.y < larg.abs(),
                            _ => loc.y < *larg,
                        } || fm.textura.as_ref().is_some_and(|x| match x.tipo.as_str() {
                            "listras" => (loc.y / x.passo.max(1.0)).rem_euclid(2.0) >= 1.0,
                            // Um risco fino a cada passo, torto como faixa enrolada.
                            "faixas" => (loc.y + 0.35 * loc.x).rem_euclid(x.passo.max(2.0)) < 0.95,
                            // Riscos que afinam da lateral para o meio, como os do tigre.
                            "tigre" => {
                                let p = x.passo.max(3.0);
                                let k = (loc.y + 0.30 * loc.x.abs()) / p;
                                let lado = if (k.floor() as i32).rem_euclid(2) == 0 { loc.x } else { -loc.x };
                                k.rem_euclid(1.0) * p < (p * 0.36).max(1.0) * (0.75 + 0.5 * (lado / p).clamp(-1.0, 1.0))
                            }
                            _ => false,
                        });
                        or += na_orla as u32;
                    }
                    if let (Some(d), false) = (&fm.decalque, costas) {
                        if loc.z > 0.0 {
                            let gw = d.grade.iter().map(|l| l.len()).max().unwrap_or(0) as f32;
                            let u = (loc.x - d.em[0] + gw * 0.5).floor() as i32;
                            let v = (d.grade.len() as f32 * 0.5 - (loc.y - d.em[1])).floor() as i32;
                            if v >= 0 && (v as usize) < d.grade.len() && u >= 0 {
                                if let Some(q) = d.grade[v as usize].as_bytes().get(u as usize).and_then(|b| (*b as char).to_digit(36)) {
                                    dec[nd] = q as u8;
                                    nd += 1;
                                }
                            }
                        }
                    }
                    for pt in pontos {
                        let d = pt.p - p;
                        let r = d.length();
                        let k = (1.0 - r / pt.alcance).max(0.0) * (0.35 + 0.65 * n.dot(d / r.max(0.1))).max(0.0) * pt.forca;
                        if k > 0.0 {
                            c.quente += k;
                            c.rampa_q = pt.rampa;
                        }
                    }
                }
            }
            let q = qt as f32;
            c.t /= q;
            c.z /= q;
            c.quente /= q;
            c.n = tn.normalize_or(Vec3::Z);
            c.orla = or * 2 >= qt;
            c.avesso = av * 2 > qt;
            if nd * 2 >= qt as usize {
                // Cor mais votada do decalque.
                c.fixo = (0..nd).map(|i| dec[i]).max_by_key(|&v| dec[..nd].iter().filter(|&&o| o == v).count()).unwrap_or(0);
            }
            c
        })
        .collect();
    // Devolve a mesa limpa: só o que foi tocado precisa voltar ao zero.
    apagar(&mut am.sombra, lado, &suja_l, f32::MIN);
    apagar(&mut am.forma, w, &suja, VAZIO);
    apagar(&mut am.z, w, &suja, f32::MIN);
    MESAS.with_borrow_mut(|m| m.push(am));
    let em = |x: i32, y: i32| -> &Cel { if x < cx || y < cy || x >= cx + cw as i32 || y >= cy + ch as i32 { &vazio } else { &cel[(y - cy) as usize * cw + (x - cx) as usize] } };
    let ids: Vec<usize> = formas.iter().map(|f| pal.ramps.iter().position(|r| r.name == f.rampa).unwrap_or(0)).collect();
    let orlas: Vec<usize> = formas.iter().map(|f| f.orla.as_ref().and_then(|o| pal.ramps.iter().position(|r| r.name == o.0)).unwrap_or(0)).collect();
    let mut out = Sprite::new(tela.w, tela.h);
    let mut firme = vec![false; out.px.len()];
    let mut linha = vec![false; out.px.len()];
    // Cor que cada pixel na cor do contorno teria aberto, e o quanto ele olha para a luz.
    let mut aberto = vec![(0u8, 0.0f32); out.px.len()];
    let traco = contorno.and_then(|o| pal.ramps[o].idx.first().copied());
    let (xf, yf) = (cx + cw as i32, cy + ch as i32);
    // O que a mão segura leva a linha por fora, no fim. Para o corpo, a arma atrás dele é fundo: ele fecha o contorno.
    let na_mao = |c: &Cel| c.forma != VAZIO && formas[c.forma as usize].por_fora;
    let corpo = |x: i32, y: i32| { let c = em(x, y); c.forma != VAZIO && !na_mao(c) };
    let cheio = |c: &Cel, x: i32, y: i32| { let q = em(x, y); q.forma != VAZIO && !(na_mao(q) && q.z < c.z) };
    let na_borda = |x: i32, y: i32| { let c = em(x, y); corpo(x, y) && N4.iter().any(|&(dx, dy)| !cheio(c, x + dx, y + dy)) };
    let fio = if opt.traco.borda { tiras([cx, cy, xf, yf], &corpo, &|x, y| na_borda(x, y) && !formas[em(x, y).forma as usize].fino) } else { vec![] };
    for y in cy..yf {
        for x in cx..xf {
            let i = y as usize * tela.w + x as usize;
            let c = em(x, y);
            if c.forma == VAZIO {
                continue;
            }
            // Oclusão: vizinhos bem à frente escurecem (mais ainda os que estão do lado da luz).
            let mut ao = 0.0;
            for (dx, dy, pw) in [(-1, 0, 1.0), (1, 0, 0.7), (0, -1, 1.3), (0, 1, 0.5), (-2, -1, 0.7), (1, -2, 0.7), (-1, -2, 0.7), (0, -3, 0.5), (2, 1, 0.3), (-2, 1, 0.3)] {
                let q = em(x + dx, y + dy);
                if q.forma != VAZIO {
                    ao += ((q.z - c.z - 0.8) / 3.0).clamp(0.0, 1.0) * pw;
                }
            }
            let mut t = c.t - 0.055 * ao;
            let borda = opt.traco.borda && na_borda(x, y);
            // Numa tira fina, só o lado da sombra fecha; o outro mostra a cor da peça.
            let olha = if borda { N4.iter().filter(|&&(dx, dy)| !cheio(c, x + dx, y + dy)).map(|&(dx, dy)| dx as f32 * l.x - dy as f32 * l.y).sum::<f32>() } else { 0.0 };
            let aberta = borda && fio[(y - cy) as usize * cw + (x - cx) as usize] && olha > -0.01;
            // Degrau de profundidade entre peças: linha escura do lado de trás.
            // Em item, onde o degrau é pequeno, a subida da própria face não conta: tampo de moeda visto de cima.
            let subida = |dx: i32, dy: i32| {
                let (a, q, b) = (em(x - dx, y - dy), em(x + dx, y + dy), em(x + 2 * dx, y + 2 * dy));
                if opt.traco.borda || q.forma != c.forma {
                    return 0.0;
                }
                let antes = if a.forma == c.forma { c.z - a.z } else { 0.0 };
                let depois = if b.forma == c.forma { b.z - q.z } else { 0.0 };
                antes.max(depois).max((c.n.y * dy as f32 - c.n.x * dx as f32) / c.n.z.max(0.25)).max(0.0)
            };
            let atras = N4.iter().any(|&(dx, dy)| { let q = em(x + dx, y + dy); q.forma != VAZIO && q.z > c.z + opt.traco.degrau + subida(dx, dy) });
            let rp = if c.orla { orlas[c.forma as usize] } else { ids[c.forma as usize] };
            let fm = &formas[c.forma as usize];
            if c.fixo > 0 && !borda {
                // Decalque acompanha a luz em até um degrau.
                let d = if atras || t < 0.20 { -1 } else { 0 };
                out.px[i] = pal.shift(c.fixo, None, d);
                firme[i] = true;
                continue;
            }
            t += c.quente * 0.55;
            let quente = c.quente > 0.30 && t > 0.34 && !c.avesso;
            let r = &pal.ramps[if quente { c.rampa_q } else { rp }].idx;
            let m = r.len() as f32;
            let mut k = (t * m).floor().clamp(0.0, m - 1.0) as i32;
            if atras && !fm.fino {
                k = (k - 1).max(0).min(1);
            } else if let Some(tx) = fm.textura.as_ref().filter(|_| !borda && k >= 2) {
                k = (k + relevo(tx, x - origem[c.forma as usize][0], y - origem[c.forma as usize][1])).clamp(1, r.len() as i32 - 1);
            } else if borda {
                // Contorno: fecha no escuro; do lado iluminado fica um tom acima.
                let luzinha = c.n.dot(l) > 0.62 && t > 0.62;
                k = if luzinha { (k - 2).max(1).min(r.len() as i32 - 1) } else { 0 };
                if fm.fino {
                    k = ((t * m) as i32 - 1).clamp(0, r.len() as i32 - 1);
                } else if aberta {
                    k = ((t * m) as i32).clamp(visivel(r, pal), r.len() as i32 - 1);
                }
            }
            linha[i] = borda && k == 0;
            let fecho = traco.unwrap_or(r[0]);
            // A linha entre peças abre por último: só se a borda não bastar.
            if linha[i] || (atras && r[k as usize] == fecho) {
                aberto[i] = (r[((t * m) as i32).clamp(visivel(r, pal), r.len() as i32 - 1) as usize], if linha[i] { olha + t * 0.1 } else { t * 0.1 - 9.0 });
            }
            // Sombra na cor do contorno vira mancha: some a forma e some a linha.
            while !borda && !atras && r[k as usize] == fecho && k < r.len() as i32 - 2 {
                k += 1;
            }
            out.px[i] = if linha[i] { fecho } else { r[k as usize] };
            firme[i] = fm.fino || aberta || (fm.textura.is_some() && !borda);
        }
    }
    if opt.traco.borda {
        reabrir([cx, cy, xf, yf], tela.w, &|x, y| em(x, y).forma, &aberto, &mut out, &mut linha, &mut firme);
    }
    if opt.traco.limpa {
        limpar(&mut out, &firme, &linha, pal, [cx, cy, xf - 1, yf - 1]);
    }
    let mut z = vec![f32::MIN; out.px.len()];
    let mut dono = vec![VAZIO; out.px.len()];
    for y in cy..yf {
        for x in cx..xf {
            let i = y as usize * tela.w + x as usize;
            let c = em(x, y);
            z[i] = c.z;
            if out.px[i] != 0 {
                // Furo tapado na limpeza: pertence a quem está em volta.
                dono[i] = if c.forma != VAZIO { c.forma } else { N4.iter().map(|&(dx, dy)| em(x + dx, y + dy).forma).find(|&f| f != VAZIO).unwrap_or(VAZIO) };
            }
        }
    }
    let mut q = Quadro { sprite: out, z, dono };
    riscar(&mut q, formas, pal, [cx, cy, xf, yf]);
    contornar(&mut q, formas, pal, traco, [cx - 1, cy - 1, xf + 1, yf + 1]);
    q
}

/// Linha escura de um pixel em volta do que a mão segura, do lado de fora: no vazio e por cima do corpo que está
/// atrás. A mão que segura fica sem ela. `j`: x0, y0 e os fins (fora).
fn contornar(q: &mut Quadro, formas: &[Forma], pal: &Palette, traco: Option<u8>, j: Janela) {
    if !formas.iter().any(|f| f.por_fora) {
        return;
    }
    let (w, h) = (q.sprite.w as i32, q.sprite.h as i32);
    let dono = |x: i32, y: i32| if x < 0 || y < 0 || x >= w || y >= h || q.sprite.px[(y * w + x) as usize] == 0 { None } else { formas.get(q.dono[(y * w + x) as usize] as usize) };
    let mut linha = vec![];
    for y in j[1].max(0)..j[3].min(h) {
        for x in j[0].max(0)..j[2].min(w) {
            let meu = dono(x, y);
            if meu.is_some_and(|f| f.por_fora) {
                continue;
            }
            let i = (y * w + x) as usize;
            let vizinhos = N4.iter().filter(|&&(dx, dy)| dono(x + dx, y + dy).is_some_and(|f| f.por_fora)).map(|&(dx, dy)| ((y + dy) * w + x + dx) as usize);
            let Some(k) = vizinhos.max_by(|&a, &b| q.z[a].total_cmp(&q.z[b])) else { continue };
            let f = &formas[q.dono[k] as usize];
            if let Some(m) = meu {
                let lado = |f: &Forma| f.ossos.last().map_or(' ', |o| o.chars().last().unwrap_or(' '));
                let segura = m.ossos.iter().any(|o| o.starts_with("hand") || o.starts_with("forearm")) && lado(m) == lado(f);
                if segura || q.z[k] < q.z[i] + 1.0 {
                    continue;
                }
            }
            let Some(c) = traco.or_else(|| pal.ramps.iter().find(|r| r.name == f.rampa).and_then(|r| r.idx.first().copied())) else { continue };
            linha.push((i, c, q.dono[k], q.z[k]));
        }
    }
    for (i, c, d, z) in linha {
        (q.sprite.px[i], q.dono[i], q.z[i]) = (c, d, z);
    }
}

/// Cabo, haste e corda de até dois pixels: a luz medida em cada pixel sairia trançada, e a de cada quadro, piscando.
/// Levam um tom só, o da cor pedida, e a linha de um pixel não dobra nos degraus. O pano visto de perfil também é
/// uma linha.
fn riscar(q: &mut Quadro, formas: &[Forma], pal: &Palette, j: Janela) {
    let (w, h) = (q.sprite.w as i32, q.sprite.h as i32);
    let cabo = |f: &Forma| f.fino && f.tipo == "tubo" && f.caminho.len() >= 2 && f.perfil.iter().all(|p| p[1].max(p[2]) <= 1.3);
    for (f, fm) in formas.iter().enumerate().filter(|(_, f)| cabo(f) || f.tipo == "pano") {
        let Some(r) = pal.ramps.iter().find(|r| r.name == fm.rampa) else { continue };
        let pano = fm.tipo == "pano";
        let meus: Vec<usize> = (j[1]..j[3]).flat_map(|y| (j[0]..j[2]).map(move |x| (y * w + x) as usize)).filter(|&i| q.dono[i] == f as u16 && (pano || r.idx.contains(&q.sprite.px[i]))).collect();
        if !pano {
            meus.iter().for_each(|&i| q.sprite.px[i] = r.idx[r.idx.len().saturating_sub(2)]);
        }
        // Canto de um degrau: os dois vizinhos já se tocam na diagonal.
        for i in meus {
            let (x, y) = (i as i32 % w, i as i32 / w);
            let tem = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && q.sprite.px[(y * w + x) as usize] != 0;
            let dela = |x: i32, y: i32| tem(x, y) && q.dono[(y * w + x) as usize] == f as u16;
            let sobra = [(1, 1), (1, -1), (-1, 1), (-1, -1)].iter().any(|&(dx, dy)| dela(x + dx, y) && dela(x, y + dy) && !tem(x - dx, y) && !tem(x, y - dy) && !tem(x + dx, y + dy));
            if sobra {
                (q.sprite.px[i], q.dono[i], q.z[i]) = (0, VAZIO, f32::MIN);
            }
        }
    }
}

/// Marca as tiras de 1 ou 2 px: bordas sem nenhum pixel de miolo encostado, em trechos de 5 px ou mais.
/// Ponta de chapéu e canto de ombro são curtos demais para contar. `j`: x0, y0 e os fins (fora).
fn tiras(j: Janela, cheio: &dyn Fn(i32, i32) -> bool, borda: &dyn Fn(i32, i32) -> bool) -> Vec<bool> {
    let (w, h) = ((j[2] - j[0]) as usize, (j[3] - j[1]) as usize);
    let so: Vec<bool> = (0..w * h)
        .map(|i| {
            let (x, y) = (j[0] + (i % w) as i32, j[1] + (i / w) as i32);
            borda(x, y) && !N8.iter().any(|&(dx, dy)| cheio(x + dx, y + dy) && !borda(x + dx, y + dy))
        })
        .collect();
    let mut out = vec![false; w * h];
    let mut visto = vec![false; w * h];
    for i in 0..w * h {
        if !so[i] || visto[i] {
            continue;
        }
        let mut grupo = vec![i];
        visto[i] = true;
        let mut n = 0;
        while n < grupo.len() {
            let (x, y) = ((grupo[n] % w) as i32, (grupo[n] / w) as i32);
            for &(dx, dy) in N8.iter() {
                let (a, b) = (x + dx, y + dy);
                if a >= 0 && b >= 0 && a < w as i32 && b < h as i32 {
                    let k = b as usize * w + a as usize;
                    if so[k] && !visto[k] {
                        visto[k] = true;
                        grupo.push(k);
                    }
                }
            }
            n += 1;
        }
        if grupo.len() >= 5 {
            grupo.into_iter().for_each(|k| out[k] = true);
        }
    }
    out
}

/// Parte pequena que fechou quase toda em contorno, como o braço fino dobrado do lado da sombra: a metade que
/// olha para a luz volta a mostrar a cor. `aberto`: a cor de cada pixel sem o contorno e o quanto olha para a luz.
fn reabrir(j: Janela, w: usize, forma: &dyn Fn(i32, i32) -> u16, aberto: &[(u8, f32)], out: &mut Sprite, linha: &mut [bool], firme: &mut [bool]) {
    let mut visto = vec![false; out.px.len()];
    for y in j[1]..j[3] {
        for x in j[0]..j[2] {
            let f = forma(x, y);
            if f == VAZIO || visto[y as usize * w + x as usize] {
                continue;
            }
            visto[y as usize * w + x as usize] = true;
            let mut grupo = vec![(x, y)];
            let mut n = 0;
            while n < grupo.len() {
                let (a, b) = grupo[n];
                n += 1;
                for &(dx, dy) in N8.iter() {
                    let (p, q) = (a + dx, b + dy);
                    if p >= j[0] && q >= j[1] && p < j[2] && q < j[3] && forma(p, q) == f && !std::mem::replace(&mut visto[q as usize * w + p as usize], true) {
                        grupo.push((p, q));
                    }
                }
            }
            let i = |p: &(i32, i32)| p.1 as usize * w + p.0 as usize;
            let mut so: Vec<usize> = grupo.iter().map(i).filter(|&k| aberto[k].0 != 0).collect();
            let encosta = grupo.iter().filter(|p| N4.iter().any(|&(dx, dy)| { let q = forma(p.0 + dx, p.1 + dy); q != VAZIO && q != f })).count();
            // Antes do limite que reprova (4/5): a limpeza ainda apara um ou dois pixels de cor.
            if grupo.len() < 6 || so.len() * 10 < grupo.len() * 7 || encosta * 5 > grupo.len() * 2 {
                continue;
            }
            so.sort_by(|&a, &b| aberto[b].1.total_cmp(&aberto[a].1).then(a.cmp(&b)));
            let abre = (grupo.len() - so.len()..grupo.len() / 2).len();
            for k in so.into_iter().take(abre) {
                (out.px[k], linha[k], firme[k]) = (aberto[k].0, false, true);
            }
        }
    }
}

/// Primeiro degrau da rampa que se distingue do contorno a olho nu.
fn visivel(r: &[u8], pal: &Palette) -> i32 {
    let l0 = pal.luma(r[0]);
    (1..r.len()).find(|&k| pal.luma(r[k]) - l0 >= 0.13).unwrap_or(1).min(r.len().saturating_sub(2)).max(r.len().min(2) - 1) as i32
}

/// Degraus de tom do desenho repetido em (x, y), contados da origem da peça.
fn relevo(t: &Textura, x: i32, y: i32) -> i32 {
    let p = (t.passo.round() as i32).max(2);
    match t.tipo.as_str() {
        // Argolas pequenas: xadrez. Maiores: fileiras deslocadas de meio passo.
        "malha" if p == 2 => -(x + y).rem_euclid(2),
        "malha" => {
            let l = y.div_euclid(p - 1);
            let c = (x + l.rem_euclid(2) * (p / 2)).rem_euclid(p);
            -((c == 0 || (y.rem_euclid(p - 1) == 0 && c != p / 2)) as i32)
        }
        "escama" => {
            let h = (p * 3 / 4).max(2);
            let c = (x + y.div_euclid(h).rem_euclid(2) * (p / 2)).rem_euclid(p);
            let fundo = y.rem_euclid(h) == h - 1;
            if fundo == (c != 0) { -1 } else { (c == 1 && y.rem_euclid(h) == 0) as i32 }
        }
        "pelo" => match (x * 5 + y.div_euclid(3) * 3).rem_euclid(p + 2) { 0 => -1, 2 => 1, _ => 0 },
        _ => 0,
    }
}

/// Junta pixels soltos ao grupo vizinho e apara cantos de um pixel. O contorno (`linha`) não conta como
/// grupo para o miolo: num braço de 3 px ele cercaria a única coluna de pele e a apagaria.
fn limpar(s: &mut Sprite, firme: &[bool], linha: &[bool], pal: &Palette, j: Janela) {
    // A claridade de cada cor é cara de calcular: uma vez por paleta, não por pixel.
    let luma: Vec<f32> = (0..=u8::MAX).map(|i| if (i as usize) < pal.colors.len() { pal.luma(i) } else { 0.0 }).collect();
    for volta in 0..3 {
        let a = s.clone();
        for y in j[1]..=j[3] {
            for x in j[0]..=j[2] {
                let i = y as usize * s.w + x as usize;
                let v = a.px[i];
                if firme[i] {
                    continue;
                }
                let mut viz: Vec<u8> = N8.iter().map(|&(dx, dy)| a.get(x + dx, y + dy)).filter(|&q| q != 0).collect();
                if v == 0 {
                    if N4.iter().all(|&(dx, dy)| a.opaque(x + dx, y + dy)) {
                        s.px[i] = comum(&viz, &luma, viz[0]).0;
                    }
                    continue;
                }
                if viz.len() <= 1 {
                    s.px[i] = 0;
                    continue;
                }
                if !linha[i] {
                    viz = N8.iter().filter(|&&(dx, dy)| a.opaque(x + dx, y + dy) && !linha[(y + dy) as usize * s.w + (x + dx) as usize]).map(|&(dx, dy)| a.get(x + dx, y + dy)).collect();
                    if viz.is_empty() {
                        continue;
                    }
                }
                let iguais4 = N4.iter().filter(|&&(dx, dy)| a.get(x + dx, y + dy) == v).count();
                let iguais = viz.iter().filter(|&&q| q == v).count();
                let (c, n) = comum(&viz, &luma, v);
                if iguais == 0 || (iguais4 == 0 && iguais <= 1 && n >= 3) || (volta == 0 && iguais4 <= 1 && n >= 5 && c != v) {
                    s.px[i] = c;
                }
            }
        }
    }
}

fn comum(v: &[u8], luma: &[f32], p: u8) -> (u8, usize) {
    let l = luma[p as usize];
    v.iter()
        .map(|&q| (q, v.iter().filter(|&&o| o == q).count()))
        .max_by(|a, b| a.1.cmp(&b.1).then((luma[b.0 as usize] - l).abs().total_cmp(&(luma[a.0 as usize] - l).abs())))
        .unwrap_or((p, 0))
}
