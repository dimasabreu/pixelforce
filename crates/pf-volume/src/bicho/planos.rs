//! Planos de corpo: o esqueleto que as medidas dão, e os movimentos que cada plano sabe fazer.

use super::corpo::{Esqueleto, Perna};
use super::Bicho;
use pf_motion::Vec3;

pub const PLANOS: [(&str, &str); 9] = [
    ("quadrupede", "quatro patas, com ou sem asas: lobo, cavalo, urso, rato, lagarto, dragão"),
    ("bipede", "duas patas, com asinhas ou bracinhos: galinha, cogumelo"),
    ("artropode", "seis ou oito patas em arco, com ou sem pinças e cauda: aranha, escorpião, caranguejo, besouro"),
    ("serpente", "corpo comprido no chão: cobra, verme"),
    ("gosma", "massa mole que pula, estica e achata"),
    ("voador", "corpo no ar levado por asas: morcego, abelha, corvo, olho alado"),
    ("flutuante", "paira sem asas, com ou sem braços: fantasma, caveira, elemental"),
    ("planta", "caule preso ao chão, com cabeça que morde"),
    ("bau", "caixa cuja tampa abre em boca"),
];

type Medida = (&'static str, f32, &'static str);

const QUADRUPEDE: &[Medida] = &[
    ("corpo", 0.90, "comprimento do tronco, do quadril ao peito"),
    ("dorso", 0.76, "altura da linha da coluna"),
    ("garupa", 0.0, "quanto o quadril fica acima (+) ou abaixo (−) do peito"),
    ("ombro", 0.64, "altura em que a pata da frente começa"),
    ("quadril", 0.68, "altura em que a pata de trás começa"),
    ("bitola_d", 0.14, "meia distância entre as patas da frente"),
    ("bitola_t", 0.13, "meia distância entre as patas de trás"),
    ("pe_d", 0.13, "altura do punho da pata da frente"),
    ("pe_t", 0.25, "altura do jarrete da pata de trás"),
    ("jarrete", 0.10, "quanto o jarrete fica atrás dos dedos"),
    ("abre", 0.0, "patas para os lados, como lagarto: 0 a 1"),
    ("pescoco", 0.32, "comprimento do pescoço"),
    ("pescoco_ang", 42.0, "graus que o pescoço sobe"),
    ("pescoco_curva", 0.0, "graus que cada gomo do pescoço sobe a mais (+) ou a menos (−) que o anterior"),
    ("pescoco_n", 1.0, "gomos do pescoço, 1 a 5"),
    ("cabeca", 1.0, "tamanho da cabeça: escala das partes dela"),
    ("cabeca_ang", -8.0, "graus que o focinho sobe (+) ou desce (−)"),
    ("orelha_x", 0.085, "base da orelha: para o lado do meio da cabeça"),
    ("orelha_y", 0.11, "base da orelha: acima da junta da cabeça"),
    ("orelha_z", 0.0, "base da orelha: à frente da junta da cabeça"),
    ("cauda", 0.62, "comprimento da cauda; 0 = sem"),
    ("cauda_ang", -40.0, "graus que a cauda sobe (+) ou cai (−) na base"),
    ("cauda_curva", 0.0, "graus que cada gomo da cauda sobe a mais que o anterior"),
    ("cauda_n", 4.0, "gomos da cauda, 1 a 8"),
    ("asas", 0.0, "comprimento de cada asa; 0 = sem"),
    ("voo", 0.7, "quanto sobe do chão quando voa"),
    ("passada", 1.10, "quanto anda por ciclo do passo"),
    ("corrida", 2.40, "quanto anda por ciclo da corrida"),
    ("salto", 0.8, "altura do pulo, em quem anda aos pulos"),
    ("ondula", 0.0, "graus que o corpo serpenteia ao andar"),
    ("ritmo", 1.0, "velocidade das patas: 1 = 0,8 s por ciclo do passo"),
    ("peso", 0.4, "0 = leve e saltitante, 1 = pesado e arrastado"),
];

const BIPEDE: &[Medida] = &[
    ("dorso", 0.62, "altura do meio do corpo"),
    ("corpo", 0.50, "comprimento do corpo"),
    ("postura", 20.0, "graus que o corpo fica em pé: 0 = deitado, 90 = em pé"),
    ("quadril", 0.50, "altura em que a perna começa"),
    ("bitola", 0.11, "meia distância entre os pés"),
    ("pe", 0.20, "altura do tornozelo"),
    ("jarrete", 0.08, "quanto o tornozelo fica atrás dos dedos"),
    ("pescoco", 0.20, "comprimento do pescoço"),
    ("pescoco_ang", 70.0, "graus que o pescoço sobe"),
    ("pescoco_n", 1.0, "gomos do pescoço, 1 a 5"),
    ("cabeca", 1.0, "tamanho da cabeça: escala das partes dela"),
    ("cabeca_ang", 0.0, "graus que o focinho sobe (+) ou desce (−)"),
    ("orelha_x", 0.05, "base da orelha: para o lado do meio da cabeça"),
    ("orelha_y", 0.10, "base da orelha: acima da junta da cabeça"),
    ("orelha_z", 0.0, "base da orelha: à frente da junta da cabeça"),
    ("bracos", 0.30, "comprimento das asinhas ou dos bracinhos; 0 = sem"),
    ("braco_x", 0.18, "distância do meio do corpo ao ombro"),
    ("cauda", 0.0, "comprimento da cauda; 0 = sem"),
    ("cauda_ang", 40.0, "graus que a cauda sobe (+) ou cai (−) na base"),
    ("cauda_curva", 0.0, "graus que cada gomo da cauda sobe a mais que o anterior"),
    ("cauda_n", 2.0, "gomos da cauda, 1 a 8"),
    ("passada", 0.80, "quanto anda por ciclo do passo"),
    ("corrida", 1.50, "quanto anda por ciclo da corrida"),
    ("ginga", 6.0, "graus que o corpo balança para os lados ao andar"),
    ("rosto", 1.0, "quanto o rosto acompanha o giro do corpo: em corpo redondo, menos que 1 puxa os olhos para quem olha"),
    ("ritmo", 1.0, "velocidade das patas: 1 = 0,8 s por ciclo do passo"),
];

const ARTROPODE: &[Medida] = &[
    ("alto", 0.45, "altura do corpo acima do chão"),
    ("corpo", 0.50, "comprimento do tórax, onde as patas nascem"),
    ("abdome", 0.60, "comprimento do abdome"),
    ("abdome_ang", 12.0, "graus que o abdome sobe para trás"),
    ("pares", 4.0, "pares de patas, 2 a 5"),
    ("quadril_x", 0.16, "distância do meio do corpo à base das patas"),
    ("leque_d", 55.0, "graus que o par da frente aponta para a frente"),
    ("leque_t", -50.0, "graus que o par de trás aponta: negativo = para trás"),
    ("alcance", 0.85, "distância do meio do corpo aos pés"),
    ("arco", 1.40, "folga das patas: 1,05 = esticadas; 1,6 = joelhos bem acima do corpo"),
    ("tarso", 0.14, "altura do último trecho da pata"),
    ("cabeca", 1.0, "tamanho da cabeça: escala das partes dela"),
    ("cabeca_ang", -10.0, "graus que a cabeça sobe (+) ou desce (−)"),
    ("orelha_x", 0.06, "base da antena: para o lado do meio da cabeça"),
    ("orelha_y", 0.06, "base da antena: acima da junta da cabeça"),
    ("orelha_z", 0.12, "base da antena: à frente da junta da cabeça"),
    ("pincas", 0.0, "comprimento de cada braço com pinça; 0 = sem"),
    ("pinca_abre", 38.0, "graus que o braço da pinça abre para o lado"),
    ("cauda", 0.0, "comprimento da cauda; 0 = sem"),
    ("cauda_ang", 40.0, "graus que a cauda sobe na base"),
    ("cauda_curva", 32.0, "graus que cada gomo da cauda sobe a mais que o anterior"),
    ("cauda_n", 5.0, "gomos da cauda, 1 a 8"),
    ("passada", 0.90, "quanto anda por ciclo do passo"),
    ("corrida", 1.50, "quanto anda por ciclo da corrida"),
    ("de_lado", 0.0, "graus que o corpo vira em relação ao andar: 75 = anda de lado, como caranguejo"),
    ("ritmo", 1.0, "velocidade das patas: 1 = 0,64 s por ciclo do passo"),
];

const SERPENTE: &[Medida] = &[
    ("comprimento", 2.6, "comprimento do corpo que fica no chão"),
    ("gomos", 12.0, "vértebras do corpo, 5 a 24"),
    ("raio", 0.11, "altura do meio do corpo acima do chão: a grossura dele"),
    ("onda", 0.24, "quanto o corpo abre para os lados ao ondular"),
    ("ondas", 1.4, "quantas ondas cabem no corpo"),
    ("pescoco", 0.55, "comprimento da parte erguida"),
    ("pescoco_ang", 70.0, "graus que a parte erguida sobe"),
    ("pescoco_curva", 0.0, "graus que cada gomo do pescoço sobe a mais (+) ou a menos (−) que o anterior"),
    ("pescoco_n", 3.0, "gomos da parte erguida, 1 a 6"),
    ("cabeca", 1.0, "tamanho da cabeça: escala das partes dela"),
    ("cabeca_ang", -6.0, "graus que o focinho sobe (+) ou desce (−)"),
    ("orelha_x", 0.05, "base do chifre ou da antena: para o lado"),
    ("orelha_y", 0.08, "base do chifre ou da antena: acima da junta da cabeça"),
    ("orelha_z", 0.0, "base do chifre ou da antena: à frente da junta da cabeça"),
    ("passada", 0.8, "quanto anda por ciclo quando rasteja encolhendo e esticando"),
    ("ritmo", 1.0, "velocidade: 1 = 0,8 s por ciclo"),
];

const GOSMA: &[Medida] = &[
    ("largura", 0.62, "meia largura parada"),
    ("mole", 0.5, "quanto estica e achata: 0 a 1"),
    ("rosto", 0.74, "quanto o rosto acompanha o giro do corpo: menos que 1 puxa os olhos para quem olha"),
    ("salto", 0.75, "altura do pulo"),
    ("passada", 1.3, "distância de cada pulo"),
    ("ritmo", 1.0, "velocidade: 1 = 0,8 s por pulo"),
];

const VOADOR: &[Medida] = &[
    ("voo", 1.5, "altura do meio do corpo acima do chão"),
    ("corpo", 0.6, "comprimento do corpo"),
    ("postura", 55.0, "graus que o corpo fica em pé: 0 = deitado, 90 = em pé"),
    ("cabeca", 1.0, "tamanho da cabeça: escala das partes dela"),
    ("cabeca_ang", 0.0, "graus que o focinho sobe (+) ou desce (−)"),
    ("orelha_x", 0.13, "base da orelha: para o lado do meio da cabeça"),
    ("orelha_y", 0.24, "base da orelha: acima da junta da cabeça"),
    ("orelha_z", 0.0, "base da orelha: à frente da junta da cabeça"),
    ("asas", 1.6, "comprimento de cada asa aberta"),
    ("asa_raiz", 0.16, "distância do meio do corpo ao ombro da asa"),
    ("asa_tomba", 45.0, "graus que o pano da asa deita: 0 = de pé, virado para a frente; 90 = deitado"),
    ("cauda", 0.0, "comprimento da cauda; 0 = sem"),
    ("cauda_ang", 0.0, "graus que a cauda sobe (+) ou desce (−) em relação ao corpo"),
    ("cauda_n", 3.0, "gomos da cauda, 1 a 8"),
    ("patas", 0.0, "comprimento das patas penduradas; 0 = sem"),
    ("batida", 0.64, "segundos por ciclo do voo"),
    ("batidas", 1.0, "batidas de asa por ciclo: 1 = morcego, 4 = zumbido de abelha"),
    ("amplo", 46.0, "graus que a asa sobe e desce"),
    ("passada", 2.2, "quanto anda por ciclo"),
];

const FLUTUANTE: &[Medida] = &[
    ("voo", 0.60, "altura do meio do corpo acima do chão"),
    ("corpo", 0.30, "do meio do corpo ao pescoço"),
    ("cabeca", 1.0, "tamanho da cabeça: escala das partes dela"),
    ("cabeca_ang", 0.0, "graus que o rosto sobe (+) ou desce (−)"),
    ("orelha_x", 0.10, "base do chifre ou da orelha: para o lado do meio da cabeça"),
    ("orelha_y", 0.16, "base do chifre ou da orelha: acima da junta da cabeça"),
    ("orelha_z", 0.0, "base do chifre ou da orelha: à frente da junta da cabeça"),
    ("bracos", 0.0, "comprimento de cada braço; 0 = sem"),
    ("braco_x", 0.20, "distância do meio do corpo ao ombro"),
    ("saia", 0.0, "comprimento da cauda de pano ou de fumaça pendurada; 0 = sem"),
    ("saia_n", 4.0, "gomos da cauda pendurada, 1 a 8"),
    ("orbita", 0.0, "raio em que pedaços soltos giram em volta; 0 = sem"),
    ("orbita_y", 0.0, "altura dos pedaços soltos em relação ao meio do corpo"),
    ("orbita_n", 0.0, "quantos pedaços soltos, 0 a 8"),
    ("balanco", 0.05, "quanto sobe e desce ao pairar"),
    ("passada", 1.2, "quanto anda por ciclo"),
    ("ritmo", 1.0, "velocidade: 1 = 0,96 s por ciclo"),
];

const PLANTA: &[Medida] = &[
    ("caule", 1.0, "comprimento do caule"),
    ("caule_ang", 115.0, "graus do primeiro gomo: 90 = reto para cima, mais que isso = para trás"),
    ("caule_curva", -20.0, "graus que cada gomo do caule vira: negativo = para a frente"),
    ("caule_n", 5.0, "gomos do caule, 2 a 8"),
    ("cabeca", 1.0, "tamanho da cabeça: escala das partes dela"),
    ("cabeca_ang", 0.0, "graus que a boca sobe (+) ou desce (−)"),
    ("orelha_x", 0.10, "base da pétala ou do chifre: para o lado"),
    ("orelha_y", 0.12, "base da pétala ou do chifre: acima da junta da cabeça"),
    ("orelha_z", 0.0, "base da pétala ou do chifre: à frente da junta da cabeça"),
    ("folhas", 2.0, "pares de folhas ao pé do caule, 0 a 4"),
    ("folha", 0.42, "comprimento de cada folha"),
    ("folha_ang", 28.0, "graus que as folhas sobem"),
    ("alcance", 0.7, "até onde o bote vai"),
    ("ritmo", 1.0, "velocidade: 1 = 1 s por balanço"),
];

const BAU: &[Medida] = &[
    ("alto", 0.55, "altura da dobradiça da tampa"),
    ("fundo", 0.60, "da dobradiça à frente"),
    ("lingua", 0.60, "comprimento da língua; 0 = sem"),
    ("lingua_n", 4.0, "gomos da língua, 1 a 6"),
    ("salto", 0.40, "altura do pulo"),
    ("passada", 0.9, "distância de cada pulo"),
    ("ritmo", 1.0, "velocidade: 1 = 0,8 s por pulo"),
];

pub fn medidas_do_plano(p: &str) -> &'static [Medida] {
    match p {
        "quadrupede" => QUADRUPEDE,
        "bipede" => BIPEDE,
        "artropode" => ARTROPODE,
        "serpente" => SERPENTE,
        "gosma" => GOSMA,
        "voador" => VOADOR,
        "flutuante" => FLUTUANTE,
        "planta" => PLANTA,
        _ => BAU,
    }
}

/// Movimentos de cada plano: (nome, o que é).
pub fn movimentos_do_plano(p: &str) -> &'static [(&'static str, &'static str)] {
    match p {
        "quadrupede" => &[
            ("respira", "parado"),
            ("passo", "quatro tempos: traseira, dianteira do mesmo lado, e o outro lado"),
            ("trote", "dois tempos, patas em diagonal"),
            ("galope", "corrida com a coluna que dobra e estica"),
            ("salto", "anda aos pulos, como sapo"),
            ("voo", "bate as asas fora do chão (precisa de medidas.asas)"),
            ("mordida", "recua, bota e fecha a boca"),
            ("chifrada", "raspa o chão, abaixa a cabeça e investe"),
            ("patada", "ergue-se e desce uma pata"),
            ("empina", "fica nas patas de trás e pisa"),
            ("sopro", "joga o pescoço para trás e cospe (cor 'sopro')"),
            ("linguada", "estica a língua de uma vez (osso 'lingua')"),
            ("uiva", "ergue o focinho e uiva ou ruge"),
            ("esconde", "recolhe a cabeça e as patas no casco"),
            ("dorme", "deitado, respirando"),
            ("dor", "leva o golpe"),
            ("tomba", "morre caindo de lado"),
        ],
        "bipede" => &[
            ("respira", "parado"),
            ("passo", "anda gingando"),
            ("corrida", "corre de braços abertos"),
            ("bicada", "recua e desce a cabeça"),
            ("cabecada", "encolhe e se joga de cabeça"),
            ("esporos", "incha e solta uma nuvem (cor 'esporo')"),
            ("cisca", "come do chão"),
            ("dor", "leva o golpe"),
            ("tomba", "morre caindo"),
        ],
        "artropode" => &[
            ("respira", "parado, abdome pulsando"),
            ("marcha", "patas alternadas, metade no chão"),
            ("corrida", "a mesma marcha, rápida"),
            ("bote", "ergue as patas da frente e salta"),
            ("ferroada", "a cauda passa por cima e fere"),
            ("pincada", "abre as pinças e fecha à frente"),
            ("dor", "leva o golpe"),
            ("vira", "morre de costas, patas encolhidas"),
        ],
        "serpente" => &[
            ("respira", "cabeça erguida, balançando"),
            ("onda", "desliza em curvas pelo próprio rastro"),
            ("rasteja", "encolhe e estica, como verme"),
            ("bote", "recua em S e estica de uma vez"),
            ("dor", "leva o golpe"),
            ("tomba", "morre estirada"),
        ],
        "gosma" => &[("respira", "parada"), ("pulo", "anda aos pulos"), ("bote", "encolhe e se joga"), ("dor", "leva o golpe"), ("derrete", "morre virando poça")],
        "voador" => &[("paira", "bate as asas no lugar"), ("voo", "voa para a frente"), ("mergulho", "sobe, abre as asas e mergulha"), ("ferroada", "encolhe o corpo e fere com a cauda"), ("dor", "leva o golpe"), ("cai", "morre caindo no chão")],
        "flutuante" => &[("flutua", "paira no lugar"), ("desliza", "avança inclinado"), ("investida", "recua e se joga"), ("soco", "ergue os braços e bate"), ("conjura", "junta as mãos e lança (cor 'sopro')"), ("dor", "leva o golpe"), ("dissolve", "morre sumindo de baixo para cima"), ("desmorona", "morre caindo aos pedaços"), ("despenca", "morre caindo no chão")],
        "planta" => &[("balanca", "parada, balançando"), ("bote", "recua em S e morde longe"), ("cospe", "incha e cospe (cor 'sopro')"), ("dor", "leva o golpe"), ("murcha", "morre tombando")],
        _ => &[("disfarca", "parado, abrindo uma fresta"), ("pulo", "anda aos pulos"), ("mordida", "abre a tampa e fecha à frente"), ("dor", "leva o golpe"), ("desmonta", "morre aberto, língua de fora")],
    }
}

/// Ossos que uma criatura com estas medidas tem.
pub fn ossos_do_plano(b: &Bicho) -> Vec<String> {
    esqueleto(b).nos.into_iter().map(|n| n.nome).collect()
}

/// Vetor no plano de lado: `g` graus acima da horizontal, para a frente.
fn sobe(g: f32) -> Vec3 {
    let (s, c) = g.to_radians().sin_cos();
    Vec3::new(0.0, s, c)
}

const LADOS: [(&str, f32); 2] = [("l", 1.0), ("r", -1.0)];

/// Braço, antebraço e três dedos de cada asa aberta, presos a `pai`. `c`: para onde o pano desce. Os dedos de
/// trás caem um pouco para fora do plano do braço: asa toda reta, vista de canto, seria um risco.
fn asas(e: &mut Esqueleto, pai: usize, raiz: Vec3, env: f32, c: Vec3) {
    for (n, s) in LADOS {
        let x = Vec3::X * s;
        let ombro = Vec3::new(raiz.x * s, raiz.y, raiz.z);
        let cot = ombro + (x * 0.26 - c * 0.12) * env;
        let punho = cot + (x * 0.24 - c * 0.16) * env;
        let a1 = e.por(&format!("asa1_{n}"), Some(pai), ombro, cot);
        let a2 = e.por(&format!("asa2_{n}"), Some(a1), cot, punho);
        for (k, (g, comp)) in [(10.0f32, 0.54f32), (50.0, 0.56), (88.0, 0.50)].into_iter().enumerate() {
            let (sn, cs) = g.to_radians().sin_cos();
            e.por(&format!("dedo{}_{n}", k + 1), Some(a2), punho, punho + (x * cs + c * sn - x.cross(c) * s * 0.28 * sn) * comp * env);
        }
    }
}

/// Cabeça, mandíbula e orelhas a partir da junta `a`, olhando para `d`. A medida `cabeca` aumenta tudo o que
/// elas carregam.
fn cabeca(e: &mut Esqueleto, b: &Bicho, pai: usize, a: Vec3) {
    let ec = b.med("cabeca");
    let k = ec * b.altura;
    let d = Vec3::Z;
    let cab = e.por("cabeca", Some(pai), a, a + d * 0.36 * k);
    e.nos[cab].gira = super::corpo::rx(-b.med("cabeca_ang"));
    // A língua mora dentro da boca e sai esticando.
    let mut novos = vec![cab, e.por("mandibula", Some(cab), a, a + d * 0.30 * k), e.por("lingua", Some(cab), a + d * 0.18 * k, a + d * 0.56 * k)];
    for (n, s) in LADOS {
        let o = a + Vec3::new(b.med("orelha_x") * s, b.med("orelha_y"), b.med("orelha_z")) * k;
        novos.push(e.por(&format!("orelha_{n}"), Some(cab), o, o + Vec3::Y * 0.18 * k));
    }
    // A mandíbula abre pelo canto da boca: girando pela nuca ela cairia dentro do pescoço.
    e.nos[novos[1]].gonzo = Vec3::new(0.0, -0.05, 0.04) * k;
    novos.into_iter().for_each(|i| e.nos[i].esc = ec);
}

/// Gomos numerados a partir de `a`, cada um com a sua direção. Devolve o último osso e onde ele acaba.
fn cadeia(e: &mut Esqueleto, nome: &str, pai: usize, a: Vec3, n: usize, comp: f32, dir: impl Fn(usize) -> Vec3) -> (usize, Vec3) {
    let (mut a, mut pai) = (a, pai);
    for i in 0..n {
        let z = a + dir(i) * comp / n as f32;
        pai = e.por(&format!("{nome}{}", i + 1), Some(pai), a, z);
        a = z;
    }
    (pai, a)
}

/// Pata de quatro ossos do quadril `h` ao apoio `t`: `torn` é onde o último trecho começa, `folga` quanto os dois
/// ossos longos sobram (é o que dobra o joelho) e `meio` onde o joelho fica no caminho.
struct Pata<'a> {
    nomes: [&'a str; 4],
    lado: &'a str,
    pai: usize,
    h: Vec3,
    torn: Vec3,
    t: Vec3,
    folga: f32,
    meio: f32,
    polo: Vec3,
    tras: bool,
    corre: [f32; 2],
}
fn pata(e: &mut Esqueleto, k: f32, p: Pata) {
    // Em repouso os dois ossos longos ficam na linha; quem dobra é o cálculo da pata.
    let (d, eixo) = ((p.h - p.torn).length() * p.folga, (p.torn - p.h).normalize_or(Vec3::NEG_Y));
    let j = p.h + eixo * d * p.meio;
    let nome = |i: usize| format!("{}_{}", p.nomes[i], p.lado);
    let i1 = e.por(&nome(0), Some(p.pai), p.h, j);
    let i2 = e.por(&nome(1), Some(i1), j, j + eixo * d * (1.0 - p.meio));
    let i3 = e.por(&nome(2), Some(i2), p.torn, p.t);
    let i4 = e.por(&nome(3), Some(i3), p.t, p.t + Vec3::Z * 0.1 * k);
    e.pernas.push(Perna { ossos: [i1, i2, i3, i4], polo: p.polo.normalize(), pe: p.t, tras: p.tras, corre: [p.corre[0], p.corre[1] * k] });
}

/// Patas de cada par de um artrópode, do nome do primeiro osso ao último.
pub const PATA_EM_ARCO: [&str; 4] = ["femur", "tibia", "tarso", "ponta"];

pub fn esqueleto(b: &Bicho) -> Esqueleto {
    let mut e = Esqueleto::default();
    let k = b.altura;
    let m = |n: &str| b.med(n);
    let gomos = |n: &str, max: f32| m(n).round().clamp(1.0, max) as usize;
    let y = |f: f32| Vec3::Y * f * k;
    // Para trás em vez de para a frente.
    let re = |v: Vec3| v * Vec3::new(1.0, 1.0, -1.0);
    match b.plano.as_str() {
        "quadrupede" => {
            let (c, yd) = (m("corpo") * k, m("dorso") * k);
            let yg = yd + m("garupa") * k;
            let tronco = e.por("tronco", None, Vec3::new(0.0, yd, -c / 6.0), Vec3::new(0.0, yd, c / 6.0));
            let peito = e.por("peito", Some(tronco), Vec3::new(0.0, yd, c / 6.0), Vec3::new(0.0, yd, c / 2.0));
            let garupa = e.por("garupa", Some(tronco), Vec3::new(0.0, yd, -c / 6.0), Vec3::new(0.0, yg, -c / 2.0));
            let (pai, a) = cadeia(&mut e, "pescoco", peito, Vec3::new(0.0, yd + 0.04 * k, c * 0.46), gomos("pescoco_n", 5.0), m("pescoco") * k, |i| sobe(m("pescoco_ang") + m("pescoco_curva") * i as f32));
            cabeca(&mut e, b, pai, a);
            if m("cauda") > 0.0 {
                cadeia(&mut e, "cauda", garupa, Vec3::new(0.0, yg + 0.05 * k, -c * 0.5), gomos("cauda_n", 8.0), m("cauda") * k, |i| re(sobe(m("cauda_ang") + m("cauda_curva") * i as f32)));
            }
            if m("asas") > 0.0 {
                asas(&mut e, peito, Vec3::new(0.10 * k, yd + 0.16 * k, c * 0.16), m("asas") * k, Vec3::new(0.0, -0.45, -0.89));
            }
            let abre = m("abre").clamp(0.0, 1.0);
            for (tras, pai, nomes) in [(false, peito, ["braco", "antebraco", "mao", "pata_d"]), (true, garupa, ["coxa", "canela", "pe", "pata_t"])] {
                for (lado, s) in LADOS {
                    let (bit, alto, pe) = if tras { (m("bitola_t"), m("quadril"), m("pe_t")) } else { (m("bitola_d"), m("ombro"), m("pe_d")) };
                    let z = if tras { -c * 0.5 } else { c * 0.44 };
                    let h = Vec3::new(bit * k * s, alto * k, z);
                    let t = Vec3::new((bit + 0.30 * abre) * k * s, 0.0, z + if tras { 0.02 * k } else { 0.03 * k });
                    let torn = t + Vec3::new(-0.06 * abre * s, pe, if tras { -m("jarrete") } else { -0.02 }) * k;
                    // O cotovelo fica junto do peito e a pata desce reta dele; o joelho fica no meio.
                    let (meio, folga) = if tras { (0.50, 1.10) } else { (0.42, 1.045) };
                    let polo = (Vec3::NEG_Z * if tras { -1.0 } else { 1.0 }).lerp(Vec3::new(0.7 * s, 0.7, 0.0), abre);
                    pata(&mut e, k, Pata { nomes, lado, pai, h, torn, t, folga, meio, polo, tras, corre: if tras { [0.24, 0.08] } else { [0.32, 0.11] } });
                }
            }
        }
        "bipede" => {
            let (c, d) = (y(m("dorso")), sobe(m("postura")) * m("corpo") * 0.5 * k);
            let corpo = e.por("corpo", None, c, c + d);
            let ventre = e.por("ventre", Some(corpo), c, c - d);
            let (pai, a) = cadeia(&mut e, "pescoco", corpo, c + d * 0.9, gomos("pescoco_n", 5.0), m("pescoco") * k, |_| sobe(m("pescoco_ang")));
            cabeca(&mut e, b, pai, a);
            if m("cauda") > 0.0 {
                cadeia(&mut e, "cauda", ventre, c - d, gomos("cauda_n", 8.0), m("cauda") * k, |i| re(sobe(m("cauda_ang") + m("cauda_curva") * i as f32)));
            }
            for (lado, s) in LADOS {
                if m("bracos") > 0.0 {
                    let a = c + d * 0.45 + Vec3::X * m("braco_x") * k * s;
                    e.por(&format!("braco_{lado}"), Some(corpo), a, a + Vec3::new(0.16 * s, -0.40, -0.90) * m("bracos") * k);
                }
                let h = Vec3::new(m("bitola") * s, m("quadril"), 0.0) * k;
                let t = Vec3::new(m("bitola") * s, 0.0, 0.03) * k;
                let torn = t + Vec3::new(0.0, m("pe"), -m("jarrete")) * k;
                pata(&mut e, k, Pata { nomes: ["coxa", "canela", "pe", "pata"], lado, pai: corpo, h, torn, t, folga: 1.12, meio: 0.5, polo: Vec3::Z, tras: true, corre: [0.15, 0.04] });
            }
        }
        "artropode" => {
            let (c, h) = (m("corpo") * k, m("alto") * k);
            let corpo = e.por("corpo", None, Vec3::new(0.0, h, 0.0), Vec3::new(0.0, h, c * 0.5));
            let a = Vec3::new(0.0, h, -c * 0.40);
            let z = a + re(sobe(m("abdome_ang"))) * m("abdome") * k;
            let abdome = e.por("abdome", Some(corpo), a, z);
            cabeca(&mut e, b, corpo, Vec3::new(0.0, h, c * 0.42));
            if m("cauda") > 0.0 {
                cadeia(&mut e, "cauda", abdome, a.lerp(z, 0.92), gomos("cauda_n", 8.0), m("cauda") * k, |i| re(sobe(m("cauda_ang") + m("cauda_curva") * i as f32)));
            }
            let n = m("pares").round().clamp(2.0, 5.0) as usize;
            for (lado, s) in LADOS {
                if m("pincas") > 0.0 {
                    let g = m("pinca_abre").to_radians();
                    let p = m("pincas") * k;
                    let a = Vec3::new(m("quadril_x") * 0.9 * k * s, h, c * 0.42);
                    let cot = a + Vec3::new(g.sin() * s, 0.12, g.cos()) * p * 0.46;
                    let z = cot + Vec3::new(-0.25 * s, 0.06, 1.0).normalize() * p * 0.54;
                    let b1 = e.por(&format!("braco_{lado}"), Some(corpo), a, cot);
                    let b2 = e.por(&format!("antebraco_{lado}"), Some(b1), cot, z);
                    e.por(&format!("garra_{lado}"), Some(b2), cot.lerp(z, 0.45), z);
                }
                for i in 0..n {
                    let g = (m("leque_d") + (m("leque_t") - m("leque_d")) * i as f32 / (n - 1) as f32).to_radians();
                    let fora = Vec3::new(g.cos() * s, 0.0, g.sin());
                    let h = Vec3::new(m("quadril_x") * k * s, h, c * 0.42 * (1.0 - 2.0 * i as f32 / (n - 1) as f32));
                    let t = (fora * m("alcance") * k) * Vec3::new(1.0, 0.0, 1.0) + Vec3::Z * h.z * 0.4;
                    let torn = t + (Vec3::Y - fora * 0.25) * m("tarso") * k;
                    let nomes: Vec<String> = PATA_EM_ARCO.iter().map(|o| format!("{o}{}", i + 1)).collect();
                    pata(&mut e, k, Pata { nomes: std::array::from_fn(|j| nomes[j].as_str()), lado, pai: corpo, h, torn, t, folga: m("arco").max(1.02), meio: 0.48, polo: Vec3::Y + fora * 0.25, tras: i * 2 >= n, corre: [0.0; 2] });
                }
            }
        }
        "serpente" => {
            let (comp, r) = (m("comprimento") * k, m("raio") * k);
            let n = m("gomos").round().clamp(5.0, 24.0) as usize;
            // O pivô fica sob o meio do conjunto, um pouco à frente do meio do corpo.
            let z0 = comp * 0.40;
            let ponto = |i: usize| { let t = i as f32 / n as f32; Vec3::new(0.0, r * (1.0 - 0.55 * t * t), z0 - comp * t) };
            let mut pai = e.por("corpo1", None, ponto(0), ponto(1));
            let raiz = pai;
            for i in 1..n {
                pai = e.por(&format!("corpo{}", i + 1), Some(pai), ponto(i), ponto(i + 1));
            }
            let (pai, a) = cadeia(&mut e, "pescoco", raiz, ponto(0), gomos("pescoco_n", 6.0), m("pescoco") * k, |i| sobe(m("pescoco_ang") + m("pescoco_curva") * i as f32));
            cabeca(&mut e, b, pai, a);
        }
        "gosma" => {
            let a = e.por("base", None, Vec3::ZERO, y(0.33));
            let m = e.por("meio", Some(a), y(0.33), y(0.66));
            e.por("topo", Some(m), y(0.66), y(1.0));
        }
        "flutuante" => {
            let (c, d) = (y(m("voo")), y(m("corpo")));
            let corpo = e.por("corpo", None, c, c + d);
            cabeca(&mut e, b, corpo, c + d);
            if m("saia") > 0.0 {
                cadeia(&mut e, "saia", corpo, c, gomos("saia_n", 8.0), m("saia") * k, |_| Vec3::NEG_Y);
            }
            for (lado, s) in LADOS {
                if m("bracos") > 0.0 {
                    let p = m("bracos") * k;
                    let a = c + d * 0.72 + Vec3::X * m("braco_x") * k * s;
                    let cot = a + Vec3::new(0.35 * s, -0.86, 0.10).normalize() * p * 0.48;
                    let b1 = e.por(&format!("braco_{lado}"), Some(corpo), a, cot);
                    e.por(&format!("mao_{lado}"), Some(b1), cot, cot + Vec3::new(0.02 * s, -0.66, 0.60).normalize() * p * 0.52);
                }
            }
            // Os pedaços soltos giram com este osso.
            let eixo = e.por("eixo", Some(corpo), c, c + y(0.05));
            for i in 0..m("orbita_n").round().clamp(0.0, 8.0) as usize {
                let (s, co) = (i as f32 / m("orbita_n").round() * std::f32::consts::TAU + 0.6).sin_cos();
                let a = c + (Vec3::new(s, 0.0, co) * m("orbita") + Vec3::Y * m("orbita_y")) * k;
                e.por(&format!("orbita{}", i + 1), Some(eixo), a, a + y(0.1));
            }
        }
        "planta" => {
            let raiz = e.por("raiz", None, Vec3::ZERO, y(0.05));
            let (pai, a) = cadeia(&mut e, "caule", raiz, Vec3::ZERO, m("caule_n").round().clamp(2.0, 8.0) as usize, m("caule") * k, |i| sobe(m("caule_ang") + m("caule_curva") * i as f32));
            cabeca(&mut e, b, pai, a);
            let n = m("folhas").round().clamp(0.0, 4.0) as usize;
            for i in 0..n {
                for (lado, s) in LADOS {
                    // Em leque, das da frente às de trás.
                    let g = (50.0 - 100.0 * (i as f32 + 0.5) / n as f32).to_radians();
                    let d = Vec3::new(g.cos() * s, m("folha_ang").to_radians().tan(), g.sin()).normalize();
                    e.por(&format!("folha{}_{lado}", i + 1), Some(raiz), Vec3::new(0.03 * s * k, 0.03 * k, 0.0), d * m("folha") * k);
                }
            }
        }
        "bau" => {
            let (h, f) = (m("alto") * k, m("fundo") * k);
            let base = e.por("base", None, Vec3::ZERO, y(m("alto")));
            e.por("tampa", Some(base), Vec3::new(0.0, h, -f * 0.5), Vec3::new(0.0, h, f * 0.5));
            if m("lingua") > 0.0 {
                cadeia(&mut e, "lingua", base, Vec3::new(0.0, h * 0.96, f * 0.10), gomos("lingua_n", 6.0), m("lingua") * k, |i| sobe([4.0, -14.0, -62.0, -84.0, -88.0, -90.0][i.min(5)]));
            }
        }
        _ => {
            let c = y(m("voo"));
            let d = sobe(m("postura")) * m("corpo") * 0.5 * k;
            let corpo = e.por("corpo", None, c, c + d);
            let ventre = e.por("ventre", Some(corpo), c, c - d);
            cabeca(&mut e, b, corpo, c + d);
            let g = m("asa_tomba").to_radians();
            if m("asas") > 0.0 {
                asas(&mut e, corpo, c + d * 0.45 + Vec3::X * m("asa_raiz") * k, m("asas") * k, Vec3::new(0.0, -g.cos(), -g.sin()));
            }
            if m("cauda") > 0.0 {
                cadeia(&mut e, "cauda", ventre, c - d, gomos("cauda_n", 8.0), m("cauda") * k, |_| re(sobe(m("cauda_ang") - m("postura"))));
            }
            if m("patas") > 0.0 {
                for (n, s) in LADOS {
                    let a = c - d * 0.7 + Vec3::X * 0.10 * s * k;
                    e.por(&format!("pata_{n}"), Some(ventre), a, a + Vec3::new(0.02 * s, -0.9, -0.3) * m("patas") * k);
                }
            }
        }
    }
    e
}
