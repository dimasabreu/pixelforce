//! Anima o sprite da própria imagem: partes presas a ossos, volume, luz e quadro final.

pub mod pose;
pub mod raster;
pub mod relief;
pub mod rig;
pub mod scene;
pub mod vivo;
pub mod weapons;

use pf_core::{Anim, AnimEvent, Frame, Palette, Rect, Res, Sprite};
use pf_motion::{Bone, Clip, Library, Vec3};
use rayon::prelude::*;
pub use rig::{auto_rig, overlay, rig_da_pose, Chain, Part, PontoPose, Rig};

#[derive(Clone, Debug)]
pub struct RenderOpt {
    /// Direção de onde vem a luz: azimute (0 = frente, 90 = direita da tela) e elevação, em graus.
    pub light_az: f32,
    pub light_el: f32,
    /// 0 = mantém a luz da imagem; 1 = luz nova com força total.
    pub light_strength: f32,
    /// Giro (yaw) e inclinação (pitch) da câmera em graus, aplicados ao movimento e ao relevo.
    pub cam_yaw: f32,
    pub cam_pitch: f32,
    /// Quanto golpes, quedas e voo são virados de perfil para ler melhor (0 = câmera pura, 1 = padrão).
    pub profile: f32,
    /// Arma a colocar na mão ("sword", "greatsword", "dagger", "axe", "spear", "staff", "bow",
    /// "sword+shield", "none"). None ou "rig" = a da imagem, trocada só quando a ação pede outra.
    pub weapon: Option<String>,
}
impl Default for RenderOpt {
    fn default() -> Self {
        RenderOpt { light_az: -40.0, light_el: 50.0, light_strength: 0.6, cam_yaw: 25.0, cam_pitch: 8.0, profile: 1.0, weapon: None }
    }
}

/// Vetor unitário para a luz a partir de azimute/elevação em graus.
pub fn light_dir(az: f32, el: f32) -> Vec3 {
    let (a, e) = (az.to_radians(), el.to_radians());
    Vec3::new(a.sin() * e.cos(), e.sin(), a.cos() * e.cos()).normalize()
}

type P2 = [f32; 2];

/// Papel de cada segmento: primeiro os ossos, depois os elos das correntes, que herdam o do osso.
fn papeis(posed: &pose::Posed) -> Vec<raster::Papel> {
    use raster::Papel::*;
    let de = |b: Bone| match b {
        Bone::ArmL => Braco(0, true),
        Bone::ArmR => Braco(1, true),
        Bone::ForearmL | Bone::HandL => Braco(0, false),
        Bone::ForearmR | Bone::HandR => Braco(1, false),
        Bone::Hips | Bone::ThighL | Bone::ThighR | Bone::ShinL | Bone::ShinR => Perna,
        Bone::Head => Cabeca,
        _ => Resto,
    };
    posed.segs.iter().enumerate().map(|(i, s)| Bone::ALL.get(s.carrier.unwrap_or(i)).map_or(Resto, |&b| de(b))).collect()
}

/// A mão do lado `k` (0 = esquerda) está atrás do corpo neste quadro, com o tronco de frente.
fn recuou(posed: &pose::Posed, f: usize, k: usize, leg: f32) -> bool {
    let x = &posed.xf[f];
    let z = |b: Bone| x[b as usize].p.z;
    let mao = z([Bone::HandL, Bone::HandR][k]);
    posed.face[f] > 0.5 && mao < (z(Bone::Hips) + z(Bone::Chest)) * 0.5 - leg * 0.07
}

/// Gera a animação. A paleta pode ganhar rampas de efeito (fogo, rastro), nunca cores soltas.
pub fn animate(s: &Sprite, pal: &mut Palette, rig: &Rig, clip: &Clip, opt: &RenderOpt) -> Res<Anim> {
    rig.validate()?;
    if clip.frames.is_empty() {
        return Err(format!("clipe '{}' sem quadros", clip.name));
    }
    for r in &rig.ramps {
        match pal.ramps.iter().position(|q| q.name == r.name) {
            Some(k) => pal.ramps[k] = r.clone(),
            None => pal.ramps.push(r.clone()),
        }
    }
    let act = clip.name.clone();
    let swap = rig.cast_hand == "l" && (act.starts_with("cast") || act == "throw");
    let own_clip = if swap { Some(pose::mirrored(clip)) } else if act == "death" { Some(pose::unturned(clip)) } else { None };
    let clip = own_clip.as_ref().unwrap_or(clip);
    let (rig, gear) = weapons::equip(rig, &act, opt.weapon.as_deref(), pal);
    let rig = &rig;
    let mut geo = relief::build(s, pal, rig);
    if geo.is_empty() {
        return Err("o rig nao cobre nenhum pixel do sprite".into());
    }
    let mut hold = [None, None];
    // (arma, foi colocada pelo programa)
    let mut held: Option<(&'static weapons::Spec, bool)> = None;
    let mut bow = None;
    for g in gear {
        hold[g.left as usize] = Some(weapons::carry(g.spec, g.left));
        if g.spec.name == "bow" {
            bow = Some(g.spec);
        } else if !g.left {
            held = Some((g.spec, true));
        }
        geo.push(g.geo);
    }
    if held.is_none() && geo.iter().any(|g| g.kind == "weapon") && bow.is_none() {
        held = rig.weapon.as_deref().and_then(weapons::spec).map(|w| (w, false));
    }
    let posed = pose::pose(rig, clip, opt, hold);
    let trail_ramp: Vec<u8> = match held {
        Some((w, added)) if act.starts_with("attack") && !w.trail.is_empty() => {
            let k = pf_vfx::ensure_ramp(pal, if rig.trail.is_empty() || added { w.trail } else { &rig.trail })?;
            pal.ramps[k].idx.clone()
        }
        _ => vec![],
    };
    let wood = pal.ensure([168, 108, 66], 0.10);
    let steel = pal.ensure([208, 221, 230], 0.08);
    let clarao = clip.events.iter().find(|e| e.name == "clarao").map(|e| (e.frame, pal.clarao()));
    let ground_ink = if geo.iter().any(|g| g.kind == "shadow") { 0 } else { pal.ensure([61, 63, 82], 0.05) };

    // Folga para o alcance do golpe (braço + arma); o excesso é cortado no fim.
    let alcance = {
        let sg = &posed.segs[Bone::WeaponR as usize];
        let d = |a: P2, b: P2| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
        d(sg.a, sg.b) + d(rig.j("shoulder_r"), rig.j("elbow_r")) + d(rig.j("elbow_r"), rig.j("hand_r")) + rig.leg_len() * 0.6
    };
    let m = (alcance as i32).clamp(72, 600);
    let c = raster::Canvas { w: s.w + 2 * m as usize, h: s.h + 2 * m as usize, ox: m, oy: m };
    // Sem a luz da imagem no rig, vale luz de frente: supor que é igual à pedida anularia o pedido.
    let src = rig.light.unwrap_or([0.0, 55.0]);
    let sh = raster::Shade { light: light_dir(opt.light_az, opt.light_el), source: light_dir(src[0], src[1]), strength: opt.light_strength, sin_pitch: opt.cam_pitch.to_radians().sin() };
    let skins: Vec<_> = geo.iter().map(|g| raster::skin(g, rig, &posed)).collect();
    // A histerese da luz é sequencial; em loops, uma volta de aquecimento fecha a emenda.
    let mut hist: Vec<Vec<i8>> = geo.iter().map(|g| vec![0; g.tex.len()]).collect();
    let n = clip.frames.len();
    let warm = if clip.looped { n } else { 0 };
    let mut states = vec![];
    for k in 0..warm + n {
        let f = k % n;
        for (g, (sk, h)) in geo.iter().zip(skins.iter().zip(hist.iter_mut())) {
            raster::advance(g, sk, &posed.xf[f], &sh, h);
        }
        if k >= warm {
            states.push(hist.clone());
        }
    }
    // Ponto do segmento `b` (na imagem) levado ao quadro `f`, em pixels do quadro.
    let on = |f: usize, b: Bone, q: P2| -> P2 {
        let v = posed.xf[f][b as usize].at(pose::up(q));
        [v.x + m as f32, -v.y + v.z * sh.sin_pitch + m as f32]
    };
    let shot = clip.events.iter().find(|e| e.name == "projetil").map(|e| e.frame);
    let hand_flame = geo.iter().position(|g| g.kind == "flame" && rig.parts[g.part].bones.iter().any(|b| b == if swap { "hand_l" } else { "hand_r" }));
    // Fogo na mão: sai com a magia, renasce depois; apaga na morte.
    let level = |f: usize, is_hand: bool| -> f32 {
        let t = f as f32 / (n - 1).max(1) as f32;
        match (act.as_str(), shot) {
            ("death", _) => 1.0 - ((t - 0.25) / 0.5).clamp(0.0, 1.0),
            ("roll", _) => 0.62,
            (a, Some(e)) if is_hand && a.starts_with("cast") => match f as i32 - e as i32 {
                i32::MIN..=-1 => 1.0,
                0 | 1 if n > e + 2 => 0.0,
                d => (0.25 + 0.75 * d as f32 / (n - 1 - e).max(1) as f32).min(1.0),
            },
            _ => 1.0,
        }
    };
    let blades: Vec<Option<(P2, P2)>> = (0..n)
        .map(|f| {
            held.map(|_| {
                let b = Bone::WeaponR;
                let sg = &posed.segs[b as usize];
                // Só a metade de fora da lâmina deixa rastro: o arco fica fino e não tapa o corpo.
                let q = [sg.a[0] + (sg.b[0] - sg.a[0]) * 0.46, sg.a[1] + (sg.b[1] - sg.a[1]) * 0.46];
                (on(f, b, q), on(f, b, sg.b))
            })
        })
        .collect();
    // O rastro só existe depois da preparação (o quadro mais demorado antes do golpe).
    let hit = clip.events.iter().find(|e| e.name == "golpe").map_or(0, |e| e.frame);
    let antic = (0..hit).max_by_key(|&k| clip.frames[k].ms).unwrap_or(0);

    let p: &Palette = pal;
    let papel = papeis(&posed);
    // Mão que segura arma, fogo ou orbe não troca de camada: o objeto ficaria flutuando.
    let livre = [["weapon_l", "hand_l"], ["weapon_r", "hand_r"]].map(|b| {
        !geo.iter().any(|g| rig.parts.get(g.part).is_some_and(|p| p.bones.iter().any(|o| *o == b[0]) || matches!(g.kind.as_str(), "flame" | "orb" | "weapon") && p.bones.iter().any(|o| *o == b[1])))
    });
    // Parte feita só de braço: é o que sai de cena ao refazer uma lasca.
    let braco: Vec<bool> = geo.iter().map(|g| g.kind == "body" && rig.parts.get(g.part).is_some_and(|p| !p.bones.is_empty() && p.bones.iter().all(|b| ["arm_l", "arm_r", "forearm_l", "forearm_r", "hand_l", "hand_r"].contains(&b.as_str())))).collect();
    let frames: Vec<Sprite> = (0..n)
        .into_par_iter()
        .map(|f| {
            let atras = [0, 1].map(|k| livre[k] && recuou(&posed, f, k, rig.leg_len()));
            let desenha = |sem_bracos: bool| {
                let mut l = raster::Layer::new(&c);
                for (gi, g) in geo.iter().enumerate() {
                    if matches!(g.kind.as_str(), "shadow" | "flame" | "orb") || sem_bracos && braco[gi] {
                        continue;
                    }
                    raster::splat(&mut l, &c, g, &skins[gi], &posed, f, p, &states[f][gi], sh.sin_pitch, atras);
                }
                raster::resolve(&l, &c, p)
            };
            let (mut out, dono) = desenha(false);
            let fora = raster::lascas(&out, &dono, &papel, livre, (rig.leg_len() * 0.07).round().max(1.0) as usize + 1);
            if !fora.is_empty() {
                let (sem, _) = desenha(true);
                fora.iter().for_each(|&i| out.px[i] = sem.px[i]);
            }
            if bow.is_some() {
                let sg = &posed.segs[Bone::WeaponL as usize];
                let len = sg.a[1] - sg.b[1];
                let vx = -4.4 * (rig.leg_len() / 45.0).clamp(0.45, 2.5);
                let ends = [on(f, Bone::WeaponL, [sg.a[0] + vx, sg.a[1] - len * 0.92]), on(f, Bone::WeaponL, [sg.a[0] + vx, sg.a[1] + len * 0.92])];
                let grip = on(f, Bone::WeaponL, sg.a);
                let hr = &posed.segs[Bone::HandR as usize];
                let hand = on(f, Bone::HandR, hr.b);
                bowstring(&mut out, ends, grip, hand, f, shot.unwrap_or(n), rig.leg_len(), wood, steel);
            }
            if !trail_ramp.is_empty() {
                // O rastro corre por trás da cabeça: na hora do golpe o rosto continua à vista.
                let cabeca: Vec<(usize, u8)> = (0..out.px.len()).filter(|&i| out.px[i] != 0 && papel.get(dono[i] as usize) == Some(&raster::Papel::Cabeca)).map(|i| (i, out.px[i])).collect();
                slash(&mut out, &trail_ramp, &blades, f, (antic, hit + 2));
                cabeca.iter().for_each(|&(i, q)| out.px[i] = q);
            }
            if let Some((_, t)) = clarao.as_ref().filter(|c| c.0 == f) {
                out.trocar(t);
            }
            let phase = f as f32 / n as f32;
            let dx = ((posed.xf[f][0].p.x - posed.xf[0][0].p.x) * 0.9).round() as i32;
            for (gi, g) in geo.iter().enumerate() {
                match g.kind.as_str() {
                    "shadow" => shadow(&mut out, g, &c, posed.air[f], rig.leg_len(), dx),
                    "flame" | "orb" => live(&mut out, g, &skins[gi], &posed.xf[f], &c, phase, sh.sin_pitch, level(f, Some(gi) == hand_flame), posed.face[f] >= 0.0),
                    _ => {}
                }
            }
            if ground_ink != 0 {
                let (al, ar) = (rig.j("ankle_l"), rig.j("ankle_r"));
                let k = (1.0 - posed.air[f] / rig.leg_len() * 0.45).clamp(0.45, 1.0);
                let rx = ((al[0] - ar[0]).abs() * 0.5 + rig.leg_len() * 0.42) * k * if act == "death" && f * 2 > n { 1.35 } else { 1.0 };
                ellipse(&mut out, [(al[0] + ar[0]) * 0.5 + m as f32 + dx as f32, rig.ground_y() + m as f32 - rx * 0.06], rx, rx * 0.19, ground_ink);
            }
            out
        })
        .collect();
    let bb = frames.iter().filter_map(|f| f.bbox()).reduce(|a, b| a.union(&b)).ok_or("animacao vazia")?;
    let r = Rect { x0: bb.x0 - 1, y0: bb.y0 - 1, x1: bb.x1 + 1, y1: bb.y1 + 1 };
    let gx = (rig.j("ankle_l")[0] + rig.j("ankle_r")[0]) * 0.5;
    let pivot = (gx.round() as i32 + m - r.x0, rig.ground_y().round() as i32 + m - r.y0);
    let tip = |f: usize, b: Bone| on(f, b, posed.segs[b as usize].b);
    let events = clip
        .events
        .iter()
        .filter(|e| e.frame < n)
        .map(|e| {
            let f = e.frame;
            let q = match e.name.as_str() {
                "contato_e" => tip(f, Bone::FootL),
                "contato_d" => tip(f, Bone::FootR),
                "golpe" if held.is_some() => tip(f, Bone::WeaponR),
                "golpe" if act == "attack_kick" => tip(f, Bone::FootR),
                "golpe" => tip(f, Bone::HandR),
                "projetil" => match hand_flame {
                    Some(g) => {
                        let a = geo[g].area;
                        let b = if swap { Bone::HandL } else { Bone::HandR };
                        on(f, b, [(a.x0 + a.x1) as f32 * 0.5, a.y1 as f32 - (a.x1 - a.x0) as f32 * 0.4])
                    }
                    None if bow.is_some() => on(f, Bone::WeaponL, posed.segs[Bone::WeaponL as usize].a),
                    None if held.is_some() => tip(f, Bone::WeaponR),
                    None => tip(f, if swap { Bone::HandL } else { Bone::HandR }),
                },
                _ => tip(f, Bone::Hips),
            };
            AnimEvent { frame: f, name: e.name.clone(), x: q[0].round() as i32 - r.x0, y: q[1].round() as i32 - r.y0 }
        })
        .collect();
    Ok(Anim {
        name: act.clone(),
        frames: frames.iter().zip(&clip.frames).map(|(s, f)| Frame { sprite: s.crop(r), ms: f.ms }).collect(),
        looped: clip.looped,
        events,
        pivot,
        speed_px_s: stance_speed(&posed, clip).unwrap_or(clip.speed * rig.leg_len()),
        source: clip.source.clone(),
    })
}

/// Deslocamento do pé apoiado entre quadros vizinhos: (quadro, pé, avanço em px na tela, segundos).
pub fn stance_steps(posed: &pose::Posed, clip: &Clip) -> Vec<(usize, usize, f32, f32)> {
    let n = clip.frames.len();
    let mut v = vec![];
    for f in 0..n {
        let g = (f + 1) % n;
        if g == 0 && !clip.looped {
            break;
        }
        for (k, b) in [(0usize, Bone::FootL), (1, Bone::FootR)] {
            if clip.frames[f].contact[k] && clip.frames[g].contact[k] {
                let x = |q: usize| posed.xf[q][b as usize].p.x;
                v.push((f, k, x(g) - x(f), clip.frames[f].ms as f32 / 1000.0));
            }
        }
    }
    v
}

/// Velocidade na tela com que o jogo deve mover o sprite para o pé apoiado não deslizar.
fn stance_speed(posed: &pose::Posed, clip: &Clip) -> Option<f32> {
    if !clip.looped || clip.speed <= 0.0 {
        return None;
    }
    let v = stance_steps(posed, clip);
    let (d, t) = v.iter().fold((0.0, 0.0), |a, s| (a.0 + s.2, a.1 + s.3));
    if t > 0.0 { Some((d / t).abs()) } else { None }
}

/// Rastro da lâmina: aparece nos quadros rápidos e se desfaz no quadro seguinte.
fn slash(out: &mut Sprite, ramp: &[u8], blades: &[Option<(P2, P2)>], f: usize, span: (usize, usize)) {
    let at = |k: usize| blades[k].unwrap_or(([0.0; 2], [0.0; 2]));
    let len = |k: usize| { let (a, b) = at(k); ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt() };
    let fast = |k: usize| {
        if k <= span.0 || k > span.1 || k + 1 >= blades.len() {
            return false;
        }
        let (a, b) = (at(k - 1).1, at(k).1);
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt() > len(k) * 0.65
    };
    let arc = |k0: usize, k1: usize, from: f32| -> Vec<(P2, P2)> {
        let mut v = vec![];
        for k in k0..k1 {
            let ((a0, t0), (a1, t1)) = (at(k), at(k + 1));
            let ang = |a: P2, t: P2| (t[1] - a[1]).atan2(t[0] - a[0]);
            let (g0, g1) = (ang(a0, t0), ang(a1, t1));
            let mut d = g1 - g0;
            while d > std::f32::consts::PI { d -= std::f32::consts::TAU }
            while d < -std::f32::consts::PI { d += std::f32::consts::TAU }
            let (l0, l1) = (len(k), len(k + 1));
            for q in 0..6 {
                let t = q as f32 / 6.0;
                let b = [a0[0] + (a1[0] - a0[0]) * t, a0[1] + (a1[1] - a0[1]) * t];
                let (g, l) = (g0 + d * t, l0 + (l1 - l0) * t);
                v.push((b, [b[0] + g.cos() * l, b[1] + g.sin() * l]));
            }
        }
        v.push(at(k1));
        let cut = (v.len() as f32 * from) as usize;
        v.split_off(cut.min(v.len() - 2))
    };
    if fast(f) {
        let k0 = if f >= 2 && fast(f - 1) { f - 2 } else { f - 1 };
        pf_vfx::draw_slash(out, ramp, &arc(k0, f, 0.0));
    } else if f >= 1 && fast(f - 1) {
        // Dissipa: só a parte nova, em tons baixos, atrás do personagem.
        let mut t = Sprite::new(out.w, out.h);
        let k0 = if f >= 3 && fast(f - 2) { f - 3 } else { f - 2 };
        pf_vfx::draw_slash(&mut t, &ramp[..ramp.len().div_ceil(2)], &arc(k0, f - 1, 0.45));
        out.blit_under(&t, 0, 0);
    }
}

fn line(out: &mut Sprite, a: P2, b: P2, i: u8) {
    let n = (b[0] - a[0]).abs().max((b[1] - a[1]).abs()).ceil().max(1.0) as i32;
    for k in 0..=n {
        let t = k as f32 / n as f32;
        out.set((a[0] + (b[0] - a[0]) * t).floor() as i32, (a[1] + (b[1] - a[1]) * t).floor() as i32, i);
    }
}

/// Corda e flecha: a corda acompanha a mão até o disparo; no quadro do disparo a flecha já partiu.
#[allow(clippy::too_many_arguments)]
fn bowstring(out: &mut Sprite, ends: [P2; 2], grip: P2, hand: P2, f: usize, shot: usize, leg: f32, wood: u8, steel: u8) {
    let mid = [(ends[0][0] + ends[1][0]) * 0.5, (ends[0][1] + ends[1][1]) * 0.5];
    let away = ((hand[0] - mid[0]).powi(2) + (hand[1] - mid[1]).powi(2)).sqrt();
    let nocked = f < shot && away < leg * 1.1 && f > 0;
    let nock = if nocked { hand } else { mid };
    line(out, ends[0], nock, steel);
    line(out, nock, ends[1], steel);
    if nocked || f == shot {
        let d = [grip[0] - nock[0], grip[1] - nock[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let d = if nocked && l > 4.0 { [d[0] / l, d[1] / l] } else { [(grip[0] - hand[0]).signum(), 0.0] };
        let (go, long) = (if f == shot { leg * 0.5 } else { 0.0 }, leg * 0.86);
        let a = [nock[0] + d[0] * go, nock[1] + d[1] * go];
        let b = [a[0] + d[0] * long, a[1] + d[1] * long];
        line(out, a, b, wood);
        // Ponta e penas.
        for (k, w) in [(0.0f32, 0i32), (1.0, 1), (2.0, 1)] {
            for q in -w..=w {
                out.set((b[0] - d[0] * k - d[1] * q as f32).floor() as i32, (b[1] - d[1] * k + d[0] * q as f32).floor() as i32, steel);
            }
        }
        for k in 0..3 {
            for q in [-1.0f32, 1.0] {
                out.set((a[0] + d[0] * k as f32 - d[1] * q).floor() as i32, (a[1] + d[1] * k as f32 + d[0] * q).floor() as i32, steel);
            }
        }
    }
}

/// Sombra de contato para quem não trouxe sombra na imagem.
fn ellipse(out: &mut Sprite, c: P2, rx: f32, ry: f32, i: u8) {
    for y in (c[1] - ry).floor() as i32..=(c[1] + ry).ceil() as i32 {
        for x in (c[0] - rx).floor() as i32..=(c[0] + rx).ceil() as i32 {
            let d = ((x as f32 + 0.5 - c[0]) / rx).powi(2) + ((y as f32 + 0.5 - c[1]) / ry).powi(2);
            if d <= 1.0 && !out.opaque(x, y) {
                out.set(x, y, i);
            }
        }
    }
}

/// Sombra no chão: acompanha o quadril e encolhe quando o personagem sai do chão.
fn shadow(out: &mut Sprite, g: &relief::PartGeo, c: &raster::Canvas, air: f32, leg: f32, dx: i32) {
    let k = (1.0 - air / leg * 0.45).clamp(0.45, 1.0);
    let (cx, cy) = ((g.area.x0 + g.area.x1) as f32 * 0.5, (g.area.y0 + g.area.y1) as f32 * 0.5);
    for y in g.area.y0..g.area.y1 {
        for x in g.area.x0..g.area.x1 {
            let (u, v) = (((x as f32 + 0.5 - cx) / k + cx).floor() as i32, ((y as f32 + 0.5 - cy) / k + cy).floor() as i32);
            if u < g.area.x0 || v < g.area.y0 || u >= g.area.x1 || v >= g.area.y1 {
                continue;
            }
            let q = g.cell[(v - g.area.y0) as usize * (g.area.x1 - g.area.x0) as usize + (u - g.area.x0) as usize];
            if q != usize::MAX && !out.opaque(x + dx + c.ox, y + c.oy) {
                out.set(x + dx + c.ox, y + c.oy, g.tex[q].i);
            }
        }
    }
}

/// Fogo e orbe da própria imagem, vivos: ondulam em pixels inteiros sem perder a forma.
/// `level` 0..1 encolhe até apagar; `front` = o corpo está de frente (senão fica atrás dele).
#[allow(clippy::too_many_arguments)]
fn live(out: &mut Sprite, g: &relief::PartGeo, sk: &[Vec<(usize, f32)>], xf: &[pose::Xf], c: &raster::Canvas, phase: f32, sin_pitch: f32, level: f32, front: bool) {
    let Some(&(seg, _)) = sk.first().and_then(|s| s.first()) else { return };
    if level < 0.18 {
        return;
    }
    let x = &xf[seg];
    let (cx, base) = ((g.area.x0 + g.area.x1) as f32 * 0.5, g.area.y1 as f32 - 1.0);
    let cy = (g.area.y0 + g.area.y1) as f32 * 0.5;
    // Só translada com a mão: chama aponta sempre para cima.
    let anchor = pose::up(if g.kind == "flame" { [cx, base] } else { [cx, cy] });
    let v = x.at(anchor);
    let (dx, dy) = ((v.x - anchor.x).round() as i32, (-(v.y - anchor.y) + v.z * sin_pitch).round() as i32);
    let tau = std::f32::consts::TAU;
    let h = (g.area.y1 - g.area.y0) as f32;
    let w = (g.area.x1 - g.area.x0) as f32;
    for y in g.area.y0..g.area.y1 {
        for px in g.area.x0..g.area.x1 {
            // Mapeamento inverso: de onde na textura vem este pixel.
            let (u, vv) = if g.kind == "flame" {
                let (qx, qy) = ((px as f32 + 0.5 - cx) / level + cx, base - (base - y as f32) / level);
                let up = ((base - qy) / h).clamp(0.0, 1.0);
                let a = up.powf(1.25) * 2.6;
                let off = a * (tau * (up * 1.35 - phase)).sin() + a * 0.5 * (tau * (up * 2.7 - 2.0 * phase) + 1.3).sin();
                let lift = up.powf(1.6) * 1.8 * (tau * (phase - up * 0.6)).sin();
                ((qx - off).floor() as i32, (qy + 0.5 + lift).floor() as i32)
            } else {
                let (rx, ry) = ((px as f32 + 0.5 - cx) / level, (y as f32 + 0.5 - cy) / level);
                let d = (rx * rx + ry * ry).sqrt() / (w * 0.5);
                let k = 1.0 + 0.07 * (tau * phase).sin() * (1.0 - d * 0.4);
                let a = 0.32 * d * (tau * phase + d * 2.0).sin();
                let (s, co) = a.sin_cos();
                (((rx * co - ry * s) / k + cx).floor() as i32, ((rx * s + ry * co) / k + cy).floor() as i32)
            };
            if u < g.area.x0 || vv < g.area.y0 || u >= g.area.x1 || vv >= g.area.y1 {
                continue;
            }
            let q = g.cell[(vv - g.area.y0) as usize * (g.area.x1 - g.area.x0) as usize + (u - g.area.x0) as usize];
            if q != usize::MAX {
                let (ox, oy) = (px + dx + c.ox, y + dy + c.oy);
                // Parte com z baixo fica atrás do corpo.
                if g.z >= 0.0 && front || !out.opaque(ox, oy) {
                    out.set(ox, oy, g.tex[q].i);
                }
            }
        }
    }
}

/// Boneco-palito do clipe, para conferir movimento antes de vestir o personagem.
pub fn stick_strip(clip: &Clip, opt: &RenderOpt, cell: usize) -> (Sprite, Palette) {
    let pal = Palette::from_colors(&[[60, 62, 74], [240, 240, 235], [80, 230, 120], [250, 90, 90], [255, 210, 80]]);
    let mut out = Sprite::new(cell * clip.frames.len().max(1), cell);
    let yaw = pf_motion::Quat::from_rotation_y(opt.cam_yaw.to_radians());
    let u = cell as f32 * 0.23;
    for (k, f) in clip.frames.iter().enumerate() {
        let d = |b: Bone, l: f32| yaw * f.dir(b) * l * u;
        let hips = yaw * f.root * u * 1.9 + Vec3::new(0.0, u * 2.0, 0.0);
        let mut seg = |a: Vec3, b: Vec3, i: u8| {
            let q = |v: Vec3| (cell as f32 * (k as f32 + 0.5) + v.x, cell as f32 * 0.93 - v.y);
            let (a, b) = (q(a), q(b));
            let n = ((a.0 - b.0).abs().max((a.1 - b.1).abs()) * 2.0) as i32 + 1;
            for t in 0..=n {
                let t = t as f32 / n as f32;
                out.set((a.0 + (b.0 - a.0) * t) as i32, (a.1 + (b.1 - a.1) * t) as i32, i);
            }
        };
        let ch = hips + d(Bone::Spine, 0.6);
        let nk = ch + d(Bone::Chest, 0.55);
        seg(hips, ch, 2);
        seg(ch, nk, 2);
        seg(nk, nk + d(Bone::Head, 0.5), 2);
        for (arm, fo, wp, th, shn, ft, sg, i) in [(Bone::ArmL, Bone::ForearmL, Bone::WeaponL, Bone::ThighL, Bone::ShinL, Bone::FootL, 1.0, 3u8), (Bone::ArmR, Bone::ForearmR, Bone::WeaponR, Bone::ThighR, Bone::ShinR, Bone::FootR, -1.0, 4)] {
            let sho = nk + yaw * (f.rot[Bone::Chest as usize] * Vec3::new(sg * 0.32, -0.08, 0.0)) * u;
            let e = sho + d(arm, 0.55);
            let w = e + d(fo, 0.5);
            seg(nk, sho, i);
            seg(sho, e, i);
            seg(e, w, i);
            if sg < 0.0 {
                seg(w, w + d(wp, 0.9), 5);
            }
            let hp = hips + yaw * (f.rot[0] * Vec3::new(sg * 0.18, 0.0, 0.0)) * u;
            let kn = hp + d(th, 0.95);
            let an = kn + d(shn, 0.95);
            seg(hips, hp, i);
            seg(hp, kn, i);
            seg(kn, an, i);
            seg(an, an + d(ft, 0.3), i);
        }
    }
    (out, pal)
}

/// Ações genéricas ("attack") viram o golpe da arma do personagem.
pub fn resolve_action(rig: &Rig, lib: &Library, action: &str) -> String {
    let has = |n: &str| lib.actions().iter().any(|a| a.0 == n);
    if has(action) {
        return action.to_string();
    }
    if action == "attack" {
        let w = rig.weapon.as_deref().unwrap_or("unarmed");
        let n = format!("attack_{}", if w == "none" { "unarmed" } else { w });
        if has(&n) {
            return n;
        }
    }
    action.to_string()
}

/// O que "attack" e "attack_2" querem dizer para este personagem.
pub fn golpes(rig: &Rig, lib: &Library) -> Vec<String> {
    let um = resolve_action(rig, lib, "attack");
    let dois = match um.as_str() { "attack_sword" => "attack_sword_2", "attack_greatsword" => "attack_spin", "attack_unarmed" => "attack_kick", "attack_axe" => "attack_sword", _ => "" };
    [um.as_str(), dois].into_iter().filter(|n| !n.is_empty()).map(String::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn root() -> &'static Path {
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
    }
    fn mage() -> (Sprite, Palette, Rig) {
        let (s, p) = pf_core::io::load_png(root().join("crates/pf-rig/tests/mago/sprite.png")).unwrap();
        (s, p, Rig::load(&root().join("crates/pf-rig/tests/mago/rig.json")).unwrap())
    }
    fn lib() -> Library {
        Library::load(&root().join("assets")).unwrap()
    }
    fn still(name: &str) -> Clip {
        let f = pf_motion::ClipFrame { ms: 100, root: Vec3::ZERO, rot: [pf_motion::Quat::IDENTITY; pf_motion::BONES], contact: [true; 2], giro: 0.0 };
        Clip { name: name.into(), looped: true, frames: vec![f], events: vec![], speed: 0.0, source: "teste".into() }
    }

    #[test]
    fn em_repouso_o_corpo_sai_identico_ao_original() {
        let (s, mut p, rig) = mage();
        let opt = RenderOpt { light_strength: 0.0, cam_yaw: 0.0, ..Default::default() };
        let mut c = still("idle");
        c.frames[0].root.y = 0.0;
        let a = animate(&s, &mut p, &rig, &c, &opt).unwrap();
        let f = &a.frames[0].sprite;
        // Alinha pelo pivô e compara fora das partes vivas (fogo, orbe) e das molas, que se mexem sempre.
        let geo = relief::build(&s, &p, &rig);
        let (px, py) = ((rig.j("ankle_l")[0] + rig.j("ankle_r")[0]) * 0.5, rig.ground_y());
        let (dx, dy) = (a.pivot.0 - px.round() as i32, a.pivot.1 - py.round() as i32);
        let (mut same, mut all) = (0, 0);
        for g in geo.iter().filter(|g| matches!(rig.parts[g.part].name.as_str(), "cabeca" | "tronco" | "mao_d" | "mao_e" | "cajado")) {
            for t in g.tex.iter().filter(|t| t.y >= 0 && t.x >= 0 && s.opaque(t.x, t.y) && s.get(t.x, t.y) == t.i) {
                all += 1;
                same += (f.get(t.x + dx, t.y + dy) == t.i) as usize;
            }
        }
        assert!(all > 1500 && same as f32 / all as f32 > 0.93, "{same}/{all}");
    }

    #[test]
    fn rosto_sai_igual_em_todos_os_quadros_do_ciclo() {
        let (s, p0, rig) = mage();
        let geo = relief::build(&s, &p0, &rig);
        let cab = geo.iter().find(|g| rig.parts[g.part].name == "cabeca").unwrap();
        let opt = RenderOpt { light_strength: 0.0, ..Default::default() };
        let (sp, h) = (opt.cam_pitch.to_radians().sin(), Bone::Head as usize);
        let (px, py) = (((rig.j("ankle_l")[0] + rig.j("ankle_r")[0]) * 0.5).round() as i32, rig.ground_y().round() as i32);
        for nome in ["idle", "walk", "run", "float"] {
            let c = lib().get(nome, &Default::default()).unwrap();
            let posed = pose::pose(&rig, &c, &opt, [None, None]);
            let passo: Vec<(f32, f32)> = posed.xf.iter().map(|f| { let d = f[h].p - f[h].o; (d.x, -d.y + d.z * sp) }).collect();
            for (f, d) in posed.xf.iter().zip(&passo) {
                assert!(f[h].r.dot(posed.xf[0][h].r).abs() > 0.99999, "{nome}: a cabeça gira no ciclo");
                assert!((d.0 - d.0.round()).abs() < 1e-3 && (d.1 - d.1.round()).abs() < 1e-3, "{nome}: posição quebrada {d:?}");
            }
            if nome != "idle" {
                continue;
            }
            // Parado e sem luz, cada quadro traz o rosto da imagem, pixel a pixel.
            let a = animate(&s, &mut p0.clone(), &rig, &c, &opt).unwrap();
            for (f, d) in a.frames.iter().zip(&passo) {
                let (dx, dy) = (a.pivot.0 - px + d.0.round() as i32, a.pivot.1 - py + d.1.round() as i32);
                let t: Vec<bool> = cab.tex.iter().filter(|t| s.opaque(t.x, t.y) && s.get(t.x, t.y) == t.i).map(|t| f.sprite.get(t.x + dx, t.y + dy) == t.i).collect();
                let ok = t.iter().filter(|v| **v).count() as f32 / t.len() as f32;
                assert!(ok > 0.95, "rosto {ok:.3} igual ao desenho");
            }
        }
    }

    /// Boneco de 72x128 com uma cor por material; `abre` afasta os pulsos do corpo e `mecha` desce o
    /// cabelo (cor 2) ao lado do pescoço.
    fn boneco(abre: f32, mecha: bool, cor_do_corpo: u8) -> (Sprite, Palette, Vec<PontoPose>) {
        let pal = Palette::from_colors(&[[20, 18, 30], [190, 205, 230], [240, 200, 165], [50, 62, 90], [90, 55, 40]]);
        let mut s = Sprite::new(72, 128);
        let mut bloco = |x0: i32, y0: i32, x1: i32, y1: i32, c: u8| (y0..y1).for_each(|y| (x0..x1).for_each(|x| s.set(x, y, c)));
        bloco(24, 4, 48, 18, 2);
        bloco(26, 18, 46, 34, 3);
        bloco(33, 34, 39, 38, 3);
        bloco(25, 38, 47, 70, cor_do_corpo);
        bloco(26, 70, 35, 120, 5);
        bloco(37, 70, 46, 120, 5);
        if mecha {
            bloco(46, 12, 50, 50, 2);
        }
        let p = |n: &str, x: f32, y: f32| (n.to_string(), x, y, 0.9);
        let mut l = vec![p("nariz", 36.0, 26.0)];
        for (lado, sg) in [("esq", 1.0f32), ("dir", -1.0)] {
            l.push(p(&format!("ombro_{lado}"), 36.0 + 10.0 * sg, 42.0));
            l.push(p(&format!("cotovelo_{lado}"), 36.0 + (12.0 + abre * 0.5) * sg, 55.0));
            l.push(p(&format!("pulso_{lado}"), 36.0 + (12.0 + abre) * sg, 68.0));
            l.push(p(&format!("quadril_{lado}"), 36.0 + 5.0 * sg, 70.0));
            l.push(p(&format!("joelho_{lado}"), 36.0 + 5.0 * sg, 94.0));
            l.push(p(&format!("tornozelo_{lado}"), 36.0 + 5.0 * sg, 116.0));
        }
        for x in 0..l.len() {
            if l[x].0.starts_with("pulso") || l[x].0.starts_with("cotovelo") {
                let (a, b) = (l[x].1 as i32, l[x].2 as i32);
                (b - 7..b + 7).for_each(|y| (a - 3..a + 3).for_each(|x| s.set(x, y, 4)));
            }
        }
        (s, pal, l)
    }

    #[test]
    fn rig_automatico_entende_pose_de_modelo_cabelo_e_maos_vazias() {
        let (s, p, l) = boneco(16.0, true, 4);
        let r = rig_da_pose(&s, &p, &l);
        assert_eq!((r.relax, r.weapon.as_deref(), r.cast_hand.as_str()), (1.0, Some("none"), "l"));
        let k = r.parts.iter().position(|q| q.name == "cabelo_e").expect("a mecha não foi achada");
        // Mecha comprida balança presa à cabeça, com limite; atrás dela a cabeça tem cabelo.
        assert_eq!((r.parts[k].bones[0].as_str(), r.chains.len(), r.chains[0].parent.as_str()), ("cabelo_e", 1, "head"));
        assert!(r.chains[0].limit.is_some() && r.parts.iter().any(|q| q.name == "cabeca" && !q.fill.is_empty()));
        r.validate().unwrap();
        let dono = relief::ownership(&s, &r);
        assert!((40..50).all(|y| dono[y * s.w + 48] == Some(k)), "a mecha ao lado do pescoço é da cabeça");
        assert!(dono[60 * s.w + 36] != Some(k), "o tronco não é cabelo");
        // Braços ao lado do corpo: a pose da imagem fica como está. Sem mecha, sem parte extra.
        let (s, p, l) = boneco(1.0, false, 4);
        let r = rig_da_pose(&s, &p, &l);
        assert!(r.relax == 0.0 && r.chains.is_empty() && r.parts.iter().all(|q| !q.name.starts_with("cabelo")));
        // Capuz da mesma cor da roupa não é cabelo.
        let (s, p, l) = boneco(1.0, true, 2);
        assert!(rig_da_pose(&s, &p, &l).parts.iter().all(|q| !q.name.starts_with("cabelo")));
    }

    #[test]
    fn orelha_e_da_cabeca_mas_lanca_e_braco_erguido_nao() {
        // `x0..x1, y0..y1` da cor 3 (pele); devolve se o rig automático dá o ponto (x, y) à cabeça.
        let testa = |blocos: &[[i32; 4]], pulso: Option<(f32, f32)>, ponto: (i32, i32)| {
            let (mut s, p, mut l) = boneco(1.0, false, 4);
            for b in blocos {
                (b[1]..b[3]).for_each(|y| (b[0]..b[2]).for_each(|x| s.set(x, y, 3)));
            }
            if let (Some(q), Some(k)) = (pulso, l.iter().position(|k| k.0 == "pulso_esq")) {
                (l[k].1, l[k].2) = q;
            }
            let r = rig_da_pose(&s, &p, &l);
            r.validate().unwrap();
            relief::ownership(&s, &r)[ponto.1 as usize * s.w + ponto.0 as usize].is_some_and(|k| r.parts[k].name == "cabeca")
        };
        let (dir, esq) = ([46, 20, 66, 24], [6, 20, 26, 24]);
        assert!(testa(&[dir, esq], None, (64, 22)) && testa(&[dir, esq], None, (7, 22)), "ponta da orelha");
        // Encostada na cabeça, mas segue até a mão: é lança.
        assert!(!testa(&[[46, 20, 60, 22], [60, 6, 63, 100]], None, (61, 60)));
        assert!(!testa(&[[46, 20, 60, 22], [60, 6, 63, 100]], None, (61, 10)));
        // Mão erguida ao lado do rosto.
        assert!(!testa(&[dir], Some((62.0, 22.0)), (64, 22)));
    }

    /// Ilhas da cor `c` (vizinhança de 8).
    fn ilhas_da_cor(q: &Sprite, c: u8) -> Vec<Vec<(i32, i32)>> {
        let mut visto = vec![false; q.px.len()];
        let mut l = vec![];
        for i in 0..q.px.len() {
            if visto[i] || q.px[i] != c {
                continue;
            }
            visto[i] = true;
            let (mut g, mut k) = (vec![((i % q.w) as i32, (i / q.w) as i32)], 0);
            while k < g.len() {
                for (dx, dy) in pf_core::N8 {
                    let (x, y) = (g[k].0 + dx, g[k].1 + dy);
                    if q.get(x, y) == c && !std::mem::replace(&mut visto[y as usize * q.w + x as usize], true) {
                        g.push((x, y));
                    }
                }
                k += 1;
            }
            l.push(g);
        }
        l
    }

    #[test]
    fn braco_que_recua_nao_deixa_pedaco_entre_as_pernas() {
        // Corpo e pernas da cor 5, braços da cor 4. O braço da frente pode cruzar a coxa; o que não
        // pode é sobrar uma ilha de braço cercada de perna, solta do resto.
        let (s, p, l) = boneco(16.0, false, 5);
        let r = rig_da_pose(&s, &p, &l);
        for nome in ["walk", "run", "hurt", "cast", "attack_unarmed"] {
            let c = lib().get(nome, &Default::default()).unwrap();
            let a = animate(&s, &mut p.clone(), &r, &c, &RenderOpt { light_strength: 0.0, ..Default::default() }).unwrap();
            for (k, f) in a.frames.iter().enumerate() {
                let q = &f.sprite;
                let perna = |x: i32, y: i32| (0..x).any(|i| q.get(i, y) == 5) && (x + 1..q.w as i32).any(|i| q.get(i, y) == 5);
                for g in ilhas_da_cor(q, 4) {
                    let solta = g.len() < 60 && g.iter().all(|&(x, y)| y > a.pivot.1 - 50 && perna(x, y));
                    assert!(!solta, "{nome}@{k}: {} pixels de braço soltos entre as pernas, em {:?}", g.len(), g[0]);
                }
            }
        }
    }

    #[test]
    fn luz_pedida_age_mesmo_sem_a_luz_da_imagem_no_rig() {
        let (s, p, l) = boneco(1.0, false, 4);
        let r = rig_da_pose(&s, &p, &l);
        assert!(r.light.is_none());
        let c = lib().get("idle", &Default::default()).unwrap();
        let q = |az: f32| animate(&s, &mut p.clone(), &r, &c, &RenderOpt { light_az: az, light_strength: 1.0, ..Default::default() }).unwrap().frames[0].sprite.clone();
        assert_ne!(q(-110.0).px, q(110.0).px);
    }

    #[test]
    fn todas_as_acoes_ficam_na_paleta_e_sao_deterministicas() {
        let (s, p0, rig) = mage();
        let lib = lib();
        for (name, _) in lib.actions() {
            let clip = lib.get(name, &Default::default()).unwrap();
            let (mut p, mut q) = (p0.clone(), p0.clone());
            let a = animate(&s, &mut p, &rig, &clip, &RenderOpt::default()).unwrap();
            let b = animate(&s, &mut q, &rig, &clip, &RenderOpt::default()).unwrap();
            assert_eq!(a.frames.len(), clip.frames.len(), "{name}");
            assert!(p.len() <= p0.len() + 14, "{name}: paleta cresceu para {}", p.len());
            for (k, (x, y)) in a.frames.iter().zip(&b.frames).enumerate() {
                assert_eq!(x.sprite.px, y.sprite.px, "{name}@{k} nao deterministico");
                assert!(x.sprite.used().iter().all(|&i| i as usize <= p.len()), "{name}@{k} fora da paleta");
                assert_eq!((x.sprite.w, x.sprite.h), (a.frames[0].sprite.w, a.frames[0].sprite.h));
            }
            for e in &a.events {
                assert!(e.frame < a.frames.len());
            }
        }
    }

    #[test]
    fn pe_apoiado_acompanha_a_velocidade() {
        let (_, _, rig) = mage();
        let lib = lib();
        for name in ["walk", "run"] {
            let clip = lib.get(name, &Default::default()).unwrap();
            let posed = pose::pose(&rig, &clip, &RenderOpt::default(), [None, None]);
            let v = stance_steps(&posed, &clip);
            assert!(!v.is_empty(), "{name} sem apoio");
            let sp = stance_speed(&posed, &clip).unwrap();
            let sign = if v.iter().map(|s| s.2).sum::<f32>() < 0.0 { -1.0 } else { 1.0 };
            let worst = v.iter().map(|s| (s.2 - sign * sp * s.3).abs()).fold(0.0, f32::max);
            println!("{name}: {sp:.1} px/s, pior deslize {worst:.2} px");
            assert!(worst <= 1.0, "{name}: pe desliza {worst:.2} px");
        }
    }

    #[test]
    fn emenda_do_loop_nao_salta_mais_que_os_quadros_vizinhos() {
        let (_, _, rig) = mage();
        let lib = lib();
        for name in ["idle", "walk", "run", "float", "fly"] {
            let clip = lib.get(name, &Default::default()).unwrap();
            let posed = pose::pose(&rig, &clip, &RenderOpt::default(), [None, None]);
            let n = posed.xf.len();
            let step = |a: usize, b: usize| (0..pf_motion::BONES).map(|i| { let q = pose::up(posed.segs[i].b); (posed.xf[a][i].at(q) - posed.xf[b][i].at(q)).length() }).fold(0.0, f32::max);
            let inner = (0..n - 1).map(|k| step(k, k + 1)).fold(0.0, f32::max);
            let seam = step(n - 1, 0);
            println!("{name}: emenda {seam:.2} px, maior passo interno {inner:.2} px");
            assert!(seam <= inner * 1.25 + 0.5, "{name}: emenda {seam} contra {inner}");
        }
    }

    #[test]
    fn mudar_a_luz_so_anda_nas_rampas() {
        let (s, p0, rig) = mage();
        let clip = lib().get("idle", &Default::default()).unwrap();
        let (mut p, mut q) = (p0.clone(), p0.clone());
        let a = animate(&s, &mut p, &rig, &clip, &RenderOpt { light_az: 70.0, light_strength: 1.0, ..Default::default() }).unwrap();
        let b = animate(&s, &mut q, &rig, &clip, &RenderOpt { light_az: -70.0, light_strength: 1.0, ..Default::default() }).unwrap();
        assert_eq!(p.colors, q.colors);
        let (x, y) = (&a.frames[0].sprite, &b.frames[0].sprite);
        let diff = x.px.iter().zip(&y.px).filter(|(a, b)| a != b).count();
        assert!(diff > 150, "a luz quase nao mudou nada: {diff}");
        assert!(x.px.iter().zip(&y.px).all(|(a, b)| (*a == 0) == (*b == 0)), "a luz alterou a silhueta");
    }
}
