//! Receitas de item que não se veste nem se empunha: comida, poção, tesouro, material, livro, ferramenta,
//! símbolo. Mesmas medidas e mesma bancada de `receitas`.

use crate::criar::P3;
use crate::item::{faixa, macia, roda, Bancada, Feitio, Vulto, P2};
use crate::receitas::{chama, coracao, coroa, escala, estrela, lapidada, placa, prisma, rocha};
use pf_core::Res;
use std::f32::consts::TAU;

/// Caveira de frente em volta de `c`, com meia largura `r`.
fn caveira(b: &mut Bancada, osso: &str, fundo: &str, c: P2, r: f32, z: f32, liso: bool) {
    let e = |l: &[P2]| escala(l, r, r, c);
    let v = |k: f32, e: f32| if liso { Vulto::Chapa(0.02, 0.03) } else { Vulto::Chapa(k, e) };
    b.figura("cranio", osso, &[macia(&e(&[[0.0, 1.05], [0.72, 0.82], [1.0, 0.24], [0.84, -0.24], [0.52, -0.42], [0.46, -0.94], [0.0, -1.02], [-0.46, -0.94], [-0.52, -0.42], [-0.84, -0.24], [-1.0, 0.24], [-0.72, 0.82]]))], z, if liso { v(0.0, 0.0) } else { Vulto::Fofo(0.8) }).tom = 0.05;
    for s in [1.0f32, -1.0] {
        b.figura("olho", fundo, &[macia(&e(&[[s * 0.14, 0.10], [s * 0.40, 0.20], [s * 0.66, 0.06], [s * 0.60, -0.24], [s * 0.34, -0.30], [s * 0.14, -0.14]]))], z + r * 0.86, v(0.02, 0.03)).tom = -0.1;
    }
    b.figura("nariz", fundo, &[e(&[[0.0, -0.22], [0.12, -0.46], [-0.12, -0.46]])], z + r * 0.86, v(0.02, 0.03)).tom = -0.1;
    for x in [-0.22f32, 0.0, 0.22] {
        b.risco(&[[c[0] + x * r, c[1] - 0.68 * r, z + r], [c[0] + x * r, c[1] - 0.92 * r, z + r]], -2, if liso { 40 } else { 20 });
    }
}

/// Vidro com líquido até a altura `nivel`, gargalo e rolha. `l` = (altura, raio) de baixo para cima.
fn frasco(b: &mut Bancada, cor: &str, padrao: &str, l: &[P2], nivel: f32) -> Res<()> {
    let (q, v, w) = (b.cor(cor, padrao, false)?, b.cor("", "#cfe2ee", false)?, b.cor("", "madeira", false)?);
    let raio = |y: f32| l.windows(2).find(|w| y <= w[1][0]).map_or(l[l.len() - 1][1], |w| w[0][1] + (w[1][1] - w[0][1]) * ((y - w[0][0]) / (w[1][0] - w[0][0])).clamp(0.0, 1.0));
    let r = raio(nivel);
    let mut baixo: Vec<P2> = l.iter().copied().filter(|p| p[0] < nivel - 0.01).collect();
    baixo.push([nivel, r]);
    let mut cima: Vec<P2> = l.iter().copied().filter(|p| p[0] > nivel + 0.01).collect();
    cima.insert(0, [nivel, r]);
    let topo = l[l.len() - 1];
    b.torno("liquido", &q, &baixo).tom = 0.06;
    b.torno("vidro", &v, &cima).tom = -0.08;
    b.torno("boca", &v, &[[topo[0] - 0.02, topo[1] + 0.045], [topo[0] + 0.05, topo[1] + 0.045]]).tom = 0.04;
    b.torno("rolha", &w, &[[topo[0] + 0.03, topo[1] - 0.015], [topo[0] + 0.15, topo[1] + 0.01]]).tom = 0.05;
    // Linha do líquido: o tom mais claro da cor dele.
    b.risco(&(-6..=6).map(|i| { let a = i as f32 / 6.0 * 1.2; [r * a.sin(), nivel - 0.015, r * a.cos()] }).collect::<Vec<_>>(), 2, 20);
    Ok(())
}

pub(crate) fn receita(b: &mut Bancada, nome: &str, c: &str, d: &str) -> Res<Feitio> {
    let f = |olhar: P3, chave: &[&str]| Feitio { olhar, chave: chave.iter().map(|s| s.to_string()).collect(), furo: false };
    let deitada = [0.0, 0.0, -45.0];
    Ok(match nome {
        // ---------------------------------------------------------------- frascos
        "pocao" | "pocao_vida" | "veneno" => {
            let padrao = if nome == "veneno" { "verde" } else { "vermelho" };
            frasco(b, c, padrao, &[[-0.47, 0.17], [-0.45, 0.25], [-0.35, 0.365], [-0.19, 0.41], [-0.03, 0.365], [0.10, 0.22], [0.16, 0.125], [0.27, 0.115]], -0.02)?;
            match nome {
                "pocao_vida" => {
                    let e = b.cor(d, "creme", false)?;
                    b.figura("emblema", &e, &[coracao([0.0, -0.21], 0.165)], 0.46, Vulto::Chapa(0.02, 0.04)).tom = 0.16;
                }
                "veneno" => {
                    let (e, p) = (b.cor(d, "osso", false)?, b.cor("", "preto", false)?);
                    caveira(b, &e, &p, [0.0, -0.20], 0.18, 0.46, true);
                }
                _ => {}
            }
            b.brilho([-0.21, -0.07, 0.33], [0.032, 0.075], -28.0);
            f([10.0, 0.0, 0.0], match nome { "pocao" => &["liquido", "vidro", "rolha"], "veneno" => &["liquido", "vidro", "cranio"], _ => &["liquido", "vidro", "emblema"] })
        }
        "pocao_mana" | "frasco" => {
            frasco(b, c, if nome == "frasco" { "roxo" } else { "azul" }, &[[-0.47, 0.35], [-0.44, 0.405], [-0.37, 0.40], [-0.05, 0.22], [0.08, 0.13], [0.27, 0.115]], -0.05)?;
            if nome == "pocao_mana" {
                let e = b.cor(d, "creme", false)?;
                b.figura("emblema", &e, &[estrela([0.0, -0.255], 4, 0.20, 0.32)], 0.46, Vulto::Chapa(0.02, 0.03)).tom = 0.16;
            } else {
                for (x, y, r) in [(0.10f32, -0.22f32, 0.045f32), (-0.02, -0.34, 0.035), (0.17, -0.36, 0.03)] {
                    b.brilho([x, y, 0.36], [r * 0.5, r * 0.5], 0.0);
                }
            }
            b.brilho([-0.20, -0.24, 0.24], [0.028, 0.10], 28.0);
            f([10.0, 0.0, 0.0], if nome == "frasco" { &["liquido", "vidro", "rolha"] } else { &["liquido", "vidro", "emblema"] })
        }
        "garrafa" => {
            let (v, r, w, m) = (b.cor(c, "verde_escuro", false)?, b.cor(d, "creme", false)?, b.cor("", "madeira", false)?, b.cor("", "vinho", false)?);
            b.torno("vidro", &v, &[[-0.50, 0.17], [-0.48, 0.195], [0.04, 0.195], [0.14, 0.15], [0.22, 0.075], [0.42, 0.065]]).tom = 0.05;
            b.torno("boca", &m, &[[0.32, 0.085], [0.43, 0.085]]);
            b.torno("rolha", &w, &[[0.42, 0.055], [0.50, 0.06]]);
            b.torno("rotulo", &r, &[[-0.32, 0.205], [-0.06, 0.205]]).tom = 0.05;
            b.figura("uva", &m, &[macia(&[[-0.07, -0.13], [0.07, -0.13], [0.05, -0.22], [0.0, -0.27], [-0.05, -0.22]])], 0.21, Vulto::Chapa(0.02, 0.03)).tom = 0.06;
            b.brilho([-0.10, 0.02, 0.17], [0.022, 0.05], 0.0);
            f([0.0; 3], &["vidro", "rotulo", "uva"])
        }
        "caneca" => {
            let (w, e, m) = (b.cor(c, "madeira", false)?, b.cor("", "branco", false)?, b.cor(d, "aco", true)?);
            b.via("alca", &w, &[[0.22, 0.14, 0.0], [0.42, 0.14, 0.0], [0.45, -0.08, 0.0], [0.38, -0.28, 0.0], [0.20, -0.28, 0.0]], &[[0.0, 0.055, 0.055], [1.0, 0.055, 0.055]], 1.0);
            b.torno("corpo", &w, &[[-0.46, 0.27], [-0.42, 0.29], [0.24, 0.265]]).tom = 0.05;
            for x in [-0.15f32, 0.0, 0.15] {
                b.risco(&[[x, -0.24, 0.4], [x, 0.12, 0.4]], -1, 24);
            }
            for y in [-0.36f32, 0.14] {
                b.torno("aro", &m, &[[y, 0.298], [y + 0.09, 0.295]]).tom = 0.05;
            }
            for (x, y, r) in [(-0.17f32, 0.32f32, 0.13f32), (0.02, 0.36, 0.15), (0.18, 0.31, 0.12), (-0.04, 0.28, 0.17)] {
                b.bola("espuma", &e, [x, y, 0.06], [r, r * 0.9, r * 1.2]).tom = 0.06;
            }
            b.via("espuma_fio", &e, &[[-0.16, 0.26, 0.24], [-0.17, 0.10, 0.27]], &[[0.0, 0.06, 0.05], [1.0, 0.05, 0.05]], 0.8).tampa = [1.0, 1.0];
            f([8.0, 0.0, 0.0], &["corpo", "espuma", "alca"])
        }
        "calice" => {
            let (o, g, v) = (b.cor(c, "ouro", true)?, b.cor(d, "vermelho", false)?, b.cor("", "vinho", false)?);
            b.torno("pe", &o, &[[-0.48, 0.25], [-0.44, 0.26], [-0.40, 0.14], [-0.33, 0.055], [-0.20, 0.05]]);
            b.bola("no", &o, [0.0, -0.17, 0.0], [0.095, 0.075, 0.095]).tom = 0.06;
            b.torno("copo", &o, &[[-0.12, 0.06], [-0.07, 0.17], [0.06, 0.285], [0.20, 0.315], [0.44, 0.33]]).tampa = [0.0, 0.0];
            b.torno("vinho", &v, &[[0.43, 0.27], [0.447, 0.265]]).tom = 0.34;
            b.torno("borda", &o, &[[0.36, 0.345], [0.44, 0.35]]).tom = 0.10;
            b.bola("pedra", &g, [0.0, 0.14, 0.30], [0.07, 0.075, 0.05]).tom = 0.12;
            f([20.0, 0.0, 0.0], &["copo", "pe", "vinho", "pedra"])
        }
        // ---------------------------------------------------------------- comida
        "pao" => {
            let (p, m) = (b.cor(c, "#c4823e", false)?, b.cor(d, "creme", false)?);
            b.figura("casca", &p, &[macia(&[[-0.47, -0.04], [-0.34, 0.17], [0.0, 0.25], [0.34, 0.17], [0.47, -0.04], [0.40, -0.20], [0.0, -0.25], [-0.40, -0.20]])], 0.0, Vulto::Fofo(0.9)).tom = 0.05;
            for x in [-0.24f32, 0.0, 0.24] {
                b.figura("corte", &m, &[faixa(&[([x + 0.07, 0.17], 0.006), ([x + 0.02, 0.06], 0.050), ([x - 0.07, -0.05], 0.004)])], 0.44, Vulto::Chapa(0.02, 0.03)).tom = 0.05;
            }
            f([0.0, 0.0, 14.0], &["casca", "corte"])
        }
        "carne" => {
            let (r, o) = (b.cor(c, "#b05a30", false)?, b.cor(d, "osso", false)?);
            b.via("osso", &o, &[[0.0, -0.52, 0.0], [0.0, -0.08, 0.0]], &[[0.0, 0.05, 0.05], [1.0, 0.055, 0.055]], 1.0);
            for s in [1.0f32, -1.0] {
                b.bola("no", &o, [s * 0.055, -0.53, 0.0], [0.07, 0.07, 0.07]);
            }
            b.via("carne", &r, &[[0.0, -0.24, 0.0], [0.0, 0.06, 0.0], [0.0, 0.42, 0.0]], &[[0.0, 0.085, 0.085], [0.25, 0.15, 0.15], [0.68, 0.27, 0.25], [1.0, 0.17, 0.16]], 1.0).tampa = [0.6, 0.6];
            b.risco(&[[0.13, 0.32, 0.3], [0.17, 0.16, 0.3], [0.12, 0.0, 0.3]], -1, 24);
            b.brilho([-0.10, 0.27, 0.22], [0.03, 0.07], -20.0);
            f([0.0, 0.0, -40.0], &["carne", "osso", "no"])
        }
        "fruta" => {
            let (r, g, w) = (b.cor(c, "vermelho", false)?, b.cor(d, "verde", false)?, b.cor("", "marrom_escuro", false)?);
            b.figura("polpa", &r, &[macia(&[[0.0, 0.18], [0.18, 0.26], [0.36, 0.20], [0.44, -0.02], [0.36, -0.30], [0.17, -0.46], [0.0, -0.42], [-0.17, -0.46], [-0.36, -0.30], [-0.44, -0.02], [-0.36, 0.20], [-0.18, 0.26]])], 0.0, Vulto::Fofo(0.95)).tom = 0.05;
            b.via("cabo", &w, &[[0.0, 0.16, 0.10], [0.02, 0.30, 0.08], [0.07, 0.42, 0.05]], &[[0.0, 0.035, 0.035], [1.0, 0.035, 0.035]], 0.9);
            b.figura("folha", &g, &[faixa(&[([0.05, 0.30], 0.01), ([0.19, 0.41], 0.085), ([0.38, 0.42], 0.006)])], 0.14, Vulto::Quilha(0.05)).tom = 0.10;
            b.brilho([-0.20, 0.06, 0.40], [0.045, 0.085], -28.0);
            f([0.0; 3], &["polpa", "folha", "cabo"])
        }
        "queijo" => {
            let (q, e) = (b.cor(c, "#f0b83c", false)?, b.cor(d, "#c07f2a", false)?);
            // Cunha: tampo claro em triângulo e a face cortada embaixo dele.
            let (a, bb, k) = ([-0.48, 0.02], [0.48, 0.10], [0.16, 0.36]);
            let h = 0.38;
            b.facetas("cunha", &q, &[
                (vec![[a[0], a[1], 0.10], [bb[0], bb[1], 0.0], [k[0], k[1], -0.2]], 0.20),
                (vec![[a[0], a[1], 0.10], [bb[0], bb[1], 0.0], [bb[0], bb[1] - h, 0.0], [a[0], a[1] - h, 0.10]], -0.05),
            ], 1.0);
            for (x, y, r) in [(-0.26f32, -0.15f32, 0.080f32), (0.08, -0.19, 0.095), (0.34, -0.08, 0.060)] {
                b.figura("furo", &e, &[roda(x, y, r, r)], 0.14, Vulto::Chapa(0.005, 0.02)).tom = -0.16;
                b.risco(&[[x + r * 0.55, y - r * 0.60, 0.3], [x - r * 0.35, y - r * 0.75, 0.3]], 2, 32);
            }
            f([0.0; 3], &["cunha", "furo"])
        }
        "peixe" => {
            let (p, l, v) = (b.cor(c, "azul", false)?, b.cor(d, "prata", false)?, b.cor("", "preto", false)?);
            b.figura("cauda", &p, &[vec![[0.24, 0.03], [0.48, 0.22], [0.42, 0.0], [0.48, -0.22], [0.24, -0.03]]], -0.02, Vulto::Chapa(0.04, 0.05));
            b.figura("barbatana", &p, &[macia(&[[-0.12, 0.17], [0.02, 0.32], [0.16, 0.26], [0.14, 0.12]]), macia(&[[-0.04, -0.17], [0.08, -0.30], [0.14, -0.14]])], -0.02, Vulto::Chapa(0.03, 0.04)).tom = -0.05;
            let corpo = macia(&[[-0.49, 0.0], [-0.34, 0.15], [-0.10, 0.21], [0.16, 0.10], [0.30, 0.0], [0.16, -0.10], [-0.10, -0.19], [-0.34, -0.14]]).pontos();
            b.figura("barriga", &l, std::slice::from_ref(&corpo), 0.0, Vulto::Fofo(0.8)).tom = 0.08;
            b.figura("dorso", &p, &[corpo.iter().map(|q| [q[0], q[1].max(-0.015)]).collect::<Vec<P2>>()], 0.05, Vulto::Fofo(0.8)).tom = 0.05;
            b.bola("olho", &v, [-0.33, 0.045, 0.24], [0.034, 0.034, 0.02]);
            b.risco(&[[-0.20, 0.13, 0.4], [-0.165, 0.0, 0.4], [-0.20, -0.12, 0.4]], -1, 20);
            for (x, y) in [(-0.05f32, 0.09f32), (0.05, 0.05), (-0.05, 0.01), (0.13, 0.03)] {
                b.risco(&[[x, y, 0.4]], 1, 28);
            }
            f([0.0, 0.0, 22.0], &["dorso", "barriga", "cauda"])
        }
        "ovo" => {
            let (e, p) = (b.cor(c, "creme", false)?, b.cor(d, "#c98f5c", false)?);
            b.torno("casca", &e, &[[-0.49, 0.02], [-0.47, 0.13], [-0.40, 0.25], [-0.26, 0.345], [-0.08, 0.375], [0.10, 0.34], [0.28, 0.25], [0.41, 0.14], [0.48, 0.03]]).tom = 0.05;
            for (x, y, r) in [(0.13f32, 0.20f32, 0.060f32), (-0.06, 0.0, 0.055), (0.20, -0.10, 0.065), (-0.18, -0.20, 0.055), (0.05, -0.32, 0.055), (-0.10, 0.31, 0.040)] {
                b.figura("pinta", &p, &[roda(x, y, r, r * 0.85)], 0.42, Vulto::Chapa(0.005, 0.02)).tom = 0.05;
            }
            b.brilho([-0.13, 0.16, 0.3], [0.03, 0.05], -30.0);
            f([0.0; 3], &["casca", "pinta"])
        }
        "cogumelo" => {
            let (r, e, m) = (b.cor(c, "vermelho", false)?, b.cor(d, "creme", false)?, b.cor("", "branco", false)?);
            b.torno("pe", &e, &[[-0.49, 0.16], [-0.44, 0.19], [-0.24, 0.135], [0.0, 0.12]]);
            b.torno("saia", &e, &[[-0.04, 0.32], [0.02, 0.36]]).tom = -0.10;
            b.torno("chapeu", &r, &[[-0.02, 0.45], [0.03, 0.47], [0.14, 0.43], [0.28, 0.32], [0.38, 0.17], [0.42, 0.03]]).tom = 0.06;
            for (a, y, r) in [(-0.62f32, 0.14f32, 0.075f32), (0.10, 0.19, 0.095), (0.85, 0.10, 0.07), (-0.25, 0.34, 0.05), (0.45, 0.32, 0.055), (-0.05, 0.03, 0.045)] {
                let q = if y < 0.2 { 0.44 } else { 0.27 };
                b.bola("pinta", &m, [a.sin() * q, y, a.cos() * q], [r, r * 0.8, 0.04]).tom = 0.10;
            }
            f([8.0, 0.0, 0.0], &["chapeu", "pe", "pinta"])
        }
        "erva" => {
            let (g, h) = (b.cor(c, "verde", false)?, b.cor(d, "verde_claro", false)?);
            b.via("caule", &g, &[[0.05, -0.50, 0.0], [0.0, -0.10, 0.0], [0.03, 0.26, 0.0]], &[[0.0, 0.03, 0.03], [1.0, 0.022, 0.022]], 0.6);
            for (i, (x0, y0, dx, dy)) in [(0.03f32, -0.26f32, 0.32f32, 0.10f32), (0.01, -0.16, -0.36, 0.13), (0.0, 0.0, 0.34, 0.15), (0.01, 0.08, -0.32, 0.17), (0.03, 0.20, 0.0, 0.29)].into_iter().enumerate() {
                b.figura("folha", if i % 2 == 0 { &g } else { &h }, &[faixa(&[([x0, y0], 0.008), ([x0 + dx * 0.40, y0 + dy * 0.62], 0.080), ([x0 + dx * 0.72, y0 + dy * 0.90], 0.064), ([x0 + dx * 1.2, y0 + dy], 0.004)])], 0.03 + 0.02 * i as f32, Vulto::Vinco(0.9)).tom = 0.08;
                b.risco(&[[x0 + dx * 0.15, y0 + dy * 0.24, 0.3], [x0 + dx * 0.80, y0 + dy * 0.94, 0.3]], -1, 24);
            }
            f([0.0; 3], &["folha", "caule"])
        }
        "flor" => {
            let (p, m, g) = (b.cor(c, "rosa", false)?, b.cor(d, "amarelo", false)?, b.cor("", "verde", false)?);
            b.via("caule", &g, &[[0.02, -0.52, -0.1], [0.05, -0.24, -0.1], [0.0, 0.10, -0.1]], &[[0.0, 0.032, 0.032], [1.0, 0.028, 0.028]], 0.8);
            for (s, y) in [(1.0f32, -0.34f32), (-1.0, -0.26)] {
                b.figura("folha", &g, &[faixa(&[([0.04, y], 0.008), ([0.04 + s * 0.14, y + 0.06], 0.070), ([0.04 + s * 0.32, y + 0.10], 0.004)])], -0.02, Vulto::Vinco(0.9)).tom = 0.06;
            }
            for i in 0..5 {
                let (s, k) = (i as f32 / 5.0 * TAU).sin_cos();
                b.figura("petala", &p, &[macia(&[[0.05f32, 0.05f32], [0.14, 0.17], [0.09, 0.31], [0.0, 0.29], [-0.09, 0.31], [-0.14, 0.17], [-0.05, 0.05]].map(|q| [q[0] * k + q[1] * s, 0.18 - q[0] * s + q[1] * k]))], 0.0, Vulto::Fofo(0.7)).tom = 0.06;
            }
            b.bola("miolo", &m, [0.0, 0.18, 0.12], [0.095, 0.095, 0.07]).tom = 0.10;
            f([0.0; 3], &["petala", "miolo", "folha"])
        }
        // ---------------------------------------------------------------- tesouro
        "chave" => {
            let (o, g) = (b.cor(c, "ouro", true)?, b.cor(d, "vermelho", false)?);
            b.aro("argola", &o, [0.0, 0.31, 0.0], [0.165, 0.165], 0.056, 1.2);
            b.via("haste", &o, &[[0.0, 0.15, 0.0], [0.0, -0.50, 0.0]], &[[0.0, 0.045, 0.045], [1.0, 0.045, 0.045]], 1.0);
            b.bola("anel", &o, [0.0, 0.10, 0.0], [0.09, 0.045, 0.09]).tom = 0.05;
            b.caixa("dente", &o, [0.12, -0.44, 0.0], [0.10, 0.045, 0.045]);
            b.caixa("dente", &o, [0.095, -0.29, 0.0], [0.075, 0.04, 0.045]);
            if !d.is_empty() {
                b.bola("pedra", &g, [0.0, 0.50, 0.02], [0.06, 0.06, 0.06]);
            }
            Feitio { olhar: deitada, chave: vec!["argola".into(), "haste".into(), "dente".into()], furo: true }
        }
        "moeda" => {
            let o = b.cor(c, "ouro", true)?;
            b.figura("borda", &o, &[roda(0.0, 0.0, 0.47, 0.49), roda(0.0, 0.0, 0.365, 0.385)], 0.03, Vulto::Chapa(0.05, 0.04)).tom = 0.06;
            b.figura("campo", &o, &[roda(0.0, 0.0, 0.39, 0.41)], 0.0, Vulto::Chapa(0.02, 0.02)).tom = -0.16;
            let e = match d { "estrela" => estrela([0.0, 0.0], 5, 0.26, 0.45).into(), "coracao" => coracao([0.0, 0.0], 0.22).into(), "caveira" => macia(&escala(&[[0.0, 1.05], [0.72, 0.82], [1.0, 0.24], [0.84, -0.24], [0.52, -0.42], [0.46, -0.94], [-0.46, -0.94], [-0.52, -0.42], [-0.84, -0.24], [-1.0, 0.24], [-0.72, 0.82]], 0.22, 0.22, [0.0, 0.0])), _ => coroa([0.0, -0.01], 0.175, 0.17).into() };
            b.figura("emblema", &o, &[e], 0.05, Vulto::Chapa(0.03, 0.04)).tom = 0.14;
            b.brilho([-0.27, 0.30, 0.1], [0.03, 0.03], 0.0);
            f([0.0; 3], &["borda", "campo", "emblema"])
        }
        "moedas" => {
            let o = b.cor(c, "ouro", true)?;
            for (x, z, n, r) in [(0.02f32, -0.26f32, 6, 0.21f32), (-0.27, 0.06, 4, 0.21), (0.27, 0.08, 3, 0.21)] {
                for i in 0..n {
                    let y = -0.40 + i as f32 * 0.105;
                    let desvio = [0.0f32, 0.018, -0.012, 0.012, -0.018, 0.0][i % 6];
                    b.via("moeda", &o, &[[x + desvio, y, z], [x + desvio, y + 0.095, z]], &[[0.0, r, r], [1.0, r, r]], 1.0).tom = 0.20;
                    b.risco(&(-5..=5).map(|k| { let a = k as f32 / 5.0 * 1.45; [x + desvio + r * a.sin(), y, z + r * a.cos()] }).collect::<Vec<_>>(), -1, 20);
                }
                let y = -0.40 + n as f32 * 0.105;
                b.risco(&(0..=16).map(|k| { let (s, q) = (k as f32 / 16.0 * TAU).sin_cos(); [x + s * r * 0.55, y, z + q * r * 0.55] }).collect::<Vec<_>>(), -1, 28);
            }
            f([32.0, 0.0, 0.0], &["moeda"])
        }
        "saco_moedas" => {
            let (p, o, k) = (b.cor(c, "couro", false)?, b.cor(d, "ouro", true)?, b.cor("", "vermelho", false)?);
            b.figura("saco", &p, &[macia(&[[-0.11, 0.20], [-0.26, 0.06], [-0.42, -0.20], [-0.36, -0.42], [0.0, -0.49], [0.36, -0.42], [0.42, -0.20], [0.26, 0.06], [0.11, 0.20]])], 0.0, Vulto::Fofo(0.85)).tom = 0.03;
            b.figura("boca", &p, &[vec![[-0.10, 0.18], [-0.24, 0.40], [-0.13, 0.36], [-0.05, 0.46], [0.04, 0.37], [0.13, 0.45], [0.23, 0.38], [0.10, 0.18]]], 0.04, Vulto::Fofo(0.8)).tom = 0.08;
            b.via("laco", &k, &[[-0.13, 0.19, 0.08], [0.0, 0.17, 0.14], [0.13, 0.19, 0.08]], &[[0.0, 0.042, 0.04], [1.0, 0.042, 0.04]], 1.0).tampa = [1.0, 1.0];
            b.via("laco_ponta", &k, &[[0.09, 0.17, 0.13], [0.20, 0.04, 0.17]], &[[0.0, 0.03, 0.03], [1.0, 0.03, 0.03]], 0.7);
            b.figura("moeda", &o, &[roda(0.0, -0.18, 0.17, 0.17)], 0.42, Vulto::Chapa(0.03, 0.05)).tom = 0.08;
            b.risco(&[[0.0, -0.09, 0.6], [0.0, -0.27, 0.6]], -2, 20);
            b.risco(&[[0.05, -0.12, 0.6], [-0.05, -0.12, 0.6]], -2, 40);
            for (x, t) in [(-0.17f32, -1), (0.19, -1)] {
                b.risco(&[[x * 0.7, 0.12, 0.6], [x * 1.4, -0.04, 0.6]], t, 24);
            }
            f([0.0; 3], &["saco", "boca", "moeda", "laco"])
        }
        "bau" => {
            let (w, m, v) = (b.cor(c, "madeira", false)?, b.cor(d, "ouro", true)?, b.cor("", "preto", false)?);
            // Caixa e tampa em meia cana, na largura; as cintas por cima.
            let caixa = |b: &mut Bancada, n: &str, r: &str, x0: f32, x1: f32, f: f32, tom: f32| {
                let (y0, y1, z) = (-0.40 - f, 0.06, 0.25 + f);
                b.facetas(n, r, &[
                    (vec![[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]], tom),
                    (vec![[x0, y0, -z], [x0, y0, z], [x0, y1, z], [x0, y1, -z]], tom - 0.14),
                    (vec![[x1, y0, -z], [x1, y0, z], [x1, y1, z], [x1, y1, -z]], tom - 0.14),
                ], 0.35);
                let arco: Vec<P2> = (0..=8).map(|i| { let (s, k) = (i as f32 / 8.0 * TAU * 0.5).sin_cos(); [k * z, 0.08 + s * (0.25 + f)] }).collect();
                let mut l: Vec<(Vec<P3>, f32)> = arco.windows(2).map(|w| (vec![[x0, w[0][1], w[0][0]], [x1, w[0][1], w[0][0]], [x1, w[1][1], w[1][0]], [x0, w[1][1], w[1][0]]], tom)).collect();
                for x in [x0, x1] {
                    for w in arco.windows(2) {
                        l.push((vec![[x, 0.08, 0.0], [x, w[0][1], w[0][0]], [x, w[1][1], w[1][0]]], tom - 0.14));
                    }
                }
                b.facetas(n, r, &l, 0.1);
            };
            caixa(b, "madeira", &w, -0.42, 0.42, 0.0, 0.04);
            for (x0, x1) in [(-0.45f32, -0.35f32), (0.35, 0.45)] {
                caixa(b, "cinta", &m, x0, x1, 0.025, 0.04);
            }
            b.caixa("fresta", &m, [0.0, 0.06, 0.262], [0.36, 0.030, 0.02]).tom = -0.04;
            b.caixa("fecho", &m, [0.0, 0.02, 0.30], [0.085, 0.105, 0.03]).tom = 0.14;
            b.caixa("fechadura", &v, [0.0, 0.0, 0.335], [0.028, 0.045, 0.02]);
            for y in [-0.13f32, -0.27] {
                b.risco(&[[-0.34, y, 0.3], [0.34, y, 0.3]], -1, 28);
            }
            f([20.0, 0.0, 0.0], &["madeira", "cinta", "fecho"])
        }
        "gema" => {
            let g = b.cor(c, "roxo", false)?;
            lapidada(b, "gema", &g, [0.0, 0.10, 0.0], 0.49);
            b.brilho([-0.20, 0.28, 0.4], [0.05, 0.03], -20.0);
            f([24.0, 0.0, 0.0], &["gema"])
        }
        "cristal" => {
            let (g, p) = (b.cor(c, "ciano", false)?, b.cor(d, "cinza_escuro", false)?);
            prisma(b, "ponta", &g, [-0.12, -0.40], [-0.42, 0.10], 0.12, -0.02);
            prisma(b, "ponta", &g, [0.12, -0.40], [0.42, 0.18], 0.13, 0.0);
            prisma(b, "ponta", &g, [0.0, -0.42], [0.02, 0.50], 0.18, 0.08);
            rocha(b, "base", &p, [0.0, -0.42, 0.06], [0.36, 0.12, 0.22], 5, 0.2);
            b.brilho([-0.07, 0.22, 0.4], [0.025, 0.06], 0.0);
            f([0.0; 3], &["ponta", "base"])
        }
        "perola" => {
            let (s, p) = (b.cor(d, "#c98fb0", false)?, b.cor(c, "branco", false)?);
            let leque: Vec<P2> = (0..=16).map(|i| { let a = (i as f32 / 16.0 - 0.5) * 2.5; let r = 0.50 + 0.022 * (i as f32 * TAU / 2.0).cos(); [a.sin() * r, -0.20 + a.cos() * r * 1.18] }).chain([[0.0, -0.26]]).collect();
            b.figura("concha", &s, &[leque], -0.06, Vulto::Chapa(0.08, 0.12)).tom = 0.05;
            for i in -3..=3 {
                let a = i as f32 * 0.32;
                b.risco(&[[a.sin() * 0.14, -0.10 + a.cos() * 0.14, 0.2], [a.sin() * 0.44, -0.18 + a.cos() * 0.52, 0.2]], if i % 2 == 0 { -1 } else { 1 }, 20);
            }
            b.figura("concha_baixo", &s, &[macia(&[[-0.46, -0.14], [0.0, -0.24], [0.46, -0.14], [0.36, -0.36], [0.0, -0.46], [-0.36, -0.36]])], 0.10, Vulto::Fofo(0.7)).tom = -0.05;
            b.bola("perola", &p, [0.0, -0.10, 0.22], [0.17, 0.17, 0.17]).tom = 0.08;
            b.brilho([-0.06, -0.03, 0.40], [0.04, 0.04], 0.0);
            f([0.0; 3], &["concha", "perola"])
        }
        "lingote" => {
            let o = b.cor(c, "ouro", true)?;
            let p = |x: f32, y: f32, z: f32| -> P3 { let k = if y > 0.0 { 0.74 } else { 1.0 }; [x * (0.46 - 0.23 * (1.0 - k)), y * 0.13, z * 0.24 * k] };
            // Quatro lados em rampa e a mesa por cima, cada face com o seu tom.
            b.facetas("barra", &o, &[
                (vec![p(-1.0, 1.0, -1.0), p(1.0, 1.0, -1.0), p(1.0, 1.0, 1.0), p(-1.0, 1.0, 1.0)], 0.08),
                (vec![p(-1.0, -1.0, 1.0), p(1.0, -1.0, 1.0), p(1.0, 1.0, 1.0), p(-1.0, 1.0, 1.0)], -0.12),
                (vec![p(1.0, -1.0, -1.0), p(1.0, -1.0, 1.0), p(1.0, 1.0, 1.0), p(1.0, 1.0, -1.0)], -0.36),
                (vec![p(-1.0, -1.0, -1.0), p(-1.0, -1.0, 1.0), p(-1.0, 1.0, 1.0), p(-1.0, 1.0, -1.0)], -0.02),
            ], 1.0);
            let q = |x: f32, z: f32| [x, 0.13, z];
            b.risco(&[q(-0.24, -0.09), q(0.24, -0.09), q(0.24, 0.09), q(-0.24, 0.09), q(-0.24, -0.09)], -1, 24);
            b.brilho([-0.30, 0.13, 0.13], [0.03, 0.03], 0.0);
            f([38.0, 32.0, 0.0], &["barra"])
        }
        "minerio" => {
            let (o, p) = (b.cor(c, "ouro", true)?, b.cor(d, "cinza", false)?);
            rocha(b, "pedra", &p, [0.0, 0.0, 0.0], [0.50, 0.44, 0.40], 3, 0.15);
            for (i, (x, y, r)) in [(-0.17f32, 0.13f32, 0.13f32), (0.15, 0.17, 0.10), (0.05, -0.10, 0.145), (-0.24, -0.15, 0.085), (0.30, -0.09, 0.08)].into_iter().enumerate() {
                rocha(b, "veio", &o, [x, y, 0.33], [r, r * 0.86, 0.10], 11 + i as u32, 0.4);
            }
            b.brilho([0.02, -0.05, 0.6], [0.025, 0.025], 0.0);
            f([0.0; 3], &["pedra", "veio"])
        }
        "pedra" | "carvao" => {
            let p = b.cor(c, if nome == "pedra" { "cinza" } else { "preto" }, false)?;
            rocha(b, "pedra", &p, [-0.06, 0.02, 0.0], [0.44, 0.44, 0.40], 3, 0.15);
            rocha(b, "lasca", &p, [0.32, -0.28, 0.25], [0.19, 0.17, 0.17], 8, 0.15);
            f([0.0; 3], &["pedra", "lasca"])
        }
        // ---------------------------------------------------------------- material
        "madeira" => {
            let (w, e) = (b.cor(c, "madeira", false)?, b.cor(d, "bege", false)?);
            for (x, y) in [(-0.19f32, -0.18f32), (0.19, -0.18), (0.0, 0.14)] {
                b.via("tora", &w, &[[x, y, -0.42], [x, y, 0.42]], &[[0.0, 0.18, 0.18], [1.0, 0.18, 0.18]], 2.0).tom = -0.02;
                b.figura("corte", &e, &[roda(0.0, 0.0, 0.145, 0.145)], 0.0, Vulto::Chapa(0.01, 0.02)).tom = 0.06;
                b.vira([0.0; 3], [x, y, 0.43]);
                b.risco(&(0..=12).map(|k| { let (s, q) = (k as f32 / 12.0 * TAU).sin_cos(); [x + s * 0.075, y + q * 0.075, 0.45] }).collect::<Vec<_>>(), -1, 24);
            }
            for (x, y, a) in [(0.19f32, -0.18f32, 0.6f32), (0.0, 0.14, 0.4), (0.0, 0.14, 1.0), (0.19, -0.18, 1.1)] {
                b.risco(&[[x + a.cos() * 0.185, y + a.sin() * 0.185, 0.26], [x + a.cos() * 0.185, y + a.sin() * 0.185, -0.20]], -1, 28);
            }
            f([14.0, -42.0, 0.0], &["tora", "corte"])
        }
        "osso" => {
            let o = b.cor(c, "osso", false)?;
            b.via("osso", &o, &[[0.0, -0.40, 0.0], [0.0, 0.40, 0.0]], &[[0.0, 0.085, 0.085], [0.5, 0.062, 0.062], [1.0, 0.085, 0.085]], 1.0).tom = 0.03;
            for (x, y) in [(-0.10f32, 0.45f32), (0.10, 0.45), (-0.10, -0.45), (0.10, -0.45)] {
                b.bola("no", &o, [x, y, 0.0], [0.125, 0.115, 0.115]).tom = 0.03;
            }
            f(deitada, &["osso", "no"])
        }
        "caveira" => {
            let (o, v) = (b.cor(c, "osso", false)?, b.cor(d, "preto", false)?);
            caveira(b, &o, &v, [0.0, 0.0], 0.47, 0.0, false);
            f([0.0; 3], &["cranio", "olho"])
        }
        "pena" => {
            let (p, e) = (b.cor(c, "branco", false)?, b.cor(d, "bege", false)?);
            b.via("haste", &e, &[[-0.02, -0.56, 0.0], [0.0, -0.22, 0.0], [0.03, 0.10, 0.14]], &[[0.0, 0.016, 0.016], [1.0, 0.012, 0.012]], 0.5).fino = true;
            b.figura("pluma", &p, &[faixa(&[([0.0, -0.30], 0.03), ([0.0, -0.10], 0.125), ([0.02, 0.16], 0.135), ([0.08, 0.40], 0.085), ([0.15, 0.54], 0.004)])], 0.0, Vulto::Quilha(0.65)).tom = 0.05;
            for (y, s) in [(-0.14f32, -1.0f32), (0.06, 1.0), (0.22, -1.0), (0.34, 1.0)] {
                b.risco(&[[0.02, y, 0.3], [s * 0.13, y + 0.09, 0.3]], -1, 24);
            }
            f([0.0, 0.0, -38.0], &["pluma", "haste"])
        }
        "couro" => {
            let (k, e) = (b.cor(c, "couro", false)?, b.cor(d, "bege", false)?);
            let l = [[-0.10, 0.46], [0.10, 0.46], [0.16, 0.32], [0.38, 0.42], [0.46, 0.26], [0.27, 0.12], [0.28, -0.12], [0.45, -0.32], [0.35, -0.46], [0.14, -0.33], [0.0, -0.49], [-0.14, -0.33], [-0.35, -0.46], [-0.45, -0.32], [-0.28, -0.12], [-0.27, 0.12], [-0.46, 0.26], [-0.38, 0.42], [-0.16, 0.32]];
            b.figura("pele", &k, &[macia(&l)], 0.0, Vulto::Chapa(0.07, 0.12)).tom = 0.03;
            b.figura("avesso", &e, &[macia(&escala(&l, 0.42, 0.50, [0.0, 0.0]))], 0.075, Vulto::Chapa(0.01, 0.03)).tom = 0.0;
            f([0.0; 3], &["pele", "avesso"])
        }
        "tecido" => {
            let (r, e) = (b.cor(c, "azul", false)?, b.cor(d, "bege", false)?);
            b.figura("ponta", &r, &[vec![[-0.36, 0.08], [0.44, 0.08], [0.48, -0.44], [0.30, -0.38], [0.10, -0.45], [-0.10, -0.38], [-0.30, -0.45]]], 0.12, Vulto::Chapa(0.03, 0.04)).tom = 0.05;
            for x in [-0.10f32, 0.14, 0.34] {
                b.risco(&[[x, -0.02, 0.3], [x + 0.02, -0.34, 0.3]], -1, 24);
            }
            b.via("rolo", &r, &[[-0.46, 0.20, 0.0], [0.46, 0.20, 0.0]], &[[0.0, 0.22, 0.22], [1.0, 0.22, 0.22]], 2.0);
            b.risco(&[[-0.40, 0.10, 0.3], [0.42, 0.10, 0.3]], -1, 24);
            b.via("miolo", &e, &[[-0.50, 0.20, 0.0], [0.50, 0.20, 0.0]], &[[0.0, 0.075, 0.075], [1.0, 0.075, 0.075]], 1.0);
            f([0.0, 24.0, 0.0], &["rolo", "ponta"])
        }
        "corda" => {
            let (k, e) = (b.cor(c, "bege", false)?, b.cor(d, "couro", false)?);
            // Três voltas frouxas, uma por cima da outra, presas por uma tira.
            for (i, (x, y, rx, ry)) in [(0.02f32, 0.05f32, 0.41f32, 0.40f32), (-0.03, -0.02, 0.36, 0.36), (0.03, -0.03, 0.29, 0.28)].into_iter().enumerate() {
                let z = 0.09 * i as f32;
                b.aro("volta", &k, [x, y, z], [rx, ry], 0.047, 1.2).tom = 0.03;
                for j in 0..12 {
                    let a = (j as f32 + 0.3 * i as f32) / 12.0 * TAU;
                    let p = |d: f32, a: f32| [x + (rx + d) * a.cos(), y + (ry + d) * a.sin(), z + 0.06];
                    b.risco(&[p(-0.04, a), p(0.04, a + 0.14)], -1, 24);
                }
            }
            b.via("no", &e, &[[-0.01, -0.50, 0.20], [0.01, -0.22, 0.26]], &[[0.0, 0.085, 0.06], [1.0, 0.085, 0.06]], 1.5).tampa = [0.6, 0.6];
            b.via("ponta", &k, &[[0.28, 0.30, 0.22], [0.42, 0.42, 0.22], [0.47, 0.54, 0.20]], &[[0.0, 0.047, 0.047], [1.0, 0.043, 0.043]], 1.1).tampa = [1.0, 1.0];
            Feitio { olhar: [0.0; 3], chave: vec!["volta".into(), "no".into()], furo: true }
        }
        // ---------------------------------------------------------------- saber
        "livro" => {
            let (r, o, p) = (b.cor(c, "vermelho", false)?, b.cor(d, "ouro", true)?, b.cor("", "creme", false)?);
            let q = b.caixa("folhas", &p, [0.035, 0.0, 0.0], [0.335, 0.45, 0.10]);
            (q.quina, q.tom) = (9.0, 0.22);
            b.caixa("capa", &r, [0.0, 0.0, 0.125], [0.38, 0.48, 0.035]).quina = 9.0;
            b.caixa("contracapa", &r, [0.0, 0.0, -0.125], [0.38, 0.48, 0.035]).quina = 9.0;
            b.caixa("lombada", &r, [-0.37, 0.0, 0.0], [0.05, 0.48, 0.16]).tom = -0.05;
            b.figura("emblema", &o, &[estrela([0.03, 0.03], 4, 0.21, 0.42)], 0.17, Vulto::Chapa(0.02, 0.03)).tom = 0.10;
            for (x, y) in [(0.31f32, 0.41f32), (0.31, -0.41)] {
                b.caixa("canto", &o, [x, y, 0.15], [0.075, 0.075, 0.025]).tom = 0.08;
            }
            for y in [-0.26f32, 0.26] {
                b.caixa("nervo", &o, [-0.375, y, 0.0], [0.055, 0.035, 0.17]).tom = 0.05;
            }
            f([16.0, -34.0, 0.0], &["capa", "folhas", "emblema"])
        }
        "pergaminho" => {
            let (p, k) = (b.cor(c, "bege", false)?, b.cor(d, "vermelho", false)?);
            b.figura("folha", &p, &[vec![[-0.33, 0.34], [0.33, 0.34], [0.315, 0.10], [0.335, -0.12], [0.32, -0.34], [-0.32, -0.34], [-0.335, -0.12], [-0.315, 0.10]]], 0.0, Vulto::Chapa(0.03, 0.05)).tom = 0.10;
            for y in [0.38f32, -0.38] {
                b.via("rolo", &p, &[[-0.44, y, 0.02], [0.44, y, 0.02]], &[[0.0, 0.095, 0.095], [1.0, 0.095, 0.095]], 1.6).tom = -0.02;
                for s in [1.0f32, -1.0] {
                    b.risco(&[[s * 0.38, y + 0.07, 0.2], [s * 0.38, y - 0.07, 0.2]], -1, 20);
                }
            }
            for (y, x1) in [(0.20f32, 0.24f32), (0.09, 0.18), (-0.02, 0.24), (-0.13, 0.04)] {
                b.risco(&[[-0.24, y, 0.2], [x1, y, 0.2]], -3, 24);
            }
            b.bola("lacre", &k, [0.19, -0.20, 0.07], [0.095, 0.095, 0.05]).tom = 0.08;
            f([0.0; 3], &["folha", "rolo", "lacre"])
        }
        "mapa" => {
            let (p, k, a, g) = (b.cor(c, "bege", false)?, b.cor(d, "vermelho", false)?, b.cor("", "azul_claro", false)?, b.cor("", "verde", false)?);
            // Três dobras: os painéis alternam de tom.
            for (i, (x0, x1, t)) in [(-0.48f32, -0.16f32, 0.12f32), (-0.16, 0.16, -0.06), (0.16, 0.48, 0.08)].into_iter().enumerate() {
                let y = |x: f32| if ((x + 0.48) / 0.32).round() as i32 % 2 == 0 { 0.0 } else { -0.06 };
                b.facetas("folha", &p, &[(vec![[x0, 0.40 + y(x0), 0.0], [x1, 0.40 + y(x1), 0.0], [x1, -0.36 + y(x1), 0.0], [x0, -0.36 + y(x0), 0.0]], t + 0.02 * i as f32)], 1.0);
            }
            b.figura("mar", &a, &[macia(&[[-0.46, 0.33], [-0.22, 0.30], [-0.20, 0.16], [-0.34, 0.08], [-0.46, 0.12]])], 0.02, Vulto::Chapa(0.01, 0.01));
            b.figura("mata", &g, &[macia(&[[0.22, -0.10], [0.42, -0.06], [0.42, -0.28], [0.24, -0.30]])], 0.02, Vulto::Chapa(0.01, 0.01));
            for (x, y) in [(-0.34f32, -0.20f32), (-0.24, -0.13), (-0.13, -0.14), (-0.04, -0.06), (0.03, 0.04), (0.12, 0.10)] {
                b.risco(&[[x, y, 0.2], [x + 0.03, y + 0.01, 0.2]], -3, 20);
            }
            let x = |b: &mut Bancada, s: f32| b.figura("alvo", &k, &[faixa(&[([0.28 - s * 0.10, 0.10], 0.030), ([0.28 + s * 0.10, 0.30], 0.030)])], 0.05, Vulto::Chapa(0.01, 0.02)).tom = 0.08;
            x(b, 1.0);
            x(b, -1.0);
            f([0.0, 0.0, 6.0], &["folha", "alvo", "mar"])
        }
        "carta" => {
            let (p, k) = (b.cor(c, "creme", false)?, b.cor(d, "vermelho", false)?);
            b.figura("envelope", &p, &[placa([0.0, 0.0], 0.47, 0.32, 0.02)], 0.0, Vulto::Chapa(0.03, 0.04)).tom = 0.05;
            b.figura("aba", &p, &[vec![[-0.46, 0.31], [0.46, 0.31], [0.0, -0.06]]], 0.04, Vulto::Chapa(0.02, 0.04)).tom = 0.14;
            b.risco(&[[-0.45, 0.28, 0.2], [0.0, -0.08, 0.2], [0.45, 0.28, 0.2]], -2, 20);
            for s in [1.0f32, -1.0] {
                b.risco(&[[s * 0.44, -0.29, 0.2], [s * 0.14, -0.03, 0.2]], -1, 24);
            }
            b.bola("lacre", &k, [0.0, -0.04, 0.10], [0.115, 0.115, 0.05]).tom = 0.08;
            b.risco(&[[0.0, 0.0, 0.3], [0.0, -0.08, 0.3]], 1, 32);
            f([0.0; 3], &["envelope", "aba", "lacre"])
        }
        "runa" => {
            let (g, p) = (b.cor(c, "azul_claro", false)?, b.cor(d, "cinza_escuro", false)?);
            b.figura("pedra", &p, &[macia(&[[-0.28, 0.42], [0.04, 0.50], [0.30, 0.38], [0.36, 0.0], [0.32, -0.40], [0.0, -0.49], [-0.32, -0.40], [-0.37, 0.02]])], 0.0, Vulto::Chapa(0.12, 0.14)).tom = 0.05;
            for l in [vec![([-0.09, -0.30], 0.032), ([-0.09, 0.30], 0.032)], vec![([-0.09, 0.28], 0.030), ([0.15, 0.12], 0.030)], vec![([0.15, 0.12], 0.030), ([-0.09, -0.02], 0.030)], vec![([-0.05, 0.0], 0.030), ([0.16, -0.28], 0.030)]] {
                b.figura("runa", &g, &[faixa(&l)], 0.13, Vulto::Chapa(0.01, 0.02)).tom = 0.18;
            }
            b.risco(&[[0.24, 0.32, 0.3], [0.20, 0.20, 0.3], [0.26, 0.12, 0.3]], -1, 28);
            f([0.0; 3], &["pedra", "runa"])
        }
        // ---------------------------------------------------------------- ferramenta
        "bomba" => {
            let (p, k, o) = (b.cor(c, "preto", false)?, b.cor("", "bege", false)?, b.cor(d, "laranja", false)?);
            let y = b.cor("", "amarelo", false)?;
            b.bola("corpo", &p, [-0.06, -0.11, 0.0], [0.39, 0.39, 0.39]).tom = 0.10;
            b.via("bocal", &p, &[[0.13, 0.17, 0.05], [0.21, 0.29, 0.05]], &[[0.0, 0.115, 0.115], [1.0, 0.115, 0.115]], 1.4).tom = 0.18;
            b.via("pavio", &k, &[[0.20, 0.28, 0.05], [0.28, 0.40, 0.05], [0.37, 0.36, 0.05]], &[[0.0, 0.042, 0.042], [1.0, 0.040, 0.040]], 1.25);
            b.figura("faisca", &o, &[estrela([0.40, 0.38], 4, 0.14, 0.42)], 0.10, Vulto::Chapa(0.02, 0.03)).tom = 0.12;
            b.figura("faisca_miolo", &y, &[estrela([0.40, 0.38], 4, 0.07, 0.60)], 0.13, Vulto::Chapa(0.02, 0.03)).tom = 0.16;
            b.brilho([-0.20, 0.06, 0.35], [0.05, 0.08], -35.0);
            f([0.0; 3], &["corpo", "pavio", "faisca"])
        }
        "lanterna" => {
            let (m, v, y) = (b.cor(c, "ferro", true)?, b.cor(d, "#ffd98a", false)?, b.cor("", "amarelo", false)?);
            b.aro("alca", &m, [0.0, 0.38, 0.0], [0.13, 0.115], 0.028, 0.6);
            b.torno("teto", &m, &[[0.14, 0.27], [0.18, 0.28], [0.29, 0.11], [0.33, 0.07]]).tom = 0.04;
            b.torno("vidro", &v, &[[-0.32, 0.20], [-0.09, 0.235], [0.16, 0.20]]).tom = 0.12;
            b.figura("chama", &y, &[macia(&[[0.01, 0.10], [0.085, -0.06], [0.05, -0.20], [-0.05, -0.20], [-0.085, -0.06]])], 0.24, Vulto::Chapa(0.02, 0.04)).tom = 0.18;
            b.torno("base", &m, &[[-0.48, 0.28], [-0.42, 0.285], [-0.32, 0.23]]).tom = 0.04;
            for a in [-0.95f32, 0.95] {
                b.via("haste", &m, &[[a.sin() * 0.25, -0.34, a.cos() * 0.25], [a.sin() * 0.27, -0.09, a.cos() * 0.27], [a.sin() * 0.25, 0.17, a.cos() * 0.25]], &[[0.0, 0.026, 0.026], [1.0, 0.026, 0.026]], 0.55).tom = 0.05;
            }
            f([8.0, 0.0, 0.0], &["teto", "vidro", "base", "chama"])
        }
        "vela" => {
            let (e, o) = (b.cor(c, "creme", false)?, b.cor(d, "bronze", true)?);
            b.torno("prato", &o, &[[-0.48, 0.24], [-0.45, 0.36], [-0.39, 0.38]]).tom = 0.05;
            b.aro("alca", &o, [0.40, -0.38, 0.0], [0.085, 0.085], 0.030, 0.8);
            b.torno("cera", &e, &[[-0.44, 0.165], [0.10, 0.155]]).tom = 0.05;
            for (x, y, z) in [(-0.09f32, -0.06f32, 0.13f32), (0.08, -0.16, 0.13), (0.14, 0.0, 0.06)] {
                b.via("pingo", &e, &[[x, 0.08, z], [x, y, z + 0.02]], &[[0.0, 0.05, 0.05], [1.0, 0.045, 0.045]], 0.7).tampa = [1.0, 1.0];
            }
            chama(b, [0.0, 0.20], 0.30, 0.0, "")?;
            f([10.0, 0.0, 0.0], &["cera", "chama", "prato"])
        }
        "pa" => {
            let (m, w) = (b.cor(c, "ferro", true)?, b.cor(d, "madeira", false)?);
            b.via("cabo", &w, &[[0.0, -0.08, 0.0], [0.0, 0.50, 0.0]], &[[0.0, 0.040, 0.040], [1.0, 0.036, 0.036]], 0.95);
            b.via("pega", &w, &[[-0.12, 0.54, 0.0], [0.12, 0.54, 0.0]], &[[0.0, 0.045, 0.045], [1.0, 0.045, 0.045]], 1.0).tampa = [1.0, 1.0];
            b.figura("lamina", &m, &[macia(&[[-0.17, -0.10], [0.0, -0.08], [0.17, -0.10], [0.19, -0.34], [0.09, -0.54], [0.0, -0.61], [-0.09, -0.54], [-0.19, -0.34]])], 0.0, Vulto::Quilha(0.4)).tom = 0.05;
            b.via("gola", &m, &[[0.0, -0.22, 0.03], [0.0, 0.04, 0.0]], &[[0.0, 0.035, 0.05], [1.0, 0.055, 0.055]], 1.1);
            f(deitada, &["lamina", "cabo", "pega"])
        }
        "ampulheta" => {
            let (w, a, v) = (b.cor(d, "madeira", false)?, b.cor(c, "amarelo", false)?, b.cor("", "#cfe2ee", false)?);
            b.torno("vidro", &v, &[[-0.38, 0.22], [-0.28, 0.25], [-0.10, 0.13], [0.0, 0.045], [0.10, 0.13], [0.28, 0.25], [0.38, 0.22]]).tom = -0.05;
            // A areia fica na frente do vidro: monte embaixo, funil em cima e o fio no meio.
            b.figura("areia", &a, &[macia(&[[-0.20, -0.39], [0.20, -0.39], [0.19, -0.27], [0.06, -0.17], [-0.06, -0.17], [-0.19, -0.27]])], 0.27, Vulto::Fofo(0.4)).tom = 0.05;
            b.figura("areia_cima", &a, &[vec![[-0.20, 0.23], [0.20, 0.23], [0.11, 0.11], [0.02, 0.03], [-0.02, 0.03], [-0.11, 0.11]]], 0.27, Vulto::Fofo(0.4)).tom = 0.05;
            b.via("fio", &a, &[[0.0, 0.05, 0.27], [0.0, -0.18, 0.27]], &[[0.0, 0.014, 0.014], [1.0, 0.014, 0.014]], 0.5).fino = true;
            for y in [-0.48f32, 0.38] {
                b.torno("tampo", &w, &[[y, 0.34], [y + 0.10, 0.34]]).tom = 0.10;
            }
            for s in [1.0f32, -1.0] {
                b.via("coluna", &w, &[[s * 0.29, -0.40, 0.0], [s * 0.29, 0.40, 0.0]], &[[0.0, 0.034, 0.034], [1.0, 0.034, 0.034]], 0.9).tom = 0.05;
            }
            b.brilho([-0.15, 0.31, 0.24], [0.02, 0.05], 0.0);
            f([6.0, 0.0, 0.0], &["vidro", "areia", "tampo", "coluna"])
        }
        // ---------------------------------------------------------------- símbolo
        "coracao" => {
            let r = b.cor(c, "vermelho", false)?;
            b.figura("coracao", &r, &[coracao([0.0, 0.0], 0.48)], 0.0, Vulto::Fofo(0.9)).tom = 0.08;
            b.brilho([-0.23, 0.22, 0.4], [0.05, 0.085], -40.0);
            f([0.0; 3], &["coracao"])
        }
        "estrela" => {
            let r = b.cor(c, "amarelo", false)?;
            b.figura("estrela", &r, &[estrela([0.0, -0.03], 5, 0.52, 0.50)], 0.0, Vulto::Vinco(0.7)).tom = 0.08;
            b.brilho([-0.09, 0.12, 0.4], [0.035, 0.035], 0.0);
            f([0.0; 3], &["estrela"])
        }
        "raio" => {
            let r = b.cor(c, "amarelo", false)?;
            b.figura("raio", &r, &[vec![[0.12, 0.50], [-0.30, -0.06], [-0.04, -0.06], [-0.16, -0.50], [0.30, 0.10], [0.03, 0.10], [0.26, 0.50]]], 0.0, Vulto::Chapa(0.10, 0.08)).tom = 0.10;
            f([0.0; 3], &["raio"])
        }
        "fogo" => {
            chama(b, [0.0, -0.33], 0.82, 0.0, c)?;
            f([0.0; 3], &["chama", "miolo", "brasa"])
        }
        "gota" => {
            let r = b.cor(c, "azul_claro", false)?;
            b.figura("gota", &r, &[macia(&[[0.0, 0.50], [0.13, 0.22], [0.30, -0.06], [0.33, -0.24], [0.20, -0.43], [0.0, -0.49], [-0.20, -0.43], [-0.33, -0.24], [-0.30, -0.06], [-0.13, 0.22]])], 0.0, Vulto::Fofo(0.95)).tom = 0.04;
            b.brilho([-0.15, -0.14, 0.4], [0.04, 0.085], -16.0);
            f([0.0; 3], &["gota"])
        }
        "gelo" => {
            let r = b.cor(c, "azul_claro", false)?;
            for i in 0..6 {
                let (s, k) = (i as f32 / 6.0 * TAU).sin_cos();
                let p = |x: f32, y: f32| -> P2 { [x * k + y * s, -x * s + y * k] };
                b.figura("braco", &r, &[faixa(&[(p(0.0, 0.0), 0.050), (p(0.0, 0.49), 0.042)])], 0.0, Vulto::Vinco(1.0)).tom = 0.10;
                for q in [1.0f32, -1.0] {
                    b.figura("ramo", &r, &[faixa(&[(p(0.0, 0.26), 0.036), (p(q * 0.145, 0.41), 0.030)])], 0.0, Vulto::Vinco(1.0)).tom = 0.10;
                }
            }
            b.figura("miolo", &r, &[estrela([0.0, 0.0], 6, 0.13, 0.8)], 0.03, Vulto::Vinco(1.0)).tom = 0.20;
            f([0.0; 3], &["braco", "ramo", "miolo"])
        }
        "folha" => {
            let g = b.cor(c, "verde", false)?;
            b.figura("folha", &g, &[faixa(&[([0.0, -0.32], 0.02), ([0.0, -0.10], 0.23), ([0.0, 0.14], 0.20), ([0.0, 0.50], 0.004)])], 0.0, Vulto::Quilha(0.55)).tom = 0.04;
            b.via("talo", &g, &[[0.0, -0.28, 0.0], [0.03, -0.50, 0.0]], &[[0.0, 0.03, 0.03], [1.0, 0.026, 0.026]], 0.8);
            b.risco(&[[0.0, -0.26, 0.4], [0.0, 0.34, 0.4]], 1, 16);
            for (y, s) in [(-0.14f32, 1.0f32), (-0.14, -1.0), (0.04, 1.0), (0.04, -1.0), (0.20, 1.0), (0.20, -1.0)] {
                b.risco(&[[s * 0.03, y, 0.4], [s * 0.15, y + 0.10, 0.4]], if s < 0.0 { -1 } else { 1 }, 24);
            }
            f([0.0, 0.0, -34.0], &["folha", "talo"])
        }
        _ => return Err(crate::receitas::desconhecido(nome)),
    })
}
