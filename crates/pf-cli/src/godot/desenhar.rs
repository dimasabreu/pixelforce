//! Desenha uma cena exportada como a Godot a mostraria no primeiro instante, lendo só os
//! arquivos gravados. Serve para a IA ver o resultado e para os testes compararem, pixel a
//! pixel, a cena exportada com o desenho original.

use super::conferir::{campos_do_fnt, decodificar};
use super::texto::{ler, Bloco, Val};
use pf_core::{io, Res, Rgba};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

struct Doc {
    arq: PathBuf,
    blocos: Vec<Rc<Bloco>>,
}

impl Doc {
    fn achar(&self, tag: &str, id: &str) -> Option<&Rc<Bloco>> {
        self.blocos.iter().find(|b| b.nome == tag && b.campo_texto("id") == Some(id))
    }
}

/// Valor junto do arquivo onde foi escrito: é lá que os ids dele valem.
#[derive(Clone)]
struct V {
    v: Val,
    d: Rc<Doc>,
}

struct No {
    nome: String,
    classe: String,
    props: HashMap<String, V>,
    filhos: Vec<No>,
}

/// Um recurso aberto: bloco de propriedades e o arquivo dele, ou um arquivo de imagem/fonte.
enum Rec {
    Bloco(Rc<Doc>, Rc<Bloco>),
    Arquivo(PathBuf),
}

#[derive(Clone)]
struct Tex {
    im: Rc<Rgba>,
    /// Trecho da imagem e margem: x, y, w, h.
    r: [i32; 4],
    m: [i32; 4],
}

impl Tex {
    fn tam(&self) -> (i32, i32) {
        (self.r[2] + self.m[2], self.r[3] + self.m[3])
    }

    fn px(&self, x: i32, y: i32) -> [u8; 4] {
        let (x, y) = (x - self.m[0], y - self.m[1]);
        if x < 0 || y < 0 || x >= self.r[2] || y >= self.r[3] {
            return [0; 4];
        }
        let i = (self.r[1] + y) as usize * self.im.w + (self.r[0] + x) as usize;
        self.im.px.get(i).copied().unwrap_or([0; 4])
    }
}

struct Pincel {
    w: i32,
    h: i32,
    px: Vec<[u8; 4]>,
    /// Ambiente mais luz em cada pixel, só para o que está no mundo (a camada 0).
    campo: Vec<[f64; 3]>,
    no_mundo: bool,
}

/// `PointLight2D`: textura, canto de cima à esquerda e a cor vezes a energia.
struct Luz {
    t: Tex,
    x: i32,
    y: i32,
    c: [f64; 3],
}

impl Pincel {
    fn ponto(&mut self, x: i32, y: i32, c: [u8; 4], m: [f64; 4]) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || c[3] == 0 {
            return;
        }
        let a = c[3] as f64 / 255.0 * m[3];
        let i = (y * self.w + x) as usize;
        let luz = if self.no_mundo { self.campo.get(i).copied().unwrap_or([1.0; 3]) } else { [1.0; 3] };
        let d = &mut self.px[i];
        for k in 0..3 {
            // canvas.glsl da 4.3: cor × ambiente, mais cor × luz, até o branco.
            d[k] = ((c[k] as f64 * m[k] * luz[k]).min(255.0) * a + d[k] as f64 * (1.0 - a)).round().clamp(0.0, 255.0) as u8;
        }
        d[3] = (255.0 * (a + d[3] as f64 / 255.0 * (1.0 - a))).round() as u8;
    }

    fn textura(&mut self, t: &Tex, de: [i32; 4], x: i32, y: i32, w: i32, h: i32, m: [f64; 4]) {
        for j in 0..h {
            for i in 0..w {
                let (u, v) = (de[0] + i * de[2] / w.max(1), de[1] + j * de[3] / h.max(1));
                self.ponto(x + i, y + j, t.px(u, v), m);
            }
        }
    }
}

type Traco = Box<dyn Fn(&mut Pincel)>;

/// Retângulo de um Control na tela.
#[derive(Clone, Copy)]
struct Ret {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

struct Mesa {
    raiz: PathBuf,
    docs: HashMap<PathBuf, Rc<Doc>>,
    imagens: HashMap<PathBuf, Rc<Rgba>>,
    /// (camada, z, ordem) de cada traço.
    tracos: Vec<((i32, i32, usize), Traco)>,
    tela: Ret,
    /// Ponto do mundo no canto de cima, à esquerda.
    vista: (f64, f64),
    /// Lugar que o recipiente deu ao próximo filho.
    lugar: Option<Ret>,
    /// Cor do `CanvasModulate` do mundo e as luzes dele.
    ambiente: Option<[f64; 3]>,
    luzes: Vec<Luz>,
}

/// Desenha `cena` numa tela de `w` por `h`. `vista` é o ponto do mundo no canto de cima, à
/// esquerda (onde a câmera estaria); as camadas de interface não se movem.
pub fn desenhar(raiz: &Path, cena: &Path, w: usize, h: usize, vista: (f64, f64)) -> Res<Rgba> {
    desenhar_em(raiz, cena, w, h, vista, None)
}

/// Uma tela de interface como o jogador a veria, com o fundo de prévia à mostra.
pub fn desenhar_tela(raiz: &Path, cena: &Path, w: usize, h: usize) -> Res<Rgba> {
    let mut m = Mesa { raiz: raiz.into(), docs: HashMap::new(), imagens: HashMap::new(), tracos: vec![], tela: Ret { x: 0.0, y: 0.0, w: w as f64, h: h as f64 }, vista: (0.0, 0.0), lugar: None, ambiente: None, luzes: vec![] };
    let mut no = m.abrir_cena(cena, 0)?;
    no.filhos.iter_mut().filter(|f| f.nome == "Fundo").for_each(|f| drop(f.props.remove("visible")));
    m.pintar(&no, (0.0, 0.0))
}

/// O mesmo, com o `AnimationPlayer` da cena tocando uma animação: (nome, segundos).
pub fn desenhar_em(raiz: &Path, cena: &Path, w: usize, h: usize, vista: (f64, f64), toca: Option<(&str, f64)>) -> Res<Rgba> {
    let mut m = Mesa { raiz: raiz.into(), docs: HashMap::new(), imagens: HashMap::new(), tracos: vec![], tela: Ret { x: 0.0, y: 0.0, w: w as f64, h: h as f64 }, vista: (0.0, 0.0), lugar: None, ambiente: None, luzes: vec![] };
    let mut no = m.abrir_cena(cena, 0)?;
    if let Some((nome, t)) = toca {
        m.tocar(&mut no, nome, t)?;
    }
    m.pintar(&no, vista)
}

fn vec2(v: Option<&V>, padrao: (f64, f64)) -> (f64, f64) {
    v.and_then(|v| v.v.nums("Vector2").or(v.v.nums("Vector2i"))).map_or(padrao, |n| (n[0], n[1]))
}

fn cor(v: Option<&V>) -> [f64; 4] {
    v.and_then(|v| v.v.nums("Color")).map_or([1.0; 4], |c| [c[0], c[1], c[2], c[3]])
}

fn vezes(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

impl No {
    fn p(&self, n: &str) -> Option<&V> {
        self.props.get(n)
    }
    fn num(&self, n: &str, padrao: f64) -> f64 {
        self.p(n).and_then(|v| v.v.numero()).unwrap_or(padrao)
    }
    fn sim(&self, n: &str, padrao: bool) -> bool {
        self.p(n).map_or(padrao, |v| v.v == Val::Bool(true))
    }
    fn texto(&self, n: &str) -> &str {
        self.p(n).and_then(|v| v.v.texto()).unwrap_or("")
    }
}

impl Mesa {
    fn pintar(&mut self, no: &No, vista: (f64, f64)) -> Res<Rgba> {
        let tela = self.tela;
        self.vista = vista;
        self.no(no, (-vista.0, -vista.1), 0, 0, tela, &None, [1.0; 4])?;
        self.tracos.sort_by_key(|t| t.0);
        let (w, h) = (tela.w as usize, tela.h as usize);
        let mut p = Pincel { w: w as i32, h: h as i32, px: vec![[0; 4]; w * h], campo: self.campo(w, h), no_mundo: true };
        for t in &self.tracos {
            p.no_mundo = t.0 .0 == 0;
            t.1(&mut p);
        }
        Ok(Rgba { w, h, px: p.px })
    }

    /// Quanto de cada cor chega a cada pixel do mundo. Vazio = tudo como foi desenhado.
    fn campo(&self, w: usize, h: usize) -> Vec<[f64; 3]> {
        if self.ambiente.is_none() && self.luzes.is_empty() {
            return vec![];
        }
        let mut v = vec![self.ambiente.unwrap_or([1.0; 3]); w * h];
        for l in &self.luzes {
            let (lw, lh) = l.t.tam();
            for j in (-l.y).max(0)..lh.min(h as i32 - l.y) {
                for i in (-l.x).max(0)..lw.min(w as i32 - l.x) {
                    let c = l.t.px(i, j);
                    let d = &mut v[(l.y + j) as usize * w + (l.x + i) as usize];
                    (0..3).for_each(|k| d[k] += c[k] as f64 / 255.0 * c[3] as f64 / 255.0 * l.c[k]);
                }
            }
        }
        v
    }

    fn doc(&mut self, p: &Path) -> Res<Rc<Doc>> {
        if let Some(d) = self.docs.get(p) {
            return Ok(d.clone());
        }
        let t = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        let blocos = ler(&t, false).map_err(|e| format!("{}: {e}", p.display()))?;
        let d = Rc::new(Doc { arq: p.into(), blocos: blocos.into_iter().map(Rc::new).collect() });
        self.docs.insert(p.into(), d.clone());
        Ok(d)
    }

    fn caminho(&self, d: &Doc, path: &str) -> PathBuf {
        match path.strip_prefix("res://") {
            Some(r) => self.raiz.join(r),
            None => d.arq.parent().unwrap_or(Path::new("")).join(path),
        }
    }

    fn recurso(&mut self, v: &V) -> Res<Rec> {
        match &v.v {
            Val::Sub(id) => v.d.achar("sub_resource", id).map(|b| Rec::Bloco(v.d.clone(), b.clone())).ok_or_else(|| format!("SubResource {id} não existe")),
            Val::Ext(id) => {
                let b = v.d.achar("ext_resource", id).ok_or_else(|| format!("ExtResource {id} não existe"))?;
                let p = self.caminho(&v.d, b.campo_texto("path").unwrap_or(""));
                if p.extension().is_some_and(|e| e == "tres") {
                    let d = self.doc(&p)?;
                    let b = d.blocos.iter().find(|b| b.nome == "resource").cloned().ok_or_else(|| format!("{}: sem [resource]", p.display()))?;
                    return Ok(Rec::Bloco(d, b));
                }
                Ok(Rec::Arquivo(p))
            }
            v => Err(format!("esperava um recurso, veio {}", v.tipo())),
        }
    }

    fn textura(&mut self, v: &V) -> Res<Tex> {
        match self.recurso(v)? {
            Rec::Arquivo(p) => {
                let im = match self.imagens.get(&p) {
                    Some(i) => i.clone(),
                    None => {
                        let i = Rc::new(io::load_rgba(&p)?);
                        self.imagens.insert(p, i.clone());
                        i
                    }
                };
                let r = [0, 0, im.w as i32, im.h as i32];
                Ok(Tex { im, r, m: [0; 4] })
            }
            Rec::Bloco(d, b) => {
                let t = self.textura(&V { v: b.prop("atlas").ok_or("textura sem atlas")?.clone(), d })?;
                let q = |n: &str| b.prop(n).and_then(|v| v.nums("Rect2")).map(|r| [r[0] as i32, r[1] as i32, r[2] as i32, r[3] as i32]);
                Ok(Tex { r: q("region").unwrap_or(t.r), m: q("margin").unwrap_or([0; 4]), im: t.im })
            }
        }
    }

    // ---------------------------------------------------------------- árvore

    fn abrir_cena(&mut self, p: &Path, nivel: usize) -> Res<No> {
        if nivel > 12 {
            return Err(format!("{}: cenas dentro de cenas demais", p.display()));
        }
        let d = self.doc(p)?;
        let mut raiz: Option<No> = None;
        for b in d.blocos.iter().filter(|b| b.nome == "node") {
            let mut n = match b.campo("instance") {
                Some(i) => match self.recurso(&V { v: i.clone(), d: d.clone() })? {
                    Rec::Arquivo(q) => self.abrir_cena(&q, nivel + 1)?,
                    _ => return Err("instance não é uma cena".into()),
                },
                None => No { nome: String::new(), classe: b.campo_texto("type").unwrap_or("").into(), props: HashMap::new(), filhos: vec![] },
            };
            n.nome = b.campo_texto("name").unwrap_or("").into();
            n.props.extend(b.props.iter().map(|(k, v, _)| (k.clone(), V { v: v.clone(), d: d.clone() })));
            match (&mut raiz, b.campo_texto("parent")) {
                (None, _) => raiz = Some(n),
                (Some(r), pai) => {
                    let mut alvo = r;
                    for s in pai.unwrap_or(".").split('/').filter(|s| *s != ".") {
                        alvo = alvo.filhos.iter_mut().find(|f| f.nome == s).ok_or_else(|| format!("{}: nó {s} não existe", p.display()))?;
                    }
                    alvo.filhos.push(n);
                }
            }
        }
        raiz.ok_or_else(|| format!("{}: cena sem nós", p.display()))
    }

    /// Põe em cada nó os valores das trilhas da animação no instante `t`.
    fn tocar(&mut self, raiz: &mut No, nome: &str, t: f64) -> Res<()> {
        let falta = |o: &str| format!("animação {nome}: {o}");
        let ap = raiz.filhos.iter().find(|f| f.classe == "AnimationPlayer").ok_or_else(|| falta("sem AnimationPlayer"))?;
        let l = ap.p("libraries").ok_or_else(|| falta("sem libraries"))?;
        let Rec::Bloco(d, bib) = self.recurso(&V { v: l.v.campo("").ok_or_else(|| falta("sem a biblioteca padrão"))?.clone(), d: l.d.clone() })? else { return Err(falta("biblioteca inválida")) };
        let a = bib.prop("_data").and_then(|v| v.campo(nome)).ok_or_else(|| falta("não existe"))?;
        let Rec::Bloco(d, a) = self.recurso(&V { v: a.clone(), d })? else { return Err(falta("inválida")) };
        for k in 0.. {
            let Some(Val::Caminho(alvo)) = a.prop(&format!("tracks/{k}/path")) else { break };
            let (no, prop) = alvo.split_once(':').ok_or_else(|| falta("trilha sem propriedade"))?;
            let mut n = &mut *raiz;
            for s in no.split('/') {
                n = n.filhos.iter_mut().find(|f| f.nome == s).ok_or_else(|| falta(&format!("nó {s} não existe")))?;
            }
            let c = a.prop(&format!("tracks/{k}/keys")).ok_or_else(|| falta("trilha sem chaves"))?;
            let (Some(q), Some(Val::Lista(v))) = (c.campo("times").and_then(|t| t.nums("PackedFloat32Array")), c.campo("values")) else { return Err(falta("chaves inválidas")) };
            if let Some(i) = q.iter().rposition(|q| *q <= t + 1e-6) {
                n.props.insert(prop.into(), V { v: v[i].clone(), d: d.clone() });
            }
        }
        Ok(())
    }

    fn traco(&mut self, camada: i32, z: i32, f: Traco) {
        let k = self.tracos.len();
        self.tracos.push(((camada, z, k), f));
    }

    #[allow(clippy::too_many_arguments)]
    fn no(&mut self, n: &No, pos: (f64, f64), camada: i32, z: i32, pai: Ret, tema: &Option<V>, tinta: [f64; 4]) -> Res<()> {
        if !n.sim("visible", true) {
            return Ok(());
        }
        let z = z + n.num("z_index", 0.0) as i32;
        let controle = super::classes::herda(&n.classe, "Control");
        let camada = if n.classe == "CanvasLayer" { n.num("layer", 1.0) as i32 } else { camada };
        let (pos, pai) = if n.classe == "CanvasLayer" { ((0.0, 0.0), self.tela) } else { (pos, pai) };
        let tema = n.p("theme").cloned().or_else(|| tema.clone());
        let tinta = vezes(tinta, cor(n.p("modulate")));
        let propria = vezes(tinta, cor(n.p("self_modulate")));
        let (pos, ret) = if controle {
            let r = self.lugar.take().unwrap_or_else(|| {
                // Âncoras no retângulo do pai, mais o deslocamento em pixels.
                let a = |s: &str| n.num(&format!("anchor_{s}"), 0.0);
                let o = |s: &str| n.num(&format!("offset_{s}"), 0.0);
                let (x, y) = (pai.x + a("left") * pai.w + o("left"), pai.y + a("top") * pai.h + o("top"));
                let (x1, y1) = (pai.x + a("right") * pai.w + o("right"), pai.y + a("bottom") * pai.h + o("bottom"));
                Ret { x, y, w: x1 - x, h: y1 - y }
            });
            ((r.x, r.y), r)
        } else {
            let p = if n.classe == "Parallax2D" { self.parallax(n) } else { vec2(n.p("position"), (0.0, 0.0)) };
            let p = (pos.0 + p.0, pos.1 + p.1);
            // Controle dentro de CanvasLayer se ancora na tela inteira; dentro de Node2D, num ponto.
            (p, if n.classe == "CanvasLayer" { self.tela } else { Ret { x: p.0, y: p.1, w: 0.0, h: 0.0 } })
        };
        for f in n.filhos.iter().filter(|f| f.sim("show_behind_parent", false)) {
            self.no(f, pos, camada, z, ret, &tema, tinta)?;
        }
        if controle {
            self.controle(n, ret, camada, z, &tema, propria)?;
        } else {
            self.item(n, pos, camada, z, propria)?;
        }
        if n.sim("y_sort_enabled", false) {
            // Filhos com ordenação própria entram na mesma fila.
            let mut fila = vec![];
            enfileirar(n, pos, &mut fila);
            fila.sort_by(|a, b| a.1 .1.total_cmp(&b.1 .1));
            for (f, p, so_ele) in fila {
                let o = vec2(f.p("position"), (0.0, 0.0));
                if so_ele {
                    self.item(f, p, camada, z + f.num("z_index", 0.0) as i32, vezes(tinta, cor(f.p("modulate"))))?;
                } else {
                    self.no(f, (p.0 - o.0, p.1 - o.1), camada, z, ret, &tema, tinta)?;
                }
            }
            return Ok(());
        }
        if n.classe == "Parallax2D" {
            // A engine desenha os filhos `repeat_times + 1` vezes, da metade para a esquerda em diante.
            let (l, t) = (vec2(n.p("repeat_size"), (0.0, 0.0)).0, n.num("repeat_times", 1.0) as i32);
            for k in if l > 0.0 { -(t / 2)..=t - t / 2 } else { 0..=0 } {
                for f in &n.filhos {
                    self.no(f, (pos.0 + k as f64 * l, pos.1), camada, z, ret, &tema, tinta)?;
                }
            }
            return Ok(());
        }
        let casas = if n.classe == "GridContainer" { self.casas(n, ret, &tema)? } else { vec![] };
        for (i, f) in n.filhos.iter().enumerate().filter(|(_, f)| !f.sim("show_behind_parent", false)) {
            self.lugar = casas.get(i).copied();
            self.no(f, pos, camada, z, ret, &tema, tinta)?;
        }
        Ok(())
    }

    /// Para onde a câmera leva a camada: a conta de `Parallax2D::_update_scroll` na 4.3.
    fn parallax(&self, n: &No) -> (f64, f64) {
        let (e, r, d) = (vec2(n.p("scroll_scale"), (1.0, 1.0)), vec2(n.p("repeat_size"), (0.0, 0.0)), vec2(n.p("scroll_offset"), (0.0, 0.0)));
        let um = |v: f64, e: f64, r: f64, d: f64| if r > 0.0 { v - (v * e - d).rem_euclid(r) } else { v + d - v * e };
        (um(self.vista.0, e.0, r.0, d.0), um(self.vista.1, e.1, r.1, d.1))
    }

    /// Onde um GridContainer põe cada filho: colunas e linhas do tamanho do maior de cada uma.
    fn casas(&mut self, n: &No, r: Ret, tema: &Option<V>) -> Res<Vec<Ret>> {
        let colunas = n.num("columns", 1.0) as usize;
        let mut vao = |item: &str| -> Res<f64> { Ok(self.do_tema(n, tema, "constants", item)?.and_then(|v| v.v.numero()).unwrap_or(4.0)) };
        let (sx, sy) = (vao("h_separation")?, vao("v_separation")?);
        let tam: Vec<(f64, f64)> = n.filhos.iter().map(|f| vec2(f.p("custom_minimum_size"), (0.0, 0.0))).collect();
        let larg: Vec<f64> = (0..colunas).map(|c| tam.iter().skip(c).step_by(colunas).fold(0.0, |a: f64, t| a.max(t.0))).collect();
        let alt: Vec<f64> = tam.chunks(colunas).map(|l| l.iter().fold(0.0, |a: f64, t| a.max(t.1))).collect();
        Ok((0..tam.len())
            .map(|i| {
                let (c, l) = (i % colunas, i / colunas);
                Ret { x: r.x + larg[..c].iter().sum::<f64>() + c as f64 * sx, y: r.y + alt[..l].iter().sum::<f64>() + l as f64 * sy, w: larg[c], h: alt[l] }
            })
            .collect())
    }

    /// Nó 2D que tem desenho próprio.
    fn item(&mut self, n: &No, pos: (f64, f64), camada: i32, z: i32, m: [f64; 4]) -> Res<()> {
        let ruim = |e: String| format!("{}: {e}", n.nome);
        let t = match n.classe.as_str() {
            "AnimatedSprite2D" => {
                let sf = n.p("sprite_frames").ok_or_else(|| ruim("sem sprite_frames".into()))?;
                let Rec::Bloco(d, b) = self.recurso(sf)? else { return Err(ruim("sprite_frames não é .tres".into())) };
                let nome = Some(n.texto("autoplay")).filter(|s| !s.is_empty()).unwrap_or(n.texto("animation"));
                let Some(Val::Lista(l)) = b.prop("animations") else { return Err(ruim("sem animations".into())) };
                let a = l.iter().find(|a| a.campo("name").and_then(Val::texto) == Some(nome)).ok_or_else(|| ruim(format!("sem a animação {nome}")))?;
                let Some(Val::Lista(q)) = a.campo("frames") else { return Err(ruim("sem frames".into())) };
                let q = q.get(n.num("frame", 0.0) as usize).and_then(|q| q.campo("texture")).ok_or_else(|| ruim("sem quadro".into()))?;
                self.textura(&V { v: q.clone(), d })?
            }
            "Sprite2D" => {
                let Some(t) = n.p("texture") else { return Ok(()) };
                let mut t = self.textura(t)?;
                if n.sim("region_enabled", false) {
                    if let Some(r) = n.p("region_rect").and_then(|v| v.v.nums("Rect2").map(|r| r.to_vec())) {
                        t.r = [t.r[0] + r[0] as i32, t.r[1] + r[1] as i32, r[2] as i32, r[3] as i32];
                    }
                }
                let (hf, vf, f) = (n.num("hframes", 1.0) as i32, n.num("vframes", 1.0) as i32, n.num("frame", 0.0) as i32);
                let (w, h) = (t.r[2] / hf, t.r[3] / vf);
                t.r = [t.r[0] + f % hf * w, t.r[1] + f / hf * h, w, h];
                t
            }
            "TileMapLayer" => return self.tiles(n, pos, camada, z, m),
            "CanvasModulate" if camada == 0 => {
                let c = cor(n.p("color"));
                self.ambiente = Some([c[0], c[1], c[2]]);
                return Ok(());
            }
            "PointLight2D" if camada == 0 && n.sim("enabled", true) => {
                let Some(t) = n.p("texture") else { return Ok(()) };
                let t = self.textura(t)?;
                let (w, h) = t.tam();
                let (c, e, o) = (cor(n.p("color")), n.num("energy", 1.0), vec2(n.p("offset"), (0.0, 0.0)));
                self.luzes.push(Luz { t, x: (pos.0 + o.0).round() as i32 - w / 2, y: (pos.1 + o.1).round() as i32 - h / 2, c: [c[0] * e, c[1] * e, c[2] * e] });
                return Ok(());
            }
            _ => return Ok(()),
        };
        let (w, h) = t.tam();
        let mut o = vec2(n.p("offset"), (0.0, 0.0));
        if n.sim("centered", true) {
            o = (o.0 - w as f64 / 2.0, o.1 - h as f64 / 2.0);
        }
        let e = vec2(n.p("scale"), (1.0, 1.0));
        let (x, y) = ((pos.0 + o.0 * e.0 + 0.5).floor() as i32, (pos.1 + o.1 * e.1 + 0.5).floor() as i32);
        let (hf, vf) = (n.sim("flip_h", false), n.sim("flip_v", false));
        let (lw, lh) = ((w as f64 * e.0) as i32, (h as f64 * e.1) as i32);
        self.traco(camada, z, Box::new(move |p| {
            for j in 0..lh {
                for i in 0..lw {
                    let (u, v) = (i * w / lw.max(1), j * h / lh.max(1));
                    p.ponto(x + i, y + j, t.px(if hf { w - 1 - u } else { u }, if vf { h - 1 - v } else { v }), m);
                }
            }
        }));
        Ok(())
    }

    fn tiles(&mut self, n: &No, pos: (f64, f64), camada: i32, z: i32, m: [f64; 4]) -> Res<()> {
        let Some(Val::Bytes(b)) = n.p("tile_map_data").map(|v| v.v.clone()) else { return Ok(()) };
        let ts = n.p("tile_set").ok_or_else(|| format!("{}: sem tile_set", n.nome))?;
        let Rec::Bloco(d, r) = self.recurso(ts)? else { return Err("tile_set não é .tres".into()) };
        let tam = r.prop("tile_size").and_then(|v| v.nums("Vector2i")).map_or((16, 16), |v| (v[0] as i32, v[1] as i32));
        let mut fontes: HashMap<u16, (Tex, Rc<Bloco>)> = HashMap::new();
        for (nome, v, _) in &r.props {
            if let Some(k) = nome.strip_prefix("sources/").and_then(|k| k.parse().ok()) {
                let Rec::Bloco(d, f) = self.recurso(&V { v: v.clone(), d: d.clone() })? else { continue };
                if let Some(t) = f.prop("texture") {
                    fontes.insert(k, (self.textura(&V { v: t.clone(), d })?, f));
                }
            }
        }
        for c in decodificar(&b)? {
            let (t, f) = fontes.get(&c.fonte).ok_or_else(|| format!("{}: fonte {} não existe", n.nome, c.fonte))?;
            let q = |nome: &str, padrao: (i32, i32)| f.prop(nome).and_then(|v| v.nums("Vector2i")).map_or(padrao, |v| (v[0] as i32, v[1] as i32));
            let (rs, sep, mar) = (q("texture_region_size", (16, 16)), q("separation", (0, 0)), q("margins", (0, 0)));
            let casa = q(&format!("{}:{}/size_in_atlas", c.ax, c.ay), (1, 1));
            let origem = q(&format!("{}:{}/{}/texture_origin", c.ax, c.ay, c.alternativa & 0xfff), (0, 0));
            let (w, h) = (rs.0 * casa.0 + sep.0 * (casa.0 - 1), rs.1 * casa.1 + sep.1 * (casa.1 - 1));
            let mut t = t.clone();
            t.r = [mar.0 + c.ax as i32 * (rs.0 + sep.0), mar.1 + c.ay as i32 * (rs.1 + sep.1), w, h];
            // O tile fica centrado na célula; `texture_origin` puxa o desenho no sentido contrário.
            let x = pos.0 as i32 + c.x as i32 * tam.0 + tam.0 / 2 - w / 2 - origem.0;
            let y = pos.1 as i32 + c.y as i32 * tam.1 + tam.1 / 2 - h / 2 - origem.1;
            let (fh, fv, tr) = (c.alternativa & 1 << 12 != 0, c.alternativa & 1 << 13 != 0, c.alternativa & 1 << 14 != 0);
            self.traco(camada, z, Box::new(move |p| {
                for j in 0..h {
                    for i in 0..w {
                        let (mut u, mut v) = (if fh { w - 1 - i } else { i }, if fv { h - 1 - j } else { j });
                        if tr {
                            (u, v) = (v, u);
                        }
                        p.ponto(x + i, y + j, t.px(u, v), m);
                    }
                }
            }));
        }
        Ok(())
    }

    // ---------------------------------------------------------------- interface

    /// Item de tema de um Control: no próprio nó, na variação, na classe ou nas classes pai.
    fn do_tema(&mut self, n: &No, tema: &Option<V>, secao: &str, item: &str) -> Res<Option<V>> {
        if let Some(v) = n.p(&format!("theme_override_{secao}/{item}")) {
            return Ok(Some(v.clone()));
        }
        let Some(t) = tema else { return Ok(None) };
        let Rec::Bloco(d, b) = self.recurso(t)? else { return Err("theme não é .tres".into()) };
        let mut tipos = vec![];
        let mut c = n.texto("theme_type_variation").to_string();
        while !c.is_empty() && tipos.len() < 20 {
            c = b.prop(&format!("{c}/base_type")).and_then(Val::texto).unwrap_or("").to_string();
            tipos.push(if tipos.is_empty() { n.texto("theme_type_variation").to_string() } else { c.clone() });
        }
        tipos.push(n.classe.clone());
        for (c, _) in super::classes::classes().iter().filter(|(c, _)| **c != n.classe && super::classes::herda(&n.classe, c)) {
            tipos.push(c.to_string());
        }
        for t in &tipos {
            if let Some(v) = b.prop(&format!("{t}/{secao}/{item}")) {
                return Ok(Some(V { v: v.clone(), d }));
            }
        }
        let geral = match secao {
            "fonts" => b.prop("default_font"),
            "font_sizes" => b.prop("default_font_size"),
            _ => None,
        };
        Ok(geral.map(|v| V { v: v.clone(), d }))
    }

    fn controle(&mut self, n: &No, r: Ret, camada: i32, z: i32, tema: &Option<V>, m: [f64; 4]) -> Res<()> {
        let (x, y, w, h) = (r.x.round() as i32, r.y.round() as i32, r.w.round() as i32, r.h.round() as i32);
        match n.classe.as_str() {
            "Control" | "GridContainer" => {}
            "ColorRect" => {
                let c = cor(n.p("color"));
                let c8 = [c[0], c[1], c[2], c[3]].map(|v| (v * 255.0).round() as u8);
                self.traco(camada, z, Box::new(move |p| (0..h).for_each(|j| (0..w).for_each(|i| p.ponto(x + i, y + j, c8, m)))));
            }
            "TextureRect" => {
                let Some(t) = n.p("texture") else { return Ok(()) };
                let t = self.textura(t)?;
                let (tw, th) = t.tam();
                // 0 estica, 1 repete, 2 mantém, 3 centra, 4 cabe, 5 cabe e centra.
                let modo = n.num("stretch_mode", 0.0) as i32;
                self.traco(camada, z, Box::new(move |p| match modo {
                    1 => (0..h).for_each(|j| (0..w).for_each(|i| p.ponto(x + i, y + j, t.px(i % tw, j % th), m))),
                    2 => p.textura(&t, [0, 0, tw, th], x, y, tw, th, m),
                    3 => p.textura(&t, [0, 0, tw, th], x + (w - tw) / 2, y + (h - th) / 2, tw, th, m),
                    4 | 5 => {
                        let k = (w as f64 / tw as f64).min(h as f64 / th as f64);
                        let (lw, lh) = ((tw as f64 * k) as i32, (th as f64 * k) as i32);
                        let (dx, dy) = if modo == 5 { ((w - lw) / 2, (h - lh) / 2) } else { (0, 0) };
                        p.textura(&t, [0, 0, tw, th], x + dx, y + dy, lw, lh, m);
                    }
                    _ => p.textura(&t, [0, 0, tw, th], x, y, w, h, m),
                }));
            }
            "NinePatchRect" => {
                let Some(t) = n.p("texture") else { return Ok(()) };
                let mut t = self.textura(t)?;
                recortar(&mut t, n.p("region_rect").map(|v| &v.v));
                let k = |l: &str| n.num(&format!("patch_margin_{l}"), 0.0) as i32;
                let f = [k("left"), k("top"), k("right"), k("bottom")];
                let e = [n.num("axis_stretch_horizontal", 0.0) as i32, n.num("axis_stretch_vertical", 0.0) as i32];
                let meio = n.sim("draw_center", true);
                self.traco(camada, z, Box::new(move |p| nove(p, &t, f, e, meio, x, y, w, h, m)));
            }
            "Panel" | "PanelContainer" => self.estilo(n, tema, "panel", (x, y, w, h), camada, z, m)?,
            "Button" => {
                let estado = if n.sim("disabled", false) { "disabled" } else if n.sim("button_pressed", false) { "pressed" } else { "normal" };
                self.estilo(n, tema, estado, (x, y, w, h), camada, z, m)?;
                let [e, t, d, b] = self.margens(n, tema, estado)?;
                let c = if estado == "normal" { "font_color".to_string() } else { format!("font_{estado}_color") };
                self.escrita(n, tema, (x + e, y + t, w - e - d, h - t - b), camada, z, m, [1, 1], &c)?;
            }
            "HSlider" => {
                let q = razao(n);
                let alto = { let [_, t, _, b] = self.margens(n, tema, "slider")?; t + b };
                let punho = self.do_tema(n, tema, "icons", "grabber")?.ok_or_else(|| format!("{}: HSlider sem grabber no tema", n.nome))?;
                let t = self.textura(&punho)?;
                let (tw, th) = t.tam();
                let (px, ty) = (((w - tw) as f64 * q) as i32, y + (h - alto) / 2);
                self.estilo(n, tema, "slider", (x, ty, w, alto), camada, z, m)?;
                self.estilo(n, tema, "grabber_area", (x, ty, px + tw / 2, alto), camada, z, m)?;
                self.traco(camada, z, Box::new(move |p| p.textura(&t, [0, 0, tw, th], x + px, y + h / 2 - th / 2, tw, th, m)));
            }
            "VScrollBar" => {
                self.estilo(n, tema, "scroll", (x, y, w, h), camada, z, m)?;
                let [_, t, _, b] = self.margens(n, tema, "scroll")?;
                let [_, gt, _, gb] = self.margens(n, tema, "grabber")?;
                let (min, livre) = ((gt + gb) as f64, (h - t - b - gt - gb) as f64);
                let faixa = (n.num("max_value", 100.0) - n.num("min_value", 0.0)).max(1e-9);
                let (alto, onde) = (n.num("page", 0.0) / faixa * livre + min, razao(n) * livre + t as f64);
                self.estilo(n, tema, "grabber", (x, y + onde.round() as i32, w, alto.round() as i32), camada, z, m)?;
            }
            "Label" => {
                let (a, v) = (n.num("horizontal_alignment", 0.0) as i32, n.num("vertical_alignment", 0.0) as i32);
                self.escrita(n, tema, (x, y, w, h), camada, z, m, [a, v], "font_color")?;
            }
            "ProgressBar" => {
                self.estilo(n, tema, "background", (x, y, w, h), camada, z, m)?;
                let [e, t, d, b] = self.margens(n, tema, "fill")?;
                // 0 enche da esquerda, 1 da direita, 2 de cima, 3 de baixo. As margens do enchimento sempre aparecem.
                let modo = n.num("fill_mode", 0.0) as i32;
                let (todo, min) = if modo < 2 { (w, e + d) } else { (h, t + b) };
                let c = (razao(n) * (todo - min) as f64).round() as i32;
                if c > 0 {
                    let c = c + min;
                    let r = match modo { 0 => (x, y, c, h), 1 => (x + w - c, y, c, h), 2 => (x, y, w, c), _ => (x, y + h - c, w, c) };
                    self.estilo(n, tema, "fill", r, camada, z, m)?;
                }
            }
            "TextureProgressBar" => {
                let q = razao(n);
                let o = vec2(n.p("texture_progress_offset"), (0.0, 0.0));
                let nove_partes = n.sim("nine_patch_stretch", false);
                let k = |l: &str| n.num(&format!("stretch_margin_{l}"), 0.0) as i32;
                let f = [k("left"), k("top"), k("right"), k("bottom")];
                for (nome, parte) in [("texture_under", 1.0), ("texture_progress", q), ("texture_over", 1.0)] {
                    let Some(t) = n.p(nome) else { continue };
                    let t = self.textura(t)?;
                    let (tw, th) = t.tam();
                    let (dx, dy) = if nome == "texture_progress" { (o.0 as i32, o.1 as i32) } else { (0, 0) };
                    let modo = n.num("fill_mode", 0.0) as i32;
                    self.traco(camada, z, Box::new(move |p| {
                        if nove_partes {
                            let mut camada = Pincel { w, h, px: vec![[0; 4]; (w * h).max(0) as usize], campo: vec![], no_mundo: false };
                            nove(&mut camada, &t, f, [0, 0], true, 0, 0, w, h, [1.0; 4]);
                            let lim = (w as f64 * parte).round() as i32;
                            (0..h).for_each(|j| (0..lim).for_each(|i| p.ponto(x + i, y + j, camada.px[(j * w + i) as usize], m)));
                        } else if modo == 3 {
                            let alto = (th as f64 * parte).round() as i32;
                            p.textura(&t, [0, th - alto, tw, alto], x + dx, y + dy + th - alto, tw, alto, m);
                        } else {
                            let larg = (tw as f64 * parte).round() as i32;
                            p.textura(&t, [0, 0, larg, th], x + dx, y + dy, larg, th, m);
                        }
                    }));
                }
            }
            "TextureButton" => {
                let nome = [("disabled", "texture_disabled"), ("button_pressed", "texture_pressed")].into_iter().find(|(p, t)| n.sim(p, false) && n.p(t).is_some()).map_or("texture_normal", |e| e.1);
                if let Some(t) = n.p(nome) {
                    let t = self.textura(t)?;
                    let (tw, th) = t.tam();
                    self.traco(camada, z, Box::new(move |p| p.textura(&t, [0, 0, tw, th], x, y, tw, th, m)));
                }
            }
            c => return Err(format!("{}: não sei desenhar {c}", n.nome)),
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn estilo(&mut self, n: &No, tema: &Option<V>, item: &str, (x, y, w, h): (i32, i32, i32, i32), camada: i32, z: i32, m: [f64; 4]) -> Res<()> {
        let Some(s) = self.do_tema(n, tema, "styles", item)? else { return Ok(()) };
        let Rec::Bloco(d, b) = self.recurso(&s)? else { return Ok(()) };
        if let Some(c) = b.prop("bg_color").and_then(|c| c.nums("Color")) {
            // Caixa lisa: a borda fica por dentro.
            let c8 = |c: &[f64]| [c[0], c[1], c[2], c[3]].map(|v| (v * 255.0).round() as u8);
            let (fundo, borda) = (c8(&c), b.prop("border_color").and_then(|c| c.nums("Color")).map_or([204, 204, 204, 255], |c| c8(&c)));
            let l = ["left", "top", "right", "bottom"].map(|l| b.prop(&format!("border_width_{l}")).and_then(Val::numero).unwrap_or(0.0) as i32);
            self.traco(camada, z, Box::new(move |p| {
                for j in 0..h {
                    for i in 0..w {
                        let na_borda = i < l[0] || j < l[1] || i >= w - l[2] || j >= h - l[3];
                        p.ponto(x + i, y + j, if na_borda { borda } else { fundo }, m);
                    }
                }
            }));
            return Ok(());
        }
        let Some(t) = b.prop("texture") else { return Ok(()) };
        let mut t = self.textura(&V { v: t.clone(), d })?;
        recortar(&mut t, b.prop("region_rect"));
        let k = |p: &str, l: &str| b.prop(&format!("{p}_margin_{l}")).and_then(Val::numero).unwrap_or(0.0) as i32;
        let f = ["left", "top", "right", "bottom"].map(|l| k("texture", l));
        let e = ["left", "top", "right", "bottom"].map(|l| k("expand", l));
        let eixo = ["horizontal", "vertical"].map(|a| b.prop(&format!("axis_stretch_{a}")).and_then(Val::numero).unwrap_or(0.0) as i32);
        let meio = b.prop("draw_center") != Some(&Val::Bool(false));
        let m = vezes(m, b.prop("modulate_color").and_then(|c| c.nums("Color")).map_or([1.0; 4], |c| [c[0], c[1], c[2], c[3]]));
        self.traco(camada, z, Box::new(move |p| nove(p, &t, f, eixo, meio, x - e[0], y - e[1], w + e[0] + e[2], h + e[1] + e[3], m)));
        Ok(())
    }

    /// Margens de conteúdo de um estilo; sem elas valem as da textura.
    fn margens(&mut self, n: &No, tema: &Option<V>, item: &str) -> Res<[i32; 4]> {
        let Some(s) = self.do_tema(n, tema, "styles", item)? else { return Ok([0; 4]) };
        let Rec::Bloco(_, b) = self.recurso(&s)? else { return Ok([0; 4]) };
        let k = |p: &str, l: &str| b.prop(&format!("{p}_margin_{l}")).and_then(Val::numero).filter(|v| *v >= 0.0);
        Ok(["left", "top", "right", "bottom"].map(|l| k("content", l).or(k("texture", l)).unwrap_or(0.0) as i32))
    }

    /// Texto com fonte .fnt. Alinhamento horizontal e vertical: 0 começo, 1 meio, 2 fim.
    #[allow(clippy::too_many_arguments)]
    fn escrita(&mut self, n: &No, tema: &Option<V>, (x, y, w, h): (i32, i32, i32, i32), camada: i32, z: i32, m: [f64; 4], [ah, av]: [i32; 2], qual_cor: &str) -> Res<()> {
        let s = n.texto("text").to_string();
        if s.is_empty() {
            return Ok(());
        }
        let f = self.do_tema(n, tema, "fonts", "font")?.ok_or_else(|| format!("{}: texto sem fonte", n.nome))?;
        let Rec::Arquivo(p) = self.recurso(&f)? else { return Err(format!("{}: a fonte não é .fnt", n.nome)) };
        let fonte = Fonte::abrir(&p)?;
        let tam = self.do_tema(n, tema, "font_sizes", "font_size")?.and_then(|v| v.v.numero()).unwrap_or(16.0);
        let k = (tam / fonte.tam as f64).round().max(1.0) as i32;
        let tinta = vezes(m, self.do_tema(n, tema, "colors", qual_cor)?.map_or([1.0; 4], |v| cor(Some(&v))));
        let rotulo = n.classe == "Label";
        let sombra = if rotulo { self.do_tema(n, tema, "colors", "font_shadow_color")?.map(|v| vezes(m, cor(Some(&v)))) } else { None };
        let mut desvio = |item: &str| -> Res<i32> { Ok(self.do_tema(n, tema, "constants", item)?.and_then(|v| v.v.numero()).unwrap_or(1.0) as i32) };
        let longe = if sombra.is_some() { (desvio("shadow_offset_x")?, desvio("shadow_offset_y")?) } else { (0, 0) };
        let entre = if rotulo { self.do_tema(n, tema, "constants", "line_spacing")?.and_then(|v| v.v.numero()).unwrap_or(3.0) as i32 } else { 0 };
        let avanco = |c: char| fonte.letras.get(&(c as u32)).map_or(0, |g| g.avanca * k);
        let quebra = rotulo && n.num("autowrap_mode", 0.0) > 0.0;
        let mut linhas: Vec<Vec<char>> = if quebra { super::tela::quebras(w as i64, &s, |c| avanco(c) as i64).iter().map(|l| l.chars().collect()).collect() } else { s.split('\n').map(|l| l.chars().collect()).collect() };
        let passo = fonte.linha * k + entre;
        let larg = |l: &[char]| l.iter().map(|&c| avanco(c)).sum::<i32>();
        // Sem quebra automática o rótulo nunca fica menor que o texto.
        let (w, h) = if rotulo && !quebra { (w.max(linhas.iter().map(|l| larg(l)).max().unwrap_or(0)), h.max(linhas.len() as i32 * passo - entre)) } else { (w, h) };
        if rotulo {
            // A engine só mostra as linhas que cabem inteiras.
            linhas.truncate(((h + entre) / passo).max(0) as usize);
        }
        let alto = linhas.len() as i32 * passo - entre;
        let y0 = y + match av { 1 => (h - alto) / 2, 2 => h - alto, _ => 0 };
        let mut letras: Vec<(i32, i32, [i32; 4])> = vec![];
        for (i, l) in linhas.iter().enumerate() {
            let mut cx = x + match ah { 1 => (w - larg(l)) / 2, 2 => w - larg(l), _ => 0 };
            for c in l {
                let Some(g) = fonte.letras.get(&(*c as u32)) else { continue };
                letras.push((cx + g.dx * k, y0 + i as i32 * passo + g.dy * k, g.r));
                cx += g.avanca * k;
            }
        }
        let im = fonte.im.clone();
        self.traco(camada, z, Box::new(move |p| {
            for (cor, (dx, dy)) in sombra.map(|s| (s, longe)).into_iter().chain([(tinta, (0, 0))]) {
                for &(cx, cy, r) in &letras {
                    p.textura(&Tex { im: im.clone(), r, m: [0; 4] }, [0, 0, r[2], r[3]], cx + dx, cy + dy, r[2] * k, r[3] * k, cor);
                }
            }
        }));
        Ok(())
    }
}

/// Parte cheia de um controle com valor, de 0 a 1.
fn razao(n: &No) -> f64 {
    let (a, b) = (n.num("min_value", 0.0), n.num("max_value", 100.0));
    ((n.num("value", 0.0) - a) / (b - a).max(1e-9)).clamp(0.0, 1.0)
}

/// Desce por nós que também ordenam; `true` = desenhar só o próprio nó.
fn enfileirar<'a>(n: &'a No, pos: (f64, f64), o: &mut Vec<(&'a No, (f64, f64), bool)>) {
    for f in n.filhos.iter().filter(|f| f.sim("visible", true)) {
        let q = vec2(f.p("position"), (0.0, 0.0));
        let p = (pos.0 + q.0, pos.1 + q.1);
        if f.sim("y_sort_enabled", false) && f.classe != "TileMapLayer" {
            o.push((f, p, true));
            enfileirar(f, p, o);
        } else {
            o.push((f, p, false));
        }
    }
}

fn recortar(t: &mut Tex, r: Option<&Val>) {
    if let Some(r) = r.and_then(|r| r.nums("Rect2")).filter(|r| r[2] > 0.0) {
        t.r = [t.r[0] + r[0] as i32, t.r[1] + r[1] as i32, r[2] as i32, r[3] as i32];
    }
}

/// Peça de nove partes. `f` = margens esq, topo, dir, base; eixo: 0 estica, 1 repete, 2 repete ajustando.
#[allow(clippy::too_many_arguments)]
fn nove(p: &mut Pincel, t: &Tex, f: [i32; 4], eixo: [i32; 2], meio: bool, x: i32, y: i32, w: i32, h: i32, m: [f64; 4]) {
    let (tw, th) = t.tam();
    // Posição na peça de destino → posição na textura.
    let onde = |i: i32, tam: i32, orig: i32, a: i32, b: i32, modo: i32| -> (i32, bool) {
        if i < a {
            return (i, false);
        }
        if i >= tam - b {
            return (orig - (tam - i), false);
        }
        let (vao, src) = ((tam - a - b).max(1), (orig - a - b).max(1));
        (a + if modo == 0 { (i - a) * src / vao } else { (i - a) % src }, true)
    };
    for j in 0..h {
        for i in 0..w {
            let (u, mu) = onde(i, w, tw, f[0], f[2], eixo[0]);
            let (v, mv) = onde(j, h, th, f[1], f[3], eixo[1]);
            if !(mu && mv) || meio {
                p.ponto(x + i, y + j, t.px(u, v), m);
            }
        }
    }
}

struct Letra {
    r: [i32; 4],
    dx: i32,
    dy: i32,
    avanca: i32,
}

struct Fonte {
    im: Rc<Rgba>,
    tam: i32,
    linha: i32,
    letras: HashMap<u32, Letra>,
}

impl Fonte {
    fn abrir(p: &Path) -> Res<Fonte> {
        let t = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        let mut f = Fonte { im: Rc::new(Rgba::new(1, 1)), tam: 16, linha: 16, letras: HashMap::new() };
        for l in t.lines() {
            let c = campos_do_fnt(l);
            let n = |k: &str| c.get(k).and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
            match l.split(' ').next().unwrap_or("") {
                "info" => f.tam = n("size").max(1),
                "common" => f.linha = n("lineHeight"),
                "page" => f.im = Rc::new(io::load_rgba(p.with_file_name(c.get("file").map_or("", |s| s.as_str())))?),
                "char" => {
                    f.letras.insert(n("id") as u32, Letra { r: [n("x"), n("y"), n("width"), n("height")], dx: n("xoffset"), dy: n("yoffset"), avanca: n("xadvance") });
                }
                _ => {}
            }
        }
        Ok(f)
    }
}
