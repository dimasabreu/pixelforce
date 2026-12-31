//! Geradores que não partem de um sprite animável: personagem volumétrico em 8 direções,
//! cena viva, mapas com tileset, paisagens em camadas e interface de jogo.

use crate::args::{lista, numeros};
use crate::cmd::{biblioteca, clipes_pedidos, exige, flag, inteiro, numero, protegido, radical, texto, Saida};
use crate::export::{self, caminho, n2};
use crate::lint;
use pf_core::{io, Anim, Frame, Res, Sprite};
use pf_rig::vivo::Viva;
use pf_volume::{Modelo, VolOpt, DIRECOES};
use rayon::prelude::*;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

pub fn objeto(v: Value) -> Map<String, Value> {
    v.as_object().cloned().unwrap_or_default()
}

/// Direções pelo nome (s, se, e, ne, n, no, o, so), em graus, "todas", ou quantas: 1, 4 ou 8.
pub fn direcoes(v: Option<&Value>) -> Res<Vec<(String, f32)>> {
    let todas = || DIRECOES.iter().map(|d| (d.0.to_string(), d.1)).collect();
    let Some(v) = v.filter(|v| !v.is_null() && *v != "todas") else { return Ok(todas()) };
    let nomes = match v {
        Value::Number(n) => vec![n.to_string()],
        Value::Array(a) => a.iter().map(|x| x.as_str().map(String::from).unwrap_or_else(|| x.to_string())).collect(),
        _ => lista(v).map_err(|e| format!("direcoes: {e}"))?,
    };
    // Um número sozinho e pequeno é a quantidade, não um giro de 4 graus.
    let nomes: Vec<String> = match nomes.as_slice() {
        [n] if n == "8" => return Ok(todas()),
        [n] if n == "4" => ["s", "e", "n", "o"].map(String::from).to_vec(),
        [n] if n == "1" => vec!["s".into()],
        _ => nomes,
    };
    let mut o: Vec<(String, f32)> = vec![];
    for n in nomes {
        let d = match DIRECOES.iter().find(|d| d.0 == n) {
            Some(d) => (n, d.1),
            None => {
                let g = n.parse::<f32>().ok().filter(|g| g.abs() <= 360.0);
                let g = g.ok_or_else(|| format!("direção '{n}' não existe; use {} ou graus de -360 a 360", DIRECOES.map(|d| d.0).join(", ")))?;
                (format!("{}", n2(g)), g)
            }
        };
        if !o.iter().any(|x| x.0 == d.0) {
            o.push(d);
        }
    }
    if o.is_empty() { Err("direcoes: lista vazia".into()) } else { Ok(o) }
}

/// Várias animações do mesmo tamanho lado a lado, em até 4 colunas, para um GIF só.
pub fn mosaico(nome: &str, l: &[Anim]) -> Option<Anim> {
    let f0 = &l.first()?.frames.first()?.sprite;
    let (w, h, col) = (f0.w, f0.h, l.len().min(4));
    let n = l.iter().map(|a| a.frames.len()).max()?;
    let frames = (0..n)
        .map(|k| {
            let mut s = Sprite::new(w * col, h * l.len().div_ceil(col));
            for (i, a) in l.iter().enumerate() {
                s.blit(&a.frames[k % a.frames.len()].sprite, (i % col * w) as i32, (i / col * h) as i32);
            }
            Frame { sprite: s, ms: l[0].frames[k % l[0].frames.len()].ms }
        })
        .collect();
    Some(Anim { name: nome.into(), frames, looped: l[0].looped, events: vec![], pivot: l[0].pivot, speed_px_s: 0.0, source: String::new() })
}

/// Personagem descrito em formas 3D, desenhado em pixel art em cada direção pedida.
pub fn volume(p: &Value) -> Saida {
    volume_com(p, None)
}

/// O que só quem fez o pedido sabe, para o veredito falar a língua dele.
pub struct Quem<'a> {
    /// Como deixar o rosto tantas vezes maior, em palavras.
    pub cresce: &'a dyn Fn(f32) -> String,
    /// Arma do catálogo na mão.
    pub arma: &'a str,
}

pub fn volume_com(p: &Value, quem: Option<&Quem>) -> Saida {
    let cresce = quem.map(|q| q.cresce);
    let arq = PathBuf::from(exige(p, "modelo")?);
    let pasta = PathBuf::from(exige(p, "saida")?);
    let m = Modelo::load(&arq)?;
    let nome = texto(p, "nome").map(String::from).unwrap_or_else(|| {
        // "modelo.json" não diz nada: usa o nome da pasta do personagem.
        let r = radical(&arq);
        let dir = arq.parent().and_then(|d| d.file_name()).map(|d| d.to_string_lossy().to_string());
        if r == "modelo" { dir.unwrap_or(r) } else { r }
    });
    let dirs = direcoes(p.get("direcoes"))?;
    let giros: Vec<f32> = dirs.iter().map(|d| d.1).collect();
    let mut o = VolOpt::default();
    if let Some(i) = numero(p, "inclinacao", 0.0, 80.0)? {
        o.pitch = i;
    }
    if let Some(v) = p.get("luz").filter(|v| !v.is_null()) {
        let n = numeros(v, &["az", "el", "forca"]).map_err(|e| format!("luz: {e}"))?;
        o.luz.az = n[0].unwrap_or(o.luz.az);
        o.luz.el = n[1].unwrap_or(o.luz.el);
    }
    let lib = biblioteca(p)?;
    let padrao = vec!["attack_sword".to_string()];
    let (mut clipes, mut falhas) = clipes_pedidos(&lib, p, if m.golpes.is_empty() { &padrao } else { &m.golpes })?;
    let com_forma = |a: &str| m.formas.iter().any(|f| (f.acoes.is_empty() || f.acoes.iter().any(|x| a.starts_with(x.as_str()))) && f.ossos.iter().any(|o| o.starts_with("weapon")));
    let armado = |a: &str| quem.map_or_else(|| com_forma(a), |q| pf_volume::arma_serve(a, q.arma));
    if p.get("acoes").is_some_and(|v| v == "todas") {
        // "Todas" são as que este personagem consegue fazer.
        clipes.retain(|c| pf_volume::pede_arma(&c.1.name).is_none() || armado(&c.1.name));
    }
    let feitas = clipes.par_iter().map(|(n, c)| ((n, &c.name), protegido(|| pf_volume::animar_e_conferir(&m, c, &giros, &o)))).collect::<Vec<_>>();
    let (mut nomes, mut movimentos, mut partes, mut corpo) = (vec![], vec![], vec![], vec![]);
    for ((n, mov), r) in feitas {
        match r {
            Ok((l, q)) => {
                nomes.push(n.clone());
                movimentos.push(mov.clone());
                for ((mut a, d), dir) in l.into_iter().zip(&dirs) {
                    a.name = format!("{n}_{}", dir.0);
                    corpo.extend(d.into_iter().map(|x| pf_volume::Defeito { direcao: a.name.clone(), ..x }));
                    partes.push((a, q.clone()));
                }
            }
            Err(e) => falhas.push(json!({"acao": n, "erro": e})),
        }
    }
    if partes.is_empty() {
        return Err(format!("nenhuma ação foi gerada ({})", falhas.iter().map(|f| format!("{}: {}", f["acao"], f["erro"])).collect::<Vec<_>>().join(" | ")));
    }
    let giratoria = flag(p, "giratoria");
    if giratoria {
        // O mesmo quadro visto em volta: mostra que o corpo existe de todos os lados.
        let c = lib.get("idle", &Default::default())?;
        let (l, q) = pf_volume::animar(&m, &pf_motion::Clip { frames: c.frames[..1].to_vec(), ..c }, &(0..24).map(|k| k as f32 * 15.0).collect::<Vec<_>>(), &o)?;
        partes.extend(l.into_iter().map(|a| (a, q.clone())));
    }
    let (mut anims, pal) = export::unificar(&m.palette()?, partes)?;
    // Quadro e pivô iguais em todas as ações e direções: trocar de sheet não desloca o boneco.
    export::uniformizar(&mut anims);
    let volta = if giratoria { anims.split_off(nomes.len() * dirs.len()) } else { vec![] };
    let extra = |tipo: &str, acao: &str, movimento: &str| {
        objeto(json!({"tipo": tipo, "acao": acao, "movimento": movimento, "modelo": export::visto_de(&pasta, &arq), "direcoes": dirs.iter().map(|d| json!({"nome": d.0, "giro": n2(d.1)})).collect::<Vec<_>>(),
            "inclinacao": n2(o.pitch), "luz": {"az": n2(o.luz.az), "el": n2(o.luz.el), "forca": 1.0}, "camera": {"yaw": 0.0, "pitch": n2(o.pitch)}}))
    };
    let nomes_dirs: Vec<String> = dirs.iter().map(|d| d.0.clone()).collect();
    let mut acoes = nomes
        .par_iter()
        .zip(&movimentos)
        .zip(anims.par_chunks(dirs.len()))
        .map(|((n, mov), l)| {
            let base = format!("{nome}_{n}");
            let mut v = export::gravar_folha(&pasta, &base, l, &pal, extra("volume", n, mov))?;
            let gif = pasta.join("gifs").join(format!("{base}.gif"));
            export::gravar_gif(&gif, &mosaico(&base, l).ok_or("sem quadros")?, &pal)?;
            let medidas: Vec<(String, Vec<lint::Regra>)> = l.iter().map(|a| (a.name.clone(), lint::animacao(a, &pal))).collect();
            v["nome"] = json!(n);
            v["movimento"] = json!(mov);
            v["gif"] = json!(caminho(&gif));
            v["previas"] = json!(export::gravar_previas(&pasta, &base, l, &nomes_dirs, &pal)?);
            v["quadros"] = json!(l[0].frames.len());
            v["loop"] = json!(l[0].looped);
            v["origem"] = json!(l[0].source);
            v["lint_pior_direcao"] = json!(medidas.iter().map(|m| lint::nota(&m.1)).min());
            Ok((v, medidas))
        })
        .collect::<Res<Vec<_>>>()?;
    let medidas: Vec<(String, Vec<lint::Regra>)> = acoes.iter_mut().flat_map(|a| std::mem::take(&mut a.1)).collect();
    let mut acoes: Vec<Value> = acoes.into_iter().map(|a| a.0).collect();
    if giratoria {
        let base = format!("{nome}_giratoria");
        let frames = volta.iter().map(|a| Frame { sprite: a.frames[0].sprite.clone(), ms: 90 }).collect();
        let um = [Anim { name: base.clone(), frames, looped: true, events: vec![], pivot: volta[0].pivot, speed_px_s: 0.0, source: "câmera dando a volta no modelo".into() }];
        let v = export::gravar_sheet(&pasta, &base, &um, &pal, extra("giro", "giratoria", "idle"))?;
        acoes.push(json!({"nome": "giratoria", "sheet": v["sheet"], "json": v["json"], "gif": v["gifs"][0], "quadros": 24}));
    }
    let frente = pasta.join(format!("{nome}_frente.png"));
    io::save_png(&frente, &anims[0].frames[0].sprite, &pal)?;
    // Prévia: um quadro do meio de cada ação em cada direção.
    let meio: Vec<Anim> = nomes
        .iter()
        .zip(anims.chunks(dirs.len()))
        .map(|(n, l)| {
            let k = l[0].frames.len() / 3;
            Anim { name: n.clone(), frames: l.iter().map(|a| a.frames[k].clone()).collect(), ..l[0].clone() }
        })
        .collect();
    let png = export::conferencia(&meio, &pal, 1560, true, &|_, d| dirs[d].0.clone());
    let mut v = json!({"ok": true, "nome": nome, "acoes": acoes, "frente": caminho(&frente), "direcoes": dirs.iter().map(|d| d.0.clone()).collect::<Vec<_>>(), "cores": pal.len(), "falhas": falhas});
    if let Some((mc, olho, defeitos)) = pf_volume::conferir_rosto(&m, &o, cresce)? {
        v["rosto"] = json!({"olho_px": olho, "meia_largura_px": n2(mc.meia), "aprovado": defeitos.is_empty(), "defeitos": defeitos});
    }
    v["corpo"] = json!({"aprovado": corpo.is_empty(), "defeitos": corpo});
    lint::mao_vazia(&mut v, movimentos.iter().map(String::as_str), &armado, if cresce.is_some() { "arma".into() } else { "uma forma presa a weapon_r ou weapon_l no modelo.json".into() });
    lint::veredito(&mut v, &medidas);
    Ok((v, png))
}

/// Lê {quadros, ms, regioes} de um arquivo, de um texto JSON ou do próprio objeto.
fn ler_viva(v: &Value) -> Res<Viva> {
    let v = match v {
        Value::String(s) if s.trim_start().starts_with(['{', '[']) => serde_json::from_str(s).map_err(|e| format!("regioes: {e}"))?,
        Value::String(s) => io::read_json(s)?,
        v => v.clone(),
    };
    // Só a lista de regiões também serve.
    let v = if v.is_array() { json!({"regioes": v}) } else { v };
    serde_json::from_value(v).map_err(|e| format!("regioes: {e}"))
}

/// Dá movimento a uma imagem convertida: água, folhas, pétalas, cintilação.
pub fn viva(p: &Value) -> Saida {
    let sp = PathBuf::from(exige(p, "sprite")?);
    let (s, pal) = export::abrir_sprite(&sp)?;
    let mut o = ler_viva(p.get("regioes").ok_or("falta o parâmetro 'regioes'")?)?;
    if let Some(n) = inteiro(p, "quadros", 2, 64)? {
        o.quadros = n;
    }
    if let Some(n) = inteiro(p, "ms", 20, 2000)? {
        o.ms = n as u32;
    }
    let nome = texto(p, "nome").map(String::from).unwrap_or_else(|| format!("{}_viva", radical(&sp)));
    let mut a = pf_rig::vivo::animar_cena(&s, &pal, &o)?;
    a.name = nome.clone();
    let mexem = (0..s.px.len()).filter(|&i| a.frames.iter().any(|f| f.sprite.px[i] != s.px[i])).count();
    let um = [a];
    let mut v = export::gravar_sheet(Path::new(exige(p, "saida")?), &nome, &um, &pal, objeto(json!({"tipo": "viva", "sprite": caminho(&sp)})))?;
    v["ok"] = json!(true);
    v["quadros"] = json!(o.quadros);
    v["pixels_que_mudam"] = json!(mexem);
    lint::veredito_da_imagem(&mut v, &[(nome, lint::animacao(&um[0], &pal))]);
    if mexem == 0 {
        let m = "nada se mexeu: confira se as cores e a área das regiões existem na imagem (use palette e dump)";
        lint::avisar(&mut v, m);
        v["aprovado"] = json!(false);
        v["conserto"] = json!([json!(m)].into_iter().chain(v["conserto"].as_array().cloned().unwrap_or_default()).collect::<Vec<_>>());
    }
    Ok((v, export::contato(&um, 1400).and_then(|c| export::previa(&c, &pal, 1400))))
}

pub fn catalogo(chave: &str, l: Vec<(&'static str, &'static str)>, extra: Value) -> Saida {
    let mut v = json!({"ok": true, chave: l.iter().map(|(n, d)| json!({"nome": n, "descricao": d})).collect::<Vec<_>>()});
    for (k, x) in objeto(extra) {
        v[k] = x;
    }
    Ok((v, None))
}

pub fn semente(p: &Value) -> Res<u32> {
    Ok(inteiro(p, "semente", 0, u32::MAX as i64)?.unwrap_or(7) as u32)
}

/// Largura máxima da folha de uma camada animada: cabe na textura de qualquer placa.
const LARGURA_DA_FOLHA: usize = 4096;

/// Paisagem lateral em camadas de parallax, com água, folhas e nuvens em loop.
pub fn paisagem(p: &Value) -> Saida {
    let Some(pedido) = texto(p, "tema") else {
        let nomes = |l: &[(&'static str, &'static str)]| json!(l.iter().map(|(n, d)| (n.to_string(), json!(d))).collect::<Map<String, Value>>());
        let sem: Map<String, Value> = pf_map::temas().iter().map(|t| (t.0.to_string(), json!(pf_map::pecas(t.0).join(", ")))).collect();
        return catalogo("temas", pf_map::temas(), json!({
            "frase": "pixelforce paisagem \"castelo na montanha à noite, com pinheiros, sem pássaros\" -o fundo",
            "horas": ["amanhecer", "dia", "entardecer", "noite"], "marcos": nomes(pf_map::MARCOS), "arvores": nomes(pf_map::ARVORES), "sem": sem,
        }));
    };
    let pasta = PathBuf::from(exige(p, "saida")?);
    // A frase calcula a altura do chão a partir da altura final da tela.
    let mut base = pf_map::CenaOpt::default();
    base.h = inteiro(p, "altura", 96, 720)?.unwrap_or(base.h);
    let (mut o, sobrou) = if pf_map::temas().iter().any(|t| t.0 == pedido.trim()) {
        (pf_map::CenaOpt { tema: pedido.trim().into(), ..base }, vec![])
    } else {
        pf_map::ler_frase_de_paisagem(pedido, &base).ok_or_else(|| {
            let l = |v: Vec<&'static str>| v.join(", ");
            format!("não entendi '{pedido}': diga um tema ({}) e, se quiser, a hora, um marco ({}) e o que tirar", l(pf_map::temas().iter().map(|t| t.0).collect()), l(pf_map::MARCOS.iter().map(|m| m.0).collect()))
        })?
    };
    o.w = inteiro(p, "largura", 160, 1280)?.unwrap_or(o.w);
    o.seed = semente(p)?;
    o.quadros = inteiro(p, "quadros", 1, 64)?.unwrap_or(o.quadros);
    o.chao = inteiro(p, "chao", 0, 360)?.unwrap_or(o.chao);
    for (k, campo) in [("hora", &mut o.hora), ("marco", &mut o.marco), ("arvore", &mut o.arvore)] {
        if let Some(v) = texto(p, k) {
            *campo = v.into();
        }
    }
    if let Some(v) = p.get("sem").filter(|v| !v.is_null()) {
        o.sem.extend(crate::args::lista(v).map_err(|e| format!("sem: {e}"))?);
    }
    let nome = texto(p, "nome").map(String::from).unwrap_or_else(|| format!("paisagem_{}_{}", o.tema, o.hora));
    let c = pf_map::paisagem(&o)?;
    // Na ficha os caminhos partem da pasta dela; na resposta, de onde o comando rodou.
    let camadas = c
        .camadas
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let f = pasta.join("camadas").join(format!("{nome}_{i:02}_{}.png", k.nome));
            io::save_png(&f, &k.quadros[0], &c.palette)?;
            let mut v = json!({"nome": k.nome, "parallax": n2(k.parallax), "arquivo": caminho(&f)});
            if k.quadros.len() > 1 {
                let n = k.quadros.len();
                let colunas = (LARGURA_DA_FOLHA / o.w).clamp(1, n);
                let mut folha = pf_core::Sprite::new(o.w * colunas, o.h * n.div_ceil(colunas));
                for (q, s) in k.quadros.iter().enumerate() {
                    folha.blit(s, (q % colunas * o.w) as i32, (q / colunas * o.h) as i32);
                }
                let f = pasta.join("camadas").join(format!("{nome}_{i:02}_{}_animada.png", k.nome));
                io::save_png(&f, &folha, &c.palette)?;
                v["animada"] = json!({"arquivo": caminho(&f), "quadros": n, "colunas": colunas, "ms": c.anim.frames[0].ms});
            }
            Ok(v)
        })
        .collect::<Res<Vec<Value>>>()?;
    let mut a = c.anim;
    a.name = nome.clone();
    let um = [a];
    let escolhas = json!({"tema": o.tema, "hora": o.hora, "marco": c.marco, "arvore": c.arvore, "sem": o.sem, "semente": o.seed});
    let mut ex = objeto(escolhas.clone());
    ex.insert("tipo".into(), json!("paisagem"));
    if let Some(y) = c.pisa {
        ex.insert("chao".into(), json!(o.chao));
        ex.insert("pisa_y".into(), json!(y));
    }
    let mut daqui = camadas.clone();
    let perto = |v: &mut Value| *v = json!(format!("camadas/{}", v.as_str().unwrap_or("").rsplit('/').next().unwrap_or("")));
    for k in &mut daqui {
        perto(&mut k["arquivo"]);
        if k["animada"].is_object() {
            perto(&mut k["animada"]["arquivo"]);
        }
    }
    ex.insert("camadas".into(), json!(daqui));
    let mut v = export::gravar_sheet(&pasta, &nome, &um, &c.palette, ex)?;
    v["ok"] = json!(true);
    v["pedido"] = escolhas;
    if let Some(y) = c.pisa {
        v["pisa_y"] = json!(y);
    }
    v["camadas"] = json!(camadas);
    v["cores"] = json!(c.palette.len());
    v["como_usar"] = json!("cada camada emenda na horizontal: repita-a lado a lado e ande com ela a câmera × parallax (o comando exportar já monta isso para a Godot). Use --largura e --altura da tela do jogo. O loop inteiro, para tela de título, é o sheet. Outra composição: mude a semente");
    lint::veredito(&mut v, &[(nome, lint::animacao(&um[0], &c.palette))]);
    if !sobrou.is_empty() {
        v["nao_entendi"] = json!(sobrou);
        let diz = format!("fora do desenho: {}. Temas: {}; marcos: {}. {}", sobrou.join(", "), pf_map::temas().iter().map(|t| t.0).collect::<Vec<_>>().join(", "), pf_map::MARCOS.iter().map(|m| m.0).collect::<Vec<_>>().join(", "), crate::cmd::TIRE);
        lint::faltou(&mut v, diz);
    }
    Ok((v, export::previa(&um[0].frames[0].sprite, &c.palette, 1400)))
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::export::tests::pasta;

    fn raiz() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// O arquivo existe e é PNG de paleta (tipo de cor 3), com um byte por pixel no máximo.
    pub fn indexado(v: &Value) -> (u32, u32) {
        let b = std::fs::read(v.as_str().unwrap()).unwrap();
        assert_eq!(&b[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(b[25], 3, "{v} não é indexado");
        let n = |i: usize| u32::from_be_bytes(b[i..i + 4].try_into().unwrap());
        (n(16), n(20))
    }

    #[test]
    fn paisagem_grava_quadros_e_camadas_do_mesmo_tamanho() {
        let d = pasta("paisagem");
        let (v, _) = paisagem(&json!({"tema": "montanha", "hora": "noite", "largura": 192, "altura": 108, "quadros": 3, "saida": d})).unwrap();
        let j: Value = io::read_json(v["json"].as_str().unwrap()).unwrap();
        assert_eq!(j["frames"].as_array().unwrap().len(), 3);
        let l = v["camadas"].as_array().unwrap();
        assert!(l.len() >= 3);
        for c in l {
            assert_eq!(indexado(&c["arquivo"]), (192, 108), "{}", c["nome"]);
        }
        // Do fundo para a frente, cada camada anda igual ou mais que a anterior.
        let f: Vec<f64> = l.iter().map(|c| c["parallax"].as_f64().unwrap()).collect();
        assert!(f.windows(2).all(|w| w[1] >= w[0]), "{f:?}");
        assert!(paisagem(&json!({"tema": "montanha", "hora": "tarde", "saida": d})).is_err());
        assert!(paisagem(&json!({"tema": "nada", "saida": d})).is_err());
    }

    #[test]
    fn paisagem_com_chao_na_menor_tela() {
        let d = pasta("paisagem_chao");
        let (v, _) = paisagem(&json!({"tema": "castle on a mountain at night, with ground", "largura": 160, "altura": 96, "saida": d})).unwrap();
        assert_eq!(v["aprovado"], true, "{v}");
        assert_eq!(v["pisa_y"], 85);
        assert!(v["camadas"].as_array().unwrap().iter().any(|c| c["nome"] == "chao"));
    }

    #[test]
    fn volume_tem_uma_linha_por_direcao() {
        let d = pasta("volume");
        let m = raiz().join("characters/goblin/modelo.json");
        let base = json!({"modelo": m, "acoes": "idle", "saida": d, "assets": raiz().join("assets")});
        let com = |k: &str, x: Value| {
            let mut p = base.clone();
            p[k] = x;
            p
        };
        let (v, _) = volume(&com("direcoes", json!("s,n,45"))).unwrap();
        assert_eq!(v["direcoes"], json!(["s", "n", "45"]));
        assert_eq!(v["nome"], "goblin", "modelo.json usa o nome da pasta");
        let j: Value = io::read_json(v["acoes"][0]["json"].as_str().unwrap()).unwrap();
        let tags: Vec<&str> = j["meta"]["frameTags"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(tags, ["idle_s", "idle_n", "idle_45"]);
        // Frente e costas não podem ser o mesmo desenho.
        let (s, _) = export::abrir_sprite(Path::new(v["acoes"][0]["sheet"].as_str().unwrap())).unwrap();
        let q = |i: usize| {
            let f = &j["frames"][i]["frame"];
            let n = |k: &str| f[k].as_i64().unwrap() as i32;
            s.crop(pf_core::Rect { x0: n("x"), y0: n("y"), x1: n("x") + n("w"), y1: n("y") + n("h") })
        };
        let n = j["frames"].as_array().unwrap().len() / 3;
        assert_ne!(q(0).px, q(n).px);
        assert!(volume(&com("direcoes", json!("norte"))).is_err_and(|e| e.contains("norte")));
        let nomes = |v: Value| direcoes(Some(&v)).unwrap().into_iter().map(|d| d.0).collect::<Vec<_>>();
        assert_eq!((nomes(json!(4)), nomes(json!("8")).len(), nomes(json!("4,90"))), (vec!["s".to_string(), "e".into(), "n".into(), "o".into()], 8, vec!["4".to_string(), "90".into()]));
        assert!(volume(&com("acoes", json!("sambar"))).is_err());
    }

    #[test]
    fn viva_so_mexe_na_area_marcada() {
        let d = pasta("viva");
        let mut s = Sprite::new(48, 32);
        for i in 0..s.px.len() {
            s.px[i] = 1 + (i % 48 / 3 % 2) as u8;
        }
        let pal = pf_core::Palette::from_colors(&[[20, 60, 120], [90, 150, 210], [250, 250, 250]]);
        let sp = d.join("lago.png");
        crate::cmd::gravar_sprite(&sp, &s, &pal, None).unwrap();
        let area = r##"[{"tipo":"agua","area":[[0,16],[48,16],[48,32],[0,32]],"cores":["#143c78","#5a96d2"]}]"##;
        let (v, _) = viva(&json!({"sprite": sp, "regioes": area, "quadros": 6, "saida": d})).unwrap();
        assert!(v["pixels_que_mudam"].as_u64().unwrap() > 20, "{v}");
        assert!(v["avisos"].is_null());
        let j: Value = io::read_json(v["json"].as_str().unwrap()).unwrap();
        let (f, _) = export::abrir_sprite(Path::new(v["sheet"].as_str().unwrap())).unwrap();
        for k in j["frames"].as_array().unwrap() {
            let (x0, y0) = (k["frame"]["x"].as_i64().unwrap() as i32, k["frame"]["y"].as_i64().unwrap() as i32);
            for y in 0..15 {
                for x in 0..48 {
                    assert_eq!(f.get(x0 + x, y0 + y), s.get(x, y), "mexeu fora da água em {x},{y}");
                }
            }
        }
        let (v, _) = viva(&json!({"sprite": sp, "regioes": r##"[{"tipo":"agua","cores":["#ff0000"]}]"##, "saida": d})).unwrap_or((json!({"avisos": ["erro"]}), None));
        assert!(v["avisos"][0].is_string(), "cor que não existe deve avisar");
        assert!(viva(&json!({"sprite": sp, "regioes": "[{\"tipo\":\"lava\"}]", "saida": d})).is_err());
    }
}
