//! `criar`: do pedido em palavras ao personagem animado e conferido, sem imagem nem modelo 3D.

use crate::args::{lista, numeros};
use crate::cmd::{exige, flag, texto, Saida, TIRE};
use crate::export::{caminho, gravar_json};
use crate::{foto, geradores, lint};
use pf_core::{io, Res};
use pf_volume::Pedido;
use serde_json::{json, Map, Value};
use std::path::PathBuf;

/// Objeto escrito em arquivo, em texto JSON ou direto.
fn objeto(v: &Value, campo: &str) -> Res<Map<String, Value>> {
    let v = match v {
        Value::String(s) if s.trim_start().starts_with('{') => serde_json::from_str(s).map_err(|e| format!("{campo}: {e}"))?,
        Value::String(s) => io::read_json(s)?,
        v => v.clone(),
    };
    v.as_object().cloned().ok_or_else(|| format!("{campo}: esperava um objeto JSON"))
}

/// O que vai na mão: um nome do catálogo, ou o arquivo .json (ou o JSON em texto) de um item descrito em formas, como
/// `item --descreve` o grava. Quem lê recebe o próprio item, e o pedido gravado não depende do arquivo.
pub fn na_mao(v: &Value, campo: &str) -> Res<Value> {
    let v = match v {
        Value::String(s) if s.trim_start().starts_with('{') || s.trim().to_lowercase().ends_with(".json") => Value::Object(objeto(&json!(s.trim()), campo)?),
        v => v.clone(),
    };
    let Some(l) = v.get("itens").and_then(Value::as_array) else { return Ok(v) };
    match l.as_slice() {
        [um] => Ok(um.clone()),
        l => Err(format!("{campo}: o arquivo tem {} itens ({}) e na mão vai um; deixe só ele", l.len(), l.iter().filter_map(|i| i["nome"].as_str()).collect::<Vec<_>>().join(", "))),
    }
}

/// Uma das mãos pronta para o pedido: o que ela leva e, quando veio escrita ("machado flamejante de cabo preto"), as
/// cores e o rastro que o texto deu.
pub fn mao_dita(v: &Value, campo: &str) -> Res<(Value, Vec<(&'static str, String)>, &'static str)> {
    let v = na_mao(v, campo)?;
    let Some(x) = v.as_str().and_then(|t| pf_volume::ler_na_mao(t, campo == "escudo")) else { return Ok((v, vec![], "")) };
    if !x.sobrou.is_empty() {
        let l = pf_volume::adjetivos(&x.leva);
        let mudam = if l.is_empty() { String::new() } else { format!(", e estes adjetivos: {}", l.join(", ")) };
        return Err(format!("{campo}: em '{}' não sei desenhar '{}'. Mudam o desenho cor, material e tema (azul, de ouro, de fogo){mudam}. {}", v.as_str().unwrap_or(""), x.sobrou.join(" "), pf_volume::fora_do_catalogo(campo, &x.leva)));
    }
    Ok((json!(x.leva), x.cores, x.rastro))
}

/// O pedido e o que se soube dele ao ler.
struct Lido {
    d: Pedido,
    /// Palavras da frase que não viraram nada.
    sobrou: Option<Vec<String>>,
    /// Peças com a cor escolhida por quem pediu.
    ditas: Vec<String>,
    /// Peças escritas na frase; None quando a roupa veio peça por peça.
    na_frase: Option<Vec<String>>,
    varios: bool,
    /// O bicho da frase não tem raça própria, e o corpo é o mais parecido.
    parecido: Option<String>,
}

/// O pedido (frase, arquivo ou JSON), com as opções da linha de comando por cima.
fn pedido(p: &Value) -> Res<Lido> {
    let (mut sobrou, mut ditas, mut na_frase, mut de_praxe, mut varios, mut parecido) = (None, None, None, false, false, None);
    let mut m = match p.get("pedido").filter(|v| !v.is_null()) {
        None => Map::new(),
        Some(Value::String(s)) if !s.trim_start().starts_with('{') => {
            if std::path::Path::new(s.trim()).is_file() {
                objeto(&json!(s.trim()), "pedido")?
            } else if s.trim().to_lowercase().ends_with(".json") {
                return Err(format!("pedido: o arquivo '{s}' não existe"));
            } else {
                let f = pf_volume::ler_frase(s);
                if let Some(x) = f.recusa {
                    return Err(format!("pedido: {x}"));
                }
                // Sem saber quem é nem o que veste, sairia um aldeão qualquer com cara de pronto.
                if f.ninguem && !f.sobrou.is_empty() {
                    return Err(format!("pedido: não conheço '{}', e a frase não diz mais nada de como a pessoa é. Descreva a roupa, as cores e o que leva na mão: \"barqueiro de colete marrom, camisa bege, chapéu amarelo e cajado\". Os ofícios e as raças que conheço: criar sem nada", f.sobrou.join(" ")));
                }
                (varios, parecido) = (f.varios, f.parecido);
                na_frase = Some(f.pecas_ditas);
                sobrou = Some(f.sobrou);
                ditas = Some(f.cores_ditas);
                de_praxe = !f.escudo_dito;
                serde_json::to_value(&f.pedido).ok().and_then(|v| v.as_object().cloned()).unwrap_or_default()
            }
        }
        Some(v) => objeto(v, "pedido")?,
    };
    for k in ["nome", "raca", "genero", "altura", "cabecas", "porte", "cabelo", "franja", "barba", "arma", "escudo", "rastro"] {
        if let Some(v) = p.get(k).filter(|v| !v.is_null()) {
            m.insert(k.into(), v.clone());
        }
    }
    // "guerreiro" --arma montante: quem troca a arma troca também o escudo que o ofício punha na outra mão.
    let deu = |k: &str| p.get(k).is_some_and(|v| !v.is_null());
    if de_praxe && deu("arma") && !deu("escudo") {
        m.remove("escudo");
    }
    for k in ["roupa", "sem"] {
        if let Some(v) = p.get(k).filter(|v| !v.is_null()) {
            let l = match v { Value::Array(a) => a.clone(), v => lista(v).map_err(|e| format!("{k}: {e}"))?.into_iter().map(|s| json!(s)).collect() };
            m.insert(k.into(), json!(l));
            if k == "roupa" {
                (ditas, na_frase) = (None, None);
            }
        }
    }
    if let Some(v) = p.get("cores").filter(|v| !v.is_null()) {
        let novas = match v {
            Value::String(s) if !s.trim_start().starts_with('{') => s
                .split(',')
                .map(|t| t.split_once(['=', ':']).map(|(a, b)| (a.trim().to_string(), json!(b.trim()))).ok_or_else(|| format!("cores: esperava papel=cor, veio '{t}'")))
                .collect::<Res<Map<String, Value>>>()?,
            v => objeto(v, "cores")?,
        };
        let c = m.entry("cores").or_insert(json!({}));
        novas.into_iter().for_each(|(k, v)| c[k] = v);
    }
    if let Some(v) = p.get("cabeca").filter(|v| !v.is_null()) {
        let c = m.entry("cabeca").or_insert(json!({}));
        objeto(v, "cabeca")?.into_iter().for_each(|(k, v)| c[k] = v);
    }
    for k in ["arma", "escudo"] {
        let Some(v) = m.get_mut(k) else { continue };
        let (leva, cores, rastro) = mao_dita(v, k)?;
        *v = leva;
        // Cor escrita em --cores ou no pedido vale mais que a do texto da arma.
        if let (false, Some(c)) = (cores.is_empty(), m.entry("cores").or_insert(json!({})).as_object_mut()) {
            cores.into_iter().for_each(|(papel, cor)| { c.entry(papel).or_insert(json!(cor)); });
        }
        if !rastro.is_empty() && m.get("rastro").is_none_or(|r| r == "") {
            m.insert("rastro".into(), json!(rastro));
        }
    }
    let d: Pedido = serde_json::from_value(Value::Object(m)).map_err(|e| format!("pedido: {e}"))?;
    // "Guerreiro com mangual" --arma mangual.json: a palavra que a frase deixou de fora é a arma descrita.
    if let Some(l) = &mut sobrou {
        let nomes: Vec<String> = [&d.arma, &d.escudo].iter().filter_map(|e| e.descrito()).flat_map(|i| pf_volume::limpar_nome(&i.nome).split('_').map(String::from).collect::<Vec<_>>()).collect();
        l.retain(|p: &String| !nomes.contains(&pf_volume::limpar_nome(p)));
    }
    // Roupa escrita peça por peça: toda cor ali foi escolhida.
    let ditas = ditas.unwrap_or_else(|| d.roupa.iter().filter_map(|i| i.nome_e_cor()).filter(|x| !x.1.is_empty()).map(|x| x.0).collect());
    Ok(Lido { d, sobrou, ditas, na_frase, varios, parecido })
}

fn catalogo() -> Value {
    let par = |l: &[(&str, &str)]| l.iter().map(|(n, d)| (n.to_string(), json!(d))).collect::<Map<String, Value>>();
    json!({
        "ok": true,
        "frase": "pixelforce criar \"anão guerreiro de barba ruiva, cota de malha, capa verde e machado\" -o anao",
        "exemplo": "pixelforce criar --raca anao --barba longa --cores \"barba=ruivo,cabelo=ruivo,principal=verde\" --roupa \"cota,cinto,calca,botas,capa:verde\" --arma machado -o anao",
        "oficios": pf_volume::nomes_dos_oficios().0.join(", "),
        "temas": format!("\"mago de gelo\", \"guerreiro das trevas\": {}", pf_volume::nomes_dos_oficios().1.join(", ")),
        "racas": pf_volume::RACAS.iter().map(|r| (r.nome.to_string(), json!(r.sobre))).collect::<Map<String, Value>>(),
        "generos": ["feminino", "masculino"],
        "portes": pf_volume::PORTES,
        "roupa": par(&pf_volume::PECAS),
        "roupa_como_escrever": "peca, peca:cor ou peca:cor:detalhe. A cor é um nome, #rrggbb ou um papel de cores",
        "armas": pf_volume::ARMAS.iter().map(|a| (a.0.to_string(), json!(a.1))).collect::<Map<String, Value>>(),
        "escudos": par(&pf_volume::ESCUDOS),
        "arma_com_adjetivo": format!("\"espada longa\", \"machado flamejante de cabo preto\", \"duas espadas\", \"cajado com caveira\", na frase ou em --arma. Além de cor, material e tema, mudam a forma: {}", pf_volume::adjetivos("espada").join(", ")),
        "arma_fora_da_lista": "item --descreve <a mais parecida> -o arma.json; mude as formas; criar ... --arma arma.json (escudo: --escudo)",
        "papeis_de_cor": {"pele": "ou pelagem, osso, pedra, lata", "claro": "focinho e barriga dos bichos em pé", "cabelo": "", "magia": "cristal do cajado, chama da mão, frasco", "arma": "lâmina ou cabeça da arma; padrão: metal", "guarda": "padrão: detalhe", "cabo": "padrão: o da arma, couro ou madeira", "enfeite": "runas, chamas, espinhos, caveira ou joia da arma", "escudo": "padrão: principal", "aro": "borda do escudo; padrão: metal", "barba": "padrão: a do cabelo", "principal": "roupa de cima, capa, saia, escudo", "secundaria": "calça e forros", "detalhe": "barras, fivelas, guarda da espada", "couro": "botas, cinto, luvas", "metal": "armadura e lâminas", "madeira": "cabos e arco"},
        "cores": pf_volume::CORES.iter().map(|c| (c.0.to_string(), json!(c.1))).collect::<Map<String, Value>>(),
        "cabeca": pf_volume::opcoes_da_cabeca(),
    })
}

pub fn criar(p: &Value) -> Saida {
    let so_catalogo = p.as_object().is_none_or(|m| m.keys().all(|k| k == "saida" || k == "assets"));
    if so_catalogo {
        return Ok((catalogo(), None));
    }
    let pasta = PathBuf::from(exige(p, "saida")?);
    let Lido { mut d, sobrou, ditas, na_frase, varios, parecido } = pedido(p)?;
    if d.nome.is_empty() {
        d.nome = pasta.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    }
    if d.nome.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) {
        return Err(format!("nome: '{}' não serve para nome de arquivo", d.nome));
    }
    let foto = texto(p, "imagem").map(|i| foto::ler(i, crate::cmd::pasta_assets(p).as_deref())).transpose()?;
    if foto.is_some() && d.roupa.is_empty() {
        // Sem roupa no pedido, veste a da raça, para a imagem ter o que pintar.
        d.roupa = pf_volume::roupa_comum(&d);
    }
    let mut da_imagem = foto.as_ref().map(|f| f.pintar(&mut d, &ditas));
    if let (Some(x), Some(na_frase)) = (&mut da_imagem, &na_frase) {
        sem_capa_de_praxe(&mut d, x, na_frase);
    }
    let c = pf_volume::criar(&d)?;
    std::fs::create_dir_all(&pasta).map_err(|e| format!("{}: {e}", pasta.display()))?;
    let (ped, modelo) = (pasta.join("pedido.json"), pasta.join("modelo.json"));
    gravar_json(&ped, &serde_json::to_value(&d).map_err(|e| e.to_string())?)?;
    gravar_json(&modelo, &c.modelo.enxuto()?)?;
    let mut q = json!({"modelo": caminho(&modelo), "saida": caminho(&pasta), "nome": d.nome, "acoes": c.acoes});
    for k in ["acoes", "direcoes", "inclinacao", "luz", "giratoria", "exagero", "quadros", "assets"] {
        if let Some(v) = p.get(k).filter(|v| !v.is_null()) {
            q[k] = v.clone();
        }
    }
    if texto(p, "acoes") == Some("auto") {
        q["acoes"] = json!(c.acoes);
    }
    if flag(p, "so_ficha") {
        let mut v = json!({"ok": true, "nome": d.nome, "pedido": caminho(&ped), "modelo": caminho(&modelo), "acoes_sugeridas": c.acoes});
        dizer_o_que_entendi(&mut v, &d, sobrou)?;
        if let Some(x) = da_imagem {
            v["da_imagem"] = x;
        }
        return Ok((v, None));
    }
    if let Some(v) = q.get("luz") {
        numeros(v, &["az", "el", "forca"]).map_err(|e| format!("luz: {e}"))?;
    }
    // Ficha para o `demo` refazer tudo daqui.
    gravar_json(&pasta.join("character.json"), &json!({"nome": d.nome, "tipo": "volume", "modelo": "modelo.json", "acoes": q["acoes"]}))?;
    let (alt, n) = (d.altura, c.cabecas);
    let cresce = |k: f32| format!("altura {:.0}, ou cabecas {:.1} (agora {n:.1}) para uma cabeça maior no mesmo corpo", ((if alt > 0.0 { alt } else { pf_volume::altura_da_raca(&d.raca) }) * k).ceil(), (n / k).max(1.7));
    let (mut v, png) = geradores::volume_com(&q, Some(&geradores::Quem { cresce: &cresce, arma: d.arma.como() }))?;
    v["pedido"] = json!(caminho(&ped));
    v["modelo"] = json!(caminho(&modelo));
    dizer_o_que_entendi(&mut v, &d, sobrou)?;
    if varios {
        lint::avisar(&mut v, crate::cmd::UM_SO.to_string());
    }
    if let Some(x) = parecido {
        lint::avisar(&mut v, format!("{x}. Se não serve, troque o bicho ou traga um modelo 3D"));
    }
    if let (Some(f), Some(mut x)) = (foto, da_imagem) {
        let (s, pal) = io::load_png(pasta.join(format!("{}_frente.png", d.nome)))?;
        x["comparar"] = json!(f.comparar(&pasta.join("previas").join(format!("{}_imagem.png", d.nome)), &s, &pal)?);
        x["confira"] = json!("abra 'comparar': a imagem ao lado do sprite. Cor errada se troca com --cores peca=#rrggbb; peça que faltou entra na frase");
        v["da_imagem"] = x;
    }
    Ok((v, png))
}

/// Capa que veio com o ofício e não aparece na imagem sai: quem está ali não usa uma.
fn sem_capa_de_praxe(d: &mut Pedido, x: &mut Value, na_frase: &[String]) {
    let Some(l) = x["sem_cor_na_imagem"].as_array().cloned() else { return };
    let (fora, ficam): (Vec<Value>, Vec<Value>) = l.into_iter().partition(|p| p.as_str().is_some_and(|p| matches!(p, "capa" | "capa_curta") && !na_frase.iter().any(|q| q == p)));
    if fora.is_empty() {
        return;
    }
    d.roupa.retain(|i| i.nome_e_cor().is_none_or(|(n, _)| !fora.iter().any(|f| *f == json!(n))));
    x["tirei"] = json!({"pecas": fora, "motivo": "vem com o ofício e a imagem não mostra. Se ele usa, escreva na frase com a cor"});
    if ficam.is_empty() { x.as_object_mut().map(|m| m.remove("sem_cor_na_imagem")); } else { x["sem_cor_na_imagem"] = json!(ficam); }
}

/// Pedido em frase: mostra o que foi entendido e o que ficou de fora.
fn dizer_o_que_entendi(v: &mut Value, d: &Pedido, sobrou: Option<Vec<String>>) -> Res<()> {
    let Some(l) = sobrou else { return Ok(()) };
    let mut e = serde_json::to_value(d).map_err(|e| e.to_string())?;
    if let Some(m) = e.as_object_mut() {
        m.retain(|_, x| !(x == "" || *x == json!(0.0) || *x == json!([]) || *x == json!({})));
        if serde_json::to_value(&d.cabeca).ok() == serde_json::to_value(pf_volume::Cabeca3D::default()).ok() {
            m.remove("cabeca");
        }
    }
    v["entendi"] = e;
    if !l.is_empty() {
        v["nao_entendi"] = json!(l);
        lint::faltou(v, format!("fora do desenho: {}. Roupa, arma ou cor: troque por um nome do catálogo (rode criar sem nada). Arma ou escudo que não está nele: item --descreve com o nome da mais parecida e -o arma.json, mude as formas e passe --arma arma.json (ou --escudo). Detalhe próprio: acrescente a forma no modelo.json e use volume. {TIRE}", l.join(", ")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capa_que_a_imagem_nao_mostra_sai() {
        let faz = |frase: &str| {
            let mut l = pedido(&json!({"pedido": frase})).unwrap();
            let mut x = json!({"sem_cor_na_imagem": ["capa", "calca"]});
            sem_capa_de_praxe(&mut l.d, &mut x, l.na_frase.as_deref().unwrap_or(&[]));
            (l.d.roupa.iter().any(|i| i.nome_e_cor().is_some_and(|n| n.0 == "capa")), x["sem_cor_na_imagem"].clone(), x["tirei"]["pecas"].clone())
        };
        assert_eq!(faz("cavaleiro"), (false, json!(["calca"]), json!(["capa"])));
        assert_eq!(faz("cavaleiro de capa azul"), (true, json!(["capa", "calca"]), Value::Null));
    }

    #[test]
    fn trocar_a_arma_troca_o_escudo_de_praxe() {
        let maos = |v: Value| { let d = pedido(&v).unwrap().d; (d.arma.to_string(), d.escudo.to_string()) };
        let (arma, escudo) = maos(json!({"pedido": "guerreiro"}));
        assert!(!arma.is_empty() && !escudo.is_empty(), "guerreiro vem de {arma} e {escudo}");
        assert_eq!(maos(json!({"pedido": "guerreiro", "arma": "montante"})), ("montante".into(), String::new()));
        // O escudo que está na frase ou nas opções fica.
        assert_eq!(maos(json!({"pedido": "guerreiro com escudo redondo", "arma": "machado"})), ("machado".into(), "redondo".into()));
        assert_eq!(maos(json!({"pedido": "guerreiro", "arma": "lanca", "escudo": "torre"})), ("lanca".into(), "torre".into()));
    }
}
