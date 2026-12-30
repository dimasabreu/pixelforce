//! Do clipe (esqueleto canônico 3D) para a posição de cada osso do personagem da imagem.

use crate::rig::Rig;
use crate::RenderOpt;
use pf_motion::spring::{simulate, Anchor, ChainSpec};
use pf_motion::{Bone, Clip, Quat, Vec3, BONES};

/// `x' = p + r·(x − o)`: leva um ponto do repouso (o = início do osso) à pose.
#[derive(Clone, Copy, Debug)]
pub struct Xf {
    pub r: Quat,
    pub p: Vec3,
    pub o: Vec3,
}

impl Xf {
    pub fn at(&self, x: Vec3) -> Vec3 {
        self.p + self.r * (x - self.o)
    }
}

/// Segmento de repouso; correntes guardam o osso que as carrega.
pub struct Seg {
    pub name: String,
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub carrier: Option<usize>,
}

pub struct Posed {
    pub segs: Vec<Seg>,
    /// [quadro][segmento]
    pub xf: Vec<Vec<Xf>>,
    /// Altura do pé mais baixo acima do chão, por quadro (px).
    pub air: Vec<f32>,
    /// O tronco está de frente (+1), de lado (0) ou de costas (−1) para a câmera, por quadro.
    pub face: Vec<f32>,
}

/// Pixel do sprite (y para baixo) → espaço 3D (y para cima, z = 0).
pub fn up(p: [f32; 2]) -> Vec3 {
    Vec3::new(p[0], -p[1], 0.0)
}

/// Rotação que leva a direção `a` (no plano da imagem) até `b`: primeiro gira no plano da tela,
/// depois inclina em profundidade. A face pintada nunca vira do avesso.
fn swing(a: Vec3, b: Vec3) -> Quat {
    let (a2, b2) = (glam::Vec2::new(a.x, a.y), glam::Vec2::new(b.x, b.y));
    if a2.length() < 1e-5 || b.length() < 1e-5 {
        return Quat::IDENTITY;
    }
    if b2.length() < 1e-3 * b.length() {
        return Quat::from_rotation_arc(a.normalize(), b.normalize());
    }
    let turn = Quat::from_rotation_z(b2.y.atan2(b2.x) - a2.y.atan2(a2.x));
    let flat = Vec3::new(b2.x, b2.y, 0.0).normalize();
    (Quat::from_rotation_arc(flat, b.normalize()) * turn).normalize()
}

/// Caminho mais curto entre duas direções quaisquer.
fn arc(a: Vec3, b: Vec3) -> Quat {
    let (a, b) = (a.normalize_or_zero(), b.normalize_or_zero());
    if a == Vec3::ZERO || b == Vec3::ZERO {
        Quat::IDENTITY
    } else if a.dot(b) < -0.9995 {
        Quat::from_rotation_z(std::f32::consts::PI)
    } else {
        Quat::from_rotation_arc(a, b)
    }
}

/// Giro usado no movimento. A imagem só mostra um lado, então o que atravessa a profundidade
/// (golpe, queda, voo) é visto mais de perfil: acontece no plano da tela e continua legível.
pub fn view_yaw(clip: &str, rig: &Rig, opt: &RenderOpt) -> f32 {
    let extra = match clip {
        "fly" | "roll" | "death" => 48.0,
        "dodge" | "dodge_forward" => 40.0,
        "dodge_left" | "dodge_right" => 0.0,
        "hurt" | "jump" | "block" => 20.0,
        "attack_spin" => 0.0,
        n if n.starts_with("attack") || n.starts_with("cast") || n == "throw" => 34.0,
        "run" => 14.0,
        "walk" => 8.0,
        _ => 0.0,
    };
    let s = if rig.facing < 0.0 { -1.0 } else { 1.0 };
    s * (opt.cam_yaw + extra * opt.profile * if opt.cam_yaw < 0.0 { -1.0 } else { 1.0 })
}

/// Clipe visto no espelho: troca os lados do corpo.
pub fn mirrored(c: &Clip) -> Clip {
    use Bone::*;
    let pair = |b: Bone| match b {
        ArmL => ArmR, ForearmL => ForearmR, HandL => HandR, ThighL => ThighR, ShinL => ShinR, FootL => FootR, WeaponL => WeaponR,
        ArmR => ArmL, ForearmR => ForearmL, HandR => HandL, ThighR => ThighL, ShinR => ShinL, FootR => FootL, WeaponR => WeaponL,
        b => b,
    };
    let mut o = c.clone();
    for (f, s) in o.frames.iter_mut().zip(&c.frames) {
        for b in Bone::ALL {
            let q = s.rot[pair(b) as usize];
            f.rot[b as usize] = Quat::from_xyzw(q.x, -q.y, -q.z, q.w);
        }
        f.root.x = -s.root.x;
        f.contact = [s.contact[1], s.contact[0]];
    }
    for e in &mut o.events {
        e.name = match e.name.as_str() { "contato_e" => "contato_d".into(), "contato_d" => "contato_e".into(), n => n.into() };
    }
    o
}

fn calm(n: &str) -> bool {
    matches!(n, "idle" | "float")
}
fn loco(n: &str) -> bool {
    matches!(n, "walk" | "run" | "fly")
}
fn strikes(n: &str) -> bool {
    n.starts_with("attack") || n.starts_with("cast") || matches!(n, "throw" | "block")
}

/// Quanto o osso obedece à pose absoluta do clipe (1) ou só ao balanço sobre a pose da imagem (0).
fn absolute(rig: &Rig, clip: &Clip, b: Bone, gear: [bool; 2]) -> f32 {
    use Bone::*;
    let n = clip.name.as_str();
    let left = matches!(b, ArmL | ForearmL | WeaponL);
    let hold = if left { rig.hold_l } else { rig.hold_r };
    match b {
        ThighL | ThighR | ShinL | ShinR => if calm(n) { 0.0 } else if loco(n) { rig.legs } else { rig.legs * 0.9 },
        // Arma colocada pelo programa: porte próprio ao andar, direção do clipe ao golpear.
        WeaponL | WeaponR if gear[left as usize] => if strikes(n) { 1.0 } else { 0.0 },
        ArmL | ForearmL | WeaponL | ArmR | ForearmR | WeaponR => {
            if calm(n) {
                // Imagem em pose de A ou de T: parado, os braços descem para o lado do corpo.
                if matches!(b, WeaponL | WeaponR) { 0.0 } else { rig.relax * (1.0 - hold) }
            } else if loco(n) {
                1.0 - hold
            } else if strikes(n) {
                // A mão que age segue o clipe por inteiro; a outra conserva parte da pose.
                let acts = (left && rig.cast_hand == "l" && (n.starts_with("cast") || n == "throw")) || !(left || rig.cast_hand == "l" && n.starts_with("cast"));
                let wpn = matches!(b, WeaponL | WeaponR);
                if acts { 1.0 } else if wpn { 1.0 - hold } else { 1.0 - hold * 0.6 }
            } else if matches!(b, WeaponL | WeaponR) {
                (1.0 - hold) * 0.6
            } else {
                1.0 - hold * 0.8
            }
        }
        _ => 0.0,
    }
}

fn mean_rot(clip: &Clip, b: usize) -> Quat {
    let r0 = clip.frames[0].rot[b];
    let mut s = glam::Vec4::ZERO;
    for f in &clip.frames {
        let q = glam::Vec4::from(f.rot[b]);
        s += if q.dot(r0.into()) < 0.0 { -q } else { q };
    }
    Quat::from_vec4(s.normalize_or(glam::Vec4::W))
}

/// Evita que um osso aponte direto para a câmera: em sprite, encurtar demais apaga o membro.
fn flatten(d: Vec3, max: f32, fallback: Vec3) -> Vec3 {
    if d.z.abs() <= max {
        return d;
    }
    let z = d.z.clamp(-max, max);
    let xy = glam::Vec2::new(d.x, d.y);
    let xy = if xy.length() < 0.05 { glam::Vec2::new(fallback.x, fallback.y) } else { xy };
    let xy = xy.normalize_or(glam::Vec2::Y) * (1.0 - z * z).sqrt();
    Vec3::new(xy.x, xy.y, z)
}

/// Tira o giro em torno da vertical (o clipe de queda já vem virado de lado): quem escolhe o
/// perfil aqui é `view_yaw`, e a queda acontece inteira no plano da tela.
pub fn unturned(c: &Clip) -> Clip {
    let mut o = c.clone();
    for f in &mut o.frames {
        let q = f.rot[Bone::Hips as usize];
        let k = glam::Vec2::new(q.y, q.w).normalize_or(glam::Vec2::Y);
        let inv = Quat::from_xyzw(0.0, -k.x, 0.0, k.y);
        f.rot = f.rot.map(|r| (inv * r).normalize());
        let y = f.root.y;
        f.root = inv * f.root;
        f.root.y = y;
    }
    o
}

/// `gear`: há arma colocada na mão direita / esquerda, com a direção de porte de cada uma.
pub fn pose(rig: &Rig, clip: &Clip, opt: &RenderOpt, gear: [Option<Vec3>; 2]) -> Posed {
    let mut segs: Vec<Seg> = Bone::ALL.iter().map(|&b| { let (a, c) = rig.segment(b); Seg { name: b.name().into(), a, b: c, carrier: None } }).collect();
    let rest: Vec<Vec3> = segs.iter().map(|s| up(s.a)).collect();
    let dir: Vec<Vec3> = segs.iter().map(|s| (up(s.b) - up(s.a)).normalize_or(Vec3::Y)).collect();
    let yaw_deg = view_yaw(&clip.name, rig, opt);
    let yaw = Quat::from_rotation_y(yaw_deg.to_radians());
    let mean: Vec<Quat> = (0..BONES).map(|b| mean_rot(clip, b)).collect();
    let leg = rig.leg_len();
    let sin_pitch = opt.cam_pitch.to_radians().sin();
    let spins = matches!(clip.name.as_str(), "roll" | "attack_spin" | "death" | "fly");
    let has = [gear[0].is_some(), gear[1].is_some()];
    let last = clip.frames.len() - 1;
    let (mut frames, mut air, mut face) = (vec![], vec![], vec![]);
    for (fi, f) in clip.frames.iter().enumerate() {
        let mut t = [Quat::IDENTITY; BONES];
        for b in Bone::ALL {
            let i = b as usize;
            let q = f.rot[i];
            t[i] = match b {
                Bone::Hips | Bone::Spine | Bone::Chest | Bone::Head => {
                    // Tronco: rotação completa em torno da pose canônica (= pose neutra da imagem).
                    // Girar no plano da tela é livre; sair do plano é limitado, porque a imagem só
                    // tem o lado da frente.
                    let m = yaw * q * yaw.inverse();
                    if spins { m } else { limit_out(m, 42f32.to_radians()) }
                }
                Bone::FootL | Bone::FootR => limit_out(yaw * q * yaw.inverse(), 50f32.to_radians()),
                Bone::HandL | Bone::HandR => Quat::IDENTITY, // definido abaixo, a partir do antebraço
                _ => {
                    // Membros e arma: só a direção importa; a textura continua de frente.
                    let side = matches!(b, Bone::WeaponL) as usize;
                    let wpn = matches!(b, Bone::WeaponL | Bone::WeaponR);
                    let base = if wpn { gear[side].unwrap_or(dir[i]) } else { dir[i] };
                    let target = yaw * (q * b.bind_dir());
                    let m = yaw * (q * mean[i].inverse()) * yaw.inverse();
                    let keep = (m * base).normalize_or(base);
                    let mut w = absolute(rig, clip, b, has).clamp(0.0, 1.0);
                    if wpn && !clip.looped && (fi == 0 || fi == last && clip.name != "death") {
                        w *= 0.5; // emenda com o porte do idle
                    }
                    let d = if w <= 0.0 { keep } else { (arc(keep, target).slerp(Quat::IDENTITY, 1.0 - w) * keep).normalize_or(base) };
                    let d = if wpn && clip.name == "death" {
                        // Ao cair, a arma acaba deitada no chão ao lado do corpo.
                        let k = (fi as f32 / last.max(1) as f32 * 1.6 - 0.3).clamp(0.0, 1.0);
                        arc(d, Vec3::new(-0.99, -0.08, 0.0)).slerp(Quat::IDENTITY, 1.0 - k) * d
                    } else {
                        d
                    };
                    let d = flatten(d, if wpn { 0.45 } else { 0.86 }, base);
                    swing(dir[i], d)
                }
            };
        }
        if clip.name == "death" {
            deitar(&mut t, &dir, (fi as f32 / last.max(1) as f32 - 0.45) / 0.35, if rig.facing < 0.0 { 1.0 } else { -1.0 });
        }
        t[Bone::HandL as usize] = t[Bone::ForearmL as usize];
        t[Bone::HandR as usize] = t[Bone::ForearmR as usize];
        if clip.name == "fly" {
            // No ar, a ponta do pé continua a linha da canela; solto, ele dobra em gancho.
            t[Bone::FootL as usize] = t[Bone::ShinL as usize];
            t[Bone::FootR as usize] = t[Bone::ShinR as usize];
        }
        if !clip.looped && !matches!(clip.name.as_str(), "roll" | "attack_spin") {
            let h = Bone::Head as usize;
            t[h] = cabeca_em_passos(t[h]);
        }
        // Cinemática direta com os comprimentos do personagem.
        let mut p = [Vec3::ZERO; BONES];
        p[0] = rest[0] + (yaw * f.root) * leg;
        let encadeia = |t: &[Quat; BONES], p: &mut [Vec3; BONES]| {
            for b in Bone::ALL {
                if let Some(q) = b.parent() {
                    let (i, j) = (b as usize, q as usize);
                    p[i] = p[j] + t[j] * (rest[i] - rest[j]);
                }
            }
        };
        encadeia(&t, &mut p);
        // Centro e raio do rosto. Golpe e magia não o tapam: nem com o braço, nem com a arma.
        let topo = up(rig.j("head_top")) - rest[Bone::Head as usize];
        let rosto = |t: &[Quat; BONES], p: &[Vec3; BONES]| (p[Bone::Head as usize] + t[Bone::Head as usize] * (topo * 0.42), topo.length() * 0.42);
        let age = strikes(&clip.name) && !matches!(clip.name.as_str(), "attack_spin" | "attack_bow" | "attack_crossbow" | "attack_pistol" | "block");
        if age {
            let (c, r) = rosto(&t, &p);
            // Primeiro o braço, que tira o cotovelo de perto do queixo; depois o antebraço com a mão.
            for (a, fim) in [(Bone::ArmL, Bone::ArmL), (Bone::ForearmL, Bone::HandL), (Bone::ArmR, Bone::ArmR), (Bone::ForearmR, Bone::HandR)] {
                let i = a as usize;
                let len = (up(segs[fim as usize].b) - rest[i]).length();
                let d = t[i] * dir[i];
                let livre = livra_o_rosto(p[i], d, len, c, r * 0.9, true);
                if livre != d {
                    t[i] = swing(dir[i], livre);
                    if a != fim {
                        t[fim as usize] = t[i];
                    }
                    encadeia(&t, &mut p);
                }
            }
        }
        // Apoio: o ponto mais baixo dos pés encosta no chão nos quadros de contato.
        let foot = |b: Bone, k: usize| {
            let i = b as usize;
            let tip = p[i] + t[i] * (up(segs[i].b) - rest[i]);
            let low = [p[i], tip].iter().map(|v| v.y - v.z * sin_pitch).fold(f32::MAX, f32::min);
            let rest_low = up(segs[i].b).y.min(rest[i].y);
            (low - rest_low, f.contact[k])
        };
        let (l, r) = (foot(Bone::FootL, 0), foot(Bone::FootR, 1));
        let mut lift = if l.1 || r.1 { l.0.min(r.0) } else { 0.0 };
        if spins || clip.name.starts_with("dodge") {
            // Corpo tombado: o que apoia pode ser o tronco, um braço ou a cabeça.
            // Da cabeça só conta o pescoço: chapéu e crista amassam.
            let ground = -rig.ground_y();
            let pad = leg * 0.16;
            let low = [Bone::Hips, Bone::Chest, Bone::Head, Bone::ShinL, Bone::ShinR]
                .iter()
                .map(|&b| p[b as usize].y - p[b as usize].z * sin_pitch - pad - ground)
                .fold(f32::MAX, f32::min);
            if clip.name == "death" && fi * 2 > last {
                lift = low.min(l.0).min(r.0);
            } else {
                lift = lift.min(low).min(if l.1 || r.1 { f32::MAX } else { l.0.min(r.0).min(0.0) });
            }
        }
        for v in &mut p {
            v.y -= lift;
        }
        // Arma não atravessa o chão: levanta a ponta até ficar rente a ele.
        for b in [Bone::WeaponR, Bone::WeaponL] {
            let i = b as usize;
            let len = (up(segs[i].b) - rest[i]).length().max(1.0);
            let d = t[i] * dir[i];
            let low = ((-rig.ground_y() - 1.0 - p[i].y) / len).min(0.6);
            if d.y < low && p[i].y > -rig.ground_y() {
                let x = if d.x.abs() < 0.05 { -1.0 } else { d.x.signum() };
                t[i] = swing(dir[i], Vec3::new(x * (1.0 - low * low - d.z * d.z).max(0.01).sqrt(), low, d.z));
            }
        }
        if age {
            let (c, r) = rosto(&t, &p);
            for (b, armado) in [(Bone::WeaponR, has[0] || rig.joints.contains_key("weapon_tip_r")), (Bone::WeaponL, has[1] || rig.joints.contains_key("weapon_tip_l"))] {
                if armado {
                    let i = b as usize;
                    let d = t[i] * dir[i];
                    let livre = livra_o_rosto(p[i], d, (up(segs[i].b) - rest[i]).length(), c, r, false);
                    if livre != d {
                        t[i] = swing(dir[i], livre);
                    }
                }
            }
        }
        air.push((l.0.min(r.0) - lift).max(0.0));
        face.push((t[Bone::Hips as usize] * Vec3::Z).z * 0.5 + (t[Bone::Chest as usize] * Vec3::Z).z * 0.5);
        frames.push((0..BONES).map(|i| Xf { r: t[i], p: p[i], o: rest[i] }).collect::<Vec<_>>());
    }
    if clip.looped && clip.speed > 0.0 {
        plant(clip, &mut frames);
    }
    if clip.looped {
        cabeca_em_bloco(&mut frames);
        for f in &mut frames {
            assentar(&mut f[Bone::Head as usize], sin_pitch);
        }
    }
    add_chains(rig, clip, &mut segs, &mut frames, yaw, yaw_deg);
    for f in &mut frames {
        for x in f.iter_mut() {
            snap(x, sin_pitch);
        }
    }
    Posed { segs, xf: frames, air, face }
}

/// Fim da queda: corpo estendido no chão, deitado no plano da tela. O clipe termina apoiado no
/// braço com os joelhos dobrados, pose que em sprite não se lê como morte.
fn deitar(t: &mut [Quat; BONES], dir: &[Vec3], k: f32, lado: f32) {
    let k = k.clamp(0.0, 1.0);
    let k = k * k * (3.0 - 2.0 * k);
    if k <= 0.0 {
        return;
    }
    let sx = { let x = (t[Bone::Chest as usize] * Vec3::Y).x; if x.abs() < 0.15 { lado } else { x.signum() } };
    let giro = |graus: f32| Quat::from_rotation_z((-sx * graus).to_radians());
    // Ombro de baixo e de cima depois de deitar.
    let baixo = |b: Bone| (matches!(b, Bone::ArmR | Bone::ForearmR)) == (sx < 0.0);
    for b in Bone::ALL {
        let i = b as usize;
        let alvo = match b {
            Bone::Hips | Bone::Spine => giro(90.0),
            // Quarto de volta exato: a textura gira sem perder um pixel, e o rosto chega inteiro ao chão.
            Bone::Chest | Bone::Head => giro(90.0),
            Bone::ThighL | Bone::ShinL => swing(dir[i], Vec3::new(-sx, 0.10, 0.0)),
            Bone::ThighR => swing(dir[i], Vec3::new(-sx, 0.02, 0.0)),
            Bone::ShinR => swing(dir[i], Vec3::new(-sx, -0.10, 0.0)),
            Bone::FootL | Bone::FootR => giro(70.0),
            Bone::ArmL | Bone::ArmR if baixo(b) => swing(dir[i], Vec3::new(sx * 0.80, -0.34, 0.0)),
            Bone::ForearmL | Bone::ForearmR if baixo(b) => swing(dir[i], Vec3::new(sx, -0.06, 0.0)),
            Bone::ArmL | Bone::ArmR => swing(dir[i], Vec3::new(-sx, -0.18, 0.0)),
            Bone::ForearmL | Bone::ForearmR => swing(dir[i], Vec3::new(-sx * 0.8, -0.45, 0.0)),
            _ => continue,
        };
        let a = if t[i].dot(alvo) < 0.0 { -alvo } else { alvo };
        t[i] = t[i].slerp(a, k);
    }
}

/// Trava o pé apoiado: desloca o corpo alguns décimos de pixel por quadro para que, durante o
/// contato, o pé recue sempre à mesma velocidade (a que o jogo usa para mover o personagem).
fn plant(clip: &Clip, frames: &mut [Vec<Xf>]) {
    let n = frames.len();
    let mut pairs = vec![];
    for f in 0..n {
        let g = (f + 1) % n;
        for (k, b) in [(0usize, Bone::FootL), (1, Bone::FootR)] {
            if clip.frames[f].contact[k] && clip.frames[g].contact[k] {
                pairs.push((f, g, frames[g][b as usize].p.x - frames[f][b as usize].p.x, clip.frames[f].ms as f32));
            }
        }
    }
    let (d, t) = pairs.iter().fold((0.0, 0.0), |a, p| (a.0 + p.2, a.1 + p.3));
    if t <= 0.0 {
        return;
    }
    let v = d / t;
    let mut o = vec![0.0f32; n];
    for _ in 0..80 {
        for &(f, g, dx, ms) in &pairs {
            let e = dx + o[g] - o[f] - v * ms;
            o[g] -= e * 0.5;
            o[f] += e * 0.5;
        }
        let m = o.iter().sum::<f32>() / n as f32;
        o.iter_mut().for_each(|x| *x = (*x - m).clamp(-3.0, 3.0));
    }
    for (f, o) in frames.iter_mut().zip(&o) {
        f.iter_mut().for_each(|x| x.p.x += o);
    }
}

/// Limita o ângulo total de uma rotação.
fn limit(q: Quat, max: f32) -> Quat {
    let (ax, an) = q.to_axis_angle();
    let an = if an > std::f32::consts::PI { an - std::f32::consts::TAU } else { an };
    if an.abs() <= max { q } else { Quat::from_axis_angle(ax, max * an.signum()) }
}

/// Limita só a parte da rotação que tira o corpo do plano da tela.
fn limit_out(q: Quat, max: f32) -> Quat {
    let tw = glam::Vec2::new(q.z, q.w);
    if tw.length() < 1e-4 {
        return limit(q, max);
    }
    let tw = tw.normalize();
    let tw = Quat::from_xyzw(0.0, 0.0, tw.x, tw.y);
    limit(q * tw.inverse(), max) * tw
}

fn angulo(q: Quat) -> f32 {
    let (_, an) = q.to_axis_angle();
    an.min((std::f32::consts::TAU - an).abs())
}

/// Rotação mínima vira translação inteira: a textura sai idêntica à original, sem tremular.
fn snap(x: &mut Xf, sin_pitch: f32) {
    if angulo(x.r) < 2.2f32.to_radians() {
        x.r = Quat::IDENTITY;
        assentar(x, sin_pitch);
    }
}

/// Encaixa o osso na grade. O que precisa ser inteiro é a posição na tela, e a profundidade entra
/// no y pela inclinação da câmera.
fn assentar(x: &mut Xf, sin_pitch: f32) {
    let d = x.p - x.o;
    x.p = x.o + Vec3::new(d.x.round(), (d.y - d.z * sin_pitch).round() + d.z * sin_pitch, d.z);
}

/// Abre o ângulo da arma ou do antebraço, no plano da tela, até não cruzar o rosto: é o que o
/// animador faz na preparação do golpe. `m` é a mão (ou o cotovelo), `d` a direção, `c` e `r` o
/// centro e o raio do rosto. A arma sai pelo lado em que já está; o braço, por fora do corpo.
fn livra_o_rosto(m: Vec3, d: Vec3, len: f32, c: Vec3, r: f32, braco: bool) -> Vec3 {
    let (v, w) = (glam::Vec2::new(c.x - m.x, c.y - m.y), glam::Vec2::new(d.x, d.y));
    let (dist, plano) = (v.length(), w.length());
    // Curto demais para chegar ao rosto, apontado para a câmera ou com a base bem no meio dele.
    if dist < r * 0.35 || plano < 0.3 || dist - r > len * plano {
        return d;
    }
    let atual = v.angle_to(w);
    // Com a base já na beira do rosto (cotovelo junto ao queixo), o resto sai de lado.
    let minimo = (r / dist).min(1.0).asin();
    if atual.abs() >= minimo {
        return d;
    }
    let perto = if atual < 0.0 { -1.0 } else { 1.0 };
    let fora = if v.x > 0.0 { 1.0 } else { -1.0 };
    let giro = |lado: f32| lado * minimo - atual;
    let g = if braco && giro(fora).abs() <= 100f32.to_radians() { giro(fora) } else { giro(perto).clamp(-50f32.to_radians(), 50f32.to_radians()) };
    Quat::from_rotation_z(g) * d
}

/// Em golpe, a cabeça também anda em bloco: fica reta enquanto a inclinação é pequena e passa a
/// inclinar em passos de 15 graus, com menos amplitude que o clipe. Uns poucos graus não se notam
/// como pose e bastam para rasgar os olhos; e quem se inclina mantém mesmo a cabeça nivelada.
fn cabeca_em_passos(q: Quat) -> Quat {
    let tw = glam::Vec2::new(q.z, q.w);
    if tw.length() < 0.5 {
        return q; // de costas ou de cabeça para baixo: não há rosto a preservar
    }
    let passo = std::f32::consts::FRAC_PI_2 / 6.0;
    let mut an = 2.0 * tw.x.atan2(tw.y);
    if an > std::f32::consts::PI {
        an -= std::f32::consts::TAU;
    } else if an < -std::f32::consts::PI {
        an += std::f32::consts::TAU;
    }
    // Quem está caindo gira inteiro; de pé, só parte da inclinação passa.
    let k = if an.abs() > 50f32.to_radians() { 1.0 } else { 0.6 };
    let reto = Quat::from_rotation_z((an * k / passo).round() * passo);
    let fora = q * Quat::from_rotation_z(an).inverse();
    let sobra = (angulo(fora) - 25f32.to_radians()).max(0.0);
    limit(fora, sobra) * reto
}

/// Em ciclo, o artista move a cabeça como um bloco: sobe e desce um pixel, sem redesenhar o rosto.
/// Se o giro quase não varia, fica fixo na média do ciclo (ou em zero, quando é pequeno), e os
/// olhos e a boca saem iguais em todos os quadros.
fn cabeca_em_bloco(frames: &mut [Vec<Xf>]) {
    let h = Bone::Head as usize;
    let r0 = frames[0][h].r;
    let s = frames.iter().fold(glam::Vec4::ZERO, |s, f| {
        let q = glam::Vec4::from(f[h].r);
        s + if q.dot(r0.into()) < 0.0 { -q } else { q }
    });
    let m = Quat::from_vec4(s.normalize_or(glam::Vec4::W));
    if frames.iter().any(|f| angulo(f[h].r * m.inverse()) > 9f32.to_radians()) {
        return;
    }
    let m = if angulo(m) < 12.5f32.to_radians() { Quat::IDENTITY } else { m };
    frames.iter_mut().for_each(|f| f[h].r = m);
}

fn add_chains(rig: &Rig, clip: &Clip, segs: &mut Vec<Seg>, frames: &mut [Vec<Xf>], yaw: Quat, yaw_deg: f32) {
    let whirl = matches!(clip.name.as_str(), "roll" | "death" | "fly");
    for c in &rig.chains {
        let Some(b) = Bone::parse(&c.parent) else { continue };
        let pts: Vec<Vec3> = c.points.iter().map(|&p| up(p)).collect();
        let anchors: Vec<Anchor> = frames
            .iter()
            .zip(&clip.frames)
            .map(|(f, cf)| {
                let x = &f[b as usize];
                // Tecido pende pela gravidade: só acompanha parte da inclinação do corpo.
                let mut rot = Quat::IDENTITY.slerp(x.r, if whirl { 0.9 } else { 0.5 });
                if let Some((fb, w)) = &c.follow {
                    if let Some(fb) = Bone::parse(fb) {
                        rot = rot.slerp(f[fb as usize].r, *w);
                    }
                }
                Anchor { pos: x.at(pts[0]), rot, ms: cf.ms }
            })
            .collect();
        // Vento aparente: contrário ao avanço, já no referencial da câmera.
        let flow = match clip.name.as_str() {
            "fly" => 4.2,
            "float" => 0.6,
            "roll" => 1.2,
            "dodge" => -1.6, // recua: o tecido fica para a frente
            "dodge_forward" => 1.6,
            _ => clip.speed * 1.4,
        };
        let back = yaw * Vec3::new(0.0, 0.0, -1.0);
        // De frente, "para trás" quase não aparece: joga parte do vento para o lado da tela.
        let side = Vec3::new(if yaw_deg < 0.0 { 0.45 } else { -0.45 }, 0.12, 0.0);
        let spec = ChainSpec {
            rest: pts.iter().map(|&p| p - pts[0]).collect(),
            stiffness: c.stiffness.clamp(0.0, 1.0),
            damping: c.damping.clamp(0.0, 1.0),
            force: Vec3::new(0.0, -2.0, 0.0) + (back * 0.6 + side) * flow * c.drag,
        };
        let mut sim = simulate(&spec, &anchors, clip.looped);
        if let Some(lim) = c.limit {
            // Mecha curta não vira para cima: cada trecho se afasta do repouso até o limite.
            let lim = lim.clamp(0.0, 180.0).to_radians();
            for (s, a) in sim.iter_mut().zip(&anchors) {
                let livre = s.clone();
                for k in 1..s.len() {
                    let reto = a.rot * (pts[k] - pts[k - 1]);
                    let q = arc(reto.normalize_or(Vec3::NEG_Y), (livre[k] - livre[k - 1]).normalize_or(Vec3::NEG_Y));
                    s[k] = s[k - 1] + limit(q, lim) * reto;
                }
            }
        }
        // Tecido visto pela câmera não pode virar de quina: limita o quanto sai do plano.
        for (s, f) in sim.iter_mut().zip(frames.iter()) {
            for k in 1..s.len() {
                let rigid = f[b as usize].at(pts[k]);
                let span = (pts[k] - pts[0]).length();
                s[k].z = s[k].z.clamp(rigid.z - span * 0.35, rigid.z + span * 0.35);
                if whirl && clip.name != "fly" {
                    s[k].y = s[k].y.max(1.5 - rig.ground_y());
                }
            }
        }
        for (k, w) in c.points.windows(2).enumerate() {
            segs.push(Seg { name: c.name.clone(), a: w[0], b: w[1], carrier: Some(b as usize) });
            let d0 = pts[k + 1] - pts[k];
            for (f, s) in frames.iter_mut().zip(&sim) {
                f.push(Xf { r: swing(d0, s[k + 1] - s[k]), p: s[k], o: pts[k] });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graus(q: Quat) -> f32 {
        let a = 2.0 * q.z.atan2(q.w).to_degrees();
        if a > 180.0 { a - 360.0 } else if a < -180.0 { a + 360.0 } else { a }
    }

    #[test]
    fn cabeca_fica_reta_ou_inclina_em_passos() {
        for (clipe, sai) in [(0.0, 0.0), (10.0, 0.0), (-12.0, 0.0), (18.0, 15.0), (-26.0, -15.0), (36.0, 15.0), (45.0, 30.0), (80.0, 75.0), (90.0, 90.0)] {
            // Um pouco de giro para fora do plano, que na vista de frente só deforma o rosto.
            let q = Quat::from_rotation_y(0.3) * Quat::from_rotation_z(f32::to_radians(clipe));
            let r = cabeca_em_passos(q);
            assert!((graus(r) - sai).abs() < 0.6, "{clipe} virou {}", graus(r));
            assert!(r.x.abs() < 1e-3 && r.y.abs() < 1e-3, "{clipe}: sobrou giro fora do plano {r:?}");
        }
    }

    #[test]
    fn arma_e_braco_desviam_do_rosto() {
        let folga = |m: Vec3, d: Vec3, len: f32, c: Vec3| (0..=100).map(|k| (m + d * len * k as f32 * 0.01 - c).truncate().length()).fold(f32::MAX, f32::min);
        let c = Vec3::new(4.0, 24.0, 0.0);
        for x in [-0.4f32, -0.1, 0.1, 0.17, 0.3, 0.5] {
            let d = Vec3::new(x, 1.0, 0.0).normalize();
            let lado = |d: Vec3| (4.0 * d.y - 24.0 * d.x).signum();
            let r = livra_o_rosto(Vec3::ZERO, d, 40.0, c, 9.0, false);
            assert!(folga(Vec3::ZERO, r, 40.0, c) >= 8.9, "arma {x}: {}", folga(Vec3::ZERO, r, 40.0, c));
            assert_eq!(lado(r), lado(d), "a arma sai pelo lado em que já estava");
            // Cotovelo à esquerda do rosto: o antebraço abre para a esquerda.
            let b = livra_o_rosto(Vec3::ZERO, d, 40.0, c, 9.0, true);
            assert!(folga(Vec3::ZERO, b, 40.0, c) >= 8.9 && (b == d || b.x < 0.0), "braço {x}: {b:?}");
        }
        // Lâmina curta que não chega ao rosto não muda.
        assert_eq!(livra_o_rosto(Vec3::ZERO, Vec3::Y, 10.0, c, 9.0, false), Vec3::Y);
    }

    #[test]
    fn corrente_respeita_o_limite() {
        let raiz = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let lib = pf_motion::Library::load(&raiz.join("assets")).unwrap();
        let mut rig = Rig::load(&raiz.join("crates/pf-rig/tests/mago/rig.json")).unwrap();
        rig.chains.truncate(1);
        let c = lib.get("jump", &Default::default()).unwrap();
        let mut desvio = |lim: Option<f32>| {
            rig.chains[0].limit = lim;
            let p = pose(&rig, &c, &RenderOpt::default(), [None, None]);
            let osso = Bone::parse(&rig.chains[0].parent).unwrap() as usize;
            let k = p.segs.iter().position(|s| s.carrier.is_some()).unwrap();
            p.xf.iter().map(|f| angulo(f[k].r * Quat::IDENTITY.slerp(f[osso].r, 0.5).inverse()).to_degrees()).fold(0.0, f32::max)
        };
        let (livre, preso) = (desvio(None), desvio(Some(6.0)));
        assert!(preso < livre && preso < 9.0, "livre {livre:.1}, com limite de 6 graus {preso:.1}");
    }
}
