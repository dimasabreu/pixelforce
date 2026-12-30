//! O que cada ofício veste e segura, e as cores de cada tema. Só tabelas: quem lê a frase é `frase`.

use crate::criar::Pedido;

pub(crate) struct Oficio {
    /// Nomes no masculino e no feminino.
    pub m: &'static str,
    pub f: &'static str,
    pub roupa: &'static str,
    pub arma: &'static str,
    pub escudo: &'static str,
    /// Corte de cabelo, barba e porte, quando fazem parte da figura.
    pub corpo: [&'static str; 3],
    /// Raça de quem nasce assim: o lich é um esqueleto.
    pub raca: &'static str,
    /// O que mais o faz ser quem é: a cara branca do palhaço.
    pub jeito: Option<fn(&mut Pedido)>,
}

const fn of(m: &'static str, f: &'static str, roupa: &'static str, arma: &'static str, escudo: &'static str, corpo: [&'static str; 3]) -> Oficio {
    Oficio { m, f, roupa, arma, escudo, corpo, raca: "", jeito: None }
}
impl Oficio {
    const fn raca(self, raca: &'static str) -> Oficio {
        Oficio { raca, ..self }
    }
    const fn jeito(self, f: fn(&mut Pedido)) -> Oficio {
        Oficio { jeito: Some(f), ..self }
    }
}

fn cor(d: &mut Pedido, papel: &str, c: &str) {
    d.cores.entry(papel.into()).or_insert(c.into());
}
fn palhaco(d: &mut Pedido) {
    cor(d, "pele", "#f6eef0");
    cor(d, "cabelo", "laranja");
    d.cabeca.nariz.get_or_insert(2.6);
    d.cabeca.rubor.get_or_insert(true);
    if d.cabeca.boca.is_empty() {
        d.cabeca.boca = "sorriso".into();
    }
}
fn lich(d: &mut Pedido) {
    cor(d, "magia", "#5cf0a0");
    if d.cabeca.olhos.cor.is_empty() {
        d.cabeca.olhos.cor = "#5cf0a0".into();
    }
}
fn anjo(d: &mut Pedido) {
    cor(d, "cabelo", "loiro");
    if d.cabeca.olhos.cor.is_empty() {
        d.cabeca.olhos.cor = "#4a8ae0".into();
    }
}
fn fada(d: &mut Pedido) {
    cor(d, "magia", "#ffd86a");
    if d.cabeca.orelhas.is_empty() {
        d.cabeca.orelhas = "pontuda".into();
    }
    if d.altura == 0.0 {
        d.altura = 56.0;
    }
}
fn drow(d: &mut Pedido) {
    cor(d, "pele", "#75668e");
    cor(d, "cabelo", "branco");
    cor(d, "principal", "roxo");
    if d.cabeca.olhos.cor.is_empty() {
        d.cabeca.olhos.cor = "#e0486a".into();
    }
}
fn velho(d: &mut Pedido) {
    cor(d, "cabelo", "#c9ccd4");
}

pub(crate) const OFICIOS: &[Oficio] = &[
    of("guerreiro lutador mercenario heroi warrior fighter hero mercenary", "guerreira lutadora mercenaria heroina", "cota,tabardo:vermelho:ouro,ombreiras,bracadeiras,calca,cinto,botas", "espada", "escudo", ["", "", ""]),
    of("cavaleiro knight", "cavaleira", "couraca,ombreiras,manoplas,grevas,calca,capa:azul:ouro,cinto,botas_metal", "espada", "escudo", ["", "", ""]),
    of("paladino paladin", "paladina", "couraca,ombreiras,manoplas,grevas,tabardo:branco:ouro,calca,capa:branco:ouro,botas_metal", "martelo", "escudo", ["", "", ""]),
    of("templario cruzado templar crusader", "templaria", "cota,tabardo:branco:vermelho,manoplas,calca,capa:branco:vermelho,cinto,botas_metal,elmo_fechado", "espada", "escudo", ["", "", ""]),
    of("viking nordico", "escudeira", "cota,gola_pele,bracadeiras,calca,cinto,botas,elmo_chifres", "machado", "redondo", ["", "cheia", "forte"]),
    of("barbaro barbarian", "barbara", "regata:couro,gola_pele,bracadeiras,calca:marrom,cinto,botas", "machado_grande", "", ["longo", "", "forte"]),
    of("berserker berserk", "", "regata:marrom_escuro,gola_pele:cinza_escuro,bracadeiras,calca:marrom,cinto,botas,mascara:vermelho", "machado_grande", "", ["longo", "", "forte"]),
    of("mago feiticeiro bruxo arcanista encantador invocador mage wizard sorcerer warlock summoner", "maga feiticeira invocadora", "robe:azul:ouro,chapeu_mago:azul:ouro,cinto,botas", "cajado", "", ["", "", ""]),
    of("", "bruxa witch", "vestido:roxo,capa_curta:preto,chapeu_mago:preto:roxo,cinto,botas", "varinha", "", ["", "", ""]),
    of("necromante necromancer", "", "robe:preto:roxo,capuz:preto,cinto,botas", "foice", "", ["", "", "magro"]),
    of("lich", "", "robe:roxo:ouro,gola_alta:roxo:preto,cinto,coroa", "cajado", "", ["", "", ""]).raca("esqueleto").jeito(lich),
    of("ceifador reaper grim_reaper", "ceifadora", "robe:preto:cinza_escuro,capuz:preto", "foice", "", ["", "", ""]).raca("esqueleto"),
    of("cultista acolito cultist acolyte", "", "robe:vinho:preto,capuz:vinho,faixa:preto,sapatos", "adaga", "livro", ["", "", ""]),
    of("arqueiro patrulheiro ranger archer", "arqueira patrulheira", "tunica:verde_escuro,capuz:verde_escuro,bracadeiras,calca,cinto,botas_altas,aljava", "arco", "", ["", "", ""]),
    of("cacador hunter domador adestrador treinador tamer beastmaster", "cacadora huntress domadora adestradora treinadora", "armadura_couro,capa_curta:verde_escuro,bracadeiras,calca,cinto,botas_altas,chapeu:verde_escuro", "besta", "", ["", "", ""]),
    of("cacador_recompensas bounty_hunter cacador_vampiros cacador_monstros cacador_demonios vampire_hunter monster_hunter demon_hunter", "cacadora_recompensas cacadora_vampiros cacadora_monstros", "sobretudo:marrom_escuro:couro,cachecol:vermelho,luvas,calca,cinto,bolsa,botas_altas,chapeu:marrom_escuro", "besta", "", ["", "", ""]),
    of("ladino ladrao assassino gatuno rogue thief assassin", "ladina ladra assassina gatuna", "armadura_couro:preto,capuz:preto,mascara:vinho,luvas,calca:preto,cinto,botas", "adagas", "", ["", "", ""]),
    of("bandido saqueador salteador bandit brigand marginal", "bandida saqueadora", "camisa:bege,colete:couro,mascara:vermelho,bracadeiras,calca:marrom_escuro,cinto,botas,bandana:vermelho", "adaga", "", ["", "", ""]),
    of("clerigo sacerdote curandeiro padre cleric priest healer", "cleriga sacerdotisa curandeira freira priestess", "robe:branco:ouro,faixa:ouro,botas", "maca", "livro", ["", "", ""]),
    of("monge monk", "", "tunica:laranja,faixa:vinho,calca:laranja,sapatos", "nenhuma", "", ["careca", "", ""]),
    of("bardo trovador menestrel musico bard minstrel", "barda", "camisa:creme,colete:vermelho,chapeu:vermelho,pena,calca,cinto,botas", "alaude", "", ["", "", ""]),
    of("druida druid", "", "robe:verde_escuro,gola_pele,cinto,botas", "cajado", "", ["longo", "", ""]),
    of("xama shaman feiticeiro_tribal curandeiro_tribal", "", "tunica:couro:turquesa,gola_pele,bracadeiras,calca:marrom_escuro,cinto,botas,faixa_testa:turquesa,pena:vermelho", "cajado", "", ["", "", ""]).jeito(|d| cor(d, "magia", "#7af08a")),
    of("ferreiro blacksmith smith", "ferreira", "camiseta:bege,avental:couro,luvas,calca:marrom_escuro,botas", "martelo", "", ["", "cheia", "forte"]),
    of("mercador vendedor comerciante lojista negociante merchant shopkeeper trader", "mercadora vendedora lojista", "camisa:creme,colete:verde,calca,cinto,bolsa,sapatos,chapeu", "nenhuma", "", ["", "bigode", ""]),
    of("campones fazendeiro aldeao agricultor lavrador farmer peasant villager", "", "camisa:bege,calca:marrom,cinto,botas,chapeu:amarelo", "nenhuma", "", ["", "", ""]),
    of("", "camponesa fazendeira aldea agricultora", "vestido:verde,avental:creme,sapatos", "nenhuma", "", ["trancas", "", ""]),
    of("pastor shepherd", "pastora", "tunica:bege,cachecol:marrom,calca,cinto,botas", "cajado", "", ["", "", ""]),
    of("lenhador lumberjack woodcutter", "lenhadora", "camisa:vermelho,calca:azul_escuro,cinto,luvas,botas", "machado", "", ["", "cheia", "forte"]),
    of("pescador fisherman", "pescadora", "camisa:azul_claro,colete:amarelo,calca:azul_escuro,cinto,botas_altas,chapeu:amarelo", "vara_pesca", "", ["", "", ""]),
    of("cozinheiro taverneiro estalajadeiro padeiro confeiteiro cook chef baker innkeeper", "cozinheira taverneira padeira", "camisa:branco,avental:branco,calca,sapatos", "nenhuma", "", ["", "", ""]),
    of("acougueiro butcher", "acougueira", "camiseta:creme,avental:vinho,luvas,calca:marrom_escuro,botas", "adaga", "", ["", "bigode", "forte"]),
    of("rei king monarca", "", "tunica:vinho:ouro,capa:vermelho:ouro,gola_pele:branco,calca,cinto,botas,coroa", "cetro", "", ["medio", "cheia", ""]),
    of("imperador emperor", "imperatriz", "robe:vinho:ouro,capa:roxo:ouro,gola_alta:roxo:branco,cinto,botas,coroa", "cetro", "", ["medio", "cavanhaque", ""]),
    of("", "rainha queen", "vestido:vinho:ouro,capa:vermelho:ouro,sapatos,coroa", "cetro", "", ["coque", "", ""]),
    of("principe prince", "", "tunica:azul:ouro,capa_curta:vermelho:ouro,calca:branco,cinto,botas_altas,tiara", "espada", "", ["", "", ""]),
    of("", "princesa princess", "vestido:rosa:ouro,sapatos,tiara", "nenhuma", "", ["longo", "", ""]),
    of("nobre lorde duque conde barao aristocrata noble lord", "", "tunica:vinho:ouro,capa_curta:preto:ouro,calca:preto,cinto,botas_altas", "nenhuma", "", ["", "cavanhaque", ""]),
    of("", "nobre dama condessa duquesa baronesa lady", "vestido:vinho:ouro,sapatos,tiara", "nenhuma", "", ["coque", "", ""]),
    of("guarda soldado sentinela lanceiro vigia guard soldier spearman", "soldada lanceira", "cota,tabardo:azul:ouro,bracadeiras,calca,cinto,botas,elmo", "lanca", "", ["", "", ""]),
    of("capitao capitao_guarda comandante general captain commander", "capita", "couraca,ombreiras,manoplas,calca,capa:vermelho:ouro,cinto,botas_altas", "espada", "", ["", "curta", ""]),
    of("romano legionario centuriao soldado_romano legionario_romano roman legionary centurion", "", "couraca:prata:ouro,saia:vermelho:ouro,capa_curta:vermelho,sapatos,elmo_crista:prata:vermelho", "espada", "torre", ["", "", ""]),
    of("espartano hoplita guerreiro_espartano spartan hoplite", "espartana", "couraca:bronze:ouro,saia:vermelho,capa:vermelho,grevas:bronze,sapatos,elmo_crista:bronze:vermelho", "lanca", "redondo", ["", "", "atletico"]),
    of("gladiador gladiator", "gladiadora", "armadura_couro,ombreiras,saia:vermelho,cinto,bracadeiras,sapatos,elmo", "espada", "redondo", ["", "", "atletico"]),
    of("pirata bucaneiro pirate buccaneer", "corsaria", "camisa:creme,faixa:vermelho,calcao:marrom,botas_altas,bandana:vermelho,tapa_olho", "espada", "", ["", "curta", ""]),
    of("capitao_pirata pirata_capitao corsario capitao_navio pirate_captain", "capita_pirata", "sobretudo:vermelho:creme,cinto,calca:marrom_escuro,botas_altas,chapeu:preto:ouro,pena:branco,tapa_olho", "espada", "", ["medio", "cheia", ""]),
    of("marinheiro marujo sailor", "marinheira", "camisa:branco,cachecol:azul,calca:azul_escuro,cinto,sapatos,bandana:azul", "nenhuma", "", ["", "", ""]),
    of("ninja shinobi", "kunoichi", "tunica:preto,capuz:preto,mascara:preto,faixa:vermelho,bracadeiras:preto,calca:preto,sapatos:preto", "katana", "", ["", "", ""]),
    of("samurai", "", "escamas:vermelho,ombreiras:vermelho,bracadeiras,grevas,calca:preto,faixa:preto,sapatos,kabuto", "katana", "", ["", "", ""]),
    of("ronin", "", "robe:azul_escuro:cinza,faixa:preto,sapatos,chapeu:bege", "katana", "", ["rabo", "", ""]),
    of("espadachim duelista esgrimista mosqueteiro swordsman fencer musketeer", "mosqueteira esgrimista_mulher", "camisa:branco,colete:azul,capa_curta:azul,luvas,calca,cinto,botas_altas,chapeu:azul,pena:branco", "florete", "", ["medio", "cavanhaque", ""]),
    of("valquiria valkyrie", "valquiria", "couraca:prata:ouro,saia:branco:ouro,manoplas,grevas,botas_metal,asas_pena,elmo_alado", "lanca", "redondo", ["trancas", "", ""]).raca("humana"),
    of("anjo arcanjo angel archangel serafim", "anja", "tunica:branco:ouro,calca:branco,cinto:ouro,sapatos:ouro,asas_pena,aureola", "nenhuma", "", ["medio", "", ""]).jeito(anjo),
    of("", "fada fairy", "vestido:verde_claro:amarelo,sapatos:verde,asas_fada,faixa_testa:rosa", "varinha", "", ["rabo", "", ""]).raca("humana").jeito(fada),
    of("elfo_negro elfo_escuro drow dark_elf", "elfa_negra elfa_escura", "armadura_couro:preto,capa:roxo:prata,luvas,calca:preto,cinto,botas_altas", "adagas", "", ["longo", "", ""]).raca("elfo").jeito(drow),
    of("minerador mineiro miner", "mineradora", "camisa:bege,calca:azul_escuro,cinto,luvas,botas,capacete_campanha:amarelo", "picareta", "", ["", "", ""]),
    of("inventor engenheiro mecanico artifice engineer tinkerer artificer", "inventora engenheira", "camisa:creme,colete:couro,luvas,calca:marrom_escuro,cinto,bolsa,botas,oculos", "chave_inglesa", "", ["espetado", "", ""]),
    of("alquimista alchemist", "", "camisa:creme,sobretudo:verde_escuro,luvas,calca,cinto,bolsa,botas,oculos", "nenhuma", "frasco", ["", "", ""]),
    of("cientista professor pesquisador scientist doctor medico", "professora medica", "camisa:azul_claro,sobretudo:branco:azul_claro,calca:azul_escuro,sapatos,oculos", "nenhuma", "", ["", "", ""]),
    of("medico_peste doutor_peste plague_doctor", "", "sobretudo:preto:marrom_escuro,luvas,calca:preto,cinto,bolsa,botas,mascara_corvo,chapeu:preto:marrom", "bengala", "", ["", "", ""]),
    of("explorador viajante aventureiro arqueologo explorer adventurer traveler", "exploradora aventureira arqueologa", "camisa:creme,colete:couro,mochila,calca,cinto,botas,chapeu", "tocha", "", ["", "", ""]),
    of("carrasco algoz executioner headsman", "", "regata:marrom_escuro,capuz:preto,mascara:preto,bracadeiras,calca:preto,cinto,botas", "machado_grande", "", ["", "", "forte"]),
    of("palhaco bobo bobo_corte bufao clown jester arlequim harlequin", "palhaca", "tunica:vermelho:amarelo,calca:azul,cinto:amarelo,sapatos:vermelho,chapeu_bobo:vermelho:azul", "nenhuma", "", ["espetado", "", ""]).jeito(palhaco),
    of("detetive investigador detective", "investigadora", "sobretudo:bege:branco,calca:marrom_escuro,sapatos:preto,chapeu:marrom:preto", "nenhuma", "", ["", "", ""]),
    of("cowboy vaqueiro pistoleiro xerife fora_lei sheriff gunslinger outlaw", "cowgirl vaqueira pistoleira", "camisa:bege,colete:couro,cachecol:vermelho,calca:azul_escuro,cinto,botas,chapeu:marrom", "pistola", "", ["", "", ""]),
    of("soldado_moderno militar recruta fuzileiro marine modern_soldier soldier_modern commando", "", "camisa:oliva,colete:verde_escuro,luvas:preto,calca:oliva,cinto:preto,botas:preto,capacete_campanha:oliva", "fuzil", "", ["", "", ""]),
    of("policial guarda_policia police cop policeman", "", "camisa:azul_escuro,calca:preto,cinto:preto,sapatos:preto,chapeu:azul_escuro:ouro", "pistola", "", ["", "", ""]),
    of("astronauta cosmonauta astronaut spaceman", "", "camisa:branco,calca:branco,cinto:cinza,luvas:cinza,botas:cinza,mochila:cinza,capacete_visor:branco:azul_claro", "nenhuma", "", ["", "", ""]),
    of("super_heroi superheroi superhero", "super_heroina", "camisa:azul,luvas:vermelho,calca:azul,capa:vermelho,cinto:amarelo,botas:vermelho,mascara:vermelho", "nenhuma", "", ["", "", "atletico"]),
    of("estudante aluno aprendiz escudeiro student apprentice squire", "aluna", "camisa:branco,colete:azul_escuro,cachecol:vermelho,calca,mochila,sapatos", "nenhuma", "livro", ["", "", ""]),
    of("", "garota_magica menina_magica magical_girl", "vestido:rosa:branco,luvas:branco,botas:rosa,faixa:lilas,tiara", "varinha", "", ["trancas", "", ""]).raca("crianca").jeito(|d| { cor(d, "cabelo", "rosa"); cor(d, "magia", "#ffb0e0") }),
    of("mendigo eremita andarilho beggar hermit", "mendiga", "tunica:marrom:marrom_escuro,capuz:cinza_escuro,calca:cinza_escuro,sapatos", "cajado", "", ["longo", "longa", "magro"]),
    of("anciao idoso elder", "ancia idosa", "robe:bege:marrom,cinto,sapatos", "bengala", "", ["", "cheia", "magro"]).jeito(velho),
    of("tribal indigena nativo guerreiro_tribal tribal_warrior", "", "saia:couro:osso,bracadeiras,gola_pele,faixa_testa:vermelho,pena:vermelho,sapatos", "lanca", "redondo", ["longo", "", "atletico"]),
    of("fauno satiro satyr faun", "fauna", "calca:marrom_escuro,cinto,bracadeiras,chifres_carneiro,cascos,cauda_coelho:marrom_escuro", "nenhuma", "", ["medio", "cavanhaque", ""]),
];

/// Um nome de cada ofício e de cada tema, para o catálogo.
pub fn nomes_dos_oficios() -> (Vec<String>, Vec<String>) {
    let primeiro = |l: &str| l.split(' ').next().unwrap_or("").replace('_', " ");
    (OFICIOS.iter().map(|o| primeiro(if o.m.is_empty() { o.f } else { o.m })).collect(), TEMAS.iter().map(|t| primeiro(t.nomes)).collect())
}

/// Cor de roupa, detalhe, magia e olhos de um tema: "mago de gelo", "guerreiro das trevas".
pub(crate) struct Tema {
    pub nomes: &'static str,
    pub roupa: &'static str,
    pub detalhe: &'static str,
    pub magia: &'static str,
    /// Placas da armadura; vazio = aço.
    pub metal: &'static str,
    pub rastro: &'static str,
}
const fn te(nomes: &'static str, roupa: &'static str, detalhe: &'static str, magia: &'static str, metal: &'static str, rastro: &'static str) -> Tema {
    Tema { nomes, roupa, detalhe, magia, metal, rastro }
}
pub(crate) const TEMAS: &[Tema] = &[
    te("fogo chama chamas lava magma infernal flamejante inferno fire flame lava_quente vulcanico piromante pyromancer", "#b8342c", "#ffb43c", "#ff9a2c", "", "fogo"),
    te("gelo neve glacial congelado frost ice gelido inverno criomante cryomancer", "#6fb4de", "#eef8ff", "#a8ecff", "#b8d4e8", "gelo"),
    te("sombra sombras sombrio trevas shadow noite noturno void maldito amaldicoado cursed dark escuridao", "#4a3a66", "#c23a5c", "#b06cf4", "#5a5668", "arcano"),
    te("sagrado celestial divino holy luz light abencoado sol", "#f0ead8", "#f0bc40", "#ffe48a", "#d8dce4", "raio"),
    te("veneno venenoso envenenado toxico poison praga plague", "#5c8a34", "#c8e04a", "#a8ec3c", "", "aura"),
    te("natureza floresta selva folhas nature forest woodland", "#3f7a44", "#c8a04a", "#9cf06a", "", "aura"),
    te("raio trovao tempestade eletrico relampago lightning thunder storm eletromante", "#4a58a8", "#ffe04a", "#fff07a", "", "raio"),
    te("agua mar oceano water sea ocean aquatico", "#2f7fb4", "#c8f0f4", "#5cd0f4", "", "gelo"),
    te("sangue blood sanguinario", "#8c1f34", "#2e2632", "#f03a4c", "", "arcano"),
    te("dragao dragon draconico", "#a03428", "#e8b040", "#ff8a3c", "#8a4038", "fogo"),
    te("arcano arcana arcane cristal crystal estelar estrelas", "#5a48a8", "#8ce8f0", "#8cf0f8", "", "arcano"),
    te("terra pedra rocha earth stone deserto areia desert", "#a07a48", "#e8d0a0", "#e8b45c", "", ""),
];

/// O tema pela palavra da frase, no feminino e no plural também.
pub(crate) fn tema(p: &str) -> Option<&'static Tema> {
    let raiz = |x: &str| {
        let x = x.strip_suffix('s').unwrap_or(x);
        x.strip_suffix('a').map_or(x.to_string(), |r| format!("{r}o"))
    };
    TEMAS.iter().find(|t| t.nomes.split(' ').any(|x| x == p || (p.len() > 4 && x.len() > 4 && raiz(x) == raiz(p))))
}

/// Palavras que não mudam o desenho.
pub(crate) const MUDAS: &str = "borda barra detalhe detalhes forro personagem pixel art usa veste todo toda bem medieval estilo rpg sprite jogo jovem adulto adulta seu sua mao maos costas cabeca real cidade reino vila aldeia castelo guilda taverna protagonista principal inimigo inimiga vilao vila jogador jogavel comum simples bonito bonita poderoso poderosa lendario lendaria meio meia experiente veterano novato famoso misterioso misteriosa elegante nobreza classico tipico tradicional antigo antiga asiatico japones europeu ocidental completo completa cheio pronto pronta irmao irma irmaos irmas gemeos gemeas colegas batalha guerra combate luta \
    young adult person character male man style fantasy game enemy npc wearing holding carrying wielding his her their full royal legendary mysterious elegant classic mighty brave battle war aged";
