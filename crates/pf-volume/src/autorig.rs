//! Esqueleto automático: um boneco humanoide que veio sem ossos ganha as juntas pela própria forma.
//! O corpo vira uma grade de cubos cheios. As pernas são as duas colunas de baixo, as mãos são os pontos
//! mais longe do peito andando por dentro do corpo, o ombro é onde o braço encosta no tronco e o pescoço é
//! a fatia mais fina acima dos ombros. Cada vértice segue o osso mais próximo por dentro do corpo, então
//! braço encostado na coxa não puxa a coxa.

use crate::importar::{Modelo3, No, Objeto};
use glam::{Affine3A, Quat, Vec3};
use pf_core::Res;
use std::collections::BinaryHeap;

/// Cubos na altura do boneco.
const ALTO: usize = 104;

/// Juntas na ordem em que viram nós, com o pai de cada uma. Os nomes são os que `esqueleto` reconhece.
const JUNTAS: [(&str, Option<usize>); 17] = [
    ("hips", None),
    ("spine", Some(0)),
    ("chest", Some(1)),
    ("head", Some(2)),
    ("upperarm.l", Some(2)),
    ("lowerarm.l", Some(4)),
    ("hand.l", Some(5)),
    ("upperarm.r", Some(2)),
    ("lowerarm.r", Some(7)),
    ("hand.r", Some(8)),
    ("upperleg.l", Some(0)),
    ("lowerleg.l", Some(10)),
    ("foot.l", Some(11)),
    ("upperleg.r", Some(0)),
    ("lowerleg.r", Some(13)),
    ("foot.r", Some(14)),
    ("ponta", Some(3)),
];

struct Grade {
    n: [usize; 3],
    lo: Vec3,
    l: f32,
    cheio: Vec<bool>,
}

impl Grade {
    fn i(&self, x: usize, y: usize, z: usize) -> usize {
        (y * self.n[2] + z) * self.n[0] + x
    }
    fn xyz(&self, i: usize) -> [usize; 3] {
        [i % self.n[0], i / (self.n[0] * self.n[2]), i / self.n[0] % self.n[2]]
    }
    fn casa(&self, p: Vec3) -> [usize; 3] {
        let q = (p - self.lo) / self.l;
        [0, 1, 2].map(|k| (q[k].floor().max(0.0) as usize).min(self.n[k] - 1))
    }
    /// Centro do cubo, em cubos: x e z a partir de `lo`, y a partir do chão.
    fn centro(&self, i: usize) -> Vec3 {
        let [x, y, z] = self.xyz(i);
        Vec3::new(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5)
    }

    fn nova(objs: &[(&Objeto, Vec<Vec3>)]) -> Res<Grade> {
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in objs.iter().flat_map(|o| &o.1) {
            lo = lo.min(*p);
            hi = hi.max(*p);
        }
        let t = hi - lo;
        if !t.is_finite() || t.y <= 0.0 {
            return Err("modelo sem volume".into());
        }
        let l = t.y / ALTO as f32;
        let lo = lo - Vec3::new(1.0, 0.0, 1.0) * l;
        let n = [(t.x / l).ceil() as usize + 3, ALTO + 1, (t.z / l).ceil() as usize + 3];
        if n[0] > ALTO * 4 || n[2] > ALTO * 4 {
            return Err("largo demais para um boneco em pé".into());
        }
        let mut g = Grade { n, lo, l, cheio: vec![false; n[0] * n[1] * n[2]] };
        for (o, p) in objs {
            for t in &o.tri {
                let [a, b, c] = t.map(|i| p[i as usize]);
                let k = (((b - a).length().max((c - a).length()).max((c - b).length())) / l * 2.2).ceil().clamp(1.0, 600.0) as usize;
                for i in 0..=k {
                    for j in 0..=k - i {
                        let (u, v) = (i as f32 / k as f32, j as f32 / k as f32);
                        let [x, y, z] = g.casa(a + (b - a) * u + (c - a) * v);
                        let q = g.i(x, y, z);
                        g.cheio[q] = true;
                    }
                }
            }
        }
        // Enche cada fatia: o que o lado de fora não alcança é corpo.
        for y in 0..n[1] {
            let mut fora = vec![false; n[0] * n[2]];
            let mut pilha: Vec<(usize, usize)> = (0..n[0]).flat_map(|x| [(x, 0), (x, n[2] - 1)]).chain((0..n[2]).flat_map(|z| [(0, z), (n[0] - 1, z)])).collect();
            while let Some((x, z)) = pilha.pop() {
                let q = z * n[0] + x;
                if fora[q] || g.cheio[g.i(x, y, z)] {
                    continue;
                }
                fora[q] = true;
                if x > 0 { pilha.push((x - 1, z)); }
                if x + 1 < n[0] { pilha.push((x + 1, z)); }
                if z > 0 { pilha.push((x, z - 1)); }
                if z + 1 < n[2] { pilha.push((x, z + 1)); }
            }
            for (q, f) in fora.into_iter().enumerate() {
                let i = g.i(q % n[0], y, q / n[0]);
                g.cheio[i] |= !f;
            }
        }
        Ok(g)
    }

    /// Manchas de uma fatia, da maior para a menor, e a mancha de cada casa (`u16::MAX` = nada).
    fn manchas(&self, y: usize) -> (Vec<Mancha>, Vec<u16>) {
        let (w, h) = (self.n[0], self.n[2]);
        let mut visto = vec![false; w * h];
        let mut o: Vec<(Mancha, Vec<usize>)> = vec![];
        for q0 in 0..w * h {
            if visto[q0] || !self.cheio[self.i(q0 % w, y, q0 / w)] {
                continue;
            }
            visto[q0] = true;
            let mut v = vec![q0];
            let mut k = 0;
            while k < v.len() {
                let (x, z) = ((v[k] % w) as i32, (v[k] / w) as i32);
                k += 1;
                for (dx, dz) in pf_core::N8 {
                    let (a, b) = (x + dx, z + dz);
                    if a < 0 || b < 0 || a >= w as i32 || b >= h as i32 {
                        continue;
                    }
                    let q = b as usize * w + a as usize;
                    if !visto[q] && self.cheio[self.i(a as usize, y, b as usize)] {
                        visto[q] = true;
                        v.push(q);
                    }
                }
            }
            let mut m = Mancha { n: v.len(), x: [f32::MAX, f32::MIN], z: [f32::MAX, f32::MIN], c: [0.0; 2] };
            for q in &v {
                let (x, z) = ((q % w) as f32 + 0.5, (q / w) as f32 + 0.5);
                m.x = [m.x[0].min(x - 0.5), m.x[1].max(x + 0.5)];
                m.z = [m.z[0].min(z - 0.5), m.z[1].max(z + 0.5)];
                m.c = [m.c[0] + x, m.c[1] + z];
            }
            m.c = m.c.map(|c| c / v.len() as f32);
            o.push((m, v));
        }
        o.sort_by_key(|m| std::cmp::Reverse(m.0.n));
        let mut rotulo = vec![u16::MAX; w * h];
        for (k, (_, v)) in o.iter().enumerate() {
            v.iter().for_each(|&q| rotulo[q] = k as u16);
        }
        (o.into_iter().map(|m| m.0).collect(), rotulo)
    }

    /// Distância por dentro do corpo até a semente mais próxima (`f32::MAX` = inalcançável).
    fn anda(&self, sementes: impl IntoIterator<Item = usize>, passa: &dyn Fn(usize) -> bool) -> Vec<f32> {
        #[derive(PartialEq)]
        struct No(f32, usize);
        impl Eq for No {}
        impl PartialOrd for No {
            fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
                Some(self.cmp(o))
            }
        }
        impl Ord for No {
            fn cmp(&self, o: &Self) -> std::cmp::Ordering {
                o.0.total_cmp(&self.0)
            }
        }
        let mut d = vec![f32::MAX; self.cheio.len()];
        let mut f = BinaryHeap::new();
        for s in sementes {
            if self.cheio[s] && d[s] > 0.0 {
                d[s] = 0.0;
                f.push(No(0.0, s));
            }
        }
        while let Some(No(k, i)) = f.pop() {
            if k > d[i] {
                continue;
            }
            let [x, y, z] = self.xyz(i).map(|v| v as i32);
            for dy in -1..=1i32 {
                for dz in -1..=1i32 {
                    for dx in -1..=1i32 {
                        let (a, b, c) = (x + dx, y + dy, z + dz);
                        if a < 0 || b < 0 || c < 0 || a >= self.n[0] as i32 || b >= self.n[1] as i32 || c >= self.n[2] as i32 {
                            continue;
                        }
                        let j = self.i(a as usize, b as usize, c as usize);
                        let nk = k + ((dx * dx + dy * dy + dz * dz) as f32).sqrt();
                        if self.cheio[j] && nk < d[j] - 1e-4 && passa(j) {
                            d[j] = nk;
                            f.push(No(nk, j));
                        }
                    }
                }
            }
        }
        d
    }

    /// Cubo cheio mais perto de `p` (em cubos).
    fn perto(&self, p: Vec3) -> Option<usize> {
        let c = [p.x, p.y, p.z].map(|v| v.floor() as i32);
        for r in 0..14i32 {
            let mut m: Option<(f32, usize)> = None;
            for y in c[1] - r..=c[1] + r {
                for z in c[2] - r..=c[2] + r {
                    for x in c[0] - r..=c[0] + r {
                        if (y - c[1]).abs().max((z - c[2]).abs()).max((x - c[0]).abs()) != r || x < 0 || y < 0 || z < 0 || x >= self.n[0] as i32 || y >= self.n[1] as i32 || z >= self.n[2] as i32 {
                            continue;
                        }
                        let i = self.i(x as usize, y as usize, z as usize);
                        let d = self.centro(i).distance_squared(p);
                        if self.cheio[i] && m.is_none_or(|m| d < m.0) {
                            m = Some((d, i));
                        }
                    }
                }
            }
            if m.is_some() {
                return m.map(|m| m.1);
            }
        }
        None
    }
}

#[derive(Clone, Copy, Debug)]
struct Mancha {
    n: usize,
    x: [f32; 2],
    z: [f32; 2],
    c: [f32; 2],
}

/// As 17 juntas em cubos, com o lado esquerdo do boneco em +X e a frente em +Z.
struct Achado {
    j: [Vec3; 17],
    /// Meia largura e meia profundidade do tronco.
    tronco: [f32; 2],
    virilha: f32,
    saia: bool,
}

/// Percentil `k` (0 a 1) de uma lista.
fn perc(mut v: Vec<f32>, k: f32) -> f32 {
    v.sort_by(f32::total_cmp);
    v.get(((v.len().max(1) - 1) as f32 * k) as usize).copied().unwrap_or(0.0)
}

/// Média das posições `v[i-r..=i+r]`.
fn media(v: &[Vec3], i: usize, r: usize) -> Vec3 {
    let (a, b) = (i.saturating_sub(r), (i + r + 1).min(v.len()));
    v[a..b].iter().sum::<Vec3>() / (b - a).max(1) as f32
}

fn achar(g: &Grade) -> Res<Achado> {
    let h = g.n[1] as f32 - 1.0;
    let (fatias, rotulos): (Vec<Vec<Mancha>>, Vec<Vec<u16>>) = (0..g.n[1]).map(|y| g.manchas(y)).unzip();
    // Meio do corpo: mediana do centro da maior mancha entre a cintura e o topo.
    let xc = perc(fatias[(h * 0.45) as usize..(h * 0.95) as usize].iter().filter_map(|m| m.first().map(|m| (m.x[0] + m.x[1]) * 0.5)).collect(), 0.5);
    let qual = |y: usize| (0..fatias[y].len()).filter(|&k| fatias[y][k].x[0] <= xc + 0.6 && fatias[y][k].x[1] >= xc - 0.6).max_by_key(|&k| fatias[y][k].n);
    let centrais: Vec<Option<usize>> = (0..g.n[1]).map(qual).collect();
    let central = |y: usize| centrais[y].map(|k| fatias[y][k]);
    // Pernas: duas manchas, uma de cada lado do meio e nenhuma por cima dele.
    let par = |y: usize| -> Option<[usize; 2]> {
        if central(y).is_some_and(|m| m.x[0] < xc - 1.0 && m.x[1] > xc + 1.0 && m.n > 5) {
            return None;
        }
        let l = |s: f32| (0..fatias[y].len()).filter(|&k| (fatias[y][k].c[0] - xc) * s > 0.0 && fatias[y][k].n >= 4).min_by(|&a, &b| (fatias[y][a].c[0] - xc).abs().total_cmp(&(fatias[y][b].c[0] - xc).abs()));
        Some([l(1.0)?, l(-1.0)?])
    };
    let pares: Vec<Option<[usize; 2]>> = (0..(h * 0.62) as usize).map(par).collect();
    let mut virilha = 0;
    let mut soma = 0;
    for (y, p) in pares.iter().enumerate().skip((h * 0.03) as usize) {
        soma += p.is_some() as usize;
        if p.is_some() && soma as f32 >= (y as f32 - h * 0.03) * 0.6 {
            virilha = y + 1;
        }
    }
    let area = |y: usize| central(y).map_or(0.0, |m| (m.x[1] - m.x[0]) * (m.z[1] - m.z[0]));
    let larg = |y: usize| central(y).map_or(0.0, |m| m.x[1] - m.x[0]);
    let faixa = |a: f32, b: f32| (a.max(0.0) as usize)..(b.min(h) as usize).max(a.max(0.0) as usize + 1);
    // Subindo da virilha, a axila é a fatia em que os braços se juntam ao tronco: a largura salta.
    let ini = (virilha + 2).max((h * 0.06) as usize);
    // Braço quase caído encosta aos poucos: o salto é menor.
    let axila = [1.5, 1.28]
        .into_iter()
        .find_map(|salto| {
            faixa(ini as f32 + h * 0.05, h * 0.88).find(|&y| {
                let tipica = perc(faixa((y as f32 - h * 0.16).max(ini as f32), y as f32).map(larg).collect(), 0.5);
                larg(y) > tipica * salto && larg(y + 1) > tipica * salto
            })
        })
        .ok_or("não achei braços saindo do tronco; abra os braços do modelo (pose em T ou em A)")?;
    let meia = perc(faixa(axila as f32 - h * 0.09, axila as f32 - h * 0.01).map(larg).collect(), 0.35) * 0.5;
    if meia < h * 0.03 || meia > h * 0.30 {
        return Err("não achei um tronco no meio do corpo".into());
    }
    // Pescoço: a fatia mais fina logo acima dos braços; coberto por capuz, gola ou cabelo, logo acima do ombro.
    let fecha = (axila..(h * 0.95) as usize).take_while(|&y| larg(y) > meia * 2.0 * 1.35).last().unwrap_or(axila) as f32;
    let pescoco = faixa(fecha + 1.0, (fecha + h * 0.13).min(h * 0.95)).min_by(|&a, &b| (area(a) + a as f32 * 0.02).total_cmp(&(area(b) + b as f32 * 0.02)));
    let cabeca = |p: usize| (p..g.n[1]).map(area).fold(0.0, f32::max);
    let (mut pescoco, visto) = match pescoco {
        Some(p) if area(p) > 0.0 && area(p) < cabeca(p) * 0.80 => (p as f32, true),
        _ => (((axila as f32 + fecha) * 0.5 + h * 0.045).max(fecha), false),
    };
    if pescoco > h * 0.95 || pescoco < h * 0.36 {
        return Err("não achei uma cabeça em cima dos ombros".into());
    }
    // Robe esconde as pernas, capuz esconde o pescoço. Sem nenhum dos dois não há como dizer que é gente.
    if (virilha as f32) < h * 0.05 && !visto {
        return Err("não achei nem pernas nem pescoço".into());
    }
    // Quadril: um pouco acima da virilha. Corpo de proporção real tem perna comprida; cabeçudo, curta. Saia,
    // robe e casaco escondem a virilha: aí vale só a proporção.
    let proporcao = |pescoco: f32| {
        let real = ((pescoco / h - 0.5) / 0.36).clamp(0.0, 1.0);
        let espera = pescoco * (0.42 + 0.21 * real);
        let medido = virilha as f32 + h * (0.012 + 0.053 * real);
        let saia = medido < espera * 0.86;
        (real, if saia { espera } else { (medido + espera) * 0.5 }, saia)
    };
    let (real, quadril, _) = proporcao(pescoco);
    let zm = |y: f32| central(y.clamp(0.0, h) as usize).map(|m| m.c[1]);
    let zq = zm(quadril + h * 0.03).or_else(|| zm(pescoco)).unwrap_or(g.n[2] as f32 * 0.5);
    let funda = perc(faixa(quadril + h * 0.05, axila as f32).filter_map(|y| central(y).map(|m| (m.z[1] - m.z[0]) * 0.5)).collect(), 0.5).max(1.0);

    // Braço: do ombro para fora na altura dele, e abaixo da axila as manchas soltas que não são perna.
    let do_braco = |i: usize| {
        let [x, y, z] = g.xyz(i);
        if y as f32 > pescoco + h * 0.02 {
            return false;
        }
        if y + 1 >= axila {
            return (x as f32 + 0.5 - xc).abs() > meia * 0.9;
        }
        let k = rotulos[y][z * g.n[0] + x] as usize;
        Some(k) != centrais[y] && !pares.get(y).copied().flatten().is_some_and(|p| p.contains(&k)) && (x as f32 + 0.5 - xc).abs() > meia * 0.7
    };
    let peito = Vec3::new(xc, (quadril + pescoco) * 0.5, zm((quadril + pescoco) * 0.5).unwrap_or(zq));
    let semente = g.perto(peito).ok_or("tronco vazio")?;
    // A cabeça fica de fora: cabelo comprido não é caminho até a mão.
    let d = g.anda([semente], &|j| g.centro(j).y < pescoco + h * 0.02);
    let mut bracos = [[Vec3::ZERO; 4]; 2];
    let mut comp = [0.0f32; 2];
    for (s, lado) in [1.0f32, -1.0].into_iter().enumerate() {
        let dele = |i: usize| g.cheio[i] && (g.centro(i).x - xc) * lado > 0.0 && do_braco(i);
        let ponta = (0..d.len()).filter(|&i| d[i] < f32::MAX && dele(i)).max_by(|&a, &b| d[a].total_cmp(&d[b])).ok_or("não achei os braços")?;
        // Fatias do braço pela distância até a ponta da mão.
        let e = g.anda([ponta], &dele);
        let fim = (0..e.len()).filter(|&i| e[i] < f32::MAX).map(|i| e[i] as usize).max().unwrap_or(0) + 1;
        let mut conta = vec![0usize; fim];
        let mut meio = vec![Vec3::ZERO; fim];
        for (i, k) in e.iter().enumerate().filter(|(_, k)| **k < f32::MAX) {
            conta[*k as usize] += 1;
            meio[*k as usize] += g.centro(i);
        }
        meio.iter_mut().zip(&conta).for_each(|(m, &n)| *m /= n.max(1) as f32);
        // Ombro: onde a onda chega à borda do tronco. As últimas fatias são só restos dela.
        let ombro = (0..fim).find(|&k| k > 3 && (meio[k].x - xc) * lado < meia * 1.08 + 1.0).unwrap_or(fim - 1);
        let em = |t: f32| media(&meio, ((ombro as f32 * t).round() as usize).min(fim - 1), 1);
        // Punho: a parte mais fina entre a mão e o antebraço, se houver uma.
        let (p0, p1) = ((ombro as f32 * 0.22) as usize, (ombro as f32 * 0.34) as usize);
        let fino = (p0..=p1.min(fim - 1)).min_by_key(|&k| conta[k]).unwrap_or(p0);
        let tipica = perc(conta[p1.min(fim - 1)..(ombro * 6 / 10).clamp(p1 + 1, fim.max(p1 + 1)).min(fim)].iter().map(|&c| c as f32).collect(), 0.5);
        let punho = if (conta[fino] as f32) < 0.85 * tipica { fino as f32 / ombro.max(1) as f32 } else { 0.28 };
        let o = em(1.0);
        // A junta fica dentro do tronco, na linha do braço: braço descido entra subindo.
        let dentro = xc + lado * meia * (0.60 + 0.24 * real);
        let vem = em(0.92) - em(0.45);
        let sobe = if vem.x * lado < -0.3 { (vem.y / -vem.x.abs() * (dentro - o.x) * lado).clamp(0.0, h * 0.10) } else { 0.0 };
        let teto = if visto { pescoco - h * 0.035 } else { fecha + h * 0.015 };
        let o = Vec3::new(dentro, (o.y + sobe).min(teto.max(o.y)), o.z);
        let pulso = em(punho);
        // O cotovelo divide o braço ao meio, sobre a linha do meio dele.
        let total = ombro as f32 + meio[ombro].distance(o);
        let cotovelo = em(((punho * ombro as f32 + (total - punho * ombro as f32) * 0.5) / ombro.max(1) as f32).min(1.0));
        bracos[s] = [o, cotovelo, pulso, media(&meio, 0, 1)];
        comp[s] = ombro as f32;
    }
    let (a, b) = (comp[0].min(comp[1]), comp[0].max(comp[1]));
    if a < h * 0.14 {
        return Err("os braços estão colados no corpo ou não existem; abra os braços do modelo (pose em T ou em A)".into());
    }
    if b > a * 1.6 {
        return Err("um braço ficou muito mais comprido que o outro: há algo preso na mão ou os braços se tocam; separe a arma em outro objeto ou abra os braços".into());
    }

    // Sem pescoço à vista, ele fica logo acima da linha dos ombros.
    if !visto {
        pescoco = pescoco.max((bracos[0][0].y + bracos[1][0].y) * 0.5 + h * 0.05);
    }
    let (_, quadril, saia) = proporcao(pescoco);

    // Pernas: o meio de cada mancha, fatia por fatia.
    let mut pernas = [[Vec3::ZERO; 4]; 2];
    for (s, lado) in [1.0f32, -1.0].into_iter().enumerate() {
        let em = |y: f32| -> Option<Mancha> { let y = y.max(0.0) as usize; (0..4).flat_map(|k| [y + k, y.saturating_sub(k)]).find_map(|y| pares.get(y).copied().flatten().map(|p| fatias[y][p[s]])) };
        let ate = virilha as f32;
        // Distância da perna ao meio, na parte dela que se vê.
        let abre = em(ate * 0.6).map_or(meia * 0.5, |m| ((m.c[0] - xc) * lado).clamp(meia * 0.25, meia * 1.2));
        let alto = em(ate - h * 0.03).filter(|_| !saia).map_or(Vec3::new(xc + lado * abre, 0.0, zq), |m| Vec3::new(m.c[0], 0.0, m.c[1]));
        let coxa = Vec3::new(alto.x.clamp(xc - meia * 1.1, xc + meia * 1.1), quadril, alto.z);
        // Tornozelo: onde o pé, comprido, vira canela.
        let fundo = |y: f32| em(y).map_or(0.0, |m| m.z[1] - m.z[0]);
        let canela = perc(((quadril * 0.22) as usize..(quadril * 0.5) as usize + 1).map(|y| fundo(y as f32)).collect(), 0.5);
        let tornozelo = ((h * 0.02) as usize..(quadril * 0.30) as usize + 1).find(|&y| canela > 0.0 && fundo(y as f32) <= canela * 1.3).map_or(quadril * 0.12, |y| y as f32).clamp(quadril * 0.10, quadril * 0.28);
        let pe = em(tornozelo + h * 0.01).map_or(Vec3::new(coxa.x, tornozelo, zq), |m| Vec3::new(m.c[0], tornozelo, m.c[1]));
        let joelho_y = tornozelo + (quadril - tornozelo) * 0.51;
        let joelho = em(joelho_y).filter(|_| joelho_y < ate).map_or(coxa.lerp(pe, 0.49), |m| Vec3::new(m.c[0], joelho_y, m.c[1]));
        pernas[s] = [coxa, joelho, pe, pe];
    }
    let espinha = |t: f32| { let y = quadril + (pescoco - quadril) * t; Vec3::new(xc, y, zm(y).unwrap_or(zq)) };
    let nuca = espinha(1.0);
    let j = [
        Vec3::new(xc, quadril, zq), espinha(0.24), espinha(0.52), nuca,
        bracos[0][0], bracos[0][1], bracos[0][2],
        bracos[1][0], bracos[1][1], bracos[1][2],
        pernas[0][0], pernas[0][1], pernas[0][2],
        pernas[1][0], pernas[1][1], pernas[1][2],
        Vec3::new(xc, h, nuca.z),
    ];
    Ok(Achado { j, tronco: [meia, funda], virilha: virilha as f32, saia })
}

/// Para onde os pés apontam em Z: +1, -1 ou 0 quando não dá para saber.
fn frente(g: &Grade, a: &Achado) -> f32 {
    let h = g.n[1] as f32 - 1.0;
    let mut soma = 0.0;
    for s in [12usize, 15] {
        let pe = a.j[s];
        // Meio do pé contra o meio da canela.
        let media = |y0: f32, y1: f32| -> Option<f32> {
            let v: Vec<f32> = (y0.max(0.0) as usize..y1.max(1.0) as usize).flat_map(|y| g.manchas(y).0).filter(|m| (m.c[0] - pe.x).abs() < a.tronco[0].max(2.0)).map(|m| (m.z[0] + m.z[1]) * 0.5).collect();
            (!v.is_empty()).then(|| v.iter().sum::<f32>() / v.len() as f32)
        };
        if let (Some(b), Some(c)) = (media(0.0, h * 0.03 + 1.0), media(pe.y + h * 0.02, pe.y + h * 0.07)) {
            soma += b - c;
        }
    }
    if soma.abs() < h * 0.012 { 0.0 } else { soma.signum() }
}

/// Peso de cada vértice: o osso mais perto por dentro do corpo, com mistura só entre vizinhos.
fn pesar(g: &Grade, a: &Achado) -> Vec<[f32; 16]> {
    let j = &a.j;
    let linha = |p: Vec3, q: Vec3| -> Vec<usize> {
        let n = (q - p).length().ceil().max(1.0) as usize;
        (0..=n).filter_map(|k| g.perto(p.lerp(q, k as f32 / n as f32))).collect()
    };
    let h = g.n[1] as f32 - 1.0;
    // Tronco: ossos grossos. Colunas elípticas em volta do eixo, senão o lado do peito seguiria o braço.
    let coluna = |y0: f32, y1: f32, k: f32| -> Vec<usize> {
        let mut v = vec![];
        for y in y0.max(0.0) as usize..=(y1.max(y0) as usize).min(g.n[1] - 1) {
            let c = if y as f32 <= j[3].y { let t = ((y as f32 - j[0].y) / (j[3].y - j[0].y)).clamp(0.0, 1.0); j[0].lerp(j[3], t) } else { j[3] };
            for z in 0..g.n[2] {
                for x in 0..g.n[0] {
                    let (dx, dz) = ((x as f32 + 0.5 - c.x) / (a.tronco[0] * k).max(1.0), (z as f32 + 0.5 - c.z) / (a.tronco[1] * k).max(1.0));
                    let i = g.i(x, y, z);
                    if g.cheio[i] && dx * dx + dz * dz <= 1.0 {
                        v.push(i);
                    }
                }
            }
        }
        v
    };
    let fim_mao = |o: usize| j[o] + (j[o] - j[o - 1]) * 0.45;
    let sementes: Vec<Vec<usize>> = (0..16)
        .map(|b| match b {
            0 => coluna(a.virilha.max(j[0].y - h * 0.04), (j[0].y + j[1].y) * 0.5, 0.72),
            1 => coluna((j[0].y + j[1].y) * 0.5, (j[1].y + j[2].y) * 0.5, 0.74),
            2 => { let mut v = coluna((j[1].y + j[2].y) * 0.5, j[3].y - h * 0.012, 0.76); v.extend(linha(j[2].lerp(j[4], 0.8), j[2].lerp(j[7], 0.8))); v }
            // Tudo o que está em cima do pescoço é cabeça.
            3 => (0..g.cheio.len()).filter(|&i| g.cheio[i] && { let c = g.centro(i); c.y > j[3].y + h * 0.03 && (c.x - j[3].x).abs() < a.tronco[0] * 2.6 }).collect(),
            6 | 9 => linha(j[b], fim_mao(b)),
            12 | 15 => linha(j[b], Vec3::new(j[b].x, h * 0.012, j[b].z)),
            _ => linha(j[b], j[b + 1]),
        })
        .collect();
    let d: Vec<Vec<f32>> = std::thread::scope(|sc| {
        let l: Vec<_> = sementes.into_iter().map(|s| sc.spawn(move || g.anda(s, &|_| true))).collect();
        l.into_iter().map(|t| t.join().unwrap_or_default()).collect()
    });
    let pai = |b: usize| JUNTAS[b].1;
    let vizinho = |a: usize, b: usize| pai(a) == Some(b) || pai(b) == Some(a) || matches!((a.min(b), a.max(b)), (10, 13));
    let banda = h * 0.045;
    (0..g.cheio.len())
        .map(|i| {
            let mut w = [0.0f32; 16];
            if !g.cheio[i] {
                return w;
            }
            let Some(m) = (0..16).filter(|&b| d[b].get(i).is_some_and(|x| *x < f32::MAX)).min_by(|&x, &y| d[x][i].total_cmp(&d[y][i])) else { return w };
            for b in 0..16 {
                if b == m || vizinho(b, m) {
                    let x = 1.0 - (d[b][i] - d[m][i]) / banda;
                    // Entre as coxas só mistura a saia; perna com perna, nunca.
                    if x > 0.0 && (!matches!((b, m), (10, 13) | (13, 10)) || a.saia) {
                        w[b] = x * x;
                    }
                }
            }
            let t: f32 = w.iter().sum();
            w.map(|x| x / t.max(1e-6))
        })
        .collect()
}

/// Dá esqueleto a um modelo que não tem. `conta`: objetos que são corpo (arma, escudo e capa não entram na
/// medida). `gira`: como pôr o modelo em pé e de frente; sem isso, descobre sozinho. Devolve o que foi feito,
/// em palavras; `Err` diz por que não deu e o modelo fica como estava.
pub fn dar_ossos(m: &mut Modelo3, conta: &dyn Fn(&str) -> bool, gira: Option<Quat>) -> Res<String> {
    let todos = m.objetos.iter().all(|o| !conta(&o.nome));
    let corpo: Vec<usize> = (0..m.objetos.len()).filter(|&i| todos || conta(&m.objetos[i].nome)).collect();
    // Em pé e de lado para X: tenta o arquivo como está e os outros giros óbvios.
    let caixa = |q: Quat| {
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in corpo.iter().flat_map(|&i| &m.objetos[i].p) {
            lo = lo.min(q * *p);
            hi = hi.max(q * *p);
        }
        hi - lo
    };
    let t = caixa(Quat::IDENTITY);
    if !t.is_finite() || t.max_element() <= 0.0 {
        return Err("modelo sem volume".into());
    }
    // Deitado (eixo Z para cima, comum em .obj): a menor medida está em Y.
    let deitado = t.y < 0.55 * t.z && t.y < t.x;
    // O jeito mais provável primeiro; chapéu largo e capa enganam a caixa, então os outros também valem.
    let deita = |d: bool| if d { Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2) } else { Quat::IDENTITY };
    let mut jeitos = vec![];
    for d in [deitado, !deitado] {
        let t = caixa(deita(d));
        let de_lado = t.z > t.x * 1.15;
        jeitos.extend([de_lado, !de_lado].map(|l| if l { Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) * deita(d) } else { deita(d) }));
    }
    if let Some(q) = gira {
        jeitos = vec![q];
    }
    let postos = |m: &Modelo3, q: Quat| -> Vec<(usize, Vec<Vec3>)> { corpo.iter().map(|&i| (i, m.objetos[i].p.iter().map(|p| q * *p).collect())).collect() };
    let monta = |m: &Modelo3, q: Quat| -> Res<(Grade, Achado)> {
        let l = postos(m, q);
        let g = Grade::nova(&l.iter().map(|(i, p)| (&m.objetos[*i], p.clone())).collect::<Vec<_>>())?;
        let a = achar(&g)?;
        Ok((g, a))
    };
    let mut erro = None;
    let achado = jeitos.into_iter().find_map(|q| monta(m, q).map(|x| (q, x)).map_err(|e| { erro.get_or_insert(e); }).ok());
    let Some((mut q, (mut g, mut a))) = achado else { return Err(erro.unwrap_or_default()) };
    // Os pés apontam para a frente. De costas, vira.
    if gira.is_none() && frente(&g, &a) < 0.0 {
        q = Quat::from_rotation_y(std::f32::consts::PI) * q;
        (g, a) = monta(m, q)?;
    }
    let pesos = pesar(&g, &a);
    let volta = q.inverse();
    let no_arquivo = |p: Vec3| volta * (g.lo + p * g.l);
    m.nos = JUNTAS.iter().zip(&a.j).map(|((n, pai), p)| No { nome: n.to_string(), pai: *pai, rep: Affine3A::from_translation(no_arquivo(*p)) }).collect();
    m.juntas = JUNTAS.iter().map(|j| j.0 != "ponta").collect();
    let tinha = m.glb.take().is_some_and(|g| !g.anims.is_empty());
    let maos = [6usize, 9];
    for (i, o) in m.objetos.iter_mut().enumerate() {
        o.rigido = None;
        if !corpo.contains(&i) {
            // Arma e escudo vão com a mão mais próxima; capa, com o peito.
            let meio = o.p.iter().sum::<Vec3>() / o.p.len().max(1) as f32;
            let na_mao = !o.nome.to_lowercase().contains("cap") && !o.nome.to_lowercase().contains("cloak");
            let b = if na_mao { maos.into_iter().min_by(|a, b| { let d = |k: &usize| m_dist(&m.nos[*k], meio); d(a).total_cmp(&d(b)) }).unwrap_or(9) } else { 2 };
            o.j = vec![[b as u16, 0, 0, 0]; o.p.len()];
            o.w = vec![[1.0, 0.0, 0.0, 0.0]; o.p.len()];
            o.rigido = Some(b);
            continue;
        }
        (o.j, o.w) = o
            .p
            .iter()
            .map(|p| {
                let [x, y, z] = g.casa(q * *p);
                let k = g.i(x, y, z);
                let k = if g.cheio[k] { Some(k) } else { g.perto(Vec3::new(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5)) };
                let w = k.map_or([0.0; 16], |k| pesos[k]);
                let mut l: Vec<(usize, f32)> = w.iter().copied().enumerate().filter(|x| x.1 > 0.0).collect();
                l.sort_by(|a, b| b.1.total_cmp(&a.1));
                l.truncate(4);
                if l.is_empty() {
                    // Peça solta no ar: segue a parte do tronco na altura dela.
                    let b = (0..4).min_by(|&u, &v| (a.j[u].y - y as f32).abs().total_cmp(&(a.j[v].y - y as f32).abs())).unwrap_or(2);
                    l.push((b, 1.0));
                }
                let t: f32 = l.iter().map(|x| x.1).sum();
                let (mut j, mut w) = ([0u16; 4], [0.0f32; 4]);
                for (k, (b, x)) in l.into_iter().enumerate() {
                    (j[k], w[k]) = (b as u16, x / t);
                }
                (j, w)
            })
            .unzip();
    }
    let como = if a.saia { ", com as pernas estimadas por baixo da roupa" } else { "" };
    let girou = if gira.is_some() || q.is_near_identity() { "" } else { "; o modelo foi virado para ficar em pé e de frente (se saiu errado, use gira)" };
    let sairam = if tinha { "; os movimentos que vinham no arquivo não valem com ele (esqueleto nao os traz de volta)" } else { "" };
    Ok(format!("o modelo não tinha esqueleto humano: criei um pela forma do corpo{como}{girou}{sairam}"))
}

fn m_dist(n: &No, p: Vec3) -> f32 {
    Vec3::from(n.rep.translation).distance(p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conjunto::encaixe_do_nome;
    use crate::esqueleto::{Boneco, Medida};
    use crate::importar::abrir;
    use pf_motion::Bone::*;
    use std::f32::consts::{FRAC_PI_2, PI};
    use std::path::Path;

    fn conta(n: &str) -> bool {
        !matches!(encaixe_do_nome(n), Some("arma" | "escudo" | "capa"))
    }

    fn medido(m: Modelo3) -> Res<Boneco> {
        Boneco::novo(m, Medida::Altura(100.0), [0.0; 3], &Default::default(), 1.0, conta)
    }

    /// Tira o esqueleto de um modelo que tem um bom, abaixa os braços `graus`, gira o modelo por `q` e mede
    /// quanto as juntas achadas erram, em % da altura.
    fn erro(p: &Path, graus: f32, q: Quat) -> Res<Vec<(&'static str, f32)>> {
        let mut certo = medido(abrir(p)?)?;
        let mut e = certo.esq.take().ok_or("sem esqueleto")?;
        // Braço descido em volta do ombro, a malha junto.
        for (s, ids) in pf_motion::body::ARM.into_iter().enumerate() {
            let ids = ids.map(|b| b as usize);
            let (o, r) = (e.pos[ids[0]], Quat::from_rotation_z(if s == 0 { -1.0 } else { 1.0 } * graus.to_radians()));
            for ob in &mut certo.m.objetos {
                for i in 0..ob.p.len() {
                    let w: f32 = (0..4).filter(|&k| ids.contains(&e.de_no[ob.j[i][k] as usize])).map(|k| ob.w[i][k]).sum();
                    ob.p[i] = ob.p[i].lerp(o + r * (ob.p[i] - o), w.clamp(0.0, 1.0));
                }
            }
            ids.iter().for_each(|&b| e.pos[b] = o + r * (e.pos[b] - o));
        }
        let mut m = sem_ossos(certo.m);
        for o in &mut m.objetos {
            o.p.iter_mut().chain(&mut o.n).for_each(|p| *p = q * *p);
        }
        dar_ossos(&mut m, &conta, None)?;
        let f = medido(m)?.esq.ok_or("ossos criados não foram reconhecidos")?;
        Ok([Hips, Head, ArmL, ForearmL, HandL, ArmR, ForearmR, HandR, ThighL, ShinL, FootL, ThighR, ShinR, FootR].into_iter().map(|b| (b.name(), e.pos[b as usize].distance(f.pos[b as usize]))).collect())
    }

    fn sem_ossos(mut m: Modelo3) -> Modelo3 {
        m.nos = vec![No { nome: "x".into(), pai: None, rep: Affine3A::IDENTITY }];
        m.juntas = vec![false];
        m.glb = None;
        for o in &mut m.objetos {
            (o.j, o.w, o.rigido) = (vec![[0; 4]; o.p.len()], vec![[1.0, 0.0, 0.0, 0.0]; o.p.len()], None);
        }
        m
    }

    /// PF_MODELOS="a.glb;b.vrm" mede também outros arquivos.
    #[test]
    fn acha_as_juntas_de_modelo_sem_ossos() {
        let raiz = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets"));
        let extra = std::env::var("PF_MODELOS").unwrap_or_default();
        let l: Vec<_> = ["modelos3d/Knight.glb", "modelos3d/Barbarian.glb", "mocap/kaykit/Mage.glb"].iter().map(|p| raiz.join(p)).chain(extra.split(';').filter(|s| !s.is_empty()).map(|s| s.into())).collect();
        // Braço aberto, descido, e o arquivo com Z para cima, de costas e de lado.
        let casos = [(0.0, Quat::IDENTITY, 3.0), (45.0, Quat::IDENTITY, 5.5), (0.0, Quat::from_rotation_x(FRAC_PI_2), 3.0), (0.0, Quat::from_rotation_y(PI), 3.0), (0.0, Quat::from_rotation_y(-FRAC_PI_2), 3.0)];
        let mut ruins = vec![];
        for p in &l {
            for (graus, q, teto) in casos {
                let r = erro(p, graus, q).map(|v| (v.iter().map(|x| x.1).sum::<f32>() / v.len() as f32, v.into_iter().max_by(|a, b| a.1.total_cmp(&b.1))));
                println!("{} {graus}° {q:?}: {r:?}", p.display());
                if !matches!(r, Ok((m, Some((_, pior)))) if m < teto && pior < 8.0) {
                    ruins.push(format!("{} {graus}° {q:?}: {r:?}", p.display()));
                }
            }
        }
        assert!(ruins.is_empty(), "{}", ruins.join("\n"));
    }

    fn caixas(l: &[([f32; 3], [f32; 3])]) -> Modelo3 {
        let mut m = Modelo3 { nos: vec![No { nome: "x".into(), pai: None, rep: Affine3A::IDENTITY }], juntas: vec![false], ..Default::default() };
        for (i, (c, t)) in l.iter().enumerate() {
            let (c, t) = (Vec3::from(*c), Vec3::from(*t) * 0.5);
            let mut o = Objeto { nome: format!("caixa{i}"), ..Default::default() };
            for e in 0..3 {
                for s in [-1.0f32, 1.0] {
                    let k = o.p.len() as u32;
                    for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                        let mut v = [0.0; 3];
                        (v[e], v[(e + 1) % 3], v[(e + 2) % 3]) = (s, a, b);
                        o.p.push(c + Vec3::from(v) * t);
                        o.n.push(Vec3::ZERO);
                    }
                    o.tri.extend([[k, k + 1, k + 2], [k, k + 2, k + 3]]);
                }
            }
            (o.j, o.w) = (vec![[0; 4]; o.p.len()], vec![[1.0, 0.0, 0.0, 0.0]; o.p.len()]);
            m.objetos.push(o);
        }
        m
    }

    #[test]
    fn so_da_ossos_a_quem_tem_forma_de_gente() {
        let gente = [([0.0, 90.0, 0.0], [14.0, 16.0, 14.0]), ([0.0, 80.0, 0.0], [6.0, 8.0, 6.0]), ([0.0, 63.0, 0.0], [20.0, 30.0, 12.0]), ([5.0, 24.0, 0.0], [7.0, 48.0, 8.0]), ([-5.0, 24.0, 0.0], [7.0, 48.0, 8.0]), ([26.0, 73.0, 0.0], [34.0, 6.0, 6.0]), ([-26.0, 73.0, 0.0], [34.0, 6.0, 6.0])];
        let mut m = caixas(&gente);
        assert!(dar_ossos(&mut m, &conta, None).is_ok(), "boneco de caixas");
        assert!(medido(m).unwrap().esq.is_some());
        for (nome, l) in [
            ("espada", vec![([0.0, 8.0, 0.0], [4.0, 16.0, 4.0]), ([0.0, 18.0, 0.0], [26.0, 4.0, 5.0]), ([0.0, 60.0, 0.0], [7.0, 80.0, 2.0])]),
            ("quadrupede", vec![([0.0, 30.0, 0.0], [16.0, 16.0, 60.0]), ([0.0, 45.0, 34.0], [12.0, 14.0, 16.0]), ([6.0, 12.0, 24.0], [5.0, 24.0, 5.0]), ([-6.0, 12.0, 24.0], [5.0, 24.0, 5.0]), ([6.0, 12.0, -24.0], [5.0, 24.0, 5.0]), ([-6.0, 12.0, -24.0], [5.0, 24.0, 5.0])]),
            ("bau", vec![([0.0, 20.0, 0.0], [60.0, 40.0, 36.0])]),
            ("arvore", vec![([0.0, 30.0, 0.0], [10.0, 60.0, 10.0]), ([0.0, 75.0, 0.0], [60.0, 50.0, 60.0])]),
            ("poste", vec![([0.0, 50.0, 0.0], [6.0, 100.0, 6.0])]),
            // Braços caídos e colados: não dá para separar do corpo.
            ("bracos colados", vec![gente[0], gente[1], gente[2], gente[3], gente[4], ([13.0, 60.0, 0.0], [6.0, 36.0, 6.0]), ([-13.0, 60.0, 0.0], [6.0, 36.0, 6.0])]),
        ] {
            let mut m = caixas(&l);
            let r = dar_ossos(&mut m, &conta, None);
            assert!(r.is_err(), "{nome}: {r:?}");
            assert_eq!(m.nos.len(), 1, "{nome}: o modelo recusado tem de ficar como veio");
        }
    }
}
