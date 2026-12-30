//! Receitas dos itens: cada nome do catálogo descrito em formas, em frações do tamanho do ícone. O item cabe
//! em um quadrado de lado 1 com o centro na origem; +Y para cima e +Z para quem olha.

use crate::criar::P3;
use crate::item::{faixa, macia, roda, Bancada, Feitio, Vulto, P2};
use pf_core::{color::{hex, oklch, oklch_to_rgb}, Res};
use std::f32::consts::TAU;

/// (nome, grupo, o que é). Cor e detalhe pedidos em `nome:cor:detalhe` trocam as duas primeiras cores.
pub const ITENS: [(&str, &str, &str); 160] = [
    ("espada", "arma", "espada de uma mão"),
    ("montante", "arma", "espadão de duas mãos"),
    ("katana", "arma", "katana"),
    ("adaga", "arma", "adaga"),
    ("adagas", "arma", "par de adagas cruzadas"),
    ("machado", "arma", "machado de uma lâmina"),
    ("machado_grande", "arma", "machado de duas lâminas"),
    ("cimitarra", "arma", "espada larga e curva"),
    ("florete", "arma", "espada fina com copo na guarda"),
    ("alabarda", "arma", "haste com lâmina de machado e ponta"),
    ("pistola", "arma", "pistola antiga; cor do cano e da coronha"),
    ("mosquete", "arma", "espingarda antiga; cor do cano e da coronha"),
    ("fuzil", "arma", "fuzil moderno com luneta"),
    ("gancho", "arma", "gancho de pirata"),
    ("martelo", "arma", "martelo de guerra"),
    ("maca", "arma", "maça de metal (a fruta é 'fruta')"),
    ("clava", "arma", "clava de madeira com pregos"),
    ("lanca", "arma", "lança"),
    ("tridente", "arma", "tridente"),
    ("foice", "arma", "foice comprida"),
    ("cajado", "arma", "cajado com cristal; cor do cristal e da madeira"),
    ("varinha", "arma", "varinha com estrela"),
    ("cetro", "arma", "cetro de ouro com gema; cor da gema e do metal"),
    ("arco", "arma", "arco com flecha"),
    ("besta", "arma", "besta com virote"),
    ("flecha", "arma", "flecha; cor das penas e da ponta"),
    ("picareta", "ferramenta", "picareta de mineiro"),
    ("pa", "ferramenta", "pá"),
    ("tocha", "ferramenta", "tocha acesa; cor do fogo e do cabo"),
    ("lanterna", "ferramenta", "lanterna acesa; cor do metal e da luz"),
    ("archote", "ferramenta", "o mesmo que a tocha"),
    ("bengala", "ferramenta", "bengala de castão"),
    ("vassoura", "ferramenta", "vassoura de palha"),
    ("chave_inglesa", "ferramenta", "chave de ferro"),
    ("vara_pesca", "ferramenta", "vara de pescar com boia e anzol"),
    ("alaude", "ferramenta", "alaúde; cor do tampo e do bojo"),
    ("vela", "ferramenta", "vela acesa no prato"),
    ("bomba", "ferramenta", "bomba com pavio aceso"),
    ("ampulheta", "ferramenta", "ampulheta; cor da areia e da madeira"),
    ("corda", "ferramenta", "rolo de corda"),
    ("escudo", "escudo", "escudo de cavaleiro, com cruz; cor do campo e da borda"),
    ("redondo", "escudo", "escudo redondo de madeira"),
    ("torre", "escudo", "escudo alto retangular"),
    ("elmo", "cabeca", "elmo aberto com protetor de nariz"),
    ("elmo_chifres", "cabeca", "elmo aberto com chifres"),
    ("elmo_fechado", "cabeca", "elmo que cobre o rosto, com pluma"),
    ("kabuto", "cabeca", "elmo de samurai com chifres de ouro"),
    ("elmo_crista", "cabeca", "elmo de legionário; cor do metal e da crista"),
    ("elmo_alado", "cabeca", "elmo com asas dos lados"),
    ("capacete_campanha", "cabeca", "capacete de soldado, de aba curta"),
    ("capacete_visor", "cabeca", "capacete de astronauta; cor do casco e do visor"),
    ("chapeu_bobo", "cabeca", "gorro de bobo com guizos; as duas cores"),
    ("oculos", "cabeca", "óculos de proteção; cor da lente e da tira"),
    ("mascara_corvo", "cabeca", "máscara de médico da peste"),
    ("chifres_touro", "cabeca", "chifres de touro"),
    ("chifres_dragao", "cabeca", "chifres de dragão"),
    ("chifres_carneiro", "cabeca", "chifres enrolados"),
    ("aureola", "cabeca", "auréola"),
    ("chapeu_mago", "cabeca", "chapéu pontudo de aba larga"),
    ("chapeu", "cabeca", "chapéu de aba, com fita e pena"),
    ("capuz", "cabeca", "capuz"),
    ("coroa", "cabeca", "coroa de pontas com pedras"),
    ("tiara", "cabeca", "tiara com pedra"),
    ("bandana", "cabeca", "bandana de bolinhas"),
    ("faixa_testa", "cabeca", "faixa de testa com as pontas soltas"),
    ("mascara", "cabeca", "pano que cobre nariz e boca"),
    ("tapa_olho", "cabeca", "tapa-olho"),
    ("chifres", "cabeca", "par de chifres"),
    ("camisa", "corpo", "camisa de manga comprida"),
    ("camiseta", "corpo", "camisa de manga curta"),
    ("regata", "corpo", "camisa sem manga"),
    ("tunica", "corpo", "túnica com barra e cinto"),
    ("robe", "corpo", "robe de mago"),
    ("vestido", "corpo", "vestido rodado"),
    ("sobretudo", "corpo", "casaco comprido aberto"),
    ("colete", "corpo", "colete com camisa por baixo"),
    ("cota", "corpo", "cota de malha"),
    ("couraca", "corpo", "peitoral de placas"),
    ("armadura_couro", "corpo", "peitoral de couro com saiote"),
    ("escamas", "corpo", "peitoral de escamas"),
    ("tabardo", "corpo", "tabardo com cruz"),
    ("avental", "corpo", "avental de trabalho"),
    ("gola_pele", "corpo", "gola de pele com broche"),
    ("cachecol", "corpo", "cachecol listrado"),
    ("gola_alta", "corpo", "gola em pé, de vampiro; cor de fora e do forro"),
    ("ombreiras", "corpo", "ombreira de placas"),
    ("ombreiras_couro", "corpo", "ombreira de couro"),
    ("ombreiras_espinho", "corpo", "ombreira com espinhos"),
    ("bracadeiras", "maos", "par de braçadeiras de couro"),
    ("luvas", "maos", "par de luvas"),
    ("manoplas", "maos", "par de luvas de metal"),
    ("calca", "pernas", "calça"),
    ("calcao", "pernas", "calção"),
    ("saia", "pernas", "saia pregueada"),
    ("grevas", "pernas", "par de grevas de metal"),
    ("botas", "pes", "bota de couro com fivela"),
    ("botas_altas", "pes", "bota de cano comprido"),
    ("botas_metal", "pes", "bota de placas"),
    ("sapatos", "pes", "par de sapatos"),
    ("cinto", "acessorio", "cinto com fivela"),
    ("faixa", "acessorio", "faixa de pano com nó"),
    ("tiras", "acessorio", "laço de fita com as pontas soltas"),
    ("trapo", "acessorio", "pano rasgado preso por corda"),
    ("bolsa", "acessorio", "bolsa a tiracolo"),
    ("capa", "costas", "capa com broche"),
    ("capa_curta", "costas", "capa até a cintura"),
    ("mochila", "costas", "mochila"),
    ("aljava", "costas", "aljava com flechas"),
    ("asas", "costas", "asas de morcego"),
    ("asas_pena", "costas", "asas de anjo"),
    ("asas_fada", "costas", "asas de fada"),
    ("anel", "acessorio", "anel com pedra; cor da pedra e do metal"),
    ("amuleto", "acessorio", "colar com pedra; cor da pedra e do metal"),
    ("pocao", "consumivel", "frasco redondo; a cor é a do líquido"),
    ("pocao_vida", "consumivel", "poção vermelha com coração"),
    ("pocao_mana", "consumivel", "poção azul em frasco cônico, com estrela"),
    ("frasco", "consumivel", "frasco cônico; a cor é a do líquido"),
    ("veneno", "consumivel", "frasco verde com caveira"),
    ("garrafa", "consumivel", "garrafa de vinho com rótulo"),
    ("caneca", "consumivel", "caneca de cerveja com espuma"),
    ("pao", "consumivel", "pão"),
    ("carne", "consumivel", "coxa de carne assada com osso"),
    ("fruta", "consumivel", "maçã"),
    ("queijo", "consumivel", "fatia de queijo"),
    ("peixe", "consumivel", "peixe; cor do dorso e da barriga"),
    ("ovo", "consumivel", "ovo pintado"),
    ("cogumelo", "consumivel", "cogumelo de chapéu pintado"),
    ("erva", "consumivel", "ramo de erva"),
    ("flor", "consumivel", "flor; cor das pétalas e do miolo"),
    ("chave", "tesouro", "chave antiga; com detalhe ganha uma pedra"),
    ("moeda", "tesouro", "moeda; detalhe = coroa, estrela, coracao ou caveira"),
    ("moedas", "tesouro", "pilhas de moedas"),
    ("saco_moedas", "tesouro", "saco de moedas"),
    ("bau", "tesouro", "baú; cor da madeira e das cintas"),
    ("calice", "tesouro", "cálice; cor do metal e da pedra"),
    ("gema", "tesouro", "gema lapidada"),
    ("perola", "tesouro", "pérola na concha"),
    ("cristal", "material", "cristais em ponta"),
    ("lingote", "material", "barras de metal"),
    ("minerio", "material", "pedra com veios; a cor é a do metal"),
    ("pedra", "material", "pedra"),
    ("carvao", "material", "carvão"),
    ("madeira", "material", "toras de madeira"),
    ("osso", "material", "osso"),
    ("caveira", "material", "caveira"),
    ("pena", "material", "pena"),
    ("couro", "material", "couro de animal"),
    ("tecido", "material", "rolo de tecido"),
    ("livro", "saber", "livro de capa dura; cor da capa e do metal"),
    ("pergaminho", "saber", "pergaminho aberto com lacre"),
    ("mapa", "saber", "mapa do tesouro"),
    ("carta", "saber", "carta lacrada"),
    ("runa", "saber", "pedra com runa acesa; a cor é a da runa"),
    ("coracao", "simbolo", "coração de vida"),
    ("estrela", "simbolo", "estrela"),
    ("raio", "simbolo", "raio"),
    ("fogo", "simbolo", "chama; a cor é a do fogo"),
    ("gota", "simbolo", "gota de água"),
    ("gelo", "simbolo", "floco de gelo"),
    ("folha", "simbolo", "folha"),
];

/// Contorno de coração com meia largura `r`, centrado em `c`.
pub(crate) fn coracao(c: P2, r: f32) -> Vec<P2> {
    (0..48).map(|i| { let t = i as f32 / 48.0 * TAU; [c[0] + r * t.sin().powi(3), c[1] + r / 16.0 * (13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos()) + r * 0.12] }).collect()
}
pub(crate) fn estrela(c: P2, n: usize, r: f32, dentro: f32) -> Vec<P2> {
    (0..n * 2).map(|i| { let (s, k) = (i as f32 / (n * 2) as f32 * TAU).sin_cos(); let r = if i % 2 == 0 { r } else { r * dentro }; [c[0] + s * r, c[1] + k * r] }).collect()
}
/// Retângulo de cantos cortados.
pub(crate) fn placa(c: P2, l: f32, a: f32, q: f32) -> Vec<P2> {
    [[-l, -a + q], [-l + q, -a], [l - q, -a], [l, -a + q], [l, a - q], [l - q, a], [-l + q, a], [-l, a - q]].iter().map(|p| [c[0] + p[0], c[1] + p[1]]).collect()
}
pub(crate) fn escala(l: &[P2], kx: f32, ky: f32, d: P2) -> Vec<P2> {
    l.iter().map(|p| [p[0] * kx + d[0], p[1] * ky + d[1]]).collect()
}
pub(crate) fn coroa(c: P2, l: f32, a: f32) -> Vec<P2> {
    [[-1.0, -1.0], [1.0, -1.0], [1.15, 0.75], [0.52, 0.0], [0.0, 1.0], [-0.52, 0.0], [-1.15, 0.75]].iter().map(|p| [c[0] + p[0] * l, c[1] + p[1] * a]).collect()
}
fn cruz(c: P2, l: f32, a: f32, g: f32) -> Vec<P2> {
    [[-g, -a], [g, -a], [g, a - l], [l, a - l], [l, a - l + 2.0 * g], [g, a - l + 2.0 * g], [g, a], [-g, a], [-g, a - l + 2.0 * g], [-l, a - l + 2.0 * g], [-l, a - l], [-g, a - l]].iter().map(|p| [c[0] + p[0], c[1] + p[1]]).collect()
}
/// Elmo, espadas e afins: cabo de arma branca com guarda e pomo.
fn cabo(b: &mut Bancada, couro: &str, ouro: &str, y: f32, tam: f32, guarda: f32) {
    b.via("guarda", ouro, &[[-guarda, y + 0.035, 0.0], [-guarda * 0.5, y - 0.005, 0.0], [guarda * 0.5, y - 0.005, 0.0], [guarda, y + 0.035, 0.0]], &[[0.0, 0.048, 0.05], [0.5, 0.042, 0.055], [1.0, 0.048, 0.05]], 0.9).tampa = [1.0, 1.0];
    b.via("punho", couro, &[[0.0, y - 0.03, 0.0], [0.0, y - 0.03 - tam, 0.0]], &[[0.0, 0.04, 0.04], [1.0, 0.044, 0.044]], 0.9);
    let n = (tam / 0.075) as i32;
    for i in 0..n {
        let h = y - 0.065 - i as f32 * 0.075;
        b.risco(&[[-0.05, h - 0.02, 0.05], [0.05, h + 0.02, 0.05]], -1, 32);
    }
    b.bola("pomo", ouro, [0.0, y - 0.07 - tam, 0.0], [0.06, 0.06, 0.06]);
}
fn lamina(b: &mut Bancada, metal: &str, y: f32, comp: f32, larg: f32, ponta: f32) {
    b.figura("lamina", metal, &[vec![[-larg, y], [larg, y], [larg * 0.92, y + comp - ponta], [0.0, y + comp], [-larg * 0.92, y + comp - ponta]]], 0.0, Vulto::Quilha(0.55)).tom = 0.10;
}
/// Fogo de pé sobre `c`; `gira` desfaz a inclinação de quem o segura (o fogo sobe sempre).
pub(crate) fn chama(b: &mut Bancada, c: P2, k: f32, gira: f32, cor: &str) -> Res<()> {
    let (f, m, n) = if cor.is_empty() {
        (b.cor("", "laranja", false)?, b.cor("", "amarelo", false)?, b.cor("", "creme", false)?)
    } else {
        // Fogo de outra cor também clareia para dentro, até quase branco.
        let [l, viva, h] = oklch(crate::criar::cor(cor)?);
        let dentro = [oklch_to_rgb((l + 0.18).min(0.90), viva * 0.85, h), oklch_to_rgb(0.96, viva * 0.22, h)].map(|c| hex(c));
        (b.cor(cor, "", false)?, b.cor(&dentro[0], "", false)?, b.cor(&dentro[1], "", false)?)
    };
    let forma: &[P2] = &[[0.05, 0.98], [0.30, 0.52], [0.42, 0.40], [0.46, 0.10], [0.30, -0.18], [0.0, -0.26], [-0.32, -0.16], [-0.46, 0.14], [-0.38, 0.46], [-0.20, 0.36], [-0.10, 0.66]];
    let (s, q) = gira.to_radians().sin_cos();
    let em = |l: Vec<P2>| macia(&l.iter().map(|p| [c[0] + p[0] * q - p[1] * s, c[1] + p[0] * s + p[1] * q]).collect::<Vec<_>>());
    b.figura("chama", &f, &[em(escala(forma, k, k, [0.0, 0.0]))], 0.0, Vulto::Chapa(0.05, 0.10)).tom = 0.10;
    b.figura("miolo", &m, &[em(escala(forma, k * 0.60, k * 0.58, [0.01, -0.05 * k]))], 0.05, Vulto::Chapa(0.03, 0.08)).tom = 0.12;
    b.figura("brasa", &n, &[em(escala(forma, k * 0.28, k * 0.28, [0.0, -0.10 * k]))], 0.08, Vulto::Chapa(0.02, 0.06)).tom = 0.2;
    Ok(())
}
/// Pedra de faces planas em volta de `c`: icosaedro com os cantos fora do lugar.
pub(crate) fn rocha(b: &mut Bancada, nome: &str, rampa: &str, c: P3, r: P3, semente: u32, liso: f32) {
    let f = (1.0 + 5f32.sqrt()) / 2.0;
    let v: Vec<P3> = [[-1.0, f, 0.0], [1.0, f, 0.0], [-1.0, -f, 0.0], [1.0, -f, 0.0], [0.0, -1.0, f], [0.0, 1.0, f], [0.0, -1.0, -f], [0.0, 1.0, -f], [f, 0.0, -1.0], [f, 0.0, 1.0], [-f, 0.0, -1.0], [-f, 0.0, 1.0]]
        .iter()
        .enumerate()
        .map(|(i, p): (usize, &P3)| {
            let k = 0.80 + 0.34 * pf_core::dither::hash(i as i32, 7, semente);
            let n = (1.0 + f * f).sqrt();
            [c[0] + p[0] / n * r[0] * k, c[1] + p[1] / n * r[1] * k, c[2] + p[2] / n * r[2] * k]
        })
        .collect();
    let faces: Vec<(Vec<P3>, f32)> = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]].iter().map(|t: &[usize; 3]| (t.iter().map(|&i| v[i]).collect(), 0.0)).collect();
    b.facetas(nome, rampa, &faces, liso);
}
/// Prisma de seis lados com ponta, de `a` até `c`: cristal.
pub(crate) fn prisma(b: &mut Bancada, nome: &str, rampa: &str, base: P2, topo: P2, r: f32, z: f32) {
    let (dx, dy) = (topo[0] - base[0], topo[1] - base[1]);
    let l = (dx * dx + dy * dy).sqrt();
    let (dx, dy) = (dx / l, dy / l);
    let anel = |t: f32, r: f32| -> Vec<P3> { (0..6).map(|i| { let (s, k) = ((i as f32 + 0.5) / 6.0 * TAU).sin_cos(); [base[0] + dx * t + dy * s * r, base[1] + dy * t - dx * s * r, z + k * r] }).collect() };
    let (p, q, t) = (anel(0.0, r * 0.86), anel(l - r * 1.5, r), [topo[0], topo[1], z]);
    let mut f = vec![];
    for i in 0..6 {
        let j = (i + 1) % 6;
        // Cada face com o seu tom: clara de um lado, escura do outro.
        let tom = [-0.30, -0.12, 0.10, 0.20, 0.02, -0.18][(i + 5) % 6];
        f.push((vec![p[i], p[j], q[j], q[i]], tom));
        f.push((vec![q[i], q[j], t], tom + 0.12));
    }
    b.facetas(nome, rampa, &f, 0.75);
}
/// Gema de oito lados vista de frente, com a mesa em cima.
pub(crate) fn lapidada(b: &mut Bancada, nome: &str, rampa: &str, c: P3, r: f32) {
    let anel = |k: f32, y: f32| -> Vec<P3> { (0..8).map(|i| { let (s, q) = ((i as f32 + 0.5) / 8.0 * TAU).sin_cos(); [c[0] + s * r * k, c[1] + y * r, c[2] + q * r * k] }).collect() };
    let (mesa, cinta, ponta) = (anel(0.60, 0.62), anel(1.0, 0.18), [c[0], c[1] - 0.96 * r, c[2]]);
    let mut f = vec![(mesa.clone(), 0.15)];
    // Vizinhas nunca no mesmo tom, mais claras do lado da luz e com uma face acesa no meio da sombra: é o que
    // faz a pedra brilhar. A face 7 olha para a frente; 6 e 5 ficam à esquerda, 0 e 1 à direita.
    let coroa = [-0.05, -0.42, -0.25, 0.0, 0.0, -0.22, -0.04, -0.24];
    let fundo = [-0.12, -0.32, -0.30, 0.0, 0.0, -0.10, 0.10, -0.31];
    for i in 0..8 {
        let j = (i + 1) % 8;
        f.push((vec![mesa[i], mesa[j], cinta[j], cinta[i]], coroa[i]));
        f.push((vec![cinta[i], cinta[j], ponta], fundo[i]));
    }
    b.facetas(nome, rampa, &f, 0.9);
}

/// Monta o item na bancada e diz como olhar para ele.
pub(crate) fn receita(b: &mut Bancada, nome: &str, c: &str, d: &str) -> Res<Feitio> {
    let f = |olhar: P3, chave: &[&str]| Feitio { olhar, chave: chave.iter().map(|s| s.to_string()).collect(), furo: false };
    let deitada = [0.0, 0.0, -45.0];
    Ok(match nome {
        // ---------------------------------------------------------------- armas
        "espada" | "montante" | "adaga" => {
            let (m, o, k) = (b.cor(c, "aco", true)?, b.cor(d, "ouro", true)?, b.cor("", "couro", false)?);
            let (y, comp, larg, tam, g) = match nome { "montante" => (-0.10, 0.80, 0.085, 0.26, 0.22), "adaga" => (-0.06, 0.44, 0.075, 0.17, 0.15), _ => (-0.15, 0.74, 0.072, 0.17, 0.19) };
            lamina(b, &m, y, comp, larg, larg * 1.9);
            b.risco(&[[0.0, y + 0.06, 0.06], [0.0, y + comp * 0.66, 0.06]], -1, 40);
            cabo(b, &k, &o, y, tam, g);
            f(deitada, &["lamina", "guarda", "punho"])
        }
        "katana" => {
            let (m, o, k) = (b.cor(c, "aco", true)?, b.cor(d, "ouro", true)?, b.cor("", "azul_escuro", false)?);
            b.figura("lamina", &m, &[faixa(&[([0.0, -0.14], 0.050), ([-0.012, 0.10], 0.050), ([-0.05, 0.36], 0.046), ([-0.11, 0.56], 0.036), ([-0.165, 0.66], 0.002)])], 0.0, Vulto::Quilha(0.5)).tom = 0.14;
            b.via("guarda", &o, &[[0.0, -0.185, 0.0], [0.0, -0.125, 0.0]], &[[0.0, 0.13, 0.12], [1.0, 0.13, 0.12]], 1.6);
            b.via("punho", &k, &[[0.0, -0.17, 0.0], [0.01, -0.34, 0.0], [0.035, -0.50, 0.0]], &[[0.0, 0.042, 0.042], [1.0, 0.044, 0.044]], 0.9);
            for i in 0..4 {
                let y = -0.22 - i as f32 * 0.075;
                b.risco(&[[0.0, y, 0.05], [0.02, y - 0.02, 0.05]], 2, 28);
            }
            b.bola("pomo", &o, [0.037, -0.51, 0.0], [0.05, 0.035, 0.05]);
            f(deitada, &["lamina", "guarda", "punho"])
        }
        "adagas" => {
            let (m, o, k) = (b.cor(c, "aco", true)?, b.cor(d, "ouro", true)?, b.cor("", "couro", false)?);
            for (s, z) in [(-1.0f32, -0.05f32), (1.0, 0.07)] {
                let g = 40.0 * s;
                let (sn, cs) = (g.to_radians()).sin_cos();
                let em = |x: f32, y: f32| -> P2 { [x * cs - y * sn, x * sn + y * cs] };
                let l = 0.075;
                b.figura("lamina", &m, &[[[-l, -0.02], [l, -0.02], [l * 0.9, 0.34], [0.0, 0.52], [-l * 0.9, 0.34]].iter().map(|p| em(p[0], p[1])).collect::<Vec<P2>>()], z, Vulto::Vinco(0.5)).tom = 0.10;
                let p = |x: f32, y: f32| { let q = em(x, y); [q[0], q[1], z] };
                b.via("guarda", &o, &[p(-0.15, -0.03), p(0.15, -0.03)], &[[0.0, 0.045, 0.05], [1.0, 0.045, 0.05]], 0.9).tampa = [1.0, 1.0];
                b.via("punho", &k, &[p(0.0, -0.05), p(0.0, -0.24)], &[[0.0, 0.04, 0.04], [1.0, 0.044, 0.044]], 0.9);
                let q = em(0.0, -0.27);
                b.bola("pomo", &o, [q[0], q[1], z], [0.055, 0.055, 0.055]);
            }
            f([0.0; 3], &["lamina", "guarda", "punho"])
        }
        "machado" | "machado_grande" => {
            let (m, o, w, k) = (b.cor(c, "aco", true)?, b.cor(d, "ouro", true)?, b.cor("", "madeira", false)?, b.cor("", "couro", false)?);
            let grande = nome == "machado_grande";
            b.via("cabo", &w, &[[0.0, -0.52, 0.0], [0.0, if grande { 0.52 } else { 0.48 }, 0.0]], &[[0.0, 0.036, 0.036], [1.0, 0.036, 0.036]], 0.9);
            let lado: &[P2] = &[[-0.03, 0.39], [-0.12, 0.37], [-0.22, 0.44], [-0.33, 0.52], [-0.39, 0.38], [-0.41, 0.26], [-0.39, 0.14], [-0.33, 0.0], [-0.22, 0.08], [-0.12, 0.15], [-0.03, 0.13]];
            let fio: &[P2] = &[[-0.33, 0.53], [-0.41, 0.39], [-0.435, 0.26], [-0.41, 0.13], [-0.33, -0.01], [-0.285, 0.09], [-0.325, 0.26], [-0.285, 0.43]];
            for s in if grande { vec![1.0f32, -1.0] } else { vec![1.0f32] } {
                b.figura("lamina", &m, &[escala(lado, s, 1.0, [0.0, 0.0])], 0.0, Vulto::Chapa(0.05, 0.12)).tom = -0.16;
                b.figura("fio", &m, &[escala(fio, s, 1.0, [0.0, 0.0])], 0.06, Vulto::Chapa(0.02, 0.03)).tom = 0.20;
            }
            if grande {
                b.via("ponta", &m, &[[0.0, 0.46, 0.0], [0.0, 0.62, 0.0]], &[[0.0, 0.05, 0.05], [1.0, 0.004, 0.004]], 0.3).tom = 0.1;
            } else {
                b.figura("costas", &m, &[vec![[0.03, 0.36], [0.17, 0.30], [0.17, 0.22], [0.03, 0.16]]], 0.0, Vulto::Chapa(0.04, 0.05));
            }
            b.caixa("anel", &o, [0.0, 0.26, 0.0], [0.055, 0.15, 0.07]);
            b.via("punho", &k, &[[0.0, -0.52, 0.0], [0.0, -0.28, 0.0]], &[[0.0, 0.046, 0.046], [1.0, 0.044, 0.044]], 1.0);
            for i in 0..3 {
                let y = -0.33 - i as f32 * 0.075;
                b.risco(&[[-0.05, y - 0.02, 0.06], [0.05, y + 0.02, 0.06]], -1, 32);
            }
            f(deitada, &["lamina", "cabo", "fio"])
        }
        "martelo" => {
            let (m, o, w, k) = (b.cor(c, "aco", true)?, b.cor(d, "ouro", true)?, b.cor("", "madeira", false)?, b.cor("", "couro", false)?);
            b.via("cabo", &w, &[[0.0, -0.56, 0.0], [0.0, 0.42, 0.0]], &[[0.0, 0.04, 0.04], [1.0, 0.04, 0.04]], 0.9);
            b.via("punho", &k, &[[0.0, -0.58, 0.0], [0.0, -0.32, 0.0]], &[[0.0, 0.052, 0.052], [1.0, 0.05, 0.05]], 1.0);
            let q = b.caixa("cabeca", &m, [0.0, 0.32, 0.0], [0.25, 0.15, 0.15]);
            (q.quina, q.tom) = (6.0, 0.04);
            for x in [-0.235f32, 0.235] {
                let q = b.caixa("face", &m, [x, 0.32, 0.0], [0.045, 0.18, 0.18]);
                (q.quina, q.tom) = (6.0, 0.12);
            }
            b.caixa("faixa", &o, [0.0, 0.32, 0.0], [0.055, 0.165, 0.165]).quina = 6.0;
            f([0.0, 0.0, -40.0], &["cabeca", "cabo", "faixa"])
        }
        "maca" => {
            let (m, o, k) = (b.cor(c, "aco", true)?, b.cor(d, "ouro", true)?, b.cor("", "couro", false)?);
            b.via("cabo", &m, &[[0.0, -0.40, 0.0], [0.0, 0.20, 0.0]], &[[0.0, 0.035, 0.035], [1.0, 0.035, 0.035]], 0.9).tom = -0.08;
            b.via("punho", &k, &[[0.0, -0.54, 0.0], [0.0, -0.28, 0.0]], &[[0.0, 0.048, 0.048], [1.0, 0.045, 0.045]], 1.0);
            // Bola de cravos: o contorno com pontas é o que diz "maça" em qualquer giro e a poucos pixels.
            b.bola("cabeca", &m, [0.0, 0.33, 0.0], [0.165, 0.165, 0.165]);
            let mut cravo = |v: P3| {
                let n = 1.0 / (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                let em = |r: f32| [v[0] * n * r, 0.33 + v[1] * n * r, v[2] * n * r];
                b.via("cravo", &m, &[em(0.13), em(0.285)], &[[0.0, 0.058, 0.058], [1.0, 0.006, 0.006]], 0.4).tom = 0.14;
            };
            for s in [1.0f32, -1.0] {
                cravo([s, 0.0, 0.0]);
                cravo([0.0, 0.0, s]);
                for (x, z) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                    cravo([x * 0.75, s, z * 0.75]);
                }
            }
            cravo([0.0, 1.0, 0.0]);
            b.bola("anel", &o, [0.0, 0.14, 0.0], [0.070, 0.035, 0.070]);
            b.bola("pomo", &o, [0.0, -0.56, 0.0], [0.06, 0.05, 0.06]);
            f(deitada, &["cabeca", "cravo", "punho"])
        }
        "clava" => {
            let (w, m) = (b.cor(c, "madeira", false)?, b.cor(d, "aco", true)?);
            b.via("clava", &w, &[[0.0, -0.52, 0.0], [0.01, -0.10, 0.0], [0.0, 0.50, 0.0]], &[[0.0, 0.055, 0.055], [0.35, 0.065, 0.065], [0.75, 0.145, 0.145], [1.0, 0.13, 0.13]], 1.0).tampa = [0.6, 0.7];
            b.risco(&[[-0.02, -0.10, 0.08], [-0.05, 0.16, 0.13], [-0.04, 0.34, 0.15]], -1, 24);
            b.risco(&[[0.05, 0.10, 0.13], [0.07, 0.30, 0.14]], -1, 32);
            for (x, y, z) in [(-0.13f32, 0.20f32, 0.05f32), (0.13, 0.30, 0.03), (-0.12, 0.40, 0.03), (0.02, 0.24, 0.13), (0.10, 0.12, 0.06), (0.0, 0.42, 0.12)] {
                b.via("prego", &m, &[[x * 0.8, y, z * 0.8], [x * 1.75, y + 0.02, z * 1.75]], &[[0.0, 0.035, 0.035], [1.0, 0.006, 0.006]], 0.5).tom = 0.15;
            }
            for y in [-0.46f32, -0.39, -0.32] {
                b.risco(&[[-0.06, y - 0.01, 0.06], [0.06, y + 0.02, 0.06]], -1, 28);
            }
            f(deitada, &["clava", "prego"])
        }
        "lanca" | "tridente" => {
            let (m, o, w) = (b.cor(c, "aco", true)?, b.cor(d, "ouro", true)?, b.cor("", "madeira", false)?);
            b.via("cabo", &w, &[[0.0, -0.66, 0.0], [0.0, 0.32, 0.0]], &[[0.0, 0.034, 0.034], [1.0, 0.034, 0.034]], 0.95);
            if nome == "lanca" {
                b.figura("ponta", &m, &[vec![[-0.03, 0.30], [-0.10, 0.42], [-0.08, 0.50], [0.0, 0.70], [0.08, 0.50], [0.10, 0.42], [0.03, 0.30]]], 0.0, Vulto::Quilha(0.7)).tom = 0.08;
                let v = b.cor("", "vermelho", false)?;
                b.figura("fita", &v, &[vec![[-0.02, 0.24], [-0.15, 0.16], [-0.10, 0.12], [-0.14, 0.02], [-0.01, 0.14]], vec![[0.02, 0.24], [0.14, 0.18], [0.10, 0.12], [0.11, 0.05], [0.01, 0.14]]], 0.02, Vulto::Chapa(0.03, 0.04));
            } else {
                b.figura("ponta", &m, &[vec![[-0.035, 0.24], [0.035, 0.24], [0.035, 0.36], [0.15, 0.36], [0.15, 0.50], [0.10, 0.48], [0.18, 0.66], [0.26, 0.48], [0.21, 0.50], [0.21, 0.30], [0.03, 0.29], [-0.03, 0.29], [-0.21, 0.30], [-0.21, 0.50], [-0.26, 0.48], [-0.18, 0.66], [-0.10, 0.48], [-0.15, 0.50], [-0.15, 0.36], [-0.03, 0.36], [-0.03, 0.56], [-0.08, 0.54], [0.0, 0.72], [0.08, 0.54], [0.03, 0.56], [0.03, 0.36], [-0.035, 0.36]]], 0.0, Vulto::Chapa(0.05, 0.04)).tom = 0.10;
            }
            b.bola("anel", &o, [0.0, 0.27, 0.0], [0.06, 0.05, 0.06]);
            b.bola("pomo", &o, [0.0, -0.66, 0.0], [0.045, 0.045, 0.045]);
            f(deitada, &["ponta", "cabo"])
        }
        "foice" => {
            let (m, o, w) = (b.cor(c, "aco", true)?, b.cor(d, "ouro", true)?, b.cor("", "madeira", false)?);
            b.via("cabo", &w, &[[0.0, -0.62, 0.0], [0.03, 0.42, 0.0]], &[[0.0, 0.034, 0.034], [1.0, 0.034, 0.034]], 0.95);
            b.figura("lamina", &m, &[faixa(&[([0.10, 0.46], 0.035), ([-0.14, 0.47], 0.075), ([-0.36, 0.36], 0.070), ([-0.50, 0.16], 0.040), ([-0.56, 0.0], 0.003)])], 0.0, Vulto::Vinco(0.6)).tom = 0.06;
            b.bola("anel", &o, [0.035, 0.40, 0.0], [0.06, 0.075, 0.06]);
            b.via("pega", &w, &[[0.0, -0.12, 0.02], [0.15, -0.10, 0.06]], &[[0.0, 0.03, 0.03], [1.0, 0.03, 0.03]], 0.8).tampa = [1.0, 1.0];
            f([0.0, 0.0, -38.0], &["lamina", "cabo"])
        }
        "cajado" => {
            let (g, w, o) = (b.cor(c, "azul_claro", false)?, b.cor(d, "madeira", false)?, b.cor("", "ouro", true)?);
            b.via("cabo", &w, &[[0.0, -0.66, 0.0], [0.015, -0.20, 0.0], [0.0, 0.26, 0.0]], &[[0.0, 0.034, 0.034], [1.0, 0.042, 0.042]], 0.95);
            for s in [1.0f32, -1.0] {
                b.via("garra", &w, &[[0.0, 0.22, 0.0], [s * 0.13, 0.32, 0.0], [s * 0.17, 0.46, 0.0], [s * 0.08, 0.60, 0.0]], &[[0.0, 0.045, 0.045], [0.6, 0.038, 0.038], [1.0, 0.014, 0.014]], 0.7).tampa = [1.0, 1.0];
            }
            b.bola("cristal", &g, [0.0, 0.43, 0.02], [0.115, 0.115, 0.115]).tom = 0.08;
            b.brilho([-0.05, 0.48, 0.13], [0.03, 0.03], 0.0);
            b.bola("anel", &o, [0.0, 0.22, 0.0], [0.062, 0.035, 0.062]);
            f(deitada, &["cristal", "cabo", "garra"])
        }
        "varinha" => {
            let (e, w, o) = (b.cor(c, "amarelo", false)?, b.cor(d, "marrom_escuro", false)?, b.cor("", "ouro", true)?);
            b.via("haste", &w, &[[0.0, -0.56, 0.0], [0.0, 0.26, 0.0]], &[[0.0, 0.05, 0.05], [1.0, 0.034, 0.034]], 0.95);
            b.figura("estrela", &e, &[estrela([0.0, 0.36], 5, 0.24, 0.46)], 0.0, Vulto::Vinco(0.8)).tom = 0.10;
            b.bola("anel", &o, [0.0, -0.30, 0.0], [0.065, 0.03, 0.065]);
            b.bola("pomo", &o, [0.0, -0.57, 0.0], [0.06, 0.05, 0.06]);
            f([0.0, 0.0, -40.0], &["estrela", "haste"])
        }
        "cetro" => {
            let (g, o) = (b.cor(c, "vermelho", false)?, b.cor(d, "ouro", true)?);
            b.via("haste", &o, &[[0.0, -0.58, 0.0], [0.0, 0.16, 0.0]], &[[0.0, 0.042, 0.042], [1.0, 0.042, 0.042]], 0.95);
            for y in [-0.42f32, -0.10] {
                b.bola("anel", &o, [0.0, y, 0.0], [0.075, 0.035, 0.075]).tom = 0.05;
            }
            b.bola("pe", &o, [0.0, -0.60, 0.0], [0.075, 0.07, 0.075]);
            // Copa aberta em três folhas segurando a pedra.
            for s in [1.0f32, -1.0] {
                b.via("folha", &o, &[[0.0, 0.14, 0.0], [s * 0.15, 0.24, 0.0], [s * 0.19, 0.40, 0.0], [s * 0.12, 0.54, 0.0]], &[[0.0, 0.05, 0.05], [0.6, 0.045, 0.045], [1.0, 0.012, 0.012]], 0.7).tampa = [1.0, 1.0];
            }
            lapidada(b, "gema", &g, [0.0, 0.40, 0.04], 0.145);
            b.bola("ponta", &o, [0.0, 0.60, 0.0], [0.045, 0.06, 0.045]).tom = 0.08;
            f([0.0, 0.0, -40.0], &["gema", "haste", "folha"])
        }
        "arco" => {
            let (w, o, m, v, l) = (b.cor(c, "madeira", false)?, b.cor(d, "ouro", true)?, b.cor("", "aco", true)?, b.cor("", "vermelho", false)?, b.cor("", "creme", false)?);
            b.via("corda", &l, &[[0.16, 0.56, -0.02], [0.16, -0.56, -0.02]], &[[0.0, 0.012, 0.012], [1.0, 0.012, 0.012]], 0.5).fino = true;
            b.via("arco", &w, &[[0.18, 0.60, 0.0], [0.04, 0.44, 0.0], [-0.13, 0.20, 0.0], [-0.17, 0.0, 0.0], [-0.13, -0.20, 0.0], [0.04, -0.44, 0.0], [0.18, -0.60, 0.0]], &[[0.0, 0.026, 0.026], [0.3, 0.050, 0.050], [0.5, 0.056, 0.056], [0.7, 0.050, 0.050], [1.0, 0.026, 0.026]], 0.9);
            b.via("empunhadura", &v, &[[-0.165, 0.09, 0.0], [-0.17, 0.0, 0.0], [-0.165, -0.09, 0.0]], &[[0.0, 0.066, 0.066], [1.0, 0.066, 0.066]], 1.0);
            for s in [1.0f32, -1.0] {
                b.bola("remate", &o, [0.16, s * 0.575, 0.0], [0.045, 0.045, 0.045]);
                b.bola("anel", &o, [-0.10, s * 0.25, 0.0], [0.065, 0.035, 0.065]).gira = [0.0, 0.0, -s * 28.0];
            }
            b.via("flecha", &l, &[[0.40, 0.0, 0.07], [-0.36, 0.0, 0.07]], &[[0.0, 0.020, 0.020], [1.0, 0.020, 0.020]], 0.6).fino = true;
            b.figura("ponta", &m, &[vec![[-0.52, 0.0], [-0.35, 0.085], [-0.38, 0.0], [-0.35, -0.085]]], 0.07, Vulto::Vinco(0.6)).tom = 0.1;
            b.figura("penas", &v, &[vec![[0.24, 0.015], [0.31, 0.09], [0.47, 0.09], [0.40, 0.015]], vec![[0.24, -0.015], [0.31, -0.09], [0.47, -0.09], [0.40, -0.015]]], 0.08, Vulto::Chapa(0.02, 0.03)).tom = 0.05;
            f(deitada, &["arco", "ponta", "penas"])
        }
        "besta" => {
            let (w, m, l, o) = (b.cor(c, "madeira", false)?, b.cor(d, "aco", true)?, b.cor("", "creme", false)?, b.cor("", "ouro", true)?);
            b.figura("coronha", &w, &[vec![[-0.05, 0.36], [0.05, 0.36], [0.055, -0.10], [0.10, -0.50], [-0.10, -0.50], [-0.055, -0.10]]], 0.0, Vulto::Fofo(0.8));
            b.via("arco", &m, &[[-0.44, 0.02, 0.04], [-0.32, 0.20, 0.04], [-0.12, 0.30, 0.04], [0.12, 0.30, 0.04], [0.32, 0.20, 0.04], [0.44, 0.02, 0.04]], &[[0.0, 0.025, 0.025], [0.5, 0.055, 0.055], [1.0, 0.025, 0.025]], 0.9).tom = 0.05;
            b.via("corda", &l, &[[-0.43, 0.03, 0.05], [0.0, -0.06, 0.09], [0.43, 0.03, 0.05]], &[[0.0, 0.012, 0.012], [1.0, 0.012, 0.012]], 0.5).fino = true;
            b.via("virote", &l, &[[0.0, -0.06, 0.12], [0.0, 0.42, 0.12]], &[[0.0, 0.024, 0.024], [1.0, 0.024, 0.024]], 0.7).fino = true;
            b.figura("ponta", &m, &[vec![[0.0, 0.58], [-0.07, 0.42], [0.07, 0.42]]], 0.12, Vulto::Vinco(0.6)).tom = 0.15;
            b.bola("trava", &o, [0.0, -0.10, 0.08], [0.05, 0.05, 0.05]);
            f([0.0, 0.0, -40.0], &["arco", "coronha", "ponta"])
        }
        "picareta" => {
            let (m, w, o) = (b.cor(c, "ferro", true)?, b.cor(d, "madeira", false)?, b.cor("", "couro", false)?);
            b.via("cabo", &w, &[[0.0, -0.54, 0.0], [0.0, 0.44, 0.0]], &[[0.0, 0.044, 0.044], [1.0, 0.036, 0.036]], 0.95);
            b.figura("ferro", &m, &[faixa(&[([-0.48, 0.10], 0.004), ([-0.34, 0.27], 0.042), ([-0.14, 0.375], 0.062), ([0.14, 0.375], 0.062), ([0.34, 0.27], 0.042), ([0.48, 0.10], 0.004)])], 0.0, Vulto::Vinco(0.9)).tom = 0.04;
            b.caixa("anel", &o, [0.0, 0.37, 0.0], [0.07, 0.09, 0.08]);
            f(deitada, &["ferro", "cabo"])
        }
        "tocha" => {
            let (w, k, o) = (b.cor(d, "madeira", false)?, b.cor("", "couro", false)?, b.cor("", "ouro", true)?);
            b.via("cabo", &w, &[[0.0, -0.60, 0.0], [0.0, -0.02, 0.0]], &[[0.0, 0.042, 0.042], [1.0, 0.055, 0.055]], 1.0);
            b.via("pano", &k, &[[0.0, -0.06, 0.0], [0.0, 0.12, 0.0]], &[[0.0, 0.075, 0.075], [1.0, 0.115, 0.115]], 1.4);
            b.bola("anel", &o, [0.0, -0.06, 0.0], [0.085, 0.032, 0.085]);
            chama(b, [0.0, 0.18], 0.46, 28.0, c)?;
            f([0.0, 0.0, -28.0], &["chama", "cabo", "miolo"])
        }
        "flecha" => {
            let (v, m, l) = (b.cor(c, "vermelho", false)?, b.cor(d, "aco", true)?, b.cor("", "madeira", false)?);
            b.via("haste", &l, &[[0.0, -0.56, 0.0], [0.0, 0.46, 0.0]], &[[0.0, 0.028, 0.028], [1.0, 0.028, 0.028]], 0.8);
            b.figura("ponta", &m, &[vec![[0.0, 0.66], [-0.11, 0.38], [0.0, 0.44], [0.11, 0.38]]], 0.02, Vulto::Quilha(0.6)).tom = 0.08;
            b.figura("penas", &v, &[vec![[-0.02, -0.30], [-0.12, -0.40], [-0.12, -0.62], [-0.02, -0.52]], vec![[0.02, -0.30], [0.12, -0.40], [0.12, -0.62], [0.02, -0.52]]], 0.03, Vulto::Chapa(0.02, 0.04)).tom = 0.05;
            f(deitada, &["ponta", "penas", "haste"])
        }
        // ---------------------------------------------------------------- escudos
        "escudo" | "torre" => {
            let (r, m, o) = (b.cor(c, if nome == "torre" { "vermelho" } else { "azul" }, false)?, b.cor(d, "aco", true)?, b.cor("", "ouro", true)?);
            let fora: Vec<P2> = if nome == "torre" { macia(&[[-0.34, 0.44], [0.0, 0.50], [0.34, 0.44], [0.36, 0.0], [0.33, -0.44], [0.0, -0.50], [-0.33, -0.44], [-0.36, 0.0]]).pontos() } else { vec![[-0.42, 0.40], [-0.20, 0.42], [0.0, 0.50], [0.20, 0.42], [0.42, 0.40], [0.42, 0.06], [0.34, -0.18], [0.18, -0.36], [0.0, -0.50], [-0.18, -0.36], [-0.34, -0.18], [-0.42, 0.06]] };
            let dentro = escala(&fora, 0.79, 0.80, [0.0, 0.012]);
            b.figura("borda", &m, &[fora, dentro.clone()], 0.02, Vulto::Chapa(0.06, 0.05)).tom = 0.05;
            b.figura("campo", &r, &[escala(&dentro, 1.04, 1.04, [0.0, 0.0])], 0.0, Vulto::Quilha(0.42)).tom = 0.04;
            if nome == "torre" {
                b.figura("emblema", &o, &[estrela([0.0, 0.03], 4, 0.23, 0.36)], 0.13, Vulto::Chapa(0.03, 0.03)).tom = 0.05;
            } else {
                b.figura("emblema", &o, &[cruz([0.0, 0.05], 0.17, 0.25, 0.045)], 0.15, Vulto::Chapa(0.03, 0.03)).tom = 0.05;
            }
            f([0.0; 3], &["borda", "campo", "emblema"])
        }
        "redondo" => {
            let (w, m, o) = (b.cor(c, "madeira", false)?, b.cor(d, "aco", true)?, b.cor("", "ouro", true)?);
            b.figura("borda", &m, &[roda(0.0, 0.0, 0.49, 0.49), roda(0.0, 0.0, 0.395, 0.395)], 0.02, Vulto::Chapa(0.07, 0.05));
            b.figura("tabuas", &w, &[roda(0.0, 0.0, 0.41, 0.41)], 0.0, Vulto::Fofo(0.35)).tom = 0.05;
            for x in [-0.24f32, -0.08, 0.08, 0.24] {
                b.risco(&[[x, -0.38, 0.12], [x, 0.38, 0.12]], -1, 20);
            }
            b.bola("umbo", &m, [0.0, 0.0, 0.10], [0.14, 0.14, 0.12]).tom = 0.05;
            for i in 0..4 {
                let (s, k) = ((i as f32 + 0.5) / 4.0 * TAU).sin_cos();
                b.bola("rebite", &o, [s * 0.44, k * 0.44, 0.09], [0.038, 0.038, 0.03]);
            }
            f([0.0; 3], &["borda", "tabuas", "umbo"])
        }
        // ---------------------------------------------------------------- roupa
        "elmo" | "elmo_chifres" | "elmo_fechado" => {
            let (m, o, v) = (b.cor(c, "aco", true)?, b.cor(d, "ouro", true)?, b.cor("", "preto", false)?);
            let fechado = nome == "elmo_fechado";
            b.torno("cupula", &m, &[[-0.44, 0.30], [-0.36, 0.34], [-0.10, 0.36], [0.08, 0.36], [0.22, 0.32], [0.34, 0.22], [0.41, 0.10], [0.43, 0.01]]).tampa = [0.0, 0.0];
            if fechado {
                b.figura("fenda", &v, &[vec![[-0.27, 0.03], [-0.04, 0.0], [-0.04, -0.07], [-0.27, -0.03]], vec![[0.27, 0.03], [0.04, 0.0], [0.04, -0.07], [0.27, -0.03]]], 0.37, Vulto::Chapa(0.02, 0.03)).tom = -0.2;
                for (x, y) in [(-0.13f32, -0.18f32), (-0.13, -0.28), (-0.20, -0.23), (0.13, -0.18), (0.13, -0.28), (0.20, -0.23)] {
                    b.risco(&[[x, y, 0.40]], -2, 24);
                }
                let r = b.cor("", "vermelho", false)?;
                b.figura("pluma", &r, &[faixa(&[([-0.10, 0.36], 0.03), ([0.0, 0.50], 0.085), ([0.18, 0.55], 0.10), ([0.35, 0.42], 0.085), ([0.43, 0.18], 0.02)])], -0.04, Vulto::Fofo(0.8)).tom = 0.04;
            } else {
                // Abertura em T: olhos largos e a fenda da boca, com a chapa do rosto dos dois lados.
                b.figura("vao", &v, &[vec![[-0.26, 0.0], [0.26, 0.0], [0.27, -0.12], [0.14, -0.19], [0.095, -0.26], [0.095, -0.50], [-0.095, -0.50], [-0.095, -0.26], [-0.14, -0.19], [-0.27, -0.12]]], 0.37, Vulto::Chapa(0.02, 0.04)).tom = -0.12;
            }
            b.torno("aro", &o, &[[0.03, 0.385], [0.12, 0.38]]);
            b.caixa("nariz", &o, [0.0, if fechado { -0.16 } else { -0.10 }, 0.40], [0.042, if fechado { 0.30 } else { 0.16 }, 0.03]);
            if nome == "elmo_chifres" {
                let k = b.cor("", "osso", false)?;
                for s in [1.0f32, -1.0] {
                    b.via("chifre", &k, &[[s * 0.32, 0.12, 0.0], [s * 0.50, 0.16, 0.0], [s * 0.60, 0.32, 0.0], [s * 0.56, 0.52, 0.0]], &[[0.0, 0.095, 0.095], [0.4, 0.08, 0.08], [1.0, 0.008, 0.008]], 0.4);
                    b.bola("base", &o, [s * 0.33, 0.12, 0.0], [0.045, 0.11, 0.11]);
                }
                return Ok(f([6.0, 0.0, 0.0], &["cupula", "vao", "chifre"]));
            }
            if !fechado {
                b.via("crista", &o, &[[0.0, 0.10, 0.375], [0.0, 0.27, 0.30], [0.0, 0.40, 0.14], [0.0, 0.445, 0.0]], &[[0.0, 0.035, 0.03], [1.0, 0.035, 0.03]], 0.6);
            }
            f([6.0, 0.0, 0.0], if fechado { &["cupula", "fenda", "pluma"] } else { &["cupula", "vao", "nariz"] })
        }
        "chapeu_mago" => {
            let (r, o) = (b.cor(c, "roxo", false)?, b.cor(d, "ouro", true)?);
            b.torno("aba", &r, &[[-0.31, 0.50], [-0.28, 0.51], [-0.25, 0.34]]);
            let g = b.via("cone", &r, &[[0.0, -0.28, 0.0], [0.0, 0.02, 0.0], [0.05, 0.26, 0.0], [0.22, 0.46, 0.0]], &[[0.0, 0.31, 0.31], [0.35, 0.22, 0.22], [0.75, 0.10, 0.10], [1.0, 0.012, 0.012]], 0.4);
            g.tampa = [0.0, 1.0];
            b.via("fita", &o, &[[0.0, -0.26, 0.0], [0.0, -0.16, 0.0]], &[[0.0, 0.318, 0.318], [1.0, 0.288, 0.288]], 0.0);
            b.caixa("fivela", &o, [0.0, -0.20, 0.32], [0.075, 0.075, 0.03]).tom = 0.15;
            b.risco(&[[-0.04, 0.10, 0.2], [0.06, 0.06, 0.2]], -1, 24);
            b.risco(&[[0.0, 0.24, 0.12], [0.12, 0.20, 0.12]], -1, 28);
            f([20.0, 0.0, 0.0], &["aba", "cone", "fita"])
        }
        "chapeu" => {
            let (r, o) = (b.cor(c, "marrom", false)?, b.cor(d, "vermelho", false)?);
            b.torno("aba", &r, &[[-0.20, 0.49], [-0.17, 0.50], [-0.14, 0.32]]);
            b.torno("copa", &r, &[[-0.17, 0.30], [0.02, 0.285], [0.14, 0.26], [0.20, 0.19], [0.225, 0.02]]).tom = 0.05;
            b.torno("fita", &o, &[[-0.16, 0.31], [-0.06, 0.295]]);
            let p = b.cor("", "branco", false)?;
            b.figura("pena", &p, &[faixa(&[([0.20, -0.12], 0.012), ([0.30, 0.06], 0.05), ([0.44, 0.24], 0.045), ([0.50, 0.38], 0.004)])], 0.26, Vulto::Quilha(0.3));
            f([24.0, 0.0, 0.0], &["aba", "copa", "fita"])
        }
        "capuz" => {
            let (r, v) = (b.cor(c, "verde_escuro", false)?, b.cor("", "preto", false)?);
            b.figura("pano", &r, &[macia(&[[0.0, 0.50], [0.24, 0.36], [0.34, 0.06], [0.32, -0.18], [0.44, -0.36], [0.26, -0.47], [0.0, -0.50], [-0.26, -0.47], [-0.44, -0.36], [-0.32, -0.18], [-0.34, 0.06], [-0.24, 0.36]])], 0.0, Vulto::Fofo(0.9)).tom = 0.03;
            b.figura("vao", &v, &[macia(&[[0.0, 0.30], [0.17, 0.18], [0.21, -0.06], [0.13, -0.26], [0.0, -0.33], [-0.13, -0.26], [-0.21, -0.06], [-0.17, 0.18]])], 0.62, Vulto::Chapa(0.02, 0.04)).tom = -0.15;
            b.risco(&[[-0.16, 0.36, 0.7], [-0.25, 0.10, 0.7], [-0.24, -0.16, 0.7]], 1, 24);
            b.risco(&[[-0.10, -0.40, 0.4], [-0.20, -0.44, 0.4]], -1, 28);
            b.risco(&[[0.10, -0.38, 0.4], [0.24, -0.42, 0.4]], -1, 28);
            f([0.0; 3], &["pano", "vao"])
        }
        "coroa" => {
            let (o, g, h) = (b.cor(c, "ouro", true)?, b.cor(d, "vermelho", false)?, b.cor("", "azul", false)?);
            // Aro aberto em cima, com o fundo à vista.
            let n = 8;
            let mut faces = vec![];
            for i in 0..n * 4 {
                let a = |k: usize| (k as f32 / (n * 4) as f32 * TAU).sin_cos();
                let y = |k: usize| [0.36, 0.13, 0.0, 0.13][k % 4];
                let ((s, q), (s2, q2)) = (a(i), a(i + 1));
                let (r, r2) = (0.40, 0.46);
                faces.push((vec![[s * r, -0.30, q * r], [s2 * r, -0.30, q2 * r], [s2 * r2, y(i + 1), q2 * r2], [s * r2, y(i), q * r2]], if q < 0.0 { -0.22 } else { 0.04 }));
            }
            b.facetas("pontas", &o, &faces, 0.0);
            b.torno("aro", &o, &[[-0.34, 0.415], [-0.20, 0.425]]).tom = 0.06;
            for i in 0..n {
                let (s, q) = (i as f32 / n as f32 * TAU).sin_cos();
                b.bola("bolinha", &o, [s * 0.465, 0.38, q * 0.465], [0.05, 0.05, 0.05]).tom = 0.10;
            }
            for (k, a) in [-1.0f32, 0.0, 1.0].into_iter().enumerate() {
                let (s, q) = (a * 0.80).sin_cos();
                b.bola("pedra", if k == 1 { &g } else { &h }, [s * 0.44, -0.10, q * 0.44], [0.065, 0.075, 0.05]).tom = 0.10;
            }
            f([16.0, 0.0, 0.0], &["pontas", "aro", "pedra"])
        }
        "camisa" | "camiseta" | "regata" | "tunica" | "robe" | "vestido" | "sobretudo" | "colete" | "cota" | "couraca" | "armadura_couro" | "escamas" | "tabardo" => {
            // (cor, metal, manga, barra de baixo, meia largura da barra, cinto)
            let (padrao, metal, manga, baixo, boca, cinto) = match nome {
                "camisa" => ("creme", false, "longa", -0.42, 0.29, false),
                "camiseta" => ("bege", false, "curta", -0.42, 0.29, false),
                "regata" => ("cinza", false, "", -0.42, 0.29, false),
                "robe" => ("roxo", false, "larga", -0.74, 0.40, true),
                "vestido" => ("vermelho", false, "curta", -0.66, 0.48, true),
                "sobretudo" => ("marrom", false, "longa", -0.64, 0.36, false),
                "colete" => ("couro", false, "", -0.36, 0.28, false),
                "cota" => ("aco", true, "media", -0.46, 0.32, true),
                "couraca" => ("aco", true, "ombro", -0.34, 0.27, false),
                "armadura_couro" => ("couro", false, "ombro", -0.40, 0.31, true),
                "escamas" => ("verde", true, "ombro", -0.40, 0.31, true),
                "tabardo" => ("vermelho", false, "", -0.56, 0.27, false),
                _ => ("azul", false, "media", -0.46, 0.32, true),
            };
            let (r, k, v) = (b.cor(c, padrao, metal)?, b.cor("", "couro", false)?, b.cor("", "preto", false)?);
            // Peças de couro e de pano simples têm costura; as de ofício, metal.
            let o = match nome { "camisa" | "camiseta" | "regata" => b.cor(d, "marrom", false)?, "sobretudo" | "colete" => b.cor(d, "creme", false)?, _ => b.cor(d, "ouro", true)? };
            for s in [1.0f32, -1.0] {
                let q = match manga {
                    "" => continue,
                    "ombro" => b.bola("ombro", &r, [s * 0.33, 0.27, 0.0], [0.15, 0.13, 0.14]),
                    "larga" => b.via("manga", &r, &[[s * 0.24, 0.32, 0.0], [s * 0.38, 0.06, 0.0], [s * 0.46, -0.20, 0.0]], &[[0.0, 0.10, 0.10], [0.6, 0.12, 0.10], [1.0, 0.16, 0.11]], 1.0),
                    "longa" => b.via("manga", &r, &[[s * 0.24, 0.32, 0.0], [s * 0.37, 0.10, 0.0], [s * 0.43, -0.24, 0.0]], &[[0.0, 0.11, 0.11], [0.6, 0.095, 0.09], [1.0, 0.085, 0.08]], 1.0),
                    "curta" => b.via("manga", &r, &[[s * 0.24, 0.32, 0.0], [s * 0.35, 0.24, 0.0], [s * 0.43, 0.12, 0.0]], &[[0.0, 0.11, 0.11], [1.0, 0.115, 0.10]], 1.0),
                    _ => b.via("manga", &r, &[[s * 0.24, 0.32, 0.0], [s * 0.37, 0.18, 0.0], [s * 0.45, 0.02, 0.0]], &[[0.0, 0.11, 0.11], [1.0, 0.105, 0.10]], 1.0),
                };
                q.tom = 0.02;
                match manga {
                    "longa" => b.via("punho", &o, &[[s * 0.425, -0.20, 0.0], [s * 0.435, -0.28, 0.0]], &[[0.0, 0.095, 0.09], [1.0, 0.095, 0.09]], 1.0).tom = 0.0,
                    "ombro" => b.risco(&[[s * 0.20, 0.22, 0.3], [s * 0.33, 0.17, 0.3], [s * 0.47, 0.22, 0.3]], -1, 24),
                    _ => {}
                }
            }
            let cint = match nome { "couraca" => 0.21, "vestido" => 0.17, "tabardo" => 0.24, _ => 0.23 };
            // Sem manga, a cava entra no ombro.
            let lado: &[P2] = if manga.is_empty() { &[[0.11, 0.42], [0.24, 0.41], [0.185, 0.20], [0.27, 0.05]] } else { &[[0.12, 0.42], [0.29, 0.36], [0.30, 0.10]] };
            let mut tronco: Vec<P2> = lado.iter().copied().chain([[cint, -0.12], [boca, baixo]]).collect();
            tronco = tronco.iter().map(|p| [-p[0], p[1]]).chain([[0.0, baixo - 0.03]]).chain(tronco.iter().rev().copied()).collect();
            b.figura("tronco", &r, &[macia(&tronco)], 0.0, Vulto::Fofo(0.75)).tom = 0.03;
            let aberta = matches!(nome, "sobretudo" | "colete");
            if aberta {
                // Vão da frente com a camisa por baixo e as duas abas.
                b.figura("camisa", &o, &[if nome == "colete" { vec![[-0.15, 0.41], [0.15, 0.41], [0.02, -0.04], [0.02, -0.20], [0.10, baixo - 0.04], [-0.10, baixo - 0.04], [-0.02, -0.20], [-0.02, -0.04]] } else { vec![[-0.10, 0.40], [0.10, 0.40], [0.035, -0.02], [0.10, baixo + 0.01], [-0.10, baixo + 0.01], [-0.035, -0.02]] }], 0.30, Vulto::Chapa(0.02, 0.04)).tom = 0.04;
                for s in [1.0f32, -1.0] {
                    let k = if nome == "colete" { 1.45 } else { 1.0 };
                    b.figura("lapela", &r, &[vec![[s * 0.10 * k, 0.42], [s * 0.19 * k, 0.30], [s * 0.13 * k, 0.20], [s * 0.035, -0.02], [s * 0.05 * k, 0.16]]], 0.33, Vulto::Chapa(0.03, 0.03)).tom = 0.14;
                }
                let m = b.cor("", "ouro", true)?;
                for y in [-0.08f32, -0.18, -0.28] {
                    b.bola("botao", &m, [0.085, y, 0.33], [0.030, 0.030, 0.02]).tom = 0.1;
                }
            } else {
                b.figura("gola", &v, &[roda(0.0, 0.40, 0.125, if manga.is_empty() { 0.10 } else { 0.075 })], 0.16, Vulto::Chapa(0.02, 0.03)).tom = -0.1;
            }
            match nome {
                "couraca" => {
                    b.risco(&[[0.0, 0.30, 0.4], [0.0, -0.08, 0.4]], -1, 20);
                    b.risco(&[[-0.24, 0.05, 0.4], [-0.10, -0.02, 0.4], [0.0, 0.02, 0.4], [0.10, -0.02, 0.4], [0.24, 0.05, 0.4]], -1, 24);
                    for y in [-0.16f32, -0.26] {
                        b.risco(&[[-0.24, y, 0.4], [0.24, y, 0.4]], -1, 28);
                    }
                    b.via("filete", &o, &[[-0.27, -0.33, 0.10], [0.0, -0.39, 0.16], [0.27, -0.33, 0.10]], &[[0.0, 0.035, 0.03], [1.0, 0.035, 0.03]], 0.8);
                    b.via("filete", &o, &[[-0.15, 0.40, 0.14], [0.0, 0.31, 0.22], [0.15, 0.40, 0.14]], &[[0.0, 0.03, 0.03], [1.0, 0.03, 0.03]], 0.7);
                }
                "cota" | "escamas" => {
                    let (u, tipo) = (b.u, if nome == "cota" { "malha" } else { "escama" });
                    for q in b.a.formas.iter_mut().filter(|q| matches!(q.nome.as_str(), "tronco" | "manga" | "ombro")) {
                        q.textura = Some(crate::modelo::Textura { tipo: tipo.into(), passo: (u * if nome == "cota" { 0.075 } else { 0.11 }).clamp(2.0, 6.0) });
                    }
                }
                "camisa" | "camiseta" | "regata" => {
                    b.risco(&[[0.0, 0.30, 0.4], [0.0, 0.08, 0.4]], -2, 20);
                    for y in [0.24f32, 0.14] {
                        b.risco(&[[-0.055, y + 0.02, 0.4], [0.055, y - 0.02, 0.4]], -1, 28);
                    }
                    b.risco(&[[-0.26, baixo + 0.06, 0.4], [0.0, baixo + 0.03, 0.4], [0.26, baixo + 0.06, 0.4]], -1, 24);
                }
                "armadura_couro" => {
                    for (x, s) in [(-0.14f32, 1.0f32), (0.14, -1.0)] {
                        b.risco(&[[x, 0.32, 0.4], [x + s * 0.02, -0.06, 0.4]], -1, 20);
                    }
                    for y in [0.14f32, 0.02] {
                        b.risco(&[[-0.13, y, 0.4], [0.13, y, 0.4]], -1, 28);
                    }
                    for x in [-0.20f32, -0.10, 0.0, 0.10, 0.20] {
                        b.risco(&[[x, -0.21, 0.4], [x * 1.15, baixo + 0.02, 0.4]], -2, 24);
                    }
                }
                "tabardo" => {
                    b.figura("emblema", &o, &[cruz([0.0, 0.03], 0.15, 0.20, 0.042)], 0.34, Vulto::Chapa(0.02, 0.02)).tom = 0.1;
                    b.risco(&[[0.0, -0.22, 0.5], [0.0, baixo, 0.5]], -2, 20);
                }
                _ => {}
            }
            if matches!(nome, "tunica" | "robe" | "vestido" | "tabardo") {
                b.via("barra", &o, &[[-boca + 0.01, baixo + 0.02, 0.10], [0.0, baixo - 0.01, 0.20], [boca - 0.01, baixo + 0.02, 0.10]], &[[0.0, 0.035, 0.03], [1.0, 0.035, 0.03]], 0.9);
                if nome == "robe" {
                    b.figura("faixa", &o, &[vec![[-0.055, 0.28], [0.055, 0.28], [0.075, -0.73], [-0.075, -0.73]]], 0.30, Vulto::Chapa(0.02, 0.03));
                }
                for (x, t) in [(-0.15f32, -1), (0.15, -1), (0.27, -1), (-0.27, 1)] {
                    if nome != "tunica" || x.abs() < 0.2 {
                        b.risco(&[[x * 0.62, -0.20, 0.5], [x * boca * 3.4, baixo + 0.08, 0.5]], t, 24);
                    }
                }
            }
            if cinto {
                b.via("cinto", &k, &[[-cint - 0.015, -0.11, 0.16], [0.0, -0.14, 0.27], [cint + 0.015, -0.11, 0.16]], &[[0.0, 0.045, 0.03], [1.0, 0.045, 0.03]], 1.0);
                b.caixa("fivela", &o, [0.0, -0.14, 0.32], [0.055, 0.055, 0.02]);
            }
            f([0.0; 3], if aberta { &["tronco", "camisa", "lapela"] } else if manga == "ombro" { &["tronco", "ombro", "gola"] } else if manga.is_empty() { &["tronco", "gola"] } else { &["tronco", "manga", "gola"] })
        }
        "avental" => {
            let (r, o) = (b.cor(c, "creme", false)?, b.cor(d, "couro", false)?);
            for s in [1.0f32, -1.0] {
                b.via("alca", &o, &[[s * 0.13, 0.30, 0.0], [s * 0.12, 0.44, 0.0], [0.0, 0.50, 0.0]], &[[0.0, 0.030, 0.03], [1.0, 0.030, 0.03]], 0.7);
                b.via("laco", &o, &[[s * 0.24, 0.0, 0.0], [s * 0.42, -0.06, 0.0], [s * 0.46, -0.20, 0.0]], &[[0.0, 0.030, 0.03], [1.0, 0.026, 0.03]], 0.7);
            }
            b.figura("pano", &r, &[macia(&[[-0.18, 0.33], [0.18, 0.33], [0.21, 0.08], [0.32, -0.04], [0.33, -0.46], [0.0, -0.50], [-0.33, -0.46], [-0.32, -0.04], [-0.21, 0.08]])], 0.0, Vulto::Fofo(0.45)).tom = 0.05;
            b.via("cinta", &o, &[[-0.28, 0.0, 0.10], [0.0, -0.01, 0.18], [0.28, 0.0, 0.10]], &[[0.0, 0.032, 0.02], [1.0, 0.032, 0.02]], 0.8);
            b.risco(&[[-0.16, -0.14, 0.4], [0.16, -0.14, 0.4], [0.15, -0.34, 0.4], [-0.15, -0.34, 0.4], [-0.16, -0.14, 0.4]], -1, 20);
            f([0.0; 3], &["pano", "alca", "cinta"])
        }
        "gola_pele" => {
            let (p, o) = (b.cor(c, "marrom_escuro", false)?, b.cor(d, "ouro", true)?);
            let l: Vec<P2> = (0..36).map(|i| { let a = i as f32 / 36.0 * TAU; let k = if i % 2 == 0 { 1.0 } else { 0.86 }; [a.sin() * 0.50 * k, -a.cos().max(-0.6) * 0.42 * k - 0.02] }).collect();
            b.figura("pele", &p, &[l.into(), macia(&[[-0.19, 0.24], [0.19, 0.24], [0.16, 0.0], [0.0, -0.07], [-0.16, 0.0]])], 0.0, Vulto::Fofo(1.0)).tom = 0.05;
            for i in 0..14 {
                let a = (i as f32 + 0.5) / 14.0 * TAU;
                if a.cos() > -0.75 {
                    b.risco(&[[a.sin() * 0.30, -a.cos() * 0.24, 0.5], [a.sin() * 0.42, -a.cos() * 0.36, 0.5]], if i % 2 == 0 { -1 } else { 1 }, 20);
                }
            }
            b.bola("broche", &o, [0.0, -0.16, 0.36], [0.085, 0.085, 0.04]).tom = 0.1;
            f([0.0; 3], &["pele", "broche"])
        }
        "cachecol" => {
            let (r, o) = (b.cor(c, "vermelho", false)?, b.cor(d, "creme", false)?);
            b.figura("ponta", &r, &[vec![[0.02, 0.10], [0.24, 0.08], [0.30, -0.42], [0.06, -0.44]]], 0.02, Vulto::Fofo(0.6)).tom = 0.0;
            for y in [-0.14f32, -0.30] {
                b.figura("listra", &o, &[vec![[0.05, y + 0.035], [0.27, y + 0.035], [0.275, y - 0.035], [0.05, y - 0.035]]], 0.12, Vulto::Chapa(0.01, 0.02)).tom = 0.05;
            }
            for x in [0.09f32, 0.17, 0.25] {
                b.risco(&[[x, -0.36, 0.3], [x + 0.01, -0.44, 0.3]], -2, 24);
            }
            b.via("volta", &r, &[[-0.34, 0.30, -0.05], [-0.20, 0.13, 0.10], [0.06, 0.08, 0.16], [0.28, 0.18, 0.08], [0.36, 0.32, -0.05], [0.0, 0.43, -0.20], [-0.34, 0.30, -0.05]], &[[0.0, 0.13, 0.11], [0.4, 0.15, 0.12], [1.0, 0.13, 0.11]], 1.5).tom = 0.05;
            b.risco(&[[-0.28, 0.24, 0.4], [-0.06, 0.10, 0.4], [0.20, 0.13, 0.4]], -1, 24);
            f([0.0; 3], &["volta", "ponta", "listra"])
        }
        "ombreiras" | "ombreiras_couro" | "ombreiras_espinho" => {
            let couro = nome == "ombreiras_couro";
            let (r, o) = (b.cor(c, if couro { "couro" } else { "aco" }, !couro)?, b.cor(d, if couro { "marrom_escuro" } else { "ouro" }, !couro)?);
            // O par, cada uma com a cúpula do ombro e duas lâminas que descem para o braço.
            for s in [1.0f32, -1.0] {
                for (i, (x, y, l, a, g)) in [(0.325f32, -0.19f32, 0.165f32, 0.16f32, 16.0f32), (0.25, 0.10, 0.235, 0.25, 8.0)].into_iter().enumerate() {
                    let (sn, cs) = (g * s).to_radians().sin_cos();
                    let em = |p: P2| -> P2 { let p = [p[0] * s, p[1]]; [s * x + p[0] * cs - p[1] * sn, y + p[0] * sn + p[1] * cs] };
                    let z = 0.10 * i as f32;
                    b.figura("placa", &r, &[macia(&[[-l, -a * 0.70], [-l * 0.95, a * 0.10], [-l * 0.50, a * 0.85], [l * 0.45, a * 0.90], [l * 0.98, a * 0.10], [l * 1.05, -a * 0.75], [0.0, -a * 1.0]].map(em))], z, Vulto::Fofo(0.8)).tom = 0.03;
                    let p = |q: P2, k: f32| { let e = em(q); [e[0], e[1], z + k] };
                    b.via("filete", &o, &[p([-l * 0.98, -a * 0.68], 0.05), p([0.0, -a * 0.98], 0.12), p([l * 1.02, -a * 0.72], 0.05)], &[[0.0, 0.026, 0.03], [1.0, 0.026, 0.03]], 0.7);
                }
                if nome == "ombreiras_espinho" {
                    for (x, y, gx, gy) in [(0.12f32, 0.28f32, 0.05f32, 0.53f32), (0.27, 0.31, 0.32, 0.56), (0.40, 0.23, 0.55, 0.40)] {
                        b.via("espinho", &r, &[[s * x, y - 0.03, 0.22], [s * gx, gy, 0.22]], &[[0.0, 0.065, 0.065], [1.0, 0.005, 0.005]], 0.4).tom = 0.14;
                    }
                } else {
                    b.bola("rebite", &o, [s * 0.25, 0.15, 0.42], [0.042, 0.042, 0.03]).tom = 0.1;
                }
            }
            f([0.0; 3], if nome == "ombreiras_espinho" { &["placa", "espinho", "filete"] } else { &["placa", "filete"] })
        }
        "bracadeiras" | "grevas" => {
            let metal = nome == "grevas";
            let (r, k) = (b.cor(c, if metal { "aco" } else { "couro" }, metal)?, b.cor(d, if metal { "ouro" } else { "marrom_escuro" }, metal)?);
            for (s, x, y, z) in [(-1.0f32, -0.22f32, 0.03f32, 0.0f32), (1.0, 0.22, -0.03, 0.02)] {
                b.via("placa", &r, &[[x, y - 0.44, z], [x, y + if metal { 0.26 } else { 0.42 }, z]], &[[0.0, 0.13, 0.13], [0.55, 0.17, 0.16], [1.0, 0.185, 0.17]], 1.5).tom = 0.03;
                for h in if metal { vec![-0.42f32] } else { vec![-0.40f32, 0.39] } {
                    let r = if h < 0.0 { 0.145 } else { 0.20 };
                    b.via("aro", &k, &[[x, y + h - 0.045, z], [x, y + h + 0.045, z]], &[[0.0, r, r], [1.0, r, r]], 1.2);
                }
                if metal {
                    b.bola("joelho", &r, [x, y + 0.32, z + 0.06], [0.19, 0.155, 0.17]).tom = 0.10;
                    b.risco(&[[x, y + 0.14, 0.4], [x, y - 0.34, 0.4]], 1, 20);
                    b.risco(&[[x - 0.17, y + 0.18, 0.4], [x, y + 0.14, 0.4], [x + 0.17, y + 0.18, 0.4]], -2, 24);
                } else {
                    for h in [-0.22f32, -0.06, 0.10, 0.24] {
                        b.risco(&[[x - 0.07 * s, h + y + 0.03, 0.4], [x + 0.07 * s, h + y - 0.03, 0.4]], -2, 24);
                    }
                }
            }
            f([0.0; 3], if metal { &["placa", "joelho", "aro"] } else { &["placa", "aro"] })
        }
        "calca" | "calcao" => {
            let (r, k, o) = (b.cor(c, "marrom", false)?, b.cor(d, "couro", false)?, b.cor("", "ouro", true)?);
            let y = if nome == "calcao" { -0.26 } else { -0.48 };
            b.figura("pernas", &r, &[vec![[-0.26, 0.44], [0.26, 0.44], [0.33, -0.10], [0.36, y], [0.09, y], [0.03, 0.06], [-0.03, 0.06], [-0.09, y], [-0.36, y], [-0.33, -0.10]]], 0.0, Vulto::Fofo(1.0)).tom = 0.05;
            b.via("cos", &k, &[[-0.26, 0.42, 0.06], [0.0, 0.40, 0.16], [0.26, 0.42, 0.06]], &[[0.0, 0.055, 0.04], [1.0, 0.055, 0.04]], 1.1);
            b.caixa("fivela", &o, [0.0, 0.40, 0.22], [0.06, 0.06, 0.02]);
            for s in [1.0f32, -1.0] {
                b.risco(&[[s * 0.23, -0.12, 0.4], [s * 0.13, -0.16, 0.4]], -1, 24);
                b.risco(&[[s * 0.25, 0.28, 0.4], [s * 0.17, 0.20, 0.4]], -1, 28);
                b.risco(&[[s * 0.34, y + 0.06, 0.4], [s * 0.10, y + 0.06, 0.4]], -1, 24);
            }
            f([0.0; 3], &["pernas", "cos"])
        }
        "saia" => {
            let (r, k, o) = (b.cor(c, "vermelho", false)?, b.cor(d, "couro", false)?, b.cor("", "ouro", true)?);
            b.figura("saia", &r, &[macia(&[[-0.23, 0.38], [0.23, 0.38], [0.33, 0.05], [0.48, -0.38], [0.24, -0.45], [0.0, -0.47], [-0.24, -0.45], [-0.48, -0.38], [-0.33, 0.05]])], 0.0, Vulto::Fofo(0.55)).tom = 0.05;
            for (x, t) in [(-0.30f32, 1), (-0.15, -1), (0.02, -1), (0.17, -1), (0.32, -1)] {
                b.risco(&[[x * 0.62, 0.26, 0.4], [x * 1.25, -0.38, 0.4]], t, 20);
            }
            b.via("cos", &k, &[[-0.23, 0.38, 0.06], [0.0, 0.36, 0.16], [0.23, 0.38, 0.06]], &[[0.0, 0.055, 0.04], [1.0, 0.055, 0.04]], 1.1);
            b.caixa("fivela", &o, [0.0, 0.36, 0.22], [0.06, 0.06, 0.02]);
            f([0.0; 3], &["saia", "cos"])
        }
        "luvas" | "manoplas" => {
            let metal = nome == "manoplas";
            let (r, k) = (b.cor(c, if metal { "aco" } else { "couro" }, metal)?, b.cor(d, if metal { "ouro" } else { "marrom_escuro" }, metal)?);
            for (s, dx, dy, z) in [(-1.0f32, 0.17f32, 0.06f32, -0.10f32), (1.0, -0.17, -0.06, 0.10)] {
                // Mão de costas, dedos para cima e polegar para o meio.
                for (i, (x, h)) in [(-0.135f32, 0.36f32), (-0.045, 0.42), (0.045, 0.40), (0.135, 0.33)].into_iter().enumerate() {
                    b.via("dedos", &r, &[[dx + s * x, dy + 0.10, z], [dx + s * x * 1.12, dy + h, z + 0.01]], &[[0.0, 0.052, 0.055], [1.0, 0.046, 0.05]], 0.9).tampa = [1.0, 1.0];
                    if metal {
                        b.risco(&[[dx + s * x - 0.04, dy + h - 0.10 - 0.01 * i as f32, z + 0.2], [dx + s * x + 0.04, dy + h - 0.10 - 0.01 * i as f32, z + 0.2]], -1, 28);
                    }
                }
                b.via("polegar", &r, &[[dx + s * 0.15, dy - 0.04, z + 0.03], [dx + s * 0.26, dy + 0.14, z + 0.05]], &[[0.0, 0.06, 0.06], [1.0, 0.048, 0.048]], 1.0).tampa = [1.0, 1.0];
                b.bola("palma", &r, [dx, dy + 0.05, z], [0.19, 0.19, 0.09]).tom = 0.03;
                b.via("punho", &k, &[[dx, dy - 0.10, z], [dx, dy - 0.38, z]], &[[0.0, 0.14, 0.10], [1.0, 0.20, 0.13]], 1.0);
                b.risco(&[[dx - 0.17, dy - 0.20, z + 0.2], [dx + 0.17, dy - 0.20, z + 0.2]], 1, 24);
            }
            f([0.0; 3], &["dedos", "palma", "punho"])
        }
        "sapatos" => {
            let (r, k, o) = (b.cor(c, "marrom", false)?, b.cor(d, "marrom_escuro", false)?, b.cor("", "ouro", true)?);
            for (x, y, z) in [(0.03f32, 0.14f32, -0.2f32), (-0.03, -0.14, 0.2)] {
                b.figura("pe", &r, &[macia(&escala(&[[-0.40, 0.17], [-0.10, 0.12], [0.12, 0.02], [0.40, -0.05], [0.46, -0.17], [0.0, -0.19], [-0.42, -0.19], [-0.45, 0.0]], 1.0, 1.0, [x, y]))], z, Vulto::Fofo(0.8)).tom = 0.05;
                b.figura("sola", &k, &[vec![[x - 0.45, y - 0.16], [x + 0.47, y - 0.16], [x + 0.46, y - 0.24], [x - 0.06, y - 0.24], [x - 0.10, y - 0.21], [x - 0.18, y - 0.21], [x - 0.20, y - 0.26], [x - 0.45, y - 0.26]]], z + 0.05, Vulto::Chapa(0.04, 0.03));
                b.figura("boca", &k, &[roda(x - 0.25, y + 0.145, 0.16, 0.045)], z + 0.2, Vulto::Chapa(0.01, 0.02)).tom = -0.1;
                b.caixa("fivela", &o, [x + 0.02, y + 0.03, z + 0.25], [0.05, 0.05, 0.02]).tom = 0.1;
            }
            f([0.0; 3], &["pe", "sola", "boca"])
        }
        "botas" | "botas_altas" | "botas_metal" => {
            let metal = nome == "botas_metal";
            let (r, k, o) = (b.cor(c, if metal { "aco" } else { "couro" }, metal)?, b.cor(d, if metal { "ouro" } else { "marrom_escuro" }, metal)?, b.cor("", "ouro", true)?);
            // De perfil, com a ponta para a direita.
            b.figura("cano", &r, &[macia(&[[-0.28, 0.40], [0.10, 0.40], [0.09, 0.10], [0.12, -0.10], [0.0, -0.32], [-0.26, -0.32], [-0.31, -0.10], [-0.26, 0.10]])], 0.0, Vulto::Fofo(0.8)).tom = 0.03;
            b.figura("pe", &r, &[macia(&[[-0.28, -0.12], [0.05, -0.08], [0.22, -0.16], [0.44, -0.24], [0.48, -0.40], [0.20, -0.42], [-0.28, -0.42], [-0.32, -0.28]])], 0.03, Vulto::Fofo(0.8)).tom = 0.03;
            b.figura("sola", &k, &[vec![[-0.33, -0.40], [0.49, -0.40], [0.49, -0.48], [0.02, -0.48], [-0.04, -0.45], [-0.12, -0.45], [-0.14, -0.50], [-0.33, -0.50]]], 0.12, Vulto::Chapa(0.04, 0.03)).tom = -0.05;
            if nome != "botas_altas" {
                b.via("dobra", &k, &[[-0.31, 0.40, 0.0], [0.13, 0.40, 0.0]], &[[0.0, 0.085, 0.16], [1.0, 0.085, 0.16]], 1.2).tampa = [0.5, 0.5];
            }
            b.via("correia", &k, &[[-0.32, -0.12, 0.18], [-0.10, -0.12, 0.30], [0.13, -0.10, 0.18]], &[[0.0, 0.04, 0.03], [1.0, 0.04, 0.03]], 1.0);
            b.caixa("fivela", &o, [-0.08, -0.115, 0.34], [0.055, 0.06, 0.02]).tom = 0.1;
            if metal {
                for (x, y) in [(0.16f32, -0.18f32), (0.27, -0.22)] {
                    b.risco(&[[x, y + 0.02, 0.4], [x + 0.05, y - 0.16, 0.4]], -1, 24);
                }
            } else {
                b.risco(&[[0.24, -0.20, 0.4], [0.22, -0.36, 0.4]], -1, 28);
            }
            b.risco(&[[-0.20, 0.26, 0.4], [-0.21, 0.02, 0.4]], 1, 28);
            if nome == "botas_altas" {
                // Cano comprido: o que está acima do tornozelo sobe.
                b.figura("cano_alto", &r, &[macia(&[[-0.29, 0.70], [0.13, 0.70], [0.12, 0.52], [0.10, 0.26], [-0.28, 0.26], [-0.30, 0.52]])], 0.01, Vulto::Fofo(0.8)).tom = 0.03;
                b.via("dobra", &k, &[[-0.32, 0.66, 0.0], [0.16, 0.66, 0.0]], &[[0.0, 0.11, 0.17], [1.0, 0.11, 0.17]], 1.2).tampa = [0.5, 0.5];
            }
            f([0.0; 3], &["cano", "pe", "sola"])
        }
        "faixa" => {
            let (r, o) = (b.cor(c, "vermelho", false)?, b.cor(d, "vinho", false)?);
            for (x, g) in [(0.10f32, 0.30f32), (-0.02, 0.05)] {
                b.figura("ponta", &r, &[vec![[x - 0.08, 0.10], [x + 0.08, 0.10], [x + g + 0.08, -0.44], [x + g, -0.36], [x + g - 0.09, -0.46]]], 0.10, Vulto::Fofo(0.7)).tom = 0.02;
                b.risco(&[[x, 0.02, 0.4], [x + g * 0.85, -0.32, 0.4]], -1, 24);
            }
            b.via("volta", &r, &[[-0.48, 0.22, 0.0], [-0.20, 0.16, 0.14], [0.10, 0.16, 0.16], [0.48, 0.24, 0.0]], &[[0.0, 0.12, 0.08], [0.5, 0.13, 0.09], [1.0, 0.12, 0.08]], 1.4).tampa = [0.4, 0.4];
            b.risco(&[[-0.42, 0.20, 0.4], [-0.10, 0.13, 0.4], [0.36, 0.18, 0.4]], -1, 20);
            b.bola("no", &o, [0.06, 0.15, 0.28], [0.12, 0.13, 0.07]).tom = 0.08;
            f([0.0; 3], &["volta", "ponta", "no"])
        }
        "bolsa" => {
            let (k, o) = (b.cor(c, "couro", false)?, b.cor(d, "ouro", true)?);
            b.via("alca", &k, &[[-0.34, 0.06, -0.05], [-0.26, 0.42, -0.05], [0.0, 0.52, -0.05], [0.26, 0.42, -0.05], [0.34, 0.06, -0.05]], &[[0.0, 0.040, 0.04], [1.0, 0.040, 0.04]], 0.9);
            b.figura("corpo", &k, &[macia(&[[-0.38, 0.10], [0.38, 0.10], [0.44, -0.22], [0.32, -0.46], [-0.32, -0.46], [-0.44, -0.22]])], 0.0, Vulto::Fofo(0.75)).tom = 0.02;
            b.figura("aba", &k, &[macia(&[[-0.40, 0.14], [0.40, 0.14], [0.40, -0.06], [0.16, -0.20], [-0.16, -0.20], [-0.40, -0.06]])], 0.24, Vulto::Fofo(0.4)).tom = 0.12;
            b.risco(&[[-0.36, -0.04, 0.6], [-0.15, -0.155, 0.6], [0.15, -0.155, 0.6], [0.36, -0.04, 0.6]], -1, 28);
            b.bola("fecho", &o, [0.0, -0.17, 0.46], [0.07, 0.07, 0.04]).tom = 0.1;
            Feitio { olhar: [0.0; 3], chave: vec!["corpo".into(), "aba".into(), "alca".into()], furo: true }
        }
        "asas" => {
            let (r, p) = (b.cor(c, "vinho", false)?, b.cor(d, "marrom_escuro", false)?);
            for s in [1.0f32, -1.0] {
                // Do ombro ao pulso, do pulso à ponta, e a barra em arcos entre os dedos.
                let pulso = [0.20, 0.37];
                let pontas = [[0.55, -0.06], [0.40, -0.30], [0.22, -0.35], [0.06, -0.22]];
                let mut l: Vec<P2> = vec![[0.03, -0.02], pulso, [0.37, 0.29]];
                for (i, q) in pontas.iter().enumerate() {
                    if i > 0 {
                        let a = pontas[i - 1];
                        for k in 1..4 {
                            // Arco puxado para o pulso.
                            let t = k as f32 / 4.0;
                            let f = 0.34 * (t * (1.0 - t) * 4.0);
                            let m = [a[0] + (q[0] - a[0]) * t, a[1] + (q[1] - a[1]) * t];
                            l.push([m[0] + (pulso[0] - m[0]) * f, m[1] + (pulso[1] - m[1]) * f]);
                        }
                    }
                    l.push(*q);
                }
                b.figura("pele", &r, &[l.iter().map(|q| [q[0] * s, q[1]]).collect::<Vec<P2>>()], 0.0, Vulto::Chapa(0.05, 0.08)).tom = 0.10;
                for q in &pontas[1..3] {
                    b.risco(&[[pulso[0] * s, pulso[1], 0.2], [q[0] * s, q[1], 0.2]], -2, 20);
                }
                b.via("dedo", &p, &[[pulso[0] * s, pulso[1], 0.06], [0.38 * s, 0.29, 0.06], [0.54 * s, -0.04, 0.05]], &[[0.0, 0.040, 0.04], [1.0, 0.016, 0.02]], 0.7).tom = 0.10;
                b.via("braco", &p, &[[0.02 * s, -0.06, 0.07], [pulso[0] * s, pulso[1], 0.07]], &[[0.0, 0.056, 0.05], [1.0, 0.046, 0.046]], 1.0).tom = 0.10;
                b.via("garra", &p, &[[pulso[0] * s, pulso[1], 0.07], [0.17 * s, 0.50, 0.07]], &[[0.0, 0.040, 0.04], [1.0, 0.005, 0.005]], 0.3).tom = 0.15;
            }
            f([0.0; 3], &["pele", "dedo", "braco"])
        }
        "tiara" => {
            let (o, g) = (b.cor(c, "ouro", true)?, b.cor(d, "azul_claro", false)?);
            b.via("arco", &o, &[[-0.44, -0.28, -0.20], [-0.34, -0.08, 0.10], [0.0, 0.02, 0.28], [0.34, -0.08, 0.10], [0.44, -0.28, -0.20]], &[[0.0, 0.045, 0.03], [0.5, 0.062, 0.03], [1.0, 0.045, 0.03]], 0.9).tom = 0.05;
            for s in [1.0f32, -1.0] {
                b.via("voluta", &o, &[[s * 0.32, -0.06, 0.14], [s * 0.22, 0.16, 0.20], [s * 0.08, 0.16, 0.26]], &[[0.0, 0.040, 0.03], [1.0, 0.030, 0.03]], 0.75).tom = 0.05;
            }
            b.figura("ponta", &o, &[vec![[-0.13, 0.06], [0.0, 0.40], [0.13, 0.06], [0.0, -0.06]]], 0.30, Vulto::Vinco(0.4)).tom = 0.08;
            lapidada(b, "pedra", &g, [0.0, 0.10, 0.42], 0.12);
            f([0.0; 3], &["arco", "ponta", "pedra"])
        }
        "kabuto" => {
            let (m, o, v) = (b.cor(c, "vinho", true)?, b.cor(d, "ouro", true)?, b.cor("", "preto", false)?);
            // Protetor de nuca em lâminas que abrem para baixo, atrás do rosto vazio.
            for (k, (y, l)) in [(-0.42f32, 0.47f32), (-0.26, 0.42), (-0.10, 0.37)].into_iter().enumerate() {
                b.figura("nuca", &m, &[macia(&[[-l, y - 0.06], [-l * 0.90, y + 0.12], [l * 0.90, y + 0.12], [l, y - 0.06], [0.0, y - 0.10]])], -0.06 + 0.03 * k as f32, Vulto::Fofo(0.6)).tom = if k % 2 == 0 { -0.05 } else { 0.06 };
            }
            b.figura("vao", &v, &[macia(&[[-0.23, 0.02], [0.23, 0.02], [0.21, -0.26], [0.0, -0.42], [-0.21, -0.26]])], 0.36, Vulto::Chapa(0.02, 0.04)).tom = -0.12;
            b.torno("cupula", &m, &[[0.0, 0.35], [0.10, 0.35], [0.22, 0.31], [0.33, 0.21], [0.39, 0.10], [0.41, 0.01]]).tampa = [0.0, 0.0];
            b.via("aba", &o, &[[-0.36, -0.02, 0.10], [0.0, 0.03, 0.42], [0.36, -0.02, 0.10]], &[[0.0, 0.045, 0.05], [1.0, 0.045, 0.05]], 1.1).tom = 0.05;
            for s in [1.0f32, -1.0] {
                b.figura("chifre", &o, &[faixa(&[([s * 0.03, 0.13], 0.045), ([s * 0.20, 0.24], 0.055), ([s * 0.34, 0.42], 0.045), ([s * 0.37, 0.62], 0.006)])], 0.40, Vulto::Chapa(0.04, 0.05)).tom = 0.08;
            }
            b.bola("disco", &o, [0.0, 0.14, 0.42], [0.075, 0.075, 0.04]).tom = 0.12;
            f([4.0, 0.0, 0.0], &["cupula", "nuca", "chifre"])
        }
        "faixa_testa" => {
            let r = b.cor(c, "vermelho", false)?;
            let o = b.cor(d, "creme", false)?;
            for (x, y) in [(0.34f32, -0.44f32), (0.50, -0.28)] {
                b.figura("ponta", &r, &[vec![[0.30, 0.06], [0.42, 0.10], [x + 0.09, y + 0.04], [x - 0.08, y - 0.05]]], -0.05, Vulto::Fofo(0.8)).tom = -0.02;
            }
            b.via("fundo", &r, &[[-0.42, 0.14, -0.10], [0.0, 0.26, -0.30], [0.38, 0.14, -0.10]], &[[0.0, 0.075, 0.03], [1.0, 0.075, 0.03]], 0.9).tom = -0.16;
            b.via("faixa", &r, &[[-0.44, 0.12, 0.0], [-0.24, 0.0, 0.22], [0.0, -0.03, 0.30], [0.22, 0.02, 0.22], [0.40, 0.12, 0.0]], &[[0.0, 0.105, 0.04], [0.5, 0.125, 0.04], [1.0, 0.105, 0.04]], 1.0).tom = 0.06;
            b.bola("no", &r, [0.40, 0.10, 0.06], [0.09, 0.10, 0.07]).tom = 0.10;
            b.figura("disco", &o, &[roda(-0.02, -0.02, 0.075, 0.075)], 0.36, Vulto::Chapa(0.02, 0.02)).tom = 0.05;
            f([0.0; 3], &["faixa", "ponta", "no"])
        }
        "bandana" => {
            let (r, o) = (b.cor(c, "vermelho", false)?, b.cor(d, "creme", false)?);
            for (x, y) in [(0.30f32, -0.42f32), (0.47, -0.30)] {
                b.figura("ponta", &r, &[vec![[0.32, -0.06], [0.42, 0.0], [x + 0.08, y + 0.04], [x - 0.08, y - 0.04]]], -0.05, Vulto::Fofo(0.8)).tom = 0.0;
            }
            b.figura("pano", &r, &[macia(&[[-0.44, -0.10], [-0.36, 0.22], [-0.05, 0.40], [0.28, 0.28], [0.40, -0.02], [0.0, -0.06]])], 0.0, Vulto::Fofo(0.8)).tom = 0.05;
            b.via("aba", &r, &[[-0.46, -0.12, 0.06], [-0.04, -0.05, 0.22], [0.40, -0.03, 0.06]], &[[0.0, 0.065, 0.05], [1.0, 0.065, 0.05]], 1.2).tom = 0.10;
            b.bola("no", &r, [0.40, -0.03, 0.10], [0.085, 0.095, 0.07]).tom = 0.10;
            for (x, y) in [(-0.22f32, 0.14f32), (0.02, 0.23), (0.20, 0.10), (-0.03, 0.06)] {
                b.figura("pinta", &o, &[roda(x, y, 0.045, 0.045)], 0.33, Vulto::Chapa(0.01, 0.02)).tom = 0.08;
            }
            f([0.0; 3], &["pano", "aba", "ponta"])
        }
        "mascara" => {
            let (r, o) = (b.cor(c, "azul_escuro", false)?, b.cor(d, "preto", false)?);
            b.figura("pano", &r, &[macia(&[[-0.42, 0.24], [-0.14, 0.18], [0.0, 0.27], [0.14, 0.18], [0.42, 0.24], [0.36, -0.12], [0.0, -0.44], [-0.36, -0.12]])], 0.0, Vulto::Fofo(0.8)).tom = 0.06;
            for s in [1.0f32, -1.0] {
                b.via("tira", &o, &[[s * 0.38, 0.18, 0.0], [s * 0.50, 0.30, -0.1]], &[[0.0, 0.045, 0.03], [1.0, 0.040, 0.03]], 0.9);
                b.risco(&[[s * 0.34, 0.10, 0.4], [s * 0.05, 0.02, 0.4]], -1, 20);
                b.risco(&[[s * 0.30, -0.06, 0.4], [s * 0.05, -0.12, 0.4]], -1, 24);
            }
            b.risco(&[[0.0, 0.22, 0.5], [0.0, -0.30, 0.5]], 1, 24);
            f([0.0; 3], &["pano", "tira"])
        }
        "tapa_olho" => {
            let (p, k) = (b.cor(c, "preto", false)?, b.cor(d, "couro", false)?);
            b.aro("tira", &k, [0.0, 0.14, 0.0], [0.45, 0.24], 0.034, 0.9);
            b.figura("tapa", &p, &[macia(&escala(&[[-0.27, 0.15], [0.0, 0.21], [0.27, 0.15], [0.26, -0.10], [0.0, -0.32], [-0.26, -0.10]], 0.92, 0.92, [-0.12, -0.10]))], 0.05, Vulto::Fofo(0.6)).tom = 0.20;
            b.risco(&escala(&[[-0.17, 0.09], [0.0, 0.13], [0.17, 0.09], [0.16, -0.07], [0.0, -0.21], [-0.16, -0.07], [-0.17, 0.09]], 1.0, 1.0, [-0.12, -0.10]).iter().map(|p| [p[0], p[1], 0.5]).collect::<Vec<_>>(), 1, 24);
            Feitio { olhar: [0.0; 3], chave: vec!["tapa".into(), "tira".into()], furo: true }
        }
        "chifres" => {
            let (k, o) = (b.cor(c, "osso", false)?, b.cor(d, "ouro", true)?);
            for s in [1.0f32, -1.0] {
                b.via("chifre", &k, &[[s * 0.12, -0.36, 0.0], [s * 0.40, -0.26, 0.0], [s * 0.47, 0.08, 0.0], [s * 0.28, 0.44, 0.0]], &[[0.0, 0.125, 0.12], [0.45, 0.098, 0.095], [1.0, 0.008, 0.008]], 0.4).tom = 0.03;
                b.via("anel", &o, &[[s * 0.10, -0.37, 0.0], [s * 0.18, -0.345, 0.0]], &[[0.0, 0.145, 0.14], [1.0, 0.14, 0.135]], 1.4).tom = 0.05;
                for (x, y) in [(0.31f32, -0.32f32), (0.44, -0.15), (0.465, 0.05)] {
                    let (nx, ny) = (x - 0.10, y - 0.10);
                    let l = (nx * nx + ny * ny).sqrt();
                    b.risco(&[[s * (x - nx / l * 0.10), y - ny / l * 0.10, 0.3], [s * (x + nx / l * 0.10), y + ny / l * 0.10, 0.3]], -1, 24);
                }
            }
            f([0.0; 3], &["chifre", "anel"])
        }
        "capa" | "capa_curta" => {
            let (r, o, v) = (b.cor(c, "vermelho", false)?, b.cor(d, "ouro", true)?, b.cor("", "preto", false)?);
            // A curta abre mais e para antes.
            let (kx, ky) = if nome == "capa_curta" { (1.12, 0.70) } else { (1.0, 1.0) };
            let l: Vec<P2> = [[-0.20, 0.38], [0.20, 0.38], [0.30, 0.10], [0.42, -0.48], [0.26, -0.42], [0.14, -0.50], [0.0, -0.43], [-0.14, -0.50], [-0.26, -0.42], [-0.42, -0.48], [-0.30, 0.10]].iter().map(|p: &P2| if p[1] < 0.3 { [p[0] * kx, 0.38 + (p[1] - 0.38) * ky] } else { *p }).collect();
            b.figura("pano", &r, &[l], 0.0, Vulto::Fofo(0.6)).tom = 0.03;
            for (x, t) in [(-0.10f32, -1), (0.12, -1), (-0.05, 1), (0.22, -1), (-0.22, 1)] {
                b.risco(&[[x * 0.7, 0.22, 0.5], [x * 1.45, 0.38 - 0.78 * ky, 0.5]], t, 20);
            }
            b.figura("gola", &r, &[macia(&[[-0.24, 0.40], [0.0, 0.28], [0.24, 0.40], [0.18, 0.50], [0.0, 0.42], [-0.18, 0.50]])], 0.16, Vulto::Fofo(0.8)).tom = 0.10;
            b.figura("vao", &v, &[roda(0.0, 0.46, 0.12, 0.045)], 0.10, Vulto::Chapa(0.02, 0.02)).tom = -0.1;
            b.bola("broche", &o, [0.0, 0.32, 0.28], [0.065, 0.065, 0.04]).tom = 0.12;
            f([0.0; 3], &["pano", "gola", "broche"])
        }
        "cinto" => {
            let (k, o) = (b.cor(c, "couro", false)?, b.cor(d, "ouro", true)?);
            // Aro deitado visto de cima e a ponta solta.
            let l: Vec<P3> = (0..=28).map(|i| { let (s, q) = (i as f32 / 28.0 * TAU).sin_cos(); [s * 0.48, 0.0, q * 0.48] }).collect();
            b.via("couro", &k, &l, &[[0.0, 0.028, 0.10], [1.0, 0.028, 0.10]], 0.0).quina = 5.0;
            b.figura("fivela", &o, &[placa([0.0, 0.0], 0.17, 0.15, 0.04), placa([0.0, 0.0], 0.085, 0.07, 0.01)], 0.53, Vulto::Chapa(0.03, 0.03)).tom = 0.08;
            b.via("pino", &o, &[[0.0, 0.0, 0.57], [0.15, 0.0, 0.57]], &[[0.0, 0.022, 0.02], [1.0, 0.022, 0.02]], 0.6);
            for x in [0.25f32, 0.33] {
                b.risco(&[[x, 0.0, 0.6]], -2, 24);
            }
            f([28.0, 0.0, 0.0], &["couro", "fivela"])
        }
        "mochila" => {
            let (r, k, o) = (b.cor(c, "marrom", false)?, b.cor(d, "couro", false)?, b.cor("", "ouro", true)?);
            b.via("rolo", &k, &[[-0.34, 0.40, 0.0], [0.34, 0.40, 0.0]], &[[0.0, 0.10, 0.10], [1.0, 0.10, 0.10]], 1.0).tampa = [0.3, 0.3];
            b.figura("corpo", &r, &[macia(&[[-0.30, 0.30], [0.30, 0.30], [0.36, 0.0], [0.36, -0.38], [0.24, -0.48], [-0.24, -0.48], [-0.36, -0.38], [-0.36, 0.0]])], 0.0, Vulto::Fofo(0.75));
            b.figura("aba", &r, &[macia(&[[-0.33, 0.34], [0.33, 0.34], [0.36, 0.06], [0.18, -0.06], [-0.18, -0.06], [-0.36, 0.06]])], 0.22, Vulto::Fofo(0.35)).tom = 0.12;
            for x in [-0.17f32, 0.17] {
                b.via("tira", &k, &[[x, 0.32, 0.36], [x, -0.18, 0.40]], &[[0.0, 0.035, 0.02], [1.0, 0.035, 0.02]], 0.8);
                b.caixa("fivela", &o, [x, -0.12, 0.44], [0.05, 0.05, 0.02]);
            }
            b.figura("bolso", &k, &[placa([0.0, -0.32], 0.20, 0.11, 0.03)], 0.30, Vulto::Chapa(0.06, 0.04));
            f([0.0; 3], &["corpo", "aba", "tira"])
        }
        "aljava" => {
            let (k, v, o, l) = (b.cor(c, "couro", false)?, b.cor(d, "vermelho", false)?, b.cor("", "ouro", true)?, b.cor("", "madeira", false)?);
            for (i, (x, h)) in [(-0.10f32, 0.44f32), (0.02, 0.54), (0.12, 0.42)].into_iter().enumerate() {
                b.via("haste", &l, &[[x, 0.10, -0.02], [x * 1.3, h - 0.12, -0.02]], &[[0.0, 0.02, 0.02], [1.0, 0.02, 0.02]], 0.6);
                let c = x * 1.35;
                b.figura("penas", &v, &[vec![[c, h - 0.22], [c - 0.065, h - 0.15], [c - 0.065, h], [c, h - 0.06], [c + 0.065, h], [c + 0.065, h - 0.15]]], 0.02 * i as f32, Vulto::Quilha(0.4)).tom = 0.05;
            }
            b.via("couro", &k, &[[0.0, -0.52, 0.0], [0.0, 0.16, 0.0]], &[[0.0, 0.11, 0.11], [1.0, 0.18, 0.15]], 1.0).tampa = [0.5, 0.0];
            for (y, r) in [(0.13f32, 0.19f32), (-0.36, 0.135)] {
                b.via("aro", &o, &[[0.0, y - 0.035, 0.0], [0.0, y + 0.035, 0.0]], &[[0.0, r, r * 0.85], [1.0, r, r * 0.85]], 1.0);
            }
            b.risco(&[[-0.10, -0.24, 0.3], [0.12, 0.02, 0.3]], -1, 24);
            f([0.0, 0.0, -24.0], &["couro", "penas", "aro"])
        }
        "anel" => {
            let (g, o) = (b.cor(c, "verde", false)?, b.cor(d, "ouro", true)?);
            b.aro("aro", &o, [0.0, -0.16, 0.0], [0.27, 0.27], 0.062, 1.3);
            b.figura("garras", &o, &[vec![[-0.17, 0.20], [-0.10, 0.02], [0.10, 0.02], [0.17, 0.20], [0.09, 0.13], [-0.09, 0.13]]], 0.05, Vulto::Chapa(0.05, 0.04)).tom = 0.05;
            lapidada(b, "pedra", &g, [0.0, 0.26, 0.0], 0.24);
            b.brilho([-0.09, 0.35, 0.24], [0.035, 0.025], 0.0);
            Feitio { olhar: [0.0; 3], chave: vec!["aro".into(), "pedra".into()], furo: true }
        }
        "amuleto" => {
            let (g, o) = (b.cor(c, "vermelho", false)?, b.cor(d, "ouro", true)?);
            b.via("corrente", &o, &[[-0.05, -0.04, 0.0], [-0.30, 0.18, 0.0], [-0.30, 0.42, 0.0], [0.0, 0.50, 0.0], [0.30, 0.42, 0.0], [0.30, 0.18, 0.0], [0.05, -0.04, 0.0]], &[[0.0, 0.026, 0.026], [1.0, 0.026, 0.026]], 0.7).tom = 0.04;
            b.figura("moldura", &o, &[escala(&estrela([0.0, 0.0], 8, 0.25, 0.86), 1.0, 1.0, [0.0, -0.24])], 0.04, Vulto::Fofo(0.45)).tom = 0.03;
            b.bola("pedra", &g, [0.0, -0.24, 0.12], [0.145, 0.145, 0.08]).tom = 0.08;
            b.brilho([-0.05, -0.18, 0.20], [0.04, 0.03], 30.0);
            Feitio { olhar: [0.0; 3], chave: vec!["corrente".into(), "moldura".into(), "pedra".into()], furo: true }
        }
        _ => match crate::equipamentos::receita(b, nome, c, d)? {
            Some(f) => f,
            None => return crate::objetos::receita(b, nome, c, d),
        },
    })
}

/// Recado para um nome fora do catálogo: o mais parecido, ou a lista toda.
pub(crate) fn desconhecido(n: &str) -> String {
    let nomes = ITENS.map(|i| i.0);
    let perto = crate::nomes::parecido(n, &nomes).map(|x| format!(" Quis dizer '{x}'?")).unwrap_or_default();
    format!("item '{n}' fora do catálogo.{perto} Nomes: {}. O que não está aqui se descreve em formas: veja `item` com `modelo`", nomes.join(", "))
}
