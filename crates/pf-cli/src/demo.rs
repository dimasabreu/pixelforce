//! Lote: lê characters/*/character.json e gera sprite, rig, animações, magias, lint, efeitos e galeria.

use crate::cmd::{achar_raiz, animar, biblioteca, executar, flag, gravar_sprite, protegido, texto, Saida};
use crate::export::{abrir_sprite, caminho, gravar_json};
use crate::vitrine::{compor_skill, girar_luz, Ator};
use crate::{args, gallery, lint};
use pf_core::{io, Res};
use pf_motion::Library;
use rayon::prelude::*;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// Parâmetros de render a partir da ficha do personagem (nomes em inglês ou em português).
fn pedido_animacao(f: &Value) -> Value {
    let mut m = Map::new();
    for (ficha, nosso) in [("actions", "acoes"), ("weapon", "arma"), ("light", "luz"), ("camera", "camera"), ("exaggerate", "exagero"), ("frames", "quadros"), ("profile", "perfil")] {
        if let Some(v) = f.get(ficha).or_else(|| f.get(nosso)).filter(|v| !v.is_null()) {
            m.insert(nosso.into(), v.clone());
        }
    }
    m.entry("acoes").or_insert(json!("todas"));
    Value::Object(m)
}

fn etapa<T>(falhas: &mut Vec<String>, nome: &str, f: impl FnOnce() -> Res<T>) -> Option<T> {
    protegido(f).map_err(|e| falhas.push(format!("{nome}: {e}"))).ok()
}

/// Um personagem (ou cena) em produção.
struct Feito {
    pasta: String,
    out: PathBuf,
    ficha: Value,
    nome: String,
    original: Value,
    ator: Option<Ator>,
    v: Value,
    falhas: Vec<String>,
}

/// Converte a imagem (ou aproveita o sprite já retocado) e devolve o resumo do sprite.
fn converter(base: &Path, out: &Path, f: &Value, cena: bool, original: &mut Value) -> Res<Value> {
    let sprite = out.join("sprite.png");
    let img = base.join(f["image"].as_str().or(f["imagem"].as_str()).ok_or("falta \"image\" no character.json")?);
    let nome_orig = format!("original.{}", img.extension().and_then(|e| e.to_str()).unwrap_or("png").to_lowercase());
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    std::fs::copy(&img, out.join(&nome_orig)).map_err(|e| format!("{}: {e}", img.display()))?;
    *original = json!(nome_orig);
    // "sprite" na ficha: arte já retocada com paint; usa como está, sem refazer.
    if let Some(s) = f["sprite"].as_str() {
        let (s, pal) = abrir_sprite(&base.join(s))?;
        gravar_sprite(&sprite, &s, &pal, None)?;
        io::save_preview(out.join("sprite_x4.png"), &s, &pal, 4, None)?;
        return Ok(json!({"saida": caminho(&sprite), "w": s.w, "h": s.h, "cores": s.used().len(), "lint": lint::resumo(&lint::estatico(&s, &pal))}));
    }
    let mut p = f.get("pixelize").cloned().unwrap_or_else(|| json!({}));
    if let Some(q) = p.get("paleta").and_then(|q| q.as_str()).filter(|q| !q.contains('#')) {
        p["paleta"] = json!(caminho(&base.join(q)));
    }
    if cena {
        p["cena"] = json!(true);
    }
    p["imagem"] = json!(caminho(&img));
    p["saida"] = json!(caminho(&sprite));
    Ok(executar("pixelize", &args::achar("pixelize").ok_or("comando ausente")?.normalizar(&p)?)?.0)
}

/// Primeiro passe: tudo o que só depende do próprio personagem.
fn personagem(ficha: &Path, lib: &Res<Library>, saida: &Path) -> Feito {
    let base = ficha.parent().unwrap_or(Path::new("")).to_path_buf();
    let pasta = base.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "personagem".into());
    let out = saida.join(&pasta);
    let v = json!({"personagem": pasta, "pasta": caminho(&out)});
    let mut x = Feito { nome: pasta.clone(), pasta, out, ficha: Value::Null, original: Value::Null, ator: None, v, falhas: vec![] };
    let Some(f) = etapa(&mut x.falhas, "character.json", || io::read_json(ficha)) else { return x };
    x.ficha = f.clone();
    x.nome = f["name"].as_str().or(f["nome"].as_str()).unwrap_or(&x.pasta).to_string();
    if ["volume", "modelo3d", "criar", "bicho"].iter().any(|t| f["tipo"] == *t) {
        em_direcoes(&mut x, &base, &f);
        return x;
    }
    let cena = f["tipo"] == "cena";
    eprintln!("demo: {}{}", x.nome, if cena { " (cena)" } else { "" });
    let mut orig = Value::Null;
    let feito = etapa(&mut x.falhas, "pixelize", || converter(&base, &x.out, &f, cena, &mut orig));
    x.original = orig;
    let Some(r) = feito else { return x };
    x.v["sprite"] = json!({"arquivo": r["saida"], "w": r["w"], "h": r["h"], "cores": r["cores"], "lint": r["lint"]});
    let sprite = x.out.join("sprite.png");
    if cena {
        x.v["tipo"] = json!("cena");
        x.v["nota"] = r["lint"]["nota"].clone();
        let l = etapa(&mut x.falhas, "lint", || executar("lint", &json!({"caminho": caminho(&sprite)})));
        if let Some((l, _)) = l {
            etapa(&mut x.falhas, "lint", || gravar_json(&x.out.join("lint.json"), &l));
        }
        // "viva" descreve o que se mexe no cenário: água, folhas, pétalas.
        if f["viva"].is_object() {
            let p = json!({"sprite": caminho(&sprite), "regioes": f["viva"], "saida": caminho(&x.out), "nome": format!("{}_viva", x.pasta)});
            if let Some((r, _)) = etapa(&mut x.falhas, "viva", || executar("viva", &p)) {
                x.v["viva"] = json!({"sheet": r["sheet"], "gif": r["gifs"][0], "quadros": r["quadros"], "pixels_que_mudam": r["pixels_que_mudam"]});
                x.falhas.extend(r["avisos"].as_array().into_iter().flatten().filter_map(|a| a.as_str()).map(|a| format!("viva: {a}")));
            }
        }
        return x;
    }
    x.ator = etapa(&mut x.falhas, "rig", || {
        let rig = x.out.join("rig.json");
        let mut p = json!({"sprite": caminho(&sprite), "saida": caminho(&rig), "conferir": caminho(&x.out.join("rig_conferir.png"))});
        // Rig corrigido à mão mora ao lado do character.json; sem ele, usa o automático.
        let proprio = f["rig"].as_str().map(|r| base.join(r)).filter(|r| r.is_file());
        x.v["rig"] = json!(if proprio.is_some() { "da ficha" } else { "automático" });
        if let Some(r) = &proprio {
            p["rig"] = json!(caminho(r));
        }
        executar("rig", &p)?;
        // Campos que a ficha impõe ao rig automático, como a arma que ele carrega.
        if let Some(m) = f["rig_ajustes"].as_object() {
            let mut v = io::read_json(&rig)?;
            m.iter().for_each(|(k, q)| v[k] = q.clone());
            gravar_json(&rig, &v)?;
        }
        Ator::abrir(&sprite, &rig)
    });
    let Some(a) = &x.ator else { return x };
    let nome = if x.pasta == "sprite" { "sprite_sheet" } else { &x.pasta };
    let r = etapa(&mut x.falhas, "animate", || animar(lib.as_ref().map_err(|e| e.clone())?, &a.s, &a.pal, &a.rig, &x.out, nome, &sprite, &pedido_animacao(&f)));
    if let Some((r, _)) = r {
        for y in r["falhas"].as_array().into_iter().flatten() {
            x.falhas.push(format!("{}: {}", y["acao"].as_str().unwrap_or("?"), y["erro"].as_str().unwrap_or("?")));
        }
        for k in ["sheet", "json", "acoes", "avisos"] {
            if let Some(y) = r.get(k) {
                x.v[k] = y.clone();
            }
        }
        if let Some((l, _)) = etapa(&mut x.falhas, "lint", || executar("lint", &json!({"caminho": r["json"]}))) {
            x.v["nota"] = l["nota"].clone();
            etapa(&mut x.falhas, "lint", || gravar_json(&x.out.join("lint.json"), &l));
        }
    }
    if flag(&f, "luz_giratoria") {
        let p = pedido_animacao(&f);
        let r = etapa(&mut x.falhas, "luz", || girar_luz(lib.as_ref().map_err(|e| e.clone())?, a, &x.out, "luz", &p));
        x.v["luz_giratoria"] = json!(r.map(|r| r.0["sheet"].clone()));
    }
    x
}

/// Personagem em frase, em modelo.json ou vindo de um modelo 3D: um sheet por ação, com uma linha por direção.
fn em_direcoes(x: &mut Feito, base: &Path, f: &Value) {
    let cmd = f["tipo"].as_str().unwrap_or("volume");
    eprintln!("demo: {}", x.nome);
    x.v["tipo"] = json!(cmd);
    let mut p = json!({"saida": caminho(&x.out), "nome": x.pasta, "giratoria": cmd != "bicho"});
    match cmd {
        // "pedido" é a própria frase (ou o pedido em JSON).
        "criar" | "bicho" => p["pedido"] = f["pedido"].clone(),
        "volume" => p["modelo"] = json!(caminho(&base.join(f["modelo"].as_str().unwrap_or("modelo.json")))),
        _ => p["arquivo"] = json!(caminho(&base.join(f["arquivo"].as_str().unwrap_or("ficha.json")))),
    }
    for k in ["acoes", "direcoes", "inclinacao", "luz", "exagero", "quadros"] {
        if let Some(v) = f.get(k).filter(|v| !v.is_null()) {
            p[k] = v.clone();
        }
    }
    let Some((r, _)) = etapa(&mut x.falhas, cmd, || executar(cmd, &p)) else { return };
    x.falhas.extend(r["falhas"].as_array().into_iter().flatten().map(|y| format!("{}: {}", y["acao"].as_str().unwrap_or("?"), y["erro"].as_str().unwrap_or("?"))));
    // O quadro de frente serve de sprite do personagem na galeria.
    let Some((s, pal)) = etapa(&mut x.falhas, "sprite", || abrir_sprite(Path::new(r["frente"].as_str().unwrap_or("")))) else { return };
    let sprite = x.out.join("sprite.png");
    let s = s.bbox().map_or(s.clone(), |b| s.crop(pf_core::Rect { x0: b.x0 - 2, y0: b.y0 - 2, x1: b.x1 + 2, y1: b.y1 + 2 }));
    etapa(&mut x.falhas, "sprite", || gravar_sprite(&sprite, &s, &pal, None));
    let l = lint::resumo(&lint::estatico(&s, &pal));
    x.v["nota"] = l["nota"].clone();
    x.v["sprite"] = json!({"arquivo": caminho(&sprite), "w": s.w, "h": s.h, "cores": s.used().len(), "lint": l});
    x.v["direcoes"] = r["direcoes"].clone();
    if let Some(c) = r.get("conjunto") {
        x.v["conjunto"] = c.clone();
        x.v["pecas"] = r["camadas"].as_array().into_iter().flatten().map(|c| c["nome"].clone()).collect();
    }
    x.v["acoes"] = r["acoes"].as_array().into_iter().flatten().map(|a| json!({"nome": a["nome"], "sheet": a["sheet"], "gif": a["gif"], "quadros": a["quadros"], "lint_pior_direcao": a["lint_pior_direcao"]})).collect();
}

/// Nome de comando (sem acento) como se escreve num título.
fn acentuado(n: &str) -> &str {
    match n {
        "ruinas" => "ruínas",
        "cemiterio" => "cemitério",
        "tecnologico" => "tecnológico",
        n => n,
    }
}

/// Mapas, paisagens e interfaces: tudo o que não depende de um personagem.
fn mundo(saida: &Path, retrato: Option<PathBuf>) -> (Vec<Value>, Vec<String>) {
    let mut tarefas: Vec<(String, String, &str, Value)> = vec![];
    for (n, d) in pf_map::biomas() {
        tarefas.push((format!("mapa_{n}"), format!("Mapa: {}", acentuado(n)), "mapa", json!({"bioma": n, "nota": d})));
    }
    // Cada tema numa hora diferente, e a montanha também à noite: mesma arte, outra paleta.
    let horas = ["entardecer", "dia", "amanhecer", "entardecer", "amanhecer"];
    for (i, (n, d)) in pf_map::temas().into_iter().enumerate() {
        tarefas.push((format!("paisagem_{n}"), format!("Paisagem: {}", acentuado(n)), "paisagem", json!({"tema": n, "hora": horas[i % horas.len()], "nota": d})));
        if i == 0 {
            tarefas.push((format!("paisagem_{n}_noite"), format!("Paisagem: {n} à noite"), "paisagem", json!({"tema": n, "hora": "noite", "nota": d})));
        }
    }
    // Todas as telas num tema; nos outros, as que mais mudam de cara.
    for (i, (n, d)) in pf_ui::temas().into_iter().enumerate() {
        tarefas.push((format!("ui_{n}"), format!("Interface: {}", acentuado(n)), "ui", json!({"tema": n, "nota": d, "dados": "exemplo", "tela": if i == 0 { "todas" } else { "inventario,hud,dialogo,menu" }})));
    }
    let itens: Vec<&str> = pf_volume::ITENS.iter().map(|i| i.0).collect();
    tarefas.push(("itens".into(), "Ícones de item".into(), "item", json!({"itens": itens, "nota": "os itens do catálogo, com a mesma luz e uma paleta só"})));
    let feitas: Vec<Res<Value>> = tarefas
        .par_iter()
        .map(|(pasta, nome, cmd, p)| {
            let out = saida.join(pasta);
            let mut q = p.clone();
            let nota = q.as_object_mut().and_then(|m| m.remove("nota"));
            q["saida"] = json!(caminho(&out));
            q["nome"] = json!(pasta);
            if let Some(r) = retrato.as_ref().filter(|_| *cmd == "ui") {
                q["retrato"] = json!(caminho(r));
            }
            let (r, _) = protegido(|| executar(cmd, &q)).map_err(|e| format!("{pasta}: {e}"))?;
            let imagens = match *cmd {
                "mapa" => json!([{"arquivo": format!("{pasta}_tileset.png"), "legenda": "Tileset com autotile (16 cantos por terreno)"}]),
                "ui" => {
                    let telas = r["telas"].as_array().into_iter().flatten().filter_map(|t| Some(json!({"arquivo": Path::new(t["png"].as_str().or(t["imagem"].as_str())?).file_name()?.to_string_lossy(), "legenda": t["nome"].as_str()?.replace('_', " ")})));
                    json!(telas.chain([json!({"arquivo": format!("{pasta}_atlas.png"), "legenda": "Atlas: peças 9-slice, barras, ícones"})]).collect::<Vec<_>>())
                }
                "item" => json!([{"arquivo": Path::new(r["folha"].as_str().unwrap_or("")).file_name().map(|n| n.to_string_lossy().to_string()), "legenda": "Folha com todos os ícones"}]),
                _ => json!([]),
            };
            gravar_json(&out.join("personagem.json"), &json!({"nome": nome, "tipo": cmd, "nota": nota, "imagens": imagens, "falhas": []}))?;
            Ok(json!({"nome": pasta, "tipo": cmd, "arquivos": r}))
        })
        .collect();
    let (mut ok, mut falhas) = (vec![], vec![]);
    feitas.into_iter().for_each(|r| match r {
        Ok(v) => ok.push(v),
        Err(e) => falhas.push(e),
    });
    (ok, falhas)
}

/// Segundo passe: magias, que podem usar outro personagem do lote como alvo.
fn magias(todos: &mut [Feito], i: usize, lib: &Res<Library>) {
    let f = todos[i].ficha.clone();
    let Some(skills) = f["skills"].as_array().filter(|s| !s.is_empty()) else { return };
    let mut falhas = vec![];
    let alvo = f["alvo"].as_str().and_then(|a| {
        let achado = todos.iter().find(|t| t.pasta == a).and_then(|t| t.ator.as_ref());
        if achado.is_none() {
            falhas.push(format!("alvo '{a}': não há personagem pronto com essa pasta; a magia sai sem alvo"));
        }
        achado
    });
    let p = pedido_animacao(&f);
    let mut feitas = vec![];
    if let Some(a) = &todos[i].ator {
        for s in skills {
            let s = s.as_str().unwrap_or("");
            if let Some((r, _)) = etapa(&mut falhas, &format!("skill {s}"), || compor_skill(lib.as_ref().map_err(|e| e.clone())?, a, alvo, s, &todos[i].out, &format!("skill_{s}"), &p)) {
                feitas.push(json!({"elemento": s, "sheet": r["sheet"], "gif": r["gifs"][0], "quadros": r["quadros"]}));
            }
        }
    }
    todos[i].v["skills"] = json!(feitas);
    todos[i].falhas.extend(falhas);
}

/// Ficha que a galeria lê e resumo do personagem.
fn fechar(mut x: Feito) -> Value {
    let ficha = json!({"nome": x.nome, "ordem": x.ficha["ordem"], "tipo": x.v.get("tipo"), "original": x.original, "nota": x.ficha["nota"], "sprite": x.out.join("sprite.png").is_file().then_some("sprite.png"), "falhas": x.falhas});
    if x.out.is_dir() || !x.falhas.is_empty() {
        etapa(&mut x.falhas, "personagem.json", || gravar_json(&x.out.join("personagem.json"), &ficha));
    }
    x.v["falhas"] = json!(x.falhas);
    x.v
}

pub fn comando(p: &Value) -> Saida {
    let raiz = texto(p, "raiz").map(PathBuf::from).or_else(achar_raiz).ok_or("não achei a pasta do PixelForce (com characters e assets/mocap); informe --raiz")?;
    let saida = texto(p, "saida").map(PathBuf::from).unwrap_or_else(|| raiz.join("out"));
    let dir = raiz.join("characters");
    let mut fichas: Vec<PathBuf> = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?.flatten().map(|e| e.path().join("character.json")).filter(|f| f.is_file()).collect();
    fichas.sort();
    let mut falhas = vec![];
    if fichas.is_empty() {
        falhas.push(format!("{}: nenhuma pasta com character.json", dir.display()));
    }
    let lib = protegido(|| biblioteca(&json!({"assets": caminho(&raiz.join("assets"))})));
    let mut todos: Vec<Feito> = fichas.iter().map(|f| personagem(f, &lib, &saida)).collect();
    eprintln!("demo: magias");
    (0..todos.len()).for_each(|i| magias(&mut todos, i, &lib));
    let retrato = todos.iter().find(|t| t.pasta == "mago").or(todos.iter().find(|t| t.ator.is_some())).map(|t| t.out.join("sprite.png")).filter(|r| r.is_file());
    let personagens: Vec<Value> = todos.into_iter().map(fechar).collect();
    eprintln!("demo: mapas, paisagens e interfaces");
    let (mundo, erros) = mundo(&saida, retrato);
    falhas.extend(erros);
    eprintln!("demo: efeitos");
    let fx = etapa(&mut falhas, "vfx", || executar("vfx", &json!({"nome": "todos", "saida": caminho(&saida.join("vfx"))})));
    let efeitos: Vec<Value> = fx
        .iter()
        .flat_map(|(v, _)| {
            falhas.extend(v["falhas"].as_array().into_iter().flatten().map(|x| format!("vfx {}: {}", x["efeito"].as_str().unwrap_or("?"), x["erro"].as_str().unwrap_or("?"))));
            v["efeitos"].as_array().into_iter().flatten().map(|e| json!({"nome": e["nome"], "sheet": e["sheet"], "quadros": e["quadros"]}))
        })
        .collect();
    // A galeria sai mesmo com falhas: é nela que se vê o que faltou.
    std::fs::create_dir_all(&saida).map_err(|e| format!("{}: {e}", saida.display()))?;
    let gal = etapa(&mut falhas, "galeria", || gallery::gerar(&saida));
    let fez = !efeitos.is_empty() || personagens.iter().any(|v| v.get("sprite").is_some());
    let mut v = json!({"ok": fez, "saida": caminho(&saida), "personagens": personagens, "mundo": mundo, "efeitos": efeitos, "galeria": gal.map(|g| g["galeria"].clone()), "falhas": falhas});
    if !fez {
        v["erro"] = json!("nenhum personagem nem efeito foi gerado; veja as falhas");
    }
    Ok((v, None))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::tests::pasta;

    #[test]
    fn ficha_vira_pedido_do_animate() {
        let f = json!({"name": "x", "actions": ["idle"], "weapon": "sword+shield", "light": {"az": 30, "el": 40, "forca": 0.5}, "camera": {"yaw": 1, "pitch": 2}, "profile": 0.5});
        let p = pedido_animacao(&f);
        assert_eq!(p, json!({"acoes": ["idle"], "arma": "sword+shield", "luz": {"az": 30, "el": 40, "forca": 0.5}, "camera": {"yaw": 1, "pitch": 2}, "perfil": 0.5}));
        let o = crate::cmd::opcoes_render(&p).unwrap();
        assert_eq!((o.light_az, o.light_strength, o.cam_pitch, o.profile, o.weapon.as_deref()), (30.0, 0.5, 2.0, 0.5, Some("sword+shield")));
        assert_eq!(pedido_animacao(&json!({}))["acoes"], "todas");
        for ruim in [json!({"luz": "10,20,3"}), json!({"arma": "sword+laser"}), json!({"perfil": 2})] {
            assert!(crate::cmd::opcoes_render(&ruim).is_err(), "{ruim}");
        }
    }

    #[test]
    fn lote_acumula_falhas_e_gera_a_galeria() {
        let d = pasta("demo");
        for (n, t) in [
            ("a", "{quebrado"),
            ("b", r#"{"name":"B","image":"falta.png"}"#),
            ("c", r#"{"name":"C","image":"s.png","sprite":"s.png"}"#),
            ("d", r#"{"name":"D","tipo":"cena","image":"s.png","sprite":"s.png","viva":{"regioes":[{"tipo":"agua","forca":1.5}]}}"#),
        ] {
            std::fs::create_dir_all(d.join("characters").join(n)).unwrap();
            std::fs::write(d.join("characters").join(n).join("character.json"), t).unwrap();
        }
        let pal = pf_core::Palette::from_colors(&[[30, 30, 40], [200, 180, 160]]);
        let mut s = pf_core::Sprite::new(6, 6);
        (7..20).for_each(|i| s.px[i] = 1 + (i % 2) as u8);
        // Cenário listrado, com o que cintilar.
        let mut fundo = pf_core::Sprite::new(48, 32);
        fundo.px.iter_mut().enumerate().for_each(|(i, p)| *p = 1 + (i % 48 / 3 % 2) as u8);
        for (n, s) in [("c", &s), ("d", &fundo)] {
            gravar_sprite(&d.join("characters").join(n).join("s.png"), s, &pal, None).unwrap();
        }
        let v = comando(&json!({"raiz": d.to_str().unwrap()})).unwrap().0;
        let p = v["personagens"].as_array().unwrap();
        assert_eq!(p.len(), 4);
        assert!(p[0]["falhas"][0].as_str().unwrap().starts_with("character.json"));
        assert!(p[1]["falhas"][0].as_str().unwrap().contains("falta.png"));
        // Sprite pronto entra sem passar pelo pixelize.
        assert_eq!(p[2]["sprite"]["w"], 6);
        assert_eq!(abrir_sprite(&d.join("out/c/sprite.png")).unwrap(), (s, pal));
        // Cena: sprite e lint, sem rig nem animação, e sem reclamar disso.
        assert_eq!((&p[3]["tipo"], &p[3]["falhas"]), (&json!("cena"), &json!([])));
        assert!(p[3].get("rig").is_none() && d.join("out/d/lint.json").is_file());
        assert!(d.join("out/d/d_viva.json").is_file() && p[3]["viva"]["pixels_que_mudam"].as_u64().unwrap() > 0);
        // Mapas, paisagens e interfaces entram na mesma galeria.
        assert!(v["mundo"].as_array().unwrap().len() >= 12 && v["falhas"] == json!([]), "{}", v["falhas"]);
        assert!(d.join("out/index.html").is_file());
        std::fs::remove_dir_all(d).unwrap();
        assert!(comando(&json!({"raiz": "nao_existe"})).is_err());
    }
}
