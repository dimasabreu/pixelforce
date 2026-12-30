//! Junta personagem e efeitos em uma cena curta: conjura, o projétil viaja, acerta e estoura.
//! O jogo usa os sheets separados; a cena serve para ver (e mostrar) o conjunto funcionando.

use pf_core::{Anim, Frame, Sprite};

/// Um efeito tocado a partir de um instante, centrado em um ponto que pode se mover.
pub struct Cue<'a> {
    pub fx: &'a Anim,
    pub start_ms: u32,
    pub end_ms: u32,
    pub from: (f32, f32),
    pub to: (f32, f32),
    /// Quantos atores ficam atrás dele: 0 = o efeito passa por trás de todos.
    pub depois: usize,
}

fn frame_at(a: &Anim, ms: u32) -> usize {
    let total: u32 = a.frames.iter().map(|f| f.ms).sum::<u32>().max(1);
    let mut t = if a.looped { ms % total } else { ms.min(total - 1) };
    for (i, f) in a.frames.iter().enumerate() {
        if t < f.ms {
            return i;
        }
        t -= f.ms;
    }
    a.frames.len() - 1
}

/// Um ator: animações em sequência, com o pivô (pés) em um ponto do palco.
pub struct Actor<'a> {
    pub at: (i32, i32),
    /// (animação, instante em que começa). A última iniciada é a que aparece.
    pub plays: Vec<(&'a Anim, u32)>,
    pub flip: bool,
}

/// Desenha tudo em quadros de `step` ms.
pub fn compose(name: &str, size: (usize, usize), actors: &[Actor], cues: &[Cue], total_ms: u32, step: u32) -> Anim {
    let n = (total_ms / step.max(10)).max(1);
    let frames = (0..n)
        .map(|k| {
            let t = k * step;
            let mut out = Sprite::new(size.0, size.1);
            let cue = |out: &mut Sprite, c: &Cue| {
                if t < c.start_ms || t >= c.end_ms {
                    return;
                }
                let u = (t - c.start_ms) as f32 / (c.end_ms - c.start_ms).max(1) as f32;
                let f = &c.fx.frames[frame_at(c.fx, t - c.start_ms)].sprite;
                let x = c.from.0 + (c.to.0 - c.from.0) * u - f.w as f32 * 0.5;
                let y = c.from.1 + (c.to.1 - c.from.1) * u - f.h as f32 * 0.5;
                out.blit(f, x.round() as i32, y.round() as i32);
            };
            cues.iter().filter(|c| c.depois == 0).for_each(|c| cue(&mut out, c));
            for (i, a) in actors.iter().enumerate() {
                if i > 0 {
                    cues.iter().filter(|c| c.depois == i).for_each(|c| cue(&mut out, c));
                }
                let Some((an, s)) = a.plays.iter().rev().find(|p| p.1 <= t) else { continue };
                let f = &an.frames[frame_at(an, t - s)].sprite;
                let (g, px) = if a.flip { (f.flip_h(), f.w as i32 - 1 - an.pivot.0) } else { (f.clone(), an.pivot.0) };
                out.blit(&g, a.at.0 - px, a.at.1 - an.pivot.1);
            }
            cues.iter().filter(|c| c.depois >= actors.len().max(1)).for_each(|c| cue(&mut out, c));
            Frame { sprite: out, ms: step }
        })
        .collect();
    Anim { name: name.into(), frames, looped: true, events: vec![], pivot: (size.0 as i32 / 2, size.1 as i32 - 6), speed_px_s: 0.0, source: "composicao".into() }
}
