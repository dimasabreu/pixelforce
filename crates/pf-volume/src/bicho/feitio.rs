//! O que muda numa criatura sem mudar a espécie: porte, idade, cor, adornos e nível. Trabalha sobre a receita
//! pronta; o que se prende à pele é medido no corpo 3D parado, e por isso serve a qualquer plano.

use super::corpo::{malhas, pecas, posar, Esqueleto, Junta, Pose};
use super::obra::Obra;
use super::{planos, Bicho, Olho, Parte};
use crate::criar::cor;
use crate::malha::Grade;
use pf_core::color::{dist_lab, hex, hue_diff, oklab, oklab_to_rgb, oklch, oklch_to_rgb};
use pf_core::Rgb;
use pf_motion::Vec3;
use std::collections::BTreeMap;
use std::f32::consts::TAU;

/// O que se pode acrescentar a uma criatura.
pub const ADORNOS: [(&str, &str); 9] = [
    ("chifres", "um par na cabeça; quem já tem, ganha maiores"),
    ("espinhos", "fileira nas costas e nos ombros, ou onde couber no corpo"),
    ("coroa", "de ouro, com pedra: rei gosma, abelha rainha"),
    ("marcas", "riscos acesos na pele (cor 'runa')"),
    ("cicatriz", "um risco atravessando o olho esquerdo"),
    ("asas", "só em quem tem quatro patas: ganha também a ação fly"),
    ("sela", "manta e sela, para virar montaria"),
    ("coleira", "faixa no pescoço"),
    ("juba", "massa de pelo em volta do pescoço"),
];

#[derive(Clone, Copy, PartialEq)]
enum Regiao {
    Tronco,
    Pescoco,
    Cabeca,
    Membro,
    Cauda,
    Asa,
    Solto,
}

fn regiao(osso: &str) -> Regiao {
    let o = osso.trim_start_matches('-').trim_end_matches("_l").trim_end_matches("_r").trim_end_matches(|c: char| c.is_ascii_digit());
    match o {
        "tronco" | "peito" | "garupa" | "corpo" | "ventre" | "abdome" | "base" | "meio" | "topo" | "tampa" | "saia" | "caule" | "raiz" => Regiao::Tronco,
        "pescoco" => Regiao::Pescoco,
        "cabeca" | "mandibula" | "orelha" | "lingua" => Regiao::Cabeca,
        "cauda" => Regiao::Cauda,
        "asa" | "dedo" => Regiao::Asa,
        "orbita" | "eixo" => Regiao::Solto,
        _ => Regiao::Membro,
    }
}

/// O mesmo bicho só com a cabeça: é como se sabe onde ela cai no desenho. Gosma, baú e olho voador não têm uma, e o
/// rosto deles é o corpo.
pub fn so_a_cabeca(b: &Bicho) -> Bicho {
    let mut c = b.clone();
    let quer = if b.partes.iter().any(|p| p.ossos[0] == "cabeca") { Regiao::Cabeca } else { Regiao::Tronco };
    c.partes.retain(|p| regiao(&p.ossos[0]) == quer);
    c
}

fn multiplica(b: &mut Bicho, l: &[(&str, f32)]) {
    for (n, f) in l {
        if planos::medidas_do_plano(&b.plano).iter().any(|m| m.0 == *n) {
            let v = b.med(n) * f;
            b.medidas.insert(n.to_string(), v);
        }
    }
}

/// Engorda a parte em volta do próprio osso. `em_pe`: o osso aponta para cima, e a segunda medida do tubo é a
/// frente dele, não a altura.
fn crescer(p: &mut Parte, f: [f32; 3], em_pe: bool) {
    let v = |a: &mut [f32; 3]| a.iter_mut().zip(f).for_each(|(a, f)| *a *= f);
    v(&mut p.centro);
    p.caminho.iter_mut().for_each(v);
    match p.tipo.as_str() {
        "bola" | "caixa" | "coroa" => v(&mut p.tamanho),
        "tubo" => p.perfil.iter_mut().for_each(|q| (q[1], q[2]) = (q[1] * f[0], q[2] * if em_pe { f[2] } else { f[1] })),
        _ => {}
    }
}

/// Magro, forte ou gordo: muda as massas do tronco, do pescoço e das patas, e abre as patas na mesma conta.
pub fn encorpar(o: &mut Obra, porte: &str) {
    let b = &mut o.0;
    let (x, y, pescoco, pata, peito) = match porte {
        "magro" => (0.82, 0.90, 0.86, 1.0, 1.0),
        "forte" => (1.10, 1.06, 1.18, 1.22, 1.08),
        "gordo" => (1.30, 1.20, 1.14, 1.08, 1.0),
        _ => return,
    };
    let em_pe = !matches!(b.plano.as_str(), "quadrupede" | "artropode" | "serpente");
    let tronco = if em_pe { [x, 1.0, x] } else { [x, y, 1.0] };
    for p in &mut b.partes {
        let osso = p.ossos[0].trim_start_matches('-').to_string();
        match regiao(&osso) {
            Regiao::Pescoco if b.plano != "serpente" => crescer(p, [pescoco, pescoco, 1.0], false),
            Regiao::Tronco | Regiao::Pescoco => {
                let f = if osso == "peito" { peito } else { 1.0 };
                crescer(p, tronco.map(|t| if t == 1.0 { t } else { t * f }), em_pe);
            }
            Regiao::Membro => crescer(p, [pata, pata, 1.0], false),
            _ => {}
        }
    }
    let estica = |p: &mut [f32; 3]| p.iter_mut().zip(tronco).for_each(|(a, f)| *a *= f);
    b.olhos.iter_mut().filter(|q| regiao(&q.osso) == Regiao::Tronco).for_each(|q| estica(&mut q.em));
    b.riscos.iter_mut().filter(|q| regiao(&q.osso) == Regiao::Tronco).for_each(|q| q.pontos.iter_mut().for_each(estica));
    let abre = 1.0 + (x - 1.0) * 0.8;
    multiplica(b, &[("bitola_d", abre), ("bitola_t", abre), ("bitola", abre), ("quadril_x", abre), ("braco_x", abre), ("asa_raiz", abre), ("largura", x), ("raio", y), ("fundo", x)]);
}

/// Filhote: cabeça e olhos grandes, focinho curto, patas grossas, e nada do que só nasce no adulto.
pub fn remocar(o: &mut Obra) {
    let quadrupede = o.0.plano == "quadrupede";
    for p in ["chifres", "juba", "sela", "ubere", "presas"] {
        // Baú, planta e verme sem dentes deixariam de ser o que são; o dragão nasce com os chifres no começo.
        if p == "chifres" && o.0.med("asas") > 0.0 {
            o.0.partes.iter_mut().filter(|p| p.nome.starts_with("chifre")).for_each(|p| encurtar(p, 0.5));
        } else if p != "presas" || quadrupede {
            tirar(o, p);
        }
    }
    let b = &mut o.0;
    let na_cabeca = b.olhos.iter().any(|q| q.osso == "cabeca");
    multiplica(b, &[("cabeca", if na_cabeca { 1.26 } else { 1.0 }), ("pescoco", 0.80), ("corpo", 0.92), ("cauda", 0.85), ("asas", 0.78), ("comprimento", 0.80), ("passada", 0.85), ("corrida", 0.85), ("ritmo", 1.2), ("peso", 0.5)]);
    for p in &mut b.partes {
        match regiao(&p.ossos[0]) {
            Regiao::Membro => crescer(p, [1.25, 1.25, 1.0], false),
            Regiao::Cabeca if quadrupede => {
                // O focinho recua para o rosto.
                let recua = |z: &mut f32| if *z > 0.10 { *z = 0.10 + (*z - 0.10) * 0.72 };
                recua(&mut p.centro[2]);
                p.caminho.iter_mut().for_each(|c| recua(&mut c[2]));
            }
            _ => {}
        }
    }
    let clara = |osso: &str| b.partes.iter().find(|p| p.ossos[0] == osso).and_then(|p| cor(b.cores.get(&p.cor)?).ok()).is_none_or(|c| oklab(c)[0] > 0.50);
    for q in &mut b.olhos {
        q.tamanho = q.tamanho.map(|t| t * 1.20);
        // Conta escura e grande, sem a pálpebra de bravo. Em pelo escuro ela sumiria.
        if (q.tipo == "fera" || q.tipo == "fenda") && clara(&q.osso) {
            q.tipo = "redondo".into();
        }
    }
}

/// Encolhe ou aumenta uma peça que nasce da pele, sem tirar o pé do lugar.
fn encurtar(p: &mut Parte, k: f32) {
    // Os galhos crescem a partir do meio da galhada; o resto, de onde nasce.
    let raiz = if p.nome.starts_with("galho") || p.nome == "forca" { [0.0, 0.08, 0.0] } else { p.caminho.first().copied().unwrap_or(p.centro) };
    p.caminho.iter_mut().for_each(|c| (0..3).for_each(|i| c[i] = raiz[i] + (c[i] - raiz[i]) * k));
    p.perfil.iter_mut().for_each(|q| if p.tipo == "tubo" { (q[1], q[2]) = (q[1] * k, q[2] * k) } else { q[1] *= k });
    if p.tipo == "bola" {
        p.tamanho[1] *= k;
        p.centro[1] += p.tamanho[1] * (1.0 - 1.0 / k);
    }
}

/// Bicho grande demais para a espécie: cabeça e olhos pequenos em relação ao corpo, patas grossas e passo lento.
/// É a proporção, e não o número de pixels, que diz que ele é enorme.
pub fn agigantar(o: &mut Obra) {
    multiplica(&mut o.0, &[("cabeca", 0.88), ("ritmo", 0.85), ("peso", 1.3)]);
    o.0.partes.iter_mut().filter(|p| regiao(&p.ossos[0]) == Regiao::Membro).for_each(|p| crescer(p, [1.12, 1.12, 1.0], false));
    o.0.olhos.iter_mut().for_each(|q| q.tamanho = q.tamanho.map(|t| t * 0.90));
}

/// Tira uma peça e o que vem com ela. Devolve se havia o que tirar.
pub fn tirar(o: &mut Obra, nome: &str) -> bool {
    let b = &mut o.0;
    let antes = (b.partes.len(), b.riscos.len());
    let some = |l: &[&str], n: &str| l.iter().any(|x| n.starts_with(x));
    let (comeca, papeis): (&[&str], &[&str]) = match nome {
        "chifres" => (&["chifre", "galhada", "galho", "forca", "esporao"], &[]),
        "juba" => (&["juba", "mechas"], &[]),
        "sela" => (&["manta", "sela", "arcao"], &["couro"]),
        "presas" => (&["presa", "dentes"], &[]),
        "crina" => (&["crina", "topete"], &[]),
        "espinhos" => (&["espinho"], &[]),
        "orelhas" => (&["orelha"], &[]),
        "marcas" => (&[], &["runa", "marca"]),
        "coleira" => (&[], &["coleira"]),
        "listras" => (&[], &["listra", "anel"]),
        "manchas" => (&[], &["mancha", "pinta", "placa", "veia"]),
        "cauda" => (&["cauda", "rabo", "leque"], &[]),
        "asas" => (&[], &[]),
        n => {
            b.partes.retain(|p| !p.nome.starts_with(n));
            return antes.0 != b.partes.len();
        }
    };
    let mut zonas = 0;
    b.partes.retain_mut(|p| {
        let n = p.zonas.len();
        p.zonas.retain(|z| !papeis.contains(&z.cor.as_str()));
        zonas += n - p.zonas.len();
        let osso = regiao(&p.ossos[0]);
        !(some(comeca, &p.nome) || (nome == "asas" && osso == Regiao::Asa) || (nome == "cauda" && osso == Regiao::Cauda))
    });
    b.riscos.retain(|r| r.cor.is_empty() || !papeis.contains(&r.cor.as_str()));
    let tirou = antes != (b.partes.len(), b.riscos.len()) || zonas > 0;
    if tirou && (nome == "cauda" || nome == "asas") && b.plano == "quadrupede" {
        b.medidas.insert(nome.into(), 0.0);
        b.acoes.retain(|_, m| nome != "asas" || m != "voo");
    }
    tirou
}

/// Papéis que são a mesma pele do bicho: quando a cor principal muda, acompanham. Os da segunda lista são
/// desenho sobre ela, e podem contrastar bem mais.
const DA_PELE: [&str; 12] = ["dorso", "barriga", "claro", "escuro", "pena", "asa", "beico", "orelha", "gola", "focinho", "pele", "anel"];
const DESENHO: [&str; 8] = ["listra", "mancha", "pinta", "meia", "marca", "risca", "junta", "pata"];

/// Claridade, croma e matiz de uma cor em Oklab.
fn croma([l, a, b]: [f32; 3]) -> [f32; 3] {
    [l, a.hypot(b), b.atan2(a).to_degrees()]
}

/// Muda a cor principal e leva junto as que fazem parte da mesma pele, guardando quem é mais clara e quem é mais
/// escura. `ditas`: papéis que o pedido fixou.
pub fn tingir(b: &mut Bicho, principal: &str, nova: &str, ditas: &BTreeMap<String, String>) {
    let lab = |c: &str| cor(c).ok().map(oklab);
    let (Some(v), Some(n)) = (b.cores.get(principal).and_then(|c| lab(c)), lab(nova)) else { return };
    for (papel, c) in b.cores.iter_mut().filter(|(p, _)| *p != principal && !ditas.contains_key(*p)) {
        let Some(a) = lab(c) else { continue };
        // Asa clara como vidro não é pele, e cor viva de outro matiz (o ventre dourado do dragão vermelho, a marca
        // da aranha) é escolha, não sombra: ficam.
        let ([_, cv, hv], [_, ca, ha]) = (croma(v), croma(a));
        let fica = match papel.as_str() { "asa" => a[0] > 0.85, "orelha" => false, _ => ca > 0.09 && (cv < 0.04 || hue_diff(hv, ha).abs() > 45.0) };
        let (pele, desenho) = (DA_PELE.contains(&papel.as_str()) && !fica, DESENHO.contains(&papel.as_str()) && !fica);
        // Cor quase igual à principal (o fogo e o sopro da caveira) vai inteira com ela.
        if dist_lab(a, v) >= 0.10 && !pele && !desenho {
            continue;
        }
        let (d, teto) = (a[0] - v[0], if desenho { 0.62 } else { 0.28 });
        let l = if d < 0.0 { a[0].clamp(n[0] - teto, n[0] - 0.07) } else { a[0].clamp(n[0] + 0.04, n[0] + teto) }.clamp(0.16, 0.97);
        // Longe da claridade da principal sobra menos cor.
        let forca = (1.0 - (l - n[0]).abs() * 1.4).clamp(0.25, 1.0) * 0.8;
        *c = hex(oklab_to_rgb([l, a[1] * 0.2 + n[1] * forca, a[2] * 0.2 + n[2] * forca]));
    }
    b.cores.insert(principal.into(), nova.into());
}

/// A mesma cor mais funda e mais viva, para o parente perigoso.
fn carregar(c: Rgb, k: f32) -> Rgb {
    let [l, x, h] = oklch(c);
    oklch_to_rgb(l * k, x * (2.0 - k), h)
}

/// As cores que ardem. Nada de vermelho: na pele, pareceria ferida.
const ACESAS: [(&str, f32); 4] = [("#ffbe3c", 80.0), ("#5fe8f0", 200.0), ("#d08aff", 305.0), ("#c8f04a", 120.0)];

/// Cor de brasa que se destaca sobre a pele: quente em bicho frio, fria em bicho quente.
fn cor_acesa(pele: Rgb) -> &'static str {
    let [_, c, h] = oklch(pele);
    if c < 0.05 {
        return "#ffbe3c";
    }
    ACESAS.into_iter().max_by(|a, b| hue_diff(h, a.1).abs().total_cmp(&hue_diff(h, b.1).abs())).map_or("#ffbe3c", |x| x.0)
}

/// Peças que saem da cabeça e em que nada se prende.
const NAO_E_PELE: [&str; 9] = ["chifre", "galh", "forca", "coroa", "orelha", "presa", "dente", "esporao", "bico"];

/// O corpo parado, para achar a pele. Tudo em frações da altura, nos eixos do mundo.
struct Pele {
    e: Esqueleto,
    o: Vec<Junta>,
    /// Ossos da parte, malha.
    massas: Vec<(Vec<usize>, Grade)>,
}

/// Onde um raio encostou.
struct Toque {
    p: Vec3,
    n: Vec3,
    osso: usize,
}

impl Pele {
    fn de(o: &Obra) -> Pele {
        // Medido grande: em bicho pequeno, a grossura mínima das peças enganaria.
        let b = Bicho { altura: 1.0, ..o.0.clone() };
        let e = planos::esqueleto(&b);
        let j = posar(&e, &Pose::parada(&e));
        let grande = Bicho { altura: 100.0, ..b.clone() };
        let eg = planos::esqueleto(&grande);
        let jg = posar(&eg, &Pose::parada(&eg));
        let massas = pecas(&grande, &eg, "idle")
            .0
            .iter()
            .filter(|p| matches!(p.p.tipo.as_str(), "tubo" | "bola" | "caixa") && !p.p.fino && !p.p.solta && p.p.tremula == 0.0 && !NAO_E_PELE.iter().any(|n| p.p.nome.starts_with(n)))
            .flat_map(|p| {
                let ossos: Vec<usize> = p.ossos.iter().map(|x| x.0).collect();
                malhas(&grande, &eg, p, &jg, None, 0.0).0.into_iter().map(move |mut g| {
                    g.p.iter_mut().for_each(|p| *p /= 100.0);
                    (ossos.clone(), g)
                })
            })
            .collect();
        Pele { e, o: j, massas }
    }

    /// Primeira pele que o raio de `de` na direção `para` encontra, entre as massas que `serve` aceita.
    fn toca(&self, serve: &dyn Fn(&str) -> bool, de: Vec3, para: Vec3) -> Option<Toque> {
        let d = para.normalize_or(Vec3::NEG_Y);
        // Fora do plano do meio, onde as malhas têm a emenda e o raio passaria entre dois triângulos.
        let de = de + Vec3::new(7e-4, 5e-4, 6e-4);
        let mut perto: Option<(f32, Vec3, usize)> = None;
        for (im, (_, g)) in self.massas.iter().enumerate().filter(|m| serve(&self.e.nos[m.1 .0[0]].nome)) {
            for v in 0..g.nv - 1 {
                for u in 0..g.nu {
                    let i = |v: usize, u: usize| g.p[v * g.nu + u % g.nu];
                    let (a, b, c, e) = (i(v, u), i(v, u + 1), i(v + 1, u), i(v + 1, u + 1));
                    for [a, b, c] in [[a, b, c], [b, e, c]] {
                        // Möller-Trumbore.
                        let (ab, ac) = (b - a, c - a);
                        let h = d.cross(ac);
                        let det = ab.dot(h);
                        if det.abs() < 1e-9 {
                            continue;
                        }
                        let s = (de - a) / det;
                        let q = s.cross(ab);
                        let (x, y, t) = (s.dot(h), d.dot(q), ac.dot(q));
                        if x >= 0.0 && y >= 0.0 && x + y <= 1.0 && t > 0.0 && perto.is_none_or(|p| t < p.0) {
                            let n = ab.cross(ac).normalize_or(-d);
                            perto = Some((t, if n.dot(d) > 0.0 { -n } else { n }, im));
                        }
                    }
                }
            }
        }
        perto.map(|(t, n, im)| {
            let p = de + d * t;
            // De qual osso da parte o ponto está mais perto.
            let longe = |i: usize| { let (a, b) = (self.o[i].a, self.o[i].b); let u = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0); (a.lerp(b, u) - p).length() };
            let osso = self.massas[im].0.iter().copied().min_by(|&a, &b| longe(a).total_cmp(&longe(b))).unwrap_or(0);
            Toque { p, n, osso }
        })
    }

    /// Ponto do mundo nas medidas de quem se prende ao osso.
    fn no_osso(&self, osso: usize, p: Vec3) -> [f32; 3] {
        let j = &self.o[osso];
        (j.r.inverse() * (p - j.a) / self.e.nos[osso].esc).to_array()
    }

    /// Limites da maior massa entre as que `serve` aceita.
    fn maior(&self, serve: &dyn Fn(&str) -> bool) -> Option<(Vec3, Vec3)> {
        self.massas
            .iter()
            .filter(|m| serve(&self.e.nos[m.0[0]].nome))
            .map(|(_, g)| g.p.iter().fold((Vec3::MAX, Vec3::MIN), |a, &p| (a.0.min(p), a.1.max(p))))
            .max_by(|a, b| (a.1 - a.0).element_product().total_cmp(&(b.1 - b.0).element_product()))
    }

    /// O alto da cabeça (ou do corpo, em quem não tem uma): onde nasce chifre e assenta coroa. Devolve o meio, na
    /// pele, a meia largura ali e a altura da massa.
    fn topo(&self, b: &Bicho) -> Option<(Toque, f32, f32)> {
        let serve: &dyn Fn(&str) -> bool = if self.maior(&da_cabeca).is_some() { &da_cabeca } else { &do_tronco };
        let (lo, hi) = self.maior(serve)?;
        let (c, m) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
        // Em cabeça comprida o meio cai no focinho; o alto fica atrás dos olhos.
        let olho = b.olhos.iter().filter(|o| serve(&o.osso)).filter_map(|o| self.olho(o)).map(|p| p.z).fold(f32::MAX, f32::min);
        let z = (c.z - m.z * 0.10).min(olho - m.x * 0.75).max(lo.z + m.z * 0.25);
        let meio = self.toca(serve, Vec3::new(c.x, hi.y + 1.0, z), Vec3::NEG_Y)?;
        let lado = self.toca(serve, Vec3::new(c.x + 2.0, meio.p.y - m.y * 0.55, z), Vec3::NEG_X).map_or(m.x, |t| t.p.x - c.x);
        Some((meio, lado, m.y * 2.0))
    }

    /// Onde fica um olho.
    fn olho(&self, q: &Olho) -> Option<Vec3> {
        self.e.osso(&q.osso).map(|i| self.o[i].a + self.o[i].r * (Vec3::from_array(q.em) * self.e.nos[i].esc))
    }

    /// Meio de um osso e a direção das costas nele: atrás do que está em pé, em cima do que está deitado.
    fn costas(&self, osso: usize) -> (Vec3, Vec3) {
        let j = &self.o[osso];
        let v = (j.b - j.a).normalize_or(Vec3::Z);
        let c = Vec3::new(0.0, v.z.abs(), -v.y.abs());
        ((j.a + j.b) * 0.5, c.normalize_or(Vec3::Y))
    }
}

fn da_cabeca(o: &str) -> bool {
    o == "cabeca"
}
fn do_tronco(o: &str) -> bool {
    regiao(o) == Regiao::Tronco
}

/// Uma ponta de osso, chifre ou cristal nascendo da pele. `t`: comprimento em altura do bicho.
fn espetar(o: &mut Obra, pele: &Pele, nome: &str, q: &Toque, dir: Vec3, t: f32) {
    let (osso, esc) = (pele.e.nos[q.osso].nome.clone(), pele.e.nos[q.osso].esc);
    // `pontas` aponta por dois giros: deita para trás e abre para o lado.
    let d = (pele.o[q.osso].r.inverse() * dir).normalize_or(Vec3::Y);
    let g = [-d.z.clamp(-1.0, 1.0).asin().to_degrees(), 0.0, d.x.atan2(d.y).to_degrees()];
    let p = pele.no_osso(q.osso, q.p - q.n * 0.015);
    let (c, l) = (t / esc, (t * 0.30 / esc).max(0.026 / esc));
    let e = o.pontas(nome, &osso, "espinho", 1, &[p, [p[0], p[1], p[2] - 1e-3]], &[[0.0, c, l], [1.0, c, l]], g);
    e.espelha = false;
    e.seca();
}

fn espinhos(o: &mut Obra, f: f32) {
    o.0.cores.entry("espinho".into()).or_insert("osso".into());
    let pele = Pele::de(o);
    let m = |n: &str| o.0.med(n);
    let v = Vec3::new;
    let baixo = Vec3::NEG_Y;
    // De onde olhar, para onde, de que tamanho, e em que massa.
    let mut raios: Vec<(Vec3, Vec3, f32, bool)> = vec![];
    let gomos = |n: &str| pele.e.cadeia(n);
    match o.0.plano.as_str() {
        "quadrupede" => {
            // Quem já tem crista só ganha os dos ombros; a dele cresce.
            let tem = o.0.partes.iter().any(|p| p.nome.starts_with("espinhos") || p.nome == "crista");
            let c = m("corpo");
            for i in 0..if tem { 0 } else { 6 } {
                let t = i as f32 / 5.0;
                raios.push((v(0.0, 3.0, c * (-0.44 + 0.84 * t)), baixo, 0.10 + 0.11 * (t * 2.2).sin().max(0.0), false));
            }
            for s in [-1.0, 1.0] {
                for (z, t) in [(0.40, 0.22), (0.20, 0.15)] {
                    raios.push((v(0.9 * s, m("dorso") + 1.4, c * z), v(-0.55 * s, -1.0, 0.0), t, false));
                }
            }
        }
        "artropode" => {
            let (a, z) = pele.e.osso("abdome").map_or((Vec3::ZERO, Vec3::NEG_Z), |i| (pele.o[i].a, pele.o[i].b));
            for i in 0..4 {
                let q = a.lerp(z, 0.05 + 0.30 * i as f32);
                raios.push((v(0.0, 3.0, q.z), baixo, 0.20 - 0.02 * i as f32, false));
                for s in [-1.0, 1.0] {
                    if i < 3 {
                        raios.push((v(1.2 * s, q.y + 1.2, q.z), v(-s, -1.0, 0.0), 0.14, false));
                    }
                }
            }
        }
        "serpente" => {
            for (l, t) in [(gomos("pescoco"), 0.17), (gomos("corpo"), 0.14)] {
                let n = l.len() as f32;
                for (j, i) in l.into_iter().enumerate() {
                    let (c, d) = pele.costas(i);
                    raios.push((c + d * 1.5, -d, t * (1.0 - 0.6 * j as f32 / n), false));
                }
            }
        }
        "gosma" => {
            for g in [70.0f32, 125.0, 180.0, 235.0, 290.0] {
                let (s, c) = g.to_radians().sin_cos();
                raios.push((v(s * 2.0, 2.2, c * 2.0), v(-s, -0.85, -c), 0.20, false));
            }
        }
        "planta" => {
            for (j, i) in gomos("caule").into_iter().enumerate() {
                let (c, s) = (pele.costas(i).0, if j % 2 == 0 { 1.0 } else { -1.0 });
                raios.push((c + Vec3::X * s, Vec3::X * -s, 0.13, false));
            }
            if let Some((lo, hi)) = pele.maior(&da_cabeca) {
                for t in [0.20, 0.45, 0.70] {
                    raios.push((v(0.0, 3.0, lo.z + (hi.z - lo.z) * t), baixo, 0.15, true));
                }
            }
        }
        "bau" => (0..5).for_each(|i| raios.push((v(-0.36 + 0.18 * i as f32, 3.0, -m("fundo") * 0.10), baixo, 0.17, false))),
        "bipede" if m("postura") > 60.0 => {
            // Quem é só chapéu e pé leva a coroa de espinhos no chapéu.
            for i in 0..7 {
                let (s, c) = (i as f32 / 7.0 * TAU).sin_cos();
                raios.push((v(s * 0.29, 3.0, c * 0.29), baixo, 0.17, true));
            }
        }
        "voador" if o.0.partes.iter().any(|p| p.nome == "globo") => {
            let c = pele.o[0].a;
            for i in 0..8 {
                let (s, co) = ((i as f32 + 0.5) / 8.0 * TAU).sin_cos();
                raios.push((c + v(s * 2.0, co * 2.0, -0.12), v(-s, -co, 0.0), 0.22, false));
            }
        }
        _ => {
            // Costas de quem tem o tronco em pé ou inclinado, e os ombros.
            let l: Vec<usize> = ["corpo", "ventre", "saia1"].iter().filter_map(|n| pele.e.osso(n)).collect();
            for (j, &i) in l.iter().enumerate() {
                let ((c, d), (a, z)) = (pele.costas(i), (pele.o[i].a, pele.o[i].b));
                for t in [0.25, 0.75] {
                    raios.push((c + (z - a) * (t - 0.5) + d * 2.0, -d, 0.18 - 0.03 * j as f32, false));
                }
            }
            if m("bracos") > 0.0 {
                let y = pele.o[0].a.y + m("corpo") * 0.7;
                [-1.0, 1.0].into_iter().for_each(|s| raios.push((v(2.0 * s, y + 2.0, 0.0), v(-s, -1.0, 0.0), 0.22, false)));
            }
        }
    }
    let tem_ombro = o.0.partes.iter().any(|p| p.nome == "ombro");
    let mut feitos = 0;
    for (de, para, t, na_cabeca) in raios {
        let ombro = tem_ombro && para.x != 0.0 && para.y != 0.0;
        let serve = |n: &str| if na_cabeca { da_cabeca(n) } else { regiao(n) == Regiao::Tronco || regiao(n) == Regiao::Pescoco && o.0.plano == "serpente" || ombro && n.starts_with("braco") };
        let Some(q) = pele.toca(&serve, de, para) else { continue };
        feitos += 1;
        // Meio pela pele, meio para trás, como quem anda contra o vento. Os do ombro sobem, para não sumir de lado.
        let dir = match o.0.plano.as_str() {
            "quadrupede" => q.n * if para.x == 0.0 { 1.0 } else { 0.25 } + Vec3::new(0.0, if para.x == 0.0 { 0.0 } else { 0.9 }, -0.55),
            _ => q.n + Vec3::NEG_Z * 0.25,
        };
        espetar(o, &pele, &format!("espinho_n{feitos}"), &q, dir.normalize_or(Vec3::Y), t * f);
    }
    for p in o.0.partes.iter_mut().filter(|p| p.nome.starts_with("espinhos") || p.nome.starts_with("espinho_") && !p.nome.starts_with("espinho_n") || p.nome.starts_with("crista") || p.nome == "crina" && p.tipo == "pontas") {
        p.perfil.iter_mut().for_each(|q| (q[1], q[2]) = (q[1] * (1.0 + 0.4 * f), q[2] * (1.0 + 0.2 * f)));
    }
}

fn chifres(o: &mut Obra, principal: &str, f: f32) {
    let tem = |p: &Parte| ["chifre", "galhada", "galho", "forca", "coroa_"].iter().any(|n| p.nome.starts_with(n));
    if o.0.partes.iter().any(tem) {
        o.0.partes.iter_mut().filter(|p| tem(p)).for_each(|p| encurtar(p, 1.0 + 0.35 * f));
        return;
    }
    let pele = Pele::de(o);
    let Some((alto, lado, massa)) = pele.topo(&o.0) else { return };
    let onde: &dyn Fn(&str) -> bool = if da_cabeca(&pele.e.nos[alto.osso].nome) { &da_cabeca } else { &do_tronco };
    let Some(q) = pele.toca(onde, alto.p + Vec3::new(lado * 0.62, 1.0, 0.0), Vec3::NEG_Y) else { return };
    // Clara sobre bicho escuro e escura sobre bicho claro.
    let claro = o.0.cores.get(principal).and_then(|c| cor(c).ok()).is_some_and(|c| oklab(c)[0] > 0.74);
    o.0.cores.entry("chifre".into()).or_insert(if claro { "#5a4450" } else { "osso" }.into());
    // Cabeça pequena num corpo grande não carrega chifre do tamanho do corpo.
    let h = (0.27 * f).min(massa * 1.05 * f).max(0.12);
    // Sai para o lado, deita para trás e sobe na ponta: de perfil faz uma curva, e não um espeto na testa.
    let l: Vec<[f32; 3]> = [[-0.06, -0.12, 0.04], [0.44, 0.30, -0.26], [0.66, 0.66, -0.66], [0.50, 1.16, -0.86]].iter().map(|&[x, y, z]| pele.no_osso(q.osso, q.p + Vec3::new(x, y, z) * h)).collect();
    let r = h / pele.e.nos[q.osso].esc;
    let osso = pele.e.nos[q.osso].nome.clone();
    o.via("chifre", &osso, "chifre", &l, &[[0.0, 0.20 * r, 0.20 * r], [0.4, 0.165 * r, 0.165 * r], [0.75, 0.11 * r, 0.11 * r], [1.0, 0.0, 0.0]]).seca().par();
}

/// Aro, cinco pontas com vão entre elas e o forro de veludo por dentro.
fn coroa(o: &mut Obra) {
    let pele = Pele::de(o);
    let Some((q, lado, _)) = pele.topo(&o.0) else { return };
    tirar(o, "crista");
    let r = if o.0.plano == "gosma" { lado * 0.56 } else { (lado * 0.80).max(0.080) };
    o.cores(&[("coroa", "ouro"), ("veludo", "#c02c40")]);
    let (osso, esc) = (pele.e.nos[q.osso].nome.clone(), pele.e.nos[q.osso].esc);
    // Assenta onde a cabeça já tem a largura do aro.
    let desce = if o.0.plano == "gosma" { 0.16 } else { 0.30 } * r;
    let em = |x: f32, y: f32, z: f32| pele.no_osso(q.osso, q.p + Vec3::new(x, y - desce, z));
    let (h, rr) = (r * 0.62, r / esc);
    let p = o.via("coroa_forro", &osso, "veludo", &[em(0.0, 0.0, 0.0), em(0.0, h * 0.70, 0.0)], &[[0.0, rr * 0.88, rr * 0.88], [1.0, rr * 0.80, rr * 0.80]]).seca();
    (p.tampa, p.espelha) = ([0.0, 0.40], false);
    let p = o.via("coroa_aro", &osso, "coroa", &[em(0.0, -h * 0.30, 0.0), em(0.0, h * 0.62, 0.0)], &[[0.0, rr * 1.02, rr * 1.02], [1.0, rr * 1.06, rr * 1.06]]).seca();
    (p.tampa, p.brilho, p.espelha) = ([0.0, 0.0], 0.9, false);
    // Uma ponta bem na frente, e as de trás aparecem nos vãos.
    let anel: Vec<[f32; 3]> = (0..=5).map(|i| { let (s, co) = (i as f32 / 5.0 * TAU).sin_cos(); em(s * r * 0.98, h * 0.45, co * r * 0.98) }).collect();
    let (alta, larga) = (h * 1.75 / esc, rr * 0.36);
    for (i, a) in anel[..5].iter().enumerate() {
        let p = o.pontas(&format!("coroa_ponta{}", i + 1), &osso, "coroa", 1, &[*a, [a[0], a[1], a[2] - 1e-3]], &[[0.0, alta, larga], [1.0, alta, larga]], [0.0; 3]).seca();
        (p.brilho, p.espelha) = (0.9, false);
    }
}

/// Marcas acesas: cada linha é projetada na pele, de lado ou de frente, e fica no osso em que começou.
fn marcas(o: &mut Obra, principal: &str) {
    let acesa = o.0.cores.get(principal).and_then(|c| cor(c).ok()).map_or("#ffbe3c", cor_acesa);
    o.0.cores.entry("runa".into()).or_insert(acesa.into());
    // Quem já nasce marcado só as tem mais largas.
    let ja = o.0.riscos.iter().any(|r| r.cor == "runa");
    o.0.riscos.iter_mut().filter(|r| r.cor == "runa").for_each(|r| r.largura = 0.030);
    let pele = Pele::de(o);
    let Some((lo, hi)) = pele.maior(&do_tronco) else { return };
    let (c, m) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
    // Risco de garra: arco que abre para a frente.
    let arco = [[0.34, 0.66], [-0.10, 0.28], [-0.16, -0.18], [0.16, -0.62]];
    let mut l: Vec<(Vec<Vec3>, Vec3, &dyn Fn(&str) -> bool)> = vec![];
    match o.0.plano.as_str() {
        _ if ja => {}
        "quadrupede" | "artropode" | "serpente" => {
            // De lado, três ao longo do corpo, o do meio maior.
            let comp = if o.0.plano == "quadrupede" { o.0.med("corpo") * 0.30 } else { m.z * 0.50 };
            for (z, t) in [(-0.95, 0.80), (-0.05, 1.0), (0.85, 0.80)] {
                l.push((arco.iter().map(|q| Vec3::new(3.0, c.y + m.y * (0.10 + q[1] * 0.72 * t), c.z + comp * z + m.y * q[0] * 0.62 * t)).collect(), Vec3::NEG_X, &do_tronco));
            }
        }
        "flutuante" | "bau" => {
            // De frente, um de cada lado do peito, e de lado mais um.
            l.push((arco.iter().map(|q| Vec3::new(c.x + m.x * (0.50 + q[0] * 0.34), c.y + m.y * (q[1] * 0.56 - 0.10), 3.0)).collect(), Vec3::NEG_Z, &do_tronco));
            l.push((arco.iter().map(|q| Vec3::new(3.0, c.y + m.y * q[1] * 0.60, c.z + m.z * q[0] * 0.6)).collect(), Vec3::NEG_X, &do_tronco));
        }
        _ => {}
    }
    if let (Some((alto, lado, massa)), true) = (pele.topo(&o.0), pele.maior(&da_cabeca).is_some()) {
        // Na testa, uma gota deitada na pele, vista de cima e de frente.
        let d = Vec3::new(0.0, -0.72, -0.70);
        let base = Vec3::new(0.0, alto.p.y, alto.p.z + lado * 0.20);
        l.push(([0.10, -0.05, -0.20].iter().map(|y| base + Vec3::new(0.0, massa * y, 0.0) - d * 3.0).collect(), d, &da_cabeca));
    }
    for (pts, dir, serve) in l {
        let t: Vec<Toque> = pts.iter().filter_map(|&p| pele.toca(serve, p, dir)).collect();
        // Em cabeça chata a gota cairia a menos de 3 px dos olhos, e tudo viraria um borrão só.
        let na_tela = |p: Vec3| p.y * 0.87 - p.z * 0.50;
        let tapa = |q: &Olho| pele.olho(q).is_some_and(|p| t.iter().any(|t| na_tela(t.p) < na_tela(p) + q.tamanho[1] * 0.5 + 3.0 / o.0.altura));
        if t.len() < 2 || pts[0].x == 0.0 && o.0.olhos.iter().any(tapa) {
            continue;
        }
        let i = t[0].osso;
        let osso = pele.e.nos[i].nome.clone();
        let pontos: Vec<[f32; 3]> = t.iter().map(|q| pele.no_osso(i, q.p + q.n * 0.004)).collect();
        // Beirada funda e miolo aceso.
        for (largura, tom) in [(0.044, -1), (0.022, 1)] {
            let r = o.risco(&osso, "runa", tom, &pontos);
            (r.espelha, r.largura) = (pts[0].x != 0.0, largura);
        }
    }
}

fn cicatriz(o: &mut Obra, principal: &str) {
    let Some(q) = o.0.olhos.first().cloned() else { return };
    let pele = Pele::de(o);
    let Some(i) = pele.e.osso(&q.osso) else { return };
    let (j, esc) = (pele.o[i], pele.e.nos[i].esc);
    let olha = j.r * Vec3::from_array(q.olha).normalize_or(Vec3::Z);
    let h = q.tamanho[1].max(0.05);
    let clara = o.0.cores.get(principal).and_then(|c| cor(c).ok()).is_some_and(|c| oklab(c)[0] > 0.66);
    let pontos: Vec<[f32; 3]> = [[0.35, 1.9], [0.05, 0.6], [-0.10, -0.6], [0.15, -2.0]]
        .iter()
        .filter_map(|&[x, y]| {
            let p = j.a + j.r * ((Vec3::from_array(q.em) + Vec3::new(x * h, y * h, 0.0)) * esc);
            pele.toca(&|n| n == q.osso, p + olha * 2.0, -olha).map(|t| pele.no_osso(i, t.p + t.n * 0.004))
        })
        .collect();
    if pontos.len() > 1 {
        o.risco(&q.osso, "", if clara { -2 } else { 2 }, &pontos);
    }
}

fn asas(o: &mut Obra) {
    if o.0.plano != "quadrupede" || o.0.med("asas") > 0.0 {
        return;
    }
    // Bicho de casco ou de juba ganha asa de pena; os outros, de couro.
    let penas = o.0.cores.contains_key("casco") || o.0.cores.contains_key("juba");
    o.med(&[("asas", 1.35), ("voo", 0.8)]);
    let c = if penas { "#f4efe4".to_string() } else { o.0.cores.get("corpo").and_then(|c| cor(c).ok()).map_or("vinho".into(), |c| hex(carregar(c, 0.80))) };
    o.0.cores.entry("asa".into()).or_insert(c);
    if penas {
        o.0.cores.entry("pena".into()).or_insert("#c9d2e4".into());
        let p = o.asa("penas", "asa", "garupa", [0.10, 0.12, -0.02]);
        p.n = 9;
        p.zona("pena", "", 0.5, [0.0, 1.0]);
        o.tubo("braco_asa", "asa1_l asa2_l dedo1_l", "asa", &[[0.0, 0.066, 0.060], [0.5, 0.046, 0.040], [1.0, 0.0, 0.0]]).fino = true;
    } else {
        o.asa("membrana", "asa", "garupa", [0.12, 0.12, -0.04]);
        o.tubo("braco_asa", "asa1_l asa2_l dedo1_l", "corpo", &[[0.0, 0.050, 0.050], [0.5, 0.032, 0.032], [1.0, 0.0, 0.0]]).fino = true;
        for d in ["dedo2_l", "dedo3_l"] {
            o.tubo(&format!("vara_{}", &d[..5]), d, "corpo", &[[0.0, 0.026, 0.026], [1.0, 0.010, 0.010]]).fino = true;
        }
    }
    o.acoes(&[("fly", "voo")]);
}

fn sela(o: &mut Obra) {
    if o.0.plano != "quadrupede" || o.0.partes.iter().any(|p| p.nome == "sela") {
        return;
    }
    let pele = Pele::de(o);
    let (Some(alto), Some(lado)) = (pele.toca(&do_tronco, Vec3::Y * 3.0, Vec3::NEG_Y), pele.toca(&do_tronco, Vec3::new(3.0, o.0.med("dorso"), 0.0), Vec3::NEG_X)) else { return };
    let (y, x) = (alto.p.y - o.0.med("dorso"), lado.p.x);
    o.0.cores.entry("manta".into()).or_insert("#b8323c".into());
    o.0.cores.entry("couro".into()).or_insert("#6a3f28".into());
    o.bola("manta", "tronco", "manta", [0.0, y - 0.125, 0.01], [x * 1.10, 0.150, 0.170]).quina = 2.8;
    o.bola("sela", "tronco", "couro", [0.0, y, 0.02], [x * 0.62, 0.050, 0.125]).seca();
    o.bola("arcao", "tronco", "couro", [0.0, y + 0.045, 0.115], [0.040, 0.045, 0.030]).seca();
    if let Some(p) = o.0.partes.iter_mut().find(|p| p.nome == "tronco") {
        p.zona("couro", "", 0.5, [0.480, 0.545]);
    }
}

fn juba(o: &mut Obra) {
    if o.0.plano != "quadrupede" || o.0.partes.iter().any(|p| p.nome == "juba") {
        return;
    }
    let pele = Pele::de(o);
    let Some((lo, hi)) = pele.maior(&|n| n.starts_with("pescoco")) else { return };
    let r = (hi.x - lo.x) * 0.5;
    let c = o.0.cores.get("corpo").and_then(|c| cor(c).ok()).map_or("marrom_escuro".into(), |c| hex(carregar(c, 0.62)));
    o.0.cores.entry("juba".into()).or_insert(c);
    o.tubo("juba", "peito pescoco1", "juba", &[[0.0, r, r * 1.1], [0.45, r * 1.45, r * 1.60], [0.85, r * 1.32, r * 1.45], [1.0, r, r * 1.1]]).tampa = [0.6, 0.6];
}

/// Põe um adorno. `principal`: o papel da cor do corpo; `f`: 1 = tamanho de chefe.
pub fn adornar(o: &mut Obra, principal: &str, nome: &str, f: f32) {
    match nome {
        "chifres" => chifres(o, principal, f),
        "espinhos" => espinhos(o, f),
        "coroa" => coroa(o),
        "marcas" => marcas(o, principal),
        "cicatriz" => cicatriz(o, principal),
        "asas" => asas(o),
        "sela" => sela(o),
        "juba" => juba(o),
        _ => {
            o.0.cores.entry("coleira".into()).or_insert("#c8323c".into());
            if let Some(p) = o.0.partes.iter_mut().find(|p| p.tipo == "tubo" && regiao(&p.ossos[0]) == Regiao::Pescoco) {
                p.zona("coleira", "", 0.5, [0.32, 0.66]);
            }
        }
    }
}

/// Elite e chefe: a pele mais funda, os olhos em brasa e os adornos que mudam a silhueta.
pub fn subir_nivel(o: &mut Obra, chefe: bool, principal: &str, adornos: &[&str], ditas: &BTreeMap<String, String>) {
    // Inimigo de respeito não carrega ninguém.
    tirar(o, "sela");
    if !ditas.contains_key(principal) {
        for (p, c) in o.0.cores.iter_mut().filter(|(p, _)| *p == principal || (DA_PELE.contains(&p.as_str()) || DESENHO.contains(&p.as_str())) && !ditas.contains_key(*p)) {
            // Branco continua branco.
            if let Some(v) = cor(c).ok().filter(|v| p == principal || oklab(*v)[0] < 0.88) {
                *c = hex(carregar(v, if chefe { 0.86 } else { 0.93 }));
            }
        }
    }
    if chefe {
        multiplica(&mut o.0, &[("ritmo", 0.88), ("peso", 1.3)]);
    }
    adornos.iter().for_each(|a| adornar(o, principal, a, if chefe { 1.0 } else { 0.7 }));
    let b = &mut o.0;
    let mut acesa = b.cores.get("runa").cloned().unwrap_or_else(|| b.cores.get(principal).and_then(|c| cor(c).ok()).map_or("#ffbe3c", cor_acesa).into());
    // Âmbar ao lado de bico amarelo não arde: aí vale a que mais se afasta de todas as cores do rosto.
    let rosto: Vec<[f32; 3]> = b.partes.iter().filter(|p| p.ossos[0] == "cabeca").filter_map(|p| Some(oklab(cor(b.cores.get(&p.cor)?).ok()?))).collect();
    let longe = |c: &str| cor(c).map_or(0.0, |c| rosto.iter().map(|&r| dist_lab(oklab(c), r)).fold(1.0, f32::min));
    if longe(&acesa) < 0.12 {
        acesa = ACESAS.iter().map(|a| a.0).max_by(|x, y| longe(x).total_cmp(&longe(y))).unwrap_or("#ffbe3c").into();
    }
    // Em olho de globo quem arde é o globo, com a pupila escura no meio.
    if let Some(g) = ["globo", "olho_fundo"].into_iter().find(|g| b.cores.contains_key(*g) && b.cores.contains_key("olhos")) {
        if !ditas.contains_key(g) {
            b.cores.insert(g.into(), acesa);
        }
        return;
    }
    for q in &mut b.olhos {
        // Olho pequeno vira brasa; o grande e manso ganha pálpebra de bravo.
        match q.tipo.as_str() {
            "redondo" if q.tamanho[0] > 0.06 => q.tipo = "fera".into(),
            "fera" | "fenda" | "redondo" => q.tipo = "brasa".into(),
            _ => {}
        }
    }
    if !ditas.contains_key("olhos") && b.cores.contains_key("olhos") {
        b.cores.insert("olhos".into(), acesa);
    }
}
