//! Movimentos de quem anda sem patas: gosma, voador, serpente, flutuante, planta e baú.

use super::corpo::{posar, rx, ry, rz, Esqueleto, Pose, Solto};
use super::mover::C::*;
use super::mover::{asas, compor, gotas, jato, ms, onda, suave, Canais, Cena, MovOpt, Roteiro};
use super::Bicho;
use pf_motion::Vec3;
use std::f32::consts::{PI, TAU};

pub fn gosma(b: &Bicho, e: &Esqueleto, mov: &str, o: &MovOpt) -> Cena {
    let k = b.altura;
    let m = |n: &str| b.med(n);
    let (ex, mole) = (o.exagero, m("mole").clamp(0.1, 1.0) * 2.0);
    let (h, q) = (m("salto"), m("passada") / 8.0);
    let s = mole * ex;
    let r = match mov {
        "respira" => Roteiro::ciclo(6, 150, o.quadros, move |p| Canais::de(&[(Estica, 0.075 * s * onda(p, 0.0)), (Torce, 2.0 * s * onda(p, 0.2))])),
        "pulo" => {
            // No chão ela recua com o cenário; no ar recupera a distância.
            let t: Vec<(f32, f32, f32)> = vec![(-0.16, 0.0, -0.5), (-0.30, 0.0, -1.5), (0.30, 0.22, -0.9), (0.14, 0.82, -0.3), (0.0, 1.0, 0.3), (0.20, 0.55, 0.9), (-0.34, 0.0, 1.5), (0.08, 0.0, 0.5)];
            Roteiro::ciclo(8, ms(100.0, m("ritmo")), o.quadros, move |p| {
                let x = p * 8.0;
                let (i, u) = (x as usize % 8, x.fract());
                let (a, c) = (t[i], t[(i + 1) % 8]);
                let l = |a: f32, b: f32| a + (b - a) * u;
                Canais::de(&[(Estica, l(a.0, c.0) * s), (Y, l(a.1, c.1) * h), (Z, l(a.2, c.2) * q), (Torce, 0.0), (Olho, 0.0)])
            })
        }
        "bote" => Roteiro::chaves(&[
            (90, &[(Estica, -0.16), (Z, -0.06)]),
            (330, &[(Estica, -0.38), (Z, -0.14), (Boca, 0.3)]),
            (60, &[(Estica, 0.42), (Y, 0.22), (Z, 0.35), (Arfa, -14.0), (Boca, 1.0)]),
            (60, &[(Estica, 0.16), (Y, 0.42), (Z, 0.95), (Arfa, -10.0), (Boca, 1.0)]),
            (130, &[(Estica, -0.36), (Y, 0.0), (Z, 1.30), (Boca, 0.4), (Gotas, 0.4)]),
            (90, &[(Estica, 0.16), (Z, 1.15), (Y, 0.05), (Gotas, 0.8)]),
            (90, &[(Estica, 0.10), (Z, 0.55), (Y, 0.24)]),
            (90, &[(Estica, -0.18), (Z, 0.05)]),
            (90, &[(Estica, 0.05), (Z, 0.0)]),
        ], o.quadros, ex),
        "dor" => Roteiro::chaves(&[
            (70, &[(Estica, -0.30), (Z, -0.18), (Arfa, 12.0), (Torce, 8.0), (Olho, 1.0), (Gotas, 0.35)]),
            (90, &[(Estica, 0.20), (Z, -0.22), (Arfa, 8.0), (Torce, -6.0), (Olho, 1.0), (Gotas, 0.7)]),
            (90, &[(Estica, -0.12), (Z, -0.12), (Torce, 4.0), (Olho, 1.0)]),
            (90, &[(Estica, 0.04), (Z, -0.04)]),
        ], o.quadros, ex),
        _ => Roteiro::chaves(&[
            (80, &[(Estica, 0.22), (Olho, 1.0), (Gotas, 0.2)]),
            (100, &[(Estica, -0.30), (Olho, 1.0), (Gotas, 0.5)]),
            (100, &[(Estica, -0.52), (Olho, 1.0), (Gotas, 0.8)]),
            (110, &[(Estica, -0.68), (Olho, 1.0)]),
            (120, &[(Estica, -0.78), (Olho, 1.0)]),
            (700, &[(Estica, -0.82), (Olho, 1.0)]),
        ], o.quadros, 1.0),
    };
    let quadros = compor(&r, o.lado, |c, atras, _| {
        let mut p = Pose::parada(e);
        p.raiz = Vec3::new(c[X], (c[Y] * k).round() / k, c[Z]) * k;
        // Área constante: o que perde em altura ganha em largura, até espalhar como poça.
        let alto = 1.0 + c[Estica].max(-0.86);
        let larg = alto.powf(if alto < 1.0 { -0.80 } else { -0.55 }).min(1.75);
        p.esc[0] = Vec3::new(larg, alto, larg);
        p.giro = rx(-c[Arfa]);
        // O alto chega atrasado.
        let q = atras(90.0);
        for (j, i) in [1usize, 2].into_iter().enumerate() {
            let d = (q[Estica] - c[Estica]) * if r.ciclo { 6.0 } else { 0.0 };
            p.rot[i] = rz(q[Torce] * (1.0 + j as f32)) * rx(d);
        }
        p.soltos = gotas(c[Gotas], k, m("largura") * larg * k, p.raiz, "corpo");
        p
    });
    let seg = r.dur / 1000.0;
    let eventos = match mov {
        "bote" => vec![(r.perto(540.0), "golpe".into(), "meio".into())],
        "pulo" => vec![(r.quadros.len() * 2 / 8, "decola".into(), "base".into()), (r.quadros.len() * 6 / 8, "aterrissa".into(), "base".into())],
        _ => vec![],
    };
    Cena { quadros, ciclo: r.ciclo, eventos, vel: if mov == "pulo" { m("passada") * k / seg } else { 0.0 }, origem: String::new() }
}

pub fn voador(b: &Bicho, e: &Esqueleto, mov: &str, o: &MovOpt) -> Cena {
    let k = b.altura;
    let m = |n: &str| b.med(n);
    let ex = o.exagero;
    let ms = |q: f32| (m("batida") * q).round().clamp(25.0, 300.0) as u32;
    let chao = -(m("voo") - 0.16);
    // Desce de uma vez, com a asa aberta; sobe mais devagar, recolhida. No zumbido só há em cima e embaixo.
    let (vezes, amplo) = (m("batidas").round().max(1.0), m("amplo"));
    let bate = move |p: f32| -> [f32; 3] {
        let p = (p * vezes).fract();
        let (sobe, fecha) = if p < 0.42 { ((PI * p / 0.42).cos(), 0.0) } else { let u = (p - 0.42) / 0.58; (-(PI * u).cos(), (PI * u).sin()) };
        // A mão pende do braço: em arco, a asa que aponta para quem olha ainda mostra o pano.
        [12.0 + amplo * sobe, -16.0 + amplo * 0.48 * -onda(p, 0.02), if vezes > 1.0 { 0.0 } else { fecha * 0.55 }]
    };
    let r = match mov {
        "paira" | "voo" => {
            let anda = mov == "voo";
            Roteiro::ciclo(8, ms(125.0), o.quadros, move |p| {
                let [a, pt, f] = bate(p);
                Canais::de(&[(Asa, a * ex), (AsaPonta, pt * ex), (AsaFecha, f), (Y, 0.09 * ex * -(TAU * (p - 0.06)).cos()), (Arfa, if anda { -12.0 } else { 0.0 } + 3.0 * onda(p, 0.1)), (Cabeca, if anda { 8.0 } else { 0.0 } - 3.0 * onda(p, 0.2)), (Cauda, 8.0 * onda(p, 0.2)), (Boca, 0.0)])
            })
        }
        "mergulho" => Roteiro::chaves(&[
            (90, &[(Asa, 30.0), (Y, 0.10), (Z, -0.10), (Arfa, 10.0)]),
            (330, &[(Asa, 58.0), (AsaPonta, 12.0), (Y, 0.34), (Z, -0.24), (Arfa, 22.0), (Cabeca, -10.0), (Boca, 14.0)]),
            (50, &[(Asa, 20.0), (AsaFecha, 0.5), (AsaVarre, -30.0), (Y, -0.10), (Z, 0.35), (Arfa, -34.0), (Cabeca, 22.0), (Boca, 40.0)]),
            (130, &[(Asa, -8.0), (AsaPonta, -44.0), (Y, -0.42), (Z, 0.80), (Arfa, -20.0), (Cabeca, 14.0), (Boca, 6.0)]),
            (90, &[(Asa, 36.0), (Y, -0.30), (Z, 0.72), (Arfa, 6.0), (Boca, 0.0)]),
            (90, &[(Asa, -26.0), (AsaPonta, 12.0), (Y, -0.04), (Z, 0.40), (Arfa, 6.0)]),
            (90, &[(Asa, 40.0), (AsaFecha, 0.3), (Y, 0.04), (Z, 0.12)]),
        ], o.quadros, ex),
        "ferroada" => Roteiro::chaves(&[
            (90, &[(Asa, 40.0), (Y, 0.08), (Z, -0.06), (Arfa, 6.0)]),
            (80, &[(Asa, -30.0), (Y, 0.22), (Z, -0.20), (Arfa, 16.0), (Dobra, 14.0)]),
            (130, &[(Asa, 44.0), (Y, 0.30), (Z, -0.26), (Arfa, 24.0), (Dobra, 26.0)]),
            (130, &[(Asa, -30.0), (Y, 0.32), (Z, -0.28), (Arfa, 26.0), (Dobra, 30.0)]),
            (50, &[(Asa, 40.0), (Y, 0.0), (Z, 0.40), (Arfa, 40.0), (Dobra, 52.0)]),
            (140, &[(Asa, -30.0), (Y, -0.22), (Z, 0.78), (Arfa, 46.0), (Dobra, 60.0)]),
            (90, &[(Asa, 40.0), (Y, -0.10), (Z, 0.60), (Arfa, 24.0), (Dobra, 24.0)]),
            (90, &[(Asa, -30.0), (Y, 0.0), (Z, 0.24), (Arfa, 8.0), (Dobra, 6.0)]),
        ], o.quadros, ex),
        "dor" => Roteiro::chaves(&[
            (70, &[(Asa, -34.0), (AsaPonta, -24.0), (Y, -0.10), (Z, -0.28), (Arfa, 26.0), (Cabeca, -20.0), (Olho, 1.0), (Boca, 18.0)]),
            (100, &[(Asa, 44.0), (AsaFecha, 0.5), (Y, -0.18), (Z, -0.30), (Arfa, 12.0), (Olho, 1.0), (Boca, 8.0)]),
            (90, &[(Asa, -20.0), (AsaPonta, 10.0), (Y, -0.06), (Z, -0.14), (Arfa, 4.0), (Olho, 1.0)]),
            (90, &[(Asa, 40.0), (AsaFecha, 0.3), (Y, 0.0), (Z, -0.04)]),
        ], o.quadros, ex),
        _ => Roteiro::chaves(&[
            (80, &[(Asa, -30.0), (AsaPonta, -20.0), (Y, 0.06), (Z, -0.14), (Arfa, 24.0), (Olho, 1.0), (Boca, 18.0)]),
            (100, &[(Asa, 56.0), (AsaFecha, 0.4), (Y, -0.10), (Z, -0.18), (Rola, 26.0), (Olho, 1.0), (Boca, 10.0)]),
            (90, &[(Asa, 66.0), (AsaFecha, 0.6), (Y, chao * 0.62), (Z, -0.18), (Rola, 64.0), (Arfa, -20.0), (Olho, 1.0)]),
            (90, &[(Asa, 14.0), (AsaPonta, -20.0), (Y, chao), (Z, -0.16), (Rola, 20.0), (Arfa, -60.0), (Olho, 1.0)]),
            (90, &[(Asa, 26.0), (AsaPonta, -8.0), (Y, chao + 0.08), (Z, -0.16), (Rola, 12.0), (Arfa, -56.0), (Olho, 1.0)]),
            (700, &[(Asa, 4.0), (AsaPonta, -10.0), (Y, chao), (Z, -0.16), (Rola, 8.0), (Arfa, -62.0), (Olho, 1.0)]),
        ], o.quadros, 1.0),
    };
    let osso = |n: &str| e.osso(n).unwrap_or(0);
    let (cabeca, mand, ventre) = (osso("cabeca"), osso("mandibula"), osso("ventre"));
    let cauda = e.cadeia("cauda");
    let quadros = compor(&r, o.lado, |c, atras, _| {
        let mut p = Pose::parada(e);
        p.raiz = Vec3::new(c[X] * k, (c[Y] * k).round(), c[Z] * k);
        p.giro = ry(c[Guina]) * rz(c[Rola]) * rx(-c[Arfa]);
        // A cabeça olha para a frente mesmo com o corpo inclinado.
        p.rot[cabeca] = rx(-c[Cabeca] + c[Arfa] * 0.6);
        p.rot[mand] = rx(c[Boca]);
        let q = atras(60.0);
        p.rot[ventre] = rx(-(q[Arfa] - c[Arfa]) * 0.5 - c[Dobra]);
        asas(e, &mut p, c);
        for (j, &i) in cauda.iter().enumerate() {
            let q = atras(50.0 * (j + 1) as f32);
            p.rot[i] = rx(q[Cauda]) * ry(q[CaudaY]);
        }
        for n in ["pata_l", "pata_r"] {
            if let Some(i) = e.osso(n) {
                p.rot[i] = rx(-(q[Arfa]) * 0.8 + q[Cauda]);
            }
        }
        p
    });
    let seg = r.dur / 1000.0;
    let eventos = match mov {
        "mergulho" => vec![(r.perto(470.0), "golpe".into(), "cabeca".into())],
        "ferroada" => vec![(r.perto(480.0), "golpe".into(), cauda.last().map_or("ventre".into(), |&i| e.nos[i].nome.clone()))],
        _ => vec![],
    };
    Cena { quadros, ciclo: r.ciclo, eventos, vel: if mov == "voo" { m("passada") * k / seg } else { 0.0 }, origem: String::new() }
}

/// Para que lado cada vértebra aponta para o corpo cair sobre a curva x = amp·sen(2π(z/onda + fase)): graus em
/// volta do eixo em pé, e o x da primeira. O corpo passa sempre pelos mesmos pontos do chão, como cobra de verdade.
fn curva(n: usize, passo: f32, amp: f32, comp_onda: f32, fase: f32) -> (f32, Vec<f32>) {
    let total = passo * n as f32;
    // A frente ondula menos: a cabeça não chicoteia.
    let x = |z: f32| amp * (0.30 + 0.70 * suave(-z / (total * 0.30))) * (TAU * (z / comp_onda + fase)).sin();
    let mut z = 0.0;
    let g = (0..n)
        .map(|_| {
            let mut dz = passo;
            for _ in 0..3 {
                let dx = x(z - dz) - x(z);
                dz *= passo / (dx * dx + dz * dz).sqrt();
            }
            let dx = x(z - dz) - x(z);
            z -= dz;
            (-dx).atan2(dz).to_degrees()
        })
        .collect();
    (x(0.0), g)
}

pub fn serpente(b: &Bicho, e: &Esqueleto, mov: &str, o: &MovOpt) -> Cena {
    let k = b.altura;
    let m = |n: &str| b.med(n);
    let ex = o.exagero;
    let ritmo = m("ritmo");
    let (corpo, pesc) = (e.cadeia("corpo"), e.cadeia("pescoco"));
    let n = corpo.len();
    let comp_onda = m("comprimento") * k / m("ondas").max(0.3);
    // Um ciclo da onda é o que ela anda; em px inteiros por quadro, o rastro não treme.
    let nq = o.quadros.unwrap_or(8);
    let anda_onda = super::mover::passada_inteira(comp_onda * 0.86, nq);
    let ergue = m("pescoco_ang") + m("pescoco_curva") * (pesc.len().max(1) - 1) as f32 * 0.5;
    let r = match mov {
        "respira" => Roteiro::ciclo(8, 150, o.quadros, move |p| Canais::de(&[(Pescoco, 4.0 * ex * onda(p, 0.0)), (PescocoY, 9.0 * ex * onda(p, 0.1)), (CabecaY, -7.0 * ex * onda(p, 0.2)), (Cabeca, -3.0 * ex * onda(p, 0.1)), (Onda, 0.05 * ex * onda(p, 0.2)), (Lingua, if (0.25..0.62).contains(&p) { 0.6 } else { 0.0 }), (Encolhe, 0.05 * ex * onda(p, 0.0))])),
        "onda" => Roteiro::ciclo(8, ms(100.0, ritmo), o.quadros, move |p| Canais::de(&[(Pescoco, -12.0 + 2.0 * onda(p, 0.0)), (Cabeca, 10.0), (PescocoY, 6.0 * ex * onda(p, 0.12)), (Lingua, if (0.5..0.8).contains(&p) { 0.6 } else { 0.0 })])),
        "rasteja" => Roteiro::ciclo(8, ms(110.0, ritmo), o.quadros, move |p| Canais::de(&[(Encolhe, 1.0), (Pescoco, -8.0 + 14.0 * ex * onda(p, 0.1)), (Cabeca, 6.0 - 10.0 * ex * onda(p, 0.2)), (Boca, 6.0 * (0.5 + 0.5 * onda(p, 0.0)))])),
        "bote" => Roteiro::chaves(&[
            (100, &[(Pescoco, 6.0), (Cabeca, -4.0), (Lingua, 0.6)]),
            (380, &[(Z, -0.14), (Pescoco, 26.0), (Dobra, 34.0), (Cabeca, -20.0), (Onda, 0.45), (Boca, 16.0)]),
            (50, &[(Z, 0.20), (Pescoco, -44.0), (Dobra, -10.0), (Cabeca, 34.0), (Onda, -0.35), (Boca, 54.0)]),
            (140, &[(Z, 0.42), (Pescoco, -62.0), (Dobra, -14.0), (Cabeca, 46.0), (Onda, -0.55), (Boca, 20.0)]),
            (90, &[(Z, 0.34), (Pescoco, -46.0), (Cabeca, 36.0), (Onda, -0.40), (Boca, 8.0)]),
            (100, &[(Z, 0.14), (Pescoco, -14.0), (Dobra, 10.0), (Cabeca, 10.0), (Onda, -0.10)]),
            (100, &[(Z, 0.02), (Pescoco, 2.0)]),
        ], o.quadros, ex),
        "dor" => Roteiro::chaves(&[
            (70, &[(Z, -0.16), (Pescoco, 34.0), (Cabeca, -34.0), (CabecaY, 20.0), (Boca, 40.0), (Olho, 1.0), (Onda, 0.35), (PescocoY, 16.0)]),
            (110, &[(Z, -0.18), (Pescoco, 10.0), (Dobra, 24.0), (Cabeca, -16.0), (Boca, 16.0), (Olho, 1.0), (Onda, 0.20), (PescocoY, -8.0)]),
            (100, &[(Z, -0.08), (Pescoco, 4.0), (Onda, 0.10), (PescocoY, 4.0)]),
            (90, &[(Z, -0.02)]),
        ], o.quadros, ex),
        _ => Roteiro::chaves(&[
            (80, &[(Pescoco, 34.0), (Cabeca, -20.0), (Boca, 44.0), (Olho, 1.0), (Onda, 0.30)]),
            (110, &[(Pescoco, 16.0), (PescocoY, 30.0), (Cabeca, -10.0), (Boca, 24.0), (Olho, 1.0), (Onda, 0.10)]),
            (80, &[(Pescoco, -ergue * 0.55), (PescocoY, 44.0), (Cabeca, 10.0), (Boca, 14.0), (Olho, 1.0)]),
            (90, &[(Pescoco, -ergue - 4.0), (PescocoY, 50.0), (Cabeca, ergue * 0.2), (Boca, 10.0), (Olho, 1.0), (Onda, -0.10)]),
            (90, &[(Pescoco, -ergue + 6.0), (PescocoY, 50.0), (Cabeca, ergue * 0.1), (Boca, 6.0), (Olho, 1.0), (Onda, -0.14)]),
            (700, &[(Pescoco, -ergue - 4.0), (PescocoY, 50.0), (Cabeca, ergue * 0.2), (Boca, 8.0), (Lingua, 0.45), (Olho, 1.0), (Onda, -0.16)]),
        ], o.quadros, 1.0),
    };
    let osso = |n: &str| e.osso(n).unwrap_or(0);
    let (cabeca, mand, lingua) = (osso("cabeca"), osso("mandibula"), osso("lingua"));
    let quadros = compor(&r, o.lado, |c, atras, ph| {
        let mut p = Pose::parada(e);
        // Parada, a curva fica no lugar; andando, corre para trás na velocidade em que o corpo avança.
        let anda = if mov == "onda" { ph } else { 0.0 };
        let (x0, g) = curva(n, m("comprimento") * k / n as f32, m("onda") * k * (1.0 + c[Onda]), comp_onda, 0.12 + anda);
        p.raiz = Vec3::new(c[X] * k + x0, (c[Y] * k).round(), c[Z] * k);
        for (j, &i) in corpo.iter().enumerate() {
            p.rot[i] = ry(g[j] - if j > 0 { g[j - 1] } else { 0.0 });
        }
        if c[Encolhe] != 0.0 {
            // A onda de encolher corre da cauda para a cabeça; o gomo curto engorda.
            let a = 0.26 * ex * c[Encolhe];
            let mut antes = Vec3::ONE;
            for (j, &i) in corpo.iter().enumerate() {
                let l = 1.0 + a * (TAU * (ph + j as f32 / n as f32 * 0.95)).cos();
                let s = Vec3::new(l.powf(-0.7), l.powf(-0.7), l);
                p.esc[i] = s / antes;
                if j == 0 {
                    p.esc[pesc[0]] = Vec3::ONE / s;
                }
                antes = s;
            }
        }
        // Dobra em S: os gomos de baixo deitam para trás e os de cima para a frente.
        let np = pesc.len().max(1) as f32;
        for (j, &i) in pesc.iter().enumerate() {
            let q = atras(j as f32 * 25.0);
            let s = if np > 1.0 { 1.0 - 2.0 * j as f32 / (np - 1.0) } else { 0.0 };
            p.rot[i] = ry(if j == 0 { -g[0] } else { 0.0 }) * ry(q[PescocoY] / np) * rx(-q[Pescoco] / np - q[Dobra] * s);
        }
        p.rot[cabeca] = rx(-c[Cabeca]) * ry(c[CabecaY]);
        p.rot[mand] = rx(c[Boca]);
        p.esc[lingua].z = c[Lingua].clamp(0.04, 1.0);
        p
    });
    let seg = r.dur / 1000.0;
    let eventos = if mov == "bote" { vec![(r.perto(530.0), "golpe".into(), "cabeca".into())] } else { vec![] };
    let vel = match mov { "onda" => anda_onda / seg, "rasteja" => m("passada") * k / seg, _ => 0.0 };
    Cena { quadros, ciclo: r.ciclo, eventos, vel, origem: String::new() }
}

pub fn flutuante(b: &Bicho, e: &Esqueleto, mov: &str, o: &MovOpt) -> Cena {
    let k = b.altura;
    let m = |n: &str| b.med(n);
    let (ex, ritmo) = (o.exagero, m("ritmo"));
    let bal = m("balanco") * ex;
    let chao = -(m("voo") - 0.18);
    let r = match mov {
        "flutua" => Roteiro::ciclo(8, ms(120.0, ritmo), o.quadros, move |p| Canais::de(&[(Y, bal * onda(p, 0.0)), (Cauda, 5.0 * ex * onda(p, 0.1)), (CaudaY, 12.0 * ex * onda(p, 0.0)), (Braco, 8.0 * ex * onda(p, 0.2)), (BracoZ, 4.0 * ex * onda(p, 0.1)), (Cabeca, 2.0 * ex * onda(p, 0.2)), (Rola, 1.5 * ex * onda(p, 0.3)), (Boca, 4.0 * (0.5 + 0.5 * onda(p, 0.1)))])),
        "desliza" => Roteiro::ciclo(8, ms(100.0, ritmo), o.quadros, move |p| Canais::de(&[(Y, bal * onda(p, 0.0)), (Arfa, -13.0 * ex), (Cabeca, 9.0 * ex), (Cauda, 26.0 * ex + 6.0 * ex * onda(p, 0.1)), (CaudaY, 16.0 * ex * onda(p, 0.0)), (Braco, 16.0 + 8.0 * ex * onda(p, 0.2)), (BracoZ, 4.0 * ex * onda(p, 0.1))])),
        "investida" => Roteiro::chaves(&[
            (90, &[(Z, -0.05), (Arfa, 5.0), (Braco, 20.0)]),
            (360, &[(Z, -0.20), (Y, 0.08), (Arfa, 18.0), (Cabeca, -10.0), (Braco, 128.0), (BracoZ, 24.0), (Boca, 14.0), (Cauda, -16.0)]),
            (60, &[(Z, 0.36), (Y, 0.02), (Arfa, -20.0), (Cabeca, 12.0), (Braco, 104.0), (BracoZ, 6.0), (Boca, 40.0), (Cauda, 40.0)]),
            (140, &[(Z, 0.72), (Y, -0.08), (Arfa, -30.0), (Cabeca, 18.0), (Braco, 62.0), (BracoZ, -8.0), (Boca, 26.0), (Cauda, 48.0)]),
            (90, &[(Z, 0.62), (Y, -0.05), (Arfa, -16.0), (Cabeca, 10.0), (Braco, 44.0), (Boca, 10.0), (Cauda, 24.0)]),
            (90, &[(Z, 0.28), (Arfa, 0.0), (Braco, 20.0), (Cauda, -4.0)]),
            (100, &[(Z, 0.04), (Arfa, 3.0), (Cauda, -8.0)]),
        ], o.quadros, ex),
        "soco" => Roteiro::chaves(&[
            (100, &[(Y, -0.03), (Arfa, 4.0), (Braco, 20.0)]),
            (420, &[(Z, -0.10), (Y, 0.08), (Arfa, 16.0), (Cabeca, -8.0), (Braco, 158.0), (BracoZ, 14.0), (Boca, 20.0)]),
            (60, &[(Z, 0.16), (Y, 0.0), (Arfa, -12.0), (Braco, 96.0), (BracoZ, 2.0), (Boca, 30.0)]),
            (160, &[(Z, 0.28), (Y, -0.12), (Arfa, -26.0), (Cabeca, 14.0), (Braco, 40.0), (BracoZ, -10.0), (Boca, 20.0)]),
            (100, &[(Z, 0.26), (Y, -0.10), (Arfa, -20.0), (Cabeca, 10.0), (Braco, 36.0), (BracoZ, -6.0)]),
            (100, &[(Z, 0.10), (Arfa, -4.0), (Braco, 16.0)]),
            (100, &[(Z, 0.01), (Arfa, 2.0)]),
        ], o.quadros, ex),
        "conjura" => Roteiro::chaves(&[
            (100, &[(Braco, 24.0), (BracoZ, 8.0)]),
            (180, &[(Y, 0.03), (Arfa, 6.0), (Braco, 66.0), (BracoZ, 26.0), (Sopro, 0.10)]),
            (220, &[(Y, 0.05), (Arfa, 9.0), (Braco, 80.0), (BracoZ, 34.0), (Boca, 10.0), (Sopro, 0.24)]),
            (60, &[(Z, 0.08), (Arfa, -10.0), (Braco, 92.0), (BracoZ, 2.0), (Boca, 30.0), (Sopro, 0.50)]),
            (120, &[(Z, 0.12), (Arfa, -14.0), (Braco, 88.0), (BracoZ, 0.0), (Boca, 26.0), (Sopro, 0.80)]),
            (100, &[(Z, 0.08), (Arfa, -8.0), (Braco, 60.0), (BracoZ, 4.0), (Sopro, 1.0)]),
            (100, &[(Z, 0.02), (Braco, 20.0)]),
        ], o.quadros, ex),
        "dor" => Roteiro::chaves(&[
            (70, &[(Z, -0.22), (Y, 0.03), (Arfa, 22.0), (Cabeca, -16.0), (CabecaY, 12.0), (Olho, 1.0), (Boca, 26.0), (Braco, 50.0), (BracoZ, 40.0), (Cauda, -30.0)]),
            (110, &[(Z, -0.24), (Arfa, 8.0), (Olho, 1.0), (Boca, 10.0), (Braco, 24.0), (BracoZ, 20.0), (Cauda, 14.0)]),
            (100, &[(Z, -0.10), (Arfa, 2.0), (Cauda, 8.0)]),
            (90, &[(Z, -0.02)]),
        ], o.quadros, ex),
        "dissolve" => Roteiro::chaves(&[
            (90, &[(Z, -0.10), (Arfa, 16.0), (Olho, 1.0), (Boca, 34.0), (Braco, 70.0), (BracoZ, 40.0)]),
            (120, &[(Z, -0.12), (Y, 0.02), (Arfa, 6.0), (Boca, 30.0), (Braco, 90.0), (BracoZ, 30.0), (Desfaz, 0.18)]),
            (120, &[(Z, -0.12), (Y, 0.05), (Boca, 26.0), (Braco, 100.0), (BracoZ, 24.0), (Desfaz, 0.38)]),
            (120, &[(Z, -0.12), (Y, 0.09), (Boca, 22.0), (Braco, 100.0), (BracoZ, 20.0), (Desfaz, 0.58)]),
            (130, &[(Z, -0.12), (Y, 0.13), (Boca, 18.0), (Braco, 96.0), (BracoZ, 18.0), (Desfaz, 0.76)]),
            (150, &[(Z, -0.12), (Y, 0.16), (Boca, 14.0), (Braco, 90.0), (BracoZ, 16.0), (Desfaz, 0.90)]),
        ], o.quadros, 1.0),
        "desmorona" => Roteiro::chaves(&[
            (90, &[(Z, -0.10), (Arfa, 14.0), (Olho, 1.0), (Braco, 40.0), (BracoZ, 30.0)]),
            (160, &[(Z, -0.12), (Y, 0.02), (Arfa, 6.0), (Olho, 1.0), (Braco, 24.0), (BracoZ, 20.0), (Desaba, 0.10)]),
            (80, &[(Z, -0.12), (Olho, 1.0), (Braco, 20.0), (BracoZ, 16.0), (Desaba, 0.42)]),
            (80, &[(Z, -0.12), (Olho, 1.0), (Braco, 16.0), (BracoZ, 14.0), (Desaba, 0.72)]),
            (100, &[(Z, -0.12), (Olho, 1.0), (Braco, 12.0), (BracoZ, 12.0), (Desaba, 0.94)]),
            (700, &[(Z, -0.12), (Olho, 1.0), (Braco, 12.0), (BracoZ, 12.0), (Desaba, 1.0)]),
        ], o.quadros, 1.0),
        _ => Roteiro::chaves(&[
            (80, &[(Z, -0.14), (Y, 0.06), (Arfa, 20.0), (Olho, 1.0), (Boca, 34.0), (Braco, 60.0), (BracoZ, 40.0)]),
            (90, &[(Z, -0.18), (Y, chao * 0.42), (Arfa, 26.0), (Rola, 14.0), (Olho, 1.0), (Boca, 20.0), (Braco, 40.0), (Cauda, -30.0)]),
            (80, &[(Z, -0.18), (Y, chao), (Arfa, 8.0), (Rola, 24.0), (Olho, 1.0), (Boca, 4.0), (Braco, 10.0), (Cauda, -60.0)]),
            (90, &[(Z, -0.14), (Y, chao + 0.10), (Arfa, -10.0), (Rola, 34.0), (Olho, 1.0), (Boca, 16.0), (Braco, 24.0), (Cauda, -50.0)]),
            (90, &[(Z, -0.10), (Y, chao), (Arfa, -16.0), (Rola, 48.0), (Olho, 1.0), (Boca, 6.0), (Braco, 0.0), (Cauda, -70.0)]),
            (700, &[(Z, -0.08), (Y, chao), (Arfa, -18.0), (Rola, 56.0), (Olho, 1.0), (Boca, 12.0), (Cauda, -76.0)]),
        ], o.quadros, 1.0),
    };
    let osso = |n: &str| e.osso(n).unwrap_or(0);
    let (cabeca, mand, saia) = (osso("cabeca"), osso("mandibula"), e.cadeia("saia"));
    let giros = m("orbita_n").round().max(1.0);
    let quadros = compor(&r, o.lado, |c, atras, ph| {
        let mut p = Pose::parada(e);
        p.raiz = Vec3::new(c[X] * k, (c[Y] * k).round(), c[Z] * k);
        p.giro = ry(c[Guina]) * rx(-c[Arfa]) * rz(c[Rola]);
        p.rot[cabeca] = rx(-c[Cabeca]) * ry(c[CabecaY]);
        p.rot[mand] = rx(c[Boca]);
        for (j, &i) in saia.iter().enumerate() {
            // Cada gomo atrasa mais: a ponta chicoteia por último.
            let q = atras((j + 1) as f32 * 90.0);
            let f = (0.5 + j as f32 * 0.5) / saia.len() as f32;
            p.rot[i] = rx(q[Cauda] * f * 1.2) * rz(q[CaudaY] * f * 1.4);
        }
        for (n, s) in [("l", 1.0f32), ("r", -1.0)] {
            if let (Some(a), Some(h)) = (e.osso(&format!("braco_{n}")), e.osso(&format!("mao_{n}"))) {
                let q = atras(50.0);
                p.rot[a] = rz(s * c[BracoZ]) * rx(-c[Braco]);
                p.rot[h] = rx(-(q[Braco] - c[Braco]) * 0.3 + c[Braco].min(90.0) * 0.30);
            }
        }
        if let Some(i) = e.osso("eixo") {
            p.rot[i] = ry(360.0 / giros * ph);
        }
        if mov == "conjura" && c[Sopro] > 0.0 {
            p.soltos = bola_na_mao(e, &p, c[Sopro], k);
        }
        p
    });
    let seg = r.dur / 1000.0;
    let eventos = match mov {
        "investida" => vec![(r.perto(510.0), "golpe".into(), "cabeca".into())],
        "soco" => vec![(r.perto(580.0), "golpe".into(), "mao_l".into())],
        "conjura" => vec![(r.perto(560.0), "golpe".into(), "cabeca".into())],
        _ => vec![],
    };
    Cena { quadros, ciclo: r.ciclo, eventos, vel: if mov == "desliza" { m("passada") * k / seg } else { 0.0 }, origem: String::new() }
}

/// Bola que cresce entre as mãos (ou à frente do rosto) até 0,4 e daí sai voando.
fn bola_na_mao(e: &Esqueleto, p: &Pose, t: f32, k: f32) -> Vec<Solto> {
    let j = posar(e, p);
    let de = match (e.osso("mao_l"), e.osso("mao_r")) {
        (Some(a), Some(b)) => (j[a].b + j[b].b) * 0.5,
        _ => e.osso("cabeca").map_or(Vec3::Y * k, |c| j[c].b),
    } + Vec3::Z * 0.10 * k;
    let sai = ((t - 0.4) / 0.6).max(0.0);
    let r = (0.13 * k * (t / 0.3).clamp(0.3, 1.0)).max(1.5);
    let mut l = vec![Solto { p: de + Vec3::Z * sai * 1.1 * k, r, cor: "sopro".into() }];
    if sai > 0.2 {
        l.push(Solto { p: de + Vec3::new(0.05, 0.05, sai * 1.1 - 0.24) * k, r: r * 0.55, cor: "sopro".into() });
    }
    l
}

pub fn planta(b: &Bicho, e: &Esqueleto, mov: &str, o: &MovOpt) -> Cena {
    let k = b.altura;
    let m = |n: &str| b.med(n);
    let (ex, ritmo) = (o.exagero, m("ritmo"));
    let al = m("alcance");
    let r = match mov {
        "balanca" => Roteiro::ciclo(8, ms(125.0, ritmo), o.quadros, move |p| Canais::de(&[(Pescoco, 5.0 * ex * onda(p, 0.0)), (CabecaR, 5.0 * ex * onda(p, 0.1)), (PescocoY, 6.0 * ex * onda(p, 0.25)), (Cabeca, 3.0 * ex * onda(p, 0.2)), (Boca, 17.0 + 7.0 * ex * onda(p, 0.1)), (Braco, 4.0 * ex * onda(p, 0.15))])),
        "bote" => Roteiro::chaves(&[
            (100, &[(Pescoco, -8.0), (Dobra, 6.0), (Boca, 6.0)]),
            (400, &[(Pescoco, -26.0), (Dobra, 26.0), (Cabeca, -6.0), (Boca, 30.0), (Braco, 14.0), (Estica, -0.10)]),
            (50, &[(Pescoco, 62.0 * al), (Dobra, -12.0), (Cabeca, 4.0), (Boca, 62.0), (Estica, 0.30 * al), (Braco, -10.0)]),
            (150, &[(Pescoco, 84.0 * al), (Dobra, -16.0), (Cabeca, 0.0), (Boca, 4.0), (Estica, 0.38 * al), (Braco, -14.0)]),
            (90, &[(Pescoco, 66.0 * al), (Dobra, -6.0), (CabecaR, 10.0), (Boca, 10.0), (Estica, 0.20 * al)]),
            (100, &[(Pescoco, 20.0), (Dobra, 6.0), (Boca, 6.0), (Estica, 0.04)]),
            (100, &[(Pescoco, -5.0)]),
        ], o.quadros, ex),
        "cospe" => Roteiro::chaves(&[
            (100, &[(Pescoco, -8.0)]),
            (380, &[(Pescoco, -24.0), (Dobra, 20.0), (Cabeca, -14.0), (Boca, 4.0), (Braco, 16.0), (Estica, -0.08), (Gotas, 1.0)]),
            (60, &[(Pescoco, 24.0), (Dobra, -8.0), (Cabeca, 6.0), (Boca, 46.0), (Sopro, 0.30), (Estica, 0.06)]),
            (110, &[(Pescoco, 28.0), (Dobra, -8.0), (Cabeca, 6.0), (Boca, 40.0), (Sopro, 0.62)]),
            (100, &[(Pescoco, 16.0), (Boca, 20.0), (Sopro, 0.95)]),
            (110, &[(Pescoco, 2.0), (Boca, 4.0)]),
        ], o.quadros, ex),
        "dor" => Roteiro::chaves(&[
            (70, &[(Pescoco, -34.0), (PescocoY, 14.0), (Cabeca, -14.0), (Boca, 34.0), (Olho, 1.0), (Braco, 20.0), (Estica, -0.06)]),
            (110, &[(Pescoco, -20.0), (PescocoY, -10.0), (Dobra, 14.0), (Boca, 14.0), (Olho, 1.0), (Braco, 8.0)]),
            (100, &[(Pescoco, 8.0), (PescocoY, 5.0)]),
            (90, &[(Pescoco, -3.0)]),
        ], o.quadros, ex),
        _ => Roteiro::chaves(&[
            (90, &[(Pescoco, -30.0), (Cabeca, -20.0), (Boca, 44.0), (Olho, 1.0), (Braco, 16.0)]),
            (130, &[(Pescoco, 6.0), (PescocoY, 20.0), (Dobra, 10.0), (Boca, 26.0), (Olho, 1.0), (Braco, 0.0)]),
            (110, &[(Pescoco, 66.0), (PescocoY, 36.0), (Cabeca, -6.0), (Boca, 20.0), (Olho, 1.0), (Braco, -12.0)]),
            (90, &[(Pescoco, 112.0), (PescocoY, 44.0), (Cabeca, -14.0), (Boca, 12.0), (Olho, 1.0), (Braco, -22.0)]),
            (90, &[(Pescoco, 104.0), (PescocoY, 44.0), (Cabeca, -12.0), (Boca, 20.0), (Olho, 1.0), (Braco, -20.0)]),
            (700, &[(Pescoco, 114.0), (PescocoY, 44.0), (Cabeca, -14.0), (Boca, 16.0), (Olho, 1.0), (Braco, -26.0)]),
        ], o.quadros, 1.0),
    };
    let osso = |n: &str| e.osso(n).unwrap_or(0);
    let (cabeca, mand, caule) = (osso("cabeca"), osso("mandibula"), e.cadeia("caule"));
    let n = caule.len() as f32;
    let quadros = compor(&r, o.lado, |c, atras, _| {
        let mut p = Pose::parada(e);
        let mut soma = 0.0;
        for (j, &i) in caule.iter().enumerate() {
            // A raiz manda, a ponta atrasa.
            let q = atras(j as f32 * 45.0);
            let t = j as f32 / (n - 1.0).max(1.0);
            let g = q[Pescoco] * (0.6 + 0.8 * t) / n + q[Dobra] * (2.0 * t - 1.0) * 2.0 / n;
            soma += g;
            p.rot[i] = ry(if j == 0 { q[PescocoY] } else { 0.0 }) * rx(g);
            p.esc[i] = if j == 0 { Vec3::new(1.0, 1.0 + q[Estica], 1.0 + q[Estica]) } else { Vec3::ONE };
        }
        // A boca continua apontando para a frente; a cabeça não estica com o caule.
        let q = atras(60.0);
        p.rot[cabeca] = rx(-soma * 0.92 - q[Cabeca]) * rz(q[CabecaR]);
        p.esc[cabeca] = Vec3::new(1.0, 1.0 / (1.0 + c[Estica]), 1.0 / (1.0 + c[Estica]));
        p.rot[mand] = rx(c[Boca]);
        for i in 1..=4 {
            for (l, s) in [("l", 1.0f32), ("r", -1.0)] {
                if let Some(f) = e.osso(&format!("folha{i}_{l}")) {
                    p.rot[f] = rz(s * (q[Braco] + if r.ciclo { 2.0 * onda(i as f32 * 0.3, 0.0) * q[Braco] * 0.2 } else { 0.0 }));
                }
            }
        }
        if mov == "cospe" {
            p.soltos = jato(e, &p, c[Sopro], 1.1 * k, 0.11 * k, 3);
        }
        p
    });
    let eventos = match mov {
        "bote" => vec![(r.perto(550.0), "golpe".into(), "cabeca".into())],
        "cospe" => vec![(r.perto(480.0), "golpe".into(), "cabeca".into())],
        _ => vec![],
    };
    Cena { quadros, ciclo: r.ciclo, eventos, vel: 0.0, origem: String::new() }
}

pub fn bau(b: &Bicho, e: &Esqueleto, mov: &str, o: &MovOpt) -> Cena {
    let k = b.altura;
    let m = |n: &str| b.med(n);
    let (ex, ritmo) = (o.exagero, m("ritmo"));
    let (h, q) = (m("salto"), m("passada") / 8.0);
    let r = match mov {
        "disfarca" => Roteiro::ciclo(8, 160, o.quadros, move |p| Canais::de(&[(Boca, 25.0 + 7.0 * ex * onda(p, 0.0)), (Estica, 0.02 * ex * onda(p, 0.1)), (Lingua, 0.55 + 0.15 * ex * onda(p, 0.2))])),
        "pulo" => {
            let t: [[f32; 5]; 8] = [
                // estica, y, z, tampa, arfa
                [-0.06, 0.0, -0.5, 14.0, 0.0],
                [-0.14, 0.0, -1.5, 8.0, 4.0],
                [0.10, 0.24, -0.9, 16.0, 8.0],
                [0.05, 0.84, -0.3, 26.0, 3.0],
                [0.0, 1.0, 0.3, 40.0, -3.0],
                [0.06, 0.55, 0.9, 50.0, -8.0],
                [-0.15, 0.0, 1.5, 28.0, -4.0],
                [0.03, 0.0, 0.5, 8.0, 0.0],
            ];
            Roteiro::ciclo(8, ms(95.0, ritmo), o.quadros, move |p| {
                let x = p * 8.0;
                let (i, u) = (x as usize % 8, x.fract());
                let v = |j: usize| t[i][j] + (t[(i + 1) % 8][j] - t[i][j]) * u;
                Canais::de(&[(Estica, v(0) * ex), (Y, v(1) * h), (Z, v(2) * q), (Boca, v(3)), (Arfa, v(4) * ex), (Lingua, 0.7)])
            })
        }
        "mordida" => Roteiro::chaves(&[
            (90, &[(Estica, -0.08), (Boca, 8.0), (Lingua, 0.3)]),
            (380, &[(Z, -0.12), (Estica, -0.12), (Arfa, 12.0), (Boca, 78.0), (Lingua, 0.8)]),
            (60, &[(Z, 0.30), (Y, 0.24), (Estica, 0.10), (Arfa, -10.0), (Boca, 88.0), (Lingua, 1.25)]),
            (140, &[(Z, 0.62), (Estica, -0.12), (Arfa, -12.0), (Boca, 5.0), (Lingua, 0.3)]),
            (90, &[(Z, 0.58), (Estica, 0.05), (Arfa, -4.0), (Boca, 22.0), (Lingua, 0.5)]),
            (90, &[(Z, 0.28), (Y, 0.12), (Boca, 30.0), (Lingua, 0.6)]),
            (100, &[(Estica, -0.08), (Boca, 14.0), (Lingua, 0.55)]),
        ], o.quadros, ex),
        "dor" => Roteiro::chaves(&[
            (70, &[(Z, -0.18), (Y, 0.04), (Arfa, 16.0), (Estica, -0.10), (Boca, 46.0), (Olho, 1.0), (Lingua, 1.1), (Rola, 6.0)]),
            (110, &[(Z, -0.20), (Estica, 0.05), (Arfa, 4.0), (Boca, 16.0), (Olho, 1.0), (Lingua, 0.6)]),
            (100, &[(Z, -0.09), (Boca, 24.0), (Lingua, 0.5)]),
            (90, &[(Z, -0.02), (Boca, 16.0), (Lingua, 0.55)]),
        ], o.quadros, ex),
        _ => Roteiro::chaves(&[
            (80, &[(Z, -0.10), (Y, 0.10), (Arfa, 14.0), (Boca, 70.0), (Olho, 1.0), (Lingua, 1.0)]),
            (100, &[(Z, -0.14), (Estica, -0.14), (Boca, 30.0), (Olho, 1.0), (Lingua, 0.9)]),
            (90, &[(Z, -0.14), (Estica, 0.05), (Boca, 110.0), (Olho, 1.0), (Lingua, 1.1), (Rola, -4.0)]),
            (90, &[(Z, -0.14), (Estica, -0.05), (Boca, 142.0), (Olho, 1.0), (Lingua, 1.2)]),
            (90, &[(Z, -0.14), (Estica, 0.02), (Boca, 134.0), (Olho, 1.0), (Lingua, 1.2)]),
            (700, &[(Z, -0.14), (Boca, 140.0), (Olho, 1.0), (Lingua, 1.2)]),
        ], o.quadros, 1.0),
    };
    let tampa = e.osso("tampa").unwrap_or(0);
    let lingua = e.cadeia("lingua");
    let quadros = compor(&r, o.lado, |c, atras, _| {
        let mut p = Pose::parada(e);
        p.raiz = Vec3::new(c[X] * k, (c[Y] * k).round(), c[Z] * k);
        let alto = 1.0 + c[Estica];
        p.esc[0] = Vec3::new(alto.powf(-0.5), alto, alto.powf(-0.5));
        p.giro = rx(-c[Arfa]) * rz(c[Rola]);
        // Inclinado, apoia-se na quina, não no meio.
        p.raiz.y += (c[Arfa].to_radians().sin().abs() * m("fundo") * 0.5 + c[Rola].to_radians().sin().abs() * 0.4) * k;
        p.rot[tampa] = rx(-c[Boca].max(0.0));
        for (j, &i) in lingua.iter().enumerate() {
            let q = atras((j + 1) as f32 * 50.0);
            let s = q[Lingua].max(0.05);
            p.esc[i] = if j == 0 { Vec3::new(1.0, s, s) } else { Vec3::ONE };
            // Esticada, a língua sai reta; mole, cai pela frente.
            p.rot[i] = rx(if j > 1 { -34.0 * (q[Lingua] - 0.8).max(0.0) } else { 0.0 } - q[Arfa] * 0.4);
        }
        p
    });
    let seg = r.dur / 1000.0;
    let eventos = match mov {
        "mordida" => vec![(r.perto(530.0), "golpe".into(), "tampa".into())],
        "pulo" => vec![(r.quadros.len() * 2 / 8, "decola".into(), "base".into()), (r.quadros.len() * 6 / 8, "aterrissa".into(), "base".into())],
        _ => vec![],
    };
    Cena { quadros, ciclo: r.ciclo, eventos, vel: if mov == "pulo" { m("passada") * k / seg } else { 0.0 }, origem: String::new() }
}
