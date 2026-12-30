//! Correntes de molas para capa, barra de manto, ponta de chapéu, cabelo.
//!
//! Verlet com subpassos fixos: cada ponto guarda a velocidade, sofre a força constante, é puxado
//! para a forma de repouso (girada pela âncora) e no fim os comprimentos dos elos são impostos.
use glam::{Quat, Vec3};

#[derive(Clone, Debug)]
pub struct ChainSpec {
    /// Pontos da corrente em repouso, relativos ao primeiro (que fica preso ao corpo).
    pub rest: Vec<Vec3>,
    /// 0 = solto, 1 = quase rígido (volta à forma de repouso).
    pub stiffness: f32,
    /// 0 = balança para sempre, 1 = sem balanço.
    pub damping: f32,
    /// Aceleração constante (gravidade + vento), em comprimentos da corrente por s².
    pub force: Vec3,
}

/// Posição e rotação do ponto de fixação em cada quadro.
#[derive(Clone, Copy, Debug)]
pub struct Anchor {
    pub pos: Vec3,
    pub rot: glam::Quat,
    pub ms: u32,
}

/// Subpasso máximo da integração, em segundos.
const STEP: f32 = 1.0 / 240.0;
/// Voltas de aquecimento de um ciclo (no máximo) e o tempo mínimo que elas somam.
const WARM_MAX: usize = 60;
const WARM_S: f32 = 6.0;

struct Sim<'a> {
    spec: &'a ChainSpec,
    len: Vec<f32>,
    /// Comprimento total da corrente.
    total: f32,
    /// Frequência própria (rad/s)² da mola que puxa para o repouso, por ponto.
    k: Vec<f32>,
    drag: f32,
    p: Vec<Vec3>,
    v: Vec<Vec3>,
}

impl Sim<'_> {
    fn new<'a>(spec: &'a ChainSpec, a: &Anchor) -> Sim<'a> {
        let n = spec.rest.len();
        let len: Vec<f32> = (1..n).map(|i| (spec.rest[i] - spec.rest[i - 1]).length()).collect();
        let s = spec.stiffness.clamp(0.0, 1.0);
        // De ~0,2 Hz (solta) a ~7 Hz (quase rígida); a ponta é mais mole que a raiz.
        let w = 1.2 + 42.0 * s * s.sqrt();
        let k = (0..n).map(|i| w * w * (1.0 - 0.45 * i as f32 / n.max(2) as f32)).collect();
        // Amortecimento relativo ao crítico, mais um arrasto de ar que nunca zera.
        let d = spec.damping.clamp(0.0, 1.0);
        let drag = 0.15 + d * (4.0 + 2.0 * w);
        Sim { spec, total: len.iter().sum::<f32>().max(1e-6), len, k, drag, p: shape(spec, a.pos, a.rot), v: vec![Vec3::ZERO; n] }
    }

    fn step(&mut self, pos: Vec3, rot: Quat, dt: f32) {
        let n = self.p.len();
        let goal = shape(self.spec, pos, rot);
        let old = self.p.clone();
        let decay = (-self.drag * dt).exp();
        self.p[0] = pos;
        for i in 1..n {
            // Mola implícita: estável para qualquer rigidez e passo.
            let kd = self.k[i] * dt;
            let a = self.spec.force * self.total;
            let v = (self.v[i] * decay + a * dt + (goal[i] - old[i]) * kd) / (1.0 + kd * dt);
            self.p[i] = old[i] + v * dt;
        }
        // Comprimento dos elos, da raiz para a ponta: exato em uma passada.
        let mut fix = vec![Vec3::ZERO; n + 1];
        for i in 1..n {
            let d = self.p[i] - self.p[i - 1];
            let dir = d.normalize_or(rot * (self.spec.rest[i] - self.spec.rest[i - 1]).normalize_or(Vec3::NEG_Y));
            let q = self.p[i - 1] + dir * self.len[i - 1];
            fix[i] = q - self.p[i];
            self.p[i] = q;
        }
        // Puxar só de cima para baixo injeta energia (a ponta chicoteia sozinha). Devolver ao
        // ponto de cima a correção do de baixo resolve (Müller et al. 2012, "follow the leader").
        let vmax = 40.0 * self.total;
        for i in 0..n {
            self.v[i] = ((self.p[i] - old[i] - fix[i + 1] * 0.95) / dt).clamp_length_max(vmax);
        }
    }

    /// Leva a âncora de `a` até `b` em subpassos, no tempo `ms`.
    fn travel(&mut self, a: &Anchor, b: &Anchor, ms: u32) {
        let t = ms.max(1) as f32 / 1000.0;
        let m = (t / STEP).ceil().max(1.0) as usize;
        for i in 1..=m {
            let k = i as f32 / m as f32;
            self.step(a.pos.lerp(b.pos, k), a.rot.slerp(b.rot, k), t / m as f32);
        }
    }
}

fn shape(spec: &ChainSpec, pos: Vec3, rot: Quat) -> Vec<Vec3> {
    let o = spec.rest.first().copied().unwrap_or(Vec3::ZERO);
    spec.rest.iter().map(|&r| pos + rot * (r - o)).collect()
}

/// Devolve, por quadro, a posição de cada ponto da corrente no mundo.
/// Se `looped`, roda o ciclo várias vezes antes de gravar, para o fim emendar no início.
pub fn simulate(spec: &ChainSpec, anchors: &[Anchor], looped: bool) -> Vec<Vec<Vec3>> {
    let n = anchors.len();
    if n == 0 {
        return vec![];
    }
    if spec.rest.len() < 2 {
        return anchors.iter().map(|a| shape(spec, a.pos, a.rot)).collect();
    }
    let mut s = Sim::new(spec, &anchors[0]);
    if looped {
        let total: f32 = anchors.iter().map(|a| a.ms.max(1) as f32 / 1000.0).sum();
        let laps = ((WARM_S / total).ceil() as usize).clamp(3, WARM_MAX);
        for lap in 0..WARM_MAX {
            let before = s.p.clone();
            for i in 0..n {
                s.travel(&anchors[i], &anchors[(i + 1) % n], anchors[i].ms);
            }
            let moved = before.iter().zip(&s.p).map(|(a, b)| (*a - *b).length()).fold(0.0, f32::max);
            if lap + 1 >= laps && moved < 1e-3 * s.total {
                break;
            }
        }
    } else {
        // Acomoda na pose inicial antes de começar.
        for _ in 0..8 {
            s.travel(&anchors[0], &anchors[0], 250);
        }
    }
    let turns = if looped { 2 } else { 1 };
    let mut out = Vec::with_capacity(n * turns);
    for i in 0..n * turns {
        out.push(s.p.clone());
        if i + 1 < n * turns {
            s.travel(&anchors[i % n], &anchors[(i + 1) % n], anchors[i % n].ms);
        }
    }
    if looped {
        // Corrente solta e sacudida pode nunca entrar em regime periódico. Grava duas voltas e
        // passa da segunda para a primeira ao longo do ciclo: o último quadro precede o primeiro.
        let second = out.split_off(n);
        for (i, (p, q)) in out.iter_mut().zip(&second).enumerate() {
            let k = i as f32 / (n.max(2) - 1) as f32;
            for j in 1..p.len() {
                p[j] = q[j].lerp(p[j], k);
            }
            for j in 1..p.len() {
                let d = (p[j] - p[j - 1]).normalize_or(Vec3::NEG_Y);
                p[j] = p[j - 1] + d * s.len[j - 1];
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cape(stiffness: f32, damping: f32) -> ChainSpec {
        ChainSpec { rest: (0..6).map(|i| Vec3::new(0.0, -0.2 * i as f32, -0.03 * i as f32)).collect(), stiffness, damping, force: Vec3::new(0.0, -9.0, 0.0) }
    }

    fn sway(n: usize, ms: u32) -> Vec<Anchor> {
        (0..n)
            .map(|i| {
                let u = i as f32 / n as f32 * std::f32::consts::TAU;
                Anchor { pos: Vec3::new(0.15 * u.sin(), 0.05 * (2.0 * u).cos(), 0.0), rot: Quat::from_rotation_z(0.25 * u.sin()), ms }
            })
            .collect()
    }

    #[test]
    fn estavel_em_passos_de_40_a_160_ms() {
        for ms in [40, 80, 100, 160] {
            for st in [0.0, 0.3, 0.7, 1.0] {
                for da in [0.0, 0.2, 1.0] {
                    for lp in [false, true] {
                        let sp = cape(st, da);
                        let out = simulate(&sp, &sway(8, ms), lp);
                        assert_eq!(out.len(), 8);
                        for (f, a) in out.iter().zip(sway(8, ms)) {
                            assert!((f[0] - a.pos).length() < 1e-5, "raiz solta");
                            for i in 1..6 {
                                assert!(f[i].is_finite());
                                let (l, r) = ((f[i] - f[i - 1]).length(), (sp.rest[i] - sp.rest[i - 1]).length());
                                assert!((l - r).abs() < 1e-3, "elo esticou: {l} x {r} (ms {ms}, rigidez {st}, amort {da})");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn loop_fechado() {
        for ms in [40, 80, 100, 160] {
            for (st, da) in [(0.0, 0.0), (0.1, 0.3), (0.3, 0.3), (0.4, 0.4), (0.8, 0.2)] {
                let sp = cape(st, da);
                let a = sway(8, ms);
                let out = simulate(&sp, &a, true);
                // Onde o movimento é periódico a segunda volta reproduz a primeira. Fora daí (sem
                // amortecimento, ou corrente solta sacudida a 3 Hz pelos quadros de 40 ms) ele não
                // converge nem em 120 voltas, e quem fecha o loop é o cruzamento das duas voltas.
                if st >= 0.3 || (da > 0.0 && ms >= 80) {
                    let two: Vec<Anchor> = a.iter().chain(a.iter()).copied().collect();
                    let twice = simulate(&sp, &two, true);
                    for i in 0..6 {
                        assert!((twice[8][i] - out[0][i]).length() < 0.03, "ms {ms} rig {st}: emenda {}", (twice[8][i] - out[0][i]).length());
                    }
                }
                // Em qualquer regime o passo da emenda não salta mais que os outros.
                let step = |x: &Vec<Vec3>, y: &Vec<Vec3>| (x[5] - y[5]).length();
                let seam = step(&out[7], &out[0]);
                let maxs = (0..7).map(|i| step(&out[i], &out[i + 1])).fold(0.0, f32::max);
                assert!(seam <= maxs * 1.35 + 0.01, "ms {ms} rig {st} amort {da}: emenda {seam} x {maxs}");
            }
        }
    }

    #[test]
    fn rigidez_segura_a_forma_e_solta_atrasa() {
        let a = sway(8, 100);
        let dev = |st: f32| {
            let sp = cape(st, 0.4);
            simulate(&sp, &a, true).iter().zip(&a).map(|(f, k)| (f[5] - (k.pos + k.rot * sp.rest[5])).length()).sum::<f32>() / 8.0
        };
        assert!(dev(1.0) < 0.12, "{}", dev(1.0));
        assert!(dev(0.05) > 1.5 * dev(1.0));
    }

    #[test]
    fn sem_forca_e_parado_fica_no_repouso() {
        let sp = ChainSpec { force: Vec3::ZERO, ..cape(0.5, 0.5) };
        let a = [Anchor { pos: Vec3::new(1.0, 2.0, 3.0), rot: Quat::from_rotation_y(0.5), ms: 100 }; 5];
        for f in simulate(&sp, &a, false) {
            for (p, r) in f.iter().zip(&sp.rest) {
                assert!((*p - (a[0].pos + a[0].rot * *r)).length() < 1e-3);
            }
        }
        assert!(simulate(&sp, &[], true).is_empty());
    }
}
