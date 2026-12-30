//! O bicho pronto se lê? Mede a imagem e as juntas já resolvidas, nunca a receita: é o que o jogador vê.
//! Cada defeito diz a causa e o campo da receita, ou a opção, que o conserta.

use super::corpo::{Esqueleto, Junta};
use super::mover::{no_ar, Cena};
use super::Bicho;
use crate::inteiro::{self, Quebra, Tipo};
use crate::modelo::Forma;
use crate::pintar::{Quadro, VAZIO};
use crate::rosto::Defeito;

/// O que se mediu num quadro.
pub struct Achado {
    pub quebras: Vec<Quebra>,
    /// Olhos que o ângulo devia mostrar e os que se leem. `None`: olho fechado ou caído.
    pub olhos: Option<[usize; 2]>,
    /// De cada perna, na ordem do esqueleto: pixels à vista, em quantas linhas, e em quantas é só 1 px.
    pub pernas: Vec<[usize; 3]>,
    /// O desenho encosta na beirada da tela.
    pub cortado: bool,
    px: Vec<u8>,
}
impl Achado {
    /// `perna`: de qual perna é cada forma.
    pub fn novo(q: &Quadro, quebras: Vec<Quebra>, olhos: Option<[usize; 2]>, perna: &[Option<usize>], n: usize) -> Achado {
        let (w, h) = (q.sprite.w, q.sprite.h);
        let mut pernas = vec![[0; 3]; n];
        for l in q.dono.chunks(w.max(1)) {
            let mut nesta = vec![0; n];
            l.iter().filter(|&&d| d != VAZIO).filter_map(|&d| perna[d as usize]).for_each(|i| nesta[i] += 1);
            pernas.iter_mut().zip(nesta).filter(|x| x.1 > 0).for_each(|(p, x)| *p = [p[0] + x, p[1] + 1, p[2] + (x == 1) as usize]);
        }
        let cortado = (0..w * h).any(|i| q.sprite.px[i] != 0 && (i % w == 0 || i % w == w - 1 || i / w == 0 || i / w == h - 1));
        Achado { quebras, olhos, pernas, cortado, px: q.sprite.px.clone() }
    }
    fn area(&self) -> usize {
        self.px.iter().filter(|&&p| p != 0).count().max(1)
    }
    /// Pixels que mudam de um quadro para o outro; na silhueta, só o que abre ou fecha.
    fn muda(&self, o: &Achado, silhueta: bool) -> usize {
        self.px.iter().zip(&o.px).filter(|(a, b)| if silhueta { (**a != 0) != (**b != 0) } else { a != b }).count()
    }
}

/// Uma ação numa direção, para `resumir`.
pub struct Vista<'a> {
    pub b: &'a Bicho,
    pub e: &'a Esqueleto,
    pub acao: &'a str,
    pub giro: f32,
    pub cena: &'a Cena,
    pub juntas: &'a [Vec<Junta>],
    pub formas: &'a [Forma],
}

fn defeito(defeito: String, conserto: impl Into<String>) -> Defeito {
    Defeito { direcao: String::new(), defeito, conserto: conserto.into() }
}

/// Junta os achados de uma ação numa direção.
pub fn resumir(v: &Vista, l: &[Achado]) -> Vec<Defeito> {
    let mut o = quebras(v, l);
    if l.iter().any(|a| a.cortado) {
        o.push(defeito("o desenho encosta na beirada do quadro e sai cortado".into(), "diminua --altura, ou a peça mais comprida em partes"));
    }
    if v.cena.ciclo {
        o.extend(olhos(v, l));
        o.extend(mexe(v, l));
        o.extend(volta(l));
    }
    if v.cena.vel > 0.0 {
        o.extend(patas(v, l));
        o.extend(pes(v));
    }
    o
}

/// Peça que virou só contorno ou que se soltou do corpo.
fn quebras(v: &Vista, l: &[Achado]) -> Vec<Defeito> {
    // Em bicho miúdo, uma canela de 2 px de largura é toda beirada, e ainda se lê.
    let serve = |q: &Quebra| q.tipo == Tipo::Solta || q.px >= 14 || v.b.altura >= 40.0;
    let mut o = vec![];
    for tipo in [Tipo::Solta, Tipo::Apagada] {
        let meus: Vec<(usize, Quebra)> = l.iter().enumerate().flat_map(|(f, a)| a.quebras.iter().filter(|q| q.tipo == tipo && serve(q)).map(move |q| (f, q.clone()))).collect();
        let achadas = inteiro::resumir(l.len(), &meus, &|f| v.formas[f as usize].nome.clone(), &|_, _| None);
        o.extend(achadas.into_iter().map(|d| Defeito {
            conserto: match tipo {
                Tipo::Solta => "aproxime a peça do corpo em partes (centro ou caminho), ou ponha \"solta\": true nela se é para flutuar".into(),
                Tipo::Apagada => "engrosse a peça em partes (perfil ou tamanho), clareie a cor dela em cores, ou peça --altura maior".into(),
                Tipo::Fura(_) => d.conserto.clone(),
            },
            ..d
        }));
    }
    o
}

/// Os olhos que o ângulo promete têm de se ler: os dois de frente, ao menos um nas diagonais e de lado.
fn olhos(v: &Vista, l: &[Achado]) -> Option<Defeito> {
    let g = v.giro.abs();
    let abertos: Vec<[usize; 2]> = l.iter().filter_map(|a| a.olhos).collect();
    if v.b.olhos.is_empty() || g > 100.0 || abertos.is_empty() {
        return None;
    }
    let conta = |f: &dyn Fn(&[usize; 2]) -> bool| abertos.iter().filter(|a| f(a)).count();
    let n = abertos.len();
    if conta(&|a| a[0] > 0) == 0 {
        let lado = if g > 60.0 { "aumente o primeiro número de olhos.olha (para fora)" } else { "aumente o terceiro número de olhos.olha (para a frente)" };
        return Some(defeito("nenhum olho fica virado para quem olha".into(), lado));
    }
    let cegos = conta(&|a| a[1] == 0);
    // De lado, a pata e a pinça passam na frente do olho em parte do ciclo; de frente, só a boca que fecha.
    if if g > 60.0 { cegos * 4 > n * 3 } else { cegos * 2 > n } {
        return Some(defeito(format!("os olhos não se leem ({cegos} de {n} quadros)"), "aumente olhos.tamanho, ponha olhos.em mais para fora da cabeça, ou dê a cores.olhos uma cor que destoe da pele"));
    }
    let so_um = conta(&|a| a[0] >= 2 && a[1] == 1);
    (g < 20.0 && so_um * 3 > n * 2).then(|| defeito(format!("de frente só se lê um dos olhos ({so_um} de {n} quadros)"), "aproxime olhos.em do meio do rosto (primeiro número menor), ou aumente medidas.cabeca"))
}

/// Quem anda muda de forma ao longo do ciclo, e quem está parado respira. No catálogo, o passo que menos muda
/// (vaca vista de frente) troca 13% da área.
fn mexe(v: &Vista, l: &[Achado]) -> Option<Defeito> {
    let area = l.iter().map(Achado::area).sum::<usize>() / l.len().max(1);
    let maior = |silhueta: bool| l.iter().map(|a| l[0].muda(a, silhueta)).max().unwrap_or(0) * 100 / area.max(1);
    if v.cena.vel > 0.0 {
        let m = maior(true);
        return (m < 6).then(|| defeito(format!("a silhueta quase não muda ao andar ({m}% da área)"), format!("aumente medidas.{} ou --exagero", passada(v.acao))));
    }
    (maior(false) < 1).then(|| defeito("a pose não se mexe".into(), "aumente --exagero"))
}

/// A medida que manda no quanto ele anda nesta ação.
fn passada(acao: &str) -> &'static str {
    if acao == "run" { "corrida" } else { "passada" }
}

/// O último quadro leva ao primeiro sem pulo maior que os do meio do ciclo. No catálogo, até 1,4 vez.
fn volta(l: &[Achado]) -> Option<Defeito> {
    let maior = l.windows(2).map(|w| w[0].muda(&w[1], false)).max()?.max(1);
    let fim = l[l.len() - 1].muda(&l[0], false);
    (l.len() > 2 && fim > maior * 2).then(|| defeito(format!("o ciclo dá um pulo na volta ({fim} px mudam; no resto, até {maior})"), "peça mais quadros em --quadros"))
}

/// De lado, as patas se distinguem: as de cá aparecem quase sempre, e em algum quadro se veem três em cada quatro.
/// E pata de carne tem corpo: com 1 px de largura vira risco. A de inseto pode ser fina.
fn patas(v: &Vista, l: &[Achado]) -> Option<Defeito> {
    let n = v.e.pernas.len();
    // Quem voa recolhe as patas: a regra é para quem pisa.
    let pisa = v.cena.quadros.iter().any(|q| q.pes.iter().any(|p| !p.no_corpo && p.alvo.y < 0.01));
    if n == 0 || !pisa || (v.giro.abs() - 90.0).abs() > 30.0 {
        return None;
    }
    let ve = |a: &Achado, i: usize| a.pernas[i][0] >= 4;
    let conserto = match v.b.plano.as_str() {
        "artropode" => "aumente medidas.alcance ou medidas.arco",
        "bipede" => "aumente medidas.quadril ou medidas.bitola, ou afine o corpo em partes",
        _ => "aumente medidas.ombro e medidas.quadril (pernas mais compridas), ou afine a barriga em partes",
    };
    let nome = |i: usize| &v.e.nos[v.e.pernas[i].ossos[3]].nome;
    let de_ca: Vec<usize> = (0..n).filter(|&i| v.e.pernas[i].pe.x * v.giro < 0.0).collect();
    // Do quadril ao chão, quanto da perna aparece. No catálogo, a que menos aparece é a da galinha: 69%.
    let visto = |i: usize| {
        let alta = v.juntas[0][v.e.pernas[i].ossos[0]].a.y.max(1.0);
        l.iter().map(|a| a.pernas[i][1]).sum::<usize>() as f32 * 100.0 / (l.len() as f32 * alta)
    };
    if let Some(&i) = de_ca.iter().find(|&&i| visto(i) < 45.0 || l.iter().filter(|a| ve(a, i)).count() * 10 < l.len() * 6) {
        return Some(defeito(format!("a pata '{}' some atrás do corpo ao andar: só {:.0}% dela aparece", nome(i), visto(i).min(99.0)), conserto));
    }
    // Porcentagem do comprimento da pata que é um risco.
    let risco = |i: usize| l.iter().map(|a| a.pernas[i][2]).sum::<usize>() * 100 / l.iter().map(|a| a.pernas[i][1]).sum::<usize>().max(1);
    if let Some(&i) = de_ca.iter().find(|&&i| v.b.plano != "artropode" && risco(i) > 20) {
        return Some(defeito(format!("a pata '{}' tem 1 px de largura em {}% do comprimento", nome(i), risco(i)), "engrosse a perna em partes (perfil), ou peça --altura maior"));
    }
    let juntas = l.iter().map(|a| (0..n).filter(|&i| ve(a, i)).count()).max().unwrap_or(0);
    (juntas * 4 < n * 3).then(|| defeito(format!("só {juntas} das {n} patas se distinguem ao andar"), conserto))
}

/// Quanto a pata plantada foge do chão que passa, em px: ao longo do caminho e na altura.
pub fn deslize(e: &Esqueleto, c: &Cena, juntas: &[Vec<Junta>]) -> [f32; 2] {
    let n = c.quadros.len();
    let mut pior = [0.0f32; 2];
    for (i, l) in e.pernas.iter().enumerate() {
        let pisa = |f: usize| !c.quadros[f].pes[i].no_corpo && c.quadros[f].pes[i].alvo.y < 0.01;
        let ponta = |f: usize| juntas[f][l.ossos[3]].a;
        for f in (0..n).filter(|&f| pisa(f)) {
            pior[1] = pior[1].max(no_ar(&c.quadros[f], i, l, &juntas[f]));
            let g = (f + 1) % n;
            if pisa(g) {
                pior[0] = pior[0].max((ponta(g).z - ponta(f).z + c.vel * c.quadros[f].ms as f32 / 1000.0).abs());
            }
        }
    }
    pior
}

/// Pé que escorrega ou que pisa no ar. Até 1 px o olho não vê.
fn pes(v: &Vista) -> Option<Defeito> {
    let [anda, sobe] = deslize(v.e, v.cena, v.juntas);
    let pior = anda.max(sobe);
    (pior > 1.25).then(|| {
        let o = if anda >= sobe { "escorrega" } else { "pisa no ar" };
        defeito(format!("a pata que apoia {o} ({pior:.1} px): a perna não alcança a passada"), format!("diminua medidas.{}, ou alongue as pernas (medidas.ombro e medidas.quadril, ou medidas.alcance)", passada(v.acao)))
    })
}
