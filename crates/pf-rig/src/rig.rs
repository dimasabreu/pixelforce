//! Esquema do `rig.json` e o chute automático de esqueleto.

use pf_core::{Palette, Ramp, Res, Rgba, Sprite};
use pf_motion::Bone;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Juntas esperadas em `Rig::joints`, em pixels do sprite nativo (y para baixo).
/// `_l` é o lado ESQUERDO do personagem: fica à DIREITA de quem olha.
pub const JOINTS: [&str; 21] = [
    "hips", "spine", "chest", "neck", "head_top", "shoulder_l", "elbow_l", "wrist_l", "hand_l", "shoulder_r", "elbow_r", "wrist_r", "hand_r",
    "hip_l", "knee_l", "ankle_l", "toe_l", "hip_r", "knee_r", "ankle_r", "toe_r",
];

fn one() -> f32 {
    1.0
}
fn round_default() -> f32 {
    6.0
}
fn soft_default() -> f32 {
    1.3
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Part {
    pub name: String,
    /// Ossos (nomes de `Bone`) e/ou correntes que movem a parte.
    pub bones: Vec<String>,
    /// Contorno da parte na imagem. Um pixel pertence à parte de maior `z` que o contém.
    /// Vazio = pega os pixels sem dono mais próximos dos seus ossos.
    #[serde(default)]
    pub poly: Vec<[f32; 2]>,
    /// Trechos exatos de pixels, [y, x inicial, x final], além do polígono. Serve para formas que um
    /// polígono não descreve bem, como uma mecha de cabelo.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub runs: Vec<[i32; 3]>,
    /// Só estes índices de cor pertencem à parte dentro do polígono (vazio = todos).
    #[serde(default)]
    pub colors: Vec<u8>,
    /// Prioridade na disputa por pixels, quando diferente da ordem de desenho `z`.
    #[serde(default)]
    pub own: Option<f32>,
    /// Área que a parte ocupa de fato, inclusive o que está coberto por outra (será preenchida).
    #[serde(default)]
    pub fill: Vec<[f32; 2]>,
    /// Ordem: maior fica à frente. 1 unidade = 4 px de profundidade.
    #[serde(default)]
    pub z: f32,
    /// Raio do volume, em pixels (tronco ~10, braço ~4, tecido ~3).
    #[serde(default = "round_default")]
    pub round: f32,
    /// Suavidade da dobra entre ossos, em pixels (corpo ~1.3, tecido ~4).
    #[serde(default = "soft_default")]
    pub soft: f32,
    /// Rampas preferidas ao mudar a luz desta parte.
    #[serde(default)]
    pub ramps: Vec<String>,
    /// "body" (padrão), "cloth", "weapon", "shadow" (fica no chão), "flame", "orb" (efeitos vivos), "none" (descarta).
    #[serde(default)]
    pub kind: String,
}

/// Corrente de molas: capa, barra do manto, ponta do chapéu, cabelo.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Chain {
    pub name: String,
    /// Osso que carrega a corrente.
    pub parent: String,
    /// Do ponto preso até a ponta solta, em pixels do sprite.
    pub points: Vec<[f32; 2]>,
    /// 0 = solto, 1 = rígido.
    #[serde(default)]
    pub stiffness: f32,
    #[serde(default)]
    pub damping: f32,
    /// Quanto o vento do deslocamento empurra (1 = normal).
    #[serde(default = "one")]
    pub drag: f32,
    /// Osso que empurra a corrente (joelho no manto) e com que força 0..1.
    #[serde(default)]
    pub follow: Option<(String, f32)>,
    /// Até quantos graus cada trecho se afasta do repouso (vazio = livre).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<f32>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Rig {
    pub name: String,
    pub joints: BTreeMap<String, [f32; 2]>,
    #[serde(default)]
    pub parts: Vec<Part>,
    #[serde(default)]
    pub chains: Vec<Chain>,
    /// Rampas desenhadas para este personagem (substituem as automáticas).
    #[serde(default)]
    pub ramps: Vec<Ramp>,
    /// 0..1: quanto cada braço mantém a pose da imagem ao andar (1 = segura algo parado).
    #[serde(default)]
    pub hold_l: f32,
    #[serde(default)]
    pub hold_r: f32,
    /// 0..1: quanto os braços descem ao lado do corpo parado e flutuando. A imagem em pose de A ou
    /// de T pede 1; quem já está numa postura natural, 0 (padrão).
    #[serde(default)]
    pub relax: f32,
    /// Amplitude do movimento das pernas (manto longo pede menos).
    #[serde(default = "one")]
    pub legs: f32,
    /// Arma que o personagem usa por padrão: "sword", "staff", "bow", "none"...
    #[serde(default)]
    pub weapon: Option<String>,
    /// Para que lado a imagem olha: 1 = direita da tela (padrão), -1 = esquerda.
    #[serde(default = "one")]
    pub facing: f32,
    /// Mão que lança magia: "r" (padrão) ou "l".
    #[serde(default)]
    pub cast_hand: String,
    /// Rampa do rastro dos golpes ("aco", "arcano", "fogo"...). Vazio = a da arma.
    #[serde(default)]
    pub trail: String,
    /// Luz já pintada na imagem: [azimute, elevação]. É a referência: pedir luz de outro ângulo muda
    /// o tom pela diferença entre as duas. None = de frente.
    #[serde(default)]
    pub light: Option<[f32; 2]>,
    /// Linha do chão (y). None = ponto mais baixo dos pés.
    #[serde(default)]
    pub ground: Option<f32>,
}

impl Rig {
    pub fn load(path: &std::path::Path) -> Res<Rig> {
        let r: Rig = serde_json::from_value(pf_core::io::read_json(path)?).map_err(|e| format!("{}: {e}", path.display()))?;
        r.validate().map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(r)
    }

    pub fn save(&self, path: &std::path::Path) -> Res<()> {
        pf_core::io::write_json(path, &serde_json::to_value(self).map_err(|e| e.to_string())?)
    }

    pub fn validate(&self) -> Res<()> {
        for j in JOINTS {
            let p = self.joints.get(j).ok_or_else(|| format!("falta a junta '{j}'"))?;
            if !p.iter().all(|v| v.is_finite()) {
                return Err(format!("junta '{j}' com valor invalido"));
            }
        }
        for c in &self.chains {
            if c.points.len() < 2 {
                return Err(format!("corrente '{}' precisa de 2 pontos ou mais", c.name));
            }
            Bone::parse(&c.parent).ok_or_else(|| format!("corrente '{}': osso pai '{}' nao existe", c.name, c.parent))?;
            if let Some((b, _)) = &c.follow {
                Bone::parse(b).ok_or_else(|| format!("corrente '{}': osso '{b}' nao existe", c.name))?;
            }
        }
        for p in &self.parts {
            for b in &p.bones {
                if Bone::parse(b).is_none() && !self.chains.iter().any(|c| &c.name == b) {
                    return Err(format!("parte '{}': '{b}' nao e osso nem corrente", p.name));
                }
            }
            if p.bones.is_empty() && !matches!(p.kind.as_str(), "shadow" | "none") {
                return Err(format!("parte '{}' sem ossos", p.name));
            }
            if (1..3).contains(&p.poly.len()) || (1..3).contains(&p.fill.len()) {
                return Err(format!("parte '{}': poligono precisa de 3 pontos ou mais", p.name));
            }
        }
        Ok(())
    }

    pub fn j(&self, n: &str) -> [f32; 2] {
        self.joints.get(n).copied().unwrap_or([0.0, 0.0])
    }

    /// Segmento (início, fim) do osso na imagem.
    pub fn segment(&self, b: Bone) -> ([f32; 2], [f32; 2]) {
        use Bone::*;
        let g = |a: &str, b: &str| (self.j(a), self.j(b));
        match b {
            Hips => g("hips", "spine"),
            Spine => g("spine", "chest"),
            Chest => g("chest", "neck"),
            Head => g("neck", "head_top"),
            ArmL => g("shoulder_l", "elbow_l"),
            ForearmL => g("elbow_l", "wrist_l"),
            HandL => g("wrist_l", "hand_l"),
            ArmR => g("shoulder_r", "elbow_r"),
            ForearmR => g("elbow_r", "wrist_r"),
            HandR => g("wrist_r", "hand_r"),
            ThighL => g("hip_l", "knee_l"),
            ShinL => g("knee_l", "ankle_l"),
            FootL => g("ankle_l", "toe_l"),
            ThighR => g("hip_r", "knee_r"),
            ShinR => g("knee_r", "ankle_r"),
            FootR => g("ankle_r", "toe_r"),
            // Arma: do punho até a ponta (junta opcional), senão aponta para cima.
            WeaponR => self.weapon_seg("weapon_tip_r", "hand_r"),
            WeaponL => self.weapon_seg("weapon_tip_l", "hand_l"),
        }
    }

    fn weapon_seg(&self, tip: &str, hand: &str) -> ([f32; 2], [f32; 2]) {
        let h = self.j(hand);
        (h, self.joints.get(tip).copied().unwrap_or([h[0], h[1] - 20.0]))
    }

    pub fn leg_len(&self) -> f32 {
        let d = |a: [f32; 2], b: [f32; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
        let l = d(self.j("hip_l"), self.j("knee_l")) + d(self.j("knee_l"), self.j("ankle_l"));
        let r = d(self.j("hip_r"), self.j("knee_r")) + d(self.j("knee_r"), self.j("ankle_r"));
        ((l + r) * 0.5).max(4.0)
    }

    pub fn ground_y(&self) -> f32 {
        self.ground.unwrap_or_else(|| ["ankle_l", "toe_l", "ankle_r", "toe_r"].iter().map(|j| self.j(j)[1]).fold(f32::MIN, f32::max))
    }
}

/// Chute inicial: proporções humanas ajustadas à silhueta. Serve de ponto de partida;
/// quem olha a imagem deve corrigir as juntas e, se preciso, desenhar as partes.
pub fn auto_rig(s: &Sprite, _pal: &Palette) -> Rig {
    let bb = s.bbox().unwrap_or(pf_core::Rect { x0: 0, y0: 0, x1: s.w as i32, y1: s.h as i32 });
    let (top, h) = (bb.y0 as f32, bb.h() as f32);
    let y = |t: f32| top + h * t;
    let row = |yy: f32| -> Vec<(f32, f32)> {
        let yy = yy.round() as i32;
        let (mut out, mut st) = (vec![], None);
        for x in bb.x0..=bb.x1 {
            match (s.opaque(x, yy) && x < bb.x1, st) {
                (true, None) => st = Some(x),
                (false, Some(a)) => {
                    out.push((a as f32, x as f32));
                    st = None;
                }
                _ => {}
            }
        }
        out
    };
    // Eixo do corpo: mediana dos centros entre o pescoço e o quadril.
    let mut mids: Vec<f32> = (12..52)
        .filter_map(|k| {
            let r = row(y(k as f32 / 100.0));
            r.iter().max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0))).map(|r| (r.0 + r.1) * 0.5)
        })
        .collect();
    mids.sort_by(f32::total_cmp);
    let cx = mids.get(mids.len() / 2).copied().unwrap_or((bb.x0 + bb.x1) as f32 * 0.5);
    let span = |t: f32| {
        let r = row(y(t));
        let r = r.iter().find(|r| r.0 <= cx && r.1 >= cx).copied().or_else(|| r.first().copied()).unwrap_or((cx - h * 0.1, cx + h * 0.1));
        (cx - r.0).max(r.1 - cx).min(h * 0.22)
    };
    let sh = (span(0.24) * 0.72).clamp(h * 0.07, h * 0.15);
    let ends = |t: f32| {
        let r = row(y(t));
        (r.first().map_or(cx - sh * 1.6, |r| r.0), r.last().map_or(cx + sh * 1.6, |r| r.1))
    };
    let (wl, wr) = (ends(0.50), ends(0.38));
    let (f0, f1) = ends(0.965);
    let hipw = h * 0.055;
    let foot = ((f1 - f0) * 0.30).clamp(h * 0.04, h * 0.12);
    let mut j = BTreeMap::new();
    let mut put = |n: &str, x: f32, yy: f32| {
        j.insert(n.to_string(), [(x * 10.0).round() / 10.0, (yy * 10.0).round() / 10.0]);
    };
    put("hips", cx, y(0.50));
    put("spine", cx, y(0.43));
    put("chest", cx, y(0.32));
    put("neck", cx, y(0.185));
    put("head_top", cx, y(0.01));
    for (sfx, sg) in [("l", 1.0f32), ("r", -1.0)] {
        let (ex, wx) = if sg > 0.0 { (wr.1 - 1.0 - h * 0.025, wl.1 - h * 0.03) } else { (wr.0 + h * 0.025, wl.0 + h * 0.03) };
        let lim = |x: f32| if sg > 0.0 { x.clamp(cx + sh, cx + h * 0.32) } else { x.clamp(cx - h * 0.32, cx - sh) };
        put(&format!("shoulder_{sfx}"), cx + sg * sh, y(0.225));
        put(&format!("elbow_{sfx}"), lim(ex), y(0.37));
        put(&format!("wrist_{sfx}"), lim(wx), y(0.49));
        put(&format!("hand_{sfx}"), lim(wx), y(0.54));
        put(&format!("hip_{sfx}"), cx + sg * hipw, y(0.52));
        put(&format!("knee_{sfx}"), cx + sg * (hipw + foot) * 0.55, y(0.74));
        put(&format!("ankle_{sfx}"), if sg > 0.0 { f1 - foot * 0.8 } else { f0 + foot * 0.8 }, y(0.945));
        put(&format!("toe_{sfx}"), if sg > 0.0 { f1 - foot * 0.3 } else { f0 + foot * 0.3 }, y(0.99));
    }
    let part = |n: &str, b: &[&str], z: f32, round: f32| Part { name: n.into(), bones: b.iter().map(|s| s.to_string()).collect(), z, round, soft: 1.3, kind: "body".into(), ..Default::default() };
    Rig {
        name: "auto".into(),
        joints: j,
        parts: vec![
            part("perna_d", &["thigh_r", "shin_r", "foot_r"], 0.0, h * 0.04),
            part("perna_e", &["thigh_l", "shin_l", "foot_l"], 0.0, h * 0.04),
            part("tronco", &["hips", "spine", "chest"], 1.0, h * 0.08),
            part("cabeca", &["head"], 2.0, h * 0.07),
            part("braco_d", &["arm_r", "forearm_r", "hand_r"], 2.5, h * 0.035),
            part("braco_e", &["arm_l", "forearm_l", "hand_l"], 2.5, h * 0.035),
        ],
        legs: 1.0,
        facing: 1.0,
        // Só existe arma se alguém disser: cada ataque já escolhe a sua.
        weapon: Some("none".into()),
        // A mão do lado para onde o personagem olha: a outra cruzaria a barriga ao lançar magia.
        cast_hand: "l".into(),
        ..Default::default()
    }
}

/// Braços abertos e simétricos, como nos modelos 3D: é pose de A ou de T, não postura.
fn pose_de_modelo(j: &BTreeMap<String, [f32; 2]>) -> bool {
    let abre = |s: &str| {
        let (o, p) = (j[&format!("shoulder_{s}")], j[&format!("wrist_{s}")]);
        ((p[0] - o[0]) * if s == "l" { 1.0 } else { -1.0 }).atan2(p[1] - o[1]).to_degrees()
    };
    let (l, r) = (abre("l"), abre("r"));
    l.min(r) > 17.0 && l.max(r) < 110.0 && (l - r).abs() < 16.0
}

/// Articulação vista na imagem: (nome do ponto, x, y em pixels do sprite, confiança 0..1).
/// Nomes: nariz, orelha_esq, ombro_esq, cotovelo_esq, pulso_esq, quadril_esq, joelho_esq,
/// tornozelo_esq e os pares `_dir`.
pub type PontoPose = (String, f32, f32, f32);

/// Rig feito das articulações que a rede de pose achou, com larguras medidas na silhueta.
/// Muito mais fiel que `auto_rig`; ainda assim, confira com `rig --conferir`.
pub fn rig_da_pose(s: &Sprite, pal: &Palette, pts: &[PontoPose]) -> Rig {
    let base = auto_rig(s, pal);
    let get = |n: &str| pts.iter().find(|p| p.0 == n).map(|p| [p.1, p.2]);
    let todos = ["nariz", "ombro_esq", "ombro_dir", "cotovelo_esq", "cotovelo_dir", "pulso_esq", "pulso_dir", "quadril_esq", "quadril_dir", "joelho_esq", "joelho_dir", "tornozelo_esq", "tornozelo_dir"];
    if todos.iter().any(|n| get(n).is_none()) {
        return base;
    }
    let bb = s.bbox().unwrap_or(pf_core::Rect { x0: 0, y0: 0, x1: s.w as i32, y1: s.h as i32 });
    let g = |n: &str| get(n).unwrap();
    let mid = |a: [f32; 2], b: [f32; 2], t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    // `_l` do rig fica à direita de quem olha; de costas a rede inverte os lados.
    let (e, d) = if g("ombro_esq")[0] + g("quadril_esq")[0] >= g("ombro_dir")[0] + g("quadril_dir")[0] - 0.06 * bb.h() as f32 { ("esq", "dir") } else { ("dir", "esq") };
    let h = ((g("tornozelo_esq")[1] + g("tornozelo_dir")[1]) * 0.5 - g("nariz")[1]).abs().max(8.0) * 1.15;
    let ombros = mid(g("ombro_esq"), g("ombro_dir"), 0.5);
    let quadris = mid(g("quadril_esq"), g("quadril_dir"), 0.5);
    let nariz = g("nariz");
    let pescoco = [ombros[0] * 0.7 + nariz[0] * 0.3, ombros[1] - 0.035 * h];
    // Topo da cabeça: primeiro pixel da silhueta na coluna do rosto.
    let topo = (bb.y0..=(nariz[1] as i32).max(bb.y0)).find(|&y| (-2..=2).any(|k| s.opaque(nariz[0] as i32 + k, y))).unwrap_or(bb.y0) as f32;
    let mut j = BTreeMap::new();
    let mut put = |n: String, p: [f32; 2]| { j.insert(n, [(p[0] * 10.0).round() / 10.0, (p[1] * 10.0).round() / 10.0]); };
    put("hips".into(), quadris);
    put("spine".into(), mid(quadris, pescoco, 0.26));
    put("chest".into(), mid(quadris, pescoco, 0.58));
    put("neck".into(), pescoco);
    put("head_top".into(), [nariz[0], topo.max(nariz[1] - 0.24 * h).min(pescoco[1] - 0.06 * h)]);
    let chao = (0..s.h as i32).rev().find(|&y| (0..s.w as i32).any(|x| s.opaque(x, y))).unwrap_or(s.h as i32 - 1) as f32;
    for (sfx, lado, sg) in [("l", e, 1.0f32), ("r", d, -1.0)] {
        let p = |n: &str| g(&format!("{n}_{lado}"));
        let (om, co, pu) = (p("ombro"), p("cotovelo"), p("pulso"));
        let mut dir = [pu[0] - co[0], pu[1] - co[1]];
        let l = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(0.5);
        dir = [dir[0] / l, dir[1] / l];
        put(format!("shoulder_{sfx}"), om);
        put(format!("elbow_{sfx}"), co);
        put(format!("wrist_{sfx}"), pu);
        put(format!("hand_{sfx}"), [pu[0] + dir[0] * 0.055 * h, pu[1] + dir[1] * 0.055 * h]);
        put(format!("hip_{sfx}"), [p("quadril")[0], p("quadril")[1] + 0.01 * h]);
        put(format!("knee_{sfx}"), p("joelho"));
        let t = p("tornozelo");
        put(format!("ankle_{sfx}"), [t[0], t[1].min(chao - 0.02 * h)]);
        put(format!("toe_{sfx}"), [t[0] + sg * 0.03 * h, (t[1] + 0.055 * h).min(chao)]);
    }
    // Meia largura da silhueta, perpendicular ao osso, no ponto t; limitada para não invadir o vizinho.
    let largura = |a: [f32; 2], b: [f32; 2], t: f32, lim: f32| -> f32 {
        let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt().max(0.5);
        let n = [-(b[1] - a[1]) / l, (b[0] - a[0]) / l];
        let c = mid(a, b, t);
        let anda = |sg: f32| { let mut k = 0.0; while k < lim && s.opaque((c[0] + n[0] * sg * k) as i32, (c[1] + n[1] * sg * k) as i32) { k += 0.5; } k };
        // O lado livre (fundo) dá a medida verdadeira quando o outro encosta no corpo.
        anda(1.0).min(anda(-1.0)).max(lim * 0.35)
    };
    let braco = |lado: &str| {
        let p = |n: &str| g(&format!("{n}_{lado}"));
        (largura(p("ombro"), p("cotovelo"), 0.6, 0.075 * h) + largura(p("cotovelo"), p("pulso"), 0.4, 0.075 * h)) * 0.5
    };
    let perna = |lado: &str| {
        let p = |n: &str| g(&format!("{n}_{lado}"));
        (largura(p("quadril"), p("joelho"), 0.6, 0.09 * h) + largura(p("joelho"), p("tornozelo"), 0.4, 0.09 * h)) * 0.5
    };
    let (be, bd, pe, pd) = (braco(e), braco(d), perna(e), perna(d));
    let tronco = ((g("ombro_esq")[0] - g("ombro_dir")[0]).abs() * 0.5).clamp(0.07 * h, 0.13 * h);
    let r1 = |v: f32| (v * 10.0).round() / 10.0;
    let part = |n: &str, b: &[&str], z: f32, round: f32| Part { name: n.into(), bones: b.iter().map(|s| s.to_string()).collect(), z, round: r1(round), soft: 1.3, kind: "body".into(), ..Default::default() };
    let (xl, xr) = (j["shoulder_l"], j["shoulder_r"]);
    let (hl, hr) = (j["hip_l"], j["hip_r"]);
    // O que o braço esconde no tronco e o tronco esconde nas coxas é completado.
    let mut tr = part("tronco", &["hips", "spine", "chest"], 1.0, tronco);
    tr.fill = vec![[xr[0], pescoco[1]], [xl[0], pescoco[1]], [hl[0] + 0.025 * h, hl[1] + 0.03 * h], [hr[0] - 0.025 * h, hr[1] + 0.03 * h]];
    let coxa = |n: &str, r: f32| { let (a, b) = (j[&format!("hip_{n}")], j[&format!("knee_{n}")]); vec![[a[0] - r, a[1]], [a[0] + r, a[1]], [b[0] + r * 0.9, b[1]], [b[0] - r * 0.9, b[1]]] };
    let mut le = part("perna_e", &["thigh_l", "shin_l", "foot_l"], 0.0, pe);
    le.fill = coxa("l", pe);
    let mut ld = part("perna_d", &["thigh_r", "shin_r", "foot_r"], 0.0, pd);
    ld.fill = coxa("r", pd);
    let mut ca = part("cabeca", &["head"], 2.0, 0.075 * h);
    let (y1, y2) = (pescoco[1] + 0.005 * h, bb.y0 as f32 - 2.0);
    ca.poly = vec![[nariz[0] - 0.21 * h, y2], [nariz[0] + 0.21 * h, y2], [nariz[0] + 0.17 * h, y1 - 0.09 * h], [pescoco[0] + 0.075 * h, y1], [pescoco[0] - 0.075 * h, y1], [nariz[0] - 0.17 * h, y1 - 0.09 * h]];
    let cabelo = cabelo_solto(s, &ca.poly, nariz, h, quadris[1]);
    // Braço erguido passa ao lado da cabeça: daquele lado, nada fora do contorno é dela.
    let erguido = [e, d].map(|l| ["cotovelo", "pulso"].iter().any(|n| g(&format!("{n}_{l}"))[1] < pescoco[1]));
    ca.runs = adornos(s, &ca.poly, &cabelo, pescoco, erguido);
    let mut parts = vec![ld, le, tr, ca, part("braco_d", &["arm_r", "forearm_r", "hand_r"], 2.5, bd), part("braco_e", &["arm_l", "forearm_l", "hand_l"], 2.5, be)];
    // Cada lado do cabelo é uma mecha. A maior, se for comprida, balança presa à cabeça, e a cabeça
    // ganha cabelo por trás dela para não abrir fresta; a outra fica firme.
    let mut chains = base.chains.clone();
    let lado = |direita: bool| -> Vec<[i32; 3]> { cabelo.iter().copied().filter(|r| ((r[1] + r[2]) as f32 * 0.5 >= nariz[0]) == direita).collect() };
    let area = |l: &[[i32; 3]]| l.iter().map(|r| r[2] - r[1] + 1).sum::<i32>();
    let mut lados = [("cabelo_e", lado(true), 1.0f32), ("cabelo_d", lado(false), -1.0)];
    lados.sort_by_key(|l| -area(&l.1));
    for (k, (nome, runs, sg)) in lados.into_iter().enumerate().filter(|(_, l)| !l.1.is_empty()) {
        let c = if k == 0 { mecha(&runs, nome, 0.08 * h) } else { None };
        let osso = if c.is_some() { nome } else { "head" };
        if c.is_some() {
            parts[3].fill = atras_da_mecha(&runs, sg);
        }
        chains.extend(c);
        parts.push(Part { runs, own: Some(9.0), ..part(nome, &[osso], 2.2, 0.03 * h) });
    }
    Rig {
        name: "pose".into(),
        relax: if pose_de_modelo(&j) { 1.0 } else { 0.0 },
        joints: j,
        parts,
        chains,
        facing: if nariz[0] - ombros[0] < -0.035 * h { -1.0 } else { 1.0 },
        ..base
    }
}

/// Orelha comprida, chifre, aba de chapéu: o que passa do contorno da cabeça, encosta nela e fica
/// todo acima dos ombros. O que continua dos ombros para baixo é braço, ombreira ou arma em pé.
/// `erguido`: o braço da direita e o da esquerda da tela estão acima do pescoço.
fn adornos(s: &Sprite, cabeca: &[[f32; 2]], cabelo: &[[i32; 3]], pescoco: [f32; 2], erguido: [bool; 2]) -> Vec<[i32; 3]> {
    let dentro = |x: i32, y: i32| crate::relief::inside(cabeca, x as f32 + 0.5, y as f32 + 0.5);
    let livre = |x: i32, y: i32| s.opaque(x, y) && !dentro(x, y) && !cabelo.iter().any(|r| r[0] == y && r[1] <= x && x <= r[2]);
    let fim = pescoco[1] as i32;
    let mut visto = vec![false; s.px.len()];
    let mut l = vec![];
    for i in 0..s.w * (fim.clamp(0, s.h as i32) as usize) {
        if visto[i] || !livre((i % s.w) as i32, (i / s.w) as i32) {
            continue;
        }
        visto[i] = true;
        let (mut g, mut k) = (vec![((i % s.w) as i32, (i / s.w) as i32)], 0);
        let (mut toca, mut desce) = (false, false);
        while k < g.len() {
            for (dx, dy) in pf_core::N8 {
                let (x, y) = (g[k].0 + dx, g[k].1 + dy);
                if !s.opaque(x, y) {
                    continue;
                }
                toca |= dentro(x, y);
                if livre(x, y) {
                    if y >= fim {
                        desce = true;
                    } else if !std::mem::replace(&mut visto[y as usize * s.w + x as usize], true) {
                        g.push((x, y));
                    }
                }
            }
            k += 1;
        }
        let meio = g.iter().map(|q| q.0 as f32 + 0.5).sum::<f32>() / g.len() as f32;
        if toca && !desce && !erguido[usize::from(meio < pescoco[0])] {
            l.extend(g);
        }
    }
    l.sort_by_key(|&(x, y)| (y, x));
    trechos(l)
}

/// Pixels em ordem de linha e coluna viram trechos `[y, x inicial, x final]`.
fn trechos(l: impl IntoIterator<Item = (i32, i32)>) -> Vec<[i32; 3]> {
    let mut o: Vec<[i32; 3]> = vec![];
    for (x, y) in l {
        match o.last_mut() {
            Some(r) if r[0] == y && r[2] == x - 1 => r[2] = x,
            _ => o.push([y, x, x]),
        }
    }
    o
}

/// Metade de dentro da mecha (a que encosta na cabeça), sem a ponta. `sg`: +1 = lado direito da tela.
fn atras_da_mecha(runs: &[[i32; 3]], sg: f32) -> Vec<[f32; 2]> {
    let mut linhas: BTreeMap<i32, (i32, i32)> = BTreeMap::new();
    for r in runs {
        let l = linhas.entry(r[0]).or_insert((r[1], r[2]));
        *l = (l.0.min(r[1]), l.1.max(r[2]));
    }
    let n = linhas.len() * 5 / 6;
    let (mut dentro, mut meio) = (vec![], vec![]);
    for (&y, &(a, b)) in linhas.iter().take(n.max(2)) {
        let (a, b) = (a as f32, b as f32 + 1.0);
        let (i, o) = if sg > 0.0 { (a, b) } else { (b, a) };
        dentro.push([i - sg * 1.5, y as f32 + 0.5]);
        meio.push([i + (o - i) * 0.6, y as f32 + 0.5]);
    }
    meio.reverse();
    dentro.extend(meio);
    dentro
}

/// Corrente pelo meio da mecha, da raiz à ponta. Vazio quando ela é curta demais para balançar.
fn mecha(runs: &[[i32; 3]], nome: &str, minimo: f32) -> Option<Chain> {
    let (y0, y1) = (runs.iter().map(|r| r[0]).min()? as f32, runs.iter().map(|r| r[0]).max()? as f32);
    if y1 - y0 < minimo.max(5.0) {
        return None;
    }
    let ponto = |t: f32| {
        let y = y0 + (y1 - y0) * t;
        let perto = runs.iter().filter(|r| (r[0] as f32 - y).abs() <= ((y1 - y0) * 0.12).max(1.0));
        let (s, n) = perto.fold((0.0, 0.0), |(s, n), r| { let l = (r[2] - r[1] + 1) as f32; (s + (r[1] + r[2] + 1) as f32 * 0.5 * l, n + l) });
        [((if n > 0.0 { s / n } else { runs[0][1] as f32 }) * 10.0).round() / 10.0, y.round()]
    };
    Some(Chain { name: nome.into(), parent: "head".into(), points: [0.0, 0.35, 0.7, 1.0].map(ponto).to_vec(), stiffness: 0.65, damping: 0.5, drag: 0.5, follow: None, limit: Some(14.0) })
}

/// Cabelo (ou véu) que desce para fora do contorno da cabeça: cor que mora no alto da cabeça, quase
/// não aparece no resto do corpo e continua, sem interrupção, para baixo. Devolve os trechos de pixels,
/// com o contorno que os cerca.
fn cabelo_solto(s: &Sprite, cabeca: &[[f32; 2]], nariz: [f32; 2], h: f32, limite: f32) -> Vec<[i32; 3]> {
    let pos = |i: usize| ((i % s.w) as f32 + 0.5, (i / s.w) as f32 + 0.5);
    let dentro: Vec<bool> = (0..s.px.len()).map(|i| { let p = pos(i); crate::relief::inside(cabeca, p.0, p.1) }).collect();
    let (mut alto, mut rosto, mut total, mut na_cabeca) = ([0usize; 256], [0usize; 256], [0usize; 256], [0usize; 256]);
    for (i, &q) in s.px.iter().enumerate().filter(|(_, &q)| q != 0) {
        let p = pos(i);
        total[q as usize] += 1;
        if dentro[i] {
            na_cabeca[q as usize] += 1;
            if p.1 < nariz[1] - 0.06 * h {
                alto[q as usize] += 1;
            }
            if (p.0 - nariz[0]).hypot(p.1 - nariz[1] - 0.02 * h) < 0.035 * h {
                rosto[q as usize] += 1;
            }
        }
    }
    let (sa, sr) = (alto.iter().sum::<usize>().max(1), rosto.iter().sum::<usize>().max(1));
    let cores: Vec<u8> = (1..=255u8).filter(|&q| { let k = q as usize; alto[k] * 25 >= sa && rosto[k] * 10 < sr && na_cabeca[k] * 100 >= total[k] * 45 }).collect();
    if cores.is_empty() {
        return vec![];
    }
    // Enchente a partir da cabeça, só por essas cores.
    let mut visto: Vec<bool> = (0..s.px.len()).map(|i| dentro[i] && cores.contains(&s.px[i])).collect();
    let mut fila: Vec<usize> = (0..s.px.len()).filter(|&i| visto[i]).collect();
    let mut fora = vec![];
    while let Some(i) = fila.pop() {
        for (dx, dy) in pf_core::N8 {
            let (x, y) = ((i % s.w) as i32 + dx, (i / s.w) as i32 + dy);
            if !s.opaque(x, y) || y as f32 > limite {
                continue;
            }
            let j = y as usize * s.w + x as usize;
            if !visto[j] && cores.contains(&s.px[j]) {
                visto[j] = true;
                fila.push(j);
                fora.push(j);
            }
        }
    }
    if (fora.len() as f32) < 0.0009 * h * h {
        return vec![];
    }
    // O contorno da mecha é de outra cor: entra o pixel de borda que encosta nela.
    let mut meu = vec![false; s.px.len()];
    for &i in &fora {
        meu[i] = true;
        for (dx, dy) in pf_core::N8 {
            let (x, y) = ((i % s.w) as i32 + dx, (i / s.w) as i32 + dy);
            if s.opaque(x, y) && pf_core::N4.iter().any(|&(a, b)| !s.opaque(x + a, y + b)) {
                let j = y as usize * s.w + x as usize;
                meu[j] |= !dentro[j];
            }
        }
    }
    trechos((0..meu.len()).filter(|&i| meu[i]).map(|i| ((i % s.w) as i32, (i / s.w) as i32)))
}

/// Imagem de conferência: sprite ampliado, partes tingidas, ossos e régua em pixels nativos.
pub fn overlay(s: &Sprite, pal: &Palette, rig: &Rig, k: usize) -> Rgba {
    let k = k.max(4);
    let m = 14; // margem da régua
    let (w, h) = (s.w * k + m, s.h * k + m);
    let mut im = Rgba::new(w, h);
    let owner = crate::relief::ownership(s, rig);
    let tint = [[230, 80, 80], [80, 200, 90], [90, 130, 255], [235, 200, 60], [200, 90, 230], [70, 210, 215], [240, 140, 50], [160, 160, 170], [250, 120, 170], [130, 220, 160], [150, 110, 250], [210, 230, 90]];
    for y in 0..h {
        for x in 0..w {
            let mut c = [30, 30, 34];
            if x >= m && y >= m {
                let (sx, sy) = ((x - m) / k, (y - m) / k);
                let i = sy * s.w + sx;
                if s.px[i] != 0 {
                    c = pal.rgb(s.px[i]);
                    if let Some(p) = owner[i] {
                        let t: [i32; 3] = tint[p % tint.len()];
                        // Tinge só a moldura de cada célula, para a cor real continuar visível.
                        if (x - m) % k == 0 || (y - m) % k == 0 {
                            for q in 0..3 {
                                c[q] = ((c[q] as i32 + t[q] * 2) / 3) as u8;
                            }
                        }
                    }
                }
                if (sx % 10 == 0 && (x - m) % k == 0) || (sy % 10 == 0 && (y - m) % k == 0) {
                    for v in &mut c {
                        *v = (*v as i32 + 26).min(255) as u8;
                    }
                }
            } else {
                let v = if x < m { (y as i32 - m as i32) / k as i32 } else { (x as i32 - m as i32) / k as i32 };
                let on = if x < m { y >= m && (y - m) % k < k / 2 } else { (x - m) % k < k / 2 };
                if on && v >= 0 && v % 10 == 0 {
                    c = if v % 50 == 0 { [255, 210, 90] } else { [170, 170, 180] };
                }
            }
            im.px[y * w + x] = [c[0], c[1], c[2], 255];
        }
    }
    let mut dot = |x: f32, y: f32, r: i32, c: [u8; 3]| {
        let (cx, cy) = ((x * k as f32) as i32 + m as i32, (y * k as f32) as i32 + m as i32);
        for dy in -r..=r {
            for dx in -r..=r {
                let (a, b) = (cx + dx, cy + dy);
                if dx * dx + dy * dy <= r * r && a >= 0 && b >= 0 && a < w as i32 && b < h as i32 {
                    im.px[b as usize * w + a as usize] = [c[0], c[1], c[2], 255];
                }
            }
        }
    };
    let mut line = |a: [f32; 2], b: [f32; 2], c: [u8; 3]| {
        let n = (((a[0] - b[0]).abs() + (a[1] - b[1]).abs()) * k as f32) as i32 + 1;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            dot(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, 1, c);
        }
        dot(a[0], a[1], 3, [255, 255, 255]);
        dot(b[0], b[1], 2, c);
    };
    for b in Bone::ALL {
        if matches!(b, Bone::WeaponL | Bone::WeaponR) && !rig.joints.contains_key(if b == Bone::WeaponL { "weapon_tip_l" } else { "weapon_tip_r" }) {
            continue;
        }
        let (p, q) = rig.segment(b);
        let c = if b.name().ends_with("_l") { [80, 255, 120] } else if b.name().ends_with("_r") { [255, 90, 90] } else { [90, 190, 255] };
        line(p, q, c);
    }
    for c in &rig.chains {
        for q in c.points.windows(2) {
            line(q[0], q[1], [255, 220, 60]);
        }
    }
    im
}
