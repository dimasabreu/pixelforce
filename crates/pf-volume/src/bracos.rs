//! As duas mãos numa arma só. O clipe foi gravado com outro corpo e outra arma: seguido à risca, a segunda mão fica
//! no ar ao lado do cabo. Aqui a arma vai para onde os dois braços alcançam, e cada braço dobra o cotovelo até lá.

use crate::empunha::{Arma, Jeito};
use crate::malha::Pose;
use crate::modelo::{Forma, Segura};
use pf_motion::body::ARM;
use pf_motion::{Bone, Clip, Quat, Vec3};

/// Quanto a outra mão ajuda num quadro: a força com que ela vai à arma e quanto a arma cede para o lado dela.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ajuda {
    pub forca: f32,
    pub meio: f32,
}

/// A outra mão segura neste quadro da ação?
pub(crate) fn ajuda(seg: &Segura, clip: &Clip, f: usize) -> Option<Ajuda> {
    seg.outra?;
    let (n, a) = (clip.frames.len(), clip.name.as_str());
    let ponta = !clip.looped && n > 3 && (f == 0 || f + 1 == n);
    let pose_propria = seg.acoes.iter().any(|(k, p)| a.starts_with(k.as_str()) && p.peso > 0.0);
    if a.starts_with("attack") && !ponta {
        return Some(Ajuda { forca: 1.0, meio: 1.0 });
    }
    if seg.outra_so_no_golpe {
        return None;
    }
    let j = match a {
        // Quem cai solta a arma da outra mão primeiro.
        "death" => Ajuda { forca: 1.0 - f as f32 / (n as f32 * 0.25), meio: 0.0 },
        "block" | "roll" => Ajuda { forca: 1.0, meio: 0.5 },
        _ if ponta || crate::malha::calma(a) || pose_propria => Ajuda { forca: 1.0, meio: 0.0 },
        _ => return None,
    };
    (j.forca > 0.05).then_some(j)
}

/// A mesma pose com a arma medida a partir da mão, e não do ponto da haste que escorregou por ela.
pub(crate) fn na_pega(p: &Pose) -> Pose {
    let mut p = *p;
    for l in ARM {
        p[l[3] as usize].a = p[l[2] as usize].b;
    }
    p
}

/// Um braço: ombro, comprimento do braço e do antebraço com a mão.
struct Braco {
    ids: [usize; 4],
    s: Vec3,
    l1: f32,
    l2: f32,
}
impl Braco {
    fn de(o: &Pose, lado: usize) -> Braco {
        let ids = ARM[lado].map(|b| b as usize);
        let (s, e, h) = (o[ids[0]].a, o[ids[1]].a, o[ids[3]].a);
        Braco { ids, s, l1: (e - s).length().max(1e-3), l2: (h - e).length().max(1e-3) }
    }
    fn longe(&self) -> f32 {
        (self.l1 + self.l2) * 0.985
    }
    fn perto(&self) -> f32 {
        (self.l1 - self.l2).abs().max((self.l1 + self.l2) * 0.32)
    }
    /// Leva a mão até `alvo`. O cotovelo cai para baixo e para fora, com um pouco do jeito que o movimento lhe deu.
    fn alcancar(&self, o: &mut Pose, alvo: Vec3) {
        let [ua, fa, ma, ar] = self.ids;
        let lado = if ua == Bone::ArmL as usize { 1.0 } else { -1.0 };
        let (e0, h0) = (o[fa].a, o[ar].a);
        let v = alvo - self.s;
        let d = v.length().clamp((self.l1 - self.l2).abs() + 1e-3, (self.l1 + self.l2) * 0.9995);
        let dir = v.normalize_or(Vec3::NEG_Y);
        let antes = (h0 - self.s).normalize_or(Vec3::NEG_Y);
        let dobra = (e0 - self.s) - antes * (e0 - self.s).dot(antes);
        let peito = o[Bone::Chest as usize].r;
        let polo = peito * Vec3::new(lado * 0.55, -0.85, -0.20) + dobra / self.l1 * 0.6;
        let polo = (polo - dir * polo.dot(dir)).normalize_or(Vec3::NEG_Y);
        let c = ((self.l1 * self.l1 + d * d - self.l2 * self.l2) / (2.0 * self.l1 * d)).clamp(-1.0, 1.0);
        let e = self.s + dir * (c * self.l1) + polo * ((1.0 - c * c).sqrt() * self.l1);
        let h = self.s + dir * d;
        let menor = |a: Vec3, b: Vec3| Quat::from_rotation_arc(a.normalize_or(Vec3::NEG_Y), b.normalize_or(Vec3::NEG_Y));
        let (g1, g2) = (menor(e0 - self.s, e - self.s), menor(h0 - e0, h - e));
        o[ua].r = (g1 * o[ua].r).normalize();
        o[ua].b = self.s + g1 * (o[ua].b - self.s);
        // Antebraço e mão giram juntos em volta do cotovelo; o que está na mão vai com ela, sem girar.
        for i in [fa, ma] {
            (o[i].a, o[i].b) = (e + g2 * (o[i].a - e0), e + g2 * (o[i].b - e0));
            o[i].r = (g2 * o[i].r).normalize();
        }
        let anda = e + g2 * (h0 - e0) - h0;
        o[ar].a += anda;
        o[ar].b += anda;
    }
}

/// Põe as duas mãos na arma do lado `s` (0 esquerda, 1 direita). `outra`: onde a segunda segura, no referencial da
/// arma, em px.
pub(crate) fn juntar(o: &mut Pose, s: usize, outra: Vec3, j: Ajuda) {
    let b = [Braco::de(o, s), Braco::de(o, 1 - s)];
    let (eu, ela) = (b[0].ids[3], b[1].ids[3]);
    let fora = [Vec3::ZERO, o[eu].r * outra];
    let mut w = o[eu].a + (o[ela].a - fora[1] - o[eu].a) * 0.5 * j.meio;
    // As mãos ficam à frente do tronco, não dentro dele.
    let (cintura, pescoco) = (o[Bone::Spine as usize].a, o[Bone::Chest as usize].b);
    let frente = (o[Bone::Chest as usize].r * Vec3::Z * Vec3::new(1.0, 0.0, 1.0)).normalize_or(Vec3::Z);
    let folga = (b[0].s - b[1].s).length() * 0.5 * 0.95;
    for _ in 0..12 {
        for (b, d) in b.iter().zip(fora) {
            let v = w + d - b.s;
            let l = v.length();
            let falta = if l > b.longe() { b.longe() - l } else if l < b.perto() { b.perto() - l } else { 0.0 };
            w += v.normalize_or(Vec3::Z) * falta * 0.6;
        }
        for d in fora {
            let p = w + d;
            let t = ((p - cintura).dot(pescoco - cintura) / (pescoco - cintura).length_squared().max(1e-3)).clamp(0.0, 1.0);
            let sai = (p - cintura.lerp(pescoco, t)).dot(frente);
            if sai < folga {
                w += frente * (folga - sai) * 0.5;
            }
        }
    }
    b[0].alcancar(o, w);
    let alvo = o[ela].a.lerp(o[eu].a + fora[1], j.forca.clamp(0.0, 1.0));
    b[1].alcancar(o, alvo);
}

/// Cada direção mostra a arma de um jeito (ver `empunha`), e a outra mão vai atrás do lugar em que segura. `None`:
/// a arma está como na pose, ou só uma mão a segura.
pub(crate) fn seguir(seg: [&Option<Segura>; 2], clip: &Clip, pose: &[Pose], perna: f32, armas: &[Arma], jeitos: &[Vec<Jeito>]) -> Option<(usize, Vec<Pose>)> {
    let (s, seg) = de_duas_maos(seg)?;
    let [_, _, mao, arma] = ARM[s];
    let j = &jeitos[armas.iter().position(|a| a.osso == arma)?];
    let (outra, mut mudou, mut l) = (Vec3::from(seg.outra?) * perna, false, pose.to_vec());
    for (f, o) in l.iter_mut().enumerate() {
        let Some(a) = ajuda(seg, clip, f) else { continue };
        let antes = o[mao as usize].b + o[arma as usize].r * outra;
        let anda = (j[f].em(antes) - antes) * a.forca.clamp(0.0, 1.0);
        if anda.length() > 0.4 {
            let b = Braco::de(o, 1 - s);
            let alvo = o[b.ids[3]].a + anda;
            b.alcancar(o, alvo);
            mudou = true;
        }
    }
    mudou.then_some((1 - s, l))
}

/// A forma vai inteira num dos braços?
pub(crate) fn do_braco(f: &Forma, lado: usize) -> bool {
    !f.ossos.is_empty() && f.ossos.iter().all(|o| ARM[lado][..3].iter().any(|b| b.name() == o))
}

/// A arma de duas mãos e o lado que a carrega.
pub(crate) fn de_duas_maos(seg: [&Option<Segura>; 2]) -> Option<(usize, &Segura)> {
    [(1, seg[1]), (0, seg[0])].into_iter().find_map(|(s, x)| x.as_ref().filter(|x| x.outra.is_some()).map(|x| (s, x)))
}
