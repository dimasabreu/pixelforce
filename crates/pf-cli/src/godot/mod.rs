//! Exportação para a Godot 4.3 ou mais nova: cenas, recursos e projeto prontos para abrir,
//! conferidos sem a engine.

pub mod classes;
pub mod conferir;
pub mod desenhar;
pub mod escrever;
pub mod mapa;
pub mod tela;
pub mod texto;

use crate::args::lista;
use crate::cmd::{exige, flag, texto as campo, Saida};
use crate::export::caminho;
use escrever::{nome_de, nome_de_no, projeto, props, real, txt, v2, Arquivo, Ativo, Janela, Props};
use pf_core::{io, Rect, Res};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Algo que um gerador deixou na pasta e que vira cena ou recurso.
#[derive(Debug, PartialEq)]
enum Fonte {
    Quadros { nome: String, folhas: Vec<PathBuf> },
    Itens(PathBuf),
    /// Ficha de uma paisagem com as camadas ao lado.
    Paisagem(PathBuf),
    /// Ficha `<nome>.json` de um mapa.
    Mapa(PathBuf),
    /// `<nome>_conjunto.json`: armaduras em peças.
    Conjunto(PathBuf),
    /// Ficha `<nome>_atlas.json` de um kit de interface; as telas ficam ao lado.
    Interface(PathBuf),
}

/// Folhas que servem de conferência ou de peça, não de personagem.
const SO_CONFERENCIA: &[&str] = &["luz", "camera", "giro", "skill", "mapa", "peca"];

fn ler(p: &Path) -> Option<Value> {
    p.extension().is_some_and(|e| e == "json").then(|| io::read_json(p).ok()).flatten()
}

/// Procura o que há para exportar. Desce nas pastas que não têm nada direto nelas.
fn procurar(p: &Path) -> Res<Vec<Fonte>> {
    if p.is_file() {
        return Ok(fontes(&[p.to_path_buf()]));
    }
    let mut l: Vec<PathBuf> = std::fs::read_dir(p).map_err(|e| format!("{}: {e}", p.display()))?.flatten().map(|e| e.path()).collect();
    l.sort();
    let f = fontes(&l);
    if !f.is_empty() {
        return Ok(f);
    }
    let mut o = vec![];
    for d in l.iter().filter(|d| d.is_dir() && !d.file_name().is_some_and(|n| n == "gifs" || n == "icones")) {
        o.extend(procurar(d)?);
    }
    Ok(o)
}

fn fontes(l: &[PathBuf]) -> Vec<Fonte> {
    let mut quadros: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    let mut o = vec![];
    for p in l {
        let Some(v) = ler(p) else { continue };
        let pf = &v["pixelforce"];
        // A ficha do mapa também é uma folha animada; vale como mapa.
        if pf["tipo"] == "mapa" && pf["tiled"].is_string() {
            o.push(Fonte::Mapa(p.clone()));
        } else if pf["tipo"] == "paisagem" && pf["camadas"].is_array() {
            o.push(Fonte::Paisagem(p.clone()));
        } else if v["frames"].is_array() && v["meta"]["frameTags"].is_array() {
            if SO_CONFERENCIA.iter().any(|t| pf["tipo"] == *t) {
                continue;
            }
            let nome = pf["nome"].as_str().map(String::from).unwrap_or_else(|| p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
            let base = pf["acao"].as_str().and_then(|a| nome.strip_suffix(a)).and_then(|n| n.strip_suffix('_')).map(String::from).unwrap_or(nome);
            quadros.entry(base).or_default().push(p.clone());
        } else if v["frames"].is_object() && v["meta"]["tile"].is_number() {
            o.push(Fonte::Itens(p.clone()));
        } else if v["tipo"] == "conjunto" && v["camadas"].is_array() {
            o.push(Fonte::Conjunto(p.clone()));
        } else if v["itens"].is_array() && v["tema"].is_string() && v["paleta"].is_object() {
            o.push(Fonte::Interface(p.clone()));
        }
    }
    o.splice(0..0, quadros.into_iter().map(|(nome, folhas)| Fonte::Quadros { nome, folhas }));
    o
}

fn radical(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
}

fn escrever_fonte(f: &Fonte, destino: &Path) -> Res<Vec<Ativo>> {
    Ok(vec![match f {
        Fonte::Quadros { nome, folhas } => escrever::personagem(nome, folhas, destino)?,
        Fonte::Itens(j) => escrever::itens(j, destino)?,
        Fonte::Mapa(j) => mapa::mapa(j, destino)?,
        Fonte::Conjunto(j) => escrever::conjunto(j, destino)?,
        Fonte::Interface(j) => return tela::interface(j, destino),
        Fonte::Paisagem(j) => return escrever::paisagem(j, destino),
    }])
}

/// Resposta comum: o que foi escrito e o que o fiscal achou.
fn relatorio(raiz: &Path, ativos: &[Ativo]) -> Value {
    let l = conferir::conferir(raiz);
    let mut conserto: Vec<String> = l.erros.clone();
    conserto.extend(ativos.iter().flat_map(|a| a.erros.iter().cloned()));
    conserto.extend(l.avisos.iter().cloned());
    conserto.extend(l.sem_tabela.iter().map(|s| format!("{s}: fora da tabela da 4.3, não conferido")));
    json!({
        "cenas": ativos.iter().map(|a| json!({"nome": a.nome, "tipo": a.tipo, "usar": a.cena.as_ref().map_or_else(|| format!("{}/*.tres", a.arquivos.last().and_then(|p| p.parent()).map(|p| conferir::relativo(raiz, p)).unwrap_or_default()), |c| conferir::relativo(raiz, c))})).collect::<Vec<_>>(),
        "aprovado": conserto.is_empty(),
        "conserto": conserto,
        "conferidos": l.arquivos,
        "como_usar": como_usar(ativos),
        "versao": "Godot 4.3 ou mais nova",
        "nota": "Conferido contra o código e a referência de classes da 4.3, sem abrir a engine."
    })
}

/// `--motor godot` num gerador: escreve cenas e recursos na própria pasta de saída.
pub fn na_pasta(pasta: &Path) -> Res<Value> {
    let f = procurar(pasta)?;
    if f.is_empty() {
        return Err(format!("{}: nada para levar à Godot", pasta.display()));
    }
    let ativos = f.iter().map(|x| escrever_fonte(x, pasta)).collect::<Res<Vec<_>>>()?.concat();
    Ok(relatorio(pasta, &ativos))
}

fn pasta_do_tipo(t: &str) -> &'static str {
    match t {
        "personagem" => "personagens",
        "efeito" => "efeitos",
        "itens" => "itens",
        "mapa" => "mapas",
        "fundo" => "fundos",
        _ => "interface",
    }
}

/// `exportar`: junta várias pastas num projeto que abre e roda.
pub fn exportar(p: &Value) -> Saida {
    let saida = PathBuf::from(exige(p, "saida")?);
    let pastas = lista(p.get("pastas").unwrap_or(&Value::Null)).map_err(|e| format!("pastas: {e}"))?;
    let (mut f, mut pendente) = (vec![], vec![]);
    for q in &pastas {
        let q = Path::new(q);
        if !q.exists() {
            return Err(format!("{}: não existe", q.display()));
        }
        let achou = procurar(q)?;
        if achou.is_empty() {
            return Err(format!("{}: não achei folha de personagem, itens, mapa nem tela. Exporte pastas criadas por criar, bicho, item, modelo3d, volume, animate, vfx, skill, mapa, paisagem ou ui", q.display()));
        }
        f.extend(achou);
        // Arte reprovada não vira entrega aprovada só porque o arquivo está certo.
        pendente.extend(crate::lint::medir(q)?.conserto);
    }
    // Dentro de um projeto que já existe, só entram os arquivos de arte.
    let nosso = |p: &Path| std::fs::read_to_string(p).is_ok_and(|t| t.contains(MARCA));
    let alheio = saida.ancestors().map(|a| a.join("project.godot")).find(|g| g.is_file() && !nosso(g));
    let mut ativos: Vec<Ativo> = vec![];
    let mut kits: Vec<PathBuf> = vec![];
    for x in &f {
        // O nome da pasta depende do tipo, que só se sabe depois de ler; escreve direto nela.
        let (tipo, nome) = match x {
            Fonte::Quadros { nome, folhas } => {
                let v = ler(&folhas[0]).unwrap_or_default();
                (if ["efeito", "viva", "paisagem"].iter().any(|t| v["pixelforce"]["tipo"] == *t) { "efeito" } else { "personagem" }, nome.clone())
            }
            Fonte::Itens(j) => ("itens", radical(j)),
            Fonte::Mapa(j) => ("mapa", radical(j)),
            Fonte::Paisagem(j) => ("fundo", radical(j)),
            Fonte::Conjunto(j) => ("personagem", radical(j).replace("_conjunto", "_modular")),
            Fonte::Interface(j) => ("interface", radical(j).trim_end_matches("_atlas").to_string()),
        };
        let base = saida.join("arte").join(pasta_do_tipo(tipo));
        let mut destino = if tipo == "efeito" { base } else { base.join(&nome) };
        // O mesmo tema em duas pastas: cada atlas só tem as peças das telas dele, então cada um fica na sua.
        if tipo == "interface" {
            if kits.contains(&destino) {
                destino = (2..).map(|k| destino.with_file_name(format!("{nome}_{k}"))).find(|d| !kits.contains(d)).unwrap_or(destino);
            }
            kits.push(destino.clone());
        }
        if ativos.iter().any(|a| a.nome == nome && a.tipo == tipo) {
            return Err(format!("dois {tipo} com o nome {nome}: gere um deles com outro --nome"));
        }
        ativos.extend(escrever_fonte(x, &destino)?);
    }
    let titulo = campo(p, "nome").map(String::from).unwrap_or_else(|| saida.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "Jogo".into()));
    let demo = alheio.is_none() && !flag(p, "sem_demo");
    let (mut previa, mut avisos) = (None, vec![]);
    if demo {
        // Só com telas, abre a primeira que se vê num jogo.
        let telas: Vec<&Ativo> = ativos.iter().filter(|a| a.tipo == "interface").collect();
        let tela = ["menu", "titulo", "hud"].iter().find_map(|n| telas.iter().find(|a| a.nome.contains(n))).or(telas.first());
        let mut principal = tela.map(|a| cena_do(&saida, a)).unwrap_or_default();
        let mut janela = tela.map_or(Janela { w: 960, h: 540 }, |a| Janela { w: a.tam.0, h: a.tam.1 });
        // Vitrine com tudo o que não é tela e, se houver mapa, a cena de jogo.
        if telas.len() < ativos.len() {
            let cena;
            (cena, janela) = vitrine(&saida, &ativos)?;
            escrever::gravar(&saida.join("vitrine.tscn"), &cena)?;
            principal = "vitrine.tscn".into();
        }
        let mut vista = (0.0, 0.0);
        if let Some((cena, j, v)) = cena_de_jogo(&saida, &ativos) {
            escrever::gravar(&saida.join("demo.tscn"), &cena)?;
            (principal, janela, vista) = ("demo.tscn".into(), j, v);
        } else if let Some((cena, j)) = cena_de_fase(&saida, &ativos, &mut avisos) {
            escrever::gravar(&saida.join("demo.tscn"), &cena)?;
            (principal, janela) = ("demo.tscn".into(), j);
        }
        escrever::gravar(&saida.join("project.godot"), &projeto(&titulo, &format!("res://{principal}"), &janela).replacen("; Engine configuration file.\n", &format!("; Engine configuration file.\n; {MARCA}\n"), 1))?;
        let im = desenhar::desenhar(&saida, &saida.join(principal), janela.w as usize, janela.h as usize, vista)?;
        previa = Some(io::encode_rgba(&im)?);
    }
    pendente.extend(fora_de_escala(&ativos));
    let mut v = relatorio(&saida, &ativos);
    if !pendente.is_empty() {
        pendente.extend(v["conserto"].as_array().into_iter().flatten().filter_map(Value::as_str).map(String::from));
        v["aprovado"] = json!(false);
        v["conserto"] = json!(pendente);
    }
    v["ok"] = json!(true);
    if !avisos.is_empty() {
        v["avisos"] = json!(avisos);
    }
    v["pasta"] = json!(caminho(&saida));
    if demo {
        v["projeto"] = json!(caminho(&saida.join("project.godot")));
        let tem = |n: &str| saida.join(n).is_file();
        let abrir = match (tem("demo.tscn"), tem("vitrine.tscn")) {
            (true, _) => "abra a pasta na Godot e aperte F5: roda demo.tscn, o jogo montado. vitrine.tscn põe lado a lado personagens, efeitos e ícones; mapa, fundo e telas têm cada um a sua cena, em cenas",
            (_, true) => "abra a pasta na Godot e aperte F5: roda vitrine.tscn, com personagens, efeitos e ícones lado a lado; mapa, fundo e telas têm cada um a sua cena, em cenas",
            _ => "abra a pasta na Godot e aperte F5",
        };
        v["como_usar"].as_array_mut().into_iter().for_each(|l| l.insert(0, json!(abrir)));
    }
    Ok((v, previa))
}

const MARCA: &str = "Projeto gerado pelo PixelForce";

/// O que quem monta o jogo precisa saber de cada tipo exportado, com nomes que existem nas cenas.
fn como_usar(ativos: &[Ativo]) -> Vec<String> {
    let mut o = vec!["arraste as cenas para o seu jogo: os caminhos são relativos, e a pasta pode mudar de lugar inteira".to_string()];
    let tem = |t: &str| ativos.iter().any(|a| a.tipo == t && a.pecas.is_empty());
    if tem("personagem") {
        o.push("personagem: $Sprite.play(\"walk_se\") toca ação + direção (s, se, e, ne, n, no, o, so). get_meta(\"velocidade_px_s\")[\"walk_se\"] é a velocidade em que o pé não escorrega; get_meta(\"eventos\") traz, por animação, o quadro e o ponto do golpe, do projétil e dos passos".into());
    }
    if let Some(a) = ativos.iter().find(|a| !a.pecas.is_empty()) {
        let vista = a.pecas.iter().find(|p| *p != "Corpo").unwrap_or(&a.pecas[0]);
        o.push(format!("personagem em peças: $Animacao.play(\"walk_se\") move todas juntas. Vestir é $Pecas/{vista}.visible = true ou false, uma por encaixe. Peças de {}: {}", a.nome, a.pecas.join(", ")));
    }
    if tem("efeito") {
        o.push("efeito: a cena é o próprio AnimatedSprite2D, com o ponto do golpe na origem. O que tem lado traz uma animação por direção: play(\"fogo_projetil_ne\"). Se não tem laço, apague com queue_free() no sinal animation_finished".into());
    }
    if tem("itens") {
        o.push("ícones: cada .tres é uma AtlasTexture; use em TextureRect.texture ou em icon de um Button".into());
    }
    if tem("mapa") {
        o.push("mapa: ponha o personagem como filho do nó do mapa, que já ordena por y, para passar por trás das árvores e casas. Pontos/Entrada e os outros Marker2D dizem onde cada coisa nasce; o que é sólido já tem colisão, e a custom data terreno do tile diz onde se pisa".into());
        // Só há o nó da hora em mapa fora do dia.
        if ativos.iter().any(|a| a.tipo == "mapa" && a.cena.as_ref().is_some_and(|c| std::fs::read_to_string(c).is_ok_and(|t| t.contains("CanvasModulate")))) {
            o.push("mapa com hora: o nó Hora (CanvasModulate) escurece a cena inteira, com os personagens, e os nós de Luzes acendem por cima. Para passar do dia à noite no jogo, anime Hora.color e Luzes.visible; para amanhecer de vez, apague os dois".into());
        }
    }
    if let Some(a) = ativos.iter().find(|a| a.tipo == "parallax") {
        o.push(format!("fundo da fase: ponha {}.tscn como primeiro nó; as camadas andam sozinhas com a Camera2D e se repetem para os lados. O desenho cobre {}x{}: gere com --largura e --altura da tela do jogo", a.nome, a.tam.0, a.tam.1));
        o.push(format!("tela de título: {}.tscn é o mesmo fundo em loop, inteiro", a.nome.trim_end_matches("_parallax")));
    }
    if tem("interface") {
        o.push("telas: ponha a cena num CanvasLayer. Cada nó tem nome único: %BarraVida.value = 40, %ValorMoedas.text = \"12\". Casa de item é Button com metadata item, dentro da grade: %Bolsa/Casa1, %Atalhos/Casa1. Para teclado ou controle, chame grab_focus() num botão ao abrir. O tema (*_tema.tres) serve para o jogo inteiro: ponha em theme do nó de cima".into());
    }
    o
}

/// Personagem que não combina com o tamanho das casas e portas do mapa. O par comum é 110 px e tile 48.
fn fora_de_escala(ativos: &[Ativo]) -> Vec<String> {
    let mut o = vec![];
    for m in ativos.iter().filter(|a| a.tile > 0) {
        for g in ativos.iter().filter(|a| a.alto > 0) {
            if g.alto * 10 > m.tile * 34 || g.alto < m.tile {
                let tile = pf_map::tile_para(g.alto) as i64;
                let como = if tile == m.tile { String::new() } else { format!("o mapa com --tile {tile} ou ") };
                o.push(format!("{} tem {} px de altura e o mapa {} usa tile de {}: fica {} para as portas e casas. Gere {como}o personagem com --altura {}", g.nome, g.alto, m.nome, m.tile, if g.alto < m.tile { "pequeno" } else { "grande" }, pf_map::altura_para(m.tile)));
            }
        }
    }
    o
}

fn cena_do(raiz: &Path, a: &Ativo) -> String {
    a.cena.as_ref().map(|c| conferir::relativo(raiz, c)).unwrap_or_default()
}

/// A interface cobre este pedaço da tela?
fn tapa(hud: Option<&Ativo>, r: Rect) -> bool {
    hud.is_some_and(|h| h.areas.iter().any(|a| r.x0 < a.x1 && a.x0 < r.x1 && r.y0 < a.y1 && a.y0 < r.y1))
}

/// Onde cada um pisa no mapa e o canto de cima da vista, com a câmera no primeiro. Em chão a que se chega, fora de pedra e
/// casa, sem árvore na frente e à vista do HUD. Mapa que o programa não sabe refazer: em volta do lugar com nome mais perto do meio.
fn lugares(m: &Ativo, gente: &[&Ativo], hud: Option<&Ativo>, j: &Janela) -> (Vec<(i64, i64)>, (i64, i64)) {
    let mut corpos: Vec<(i32, i32)> = gente.iter().map(|g| ((g.corpo.0 * 4 / 5).max(8), g.corpo.1.max(8))).collect();
    let refeito = m.ficha.as_ref().and_then(|f| crate::mapa::pronto(f, &ler(f)?).ok().flatten());
    if let Some(q) = refeito.filter(|q| (q.mapa.largura_px() as i64, q.mapa.altura_px() as i64) == m.tam) {
        while !corpos.is_empty() {
            if let Some(p) = q.mapa.palco(&corpos, (j.w as i32, j.h as i32), true, &|r| tapa(hud, r)) {
                return (p.pes.iter().map(|p| (p.0 as i64, p.1 as i64)).collect(), (p.canto.0 as i64, p.canto.1 as i64));
            }
            corpos.pop();
        }
    }
    let meio = (m.tam.0 / 2, m.tam.1 / 2);
    let (cx, cy) = m.pontos.values().copied().min_by_key(|p| (p.0 - meio.0).pow(2) + (p.1 - meio.1).pow(2)).unwrap_or(meio);
    // Lugar na beirada: o grupo fica um pouco para dentro.
    let foco = (cx.clamp(48.min(meio.0), (m.tam.0 - 48).max(meio.0)), cy.clamp(96.min(meio.1), (m.tam.1 - 24).max(meio.1)));
    let canto = |c: i64, j: i64, t: i64| (c - j / 2).clamp(0, (t - j).max(0));
    (gente.iter().zip([0, 1, -1, 2]).map(|(_, l)| (foco.0 + l * 40, foco.1)).collect(), (canto(foco.0, j.w, m.tam.0), canto(foco.1, j.h, m.tam.1)))
}

/// Cena de jogo: mapa, até quatro personagens, a câmera no primeiro e o HUD por cima. Devolve também a janela e o canto
/// de cima da vista, já com os limites do mapa.
fn cena_de_jogo(raiz: &Path, ativos: &[Ativo]) -> Option<(String, Janela, (f64, f64))> {
    let m = ativos.iter().find(|a| a.tipo == "mapa")?;
    let gente: Vec<&Ativo> = ativos.iter().filter(|a| a.tipo == "personagem").take(4).collect();
    let hud = ativos.iter().find(|a| a.tipo == "interface" && a.nome.contains("hud"));
    let rel = |a: &Ativo| cena_do(raiz, a);
    let mut a = Arquivo::default();
    a.no("Demo", "Node2D", None, &props(&[("texture_filter", "1".into())]));
    a.cena("Mapa", &rel(m), ".", &vec![]);
    let janela = hud.map_or(Janela { w: 960, h: 540 }, |a| Janela { w: a.tam.0, h: a.tam.1 });
    let (pes, canto) = lugares(m, &gente, hud, &janela);
    for (i, (g, pe)) in gente.iter().zip(&pes).enumerate() {
        let no = nome_de_no(&g.nome);
        a.cena(&no, &rel(g), "Mapa", &props(&[("position", v2(pe.0 as f64, pe.1 as f64))]));
        if i == 0 {
            a.no("Camera", "Camera2D", Some(&format!("Mapa/{no}")), &props(&[("limit_left", "0".into()), ("limit_top", "0".into()), ("limit_right", m.tam.0.to_string()), ("limit_bottom", m.tam.1.to_string())]));
        }
    }
    com_hud(&mut a, raiz, hud);
    Some((a.tscn(), janela, if gente.is_empty() { (0.0, 0.0) } else { (canto.0 as f64, canto.1 as f64) }))
}

fn com_hud(a: &mut Arquivo, raiz: &Path, hud: Option<&Ativo>) {
    if let Some(t) = hud {
        a.no("Interface", "CanvasLayer", Some("."), &vec![]);
        a.cena(&nome_de_no(&t.nome), &cena_do(raiz, t), "Interface", &vec![]);
    }
}

/// Sem mapa, mas com paisagem e gente: a fase vista de lado, com o fundo em camadas atrás dos personagens e o HUD por cima,
/// quando ele tem o tamanho da paisagem. O que não casou vai em `avisos`.
fn cena_de_fase(raiz: &Path, ativos: &[Ativo], avisos: &mut Vec<String>) -> Option<(String, Janela)> {
    let f = ativos.iter().find(|a| a.tipo == "parallax")?;
    let gente: Vec<&Ativo> = ativos.iter().filter(|a| a.tipo == "personagem" && a.tam.1 < f.tam.1).take(4).collect();
    if gente.is_empty() {
        return None;
    }
    let (w, h) = f.tam;
    let fundo = f.nome.trim_end_matches("_parallax");
    let y = f.pisa.unwrap_or(h - 10);
    if f.pisa.is_none() {
        avisos.push(format!("{fundo}: esta paisagem não tem chão em nível, e na demo os personagens pisam a 10 px da base. Para uma fase, gere-a com --chao {}", h / 5));
    }
    let corpo = |g: &Ativo, x: i64| Rect { x0: (x - g.corpo.0 as i64 * 2 / 5) as i32, y0: (y - g.corpo.1 as i64) as i32, x1: (x + g.corpo.0 as i64 * 2 / 5) as i32, y1: y as i32 + 3 };
    let mut hud = ativos.iter().find(|a| a.tipo == "interface" && a.nome.contains("hud"));
    if let Some(t) = hud {
        if t.tam != f.tam {
            avisos.push(format!("{fundo} tem {w}x{h} e a tela {} {}x{}: a demo saiu sem ela. Gere a paisagem com --largura {} --altura {}", t.nome, t.tam.0, t.tam.1, t.tam.0, t.tam.1));
            hud = None;
        } else if tapa(hud, corpo(gente[0], w / 2)) {
            let topo = t.areas.iter().filter(|a| a.x0 < (w / 2) as i32 && (w / 2) as i32 <= a.x1).map(|a| a.y0 as i64).filter(|t| *t > h / 2).min().unwrap_or(h);
            avisos.push(format!("{} cobre os pés do personagem: a demo saiu sem ela. Gere {fundo} com --chao {}", t.nome, h - topo + pf_map::PISADA as i64 + 4));
            hud = None;
        }
    }
    let mut a = Arquivo::default();
    a.no("Demo", "Node2D", None, &props(&[("texture_filter", "1".into())]));
    a.cena("Fundo", &cena_do(raiz, f), ".", &vec![]);
    let mut postos: Vec<Rect> = vec![];
    for (i, g) in gente.iter().enumerate() {
        // O primeiro no meio, com a câmera; os outros em volta, onde não encostam em ninguém nem somem atrás do HUD.
        let quer = w * [50, 28, 72, 88][i] / 100;
        let serve = |x: &i64| { let r = corpo(g, *x); r.x0 >= 0 && r.x1 <= w as i32 && !tapa(hud, r) && postos.iter().all(|p| r.x0 > p.x1 + 4 || p.x0 > r.x1 + 4) };
        let Some(x) = (0..w / 2).flat_map(|d| [quer - d, quer + d]).find(|x| i == 0 || serve(x)) else { continue };
        postos.push(corpo(g, x));
        let no = nome_de_no(&g.nome);
        a.cena(&no, &cena_do(raiz, g), ".", &props(&[("position", v2(x as f64, y as f64))]));
        if i == 0 {
            // A câmera segue o primeiro só na horizontal: o fundo tem a altura da tela.
            a.no("Camera", "Camera2D", Some(&no), &props(&[("limit_top", "0".into()), ("limit_bottom", h.to_string())]));
        }
    }
    com_hud(&mut a, raiz, hud);
    Some((a.tscn(), Janela { w, h }))
}

/// Nó da demonstração: nome, propriedades, classe (vazia = cena pronta) e a cena.
struct NoDemo(String, Props, &'static str, Option<String>);

/// Cena de demonstração sem script: tudo o que foi exportado, parado ou em movimento.
fn vitrine(raiz: &Path, ativos: &[Ativo]) -> Res<(String, Janela)> {
    // A menor janela 16:9 em que tudo cabe.
    let mut a = Arquivo::default();
    let (mut j, mut nos) = (Janela { w: 0, h: 0 }, vec![]);
    let maior = ativos.iter().filter(|t| ["personagem", "efeito", "itens", "fundo"].contains(&t.tipo)).map(|t| t.tam.0 + 32).max().unwrap_or(0);
    for w in [640, 800, 960, 1280, 1600, 1920, 2560, 3840].into_iter().filter(|w| *w >= maior.min(3840)) {
        a = Arquivo::default();
        let (l, alto) = arrumar(raiz, ativos, w, &mut a);
        (j, nos) = (Janela { w, h: w * 9 / 16 }, l);
        if alto <= j.h {
            break;
        }
    }
    a.no("Demo", "Node2D", None, &props(&[("texture_filter", "1".into())]));
    a.no("Fundo", "ColorRect", Some("."), &props(&[("z_index", "-1".into()), ("offset_right", real(j.w as f64)), ("offset_bottom", real(j.h as f64)), ("color", "Color(0.23, 0.25, 0.31, 1)".into())]));
    let mut usados: Vec<String> = vec!["Fundo".into()];
    for NoDemo(nome, p, tipo, cena) in nos {
        let mut n = nome.clone();
        let mut k = 2;
        while usados.contains(&n) {
            n = format!("{nome}{k}");
            k += 1;
        }
        usados.push(n.clone());
        match cena {
            Some(c) => a.cena(&n, &c, ".", &p),
            None => a.no(&n, tipo, Some("."), &p),
        }
    }
    Ok((a.tscn(), j))
}

/// Distribui os ativos em linhas numa janela de largura `larg`. Devolve os nós e a altura usada.
fn arrumar(raiz: &Path, ativos: &[Ativo], larg: i64, a: &mut Arquivo) -> (Vec<NoDemo>, i64) {
    let rel = |p: &Path| conferir::relativo(raiz, p);
    let mut nos = vec![];
    let (mut x, mut y, mut alt) = (16, 16, 0);
    for t in ativos.iter().filter(|t| t.tipo == "personagem") {
        // A cena pronta e, ao lado, algumas ações; o próximo personagem continua na mesma linha se couber.
        let tres = &t.arquivos[t.arquivos.len() - 2];
        // O modular aparece uma vez: as ações dele saem do AnimationPlayer, não de uma folha só.
        let inteiro = tres.file_stem().is_some_and(|n| *n == *t.nome);
        let acoes = if inteiro { acoes_da_folha(tres) } else { vec![] };
        let passo = t.tam.0 * 3 / 4;
        if x > 16 && x + passo * 3 + t.tam.0 > larg {
            (x, y, alt) = (16, y + alt + 8, 0);
        }
        for i in 0..=acoes.len() {
            if x + t.tam.0 > larg {
                // Bicho grande não cabe com as ações numa linha só: as primeiras descem, o resto fica de fora.
                if i > 3 || x == 16 {
                    break;
                }
                (x, y, alt) = (16, y + alt + 8, 0);
            }
            let pos = ("position", v2((x + t.pivo.0) as f64, (y + t.pivo.1) as f64));
            nos.push(match i.checked_sub(1).map(|i| &acoes[i]) {
                None => NoDemo(nome_de_no(&t.nome), props(&[pos]), "", t.cena.as_ref().map(|c| rel(c))),
                Some(ac) => NoDemo(
                    nome_de_no(&format!("{}_{ac}", t.nome)),
                    props(&[pos, ("sprite_frames", a.ext("SpriteFrames", &rel(tres))), ("animation", nome_de(ac)), ("autoplay", txt(ac)), ("centered", "false".into()), ("offset", v2(-t.pivo.0 as f64, -t.pivo.1 as f64))]),
                    "AnimatedSprite2D",
                    None,
                ),
            });
            x += passo;
            alt = alt.max(t.tam.1);
        }
        x += t.tam.0 / 2;
    }
    for (tipo, folga) in [("efeito", 8), ("itens", 4), ("fundo", 8)] {
        if alt > 0 {
            (x, y, alt) = (16, y + alt + folga, 0);
        }
        for t in ativos.iter().filter(|t| t.tipo == tipo) {
            // Itens não têm cena: cada ícone entra como Sprite2D.
            // O fundo em camadas não cabe numa vitrine: ele cobre a tela e se repete.
            let soltos = if t.cena.is_some() { &t.arquivos[..1] } else { &t.arquivos[1..] };
            for p in soltos {
                if x + t.tam.0 > larg - 16 {
                    (x, y, alt) = (16, y + alt + folga, 0);
                }
                let pos = ("position", v2((x + t.pivo.0) as f64, (y + t.pivo.1) as f64));
                nos.push(match &t.cena {
                    Some(c) => NoDemo(nome_de_no(&t.nome), props(&[pos]), "", Some(rel(c))),
                    None => {
                        let nome = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                        NoDemo(format!("Item{}", nome_de_no(&nome)), props(&[pos, ("texture", a.ext("AtlasTexture", &rel(p))), ("centered", "false".into())]), "Sprite2D", None)
                    }
                });
                x += t.tam.0 + folga;
                alt = alt.max(t.tam.1);
            }
        }
    }
    (nos, y + alt + 8)
}

/// Ações que valem mostrar ao lado do personagem parado.
fn acoes_da_folha(tres: &Path) -> Vec<String> {
    let Ok(b) = std::fs::read_to_string(tres).map_err(|e| e.to_string()).and_then(|t| texto::ler(&t, false)) else { return vec![] };
    let Some(texto::Val::Lista(l)) = b.last().and_then(|b| b.prop("animations")) else { return vec![] };
    let nomes: Vec<String> = l.iter().filter_map(|a| a.campo("name")?.texto().map(String::from)).collect();
    let mut o: Vec<String> = vec![];
    for (ini, fim) in [("walk", "_e"), ("run", "_se"), ("attack", "_e"), ("cast", "_s"), ("fly", "_e"), ("jump", "_s"), ("walk", "_n")] {
        let achado = nomes.iter().find(|n| n.starts_with(ini) && n.ends_with(fim)).or_else(|| nomes.iter().find(|n| n.starts_with(ini) && !n.contains('_')));
        if let Some(n) = achado.filter(|n| !o.contains(n)) {
            o.push(n.clone());
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::tests::{anim, pasta};
    use crate::export::{gravar_folha, gravar_json, uniformizar};
    use pf_core::{Anim, Palette, Sprite};
    use serde_json::Map;

    fn pal() -> Palette {
        Palette::from_colors(&[[20, 18, 30], [120, 60, 50], [240, 200, 140]])
    }

    /// Duas folhas do mesmo personagem, com quadro e pivô diferentes.
    fn heroi(d: &Path) -> Vec<Anim> {
        let mut a = vec![anim("idle_s", 4, 16, 24, 2), anim("idle_e", 4, 16, 24, 3)];
        let mut b = vec![anim("walk_s", 6, 22, 30, 2), anim("walk_e", 6, 22, 30, 3)];
        uniformizar(&mut a);
        uniformizar(&mut b);
        let extra = |acao: &str| json!({"tipo": "volume", "acao": acao, "direcoes": [{"nome": "s"}, {"nome": "e"}]}).as_object().cloned().unwrap();
        gravar_folha(d, "heroi_idle", &a, &pal(), extra("idle")).unwrap();
        gravar_folha(d, "heroi_walk", &b, &pal(), extra("walk")).unwrap();
        a.into_iter().chain(b).collect()
    }

    fn icones(d: &Path) -> Sprite {
        let mut f = Sprite::new(32, 16);
        for y in 2..14 {
            for x in 2..14 {
                f.set(x, y, 1 + (x % 3) as u8);
                f.set(16 + x, y, 1 + (y % 3) as u8);
            }
        }
        io::save_png(d.join("bolsa.png"), &f, &pal()).unwrap();
        gravar_json(&d.join("bolsa.json"), &json!({"frames": {"chave": {"frame": {"x": 0, "y": 0, "w": 16, "h": 16}}, "gema": {"frame": {"x": 16, "y": 0, "w": 16, "h": 16}}}, "meta": {"image": "bolsa.png", "tile": 16}})).unwrap();
        f
    }

    #[test]
    fn heroi_fora_da_escala_do_mapa_e_avisado_com_a_saida() {
        let um = |alto: i64, tile: i64| fora_de_escala(&[Ativo { nome: "heroi".into(), alto, ..Default::default() }, Ativo { nome: "vila".into(), tile, ..Default::default() }]);
        for (alto, tile) in [(110, 48), (143, 48), (80, 32), (40, 16), (54, 16), (48, 48)] {
            assert!(um(alto, tile).is_empty(), "{alto} com {tile}");
        }
        let grande = um(80, 16);
        assert!(grande.len() == 1 && grande[0].contains("--tile 32") && grande[0].contains("--altura 37"), "{grande:?}");
        // Boneco no tamanho padrão em mapa do tamanho antigo.
        assert!(um(110, 32)[0].contains("--tile 48"));
        assert!(um(20, 32)[0].contains("pequeno"));
        // Efeito, ícone e bicho não têm altura de gente.
        assert!(um(0, 16).is_empty());
    }

    #[test]
    fn projeto_inteiro_e_aprovado_e_desenha_igual_ao_original() {
        let d = pasta("godot_projeto");
        let (h, i, j) = (d.join("heroi"), d.join("bolsa"), d.join("jogo"));
        let anims = heroi(&h);
        std::fs::create_dir_all(&i).unwrap();
        let folha = icones(&i);
        let (v, png) = exportar(&json!({"pastas": format!("{},{}", caminho(&h), caminho(&i)), "saida": caminho(&j)})).unwrap();
        assert_eq!((&v["aprovado"], &v["conserto"]), (&json!(true), &json!([])));
        assert!(png.is_some() && j.join("project.godot").is_file());
        // A cena, lida de volta, mostra o primeiro quadro com o pivô na origem.
        let cena = j.join("arte/personagens/heroi/heroi.tscn");
        let mut a = Arquivo::default();
        a.no("Teste", "Node2D", None, &props(&[("texture_filter", "1".into())]));
        a.cena("Heroi", "arte/personagens/heroi/heroi.tscn", ".", &props(&[("position", v2(40.0, 50.0))]));
        assert!(cena.is_file());
        std::fs::write(j.join("teste.tscn"), a.tscn()).unwrap();
        let im = desenhar::desenhar(&j, &j.join("teste.tscn"), 80, 80, (0.0, 0.0)).unwrap();
        let q = &anims[0].frames[0].sprite;
        for y in 0..80 {
            for x in 0..80 {
                let e = q.get(x - 40 + anims[0].pivot.0, y - 50 + anims[0].pivot.1);
                let e = if e == 0 { [0; 4] } else { let c = pal().colors[e as usize]; [c[0], c[1], c[2], 255] };
                assert_eq!(im.px[(y * 80 + x) as usize], e, "{x},{y}");
            }
        }
        // O ícone da direita.
        std::fs::write(j.join("i.tscn"), {
            let mut a = Arquivo::default();
            let t = a.ext("AtlasTexture", "arte/itens/bolsa/gema.tres");
            a.no("I", "Sprite2D", None, &props(&[("texture_filter", "1".into()), ("centered", "false".into()), ("texture", t)]));
            a.tscn()
        }).unwrap();
        let im = desenhar::desenhar(&j, &j.join("i.tscn"), 16, 16, (0.0, 0.0)).unwrap();
        assert!((0..256).all(|k| (im.px[k][3] > 0) == (folha.get(16 + k as i32 % 16, k as i32 / 16) > 0)));
        assert_eq!(conferir::conferir(&j).erros, Vec::<String>::new());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn chefe_maior_que_a_janela_aparece_na_vitrine_com_as_acoes() {
        let d = pasta("godot_grande");
        let (h, j) = (d.join("chefao"), d.join("jogo"));
        std::fs::create_dir_all(&h).unwrap();
        for n in ["idle", "walk", "attack", "fly"] {
            let a: Vec<Anim> = ["s", "e"].map(|x| anim(&format!("{n}_{x}"), 2, 700, 320, 2)).to_vec();
            gravar_folha(&h, &format!("chefao_{n}"), &a, &pal(), json!({"tipo": "bicho", "acao": n, "direcoes": [{"nome": "s"}, {"nome": "e"}]}).as_object().cloned().unwrap()).unwrap();
        }
        let (v, _) = exportar(&json!({"pastas": caminho(&h), "saida": caminho(&j)})).unwrap();
        assert_eq!((&v["aprovado"], &v["conserto"]), (&json!(true), &json!([])));
        let t = std::fs::read_to_string(j.join("vitrine.tscn")).unwrap();
        for n in ["Chefao\"", "walk_e\"", "attack_e\"", "fly_e\""] {
            assert!(t.contains(n), "falta {n} em {t}");
        }
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn duracao_laco_e_golpe_chegam_na_cena() {
        let d = pasta("godot_tempo");
        let a = [anim("attack", 4, 16, 24, 2)];
        gravar_folha(&d, "x", &a, &pal(), Map::new()).unwrap();
        let v = na_pasta(&d).unwrap();
        assert_eq!(v["aprovado"], json!(true), "{v}");
        let b = texto::ler(&std::fs::read_to_string(d.join("x.tres")).unwrap(), false).unwrap();
        let Some(texto::Val::Lista(l)) = b.last().unwrap().prop("animations") else { panic!("sem animations") };
        assert_eq!(l[0].campo("loop"), Some(&texto::Val::Bool(false)));
        let vel = l[0].campo("speed").unwrap().numero().unwrap();
        let Some(texto::Val::Lista(q)) = l[0].campo("frames") else { panic!("sem frames") };
        for (q, f) in q.iter().zip(&a[0].frames) {
            let ms = q.campo("duration").unwrap().numero().unwrap() / vel * 1000.0;
            assert!((ms - f.ms as f64).abs() < 0.1, "{ms} x {}", f.ms);
        }
        let c = texto::ler(&std::fs::read_to_string(d.join("x.tscn")).unwrap(), false).unwrap();
        let e = c.iter().find_map(|b| b.prop("metadata/eventos")).unwrap().campo("attack").unwrap().clone();
        let texto::Val::Lista(e) = e else { panic!("sem eventos") };
        assert_eq!(e[0].campo("posicao").unwrap().nums("Vector2").unwrap(), [4.0 - a[0].pivot.0 as f64, 5.0 - a[0].pivot.1 as f64]);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn arquivo_estragado_e_reprovado_com_o_motivo() {
        let d = pasta("godot_ruim");
        heroi(&d);
        na_pasta(&d).unwrap();
        let (tres, tscn) = (d.join("heroi.tres"), d.join("heroi.tscn"));
        let (t0, c0) = (std::fs::read_to_string(&tres).unwrap(), std::fs::read_to_string(&tscn).unwrap());
        assert!(conferir::conferir(&d).erros.is_empty());
        for (cena, de, para, pista) in [
            (true, "autoplay = \"idle_s\"", "autoplay = \"idle_sul\"", "idle_sul"),
            (true, "path=\"heroi.tres\"", "path=\"outro.tres\"", "não existe"),
            (true, "type=\"SpriteFrames\"", "type=\"Texture2D\"", "declarado como"),
            (true, "centered = false", "centrado = false", "não tem a propriedade"),
            (true, "centered = false", "centered = 0", "espera bool"),
            (true, "parent=\".\"", "parent=\"Corpo\"", "não existe acima"),
            (true, "load_steps=3", "load_steps=9", "load_steps"),
            (true, "radius = ", "radius = -", "zero ou negativo"),
            (false, "ExtResource(\"1\")", "ExtResource(\"7\")", "não foi declarado"),
            (false, "region = Rect2(0, 0,", "region = Rect2(900, 0,", "sai da textura"),
            (false, "\"speed\": ", "\"speed\": -", "speed"),
            (false, "[resource]", "[recurso]", "não existe neste tipo"),
            (false, "SubResource(\"AtlasTexture_1\")", "SubResource(\"AtlasTexture_999\")", "declarado antes"),
        ] {
            std::fs::write(&tres, if cena { t0.clone() } else { t0.replacen(de, para, 1) }).unwrap();
            std::fs::write(&tscn, if cena { c0.replacen(de, para, 1) } else { c0.clone() }).unwrap();
            let l = conferir::conferir(&d);
            assert!(l.erros.iter().any(|e| e.contains(pista)), "{de} -> {para}: {:?}", l.erros);
        }
        std::fs::write(&tres, &t0).unwrap();
        std::fs::write(&tscn, c0.replace("texture_filter = 1\n", "")).unwrap();
        assert!(conferir::conferir(&d).avisos.iter().any(|a| a.contains("texture_filter")));
        std::fs::remove_dir_all(d).unwrap();
    }

    /// Toca todas as animações da cena modular e compara cada quadro com as peças empilhadas como o
    /// arquivo do conjunto manda. `cada`: confere um quadro em tantos.
    fn conferir_modular(conjunto: &Path, d: &Path, cada: usize) -> usize {
        let at = escrever::conjunto(conjunto, d).unwrap();
        let l = conferir::conferir(d);
        assert!(l.erros.is_empty() && l.avisos.is_empty() && l.sem_tabela.is_empty(), "{:?} {:?} {:?}", &l.erros[..l.erros.len().min(5)], l.avisos.first(), l.sem_tabela.first());
        let v = io::read_json(conjunto).unwrap();
        let de = conjunto.parent().unwrap();
        let cam = v["camadas"].as_array().unwrap();
        let t = |v: &Value| v.as_str().unwrap().to_string();
        let mut n = 0;
        for (acao, a) in v["acoes"].as_object().unwrap() {
            let folhas: Vec<_> = cam.iter().map(|c| crate::export::ler_sheet(&de.join(t(&c["pasta"])).join(format!("{acao}.json"))).unwrap()).collect();
            for (i, an) in folhas[0].anims.iter().enumerate() {
                let dir = an.name.rsplit('_').next().unwrap();
                let mut ms = 0;
                for (q, fr) in an.frames.iter().enumerate() {
                    n += 1;
                    if n % cada == 0 {
                        let (w, h) = (fr.sprite.w, fr.sprite.h);
                        let mut certo = vec![[0u8; 4]; w * h];
                        for nome in v["ordens"][a["ordem"][dir][q].as_u64().unwrap() as usize].as_array().unwrap() {
                            let k = cam.iter().position(|c| c["nome"] == *nome).unwrap();
                            if cam[k]["usada"] == json!(true) {
                                let s = &folhas[k].anims[i].frames[q].sprite;
                                (0..w * h).filter(|&j| s.px[j] != 0).for_each(|j| {
                                    let c = folhas[k].pal.rgb(s.px[j]);
                                    certo[j] = [c[0], c[1], c[2], 255];
                                });
                            }
                        }
                        // Os pés ficam na origem da cena; a vista anda até o canto do quadro.
                        let vista = (-at.pivo.0 as f64, -at.pivo.1 as f64);
                        let im = desenhar::desenhar_em(d, at.cena.as_ref().unwrap(), w, h, vista, Some((&an.name, ms as f64 / 1000.0 + 0.001))).unwrap();
                        assert!(im.px == certo, "{} quadro {q}", an.name);
                    }
                    ms += fr.ms;
                }
            }
        }
        n
    }

    #[test]
    fn armadura_em_pecas_troca_a_ordem_a_cada_quadro() {
        let d = pasta("godot_modular");
        let nomes = ["corpo", "elmo", "escudo", "escudo_velho"];
        for (k, n) in nomes.iter().enumerate() {
            for (acao, q) in [("idle", 2), ("attack", 3)] {
                let mut l: Vec<Anim> = ["s", "n"].iter().map(|dir| anim(&format!("{acao}_{dir}"), q, 16, 24, 1 + (k % 3) as u8)).collect();
                for a in &mut l {
                    a.looped = acao == "idle";
                    // Cada peça cobre um pedaço, sempre com sobra para as outras aparecerem.
                    a.frames.iter_mut().for_each(|f| (0..24 * 16).filter(|i| k > 0 && (i / 16 + k * 5) % 24 > 12).for_each(|i| f.sprite.px[i] = 0));
                }
                gravar_folha(&d.join("pecas").join(n), acao, &l, &pal(), json!({"tipo": "peca", "acao": acao, "peca": n}).as_object().cloned().unwrap()).unwrap();
            }
        }
        let camada = |(i, n): (usize, &&str)| json!({"nome": n, "pasta": format!("pecas/{n}"), "encaixe": if i > 1 { "escudo" } else { n }, "usada": i < 3});
        let j = d.join("kit_conjunto.json");
        gravar_json(&j, &json!({"tipo": "conjunto", "nome": "kit", "direcoes": ["s", "n"], "camadas": nomes.iter().enumerate().map(camada).collect::<Vec<_>>(),
            "ordens": [["corpo", "elmo", "escudo", "escudo_velho"], ["escudo", "escudo_velho", "corpo", "elmo"], ["elmo", "corpo", "escudo_velho", "escudo"]],
            "acoes": {"idle": {"ordem": {"s": [0, 1], "n": [1, 1]}}, "attack": {"ordem": {"s": [0, 2, 1], "n": [2, 2, 0]}}}})).unwrap();
        assert_eq!(conferir_modular(&j, &d.join("g"), 1), 10);
        // Trilha estragada é achada pelo fiscal.
        let cena = d.join("g/kit_modular.tscn");
        let t = std::fs::read_to_string(&cena).unwrap();
        for (de, para, pista) in [
            ("Pecas/Elmo:frame", "Pecas/Elmo:quadro", "não tem a propriedade quadro"),
            ("Pecas/Elmo:frame", "Pecas/Chapeu:frame", "que não existe"),
            ("tracks/1/type", "tracks/9/type", "ainda não existe"),
            ("\"values\": [0, 1", "\"values\": [0, 7", "não tem o quadro 7"),
            ("\"values\": [&\"idle_s\"]", "\"values\": [&\"idle_x\"]", "idle_x"),
            ("autoplay = \"idle_s\"", "autoplay = \"parado\"", "que não está nas animações"),
            ("length = ", "length = -", "length"),
        ] {
            assert!(t.contains(de), "{de}");
            std::fs::write(&cena, t.replacen(de, para, 1)).unwrap();
            let l = conferir::conferir(&d.join("g"));
            assert!(l.erros.iter().any(|e| e.contains(pista)), "{de} -> {para}: {:?}", l.erros);
        }
        // Pelo comando: a pasta do conjunto vira projeto aprovado.
        let (v, _) = exportar(&json!({"pastas": caminho(&d), "saida": caminho(&d.join("jogo"))})).unwrap();
        assert_eq!((&v["aprovado"], &v["cenas"][0]["nome"]), (&json!(true), &json!("kit_modular")), "{v}");
        assert!(v["como_usar"].to_string().contains("$Pecas/Elmo.visible"), "{}", v["como_usar"]);
        std::fs::remove_dir_all(d).unwrap();
        // Um conjunto de verdade, quando indicado.
        if let Ok(c) = std::env::var("PF_CONJUNTO") {
            let d = pasta("godot_modular_real");
            eprintln!("{} quadros", conferir_modular(Path::new(&c), &d, 29));
            std::fs::remove_dir_all(d).unwrap();
        }
    }

    /// Quanto do que a tela desenha sozinha aparece igual na prévia da demo, por quadrante.
    fn hud_na_demo(j: &Path, png: &[u8]) -> [f32; 4] {
        let arq = j.join("previa.png");
        std::fs::write(&arq, png).unwrap();
        let (demo, l) = (io::load_rgba(&arq).unwrap(), j.join("arte/interface/ui_madeira/hud.tscn"));
        let so = desenhar::desenhar(j, &l, demo.w, demo.h, (0.0, 0.0)).unwrap();
        let mut n = [(0usize, 0usize); 4];
        for (i, c) in so.px.iter().enumerate().filter(|(_, c)| c[3] == 255) {
            let k = (i % demo.w >= demo.w / 2) as usize + 2 * (i / demo.w >= demo.h / 2) as usize;
            n[k] = (n[k].0 + 1, n[k].1 + (demo.px[i][..3] == c[..3]) as usize);
        }
        n.map(|(t, ok)| if t == 0 { 1.0 } else { ok as f32 / t as f32 })
    }

    fn posicao(j: &Path, no: &str) -> (f64, f64) {
        let b = texto::ler(&std::fs::read_to_string(j.join("demo.tscn")).unwrap(), false).unwrap();
        let v = b.iter().find(|b| b.campo_texto("name") == Some(no)).unwrap_or_else(|| panic!("sem {no}")).prop("position").unwrap().nums("Vector2").unwrap();
        (v[0], v[1])
    }

    #[test]
    fn demo_monta_o_mapa_a_gente_e_a_tela_inteira() {
        let d = pasta("godot_demo");
        let (m, h, u, j) = (d.join("campo"), d.join("heroi"), d.join("telas"), d.join("jogo"));
        crate::cmd::executar("mapa", &json!({"bioma": "campo", "largura": 40, "altura": 26, "tile": 16, "semente": 3, "saida": caminho(&m)})).unwrap();
        crate::cmd::executar("ui", &json!({"tema": "madeira", "tela": "hud", "dados": "exemplo", "resolucao": "384x216", "saida": caminho(&u)})).unwrap();
        heroi(&h);
        let (v, png) = exportar(&json!({"pastas": format!("{},{},{}", caminho(&m), caminho(&h), caminho(&u)), "saida": caminho(&j)})).unwrap();
        assert_eq!((&v["aprovado"], &v["conserto"]), (&json!(true), &json!([])), "{v}");
        let q = hud_na_demo(&j, &png.unwrap());
        assert!(q.iter().all(|k| *k > 0.97), "parte da tela sumiu da demo: {q:?}");
        let (x, y) = posicao(&j, "Heroi");
        assert!((16.0..624.0).contains(&x) && (24.0..416.0).contains(&y), "{x},{y}");
        // Olhar a pasta de cima, ou só uma parte do projeto, dá o mesmo resultado: tudo certo.
        for p in [&d, &j, &j.join("arte/interface")] {
            let l = conferir::conferir(p);
            assert!(l.arquivos > 1 && l.erros.is_empty(), "{}: {:?}", caminho(p), l.erros);
        }
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn fase_poe_o_pe_no_chao_e_diz_quando_a_tela_nao_cabe() {
        let d = pasta("godot_fase");
        let (l, h, u) = (d.join("fundo"), d.join("heroi"), d.join("telas"));
        crate::cmd::executar("ui", &json!({"tema": "madeira", "tela": "hud", "dados": "exemplo", "resolucao": "384x216", "saida": caminho(&u)})).unwrap();
        heroi(&h);
        let faz = |jogo: &str, chao: i64, largura: i64| {
            std::fs::remove_dir_all(&l).ok();
            crate::cmd::executar("paisagem", &json!({"tema": "floresta", "largura": largura, "altura": 216, "quadros": 2, "chao": chao, "saida": caminho(&l), "nome": "mata"})).unwrap();
            let j = d.join(jogo);
            let (v, png) = exportar(&json!({"pastas": format!("{},{},{}", caminho(&l), caminho(&h), caminho(&u)), "saida": caminho(&j)})).unwrap();
            assert_eq!(v["aprovado"], json!(true), "{v}");
            let pisa = io::read_json(l.join("mata.json")).unwrap()["pixelforce"]["pisa_y"].as_f64().unwrap();
            assert_eq!(posicao(&j, "Heroi").1, pisa, "o pé não está no chão");
            (j, v, png.unwrap())
        };
        // Chão alto: a tela inteira cabe embaixo dos pés.
        let (j, v, png) = faz("a", 96, 384);
        assert!(v.get("avisos").is_none(), "{}", v["avisos"]);
        let q = hud_na_demo(&j, &png);
        assert!(q.iter().all(|k| *k > 0.97), "parte da tela sumiu da demo: {q:?}");
        // Chão baixo: a barra de atalhos cobriria os pés. Outro tamanho: as duas não combinam. O aviso diz a saída.
        assert!(faz("b", 24, 384).1["avisos"].to_string().contains("--chao"));
        assert!(faz("c", 96, 320).1["avisos"].to_string().contains("--largura 384"));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn paisagem_anda_em_camadas_com_a_camera() {
        let d = pasta("godot_fundo");
        let (l, j) = (d.join("fundo"), d.join("jogo"));
        crate::cmd::executar("paisagem", &json!({"tema": "costa", "largura": 160, "altura": 96, "quadros": 3, "saida": caminho(&l), "nome": "mar"})).unwrap();
        heroi(&d.join("heroi"));
        let (v, _) = exportar(&json!({"pastas": format!("{},{}", caminho(&l), caminho(&d.join("heroi"))), "saida": caminho(&j)})).unwrap();
        assert_eq!((&v["aprovado"], &v["conserto"]), (&json!(true), &json!([])));
        assert!(j.join("demo.tscn").is_file() && v["como_usar"].to_string().contains("mar_parallax.tscn"), "{}", v["como_usar"]);
        let cena = j.join("arte/fundos/mar/mar_parallax.tscn");
        let f = crate::export::ler_sheet(&l.join("mar.json")).unwrap();
        let q = &f.anims[0].frames[0].sprite;
        // Câmera no começo: o mesmo desenho da composição, inteiro.
        let im = desenhar::desenhar(&j, &cena, 160, 96, (0.0, 0.0)).unwrap();
        assert!((0..q.px.len()).all(|i| im.px[i][..3] == f.pal.rgb(q.px[i])));
        // Câmera longe: cada coluna mostra o que a conta de cada camada manda, sem buraco.
        let cam = io::read_json(l.join("mar.json")).unwrap()["pixelforce"]["camadas"].clone();
        let vista = 733;
        let im = desenhar::desenhar(&j, &cena, 200, 96, (vista as f64, 40.0)).unwrap();
        let mut certo = vec![[0u8; 3]; 200 * 96];
        for k in cam.as_array().unwrap() {
            let s = io::load_rgba(l.join(k["arquivo"].as_str().unwrap())).unwrap();
            let anda = (vista as f64 * k["parallax"].as_f64().unwrap()).rem_euclid(160.0);
            for i in 0..certo.len() {
                // Meio pixel arredonda para o pixel mais perto, como a engine.
                let x = (i % 200) as i32 - (0.5 - anda).floor() as i32;
                let c = s.px[i / 200 * 160 + x.rem_euclid(160) as usize];
                if c[3] > 0 {
                    certo[i] = [c[0], c[1], c[2]];
                }
            }
        }
        let erros = (0..certo.len()).filter(|&i| im.px[i][..3] != certo[i]).count();
        assert_eq!(erros, 0);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn telas_do_mesmo_tema_em_pastas_separadas_nao_se_atropelam() {
        let d = pasta("godot_telas_soltas");
        for t in ["hud", "menu"] {
            crate::cmd::executar("ui", &json!({"tema": "madeira", "tela": t, "dados": "exemplo", "resolucao": "320x180", "saida": caminho(&d.join(t))})).unwrap();
        }
        let (v, _) = exportar(&json!({"pastas": format!("{},{}", caminho(&d.join("hud")), caminho(&d.join("menu"))), "saida": caminho(&d.join("jogo"))})).unwrap();
        assert_eq!(v["aprovado"], true, "{v}");
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn projeto_alheio_nao_e_sobrescrito() {
        let d = pasta("godot_alheio");
        heroi(&d.join("heroi"));
        let g = d.join("jogo/project.godot");
        std::fs::create_dir_all(g.parent().unwrap()).unwrap();
        std::fs::write(&g, "config_version=5\n").unwrap();
        let q = |s: &str| json!({"pastas": caminho(&d.join("heroi")), "saida": caminho(&d.join(s))});
        let (v, _) = exportar(&q("jogo/novo")).unwrap();
        assert!(v.get("projeto").is_none() && d.join("jogo/novo/arte/personagens/heroi/heroi.tscn").is_file());
        assert_eq!(std::fs::read_to_string(&g).unwrap(), "config_version=5\n");
        assert!(exportar(&json!({"pastas": "nao_existe", "saida": caminho(&d)})).unwrap_err().contains("não existe"));
        std::fs::remove_dir_all(d).unwrap();
    }
}
