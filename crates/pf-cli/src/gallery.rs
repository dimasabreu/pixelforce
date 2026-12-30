//! Galeria local: uma página só, com sheets e dados embutidos, para abrir direto do disco.

use crate::cmd::{achar_raiz, radical, texto, Saida};
use crate::export::{self, caminho, Folha};
use crate::{lint, mcp};
use pf_core::{io, Res};
use rayon::prelude::*;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

const PAGINA: &str = include_str!("galeria.html");
/// Acima disso a imagem original é referenciada, não embutida.
const MAX_EMBUTIDO: u64 = 8 << 20;

pub fn pasta_padrao(p: &Value) -> PathBuf {
    texto(p, "pasta").or(texto(p, "saida")).map(PathBuf::from).unwrap_or_else(|| achar_raiz().unwrap_or_default().join("out"))
}

fn data_uri(b: &[u8]) -> String {
    let tipo = match b {
        [0xff, 0xd8, ..] => "jpeg",
        [b'G', b'I', b'F', ..] => "gif",
        [b'R', b'I', b'F', b'F', ..] => "webp",
        [b'B', b'M', ..] => "bmp",
        _ => "png",
    };
    format!("data:image/{tipo};base64,{}", mcp::base64(b))
}

fn embutir(p: &Path, raiz: &Path) -> Option<String> {
    let t = std::fs::metadata(p).ok()?.len();
    if t > MAX_EMBUTIDO {
        return p.strip_prefix(raiz).ok().map(|r| caminho(r).replace('%', "%25").replace('#', "%23").replace(' ', "%20"));
    }
    std::fs::read(p).ok().map(|b| data_uri(&b))
}

/// Ações de um sheet, com recorte justo de cada uma e o lint calculado agora.
fn acoes(f: &Folha) -> Vec<Value> {
    let tags = f.json["meta"]["frameTags"].as_array();
    f.anims
        .par_iter()
        .enumerate()
        .map(|(k, a)| {
            let s0 = &a.frames[0].sprite;
            let mut r = a.frames.iter().filter_map(|q| q.sprite.bbox()).reduce(|x, y| x.union(&y)).unwrap_or(pf_core::Rect { x0: 0, y0: 0, x1: s0.w as i32, y1: s0.h as i32 });
            // O chão entra no recorte para todos os personagens pisarem na mesma linha.
            r.y1 = r.y1.max(a.pivot.1 + 1).min(s0.h as i32);
            let de = tags.and_then(|t| t.get(k)).and_then(|t| t["from"].as_u64()).unwrap_or(0) as usize;
            let quadros: Vec<Value> = a.frames.iter().enumerate().map(|(i, q)| {
                let c = &f.json["frames"][de + i]["frame"];
                json!({"x": c["x"], "y": c["y"], "ms": q.ms})
            }).collect();
            let regras = lint::da_folha(f, a);
            let ev: Vec<Value> = a.events.iter().map(|e| json!({"nome": e.name, "quadro": e.frame, "x": e.x, "y": e.y})).collect();
            json!({"nome": a.name, "loop": a.looped, "origem": a.source, "speed_px_s": export::n2(a.speed_px_s), "pivot": [a.pivot.0, a.pivot.1],
                "recorte": [r.x0, r.y0, r.w(), r.h()], "quadros": quadros, "eventos": ev, "nota": lint::nota(&regras),
                "regras": regras.iter().map(|x| json!({"id": x.id(), "valor": x.valor, "limite": x.limite, "ok": x.ok()})).collect::<Vec<_>>()})
        })
        .collect()
}

fn em_pasta(d: &Path, nome: &Value) -> Option<PathBuf> {
    let p = Path::new(nome.as_str()?);
    // Caminhos do JSON podem ser relativos à pasta do sheet ou à pasta de onde se rodou.
    [d.join(p), p.to_path_buf(), d.join(p.file_name()?)].into_iter().find(|c| c.is_file())
}

/// Dados do vestiário: o conjunto e o sheet de cada camada em cada ação, embutidos na página.
fn vestiario(d: &Path) -> Option<Value> {
    let arq = std::fs::read_dir(d).ok()?.flatten().map(|e| e.path()).find(|p| p.to_string_lossy().ends_with("_conjunto.json"))?;
    let c = io::read_json(&arq).ok().filter(|c| c["tipo"] == "conjunto")?;
    let uri = |p: PathBuf| std::fs::read(p).ok().map(|b| data_uri(&b));
    let camadas = c["camadas"]
        .as_array()?
        .par_iter()
        .map(|k| {
            let pasta = d.join(k["pasta"].as_str()?);
            let folhas: Option<Map<String, Value>> = c["acoes"].as_object()?.keys().map(|a| Some((a.clone(), json!(uri(pasta.join(format!("{a}.png")))?)))).collect();
            Some(json!({"nome": k["nome"], "encaixe": k["encaixe"], "conjunto": k["conjunto"], "lado": k["lado"], "usada": k["usada"], "folhas": folhas?}))
        })
        .collect::<Option<Vec<Value>>>()?;
    // Direção e quadro viram posição na lista de ordens; camadas viram números.
    let pos = |n: &Value| camadas.iter().position(|k| &k["nome"] == n);
    let ordens: Vec<Vec<Option<usize>>> = c["ordens"].as_array()?.iter().map(|o| o.as_array().into_iter().flatten().map(pos).collect()).collect();
    Some(json!({"quadro": c["quadro"], "pivot": c["pivot"], "direcoes": c["direcoes"], "camadas": camadas, "ordens": ordens, "acoes": c["acoes"]}))
}

/// Lê tudo o que há na pasta de saída e monta os dados da página.
fn dados(raiz: &Path) -> Res<(Value, Vec<String>)> {
    let mut avisos = vec![];
    // Pastas com ficha do demo ou com sheets.
    let mut pastas: std::collections::BTreeMap<PathBuf, Vec<Folha>> = Default::default();
    let mut efeitos = vec![];
    for j in lint::listar(raiz)?.into_iter().filter(|p| p.extension().is_some_and(|e| e == "json")) {
        match export::ler_sheet(&j) {
            Ok(f) if f.json["pixelforce"]["tipo"] == "efeito" => {
                let uri = embutir(&f.png, raiz).unwrap_or_default();
                efeitos.push(json!({"nome": radical(&j), "descricao": f.json["pixelforce"]["descricao"], "uri": uri, "acoes": acoes(&f)}));
            }
            // As peças soltas aparecem no vestiário do conjunto, não como personagens.
            Ok(f) if ["peca", "vestido"].iter().any(|t| f.json["pixelforce"]["tipo"] == *t) => {}
            Ok(f) => pastas.entry(j.parent().unwrap_or(raiz).to_path_buf()).or_default().push(f),
            Err(e) => avisos.push(e),
        }
    }
    for d in std::fs::read_dir(raiz).map_err(|e| format!("{}: {e}", raiz.display()))?.flatten().map(|e| e.path()) {
        if d.join("personagem.json").is_file() {
            pastas.entry(d).or_default();
        }
    }
    let mut personagens = vec![];
    for (d, folhas) in pastas {
        let ficha = io::read_json(d.join("personagem.json")).unwrap_or(Value::Null);
        // O sheet de ações vem primeiro: dele saem luz, câmera e paleta mostradas no topo.
        let mut folhas = folhas;
        let ordem = |f: &Folha| ["personagem", "volume", "modelo3d", "bicho", "viva", "mapa", "paisagem", "giro", "skill", "luz", "camera"].iter().position(|t| f.json["pixelforce"]["tipo"] == *t).unwrap_or(99);
        // Entre os sheets de um volumétrico (um por ação), o movimento básico vem antes.
        // Sheet com várias ações vale pela primeira delas nessa ordem.
        let acao = |f: &Folha| {
            let a = f.json["pixelforce"]["acao"].as_str().unwrap_or("").to_string();
            let lugar = |a: &str| ["idle", "walk", "run", "jump", "dodge", "roll", "float", "fly", "attack", "cast", "throw", "block", "taunt", "hurt", "death"].iter().position(|p| a.starts_with(p)).unwrap_or(99);
            let i = if a.is_empty() { f.json["meta"]["frameTags"].as_array().into_iter().flatten().filter_map(|t| t["name"].as_str()).map(lugar).min().unwrap_or(99) } else { lugar(&a) };
            (i, a)
        };
        folhas.sort_by_key(|f| (ordem(f), acao(f)));
        let pf = folhas.first().map(|f| f.json["pixelforce"].clone()).unwrap_or(Value::Null);
        // Sheet por ação: o personagem é "goblin", não "goblin_idle".
        let mut nome = ficha["nome"].as_str().or(pf["nome"].as_str()).unwrap_or("sem nome").to_string();
        if let Some(a) = pf["acao"].as_str().filter(|_| ficha.is_null()) {
            nome = nome.trim_end_matches(&format!("_{a}")).to_string();
        }
        let sprite = em_pasta(&d, &ficha["sprite"]).or_else(|| em_pasta(&d, &pf["sprite"])).or_else(|| em_pasta(&d, &json!("sprite.png"))).or_else(|| em_pasta(&d, &json!(format!("{nome}_frente.png"))));
        let cenario = ["cena", "mapa", "paisagem", "ui"].iter().any(|t| ficha["tipo"] == *t);
        let mut p = json!({"nome": nome, "ordem": ficha["ordem"], "cena": cenario, "tipo": ficha["tipo"], "nota_texto": ficha["nota"], "falhas": ficha["falhas"], "arma": pf["arma"], "luz": pf["luz"], "camera": pf["camera"],
            "original": em_pasta(&d, &ficha["original"]).and_then(|o| embutir(&o, raiz))});
        let mut pal = folhas.first().map(|f| f.pal.clone());
        if let Some((s, q)) = sprite.as_deref().and_then(|s| export::abrir_sprite(s).ok()) {
            p["sprite"] = json!({"uri": data_uri(&io::encode_indexed(&s, &q)?), "w": s.w, "h": s.h});
            p["nota"] = json!(lint::nota(&lint::estatico(&s, &q)));
            p["cores"] = json!(s.used().len());
            // Mostra a paleta do sheet, que já traz as rampas de efeito; sem sheet, a do sprite.
            pal = pal.or(Some(q));
        }
        if let Some(q) = pal {
            p["rampas"] = q.ramps.iter().map(|r| json!({"nome": r.name, "idx": r.idx, "cores": r.idx.iter().map(|&i| pf_core::color::hex(q.rgb(i))).collect::<Vec<_>>()})).collect();
        }
        p["sheets"] = folhas.iter().map(|f| json!({"uri": embutir(&f.png, raiz), "tipo": f.json["pixelforce"]["tipo"], "acao": f.json["pixelforce"]["acao"], "direcoes": f.json["pixelforce"]["direcoes"], "acoes": acoes(f)})).collect();
        p["vestiario"] = vestiario(&d).unwrap_or(Value::Null);
        // Imagens paradas da ficha: tileset, atlas de interface, tela montada.
        p["imagens"] = ficha["imagens"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|i| {
                let f = em_pasta(&d, &i["arquivo"])?;
                let im = io::load_rgba(&f).ok()?;
                Some(json!({"uri": embutir(&f, raiz)?, "legenda": i["legenda"], "w": im.w, "h": im.h}))
            })
            .collect();
        personagens.push(p);
    }
    // Primeiro quem saiu de imagem, depois os volumétricos, cenários, mapas e interfaces.
    // Quem traz "ordem" na ficha vem primeiro; o resto segue por tipo.
    let ordem = |p: &Value| (p["ordem"].as_i64().unwrap_or(99), ["cena", "volume", "modelo3d", "paisagem", "mapa", "ui"].iter().position(|t| p["tipo"] == *t).map_or(0, |i| i + 1));
    personagens.sort_by_key(ordem);
    Ok((json!({"personagens": personagens, "efeitos": efeitos}), avisos))
}

pub fn gerar(raiz: &Path) -> Res<Value> {
    if !raiz.is_dir() {
        return Err(format!("{}: a pasta de saída não existe; rode antes o demo ou o animate", raiz.display()));
    }
    let (d, avisos) = dados(raiz)?;
    // "<" escapado impede que um texto feche a tag <script> dos dados.
    let html = PAGINA.replace("__DADOS__", &d.to_string().replace('<', "\\u003c"));
    let o = raiz.join("index.html");
    export::gravar(&o, html.as_bytes())?;
    let conta = |v: &Value| v.as_array().map_or(0, |a| a.len());
    let n: usize = d["personagens"].as_array().into_iter().flatten().flat_map(|p| p["sheets"].as_array().into_iter().flatten()).map(|s| conta(&s["acoes"])).sum();
    Ok(json!({"ok": true, "galeria": caminho(&o), "personagens": conta(&d["personagens"]), "acoes": n, "efeitos": conta(&d["efeitos"]), "bytes": html.len(), "avisos": avisos}))
}

pub fn comando(p: &Value) -> Saida {
    gerar(&pasta_padrao(p)).map(|v| (v, None))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::tests::pasta;
    use pf_core::{Anim, AnimEvent, Frame, Palette, Sprite};

    /// Boneco sintético com braços e pernas que balançam, só para povoar a página.
    fn boneco(nome: &str, n: usize, amp: f32, loop_: bool) -> Anim {
        let frames = (0..n)
            .map(|k| {
                let t = (k as f32 / n as f32 * std::f32::consts::TAU).sin() * amp;
                let mut s = Sprite::new(48, 56);
                let mut linha = |x0: f32, y0: f32, x1: f32, y1: f32, g: i32, i: u8| {
                    for q in 0..=40 {
                        let u = q as f32 / 40.0;
                        let (x, y) = ((x0 + (x1 - x0) * u) as i32, (y0 + (y1 - y0) * u) as i32);
                        (0..g).for_each(|d| s.set(x + d, y, if d == 0 { i } else { i + 1 }));
                    }
                };
                linha(22.0, 34.0, 22.0 - t * 8.0, 52.0, 4, 1);
                linha(23.0, 34.0, 23.0 + t * 8.0, 52.0, 4, 2);
                linha(20.0, 18.0, 20.0, 34.0, 9, 4);
                linha(19.0, 20.0, 19.0 + t * 9.0, 33.0, 3, 5);
                linha(20.0, 7.0, 20.0, 16.0, 9, 6);
                Frame { sprite: s, ms: 90 }
            })
            .collect();
        Anim { name: nome.into(), frames, looped: loop_, events: vec![AnimEvent { frame: 1, name: "contato_e".into(), x: 20, y: 52 }], pivot: (24, 52), speed_px_s: amp * 30.0, source: "mocap CMU 02_01".into() }
    }

    fn povoar(d: &Path) {
        let pal = Palette::from_colors(&[[24, 21, 48], [49, 44, 83], [77, 117, 136], [79, 44, 39], [202, 83, 73], [228, 129, 58], [246, 217, 101], [251, 246, 228]]);
        for (pasta, nome) in [("heroi", "Herói </script><b>teste"), ("mago", "Mago")] {
            let p = d.join(pasta);
            let mut a = vec![boneco("idle", 6, 0.1, true), boneco("walk", 8, 0.8, true), boneco("run", 8, 1.2, true), boneco("attack_sword", 6, 1.0, false)];
            crate::cmd::gravar_sprite(&p.join("sprite.png"), &a[0].frames[0].sprite, &pal, None).unwrap();
            io::save_preview(p.join("original.png"), &a[1].frames[2].sprite, &pal, 9, Some([90, 110, 90])).unwrap();
            export::uniformizar(&mut a);
            let mut extra = Map::new();
            for (k, v) in [("tipo", json!("personagem")), ("luz", json!({"az": 40, "el": 50, "forca": 0.6})), ("camera", json!({"yaw": 25, "pitch": 8})), ("arma", json!("sword"))] {
                extra.insert(k.into(), v);
            }
            export::gravar_sheet(&p, pasta, &a, &pal, extra).unwrap();
            let f = if pasta == "mago" { json!(["voo: exemplo de falha"]) } else { json!([]) };
            export::gravar_json(&p.join("personagem.json"), &json!({"nome": nome, "original": "original.png", "sprite": "sprite.png", "falhas": f})).unwrap();
        }
        let mut extra = Map::new();
        extra.insert("tipo".into(), json!("efeito"));
        extra.insert("descricao".into(), json!("impacto de teste"));
        export::gravar_sheet(&d.join("vfx"), "impacto", &[boneco("impacto", 5, 1.5, false)], &pal, extra).unwrap();
    }

    #[test]
    fn pagina_unica_sem_recursos_externos() {
        // PF_GALERIA grava numa pasta fixa, para abrir no navegador.
        let fixa = std::env::var("PF_GALERIA").ok().map(PathBuf::from);
        let d = fixa.clone().unwrap_or_else(|| pasta("galeria"));
        povoar(&d);
        let v = gerar(&d).unwrap();
        assert_eq!((&v["personagens"], &v["acoes"], &v["efeitos"], &v["avisos"]), (&json!(2), &json!(8), &json!(1), &json!([])));
        let h = std::fs::read_to_string(d.join("index.html")).unwrap();
        assert!(!h.contains("http") && !h.contains("src=\"") && !h.contains("__DADOS__"));
        let ini = h.find("id=\"dados\">").unwrap() + 11;
        let j: Value = serde_json::from_str(&h[ini..ini + h[ini..].find("</script>").unwrap()]).unwrap();
        assert_eq!(j["personagens"][0]["nome"], "Herói </script><b>teste");
        let a = &j["personagens"][1]["sheets"][0]["acoes"];
        assert_eq!((&a[1]["nome"], a[1]["quadros"].as_array().unwrap().len()), (&json!("walk"), 8));
        assert_ne!(a[0]["quadros"][0]["y"], a[1]["quadros"][0]["y"], "cada ação lê a sua linha do sheet");
        if fixa.is_none() {
            std::fs::remove_dir_all(d).unwrap();
        }
        assert!(gerar(Path::new("pasta_que_nao_existe")).is_err());
    }
}
