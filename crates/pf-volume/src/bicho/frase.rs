//! Da frase à criatura: "lobo cinza de olhos vermelhos", "filhote de dragão azul", "rei gosma com coroa".
//! Reconhece a espécie, o que ela tem a mais ou a menos, idade, tamanho, porte, nível e a cor de cada parte.

use super::especies::{nomes_das_especies, PedidoBicho, ESPECIES};
use super::Bicho;
use crate::criar::CORES;
use crate::nomes::{achar, dobrar, em_ordem, liga, limpar, sem_quantia};

/// O que se entendeu e as palavras que não viraram nada.
#[derive(Clone, Debug)]
pub struct FraseBicho {
    pub pedido: PedidoBicho,
    pub sobrou: Vec<String>,
    /// A frase pede mais de um.
    pub varios: bool,
}

/// Outros nomes das espécies, em português e inglês. A terceira coluna é o que o nome já diz a mais, escrito
/// como uma frase: "potro" é um cavalo filhote e sem sela.
const NOMES: &[(&str, &str, &str)] = &[
    ("gosma", "slime geleia gelatina meleca blob ooze jelly gosmento", ""),
    ("lobo", "wolf loba lupino warg", ""),
    ("lobo", "wolf_cub lobinho", "filhote"),
    ("cachorro", "cao dog cadela cachorra hound mastim vira_lata doggo", ""),
    ("cachorro", "cachorrinho puppy caozinho cao_filhote", "filhote"),
    ("raposa", "fox raposo", ""),
    ("gato", "cat gata felino", ""),
    ("gato", "gatinho kitten gatinha", "filhote"),
    ("pantera", "panther puma", ""),
    ("tigre", "tiger tigresa", ""),
    ("leao", "lion", ""),
    ("leao", "leoa lioness", "sem juba"),
    ("urso", "bear ursa", ""),
    ("urso", "urso_polar polar_bear", "branco"),
    ("urso", "ursinho bear_cub", "filhote"),
    ("javali", "boar wild_boar porco_mato porco_selvagem", ""),
    ("porco", "pig porca suino hog", ""),
    ("porco", "leitao piglet porquinho", "filhote"),
    ("rato", "rat ratazana mouse camundongo rata", ""),
    ("cavalo", "horse egua corcel alazao garanhao montaria mount", ""),
    ("cavalo", "cavalo_selvagem mustang", "sem sela"),
    ("cavalo", "potro foal potranca", "filhote sem sela"),
    ("cavalo", "ponei pony", "pequeno"),
    ("cavalo", "pegaso pegasus cavalo_alado", "branco asas sem sela"),
    ("vaca", "cow", ""),
    ("vaca", "touro boi bull ox novilho", "marrom forte sem ubere sem manchas"),
    ("vaca", "bezerro calf terneiro", "filhote"),
    ("ovelha", "sheep", ""),
    ("ovelha", "carneiro ram", "chifres"),
    ("ovelha", "cordeiro lamb ovelhinha", "filhote"),
    ("cervo", "deer veado alce stag rena moose", ""),
    ("cervo", "corca doe cerva", "sem chifres"),
    ("sapo", "frog toad ra perereca", ""),
    ("tartaruga", "turtle tortoise jabuti cagado", ""),
    ("lagarto", "lizard lagartixa calango iguana salamandra", ""),
    ("lagarto", "crocodilo jacare crocodile alligator", "verde_escuro grande sem crista"),
    ("dragao", "dragon dragoa wyrm drake", ""),
    ("dragao", "dragaozinho baby_dragon dragonete", "filhote"),
    ("galinha", "chicken hen galo rooster frango", ""),
    ("galinha", "pintinho chick pinto", "filhote amarelo"),
    ("cogumelo", "mushroom fungo cogumelo_andante", ""),
    ("corvo", "crow raven passaro ave bird gralha", ""),
    ("corvo", "aguia falcao gaviao eagle hawk falcon", "marrom"),
    ("morcego", "bat", ""),
    ("abelha", "bee vespa wasp marimbondo zangao hornet", ""),
    ("olho_voador", "flying_eye eyeball olho_asas olho_alado olho_flutuante", ""),
    ("aranha", "spider tarantula", ""),
    ("aranha", "viuva_negra black_widow", "preta"),
    ("escorpiao", "scorpion", ""),
    ("caranguejo", "crab siri", ""),
    ("besouro", "beetle escaravelho scarab", ""),
    ("cobra", "snake serpente naja vibora jararaca cascavel serpent cobrinha", ""),
    ("verme", "worm minhoca larva verme_areia sandworm lagarta", ""),
    ("fantasma", "ghost espirito assombracao poltergeist espectro specter wraith alma_penada", ""),
    ("caveira", "skull cranio caveira_flutuante caveira_flamejante flaming_skull caveira_voadora", ""),
    ("elemental_fogo", "fire_elemental elemental_lava elemental_chama espirito_fogo", ""),
    ("elemental_gelo", "ice_elemental elemental_cristal espirito_gelo", ""),
    ("elemental_pedra", "stone_elemental rock_elemental earth_elemental elemental_terra elemental_rocha", ""),
    ("planta", "planta_carnivora carnivorous_plant flor_carnivora papa_moscas venus_flytrap planta_dentes", ""),
    ("mimico", "mimic bau chest bau_dentes bau_monstro bau_vivo", ""),
];

/// Quem tem corpo de gente é com o comando `criar`.
const DE_GENTE: &str = "humano humana human pessoa homem mulher";
pub(super) fn de_gente(p: &str) -> bool {
    let (limpo, chave) = (limpar(p), dobrar(p));
    // Raposa, urso e leoa também são raças, mas quem diz só "urso" quer o bicho.
    let mesmo = |x: &str| (crate::racas::achar_raca(x).is_some() && achar_especie(x).is_none()) || crate::frase::tem_oficio(x);
    crate::nomes::no_singular(&limpo, &mesmo).is_some() || mesmo(&chave) || DE_GENTE.split(' ').any(|x| x == limpo || dobrar(x) == chave)
}

/// A espécie que a palavra é, para quem pediu um bicho no lugar errado. Quem tem corpo de gente não conta.
pub(crate) fn especie_de(p: &str) -> Option<&'static str> {
    achar_especie(p).filter(|_| !de_gente(p))
}

/// A espécie pelo nome do catálogo, por outro nome ou no plural.
pub(super) fn achar_especie(n: &str) -> Option<&'static str> {
    especie_e_ajuste(n).map(|x| x.0)
}

fn especie_e_ajuste(n: &str) -> Option<(&'static str, &'static str)> {
    let (limpo, chave) = (limpar(n), dobrar(n));
    let serve = |x: &str| x == limpo || dobrar(x) == chave;
    ESPECIES.iter().find(|e| serve(e.nome)).map(|e| (e.nome, "")).or_else(|| NOMES.iter().find(|l| l.1.split(' ').any(serve)).map(|l| (l.0, l.2)))
}

/// Palavra da frase → (o que ela é como peça que se põe ou tira, papéis de cor que podem ser ela).
const PARTES: &[(&str, &str, &[&str])] = &[
    ("olho olhos eye eyes", "", &["olhos", "iris"]),
    ("iris", "", &["iris", "olhos"]),
    ("barriga ventre peito papo belly", "", &["barriga", "claro"]),
    ("dorso costas lombo back", "", &["dorso", "escuro"]),
    ("crina mane", "crina", &["crina", "dorso", "juba"]),
    ("juba", "juba", &["juba", "crina"]),
    ("asa asas wing wings", "asas", &["asa", "pena"]),
    ("pena penas plumagem plumas feathers", "", &["pena", "asa"]),
    ("chifre chifres corno cornos horn horns galhada galhos antlers", "chifres", &["chifre", "espinho"]),
    ("espinho espinhos spike spikes spines", "espinhos", &["espinho", "crista"]),
    ("crista crest", "crista", &["crista"]),
    ("coroa crown", "coroa", &["coroa"]),
    ("veludo forro_coroa", "coroa", &["veludo"]),
    ("cauda rabo tail", "cauda", &["anel"]),
    ("orelha orelhas ear ears", "orelhas", &["orelha"]),
    ("pata patas perna pernas legs meias socks", "", &["pata", "meia"]),
    ("casco cascos shell hooves", "", &["casco"]),
    ("placa placas", "", &["placa"]),
    ("bico beak", "", &["bico"]),
    ("nariz focinho nose snout", "", &["focinho", "nariz"]),
    ("dente dentes presa presas teeth fangs", "presas", &["dentes", "presa"]),
    ("lingua tongue", "", &["lingua"]),
    ("boca goela mouth", "", &["boca"]),
    ("listra listras stripe stripes faixas aneis anel", "listras", &["listra", "anel", "marca"]),
    ("mancha manchas pinta pintas malhas spots bolinhas", "manchas", &["mancha", "pinta", "placa"]),
    ("chapeu cap", "", &["chapeu"]),
    ("marca marcas runa runas runes tatuagem tatuagens", "marcas", &["runa", "marca"]),
    ("cicatriz cicatrizes scar", "cicatriz", &[]),
    ("coleira collar", "coleira", &["coleira"]),
    ("sela saddle arreio", "sela", &["couro"]),
    ("manta", "sela", &["manta"]),
    ("ferrao sting stinger", "", &["ferrao"]),
    ("garra garras claws pinca pincas", "", &["ponta", "escuro", "claro"]),
    ("caule folha folhas stem leaves", "", &["caule"]),
    ("labio labios", "", &["labio"]),
    ("musgo moss", "", &["musgo"]),
    ("osso ossos", "", &["osso"]),
    ("sopro halito cuspe breath", "", &["sopro"]),
    ("esporo esporos spores", "", &["esporo"]),
    ("ubere", "ubere", &["pele"]),
    // Nomes dos papéis que ninguém escreve numa frase, mas valem em --cores.
    ("claro", "", &["claro"]), ("escuro", "", &["escuro"]), ("junta", "", &["junta"]), ("risca", "", &["risca"]), ("gola", "", &["gola"]), ("globo", "", &["globo"]), ("pupila", "", &["pupila"]), ("veia", "", &["veia"]),
    ("pele", "", &["pele"]), ("fundo", "", &["fundo"]), ("borda", "", &["borda"]), ("lamela", "", &["lamela"]), ("beico", "", &["beico"]), ("olho_fundo", "", &["olho_fundo"]), ("ferragem", "", &["ferro"]), ("pe", "", &["pe"]), ("fogo", "", &["fogo"]),
    ("corpo", "", &["corpo"]), ("cabeca", "", &["cabeca"]), ("madeira", "", &["madeira"]), ("couro", "", &["couro"]), ("ferro", "", &["ferro"]),
];

fn um(p: &str, l: &str) -> bool {
    // "Sagrada" e "venenosos" dizem o mesmo que "sagrado" e "venenoso".
    let raiz = |x: &str| {
        let x = x.strip_suffix('s').unwrap_or(x);
        x.strip_suffix('a').map_or(x.to_string(), |r| format!("{r}o"))
    };
    l.split(' ').any(|x| x == p) || (p.len() > 4 && l.split(' ').any(|x| x.len() > 3 && raiz(x) == raiz(p)))
}

/// O papel de cor que a palavra diz, entre os que `tem` a criatura; ou o do adorno que ela pode ganhar.
pub(super) fn papel_de(palavra: &str, tem: &dyn Fn(&str) -> bool) -> Option<&'static str> {
    let p = limpar(palavra);
    let todos = || PARTES.iter().flat_map(|x| x.2.iter().copied());
    if let Some(x) = todos().find(|x| *x == p && tem(x)) {
        return Some(x);
    }
    let (_, peca, papeis) = PARTES.iter().find(|x| um(&p, x.0))?;
    papeis.iter().copied().find(|x| tem(x)).or_else(|| if peca.is_empty() || *peca == "cauda" || *peca == "presas" { None } else { papeis.first().copied() })
}

/// Bicho feito de alguma coisa: "lobo de gelo", "gosma de lava". Corpo, marcas, olhos e sopro.
const TEMAS: &[(&str, [&str; 4])] = &[
    ("fogo lava magma infernal flamejante fire inferno vulcanico chama chamas", ["#b8422e", "#ffb03c", "#ffe05a", "#ff9a2c"]),
    ("gelo neve glacial congelado ice frost gelido polar", ["#93c8e8", "#e8fbff", "#2f62dc", "#a8e4f8"]),
    ("veneno venenoso toxico poison acido pantano", ["#7fae3a", "#d8f04a", "#e8ff5a", "#b4e83c"]),
    ("sombra sombras sombrio trevas shadow dark noturno void", ["#40385a", "#c77dff", "#e8a8ff", "#9a5cf0"]),
    ("pedra rocha terra stone earth", ["#8a8490", "#ffb03c", "#ffc84a", "#a89a94"]),
    ("agua mar oceano water sea aquatico", ["#3f8fc8", "#a8f0ff", "#ffd84a", "#7ad0f8"]),
    ("raio trovao eletrico lightning thunder tempestade", ["#5a6aa8", "#ffe85a", "#fff6a8", "#ffe85a"]),
    ("sagrado celestial divino holy luz", ["#f2e8cc", "#ffc83c", "#ffd84a", "#fff0a8"]),
    ("floresta natureza musgo forest nature", ["#5c8a48", "#c8f04a", "#f0e05a", "#a8e05a"]),
    ("morto zumbi podre undead zombie necrotico", ["#8a9474", "#c06ad8", "#f0503c", "#b45ac8"]),
    ("cristal crystal arcano magico", ["#a888d8", "#8ff0f8", "#28c8b8", "#b8f0ff"]),
];

/// Os temas, cada um pelo primeiro nome.
pub fn temas() -> Vec<&'static str> {
    TEMAS.iter().filter_map(|t| t.0.split(' ').next()).collect()
}

const FILHOTE: &str = "filhote filhotinho bebe baby cub pup jovem young bebezinho";
const TAMANHOS: &[(&str, f32)] = &[("gigante enorme giant huge colossal imenso gigantesco titanico", 1.6), ("grande big large grandao", 1.25), ("pequeno small mini tiny miudo pequenino baixinho", 0.75)];
const PORTE: &[(&str, &str)] = &[("magro", "magro magrelo esqueletico thin skinny faminto"), ("forte", "forte musculoso parrudo robusto strong buff encorpado"), ("gordo", "gordo gordinho rechonchudo fat obeso rolico gorducho")];
const NIVEL: &[(&str, &str)] = &[
    ("elite", "elite veterano campeao miniboss mini_boss mini_chefe subchefe sub_chefe champion furioso raivoso enraged"),
    ("chefe", "chefe chefao boss alfa alpha lider rei rainha king queen lendario ancestral anciao supremo imperador"),
];
/// Palavras que não dizem nada sobre o desenho.
const MUDAS: &str = "fase final mundo area tela jogador pixel art monstro criatura inimigo inimigos mob mobs jogo sprite sprites animal bicho fera besta selvagem rpg fantasia medieval estilo que tem ter cor cores muito bem adulto normal comum personagem npc desenho seu sua pelo pelagem pelos escama escamas la fur skin body wild monster enemy creature with and brilhante brilhantes acesos aceso vivo viva brilhando glowing mau malvado bravo zangado evil";

/// De quem é a próxima cor.
#[derive(Clone, Copy, PartialEq)]
enum Foco {
    Corpo,
    Parte(usize),
}

pub fn ler_frase_de_bicho(t: &str) -> FraseBicho {
    let (t, varios) = sem_quantia(t);
    let t = &em_ordem(t, &|p| achar_especie(p).is_some() || achar(p, &CORES.map(|c| c.0)).is_some() || PARTES.iter().any(|x| um(p, x.0)));
    let crua: Vec<String> = t.split(|c: char| c.is_whitespace() || ",.;:()/!?\"".contains(c)).filter(|p| !p.is_empty()).map(String::from).collect();
    let pal: Vec<(String, String)> = crua.into_iter().map(|p| (limpar(&p), p)).filter(|p| !p.0.is_empty() && !liga(&p.0)).collect();
    let mut d = PedidoBicho::default();
    let mut sobrou = vec![];
    let cores = CORES.map(|c| c.0);
    // Cores de parte esperam a espécie, que pode vir depois: "olhos vermelhos, lobo".
    let mut das_partes: Vec<(usize, String)> = vec![];
    let (mut corpo, mut tema, mut ajuste, mut olho_so) = (String::new(), None, "", false);
    let (mut foco, mut sem) = (Foco::Corpo, false);
    let mut i = 0;
    'fora: while i < pal.len() {
        for n in (1..=3.min(pal.len() - i)).rev() {
            let p = pal[i..i + n].iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join("_");
            let p = p.as_str();
            let mut ok = true;
            if n == 1 && matches!(p, "sem" | "without" | "no") {
                sem = true;
                i += 1;
                continue 'fora;
            }
            if let (true, Some((e, a))) = (d.especie.is_empty(), especie_e_ajuste(p).filter(|_| !sem)) {
                d.especie = e.into();
                ajuste = a;
                foco = Foco::Corpo;
            } else if n == 1 && (matches!(foco, Foco::Parte(_)) || d.especie == "olho_voador") && achar_especie(p).is_some() {
                // "Asas de morcego", "olhos de gato": comparação, não outro bicho.
            } else if let Some(k) = PARTES.iter().take_while(|x| x.0 != "claro").position(|x| um(p, x.0)) {
                let peca = PARTES[k].1;
                if sem && !peca.is_empty() {
                    d.sem.push(peca.into());
                } else if sem {
                    ok = false;
                } else {
                    olho_so |= k == 0;
                    foco = Foco::Parte(k);
                    if !peca.is_empty() && !d.com.iter().any(|c| c == peca) {
                        d.com.push(peca.into());
                    }
                }
            } else if let Some(c) = achar(p, &cores).map(|c| if c == "negra" { "preto" } else { c }).or(match p { "escuro" | "escura" | "dark" => Some("cinza_escuro"), "claro" | "clara" => Some("creme"), _ => None }) {
                match foco {
                    Foco::Corpo if corpo.is_empty() => corpo = c.into(),
                    // Segunda cor do corpo: a de baixo ou a do desenho.
                    Foco::Corpo => das_partes.push((usize::MAX, c.into())),
                    Foco::Parte(k) => das_partes.push((k, c.into())),
                }
            } else if p.starts_with('#') && pf_core::color::parse_hex(p).is_some() {
                match foco { Foco::Corpo => corpo = p.into(), Foco::Parte(k) => das_partes.push((k, p.into())) }
            } else if um(p, FILHOTE) {
                d.filhote = true;
            } else if let Some(x) = TAMANHOS.iter().find(|x| um(p, x.0)) {
                d.tamanho = x.1;
            } else if let Some(x) = PORTE.iter().find(|x| um(p, x.1)) {
                d.porte = x.0.into();
            } else if let Some(x) = NIVEL.iter().find(|x| um(p, x.1)) {
                d.nivel = x.0.into();
                if matches!(p, "rei" | "rainha" | "king" | "queen" | "imperador") {
                    d.com.push("coroa".into());
                }
                foco = Foco::Corpo;
            } else if let Some(x) = TEMAS.iter().find(|x| um(p, x.0)) {
                tema = Some(x.1);
            } else if let Some(h) = p.strip_suffix("px").unwrap_or(p).parse::<f32>().ok().filter(|h| (6.0..=400.0).contains(h)) {
                d.altura = h;
            } else {
                ok = um(p, MUDAS);
            }
            if ok {
                sem = false;
                i += n;
                continue 'fora;
            }
        }
        sobrou.push(pal[i].1.clone());
        sem = false;
        i += 1;
    }
    // "Olho com asas de morcego" não tem outra espécie: o olho é o bicho.
    if d.especie.is_empty() && olho_so && sobrou.is_empty() {
        d.especie = "olho_voador".into();
    }
    if d.especie.is_empty() {
        // Fica a palavra que mais parece um bicho, para o erro sugerir o nome certo.
        let i = sobrou.iter().position(|p| de_gente(p)).or_else(|| sobrou.iter().position(|p| quase_especie(p).is_some())).unwrap_or(0);
        d.especie = sobrou.get(i).cloned().unwrap_or_else(|| t.trim().into());
    }
    let Some(e) = ESPECIES.iter().find(|e| e.nome == d.especie) else { return FraseBicho { pedido: d, sobrou, varios } };
    if !ajuste.is_empty() {
        let a = ler_frase_de_bicho(&format!("{} {ajuste}", e.nome)).pedido;
        d.filhote |= a.filhote;
        d.com.extend(a.com.into_iter().filter(|c| !d.sem.contains(c)).collect::<Vec<_>>());
        d.sem.extend(a.sem.into_iter().filter(|c| !d.com.contains(c)).collect::<Vec<_>>());
        if d.porte.is_empty() { d.porte = a.porte; }
        if d.tamanho == 0.0 { d.tamanho = a.tamanho; }
        d.cores.extend(a.cores);
    }
    let base = (e.obra)().0;
    let tem = |p: &str| base.cores.contains_key(p);
    if let Some([c, marca, olhos, sopro]) = tema {
        if corpo.is_empty() {
            d.cores.insert(e.principal.into(), c.into());
        }
        // Gosma e fantasma não têm onde levar riscos acesos: neles o tema fica na cor.
        if tem("runa") || base.aceita("marcas") {
            d.com.push("marcas".into());
            d.cores.insert("runa".into(), marca.into());
        }
        for (papel, c) in [("olhos", olhos), ("sopro", sopro)] {
            if tem(papel) {
                d.cores.insert(papel.into(), c.into());
            }
        }
    }
    if !corpo.is_empty() {
        d.cores.insert(e.principal.into(), corpo);
    }
    for (k, c) in das_partes {
        let papel = if k == usize::MAX { ["listra", "mancha", "marca", "barriga", "claro", "pinta", "dorso"].into_iter().find(|p| tem(p)) } else { PARTES[k].0.split(' ').next().and_then(|p| papel_de(p, &tem)) };
        match papel {
            Some(p) => { d.cores.insert(p.into(), c); }
            None => sobrou.push(if k == usize::MAX { c } else { format!("{} {c}", PARTES[k].0.split(' ').next().unwrap_or("")) }),
        }
    }
    // O que a espécie já tem não é adorno a mais.
    let ja_tem = |c: &str| base.tem_peca(c);
    d.com.retain(|c| super::feitio::ADORNOS.iter().any(|a| a.0 == c) && !(ja_tem(c) && !matches!(c.as_str(), "marcas")));
    d.com.sort();
    d.com.dedup();
    d.sem.sort();
    d.sem.dedup();
    // "Chefe sem chifres" tira o que o nível poria. O que ele nem teria já está atendido.
    let vem = super::especies::do_nivel(&base.plano, e.chefe, &d.nivel);
    d.sem.retain(|s| ja_tem(s) || vem.contains(&s.as_str()));
    FraseBicho { pedido: d, sobrou, varios }
}

impl Bicho {
    /// Já nasce com esta peça?
    fn tem_peca(&self, n: &str) -> bool {
        let mut o = super::obra::Obra(self.clone());
        super::feitio::tirar(&mut o, n)
    }
    /// O adorno `n` tem onde ficar nele?
    fn aceita(&self, n: &str) -> bool {
        let mut o = super::obra::Obra(self.clone());
        super::feitio::adornar(&mut o, "corpo", n, 1.0);
        o.0.partes != self.partes || o.0.riscos != self.riscos
    }
}

/// Nomes por que cada espécie também atende, para o catálogo.
pub fn outros_nomes(especie: &str) -> Vec<&'static str> {
    NOMES.iter().filter(|n| n.0 == especie).flat_map(|n| n.1.split(' ')).collect()
}

/// A espécie que a palavra parece querer dizer.
pub(super) fn quase_especie(p: &str) -> Option<&'static str> {
    let l: Vec<&'static str> = nomes_das_especies().into_iter().chain(NOMES.iter().flat_map(|n| n.1.split(' '))).collect();
    crate::nomes::parecido(p, &l).and_then(achar_especie)
}
