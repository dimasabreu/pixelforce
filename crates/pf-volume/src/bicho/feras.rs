//! Espécies de quatro patas. As medidas contam em altura da cernelha.

use super::obra::Obra;

/// Feitio das patas: grossura em relação à do lobo, quanto a coxa é mais cheia, meias medidas do pé, a cor
/// da perna e a da ponta (com o trecho de onde ela começa).
struct Patas<'a> {
    g: f32,
    coxa: f32,
    pe: [f32; 3],
    cor: &'a str,
    bota: &'a str,
    corte: f32,
}

fn patas(o: &mut Obra, p: Patas) {
    let g = p.g;
    let q = o.tubo("pata_f", "braco_l antebraco_l mao_l", p.cor, &[[0.0, 0.065 * g, 0.12 * g], [0.35, 0.062 * g, 0.075 * g], [0.7, 0.052 * g, 0.054 * g], [1.0, 0.050 * g, 0.050 * g]]);
    if p.corte < 1.0 {
        q.zona(p.bota, "", 0.5, [p.corte, 1.0]);
    }
    o.tubo("coxa", "coxa_l", p.cor, &[[0.0, 0.085 * p.coxa, 0.17 * p.coxa], [0.5, 0.085 * p.coxa, 0.14 * p.coxa], [1.0, 0.070 * p.coxa.min(g * 1.1), 0.092 * p.coxa.min(g * 1.1)]]);
    let q = o.tubo("pata_t", "canela_l pe_l", p.cor, &[[0.0, 0.066 * g, 0.085 * g], [0.5, 0.050 * g, 0.055 * g], [1.0, 0.050 * g, 0.050 * g]]);
    if p.corte < 1.0 {
        q.zona(p.bota, "", 0.5, [p.corte, 1.0]);
    }
    for (n, osso) in [("dedos_f", "pata_d_l"), ("dedos_t", "pata_t_l")] {
        o.bola(n, osso, p.bota, [0.0, p.pe[1] * 0.92, p.pe[2] * 0.36], p.pe);
    }
}

/// Casco: trocado pelos dedos em quem pisa com a unha.
fn cascos(o: &mut Obra, r: f32, alto: f32) {
    for (n, osso) in [("casco_f", "pata_d_l"), ("casco_t", "pata_t_l")] {
        o.via(n, osso, "casco", &[[0.0, alto, 0.0], [0.0, 0.0, r * 0.35]], &[[0.0, r * 0.80, r * 0.85], [1.0, r, r * 1.12]]).seca().tampa = [0.3, 0.0];
    }
}

pub fn lobo() -> Obra {
    let mut o = Obra::nova("lobo", "quadrupede");
    o.med(&[("corpo", 0.86), ("dorso", 0.70), ("ombro", 0.56), ("quadril", 0.60), ("pe_d", 0.12), ("pe_t", 0.22), ("jarrete", 0.09), ("bitola_d", 0.15), ("bitola_t", 0.14), ("pescoco", 0.30), ("pescoco_ang", 48.0), ("cabeca", 1.45), ("cabeca_ang", -4.0), ("cauda", 0.62), ("cauda_ang", -28.0), ("cauda_curva", -6.0), ("orelha_x", 0.075), ("orelha_y", 0.10), ("orelha_z", -0.01)]);
    o.cores(&[("corpo", "#8a8f9c"), ("dorso", "#464a5e"), ("barriga", "#e6e2d8"), ("nariz", "#34323e"), ("orelha", "#b98a86"), ("olhos", "#f0b030"), ("dentes", "osso"), ("boca", "#a8404a")]);
    o.tubo("tronco", "-garupa tronco peito", "corpo", &[[0.0, 0.135, 0.168], [0.35, 0.135, 0.158], [0.7, 0.155, 0.186], [1.0, 0.17, 0.205]]).pelo("barriga", "baixo", 0.34, [0.0, 1.0], 0.10).pelo("dorso", "cima", 0.36, [0.0, 1.0], 0.12);
    o.bola("peitoral", "peito", "corpo", [0.0, -0.06, 0.13], [0.195, 0.245, 0.25]).pelo("barriga", "baixo", 0.40, [0.0, 1.0], 0.08);
    o.bola("anca", "garupa", "corpo", [0.0, -0.03, -0.15], [0.165, 0.20, 0.21]);
    o.tubo("pescoco", "pescoco1", "corpo", &[[0.0, 0.19, 0.23], [0.5, 0.17, 0.20], [1.0, 0.15, 0.16]]).pelo("barriga", "frente", 0.36, [0.0, 1.0], 0.10).pelo("dorso", "tras", 0.30, [0.0, 1.0], 0.10);
    o.bola("cranio", "cabeca", "corpo", [0.0, 0.03, 0.03], [0.145, 0.125, 0.14]).zona("dorso", "cima", 0.22, [0.0, 1.0]);
    o.bola("bochecha", "cabeca", "barriga", [0.092, -0.040, 0.035], [0.078, 0.080, 0.085]).par();
    o.pontas("tufo_rosto", "cabeca", "barriga", 3, &[[0.13, -0.01, 0.0], [0.12, -0.06, 0.0], [0.09, -0.11, 0.02]], &[[0.0, 0.085, 0.045], [1.0, 0.075, 0.040]], [40.0, 0.0, -105.0]).par();
    o.via("focinho", "cabeca", "corpo", &[[0.0, -0.015, 0.10], [0.0, -0.035, 0.27]], &[[0.0, 0.080, 0.070], [0.5, 0.064, 0.056], [1.0, 0.050, 0.045]]).zona("barriga", "baixo", 0.66, [0.0, 1.0]);
    o.bola("nariz", "cabeca", "nariz", [0.0, -0.008, 0.285], [0.036, 0.030, 0.028]).seca();
    o.via("mandibula", "mandibula", "barriga", &[[0.0, -0.075, 0.05], [0.0, -0.090, 0.225]], &[[0.0, 0.062, 0.036], [1.0, 0.044, 0.030]]);
    o.via("goela", "mandibula", "boca", &[[0.0, -0.055, 0.03], [0.0, -0.062, 0.20]], &[[0.0, 0.052, 0.036], [1.0, 0.032, 0.022]]).seca();
    o.pontas("presas", "cabeca", "dentes", 2, &[[0.036, -0.060, 0.235], [0.040, -0.055, 0.165]], &[[0.0, 0.060, 0.018], [1.0, 0.045, 0.016]], [180.0, 0.0, 0.0]).par();
    o.via("orelha", "orelha_l", "corpo", &[[-0.01, -0.03, 0.0], [0.01, 0.07, -0.01], [0.022, 0.15, -0.02]], &[[0.0, 0.060, 0.036], [0.45, 0.050, 0.028], [1.0, 0.0, 0.0]]).seca().zona("orelha", "frente", 0.30, [0.0, 0.72]);
    o.olho("cabeca", [0.066, 0.045, 0.135], [0.50, 0.10, 0.86], [0.062, 0.048], "fera");
    patas(&mut o, Patas { g: 1.0, coxa: 1.0, pe: [0.062, 0.044, 0.080], cor: "corpo", bota: "barriga", corte: 0.56 });
    o.tubo("cauda", "cauda1 cauda2 cauda3 cauda4", "corpo", &[[0.0, 0.065, 0.065], [0.40, 0.120, 0.120], [0.72, 0.105, 0.105], [1.0, 0.0, 0.0]]).pelo("dorso", "", 0.5, [0.70, 1.0], 0.10);
    o.pontas("crina", "pescoco1", "dorso", 4, &[[0.0, 0.02, -0.12], [0.0, 0.12, -0.08], [0.0, 0.22, -0.02]], &[[0.0, 0.13, 0.055], [1.0, 0.09, 0.05]], [62.0, 0.0, 0.0]);
    o.pontas("tufo_peito", "peito", "barriga", 3, &[[-0.07, -0.10, 0.34], [0.0, -0.14, 0.37], [0.07, -0.10, 0.34]], &[[0.0, 0.10, 0.05], [1.0, 0.10, 0.05]], [-140.0, 0.0, 0.0]);
    o.acoes(&[("idle", "respira"), ("walk", "passo"), ("run", "galope"), ("attack", "mordida"), ("howl", "uiva"), ("sleep", "dorme"), ("hurt", "dor"), ("death", "tomba")]);
    o
}

const FERA: &[(&str, &str)] = &[("idle", "respira"), ("walk", "passo"), ("run", "galope"), ("attack", "mordida"), ("sleep", "dorme"), ("hurt", "dor"), ("death", "tomba")];
const DE_CASCO: &[(&str, &str)] = &[("idle", "respira"), ("walk", "passo"), ("run", "galope"), ("attack", "chifrada"), ("sleep", "dorme"), ("hurt", "dor"), ("death", "tomba")];

/// Focinho com nariz, queixo que abre, miolo da boca e presas. `z0`..`z1`: de onde sai e até onde vai; `r`: meia
/// largura e meia altura na base e na ponta; `cai`: quanto a ponta desce.
struct Focinho<'a> {
    z: [f32; 2],
    r: [[f32; 2]; 2],
    y: f32,
    cai: f32,
    cor: &'a str,
    baixo: &'a str,
    nariz: [f32; 3],
    presas: f32,
}

fn focinho(o: &mut Obra, f: Focinho) {
    let ([z0, z1], [a, b]) = (f.z, f.r);
    let meio = [(a[0] + b[0]) * 0.48, (a[1] + b[1]) * 0.48];
    o.via("focinho", "cabeca", f.cor, &[[0.0, f.y, z0], [0.0, f.y - f.cai, z1]], &[[0.0, a[0], a[1]], [0.5, meio[0], meio[1]], [1.0, b[0], b[1]]]).zona(f.baixo, "baixo", 0.62, [0.0, 1.0]);
    o.bola("nariz", "cabeca", "nariz", [0.0, f.y - f.cai + b[1] * 0.55, z1 + b[1] * 0.35], f.nariz).seca();
    let (y0, y1) = (f.y - a[1] * 0.85, f.y - f.cai - b[1] * 1.0);
    o.via("mandibula", "mandibula", f.baixo, &[[0.0, y0, z0 * 0.5], [0.0, y1, z1 - 0.045]], &[[0.0, a[0] * 0.78, 0.036], [1.0, b[0] * 0.88, 0.030]]);
    o.via("goela", "mandibula", "boca", &[[0.0, y0 + 0.02, z0 * 0.4], [0.0, y1 + 0.028, z1 - 0.07]], &[[0.0, a[0] * 0.65, 0.036], [1.0, b[0] * 0.64, 0.022]]).seca();
    if f.presas > 0.0 {
        let x = b[0] * 0.72;
        o.pontas("presas", "cabeca", "dentes", 2, &[[x, y1 + 0.03, z1 - 0.035], [x * 1.1, y0 + 0.03, z1 - 0.105]], &[[0.0, f.presas, f.presas * 0.30], [1.0, f.presas * 0.75, f.presas * 0.27]], [180.0, 0.0, 0.0]).par();
    }
}

pub fn cachorro() -> Obra {
    let mut o = Obra::nova("cachorro", "quadrupede");
    o.med(&[("corpo", 0.84), ("dorso", 0.70), ("ombro", 0.56), ("quadril", 0.60), ("pe_d", 0.12), ("pe_t", 0.20), ("jarrete", 0.08), ("bitola_d", 0.14), ("bitola_t", 0.13), ("pescoco", 0.26), ("pescoco_ang", 56.0), ("cabeca", 1.7), ("cabeca_ang", -6.0), ("cauda", 0.50), ("cauda_ang", 40.0), ("cauda_curva", 24.0), ("orelha_x", 0.10), ("orelha_y", 0.085), ("peso", 0.25)]);
    o.cores(&[("corpo", "#c98d4e"), ("claro", "#f3e6cf"), ("escuro", "#7c4a2c"), ("nariz", "#33283a"), ("olhos", "#2a2030"), ("coleira", "#c8323c"), ("boca", "#b8505a"), ("dentes", "branco")]);
    o.tubo("tronco", "-garupa tronco peito", "corpo", &[[0.0, 0.130, 0.155], [0.35, 0.125, 0.143], [0.7, 0.140, 0.170], [1.0, 0.150, 0.186]]).pelo("claro", "baixo", 0.32, [0.0, 1.0], 0.08).pelo("escuro", "cima", 0.38, [0.10, 0.80], 0.14);
    o.bola("peitoral", "peito", "corpo", [0.0, -0.05, 0.12], [0.165, 0.205, 0.21]).pelo("claro", "frente", 0.34, [0.0, 0.8], 0.08);
    o.bola("anca", "garupa", "corpo", [0.0, -0.03, -0.14], [0.145, 0.175, 0.18]);
    o.tubo("pescoco", "pescoco1", "corpo", &[[0.0, 0.145, 0.165], [1.0, 0.12, 0.13]]).zona("coleira", "", 0.5, [0.32, 0.66]);
    o.bola("cranio", "cabeca", "corpo", [0.0, 0.03, 0.02], [0.135, 0.125, 0.13]).zona("claro", "frente", 0.12, [0.45, 1.0]);
    focinho(&mut o, Focinho { z: [0.09, 0.20], r: [[0.075, 0.062], [0.056, 0.048]], y: -0.03, cai: 0.012, cor: "claro", baixo: "claro", nariz: [0.036, 0.030, 0.028], presas: 0.0 });
    o.via("orelha", "orelha_l", "escuro", &[[-0.02, 0.0, 0.0], [0.045, -0.015, 0.01], [0.065, -0.13, 0.03]], &[[0.0, 0.045, 0.035], [0.55, 0.065, 0.032], [1.0, 0.030, 0.020]]).seca();
    o.olho("cabeca", [0.066, 0.040, 0.125], [0.42, 0.10, 0.90], [0.052, 0.060], "redondo");
    patas(&mut o, Patas { g: 0.95, coxa: 0.92, pe: [0.060, 0.044, 0.078], cor: "corpo", bota: "claro", corte: 0.60 });
    o.tubo("cauda", "cauda1 cauda2 cauda3 cauda4", "corpo", &[[0.0, 0.066, 0.066], [0.6, 0.070, 0.070], [1.0, 0.036, 0.036]]).zona("claro", "", 0.5, [0.66, 1.0]);
    o.acoes(FERA);
    o
}

pub fn raposa() -> Obra {
    let mut o = Obra::nova("raposa", "quadrupede");
    o.med(&[("corpo", 0.90), ("dorso", 0.66), ("ombro", 0.54), ("quadril", 0.58), ("pe_d", 0.12), ("pe_t", 0.21), ("jarrete", 0.09), ("bitola_d", 0.12), ("bitola_t", 0.12), ("pescoco", 0.24), ("pescoco_ang", 46.0), ("cabeca", 1.75), ("cabeca_ang", -8.0), ("cauda", 0.98), ("cauda_ang", -14.0), ("cauda_curva", -2.0), ("cauda_n", 5.0), ("orelha_x", 0.075), ("orelha_y", 0.095), ("orelha_z", -0.01), ("peso", 0.15), ("ritmo", 1.15)]);
    o.cores(&[("corpo", "#e07a32"), ("claro", "#f8eedd"), ("meia", "#3c2c38"), ("nariz", "#2e2430"), ("olhos", "#f4d04a"), ("boca", "#a8404a"), ("dentes", "branco")]);
    o.tubo("tronco", "-garupa tronco peito", "corpo", &[[0.0, 0.115, 0.145], [0.5, 0.12, 0.145], [1.0, 0.14, 0.165]]).pelo("claro", "baixo", 0.30, [0.0, 1.0], 0.08);
    o.bola("peitoral", "peito", "corpo", [0.0, -0.05, 0.12], [0.155, 0.195, 0.20]).pelo("claro", "frente", 0.36, [0.0, 0.85], 0.08);
    o.bola("anca", "garupa", "corpo", [0.0, -0.03, -0.14], [0.135, 0.17, 0.18]);
    o.tubo("pescoco", "pescoco1", "corpo", &[[0.0, 0.145, 0.175], [1.0, 0.12, 0.13]]).pelo("claro", "frente", 0.36, [0.0, 1.0], 0.08);
    o.bola("cranio", "cabeca", "corpo", [0.0, 0.025, 0.02], [0.135, 0.11, 0.125]);
    o.bola("bochecha", "cabeca", "claro", [0.090, -0.045, 0.03], [0.070, 0.066, 0.080]).par();
    o.pontas("tufo_rosto", "cabeca", "claro", 2, &[[0.12, -0.02, 0.0], [0.10, -0.08, 0.01]], &[[0.0, 0.095, 0.045], [1.0, 0.080, 0.040]], [40.0, 0.0, -110.0]).par();
    focinho(&mut o, Focinho { z: [0.08, 0.26], r: [[0.074, 0.060], [0.028, 0.028]], y: -0.02, cai: 0.030, cor: "corpo", baixo: "claro", nariz: [0.028, 0.024, 0.024], presas: 0.0 });
    o.via("orelha", "orelha_l", "corpo", &[[-0.01, -0.04, 0.0], [0.018, 0.08, -0.01], [0.035, 0.18, -0.02]], &[[0.0, 0.072, 0.040], [0.45, 0.058, 0.030], [1.0, 0.0, 0.0]]).seca().zona("meia", "", 0.5, [0.62, 1.0]).zona("claro", "frente", 0.28, [0.0, 0.60]);
    o.olho("cabeca", [0.062, 0.035, 0.120], [0.48, 0.10, 0.86], [0.060, 0.044], "fera");
    patas(&mut o, Patas { g: 0.85, coxa: 0.90, pe: [0.052, 0.040, 0.070], cor: "corpo", bota: "meia", corte: 0.40 });
    o.tubo("cauda", "cauda1 cauda2 cauda3 cauda4 cauda5", "corpo", &[[0.0, 0.050, 0.050], [0.35, 0.125, 0.125], [0.70, 0.140, 0.140], [1.0, 0.0, 0.0]]).pelo("claro", "", 0.5, [0.72, 1.0], 0.12);
    o.acoes(FERA);
    o
}

pub fn urso() -> Obra {
    let mut o = Obra::nova("urso", "quadrupede");
    o.med(&[("corpo", 0.90), ("dorso", 0.64), ("garupa", -0.02), ("ombro", 0.50), ("quadril", 0.50), ("pe_d", 0.10), ("pe_t", 0.12), ("jarrete", 0.05), ("bitola_d", 0.20), ("bitola_t", 0.20), ("pescoco", 0.28), ("pescoco_ang", 4.0), ("cabeca", 1.55), ("cabeca_ang", -10.0), ("cauda", 0.12), ("cauda_ang", 10.0), ("cauda_n", 1.0), ("orelha_x", 0.110), ("orelha_y", 0.125), ("orelha_z", -0.01), ("passada", 0.95), ("corrida", 1.9), ("ritmo", 0.85), ("peso", 0.95)]);
    o.cores(&[("corpo", "#7d5638"), ("escuro", "#54382c"), ("focinho", "#c49a6c"), ("nariz", "#2c2430"), ("olhos", "#241c28"), ("boca", "#a8404a"), ("dentes", "osso")]);
    o.tubo("tronco", "-garupa tronco peito", "corpo", &[[0.0, 0.235, 0.235], [0.4, 0.255, 0.265], [0.75, 0.255, 0.285], [1.0, 0.235, 0.255]]).pelo("escuro", "baixo", 0.30, [0.0, 1.0], 0.10);
    o.bola("corcova", "peito", "corpo", [0.0, 0.140, 0.000], [0.190, 0.185, 0.220]);
    o.bola("peitoral", "peito", "corpo", [0.0, -0.05, 0.12], [0.245, 0.265, 0.23]);
    o.bola("anca", "garupa", "corpo", [0.0, 0.0, -0.13], [0.245, 0.260, 0.235]);
    o.tubo("pescoco", "pescoco1", "corpo", &[[0.0, 0.225, 0.255], [1.0, 0.170, 0.185]]);
    o.bola("cranio", "cabeca", "corpo", [0.0, 0.03, 0.03], [0.160, 0.140, 0.145]);
    o.bola("bochecha", "cabeca", "corpo", [0.085, -0.05, 0.03], [0.085, 0.085, 0.090]).par();
    focinho(&mut o, Focinho { z: [0.10, 0.23], r: [[0.086, 0.072], [0.062, 0.054]], y: -0.035, cai: 0.015, cor: "focinho", baixo: "focinho", nariz: [0.042, 0.032, 0.030], presas: 0.045 });
    o.bola("orelha", "orelha_l", "corpo", [0.0, 0.01, 0.0], [0.054, 0.054, 0.030]).seca().zona("escuro", "frente", 0.22, [0.0, 1.0]);
    o.olho("cabeca", [0.066, 0.045, 0.138], [0.42, 0.12, 0.90], [0.038, 0.042], "redondo");
    patas(&mut o, Patas { g: 1.80, coxa: 1.52, pe: [0.100, 0.062, 0.122], cor: "corpo", bota: "escuro", corte: 0.48 });
    for (n, osso) in [("garras_f", "pata_d_l"), ("garras_t", "pata_t_l")] {
        o.pontas(n, osso, "dentes", 3, &[[-0.055, 0.03, 0.14], [0.0, 0.03, 0.155], [0.055, 0.03, 0.14]], &[[0.0, 0.055, 0.020], [1.0, 0.055, 0.020]], [-105.0, 0.0, 0.0]);
    }
    o.bola("rabo", "cauda1", "corpo", [0.0, 0.0, -0.05], [0.07, 0.07, 0.08]);
    o.acoes(FERA);
    o.acoes(&[("attack", "patada"), ("attack_2", "mordida"), ("roar", "uiva")]);
    o
}

pub fn javali() -> Obra {
    let mut o = Obra::nova("javali", "quadrupede");
    o.med(&[("corpo", 0.94), ("dorso", 0.66), ("garupa", -0.06), ("ombro", 0.48), ("quadril", 0.48), ("pe_d", 0.13), ("pe_t", 0.20), ("jarrete", 0.07), ("bitola_d", 0.13), ("bitola_t", 0.12), ("pescoco", 0.22), ("pescoco_ang", 4.0), ("cabeca", 1.5), ("cabeca_ang", -20.0), ("cauda", 0.28), ("cauda_ang", -30.0), ("cauda_curva", -12.0), ("orelha_x", 0.085), ("orelha_y", 0.11), ("orelha_z", -0.03), ("corrida", 2.0), ("peso", 0.6)]);
    o.cores(&[("corpo", "#80604c"), ("crina", "#3c2c32"), ("focinho", "#c58a80"), ("casco", "#2e2630"), ("dentes", "osso"), ("olhos", "#f4783c")]);
    o.tubo("tronco", "-garupa tronco peito", "corpo", &[[0.0, 0.165, 0.195], [0.5, 0.19, 0.235], [1.0, 0.20, 0.26]]).pelo("crina", "cima", 0.24, [0.0, 1.0], 0.10);
    o.bola("peitoral", "peito", "corpo", [0.0, -0.02, 0.10], [0.205, 0.265, 0.24]);
    o.bola("anca", "garupa", "corpo", [0.0, 0.0, -0.12], [0.17, 0.205, 0.20]);
    o.tubo("pescoco", "pescoco1", "corpo", &[[0.0, 0.19, 0.24], [1.0, 0.15, 0.17]]).pelo("crina", "cima", 0.24, [0.0, 1.0], 0.10);
    o.bola("cranio", "cabeca", "corpo", [0.0, 0.02, 0.03], [0.13, 0.125, 0.15]);
    o.via("focinho", "cabeca", "corpo", &[[0.0, -0.01, 0.10], [0.0, -0.035, 0.32]], &[[0.0, 0.095, 0.085], [1.0, 0.056, 0.054]]);
    o.bola("disco", "cabeca", "focinho", [0.0, -0.038, 0.335], [0.060, 0.054, 0.024]).seca();
    o.via("mandibula", "mandibula", "corpo", &[[0.0, -0.075, 0.06], [0.0, -0.095, 0.27]], &[[0.0, 0.070, 0.036], [1.0, 0.042, 0.026]]);
    o.via("presa", "cabeca", "dentes", &[[0.045, -0.080, 0.24], [0.096, -0.075, 0.290], [0.116, 0.030, 0.305]], &[[0.0, 0.030, 0.030], [0.5, 0.028, 0.028], [1.0, 0.0, 0.0]]).seca().par();
    o.pontas("crina", "peito", "crina", 5, &[[0.0, 0.18, -0.14], [0.0, 0.22, 0.08], [0.0, 0.20, 0.30]], &[[0.0, 0.13, 0.060], [1.0, 0.18, 0.065]], [34.0, 0.0, 0.0]);
    o.via("orelha", "orelha_l", "crina", &[[0.0, -0.02, 0.0], [0.03, 0.05, -0.01], [0.055, 0.11, -0.03]], &[[0.0, 0.040, 0.026], [0.5, 0.040, 0.022], [1.0, 0.0, 0.0]]).seca();
    o.olho("cabeca", [0.076, 0.040, 0.125], [0.62, 0.12, 0.76], [0.046, 0.036], "fera");
    patas(&mut o, Patas { g: 0.92, coxa: 1.05, pe: [0.050, 0.036, 0.060], cor: "corpo", bota: "crina", corte: 0.45 });
    cascos(&mut o, 0.056, 0.085);
    o.tubo("cauda", "cauda1 cauda2 cauda3 cauda4", "crina", &[[0.0, 0.026, 0.026], [0.7, 0.022, 0.022], [0.85, 0.045, 0.045], [1.0, 0.0, 0.0]]);
    o.acoes(DE_CASCO);
    o
}

pub fn porco() -> Obra {
    let mut o = Obra::nova("porco", "quadrupede");
    o.med(&[("corpo", 0.90), ("dorso", 0.58), ("ombro", 0.40), ("quadril", 0.40), ("pe_d", 0.11), ("pe_t", 0.14), ("jarrete", 0.04), ("bitola_d", 0.14), ("bitola_t", 0.14), ("pescoco", 0.18), ("pescoco_ang", 14.0), ("cabeca", 1.5), ("cabeca_ang", -8.0), ("cauda", 0.34), ("cauda_ang", 30.0), ("cauda_curva", 80.0), ("cauda_n", 5.0), ("orelha_x", 0.10), ("orelha_y", 0.115), ("passada", 0.8), ("corrida", 1.6), ("peso", 0.7)]);
    o.cores(&[("corpo", "#f0a8a4"), ("focinho", "#d87a80"), ("casco", "#8a5a50"), ("olhos", "#2c2030"), ("boca", "#a8404a")]);
    o.tubo("tronco", "-garupa tronco peito", "corpo", &[[0.0, 0.21, 0.225], [0.5, 0.24, 0.255], [1.0, 0.22, 0.235]]);
    o.bola("anca", "garupa", "corpo", [0.0, 0.0, -0.13], [0.215, 0.225, 0.19]);
    o.tubo("pescoco", "pescoco1", "corpo", &[[0.0, 0.21, 0.23], [1.0, 0.155, 0.16]]);
    o.bola("cranio", "cabeca", "corpo", [0.0, 0.02, 0.03], [0.155, 0.145, 0.145]);
    o.via("focinho", "cabeca", "corpo", &[[0.0, -0.02, 0.10], [0.0, -0.03, 0.20]], &[[0.0, 0.085, 0.075], [1.0, 0.066, 0.060]]);
    o.bola("disco", "cabeca", "focinho", [0.0, -0.030, 0.212], [0.070, 0.060, 0.024]).seca();
    o.via("mandibula", "mandibula", "corpo", &[[0.0, -0.085, 0.05], [0.0, -0.092, 0.16]], &[[0.0, 0.075, 0.034], [1.0, 0.048, 0.026]]);
    o.risco("cabeca", "", -4, &[[0.026, -0.022, 0.24], [0.026, -0.036, 0.24]]).espelha = true;
    o.via("orelha", "orelha_l", "corpo", &[[0.0, -0.02, 0.0], [0.03, 0.055, 0.02], [0.055, 0.050, 0.09]], &[[0.0, 0.050, 0.032], [0.5, 0.058, 0.028], [1.0, 0.0, 0.0]]).seca().zona("focinho", "frente", 0.34, [0.1, 1.0]);
    o.olho("cabeca", [0.080, 0.045, 0.135], [0.50, 0.12, 0.86], [0.046, 0.054], "redondo");
    patas(&mut o, Patas { g: 1.05, coxa: 1.10, pe: [0.050, 0.036, 0.056], cor: "corpo", bota: "corpo", corte: 1.0 });
    cascos(&mut o, 0.060, 0.080);
    o.tubo("cauda", "cauda1 cauda2 cauda3 cauda4 cauda5", "corpo", &[[0.0, 0.040, 0.040], [1.0, 0.030, 0.030]]);
    o.acoes(DE_CASCO);
    o
}

pub fn rato() -> Obra {
    let mut o = Obra::nova("rato", "quadrupede");
    o.med(&[("corpo", 0.92), ("dorso", 0.52), ("garupa", 0.04), ("ombro", 0.36), ("quadril", 0.40), ("pe_d", 0.09), ("pe_t", 0.14), ("jarrete", 0.08), ("bitola_d", 0.14), ("bitola_t", 0.17), ("pescoco", 0.14), ("pescoco_ang", 12.0), ("cabeca", 1.9), ("cabeca_ang", -10.0), ("cauda", 1.25), ("cauda_ang", -12.0), ("cauda_curva", 7.0), ("cauda_n", 6.0), ("orelha_x", 0.085), ("orelha_y", 0.095), ("orelha_z", -0.01), ("passada", 0.9), ("ritmo", 1.5), ("peso", 0.2)]);
    o.cores(&[("corpo", "#8c7f88"), ("claro", "#cfc0c0"), ("pele", "#e8a29c"), ("olhos", "#f0503c"), ("dentes", "branco"), ("boca", "#a8404a")]);
    o.tubo("tronco", "-garupa tronco peito", "corpo", &[[0.0, 0.23, 0.25], [0.5, 0.25, 0.28], [1.0, 0.19, 0.21]]).zona("claro", "baixo", 0.28, [0.0, 1.0]);
    o.tubo("pescoco", "pescoco1", "corpo", &[[0.0, 0.18, 0.20], [1.0, 0.15, 0.16]]);
    o.bola("cranio", "cabeca", "corpo", [0.0, 0.02, 0.04], [0.120, 0.110, 0.145]);
    o.via("focinho", "cabeca", "corpo", &[[0.0, -0.005, 0.12], [0.0, -0.030, 0.26]], &[[0.0, 0.084, 0.074], [1.0, 0.026, 0.026]]).zona("claro", "baixo", 0.40, [0.0, 1.0]);
    o.bola("nariz", "cabeca", "pele", [0.0, -0.024, 0.275], [0.030, 0.028, 0.026]).seca();
    o.via("mandibula", "mandibula", "claro", &[[0.0, -0.065, 0.08], [0.0, -0.060, 0.21]], &[[0.0, 0.050, 0.026], [1.0, 0.024, 0.020]]);
    o.pontas("dentes", "cabeca", "dentes", 1, &[[0.0, -0.045, 0.235], [0.0, -0.045, 0.23]], &[[0.0, 0.060, 0.026], [1.0, 0.060, 0.026]], [180.0, 0.0, 0.0]);
    o.bola("orelha", "orelha_l", "pele", [0.025, 0.045, 0.0], [0.078, 0.082, 0.026]).seca().zona("corpo", "tras", 0.5, [0.0, 1.0]);
    o.olho("cabeca", [0.072, 0.045, 0.145], [0.66, 0.20, 0.70], [0.058, 0.058], "redondo");
    patas(&mut o, Patas { g: 0.90, coxa: 1.15, pe: [0.055, 0.034, 0.085], cor: "corpo", bota: "pele", corte: 0.50 });
    o.tubo("cauda", "cauda1 cauda2 cauda3 cauda4 cauda5 cauda6", "pele", &[[0.0, 0.060, 0.060], [0.5, 0.045, 0.045], [1.0, 0.030, 0.030]]).seca().fino = true;
    o.acoes(FERA);
    o
}

/// Gatos de todo tamanho. `g` é a corpulência: 0 = gato de casa, 1 = tigre.
fn felino(nome: &str, g: f32) -> Obra {
    let mut o = Obra::nova(nome, "quadrupede");
    let m = |a: f32, b: f32| a + (b - a) * g;
    o.med(&[("corpo", m(0.88, 1.02)), ("dorso", 0.70), ("ombro", 0.56), ("quadril", 0.58), ("pe_d", 0.11), ("pe_t", m(0.18, 0.17)), ("jarrete", 0.08), ("bitola_d", m(0.12, 0.17)), ("bitola_t", m(0.11, 0.15)), ("pescoco", m(0.22, 0.26)), ("pescoco_ang", m(50.0, 32.0)), ("cabeca", m(1.95, 1.42)), ("cabeca_ang", -7.0), ("cauda", 0.95), ("cauda_ang", m(56.0, -48.0)), ("cauda_curva", m(-10.0, 15.0)), ("cauda_n", 6.0), ("orelha_x", m(0.080, 0.105)), ("orelha_y", m(0.100, 0.110)), ("orelha_z", -0.01), ("corrida", 2.7), ("peso", m(0.1, 0.5)), ("ritmo", m(1.2, 0.95))]);
    o.tubo("tronco", "-garupa tronco peito", "corpo", &[[0.0, m(0.130, 0.160), m(0.150, 0.176)], [0.35, m(0.124, 0.150), m(0.142, 0.162)], [0.7, m(0.134, 0.172), m(0.162, 0.200)], [1.0, m(0.140, 0.188), m(0.172, 0.226)]]);
    o.bola("peitoral", "peito", "corpo", [0.0, -0.05, 0.12], [m(0.150, 0.200), m(0.180, 0.235), m(0.18, 0.23)]);
    o.bola("anca", "garupa", "corpo", [0.0, -0.03, -0.14], [m(0.145, 0.180), m(0.175, 0.205), m(0.18, 0.21)]);
    o.tubo("pescoco", "pescoco1", "corpo", &[[0.0, m(0.135, 0.185), m(0.155, 0.215)], [1.0, m(0.115, 0.150), m(0.120, 0.165)]]);
    o.bola("cranio", "cabeca", "corpo", [0.0, 0.025, 0.025], [m(0.140, 0.145), m(0.118, 0.128), m(0.120, 0.140)]);
    o.bola("bochecha", "cabeca", "claro", [m(0.055, 0.072), -0.045, m(0.075, 0.085)], [m(0.060, 0.072), m(0.050, 0.062), m(0.060, 0.072)]).par();
    focinho(&mut o, Focinho { z: [0.09, m(0.145, 0.205)], r: [[m(0.060, 0.076), m(0.046, 0.062)], [m(0.044, 0.064), m(0.036, 0.052)]], y: -0.030, cai: 0.012, cor: "corpo", baixo: "claro", nariz: [m(0.024, 0.036), m(0.020, 0.026), 0.022], presas: m(0.030, 0.062) });
    if g < 0.5 {
        o.via("orelha", "orelha_l", "corpo", &[[-0.01, -0.04, 0.0], [0.012, 0.05, -0.005], [0.028, 0.125, -0.01]], &[[0.0, 0.064, 0.036], [0.5, 0.045, 0.026], [1.0, 0.0, 0.0]]).seca().zona("claro", "frente", 0.28, [0.0, 0.7]);
    } else {
        o.bola("orelha", "orelha_l", "corpo", [0.0, 0.01, 0.0], [0.052, 0.054, 0.028]).seca().zona("claro", "frente", 0.22, [0.0, 1.0]);
    }
    o.olho("cabeca", [m(0.060, 0.068), m(0.030, 0.040), m(0.118, 0.142)], [0.44, 0.10, 0.90], [m(0.062, 0.056), m(0.058, 0.044)], if g < 0.5 { "fenda" } else { "fera" });
    patas(&mut o, Patas { g: m(1.25, 1.30), coxa: m(1.05, 1.18), pe: [m(0.056, 0.078), m(0.042, 0.052), m(0.074, 0.098)], cor: "corpo", bota: "corpo", corte: 1.0 });
    o.tubo("cauda", "cauda1 cauda2 cauda3 cauda4 cauda5 cauda6", "corpo", &[[0.0, m(0.050, 0.048), m(0.050, 0.048)], [0.8, m(0.046, 0.044), m(0.046, 0.044)], [1.0, 0.030, 0.030]]);
    o.acoes(FERA);
    o
}

pub fn gato() -> Obra {
    let mut o = felino("gato", 0.0);
    o.cores(&[("corpo", "#d98a3e"), ("claro", "#f6ead6"), ("listra", "#a85426"), ("nariz", "#d8747a"), ("olhos", "#8fd04a"), ("boca", "#a8404a"), ("dentes", "branco")]);
    marcar(&mut o, "listra", 5.0, 0.36);
    o
}

pub fn pantera() -> Obra {
    let mut o = felino("pantera", 0.85);
    o.cores(&[("corpo", "#46425e"), ("claro", "#6a6484"), ("nariz", "#2a2436"), ("olhos", "#d8e84a"), ("boca", "#a8404a"), ("dentes", "branco")]);
    o.acoes(&[("attack_2", "patada")]);
    o
}

pub fn tigre() -> Obra {
    let mut o = felino("tigre", 1.0);
    o.cores(&[("corpo", "#e08c38"), ("claro", "#f8ecd8"), ("listra", "#33283a"), ("nariz", "#c86a6e"), ("olhos", "#f4e04a"), ("boca", "#a8404a"), ("dentes", "branco")]);
    marcar(&mut o, "listra", 7.0, 0.34);
    for p in &mut o.0.partes {
        if matches!(p.nome.as_str(), "tronco" | "peitoral") {
            p.zona("claro", "baixo", 0.28, [0.0, 1.0]);
        }
    }
    o.acoes(&[("attack_2", "patada"), ("roar", "uiva")]);
    o
}

pub fn leao() -> Obra {
    let mut o = felino("leao", 1.0);
    o.cores(&[("corpo", "#d8a254"), ("claro", "#f6e8cc"), ("juba", "#8a4a26"), ("nariz", "#4a2c30"), ("olhos", "#f4d83c"), ("boca", "#a8404a"), ("dentes", "branco")]);
    // Juba: massa cheia em volta do pescoço e do rosto, com a borda em mechas.
    o.tubo("juba", "peito pescoco1", "juba", &[[0.0, 0.16, 0.18], [0.45, 0.255, 0.285], [0.85, 0.235, 0.255], [1.0, 0.18, 0.19]]).tampa = [0.6, 0.6];
    o.coroa("mechas", "cabeca", "juba", 11, [0.0, 0.015, -0.02], [0.155, 0.150, 0.0], &[[0.0, 0.115, 0.075], [1.0, 0.135, 0.080]], [38.0, 0.0, 0.0]);
    o.pontas("mechas_peito", "peito", "juba", 3, &[[-0.10, -0.14, 0.30], [0.0, -0.20, 0.33], [0.10, -0.14, 0.30]], &[[0.0, 0.15, 0.075], [1.0, 0.15, 0.075]], [-150.0, 0.0, 0.0]);
    o.bola("tufo", "cauda6", "juba", [0.0, 0.0, -0.10], [0.070, 0.070, 0.105]);
    o.acoes(&[("attack_2", "patada"), ("roar", "uiva")]);
    o
}

/// Listras atravessadas no tronco, na anca, na cauda e nas coxas.
fn marcar(o: &mut Obra, cor: &str, n: f32, cheio: f32) {
    for p in &mut o.0.partes {
        match p.nome.as_str() {
            "tronco" => p.listras(cor, "cima", 0.62, [0.10, 1.0], n, cheio),
            "cauda" => p.listras(cor, "", 0.5, [0.0, 1.0], n, cheio),
            "coxa" | "pata_f" => p.listras(cor, "fora", 0.42, [0.05, 0.70], 3.0, cheio),
            "cranio" => p.listras(cor, "cima", 0.30, [0.0, 1.0], 3.0, cheio),
            _ => continue,
        };
    }
}

pub fn cavalo() -> Obra {
    let mut o = Obra::nova("cavalo", "quadrupede");
    o.med(&[("corpo", 0.92), ("dorso", 0.80), ("ombro", 0.64), ("quadril", 0.68), ("pe_d", 0.17), ("pe_t", 0.28), ("jarrete", 0.08), ("bitola_d", 0.11), ("bitola_t", 0.11), ("pescoco", 0.47), ("pescoco_ang", 48.0), ("pescoco_curva", 10.0), ("pescoco_n", 2.0), ("cabeca", 1.05), ("cabeca_ang", -36.0), ("cauda", 0.70), ("cauda_ang", -52.0), ("cauda_curva", -9.0), ("orelha_x", 0.045), ("orelha_y", 0.075), ("orelha_z", -0.01), ("passada", 1.25), ("corrida", 2.8), ("ritmo", 0.95), ("peso", 0.4)]);
    o.cores(&[("corpo", "#a0643c"), ("crina", "#3c2a30"), ("claro", "#f2e6d2"), ("casco", "#3a3036"), ("manta", "#b8323c"), ("couro", "#6a3f28"), ("olhos", "#241c28"), ("boca", "#a8505a")]);
    o.tubo("tronco", "-garupa tronco peito", "corpo", &[[0.0, 0.155, 0.185], [0.5, 0.160, 0.185], [1.0, 0.160, 0.200]]).zona("couro", "", 0.5, [0.490, 0.545]);
    o.bola("peitoral", "peito", "corpo", [0.0, -0.03, 0.11], [0.160, 0.215, 0.20]);
    o.bola("anca", "garupa", "corpo", [0.0, -0.01, -0.12], [0.165, 0.205, 0.20]);
    o.tubo("pescoco", "pescoco1 pescoco2", "corpo", &[[0.0, 0.115, 0.190], [0.45, 0.090, 0.140], [1.0, 0.076, 0.100]]);
    o.bola("cranio", "cabeca", "corpo", [0.0, 0.01, 0.05], [0.078, 0.088, 0.115]);
    o.via("focinho", "cabeca", "corpo", &[[0.0, -0.005, 0.10], [0.0, -0.020, 0.34]], &[[0.0, 0.066, 0.076], [0.55, 0.048, 0.054], [1.0, 0.050, 0.052]]).zona("claro", "cima", 0.17, [0.0, 0.85]);
    o.via("mandibula", "mandibula", "corpo", &[[0.0, -0.075, 0.08], [0.0, -0.070, 0.31]], &[[0.0, 0.050, 0.036], [1.0, 0.036, 0.024]]);
    o.risco("cabeca", "", -4, &[[0.036, 0.0, 0.365], [0.038, -0.016, 0.372]]).espelha = true;
    o.via("orelha", "orelha_l", "corpo", &[[0.0, -0.02, 0.0], [0.012, 0.055, -0.01], [0.012, 0.115, -0.01]], &[[0.0, 0.030, 0.022], [0.45, 0.032, 0.020], [1.0, 0.0, 0.0]]).seca();
    o.olho("cabeca", [0.066, 0.040, 0.110], [0.80, 0.14, 0.52], [0.044, 0.044], "redondo");
    // Crina: lâmina em pé atrás do pescoço, com as pontas caídas para um lado.
    o.tubo("crina", "pescoco1 pescoco2", "crina", &[[0.0, 0.034, 0.075], [0.5, 0.036, 0.085], [1.0, 0.034, 0.070]]).centro = [0.0, 0.045, -0.115];
    o.pontas("crina_pontas", "pescoco1", "crina", 4, &[[0.03, 0.02, -0.15], [0.03, 0.26, 0.05]], &[[0.0, 0.10, 0.055], [1.0, 0.10, 0.050]], [120.0, 0.0, 0.0]);
    o.via("topete", "cabeca", "crina", &[[0.0, 0.09, -0.02], [0.0, 0.085, 0.08], [0.0, 0.050, 0.15]], &[[0.0, 0.040, 0.030], [0.6, 0.036, 0.026], [1.0, 0.0, 0.0]]);
    patas(&mut o, Patas { g: 0.80, coxa: 1.10, pe: [0.040, 0.030, 0.044], cor: "corpo", bota: "claro", corte: 0.66 });
    cascos(&mut o, 0.058, 0.085);
    o.tubo("cauda", "cauda1 cauda2 cauda3 cauda4", "crina", &[[0.0, 0.042, 0.042], [0.30, 0.078, 0.078], [0.80, 0.082, 0.082], [1.0, 0.0, 0.0]]);
    // Sela: é montaria.
    o.bola("manta", "tronco", "manta", [0.0, 0.060, 0.01], [0.180, 0.150, 0.170]).quina = 2.8;
    o.bola("sela", "tronco", "couro", [0.0, 0.185, 0.02], [0.100, 0.050, 0.125]).seca();
    o.bola("arcao", "tronco", "couro", [0.0, 0.225, 0.115], [0.040, 0.045, 0.030]).seca();
    o.risco("cabeca", "couro", -1, &[[0.0, 0.060, 0.215], [0.058, 0.010, 0.215], [0.050, -0.060, 0.210]]).espelha = true;
    o.risco("cabeca", "couro", -1, &[[0.058, 0.010, 0.215], [0.078, 0.030, 0.030]]).espelha = true;
    o.acoes(DE_CASCO);
    o.acoes(&[("trot", "trote"), ("attack", "empina")]);
    o
}

pub fn vaca() -> Obra {
    let mut o = Obra::nova("vaca", "quadrupede");
    o.med(&[("corpo", 1.0), ("dorso", 0.70), ("ombro", 0.46), ("quadril", 0.48), ("pe_d", 0.14), ("pe_t", 0.21), ("jarrete", 0.06), ("bitola_d", 0.16), ("bitola_t", 0.16), ("pescoco", 0.26), ("pescoco_ang", 20.0), ("cabeca", 1.2), ("cabeca_ang", -18.0), ("cauda", 0.58), ("cauda_ang", -76.0), ("cauda_curva", -3.0), ("orelha_x", 0.095), ("orelha_y", 0.070), ("orelha_z", -0.01), ("passada", 0.95), ("corrida", 1.7), ("ritmo", 0.85), ("peso", 0.9)]);
    o.cores(&[("corpo", "#f1eadf"), ("mancha", "#453c4a"), ("pele", "#e8a6a0"), ("chifre", "osso"), ("casco", "#4a3c40"), ("olhos", "#241c28")]);
    let p = o.tubo("tronco", "-garupa tronco peito", "corpo", &[[0.0, 0.200, 0.235], [0.5, 0.225, 0.260], [1.0, 0.205, 0.250]]);
    p.quina = 2.5;
    p.manchas("mancha", "", 1.0, 6, 0.15);
    o.bola("peitoral", "peito", "corpo", [0.0, -0.05, 0.09], [0.195, 0.245, 0.19]);
    o.bola("anca", "garupa", "corpo", [0.0, 0.02, -0.11], [0.200, 0.215, 0.19]).manchas("mancha", "fora", 0.6, 1, 0.13);
    o.tubo("pescoco", "pescoco1", "corpo", &[[0.0, 0.150, 0.215], [1.0, 0.105, 0.130]]).zona("mancha", "", 0.5, [0.30, 1.0]);
    o.bola("cranio", "cabeca", "mancha", [0.0, 0.02, 0.05], [0.104, 0.104, 0.130]).zona("corpo", "frente", 0.17, [0.0, 1.0]);
    o.via("focinho", "cabeca", "corpo", &[[0.0, -0.005, 0.12], [0.0, -0.030, 0.27]], &[[0.0, 0.080, 0.078], [1.0, 0.074, 0.066]]);
    o.bola("beico", "cabeca", "pele", [0.0, -0.034, 0.285], [0.080, 0.062, 0.048]).seca();
    o.risco("cabeca", "", -4, &[[0.040, -0.014, 0.325], [0.044, -0.030, 0.325]]).espelha = true;
    o.via("mandibula", "mandibula", "corpo", &[[0.0, -0.085, 0.08], [0.0, -0.098, 0.25]], &[[0.0, 0.066, 0.034], [1.0, 0.054, 0.026]]);
    o.via("orelha", "orelha_l", "mancha", &[[-0.01, 0.0, 0.0], [0.060, 0.0, 0.0], [0.125, -0.030, 0.0]], &[[0.0, 0.026, 0.026], [0.5, 0.040, 0.042], [1.0, 0.0, 0.0]]).seca();
    o.via("chifre", "cabeca", "chifre", &[[0.055, 0.100, 0.0], [0.120, 0.135, 0.0], [0.145, 0.215, 0.020]], &[[0.0, 0.030, 0.030], [0.6, 0.024, 0.024], [1.0, 0.0, 0.0]]).seca().par();
    o.olho("cabeca", [0.086, 0.040, 0.125], [0.68, 0.12, 0.70], [0.042, 0.046], "redondo");
    o.bola("ubere", "garupa", "pele", [0.0, -0.245, -0.05], [0.100, 0.075, 0.100]).seca();
    patas(&mut o, Patas { g: 1.10, coxa: 1.10, pe: [0.055, 0.040, 0.060], cor: "corpo", bota: "corpo", corte: 1.0 });
    cascos(&mut o, 0.068, 0.095);
    o.tubo("cauda", "cauda1 cauda2 cauda3 cauda4", "corpo", &[[0.0, 0.026, 0.026], [0.72, 0.022, 0.022], [0.82, 0.050, 0.050], [1.0, 0.0, 0.0]]).zona("mancha", "", 0.5, [0.74, 1.0]);
    o.acoes(DE_CASCO);
    o
}

pub fn ovelha() -> Obra {
    let mut o = Obra::nova("ovelha", "quadrupede");
    o.med(&[("corpo", 0.80), ("dorso", 0.62), ("ombro", 0.42), ("quadril", 0.44), ("pe_d", 0.12), ("pe_t", 0.17), ("jarrete", 0.05), ("bitola_d", 0.13), ("bitola_t", 0.13), ("pescoco", 0.24), ("pescoco_ang", 40.0), ("cabeca", 1.35), ("cabeca_ang", -18.0), ("cauda", 0.14), ("cauda_ang", -30.0), ("cauda_n", 1.0), ("orelha_x", 0.080), ("orelha_y", 0.050), ("passada", 0.9), ("corrida", 1.9)]);
    o.cores(&[("corpo", "#f0eadf"), ("pele", "#54465a"), ("casco", "#2e2630"), ("olhos", "#f4d86a")]);
    // Lã: uma massa só, com tufos que não se fundem para cada um ter o seu volume.
    for (n, osso, c, t) in [
        ("la_meio", "tronco", [0.0, 0.0, 0.0], [0.270, 0.275, 0.300]),
        ("la_peito", "peito", [0.0, 0.02, 0.14], [0.235, 0.250, 0.190]),
        ("la_anca", "garupa", [0.0, 0.02, -0.16], [0.235, 0.245, 0.185]),
        ("la_nuca", "pescoco1", [0.0, 0.08, 0.05], [0.170, 0.170, 0.150]),
    ] {
        o.bola(n, osso, "corpo", c, t);
    }
    for (n, osso, c, r) in [("tufo_a", "tronco", [0.150, 0.110, 0.060], 0.135), ("tufo_b", "peito", [0.130, -0.070, 0.090], 0.135), ("tufo_c", "garupa", [0.130, -0.040, -0.110], 0.140), ("tufo_d", "tronco", [0.175, -0.110, -0.040], 0.115)] {
        o.bola(n, osso, "corpo", c, [r; 3]).seca().par();
    }
    o.bola("topete", "cabeca", "corpo", [0.0, 0.090, -0.015], [0.110, 0.075, 0.100]).seca();
    o.bola("cranio", "cabeca", "pele", [0.0, 0.015, 0.045], [0.090, 0.095, 0.120]).seca();
    o.via("focinho", "cabeca", "pele", &[[0.0, -0.010, 0.10], [0.0, -0.040, 0.215]], &[[0.0, 0.068, 0.066], [1.0, 0.050, 0.046]]);
    o.via("mandibula", "mandibula", "pele", &[[0.0, -0.075, 0.07], [0.0, -0.085, 0.19]], &[[0.0, 0.050, 0.030], [1.0, 0.036, 0.022]]);
    o.via("orelha", "orelha_l", "pele", &[[0.0, 0.0, 0.0], [0.055, -0.010, 0.0], [0.115, -0.055, 0.0]], &[[0.0, 0.030, 0.026], [0.5, 0.040, 0.034], [1.0, 0.0, 0.0]]).seca();
    o.olho("cabeca", [0.070, 0.030, 0.120], [0.60, 0.12, 0.78], [0.050, 0.042], "fera");
    patas(&mut o, Patas { g: 0.80, coxa: 0.80, pe: [0.046, 0.034, 0.052], cor: "pele", bota: "pele", corte: 1.0 });
    cascos(&mut o, 0.052, 0.075);
    o.bola("rabo", "cauda1", "corpo", [0.0, -0.02, -0.06], [0.075, 0.085, 0.080]).seca();
    o.acoes(DE_CASCO);
    o
}

pub fn cervo() -> Obra {
    let mut o = Obra::nova("cervo", "quadrupede");
    o.med(&[("corpo", 0.84), ("dorso", 0.80), ("ombro", 0.62), ("quadril", 0.66), ("pe_d", 0.17), ("pe_t", 0.27), ("jarrete", 0.08), ("bitola_d", 0.10), ("bitola_t", 0.10), ("pescoco", 0.42), ("pescoco_ang", 58.0), ("pescoco_n", 2.0), ("cabeca", 1.1), ("cabeca_ang", -18.0), ("cauda", 0.14), ("cauda_ang", 26.0), ("cauda_n", 1.0), ("orelha_x", 0.065), ("orelha_y", 0.065), ("orelha_z", -0.02), ("passada", 1.2), ("corrida", 2.9), ("ritmo", 1.05), ("peso", 0.1)]);
    o.cores(&[("corpo", "#b97c44"), ("claro", "#f2e4ca"), ("chifre", "#d9c09a"), ("nariz", "#2e2630"), ("casco", "#3a2e34"), ("olhos", "#241c28")]);
    o.tubo("tronco", "-garupa tronco peito", "corpo", &[[0.0, 0.125, 0.146], [0.35, 0.118, 0.134], [0.7, 0.130, 0.160], [1.0, 0.135, 0.176]]).zona("claro", "baixo", 0.26, [0.0, 1.0]).manchas("claro", "cima", 0.55, 9, 0.040);
    o.bola("peitoral", "peito", "corpo", [0.0, -0.03, 0.10], [0.140, 0.180, 0.17]);
    o.bola("anca", "garupa", "corpo", [0.0, -0.01, -0.11], [0.135, 0.170, 0.17]).zona("claro", "tras", 0.20, [0.0, 0.9]);
    o.tubo("pescoco", "pescoco1 pescoco2", "corpo", &[[0.0, 0.100, 0.150], [0.5, 0.074, 0.105], [1.0, 0.064, 0.080]]).zona("claro", "frente", 0.26, [0.3, 1.0]);
    o.bola("cranio", "cabeca", "corpo", [0.0, 0.015, 0.035], [0.078, 0.078, 0.100]);
    o.via("focinho", "cabeca", "corpo", &[[0.0, 0.0, 0.09], [0.0, -0.022, 0.245]], &[[0.0, 0.056, 0.056], [1.0, 0.036, 0.036]]).zona("claro", "baixo", 0.45, [0.3, 1.0]);
    o.bola("nariz", "cabeca", "nariz", [0.0, -0.012, 0.268], [0.032, 0.026, 0.024]).seca();
    o.via("mandibula", "mandibula", "claro", &[[0.0, -0.060, 0.07], [0.0, -0.062, 0.21]], &[[0.0, 0.040, 0.024], [1.0, 0.026, 0.018]]);
    o.via("orelha", "orelha_l", "corpo", &[[0.0, 0.0, 0.0], [0.060, 0.030, -0.01], [0.115, 0.050, -0.02]], &[[0.0, 0.024, 0.026], [0.5, 0.036, 0.042], [1.0, 0.0, 0.0]]).seca();
    o.via("galhada", "cabeca", "chifre", &[[0.032, 0.080, 0.0], [0.090, 0.180, -0.050], [0.150, 0.280, -0.030], [0.130, 0.400, 0.040]], &[[0.0, 0.026, 0.026], [0.7, 0.021, 0.021], [1.0, 0.0, 0.0]]).seca().par();
    for (i, (a, b)) in [([0.075, 0.150, -0.036], [0.100, 0.220, 0.075]), ([0.140, 0.260, -0.034], [0.230, 0.340, 0.030]), ([0.146, 0.320, -0.004], [0.225, 0.430, -0.060])].into_iter().enumerate() {
        o.via(&format!("galho{}", i + 1), "cabeca", "chifre", &[a, b], &[[0.0, 0.021, 0.021], [1.0, 0.0, 0.0]]).seca().par();
    }
    o.olho("cabeca", [0.066, 0.034, 0.090], [0.74, 0.14, 0.60], [0.046, 0.050], "redondo");
    patas(&mut o, Patas { g: 0.72, coxa: 0.95, pe: [0.034, 0.026, 0.038], cor: "corpo", bota: "claro", corte: 0.62 });
    cascos(&mut o, 0.046, 0.070);
    o.bola("rabo", "cauda1", "claro", [0.0, 0.0, -0.06], [0.050, 0.050, 0.085]);
    o.acoes(DE_CASCO);
    o
}

pub fn sapo() -> Obra {
    let mut o = Obra::nova("sapo", "quadrupede");
    o.med(&[("corpo", 0.72), ("dorso", 0.40), ("garupa", -0.08), ("ombro", 0.26), ("quadril", 0.24), ("pe_d", 0.07), ("pe_t", 0.08), ("jarrete", 0.10), ("bitola_d", 0.22), ("bitola_t", 0.26), ("abre", 0.55), ("pescoco", 0.04), ("pescoco_ang", 10.0), ("cabeca", 1.0), ("cabeca_ang", 6.0), ("cauda", 0.0), ("salto", 0.95), ("passada", 1.7), ("peso", 0.2)]);
    o.cores(&[("corpo", "#6aa83e"), ("claro", "#e6e09a"), ("pinta", "#3f7a38"), ("olho_fundo", "#f0c83c"), ("olhos", "#241c28"), ("lingua", "#e0607a"), ("boca", "#a8404a")]);
    o.tubo("tronco", "-garupa tronco peito", "corpo", &[[0.0, 0.20, 0.15], [0.5, 0.31, 0.235], [1.0, 0.32, 0.215]]).zona("claro", "baixo", 0.36, [0.0, 1.0]).manchas("pinta", "cima", 0.5, 5, 0.075);
    o.bola("cabeca", "cabeca", "corpo", [0.0, 0.040, 0.050], [0.310, 0.170, 0.250]).zona("claro", "baixo", 0.36, [0.0, 1.0]).manchas("pinta", "cima", 0.4, 2, 0.060);
    o.bola("papo", "mandibula", "claro", [0.0, -0.075, 0.060], [0.250, 0.100, 0.200]);
    o.risco("cabeca", "", -3, &[[-0.270, 0.0, 0.150], [-0.16, -0.020, 0.262], [0.0, -0.030, 0.300], [0.16, -0.020, 0.262], [0.270, 0.0, 0.150]]);
    o.bola("orbita", "cabeca", "corpo", [0.165, 0.195, 0.060], [0.100, 0.095, 0.100]).par();
    o.bola("olho", "cabeca", "olho_fundo", [0.185, 0.210, 0.100], [0.080, 0.080, 0.080]).seca().par();
    o.olho("cabeca", [0.205, 0.210, 0.170], [0.55, 0.10, 0.82], [0.090, 0.070], "redondo");
    o.tubo("lingua", "lingua", "lingua", &[[0.0, 0.050, 0.044], [0.85, 0.050, 0.044], [1.0, 0.085, 0.066]]).seca();
    o.tubo("pata_f", "braco_l antebraco_l mao_l", "corpo", &[[0.0, 0.085, 0.095], [0.5, 0.062, 0.062], [1.0, 0.050, 0.050]]);
    o.tubo("coxa", "coxa_l", "corpo", &[[0.0, 0.120, 0.130], [0.5, 0.130, 0.130], [1.0, 0.095, 0.095]]).manchas("pinta", "cima", 0.5, 2, 0.050);
    o.tubo("pata_t", "canela_l pe_l", "corpo", &[[0.0, 0.092, 0.092], [0.6, 0.060, 0.060], [1.0, 0.055, 0.055]]);
    o.bola("dedos_f", "pata_d_l", "claro", [0.0, 0.034, 0.045], [0.095, 0.036, 0.095]);
    o.bola("dedos_t", "pata_t_l", "claro", [0.0, 0.034, 0.060], [0.110, 0.036, 0.130]);
    o.acoes(&[("idle", "respira"), ("walk", "salto"), ("attack", "linguada"), ("hurt", "dor"), ("death", "tomba")]);
    o
}

pub fn tartaruga() -> Obra {
    let mut o = Obra::nova("tartaruga", "quadrupede");
    o.med(&[("corpo", 0.78), ("dorso", 0.40), ("ombro", 0.28), ("quadril", 0.28), ("pe_d", 0.07), ("pe_t", 0.07), ("jarrete", 0.02), ("abre", 0.50), ("bitola_d", 0.27), ("bitola_t", 0.27), ("pescoco", 0.34), ("pescoco_ang", 16.0), ("cabeca", 1.35), ("cabeca_ang", 0.0), ("cauda", 0.20), ("cauda_ang", -24.0), ("cauda_n", 1.0), ("passada", 0.5), ("ritmo", 0.6), ("peso", 1.0)]);
    o.cores(&[("corpo", "#8aa84e"), ("casco", "#7a5a34"), ("placa", "#4a6a3e"), ("borda", "#c8a05a"), ("claro", "#e4d090"), ("olhos", "#241c28"), ("boca", "#a8404a")]);
    o.bola("casco", "tronco", "casco", [0.0, 0.050, 0.0], [0.400, 0.370, 0.480]).seca().manchas("placa", "", 1.0, 13, 0.105);
    o.bola("borda", "tronco", "borda", [0.0, -0.030, 0.0], [0.445, 0.075, 0.520]).seca();
    o.bola("peito", "tronco", "claro", [0.0, -0.085, 0.0], [0.350, 0.110, 0.430]).seca();
    o.tubo("pescoco", "pescoco1", "corpo", &[[0.0, 0.110, 0.110], [1.0, 0.090, 0.090]]);
    o.bola("cranio", "cabeca", "corpo", [0.0, 0.020, 0.050], [0.105, 0.095, 0.125]);
    o.bola("bico", "cabeca", "claro", [0.0, -0.005, 0.145], [0.070, 0.050, 0.050]);
    o.via("mandibula", "mandibula", "claro", &[[0.0, -0.045, 0.02], [0.0, -0.050, 0.150]], &[[0.0, 0.075, 0.032], [1.0, 0.050, 0.024]]);
    o.olho("cabeca", [0.078, 0.045, 0.110], [0.70, 0.12, 0.66], [0.054, 0.056], "redondo");
    o.tubo("pata_f", "braco_l antebraco_l mao_l", "corpo", &[[0.0, 0.115, 0.115], [0.5, 0.095, 0.095], [1.0, 0.085, 0.085]]);
    o.tubo("pata_t", "coxa_l canela_l pe_l", "corpo", &[[0.0, 0.115, 0.115], [0.5, 0.095, 0.095], [1.0, 0.085, 0.085]]);
    for (n, osso) in [("dedos_f", "pata_d_l"), ("dedos_t", "pata_t_l")] {
        o.bola(n, osso, "corpo", [0.0, 0.050, 0.030], [0.095, 0.052, 0.105]);
    }
    o.tubo("rabo", "cauda1", "corpo", &[[0.0, 0.060, 0.060], [1.0, 0.0, 0.0]]);
    o.acoes(&[("idle", "respira"), ("walk", "passo"), ("attack", "mordida"), ("hide", "esconde"), ("hurt", "dor"), ("death", "tomba")]);
    o
}

pub fn lagarto() -> Obra {
    let mut o = Obra::nova("lagarto", "quadrupede");
    o.med(&[("corpo", 1.20), ("dorso", 0.40), ("ombro", 0.32), ("quadril", 0.32), ("pe_d", 0.08), ("pe_t", 0.10), ("jarrete", 0.05), ("abre", 0.85), ("bitola_d", 0.17), ("bitola_t", 0.16), ("pescoco", 0.24), ("pescoco_ang", 22.0), ("cabeca", 1.6), ("cabeca_ang", -4.0), ("cauda", 1.70), ("cauda_ang", -9.0), ("cauda_curva", 2.6), ("cauda_n", 8.0), ("ondula", 9.0), ("passada", 1.0), ("ritmo", 1.3), ("peso", 0.3)]);
    o.cores(&[("corpo", "#3f9a86"), ("claro", "#e8dca0"), ("listra", "#225a62"), ("crista", "#e07a3c"), ("olhos", "#f4d83c"), ("boca", "#a8404a"), ("dentes", "branco")]);
    o.tubo("tronco", "-garupa tronco peito", "corpo", &[[0.0, 0.165, 0.145], [0.5, 0.205, 0.175], [1.0, 0.185, 0.160]]).zona("claro", "baixo", 0.34, [0.0, 1.0]).listras("listra", "cima", 0.44, [0.0, 1.0], 5.0, 0.42);
    o.tubo("pescoco", "pescoco1", "corpo", &[[0.0, 0.165, 0.150], [1.0, 0.130, 0.120]]).zona("claro", "baixo", 0.34, [0.0, 1.0]);
    o.bola("cranio", "cabeca", "corpo", [0.0, 0.015, 0.030], [0.110, 0.085, 0.120]);
    o.via("focinho", "cabeca", "corpo", &[[0.0, 0.0, 0.08], [0.0, -0.012, 0.220]], &[[0.0, 0.088, 0.060], [1.0, 0.052, 0.038]]);
    o.via("mandibula", "mandibula", "claro", &[[0.0, -0.045, 0.02], [0.0, -0.045, 0.205]], &[[0.0, 0.082, 0.032], [1.0, 0.046, 0.022]]);
    o.via("goela", "mandibula", "boca", &[[0.0, -0.028, 0.02], [0.0, -0.026, 0.185]], &[[0.0, 0.066, 0.028], [1.0, 0.034, 0.018]]).seca();
    o.pontas("crista", "peito", "crista", 4, &[[0.0, 0.12, -0.36], [0.0, 0.14, 0.16]], &[[0.0, 0.11, 0.050], [1.0, 0.13, 0.055]], [34.0, 0.0, 0.0]);
    o.pontas("crista_nuca", "cabeca", "crista", 3, &[[0.0, 0.05, -0.13], [0.0, 0.085, 0.01]], &[[0.0, 0.080, 0.036], [1.0, 0.070, 0.034]], [44.0, 0.0, 0.0]);
    o.olho("cabeca", [0.086, 0.040, 0.090], [0.76, 0.22, 0.60], [0.056, 0.048], "fenda");
    o.tubo("pata_f", "braco_l antebraco_l mao_l", "corpo", &[[0.0, 0.078, 0.082], [0.5, 0.060, 0.060], [1.0, 0.050, 0.050]]);
    o.tubo("pata_t", "coxa_l canela_l pe_l", "corpo", &[[0.0, 0.092, 0.100], [0.5, 0.066, 0.066], [1.0, 0.050, 0.050]]);
    for (n, osso) in [("dedos_f", "pata_d_l"), ("dedos_t", "pata_t_l")] {
        o.bola(n, osso, "claro", [0.0, 0.034, 0.040], [0.078, 0.036, 0.090]);
    }
    o.tubo("cauda", "cauda1 cauda2 cauda3 cauda4 cauda5 cauda6 cauda7 cauda8", "corpo", &[[0.0, 0.125, 0.115], [0.5, 0.070, 0.070], [1.0, 0.0, 0.0]]).listras("listra", "cima", 0.55, [0.0, 1.0], 9.0, 0.42);
    o.acoes(FERA);
    o
}

pub fn dragao() -> Obra {
    let mut o = Obra::nova("dragao", "quadrupede");
    o.med(&[("corpo", 1.0), ("dorso", 0.68), ("ombro", 0.52), ("quadril", 0.54), ("pe_d", 0.10), ("pe_t", 0.18), ("jarrete", 0.09), ("bitola_d", 0.18), ("bitola_t", 0.17), ("pescoco", 0.66), ("pescoco_ang", 66.0), ("pescoco_curva", -12.0), ("pescoco_n", 4.0), ("cabeca", 1.05), ("cabeca_ang", -16.0), ("cauda", 1.40), ("cauda_ang", -24.0), ("cauda_curva", 6.5), ("cauda_n", 7.0), ("asas", 1.45), ("voo", 0.85), ("passada", 1.0), ("corrida", 2.0), ("ritmo", 0.75), ("peso", 0.85)]);
    o.cores(&[("corpo", "#b8343c"), ("barriga", "#f0c070"), ("asa", "#e07a44"), ("espinho", "osso"), ("dentes", "branco"), ("boca", "#7a2438"), ("olhos", "#f8e050"), ("sopro", "#ff9a2c")]);
    o.tubo("tronco", "-garupa tronco peito", "corpo", &[[0.0, 0.170, 0.190], [0.5, 0.200, 0.230], [1.0, 0.200, 0.240]]).listras("barriga", "baixo", 0.34, [0.0, 0.80], 6.0, 0.80);
    o.bola("peitoral", "peito", "corpo", [0.0, -0.030, 0.12], [0.215, 0.255, 0.23]).listras("barriga", "frente", 0.34, [0.0, 0.85], 5.0, 0.80);
    o.bola("anca", "garupa", "corpo", [0.0, -0.010, -0.13], [0.205, 0.225, 0.23]);
    o.tubo("pescoco", "pescoco1 pescoco2 pescoco3 pescoco4", "corpo", &[[0.0, 0.155, 0.190], [0.35, 0.110, 0.135], [1.0, 0.082, 0.098]]).listras("barriga", "frente", 0.36, [0.0, 1.0], 9.0, 0.76);
    o.bola("cranio", "cabeca", "corpo", [0.0, 0.020, 0.045], [0.100, 0.088, 0.130]);
    o.via("focinho", "cabeca", "corpo", &[[0.0, 0.0, 0.12], [0.0, -0.018, 0.310]], &[[0.0, 0.080, 0.062], [0.6, 0.056, 0.046], [1.0, 0.052, 0.044]]);
    o.bola("narina", "cabeca", "corpo", [0.030, 0.022, 0.315], [0.022, 0.022, 0.026]).par();
    o.via("mandibula", "mandibula", "corpo", &[[0.0, -0.062, 0.05], [0.0, -0.070, 0.290]], &[[0.0, 0.074, 0.036], [1.0, 0.044, 0.026]]).zona("barriga", "baixo", 0.42, [0.0, 1.0]);
    o.via("goela", "mandibula", "boca", &[[0.0, -0.040, 0.04], [0.0, -0.046, 0.265]], &[[0.0, 0.060, 0.034], [1.0, 0.032, 0.020]]).seca();
    o.pontas("presas", "cabeca", "dentes", 4, &[[0.040, -0.045, 0.300], [0.056, -0.040, 0.150]], &[[0.0, 0.052, 0.016], [1.0, 0.036, 0.014]], [180.0, 0.0, 0.0]).par();
    o.via("chifre", "cabeca", "espinho", &[[0.055, 0.065, 0.0], [0.090, 0.125, -0.12], [0.100, 0.205, -0.22]], &[[0.0, 0.036, 0.036], [0.6, 0.026, 0.026], [1.0, 0.0, 0.0]]).seca().par();
    o.pontas("chifrinho", "cabeca", "espinho", 1, &[[0.085, -0.030, 0.0], [0.085, -0.030, -0.01]], &[[0.0, 0.100, 0.026], [1.0, 0.100, 0.026]], [66.0, 0.0, -50.0]).par();
    o.olho("cabeca", [0.076, 0.048, 0.130], [0.66, 0.16, 0.74], [0.048, 0.036], "fera");
    patas(&mut o, Patas { g: 1.45, coxa: 1.45, pe: [0.082, 0.052, 0.105], cor: "corpo", bota: "corpo", corte: 1.0 });
    for (n, osso) in [("garras_f", "pata_d_l"), ("garras_t", "pata_t_l")] {
        o.pontas(n, osso, "espinho", 3, &[[-0.050, 0.030, 0.120], [0.0, 0.030, 0.138], [0.050, 0.030, 0.120]], &[[0.0, 0.070, 0.022], [1.0, 0.070, 0.022]], [-102.0, 0.0, 0.0]);
    }
    o.tubo("cauda", "cauda1 cauda2 cauda3 cauda4 cauda5 cauda6 cauda7", "corpo", &[[0.0, 0.140, 0.150], [0.45, 0.080, 0.085], [0.9, 0.030, 0.030], [1.0, 0.022, 0.022]]).listras("barriga", "baixo", 0.30, [0.0, 0.8], 12.0, 0.76);
    o.via("lanca", "cauda7", "espinho", &[[0.0, 0.0, -0.13], [0.0, 0.0, -0.22], [0.0, 0.0, -0.36]], &[[0.0, 0.020, 0.018], [0.35, 0.085, 0.024], [1.0, 0.0, 0.0]]).seca();
    // Espinhos do alto da cabeça à ponta da cauda, maiores no ombro.
    for (i, (osso, y)) in [("pescoco4", 0.095), ("pescoco3", 0.110), ("pescoco2", 0.130), ("pescoco1", 0.165)].into_iter().enumerate() {
        let r = 0.105 + 0.014 * i as f32;
        o.pontas(&format!("espinho_p{}", i + 1), osso, "espinho", 1, &[[0.0, 0.06, -y], [0.0, 0.06, -y - 0.01]], &[[0.0, r, 0.036], [1.0, r, 0.036]], [74.0, 0.0, 0.0]);
    }
    o.pontas("espinhos", "tronco", "espinho", 5, &[[0.0, 0.215, 0.36], [0.0, 0.215, 0.0], [0.0, 0.175, -0.36]], &[[0.0, 0.175, 0.056], [1.0, 0.130, 0.048]], [30.0, 0.0, 0.0]);
    for i in 1..=6 {
        let r = 0.120 - 0.011 * i as f32;
        o.pontas(&format!("espinho_c{i}"), &format!("cauda{i}"), "espinho", 1, &[[0.0, 0.140 - 0.018 * i as f32, -0.06], [0.0, 0.140 - 0.018 * i as f32, -0.07]], &[[0.0, r, 0.034], [1.0, r, 0.034]], [44.0, 0.0, 0.0]);
    }
    o.asa("membrana", "asa", "garupa", [0.13, 0.12, -0.06]);
    o.tubo("braco_asa", "asa1_l asa2_l dedo1_l", "corpo", &[[0.0, 0.056, 0.056], [0.30, 0.040, 0.040], [0.5, 0.032, 0.032], [1.0, 0.0, 0.0]]).fino = true;
    for d in ["dedo2_l", "dedo3_l"] {
        o.tubo(&format!("vara_{}", &d[..5]), d, "corpo", &[[0.0, 0.026, 0.026], [1.0, 0.010, 0.010]]).fino = true;
    }
    o.acoes(FERA);
    o.acoes(&[("fly", "voo"), ("attack_2", "sopro"), ("roar", "uiva")]);
    o
}
