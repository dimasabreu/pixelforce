//! Entender a imagem e redesenhá-la como sprite indexado.

pub mod corte;
pub mod grid;
pub mod light;
pub mod mask;
pub mod partes;
pub mod redraw;

use pf_core::color::{hex, oklab};
use pf_core::{Dither, Palette, Rect, Res, Rgba, Sprite};
use serde_json::json;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Decide sozinho entre recuperar a grade e redesenhar.
    Auto,
    /// A imagem já é pixel art ampliada: recupera o sprite nativo.
    Grid,
    /// Imagem HD: redesenha com superpixels e paleta otimizada.
    Redraw,
}

#[derive(Clone, Debug)]
pub struct PixelizeOpt {
    pub mode: Mode,
    /// Altura final em pixels (Redraw). None = 128 para personagem, 240 para cena.
    pub height: Option<usize>,
    pub colors: usize,
    /// Remove o fundo e deixa só o personagem.
    pub subject: bool,
    pub dither: Dither,
    /// Paleta imposta; as cores da imagem são remapeadas para ela.
    pub palette: Option<Palette>,
    pub outline: bool,
    pub saturation: f32,
    /// Reaviva fotos lavadas: 0 = cores como estão, 1 = leva o croma até o nível de um sprite.
    pub vivid: f32,
    /// Variação de matiz nas rampas (0 = cores da foto, 1 = forte).
    pub hue_shift: f32,
    /// Escala das estruturas apagadas antes de desenhar, em pixels finais (0 = desliga).
    /// Cenas costumam ficar melhores com 0; fotos texturizadas, com 0,6 a 1.
    pub simplify: f32,
    /// Polígono do personagem em fração da imagem (0..1), quando o fundo é complexo.
    pub mask: Option<Vec<[f32; 2]>>,
    /// Ajuste fino sobre a máscara automática, em fração da imagem: áreas que com certeza são
    /// do personagem (`keep`) e áreas que com certeza não são (`drop`, que vence).
    pub keep: Vec<Vec<[f32; 2]>>,
    pub drop: Vec<Vec<[f32; 2]>>,
    /// Recorte prévio em fração da imagem: [x0, y0, x1, y1].
    pub crop: Option<[f32; 4]>,
    /// Rosto em pixels da imagem: [x, y, raio]. Ali, olho, nariz e boca não são simplificados.
    pub face: Option<[f32; 3]>,
}
impl Default for PixelizeOpt {
    fn default() -> Self {
        PixelizeOpt { mode: Mode::Auto, height: None, colors: 24, subject: true, dither: Dither::Nenhum, palette: None, outline: true, saturation: 1.1, vivid: 0.7, hue_shift: 0.5, simplify: 0.75, mask: None, keep: vec![], drop: vec![], crop: None, face: None }
    }
}

pub struct Pixelized {
    pub sprite: Sprite,
    pub palette: Palette,
    pub report: serde_json::Value,
}

/// Acima disto as bordas da imagem caem numa grade regular: é pixel art ampliada.
/// Medido: mago de referência 0,55; paisagem reamostrada e fotos abaixo de 0,15.
const GRID_SCORE: f32 = 0.30;

fn unique_colors(im: &Rgba) -> usize {
    let mut v: Vec<u32> = im.px.iter().map(|p| u32::from_le_bytes(*p)).collect();
    v.sort_unstable();
    v.dedup();
    v.len()
}

/// Aplica `keep` e `drop` numa máscara de w × h.
pub fn ajustar_mascara(on: &mut [bool], w: usize, h: usize, opt: &PixelizeOpt) {
    for (l, v) in [(&opt.keep, true), (&opt.drop, false)] {
        for p in l.iter() {
            on.iter_mut().zip(mask::from_polygon(w, h, p)).filter(|(_, d)| *d).for_each(|(o, _)| *o = v);
        }
    }
}

/// A imagem já é pixel art (nativa ou ampliada em grade regular)?
pub fn e_pixel_art(im: &Rgba) -> bool {
    let g = grid::detect(im);
    (g.score >= GRID_SCORE && g.px >= 1.9) || is_native(im, unique_colors(im))
}

fn is_native(im: &Rgba, uniq: usize) -> bool {
    im.w <= 512 && im.h <= 512 && uniq <= 128
}

/// Relatório legível por IA: tamanho, se já é pixel art, grade, fundo, paleta, luz.
pub fn analyze(im: &Rgba) -> serde_json::Value {
    let g = grid::detect(im);
    let uniq = unique_colors(im);
    let pixel = g.score >= GRID_SCORE && g.px >= 1.9;
    let native = !pixel && is_native(im, uniq);
    let k = (im.w.max(im.h) as f32 / 420.0).max(1.0);
    let small = redraw::shrink(im, (im.w as f32 / k) as usize, (im.h as f32 / k) as usize);
    let m = mask::subject(&small);
    let bb = bbox(&m.on, small.w, small.h);
    let mut out = json!({
        "largura": im.w, "altura": im.h, "cores_unicas": uniq,
        "tipo": if pixel { "pixel_art_ampliada" } else if native { "pixel_art_nativa" } else { "imagem_hd" },
        "grade": {"celula_x": g.px, "celula_y": g.py, "fase_x": g.ox, "fase_y": g.oy, "confianca": g.score, "limiar": GRID_SCORE},
        "personagem": {"fracao": bb.map(|r| [r.x0 as f32 / small.w as f32, r.y0 as f32 / small.h as f32, r.x1 as f32 / small.w as f32, r.y1 as f32 / small.h as f32]), "confianca_da_mascara": m.confidence},
    });
    let (s, pal) = if pixel || native {
        let n = if pixel { grid::recover(im, &g) } else { im.clone() };
        out["tamanho_nativo"] = json!([n.w, n.h]);
        let (mut s, p) = grid::flatten(&n, 0.03, 255);
        grid::drop_background(&mut s);
        (s, p)
    } else {
        let mut n = small.clone();
        for (p, &on) in n.px.iter_mut().zip(&m.on) {
            if !on && m.confidence > 0.4 {
                p[3] = 0;
            }
        }
        grid::flatten(&n, 0.07, 20)
    };
    let mut cnt = [0u32; 256];
    s.px.iter().for_each(|&p| cnt[p as usize] += 1);
    let area = s.count_opaque().max(1) as f32;
    let mut top: Vec<u8> = s.used();
    top.sort_by_key(|&i| std::cmp::Reverse(cnt[i as usize]));
    out["paleta"] = json!(top.iter().take(24).map(|&i| json!({"cor": hex(pal.rgb(i)), "pct": (cnt[i as usize] as f32 / area * 1000.0).round() / 10.0})).collect::<Vec<_>>());
    let l = light::estimate(&s, &pal);
    out["luz_estimada"] = json!({"azimute": l.0.round(), "elevacao": l.1.round(), "confianca": l.2, "nota": "azimute 0 = de frente, +90 = da direita da tela"});
    out["sugestao"] = json!(if pixel || native {
        "pixelize sem opcoes: o sprite nativo sera recuperado"
    } else if m.confidence > 0.4 {
        "pixelize --altura 128: personagem separavel do fundo"
    } else {
        "e cena ou fundo complexo: use --cena com --dither xadrez, ou informe um poligono do personagem"
    });
    out
}

fn bbox(on: &[bool], w: usize, h: usize) -> Option<Rect> {
    let mut r: Option<Rect> = None;
    for i in 0..w * h {
        if on[i] {
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            let c = Rect { x0: x, y0: y, x1: x + 1, y1: y + 1 };
            r = Some(r.map_or(c, |r| r.union(&c)));
        }
    }
    r
}

pub fn pixelize(im: &Rgba, opt: &PixelizeOpt) -> Res<Pixelized> {
    if im.w < 4 || im.h < 4 {
        return Err("imagem pequena demais (minimo 4x4)".into());
    }
    let mut desvio = [0.0f32; 2];
    let cropped;
    let im = match opt.crop {
        Some([a, b, c, d]) if a < c && b < d => {
            let (x0, y0) = ((a.clamp(0.0, 1.0) * im.w as f32) as usize, (b.clamp(0.0, 1.0) * im.h as f32) as usize);
            let (x1, y1) = (((c.clamp(0.0, 1.0) * im.w as f32) as usize).max(x0 + 4).min(im.w), ((d.clamp(0.0, 1.0) * im.h as f32) as usize).max(y0 + 4).min(im.h));
            let mut o = Rgba::new(x1 - x0, y1 - y0);
            for y in y0..y1 {
                let w = o.w;
                o.px[(y - y0) * w..(y - y0 + 1) * w].copy_from_slice(&im.px[y * im.w + x0..y * im.w + x1]);
            }
            cropped = o;
            desvio = [x0 as f32, y0 as f32];
            &cropped
        }
        Some(_) => return Err("recorte invalido: use [x0,y0,x1,y1] em fracoes com x0<x1 e y0<y1".into()),
        None => im,
    };
    let g = if opt.mode == Mode::Redraw { None } else { Some(grid::detect(im)) };
    let uniq = unique_colors(im);
    let up = g.is_some_and(|g| g.score >= GRID_SCORE && g.px >= 1.9);
    let mut o = match opt.mode {
        Mode::Redraw => redraw_image(im, opt),
        // Grade pedida vale com metade da certeza; abaixo disso o período achado é acaso.
        _ if up || opt.mode == Mode::Grid && g.is_some_and(|g| g.score >= GRID_SCORE * 0.5) => from_grid(im, g.unwrap(), opt),
        _ if is_native(im, uniq) => from_grid(im, grid::Grid { px: 1.0, py: 1.0, ox: 0.0, oy: 0.0, score: 1.0 }, opt),
        Mode::Grid => return Err(format!("grade não encontrada (confiança {:.2}): esta imagem não é pixel art ampliada; use o modo auto ou redraw", g.map_or(0.0, |g| g.score))),
        _ => redraw_image(im, opt),
    }?;
    // `origem` e `celula` levam um ponto da imagem ao sprite: (p - origem) / celula.
    for q in 0..2 {
        if let Some(v) = o.report["origem"][q].as_f64() {
            o.report["origem"][q] = json!(v + desvio[q] as f64);
        }
    }
    Ok(o)
}

fn from_grid(im: &Rgba, g: grid::Grid, opt: &PixelizeOpt) -> Res<Pixelized> {
    let n = if g.px < 1.5 { im.clone() } else { grid::recover(im, &g) };
    let (mut s, mut pal) = grid::flatten(&n, 0.03, 255);
    let full = s.clone();
    let bg = if opt.subject { grid::drop_background(&mut s) } else { None };
    // Fidelidade: fração de células cuja cor final é a cor amostrada do arquivo (tolerância de compressão).
    let ok = full.px.iter().zip(&n.px).filter(|(&i, p)| i == 0 || pf_core::color::dist(pal.rgb(i), [p[0], p[1], p[2]]) < 0.03).count();
    let fid = ok as f32 / full.px.len() as f32;
    if let Some(b) = bg {
        // Sobras internas da cor do fundo (1-2 px) viram a cor real mais próxima.
        let lb = oklab(pal.rgb(b));
        let to = (1..pal.colors.len() as u8).filter(|&i| i != b).min_by(|&x, &y| pf_core::color::dist_lab(oklab(pal.rgb(x)), lb).total_cmp(&pf_core::color::dist_lab(oklab(pal.rgb(y)), lb)));
        if let Some(to) = to {
            s.px.iter_mut().filter(|p| **p == b).for_each(|p| *p = to);
        }
    }
    let mut canto = [0i32; 2];
    if let Some(b) = s.bbox() {
        s = s.crop(Rect { x0: b.x0 - 1, y0: b.y0 - 1, x1: b.x1 + 1, y1: b.y1 + 1 });
        canto = [b.x0 - 1, b.y0 - 1];
    }
    compact(&mut s, &mut pal);
    if let Some(p) = &opt.palette {
        remap(&mut s, &pal, p);
        pal = p.clone();
    }
    let report = json!({
        "metodo": "grade recuperada", "celula": [g.px, g.py], "confianca_da_grade": g.score,
        "tamanho": [s.w, s.h], "cores": pal.len(), "fidelidade_das_celulas": fid,
        "origem": [g.ox + canto[0] as f32 * g.px, g.oy + canto[1] as f32 * g.py],
        "fundo_removido": bg.is_some()
    });
    Ok(Pixelized { sprite: s, palette: pal, report })
}

fn redraw_image(im: &Rgba, opt: &PixelizeOpt) -> Res<Pixelized> {
    let height = opt.height.unwrap_or(if opt.subject { 128 } else { 240 }).clamp(8, 1024);
    // Resolução de trabalho: ~8 amostras por lado de cada pixel final.
    let k = (im.h as f32 / (height as f32 * if opt.subject { 11.0 } else { 7.0 })).max(1.0);
    let work = redraw::shrink(im, ((im.w as f32 / k) as usize).max(4), ((im.h as f32 / k) as usize).max(4));
    let (mut on, conf) = if let Some(p) = &opt.mask {
        (Some(mask::from_polygon(work.w, work.h, p)), 1.0)
    } else if opt.subject {
        let m = mask::subject(&work);
        (Some(m.on), m.confidence)
    } else {
        (None, 1.0)
    };
    if let Some(m) = &mut on {
        ajustar_mascara(m, work.w, work.h, opt);
    }
    let r = match &on {
        Some(m) => bbox(m, work.w, work.h).ok_or("nenhum personagem encontrado: informe um poligono ou use --cena")?,
        None => Rect { x0: 0, y0: 0, x1: work.w as i32, y1: work.h as i32 },
    };
    let width = ((r.w() as f32 / r.h() as f32 * height as f32).round() as usize).max(4);
    if r.h() < height as i32 {
        return Err(format!("a imagem tem {} px de altura util, menos que os {height} pedidos", r.h()));
    }
    let cell = r.h() as f32 / height as f32;
    // Rosto com menos de 5 pixels finais de raio não comporta feições: tentar desenhá-las vira ruído.
    let rosto = opt.face.filter(|_| opt.subject).map(|f| {
        let e = work.w as f32 / im.w as f32;
        let raio = f[2] * e / cell;
        redraw::Face { x: (f[0] * e - r.x0 as f32) / cell, y: (f[1] * e - r.y0 as f32) / cell, r: raio, k: ((raio - 5.0) / 5.0).clamp(0.0, 1.0) }
    }).filter(|f| f.k > 0.0);
    let simple;
    let base = if opt.simplify > 0.0 {
        let inner = on.as_ref().map(|m| mask::erode(m, work.w, work.h, (cell * 0.3).max(1.0)));
        let mut sm = redraw::simplify(&work, inner.as_deref(), cell * opt.simplify, 0.07, 3);
        if let Some(f) = &rosto {
            for (i, p) in sm.px.iter_mut().enumerate() {
                let (x, y) = (((i % work.w) as f32 + 0.5 - r.x0 as f32) / cell, ((i / work.w) as f32 + 0.5 - r.y0 as f32) / cell);
                if f.dentro(x, y) {
                    for q in 0..3 {
                        p[q] = (p[q] as f32 + (work.px[i][q] as f32 - p[q] as f32) * f.k).round() as u8;
                    }
                }
            }
        }
        simple = sm;
        &simple
    } else {
        &work
    };
    let mut c = redraw::superpixels(base, on.as_deref(), r, width, height, if opt.subject { 0.5 } else { 0.85 }, rosto.as_ref());
    if opt.subject {
        redraw::contrast(&mut c, 0.14, 0.92, 0.75, true);
        redraw::relevo(&mut c);
        redraw::crisp(&mut c, 0.55, rosto.as_ref());
    } else {
        redraw::contrast(&mut c, 0.10, 0.98, 0.35, false);
    }
    if opt.subject && opt.palette.is_none() && opt.vivid > 0.0 {
        redraw::vivid(&mut c, opt.vivid);
    }
    let (src, mut pal) = match &opt.palette {
        Some(p) => (p.colors.iter().skip(1).map(|&c| oklab(c)).collect::<Vec<_>>(), p.clone()),
        None => {
            let src = redraw::build_palette(&c, opt.colors.clamp(2, 128), opt.saturation, rosto.as_ref());
            let cols = redraw::hue_shift(&src, if opt.subject { opt.hue_shift } else { opt.hue_shift * 0.5 });
            (src, Palette::from_colors(&cols))
        }
    };
    // A paleta foi saturada: satura as células igual, para a comparação ser justa.
    for v in c.lab.iter_mut().flatten() {
        v[1] *= opt.saturation;
        v[2] *= opt.saturation;
    }
    let (mut s, malha) = redraw::assign(&c, &src, opt.dither, if opt.subject { 0.026 } else { 0.007 });
    let mut orphans = 0;
    for _ in 0..2 {
        orphans += redraw::despeckle(&mut s, &pal, if opt.subject { 0.30 } else { 0.16 }, rosto.as_ref(), &malha);
    }
    if opt.subject && opt.dither == Dither::Nenhum {
        redraw::merge_small(&mut s, &pal, 3, 0.20, rosto.as_ref());
    }
    if opt.subject {
        redraw::smooth_edge(&mut s);
        if opt.outline {
            redraw::selective_outline(&mut s, &pal, [0.5, -0.86]);
            // O contorno desce na rampa de cada cor, e onde as cores se misturam ele sai salpicado.
            orphans += redraw::despeckle(&mut s, &pal, 0.30, rosto.as_ref(), &malha);
        }
        let h = s.h as i32;
        s = s.crop(Rect { x0: -1, y0: -1, x1: s.w as i32 + 1, y1: h + 1 });
    }
    if opt.palette.is_none() {
        compact(&mut s, &mut pal);
        if opt.subject {
            degraus_de_luz(&s, &mut pal);
        }
    }
    let report = json!({
        "metodo": "redesenho por superpixels (Gerstner 2012 + detalhe ponderado)",
        "tamanho": [s.w, s.h], "cores": pal.len(), "confianca_da_mascara": conf, "orfaos_corrigidos": orphans,
        "celula": [cell * im.w as f32 / work.w as f32, cell * im.h as f32 / work.h as f32],
        "rosto": rosto.map(|f| [f.x + 1.0, f.y + 1.0, f.r]),
        "origem": [(r.x0 as f32 - if opt.subject { cell } else { 0.0 }) * im.w as f32 / work.w as f32, (r.y0 as f32 - if opt.subject { cell } else { 0.0 }) * im.h as f32 / work.h as f32],
        "aviso": if conf < 0.4 { Some("mascara pouco confiavel: confira a previa e, se preciso, informe um poligono") } else { None }
    });
    Ok(Pixelized { sprite: s, palette: pal, report })
}

/// Cor que cobre uma área grande precisa de um tom acima e um abaixo para receber luz e sombra na
/// animação. Quando a imagem não os tem, a paleta ganha: mais claro puxando para o amarelo, mais
/// escuro para o violeta. Ficam disponíveis, sem uso no desenho parado.
fn degraus_de_luz(s: &Sprite, pal: &mut Palette) {
    use pf_core::color::{hue_diff, oklch, oklch_to_rgb};
    let mut area = [0usize; 256];
    s.px.iter().filter(|&&p| p != 0).for_each(|&p| area[p as usize] += 1);
    let total: usize = area.iter().sum();
    let mut grandes: Vec<usize> = (1..256).filter(|&i| area[i] * 40 >= total).collect();
    grandes.sort_by_key(|&i| std::cmp::Reverse(area[i]));
    let mut cols: Vec<[u8; 3]> = pal.colors[1..].to_vec();
    let n = cols.len();
    for i in grandes {
        let c = oklab(pal.rgb(i as u8));
        let [l, ch, h] = oklch(pal.rgb(i as u8));
        for sg in [1.0f32, -1.0] {
            let tem = cols.iter().map(|&q| oklab(q)).any(|q| { let d = (q[0] - c[0]) * sg; (0.025..0.115).contains(&d) && (q[1] - c[1]).hypot(q[2] - c[2]) < 0.045 });
            let alvo = l + 0.07 * sg;
            if tem || cols.len() >= n + 8 || !(0.10..0.97).contains(&alvo) {
                continue;
            }
            let giro = hue_diff(h, if sg > 0.0 { 95.0 } else { 285.0 }).clamp(-14.0, 14.0);
            cols.push(oklch_to_rgb(alvo, ch * if sg > 0.0 { 0.96 } else { 1.0 }, h + giro));
        }
    }
    if cols.len() > n {
        *pal = Palette::from_colors(&cols);
    }
}

/// Tira da paleta as cores que não são usadas, renumerando em ordem de luminância.
pub fn compact(s: &mut Sprite, pal: &mut Palette) {
    let mut used = s.used();
    used.sort_by(|&a, &b| pal.luma(a).total_cmp(&pal.luma(b)));
    let mut map = [0u8; 256];
    let mut cols = vec![];
    for i in used {
        cols.push(pal.rgb(i));
        map[i as usize] = cols.len() as u8;
    }
    s.px.iter_mut().for_each(|p| *p = map[*p as usize]);
    *pal = Palette::from_colors(&cols);
}

pub fn remap(s: &mut Sprite, from: &Palette, to: &Palette) {
    let map: Vec<u8> = (0..from.colors.len()).map(|i| if i == 0 { 0 } else { to.nearest(from.rgb(i as u8)) }).collect();
    s.px.iter_mut().for_each(|p| *p = map[*p as usize]);
}
