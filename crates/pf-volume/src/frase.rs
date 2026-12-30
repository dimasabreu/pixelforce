//! Do pedido em uma frase ao `Pedido`: "anão guerreiro de barba ruiva, cota de malha, capa verde e machado".
//! Reconhece raça, ofício, corpo, cabelo, barba, olhos, pele, roupa, arma, escudo, tema e a cor de cada um,
//! em português e em inglês. O ofício traz roupa e arma de partida; o que a frase diz vale mais.

use crate::armas::{ARMAS, DUAS_MAOS, ESCUDOS};
use crate::criar::{cor, Item, Pedido, CORES, PECAS};
use crate::item::ItemDito;
use crate::jeito::{self, Jeito};
use crate::nomes::{achar, cor_de_coisa, dobrar, em_ordem, liga, limpar, no_singular, sem_quantia};
use crate::oficios::{tema, Oficio, Tema, MUDAS, OFICIOS};
use crate::racas::{self, Materia, Raca};
use pf_core::color::hex;

/// O que se entendeu e as palavras que não viraram nada.
#[derive(Clone, Debug)]
pub struct Frase {
    pub pedido: Pedido,
    pub sobrou: Vec<String>,
    /// Por que este pedido não é para cá: não há esse corpo, ou é bicho de quatro patas.
    pub recusa: Option<String>,
    /// Peças com a cor escrita na frase; nas outras, a cor é a que o ofício ou a raça costumam usar.
    pub cores_ditas: Vec<String>,
    /// O escudo está na frase; falso = veio com o ofício ou a raça.
    pub escudo_dito: bool,
    /// Peças de roupa que estão na frase; as outras vieram com o ofício ou a raça.
    pub pecas_ditas: Vec<String>,
    /// A frase pede mais de um.
    pub varios: bool,
    /// Nada disse quem é nem o que veste ou segura.
    pub ninguem: bool,
    /// O bicho pedido não tem raça própria: qual entrou no lugar e o que fica diferente.
    pub parecido: Option<String>,
}

/// Onde a peça vai: peças do mesmo lugar não se somam.
fn lugar(p: &str) -> &'static str {
    match p {
        "camisa" | "camiseta" | "regata" | "tunica" | "robe" | "vestido" | "sobretudo" | "cota" | "couraca" | "armadura_couro" | "escamas" => "tronco",
        "tabardo" | "avental" | "colete" => "sobre",
        "gola_pele" | "cachecol" | "gola_alta" => "pescoco",
        "ombreiras" | "ombreiras_couro" | "ombreiras_espinho" => "ombro",
        "bracadeiras" => "braco",
        "luvas" | "manoplas" => "mao",
        "calca" | "calcao" | "saia" | "trapo" => "perna",
        "botas" | "botas_altas" | "botas_metal" | "sapatos" | "cascos" => "pe",
        "cinto" | "faixa" => "cintura",
        "elmo" | "elmo_chifres" | "elmo_fechado" | "elmo_crista" | "elmo_alado" | "capacete_campanha" | "capacete_visor" | "kabuto" | "chapeu_mago" | "chapeu_bobo" | "chapeu" | "capuz" | "coroa" | "tiara" | "bandana" | "faixa_testa" => "cabeca",
        "capa" | "capa_curta" => "capa",
        "mochila" | "aljava" | "asas" | "asas_pena" | "asas_fada" => "costas",
        "grevas" => "canela",
        "mascara" | "mascara_corvo" => "rosto",
        p if p.starts_with("cauda") => "cauda",
        p if p.starts_with("chifres") => "chifres",
        _ => "",
    }
}

/// Peça de metal que "armadura negra" pinta junto com o peitoral.
fn placa(p: &str) -> bool {
    matches!(p, "couraca" | "escamas" | "cota" | "ombreiras" | "ombreiras_espinho" | "manoplas" | "grevas" | "botas_metal" | "elmo" | "elmo_fechado" | "elmo_chifres" | "elmo_crista" | "elmo_alado" | "kabuto")
}

/// Este penteado some debaixo desta peça?
fn esconde(peca: &str, penteado: &str) -> bool {
    let alto = matches!(penteado, "moicano" | "espetado" | "afro" | "coque");
    match peca {
        "capuz" => alto || matches!(penteado, "rabo" | "trancas" | "longo"),
        "elmo" | "elmo_chifres" | "elmo_fechado" | "elmo_crista" | "elmo_alado" | "capacete_campanha" | "kabuto" => alto || penteado == "rabo",
        "capacete_visor" => !penteado.is_empty(),
        "chapeu" | "chapeu_mago" | "chapeu_bobo" | "bandana" => alto,
        _ => false,
    }
}

/// De quem é a próxima cor ou o próximo tamanho.
#[derive(Clone, Copy, PartialEq)]
enum Foco {
    /// A roupa de alguém com ofício.
    Pessoa,
    /// "Mulher", "homem", "menino": cor de pele ou de cabelo antes de cor de roupa.
    Gente,
    Bicho,
    Cabelo,
    Barba,
    Olhos,
    Pele,
    Roupa(usize),
    /// A barra ou o forro da peça.
    Borda(usize),
    Detalhe,
    Arma,
    Escudo,
    /// A borda do escudo.
    Aro,
    /// O cristal do cajado.
    Magia,
    Outro,
}

/// Cor na frase. "Negro" e "escuro" são tons de pele só quando se fala da pele.
fn tom(p: &str, foco: Foco) -> Option<&'static str> {
    let p = if p == "dark" && foco != Foco::Pessoa && foco != Foco::Gente { "escura" } else { p };
    let c = achar(p, &CORES.map(|c| c.0))?;
    match (c, foco) {
        (c, Foco::Pele) => Some(c),
        ("escura", Foco::Cabelo | Foco::Barba) => Some("preto"),
        ("clara", Foco::Cabelo | Foco::Barba) => Some("loiro"),
        (c, _) => cor_de_coisa(c),
    }
}

fn um(p: &str, l: &str) -> bool {
    l.split(' ').any(|x| !x.is_empty() && x == p)
}

/// O ofício pela palavra. Mulher fica com a versão dela quando há ("nobre" de vestido).
fn achar_oficio(p: &str, mulher: bool) -> Option<&'static Oficio> {
    let serve = |f: bool| OFICIOS.iter().find(|o| um(p, if f { o.f } else { o.m }));
    serve(mulher).or_else(|| serve(!mulher))
}

/// A palavra é um ofício de gente?
pub(crate) fn tem_oficio(p: &str) -> bool {
    achar_oficio(p, false).is_some()
}

/// Adjetivo de arma que também se diz de gente, de roupa e de cabelo.
fn de_gente(p: &str) -> bool {
    use Jeito::*;
    um(p, "velho velha antigo antiga old ancient") || jeito::jeito(p).is_some_and(|j| !matches!(j, Quebrada | Gasta | Serrilhada | Espinhosa | Runica))
}

/// Arma que guarda magia num cristal.
fn de_magia(arma: &str) -> bool {
    matches!(arma, "cajado" | "varinha" | "cetro")
}

/// Corpos que não há aqui, e o que dizer a quem pede.
const SEM_CORPO: [(&str, &str); 3] = [
    ("sereia tritao mermaid merman sirena", "não há corpo com cauda de peixe. O mais perto é uma elfa de roupa azul com tema água"),
    ("centauro centaur centauride", "não há corpo de cavalo com tronco de gente. Dá para entregar o cavaleiro (criar) e o cavalo (bicho) separados"),
    ("medusa gorgona naga lamia", "não há corpo com cauda de cobra nem cabelo de serpentes. O mais perto é um homem lagarto (raca lagarto)"),
];

/// Bicho em pé sem raça própria: nomes, a raça que serve, a cor do pelo e o que fica diferente ("" = nada).
const EM_PE: &[(&str, &str, &str, &str)] = &[
    ("lobo loba wolf lupino", "lobisomem", "", ""),
    ("caveira skull", "esqueleto", "", ""),
    ("lagarta", "lagarto", "", ""),
    ("onca jaguar leopardo guepardo leopard cheetah", "pantera", "#c8923c", "sem as pintas"),
    ("puma lince cougar lynx", "pantera", "#b98a5c", ""),
    ("panda", "urso", "branco", "sem as manchas pretas"),
    ("hiena chacal anubis hyena jackal", "cachorro", "#b8935a", "com focinho de cachorro"),
    ("porco porca pig hog suino leitao", "javali", "rosa", "com as presas do javali"),
    ("touro boi vaca bull cow bufalo buffalo bisao ox", "minotauro", "", ""),
    ("crocodilo jacare crocodile alligator", "lagarto", "verde_escuro", "com a crista do lagarto"),
    ("iguana camaleao lagartixa salamandra gecko chameleon", "lagarto", "", ""),
    ("dinossauro dinosaur raptor", "lagarto", "", "com focinho de lagarto"),
    ("corvo gralha urubu crow raven vulture", "passaro", "preto", ""),
    ("aguia gaviao falcao condor eagle hawk falcon", "passaro", "marrom", ""),
    ("coruja owl", "passaro", "marrom", "com cara de corvo, e não o rosto redondo da coruja"),
    ("papagaio arara periquito parrot", "passaro", "verde", ""),
    ("galo galinha frango pato ganso cisne gaivota rooster chicken hen duck goose swan", "passaro", "branco", "com bico de corvo"),
    ("dragao dragoa dragon", "draconato", "", ""),
];

/// Nome de bicho no feminino, que o ofício ao lado pode não dizer.
const EM_PE_DELA: &str = "loba porca vaca dragoa galinha lagarta";

/// Bicho que não tem corpo de gente nem parecido aqui.
const SEM_CABECA: &str = "sapo ra perereca frog toad tartaruga jabuti turtle peixe fish tubarao shark polvo octopus lula squid elefante elephant rinoceronte rhino hipopotamo hippo macaco macaca gorila monkey ape gorilla chimpanze cavalo egua horse zebra girafa camelo cervo cerva veado deer alce cabra bode goat carneiro ovelha sheep ram guaxinim raccoon texugo badger esquilo squirrel castor ourico porco_espinho hedgehog morcego bat pinguim penguin cobra serpente naja snake aranha spider formiga ant abelha bee vespa louva_deus mantis inseto insect barata besouro beetle escorpiao scorpion caranguejo crab foca golfinho caracol lesma cogumelo mushroom";

/// Ser que não é bicho nem gente daqui, e a frase que chega mais perto.
const SERES: &[(&str, &str)] = &[
    ("ciclope cyclops", "ogro com clava"),
    ("harpia harpy", "mulher de asas de pena, bracadeiras e botas"),
    ("gargula gargoyle", "demônio de pele cinza com asas"),
    ("espantalho scarecrow", "camponês de chapéu de palha, máscara bege e túnica marrom"),
    ("alien alienigena extraterrestre marciano", "elfo careca de pele verde e túnica prata"),
    ("genio djinn genie", "homem careca de pele azul, colete dourado e calça roxa"),
    ("fantasma ghost espectro assombracao", "morto-vivo de pele azul e cabelo branco"),
    ("elemental", "golem vermelho"),
    ("boneco boneca fantoche marionete doll estatua statue", "robô ou golem, com a cor na frase"),
    ("arvore ent treant tree", "golem marrom de cabelo verde"),
];

/// Raça de bicho que o comando `bicho` não tem.
const SEM_ESPECIE: &str = "coelho coelha coelhinha rabbit bunny hare lebre";

/// O nome do bicho sozinho serve ao animal e a quem tem a cabeça dele: a resposta dá os dois caminhos.
fn de_quatro_ou_em_pe(p: &str, especie: Option<&str>, frase: &str) -> String {
    let animal = especie.map_or(", e o comando bicho não tem esse".to_string(), |_| format!(": use bicho \"{frase}\""));
    format!("'{p}' sozinho é o animal{animal}. Se é gente com cabeça de bicho, em pé, diga o que faz ou veste: criar \"{frase} de túnica azul\"")
}

/// Pelo que vira capa: "capa de lobo". Os bichos que são raça têm a cor deles.
const PELO: &[(&str, &str)] = &[("lobo loba wolf", "cinza"), ("ovelha carneiro cordeiro cabra bode sheep goat", "creme"), ("cervo veado alce rena cavalo vaca boi touro bisao bufalo castor marta deer", "marrom"), ("arminho", "branco"), ("onca leopardo jaguar puma lince", "#c8923c")];

/// A cor do pelo do bicho, quando ele tem pelo.
fn pelo_de(p: &str) -> Option<String> {
    let liso = |r: &Raca| r.cara.focinho.is_none() || matches!(r.nome, "lagarto" | "draconato" | "passaro");
    racas::achar_raca(p).filter(|(r, _)| !liso(r)).map(|(r, _)| r.pele.to_string()).or_else(|| PELO.iter().find(|x| um(p, x.0)).map(|x| x.1.to_string()))
}

/// Como a palavra se prende à de antes.
#[derive(Clone, Copy, Default)]
struct Laco {
    /// Há uma ligação que não é só artigo: "de", "com", "e", "segurando".
    preso: bool,
    /// "Do", "da": um só. "Cavaleiro do leão" tem um brasão; "rei dos ratos" é rato.
    do_da: bool,
    /// A ligação é um "e", e não "com" nem "de".
    e: bool,
    /// Vírgula ou ponto.
    pausa: bool,
    /// "E um", "com uma": começa outra coisa ou outra pessoa.
    outro: bool,
}

const ADJETIVO_DELA: &str = "negra ruiva loira morena parda branca preta vermelha amarela roxa dourada prateada alta baixa baixinha magra gorda gordinha musculosa robusta atletica velha idosa barriguda encapuzada mascarada caolha alada chifruda coroada blindada descalca desarmada brava furiosa malvada zangada seria bonita linda grisalha";

pub fn ler_frase(t: &str) -> Frase {
    let (pecas, cores) = (PECAS.map(|p| p.0), CORES.map(|c| c.0));
    let armas: Vec<&'static str> = ARMAS.iter().map(|a| a.0).filter(|a| *a != "nenhuma").collect();
    let escudos: Vec<&'static str> = ESCUDOS.iter().map(|a| a.0).filter(|a| *a != "nenhum").collect();
    let escrita = t.trim();
    let nome_junto = |p: &str| achar(p, &pecas).or_else(|| achar(p, &armas)).or_else(|| achar(p, &escudos)).or_else(|| achar(p, &cores)).is_some() || racas::achar_raca(p).is_some() || achar_oficio(p, false).is_some();
    let (t, varios) = sem_quantia(t);
    let t = em_ordem(t, &nome_junto);
    let quem = |p: &str| achar_oficio(p, false).is_some() || racas::achar_raca(p).is_some() || EM_PE.iter().any(|x| um(p, x.0)) || um(p, SEM_CABECA) || SERES.iter().any(|x| um(p, x.0));
    // Fora as palavras que só ligam; o resto guarda como foi escrito, para dizer o que não se entendeu, e se
    // veio depois de um "de": o rei de "guarda do rei" não é o personagem.
    let mut pal: Vec<(String, String, bool)> = vec![];
    let mut laco: Vec<Laco> = vec![];
    let mut de = false;
    let mut prende = Laco::default();
    let com_pausa = t.replace([',', '.', ';', ':', '(', ')', '/', '!', '?', '"'], " , ");
    for p in com_pausa.split_whitespace() {
        let l = limpar(p);
        if p == "," {
            prende = Laco { pausa: true, ..Laco::default() };
            continue;
        }
        if l.is_empty() || liga(&l) {
            de |= matches!(l.as_str(), "de" | "do" | "da" | "dos" | "das" | "of");
            prende.do_da |= matches!(l.as_str(), "do" | "da");
            prende.outro |= prende.preso && !de && matches!(l.as_str(), "um" | "uma" | "a" | "an");
            prende.preso |= !matches!(l.as_str(), "" | "a" | "o" | "um" | "uma" | "the" | "an");
            prende.e |= matches!(l.as_str(), "e" | "and");
            continue;
        }
        // "Bruxa e seu gato": o que é dela vem depois.
        if um(&l, "seu sua seus suas his her its their") {
            prende.outro |= prende.preso;
            continue;
        }
        if um(&l, "segurando carregando empunhando usando vestindo tem holding carrying wielding wearing riding") {
            prende.preso = true;
            continue;
        }
        // "Guardas", "goblins": a folha é de um deles.
        let l = no_singular(&l, &quem).unwrap_or(l);
        pal.push((l, p.to_string(), std::mem::take(&mut de)));
        laco.push(std::mem::take(&mut prende));
    }
    // "Longa barba branca": o que vem antes do nome passa para depois dele.
    for i in 1..pal.len() {
        if !laco[i].preso && !laco[i].pausa && um(&pal[i].0, "barba cabelo cabelos olhos") && um(&pal[i - 1].0, "longa longo longos longas curta curto curtos comprida comprido compridos enorme rala") {
            pal.swap(i - 1, i);
        }
    }
    let mut d = Pedido::default();
    let mut dito: Vec<[String; 3]> = vec![];
    let mut tirar: Vec<&str> = vec![];
    let mut oficios: Vec<String> = vec![];
    let mut corpos: Vec<&'static Raca> = vec![];
    let (mut mulher, mut velho, mut sobrou, mut recusa) = (false, false, vec![], None);
    let mut assunto: Option<&'static Tema> = None;
    let mut dito_do_assunto = String::new();
    let mut alguem = false;
    let mut foco = Foco::Pessoa;
    let mut sem = false;
    // "Gigante", "baixinho": quanto da altura comum da raça.
    let mut tamanho = 1.0;
    // "Armadura" sem dizer qual: a do ofício, se ele tiver. "Completa" acrescenta as placas que faltam.
    let (mut armadura, mut completa) = (false, false);
    // O ofício anterior caça ou mata o que vem depois do "de": não é esse o corpo.
    let mut contra = false;
    // A capa de pelo e a cor dela quando ninguém diz outra.
    let mut peluda: Option<(usize, String)> = None;
    // O bicho em pé que é o assunto, e a linha dele na tabela.
    let mut em_pe: Option<(String, Option<&'static (&'static str, &'static str, &'static str, &'static str)>)> = None;
    // O bicho dito pelo nome comum: "gato", e não "homem gato".
    let mut so_bicho: Option<(String, Option<&'static str>)> = None;
    // A arma e o que a frase diz dela.
    let mut arma_dita: Option<ItemDito> = None;
    // O que se diz da arma antes do nome dela, e onde está o último adjetivo que ela aceitou.
    let mut da_frente: Vec<(String, String)> = vec![];
    let mut adjetivo_em = usize::MAX;
    // Onde está a última peça ou arma, a palavra que vem depois de "vestido de", e se a de antes não se entendeu.
    let (mut coisa_em, mut fantasia, mut perdida) = (usize::MAX, usize::MAX, false);
    let mut i = 0;
    'fora: while i < pal.len() {
        for n in (1..=3.min(pal.len() - i)).rev() {
            // "Machado, grande e forte": o nome não atravessa a vírgula.
            if laco[i + 1..i + n].iter().any(|l| l.pausa) {
                continue;
            }
            let p = pal[i..i + n].iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join("_");
            // "Rabo de raposa" é a cauda dela.
            let p = p.strip_prefix("rabo_").map(|x| format!("cauda_{x}")).filter(|c| pecas.contains(&c.as_str())).unwrap_or(p);
            let p = p.as_str();
            let antes = i.checked_sub(1).map_or("", |k| pal[k].0.as_str());
            // "Cabeça de leão" fala do corpo; "elmo de leão" e "machado anão", da peça.
            let do_corpo = matches!(antes, "cabeca" | "rosto" | "cara" | "corpo" | "head" | "face");
            let colado = coisa_em != usize::MAX && coisa_em + 1 == i && !laco[i].preso && !laco[i].pausa;
            let da_peca = !do_corpo && (colado || (pal[i].2 && (perdida || fantasia == i || !matches!(foco, Foco::Pessoa | Foco::Gente | Foco::Bicho | Foco::Outro))));
            let depois_de = pal[i].2;
            // "Cajado e chama na mão": a chama é outra coisa; "espada com chamas", não.
            let da_arma = foco == Foco::Arma && !sem && !laco[i].outro && !(laco[i].preso && !depois_de && (laco[i].e || coisa_em != i - 1) && achar(p, &escudos).is_some());
            // "Orc com machado, grande e forte": o que se diz também de gente só é da arma quando está preso a ela.
            let logo = |k: usize| k != usize::MAX && k + 1 == i;
            let da_arma = da_arma && (colado || !de_gente(p) || (!laco[i].pausa && if laco[i].e { logo(adjetivo_em) } else { laco[i].preso }));
            // "Duas espadas", "com um velho machado": o adjetivo que vem antes do nome.
            let na_frente = n == 1 && !sem && !da_arma && d.arma.is_empty() && jeito::jeito(p).is_some_and(|j| j == Jeito::Par || laco[i].preso || !da_frente.is_empty()) && {
                let k = (i + 1..pal.len()).find(|&k| jeito::jeito(&pal[k].0).is_none() || laco[k].preso || laco[k].pausa).unwrap_or(pal.len());
                k < pal.len() && !laco[k].preso && !laco[k].pausa && (1..=3.min(pal.len() - k)).any(|n| achar(&pal[k..k + n].iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join("_"), &armas).is_some())
            };
            let mut ok = true;
            let corte = match p {
                "careca" | "raspado" | "raspada" | "moicano" | "espetado" | "afro" | "coque" => if p == "raspada" { "raspado" } else { p },
                "curto" | "curtos" | "liso_curto" | "short" => "curto",
                "medio" | "medios" | "ombro" | "medium" => "medio",
                "longo" | "longos" | "comprido" | "compridos" | "solto" | "long" => "longo",
                "rabo" | "rabo_cavalo" | "preso" | "ponytail" => "rabo",
                "trancas" | "tranca" | "trancado" | "braids" | "braided" => "trancas",
                "black_power" | "cacheado" | "crespo" | "curly" => "afro",
                "espetados" | "arrepiado" | "spiky" => "espetado",
                "bald" => "careca",
                "mohawk" => "moicano",
                "bun" => "coque",
                _ => "",
            };
            let so_corte = matches!(corte, "careca" | "moicano" | "coque" | "trancas" | "rabo") || p == "black_power";
            let bicho_atual = corpos.last().is_some_and(|r| r.da_pele);
            if n == 1 && matches!(p, "sem" | "without") {
                sem = true;
                i += 1;
                continue 'fora;
            }
            // "Pirata negra", "guarda ruiva": o ofício serve aos dois, e o adjetivo diz que é mulher.
            if n == 1 && foco == Foco::Pessoa && um(p, ADJETIVO_DELA) {
                // Logo depois de quem é, ou de outro adjetivo: em "ninja de roupa preta" ele fala da roupa.
                mulher |= match i.checked_sub(1).map(|k| pal[k].0.as_str()) {
                    None | Some("jovem" | "personagem" | "npc") => matches!(p, "loira" | "ruiva" | "morena"),
                    Some(x) => um(x, ADJETIVO_DELA) || (x != "sentinela" && achar_oficio(x, false).is_some()) || racas::achar_raca(x).is_some_and(|r| r.0.materia == Materia::Carne),
                };
            }
            if na_frente {
                da_frente.push((p.to_string(), pal[i].1.clone()));
            } else if da_arma && arma_dita.as_mut().is_some_and(|x| x.recebe(p)) {
                // "Machado de ouro", "espada de cabo preto": fala da arma, e não de quem a segura.
                (coisa_em, adjetivo_em) = (i + n - 1, i + n - 1);
            } else if colado && um(p, "grande grandes pequeno pequena pequenos pequenas gigante enorme alto alta velho velha antigo antiga fino fina big small tiny giant huge tall old thin") {
                // "Chapéu grande", "espada velha": é da peça que se fala, e ela não tem essa medida.
                ok = false;
            } else if da_arma && depois_de && achar_oficio(p, mulher).is_some() {
                // "Martelo de ferreiro" é um martelo: não faz dele um ferreiro.
                sobrou.push(format!("{} (em '{} de {}')", pal[i].1, pal[i - 1].1, pal[i].1));
            } else if matches!(p, "cabelo" | "cabelos" | "hair" | "haired") {
                foco = Foco::Cabelo;
                if sem { d.cabelo = "careca".into(); }
            } else if matches!(p, "barba" | "beard") {
                foco = Foco::Barba;
                d.barba = if sem { "nenhuma".into() } else if d.barba.is_empty() { "?".into() } else { d.barba };
            } else if matches!(p, "olho" | "olhos" | "eyes" | "eyed") {
                foco = Foco::Olhos;
            } else if matches!(p, "capa_pele" | "capa_peles" | "capa_pelo" | "manto_pele" | "manto_peles" | "fur_cape" | "fur_cloak") && !sem {
                // Capa de bicho: a gola peluda vem junto, da mesma cor.
                for n in ["gola_pele", "capa"] {
                    dito.push([n.into(), String::new(), String::new()]);
                }
                peluda = Some((dito.len() - 1, "marrom".into()));
                foco = Foco::Roupa(dito.len() - 1);
            } else if n == 1 && i > 0 && matches!(p, "vestido" | "vestida" | "fantasiado" | "fantasiada" | "disfarcado" | "disfarcada" | "dressed") && !laco[i].preso && (p != "vestido" || pal.get(i + 1).is_some_and(|x| x.2)) {
                // "Homem vestido de preto", "menino vestido de pirata": é como ele se veste, não a peça.
                fantasia = i + 1;
                foco = Foco::Pessoa;
            } else if let Some(c) = pelo_de(p).filter(|_| (depois_de || colado) && !do_corpo && (matches!(antes, "pele" | "pelo" | "couro" | "fur") || matches!(foco, Foco::Roupa(k) if matches!(dito[k][0].as_str(), "capa" | "capa_curta" | "gola_pele")))) {
                match foco {
                    // "Botas de pele de urso": só a cor. "Capa de urso": a gola peluda vem junto.
                    Foco::Roupa(k) if !matches!(dito[k][0].as_str(), "capa" | "capa_curta" | "gola_pele") => { if dito[k][1].is_empty() { dito[k][1] = c } }
                    Foco::Roupa(k) => peluda = Some((k, c)),
                    _ => {
                        dito.push(["capa_curta".into(), String::new(), String::new()]);
                        peluda = Some((dito.len() - 1, c));
                        foco = Foco::Roupa(dito.len() - 1);
                    }
                }
            } else if let (true, Foco::Roupa(k)) = (depois_de && matches!(p, "pele" | "peles" | "pelo" | "fur"), foco) {
                // "Botas de pele marrom": a cor é das botas. "Robe azul de pele clara": essa já é a de quem veste.
                if !dito[k][1].is_empty() { foco = Foco::Pele; }
            } else if matches!(p, "pele" | "skin" | "skinned" | "pelo" | "pelagem" | "escama" | "fur") {
                foco = Foco::Pele;
            } else if foco == Foco::Barba && ["curta", "cheia", "longa", "trancada", "comprida", "rala", "grande", "enorme", "gigante", "long", "short", "full", "braided", "thick", "big", "huge"].contains(&p) {
                // A do anão já é longa: quem pede por isso quer que ela desça do peito.
                d.cabeca.barba.comprimento = match p { "longa" | "comprida" | "grande" | "long" | "big" => Some(1.5), "enorme" | "gigante" | "huge" => Some(1.9), _ => d.cabeca.barba.comprimento };
                d.barba = match p { "comprida" | "grande" | "enorme" | "gigante" | "long" | "big" | "huge" => "longa", "rala" | "short" => "curta", "full" | "thick" => "cheia", "braided" => "trancada", p => p }.into();
            } else if ["barbudo", "bigode", "cavanhaque", "bearded", "mustache", "goatee"].contains(&p) {
                d.barba = if sem { "nenhuma" } else { match p { "barbudo" | "bearded" => "cheia", "mustache" => "bigode", "goatee" => "cavanhaque", p => p } }.into();
                foco = Foco::Barba;
            } else if p == "rabo" && bicho_atual && foco != Foco::Cabelo {
                if sem { d.sem.push("cauda".into()) } else { dito.push(["cauda".into(), String::new(), String::new()]); foco = Foco::Roupa(dito.len() - 1) }
            } else if !corte.is_empty() && (foco == Foco::Cabelo || so_corte) {
                d.cabelo = corte.into();
                foco = Foco::Cabelo;
            } else if matches!(p, "franja" | "franja_reta" | "franja_lateral" | "bangs") {
                d.franja = if sem { "nenhuma" } else if p == "franja_lateral" { "lateral" } else { "reta" }.into();
            } else if foco == Foco::Olhos && matches!(p, "brilhante" | "brilhantes" | "acesos" | "brilhando" | "glowing") {
                d.cabeca.olhos.tipo = "brilho".into();
            } else if let Some(o) = ["orelhas_", "ears_"].iter().find_map(|k| p.strip_prefix(k)) {
                match match o { "pontudas" | "pontuda" | "elfo" | "elfa" | "pointy" | "elf" => "elfo", "gato" | "gata" | "cat" => "felina", "coelho" | "bunny" | "rabbit" => "coelho", "lobo" | "wolf" | "cachorro" | "dog" => "lobo", "raposa" | "fox" => "raposa", "urso" | "bear" => "urso", "rato" | "mouse" => "rato", "grandes" | "enormes" | "goblin" => "goblin", _ => "" } { "" => ok = false, x => d.cabeca.orelhas = x.into() }
            } else if let (true, Some(c)) = (matches!(p, "negra" | "negro" | "negras" | "morena" | "moreno" | "parda" | "pardo" | "branca" | "branco") && (foco == Foco::Gente || (mulher && foco == Foco::Pessoa && !oficios.iter().any(|o| matches!(o.as_str(), "cavaleira" | "paladina" | "templaria")) && p != "branca" && !bicho_atual)), Some(p)) {
                // "Mulher negra" fala da pele; "cavaleiro negro", da armadura.
                let (pele, cab) = match c { "negra" | "negro" | "negras" => ("negra", "preto"), "parda" | "pardo" => ("media", "castanho"), "branca" | "branco" => ("clara", ""), _ => ("morena", "#4a2c22") };
                d.cores.insert("pele".into(), pele.into());
                if !cab.is_empty() {
                    d.cores.entry("cabelo".into()).or_insert(cab.into());
                }
            } else if let Some(c) = tom(p, foco).filter(|_| achar(p, &pecas).is_none() || cores.contains(&p)) {
                let cabelo = matches!(c, "ruivo" | "loiro" | "castanho");
                let papel = match foco {
                    Foco::Cabelo => "cabelo",
                    Foco::Barba => "barba",
                    Foco::Pele => "pele",
                    Foco::Detalhe => "detalhe",
                    Foco::Magia => "magia",
                    Foco::Olhos => {
                        d.cabeca.olhos.cor = cor(c).map(hex).unwrap_or_default();
                        ""
                    }
                    Foco::Escudo if matches!(d.escudo.as_str(), "chama" | "frasco") => "magia",
                    Foco::Escudo if d.cores.contains_key("escudo") => "aro",
                    Foco::Aro => "aro",
                    Foco::Escudo => "escudo",
                    Foco::Roupa(k) if dito[k][1].is_empty() => {
                        dito[k][1] = c.into();
                        ""
                    }
                    Foco::Roupa(k) | Foco::Borda(k) if dito[k][2].is_empty() => {
                        dito[k][2] = c.into();
                        ""
                    }
                    // Pelo ruivo é o corpo inteiro de quem tem focinho; nos outros, o cabelo.
                    Foco::Bicho if cabelo && corpos.last().is_some_and(|r| r.cara.focinho.is_none()) => "cabelo",
                    Foco::Bicho => "pele",
                    Foco::Pessoa | Foco::Gente if cabelo => "cabelo",
                    Foco::Pessoa | Foco::Gente if d.cores.contains_key("principal") => "detalhe",
                    Foco::Pessoa | Foco::Gente => "principal",
                    _ => {
                        ok = false;
                        ""
                    }
                };
                if !papel.is_empty() {
                    d.cores.insert(papel.into(), c.into());
                }
            } else if let Some((l, m)) = SEM_CORPO.iter().find(|x| um(p, x.0)) {
                recusa = Some(format!("{}: {m}", l.split(' ').next().unwrap_or("")));
            } else if matches!(p, "mulher" | "moca" | "garota" | "woman" | "female" | "feminina" | "feminino" | "girl" | "dona") {
                (mulher, alguem) = (true, true);
                if p == "girl" || p == "garota" {
                    corpos.extend(racas::raca("crianca").filter(|_| p == "girl" && corpos.is_empty()));
                }
                if corpos.is_empty() { foco = Foco::Gente; }
            } else if matches!(p, "homem" | "rapaz" | "moco" | "man" | "guy" | "male" | "masculino" | "pessoa" | "figura" | "individuo" | "npc" | "person" | "figure" | "human") {
                alguem = true;
                if corpos.is_empty() { foco = Foco::Gente; }
            } else if (p == "pe" && laco[i].preso) || um(p, "humanoide antropomorfico antropomorfica antropomorfo bipede standing humanoid anthropomorphic anthro bipedal") {
                // "Urso em pé", "raposa humanoide": é gente, e o corpo já foi dito.
                alguem = true;
            } else if let (Some((r, _)), false, true) = (racas::achar_raca(p).or_else(|| racas::achar_raca(&dobrar(p))), contra && depois_de, da_peca || (laco[i].do_da && !oficios.is_empty() && !do_corpo)) {
                // "Capa de vampiro", "cavaleiro do leão": nada disso muda quem ele é. "Asas de demônio" já são as que há.
                if !(matches!(r.nome, "demonio") && matches!(antes, "asas" | "asa" | "chifres" | "chifre")) {
                    let lig = if !depois_de { " " } else if laco[i].do_da { " do " } else { " de " };
                    sobrou.push(format!("{} (em '{}{lig}{}')", pal[i].1, pal[i - 1].1, pal[i].1));
                }
            } else if let (Some((r, _)), true) = (racas::achar_raca(p), (laco[i].preso && !depois_de && (!corpos.is_empty() || !oficios.is_empty() || alguem || mulher || em_pe.is_some())) || (laco[i].pausa && !corpos.is_empty() && !d.arma.is_empty())) {
                // "Bruxa e seu gato", "um orc e um goblin": quem vem depois é outro desenho.
                let bicho = r.cara.focinho.is_some().then(|| crate::bicho::especie_de(p)).flatten();
                if bicho.is_none() && !laco[i].outro && corpos.is_empty() {
                    ok = false;
                } else {
                    sobrou.push(format!("{} (é outro desenho: {})", pal[i].1, bicho.map_or("rode criar de novo, só com ele".into(), |e| format!("bicho \"{e}\""))));
                }
            } else if let (Some((r, f)), false) = (racas::achar_raca(p).or_else(|| racas::achar_raca(&dobrar(p))), contra && depois_de) {
                mulher |= f;
                if !corpos.iter().any(|c| c.nome == r.nome) {
                    corpos.push(r);
                }
                let e = crate::bicho::especie_de(p);
                if r.cara.focinho.is_some() && (e.is_some() || um(p, SEM_ESPECIE)) {
                    so_bicho = Some((pal[i..i + n].iter().map(|x| x.1.as_str()).collect::<Vec<_>>().join(" "), e));
                }
                foco = if r.da_pele { Foco::Bicho } else if matches!(r.nome, "crianca" | "humano" | "humana") { Foco::Gente } else { Foco::Pessoa };
            } else if laco[i].outro && !depois_de && (!corpos.is_empty() || !oficios.is_empty() || alguem) && achar_oficio(p, mulher).is_some() {
                sobrou.push(format!("{} (é outro desenho: rode criar de novo, só com ele)", pal[i].1));
            } else if let (Some(e), true) = (crate::bicho::especie_de(p), laco[i].preso && !depois_de && (!corpos.is_empty() || !oficios.is_empty() || alguem || mulher)) {
                sobrou.push(format!("{} (é outro desenho: bicho \"{e}\")", pal[i].1));
            } else if (EM_PE.iter().any(|x| um(p, x.0)) || um(p, SEM_CABECA) || SERES.iter().any(|x| um(p, x.0))) && !(um(p, "cavalo egua horse") && !oficios.is_empty()) && corpos.is_empty() && em_pe.is_none() && !contra && (!laco[i].preso || do_corpo) && dito.is_empty() && d.arma.is_empty() && d.escudo.is_empty() && (tema(p).is_none() || oficios.is_empty()) {
                // "Lobo guerreiro", "bruxa coruja": o bicho é o assunto da frase, e o corpo é o dele.
                em_pe = Some((pal[i..i + n].iter().map(|x| x.1.as_str()).collect::<Vec<_>>().join(" "), EM_PE.iter().find(|x| um(p, x.0))));
                foco = Foco::Bicho;
            } else if let Some(o) = achar_oficio(p, mulher) {
                let so_dela = !OFICIOS.iter().any(|o| um(p, o.m));
                if !(depois_de && !oficios.is_empty()) {
                    mulher |= so_dela || o.raca == "humana";
                    if matches!(p, "anciao" | "idoso" | "ancia" | "idosa" | "elder") {
                        velho = true;
                    }
                    oficios.push(p.into());
                    foco = Foco::Pessoa;
                }
                contra = um(p, "cacador cacadora hunter domador domadora adestrador adestradora treinador treinadora tamer pastor pastora shepherd encantador encantadora");
            } else if matches!(p, "matador" | "exterminador" | "slayer" | "matadora") {
                oficios.push("guerreiro".into());
                contra = true;
            } else if contra && depois_de && (racas::achar_raca(p).is_some() || (n == 1 && [&pecas[..], &armas[..], &escudos[..]].iter().all(|l| achar(p, l).is_none()))) {
                // "Caçador de dragões", "de monstros": o que ele caça não muda o desenho. "De capuz" veste.
                contra = false;
            } else if let Some(x) = match p { "magro" | "magra" | "fino" | "thin" | "skinny" | "slim" | "magricela" => Some("magro"), "gordo" | "gorda" | "gordinho" | "gordinha" | "fat" | "chubby" | "barrigudo" | "barriguda" => Some("gordo"), "forte" | "musculoso" | "musculosa" | "strong" | "muscular" | "buff" => Some("forte"), "robusto" | "robusta" | "parrudo" | "parruda" | "corpulento" | "corpulenta" | "burly" => Some("robusto"), "esguio" | "esguia" | "esbelto" | "esbelta" | "slender" | "lanky" => Some("esguio"), "atarracado" | "atarracada" | "troncudo" | "troncuda" | "stocky" => Some("atarracado"), "atletico" | "atletica" | "athletic" => Some("atletico"), _ => None } {
                d.porte = x.into();
            } else if let Some(h) = match p { "alto" | "alta" | "tall" | "grande" | "big" => Some(1.15), "baixo" | "baixa" | "baixinho" | "baixinha" | "pequeno" | "pequena" | "small" | "short" | "tiny" => Some(0.82), "gigante" | "enorme" | "giant" | "huge" => Some(1.5), _ => None } {
                tamanho = h;
            } else if let Some(h) = p.strip_suffix("_pixels").or(p.strip_suffix("px")).or(p.strip_suffix("_px")).map(|x| x.trim_matches('_')).and_then(|x| x.parse::<f32>().ok()).filter(|h| (24.0..=600.0).contains(h)) {
                d.altura = h;
            } else if let Some(c) = match p { "chibi" | "cabecudo" | "cabecuda" => Some(2.6), "realista" | "realistic" => Some(6.0), _ => None } {
                d.cabecas = c;
            } else if matches!(p, "sorridente" | "sorrindo" | "feliz" | "alegre" | "smiling" | "happy") {
                d.cabeca.boca = "sorriso".into();
            } else if matches!(p, "bravo" | "brava" | "zangado" | "zangada" | "furioso" | "furiosa" | "carrancudo" | "angry" | "malvado" | "malvada" | "evil" | "mau" | "cruel" | "sinistro") {
                d.cabeca.sobrancelha = "brava".into();
            } else if matches!(p, "serio" | "seria" | "serious") {
                d.cabeca.boca = "seria".into();
            } else if matches!(p, "triste" | "sad") {
                d.cabeca.sobrancelha = "triste".into();
            } else if matches!(p, "velho" | "velha" | "idoso" | "idosa" | "old" | "elderly" | "grisalho" | "grisalha") {
                velho = true;
                if oficios.is_empty() && corpos.is_empty() { foco = Foco::Gente; }
                mulher |= p == "velha";
            } else if matches!(p, "desarmado" | "desarmada" | "arma" | "armas" | "unarmed" | "weapon" | "weapons") {
                if sem || matches!(p, "desarmado" | "desarmada" | "unarmed") { d.arma = "nenhuma".into(); } else { ok = false; }
            } else if let Some(k) = match p { "encapuzado" | "encapuzada" | "hooded" => Some("capuz"), "mascarado" | "mascarada" | "masked" => Some("mascara"), "caolho" | "caolha" | "one_eyed" => Some("tapa_olho"), "alado" | "alada" | "winged" => Some("asas_pena"), "chifrudo" | "chifruda" | "horned" => Some("chifres"), "blindado" | "blindada" | "armored" | "armoured" | "encouracado" => Some("couraca"), "coroado" | "coroada" | "crowned" => Some("coroa"), _ => None } {
                armadura |= k == "couraca";
                dito.push([k.into(), String::new(), String::new()]);
            } else if matches!(p, "descalco" | "descalca" | "barefoot") {
                tirar.push("botas");
            } else if let (true, Some(k)) = (matches!(foco, Foco::Roupa(_) | Foco::Borda(_) | Foco::Pessoa | Foco::Gente | Foco::Bicho | Foco::Outro | Foco::Arma | Foco::Escudo), Some(p).filter(|p| um(p, "borda bordas barra barras detalhe detalhes forro enfeite enfeites trim details lining"))) {
                foco = match foco { Foco::Roupa(k) | Foco::Borda(k) => Foco::Borda(k), _ if k.starts_with("forro") => foco, Foco::Escudo => Foco::Aro, _ => Foco::Detalhe };
            } else if armadura && matches!(p, "completa" | "completo" | "pesada" | "full" | "heavy" | "placas") {
                completa = true;
            } else if let (true, Some(k)) = (sem, match p { "cauda" | "tail" => Some("cauda"), "chifre" | "chifres" | "horns" => Some("chifres"), "garra" | "garras" | "claws" => Some("garras"), "casco" | "cascos" => Some("cascos"), "crista" => Some("crista"), "antena" => Some("antena"), _ => None }) {
                d.sem.push(k.into());
            } else if matches!(p, "cauda" | "tail") {
                dito.push(["cauda".into(), String::new(), String::new()]);
                foco = Foco::Roupa(dito.len() - 1);
            } else if de_magia(&d.arma) && matches!(p, "cristal" | "orbe" | "gema" | "joia" | "pedra" | "crystal" | "orb" | "gem") {
                foco = Foco::Magia;
            } else if let Some(x) = tema(p).filter(|_| !matches!(p, "chama" | "chamas" | "flame") || da_arma) {
                match foco {
                    Foco::Magia => { d.cores.insert("magia".into(), x.magia.into()); }
                    Foco::Escudo => { d.cores.insert(if matches!(d.escudo.as_str(), "chama" | "frasco") { "magia" } else { "escudo" }.into(), x.roupa.into()); }
                    Foco::Roupa(k) | Foco::Borda(k) if depois_de || foco == Foco::Roupa(k) => {
                        if dito[k][1].is_empty() { dito[k][1] = x.roupa.into(); }
                        if dito[k][2].is_empty() { dito[k][2] = x.detalhe.into(); }
                    }
                    Foco::Olhos => d.cabeca.olhos.cor = x.magia.into(),
                    _ => (assunto, dito_do_assunto) = (Some(x), p.to_string()),
                }
            } else if let Some(k) = achar(p, &pecas) {
                armadura |= !sem && k == "couraca" && matches!(p, "armadura" | "armor" | "armour" | "armaduras" | "plate_armor" | "armadura_placa" | "armadura_placas" | "armadura_completa" | "armadura_metal");
                completa |= p == "armadura_completa" || p.starts_with("armadura_placa") || p == "plate_armor";
                if sem {
                    tirar.push(k);
                    foco = Foco::Outro;
                } else {
                    dito.push([k.into(), String::new(), String::new()]);
                    foco = Foco::Roupa(dito.len() - 1);
                    coisa_em = i + n - 1;
                }
            } else if let Some(k) = achar(p, &escudos).filter(|k| *k != "archote" || !d.arma.is_empty()) {
                d.escudo = if sem { "nenhum" } else { k }.into();
                foco = Foco::Escudo;
                coisa_em = i + n - 1;
            } else if let Some(k) = achar(p, &armas) {
                let tocha_na_esquerda = |outra: &str| !DUAS_MAOS.contains(&outra);
                foco = Foco::Arma;
                if sem {
                    d.arma = "nenhuma".into();
                } else if k == "tocha" && !d.arma.is_empty() && d.escudo.is_empty() && tocha_na_esquerda(&d.arma) {
                    d.escudo = "archote".into();
                    foco = Foco::Outro;
                } else if d.arma == "tocha" && d.escudo.is_empty() && tocha_na_esquerda(k) {
                    (d.arma, d.escudo) = (k.into(), "archote".into());
                    arma_dita = Some(ItemDito::chamado(k, p));
                } else if d.arma.is_empty() || d.arma == k {
                    d.arma = k.into();
                    let x = arma_dita.get_or_insert_with(|| ItemDito::chamado(k, p));
                    sobrou.extend(da_frente.drain(..).filter(|w| !x.recebe(&w.0)).map(|w| w.1));
                    // "Machado grande e velho": o nome já vem com um adjetivo.
                    adjetivo_em = if n > 1 { i + n - 1 } else { usize::MAX };
                } else {
                    // Só cabe uma na mão: fica a primeira, e a outra é dita.
                    ok = false;
                    foco = Foco::Outro;
                }
                coisa_em = i + n - 1;
            } else if matches!(p, "roupa" | "roupas" | "traje" | "trajes" | "uniforme" | "fantasia" | "clothes" | "outfit" | "clothing" | "costume") {
                foco = Foco::Pessoa;
                fantasia = i + 1;
            } else if matches!(p, "raca" | "povo" | "especie" | "tribo" | "cla" | "race" | "tribe" | "clan") {
                alguem |= !matches!(p, "raca" | "especie");
                foco = Foco::Outro;
            } else {
                ok = um(p, MUDAS) || um(p, "borda bordas barra detalhe detalhes forro") || (um(p, "rosto cara corpo head face") && pal.get(i + 1).is_some_and(|x| x.2));
            }
            if ok {
                sem = false;
                perdida = false;
                i += n;
                continue 'fora;
            }
        }
        sobrou.push(pal[i].1.clone());
        sem = false;
        perdida = true;
        i += 1;
    }
    if let Some(x) = arma_dita.filter(|x| d.arma == x.nome) {
        let x = x.na_mao(false);
        d.cores.extend(x.cores.into_iter().map(|(p, c)| (p.to_string(), c)));
        d.arma = x.leva;
        if !x.rastro.is_empty() {
            d.rastro = x.rastro.into();
        }
    }
    if let Some((k, cor)) = peluda {
        if dito[k][1].is_empty() {
            dito[k][1] = cor;
        }
        let cor = dito[k][1].clone();
        match dito.iter_mut().find(|x| x[0] == "gola_pele") {
            Some(g) => g[1] = cor,
            None => dito.push(["gola_pele".into(), cor, String::new()]),
        }
    }
    let so_velho = velho && !oficios.iter().any(|o| !matches!(o.as_str(), "anciao" | "idoso" | "ancia" | "idosa" | "elder")) && dito.is_empty();
    if so_velho && corpos.iter().all(|r| !r.da_pele) {
        oficios = vec!["anciao".into()];
    }
    oficios.retain(|o| oficio_conta(o, velho, so_velho));
    // "Dragão vermelho" é o bicho, não alguém com o tema de dragão.
    // Asa, chifre e cauda o bicho também tem: só roupa e arma são de gente.
    let natural = |p: &str| p.starts_with("asas") || p.starts_with("chifres") || p.starts_with("cauda") || matches!(p, "crista" | "escamas" | "garras" | "cascos" | "antena");
    let gente = !oficios.is_empty() || alguem || !d.arma.is_empty() || dito.iter().any(|x| !natural(&x[0]));
    let nada = corpos.is_empty() && !gente && !mulher;
    let ninguem = nada && assunto.is_none() && [&d.cabelo, &d.barba, &d.porte].iter().all(|x| x.is_empty());
    if nada && recusa.is_none() {
        // Nome de duas palavras ("flying eye") só se acha na frase inteira.
        let inteira = || Some((escrita.to_string(), crate::ler_frase_de_bicho(escrita).pedido.especie)).filter(|x| crate::nomes_das_especies().contains(&x.1.as_str()));
        if let Some((p, e)) = em_pe.iter().map(|x| &x.0).chain(&sobrou).chain([&dito_do_assunto]).find_map(|p| crate::bicho::especie_de(p).map(|e| (p.clone(), e.to_string()))).or_else(inteira) {
            recusa = Some(if EM_PE.iter().any(|x| um(&limpar(&p), x.0)) { de_quatro_ou_em_pe(&p, Some(&e), escrita) } else { format!("'{p}' é criatura, não personagem com corpo de gente: use bicho \"{e}\", com as mesmas palavras de cor e tamanho") });
        }
    }
    // "Gato preto", e mais nada: a frase não diz que ele trabalha, se veste ou anda em pé.
    let gente = gente || [&d.escudo, &d.cabelo, &d.barba].iter().any(|x| !x.is_empty());
    if let (Some((p, e)), None, false, 1) = (&so_bicho, &recusa, gente, corpos.len()) {
        recusa = Some(de_quatro_ou_em_pe(p, *e, escrita));
    }
    // Bicho em pé: a raça dele, a mais parecida ou nenhuma.
    let mut parecido = None;
    if let (Some((p, l)), None) = (&em_pe, &recusa) {
        mulher |= um(&limpar(p), EM_PE_DELA);
        let com_focinho = || racas::RACAS.iter().filter(|r| r.cara.focinho.is_some()).map(|r| r.nome).collect::<Vec<_>>().join(", ");
        match l {
            None if nada => {}
            None if SERES.iter().any(|x| um(&limpar(p), x.0)) => recusa = SERES.iter().find(|x| um(&limpar(p), x.0)).map(|x| format!("não há corpo de '{p}'. O que chega mais perto: \"{}\". Ou traga um modelo 3D", x.1)),
            None => recusa = Some(format!("não há corpo de gente com cabeça de '{p}'. Os bichos em pé que há: {}. Troque por um deles, peça a criatura de quatro patas em bicho, ou traga um modelo 3D", com_focinho())),
            Some(_) if nada => recusa = Some(de_quatro_ou_em_pe(p, None, escrita)),
            Some((_, raca, cor, falta)) => {
                corpos.extend(racas::raca(raca));
                if !cor.is_empty() {
                    d.cores.entry("pele".into()).or_insert(cor.to_string());
                }
                parecido = Some(format!("'{p}' em pé saiu com o corpo da raça {raca}, {falta}")).filter(|_| !falta.is_empty());
            }
        }
    }
    // Quem é: um ofício pode trazer o corpo (o lich é um esqueleto).
    // "Assassino elfo negro", "anjo guerreiro": a roupa é a de quem trabalha; o corpo e as asas, os de quem nasceu assim.
    let l: Vec<&'static Oficio> = oficios.iter().filter_map(|p| achar_oficio(p, mulher)).collect();
    let nasce = |o: &Oficio| !o.raca.is_empty() || um("anjo", o.m);
    let oficio = l.iter().rev().find(|o| !nasce(o)).or(l.last()).copied();
    let natureza = l.iter().rev().find(|o| nasce(o)).copied().filter(|n| oficio.is_some_and(|o| o.m != n.m));
    if let (Some(o), true) = (natureza.or(oficio), corpos.is_empty()) {
        corpos.extend(racas::raca(o.raca).filter(|_| !o.raca.is_empty()));
        mulher |= o.raca == "humana";
    }
    let r = misturar(&mut d, &corpos, &mut tamanho);
    d.raca = match (r.nome, mulher) { ("humano", true) => "humana", ("elfo", true) => "elfa", (n, _) => n }.into();
    if mulher && !matches!(d.raca.as_str(), "humana" | "elfa") {
        d.genero = "feminino".into();
    }
    // "Mago de gelo", "guerreiro das trevas": o tema pinta o que a frase não pintou.
    if let Some(x) = assunto {
        let mut por = |papel: &str, c: &str| if !c.is_empty() { d.cores.entry(papel.into()).or_insert(c.into()); };
        por("magia", x.magia);
        por("detalhe", x.detalhe);
        if r.da_pele && oficio.is_none() {
            por("pele", x.roupa);
        } else {
            por("principal", x.roupa);
        }
        if !x.metal.is_empty() {
            por("metal", x.metal);
            por("arma", "aco");
        }
        if d.rastro.is_empty() {
            d.rastro = x.rastro.into();
        }
    }
    // "Cavaleiro negro": quem veste placas tem a cor nelas, e a capa contrasta.
    let mut capa = "";
    if let (Some(o), Some(c), None) = (oficio, d.cores.get("principal").cloned(), assunto) {
        if o.roupa.starts_with("couraca") && !armadura {
            armadura = true;
            capa = match c.as_str() { "preto" | "cinza_escuro" => "vinho", "ouro" | "dourado" | "bronze" | "cobre" => "vermelho", "branco" | "prata" | "cinza" | "aco" | "ferro" => "-", "vermelho" => "vinho", "azul" => "azul_escuro", "verde" => "verde_escuro", _ => "" };
            dito.push(["couraca".into(), c, String::new()]);
        }
    }
    let escudo_dito = !d.escudo.is_empty();
    // Capacete de quem trabalha é o de obra, não o de guerra.
    if oficio.is_some_and(|o| um("engenheiro", o.m) || um("minerador", o.m)) && pal.iter().any(|x| x.0 == "capacete" || x.0 == "helmet") {
        for x in dito.iter_mut().filter(|x| x[0] == "elmo") {
            x[0] = "capacete_campanha".into();
            if x[1].is_empty() {
                x[1] = "amarelo".into();
            }
        }
    }
    let mut penteado = d.cabelo.clone();
    let quer = |s: &mut String, x: &str| if s.is_empty() && !x.is_empty() { *s = x.into() };
    let mut base: Vec<[String; 3]>;
    if let Some(o) = oficio {
        let mudou_arma = !d.arma.is_empty();
        quer(&mut d.arma, o.arma);
        if !mudou_arma {
            quer(&mut d.escudo, o.escudo);
        }
        // Penteado e barba do ofício são de gente: orc fica com o moicano, anão com o dele.
        if !r.da_pele && r.materia == Materia::Carne && !matches!(r.nome, "anao" | "gnomo") {
            quer(&mut d.cabelo, o.corpo[0]);
            if !mulher && !matches!(r.nome, "elfo" | "crianca") {
                quer(&mut d.barba, o.corpo[1]);
            }
        }
        if r.porte.is_empty() && r.nome != "crianca" {
            quer(&mut d.porte, o.corpo[2]);
        }
        if let Some(f) = o.jeito.filter(|_| r.materia == Materia::Carne || !o.raca.is_empty()) {
            // Palhaço orc tem pele de orc.
            let pele = r.da_pele && r.materia == Materia::Carne && !d.cores.contains_key("pele");
            f(&mut d);
            if pele {
                d.cores.remove("pele");
            }
        }
        base = o.roupa.split(',').map(|r| { let (a, b, c) = Item::ler(r).partes(); [a, b, c] }).collect();
        if let Some(n) = natureza {
            quer(&mut d.cabelo, n.corpo[0]);
            if let Some(f) = n.jeito {
                f(&mut d);
            }
            base.extend(n.roupa.split(',').filter(|p| p.starts_with("asas") || *p == "aureola").map(|p| [p.into(), String::new(), String::new()]));
        }
        // Rei guerreiro, princesa ladina: a coroa vem do outro ofício.
        if let Some(x) = oficios.iter().rev().skip(1).filter_map(|p| achar_oficio(p, mulher)).find_map(|o| o.roupa.split(',').find(|r| matches!(*r, "coroa" | "tiara"))) {
            base.retain(|b| lugar(&b[0]) != "cabeca");
            base.push([x.into(), String::new(), String::new()]);
        }
    } else {
        if d.arma.is_empty() && !r.arma[0].is_empty() {
            d.arma = r.arma[0].into();
            quer(&mut d.escudo, r.arma[1]);
        }
        base = crate::criar::roupa_da_raca(&d.raca, mulher).iter().map(|r| { let (a, b, c) = Item::ler(r).partes(); [a, b, c] }).collect();
        if completa || (armadura && r.materia == Materia::Carne && dito.iter().filter(|x| placa(&x[0])).count() == 1) {
            completa = true;
        }
    }
    if velho {
        d.cores.entry("cabelo".into()).or_insert(if mulher { "cinza" } else { "#c9ccd4" }.into());
        if d.barba.is_empty() && !mulher && !r.da_pele && r.materia == Materia::Carne && oficio.is_some_and(|o| o.roupa.starts_with("robe")) {
            d.barba = "longa".into();
        }
    }
    if penteado == "careca" {
        penteado.clear();
    }
    // "Armadura" é a do ofício: de escamas no samurai, de couro no ladino.
    for x in dito.iter_mut() {
        if armadura && x[0] == "couraca" {
            if let Some(b) = base.iter().find(|b| matches!(b[0].as_str(), "escamas" | "armadura_couro" | "cota")).filter(|_| !completa) {
                x[0] = b[0].clone();
            }
        }
    }
    let mut cor_da_armadura = dito.iter().find(|x| armadura && matches!(x[0].as_str(), "couraca" | "escamas" | "armadura_couro" | "cota")).cloned();
    // "Cavaleiro negro" e "cavaleiro dourado" falam da armadura de placas do ofício.
    if let (Some(c), true) = (d.cores.get("principal"), base.iter().any(|b| b[0] == "couraca" && b[1].is_empty())) {
        if cor_da_armadura.as_ref().is_none_or(|x| x[1].is_empty()) && !dito.iter().any(|x| lugar(&x[0]) == "tronco" && x[0] != "couraca") {
            cor_da_armadura = Some(["couraca".into(), c.clone(), cor_da_armadura.map_or(String::new(), |x| x[2].clone())]);
        }
    }
    if completa {
        for n in ["ombreiras", "manoplas", "grevas", "botas_metal"] {
            if !base.iter().chain(&dito).any(|b| b[0] == n) {
                base.retain(|b| lugar(&b[0]) != lugar(n));
                base.push([n.into(), String::new(), String::new()]);
            }
        }
    }
    // Quem descreve o penteado quer vê-lo; quem diz a roupa do tronco também, sem tabardo nem avental por cima.
    base.retain(|b| !esconde(&b[0], &penteado));
    // "Mago verde": a cor de cima é a da frase. Metal, coroa e couro ficam como são.
    let pintada = d.cores.contains_key("principal");
    for b in base.iter_mut() {
        let l = lugar(&b[0]);
        if pintada && matches!(l, "tronco" | "sobre" | "capa" | "cabeca" | "pescoco") && b[1] != "couro" && !placa(&b[0]) && !matches!(b[0].as_str(), "coroa" | "tiara" | "gola_pele" | "cachecol" | "capacete_visor" | "capacete_campanha") {
            b[1] = match (l, capa) { ("capa" | "sobre", "-") => b[1].clone(), ("capa" | "sobre", c) if !c.is_empty() => c.into(), _ => String::new() };
            // Sem cor própria o couro sairia cor de couro, e a frase disse outra.
            if b[0] == "armadura_couro" {
                b[1] = d.cores["principal"].clone();
            }
            if assunto.is_some() {
                b[2] = String::new();
            }
        }
        if let Some(x) = cor_da_armadura.as_ref().filter(|x| !x[1].is_empty()) {
            if placa(&b[0]) && x[0] != "armadura_couro" {
                b[1] = x[1].clone();
                if !x[2].is_empty() { b[2] = x[2].clone(); }
            }
        }
    }
    // "Armadura dourada, elmo fechado": o elmo dito sem cor é da mesma armadura.
    if let Some(cor) = cor_da_armadura.as_ref().filter(|x| !x[1].is_empty() && x[0] != "armadura_couro").map(|x| x[1].clone()) {
        dito.iter_mut().filter(|x| x[1].is_empty() && placa(&x[0])).for_each(|x| x[1] = cor.clone());
    }
    let da_frase = |x: &[String; 3]| !x[1].is_empty() || (pintada && matches!(lugar(&x[0]), "tronco" | "sobre" | "capa" | "cabeca" | "pescoco") && !placa(&x[0]));
    let mut cores_ditas: Vec<String> = dito.iter().filter(|x| da_frase(x)).map(|x| x[0].clone()).collect();
    if cor_da_armadura.as_ref().is_some_and(|x| !x[1].is_empty()) {
        cores_ditas.extend(base.iter().filter(|b| placa(&b[0])).map(|b| b[0].clone()));
    }
    if pintada {
        cores_ditas.extend(base.iter().filter(|b| b[1].is_empty() && da_frase(b)).map(|b| b[0].clone()));
    }
    for x in dito.iter_mut() {
        // Peça repetida sem cor fica com a do ofício.
        if let Some(b) = base.iter().find(|b| b[0] == x[0] && x[1].is_empty()) {
            (x[1], x[2]) = (b[1].clone(), if x[2].is_empty() { b[2].clone() } else { x[2].clone() });
        }
        if x[0] == "cauda" {
            x[0] = match r.nome { "demonio" => "cauda_demonio", n => r.partes.iter().find(|p| p.starts_with("cauda")).map_or(if n == "felino" { "cauda_gato" } else { "cauda_demonio" }, |p| p.split(':').next().unwrap_or(p)) }.into();
        }
    }
    // Vestido rosa: o chapéu que combinava com o robe do ofício combina com ele.
    if let (Some(x), Some(era)) = (dito.iter().find(|x| lugar(&x[0]) == "tronco" && !x[1].is_empty() && !placa(&x[0])), base.iter().find(|b| lugar(&b[0]) == "tronco" && !b[1].is_empty()).map(|b| b[1].clone())) {
        for b in base.iter_mut().filter(|b| b[1] == era && matches!(lugar(&b[0]), "cabeca" | "pescoco")) {
            b[1] = x[1].clone();
        }
    }
    let tronco = dito.iter().any(|x| lugar(&x[0]) == "tronco") && capa.is_empty();
    let comprida = dito.iter().any(|x| matches!(x[0].as_str(), "robe" | "vestido"));
    let mesmo = |a: &str, b: &str| a == b || (!lugar(a).is_empty() && lugar(a) == lugar(b));
    base.retain(|b| !dito.iter().any(|x| mesmo(&x[0], &b[0])) && !(tronco && lugar(&b[0]) == "sobre") && !(comprida && lugar(&b[0]) == "perna") && !tirar.iter().any(|t| mesmo(t, &b[0])));
    // Saia ou calça dita aparece: sai o vestido ou o robe da raça e do ofício.
    if dito.iter().any(|x| lugar(&x[0]) == "perna") {
        base.iter_mut().filter(|b| matches!(b[0].as_str(), "vestido" | "robe")).for_each(|b| b[0] = "camisa".into());
    }
    let pecas_ditas = dito.iter().map(|x| x[0].clone()).collect();
    base.extend(dito);
    // Trocou o vestido por uma camiseta ou por uma armadura: faltam as pernas.
    if r.materia == Materia::Carne && !base.iter().any(|b| lugar(&b[0]) == "perna" || matches!(b[0].as_str(), "robe" | "vestido")) && !tirar.contains(&"calca") {
        base.insert(0, ["calca".into(), String::new(), String::new()]);
    }
    if d.barba == "?" {
        d.barba = if matches!(d.raca.as_str(), "anao" | "gnomo") { "longa" } else { "cheia" }.into();
    }
    if tamanho != 1.0 && d.altura == 0.0 {
        d.altura = (crate::criar::altura_da_raca(&d.raca) * tamanho).round();
    }
    d.roupa = base
        .into_iter()
        .map(|[peca, cor, detalhe]| if cor.is_empty() && detalhe.is_empty() { Item::Nome(peca) } else { Item::Peca { peca, cor, detalhe } })
        .collect();
    Frase { pedido: d, sobrou, recusa, cores_ditas, escudo_dito, pecas_ditas, varios, ninguem, parecido }
}

/// "Mago ancião" é um mago velho; sozinho, o ancião é o próprio ofício.
fn oficio_conta(o: &str, velho: bool, so_velho: bool) -> bool {
    so_velho || !velho || !matches!(o, "anciao" | "idoso" | "ancia" | "idosa" | "elder")
}

/// Um corpo só a partir de dois nomes: "anão zumbi" tem corpo de anão e pele de morto; "menina elfa", corpo de
/// criança e orelhas de elfo; "goblin esqueleto", ossos do tamanho de um goblin.
fn misturar(d: &mut Pedido, l: &[&'static Raca], tamanho: &mut f32) -> &'static Raca {
    let gente = racas::raca("humano").expect("a tabela tem gente");
    let outros: Vec<&'static Raca> = l.iter().copied().filter(|r| !matches!(r.nome, "humano" | "humana")).collect();
    let (Some(a), Some(b)) = (outros.first().copied(), outros.get(1).copied()) else { return outros.first().copied().unwrap_or(gente) };
    let papel = |r: &Raca| match r.nome { _ if r.materia != Materia::Carne => 0, "crianca" => 1, _ if r.cara.focinho.is_some() => 2, "morto" | "vampiro" | "demonio" => 4, _ => 3 };
    let (corpo, jeito) = if papel(b) < papel(a) { (b, a) } else { (a, b) };
    match (papel(corpo), papel(jeito)) {
        (0, _) => *tamanho *= jeito.altura / corpo.altura,
        (1, 2) => {
            *tamanho *= 0.68;
            return jeito;
        }
        (_, p) => {
            let mut por = |papel: &str, c: &str| { d.cores.entry(papel.into()).or_insert(c.into()); };
            if jeito.da_pele && p != 2 {
                por("pele", jeito.pele);
                if p != 4 || jeito.nome == "morto" {
                    por("cabelo", jeito.cabelo);
                }
            } else if jeito.nome == "vampiro" {
                por("pele", jeito.pele);
            }
            if p == 4 && d.cabeca.olhos.cor.is_empty() {
                d.cabeca.olhos.cor = jeito.cara.olho.into();
            }
            if d.cabeca.boca.is_empty() && matches!(jeito.cara.boca, "presas" | "caninos") {
                d.cabeca.boca = jeito.cara.boca.into();
            }
            if d.cabeca.orelhas.is_empty() && p == 3 {
                d.cabeca.orelhas = jeito.cara.orelhas.into();
            }
        }
    }
    corpo
}

#[cfg(test)]
mod testes {
    use super::*;

    fn roupa(d: &Pedido) -> String {
        d.roupa.iter().map(|i| { let (a, b, c) = i.partes(); [a, b, c].join(":").trim_end_matches(':').to_string() }).collect::<Vec<_>>().join(",")
    }

    #[test]
    fn plural_e_quantia_dao_um_so() {
        // Todo ofício e toda raça valem no plural, com a quantia na frente.
        let plural = |n: &str| {
            let mut l: Vec<String> = n.split('_').map(String::from).collect();
            let p = &mut l[0];
            *p = match p.as_str() {
                x if x.ends_with("ao") => format!("{}oes", &x[..x.len() - 2]),
                x if x.ends_with('m') => format!("{}ns", &x[..x.len() - 1]),
                x if x.ends_with(['r', 'z']) => format!("{x}es"),
                x => format!("{x}s"),
            };
            l.join("_")
        };
        for n in OFICIOS.iter().map(|o| if o.m.is_empty() { o.f } else { o.m }).map(|l| l.split(' ').next().unwrap()).chain(racas::RACAS.iter().map(|r| r.nome)).filter(|n| !n.contains('_')) {
            let (um, l) = (ler_frase(n), ler_frase(&format!("três {}", plural(n))));
            assert!(l.varios && !um.varios && l.sobrou.is_empty(), "{n}: {:?}", l.sobrou);
            assert_eq!(serde_json::to_value(&um.pedido).ok(), serde_json::to_value(&l.pedido).ok(), "{n}");
        }
        let v = |t: &str| { let f = ler_frase(t); (f.pedido.raca, f.pedido.arma, f.varios, f.sobrou.len()) };
        assert_eq!(v("um grupo de goblins"), ("goblin".into(), "".into(), true, 0));
        assert_eq!(v("2 guardas da cidade"), ("humano".into(), "lanca".into(), true, 0));
        assert_eq!(v("ladino com duas adagas"), ("humano".into(), "adagas".into(), false, 0));
        // Quem ninguém conhece não vira um aldeão qualquer.
        assert!(ler_frase("barqueiro vermelho").ninguem && !ler_frase("barqueiro de colete marrom").ninguem && !ler_frase("orc").ninguem);
    }

    #[test]
    fn a_frase_do_teste_as_cegas_vira_o_pedido() {
        let f = ler_frase("anão guerreiro barba ruiva, cota de malha, capa verde, machado");
        let d = &f.pedido;
        assert_eq!((d.raca.as_str(), d.barba.as_str(), d.arma.as_str(), d.escudo.as_str()), ("anao", "longa", "machado", ""));
        assert_eq!(d.cores.get("barba").map(String::as_str), Some("ruivo"));
        let r = roupa(d);
        assert!(r.contains("cota") && r.contains("capa:verde") && !r.contains("tabardo") && r.contains("botas"), "{r}");
        assert!(f.sobrou.is_empty(), "{:?}", f.sobrou);
        crate::criar(d).unwrap();
    }

    #[test]
    fn tamanho_dito_conta_a_partir_da_raca() {
        for (f, h) in [("orc", 0.0), ("orc gigante com machado", 182.0), ("anã baixinha", 72.0), ("guarda alto", 127.0)] {
            assert_eq!(ler_frase(f).pedido.altura, h, "{f}");
        }
    }

    #[test]
    fn cada_palavra_vai_para_o_seu_lugar() {
        let f = ler_frase("maga elfa de cabelo branco longo e olhos verdes, robe roxo com borda dourada, sem chapéu");
        let d = &f.pedido;
        assert_eq!((d.raca.as_str(), d.cabelo.as_str(), d.arma.as_str()), ("elfa", "longo", "cajado"));
        assert_eq!(d.cores["cabelo"], "branco");
        assert_eq!(d.cabeca.olhos.cor, hex(cor("verde").unwrap()));
        let r = roupa(d);
        assert!(r.contains("robe:roxo:dourado") && !r.contains("chapeu"), "{r}");
        assert!(f.sobrou.is_empty(), "{:?}", f.sobrou);
        let f = ler_frase("goblin azul magro com adaga e tapa-olho");
        assert_eq!((f.pedido.cores["pele"].as_str(), f.pedido.porte.as_str(), f.pedido.arma.as_str()), ("azul", "magro", "adaga"));
        assert!(roupa(&f.pedido).contains("tapa_olho") && roupa(&f.pedido).contains("calcao"));
        let f = ler_frase("cavaleiro de armadura negra e capa vermelha com espada e escudo redondo");
        assert!(["couraca:preto", "ombreiras:preto", "grevas:preto", "capa:vermelho"].iter().all(|p| roupa(&f.pedido).contains(p)), "{}", roupa(&f.pedido));
        assert_eq!(f.pedido.cores.get("arma"), None, "a espada continua de aço");
        assert_eq!((f.pedido.arma.as_str(), f.pedido.escudo.as_str()), ("espada", "redondo"));
        let f = ler_frase("mulher ruiva de vestido azul, desarmada");
        assert_eq!((f.pedido.raca.as_str(), f.pedido.cores["cabelo"].as_str(), f.pedido.arma.as_str()), ("humana", "ruivo", "nenhuma"));
        let f = ler_frase("red dwarf with axe and chainmail");
        assert_eq!((f.pedido.raca.as_str(), f.pedido.arma.as_str()), ("anao", "machado"));
        // O penteado dito aparece, a armadura é a do ofício e a máscara herda a cor dele.
        let f = ler_frase("samurai de coque com katana e armadura vermelha");
        assert!(roupa(&f.pedido).contains("escamas:vermelho") && !roupa(&f.pedido).contains("kabuto"), "{}", roupa(&f.pedido));
        assert!(roupa(&ler_frase("samurai").pedido).contains("kabuto"));
        assert!(!roupa(&ler_frase("arqueira de rabo de cavalo ruivo").pedido).contains("capuz"));
        // O que vem depois de "caçadora de" é a roupa dela, a não ser que seja a caça.
        let f = ler_frase("caçadora elfa de armadura de couro e capuz verde").pedido;
        assert!(roupa(&f).contains("capuz:verde") && !roupa(&f).contains("chapeu") && !f.cores.contains_key("principal"), "{}", roupa(&f));
        for x in ["caçador de dragões", "caçador de orcs", "caçador de lobos"] {
            let f = ler_frase(x);
            assert!(f.sobrou.is_empty() && f.pedido.raca == "humano", "{x}: {:?} {}", f.sobrou, f.pedido.raca);
        }
        // Pele de bicho é da roupa; pele de gente continua sendo de gente.
        let f = ler_frase("bárbaro com capa de pele marrom").pedido;
        assert!(roupa(&f).contains("capa:marrom") && roupa(&f).contains("gola_pele:marrom") && !f.cores.contains_key("pele"), "{}", roupa(&f));
        assert!(roupa(&ler_frase("bárbaro com capa de pele").pedido).contains("capa:marrom"));
        assert!(roupa(&ler_frase("homem de botas de pele cinza").pedido).contains("botas:cinza"));
        assert_eq!(ler_frase("mago de robe azul de pele negra").pedido.cores["pele"], "negra");
        assert!(roupa(&ler_frase("ninja de máscara com katana").pedido).contains("mascara:preto"));
        let f = ler_frase("orc com ombreiras");
        assert!(roupa(&f.pedido).contains("armadura_couro") && !roupa(&f.pedido).contains("tunica"), "{}", roupa(&f.pedido));
        assert_eq!(ler_frase("rei de barba branca com cetro").pedido.arma, "cetro");
        assert!(roupa(&ler_frase("bardo de chapéu com pena").pedido).contains("pena"));
        // O que não existe é dito, não engolido.
        assert_eq!(ler_frase("cavaleiro com cicatriz e jetpack").sobrou, ["cicatriz", "jetpack"]);
        assert_eq!(ler_frase("guerreiro com espada e machado").sobrou, ["machado"]);
    }

    /// Raça, gênero, tema e a cor de cada coisa que se segura.
    #[test]
    fn a_cor_e_o_tema_vao_para_o_que_a_frase_diz() {
        let p = |t: &str| { let f = ler_frase(t); assert!(f.sobrou.is_empty() && f.recusa.is_none(), "{t}: {:?} {:?}", f.sobrou, f.recusa); f.pedido };
        let c = |d: &Pedido, k: &str| d.cores.get(k).cloned().unwrap_or_default();
        let d = p("menino com espada de madeira");
        assert_eq!((d.raca.as_str(), d.arma.as_str(), c(&d, "arma").as_str()), ("crianca", "espada", "madeira"));
        let d = p("cavaleiro com escudo azul e espada dourada");
        assert_eq!((c(&d, "escudo").as_str(), c(&d, "arma").as_str(), c(&d, "principal").as_str()), ("azul", "dourado", ""));
        let d = p("cavaleiro negro");
        assert!(roupa(&d).contains("couraca:preto") && roupa(&d).contains("grevas:preto") && !roupa(&d).contains("capa:preto"), "{}", roupa(&d));
        let d = p("mago de gelo");
        assert_eq!((c(&d, "magia").as_str(), c(&d, "principal").as_str(), d.arma.as_str()), ("#a8ecff", "#6fb4de", "cajado"));
        assert!(roupa(&d).starts_with("robe,"), "{}", roupa(&d));
        assert_eq!(p("guerreiro com espada de fogo").rastro, "fogo");
        assert_eq!(c(&p("mago com cajado de cristal vermelho"), "magia"), "vermelho");
        let d = p("mulher negra de vestido amarelo");
        assert_eq!((d.raca.as_str(), c(&d, "pele").as_str()), ("humana", "negra"));
        // O adjetivo diz que é mulher quando o ofício não diz.
        let d = p("pirata negra com gancho e sabre");
        assert_eq!((d.raca.as_str(), c(&d, "pele").as_str(), d.escudo.as_str(), d.barba.as_str()), ("humana", "negra", "gancho", ""));
        assert_eq!((p("ninja vermelha").raca.as_str(), p("uma loira de vestido azul").raca.as_str()), ("humana", "humana"));
        for homem in ["cavaleiro negro", "mago de capa vermelha", "guarda de armadura negra", "pirata de barba ruiva", "figura encapuzada", "ninja de roupa preta"] {
            assert_eq!(p(homem).raca, "humano", "{homem}");
        }
        let d = p("anã guerreira");
        assert_eq!((d.raca.as_str(), d.genero.as_str(), d.barba.as_str()), ("anao", "feminino", ""));
        assert_eq!(p("golem de lava").cores["pele"], "#b8342c");
        assert_eq!((p("esqueleto arqueiro").raca, p("esqueleto arqueiro").arma), ("esqueleto".into(), "arco".into()));
        assert_eq!((p("minotauro").arma.as_str(), p("minotauro desarmado").arma.as_str()), ("machado_grande", "nenhuma"));
        assert_eq!((p("lich").raca.as_str(), p("valquíria").raca.as_str(), p("vampira").genero.as_str()), ("esqueleto", "humana", "feminino"));
        assert_eq!((p("anão zumbi").raca.as_str(), p("menina elfa").raca.as_str(), p("menina elfa").cabeca.orelhas.as_str()), ("anao", "crianca", "elfo"));
        assert_eq!((p("caçador de vampiros").raca.as_str(), p("caçadora de orcs").raca.as_str(), p("rei dos orcs").raca.as_str()), ("humano", "humana", "orc"));
        assert!(roupa(&p("guarda do rei")).contains("elmo") && !roupa(&p("guarda do rei")).contains("coroa"));
        assert_eq!((p("aventureiro com tocha e espada").arma.as_str(), p("aventureiro com tocha e espada").escudo.as_str()), ("espada", "archote"));
        let d = p("anjo guerreiro");
        assert!(roupa(&d).contains("cota") && roupa(&d).contains("asas_pena") && roupa(&d).contains("aureola"), "{}", roupa(&d));
        assert_eq!(p("guarda de 48 px").altura, 48.0);
        assert_eq!(p("lobisomem sem cauda").sem, ["cauda"]);
        assert!(roupa(&p("robe roxo com borda dourada")).contains("robe:roxo:dourado"));
        assert!(roupa(&p("mago com capa de borda dourada")).contains("capa::dourado"));
    }

    #[test]
    fn frase_em_ingles_tambem_serve() {
        for (t, raca, arma, tem) in [
            ("knight in black armor", "humano", "espada", "couraca:preto"),
            ("dark elf assassin", "elfo", "adagas", "capuz"),
            ("old wizard with long white beard and purple robe", "humano", "cajado", "robe:roxo"),
            ("female warrior with red hair and greatsword", "humana", "montante", "cota"),
            ("fire mage", "humano", "cajado", "robe"),
            ("green goblin with wooden club", "goblin", "clava", "calcao"),
            ("skeleton archer with red cape", "esqueleto", "arco", "capa:vermelho"),
            ("dwarf king without beard", "anao", "cetro", "coroa"),
        ] {
            let f = ler_frase(t);
            assert!(f.sobrou.is_empty(), "{t}: {:?}", f.sobrou);
            assert_eq!((f.pedido.raca.as_str(), f.pedido.arma.as_str()), (raca, arma), "{t}");
            assert!(roupa(&f.pedido).contains(tem), "{t}: {}", roupa(&f.pedido));
            crate::criar(&f.pedido).unwrap_or_else(|e| panic!("{t}: {e}"));
        }
        assert_eq!(ler_frase("old wizard with long white beard").pedido.cores["barba"], "branco");
        let barba = |t: &str| { let d = ler_frase(t).pedido; (d.barba, d.cabeca.barba.comprimento) };
        assert_eq!(barba("anão de barba ruiva comprida"), ("longa".into(), Some(1.5)));
        assert_eq!(barba("anão de barba enorme"), ("longa".into(), Some(1.9)));
        assert_eq!(barba("anão de barba ruiva"), ("longa".into(), None));
    }

    /// Não há esse corpo, ou o pedido é de bicho: a recusa diz o que fazer.
    #[test]
    fn o_que_nao_ha_e_recusado_com_saida() {
        for (t, diz) in [("sereia de cabelo ruivo", "cauda de peixe"), ("centauro com arco", "bicho"), ("fantasma", "bicho"), ("lobo cinza", "bicho")] {
            let r = ler_frase(t).recusa.unwrap_or_default();
            assert!(r.contains(diz), "{t}: {r}");
        }
        assert!(ler_frase("caçador").recusa.is_none());
        assert!(ler_frase("cavaleiro do dragão").recusa.is_none() && ler_frase("homem de armadura de dragão").recusa.is_none());
    }

    /// O corpo é o do assunto da frase: bicho na roupa, na arma, no brasão ou ao lado não muda quem ele é.
    #[test]
    fn so_o_assunto_da_o_corpo() {
        let v = |t: &str| { let f = ler_frase(t); assert!(f.recusa.is_none(), "{t}: {:?}", f.recusa); (f.pedido.raca.clone(), f.sobrou.len(), roupa(&f.pedido)) };
        for (t, raca, fora) in [
            ("bárbaro com capa de urso", "humano", 0), ("viking com capa de lobo", "humano", 0), ("guerreiro com elmo de leão", "humano", 1), ("cavaleiro do leão", "humano", 1),
            ("menina com mochila de coelho", "crianca", 1), ("samurai com máscara de demônio", "humano", 1), ("guerreiro com machado anão", "humano", 1), ("guerreira com chifres de demônio", "humana", 0),
            ("bruxa e seu gato preto", "humana", 1), ("menino com um cachorro", "crianca", 1), ("um orc e um goblin", "orc", 1), ("domador de leões", "humano", 0), ("warrior with a wolf", "humano", 1),
            ("lobo guerreiro", "lobisomem", 0), ("leoa guerreira", "leao", 0), ("gato ninja", "gato", 0), ("dragão mago", "draconato", 0), ("rei dos ratos", "rato", 0), ("guerreiro do povo lagarto", "lagarto", 0),
            ("homem com cabeça de leão", "leao", 0), ("mulher com cabeça de coruja", "passaro", 0), ("garota com rabo de raposa", "humana", 0), ("cat ninja", "gato", 0), ("barbarian with bear cape", "humano", 0),
        ] {
            let (r, s, _) = v(t);
            assert_eq!((r.as_str(), s), (raca, fora), "{t}: {:?}", ler_frase(t).sobrou);
        }
        assert!(v("bárbaro com capa de urso").2.contains("gola_pele:#7d5438") && v("bárbaro com capa de urso preta").2.contains("capa:preto"));
        assert!(!v("homem vestido de preto").2.contains("vestido") && v("mulher de vestido azul").2.contains("vestido:azul"));
        // Trocar o vestido por outra peça não deixa ninguém sem calça.
        for t in ["menina de camiseta azul", "bruxa de camisa branca", "princesa de armadura"] {
            assert!(v(t).2.contains("calca"), "{t}: {}", v(t).2);
        }
        for (t, diz) in [("sapo mago", "cabeça de 'sapo'"), ("espantalho guerreiro", "camponês"), ("homem tubarão", "modelo 3D"), ("coruja azul", "túnica")] {
            let r = ler_frase(t).recusa.unwrap_or_default();
            assert!(r.contains(diz), "{t}: {r}");
        }
        assert!(ler_frase("panda monge").parecido.is_some() && ler_frase("lobo monge").parecido.is_none());
    }

    /// Nome de criatura, sozinho ou com cor, nunca sai como uma pessoa vestida daquela cor.
    #[test]
    fn criatura_pedida_como_gente_e_mandada_ao_lugar_certo() {
        for e in crate::nomes_das_especies() {
            // "Felino" é o nome da raça de gente com orelhas de gato.
            for n in crate::outros_nomes(e).into_iter().chain([e]).filter(|n| *n != "felino") {
                let n = n.replace('_', " ");
                for t in [n.clone(), format!("{n} vermelho")] {
                    let f = ler_frase(&t);
                    assert!(f.recusa.is_some(), "{t}: saiu {} de {}", f.pedido.raca, roupa(&f.pedido));
                }
            }
        }
        // O bicho que também é raça tem dois caminhos, e o texto manda aos dois.
        for t in ["gato preto", "bear", "leoa", "urso furioso", "rata", "lobo cinza", "ave azul", "coelho branco de olhos vermelhos"] {
            let r = ler_frase(t).recusa.unwrap_or_default();
            assert!(r.contains(&format!("criar \"{t} de túnica azul\"")) && ler_frase(&format!("{t} de túnica azul")).recusa.is_none(), "{t}: {r}");
            assert!(t.starts_with("coelho") || (r.contains(&format!("bicho \"{t}\"")) && !crate::ler_frase_de_bicho(t).pedido.especie.is_empty()), "{t}: {r}");
        }
        for (t, raca) in [("urso em pé", "urso"), ("gato de pé", "gato"), ("raposa humanoide", "raposa"), ("povo rato", "rato"), ("homem gato", "felino"), ("mulher raposa", "raposa"), ("leoa de armadura", "leao"), ("urso com machado", "urso"), ("coelho ninja", "coelho"), ("rei leão", "leao"), ("felino", "felino"), ("minotauro", "minotauro")] {
            let f = ler_frase(t);
            assert!(f.recusa.is_none() && f.sobrou.is_empty() && f.pedido.raca == raca, "{t}: {:?} {:?} {}", f.recusa, f.sobrou, f.pedido.raca);
        }
    }

    /// Todo ofício vira personagem com roupa no tronco, nas pernas e nos pés, arma que existe e nada fora do catálogo.
    #[test]
    fn todo_oficio_veste_um_corpo_inteiro() {
        let armas = ARMAS.map(|a| a.0);
        let escudos = ESCUDOS.map(|a| a.0);
        for o in OFICIOS {
            assert!(o.arma.is_empty() || armas.contains(&o.arma), "{}", o.arma);
            assert!(o.escudo.is_empty() || escudos.contains(&o.escudo), "{}", o.escudo);
            for n in o.m.split(' ').chain(o.f.split(' ')).filter(|n| !n.is_empty()) {
                let f = ler_frase(n);
                assert!(f.sobrou.is_empty() && f.recusa.is_none(), "{n}: {:?} {:?}", f.sobrou, f.recusa);
                let l: Vec<String> = f.pedido.roupa.iter().map(|i| i.partes().0).collect();
                // Fauno e guerreiro tribal andam sem camisa; o ceifador é só ossos por baixo do robe.
                let livre = f.pedido.raca == "esqueleto" || o.m.starts_with("fauno") || o.m.starts_with("tribal");
                assert!(livre || (l.iter().any(|p| lugar(p) == "tronco") && l.iter().any(|p| lugar(p) == "pe")), "{n}: {l:?}");
                assert!(l.iter().any(|p| lugar(p) == "perna" || matches!(p.as_str(), "robe" | "vestido")), "{n}: {l:?}");
                crate::criar(&f.pedido).unwrap_or_else(|e| panic!("{n}: {e}"));
            }
        }
    }
}
