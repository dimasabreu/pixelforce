//! Confere arquivos da Godot sem a Godot: lê como a engine lê e aponta tudo o que ela
//! recusaria, ignoraria em silêncio ou mostraria borrado. Cada problema diz arquivo e linha.

use super::classes::{self, coord, herda, indice, propriedade, secao_de_tema, tem_item_de_tema, Achado};
use super::texto::{ler, Bloco, Val};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;

#[derive(Default, Debug)]
pub struct Laudo {
    /// A engine recusa, ignora ou mostra errado.
    pub erros: Vec<String>,
    /// Abre, mas não fica como pixel art deve ficar.
    pub avisos: Vec<String>,
    /// Classe ou propriedade fora da tabela: nada foi afirmado sobre ela.
    pub sem_tabela: Vec<String>,
    pub arquivos: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Png {
    pub w: u32,
    pub h: u32,
    /// Vira RGBA8 na Godot (tem canal alfa ou tRNS).
    pub rgba: bool,
}

/// Tamanho e transparência de um PNG, só pelo cabeçalho.
pub fn png(p: &Path) -> Option<Png> {
    let b = std::fs::read(p).ok()?;
    if b.get(..8)? != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let u = |i: usize| b.get(i..i + 4).map(|x| u32::from_be_bytes([x[0], x[1], x[2], x[3]]));
    let (w, h, cor) = (u(16)?, u(20)?, *b.get(25)?);
    let mut rgba = cor == 6;
    let mut i = 8;
    while let (Some(n), Some(tipo)) = (u(i), b.get(i + 4..i + 8)) {
        if tipo == b"IDAT" {
            break;
        }
        rgba |= tipo == b"tRNS" && cor >= 2;
        i += n as usize + 12;
    }
    Some(Png { w, h, rgba })
}

struct No {
    caminho: String,
    classe: Option<String>,
    /// Raiz de uma cena instanciada: os nós de dentro dela também valem como pai.
    dentro: HashSet<String>,
    bloco: usize,
}

/// Um .tscn/.tres já lido.
struct Doc {
    arq: PathBuf,
    nome: String,
    blocos: Vec<Bloco>,
    ext: HashMap<String, usize>,
    sub: HashMap<String, usize>,
}

impl Doc {
    fn novo(arq: PathBuf, nome: String, blocos: Vec<Bloco>) -> Doc {
        let ids = |tag: &str| {
            let it = blocos.iter().enumerate().filter(|(_, b)| b.nome == tag);
            it.filter_map(|(i, b)| Some((id_de(b)?, i))).collect()
        };
        Doc { ext: ids("ext_resource"), sub: ids("sub_resource"), arq, nome, blocos }
    }

    /// O bloco `[resource]` de um .tres.
    fn recurso(&self) -> Option<&Bloco> {
        self.blocos.iter().find(|b| b.nome == "resource")
    }

    fn classe(&self) -> &str {
        match self.blocos.first() {
            Some(b) if b.nome == "gd_scene" => "PackedScene",
            Some(b) => b.campo_texto("type").unwrap_or(""),
            None => "",
        }
    }

    /// Classe declarada do recurso referido.
    fn tipo_do_recurso(&self, v: &Val) -> Option<&str> {
        let i = match v {
            Val::Sub(id) => self.sub.get(id),
            Val::Ext(id) => self.ext.get(id),
            _ => None,
        }?;
        self.blocos[*i].campo_texto("type")
    }
}

fn id_de(b: &Bloco) -> Option<String> {
    match b.campo("id")? {
        Val::Texto(s) => Some(s.clone()),
        Val::Int(i) => Some(i.to_string()),
        _ => None,
    }
}

struct Fiscal {
    /// Pasta de onde `res://` conta.
    raiz: Option<PathBuf>,
    /// Pasta que mandaram olhar: os nomes no laudo contam dela.
    base: PathBuf,
    docs: HashMap<PathBuf, Option<Rc<Doc>>>,
    pngs: HashMap<PathBuf, Option<Png>>,
    l: Laudo,
}

/// Confere tudo o que há numa pasta: um projeto, parte dele, a pasta que guarda vários ou só os
/// arquivos exportados. `res://` conta do project.godot mais próximo acima de cada arquivo.
pub fn conferir(base: &Path) -> Laudo {
    let mut lista = vec![];
    listar(base, &mut lista);
    let mut projetos: BTreeMap<PathBuf, Vec<PathBuf>> = BTreeMap::new();
    for p in lista {
        let raiz = p.ancestors().skip(1).find(|a| a.join("project.godot").is_file()).unwrap_or(base).to_path_buf();
        projetos.entry(raiz).or_default().push(p);
    }
    let mut l = Laudo::default();
    for (raiz, mut lista) in projetos {
        let mut f = Fiscal { raiz: Some(raiz), base: base.to_path_buf(), docs: HashMap::new(), pngs: HashMap::new(), l };
        lista.sort();
        for p in &lista {
            let nome = relativo(base, p);
            match p.extension().and_then(|e| e.to_str()).unwrap_or("") {
                "tscn" | "tres" => {
                    f.l.arquivos += 1;
                    if let Some(d) = f.doc(p) {
                        f.documento(&d);
                    }
                }
                "fnt" => {
                    f.l.arquivos += 1;
                    f.fonte(p, &nome);
                }
                "godot" => {
                    f.l.arquivos += 1;
                    f.projeto(p, &nome);
                }
                _ => {}
            }
        }
        l = f.l;
    }
    l
}

/// Confere um texto solto: sem os arquivos que ele cita, só o que está escrito nele.
#[cfg(test)]
pub fn conferir_texto(nome: &str, texto: &str) -> Laudo {
    let mut f = Fiscal { raiz: None, base: PathBuf::new(), docs: HashMap::new(), pngs: HashMap::new(), l: Laudo { arquivos: 1, ..Default::default() } };
    if nome.ends_with(".godot") {
        f.projeto_texto(texto, nome);
        return f.l;
    }
    match ler(texto, false) {
        Ok(b) => f.documento(&Doc::novo(PathBuf::from(nome), nome.into(), b)),
        Err(e) => f.l.erros.push(format!("{nome}: {e}")),
    }
    f.l
}

fn listar(p: &Path, o: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(p).into_iter().flatten().flatten() {
        let q = e.path();
        if q.is_dir() {
            // Pasta oculta (.godot) e pasta com .gdignore a engine não lê.
            if !e.file_name().to_string_lossy().starts_with('.') && !q.join(".gdignore").exists() {
                listar(&q, o);
            }
        } else {
            o.push(q);
        }
    }
}

pub fn relativo(raiz: &Path, p: &Path) -> String {
    p.strip_prefix(raiz).unwrap_or(p).display().to_string().replace('\\', "/")
}

/// Tira `.` e `..` do caminho, como `simplify_path`. `None` se sair da raiz.
fn simplificar(p: &Path) -> Option<PathBuf> {
    let mut o = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                if !o.pop() {
                    return None;
                }
            }
            c => o.push(c),
        }
    }
    Some(o)
}

fn lado(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

/// A engine só decompõe polígono simples: três pontos ou mais, área e nenhuma aresta cruzada.
pub fn poligono_simples(v: &[f64]) -> Result<(), &'static str> {
    let p: Vec<(f64, f64)> = v.chunks(2).map(|c| (c[0], c[1])).collect();
    let n = p.len();
    if n < 3 {
        return Err("tem menos de 3 pontos");
    }
    let area: f64 = (0..n).map(|i| p[i].0 * p[(i + 1) % n].1 - p[(i + 1) % n].0 * p[i].1).sum();
    if area.abs() < 1e-6 {
        return Err("não tem área");
    }
    for i in 0..n {
        for j in i + 1..n {
            let (a, b, c, d) = (p[i], p[(i + 1) % n], p[j], p[(j + 1) % n]);
            let vizinhas = j == i + 1 || (i == 0 && j == n - 1);
            if !vizinhas && lado(a, b, c) * lado(a, b, d) < 0.0 && lado(c, d, a) * lado(c, d, b) < 0.0 {
                return Err("tem arestas que se cruzam");
            }
            if a == c {
                return Err("repete um ponto");
            }
        }
    }
    Ok(())
}

impl Fiscal {
    fn erro(&mut self, d: &Doc, linha: usize, m: impl std::fmt::Display) {
        self.l.erros.push(format!("{}:{linha}: {m}", d.nome));
    }

    fn doc(&mut self, p: &Path) -> Option<Rc<Doc>> {
        if let Some(d) = self.docs.get(p) {
            return d.clone();
        }
        let nome = relativo(&self.base, p);
        let lido = std::fs::read_to_string(p).map_err(|e| e.to_string()).and_then(|t| ler(&t, false));
        let d = match lido {
            Ok(b) => Some(Rc::new(Doc::novo(p.to_path_buf(), nome, b))),
            Err(e) => {
                self.l.erros.push(format!("{nome}: {e}"));
                None
            }
        };
        self.docs.insert(p.to_path_buf(), d.clone());
        d
    }

    fn png(&mut self, p: &Path) -> Option<Png> {
        *self.pngs.entry(p.to_path_buf()).or_insert_with(|| png(p))
    }

    /// Arquivo que um `path` de `ext_resource` aponta. Relativo vale: a engine resolve a partir
    /// da pasta do arquivo que o cita (`ResourceLoaderText::load`).
    fn resolver(&self, d: &Doc, path: &str) -> Option<PathBuf> {
        let raiz = self.raiz.as_ref()?;
        match path.strip_prefix("res://") {
            Some(r) => simplificar(Path::new(r)).map(|r| raiz.join(r)),
            None => {
                let base = d.arq.strip_prefix(raiz).ok()?.parent()?.join(path);
                simplificar(&base).map(|r| raiz.join(r))
            }
        }
    }

    fn arquivo_do_recurso(&self, d: &Doc, v: &Val) -> Option<PathBuf> {
        let Val::Ext(id) = v else { return None };
        self.resolver(d, d.blocos[*d.ext.get(id)?].campo_texto("path")?)
    }

    /// Tamanho da textura de um valor: PNG de fora ou `AtlasTexture`.
    fn tamanho(&mut self, d: &Doc, v: &Val) -> Option<(f64, f64)> {
        match v {
            Val::Ext(_) => {
                let p = self.arquivo_do_recurso(d, v)?;
                if p.extension().is_some_and(|e| e == "tres") {
                    let d2 = self.doc(&p)?;
                    let b = d2.recurso()?.clone();
                    return self.tamanho_do_atlas(&d2, &b);
                }
                self.png(&p).map(|p| (p.w as f64, p.h as f64))
            }
            Val::Sub(id) => {
                let b = d.blocos[*d.sub.get(id)?].clone();
                self.tamanho_do_atlas(d, &b)
            }
            _ => None,
        }
    }

    fn tamanho_do_atlas(&mut self, d: &Doc, b: &Bloco) -> Option<(f64, f64)> {
        match b.prop("region").and_then(|r| r.nums("Rect2")) {
            Some(r) if r[2] > 0.0 => Some((r[2], r[3])),
            _ => self.tamanho(d, b.prop("atlas")?),
        }
    }

    // ---------------------------------------------------------------- arquivo

    fn documento(&mut self, d: &Doc) {
        let Some(cab) = d.blocos.first() else {
            return self.erro(d, 1, "arquivo vazio");
        };
        let cena = match cab.nome.as_str() {
            "gd_scene" => true,
            "gd_resource" => false,
            n => return self.erro(d, cab.linha, format!("começa com [{n}]; a Godot espera [gd_scene] ou [gd_resource]")),
        };
        if cena != d.arq.extension().is_some_and(|e| e == "tscn") {
            self.erro(d, cab.linha, "cena é .tscn e recurso é .tres");
        }
        let formato = cab.campo("format").and_then(Val::numero).unwrap_or(4.0);
        if !(3.0..=4.0).contains(&formato) {
            self.erro(d, cab.linha, format!("format={formato}: a Godot 4.3 lê 3 e 4"));
        }
        if !cena {
            match cab.campo_texto("type") {
                Some(t) if classes::conhece(t) && !herda(t, "Resource") => self.erro(d, cab.linha, format!("{t} não é um recurso")),
                Some(t) if !classes::conhece(t) => self.l.sem_tabela.push(format!("{}: classe {t}", d.nome)),
                Some(_) => {}
                None => self.erro(d, cab.linha, "falta type no [gd_resource]"),
            }
        }
        self.ordem(d, cena);
        self.recursos_de_fora(d);
        self.referencias(d);
        for (i, b) in d.blocos.iter().enumerate().skip(1) {
            if matches!(b.nome.as_str(), "sub_resource" | "resource") {
                let classe = if b.nome == "resource" { d.classe() } else { b.campo_texto("type").unwrap_or("") }.to_string();
                self.propriedades(d, b, &classe);
                self.conteudo(d, i, &classe);
            }
        }
        if cena {
            self.nos(d);
        }
    }

    /// A engine lê em ordem fixa: recursos de fora, recursos de dentro, depois o conteúdo.
    fn ordem(&mut self, d: &Doc, cena: bool) {
        let fase = |n: &str| match n {
            "ext_resource" => Some(1),
            "sub_resource" => Some(2),
            "resource" if !cena => Some(3),
            "node" if cena => Some(3),
            "connection" | "editable" if cena => Some(4),
            _ => None,
        };
        let mut antes = 0;
        for b in &d.blocos[1..] {
            match fase(&b.nome) {
                None => self.erro(d, b.linha, format!("[{}] não existe neste tipo de arquivo", b.nome)),
                Some(f) if f < antes => self.erro(d, b.linha, format!("[{}] fora de ordem: a engine para de ler aqui", b.nome)),
                Some(f) => antes = f,
            }
        }
        let conta = |n: &str| d.blocos.iter().filter(|b| b.nome == n).count();
        if !cena && conta("resource") != 1 {
            self.erro(d, 1, "um .tres tem exatamente um [resource]");
        }
        if cena && conta("node") == 0 {
            self.erro(d, 1, "cena sem nenhum nó");
        }
        let passos = conta("ext_resource") + conta("sub_resource") + 1;
        match d.blocos[0].campo("load_steps") {
            Some(Val::Int(n)) if *n as usize != passos => self.erro(d, 1, format!("load_steps={n}, mas são {passos} (recursos + 1)")),
            _ => {}
        }
        let grande = d.blocos.iter().flat_map(|b| &b.props).any(|p| matches!(&p.1, Val::Bytes(b) if !b.is_empty()));
        if grande && d.blocos[0].campo("format").and_then(Val::numero).is_some_and(|f| f < 4.0) {
            self.erro(d, 1, "PackedByteArray em base64 pede format=4");
        }
    }

    fn recursos_de_fora(&mut self, d: &Doc) {
        let mut ids = HashSet::new();
        for b in d.blocos.iter().filter(|b| b.nome == "ext_resource" || b.nome == "sub_resource") {
            match id_de(b) {
                Some(id) if !ids.insert((b.nome.clone(), id.clone())) => self.erro(d, b.linha, format!("id {id:?} repetido")),
                Some(_) => {}
                None => self.erro(d, b.linha, format!("[{}] sem id", b.nome)),
            }
            let Some(tipo) = b.campo_texto("type") else {
                self.erro(d, b.linha, format!("[{}] sem type", b.nome));
                continue;
            };
            if b.nome == "sub_resource" {
                if classes::conhece(tipo) && !herda(tipo, "Resource") {
                    self.erro(d, b.linha, format!("{tipo} não é um recurso"));
                }
                continue;
            }
            let Some(path) = b.campo_texto("path") else {
                self.erro(d, b.linha, "[ext_resource] sem path");
                continue;
            };
            if self.raiz.is_none() {
                continue;
            }
            let Some(arq) = self.resolver(d, path) else {
                self.erro(d, b.linha, format!("{path} sai da pasta do projeto"));
                continue;
            };
            if !arq.is_file() {
                self.erro(d, b.linha, format!("{path} não existe"));
                continue;
            }
            let real = match arq.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase().as_str() {
                "png" | "webp" | "jpg" | "jpeg" | "bmp" | "tga" => {
                    if arq.extension().is_some_and(|e| e == "png") && self.png(&arq).is_none() {
                        self.erro(d, b.linha, format!("{path} não é um PNG válido"));
                    }
                    "CompressedTexture2D".to_string()
                }
                "fnt" | "ttf" | "otf" | "woff" | "woff2" => "FontFile".into(),
                "tscn" => "PackedScene".into(),
                "tres" => self.doc(&arq).map_or(String::new(), |d| d.classe().to_string()),
                "gd" => "Script".into(),
                _ => continue,
            };
            if !real.is_empty() && !herda(&real, tipo) && tipo != "GDScript" {
                self.erro(d, b.linha, format!("{path} é {real}, mas foi declarado como {tipo}"));
            }
        }
    }

    /// Toda referência aponta para algo já declarado acima dela.
    fn referencias(&mut self, d: &Doc) {
        let mut vistos: HashSet<&str> = HashSet::new();
        let mut usados: HashSet<(bool, String)> = HashSet::new();
        for b in &d.blocos {
            let valores = b.campos.iter().filter(|c| c.0 != "id").map(|(k, v)| (k, v, b.linha)).chain(b.props.iter().map(|(k, v, l)| (k, v, *l)));
            for (k, v, linha) in valores {
                let mut falhas = vec![];
                v.visitar(&mut |v| match v {
                    Val::Sub(id) => {
                        usados.insert((false, id.clone()));
                        if !vistos.contains(id.as_str()) {
                            falhas.push(format!("{k} usa SubResource({id:?}), que não foi declarado antes"));
                        }
                    }
                    Val::Ext(id) => {
                        usados.insert((true, id.clone()));
                        if !d.ext.contains_key(id) {
                            falhas.push(format!("{k} usa ExtResource({id:?}), que não foi declarado"));
                        }
                    }
                    _ => {}
                });
                for m in falhas {
                    self.erro(d, linha, m);
                }
            }
            if let (true, Some(id)) = (b.nome == "sub_resource", b.campo_texto("id")) {
                vistos.insert(id);
            }
        }
        for b in d.blocos.iter().filter(|b| b.nome == "ext_resource" || b.nome == "sub_resource") {
            if let Some(id) = id_de(b).filter(|id| !usados.contains(&(b.nome == "ext_resource", id.clone()))) {
                self.l.avisos.push(format!("{}:{}: recurso {id:?} declarado e nunca usado", d.nome, b.linha));
            }
        }
    }

    // ----------------------------------------------------------- propriedades

    fn propriedades(&mut self, d: &Doc, b: &Bloco, classe: &str) {
        if !classes::conhece(classe) {
            self.l.sem_tabela.push(format!("{}: classe {classe}", d.nome));
            return;
        }
        let mut vistas = HashSet::new();
        for (nome, v, linha) in &b.props {
            if !vistas.insert(nome) {
                self.erro(d, *linha, format!("{nome} aparece duas vezes"));
            }
            // Variável exportada de um script também é propriedade; só o script sabe quais são.
            let com_script = b.prop("script").is_some();
            match propriedade(classe, nome) {
                Achado::Tipo(t) => {
                    if let Err(m) = self.combina(d, v, t) {
                        self.erro(d, *linha, format!("{classe}.{nome}: {m}"));
                    }
                }
                Achado::NaoExiste if com_script => self.l.sem_tabela.push(format!("{}: {classe}.{nome} (do script)", d.nome)),
                Achado::NaoExiste => self.erro(d, *linha, format!("{classe} não tem a propriedade {nome}")),
                Achado::SemTabela => self.l.sem_tabela.push(format!("{}: {classe}.{nome}", d.nome)),
            }
        }
    }

    fn combina(&self, d: &Doc, v: &Val, tipo: &str) -> Result<(), String> {
        let ok = match (tipo, v) {
            ("Variant", _) => true,
            ("int", Val::Int(_)) | ("float", Val::Int(_) | Val::Real(_)) | ("bool", Val::Bool(_)) => true,
            ("String" | "StringName", Val::Texto(_) | Val::Nome(_)) | ("NodePath", Val::Caminho(_)) => true,
            ("Array", Val::Lista(_)) | ("Dictionary", Val::Dic(_)) => true,
            (t, Val::Lista(_)) if t.ends_with("[]") => true,
            // Nó como valor de propriedade é gravado como caminho.
            (t, Val::Caminho(_)) if herda(t, "Node") => true,
            (t, Val::Nulo) => herda(t, "Resource") || !classes::conhece(t),
            (t, Val::Sub(_) | Val::Ext(_)) => {
                let real = d.tipo_do_recurso(v).unwrap_or("");
                // Declarado com o tipo da pasta (Texture2D) ou classe fora da tabela: não há como negar.
                if real.is_empty() || !classes::conhece(real) || !classes::conhece(t) || herda(real, t) {
                    true
                } else {
                    return Err(format!("espera {t}, recebeu {real}"));
                }
            }
            (t, v) => t == v.tipo(),
        };
        if ok {
            Ok(())
        } else {
            Err(format!("espera {tipo}, recebeu {}", v.tipo()))
        }
    }

    /// Conteúdo de um recurso: regiões dentro da textura, animações completas, tiles válidos.
    fn conteudo(&mut self, d: &Doc, i: usize, classe: &str) {
        let b = &d.blocos[i];
        let linha = |n: &str| b.props.iter().find(|p| p.0 == n).map_or(b.linha, |p| p.2);
        match classe {
            "AtlasTexture" => {
                let Some(atlas) = b.prop("atlas") else { return self.erro(d, b.linha, "AtlasTexture sem atlas") };
                self.dentro(d, linha("region"), "region", b.prop("region"), atlas);
            }
            "StyleBoxTexture" => {
                let Some(t) = b.prop("texture") else { return self.erro(d, b.linha, "StyleBoxTexture sem texture") };
                self.dentro(d, linha("region_rect"), "region_rect", b.prop("region_rect"), t);
                let area = b.prop("region_rect").and_then(|r| r.nums("Rect2")).map(|r| (r[2], r[3])).or_else(|| self.tamanho(d, t));
                self.margens(d, b, area, "texture_margin_");
            }
            "SpriteFrames" => self.animacoes(d, b),
            "Animation" => self.trilhas(d, b),
            "TileSet" => self.tileset(d, b),
            "TileSetAtlasSource" => self.atlas_de_tiles(d, b),
            "Theme" => self.tema(d, b),
            "CircleShape2D" | "CapsuleShape2D" | "RectangleShape2D" => {
                let positivo = |p: &str| b.prop(p).map_or(true, |v| v.numero().is_some_and(|n| n > 0.0) || v.nums("Vector2").is_some_and(|v| v[0] > 0.0 && v[1] > 0.0));
                if !["radius", "height", "size"].iter().all(|p| positivo(p)) {
                    self.erro(d, b.linha, format!("{classe} com tamanho zero ou negativo"));
                }
            }
            _ => {}
        }
    }

    fn dentro(&mut self, d: &Doc, linha: usize, prop: &str, reg: Option<&Val>, textura: &Val) {
        let Some(r) = reg.and_then(|r| r.nums("Rect2")) else { return };
        if r.iter().any(|v| v.fract() != 0.0) {
            self.l.avisos.push(format!("{}:{linha}: {prop} fora da grade de pixels", d.nome));
        }
        if let Some((w, h)) = self.tamanho(d, textura) {
            if r[0] < 0.0 || r[1] < 0.0 || r[2] <= 0.0 || r[3] <= 0.0 || r[0] + r[2] > w || r[1] + r[3] > h {
                self.erro(d, linha, format!("{prop} {r:?} sai da textura de {w}x{h}"));
            }
        }
    }

    fn margens(&mut self, d: &Doc, b: &Bloco, area: Option<(f64, f64)>, prefixo: &str) {
        let Some((w, h)) = area else { return };
        let m = |l: &str| b.prop(&format!("{prefixo}{l}")).and_then(Val::numero).unwrap_or(0.0);
        if m("left") + m("right") > w || m("top") + m("bottom") > h {
            self.erro(d, b.linha, format!("as margens {prefixo}* somam mais que a peça de {w}x{h}"));
        }
    }

    fn animacoes(&mut self, d: &Doc, b: &Bloco) {
        let Some(Val::Lista(anims)) = b.prop("animations") else { return self.erro(d, b.linha, "SpriteFrames sem animations") };
        let mut nomes = HashSet::new();
        for a in anims {
            let nome = a.campo("name").and_then(Val::texto).unwrap_or("");
            if nome.is_empty() || !nomes.insert(nome.to_string()) {
                self.erro(d, b.linha, format!("animação sem nome ou repetida: {nome:?}"));
            }
            // Verdadeiro/falso até a 4.6; a 4.7 grava o modo como número. Todas leem os dois.
            if !matches!(a.campo("loop"), Some(Val::Bool(_) | Val::Int(_))) {
                self.erro(d, b.linha, format!("animação {nome}: falta loop"));
            }
            if !a.campo("speed").and_then(Val::numero).is_some_and(|v| v > 0.0) {
                self.erro(d, b.linha, format!("animação {nome}: speed ausente ou zero"));
            }
            let Some(Val::Lista(quadros)) = a.campo("frames") else {
                self.erro(d, b.linha, format!("animação {nome}: falta frames"));
                continue;
            };
            if quadros.is_empty() {
                self.erro(d, b.linha, format!("animação {nome} sem quadros"));
            }
            for (k, q) in quadros.iter().enumerate() {
                let tipo = q.campo("texture").and_then(|t| d.tipo_do_recurso(t));
                if !tipo.is_some_and(|t| herda(t, "Texture2D")) {
                    self.erro(d, b.linha, format!("animação {nome}, quadro {k}: texture não é uma textura"));
                }
                if !q.campo("duration").and_then(Val::numero).is_some_and(|v| v > 0.0) {
                    self.erro(d, b.linha, format!("animação {nome}, quadro {k}: duration ausente ou zero"));
                }
            }
        }
    }

    /// Trilhas de uma `Animation`: a engine cria cada uma quando lê o `type`, na ordem dos números.
    fn trilhas(&mut self, d: &Doc, b: &Bloco) {
        let total = b.prop("length").and_then(Val::numero).unwrap_or(1.0);
        if total <= 0.0 {
            self.erro(d, b.linha, "Animation com length zero ou negativo");
        }
        let mut criadas = 0;
        for (nome, v, linha) in &b.props {
            let p: Vec<&str> = nome.split('/').collect();
            let ["tracks", k, que] = p[..] else { continue };
            let k: usize = k.parse().unwrap_or(usize::MAX);
            if que == "type" && k == criadas {
                criadas += 1;
            } else if k >= criadas {
                self.erro(d, *linha, format!("{nome}: a trilha {k} ainda não existe; type vem primeiro e os números não pulam"));
            }
            if que != "keys" || b.prop(&format!("tracks/{k}/type")).and_then(Val::texto) != Some("value") {
                continue;
            }
            let (t, tr) = (v.campo("times").and_then(|t| t.nums("PackedFloat32Array")), v.campo("transitions").and_then(|t| t.nums("PackedFloat32Array")));
            let (Some(t), Some(tr), Some(Val::Lista(val))) = (t, tr, v.campo("values")) else {
                self.erro(d, *linha, format!("{nome}: faltam times, transitions ou values"));
                continue;
            };
            if t.len() != tr.len() || t.len() != val.len() {
                self.erro(d, *linha, format!("{nome}: {} tempos, {} transições e {} valores", t.len(), tr.len(), val.len()));
            }
            if t.windows(2).any(|w| w[0] >= w[1]) || t.iter().any(|t| *t < 0.0) {
                self.erro(d, *linha, format!("{nome}: tempos fora de ordem"));
            } else if t.last().is_some_and(|t| *t > total + 1e-4) {
                self.l.avisos.push(format!("{}:{linha}: {nome}: há chave depois da duração de {total} s, nunca toca", d.nome));
            }
        }
    }

    /// Cada trilha de um `AnimationPlayer` mexe numa propriedade que existe, num nó que existe.
    fn tocador(&mut self, d: &Doc, nos: &[No]) {
        for n in nos.iter().filter(|n| n.classe.as_deref() == Some("AnimationPlayer")) {
            let b = &d.blocos[n.bloco];
            let linha = |p: &str| b.props.iter().find(|q| q.0 == p).map_or(b.linha, |q| q.2);
            let Some(Val::Dic(bibs)) = b.prop("libraries") else { continue };
            let raiz = Self::seguir(&n.caminho, b.prop("root_node").and_then(Val::texto).unwrap_or(".."));
            let mut nomes = HashSet::new();
            for (pre, bib) in bibs {
                let Val::Sub(id) = bib else { continue };
                let Some(bib) = d.sub.get(id).map(|i| &d.blocos[*i]) else { continue };
                let Some(Val::Dic(l)) = bib.prop("_data") else { continue };
                for (nome, a) in l {
                    let (nome, pre) = (nome.texto().unwrap_or(""), pre.texto().unwrap_or(""));
                    nomes.insert(if pre.is_empty() { nome.to_string() } else { format!("{pre}/{nome}") });
                    if let (Val::Sub(id), Some(raiz)) = (a, &raiz) {
                        if let Some(i) = d.sub.get(id) {
                            self.alvos(d, nos, &d.blocos[*i], raiz, nome);
                        }
                    }
                }
            }
            if let Some(a) = b.prop("autoplay").and_then(Val::texto).filter(|a| !a.is_empty() && !nomes.contains(*a)) {
                self.erro(d, linha("autoplay"), format!("{}: autoplay = {a:?}, que não está nas animações", n.caminho));
            }
        }
    }

    fn alvos(&mut self, d: &Doc, nos: &[No], a: &Bloco, raiz: &str, nome: &str) {
        // Animação que cada AnimatedSprite2D toca aqui: diz quantos quadros ele tem.
        let mut tocando: HashMap<String, usize> = HashMap::new();
        for k in 0.. {
            let campo = |c: &str| a.prop(&format!("tracks/{k}/{c}"));
            let (Some(Val::Caminho(alvo)), Some(tipo)) = (campo("path"), campo("type").and_then(Val::texto)) else { break };
            let linha = a.props.iter().find(|p| p.0 == format!("tracks/{k}/path")).map_or(a.linha, |p| p.2);
            let (no, prop) = alvo.split_once(':').unwrap_or((alvo, ""));
            let Some(c) = Self::seguir(raiz, no) else { continue };
            let Some(n) = Self::acha(nos, &c) else {
                if !nos.iter().any(|m| c.strip_prefix(&prefixo(&m.caminho)).is_some_and(|r| m.dentro.contains(r))) {
                    self.erro(d, linha, format!("animação {nome}: a trilha {k} aponta para o nó {no:?}, que não existe"));
                }
                continue;
            };
            let (Some(classe), "value", Some(Val::Lista(v))) = (n.classe.clone(), tipo, campo("keys").and_then(|c| c.campo("values"))) else { continue };
            let bl = &d.blocos[n.bloco];
            if bl.prop("script").is_some() || bl.campo("instance").is_some() {
                continue;
            }
            // `position:y` mexe numa parte do valor: aí só se confere a propriedade.
            let (base, parte) = prop.split_once(':').map_or((prop, false), |x| (x.0, true));
            match propriedade(&classe, base) {
                Achado::Tipo(t) if !parte => {
                    if let Some(m) = v.iter().find_map(|v| self.combina(d, v, t).err()) {
                        self.erro(d, linha, format!("animação {nome}: {alvo}: {m}"));
                    }
                }
                Achado::NaoExiste => self.erro(d, linha, format!("animação {nome}: {classe} não tem a propriedade {base}")),
                _ => {}
            }
            if classe != "AnimatedSprite2D" {
                continue;
            }
            let Some(anims) = bl.prop("sprite_frames").and_then(|s| self.nomes_das_animacoes(d, s)) else { continue };
            if base == "animation" {
                for q in v.iter().filter_map(Val::texto) {
                    match anims.iter().find(|x| x.0 == q) {
                        Some(x) => drop(tocando.insert(c.clone(), x.1)),
                        None => self.erro(d, linha, format!("animação {nome}: {no} não tem {q:?} no SpriteFrames")),
                    }
                }
            } else if let (true, Some(n)) = (base == "frame", tocando.get(&c)) {
                if let Some(q) = v.iter().filter_map(Val::numero).find(|q| *q >= *n as f64) {
                    self.erro(d, linha, format!("animação {nome}: {no} não tem o quadro {q}, só {n}"));
                }
            }
        }
    }

    /// Nó a que um caminho relativo leva. `None` se sair da cena.
    fn seguir(de: &str, caminho: &str) -> Option<String> {
        let mut pilha: Vec<&str> = de.split('/').filter(|s| !s.is_empty() && *s != ".").collect();
        for s in caminho.split('/').filter(|s| !s.is_empty() && *s != ".") {
            if s == ".." {
                pilha.pop()?;
            } else {
                pilha.push(s);
            }
        }
        Some(if pilha.is_empty() { ".".into() } else { pilha.join("/") })
    }

    // ------------------------------------------------------------------ tiles

    fn atlas_de_tiles(&mut self, d: &Doc, b: &Bloco) {
        let par = |n: &str, padrao: f64| b.prop(n).and_then(|v| v.nums("Vector2i")).map_or((padrao, padrao), |v| (v[0], v[1]));
        let (tam, sep, mar) = (par("texture_region_size", 16.0), par("separation", 0.0), par("margins", 0.0));
        let primeiro = b.props.iter().position(|p| coord(p.0.split('/').next().unwrap_or("")).is_some());
        for n in ["texture", "margins", "separation", "texture_region_size"] {
            if let (Some(t), Some(i)) = (primeiro, b.props.iter().position(|p| p.0 == n)) {
                if i > t {
                    self.erro(d, b.props[i].2, format!("{n} vem depois dos tiles: a engine já os terá recusado"));
                }
            }
        }
        let Some(tex) = b.prop("texture") else { return self.erro(d, b.linha, "TileSetAtlasSource sem texture") };
        let grade = self.tamanho(d, tex).map(|(w, h)| {
            let n = |t: f64, m: f64, r: f64, s: f64| if t - m >= r { ((t - m - r) / (r + s)).floor() + 1.0 } else { 0.0 };
            (n(w, mar.0, tam.0, sep.0) as i32, n(h, mar.1, tam.1, sep.1) as i32)
        });
        // Repete `has_room_for_tile`: cada tile e cada quadro ocupam casas livres dentro do atlas.
        let mut ocupado: HashMap<(i32, i32), (i32, i32)> = HashMap::new();
        for (c, (linha, t)) in &tiles_do_atlas(b) {
            for k in 0..t.quadros.max(1) {
                let (cx, cy) = if t.colunas > 0 { (k % t.colunas, k / t.colunas) } else { (k, 0) };
                for (x, y) in (0..t.tam.0).flat_map(|x| (0..t.tam.1).map(move |y| (x, y))) {
                    let q = (c.0 + cx * (t.tam.0 + t.sep.0) + x, c.1 + cy * (t.tam.1 + t.sep.1) + y);
                    if grade.is_some_and(|g| q.0 >= g.0 || q.1 >= g.1) || q.0 < 0 || q.1 < 0 {
                        self.erro(d, *linha, format!("tile {}:{} (quadro {k}) fora do atlas", c.0, c.1));
                    } else if let Some(o) = ocupado.insert(q, *c).filter(|o| o != c) {
                        self.erro(d, *linha, format!("tile {}:{} (quadro {k}) ocupa a casa do tile {}:{}", c.0, c.1, o.0, o.1));
                    }
                }
            }
        }
        for (nome, v, linha) in &b.props {
            if nome.ends_with("/points") {
                if let Some(p) = v.nums("PackedVector2Array").filter(|p| !p.is_empty()) {
                    if let Err(m) = poligono_simples(p) {
                        self.erro(d, *linha, format!("{nome}: polígono {m}"));
                    }
                }
            }
        }
    }

    fn tileset(&mut self, d: &Doc, b: &Bloco) {
        let Some(primeira) = b.props.iter().position(|p| p.0.starts_with("sources/")) else {
            return self.erro(d, b.linha, "TileSet sem sources");
        };
        // `notify_tile_data_properties_should_change` corta as camadas que ainda não existem.
        for (nome, _, linha) in &b.props[primeira..] {
            if ["physics_layer_", "terrain_set_", "custom_data_layer_", "navigation_layer_", "occlusion_layer_"].iter().any(|p| nome.starts_with(p)) {
                self.erro(d, *linha, format!("{nome} vem depois de sources: os tiles perdem esses dados"));
            }
        }
        let conta = |pre: &str| b.props.iter().filter_map(|p| indice(p.0.split('/').next()?, pre)).map(|n| n + 1).max().unwrap_or(0);
        let camadas = [("physics_layer_", conta("physics_layer_")), ("custom_data_", conta("custom_data_layer_")), ("occlusion_layer_", conta("occlusion_layer_"))];
        let terrenos = |s: usize| {
            let pre = format!("terrain_set_{s}/");
            b.props.iter().filter_map(|p| indice(p.0.strip_prefix(&pre)?.split('/').next()?, "terrain_")).map(|n| n + 1).max().unwrap_or(0)
        };
        let tile_size = b.prop("tile_size").and_then(|v| v.nums("Vector2i")).map_or((16.0, 16.0), |v| (v[0], v[1]));
        for (nome, v, linha) in b.props.iter().filter(|p| p.0.starts_with("sources/")) {
            let Val::Sub(id) = v else { continue };
            let Some(f) = d.sub.get(id).map(|i| &d.blocos[*i]) else { continue };
            if f.campo_texto("type") != Some("TileSetAtlasSource") {
                continue;
            }
            if f.prop("texture_region_size").and_then(|v| v.nums("Vector2i")).map_or((16.0, 16.0), |v| (v[0], v[1])) != tile_size {
                self.l.avisos.push(format!("{}:{linha}: {nome} usa outro tamanho de tile que o do TileSet", d.nome));
            }
            for (p, v, l) in &f.props {
                let partes: Vec<&str> = p.split('/').collect();
                let (Some(alvo), Some(v)) = (partes.get(2), v.numero().or(Some(-2.0))) else { continue };
                for (pre, n) in &camadas {
                    if indice(alvo, pre).is_some_and(|i| i >= *n) {
                        self.erro(d, *l, format!("{p}: o TileSet não declara essa camada"));
                    }
                }
                let conj = f.prop(&format!("{}/{}/terrain_set", partes[0], partes[1])).and_then(Val::numero);
                if (*alvo == "terrain" || *alvo == "terrains_peering_bit") && v >= 0.0 && !conj.is_some_and(|s| v < terrenos(s as usize) as f64) {
                    self.erro(d, *l, format!("{p}: esse terreno não existe no TileSet"));
                }
            }
        }
    }

    /// Cada célula pintada aponta para um tile que existe.
    fn celulas(&mut self, d: &Doc, b: &Bloco) {
        let linha = |n: &str| b.props.iter().find(|p| p.0 == n).map_or(b.linha, |p| p.2);
        let l = linha("tile_map_data");
        let Some(Val::Bytes(dados)) = b.prop("tile_map_data") else { return };
        if dados.is_empty() {
            return;
        }
        let cel = match decodificar(dados) {
            Ok(c) => c,
            Err(m) => return self.erro(d, l, m),
        };
        let Some(ts) = b.prop("tile_set") else { return self.erro(d, b.linha, "TileMapLayer pintado sem tile_set") };
        let externo;
        let (dono, bloco) = match ts {
            Val::Sub(id) => match d.sub.get(id) {
                Some(i) => (d, &d.blocos[*i]),
                None => return,
            },
            _ => {
                let Some(p) = self.arquivo_do_recurso(d, ts) else { return };
                let Some(x) = self.doc(&p) else { return };
                externo = x;
                match externo.recurso() {
                    Some(r) => (&*externo, r),
                    None => return,
                }
            }
        };
        let mut fontes: HashMap<u16, Option<HashMap<(i32, i32), HashSet<u16>>>> = HashMap::new();
        for (nome, v, _) in &bloco.props {
            let (Some(n), Val::Sub(id)) = (nome.strip_prefix("sources/").and_then(|n| n.parse().ok()), v) else { continue };
            let Some(f) = dono.sub.get(id).map(|i| &dono.blocos[*i]) else { continue };
            let atlas = f.campo_texto("type") == Some("TileSetAtlasSource");
            fontes.insert(n, atlas.then(|| tiles_do_atlas(f).into_iter().map(|(c, (_, t))| (c, t.alternativas)).collect()));
        }
        let mut ruins: HashMap<String, usize> = HashMap::new();
        for c in &cel {
            let alt = c.alternativa & 0x0fff;
            let falta = match fontes.get(&c.fonte) {
                None => format!("fonte {}", c.fonte),
                Some(Some(t)) if !t.get(&(c.ax as i32, c.ay as i32)).is_some_and(|a| a.contains(&alt)) => format!("tile {}:{}/{alt} da fonte {}", c.ax, c.ay, c.fonte),
                _ => continue,
            };
            *ruins.entry(falta).or_default() += 1;
        }
        let mut ruins: Vec<_> = ruins.into_iter().collect();
        ruins.sort();
        for (q, n) in ruins {
            self.erro(d, l, format!("{n} células usam {q}, que não existe no TileSet"));
        }
        let lugares: HashSet<(i16, i16)> = cel.iter().map(|c| (c.x, c.y)).collect();
        if lugares.len() != cel.len() {
            self.erro(d, l, "a mesma célula foi pintada duas vezes");
        }
    }

    // ------------------------------------------------------------------- tema

    fn tema(&mut self, d: &Doc, b: &Bloco) {
        let base: HashMap<&str, &str> = b.props.iter().filter_map(|(n, v, _)| Some((n.strip_suffix("/base_type")?, v.texto()?))).collect();
        for (nome, _, linha) in &b.props {
            let p: Vec<&str> = nome.split('/').collect();
            if p.len() < 2 {
                continue;
            }
            // Variação → base → classe nativa.
            let (mut c, mut voltas) = (p[0], 0);
            while let Some(&q) = base.get(c) {
                c = q;
                voltas += 1;
                if voltas > 20 {
                    return self.erro(d, *linha, format!("base_type de {} dá voltas", p[0]));
                }
            }
            if !classes::conhece(c) {
                self.l.sem_tabela.push(format!("{}: tipo de tema {c}", d.nome));
                continue;
            }
            if p.len() == 3 {
                if let Some((tipo, _)) = secao_de_tema(p[1]) {
                    if !tem_item_de_tema(c, tipo, p[2]) {
                        self.l.avisos.push(format!("{}:{linha}: {nome}: {c} não usa esse item de tema, não tem efeito", d.nome));
                    }
                }
            }
        }
        if let (Some(f), Some(t)) = (b.prop("default_font"), b.prop("default_font_size").and_then(Val::numero)) {
            self.tamanho_da_fonte(d, b.linha, f, t);
        }
        for (nome, v, linha) in &b.props {
            if let Some((c, item)) = nome.split_once("/font_sizes/") {
                let par = b.prop(&format!("{c}/fonts/{}", item.trim_end_matches("_size"))).or(b.prop("default_font"));
                if let (Some(f), Some(t)) = (par, v.numero()) {
                    self.tamanho_da_fonte(d, *linha, f, t);
                }
            }
        }
    }

    /// Fonte de pixel só fica nítida no tamanho em que foi desenhada, ou num múltiplo inteiro.
    fn tamanho_da_fonte(&mut self, d: &Doc, linha: usize, fonte: &Val, tam: f64) {
        let Some(p) = self.arquivo_do_recurso(d, fonte).filter(|p| p.extension().is_some_and(|e| e == "fnt")) else { return };
        let Some(real) = std::fs::read_to_string(&p).ok().and_then(|t| tamanho_do_fnt(&t)) else { return };
        if tam <= 0.0 || tam % real != 0.0 {
            self.erro(d, linha, format!("tamanho {tam} numa fonte desenhada em {real}: use {real} ou um múltiplo"));
        }
    }

    // ------------------------------------------------------------------- cena

    fn nos(&mut self, d: &Doc) {
        let mut nos: Vec<No> = vec![];
        for (i, b) in d.blocos.iter().enumerate().filter(|(_, b)| b.nome == "node") {
            let Some(nome) = b.campo_texto("name") else {
                self.erro(d, b.linha, "[node] sem name");
                continue;
            };
            if nome.is_empty() || nome.contains(['.', ':', '@', '/', '"', '%']) {
                self.erro(d, b.linha, format!("nome de nó inválido: {nome:?}"));
            }
            let caminho = match (b.campo_texto("parent"), nos.is_empty()) {
                (None, true) => ".".to_string(),
                (Some(_), true) => {
                    self.erro(d, b.linha, "o primeiro nó é a raiz e não pode ter parent");
                    ".".to_string()
                }
                (None, false) => {
                    self.erro(d, b.linha, format!("{nome}: falta parent (só a raiz não tem)"));
                    continue;
                }
                (Some(p), false) => {
                    let dentro = nos.iter().any(|n| p == n.caminho || p.strip_prefix(&prefixo(&n.caminho)).is_some_and(|r| n.dentro.contains(r)));
                    if !dentro {
                        self.erro(d, b.linha, format!("{nome}: parent {p:?} não existe acima deste nó"));
                    }
                    if p == "." { nome.to_string() } else { format!("{p}/{nome}") }
                }
            };
            if nos.iter().any(|n| n.caminho == caminho) {
                self.erro(d, b.linha, format!("dois nós com o caminho {caminho}"));
            }
            let (mut classe, mut dentro) = (b.campo_texto("type").map(str::to_string), HashSet::new());
            if let Some(inst) = b.campo("instance") {
                if d.tipo_do_recurso(inst).is_some_and(|t| t != "PackedScene") {
                    self.erro(d, b.linha, format!("{nome}: instance não é uma cena"));
                }
                if let Some(o) = self.arquivo_do_recurso(d, inst).filter(|p| p.is_file()).and_then(|p| self.doc(&p)) {
                    classe = self.classe_da_raiz(&o, 0);
                    for b in o.blocos.iter().filter(|b| b.nome == "node").skip(1) {
                        let (p, n) = (b.campo_texto("parent").unwrap_or("."), b.campo_texto("name").unwrap_or(""));
                        dentro.insert(if p == "." { n.to_string() } else { format!("{p}/{n}") });
                    }
                }
            } else if let Some(c) = &classe {
                if classes::conhece(c) && !herda(c, "Node") {
                    self.erro(d, b.linha, format!("{nome}: {c} não é um nó"));
                }
            }
            if let Some(c) = &classe {
                self.propriedades(d, b, c);
                self.conteudo_do_no(d, b, c, nome);
            }
            nos.push(No { caminho, classe, dentro, bloco: i });
        }
        self.nitidez(d, &nos);
        self.sinais(d, &nos);
        self.caminhos(d, &nos);
        self.tocador(d, &nos);
    }

    fn classe_da_raiz(&mut self, o: &Doc, nivel: usize) -> Option<String> {
        let r = o.blocos.iter().find(|b| b.nome == "node")?;
        if let Some(t) = r.campo_texto("type") {
            return Some(t.to_string());
        }
        let p = self.arquivo_do_recurso(o, r.campo("instance")?).filter(|_| nivel < 8)?;
        let o = self.doc(&p)?;
        self.classe_da_raiz(&o, nivel + 1)
    }

    fn conteudo_do_no(&mut self, d: &Doc, b: &Bloco, classe: &str, nome: &str) {
        let linha = |n: &str| b.props.iter().find(|p| p.0 == n).map_or(b.linha, |p| p.2);
        match classe {
            "AnimatedSprite2D" => {
                let Some(sf) = b.prop("sprite_frames") else {
                    if b.campo("instance").is_none() {
                        self.erro(d, b.linha, format!("{nome}: AnimatedSprite2D sem sprite_frames"));
                    }
                    return;
                };
                let Some(anims) = self.nomes_das_animacoes(d, sf) else { return };
                for p in ["animation", "autoplay"] {
                    if let Some(a) = b.prop(p).and_then(Val::texto).filter(|a| !a.is_empty() && !anims.iter().any(|x| x.0 == *a)) {
                        self.erro(d, linha(p), format!("{nome}: {p} = {a:?}, que não está no SpriteFrames"));
                    }
                }
                if b.prop("animation").is_none() && !anims.iter().any(|x| x.0 == "default") {
                    self.erro(d, b.linha, format!("{nome}: sem animation, a engine procura \"default\", que não existe"));
                }
                let atual = b.prop("animation").and_then(Val::texto).unwrap_or("default");
                if let (Some(f), Some(a)) = (b.prop("frame").and_then(Val::numero), anims.iter().find(|a| a.0 == atual)) {
                    if f as usize >= a.1 {
                        self.erro(d, linha("frame"), format!("{nome}: quadro {f} de {} em {atual}", a.1));
                    }
                }
            }
            "Sprite2D" => {
                let Some(t) = b.prop("texture") else { return };
                self.dentro(d, linha("region_rect"), "region_rect", b.prop("region_rect"), t);
                let n = |p: &str| b.prop(p).and_then(Val::numero).unwrap_or(1.0);
                let (hf, vf) = (n("hframes"), n("vframes"));
                if b.prop("frame").and_then(Val::numero).is_some_and(|f| f >= hf * vf) {
                    self.erro(d, linha("frame"), format!("{nome}: frame fora de {hf}x{vf}"));
                }
                if let Some((w, h)) = self.tamanho(d, t).filter(|_| b.prop("region_rect").is_none()) {
                    if w % hf != 0.0 || h % vf != 0.0 {
                        self.erro(d, b.linha, format!("{nome}: textura de {w}x{h} não divide em {hf}x{vf} quadros"));
                    }
                }
            }
            "NinePatchRect" => {
                let Some(t) = b.prop("texture") else { return };
                self.dentro(d, linha("region_rect"), "region_rect", b.prop("region_rect"), t);
                let area = b.prop("region_rect").and_then(|r| r.nums("Rect2")).filter(|r| r[2] > 0.0).map(|r| (r[2], r[3])).or_else(|| self.tamanho(d, t));
                self.margens(d, b, area, "patch_margin_");
            }
            "TileMapLayer" => self.celulas(d, b),
            "CollisionPolygon2D" => {
                if let Some(p) = b.prop("polygon").and_then(|p| p.nums("PackedVector2Array")) {
                    if let Err(m) = poligono_simples(p) {
                        self.erro(d, linha("polygon"), format!("{nome}: polígono {m}"));
                    }
                }
            }
            "CollisionShape2D" if b.prop("shape").is_none() && b.campo("instance").is_none() => {
                self.erro(d, b.linha, format!("{nome}: CollisionShape2D sem shape não colide"));
            }
            _ => {}
        }
        if herda(classe, "Control") {
            for (n, v, l) in &b.props {
                if let Some(item) = n.strip_prefix("theme_override_font_sizes/") {
                    let fonte = b.prop(&format!("theme_override_fonts/{}", item.trim_end_matches("_size")));
                    if let (Some(f), Some(t)) = (fonte, v.numero()) {
                        self.tamanho_da_fonte(d, *l, f, t);
                    }
                }
            }
        }
        // Forma de colisão não desenha nada: pode ficar em meio pixel.
        if herda(classe, "Node2D") && !["CollisionShape2D", "CollisionPolygon2D"].contains(&classe) {
            // Menos de um décimo de pixel não desloca o desenho: serve para ordenar peças pela altura.
            let inteiro = |p: &str| b.prop(p).and_then(|v| v.nums("Vector2")).map_or(true, |v| v.iter().all(|x| (x - x.round()).abs() < if p == "position" { 0.1 } else { 1e-9 }));
            for p in ["position", "scale", "offset"] {
                if !inteiro(p) {
                    self.l.avisos.push(format!("{}:{}: {nome}.{p} não é inteiro: os pixels saem da grade", d.nome, linha(p)));
                }
            }
        }
    }

    /// Nome e número de quadros de cada animação de um `SpriteFrames`.
    fn nomes_das_animacoes(&mut self, d: &Doc, v: &Val) -> Option<Vec<(String, usize)>> {
        let ler = |b: &Bloco| -> Option<Vec<(String, usize)>> {
            let Some(Val::Lista(a)) = b.prop("animations") else { return None };
            let q = |a: &Val| if let Some(Val::Lista(f)) = a.campo("frames") { f.len() } else { 0 };
            Some(a.iter().filter_map(|a| Some((a.campo("name")?.texto()?.to_string(), q(a)))).collect())
        };
        match v {
            Val::Sub(id) => ler(&d.blocos[*d.sub.get(id)?]),
            _ => {
                let p = self.arquivo_do_recurso(d, v)?;
                let o = self.doc(&p)?;
                ler(o.recurso()?)
            }
        }
    }

    /// Pixel art borra se o filtro da textura não for o mais próximo: o nó, um pai dele ou o
    /// projeto precisa pedir isso.
    fn nitidez(&mut self, d: &Doc, nos: &[No]) {
        const COM_TEXTURA: &[&str] = &["AnimatedSprite2D", "Sprite2D", "TileMapLayer", "TileMap", "TextureRect", "NinePatchRect", "TextureButton", "TextureProgressBar", "Button", "Panel", "PanelContainer", "Label"];
        let filtro = |c: &str| nos.iter().find(|n| n.caminho == c).and_then(|n| d.blocos[n.bloco].prop("texture_filter")?.numero()).unwrap_or(0.0);
        for n in nos.iter().filter(|n| n.classe.as_deref().is_some_and(|c| COM_TEXTURA.contains(&c)) && d.blocos[n.bloco].campo("instance").is_none()) {
            let mut c = n.caminho.clone();
            let f = loop {
                let f = filtro(&c);
                if f != 0.0 || c == "." {
                    break f;
                }
                c = c.rsplit_once('/').map_or(".".to_string(), |x| x.0.to_string());
            };
            if f != 1.0 {
                self.l.avisos.push(format!("{}:{}: {} sem texture_filter = 1 (nele ou num pai): borra fora de um projeto já ajustado", d.nome, d.blocos[n.bloco].linha, n.caminho));
                return;
            }
        }
    }

    fn acha<'a>(nos: &'a [No], c: &str) -> Option<&'a No> {
        nos.iter().find(|n| n.caminho == c)
    }

    fn sinais(&mut self, d: &Doc, nos: &[No]) {
        for b in d.blocos.iter().filter(|b| b.nome == "connection") {
            let [de, para, sinal, metodo] = ["from", "to", "signal", "method"].map(|c| b.campo_texto(c).unwrap_or(""));
            let existe = |c: &str| nos.iter().any(|n| n.caminho == c || c.strip_prefix(&prefixo(&n.caminho)).is_some_and(|r| n.dentro.contains(r)));
            for c in [de, para] {
                if !existe(c) {
                    self.erro(d, b.linha, format!("[connection] aponta para o nó {c:?}, que não existe"));
                }
            }
            if let Some(n) = Self::acha(nos, de) {
                let bl = &d.blocos[n.bloco];
                if let Some(c) = n.classe.as_deref().filter(|c| classes::conhece(c) && bl.prop("script").is_none() && bl.campo("instance").is_none()) {
                    if !classes::tem_sinal(c, sinal) {
                        self.erro(d, b.linha, format!("{c} não tem o sinal {sinal}"));
                    }
                }
            }
            let script = Self::acha(nos, para).and_then(|n| d.blocos[n.bloco].prop("script")).and_then(|s| self.arquivo_do_recurso(d, s));
            if let Some(t) = script.and_then(|p| std::fs::read_to_string(p).ok()) {
                if !t.contains(&format!("func {metodo}(")) {
                    self.erro(d, b.linha, format!("o script de {para:?} não tem func {metodo}"));
                }
            }
        }
    }

    /// Propriedades do tipo caminho (`focus_neighbor_*`, `remote_path`) apontam para nós reais.
    fn caminhos(&mut self, d: &Doc, nos: &[No]) {
        for n in nos {
            for (p, v, linha) in &d.blocos[n.bloco].props {
                let Val::Caminho(c) = v else { continue };
                if c.is_empty() || c.starts_with('/') || c.starts_with('%') || c.contains(':') {
                    continue;
                }
                let Some(alvo) = Self::seguir(&n.caminho, c) else { continue };
                let existe = nos.iter().any(|m| m.caminho == alvo || alvo.strip_prefix(&prefixo(&m.caminho)).is_some_and(|r| m.dentro.contains(r)));
                if !existe {
                    self.erro(d, *linha, format!("{p} aponta para o nó {c:?}, que não existe"));
                }
            }
        }
    }

    // ------------------------------------------------------- fonte e projeto

    fn fonte(&mut self, p: &Path, nome: &str) {
        let t = match std::fs::read_to_string(p) {
            Ok(t) => t,
            Err(e) => return self.l.erros.push(format!("{nome}: {e}")),
        };
        let campos = |l: &str| -> HashMap<String, String> { campos_do_fnt(l) };
        let num = |m: &HashMap<String, String>, k: &str| m.get(k).and_then(|v| v.parse::<i64>().ok());
        let mut paginas: HashMap<i64, Png> = HashMap::new();
        let (mut info, mut comum, mut letras) = (false, HashMap::new(), 0usize);
        for (i, l) in t.lines().enumerate() {
            let (tipo, m) = (l.split(' ').next().unwrap_or(""), campos(l));
            let mut erro = |s: String| self.l.erros.push(format!("{nome}:{}: {s}", i + 1));
            match tipo {
                "info" => {
                    info = true;
                    if !num(&m, "size").is_some_and(|s| s > 0) {
                        erro("info sem size".into());
                    }
                    if num(&m, "unicode") != Some(1) {
                        erro("info sem unicode=1: os acentos viram outra letra".into());
                    }
                }
                "common" => comum = m,
                "page" => {
                    let arq = p.with_file_name(m.get("file").map_or("", |f| f.as_str()));
                    let Some(im) = png(&arq) else {
                        erro(format!("página {:?} não existe ou não é PNG", m.get("file")));
                        continue;
                    };
                    let canal = |c: &str| num(&comum, c).unwrap_or(0);
                    if ["alphaChnl", "redChnl", "greenChnl", "blueChnl"].iter().any(|c| canal(c) != 0) {
                        erro("use alphaChnl=0 redChnl=0 greenChnl=0 blueChnl=0 (letra colorida)".into());
                    }
                    if !im.rgba {
                        erro("a imagem precisa ter transparência: a Godot recusa fonte em RGB sem alfa".into());
                    }
                    if num(&comum, "scaleW") != Some(im.w as i64) || num(&comum, "scaleH") != Some(im.h as i64) {
                        erro(format!("scaleW/scaleH diferentes da imagem de {}x{}", im.w, im.h));
                    }
                    paginas.insert(num(&m, "id").unwrap_or(0), im);
                }
                "char" => {
                    letras += 1;
                    let [x, y, w, h] = ["x", "y", "width", "height"].map(|k| num(&m, k).unwrap_or(-1));
                    let pg = paginas.get(&num(&m, "page").unwrap_or(-1));
                    if !pg.is_some_and(|p| x >= 0 && y >= 0 && w >= 0 && h >= 0 && x + w <= p.w as i64 && y + h <= p.h as i64) {
                        erro(format!("letra {:?} fora da imagem", num(&m, "id")));
                    }
                }
                _ => {}
            }
        }
        if !info || comum.is_empty() || paginas.is_empty() || letras == 0 {
            self.l.erros.push(format!("{nome}: faltam linhas info, common, page ou char"));
        }
    }

    fn projeto(&mut self, p: &Path, nome: &str) {
        match std::fs::read_to_string(p) {
            Ok(t) => self.projeto_texto(&t, nome),
            Err(e) => self.l.erros.push(format!("{nome}: {e}")),
        }
    }

    fn projeto_texto(&mut self, t: &str, nome: &str) {
        let blocos = match ler(t, true) {
            Ok(b) => b,
            Err(e) => return self.l.erros.push(format!("{nome}: {e}")),
        };
        if blocos[0].prop("config_version") != Some(&Val::Int(5)) {
            self.l.erros.push(format!("{nome}: falta config_version=5"));
        }
        let secoes: HashSet<&str> = classes::classes().get("ProjectSettings").map(|_| ["application", "display", "rendering", "physics", "layer_names", "gui"].into()).unwrap_or_default();
        for b in &blocos[1..] {
            for (k, v, linha) in &b.props {
                let inteiro = format!("{}/{k}", b.nome);
                // `nome.windows` é o mesmo ajuste para uma plataforma só.
                let base = k.split('.').next().unwrap_or(k);
                match propriedade("ProjectSettings", &format!("{}/{base}", b.nome)) {
                    Achado::Tipo(t) => {
                        let ok = t == "Variant" || t == v.tipo() || (t == "float" && matches!(v, Val::Int(_))) || classes::conhece(t);
                        if !ok {
                            self.l.erros.push(format!("{nome}:{linha}: {inteiro} espera {t}, recebeu {}", v.tipo()));
                        }
                    }
                    // Só estas seções estão inteiras na tabela, e ainda assim há ajustes sem documentação.
                    _ if inteiro == "application/config/features" => {}
                    _ if secoes.contains(b.nome.as_str()) => self.l.sem_tabela.push(format!("{nome}: {inteiro}")),
                    _ => self.l.sem_tabela.push(format!("{nome}: {inteiro}")),
                }
                if inteiro == "application/run/main_scene" {
                    let (raiz, alvo) = (self.raiz.clone(), v.texto().unwrap_or(""));
                    if let (Some(r), Some(c)) = (raiz, alvo.strip_prefix("res://")) {
                        if !r.join(c).is_file() || !c.ends_with(".tscn") {
                            self.l.erros.push(format!("{nome}:{linha}: a cena principal {alvo} não existe"));
                        }
                    }
                }
            }
        }
    }
}

fn prefixo(caminho: &str) -> String {
    if caminho == "." { String::new() } else { format!("{caminho}/") }
}

pub fn campos_do_fnt(l: &str) -> HashMap<String, String> {
    let mut m = HashMap::new();
    let mut r = l;
    while let Some((k, v)) = r.split_once('=') {
        let k = k.rsplit(' ').next().unwrap_or("").to_string();
        let (v, resto) = match v.strip_prefix('"') {
            Some(q) => q.split_once('"').unwrap_or((q, "")),
            None => v.split_once(' ').unwrap_or((v, "")),
        };
        m.insert(k, v.trim().to_string());
        r = resto;
    }
    m
}

pub fn tamanho_do_fnt(t: &str) -> Option<f64> {
    t.lines().find(|l| l.starts_with("info ")).and_then(|l| campos_do_fnt(l).get("size")?.parse().ok())
}

#[derive(Debug, Clone)]
pub struct TileLido {
    pub tam: (i32, i32),
    pub sep: (i32, i32),
    pub colunas: i32,
    pub quadros: i32,
    pub alternativas: HashSet<u16>,
}

/// Tiles que um `TileSetAtlasSource` cria, com a linha em que cada um aparece.
fn tiles_do_atlas(b: &Bloco) -> std::collections::BTreeMap<(i32, i32), (usize, TileLido)> {
    let mut o = std::collections::BTreeMap::new();
    for (nome, v, linha) in &b.props {
        let p: Vec<&str> = nome.split('/').collect();
        let Some(c) = coord(p[0]) else { continue };
        let t = &mut o.entry(c).or_insert_with(|| (*linha, TileLido { tam: (1, 1), sep: (0, 0), colunas: 0, quadros: 1, alternativas: HashSet::from([0]) })).1;
        let par = || v.nums("Vector2i").map_or((1, 1), |v| (v[0] as i32, v[1] as i32));
        match p.get(1).copied().unwrap_or("") {
            "size_in_atlas" => t.tam = par(),
            "animation_separation" => t.sep = par(),
            "animation_columns" => t.colunas = v.numero().unwrap_or(0.0) as i32,
            "animation_frames_count" => t.quadros = t.quadros.max(v.numero().unwrap_or(1.0) as i32),
            a => {
                if let Some(n) = indice(a, "animation_frame_") {
                    t.quadros = t.quadros.max(n as i32 + 1);
                } else if let Ok(n) = a.parse() {
                    t.alternativas.insert(n);
                }
            }
        }
    }
    o
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Celula {
    pub x: i16,
    pub y: i16,
    pub fonte: u16,
    pub ax: u16,
    pub ay: u16,
    pub alternativa: u16,
}

/// `tile_map_data`: versão (u16) e 12 bytes por célula, como em `set_tile_map_data_from_array`.
pub fn decodificar(b: &[u8]) -> Result<Vec<Celula>, String> {
    let u = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
    if b.len() < 2 || (b.len() - 2) % 12 != 0 {
        return Err(format!("tile_map_data com {} bytes: faltam células", b.len()));
    }
    if u(0) != 0 {
        return Err(format!("tile_map_data na versão {}, a 4.3 lê a 0", u(0)));
    }
    Ok((2..b.len()).step_by(12).map(|i| Celula { x: u(i) as i16, y: u(i + 2) as i16, fonte: u(i + 4), ax: u(i + 6), ay: u(i + 8), alternativa: u(i + 10) }).collect())
}

pub fn codificar(c: &[Celula]) -> Vec<u8> {
    let mut o = vec![0, 0];
    for c in c {
        for v in [c.x as u16, c.y as u16, c.fonte, c.ax, c.ay, c.alternativa] {
            o.extend(v.to_le_bytes());
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Arquivos gravados pela própria Godot (demos oficiais, MIT): nenhum pode ser recusado.
    #[test]
    fn aceita_o_que_a_godot_grava() {
        let pasta = std::env::var("PF_GODOT_REF").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/tests/godot").into());
        let mut n = 0;
        let mut ruins = vec![];
        for e in std::fs::read_dir(&pasta).unwrap().flatten() {
            let nome = e.file_name().to_string_lossy().to_string();
            if ![".tscn", ".tres", ".godot"].iter().any(|x| nome.ends_with(x)) {
                continue;
            }
            let l = conferir_texto(&nome, &std::fs::read_to_string(e.path()).unwrap());
            n += 1;
            if std::env::var("PF_GODOT_REF").is_ok() {
                println!("{nome}: {} erros, {} avisos, {} sem tabela", l.erros.len(), l.avisos.len(), l.sem_tabela.len());
                for x in l.avisos.iter().take(6).chain(l.sem_tabela.iter().take(12)) {
                    println!("    {x}");
                }
            }
            ruins.extend(l.erros);
        }
        assert!(n >= 5 && ruins.is_empty(), "{n}: {ruins:#?}");
    }
}
