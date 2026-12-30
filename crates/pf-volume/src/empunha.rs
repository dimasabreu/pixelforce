//! A arma na mão, legível em toda direção. A pose 3D é uma só, e a mesma lâmina que se lê de frente some de
//! perfil, atrás do corpo, ou corta o rosto. Quem desenha sprite de 8 direções resolve isso no punho, e aqui
//! também: a lâmina mostra sempre o lado chato para a câmera e, só na direção em que a arma some ou tapa o
//! rosto, o punho se inclina o mínimo que resolve. Corpo e braço não mudam.
//!
//! O fio acompanha o olhar: em espada curva, machado, foice e alabarda, o lado que corta aponta para onde o
//! personagem olha, como numa bússola na tela (S embaixo, E à direita, N em cima). Só do arranco do golpe ao contato
//! ele vai na frente do movimento; ao erguer a arma e ao voltar, vale o olhar.
//!
//! Arco, arma de fogo e besta seguem a mesma regra, cada um com a sua frente (ver `Aponta`). No arco é a madeira: à
//! espera ele fica deitado, com ela para fora e para baixo e a corda do lado do corpo. Na de fogo é o cano, com o
//! gatilho para baixo.

use crate::malha::{Grade, Osso, Pose};
use crate::modelo::{Aponta, Segura};
use crate::pintar::{varrer, Quadro, Tela, VAZIO};
use crate::rastro::Rastro;
use glam::{Mat3, Quat, Vec3};
use pf_motion::{Bone, Clip};
use std::sync::Arc;

/// Subpixels por lado na medida do que se vê da arma.
const SS: usize = 2;
/// Parte da arma que precisa aparecer, com o corpo parado, para o punho ficar como está.
const LEGIVEL: f32 = 0.72;
/// Parte do comprimento que precisa ficar de través para a câmera.
const DE_LADO: f32 = 0.80;
/// Quanto o fio precisa apontar para onde o personagem olha: 1 = em cheio, 0 = de través.
const NO_RUMO: f32 = 0.55;
/// Quanto o fio pode apontar para trás do olhar sem incomodar, e quanto custa rolar o punho: sem isto a lâmina ficaria
/// trocando de lado no meio do golpe.
const FOLGA: f32 = 0.2;
const ROLAR: f32 = 0.4;

/// Uma arma medida na própria malha, no referencial da mão que a segura.
#[derive(Clone, Debug)]
pub struct Arma {
    pub osso: Bone,
    /// Da mão para a ponta mais distante.
    eixo: Vec3,
    /// Lado largo da lâmina, do cabo para o fio. `None`: redonda como um cajado liso.
    fio: Option<Vec3>,
    /// Só um dos lados corta: ele aponta para onde o personagem olha e vai na frente do golpe.
    um_fio: bool,
    /// Cabo comprido, que desce da mão quase tanto quanto sobe: foice, alabarda.
    haste: bool,
    aponta: Aponta,
    duas_maos: bool,
    comp: f32,
    /// Do ponto da arma mais distante até a mão, para qualquer lado.
    alcance: f32,
}

/// Mudança de pose da arma num quadro, numa direção.
#[derive(Clone, Copy, Debug)]
pub struct Jeito {
    a: Vec3,
    r: Quat,
    d: Vec3,
    /// Giro das normais: a face da lâmina recebe a luz de frente em toda direção, senão o mesmo aço sai claro
    /// de um lado e quase preto do outro.
    n: Quat,
}
impl Jeito {
    pub fn em(&self, p: Vec3) -> Vec3 {
        self.a + self.r * (p - self.a) + self.d
    }
    /// `pende`: linha solta, que só acompanha o lugar de onde nasce.
    pub fn grade(&self, g: &Grade, pende: bool) -> Grade {
        let mut g = g.clone();
        if pende {
            let raiz = g.p[..g.nu.clamp(1, g.p.len())].iter().copied().sum::<Vec3>() / g.nu.clamp(1, g.p.len()) as f32;
            let anda = self.em(raiz) - raiz;
            g.p.iter_mut().for_each(|p| *p += anda);
            return g;
        }
        g.p.iter_mut().for_each(|p| *p = self.em(*p));
        g.n.iter_mut().for_each(|n| *n = self.n * *n);
        g
    }
}

/// O corpo visto de uma direção, sem a arma.
pub struct Corpo {
    pub q: Quadro,
    pub tela: Tela,
    /// Pixels da cabeça e do que ela veste.
    pub cabeca: Vec<bool>,
    /// Pixels do rosto: olhos, nariz e boca. Vazio quando ele não está virado para cá.
    cara: Vec<bool>,
    /// Quantos são os da cabeça e os do rosto, em subpixels.
    area: [f32; 2],
}
impl Corpo {
    /// `rosto`: meio dele na tela e o raio, no desenho ou na malha.
    pub fn novo(q: Quadro, tela: Tela, cabeca: Vec<bool>, rosto: Option<([f32; 2], f32)>) -> Corpo {
        let cara: Vec<bool> = match rosto {
            Some((m, r)) => (0..cabeca.len()).map(|i| cabeca[i] && ((i % tela.w) as f32 + 0.5 - m[0]).hypot((i / tela.w) as f32 + 0.5 - m[1]) < r).collect(),
            None => vec![false; cabeca.len()],
        };
        let mut c = Corpo { q, tela, area: [1.0; 2], cabeca, cara };
        c.area = [&c.cabeca, &c.cara].map(|l| (0..l.len()).filter(|&i| l[i] && c.cheio(i)).count().max(1) as f32 * (SS * SS) as f32);
        c
    }
    /// Quanto custa o que a arma cobre: cabelo e elmo, pouco; os olhos e a boca, muito.
    fn tapa(&self, n: &Visto) -> f32 {
        1.2 * n.cabeca / self.area[0] + 2.8 * n.cara / self.area[1]
    }
    fn cheio(&self, i: usize) -> bool {
        self.q.dono[i] != VAZIO && self.q.sprite.px[i] != 0
    }
}

/// O que se vê da arma numa pose, em subpixels: no total, à vista, sobre a cabeça, sobre o rosto, fora da silhueta e
/// em quantos pedaços.
#[derive(Clone, Copy, Default)]
struct Visto {
    total: f32,
    vista: f32,
    cabeca: f32,
    cara: f32,
    fora: f32,
    pedacos: f32,
}

/// Tela com folga para a arma em qualquer posição em volta da mão.
pub fn tela<'a>(corpo: impl Iterator<Item = &'a Grade>, cam: Mat3, arma: &Arma, mao: &Osso, cabeca: Vec3, raio: f32) -> Tela {
    let (m, r) = (cam * mao.a, Vec3::splat(arma.alcance * 1.1 + 4.0));
    let (mut lo, mut hi) = ((m - r).min(cabeca - Vec3::splat(raio)), (m + r).max(cabeca + Vec3::splat(raio)));
    for p in corpo.flat_map(|g| &g.p) {
        let c = cam * *p;
        (lo, hi) = (lo.min(c), hi.max(c));
    }
    let (ox, oy) = ((-lo.x).ceil() + 3.0, hi.y.ceil() + 3.0);
    Tela { w: (hi.x + ox).ceil() as usize + 3, h: (oy - lo.y).ceil() as usize + 3, ox, oy }
}

/// Triângulos de várias malhas numa só.
fn juntar(malhas: &[&Grade]) -> Grade {
    let (mut p, mut t): (Vec<Vec3>, Vec<[u32; 3]>) = (vec![], vec![]);
    for g in malhas {
        let k = p.len() as u32;
        p.extend(&g.p);
        if let Some(l) = &g.tri {
            t.extend(l.iter().map(|t| t.map(|i| i + k)));
            continue;
        }
        let mu = if g.volta { g.nu } else { g.nu.saturating_sub(1) };
        for v in 0..g.nv.saturating_sub(1) {
            for u in 0..mu {
                let (a, b) = ((v * g.nu + u) as u32 + k, (v * g.nu + (u + 1) % g.nu) as u32 + k);
                let n = g.nu as u32;
                t.extend([[a, b, a + n], [b, b + n, a + n]]);
            }
        }
    }
    Grade { forma: 0, nu: 0, nv: 0, volta: false, p, l: vec![], n: vec![], dois_lados: true, tri: Some(Arc::new(t)), cor: None }
}

impl Arma {
    /// Mede a arma que está em `osso`. `None` quando não é uma arma: escudo e livro são tão largos quanto
    /// compridos e ficam como estão. `vira` é o que a pose escreveu: `Some(true)` vale para qualquer largura.
    pub fn nova(osso: Bone, mao: &Osso, malhas: &[&Grade], seg: Option<&Segura>) -> Option<Arma> {
        let (vira, aponta) = seg.map_or((None, Aponta::Fio), |s| (s.vira, s.aponta));
        if vira == Some(false) {
            return None;
        }
        let g = juntar(malhas);
        let l: Vec<Vec3> = g.p.iter().map(|p| mao.r.inverse() * (*p - mao.a)).collect();
        if l.is_empty() {
            return None;
        }
        let caixa = |e: Vec3| l.iter().map(|p| p.dot(e)).fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)));
        // Arma feita para a mão fica ao longo de Y; a que não estiver segue o ponto mais distante.
        let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|e| { let (a, b) = caixa(e); b - a });
        let eixo = if y >= x.max(z) { Vec3::Y } else { l.iter().copied().max_by(|a, b| a.length().total_cmp(&b.length()))?.normalize_or(Vec3::Y) };
        let (a, b) = caixa(eixo);
        // Haste comprida tem mais cabo abaixo da mão do que ponta acima dela: só o que mal passa da mão está virado.
        let virada = -a > b * if eixo == Vec3::Y { 3.0 } else { 1.0 };
        let eixo = if virada { -eixo } else { eixo };
        let (a, b) = if virada { (-b, -a) } else { (a, b) };
        let (e1, e2) = { let x = if eixo.x.abs() < 0.8 { Vec3::X } else { Vec3::Z }; let x = (x - eixo * x.dot(eixo)).normalize(); (x, eixo.cross(x)) };
        // Para que lado a arma é larga. As partes finas, como o cabo, quase não opinam.
        let (mut xx, mut zz, mut xz, mut desvio, mut massa) = (0.0f32, 0.0f32, 0.0f32, Vec3::ZERO, 0.0f32);
        for t in g.tri.iter().flat_map(|t| t.iter()) {
            let [p, q, r] = t.map(|i| l[i as usize]);
            let c = (p + q + r) / 3.0;
            let (u, v) = (c.dot(e1), c.dot(e2));
            let area = (q - p).cross(r - p).length();
            let k = area * (u * u + v * v);
            (xx, zz, xz) = (xx + k * u * u, zz + k * v * v, xz + k * u * v);
            desvio += (e1 * u + e2 * v) * area;
            massa += area;
        }
        let meio = (xx + zz) * 0.5;
        let raiz = (((xx - zz) * 0.5).powi(2) + xz * xz).sqrt();
        let chata = meio > 0.0 && (meio + raiz) > 1.8 * (meio - raiz).max(1e-9);
        let an = 0.5 * (2.0 * xz).atan2(xx - zz);
        let mut largo = e1 * an.cos() + e2 * an.sin();
        let (la, lb) = caixa(largo);
        let (alto, larg) = ((b - a).max(1e-3), lb - la);
        if vira.is_none() && (larg > alto * 0.7 || ((a + b).abs() < alto * 0.3 && larg > alto * 0.42)) {
            return None;
        }
        // O fio: em lâmina curva, a barriga; em machado e foice, o lado para onde a lâmina sai do cabo. Na lâmina curva
        // nada vai mais longe para o lado do que a própria ponta; na foice, a lâmina toda vai.
        let ponta = l.iter().copied().max_by(|p, q| p.dot(eixo).total_cmp(&q.dot(eixo)))?.dot(largo);
        let sai = desvio.dot(largo) / massa.max(1e-6);
        let curva = (0.04..0.25).contains(&(ponta.abs() / alto)) && if ponta < 0.0 { -la } else { lb } < ponta.abs() * 1.35;
        let (lado, um_fio) = if curva { (-ponta, true) } else { (sai, sai.abs() > larg * 0.06) };
        if lado < 0.0 {
            largo = -largo;
        }
        // Feitas para a mão com +Y na ponta: +Z é a frente do arco e o gatilho da arma de fogo; X, o vão da besta.
        let fio = match aponta {
            Aponta::Fio => chata.then_some(largo),
            Aponta::Arco | Aponta::Cano => Some(Vec3::Z),
            Aponta::Besta => Some(Vec3::X),
        };
        let (eixo, um_fio) = if aponta.e_fio() { (eixo, um_fio) } else { (Vec3::Y, false) };
        Some(Arma { osso, eixo, fio, um_fio, aponta, duas_maos: seg.is_some_and(|s| s.outra.is_some()), haste: -a > b * 0.6, comp: b, alcance: l.iter().map(|p| p.length()).fold(0.0, f32::max) })
    }

    /// Ponto do eixo à mesma distância da mão que `p`: a ponta sem depender de para que lado está o fio.
    pub fn no_eixo(&self, mao: &Osso, p: Vec3) -> Vec3 {
        let e = mao.r * self.eixo;
        mao.a + e * (p - mao.a).dot(e)
    }

    /// A ponta da arma na pose `mao`.
    pub fn ponta(&self, mao: &Osso) -> Vec3 {
        mao.a + mao.r * self.eixo * self.comp
    }

    /// Quanto do comprimento da arma se vê: 1 = de lado, 0 = apontada para a câmera.
    fn de_lado(&self, r: Quat, cam: Mat3) -> f32 {
        let u = cam * (r * self.eixo);
        u.x.hypot(u.y)
    }

    /// Quanto, e para que lado da arma, fica o rumo do olhar na tela: positivo à direita de quem olha da mão para a
    /// ponta. Perto de 0 a arma aponta no próprio rumo, e nenhum dos lados olha para lá. `frente`: para onde ele olha.
    fn rumo(&self, r: Quat, cam: Mat3, frente: Vec3) -> f32 {
        let (u, z) = (cam * (r * self.eixo), cam * frente);
        let n = (u.x.hypot(u.y) * z.x.hypot(z.z)).max(1e-3);
        (z.x * u.y + z.z * u.x) / n
    }

    /// Lado da tela em que o fio está: 1 à direita de quem olha da mão para a ponta, −1 à esquerda.
    fn lado(&self, r: Quat, cam: Mat3) -> f32 {
        match self.aponta {
            Aponta::Fio => {}
            // O que é de baixo fica embaixo.
            Aponta::Arco | Aponta::Cano => return if (cam * (r * self.eixo)).x < 0.0 { -1.0 } else { 1.0 },
            Aponta::Besta => return -1.0, // vista de cima
        }
        let mut k = self.rumo(r, cam, Vec3::Z);
        // De frente e de costas, com a arma em pé, os dois lados valem o mesmo: fica o de fora do corpo.
        if olha_no_eixo(cam) && k.abs() < if self.haste { 0.6 } else { 0.15 } {
            let (u, f) = (cam * (r * self.eixo), cam * if self.osso == Bone::WeaponL { Vec3::X } else { Vec3::NEG_X });
            k = f.x * u.y - f.y * u.x;
        }
        if k < 0.0 { -1.0 } else { 1.0 }
    }

    /// Quanto falta para o fio apontar para onde o personagem olha. Foice e alabarda mostram a lâmina com o cabo em pé:
    /// de frente e de costas elas não precisam se inclinar.
    fn fora_do_rumo(&self, r: Quat, cam: Mat3) -> f32 {
        if !self.um_fio || (self.haste && olha_no_eixo(cam)) { 0.0 } else { (NO_RUMO - self.rumo(r, cam, Vec3::Z).abs()).max(0.0) }
    }

    /// Gira a arma em volta de si até o lado chato ficar de frente para a câmera.
    fn encarar(&self, r: Quat, cam: Mat3, lado: f32) -> Quat {
        let Some(f) = self.fio else { return r };
        let u = cam * (r * self.eixo);
        let t = (u.x * u.x + u.y * u.y).sqrt();
        if t < 0.2 {
            return r; // apontada para a câmera
        }
        let w = cam.transpose() * (Vec3::new(u.y, -u.x, 0.0) * (lado / t));
        let e = r * self.eixo;
        Quat::from_mat3(&(Mat3::from_cols(e, w, e.cross(w)) * Mat3::from_cols(self.eixo, f, self.eixo.cross(f)).transpose())).normalize()
    }

    /// A arma como ela é vista, só para a luz: com o eixo no plano da tela.
    fn de_frente(&self, r: Quat, cam: Mat3) -> Quat {
        let u = cam * (r * self.eixo);
        let t = Vec3::new(u.x, u.y, 0.0);
        if t.length() < 0.2 { r } else { Quat::from_rotation_arc((r * self.eixo).normalize(), (cam.transpose() * t).normalize()) * r }
    }

    fn jeito(&self, mao: &Osso, r: Quat, cam: Mat3, pontos: &mut dyn Iterator<Item = Vec3>) -> Jeito {
        let mut j = Jeito { a: mao.a, r: r * mao.r.inverse(), d: Vec3::ZERO, n: self.de_frente(r, cam) * mao.r.inverse() };
        // Não fura o chão: escorrega pela mão ou, deitada, sobe.
        let baixo = pontos.map(|p| j.em(p).y).fold(f32::MAX, f32::min);
        if baixo < 0.3 {
            let (e, sobe) = (r * self.eixo, 0.3 - baixo);
            j.d = if e.y.abs() > 0.35 { e * e.y.signum() * (sobe / e.y.abs()).min(self.comp * 0.45) } else { Vec3::Y * sobe };
        }
        j
    }

    /// Mede a arma `g` (malha única, na pose de `mao`) depois de girada para `r`.
    fn ver(&self, g: &Grade, mao: &Osso, r: Quat, cam: Mat3, c: &Corpo, zb: &mut Vec<f32>) -> Visto {
        let (w, h) = (c.tela.w * SS, c.tela.h * SS);
        zb.resize(w * h, f32::MIN);
        let j = self.jeito(mao, r, cam, &mut g.p.iter().copied());
        let q: Vec<Vec3> = g.p.iter().map(|&p| { let v = cam * j.em(p); Vec3::new((v.x + c.tela.ox) * SS as f32, (c.tela.oy - v.y) * SS as f32, v.z) }).collect();
        let mut postos = vec![];
        varrer(w, &[0, 0, w as i32 - 1, h as i32 - 1], &q, g, |i, z, _, _, _| {
            if zb[i] == f32::MIN {
                postos.push(i);
            }
            zb[i] = zb[i].max(z);
        });
        let mut n = Visto { total: postos.len() as f32, ..Default::default() };
        let mut vista = vec![];
        for &i in &postos {
            let k = i / w / SS * c.tela.w + i % w / SS;
            let corpo = c.cheio(k);
            if !corpo || zb[i] + 0.6 > c.q.z[k] {
                n.vista += 1.0;
                n.cabeca += (corpo && c.cabeca[k]) as u8 as f32;
                n.cara += (corpo && c.cara[k]) as u8 as f32;
                n.fora += !corpo as u8 as f32;
                vista.push(i);
            }
            zb[i] = f32::MIN;
        }
        // Pedaços à vista: arma partida pelo corpo se lê como duas coisas.
        vista.iter().for_each(|&i| zb[i] = 1.0);
        let mut pilha = vec![];
        for &i in &vista {
            if zb[i] != 1.0 {
                continue;
            }
            let mut px = 0;
            zb[i] = 2.0;
            pilha.push(i);
            while let Some(k) = pilha.pop() {
                px += 1;
                let (x, y) = ((k % w) as i32, (k / w) as i32);
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1), (2, 0), (-2, 0), (0, 2), (0, -2)] {
                    let (a, b) = (x + dx, y + dy);
                    if a >= 0 && b >= 0 && a < w as i32 && b < h as i32 && zb[b as usize * w + a as usize] == 1.0 {
                        zb[b as usize * w + a as usize] = 2.0;
                        pilha.push(b as usize * w + a as usize);
                    }
                }
            }
            n.pedacos += (px as f32 > vista.len() as f32 * 0.12) as u8 as f32;
        }
        vista.iter().for_each(|&i| zb[i] = f32::MIN);
        n
    }

    /// Parte do rosto que a arma, no jeito `j`, tapa.
    pub fn tapa_o_rosto(&self, j: &Jeito, mao: &Osso, malhas: &[&Grade], cam: Mat3, c: &Corpo) -> f32 {
        self.ver(&juntar(malhas), mao, j.r * mao.r, cam, c, &mut vec![]).cara / c.area[1]
    }

    /// Subpixels da arma inteira: em pé na tela, com o lado chato para a câmera e sem nada na frente.
    fn cheia(&self, g: &Grade, mao: &Osso) -> f32 {
        let lado = (self.alcance * 2.0) as usize + 8;
        // Longe do chão, para não escorregar pela mão.
        let nada = Corpo::novo(
            Quadro { sprite: pf_core::Sprite::new(lado, lado), z: vec![f32::MIN; lado * lado], dono: vec![VAZIO; lado * lado] },
            Tela { w: lado, h: lado, ox: lado as f32 * 0.5, oy: lado as f32 * 0.5 + 1000.0 },
            vec![false; lado * lado],
            None,
        );
        let g = Grade { p: g.p.iter().map(|p| mao.r.inverse() * (*p - mao.a)).collect(), ..g.clone() };
        let solta = Osso { a: Vec3::ZERO, b: Vec3::Y, r: Quat::IDENTITY };
        let r = self.encarar(Quat::from_rotation_arc(self.eixo, Vec3::Y), Mat3::IDENTITY, 1.0);
        let q = Grade { p: g.p.iter().map(|p| *p + Vec3::Y * 1000.0).collect(), ..g };
        let longe = Osso { a: solta.a + Vec3::Y * 1000.0, ..solta };
        self.ver(&q, &longe, r, Mat3::IDENTITY, &nada, &mut vec![]).total.max(1.0)
    }

    /// Quanto o punho gira, no referencial da arma, para ela se ler com o corpo parado. `ante`: para onde aponta o
    /// antebraço.
    fn punho(&self, mao: &Osso, ante: Vec3, g: &Grade, cam: Mat3, c: &Corpo) -> Quat {
        let mut zb = vec![];
        // O que diz que arma é está da mão para a ponta: o cabo que desce não conta.
        let ponta = |t: &[u32; 3]| t.iter().map(|&i| (mao.r.inverse() * (g.p[i as usize] - mao.a)).dot(self.eixo)).sum::<f32>() > 0.0;
        let g = &Grade { tri: g.tri.as_ref().map(|l| Arc::new(l.iter().copied().filter(ponta).collect())), ..g.clone() };
        let tudo = self.cheia(g, mao);
        let mut ver = |r: Quat| self.ver(g, mao, self.encarar(r, cam, self.lado(r, cam)), cam, c, &mut zb);
        let nota = |n: &Visto, graus: f32, r: Quat| -> f32 {
            let desce = ((r * self.eixo).y + 0.25).min(0.0) * -0.3;
            let g = graus / 90.0;
            // Apontada para quem olha, a arma é um borrão, por mais que se veja dela.
            let curta = 1.4 * (DE_LADO - self.de_lado(r, cam)).max(0.0);
            let torto = 1.2 * self.fora_do_rumo(r, cam);
            // Virada para trás de quem a segura. De costas, é às vezes o único jeito de uma arma curta aparecer.
            let tras = if rosto_a_vista(cam) { 0.8 } else { 0.3 } * (-(cam * (r * self.eixo)).x * (cam * Vec3::Z).x - 0.15).max(0.0);
            curta + torto + tras + (1.0 - (n.vista / tudo).min(1.0)) + c.tapa(n) + if self.um_fio { 0.15 } else { 0.35 } * (1.0 - n.fora / n.vista.max(1.0)) + 0.28 * g + 0.5 * g * g + 0.25 * (n.pedacos - 1.0).max(0.0) + desce
        };
        let n = ver(mao.r);
        if self.fora_do_rumo(mao.r, cam) <= 0.15 && self.de_lado(mao.r, cam) >= DE_LADO - 0.05 && n.vista / tudo >= LEGIVEL && c.tapa(&n) <= 0.09 && n.pedacos < 1.5 && n.fora >= n.vista * 0.35 {
            return Quat::IDENTITY;
        }
        let mut melhor = (nota(&n, 0.0, mao.r), Quat::IDENTITY);
        for (graus, q) in self.leque(mao.r, ante, &[15.0, 25.0, 35.0, 45.0, 55.0, 65.0, 75.0]) {
            let r = q * mao.r;
            let v = nota(&ver(r), graus, r);
            if v < melhor.0 - 1e-4 {
                melhor = (v, (mao.r.inverse() * r).normalize());
            }
        }
        melhor.1
    }

    /// Arco e arma de tiro à espera: a direção na tela sai de para onde ele olha, e a inclinação, da que mais se vê.
    fn de_tiro(&self, mao: &Osso, g: &Grade, cam: Mat3, c: &Corpo) -> Quat {
        let olha = cam * Vec3::Z;
        // De frente e de costas a arma sai para o lado de fora da mão; a comprida cruza o corpo para o outro.
        let fora = if (self.osso == Bone::WeaponL) != self.outro_lado() { Vec3::X } else { Vec3::NEG_X };
        let s = if olha_no_eixo(cam) { (cam * fora).x } else { olha.x }.signum();
        let ideal = match self.aponta {
            Aponta::Arco => 30.0,
            _ if !self.outro_lado() => -42.0 - 18.0 * olha.z,
            // De costas o cano aparece por cima do ombro.
            _ => -20.0 - if olha.z > 0.0 { 22.0 } else { 60.0 } * olha.z,
        };
        let (tudo, mut zb) = (self.cheia(g, mao), vec![]);
        let mut melhor = (f32::MAX, Quat::IDENTITY);
        for d in [0.0f32, -12.0, 12.0, -24.0, 24.0] {
            let a = (ideal + d).to_radians();
            let alvo = cam.transpose() * Vec3::new(s * a.cos(), a.sin(), 0.0);
            let r = Quat::from_rotation_arc((mao.r * self.eixo).normalize(), alvo) * mao.r;
            let n = self.ver(g, mao, self.encarar(r, cam, self.lado(r, cam)), cam, c, &mut zb);
            let v = 1.0 - (n.vista / tudo).min(1.0) + c.tapa(&n) + 0.25 * d.abs() / 24.0 + 0.2 * (n.pedacos - 1.0).max(0.0);
            if v < melhor.0 - 1e-4 {
                melhor = (v, (mao.r.inverse() * r).normalize());
            }
        }
        melhor.1
    }
    /// Nas diagonais de trás, o corpo tapa a mão que está do lado contrário ao olhar, e só o rabo da arma sobraria à
    /// vista: ela passa para a frente do corpo, onde a mão estaria com o braço cruzado.
    fn cruza(&self, repouso: &Pose, cam: Mat3) -> Vec3 {
        let olha = cam * Vec3::Z;
        if self.aponta.e_fio() || self.duas_maos || olha.z > -0.2 || olha_no_eixo(cam) {
            return Vec3::ZERO;
        }
        let x = |b: Bone| (cam * repouso[b as usize].a).x;
        let (s, largo) = (olha.x.signum(), repouso[Bone::ArmL as usize].a.distance(repouso[Bone::ArmR as usize].a));
        let falta = x(Bone::Hips) + s * largo * if self.aponta == Aponta::Arco { 0.35 } else { 0.6 } - x(self.osso);
        if falta * s > 0.0 { cam.transpose() * Vec3::X * falta } else { Vec3::ZERO }
    }
    /// Comprida, que se leva atravessada na frente do corpo com as duas mãos.
    fn outro_lado(&self) -> bool {
        self.duas_maos && self.aponta != Aponta::Arco
    }

    /// Giros em volta da mão que inclinam a arma `r` para todos os lados. Mão nenhuma a dobra para trás, por cima do
    /// próprio antebraço.
    fn leque(&self, r: Quat, ante: Vec3, graus: &[f32]) -> Vec<(f32, Quat)> {
        let e = r * self.eixo;
        let (a, b) = { let x = if e.x.abs() < 0.8 { Vec3::X } else { Vec3::Z }; let x = (x - e * x.dot(e)).normalize(); (x, e.cross(x)) };
        let limite = e.dot(ante).min(-0.45);
        (0..16)
            .flat_map(|k| { let t = k as f32 * std::f32::consts::TAU / 16.0; graus.iter().map(move |&g| (g, Quat::from_axis_angle(a * t.cos() + b * t.sin(), g.to_radians()))) })
            .filter(|(_, q)| (*q * e).dot(ante) >= limite)
            .collect()
    }

    /// A preparação é o quadro mais demorado do golpe: se nela a arma tapa o rosto, recua para o lado o mínimo que o
    /// mostra. `r`: a arma nesse quadro; `lado`: onde fica o fio.
    fn recuo(&self, mao: &Osso, ante: Vec3, r: Quat, lado: &dyn Fn(Quat) -> f32, g: &Grade, cam: Mat3, c: &Corpo) -> Quat {
        let (tudo, mut zb) = (self.cheia(g, mao), vec![]);
        let mut nota = |r: Quat, graus: f32| {
            let n = self.ver(g, mao, self.encarar(r, cam, lado(r)), cam, c, &mut zb);
            (0.8 * c.tapa(&n) + (1.0 - (n.vista / tudo).min(1.0)) + (DE_LADO - self.de_lado(r, cam)).max(0.0) + 0.5 * graus / 90.0 + 0.15 * (n.pedacos - 1.0).max(0.0), n.cara / c.area[1])
        };
        let (natural, cobre) = nota(r, 0.0);
        if cobre < 0.10 {
            return Quat::IDENTITY;
        }
        let mut melhor = (natural, Quat::IDENTITY);
        for (graus, q) in self.leque(r, ante, &[15.0, 25.0, 35.0, 45.0, 55.0]) {
            let v = nota(q * r, graus).0;
            if v < melhor.0 - 1e-4 {
                melhor = (v, q);
            }
        }
        melhor.1
    }

    /// Golpe que acontece atrás do próprio corpo não se lê: gira o movimento inteiro da arma em volta da mão até ele
    /// aparecer. Só nas direções em que quase nada dele se via. A estocada gira pouco: ela aponta para o alvo.
    fn golpe(&self, clip: &Clip, pose: &[Pose], malhas: &[Grade], cams: &[Mat3], corpo: &dyn Fn(Option<usize>) -> Corpo, rastro: Option<&Rastro>) -> Quat {
        let Some(hit) = clip.events.iter().find(|e| e.name == "golpe" || e.name == "projetil").map(|e| e.frame).filter(|&f| f > 0 && f + 1 < pose.len()) else { return Quat::IDENTITY };
        let preparo = (1..hit).max_by_key(|&k| clip.frames[k].ms).unwrap_or(hit);
        let mut chaves = vec![(hit, 3.0f32), (hit + 1, 1.5)];
        if preparo != hit {
            chaves.push((preparo, 1.5));
        }
        let o = self.osso as usize;
        let cenas: Vec<Corpo> = chaves.iter().map(|k| corpo(Some(k.0))).collect();
        let tudo = self.cheia(&malhas[hit], &pose[hit][o]);
        let soma: f32 = chaves.iter().map(|k| k.1).sum();
        let mut zb = vec![];
        let aponta = |f: usize| pose[f][o].r * self.eixo;
        let reto = crate::rastro::estocada([aponta(preparo), aponta(hit)], pose[hit][o].a + aponta(hit) * self.comp - pose[preparo][o].a - aponta(preparo) * self.comp);
        // Do rastro: parte que aparece, contra o que ele ocupa visto de frente.
        let area = rastro.map_or(0.0, |r| r.area());
        let varre = |giro: Quat| -> f32 {
            let Some(r) = rastro.filter(|_| area > 1.0).map(|r| { let mut r = r.girar(giro); r.pancada = false; r }) else { return 1.0 };
            let px: usize = r.no_contato().map(|f| {
                let feita = chaves.iter().position(|k| k.0 == f);
                let nova;
                let c = if let Some(k) = feita { &cenas[k] } else { nova = corpo(Some(f)); &nova };
                r.desenhar(f, cams[f], &c.tela, &[1, 2, 3, 4]).map_or(0, |(s, z)| (0..s.px.len()).filter(|&i| s.px[i] != 0 && (!c.cheio(i) || (!c.cabeca[i] && z[i] > c.q.z[i]))).count())
            }).sum();
            (px as f32 / area / 0.55).min(1.0)
        };
        // Visível no golpe inteiro e no contato, e quanto cobre do rosto.
        let mut ver = |giro: Quat| -> (f32, f32, f32) {
            let (mut vis, mut cara, mut contato) = (0.0, 0.0, 0.0);
            for (&(f, peso), c) in chaves.iter().zip(&cenas) {
                let r = giro * pose[f][o].r;
                let n = self.ver(&malhas[f], &pose[f][o], self.encarar(r, cams[f], self.lado(r, cams[f])), cams[f], c, &mut zb);
                let v = (n.vista / tudo).min(1.0);
                vis += peso * v / soma;
                contato = if f == hit { v } else { contato };
                cara += peso * c.tapa(&n) / soma;
            }
            (vis, contato, cara)
        };
        let natural = ver(Quat::IDENTITY);
        let risca = varre(Quat::IDENTITY);
        if if reto { natural.1 >= 0.24 } else { natural.0 >= 0.42 && natural.1 >= 0.36 && risca >= 0.45 && natural.2 < 0.25 } {
            return Quat::IDENTITY;
        }
        let mut melhor = ((natural.0 + natural.1) * 0.5 + 0.4 * risca - 0.7 * natural.2 + 0.10, Quat::IDENTITY);
        for sobe in [0.0f32, 25.0] {
            for graus in [-75.0f32, -60.0, -45.0, -30.0, -15.0, 0.0, 15.0, 30.0, 45.0, 60.0, 75.0] {
                if reto && graus.abs() > 30.0 {
                    continue;
                }
                // Em volta da vertical e, para erguer, em volta do lado do corpo.
                let q = Quat::from_rotation_y(graus.to_radians()) * Quat::from_rotation_x(-sobe.to_radians());
                let (vis, contato, cara) = ver(q);
                let v = (vis + contato) * 0.5 + 0.4 * varre(q) - 0.7 * cara - 0.22 * (graus.abs() + sobe) / 90.0;
                if v > melhor.0 {
                    melhor = (v, q);
                }
            }
        }
        melhor.1
    }

    /// Quanto o arco se deita em volta da flecha, em graus. Em pé, de frente, ele é uma vara no meio do rosto, e de
    /// costas some atrás da cabeça; quem caça o inclina, e o desenho escolhe para que lado e quanto.
    fn deitar(&self, clip: &Clip, pose: &[Pose], malhas: &[Grade], cams: &[Mat3], corpo: &dyn Fn(Option<usize>) -> Corpo) -> f32 {
        let Some(hit) = clip.events.iter().find(|e| e.name == "projetil").map(|e| e.frame).filter(|&f| f > 1 && f + 1 < pose.len()) else { return 0.0 };
        let o = self.osso as usize;
        let mira = (1..hit).max_by_key(|&k| clip.frames[k].ms).unwrap_or(hit);
        let tudo = self.cheia(&malhas[hit], &pose[hit][o]);
        let mut zb = vec![];
        let cenas = [mira, hit].map(|f| (f, corpo(Some(f))));
        let mut nota = |graus: f32| -> f32 {
            cenas.iter().map(|(f, c)| {
                let r = self.em_volta(&pose[*f], graus) * pose[*f][o].r;
                let n = self.ver(&malhas[*f], &pose[*f][o], r, cams[*f], c, &mut zb);
                (n.vista / tudo).min(1.0) - if rosto_a_vista(cams[*f]) { 2.5 } else { 0.3 } * n.cabeca / c.area[0]
            }).sum::<f32>() * 0.5 - 0.10 * graus.abs() / 40.0
        };
        // De costas, só o que passa do ombro diz que há um arco.
        let opcoes: &[f32] = if (cams[hit] * Vec3::Z).z < -0.85 { &[-38.0, 38.0] } else { &[0.0, -14.0, -26.0, -38.0, 14.0, 26.0, 38.0] };
        opcoes.iter().map(|&g| (nota(g), g)).fold((f32::MIN, 0.0), |a, b| if b.0 > a.0 + 0.01 { b } else { a }).1
    }

    /// Giro do arco em volta da flecha: a corda puxada continua na outra mão.
    fn em_volta(&self, p: &Pose, graus: f32) -> Quat {
        let (z, d) = (p[self.osso as usize].r * Vec3::Z, (p[Bone::WeaponL as usize].a - p[Bone::WeaponR as usize].a).normalize_or(Vec3::Z));
        Quat::from_axis_angle(if d.dot(z) > 0.7 { d } else { z }, graus.to_radians())
    }

    /// De que lado da tela o fio fica em cada quadro. `r`: a arma, já com o jeito do punho; `parado`: o lado à espera.
    fn lados(&self, clip: &Clip, pose: &[Pose], r: &[Quat], cams: &[Mat3], parado: f32) -> Vec<f32> {
        let (n, o) = (r.len(), self.osso as usize);
        // Caindo e rolando não há olhar a seguir.
        if !self.aponta.e_fio() || !self.um_fio || matches!(clip.name.as_str(), "death" | "roll") {
            return vec![parado; n];
        }
        let na_tela = |f: usize| cams[f] * (pose[f][o].a + r[f] * self.eixo * self.comp);
        let mut l: Vec<Option<f32>> = vec![None; n];
        let golpes = || clip.events.iter().filter(|e| e.name == "golpe" && clip.name.starts_with("attack")).map(|e| e.frame);
        if let (Some(hit), Some(fim)) = (golpes().min(), golpes().max()) {
            let preparo = (0..hit).max_by_key(|&k| clip.frames[k].ms).unwrap_or(0);
            for f in preparo + 1..(fim + 2).min(n) {
                let v = na_tela(f) - na_tela(f - 1);
                let u = cams[f] * (r[f] * self.eixo);
                let k = v.x * u.y - v.y * u.x;
                // Depois do contato, só o resto do mesmo movimento: o tranco de volta não vira o fio.
                if v.x.hypot(v.y) > self.comp * 0.45 && k.abs() > self.comp * 0.2 && (f <= fim || l[f - 1] == Some(k.signum())) {
                    l[f] = Some(k.signum());
                }
            }
        }
        // Toda ação sai da espera e volta a ela.
        l[0] = Some(parado);
        if !clip.looped {
            l[n - 1] = Some(parado);
        }
        // Quanto o fio olha para trás em cada quadro, se ficar de um lado ou do outro, pesado pelo tempo que ele dura. O
        // giro completo leva o olhar junto.
        let custo = |f: usize, lado: f32| -> f32 {
            if l[f].is_some_and(|fixo| fixo != lado) {
                return 1e6;
            }
            let k = self.rumo(r[f], cams[f], Quat::from_rotation_y(clip.frames[f].giro.to_radians()) * Vec3::Z);
            (-k * lado - FOLGA).max(0.0) * (clip.frames[f].ms as f32 / 60.0).clamp(0.6, 3.0)
        };
        // A sequência de lados mais barata.
        let mut ate = [custo(0, 1.0), custo(0, -1.0)];
        let mut veio: Vec<[usize; 2]> = vec![[0, 1]];
        for f in 1..n {
            let de = [0, 1].map(|i| if ate[1 - i] + ROLAR < ate[i] { 1 - i } else { i });
            ate = [0, 1].map(|i| ate[de[i]] + if de[i] != i { ROLAR } else { 0.0 } + custo(f, [1.0, -1.0][i]));
            veio.push(de);
        }
        let mut i = (ate[1] < ate[0]) as usize;
        let mut o: Vec<f32> = (0..n).rev().map(|f| { let v = [1.0, -1.0][i]; i = veio[f][i]; v }).collect();
        o.reverse();
        o
    }

    /// A arma em cada quadro da ação, numa direção, e o giro do golpe inteiro, que o rastro tem de seguir.
    /// `repouso`: o corpo à espera, com a arma `parada`; `malhas`: ela em cada quadro. `corpo`: o corpo sem a arma, à
    /// espera (`None`) ou num quadro da ação.
    #[allow(clippy::too_many_arguments)]
    pub fn dirigir(&self, clip: &Clip, pose: &[Pose], malhas: &[Vec<&Grade>], cams: &[Mat3], cam: Mat3, repouso: &Pose, parada: &[&Grade], corpo: &dyn Fn(Option<usize>) -> Corpo, rastro: Option<&Rastro>) -> (Vec<Jeito>, Quat) {
        let (n, o) = (pose.len(), self.osso as usize);
        let mira = crate::rastro::atira(&clip.name) && (self.osso == Bone::WeaponL) == (clip.name == "attack_bow");
        let mao = &repouso[o];
        let ante = &repouso[if self.osso == Bone::WeaponL { Bone::ForearmL } else { Bone::ForearmR } as usize];
        let punho = if self.aponta.e_fio() {
            self.punho(mao, (ante.b - ante.a).normalize_or(Vec3::Z), &juntar(parada), cam, &corpo(None))
        } else {
            self.de_tiro(mao, &juntar(parada), cam, &corpo(None))
        };
        let calma = clip.looped || crate::malha::calma(&clip.name) || matches!(clip.name.as_str(), "death" | "roll");
        let giro = if calma || mira { Quat::IDENTITY } else { self.golpe(clip, pose, &malhas.iter().map(|m| juntar(m)).collect::<Vec<_>>(), cams, corpo, rastro) };
        let mut r: Vec<Quat> = (0..n)
            .map(|f| {
                // Fora da queda e do rolamento, arco e arma de tiro ficam sempre como à espera.
                let k = if self.aponta.e_fio() || matches!(clip.name.as_str(), "death" | "roll") { forca(clip, f, n) } else { 1.0 };
                let r = pose[f][o].r * Quat::IDENTITY.slerp(punho, k);
                (if k == 0.0 { giro * r } else { r }).normalize()
            })
            .collect();
        let parado = self.lado((mao.r * punho).normalize(), cam);
        let mut lados = self.lados(clip, pose, &r, cams, parado);
        if let Some(hit) = clip.events.iter().find(|e| e.name == "golpe").map(|e| e.frame).filter(|&f| !calma && !mira && f > 1 && rosto_a_vista(cam)) {
            let p = (1..hit).max_by_key(|&k| clip.frames[k].ms).unwrap_or(1);
            let ante = &pose[p][if self.osso == Bone::WeaponL { Bone::ForearmL } else { Bone::ForearmR } as usize];
            let lado = |q: Quat| if self.um_fio && self.rumo(q, cams[p], Vec3::Z) * lados[p] < -FOLGA { -lados[p] } else { lados[p] };
            let q = self.recuo(&pose[p][o], (ante.b - ante.a).normalize_or(Vec3::Z), r[p], &lado, &juntar(&malhas[p]), cams[p], &corpo(Some(p)));
            if q != Quat::IDENTITY {
                for f in 1..hit {
                    let k = if f <= p { 0.5 + 0.5 * f as f32 / p as f32 } else { 0.4 * (hit - f) as f32 / (hit - p) as f32 };
                    r[f] = (Quat::IDENTITY.slerp(q, k) * r[f]).normalize();
                }
                lados = self.lados(clip, pose, &r, cams, parado);
            }
        }
        let deita = if mira && clip.name == "attack_bow" { self.deitar(clip, pose, &malhas.iter().map(|m| juntar(m)).collect::<Vec<_>>(), cams, corpo) } else { 0.0 };
        let cruza = self.cruza(repouso, cam);
        let l = (0..n)
            .map(|f| {
                if mira && f > 0 && f + 1 < n {
                    let q = self.em_volta(&pose[f], if f == 1 || f + 2 == n { deita * 0.6 } else { deita });
                    return Jeito { a: pose[f][o].a, r: q, d: Vec3::ZERO, n: q };
                }
                let mut j = self.jeito(&pose[f][o], self.encarar(r[f], cams[f], lados[f]), cams[f], &mut malhas[f].iter().flat_map(|g| g.p.iter().copied()));
                if !matches!(clip.name.as_str(), "death" | "roll") {
                    j.d += cruza;
                }
                j
            })
            .collect();
        (l, giro)
    }
}

/// Onde fica o rosto numa cabeça de que só se conhece o osso: um pouco abaixo do meio, na frente.
pub fn cara_da_malha(h: &Osso, cam: Mat3, t: &Tela) -> ([f32; 2], f32) {
    let r = (h.b - h.a).length() * 0.5;
    let p = cam * (h.a.lerp(h.b, 0.42) + h.r * Vec3::Z * r * 0.6);
    ([p.x + t.ox, t.oy - p.y], r * 0.6)
}

/// Quem olha para a câmera ou de costas para ela.
fn olha_no_eixo(cam: Mat3) -> bool {
    let z = cam * Vec3::Z;
    z.x.abs() < 0.3 * z.z.abs()
}

/// O rosto aparece desta direção?
pub fn rosto_a_vista(cam: Mat3) -> bool {
    (cam * Vec3::Z).z > -0.2
}

/// Quanto da inclinação do punho vale no quadro `f`: toda nas ações calmas; no golpe só nas pontas, que emendam
/// com o parado; na queda, some enquanto o corpo cai.
fn forca(clip: &Clip, f: usize, n: usize) -> f32 {
    if clip.looped || crate::malha::calma(&clip.name) || (clip.name != "death" && (f == 0 || f + 1 == n)) {
        1.0
    } else if clip.name == "death" {
        [1.0, 0.5].get(f).copied().unwrap_or(0.0)
    } else {
        0.0
    }
}
