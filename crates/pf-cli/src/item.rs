//! `item`: ícones de inventário a partir de nomes ou de formas descritas em JSON, todos com a mesma luz, o mesmo
//! contorno e a mesma paleta.

use crate::args::{lista, numeros};
use crate::cmd::{exige, inteiro, radical, texto, Saida};
use crate::export::{self, caminho, gravar_json};
use crate::lint;
use pf_core::{io, Anim, Frame, Res, Sprite};
use pf_volume::{Item, ItemDescrito, ItemOpt, Pedir};
use serde_json::{json, Map, Value};
use std::path::PathBuf;

fn catalogo() -> Value {
    let mut g: Map<String, Value> = Map::new();
    for (n, grupo, d) in pf_volume::ITENS {
        g.entry(grupo).or_insert(json!({}))[n] = json!(d);
    }
    json!({
        "ok": true,
        "exemplo": "pixelforce item \"espada,pocao:vermelho,pocao:azul,chave,gema:verde\" --tamanho 32 -o icones",
        "como_escrever": "em palavras (\"anel de ouro\", \"espada flamejante\", \"poção verde\") ou nome:cor:detalhe, em que a cor é um nome da lista cores ou #rrggbb",
        "fora_do_catalogo": "item --descreve espada mostra uma receita em JSON; mude as formas e desenhe com item --modelo meu.json -o pasta. Arma e escudo descritos assim também vão à mão: criar ... --arma meu.json",
        "na_mao": pf_volume::NA_MAO,
        "formas": pf_volume::CAMPOS.iter().map(|c| (c.0.to_string(), json!(c.2))).collect::<Map<String, Value>>(),
        "itens": g,
        "cores": pf_volume::CORES.iter().map(|c| (c.0.to_string(), json!(c.1))).collect::<Map<String, Value>>(),
    })
}

/// "nome:cor:detalhe", {"peca": nome, "cor": ...} ou a descrição em formas.
fn pedir(v: &Value) -> Res<Pedir> {
    let nome = v.get("nome").or(v.get("peca")).and_then(Value::as_str).unwrap_or("sem nome").to_string();
    if v.get("formas").is_some() {
        return serde_json::from_value::<ItemDescrito>(v.clone()).map(Pedir::Descrito).map_err(|e| format!("item '{nome}': {e}"));
    }
    match v {
        Value::String(s) => Ok(Item::ler(s).into()),
        v => serde_json::from_value::<Item>(v.clone()).map(Pedir::Nome).map_err(|_| format!("item '{nome}': use \"nome:cor:detalhe\", {{\"peca\", \"cor\", \"detalhe\"}} ou {{\"nome\", \"formas\"}}")),
    }
}

/// "Escudo e poção" são dois itens; "arco e flecha" é um só, e "elmo de ouro e prata" também.
pub fn separar(s: &str) -> Vec<String> {
    let catalogo = pf_volume::ITENS.map(|i| i.0);
    let l: Vec<&str> = s.split(" e ").map(str::trim).filter(|x| !x.is_empty()).collect();
    let so_material = |x: &&str| pf_volume::CORES.iter().any(|c| c.0 == pf_volume::limpar_nome(x));
    let do_mesmo = l.iter().skip(1).any(so_material) && !l.first().is_some_and(so_material);
    if l.len() > 1 && !s.contains(':') && !do_mesmo && pf_volume::achar_nome(s, &catalogo).is_none() && l.iter().all(|x| pf_volume::entender_item(x).is_some()) {
        return l.into_iter().map(String::from).collect();
    }
    vec![s.into()]
}

pub fn item(p: &Value) -> Saida {
    let tem = |k: &str| p.get(k).filter(|v| !v.is_null());
    let mut o = ItemOpt::default();
    if let Some(t) = inteiro(p, "tamanho", 12, 256)? {
        o.tamanho = t;
    }
    if let Some(q) = tem("descreve") {
        let l: Vec<ItemDescrito> = lista(q).map_err(|e| format!("descreve: {e}"))?.iter().map(|s| pf_volume::descrever(&Item::ler(s), o.tamanho)).collect::<Res<_>>()?;
        let v = json!({"itens": l});
        if let Some(s) = texto(p, "saida") {
            gravar_json(std::path::Path::new(s), &v)?;
            return Ok((json!({"ok": true, "arquivo": s, "proximo": format!("mude as formas e rode: pixelforce item --modelo {s} -o pasta{}", if l.iter().any(|i| i.na_mao.is_some()) { format!(". Na mão de um personagem: pixelforce criar \"...\" --arma {s} -o pasta (escudo: --escudo)") } else { String::new() })}), None));
        }
        return Ok((json!({"ok": true, "itens": l, "proximo": "salve em um .json, mude as formas e rode: pixelforce item --modelo arquivo.json -o pasta"}), None));
    }
    let mut l: Vec<Pedir> = match tem("itens") {
        None => vec![],
        Some(Value::Array(a)) => a.iter().map(pedir).collect::<Res<_>>()?,
        Some(q) => lista(q).map_err(|e| format!("itens: {e}"))?.iter().flat_map(|s| separar(s)).map(|s| Item::ler(&s).into()).collect(),
    };
    if let Some(m) = tem("modelo") {
        // Caminho de um .json ou o próprio conteúdo: um item, uma lista ou {"itens": [...]}.
        let v = match m {
            Value::String(s) if !s.trim_start().starts_with(['{', '[']) => serde_json::from_str(&std::fs::read_to_string(s).map_err(|e| format!("{s}: {e}"))?).map_err(|e| format!("{s}: {e}"))?,
            Value::String(s) => serde_json::from_str(s).map_err(|e| format!("modelo: {e}"))?,
            v => v.clone(),
        };
        match v.get("itens").unwrap_or(&v) {
            Value::Array(a) => a.iter().try_for_each(|x| pedir(x).map(|x| l.push(x)))?,
            x => l.push(pedir(x)?),
        }
    }
    if l.is_empty() {
        return Ok((catalogo(), None));
    }
    let pasta = PathBuf::from(exige(p, "saida")?);
    if let Some(v) = tem("luz") {
        let n = numeros(v, &["az", "el", "forca"]).map_err(|e| format!("luz: {e}"))?;
        o.luz.az = n[0].unwrap_or(o.luz.az);
        o.luz.el = n[1].unwrap_or(o.luz.el);
    }
    let nome = texto(p, "nome").map(String::from).unwrap_or_else(|| {
        let r = radical(&pasta);
        if ["item", "iten", "icone"].iter().any(|k| r.to_lowercase().contains(k)) { r } else { format!("{r}_itens") }
    });
    let (icones, pal) = pf_volume::itens(&l, &o)?;
    let t = o.tamanho;
    // O nome do arquivo leva a cor pedida; repetido, ganha número: "pocao_azul", "pocao_azul_2"...
    let mut nomes: Vec<String> = vec![];
    for i in &l {
        let base = Some(pf_volume::limpo(&i.arquivo())).filter(|n| !n.is_empty()).unwrap_or_else(|| "item".into());
        let mut n = base.clone();
        let mut k = 2;
        while nomes.contains(&n) {
            n = format!("{base}_{k}");
            k += 1;
        }
        nomes.push(n);
    }
    let col = inteiro(p, "colunas", 1, 64)?.unwrap_or_else(|| (icones.len() as f32).sqrt().ceil() as usize).min(icones.len());
    let mut folha = Sprite::new(col * t, icones.len().div_ceil(col) * t);
    let mut frames = Map::new();
    for (k, (i, n)) in icones.iter().zip(&nomes).enumerate() {
        let (x, y) = (k % col * t, k / col * t);
        folha.blit(&i.sprite, x as i32, y as i32);
        io::save_png(pasta.join("icones").join(format!("{n}.png")), &i.sprite, &pal)?;
        frames.insert(n.clone(), json!({"frame": {"x": x, "y": y, "w": t, "h": t}}));
    }
    let (png, js) = (pasta.join(format!("{nome}.png")), pasta.join(format!("{nome}.json")));
    io::save_png(&png, &folha, &pal)?;
    gravar_json(&js, &json!({"frames": frames, "meta": {"app": "pixelforce", "image": format!("{nome}.png"), "size": {"w": folha.w, "h": folha.h}, "tile": t}}))?;
    let mut falhas = vec![];
    for (i, n) in icones.iter().zip(&nomes).filter(|x| !x.0.defeitos.is_empty()) {
        falhas.push(json!({"acao": n, "erro": format!("não se lê em {t} px: {}. {}", i.defeitos.join("; "), i.serve.map_or("Troque por outro item".into(), |s| format!("Use tamanho {s} ou maior")))}));
    }
    let mut medidas: Vec<(String, Vec<lint::Regra>)> = icones.iter().zip(&nomes).map(|(i, n)| (n.clone(), lint::icone(&i.sprite, &pal))).collect();
    // A folha inteira só responde pelas cores: o desenho de cada ícone já foi medido.
    medidas.push(("folha".into(), lint::estatico(&folha, &pal).into_iter().filter(|r| ["qtde_cores", "cores_fora_da_paleta", "nao_nativo"].contains(&r.id())).collect()));
    let mut v = json!({"ok": true, "folha": caminho(&png), "json": caminho(&js), "pasta_icones": caminho(&pasta.join("icones")), "tamanho": t, "itens": nomes, "cores": pal.len(), "falhas": falhas});
    // Palavra que não mudou o desenho: quem pediu precisa saber que ela ficou de fora.
    let fora: Vec<String> = l.iter().filter_map(|i| match i { Pedir::Nome(i) => i.nome_e_cor().map(|x| x.0), _ => None }).filter_map(|n| pf_volume::entender_item(&n).filter(|x| !x.sobrou.is_empty()).map(|x| format!("{} (em '{n}')", x.sobrou.join(" ")))).collect();
    lint::veredito(&mut v, &medidas);
    if !fora.is_empty() {
        lint::faltou(&mut v, format!("fora do desenho: {}. Diga em cor ou material (nome:cor:detalhe), ou descreva o item em formas com --modelo. {}", fora.join(", "), crate::cmd::TIRE));
        v["nao_entendi"] = json!(fora);
    }
    let linhas: Vec<Anim> = icones.chunks(8).map(|c| Anim { name: String::new(), frames: c.iter().map(|i| Frame { sprite: i.sprite.clone(), ms: 100 }).collect(), looped: false, events: vec![], pivot: (0, 0), speed_px_s: 0.0, source: String::new() }).collect();
    Ok((v, export::conferencia(&linhas, &pal, 1200, true, &|i, q| nomes[i * 8 + q].clone())))
}
