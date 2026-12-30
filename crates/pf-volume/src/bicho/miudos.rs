//! Espécies que não têm quatro patas. As medidas contam em altura do bicho.

use super::obra::Obra;

pub fn gosma() -> Obra {
    let mut o = Obra::nova("gosma", "gosma");
    o.cores(&[("corpo", "#6cc24a"), ("olhos", "#20352c")]);
    let p = o.tubo("corpo", "base meio topo", "corpo", &[[0.0, 0.58, 0.54], [0.12, 0.655, 0.61], [0.32, 0.655, 0.61], [0.52, 0.60, 0.56], [0.70, 0.50, 0.47], [0.86, 0.36, 0.34], [1.0, 0.19, 0.18]]);
    (p.tampa, p.brilho, p.lustro) = ([0.25, 0.55], 0.45, 0.11);
    o.olho("meio", [0.215, -0.02, 0.56], [0.28, 0.10, 0.95], [0.16, 0.24], "redondo");
    o.risco("meio", "", -4, &[[-0.085, -0.17, 0.61], [-0.04, -0.215, 0.62], [0.04, -0.215, 0.62], [0.085, -0.17, 0.61]]);
    o.acoes(&[("idle", "respira"), ("walk", "pulo"), ("attack", "bote"), ("hurt", "dor"), ("death", "derrete")]);
    o
}

pub fn morcego() -> Obra {
    let mut o = Obra::nova("morcego", "voador");
    o.med(&[("patas", 0.16), ("cabeca", 1.25), ("asas", 1.7), ("orelha_x", 0.13), ("orelha_y", 0.22)]);
    o.cores(&[("corpo", "#6a5478"), ("asa", "#a04c68"), ("claro", "#c9a6b8"), ("olhos", "#f4d040"), ("dentes", "branco")]);
    o.tubo("tronco", "-ventre corpo", "corpo", &[[0.0, 0.12, 0.11], [0.4, 0.22, 0.21], [1.0, 0.19, 0.18]]).pelo("claro", "frente", 0.30, [0.1, 0.9], 0.10);
    o.bola("cranio", "cabeca", "corpo", [0.0, 0.10, 0.03], [0.24, 0.21, 0.20]);
    o.bola("focinho", "cabeca", "claro", [0.0, 0.02, 0.20], [0.11, 0.08, 0.07]);
    o.pontas("presas", "cabeca", "dentes", 1, &[[0.05, -0.02, 0.25], [0.05, -0.02, 0.24]], &[[0.0, 0.09, 0.03], [1.0, 0.09, 0.03]], [180.0, 0.0, 0.0]).par();
    o.via("orelha", "orelha_l", "corpo", &[[0.0, -0.06, 0.0], [0.06, 0.13, -0.02], [0.10, 0.31, -0.04]], &[[0.0, 0.11, 0.06], [0.40, 0.12, 0.05], [1.0, 0.0, 0.0]]).zona("asa", "frente", 0.34, [0.10, 0.86]);
    o.olho("cabeca", [0.11, 0.11, 0.19], [0.42, 0.10, 0.90], [0.10, 0.085], "fera");
    o.asa("membrana", "asa", "ventre", [0.08, -0.14, -0.06]);
    o.tubo("braco_asa", "asa1_l asa2_l dedo1_l", "corpo", &[[0.0, 0.055, 0.055], [0.5, 0.045, 0.045], [1.0, 0.0, 0.0]]).fino = true;
    for d in ["dedo2_l", "dedo3_l"] {
        o.tubo(&format!("vara_{}", &d[..5]), d, "corpo", &[[0.0, 0.035, 0.035], [1.0, 0.0, 0.0]]).fino = true;
    }
    o.tubo("patinha", "pata_l", "corpo", &[[0.0, 0.05, 0.05], [1.0, 0.03, 0.03]]);
    o.acoes(&[("idle", "paira"), ("walk", "voo"), ("attack", "mergulho"), ("hurt", "dor"), ("death", "cai")]);
    o
}

pub fn galinha() -> Obra {
    let mut o = Obra::nova("galinha", "bipede");
    o.med(&[("dorso", 0.48), ("corpo", 0.56), ("postura", 18.0), ("quadril", 0.38), ("bitola", 0.11), ("pe", 0.15), ("jarrete", 0.06), ("pescoco", 0.26), ("pescoco_ang", 74.0), ("cabeca", 1.4), ("bracos", 0.36), ("braco_x", 0.20), ("cauda", 0.24), ("cauda_ang", 48.0), ("passada", 0.7)]);
    o.cores(&[("corpo", "#f2ece0"), ("asa", "#d8c6b4"), ("crista", "#d8323c"), ("bico", "#f0a030"), ("olhos", "#2a2430")]);
    o.tubo("tronco", "-ventre corpo", "corpo", &[[0.0, 0.11, 0.11], [0.35, 0.23, 0.23], [0.75, 0.24, 0.25], [1.0, 0.16, 0.18]]);
    o.tubo("pescoco", "pescoco1", "corpo", &[[0.0, 0.17, 0.18], [1.0, 0.10, 0.11]]);
    o.bola("cranio", "cabeca", "corpo", [0.0, 0.03, 0.02], [0.115, 0.115, 0.12]);
    o.via("bico", "cabeca", "bico", &[[0.0, 0.02, 0.11], [0.0, -0.01, 0.23]], &[[0.0, 0.055, 0.05], [1.0, 0.0, 0.0]]).seca();
    o.pontas("crista", "cabeca", "crista", 3, &[[0.0, 0.11, 0.09], [0.0, 0.13, 0.0], [0.0, 0.10, -0.08]], &[[0.0, 0.070, 0.038], [0.5, 0.095, 0.042], [1.0, 0.070, 0.038]], [10.0, 0.0, 0.0]);
    o.bola("barbela", "cabeca", "crista", [0.0, -0.075, 0.12], [0.036, 0.055, 0.035]).seca();
    o.olho("cabeca", [0.066, 0.045, 0.080], [0.72, 0.10, 0.66], [0.06, 0.07], "redondo");
    o.bola("asa", "braco_l", "corpo", [0.0, -0.05, -0.12], [0.055, 0.14, 0.21]).pelo("asa", "tras", 0.42, [0.0, 0.8], 0.14);
    o.pontas("leque", "cauda1", "asa", 5, &[[-0.07, 0.0, 0.02], [0.0, 0.06, 0.03], [0.07, 0.0, 0.02]], &[[0.0, 0.24, 0.05], [0.5, 0.32, 0.06], [1.0, 0.24, 0.05]], [42.0, 0.0, 0.0]);
    o.tubo("coxa", "coxa_l", "corpo", &[[0.0, 0.09, 0.10], [1.0, 0.06, 0.06]]);
    o.tubo("canela", "canela_l pe_l", "bico", &[[0.0, 0.056, 0.056], [1.0, 0.054, 0.054]]).seca();
    o.pontas("dedos", "pata_l", "bico", 3, &[[-0.05, 0.03, 0.0], [0.05, 0.03, 0.0]], &[[0.0, 0.13, 0.035], [1.0, 0.13, 0.035]], [-86.0, 0.0, 0.0]);
    o.acoes(&[("idle", "respira"), ("walk", "passo"), ("run", "corrida"), ("attack", "bicada"), ("eat", "cisca"), ("hurt", "dor"), ("death", "tomba")]);
    o
}

/// Patas em arco de um lado e do outro, com as juntas de outra cor.
fn patas_em_arco(o: &mut Obra, pares: usize, r: f32, cor: &str, junta: &str) {
    for i in 1..=pares {
        let p = o.tubo(&format!("pata{i}"), &format!("femur{i}_l tibia{i}_l tarso{i}_l"), cor, &[[0.0, r, r], [0.30, r * 0.95, r * 0.95], [0.50, r * 0.80, r * 0.80], [0.75, r * 0.62, r * 0.62], [1.0, r * 0.42, r * 0.42]]);
        if !junta.is_empty() {
            p.zona(junta, "", 0.5, [0.38, 0.50]).zona(junta, "", 0.5, [0.80, 1.0]);
        }
        (p.fino, p.tom) = (true, 0.07);
    }
}

pub fn aranha() -> Obra {
    let mut o = Obra::nova("aranha", "artropode");
    o.med(&[("alto", 0.42), ("corpo", 0.42), ("abdome", 0.56), ("abdome_ang", 14.0), ("quadril_x", 0.17), ("leque_d", 44.0), ("alcance", 1.05), ("arco", 1.42), ("tarso", 0.16), ("cabeca", 1.15)]);
    o.cores(&[("corpo", "#5a4468"), ("marca", "#d84a3c"), ("pata", "#4a3a58"), ("junta", "#8a6a94"), ("presa", "osso"), ("olhos", "#ff5a3c")]);
    o.bola("torax", "corpo", "corpo", [0.0, 0.0, 0.0], [0.20, 0.15, 0.25]);
    o.bola("abdome", "abdome", "corpo", [0.0, 0.07, -0.32], [0.33, 0.29, 0.38]).listras("marca", "cima", 0.26, [0.24, 1.0], 2.5, 0.5);
    o.bola("cabeca", "cabeca", "corpo", [0.0, 0.03, 0.12], [0.165, 0.135, 0.145]);
    o.via("quelicera", "mandibula", "presa", &[[0.055, -0.04, 0.20], [0.050, -0.17, 0.25]], &[[0.0, 0.048, 0.048], [1.0, 0.0, 0.0]]).seca().par();
    o.olho("cabeca", [0.075, 0.055, 0.235], [0.34, 0.25, 0.90], [0.095, 0.090], "brasa");
    o.olho("cabeca", [0.138, 0.030, 0.200], [0.86, 0.10, 0.50], [0.074, 0.064], "brasa");
    patas_em_arco(&mut o, 4, 0.066, "pata", "junta");
    o.acoes(&[("idle", "respira"), ("walk", "marcha"), ("run", "corrida"), ("attack", "bote"), ("hurt", "dor"), ("death", "vira")]);
    o
}

/// Todos os gomos do corpo da serpente, para a pele seguir.
fn gomos(n: usize) -> String {
    (1..=n).map(|i| format!("corpo{i}")).collect::<Vec<_>>().join(" ")
}

pub fn cobra() -> Obra {
    let mut o = Obra::nova("cobra", "serpente");
    o.med(&[("comprimento", 2.1), ("gomos", 12.0), ("raio", 0.115), ("onda", 0.27), ("ondas", 1.4), ("pescoco", 0.74), ("pescoco_ang", 78.0), ("pescoco_curva", 3.0), ("cabeca", 1.45)]);
    o.cores(&[("corpo", "#5f8f3e"), ("marca", "#2f4a34"), ("barriga", "#e4d38a"), ("lingua", "#d8323c"), ("olhos", "#f4b02c"), ("dentes", "branco"), ("boca", "#b04a5a")]);
    o.tubo("corpo", &gomos(12), "corpo", &[[0.0, 0.135, 0.120], [0.5, 0.130, 0.120], [0.85, 0.070, 0.070], [1.0, 0.0, 0.0]]).listras("marca", "cima", 0.36, [0.04, 0.96], 10.0, 0.45);
    o.tubo("capelo", "pescoco1 pescoco2 pescoco3", "corpo", &[[0.0, 0.135, 0.125], [0.36, 0.145, 0.105], [0.70, 0.285, 0.075], [0.90, 0.230, 0.075], [1.0, 0.120, 0.085]]).listras("barriga", "frente", 0.40, [0.0, 1.0], 6.0, 0.74);
    o.bola("cabeca", "cabeca", "corpo", [0.0, 0.03, 0.08], [0.105, 0.075, 0.16]);
    o.via("mandibula", "mandibula", "barriga", &[[0.0, -0.025, 0.02], [0.0, -0.035, 0.20]], &[[0.0, 0.080, 0.032], [1.0, 0.050, 0.026]]);
    o.via("goela", "mandibula", "boca", &[[0.0, -0.005, 0.03], [0.0, -0.012, 0.18]], &[[0.0, 0.065, 0.030], [1.0, 0.036, 0.020]]).seca();
    o.pontas("presas", "cabeca", "dentes", 1, &[[0.045, 0.0, 0.20], [0.045, 0.0, 0.19]], &[[0.0, 0.10, 0.02], [1.0, 0.10, 0.02]], [170.0, 0.0, 0.0]).par();
    o.tubo("lingua", "lingua", "lingua", &[[0.0, 0.020, 0.014], [1.0, 0.020, 0.014]]).seca();
    o.olho("cabeca", [0.078, 0.060, 0.13], [0.66, 0.20, 0.70], [0.062, 0.05], "fenda");
    o.acoes(&[("idle", "respira"), ("walk", "onda"), ("attack", "bote"), ("hurt", "dor"), ("death", "tomba")]);
    o
}

pub fn fantasma() -> Obra {
    let mut o = Obra::nova("fantasma", "flutuante");
    o.med(&[("voo", 0.52), ("corpo", 0.26), ("saia", 0.46), ("saia_n", 4.0), ("bracos", 0.36), ("braco_x", 0.19)]);
    o.cores(&[("corpo", "#cfd8ee"), ("olhos", "#2c2c48"), ("boca", "#2c2c48")]);
    let p = o.tubo("manto", "-saia4 -saia3 -saia2 -saia1 corpo", "corpo", &[[0.0, 0.0, 0.0], [0.18, 0.09, 0.07], [0.45, 0.20, 0.16], [0.75, 0.25, 0.21], [1.0, 0.20, 0.19]]);
    (p.dobras, p.funda) = (7.0, 0.03);
    o.bola("cabeca", "cabeca", "corpo", [0.0, 0.07, 0.0], [0.21, 0.20, 0.20]).lustro = 0.03;
    o.bola("boca", "mandibula", "boca", [0.0, -0.045, 0.165], [0.045, 0.060, 0.04]).seca();
    o.olho("cabeca", [0.082, 0.085, 0.18], [0.32, 0.05, 0.95], [0.075, 0.115], "redondo");
    o.tubo("braco", "braco_l mao_l", "corpo", &[[0.0, 0.055, 0.060], [0.6, 0.060, 0.055], [1.0, 0.036, 0.030]]);
    o.acoes(&[("idle", "flutua"), ("walk", "desliza"), ("attack", "investida"), ("cast", "conjura"), ("hurt", "dor"), ("death", "dissolve")]);
    o.cores(&[("sopro", "#7ae0d8")]);
    o
}

pub fn planta() -> Obra {
    let mut o = Obra::nova("planta", "planta");
    o.med(&[("caule", 0.80), ("caule_ang", 128.0), ("caule_curva", -24.0), ("caule_n", 5.0), ("cabeca", 1.05), ("cabeca_ang", 12.0), ("folhas", 3.0), ("folha", 0.46), ("folha_ang", 22.0)]);
    o.cores(&[("cabeca", "#c83a4c"), ("pinta", "#f2d8b0"), ("caule", "#4f8f3c"), ("labio", "#8cc24a"), ("dentes", "branco"), ("boca", "#6a2440"), ("sopro", "#9ad83c"), ("chifre", "#8cc24a"), ("espinho", "#d8e08a")]);
    o.tubo("caule", "caule1 caule2 caule3 caule4 caule5", "caule", &[[0.0, 0.070, 0.070], [0.5, 0.050, 0.050], [1.0, 0.055, 0.055]]).listras("labio", "", 0.5, [0.0, 1.0], 6.0, 0.3);
    for i in 1..=3 {
        o.tubo(&format!("folha{i}"), &format!("folha{i}_l"), "caule", &[[0.0, 0.030, 0.020], [0.45, 0.110, 0.022], [0.75, 0.080, 0.018], [1.0, 0.0, 0.0]]).seca().zona("labio", "cima", 0.5, [0.0, 1.0]);
    }
    o.bola("cabeca", "cabeca", "cabeca", [0.0, 0.105, 0.13], [0.225, 0.165, 0.235]).seca().manchas("pinta", "cima", 0.5, 7, 0.050);
    o.bola("labio_c", "cabeca", "labio", [0.0, 0.020, 0.15], [0.240, 0.040, 0.250]).seca();
    o.bola("ceu", "cabeca", "boca", [0.0, 0.004, 0.15], [0.200, 0.030, 0.210]).seca();
    o.bola("queixo", "mandibula", "cabeca", [0.0, -0.060, 0.13], [0.205, 0.095, 0.215]).seca();
    o.bola("labio_b", "mandibula", "labio", [0.0, -0.012, 0.15], [0.225, 0.036, 0.235]).seca();
    o.bola("goela", "mandibula", "boca", [0.0, 0.006, 0.15], [0.185, 0.030, 0.195]).seca();
    o.pontas("dentes_c", "cabeca", "dentes", 6, &[[0.19, 0.0, 0.18], [0.13, 0.0, 0.32], [0.0, 0.0, 0.37], [-0.13, 0.0, 0.32], [-0.19, 0.0, 0.18]], &[[0.0, 0.100, 0.034], [1.0, 0.100, 0.034]], [180.0, 0.0, 0.0]).seca();
    o.pontas("dentes_b", "mandibula", "dentes", 5, &[[0.16, 0.0, 0.20], [0.10, 0.0, 0.31], [0.0, 0.0, 0.34], [-0.10, 0.0, 0.31], [-0.16, 0.0, 0.20]], &[[0.0, 0.080, 0.030], [1.0, 0.080, 0.030]], [0.0, 0.0, 0.0]).seca();
    o.acoes(&[("idle", "balanca"), ("attack", "bote"), ("attack_2", "cospe"), ("hurt", "dor"), ("death", "murcha")]);
    o
}

pub fn mimico() -> Obra {
    let mut o = Obra::nova("mimico", "bau");
    o.med(&[("alto", 0.52), ("fundo", 0.62), ("lingua", 0.70)]);
    o.cores(&[("madeira", "#9a6236"), ("ferro", "#c8a04a"), ("boca", "#5a2038"), ("lingua", "#d8506a"), ("dentes", "osso"), ("olhos", "#f8d84a"), ("espinho", "#c8a04a")]);
    let caixa = |o: &mut Obra, nome: &str, osso: &str, cor: &str, c: [f32; 3], t: [f32; 3]| { o.caixa(nome, osso, cor, c, t); };
    caixa(&mut o, "caixa", "base", "madeira", [0.0, 0.26, 0.0], [0.46, 0.25, 0.31]);
    caixa(&mut o, "rodape", "base", "ferro", [0.0, 0.045, 0.0], [0.485, 0.045, 0.335]);
    caixa(&mut o, "borda", "base", "ferro", [0.0, 0.485, 0.0], [0.485, 0.040, 0.335]);
    caixa(&mut o, "goela_b", "base", "boca", [0.0, 0.515, 0.0], [0.41, 0.022, 0.27]);
    caixa(&mut o, "tampa", "tampa", "madeira", [0.0, 0.14, 0.31], [0.46, 0.10, 0.31]);
    caixa(&mut o, "lombo", "tampa", "madeira", [0.0, 0.26, 0.31], [0.44, 0.045, 0.22]);
    caixa(&mut o, "aro", "tampa", "ferro", [0.0, 0.055, 0.31], [0.485, 0.040, 0.335]);
    caixa(&mut o, "goela_c", "tampa", "boca", [0.0, 0.020, 0.31], [0.41, 0.022, 0.27]);
    for (n, osso, y, h) in [("cinta_b", "base", 0.26, 0.25), ("cinta_c", "tampa", 0.17, 0.14)] {
        let z = if osso == "base" { 0.0 } else { 0.31 };
        o.caixa(n, osso, "ferro", [0.28, y, z], [0.045, h, 0.33]).par();
    }
    o.caixa("fecho", "tampa", "ferro", [0.0, 0.03, 0.65], [0.07, 0.075, 0.03]);
    o.pontas("dentes_b", "base", "dentes", 6, &[[-0.38, 0.50, 0.29], [0.38, 0.50, 0.29]], &[[0.0, 0.13, 0.045], [1.0, 0.13, 0.045]], [0.0, 0.0, 0.0]).seca();
    o.pontas("dentes_c", "tampa", "dentes", 5, &[[-0.32, 0.03, 0.60], [0.32, 0.03, 0.60]], &[[0.0, 0.13, 0.045], [1.0, 0.13, 0.045]], [180.0, 0.0, 0.0]).seca();
    o.tubo("lingua", "lingua1 lingua2 lingua3 lingua4", "lingua", &[[0.0, 0.11, 0.035], [0.6, 0.12, 0.035], [1.0, 0.07, 0.025]]).seca();
    o.olho("base", [0.17, 0.62, 0.10], [0.30, 0.10, 0.95], [0.10, 0.09], "brasa");
    o.acoes(&[("idle", "disfarca"), ("walk", "pulo"), ("attack", "mordida"), ("hurt", "dor"), ("death", "desmonta")]);
    o
}

pub fn corvo() -> Obra {
    let mut o = Obra::nova("corvo", "voador");
    o.med(&[("corpo", 0.70), ("postura", 32.0), ("cabeca", 1.7), ("cabeca_ang", -8.0), ("asas", 1.50), ("asa_raiz", 0.13), ("asa_tomba", 38.0), ("cauda", 0.46), ("cauda_ang", 8.0), ("cauda_n", 1.0), ("patas", 0.20), ("batida", 0.56), ("amplo", 44.0)]);
    o.cores(&[("corpo", "#3a3c58"), ("pena", "#525c86"), ("bico", "#9a93a4"), ("olhos", "#f4c83c")]);
    o.tubo("tronco", "-ventre corpo", "corpo", &[[0.0, 0.10, 0.09], [0.40, 0.215, 0.205], [0.80, 0.205, 0.200], [1.0, 0.14, 0.14]]);
    o.bola("cranio", "cabeca", "corpo", [0.0, 0.05, 0.03], [0.120, 0.112, 0.120]);
    o.via("bico", "cabeca", "bico", &[[0.0, 0.050, 0.12], [0.0, 0.045, 0.22], [0.0, 0.000, 0.32]], &[[0.0, 0.060, 0.060], [0.5, 0.050, 0.050], [1.0, 0.0, 0.0]]).seca();
    o.via("mandibula", "mandibula", "bico", &[[0.0, 0.005, 0.10], [0.0, -0.012, 0.24]], &[[0.0, 0.040, 0.026], [1.0, 0.0, 0.0]]).seca();
    o.olho("cabeca", [0.074, 0.072, 0.100], [0.66, 0.14, 0.72], [0.046, 0.046], "fera");
    o.tubo("cauda", "cauda1", "corpo", &[[0.0, 0.075, 0.036], [0.6, 0.140, 0.026], [1.0, 0.175, 0.022]]).seca().zona("pena", "", 0.5, [0.70, 1.0]);
    let p = o.asa("penas", "corpo", "ventre", [0.10, 0.02, -0.12]);
    p.n = 8;
    p.zona("pena", "", 0.5, [0.0, 1.0]);
    o.tubo("braco_asa", "asa1_l asa2_l dedo1_l", "corpo", &[[0.0, 0.070, 0.055], [0.5, 0.050, 0.040], [1.0, 0.0, 0.0]]).fino = true;
    o.tubo("pata", "pata_l", "bico", &[[0.0, 0.034, 0.034], [1.0, 0.030, 0.030]]).seca();
    o.acoes(&[("idle", "paira"), ("walk", "voo"), ("attack", "mergulho"), ("hurt", "dor"), ("death", "cai")]);
    o
}

pub fn abelha() -> Obra {
    let mut o = Obra::nova("abelha", "voador");
    o.med(&[("voo", 1.25), ("corpo", 0.44), ("postura", 14.0), ("cabeca", 1.0), ("cabeca_ang", -4.0), ("orelha_x", 0.075), ("orelha_y", 0.160), ("orelha_z", 0.06), ("asas", 0.95), ("asa_raiz", 0.10), ("asa_tomba", 78.0), ("patas", 0.18), ("batida", 0.40), ("batidas", 4.0), ("amplo", 34.0), ("passada", 1.6)]);
    o.cores(&[("corpo", "#f2b632"), ("listra", "#40303c"), ("gola", "#fbeab0"), ("asa", "#cfe8f4"), ("olhos", "#40303c")]);
    o.bola("cabeca", "cabeca", "corpo", [0.0, 0.020, 0.090], [0.185, 0.175, 0.155]).seca();
    o.bola("gola", "corpo", "gola", [0.0, 0.0, 0.090], [0.200, 0.195, 0.150]).seca();
    o.via("abdome", "ventre", "corpo", &[[0.0, 0.0, 0.06], [0.0, -0.040, -0.18], [0.0, -0.170, -0.40]], &[[0.0, 0.180, 0.180], [0.45, 0.265, 0.255], [0.80, 0.195, 0.190], [1.0, 0.070, 0.070]]).seca().listras("listra", "", 0.5, [0.22, 1.0], 3.0, 0.46);
    o.via("ferrao", "ventre", "listra", &[[0.0, -0.165, -0.39], [0.0, -0.260, -0.510]], &[[0.0, 0.050, 0.050], [1.0, 0.0, 0.0]]).seca();
    o.via("antena", "orelha_l", "listra", &[[0.0, -0.02, 0.0], [0.045, 0.120, -0.010], [0.110, 0.200, 0.020]], &[[0.0, 0.022, 0.022], [0.7, 0.022, 0.022], [1.0, 0.042, 0.042]]).seca().fino = true;
    o.olho("cabeca", [0.120, 0.040, 0.185], [0.56, 0.10, 0.82], [0.115, 0.170], "composto");
    o.via("asa_f", "asa1_l", "asa", &[[0.0, 0.0, 0.0], [0.30, 0.10, -0.12], [0.62, 0.16, -0.26]], &[[0.0, 0.045, 0.014], [0.55, 0.170, 0.014], [0.85, 0.160, 0.012], [1.0, 0.080, 0.010]]).seca().fino = true;
    o.via("asa_t", "asa1_l", "asa", &[[0.0, 0.0, -0.06], [0.22, 0.05, -0.26], [0.38, 0.07, -0.44]], &[[0.0, 0.040, 0.012], [0.6, 0.125, 0.012], [1.0, 0.065, 0.010]]).seca().fino = true;
    o.tubo("pata", "pata_l", "listra", &[[0.0, 0.032, 0.032], [1.0, 0.026, 0.026]]).seca();
    o.acoes(&[("idle", "paira"), ("walk", "voo"), ("attack", "ferroada"), ("hurt", "dor"), ("death", "cai")]);
    o
}

/// Olho com asas: a íris é uma mancha na própria bola, e vira com ela.
pub fn olho_voador() -> Obra {
    let mut o = Obra::nova("olho_voador", "voador");
    o.med(&[("voo", 1.15), ("corpo", 0.20), ("postura", 0.0), ("cabeca", 1.0), ("asas", 1.15), ("asa_raiz", 0.30), ("asa_tomba", 30.0), ("cauda", 0.60), ("cauda_ang", -14.0), ("cauda_n", 4.0), ("batida", 0.60), ("amplo", 40.0)]);
    o.cores(&[("globo", "#efe6dc"), ("iris", "#e0a02c"), ("pupila", "#241c2c"), ("pele", "#a8425a"), ("asa", "#7a3450"), ("veia", "#d8747a")]);
    let p = o.bola("globo", "corpo", "globo", [0.0, 0.0, 0.0], [0.40, 0.40, 0.40]).seca().manchas("veia", "fora", 0.40, 3, 0.040).zona("iris", "frente", 0.215, [0.0, 1.0]).zona("pupila", "frente", 0.110, [0.0, 1.0]).zona("pele", "tras", 0.44, [0.0, 1.0]);
    (p.lustro, p.brilho) = (0.055, 0.35);
    // Pálpebra de cima, que dá a cara de mau.
    o.bola("palpebra", "corpo", "pele", [0.0, 0.045, -0.050], [0.408, 0.408, 0.408]).seca();
    o.risco("corpo", "globo", 1, &[[-0.055, 0.075, 0.385], [-0.075, 0.055, 0.385]]);
    o.via("nervo", "cauda1", "pele", &[[0.0, 0.0, 0.10], [0.0, 0.0, -0.12]], &[[0.0, 0.13, 0.13], [1.0, 0.07, 0.07]]);
    o.tubo("cauda", "cauda1 cauda2 cauda3 cauda4", "pele", &[[0.0, 0.085, 0.085], [0.5, 0.050, 0.050], [1.0, 0.0, 0.0]]);
    o.asa("membrana", "asa", "ventre", [0.16, -0.16, -0.10]);
    o.tubo("braco_asa", "asa1_l asa2_l dedo1_l", "pele", &[[0.0, 0.060, 0.060], [0.5, 0.045, 0.045], [1.0, 0.0, 0.0]]).fino = true;
    for d in ["dedo2_l", "dedo3_l"] {
        o.tubo(&format!("vara_{}", &d[..5]), d, "pele", &[[0.0, 0.032, 0.032], [1.0, 0.0, 0.0]]).fino = true;
    }
    o.acoes(&[("idle", "paira"), ("walk", "voo"), ("attack", "mergulho"), ("hurt", "dor"), ("death", "cai")]);
    o
}

/// Braço, antebraço, mão e os dois dedos de cada pinça; `g` engorda a mão.
fn pincas(o: &mut Obra, cor: &str, ponta: &str, r: f32, g: f32) {
    o.tubo("braco", "braco_l antebraco_l", cor, &[[0.0, r, r], [0.45, r * 0.9, r * 0.9], [0.55, r * 1.1, r * 1.1], [1.0, r * 0.9, r * 0.9]]);
    o.bola("palma", "garra_l", cor, [0.0, 0.0, 0.05 * g], [0.110 * g, 0.080 * g, 0.150 * g]).seca();
    o.via("dedo_fixo", "antebraco_l", ponta, &[[-0.045 * g, 0.0, 0.30], [-0.060 * g, 0.0, 0.30 + 0.17 * g], [-0.010, 0.0, 0.30 + 0.30 * g]], &[[0.0, 0.056 * g, 0.046 * g], [0.5, 0.046 * g, 0.040 * g], [1.0, 0.0, 0.0]]).seca();
    o.via("dedo_movel", "garra_l", ponta, &[[0.050 * g, 0.0, 0.12 * g], [0.085 * g, 0.0, 0.26 * g], [0.030 * g, 0.0, 0.40 * g]], &[[0.0, 0.052 * g, 0.044 * g], [0.5, 0.044 * g, 0.038 * g], [1.0, 0.0, 0.0]]).seca();
}

pub fn escorpiao() -> Obra {
    let mut o = Obra::nova("escorpiao", "artropode");
    o.med(&[("alto", 0.34), ("corpo", 0.50), ("abdome", 0.44), ("abdome_ang", 6.0), ("quadril_x", 0.17), ("leque_d", 18.0), ("leque_t", -58.0), ("alcance", 0.74), ("arco", 1.30), ("tarso", 0.10), ("cabeca", 0.9), ("pincas", 0.72), ("pinca_abre", 52.0), ("cauda", 1.45), ("cauda_ang", 34.0), ("cauda_curva", 37.0), ("cauda_n", 5.0)]);
    o.cores(&[("corpo", "#c4843e"), ("escuro", "#7c4628"), ("ferrao", "#3c2834"), ("olhos", "#241c28")]);
    o.bola("torax", "corpo", "corpo", [0.0, 0.020, 0.04], [0.225, 0.150, 0.280]);
    o.tubo("abdome", "abdome", "corpo", &[[0.0, 0.225, 0.155], [0.6, 0.205, 0.150], [1.0, 0.115, 0.105]]).listras("escuro", "cima", 0.46, [0.0, 1.0], 4.0, 0.34);
    o.tubo("cauda", "cauda1 cauda2 cauda3 cauda4 cauda5", "corpo", &[[0.0, 0.110, 0.110], [0.8, 0.082, 0.082], [1.0, 0.072, 0.072]]).listras("escuro", "", 0.5, [0.0, 1.0], 6.0, 0.28);
    // Em repouso a ponta da cauda já aponta para a frente, por cima do corpo.
    o.bola("bolsa", "-cauda5", "escuro", [0.0, 0.0, 0.050], [0.105, 0.100, 0.125]).seca();
    o.via("ferrao", "-cauda5", "ferrao", &[[0.0, 0.0, 0.120], [0.0, -0.040, 0.220], [0.0, -0.165, 0.255]], &[[0.0, 0.064, 0.064], [0.5, 0.046, 0.046], [1.0, 0.0, 0.0]]).seca();
    o.olho("cabeca", [0.092, 0.115, 0.125], [0.60, 0.40, 0.70], [0.100, 0.105], "redondo");
    o.via("quelicera", "mandibula", "escuro", &[[0.045, -0.010, 0.10], [0.040, -0.040, 0.20]], &[[0.0, 0.044, 0.044], [1.0, 0.0, 0.0]]).seca().par();
    pincas(&mut o, "corpo", "escuro", 0.068, 1.55);
    patas_em_arco(&mut o, 4, 0.062, "corpo", "escuro");
    o.acoes(&[("idle", "respira"), ("walk", "marcha"), ("run", "corrida"), ("attack", "ferroada"), ("attack_2", "pincada"), ("hurt", "dor"), ("death", "vira")]);
    o
}

pub fn caranguejo() -> Obra {
    let mut o = Obra::nova("caranguejo", "artropode");
    o.med(&[("alto", 0.40), ("corpo", 0.46), ("abdome", 0.10), ("quadril_x", 0.30), ("leque_d", 30.0), ("leque_t", -44.0), ("alcance", 0.86), ("arco", 1.32), ("tarso", 0.14), ("cabeca", 1.0), ("pincas", 0.72), ("pinca_abre", 58.0), ("de_lado", 72.0), ("passada", 0.95)]);
    o.cores(&[("corpo", "#d8523c"), ("claro", "#f6cfa4"), ("ponta", "#6a2a34"), ("globo", "branco"), ("olhos", "#241c28")]);
    let p = o.bola("carapaca", "corpo", "corpo", [0.0, 0.040, 0.0], [0.430, 0.210, 0.300]).zona("claro", "baixo", 0.34, [0.0, 1.0]);
    (p.quina, p.brilho) = (2.4, 0.25);
    for (n, x, z) in [("espinho_a", 0.40, 0.06), ("espinho_b", 0.34, 0.17)] {
        o.pontas(n, "corpo", "corpo", 1, &[[x, 0.05, z], [x, 0.05, z - 0.01]], &[[0.0, 0.10, 0.045], [1.0, 0.10, 0.045]], [-60.0, 0.0, -60.0]).par();
    }
    o.risco("corpo", "", -3, &[[-0.10, 0.0, 0.300], [0.0, -0.030, 0.312], [0.10, 0.0, 0.300]]);
    o.via("haste", "cabeca", "corpo", &[[0.095, 0.05, 0.05], [0.115, 0.20, 0.09]], &[[0.0, 0.036, 0.036], [1.0, 0.036, 0.036]]).seca().par();
    o.bola("olho", "cabeca", "globo", [0.115, 0.245, 0.095], [0.074, 0.080, 0.074]).seca().par();
    o.olho("cabeca", [0.150, 0.245, 0.140], [0.58, 0.05, 0.81], [0.070, 0.090], "redondo");
    pincas(&mut o, "corpo", "claro", 0.066, 1.35);
    patas_em_arco(&mut o, 4, 0.074, "corpo", "ponta");
    o.acoes(&[("idle", "respira"), ("walk", "marcha"), ("run", "corrida"), ("attack", "pincada"), ("hurt", "dor"), ("death", "vira")]);
    o
}

pub fn besouro() -> Obra {
    let mut o = Obra::nova("besouro", "artropode");
    o.med(&[("alto", 0.40), ("corpo", 0.44), ("abdome", 0.66), ("abdome_ang", 6.0), ("pares", 3.0), ("quadril_x", 0.24), ("leque_d", 50.0), ("leque_t", -44.0), ("alcance", 0.74), ("arco", 1.18), ("tarso", 0.10), ("cabeca", 1.0), ("cabeca_ang", 0.0), ("passada", 0.80), ("corrida", 1.15), ("ritmo", 0.9)]);
    o.cores(&[("corpo", "#2f6f9a"), ("risca", "#1c3448"), ("pata", "#64567a"), ("chifre", "#d8a24a"), ("olhos", "#b4f04e")]);
    let p = o.bola("casco", "abdome", "corpo", [0.0, 0.070, -0.270], [0.400, 0.340, 0.470]).seca();
    (p.brilho, p.lustro) = (0.55, 0.085);
    // A linha onde as duas asas duras se encontram.
    o.risco("abdome", "risca", 0, &[[0.0, 0.340, 0.060], [0.0, 0.412, -0.180], [0.0, 0.390, -0.450], [0.0, 0.230, -0.670]]);
    let p = o.bola("torax", "corpo", "corpo", [0.0, 0.060, 0.110], [0.320, 0.270, 0.200]).seca();
    p.brilho = 0.45;
    o.bola("cabeca", "cabeca", "pata", [0.0, 0.0, 0.120], [0.175, 0.150, 0.140]).seca();
    // Chifre de besouro-rinoceronte: sai do focinho, sobe e abre em dois na ponta.
    o.via("chifre", "cabeca", "chifre", &[[0.0, 0.040, 0.220], [0.0, 0.130, 0.400], [0.0, 0.330, 0.480]], &[[0.0, 0.082, 0.082], [0.6, 0.062, 0.062], [1.0, 0.050, 0.050]]).seca();
    o.via("forca", "cabeca", "chifre", &[[0.0, 0.310, 0.475], [0.075, 0.420, 0.480]], &[[0.0, 0.050, 0.050], [1.0, 0.0, 0.0]]).seca().par();
    o.via("esporao", "corpo", "chifre", &[[0.0, 0.250, 0.180], [0.0, 0.380, 0.300]], &[[0.0, 0.070, 0.070], [1.0, 0.0, 0.0]]).seca();
    o.olho("cabeca", [0.128, 0.045, 0.175], [0.74, 0.20, 0.64], [0.115, 0.075], "fera");
    patas_em_arco(&mut o, 3, 0.094, "pata", "");
    o.acoes(&[("idle", "respira"), ("walk", "marcha"), ("run", "corrida"), ("attack", "bote"), ("hurt", "dor"), ("death", "vira")]);
    o
}

pub fn verme() -> Obra {
    let mut o = Obra::nova("verme", "serpente");
    o.med(&[("comprimento", 1.9), ("gomos", 10.0), ("raio", 0.21), ("onda", 0.10), ("ondas", 0.7), ("pescoco", 0.66), ("pescoco_ang", 62.0), ("pescoco_curva", -10.0), ("cabeca", 1.0), ("cabeca_ang", 0.0), ("passada", 0.8)]);
    o.cores(&[("corpo", "#d08a72"), ("anel", "#a85a58"), ("beico", "#f0b89a"), ("boca", "#4a1830"), ("dentes", "branco")]);
    o.tubo("corpo", &gomos(10), "corpo", &[[0.0, 0.225, 0.215], [0.6, 0.215, 0.205], [0.92, 0.120, 0.120], [1.0, 0.060, 0.060]]).listras("anel", "", 0.5, [0.02, 1.0], 9.0, 0.30);
    o.tubo("pescoco", "pescoco1 pescoco2 pescoco3", "corpo", &[[0.0, 0.225, 0.215], [0.6, 0.225, 0.215], [1.0, 0.225, 0.220]]).listras("anel", "", 0.5, [0.0, 0.92], 4.0, 0.28);
    // A boca é um anel aberto para a frente, com o fundo escuro e dentes em volta.
    o.bola("beico", "cabeca", "beico", [0.0, 0.0, 0.050], [0.270, 0.260, 0.130]).seca();
    o.bola("goela", "cabeca", "boca", [0.0, 0.0, 0.130], [0.205, 0.195, 0.080]).seca();
    o.coroa("dentes", "cabeca", "dentes", 8, [0.0, 0.0, 0.185], [0.200, 0.190, 0.0], &[[0.0, 0.125, 0.052], [1.0, 0.125, 0.052]], [0.0, 180.0, 0.0]).seca();
    o.acoes(&[("idle", "respira"), ("walk", "rasteja"), ("attack", "bote"), ("hurt", "dor"), ("death", "tomba")]);
    o
}

pub fn caveira() -> Obra {
    let mut o = Obra::nova("caveira", "flutuante");
    o.med(&[("voo", 1.0), ("corpo", 0.0), ("cabeca", 1.0), ("saia", 0.62), ("saia_n", 4.0), ("balanco", 0.09)]);
    o.cores(&[("osso", "#ece2c8"), ("fogo", "#48b8f0"), ("fundo", "#2c2438"), ("olhos", "#7ae8ff"), ("sopro", "#58c8f0")]);
    o.bola("cranio", "cabeca", "osso", [0.0, 0.10, 0.0], [0.300, 0.270, 0.310]);
    o.bola("face", "cabeca", "osso", [0.0, -0.090, 0.130], [0.200, 0.140, 0.160]);
    o.bola("maca", "cabeca", "osso", [0.170, -0.040, 0.170], [0.090, 0.070, 0.090]).par();
    o.via("mandibula", "mandibula", "osso", &[[0.0, -0.215, 0.0], [0.0, -0.270, 0.230]], &[[0.0, 0.185, 0.070], [1.0, 0.130, 0.064]]).seca();
    o.bola("goela", "cabeca", "fundo", [0.0, -0.190, 0.090], [0.150, 0.060, 0.150]).seca();
    o.bola("orbita", "cabeca", "fundo", [0.142, 0.055, 0.222], [0.096, 0.102, 0.082]).seca().par();
    o.olho("cabeca", [0.148, 0.050, 0.262], [0.60, 0.05, 0.80], [0.090, 0.090], "brasa");
    o.risco("cabeca", "fundo", 0, &[[0.0, -0.020, 0.320], [0.0, -0.065, 0.330]]);
    for x in [0.045, 0.120] {
        o.risco("cabeca", "fundo", 0, &[[x, -0.150, 0.290 - x * 0.4], [x, -0.215, 0.285 - x * 0.4]]).espelha = true;
    }
    // Fogo que sai por trás e por cima, em línguas que ondulam.
    let p = o.tubo("fogo", "saia1 saia2 saia3 saia4", "fogo", &[[0.0, 0.16, 0.16], [0.35, 0.150, 0.150], [0.7, 0.085, 0.085], [1.0, 0.0, 0.0]]).seca();
    p.aceso = 0.6;
    for (n, x, a, b, c, r) in [
        ("lingua_a", 0.0, [0.0, 0.30, -0.02], [0.02, 0.50, -0.10], [-0.02, 0.74, -0.20], 0.120),
        ("lingua_b", 0.15, [0.0, 0.22, -0.08], [0.07, 0.40, -0.18], [0.04, 0.58, -0.30], 0.100),
        ("lingua_c", 0.0, [0.0, 0.12, -0.22], [0.02, 0.28, -0.40], [0.0, 0.46, -0.52], 0.120),
    ] {
        let q = |p: [f32; 3]| [p[0] + x, p[1], p[2]];
        let p = o.via(n, "cabeca", "fogo", &[q(a), q(b), q(c)], &[[0.0, r, r], [0.45, r * 0.72, r * 0.72], [1.0, 0.0, 0.0]]).seca();
        (p.aceso, p.mola, p.tremula, p.espelha) = (0.6, 0.5, 0.055, x > 0.0);
    }
    o.acoes(&[("idle", "flutua"), ("walk", "desliza"), ("attack", "investida"), ("cast", "conjura"), ("hurt", "dor"), ("death", "despenca")]);
    o
}

/// O corpo comum dos elementais: tronco, braços e mãos soltas, sem pernas.
fn elemental(nome: &str) -> Obra {
    let mut o = Obra::nova(nome, "flutuante");
    o.med(&[("voo", 0.56), ("corpo", 0.26), ("cabeca", 1.0), ("saia", 0.44), ("saia_n", 4.0), ("bracos", 0.50), ("braco_x", 0.27), ("ritmo", 0.9)]);
    o.acoes(&[("idle", "flutua"), ("walk", "desliza"), ("attack", "soco"), ("cast", "conjura"), ("hurt", "dor"), ("death", "dissolve")]);
    o
}

pub fn elemental_fogo() -> Obra {
    let mut o = elemental("elemental_fogo");
    o.med(&[("bracos", 0.48), ("braco_x", 0.25), ("orbita", 0.44), ("orbita_n", 3.0), ("orbita_y", 0.16)]);
    o.cores(&[("corpo", "#f0782c"), ("claro", "#ffd45a"), ("escuro", "#c43a2c"), ("olhos", "#eef6ff"), ("sopro", "#ff9a2c"), ("chifre", "#6a2a38"), ("espinho", "#ffd45a")]);
    let aceso = 0.55;
    let p = o.tubo("chama", "-saia4 -saia3 -saia2 -saia1 corpo", "corpo", &[[0.0, 0.0, 0.0], [0.22, 0.080, 0.075], [0.50, 0.165, 0.145], [0.80, 0.255, 0.205], [1.0, 0.165, 0.155]]);
    p.aceso = aceso;
    p.pelo("escuro", "", 0.5, [0.0, 0.34], 0.34).pelo("claro", "frente", 0.32, [0.40, 1.0], 0.18);
    let p = o.bola("cabeca", "cabeca", "corpo", [0.0, 0.070, 0.015], [0.155, 0.150, 0.150]);
    p.aceso = aceso;
    p.zona("claro", "frente", 0.34, [0.0, 0.80]);
    // Labaredas: cada uma é um cone curvo que ondula por conta própria.
    for (n, osso, cor, a, b, c, r) in [
        ("lingua_c", "cabeca", "corpo", [0.0, 0.12, -0.02], [0.035, 0.32, -0.05], [-0.030, 0.54, -0.10], 0.105),
        ("lingua_t", "cabeca", "escuro", [0.0, 0.02, -0.08], [-0.02, 0.20, -0.22], [0.030, 0.40, -0.30], 0.095),
        ("lingua_l", "cabeca", "corpo", [0.085, 0.08, 0.0], [0.165, 0.22, -0.03], [0.140, 0.38, -0.07], 0.075),
        ("ombro_l", "corpo", "corpo", [0.170, 0.17, 0.0], [0.290, 0.30, -0.03], [0.275, 0.45, -0.07], 0.085),
        ("costas", "corpo", "escuro", [0.0, 0.10, -0.14], [0.0, 0.24, -0.27], [0.020, 0.42, -0.36], 0.090),
        ("flanco_l", "saia1", "escuro", [0.150, -0.02, -0.02], [0.260, 0.04, -0.06], [0.300, 0.16, -0.10], 0.070),
        ("pulso_l", "mao_l", "corpo", [0.0, -0.06, 0.02], [0.060, 0.02, -0.08], [0.070, 0.13, -0.14], 0.060),
    ] {
        let p = o.via(n, osso, cor, &[a, b, c], &[[0.0, r, r], [0.45, r * 0.74, r * 0.74], [1.0, 0.0, 0.0]]);
        (p.aceso, p.mola, p.tremula, p.espelha) = (aceso, 0.4, 0.045, n.ends_with("_l"));
        p.nome = n.trim_end_matches("_l").into();
    }
    o.tubo("braco", "braco_l mao_l", "corpo", &[[0.0, 0.078, 0.078], [0.5, 0.054, 0.054], [0.85, 0.070, 0.070], [1.0, 0.050, 0.050]]).aceso = aceso;
    o.bola("punho", "-mao_l", "claro", [0.0, 0.0, 0.0], [0.088, 0.092, 0.092]).aceso = aceso;
    let p = o.pontas("dedos", "-mao_l", "claro", 3, &[[-0.045, -0.03, 0.04], [0.045, -0.03, 0.04]], &[[0.0, 0.13, 0.045], [1.0, 0.13, 0.045]], [-130.0, 0.0, 0.0]);
    (p.aceso, p.tremula) = (aceso, 0.020);
    for i in 1..=3 {
        let p = o.bola(&format!("brasa{i}"), &format!("orbita{i}"), "claro", [0.0, 0.10 * i as f32 - 0.2, 0.0], [0.028, 0.040, 0.028]).seca();
        (p.solta, p.fino, p.aceso) = (true, true, 0.8);
    }
    o.olho("cabeca", [0.074, 0.080, 0.118], [0.62, 0.05, 0.78], [0.066, 0.052], "fera");
    o.risco("cabeca", "escuro", -1, &[[-0.055, -0.034, 0.160], [-0.020, -0.014, 0.168], [0.020, -0.014, 0.168], [0.055, -0.034, 0.160]]);
    o
}

pub fn elemental_gelo() -> Obra {
    let mut o = elemental("elemental_gelo");
    o.med(&[("orbita", 0.50), ("orbita_n", 3.0), ("orbita_y", 0.02)]);
    o.cores(&[("corpo", "#7ac4e8"), ("claro", "#dff4fb"), ("escuro", "#3f78b4"), ("olhos", "#2f62dc"), ("sopro", "#a8e4f8"), ("chifre", "#dff4fb"), ("espinho", "#dff4fb")]);
    // Quina baixa: a bola vira cristal de faces.
    let gema = |o: &mut Obra, n: &str, osso: &str, cor: &str, c: [f32; 3], t: [f32; 3], g: [f32; 3]| {
        let p = o.bola(n, osso, cor, c, t).seca();
        (p.quina, p.gira, p.brilho, p.lustro) = (1.35, g, 0.35, if t[1] > 0.12 { 0.030 } else { 0.0 });
    };
    gema(&mut o, "tronco", "corpo", "corpo", [0.0, 0.090, 0.0], [0.285, 0.290, 0.220], [0.0; 3]);
    gema(&mut o, "cintura", "saia1", "escuro", [0.0, -0.080, 0.0], [0.170, 0.210, 0.150], [0.0; 3]);
    gema(&mut o, "ponta", "saia3", "corpo", [0.0, -0.050, 0.0], [0.115, 0.240, 0.105], [0.0; 3]);
    gema(&mut o, "cabeca", "cabeca", "claro", [0.0, 0.110, 0.010], [0.165, 0.200, 0.160], [0.0; 3]);
    for (n, x, y, z, a, h) in [("coroa_a", 0.0, 0.270, -0.02, 0.0, 0.130), ("coroa_b", 0.085, 0.235, -0.03, -26.0, 0.115)] {
        gema(&mut o, n, "cabeca", "corpo", [x, y, z], [0.050, h, 0.050], [-8.0, 0.0, a]);
        if x > 0.0 {
            o.0.partes.last_mut().expect("a gema").espelha = true;
        }
    }
    gema(&mut o, "ombro", "braco_l", "claro", [0.020, 0.0, 0.0], [0.120, 0.130, 0.115], [0.0, 0.0, -28.0]);
    gema(&mut o, "antebraco", "braco_l", "corpo", [0.050, -0.190, 0.020], [0.070, 0.130, 0.070], [0.0, 0.0, 14.0]);
    gema(&mut o, "punho", "mao_l", "escuro", [0.0, -0.110, 0.100], [0.105, 0.150, 0.105], [-42.0, 0.0, 0.0]);
    o.0.partes.last_mut().expect("o punho").solta = true;
    for i in 1..=3 {
        gema(&mut o, &format!("lasca{i}"), &format!("orbita{i}"), "claro", [0.0; 3], [0.045, 0.085, 0.045], [0.0, 0.0, 14.0]);
        o.0.partes.last_mut().expect("a lasca").solta = true;
    }
    o.olho("cabeca", [0.066, 0.100, 0.130], [0.40, 0.05, 0.92], [0.066, 0.044], "fera");
    o.acoes(&[("death", "desmorona")]);
    o
}

pub fn elemental_pedra() -> Obra {
    let mut o = elemental("elemental_pedra");
    o.med(&[("bracos", 0.56), ("braco_x", 0.33), ("saia", 0.34), ("saia_n", 3.0), ("orbita", 0.42), ("orbita_n", 4.0), ("orbita_y", -0.34), ("balanco", 0.035), ("ritmo", 0.75)]);
    o.cores(&[("corpo", "#8a8490"), ("escuro", "#5c5666"), ("musgo", "#6a9a4a"), ("runa", "#ffb03c"), ("olhos", "#ffc84a"), ("sopro", "#a89a94"), ("chifre", "#c8beb4"), ("espinho", "#c8beb4")]);
    let pedra = |o: &mut Obra, n: &str, osso: &str, cor: &str, c: [f32; 3], t: [f32; 3], g: [f32; 3]| {
        let p = o.bola(n, osso, cor, c, t).seca();
        (p.quina, p.gira) = (3.4, g);
    };
    pedra(&mut o, "peito", "corpo", "corpo", [0.0, 0.110, 0.0], [0.290, 0.225, 0.215], [4.0, 0.0, 3.0]);
    o.0.partes.last_mut().expect("o peito").zona("musgo", "cima", 0.24, [0.0, 1.0]);
    pedra(&mut o, "ventre", "saia1", "escuro", [0.0, -0.060, 0.0], [0.185, 0.150, 0.155], [0.0, 14.0, -5.0]);
    pedra(&mut o, "raiz", "saia2", "corpo", [0.0, -0.130, 0.0], [0.115, 0.105, 0.105], [0.0, 30.0, 8.0]);
    pedra(&mut o, "cabeca", "cabeca", "corpo", [0.0, 0.090, 0.040], [0.140, 0.120, 0.135], [0.0, 0.0, -3.0]);
    pedra(&mut o, "testa", "cabeca", "escuro", [0.0, 0.150, 0.075], [0.150, 0.050, 0.120], [0.0, 0.0, 0.0]);
    pedra(&mut o, "ombro", "braco_l", "corpo", [0.020, 0.010, 0.0], [0.150, 0.140, 0.145], [0.0, 10.0, -12.0]);
    o.0.partes.last_mut().expect("o ombro").zona("musgo", "cima", 0.20, [0.0, 1.0]);
    pedra(&mut o, "braco", "braco_l", "escuro", [0.050, -0.190, 0.010], [0.085, 0.100, 0.085], [0.0, 0.0, 8.0]);
    pedra(&mut o, "punho", "mao_l", "corpo", [0.0, -0.130, 0.110], [0.155, 0.140, 0.150], [-20.0, 0.0, 0.0]);
    o.0.partes.last_mut().expect("o punho").solta = true;
    for i in 1..=4 {
        pedra(&mut o, &format!("caco{i}"), &format!("orbita{i}"), "escuro", [0.0; 3], [0.055, 0.045, 0.055], [20.0 * i as f32, 0.0, 14.0]);
        o.0.partes.last_mut().expect("o caco").solta = true;
    }
    o.risco("corpo", "runa", 1, &[[0.0, 0.230, 0.215], [-0.070, 0.130, 0.215], [0.060, 0.080, 0.215], [0.0, -0.010, 0.210]]);
    o.risco("mao_l", "runa", 1, &[[-0.050, -0.100, 0.270], [0.050, -0.150, 0.270]]).espelha = true;
    o.olho("cabeca", [0.062, 0.082, 0.170], [0.30, 0.05, 0.95], [0.062, 0.044], "brasa");
    o.acoes(&[("death", "desmorona")]);
    o
}

pub fn cogumelo() -> Obra {
    let mut o = Obra::nova("cogumelo", "bipede");
    o.med(&[("dorso", 0.36), ("corpo", 0.40), ("postura", 88.0), ("quadril", 0.22), ("bitola", 0.14), ("pe", 0.07), ("jarrete", 0.0), ("pescoco", 0.04), ("pescoco_ang", 88.0), ("cabeca", 1.0), ("cabeca_ang", 0.0), ("bracos", 0.24), ("braco_x", 0.21), ("passada", 0.55), ("corrida", 1.0), ("ginga", 9.0), ("rosto", 0.72)]);
    o.cores(&[("corpo", "#f0e2c4"), ("chapeu", "#d8483c"), ("pinta", "#fbf4e6"), ("lamela", "#c8a888"), ("pe", "#c8966a"), ("olhos", "#241c28"), ("esporo", "#c8d84a")]);
    o.tubo("caule", "-ventre corpo", "corpo", &[[0.0, 0.215, 0.205], [0.4, 0.235, 0.225], [1.0, 0.180, 0.175]]);
    o.bola("lamela", "cabeca", "lamela", [0.0, 0.010, -0.010], [0.350, 0.070, 0.340]).seca();
    o.bola("chapeu", "cabeca", "chapeu", [0.0, 0.110, -0.030], [0.440, 0.250, 0.430]).seca().manchas("pinta", "", 1.0, 10, 0.080).zona("chapeu", "baixo", 0.36, [0.0, 0.42]);
    o.olho("corpo", [0.085, 0.030, 0.205], [0.30, 0.05, 0.95], [0.066, 0.100], "redondo");
    o.risco("corpo", "", -4, &[[-0.045, -0.060, 0.222], [0.0, -0.078, 0.226], [0.045, -0.060, 0.222]]);
    o.tubo("braco", "braco_l", "corpo", &[[0.0, 0.066, 0.066], [1.0, 0.052, 0.052]]);
    o.tubo("perna", "coxa_l canela_l pe_l", "corpo", &[[0.0, 0.090, 0.090], [1.0, 0.075, 0.075]]);
    o.bola("pe", "pata_l", "pe", [0.0, 0.055, 0.040], [0.095, 0.058, 0.125]).seca();
    o.acoes(&[("idle", "respira"), ("walk", "passo"), ("run", "corrida"), ("attack", "cabecada"), ("cast", "esporos"), ("hurt", "dor"), ("death", "tomba")]);
    o
}
