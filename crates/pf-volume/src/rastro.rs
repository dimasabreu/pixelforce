//! Rastro de golpe: a meia-lua que a arma deixa no ar nos quadros rápidos, ou o risco reto da estocada. O
//! caminho é medido no espaço, na arma de verdade, e só depois projetado: vale para qualquer direção e
//! passa por trás do corpo.
use crate::malha::{Grade, Pose};
use crate::pintar::Tela;
use glam::{Mat3, Quat};
use pf_core::Sprite;
use pf_motion::{Bone, Clip, Vec3};

/// Parte da arma que risca o ar, da mão para fora: o arco fica fino e não tapa o corpo.
const DE: f32 = 0.46;
/// Amostras entre um quadro e o seguinte.
const PASSOS: usize = 8;

struct Arco {
    /// (base, ponta) do instante mais antigo ao mais novo. Na estocada são dois pontos: rabo e frente.
    fios: Vec<(Vec3, Vec3)>,
    /// Meia largura do risco reto; 0 = meia-lua.
    reta: f32,
    /// Já se desfaz: tons baixos, só onde não há desenho.
    some: bool,
}

pub struct Rastro {
    /// Mão e ponta da arma em cada quadro.
    fio: Vec<(Vec3, Vec3)>,
    ms: Vec<u32>,
    /// Preparação, primeiro golpe e fim do último.
    antes: usize,
    hit: usize,
    fim: usize,
    comp: f32,
    pub osso: Bone,
    /// Arma sem corte: riscos finos no lugar da meia-lua, que pareceria uma lâmina presa nela.
    pub pancada: bool,
    arcos: Vec<Option<Arco>>,
}

/// Golpe de arma branca: tiro, soco e chute não deixam rastro.
pub fn risca(acao: &str) -> bool {
    acao.starts_with("attack") && !atira(acao) && !["attack_unarmed", "attack_kick"].contains(&acao)
}

/// A arma aponta para o alvo e fica como o clipe a põe.
pub(crate) fn atira(acao: &str) -> bool {
    matches!(acao, "attack_bow" | "attack_crossbow" | "attack_pistol")
}

/// Estocada: a arma avança na própria direção, quase sem girar. `d`: para onde aponta, na preparação e no contato;
/// `salto`: quanto a ponta andou.
pub(crate) fn estocada(d: [Vec3; 2], salto: Vec3) -> bool {
    d[0].angle_between(d[1]) < 0.44 && salto.normalize_or_zero().dot(d[1]) > 0.6
}

impl Rastro {
    /// `arma`: as malhas de uma arma só, na mesma ordem em todos os quadros. `None` se ela não golpeia nesta ação.
    /// Com `medida`, o risco segue o eixo da arma, porque a lâmina gira em volta dele para encarar a câmera.
    pub fn novo(clip: &Clip, pose: &[Pose], arma: &[Vec<&Grade>], medida: Option<&crate::empunha::Arma>, pancada: bool) -> Option<Rastro> {
        let golpes: Vec<usize> = clip.events.iter().filter(|e| e.name == "golpe").map(|e| e.frame).collect();
        let (hit, fim) = (*golpes.iter().min()?, *golpes.iter().max()? + 1);
        if !risca(&clip.name) || arma.is_empty() || arma.len() != pose.len() || pose.len() < 3 {
            return None;
        }
        // Em qual mão está: a mais próxima do meio da malha.
        let pontos = || arma[0].iter().enumerate().flat_map(|(g, m)| m.p.iter().enumerate().map(move |(i, p)| (g, i, *p)));
        let n = pontos().count();
        if n == 0 {
            return None;
        }
        let meio = pontos().map(|p| p.2).sum::<Vec3>() / n as f32;
        let osso = [Bone::WeaponR, Bone::WeaponL].into_iter().min_by(|a, b| { let d = |b: &Bone| pose[0][*b as usize].a.distance(meio); d(a).total_cmp(&d(b)) })?;
        // Ponta: o vértice mais longe da mão, de preferência para o lado da lâmina.
        let m0 = pose[0][osso as usize];
        let nota = |p: Vec3| { let l = m0.r.inverse() * (p - m0.a); l.length() * if l.y > 0.0 { 1.0 } else { 0.33 } };
        let (g, i, ponta) = pontos().max_by(|a, b| nota(a.2).total_cmp(&nota(b.2)))?;
        // Escudo e livro são tão largos quanto compridos: não cortam. A cabeça da picareta também é larga, mas ela tem
        // cabo, e a medida da arma já disse isso.
        let comp = ponta.distance(m0.a);
        let eixo = (ponta - m0.a).normalize_or(Vec3::Y);
        let largo = pontos().map(|p| (p.2 - m0.a).reject_from_normalized(eixo).length()).fold(0.0, f32::max);
        if medida.is_none() && largo > comp * 0.72 {
            return None;
        }
        let fio: Vec<(Vec3, Vec3)> = pose
            .iter()
            .zip(arma)
            .map(|(p, a)| {
                let (m, v) = (&p[osso as usize], a.get(g).and_then(|m| m.p.get(i)).copied().unwrap_or(p[osso as usize].b));
                (m.a, medida.map_or(v, |k| k.no_eixo(m, v)))
            })
            .collect();
        // Só depois da preparação, que é o quadro mais demorado antes do golpe.
        let antes = (0..hit).max_by_key(|&k| clip.frames[k].ms).unwrap_or(0);
        let ms: Vec<u32> = clip.frames.iter().map(|q| q.ms).collect();
        let arcos = arcos(&fio, &ms, antes, hit, fim, comp);
        Some(Rastro { fio, ms, antes, hit, fim, comp, osso, pancada, arcos })
    }

    /// O mesmo rastro com o golpe girado em volta da mão.
    pub fn girar(&self, q: Quat) -> Rastro {
        let fio: Vec<(Vec3, Vec3)> = self.fio.iter().map(|&(m, p)| (m, m + q * (p - m))).collect();
        Rastro { arcos: arcos(&fio, &self.ms, self.antes, self.hit, self.fim, self.comp), fio, ms: self.ms.clone(), ..*self }
    }

    /// Todos os pontos do rastro, para o enquadramento.
    pub fn pontos(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.arcos.iter().flatten().flat_map(|a| a.fios.iter().map(|p| p.1))
    }

    /// Quanto o rastro ocupa nos quadros de contato, em pixels, visto de frente.
    pub fn area(&self) -> f32 {
        self.no_contato().filter_map(|f| self.arcos[f].as_ref()).map(|a| a.fios.windows(2).map(|w| {
            let ((b0, p0), (b1, p1)) = (w[0], w[1]);
            ((p0 - b0).cross(b1 - b0).length() + (p1 - p0).cross(b1 - p0).length()) * 0.5
        }).sum::<f32>()).sum()
    }

    /// Quadros em que o rastro está inteiro, em volta do contato. Vazio na estocada, que não varre área.
    pub fn no_contato(&self) -> impl Iterator<Item = usize> + '_ {
        (self.hit.saturating_sub(1)..=self.hit + 1).filter(|&f| self.arcos.get(f).is_some_and(|a| a.as_ref().is_some_and(|a| !a.some && a.reta == 0.0)))
    }

    /// O rastro do quadro `f` numa camada própria e a profundidade de cada pixel dela.
    pub fn desenhar(&self, f: usize, cam: Mat3, t: &Tela, rampa: &[u8]) -> Option<(Sprite, Vec<f32>)> {
        let a = self.arcos.get(f)?.as_ref()?;
        let na_tela = |p: Vec3| { let c = cam * p; ([c.x + t.ox, t.oy - c.y], c.z) };
        if self.pancada && a.some {
            return None;
        }
        let r = if a.some { &rampa[..rampa.len().div_ceil(2)] } else { rampa };
        let (s, mut z) = if a.reta > 0.0 {
            let (de, ate) = (na_tela(a.fios[0].0), na_tela(a.fios[0].1));
            // Estocada na direção de quem olha: o risco viraria uma bola na ponta da arma.
            if (de.0[0] - ate.0[0]).hypot(de.0[1] - ate.0[1]) < a.reta * 5.0 {
                return None;
            }
            pf_vfx::risco_com_fundo(t.w, t.h, r, de, ate, a.reta)?
        } else {
            let (tr, z): (Vec<_>, Vec<_>) = a.fios.iter().map(|&(b, p)| { let (b, p) = (na_tela(b), na_tela(p)); ((b.0, p.0), [b.1, p.1]) }).unzip();
            if self.pancada { pf_vfx::whoosh_com_fundo(t.w, t.h, r, &tr, &z)? } else { pf_vfx::slash_com_fundo(t.w, t.h, r, &tr, &z)? }
        };
        // O fim de um arco curto é um risquinho solto ao lado da arma.
        if a.some && (s.px.iter().filter(|&&p| p != 0).count() as f32) < self.comp * 0.9 {
            return None;
        }
        if a.some {
            z.fill(f32::MIN);
        }
        Some((s, z))
    }
}

/// Tira do rastro o que cairia sobre a cabeça, que nunca é coberta, e as migalhas que sobram dele. `vence`: onde ele
/// aparece por cima do desenho.
pub fn limpar((r, _): &mut (Sprite, Vec<f32>), cabeca: &dyn Fn(usize) -> bool, vence: &dyn Fn(usize) -> bool) {
    let (w, h) = (r.w as i32, r.h as i32);
    let mut dentro: Vec<bool> = (0..r.px.len()).map(|i| {
        if r.px[i] != 0 && cabeca(i) {
            r.px[i] = 0;
        }
        r.px[i] != 0 && vence(i)
    }).collect();
    let mut grupos: Vec<Vec<usize>> = vec![];
    for i in 0..r.px.len() {
        if !dentro[i] {
            continue;
        }
        dentro[i] = false;
        let (mut g, mut n) = (vec![i], 0);
        while n < g.len() {
            let (x, y) = ((g[n] % r.w) as i32, (g[n] / r.w) as i32);
            for (dx, dy) in pf_core::N8 {
                let (a, b) = (x + dx, y + dy);
                if a >= 0 && b >= 0 && a < w && b < h && std::mem::take(&mut dentro[(b * w + a) as usize]) {
                    g.push((b * w + a) as usize);
                }
            }
            n += 1;
        }
        grupos.push(g);
    }
    // O rabo que reaparece do outro lado da cabeça também é migalha.
    let maior = grupos.iter().map(Vec::len).max().unwrap_or(0);
    for g in grupos.iter().filter(|g| g.len() < 6.max(maior / 5)) {
        g.iter().for_each(|&i| r.px[i] = 0);
    }
}

/// Põe o rastro no quadro onde nada está na frente dele e devolve os pixels que mudaram. A arma (`arma`)
/// fica sempre por cima do próprio rastro.
pub fn compor(s: &mut Sprite, fundo: &mut [f32], (r, z): &(Sprite, Vec<f32>), arma: &dyn Fn(usize) -> bool) -> Vec<usize> {
    let v: Vec<usize> = (0..s.px.len()).filter(|&i| r.px[i] != 0 && (s.px[i] == 0 || z[i] > fundo[i]) && !arma(i)).collect();
    for &i in &v {
        s.px[i] = r.px[i];
        fundo[i] = z[i];
    }
    v
}

fn arcos(fio: &[(Vec3, Vec3)], ms: &[u32], antes: usize, hit: usize, fim: usize, comp: f32) -> Vec<Option<Arco>> {
    let anda = |k: usize| fio[k].1.distance(fio[k - 1].1);
    let dir = |k: usize| (fio[k].1 - fio[k].0).normalize_or(Vec3::Y);
    let salto = fio[hit].1 - fio[antes].1;
    if estocada([dir(antes), dir(hit)], salto) {
        // Fino e comprido: largo, o risco vira uma bola na ponta da arma. Nasce atrás dela, porque o fim da lâmina
        // afina até não cobrir pixel nenhum e deixaria um vão.
        let (meia, d) = ((comp * 0.036).clamp(1.3, 2.2), dir(hit) * (comp * 0.12).max(12.0).min(comp * 0.6));
        return (0..fio.len())
            .map(|f| match f as i32 - hit as i32 {
                // Sai da ponta para a frente: por cima da lâmina, o risco a engrossa e tapa os dentes do tridente.
                0 => Some(Arco { fios: vec![(fio[f].1 - d, fio[f].1 + salto * 0.70)], reta: meia, some: false }),
                1 => Some(Arco { fios: vec![(fio[hit].1 + salto * 0.25, fio[hit].1 + salto * 0.75)], reta: meia * 0.7, some: true }),
                _ => None,
            })
            .collect();
    }
    // Meia-lua: só nos quadros velozes em torno do contato, um movimento rápido que se lê de uma vez.
    let vel = |k: usize| anda(k) / ms[k - 1].max(1) as f32;
    let fim = fim.min(fio.len() - 1);
    let pico = (antes + 1..=fim).map(vel).fold(0.0, f32::max);
    let rapido = |k: usize| k > antes && k <= fim && anda(k) > comp * 0.35 && (vel(k) >= pico * 0.7 || k == hit);
    (0..fio.len()).map(|f| arco(fio, f, &rapido)).collect()
}

fn arco(fio: &[(Vec3, Vec3)], f: usize, rapido: &dyn Fn(usize) -> bool) -> Option<Arco> {
    let entre = |k0: usize, k1: usize, de: f32| -> Vec<(Vec3, Vec3)> {
        let risco = |mao: Vec3, v: Vec3| (mao + v * DE, mao + v);
        let mut v = vec![];
        for k in k0..k1 {
            let ((m0, p0), (m1, p1)) = (fio[k], fio[k + 1]);
            let (d0, d1) = (p0 - m0, p1 - m1);
            let giro = Quat::from_rotation_arc(d0.normalize_or(Vec3::Y), d1.normalize_or(Vec3::Y));
            for q in 0..PASSOS {
                let t = q as f32 / PASSOS as f32;
                let l = d0.length() + (d1.length() - d0.length()) * t;
                v.push(risco(m0.lerp(m1, t), Quat::IDENTITY.slerp(giro, t) * d0.normalize_or(Vec3::Y) * l));
            }
        }
        v.push(risco(fio[k1].0, fio[k1].1 - fio[k1].0));
        let corte = (v.len() as f32 * de) as usize;
        v.split_off(corte.min(v.len() - 2))
    };
    if rapido(f) {
        // O arco conta o caminho desde dois quadros antes.
        Some(Arco { fios: entre(f.saturating_sub(2), f, 0.0), reta: 0.0, some: false })
    } else if f >= 2 && rapido(f - 1) {
        // Desfaz-se: só a parte nova, em tons baixos, atrás do personagem. Ainda encosta na arma se ela segue em frente;
        // se já voltou ou parou, fica onde ela passou.
        let segue = (fio[f].1 - fio[f - 1].1).dot(fio[f - 1].1 - fio[f - 2].1) > 0.0;
        Some(Arco { fios: if segue { entre(f.saturating_sub(3), f, 0.52) } else { entre(f.saturating_sub(3), f - 1, 0.45) }, reta: 0.0, some: true })
    } else {
        None
    }
}
