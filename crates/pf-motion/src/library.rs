//! Biblioteca de ações: nome → clipe pronto (quadros, tempos, eventos).
use crate::body::{joints, mirror, Rots};
use crate::bvh::Bvh;
use crate::clips::*;
use crate::cycle::{self, mean_pose, swell, wave, Cycle};
use crate::glb::Glb;
use crate::retarget::{self, Pose, Track};
use crate::skeleton::{Bone, Clip, ClipEvent, ClipFrame};
use glam::{Quat, Vec3};
use pf_core::Res;
use std::collections::HashMap;
use std::path::Path;

/// Ajustes de estilização de um clipe.
#[derive(Clone, Debug)]
pub struct ClipOpt {
    /// Quantos quadros gerar (None = padrão da ação).
    pub frames: Option<usize>,
    /// 1.0 = movimento original; pixel art costuma pedir 1.2 a 1.5.
    pub exaggerate: f32,
}
impl Default for ClipOpt {
    fn default() -> Self {
        ClipOpt { frames: None, exaggerate: 1.2 }
    }
}

/// Pose-chave escolhida à mão: segundos na fonte, duração em jogo, importância, eventos.
type K = (f32, u32, u8, &'static [&'static str]);

enum Kind {
    Idle,
    /// Ciclo de locomoção: arquivo da CMU, período mínimo e máximo (s), quadros, ms por quadro.
    Gait(&'static str, f32, f32, usize, u32),
    Jump,
    Roll,
    Float,
    Fly,
    Bow,
    /// Tiro de arma de fogo ou besta; `true`: pistola, de braço estendido.
    Shoot(bool),
    Death,
    Hurt,
    /// Esquiva KayKit: volta ao lugar no fim; o deslocamento de verdade sai em `speed`.
    Dodge(&'static str),
    /// Golpe com poses-chave achadas pela velocidade da ponta: janela (frações), ritmo, evento, fim
    /// (fração) e quanto esticar os braços [E, D] no contato.
    Strike { clip: &'static str, probe: Probe, win: (f32, f32), beat: Beat, ev: &'static str, to: f32, ext: [f32; 2] },
    /// Poses-chave escolhidas à mão; `back` = quadros extras voltando à postura inicial.
    Keys { clip: &'static str, keys: &'static [K], back: &'static [(f32, u32)] },
}

struct Action {
    name: &'static str,
    desc: &'static str,
    kind: Kind,
}

const fn act(name: &'static str, desc: &'static str, kind: Kind) -> Action {
    Action { name, desc, kind }
}

const NONE: &[&str] = &[];
const INV0: &[&str] = &["invulneravel_ini"];
const INV1: &[&str] = &["invulneravel_fim"];
const SHOOT: &[&str] = &["projetil"];

/// De cima para baixo, com uma mão: sobe devagar, desce em dois quadros.
const CHOP: &[K] = &[(0.0, 60, 4, NONE), (0.20, 60, 5, NONE), (0.48, 150, 9, NONE), (0.57, 45, 6, NONE), (0.605, 45, 5, NONE), (0.65, 60, 10, &["golpe"]), (0.73, 100, 8, NONE), (0.87, 90, 5, NONE), (1.0, 70, 3, NONE)];
const DODGE: &[K] = &[(0.0, 50, 3, NONE), (0.05, 50, 5, INV0), (0.10, 60, 8, NONE), (0.20, 70, 7, NONE), (0.31, 70, 4, NONE), (0.40, 60, 6, INV1)];
const DODGE_BACK: &[(f32, u32)] = &[(0.55, 70), (0.95, 80)];

static ACTIONS: &[Action] = &[
    act("idle", "parado, respirando", Kind::Idle),
    act("walk", "caminhada", Kind::Gait("02_01", 0.8, 1.35, 8, 100)),
    act("run", "corrida", Kind::Gait("09_01", 0.55, 0.9, 8, 75)),
    act("jump", "pulo no lugar: agacha, sobe, cai, amortece", Kind::Jump),
    act("dodge", "esquiva para trás", Kind::Dodge("Dodge_Backward")),
    act("dodge_forward", "esquiva para a frente", Kind::Dodge("Dodge_Forward")),
    act("dodge_left", "esquiva para a esquerda do personagem", Kind::Dodge("Dodge_Left")),
    act("dodge_right", "esquiva para a direita do personagem", Kind::Dodge("Dodge_Right")),
    act("roll", "rolamento por cima do ombro", Kind::Roll),
    act("float", "flutuando no lugar", Kind::Float),
    act("fly", "voando inclinado para a frente", Kind::Fly),
    act("attack_sword", "espada: corte diagonal", Kind::Strike { clip: "1H_Melee_Attack_Slice_Diagonal", probe: Probe::Blade, win: (0.25, 0.7), beat: MEDIUM, ev: "golpe", to: 1.0, ext: [0.0, 0.0] }),
    act("attack_sword_2", "espada: corte horizontal (segundo do combo)", Kind::Strike { clip: "1H_Melee_Attack_Slice_Horizontal", probe: Probe::Blade, win: (0.2, 0.75), beat: MEDIUM, ev: "golpe", to: 1.0, ext: [0.0, 0.0] }),
    act("attack_stab", "espada: estocada", Kind::Strike { clip: "1H_Melee_Attack_Stab", probe: Probe::Fist, win: (0.2, 0.7), beat: LIGHT, ev: "golpe", to: 0.95, ext: [0.0, 0.85] }),
    act("attack_greatsword", "espadão: golpe de cima para baixo", Kind::Strike { clip: "2H_Melee_Attack_Chop", probe: Probe::Blade, win: (0.2, 0.75), beat: HEAVY, ev: "golpe", to: 1.0, ext: [0.0, 0.0] }),
    act("attack_spin", "giro completo com arma de duas mãos", Kind::Keys { clip: "2H_Melee_Attack_Spin", keys: &[(0.0, 60, 3, NONE), (0.31, 60, 4, NONE), (0.52, 150, 9, NONE), (0.73, 50, 5, NONE), (0.83, 45, 8, NONE), (0.99, 45, 6, NONE), (1.15, 45, 7, NONE), (1.27, 60, 10, &["golpe"]), (1.46, 60, 4, NONE), (1.65, 90, 6, NONE), (2.05, 85, 5, NONE)], back: &[] }),
    act("attack_dagger", "adagas: cortes cruzados", Kind::Strike { clip: "Dualwield_Melee_Attack_Slice", probe: Probe::Blades, win: (0.2, 0.75), beat: LIGHT, ev: "golpe", to: 1.0, ext: [0.0, 0.0] }),
    act("attack_spear", "lança: estocada com as duas mãos", Kind::Strike { clip: "2H_Melee_Attack_Stab", probe: Probe::Hands, win: (0.2, 0.7), beat: MEDIUM, ev: "golpe", to: 0.95, ext: [0.3, 0.7] }),
    act("attack_bow", "arco: ergue, puxa até a bochecha, solta (arma E = arco, arma D = flecha)", Kind::Bow),
    act("attack_crossbow", "besta, mosquete ou fuzil: coronha no ombro, mira, dispara, coice", Kind::Shoot(false)),
    act("attack_pistol", "pistola: estende o braço, dispara, coice", Kind::Shoot(true)),
    act("attack_staff", "cajado: ergue e bate de cima para baixo", Kind::Keys { clip: "1H_Melee_Attack_Chop", keys: CHOP, back: &[] }),
    act("attack_axe", "machado, maça ou clava de uma mão: ergue e bate de cima para baixo", Kind::Keys { clip: "1H_Melee_Attack_Chop", keys: CHOP, back: &[] }),
    act("attack_unarmed", "soco", Kind::Strike { clip: "Unarmed_Melee_Attack_Punch_A", probe: Probe::Fist, win: (0.15, 0.7), beat: LIGHT, ev: "golpe", to: 0.95, ext: [0.0, 0.85] }),
    act("attack_kick", "chute", Kind::Strike { clip: "Unarmed_Melee_Attack_Kick", probe: Probe::Foot, win: (0.15, 0.75), beat: LIGHT, ev: "golpe", to: 1.0, ext: [0.0, 0.0] }),
    act("cast", "magia rápida: recolhe e dispara", Kind::Strike { clip: "Spellcast_Shoot", probe: Probe::Blade, win: (0.15, 0.75), beat: MEDIUM, ev: "projetil", to: 1.0, ext: [0.0, 0.7] }),
    act("cast_raise", "magia: ergue a arma e canaliza", Kind::Keys { clip: "Spellcast_Raise", keys: &[(0.0, 60, 4, NONE), (0.14, 80, 5, NONE), (0.24, 60, 6, NONE), (0.37, 60, 7, NONE), (0.50, 120, 10, SHOOT), (1.0, 120, 8, NONE), (1.55, 90, 5, NONE), (1.83, 80, 6, NONE)], back: &[] }),
    act("cast_long", "magia longa: canaliza, arma e solta", Kind::Keys { clip: "Spellcast_Long", keys: &[(0.0, 60, 4, NONE), (0.22, 70, 5, NONE), (0.48, 110, 7, NONE), (0.88, 110, 4, NONE), (1.30, 130, 9, NONE), (1.45, 50, 6, NONE), (1.56, 80, 10, SHOOT), (1.72, 110, 7, NONE), (2.15, 90, 5, NONE), (2.38, 70, 3, NONE)], back: &[] }),
    act("cast_summon", "invocação: agacha e ergue os braços", Kind::Keys { clip: "Spellcast_Summon", keys: &[(2.02, 70, 4, NONE), (2.32, 70, 5, NONE), (2.62, 170, 9, NONE), (2.88, 50, 6, NONE), (2.98, 50, 5, NONE), (3.16, 80, 10, SHOOT), (3.45, 130, 7, NONE), (3.86, 80, 5, NONE), (4.02, 70, 4, NONE)], back: &[] }),
    act("block", "defesa com escudo ou arma", Kind::Keys { clip: "Block", keys: &[(0.0, 50, 4, NONE), (0.1, 50, 5, NONE), (0.25, 70, 8, NONE), (0.45, 160, 10, NONE), (0.8, 80, 5, NONE), (1.0, 80, 4, NONE)], back: &[] }),
    act("hurt", "levou dano: clarão, tranco para trás e volta à guarda", Kind::Hurt),
    act("death", "leva o golpe, gira e cai de costas (termina deitado de lado para a câmera)", Kind::Death),
    act("throw", "arremesso", Kind::Keys { clip: "Throw", keys: &[(0.0, 60, 4, NONE), (0.26, 60, 5, NONE), (0.52, 140, 9, NONE), (0.65, 45, 6, NONE), (0.70, 45, 5, NONE), (0.755, 60, 10, SHOOT), (0.88, 100, 7, NONE), (1.10, 80, 5, NONE), (1.25, 70, 4, NONE)], back: &[] }),
    act("taunt", "provocação: salta e abre a guarda", Kind::Keys { clip: "Taunt", keys: &[(0.0, 70, 4, NONE), (0.12, 100, 8, NONE), (0.25, 60, 6, NONE), (0.45, 100, 7, NONE), (0.65, 60, 5, NONE), (0.78, 90, 8, &["aterrissa"]), (0.92, 170, 9, NONE), (1.03, 80, 4, NONE)], back: &[] }),
];

pub struct Library {
    cmu: HashMap<&'static str, Track>,
    kay: HashMap<&'static str, Track>,
    /// Postura parada: média da captura 77_02.
    stand: Pose,
}

const CMU: [&str; 5] = ["02_01", "09_01", "77_02", "16_01", "127_23"];

impl Library {
    /// `assets` é a pasta que contém `mocap/cmu/*.bvh` e `mocap/kaykit/*.glb`.
    pub fn load(assets: &Path) -> Res<Library> {
        let read = |p: std::path::PathBuf| std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()));
        let clips: Vec<&'static str> = ACTIONS
            .iter()
            .filter_map(|a| match &a.kind {
                Kind::Strike { clip, .. } | Kind::Keys { clip, .. } | Kind::Dodge(clip) => Some(*clip),
                Kind::Death => Some("Death_A"),
                Kind::Hurt => Some("Hit_A"),
                _ => None,
            })
            .collect();
        std::thread::scope(|sc| {
            let kay = sc.spawn(|| -> Res<HashMap<&'static str, Track>> {
                let g = Glb::parse(&read(assets.join("mocap/kaykit/Skeleton_Mage.glb"))?)?;
                clips
                    .iter()
                    .map(|&c| {
                        let mut t = retarget::from_glb(&g, c)?;
                        tuck_arms(&mut t, 0.42);
                        Ok((c, t))
                    })
                    .collect()
            });
            let hs: Vec<_> = CMU
                .iter()
                .map(|&f| {
                    let read = &read;
                    sc.spawn(move || -> Res<(&'static str, Track)> {
                        let p = assets.join(format!("mocap/cmu/{f}.bvh"));
                        let b = Bvh::parse(&String::from_utf8_lossy(&read(p)?)).map_err(|e| format!("{f}: {e}"))?;
                        let mut t = retarget::from_bvh(&b).map_err(|e| format!("{f}: {e}"))?;
                        cycle::face_forward(&mut t);
                        Ok((f, t))
                    })
                })
                .collect();
            let mut cmu = HashMap::new();
            for h in hs {
                let (f, t) = h.join().map_err(|_| "falha ao ler BVH")??;
                cmu.insert(f, t);
            }
            let kay = kay.join().map_err(|_| "falha ao ler GLB")??;
            let stand = standing(&cmu["77_02"]);
            Ok(Library { cmu, kay, stand })
        })
    }

    /// (ação, descrição curta) na ordem recomendada para o sheet.
    pub fn actions(&self) -> Vec<(&'static str, &'static str)> {
        ACTIONS.iter().map(|a| (a.name, a.desc)).collect()
    }

    pub fn get(&self, action: &str, opt: &ClipOpt) -> Res<Clip> {
        let a = ACTIONS.iter().find(|a| a.name == action).ok_or_else(|| format!("acao desconhecida: {action}"))?;
        let mut c = match &a.kind {
            Kind::Idle => self.idle(opt),
            Kind::Gait(f, lo, hi, n, ms) => self.gait(f, (*lo, *hi), *n, *ms, opt)?,
            Kind::Jump => self.jump(opt),
            Kind::Roll => self.roll(opt),
            Kind::Float => self.float(opt),
            Kind::Fly => self.fly(opt),
            Kind::Bow => self.bow(opt),
            Kind::Shoot(curta) => self.shoot(*curta, opt),
            Kind::Death => self.death(opt),
            Kind::Hurt => self.hurt(opt),
            Kind::Dodge(clip) => self.dodge(clip, opt),
            Kind::Strike { clip, probe, win, beat, ev, to, ext } => {
                let t = &self.kay[clip];
                let s = find_strike(t, *probe, *win);
                self.shot(t, clip, strike_keys(&s, 0.0, t.duration() * to, *beat, ev), &[], *ext, opt)
            }
            Kind::Keys { clip, keys, back } => {
                let t = &self.kay[clip];
                self.shot(t, clip, keys.iter().map(|k| key(k.0, k.1, k.2, k.3)).collect(), back, [0.0; 2], opt)
            }
        };
        c.name = a.name.into();
        Ok(c)
    }

    /// Clipe KayKit a partir de poses-chave.
    fn shot(&self, t: &Track, clip: &str, mut keys: Vec<Key>, back: &[(f32, u32)], ext: [f32; 2], opt: &ClipOpt) -> Clip {
        // Instantes além do fim da fonte = volta gradual à postura inicial.
        let end = t.duration();
        for (k, ms) in back {
            keys.push(key(end + k, *ms, 4, &[]));
        }
        let keys = fit(keys, opt.frames);
        // Começa e termina a meio caminho da postura parada, para emendar com o idle sem salto.
        let ready = |p: &Pose| {
            let low = p.clear[0].min(p.clear[1]);
            Pose { rot: mix(&p.rot, &self.stand.rot, 0.5), clear: p.clear.map(|c| c - low), ..*p }
        };
        let first = t.at(keys[0].t);
        let mut poses: Vec<Pose> = keys
            .iter()
            .map(|k| if k.t <= end { t.at(k.t) } else { cycle::lerp_pose(&t.at(end), &ready(&first), (k.t - end).min(1.0)) })
            .collect();
        poses[0] = ready(&poses[0]);
        let n = poses.len();
        if back.is_empty() && !clip.starts_with("Death") {
            poses[n - 1] = ready(&poses[n - 1]);
        }
        if let Some(h) = keys.iter().position(|k| k.ev.iter().any(|e| *e == "golpe" || *e == "projetil")) {
            // Alcance: estica no contato, cresce antes e recolhe depois.
            for (i, k) in [(h.wrapping_sub(1), 0.35), (h, 1.0), (h + 1, 0.85), (h + 2, 0.3)] {
                if i >= n {
                    continue;
                }
                for s in 0..2 {
                    if ext[s] > 0.0 {
                        extend_arm(&mut poses[i].rot, s, ext[s] * k, 0.5);
                    }
                }
                if clip.ends_with("Kick") {
                    extend_leg(&mut poses[i].rot, 1, 0.8 * k);
                }
            }
        }
        if clip == "Taunt" {
            for p in &mut poses {
                p.clear = p.clear.map(|c| c * 0.6); // salto de desenho animado, contido
            }
        }
        let h0 = first.hip;
        let xz: Vec<Vec3> = poses.iter().map(|p| Vec3::new(p.hip.x - h0.x, 0.0, p.hip.z - h0.z)).collect();
        let st = Style { exag: opt.exaggerate, trunk: 0.5, limbs: 0.8, bob: 0.0, plant: true };
        let ms: Vec<u32> = keys.iter().map(|k| k.ms).collect();
        Clip { name: String::new(), looped: false, frames: finish(&poses, &ms, &xz, &st, false), events: events(&keys), speed: 0.0, source: format!("KayKit {clip} (CC0)") }
    }

    fn dodge(&self, clip: &str, opt: &ClipOpt) -> Clip {
        let t = &self.kay[clip];
        let mut c = self.shot(t, clip, DODGE.iter().map(|k| key(k.0, k.1, k.2, k.3)).collect(), DODGE_BACK, [0.0; 2], opt);
        let far = c.frames.iter().map(|f| Vec3::new(f.root.x, 0.0, f.root.z).length()).fold(0.0, f32::max);
        // No quadro fica só parte do deslocamento; o resto quem faz é o motor, com `speed`.
        for f in &mut c.frames {
            f.root.x *= 0.5;
            f.root.z *= 0.5;
        }
        c.speed = 1.6 * far / (c.frames.iter().map(|f| f.ms).sum::<u32>() as f32 / 1000.0);
        c
    }

    fn death(&self, opt: &ClipOpt) -> Clip {
        const K: [(f32, u32, u8, f32); 7] = [(0.0, 60, 4, 0.0), (0.12, 70, 7, 6.0), (0.25, 80, 6, 24.0), (0.38, 70, 5, 50.0), (0.50, 60, 6, 74.0), (0.62, 90, 8, 86.0), (0.80, 220, 10, 90.0)];
        let t = &self.kay["Death_A"];
        let keys = fit(K.iter().map(|k| key(k.0, k.1, k.2, NONE)).collect(), opt.frames);
        let yaw: Vec<f32> = keys
            .iter()
            .map(|k| {
                let j = K.partition_point(|x| x.0 <= k.t).clamp(1, K.len() - 1);
                let (a, b) = (K[j - 1], K[j]);
                a.3 + (b.3 - a.3) * ((k.t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
            })
            .collect();
        let n = keys.len();
        let mut c = self.shot(t, "Death_A", keys, &[], [0.0; 2], opt);
        // Gira enquanto cai: de frente para a câmera, um corpo caído para trás vira um borrão.
        for (f, y) in c.frames.iter_mut().zip(&yaw) {
            let q = Quat::from_rotation_y(deg(*y));
            f.giro = *y;
            f.rot = f.rot.map(|r| (q * r).normalize());
            let r = q * Vec3::new(f.root.x, 0.0, f.root.z) * 0.5;
            (f.root.x, f.root.z) = (r.x, r.z);
            if f.dir(Bone::Spine).y < 0.35 && (f.contact[0] || f.contact[1]) {
                lay_down(f);
            }
        }
        c.frames[n - 1].contact = [false; 2];
        c.source = "KayKit Death_A (CC0) + giro procedural".into();
        c
    }

    /// O golpe já aconteceu quando a ação começa: o primeiro quadro é o impacto, com o evento "clarao". O
    /// corpo é jogado para trás e arqueia; um pé fica preso, o outro recua para segurar o tranco.
    fn hurt(&self, opt: &ClipOpt) -> Clip {
        // (instante, ms, importância, força do tranco)
        const K: [(f32, u32, u8, f32); 6] = [(0.07, 70, 10, 0.70), (0.13, 70, 9, 1.0), (0.17, 80, 5, 0.90), (0.26, 70, 6, 0.60), (0.36, 70, 4, 0.28), (0.52, 70, 8, 0.0)];
        let keys = fit(K.iter().enumerate().map(|(i, k)| key(k.0, k.1, k.2, if i == 0 { &["clarao"] } else { NONE })).collect(), opt.frames);
        let forca: Vec<f32> = keys
            .iter()
            .map(|k| {
                let j = K.partition_point(|x| x.0 <= k.t).clamp(1, K.len() - 1);
                let (a, b) = (K[j - 1], K[j]);
                (a.3 + (b.3 - a.3) * ((k.t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)) * (0.55 + 0.375 * opt.exaggerate.clamp(0.4, 1.8))
            })
            .collect();
        let mut c = self.shot(&self.kay["Hit_A"], "Hit_A", keys, &[], [0.0; 2], opt);
        for (f, k) in c.frames.iter_mut().zip(&forca) {
            if *k < 0.01 {
                continue;
            }
            let pes = joints(&f.rot, f.root).ankle;
            let mut b = Build::new(f.rot);
            b.turn(Bone::Spine, eul(-15.0 * k, 0.0, 0.0)).turn(Bone::Chest, eul(-9.0 * k, 0.0, 0.0)).turn(Bone::Head, eul(-12.0 * k, 0.0, 0.0));
            // Os braços ficam para trás do movimento: abrem e vão à frente.
            b.turn(Bone::ArmL, eul(-14.0 * k, 0.0, 24.0 * k)).turn(Bone::ArmR, eul(-14.0 * k, 0.0, -24.0 * k));
            f.rot = b.rot;
            f.root.z -= 0.26 * k;
            f.root.y -= 0.05 * k;
            crate::body::leg_ik(&mut f.rot, f.root, 0, pes[0]);
            crate::body::leg_ik(&mut f.rot, f.root, 1, pes[1] - Vec3::Z * 0.34 * *k);
        }
        c.source = "KayKit Hit_A (CC0) + tranco procedural".into();
        c
    }

    fn gait(&self, file: &str, period: (f32, f32), n: usize, ms: u32, opt: &ClipOpt) -> Res<Clip> {
        let cy = Cycle::extract(&self.cmu[file], period.0, period.1, true)?;
        let total = ms * n as u32;
        let n = opt.frames.unwrap_or(n).clamp(2, 32);
        let mut poses: Vec<Pose> = (0..n).map(|i| cy.at(i as f32 / n as f32 + 0.004)).collect();
        level_head(&mut poses, deg(2.0));
        steady_weapon(&mut poses, Vec3::new(0.12, 0.45, 0.88), 0.5);
        let xz: Vec<Vec3> = poses.iter().map(|p| Vec3::new(p.hip.x, 0.0, p.hip.z)).collect();
        let st = Style { exag: opt.exaggerate, trunk: 0.8, limbs: 1.0, bob: 4.0, plant: true };
        let mut frames = finish(&poses, &split(total, n), &xz, &st, true);
        for (i, f) in frames.iter_mut().enumerate() {
            f.contact = cy.touch(i as f32 / n as f32 + 0.004);
        }
        // O exagero alonga a passada; a velocidade acompanha para o pé não deslizar.
        let sweep = |f: &dyn Fn(usize) -> Rots| {
            let z: Vec<f32> = (0..n).map(|i| joints(&f(i), Vec3::ZERO)).map(|j| j.ankle[0].z - j.hip.z).collect();
            z.iter().copied().fold(f32::MIN, f32::max) - z.iter().copied().fold(f32::MAX, f32::min)
        };
        let gain = sweep(&|i| frames[i].rot) / sweep(&|i| poses[i].rot).max(1e-3);
        let speed = cy.stride * gain / (total as f32 / 1000.0);
        let events = steps(&frames);
        Ok(Clip { name: String::new(), looped: true, frames, events, speed, source: format!("mocap CMU {file}") })
    }

    fn idle(&self, opt: &ClipOpt) -> Clip {
        let n = opt.frames.unwrap_or(6).clamp(2, 32);
        let e = opt.exaggerate.max(0.0);
        let poses: Vec<Pose> = (0..n)
            .map(|i| {
                let u = i as f32 / n as f32;
                breathe(&self.stand, u, e)
            })
            .collect();
        let frames = finish(&poses, &split(840, n), &vec![Vec3::ZERO; n], &Style { exag: 1.0, trunk: 0.0, limbs: 0.0, bob: 0.0, plant: false }, true);
        // Sobe e desce com os pés presos: o joelho cede na expiração.
        let frames = sink(frames, |i| -0.045 * e * swell(i as f32 / n as f32));
        Clip { name: String::new(), looped: true, frames, events: vec![], speed: 0.0, source: "mocap CMU 77_02 (postura) + respiração procedural".into() }
    }

    fn jump(&self, opt: &ClipOpt) -> Clip {
        let t = &self.cmu["16_01"];
        let n = t.poses.len();
        let low = |i: usize| t.poses[i].clear[0].min(t.poses[i].clear[1]);
        let apex = (0..n).max_by(|&a, &b| low(a).total_cmp(&low(b))).unwrap();
        let off = (0..apex).rev().find(|&i| low(i) < 0.02).unwrap_or(0);
        let land = (apex..n).find(|&i| low(i) < 0.02).unwrap_or(n - 1);
        let y = |i: usize| t.poses[i].hip.y;
        let dip = (off.saturating_sub(70)..off).min_by(|&a, &b| y(a).total_cmp(&y(b))).unwrap_or(off);
        let absorb = (land..(land + 50).min(n)).min_by(|&a, &b| y(a).total_cmp(&y(b))).unwrap_or(land);
        let s = |i: usize| i as f32 * t.dt;
        let keys = vec![
            key(s(dip) - 0.36, 60, 3, &[]),
            key(s(dip) - 0.14, 60, 4, &[]),
            key(s(dip), 110, 9, &[]),
            key(s(off), 50, 7, &[]),
            key(s(off) + (s(apex) - s(off)) * 0.5, 70, 5, &[]),
            key(s(apex), 100, 10, &[]),
            key(s(apex) + (s(land) - s(apex)) * 0.6, 70, 4, &[]),
            key(s(land), 50, 8, &["aterrissa"]),
            key(s(absorb), 100, 8, &[]),
            key(s(absorb) + 0.28, 80, 4, &[]),
        ];
        let keys = fit(keys, opt.frames);
        let mut poses: Vec<Pose> = keys.iter().map(|k| t.at(k.t)).collect();
        level_head(&mut poses, 0.0);
        steady_weapon(&mut poses, Vec3::new(0.12, 0.45, 0.88), 0.7);
        // A captura pula um pouco para a frente; no jogo quem move é o motor.
        let xz = in_place(&poses, 0.5);
        let mut st = Style { exag: opt.exaggerate, trunk: 0.6, limbs: 1.0, bob: 0.0, plant: true };
        for p in &mut poses {
            for c in &mut p.clear {
                *c *= 1.0 + 2.0 * (opt.exaggerate - 1.0).max(0.0);
            }
        }
        st.limbs = 1.2;
        let ms: Vec<u32> = keys.iter().map(|k| k.ms).collect();
        Clip { name: String::new(), looped: false, frames: finish(&poses, &ms, &xz, &st, false), events: events(&keys), speed: 0.0, source: "mocap CMU 16_01".into() }
    }

    fn roll(&self, opt: &ClipOpt) -> Clip {
        let t = &self.cmu["127_23"];
        let keys: Vec<Key> = [
            (0.13, 50, 4, NONE),
            (0.36, 55, 7, INV0),
            (0.55, 50, 8, NONE),
            (0.70, 50, 6, NONE),
            (0.86, 55, 9, NONE),
            (1.00, 55, 8, NONE),
            (1.14, 55, 7, NONE),
            (1.32, 60, 8, INV1),
            (1.62, 70, 6, NONE),
            (1.88, 70, 5, NONE),
        ]
        .iter()
        .map(|k: &K| key(k.0, k.1, k.2, k.3))
        .collect();
        let keys = fit(keys, opt.frames);
        let poses: Vec<Pose> = keys.iter().map(|k| t.at(k.t)).collect();
        let xz = in_place(&poses, 0.4);
        let adv = poses[poses.len() - 1].hip - poses[0].hip;
        let ms: Vec<u32> = keys.iter().map(|k| k.ms).collect();
        let total = ms.iter().sum::<u32>() as f32 / 1000.0;
        // Rolamento não exagera: os ângulos já são extremos.
        let st = Style { exag: 1.0, trunk: 0.0, limbs: 0.0, bob: 0.0, plant: true };
        Clip { name: String::new(), looped: false, frames: finish(&poses, &ms, &xz, &st, false), events: events(&keys), speed: Vec3::new(adv.x, 0.0, adv.z).length() / total, source: "mocap CMU 127_23".into() }
    }

    fn float(&self, opt: &ClipOpt) -> Clip {
        let n = opt.frames.unwrap_or(8).clamp(2, 32);
        let e = opt.exaggerate.max(0.0);
        let frames = (0..n)
            .zip(split(960, n))
            .map(|(i, ms)| {
                let u = i as f32 / n as f32;
                let (a, b) = (wave(u), wave(u - 0.18)); // os membros atrasam em relação ao corpo
                let mut p = Build::new(self.stand.rot);
                p.set(Bone::Hips, eul(4.0 + 1.5 * a * e, 0.0, 1.5 * b * e)).set(Bone::Spine, eul(2.0, 0.0, 0.0)).set(Bone::Chest, eul(-3.0 - 2.0 * a * e, 0.0, -b * e)).set(Bone::Head, eul(3.0 - 2.0 * b * e, 0.0, 0.0));
                // Pernas soltas, uma mais dobrada que a outra, pontas dos pés para baixo.
                p.local(Bone::ThighL, eul(-20.0 - 4.0 * b * e, 0.0, 5.0)).local(Bone::ShinL, eul(42.0 + 6.0 * b * e, 0.0, 0.0)).local(Bone::FootL, eul(28.0 + 5.0 * b * e, 0.0, 0.0));
                p.local(Bone::ThighR, eul(-4.0 - 3.0 * b * e, 0.0, -5.0)).local(Bone::ShinR, eul(16.0 + 5.0 * b * e, 0.0, 0.0)).local(Bone::FootR, eul(34.0 + 5.0 * b * e, 0.0, 0.0));
                for (s, x) in [(0usize, 1.0f32), (1, -1.0)] {
                    let arm = crate::body::ARM[s];
                    p.local(arm[0], eul(-6.0, 0.0, x * (30.0 - 7.0 * b * e))).local(arm[1], eul(-34.0 - 5.0 * b * e, 0.0, 0.0)).local(arm[2], eul(-6.0 * b * e, 0.0, 0.0));
                    p.set(arm[3], Quat::from_rotation_arc(Vec3::Y, Vec3::new(0.25 * x, 0.75 + 0.06 * b, 0.6).normalize()));
                }
                ClipFrame { ms, root: Vec3::new(0.02 * wave(u - 0.25) * e, 0.26 + 0.07 * a * e, 0.0), rot: p.rot, contact: [false; 2], giro: 0.0 }
            })
            .collect();
        Clip { name: String::new(), looped: true, frames, events: vec![], speed: 0.0, source: "procedural".into() }
    }

    fn fly(&self, opt: &ClipOpt) -> Clip {
        let n = opt.frames.unwrap_or(8).clamp(2, 32);
        let e = opt.exaggerate.max(0.0);
        let frames = (0..n)
            .zip(split(720, n))
            .map(|(i, ms)| {
                let u = i as f32 / n as f32;
                let (a, b, c) = (wave(u), wave(u - 0.15), wave(u - 0.3)); // ondulação que corre da cabeça aos pés
                let mut p = Build::neutral();
                p.set(Bone::Hips, eul(58.0 + 4.0 * b * e, 0.0, 0.0)).set(Bone::Spine, eul(52.0 + 3.0 * a * e, 0.0, 0.0)).set(Bone::Chest, eul(44.0 + 4.0 * a * e, 0.0, 0.0)).set(Bone::Head, eul(12.0 - 3.0 * a * e, 0.0, 0.0));
                p.local(Bone::ThighL, eul(8.0 + 7.0 * c * e, 0.0, 4.0)).local(Bone::ShinL, eul(14.0 - 9.0 * c * e, 0.0, 0.0)).local(Bone::FootL, eul(48.0, 0.0, 0.0));
                p.local(Bone::ThighR, eul(8.0 - 7.0 * c * e, 0.0, -4.0)).local(Bone::ShinR, eul(18.0 + 9.0 * c * e, 0.0, 0.0)).local(Bone::FootR, eul(48.0, 0.0, 0.0));
                for (s, x) in [(0usize, 1.0f32), (1, -1.0)] {
                    let arm = crate::body::ARM[s];
                    // Braços abertos e jogados para trás, batendo de leve.
                    p.local(arm[0], eul(22.0, 0.0, x * (52.0 + 11.0 * b * e))).local(arm[1], eul(-14.0 - 7.0 * c * e, 0.0, 0.0)).local(arm[2], eul(8.0 * c * e, 0.0, 0.0));
                    let d = p.rot[arm[2] as usize] * Vec3::NEG_Y;
                    p.set(arm[3], Quat::from_rotation_arc(Vec3::Y, (d * 0.35 + Vec3::new(0.1 * x, -0.1, -0.9)).normalize()));
                }
                ClipFrame { ms, root: Vec3::new(0.0, 0.42 + 0.07 * a * e, 0.0), rot: p.rot, contact: [false; 2], giro: 0.0 }
            })
            .collect();
        Clip { name: String::new(), looped: true, frames, events: vec![], speed: 3.0, source: "procedural".into() }
    }

    /// Pés afastados, corpo de lado (ombro esquerdo no alvo), cabeça no alvo.
    fn de_lado(&self, turn: f32, lean: f32) -> Build {
        let mut p = Build::new(self.stand.rot);
        p.turn(Bone::Hips, Quat::from_rotation_y(deg(-turn * 0.6)));
        p.set(Bone::Spine, eul(lean * 0.5, -turn * 0.8, 0.0)).set(Bone::Chest, eul(lean, -turn, 0.0)).set(Bone::Head, eul(2.0, -turn * 0.12, 0.0));
        // Pernas: a esquerda pisa à frente, a direita atrás.
        let k = turn / 62.0;
        p.set(Bone::ThighL, eul(-15.0 * k - 2.0, -18.0 * k, 5.0)).set(Bone::ShinL, eul(4.0 * k + 4.0, -18.0 * k, 3.0)).set(Bone::FootL, eul(0.0, -10.0 * k + 12.0, 0.0));
        p.set(Bone::ThighR, eul(13.0 * k - 2.0, -38.0 * k, -6.0)).set(Bone::ShinR, eul(21.0 * k + 4.0, -38.0 * k, -3.0)).set(Bone::FootR, eul(0.0, -58.0 * k - 12.0, 0.0));
        p
    }

    /// Ergue, mira, dispara, leva o coice e baixa. O cano aponta para a frente do personagem, com o cabo para
    /// baixo. A arma comprida vai com a coronha no ombro direito e a mão esquerda à frente; a pistola, no fim do
    /// braço estendido, com o ombro direito para o alvo.
    fn shoot(&self, curta: bool, opt: &ClipOpt) -> Clip {
        let e = opt.exaggerate.clamp(0.6, 2.0);
        // Tronco (giro, inclinação), mão direita, mão esquerda e direção do cano; as mãos contam do pescoço.
        let mk = |turn: f32, lean: f32, r: [f32; 3], l: [f32; 3], cano: [f32; 3]| {
            let mut p = self.de_lado(turn, lean);
            if curta {
                p.rot = mirror(&p.rot);
            }
            p.reach(1, r.into(), Vec3::new(-0.7, -1.0, -0.1)).reach(0, l.into(), if curta { Vec3::new(0.5, -0.2, -1.0) } else { Vec3::new(0.3, -1.0, 0.1) });
            let cano = Vec3::from(cano).normalize();
            p.set(Bone::WeaponR, Quat::from_rotation_arc(Vec3::Y, cano)).set(Bone::WeaponL, Quat::from_rotation_arc(Vec3::Y, Vec3::new(0.05, 0.5, 0.85).normalize()));
            p.pose([0.0; 2])
        };
        let c = 0.12 + 0.10 * e; // quanto o cano sobe no coice
        let poses = if curta {
            let l = [0.33, -0.48, -0.06];
            [
                (mk(8.0, 1.0, [-0.30, -0.46, 0.26], l, [0.0, -0.35, 1.0]), 60, 4, NONE),
                (mk(20.0, 2.0, [-0.33, -0.26, 0.46], l, [0.0, 0.40, 1.0]), 60, 5, NONE),
                (mk(30.0, 0.0, [-0.34, -0.15, 0.62], l, [0.0, 0.02, 1.0]), 150, 9, NONE),
                (mk(26.0, -4.0 * e, [-0.35, -0.06, 0.52], l, [0.0, c * 2.2, 1.0]), 60, 10, SHOOT),
                (mk(28.0, -2.0, [-0.34, -0.12, 0.59], l, [0.0, c * 0.9, 1.0]), 100, 6, NONE),
                (mk(29.0, 0.0, [-0.34, -0.18, 0.59], l, [0.0, 0.0, 1.0]), 80, 5, NONE),
                (mk(14.0, 1.0, [-0.28, -0.34, 0.42], l, [0.0, -0.20, 1.0]), 80, 4, NONE),
            ]
        } else {
            [
                (mk(12.0, 1.0, [-0.26, -0.48, 0.24], [0.10, -0.34, 0.42], [0.45, 0.40, 0.75]), 60, 4, NONE),
                (mk(26.0, 3.0, [-0.24, -0.32, 0.26], [-0.02, -0.26, 0.50], [0.18, 0.12, 0.97]), 60, 5, NONE),
                (mk(38.0, 3.0, [-0.21, -0.22, 0.25], [-0.17, -0.24, 0.56], [0.0, 0.0, 1.0]), 150, 9, NONE),
                (mk(42.0, -3.0 * e, [-0.22, -0.18, 0.16], [-0.18, -0.17, 0.49], [0.0, c, 1.0]), 60, 10, SHOOT),
                (mk(40.0, -1.0, [-0.21, -0.20, 0.21], [-0.17, -0.21, 0.53], [0.0, c * 0.4, 1.0]), 100, 6, NONE),
                (mk(38.0, 2.0, [-0.21, -0.23, 0.25], [-0.17, -0.25, 0.56], [0.0, 0.0, 1.0]), 80, 5, NONE),
                (mk(20.0, 1.0, [-0.25, -0.40, 0.26], [0.04, -0.32, 0.46], [0.30, 0.28, 0.85]), 80, 4, NONE),
            ]
        };
        self.seguidas(&poses, opt)
    }

    /// Clipe de poses montadas à mão: (pose, ms, importância, eventos).
    fn seguidas(&self, poses: &[(Pose, u32, u8, &[&'static str])], opt: &ClipOpt) -> Clip {
        let keys: Vec<Key> = poses.iter().enumerate().map(|(i, p)| key(i as f32, p.1, p.2, p.3)).collect();
        let keys = fit(keys, opt.frames);
        let ps: Vec<Pose> = keys
            .iter()
            .map(|k| {
                let i = (k.t as usize).min(poses.len() - 1);
                cycle::lerp_pose(&poses[i].0, &poses[(i + 1).min(poses.len() - 1)].0, k.t - i as f32)
            })
            .collect();
        let ms: Vec<u32> = keys.iter().map(|k| k.ms).collect();
        let st = Style { exag: 1.0, trunk: 0.0, limbs: 0.0, bob: 0.0, plant: true };
        Clip { name: String::new(), looped: false, frames: finish(&ps, &ms, &vec![Vec3::ZERO; ps.len()], &st, false), events: events(&keys), speed: 0.0, source: "procedural".into() }
    }

    fn bow(&self, opt: &ClipOpt) -> Clip {
        let e = opt.exaggerate.clamp(0.6, 2.0);
        let bow = |p: &mut Build, tilt: f32, aim: f32| {
            p.set(Bone::WeaponL, eul(-aim, 0.0, tilt));
        };
        // Flecha: da mão da corda até a mão do arco.
        let arrow = |p: &mut Build| {
            let j = joints(&p.rot, Vec3::ZERO);
            let d = (j.hand[0] - j.hand[1]).normalize_or(Vec3::Z);
            p.set(Bone::WeaponR, Quat::from_rotation_arc(Vec3::Y, d));
        };
        let down = Vec3::new(0.0, -1.0, -0.2);
        let mk = |turn: f32, lean: f32, l: Vec3, r: Vec3, rp: Vec3, tilt: f32, aim: f32| {
            let mut p = self.de_lado(turn, lean);
            p.reach(0, l, down).reach(1, r, rp);
            bow(&mut p, tilt, aim);
            arrow(&mut p);
            p.pose([0.0; 2])
        };
        let t = 62.0 * (0.9 + 0.1 * e);
        let back = Vec3::new(-0.9, 0.25, -0.5);
        let poses = [
            (mk(14.0, 2.0, Vec3::new(0.30, -0.42, 0.22), Vec3::new(-0.26, -0.44, 0.16), down, -14.0, 30.0), 60, 4, NONE),
            (mk(34.0, 4.0, Vec3::new(0.24, -0.26, 0.56), Vec3::new(0.05, -0.28, 0.42), down, -14.0, 24.0), 70, 5, NONE),
            (mk(50.0, 1.0, Vec3::new(0.17, -0.02, 0.73), Vec3::new(0.08, -0.04, 0.50), back, -9.0, 4.0), 70, 6, NONE),
            (mk(t - 4.0, -1.0, Vec3::new(0.15, 0.01, 0.77), Vec3::new(0.01, 0.03, 0.27), back, -8.0, 0.0), 60, 5, NONE),
            (mk(t, -3.0 * e, Vec3::new(0.14, 0.03, 0.78), Vec3::new(-0.05, 0.07, 0.08), back, -8.0, 0.0), 170, 9, NONE),
            (mk(t + 3.0, -4.0 * e, Vec3::new(0.14, 0.05, 0.79), Vec3::new(-0.20, 0.10, -0.10), back, -6.0, -6.0), 60, 10, SHOOT),
            (mk(t + 1.0, -2.0, Vec3::new(0.15, -0.01, 0.77), Vec3::new(-0.34, 0.03, -0.14), back, -10.0, 10.0), 110, 6, NONE),
            (mk(36.0, 1.0, Vec3::new(0.22, -0.24, 0.52), Vec3::new(-0.28, -0.28, 0.06), down, -14.0, 24.0), 90, 4, NONE),
        ];
        self.seguidas(&poses, opt)
    }
}

/// Postura parada: média do trecho mais calmo da captura, com ajuste leve para ler em sprite.
fn standing(t: &Track) -> Pose {
    let win = (0.8 / t.dt) as usize;
    let n = t.poses.len();
    // Trecho com menos movimento do quadril e do tronco.
    let cost = |i: usize| {
        let m = &t.poses[i + win / 2].rot;
        (0..win).step_by(8).map(|k| cycle::pose_dist(&t.poses[i + k].rot, m)).sum::<f32>()
    };
    let best = (0..n - win).step_by(12).min_by(|&a, &b| cost(a).total_cmp(&cost(b))).unwrap_or(0);
    let mut c = t.cut(best as f32 * t.dt, (best + win) as f32 * t.dt);
    cycle::face_forward(&mut c);
    let m = mean_pose(&c);
    // Meio caminho entre a pose e o espelho dela: tira a torção, mantém a naturalidade.
    let mut p = m;
    p.rot = mix(&m.rot, &mirror(&m.rot), 0.35);
    let mut b = Build::new(p.rot);
    b.set(Bone::Head, eul(2.0, 0.0, 0.0));
    for (s, x) in [(0usize, 1.0f32), (1, -1.0)] {
        let arm = crate::body::ARM[s];
        let q = b.rot[Bone::Chest as usize];
        // Braços um pouco afastados e cotovelos soltos, para a silhueta ter "ar".
        b.turn(arm[0], q * eul(0.0, 0.0, x * 9.0) * q.inverse());
        let f = b.rot[arm[0] as usize];
        b.turn(arm[1], f * eul(-14.0, 0.0, 0.0) * f.inverse());
        b.set(arm[3], Quat::from_rotation_arc(Vec3::Y, Vec3::new(0.12 * x, 0.45, 0.88).normalize()));
    }
    // O ator da captura para de pernas abertas: em sprite, os pés ficam quase debaixo do quadril.
    for (l, x) in crate::body::LEG.iter().zip([1.0f32, -1.0]) {
        b.turn(l[0], eul(0.0, 0.0, -x * 4.5));
    }
    flat_feet(&mut b.rot);
    p.rot = b.rot;
    p.clear = [0.0; 2];
    p
}

/// Um instante da respiração sobre a postura `p` (u = fase do ciclo).
fn breathe(p: &Pose, u: f32, e: f32) -> Pose {
    let a = swell(u); // 0 = pulmão cheio, 1 = vazio
    let b = swell(u - 0.12); // braços e cabeça chegam atrasados
    let mut q = Build::new(p.rot);
    q.turn(Bone::Spine, eul(2.0 * a * e, 0.0, 0.0));
    q.turn(Bone::Chest, eul(2.5 * a * e, 0.0, 0.0));
    q.turn(Bone::Head, eul(-3.0 * b * e, 0.0, 0.0));
    for (s, x) in [(0usize, 1.0f32), (1, -1.0)] {
        let arm = crate::body::ARM[s];
        q.turn(arm[0], eul(-1.5 * b * e, 0.0, -x * 4.0 * b * e));
        q.turn(arm[1], eul(-3.0 * b * e, 0.0, 0.0));
    }
    Pose { rot: q.rot, ..*p }
}

/// Corpo deitado: encosta o tronco no chão e recolhe as pernas para os pés não afundarem.
/// (As pernas curtas da fonte deixariam o quadril no ar em um corpo humano.)
fn lay_down(f: &mut ClipFrame) {
    let j = joints(&f.rot, f.root);
    let low = [(j.hip, 0.11), (j.waist, 0.11), (j.neck, 0.10), (j.crown, 0.05)].iter().map(|(p, r)| p.y - r).fold(f32::MAX, f32::min);
    f.root.y -= low.max(0.0);
    for s in 0..2 {
        let j = joints(&f.rot, f.root);
        if j.sole()[s] < 0.0 {
            crate::body::leg_ik(&mut f.rot, f.root, s, j.ankle[s] - Vec3::Y * j.sole()[s]);
        }
    }
}

/// Desce o quadril de cada quadro mantendo os pés no lugar.
fn sink(mut fs: Vec<ClipFrame>, dy: impl Fn(usize) -> f32) -> Vec<ClipFrame> {
    for (i, f) in fs.iter_mut().enumerate() {
        let j = joints(&f.rot, f.root);
        f.root.y += dy(i);
        for s in 0..2 {
            crate::body::leg_ik(&mut f.rot, f.root, s, j.ankle[s]);
        }
    }
    fs
}

/// Divide `total` ms em `n` quadros sem perder o resto.
fn split(total: u32, n: usize) -> Vec<u32> {
    let n = n as u32;
    (0..n).map(|i| (total * (i + 1) / n) - (total * i / n)).collect()
}

/// Deslocamento horizontal sem o avanço de ponta a ponta, atenuado.
fn in_place(ps: &[Pose], k: f32) -> Vec<Vec3> {
    let n = (ps.len() - 1).max(1) as f32;
    let (a, b) = (ps[0].hip, ps[ps.len() - 1].hip);
    ps.iter().enumerate().map(|(i, p)| (p.hip - a.lerp(b, i as f32 / n)) * Vec3::new(k, 0.0, k)).collect()
}

fn events(keys: &[Key]) -> Vec<ClipEvent> {
    keys.iter().enumerate().flat_map(|(i, k)| k.ev.iter().map(move |e| ClipEvent { frame: i, name: e.to_string() })).collect()
}

/// Eventos de passo: quadro em que cada pé toca o chão.
fn steps(f: &[ClipFrame]) -> Vec<ClipEvent> {
    let n = f.len();
    let mut v = vec![];
    for i in 0..n {
        for (s, name) in [(0, "contato_e"), (1, "contato_d")] {
            if f[i].contact[s] && !f[(i + n - 1) % n].contact[s] {
                v.push(ClipEvent { frame: i, name: name.into() });
            }
        }
    }
    v
}
