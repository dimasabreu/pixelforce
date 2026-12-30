//! `mapa`: mapa visto de cima, composto sozinho ou descrito em texto, pronto para o Tiled e para o motor do jogo.

use crate::cmd::{exige, inteiro, texto, Saida};
use crate::export::{self, caminho, gravar, gravar_json};
use crate::geradores::{objeto, semente};
use crate::lint::{self, Regra};
use pf_core::{io, Anim, Frame, Palette, Rect, Res, Sprite};
use pf_map::{Arte, Mapa, Modelo, Pedido, Pronto, LACO_MS};
use rayon::prelude::*;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// Maior pedaço do mapa que vai para o GIF e para a prévia.
const JANELA: (usize, usize) = (1408, 960);

fn catalogo() -> Value {
    let nomes = |l: &[(&'static str, &'static str)]| l.iter().map(|(n, d)| (n.to_string(), json!(d))).collect::<Map<String, Value>>();
    let letras = |m: bool| pf_map::letras(m).iter().map(|l| (l.0.to_string(), json!(l.1))).collect::<Map<String, Value>>();
    json!({
        "ok": true,
        "exemplo": "pixelforce mapa floresta --com rio,ponte,plato,ruinas -o mapas",
        "outros_exemplos": ["pixelforce mapa \"vila à noite, com lago, sem feira\" -o mapas", "pixelforce mapa masmorra --hora noite -o mapas"],
        "como_editar": "todo mapa sai com <nome>.mapa.json. Mude letras, objetos e pontos e refaça: pixelforce mapa --modelo mapas/mapa_floresta.mapa.json -o mapas",
        "so_objetos": "pixelforce mapa campo --objetos \"carvalho,casa,poço\" -o objetos (ou --objetos tudo)",
        "biomas": pf_map::biomas().iter().map(|(n, d)| json!({"nome": n, "descricao": d})).collect::<Vec<_>>(),
        "elementos": nomes(pf_map::elementos(false)),
        "elementos_masmorra": nomes(pf_map::elementos(true)),
        "letras": letras(false),
        "letras_masmorra": letras(true),
        "objetos": pf_map::familias().into_iter().map(|(n, v)| (n.to_string(), json!(v))).collect::<Map<String, Value>>(),
        "como_ler_objetos": "nome e número de variantes: \"carvalho\" varia sozinho, \"carvalho_b\" escolhe a segunda. x e y são o meio da base, em tiles: x 5, y 3 pisa na letra da coluna 5, linha 3 (contadas de 0)",
        "exemplo_modelo": serde_json::from_str::<Value>(pf_map::EXEMPLO).unwrap_or_default(),
    })
}

fn tile(p: &Value) -> Res<Option<usize>> {
    match inteiro(p, "tile", 1, 512)? {
        Some(t) if !pf_map::TILES.contains(&t) => Err(format!("tile {t}: use 16, 24, 32 ou 48 (48 combina com personagem de 110 px; 32, com o de 73 a 80; 16, com o de 37 a 40)")),
        t => Ok(t),
    }
}

/// Nome que vira arquivo: sem pasta nem caractere que o sistema recuse.
fn nome_de(p: &Value, padrao: String) -> Res<String> {
    let n = texto(p, "nome").map_or(padrao, String::from);
    if n.trim().is_empty() || n.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) {
        return Err(format!("nome '{n}': use só o nome dos arquivos, sem pasta (a pasta vai em saida)"));
    }
    Ok(n)
}

/// O modelo: caminho de um .json, o JSON em texto ou o próprio objeto.
fn ler_modelo(v: &Value) -> Res<Modelo> {
    match v {
        Value::String(s) if !s.trim_start().starts_with('{') => Modelo::ler(&std::fs::read_to_string(s).map_err(|e| format!("modelo {s}: {e}"))?).map_err(|e| format!("{s}: {e}")),
        Value::String(s) => Modelo::ler(s),
        v => Modelo::ler(&format!("{v:#}")),
    }
}

/// O mapa de uma ficha ou de um modelo gravado, já montado. `None`: o arquivo é de outra coisa.
pub fn pronto(arq: &Path, v: &Value) -> Res<Option<Pronto>> {
    let pf = &v["pixelforce"];
    let modelo = if v["desenho"].is_array() { Some(arq.to_path_buf()) } else { pf["modelo"].as_str().filter(|_| pf["tipo"] == "mapa").map(|m| arq.with_file_name(m)) };
    modelo.map(|m| ler_modelo(&json!(caminho(&m))).and_then(|m| pf_map::refazer(&m))).transpose()
}

pub fn mapa(p: &Value) -> Saida {
    let tem = |k: &str| p.get(k).is_some_and(|v| !v.is_null());
    if p.as_object().is_none_or(|m| m.values().all(Value::is_null)) {
        return Ok((catalogo(), None));
    }
    if let Some(l) = texto(p, "objetos") {
        return objetos(p, l);
    }
    if let Some(v) = p.get("modelo").filter(|v| !v.is_null()) {
        if let Some(k) = ["largura", "altura", "com", "sem"].iter().find(|k| tem(k)) {
            return Err(format!("{k} não vale com modelo: o tamanho e o que entra saem do desenho. Mude o .mapa.json"));
        }
        let mut m = ler_modelo(v)?;
        if let Some(b) = texto(p, "bioma") {
            m.bioma = pf_map::bioma(b)?.into();
        }
        m.tile = tile(p)?.unwrap_or(m.tile);
        if tem("semente") {
            m.semente = semente(p)?;
        }
        if let Some(h) = texto(p, "hora") {
            m.hora = if h == "dia" { String::new() } else { h.into() };
        }
        // Refeito, guarda o nome do arquivo de onde veio.
        let veio = v.as_str().filter(|s| !s.trim_start().starts_with('{')).and_then(|s| Path::new(s).file_name()?.to_str()?.split('.').next().map(String::from));
        let nome = nome_de(p, veio.unwrap_or(format!("mapa_{}", m.bioma)))?;
        return sair(&PathBuf::from(exige(p, "saida")?), &nome, pf_map::refazer(&m)?);
    }
    // Uma palavra é o bioma; mais de uma, a descrição do mapa.
    let dito = texto(p, "bioma").unwrap_or("");
    let frase = if dito.split_whitespace().count() > 1 { pf_map::ler_frase_de_mapa(dito).unwrap_or_default() } else { Default::default() };
    let bioma = if frase.bioma.is_empty() { pf_map::bioma(dito)? } else { frase.bioma };
    let r = pf_map::receita(bioma);
    let pasta = PathBuf::from(exige(p, "saida")?);
    let lista = |k: &str| texto(p, k).map(|t| pf_map::lista(t, r)).transpose();
    let (com, sem) = (lista("com")?, lista("sem")?);
    // Em 'sem', o objeto pelo nome tira só ele: a praça fica, sem a fonte.
    let ficam = |v: &pf_map::Escolha, t: &str| v.elementos.iter().copied().filter(|e| t.split([',', ';']).any(|n| pf_map::lista(n, r).is_ok_and(|q| q.objetos.is_empty() && q.elementos.contains(e)))).collect::<Vec<_>>();
    let pedido = Pedido {
        bioma,
        tile: tile(p)?.unwrap_or(pf_map::TILE),
        w: inteiro(p, "largura", 8, 200)?.unwrap_or(frase.tamanho.map_or(44, |t| t.0)),
        h: inteiro(p, "altura", 8, 200)?.unwrap_or(frase.tamanho.map_or(30, |t| t.1)),
        semente: semente(p)?,
        hora: texto(p, "hora").map_or(frase.hora, String::from).replace("dia", ""),
        quer: com.as_ref().map_or(frase.quer, |c| c.objetos.clone()),
        vem: com.as_ref().map_or(frase.vem, |c| c.vem.clone()),
        tira: sem.as_ref().map_or(frase.tira, |c| c.objetos.clone()),
        com: com.map(|c| c.elementos).or(Some(frase.com).filter(|c| !c.is_empty())),
        sem: sem.map_or(frase.sem, |c| ficam(&c, texto(p, "sem").unwrap_or(""))),
    };
    let nome = nome_de(p, format!("mapa_{bioma}{}{}", if pedido.hora.is_empty() { "" } else { "_" }, pedido.hora))?;
    let q = pf_map::automatico(&pedido)?;
    // O que foi pedido pelo nome, e onde ficou: quem confere olha direto ali.
    let onde: Map<String, Value> = pedido.quer.iter().map(|n| (n.to_string(), json!(q.mapa.modelo.objetos.iter().filter(|o| pf_map::serve_de(&o.nome, n)).map(|o| json!({"x": o.x, "y": o.y})).collect::<Vec<_>>()))).collect();
    let sem_lugar = q.sem_lugar.clone();
    let (mut v, png) = sair(&pasta, &nome, q)?;
    if !onde.is_empty() {
        v["pediu"] = json!(onde);
    }
    if !sem_lugar.is_empty() {
        let l: Vec<String> = sem_lugar.iter().map(|(n, k)| if *k > 1 { format!("mais {k} {n}") } else { n.clone() }).collect();
        lint::faltou(&mut v, format!("não achei lugar para {}: aumente o mapa (--largura, --altura), ou ponha você em \"objetos\", no {nome}.mapa.json ({{\"nome\": \"{}\", \"x\": 10, \"y\": 8}}), e refaça com --modelo", l.join(", "), sem_lugar[0].0));
    }
    if !frase.sobrou.is_empty() {
        lint::faltou(&mut v, format!("fora do desenho: {}. Rode mapa sem nada para ver os biomas, as horas e o que cada um leva (--com, --sem). {}", frase.sobrou.join(", "), crate::cmd::TIRE));
        v["nao_entendi"] = json!(frase.sobrou);
    }
    Ok((v, png))
}

/// PNG de cada quadro de cada objeto. Devolve a pasta, contada da saída.
fn gravar_objetos(pasta: &Path, artes: &[Arte], pal: &Palette, sub: &str) -> Res<String> {
    let pngs: Vec<(String, Vec<u8>)> = artes.par_iter().flat_map_iter(pf_map::arquivos).map(|(n, s)| Ok((n, io::encode_indexed(s, pal)?))).collect::<Res<_>>()?;
    // Outro mapa da mesma pasta já usa um destes nomes com outra arte (bioma ou tile diferente): este ganha a sua.
    let ocupado = pngs.iter().any(|(n, b)| std::fs::read(pasta.join("objetos").join(n)).is_ok_and(|x| x != *b));
    let dir = if ocupado { format!("objetos/{sub}") } else { "objetos".to_string() };
    pngs.iter().try_for_each(|(n, b)| gravar(&pasta.join(&dir).join(n), b))?;
    Ok(dir)
}

/// Canto do pedaço de `w`×`h` pixels em que mais coisa se mexe: é ele que vai para o GIF quando o mapa é grande.
fn janela(m: &Mapa, img: &Sprite, w: usize, h: usize) -> Rect {
    let t = m.tileset.tile;
    let (cols, lins) = (img.w / t, img.h / t);
    let (jw, jh) = ((w / t).min(cols), (h / t).min(lins));
    let outro = m.quadro(LACO_MS / 2);
    // Soma prefixada dos pixels que mudam, por tile.
    let mut s = vec![0usize; (cols + 1) * (lins + 1)];
    for y in 0..lins {
        for x in 0..cols {
            let n = (0..t).map(|j| { let i = (y * t + j) * img.w + x * t; img.px[i..i + t].iter().zip(&outro.px[i..i + t]).filter(|q| q.0 != q.1).count() }).sum::<usize>();
            s[(y + 1) * (cols + 1) + x + 1] = n + s[y * (cols + 1) + x + 1] + s[(y + 1) * (cols + 1) + x] - s[y * (cols + 1) + x];
        }
    }
    let soma = |x: usize, y: usize| s[(y + jh) * (cols + 1) + x + jw] + s[y * (cols + 1) + x] - s[y * (cols + 1) + x + jw] - s[(y + jh) * (cols + 1) + x];
    let meio = |x: usize, y: usize| (2 * x + jw).abs_diff(cols) + (2 * y + jh).abs_diff(lins);
    let (x, y) = (0..=lins - jh).flat_map(|y| (0..=cols - jw).map(move |x| (x, y))).max_by_key(|&(x, y)| (soma(x, y), std::cmp::Reverse(meio(x, y)))).unwrap_or((0, 0));
    Rect { x0: (x * t) as i32, y0: (y * t) as i32, x1: ((x + jw) * t) as i32, y1: ((y + jh) * t) as i32 }
}

/// O lint de cada objeto. Só conta quem reprova: aviso leve em arte do catálogo não é coisa que quem pediu possa mudar.
fn medir(artes: &[Arte], pal: &Palette) -> Vec<(String, Vec<Regra>)> {
    artes.par_iter().map(|a| (a.nome.clone(), lint::estatico(&a.quadros[0], pal))).filter(|m| lint::nota(&m.1) < 70).collect()
}

/// Grava tudo o que um mapa entrega e dá o veredito.
fn sair(pasta: &Path, nome: &str, q: Pronto) -> Saida {
    // A hora só muda o mapa desenhado: tiles e objetos saem na cor do dia, e o .tmj leva o banho e as luzes.
    let (m, pal, pal_do_mapa) = (&q.mapa, &q.mapa.tileset.palette, q.mapa.paleta());
    let (t, bioma) = (m.tileset.tile, m.receita.nome);
    let arq = |fim: &str| format!("{nome}{fim}");
    io::save_png(pasta.join(arq("_tileset.png")), &m.tileset.atlas, pal)?;
    let dir = gravar_objetos(pasta, &m.artes, pal, &format!("{bioma}_{t}"))?;
    gravar_json(&pasta.join(arq(".tmj")), &pf_map::tiled(m, &arq("_tileset.png"), &dir))?;
    gravar(&pasta.join(arq(".mapa.json")), m.modelo.texto().as_bytes())?;

    let anim = |frames: Vec<Frame>| Anim { name: nome.into(), looped: true, events: vec![], pivot: (0, 0), speed_px_s: 0.0, source: "mapa gerado por pf-map".into(), frames };
    let ficha = json!({"tipo": "mapa", "tiled": arq(".tmj"), "modelo": arq(".mapa.json"), "tileset": arq("_tileset.png"), "gif": format!("gifs/{nome}.gif"), "tile": t, "largura": m.planta.w, "altura": m.planta.h, "bioma": bioma, "semente": m.modelo.semente});
    let folha = export::gravar_folha(pasta, nome, &[anim(vec![Frame { sprite: q.img.clone(), ms: LACO_MS }])], pal_do_mapa, objeto(ficha))?;
    let r = janela(m, &q.img, JANELA.0, JANELA.1);
    let ms = LACO_MS / 8;
    let gif = pasta.join("gifs").join(arq(".gif"));
    export::gravar_gif(&gif, &anim((0..8).map(|k| Frame { sprite: m.quadro(k * ms).crop(r), ms }).collect()), pal_do_mapa)?;

    let mut terrenos: Vec<&str> = m.tileset.tiles.iter().filter(|i| i.mascara.is_some()).map(|i| i.terreno.as_str()).collect();
    terrenos.sort_unstable();
    terrenos.dedup();
    let modelo = caminho(&pasta.join(arq(".mapa.json")));
    let mut v = json!({
        "ok": true, "imagem": folha["sheet"], "modelo": modelo, "tiled": caminho(&pasta.join(arq(".tmj"))), "tileset": caminho(&pasta.join(arq("_tileset.png"))), "pasta_objetos": caminho(&pasta.join(&dir)),
        "gif": caminho(&gif), "json": folha["json"], "bioma": bioma, "tile": t, "largura": m.planta.w, "altura": m.planta.h, "semente": m.modelo.semente, "elementos": q.elementos,
        "pontos": m.modelo.pontos.iter().map(|p| json!({"nome": p.nome, "x": p.x, "y": p.y})).collect::<Vec<_>>(),
        "terrenos": terrenos, "camadas": m.camadas.iter().map(|c| c.nome).collect::<Vec<_>>(), "objetos": m.objetos.len(), "cores": pal.len(),
        "proximo": format!("para mudar o mapa, edite {modelo} e rode: pixelforce mapa --modelo {modelo} -o {}", caminho(pasta)),
    });
    if let Some(c) = &m.clima {
        v["hora"] = json!(m.modelo.hora);
        v["luzes"] = json!(c.luzes.len());
    }
    if !m.planta.avisos.is_empty() {
        v["avisos"] = json!(m.planta.avisos);
    }
    lint::veredito(&mut v, &medir(&m.artes, pal));
    let conserto = q.conserto();
    if !conserto.is_empty() {
        v["aprovado"] = json!(false);
        v["conserto"] = json!(conserto.into_iter().map(|c| json!(c)).chain(v["conserto"].as_array().cloned().unwrap_or_default()).collect::<Vec<_>>());
    }
    Ok((v, export::previa(&q.img.crop(r), pal_do_mapa, 1400)))
}

/// Só os objetos: um PNG por quadro, a folha com todos e o .json com recorte, pivô e base sólida de cada um.
fn objetos(p: &Value, lista: &str) -> Saida {
    if let Some(k) = ["modelo", "largura", "altura", "com", "sem", "semente", "hora"].iter().find(|k| p.get(**k).is_some_and(|v| !v.is_null())) {
        return Err(format!("{k} não vale com objetos: eles saem soltos, sem mapa. Use só bioma, tile, nome e saida"));
    }
    let bioma = pf_map::bioma(texto(p, "bioma").unwrap_or(""))?;
    let t = tile(p)?.unwrap_or(pf_map::TILE);
    let (pal, artes) = pf_map::soltos(bioma, t, lista)?;
    if artes.is_empty() {
        return Err("objetos: diga os nomes separados por vírgula (\"carvalho, poço\") ou tudo. Sem parâmetros, mapa lista o catálogo".into());
    }
    let pasta = PathBuf::from(exige(p, "saida")?);
    let nome = nome_de(p, format!("objetos_{bioma}"))?;
    let dir = gravar_objetos(&pasta, &artes, &pal, &format!("{bioma}_{t}"))?;
    // Em fileiras, uma linha nova para cada animado: os quadros dele ficam lado a lado.
    let largo = artes.iter().map(|a| a.quadros[0].w * a.quadros.len()).max().unwrap_or(1).max(t * 24);
    let (mut x, mut y, mut alt, mut postos) = (0, 0, 0, vec![]);
    for a in &artes {
        let (w, h) = (a.quadros[0].w * a.quadros.len(), a.quadros[0].h);
        if x > 0 && x + w > largo {
            (x, y, alt) = (0, y + alt + 2, 0);
        }
        postos.push((x, y));
        (x, alt) = (x + w + 2, alt.max(h));
    }
    let mut folha = Sprite::new(largo, y + alt);
    let mut frames = Map::new();
    for (a, (x, y)) in artes.iter().zip(postos) {
        let (w, h) = (a.quadros[0].w, a.quadros[0].h);
        for (k, (arq, s)) in pf_map::arquivos(a).into_iter().enumerate() {
            folha.blit(s, (x + k * w) as i32, y as i32);
            frames.insert(arq.trim_end_matches(".png").into(), json!({
                "frame": {"x": x + k * w, "y": y, "w": w, "h": h}, "duration": a.ms, "pivo": {"x": a.pivo.0, "y": a.pivo.1},
                "solido": a.base.iter().map(|r| json!({"x": r.x0, "y": r.y0, "w": r.w(), "h": r.h()})).collect::<Vec<_>>(),
            }));
        }
    }
    let (png, js) = (pasta.join(format!("{nome}.png")), pasta.join(format!("{nome}.json")));
    io::save_png(&png, &folha, &pal)?;
    gravar_json(&js, &json!({"frames": frames, "meta": {"app": "pixelforce", "image": format!("{nome}.png"), "size": {"w": folha.w, "h": folha.h}, "tile": t}, "palette": pal.to_json()}))?;
    let mut v = json!({"ok": true, "folha": caminho(&png), "json": caminho(&js), "pasta_objetos": caminho(&pasta.join(dir)), "bioma": bioma, "tile": t, "objetos": artes.iter().map(|a| a.nome.clone()).collect::<Vec<_>>(), "cores": pal.len()});
    lint::veredito(&mut v, &medir(&artes, &pal));
    let linhas: Vec<Anim> = artes.chunks(8).map(|c| Anim { name: String::new(), frames: c.iter().map(|a| Frame { sprite: a.quadros[0].clone(), ms: 100 }).collect(), looped: false, events: vec![], pivot: (0, 0), speed_px_s: 0.0, source: String::new() }).collect();
    Ok((v, export::conferencia(&linhas, &pal, 1200, true, &|i, q| artes[i * 8 + q].nome.clone())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::tests::pasta;
    use crate::geradores::tests::indexado;

    fn ler(v: &Value) -> Vec<u8> {
        std::fs::read(v.as_str().unwrap()).unwrap()
    }
    fn textos(v: &Value) -> Vec<&str> {
        v.as_array().into_iter().flatten().filter_map(Value::as_str).collect()
    }

    #[test]
    fn mapa_abre_no_tiled_e_repete_com_a_mesma_semente() {
        let d = pasta("mapa");
        let p = |s: u32| json!({"bioma": "campo", "largura": 14, "altura": 10, "tile": 16, "semente": s, "saida": d.join(s.to_string())});
        let (v, png) = mapa(&p(3)).unwrap();
        assert!(png.is_some());
        assert!(v["aprovado"] == true && textos(&v["conserto"]).is_empty(), "{}", v["conserto"]);
        assert_eq!(indexado(&v["imagem"]), (14 * 16, 10 * 16));
        let atlas = indexado(&v["tileset"]);
        let t: Value = io::read_json(v["tiled"].as_str().unwrap()).unwrap();
        let ts = &t["tilesets"][0];
        assert_eq!((ts["imagewidth"].as_u64(), ts["imageheight"].as_u64()), (Some(atlas.0 as u64), Some(atlas.1 as u64)));
        let teto = ts["firstgid"].as_u64().unwrap() + ts["tilecount"].as_u64().unwrap();
        for c in t["layers"].as_array().unwrap().iter().filter(|c| c["type"] == "tilelayer") {
            let l = c["data"].as_array().unwrap();
            assert_eq!(l.len(), 14 * 10, "{}", c["name"]);
            assert!(l.iter().all(|g| g.as_u64().unwrap() < teto), "{}: tile fora do atlas", c["name"]);
        }
        // Cada imagem que o .tmj cita existe, no tamanho que ele diz.
        for o in t["tilesets"][1]["tiles"].as_array().unwrap() {
            let arq = json!(caminho(&d.join("3").join(o["image"].as_str().unwrap())));
            assert_eq!(indexado(&arq), (o["imagewidth"].as_u64().unwrap() as u32, o["imageheight"].as_u64().unwrap() as u32), "{arq}");
        }
        let ficha: Value = io::read_json(v["json"].as_str().unwrap()).unwrap();
        let f = &ficha["pixelforce"];
        assert!(f["tipo"] == "mapa" && f["tiled"] == "mapa_campo.tmj" && f["modelo"] == "mapa_campo.mapa.json" && f["tile"] == 16 && f["largura"] == 14 && f["altura"] == 10 && f["bioma"] == "campo", "{f}");
        let igual = ler(&v["tiled"]);
        assert!(ler(&mapa(&p(3)).unwrap().0["tiled"]) == igual, "a mesma semente deve dar o mesmo mapa");
        assert!(ler(&mapa(&p(4)).unwrap().0["tiled"]) != igual, "outra semente deve dar outro mapa");
        std::fs::remove_dir_all(d).unwrap();
    }

    /// O ciclo de quem edita: refazer dá os mesmos bytes; um estrago volta com o lugar; obedecer aprova.
    #[test]
    fn modelo_editado_refaz_reprova_e_aceita_o_conserto() {
        let d = pasta("mapa_modelo");
        let em = |s: &str| d.join(s);
        let (v, _) = mapa(&json!({"bioma": "floresta", "largura": 24, "altura": 18, "tile": 16, "saida": em("a"), "nome": "bosque"})).unwrap();
        // Refeito de um arquivo, guarda o nome dele; em texto ou como objeto, o do bioma.
        let (r, _) = mapa(&json!({"modelo": v["modelo"], "saida": em("b")})).unwrap();
        assert!(r["tiled"].as_str().unwrap().ends_with("bosque.tmj"), "{}", r["tiled"]);
        assert!(ler(&r["imagem"]) == ler(&v["imagem"]) && ler(&r["tiled"]) == ler(&v["tiled"]) && ler(&r["modelo"]) == ler(&v["modelo"]), "refeito saiu diferente");

        let mut m: Value = serde_json::from_str(pf_map::EXEMPLO).unwrap();
        let (r, _) = mapa(&json!({"modelo": m, "tile": 16, "saida": em("c")})).unwrap();
        assert_eq!((&r["aprovado"], &r["tile"]), (&json!(true), &json!(16)), "{}", r["conserto"]);
        let i = m["objetos"].as_array().unwrap().len();
        m["objetos"].as_array_mut().unwrap().push(json!({"nome": "barril", "x": 3, "y": 8.5}));
        let (r, _) = mapa(&json!({"modelo": m.to_string(), "tile": 16, "saida": em("c")})).unwrap();
        let c = textos(&r["conserto"]).join(" ");
        assert!(r["aprovado"] == false && c.contains(&format!("objetos[{i}] 'barril' em (3, 8.5) está em cima da trilha")), "{c}");
        let lugar = |k: &str| c.split(&format!("\"{k}\": ")).nth(1).unwrap().split([',', ' ']).next().unwrap().parse::<f64>().unwrap();
        (m["objetos"][i]["x"], m["objetos"][i]["y"]) = (json!(lugar("x")), json!(lugar("y")));
        assert_eq!(mapa(&json!({"modelo": m, "tile": 16, "saida": em("c")})).unwrap().0["aprovado"], true, "obedeci: {c}");
        std::fs::remove_dir_all(d).unwrap();
    }

    /// Dois mapas na mesma pasta com objetos de mesmo nome e arte diferente: um não estraga o outro.
    #[test]
    fn objetos_soltos_e_dois_mapas_na_mesma_pasta() {
        let d = pasta("mapa_objetos");
        let p = |b: &str, t: u32| json!({"bioma": b, "tile": t, "objetos": "poço, fogueira, carvalho", "saida": d});
        let (v, png) = mapa(&p("campo", 16)).unwrap();
        assert!(png.is_some() && v["aprovado"] == true, "{}", v["conserto"]);
        assert!(textos(&v["objetos"]).starts_with(&["poco", "fogueira", "carvalho_a"]), "{}", v["objetos"]);
        let (w, h) = indexado(&v["folha"]);
        let j: Value = io::read_json(v["json"].as_str().unwrap()).unwrap();
        for (n, f) in j["frames"].as_object().unwrap() {
            let q = |k: &str| f["frame"][k].as_u64().unwrap() as u32;
            assert_eq!(indexado(&json!(caminho(&d.join(format!("objetos/{n}.png"))))), (q("w"), q("h")), "{n}");
            assert!(q("x") + q("w") <= w && q("y") + q("h") <= h, "{n} fora da folha");
        }
        assert!(j["frames"]["fogueira_1"].is_object() && !j["frames"]["poco"]["solido"].as_array().unwrap().is_empty());
        let antes = std::fs::read(d.join("objetos/poco.png")).unwrap();
        assert!(mapa(&p("campo", 24)).unwrap().0["pasta_objetos"].as_str().unwrap().ends_with("objetos/campo_24"));
        assert!(mapa(&p("campo", 16)).unwrap().0["pasta_objetos"].as_str().unwrap().ends_with("objetos"));
        assert!(std::fs::read(d.join("objetos/poco.png")).unwrap() == antes, "o segundo mapa mudou o objeto do primeiro");
        std::fs::remove_dir_all(d).unwrap();
    }

    /// Sem parâmetros vem o catálogo, com um modelo pronto; pedido torto volta com o que fazer, sem gravar nada.
    #[test]
    fn catalogo_e_erros_ensinam_a_usar() {
        let (c, _) = mapa(&json!({})).unwrap();
        assert!(c["biomas"].as_array().unwrap().len() >= 7 && c["objetos"].as_object().unwrap().len() > 60 && c["letras"]["="] == "ponte");
        let d = pasta("mapa_erros").join("nada");
        for (p, diz) in [
            (json!({"bioma": "lua"}), "bioma desconhecido"),
            (json!({"bioma": "florest"}), "Quis dizer 'floresta'"),
            (json!({"bioma": "campo", "tile": 20}), "16, 24, 32 ou 48"),
            (json!({"bioma": "campo", "com": "rio, ponti"}), "Quis dizer 'ponte'"),
            (json!({"bioma": "campo", "nome": "a/b"}), "sem pasta"),
            (json!({"bioma": "campo", "objetos": "carvaio"}), "Quis dizer 'carvalho'"),
            (json!({"modelo": "nao_existe.mapa.json"}), "nao_existe.mapa.json"),
            (json!({"modelo": pf_map::EXEMPLO, "largura": 30}), "largura não vale com modelo"),
            (json!({"modelo": "{\"bioma\": \"campo\", \"mapa\": []}"}), "campo desconhecido 'mapa'"),
        ] {
            let mut q = p.clone();
            q["saida"] = json!(d);
            let e = mapa(&q).err().unwrap_or_default();
            assert!(e.contains(diz), "{p}: queria '{diz}', veio '{e}'");
        }
        assert!(mapa(&json!({"bioma": "campo"})).unwrap_err().contains("saida"));
        assert!(!d.exists(), "erro de pedido deixou arquivo");
    }
}
