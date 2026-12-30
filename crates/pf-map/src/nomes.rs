//! Nomes escritos por gente: acento, plural, sinônimo e a sugestão quando não existe.
use pf_volume::{achar_nome, limpar_nome};

/// O que se pede de outro jeito, já sem acento.
const SINONIMOS: &[(&str, &str)] = &[
    ("arvore", "carvalho"), ("tree", "carvalho"), ("oak", "carvalho"), ("pine", "pinheiro"), ("abeto", "pinheiro"), ("cipreste", "pinheiro"), ("birch", "betula"), ("vidoeiro", "betula"),
    ("sakura", "cerejeira"), ("arvore_morta", "arvore_seca"), ("dead_tree", "arvore_seca"), ("coqueiro", "palmeira"), ("cactus", "cacto"), ("moita", "arbusto"), ("bush", "arbusto"),
    ("mato", "capim"), ("tufo", "capim"), ("flower", "flores"), ("mushroom", "cogumelo"), ("fern", "samambaia"), ("taboa", "junco"), ("ninfeia", "vitoria_regia"), ("nenufar", "vitoria_regia"),
    ("pedra", "pedra_media"), ("rocha", "pedra_grande"), ("rock", "pedra_media"), ("pedregulho", "pedra_grande"), ("seixo", "pedra_pequena"), ("cascalho", "pedra_pequena"), ("log", "tronco"), ("cepo", "toco"),
    ("osso", "ossada"), ("esqueleto", "ossada"), ("caveira", "ossada"), ("bau_do_tesouro", "bau"), ("tesouro", "bau"), ("chest", "bau"), ("caixa", "caixote"), ("crate", "caixote"), ("barrel", "barril"),
    ("tonel", "barril"), ("poste", "lampiao"), ("lampada", "lampiao"), ("luminaria", "lampiao"), ("lanterna", "lampiao"), ("fogo", "fogueira"), ("campfire", "fogueira"), ("well", "poco"), ("bench", "banco"),
    ("sinal", "placa"), ("sign", "placa"), ("house", "casa"), ("cabin", "cabana"), ("cabana_de_madeira", "cabana"), ("shop", "loja"), ("venda", "loja"), ("mercado", "barraca"), ("feira", "barraca"),
    ("barraca_de_feira", "barraca"), ("tent", "tenda"), ("coluna", "pilar"), ("ruina", "pilar_quebrado"), ("coluna_quebrada", "pilar_quebrado"), ("entulho", "escombros"), ("statue", "estatua"),
    ("lapide", "tumulo"), ("cova", "tumulo"), ("tomb", "tumulo"), ("grave", "tumulo"), ("cripta", "mausoleu"), ("chafariz", "fonte"), ("monolito", "menir"), ("runa", "menir"), ("pedra_runica", "menir"),
    ("vela", "velas"), ("livros", "estante"), ("prateleira", "estante"), ("bookshelf", "estante"), ("bed", "cama"), ("table", "mesa"), ("chair", "cadeira"), ("bars", "grade"), ("espinhos", "armadilha"),
    ("espetos", "armadilha"), ("corrente", "correntes"), ("bandeira", "estandarte"), ("torch", "tocha"), ("jarro", "vaso"), ("pote", "vaso"), ("anfora", "vaso"), ("escada_para_baixo", "alcapao"),
    ("porta", "porta_masmorra"), ("boneco_de_neve", "boneco_neve"), ("snowman", "boneco_neve"), ("scarecrow", "espantalho"), ("fountain", "fonte"), ("fire", "fogueira"), ("bonfire", "fogueira"), ("horta", "verdura"), ("plantacao", "verdura"), ("cenoura", "verdura_b"), ("repolho", "verdura_a"), ("tomate", "verdura_c"), ("cavaleiro", "estatua_a"),
    // Elementos e biomas.
    ("vilarejo", "vila"), ("aldeia", "vila"), ("cidade", "vila"), ("village", "vila"), ("forest", "floresta"), ("mata", "floresta"), ("bosque", "floresta"), ("snow", "neve"), ("gelo", "neve"), ("inverno", "neve"),
    ("desert", "deserto"), ("areia", "deserto"), ("dungeon", "masmorra"), ("caverna", "masmorra"), ("calabouco", "masmorra"), ("graveyard", "cemiterio"), ("prado", "campo"), ("autumn", "outono"),
    ("river", "rio"), ("riacho", "rio"), ("bridge", "ponte"), ("colina", "plato"), ("morro", "plato"), ("montanha", "plato"), ("pond", "lago"), ("lake", "lago"), ("lagoa", "lago"), ("square", "praca"), ("market", "feira"), ("orchard", "pomar"), ("garden", "horta"), ("hill", "plato"), ("plateau", "plato"), ("houses", "casas"), ("treasure", "tesouro"),
    ("library", "biblioteca"), ("chapel", "capela"), ("cell", "cela"), ("prison", "cela"), ("prisao", "cela"), ("trap", "armadilhas"), ("torches", "tochas"), ("throne", "trono"), ("cemetery", "cemiterio"), ("field", "campo"), ("meadow", "campo"),
    ("oasis", "lago"), ("plaza", "praca"),
    ("camp", "acampamento"), ("ruins", "ruinas"), ("ruina", "ruinas"), ("cemiterios", "cemiterio"), ("tumulos", "cemiterio"), ("jardim", "pomar"), ("circulo", "circulo_de_pedras"), ("menires", "circulo_de_pedras"),
    // Terrenos da legenda.
    ("grass", "grama"), ("relva", "grama"), ("neve_fofa", "grama"), ("caminho", "trilha"), ("estrada", "trilha"), ("path", "trilha"), ("rua", "trilha"), ("praia", "terra"), ("terra_batida", "terra"),
    ("calcada", "pedra"), ("calcamento", "pedra"), ("piso_de_pedra", "pedra"), ("water", "agua"), ("stairs", "escada"), ("degraus", "escada"), ("face", "barranco"), ("penhasco", "barranco"), ("arada", "horta"),
    ("fence", "cerca"), ("gate", "portao"), ("mato_alto", "mato"), ("grama_alta", "mato"), ("floor", "piso"), ("chao", "piso"), ("wall", "parede"), ("carpet", "tapete"),
];

/// Acha na lista o nome que a pessoa quis dizer.
pub fn achar(n: &str, nomes: &[&'static str]) -> Option<&'static str> {
    igual(n, nomes).or_else(|| achar_nome(n, nomes))
}

/// O nome, o plural simples dele ou um sinônimo, sem adivinhar erro de digitação.
pub fn igual(n: &str, nomes: &[&'static str]) -> Option<&'static str> {
    let limpo = limpar_nome(n);
    // "Bonecos de neve", "pedras grandes": o plural no meio do nome.
    let cada = |p: &str| p.strip_suffix('s').filter(|q| q.len() > 2).unwrap_or(p).to_string();
    let sem_plural = limpo.split('_').map(cada).collect::<Vec<_>>().join("_");
    um(&limpo, nomes).or_else(|| (limpo.contains('_') && sem_plural != limpo).then(|| um(&sem_plural, nomes)).flatten())
}

fn um(limpo: &str, nomes: &[&'static str]) -> Option<&'static str> {
    let igual = |x: &str| nomes.iter().copied().find(|k| *k == x);
    igual(limpo)
        .or_else(|| SINONIMOS.iter().filter(|(a, _)| *a == limpo || Some(*a) == limpo.strip_suffix('s')).find_map(|(_, b)| igual(b)))
        .or_else(|| limpo.strip_suffix('s').and_then(igual))
        .or_else(|| limpo.strip_suffix("oes").and_then(|r| igual(&format!("{r}ao"))))
        // Altares, barris, varais, armazéns.
        .or_else(|| limpo.strip_suffix("es").and_then(igual))
        .or_else(|| limpo.strip_suffix("is").and_then(|r| igual(&format!("{r}il")).or_else(|| igual(&format!("{r}l")))))
        .or_else(|| limpo.strip_suffix("ns").and_then(|r| igual(&format!("{r}m"))))
        .or_else(|| igual(&format!("{limpo}s")))
}

/// "Quis dizer X?" ou, sem nada parecido, a lista.
pub fn sugestao(n: &str, nomes: &[&'static str]) -> String {
    let limpo = limpar_nome(n);
    let perto = nomes.iter().map(|k| (*k, distancia(&limpo, k))).min_by_key(|x| x.1).filter(|x| x.1 <= 2 + limpo.len() / 5 && x.1 < limpo.len());
    match perto.map(|x| x.0).or_else(|| nomes.iter().copied().find(|k| limpo.len() > 2 && (k.starts_with(&limpo) || limpo.starts_with(k)))) {
        Some(k) => format!("Quis dizer '{k}'?"),
        None => format!("Use: {}", nomes.join(", ")),
    }
}

/// Erros de digitação entre duas palavras.
fn distancia(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut l: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut diag = std::mem::replace(&mut l[0], i);
        for j in 1..=b.len() {
            let novo = (l[j] + 1).min(l[j - 1] + 1).min(diag + (a[i - 1] != b[j - 1]) as usize);
            diag = std::mem::replace(&mut l[j], novo);
        }
    }
    l[b.len()]
}
