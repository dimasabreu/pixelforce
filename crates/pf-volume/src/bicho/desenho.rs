//! Da cena ao sprite: projeta o corpo em cada direção, pinta, e só então põe olhos e riscos, que são
//! pixels inteiros no lugar que o giro manda.

use super::corpo::{fundir, malhas, pecas, posar, Esqueleto, Junta, Olhar, Peca, Pose};
use super::mover::{cena, Cena, MovOpt};
use super::{conferir, planos, Bicho, Olho};
use crate::criar::{cor, paleta};
use crate::malha::Grade;
use crate::modelo::{v3, Forma};
use crate::pintar::{self, Quadro, Tela, VAZIO};
use crate::rosto::Defeito;
use crate::{tinta, VolOpt};
use glam::Mat3;
use pf_core::dither::hash;
use pf_core::{Anim, AnimEvent, Frame, Palette, Rect, Res, Sprite, N4};
use pf_motion::{Quat, Vec3};
use rayon::prelude::*;
use serde_json::json;

#[derive(Clone, Copy, Debug)]
pub struct BichoOpt {
    pub vol: VolOpt,
    pub quadros: Option<usize>,
    pub exagero: f32,
    /// Desenha a sombra no chão. No retrato e no cenário, quem compõe é que sabe onde está o chão.
    pub sombra: bool,
}
impl Default for BichoOpt {
    fn default() -> Self {
        BichoOpt { vol: VolOpt { sombra: 0.55, preenche: 0.28, ..Default::default() }, quadros: None, exagero: 1.0, sombra: true }
    }
}

/// Ordem em que as ações saem.
const ORDEM: [&str; 16] = ["idle", "walk", "trot", "run", "jump", "fly", "attack", "attack_2", "cast", "howl", "roar", "eat", "sleep", "hide", "hurt", "death"];

impl Bicho {
    /// As ações que ele tem, na ordem de um jogo: parado, andar, golpes, dano, morte.
    pub fn em_ordem(&self) -> Vec<String> {
        let mut l: Vec<String> = self.acoes.keys().cloned().collect();
        l.sort_by_key(|a| (ORDEM.iter().position(|o| o == a).unwrap_or(ORDEM.len() - 2), a.clone()));
        l
    }
}

/// Cores do olho, por índice de paleta.
struct Tintas {
    escuro: u8,
    branco: u8,
    /// Do escuro ao claro, por papel de cor.
    iris: Vec<(String, [u8; 3])>,
    sombra: u8,
    /// O que cada cor vira no quadro do impacto.
    clarao: [u8; 256],
}

fn cores(b: &Bicho) -> Res<(Palette, Tintas)> {
    // Só entram as cores que alguma parte usa, na ordem em que aparecem, e a do que ele cospe ou lança.
    let mut usa: Vec<(String, pf_core::Rgb, f32)> = vec![];
    let das_partes = b.partes.iter().flat_map(|p| std::iter::once((&p.cor, p.brilho)).chain(p.zonas.iter().map(move |z| (&z.cor, p.brilho))));
    for (c, br) in das_partes.filter(|x| !x.0.is_empty()).chain(b.cores.keys().filter(|c| b.lanca(c)).map(|c| (c, 0.0))) {
        if !usa.iter().any(|u| &u.0 == c) {
            usa.push((c.clone(), cor(&b.cores[c])?, br));
        }
    }
    // Olhos e riscos usam três tons; quem já tem rampa no corpo, só o olho repete.
    let mut finas: Vec<(&String, [pf_core::Rgb; 3])> = vec![];
    for (c, risco) in b.olhos.iter().map(|o| (&o.cor, false)).chain(b.riscos.iter().map(|r| (&r.cor, true))).filter(|c| !c.0.is_empty()) {
        if !finas.iter().any(|f| f.0 == c) && !(risco && usa.iter().any(|u| &u.0 == c)) {
            let r = tinta::rampa(cor(&b.cores[c])?, 5, 0.0);
            finas.push((c, [r[1], r[3], r[4]]));
        }
    }
    // Enquanto passar do limite, tons vizinhos de cores parecidas viram um só.
    let mut junta = 0.022;
    loop {
        let (pal, t) = tingida(&usa, &finas, if b.altura < 22.0 { 4 } else { 5 }, junta)?;
        if pal.len() <= MAX_CORES || junta > 0.06 {
            return Ok((pal.com_trama(b.partes.iter().filter(|q| q.textura.is_some()).map(|q| q.cor.as_str())), t));
        }
        junta += 0.006;
    }
}

/// Cores de uma criatura, contando o transparente.
pub const MAX_CORES: usize = 32;

fn tingida(usa: &[(String, pf_core::Rgb, f32)], finas: &[(&String, [pf_core::Rgb; 3])], tons: usize, junta: f32) -> Res<(Palette, Tintas)> {
    let (colors, ramps) = paleta(usa, tons, junta, 1.0);
    let mut pal = Palette::from_json(&json!({"colors": colors, "ramps": ramps}))?;
    let iris = finas.iter().map(|(n, r)| ((*n).clone(), r.map(|c| pal.ensure(c, junta.min(0.03) * 0.9)))).collect();
    // O contorno mais escuro do próprio bicho serve de pálpebra e pupila.
    let base = usa.iter().flat_map(|u| pal.ramp(&u.0)).filter_map(|r| r.idx.first().copied()).min_by(|&a, &b| pal.luma(a).total_cmp(&pal.luma(b))).unwrap_or(1);
    let escuro = if pal.luma(base) < 0.30 { base } else { pal.ensure([34, 28, 44], 0.05) };
    let branco = pal.ensure([250, 250, 244], 0.04);
    let sombra = pal.ensure([0x3a, 0x3d, 0x52], 0.0);
    let clarao = pal.clarao();
    Ok((pal, Tintas { escuro, branco, iris, sombra, clarao }))
}

/// O que faz sombra, como limites no chão (x0, x1, z0, z1): o tronco num só, ou a serpente gomo a gomo.
fn pegada(b: &Bicho, e: &Esqueleto, o: &[Junta], pcs: &[Peca], gs: &[(usize, Grade)]) -> Vec<[f32; 4]> {
    if b.plano == "serpente" {
        let r = b.med("raio") * 1.25 * b.altura;
        return e.cadeia("corpo").into_iter().chain(e.cadeia("pescoco")).map(|i| { let c = (o[i].a + o[i].b) * 0.5; [c.x - r, c.x + r, c.z - r, c.z + r] }).collect();
    }
    let tronco = |p: &Peca| p.p.tipo != "pontas" && p.p.tremula == 0.0 && matches!(e.nos[p.ossos[0].0].nome.as_str(), "tronco" | "peito" | "garupa" | "base" | "corpo" | "ventre" | "abdome" | "raiz");
    let r = gs.iter().filter(|g| pcs.get(g.0).is_some_and(tronco)).fold([f32::MAX, f32::MIN, f32::MAX, f32::MIN], |r, (_, g)| no_chao(g, r));
    let k = 0.16 * b.altura;
    vec![if r[0] > r[1] { [-k, k, -k, k] } else { r }]
}

/// Alarga os limites `r` no chão até caber a malha.
fn no_chao(g: &Grade, r: [f32; 4]) -> [f32; 4] {
    g.p.iter().fold(r, |r, p| [r[0].min(p.x), r[1].max(p.x), r[2].min(p.z), r[3].max(p.z)])
}

/// Os quadros de uma ação já resolvidos em malhas, antes de escolher a câmera.
struct Rolo {
    cena: Cena,
    juntas: Vec<Vec<Junta>>,
    grades: Vec<Vec<(usize, Grade)>>,
    /// Limites no chão do que faz sombra, por quadro.
    pegadas: Vec<Vec<[f32; 4]>>,
}

/// Cores do que se solta do corpo, na ordem das formas depois das do corpo.
fn soltas(c: &Cena) -> Vec<String> {
    let mut l: Vec<String> = c.quadros.iter().flat_map(|q| &q.soltos).map(|s| s.cor.clone()).collect();
    l.sort();
    l.dedup();
    l
}

fn rolar(b: &Bicho, e: &Esqueleto, cena: Cena, pcs: &[Peca], base_solto: usize) -> Rolo {
    let funde: Vec<bool> = pcs.iter().map(|p| p.p.funde && !p.p.solta).collect();
    let cores = soltas(&cena);
    let n = cena.quadros.len();
    let juntas: Vec<Vec<Junta>> = cena.quadros.iter().map(|p| posar(e, p)).collect();
    let grades: Vec<Vec<(usize, Grade)>> = (0..n)
        .into_par_iter()
        .map(|f| {
            let cai = cena.quadros[f].cai;
            let antes = if f > 0 { Some(&juntas[f - 1]) } else if cena.ciclo { Some(&juntas[n - 1]) } else { None };
            let (mut l, mut campos) = (vec![], vec![]);
            for (i, pc) in pcs.iter().enumerate() {
                let (g, c) = malhas(b, e, pc, &juntas[f], antes.map(|a| a.as_slice()), cena.quadros[f].fase);
                l.extend(g.into_iter().map(|g| (i, g)));
                campos.extend(c.map(|c| (i, c)));
            }
            fundir(&mut l, &campos, &funde);
            if cai > 0.0 {
                l.iter_mut().for_each(|(i, g)| desabar(g, *i, cai, b.altura));
            }
            for s in &cena.quadros[f].soltos {
                l.push((usize::MAX, gota(base_solto + cores.iter().position(|x| x == &s.cor).unwrap_or(0), s.p, s.r)));
            }
            l
        })
        .collect();
    let mut pegadas: Vec<Vec<[f32; 4]>> = grades
        .iter()
        .zip(&juntas)
        .zip(&cena.quadros)
        .map(|((g, o), p)| if p.cai > 0.5 { g.iter().map(|g| no_chao(&g.1, [f32::MAX, f32::MIN, f32::MAX, f32::MIN])).collect() } else { pegada(b, e, o, pcs, g) })
        .collect();
    if cena.ciclo && !matches!(b.plano.as_str(), "gosma" | "serpente" | "bau") {
        // No ciclo a sombra não respira com o tronco.
        let t = pegadas.iter().flatten().fold([f32::MAX, f32::MIN, f32::MAX, f32::MIN], |a, r| [a[0].min(r[0]), a[1].max(r[1]), a[2].min(r[2]), a[3].max(r[3])]);
        pegadas.iter_mut().for_each(|r| *r = vec![t]);
    }
    Rolo { cena, juntas, grades, pegadas }
}

/// Uma ação em cada direção pedida, com os defeitos achados em cada uma.
pub fn animar_bicho(b: &Bicho, acao: &str, giros: &[f32], o: &BichoOpt) -> Res<(Vec<(Anim, Vec<Defeito>)>, Palette)> {
    let b = &b.normal()?;
    let k = b.altura;
    let e = planos::esqueleto(b);
    let (pcs, mut formas) = pecas(b, &e, acao);
    let (pal, tintas) = cores(b)?;
    let base_solto = formas.len();
    // Visto pela direita ou pela esquerda, ele cai com as patas para quem olha.
    let lado = |g: f32| if g < 0.0 { 1.0 } else { -1.0f32 };
    let rolos: Vec<(f32, Rolo)> = [1.0f32, -1.0]
        .into_iter()
        .filter(|l| giros.iter().any(|&g| lado(g) == *l))
        .map(|l| Ok((l, rolar(b, &e, cena(b, &e, acao, &MovOpt { quadros: o.quadros, exagero: o.exagero, lado: l })?, &pcs, base_solto))))
        .collect::<Res<_>>()?;
    for c in soltas(&rolos[0].1.cena) {
        formas.push(Forma { nome: "respingo".into(), tipo: "malha".into(), rampa: c, solta: true, quina: 2.0, tampa: [1.0; 2], ..Default::default() });
    }
    let partes = crate::inteiro::Partes::novas(&formas, &pal, None, &|i| !formas[i].solta, &|_| None);
    let mut perna = vec![None; formas.len()];
    for pc in &pcs {
        let i = e.pernas.iter().position(|l| l.ossos.contains(&pc.ossos[0].0));
        perna[pc.forma..=pc.forma + pc.p.zonas.len()].fill(i);
    }
    // Em bicho grande a própria curva do corpo passa de 3 px de fundura, e não é emenda.
    let lab: Vec<[f32; 3]> = (0..=u8::MAX).map(|i| pf_core::color::oklab(pal.rgb(i))).collect();
    let mut opt = o.vol;
    opt.traco.degrau = opt.traco.degrau.max(0.11 * k);
    let feitas = giros
        .par_iter()
        .map(|&giro| -> Res<(Anim, Vec<Defeito>)> {
            let Some((_, Rolo { cena: c, juntas, grades, pegadas })) = rolos.iter().find(|r| r.0 == lado(giro)) else { return Err("direção sem cena".into()) };
            let n = c.quadros.len();
            let vista = |g: f32| Mat3::from_rotation_x(opt.pitch.to_radians()) * Mat3::from_rotation_y(g.to_radians());
            let cam = vista(giro);
            // Num corpo redondo o giro só se lê pelo rosto: girado por inteiro, ele sairia pela borda.
            let cam_rosto = if giro.abs() < 120.0 { vista(giro * b.medidas.get("rosto").unwrap_or(&1.0)) } else { cam };
            let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            for g in grades.iter().flatten() {
                for &p in &g.1.p {
                    let c = cam * p;
                    lo = lo.min(c);
                    hi = hi.max(c);
                }
            }
            for r in pegadas.iter().flatten() {
                for (x, z) in [(r[0], r[2]), (r[0], r[3]), (r[1], r[2]), (r[1], r[3])] {
                    let c = cam * Vec3::new(x * 1.3, 0.0, z * 1.3);
                    (lo, hi) = (lo.min(c), hi.max(c));
                }
            }
            let (ox, oy) = ((-lo.x).ceil() + 4.0, hi.y.ceil() + 4.0);
            let tela = Tela { w: (hi.x + ox).ceil() as usize + 4, h: (oy - lo.y).ceil() as usize + 4, ox, oy };
            if tela.w > 1400 || tela.h > 1400 {
                return Err(format!("quadro de {}x{} px: reduza a altura", tela.w, tela.h));
            }
            // O lado de lá fica um pouco mais escuro: as patas não se confundem. Pata de inseto é fina, e
            // escurecida demais viraria só contorno.
            let (sg, cg) = giro.to_radians().sin_cos();
            let longe = if b.plano == "artropode" { -0.05 } else { -0.13 };
            let mut deste = formas.clone();
            for pc in &pcs {
                let i = pc.ossos[0].0;
                let perna = e.pernas.iter().find(|l| l.ossos.contains(&i));
                let d = if let Some(l) = perna { ((-l.pe.x * sg + l.pe.z * cg * 0.5) / k * 0.45).clamp(longe, 0.0) } else if e.nos[i].nome.starts_with("asa") { (-pc.lado * sg * 0.10).min(0.0) } else { 0.0 };
                deste[pc.forma..=pc.forma + pc.p.zonas.len()].iter_mut().for_each(|f| f.tom += d);
            }
            let (frames, achados): (Vec<Sprite>, Vec<conferir::Achado>) = (0..n)
                .into_par_iter()
                .map(|f| {
                    let ps = &c.quadros[f];
                    let gs: Vec<&Grade> = grades[f].iter().map(|g| &g.1).collect();
                    let mut q = pintar::quadro(&deste, &gs, cam, &tela, &pal, &opt, &[], None, None);
                    arrematar(&mut q, &lab);
                    // Quem se desfaz ou desaba deixa de ser um corpo inteiro de propósito.
                    let quebras = if ps.some > 0.0 || ps.cai > 0.0 { vec![] } else { crate::inteiro::quadro(&q, &partes, giro) };
                    lustrar(&pcs, &grades[f], &mut q, cam, &tela, opt.luz.direcao(), k, tintas.branco);
                    let mut olhos = None;
                    // As marcas moram no osso, e a peça que caiu já não está nele.
                    if ps.cai < 0.08 {
                        riscar(b, &e, &juntas[f], acao, &mut q, cam_rosto, &tela, &pal, &tintas);
                        let vistos = carimbar(b, &e, &juntas[f], ps, &mut q, cam_rosto, &tela, &tintas, &lab);
                        olhos = (ps.olhar == Olhar::Aberto).then_some(vistos);
                    }
                    desfazer(&mut q, ps);
                    let a = conferir::Achado::novo(&q, quebras, olhos, &perna, e.pernas.len());
                    if c.eventos.iter().any(|x| x.0 == f && x.1 == "clarao") {
                        q.sprite.trocar(&tintas.clarao);
                    }
                    pegadas[f].iter().filter(|_| o.sombra).for_each(|r| sombrear(&mut q.sprite, r, cam, &tela, tintas.sombra, k));
                    (q.sprite, a)
                })
                .unzip();
            let defeitos = conferir::resumir(&conferir::Vista { b, e: &e, acao, giro, cena: c, juntas, formas: &formas }, &achados);
            let bb = frames.iter().filter_map(|f| f.bbox()).reduce(|a, b| a.union(&b)).ok_or("bicho vazio")?;
            let r = Rect { x0: bb.x0 - 1, y0: bb.y0 - 1, x1: bb.x1 + 1, y1: bb.y1 + 1 };
            let events = c
                .eventos
                .iter()
                .filter(|x| x.0 < n)
                .map(|(f, nome, osso)| {
                    let p = cam * e.osso(osso).map_or(Vec3::ZERO, |i| juntas[*f][i].b);
                    AnimEvent { frame: *f, name: nome.clone(), x: (p.x + tela.ox).round() as i32 - r.x0, y: (tela.oy - p.y).round() as i32 - r.y0 }
                })
                .collect();
            let a = Anim {
                name: acao.into(),
                frames: frames.iter().zip(&c.quadros).map(|(s, q)| Frame { sprite: s.crop(r), ms: q.ms }).collect(),
                looped: c.ciclo,
                events,
                pivot: (tela.ox as i32 - r.x0, tela.oy as i32 - r.y0),
                speed_px_s: c.vel,
                source: c.origem.clone(),
            };
            Ok((a, defeitos))
        })
        .collect::<Res<Vec<_>>>()?;
    Ok((feitas, pal))
}

/// A peça `i` se solta do corpo e cai: as de baixo primeiro, cada uma um pouco para o seu lado, até o chão.
fn desabar(g: &mut Grade, i: usize, t: f32, k: f32) {
    let (lo, hi) = g.p.iter().fold((Vec3::MAX, Vec3::MIN), |a, &p| (a.0.min(p), a.1.max(p)));
    let (c, sorte) = ((lo + hi) * 0.5, |j: i32| hash(i as i32, j, 41) - 0.5);
    let u = (t * 1.6 - (c.y / k).clamp(0.0, 1.2) * 0.5).clamp(0.0, 1.0);
    let q = Quat::from_euler(glam::EulerRot::XZY, sorte(1) * 2.4 * u, sorte(2) * 2.4 * u, 0.0);
    g.p.iter_mut().for_each(|p| *p = c + q * (*p - c));
    g.n.iter_mut().for_each(|n| *n = q * *n);
    // Cai acelerando e só para quando a parte mais baixa encosta.
    let baixo = g.p.iter().map(|p| p.y).fold(f32::MAX, f32::min);
    let d = Vec3::new(c.x * 0.45 + sorte(3) * 0.30 * k, 0.0, c.z * 0.45 + sorte(4) * 0.30 * k) * u - Vec3::Y * baixo * u * u;
    g.p.iter_mut().for_each(|p| *p += d);
}

/// Bolinha solta no ar.
fn gota(forma: usize, p: Vec3, r: f32) -> Grade {
    let (nu, nv) = (10, 7);
    let n: Vec<Vec3> = (0..nu * nv)
        .map(|i| {
            let (b, a) = (((i / nu) as f32 / (nv - 1) as f32 - 0.5) * std::f32::consts::PI, (i % nu) as f32 / nu as f32 * std::f32::consts::TAU);
            Vec3::new(a.cos() * b.cos(), b.sin(), a.sin() * b.cos())
        })
        .collect();
    Grade { forma, nu, nv, volta: true, p: n.iter().map(|&n| p + n * r).collect(), l: vec![Vec3::ZERO; nu * nv], n, dois_lados: false, tri: None, cor: None }
}

/// Sombra elíptica no chão, no tamanho do corpo e girada com ele.
fn sombrear(s: &mut Sprite, r: &[f32; 4], cam: Mat3, tela: &Tela, cor: u8, k: f32) {
    // Um pouco maior que o tronco, e nunca um risco.
    let (a, b) = (((r[1] - r[0]) * 0.55).max(0.08 * k), ((r[3] - r[2]) * 0.51).max(0.08 * k));
    let (ex, ez) = (cam * Vec3::X, cam * Vec3::Z);
    let c = cam * Vec3::new((r[0] + r[1]) * 0.5, 0.0, (r[2] + r[3]) * 0.5);
    let (cx, cy) = (c.x + tela.ox, tela.oy - c.y);
    let (ux, uy, vx, vy) = (ex.x, -ex.y, ez.x, -ez.y);
    let det = ux * vy - vx * uy;
    // Câmera de nível: o chão é uma linha, e só a largura aparente importa.
    let largo = ((a * ux).powi(2) + (b * vx).powi(2)).sqrt();
    let nivel = det.abs() < 0.05;
    let alcance = a.max(b) as i32 + 2;
    for y in cy as i32 - alcance..=cy as i32 + alcance {
        for x in cx as i32 - alcance..=cx as i32 + alcance {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let dentro = if nivel {
                (dx / largo).powi(2) + (dy / (largo * 0.12).max(1.0)).powi(2) <= 1.0
            } else {
                ((dx * vy - vx * dy) / det / a).powi(2) + ((ux * dy - dx * uy) / det / b).powi(2) <= 1.0
            };
            if dentro && !s.opaque(x, y) {
                s.set(x, y, cor);
            }
        }
    }
}

/// Acabamento: o ponto sem nenhum vizinho da sua cor entra na cor mais parecida em volta, e a silhueta perde a
/// verruga e a falha de 1 px no meio de um trecho reto. `lab`: cada cor da paleta em Oklab.
fn arrematar(q: &mut Quadro, lab: &[[f32; 3]]) {
    use pf_core::color::dist_lab;
    let (w, h) = (q.sprite.w as i32, q.sprite.h as i32);
    let s = &mut q.sprite;
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            let cheio = |dx: i32, dy: i32| s.opaque(x + dx, y + dy);
            let em_volta = N4.iter().filter(|d| cheio(d.0, d.1)).count();
            let (dx, dy) = *N4.iter().find(|d| cheio(d.0, d.1) != (em_volta == 3)).unwrap_or(&(0, 0));
            // Os vizinhos do lado, do mesmo lado que `d`: cheios sob a verruga, vazios sobre a falha rasa. Fresta
            // funda, como o vão entre duas patas, não é falha.
            let ombros = [-1, 1].iter().filter(|&&k| cheio(dx + dy * k, dy + dx * k)).count();
            if s.px[i] != 0 && em_volta == 1 && ombros == 2 {
                // Verruga: some, e a linha de fora passa para o pixel de baixo dela.
                let j = ((y + dy) * w + x + dx) as usize;
                (s.px[j], s.px[i], q.dono[i]) = (s.px[i], 0, VAZIO);
            } else if s.px[i] == 0 && em_volta == 3 && ombros == 0 {
                // Falha: fecha com a cor do lado, e o fundo dela deixa de ser borda.
                let dentro = s.get(x - 2 * dx, y - 2 * dy);
                let j = ((y - dy) * w + x - dx) as usize;
                (s.px[i], q.dono[i], q.z[i]) = (s.get(x + dy, y + dx), q.dono[j], q.z[j]);
                if dentro != 0 {
                    s.px[j] = dentro;
                }
            }
        }
    }
    for y in 0..h {
        for x in 0..w {
            let p = s.get(x, y);
            let viz = pf_core::N8.map(|(dx, dy)| s.get(x + dx, y + dy));
            if p == 0 || viz.contains(&p) {
                continue;
            }
            let eu = lab[p as usize];
            // Ponto claro cercado de escuro é brilho ou dente: fica.
            if eu[0] > 0.8 && viz.iter().all(|&v| v != 0 && eu[0] > lab[v as usize][0] + 0.05) {
                continue;
            }
            if let Some(&c) = viz.iter().filter(|&&v| v != 0).min_by(|&&a, &&b| dist_lab(eu, lab[a as usize]).total_cmp(&dist_lab(eu, lab[b as usize]))) {
                s.set(x, y, c);
            }
        }
    }
}

/// O corpo se desfaz de baixo para cima, em pedaços, e os olhos somem por último.
fn desfazer(q: &mut Quadro, p: &Pose) {
    if p.some <= 0.0 {
        return;
    }
    let Some(b) = q.sprite.bbox() else { return };
    let w = q.sprite.w as i32;
    for y in b.y0..b.y1 {
        let t = (b.y1 - y) as f32 / b.h().max(1) as f32;
        for x in b.x0..b.x1 {
            // Pedaços de 2×2: nada de chuvisco de 1 px.
            if t < p.some * 1.35 - 0.35 * hash(x.div_euclid(2), y.div_euclid(2), 5) {
                let i = (y * w + x) as usize;
                q.sprite.px[i] = 0;
                q.dono[i] = VAZIO;
            }
        }
    }
}

const NADA: u8 = 0;
const ESC: u8 = 1;
const I0: u8 = 2;
const I1: u8 = 3;
const I2: u8 = 4;
const BRI: u8 = 5;

/// Desenho do olho em símbolos, linha a linha. `dentro`: o canto do focinho fica na primeira coluna.
fn figura(tipo: &str, w: i32, h: i32, dentro: bool, olhar: Olhar) -> (i32, Vec<u8>) {
    let (w, h) = (w.max(1), h.max(1));
    if olhar == Olhar::Fechado {
        // Fechado: um risco na altura do meio do olho.
        let mut f = vec![NADA; (w * h) as usize];
        (0..w).for_each(|x| f[((h / 2) * w + x) as usize] = ESC);
        return (h, f);
    }
    let em = |x: i32| if dentro { x } else { w - 1 - x };
    match tipo {
        "redondo" => {
            let mut f = vec![ESC; (w * h) as usize];
            if w >= 4 && h >= 4 {
                for (x, y) in [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)] {
                    f[(y * w + x) as usize] = NADA;
                }
            }
            if w >= 3 && h >= 3 {
                (1..w - 1).for_each(|x| f[((h - 1) * w + x) as usize] = I0);
            }
            if w >= 2 {
                f[(if h >= 4 { w } else { 0 } + (w >= 4) as i32) as usize] = BRI;
            }
            (h, f)
        }
        "brasa" => {
            // Do branco no miolo à cor na beirada; o grande perde os cantos.
            let mut f = vec![I1; (w * h) as usize];
            for y in 0..h {
                for x in 0..w {
                    let borda = |v: i32, n: i32| if n < 3 { 1 } else { v.min(n - 1 - v) };
                    let (d, canto) = (borda(x, w).min(borda(y, h)), w >= 4 && h >= 4 && (x == 0 || x == w - 1) && (y == 0 || y == h - 1));
                    f[(y * w + x) as usize] = if canto { NADA } else if d == 0 || w * h < 9 && y > 0 { I1 } else if w * h < 9 || w.min(h) >= 5 && d == 1 { I2 } else { BRI };
                }
            }
            (h, f)
        }
        "composto" => {
            let mut f = vec![I0; (w * h) as usize];
            (0..w).for_each(|x| f[x as usize] = I1);
            f[(w > 2) as usize] = BRI;
            (h, f)
        }
        "vazio" => {
            let mut f = vec![ESC; (w * h) as usize];
            let (x, y) = ((w - 1) / 2, h / 2);
            f[(y * w + x) as usize] = I2;
            if w >= 4 {
                f[(y * w + x + 1) as usize] = I2;
                f[((y - 1) * w + x) as usize] = I1;
            }
            (h, f)
        }
        // Fera e fenda grandes: a pálpebra cai em diagonal para o focinho e a pupila aparece.
        _ if w >= 3 && h >= 5 => {
            let h1 = h + 1;
            let mut f = vec![NADA; (w * h1) as usize];
            let grossa = 1 + (h >= 9) as i32;
            let (p0, p1) = if tipo == "fenda" || w < 7 { (w / 2, w / 2) } else { (w / 2 - 1, w / 2) };
            for x in 0..w {
                let cai = ((w - 1 - x) as f32 / (w - 1) as f32 * h as f32 * 0.42).round() as i32;
                for y in cai..h1 {
                    let beira = x == 0 || x == w - 1 || y == h1 - 1;
                    let v = if y < cai + grossa { ESC } else if y == h1 - 1 && (x == 0 || x == w - 1) { NADA } else if (p0..=p1).contains(&x) && y < h1 - 1 - (tipo != "fenda") as i32 { ESC } else if beira { I1 } else { I2 };
                    f[(y * w + em(x)) as usize] = v;
                }
            }
            let y = (h as f32 * 0.42).round() as i32 + 1;
            f[(y * w + em(p1 + 1)) as usize] = BRI;
            (h1, f)
        }
        // Pequenos: pálpebra pesada, mais baixa do lado do focinho, e a íris acesa embaixo.
        _ => {
            let h1 = h + 1;
            let mut f = vec![NADA; (w * h1) as usize];
            for x in 0..w {
                let cai = w >= 3 && x == 0;
                for y in 0..h1 {
                    let v = if y == 0 { if cai { NADA } else { ESC } } else if y == 1 && cai { ESC } else if y == 1 { I2 } else { I1 };
                    f[(y * w + em(x)) as usize] = v;
                }
            }
            if tipo == "fenda" && w >= 2 {
                let c = em(if w >= 3 { w / 2 } else { 0 });
                (1..h1).for_each(|y| f[(y * w + c) as usize] = ESC);
            }
            if w >= 3 && h >= 3 {
                f[(h * w + em(0)) as usize] = ESC;
            }
            (h1, f)
        }
    }
}

/// Põe os olhos: [quantos o ângulo devia mostrar, quantos se leem].
#[allow(clippy::too_many_arguments)]
fn carimbar(b: &Bicho, e: &Esqueleto, o: &[Junta], ps: &Pose, q: &mut Quadro, cam: Mat3, tela: &Tela, t: &Tintas, lab: &[[f32; 3]]) -> [usize; 2] {
    let mut conta = [0, 0];
    let k = b.altura;
    for ol in &b.olhos {
        for s in if ol.espelha { vec![1.0f32, -1.0] } else { vec![1.0] } {
            let vira = Vec3::new(s, 1.0, 1.0);
            if let Some(m) = medir(ol, vira, e, o, k, cam, tela) {
                let (h, f) = figura(&ol.tipo, m.w, m.h, m.dentro, ps.olhar);
                let iris = t.iris.iter().find(|i| i.0 == ol.cor).map_or([t.escuro; 3], |i| i.1);
                // Os pixels do olho que caem no rosto, com a cor de cada um, e se ele assim se lê: um terço dele à
                // vista, destoando da pele por baixo, e a íris de uma cor que não há em volta; só com a
                // pálpebra ele parece fechado. `d`: colunas para dentro do rosto.
                let por = |d: i32, q: &Quadro| -> (Vec<(usize, u8)>, bool) {
                    let (mut l, mut cabe, mut le) = (vec![], 0, 0);
                    let dist = |a: u8, b: u8| pf_core::color::dist_lab(lab[a as usize], lab[b as usize]);
                    for (x, y) in (0..h).flat_map(|y| (0..m.w).map(move |x| (x, y))) {
                        let v = f[(y * m.w + x) as usize];
                        if v == NADA {
                            continue;
                        }
                        cabe += 1;
                        let (px, py) = (m.x + x + d * m.miolo, m.y + y - (h - m.h));
                        if px < 0 || py < 0 || px >= tela.w as i32 || py >= tela.h as i32 {
                            continue;
                        }
                        let i = (py * tela.w as i32 + px) as usize;
                        // Só sobre o corpo, e não através do que está na frente. A linha de fora continua
                        // fechando o rosto: o olho distante não a fura.
                        if q.dono[i] == VAZIO || q.z[i] > m.z + m.fundo || N4.iter().any(|&(dx, dy)| !q.sprite.opaque(px + dx, py + dy)) {
                            continue;
                        }
                        let c = match v { ESC => t.escuro, I0 => iris[0], I1 => iris[1], I2 => iris[2], _ => t.branco };
                        le += (dist(c, q.sprite.px[i]) > 0.12) as i32;
                        l.push((i, c));
                    }
                    let em_volta = |i: usize| pf_core::N8.iter().map(move |d| (i as i32 + d.0 + d.1 * tela.w as i32) as usize);
                    // A pele do rosto, e não o ombro que aparece atrás dele.
                    let pele: Vec<u8> = l.iter().flat_map(|x| em_volta(x.0)).filter(|&j| q.dono[j] != VAZIO && (q.z[j] - m.z).abs() < 0.2 * k && l.iter().all(|x| x.0 != j)).map(|j| q.sprite.px[j]).collect();
                    let viva = !f.iter().any(|v| [I1, I2].contains(v)) || l.iter().any(|x| iris[1..].contains(&x.1) && pele.iter().all(|&p| dist(x.1, p) > 0.07));
                    (l, viva && le * 3 >= cabe)
                };
                // Em cabeça de poucos pixels o olho cairia na linha de fora: então ele se chega para o meio, e se
                // em nenhum lugar se lê, fica onde mais aparece.
                let achados = [0, 1, 2].map(|d| por(d, q));
                let (l, le) = achados.iter().find(|x| x.1).or(achados.iter().rev().max_by_key(|x| x.0.len())).cloned().unwrap_or_default();
                l.into_iter().for_each(|(i, c)| q.sprite.px[i] = c);
                conta[0] += 1;
                conta[1] += le as usize;
            }
        }
    }
    conta
}

/// O osso deste lado: no espelho, o que é da mão esquerda vai para a direita.
fn do_lado(e: &Esqueleto, nome: &str, lado: f32) -> Option<usize> {
    if lado < 0.0 { e.osso(&super::corpo::troca(nome)) } else { e.osso(nome) }
}

/// Onde e de que tamanho o olho sai nesta vista. `None`: virado para o outro lado.
struct Medido {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    z: f32,
    dentro: bool,
    /// Para que lado da tela fica o miolo da cabeça.
    miolo: i32,
    /// Quanto a pele pode passar à frente do ponto do olho sem tapá-lo.
    fundo: f32,
}
fn medir(ol: &Olho, vira: Vec3, e: &Esqueleto, o: &[Junta], k: f32, cam: Mat3, tela: &Tela) -> Option<Medido> {
    let i = do_lado(e, &ol.osso, vira.x)?;
    let j = &o[i];
    let esc = j.s * k * e.nos[i].esc;
    let c = cam * (j.a + j.r * (v3(ol.em) * vira * esc));
    let n = cam * (j.r * (v3(ol.olha) * vira).normalize_or(Vec3::Z));
    if n.z < 0.12 {
        return None;
    }
    let cheio = ((ol.tamanho[0] * esc.x).round() as i32).max(2);
    let h = ((ol.tamanho[1] * esc.y).round() as i32).max(if cheio > 2 { 2 } else { 1 });
    // De viés o olho se estreita, mas não passa de metade: menos que isso vira sujeira.
    let w = if n.z > 0.60 { cheio } else { ((cheio as f32 * (0.35 + n.z)).round() as i32).clamp((cheio + 1) / 2, cheio) };
    // Arredonda a partir do meio do corpo: de frente, os dois lados saem espelhados.
    let borda = |v: f32| (v + 0.5).floor();
    let x = if c.x >= 0.0 { borda(c.x - w as f32 * 0.5) } else { -borda(-c.x - w as f32 * 0.5) - w as f32 };
    // O canto de dentro aponta para o meio do rosto.
    let meio = cam * (j.a + j.r * (v3(ol.em) * Vec3::new(0.0, 1.0, 1.0) * esc));
    let miolo = cam * (j.a + j.r * (Vec3::Y * ol.em[1] * esc));
    Some(Medido { x: (x + tela.ox) as i32, y: (tela.oy - c.y - h as f32 * 0.5).round() as i32, w, h, z: c.z, dentro: meio.x <= c.x, miolo: if miolo.x < c.x { -1 } else { 1 }, fundo: (0.10 * k * e.nos[i].esc.max(1.0)).max(2.0) })
}

/// Reflexo branco de coisa molhada ou polida: uma mancha onde a superfície espelha a luz para a câmera, e um
/// ponto solto abaixo dela quando há espaço.
#[allow(clippy::too_many_arguments)]
fn lustrar(pcs: &[Peca], gs: &[(usize, Grade)], q: &mut Quadro, cam: Mat3, tela: &Tela, luz: Vec3, k: f32, branco: u8) {
    let h = (luz + Vec3::Z * 0.8).normalize();
    for (i, g) in gs.iter().filter(|g| pcs.get(g.0).is_some_and(|p| p.p.lustro > 0.0)) {
        let Some((v, _)) = g.n.iter().enumerate().max_by(|a, b| (cam * *a.1).dot(h).total_cmp(&(cam * *b.1).dot(h))) else { continue };
        let c = cam * g.p[v];
        let r = (pcs[*i].p.lustro * k).max(1.0);
        let (cx, cy) = ((c.x + tela.ox).round(), (tela.oy - c.y).round());
        let forma = pcs[*i].forma as u16;
        for y in (cy - r) as i32 - 1..=(cy + r) as i32 + 1 {
            for x in (cx - r) as i32 - 1..=(cx + r) as i32 + 1 {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                // Deitada ao longo da borda iluminada.
                let (a, b) = (dx * 0.8 - dy * 0.6, dx * 0.6 + dy * 0.8);
                if x >= 0 && y >= 0 && x < tela.w as i32 && y < tela.h as i32 && (a / r).powi(2) + (b / (r * 0.55)).powi(2) <= 1.0 {
                    let i = y as usize * tela.w + x as usize;
                    if q.dono[i] == forma && q.z[i] < c.z + 3.0 {
                        q.sprite.px[i] = branco;
                    }
                }
            }
        }
    }
}

/// Linhas na superfície: boca, narina, cicatriz, marca acesa.
#[allow(clippy::too_many_arguments)]
fn riscar(b: &Bicho, e: &Esqueleto, o: &[Junta], acao: &str, q: &mut Quadro, cam: Mat3, tela: &Tela, pal: &Palette, t: &Tintas) {
    let k = b.altura;
    for r in b.riscos.iter().filter(|r| crate::modelo::na_acao(&r.acoes, acao)) {
        for s in if r.espelha { vec![1.0f32, -1.0] } else { vec![1.0] } {
            let Some(i) = do_lado(e, &r.osso, s) else { continue };
            let esc = o[i].s * k * e.nos[i].esc * Vec3::new(s, 1.0, 1.0);
            let l: Vec<Vec3> = r.pontos.iter().map(|&p| { let c = cam * (o[i].a + o[i].r * (v3(p) * esc)); Vec3::new(c.x + tela.ox, tela.oy - c.y, c.z) }).collect();
            let mut feito: Vec<usize> = vec![];
            let trechos = if l.len() == 1 { vec![[l[0], l[0]]] } else { l.windows(2).map(|w| [w[0], w[1]]).collect::<Vec<_>>() };
            let longo = |w: &[Vec3; 2]| (w[1] - w[0]).truncate().length();
            let (todo, mut andou) = (trechos.iter().map(longo).sum::<f32>().max(1.0), 0.0);
            for w in &trechos {
                let n = (w[1] - w[0]).truncate().abs().max_element().ceil().max(1.0) as i32;
                for j in 0..=n {
                    let u = j as f32 / n as f32;
                    let p = w[0].lerp(w[1], u);
                    // Pincelada: cheia no meio, fina nas pontas.
                    let cheio = ((andou + longo(w) * u) / todo * std::f32::consts::PI).sin();
                    let grosso = 1 + (((r.largura * k - 1.0).max(0.0) * cheio).round() as i32);
                    let meio = (grosso - 1) as f32 * 0.5;
                    for (x, y) in (0..grosso * grosso).map(|c| ((p.x - meio).floor() as i32 + c % grosso, (p.y - meio).floor() as i32 + c / grosso)) {
                        if x < 0 || y < 0 || x >= tela.w as i32 || y >= tela.h as i32 {
                            continue;
                        }
                        let i = y as usize * tela.w + x as usize;
                        if q.dono[i] == VAZIO || p.z < q.z[i] - (0.04 * k).max(1.6) || feito.contains(&i) {
                            continue;
                        }
                        feito.push(i);
                        q.sprite.px[i] = if r.cor.is_empty() {
                            if r.tom <= -4 { t.escuro } else { pal.shift(q.sprite.px[i], None, r.tom) }
                        } else if let Some(c) = pal.ramp(&r.cor) {
                            c.idx[(c.idx.len() as i32 - 2 + r.tom).clamp(0, c.idx.len() as i32 - 1) as usize]
                        } else {
                            t.iris.iter().find(|x| x.0 == r.cor).map_or(t.escuro, |x| x.1[(1 + r.tom).clamp(0, 2) as usize])
                        };
                    }
                }
                andou += longo(w);
            }
        }
    }
}
