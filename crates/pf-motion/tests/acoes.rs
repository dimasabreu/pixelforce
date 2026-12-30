//! Confere cada ação com os arquivos de mocap reais.
use pf_motion::body::{joints, to_local, Joints, ARM, LEG};
use pf_motion::clips::hinge;
use pf_motion::cycle::pose_dist;
use pf_motion::{Bone, Clip, ClipFrame, ClipOpt, Library, Quat, Vec3};
use std::path::PathBuf;
use std::sync::OnceLock;

fn lib() -> &'static Library {
    static L: OnceLock<Library> = OnceLock::new();
    L.get_or_init(|| Library::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets")).expect("mocap"))
}

fn get(a: &str) -> Clip {
    lib().get(a, &ClipOpt::default()).unwrap_or_else(|e| panic!("{a}: {e}"))
}

fn body(f: &ClipFrame) -> Joints {
    joints(&f.rot, f.root)
}

fn sane(c: &Clip, what: &str) {
    for (i, f) in c.frames.iter().enumerate() {
        assert!(f.ms >= 20, "{what} quadro {i}: {} ms", f.ms);
        assert!(f.root.is_finite() && f.root.length() < 2.0, "{what} quadro {i}: raiz {}", f.root);
        for b in Bone::ALL {
            let q = f.rot[b as usize];
            assert!(q.is_finite() && (q.length() - 1.0).abs() < 1e-3, "{what} quadro {i}: {} = {q}", b.name());
        }
    }
    for e in &c.events {
        assert!(e.frame < c.frames.len(), "{what}: evento {} fora", e.name);
    }
}

#[test]
fn todas_as_acoes_carregam() {
    let must = [
        "idle", "walk", "run", "jump", "dodge", "dodge_forward", "dodge_left", "dodge_right", "roll", "float", "fly", "attack_sword", "attack_sword_2", "attack_stab",
        "attack_greatsword", "attack_spin", "attack_dagger", "attack_spear", "attack_bow", "attack_crossbow", "attack_pistol", "attack_staff", "attack_axe", "attack_unarmed", "attack_kick", "cast", "cast_raise",
        "cast_long", "cast_summon", "block", "hurt", "death", "throw", "taunt",
    ];
    let names: Vec<&str> = lib().actions().iter().map(|a| a.0).collect();
    for m in must {
        assert!(names.contains(&m), "falta {m}");
    }
    for (a, d) in lib().actions() {
        let c = get(a);
        sane(&c, a);
        assert_eq!(c.name, a);
        assert!(!d.is_empty() && !c.source.is_empty());
        let ms: u32 = c.frames.iter().map(|f| f.ms).sum();
        assert!((350..=1000).contains(&ms), "{a}: {ms} ms");
        let ev = |n: &str| c.events.iter().any(|e| e.name == n);
        if a.starts_with("attack") && !["attack_bow", "attack_crossbow", "attack_pistol"].contains(&a) {
            assert!(ev("golpe"), "{a} sem golpe");
            assert!((450..=850).contains(&ms) && (7..=11).contains(&c.frames.len()), "{a}: {ms} ms, {} quadros", c.frames.len());
            // Tempo de jogo: a preparação é o quadro mais longo antes do golpe, e o golpe é rápido.
            let h = c.events.iter().find(|e| e.name == "golpe").unwrap().frame;
            let hold = c.frames[..h].iter().map(|f| f.ms).max().unwrap();
            assert!(hold >= 110 && c.frames[h - 1].ms <= 60, "{a}: preparo {hold}, golpe {}", c.frames[h - 1].ms);
        }
        if a.starts_with("cast") || ["attack_bow", "attack_crossbow", "attack_pistol", "throw"].contains(&a) {
            assert!(ev("projetil"), "{a} sem projetil");
        }
        if a.starts_with("dodge") || a == "roll" {
            assert!(ev("invulneravel_ini") && ev("invulneravel_fim"), "{a} sem invulnerabilidade");
        }
    }
    assert!(lib().get("nao_existe", &ClipOpt::default()).is_err());
}

#[test]
fn respeita_quadros_e_exagero() {
    for (a, _) in lib().actions() {
        let base: u32 = get(a).frames.iter().map(|f| f.ms).sum();
        for n in [2, 4, 6, 12, 16] {
            for ex in [1.0, 1.5, 2.0] {
                let c = lib().get(a, &ClipOpt { frames: Some(n), exaggerate: ex }).unwrap();
                sane(&c, a);
                assert_eq!(c.frames.len(), n, "{a}");
                let ms: u32 = c.frames.iter().map(|f| f.ms).sum();
                assert!((ms as f32 / base as f32 - 1.0).abs() < 0.15, "{a} com {n} quadros: {ms} x {base} ms");
            }
        }
        // Cortar quadros nunca some com o quadro do golpe.
        let c = lib().get(a, &ClipOpt { frames: Some(4), exaggerate: 1.2 }).unwrap();
        if a.starts_with("attack") {
            assert!(c.events.iter().any(|e| e.name == "golpe" || e.name == "projetil"), "{a}");
        }
    }
}

#[test]
fn idle_em_pe_de_frente() {
    let c = get("idle");
    for f in &c.frames {
        assert!(f.dir(Bone::ThighL).y < -0.85 && f.dir(Bone::ThighR).y < -0.85, "coxas para baixo");
        assert!(f.dir(Bone::Head).y > 0.9 && f.dir(Bone::Chest).y > 0.9, "cabeça para cima");
        assert!((f.rot[Bone::Head as usize] * Vec3::Z).z > 0.9 && (f.rot[Bone::Hips as usize] * Vec3::Z).z > 0.9, "olha para +Z");
        let j = body(f);
        assert!(j.ankle[0].x > 0.03 && j.ankle[1].x < -0.03 && j.wrist[0].x > 0.1 && j.wrist[1].x < -0.1, "esquerdo em +X");
        assert!(j.sole().iter().all(|y| y.abs() < 0.03), "pés no chão: {:?}", j.sole());
    }
    let y: Vec<f32> = c.frames.iter().map(|f| body(f).crown.y).collect();
    let amp = y.iter().copied().fold(f32::MIN, f32::max) - y.iter().copied().fold(f32::MAX, f32::min);
    assert!((0.03..0.15).contains(&amp), "respiração visível: {amp}");
}

#[test]
fn caminhada_e_corrida() {
    for a in ["walk", "run"] {
        let c = get(a);
        let n = c.frames.len();
        assert!(c.speed > 1.0, "{a}: velocidade {}", c.speed);
        // Contato: o pé que toca está à frente do quadril e do lado certo.
        let f0 = &c.frames[0];
        let j = body(f0);
        assert!(f0.contact[0], "{a}: quadro 0 é o contato esquerdo");
        assert!(j.ankle[0].z - j.hip.z > 0.2 && j.ankle[0].z > j.ankle[1].z + 0.3, "{a}: pé de contato à frente");
        assert!(j.hipj[0].x > 0.0 && j.shoulder[0].x > 0.0 && j.shoulder[1].x < 0.0, "{a}: esquerdo em +X");
        let k = body(&c.frames[n / 2]);
        assert!(c.frames[n / 2].contact[1] && k.ankle[1].z - k.hip.z > 0.2, "{a}: contato direito na metade");
        // Braço oposto à perna.
        assert!(j.wrist[1].z > j.wrist[0].z && k.wrist[0].z > k.wrist[1].z, "{a}: braço oposto");
        // Contatos alternam, um de cada pé.
        let ev: Vec<(&str, usize)> = c.events.iter().map(|e| (e.name.as_str(), e.frame)).collect();
        assert_eq!(ev, vec![("contato_e", 0), ("contato_d", n / 2)], "{a}");
        // Joelho só dobra para trás e cotovelo só para a frente.
        for f in &c.frames {
            let l = to_local(&f.rot);
            for s in 0..2 {
                let (kn, el) = (hinge(LEG[s][1], l[LEG[s][1] as usize]), hinge(ARM[s][1], l[ARM[s][1] as usize]));
                assert!(kn > -0.05, "{a}: joelho invertido {kn}");
                assert!(el > -0.05, "{a}: cotovelo invertido {el}");
            }
            assert!((f.rot[Bone::Head as usize] * Vec3::Z).z > 0.9, "{a}: olha para a frente");
            assert!(body(f).sole().iter().all(|&y| y > -0.02), "{a}: pé dentro do chão");
        }
        // O pé apoiado recua na velocidade anunciada (não desliza).
        let mut v = vec![];
        for i in 0..n {
            let (p, q) = (&c.frames[i], &c.frames[(i + 1) % n]);
            for s in 0..2 {
                if p.contact[s] && q.contact[s] {
                    v.push(-(body(q).ankle[s].z - body(p).ankle[s].z) / (p.ms as f32 / 1000.0));
                }
            }
        }
        let m = v.iter().sum::<f32>() / v.len().max(1) as f32;
        assert!((m / c.speed - 1.0).abs() < 0.3, "{a}: pé a {m}, velocidade {}", c.speed);
    }
    // Só a corrida tem fase aérea.
    let air = |a: &str| get(a).frames.iter().filter(|f| !f.contact[0] && !f.contact[1]).count();
    assert_eq!(air("walk"), 0);
    assert!(air("run") >= 2);
    // E nela o corpo está no alto, não no apoio, qualquer que seja o exagero.
    for ex in [1.0, 1.2, 1.6] {
        let c = lib().get("run", &ClipOpt { frames: None, exaggerate: ex }).unwrap();
        let y = |up: bool| {
            let v: Vec<f32> = c.frames.iter().filter(|f| (f.contact == [false; 2]) == up).map(|f| f.root.y).collect();
            v.iter().sum::<f32>() / v.len() as f32
        };
        assert!(y(true) > y(false) + 0.02, "exagero {ex}: no ar {} x apoiado {}", y(true), y(false));
    }
}

#[test]
fn loops_emendam() {
    for (a, _) in lib().actions() {
        let c = get(a);
        if !c.looped {
            continue;
        }
        let n = c.frames.len();
        let step = |i: usize| {
            let (p, q) = (&c.frames[i], &c.frames[(i + 1) % n]);
            pose_dist(&p.rot, &q.rot) + (p.root - q.root).length()
        };
        let seam = step(n - 1);
        let max = (0..n - 1).map(step).fold(0.0, f32::max);
        assert!(seam <= max * 1.15, "{a}: emenda {seam}, maior passo {max}");
    }
    let looped: Vec<_> = lib().actions().iter().filter(|a| get(a.0).looped).map(|a| a.0).collect();
    assert_eq!(looped, ["idle", "walk", "run", "float", "fly"]);
}

#[test]
fn golpes_descrevem_arco_e_alcancam() {
    for (a, arc) in [("attack_sword", 1.8), ("attack_sword_2", 1.5), ("attack_greatsword", 1.8), ("attack_staff", 1.5), ("attack_axe", 1.5), ("attack_dagger", 1.8), ("attack_spin", 4.0)] {
        let c = get(a);
        let tip: Vec<Vec3> = c.frames.iter().map(|f| body(f).tip[1]).collect();
        let path: f32 = tip.windows(2).map(|w| (w[1] - w[0]).length()).sum();
        assert!(path > arc, "{a}: ponta andou {path}");
        let h = c.events.iter().find(|e| e.name == "golpe").unwrap().frame;
        assert!(tip[h].z > 0.5, "{a}: no golpe a ponta está em {}", tip[h]);
    }
    for (a, s, foot) in [("attack_stab", 1, false), ("attack_unarmed", 1, false), ("attack_kick", 1, true)] {
        let c = get(a);
        let h = c.events.iter().find(|e| e.name == "golpe").unwrap().frame;
        let z = |i: usize| if foot { body(&c.frames[i]).toe[s].z } else { body(&c.frames[i]).hand[s].z };
        let best = (0..c.frames.len()).map(z).fold(f32::MIN, f32::max);
        assert!(z(h) > best - 0.06, "{a}: contato não é o ponto de maior alcance ({} x {best})", z(h));
        assert!(z(h) - z(0) > 0.3, "{a}: alcance {}", z(h) - z(0));
    }
}

#[test]
fn pulo_rolamento_e_queda() {
    let c = get("jump");
    let y: Vec<f32> = c.frames.iter().map(|f| f.root.y).collect();
    let top = y.iter().copied().fold(f32::MIN, f32::max);
    assert!(top > 0.12 && y.iter().copied().fold(f32::MAX, f32::min) < -0.15, "pulo {y:?}");
    let l = c.events.iter().find(|e| e.name == "aterrissa").unwrap().frame;
    let apex = y.iter().position(|&v| v == top).unwrap();
    assert!(l > apex && c.frames[l].contact[0] && !c.frames[apex].contact[0]);

    // O quadril dá uma volta completa para a frente.
    let c = get("roll");
    let mut turn = 0.0;
    for w in c.frames.windows(2) {
        let d: Quat = w[1].rot[0] * w[0].rot[0].inverse();
        let (ax, an) = (if d.w < 0.0 { -d } else { d }).to_axis_angle();
        turn += (ax * an).x;
    }
    assert!((4.5..8.0).contains(&turn), "rolou {turn} rad");
    let low = c.frames.iter().map(|f| f.root.y).fold(f32::MAX, f32::min);
    assert!(low < -0.6, "rolamento rente ao chão: {low}");

    let f = get("death").frames.last().unwrap().clone();
    let j = body(&f);
    assert!(j.crown.y < 0.4 && j.hip.y < 0.4, "deitado: {j:?}");
    assert!((j.crown.x - j.ankle[0].x).abs() > 1.0, "deitado de lado para a câmera");
}

#[test]
fn flutuar_e_voar_ficam_no_ar() {
    for a in ["float", "fly"] {
        for f in &get(a).frames {
            assert!(body(f).sole().iter().all(|&y| y > 0.05) && f.contact == [false; 2], "{a}");
        }
    }
    let f = &get("fly").frames[0];
    assert!(f.dir(Bone::Hips).z > 0.6 && f.dir(Bone::ThighL).z < -0.6 && f.dir(Bone::Head).y > 0.8);
}
