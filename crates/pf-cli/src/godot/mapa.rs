//! Mapa do Tiled (.tmj, no formato que o comando `mapa` grava) → TileSet, uma cena por objeto e a
//! cena do mapa, com colisão, animação, pontos com nome e ordenação pela base dos objetos.

use super::conferir::{codificar, Celula};
use super::escrever::{cor, dado, gravar, nome_de_no, props, real, trazer, txt, v2, v2i, Arquivo, Ativo, Props};
use super::texto::base64;
use pf_core::{color::parse_hex, io, Palette, Res, Rgb, Sprite};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

fn n(v: &Value, k: &str) -> i64 {
    v[k].as_f64().unwrap_or(0.0).round() as i64
}

fn propriedade<'a>(v: &'a Value, nome: &str) -> Option<&'a Value> {
    v["properties"].as_array()?.iter().find(|p| p["name"] == nome).map(|p| &p["value"])
}

/// Forma do Tiled (retângulo, polígono ou elipse) em pontos, relativos a `origem`.
fn pontos(o: &Value, origem: (f64, f64)) -> Vec<(f64, f64)> {
    let f = |k: &str| o[k].as_f64().unwrap_or(0.0);
    let (x, y, w, h) = (f("x") - origem.0, f("y") - origem.1, f("width"), f("height"));
    if let Some(p) = o["polygon"].as_array() {
        return p.iter().map(|q| (x + q["x"].as_f64().unwrap_or(0.0), y + q["y"].as_f64().unwrap_or(0.0))).collect();
    }
    if o["ellipse"] == Value::Bool(true) {
        return (0..12).map(|k| (k as f64 * std::f64::consts::TAU / 12.0).sin_cos()).map(|(s, c)| (x + w / 2.0 + c * w / 2.0, y + h / 2.0 + s * h / 2.0)).collect();
    }
    vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}

fn poligono(p: &[(f64, f64)]) -> String {
    let c = |v: f64| format!("{}", (v * 100.0).round() / 100.0 + 0.0);
    format!("PackedVector2Array({})", p.iter().map(|(x, y)| format!("{}, {}", c(*x), c(*y))).collect::<Vec<_>>().join(", "))
}

/// Tiles do atlas de terreno, com colisão e animação.
fn tileset(ts: &Value, imagem: &str, usados: &BTreeSet<i64>) -> Res<String> {
    let (tw, th, col) = (n(ts, "tilewidth"), n(ts, "tileheight"), n(ts, "columns").max(1));
    let dados: BTreeMap<i64, &Value> = ts["tiles"].as_array().into_iter().flatten().map(|t| (n(t, "id"), t)).collect();
    // Quadros seguintes de uma animação ocupam lugar no atlas, mas não são tiles.
    let seguintes: BTreeSet<i64> = dados.iter().flat_map(|(id, t)| t["animation"].as_array().into_iter().flatten().map(|q| n(q, "tileid")).filter(|q| q != id).collect::<Vec<_>>()).collect();
    let mut a = Arquivo::default();
    let tex = a.ext("Texture2D", imagem);
    let mut p = props(&[("texture", tex)]);
    let (margem, sep) = (n(ts, "margin"), n(ts, "spacing"));
    if margem != 0 {
        p.push(("margins".into(), v2i(margem, margem)));
    }
    if sep != 0 {
        p.push(("separation".into(), v2i(sep, sep)));
    }
    p.push(("texture_region_size".into(), v2i(tw, th)));
    for id in dados.keys().chain(usados).copied().collect::<BTreeSet<_>>() {
        if seguintes.contains(&id) && !usados.contains(&id) {
            continue;
        }
        let t = dados.get(&id).copied().unwrap_or(&Value::Null);
        let c = format!("{}:{}", id % col, id / col);
        let quadros: Vec<(i64, i64)> = t["animation"].as_array().into_iter().flatten().map(|q| (n(q, "tileid"), n(q, "duration"))).collect();
        if quadros.len() > 1 {
            // A Godot só anima quadros a passo constante no atlas: em linha ou em coluna.
            let xy = |id: i64| (id % col, id / col);
            let (o, s) = (xy(quadros[0].0), xy(quadros[1].0));
            let passo = (s.0 - o.0, s.1 - o.1);
            let certo = quadros.iter().enumerate().all(|(k, q)| xy(q.0) == (o.0 + passo.0 * k as i64, o.1 + passo.1 * k as i64));
            match passo {
                (dx, 0) if certo && dx > 0 => {
                    if dx > 1 {
                        p.push((format!("{c}/animation_separation"), v2i(dx - 1, 0)));
                    }
                }
                (0, dy) if certo && dy > 0 => {
                    p.push((format!("{c}/animation_columns"), "1".into()));
                    if dy > 1 {
                        p.push((format!("{c}/animation_separation"), v2i(0, dy - 1)));
                    }
                }
                _ => return Err(format!("tile {id}: os quadros da animação não estão em linha nem em coluna no atlas")),
            }
            for (k, q) in quadros.iter().enumerate() {
                p.push((format!("{c}/animation_frame_{k}/duration"), real(q.1 as f64 / 1000.0)));
            }
        }
        p.push((format!("{c}/0"), "0".into()));
        for (k, o) in t["objectgroup"]["objects"].as_array().into_iter().flatten().enumerate() {
            p.push((format!("{c}/0/physics_layer_0/polygon_{k}/points"), poligono(&pontos(o, (tw as f64 / 2.0, th as f64 / 2.0)))));
        }
        // "agua" serve ao jogo (som do passo, dano); "agua_15_0" só diz qual recorte é.
        if let Some(nome) = t["type"].as_str().filter(|s| !s.is_empty() && *s != "terreno").or(propriedade(t, "nome").and_then(Value::as_str)) {
            p.push((format!("{c}/0/custom_data_0"), txt(nome)));
        }
    }
    let fonte = a.sub("TileSetAtlasSource", &p);
    let raiz = props(&[
        ("tile_size", v2i(tw, th)),
        ("physics_layer_0/collision_layer", "1".into()),
        ("custom_data_layer_0/name", txt("terreno")),
        // 4 = String em Variant.Type.
        ("custom_data_layer_0/type", "4".into()),
        ("sources/0", fonte),
    ]);
    Ok(a.tres("TileSet", &raiz))
}

/// Cena de um objeto, com a origem no centro da base.
fn objeto(t: &Value, ts: &Value, de: &Path, destino: &Path) -> Res<(String, (i64, i64), Vec<std::path::PathBuf>)> {
    let nome = propriedade(t, "nome").and_then(Value::as_str).map(String::from).unwrap_or_else(|| format!("objeto_{}", n(t, "id")));
    let img = t["image"].as_str().ok_or_else(|| format!("objeto {nome}: sem imagem"))?;
    let arq = |i: &str| Path::new(i).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
    let pivo = |k: &str, padrao: i64| propriedade(t, k).and_then(Value::as_f64).map_or(padrao, |v| v.round() as i64);
    let (w, h) = (n(t, "imagewidth"), n(t, "imageheight"));
    let (px, py) = (pivo("pivo_x", w / 2), pivo("pivo_y", h));
    let mut feitos = vec![];
    let mut levar = |i: &str| -> Res<String> {
        let para = destino.join(arq(i));
        trazer(&de.join(i), &para)?;
        feitos.push(para);
        Ok(arq(i))
    };
    let mut a = Arquivo::default();
    let quadros = t["animation"].as_array().filter(|q| q.len() > 1);
    let desenho = |extra: Props| {
        let mut p = props(&[("centered", "false".into()), ("offset", v2(-px as f64, -py as f64))]);
        p.splice(0..0, extra);
        p
    };
    let (tipo, p) = match quadros {
        None => {
            let i = levar(img)?;
            ("Sprite2D", desenho(props(&[("texture", a.ext("Texture2D", &i))])))
        }
        Some(q) => {
            let ms = q.iter().map(|q| n(q, "duration").max(1)).min().unwrap_or(100);
            let mut l = vec![];
            for f in q {
                let g = ts["tiles"].as_array().into_iter().flatten().find(|x| n(x, "id") == n(f, "tileid")).and_then(|x| x["image"].as_str()).ok_or_else(|| format!("objeto {nome}: quadro sem imagem"))?;
                let i = levar(g)?;
                l.push(format!("{{\n\"duration\": {},\n\"texture\": {}\n}}", real(n(f, "duration").max(1) as f64 / ms as f64), a.ext("Texture2D", &i)));
            }
            let sf = a.sub("SpriteFrames", &props(&[("animations", format!("[{{\n\"frames\": [{}],\n\"loop\": true,\n\"name\": &\"default\",\n\"speed\": {}\n}}]", l.join(", "), real(1000.0 / ms as f64)))]));
            ("AnimatedSprite2D", desenho(props(&[("sprite_frames", sf), ("autoplay", txt("default"))])))
        }
    };
    let solidos = t["objectgroup"]["objects"].as_array().cloned().unwrap_or_default();
    let raiz = nome_de_no(&nome);
    if solidos.is_empty() {
        let mut p = p;
        p.insert(0, ("texture_filter".into(), "1".into()));
        a.no(&raiz, tipo, None, &p);
    } else {
        a.no(&raiz, "StaticBody2D", None, &props(&[("texture_filter", "1".into())]));
        a.no("Desenho", tipo, Some("."), &p);
        for (k, o) in solidos.iter().enumerate() {
            let no = if k == 0 { "Colisao".to_string() } else { format!("Colisao{}", k + 1) };
            let f = |k: &str| o[k].as_f64().unwrap_or(0.0);
            if o["polygon"].is_array() || o["ellipse"] == Value::Bool(true) {
                a.no(&no, "CollisionPolygon2D", Some("."), &props(&[("polygon", poligono(&pontos(o, (px as f64, py as f64))))]));
            } else {
                let s = a.sub("RectangleShape2D", &props(&[("size", v2(f("width"), f("height")))]));
                a.no(&no, "CollisionShape2D", Some("."), &props(&[("position", v2(f("x") + f("width") / 2.0 - px as f64, f("y") + f("height") / 2.0 - py as f64)), ("shape", s)]));
            }
        }
    }
    let cena = destino.join(format!("{nome}.tscn"));
    gravar(&cena, &a.tscn())?;
    feitos.push(cena);
    Ok((nome, (px, py), feitos))
}

/// A hora do mapa: a cor que banha tudo e as luzes acesas (centro e meias medidas da elipse).
struct Clima {
    ambiente: Rgb,
    cor: Rgb,
    /// (fração do raio, quanto da luz chega), de fora para dentro.
    degraus: Vec<(f64, f64)>,
    luzes: Vec<[i64; 4]>,
}

fn clima(m: &Value) -> Res<Option<Clima>> {
    // Cor de propriedade do Tiled: #aarrggbb.
    let le = |v: Option<&Value>| v.and_then(Value::as_str).and_then(|s| parse_hex(&s[s.len().saturating_sub(6)..]));
    let Some(ambiente) = le(propriedade(m, "ambiente")) else { return Ok(None) };
    let Some(c) = m["layers"].as_array().into_iter().flatten().find(|c| c["name"] == "luzes") else { return Ok(Some(Clima { ambiente, cor: [255; 3], degraus: vec![], luzes: vec![] })) };
    let degraus = propriedade(c, "degraus").and_then(Value::as_str).unwrap_or("").split(',').filter_map(|d| d.split_once(':')).filter_map(|(r, k)| Some((r.parse().ok()?, k.parse().ok()?))).collect::<Vec<(f64, f64)>>();
    let luzes: Vec<[i64; 4]> = c["objects"].as_array().into_iter().flatten().map(|o| [n(o, "x") + n(o, "width") / 2, n(o, "y") + n(o, "height") / 2, n(o, "width") / 2, n(o, "height") / 2]).collect();
    if !luzes.is_empty() && degraus.is_empty() {
        return Err("camada luzes: falta a propriedade degraus, como 1:0.18,0.76:0.44,0.48:0.88".into());
    }
    Ok(Some(Clima { ambiente, cor: le(propriedade(c, "cor")).unwrap_or([255; 3]), degraus, luzes }))
}

/// Textura de uma luz: a elipse em degraus de cinza, o mais claro no meio.
fn textura_da_luz(rx: i64, ry: i64, degraus: &[(f64, f64)], p: &Path) -> Res<()> {
    let forte = degraus.iter().map(|d| d.1).fold(0.0, f64::max).max(1e-6);
    let pal = Palette { colors: std::iter::once([255, 0, 255]).chain(degraus.iter().map(|d| [(d.1 / forte * 255.0).round() as u8; 3])).collect(), ramps: vec![] };
    let mut s = Sprite::new(2 * rx as usize, 2 * ry as usize);
    for y in 0..2 * ry {
        for x in 0..2 * rx {
            let (u, v) = ((x as f64 - rx as f64 + 0.5) / rx as f64, (y as f64 - ry as f64 + 0.5) / ry as f64);
            let d = u * u + v * v;
            s.set(x as i32, y as i32, degraus.iter().filter(|q| d <= q.0 * q.0).count() as u8);
        }
    }
    io::save_png(p, &s, &pal)
}

/// O mapa inteiro. `ficha` é o `<nome>.json` que aponta para o `.tmj`.
pub fn mapa(ficha: &Path, destino: &Path) -> Res<Ativo> {
    let v = io::read_json(ficha)?;
    let de = ficha.parent().unwrap_or(Path::new(""));
    let tmj = de.join(v["pixelforce"]["tiled"].as_str().ok_or_else(|| format!("{}: sem pixelforce.tiled", ficha.display()))?);
    let nome = tmj.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let m = io::read_json(&tmj)?;
    let ruim = |t: &str| format!("{}: {t}", tmj.display());
    let ts = m["tilesets"].as_array().filter(|t| !t.is_empty()).ok_or_else(|| ruim("sem tilesets"))?;
    let (atlas, colecao) = (&ts[0], ts.get(1).unwrap_or(&Value::Null));
    let (tw, th, larg, alt) = (n(&m, "tilewidth"), n(&m, "tileheight"), n(&m, "width"), n(&m, "height"));
    let camadas: Vec<&Value> = m["layers"].as_array().into_iter().flatten().collect();
    let primeiro = n(atlas, "firstgid").max(1);

    // Células de cada camada, já no formato da engine.
    let col = n(atlas, "columns").max(1);
    let mut usados = BTreeSet::new();
    let mut chao: Vec<(String, Vec<Celula>)> = vec![];
    for c in camadas.iter().filter(|c| c["type"] == "tilelayer") {
        let d = c["data"].as_array().ok_or_else(|| ruim("camada sem data em lista"))?;
        let mut cel = vec![];
        for (i, g) in d.iter().map(|g| g.as_u64().unwrap_or(0)).enumerate().filter(|x| x.1 != 0) {
            let id = (g & 0x0fff_ffff) as i64 - primeiro;
            if g >> 28 != 0 || id < 0 || id >= n(atlas, "tilecount") {
                return Err(ruim(&format!("camada {}: tile {g} fora do atlas de terreno", c["name"])));
            }
            usados.insert(id);
            cel.push(Celula { x: (i as i64 % larg) as i16, y: (i as i64 / larg) as i16, fonte: 0, ax: (id % col) as u16, ay: (id / col) as u16, alternativa: 0 });
        }
        if !cel.is_empty() {
            chao.push((c["name"].as_str().unwrap_or("camada").into(), cel));
        }
    }
    let img = atlas["image"].as_str().ok_or_else(|| ruim("atlas sem imagem"))?;
    let imagem = Path::new(img).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
    trazer(&de.join(img), &destino.join(&imagem))?;
    let t = tileset(atlas, &imagem, &usados)?;
    let tres = format!("{nome}_tileset.tres");
    gravar(&destino.join(&tres), &t)?;
    let mut arquivos = vec![destino.join(&imagem), destino.join(&tres)];

    // Uma cena por objeto usado (e pelos que só existem no catálogo do mapa).
    let g0 = n(colecao, "firstgid");
    let mut cenas: HashMap<i64, (String, (i64, i64))> = HashMap::new();
    let quadros: BTreeSet<i64> = colecao["tiles"].as_array().into_iter().flatten().flat_map(|t| t["animation"].as_array().into_iter().flatten().skip(1).map(|q| n(q, "tileid")).collect::<Vec<_>>()).collect();
    for t in colecao["tiles"].as_array().into_iter().flatten().filter(|t| !quadros.contains(&n(t, "id"))) {
        let (nome, pivo, feitos) = objeto(t, colecao, de, &destino.join("objetos"))?;
        arquivos.extend(feitos);
        cenas.insert(n(t, "id"), (nome, pivo));
    }

    let mut a = Arquivo::default();
    let bioma = v["pixelforce"]["bioma"].as_str().unwrap_or(&nome).to_string();
    a.no(&nome_de_no(&nome), "Node2D", None, &props(&[
        ("texture_filter", "1".into()),
        ("y_sort_enabled", "true".into()),
        ("metadata/tamanho_px", v2((larg * tw) as f64, (alt * th) as f64)),
        ("metadata/bioma", dado(&Value::String(bioma))),
    ]));
    a.no("Chao", "Node2D", Some("."), &props(&[("z_index", "-1".into())]));
    let e = a.ext("TileSet", &tres);
    let mut nomes: Vec<String> = vec![];
    for (c, cel) in &chao {
        let no = unico(&nome_de_no(c), &mut nomes);
        a.no(&no, "TileMapLayer", Some("Chao"), &props(&[("tile_map_data", format!("PackedByteArray(\"{}\")", base64(&codificar(cel)))), ("tile_set", e.clone())]));
    }
    let clima = clima(&m)?;
    if let Some(c) = &clima {
        // O banho pega tudo o que está no mundo, personagem também; interface em CanvasLayer fica de fora.
        a.no("Hora", "CanvasModulate", Some("."), &props(&[("color", cor(c.ambiente))]));
        if !c.luzes.is_empty() {
            a.no("Luzes", "Node2D", Some("."), &vec![]);
        }
        let forte = c.degraus.iter().map(|d| d.1).fold(0.0, f64::max);
        for (k, [x, y, rx, ry]) in c.luzes.iter().enumerate() {
            let img = format!("luz_{}x{}.png", 2 * rx, 2 * ry);
            let p = destino.join(&img);
            if !arquivos.contains(&p) {
                textura_da_luz(*rx, *ry, &c.degraus, &p)?;
                arquivos.push(p);
            }
            let tex = a.ext("Texture2D", &img);
            a.no(&format!("Luz{}", k + 1), "PointLight2D", Some("Luzes"), &props(&[("position", v2(*x as f64, *y as f64)), ("color", cor(c.cor)), ("energy", real(forte)), ("texture", tex)]));
        }
    }
    // Objetos na ordem do arquivo; a engine reordena pela base (y).
    let mut nomes = vec!["Chao".into(), "Limites".into(), "Pontos".into(), "Hora".into(), "Luzes".into()];
    let mut marcas: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    for c in camadas.iter().filter(|c| c["type"] == "objectgroup") {
        for o in c["objects"].as_array().into_iter().flatten() {
            let (x, y) = (n(o, "x"), n(o, "y"));
            let Some(g) = o["gid"].as_u64() else {
                if c["name"] != "luzes" && (o["point"] == Value::Bool(true) || c["name"] == "pontos") {
                    marcas.insert(o["name"].as_str().unwrap_or("ponto").into(), (x, y));
                }
                continue;
            };
            let (obj, pivo) = cenas.get(&((g & 0x0fff_ffff) as i64 - g0)).ok_or_else(|| ruim(&format!("objeto {} com gid {g} desconhecido", o["name"])))?;
            let alto = n(o, "height");
            let no = unico(&nome_de_no(o["name"].as_str().filter(|s| !s.is_empty()).unwrap_or(obj)), &mut nomes);
            a.cena(&no, &format!("objetos/{obj}.tscn"), ".", &props(&[("position", v2((x + pivo.0) as f64, (y - alto + pivo.1) as f64))]));
        }
    }
    a.no("Limites", "StaticBody2D", Some("."), &vec![]);
    for (no, nx, ny, d) in [("Cima", 0, 1, 0), ("Baixo", 0, -1, -alt * th), ("Esquerda", 1, 0, 0), ("Direita", -1, 0, -larg * tw)] {
        let s = a.sub("WorldBoundaryShape2D", &props(&[("normal", v2(nx as f64, ny as f64)), ("distance", real(d as f64))]));
        a.no(no, "CollisionShape2D", Some("Limites"), &props(&[("shape", s)]));
    }
    if !marcas.is_empty() {
        a.no("Pontos", "Node2D", Some("."), &vec![]);
        let mut nomes = vec![];
        for (k, (x, y)) in &marcas {
            let no = unico(&nome_de_no(k), &mut nomes);
            a.no(&no, "Marker2D", Some("Pontos"), &props(&[("position", v2(*x as f64, *y as f64))]));
        }
    }
    let cena = destino.join(format!("{nome}.tscn"));
    gravar(&cena, &a.tscn())?;
    arquivos.push(cena.clone());
    let png = de.join(v["meta"]["image"].as_str().map_or_else(|| format!("{nome}.png"), String::from));
    let erros = if png.is_file() { comparar(&v, &png, destino, &cena, &clima.map_or(vec![], |c| c.luzes))? } else { vec![] };
    let erros = erros.into_iter().map(|e| format!("mapa {nome}, {e}. Gere o mapa de novo com mapa --modelo e exporte outra vez")).collect();
    Ok(Ativo { tipo: "mapa", nome, ficha: Some(ficha.to_path_buf()), cena: Some(cena), arquivos, tam: (larg * tw, alt * th), tile: tw, pontos: marcas, erros, ..Default::default() })
}

/// Compara a cena com o primeiro quadro do desenho do mapa. Onde duas luzes se cruzam a engine soma e o desenho
/// fica com a mais forte: ali não há o que comparar.
fn comparar(ficha: &Value, png: &Path, raiz: &Path, cena: &Path, luzes: &[[i64; 4]]) -> Res<Vec<String>> {
    let cruza = |x: usize, y: usize| luzes.iter().filter(|l| { let (u, v) = ((x as f64 + 0.5 - l[0] as f64) / l[2] as f64, (y as f64 + 0.5 - l[1] as f64) / l[3] as f64); u * u + v * v <= 1.0 }).count() > 1;
    let certo = io::load_rgba(png)?;
    let f = &ficha["frames"][0]["frame"];
    let (w, h) = if f["w"].is_number() { (n(f, "w") as usize, n(f, "h") as usize) } else { (certo.w, certo.h) };
    let (x0, y0) = (n(f, "x") as usize, n(f, "y") as usize);
    if x0 + w > certo.w || y0 + h > certo.h {
        return Ok(vec![format!("{}: o quadro 0 não cabe na imagem", png.display())]);
    }
    let im = super::desenhar::desenhar(raiz, cena, w, h, (0.0, 0.0))?;
    let dif: Vec<(usize, usize)> = (0..w * h).map(|i| (i % w, i / w)).filter(|(x, y)| (0..3).any(|k| im.px[y * w + x][k].abs_diff(certo.px[(y0 + y) * certo.w + x0 + x][k]) > 24)).filter(|(x, y)| !cruza(*x, *y)).collect();
    Ok(dif.first().map(|(x, y)| format!("{} px saem diferentes do desenho, o primeiro em {x},{y}", dif.len())).into_iter().collect())
}

fn unico(nome: &str, usados: &mut Vec<String>) -> String {
    let mut n = nome.to_string();
    let mut k = 2;
    while usados.contains(&n) {
        n = format!("{nome}{k}");
        k += 1;
    }
    usados.push(n.clone());
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cmd::Saida;
    use crate::export::caminho;
    use crate::export::tests::pasta;
    use crate::godot::{conferir, desenhar, exportar};
    use pf_core::{sprite::Rect, Palette, Sprite};
    use serde_json::json;

    const T: i32 = 16;

    /// Mapa de 5 x 4 tiles: grama, água animada em linha, muro sólido, flores por cima, duas árvores
    /// que se cruzam e uma tocha de dois quadros. Devolve o desenho esperado do primeiro instante.
    fn mapinha(d: &Path) -> Sprite {
        let pal = Palette::from_colors(&[[20, 18, 30], [70, 130, 60], [50, 90, 190], [120, 170, 230], [150, 140, 130], [230, 200, 90], [110, 70, 40]]);
        std::fs::create_dir_all(d.join("objetos")).unwrap();
        // Atlas 4 x 2: grama, muro, flores, vazio / água 1, 2, 3, vazio.
        let mut at = Sprite::new(64, 32);
        for y in 0..T {
            for x in 0..T {
                at.set(x, y, 2);
                at.set(T + x, y, if (x + y) % 5 == 0 { 1 } else { 5 });
                if (x - 4).abs() + (y - 9).abs() < 3 {
                    at.set(2 * T + x, y, 6);
                }
                for q in 0..3 {
                    at.set(q * T + x, T + y, if (x + y * 2 + q * 5) % 7 == 0 { 4 } else { 3 });
                }
            }
        }
        io::save_png(d.join("bosque_terreno.png"), &at, &pal).unwrap();
        let mut arv = Sprite::new(20, 30);
        for y in 0..30 {
            for x in 0..20 {
                if y < 20 && (x - 10) * (x - 10) + (y - 10) * (y - 10) < 90 {
                    arv.set(x, y, if (x + y) % 3 == 0 { 1 } else { 2 });
                } else if y >= 18 && (8..12).contains(&x) {
                    arv.set(x, y, 7);
                }
            }
        }
        io::save_png(d.join("objetos/arvore.png"), &arv, &pal).unwrap();
        let mut toc = vec![];
        for q in 0..2 {
            let mut t = Sprite::new(8, 16);
            (0..16).for_each(|y| (2..6).for_each(|x| t.set(x, y, if y > 7 { 7 } else if (x + y + q) % 2 == 0 { 6 } else { 0 })));
            io::save_png(d.join(format!("objetos/tocha_{q}.png")), &t, &pal).unwrap();
            toc.push(t);
        }
        // 1 = grama, 2 = muro, 3 = flores, 5 = água.
        let chao = [2, 2, 2, 2, 2, 1, 1, 1, 5, 5, 1, 1, 1, 5, 5, 1, 1, 1, 1, 1];
        let cima = [0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 3];
        let prop = |n: &str, v: Value| json!({"name": n, "type": if v.is_string() { "string" } else if v.is_boolean() { "bool" } else { "int" }, "value": v});
        // Na lista, a árvore da frente vem antes: quem decide é a base.
        let objs = [("Arvore1", 9, 30, 58, 20, 30), ("Arvore2", 9, 22, 48, 20, 30), ("Tocha", 10, 4, 40, 8, 16)];
        let tiles = [
            json!({"id": 0, "type": "terreno", "properties": [prop("nome", json!("grama"))]}),
            json!({"id": 1, "type": "terreno", "properties": [prop("nome", json!("muro")), prop("solido", json!(true))], "objectgroup": {"objects": [{"id": 1, "x": 0, "y": 0, "width": T, "height": T}]}}),
            json!({"id": 4, "type": "terreno", "properties": [prop("nome", json!("agua"))], "animation": [{"tileid": 4, "duration": 200}, {"tileid": 5, "duration": 200}, {"tileid": 6, "duration": 300}],
                "objectgroup": {"objects": [{"id": 1, "x": 0, "y": 0, "polygon": [{"x": 0, "y": 0}, {"x": 16, "y": 0}, {"x": 16, "y": 12}, {"x": 0, "y": 16}]}]}}),
        ];
        let desenhos = [
            json!({"id": 0, "type": "objeto", "image": "objetos/arvore.png", "imagewidth": 20, "imageheight": 30, "properties": [prop("nome", json!("arvore")), prop("pivo_x", json!(10)), prop("pivo_y", json!(28)), prop("solido", json!(true))],
                "objectgroup": {"objects": [{"id": 1, "x": 6, "y": 24, "width": 8, "height": 6}]}}),
            json!({"id": 1, "type": "objeto", "image": "objetos/tocha_0.png", "imagewidth": 8, "imageheight": 16, "properties": [prop("nome", json!("tocha")), prop("pivo_x", json!(4)), prop("pivo_y", json!(16))],
                "animation": [{"tileid": 1, "duration": 120}, {"tileid": 2, "duration": 120}]}),
            json!({"id": 2, "type": "objeto", "image": "objetos/tocha_1.png", "imagewidth": 8, "imageheight": 16}),
        ];
        let terreno = json!({"firstgid": 1, "name": "terreno", "image": "bosque_terreno.png", "imagewidth": 4 * T, "imageheight": 2 * T, "tilewidth": T, "tileheight": T, "columns": 4, "tilecount": 8, "margin": 0, "spacing": 0, "tiles": tiles});
        let colecao = json!({"firstgid": 9, "name": "objetos", "columns": 0, "tilecount": 3, "tilewidth": 20, "tileheight": 30, "tiles": desenhos});
        let postos: Vec<Value> = objs.iter().enumerate().map(|(i, o)| json!({"id": i, "name": o.0, "gid": o.1, "x": o.2, "y": o.3, "width": o.4, "height": o.5})).collect();
        let camadas = [
            json!({"type": "tilelayer", "name": "chao", "width": 5, "height": 4, "x": 0, "y": 0, "data": chao}),
            json!({"type": "tilelayer", "name": "detalhes", "width": 5, "height": 4, "x": 0, "y": 0, "data": cima}),
            json!({"type": "objectgroup", "name": "objetos", "objects": postos}),
            json!({"type": "objectgroup", "name": "pontos", "objects": [{"id": 9, "name": "entrada", "point": true, "x": 40, "y": 40}, {"id": 10, "name": "saida", "point": true, "x": 8, "y": 60}]}),
        ];
        let m = json!({"type": "map", "version": "1.10", "orientation": "orthogonal", "renderorder": "right-down", "infinite": false, "width": 5, "height": 4, "tilewidth": T, "tileheight": T, "tilesets": [terreno, colecao], "layers": camadas});
        crate::export::gravar_json(&d.join("bosque.tmj"), &m).unwrap();
        crate::export::gravar_json(&d.join("bosque.json"), &json!({"pixelforce": {"tipo": "mapa", "tiled": "bosque.tmj", "modelo": "floresta", "tile": T, "largura": 5, "altura": 4, "bioma": "floresta"}})).unwrap();

        let mut o = Sprite::new(80, 64);
        for (i, (a, b)) in chao.iter().zip(&cima).enumerate() {
            for g in [*a, *b].into_iter().filter(|g| *g > 0) {
                o.blit(&at.crop(Rect { x0: (g - 1) % 4 * T, y0: (g - 1) / 4 * T, x1: (g - 1) % 4 * T + T, y1: (g - 1) / 4 * T + T }), i as i32 % 5 * T, i as i32 / 5 * T);
            }
        }
        o.blit(&toc[0], 4, 24);
        o.blit(&arv, 22, 18);
        o.blit(&arv, 30, 28);
        // Guarda as cores para a comparação.
        io::save_png(d.join("bosque.png"), &o, &pal).unwrap();
        o
    }

    fn exportar_so(d: &Path, j: &Path) -> Saida {
        exportar(&json!({"pastas": caminho(d), "saida": caminho(j)}))
    }

    #[test]
    fn mapa_exportado_desenha_igual_e_passa_no_fiscal() {
        let d = pasta("godot_mapa");
        let (m, j) = (d.join("bosque"), d.join("jogo"));
        std::fs::create_dir_all(&m).unwrap();
        mapinha(&m);
        let (v, _) = exportar_so(&m, &j).unwrap();
        assert_eq!((&v["aprovado"], &v["conserto"]), (&json!(true), &json!([])));
        let certo = io::load_rgba(m.join("bosque.png")).unwrap();
        let im = desenhar::desenhar(&j, &j.join("arte/mapas/bosque/bosque.tscn"), certo.w, certo.h, (0.0, 0.0)).unwrap();
        let dif: Vec<_> = (0..certo.px.len()).filter(|&i| im.px[i] != certo.px[i]).map(|i| (i % certo.w, i / certo.w)).collect();
        assert!(dif.is_empty(), "{} diferentes, de {:?} a {:?}", dif.len(), dif.first(), dif.last());
        // Água animada e os nomes chegam ao TileSet.
        let t = std::fs::read_to_string(j.join("arte/mapas/bosque/bosque_tileset.tres")).unwrap();
        for s in ["0:1/animation_frame_2/duration = 0.3", "1:0/0/physics_layer_0/polygon_0/points", "0:1/0/custom_data_0 = \"agua\""] {
            assert!(t.contains(s), "{s}");
        }
        assert!(!t.contains("\n1:1/"), "quadro de animação declarado como tile");
        std::fs::remove_dir_all(d).unwrap();
    }

    /// O comando `mapa` grava a ficha com quadros, como a folha de um personagem: ainda assim é mapa.
    #[test]
    fn ficha_de_mapa_com_quadros_e_mapa_e_desenho_mexido_reprova() {
        let d = pasta("godot_mapa_ficha");
        let (m, j) = (d.join("bosque"), d.join("jogo"));
        std::fs::create_dir_all(&m).unwrap();
        mapinha(&m);
        let mut v: Value = serde_json::from_str(&std::fs::read_to_string(m.join("bosque.json")).unwrap()).unwrap();
        v["frames"] = json!([{"filename": "vento 0", "frame": {"x": 0, "y": 0, "w": 80, "h": 64}, "duration": 200}]);
        v["meta"] = json!({"image": "bosque.png", "size": {"w": 80, "h": 64}, "frameTags": [{"name": "vento", "from": 0, "to": 0}]});
        crate::export::gravar_json(&m.join("bosque.json"), &v).unwrap();
        let (r, _) = exportar_so(&m, &j).unwrap();
        assert_eq!((&r["aprovado"], &r["conserto"]), (&json!(true), &json!([])));
        assert!(j.join("arte/mapas/bosque/bosque.tscn").is_file());
        // O desenho já não é o que o .tmj monta: quem entrega precisa saber.
        let mut im = io::load_rgba(m.join("bosque.png")).unwrap();
        im.px[80 * 3 + 7] = [255, 0, 255, 255];
        std::fs::write(m.join("bosque.png"), io::encode_rgba(&im).unwrap()).unwrap();
        let (r, _) = exportar_so(&m, &j).unwrap();
        assert_eq!(r["aprovado"], json!(false));
        assert!(r["conserto"].to_string().contains("em 7,3"), "{}", r["conserto"]);
        std::fs::remove_dir_all(d).unwrap();
    }

    /// De noite, a cena escurece com CanvasModulate e acende com PointLight2D, e o desenho confere com o do gerador.
    #[test]
    fn mapa_de_noite_leva_a_hora_e_as_luzes() {
        let d = pasta("godot_mapa_noite");
        let (m, j) = (d.join("vila"), d.join("jogo"));
        let (v, _) = crate::mapa::mapa(&json!({"bioma": "vila à noite", "largura": 26, "altura": 18, "tile": 16, "nome": "praca", "saida": caminho(&m)})).unwrap();
        assert_eq!((&v["aprovado"], &v["hora"]), (&json!(true), &json!("noite")), "{}", v["conserto"]);
        let luzes = v["luzes"].as_u64().unwrap() as usize;
        let (r, _) = exportar_so(&m, &j).unwrap();
        assert_eq!((&r["aprovado"], &r["conserto"]), (&json!(true), &json!([])));
        let t = std::fs::read_to_string(j.join("arte/mapas/praca/praca.tscn")).unwrap();
        assert!(luzes > 0 && t.matches("type=\"PointLight2D\"").count() == luzes && t.matches("type=\"CanvasModulate\"").count() == 1, "{luzes} luzes");
        // Sem o nó da hora, a cena é outra: o desenho do dia não passa pelo da noite.
        let (dia, _) = crate::mapa::mapa(&json!({"modelo": v["modelo"], "hora": "dia", "saida": caminho(&d.join("dia"))})).unwrap();
        std::fs::copy(dia["imagem"].as_str().unwrap(), v["imagem"].as_str().unwrap()).unwrap();
        let (r, _) = exportar_so(&m, &d.join("outro")).unwrap();
        assert!(r["aprovado"] == false && r["conserto"].to_string().contains("diferentes"), "{}", r["conserto"]);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn mapa_com_defeito_e_recusado() {
        let d = pasta("godot_mapa_ruim");
        std::fs::create_dir_all(&d).unwrap();
        mapinha(&d);
        let bom = std::fs::read_to_string(d.join("bosque.tmj")).unwrap();
        let v: Value = serde_json::from_str(&bom).unwrap();
        for (onde, valor, pista) in [
            ("/layers/0/data/3", json!(99), "fora do atlas"),
            ("/tilesets/0/tiles/2/animation/1/tileid", json!(1), "nem em coluna"),
            ("/layers/2/objects/0/gid", json!(77), "desconhecido"),
            ("/tilesets/1/tiles/0/image", json!("objetos/sumiu.png"), "sumiu.png"),
        ] {
            let mut w = v.clone();
            *w.pointer_mut(onde).unwrap() = valor;
            std::fs::write(d.join("bosque.tmj"), w.to_string()).unwrap();
            let e = exportar_so(&d, &d.join("jogo")).unwrap_err();
            assert!(e.contains(pista), "{onde}: {e}");
        }
        std::fs::write(d.join("bosque.tmj"), &bom).unwrap();
        exportar_so(&d, &d.join("jogo")).unwrap();
        // Uma célula que aponta para um tile que o TileSet não tem é achada no arquivo pronto.
        let t = d.join("jogo/arte/mapas/bosque/bosque_tileset.tres");
        let s = std::fs::read_to_string(&t).unwrap();
        std::fs::write(&t, s.lines().filter(|l| !l.starts_with("0:0/")).collect::<Vec<_>>().join("\n")).unwrap();
        assert!(!conferir::conferir(&d.join("jogo")).erros.is_empty());
        std::fs::remove_dir_all(d).unwrap();
    }
}
