//! Edição pixel a pixel para IAs: ver o sprite como texto, pintar com operações pequenas
//! e verificáveis, e consultar a paleta. Só índices de paleta entram; nenhuma mistura cor.

use crate::args::numeros;
use crate::cmd::{exige, flag, gravar_sprite, inteiro, numero, saida_png, texto, Saida, PREVIA};
use crate::export::{self, caminho, gravar, gravar_json, n2};
use pf_core::color::{hex, oklch, parse_hex};
use pf_core::{io, Palette, Rect, Res, Sprite, N4};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// "x,y,w,h", [x,y,w,h] ou objeto; devolve a área cortada nos limites do sprite.
fn area(v: Option<&Value>, s: &Sprite) -> Res<Rect> {
    let tudo = Rect { x0: 0, y0: 0, x1: s.w as i32, y1: s.h as i32 };
    let Some(v) = v.filter(|v| !v.is_null()) else { return Ok(tudo) };
    let n = numeros(v, &["x", "y", "w", "h"]).map_err(|e| format!("area: {e}"))?;
    let [Some(x), Some(y), Some(w), Some(h)] = n[..] else { return Err(format!("area: esperava x,y,largura,altura, veio {v}")) };
    let (x, y, w, h) = (x as i32, y as i32, w as i32, h as i32);
    let r = Rect { x0: x.max(0), y0: y.max(0), x1: x.saturating_add(w).min(tudo.x1), y1: y.saturating_add(h).min(tudo.y1) };
    if w <= 0 || h <= 0 || r.w() <= 0 || r.h() <= 0 { Err(format!("area {v} fora do sprite de {}x{}", s.w, s.h)) } else { Ok(r) }
}

/// Legenda por índice em uso: cor, rampa e posição nela.
fn legenda(pal: &Palette, usados: &[u8]) -> Value {
    let m: Map<String, Value> = usados
        .iter()
        .map(|&i| {
            let mut v = json!({"cor": hex(pal.rgb(i)), "luz": n2(pal.luma(i))});
            if let Some(k) = pal.ramp_of(i) {
                let r = &pal.ramps[k];
                let p = r.idx.iter().position(|&j| j == i).unwrap_or(0) + 1;
                v["rampa"] = json!(format!("{} {p}/{}", r.name, r.idx.len()));
            }
            (format!("{i:02x}"), v)
        })
        .collect();
    Value::Object(m)
}

pub fn dump(p: &Value) -> Saida {
    let arq = exige(p, "sprite")?;
    let (s, pal) = export::abrir_sprite(Path::new(arq))?;
    let r = area(p.get("area"), &s)?;
    let c = s.crop(r);
    let t = c.to_text();
    let regua: String = (r.x0..r.x1).map(|x| format!("{:02}", x % 100)).collect();
    let mut v = json!({"ok": true, "sprite": arq, "w": s.w, "h": s.h, "area": {"x": r.x0, "y": r.y0, "w": c.w, "h": c.h},
        "formato": "2 dígitos hex por pixel (índice da paleta), '..' transparente; a primeira linha tem y = area.y e a régua mostra x (mod 100)",
        "regua_x": regua, "linhas": t.lines().collect::<Vec<_>>(), "legenda": legenda(&pal, &c.used())});
    if let Some(o) = texto(p, "saida") {
        gravar(Path::new(o), t.as_bytes())?;
        v["saida"] = json!(o);
    }
    Ok((v, export::previa(&c, &pal, PREVIA)))
}

/// Lê o formato do dump, ignorando linhas vazias e comentários com "#" ou ";".
fn ler_texto(t: &str) -> Res<Sprite> {
    let l: Vec<&str> = t.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with(['#', ';'])).collect();
    if l.is_empty() {
        return Err("texto sem linhas de pixels".into());
    }
    Sprite::from_text(&l.join("\n"))
}

fn confere(s: &Sprite, pal: &Palette) -> Res<()> {
    match s.used().last() {
        Some(&m) if m as usize >= pal.colors.len() => Err(format!("índice {m:02x} não existe: a paleta vai de 01 a {:02x}", pal.len())),
        _ => Ok(()),
    }
}

/// Relatório guardado ao lado de um sprite, desde que ele tenha o mesmo tamanho de `s`.
fn relatorio(png: &Path, s: &Sprite) -> Option<Value> {
    let v = io::read_json(png.with_extension("json")).ok()?;
    let (a, _) = export::abrir_sprite(png).ok()?;
    if (a.w, a.h) == (s.w, s.h) { v.get("report").cloned() } else { None }
}

pub fn load(p: &Value) -> Saida {
    let t = match (texto(p, "arquivo"), texto(p, "texto")) {
        (Some(a), None) => {
            let t = std::fs::read_to_string(a).map_err(|e| format!("{a}: {e}"))?;
            // Também aceita o JSON impresso pelo próprio dump.
            match serde_json::from_str::<Value>(&t).ok().and_then(|v| Some(v.get("linhas")?.as_array()?.iter().filter_map(|l| l.as_str()).collect::<Vec<_>>().join("\n"))) {
                Some(l) => l,
                None => t,
            }
        }
        (None, Some(t)) => t.to_string(),
        _ => return Err("load: informe o arquivo ou o texto (um dos dois)".into()),
    };
    let pal = export::abrir_paleta(p.get("paleta").ok_or("falta a paleta")?)?;
    let s = ler_texto(&t)?;
    confere(&s, &pal)?;
    let o = saida_png(p)?;
    // Redesenho do mesmo sprite: as articulações que o pixelize achou continuam valendo.
    let rel = [Some(o.clone()), p["paleta"].as_str().map(|a| PathBuf::from(a).with_extension("png"))].into_iter().flatten().find_map(|f| relatorio(&f, &s));
    let j = gravar_sprite(&o, &s, &pal, rel)?;
    Ok((json!({"ok": true, "saida": caminho(&o), "json": caminho(&j), "w": s.w, "h": s.h, "cores": s.used().len()}), export::previa(&s, &pal, PREVIA)))
}

/// Pontos de uma reta de Bresenham, extremos inclusos.
fn bresenham(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<(i32, i32)> {
    let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
    let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
    let (mut x, mut y, mut e) = (x0, y0, dx + dy);
    let mut o = vec![];
    loop {
        o.push((x, y));
        if x == x1 && y == y1 {
            return o;
        }
        let e2 = 2 * e;
        if e2 >= dy {
            e += dy;
            x += sx;
        }
        if e2 <= dx {
            e += dx;
            y += sy;
        }
    }
}

/// Aplica uma operação. Aceita {"op":"set","x":1,...} e {"set":{"x":1,...}}.
/// Devolve o nome da operação.
pub fn aplicar(s: &mut Sprite, pal: &mut Palette, v: &Value) -> Res<String> {
    let m = v.as_object().ok_or("cada operação deve ser um objeto")?;
    let (nome, a) = match m.get("op").and_then(|o| o.as_str()) {
        Some(n) => (n.to_string(), v.clone()),
        None if m.len() == 1 => m.iter().next().map(|(k, a)| (k.clone(), a.clone())).unwrap_or_default(),
        None => return Err("falta o campo \"op\"".into()),
    };
    // Campo com nome errado passaria despercebido; melhor avisar qual é.
    let campos: &[&str] = match nome.as_str() {
        "set" | "fill" => &["x", "y", "i"],
        "line" => &["x0", "y0", "x1", "y1", "i"],
        "rect" => &["x", "y", "w", "h", "i", "vazado"],
        "replace" => &["de", "para", "area"],
        "ramp" => &["area", "passos", "rampa"],
        "mirror" => &["eixo_x", "de", "area"],
        "outline" => &["i", "dentro"],
        "stamp" => &["x", "y", "texto", "apaga"],
        "recolor" => &["i", "cor"],
        _ => return Err(format!("operação desconhecida '{nome}'; use set, line, rect, fill, replace, ramp, mirror, outline, stamp ou recolor")),
    };
    let am = a.as_object().ok_or_else(|| format!("{nome}: esperava um objeto com {}", campos.join(", ")))?;
    if let Some(k) = am.keys().find(|k| *k != "op" && !campos.contains(&k.as_str())) {
        return Err(format!("{nome}: campo desconhecido '{k}'; aceitos: {}", campos.join(", ")));
    }
    let num = |k: &str| -> Res<i32> { a.get(k).and_then(|v| v.as_i64()).filter(|n| n.abs() < 1 << 20).map(|n| n as i32).ok_or_else(|| format!("{nome}: falta o inteiro '{k}'")) };
    let cor = |k: &str| -> Res<u8> {
        let i = num(k)?;
        if i < 0 || i as usize >= pal.colors.len() { Err(format!("{nome}: {k} = {i} não existe; a paleta vai de 1 a {} (0 apaga)", pal.len())) } else { Ok(i as u8) }
    };
    let (w, h) = (s.w as i32, s.h as i32);
    let no_quadro = |x: i32, y: i32| if x < 0 || y < 0 || x >= w || y >= h { Err(format!("{nome}: ({x},{y}) fora do sprite de {w}x{h}")) } else { Ok(()) };
    match nome.as_str() {
        "set" => {
            let (x, y) = (num("x")?, num("y")?);
            no_quadro(x, y)?;
            s.set(x, y, cor("i")?);
        }
        "line" => {
            let i = cor("i")?;
            bresenham(num("x0")?, num("y0")?, num("x1")?, num("y1")?).into_iter().for_each(|(x, y)| s.set(x, y, i));
        }
        "rect" => {
            let (x, y, lw, lh, i) = (num("x")?, num("y")?, num("w")?, num("h")?, cor("i")?);
            if lw <= 0 || lh <= 0 {
                return Err("rect: w e h devem ser positivos".into());
            }
            for v in y.max(0)..y.saturating_add(lh).min(h) {
                for u in x.max(0)..x.saturating_add(lw).min(w) {
                    if !flag(&a, "vazado") || u == x || v == y || u == x + lw - 1 || v == y + lh - 1 {
                        s.set(u, v, i);
                    }
                }
            }
        }
        "fill" => {
            let (x, y, i) = (num("x")?, num("y")?, cor("i")?);
            no_quadro(x, y)?;
            let de = s.get(x, y);
            if de != i {
                let mut pilha = vec![(x, y)];
                while let Some((x, y)) = pilha.pop() {
                    if x < 0 || y < 0 || x >= w || y >= h || s.get(x, y) != de {
                        continue;
                    }
                    s.set(x, y, i);
                    N4.iter().for_each(|&(dx, dy)| pilha.push((x + dx, y + dy)));
                }
            }
        }
        "replace" => {
            let (de, para, r) = (cor("de")?, cor("para")?, area(a.get("area"), s)?);
            for y in r.y0..r.y1 {
                for x in r.x0..r.x1 {
                    if s.get(x, y) == de {
                        s.set(x, y, para);
                    }
                }
            }
        }
        "ramp" => {
            let (r, passos) = (area(a.get("area"), s)?, num("passos")?);
            let rampa = match a.get("rampa").filter(|v| !v.is_null()) {
                None => None,
                Some(n) => {
                    let nomes: Vec<&str> = pal.ramps.iter().map(|r| r.name.as_str()).collect();
                    Some(nomes.iter().position(|q| n == q).ok_or_else(|| format!("ramp: rampa {n} não existe; há: {}", nomes.join(", ")))?)
                }
            };
            for y in r.y0..r.y1 {
                for x in r.x0..r.x1 {
                    s.set(x, y, pal.shift(s.get(x, y), rampa, passos));
                }
            }
        }
        "mirror" => {
            // Eixo inteiro = entre as colunas eixo-1 e eixo; com .5 = no meio de uma coluna.
            let e2 = a.get("eixo_x").and_then(|v| v.as_f64()).map(|e| (e * 2.0).round() as i32).ok_or("mirror: falta 'eixo_x' (ex.: 16 ou 16.5)")?;
            let da_direita = match a.get("de").and_then(|v| v.as_str()) {
                None | Some("esquerda") => false,
                Some("direita") => true,
                Some(o) => return Err(format!("mirror: 'de' deve ser esquerda ou direita, veio {o}")),
            };
            let r = area(a.get("area"), s)?;
            for y in r.y0..r.y1 {
                for x in r.x0..r.x1 {
                    let o = e2 - 1 - x;
                    // x é destino quando está do lado oposto ao da origem.
                    let destino = if da_direita { x < o } else { x > o };
                    if destino && o >= 0 && o < w {
                        s.set(x, y, s.get(o, y));
                    }
                }
            }
        }
        "outline" => {
            let (i, dentro, b) = (cor("i")?, flag(&a, "dentro"), s.clone());
            for y in 0..h {
                for x in 0..w {
                    if b.opaque(x, y) == dentro && N4.iter().any(|&(dx, dy)| b.opaque(x + dx, y + dy) != dentro) {
                        s.set(x, y, i);
                    }
                }
            }
        }
        "stamp" => {
            let t = match a.get("texto") {
                Some(Value::String(t)) => t.clone(),
                Some(Value::Array(l)) => l.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join("\n"),
                _ => return Err("stamp: 'texto' deve ser um texto no formato do dump ou uma lista de linhas".into()),
            };
            let c = ler_texto(&t).map_err(|e| format!("stamp: {e}"))?;
            confere(&c, pal).map_err(|e| format!("stamp: {e}"))?;
            let (x0, y0) = (num("x")?, num("y")?);
            for y in 0..c.h as i32 {
                for x in 0..c.w as i32 {
                    if c.opaque(x, y) || flag(&a, "apaga") {
                        s.set(x0 + x, y0 + y, c.get(x, y));
                    }
                }
            }
        }
        _ => {
            let i = num("i")?;
            let c = a.get("cor").and_then(|c| c.as_str()).and_then(parse_hex).ok_or("recolor: 'cor' deve ser \"#rrggbb\"")?;
            let n = pal.colors.len() as i32;
            if i < 1 || i > n || i > 255 {
                return Err(format!("recolor: i = {i} não existe; use 1 a {} ou {n} para criar uma cor", n - 1));
            }
            if i == n {
                pal.colors.push(c);
            } else {
                pal.colors[i as usize] = c;
                // A rampa continua valendo do escuro ao claro depois da troca.
                let luz: Vec<f32> = (0..n).map(|k| pal.luma(k as u8)).collect();
                pal.ramps.iter_mut().filter(|r| r.idx.contains(&(i as u8))).for_each(|r| r.idx.sort_by(|&x, &y| luz[x as usize].total_cmp(&luz[y as usize])));
            }
        }
    }
    Ok(nome)
}

pub fn paint(p: &Value) -> Saida {
    let arq = exige(p, "sprite")?;
    let (mut s, mut pal) = export::abrir_sprite(Path::new(arq))?;
    let ops = match p.get("ops") {
        Some(Value::String(t)) if t.trim_start().starts_with(['[', '{']) => serde_json::from_str(t).map_err(|e| format!("ops: {e}"))?,
        Some(Value::String(f)) => io::read_json(f)?,
        Some(v) => v.clone(),
        None => return Err("falta 'ops'".into()),
    };
    let ops = ops.get("ops").cloned().unwrap_or(ops);
    let lista = match ops {
        Value::Array(l) => l,
        v @ Value::Object(_) => vec![v],
        _ => return Err("ops deve ser uma lista de operações".into()),
    };
    if lista.is_empty() {
        return Err("lista de operações vazia".into());
    }
    let mut feitas = vec![];
    for (k, v) in lista.iter().enumerate() {
        let antes = s.clone();
        // Uma operação errada cancela tudo: nada é gravado pela metade.
        let nome = aplicar(&mut s, &mut pal, v).map_err(|e| format!("operação {k}: {e} (nada foi gravado)"))?;
        let mudou = antes.px.iter().zip(&s.px).filter(|(a, b)| a != b).count();
        feitas.push(json!({"op": nome, "mudou": mudou}));
    }
    let o = saida_png(p)?;
    // Mantém o relatório do pixelize quando o sprite é regravado no mesmo lugar.
    let rel = io::read_json(Path::new(arq).with_extension("json")).ok().and_then(|v| v.get("report").cloned());
    if io::read_json(o.with_extension("json")).is_ok_and(|v| export::e_sheet(&v)) {
        return Err(format!("{}: é a imagem de um sheet; grave com outro nome para não perder o JSON dele", o.display()));
    }
    let j = gravar_sprite(&o, &s, &pal, rel)?;
    let v = json!({"ok": true, "saida": caminho(&o), "json": caminho(&j), "operacoes": feitas, "cores": s.used().len(),
        "lint": crate::lint::resumo(&crate::lint::estatico(&s, &pal))});
    Ok((v, export::previa(&s, &pal, PREVIA)))
}

/// Quadro de amostras: uma linha por rampa (ou 16 cores por linha, sem rampas).
fn amostras(pal: &Palette) -> Sprite {
    const L: i32 = 8;
    let mut linhas: Vec<Vec<u8>> = pal.ramps.iter().map(|r| r.idx.clone()).collect();
    if linhas.is_empty() {
        linhas = (1..pal.colors.len()).map(|i| i as u8).collect::<Vec<_>>().chunks(16).map(|c| c.to_vec()).collect();
    }
    let col = linhas.iter().map(|l| l.len()).max().unwrap_or(1).max(1) as i32;
    let mut s = Sprite::new((col * L) as usize, (linhas.len().max(1) as i32 * (L + 2) - 2) as usize);
    for (y, l) in linhas.iter().enumerate() {
        for (x, &i) in l.iter().enumerate() {
            for k in 0..L * L {
                s.set(x as i32 * L + k % L, y as i32 * (L + 2) + k / L, i);
            }
        }
    }
    s
}

pub fn palette(p: &Value) -> Saida {
    let (mut pal, sprite) = match texto(p, "sprite") {
        Some(f) if f.to_lowercase().ends_with(".png") => match export::abrir_sprite(Path::new(f)) {
            Ok((s, q)) => (q, Some(s)),
            Err(_) => (export::abrir_paleta(&json!(f))?, None),
        },
        Some(f) => (export::abrir_paleta(&json!(f))?, None),
        None if p.get("gerar").is_some() => (Palette::default(), None),
        None => return Err("palette: informe o sprite ou use --gerar \"#rrggbb\"".into()),
    };
    let mut v = json!({"ok": true});
    if let Some(c) = texto(p, "gerar") {
        let base = parse_hex(c).ok_or_else(|| format!("gerar: cor inválida '{c}'"))?;
        let n = inteiro(p, "passos", 2, 16)?.unwrap_or(5);
        let g = |k: &str, padrao: f32| numero(p, k, 0.0, 360.0).map(|v| v.unwrap_or(padrao));
        let cores = pf_core::palette::hue_shifted_ramp(base, n, g("matiz_sombra", 285.0)?, g("matiz_luz", 95.0)?, g("desvio", 25.0)?);
        let k = pal.add_ramp(texto(p, "nome").unwrap_or("nova"), &cores, 0.0);
        if pal.ramps[k].idx.iter().any(|&i| i == 0) {
            return Err("não há espaço na paleta para a rampa nova".into());
        }
        v["gerada"] = json!({"nome": pal.ramps[k].name, "cores": cores.iter().map(|&c| hex(c)).collect::<Vec<_>>(), "indices": pal.ramps[k].idx});
    }
    if !flag(p, "rampas") {
        let mut uso = [0usize; 256];
        sprite.iter().for_each(|s| s.px.iter().for_each(|&i| uso[i as usize] += 1));
        v["cores"] = (1..pal.colors.len())
            .map(|i| {
                let c = pal.colors[i];
                let l = oklch(c);
                let mut e = json!({"i": i, "hex": format!("{i:02x}"), "cor": hex(c), "luz": n2(l[0]), "croma": n2(l[1]), "matiz": l[2].round() as i32});
                if sprite.is_some() {
                    e["px"] = json!(uso[i]);
                }
                e
            })
            .collect();
    }
    v["rampas"] = pal.ramps.iter().map(|r| json!({"nome": r.name, "indices": r.idx, "cores": r.idx.iter().map(|&i| hex(pal.rgb(i))).collect::<Vec<_>>()})).collect();
    v["qtde"] = json!(pal.len());
    if let Some(o) = texto(p, "saida") {
        gravar_json(Path::new(o), &json!({"palette": pal.to_json()}))?;
        v["saida"] = json!(o);
    }
    Ok((v, export::previa(&amostras(&pal), &pal, 512)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::tests::pasta;

    fn pal() -> Palette {
        Palette::from_colors(&[[20, 20, 24], [90, 90, 96], [170, 170, 176], [250, 250, 252]])
    }
    fn tela() -> Sprite {
        Sprite::new(8, 6)
    }
    fn faz(s: &mut Sprite, v: Value) {
        aplicar(s, &mut pal(), &v).unwrap();
    }
    fn conta(s: &Sprite, i: u8) -> usize {
        s.px.iter().filter(|&&p| p == i).count()
    }

    #[test]
    fn set_line_rect() {
        let mut s = tela();
        faz(&mut s, json!({"op": "set", "x": 3, "y": 2, "i": 4}));
        assert_eq!((s.get(3, 2), s.count_opaque()), (4, 1));
        faz(&mut s, json!({"set": {"x": 3, "y": 2, "i": 0}}));
        assert_eq!(s.count_opaque(), 0);
        faz(&mut s, json!({"op": "line", "x0": 0, "y0": 0, "x1": 7, "y1": 3, "i": 2}));
        assert_eq!((conta(&s, 2), s.get(0, 0), s.get(7, 3)), (8, 2, 2));
        assert_eq!(bresenham(5, 4, 5, 4), vec![(5, 4)]);
        let mut volta = bresenham(7, 3, 0, 0);
        volta.reverse();
        assert_eq!(volta.len(), 8);
        for w in volta.windows(2) {
            assert!((w[1].0 - w[0].0).abs() <= 1 && (w[1].1 - w[0].1).abs() <= 1);
        }
        let mut s = tela();
        faz(&mut s, json!({"op": "rect", "x": 1, "y": 1, "w": 4, "h": 3, "i": 3}));
        assert_eq!(conta(&s, 3), 12);
        faz(&mut s, json!({"op": "rect", "x": 1, "y": 1, "w": 4, "h": 3, "i": 1, "vazado": true}));
        assert_eq!((conta(&s, 1), conta(&s, 3)), (10, 2));
        faz(&mut s, json!({"op": "rect", "x": 6, "y": 4, "w": 50, "h": 50, "i": 4}));
        assert_eq!(conta(&s, 4), 4);
    }

    #[test]
    fn fill_replace_ramp() {
        let mut s = tela();
        faz(&mut s, json!({"op": "rect", "x": 1, "y": 1, "w": 5, "h": 4, "i": 1, "vazado": true}));
        faz(&mut s, json!({"op": "fill", "x": 2, "y": 2, "i": 3}));
        assert_eq!((conta(&s, 3), conta(&s, 1)), (6, 14));
        faz(&mut s, json!({"op": "fill", "x": 0, "y": 0, "i": 2})); // fora do quadro fechado
        assert_eq!((conta(&s, 2), conta(&s, 3), conta(&s, 0)), (48 - 20, 6, 0));
        faz(&mut s, json!({"op": "replace", "de": 3, "para": 4, "area": [2, 2, 2, 1]}));
        assert_eq!((conta(&s, 4), conta(&s, 3)), (2, 4));
        faz(&mut s, json!({"op": "replace", "de": 3, "para": 4}));
        assert_eq!(conta(&s, 3), 0);
        let mut s = tela();
        s.px.fill(2);
        faz(&mut s, json!({"op": "ramp", "area": "0,0,4,6", "passos": 1}));
        assert_eq!((s.get(0, 0), s.get(3, 5), s.get(4, 0)), (3, 3, 2));
        faz(&mut s, json!({"op": "ramp", "area": {"x": 0, "y": 0, "w": 8, "h": 6}, "passos": -9}));
        assert_eq!(conta(&s, 1), 48);
        assert!(aplicar(&mut s, &mut pal(), &json!({"op": "ramp", "passos": 1, "rampa": "nao_ha"})).is_err());
    }

    #[test]
    fn mirror_nos_dois_tipos_de_eixo() {
        let mut s = tela();
        s.set(0, 0, 1);
        s.set(3, 1, 2);
        s.set(6, 2, 3); // lado direito é substituído
        faz(&mut s, json!({"op": "mirror", "eixo_x": 4}));
        assert_eq!((s.get(7, 0), s.get(4, 1), s.get(6, 2)), (1, 2, 0));
        let mut s = tela();
        s.set(3, 0, 4); // coluna central não muda
        s.set(5, 1, 2);
        faz(&mut s, json!({"op": "mirror", "eixo_x": 3.5, "de": "direita"}));
        assert_eq!((s.get(3, 0), s.get(1, 1), s.get(5, 1)), (4, 2, 2));
    }

    #[test]
    fn outline_stamp_recolor() {
        let mut s = tela();
        faz(&mut s, json!({"op": "rect", "x": 2, "y": 2, "w": 3, "h": 2, "i": 3}));
        let mut d = s.clone();
        faz(&mut s, json!({"op": "outline", "i": 1}));
        assert_eq!((conta(&s, 1), conta(&s, 3)), (10, 6));
        faz(&mut d, json!({"op": "rect", "x": 1, "y": 1, "w": 4, "h": 4, "i": 3}));
        faz(&mut d, json!({"op": "outline", "i": 1, "dentro": true}));
        assert_eq!((conta(&d, 1), conta(&d, 3)), (12, 4));
        let mut s = tela();
        s.px.fill(2);
        faz(&mut s, json!({"op": "stamp", "x": 1, "y": 1, "texto": "03..\n..04"}));
        assert_eq!((s.get(1, 1), s.get(2, 1), s.get(2, 2)), (3, 2, 4));
        faz(&mut s, json!({"op": "stamp", "x": 1, "y": 1, "texto": ["03..", "..04"], "apaga": true}));
        assert_eq!(s.get(2, 1), 0);
        let mut p = pal();
        aplicar(&mut s, &mut p, &json!({"op": "recolor", "i": 1, "cor": "#ffffff"})).unwrap();
        assert_eq!(p.rgb(1), [255; 3]);
        assert!(p.ramps.iter().all(|r| r.idx.windows(2).all(|w| p.luma(w[0]) <= p.luma(w[1]))));
        aplicar(&mut s, &mut p, &json!({"op": "recolor", "i": 5, "cor": "#102030"})).unwrap();
        assert_eq!(p.len(), 5);
    }

    #[test]
    fn erros_das_operacoes() {
        for (v, trecho) in [
            (json!({"op": "voar"}), "desconhecida"),
            (json!({"op": "set", "x": 1, "y": 1, "i": 9}), "paleta vai de 1 a 4"),
            (json!({"op": "set", "x": 80, "y": 1, "i": 1}), "fora do sprite"),
            (json!({"op": "set", "x": 1, "i": 1}), "falta o inteiro 'y'"),
            (json!({"op": "set", "x": 1, "y": 1, "cor": 1}), "campo desconhecido"),
            (json!({"op": "recolor", "i": 1, "cor": "azul"}), "#rrggbb"),
            (json!({"op": "stamp", "x": 0, "y": 0, "texto": "09"}), "não existe"),
            (json!({"x": 0, "y": 0}), "falta o campo"),
            (json!(3), "objeto"),
            (json!({"op": "ramp", "area": "90,0,4,4", "passos": 1}), "fora do sprite"),
        ] {
            let e = aplicar(&mut tela(), &mut pal(), &v).unwrap_err();
            assert!(e.contains(trecho), "{v}: {e}");
        }
    }

    #[test]
    fn dump_load_paint_e_palette_em_arquivo() {
        let d = pasta("pixels");
        let (a, b, t) = (d.join("a.png"), d.join("b.png"), d.join("a.txt"));
        let s = |p: &std::path::PathBuf| p.to_str().unwrap().to_string();
        let r = load(&json!({"texto": "..01\n0204", "paleta": "#141418,#5a5a60,#aaaab0,#fafafc", "saida": s(&a)})).unwrap();
        assert_eq!((&r.0["w"], &r.0["cores"]), (&json!(2), &json!(3)));
        assert!(r.1.unwrap().starts_with(&[0x89, b'P', b'N', b'G']));
        let v = dump(&json!({"sprite": s(&a), "saida": s(&t)})).unwrap().0;
        assert_eq!(v["linhas"], json!(["..01", "0204"]));
        assert_eq!(v["legenda"]["04"]["cor"], "#fafafc");
        load(&json!({"arquivo": s(&t), "paleta": s(&a), "saida": s(&b)})).unwrap();
        assert_eq!(export::abrir_sprite(&a).unwrap(), export::abrir_sprite(&b).unwrap());
        // As articulações guardadas pelo pixelize seguem com o sprite; em outro tamanho, não valem.
        let (f, pal) = export::abrir_sprite(&a).unwrap();
        gravar_sprite(&a, &f, &pal, Some(json!({"pose": [["nariz", 1.0, 0.0, 0.9]]}))).unwrap();
        load(&json!({"arquivo": s(&t), "paleta": s(&a), "saida": s(&d.join("c.png"))})).unwrap();
        assert_eq!(io::read_json(d.join("c.json")).unwrap()["report"]["pose"][0][0], "nariz");
        load(&json!({"texto": "010203", "paleta": s(&a), "saida": s(&d.join("e.png"))})).unwrap();
        assert!(io::read_json(d.join("e.json")).unwrap().get("report").is_none());
        assert_eq!(dump(&json!({"sprite": s(&a), "area": "1,0,1,2"})).unwrap().0["linhas"], json!(["01", "04"]));
        let v = paint(&json!({"sprite": s(&a), "ops": [{"op": "set", "x": 0, "y": 0, "i": 3}], "saida": s(&a)})).unwrap().0;
        assert_eq!(v["operacoes"][0]["mudou"], 1);
        // Erro no meio da lista não grava nada.
        let antes = std::fs::read(&a).unwrap();
        assert!(paint(&json!({"sprite": s(&a), "ops": [{"op": "set", "x": 1, "y": 0, "i": 2}, {"op": "x"}], "saida": s(&a)})).unwrap_err().contains("operação 1"));
        assert_eq!(std::fs::read(&a).unwrap(), antes);
        let v = palette(&json!({"sprite": s(&a), "gerar": "#c04030", "passos": 6, "nome": "capa"})).unwrap().0;
        assert_eq!(v["gerada"]["cores"].as_array().unwrap().len(), 6);
        assert_eq!(v["cores"].as_array().unwrap().len(), v["qtde"].as_u64().unwrap() as usize);
        assert!(palette(&json!({})).is_err());
        assert!(load(&json!({"texto": "09", "paleta": "#141418", "saida": s(&b)})).is_err());
        std::fs::remove_dir_all(d).unwrap();
    }
}
