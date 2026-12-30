//! Divide o sprite em partes, preenche o que estava coberto e dá volume a cada uma.

use crate::rig::Rig;
use pf_core::{Palette, Rect, Sprite};
use pf_motion::Bone;

/// Subdivisão de cada pixel nativo ao posar (depois volta por voto de maioria).
pub const SS: usize = 4;

/// Um pixel nativo de uma parte.
#[derive(Clone, Copy, Debug)]
pub struct Texel {
    pub x: i32,
    pub y: i32,
    pub i: u8,
    /// Normal da superfície em repouso (y para cima, z para o observador).
    pub n: [f32; 3],
    pub z: f32,
    /// Era pixel isolado na imagem original: detalhe proposital, não limpar.
    pub lone: bool,
    /// Rampa usada para mudar a luz.
    pub ramp: Option<usize>,
}

pub struct PartGeo {
    pub part: usize,
    pub kind: String,
    pub z: f32,
    pub tex: Vec<Texel>,
    /// Índices em resolução SS× (Scale2x duas vezes), alinhados a `area`.
    pub hi: Sprite,
    pub area: Rect,
    /// Posição do texel de cada célula de `area` (usize::MAX = vazio).
    pub cell: Vec<usize>,
}

fn seg_dist(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
    ((p[0] - a[0] - dx * t).powi(2) + (p[1] - a[1] - dy * t).powi(2)).sqrt()
}

pub fn inside(p: &[[f32; 2]], x: f32, y: f32) -> bool {
    let mut c = false;
    let mut j = p.len().wrapping_sub(1);
    for i in 0..p.len() {
        if (p[i][1] > y) != (p[j][1] > y) && x < (p[j][0] - p[i][0]) * (y - p[i][1]) / (p[j][1] - p[i][1]) + p[i][0] {
            c = !c;
        }
        j = i;
    }
    c
}

/// Segmentos 2D (em repouso) de tudo que move a parte.
pub fn part_segments(rig: &Rig, part: usize) -> Vec<([f32; 2], [f32; 2])> {
    let mut v = vec![];
    for n in &rig.parts[part].bones {
        if let Some(b) = Bone::parse(n) {
            v.push(rig.segment(b));
        } else if let Some(c) = rig.chains.iter().find(|c| &c.name == n) {
            v.extend(c.points.windows(2).map(|w| (w[0], w[1])));
        }
    }
    v
}

/// A que parte pertence cada pixel do sprite.
pub fn ownership(s: &Sprite, rig: &Rig) -> Vec<Option<usize>> {
    let mut own = vec![None; s.px.len()];
    let segs: Vec<_> = (0..rig.parts.len()).map(|p| part_segments(rig, p)).collect();
    // Membro fino "vale" menos distância que tronco largo.
    let free = |p: usize| rig.parts[p].poly.is_empty() && rig.parts[p].runs.is_empty() && !matches!(rig.parts[p].kind.as_str(), "none" | "shadow" | "flame" | "orb" | "weapon");
    let any_free = (0..rig.parts.len()).any(free);
    for i in 0..s.px.len() {
        if s.px[i] == 0 {
            continue;
        }
        let p = [(i % s.w) as f32 + 0.5, (i / s.w) as f32 + 0.5];
        let mut best: Option<usize> = None;
        for (k, q) in rig.parts.iter().enumerate() {
            let pri = |k: usize| rig.parts[k].own.unwrap_or(rig.parts[k].z);
            let (x, y) = ((i % s.w) as i32, (i / s.w) as i32);
            let dentro = !q.poly.is_empty() && (q.colors.is_empty() || q.colors.contains(&s.px[i])) && inside(&q.poly, p[0], p[1]) || q.runs.iter().any(|r| r[0] == y && r[1] <= x && x <= r[2]);
            if dentro && best.is_none_or(|b| pri(k) >= pri(b)) {
                best = Some(k);
            }
        }
        if best.is_none() {
            let mut b = (f32::MAX, 0);
            for (k, sg) in segs.iter().enumerate() {
                if sg.is_empty() || (any_free && !free(k)) || (!any_free && matches!(rig.parts[k].kind.as_str(), "none" | "shadow" | "flame" | "orb" | "weapon")) {
                    continue;
                }
                let r = rig.parts[k].round.max(1.0);
                let d = sg.iter().map(|s| seg_dist(p, s.0, s.1)).fold(f32::MAX, f32::min) - r * 0.8;
                if d < b.0 {
                    b = (d, k);
                }
            }
            if b.0 < f32::MAX {
                best = Some(b.1);
            }
        }
        own[i] = best;
    }
    own
}

fn pick_ramp(pal: &Palette, prefer: &[String], i: u8) -> Option<usize> {
    prefer.iter().filter_map(|n| pal.ramps.iter().position(|r| &r.name == n)).find(|&k| pal.ramps[k].idx.contains(&i)).or_else(|| pal.ramp_of(i))
}

pub fn build(s: &Sprite, pal: &Palette, rig: &Rig) -> Vec<PartGeo> {
    let own = ownership(s, rig);
    let (lab, size) = s.clusters(true);
    let axis = (rig.j("hips")[0] + rig.j("chest")[0]) * 0.5;
    let mut out = vec![];
    for (k, part) in rig.parts.iter().enumerate() {
        if part.kind == "none" {
            continue;
        }
        let mut sp = Sprite::new(s.w, s.h);
        for i in 0..s.px.len() {
            if own[i] == Some(k) {
                sp.px[i] = s.px[i];
            }
        }
        let seen = sp.clone();
        if !part.fill.is_empty() {
            fill_hidden(&mut sp, &seen, &part.fill, axis, pal, part, &|x, y| size[lab[y as usize * s.w + x as usize] as usize] <= 3 || linha(s, pal, x, y));
        }
        if part.kind == "shadow" {
            fill_rows(&mut sp);
        }
        let Some(bb) = sp.bbox() else { continue };
        let area = Rect { x0: bb.x0 - 1, y0: bb.y0 - 1, x1: bb.x1 + 1, y1: bb.y1 + 1 };
        let c = sp.crop(area);
        let on: Vec<bool> = c.px.iter().map(|&p| p != 0).collect();
        let nrm = pf_normals(c.w, c.h, &on, part.round);
        let mut cell = vec![usize::MAX; c.px.len()];
        let mut tex = vec![];
        for (q, &i) in c.px.iter().enumerate() {
            if i == 0 {
                continue;
            }
            let (x, y) = ((q % c.w) as i32 + area.x0, (q / c.w) as i32 + area.y0);
            let o = if x >= 0 && y >= 0 && x < s.w as i32 && y < s.h as i32 { y as usize * s.w + x as usize } else { usize::MAX };
            let lone = o != usize::MAX && seen.get(x, y) != 0 && size[lab[o] as usize] <= 2;
            cell[q] = tex.len();
            tex.push(Texel { x, y, i, n: nrm[q].0, z: nrm[q].1, lone, ramp: pick_ramp(pal, &part.ramps, i) });
        }
        out.push(PartGeo { part: k, kind: if part.kind.is_empty() { "body".into() } else { part.kind.clone() }, z: part.z, tex, hi: c.scale2x().scale2x(), area, cell });
    }
    out
}

/// Pixel de linha: está na borda do desenho, ou a menos de 2 pixels dela, e é bem mais escuro que
/// os vizinhos de dentro.
fn linha(s: &Sprite, pal: &Palette, x: i32, y: i32) -> bool {
    let borda = (-1..=1).any(|dy| (-1..=1).any(|dx| !s.opaque(x + dx, y + dy)));
    if !borda {
        return false;
    }
    let l = pal.luma(s.get(x, y));
    let (mut m, mut n) = (0.0, 0.0);
    for dy in -3..=3 {
        for dx in -3..=3 {
            if s.opaque(x + dx, y + dy) {
                m += pal.luma(s.get(x + dx, y + dy));
                n += 1.0;
            }
        }
    }
    l < m / n - 0.04
}

/// Sombra no chão: tampa, linha a linha, o buraco onde os pés estavam pisando.
fn fill_rows(sp: &mut Sprite) {
    for y in 0..sp.h as i32 {
        let on: Vec<i32> = (0..sp.w as i32).filter(|&x| sp.opaque(x, y)).collect();
        let (Some(&a), Some(&b)) = (on.first(), on.last()) else { continue };
        let mut v = [0usize; 256];
        on.iter().for_each(|&x| v[sp.get(x, y) as usize] += 1);
        let i = (1..256).max_by_key(|&i| v[i]).unwrap_or(1) as u8;
        for x in a..=b {
            if !sp.opaque(x, y) {
                sp.set(x, y, i);
            }
        }
    }
}

/// Inventa o que estava coberto: espelha a própria parte no eixo do corpo; se não houver,
/// estende a cor visível mais próxima na linha; um degrau mais escuro (estava na sombra).
///
/// `ruim` marca o que não representa o material (contorno, cílio, brilho): só serve se não houver
/// outra cor por perto.
fn fill_hidden(sp: &mut Sprite, seen: &Sprite, poly: &[[f32; 2]], axis: f32, pal: &Palette, part: &crate::rig::Part, ruim: &dyn Fn(i32, i32) -> bool) {
    let y0 = poly.iter().map(|p| p[1]).fold(f32::MAX, f32::min).floor().max(0.0) as i32;
    let y1 = poly.iter().map(|p| p[1]).fold(f32::MIN, f32::max).ceil().min(sp.h as f32) as i32;
    for y in y0..y1 {
        for x in 0..sp.w as i32 {
            if seen.opaque(x, y) || !inside(poly, x as f32 + 0.5, y as f32 + 0.5) {
                continue;
            }
            if part.kind == "cloth" && part.z < 0.0 {
                // Avesso da capa: escuro, com dobras verticais que abrem para baixo.
                if let Some(r) = part.ramps.first().and_then(|n| pal.ramps.iter().find(|r| &r.name == n)) {
                    let t = (y - y0) as f32 / (y1 - y0).max(1) as f32;
                    let fold = ((x as f32 - axis) / (5.5 + 3.0 * t)).rem_euclid(1.0);
                    sp.set(x, y, r.idx[if fold < 0.3 { 1.min(r.idx.len() - 1) } else { 0 }]);
                    continue;
                }
            }
            let mx = (2.0 * axis - x as f32 - 1.0).round() as i32;
            let mut v = 0;
            if part.kind != "cloth" && seen.opaque(mx, y) && !ruim(mx, y) && (x as f32 - axis).abs() > 2.0 {
                v = seen.get(mx, y);
            }
            if v == 0 {
                let mut reserva = (0u8, 0i32);
                'o: for r in 1..(sp.w + sp.h) as i32 {
                    if reserva.0 != 0 && r > reserva.1 + 8 {
                        break;
                    }
                    for (dx, dy) in [(-r, 0), (r, 0), (0, -r), (0, r), (-r, -r / 2), (r, -r / 2), (-r, r / 2), (r, r / 2)] {
                        if seen.opaque(x + dx, y + dy) {
                            if !ruim(x + dx, y + dy) {
                                v = seen.get(x + dx, y + dy);
                                break 'o;
                            } else if reserva.0 == 0 {
                                reserva = (seen.get(x + dx, y + dy), r);
                            }
                        }
                    }
                }
                if v == 0 {
                    v = reserva.0;
                }
            }
            sp.set(x, y, pal.shift(v, pick_ramp(pal, &part.ramps, v), -1));
        }
    }
}

/// (normal, altura) da superfície inflada, em pixels.
fn pf_normals(w: usize, h: usize, on: &[bool], round: f32) -> Vec<([f32; 3], f32)> {
    let round = round.max(1.0);
    let big = 1e6f32;
    let mut d: Vec<f32> = on.iter().map(|&o| if o { big } else { 0.0 }).collect();
    let at = |d: &[f32], x: i32, y: i32| if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 { 0.0 } else { d[y as usize * w + x as usize] };
    for pass in 0..2 {
        for k in 0..w * h {
            let i = if pass == 0 { k } else { w * h - 1 - k };
            if d[i] == 0.0 {
                continue;
            }
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            let s = if pass == 0 { -1 } else { 1 };
            let v = (at(&d, x + s, y) + 1.0).min(at(&d, x, y + s) + 1.0).min(at(&d, x + s, y + s) + 1.414).min(at(&d, x - s, y + s) + 1.414);
            d[i] = d[i].min(v);
        }
    }
    let raw: Vec<f32> = d.iter().map(|&v| { let t = ((v - 0.5).max(0.0) / round).min(1.0); round * (1.0 - (1.0 - t) * (1.0 - t)).max(0.0).sqrt() }).collect();
    let mut ht = raw.clone();
    for _ in 0..2 {
        let src = ht.clone();
        for i in 0..w * h {
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            let mut s = 0.0;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    s += at(&src, x + dx, y + dy);
                }
            }
            ht[i] = s / 9.0;
        }
    }
    (0..w * h)
        .map(|i| {
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            let gx = (at(&ht, x + 1, y) - at(&ht, x - 1, y)) * 0.5;
            let gy = (at(&ht, x, y + 1) - at(&ht, x, y - 1)) * 0.5;
            let l = (gx * gx + gy * gy + 1.0).sqrt();
            ([-gx / l, gy / l, 1.0 / l], ht[i])
        })
        .collect()
}
