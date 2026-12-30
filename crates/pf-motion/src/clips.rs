//! Do movimento contínuo aos quadros de jogo: poses-chave, tempos, exagero e apoio dos pés.
use crate::body::{self, aim, joints, leg_ik, mean_quat, pow, to_global, to_local, Rots, ARM, LEG};
use crate::cycle::TOUCH;
use crate::retarget::{Pose, Track};
use crate::skeleton::{Bone, ClipFrame, BONES};
use glam::{Quat, Vec3};

/// Uma pose-chave: instante na fonte, duração em jogo, evento e importância (para cortar quadros).
#[derive(Clone, Debug)]
pub struct Key {
    pub t: f32,
    pub ms: u32,
    pub ev: Vec<&'static str>,
    pub prio: u8,
}

pub fn key(t: f32, ms: u32, prio: u8, ev: &[&'static str]) -> Key {
    Key { t, ms, prio, ev: ev.to_vec() }
}

/// Que ponta medir para achar o golpe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Probe {
    /// Ponta da arma na mão direita.
    Blade,
    /// Pontas das duas armas (a mais rápida manda).
    Blades,
    /// Punho direito.
    Fist,
    /// As duas mãos.
    Hands,
    /// Pé direito ou esquerdo (o mais rápido manda).
    Foot,
}

/// Instantes marcantes de um golpe, medidos pela velocidade da ponta.
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    /// Fim da preparação: ponta quase parada, armada.
    pub antic: f32,
    pub early: f32,
    pub mid: f32,
    /// Alcance máximo para a frente durante o golpe.
    pub hit: f32,
    pub follow: f32,
    /// A ponta perdeu a velocidade.
    pub end: f32,
}

fn probes(p: &Pose, w: Probe) -> Vec<Vec3> {
    let root = Vec3::new(p.hip.x, p.hip.y - 1.0, p.hip.z);
    let j = joints(&p.rot, root);
    match w {
        Probe::Blade => vec![j.tip[1]],
        Probe::Blades => vec![j.tip[1], j.tip[0]],
        Probe::Fist => vec![j.hand[1]],
        Probe::Hands => vec![j.hand[1], j.hand[0]],
        Probe::Foot => vec![j.toe[1], j.toe[0]],
    }
}

/// Acha o golpe principal entre `win.0` e `win.1` (frações da duração).
pub fn find_strike(t: &Track, w: Probe, win: (f32, f32)) -> Strike {
    let n = t.poses.len();
    let pts: Vec<Vec<Vec3>> = t.poses.iter().map(|p| probes(p, w)).collect();
    let (lo, hi) = (((win.0 * n as f32) as usize).max(1), ((win.1 * n as f32) as usize).min(n - 1));
    let speed = |k: usize, i: usize| if i == 0 || i + 1 >= n { 0.0 } else { (pts[i + 1][k] - pts[i - 1][k]).length() / (2.0 * t.dt) };
    let smooth = |k: usize, i: usize| (speed(k, i.saturating_sub(1)) + 2.0 * speed(k, i) + speed(k, (i + 1).min(n - 1))) / 4.0;
    let (mut k, mut pk) = (0, lo);
    for q in 0..pts[0].len() {
        for i in lo..hi {
            if smooth(q, i) > smooth(k, pk) {
                (k, pk) = (q, i);
            }
        }
    }
    let top = smooth(k, pk);
    let mut a = pk;
    while a > lo.saturating_sub(1) && a > 0 && smooth(k, a) > 0.16 * top {
        a -= 1;
    }
    let mut e = pk;
    while e + 1 < n.min(hi + 1) && smooth(k, e) > 0.16 * top {
        e += 1;
    }
    // Contato: ponta mais à frente depois que o golpe já andou um pouco.
    let mut cum = vec![0.0f32];
    for i in a + 1..=e {
        cum.push(cum[cum.len() - 1] + (pts[i][k] - pts[i - 1][k]).length());
    }
    let total = cum[cum.len() - 1].max(1e-6);
    let from = (a + cum.partition_point(|&c| c < 0.35 * total)).min(e);
    let hit = (from..=e).max_by(|&x, &y| pts[x][k].z.total_cmp(&pts[y][k].z)).unwrap_or(pk);
    // Instante em que a ponta percorreu a fração `f` do caminho entre `x` e `y`.
    let along = |x: usize, y: usize, f: f32| {
        let (cx, cy) = (cum[x - a], cum[y - a]);
        let goal = cx + (cy - cx) * f;
        let i = cum.partition_point(|&c| c < goal).clamp(1, cum.len() - 1);
        let s = (goal - cum[i - 1]) / (cum[i] - cum[i - 1]).max(1e-6);
        (a as f32 + i as f32 - 1.0 + s.clamp(0.0, 1.0)) * t.dt
    };
    let tm = |i: usize| i as f32 * t.dt;
    if e == a {
        return Strike { antic: tm(a), early: tm(a), mid: tm(a), hit: tm(hit), follow: tm(e), end: tm(e) };
    }
    Strike { antic: tm(a), early: along(a, hit, 0.3), mid: along(a, hit, 0.68), hit: tm(hit), follow: along(hit, e, 0.6), end: tm(e) }
}

/// Peso do golpe: tempos típicos de jogo.
#[derive(Clone, Copy, Debug)]
pub struct Beat {
    pub hold: u32,
    pub swing: u32,
    pub hit: u32,
    pub follow: u32,
    pub recover: u32,
}
pub const LIGHT: Beat = Beat { hold: 120, swing: 40, hit: 55, follow: 75, recover: 80 };
pub const MEDIUM: Beat = Beat { hold: 140, swing: 45, hit: 60, follow: 90, recover: 90 };
pub const HEAVY: Beat = Beat { hold: 180, swing: 50, hit: 70, follow: 100, recover: 100 };

/// Poses-chave de um golpe com tempos variáveis: prepara, segura, estoura, continua, volta.
pub fn strike_keys(s: &Strike, from: f32, to: f32, b: Beat, ev: &'static str) -> Vec<Key> {
    let mut k = vec![key(from, 60, 3, &[])];
    if s.antic - from > 0.08 {
        k.push(key(from + (s.antic - from) * 0.5, 60, 2, &[]));
    }
    k.push(key(s.antic, b.hold, 9, &[]));
    k.push(key(s.early, b.swing, 5, &[]));
    k.push(key(s.mid, b.swing, 4, &[]));
    k.push(key(s.hit, b.hit, 10, &[ev]));
    let last = if s.end - s.hit > 0.03 {
        // Corte: a arma passa do alvo e vai morrer do outro lado.
        k.push(key(s.follow, b.swing + 15, 3, &[]));
        k.push(key(s.end, b.follow, 7, &[]));
        s.end
    } else {
        // Estocada: trava no alvo antes de recolher.
        let hold = s.end + ((to - s.end) * 0.15).min(0.1);
        k.push(key(hold, b.follow, 7, &[]));
        hold
    };
    if to - last > 0.12 {
        k.push(key(last + (to - last) * 0.66, b.recover, 6, &[]));
        k.push(key(last + (to - last) * 0.88, b.recover - 20, 4, &[]));
    }
    k
}

/// Ajusta a quantidade de poses: funde as menos importantes ou subdivide as mais longas.
pub fn fit(mut k: Vec<Key>, n: Option<usize>) -> Vec<Key> {
    let n = n.unwrap_or(k.len()).clamp(2, 32);
    while k.len() > n {
        let i = (0..k.len()).min_by_key(|&i| (k[i].prio, k[i].ms)).unwrap();
        let r = k.remove(i);
        let j = if i > 0 { i - 1 } else { 0 };
        k[j].ms += r.ms;
        for e in r.ev {
            if !k[j].ev.contains(&e) {
                k[j].ev.push(e);
            }
        }
    }
    while k.len() < n {
        // Divide onde há mais movimento por ver: maior intervalo na fonte que ainda dure o bastante.
        let i = (0..k.len() - 1).max_by(|&a, &b| ((k[a + 1].t - k[a].t) * k[a].ms as f32).total_cmp(&((k[b + 1].t - k[b].t) * k[b].ms as f32))).unwrap();
        let half = (k[i].ms / 2).max(20);
        let mid = Key { t: (k[i].t + k[i + 1].t) * 0.5, ms: half, ev: vec![], prio: 1 };
        k[i].ms = (k[i].ms - k[i].ms / 2).max(20);
        k.insert(i + 1, mid);
    }
    k
}

/// Estica o braço `s` na direção em que a mão já está (`k` = 1 chega quase ao limite), puxando
/// a direção para a frente em `fwd`. O boneco KayKit tem braço curto e acerta de cotovelo
/// dobrado; no corpo humano isso vira uma estocada sem alcance.
pub fn extend_arm(rot: &mut Rots, s: usize, k: f32, fwd: f32) {
    let j = joints(rot, Vec3::ZERO);
    extend(rot, [ARM[s][0], ARM[s][1]], [j.shoulder[s], j.elbow[s], j.wrist[s]], [body::UPPER, body::FORE], k, fwd);
}

/// O mesmo para a perna (chute).
pub fn extend_leg(rot: &mut Rots, s: usize, k: f32) {
    let j = joints(rot, Vec3::ZERO);
    extend(rot, [LEG[s][0], LEG[s][1]], [j.hipj[s], j.knee[s], j.ankle[s]], [body::THIGH, body::SHIN], k, 0.0);
}

fn extend(rot: &mut Rots, bones: [Bone; 2], pt: [Vec3; 3], len: [f32; 2], k: f32, fwd: f32) {
    let k = k.clamp(0.0, 1.0);
    let d = pt[2] - pt[0];
    let (a, b) = (len[0], len[1]);
    let l = d.length() + ((a + b) * 0.985 - d.length()).max(0.0) * k;
    let dir = (d.normalize_or(Vec3::Z) + Vec3::Z * (fwd * k)).normalize_or(Vec3::Z);
    let e = pt[1] - pt[0];
    let pole = (e - dir * e.dot(dir)).normalize_or(Vec3::NEG_Y);
    let c = ((a * a + l * l - b * b) / (2.0 * a * l)).clamp(-1.0, 1.0);
    let mid = dir * (c * a) + pole * ((1.0 - c * c).sqrt() * a);
    aim(rot, bones[0], mid);
    aim(rot, bones[1], dir * l - mid);
}

/// Como estilizar um conjunto de poses.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub exag: f32,
    /// Fração do exagero aplicada ao quadril e ao tronco.
    pub trunk: f32,
    /// Fração do exagero aplicada aos membros.
    pub limbs: f32,
    /// Fração do exagero extra no sobe-e-desce (só loops).
    pub bob: f32,
    /// Prender os pés apoiados ao chão.
    pub plant: bool,
}

/// Amplia o desvio de cada osso em relação à pose média, respeitando joelhos e cotovelos.
pub fn exaggerate(rots: &mut [Rots], st: &Style) {
    let e = st.exag.clamp(0.0, 2.5) - 1.0;
    if rots.len() < 2 || e.abs() < 1e-3 {
        return;
    }
    let mut loc: Vec<Rots> = rots.iter().map(to_local).collect();
    for b in Bone::ALL {
        use Bone::*;
        let g = 1.0
            + e * match b {
                Hips => st.trunk * 0.5,
                Spine | Chest => st.trunk,
                Head | HandL | HandR | WeaponL | WeaponR | FootL | FootR => 0.0,
                _ => st.limbs,
            };
        if g == 1.0 {
            continue;
        }
        let i = b as usize;
        let m = mean_quat(loc.iter().map(|l| l[i]));
        for l in loc.iter_mut() {
            let d = m.inverse() * l[i];
            let an = 2.0 * d.w.abs().min(1.0).acos();
            // Quanto maior o desvio original, menos se amplia: evita ombro e quadril impossíveis.
            let soft = 1.0 + (g - 1.0) * (1.0 - an / 2.4).clamp(0.0, 1.0);
            let lim = hinge(b, l[i]);
            l[i] = clamp_hinge(b, (m * pow(d, soft)).normalize(), lim);
        }
    }
    for (r, l) in rots.iter_mut().zip(&loc) {
        *r = to_global(l);
    }
}

/// Dobra do joelho/cotovelo (radianos, positiva no sentido natural).
pub fn hinge(b: Bone, local: Quat) -> f32 {
    let d = local * Vec3::NEG_Y;
    match b {
        Bone::ShinL | Bone::ShinR => (-d.z).atan2(-d.y),
        Bone::ForearmL | Bone::ForearmR => d.z.atan2(-d.y),
        _ => 0.0,
    }
}

fn clamp_hinge(b: Bone, q: Quat, orig: f32) -> Quat {
    let sign = match b {
        Bone::ShinL | Bone::ShinR => 1.0,
        Bone::ForearmL | Bone::ForearmR => -1.0,
        _ => return q,
    };
    let f = hinge(b, q);
    // Nunca além do que a própria captura já fez, nem dobra ao contrário.
    let (lo, hi) = (orig.min(0.03), orig.max(2.5));
    Quat::from_rotation_x(sign * (f.clamp(lo, hi) - f)) * q
}

/// Fecha as poses em quadros: exagero, altura do quadril coerente com as pernas e pés no chão.
/// `xz` é o deslocamento horizontal de cada pose, em comprimentos de perna.
pub fn finish(poses: &[Pose], ms: &[u32], xz: &[Vec3], st: &Style, looped: bool) -> Vec<ClipFrame> {
    let mut rots: Vec<Rots> = poses.iter().map(|p| p.rot).collect();
    exaggerate(&mut rots, st);
    // Altura do quadril que põe cada pé na folga medida na fonte; o pé mais baixo manda.
    let mut ys: Vec<f32> = rots
        .iter()
        .zip(poses)
        .map(|(r, p)| {
            let sole = joints(r, Vec3::ZERO).sole();
            let w = p.clear.map(|c| (-(c - p.clear[0].min(p.clear[1])) / 0.02).exp());
            ((p.clear[0] - sole[0]) * w[0] + (p.clear[1] - sole[1]) * w[1]) / (w[0] + w[1])
        })
        .collect();
    if looped {
        // Fase aérea: pernas mais abertas pelo exagero encurtam a distância até a sola e puxariam o
        // corpo para baixo justo no ponto mais alto. Sem apoio, vale a altura medida do quadril.
        let ground: Vec<usize> = (0..ys.len()).filter(|&i| poses[i].clear[0].min(poses[i].clear[1]) < TOUCH).collect();
        if !ground.is_empty() && ground.len() < ys.len() {
            let off = ground.iter().map(|&i| ys[i] - poses[i].hip.y).sum::<f32>() / ground.len() as f32;
            for i in (0..ys.len()).filter(|i| !ground.contains(i)) {
                ys[i] = ys[i].max(poses[i].hip.y + off);
            }
        }
    }
    if looped && st.bob != 0.0 {
        let m = ys.iter().sum::<f32>() / ys.len() as f32;
        let g = 1.0 + (st.exag - 1.0).max(0.0) * st.bob;
        for y in &mut ys {
            *y = m + (*y - m) * g;
        }
    }
    rots.iter_mut()
        .enumerate()
        .map(|(i, r)| {
            let mut root = Vec3::new(xz[i].x, ys[i], xz[i].z);
            let clear = poses[i].clear;
            if st.plant {
                for s in 0..2 {
                    let j = joints(r, root);
                    let low = j.sole()[s];
                    // Pé apoiado cola no chão; pé no ar só é corrigido se afundar.
                    let w = 1.0 - ((clear[s] - TOUCH) / 0.08).clamp(0.0, 1.0);
                    let dy = (clear[s] - low) * w;
                    let dy = if low + dy < 0.0 { -low } else { dy };
                    if dy.abs() > 5e-4 {
                        leg_ik(r, root, s, j.ankle[s] + Vec3::Y * dy);
                    }
                }
            }
            // Nada do corpo atravessa o chão (rolar, cair).
            let j = joints(r, root);
            let low = [(j.crown, 0.04), (j.neck, 0.10), (j.waist, 0.11), (j.hip, 0.11), (j.knee[0], 0.05), (j.knee[1], 0.05), (j.elbow[0], 0.03), (j.elbow[1], 0.03), (j.hand[0], 0.02), (j.hand[1], 0.02)]
                .iter()
                .map(|(p, r)| p.y - r)
                .fold(f32::MAX, f32::min);
            if low < 0.0 {
                root.y -= low;
            }
            ClipFrame { ms: ms[i], root, rot: *r, contact: clear.map(|c| c < TOUCH), giro: 0.0 }
        })
        .collect()
}

/// Cabeça olhando para a frente: tira a inclinação e o giro médios, mantém a variação.
pub fn level_head(poses: &mut [Pose], pitch: f32) {
    let h = Bone::Head as usize;
    let m = mean_quat(poses.iter().map(|p| p.rot[h]));
    let fix = Quat::from_rotation_x(pitch) * m.inverse();
    for p in poses {
        p.rot[h] = (p.rot[h].slerp(m, 0.35)).normalize();
        p.rot[h] = (fix * p.rot[h]).normalize();
    }
}

/// Arma firme na mão durante um ciclo: metade do balanço do punho é absorvida, como faz quem
/// anda armado. `carry` é a direção desejada (média) da arma.
pub fn steady_weapon(poses: &mut [Pose], carry: Vec3, keep: f32) {
    for (s, x) in [(0usize, 1.0f32), (1, -1.0)] {
        let i = ARM[s][3] as usize;
        let m = mean_quat(poses.iter().map(|p| p.rot[i]));
        let goal = Vec3::new(carry.x * x, carry.y, carry.z).normalize();
        let fix = Quat::from_rotation_arc((m * Vec3::Y).normalize(), goal);
        for p in poses.iter_mut() {
            p.rot[i] = (fix * m.slerp(p.rot[i], keep)).normalize();
        }
    }
}

/// Os bonecos KayKit são troncudos e andam de braços abertos; em corpo humano o braço baixo
/// chega mais perto do tronco. Braço erguido (perto da horizontal ou acima) não muda.
pub fn tuck_arms(t: &mut Track, amount: f32) {
    for p in &mut t.poses {
        for s in 0..2 {
            let ch = p.rot[Bone::Chest as usize];
            let d = ch.inverse() * p.rot[ARM[s][0] as usize] * Vec3::NEG_Y;
            let phi = (-d.y).clamp(-1.0, 1.0).acos().to_degrees();
            let lateral = d.x * if s == 0 { 1.0 } else { -1.0 };
            let k = if phi < 60.0 { (phi - 15.0).max(0.0) / 45.0 } else { ((100.0 - phi) / 40.0).max(0.0) };
            let an = amount * k * lateral.max(0.0) * if s == 0 { -1.0 } else { 1.0 };
            let q = ch * Quat::from_rotation_z(an) * ch.inverse();
            for b in ARM[s] {
                p.rot[b as usize] = (q * p.rot[b as usize]).normalize();
            }
        }
    }
}

// ---------- construção de poses procedurais ----------

/// Pose montada osso a osso.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    pub rot: Rots,
}

pub fn deg(a: f32) -> f32 {
    a.to_radians()
}

/// Rotação por ângulos em graus: inclina para a frente (x), gira para a esquerda (y), tomba (z).
pub fn eul(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_rotation_y(deg(y)) * Quat::from_rotation_x(deg(x)) * Quat::from_rotation_z(deg(z))
}

impl Build {
    pub fn new(rot: Rots) -> Build {
        Build { rot }
    }

    /// Todos os ossos na pose canônica.
    pub fn neutral() -> Build {
        Build { rot: [Quat::IDENTITY; BONES] }
    }

    /// Aplica um giro global a um osso e a tudo que depende dele.
    pub fn turn(&mut self, b: Bone, q: Quat) -> &mut Self {
        let l = to_local(&self.rot);
        let i = b as usize;
        let mut g = self.rot;
        g[i] = (q * g[i]).normalize();
        for c in Bone::ALL {
            if let Some(p) = c.parent() {
                if descends(c, b) {
                    g[c as usize] = (g[p as usize] * l[c as usize]).normalize();
                }
            }
        }
        self.rot = g;
        self
    }

    /// Define a rotação local (em relação ao pai) de um osso, levando os filhos junto.
    pub fn local(&mut self, b: Bone, q: Quat) -> &mut Self {
        let mut l = to_local(&self.rot);
        l[b as usize] = q;
        self.rot = to_global(&l);
        self
    }

    /// Define só a rotação global de um osso.
    pub fn set(&mut self, b: Bone, q: Quat) -> &mut Self {
        self.rot[b as usize] = q.normalize();
        self
    }

    /// Leva o punho do lado `s` até `target` (relativo ao pescoço, em comprimentos de perna),
    /// com o cotovelo apontando para `pole`.
    pub fn reach(&mut self, s: usize, target: Vec3, pole: Vec3) -> &mut Self {
        let j = joints(&self.rot, Vec3::ZERO);
        let sh = j.shoulder[s];
        let to = j.neck + target - sh;
        let (a, b) = (body::UPPER, body::FORE);
        let dist = to.length().clamp((a - b).abs() + 0.03, (a + b) * 0.999);
        let dir = to.normalize_or(Vec3::Z);
        let pole = (pole - dir * pole.dot(dir)).normalize_or(Vec3::NEG_Y);
        let c = ((a * a + dist * dist - b * b) / (2.0 * a * dist)).clamp(-1.0, 1.0);
        let elbow = dir * (c * a) + pole * ((1.0 - c * c).sqrt() * a);
        let b4 = ARM[s];
        aim(&mut self.rot, b4[0], elbow);
        aim(&mut self.rot, b4[1], dir * dist - elbow);
        let f = self.rot[b4[1] as usize];
        self.rot[b4[2] as usize] = f;
        self
    }

    /// Pose pronta para `finish`. `clear` = folga dos pés.
    pub fn pose(&self, clear: [f32; 2]) -> Pose {
        Pose { rot: self.rot, hip: Vec3::Y, ankle: [Vec3::ZERO; 2], clear }
    }

    /// Agacha `h` (comprimentos de perna) mantendo os tornozelos no lugar.
    pub fn crouch(&mut self, h: f32) -> &mut Self {
        let j = joints(&self.rot, Vec3::ZERO);
        let root = Vec3::new(0.0, -h, 0.0);
        for s in 0..2 {
            leg_ik(&mut self.rot, root, s, j.ankle[s]);
        }
        self
    }
}

fn descends(mut c: Bone, a: Bone) -> bool {
    while let Some(p) = c.parent() {
        if p == a {
            return true;
        }
        c = p;
    }
    false
}

/// Interpola duas poses com aceleração suave.
pub fn mix(a: &Rots, b: &Rots, k: f32) -> Rots {
    let mut o = *a;
    for i in 0..BONES {
        o[i] = a[i].slerp(b[i], k);
    }
    o
}

/// Pés no mesmo lugar: rotação dos pés plana, com o giro (yaw) de cada perna.
pub fn flat_feet(rot: &mut Rots) {
    for l in LEG {
        let y = body::yaw(rot[l[2] as usize]);
        rot[l[2] as usize] = Quat::from_rotation_y(y);
    }
}
