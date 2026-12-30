//! Saída para jogos: sprite sheet indexado + JSON no formato "array" do Aseprite, com uma
//! chave extra "pixelforce" (pivô, eventos, origem do movimento, paleta com rampas, luz).

use pf_core::{io, Anim, AnimEvent, Frame, Palette, Ramp, Res, Rgba, Sprite};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// JSON compacto e legível: o que cabe em ~110 colunas fica numa linha só.
pub fn formatar(v: &Value) -> String {
    fn rec(v: &Value, nivel: usize, o: &mut String) {
        let curto = v.to_string();
        if curto.chars().count() + nivel * 2 <= 110 {
            o.push_str(&curto);
            return;
        }
        let pad = "  ".repeat(nivel + 1);
        match v {
            Value::Array(a) => {
                o.push_str("[\n");
                for (i, x) in a.iter().enumerate() {
                    o.push_str(&pad);
                    rec(x, nivel + 1, o);
                    o.push_str(if i + 1 < a.len() { ",\n" } else { "\n" });
                }
                o.push_str(&"  ".repeat(nivel));
                o.push(']');
            }
            Value::Object(m) => {
                o.push_str("{\n");
                for (i, (k, x)) in m.iter().enumerate() {
                    o.push_str(&format!("{pad}{}: ", json!(k)));
                    rec(x, nivel + 1, o);
                    o.push_str(if i + 1 < m.len() { ",\n" } else { "\n" });
                }
                o.push_str(&"  ".repeat(nivel));
                o.push('}');
            }
            _ => o.push_str(&curto),
        }
    }
    let mut v = v.clone();
    io::arredondar(&mut v);
    let mut o = String::new();
    rec(&v, 0, &mut o);
    o
}

pub fn gravar(p: &Path, dados: &[u8]) -> Res<()> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    std::fs::write(p, dados).map_err(|e| format!("{}: {e}", p.display()))
}

pub fn gravar_json(p: &Path, v: &Value) -> Res<()> {
    gravar(p, (formatar(v) + "\n").as_bytes())
}

/// Arredonda para 2 casas ao escrever números em JSON.
pub fn n2(v: f32) -> f64 {
    (v as f64 * 100.0).round() / 100.0
}

pub fn caminho(p: &Path) -> String {
    p.display().to_string().replace('\\', "/")
}

/// `alvo` escrito para um arquivo que mora em `pasta`: relativo, para valer de onde quer que se leia
/// e as duas pastas poderem mudar de lugar juntas. Em outro disco, o caminho inteiro.
pub fn visto_de(pasta: &Path, alvo: &Path) -> String {
    let (Ok(p), Ok(a)) = (std::path::absolute(pasta), std::path::absolute(alvo)) else { return caminho(alvo) };
    let (p, a): (Vec<_>, Vec<_>) = (p.components().collect(), a.components().collect());
    let n = p.iter().zip(&a).take_while(|(x, y)| x == y).count();
    let sobe = if n == 0 { 0 } else { p.len() - n };
    caminho(&std::iter::repeat_n(std::path::Component::ParentDir, sobe).chain(a[n..].iter().copied()).collect::<PathBuf>())
}

/// Converte imagem comum em sprite indexado sem mexer nas cores. Devolve também as
/// posições que não couberam em 255 cores e as que têm transparência parcial.
pub fn indexar(im: &Rgba) -> (Sprite, Palette, Vec<usize>, Vec<usize>) {
    let mut conta: HashMap<[u8; 3], usize> = HashMap::new();
    let mut parcial = vec![];
    for (i, p) in im.px.iter().enumerate() {
        if p[3] != 0 && p[3] != 255 {
            parcial.push(i);
        }
        if p[3] >= 128 {
            *conta.entry([p[0], p[1], p[2]]).or_default() += 1;
        }
    }
    let mut cores: Vec<([u8; 3], usize)> = conta.into_iter().collect();
    cores.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let dentro: Vec<[u8; 3]> = cores.iter().take(255).map(|c| c.0).collect();
    let labs: Vec<[f32; 3]> = dentro.iter().map(|&c| pf_core::color::oklab(c)).collect();
    let mut mapa: HashMap<[u8; 3], (u8, bool)> = dentro.iter().enumerate().map(|(i, &c)| (c, (i as u8 + 1, false))).collect();
    for &(c, _) in cores.iter().skip(255) {
        let l = pf_core::color::oklab(c);
        let perto = (0..labs.len()).min_by(|&a, &b| pf_core::color::dist_lab(labs[a], l).total_cmp(&pf_core::color::dist_lab(labs[b], l))).unwrap_or(0);
        mapa.insert(c, (perto as u8 + 1, true));
    }
    let mut s = Sprite::new(im.w, im.h);
    let mut fora = vec![];
    for (i, p) in im.px.iter().enumerate() {
        if p[3] >= 128 {
            let (k, f) = mapa[&[p[0], p[1], p[2]]];
            s.px[i] = k;
            if f {
                fora.push(i);
            }
        }
    }
    (s, Palette::from_colors(&dentro), fora, parcial)
}

/// Paleta dentro de um JSON da ferramenta: na raiz, em "palette" ou em "pixelforce.palette".
pub fn paleta_do_json(v: &Value) -> Res<Palette> {
    let p = v.get("palette").or_else(|| v.get("pixelforce").and_then(|p| p.get("palette"))).unwrap_or(v);
    if let Some(a) = p.as_array() {
        return Palette::from_json(&json!({"colors": a}));
    }
    Palette::from_json(p)
}

/// Abre um PNG indexado e recupera as rampas do .json ao lado, inclusive o do sheet.
pub fn abrir_sprite(p: &Path) -> Res<(Sprite, Palette)> {
    let (s, mut pal) = io::load_png(p)?;
    if let Some(q) = std::fs::read_to_string(p.with_extension("json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| paleta_do_json(&v).ok()) {
        if q.colors[1..] == pal.colors[1..] {
            pal.ramps = q.ramps;
        }
    }
    Ok((s, pal))
}

/// Paleta a partir de .json, .hex, sprite, imagem comum ou lista "#rrggbb,...".
pub fn abrir_paleta(v: &Value) -> Res<Palette> {
    let cores = |t: &str| -> Option<Palette> {
        let c: Option<Vec<_>> = t.split([',', '\n', ' ', ';']).map(str::trim).filter(|s| !s.is_empty()).map(pf_core::color::parse_hex).collect();
        c.filter(|c| !c.is_empty() && c.len() <= 255).map(|c| Palette::from_colors(&c))
    };
    let Some(t) = v.as_str() else { return paleta_do_json(v) };
    if let Some(p) = cores(t) {
        return Ok(p);
    }
    let p = Path::new(t);
    match p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase().as_str() {
        "json" => paleta_do_json(&io::read_json(p)?).map_err(|e| format!("{t}: {e}")),
        "hex" | "txt" => cores(&std::fs::read_to_string(p).map_err(|e| format!("{t}: {e}"))?).ok_or_else(|| format!("{t}: esperava uma cor hex por linha (até 255)")),
        _ => abrir_sprite(p).map(|r| r.1).or_else(|_| {
            let (_, pal, fora, _) = indexar(&io::load_rgba(p)?);
            if fora.is_empty() { Ok(pal) } else { Err(format!("{t}: tem mais de 255 cores; passe antes pelo pixelize")) }
        }),
    }
}

/// Junta as paletas de várias animações numa só. Os índices da base não mudam; cores novas
/// entram na ordem das ações, então o resultado não depende de qual thread terminou antes.
pub fn unificar(base: &Palette, partes: Vec<(Anim, Palette)>) -> Res<(Vec<Anim>, Palette)> {
    let mut fim = base.clone();
    let mut anims = vec![];
    for (mut a, pal) in partes {
        let mut mapa = [0u8; 256];
        for (i, &c) in pal.colors.iter().enumerate().skip(1) {
            let k = if base.colors.get(i) == Some(&c) { Some(i) } else { fim.colors.iter().skip(1).position(|&d| d == c).map(|k| k + 1) };
            mapa[i] = match k {
                Some(k) => k as u8,
                None if fim.colors.len() < 256 => {
                    fim.colors.push(c);
                    (fim.colors.len() - 1) as u8
                }
                None => return Err(format!("{}: as rampas de efeito passam de 255 cores; reduza as cores do sprite", a.name)),
            };
        }
        for f in &mut a.frames {
            if let Some(&i) = f.sprite.px.iter().find(|&&i| i as usize >= pal.colors.len()) {
                return Err(format!("{}: quadro usa o índice {i}, que não existe na paleta", a.name));
            }
            f.sprite.px.iter_mut().for_each(|p| *p = mapa[*p as usize]);
        }
        for r in &pal.ramps {
            let idx: Vec<u8> = r.idx.iter().map(|&i| mapa[i as usize]).collect();
            if fim.ramps.iter().any(|q| q.idx == idx) {
                continue;
            }
            let (mut nome, mut k) = (r.name.clone(), 2);
            while fim.ramps.iter().any(|q| q.name == nome) {
                nome = format!("{}_{k}", r.name);
                k += 1;
            }
            fim.ramps.push(Ramp { name: nome, idx, trama: r.trama });
        }
        anims.push(a);
    }
    Ok((anims, fim))
}

/// Põe todas as animações em quadros do mesmo tamanho com o pivô no mesmo ponto, para o
/// jogo poder fatiar o sheet em grade e trocar de ação sem o personagem pular.
pub fn uniformizar(anims: &mut [Anim]) {
    const MARGEM: i32 = 1; // evita que um quadro vaze no vizinho com filtro de textura
    let (mut e, mut t, mut d, mut b) = (0, 0, 1, 1);
    for a in anims.iter() {
        for q in a.frames.iter().filter_map(|f| f.sprite.bbox()) {
            e = e.max(a.pivot.0 - q.x0);
            t = t.max(a.pivot.1 - q.y0);
            d = d.max(q.x1 - a.pivot.0);
            b = b.max(q.y1 - a.pivot.1);
        }
    }
    let (e, t, d, b) = (e + MARGEM, t + MARGEM, d + MARGEM, b + MARGEM);
    for a in anims {
        let (dx, dy) = (e - a.pivot.0, t - a.pivot.1);
        for f in &mut a.frames {
            f.sprite = f.sprite.crop(pf_core::Rect { x0: -dx, y0: -dy, x1: e + d - dx, y1: t + b - dy });
        }
        for v in &mut a.events {
            v.x += dx;
            v.y += dy;
        }
        a.pivot = (e, t);
    }
}

/// Monta o sheet (uma linha por ação) e o JSON. `extra` entra dentro de "pixelforce".
pub fn montar(nome: &str, anims: &[Anim], pal: &Palette, extra: Map<String, Value>) -> Res<(Sprite, Value)> {
    let f0 = &anims.iter().find_map(|a| a.frames.first()).ok_or("nenhum quadro para montar o sheet")?.sprite;
    let (w, h) = (f0.w, f0.h);
    if anims.iter().any(|a| a.frames.is_empty() || a.frames.iter().any(|f| (f.sprite.w, f.sprite.h) != (w, h))) {
        return Err("quadros vazios ou de tamanhos diferentes no mesmo sheet".into());
    }
    // Uma linha por ação; só cenas longas quebram, para o sheet caber numa textura de 4096 px.
    let col = anims.iter().map(|a| a.frames.len()).max().unwrap_or(1).min((4096 / w).max(1));
    let linhas: usize = anims.iter().map(|a| a.frames.len().div_ceil(col)).sum();
    let mut folha = Sprite::new(col * w, linhas * h);
    let (mut frames, mut tags, mut por_tag, mut lin) = (vec![], vec![], Map::new(), 0);
    for a in anims {
        if por_tag.contains_key(&a.name) {
            return Err(format!("ação '{}' repetida no sheet", a.name));
        }
        let de = frames.len();
        for (i, f) in a.frames.iter().enumerate() {
            let (x, y) = (i % col * w, (lin + i / col) * h);
            folha.blit(&f.sprite, x as i32, y as i32);
            frames.push(json!({
                // Só o número do quadro: é o que o createFromAseprite do Phaser espera.
                "filename": frames.len().to_string(),
                "frame": {"x": x, "y": y, "w": w, "h": h}, "rotated": false, "trimmed": false,
                "spriteSourceSize": {"x": 0, "y": 0, "w": w, "h": h}, "sourceSize": {"w": w, "h": h}, "duration": f.ms
            }));
        }
        let vel = n2(a.speed_px_s);
        let mut tag = json!({"name": a.name, "from": de, "to": frames.len() - 1, "direction": "forward",
            "data": json!({"loop": a.looped, "speed_px_s": vel}).to_string()});
        if !a.looped {
            tag["repeat"] = json!("1");
        }
        tags.push(tag);
        let ev: Vec<Value> = a.events.iter().map(|e| json!({"nome": e.name, "quadro": e.frame, "x": e.x, "y": e.y})).collect();
        por_tag.insert(a.name.clone(), json!({"loop": a.looped, "pivot": {"x": a.pivot.0, "y": a.pivot.1}, "speed_px_s": vel,
            "origem": a.source, "eventos": ev, "linha": lin, "quadros": a.frames.len()}));
        lin += a.frames.len().div_ceil(col);
    }
    let mut pf = extra;
    pf.insert("nome".into(), json!(nome));
    pf.insert("quadro".into(), json!({"w": w, "h": h}));
    pf.insert("pivot".into(), json!({"x": anims[0].pivot.0, "y": anims[0].pivot.1}));
    pf.insert("tags".into(), Value::Object(por_tag));
    pf.insert("palette".into(), pal.to_json());
    let meta = json!({"app": "pixelforce", "version": env!("CARGO_PKG_VERSION"), "image": format!("{nome}.png"), "format": "I8",
        "size": {"w": folha.w, "h": folha.h}, "scale": "1", "frameTags": tags});
    Ok((folha, json!({"frames": frames, "meta": meta, "pixelforce": pf})))
}

pub struct Folha {
    pub anims: Vec<Anim>,
    pub pal: Palette,
    pub json: Value,
    pub png: PathBuf,
}

pub fn e_sheet(v: &Value) -> bool {
    v.get("frames").is_some() && v.get("meta").is_some()
}

/// Lê de volta um sheet (o nosso ou um exportado pelo Aseprite no formato Array).
pub fn ler_sheet(p: &Path) -> Res<Folha> {
    let v = io::read_json(p)?;
    let erro = |m: &str| format!("{}: {m}", p.display());
    let quadros = v.get("frames").and_then(|f| f.as_array()).ok_or_else(|| erro("sem lista 'frames' (exporte como Array, não Hash)"))?;
    let img = v["meta"]["image"].as_str().ok_or_else(|| erro("sem meta.image"))?;
    let png = p.parent().unwrap_or(Path::new("")).join(img);
    let (s, mut pal) = match io::load_png(&png) {
        Ok(r) => r,
        Err(_) => {
            let (s, pal, ..) = indexar(&io::load_rgba(&png)?);
            (s, pal)
        }
    };
    if let Ok(q) = paleta_do_json(&v) {
        if q.colors[1..] == pal.colors[1..] {
            pal.ramps = q.ramps;
        }
    }
    let num = |v: &Value, k: &str| v.get(k).and_then(|n| n.as_i64()).map(|n| n as i32);
    let caixa = |v: Option<&Value>| -> Option<[i32; 4]> {
        let v = v?;
        Some([num(v, "x").unwrap_or(0), num(v, "y").unwrap_or(0), num(v, "w")?, num(v, "h")?])
    };
    let mut fr = vec![];
    for (i, q) in quadros.iter().enumerate() {
        let r = caixa(q.get("frame")).ok_or_else(|| erro(&format!("quadro {i} sem 'frame'")))?;
        if r[0] < 0 || r[1] < 0 || r[2] <= 0 || r[3] <= 0 || (r[0] + r[2]) as usize > s.w || (r[1] + r[3]) as usize > s.h {
            return Err(erro(&format!("quadro {i} fora da imagem")));
        }
        let parte = s.crop(pf_core::Rect { x0: r[0], y0: r[1], x1: r[0] + r[2], y1: r[1] + r[3] });
        let fonte = caixa(q.get("sourceSize")).unwrap_or(r);
        let desl = caixa(q.get("spriteSourceSize")).unwrap_or([0; 4]);
        let mut cel = Sprite::new(fonte[2].max(0) as usize, fonte[3].max(0) as usize);
        cel.blit(&parte, desl[0], desl[1]);
        fr.push(Frame { sprite: cel, ms: num(q, "duration").unwrap_or(100).max(0) as u32 });
    }
    let vazio = vec![];
    let tags = v["meta"]["frameTags"].as_array().unwrap_or(&vazio);
    let faixas: Vec<(String, usize, usize)> = if tags.is_empty() {
        vec![(p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(), 0, fr.len().saturating_sub(1))]
    } else {
        tags.iter().map(|t| Some((t["name"].as_str()?.to_string(), t["from"].as_u64()? as usize, t["to"].as_u64()? as usize))).collect::<Option<_>>().ok_or_else(|| erro("frameTags inválido"))?
    };
    let mut anims = vec![];
    for (nome, de, ate) in faixas {
        if de > ate || ate >= fr.len() {
            return Err(erro(&format!("tag '{nome}' aponta para quadros que não existem")));
        }
        let t = &v["pixelforce"]["tags"][&nome];
        let frames = fr[de..=ate].to_vec();
        let piv = t.get("pivot").map(|p| (num(p, "x").unwrap_or(0), num(p, "y").unwrap_or(0))).unwrap_or((frames[0].sprite.w as i32 / 2, frames[0].sprite.h as i32));
        let events = t["eventos"].as_array().unwrap_or(&vazio).iter().filter_map(|e| Some(AnimEvent { frame: num(e, "quadro")? as usize, name: e["nome"].as_str()?.into(), x: num(e, "x")?, y: num(e, "y")? })).collect();
        anims.push(Anim { name: nome, frames, looped: t["loop"].as_bool().unwrap_or(true), events, pivot: piv, speed_px_s: t["speed_px_s"].as_f64().unwrap_or(0.0) as f32, source: t["origem"].as_str().unwrap_or("").into() });
    }
    Ok(Folha { anims, pal, json: v, png })
}

/// Folha de contato: quadros espaçados por igual de cada ação, para caber numa prévia.
pub fn contato(anims: &[Anim], max: usize) -> Option<Sprite> {
    let f0 = &anims.first()?.frames.first()?.sprite;
    let (w, h) = (f0.w.max(1), f0.h.max(1));
    let (col, lin) = ((max / w).clamp(1, 12), (max / h).clamp(1, 16));
    if let [a] = anims {
        // Uma ação só: aproveita as linhas para mostrar mais quadros.
        let n = a.frames.len().min(col * lin.min(4));
        let mut o = Sprite::new(n.min(col) * w, n.div_ceil(col) * h);
        (0..n).for_each(|k| o.blit(&a.frames[k * a.frames.len() / n].sprite, (k % col * w) as i32, (k / col * h) as i32));
        return Some(o);
    }
    let anims = &anims[..anims.len().min(lin)];
    let usa = anims.iter().map(|a| a.frames.len().min(col)).max()?;
    let mut o = Sprite::new(usa * w, anims.len() * h);
    for (y, a) in anims.iter().enumerate() {
        let n = a.frames.len().min(col);
        for x in 0..n {
            o.blit(&a.frames[x * a.frames.len() / n].sprite, (x * w) as i32, (y * h) as i32);
        }
    }
    Some(o)
}

/// Imagem para conferir animações a olho: cada ação recortada no que ocupa e ampliada em escala
/// inteira, com o nome em cima e um rótulo embaixo de cada quadro.
/// `faixa`: cada quadro é uma direção ou uma peça, e nenhum pode faltar.
pub fn conferencia(anims: &[Anim], pal: &Palette, max: usize, faixa: bool, rotulo: &dyn Fn(usize, usize) -> String) -> Option<Vec<u8>> {
    use pf_ui::{largura, texto, Fonte::Pequena};
    let mut pal = pal.clone();
    let (fundo, claro, fraco) = (pal.ensure([70, 70, 82], 0.03), pal.ensure([246, 246, 250], 0.05), pal.ensure([176, 176, 192], 0.05));
    let caixa = |a: &Anim| a.frames.iter().filter_map(|f| f.sprite.bbox()).reduce(|a, b| a.union(&b)).unwrap_or(pf_core::Rect { x0: 0, y0: 0, x1: 1, y1: 1 });
    let caixas: Vec<pf_core::Rect> = anims.iter().map(caixa).collect();
    // (ação, x, y, colunas (quadro, largura)) na maior escala em que tudo cabe.
    type Bloco = (usize, usize, usize, Vec<(usize, usize)>);
    let arrumar = |k: usize, n: usize| -> (Vec<Bloco>, usize, usize) {
        let num = if k == 1 { 1 } else { 2 };
        let (mut l, mut x, mut y, mut alt, mut larg) = (vec![], 0usize, 0usize, 0usize, 0usize);
        for (i, a) in anims.iter().enumerate() {
            let n = a.frames.len().min(n);
            let col: Vec<(usize, usize)> = (0..n).map(|j| j * a.frames.len() / n).map(|j| (j, (caixas[i].w() as usize * k).max(largura(Pequena, &rotulo(i, j)) as usize * num) + 8)).collect();
            let w = col.iter().map(|c| c.1).sum::<usize>().max(largura(Pequena, &a.name) as usize * 2) + 14;
            let h = 28 + caixas[i].h() as usize * k + 10 * num + 10;
            if x > 0 && x + w > max {
                (x, y, alt) = (0, y + alt, 0);
            }
            l.push((i, x, y, col));
            (x, alt) = (x + w, alt.max(h));
            larg = larg.max(x);
        }
        (l, larg, y + alt)
    };
    let planos = [(4, 8), (3, 8), (3, 6), (2, 8), (2, 6), (2, 4), (1, 8), (1, 6), (1, 4)];
    let (k, (blocos, w, h)) = planos.iter().filter(|p| !faixa || p.1 == 8).map(|&(k, n)| (k, arrumar(k, n))).find(|(_, p)| p.1 <= max && p.2 <= max).unwrap_or_else(|| (1, arrumar(1, if faixa { 8 } else { 4 })));
    let mut o = Sprite::new(w.min(max * 2), h.min(max * 2));
    o.px.fill(fundo);
    let num = if k == 1 { 1 } else { 2 };
    let escreve = |o: &mut Sprite, x: usize, y: usize, s: &str, cor: u8, e: usize| {
        let mut t = Sprite::new(largura(Pequena, s).max(1) as usize, 12);
        texto(&mut t, Pequena, 0, 3, s, cor, None);
        o.blit(&t.scale_int(e), x as i32, y as i32 - 3 * e as i32);
    };
    for (i, x, y, col) in blocos {
        escreve(&mut o, x + 6, y + 8, &anims[i].name, claro, 2);
        let (mut cx, base) = (x + 6, y + 28);
        for (j, lc) in col {
            let q = anims[i].frames[j].sprite.crop(caixas[i]).scale_int(k);
            o.blit(&q, (cx + (lc - 8 - q.w.min(lc - 8)) / 2) as i32, base as i32);
            escreve(&mut o, cx, base + q.h + 4, &rotulo(i, j), fraco, num);
            cx += lc;
        }
    }
    io::encode_indexed(&o, &pal).ok()
}

/// Todos os quadros de uma ação, ampliados: uma linha por direção, com o nome dela à esquerda, e o número de
/// cada quadro em cima. Sai em mais de uma imagem quando uma só ficaria pequena demais para conferir.
/// Grava em `previas/` e devolve os caminhos.
pub fn gravar_previas(pasta: &Path, base: &str, l: &[Anim], dirs: &[String], pal: &Palette) -> Res<Vec<String>> {
    let folhas = folhas_de_quadros(base, l, dirs, pal);
    let varias = folhas.len() > 1;
    folhas
        .into_iter()
        .enumerate()
        .map(|(i, (s, q))| {
            let f = pasta.join("previas").join(if varias { format!("{base}_{}.png", i + 1) } else { format!("{base}.png") });
            gravar(&f, &io::encode_indexed(&s, &q)?)?;
            Ok(caminho(&f))
        })
        .collect()
}

/// Lado máximo das imagens para olhar: acima disso quem lê recebe a imagem encolhida, e o pixel se perde.
const OLHO: usize = 1560;

fn folhas_de_quadros(titulo: &str, l: &[Anim], dirs: &[String], pal: &Palette) -> Vec<(Sprite, Palette)> {
    use pf_ui::{largura, texto, Fonte::Pequena};
    let mut pal = pal.clone();
    let (fundo, claro, fraco) = (pal.ensure([70, 70, 82], 0.03), pal.ensure([246, 246, 250], 0.05), pal.ensure([176, 176, 192], 0.05));
    let caixas: Vec<pf_core::Rect> = l.iter().map(|a| a.frames.iter().filter_map(|f| f.sprite.bbox()).reduce(|a, b| a.union(&b)).unwrap_or(pf_core::Rect { x0: 0, y0: 0, x1: 1, y1: 1 })).collect();
    let n = l.iter().map(|a| a.frames.len()).max().unwrap_or(0);
    if n == 0 {
        return vec![];
    }
    let (goteira, topo, num) = (dirs.iter().map(|d| largura(Pequena, d) as usize * 2).max().unwrap_or(0).max(24) + 14, 34usize, 18usize);
    // `de..ate`: direções desta imagem; `c`: quadros por linha.
    let tamanho = |de: usize, ate: usize, k: usize, c: usize| {
        let larg = caixas[de..ate].iter().map(|b| b.w() as usize).max().unwrap_or(1) * k + 8;
        let alt: usize = caixas[de..ate].iter().map(|b| b.h() as usize * k + 8).sum::<usize>() * n.div_ceil(c);
        (goteira + larg * c + 6, topo + num + alt + 6, larg)
    };
    // Menos imagens primeiro, depois a maior ampliação; abaixo de 2x só quando nada mais cabe.
    let mut plano = None;
    'acha: for (k, m) in [(4, 1), (3, 1), (2, 1), (2, 2), (2, 4), (1, 1), (1, 2), (1, 4), (1, 8)] {
        let por = l.len().div_ceil(m);
        for linhas in 1..=3usize {
            let c = n.div_ceil(linhas);
            if (0..l.len()).step_by(por).all(|d| { let (w, h, _) = tamanho(d, (d + por).min(l.len()), k, c); w <= OLHO && h <= OLHO }) {
                plano = Some((k, por, c));
                break 'acha;
            }
        }
    }
    let (k, por, c) = plano.unwrap_or((1, 1, n.min(8)));
    let escreve = |o: &mut Sprite, x: usize, y: usize, s: &str, cor: u8| {
        let mut t = Sprite::new(largura(Pequena, s).max(1) as usize, 12);
        texto(&mut t, Pequena, 0, 3, s, cor, None);
        o.blit(&t.scale_int(2), x as i32, y as i32 - 6);
    };
    (0..l.len())
        .step_by(por)
        .map(|de| {
            let ate = (de + por).min(l.len());
            let (w, h, larg) = tamanho(de, ate, k, c);
            let mut o = Sprite::new(w.max(largura(Pequena, titulo) as usize * 2 + 16), h);
            o.px.fill(fundo);
            escreve(&mut o, 8, 8, titulo, claro);
            (0..c).for_each(|j| escreve(&mut o, goteira + j * larg + 2, topo, &j.to_string(), fraco));
            let mut y = topo + num;
            for d in de..ate {
                for linha in 0..n.div_ceil(c) {
                    escreve(&mut o, 8, y + 4, &dirs[d], claro);
                    if linha > 0 {
                        escreve(&mut o, 8, y + 20, &format!("+{}", linha * c), fraco);
                    }
                    for j in 0..c {
                        if let Some(f) = l[d].frames.get(linha * c + j) {
                            let q = f.sprite.crop(caixas[d]).scale_int(k);
                            o.blit(&q, (goteira + j * larg + (larg - 8 - q.w) / 2) as i32, y as i32);
                        }
                    }
                    y += caixas[d].h() as usize * k + 8;
                }
            }
            (o, pal.clone())
        })
        .collect()
}

/// PNG ampliado em memória, limitado a cerca de `max` pixels de lado.
pub fn previa(s: &Sprite, pal: &Palette, max: usize) -> Option<Vec<u8>> {
    let k = (max / s.w.max(s.h).max(1)).clamp(1, 12);
    io::encode_indexed(&s.scale_int(k), pal).ok()
}

/// GIF ampliado em escala inteira, com fundo escuro neutro.
pub fn gravar_gif(p: &Path, a: &Anim, pal: &Palette) -> Res<()> {
    let f = &a.frames.first().ok_or("animação sem quadros")?.sprite;
    // Cenas largas ganham mais espaço que um personagem sozinho.
    let alvo = if f.w > 2 * f.h { 960 } else { 540 };
    io::save_gif(p, a, pal, (alvo / f.w.max(f.h).max(1)).clamp(1, 6), Some([38, 36, 48]))
}

/// Grava só o sheet e o JSON, sem GIFs. Devolve os caminhos.
pub fn gravar_folha(pasta: &Path, nome: &str, anims: &[Anim], pal: &Palette, extra: Map<String, Value>) -> Res<Value> {
    let (folha, j) = montar(nome, anims, pal, extra)?;
    let (png, jp) = (pasta.join(format!("{nome}.png")), pasta.join(format!("{nome}.json")));
    io::save_png(&png, &folha, pal)?;
    gravar_json(&jp, &j)?;
    Ok(json!({"sheet": caminho(&png), "json": caminho(&jp), "tamanho": {"w": folha.w, "h": folha.h}, "quadro": j["pixelforce"]["quadro"], "pivot": j["pixelforce"]["pivot"]}))
}

/// Grava sheet, JSON e um GIF por ação. Devolve os caminhos.
pub fn gravar_sheet(pasta: &Path, nome: &str, anims: &[Anim], pal: &Palette, extra: Map<String, Value>) -> Res<Value> {
    use rayon::prelude::*;
    let mut v = gravar_folha(pasta, nome, anims, pal, extra)?;
    let gifs = anims
        .par_iter()
        .map(|a| {
            let g = pasta.join("gifs").join(format!("{}.gif", a.name));
            gravar_gif(&g, a, pal)?;
            Ok(caminho(&g))
        })
        .collect::<Res<Vec<String>>>()?;
    v["gifs"] = json!(gifs);
    Ok(v)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Boneco simples de `n` quadros que balança; pivô nos pés.
    pub fn anim(nome: &str, n: usize, w: usize, h: usize, cor: u8) -> Anim {
        let frames = (0..n)
            .map(|k| {
                let mut s = Sprite::new(w, h);
                for y in 2..h as i32 - 2 {
                    for x in 3..w as i32 - 3 {
                        s.set(x + (k % 2) as i32, y, if y < h as i32 / 2 { cor } else { 1 });
                    }
                }
                Frame { sprite: s, ms: 80 + 10 * k as u32 }
            })
            .collect();
        Anim { name: nome.into(), frames, looped: nome != "attack", events: vec![AnimEvent { frame: n - 1, name: "golpe".into(), x: 4, y: 5 }], pivot: (w as i32 / 2, h as i32 - 2), speed_px_s: 12.345, source: "teste".into() }
    }

    fn pal() -> Palette {
        Palette::from_colors(&[[20, 18, 30], [120, 60, 50], [240, 200, 140]])
    }

    pub fn pasta(nome: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("pf_cli_{}_{nome}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn caminho_gravado_conta_da_pasta_do_arquivo() {
        let v = |p: &str, a: &str| visto_de(Path::new(p), Path::new(a));
        assert_eq!(v("arte/maga", "arte/maga/modelo.json"), "modelo.json");
        assert_eq!(v("arte/telas", "arte/maga/maga_idle.json"), "../maga/maga_idle.json");
        assert_eq!(v("./arte/x/../telas", "modelos/a.glb"), "../../modelos/a.glb");
        #[cfg(windows)]
        assert_eq!(v("e:/jogo", "Z:/modelos/a.glb"), "Z:/modelos/a.glb");
    }

    #[test]
    fn quadros_nao_se_sobrepoem_e_tags_cobrem_tudo() {
        let mut a = vec![anim("idle", 4, 16, 24, 2), anim("walk", 8, 20, 26, 3), anim("attack", 6, 40, 30, 2)];
        uniformizar(&mut a);
        let (folha, j) = montar("heroi", &a, &pal(), Map::new()).unwrap();
        let r: Vec<[i64; 4]> = j["frames"].as_array().unwrap().iter().map(|f| ["x", "y", "w", "h"].map(|k| f["frame"][k].as_i64().unwrap())).collect();
        assert_eq!(r.len(), 18);
        for (i, a) in r.iter().enumerate() {
            assert!(a[0] >= 0 && a[1] >= 0 && a[0] + a[2] <= folha.w as i64 && a[1] + a[3] <= folha.h as i64);
            for b in &r[..i] {
                assert!(a[0] + a[2] <= b[0] || b[0] + b[2] <= a[0] || a[1] + a[3] <= b[1] || b[1] + b[3] <= a[1], "{a:?} x {b:?}");
            }
        }
        let mut coberto = vec![0; r.len()];
        for t in j["meta"]["frameTags"].as_array().unwrap() {
            assert_eq!(t["direction"], "forward");
            for c in &mut coberto[t["from"].as_u64().unwrap() as usize..=t["to"].as_u64().unwrap() as usize] {
                *c += 1;
            }
        }
        assert!(coberto.iter().all(|&c| c == 1), "{coberto:?}");
        assert_eq!(j["meta"]["format"], "I8");
        assert_eq!(j["meta"]["size"], json!({"w": folha.w, "h": folha.h}));
    }

    #[test]
    fn cena_longa_quebra_linha_e_volta_igual() {
        let d = pasta("longa");
        let a = [anim("skill", 60, 200, 40, 2)];
        gravar_sheet(&d, "s", &a, &pal(), Map::new()).unwrap();
        let f = ler_sheet(&d.join("s.json")).unwrap();
        assert_eq!(f.anims[0].frames, a[0].frames);
        assert_eq!(f.json["meta"]["size"], json!({"w": 4000, "h": 120}));
        assert_eq!(contato(&a, 1500).map(|s| (s.w, s.h)), Some((1400, 160)));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn uniformizar_mantem_pixels_em_relacao_ao_pivo() {
        let antes = vec![anim("idle", 3, 16, 24, 2), anim("walk", 2, 31, 27, 3)];
        let mut depois = antes.clone();
        uniformizar(&mut depois);
        assert_eq!(depois[0].pivot, depois[1].pivot);
        for (a, b) in antes.iter().zip(&depois) {
            for (f, g) in a.frames.iter().zip(&b.frames) {
                assert_eq!(f.sprite.count_opaque(), g.sprite.count_opaque());
                for y in -40..40 {
                    for x in -40..40 {
                        assert_eq!(f.sprite.get(a.pivot.0 + x, a.pivot.1 + y), g.sprite.get(b.pivot.0 + x, b.pivot.1 + y));
                    }
                }
            }
            assert_eq!((a.events[0].x - a.pivot.0, a.events[0].y - a.pivot.1), (b.events[0].x - b.pivot.0, b.events[0].y - b.pivot.1));
        }
    }

    #[test]
    fn sheet_ida_e_volta_com_rampa_de_efeito() {
        let d = pasta("sheet");
        let mut p = pal();
        p.add_ramp("fogo", &[[90, 20, 30], [230, 120, 40], [255, 240, 160]], 0.0);
        let mut a = vec![anim("idle", 4, 16, 24, 2), anim("attack", 5, 22, 30, 6)];
        uniformizar(&mut a);
        let r = gravar_sheet(&d, "heroi", &a, &p, Map::new()).unwrap();
        assert_eq!(r["gifs"].as_array().unwrap().len(), 2);
        let f = ler_sheet(&d.join("heroi.json")).unwrap();
        assert_eq!(f.pal, p, "rampas de efeito devem sobreviver");
        assert_eq!(f.anims.len(), 2);
        for (x, y) in f.anims.iter().zip(&a) {
            assert_eq!((&x.name, &x.frames, x.looped, x.pivot, &x.events, &x.source), (&y.name, &y.frames, y.looped, y.pivot, &y.events, &y.source));
            assert!((x.speed_px_s - y.speed_px_s).abs() < 0.01);
        }
        assert_eq!(abrir_sprite(&d.join("heroi.png")).unwrap().1, p);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn unificar_preserva_cores_e_nao_depende_da_ordem_interna() {
        let base = pal();
        let (mut p1, mut p2) = (base.clone(), base.clone());
        p1.add_ramp("fogo", &[[90, 20, 30], [255, 240, 160]], 0.0);
        p2.add_ramp("aco", &[[70, 80, 95]], 0.0);
        p2.add_ramp("fogo", &[[90, 20, 30], [255, 240, 160]], 0.0);
        let (a1, a2) = (anim("a", 2, 16, 24, 4), anim("b", 2, 16, 24, 5));
        let (f, q) = unificar(&base, vec![(a1.clone(), p1.clone()), (a2.clone(), p2.clone())]).unwrap();
        assert_eq!(q.colors[..4], base.colors[..]);
        assert_eq!(q.len(), 6);
        assert_eq!(f[0].frames[0].sprite.to_rgba(&q), a1.frames[0].sprite.to_rgba(&p1));
        assert_eq!(f[1].frames[0].sprite.to_rgba(&q), a2.frames[0].sprite.to_rgba(&p2));
        assert_eq!(q.ramp("fogo").unwrap().idx.len(), 2);
        assert!(q.ramp("aco").is_some());
        // Índice inexistente e estouro de paleta viram erro claro.
        assert!(unificar(&base, vec![(anim("x", 1, 16, 24, 99), base.clone())]).is_err());
        let mut cheia = base.clone();
        cheia.colors.extend((0..252).map(|i| [i as u8, 255, 0]));
        let mut outra = cheia.clone();
        outra.colors[255] = [1, 2, 3];
        assert!(unificar(&cheia, vec![(a1, outra)]).unwrap_err().contains("255"));
    }

    /// Todo quadro de toda direção aparece, ampliado, e nenhuma imagem passa do que se enxerga inteiro.
    #[test]
    fn previa_mostra_todos_os_quadros() {
        let dirs: Vec<String> = pf_volume::DIRECOES.iter().map(|d| d.0.into()).collect();
        for (n, w, h, max) in [(8usize, 40usize, 80usize, 1usize), (12, 120, 100, 4), (16, 200, 160, 8)] {
            let l: Vec<Anim> = dirs.iter().map(|d| anim(&format!("walk_{d}"), n, w, h, 2)).collect();
            let v = folhas_de_quadros("heroi_walk", &l, &dirs, &pal());
            assert!((1..=max).contains(&v.len()), "{} imagens para {n} quadros de {w}x{h}", v.len());
            // A cor do boneco (2) só existe nele: a soma ampliada diz se faltou algum quadro.
            let k = (1..=4usize).find(|k| v.iter().map(|s| s.0.px.iter().filter(|&&p| p == 2).count()).sum::<usize>() == k * k * l.iter().flat_map(|a| &a.frames).map(|f| f.sprite.px.iter().filter(|&&p| p == 2).count()).sum::<usize>());
            assert!(k.is_some(), "{n} quadros de {w}x{h}: faltou desenho");
            assert!(v.iter().all(|s| s.0.w <= OLHO && s.0.h <= OLHO));
        }
    }

    #[test]
    fn erros_de_montagem() {
        let a = vec![anim("idle", 2, 16, 24, 2), anim("idle", 2, 16, 24, 2)];
        assert!(montar("x", &a, &pal(), Map::new()).unwrap_err().contains("repetida"));
        let a = vec![anim("idle", 2, 16, 24, 2), anim("walk", 2, 17, 24, 2)];
        assert!(montar("x", &a, &pal(), Map::new()).is_err());
        assert!(montar("x", &[], &pal(), Map::new()).is_err());
    }

    #[test]
    fn indexar_e_paletas_de_varios_formatos() {
        let mut im = Rgba::new(20, 20);
        for (i, p) in im.px.iter_mut().enumerate() {
            *p = [(i % 300 % 256) as u8, (i / 256) as u8, 7, 255];
        }
        im.px[5][3] = 100;
        let (s, p, fora, parcial) = indexar(&im);
        assert_eq!((p.len(), parcial), (255, vec![5]));
        assert!(!fora.is_empty() && s.px.iter().all(|&i| (i as usize) < p.colors.len()));
        assert_eq!(abrir_paleta(&json!("#102030,#ffffff")).unwrap().len(), 2);
        assert_eq!(abrir_paleta(&json!({"colors": ["#102030"]})).unwrap().len(), 1);
        assert_eq!(paleta_do_json(&json!(["#102030", "#aabbcc"])).unwrap().len(), 2);
        assert!(abrir_paleta(&json!("nao_existe.json")).is_err());
        assert!(abrir_paleta(&json!("nao_existe.png")).is_err());
    }

    #[test]
    fn json_formatado_continua_igual() {
        let v = json!({"a": vec![1; 80], "b": {"c": "x".repeat(200), "d": [{"e": null}, "aspas \" e \\"]}, "vazio": {}});
        let t = formatar(&v);
        assert_eq!(serde_json::from_str::<Value>(&t).unwrap(), v);
        assert!(t.lines().count() > 3);
    }
}
