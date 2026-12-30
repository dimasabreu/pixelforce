//! Escreve cenas e recursos da Godot a partir do que os geradores já gravaram. Os caminhos entre
//! arquivos são relativos: a pasta funciona em qualquer lugar do projeto.

use pf_core::{io, Rect, Res};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

// ------------------------------------------------------------------ valores

pub fn txt(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => o.extend(['\\', c]),
            c => o.push(c),
        }
    }
    o + "\""
}

pub fn nome_de(s: &str) -> String {
    format!("&{}", txt(s))
}

/// Número real como a Godot grava: sempre com casa decimal.
pub fn real(v: f64) -> String {
    let v = (v * 1e4).round() / 1e4;
    if v.fract() == 0.0 { format!("{:.1}", if v == 0.0 { 0.0 } else { v }) } else { format!("{v}") }
}

/// Número dentro de Vector2, Rect2 e Color: sem casa decimal quando é inteiro.
fn n(v: f64) -> String {
    let v = (v * 1e4).round() / 1e4;
    format!("{}", if v == 0.0 { 0.0 } else { v })
}

pub fn v2(x: f64, y: f64) -> String {
    format!("Vector2({}, {})", n(x), n(y))
}

pub fn v2i(x: i64, y: i64) -> String {
    format!("Vector2i({x}, {y})")
}

pub fn ret(x: i64, y: i64, w: i64, h: i64) -> String {
    format!("Rect2({x}, {y}, {w}, {h})")
}

pub fn cor(c: [u8; 3]) -> String {
    let [r, g, b] = c.map(|v| n(v as f64 / 255.0));
    format!("Color({r}, {g}, {b}, 1)")
}

/// JSON simples → dicionário da Godot (para `metadata/*`).
pub fn dado(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(x) if x.is_i64() || x.is_u64() => x.to_string(),
        Value::Number(x) => real(x.as_f64().unwrap_or(0.0)),
        Value::String(s) => txt(s),
        Value::Array(a) => format!("[{}]", a.iter().map(dado).collect::<Vec<_>>().join(", ")),
        Value::Object(m) if m.is_empty() => "{}".into(),
        Value::Object(m) => format!("{{\n{}\n}}", m.iter().map(|(k, v)| format!("{}: {}", txt(k), dado(v))).collect::<Vec<_>>().join(",\n")),
    }
}

/// "anao_guerreiro" → "AnaoGuerreiro", sem os sinais que a Godot proíbe em nome de nó.
pub fn nome_de_no(s: &str) -> String {
    let mut o = String::new();
    let mut maiuscula = true;
    for c in s.chars() {
        if !c.is_alphanumeric() {
            maiuscula = true;
        } else if maiuscula {
            o.extend(c.to_uppercase());
            maiuscula = false;
        } else {
            o.push(c);
        }
    }
    if o.is_empty() { "No".into() } else { o }
}

// ------------------------------------------------------------------ montagem

pub type Props = Vec<(String, String)>;

pub fn props(p: &[(&str, String)]) -> Props {
    p.iter().map(|(k, v)| (k.to_string(), v.clone())).collect()
}

fn linhas(p: &Props) -> String {
    p.iter().map(|(k, v)| format!("{k} = {v}\n")).collect()
}

/// Junta recursos e nós e escreve tudo na ordem que a engine lê.
#[derive(Default)]
pub struct Arquivo {
    ext: Vec<(String, String)>,
    sub: Vec<(String, String, String)>,
    nos: String,
}

impl Arquivo {
    /// Recurso de outro arquivo; `path` relativo à pasta deste.
    pub fn ext(&mut self, tipo: &str, path: &str) -> String {
        let i = self.ext.iter().position(|e| e.1 == path).unwrap_or_else(|| {
            self.ext.push((tipo.into(), path.into()));
            self.ext.len() - 1
        });
        format!("ExtResource(\"{}\")", i + 1)
    }

    /// Recurso embutido; dois iguais viram um só.
    pub fn sub(&mut self, tipo: &str, p: &Props) -> String {
        let corpo = linhas(p);
        if let Some(s) = self.sub.iter().find(|s| s.0 == tipo && s.2 == corpo) {
            return format!("SubResource(\"{}\")", s.1);
        }
        let id = format!("{tipo}_{}", self.sub.iter().filter(|s| s.0 == tipo).count() + 1);
        self.sub.push((tipo.into(), id.clone(), corpo));
        format!("SubResource(\"{id}\")")
    }

    /// Nó novo. `pai`: `None` = raiz, `Some(".")` = filho da raiz.
    pub fn no(&mut self, nome: &str, tipo: &str, pai: Option<&str>, p: &Props) {
        let pai = pai.map_or(String::new(), |p| format!(" parent={}", txt(p)));
        self.nos += &format!("\n[node name={} type={}{pai}]\n{}", txt(nome), txt(tipo), linhas(p));
    }

    /// Cópia de outra cena.
    pub fn cena(&mut self, nome: &str, path: &str, pai: &str, p: &Props) {
        let e = self.ext("PackedScene", path);
        self.nos += &format!("\n[node name={} parent={} instance={e}]\n{}", txt(nome), txt(pai), linhas(p));
    }

    fn recursos(&self) -> String {
        let mut o = String::new();
        if !self.ext.is_empty() {
            o.push('\n');
        }
        for (i, (t, p)) in self.ext.iter().enumerate() {
            o += &format!("[ext_resource type={} path={} id=\"{}\"]\n", txt(t), txt(p), i + 1);
        }
        for (t, id, corpo) in &self.sub {
            o += &format!("\n[sub_resource type={} id={}]\n{corpo}", txt(t), txt(id));
        }
        o
    }

    fn passos(&self) -> String {
        let n = self.ext.len() + self.sub.len() + 1;
        if n > 1 { format!(" load_steps={n}") } else { String::new() }
    }

    fn formato(&self, extra: &str) -> i32 {
        // A Godot grava 4 quando há bytes em base64.
        if [&self.nos, extra].iter().any(|t| t.contains("PackedByteArray(\"")) || self.sub.iter().any(|s| s.2.contains("PackedByteArray(\"")) { 4 } else { 3 }
    }

    pub fn tscn(self) -> String {
        format!("[gd_scene{} format={}]\n{}{}", self.passos(), self.formato(""), self.recursos(), self.nos)
    }

    pub fn tres(self, tipo: &str, p: &Props) -> String {
        let corpo = linhas(p);
        format!("[gd_resource type={}{} format={}]\n{}\n[resource]\n{corpo}", txt(tipo), self.passos(), self.formato(&corpo), self.recursos())
    }
}

/// Grava texto; `\n` em qualquer sistema, como a Godot.
pub fn gravar(p: &Path, t: &str) -> Res<()> {
    crate::export::gravar(p, t.as_bytes())
}

/// Leva um arquivo para a pasta de destino, se já não estiver nela.
pub fn trazer(de: &Path, para: &Path) -> Res<()> {
    let igual = matches!((de.canonicalize(), para.canonicalize()), (Ok(a), Ok(b)) if a == b);
    if igual {
        return Ok(());
    }
    let b = std::fs::read(de).map_err(|e| format!("{}: {e}", de.display()))?;
    crate::export::gravar(para, &b)
}

/// O que foi exportado: `cena` é o que se arrasta para o jogo.
#[derive(Debug, Clone, Default)]
pub struct Ativo {
    pub tipo: &'static str,
    pub nome: String,
    pub cena: Option<PathBuf>,
    pub arquivos: Vec<PathBuf>,
    /// Tamanho na tela e distância do canto de cima ao ponto de origem.
    pub tam: (i64, i64),
    pub pivo: (i64, i64),
    /// Ficha do mapa, de onde ele se refaz para saber onde se pisa.
    pub ficha: Option<PathBuf>,
    /// Lugares com nome dentro de um mapa.
    pub pontos: BTreeMap<String, (i64, i64)>,
    /// Altura do corpo de um personagem comum, dos pés ao alto. Zero no que não tem altura de gente.
    pub alto: i64,
    /// Largura e altura do corpo parado, na tela.
    pub corpo: (i32, i32),
    /// O que a tela cobre, em pixels dela.
    pub areas: Vec<Rect>,
    /// Linha em que os pés pisam numa paisagem com chão firme.
    pub pisa: Option<i64>,
    /// Lado do tile de um mapa.
    pub tile: i64,
    /// Nós de um personagem em peças, um por camada.
    pub pecas: Vec<String>,
    /// O que não saiu como devia e o que fazer.
    pub erros: Vec<String>,
}

// ------------------------------------------------------------------ folhas de quadros

struct Tag {
    nome: String,
    de: usize,
    ate: usize,
}

struct Folha {
    v: Value,
    png: PathBuf,
    quadro: (i64, i64),
    pivo: (i64, i64),
    tags: Vec<Tag>,
}

fn num(v: &Value, k: &str) -> i64 {
    v[k].as_i64().unwrap_or(0)
}

impl Folha {
    fn ler(p: &Path) -> Res<Folha> {
        let v = io::read_json(p)?;
        let ruim = |m: &str| format!("{}: {m}", p.display());
        let img = v["meta"]["image"].as_str().ok_or_else(|| ruim("sem meta.image"))?;
        let pf = &v["pixelforce"];
        let quadros = v["frames"].as_array().ok_or_else(|| ruim("sem lista frames"))?;
        let q0 = &quadros.first().ok_or_else(|| ruim("sem quadros"))?["sourceSize"];
        let quadro = (num(q0, "w"), num(q0, "h"));
        let tags = v["meta"]["frameTags"].as_array().ok_or_else(|| ruim("sem frameTags"))?;
        let tags: Vec<Tag> = tags.iter().map(|t| Some(Tag { nome: t["name"].as_str()?.into(), de: t["from"].as_u64()? as usize, ate: t["to"].as_u64()? as usize })).collect::<Option<_>>().ok_or_else(|| ruim("frameTags inválido"))?;
        if let Some(t) = tags.iter().find(|t| t.de > t.ate || t.ate >= quadros.len()) {
            return Err(ruim(&format!("a ação {} aponta para quadros que não existem", t.nome)));
        }
        let pivo = if pf["pivot"].is_object() { (num(&pf["pivot"], "x"), num(&pf["pivot"], "y")) } else { (quadro.0 / 2, quadro.1) };
        Ok(Folha { png: p.with_file_name(img), quadro, pivo, tags, v })
    }

    fn tipo(&self) -> &str {
        self.v["pixelforce"]["tipo"].as_str().unwrap_or("personagem")
    }

    /// Duração de cada quadro e a mais comum: ela dá a velocidade, e as outras são múltiplos dela.
    fn tempos(&self, t: &Tag) -> (Vec<i64>, i64) {
        let ms: Vec<i64> = self.v["frames"].as_array().into_iter().flatten().skip(t.de).take(t.ate + 1 - t.de).map(|q| num(q, "duration").max(1)).collect();
        let base = ms.iter().max_by_key(|&&m| (ms.iter().filter(|&&x| x == m).count(), std::cmp::Reverse(m))).copied().unwrap_or(100);
        (ms, base)
    }

    fn laco(&self, t: &Tag) -> bool {
        self.v["pixelforce"]["tags"][&t.nome]["loop"].as_bool().unwrap_or(true)
    }
}

/// `SpriteFrames` gravado: nomes das animações e o tamanho comum a todas as folhas.
struct Quadros {
    nomes: Vec<String>,
    tam: (i64, i64),
    pivo: (i64, i64),
    arquivos: Vec<PathBuf>,
    /// `metadata/*` de velocidade e eventos, para a raiz da cena.
    dados: Props,
}

/// Folhas do mesmo desenho → um `.tres` em `tres`; as imagens vão para `sub`, ao lado dele.
fn quadros(nome: &str, folhas: &[Folha], tres: &Path, sub: &str) -> Res<Quadros> {
    let destino = tres.parent().unwrap_or(Path::new(""));
    // Folhas de tamanhos diferentes ganham margem, para o pivô cair no mesmo lugar em todas.
    let lado = |f: &dyn Fn(&Folha) -> i64| folhas.iter().map(f).max().unwrap_or(0);
    let (px, py) = (lado(&|f| f.pivo.0), lado(&|f| f.pivo.1));
    let (w, h) = (px + lado(&|f| f.quadro.0 - f.pivo.0), py + lado(&|f| f.quadro.1 - f.pivo.1));

    let mut a = Arquivo::default();
    let mut anims: Vec<(String, String)> = vec![];
    let mut arquivos = vec![];
    let (mut vel, mut eventos) = (serde_json::Map::new(), vec![]);
    for f in folhas {
        let img = format!("{sub}{}", f.png.file_name().ok_or("folha sem nome")?.to_string_lossy());
        trazer(&f.png, &destino.join(&img))?;
        arquivos.push(destino.join(&img));
        let tex = a.ext("Texture2D", &img);
        let pf = &f.v["pixelforce"]["tags"];
        for t in &f.tags {
            if anims.iter().any(|(n, _)| *n == t.nome) {
                return Err(format!("a ação {} aparece em duas folhas de {nome}", t.nome));
            }
            let (ms, base) = f.tempos(t);
            let quadros = &f.v["frames"].as_array().map(|q| &q[t.de..=t.ate]).unwrap_or(&[]);
            let mut qs = vec![];
            for (q, m) in quadros.iter().zip(&ms) {
                let (r, s) = (&q["frame"], &q["spriteSourceSize"]);
                if q["rotated"].as_bool().unwrap_or(false) {
                    return Err(format!("{}: quadro girado não serve para a Godot", f.png.display()));
                }
                let mut p = props(&[("atlas", tex.clone()), ("region", ret(num(r, "x"), num(r, "y"), num(r, "w"), num(r, "h")))]);
                let mg = (num(s, "x") + px - f.pivo.0, num(s, "y") + py - f.pivo.1);
                let falta = (w - num(r, "w"), h - num(r, "h"));
                if (mg, falta) != ((0, 0), (0, 0)) {
                    p.push(("margin".into(), ret(mg.0, mg.1, falta.0, falta.1)));
                }
                qs.push(format!("{{\n\"duration\": {},\n\"texture\": {}\n}}", real(*m as f64 / base as f64), a.sub("AtlasTexture", &p)));
            }
            anims.push((t.nome.clone(), format!("{{\n\"frames\": [{}],\n\"loop\": {},\n\"name\": {},\n\"speed\": {}\n}}", qs.join(", "), f.laco(t), nome_de(&t.nome), real(1000.0 / base as f64))));
            if let Some(v) = pf[&t.nome]["speed_px_s"].as_f64().filter(|v| *v != 0.0) {
                vel.insert(t.nome.clone(), serde_json::json!(v));
            }
            let ev: Vec<String> = pf[&t.nome]["eventos"].as_array().into_iter().flatten().map(|e| {
                format!("{{\n\"nome\": {},\n\"posicao\": {},\n\"quadro\": {}\n}}", dado(&e["nome"]), v2((num(e, "x") - f.pivo.0) as f64, (num(e, "y") - f.pivo.1) as f64), num(e, "quadro"))
            }).collect();
            if !ev.is_empty() {
                eventos.push(format!("{}: [{}]", txt(&t.nome), ev.join(", ")));
            }
        }
    }
    let lista = format!("[{}]", anims.iter().map(|x| x.1.as_str()).collect::<Vec<_>>().join(", "));
    gravar(tres, &a.tres("SpriteFrames", &props(&[("animations", lista)])))?;
    arquivos.push(tres.into());
    let mut dados: Props = vec![];
    if !vel.is_empty() {
        dados.push(("metadata/velocidade_px_s".into(), dado(&Value::Object(vel))));
    }
    if !eventos.is_empty() {
        dados.push(("metadata/eventos".into(), format!("{{\n{}\n}}", eventos.join(",\n"))));
    }
    Ok(Quadros { nomes: anims.into_iter().map(|a| a.0).collect(), tam: (w, h), pivo: (px, py), arquivos, dados })
}

/// Parado e de frente, se houver; senão a primeira ação.
fn acao_inicial(nomes: &[String]) -> Res<&str> {
    let fixo = ["idle_s", "idle", "parado_s", "parado"].into_iter().find(|p| nomes.iter().any(|n| n == p));
    fixo.or_else(|| nomes.iter().map(String::as_str).find(|n| n.starts_with("idle"))).or(nomes.first().map(String::as_str)).ok_or_else(|| "folha sem nenhuma ação".into())
}

/// Folhas do mesmo personagem → um `SpriteFrames` e uma cena com os pés na origem.
pub fn personagem(nome: &str, jsons: &[PathBuf], destino: &Path) -> Res<Ativo> {
    let folhas: Vec<Folha> = jsons.iter().map(|p| Folha::ler(p)).collect::<Res<_>>()?;
    let f0 = folhas.first().ok_or("nenhuma folha para exportar")?;
    let q = quadros(nome, &folhas, &destino.join(format!("{nome}.tres")), "")?;
    let primeira = acao_inicial(&q.nomes)?;
    let efeito = matches!(f0.tipo(), "efeito" | "skill" | "viva" | "paisagem");
    let varias = f0.v["pixelforce"]["direcoes"].as_array().is_some_and(|d| d.len() > 1);
    let mut c = Arquivo::default();
    let (mut alto, mut corpo) = (0, (0, 0));
    let sf = c.ext("SpriteFrames", &format!("{nome}.tres"));
    let mut sprite = props(&[("sprite_frames", sf), ("animation", nome_de(primeira)), ("autoplay", txt(primeira)), ("centered", "false".into()), ("offset", v2(-q.pivo.0 as f64, -q.pivo.1 as f64))]);
    if efeito {
        sprite.insert(0, ("texture_filter".into(), "1".into()));
        sprite.extend(q.dados.clone());
        c.no(&nome_de_no(nome), "AnimatedSprite2D", None, &sprite);
    } else {
        raiz_do_corpo(&mut c, nome, varias, &q.dados);
        c.no("Sprite", "AnimatedSprite2D", Some("."), &sprite);
        corpo = colisao(&mut c, f0, primeira, varias)?;
        alto = corpo.1 as i64;
        // Criatura pode ter o tamanho que quiser.
        if f0.tipo() == "bicho" {
            alto = 0;
        }
    }
    let tscn = destino.join(format!("{nome}.tscn"));
    gravar(&tscn, &c.tscn())?;
    let mut arquivos = q.arquivos;
    arquivos.push(tscn.clone());
    Ok(Ativo { tipo: if efeito { "efeito" } else { "personagem" }, nome: nome.into(), cena: Some(tscn), arquivos, tam: q.tam, pivo: q.pivo, alto, corpo, ..Default::default() })
}

/// Paisagem → o loop inteiro, para tela de título, e a cena em camadas, que anda com a câmera da fase.
pub fn paisagem(json: &Path, destino: &Path) -> Res<Vec<Ativo>> {
    let f = Folha::ler(json)?;
    let ruim = |m: &str| format!("{}: {m}", json.display());
    let nome = json.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let mut inteira = personagem(&nome, &[json.to_path_buf()], destino)?;
    inteira.tipo = "fundo";
    let (w, h) = f.quadro;
    let de = json.parent().unwrap_or(Path::new(""));
    // O nome do arquivo basta: as camadas moram na pasta `camadas`, ao lado da ficha.
    let traz = |v: &Value| -> Res<String> {
        let n = v.as_str().and_then(|s| s.rsplit(['/', '\\']).next()).ok_or_else(|| ruim("camada sem arquivo"))?;
        let rel = format!("camadas/{n}");
        trazer(&de.join(&rel), &destino.join(&rel))?;
        Ok(rel)
    };
    let (mut c, mut sf, mut anims, mut arquivos) = (Arquivo::default(), Arquivo::default(), vec![], vec![]);
    let folha = format!("{nome}_camadas.tres");
    c.no(&nome_de_no(&format!("{nome}_parallax")), "Node2D", None, &props(&[("texture_filter", "1".into())]));
    for k in f.v["pixelforce"]["camadas"].as_array().ok_or_else(|| ruim("sem camadas"))? {
        let camada = k["nome"].as_str().ok_or_else(|| ruim("camada sem nome"))?;
        let no = nome_de_no(camada);
        // Na vertical fica presa à tela: o desenho cobre a janela inteira onde quer que a câmera esteja.
        c.no(&no, "Parallax2D", Some("."), &props(&[("scroll_scale", v2(k["parallax"].as_f64().unwrap_or(1.0), 0.0)), ("repeat_size", v2(w as f64, 0.0)), ("repeat_times", "3".into())]));
        let a = &k["animada"];
        if a.is_object() {
            let rel = traz(&a["arquivo"])?;
            let (n, colunas, ms) = (num(a, "quadros").max(1), num(a, "colunas").max(1), num(a, "ms").max(1));
            let tex = sf.ext("Texture2D", &rel);
            let qs: Vec<String> = (0..n).map(|q| format!("{{\n\"duration\": 1.0,\n\"texture\": {}\n}}", sf.sub("AtlasTexture", &props(&[("atlas", tex.clone()), ("region", ret(q % colunas * w, q / colunas * h, w, h))])))).collect();
            anims.push(format!("{{\n\"frames\": [{}],\n\"loop\": true,\n\"name\": {},\n\"speed\": {}\n}}", qs.join(", "), nome_de(camada), real(1000.0 / ms as f64)));
            arquivos.push(destino.join(&rel));
            let e = c.ext("SpriteFrames", &folha);
            c.no("Desenho", "AnimatedSprite2D", Some(&no), &props(&[("sprite_frames", e), ("animation", nome_de(camada)), ("autoplay", txt(camada)), ("centered", "false".into())]));
        } else {
            let rel = traz(&k["arquivo"])?;
            arquivos.push(destino.join(&rel));
            let e = c.ext("Texture2D", &rel);
            c.no("Desenho", "Sprite2D", Some(&no), &props(&[("texture", e), ("centered", "false".into())]));
        }
    }
    if !anims.is_empty() {
        gravar(&destino.join(&folha), &sf.tres("SpriteFrames", &props(&[("animations", format!("[{}]", anims.join(", ")))])))?;
        arquivos.push(destino.join(&folha));
    }
    let nome = format!("{nome}_parallax");
    let tscn = destino.join(format!("{nome}.tscn"));
    gravar(&tscn, &c.tscn())?;
    arquivos.push(tscn.clone());
    Ok(vec![inteira, Ativo { tipo: "parallax", nome, cena: Some(tscn), arquivos, tam: (w, h), pisa: f.v["pixelforce"]["pisa_y"].as_i64(), ..Default::default() }])
}

fn raiz_do_corpo(c: &mut Arquivo, nome: &str, varias: bool, dados: &Props) {
    let mut p = props(&[("texture_filter", "1".into())]);
    if varias {
        // Visto de cima não há chão embaixo do corpo: anda livre nos dois eixos.
        p.push(("motion_mode".into(), "1".into()));
    }
    p.extend(dados.clone());
    c.no(&nome_de_no(nome), "CharacterBody2D", None, &p);
}

/// Escreve a colisão e devolve a largura e a altura do corpo.
fn colisao(c: &mut Arquivo, f: &Folha, acao: &str, varias: bool) -> Res<(i32, i32)> {
    let (forma, centro, medida) = corpo(f, acao, varias)?;
    let s = match forma {
        Forma::Circulo(r) => c.sub("CircleShape2D", &props(&[("radius", real(r))])),
        Forma::Capsula(r, h) => c.sub("CapsuleShape2D", &props(&[("radius", real(r)), ("height", real(h))])),
    };
    c.no("Colisao", "CollisionShape2D", Some("."), &props(&[("position", v2(0.0, centro)), ("shape", s)]));
    Ok(medida)
}

/// Diferença de altura entre uma peça e a seguinte: a engine ordena pelo y, e isto não chega a
/// deslocar nenhum pixel.
const DEGRAU: f64 = 0.002;

/// Conjunto de armaduras → um nó por peça, todos no mesmo ponto, e um `AnimationPlayer` que toca
/// as peças juntas e troca a ordem de desenho quadro a quadro. Vestir é mostrar ou esconder o nó.
pub fn conjunto(json: &Path, destino: &Path) -> Res<Ativo> {
    let v = io::read_json(json)?;
    let ruim = |m: &str| format!("{}: {m}", json.display());
    let de = json.parent().unwrap_or(Path::new(""));
    let nome = format!("{}_modular", v["nome"].as_str().ok_or_else(|| ruim("sem nome"))?);
    let camadas: Vec<(&str, &str, bool)> = v["camadas"].as_array().into_iter().flatten().map(|c| Some((c["nome"].as_str()?, c["pasta"].as_str()?, c["usada"].as_bool()?))).collect::<Option<_>>().ok_or_else(|| ruim("camada incompleta"))?;
    let acoes: Vec<&String> = v["acoes"].as_object().ok_or_else(|| ruim("sem ações"))?.keys().collect();
    // Posição de cada camada em cada sequência de desenho.
    let ordens: Vec<Vec<usize>> = v["ordens"].as_array().into_iter().flatten().map(|o| camadas.iter().map(|c| o.as_array()?.iter().position(|n| n == c.0)).collect::<Option<_>>()).collect::<Option<_>>().ok_or_else(|| ruim("ordem sem todas as camadas"))?;

    let mut pecas = vec![];
    for (n, pasta, _) in &camadas {
        let folhas: Vec<Folha> = acoes.iter().map(|a| Folha::ler(&de.join(pasta).join(format!("{a}.json")))).collect::<Res<_>>()?;
        let q = quadros(n, &folhas, &destino.join("pecas").join(format!("{n}.tres")), &format!("{n}/"))?;
        pecas.push((folhas, q));
    }
    let (corpo, qc) = pecas.first().ok_or_else(|| ruim("sem camadas"))?;
    let primeira = acao_inicial(&qc.nomes)?.to_string();
    let nos: Vec<String> = camadas.iter().map(|c| nome_de_no(c.0)).collect();

    let mut c = Arquivo::default();
    let mut lista = vec![];
    let mut inicio = vec![0; camadas.len()];
    for f in corpo {
        let acao = f.v["pixelforce"]["acao"].as_str().unwrap_or("");
        for t in &f.tags {
            let dir = t.nome.strip_prefix(acao).and_then(|d| d.strip_prefix('_')).unwrap_or("");
            let ordem: Vec<usize> = v["acoes"][acao]["ordem"][dir].as_array().into_iter().flatten().map(|o| o.as_u64().map(|o| o as usize).filter(|o| *o < ordens.len())).collect::<Option<_>>().ok_or_else(|| ruim("ordem inválida"))?;
            let (ms, _) = f.tempos(t);
            if ordem.len() != ms.len() {
                return Err(ruim(&format!("{}: {} quadros e {} ordens", t.nome, ms.len(), ordem.len())));
            }
            if t.nome == primeira {
                inicio = ordens[ordem[0]].clone();
            }
            let tempos: Vec<f64> = ms.iter().scan(0, |s, m| { let t = *s; *s += m; Some(t as f64 / 1000.0) }).collect();
            let mut p = props(&[("resource_name", txt(&t.nome)), ("length", real(ms.iter().sum::<i64>() as f64 / 1000.0))]);
            if f.laco(t) {
                p.push(("loop_mode".into(), "1".into()));
            }
            p.push(("step".into(), "0.01".into()));
            let mut k = 0;
            for (i, no) in nos.iter().enumerate() {
                let altura: Vec<usize> = ordem.iter().map(|o| ordens[*o][i]).collect();
                // Só entra chave onde a ordem muda.
                let muda: Vec<usize> = (0..altura.len()).filter(|&q| q == 0 || altura[q] != altura[q - 1]).collect();
                let trilhas = [
                    ("animation", vec![0.0], vec![nome_de(&t.nome)]),
                    ("frame", tempos.clone(), (0..ms.len()).map(|q| q.to_string()).collect()),
                    ("position", muda.iter().map(|&q| tempos[q]).collect(), muda.iter().map(|&q| v2(0.0, altura[q] as f64 * DEGRAU)).collect()),
                ];
                for (que, quando, valores) in trilhas {
                    trilha(&mut p, k, &format!("Pecas/{no}:{que}"), &quando, &valores);
                    k += 1;
                }
            }
            lista.push(format!("{}: {}", nome_de(&t.nome), c.sub("Animation", &p)));
        }
    }
    let bib = c.sub("AnimationLibrary", &props(&[("_data", format!("{{\n{}\n}}", lista.join(",\n")))]));
    raiz_do_corpo(&mut c, &nome, v["direcoes"].as_array().is_some_and(|d| d.len() > 1), &qc.dados);
    c.no("Pecas", "Node2D", Some("."), &props(&[("y_sort_enabled", "true".into())]));
    let mut arquivos = vec![];
    for (i, ((n, _, usada), (_, q))) in camadas.iter().zip(&pecas).enumerate() {
        let sf = c.ext("SpriteFrames", &format!("pecas/{n}.tres"));
        let mut p = props(&[("position", v2(0.0, inicio[i] as f64 * DEGRAU)), ("sprite_frames", sf), ("animation", nome_de(&primeira)), ("centered", "false".into()), ("offset", v2(-q.pivo.0 as f64, -q.pivo.1 as f64))]);
        if !usada {
            p.insert(0, ("visible".into(), "false".into()));
        }
        c.no(&nos[i], "AnimatedSprite2D", Some("Pecas"), &p);
        arquivos.extend(q.arquivos.iter().cloned());
    }
    let f = corpo.iter().find(|f| f.tags.iter().any(|t| t.nome == primeira)).unwrap_or(&corpo[0]);
    let corpo = colisao(&mut c, f, &primeira, true)?;
    c.no("Animacao", "AnimationPlayer", Some("."), &props(&[("libraries", format!("{{\n\"\": {bib}\n}}")), ("autoplay", txt(&primeira))]));
    let tscn = destino.join(format!("{nome}.tscn"));
    gravar(&tscn, &c.tscn())?;
    arquivos.push(tscn.clone());
    let (tam, pivo) = (qc.tam, qc.pivo);
    Ok(Ativo { tipo: "personagem", nome, cena: Some(tscn), arquivos, tam, pivo, alto: corpo.1 as i64, corpo, pecas: nos, ..Default::default() })
}

/// Trilha de valores com troca seca, sem mistura entre quadros.
fn trilha(p: &mut Props, k: usize, alvo: &str, quando: &[f64], valores: &[String]) {
    let lista = |l: &mut dyn Iterator<Item = String>| l.collect::<Vec<_>>().join(", ");
    p.extend(props(&[
        (&format!("tracks/{k}/type"), txt("value")),
        (&format!("tracks/{k}/imported"), "false".into()),
        (&format!("tracks/{k}/enabled"), "true".into()),
        (&format!("tracks/{k}/path"), format!("NodePath({})", txt(alvo))),
        (&format!("tracks/{k}/interp"), "1".into()),
        (&format!("tracks/{k}/loop_wrap"), "true".into()),
        (&format!("tracks/{k}/keys"), format!("{{\n\"times\": PackedFloat32Array({}),\n\"transitions\": PackedFloat32Array({}),\n\"update\": 1,\n\"values\": [{}]\n}}", lista(&mut quando.iter().map(|t| n(*t))), lista(&mut quando.iter().map(|_| "1".into())), valores.join(", "))),
    ]));
}

enum Forma {
    Circulo(f64),
    Capsula(f64, f64),
}

/// Colisão tirada do desenho: visto de cima, um círculo nos pés; de lado, uma cápsula no corpo.
fn corpo(f: &Folha, acao: &str, de_cima: bool) -> Res<(Forma, f64, (i32, i32))> {
    let t = f.tags.iter().find(|t| t.nome == acao).unwrap_or(&f.tags[0]);
    let q = &f.v["frames"][t.de]["frame"];
    let im = io::load_rgba(&f.png)?;
    let (x0, y0, w, h) = (num(q, "x"), num(q, "y"), num(q, "w"), num(q, "h"));
    let cheio = |x: i64, y: i64| im.px[((y0 + y) as usize) * im.w + (x0 + x) as usize][3] > 0;
    // Largura do corpo em cada linha: o trecho cheio que passa mais perto do pivô.
    let ate = f.pivo.1.min(h);
    let topo = (0..ate).find(|&y| (0..w).any(|x| cheio(x, y))).unwrap_or(0);
    let alt = (ate - topo).max(1);
    let colunas = |mut l: Box<dyn Iterator<Item = i64>>| l.find(|&x| (0..h).any(|y| cheio(x, y))).unwrap_or(w / 2);
    let medida = ((colunas(Box::new((0..w).rev())) - colunas(Box::new(0..w)) + 1) as i32, alt as i32);
    let faixa = |de: i64, ate: i64| {
        let c: Vec<i64> = (de.max(0)..ate).flat_map(|y| (0..w).filter(move |&x| cheio(x, y)).map(|x| (x - f.pivo.0).abs())).collect();
        let mut c = c;
        c.sort_unstable();
        // 85%: ignora ponta de arma, capa e cauda.
        c.get(c.len() * 85 / 100).copied().unwrap_or(4) as f64
    };
    if de_cima {
        let r = faixa(ate - (alt / 6).max(3), ate).clamp(3.0, (alt as f64 / 3.0).max(4.0));
        return Ok((Forma::Circulo(r), -(r / 2.0).round(), medida));
    }
    let r = faixa(topo, ate).clamp(3.0, (alt as f64 / 2.0).max(3.0));
    Ok((Forma::Capsula(r, alt as f64), -(alt as f64 / 2.0).round(), medida))
}

// ------------------------------------------------------------------ itens

/// Folha de ícones → um `AtlasTexture` por item, pronto para `TextureRect.texture`.
pub fn itens(json: &Path, destino: &Path) -> Res<Ativo> {
    let v = io::read_json(json)?;
    let img = v["meta"]["image"].as_str().ok_or_else(|| format!("{}: sem meta.image", json.display()))?;
    trazer(&json.with_file_name(img), &destino.join(img))?;
    let mut arquivos = vec![destino.join(img)];
    for (nome, f) in v["frames"].as_object().into_iter().flatten() {
        let r = &f["frame"];
        let mut a = Arquivo::default();
        let tex = a.ext("Texture2D", img);
        let p = destino.join(format!("{nome}.tres"));
        gravar(&p, &a.tres("AtlasTexture", &props(&[("atlas", tex), ("region", ret(num(r, "x"), num(r, "y"), num(r, "w"), num(r, "h")))])))?;
        arquivos.push(p);
    }
    let t = v["meta"]["tile"].as_i64().unwrap_or(32);
    let nome = Path::new(img).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    Ok(Ativo { tipo: "itens", nome, cena: None, arquivos, tam: (t, t), pivo: (0, 0), ..Default::default() })
}

// ------------------------------------------------------------------ projeto

pub struct Janela {
    pub w: i64,
    pub h: i64,
}

/// project.godot com o que pixel art precisa: filtro mais próximo e escala inteira.
pub fn projeto(nome: &str, principal: &str, j: &Janela) -> String {
    let k = (1280 / j.w).max(1);
    format!(
        "; Engine configuration file.\n; It's best edited using the editor UI and not directly,\n; since the parameters that go here are not all obvious.\n;\n; Format:\n;   [section] ; section goes between []\n;   param=value ; assign values to parameters\n\nconfig_version=5\n\n[application]\n\nconfig/name={}\nrun/main_scene={}\nconfig/features=PackedStringArray(\"4.3\")\n\n[display]\n\nwindow/size/viewport_width={}\nwindow/size/viewport_height={}\nwindow/size/window_width_override={}\nwindow/size/window_height_override={}\nwindow/stretch/mode=\"viewport\"\nwindow/stretch/scale_mode=\"integer\"\n\n[rendering]\n\ntextures/canvas_textures/default_texture_filter=0\n2d/snap/snap_2d_transforms_to_pixel=true\n",
        txt(nome), txt(principal), j.w, j.h, j.w * k, j.h * k
    )
}
