//! Telas de interface: o atlas e as fontes viram um tema (`.tres`) e cada `.tela.json` vira uma cena de
//! nós de verdade (Button, GridContainer, ProgressBar, HSlider...), com os mesmos pixels do PNG.
//! Nenhuma cena leva script. As contas de posição seguem o código da 4.3: onde a engine arredonda ou
//! mede diferente do nosso desenho, a margem compensa.

use super::escrever::{cor, gravar, nome_de, nome_de_no, props, real, ret, trazer, txt, v2, Arquivo, Ativo, Props};
use pf_core::color::parse_hex;
use pf_core::{io, Rect, Res, Rgb, Sprite};
use pf_ui::Kit;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

/// Esquerda, topo, largura e altura; ou as quatro margens, na mesma ordem.
type Quatro = [i64; 4];
const LADOS: [&str; 4] = ["left", "top", "right", "bottom"];

fn num(v: &Value, k: &str) -> i64 {
    v[k].as_f64().unwrap_or(0.0).round() as i64
}
fn quebrado(v: &Value, k: &str) -> f64 {
    v[k].as_f64().unwrap_or(0.0)
}
fn tex<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn area(v: &Value) -> Quatro {
    ["x", "y", "w", "h"].map(|k| num(v, k))
}
fn margens(v: &Value) -> Quatro {
    ["esq", "topo", "dir", "base"].map(|k| num(v, k))
}
fn ret4([x, y, w, h]: Quatro) -> String {
    ret(x, y, w, h)
}
fn rgb(v: &Value, k: &str) -> Option<Rgb> {
    parse_hex(tex(v, k))
}
fn so_o_nome(arq: &str) -> String {
    Path::new(arq).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
}

// ------------------------------------------------------------------ o que a pasta tem

struct Peca {
    fatias: Option<Quatro>,
    conteudo: Quatro,
    estados: Vec<(String, Quatro)>,
}

struct Letra {
    fnt: String,
    fonte: pf_ui::Fonte,
}

/// A ficha do atlas, com os arquivos dela já ao lado do tema.
struct Folha {
    png: String,
    pecas: BTreeMap<String, Peca>,
    icones: HashMap<(String, i64), (String, Quatro)>,
    fontes: BTreeMap<String, Letra>,
    kit: Kit,
    cores: pf_ui::CoresDoTema,
}

impl Folha {
    fn ler(atlas: &Path, destino: &Path) -> Res<Folha> {
        let v = io::read_json(atlas)?;
        let ruim = |m: &str| format!("{}: {m}. Gere a interface de novo", atlas.display());
        let traz = |arq: &str| -> Res<String> {
            let nome = so_o_nome(arq);
            trazer(&atlas.with_file_name(arq), &destino.join(&nome))?;
            Ok(nome)
        };
        let png = traz(v["png"].as_str().ok_or_else(|| ruim("sem o campo png"))?)?;
        let mut pecas = BTreeMap::new();
        for i in v["itens"].as_array().into_iter().flatten() {
            let estados = i["estados"].as_array().into_iter().flatten().map(|e| (tex(e, "nome").to_string(), area(&e["area"]))).collect();
            pecas.insert(tex(i, "nome").to_string(), Peca { fatias: i["fatias"].is_object().then(|| margens(&i["fatias"])), conteudo: margens(&i["conteudo"]), estados });
        }
        let mut icones = HashMap::new();
        for i in v["icones"].as_array().into_iter().flatten() {
            icones.insert((tex(i, "nome").to_string(), num(i, "lado")), (traz(tex(i, "png"))?, area(&i["area"])));
        }
        let mut fontes = BTreeMap::new();
        for f in v["fontes"].as_array().into_iter().flatten() {
            let fonte = pf_ui::Fonte::achar(tex(f, "fonte")).ok_or_else(|| ruim("fonte desconhecida"))?;
            traz(tex(f, "png"))?;
            fontes.insert(tex(f, "nome").to_string(), Letra { fnt: traz(tex(f, "fnt"))?, fonte });
        }
        let cores: BTreeMap<String, String> = serde_json::from_value(v["cores"].clone()).unwrap_or_default();
        let kit = pf_ui::kit_com(tex(&v, "tema"), &cores)?;
        if fontes.is_empty() || kit.itens.iter().any(|i| !pecas.contains_key(&i.nome)) {
            return Err(ruim("ficha antiga, sem fontes ou peças"));
        }
        Ok(Folha { png, pecas, icones, fontes, cores: pf_ui::cores_do_tema(&kit), kit })
    }

    fn peca(&self, nome: &str, estado: &str) -> Res<(&Peca, Quatro)> {
        let p = self.pecas.get(nome).ok_or_else(|| format!("o atlas não tem a peça '{nome}'"))?;
        let e = if estado.is_empty() { p.estados.first() } else { p.estados.iter().find(|e| e.0 == estado) };
        Ok((p, e.ok_or_else(|| format!("a peça '{nome}' não tem o estado '{estado}'"))?.1))
    }

    fn fonte(&self, n: &str) -> Res<&Letra> {
        self.fontes.get(n).ok_or_else(|| format!("falta a fonte '{n}'"))
    }

    /// Peça esticável como estilo. O miolo repete em vez de esticar: pixel esticado deixa de ser quadrado.
    fn estilo(&self, a: &mut Arquivo, nome: &str, estado: &str, conteudo: Quatro, folga: i64) -> Res<String> {
        let (p, r) = self.peca(nome, estado)?;
        let png = a.ext("Texture2D", &self.png);
        Ok(caixa_de_textura(a, &png, conteudo, p.fatias.unwrap_or_default(), [folga; 4], [1, 1], ret4(r)))
    }

    /// Peça de tamanho fixo como textura.
    fn textura(&self, a: &mut Arquivo, nome: &str, estado: &str) -> Res<String> {
        let r = self.peca(nome, estado)?.1;
        Ok(recorte(a, &self.png, ret4(r)))
    }
}

#[allow(clippy::too_many_arguments)]
fn caixa_de_textura(a: &mut Arquivo, png: &str, conteudo: Quatro, fatias: Quatro, folga: Quatro, eixo: [i64; 2], regiao: String) -> String {
    let mut q: Props = LADOS.iter().zip(conteudo).map(|(l, m)| (format!("content_margin_{l}"), real(m as f64))).collect();
    q.push(("texture".into(), png.into()));
    q.extend(LADOS.iter().zip(fatias).filter(|x| x.1 != 0).map(|(l, m)| (format!("texture_margin_{l}"), real(m as f64))));
    q.extend(LADOS.iter().zip(folga).filter(|x| x.1 != 0).map(|(l, m)| (format!("expand_margin_{l}"), real(m as f64))));
    q.extend(["horizontal", "vertical"].iter().zip(eixo).filter(|x| x.1 != 0).map(|(e, m)| (format!("axis_stretch_{e}"), m.to_string())));
    q.push(("region_rect".into(), regiao));
    a.sub("StyleBoxTexture", &q)
}

fn recorte(a: &mut Arquivo, png: &str, regiao: String) -> String {
    let e = a.ext("Texture2D", png);
    a.sub("AtlasTexture", &props(&[("atlas", e), ("region", regiao)]))
}

/// Desenhos que não moram no atlas: enchimento do tamanho de cada medidor, fila de corações, anel de foco.
/// Vão todos para uma folha só. Até ela fechar, o lugar de cada um é uma marca no texto da cena.
struct Extras<'a> {
    kit: &'a Kit,
    png: String,
    l: RefCell<Vec<(String, Sprite)>>,
}

impl Extras<'_> {
    fn por(&self, chave: String, faz: impl FnOnce(&Kit) -> Sprite) -> String {
        let marca = format!("<<{chave}>>");
        let mut l = self.l.borrow_mut();
        if !l.iter().any(|x| x.0 == chave) {
            l.push((chave, faz(self.kit)));
        }
        marca
    }

    /// Do mais alto ao mais baixo, com 1 px livre entre vizinhos.
    fn folha(&self) -> (Sprite, HashMap<String, Quatro>) {
        let l = self.l.borrow();
        let larg = l.iter().map(|x| x.1.w as i64 + 2).max().unwrap_or(0).max(256);
        let mut ordem: Vec<&(String, Sprite)> = l.iter().collect();
        ordem.sort_by_key(|x| (std::cmp::Reverse(x.1.h), x.0.clone()));
        let (mut x, mut y, mut alto) = (1, 1, 0);
        let mut onde = HashMap::new();
        for (n, s) in &ordem {
            if x + s.w as i64 + 1 > larg {
                (x, y, alto) = (1, y + alto + 1, 0);
            }
            onde.insert(n.clone(), [x, y, s.w as i64, s.h as i64]);
            x += s.w as i64 + 1;
            alto = alto.max(s.h as i64);
        }
        let mut f = Sprite::new(larg as usize, (y + alto + 1) as usize);
        for (n, s) in ordem {
            f.blit(s, onde[n][0] as i32, onde[n][1] as i32);
        }
        (f, onde)
    }
}

/// Troca as marcas `<<chave>>` pelo lugar de cada desenho na folha pronta.
fn fechar(t: &str, onde: &HashMap<String, Quatro>) -> Res<String> {
    let mut partes = t.split("<<");
    let mut o = partes.next().unwrap_or("").to_string();
    for p in partes {
        let (chave, resto) = p.split_once(">>").ok_or("marca aberta na cena")?;
        o += &ret4(*onde.get(chave).ok_or_else(|| format!("'{chave}' não foi desenhado"))?);
        o += resto;
    }
    Ok(o)
}

// ------------------------------------------------------------------ tema

/// Variação de texto de uma fonte: "media_contorno" → "TextoMediaContorno".
fn variacao(fonte: &str) -> String {
    format!("Texto{}", nome_de_no(fonte))
}

/// Peças esticáveis que já entram no tema com outro papel; as demais viram variações de Panel.
const NAO_E_JANELA: &[&str] = &["botao", "slot", "aba", "realce", "barra_vida", "barra_mana", "barra_vigor", "barra_xp", "barra_chefe", "rolagem_puxador", "deslizante_trilho", "deslizante_cheio"];

/// Espaço depois da última letra: a engine o conta ao centrar, o nosso desenho não. O da letra de cartaz é maior.
const VAO: i64 = 1;

struct Tema<'a> {
    a: Arquivo,
    p: Props,
    f: &'a Folha,
}

impl Tema<'_> {
    fn poe(&mut self, tipo: &str, item: &str, v: impl Into<String>) {
        self.p.push((format!("{tipo}/{item}"), v.into()));
    }

    fn cores(&mut self, tipo: &str, l: &[(&str, Rgb)]) {
        l.iter().for_each(|(k, c)| self.poe(tipo, &format!("colors/{k}"), cor(*c)));
    }

    fn letra(&mut self, tipo: &str, fonte: &str) -> Res<()> {
        let l = self.f.fonte(fonte)?;
        let e = self.a.ext("FontFile", &l.fnt);
        self.poe(tipo, "font_sizes/font_size", l.fonte.linha().to_string());
        self.poe(tipo, "fonts/font", e);
        Ok(())
    }

    fn estilo(&mut self, tipo: &str, item: &str, peca: &str, estado: &str, conteudo: Quatro) -> Res<()> {
        let e = self.f.estilo(&mut self.a, peca, estado, conteudo, 0)?;
        self.poe(tipo, &format!("styles/{item}"), e);
        Ok(())
    }

    /// O foco é desenhado por cima do controle: só os cantos, para o estado de baixo continuar à vista.
    fn foco(&mut self, tipo: &str, folga: i64) -> Res<()> {
        let e = self.f.estilo(&mut self.a, "realce", "", [0; 4], folga)?;
        self.poe(tipo, "styles/focus", e);
        Ok(())
    }

    fn vazio(&mut self, tipo: &str, itens: &[&str]) {
        let e = self.a.sub("StyleBoxEmpty", &vec![]);
        itens.iter().for_each(|i| self.poe(tipo, &format!("styles/{i}"), e.clone()));
    }

    fn icone(&mut self, tipo: &str, item: &str, peca: &str, estado: &str) -> Res<()> {
        let t = self.f.textura(&mut self.a, peca, estado)?;
        self.poe(tipo, &format!("icons/{item}"), t);
        Ok(())
    }

    /// Botão e quem se comporta como ele: normal, mouse em cima, apertado, desativado.
    fn botao(&mut self, tipo: &str, base: &str, peca: &str, estados: [&str; 4], letras: [Rgb; 4], margem: Quatro) -> Res<()> {
        if !base.is_empty() {
            self.poe(tipo, "base_type", nome_de(base));
        }
        let [n, em_cima, apertado, desativado] = letras;
        self.cores(tipo, &[("font_color", n), ("font_disabled_color", desativado), ("font_focus_color", n), ("font_hover_color", em_cima), ("font_hover_pressed_color", apertado), ("font_pressed_color", apertado)]);
        for (item, k) in [("disabled", 3), ("hover", 1), ("hover_pressed", 2), ("normal", 0), ("pressed", 2)] {
            // Apertado, o botão desce 3 px e a letra vai junto.
            let [e, t, d, b] = margem;
            let m = if estados[k] == "pressionado" { [e, t + 3, d, b - 3] } else { margem };
            self.estilo(tipo, item, peca, estados[k], m)?;
        }
        self.foco(tipo, if peca == "botao" { 2 } else { 0 })
    }
}

/// Tema para o jogo inteiro: posto no `theme` do nó de cima, todo Button, Label, Panel... já sai pronto.
fn tema(f: &Folha, extras: &Extras) -> Res<String> {
    let mut t = Tema { a: Arquivo::default(), p: vec![], f };
    let c = &f.cores;
    let peq = f.fonte("pequena")?;
    let e = t.a.ext("FontFile", &peq.fnt);
    t.p.extend(props(&[("default_font", e), ("default_font_size", peq.fonte.linha().to_string())]));

    // Botões. O espaço a menos à direita centra a letra como no desenho.
    let letras = [c.botao[0], c.botao[1], c.botao[2], c.botao[3]];
    let estados = ["normal", "foco", "pressionado", "desativado"];
    t.botao("Button", "", "botao", estados, letras, [8, 2, 8 - VAO, 8])?;
    t.poe("BotaoMedia", "base_type", nome_de("Button"));
    t.letra("BotaoMedia", "media")?;
    t.botao("Casa", "Button", "slot", ["ocupado", "selecionado", "selecionado", "bloqueado"], letras, [3; 4])?;
    t.botao("CasaVazia", "Button", "slot", ["vazio", "selecionado", "selecionado", "bloqueado"], letras, [3; 4])?;
    t.botao("Aba", "Button", "aba", ["inativa", "inativa", "ativa", "inativa"], [c.aba[1], c.aba[0], c.aba[0], c.aba[1]], [4, 3, 4 - VAO, 0])?;
    for (tipo, l) in [
        ("CheckBox", [("checked", "caixa", "marcada"), ("radio_checked", "opcao", "marcada"), ("radio_unchecked", "opcao", "vazia"), ("unchecked", "caixa", "vazia")].as_slice()),
        ("CheckButton", &[("checked", "chave", "ligada"), ("unchecked", "chave", "desligada")]),
    ] {
        t.cores(tipo, &[("font_color", c.texto), ("font_disabled_color", c.apagado), ("font_focus_color", c.titulo), ("font_hover_color", c.titulo), ("font_hover_pressed_color", c.titulo), ("font_pressed_color", c.texto)]);
        t.poe(tipo, "constants/h_separation", "5");
        for (item, peca, estado) in l {
            t.icone(tipo, item, peca, estado)?;
            t.icone(tipo, &format!("{item}_disabled"), peca, estado)?;
        }
        t.vazio(tipo, &["disabled", "hover", "hover_pressed", "normal", "pressed"]);
        t.foco(tipo, 2)?;
    }
    t.poe("OptionButton", "constants/arrow_margin", "8");
    t.icone("OptionButton", "arrow", "seta", "baixa")?;

    // Texto.
    t.cores("Label", &[("font_color", c.texto)]);
    t.poe("Label", "constants/line_spacing", "0");
    for (n, l) in &f.fontes {
        let v = variacao(n);
        t.poe(&v, "base_type", nome_de("Label"));
        // Cartaz já vem pintado: a cor do rótulo só pode ser branca.
        t.cores(&v, &[("font_color", if l.fonte.cartaz() { [255; 3] } else { c.texto })]);
        t.letra(&v, n)?;
    }
    t.cores("RichTextLabel", &[("default_color", c.texto)]);
    t.poe("RichTextLabel", "constants/line_separation", "0");
    t.vazio("RichTextLabel", &["focus", "normal"]);
    t.cores("LineEdit", &[("caret_color", c.titulo), ("font_color", c.claro), ("font_placeholder_color", c.fio), ("font_uneditable_color", c.fio)]);
    t.estilo("LineEdit", "normal", "recuo", "", [5, 4, 5, 4])?;
    t.estilo("LineEdit", "read_only", "recuo", "", [5, 4, 5, 4])?;
    t.foco("LineEdit", 2)?;

    // Janelas: cada peça esticável vira uma variação de Panel, que também vale em PanelContainer.
    for (tipo, peca) in [("Panel", "painel"), ("PanelContainer", "painel"), ("PopupPanel", "painel_fino"), ("TabContainer", "painel"), ("TooltipPanel", "dica")] {
        t.estilo(tipo, "panel", peca, "", f.peca(peca, "")?.0.conteudo)?;
    }
    t.poe("TooltipPanel", "base_type", nome_de("PopupPanel"));
    t.poe("TooltipLabel", "base_type", nome_de("Label"));
    t.cores("TooltipLabel", &[("font_color", c.dica)]);
    for (n, p) in f.pecas.iter().filter(|(n, p)| p.fatias.is_some() && !NAO_E_JANELA.contains(&n.as_str())) {
        for (i, (estado, _)) in p.estados.iter().enumerate() {
            let v = janela(n, if i == 0 { "" } else { estado });
            t.poe(&v, "base_type", nome_de("Panel"));
            t.estilo(&v, "panel", n, estado, p.conteudo)?;
        }
    }
    for tipo in ["TabBar", "TabContainer"] {
        t.cores(tipo, &[("font_disabled_color", c.aba[1]), ("font_hovered_color", c.aba[0]), ("font_selected_color", c.aba[0]), ("font_unselected_color", c.aba[1])]);
        for (item, estado) in [("tab_disabled", "inativa"), ("tab_hovered", "inativa"), ("tab_selected", "ativa"), ("tab_unselected", "inativa")] {
            t.estilo(tipo, item, "aba", estado, [10, 4, 10 - VAO, 2])?;
        }
        t.vazio(tipo, &["tab_focus"]);
    }
    t.cores("PopupMenu", &[("font_color", c.texto), ("font_disabled_color", c.apagado), ("font_hover_color", c.botao[2])]);
    t.poe("PopupMenu", "constants/v_separation", "4");
    t.estilo("PopupMenu", "hover", "linha_lista", "foco", [4, 1, 4, 1])?;
    t.estilo("PopupMenu", "panel", "painel_fino", "", [6; 4])?;
    t.cores("ItemList", &[("font_color", c.claro), ("font_hovered_color", c.claro), ("font_selected_color", c.botao[2])]);
    t.estilo("ItemList", "panel", "recuo", "", [4; 4])?;
    for item in ["hovered", "selected", "selected_focus"] {
        t.estilo("ItemList", item, "linha_lista", if item == "hovered" { "" } else { "foco" }, [4, 1, 4, 1])?;
    }
    t.vazio("ItemList", &["cursor", "cursor_unfocused", "focus"]);

    // Medidores e controles que correm.
    for (tipo, peca) in [("ProgressBar", "barra_vida"), ("BarraMana", "barra_mana"), ("BarraVigor", "barra_vigor"), ("BarraXp", "barra_xp")] {
        if tipo != "ProgressBar" {
            t.poe(tipo, "base_type", nome_de("ProgressBar"));
        }
        let (png, r) = (t.a.ext("Texture2D", &f.png), f.peca(peca, "")?.1);
        let e = enchimento(&mut t.a, &png, f.peca("barra_trilho", "")?.0.conteudo, ret4(r));
        t.poe(tipo, "styles/fill", e);
    }
    t.estilo("ProgressBar", "background", "barra_trilho", "", [4, 3, 4, 3])?;
    let png = t.a.ext("Texture2D", &extras.png);
    let ouro = caixa_de_textura(&mut t.a, &png, [0; 4], [2, 0, 0, 0], [0; 4], [1, 0], extras.por("percorrido".into(), pf_ui::percorrido));
    t.icone("HSlider", "grabber", "deslizante_puxador", "normal")?;
    t.icone("HSlider", "grabber_disabled", "deslizante_puxador", "normal")?;
    t.icone("HSlider", "grabber_highlight", "deslizante_puxador", "foco")?;
    t.poe("HSlider", "styles/grabber_area", ouro.clone());
    t.poe("HSlider", "styles/grabber_area_highlight", ouro);
    // O trilho tem a altura das margens somadas.
    t.estilo("HSlider", "slider", "deslizante_trilho", "", [0, 4, 0, 3])?;
    for (item, peca, m) in [("grabber", "rolagem_puxador", [4, 8, 5, 9]), ("grabber_highlight", "rolagem_puxador", [4, 8, 5, 9]), ("grabber_pressed", "rolagem_puxador", [4, 8, 5, 9]), ("scroll", "rolagem_trilho", [4, 0, 5, 0]), ("scroll_focus", "rolagem_trilho", [4, 0, 5, 0])] {
        t.estilo("VScrollBar", item, peca, "", m)?;
    }
    t.estilo("HSeparator", "separator", "divisoria", "", [16, 3, 16, 4])?;
    t.poe("HSeparator", "constants/separation", "9");
    // Como a Godot grava: chaves em ordem alfabética, as soltas antes.
    t.p.sort_by(|x, y| (x.0.contains('/'), &x.0).cmp(&(y.0.contains('/'), &y.0)));
    Ok(t.a.tres("Theme", &t.p))
}

/// Nome da variação de Panel de uma peça: "painel_fino" → "PainelFino", "linha_lista" em foco → "LinhaListaFoco".
fn janela(peca: &str, estado: &str) -> String {
    nome_de_no(&if estado.is_empty() { peca.to_string() } else { format!("{peca}_{estado}") })
}

/// Enchimento de medidor: entra no trilho pela margem `m`, repete para o lado e guarda a frente do líquido.
fn enchimento(a: &mut Arquivo, png: &str, m: Quatro, regiao: String) -> String {
    caixa_de_textura(a, png, [m[0], 0, m[2], 0], [1, 0, 1, 0], m.map(|v| -v), [1, 0], regiao)
}

// ------------------------------------------------------------------ cena

/// Retângulo de um nó dentro do pai e o lado a que ele se prende: 0 começo, 1 meio, 2 fim.
#[derive(Clone, Copy)]
struct Lugar {
    r: Quatro,
    pai: (i64, i64),
    presa: (usize, usize),
}

impl Lugar {
    fn em(r: Quatro) -> Lugar {
        Lugar { r, pai: (0, 0), presa: (0, 0) }
    }

    /// Lugar de um nó da tela. Janela solta no meio, sem âncora escrita, se prende ao centro.
    fn do_no(n: &Value, pai: (i64, i64), solta: bool) -> Lugar {
        let r = area(n);
        let a = tex(n, "ancora");
        let centro = |de: i64, t: i64, todo: i64| (solta && a.is_empty() && (2 * de + t - todo).abs() <= 2) as usize;
        let x = if a.ends_with("esquerda") { 0 } else if a.ends_with("direita") { 2 } else if a.is_empty() { centro(r[0], r[2], pai.0) } else { 1 };
        let y = if a.starts_with("topo") { 0 } else if a.starts_with("base") { 2 } else if a.is_empty() { centro(r[1], r[3], pai.1) } else { 1 };
        Lugar { r, pai, presa: (x, y) }
    }

    fn props(self) -> Props {
        let [x, y, w, h] = self.r;
        let (ax, ay) = self.presa;
        let base = |a: usize, t: i64| a as f64 * 0.5 * t as f64;
        let (bx, by) = (base(ax, self.pai.0), base(ay, self.pai.1));
        let solto = (ax, ay) == (0, 0);
        let mut p = props(&[("layout_mode", if solto { "0" } else { "1" }.into())]);
        if !solto {
            p.push(("anchors_preset".into(), [[0, 5, 1], [4, 8, 6], [2, 7, 3]][ay][ax].to_string()));
        }
        p.extend(LADOS.iter().zip([ax, ay, ax, ay]).filter(|x| x.1 != 0).map(|(k, a)| (format!("anchor_{k}"), real(a as f64 * 0.5))));
        let o = [x as f64 - bx, y as f64 - by, (x + w) as f64 - bx, (y + h) as f64 - by];
        p.extend(LADOS.iter().zip(o).filter(|x| x.1 != 0.0).map(|(k, v)| (format!("offset_{k}"), real(v))));
        p.extend(["horizontal", "vertical"].iter().zip([ax, ay]).filter(|x| x.1 != 0).map(|(k, a)| (format!("grow_{k}"), if a == 1 { "2" } else { "0" }.to_string())));
        p
    }
}

/// Texto numa caixa. `cx` e `cy`: 0 começo, 1 meio, 2 fim.
#[derive(Clone, Copy, Default)]
struct Escrita<'a> {
    texto: &'a str,
    fonte: &'a str,
    cor: Option<Rgb>,
    sombra: Option<Rgb>,
    cx: i64,
    cy: i64,
    quebra: bool,
}

struct Cena<'a> {
    a: Arquivo,
    f: &'a Folha,
    extras: &'a Extras<'a>,
    /// Nomes já usados: cada nó da tela tem o seu, para o jogo achar por %Nome.
    nomes: HashSet<String>,
    /// Pasta da tela e pasta da cena, para as imagens soltas.
    origem: &'a Path,
    destino: &'a Path,
}

fn unico() -> Props {
    props(&[("unique_name_in_owner", "true".into())])
}

/// Quem só enfeita não pode comer o clique.
fn passa() -> (String, String) {
    ("mouse_filter".into(), "2".into())
}

/// Onde a engine quebra o texto numa caixa de `larg` px. Ela conta o espaço depois da palavra e também
/// quebra depois de hífen e barra.
pub(super) fn quebras(larg: i64, texto: &str, avanco: impl Fn(char) -> i64) -> Vec<String> {
    let c: Vec<char> = texto.chars().collect();
    let mut o = vec![];
    let (mut inicio, mut ultima, mut w) = (0, None, 0);
    let mut i = 0;
    while i < c.len() {
        if c[i] == '\n' {
            o.push(c[inicio..i].iter().collect::<String>().trim().to_string());
            (inicio, ultima, w) = (i + 1, None, 0);
        } else if let Some(u) = ultima.filter(|_| w + avanco(c[i]) > larg) {
            o.push(c[inicio..=u].iter().collect::<String>().trim().to_string());
            i = u;
            (inicio, ultima, w) = (u + 1, None, 0);
        } else {
            if c[i] == ' ' || (matches!(c[i], '-' | '/' | '–' | '—') && c.get(i + 1).is_some_and(|p| p.is_alphabetic())) {
                ultima = Some(i);
            }
            w += avanco(c[i]);
        }
        i += 1;
    }
    o.push(c[inicio..].iter().collect::<String>().trim().to_string());
    o
}

impl Cena<'_> {
    fn nome(&mut self, n: &str) -> String {
        let base = nome_de_no(n);
        let mut o = base.clone();
        let mut k = 2;
        while !self.nomes.insert(o.clone()) {
            o = format!("{base}{k}");
            k += 1;
        }
        o
    }

    /// Desenho da folha de extras como textura.
    fn extra(&mut self, regiao: String) -> String {
        recorte(&mut self.a, &self.extras.png, regiao)
    }

    fn icone(&mut self, nome: &str, lado: i64) -> Res<(String, Quatro)> {
        let (png, r) = self.f.icones.get(&(nome.to_string(), lado)).ok_or_else(|| format!("a ficha do atlas não tem o ícone '{nome}' em {lado} px"))?;
        Ok((recorte(&mut self.a, png, ret4(*r)), *r))
    }

    fn escrever(&mut self, nome: &str, pai: &str, mut p: Props, l: Lugar, e: Escrita) -> Res<()> {
        let f = self.f.fonte(e.fonte)?.fonte;
        let [x, y, w, h] = l.r;
        let vao = f.vao() as i64;
        let mut texto = e.texto.to_string();
        let (mut x, mut w) = (x, if e.cx > 0 { w + vao } else { w });
        if e.quebra {
            // A caixa que faz a engine quebrar onde o desenho quebrou; se não houver, as quebras vão escritas.
            let quer = pf_ui::quebrar(f, e.texto, l.r[2] as i32);
            let avanco = |c: char| if c == '\n' { 0 } else { (pf_ui::largura(f, &format!("{c}{c}")) - pf_ui::largura(f, &c.to_string())) as i64 };
            let achada = (0..=avanco(' ')).map(|d| (d, l.r[2] + vao + if e.cx == 1 { 2 * d } else { d })).find(|&(_, larg)| quebras(larg, e.texto, avanco) == quer);
            (x, w) = match achada {
                Some((d, larg)) => (if e.cx > 0 { x - d } else { x }, larg),
                None => { texto = quer.join("\n"); (x, l.r[2] + vao) }
            };
        }
        // Rótulo mais baixo que o texto some na engine: ele cresce em volta do mesmo lugar.
        let linhas = if e.quebra { pf_ui::quebrar(f, e.texto, l.r[2] as i32).len() } else { texto.split('\n').count() } as i64;
        let alto = linhas * f.linha() as i64;
        let (y, h, cy) = if h < alto { (y + [0, (h - alto) / 2, h - alto][e.cy as usize], alto, 0) } else { (y, h, e.cy) };
        p.extend(Lugar { r: [x, y, w, h], ..l }.props());
        if e.fonte != "pequena" {
            p.push(("theme_type_variation".into(), nome_de(&variacao(e.fonte))));
        }
        for (k, c) in [("font_color", e.cor), ("font_shadow_color", e.sombra)] {
            if let Some(c) = c {
                p.push((format!("theme_override_colors/{k}"), cor(c)));
            }
        }
        p.push(("text".into(), txt(&texto)));
        for (k, v) in [("horizontal_alignment", e.cx), ("vertical_alignment", cy), ("autowrap_mode", if e.quebra { 2 } else { 0 })] {
            if v != 0 {
                p.push((k.into(), v.to_string()));
            }
        }
        self.a.no(nome, "Label", Some(pai), &p);
        Ok(())
    }

    /// Peça do atlas parada: estica com as bordas inteiras, ou sai no tamanho dela.
    fn peca(&mut self, nome: &str, pai: &str, mut p: Props, l: Lugar, peca: &str, estado: &str) -> Res<()> {
        let (fatias, r) = { let (p, r) = self.f.peca(peca, estado)?; (p.fatias, r) };
        p.extend(l.props());
        let Some(m) = fatias else {
            let t = self.f.textura(&mut self.a, peca, estado)?;
            p.extend([passa(), ("texture".into(), t)]);
            self.a.no(nome, "TextureRect", Some(pai), &p);
            return Ok(());
        };
        let e = self.a.ext("Texture2D", &self.f.png);
        p.extend(props(&[("texture", e), ("region_rect", ret4(r))]));
        p.extend(LADOS.iter().zip(m).filter(|x| x.1 != 0).map(|(k, v)| (format!("patch_margin_{k}"), v.to_string())));
        p.extend(props(&[("axis_stretch_horizontal", "1".into()), ("axis_stretch_vertical", "1".into())]));
        self.a.no(nome, "NinePatchRect", Some(pai), &p);
        Ok(())
    }

    /// Textura parada, no tamanho dela, no meio de uma casa.
    fn no_meio(&mut self, nome: &str, pai: &str, (w, h): (i64, i64), t: String, r: Quatro) {
        let mut q = Lugar::em([(w - r[2]) / 2, (h - r[3]) / 2, r[2], r[3]]).props();
        q.extend([passa(), ("texture".into(), t)]);
        self.a.no(nome, "TextureRect", Some(pai), &q);
    }

    /// Casa de item: um botão que se escolhe, com o que houver dentro.
    #[allow(clippy::too_many_arguments)]
    fn casa(&mut self, nome: &str, pai: &str, mut p: Props, (w, h): (i64, i64), item: &Value, estado: &str, grupo: Option<&str>) -> Res<()> {
        let icone = item["item"].as_str().or(item["icone"].as_str()).unwrap_or("");
        p.push(("theme_type_variation".into(), nome_de(if icone.is_empty() { "CasaVazia" } else { "Casa" })));
        if estado == "bloqueado" {
            p.push(("disabled".into(), "true".into()));
        }
        p.push(("toggle_mode".into(), "true".into()));
        if estado == "selecionado" {
            p.push(("button_pressed".into(), "true".into()));
        }
        p.extend(grupo.map(|g| ("button_group".to_string(), g.to_string())));
        if !icone.is_empty() {
            p.push(("metadata/item".into(), txt(icone)));
        }
        self.a.no(nome, "Button", Some(pai), &p);
        let eu = format!("{pai}/{nome}").trim_start_matches("./").to_string();
        // Cadeado na casa trancada, marca na vaga.
        if let Some(s) = match estado { "bloqueado" => Some("cadeado"), "vazio" => Some("marca_vazio"), _ => None } {
            let n = if w.min(h) >= 40 { format!("{s}_grande") } else { s.to_string() };
            let r = self.f.peca(&n, "")?.1;
            let t = self.f.textura(&mut self.a, &n, "")?;
            self.no_meio("Marca", &eu, (w, h), t, r);
        }
        if !icone.is_empty() && estado != "bloqueado" {
            let (t, r) = self.icone(icone, pf_ui::lado_do_icone(w as i32) as i64)?;
            self.no_meio("Icone", &eu, (w, h), t, r);
        }
        let recarga = quebrado(item, "recarga");
        if recarga > 0.0 {
            // Escurece de cima para baixo o que falta recarregar.
            let cheio = self.a.sub("StyleBoxFlat", &props(&[("bg_color", "Color(0, 0, 0, 0.58)".into()), ("border_width_bottom", "1".into()), ("border_color", cor(self.f.cores.fio)), ("anti_aliasing", "false".into())]));
            let nada = self.a.sub("StyleBoxEmpty", &vec![]);
            let mut q = Lugar::em([3, 3, w - 6, h - 6]).props();
            q.push(passa());
            q.extend(props(&[("theme_override_styles/background", nada), ("theme_override_styles/fill", cheio), ("max_value", "1.0".into()), ("step", "0.01".into()), ("value", real(recarga)), ("fill_mode", "2".into()), ("show_percentage", "false".into())]));
            self.a.no("Recarga", "ProgressBar", Some(&eu), &q);
        }
        let fonte = if w >= 56 { "media_contorno" } else { "pequena_contorno" };
        let f = self.f.fonte(fonte)?.fonte;
        let (linha, acima, letra) = (f.linha() as i64, f.sobra().0 as i64, f.altura() as i64);
        let q = num(item, "quantidade");
        if q > 1 {
            let r = [2, h - 4 - letra - acima, w - 5, linha];
            self.escrever("Quantidade", &eu, vec![], Lugar::em(r), Escrita { texto: &q.to_string(), fonte, cor: Some(self.f.cores.claro), cx: 2, ..Default::default() })?;
        }
        if !tex(item, "tecla").is_empty() {
            let r = [4, 4 - acima, w - 8, linha];
            self.escrever("Tecla", &eu, vec![], Lugar::em(r), Escrita { texto: tex(item, "tecla"), fonte, cor: Some(self.f.cores.tecla), ..Default::default() })?;
        }
        Ok(())
    }

    /// O que faz de um ProgressBar um medidor do tamanho pedido.
    #[allow(clippy::too_many_arguments)]
    fn medidor(&mut self, tipo: &str, (w, h): (i64, i64), m: Quatro, rastro: bool, fundo: String, [valor, maximo]: [f64; 2], passo: &str) -> Props {
        let r = self.extras.por(format!("{tipo}_{w}x{h}{}", if rastro { "_rastro" } else { "" }), |k| pf_ui::enchimento(k, tipo, w as i32, h as i32, rastro));
        let png = self.a.ext("Texture2D", &self.extras.png);
        let cheio = enchimento(&mut self.a, &png, m, r);
        props(&[("theme_override_styles/background", fundo), ("theme_override_styles/fill", cheio), ("max_value", real(maximo)), ("step", passo.into()), ("value", real(valor)), ("show_percentage", "false".into())])
    }

    /// Medidor: o jogo só muda `value`. O rastro do dano é outro medidor, atrás do primeiro.
    fn barra(&mut self, n: &Value, nome: &str, pai: &str, eu: &str, l: Lugar) -> Res<()> {
        let [_, _, w, h] = l.r;
        let tipo = if tex(n, "estilo").is_empty() { "vida" } else { tex(n, "estilo") };
        let trilho = if tipo == "chefe" { "chefe_trilho" } else { "barra_trilho" };
        let m = self.f.peca(trilho, "")?.0.conteudo;
        let (valor, maximo, dano) = (quebrado(n, "valor"), quebrado(n, "maximo"), quebrado(n, "dano"));
        let passo = if valor.fract() == 0.0 && dano.fract() == 0.0 { "1.0" } else { "0.01" };
        let fundo = self.f.estilo(&mut self.a, trilho, "", m, 0)?;
        // Com rastro, o trilho é do medidor de trás.
        let da_frente = if dano > 0.0 { self.a.sub("StyleBoxEmpty", &vec![]) } else { fundo.clone() };
        let mut p = unico();
        p.extend(l.props());
        p.push(passa());
        p.extend(self.medidor(tipo, (w, h), m, false, da_frente, [valor, maximo], passo));
        self.a.no(nome, "ProgressBar", Some(pai), &p);
        if dano > 0.0 {
            let mut q = props(&[("show_behind_parent", "true".into())]);
            q.extend(Lugar::em([0, 0, w, h]).props());
            q.push(passa());
            q.extend(self.medidor(tipo, (w, h), m, true, fundo, [(valor + dano).min(maximo), maximo], passo));
            self.a.no("Rastro", "ProgressBar", Some(eu), &q);
        }
        if !tex(n, "rotulo").is_empty() {
            let folga = if tipo == "chefe" { 26 } else { 4 };
            let fonte = if tex(n, "fonte") == "media" { "media_contorno" } else { "pequena_contorno" };
            self.escrever("Rotulo", eu, vec![], Lugar::em([folga, 0, w - 2 * folga, h]), Escrita { texto: tex(n, "rotulo"), fonte, cor: rgb(n, "rgb"), cx: 1, cy: 1, ..Default::default() })?;
        }
        Ok(())
    }

    fn grade(&mut self, n: &Value, nome: &str, pai: &str, eu: &str, l: Lugar) -> Res<()> {
        let (colunas, linhas, lado, vao) = (num(n, "colunas").max(1), num(n, "linhas").max(1), num(n, "lado"), num(n, "espaco").to_string());
        let mut p = unico();
        p.extend(l.props());
        p.extend(props(&[("theme_override_constants/h_separation", vao.clone()), ("theme_override_constants/v_separation", vao), ("columns", colunas.to_string())]));
        self.a.no(nome, "GridContainer", Some(pai), &p);
        // Um grupo por grade: escolher uma casa solta a outra, sem script.
        let g = self.grupo(nome);
        let trancada = |i: i64| n["trancados"].as_array().is_some_and(|l| l.iter().any(|v| v.as_i64() == Some(i)));
        for i in 0..colunas * linhas {
            let item = &n["itens"][i as usize];
            let e = if trancada(i) { "bloqueado" } else if n["selecionado"].as_i64() == Some(i) { "selecionado" } else if tex(item, "item").is_empty() { "vazio" } else { "ocupado" };
            let q = props(&[("custom_minimum_size", v2(lado as f64, lado as f64)), ("layout_mode", "2".into())]);
            self.casa(&format!("Casa{}", i + 1), eu, q, (lado, lado), item, e, Some(&g))?;
        }
        Ok(())
    }

    fn grupo(&mut self, nome: &str) -> String {
        self.a.sub("ButtonGroup", &props(&[("resource_local_to_scene", "true".into()), ("resource_name", txt(nome))]))
    }

    fn no(&mut self, n: &Value, pai: &str, tam_pai: (i64, i64)) -> Res<()> {
        let nome = self.nome(tex(n, "nome"));
        let eu = format!("{pai}/{nome}").trim_start_matches("./").to_string();
        let l = Lugar::do_no(n, tam_pai, pai == ".");
        self.no_com(n, &nome, pai, &eu, l).map_err(|e| if e.starts_with("nó '") { e } else { format!("nó '{}': {e}", tex(n, "nome")) })
    }

    fn no_com(&mut self, n: &Value, nome: &str, pai: &str, eu: &str, l: Lugar) -> Res<()> {
        let [x, y, w, h] = l.r;
        let estado = tex(n, "estado");
        let texto = tex(n, "texto").replace("\\n", "\n");
        let mut p = unico();
        match tex(n, "tipo") {
            "grupo" => {
                let peca = tex(n, "peca");
                if peca.is_empty() {
                    p.extend(l.props());
                    p.push(passa());
                    self.a.no(nome, "Control", Some(pai), &p);
                } else if self.f.peca(peca, estado)?.0.fatias.is_some() && !NAO_E_JANELA.contains(&peca) {
                    let primeiro = self.f.pecas[peca].estados.first().is_some_and(|e| e.0 == estado);
                    p.extend(l.props());
                    p.push(("theme_type_variation".into(), nome_de(&janela(peca, if primeiro { "" } else { estado }))));
                    self.a.no(nome, "Panel", Some(pai), &p);
                } else {
                    self.peca(nome, pai, p, l, peca, estado)?;
                }
                for f in n["filhos"].as_array().into_iter().flatten() {
                    self.no(f, eu, (w, h))?;
                }
            }
            "peca" => self.peca(nome, pai, vec![], l, tex(n, "peca"), estado)?,
            "texto" => {
                let f = if tex(n, "fonte").is_empty() { "pequena" } else { tex(n, "fonte") };
                let onde = |v: &str| match v { "centro" | "meio" => 1, "direita" | "base" => 2, _ => 0 };
                let cartaz = pf_ui::Fonte::achar(f).is_some_and(|f| f.cartaz());
                let contorno = tex(n, "efeito") == "contorno";
                let fonte = if cartaz && ["ruim", "vida"].contains(&tex(n, "cor")) { format!("{f}_ruim") } else if contorno && !cartaz { format!("{f}_contorno") } else { f.to_string() };
                let e = Escrita {
                    texto: &texto,
                    fonte: &fonte,
                    cor: rgb(n, "rgb").filter(|_| !cartaz),
                    sombra: rgb(n, "rgb_sombra").filter(|_| !cartaz && !contorno),
                    cx: onde(tex(n, "alinha")),
                    cy: if cartaz { 0 } else { onde(tex(n, "vertical")) },
                    quebra: n["quebra"] == true,
                };
                self.escrever(nome, pai, p, l, e)?;
            }
            "botao" => {
                p.extend(l.props());
                if tex(n, "fonte") == "media" {
                    p.push(("theme_type_variation".into(), nome_de("BotaoMedia")));
                }
                match estado {
                    "desativado" => p.push(("disabled".into(), "true".into())),
                    "pressionado" => p.extend(props(&[("toggle_mode", "true".into()), ("button_pressed", "true".into())])),
                    _ => {}
                }
                p.push(("text".into(), txt(&texto)));
                self.a.no(nome, "Button", Some(pai), &p);
            }
            "slot" => {
                let e = if !estado.is_empty() { estado } else if tex(n, "icone").is_empty() { "vazio" } else { "ocupado" };
                p.extend(l.props());
                self.casa(nome, pai, p, (w, h), n, e, None)?;
            }
            "grade" => self.grade(n, nome, pai, eu, l)?,
            "barra" => self.barra(n, nome, pai, eu, l)?,
            "marcas" => {
                let (peca, cheia, vazia) = if tex(n, "estilo") == "estrela" { ("estrela", "cheia", "vazia") } else { ("coracao", "cheio", "vazio") };
                let total = quebrado(n, "maximo").ceil().max(1.0);
                // Fila de vazios por baixo e de cheios por cima: o valor corta no lugar certo, até no meio de um.
                let [baixo, cima] = [vazia, cheia].map(|e| {
                    self.extras.por(format!("{peca}_{e}_{total}"), |kit| {
                        let nome = format!("{peca}:{e}");
                        let (pw, ph) = kit.medida(&nome).unwrap_or((15, 13));
                        let mut s = Sprite::new((total as i32 * (pw + 1)) as usize, ph as usize);
                        (0..total as i32).for_each(|i| kit.painel(&mut s, &nome, Rect { x0: i * (pw + 1), y0: 0, x1: i * (pw + 1) + pw, y1: ph }));
                        s
                    })
                });
                let (baixo, cima) = (self.extra(baixo), self.extra(cima));
                p.extend(l.props());
                p.push(passa());
                p.extend(props(&[("max_value", real(total)), ("step", "0.5".into()), ("value", real((quebrado(n, "valor") * 2.0).round() / 2.0)), ("texture_under", baixo), ("texture_progress", cima)]));
                self.a.no(nome, "TextureProgressBar", Some(pai), &p);
            }
            "imagem" => {
                let arq = tex(n, "arquivo");
                let so = so_o_nome(arq);
                trazer(&self.origem.join(arq), &self.destino.join(&so))?;
                let r: Vec<i64> = n["recorte"].as_array().into_iter().flatten().filter_map(Value::as_i64).collect();
                let t = if let [a, b, c, d] = r[..] { recorte(&mut self.a, &so, ret(a, b, c, d)) } else { self.a.ext("Texture2D", &so) };
                p.extend(l.props());
                p.extend([passa(), ("texture".into(), t)]);
                self.a.no(nome, "TextureRect", Some(pai), &p);
            }
            "icone" => {
                let (t, _) = self.icone(tex(n, "icone"), w)?;
                p.extend(l.props());
                p.extend([passa(), ("texture".into(), t)]);
                self.a.no(nome, "TextureRect", Some(pai), &p);
            }
            "caixa" => {
                let (peca, nao, sim) = match tex(n, "estilo") { "chave" => ("chave", "desligada", "ligada"), "opcao" => ("opcao", "vazia", "marcada"), _ => ("caixa", "vazia", "marcada") };
                p.extend(l.props());
                p.push(("toggle_mode".into(), "true".into()));
                if n["marcada"] == true {
                    p.push(("button_pressed".into(), "true".into()));
                }
                for (k, e) in [("texture_normal", nao.to_string()), ("texture_pressed", sim.to_string()), ("texture_hover", format!("{nao}_foco"))] {
                    p.push((k.into(), self.f.textura(&mut self.a, peca, &e)?));
                }
                let anel = self.extras.por(format!("foco_{w}x{h}"), |kit| {
                    let mut s = Sprite::new(w as usize, h as usize);
                    kit.painel(&mut s, "realce", Rect { x0: 0, y0: 0, x1: w as i32, y1: h as i32 });
                    s
                });
                p.push(("texture_focused".into(), self.extra(anel)));
                self.a.no(nome, "TextureButton", Some(pai), &p);
            }
            "deslizante" => {
                let v = quebrado(n, "valor");
                p.extend(l.props());
                p.extend(props(&[("max_value", real(quebrado(n, "maximo"))), ("step", if v.fract() == 0.0 { "1.0" } else { "0.01" }.into()), ("value", real(v))]));
                self.a.no(nome, "HSlider", Some(pai), &p);
            }
            "abas" => {
                p.extend(l.props());
                p.push(passa());
                self.a.no(nome, "Control", Some(pai), &p);
                let g = self.grupo(nome);
                let f = pf_ui::Fonte::achar(tex(n, "fonte")).unwrap_or(pf_ui::Fonte::Pequena);
                let mut x = 0;
                for (i, t) in n["abas"].as_array().into_iter().flatten().filter_map(Value::as_str).enumerate() {
                    let larg = pf_ui::largura(f, t) as i64 + 20;
                    let no = self.nome(&format!("aba_{t}"));
                    let mut q = unico();
                    q.extend(Lugar::em([x, 0, larg, h]).props());
                    q.extend(props(&[("theme_type_variation", nome_de("Aba")), ("toggle_mode", "true".into())]));
                    if num(n, "ativa") == i as i64 {
                        q.push(("button_pressed".into(), "true".into()));
                    }
                    q.extend(props(&[("button_group", g.clone()), ("text", txt(t))]));
                    if f != pf_ui::Fonte::Pequena {
                        let l = self.f.fonte(f.nome())?;
                        let e = self.a.ext("FontFile", &l.fnt);
                        q.extend(props(&[("theme_override_fonts/font", e), ("theme_override_font_sizes/font_size", l.fonte.linha().to_string())]));
                    }
                    self.a.no(&no, "Button", Some(eu), &q);
                    x += larg + 2;
                }
            }
            "rolagem" => {
                p.extend(l.props());
                p.extend(props(&[("max_value", real(quebrado(n, "maximo").max(1.0))), ("step", "0.01".into()), ("page", "1.0".into()), ("value", real(quebrado(n, "valor")))]));
                self.a.no(nome, "VScrollBar", Some(pai), &p);
            }
            "dica" => {
                let cima = estado == "cima";
                let ponta = if estado == "solta" { 0 } else { 5 };
                let r = [x, if cima { y + ponta } else { y }, w, h - ponta];
                p.extend(Lugar { r, ..l }.props());
                p.push(("theme_type_variation".into(), nome_de("Dica")));
                self.a.no(nome, "Panel", Some(pai), &p);
                if ponta > 0 {
                    self.peca("Ponta", eu, vec![], Lugar::em([w / 2 - 5, if cima { -ponta } else { h - ponta - 2 }, 11, 7]), "dica_ponta", if cima { "cima" } else { "baixo" })?;
                }
                let fonte = if tex(n, "fonte").is_empty() { "pequena" } else { tex(n, "fonte") };
                self.escrever("Texto", eu, vec![], Lugar::em([7, 3, w - 14, h - ponta - 6]), Escrita { texto: &texto, fonte, cor: rgb(n, "rgb"), sombra: rgb(n, "rgb_sombra"), quebra: n["quebra"] == true, ..Default::default() })?;
            }
            "tecla" => {
                self.peca(nome, pai, p, l, "tecla", estado)?;
                let desce = if estado == "pressionada" { 2 } else { 0 };
                let fonte = if tex(n, "fonte").is_empty() { "pequena" } else { tex(n, "fonte") };
                self.escrever("Letra", eu, vec![], Lugar::em([3, 1 + desce, w - 6, h - 1 - desce]), Escrita { texto: &texto, fonte, cor: rgb(n, "rgb"), cx: 1, ..Default::default() })?;
            }
            t => return Err(format!("tipo '{t}' sem equivalente na Godot")),
        }
        Ok(())
    }
}

/// Telas que não aparecem sobre o jogo: nelas o fundo da prévia faz parte.
fn tela_inteira(nome: &str) -> bool {
    ["menu", "fim_de_jogo", "titulo"].iter().any(|t| nome.contains(t))
}

/// Uma tela → texto da cena, ainda com as marcas dos extras.
fn cena(v: &Value, f: &Folha, extras: &Extras, arq_tema: &str, origem: &Path, destino: &Path) -> Res<String> {
    let mut c = Cena { a: Arquivo::default(), f, extras, nomes: HashSet::new(), origem, destino };
    let (nome, inteira, escuro) = (tex(v, "nome"), tela_inteira(tex(v, "nome")), quebrado(v, "escurecer"));
    let toda = |modo: &str| props(&[("layout_mode", modo.into()), ("anchors_preset", "15".into()), ("anchor_right", "1.0".into()), ("anchor_bottom", "1.0".into()), ("grow_horizontal", "2".into()), ("grow_vertical", "2".into())]);
    let t = c.a.ext("Theme", arq_tema);
    let raiz = c.nome(nome);
    let mut p = props(&[("texture_filter", "1".into())]);
    p.extend(toda("3"));
    // HUD só segura o clique onde há controle; menu e janela com o jogo escurecido seguram a tela toda.
    if !inteira && escuro == 0.0 {
        p.push(passa());
    }
    p.push(("theme".into(), t));
    c.a.no(&raiz, "Control", None, &p);
    let mut p = if inteira { vec![] } else { props(&[("visible", "false".into())]) };
    p.extend(toda("1"));
    p.push(passa());
    let no = c.nome("fundo");
    let fundo = tex(v, "fundo");
    if fundo.ends_with(".png") {
        let so = so_o_nome(fundo);
        trazer(&origem.join(fundo), &destino.join(&so))?;
        let t = c.a.ext("Texture2D", &so);
        p.extend(props(&[("texture", t), ("stretch_mode", "3".into())]));
        c.a.no(&no, "TextureRect", Some("."), &p);
    } else {
        p.push(("color".into(), cor(parse_hex(fundo).unwrap_or(f.cores.fundo))));
        c.a.no(&no, "ColorRect", Some("."), &p);
    }
    if escuro > 0.0 {
        let mut p = toda("1");
        p.push(passa());
        p.push(("color".into(), cor(f.cores.contorno).replace(", 1)", &format!(", {escuro:.2})"))));
        let no = c.nome("escurecer");
        c.a.no(&no, "ColorRect", Some("."), &p);
    }
    for n in v["nos"].as_array().into_iter().flatten() {
        c.no(n, ".", (num(v, "largura"), num(v, "altura")))?;
    }
    Ok(c.a.tscn())
}

/// Nós com o canto na tela inteira, dos de baixo para os de cima.
fn achatar<'a>(l: &'a Value, (x, y): (i64, i64), o: &mut Vec<(&'a Value, Quatro)>) {
    for n in l.as_array().into_iter().flatten() {
        let r = area(n);
        let eu = [x + r[0], y + r[1], r[2], r[3]];
        o.push((n, eu));
        achatar(&n["filhos"], (eu[0], eu[1]), o);
    }
}

/// Compara a cena com o desenho da tela. Cada nó que sai diferente vira uma linha; o que está em foco no
/// desenho não conta, porque na engine só acende quando o jogo pede.
fn comparar(v: &Value, png: &Path, raiz: &Path, cena: &Path) -> Res<Vec<String>> {
    let original = io::load_rgba(png)?;
    let im = super::desenhar::desenhar_tela(raiz, cena, original.w, original.h)?;
    let mut nos = vec![];
    achatar(&v["nos"], (0, 0), &mut nos);
    let em_foco = |n: &Value| tex(n, "estado").ends_with("foco") && ["botao", "caixa", "deslizante"].contains(&tex(n, "tipo"));
    let foco: Vec<Quatro> = nos.iter().filter(|(n, _)| em_foco(n)).map(|x| x.1).collect();
    let dentro = |[a, b, w, h]: Quatro, folga: i64, x: i64, y: i64| x >= a - folga && y >= b - folga && x < a + w + folga && y < b + h + folga;
    let mut erros: BTreeMap<usize, i64> = BTreeMap::new();
    for (i, (a, b)) in original.px.iter().zip(&im.px).enumerate() {
        let (x, y) = ((i % original.w) as i64, (i / original.w) as i64);
        // Cor do fundo que não coube na paleta foi trocada pela vizinha: diferença pequena é esperada.
        if (0..3).all(|k| a[k].abs_diff(b[k]) <= 24) || foco.iter().any(|r| dentro(*r, 2, x, y)) {
            continue;
        }
        *erros.entry(nos.iter().rposition(|(_, r)| dentro(*r, 0, x, y)).unwrap_or(usize::MAX)).or_default() += 1;
    }
    Ok(erros
        .into_iter()
        .filter_map(|(k, n)| match nos.get(k) {
            Some((v, r)) => (n * 50 > r[2] * r[3]).then(|| format!("nó '{}': {n} de {} px saem diferentes do desenho", tex(v, "nome"), r[2] * r[3])),
            None => (n as usize * 200 > original.px.len()).then(|| format!("fundo: {n} px saem diferentes do desenho")),
        })
        .collect())
}

/// Atlas de interface e as telas da mesma pasta → tema e uma cena por tela.
pub fn interface(atlas: &Path, destino: &Path) -> Res<Vec<Ativo>> {
    let origem = atlas.parent().unwrap_or(Path::new(""));
    let f = Folha::ler(atlas, destino)?;
    let radical = atlas.file_stem().map(|s| s.to_string_lossy().trim_end_matches("_atlas").to_string()).unwrap_or_else(|| "ui".into());
    let extras = Extras { kit: &f.kit, png: format!("{radical}_medidores.png"), l: RefCell::new(vec![]) };
    let arq_tema = format!("{radical}_tema.tres");
    let tema = tema(&f, &extras)?;
    let mut telas: Vec<_> = std::fs::read_dir(origem).map_err(|e| format!("{}: {e}", origem.display()))?.flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().ends_with(".tela.json")).collect();
    telas.sort();
    let mut prontas = vec![];
    for p in &telas {
        let v = io::read_json(p)?;
        // Outro kit na mesma pasta cuida das telas dele.
        if so_o_nome(tex(&v, "atlas")) != so_o_nome(&atlas.to_string_lossy()) {
            continue;
        }
        let nome = so_o_nome(&p.to_string_lossy()).trim_end_matches(".tela.json").to_string();
        let t = cena(&v, &f, &extras, &arq_tema, origem, destino).map_err(|e| format!("tela {nome}, {e}"))?;
        prontas.push((nome, v, t));
    }
    // A folha dos extras só fecha com todas as telas lidas.
    let (folha, onde) = extras.folha();
    io::save_png(destino.join(&extras.png), &folha, &f.kit.palette)?;
    let tres = destino.join(&arq_tema);
    gravar(&tres, &fechar(&tema, &onde)?)?;
    if prontas.is_empty() {
        return Ok(vec![Ativo { tipo: "tema", nome: radical, arquivos: vec![tres], ..Default::default() }]);
    }
    prontas
        .into_iter()
        .map(|(nome, v, t)| {
            let c = destino.join(format!("{nome}.tscn"));
            gravar(&c, &fechar(&t, &onde)?)?;
            let png = origem.join(format!("{nome}.png"));
            // O desenho é da última vez que a tela foi gerada: editada à mão, ela não tem com que se comparar.
            let erros = if png.is_file() { comparar(&v, &png, destino, &c)? } else { vec![] };
            let erros = erros.into_iter().map(|e| format!("tela {nome}, {e}. Gere a tela de novo com ui --modelo e exporte outra vez")).collect();
            let areas = pf_ui::Tela::ler(&v).map(|t| crate::ui::ocupado(&t)).unwrap_or_default();
            Ok(Ativo { tipo: "interface", nome, areas, tam: (num(&v, "largura"), num(&v, "altura")), arquivos: vec![tres.clone(), c.clone()], cena: Some(c), erros, ..Default::default() })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::{conferir, desenhar};
    use super::*;
    use crate::export::tests::pasta;
    use serde_json::json;

    fn gerar(d: &Path, tema: &str, telas: &str) -> std::path::PathBuf {
        let kit = d.join(format!("kit_{tema}"));
        crate::ui::ui(&json!({"tema": tema, "tela": telas, "saida": kit.to_string_lossy()})).unwrap();
        kit.join(format!("ui_{tema}_atlas.json"))
    }

    #[test]
    fn telas_viram_cenas_iguais_ao_desenho() {
        let d = pasta("godot_telas");
        for tema in ["sombrio", "gelo"] {
            let s = d.join(tema);
            let l = interface(&gerar(&d, tema, "hud,inventario,dialogo,opcoes,loja,barra_de_chefe"), &s).unwrap();
            assert_eq!(l.len(), 6);
            for a in &l {
                assert_eq!(a.erros, Vec::<String>::new());
            }
            let f = conferir::conferir(&s);
            assert_eq!((f.erros, f.avisos, f.sem_tabela), (vec![], vec![], vec![]), "{tema}");
        }
        // Nós que o jogo usa, com o tipo que a engine espera.
        let hud = std::fs::read_to_string(d.join("sombrio/hud.tscn")).unwrap();
        let bolsa = std::fs::read_to_string(d.join("sombrio/inventario.tscn")).unwrap();
        for (t, no) in [(&hud, "type=\"ProgressBar\""), (&hud, "type=\"Label\""), (&bolsa, "type=\"GridContainer\""), (&bolsa, "metadata/item = "), (&bolsa, "button_group = ")] {
            assert!(t.contains(no), "{no}");
        }
        assert!(!hud.contains("<<") && !hud.contains("script"));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn tela_mexida_sem_gerar_de_novo_e_denunciada() {
        let d = pasta("godot_tela_mexida");
        let atlas = gerar(&d, "madeira", "hud");
        let p = atlas.with_file_name("hud.tela.json");
        let mut v = io::read_json(&p).unwrap();
        let k = v["nos"].as_array().unwrap().iter().position(|n| n["nome"] == "moedas").unwrap();
        v["nos"][k]["x"] = json!(num(&v["nos"][k], "x") + 12);
        std::fs::write(&p, v.to_string()).unwrap();
        let a = interface(&atlas, &d.join("jogo")).unwrap().remove(0);
        assert!(a.erros.iter().any(|e| e.contains("tela hud") && e.contains("moedas")), "{:?}", a.erros);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn quebra_de_linha_conta_o_espaco_como_a_engine() {
        // Cada caractere avança 6 px: "aaa bbb" mede 42, mas com o espaço seguinte são 48.
        let q = |larg, t| quebras(larg, t, |c| if c == '\n' { 0 } else { 6 });
        assert_eq!(q(48, "aaa bbb ccc"), ["aaa bbb", "ccc"]);
        assert_eq!(q(47, "aaa bbb ccc"), ["aaa", "bbb ccc"]);
        assert_eq!(q(48, "aaa\nbbb ccc ddd"), ["aaa", "bbb ccc", "ddd"]);
        assert_eq!(q(30, "guarda-chuva"), ["guarda-", "chuva"]);
        assert_eq!(q(12, "palavra longa"), ["palavra", "longa"]);
    }

    #[test]
    fn medidor_e_casa_mudam_so_pelo_valor() {
        let d = pasta("godot_medidor");
        let s = d.join("jogo");
        let a = interface(&gerar(&d, "sombrio", "hud"), &s).unwrap().remove(0);
        let c = a.cena.unwrap();
        let quadro = |t: &str| {
            std::fs::write(&c, t).unwrap();
            desenhar::desenhar(&s, &c, 640, 360, (0.0, 0.0)).unwrap()
        };
        let t = std::fs::read_to_string(&c).unwrap();
        let i = t.find("type=\"ProgressBar\"").unwrap();
        let j = i + t[i..].find("\nvalue = ").unwrap();
        let fim = j + 1 + t[j + 1..].find('\n').unwrap();
        let com = |v: &str| format!("{}\nvalue = {v}{}", &t[..j], &t[fim..]);
        let (vazio, meio, cheio) = (quadro(&com("0.0")), quadro(&com("40.0")), quadro(&com("100.0")));
        let muda = |a: &pf_core::Rgba, b: &pf_core::Rgba| a.px.iter().zip(&b.px).filter(|(a, b)| a != b).count();
        assert!(muda(&vazio, &meio) > 100 && muda(&meio, &cheio) > 100);
        std::fs::remove_dir_all(d).unwrap();
    }
}
