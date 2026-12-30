use glam::{Quat, Vec3};

pub const BONES: usize = 18;

/// `L` é o lado esquerdo do personagem (+X, direita de quem olha).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum Bone {
    Hips = 0,
    Spine = 1,
    Chest = 2,
    Head = 3,
    ArmL = 4,
    ForearmL = 5,
    HandL = 6,
    ArmR = 7,
    ForearmR = 8,
    HandR = 9,
    ThighL = 10,
    ShinL = 11,
    FootL = 12,
    ThighR = 13,
    ShinR = 14,
    FootR = 15,
    WeaponR = 16,
    WeaponL = 17,
}

impl Bone {
    pub const ALL: [Bone; BONES] = [
        Bone::Hips, Bone::Spine, Bone::Chest, Bone::Head, Bone::ArmL, Bone::ForearmL, Bone::HandL, Bone::ArmR, Bone::ForearmR,
        Bone::HandR, Bone::ThighL, Bone::ShinL, Bone::FootL, Bone::ThighR, Bone::ShinR, Bone::FootR, Bone::WeaponR, Bone::WeaponL,
    ];

    /// Direção do osso (pai → filho) na pose canônica.
    pub fn bind_dir(self) -> Vec3 {
        use Bone::*;
        match self {
            Hips | Spine | Chest | Head | WeaponR | WeaponL => Vec3::Y,
            FootL | FootR => Vec3::Z,
            _ => Vec3::NEG_Y,
        }
    }

    pub fn parent(self) -> Option<Bone> {
        use Bone::*;
        Some(match self {
            Hips => return None,
            Spine | ThighL | ThighR => Hips,
            Chest => Spine,
            Head | ArmL | ArmR => Chest,
            ForearmL => ArmL,
            HandL => ForearmL,
            WeaponL => HandL,
            ForearmR => ArmR,
            HandR => ForearmR,
            WeaponR => HandR,
            ShinL => ThighL,
            FootL => ShinL,
            ShinR => ThighR,
            FootR => ShinR,
        })
    }

    pub fn name(self) -> &'static str {
        use Bone::*;
        match self {
            Hips => "hips", Spine => "spine", Chest => "chest", Head => "head",
            ArmL => "arm_l", ForearmL => "forearm_l", HandL => "hand_l",
            ArmR => "arm_r", ForearmR => "forearm_r", HandR => "hand_r",
            ThighL => "thigh_l", ShinL => "shin_l", FootL => "foot_l",
            ThighR => "thigh_r", ShinR => "shin_r", FootR => "foot_r",
            WeaponR => "weapon_r", WeaponL => "weapon_l",
        }
    }

    pub fn parse(s: &str) -> Option<Bone> {
        Bone::ALL.into_iter().find(|b| b.name() == s)
    }
}

#[derive(Clone, Debug)]
pub struct ClipFrame {
    pub ms: u32,
    /// Deslocamento do quadril em relação à postura parada, em comprimentos de perna
    /// (1.0 = altura do quadril). O avanço constante já foi removido (animação no lugar).
    pub root: Vec3,
    /// Rotação global de cada osso em relação à pose canônica.
    pub rot: [Quat; BONES],
    /// Pé [esquerdo, direito] apoiado no chão.
    pub contact: [bool; 2],
    /// Graus que o corpo já girou em volta do eixo vertical para não cair de frente para a câmera. Só a queda
    /// tem: quem desenha outra direção troca este giro pelo que deita o corpo de través na tela dela.
    pub giro: f32,
}

impl Default for ClipFrame {
    fn default() -> Self {
        ClipFrame { ms: 100, root: Vec3::ZERO, rot: [Quat::IDENTITY; BONES], contact: [true; 2], giro: 0.0 }
    }
}

impl ClipFrame {
    /// Direção atual do osso no mundo.
    pub fn dir(&self, b: Bone) -> Vec3 {
        self.rot[b as usize] * b.bind_dir()
    }
}

/// Eventos usam nomes: "contato_e", "contato_d", "golpe", "projetil", "invulneravel_ini",
/// "invulneravel_fim", "aterrissa".
#[derive(Clone, Debug, PartialEq)]
pub struct ClipEvent {
    pub frame: usize,
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct Clip {
    pub name: String,
    pub looped: bool,
    pub frames: Vec<ClipFrame>,
    pub events: Vec<ClipEvent>,
    /// Avanço em comprimentos de perna por segundo (0 se parado).
    pub speed: f32,
    /// Origem legível: "mocap CMU 02_01", "KayKit Dodge_Backward (CC0)", "procedural".
    pub source: String,
}
