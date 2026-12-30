//! Lógica dos comandos. Cada um recebe parâmetros JSON e devolve (relatório, prévia PNG),
//! para a linha de comando, o MCP e o demo usarem exatamente o mesmo código.

use crate::args::{lista, numeros};
use crate::export::{self, caminho, gravar_json, n2};
use crate::{bicho, criar, demo, gallery, geradores, guide, item, lint, mapa, modelo3d, pixels, ui, vitrine};
use pf_core::{io, Anim, Dither, Palette, Res, Sprite};
use pf_motion::{Clip, ClipOpt, Library};
use pf_rig::{RenderOpt, Rig};
use pf_vision::{Mode, PixelizeOpt};
use rayon::prelude::*;
use serde_json::{json, Map, Value};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};

/// "Três lobos", "dois guardas".
pub const UM_SO: &str = "uma folha é de um só: o jogo repete a mesma quantas vezes quiser. Se eles devem ser diferentes entre si, faça um pedido para cada";

/// A saída de quem não acha outra palavra.
pub const TIRE: &str = "O que não dá para desenhar ou não faz falta: tire da frase, e conte a quem pediu";

pub type Saida = Res<(Value, Option<Vec<u8>>)>;

/// Lado máximo das prévias devolvidas à IA.
pub const PREVIA: usize = 1024;

/// Roda o comando. Com `motor`, deixa na pasta de saída os arquivos da engine; e sempre guarda ali
/// o veredito, para o `lint` da entrega e o `exportar` cobrarem o que ficou reprovado.
pub fn executar(nome: &str, p: &Value) -> Saida {
    // Aqui os nomes já passaram por `args`. Um teste que chama direto não pode errar calado.
    #[cfg(test)]
    crate::args::achar(nome).unwrap().normalizar(p).unwrap();
    let (mut v, png) = rodar(nome, p)?;
    let pasta = texto(p, "saida").map(Path::new).filter(|s| v["ok"] == json!(true) && s.is_dir());
    if let Some(s) = pasta.filter(|_| texto(p, "motor").is_some()) {
        let g = crate::godot::na_pasta(s)?;
        // Um veredito só: arte ruim ou arquivo ruim reprovam do mesmo jeito.
        if g["aprovado"] == json!(false) {
            v["aprovado"] = json!(false);
            let mut c = v["conserto"].as_array().cloned().unwrap_or_default();
            c.extend(g["conserto"].as_array().cloned().unwrap_or_default());
            v["conserto"] = json!(c);
        }
        v["godot"] = g;
    }
    if let Some(s) = pasta.filter(|_| v["aprovado"].is_boolean() && nome != "exportar") {
        lint::anotar(s, nome, &v);
    }
    Ok((v, png))
}

fn rodar(nome: &str, p: &Value) -> Saida {
    match nome {
        "analyze" => analyze(p),
        "pixelize" => pixelize(p),
        "rig" => rig(p),
        "animate" => animate(p),
        "vfx" => vfx(p),
        "skill" => vitrine::skill(p),
        "luz" => vitrine::luz(p),
        "camera" => vitrine::camera(p),
        "criar" => criar::criar(p),
        "item" => item::item(p),
        "bicho" => bicho::bicho(p),
        "exportar" => crate::godot::exportar(p),
        "volume" => geradores::volume(p),
        "modelo3d" => modelo3d::modelo3d(p),
        "vestir" => modelo3d::vestir(p),
        "viva" => geradores::viva(p),
        "mapa" => mapa::mapa(p),
        "paisagem" => geradores::paisagem(p),
        "ui" => ui::ui(p),
        "lint" => lint::comando(p),
        "guide" => guide::comando(p),
        "dump" => pixels::dump(p),
        "load" => pixels::load(p),
        "paint" => pixels::paint(p),
        "palette" => pixels::palette(p),
        "demo" => demo::comando(p),
        "gallery" => gallery::comando(p),
        _ => Err(format!("comando desconhecido: {nome}")),
    }
}

/// Um defeito num quadro ou personagem não pode derrubar o lote nem o servidor MCP.
pub fn protegido<T>(f: impl FnOnce() -> Res<T>) -> Res<T> {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|e| {
        let m = e.downcast_ref::<String>().map(|s| s.as_str()).or_else(|| e.downcast_ref::<&str>().copied()).unwrap_or("sem detalhe");
        Err(format!("falha interna: {m}"))
    })
}

pub fn texto<'a>(p: &'a Value, k: &str) -> Option<&'a str> {
    p.get(k).and_then(|v| v.as_str())
}
pub fn exige<'a>(p: &'a Value, k: &str) -> Res<&'a str> {
    texto(p, k).ok_or_else(|| format!("falta o parâmetro '{k}'"))
}
pub fn flag(p: &Value, k: &str) -> bool {
    p.get(k).and_then(|v| v.as_bool()).unwrap_or(false)
}
/// Inteiro dentro da faixa, com erro legível.
pub fn inteiro(p: &Value, k: &str, min: i64, max: i64) -> Res<Option<usize>> {
    match p.get(k).filter(|v| !v.is_null()) {
        None => Ok(None),
        Some(v) => v.as_i64().filter(|n| (min..=max).contains(n)).map(|n| Some(n as usize)).ok_or_else(|| format!("{k}: esperava inteiro de {min} a {max}, veio {v}")),
    }
}
pub fn numero(p: &Value, k: &str, min: f64, max: f64) -> Res<Option<f32>> {
    match p.get(k).filter(|v| !v.is_null()) {
        None => Ok(None),
        Some(v) => v.as_f64().filter(|n| (min..=max).contains(n)).map(|n| Some(n as f32)).ok_or_else(|| format!("{k}: esperava número de {min} a {max}, veio {v}")),
    }
}

/// Pasta do PixelForce: na pasta atual e acima dela; depois, a partir do executável.
/// Um jogo costuma ter `assets/` e `characters/` próprios, então o sinal é a pasta de mocap que só existe aqui.
pub fn achar_raiz() -> Option<PathBuf> {
    let partidas = [std::env::current_dir().ok(), std::env::current_exe().ok()];
    partidas.into_iter().flatten().find_map(|p| p.ancestors().find(|a| a.join("assets/mocap/cmu").is_dir()).map(|a| a.to_path_buf()))
}

pub fn radical(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "sprite".into())
}

/// Pasta assets/ do projeto: movimentos e modelos de rede.
pub fn pasta_assets(p: &Value) -> Option<PathBuf> {
    texto(p, "assets").map(PathBuf::from).or_else(|| achar_raiz().map(|r| r.join("assets")))
}

fn analyze(p: &Value) -> Saida {
    let im = io::load_rgba(exige(p, "imagem")?)?;
    let mut v = json!({"ok": true, "imagem": p["imagem"], "analise": pf_vision::analyze(&im)});
    let Some(a) = pasta_assets(p).filter(|a| !flag(p, "sem_redes") && pf_neural::tem_pose(a)) else { return Ok((v, None)) };
    // Há uma pessoa? Diz onde estão as articulações e qual dos dois caminhos seguir.
    match protegido(|| pf_neural::pessoa(&a, &im)) {
        Ok(None) => {
            v["humanoide"] = json!({"achou": false});
            if v["analise"]["tipo"] == "imagem_hd" {
                v["analise"]["sugestao"] = json!([
                    "Lugar: pixelize com --cena --altura 224, depois viva",
                    "Bicho ou objeto: bicho \"<espécie e cor>\" ou item \"<nome:cor>\", que desenham do zero em todos os ângulos; pixelize --altura 96 converte só este lado",
                ]);
            }
        }
        Ok(Some(q)) => {
            let conf = |l: &[&str]| { let c: Vec<f32> = q.juntas.iter().filter(|j| l.iter().any(|k| j.0.starts_with(k))).map(|j| j.3).collect(); c.iter().sum::<f32>() / c.len().max(1) as f32 };
            v["humanoide"] = json!({"achou": true, "confianca": n2(conf(&["ombro", "quadril"])), "corpo_inteiro": conf(&["joelho", "tornozelo"]) >= 0.30,
                "articulacoes": q.juntas.iter().map(|q| (q.0.clone(), json!([q.1.round(), q.2.round(), n2(q.3)]))).collect::<Map<String, Value>>()});
            if (q.im.w, q.im.h) != (im.w, im.h) {
                v["humanoide"]["em"] = json!(format!("pixels do sprite nativo, de {}x{}", q.im.w, q.im.h));
            }
            v["analise"]["sugestao"] = json!([
                format!("8 direções, para jogo: criar \"<o que se vê: raça ou ofício, cabelo, roupa, arma>\" --imagem {} -o <pasta>. Personagem novo com as cores desta imagem", texto(p, "imagem").unwrap_or("<imagem>")),
                format!("Só este lado, com o desenho da própria imagem: {}; depois rig e animate", v["analise"]["sugestao"].as_str().unwrap_or("pixelize")),
            ]);
        }
        Err(e) => v["humanoide"] = json!({"erro": e}),
    }
    Ok((v, None))
}

pub fn opcoes_pixelize(p: &Value) -> Res<PixelizeOpt> {
    let mut o = PixelizeOpt::default();
    if let Some(m) = texto(p, "modo") {
        o.mode = match m {
            "auto" => Mode::Auto,
            "grid" => Mode::Grid,
            "redraw" => Mode::Redraw,
            _ => return Err(format!("modo '{m}' não existe; use auto, grid ou redraw")),
        };
    }
    if let Some(d) = texto(p, "dither") {
        o.dither = Dither::parse(d).ok_or_else(|| format!("dither '{d}' não existe; use nenhum, xadrez, bayer2 ou bayer4"))?;
    }
    if let Some(h) = inteiro(p, "altura", 8, 2048)? {
        o.height = Some(h);
    }
    // Céu e água têm degradês longos: sem pontilhado viram faixas. Personagem fica liso.
    if flag(p, "cena") && texto(p, "dither").is_none() {
        o.dither = Dither::Xadrez;
    }
    if let Some(c) = inteiro(p, "cores", 2, 255)? {
        o.colors = c;
    }
    if let Some(s) = numero(p, "saturacao", 0.0, 4.0)? {
        o.saturation = s;
    }
    if let Some(m) = numero(p, "matiz", 0.0, 2.0)? {
        o.hue_shift = m;
    }
    if let Some(m) = numero(p, "vivacidade", 0.0, 2.0)? {
        o.vivid = m;
    }
    if let Some(q) = p.get("paleta").filter(|v| !v.is_null()) {
        o.palette = Some(export::abrir_paleta(q)?);
    }
    o.subject = !flag(p, "cena");
    o.outline = !flag(p, "sem_contorno");
    // Simplificar apaga textura miúda: ajuda em roupa e metal, estraga folhagem de cenário.
    match numero(p, "simplificar", 0.0, 4.0)? {
        Some(s) => o.simplify = s,
        None if !o.subject => o.simplify = 0.0,
        None => {}
    }
    if let Some(m) = p.get("mascara").filter(|v| !v.is_null()) {
        o.mask = Some(poligono(m)?);
    }
    for (k, l) in [("manter", &mut o.keep), ("tirar", &mut o.drop)] {
        if let Some(v) = p.get(k).filter(|v| !v.is_null()) {
            *l = poligonos(v).map_err(|e| e.replacen("mascara", k, 1))?;
        }
    }
    if let Some(r) = p.get("recorte").filter(|v| !v.is_null()) {
        let n = numeros(r, &["x0", "y0", "x1", "y1"]).map_err(|e| format!("recorte: {e}"))?;
        let [Some(a), Some(b), Some(c), Some(d)] = n[..] else { return Err(format!("recorte: esperava x0,y0,x1,y1 em fração, veio {r}")) };
        if n.iter().flatten().any(|v| !(0.0..=1.0).contains(v)) || a >= c || b >= d {
            return Err(format!("recorte: use frações de 0 a 1 com x0 < x1 e y0 < y1, veio {r}"));
        }
        o.crop = Some([a, b, c, d]);
    }
    Ok(o)
}

/// Um ou mais polígonos: "x,y;x,y;x,y|x,y;..." ou [[[x,y],...], ...].
fn poligonos(v: &Value) -> Res<Vec<Vec<[f32; 2]>>> {
    match v {
        Value::String(s) => s.split('|').filter(|t| !t.trim().is_empty()).map(|t| poligono(&json!(t.trim()))).collect(),
        Value::Array(a) if a.first().is_some_and(|p| p[0].is_array()) => a.iter().map(poligono).collect(),
        v => Ok(vec![poligono(v)?]),
    }
}

/// Polígono em fração da imagem: "x,y;x,y;x,y" ou [[x,y],...].
fn poligono(v: &Value) -> Res<Vec<[f32; 2]>> {
    let pontos: Vec<Value> = match v {
        Value::String(s) => s.split([';', ' ']).filter(|t| !t.is_empty()).map(|t| json!(t)).collect(),
        Value::Array(a) => a.clone(),
        _ => vec![],
    };
    let l = pontos
        .iter()
        .map(|t| match numeros(t, &["x", "y"]).map_err(|e| format!("mascara: {e}"))?[..] {
            [Some(x), Some(y)] if (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y) => Ok([x, y]),
            _ => Err(format!("mascara: cada ponto é x,y em fração de 0 a 1 (x / largura, y / altura), veio {t}")),
        })
        .collect::<Res<Vec<_>>>()?;
    if l.len() < 3 { Err("mascara: são precisos 3 pontos ou mais, como \"0.2,0.1;0.8,0.1;0.5,0.9\"".into()) } else { Ok(l) }
}

/// Grava o sprite com o .json ao lado (paleta com rampas) e devolve o caminho do .json.
pub fn gravar_sprite(png: &Path, s: &Sprite, pal: &Palette, report: Option<Value>) -> Res<PathBuf> {
    if s.w == 0 || s.h == 0 {
        return Err("sprite vazio".into());
    }
    io::save_png(png, s, pal)?;
    let j = png.with_extension("json");
    let mut v = json!({"palette": pal.to_json()});
    if let Some(r) = report {
        v["report"] = r;
    }
    gravar_json(&j, &v)?;
    Ok(j)
}

/// Caminho de saída que obrigatoriamente é PNG (outra extensão esconderia o formato).
pub fn saida_png(p: &Value) -> Res<PathBuf> {
    let o = PathBuf::from(exige(p, "saida")?);
    if o.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) { Ok(o) } else { Err(format!("{}: a saída precisa terminar em .png", o.display())) }
}

/// Área em manchas de até 6 pixels, em %, acima da qual o desenho lê como mosaico. Medido:
/// 15 sprites limpos dão de 9 a 21; as fotos de armadura, de 24 a 38.
const PICADO_MAX: f32 = 23.0;

fn pixelize(p: &Value) -> Saida {
    let img = exige(p, "imagem")?;
    let out = saida_png(p)?;
    if caminho(Path::new(img)) == caminho(&out) {
        return Err("a saída não pode ser a própria imagem original".into());
    }
    let (im, opt) = (io::load_rgba(img)?, opcoes_pixelize(p)?);
    let (mut r, pose) = match pasta_assets(p).filter(|_| !flag(p, "sem_redes")) {
        Some(a) => pf_neural::converter(&a, &im, &opt),
        None => pf_vision::pixelize(&im, &opt).map(|r| (r, vec![])),
    }
    .map_err(|e| format!("pixelize de {img}: {e}"))?;
    if !pose.is_empty() {
        // O comando rig parte destas articulações, já em pixels do sprite.
        r.report["pose"] = pose.iter().map(|(n, x, y, c)| json!([n, n2(*x), n2(*y), n2(*c)])).collect();
    }
    let j = gravar_sprite(&out, &r.sprite, &r.palette, Some(r.report.clone()))?;
    let x4 = out.with_file_name(format!("{}_x4.png", radical(&out)));
    io::save_preview(&x4, &r.sprite, &r.palette, 4, None)?;
    let regras = lint::estatico(&r.sprite, &r.palette);
    let mut v = json!({"ok": true, "saida": caminho(&out), "json": caminho(&j), "previa": caminho(&x4), "w": r.sprite.w, "h": r.sprite.h,
        "cores": r.sprite.used().len(), "lint": lint::resumo(&regras), "report": r.report});
    // Foto cheia de textura vira mosaico. As regras não pegam, porque nenhum pixel fica sozinho; quem opera
    // precisa saber que há caminho melhor.
    let picado = lint::picado(&r.sprite);
    if opt.subject && picado > PICADO_MAX && r.sprite.count_opaque() > 1200 && r.report["metodo"].as_str().is_some_and(|m| m.starts_with("redesenho")) {
        let gente = r.report["pose"].is_array();
        v["avisos"] = json!([format!("textura demais para este tamanho: {picado:.0}% do desenho são manchas de até 6 pixels, e sprite limpo fica abaixo de {PICADO_MAX:.0}%. {}", if gente {
            format!("Para personagem de jogo, redesenhe em vez de converter: criar \"<o que se vê: raça ou ofício, cabelo, roupa, arma>\" --imagem {img} -o <pasta>. Simplificar esconde este aviso, mas apaga rosto, elmo e dobras")
        } else {
            "Se for bicho ou objeto, descreva em bicho ou item, que desenham do zero; se for lugar, use --cena".to_string()
        })]);
    }
    lint::veredito_da_imagem(&mut v, &[(radical(&out), regras)]);
    Ok((v, export::previa(&r.sprite, &r.palette, PREVIA)))
}

/// Articulações que o pixelize guardou ao lado do sprite (vazio se não houver).
fn pose_do_sprite(sprite: &Path) -> Vec<pf_rig::PontoPose> {
    let v = io::read_json(sprite.with_extension("json")).unwrap_or(Value::Null);
    let l = v["report"]["pose"].as_array().cloned().unwrap_or_default();
    l.iter().filter_map(|q| Some((q[0].as_str()?.to_string(), q[1].as_f64()? as f32, q[2].as_f64()? as f32, q[3].as_f64()? as f32))).collect()
}

/// Sprite que não veio do pixelize (desenhado à mão, ou gravado pelo load): a rede olha o próprio
/// sprite, ampliado sobre fundo neutro. Vazio se ela não reconhecer uma pessoa.
fn pose_no_sprite(assets: &Path, s: &Sprite, pal: &Palette) -> Res<Vec<pf_rig::PontoPose>> {
    let k = (512 / s.w.max(s.h).max(1)).clamp(2, 12);
    let m = s.h * k / 8;
    let mut im = pf_core::Rgba::new(s.w * k + 2 * m, s.h * k + 2 * m);
    im.px.fill([128, 128, 134, 255]);
    let g = s.scale_int(k);
    for (i, &q) in g.px.iter().enumerate().filter(|(_, &q)| q != 0) {
        let c = pal.rgb(q);
        im.px[(i / g.w + m) * (s.w * k + 2 * m) + i % g.w + m] = [c[0], c[1], c[2], 255];
    }
    let l = pf_neural::pose(assets, &im, None)?;
    let corpo: Vec<f32> = l.iter().filter(|q| ["ombro", "quadril", "joelho"].iter().any(|n| q.nome.starts_with(n))).map(|q| q.confianca).collect();
    if corpo.iter().sum::<f32>() / (corpo.len().max(1) as f32) < 0.30 {
        return Ok(vec![]);
    }
    let v = |t: f32| (t - m as f32) / k as f32;
    Ok(l.iter().map(|q| (q.nome.to_string(), v(q.x), v(q.y), q.confianca)).collect())
}

/// Juntas que a rede achou com pouca certeza, da pior para a melhor: são as que quem opera deve
/// conferir primeiro na imagem (braço dobrado sobre o corpo, orelha comprida, manto).
fn juntas_duvidosas(pose: &[pf_rig::PontoPose]) -> Vec<String> {
    const NOMES: [(&str, &str); 6] = [("ombro", "shoulder"), ("cotovelo", "elbow"), ("pulso", "wrist"), ("quadril", "hip"), ("joelho", "knee"), ("tornozelo", "ankle")];
    let mut l: Vec<(f32, String)> = pose
        .iter()
        .filter(|q| q.3 < 0.40)
        .filter_map(|q| {
            let (nome, lado) = q.0.split_once('_')?;
            let osso = NOMES.iter().find(|n| n.0 == nome)?.1;
            Some((q.3, format!("{osso}_{}", if lado == "dir" { "r" } else { "l" })))
        })
        .collect();
    l.sort_by(|a, b| a.0.total_cmp(&b.0));
    l.into_iter().map(|x| x.1).collect()
}

fn rig(p: &Value) -> Saida {
    let sp = PathBuf::from(exige(p, "sprite")?);
    let (s, pal) = export::abrir_sprite(&sp)?;
    let mut v = json!({"ok": true});
    let mut r = match texto(p, "rig") {
        Some(f) => {
            v["rig"] = json!(f);
            Rig::load(Path::new(f))?
        }
        None => {
            let mut pose = pose_do_sprite(&sp);
            v["metodo"] = json!("rede de pose, na imagem original");
            if pose.is_empty() {
                pose = pasta_assets(p).filter(|a| !flag(p, "sem_redes") && pf_neural::tem_pose(a)).and_then(|a| protegido(|| pose_no_sprite(&a, &s, &pal)).ok()).unwrap_or_default();
                v["metodo"] = json!("rede de pose, no próprio sprite");
            }
            if pose.is_empty() {
                v["metodo"] = json!("silhueta");
                lint::avisar(&mut v, "nenhuma pessoa reconhecida: as juntas são proporções médias aplicadas à silhueta. Confira uma a uma na imagem e corrija o rig.json");
                pf_rig::auto_rig(&s, &pal)
            } else {
                let d = juntas_duvidosas(&pose);
                if !d.is_empty() {
                    v["duvidosas"] = json!(d);
                    lint::avisar(&mut v, "a rede teve pouca certeza nas juntas de 'duvidosas' (a pior primeiro): confira-as na imagem e corrija 'joints' no rig.json");
                }
                pf_rig::rig_da_pose(&s, &pal, &pose)
            }
        }
    };
    if r.light.is_none() {
        // De onde a imagem já vem iluminada: é a referência para girar a luz depois. Imagem sem
        // direção clara conta como luz de frente.
        let l = pf_vision::light::estimate(&s, &pal);
        r.light = Some(if l.2 >= 0.45 { [l.0.round() + 0.0, l.1.round() + 0.0] } else { [0.0, 55.0] });
    }
    match (texto(p, "saida"), texto(p, "rig")) {
        (Some(o), _) => {
            let o = Path::new(o);
            // Um rig corrigido à mão é trabalho caro: se for mudar, guarda cópia do anterior.
            let antes = std::fs::read(o).ok();
            export::gravar_json(o, &serde_json::to_value(&r).map_err(|e| e.to_string())?)?;
            if let Some(a) = antes.filter(|a| std::fs::read(o).ok().as_ref() != Some(a)) {
                let b = PathBuf::from(format!("{}.bak", o.display()));
                export::gravar(&b, &a)?;
                v["copia_do_anterior"] = json!(caminho(&b));
            }
            v["saida"] = json!(caminho(o));
        }
        (None, None) => return Err("rig: informe a saída (-o rig.json), ou --rig existente.json para só conferir".into()),
        _ => {}
    }
    // O pf-core só codifica RGBA em arquivo; sem --conferir a prévia passa por um temporário.
    let k = (PREVIA / s.w.max(s.h).max(1)).clamp(4, 8);
    let im = pf_rig::overlay(&s, &pal, &r, k);
    let (arq, temp) = match texto(p, "conferir") {
        Some(c) => (PathBuf::from(c), false),
        None => (std::env::temp_dir().join(format!("pixelforce_{}_rig.png", std::process::id())), true),
    };
    io::save_rgba(&arq, &im)?;
    let png = std::fs::read(&arq).ok();
    if temp {
        let _ = std::fs::remove_file(&arq);
    } else {
        v["conferencia"] = json!(caminho(&arq));
    }
    // Para voltar da imagem ao sprite: nativo = (ponto - margem) / escala.
    v["escala"] = json!(k);
    v["margem"] = json!(14);
    Ok((v, png))
}

pub fn opcoes_render(p: &Value) -> Res<RenderOpt> {
    let mut o = RenderOpt::default();
    if let Some(v) = p.get("luz").filter(|v| !v.is_null()) {
        let n = numeros(v, &["az", "el", "forca"]).map_err(|e| format!("luz: {e}"))?;
        o.light_az = n[0].unwrap_or(o.light_az);
        o.light_el = n[1].unwrap_or(o.light_el);
        o.light_strength = n[2].unwrap_or(o.light_strength);
        if !(0.0..=1.0).contains(&o.light_strength) || !(-90.0..=90.0).contains(&o.light_el) {
            return Err("luz: a força vai de 0 a 1 e a elevação de -90 a 90".into());
        }
    }
    if let Some(v) = p.get("camera").filter(|v| !v.is_null()) {
        let n = numeros(v, &["yaw", "pitch"]).map_err(|e| format!("camera: {e}"))?;
        o.cam_yaw = n[0].unwrap_or(o.cam_yaw);
        o.cam_pitch = n[1].unwrap_or(o.cam_pitch);
    }
    if let Some(f) = numero(p, "perfil", 0.0, 1.0)? {
        o.profile = f;
    }
    if let Some(a) = texto(p, "arma") {
        let mut ha: Vec<&str> = pf_rig::weapons::WEAPONS.iter().map(|w| w.name).collect();
        ha.extend(["none", "rig"]);
        if let Some(x) = a.split('+').find(|x| !ha.contains(x)) {
            return Err(format!("arma '{x}' não existe; use {} ou uma combinação como sword+shield", ha.join(", ")));
        }
        o.weapon = Some(a.to_string());
    }
    Ok(o)
}

pub fn biblioteca(p: &Value) -> Res<Library> {
    let a = pasta_assets(p).ok_or("não achei a pasta assets/mocap; informe --assets")?;
    Library::load(&a).map_err(|e| format!("biblioteca de movimentos em {}: {e}", a.display()))
}

fn animate(p: &Value) -> Saida {
    let sp = PathBuf::from(exige(p, "sprite")?);
    let (s, pal) = export::abrir_sprite(&sp)?;
    let rig = Rig::load(Path::new(exige(p, "rig")?))?;
    let pasta = PathBuf::from(exige(p, "saida")?);
    let nome = texto(p, "nome").map(String::from).unwrap_or_else(|| radical(&sp));
    // Com o mesmo nome e pasta, o sheet apagaria o sprite de entrada.
    let nome = if std::path::absolute(pasta.join(format!("{nome}.png"))).ok() == std::path::absolute(&sp).ok() { format!("{nome}_sheet") } else { nome };
    animar(&biblioteca(p)?, &s, &pal, &rig, &pasta, &nome, &sp, p)
}

/// Desenha uma ação com uma cópia da paleta, que pode ganhar rampas de efeito.
pub fn renderizar(s: &Sprite, pal: &Palette, rig: &Rig, nome: &str, clipe: &Clip, opt: &RenderOpt) -> Res<(Anim, Palette)> {
    protegido(|| {
        let mut q = pal.clone();
        let mut a = pf_rig::animate(s, &mut q, rig, clipe, opt)?;
        if a.frames.is_empty() {
            return Err("saiu sem quadros".into());
        }
        a.name = nome.to_string();
        Ok((a, q))
    })
    .map_err(|e| format!("{nome}: {e}"))
}

/// Juntas longe do desenho indicam rig de outro sprite (ou de outra altura).
fn rig_estranho(rig: &Rig, s: &Sprite) -> Option<String> {
    let (w, h) = (s.w as f32, s.h as f32);
    let fora: Vec<String> = rig.joints.iter().filter(|(_, p)| p[0] < -0.1 * w || p[0] > 1.1 * w || p[1] < -0.1 * h || p[1] > 1.1 * h).map(|(n, p)| format!("{n} ({}, {})", p[0], p[1])).collect();
    (!fora.is_empty()).then(|| format!("o rig parece ser de outro sprite: fora de {}x{} estão {}", s.w, s.h, fora.join(", ")))
}

/// Clipes das ações pedidas, sem repetir, e a lista das que não existem. `golpes`: o que "attack" e "attack_2"
/// querem dizer para quem golpeia. A ação sai com o nome pedido, que é o que o jogo procura; qual movimento foi
/// usado está em `Clip::name`.
pub fn clipes_pedidos(lib: &Library, p: &Value, golpes: &[String]) -> Res<(Vec<(String, Clip)>, Vec<Value>)> {
    let mut co = ClipOpt::default();
    if let Some(e) = numero(p, "exagero", 0.1, 3.0)? {
        co.exaggerate = e;
    }
    co.frames = inteiro(p, "quadros", 1, 64)?;
    let conhecidas: Vec<&str> = lib.actions().iter().map(|a| a.0).collect();
    let pedidas = match p.get("acoes").filter(|v| !v.is_null()) {
        None => vec!["idle".to_string(), "walk".to_string()],
        Some(v) if v == "todas" => conhecidas.iter().map(|a| match golpes.iter().position(|g| g == a) { Some(0) => "attack".into(), Some(1) => "attack_2".into(), _ => a.to_string() }).collect(),
        Some(v) => lista(v).map_err(|e| format!("acoes: {e}"))?,
    };
    let (mut clipes, mut falhas, mut nomes) = (vec![], vec![], vec![]);
    for a in pedidas {
        let n = em_ingles(&a).to_string();
        let r = match n.as_str() {
            "attack" => golpes.first().map(String::as_str),
            "attack_2" => golpes.get(1).map(String::as_str),
            _ => Some(n.as_str()),
        };
        if nomes.contains(&n) {
            continue;
        }
        match r.ok_or_else(|| format!("esta arma tem um golpe só: tire attack_2 de acoes e fique com attack. Ou peça outro golpe pelo nome: {}", conhecidas.iter().filter(|c| c.starts_with("attack")).copied().collect::<Vec<_>>().join(", "))).and_then(|r| lib.get(r, &co).map_err(|e| format!("{e}; disponíveis: {}", conhecidas.join(", ")))) {
            Ok(c) => clipes.push((n.clone(), c)),
            Err(e) => falhas.push(json!({"acao": a, "erro": e})),
        }
        nomes.push(n);
    }
    Ok((clipes, falhas))
}

/// Nome da ação na biblioteca para quem pede em português.
fn em_ingles(a: &str) -> &str {
    match a {
        "parado" => "idle",
        "andar" | "caminhar" => "walk",
        "correr" => "run",
        "pular" | "pulo" => "jump",
        "esquiva" | "esquivar" => "dodge",
        "rolar" | "rolamento" => "roll",
        "flutuar" => "float",
        "voar" => "fly",
        "atacar" | "ataque" | "golpe" => "attack",
        "ataque_2" | "attack2" | "segundo_ataque" => "attack_2",
        "conjurar" | "magia" => "cast",
        "bloquear" | "defender" => "block",
        "dano" => "hurt",
        "morrer" | "morte" => "death",
        _ => a,
    }
}

/// Gera todas as ações pedidas em paralelo e grava sheet, JSON e GIFs.
#[allow(clippy::too_many_arguments)]
pub fn animar(lib: &Library, s: &Sprite, pal: &Palette, rig: &Rig, pasta: &Path, nome: &str, sprite: &Path, p: &Value) -> Saida {
    let opt = opcoes_render(p)?;
    let (clipes, mut falhas) = clipes_pedidos(lib, p, &pf_rig::golpes(rig, lib))?;
    let feitas: Vec<(&String, Res<(Anim, Palette)>)> = clipes.par_iter().map(|(n, c)| (n, renderizar(s, pal, rig, n, c, &opt))).collect();
    let mut partes = vec![];
    for (n, r) in feitas {
        match r {
            Ok(x) => partes.push(x),
            Err(e) => falhas.push(json!({"acao": n, "erro": e})),
        }
    }
    if partes.is_empty() {
        let m: Vec<String> = falhas.iter().map(|f| format!("{}: {}", f["acao"].as_str().unwrap_or(""), f["erro"].as_str().unwrap_or(""))).collect();
        return Err(format!("nenhuma ação foi gerada ({})", m.join(" | ")));
    }
    let (mut anims, fim) = export::unificar(pal, partes)?;
    export::uniformizar(&mut anims);
    let mut extra = Map::new();
    extra.insert("tipo".into(), json!("personagem"));
    extra.insert("sprite".into(), json!(caminho(sprite)));
    extra.insert("arma".into(), json!(opt.weapon));
    extra.insert("luz".into(), json!({"az": n2(opt.light_az), "el": n2(opt.light_el), "forca": n2(opt.light_strength)}));
    extra.insert("camera".into(), json!({"yaw": n2(opt.cam_yaw), "pitch": n2(opt.cam_pitch)}));
    extra.insert("exagero".into(), json!(n2(numero(p, "exagero", 0.1, 3.0)?.unwrap_or(ClipOpt::default().exaggerate))));
    let mut v = export::gravar_sheet(pasta, nome, &anims, &fim, extra)?;
    let medidas: Vec<(String, Vec<lint::Regra>)> = anims.par_iter().map(|a| (a.name.clone(), lint::do_tipo(lint::animacao(a, &fim), "personagem"))).collect();
    let notas: Vec<Value> = medidas.iter().map(|m| lint::resumo(&m.1)).collect();
    v["ok"] = json!(true);
    v["acoes"] = anims
        .iter()
        .zip(notas)
        .map(|(a, n)| json!({"nome": a.name, "quadros": a.frames.len(), "ms": a.frames.iter().map(|f| f.ms).sum::<u32>(), "loop": a.looped, "speed_px_s": n2(a.speed_px_s), "origem": a.source, "lint": n}))
        .collect();
    v["cores"] = json!(fim.len());
    v["falhas"] = json!(falhas);
    lint::veredito_da_imagem(&mut v, &medidas);
    if let Some(a) = rig_estranho(rig, s) {
        // Sprite inteiro rasgado: não há medida de pixel que salve.
        v["aprovado"] = json!(false);
        v["conserto"] = json!([json!(a)].into_iter().chain(v["conserto"].as_array().cloned().unwrap_or_default()).collect::<Vec<_>>());
    }
    Ok((v, export::conferencia(&anims, &fim, 1560, false, &|_, q| q.to_string())))
}

fn nomes_de_efeito() -> Vec<&'static str> {
    pf_vfx::names().iter().map(|n| n.0).chain(pf_vfx::TINGIDOS.iter().map(|t| t.0)).collect()
}

/// O efeito como se pede: "cura", "bola de fogo", "explosão de gelo"; o elemento sozinho são as três fases da magia.
fn efeitos_ditos(dito: &str) -> Vec<String> {
    const APELIDOS: [(&str, &str); 24] = [
        ("cura", "aura_cura"), ("curar", "aura_cura"), ("heal", "aura_cura"), ("healing", "aura_cura"), ("aura", "aura_loop"), ("buff", "aura_loop"), ("circulo_magico", "aura_loop"),
        ("barreira", "escudo"), ("redoma", "escudo"), ("shield", "escudo"), ("escudo_magico", "escudo"),
        ("corte", "corte_horizontal"), ("slash", "corte_horizontal"), ("golpe", "corte_diagonal"), ("thrust", "estocada"), ("stab", "estocada"),
        ("acerto", "impacto"), ("hit", "impacto"), ("faisca", "impacto"), ("explosao", "fogo_impacto"), ("explosion", "fogo_impacto"), ("fireball", "fogo_projetil"), ("dust", "poeira"), ("smoke", "fumaca"),
    ];
    let nomes = nomes_de_efeito();
    let n = pf_volume::limpar_nome(dito).replace([' ', '-'], "_");
    if nomes.contains(&n.as_str()) {
        return vec![n];
    }
    if let Some(a) = APELIDOS.iter().find(|a| a.0 == n) {
        return vec![a.1.into()];
    }
    let l: Vec<&str> = n.split('_').filter(|p| !["", "de", "da", "do", "com", "e", "of", "magia", "feitico", "skill", "spell"].contains(p)).collect();
    let fase = l.iter().find_map(|p| match *p {
        "projetil" | "bola" | "lanca" | "flecha" | "seta" | "missil" | "jato" | "ball" | "bolt" | "arrow" | "projectile" => Some("projetil"),
        "impacto" | "explosao" | "estouro" | "acerto" | "impact" | "explosion" | "burst" => Some("impacto"),
        "conjurar" | "conjuracao" | "conjurando" | "carga" | "cast" | "casting" => Some("conjurar"),
        _ => None,
    });
    let magia = l.iter().rev().filter_map(|p| pf_vfx::elemento(p)).find(|e| nomes.contains(&format!("{e}_projetil").as_str()));
    match (magia, fase) {
        (Some(e), Some(f)) => vec![format!("{e}_{f}")],
        (Some(e), None) if l.len() == 1 => ["conjurar", "projetil", "impacto"].map(|f| format!("{e}_{f}")).to_vec(),
        _ => vec![dito.trim().to_string()],
    }
}

/// "fogo_impacto" em "roxo" → "fogo_impacto_roxo".
fn nome_do_efeito(nome: &str, cor: &str) -> String {
    if cor.is_empty() { nome.into() } else { format!("{nome}_{}", pf_vfx::elemento(cor).map_or(cor.trim_start_matches('#').replace(' ', "_").to_lowercase(), String::from)) }
}

/// Um efeito numa cor: elemento, nome de cor, #rrggbb ou vazio (a própria dele).
pub fn efeito(nome: &str, cor: &str, base: &Palette, o: &pf_vfx::FxOpt) -> Res<(Anim, Palette)> {
    if !nomes_de_efeito().contains(&nome) {
        let magias: Vec<&str> = nomes_de_efeito().iter().filter_map(|n| n.strip_suffix("_projetil")).collect();
        let outros: Vec<&str> = nomes_de_efeito().into_iter().filter(|n| !["_projetil", "_impacto", "_conjurar"].iter().any(|s| n.ends_with(s))).collect();
        return Err(format!("o efeito '{nome}' não existe. Magias, cada uma com _conjurar, _projetil e _impacto: {}. Outros: {}", magias.join(", "), outros.join(", ")));
    }
    let (nome, cor) = match pf_vfx::TINGIDOS.iter().find(|t| t.0 == nome) { Some(t) => (t.1, if cor.is_empty() { t.2 } else { cor }), None => (nome, cor) };
    let (mut q, mut o) = (base.clone(), o.clone());
    if !cor.is_empty() {
        o.rampa = Some(match pf_vfx::elemento(cor) {
            Some(e) => e.to_string(),
            None => {
                let c = pf_volume::cor(cor).map_err(|e| format!("{e}; ou um elemento: {}", pf_vfx::elementos().join(", ")))?;
                q.add_ramp("efeito", &pf_vfx::rampa_da_cor(c), 0.05);
                "efeito".into()
            }
        });
    }
    let a = pf_vfx::render(nome, &mut q, &o)?;
    Ok((a, q))
}

/// Grava o sheet de um efeito. Projétil e golpe saem desenhados para cada lado; explosão e aura são iguais de todos.
pub fn gravar_efeito(pasta: &Path, nome: &str, cor: &str, base: &Palette, o: &pf_vfx::FxOpt, dirs: &[(String, f32)]) -> Res<(Value, Vec<Anim>, Palette)> {
    let n = nome_do_efeito(nome, cor);
    let lados: Vec<(String, f32)> = if pf_vfx::tem_direcao(nome) { dirs.iter().map(|d| (format!("{n}_{}", d.0), 90.0 - d.1)).collect() } else { vec![(n.clone(), 0.0)] };
    let feitos = lados.into_iter().map(|(x, giro)| efeito(nome, cor, base, &pf_vfx::FxOpt { giro, ..o.clone() }).map(|(a, q)| (Anim { name: x, ..a }, q))).collect::<Res<Vec<_>>>()?;
    let q = feitos[0].1.clone();
    let mut l: Vec<Anim> = feitos.into_iter().map(|x| x.0).collect();
    let mut extra = Map::new();
    extra.insert("tipo".into(), json!("efeito"));
    let desc = pf_vfx::TINGIDOS.iter().map(|t| (t.0, t.3)).chain(pf_vfx::names()).find(|x| x.0 == nome).map_or("", |x| x.1);
    extra.insert("descricao".into(), json!(desc));
    if pf_vfx::tem_direcao(nome) {
        extra.insert("direcoes".into(), dirs.iter().map(|d| json!({"nome": d.0, "giro": n2(d.1)})).collect());
    }
    export::uniformizar(&mut l);
    let mut v = export::gravar_sheet(pasta, &n, &l, &q, extra)?;
    v["nome"] = json!(n);
    v["quadros"] = json!(l[0].frames.len());
    if l.len() > 1 {
        v["animacoes"] = l.iter().map(|a| json!(a.name)).collect();
    }
    Ok((v, l, q))
}

fn vfx(p: &Value) -> Saida {
    let nomes = pf_vfx::names();
    let Some(qual) = texto(p, "nome") else {
        let l: Map<String, Value> = nomes.iter().map(|(n, d)| (n.to_string(), json!(d))).chain(pf_vfx::TINGIDOS.iter().map(|t| (t.0.to_string(), json!(t.3)))).collect();
        return Ok((json!({"ok": true, "efeitos": l, "cores": pf_vfx::elementos(), "como_tingir": "efeito:cor, com um elemento, uma cor (roxo) ou #rrggbb: pixelforce vfx \"fogo_impacto:fogo_azul, corte_horizontal:vento, escudo:#e8b040\" -o arte/efeitos"}), None));
    };
    let pasta = PathBuf::from(exige(p, "saida")?);
    let base = match p.get("paleta").filter(|v| !v.is_null()) {
        Some(q) => export::abrir_paleta(q)?,
        None => Palette::default(),
    };
    let mut o = pf_vfx::FxOpt::default();
    if let Some(t) = inteiro(p, "tamanho", 16, 512)? {
        o.size = t;
    }
    if let Some(s) = inteiro(p, "semente", 0, u32::MAX as i64)? {
        o.seed = s as u32;
    }
    o.frames = inteiro(p, "quadros", 1, 64)?;
    let dirs = crate::geradores::direcoes(p.get("direcoes"))?;
    let quais: Vec<String> = if qual == "todos" { nomes.iter().map(|n| n.0.to_string()).collect() } else { lista(&json!(qual))? };
    // Cada um é efeito ou efeito:cor; a cor da opção vale para quem não disse a sua.
    let mut pedidos: Vec<(String, String)> = vec![];
    for q in &quais {
        let (n, c) = q.split_once(':').unwrap_or((q, texto(p, "cor").unwrap_or("")));
        for n in efeitos_ditos(n) {
            let x = (n, c.trim().to_string());
            if !pedidos.contains(&x) {
                pedidos.push(x);
            }
        }
    }
    let quais: Vec<String> = pedidos.iter().map(|(n, c)| nome_do_efeito(n, c)).collect();
    let feitos: Vec<Res<(Value, Vec<Anim>, Palette)>> = pedidos.par_iter().map(|(efeito, cor)| protegido(|| gravar_efeito(&pasta, efeito, cor, &base, &o, &dirs))).collect();
    let (mut efeitos, mut partes, mut falhas, mut medidas) = (vec![], vec![], vec![], vec![]);
    for (n, r) in quais.iter().zip(feitos) {
        match r {
            Ok((v, l, q)) => {
                medidas.extend(l.iter().map(|a| (a.name.clone(), lint::do_tipo(lint::animacao(a, &q), "efeito"))));
                efeitos.push(v);
                partes.extend(l.into_iter().map(|a| (a, q.clone())));
            }
            Err(e) => falhas.push(json!({"acao": n, "erro": e})),
        }
    }
    if efeitos.is_empty() {
        let m: Vec<&str> = falhas.iter().filter_map(|f| f["erro"].as_str()).collect();
        return Err(format!("nenhum efeito gerado: {}", m.join(" | ")));
    }
    let png = export::unificar(&base, partes).ok().and_then(|(mut a, q)| {
        export::uniformizar(&mut a);
        export::conferencia(&a, &q, 1560, false, &|_, q| q.to_string())
    });
    let mut v = json!({"ok": true, "efeitos": efeitos, "falhas": falhas});
    lint::veredito(&mut v, &medidas);
    Ok((v, png))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rig_diz_quais_juntas_conferir() {
        let q = |n: &str, c: f32| (n.to_string(), 0.0, 0.0, c);
        let pose = [q("nariz", 0.1), q("ombro_dir", 0.39), q("cotovelo_esq", 0.80), q("pulso_esq", 0.12), q("joelho_dir", 0.40)];
        assert_eq!(juntas_duvidosas(&pose), ["wrist_l", "shoulder_r"], "a pior primeiro; rosto não é junta do rig");
    }

    #[test]
    fn efeito_se_pede_com_as_palavras_de_todo_dia() {
        for (dito, quer) in [("cura", "aura_cura"), ("Explosão", "fogo_impacto"), ("bola de fogo", "fogo_projetil"), ("explosão de gelo", "gelo_impacto"), ("fogo_impacto", "fogo_impacto"), ("lança de luz", "sagrado_projetil"), ("poeira", "poeira"), ("projétil de veneno", "veneno_projetil"), ("corte", "corte_horizontal")] {
            assert_eq!(efeitos_ditos(dito), [quer], "{dito}");
        }
        assert_eq!(efeitos_ditos("magia de raio"), ["raio_conjurar", "raio_projetil", "raio_impacto"]);
        assert_eq!(efeitos_ditos("banana"), ["banana"]);
        let e = efeito("banana", "", &Palette::default(), &Default::default()).unwrap_err();
        assert!(e.contains("veneno") && e.contains("aura_cura") && !e.contains("veneno_projetil"), "{e}");
    }

    /// Quem recebe o desenho não confere: a palavra que ficou de fora reprova no comando e na pasta, até sair da frase.
    #[test]
    fn palavra_fora_do_desenho_reprova_ate_sair_da_frase() {
        let d = crate::export::tests::pasta("fora_do_desenho");
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        for (nome, campo, frase, mais) in [
            ("criar", "pedido", "guarda de elmo", json!({"acoes": "idle", "direcoes": "s"})),
            ("bicho", "pedido", "lobo cinza", json!({"acoes": "idle", "direcoes": "s"})),
            ("item", "itens", "espada", json!({})),
            ("mapa", "bioma", "campo", json!({"largura": 20, "altura": 14, "tile": 16})),
            ("paisagem", "tema", "costa", json!({"quadros": 2, "largura": 160, "altura": 96})),
        ] {
            let s = d.join(nome);
            let faz = |frase: &str| {
                let mut p = json!({campo: frase, "saida": s, "assets": assets});
                p.as_object_mut().unwrap().extend(mais.as_object().unwrap().clone());
                let p = crate::args::achar(nome).unwrap().normalizar(&p).unwrap();
                (executar(nome, &p).unwrap().0, lint::portao(&s).unwrap())
            };
            for (frase, passa) in [(format!("{frase} xyzwk"), false), (frase.to_string(), true)] {
                let (v, l) = faz(&frase);
                assert_eq!((&v["aprovado"], &l["aprovado"]), (&json!(passa), &json!(passa)), "{nome} '{frase}': {} {}", v["conserto"], l["conserto"]);
                assert!(passa || [&v["conserto"][0], &l["conserto"][0], &v["nao_entendi"][0]].iter().all(|x| x.as_str().is_some_and(|x| x.contains("xyzwk"))), "{nome}: {v}");
            }
        }
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn opcoes_novas_do_pixelize() {
        let o = opcoes_pixelize(&json!({"matiz": 0.8, "simplificar": 0.4, "mascara": "0.2,0;0.8,0;0.5,1", "recorte": "0,0,0.5,1"})).unwrap();
        assert_eq!((o.hue_shift, o.simplify, o.crop), (0.8, 0.4, Some([0.0, 0.0, 0.5, 1.0])));
        assert_eq!(o.mask, Some(vec![[0.2, 0.0], [0.8, 0.0], [0.5, 1.0]]));
        assert_eq!(opcoes_pixelize(&json!({"mascara": [[0.2, 0], [0.8, 0], [0.5, 1]]})).unwrap().mask, o.mask);
        let o = opcoes_pixelize(&json!({"tirar": "0,0;0.5,0;0,0.5|1,1;0.5,1;1,0.5", "manter": [[[0.2, 0], [0.8, 0], [0.5, 1]]]})).unwrap();
        assert_eq!((o.drop.len(), o.keep.len(), o.keep[0].len()), (2, 1, 3));
        assert!(opcoes_pixelize(&json!({"tirar": "0,0;1,1"})).is_err_and(|e| e.starts_with("tirar")));
        // Sem opções valem os padrões da visão; cenário não perde textura, a não ser que peçam.
        let d = PixelizeOpt::default();
        let v = opcoes_pixelize(&json!({})).unwrap();
        assert_eq!((v.hue_shift, v.simplify, v.mask, v.crop, v.subject), (d.hue_shift, d.simplify, None, None, true));
        let c = opcoes_pixelize(&json!({"cena": true})).unwrap();
        assert_eq!((c.simplify, c.subject), (0.0, false));
        assert_eq!((c.dither, v.dither), (Dither::Xadrez, Dither::Nenhum), "só cena ganha pontilhado sozinha");
        assert_eq!(opcoes_pixelize(&json!({"cena": true, "dither": "nenhum"})).unwrap().dither, Dither::Nenhum);
        assert_eq!(opcoes_pixelize(&json!({"cena": true, "simplificar": 0.5})).unwrap().simplify, 0.5);
        for ruim in [json!({"mascara": "0,0;1,1"}), json!({"mascara": "0,0;1,1;30,40"}), json!({"mascara": 3}), json!({"recorte": "0.5,0,0.2,1"}), json!({"recorte": "0,0,2,1"}), json!({"recorte": "0,0,1"}), json!({"matiz": 9}), json!({"simplificar": -1})] {
            assert!(opcoes_pixelize(&ruim).is_err(), "{ruim}");
        }
    }
}
