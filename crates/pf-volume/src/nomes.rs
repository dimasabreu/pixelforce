//! Nomes escritos por gente. Acento, plural, "de", sinônimo e inglês levam à mesma peça do catálogo:
//! "Poção de Vida", "health potion" e "pocao_vida" são a mesma coisa.

/// Minúsculas, sem acento, com `_` no lugar de espaço e hífen.
pub fn limpar(n: &str) -> String {
    let n = n.trim().to_lowercase();
    // "maçã" é a fruta; "maça" é a arma, e sem acento as duas viram "maca".
    let n = n.replace("maçã", "fruta");
    let o: String = n
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'ê' | 'è' => 'e',
            'í' | 'î' => 'i',
            'ó' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            ' ' | '-' => '_',
            c => c,
        })
        .collect();
    o.split('_').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("_")
}

/// Palavras que só ligam as outras.
pub(crate) fn liga(p: &str) -> bool {
    matches!(p, "de" | "do" | "da" | "dos" | "das" | "com" | "e" | "em" | "no" | "na" | "nos" | "nas" | "para" | "que" | "of" | "the" | "a" | "o" | "um" | "uma" | "an" | "num" | "numa" | "ao" | "with" | "and" | "in" | "on" | "his" | "her" | "its" | "their")
}

/// Ligações do inglês: separam a frase em pedaços.
const LIGA_EN: &str = "with and in on the of a an his her its their who wearing holding carrying wielding using riding plus";
/// Palavras que só o inglês usa e o português de quem pede arte não.
const SO_EN: &str = "with and the of an his her wearing holding carrying wielding male female man woman boy girl old young long short big small tiny tall fat thin strong huge giant evil hair haired beard bearded eyes eyed skin skinned armor armored armour sword shield axe bow staff dagger spear hammer scythe crossbow torch hat cloak cape boots gloves helmet hood hooded mask masked dress shirt pants belt crown horns wings tail red blue green black white yellow orange purple pink brown gray grey golden silver dark light knight warrior fighter wizard mage witch sorcerer archer ranger hunter rogue thief assassin priest cleric healer paladin king queen prince princess farmer merchant blacksmith guard soldier pirate dwarf elf skeleton zombie vampire werewolf wolf bear cat dog bat spider dragon snake horse ghost slime fire ice frost shadow holy poison undead without glowing spotted striped winged baby leather steel iron wooden round tower";

/// Frase em inglês na ordem do português: "old wizard with long white beard" vira "wizard old, beard white long".
/// O nome vem antes do que se diz dele, e nome composto que `junto` conhece fica inteiro. Frase em português
/// volta como veio.
pub(crate) fn em_ordem(t: &str, junto: &dyn Fn(&str) -> bool) -> String {
    let um = |p: &str, l: &str| l.split(' ').any(|x| x == p);
    let pal: Vec<(String, String)> = t.split_whitespace().map(|p| (limpar(p.trim_matches(|c: char| ",.;:()!?\"".contains(c))), p.to_string())).collect();
    let pt = pal.iter().any(|(p, _)| matches!(p.as_str(), "de" | "do" | "da" | "dos" | "das" | "com" | "e" | "um" | "uma" | "sem" | "em"));
    let en = pal.iter().filter(|(p, _)| p.split('_').any(|x| um(x, SO_EN))).count();
    if pt || en == 0 || en * 3 < pal.len() {
        return t.to_string();
    }
    let (mut saida, mut trecho): (Vec<String>, Vec<String>) = (vec![], vec![]);
    let fecha = |trecho: &mut Vec<String>, saida: &mut Vec<String>| {
        if !trecho.is_empty() {
            trecho.reverse();
            saida.push(trecho.drain(..).collect::<Vec<_>>().join(" "));
        }
    };
    let mut i = 0;
    while i < pal.len() {
        let (p, cru) = (&pal[i].0, &pal[i].1);
        if um(p, LIGA_EN) || p.is_empty() || matches!(p.as_str(), "without" | "no") {
            fecha(&mut trecho, &mut saida);
            if matches!(p.as_str(), "without" | "no") {
                saida.push("sem".into());
            } else if um(p, "with and wearing holding carrying wielding using riding plus") && saida.last().is_some_and(|x| x != "com" && x != "sem") {
                saida.push("com".into());
            }
            i += 1;
            continue;
        }
        // "Long-haired", "red eyes": o composto conhecido entra inteiro.
        let n = (2..=3.min(pal.len() - i)).rev().find(|n| {
            let l = &pal[i..i + n];
            !l[..n - 1].iter().any(|x| x.1.ends_with([',', '.', ';', ':'])) && !l.iter().any(|x| um(&x.0, LIGA_EN)) && junto(&l.iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join("_"))
        });
        let n = n.unwrap_or(1);
        trecho.push(if n == 1 { cru.trim_matches(|c: char| ",.;:()!?\"".contains(c)).replace('-', " ").split(' ').rev().collect::<Vec<_>>().join(" ") } else { pal[i..i + n].iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join("_") });
        if pal[i + n - 1].1.ends_with([',', '.', ';', ':']) {
            fecha(&mut trecho, &mut saida);
        }
        i += n;
    }
    fecha(&mut trecho, &mut saida);
    // "sem" e "com" ficam junto do que vem depois.
    saida.join(", ").replace("sem, ", "sem ").replace("com, ", "com ")
}

/// Palavra no singular.
fn singular(p: &str) -> String {
    let troca = [("oes", "ao"), ("aes", "ao"), ("aos", "ao"), ("ns", "m"), ("eis", "el"), ("ais", "al"), ("ois", "ol"), ("uis", "ul"), ("res", "r"), ("zes", "z")];
    if p.len() > 3 {
        for (a, b) in troca {
            if let Some(r) = p.strip_suffix(a) {
                return format!("{r}{b}");
            }
        }
        if let Some(r) = p.strip_suffix('s') {
            return r.into();
        }
    }
    p.into()
}

/// A palavra como foi escrita ou no singular, a primeira que `serve`. "Goblins" não segue a regra de "homens".
pub(crate) fn no_singular(p: &str, serve: &dyn Fn(&str) -> bool) -> Option<String> {
    [p.to_string(), singular(p), p.strip_suffix('s').unwrap_or(p).into()].into_iter().find(|x| serve(x))
}

const QUANTOS: &str = "dois duas tres quatro cinco seis sete oito nove dez onze doze quinze vinte varios varias alguns algumas muitos muitas uns umas \
    par dupla trio casal grupo bando matilha alcateia horda exercito tropa esquadrao enxame cardume rebanho manada familia turma equipe time multidao \
    two three four five six seven eight nine ten several some many few couple pair group pack horde army swarm";

/// "Três lobos", "um bando de ladrões": a folha é de um só. Devolve a frase sem a quantia e se havia uma.
pub(crate) fn sem_quantia(t: &str) -> (&str, bool) {
    let (mut resto, mut havia) = (t.trim(), false);
    while let Some((p, r)) = resto.split_once(char::is_whitespace) {
        let l = limpar(p);
        let segue = limpar(r.split_whitespace().next().unwrap_or(""));
        let conta = QUANTOS.split_whitespace().any(|x| x == l) || (l.bytes().all(|c| c.is_ascii_digit()) && !matches!(segue.as_str(), "px" | "pixels" | "pixel" | "cabecas"));
        if !conta && !liga(&l) {
            break;
        }
        havia |= conta;
        resto = r.trim_start();
    }
    if havia { (resto, true) } else { (t, false) }
}

/// Forma de comparar: singular, sem as palavras que ligam.
pub(crate) fn dobrar(n: &str) -> String {
    let l: Vec<String> = limpar(n).split('_').filter(|p| !liga(p)).map(singular).collect();
    l.join("_")
}

/// Outros nomes → nomes do catálogo, na ordem de preferência: vale o primeiro que a lista consultada tiver.
/// ":cor" no destino só vale quando quem pediu não disse a cor.
const SINONIMOS: &[(&str, &[&str])] = &[
    // armas
    ("espada_reta gladio sword longsword shortsword broadsword", &["espada"]),
    ("sabre alfange scimitar cutlass saber espada_curva sabre_pirata", &["cimitarra", "espada"]),
    ("rapieira estoque rapier foil espadim", &["florete", "espada"]),
    ("espadao espada_grande espada_duas_maos espada_bastarda claymore greatsword great_sword two_handed_sword zweihander", &["montante"]),
    ("punhal faca facao dagger knife", &["adaga"]),
    ("par_adagas duas_adagas adagas_gemeas daggers twin_daggers", &["adagas"]),
    ("machadinha axe hatchet handaxe machado_mao", &["machado"]),
    ("machado_guerra machado_batalha machado_duplo machado_duas_laminas machado_dois_gumes machado_duas_maos battleaxe greataxe battle_axe two_handed_axe", &["machado_grande"]),
    ("marreta martelo_guerra hammer warhammer", &["martelo"]),
    ("maca_metal maca_guerra maca_ferro mace estrela_manha morningstar", &["maca"]),
    ("porrete tacape bastao_pregos club", &["clava"]),
    ("spear pique azagaia javelin", &["lanca"]),
    ("trident forquilha forcado garfo pitchfork ancinho", &["tridente"]),
    ("halberd partasana bardiche", &["alabarda"]),
    ("cane walking_stick bengala_madeira", &["bengala"]),
    ("broom vassoura_bruxa", &["vassoura"]),
    ("wrench chave_boca chave_ferro", &["chave_inglesa"]),
    ("fishing_rod vara_pescar cana_pesca", &["vara_pesca"]),
    ("lute violao viola bandolim guitarra guitar", &["alaude"]),
    ("pistol gun revolver garrucha arma_fogo handgun blaster", &["pistola"]),
    ("musket espingarda bacamarte arcabuz shotgun trabuco carabina", &["mosquete"]),
    ("rifle machine_gun metralhadora rifle_assalto assault_rifle", &["fuzil"]),
    ("hook gancho_pirata mao_gancho", &["gancho"]),
    ("scythe gadanha", &["foice"]),
    ("staff cajado_magico bordao bastao bastao_magico", &["cajado"]),
    ("scepter sceptre cetro_real cetro_ouro", &["cetro"]),
    ("wand varinha_magica varinha_condao", &["varinha"]),
    ("bow arco_flecha arco_caca longbow", &["arco"]),
    ("crossbow balestra", &["besta"]),
    ("arrow seta arrows", &["flecha"]),
    ("pickaxe picao", &["picareta"]),
    ("shovel", &["pa"]),
    ("torch", &["tocha"]),
    ("archote", &["tocha", "archote"]),
    ("lantern lampiao lamparina candeeiro lamp", &["lanterna"]),
    ("candle castical", &["vela"]),
    ("bomb granada explosivo", &["bomba"]),
    ("hourglass", &["ampulheta"]),
    ("rope", &["corda"]),
    ("shield escudo_cavaleiro escudo_brasao heater_shield", &["escudo"]),
    ("escudo_redondo round_shield broquel buckler", &["redondo"]),
    ("escudo_torre escudo_alto escudo_retangular tower_shield", &["torre"]),
    // cabeça
    ("capacete helmet elmo_ferro elmo_aco capacete_ferro capacete_aco helm", &["elmo"]),
    ("capacete_militar capacete_soldado army_helmet combat_helmet", &["capacete_campanha"]),
    ("capacete_astronauta capacete_espacial space_helmet visor", &["capacete_visor"]),
    ("elmo_romano elmo_espartano elmo_penacho elmo_plumas elmo_grego", &["elmo_crista"]),
    ("elmo_asas winged_helmet", &["elmo_alado"]),
    ("jester_hat gorro_bobo chapeu_palhaco", &["chapeu_bobo"]),
    ("goggles oculos_protecao glasses oculos_aviador", &["oculos"]),
    ("mascara_bico mascara_peste mascara_medico plague_mask beak_mask", &["mascara_corvo"]),
    ("halo", &["aureola"]),
    ("elmo_viking capacete_viking capacete_chifres horned_helmet", &["elmo_chifres"]),
    ("elmo_samurai capacete_samurai samurai_helmet", &["kabuto"]),
    ("elmo_cavaleiro capacete_fechado great_helm armet elmo_fenda", &["elmo_fechado"]),
    ("chapeu_bruxa chapeu_bruxo chapeu_pontudo wizard_hat witch_hat", &["chapeu_mago"]),
    ("hat chapeu_aba", &["chapeu"]),
    ("hood capuz_pano", &["capuz"]),
    ("crown", &["coroa"]),
    ("diadema circlet", &["tiara"]),
    ("lenco lenco_cabeca lenco_pirata bandanna", &["bandana"]),
    ("faixa_cabeca faixa_cabelo headband hachimaki", &["faixa_testa"]),
    ("mask mascara_pano", &["mascara"]),
    ("eyepatch tapaolho", &["tapa_olho"]),
    ("horn chifre horns", &["chifres"]),
    ("claws garra claw", &["garras"]),
    ("gola_vampiro high_collar", &["gola_alta"]),
    ("tanga pano_rasgado loincloth", &["trapo"]),
    ("asas_brancas asas_anjo asas_penas asas_passaro angel_wings feathered_wings", &["asas_pena"]),
    ("asas_borboleta fairy_wings", &["asas_fada"]),
    // corpo
    ("shirt blusa camisao", &["camisa"]),
    ("tshirt t_shirt", &["camiseta"]),
    ("tank_top", &["regata"]),
    ("tunic", &["tunica"]),
    ("bata toga roupao veste tunica_longa tunica_mago manto_mago roupa_mago", &["robe"]),
    ("dress", &["vestido"]),
    ("coat casaco jaqueta casacao gibao trench_coat jaleco lab_coat", &["sobretudo"]),
    ("vest", &["colete"]),
    ("cota_malha malha_ferro malha_aco malha_metal chainmail chain_mail", &["cota"]),
    ("armadura armadura_placa armadura_ferro armadura_aco armadura_metal armadura_completa peitoral peitoral_ferro peitoral_aco peitoral_placa breastplate plate_armor armor armour", &["couraca"]),
    ("leather_armor peitoral_couro corselete corpete_couro", &["armadura_couro"]),
    ("scale_armor armadura_escama cota_escama peitoral_escama", &["escamas"]),
    ("tabard", &["tabardo"]),
    ("apron", &["avental"]),
    ("pele_ombro gola_peluda pele_lobo fur_collar", &["gola_pele"]),
    ("scarf echarpe", &["cachecol"]),
    ("pauldrons ombreiras_metal ombreiras_ferro ombreiras_aco", &["ombreiras"]),
    ("ombreiras_espinhos spiked_pauldrons", &["ombreiras_espinho"]),
    ("bracers bracelete munhequeira", &["bracadeiras"]),
    ("glove gloves", &["luvas"]),
    ("gauntlets luvas_metal luvas_ferro luvas_aco luvas_placa", &["manoplas"]),
    ("pants trousers", &["calca"]),
    ("shorts short bermuda", &["calcao"]),
    ("skirt kilt saiote", &["saia"]),
    ("greaves caneleira perneira joelheira", &["grevas"]),
    ("boot boots botas_couro", &["botas"]),
    ("botas_cano_alto botas_longas botas_compridas tall_boots", &["botas_altas"]),
    ("botas_ferro botas_aco botas_placa sabatons botas_armadura", &["botas_metal"]),
    ("shoe shoes sandalia sapato", &["sapatos"]),
    ("belt cinturao", &["cinto"]),
    ("sash faixa_cintura", &["faixa"]),
    ("pouch bolsinha pochete bag sacola", &["bolsa"]),
    ("cloak cape manto capa_comprida capa_longa", &["capa"]),
    ("capinha meia_capa short_cape", &["capa_curta"]),
    ("backpack", &["mochila"]),
    ("quiver", &["aljava"]),
    ("wings asas_morcego asas_demonio asas_dragao asa", &["asas"]),
    // acessórios e consumíveis
    ("ring alianca", &["anel"]),
    ("amulet colar colar_magico necklace pingente medalhao talisma", &["amuleto"]),
    ("potion elixir", &["pocao"]),
    ("health_potion pocao_cura pocao_saude healing_potion", &["pocao_vida"]),
    ("mana_potion pocao_magia", &["pocao_mana"]),
    ("flask vial vidro frasco_vazio", &["frasco"]),
    ("poison pocao_veneno frasco_veneno", &["veneno"]),
    ("bottle vinho wine garrafa_vinho rum", &["garrafa"]),
    ("mug cerveja beer hidromel caneco caneca_cerveja", &["caneca"]),
    ("bread", &["pao"]),
    ("meat bife frango coxa_frango carne_assada", &["carne"]),
    ("apple", &["fruta"]),
    ("cheese", &["queijo"]),
    ("fish", &["peixe"]),
    ("egg", &["ovo"]),
    ("mushroom", &["cogumelo"]),
    ("herb planta_medicinal folha_medicinal planta", &["erva"]),
    ("flower rosa_flor", &["flor"]),
    // tesouro e materiais
    ("key chave_ouro chave_dourada chave_antiga", &["chave"]),
    ("coin gold_coin moeda_ouro", &["moeda"]),
    ("coins moedas_ouro pilha_moedas gold", &["moedas"]),
    ("saco_ouro saco_dinheiro bolsa_moedas bolsa_dinheiro coin_bag money_bag", &["saco_moedas"]),
    ("chest arca bau_tesouro treasure_chest", &["bau"]),
    ("chalice goblet taca grail", &["calice"]),
    ("gem gemstone joia pedra_preciosa", &["gema"]),
    ("esmeralda emerald", &["gema:verde"]),
    ("rubi ruby", &["gema:vermelho"]),
    ("safira sapphire", &["gema:azul"]),
    ("ametista amethyst", &["gema:roxo"]),
    ("topazio topaz", &["gema:amarelo"]),
    ("diamante diamond", &["gema:azul_claro"]),
    ("pearl", &["perola"]),
    ("crystal", &["cristal"]),
    ("ouro barra barra_metal ingot lingote_metal", &["lingote"]),
    ("barra_ouro lingote_ouro gold_bar gold_ingot", &["lingote:ouro"]),
    ("barra_ferro lingote_ferro iron_ingot", &["lingote:ferro"]),
    ("ore", &["minerio"]),
    ("minerio_ferro iron_ore", &["minerio:ferro"]),
    ("minerio_ouro gold_ore", &["minerio:ouro"]),
    ("stone rock rocha", &["pedra"]),
    ("coal", &["carvao"]),
    ("wood wooden lenha tora", &["madeira"]),
    ("bone", &["osso"]),
    ("skull cranio", &["caveira"]),
    ("feather pluma", &["pena"]),
    ("leather pele_animal", &["couro"]),
    ("cloth fabric pano", &["tecido"]),
    ("book tomo grimorio livro_magia livro_feitico spellbook", &["livro"]),
    ("scroll rolo pergaminho_magico", &["pergaminho"]),
    ("map mapa_tesouro", &["mapa"]),
    ("letter envelope", &["carta"]),
    ("rune pedra_runica", &["runa"]),
    // símbolos
    ("heart vida", &["coracao"]),
    ("star", &["estrela"]),
    ("lightning relampago trovao", &["raio"]),
    ("chama fire flame", &["chama", "fogo"]),
    ("floco floco_neve floco_gelo neve ice snowflake", &["gelo"]),
    ("agua gota_agua water drop", &["gota"]),
    ("leaf", &["folha"]),
    ("spellbook_mao", &["livro"]),
    // cores
    ("white alvo esbranquicado niveo", &["branco"]),
    ("black", &["preto"]),
    ("gray grey cinzento acinzentado", &["cinza"]),
    ("red rubro carmesim escarlate avermelhado", &["vermelho"]),
    ("orange alaranjado", &["laranja"]),
    ("yellow amarelado palha straw", &["amarelo"]),
    ("golden", &["dourado"]),
    ("silver prateado", &["prata"]),
    ("steel", &["aco"]),
    ("iron", &["ferro"]),
    ("copper", &["cobre"]),
    ("green esverdeado", &["verde"]),
    ("dark_green", &["verde_escuro"]),
    ("light_green", &["verde_claro"]),
    ("teal", &["turquesa"]),
    ("blue azulado anil", &["azul"]),
    ("dark_blue marinho azul_marinho navy", &["azul_escuro"]),
    ("light_blue celeste azul_celeste", &["azul_claro"]),
    ("purple violeta violet purpura arroxeado", &["roxo"]),
    ("lilac lavanda", &["lilas"]),
    ("pink", &["rosa"]),
    ("brown castanho_escuro amarronzado", &["marrom"]),
    ("madeira_escura dark_wood", &["marrom_escuro"]),
    ("madeira_clara light_wood", &["bege"]),
    ("dark_brown", &["marrom_escuro"]),
    ("burgundy bordo", &["vinho"]),
    ("cream", &["creme"]),
    ("beige", &["bege"]),
    ("ginger red_hair", &["ruivo"]),
    ("blond blonde", &["loiro"]),
    ("grisalho", &["cinza"]),
    ("negro", &["negra"]),
    ("moreno", &["morena"]),
];

/// Acha na lista o nome que a pessoa quis dizer. Devolve também a cor que o nome já traz ("rubi").
pub(crate) fn achar_com_cor(n: &str, nomes: &[&'static str]) -> Option<(&'static str, &'static str)> {
    let limpo = limpar(n);
    let igual = |x: &str| nomes.iter().copied().find(|k| *k == x);
    if let Some(k) = igual(&limpo) {
        return Some((k, ""));
    }
    let chave = dobrar(n);
    let dobrado = |c: &str| nomes.iter().copied().find(|k| dobrar(k) == c);
    if let Some(k) = dobrado(&chave) {
        return Some((k, ""));
    }
    // Primeiro o nome inteiro como foi escrito ("daggers" é par, "dagger" não), depois no singular.
    let destino = |serve: &dyn Fn(&str) -> bool| {
        SINONIMOS.iter().filter(|(o, _)| o.split(' ').any(serve)).flat_map(|(_, p)| p.iter()).find_map(|p| {
            let (k, c) = p.split_once(':').unwrap_or((p, ""));
            igual(k).map(|k| (k, c))
        })
    };
    if let Some(r) = destino(&|o| o == limpo).or_else(|| destino(&|o| dobrar(o) == chave)) {
        return Some(r);
    }
    // Adjetivo no feminino: "vermelha", "dourada".
    // "Borda" não é o feminino de bordô.
    let masc = chave.strip_suffix('a').filter(|_| chave != "borda").map(|r| format!("{r}o"))?;
    if let Some(k) = dobrado(&masc) {
        return Some((k, ""));
    }
    destino(&|o| o == masc)
}

pub fn achar(n: &str, nomes: &[&'static str]) -> Option<&'static str> {
    achar_com_cor(n, nomes).map(|x| x.0)
}

/// Cor de uma coisa. "Negra", "escura" e "clara" são tons de pele só quando se fala de pele.
pub(crate) fn cor_de_coisa(n: &str) -> Option<&'static str> {
    Some(match achar(n, &crate::criar::CORES.map(|c| c.0))? { "negra" => "preto", "escura" => "cinza_escuro", "clara" => "creme", "morena" => "castanho", c => c })
}

/// O nome mais parecido, para sugerir.
pub fn parecido(n: &str, nomes: &[&'static str]) -> Option<&'static str> {
    let dist = |a: &str, b: &str| -> usize {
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
    };
    let c = dobrar(n);
    // Nome curto não admite dois erros: "bota" não é "cota".
    let folga = if c.len() <= 4 { 1 } else { 2 };
    let perto = nomes.iter().copied().map(|k| (k, dist(&c, &dobrar(k)))).filter(|x| x.1 <= folga && x.1 < c.len()).min_by_key(|x| x.1).map(|x| x.0);
    // Ou o que começa pela mesma palavra: "espada flamejante" → "espada".
    perto.or_else(|| c.split('_').find_map(|p| nomes.iter().copied().find(|k| p.len() > 2 && dobrar(k) == p)))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{ARMAS, CORES, ESCUDOS, ITENS, PECAS};

    #[test]
    fn varias_grafias_levam_ao_mesmo_nome() {
        let itens = ITENS.map(|i| i.0);
        for (a, b) in [
            ("bota", "botas"), ("Botas", "botas"), ("Poção de Vida", "pocao_vida"), ("health potion", "pocao_vida"), ("poções", "pocao"), ("poção", "pocao"),
            ("maçã", "fruta"), ("maça", "maca"), ("cota de malha", "cota"), ("capacete", "elmo"), ("moeda", "moeda"),
            ("moedas", "moedas"), ("saco de moedas", "saco_moedas"), ("anéis", "anel"), ("cristais", "cristal"), ("flores", "flor"), ("pães", "pao"),
            ("luva", "luvas"), ("adagas", "adagas"), ("punhal", "adaga"), ("daggers", "adagas"), ("axe", "machado"), ("rubi", "gema"), ("machado de guerra", "machado_grande"),
            ("chama", "fogo"), ("baú do tesouro", "bau"), ("colar", "amuleto"), ("peitoral de couro", "armadura_couro"),
        ] {
            assert_eq!(achar(a, &itens), Some(b), "{a}");
        }
        assert_eq!(achar_com_cor("rubi", &itens), Some(("gema", "vermelho")));
        for x in ["tablet", "", "de"] {
            assert_eq!(achar(x, &itens), None, "{x}");
        }
        let cores = CORES.map(|c| c.0);
        for (a, b) in [("vermelha", "vermelho"), ("Verde Escuro", "verde_escuro"), ("dourada", "dourado"), ("prateada", "prata"), ("azuis", "azul"), ("preta", "preto"), ("ruiva", "ruivo"), ("blue", "azul"), ("clara", "clara")] {
            assert_eq!(achar(a, &cores), Some(b), "{a}");
        }
        assert_eq!(achar("chama", &ESCUDOS.map(|e| e.0)), Some("chama"));
        assert_eq!(parecido("espadda", &itens), Some("espada"));
        assert_eq!(parecido("espada flamejante", &itens), Some("espada"));
        assert_eq!(parecido("tablet", &itens), None);
    }

    #[test]
    fn ingles_vira_a_ordem_do_portugues() {
        let junto = |p: &str| matches!(p, "dark_elf" | "leather_armor" | "battle_axe");
        for (a, b) in [
            ("old wizard with long white beard", "wizard old, com beard white long"),
            ("dark elf assassin", "assassin dark_elf"),
            ("knight in black armor and red cape", "knight, armor black, com cape red"),
            ("female warrior with red hair, leather armor, without helmet", "warrior female, com hair red, leather_armor, sem helmet"),
            ("long-haired barbarian with battle axe", "barbarian haired long, com battle_axe"),
            // Português não muda.
            ("anão guerreiro de barba ruiva", "anão guerreiro de barba ruiva"),
            ("samurai", "samurai"),
            ("mago com cajado e capuz", "mago com cajado e capuz"),
        ] {
            assert_eq!(em_ordem(a, &junto), b, "{a}");
        }
    }

    /// Todo destino existe, e nenhum sinônimo esconde um nome do catálogo.
    #[test]
    fn sinonimos_apontam_para_o_que_existe() {
        let todos: Vec<&str> = ITENS.iter().map(|i| i.0).chain(PECAS.iter().map(|p| p.0)).chain(ARMAS.iter().map(|a| a.0)).chain(ESCUDOS.iter().map(|e| e.0)).chain(CORES.iter().map(|c| c.0)).collect();
        for (de, para) in SINONIMOS {
            for p in *para {
                let (k, c) = p.split_once(':').unwrap_or((p, ""));
                assert!(todos.contains(&k), "{k} não existe");
                assert!(c.is_empty() || CORES.iter().any(|x| x.0 == c), "cor {c} não existe");
            }
            for d in de.split(' ') {
                assert!(d == limpar(d), "{d}: escreva já limpo");
                let mesmo = para.iter().any(|p| p.split(':').next() == Some(d));
                assert!(mesmo || !ITENS.iter().any(|i| i.0 == d) || para.contains(&d), "{d} já é um item");
            }
        }
    }
}
