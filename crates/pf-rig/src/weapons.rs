//! Armas desenhadas por fórmula na grade 4×, presas ao osso da arma. Como nascem em alta
//! resolução de ÍNDICES, continuam nítidas em qualquer ângulo depois do voto de maioria.

use crate::relief::{PartGeo, Texel, SS};
use crate::rig::{Part, Rig};
use pf_core::{Palette, Rect, Sprite};
use pf_motion::Vec3;

/// Ficha de uma arma.
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub name: &'static str,
    /// Do punho à ponta, em comprimentos de perna.
    pub len: f32,
    /// Do punho para trás (cabo, haste), em comprimentos de perna.
    pub tail: f32,
    /// Direção de porte ao andar (x para a direita da tela; espelhada na mão esquerda).
    pub carry: [f32; 3],
    /// Mãos em que aparece: direita, esquerda.
    pub hands: [bool; 2],
    /// Rampa do rastro do golpe ("" = sem rastro).
    pub trail: &'static str,
}

const fn w(name: &'static str, len: f32, tail: f32, carry: [f32; 3], hands: [bool; 2], trail: &'static str) -> Spec {
    Spec { name, len, tail, carry, hands, trail }
}

pub const WEAPONS: &[Spec] = &[
    w("sword", 0.98, 0.14, [-0.42, -0.86, 0.15], [true, false], "aco"),
    w("greatsword", 1.45, 0.26, [-0.34, 0.92, 0.0], [true, false], "aco"),
    w("dagger", 0.50, 0.10, [-0.62, -0.62, 0.2], [true, true], "aco"),
    w("axe", 0.92, 0.24, [-0.40, 0.88, 0.0], [true, false], "aco"),
    w("spear", 1.40, 0.95, [-0.10, 1.0, 0.0], [true, false], "aco"),
    w("staff", 1.05, 0.95, [-0.10, 1.0, 0.0], [true, false], "arcano"),
    w("bow", 0.82, 0.82, [-0.16, 0.98, 0.0], [false, true], ""),
    w("crossbow", 0.98, 0.20, [-0.30, -0.70, 0.4], [true, false], ""),
    w("shield", 0.36, 0.40, [0.0, 1.0, 0.0], [false, true], ""),
];

pub fn spec(name: &str) -> Option<&'static Spec> {
    WEAPONS.iter().find(|s| s.name == name)
}

/// Arma que cada ação pede. None = a que o personagem usa normalmente.
pub fn for_action(action: &str) -> Option<&'static str> {
    Some(match action {
        "attack_sword" | "attack_sword_2" | "attack_stab" => "sword",
        "attack_greatsword" | "attack_spin" => "greatsword",
        "attack_dagger" => "dagger",
        "attack_spear" => "spear",
        "attack_bow" => "bow",
        "attack_crossbow" | "attack_pistol" => "crossbow",
        "attack_staff" => "staff",
        "attack_unarmed" | "attack_kick" => "none",
        _ => return None,
    })
}

/// Uma arma na mão: a parte (para o rig) e sua geometria.
pub struct Gear {
    pub spec: &'static Spec,
    pub left: bool,
    pub geo: PartGeo,
}

/// Decide o que o personagem segura nesta ação e devolve o rig ajustado (juntas da ponta e partes).
pub fn equip(rig: &Rig, action: &str, asked: Option<&str>, pal: &mut Palette) -> (Rig, Vec<Gear>) {
    let baked = rig.parts.iter().any(|p| p.kind == "weapon");
    let own = rig.weapon.as_deref().unwrap_or("none");
    let want = match asked {
        Some("rig") | None if action == "block" && own == "sword" => "sword+shield",
        Some("rig") | None => match for_action(action) {
            Some(a) if a != own => a,
            _ if baked => "rig",
            _ => own,
        },
        Some(a) => a,
    };
    let mut r = rig.clone();
    if want == "rig" {
        return (r, vec![]);
    }
    for p in &mut r.parts {
        let held = p.bones.iter().any(|b| b.starts_with("weapon_"));
        if held {
            p.kind = "none".into();
        }
    }
    // Fogo ou orbe na mão que vai segurar a arma sai de cena.
    for p in &mut r.parts {
        let busy = want.split('+').filter_map(|w| spec(w.trim())).any(|s| p.bones.iter().any(|b| b == "hand_l" && s.hands[1] || b == "hand_r" && s.hands[0]));
        if busy && matches!(p.kind.as_str(), "flame" | "orb") {
            p.kind = "none".into();
        }
    }
    let leg = rig.leg_len();
    let mut out = vec![];
    for name in want.split('+') {
        let Some(s) = spec(name.trim()) else { continue };
        for left in [false, true] {
            if !s.hands[left as usize] {
                continue;
            }
            let (hand, tip, bone) = if left { ("hand_l", "weapon_tip_l", "weapon_l") } else { ("hand_r", "weapon_tip_r", "weapon_r") };
            let h = r.j(hand);
            r.joints.insert(tip.into(), [h[0], h[1] - s.len * leg]);
            let part = r.parts.len();
            let z = if s.name == "shield" { 7.0 } else { 5.0 };
            r.parts.push(Part { name: format!("arma_{}", if left { "e" } else { "d" }), bones: vec![bone.into()], z, round: 2.0, soft: 1.0, kind: "weapon".into(), ..Default::default() });
            out.push(Gear { spec: s, left, geo: draw(s, h, leg, left, part, z, pal) });
        }
    }
    (r, out)
}

struct Ink {
    steel: Vec<u8>,
    gold: Vec<u8>,
    wood: Vec<u8>,
    gem: Vec<u8>,
    line: u8,
}

fn ink(pal: &mut Palette) -> Ink {
    let get = |pal: &mut Palette, n: &str, alt: &[[u8; 3]]| -> Vec<u8> {
        if let Some(r) = pal.ramps.iter().find(|r| r.name == n && r.idx.len() >= 3) {
            return r.idx.clone();
        }
        let v: Vec<u8> = alt.iter().map(|&c| pal.ensure(c, 0.06)).collect();
        v
    };
    let steel = {
        let k = pf_vfx::ensure_ramp(pal, "aco").ok();
        k.map(|k| pal.ramps[k].idx.clone()).unwrap_or_default()
    };
    let gem = {
        let k = pf_vfx::ensure_ramp(pal, "arcano").ok();
        k.map(|k| pal.ramps[k].idx.clone()).unwrap_or_default()
    };
    let gold = get(pal, "ouro", &[[79, 44, 39], [150, 92, 48], [214, 156, 64], [246, 217, 101]]);
    let wood = get(pal, "madeira", &[[41, 21, 30], [79, 44, 39], [121, 70, 51], [168, 108, 66]]);
    let line = pal.ensure([15, 12, 22], 0.09);
    Ink { steel, gold, wood, gem, line }
}

/// Tom `t` (0 escuro .. 1 claro) de uma rampa.
fn tone(r: &[u8], t: f32) -> u8 {
    if r.is_empty() {
        return 1;
    }
    r[((t.clamp(0.0, 1.0) * (r.len() - 1) as f32).round()) as usize]
}

/// Cor em (u ao longo da arma a partir do punho, v para o lado), em pixels nativos. 0 = vazio.
fn shade(s: &Spec, k: &Ink, u: f32, v: f32, len: f32, tail: f32, z: f32) -> u8 {
    let a = v.abs();
    // Lâmina reta: fio claro de um lado, vinco no meio, sombra do outro.
    let blade = |hw: f32, u0: f32, point: f32| -> u8 {
        if u < u0 || u > len {
            return 0;
        }
        let h = hw * ((len - u) / point).clamp(0.0, 1.0).powf(0.7);
        if a > h + 0.75 {
            return 0;
        }
        if a > h - 0.05 {
            return if v > 0.0 { k.line } else { tone(&k.steel, 0.25) };
        }
        if v < -0.25 { tone(&k.steel, 0.95) } else if v < 0.45 { tone(&k.steel, 0.68) } else { tone(&k.steel, 0.42) }
    };
    let rod = |hw: f32, r: &[u8]| -> u8 {
        if a > hw + 0.6 { 0 } else if a > hw - 0.05 { if v > 0.0 { k.line } else { tone(r, 0.05) } } else if v < 0.0 { tone(r, 0.9) } else { tone(r, 0.5) }
    };
    let ball = |cu: f32, r: f32, c: &[u8]| -> u8 {
        let d = ((u - cu).powi(2) + v * v).sqrt();
        if d > r { 0 } else if d > r - 0.8 { tone(c, 0.12) } else { tone(c, 0.62 + 0.4 * ((u - cu) - v) / r) }
    };
    match s.name {
        "sword" | "greatsword" | "dagger" => {
            let (hw, guard, grip) = match s.name {
                "sword" => (1.75 * z, 5.2 * z, 2.4 * z),
                "greatsword" => (2.6 * z, 7.5 * z, 3.0 * z),
                _ => (1.25 * z, 2.9 * z, 1.8 * z),
            };
            if u < -tail + 1.0 {
                return ball(-tail + 0.4, 1.7 * z, &k.gold);
            }
            if u < grip {
                return rod(0.75 * z, &k.wood);
            }
            if u < grip + 1.9 * z && a <= guard {
                return if a > guard - 0.9 || u < grip + 0.55 { tone(&k.gold, 0.3) } else if v < 0.0 { tone(&k.gold, 0.95) } else { tone(&k.gold, 0.65) };
            }
            blade(hw, grip + 1.0, 6.5 * z)
        }
        "axe" => {
            // Lâmina em meia-lua à direita da haste.
            let (cu, r) = (len - 7.0 * z, 8.5 * z);
            let d = ((u - cu).powi(2) + (v + 1.5 * z).powi(2)).sqrt();
            if v > 0.2 && d < r && (u - cu).abs() < 7.0 * z * (0.35 + v / (7.0 * z)) {
                return if d > r - 0.9 { tone(&k.steel, 1.0) } else if d > r - 2.6 { tone(&k.steel, 0.7) } else { tone(&k.steel, 0.35) };
            }
            if u > -tail && u < len { rod(0.9 * z, &k.wood) } else { 0 }
        }
        "spear" => {
            let head = 11.0 * z;
            if u > len - head {
                let t = (u - (len - head)) / head;
                let h = 2.4 * z * (t * 3.2).min(1.0) * ((1.0 - t) * 1.25).min(1.0);
                return if a > h + 0.6 { 0 } else if a > h - 0.1 { if v > 0.0 { k.line } else { tone(&k.steel, 0.3) } } else if v < 0.0 { tone(&k.steel, 0.95) } else { tone(&k.steel, 0.5) };
            }
            if u > len - head - 2.0 * z && a < 1.6 * z {
                return tone(&k.gold, if v < 0.0 { 0.9 } else { 0.4 });
            }
            if u > -tail { rod(0.75 * z, &k.wood) } else { 0 }
        }
        "staff" => {
            let c = ball(len - 4.0 * z, 3.6 * z, &k.gem);
            if c != 0 {
                return c;
            }
            // Garras que seguram a gema.
            if u > len - 9.5 * z && u < len - 1.5 * z {
                let t = (u - (len - 9.5 * z)) / (8.0 * z);
                let r = 4.4 * z * (t * std::f32::consts::PI * 0.62).sin();
                if (a - r).abs() < 0.8 {
                    return tone(&k.wood, if v < 0.0 { 0.9 } else { 0.45 });
                }
            }
            if u > -tail && u < len - 7.0 * z { rod(0.95 * z, &k.wood) } else { 0 }
        }
        "bow" => {
            // Arco recurvo: barriga para a direita (para onde o personagem mira).
            let t = (u / len).abs();
            if t > 1.0 {
                return 0;
            }
            let curve = 6.2 * z * (1.0 - t * t) - 2.0 * z * (t - 0.82).max(0.0) / 0.18 * -1.0 - 6.2 * z;
            let d = v - curve;
            let hw = (1.25 - 0.55 * t) * z;
            if t < 0.13 && d.abs() < 1.6 * z {
                return tone(&k.gold, if d < 0.0 { 0.35 } else { 0.8 });
            }
            if d.abs() > hw + 0.35 { 0 } else if d < -hw + 0.55 { tone(&k.wood, 0.05) } else if d > hw - 0.6 { tone(&k.wood, 0.95) } else { tone(&k.wood, 0.6) }
        }
        "crossbow" => {
            // O que faz ler "besta": arco além do peito, corda armada em V e virote na canaleta.
            // A linha escura em volta separa a madeira de armadura e roupa claras.
            let (hv, nut) = (12.0 * z, len * 0.40);
            let t = a / hv;
            let arch = len - 6.0 * z - 5.0 * z * t * t;
            if t <= 1.0 && (u - arch).abs() < 1.5 * z {
                return if u < arch - 0.6 * z { k.line } else { tone(&k.steel, if u > arch + 0.4 * z { 0.95 } else { 0.5 }) };
            }
            if a < 0.6 && u > nut && u < len + 2.0 * z {
                return tone(&k.steel, 1.0);
            }
            let du = len - 11.0 * z - nut;
            if t <= 1.0 && ((u - nut) * hv - du * a).abs() / hv.hypot(du) < 0.5 {
                return tone(&k.steel, 0.8);
            }
            let hw = if u < 0.0 { 2.4 * z } else { 1.7 * z };
            if u > len - 1.0 || u < -tail || a > hw + 1.0 {
                0
            } else if a > hw || u < 1.0 - tail {
                k.line
            } else if v < -0.2 * hw {
                tone(&k.wood, 1.0)
            } else {
                tone(&k.wood, 0.45)
            }
        }
        "shield" => {
            // Escudo em gota, com orla dourada e reforço central.
            let (up, dn, hw) = (len, tail, 0.27 * (len + tail) * 1.35);
            let t = (u + dn) / (up + dn);
            if !(0.0..=1.0).contains(&t) {
                return 0;
            }
            let h = hw * (t * 1.9).min(1.0).powf(0.62);
            let e = (h - a).min((1.0 - t) * (up + dn));
            if e < 0.0 { 0 } else if e < 0.9 { k.line } else if e < 2.1 * z { tone(&k.gold, if v < 0.0 { 0.95 } else { 0.55 }) } else if a < 1.1 * z || (u - 0.18 * up).abs() < 1.1 * z { tone(&k.steel, if v < 0.0 { 1.0 } else { 0.75 }) } else if v < 0.0 { tone(&k.steel, 0.42) } else { tone(&k.steel, 0.15) }
        }
        _ => 0,
    }
}

fn draw(s: &'static Spec, hand: [f32; 2], leg: f32, left: bool, part: usize, z: f32, pal: &mut Palette) -> PartGeo {
    let k = ink(pal);
    let (len, tail) = (s.len * leg, s.tail * leg);
    let zoom = (leg / 45.0).clamp(0.45, 2.5);
    let half = (12.0 * zoom).max(len.min(tail + len) * 0.3).ceil() as i32 + 2;
    let area = Rect {
        x0: hand[0] as i32 - half,
        x1: hand[0] as i32 + half,
        y0: (hand[1] - len).floor() as i32 - 3,
        y1: (hand[1] + tail).ceil() as i32 + 3,
    };
    let (w, h) = ((area.x1 - area.x0) as usize, (area.y1 - area.y0) as usize);
    let mut hi = Sprite::new(w * SS, h * SS);
    for y in 0..h * SS {
        for x in 0..w * SS {
            let px = area.x0 as f32 + (x as f32 + 0.5) / SS as f32 - hand[0];
            let py = area.y0 as f32 + (y as f32 + 0.5) / SS as f32 - hand[1];
            hi.px[y * w * SS + x] = shade(s, &k, -py, px, len, tail, zoom);
        }
    }
    let mut cell = vec![usize::MAX; w * h];
    let mut tex = vec![];
    for y in 0..h {
        for x in 0..w {
            let mut n = [0u8; 256];
            for sy in 0..SS {
                for sx in 0..SS {
                    n[hi.px[(y * SS + sy) * w * SS + x * SS + sx] as usize] += 1;
                }
            }
            let Some(i) = (1..256).filter(|&i| n[i] > 0).max_by_key(|&i| n[i]) else { continue };
            let v = (area.x0 + x as i32) as f32 + 0.5 - hand[0];
            let nx = (v * 0.35).clamp(-0.6, 0.6);
            cell[y * w + x] = tex.len();
            tex.push(Texel { x: area.x0 + x as i32, y: area.y0 + y as i32, i: i as u8, n: [nx, 0.0, (1.0 - nx * nx).sqrt()], z: 0.6, lone: false, ramp: pal.ramp_of(i as u8) });
        }
    }
    let _ = left;
    PartGeo { part, kind: "weapon".into(), z, tex, hi, area, cell }
}

/// Direção de porte (tela: x para a direita, y para cima) para a mão pedida.
pub fn carry(s: &Spec, left: bool) -> Vec3 {
    let c = s.carry;
    Vec3::new(if left { -c[0] } else { c[0] }, c[1], c[2]).normalize()
}
