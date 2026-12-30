//! Peças que não são roupa de pano: asas, caudas, chifres, garras, elmos com crista, bichos no rosto; e
//! o corpo de quem não é de carne. Medidas como em `criar`: tudo sai do corpo, para servir em qualquer altura.

use crate::criar::{Atelie, P3};
use crate::modelo::{Forma, Textura, Vivo};
use crate::racas::Materia;
use pf_core::Res;
use std::f32::consts::TAU;

/// Peça do corpo que a raça tem com qualquer roupa. Quem veste outra coisa não a perde.
pub(crate) fn do_corpo(nome: &str) -> bool {
    nome.starts_with("cauda_") || nome.starts_with("chifres") || matches!(nome, "garras" | "cascos" | "crista" | "tiras" | "antena" | "asas" | "asas_pena" | "asas_fada" | "aureola")
}

/// Dois lados iguais fora dos ossos com par: (sinal, sufixo do nome).
const LADOS: [(f32, &str); 2] = [(1.0, ""), (-1.0, "_r")];

/// Desenha a peça `nome`; `false` se ela não é daqui.
pub(crate) fn aderecar(a: &mut Atelie, nome: &str, c: &str, d: &str, e: f32) -> Res<bool> {
    let (p, w, olho, topo) = (a.m.p, a.m.w, a.m.olho, a.m.topo);
    let ((px, pz), (qx, qz)) = (a.m.pt, a.m.qd);
    let (omb, esp, pei) = (a.m.omb, a.m.esp, a.m.pei);
    let y = |v: f32| olho + v * w;
    // Altura sobre a cabeça que acompanha o crânio baixo dos bichos.
    let baixo = ((topo - olho) / (1.75 * w)).min(1.0);
    let yc = |v: f32| y(v.min(1.2) * baixo + (v - 1.2).max(0.0));
    let ou = |c: &str, x: &str| if c.is_empty() { x.to_string() } else { c.to_string() };
    match nome {
        "gola_alta" => {
            // Em pé atrás da cabeça, com duas pontas à altura do rosto.
            let (r, o) = (a.tinta(c, "principal")?, a.tinta(&ou(d, "vermelho"), "detalhe")?);
            let alto = topo * 0.62;
            for (s, n) in LADOS {
                let l = [[s * px * 0.42, pei * 0.78, pz * 1.02], [s * px * 0.96, pei * 0.98, pz * 0.36], [s * px * 1.22, pei + alto * 0.55, -pz * 0.42], [s * px * 1.42, pei + alto * 1.05, -pz * 0.70]];
                let f = a.via(&format!("gola_alta{n}"), "chest", &r, &l, &[[0.0, w * 0.14, 0.7], [0.45, w * 0.46, 0.9], [0.75, w * 0.56, 0.9], [1.0, w * 0.10, 0.5]]);
                f.tom = 0.06;
                // O forro cobre quase toda a face de dentro: de frente é ele que se vê.
                let d = l.map(|q| [q[0] - s * 0.6, q[1] - 0.3, q[2] + 1.1]);
                a.via(&format!("gola_alta_forro{n}"), "chest", &o, &d, &[[0.0, w * 0.08, 0.6], [0.45, w * 0.28, 0.8], [0.75, w * 0.42, 0.8], [1.0, w * 0.05, 0.4]]).tom = 0.08;
            }
            a.bola("gola_alta_costas", "chest", &r, [0.0, pei + alto * 0.28, -pz * 0.92], [px * 1.06, alto * 0.46, 1.0 + p * 0.01]).tom = 0.02;
        }
        "trapo" => {
            // Abraça o quadril: de lado se vê a aba que dobra, e não um fio solto.
            let r = a.tinta(c, "principal")?;
            for (n, s, l) in [("trapo", 1.0f32, 0.50f32), ("trapo_costas", -1.0, 0.56)] {
                let f = a.pano(n, "hips", &r, &[[0.0, 0.08 * p, s * (qz + e)], [0.0, -0.20 * p, s * (qz * 1.4 + e)], [0.0, -l * p, s * (qz * 1.7 + e)]], &[[0.0, qx * 0.80, 0.75], [0.5, qx * 0.84, 0.50], [1.0, qx * 0.26, 0.12]], 0.45);
                (f.dobras, f.funda, f.tom) = (2.0, (p * 0.02).max(0.6), 0.06);
            }
        }
        "asas_pena" => {
            let (r, o) = (a.tinta(&ou(c, "branco"), "detalhe")?, a.tinta(&ou(d, "#c3cee4"), "detalhe")?);
            let z = -pz - 0.8;
            for (s, n) in LADOS {
                // Osso da frente: do ombro ao punho, no alto, e à ponta; as penas descem dele em leque.
                let (x1, y1) = (omb * 1.05 + 0.22 * p, pei + 0.42 * p);
                let (x2, y2) = (omb * 1.05 + 0.60 * p, pei + 0.20 * p);
                let braco = [[s * px * 0.25, pei * 0.55, z], [s * x1, y1, z - 0.10 * p], [s * x2, y2, z - 0.16 * p]];
                let ponto = |t: f32| -> P3 {
                    let (i, u) = if t < 0.5 { (0, t * 2.0) } else { (1, t * 2.0 - 1.0) };
                    [0, 1, 2].map(|k| braco[i][k] + (braco[i + 1][k] - braco[i][k]) * u)
                };
                for k in (0..9).rev() {
                    let t = 0.16 + 0.84 * k as f32 / 8.0;
                    let q = ponto(t);
                    let l = p * (0.42 + 0.50 * t);
                    let abre = s * p * (0.02 + 0.20 * t * t);
                    let fundo = -0.012 * p * (k % 3) as f32;
                    let f = a.via(&format!("pena_asa{k}{n}"), "chest", if k % 2 == 0 { &r } else { &o }, &[[q[0], q[1], q[2] + fundo], [q[0] + abre * 0.45, q[1] - l * 0.55, q[2] - 0.03 * p + fundo], [q[0] + abre, q[1] - l, q[2] - 0.05 * p + fundo]], &[[0.0, p * 0.050, 0.6], [0.55, p * 0.068, 0.8], [0.85, p * 0.052, 0.7], [1.0, 0.5, 0.4]]);
                    f.tom = if k % 2 == 0 { 0.06 } else { 0.0 };
                }
                // Penas curtas por cima, junto do osso.
                for k in 0..5 {
                    let q = ponto(0.14 + 0.80 * k as f32 / 4.0);
                    a.bola(&format!("penugem{k}{n}"), "chest", &r, [q[0], q[1] - 0.05 * p, q[2] - 0.045 * p], [p * 0.085, p * 0.095, 0.02 * p + 0.8]).tom = 0.10;
                }
                a.via(&format!("asa_osso{n}"), "chest", &r, &braco, &[[0.0, p * 0.034, p * 0.030], [0.5, p * 0.040, p * 0.034], [1.0, p * 0.018, p * 0.018]]).tom = 0.12;
            }
        }
        "asas_fada" => {
            let (r, o) = (a.tinta(&ou(c, "#bfeef6"), "detalhe")?, a.tinta(&ou(d, "#7ccfe6"), "detalhe")?);
            let z = -pz - 0.8;
            for (s, n) in LADOS {
                for (k, (x, y0, rx, ry, g)) in [(0.40f32, 0.34f32, 0.20f32, 0.36f32, -34.0f32), (0.30, -0.12, 0.14, 0.24, -128.0)].into_iter().enumerate() {
                    let (cx, cy) = (s * (px * 0.35 + x * p), pei * 0.55 + y0 * p);
                    a.bola(&format!("asa_fada_borda{k}{n}"), "chest", &o, [cx, cy, z - 0.02 * p], [rx * p, ry * p, 0.7]).gira = [0.0, 0.0, s * g];
                    let f = a.bola(&format!("asa_fada{k}{n}"), "chest", &r, [cx, cy, z - 0.02 * p], [rx * p * 0.74, ry * p * 0.82, 1.0]);
                    (f.gira, f.tom) = ([0.0, 0.0, s * g], 0.10);
                }
            }
        }
        "aureola" => {
            let r = a.tinta(&ou(c, "#ffdf70"), "detalhe")?;
            let l: Vec<P3> = (0..=24).map(|k| { let an = k as f32 / 24.0 * TAU; [an.sin() * 1.05 * w, topo + 0.62 * w, an.cos() * 1.05 * w] }).collect();
            let g = (0.11 * w).max(0.7);
            let f = a.via("aureola", "head", &r, &l, &[[0.0, g, g], [1.0, g, g]]);
            (f.solta, f.fino, f.tom, f.tampa) = (true, true, 0.24, [0.0, 0.0]);
        }
        "tiras" => {
            // Pontas soltas das faixas: pulso, cintura e nuca.
            let r = a.tinta(c, "pele")?;
            let g = w * 0.15 + 0.5;
            for (n, osso, l) in [
                ("tira_pulso", "forearm_l", [[0.0, -a.m.ante * 0.9, 0.0], [a.m.ab * 1.2, -a.m.ante * 1.15, -0.02 * p], [a.m.ab * 1.4, -a.m.ante * 1.15 - 0.20 * p, -0.05 * p]]),
                ("tira_cintura", "hips", [[-qx * 0.80, 0.06 * p, qz * 0.75], [-qx * 1.0, -0.12 * p, qz * 1.1], [-qx * 1.05, -0.36 * p, qz * 1.2]]),
                ("tira_nuca", "chest", [[px * 0.20, pei * 1.0, -pz * 0.85], [px * 0.30, pei * 0.55, -pz * 1.35], [px * 0.38, -pei * 0.15, -pz * 1.65]]),
            ] {
                let f = a.pano(n, osso, &r, &l, &[[0.0, g, 0.0], [1.0, g * 0.8, 0.0]], 0.6);
                (f.fino, f.tom) = (true, -0.06);
            }
        }
        // Na cabeça. As alturas contam da linha dos olhos.
        "elmo_crista" | "elmo_alado" | "capacete_campanha" => {
            let campo = nome == "capacete_campanha";
            let (r, o) = (a.tinta(c, "metal")?, a.tinta(&ou(d, if nome == "elmo_crista" { "vermelho" } else { "" }), "detalhe")?);
            let (rx, rz, alto) = (1.40 * w, 1.52 * w, topo + 0.24 * w);
            let (b, m) = (y(if campo { 0.52 } else { 0.40 }), y(0.85));
            let mut perfil = vec![[0.0, rx, rz], [(m - b) / (alto - b), rx, rz]];
            perfil.extend([0.25f32, 0.5, 0.7, 0.85, 0.95, 1.0].map(|t| { let k = (1.0 - t.powf(2.2)).max(0.012).sqrt(); [(m - b + (alto - m) * t) / (alto - b), rx * k, rz * k] }));
            let f = a.via(nome, "head", &r, &[[0.0, b, 0.0], [0.0, m, 0.0], [0.0, alto, -0.03 * w]], &perfil);
            (f.metal, f.tampa) = (if campo { 0.05 } else { 0.55 }, [0.0, 0.2]);
            // Aro da testa: no capacete de campanha, uma aba curta da mesma cor.
            let (g, r2) = if campo { (0.14, &r) } else { (0.05, if nome == "elmo_crista" { &r } else { &o }) };
            let f = a.via("elmo_aro", "head", r2, &[[0.0, y(if campo { 0.46 } else { 0.34 }), 0.0], [0.0, y(0.62), 0.0]], &[[0.0, rx + g * w, rz + g * w], [1.0, rx + 0.05 * w, rz + 0.05 * w]]);
            (f.metal, f.tampa, f.tom) = (if campo { 0.05 } else { 0.5 }, [0.0, 0.0], 0.08);
            if nome == "elmo_crista" {
                // Protetores do rosto, que deixam olhos e boca à mostra, e a crista da testa à nuca.
                for (s, n) in LADOS {
                    let f = a.caixa(&format!("elmo_face{n}"), "head", &r, [s * 1.12 * w, y(-0.40), 0.62 * w], [0.16 * w, 0.78 * w, 0.50 * w]);
                    (f.metal, f.quina, f.tom) = (0.45, 3.0, -0.02);
                }
                let f = a.caixa("elmo_nariz", "head", &r, [0.0, y(0.14), 1.40 * w], [0.12 * w + 0.2, 0.36 * w, 0.12 * w]);
                f.metal = 0.4;
                let g = (0.20 * w).max(0.9);
                let f = a.via("crista_elmo", "head", &o, &[[0.0, y(0.98), rz + 0.12 * w], [0.0, topo + 0.30 * w, 1.05 * w], [0.0, topo + 0.66 * w, -0.05 * w], [0.0, topo + 0.22 * w, -1.30 * w], [0.0, y(0.55), -rz - 0.42 * w], [0.0, y(-0.50), -rz - 0.46 * w]], &[[0.0, g * 0.7, 0.16 * w], [0.35, g, 0.42 * w], [0.65, g, 0.44 * w], [1.0, g * 0.8, 0.18 * w]]);
                f.tom = 0.06;
            } else if nome == "elmo_alado" {
                let q = a.tinta("branco", "detalhe")?;
                for (s, n) in LADOS {
                    for (k, (alt, tras, l)) in [(1.35f32, 0.55f32, 0.30f32), (1.00, 0.85, 0.28), (0.60, 1.05, 0.24)].into_iter().enumerate() {
                        let f = a.via(&format!("asa_elmo{k}{n}"), "head", &q, &[[s * rx * 0.98, y(0.70 + 0.05 * k as f32), 0.10 * w], [s * (rx + 0.35 * w), y(0.75 + alt * 0.55), -tras * 0.45 * w], [s * (rx + 0.45 * w), y(0.75 + alt), -tras * w]], &[[0.0, 0.16 * w, 0.12 * w], [0.5, l * w, 0.14 * w], [1.0, 0.06 * w, 0.06 * w]]);
                        f.tom = 0.08 - 0.05 * k as f32;
                    }
                }
            }
        }
        "capacete_visor" => {
            let (r, o) = (a.tinta(&ou(c, "branco"), "metal")?, a.tinta(&ou(d, "azul_claro"), "detalhe")?);
            let f = a.bola("capacete_visor", "head", &r, [0.0, y(0.36), -0.04 * w], [1.66 * w, topo - y(0.36) + 0.34 * w, 1.72 * w]);
            f.metal = 0.15;
            // O queixo passa à frente da bola: a queixeira o fecha.
            a.bola("capacete_queixo", "head", &r, [0.0, y(-0.80), 0.34 * w], [1.10 * w, 0.66 * w, 1.06 * w]).metal = 0.15;
            let q = a.rampa("vazio", [38, 34, 48], 0.0);
            a.bola("visor_borda", "head", &q, [0.0, y(0.02), 0.62 * w], [1.34 * w, 0.92 * w, 1.24 * w]).quina = 2.4;
            let f = a.bola("visor", "head", &o, [0.0, y(0.02), 0.72 * w], [1.18 * w, 0.76 * w, 1.24 * w]);
            (f.quina, f.metal, f.tom) = (2.4, 0.7, 0.02);
            a.bola("capacete_gola", "chest", &r, [0.0, pei * 0.99, 0.0], [px * 0.86, p * 0.055 + 0.7, pz * 1.12]).tom = -0.05;
        }
        "chapeu_bobo" => {
            let (r, o) = (a.tinta(c, "principal")?, a.tinta(&ou(d, "azul"), "secundaria")?);
            let ouro = a.tinta("ouro", "detalhe")?;
            let (rx, rz, b, m, alto) = (1.40 * w, 1.50 * w, y(0.62), y(0.85), topo + 0.20 * w);
            let mut perfil = vec![[0.0, rx, rz], [(m - b) / (alto - b), rx, rz]];
            perfil.extend([0.25f32, 0.5, 0.7, 0.85, 0.95, 1.0].map(|t| { let k = (1.0 - t.powf(2.0)).max(0.012).sqrt(); [(m - b + (alto - m) * t) / (alto - b), rx * k, rz * k] }));
            a.via("chapeu_bobo", "head", &r, &[[0.0, b, 0.0], [0.0, m, 0.0], [0.0, alto, -0.05 * w]], &perfil).tampa = [0.0, 0.2];
            // Três pontas que tombam, cada uma com o seu guizo.
            for (n, x, z, q) in [("ponta_l", 1.0f32, 0.15f32, &r), ("ponta_r", -1.0, 0.15, &o), ("ponta_t", 0.0, -1.0, &o)] {
                let l = [[x * 0.75 * w, y(1.45), z * 0.55 * w], [x * 1.45 * w, topo + 0.62 * w, z * 1.35 * w], [x * 2.35 * w, y(1.40), z * 2.20 * w], [x * 2.60 * w, y(0.60), z * 2.45 * w]];
                a.via(&format!("bobo_{n}"), "head", q, &l, &[[0.0, 0.66 * w, 0.60 * w], [0.45, 0.46 * w, 0.42 * w], [1.0, 0.14 * w, 0.14 * w]]).tom = if x < 0.0 { 0.04 } else { 0.0 };
                let f = a.bola(&format!("guizo_{n}"), "head", &ouro, [l[3][0], l[3][1] - 0.20 * w, l[3][2]], [(0.25 * w).max(1.1); 3]);
                (f.metal, f.tom) = (0.5, 0.12);
            }
            a.via("bobo_barra", "head", &ouro, &[[0.0, y(0.54), 0.0], [0.0, y(0.80), 0.0]], &[[0.0, rx + 0.03 * w, rz + 0.03 * w], [1.0, rx + 0.05 * w, rz + 0.05 * w]]).tampa = [0.0, 0.0];
        }
        "oculos" => {
            // Óculos de proteção erguidos na testa.
            let (r, o) = (a.tinta(c, "couro")?, a.tinta(&ou(d, "#7fd6e4"), "detalhe")?);
            a.via("oculos_tira", "head", &r, &[[0.0, y(0.66), 0.0], [0.0, y(0.92), 0.0]], &[[0.0, 1.40 * w, 1.48 * w], [1.0, 1.40 * w, 1.48 * w]]).tampa = [0.0, 0.0];
            let q = a.tinta("", "detalhe")?;
            for (s, n) in LADOS {
                let f = a.bola(&format!("oculos_aro{n}"), "head", &q, [s * 0.56 * w, y(0.84), 1.30 * w], [0.44 * w, 0.40 * w, 0.26 * w]);
                (f.metal, f.gira) = (0.4, [0.0, s * 22.0, 0.0]);
                let f = a.bola(&format!("oculos_lente{n}"), "head", &o, [s * 0.60 * w, y(0.84), 1.44 * w], [0.28 * w, 0.25 * w, 0.20 * w]);
                (f.metal, f.tom, f.gira) = (0.5, 0.12, [0.0, s * 22.0, 0.0]);
            }
        }
        "mascara_corvo" => {
            let (r, o) = (a.tinta(&ou(c, "#c9b48e"), "couro")?, a.tinta(&ou(d, "#a8303a"), "detalhe")?);
            a.bola("mascara_rosto", "head", &r, [0.0, y(-0.10), 0.34 * w], [1.10 * w, 1.06 * w, 1.06 * w]).tom = 0.02;
            let f = a.via("mascara_bico", "head", &r, &[[0.0, y(-0.28), 0.95 * w], [0.0, y(-0.42), 1.80 * w], [0.0, y(-0.78), 2.60 * w], [0.0, y(-1.30), 3.05 * w]], &[[0.0, 0.62 * w, 0.60 * w], [0.45, 0.40 * w, 0.40 * w], [1.0, 0.07 * w, 0.07 * w]]);
            f.tom = 0.08;
            let q = a.tinta("couro", "couro")?;
            for (s, n) in LADOS {
                let f = a.bola(&format!("mascara_aro{n}"), "head", &q, [s * 0.56 * w, y(0.10), 1.20 * w], [0.42 * w, 0.40 * w, 0.28 * w]);
                f.gira = [0.0, s * 24.0, 0.0];
                let f = a.bola(&format!("mascara_lente{n}"), "head", &o, [s * 0.60 * w, y(0.10), 1.36 * w], [0.27 * w, 0.26 * w, 0.22 * w]);
                (f.metal, f.tom, f.gira) = (0.6, 0.14, [0.0, s * 24.0, 0.0]);
            }
        }
        "chifres_touro" | "chifres_dragao" | "chifres_carneiro" => {
            let r = a.tinta(&ou(c, "osso"), "detalhe")?;
            for (s, n) in LADOS {
                let (l, g): (Vec<P3>, f32) = match nome {
                    "chifres_touro" => (vec![[s * 0.72 * w, yc(1.05), -0.20 * w], [s * 1.55 * w, yc(1.22), -0.10 * w], [s * 2.10 * w, yc(1.70), 0.12 * w], [s * 2.15 * w, yc(2.40), 0.30 * w]], 0.36),
                    "chifres_dragao" => (vec![[s * 0.58 * w, yc(1.10), -0.20 * w], [s * 0.82 * w, yc(1.80), -0.75 * w], [s * 0.96 * w, yc(2.10), -1.55 * w], [s * 0.96 * w, yc(1.95), -2.25 * w]], 0.28),
                    // Sobe da testa, dá a volta por trás e aponta para a frente, ao lado do rosto.
                    _ => ((0..=9).map(|k| { let an = (70.0 + 34.0 * k as f32).to_radians(); [s * (1.02 + 0.085 * k as f32) * w, y(0.72 + 0.72 * an.sin()), (-0.35 + 0.72 * an.cos()) * w] }).collect(), 0.32),
                };
                let f = a.via(&format!("{nome}{n}"), "head", &r, &l, &[[0.0, g * w, g * w], [0.5, g * 0.76 * w, g * 0.76 * w], [1.0, 0.05 * w, 0.05 * w]]);
                f.tom = 0.04;
            }
        }
        "crista" => {
            // Espinhos em fila, da testa à nuca e pelas costas.
            let r = a.tinta(&ou(c, "cabelo"), "cabelo")?;
            for k in 0..6 {
                let an = (62.0 - 30.0 * k as f32).to_radians();
                let (s, q) = (an.sin(), an.cos());
                // O do meio é o mais alto; o da testa é curto, senão de frente vira antena.
                let (b, l) = (1.18f32, [0.42f32, 0.66, 0.78, 0.70, 0.60, 0.50][k]);
                let ponto = |r: f32, tomba: f32| -> P3 { [0.0, y(0.45 * baixo) + s.max(-0.4) * r * w * 1.12 * baixo.max(0.75), q * r * w * if k > 2 { 1.0 } else { 0.92 } * if q > 0.0 { baixo.sqrt() } else { 1.0 } - tomba * w] };
                let g = (0.34 * w).max(1.0);
                a.via(&format!("crista{k}"), "head", &r, &[ponto(b * 0.9, 0.0), ponto(b + l * 0.55, 0.16), ponto(b + l, 0.42)], &[[0.0, (0.20 * w).max(0.9), g], [0.6, (0.15 * w).max(0.8), g * 0.7], [1.0, 0.3, 0.3]]).tom = 0.05;
            }
            for (k, (o, t)) in [("chest", 0.80f32), ("chest", 0.30), ("spine", 0.65)].into_iter().enumerate() {
                let y0 = if o == "chest" { pei } else { esp } * t;
                let f = a.via(&format!("crista_costas{k}"), o, &r, &[[0.0, y0, -pz * 0.80], [0.0, y0 - 0.015 * p, -pz - 0.07 * p], [0.0, y0 - 0.05 * p, -pz - 0.13 * p]], &[[0.0, (0.020 * p).max(0.8), 0.050 * p], [1.0, 0.3, 0.3]]);
                (f.fino, f.tom) = (true, 0.05);
            }
        }
        "antena" => {
            let (r, o) = (a.tinta(&ou(c, "cabelo"), "cabelo")?, a.tinta(&ou(d, "#ff5a4a"), "detalhe")?);
            let g = (0.09 * w).max(0.7);
            let f = a.via("antena", "head", &r, &[[0.35 * w, topo - 0.10 * w, -0.1 * w], [0.35 * w, topo + 0.85 * w, -0.1 * w]], &[[0.0, g * 1.4, g * 1.4], [1.0, g, g]]);
            f.fino = true;
            a.bola("antena_luz", "head", &o, [0.35 * w, topo + 0.95 * w, -0.1 * w], [(0.22 * w).max(1.1); 3]).tom = 0.16;
            for (s, n) in LADOS {
                let f = a.bola(&format!("parafuso{n}"), "head", &r, [s * 1.12 * w, y(-0.05), -0.02 * w], [0.26 * w, 0.36 * w, 0.36 * w]);
                (f.metal, f.tom) = (0.4, 0.05);
            }
        }
        "garras" => {
            let r = a.tinta(&ou(c, "osso"), "detalhe")?;
            let mao = a.m.mao;
            let g = (mao * 0.16).max(0.55);
            for k in 0..3 {
                let x = (k as f32 - 1.0) * mao * 0.52;
                let f = a.via(&format!("garra_mao{k}"), "hand_l", &r, &[[x, -mao * 1.55, mao * 0.30], [x * 1.15, -mao * 2.15, mao * 0.62], [x * 1.15, -mao * 2.50, mao * 1.05]], &[[0.0, g, g], [1.0, 0.25, 0.25]]);
                (f.fino, f.tom) = (true, 0.12);
                let pe = (a.m.cn * 0.92).max(1.4);
                let x = (k as f32 - 1.0) * pe * 0.60;
                let f = a.via(&format!("garra_pe{k}"), "foot_l", &r, &[[x, -0.026 * p, 0.12 * p + pe * 0.9], [x * 1.1, -0.034 * p, 0.12 * p + pe * 1.7]], &[[0.0, g, g], [1.0, 0.25, 0.25]]);
                (f.fino, f.tom) = (true, 0.12);
            }
        }
        "cascos" => {
            let r = a.tinta(&ou(c, "#3a2e34"), "secundaria")?;
            let pe = (a.m.cn * 0.95).max(1.5);
            let f = a.caixa("casco", "foot_l", &r, [0.0, -0.004 * p, 0.034 * p], [pe * 1.16, 0.048 * p, pe * 1.50]);
            (f.quina, f.metal, f.tom) = (3.2, 0.12, 0.04);
            // Fenda na frente.
            let v = a.rampa("vazio", [38, 34, 48], 0.0);
            a.caixa("casco_fenda", "foot_l", &v, [0.0, -0.012 * p, 0.034 * p + pe * 1.42], [0.45, 0.036 * p, 0.5]);
            // A canela acaba dentro do casco: inteira, ela sairia pela sola no pé erguido.
            a.formas.iter_mut().filter(|f| f.nome == "perna").for_each(|f| f.tampa[1] = 0.2);
            // Tufo de pelo acima do casco.
            let q = a.tinta("cabelo", "cabelo")?;
            a.via("casco_pelo", "shin_l", &q, &[[0.0, -pf_motion::body::SHIN * p * 0.70, 0.0], [0.0, -pf_motion::body::SHIN * p * 0.98, 0.0]], &[[0.0, pe * 0.80, pe * 0.84], [0.6, pe * 1.16, pe * 1.20], [1.0, pe * 1.02, pe * 1.06]]).tampa = [0.6, 0.2];
        }
        n if n.starts_with("cauda_") => cauda(a, &n[6..], c, d)?,
        _ => return Ok(false),
    }
    Ok(true)
}

/// Cauda presa ao quadril, com mola.
fn cauda(a: &mut Atelie, tipo: &str, c: &str, d: &str) -> Res<()> {
    let (p, qz) = (a.m.p, a.m.qd.1);
    // Gente de cauda: o pelo é da cor do cabelo, não da pele.
    let de_bicho = a.cores.contains_key("claro") || !matches!(tipo, "lobo" | "raposa" | "gato" | "tigre" | "leao");
    let pele = a.tinta(if !c.is_empty() { c } else if de_bicho { "pele" } else { "cabelo" }, "pele")?;
    let ponta = |a: &mut Atelie, padrao: &str| a.tinta(if !d.is_empty() { d } else if padrao == "claro" && !a.cores.contains_key(padrao) { "creme" } else { padrao }, "cabelo");
    let z = |v: f32| -qz * 0.70 - v * p;
    let (l, perfil, mola): (Vec<P3>, Vec<P3>, f32) = match tipo {
        "lobo" => (vec![[0.0, 0.03 * p, z(0.0)], [0.0, -0.06 * p, z(0.17)], [0.0, -0.32 * p, z(0.30)], [0.0, -0.64 * p, z(0.30)]], vec![[0.0, 0.050, 0.050], [0.35, 0.105, 0.105], [0.72, 0.095, 0.095], [1.0, 0.008, 0.008]], 0.45),
        "raposa" => (vec![[0.0, 0.03 * p, z(0.0)], [0.0, -0.08 * p, z(0.20)], [0.0, -0.28 * p, z(0.40)], [0.0, -0.46 * p, z(0.62)]], vec![[0.0, 0.045, 0.045], [0.45, 0.140, 0.140], [0.75, 0.125, 0.125], [1.0, 0.008, 0.008]], 0.40),
        "gato" | "tigre" => {
            let g = if tipo == "tigre" { 1.35 } else { 1.0 };
            (vec![[0.0, 0.03 * p, z(0.0)], [0.0, -0.20 * p, z(0.16)], [0.0, -0.40 * p, z(0.34)], [0.0, -0.36 * p, z(0.56)], [0.0, -0.14 * p, z(0.66)]], vec![[0.0, 0.034 * g, 0.034 * g], [0.8, 0.030 * g, 0.030 * g], [1.0, 0.016 * g, 0.016 * g]], 0.40)
        }
        "leao" | "touro" => {
            let cai = if tipo == "touro" { 0.20 } else { 0.34 };
            (vec![[0.0, 0.03 * p, z(0.0)], [0.0, -0.18 * p, z(cai * 0.7)], [0.0, -0.46 * p, z(cai)], [0.0, -0.72 * p, z(cai * 1.15)]], vec![[0.0, 0.032, 0.032], [0.74, 0.024, 0.024], [0.84, 0.062, 0.062], [1.0, 0.006, 0.006]], 0.50)
        }
        "lagarto" => (vec![[0.0, 0.04 * p, z(-0.02)], [0.0, -0.16 * p, z(0.20)], [0.0, -0.52 * p, z(0.44)], [0.0, -0.84 * p, z(0.78)], [0.0, -0.92 * p, z(1.12)]], vec![[0.0, 0.130, 0.120], [0.35, 0.105, 0.100], [0.75, 0.055, 0.055], [1.0, 0.008, 0.008]], 0.25),
        "rato" => (vec![[0.0, 0.02 * p, z(0.0)], [0.0, -0.24 * p, z(0.14)], [0.0, -0.66 * p, z(0.32)], [0.0, -0.88 * p, z(0.66)], [0.0, -0.80 * p, z(1.02)]], vec![[0.0, 0.034, 0.034], [0.6, 0.022, 0.022], [1.0, 0.010, 0.010]], 0.35),
        "coelho" => {
            let r = a.tinta(if c.is_empty() { "claro" } else { c }, "pele")?;
            a.bola("cauda", "hips", &r, [0.0, 0.0, -qz - 0.05 * p], [0.085 * p, 0.085 * p, 0.080 * p]).tom = 0.08;
            return Ok(());
        }
        "pena" => {
            for (k, x) in [0.0f32, 0.10, -0.10, 0.20, -0.20].into_iter().enumerate() {
                let l = [[x * 0.3 * p, 0.03 * p, z(0.0)], [x * 0.8 * p, -0.20 * p, z(0.16)], [x * p * 1.1, (-0.50 + x.abs() * 0.5) * p, z(0.30)]];
                let f = a.via(&format!("cauda_pena{k}"), "hips", &pele, &l, &[[0.0, 0.030 * p, 0.7], [0.6, 0.066 * p, 0.9], [1.0, 0.020 * p, 0.5]]);
                f.tom = if k % 2 == 0 { 0.05 } else { -0.05 };
            }
            return Ok(());
        }
        // De demônio: fina, com ponta de seta.
        _ => (vec![[0.0, 0.02 * p, z(0.0)], [0.0, -0.26 * p, z(0.16)], [0.0, -0.50 * p, z(0.40)], [0.0, -0.40 * p, z(0.66)], [0.0, -0.16 * p, z(0.70)]], vec![[0.0, 0.032, 0.032], [0.78, 0.018, 0.018], [0.82, 0.070, 0.030], [1.0, 0.006, 0.006]], 0.35),
    };
    // No sprite pequeno a cauda não afina até sumir.
    let perfil: Vec<P3> = perfil.iter().map(|q| [q[0], (q[1] * p).max(if q[1] < 0.015 { 0.3 } else { 0.85 }), (q[2] * p).max(if q[2] < 0.015 { 0.3 } else { 0.85 })]).collect();
    let orla = match tipo {
        "raposa" => Some((ponta(a, "claro")?, -0.17 * p)),
        "leao" | "touro" => Some((ponta(a, "cabelo")?, -0.17 * p)),
        "tigre" => Some((ponta(a, "cabelo")?, 0.0)),
        _ => None,
    };
    let f = a.poe(Forma { nome: "cauda".into(), tipo: "tubo".into(), ossos: vec!["hips".into()], rampa: pele, caminho: l, perfil, quina: 2.0, tampa: [1.0, 1.0], mola, prende: 42.0, orla, ..Default::default() });
    if tipo == "tigre" {
        f.textura = Some(Textura { tipo: "listras".into(), passo: (p * 0.06).max(2.0) });
    }
    Ok(())
}

/// O tronco de quem não tem pele. `false`: é de carne, e o corpo comum serve.
pub(crate) fn tronco_nu(a: &mut Atelie, pele: &str) -> bool {
    let (p, esp, pei, omb) = (a.m.p, a.m.esp, a.m.pei, a.m.omb);
    let ((px, pz), (cx, cz)) = (a.m.pt, a.m.ct);
    match a.materia {
        Materia::Osso => {
            let g = (0.036 * p).max(1.05);
            a.tubo("coluna", &["spine", "chest"], pele, &[[0.0, g, g], [1.0, g * 0.85, g * 0.85]]);
            let n = (esp / 3.0).round().clamp(2.0, 5.0);
            for k in 0..n as usize {
                a.bola(&format!("vertebra{k}"), "spine", pele, [0.0, esp * (k as f32 + 0.5) / n, 0.01 * p], [g * 1.6, esp / n * 0.40, g * 1.5]).tom = 0.08;
            }
            // O escuro de dentro separa as costelas umas das outras.
            let q = a.rampa("vazio", [70, 52, 74], 0.0);
            a.bola("vazio", "chest", &q, [0.0, pei * 0.44, -0.02 * p], [px * 0.78, pei * 0.60, pz * 0.74]).tom = -0.20;
            let n = (pei / 2.9).floor().clamp(2.0, 5.0);
            let r = (0.024 * p).clamp(0.72, 2.2);
            for k in 0..n as usize {
                let t = k as f32 / (n - 1.0);
                let (yy, x) = (pei * (0.88 - 0.78 * t), px * (0.92 + 0.16 * (t * std::f32::consts::PI).sin() - 0.06 * t));
                let f = a.via(&format!("costela{k}"), "chest", pele, &[[0.02 * p, yy, -pz * 0.92], [x * 0.80, yy + 0.008 * p, -pz * 0.72], [x, yy - 0.025 * p, 0.0], [x * 0.74, yy - 0.050 * p, pz * 0.82], [0.030 * p, yy - 0.060 * p, pz * 1.06]], &[[0.0, r, r], [1.0, r * 0.9, r * 0.9]]);
                (f.fino, f.tom, f.espelha) = (true, 0.10, true);
            }
            let f = a.via("esterno", "chest", pele, &[[0.0, pei * 0.90, pz * 0.96], [0.0, pei * 0.10, pz * 1.12]], &[[0.0, g * 0.8, g * 0.6], [1.0, g * 0.6, g * 0.5]]);
            (f.fino, f.tom) = (true, 0.12);
            let f = a.via("clavicula", "chest", pele, &[[0.0, pei * 0.95, pz * 0.70], [omb * 0.90, pei * 0.95, 0.0]], &[[0.0, r * 1.05, r * 1.05], [1.0, r * 1.25, r * 1.25]]);
            (f.fino, f.tom, f.espelha) = (true, 0.10, true);
        }
        Materia::Pedra => {
            a.bola("ventre", "spine", pele, [0.0, esp * 0.36, 0.0], [cx * 0.92, esp * 0.92, cz * 1.10]).quina = 3.0;
            let f = a.bola("tronco", "chest", pele, [0.0, pei * 0.46, 0.0], [px * 1.06, pei * 0.92, pz * 1.12]);
            (f.quina, f.tom) = (2.8, 0.02);
            // Rachaduras acesas em volta do núcleo.
            let luz = a.cores.get("magia").copied().unwrap_or([70, 208, 206]);
            let (o, b) = (a.rampa("nucleo", luz, 0.0), a.rampa("vazio", [38, 34, 48], 0.0));
            a.bola("engaste", "chest", &b, [0.0, pei * 0.46, pz * 0.86], [0.150 * p, 0.150 * p, pz * 0.34]).quina = 2.4;
            a.vivos.push(Vivo { tipo: "orbe".into(), osso: "chest".into(), em: [0.0, pei * 0.46, pz * 1.16], acima: 0.0, raio: (0.105 * p).max(2.2), rampa: o.clone(), ilumina: Some((o, 0.55 * p, 0.55)), acoes: vec![] });
        }
        Materia::Lata => {
            let q = a.tinta("cabelo", "cabelo").unwrap_or_else(|_| pele.to_string());
            a.bola("ventre", "spine", &q, [0.0, esp * 0.45, 0.0], [cx * 0.78, esp * 0.80, cz * 0.86]).tom = 0.04;
            let f = a.bola("tronco", "chest", pele, [0.0, pei * 0.44, 0.0], [px * 1.04, pei * 0.74, pz * 1.10]);
            (f.quina, f.metal) = (4.0, 0.5);
            let b = a.rampa("vazio", [38, 34, 48], 0.0);
            a.caixa("painel", "chest", &b, [0.0, pei * 0.42, pz * 0.98], [px * 0.52, pei * 0.34, pz * 0.20]).quina = 5.0;
            let luz = a.cores.get("principal").copied().unwrap_or([58, 216, 232]);
            let o = a.rampa("luz", luz, 0.0);
            let f = a.bola("painel_luz", "chest", &o, [0.0, pei * 0.42, pz * 1.10], [px * 0.26, pei * 0.17, pz * 0.18]);
            (f.quina, f.tom) = (3.0, 0.14);
        }
        _ => return false,
    }
    true
}

pub(crate) fn bacia_nua(a: &mut Atelie, pele: &str) -> bool {
    let (p, (qx, qz)) = (a.m.p, a.m.qd);
    match a.materia {
        Materia::Osso => {
            let f = a.bola("bacia", "hips", pele, [0.0, 0.012 * p, 0.0], [qx * 0.98, 0.075 * p, qz * 0.92]);
            (f.quina, f.tom) = (2.4, 0.04);
        }
        Materia::Pedra => a.bola("bacia", "hips", pele, [0.0, -0.02 * p, 0.0], [qx * 1.04, 0.16 * p, qz * 1.14]).quina = 3.0,
        Materia::Lata => {
            let f = a.bola("bacia", "hips", pele, [0.0, 0.0, 0.0], [qx * 1.0, 0.11 * p, qz * 1.06]);
            (f.quina, f.metal) = (4.0, 0.5);
        }
        _ => return false,
    }
    true
}

pub(crate) fn braco_nu(a: &mut Atelie, pele: &str) -> bool {
    let (p, br, ab, ante) = (a.m.p, a.m.br, a.m.ab, a.m.ante);
    match a.materia {
        Materia::Osso => {
            for (n, o, g) in [("umero", "arm_l", 1.0f32), ("radio", "forearm_l", 0.94)] {
                let (r, q) = ((0.030 * p * g).max(0.95), (0.046 * p * g).max(1.35));
                let f = a.tubo(n, &[o], pele, &[[0.0, q, q], [0.16, r, r], [0.84, r, r], [1.0, q * 0.95, q * 0.95]]);
                (f.fino, f.tom) = (true, 0.07);
            }
        }
        Materia::Pedra => {
            let f = a.bola("ombro", "arm_l", pele, [br * 0.45, br * 0.10, 0.0], [br * 1.50, br * 1.30, br * 1.45]);
            (f.quina, f.tom) = (3.0, -0.03);
            let f = a.tubo("braco", &["arm_l"], pele, &[[0.0, br * 0.90, br * 0.90], [1.0, br * 0.78, br * 0.78]]);
            (f.quina, f.tom) = (2.8, -0.05);
            let f = a.bola("antebraco", "forearm_l", pele, [0.0, -ante * 0.52, 0.0], [ab * 1.22, ante * 0.62, ab * 1.24]);
            (f.quina, f.tom) = (2.8, 0.0);
        }
        Materia::Lata => {
            let q = a.tinta("cabelo", "cabelo").unwrap_or_else(|_| pele.to_string());
            let f = a.bola("ombro", "arm_l", pele, [br * 0.20, br * 0.05, 0.0], [br * 1.25, br * 1.15, br * 1.22]);
            f.metal = 0.55;
            a.tubo("braco", &["arm_l"], &q, &[[0.0, br * 0.62, br * 0.62], [1.0, br * 0.58, br * 0.58]]).tom = 0.05;
            let f = a.via("antebraco", "forearm_l", pele, &[[0.0, -ante * 0.06, 0.0], [0.0, -ante * 0.5, 0.0], [0.0, -ante * 0.98, 0.0]], &[[0.0, ab * 0.84, ab * 0.84], [0.5, ab * 1.08, ab * 1.08], [1.0, ab * 1.04, ab * 1.04]]);
            (f.metal, f.tampa) = (0.55, [0.4, 0.3]);
        }
        _ => return false,
    }
    true
}

pub(crate) fn mao_nua(a: &mut Atelie, pele: &str) -> bool {
    let mao = a.m.mao;
    match a.materia {
        Materia::Osso => {
            let g = mao.max(1.7);
            a.bola("mao", "hand_l", pele, [0.0, -g * 0.80, g * 0.12], [g * 0.74, g * 1.10, g * 0.74]).tom = 0.08;
        }
        Materia::Pedra => a.caixa("mao", "hand_l", pele, [0.0, -mao * 0.85, mao * 0.10], [mao * 1.18, mao * 1.10, mao * 1.14]).tom = 0.04,
        Materia::Lata => {
            let q = a.tinta("cabelo", "cabelo").unwrap_or_else(|_| pele.to_string());
            a.caixa("mao", "hand_l", &q, [0.0, -mao * 0.80, mao * 0.10], [mao * 0.92, mao * 1.05, mao * 0.86]).tom = 0.06;
        }
        _ => return false,
    }
    true
}

pub(crate) fn perna_nua(a: &mut Atelie, pele: &str) -> bool {
    let (p, cx, cn) = (a.m.p, a.m.cx, a.m.cn);
    let canela = pf_motion::body::SHIN * p;
    match a.materia {
        Materia::Osso => {
            for (n, o, g) in [("femur", "thigh_l", 1.0f32), ("tibia", "shin_l", 0.92)] {
                let (r, q) = ((0.034 * p * g).max(1.0), (0.052 * p * g).max(1.45));
                let f = a.tubo(n, &[o], pele, &[[0.0, q, q], [0.15, r, r], [0.85, r * 0.96, r * 0.96], [1.0, q * 0.88, q * 0.88]]);
                (f.fino, f.tom) = (true, 0.06);
            }
        }
        Materia::Pedra => {
            let f = a.tubo("coxa", &["thigh_l"], pele, &[[0.0, cx * 0.86, cx * 0.92], [1.0, cx * 0.74, cx * 0.80]]);
            (f.quina, f.tom) = (2.8, 0.02);
            let f = a.bola("canela", "shin_l", pele, [0.0, -canela * 0.50, 0.0], [cn * 1.16, canela * 0.58, cn * 1.22]);
            (f.quina, f.tom) = (3.0, 0.03);
        }
        Materia::Lata => {
            let q = a.tinta("cabelo", "cabelo").unwrap_or_else(|_| pele.to_string());
            a.tubo("coxa", &["thigh_l"], &q, &[[0.0, cx * 0.52, cx * 0.54], [1.0, cx * 0.50, cx * 0.52]]).tom = 0.05;
            a.bola("joelho", "shin_l", pele, [0.0, 0.0, cn * 0.12], [cn * 0.92, cn * 0.92, cn * 0.96]).metal = 0.55;
            let f = a.via("canela", "shin_l", pele, &[[0.0, -canela * 0.14, 0.0], [0.0, -canela * 0.6, 0.0], [0.0, -canela * 0.98, 0.0]], &[[0.0, cn * 0.88, cn * 0.92], [0.6, cn * 1.12, cn * 1.18], [1.0, cn * 1.18, cn * 1.26]]);
            (f.metal, f.tampa) = (0.55, [0.4, 0.2]);
        }
        _ => return false,
    }
    true
}

pub(crate) fn pe_nu(a: &mut Atelie, pele: &str) -> bool {
    let (p, cn) = (a.m.p, a.m.cn);
    match a.materia {
        Materia::Osso => {
            let g = (0.044 * p).max(1.3);
            a.via("pe", "foot_l", pele, &[[0.0, -0.012 * p, -g * 0.9], [0.0, -0.020 * p, g * 1.2], [0.0, -0.034 * p, 0.12 * p + g * 1.3]], &[[0.0, g * 0.95, g * 0.90], [0.5, g * 1.20, g * 0.76], [1.0, g * 0.95, g * 0.46]]).tom = 0.06;
        }
        Materia::Pedra => a.caixa("pe", "foot_l", pele, [0.0, 0.010 * p, 0.045 * p], [cn * 1.22, 0.055 * p, cn * 1.60]).tom = -0.03,
        Materia::Lata => {
            let f = a.caixa("pe", "foot_l", pele, [0.0, 0.004 * p, 0.050 * p], [cn * 1.14, 0.050 * p, cn * 1.66]);
            (f.metal, f.tom) = (0.5, -0.04);
        }
        _ => return false,
    }
    true
}

/// Faixas da múmia: o que ficou com a cor da pele ganha as voltas do pano.
pub(crate) fn enfaixar(a: &mut Atelie, pele: &str) {
    let c = a.cores["pele"].map(|v| (v as f32 * 0.72) as u8);
    let q = a.rampa("dobra", c, 0.0);
    let passo = (a.m.p * 0.105).max(3.0);
    for f in a.formas.iter_mut().filter(|f| f.rampa == pele && !f.nome.starts_with("tira") && f.tipo != "pano") {
        f.orla = Some((q.clone(), 0.0));
        f.textura = Some(Textura { tipo: "faixas".into(), passo });
    }
}

/// Listras do tigre no que ficou com a cor da pele.
pub(crate) fn listrar(a: &mut Atelie, pele: &str) -> Res<()> {
    let q = a.tinta("cabelo", "cabelo")?;
    let passo = (a.m.p * 0.16).max(4.0);
    for f in a.formas.iter_mut().filter(|f| f.rampa == pele && matches!(f.nome.as_str(), "tronco" | "tronco_barriga" | "braco" | "perna" | "bacia")) {
        f.orla = Some((q.clone(), 0.0));
        f.textura = Some(Textura { tipo: "tigre".into(), passo });
    }
    Ok(())
}

/// Peito nu de gente: a dobra debaixo do peitoral, o meio do peito e da barriga e o umbigo. Sem elas o tronco é
/// uma cor só.
pub(crate) fn musculos(a: &mut Atelie, pele: &str) {
    if a.materia != Materia::Carne || a.cores.contains_key("claro") || a.m.p < 26.0 {
        return;
    }
    let (esp, pei, (px, pz), (cx, cz), gordo) = (a.m.esp, a.m.pei, a.m.pt, a.m.ct, a.m.barriga > 0.0);
    let g = (a.m.p * 0.013).max(0.5);
    for (k, s) in [1.0f32, -1.0].into_iter().enumerate() {
        let n = ["peitoral", "peitoral_r"][k];
        let f = a.via(n, "chest", pele, &[[s * px * 0.10, pei * 0.20, pz * 0.97], [s * px * 0.42, pei * 0.12, pz * 0.90], [s * px * 0.76, pei * 0.34, pz * 0.66]], &[[0.0, g, g], [0.5, g * 1.15, g], [1.0, g * 0.8, g]]);
        (f.tom, f.fino) = (-0.13, true);
    }
    let f = a.via("esterno", "chest", pele, &[[0.0, pei * 0.72, pz * 0.86], [0.0, pei * 0.22, pz * 0.99]], &[[0.0, g * 0.8, g], [1.0, g * 0.8, g]]);
    (f.tom, f.fino) = (-0.08, true);
    if !gordo {
        let f = a.via("linha_da_barriga", "spine", pele, &[[0.0, esp * 0.95, cz * 1.12], [0.0, esp * 0.30, cz * 1.0]], &[[0.0, g * 0.8, g], [1.0, g * 0.8, g]]);
        (f.tom, f.fino) = (-0.08, true);
        for (k, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let f = a.via(["abdomen", "abdomen_r"][k], "spine", pele, &[[s * cx * 0.14, esp * 0.66, cz * 1.04], [s * cx * 0.46, esp * 0.70, cz * 0.94]], &[[0.0, g * 0.7, g], [1.0, g * 0.7, g]]);
            (f.tom, f.fino) = (-0.07, true);
        }
    }
}

/// Peito e barriga mais claros de quem tem pelagem, quando estão à mostra.
pub(crate) fn peito_claro(a: &mut Atelie) -> Res<()> {
    if !a.cores.contains_key("claro") {
        return Ok(());
    }
    let r = a.tinta("claro", "claro")?;
    let (esp, pei, (px, pz), (cx, cz)) = (a.m.esp, a.m.pei, a.m.pt, a.m.ct);
    // Uma faixa só, do pescoço ao cinto, mais larga no peito. Na barriga ela a acompanha e para antes do cinto.
    let z = pz * 0.34;
    let barriga = a.m.barriga > 0.0;
    let (y0, z0) = if barriga { (-esp * 0.30, cz * 0.10) } else { (-esp * 0.98, cz * 0.34) };
    if barriga {
        a.pela_barriga("claro_meio", &r, cx * 0.56, 0.0).into_iter().for_each(|f| f.tom = 0.05);
    }
    let f = a.via("peito_claro", "chest", &r, &[[0.0, y0, z0], [0.0, y0 * 0.36, (z + z0) * 0.5], [0.0, pei * 0.42, z], [0.0, pei * 1.02, z * 0.7]], &[[0.0, cx * 0.52, cz * 0.70], [0.34, cx * 0.60, cz * 0.70], [0.72, px * 0.62, pz * 0.72], [1.0, px * 0.34, pz * 0.52]]);
    f.tom = 0.05;
    Ok(())
}
