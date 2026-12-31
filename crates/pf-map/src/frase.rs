//! Da frase à paisagem ("castelo na montanha à noite, com pinheiros, sem pássaros") e ao mapa ("vila à noite, com lago").
use crate::biomas::RECEITAS;
use crate::cena::{padrao, pecas, CenaOpt, CHAO_MINIMO};
use crate::compor::{elementos, numero, objeto};
use crate::nomes;
use pf_volume::limpar_nome;

/// (o que é, as palavras que o dizem). A palavra vem sem acento; o plural simples é aceito.
type Lista = &'static [(&'static str, &'static str)];
const TEMAS: Lista = &[
    ("montanha", "montanha montanhas montanhoso serra cordilheira pico alpes lago penhasco mountain mountains"),
    ("floresta", "floresta bosque mata selva pinhal clareira riacho forest woods"),
    ("costa", "costa praia mar litoral oceano beira_mar coast beach sea"),
    ("deserto", "deserto duna canion desert"),
    ("ruinas", "ruina ruinas aqueduto ruins"),
];
const HORAS: Lista = &[
    ("amanhecer", "amanhecer aurora alvorada madrugada nascer dawn sunrise"),
    ("dia", "dia manha tarde ensolarado ensolarada claro day"),
    ("entardecer", "entardecer crepusculo por poente ocaso sunset dusk"),
    ("noite", "noite noturno noturna luar enluarado enluarada estrelado estrelada night"),
];
const MARCOS: Lista = &[
    ("pagode", "pagode pagoda oriental japones japonesa"),
    ("castelo", "castelo fortaleza palacio forte castle"),
    ("cabana", "cabana casa casinha chale choupana cabin"),
    ("moinho", "moinho windmill"),
    ("torre", "torre atalaia tower"),
    ("farol", "farol lighthouse"),
    ("templo", "templo santuario temple"),
];
const ARVORES: Lista = &[
    ("cerejeira", "cerejeira sakura"),
    ("carvalho", "carvalho arvore arvores oak"),
    ("pinheiro", "pinheiro pinheiros abeto pine pines"),
    ("seca", "seca secas morta mortas galho"),
];
const PECAS: Lista = &[
    ("astro", "astro lua sol moon sun"),
    ("nuvens", "nuvem nuvens clouds"),
    ("passaros", "passaro passaros ave gaivota birds"),
    ("agulha", "agulha rochedo pinaculo"),
    ("agulhas", "agulhas agulha rochedo"),
    ("arbustos", "arbusto arbustos moita"),
    ("petalas", "petala petalas folha folhas vento areia"),
    ("riacho", "riacho rio corrego"),
    ("cogumelos", "cogumelo cogumelos"),
    ("troncos", "tronco troncos moldura"),
    ("ilhas", "ilha ilhas"),
    ("palmeiras", "palmeira palmeiras coqueiro coqueiros"),
    ("casa", "casa casinha"),
    ("mesas", "mesa mesas canion"),
    ("cactos", "cacto cactos"),
    ("pedras", "pedra pedras rocha rochas"),
    ("aqueduto", "aqueduto"),
    ("coluna", "coluna colunas pilar pilares"),
];
/// Palavras que não escolhem nada.
const LIGA: &str = "a o as os um uma de do da dos das em no na nos nas ao aos com e ou para pra por que se ha tem la longe perto fundo frente alto topo cima sob sobre entre paisagem cenario fundo parallax jogo plataforma bonito bonita grande pequeno pequena cheia nevada nevadas nevado neve flor em_flor hora luz ceu horizonte antigo antiga medieval pedra madeira firme with and of the at in on some";

fn acha(l: Lista, p: &str) -> Option<&'static str> {
    let igual = |x: &str| l.iter().find(|(_, s)| s.split(' ').any(|k| k == x)).map(|x| x.0);
    igual(p).or_else(|| p.strip_suffix('s').and_then(igual))
}

/// As escolhas que a frase faz sobre `base` e as palavras que não viraram nada. `None`: nada nela é paisagem.
pub fn ler_frase_de_paisagem(frase: &str, base: &CenaOpt) -> Option<(CenaOpt, Vec<String>)> {
    let (mut o, mut sobrou, mut tira) = (base.clone(), vec![], vec![]);
    let mut tema = None;
    for trecho in frase.split([',', ';', '.']) {
        let mut sem = false;
        for p in trecho.split_whitespace() {
            let p = limpar_nome(p);
            if matches!(p.as_str(), "sem" | "nem" | "without") {
                sem = true;
                continue;
            }
            // Em "without ground and birds at night", a hora fica fora da lista de exclusões.
            if matches!(p.as_str(), "com" | "with" | "at" | "on" | "in") {
                sem = false;
                continue;
            }
            if matches!(p.as_str(), "chao" | "piso" | "solo" | "ground" | "floor") {
                o.chao = if sem { 0 } else { (o.h / 5).max(CHAO_MINIMO) };
                continue;
            }
            if sem {
                if p != "e" {
                    tira.push(p);
                }
                continue;
            }
            if let Some(t) = acha(TEMAS, &p) {
                tema = tema.or(Some(t));
            } else if let Some(m) = acha(MARCOS, &p) {
                // "templo japonês" é o pagode.
                if o.marco.is_empty() || m == "pagode" {
                    o.marco = m.into();
                }
            } else if let Some(a) = acha(ARVORES, &p) {
                if o.arvore.is_empty() || a == "seca" {
                    o.arvore = a.into();
                }
            } else if p != "por" && acha(HORAS, &p).is_some() {
                o.hora = acha(HORAS, &p).unwrap_or_default().into();
            } else if p == "por" {
                // "pôr do sol"
                if limpar_nome(frase).contains("por_do_sol") {
                    o.hora = "entardecer".into();
                }
            } else if !p.is_empty() && !LIGA.split(' ').any(|k| k == p) && acha(PECAS, &p).is_none() {
                sobrou.push(p);
            }
        }
    }
    if tema.is_none() && tira.is_empty() && (&o.marco, &o.arvore, &o.hora) == (&base.marco, &base.arvore, &base.hora) {
        return None;
    }
    o.tema = tema.unwrap_or(match o.marco.as_str() { "farol" => "costa", "templo" => "ruinas", _ => "montanha" }).into();
    // Pinheiro é o que a floresta já tem; onde não há árvore para trocar, a palavra não pede nada.
    if !matches!(o.tema.as_str(), "montanha" | "ruinas") {
        o.arvore.clear();
    }
    for p in tira {
        if let Some(x) = pecas(&o.tema).iter().find(|x| PECAS.iter().any(|(n, s)| n == *x && (s.split(' ').any(|k| k == p) || p.strip_suffix('s').is_some_and(|p| s.split(' ').any(|k| k == p))))) {
            o.sem.push(x.to_string());
        } else if acha(MARCOS, &p).is_some() || matches!(p.as_str(), "construcao" | "construcoes" | "predio" | "marco") {
            o.marco = "nenhum".into();
        } else if acha(ARVORES, &p).is_some() && padrao(&o.tema).1 != "nenhuma" {
            o.arvore = "nenhuma".into();
        } else if !LIGA.split(' ').any(|k| k == p) {
            sobrou.push(format!("sem {p}"));
        }
    }
    Some((o, sobrou))
}

/// O mapa que a frase pede. `com` vazio = o sorteio do bioma.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FraseMapa {
    pub bioma: &'static str,
    pub hora: String,
    pub com: Vec<&'static str>,
    /// Dos que estão em `com`, os que só vieram junto com um objeto.
    pub vem: Vec<&'static str>,
    pub sem: Vec<&'static str>,
    /// Objetos pelo nome: "com fonte", "sem fogueira".
    pub quer: Vec<&'static str>,
    pub tira: Vec<&'static str>,
    /// "pequeno" ou "grande", em tiles.
    pub tamanho: Option<(usize, usize)>,
    pub sobrou: Vec<String>,
}

/// "vila à noite, com ponte e lago, sem feira". `None`: a frase não diz nenhum bioma.
pub fn ler_frase_de_mapa(frase: &str) -> Option<FraseMapa> {
    let biomas: Vec<&'static str> = RECEITAS.iter().map(|r| r.nome).collect();
    let palavras: Vec<(String, bool)> = frase.split([',', ';', '.']).flat_map(|t| {
        let mut sem = false;
        // "Círculo de pedras" e "boneco de neve" são um nome só.
        let t = limpar_nome(t).replace("circulo_de_pedras", "circulo").replace("circulo_de_menires", "circulo");
        let soltas: Vec<&str> = t.split('_').collect();
        let (mut v, mut i) = (vec![], 0);
        while i < soltas.len() {
            let n = (2..=3.min(soltas.len() - i)).rev().find(|n| objeto(&soltas[i..i + n].join("_"), false).is_some()).unwrap_or(1);
            let p = soltas[i..i + n].join("_");
            sem = matches!(p.as_str(), "sem" | "nem" | "without") || sem && !matches!(p.as_str(), "com" | "with");
            v.push((p, sem));
            i += n;
        }
        v
    }).filter(|p| !p.0.is_empty()).collect();
    let mut o = FraseMapa::default();
    let k = palavras.iter().position(|(p, sem)| !sem && nomes::igual(p, &biomas).is_some())?;
    o.bioma = nomes::igual(&palavras[k].0, &biomas)?;
    let receita = RECEITAS.iter().find(|r| r.nome == o.bioma)?;
    let pecas: Vec<&'static str> = elementos(receita.masmorra).iter().map(|e| e.0).collect();
    for (i, (p, sem)) in palavras.iter().enumerate().filter(|x| x.0 != k) {
        // A palavra ao pé da letra manda na conjugada: "casa de pedra" não é o círculo.
        let peca = nomes::igual(p, &pecas).filter(|_| i > 0 || k > 0);
        // "3 baús", "várias fogueiras": o número é da palavra seguinte.
        let da_seguinte = |q: &String| nomes::igual(q, &pecas).is_some() || objeto(q, receita.masmorra).is_some();
        if numero(p).is_some() && palavras.get(i + 1).is_some_and(|q| da_seguinte(&q.0)) {
            continue;
        }
        let quantos = if i > 0 && !sem { numero(&palavras[i - 1].0) } else { None };
        // "Muro de pedra" não pede pedra: ali ela é o material.
        let material = i > 0 && matches!(palavras[i - 1].0.as_str(), "de" | "da" | "do");
        let mudo = LIGA.split(' ').any(|x| x == p) || matches!(p.as_str(), "mapa" | "sol" | "trilha" | "caminho" | "arvore" | "arvores" | "visto" | "vista" | "cima" | "tile" | "tiles");
        let solto = if peca.is_some() || material || mudo { None } else { objeto(p, receita.masmorra) };
        match (peca, sem) {
            (Some(e), true) => o.sem.push(e),
            (Some(e), false) => {
                o.com.push(e);
                // Quantas casas, sim: casa é objeto. Quantos lagos, não.
                match (quantos, objeto(p, receita.masmorra)) {
                    (Some(k), Some((n, _))) => o.quer.extend(std::iter::repeat_n(n, k)),
                    (Some(k), None) if k > 1 => o.sobrou.push(format!("{k} {p}")),
                    _ => {}
                }
            }
            (None, true) if matches!(p.as_str(), "arvore" | "arvores") => o.tira.extend(crate::compor::ARVORES),
            (None, _) if solto.is_some() => {
                let (n, mora) = solto.unwrap_or_default();
                if *sem {
                    o.tira.push(n);
                } else {
                    o.quer.extend(std::iter::repeat_n(n, quantos.unwrap_or(1)));
                    o.vem.extend(mora);
                }
            }
            (None, true) if matches!(p.as_str(), "sem" | "nem" | "without") => {}
            (None, true) if !LIGA.split(' ').any(|x| x == p) => o.sobrou.push(format!("sem {p}")),
            (None, true) => {}
            (None, false) if p == "por" && limpar_nome(frase).contains("por_do_sol") => o.hora = "entardecer".into(),
            (None, false) if matches!(p.as_str(), "pequeno" | "pequena") => o.tamanho = Some((26, 18)),
            (None, false) if matches!(p.as_str(), "grande" | "enorme") => o.tamanho = Some((72, 48)),
            (None, false) if p != "por" && acha(HORAS, p).is_some() => o.hora = acha(HORAS, p).unwrap_or_default().into(),
            (None, false) if !mudo => o.sobrou.push(p.clone()),
            _ => {}
        }
    }
    o.vem.retain(|e| !o.com.contains(e));
    o.com.extend(o.vem.iter().copied());
    if !o.com.is_empty() {
        // O que faz o bioma ser o que é continua: vila sem casa não é vila.
        o.com.extend(receita.padrao.iter().filter(|e| e.1 >= 1.0 && e.0 != "ponte").map(|e| e.0));
    }
    let mut unicos = vec![];
    o.com.retain(|e| !o.sem.contains(e) && !unicos.contains(e) && { unicos.push(*e); true });
    Some(o)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn le(f: &str) -> (CenaOpt, Vec<String>) {
        ler_frase_de_paisagem(f, &CenaOpt::default()).unwrap()
    }

    #[test]
    fn frase_vira_escolhas() {
        let (o, s) = le("castelo na montanha nevada à noite, com pinheiros, sem pássaros nem nuvens");
        assert_eq!((o.tema.as_str(), o.hora.as_str(), o.marco.as_str(), o.arvore.as_str()), ("montanha", "noite", "castelo", "pinheiro"));
        assert_eq!((o.sem, s), (vec!["passaros".to_string(), "nuvens".into()], vec![]));
        let (o, s) = le("praia ao pôr do sol com farol, sem casa");
        assert_eq!((o.tema.as_str(), o.hora.as_str(), o.marco.as_str(), o.sem.join(",")), ("costa", "entardecer", "farol", "casa".into()), "{s:?}");
        let (o, _) = le("floresta de pinheiros ao amanhecer com uma cabana de madeira");
        assert_eq!((o.tema.as_str(), o.hora.as_str(), o.marco.as_str(), o.arvore.as_str()), ("floresta", "amanhecer", "cabana", ""));
        let (o, _) = le("montanhas ao luar sem pagode e sem árvore");
        assert_eq!((o.hora.as_str(), o.marco.as_str(), o.arvore.as_str()), ("noite", "nenhum", "nenhuma"));
        assert_eq!(le("templo japonês no lago").0.marco, "pagode");
        assert_eq!((le("costa ao amanhecer, com chão firme").0.chao, le("costa sem chão").0.chao, le("costa").0.chao), (43, 0, 0));
        assert_eq!(le("montanha com vulcão, sem dragão").1, ["vulcao", "sem dragao"]);
        assert!(ler_frase_de_paisagem("nada disso", &CenaOpt::default()).is_none());
    }

    #[test]
    fn paisagem_com_e_sem_chao_em_ingles() {
        for piso in ["ground", "floor"] {
            let (o, s) = le(&format!("mountain without birds with {piso}"));
            assert!(s.is_empty(), "{s:?}");
            assert_eq!(o.sem, ["passaros"]);
            assert_eq!(o.chao, o.h / 5);

            let (o, s) = ler_frase_de_paisagem(&format!("castle on a mountain without {piso} at night"), &o).unwrap();
            assert!(s.is_empty(), "{s:?}");
            assert_eq!(o.chao, 0);
            assert_eq!(o.hora, "noite");
        }
        let (o, s) = le("cabin without ground and birds in the forest at dawn");
        assert!(s.is_empty(), "{s:?}");
        assert_eq!((o.tema.as_str(), o.hora.as_str(), o.chao), ("floresta", "amanhecer", 0));
        assert_eq!(o.sem, ["passaros"]);
    }

    #[test]
    fn frase_vira_mapa() {
        let le = |f: &str| ler_frase_de_mapa(f).unwrap();
        let o = le("vila à noite, com ponte e lago, sem feira nem hortas");
        assert_eq!((o.bioma, o.hora.as_str(), o.sem), ("vila", "noite", vec!["feira", "horta"]));
        assert_eq!((o.com, o.sobrou), (vec!["ponte", "lago", "casas", "praca"], vec![]));
        let o = le("mapa grande de floresta ao pôr do sol com círculo de pedras e dragão");
        assert_eq!((o.bioma, o.hora.as_str(), o.com, o.tamanho, o.sobrou), ("floresta", "entardecer", vec!["circulo_de_pedras"], Some((72, 48)), vec!["dragao".to_string()]));
        assert_eq!(le("masmorra com tesouro e biblioteca").com, ["tesouro", "biblioteca", "tochas"]);
        assert_eq!(le("neve"), FraseMapa { bioma: "neve", ..Default::default() });
        // O que se pede pelo objeto traz a peça em que ele vem.
        assert_eq!((le("neve com boneco de neve").quer, le("village at night with fountain and lake, without trees").com), (vec!["boneco_neve"], vec!["lago", "praca", "casas"]));
        let o = le("floresta com 3 baús, duas fogueiras e vários barris, 2 lagos");
        assert_eq!((o.quer, o.sobrou), (vec!["bau", "bau", "bau", "fogueira", "fogueira", "barril", "barril", "barril"], vec!["2 lagos".to_string()]));
        let o = le("vila com chafariz e fogueira, sem lampiões nem árvores");
        assert_eq!((o.quer, o.com, o.sobrou), (vec!["fonte", "fogueira"], vec!["praca", "acampamento", "casas"], vec![]));
        assert_eq!((o.tira[0], o.tira.len(), o.sem), ("lampiao", 1 + crate::compor::ARVORES.len(), vec![]));
        assert_eq!((le("masmorra com altar").com, le("campo com cogumelos").com), (vec!["capela", "tochas", "tesouro"], vec![]));
        assert_eq!((le("campo com muro de pedra").quer, le("campo com muro de pedra").sobrou), (vec![], vec!["muro".to_string()]));
        assert!(ler_frase_de_mapa("lua").is_none() && ler_frase_de_mapa("sem floresta").is_none());
    }
}
