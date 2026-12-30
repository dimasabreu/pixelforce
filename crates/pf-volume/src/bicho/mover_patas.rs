//! Movimentos de quem anda com patas: quadrúpede, bípede e artrópode.

use super::corpo::{rx, ry, rz, Esqueleto, Pe, Pose};
use super::mover::C::*;
use super::mover::{ao_alcance, asas, compor, jato, ms, onda, passada_inteira, Canais, Cena, Marcha, MovOpt, Roteiro};
use super::Bicho;
use pf_motion::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// Pata parada no lugar, ou aonde os canais a levam.
fn pe_de_canal(c: &Canais, casa: Vec3, tras: bool, mao: bool, k: f32) -> Pe {
    let (z, y) = if tras { (c[TrasZ], c[TrasY]) } else { (c[FrenteZ], c[FrenteY]) };
    let (mx, my, mz) = if mao { (c[MaoX], c[MaoY], c[MaoZ]) } else { (0.0, 0.0, 0.0) };
    let solta = c[Solta] > 0.5;
    let sobe = (y + my).clamp(0.0, 0.5);
    Pe { alvo: casa + Vec3::new(mx, y + my, z + mz) * k, calcanhar: if solta { 30.0 } else { 120.0 * sobe }, dedos: if solta { 40.0 } else { 90.0 * sobe }, no_corpo: solta }
}

/// Sobe e desce que não some no arredondamento: em bicho pequeno, 1 px.
fn um_px(v: f32, k: f32) -> f32 {
    v.max(1.0 / k)
}

pub fn quadrupede(b: &Bicho, e: &Esqueleto, mov: &str, o: &MovOpt) -> Cena {
    let k = b.altura;
    let m = |n: &str| b.med(n);
    let (ex, peso) = (o.exagero, m("peso").clamp(0.0, 1.0));
    let leve = 1.0 - peso;
    let ritmo = m("ritmo");
    let ms = |q: f32| ms(q, ritmo);
    // Barriga no chão.
    let baixo = -(m("dorso") - 0.20);
    let deita = m("pescoco_ang") + 14.0;
    let ond = m("ondula") * ex;
    let (r, marcha): (Roteiro, Option<Marcha>) = match mov {
        "respira" => (Roteiro::ciclo(6, 170, o.quadros, move |p| Canais::de(&[(Y, -um_px(0.012, k) * ex * (0.5 - 0.5 * (TAU * p).cos())), (Pescoco, 2.0 * ex * onda(p, 0.1)), (Cabeca, -2.0 * ex * onda(p, 0.2)), (CaudaY, 10.0 * ex * onda(p, 0.0)), (Dobra, 1.5 * ex * onda(p, 0.0)), (AsaFecha, 1.0), (Asa, 2.0 * onda(p, 0.1))])), None),
        "passo" => {
            let q = o.quadros.unwrap_or(8);
            let a = Marcha { fases: vec![0.25, 0.75, 0.0, 0.5], apoio: [0.62; 2], menor: 0.55, passada: passada_inteira(m("passada") * k, q), alto: (0.10 + 0.05 * leve) * k, rola: 1.0 };
            (Roteiro::ciclo(8, ms(100.0), o.quadros, move |p| Canais::de(&[
                (Y, -um_px(0.018, k) * ex * (0.5 + 0.5 * (TAU * 2.0 * (p - 0.06)).cos())),
                (Rola, 2.2 * ex * onda(p, 0.1)), (Torce, (4.0 * ex + ond) * onda(p, 0.0)),
                (Pescoco, 2.5 * ex * onda(p * 2.0, 0.15)), (Cabeca, -2.0 * ex * onda(p * 2.0, 0.3)), (PescocoY, -3.0 * ex * onda(p, 0.1)),
                (CaudaY, (16.0 * ex + ond * 2.0) * onda(p, 0.1)), (Cauda, 3.0 * ex * onda(p * 2.0, 0.0)), (AsaFecha, 1.0), (Asa, 3.0 * ex * onda(p * 2.0, 0.1)),
            ])), Some(a))
        }
        "trote" => {
            let q = o.quadros.unwrap_or(8);
            let a = Marcha { fases: vec![0.5, 0.0, 0.0, 0.5], apoio: [0.46; 2], menor: 0.30, passada: passada_inteira((m("passada") * 0.55 + m("corrida") * 0.45) * k, q), alto: 0.20 * k, rola: 1.0 };
            (Roteiro::ciclo(8, ms(70.0), o.quadros, move |p| Canais::de(&[
                (Y, 0.045 * ex * (0.5 - 0.5 * (TAU * 2.0 * (p - 0.18)).cos()) - 0.02), (Arfa, 2.0 * ex * onda(p * 2.0, 0.1)),
                (Rola, 2.0 * ex * onda(p, 0.1)), (Torce, (3.0 * ex + ond) * onda(p, 0.0)),
                (Pescoco, 3.0 * ex * onda(p * 2.0, 0.2)), (Cabeca, -2.0 * ex * onda(p * 2.0, 0.3)),
                (CaudaY, (10.0 * ex + ond * 2.0) * onda(p, 0.1)), (Cauda, 14.0 + 5.0 * ex * onda(p * 2.0, 0.1)), (AsaFecha, 0.9), (Asa, 5.0 * ex * onda(p * 2.0, 0.1)),
            ])), Some(a))
        }
        "galope" => {
            let q = o.quadros.unwrap_or(6);
            // Bicho leve voa duas vezes por ciclo; o pesado quase não sai do chão.
            let a = Marcha { fases: vec![0.50, 0.60, 0.0, 0.10], apoio: [0.30 + 0.10 * peso; 2], menor: 0.17, passada: passada_inteira(m("corrida") * k, q), alto: (0.16 + 0.10 * leve) * k, rola: 1.0 };
            let (f, h, g) = ((8.0 + 14.0 * leve) * ex, (0.03 + 0.07 * leve) * ex, (5.0 + 4.0 * leve) * ex);
            (Roteiro::ciclo(6, ms(75.0), o.quadros, move |p| {
                let dobra = f * (TAU * (p - 0.92)).cos();
                let arfa = g * onda(p, 0.05);
                Canais::de(&[
                    (Dobra, dobra), (Arfa, arfa), (Y, h * (0.5 + 0.5 * (TAU * 2.0 * (p - 0.41)).cos()) - 0.03),
                    (Pescoco, -12.0 - arfa * 0.6 + dobra * 0.7), (Cabeca, 8.0 - arfa * 0.3 + dobra * 0.3),
                    (Cauda, 30.0 + 14.0 * ex * onda(p, 0.2)), (Orelha, 35.0), (AsaFecha, 0.75), (Asa, 12.0 + 10.0 * ex * onda(p, 0.1)),
                ])
            }), Some(a))
        }
        "salto" => {
            // Agacha, estica as de trás, recolhe no alto e recebe com as da frente. No chão as patas recuam com o cenário.
            let (h, q) = (m("salto") * ex, m("passada"));
            let t: [[f32; 9]; 8] = [
                // y, z, arfa, frente y e z, trás y e z, dobra, cabeça
                [-0.06, 0.0, 6.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                [-0.15, -0.125, 2.0, 0.0, -0.125, 0.0, -0.125, 8.0, 4.0],
                [0.10, -0.15, 26.0, 0.20, -0.06, 0.04, -0.25, -8.0, -12.0],
                [0.70, -0.06, 16.0, 0.74, 0.02, 0.40, -0.26, -10.0, -10.0],
                [1.0, 0.04, 0.0, 0.94, 0.10, 0.84, -0.08, 4.0, 0.0],
                [0.62, 0.14, -14.0, 0.42, 0.22, 0.66, 0.06, 6.0, 10.0],
                [-0.13, 0.25, -5.0, 0.0, 0.25, 0.0, 0.25, 6.0, 4.0],
                [-0.03, 0.125, 7.0, 0.0, 0.125, 0.0, 0.125, 0.0, 0.0],
            ];
            (Roteiro::ciclo(8, ms(90.0), o.quadros, move |p| {
                let x = p * 8.0;
                let (i, u) = (x as usize % 8, x.fract());
                let v = |j: usize| t[i][j] + (t[(i + 1) % 8][j] - t[i][j]) * u;
                // Só o que está no ar cresce com a altura do pulo.
                let y = |j: usize| if v(j) > 0.0 { v(j) * h } else { v(j) };
                Canais::de(&[(Y, y(0)), (Z, v(1) * q), (Arfa, v(2) * ex), (FrenteY, y(3)), (FrenteZ, v(4) * q), (TrasY, y(5)), (TrasZ, v(6) * q), (Dobra, v(7)), (Cabeca, v(8))])
            }), None)
        }
        "voo" => {
            let alto = m("voo");
            (Roteiro::ciclo(8, ms(105.0), o.quadros, move |p| {
                let bate = if p < 0.42 { (PI * p / 0.42).cos() } else { -(PI * (p - 0.42) / 0.58).cos() };
                let fecha = if p < 0.42 { 0.0 } else { 0.34 * (PI * (p - 0.42) / 0.58).sin() };
                Canais::de(&[
                    (Y, alto + 0.07 * ex * -(TAU * (p - 0.06)).cos()), (Asa, 8.0 + 38.0 * ex * bate), (AsaPonta, -20.0 * ex * onda(p, 0.02)), (AsaFecha, fecha),
                    (Arfa, 4.0 + 3.0 * onda(p, 0.1)), (Pescoco, -14.0 - 4.0 * onda(p, 0.2)), (Cabeca, 10.0 + 3.0 * onda(p, 0.25)), (Cauda, 6.0 + 9.0 * ex * onda(p, 0.2)),
                    (Solta, 1.0), (FrenteY, 0.16), (FrenteZ, -0.10), (TrasY, 0.14), (TrasZ, -0.24),
                ])
            }), None)
        }
        "dorme" => (Roteiro::ciclo(6, 320, o.quadros, move |p| {
            let ar = 0.5 - 0.5 * (TAU * p).cos();
            Canais::de(&[(Y, (baixo * k).round() / k + um_px(0.022, k) * ex * ar), (Pescoco, -deita + 2.0 * ar), (Cabeca, deita - 4.0 - ar), (Orelha, 20.0), (Olho, 1.0), (CaudaY, 46.0), (Cauda, 10.0), (FrenteZ, 0.24), (TrasZ, 0.16), (AsaFecha, 1.0), (Asa, 2.0 * ar)])
        }), None),
        "linguada" => (Roteiro::chaves(&[
            (100, &[(Y, -0.03), (Arfa, 2.0)]),
            (340, &[(Z, -0.06), (Y, -0.06), (Arfa, 7.0), (Cabeca, 6.0), (Boca, 6.0)]),
            (50, &[(Z, 0.05), (Arfa, -3.0), (Boca, 34.0), (Lingua, 2.6), (FrenteZ, 0.02)]),
            (110, &[(Z, 0.07), (Arfa, -4.0), (Boca, 32.0), (Lingua, 3.4), (FrenteZ, 0.02)]),
            (60, &[(Z, 0.05), (Arfa, -2.0), (Boca, 26.0), (Lingua, 1.5), (FrenteZ, 0.02)]),
            (110, &[(Z, 0.02), (Arfa, 1.0), (Boca, 4.0), (Olho, 1.0)]),
            (110, &[(Y, -0.02)]),
        ], o.quadros, ex), None),
        "esconde" => (Roteiro::chaves(&[
            (90, &[(Y, -0.03), (Cabeca, -8.0), (Olho, 1.0)]),
            (90, &[(Y, -0.10), (Olho, 1.0), (Encolhe, 0.5)]),
            (110, &[(Y, baixo + 0.03), (Olho, 1.0), (Encolhe, 1.0)]),
            (500, &[(Y, baixo), (Olho, 1.0), (Encolhe, 1.0)]),
            (400, &[(Y, baixo + 0.02), (Olho, 1.0), (Encolhe, 1.0)]),
            (110, &[(Y, -0.10), (Encolhe, 0.5)]),
            (110, &[(Y, -0.02), (Encolhe, 0.1)]),
        ], o.quadros, 1.0), None),
        "uiva" => (Roteiro::chaves(&[
            (120, &[(Pescoco, -14.0), (Cabeca, -8.0), (Y, -0.03), (AsaFecha, 1.0)]),
            (110, &[(Pescoco, 14.0), (Cabeca, 20.0), (Boca, 6.0), (Orelha, 30.0), (Arfa, 2.0), (AsaFecha, 0.5), (Asa, 10.0)]),
            (380, &[(Pescoco, 26.0), (Cabeca, 40.0), (Boca, 24.0), (Orelha, 45.0), (Arfa, 5.0), (Cauda, -10.0), (AsaFecha, 0.0), (Asa, 34.0)]),
            (380, &[(Pescoco, 23.0), (Cabeca, 37.0), (Boca, 28.0), (Orelha, 40.0), (Arfa, 4.0), (Cauda, -6.0), (AsaFecha, 0.0), (Asa, 28.0)]),
            (380, &[(Pescoco, 27.0), (Cabeca, 41.0), (Boca, 22.0), (Orelha, 45.0), (Arfa, 5.0), (Cauda, -10.0), (AsaFecha, 0.0), (Asa, 35.0)]),
            (120, &[(Pescoco, 10.0), (Cabeca, 12.0), (Boca, 6.0), (Orelha, 20.0), (AsaFecha, 0.6), (Asa, 12.0)]),
            (120, &[(Pescoco, -4.0), (AsaFecha, 1.0)]),
        ], o.quadros, ex), None),
        "mordida" => (Roteiro::chaves(&[
            (90, &[(Z, -0.05), (Y, -0.05), (Arfa, -3.0), (Pescoco, -10.0), (Orelha, 25.0), (Cauda, 8.0), (AsaFecha, 1.0)]),
            (320, &[(Z, -0.13), (Y, -0.13), (Arfa, -7.0), (Dobra, 6.0), (Pescoco, -24.0), (Cabeca, 16.0), (Boca, 12.0), (Orelha, 45.0), (Cauda, 18.0), (AsaFecha, 0.4), (Asa, 24.0)]),
            (50, &[(Z, 0.20), (Y, 0.04), (Arfa, 8.0), (Dobra, -8.0), (Pescoco, -16.0), (Cabeca, 16.0), (Boca, 42.0), (Orelha, 45.0), (Cauda, 10.0), (FrenteZ, 0.34), (FrenteY, 0.16), (TrasZ, -0.02), (AsaFecha, 0.2), (Asa, 44.0)]),
            (130, &[(Z, 0.38), (Y, -0.05), (Arfa, -4.0), (Dobra, -5.0), (Pescoco, -22.0), (Cabeca, 10.0), (Boca, 12.0), (Orelha, 45.0), (Cauda, 24.0), (FrenteZ, 0.42), (TrasZ, 0.16), (TrasY, 0.05), (AsaFecha, 0.4), (Asa, 14.0)]),
            (90, &[(Z, 0.33), (Y, -0.06), (Arfa, -3.0), (Pescoco, -10.0), (Cabeca, 6.0), (CabecaY, 12.0), (Orelha, 35.0), (Cauda, 14.0), (FrenteZ, 0.36), (TrasZ, 0.24), (AsaFecha, 0.8)]),
            (90, &[(Z, 0.14), (Y, -0.02), (Pescoco, 2.0), (Orelha, 15.0), (FrenteZ, 0.10), (FrenteY, 0.08), (TrasZ, 0.12), (AsaFecha, 1.0)]),
            (100, &[(Z, 0.02), (Pescoco, 1.0), (TrasZ, 0.02), (TrasY, 0.04), (AsaFecha, 1.0)]),
        ], o.quadros, ex), None),
        "chifrada" => (Roteiro::chaves(&[
            (90, &[(Z, -0.04), (Y, -0.03), (Pescoco, -12.0), (Orelha, 20.0)]),
            (180, &[(Z, -0.12), (Y, -0.07), (Arfa, -6.0), (Pescoco, -34.0), (Cabeca, -14.0), (MaoY, 0.14), (MaoZ, 0.06), (Orelha, 40.0), (Cauda, 24.0)]),
            (180, &[(Z, -0.13), (Y, -0.09), (Arfa, -7.0), (Pescoco, -37.0), (Cabeca, -18.0), (MaoZ, -0.16), (Orelha, 45.0), (Cauda, 10.0)]),
            (60, &[(Z, 0.24), (Y, 0.0), (Arfa, -3.0), (Dobra, -6.0), (Pescoco, -40.0), (Cabeca, -20.0), (Orelha, 45.0), (Cauda, 30.0), (FrenteZ, 0.34), (FrenteY, 0.14)]),
            (130, &[(Z, 0.48), (Y, -0.02), (Arfa, 2.0), (Pescoco, -14.0), (Cabeca, 14.0), (Orelha, 30.0), (Cauda, 34.0), (FrenteZ, 0.50), (TrasZ, 0.26), (TrasY, 0.06)]),
            (90, &[(Z, 0.44), (Y, 0.0), (Arfa, 3.0), (Pescoco, 4.0), (Cabeca, 12.0), (Orelha, 20.0), (Cauda, 18.0), (FrenteZ, 0.46), (TrasZ, 0.34)]),
            (90, &[(Z, 0.18), (Pescoco, 2.0), (FrenteZ, 0.14), (FrenteY, 0.08), (TrasZ, 0.16)]),
            (100, &[(Z, 0.02), (TrasZ, 0.02), (TrasY, 0.04)]),
        ], o.quadros, ex), None),
        "patada" => (Roteiro::chaves(&[
            (100, &[(Z, -0.05), (Y, -0.05), (Arfa, -3.0), (Pescoco, -8.0), (Orelha, 20.0)]),
            (360, &[(Z, -0.06), (Y, 0.10), (Arfa, 27.0), (Pescoco, -8.0), (Cabeca, -6.0), (Boca, 22.0), (Orelha, 40.0), (FrenteY, 0.34), (FrenteZ, 0.04), (MaoY, 0.34), (MaoZ, 0.02), (MaoX, 0.10)]),
            (60, &[(Z, 0.10), (Y, 0.05), (Arfa, 14.0), (Pescoco, -10.0), (Boca, 32.0), (Orelha, 40.0), (FrenteY, 0.16), (FrenteZ, 0.12), (MaoY, 0.30), (MaoZ, 0.34), (MaoX, -0.02)]),
            (140, &[(Z, 0.20), (Y, -0.06), (Arfa, -5.0), (Pescoco, -10.0), (Cabeca, 6.0), (Boca, 26.0), (Orelha, 30.0), (FrenteZ, 0.18), (MaoY, 0.03), (MaoZ, 0.24), (MaoX, -0.16)]),
            (90, &[(Z, 0.18), (Y, -0.05), (Arfa, -3.0), (Pescoco, -8.0), (Boca, 10.0), (FrenteZ, 0.18), (MaoZ, 0.20), (MaoX, -0.12), (TrasZ, 0.06)]),
            (90, &[(Z, 0.08), (Pescoco, -2.0), (FrenteZ, 0.08), (MaoY, 0.08), (MaoZ, 0.04), (TrasZ, 0.05)]),
            (100, &[(Z, 0.01), (FrenteY, 0.02)]),
        ], o.quadros, ex), None),
        "empina" => (Roteiro::chaves(&[
            (100, &[(Z, -0.04), (Y, -0.05), (Arfa, -4.0), (Pescoco, -8.0), (Orelha, 30.0)]),
            (100, &[(Z, -0.08), (Y, 0.10), (Arfa, 20.0), (Pescoco, 0.0), (Cabeca, -10.0), (Boca, 8.0), (Orelha, 40.0), (FrenteY, 0.26), (FrenteZ, 0.02)]),
            (340, &[(Z, -0.12), (Y, 0.24), (Arfa, 40.0), (Pescoco, -6.0), (Cabeca, -14.0), (Boca, 16.0), (Orelha, 40.0), (FrenteY, 0.62), (FrenteZ, -0.02), (MaoY, 0.12), (MaoZ, 0.08), (Cauda, -14.0)]),
            (60, &[(Z, 0.08), (Y, 0.10), (Arfa, 14.0), (Pescoco, -10.0), (Orelha, 40.0), (FrenteY, 0.30), (FrenteZ, 0.22), (Cauda, 20.0)]),
            (140, &[(Z, 0.14), (Y, -0.06), (Arfa, -6.0), (Pescoco, -16.0), (Cabeca, -6.0), (Orelha, 30.0), (FrenteZ, 0.20), (Cauda, 34.0)]),
            (90, &[(Z, 0.12), (Y, -0.03), (Arfa, -3.0), (Pescoco, -6.0), (FrenteZ, 0.18), (TrasZ, 0.05), (Cauda, 14.0)]),
            (100, &[(Z, 0.03), (FrenteZ, 0.04), (FrenteY, 0.05), (TrasZ, 0.03)]),
        ], o.quadros, ex), None),
        "sopro" => (Roteiro::chaves(&[
            (100, &[(Pescoco, 6.0), (Cabeca, -4.0), (AsaFecha, 0.8), (Asa, 6.0)]),
            (400, &[(Z, -0.07), (Y, -0.02), (Arfa, 7.0), (Pescoco, 26.0), (Cabeca, -26.0), (Boca, 10.0), (AsaFecha, 0.1), (Asa, 40.0), (Cauda, 10.0)]),
            (70, &[(Z, 0.10), (Arfa, -4.0), (Pescoco, -20.0), (Cabeca, 8.0), (Boca, 42.0), (Sopro, 0.22), (AsaFecha, 0.0), (Asa, 24.0), (FrenteZ, 0.06)]),
            (90, &[(Z, 0.10), (Arfa, -4.0), (Pescoco, -23.0), (Cabeca, 10.0), (Boca, 44.0), (Sopro, 0.48), (AsaFecha, 0.0), (Asa, 14.0), (FrenteZ, 0.06)]),
            (90, &[(Z, 0.10), (Arfa, -4.0), (Pescoco, -21.0), (Cabeca, 8.0), (Boca, 42.0), (Sopro, 0.74), (AsaFecha, 0.0), (Asa, 20.0), (FrenteZ, 0.06)]),
            (90, &[(Z, 0.10), (Arfa, -4.0), (Pescoco, -23.0), (Cabeca, 10.0), (Boca, 44.0), (Sopro, 1.0), (AsaFecha, 0.0), (Asa, 12.0), (FrenteZ, 0.06)]),
            (100, &[(Z, 0.05), (Pescoco, -10.0), (Cabeca, 4.0), (Boca, 14.0), (Sopro, 1.3), (AsaFecha, 0.5), (Asa, 14.0), (FrenteZ, 0.03)]),
            (110, &[(Z, 0.01), (Pescoco, 0.0), (AsaFecha, 1.0)]),
        ], o.quadros, ex), None),
        "dor" => (Roteiro::chaves(&[
            (70, &[(Z, -0.16), (Y, -0.02), (Arfa, 12.0), (Dobra, 10.0), (Pescoco, 14.0), (Cabeca, -30.0), (CabecaY, 14.0), (Orelha, 60.0), (Olho, 1.0), (Boca, 16.0), (Cauda, -20.0), (FrenteZ, -0.06), (FrenteY, 0.14), (AsaFecha, 0.5), (Asa, 30.0)]),
            (110, &[(Z, -0.18), (Y, -0.08), (Arfa, 3.0), (Dobra, 8.0), (Pescoco, 0.0), (Cabeca, -18.0), (CabecaY, 8.0), (Orelha, 50.0), (Olho, 1.0), (Boca, 8.0), (Cauda, -25.0), (FrenteZ, -0.10), (TrasZ, -0.08), (AsaFecha, 0.8), (Asa, 14.0)]),
            (100, &[(Z, -0.08), (Y, -0.04), (Pescoco, -4.0), (Cabeca, -6.0), (Orelha, 25.0), (Cauda, -10.0), (FrenteZ, -0.04), (TrasZ, -0.05), (TrasY, 0.05), (AsaFecha, 1.0)]),
            (90, &[(Z, -0.02), (Orelha, 8.0), (AsaFecha, 1.0)]),
        ], o.quadros, ex), None),
        _ => (Roteiro::chaves(&[
            (80, &[(Z, -0.10), (Arfa, 10.0), (Pescoco, 16.0), (Cabeca, -20.0), (Orelha, 50.0), (Olho, 1.0), (Boca, 20.0), (FrenteY, 0.10), (AsaFecha, 0.4), (Asa, 36.0)]),
            (110, &[(Z, -0.10), (Y, -0.16), (Rola, 14.0), (Arfa, -6.0), (Pescoco, -6.0), (Cabeca, -20.0), (Orelha, 40.0), (Olho, 1.0), (Boca, 12.0), (FrenteZ, 0.10), (TrasZ, -0.08), (AsaFecha, 0.6), (Asa, 20.0)]),
            (80, &[(X, -0.10), (Z, -0.08), (Y, baixo * 0.62), (Rola, 52.0), (Pescoco, 4.0), (Cabeca, -10.0), (Orelha, 30.0), (Olho, 1.0), (Boca, 10.0), (Solta, 1.0), (FrenteY, 0.10), (TrasY, 0.10), (FrenteZ, 0.12), (TrasZ, 0.05), (AsaFecha, 0.9)]),
            (90, &[(X, -0.16), (Z, -0.08), (Y, baixo), (Rola, 90.0), (Pescoco, -8.0), (Cabeca, -4.0), (Orelha, 10.0), (Olho, 1.0), (Boca, 8.0), (Solta, 1.0), (FrenteY, 0.16), (TrasY, 0.12), (FrenteZ, 0.20), (TrasZ, 0.12), (AsaFecha, 1.0)]),
            (90, &[(X, -0.16), (Z, -0.08), (Y, baixo + 0.04), (Rola, 84.0), (Pescoco, 0.0), (Orelha, 10.0), (Olho, 1.0), (Boca, 6.0), (Solta, 1.0), (FrenteY, 0.08), (TrasY, 0.06), (FrenteZ, 0.10), (TrasZ, 0.02), (AsaFecha, 1.0)]),
            (700, &[(X, -0.16), (Z, -0.08), (Y, baixo), (Rola, 90.0), (Pescoco, -6.0), (Cabeca, -4.0), (Orelha, 10.0), (Olho, 1.0), (Boca, 6.0), (Solta, 1.0), (FrenteY, 0.14), (TrasY, 0.12), (FrenteZ, 0.14), (TrasZ, 0.06), (AsaFecha, 1.0)]),
        ], o.quadros, 1.0), None),
    };
    let osso = |n: &str| e.osso(n).unwrap_or(0);
    let (peito, garupa, cabeca, mand, lingua) = (osso("peito"), osso("garupa"), osso("cabeca"), osso("mandibula"), osso("lingua"));
    let (pesc, cauda) = (e.cadeia("pescoco"), e.cadeia("cauda"));
    let orelhas = [e.osso("orelha_l"), e.osso("orelha_r")];
    let (marcha, quadros) = ao_alcance(e, marcha, if mov == "galope" { 0.16 * k } else { 0.09 * k }.max(3.0), |marcha| compor(&r, o.lado, |c, atras, ph| {
        let mut p = Pose::parada(e);
        // A altura anda em px inteiros: o corpo não nada dentro da grade enquanto as patas ficam no chão.
        p.raiz = Vec3::new(c[X] * k, (c[Y] * k).round(), c[Z] * k);
        p.giro = ry(c[Guina]) * rx(-c[Arfa]) * rz(c[Rola]);
        p.rot[garupa] = rx(-c[Dobra]) * ry(-c[Torce]);
        p.rot[peito] = rx(c[Dobra]) * ry(-c[Torce]);
        let n = pesc.len().max(1) as f32;
        for (j, &i) in pesc.iter().enumerate() {
            let q = atras(j as f32 * 25.0);
            // O pescoço desfaz a dobra do peito: a cabeça não balança com a coluna.
            p.rot[i] = rx(-(q[Pescoco] + c[Dobra]) / n) * ry((q[PescocoY] + c[Torce]) / n);
        }
        let q = atras(30.0);
        p.rot[cabeca] = rx(-q[Cabeca]) * ry(q[CabecaY]) * rz(q[CabecaR]);
        p.rot[mand] = rx(c[Boca]);
        p.esc[lingua].z = c[Lingua].max(0.04);
        if c[Encolhe] > 0.0 {
            // Pescoço encurta para dentro do casco sem afinar a cabeça.
            let s = 1.0 - 0.85 * c[Encolhe].min(1.0);
            pesc.iter().take(1).for_each(|&i| p.esc[i] = Vec3::splat(s));
            p.esc[cabeca] = Vec3::splat(1.0 / s);
        }
        let n = cauda.len().max(1) as f32;
        for (j, &i) in cauda.iter().enumerate() {
            let q = atras((j + 1) as f32 * 45.0);
            p.rot[i] = rx(q[Cauda] / n + if j == 0 { c[Dobra] } else { 0.0 }) * ry(q[CaudaY] / n * (1.0 + j as f32 * 0.3));
        }
        for (i, s) in orelhas.iter().zip([1.0, -1.0]) {
            if let Some(i) = *i {
                p.rot[i] = rx(-q[Orelha]) * rz(-s * q[Orelha] * 0.4);
            }
        }
        asas(e, &mut p, c);
        for (i, l) in e.pernas.iter().enumerate() {
            p.pes[i] = match marcha {
                Some(a) => a.pe(e, i, ph, Quat::IDENTITY),
                None => pe_de_canal(c, l.pe, l.tras, !l.tras && l.pe.x * o.lado > 0.0, k),
            };
            if c[Encolhe] > 0.0 {
                p.pes[i].alvo = p.pes[i].alvo.lerp(Vec3::new(l.pe.x * 0.30, 0.10 * k, l.pe.z * 0.45), c[Encolhe].min(1.0));
            }
        }
        p.soltos = jato(e, &p, c[Sopro], 1.25 * k, 0.15 * k, 9);
        p
    }));
    let seg = r.dur / 1000.0;
    let mut eventos = marcha.as_ref().map(|a| a.pisadas(e, r.quadros.len())).unwrap_or_default();
    let mao = if o.lado > 0.0 { "pata_d_l" } else { "pata_d_r" };
    match mov {
        "mordida" => eventos.push((r.perto(460.0), "golpe".into(), "cabeca".into())),
        "chifrada" => eventos.push((r.perto(510.0), "golpe".into(), "cabeca".into())),
        "linguada" => eventos.push((r.perto(490.0), "golpe".into(), "lingua".into())),
        "patada" => eventos.push((r.perto(520.0), "golpe".into(), mao.into())),
        "empina" => eventos.push((r.perto(600.0), "golpe".into(), mao.into())),
        "sopro" => eventos.push((r.perto(570.0), "golpe".into(), "cabeca".into())),
        _ => {}
    }
    let anda = match mov { "salto" => (m("passada") * k).round(), "voo" => (m("corrida") * k).round(), _ => marcha.map_or(0.0, |a| a.passada) };
    Cena { quadros, ciclo: r.ciclo, eventos, vel: anda / seg, origem: String::new() }
}

pub fn bipede(b: &Bicho, e: &Esqueleto, mov: &str, o: &MovOpt) -> Cena {
    let k = b.altura;
    let m = |n: &str| b.med(n);
    let ex = o.exagero;
    let ritmo = m("ritmo");
    let ms = |q: f32| ms(q, ritmo);
    let ginga = m("ginga") * ex;
    let baixo = -(m("dorso") - 0.20);
    let (r, marcha): (Roteiro, Option<Marcha>) = match mov {
        "respira" => (Roteiro::ciclo(6, 160, o.quadros, move |p| Canais::de(&[(Y, -um_px(0.02, k) * ex * (0.5 - 0.5 * (TAU * p).cos())), (Pescoco, 3.0 * ex * onda(p, 0.1)), (Cabeca, -3.0 * ex * onda(p, 0.2)), (Braco, 4.0 * ex * (0.5 + 0.5 * onda(p, 0.1))), (Cauda, 4.0 * ex * onda(p, 0.1))])), None),
        "passo" => {
            let q = o.quadros.unwrap_or(8);
            let a = Marcha { fases: vec![0.0, 0.5], apoio: [0.60; 2], menor: 0.54, passada: passada_inteira(m("passada") * k, q), alto: 0.15 * k, rola: 1.0 };
            (Roteiro::ciclo(8, ms(100.0), o.quadros, move |p| {
                // A cabeça fica parada no mundo enquanto o corpo passa, e então salta para a frente.
                let u = (p * 2.0 + 0.1).fract();
                let bico = if u < 0.62 { 1.0 - 2.0 * u / 0.62 } else { -1.0 + 2.0 * (u - 0.62) / 0.38 };
                Canais::de(&[(Y, -um_px(0.035, k) * ex * (0.5 + 0.5 * (TAU * 2.0 * (p - 0.06)).cos())), (Rola, -ginga * onda(p, -0.02)), (Pescoco, -9.0 * ex * bico), (Cabeca, 9.0 * ex * bico), (Braco, 6.0 * ex * (0.5 + 0.5 * onda(p * 2.0, 0.1))), (CaudaY, 8.0 * ex * onda(p, 0.1)), (Cauda, 4.0 * ex * onda(p * 2.0, 0.1))])
            }), Some(a))
        }
        "corrida" => {
            let q = o.quadros.unwrap_or(6);
            let a = Marcha { fases: vec![0.0, 0.5], apoio: [0.38; 2], menor: 0.20, passada: passada_inteira(m("corrida") * k, q), alto: 0.26 * k, rola: 1.0 };
            (Roteiro::ciclo(6, ms(70.0), o.quadros, move |p| Canais::de(&[(Y, 0.05 * ex * (0.5 - 0.5 * (TAU * 2.0 * (p - 0.16)).cos()) - 0.02), (Arfa, -10.0 * ex), (Rola, -ginga * 0.6 * onda(p, 0.0)), (Pescoco, -10.0 * ex + 6.0 * ex * onda(p * 2.0, 0.2)), (Cabeca, 14.0 * ex), (Braco, (46.0 + 30.0 * (TAU * 2.0 * p).cos()) * ex), (Cauda, 14.0 + 6.0 * onda(p * 2.0, 0.1))])), Some(a))
        }
        "cisca" => (Roteiro::ciclo(8, 110, o.quadros, move |p| {
            // Desce, bica duas vezes, sobe e olha em volta.
            let v = [0.0, 0.7, 1.0, 0.78, 1.0, 0.6, 0.0, 0.0];
            let x = p * 8.0;
            let i = x as usize % 8;
            let d = v[i] + (v[(i + 1) % 8] - v[i]) * x.fract();
            Canais::de(&[(Arfa, -44.0 * d), (Pescoco, -46.0 * d), (Cabeca, 20.0 * d), (Boca, if i == 3 { 16.0 } else { 0.0 }), (Cauda, 16.0 * d), (Braco, 6.0 * d), (CabecaY, if i >= 6 { 24.0 } else { 0.0 })])
        }), None),
        "bicada" => (Roteiro::chaves(&[
            (90, &[(Arfa, 6.0), (Pescoco, 10.0), (Braco, 14.0)]),
            (280, &[(Z, -0.08), (Y, 0.02), (Arfa, 18.0), (Pescoco, 24.0), (Cabeca, -26.0), (Boca, 10.0), (Braco, 58.0), (Cauda, -10.0)]),
            (50, &[(Z, 0.16), (Arfa, -22.0), (Pescoco, -40.0), (Cabeca, 20.0), (Boca, 26.0), (Braco, 80.0), (Cauda, 20.0), (FrenteZ, 0.10)]),
            (130, &[(Z, 0.24), (Y, -0.04), (Arfa, -34.0), (Pescoco, -54.0), (Cabeca, 30.0), (Braco, 40.0), (Cauda, 26.0)]),
            (90, &[(Z, 0.18), (Arfa, -20.0), (Pescoco, -30.0), (Cabeca, 22.0), (Braco, 26.0), (Cauda, 14.0)]),
            (100, &[(Z, 0.05), (Arfa, -4.0), (Pescoco, 4.0), (Braco, 10.0)]),
        ], o.quadros, ex), None),
        "cabecada" => (Roteiro::chaves(&[
            (90, &[(Y, -0.05), (Estica, -0.06), (Braco, 10.0)]),
            (340, &[(Z, -0.08), (Y, -0.09), (Estica, -0.20), (Arfa, 12.0), (Braco, -20.0), (BracoZ, -30.0)]),
            (60, &[(Z, 0.24), (Y, 0.12), (Estica, 0.18), (Arfa, -20.0), (Braco, 60.0), (Boca, 20.0), (Solta, 1.0), (TrasY, 0.06), (TrasZ, -0.10)]),
            (130, &[(Z, 0.44), (Y, -0.05), (Estica, -0.16), (Arfa, -38.0), (Braco, 70.0), (BracoZ, 20.0), (TrasZ, 0.40)]),
            (90, &[(Z, 0.40), (Estica, 0.06), (Arfa, -16.0), (Braco, 30.0), (TrasZ, 0.38)]),
            (90, &[(Z, 0.18), (Y, 0.05), (Arfa, 0.0), (Braco, 16.0), (TrasZ, 0.18), (TrasY, 0.07)]),
            (100, &[(Estica, -0.04)]),
        ], o.quadros, ex), None),
        "esporos" => (Roteiro::chaves(&[
            (100, &[(Estica, -0.08), (Braco, 14.0)]),
            (360, &[(Estica, -0.24), (Y, -0.04), (Braco, -10.0), (Olho, 1.0)]),
            (70, &[(Estica, 0.20), (Y, 0.03), (Braco, 80.0), (Olho, 1.0), (Gotas, 0.15)]),
            (100, &[(Estica, 0.10), (Braco, 70.0), (Olho, 1.0), (Gotas, 0.45)]),
            (110, &[(Estica, -0.06), (Braco, 50.0), (Gotas, 0.75)]),
            (110, &[(Estica, 0.02), (Braco, 20.0), (Gotas, 1.0)]),
            (110, &[(Estica, 0.0), (Braco, 6.0)]),
        ], o.quadros, ex), None),
        "dor" => (Roteiro::chaves(&[
            (70, &[(Z, -0.18), (Arfa, 20.0), (Pescoco, 10.0), (Cabeca, -20.0), (CabecaY, 14.0), (Olho, 1.0), (Boca, 26.0), (Braco, 90.0), (Estica, -0.14), (Cauda, -16.0)]),
            (110, &[(Z, -0.20), (Y, -0.05), (Arfa, 8.0), (Cabeca, -14.0), (Olho, 1.0), (Boca, 10.0), (Braco, 54.0), (Estica, 0.06), (TrasZ, -0.12)]),
            (100, &[(Z, -0.09), (Arfa, 2.0), (Braco, 20.0), (TrasZ, -0.07), (TrasY, 0.03)]),
            (90, &[(Z, -0.02), (Braco, 6.0)]),
        ], o.quadros, ex), None),
        _ => (Roteiro::chaves(&[
            (80, &[(Z, -0.10), (Arfa, 18.0), (Olho, 1.0), (Boca, 26.0), (Braco, 90.0), (Cabeca, -20.0)]),
            (100, &[(Z, -0.14), (Y, -0.10), (Arfa, 6.0), (Rola, 18.0), (Olho, 1.0), (Boca, 14.0), (Braco, 60.0)]),
            (80, &[(X, -0.10), (Z, -0.14), (Y, baixo * 0.55), (Rola, 56.0), (Olho, 1.0), (Braco, 70.0), (Solta, 1.0), (TrasY, 0.08), (Pescoco, -6.0)]),
            (90, &[(X, -0.16), (Z, -0.14), (Y, baixo), (Rola, 92.0), (Olho, 1.0), (Braco, 40.0), (Solta, 1.0), (TrasY, 0.12), (TrasZ, 0.06), (Pescoco, -12.0)]),
            (90, &[(X, -0.16), (Z, -0.14), (Y, baixo + 0.05), (Rola, 86.0), (Olho, 1.0), (Braco, 54.0), (Solta, 1.0), (TrasY, 0.06), (Pescoco, -4.0)]),
            (700, &[(X, -0.16), (Z, -0.14), (Y, baixo), (Rola, 92.0), (Olho, 1.0), (Braco, 30.0), (Solta, 1.0), (TrasY, 0.10), (TrasZ, 0.04), (Pescoco, -10.0)]),
        ], o.quadros, 1.0), None),
    };
    let osso = |n: &str| e.osso(n).unwrap_or(0);
    let (corpo, cabeca, mand) = (osso("corpo"), osso("cabeca"), osso("mandibula"));
    let (pesc, cauda) = (e.cadeia("pescoco"), e.cadeia("cauda"));
    let (marcha, quadros) = ao_alcance(e, marcha, (0.09 * k).max(2.0), |marcha| compor(&r, o.lado, |c, atras, ph| {
        let mut p = Pose::parada(e);
        p.raiz = Vec3::new(c[X] * k, (c[Y] * k).round(), c[Z] * k);
        p.giro = ry(c[Guina]) * rx(-c[Arfa]) * rz(c[Rola]);
        // Área constante, a partir dos pés: quem encolhe também desce.
        let alto = 1.0 + c[Estica];
        p.esc[corpo] = Vec3::new(alto.powf(-0.6), alto, alto.powf(-0.6));
        p.raiz.y += (alto - 1.0) * m("dorso") * k * 0.5;
        let n = pesc.len().max(1) as f32;
        for &i in &pesc {
            p.rot[i] = rx(-c[Pescoco] / n) * ry(c[PescocoY] / n);
        }
        p.rot[cabeca] = rx(-c[Cabeca]) * ry(c[CabecaY]) * rz(c[CabecaR]);
        p.rot[mand] = rx(c[Boca]);
        for (j, &i) in cauda.iter().enumerate() {
            let q = atras((j + 1) as f32 * 45.0);
            p.rot[i] = rx(q[Cauda] / cauda.len() as f32) * ry(q[CaudaY] / cauda.len() as f32);
        }
        let q = atras(40.0);
        for (n, s) in [("braco_l", 1.0f32), ("braco_r", -1.0)] {
            if let Some(i) = e.osso(n) {
                p.rot[i] = ry(-s * q[BracoZ]) * rz(s * q[Braco]) * ry(s * q[Braco] * 0.5);
            }
        }
        for (i, l) in e.pernas.iter().enumerate() {
            p.pes[i] = match marcha {
                Some(a) => a.pe(e, i, ph, Quat::IDENTITY),
                None => pe_de_canal(c, l.pe, true, false, k),
            };
        }
        if mov == "esporos" {
            p.soltos = super::mover::gotas(c[Gotas], k * 1.2, 0.42 * k, p.raiz, "esporo");
            let sobe = super::corpo::posar(e, &p)[cabeca].a.y * 0.8;
            p.soltos.iter_mut().for_each(|s| s.p.y += sobe);
        }
        p
    }));
    let seg = r.dur / 1000.0;
    let mut eventos = marcha.as_ref().map(|a| a.pisadas(e, r.quadros.len())).unwrap_or_default();
    match mov {
        "bicada" => eventos.push((r.perto(420.0), "golpe".into(), "cabeca".into())),
        "cabecada" => eventos.push((r.perto(490.0), "golpe".into(), "cabeca".into())),
        "esporos" => eventos.push((r.perto(530.0), "golpe".into(), "cabeca".into())),
        _ => {}
    }
    Cena { quadros, ciclo: r.ciclo, eventos, vel: marcha.map_or(0.0, |a| a.passada / seg), origem: String::new() }
}

pub fn artropode(b: &Bicho, e: &Esqueleto, mov: &str, o: &MovOpt) -> Cena {
    let k = b.altura;
    let m = |n: &str| b.med(n);
    let ex = o.exagero;
    let ritmo = m("ritmo");
    let ms = |q: f32| ms(q, ritmo);
    let baixo = -(m("alto") - 0.20);
    let n = e.pernas.len();
    // Vizinhas em grupos opostos, e o outro lado trocado: metade das patas sempre no chão. Um pouco de
    // atraso de trás para a frente desfaz o ar de máquina.
    let fases = || -> Vec<f32> { (0..n).map(|i| { let par = i % (n / 2); let grupo = (par + i / (n / 2)) % 2; (grupo as f32 * 0.5 + 0.05 * (n / 2 - 1 - par) as f32).rem_euclid(1.0) }).collect() };
    let de_lado = m("de_lado");
    let anda = |q: usize, passada: f32, apoio: f32, alto: f32| Marcha { fases: fases(), apoio: [apoio; 2], menor: apoio - 0.14, passada: passada_inteira(passada * k, q), alto: alto * k, rola: 0.0 };
    let corpo = move |p: f32, f: f32| Canais::de(&[(Y, um_px(0.02, k) * ex * onda(p * 2.0, 0.1)), (Rola, 1.6 * ex * onda(p, 0.0)), (CaudaY, 6.0 * f * ex * onda(p, 0.1)), (Cauda, 3.0 * ex * onda(p * 2.0, 0.2)), (Cabeca, 2.0 * ex * onda(p * 2.0, 0.1)), (Orelha, 8.0 * ex * onda(p, 0.1)), (Braco, 3.0 * ex * onda(p, 0.2)), (Garra, 6.0)]);
    let (r, marcha): (Roteiro, Option<Marcha>) = match mov {
        "respira" => (Roteiro::ciclo(6, 170, o.quadros, move |p| Canais::de(&[(Y, um_px(0.02, k) * ex * onda(p, 0.0)), (Arfa, 1.5 * ex * onda(p, 0.1)), (Cauda, 4.0 * ex * onda(p, 0.15)), (Orelha, 12.0 * ex * onda(p, 0.2)), (Boca, 6.0 * ex * (0.5 + 0.5 * onda(p, 0.3))), (Braco, 4.0 * ex * onda(p, 0.1)), (Garra, 10.0 * ex * (0.5 + 0.5 * onda(p, 0.35)))])), None),
        "marcha" => (Roteiro::ciclo(8, ms(80.0), o.quadros, move |p| corpo(p, 1.0)), Some(anda(o.quadros.unwrap_or(8), m("passada"), 0.60, 0.20))),
        "corrida" => (Roteiro::ciclo(8, ms(50.0), o.quadros, move |p| corpo(p, 1.6)), Some(anda(o.quadros.unwrap_or(8), m("corrida"), 0.50, 0.24))),
        "bote" => (Roteiro::chaves(&[
            (90, &[(Y, -0.05), (Z, -0.04)]),
            (350, &[(Z, -0.12), (Y, -0.02), (Arfa, 24.0), (Boca, 34.0), (FrenteY, 0.62), (FrenteZ, 0.10), (Orelha, 30.0), (Braco, 40.0), (Garra, 30.0)]),
            (60, &[(Z, 0.34), (Y, 0.34), (Arfa, 10.0), (Boca, 40.0), (Solta, 1.0), (FrenteY, 0.16), (FrenteZ, 0.24), (TrasY, 0.10), (TrasZ, -0.16), (Braco, 30.0), (Garra, 30.0)]),
            (130, &[(Z, 0.66), (Y, -0.13), (Arfa, -10.0), (Boca, 8.0), (FrenteZ, 0.80), (TrasZ, 0.64), (Garra, 0.0)]),
            (90, &[(Z, 0.60), (Y, -0.04), (Arfa, -3.0), (Boca, 16.0), (FrenteZ, 0.70), (TrasZ, 0.60)]),
            (90, &[(Z, 0.28), (Y, 0.03), (FrenteZ, 0.28), (FrenteY, 0.12), (TrasZ, 0.30)]),
            (100, &[(Z, 0.03), (TrasZ, 0.03), (TrasY, 0.06)]),
        ], o.quadros, ex), None),
        "ferroada" => (Roteiro::chaves(&[
            (90, &[(Y, -0.05), (Cauda, -8.0), (Garra, 12.0)]),
            (360, &[(Z, -0.10), (Y, -0.06), (Arfa, -5.0), (Cauda, -26.0), (Braco, 26.0), (BracoZ, -26.0), (Garra, 38.0), (Boca, 16.0)]),
            (50, &[(Z, 0.10), (Y, 0.06), (Arfa, -10.0), (Cauda, 52.0), (Braco, 16.0), (BracoZ, -20.0), (Garra, 34.0), (TrasZ, 0.03), (FrenteZ, 0.08)]),
            (150, &[(Z, 0.20), (Y, 0.05), (Arfa, -17.0), (Cauda, 92.0), (Braco, 8.0), (BracoZ, -24.0), (Garra, 30.0), (FrenteZ, 0.14), (TrasZ, 0.08)]),
            (90, &[(Z, 0.16), (Y, 0.02), (Arfa, -10.0), (Cauda, 58.0), (Garra, 14.0), (FrenteZ, 0.14), (TrasZ, 0.10)]),
            (90, &[(Z, 0.06), (Cauda, 6.0), (Garra, 6.0), (FrenteZ, 0.05), (TrasZ, 0.05)]),
            (100, &[(Cauda, -4.0)]),
        ], o.quadros, ex), None),
        "pincada" => (Roteiro::chaves(&[
            (90, &[(Y, -0.04), (Garra, 14.0), (Braco, 8.0)]),
            (340, &[(Z, -0.10), (Y, -0.05), (Arfa, 8.0), (Braco, 34.0), (BracoZ, -44.0), (Garra, 46.0), (Cauda, -10.0)]),
            (50, &[(Z, 0.18), (Y, 0.02), (Arfa, -4.0), (Braco, 14.0), (BracoZ, 10.0), (Garra, 44.0), (FrenteZ, 0.14), (TrasZ, 0.06)]),
            (140, &[(Z, 0.30), (Y, -0.02), (Arfa, -7.0), (Braco, 4.0), (BracoZ, 34.0), (Garra, -6.0), (FrenteZ, 0.24), (TrasZ, 0.18), (Cauda, 8.0)]),
            (90, &[(Z, 0.26), (Arfa, -4.0), (Braco, 4.0), (BracoZ, 24.0), (Garra, 0.0), (FrenteZ, 0.24), (TrasZ, 0.20)]),
            (90, &[(Z, 0.10), (Braco, 4.0), (BracoZ, 4.0), (Garra, 10.0), (FrenteZ, 0.10), (TrasZ, 0.10)]),
            (100, &[(Garra, 6.0)]),
        ], o.quadros, ex), None),
        "dor" => (Roteiro::chaves(&[
            (70, &[(Z, -0.18), (Y, -0.12), (Arfa, 12.0), (Rola, 8.0), (Olho, 1.0), (Boca, 30.0), (Cauda, -20.0), (Braco, 40.0), (BracoZ, -30.0), (Garra, 36.0), (Orelha, 50.0), (FrenteZ, -0.08), (FrenteY, 0.16)]),
            (110, &[(Z, -0.20), (Y, -0.16), (Arfa, 3.0), (Olho, 1.0), (Boca, 14.0), (Cauda, 10.0), (Braco, 20.0), (Garra, 20.0), (FrenteZ, -0.16), (TrasZ, -0.16), (Orelha, 30.0)]),
            (100, &[(Z, -0.08), (Y, -0.05), (FrenteZ, -0.08), (TrasZ, -0.07), (TrasY, 0.05), (Garra, 8.0)]),
            (90, &[(Z, -0.02), (FrenteZ, -0.02), (TrasZ, -0.01)]),
        ], o.quadros, ex), None),
        _ => (Roteiro::chaves(&[
            (80, &[(Z, -0.12), (Y, 0.10), (Arfa, 24.0), (Olho, 1.0), (Boca, 34.0), (Solta, 1.0), (Encolhe, 0.2), (Braco, 50.0), (Garra, 40.0), (Cauda, -20.0)]),
            (90, &[(Z, -0.18), (Y, 0.44), (Rola, 80.0), (Olho, 1.0), (Boca, 20.0), (Solta, 1.0), (Encolhe, 0.4), (Braco, 40.0), (Garra, 30.0), (Cauda, -30.0)]),
            (90, &[(Z, -0.20), (Y, baixo), (Rola, 176.0), (Olho, 1.0), (Boca, 10.0), (Solta, 1.0), (Encolhe, 0.35), (Braco, 30.0), (Garra, 20.0), (Cauda, -50.0)]),
            (90, &[(Z, -0.20), (Y, baixo + 0.07), (Rola, 184.0), (Olho, 1.0), (Solta, 1.0), (Encolhe, 0.7), (Braco, 30.0), (Garra, 10.0), (Cauda, -56.0)]),
            (110, &[(Z, -0.20), (Y, baixo), (Rola, 180.0), (Olho, 1.0), (Solta, 1.0), (Encolhe, 0.95), (Braco, 20.0), (Cauda, -60.0)]),
            (700, &[(Z, -0.20), (Y, baixo), (Rola, 180.0), (Olho, 1.0), (Solta, 1.0), (Encolhe, 1.0), (Braco, 18.0), (Cauda, -60.0)]),
        ], o.quadros, 1.0), None),
    };
    let osso = |n: &str| e.osso(n).unwrap_or(0);
    let (cabeca, mand, abdome) = (osso("cabeca"), osso("mandibula"), osso("abdome"));
    let cauda = e.cadeia("cauda");
    let vira = if marcha.is_some() { de_lado * o.lado } else { 0.0 };
    let (marcha, quadros) = ao_alcance(e, marcha, (0.09 * k).max(2.0), |marcha| compor(&r, o.lado, |c, atras, ph| {
        let mut p = Pose::parada(e);
        p.raiz = Vec3::new(c[X] * k, (c[Y] * k).round(), c[Z] * k);
        let guina = ry(vira + c[Guina]);
        p.giro = guina * rx(-c[Arfa]) * rz(c[Rola]);
        // O abdome segue atrasado, e fica mais ou menos onde estava quando a frente se ergue.
        let q = atras(70.0);
        p.rot[abdome] = rx(-(q[Arfa] - c[Arfa]) * 0.6 + c[Arfa] * 0.4 + q[Y] * 40.0) * ry(q[CaudaY] * 0.4);
        p.rot[cabeca] = rx(-c[Cabeca] + c[Arfa] * 0.5) * ry(c[CabecaY]);
        p.rot[mand] = rx(c[Boca]);
        let nc = cauda.len().max(1) as f32;
        for (j, &i) in cauda.iter().enumerate() {
            // A base leva o ferrão por cima do corpo, o meio abre e a ponta crava.
            let q = atras(j as f32 * 18.0);
            let peso = if j == 0 { 0.80 } else if j + 1 == cauda.len() { 0.20 } else { -0.42 / (nc - 2.0).max(1.0) };
            p.rot[i] = rx(q[Cauda] * peso) * ry(q[CaudaY] / nc);
        }
        for (n, s) in [("l", 1.0f32), ("r", -1.0)] {
            if let Some(i) = e.osso(&format!("orelha_{n}")) {
                p.rot[i] = rx(-q[Orelha] * if s > 0.0 { 1.0 } else { 0.7 });
            }
            if let (Some(a), Some(b), Some(g)) = (e.osso(&format!("braco_{n}")), e.osso(&format!("antebraco_{n}")), e.osso(&format!("garra_{n}"))) {
                p.rot[a] = ry(-s * c[BracoZ] * 0.7) * rx(-c[Braco]);
                p.rot[b] = ry(-s * c[BracoZ] * 0.5) * rx(c[Braco] * 0.4);
                p.rot[g] = ry(s * -c[Garra]);
            }
        }
        let meio = n / 2;
        for (i, l) in e.pernas.iter().enumerate() {
            let casa = guina * l.pe;
            p.pes[i] = match marcha {
                Some(a) => a.pe(e, i, ph, guina),
                None => {
                    // Só o par da frente (e o segundo, menos) se ergue no aviso.
                    let par = i % meio;
                    let f = if par == 0 { 1.0 } else if par == 1 && meio > 3 { 0.55 } else { 0.0 };
                    let mut q = pe_de_canal(c, casa, true, false, k);
                    let g = pe_de_canal(c, casa, false, false, k);
                    q.alvo = q.alvo.lerp(g.alvo, f);
                    if c[Encolhe] > 0.0 {
                        // De costas, as patas dobram por cima da barriga.
                        let alto = m("alto") * k;
                        q.alvo = q.alvo.lerp(Vec3::new(l.pe.x * 0.34, -alto * 0.35 + 0.10 * k * (par % 2) as f32, l.pe.z * 0.5), c[Encolhe].min(1.0));
                    }
                    (q.calcanhar, q.dedos) = (0.0, 0.0);
                    q
                }
            };
        }
        p
    }));
    let seg = r.dur / 1000.0;
    let mut eventos = marcha.as_ref().map(|a| a.pisadas(e, r.quadros.len())).unwrap_or_default();
    match mov {
        "bote" => eventos.push((r.perto(500.0), "golpe".into(), "cabeca".into())),
        "ferroada" => eventos.push((r.perto(500.0), "golpe".into(), cauda.last().map_or("cabeca".into(), |&i| e.nos[i].nome.clone()))),
        "pincada" => eventos.push((r.perto(480.0), "golpe".into(), if o.lado > 0.0 { "antebraco_l".into() } else { "antebraco_r".into() })),
        _ => {}
    }
    Cena { quadros, ciclo: r.ciclo, eventos, vel: marcha.map_or(0.0, |a| a.passada / seg), origem: String::new() }
}
