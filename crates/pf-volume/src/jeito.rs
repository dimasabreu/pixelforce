//! O adjetivo que muda a forma de uma arma, e não só a cor: longa, larga, quebrada, rúnica, em chamas. A receita dela
//! fica como está; muda o que ela escreveu. Por isso o ícone e a arma na mão saem iguais, e `--descreve` mostra o
//! resultado em formas.

use crate::criar::{cor, P3};
use crate::figura::{Contorno, Vulto};
use crate::item::{faixa, macia, Bancada, Feitio, Passo, P2};
use crate::nomes::{achar, liga, limpar};
use crate::oficios::{tema, Tema};
use crate::receitas::{escala, receita};
use pf_core::color::{hex, oklch, oklch_to_rgb, Rgb};
use pf_core::Res;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Jeito {
    Longa,
    Curta,
    Larga,
    Fina,
    Grande,
    Pequena,
    Elfica,
    Quebrada,
    Gasta,
    Serrilhada,
    Espinhosa,
    Ornada,
    Runica,
    Demoniaca,
    Caveira,
    Chamas,
    Gelo,
    Raio,
    Veneno,
    Luz,
    Par,
}
use Jeito::*;

/// (jeito, como se escreve num pedido, outras palavras que o pedem).
const JEITOS: [(Jeito, &str, &str); 21] = [
    (Longa, "longa", "longo comprida comprido alongada alongado long"),
    (Curta, "curta", "curto short"),
    (Larga, "larga", "largo grossa grosso pesada pesado wide broad thick heavy"),
    (Fina, "fina", "fino estreita estreito delgada delgado leve thin slim slender narrow"),
    (Grande, "gigante", "grande enorme imensa imenso colossal big large great huge giant oversized duas_maos two_handed"),
    (Pequena, "pequena", "pequeno pequenina pequenino mini miuda miudo small tiny little"),
    (Elfica, "elfica", "elfico elven elvish"),
    (Quebrada, "quebrada", "quebrado partida partido lascada lascado broken shattered"),
    (Gasta, "enferrujada", "enferrujado velha velho antiga antigo gasta gasto surrada surrado oxidada oxidado old ancient rusty rusted worn"),
    (Serrilhada, "serrilhada", "serrilhado serrada serrado dentada dentado serrated jagged"),
    (Espinhosa, "espinhosa", "espinhoso espinhos espinho farpada farpado farpas cravos pregos spiked spiky spikes thorny barbed"),
    (Ornada, "ornamentada", "ornamentado ornada ornado decorada decorado enfeitada enfeitado trabalhada trabalhado cerimonial nobre real joia joias lendaria lendario epica epico royal ornate jeweled legendary epic"),
    (Runica, "runica", "runico runas runa runed runic runes rune"),
    (Demoniaca, "demoniaca", "demoniaco diabolica diabolico demonic demon devilish"),
    (Caveira, "caveira", "caveiras cranio cranios morte skull skulls death"),
    (Chamas, "flamejante", ""),
    (Gelo, "gelada", ""),
    (Raio, "eletrica", ""),
    (Veneno, "envenenada", ""),
    (Luz, "sagrada", ""),
    (Par, "par", "dupla duplas duas dois 2 gemeas gemeos pares cada_mao dual twin double two pair each_hand hand_each"),
];

/// Nomes que já dizem o jeito: gládio é a espada curta e larga.
const APELIDOS: [(&str, &[Jeito]); 9] = [
    ("gladio gladius", &[Curta, Larga]),
    ("shortsword machadinha hatchet handaxe machado_mao azagaia javelin bacamarte trabuco carabina shortbow blunderbuss", &[Curta]),
    ("longsword longbow pique pike", &[Longa]),
    ("broadsword", &[Larga]),
    ("facao machete", &[Longa, Larga]),
    ("faca knife", &[Fina]),
    ("espada_treino", &[]),
    ("lamina_oculta", &[Curta, Fina]),
    ("espadas_gemeas", &[Par]),
];

/// O jeito que a palavra pede.
pub(crate) fn jeito(palavra: &str) -> Option<Jeito> {
    let l = limpar(palavra);
    let serve = |x: &str| JEITOS.iter().find(|j| j.1 == x || (!x.is_empty() && j.2.split(' ').any(|p| p == x))).map(|j| j.0);
    serve(&l).or_else(|| l.strip_suffix('s').and_then(serve))
}
/// Os que o próprio nome da arma traz.
pub(crate) fn do_apelido(palavra: &str) -> &'static [Jeito] {
    let l = limpar(palavra);
    let serve = |x: &str| APELIDOS.iter().find(|a| a.0.split(' ').any(|p| p == x)).map(|a| a.1);
    serve(&l).or_else(|| l.strip_suffix('s').and_then(serve)).unwrap_or(&[])
}
/// O que o tema põe em volta da arma, além da cor.
pub(crate) fn do_tema(nomes: &str) -> Option<Jeito> {
    Some(match nomes.split(' ').next()? { "fogo" => Chamas, "gelo" => Gelo, "raio" => Raio, "veneno" => Veneno, "sagrado" => Luz, _ => return None })
}
/// "Com runas azuis", "de espinhos": a palavra é uma coisa, e a cor que vem depois é dela.
pub(crate) fn e_coisa(palavra: &str) -> bool {
    matches!(limpar(palavra).as_str(), "runas" | "runa" | "runes" | "rune" | "espinhos" | "espinho" | "cravos" | "pregos" | "farpas" | "spikes" | "caveira" | "caveiras" | "cranio" | "cranios" | "skull" | "skulls" | "joias" | "joia" | "jewels")
}
/// O tema que os adjetivos trazem.
pub(crate) fn tema_de(l: &[Jeito]) -> Option<&'static Tema> {
    tema(l.iter().find_map(|j| Some(match j { Chamas => "fogo", Gelo => "gelo", Raio => "raio", Veneno => "veneno", Luz => "sagrado", _ => return None }))?)
}
/// Cor da cabeça de uma arma do tema. A faísca é amarela e a chama, laranja: na lâmina da mesma cor elas não se veriam.
pub(crate) fn cor_do_tema(t: &Tema) -> &'static str {
    match do_tema(t.nomes) { Some(Raio) => "#86aefc", Some(Chamas) => "#ffdc64", _ => t.magia }
}
/// "Espada longa com runas" → (espada, [longa, rúnica]). O que não se entende volta como veio, sem jeito nenhum.
pub(crate) fn ler(n: &str) -> (String, Vec<Jeito>) {
    let como_veio = || (n.to_string(), vec![]);
    let armas = crate::armas::ARMAS.map(|a| a.0);
    let do_nome = |k: &'static str, p: &str| {
        let mut l = vec![];
        for j in do_apelido(p) {
            juntar(k, &mut l, *j);
        }
        l
    };
    if let Some(k) = achar(n, &armas) {
        let l = do_nome(k, n);
        return if l.is_empty() { como_veio() } else { (k.into(), l) };
    }
    // O maior começo que forma um nome é a arma: "machado_grande enferrujado" não é um machado gigante.
    let pal: Vec<&str> = n.split_whitespace().filter(|p| !liga(&limpar(p))).collect();
    let Some((k, nome, resto)) = (1..pal.len()).rev().find_map(|i| { let nome = pal[..i].join(" "); achar(&nome, &armas).filter(|k| *k != "nenhuma").map(|k| (k, nome, &pal[i..])) }) else { return como_veio() };
    let mut l = do_nome(k, &nome);
    if resto.iter().all(|p| jeito(p).is_some_and(|j| juntar(k, &mut l, j))) { (k.into(), l) } else { como_veio() }
}
/// Os adjetivos que mudam a forma desta arma do catálogo, como se escrevem num pedido.
pub fn adjetivos(arma: &str) -> Vec<&'static str> {
    JEITOS.iter().filter(|j| cabe(arma, j.0) || ja_e(arma, j.0)).map(|j| if j.0 == Par { "em par" } else { j.1 }).collect()
}
pub(crate) fn nome(j: Jeito) -> &'static str {
    JEITOS.iter().find(|x| x.0 == j).map_or("", |x| x.1)
}

#[derive(Clone, Copy, PartialEq)]
enum Tipo {
    /// Lâmina com guarda: tudo o que passa da guarda é cabeça.
    Lamina,
    /// Haste com alguma coisa na ponta.
    Haste,
    /// Arco: cresce para os dois lados da mão.
    Arco,
    /// Cano em pé (mosquete) ou deitado, para +X.
    Cano,
    Deitado,
}

/// Onde cada arma muda de cabo para cabeça, nas medidas da receita: (tipo, fim da pega, começo da cabeça, ponta, nó).
/// O nó é onde vai o enfeite: a guarda da espada, o encontro da lança com o ferro.
fn corpo(arma: &str) -> Option<(Tipo, f32, f32, f32, P3)> {
    Some(match arma {
        "espada" => (Tipo::Lamina, -0.15, -0.15, 0.59, [0.0, -0.15, 0.075]),
        "montante" => (Tipo::Lamina, -0.10, -0.10, 0.70, [0.0, -0.10, 0.075]),
        "adaga" => (Tipo::Lamina, -0.06, -0.06, 0.38, [0.0, -0.06, 0.075]),
        "katana" => (Tipo::Lamina, -0.13, -0.13, 0.66, [0.0, -0.155, 0.135]),
        "cimitarra" => (Tipo::Lamina, -0.16, -0.16, 0.62, [0.0, -0.17, 0.075]),
        "florete" => (Tipo::Lamina, -0.13, -0.13, 0.68, [0.0, -0.18, 0.165]),
        "machado" => (Tipo::Haste, -0.28, -0.01, 0.52, [0.0, 0.26, 0.09]),
        "machado_grande" => (Tipo::Haste, -0.10, -0.01, 0.62, [0.0, 0.26, 0.09]),
        "martelo" => (Tipo::Haste, -0.10, 0.14, 0.50, [0.0, 0.32, 0.17]),
        "maca" => (Tipo::Haste, -0.28, 0.08, 0.62, [0.0, 0.14, 0.08]),
        "clava" => (Tipo::Haste, -0.30, -0.02, 0.50, [0.0, 0.24, 0.15]),
        "lanca" => (Tipo::Haste, -0.08, 0.01, 0.70, [0.0, 0.27, 0.065]),
        "tridente" => (Tipo::Haste, -0.08, 0.21, 0.72, [0.0, 0.27, 0.065]),
        "foice" => (Tipo::Haste, -0.08, 0.32, 0.55, [0.035, 0.42, 0.085]),
        "alabarda" => (Tipo::Haste, -0.12, -0.02, 0.72, [0.0, 0.24, 0.09]),
        "picareta" => (Tipo::Haste, -0.08, 0.08, 0.44, [0.0, 0.37, 0.085]),
        "cajado" => (Tipo::Haste, 0.0, 0.18, 0.60, [0.0, 0.42, 0.0]),
        "varinha" => (Tipo::Haste, -0.24, 0.12, 0.60, [0.0, 0.36, 0.0]),
        "cetro" => (Tipo::Haste, -0.30, 0.12, 0.62, [0.0, 0.42, 0.0]),
        "bengala" => (Tipo::Haste, -0.50, 0.24, 0.56, [0.0, 0.44, 0.0]),
        "chave_inglesa" => (Tipo::Haste, -0.22, 0.10, 0.62, [0.0, 0.26, 0.08]),
        "arco" => (Tipo::Arco, 0.10, 0.10, 0.60, [-0.17, 0.0, 0.07]),
        "mosquete" => (Tipo::Cano, 0.14, 0.14, 0.70, [-0.012, 0.22, 0.09]),
        "pistola" => (Tipo::Deitado, 0.23, 0.23, 0.57, [0.10, 0.08, 0.09]),
        "fuzil" => (Tipo::Deitado, 0.18, 0.18, 0.68, [-0.06, 0.03, 0.10]),
        _ => return None,
    })
}

/// Pedidos que a arma já atende como é: a maça tem cravos, e o cetro, joia.
fn ja_e(arma: &str, j: Jeito) -> bool {
    matches!((arma, j), ("maca" | "clava", Espinhosa) | ("florete", Fina) | ("cetro", Ornada) | ("adagas", Par) | ("montante" | "machado_grande" | "martelo", Larga))
}

/// Este adjetivo muda o desenho desta arma?
pub(crate) fn cabe(arma: &str, j: Jeito) -> bool {
    if ja_e(arma, j) {
        return false;
    }
    let arma = if arma == "adagas" { "adaga" } else { arma };
    let Some((tipo, ..)) = corpo(arma) else { return false };
    let fogo = matches!(tipo, Tipo::Cano | Tipo::Deitado);
    match j {
        Longa | Curta => arma != "bengala",
        Grande | Pequena => !fogo && arma != "bengala",
        Fina if arma == "florete" => false,
        Larga | Fina => tipo == Tipo::Lamina || (tipo == Tipo::Haste && !matches!(arma, "cajado" | "varinha" | "cetro" | "bengala")),
        Elfica => matches!(arma, "espada" | "montante" | "adaga" | "lanca" | "arco"),
        Quebrada => (tipo == Tipo::Lamina && arma != "florete") || (tipo == Tipo::Haste && !matches!(arma, "varinha" | "cetro" | "bengala" | "chave_inglesa")),
        Gasta => !matches!(arma, "varinha" | "cetro"),
        Serrilhada => (tipo == Tipo::Lamina && arma != "florete") || matches!(arma, "machado" | "machado_grande" | "alabarda"),
        Espinhosa => tipo == Tipo::Lamina || (tipo == Tipo::Haste && !matches!(arma, "varinha" | "chave_inglesa")),
        Ornada | Runica => arma != "chave_inglesa" && !(j == Runica && fogo),
        Demoniaca => !fogo && !matches!(arma, "arco" | "chave_inglesa" | "varinha" | "bengala"),
        Caveira => !fogo && !matches!(arma, "arco" | "chave_inglesa" | "picareta"),
        Chamas | Gelo | Raio | Veneno | Luz => tipo == Tipo::Lamina || matches!(arma, "machado" | "machado_grande" | "martelo" | "maca" | "clava" | "lanca" | "tridente" | "alabarda" | "foice"),
        Par => tipo == Tipo::Lamina && arma != "montante" || matches!(arma, "machado" | "maca" | "clava" | "pistola" | "chave_inglesa"),
    }
}

/// Junta um pedido aos que a arma já tem. `false`: ele não muda esta arma.
pub(crate) fn juntar(arma: &str, l: &mut Vec<Jeito>, j: Jeito) -> bool {
    if ja_e(arma, j) {
        return true;
    }
    let contra = |a: Jeito| matches!((a, j), (Longa, Curta) | (Curta, Longa) | (Larga, Fina) | (Fina, Larga) | (Grande, Pequena) | (Pequena, Grande));
    let pode = cabe(arma, j) && !l.iter().any(|a| contra(*a));
    if pode && !l.contains(&j) {
        l.push(j);
        l.sort();
    }
    pode
}

/// O nome com os adjetivos dele, como `Pedido` o guarda: "espada longa runica".
pub(crate) fn escrever(arma: &str, l: &[Jeito]) -> String {
    l.iter().fold(arma.to_string(), |s, j| s + " " + nome(*j))
}

/// Quanto cada parte cresce, e para onde vai cada ponto da receita.
#[derive(Clone, Copy)]
pub(crate) struct Molde {
    tipo: Tipo,
    h0: f32,
    h1: f32,
    topo: f32,
    no: P3,
    /// Comprimento da haste entre a mão e a cabeça.
    cabo: f32,
    alto: f32,
    largo: f32,
    /// Tamanho a mais na mão: no ícone tudo cabe no mesmo quadro.
    pub k: f32,
}
impl Molde {
    pub(crate) fn novo(arma: &str, l: &[Jeito]) -> Option<Molde> {
        let (tipo, h0, h1, topo, no) = corpo(if arma == "adagas" { "adaga" } else { arma })?;
        let mut m = Molde { tipo, h0, h1, topo, no, cabo: 1.0, alto: 1.0, largo: 1.0, k: 1.0 };
        let haste = tipo == Tipo::Haste;
        for j in l {
            match j {
                Longa if haste => m.cabo *= 1.0 + 0.20 / (h1 - h0),
                // Mais comprida sem parecer mais fina: no ícone tudo encolhe para caber.
                Longa if tipo == Tipo::Lamina => (m.alto, m.largo) = (m.alto * if arma == "florete" { 1.16 } else { 1.34 }, m.largo * 1.14),
                Longa => m.alto *= if tipo == Tipo::Arco { 1.26 } else { 1.34 },
                Curta if haste => m.cabo *= (1.0 - 0.17 / (h1 - h0)).max(0.12),
                Curta => m.alto *= match tipo { Tipo::Arco | Tipo::Deitado if arma != "pistola" => 0.66, Tipo::Lamina => 0.58, _ => 0.45 },
                Larga if haste => (m.largo, m.alto) = (m.largo * 1.34, m.alto * 1.18),
                Larga => m.largo *= 1.60,
                Fina if haste => (m.largo, m.alto) = (m.largo * 0.68, m.alto * 0.84),
                Fina => m.largo *= 0.62,
                Grande => (m.largo, m.alto, m.k) = (m.largo * if haste { 1.40 } else { 1.45 }, m.alto * if haste { 1.40 } else { 1.18 }, m.k * 1.08),
                Pequena => (m.largo, m.alto, m.k) = (m.largo * if haste { 0.72 } else { 0.90 }, m.alto * 0.70, m.k * 0.92),
                Elfica if tipo == Tipo::Lamina => m.alto *= 1.08,
                _ => {}
            }
        }
        Some(m)
    }
    /// `cabeca`: o ponto é de uma forma que se move inteira com a cabeça, mesmo a parte que desce abaixo dela.
    pub(crate) fn ponto(&self, p: P3, cabeca: bool) -> P3 {
        let [x, y, z] = p;
        match self.tipo {
            Tipo::Arco => [x, if y.abs() > self.h0 { y.signum() * (self.h0 + (y.abs() - self.h0) * self.alto) } else { y }, z],
            Tipo::Deitado => [if x > self.h1 { self.h1 + (x - self.h1) * self.alto } else { x }, y, z],
            _ => {
                let na_cabeca = cabeca || y > self.h1;
                let y1 = if na_cabeca { self.h0 + (self.h1 - self.h0) * self.cabo + (y - self.h1) * self.alto } else if y > self.h0 { self.h0 + (y - self.h0) * self.cabo } else { y };
                let kx = if na_cabeca { self.largo } else { 1.0 };
                [self.no[0].min(0.0) + (x - self.no[0].min(0.0)) * kx, y1, if cabeca { z * self.grosso() } else { z }]
            }
        }
    }
    fn grosso(&self) -> f32 {
        if self.tipo == Tipo::Haste { (self.largo * self.alto).sqrt() } else { 1.0 }
    }
    fn no(&self) -> P3 {
        let [x, y, _] = self.ponto(self.no, self.tipo == Tipo::Haste);
        [x, y, self.no[2] * self.grosso()]
    }
    fn topo(&self) -> f32 {
        self.ponto([0.0, self.topo, 0.0], true)[1]
    }
    fn base(&self) -> f32 {
        self.ponto([0.0, self.h1, 0.0], true)[1]
    }
    /// Onde o fogo vive numa arma em chamas: os pontos da cabeça dela, de baixo para cima.
    pub(crate) fn fogos(&self) -> Vec<P3> {
        let (a, b) = (self.base(), self.topo());
        let x = self.ponto(self.no, true)[0];
        if self.tipo == Tipo::Lamina { [0.28f32, 0.60, 0.90].map(|t| [0.0, a + (b - a) * t, 0.0]).to_vec() } else { vec![[x - 0.10 * self.largo, self.no()[1], 0.0], [x, b - 0.04, 0.0]] }
    }
}

const DO_CABO: &str = "cabo haste punho pomo guarda copo pega pe ponteira colar clava arco corda empunhadura remate coronha cinta cao vara argola flecha penas boca telha caixa pente luneta suporte";

/// A forma anda com a cabeça da arma?
fn da_cabeca(p: &Passo, m: &Molde) -> bool {
    !p.nome.is_empty() && match m.tipo { Tipo::Haste => !DO_CABO.split(' ').any(|x| x == p.nome) || p.nome == "boca", Tipo::Lamina => p.nome == "lamina", _ => false }
}

/// Aplica o molde ao que a receita escreveu.
fn moldar(p: &mut Passo, m: &Molde) {
    let cabeca = da_cabeca(p, m);
    let em = |q: P3| m.ponto(q, cabeca);
    let g = if cabeca { m.grosso() } else { 1.0 };
    match p.tipo.as_str() {
        "torno" => p.pontos.iter_mut().for_each(|q| q[0] = m.ponto([0.0, q[0], 0.0], cabeca)[1]),
        "via" | "risco" => {
            p.pontos.iter_mut().for_each(|q| *q = em([q[0], q[1], q[2]]).to_vec());
            p.perfil.iter_mut().for_each(|q| (q[1], q[2]) = (q[1] * g, q[2] * g));
            if p.nome == "clava" {
                p.perfil.iter_mut().filter(|q| q[0] > 0.4).for_each(|q| (q[1], q[2]) = (q[1] * m.largo.sqrt(), q[2] * m.largo.sqrt()));
            }
        }
        _ => {
            if let Some(c) = p.centro {
                p.centro = Some(em(c));
            }
            if let (Some(t), true) = (p.tamanho, cabeca) {
                p.tamanho = Some([t[0] * m.largo, t[1] * m.alto, t[2] * g]);
            }
            p.z *= g;
            if cabeca {
                p.vulto = p.vulto.map(|v| v.vezes(g));
            }
            p.contornos.iter_mut().for_each(|c| match c {
                Contorno::Reto(l) | Contorno::Macio(l) => l.iter_mut().for_each(|q| { let r = em([q[0], q[1], 0.0]); *q = [r[0], r[1]]; }),
                // Lâmina curva: a largura é a da tira, e a linha do meio cresce sem se deformar.
                Contorno::Faixa(l) => l.iter_mut().for_each(|q| {
                    let lamina = m.tipo == Tipo::Lamina;
                    let r = em([q[0], q[1], 0.0]);
                    let x = if lamina { q[0] * m.alto.max(0.8) } else { r[0] };
                    *q = [x, r[1], q[2] * if lamina { m.largo } else { g }];
                }),
                Contorno::Roda([cx, cy, rx, ry]) => {
                    let r = em([*cx, *cy, 0.0]);
                    (*cx, *cy, *rx, *ry) = (r[0], r[1], *rx * if cabeca { m.largo } else { 1.0 }, *ry * if cabeca { m.alto } else { 1.0 });
                }
            });
            p.faces.iter_mut().flat_map(|f| f.0.iter_mut()).for_each(|q| *q = em(*q));
        }
    }
}

/// Trecho de dentro do desenho na altura `y`: o mais largo.
fn vao(l: &[P2], y: f32) -> Option<(f32, f32)> {
    let mut x: Vec<f32> = (0..l.len()).filter_map(|i| { let (a, b) = (l[i], l[(i + 1) % l.len()]); ((a[1] > y) != (b[1] > y)).then(|| a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1])) }).collect();
    x.sort_by(f32::total_cmp);
    x.chunks(2).filter(|c| c.len() == 2).map(|c| (c[0], c[1])).max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0)))
}

/// Corta o desenho acima de `y`, em dentes de quem se partiu.
fn partir(l: &[P2], y: f32) -> Vec<P2> {
    let Some((a, b)) = vao(l, y) else { return l.to_vec() };
    let w = b - a;
    let mut o: Vec<P2> = vec![];
    for i in 0..l.len() {
        let (p, q) = (l[i], l[(i + 1) % l.len()]);
        if p[1] <= y {
            o.push(p);
        }
        if (p[1] > y) != (q[1] > y) {
            let x = p[0] + (q[0] - p[0]) * (y - p[1]) / (q[1] - p[1]);
            o.push([x, y]);
            if q[1] > y {
                // Subindo pela borda: daqui até a outra vão os dentes.
                let d: [P2; 4] = [[0.0, 0.10], [0.34, -0.03], [0.52, 0.05], [0.80, -0.10]];
                let sobe = (x - a).abs() < (x - b).abs();
                o.extend(d.iter().map(|k| [if sobe { a + k[0] * w } else { b - k[0] * w }, y + k[1] * if w < 0.12 { 0.7 } else { 1.0 }]));
            }
        }
    }
    o
}

/// Cor de metal ou de pau que apanhou chuva.
fn gasta(c: Rgb, metal: bool) -> Rgb {
    let [l, k, h] = oklch(c);
    if metal { oklch_to_rgb((l * 0.80).min(0.66), k * 0.55 + 0.022, if k > 0.06 { h } else { 52.0 }) } else { oklch_to_rgb(l * 0.86, k * 0.45, h) }
}

/// Monta a receita com os adjetivos do pedido.
pub(crate) fn com_jeito(b: &mut Bancada, arma: &str, c: &str, d: &str, l: &[Jeito]) -> Res<Feitio> {
    let par = l.contains(&Par);
    let (Some(m), false) = (Molde::novo(arma, l), l.is_empty()) else { return receita(b, arma, c, d) };
    let n0 = b.a.formas.len();
    let uma = if arma == "adagas" { "adaga" } else { arma };
    // Quem não disse a cor da arma em chamas quer a do fogo.
    let c = if c.is_empty() && !b.a.cores.contains_key("arma") { tema_de(l).map_or("", cor_do_tema) } else { c };
    let mut f = receita(b, uma, c, d)?;
    let mut feito = b.recolher(n0);
    feito.iter_mut().for_each(|p| moldar(p, &m));
    let tem = |j: Jeito| l.contains(&j);
    if tem(Elfica) {
        elfica(&mut feito, &m, uma);
    }
    if tem(Quebrada) {
        quebrar(&mut feito, &m);
    }
    // Quem disse a cor da arma fica com a que disse.
    let dita = !c.is_empty() || b.a.cores.contains_key("arma");
    if tem(Demoniaca) && !dita {
        for p in feito.iter_mut().filter(|p| p.metal) {
            p.cor = if da_cabeca(p, &m) { "#8a2233" } else { "#4c4358" }.into();
        }
    }
    if tem(Gasta) {
        for p in feito.iter_mut().filter(|p| !p.cor.is_empty()) {
            p.cor = hex(gasta(cor(&p.cor)?, p.metal));
        }
    }
    if tem(Caveira) {
        // Ela toma o lugar do cristal, da guarda ou do anel.
        if matches!(uma, "cajado" | "varinha" | "cetro" | "bengala") {
            feito.retain(|p| !matches!(p.nome.as_str(), "cristal" | "garra" | "estrela" | "gema" | "folha" | "ponta" | "castao") && p.tipo != "brilho");
        }
        f.chave.retain(|k| !matches!(k.as_str(), "guarda" | "copo" | "faixa" | "anel"));
    }
    // O que saiu do desenho não se cobra dele.
    f.chave.retain(|k| feito.iter().any(|p| p.nome.starts_with(k.as_str())) && !(tem(Curta) && uma == "fuzil" && k == "cano"));
    if tem(Caveira) {
        f.chave.push("cranio".into());
    }
    b.refazer(&feito)?;
    enfeitar(b, uma, &m, l, &feito)?;
    if par && b.icone() {
        cruzar(b, n0)?;
        f.olhar = [0.0; 3];
    }
    Ok(f)
}

/// Lâmina em folha de salgueiro e guarda que sobe como asa; no arco, pontas que se enrolam para a frente e folhas de ouro.
fn elfica(l: &mut Vec<Passo>, m: &Molde, arma: &str) {
    if arma == "arco" {
        let em = |x: f32, y: f32| m.ponto([x, y, 0.0], false);
        let meia: [P2; 6] = [[-0.03, 0.72], [0.09, 0.66], [0.17, 0.54], [0.03, 0.37], [-0.13, 0.20], [-0.17, 0.0]];
        for p in l.iter_mut().filter(|p| p.nome == "arco") {
            p.pontos = meia.iter().map(|q| em(q[0], q[1])).chain(meia.iter().rev().skip(1).map(|q| em(q[0], -q[1]))).map(|q| q.to_vec()).collect();
            p.perfil = vec![[0.0, 0.010, 0.010], [0.10, 0.030, 0.030], [0.3, 0.050, 0.050], [0.5, 0.054, 0.054], [0.7, 0.050, 0.050], [0.90, 0.030, 0.030], [1.0, 0.010, 0.010]];
        }
        let ouro = l.iter().find(|p| p.nome == "anel").map(|p| p.cor.clone()).unwrap_or_default();
        l.retain(|p| !matches!(p.nome.as_str(), "remate" | "anel"));
        for s in [1.0f32, -1.0] {
            let folha: Vec<P2> = [[-0.10f32, 0.13f32], [-0.05, 0.24], [0.03, 0.34], [0.07, 0.47], [-0.05, 0.42], [-0.16, 0.30], [-0.19, 0.19]].iter().map(|q| { let r = em(q[0], q[1] * s); [r[0], r[1]] }).collect();
            l.push(Passo { tipo: "figura".into(), nome: "folha".into(), cor: ouro.clone(), metal: true, contornos: vec![Contorno::Macio(folha)], z: 0.03, vulto: Some(Vulto::Vinco(0.7)), tom: 0.05, ..Default::default() });
        }
        return;
    }
    let (y0, y1) = (m.base(), m.topo());
    let folha = |y: f32| { let t = ((y - y0) / (y1 - y0)).clamp(0.0, 1.0); 0.70 + 0.75 * (t * std::f32::consts::PI * 0.92).sin().powi(3) };
    for p in l.iter_mut().filter(|p| p.nome == "lamina" || (arma == "lanca" && p.nome == "ponta")) {
        for c in &mut p.contornos {
            let q = c.pontos();
            let mut o: Vec<P2> = vec![];
            for i in 0..q.len() {
                let (a, b) = (q[i], q[(i + 1) % q.len()]);
                let n = ((a[1] - b[1]).abs() / 0.05).ceil().max(1.0) as usize;
                o.extend((0..n).map(|k| { let t = k as f32 / n as f32; let y = a[1] + (b[1] - a[1]) * t; [(a[0] + (b[0] - a[0]) * t) * folha(y), y] }));
            }
            *c = Contorno::Reto(o);
        }
    }
    for p in l.iter_mut().filter(|p| p.nome == "guarda" && p.tipo == "via" && m.tipo == Tipo::Lamina) {
        let y = m.base();
        p.pontos = [[-0.17, 0.13], [-0.13, 0.02], [0.0, -0.02], [0.13, 0.02], [0.17, 0.13]].iter().map(|q| vec![q[0], y + q[1], 0.0]).collect();
        p.perfil = vec![[0.0, 0.010, 0.02], [0.3, 0.036, 0.04], [0.5, 0.046, 0.05], [0.7, 0.036, 0.04], [1.0, 0.010, 0.02]];
    }
}

fn quebrar(l: &mut Vec<Passo>, m: &Molde) {
    if m.tipo == Tipo::Lamina {
        let y = m.base() + (m.topo() - m.base()) * 0.46;
        for p in l.iter_mut().filter(|p| p.nome == "lamina") {
            p.contornos.iter_mut().for_each(|c| *c = Contorno::Reto(partir(&c.pontos(), y)));
        }
        l.retain(|p| p.tipo != "risco" || p.pontos.iter().all(|q| q[1] < y - 0.05));
        return;
    }
    // Haste partida logo abaixo da mão, com a lasca à vista.
    let y = m.h0 - 0.16;
    let mut lasca = None;
    for p in l.iter_mut().filter(|p| matches!(p.nome.as_str(), "cabo" | "clava") && p.tipo == "via") {
        let r = p.perfil.first().map_or(0.036, |q| q[1]);
        if let Some(q) = p.pontos.first_mut() {
            q[1] = q[1].max(y);
        }
        lasca = Some((p.cor.clone(), r));
    }
    l.retain(|p| !matches!(p.nome.as_str(), "punho" | "pomo") && (p.tipo != "risco" || p.pontos.iter().all(|q| q[1] > y)));
    if let Some((cor, r)) = lasca {
        l.push(Passo { tipo: "figura".into(), nome: "lasca".into(), cor, contornos: vec![Contorno::Reto(vec![[-r * 1.1, y + 0.02], [r * 1.1, y + 0.02], [r * 1.2, y - 0.05], [r * 0.4, y - 0.02], [r * 0.1, y - 0.12], [-r * 0.5, y - 0.03], [-r * 1.2, y - 0.08]])], vulto: Some(Vulto::Chapa(r, 0.03)), tom: 0.16, ..Default::default() });
    }
}

/// Onde pôr uma marca na cabeça da arma: centro, meia largura e a altura da superfície em z.
fn face(l: &[Passo], y: f32) -> Option<(f32, f32, f32)> {
    let mut melhor: Option<(f32, f32, f32)> = None;
    for p in l.iter().filter(|p| matches!(p.nome.as_str(), "lamina" | "cabeca" | "clava" | "ponta" | "ferro" | "boca")) {
        let achou = match p.tipo.as_str() {
            "figura" => p.contornos.first().map(|c| c.pontos()).and_then(|l| Some((vao(&l, y)?, l))).map(|((a, b), l)| {
                let (x, w) = ((a + b) * 0.5, (b - a) * 0.5);
                // A quilha se mede do eixo da arma, e não do meio da lâmina curva.
                let alto = match p.vulto.unwrap_or(Vulto::Fofo(0.8)) { Vulto::Chapa(e, _) => e, Vulto::Quilha(k) => k * (l.iter().map(|q| q[0].abs()).fold(0.0, f32::max) - x.abs().min(a.abs()).min(b.abs()) * (a * b > 0.0) as u8 as f32), Vulto::Vinco(k) | Vulto::Fofo(k) => k * w };
                (x, w, p.z + alto)
            }),
            "caixa" | "bola" => p.centro.zip(p.tamanho).filter(|(c, t)| (y - c[1]).abs() < t[1]).map(|(c, t)| (c[0], t[0], c[2] + t[2])),
            "via" => p.pontos.windows(2).find(|w| (w[0][1] - y) * (w[1][1] - y) <= 0.0).map(|w| { let r = p.perfil.iter().map(|q| q[1]).fold(0.0, f32::max); (w[0][0], r, r) }),
            _ => None,
        };
        if let Some(a) = achou.filter(|a| melhor.is_none_or(|m| a.1 > m.1)) {
            melhor = Some(a);
        }
    }
    melhor
}

/// O que se acrescenta por cima da arma já moldada.
fn enfeitar(b: &mut Bancada, arma: &str, m: &Molde, l: &[Jeito], feito: &[Passo]) -> Res<()> {
    let tem = |j: Jeito| l.contains(&j);
    let dita = b.a.cores.get("enfeite").map(|c| hex(*c)).unwrap_or_default();
    let (y0, y1) = (m.base(), if l.contains(&Quebrada) && m.tipo == Tipo::Lamina { m.base() + (m.topo() - m.base()) * 0.40 } else { m.topo() });
    let no = m.no();
    let lamina = m.tipo == Tipo::Lamina;
    let da_folha = feito.iter().find(|p| matches!(p.nome.as_str(), "lamina" | "cabeca" | "ponta" | "ferro" | "clava")).map(|p| p.cor.clone()).unwrap_or_default();
    let clara = !da_folha.is_empty() && oklch(cor(&da_folha)?)[0] > 0.64;
    // Pontos da haste entre a mão e a cabeça.
    let na_haste = |t: f32| m.h0 + 0.03 + (y0 - m.h0 - 0.05).max(0.10) * t;
    if tem(Gasta) && (lamina || m.tipo == Tipo::Haste) {
        let r = b.cor("#a85a30", "", false)?;
        for (i, (t, s)) in [(0.14f32, -0.35f32), (0.42, 0.40), (0.68, -0.20)].into_iter().enumerate() {
            let y = y0 + (y1 - y0) * t;
            let Some((x, w, z)) = face(feito, y) else { continue };
            let (c, k) = (x + s * w, (w * 0.55).clamp(0.024, 0.060));
            for lado in [1.0f32, -1.0] {
                b.figura("ferrugem", &r, &[macia(&[[c - k, y - 0.6 * k], [c + 0.3 * k, y - k], [c + k, y + 0.2 * k], [c + 0.2 * k, y + 1.1 * k], [c - 0.8 * k, y + 0.7 * k]])], lado * (z + 0.004), Vulto::Chapa(0.012, 0.02)).tom = if i == 1 { -0.12 } else { 0.0 };
            }
        }
    }
    if tem(Serrilhada) {
        let p = feito.iter().filter(|p| matches!(p.nome.as_str(), "lamina" | "fio") && p.tipo == "figura").last();
        if let Some(p) = p {
            let r = b.cor(&da_folha, "", p.metal)?;
            let q = p.contornos[0].pontos();
            let mut y = y0 + if lamina { 0.13 } else { 0.06 };
            while y < y1 - 0.10 {
                if let Some((e, d)) = vao(&q, y) {
                    let lados: &[(f32, f32)] = if !lamina { &[(-1.0, 0.0)] } else if matches!(arma, "katana" | "cimitarra") { &[(1.0, 0.0)] } else { &[(-1.0, 0.0), (1.0, 0.0)] };
                    for (s, _) in lados {
                        let x = if *s < 0.0 { e } else { d };
                        b.figura("dente", &r, &[vec![[x - s * 0.02, y + 0.045], [x + s * 0.062, y - 0.030], [x - s * 0.02, y - 0.035]]], p.z, Vulto::Chapa(0.022, 0.03)).tom = 0.16;
                    }
                }
                y += 0.105;
            }
        }
    }
    if tem(Espinhosa) || (tem(Demoniaca) && !lamina) {
        let r = if !dita.is_empty() { b.cor(&dita, "", !lamina)? } else if tem(Demoniaca) { b.cor("#4c4358", "", true)? } else if da_folha.is_empty() { b.cor("", "osso", false)? } else { b.cor("#7d8798", "", true)? };
        let onde: Vec<(f32, f32, f32)> = if lamina {
            [0.14f32, 0.32, 0.50].iter().filter_map(|t| { let y = y0 + (y1 - y0) * t; face(feito, y).map(|f| (f.0, f.1, y)) }).collect()
        } else {
            [0.10f32, 0.48, 0.86].iter().map(|t| (0.0, 0.030, na_haste(*t))).collect()
        };
        for (i, (x, w, y)) in onde.into_iter().enumerate() {
            for s in if lamina { vec![1.0f32, -1.0] } else { vec![if i % 2 == 0 { 1.0f32 } else { -1.0 }] } {
                b.via("espinho", &r, &[[x + s * w * 0.6, y, 0.0], [x + s * (w + 0.105), y + 0.075, 0.0]], &[[0.0, 0.040, 0.036], [1.0, 0.004, 0.004]], 0.4).tom = 0.10;
            }
        }
    }
    if tem(Demoniaca) {
        let (r, o, p) = (b.cor("", "osso", false)?, b.cor("#ffd23c", "", false)?, b.cor("", "preto", false)?);
        if lamina {
            for s in [1.0f32, -1.0] {
                b.via("chifre", &r, &[[s * 0.13, y0 - 0.02, 0.0], [s * 0.25, y0 + 0.03, 0.0], [s * 0.25, y0 + 0.20, 0.0]], &[[0.0, 0.052, 0.052], [0.5, 0.036, 0.036], [1.0, 0.004, 0.004]], 0.5).tampa = [1.0, 1.0];
            }
        }
        b.bola("olho_mau", &o, [no[0], no[1], 0.0], [0.066, 0.058, no[2].max(0.06) + 0.02]).tom = 0.15;
        for lado in [1.0f32, -1.0] {
            b.figura("fenda", &p, &[vec![[no[0], no[1] - 0.050], [no[0] + 0.020, no[1]], [no[0], no[1] + 0.050], [no[0] - 0.020, no[1]]]], lado * (no[2].max(0.06) + 0.022), Vulto::Chapa(0.01, 0.01)).tom = -0.1;
        }
    }
    if tem(Ornada) && !tem(Demoniaca) {
        let o = b.cor("", "ouro", true)?;
        if lamina {
            let pts: Vec<(P2, f32)> = (0..=4).filter_map(|i| { let y = y0 + 0.05 + (y1 - y0) * 0.60 * i as f32 / 4.0; face(feito, y).map(|f| ([f.0, y], 0.018)) }).collect();
            let z = face(feito, y0 + (y1 - y0) * 0.3).map_or(0.05, |f| f.2);
            if pts.len() > 2 {
                for lado in [1.0f32, -1.0] {
                    b.figura("filete", &o, &[faixa(&pts)], lado * (z + 0.004), Vulto::Chapa(0.01, 0.02)).tom = 0.05;
                }
            }
        } else if matches!(m.tipo, Tipo::Haste) {
            for t in [0.05f32, 0.75] {
                b.bola("anel", &o, [0.0, na_haste(t), 0.0], [0.066, 0.030, 0.066]).tom = 0.06;
            }
        } else if m.tipo == Tipo::Arco {
            for s in [1.0f32, -1.0] {
                let q = m.ponto([-0.03, s * 0.36, 0.0], false);
                b.bola("anel", &o, q, [0.072, 0.034, 0.066]).gira = [0.0, 0.0, -s * 40.0];
            }
        } else if m.tipo == Tipo::Cano {
            b.figura("lavra", &o, &[macia(&[[0.055, -0.34], [0.10, -0.42], [0.085, -0.54], [0.045, -0.50], [0.03, -0.40]])], 0.05, Vulto::Chapa(0.05, 0.03)).tom = 0.06;
        } else {
            let q = if arma == "pistola" { [[-0.36, -0.30], [-0.24, -0.26], [-0.20, -0.36], [-0.30, -0.40]] } else { [[-0.58, 0.06], [-0.38, 0.06], [-0.40, -0.02], [-0.56, -0.08]] };
            b.figura("lavra", &o, &[macia(&q)], 0.06, Vulto::Chapa(0.05, 0.03)).tom = 0.06;
        }
        let g = b.cor(if !dita.is_empty() { &dita } else if da_folha == "vermelho" { "azul" } else { "#e0283c" }, "", false)?;
        let r = if lamina || m.tipo == Tipo::Haste { 0.066 } else { 0.060 };
        b.bola("joia", &g, [no[0], no[1], 0.0], [r, r, no[2] + 0.02]).tom = 0.10;
    }
    if tem(Runica) {
        let viva = b.cor(if !dita.is_empty() { &dita } else if clara { "#1f6cf0" } else { "#7df0ff" }, "", false)?;
        // Traços que se alternam: de longe são marcas acesas, e nunca letras de verdade.
        let sinal = |i: usize, k: f32| -> Vec<P3> { match i % 3 { 0 => vec![[-0.7 * k, -k, 0.0], [0.7 * k, 0.0, 0.0], [-0.7 * k, k, 0.0]], 1 => vec![[0.0, -k, 0.0], [0.0, 0.0, 0.0], [0.0, k, 0.0]], _ => vec![[0.7 * k, -k, 0.0], [-0.7 * k, 0.0, 0.0], [0.7 * k, k, 0.0]] } };
        let mut onde: Vec<(P3, f32)> = vec![];
        if lamina {
            for t in [0.15f32, 0.36, 0.57] {
                let y = y0 + (y1 - y0) * t;
                if let Some((x, w, z)) = face(feito, y) { onde.push(([x, y, z], (w * 0.62).clamp(0.026, 0.055))); }
            }
        } else if m.tipo == Tipo::Arco {
            for s in [1.0f32, -1.0] {
                for y in [0.24f32, 0.42] { let q = m.ponto([if y < 0.3 { -0.115 } else { 0.015 }, s * y, 0.0], false); onde.push(([q[0], q[1], 0.052], 0.034)); }
            }
        } else {
            onde.extend([0.06f32, 0.48, 0.90].iter().map(|t| ([0.0, na_haste(*t), 0.040], 0.032)));
            if let Some((x, w, z)) = face(feito, no[1]).filter(|f| f.1 > 0.07 && !matches!(arma, "lanca" | "tridente")) { onde.push(([x, no[1], z], (w * 0.5).min(0.075))); }
        }
        for (i, (p, k)) in onde.into_iter().enumerate() {
            let s: Vec<(P2, f32)> = sinal(i, k).iter().map(|q| ([p[0] + q[0], p[1] + q[1]], 0.021)).collect();
            for lado in [1.0f32, -1.0] {
                b.figura("runa", &viva, &[faixa(&s)], lado * (p[2] + 0.004), Vulto::Chapa(0.012, 0.02)).tom = 0.24;
            }
        }
    }
    if tem(Caveira) {
        let (o, p) = (b.cor(&dita, "osso", false)?, b.cor("", "preto", false)?);
        let topo = matches!(arma, "cajado" | "varinha" | "cetro" | "bengala");
        let r = if topo { if arma == "cajado" { 0.19 } else { 0.22 } } else if lamina { 0.145 } else { 0.150 };
        cranio(b, &o, &p, [no[0], no[1]], r, if no[2] > r * 0.8 { no[2] - r * 0.4 } else { 0.0 });
    }
    elemento(b, m, l, feito, [y0, y1])
}

/// Caveira com cara dos dois lados, para se ver de onde for. `z` 0: uma só; mais que isso, uma em cada lado.
fn cranio(b: &mut Bancada, osso: &str, fundo: &str, c: P2, r: f32, z: f32) {
    let e = |l: &[P2]| escala(l, r, r, c);
    for lado in if z > 0.0 { vec![1.0f32, -1.0] } else { vec![0.0] } {
        b.figura("cranio", osso, &[macia(&e(&[[0.0, 1.05], [0.72, 0.82], [1.0, 0.24], [0.84, -0.24], [0.52, -0.42], [0.46, -0.94], [0.0, -1.02], [-0.46, -0.94], [-0.52, -0.42], [-0.84, -0.24], [-1.0, 0.24], [-0.72, 0.82]]))], lado * z, Vulto::Fofo(0.8)).tom = 0.10;
    }
    for lado in [1.0f32, -1.0] {
        for s in [1.0f32, -1.0] {
            b.figura("orbita", fundo, &[macia(&e(&[[s * 0.12, 0.12], [s * 0.42, 0.24], [s * 0.72, 0.08], [s * 0.64, -0.28], [s * 0.34, -0.34], [s * 0.12, -0.16]]))], lado * (z + r * 0.86), Vulto::Chapa(0.02, 0.03)).tom = -0.1;
        }
        b.figura("nariz", fundo, &[e(&[[0.0, -0.36], [0.13, -0.60], [-0.13, -0.60]])], lado * (z + r * 0.86), Vulto::Chapa(0.02, 0.03)).tom = -0.1;
    }
}

/// Fogo, gelo, raio, veneno e luz em volta da cabeça da arma.
fn elemento(b: &mut Bancada, m: &Molde, l: &[Jeito], feito: &[Passo], [y0, y1]: [f32; 2]) -> Res<()> {
    let tem = |j: Jeito| l.contains(&j);
    // "Chamas azuis": a cor dita, e o miolo mais claro dela.
    let dita = b.a.cores.get("enfeite").copied();
    let de = |x: &str| dita.map_or(x.to_string(), hex);
    let miolo = dita.map_or("#ffb43c".to_string(), |c| hex(crate::tinta::clarear(c, 0.22)));
    let lamina = m.tipo == Tipo::Lamina;
    // Borda da cabeça na altura `t`, de um lado e do outro.
    let borda = |t: f32| { let y = y0 + (y1 - y0) * t; face(feito, y).map(|f| (f.0 - f.1, f.0 + f.1, y, f.2)) };
    if tem(Chamas) {
        let (f, a) = (b.cor(&de("#ee6a1c"), "", false)?, b.cor(&miolo, "", false)?);
        // Línguas que saem do fio e sobem para a ponta, maiores embaixo.
        let l: &[(f32, f32, f32)] = if lamina { &[(0.10, 1.0, 1.0), (0.24, -1.0, 1.0), (0.42, 1.0, 0.85), (0.56, -1.0, 0.8), (0.74, 1.0, 0.65)] } else { &[(0.20, 1.0, 1.0), (0.45, -1.0, 1.0), (0.70, 1.0, 0.9), (0.90, -1.0, 0.8)] };
        for (t, s, k) in l {
            let Some((e, d, y, _)) = borda(*t) else { continue };
            let x = if *s > 0.0 { d } else { e };
            let q = |dx: f32, dy: f32| [x + s * dx * k, y + dy * k];
            b.figura("lingua", &f, &[macia(&[q(-0.03, -0.05), q(0.06, -0.02), q(0.115, 0.07), q(0.085, 0.21), q(0.035, 0.12), q(-0.03, 0.09)])], -0.015, Vulto::Chapa(0.03, 0.05)).tom = 0.10;
            b.figura("miolo", &a, &[macia(&[q(-0.03, -0.02), q(0.035, 0.0), q(0.060, 0.07), q(0.042, 0.12), q(-0.02, 0.06)])], 0.0, Vulto::Chapa(0.03, 0.04)).tom = 0.18;
        }
    }
    if tem(Gelo) {
        let g = b.cor(&de("#c4f2ff"), "", false)?;
        let l: &[(f32, f32, f32)] = if lamina { &[(0.05, 1.0, 1.0), (0.12, -1.0, 1.15), (0.34, 1.0, 0.8), (0.48, -1.0, 0.7)] } else { &[(0.15, 1.0, 1.0), (0.40, -1.0, 1.1), (0.75, 1.0, 0.8)] };
        for (t, s, k) in l {
            let Some((e, d, y, _)) = borda(*t) else { continue };
            let x = if *s > 0.0 { d } else { e };
            let q = |dx: f32, dy: f32| [x + s * dx * k, y + dy * k];
            b.figura("caco", &g, &[vec![q(-0.04, -0.03), q(0.03, -0.045), q(0.150, 0.13), q(-0.02, 0.06)]], 0.0, Vulto::Vinco(0.9)).tom = 0.12;
        }
    }
    if tem(Raio) {
        let r = b.cor(&de("#fff27a"), "", false)?;
        let k = ((y1 - y0) / 0.70).clamp(0.62, 1.1);
        for (t, s) in if lamina { [(0.14f32, 1.0f32), (0.46, -1.0)] } else { [(0.25, 1.0), (0.70, -1.0)] } {
            let Some((e, d, y, _)) = borda(t) else { continue };
            let x = if s > 0.0 { d } else { e };
            let q = |dx: f32, dy: f32| [x + s * dx * k, y + dy * k];
            b.figura("faisca", &r, &[vec![q(-0.02, -0.03), q(0.095, 0.045), q(0.070, 0.080), q(0.165, 0.140), q(0.150, 0.175), q(0.020, 0.115), q(0.048, 0.070), q(-0.02, 0.040)]], 0.01, Vulto::Chapa(0.02, 0.03)).tom = 0.24;
        }
    }
    if tem(Veneno) {
        let v = b.cor(&de("#7be03a"), "", false)?;
        let k = ((y1 - y0) / 0.70).clamp(0.55, 1.0);
        for (t, s) in if lamina { vec![(0.20f32, 1.0f32), (0.40, -1.0), (0.62, 1.0)] } else { vec![(0.20, 1.0), (0.55, -1.0)] } {
            let Some((e, d, y, _)) = borda(t) else { continue };
            let x = if s > 0.0 { d } else { e };
            b.figura("gota", &v, &[macia(&[[-0.03f32, 0.07f32], [0.035, 0.03], [0.050, -0.05], [0.020, -0.10], [-0.015, -0.05]].map(|q| [x + s * q[0] * k, y + q[1] * k]))], 0.0, Vulto::Fofo(0.8)).tom = 0.10;
        }
    }
    if tem(Luz) {
        let g = b.cor(&de("#fff6cc"), "", false)?;
        let [x, y, _] = m.no();
        let u = ((y1 - y0) / 0.70).clamp(0.55, 1.1);
        for (dx, dy, k) in [(0.0f32, 0.0f32, 1.0f32), (0.14, 0.20, 0.55), (-0.13, 0.34, 0.5)].map(|q| (q.0 * u.max(0.8), q.1 * u, q.2 * u.max(0.8))) {
            let (cx, cy, a) = (x + dx, y + dy + if lamina { 0.10 } else { 0.0 }, 0.105 * k);
            b.figura("cintila", &g, &[vec![[cx, cy - a * 1.4], [cx + a * 0.24, cy - a * 0.24], [cx + a, cy], [cx + a * 0.24, cy + a * 0.24], [cx, cy + a * 1.4], [cx - a * 0.24, cy + a * 0.24], [cx - a, cy], [cx - a * 0.24, cy - a * 0.24]]], if dx == 0.0 { 0.085 } else { 0.0 }, Vulto::Chapa(0.012, 0.02)).tom = 0.3;
        }
    }
    Ok(())
}

/// Duas cruzadas, para o ícone de um par.
fn cruzar(b: &mut Bancada, n0: usize) -> Res<()> {
    let uma = b.recolher(n0);
    let mut duas = vec![];
    for (g, dz) in [(-38.0f32, -0.10f32), (38.0, 0.10)] {
        let (s, c) = g.to_radians().sin_cos();
        let gira = |p: P3| [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2] + dz];
        for p in &uma {
            let mut p = p.clone();
            match p.tipo.as_str() {
                "figura" | "facetas" => p.vira = Some([[0.0, 0.0, g], [0.0, 0.0, dz]]),
                "torno" => {
                    let (a, z) = (p.pontos[0][0], p.pontos[p.pontos.len() - 1][0]);
                    p.perfil = p.pontos.iter().map(|q| [(q[0] - a) / (z - a), q[1], q[1]]).collect();
                    p.pontos = vec![gira([0.0, a, 0.0]).to_vec(), gira([0.0, z, 0.0]).to_vec()];
                    p.tipo = "via".into();
                }
                "via" | "risco" => p.pontos.iter_mut().for_each(|q| *q = gira([q[0], q[1], q[2]]).to_vec()),
                _ => {
                    p.centro = p.centro.map(gira);
                    if matches!(p.tipo.as_str(), "caixa" | "bola") {
                        p.gira = Some([0.0, 0.0, g + p.gira.map_or(0.0, |v| v[2])]);
                    }
                }
            }
            duas.push(p);
        }
    }
    b.refazer(&duas)
}
