//! `ui`: kit de interface, telas prontas e telas descritas em JSON.

mod cenario;
mod gente;

pub(crate) use cenario::ocupado;

use crate::args::lista;
use crate::cmd::{inteiro, radical, texto, Saida};
use crate::export::{self, caminho, gravar_json};
use crate::lint;
use pf_core::{io, Palette, Rect, Res, Sprite};
use pf_motion::Library;
use pf_ui::{Arte, Dados, Kit, Posto, Recursos, Tela};
use serde_json::{json, Map, Value};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

const RESOLUCOES: &str = "320x180, 384x216, 480x270, 640x360, 960x540 (padrão) e, em pé, 270x480";
const COMO_RETRATO: &str = "Descreva a pessoa numa frase (\"anão guerreiro de barba ruiva, capa verde e machado\") ou passe a pasta ou o .json de um personagem do programa, ou um .png em tamanho nativo";

fn catalogo() -> Value {
    let par = |l: &[(&str, &str)]| l.iter().map(|(n, d)| json!({"nome": n, "descricao": d})).collect::<Vec<_>>();
    json!({
        "ok": true,
        "exemplo": "pixelforce ui madeira --tela inventario --itens \"espada, pocao_vida:5, chave\" -o ui",
        "outros_exemplos": [
            "pixelforce ui sombrio --tela todas --retrato \"anão guerreiro de barba ruiva\" -o ui",
            "pixelforce ui gelo --tela loja --dados ui/loja_dados.json -o ui",
            "pixelforce ui madeira --cores \"moldura=#4a6a8a, destaque=#e0b040\" --tela hud,menu -o ui",
            "pixelforce ui --modelo ui/inventario.tela.json",
        ],
        "temas": par(&pf_ui::temas()),
        "telas": pf_ui::TELAS.iter().map(|t| json!({"nome": t.0, "descricao": t.1})).collect::<Vec<_>>(),
        "resolucoes": RESOLUCOES,
        "cores": par(&pf_ui::CORES),
        "nos": pf_ui::TIPOS.iter().map(|t| (t.0.to_string(), json!({"o_que_e": t.2, "campos": t.1, "exemplo": serde_json::from_str::<Value>(t.3).unwrap_or_default()}))).collect::<Map<String, Value>>(),
        "itens": pf_ui::itens_com_ficha().collect::<Vec<_>>(),
        "icones": pf_ui::icones(),
    })
}

/// Folha de ícones e onde cada (nome, lado) está nela.
type Folha = (Sprite, Palette, Vec<((String, i32), Rect)>);

/// Junta o que as telas usam e não é peça do kit: itens, gente, fundos e arquivos.
struct Oficina<'a> {
    p: &'a Value,
    kit: Kit,
    pasta: PathBuf,
    /// Começo do nome dos arquivos do kit.
    prefixo: String,
    /// De onde saem os arquivos citados pela tela ou pelos dados.
    origem: PathBuf,
    movimentos: Option<Library>,
    gente: BTreeMap<(String, i32, i32, gente::Uso), gente::Figura>,
    /// Mapas já compostos para o fundo e o mapinha.
    mapas: BTreeMap<String, Rc<pf_map::Pronto>>,
    /// Ícones prontos do usuário, pelo nome.
    prontos: BTreeMap<String, Arte>,
    icones: BTreeMap<(String, i32), Arte>,
    /// (nome, lado) dos que as telas gravadas usam.
    usados: BTreeSet<(String, i32)>,
    motivos: BTreeMap<String, String>,
    /// Quem a tela pede e não saiu, com o motivo.
    faltam: BTreeMap<String, String>,
    avisos: Vec<String>,
    /// O que pediram para cada tela e não saiu nela: reprova.
    falta: BTreeMap<String, Vec<String>>,
    /// A tela que está sendo feita.
    atual: String,
}

impl Oficina<'_> {
    fn avisar(&mut self, t: String) {
        if !self.avisos.contains(&t) {
            self.avisos.push(t);
        }
    }

    fn faltou(&mut self, t: String) {
        let l = self.falta.entry(self.atual.clone()).or_default();
        if !l.contains(&t) {
            l.push(t);
        }
    }

    /// Liga cada item dos dados ao desenho pronto dele, mesmo escrito de outro jeito: "fogo:azul" é o fogo_azul da pasta,
    /// e "maçã", a fruta. Devolve os desenhos que têm uso.
    fn casar(&mut self, d: &Dados, desenhos: &[String]) -> Vec<String> {
        let catalogo = pf_volume::ITENS.map(|i| i.0);
        let premios = d.missoes.iter().flat_map(|m| &m.recompensa);
        let quer: Vec<String> = d.itens.iter().chain(&d.equipados).chain(premios).map(|p| p.item.clone()).filter(|n| !n.is_empty()).collect();
        let arquivo = |n: &str| pf_volume::limpo(&pf_volume::Pedir::from(pf_volume::Item::ler(n)).arquivo());
        let mut usou = vec![];
        for q in quer {
            let limpo = arquivo(&q);
            let mesmo = |n: &&String| **n == q || arquivo(n) == limpo;
            let parente = |n: &&String| !q.contains(':') && pf_volume::achar_nome(&q, &catalogo).is_some_and(|c| c == n.as_str());
            if let Some(n) = desenhos.iter().find(mesmo).or_else(|| desenhos.iter().find(parente)) {
                if let Some(a) = self.prontos.get(n).cloned() {
                    self.prontos.insert(q, a);
                }
                usou.push(n.clone());
            }
        }
        usou
    }

    /// Desenha os itens que a tela pede e ainda não existem, cada tamanho de uma vez.
    fn itens(&mut self, t: &Tela) -> Res<()> {
        let mut por_lado: BTreeMap<i32, Vec<String>> = BTreeMap::new();
        for (nome, lado) in pf_ui::pedidos(t) {
            if self.icones.contains_key(&(nome.clone(), lado)) || self.motivos.contains_key(&nome) {
                continue;
            }
            // Pronto maior que o lugar: se o catálogo sabe desenhar esse item, sai no tamanho certo.
            let cabe = |a: &Arte| a.0.w.max(a.0.h) as i32 <= lado || pf_volume::entender_item(nome.split(':').next().unwrap_or(&nome)).is_none();
            if let Some(a) = self.prontos.get(&nome).filter(|a| cabe(a)) {
                let k = lint::ampliacao(&[&a.0]);
                if k > 1 {
                    self.motivos.insert(nome.clone(), format!("o desenho está ampliado {k} vezes. Use o original, de {}x{}", a.0.w / k, a.0.h / k));
                }
                self.icones.insert((nome, lado), a.clone());
                continue;
            }
            // Os ícones de 16 px do atlas já servem: não vale gravar outro igual ao lado.
            if lado == 16 && self.kit.medida(&format!("icone_{nome}")).is_some() {
                continue;
            }
            // Um nome errado não pode derrubar os outros: confere um a um antes de desenhar.
            match pf_volume::descrever(&pf_volume::Item::ler(&nome), lado as usize) {
                Ok(_) => por_lado.entry(lado).or_default().push(nome),
                // O erro traz o catálogo inteiro; aqui basta a sugestão e onde ver a lista.
                Err(e) => {
                    let curto = e.split(" Nomes: ").next().unwrap_or(&e);
                    let curto = curto.strip_prefix(&format!("item '{nome}' ")).unwrap_or(curto).to_string();
                    self.motivos.insert(nome, format!("{curto} A lista sai com `pixelforce item`, sem parâmetros"));
                }
            }
        }
        for (lado, nomes) in por_lado {
            let l: Vec<pf_volume::Pedir> = nomes.iter().map(|n| pf_volume::Item::ler(n).into()).collect();
            let (feitos, pal) = pf_volume::itens(&l, &pf_volume::ItemOpt { tamanho: lado as usize, ..Default::default() })?;
            for (nome, i) in nomes.into_iter().zip(feitos) {
                if !i.defeitos.is_empty() {
                    let casa = i.serve.map_or(String::new(), |s| format!(". Use casa de {} px ou mais (--slot {})", s + 6, s + 6));
                    self.motivos.insert(nome.clone(), format!("não se lê em {lado} px: {}{casa}", i.defeitos.join("; ")));
                }
                self.icones.insert((nome, lado), (i.sprite, pal.clone()));
            }
        }
        Ok(())
    }

    /// Troca os marcadores (@heroi_corpo, @minimapa...) por imagens gravadas e abre as demais.
    fn imagens(&mut self, t: &mut Tela, d: &Dados, radical: &str, atras: Option<&(cenario::Cenario, cenario::Fundo)>) -> Res<BTreeMap<String, Arte>> {
        let mut quer: Vec<(String, String, i32, i32)> = vec![];
        t.cada(|n| if n.tipo == "imagem" { quer.push((n.nome.clone(), n.arquivo.clone(), n.w, n.h)) });
        let mut m = BTreeMap::new();
        for (nome, arquivo, w, h) in quer {
            let fala = d.falas.first().map_or("", |f| f.retrato.as_str());
            let a = match arquivo.as_str() {
                "@heroi_corpo" => self.retrato(&d.retrato, w, h, false),
                "@heroi_busto" => self.retrato(&d.retrato, w, h, true),
                "@fala_busto" => self.retrato(fala, w, h, true),
                "@fala_corpo" => self.retrato(fala, w, h, false),
                "@minimapa" => self.mapinha(w, d, atras)?,
                a if a.starts_with('@') => {
                    self.motivos.insert(arquivo.clone(), pf_ui::nao_existe("imagem", a, &["@heroi_corpo", "@heroi_busto", "@fala_corpo", "@fala_busto", "@minimapa"]));
                    continue;
                }
                a => match abrir_imagem(&self.origem.join(a)) {
                    Ok(x) => {
                        let k = lint::ampliacao(&[&x.0]);
                        if k > 1 {
                            self.motivos.insert(arquivo.clone(), format!("'{a}' está ampliada {k} vezes: os pixels ficam maiores que os da tela. Use o original"));
                        }
                        // A pasta de saída fica completa: imagem de outro lugar é copiada e citada só pelo nome.
                        let curto = Path::new(a).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                        if a != curto || std::path::absolute(&self.origem).ok() != std::path::absolute(&self.pasta).ok() {
                            io::save_png(self.pasta.join(&curto), &x.0, &x.1)?;
                        }
                        t.cada_mut(|n| if n.nome == nome { n.arquivo = curto.clone() });
                        m.insert(curto, x);
                        continue;
                    }
                    Err(e) => {
                        self.motivos.insert(arquivo.clone(), e);
                        continue;
                    }
                },
            };
            let f = format!("{radical}_{nome}.png");
            io::save_png(self.pasta.join(&f), &a.0, &a.1)?;
            t.cada_mut(|n| if n.nome == nome { n.arquivo = f.clone() });
            m.insert(f, a);
        }
        Ok(m)
    }

    /// Resolve tudo o que a tela cita, desenha, confere e grava o par .tela.json + .png.
    fn tela(&mut self, mut t: Tela, d: &Dados, radical: &str) -> Res<(Value, Vec<String>, Arte)> {
        self.atual = t.nome.clone();
        // Medidas e nomes primeiro: retrato e ícone saem do tamanho exato do seu lugar.
        pf_ui::arrumar(&mut t, &self.kit, &Recursos::default());
        let atras = self.fundo(&t, d)?;
        let mut rec = Recursos { imagens: self.imagens(&mut t, d, radical, atras.as_ref())?, ..Default::default() };
        self.itens(&t)?;
        (rec.icones, rec.motivos) = (self.icones.clone(), self.motivos.clone());
        let usa = pf_ui::pedidos(&t);
        rec.icones.retain(|k, _| usa.contains(k));
        if let Some((_, f)) = atras {
            // O fundo fica com as cores que a interface deixa livres.
            let mut cores: BTreeSet<[u8; 3]> = self.kit.palette.colors[1..].iter().copied().collect();
            rec.icones.values().chain(rec.imagens.values()).for_each(|(s, p)| cores.extend(s.used().into_iter().map(|i| p.rgb(i))));
            let a = f.fechar(255usize.saturating_sub(cores.len()));
            let f = format!("{radical}_fundo.png");
            io::save_png(self.pasta.join(&f), &a.0, &a.1)?;
            (t.fundo, rec.fundo) = (f, Some(a));
        }
        self.usados.extend(usa);
        t.atlas = format!("{}_atlas.json", self.prefixo);
        let m = pf_ui::montar(&t, &self.kit, &rec)?;
        let (js, png) = (self.pasta.join(format!("{radical}.tela.json")), self.pasta.join(format!("{radical}.png")));
        io::save_png(&png, &m.sprite, &m.palette)?;
        gravar_json(&js, &serde_json::to_value(&m.tela).map_err(|e| e.to_string())?)?;
        m.avisos.iter().for_each(|a| self.avisar(format!("tela {radical}: {a}")));
        let mut conserto: Vec<String> = m.falhas.iter().map(|f| format!("tela {radical}, nó '{}': {}", f.no, f.erro)).collect();
        conserto.extend(std::mem::take(&mut self.faltam).into_iter().map(|(quem, e)| format!("retrato '{quem}': {e}")));
        conserto.extend(self.falta.remove(&self.atual).unwrap_or_default());
        let mut nos = 0;
        m.tela.cada(|_| nos += 1);
        let mut v = json!({"nome": m.tela.nome, "png": caminho(&png), "json": caminho(&js), "largura": t.largura, "altura": t.altura, "nos": nos, "cores": m.palette.len(), "aprovado": conserto.is_empty()});
        if !conserto.is_empty() {
            v["conserto"] = json!(conserto);
        }
        Ok((v, conserto, (m.sprite, m.palette)))
    }

    /// Grava fontes, ícones e tiras ao lado do atlas e a ficha que descreve tudo para o motor do jogo.
    fn ficha(&self, js: &Path) -> Res<Value> {
        let nome = |r: &str| format!("{}_{r}", self.prefixo);
        let atlas = nome("atlas.png");
        let mut fontes = vec![];
        for f in pf_ui::fontes(&self.kit) {
            let (fnt, png) = (nome(&format!("fonte_{}.fnt", f.nome)), nome(&format!("fonte_{}.png", f.nome)));
            io::save_png(self.pasta.join(&png), &f.sprite, &f.palette)?;
            export::gravar(&self.pasta.join(&fnt), f.fnt(&png).as_bytes())?;
            fontes.push(f.ficha(&fnt, &png));
        }
        // Tela gravada antes nesta pasta com o mesmo kit continua achando os ícones dela.
        let mut icones = icones_da_ficha(js);
        icones.extend(self.usados.iter().filter_map(|k| Some((k.clone(), self.icones.get(k)?.clone()))));
        let area = |r: Rect| json!({"x": r.x0, "y": r.y0, "w": r.w(), "h": r.h()});
        let mut lista: Vec<Value> = vec![];
        for (i, (s, pal, l)) in folhas(&icones).into_iter().enumerate() {
            let png = if i == 0 { nome("icones.png") } else { nome(&format!("icones_{}.png", i + 1)) };
            io::save_png(self.pasta.join(&png), &s, &pal)?;
            lista.extend(l.into_iter().map(|((n, lado), r)| json!({"nome": n, "lado": lado, "png": png, "area": area(r)})));
        }
        // Os de 16 px que já moram no atlas entram na lista apontando para ele.
        lista.extend(self.kit.itens.iter().filter_map(|i| i.nome.strip_prefix("icone_").map(|n| (n, i.area))).filter(|(n, _)| !icones.contains_key(&(n.to_string(), 16))).map(|(n, r)| json!({"nome": n, "lado": 16, "png": atlas, "area": area(r)})));
        let mut v = self.kit.json();
        for i in v["itens"].as_array_mut().into_iter().flatten() {
            // Enchimento e trilho de barra repetem sozinhos no motor: recortados do atlas, puxariam o vizinho.
            let peca = i["nome"].as_str().unwrap_or_default().to_string();
            if let Some(s) = self.kit.peca(&peca).filter(|_| peca.starts_with("barra_") || peca == "chefe_trilho") {
                io::save_png(self.pasta.join(nome(&format!("{peca}.png"))), &s, &self.kit.palette)?;
                i["textura"] = json!(nome(&format!("{peca}.png")));
            }
        }
        (v["png"], v["fontes"], v["icones"]) = (json!(atlas), json!(fontes), json!(lista));
        gravar_json(js, &v)?;
        Ok(v)
    }
}

/// Junta os ícones numa folha, com 1 px livre entre vizinhos. Só abre outra se passarem de 255 cores.
fn folhas(l: &BTreeMap<(String, i32), Arte>) -> Vec<Folha> {
    let mut ordem: Vec<(&(String, i32), &Arte)> = l.iter().collect();
    ordem.sort_by_key(|(_, a)| Reverse(a.0.h));
    let mut grupos: Vec<(Palette, Vec<(&(String, i32), Sprite)>)> = vec![];
    for (k, (s, p)) in ordem {
        let cores: BTreeSet<[u8; 3]> = s.used().into_iter().map(|i| p.rgb(i)).collect();
        if grupos.last().is_none_or(|(q, _)| q.len() + cores.iter().filter(|c| !q.colors[1..].contains(c)).count() > 255) {
            grupos.push((Palette::default(), vec![]));
        }
        let Some((q, v)) = grupos.last_mut() else { continue };
        let mapa: Vec<u8> = (0..=255u8).map(|i| if i == 0 || !s.px.contains(&i) { 0 } else { q.ensure(p.rgb(i), 0.0) }).collect();
        v.push((k, Sprite { px: s.px.iter().map(|&i| mapa[i as usize]).collect(), ..s.clone() }));
    }
    grupos
        .into_iter()
        .map(|(pal, v)| {
            let larg = v.iter().map(|(_, s)| s.w + 2).max().unwrap_or(0).max(256) as i32;
            let (mut x, mut y, mut alt) = (1, 1, 0);
            let mut onde = vec![];
            for (k, s) in &v {
                let (w, h) = (s.w as i32, s.h as i32);
                if x + w + 1 > larg {
                    (x, y, alt) = (1, y + alt + 1, 0);
                }
                onde.push(((*k).clone(), Rect { x0: x, y0: y, x1: x + w, y1: y + h }));
                x += w + 1;
                alt = alt.max(h);
            }
            let mut folha = Sprite::new(larg as usize, (y + alt + 1) as usize);
            v.iter().zip(&onde).for_each(|((_, s), (_, r))| folha.blit(s, r.x0, r.y0));
            (folha, pal, onde)
        })
        .collect()
}

/// Ícones de uma ficha gravada antes, por (nome, lado). Os que moram no atlas ficam de fora: saem do próprio kit.
fn icones_da_ficha(js: &Path) -> BTreeMap<(String, i32), Arte> {
    let ler = || {
        let v = io::read_json(js).ok()?;
        let (mut folhas, mut m): (BTreeMap<&str, Arte>, BTreeMap<(String, i32), Arte>) = Default::default();
        for i in v["icones"].as_array()?.iter().filter(|i| i["png"] != v["png"]) {
            let png = i["png"].as_str()?;
            if !folhas.contains_key(png) {
                folhas.insert(png, abrir_imagem(&js.with_file_name(png)).ok()?);
            }
            let (s, p) = &folhas[png];
            let k = |c: &str| i["area"][c].as_i64().map(|n| n as i32);
            let r = Rect { x0: k("x")?, y0: k("y")?, x1: k("x")? + k("w")?, y1: k("y")? + k("h")? };
            m.insert((i["nome"].as_str()?.into(), i["lado"].as_i64()? as i32), (s.crop(r), p.clone()));
        }
        Some(m)
    };
    ler().unwrap_or_default()
}

/// "moldura=#8a5a30, fundo=#201810" ou {"moldura": "#8a5a30"}.
fn cores(v: &Value) -> Res<BTreeMap<String, String>> {
    let ruim = || format!("cores: escreva nome=#rrggbb, separados por vírgula, como \"moldura=#8a5a30, destaque=#e0b040\". Veio {v}");
    match v {
        Value::String(s) if s.trim_start().starts_with('{') => cores(&objeto(v, "cores")?),
        Value::String(s) => s.split([',', ';']).filter(|t| !t.trim().is_empty()).map(|t| t.split_once(['=', ':']).map(|(n, c)| (n.trim().to_string(), c.trim().to_string())).ok_or_else(ruim)).collect(),
        Value::Object(m) => m.iter().map(|(n, c)| c.as_str().map(|c| (n.clone(), c.to_string())).ok_or_else(ruim)).collect(),
        _ => Err(ruim()),
    }
}

/// O conteúdo usado, pronto para mudar e devolver em `dados`. O que é igual em todas as telas fica na raiz e vale
/// para todas; o resto vai num objeto com o nome da tela.
fn resumir(l: &[(String, Dados)]) -> Value {
    let vazio = json!(Dados::default());
    let mut v: Vec<(String, Map<String, Value>)> = l
        .iter()
        .map(|(t, d)| {
            let (d, exemplo) = (json!(d), json!(Dados::exemplo(t)));
            let m = d.as_object().into_iter().flatten().filter(|(k, x)| **x != vazio[*k] || **x != exemplo[*k]).map(|(k, x)| (k.clone(), x.clone())).collect();
            (t.clone(), m)
        })
        .collect();
    let Some((_, primeira)) = v.first().cloned() else { return json!({}) };
    if v.len() == 1 {
        return Value::Object(primeira);
    }
    // `opcoes` e `missoes` são campo e também nome de tela: na raiz, seriam a tela.
    let na_raiz = |k: &str| k != "titulo" && !pf_ui::TELAS.iter().any(|t| t.0 == k);
    let comuns: Map<String, Value> = primeira.into_iter().filter(|(k, x)| na_raiz(k) && v.iter().all(|t| t.1.get(k) == Some(x))).collect();
    let telas = v.iter_mut().map(|(t, m)| {
        m.retain(|k, _| !comuns.contains_key(k));
        (t.clone(), Value::Object(std::mem::take(m)))
    });
    Value::Object(telas.collect::<Map<_, _>>().into_iter().chain(comuns.clone()).collect())
}

/// Números e listas do exemplo que esta tela mostra: tirar o campo muda o desenho.
fn valores_de_exemplo(t: &str, d: &Dados, kit: &pf_ui::Kit, w: i32, h: i32, casa: Option<i32>) -> Option<Vec<&'static str>> {
    let monta = |d: &Dados| pf_ui::tela_pronta(t, kit, w, h, casa, d).map(|t| json!(t)).ok();
    let (de, exemplo, vazio, inteira) = (json!(d), json!(Dados::exemplo(t)), json!(Dados::default()), monta(d));
    let l: Vec<&str> = ["nivel", "vida", "mana", "vigor", "xp", "moedas", "atributos", "equipados", "itens", "estatisticas"]
        .into_iter()
        .filter(|k| de[*k] == exemplo[*k] && de[*k] != vazio[*k])
        .filter(|k| { let mut q = de.clone(); q[*k] = vazio[*k].clone(); serde_json::from_value(q).ok().and_then(|q: Dados| monta(&q)) != inteira })
        .collect();
    (!l.is_empty()).then_some(l)
}

/// Quem só quer ver o estilo aceita os textos do exemplo.
fn so_amostra(p: &Value) -> bool {
    texto(p, "dados") == Some("exemplo")
}

/// Se tirar o campo muda a tela. O herói também aparece em pé no cenário de algumas.
fn aparece(t: &str, d: &Dados, campo: &str, kit: &Kit) -> bool {
    let monta = |d: &Dados| pf_ui::tela_pronta(t, kit, 640, 360, None, d).ok();
    let Some(cheia) = monta(d) else { return true };
    if campo == "retrato" {
        let mut tem = cenario::COM_GENTE.contains(&t);
        cheia.cada(|n| tem |= n.arquivo.starts_with("@heroi"));
        return tem;
    }
    let mut q = json!(d);
    q[campo] = json!(Dados::default())[campo].clone();
    serde_json::from_value(q).ok().and_then(|q: Dados| monta(&q)).is_none_or(|x| json!(x) != json!(cheia))
}

/// PNG com as cores que ele tem. Foto e imagem com meia transparência não entram na interface.
fn abrir_imagem(p: &Path) -> Res<Arte> {
    if let Ok(a) = export::abrir_sprite(p) {
        return Ok(a);
    }
    let (s, pal, fora, parcial) = export::indexar(&io::load_rgba(p)?);
    if !fora.is_empty() {
        return Err(format!("{}: tem mais de 255 cores; passe antes pelo pixelize", caminho(p)));
    }
    if !parcial.is_empty() {
        return Err(format!("{}: tem {} pixels meio transparentes; passe antes pelo pixelize", caminho(p), parcial.len()));
    }
    Ok((s, pal))
}

/// "640x360" → (640, 360).
fn resolucao(t: &str) -> Res<(i32, i32)> {
    let l: Vec<i32> = t.to_lowercase().split(['x', '×', ',']).filter_map(|n| n.trim().parse().ok()).collect();
    match l[..] {
        [w, h] => Ok((w, h)),
        _ => Err(format!("resolucao: escreva largura x altura, como 640x360. Veio '{t}'. As comuns são {RESOLUCOES}")),
    }
}

/// Texto JSON, caminho de um .json ou o próprio objeto.
fn objeto(v: &Value, campo: &str) -> Res<Value> {
    match v {
        Value::String(s) if s.trim_start().starts_with('{') => serde_json::from_str(s).map_err(|e| format!("{campo}: JSON com erro de escrita: {e}")),
        Value::String(s) => io::read_json(s),
        v if v.is_object() => Ok(v.clone()),
        v => Err(format!("{campo}: esperava um arquivo .json ou um objeto, veio {v}")),
    }
}

/// Ícones que o usuário já tem: uma pasta de .png ou a folha .json do comando `item`. Na ordem em que aparecem.
fn icones_prontos(p: &Path) -> Res<Vec<(String, Arte)>> {
    if p.is_dir() {
        let mut l: Vec<PathBuf> = std::fs::read_dir(p).map_err(|e| format!("{}: {e}", p.display()))?.filter_map(|f| f.ok()).map(|f| f.path()).collect();
        l.sort();
        // A pasta do comando item: a folha guarda a ordem em que os itens foram pedidos.
        let folha = |f: &&PathBuf| f.extension().is_some_and(|e| e == "json") && io::read_json(f).is_ok_and(|v| v["frames"].is_object() && v["meta"]["image"].is_string());
        if let Some(f) = l.iter().find(folha) {
            return icones_prontos(f);
        }
        l.retain(|f| f.extension().is_some_and(|e| e == "png"));
        if l.is_empty() {
            return Err(format!("{}: não há .png nesta pasta. Aponte para a pasta icones/ ou para o .json que o comando item gravou", caminho(p)));
        }
        return l.into_iter().map(|f| Ok((radical(&f), abrir_imagem(&f)?))).collect();
    }
    let v = io::read_json(p)?;
    let erro = || format!("{}: não é uma folha do comando item", caminho(p));
    let quadros = v["frames"].as_object().ok_or_else(erro)?;
    let (s, pal) = abrir_imagem(&p.with_file_name(v["meta"]["image"].as_str().ok_or_else(erro)?))?;
    let mut l = quadros
        .iter()
        .map(|(n, q)| {
            let k = |c: &str| q["frame"][c].as_i64().map(|x| x as i32).ok_or_else(erro);
            let (x, y, w, h) = (k("x")?, k("y")?, k("w")?, k("h")?);
            Ok(((y, x), n.clone(), s.crop(Rect { x0: x, y0: y, x1: x + w, y1: y + h })))
        })
        .collect::<Res<Vec<_>>>()?;
    l.sort_by_key(|q| q.0);
    Ok(l.into_iter().map(|(_, n, q)| (n, (q, pal.clone()))).collect())
}

/// O desenho conhece sinônimos e frases ("maçã", "anel de ouro") e o catálogo de textos não: tipo e preço saem do
/// item que o desenho achou, e o nome continua o que foi pedido.
fn fichas_por_sinonimo(d: &mut Dados) {
    let catalogo = pf_volume::ITENS.map(|i| i.0);
    for p in &d.itens {
        let nome = p.item.split(':').next().unwrap_or_default();
        let livre = ![&p.item, nome].into_iter().any(|k| d.fichas.contains_key(k));
        let Some(c) = pf_volume::entender_item(&nome.replace('_', " ")).map(|x| x.nome).filter(|c| livre && *c != nome) else { continue };
        let mut f = pf_ui::ficha(c);
        // Rubi é desenhado como gema, mas continua se chamando rubi. "Espada flamejante" não é a "lâmina de aço" do texto.
        let frase = pf_volume::achar_nome(nome, &catalogo).is_none();
        if frase || pf_ui::parecido(nome, [c, f.nome.as_str()]).is_none() {
            f.nome = pf_ui::ficha(nome).nome;
        }
        if frase {
            f.texto.clear();
        }
        d.fichas.insert(p.item.clone(), f);
    }
}

/// "anão guerreiro de barba ruiva" → ("Anão guerreiro", é mulher?).
fn quem_e(frase: &str) -> Option<(String, bool)> {
    let l: Vec<&str> = frase.split(',').next()?.split_whitespace().take_while(|p| !["de", "do", "da", "com", "em", "sem", "e", "que"].contains(p)).take(3).collect();
    let c = l.first()?.chars().next()?;
    let mulher = l.iter().map(|p| pf_ui::simples(p)).any(|p| p == "mulher" || (p.ends_with('a') && !["guarda", "pirata", "ninja"].contains(&p.as_str())));
    let t = l.join(" ");
    Some((c.to_uppercase().chain(t.chars().skip(1)).collect(), mulher))
}

/// Conteúdo de cada tela pedida: o exemplo, trocado por `dados`, `itens`, `titulo` e `retrato`.
fn conteudo(p: &Value, nomes: &[String], o: &mut Oficina) -> Res<(Vec<(String, Dados)>, Option<i32>)> {
    let tem = |k: &str| p.get(k).filter(|v| !v.is_null());
    let (mut geral, mut proprios): (Map<String, Value>, BTreeMap<String, Value>) = Default::default();
    let amostra = so_amostra(p);
    if let Some(v) = tem("dados").filter(|_| !amostra) {
        if let Some(d) = v.as_str().filter(|s| !s.trim_start().starts_with('{')).and_then(|s| Path::new(s).parent()) {
            o.origem = d.to_path_buf();
        }
        for (k, x) in objeto(v, "dados")?.as_object().cloned().unwrap_or_default() {
            // Chave com nome de tela só vale para ela.
            let t = pf_ui::simples(&k);
            if x.is_object() && pf_ui::TELAS.iter().any(|c| c.0 == t) { drop(proprios.insert(t, x)) } else { drop(geral.insert(k, x)) }
        }
    }
    // Nome é item a mostrar; pasta ou folha é desenho pronto. Só com desenhos, a lista é a dos dados ou, sem ela, todos.
    let (mut itens, mut desenhos, mut casa): (Vec<Posto>, Vec<String>, _) = (vec![], vec![], None);
    for t in tem("itens").map(lista).transpose().map_err(|e| format!("itens: {e}"))?.unwrap_or_default() {
        let arq = Path::new(&t);
        if arq.is_dir() || t.ends_with(".json") {
            let prontos = icones_prontos(arq)?;
            casa = casa.max(prontos.iter().map(|i| i.1 .0.w.max(i.1 .0.h) as i32 + 8).max());
            desenhos.extend(prontos.iter().map(|i| i.0.clone()));
            o.prontos.extend(prontos);
        } else if t.contains(['/', '\\']) {
            return Err(format!("itens: a pasta '{t}' não existe"));
        } else {
            itens.extend(crate::item::separar(&t).iter().map(|t| Posto::ler(t)));
        }
    }
    let ha_lista = geral.contains_key("itens") || nomes.iter().any(|t| proprios.get(t).is_some_and(|x| x.get("itens").is_some()));
    if !itens.is_empty() && ha_lista {
        o.avisar("itens: a lista da opção vale mais que a dos dados, que foi deixada de lado. Use só uma das duas".into());
    }
    if itens.is_empty() && !ha_lista {
        itens = desenhos.iter().map(|n| Posto { item: n.clone(), ..Default::default() }).collect();
    }
    for t in nomes.iter().filter(|t| !cenario::COM_GENTE.contains(&t.as_str())) {
        if proprios.get(t).is_some_and(|x| x.get("cena").is_some()) || (geral.contains_key("cena") && nomes.len() == 1) {
            o.avisar(format!("cena: a tela {t} não mostra ninguém no cenário; quem mostra é {}", cenario::COM_GENTE.join(", ")));
        }
    }
    let (mut v, mut usou) = (vec![], BTreeSet::new());
    for t in nomes {
        o.atual = t.clone();
        let exemplo = Dados::exemplo(t);
        let mut g = geral.clone();
        if nomes.len() > 1 && t != "menu" {
            g.remove("titulo");
        }
        let meu = proprios.get(t).cloned().unwrap_or(json!({}));
        let deu = |k: &str| g.contains_key(k) || meu.get(k).is_some();
        let mut d = exemplo.trocar(&Value::Object(g.clone())).and_then(|d| d.trocar(&meu)).map_err(|e| if nomes.len() > 1 { format!("{t}: {e}") } else { e })?;
        if !itens.is_empty() {
            d.itens = itens.clone();
        }
        usou.extend(o.casar(&d, &desenhos));
        if t == "hud" && d.itens.len() > 10 {
            o.avisar(format!("hud: mostra só os 10 primeiros dos {} itens, um para cada tecla de 1 a 0", d.itens.len()));
            d.itens.truncate(10);
        }
        if !itens.is_empty() || deu("itens") {
            d.selecionado = if deu("selecionado") { d.selecionado } else { 0 };
            // Atalho sem tecla ganha a da ordem: 1 a 9 e 0.
            if ["hud", "hotbar"].contains(&t.as_str()) && d.itens.iter().all(|i| i.tecla.is_empty()) {
                d.itens.iter_mut().take(10).enumerate().for_each(|(i, x)| x.tecla = ((i + 1) % 10).to_string());
            }
        }
        if let Some(x) = texto(p, "titulo").filter(|_| nomes.len() == 1 || t == "menu") {
            d.titulo = x.into();
        }
        // O nome do lugar acompanha o fundo: a cripta do exemplo não fica no meio da floresta.
        if let Some(n) = texto(p, "fundo").filter(|_| !d.lugar.is_empty() && !deu("lugar")).and_then(|f| o.nome_do_lugar(f)) {
            d.lugar = n.into();
        }
        // Numa conversa ou numa loja, o retrato é de quem está do outro lado; nas demais telas, do herói.
        let fala = ["dialogo", "loja"].contains(&t.as_str());
        let quem = texto(p, "retrato").map(String::from);
        if let (Some(f), Some(e)) = (d.falas.first_mut(), exemplo.falas.first()) {
            if let Some(q) = quem.clone().filter(|_| nomes.len() == 1 && fala) {
                f.retrato = q;
            } else if f.retrato.is_empty() {
                if !f.quem.is_empty() && f.quem != e.quem {
                    o.faltou(format!("{t}: '{}' aparece com o rosto do exemplo; diga como a pessoa é em falas[0].retrato, com uma frase", f.quem));
                }
                f.retrato = e.retrato.clone();
            }
        }
        if let Some(q) = quem.filter(|_| nomes.len() > 1 || !fala) {
            // O nome e o ofício do exemplo não servem a outra pessoa.
            let (oficio, mulher) = if o.e_arquivo(&q) { None } else { quem_e(&q) }.unwrap_or_else(|| ("Aventureiro".into(), false));
            if !deu("classe") {
                d.classe = oficio;
            }
            if !deu("personagem") {
                d.personagem = if mulher { "Heroína" } else { "Herói" }.into();
            }
            d.retrato = q;
        }
        fichas_por_sinonimo(&mut d);
        let catalogo = pf_volume::ITENS.map(|i| i.0);
        for k in d.fichas.keys().filter(|k| !d.itens.iter().any(|p| p.item.split(':').next() == k.split(':').next()) && pf_volume::achar_nome(k, &catalogo).is_none()) {
            let dica = pf_ui::parecido(k, d.itens.iter().map(|p| p.item.as_str())).map_or(String::new(), |x| format!(". Quis dizer '{x}'?"));
            o.faltou(format!("{t}: fichas: '{k}' não é nenhum dos itens{dica}"));
        }
        if d.chefe.nome != exemplo.chefe.nome && d.chefe.retrato == exemplo.chefe.retrato {
            o.faltou(format!("{t}: '{}' aparece com o corpo do exemplo; diga como é em chefe.retrato, com uma frase", d.chefe.nome));
        }
        // O nome e o ofício que o programa inventou para o retrato também são de quem pediu.
        let mut l = d.sobrou_do_exemplo(t);
        l.extend([("personagem", ["Herói", "Heroína"].contains(&d.personagem.as_str())), ("classe", d.classe == "Aventureiro")].into_iter().filter(|x| x.1 && !deu(x.0)).map(|x| (x.0, json!("..."))));
        l.retain(|(k, _)| aparece(t, &d, k, &o.kit));
        if !l.is_empty() && !amostra {
            let campos = l.iter().map(|x| x.0).collect::<Vec<_>>().join(", ");
            // O herói é o mesmo em todas as telas: fica na raiz.
            let raiz = |k: &str| nomes.len() == 1 || ["personagem", "classe", "retrato"].contains(&k);
            let (de_todas, dela): (Vec<_>, Vec<_>) = l.into_iter().map(|(k, x)| (k.to_string(), x)).partition(|x| raiz(&x.0));
            let mut forma: Map<String, Value> = de_todas.into_iter().collect();
            if !dela.is_empty() {
                forma.insert(t.clone(), Value::Object(dela.into_iter().collect()));
            }
            let forma = Value::Object(forma);
            o.faltou(format!("{t}: ainda com o conteúdo do exemplo, da história de outro jogo: {campos}. Escreva o deste em dados, e deixe vazio o que a tela não deve ter: {forma}. Para ver só o estilo, dados é \"exemplo\""));
        }
        v.push((t.clone(), d));
    }
    let l: Vec<String> = desenhos.into_iter().filter(|n| ha_lista && !usou.contains(n)).collect();
    if !l.is_empty() {
        o.avisar(format!("itens: a lista não pede estes desenhos da pasta, que ficaram de fora: {}", l.join(", ")));
    }
    Ok((v, casa))
}

/// Kit de interface: atlas 9-slice, ícones, fontes e telas montadas.
pub fn ui(p: &Value) -> Saida {
    let tem = |k: &str| p.get(k).filter(|v| !v.is_null());
    if !["tema", "tela", "modelo", "texto"].iter().any(|k| tem(k).is_some()) {
        return Ok((catalogo(), None));
    }
    // Opção que não teria efeito avisa, em vez de ser ignorada.
    let de_tela = ["itens", "dados", "titulo", "slot", "resolucao"];
    if let Some(k) = de_tela.iter().find(|k| tem(k).is_some() && tem("tela").is_none() && !(**k == "dados" && so_amostra(p))) {
        return Err(if tem("modelo").is_some() {
            format!("{k}: com modelo, mude direto no .tela.json (largura, altura e os nós). {k} só vale junto com tela")
        } else {
            format!("{k}: diga em que tela, como --tela inventario. As telas são {}", pf_ui::TELAS.map(|t| t.0).join(", "))
        });
    }
    let modelo = tem("modelo").map(|m| objeto(m, "modelo").and_then(|v| Tela::ler(&v))).transpose()?;
    let arquivo = texto(p, "modelo").filter(|s| !s.trim_start().starts_with('{')).map(PathBuf::from);
    let origem = arquivo.as_ref().and_then(|a| a.parent()).map(Path::to_path_buf).unwrap_or_default();
    let pasta = match (&arquivo, texto(p, "saida")) {
        (Some(_), None) => origem.clone(),
        (_, s) => PathBuf::from(s.ok_or("falta a pasta onde gravar: saida (na linha de comando, -o ui)")?),
    };
    let nome = texto(p, "nome").filter(|n| !n.is_empty());
    let tema = texto(p, "tema").map(String::from).or_else(|| modelo.as_ref().map(|m| m.tema.clone())).unwrap_or_default();
    // Tema trocado leva embora as cores que eram do outro.
    let do_modelo = modelo.as_ref().filter(|m| m.tema == tema).map(|m| m.cores.clone()).unwrap_or_default();
    let trocadas = tem("cores").map(cores).transpose()?.unwrap_or_else(|| do_modelo.clone());
    let kit = pf_ui::kit_com(&tema, &trocadas)?;
    let tema = kit.tema.clone();
    let mesmo = modelo.as_ref().filter(|m| m.tema == tema && do_modelo == trocadas).and_then(|m| m.atlas.strip_suffix("_atlas.json")).filter(|n| !n.is_empty()).map(String::from);
    let prefixo = nome.map(String::from).or(mesmo).unwrap_or_else(|| if trocadas.is_empty() { format!("ui_{tema}") } else { format!("ui_{tema}_cores") });
    let (atlas, js) = (pasta.join(format!("{prefixo}_atlas.png")), pasta.join(format!("{prefixo}_atlas.json")));
    let mut v = json!({"ok": true, "atlas": caminho(&atlas), "json": caminho(&js), "cores": kit.palette.len(), "pecas": kit.itens.iter().map(|i| i.nome.clone()).collect::<Vec<_>>()});
    if let Some(s) = texto(p, "texto") {
        let f = pasta.join(format!("{prefixo}_texto.png"));
        let (sp, faltam) = escrever(&kit, s);
        io::save_png(&f, &sp, &kit.palette)?;
        v["texto"] = json!(caminho(&f));
        if !faltam.is_empty() {
            v["sem_desenho"] = json!(faltam);
        }
    }
    let (defeitos, mut conserto) = (kit.defeitos(), vec![]);
    // Com modelo, os ícones que ele já usa valem mais que os do catálogo: podem ter sido retocados.
    let ficha_dele = modelo.as_ref().filter(|m| !m.atlas.is_empty()).map(|m| origem.join(&m.atlas));
    let icones = ficha_dele.map(|f| icones_da_ficha(&f)).unwrap_or_default();
    let mut o = Oficina { p, kit, pasta: pasta.clone(), prefixo, origem, movimentos: None, gente: BTreeMap::new(), mapas: BTreeMap::new(), prontos: BTreeMap::new(), icones, usados: BTreeSet::new(), motivos: BTreeMap::new(), faltam: BTreeMap::new(), avisos: vec![], falta: BTreeMap::new(), atual: String::new() };
    let mut telas: Vec<Value> = vec![];
    let mut amostra: Option<Arte> = None;
    let mut guarda = |(t, c, a): (Value, Vec<String>, Arte)| {
        telas.push(t);
        conserto.extend(c);
        amostra.get_or_insert(a);
    };
    if let Some(t) = modelo {
        let r = nome.map(String::from).unwrap_or_else(|| arquivo.as_ref().map(|a| radical(a).trim_end_matches(".tela").to_string()).unwrap_or_else(|| if t.nome.is_empty() { "tela".into() } else { t.nome.clone() }));
        let fundo = texto(p, "fundo").map_or_else(|| t.fundo.clone(), String::from);
        // Tela mudada à mão: a frase do exemplo que ninguém trocou continua lá.
        let historia = Dados::historia();
        o.atual = t.nome.clone();
        t.cada(|n| if historia.contains(&n.texto) && !so_amostra(p) {
            o.faltou(format!("tela {r}, nó '{}': \"{}\" é do exemplo, da história de outro jogo; escreva o texto deste no .tela.json", n.nome, n.texto));
        });
        guarda(o.tela(Tela { tema, cores: trocadas, fundo, ..t }, &Dados::exemplo("inventario"), &r)?);
    } else if let Some(q) = tem("tela") {
        let mut nomes: Vec<String> = lista(q).map_err(|e| format!("tela: {e}"))?.iter().map(|t| pf_ui::simples(t)).collect();
        if nomes.iter().any(|t| ["todas", "tudo", "all"].contains(&t.as_str())) {
            nomes = pf_ui::TELAS.iter().map(|t| t.0.to_string()).collect();
        }
        if let Some(t) = nomes.iter().find(|t| !pf_ui::TELAS.iter().any(|x| x.0 == **t)) {
            return Err(pf_ui::nao_existe("tela", t, &pf_ui::TELAS.iter().map(|t| t.0).chain(["todas"]).collect::<Vec<_>>()));
        }
        let mut vistos = BTreeSet::new();
        nomes.retain(|t| vistos.insert(t.clone()));
        let (w, h) = texto(p, "resolucao").map(resolucao).transpose()?.unwrap_or((960, 540));
        let (dados, casa) = conteudo(p, &nomes, &mut o)?;
        let casa = inteiro(p, "slot", 22, 80)?.map(|c| c as i32).or(casa);
        for (t, d) in &dados {
            let tela = pf_ui::tela_pronta(t, &o.kit, w, h, casa, d)?;
            let r = match nome {
                Some(n) if nomes.len() == 1 => n.to_string(),
                Some(n) => format!("{n}_{t}"),
                None => t.clone(),
            };
            guarda(o.tela(Tela { fundo: texto(p, "fundo").map_or(tela.fundo, String::from), ..tela }, d, &r)?);
        }
        let partida: Vec<String> = dados.iter().filter_map(|(t, d)| Some(format!("{t} ({})", valores_de_exemplo(t, d, &o.kit, w, h, casa)?.join(", ")))).collect();
        if !partida.is_empty() {
            o.avisar(format!("valores de exemplo, que o jogo troca enquanto roda: {}. Para a tela nascer com outros, ponha em dados", partida.join("; ")));
        }
        let com: Vec<(String, Dados)> = dados.into_iter().map(|(t, d)| if ["inventario", "loja", "hotbar"].contains(&t.as_str()) { (t, d.com_fichas()) } else { (t, d) }).collect();
        let f = pasta.join(format!("{}_dados.json", nome.unwrap_or(if nomes.len() == 1 { &nomes[0] } else { "telas" })));
        let mut r = resumir(&com);
        o.mudar_de_pasta(&mut r, &pasta);
        gravar_json(&f, &r)?;
        v["dados"] = json!(caminho(&f));
    } else {
        let retrato = texto(p, "retrato").map(|q| o.gente(q, 80, 0, gente::Uso::Corpo).map_err(|e| format!("retrato '{q}': {e}"))).transpose()?;
        let a = pf_ui::tela_exemplo(&o.kit, retrato.as_ref().map(|f| (&f.arte.0, &f.arte.1)))?;
        let t = pasta.join(format!("{}_tela.png", o.prefixo));
        io::save_png(&t, &a.0, &a.1)?;
        v["tela"] = json!(caminho(&t));
        amostra = Some(a);
    }
    // Só depois das telas: pedido que dá erro não deixa um kit pela metade na pasta.
    io::save_png(&atlas, &o.kit.atlas, &o.kit.palette)?;
    let ficha = o.ficha(&js)?;
    for (k, campo) in [("fontes", "fnt"), ("icones", "png")] {
        let l: BTreeSet<&str> = ficha[k].as_array().into_iter().flatten().filter_map(|x| x[campo].as_str()).filter(|x| ficha["png"] != **x).collect();
        if !l.is_empty() {
            v[k] = json!(l.into_iter().map(|x| caminho(&pasta.join(x))).collect::<Vec<_>>());
        }
    }
    if let Some(t) = telas.first() {
        v["tela"] = t["png"].clone();
        v["telas"] = json!(telas);
    }
    if !o.avisos.is_empty() {
        v["avisos"] = json!(o.avisos);
    }
    lint::veredito(&mut v, &[]);
    if !defeitos.is_empty() {
        // Com a cor errada, toda letra reclama: basta o conserto da cor.
        conserto.retain(|c| !c.contains("a letra tem contraste"));
    }
    conserto.splice(0..0, defeitos);
    // O retrato que falta em várias telas é um conserto só.
    let mut vistos = BTreeSet::new();
    conserto.retain(|c| vistos.insert(c.clone()));
    if !conserto.is_empty() {
        let n = conserto.len();
        if n > 30 {
            conserto.truncate(30);
            conserto.push(format!("e mais {}: conserte estes e rode de novo", n - 30));
        }
        v["aprovado"] = json!(false);
        v["conserto"] = json!(conserto);
    }
    Ok((v, amostra.and_then(|(s, pal)| export::previa(&s, &pal, 1400))))
}

/// Texto do usuário num painel do tema, na fonte grande; devolve também letras sem desenho.
fn escrever(k: &Kit, s: &str) -> (Sprite, Vec<char>) {
    let f = pf_ui::Fonte::Media;
    let linhas: Vec<String> = s.replace("\\n", "\n").lines().flat_map(|l| pf_ui::quebrar(f, l, 260)).collect();
    let larg = linhas.iter().map(|l| pf_ui::largura(f, l)).max().unwrap_or(0).max(16);
    let (w, h) = (larg + 28, linhas.len().max(1) as i32 * f.linha() + 24);
    let mut out = Sprite::new(w as usize, h as usize);
    k.painel(&mut out, "painel", Rect { x0: 0, y0: 0, x1: w, y1: h });
    let tinta = k.palette.ramp("texto").map(|r| r.idx.clone()).unwrap_or_default();
    let cor = tinta.last().copied().unwrap_or(1);
    let sombra = tinta.first().copied().filter(|&c| c != cor);
    for (i, l) in linhas.iter().enumerate() {
        pf_ui::texto(&mut out, f, 14, 12 + i as i32 * f.linha(), l, cor, sombra);
    }
    let mut faltam: Vec<char> = s.chars().filter(|&c| !c.is_whitespace() && !pf_ui::tem_glifo(f, c)).collect();
    faltam.sort();
    faltam.dedup();
    (out, faltam)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::tests::pasta;
    use crate::geradores::tests::indexado;

    #[test]
    fn ui_avisa_letra_sem_desenho() {
        let d = pasta("ui");
        let (v, _) = ui(&json!({"tema": "madeira", "texto": "Atenção, herói! 漢", "saida": d})).unwrap();
        let (w, h) = indexado(&v["atlas"]);
        indexado(&v["tela"]);
        indexado(&v["texto"]);
        assert_eq!(v["sem_desenho"], json!(["漢"]));
        let j = std::fs::read_to_string(v["json"].as_str().unwrap()).unwrap();
        assert!(j.contains("painel") && w > 0 && h > 0);
        assert!(ui(&json!({"tema": "neon", "saida": d})).is_err());
    }

    fn abre(p: &Path) -> Value {
        io::read_json(p).unwrap()
    }

    /// Os textos que um pedido de verdade traz, para a tela não ficar com os do exemplo.
    fn jogo(mais: Value) -> Value {
        let mut v = json!({"personagem": "Lia", "classe": "Maga", "aviso": "", "missoes": [{"nome": "O poço", "objetivos": ["Achar a corda"]}]});
        v.as_object_mut().unwrap().extend(mais.as_object().unwrap().clone());
        v
    }

    fn conserto(v: &Value) -> Vec<&str> {
        v["conserto"].as_array().into_iter().flatten().filter_map(Value::as_str).collect()
    }

    #[test]
    fn itens_vem_da_pasta_que_o_comando_item_gravou_na_ordem_pedida() {
        let (i, d) = (pasta("ui_itens_prontos"), pasta("ui_com_itens"));
        crate::cmd::executar("item", &json!({"itens": "pergaminho, espada, chave, elmo", "tamanho": 32, "saida": i})).unwrap();
        for de in [i.clone(), i.join("ui_itens_prontos.json"), i.join("icones")].iter().filter(|p| p.exists()) {
            let (v, _) = ui(&json!({"tema": "madeira", "tela": "inventario", "dados": "exemplo", "itens": caminho(de), "saida": d})).unwrap();
            assert_eq!(v["aprovado"], true, "{}: {:?}", caminho(de), conserto(&v));
        }
        let (v, _) = ui(&json!({"tema": "madeira", "tela": "inventario", "itens": caminho(&i), "saida": d})).unwrap();
        let dados = abre(Path::new(v["dados"].as_str().unwrap()));
        let nomes: Vec<&str> = dados["itens"].as_array().unwrap().iter().map(|x| x.as_str().or(x["item"].as_str()).unwrap()).collect();
        assert_eq!(nomes, ["pergaminho", "espada", "chave", "elmo"]);
    }

    #[test]
    fn retrato_em_frase_troca_o_nome_e_o_oficio_do_exemplo() {
        for (f, oficio, mulher) in [("anão guerreiro de barba ruiva", "Anão guerreiro", false), ("maga elfa com cajado", "Maga elfa", true), ("guarda alto, elmo", "Guarda alto", false), ("Órfã mulher de capuz", "Órfã mulher", true)] {
            assert_eq!(quem_e(f), Some((oficio.into(), mulher)), "{f}");
        }
        assert!(quem_e("").is_none());
        let n = ["hud".to_string()];
        let le = |v: Value| conteudo(&v, &n, &mut oficina(&v)).unwrap().0.remove(0).1;
        let d = le(json!({"retrato": "anão guerreiro de barba ruiva"}));
        assert_eq!((d.personagem.as_str(), d.classe.as_str()), ("Herói", "Anão guerreiro"));
        let d = le(json!({"retrato": "x/heroi_idle.json"}));
        assert_eq!((d.personagem.as_str(), d.classe.as_str()), ("Herói", "Aventureiro"));
        let d = le(json!({"retrato": "maga elfa", "dados": {"personagem": "Lia", "classe": "Arquimaga"}}));
        assert_eq!((d.personagem.as_str(), d.classe.as_str()), ("Lia", "Arquimaga"));
    }

    /// Arquivos de `a` que em `b` faltam ou têm outros bytes.
    fn difere(a: &Path, b: &Path) -> Vec<String> {
        let l = std::fs::read_dir(a).unwrap().map(|f| f.unwrap().file_name().to_string_lossy().to_string());
        l.filter(|f| std::fs::read(a.join(f)).ok() != std::fs::read(b.join(f)).ok()).collect()
    }

    #[test]
    fn ui_refaz_os_mesmos_bytes_pelo_modelo_e_pelos_dados() {
        let (a, b, c) = (pasta("ui_ida"), pasta("ui_volta"), pasta("ui_dados"));
        let pede = json!({"tema": "gelo", "tela": "hud", "cores": "moldura=#4a6a8a", "itens": "espada, maçã:12, bomba:4", "retrato": "anão guerreiro de barba ruiva", "dados": jogo(json!({"lugar": "Poço"})), "resolucao": "320x180", "saida": a});
        let (v, _) = ui(&pede).unwrap();
        assert_eq!(v["aprovado"], true, "{:?}", conserto(&v));
        assert_eq!(indexado(&v["tela"]), (320, 180));
        ui(&json!({"modelo": a.join("hud.tela.json"), "saida": b})).unwrap();
        // O modelo não sabe de que conteúdo a tela nasceu: só o de dados não volta.
        assert_eq!(difere(&a, &b), ["hud_dados.json"]);
        ui(&json!({"tema": "gelo", "tela": "hud", "cores": {"moldura": "#4a6a8a"}, "dados": a.join("hud_dados.json"), "resolucao": "320x180", "saida": c})).unwrap();
        assert!(difere(&a, &c).is_empty(), "{:?}", difere(&a, &c));
        // Refeita no lugar, depois de mudar um número, só a tela muda.
        let mut t = abre(&b.join("hud.tela.json"));
        t["nos"].as_array_mut().unwrap().retain(|n| n["nome"] != "aviso");
        gravar_json(&b.join("hud.tela.json"), &t).unwrap();
        let (v, _) = ui(&json!({"modelo": b.join("hud.tela.json")})).unwrap();
        assert_eq!(v["aprovado"], true, "{:?}", conserto(&v));
    }

    #[test]
    fn ui_ficha_descreve_tudo_o_que_a_tela_cita() {
        let d = pasta("ui_ficha");
        // Duas gravações na mesma pasta: a ficha continua servindo às duas telas.
        ui(&json!({"tema": "madeira", "tela": "inventario", "itens": "katana, pocao_vida:5", "resolucao": "384x216", "saida": d})).unwrap();
        let (v, _) = ui(&json!({"tema": "madeira", "tela": "hotbar", "resolucao": "320x180", "saida": d})).unwrap();
        let ficha = abre(Path::new(v["json"].as_str().unwrap()));
        assert_eq!(ficha["png"], "ui_madeira_atlas.png");
        let icones = ficha["icones"].as_array().unwrap();
        for nome in ["inventario", "hotbar"] {
            let j = abre(&d.join(format!("{nome}.tela.json")));
            assert_eq!(j["atlas"], "ui_madeira_atlas.json");
            assert!(d.join(j["fundo"].as_str().unwrap()).is_file(), "{}", j["fundo"]);
            let t = Tela::ler(&j).unwrap();
            t.cada(|n| assert!(n.arquivo.is_empty() || d.join(&n.arquivo).is_file(), "{nome}: {}", n.arquivo));
            for (item, lado) in pf_ui::pedidos(&t) {
                assert_eq!(icones.iter().filter(|i| i["nome"] == *item && i["lado"] == lado).count(), 1, "{nome}: {item} em {lado} px");
            }
        }
        // Cada ícone cabe na folha dele, tem desenho e 1 px livre até os vizinhos.
        let area = |i: &Value| ["x", "y", "w", "h"].map(|k| i["area"][k].as_i64().unwrap() as i32);
        for (k, i) in icones.iter().enumerate() {
            let (s, _) = abrir_imagem(&d.join(i["png"].as_str().unwrap())).unwrap();
            let [x, y, w, h] = area(i);
            let q = Rect { x0: x, y0: y, x1: x + w, y1: y + h };
            assert!(x > 0 && y > 0 && q.x1 < s.w as i32 && q.y1 < s.h as i32 && s.crop(q).count_opaque() > 20, "{i}");
            for o in icones[k + 1..].iter().filter(|o| o["png"] == i["png"]) {
                let [ox, oy, ow, oh] = area(o);
                assert!(ox > q.x1 || x > ox + ow || oy > q.y1 || y > oy + oh, "{i} encosta em {o}");
            }
        }
        for f in ficha["fontes"].as_array().unwrap() {
            let fnt = std::fs::read_to_string(d.join(f["fnt"].as_str().unwrap())).unwrap();
            assert!(fnt.contains(&format!("file={}", f["png"])) && d.join(f["png"].as_str().unwrap()).is_file(), "{f}");
        }
        for i in ficha["itens"].as_array().unwrap() {
            assert!(["esq", "topo", "dir", "base"].iter().all(|k| i["conteudo"][k].is_i64()), "{}", i["nome"]);
            assert_eq!(i["repete"].is_null(), i["fatias"].is_null(), "{}", i["nome"]);
            assert!(i["textura"].as_str().is_none_or(|t| d.join(t).is_file()), "{}", i["nome"]);
        }
    }

    #[test]
    fn ui_reprova_e_diz_o_que_mudar() {
        let d = pasta("ui_erros");
        let roda = |v: Value| {
            let mut p = json!({"tema": "madeira", "dados": "exemplo", "resolucao": "320x180", "saida": d});
            p.as_object_mut().unwrap().extend(v.as_object().unwrap().clone());
            ui(&p).map(|r| r.0)
        };
        // Item que não existe: o resto sai desenhado e a sugestão vem curta, sem o catálogo.
        let v = roda(json!({"tela": "hotbar", "itens": "espada, picaretaa, xyzw"})).unwrap();
        let c = conserto(&v);
        assert!(v["aprovado"] == false && c.len() == 2 && c.iter().all(|l| l.len() < 200), "{c:?}");
        assert!(c[0].contains("Quis dizer 'picareta'?") && c[1].contains("'xyzw'"), "{c:?}");
        // Cor ilegível: um conserto só, com a cor que serve.
        let v = roda(json!({"tela": "hotbar", "cores": "fundo=#808080"})).unwrap();
        let c = conserto(&v);
        assert!(c.len() == 1 && c[0].contains("Troque fundo por #"), "{c:?}");
        // Ícone pronto ampliado tem pixel maior que o da tela.
        let icones = d.join("meus");
        std::fs::create_dir_all(&icones).unwrap();
        let (l, pal) = pf_volume::itens(&[pf_volume::Item::ler("espada").into()], &pf_volume::ItemOpt { tamanho: 16, ..Default::default() }).unwrap();
        io::save_png(icones.join("lamina.png"), &l[0].sprite, &pal).unwrap();
        assert_eq!(roda(json!({"tela": "hotbar", "itens": icones})).unwrap()["aprovado"], true);
        io::save_png(icones.join("lamina.png"), &l[0].sprite.scale_int(2), &pal).unwrap();
        let v = roda(json!({"tela": "hotbar", "itens": icones})).unwrap();
        assert!(conserto(&v).iter().any(|c| c.contains("ampliado 2 vezes") && c.contains("16x16")), "{:?}", conserto(&v));
        // Pedido errado não desenha nada: diz o nome certo.
        for (p, certo) in [
            (json!({"tela": "inventaro"}), "Quis dizer 'inventario'"),
            (json!({"tela": "menu", "fundo": "florestta"}), "Quis dizer 'floresta'"),
            (json!({"tela": "menu", "cores": "mooldura=#fff"}), "Quis dizer 'moldura'"),
            (json!({"tela": "menu", "dados": "{\"titlo\": 1}"}), "Quis dizer 'titulo'"),
            (json!({"tela": "menu", "resolucao": "640"}), "largura x altura"),
            (json!({"tela": "menu", "resolucao": "100x100"}), "240x160"),
            (json!({"itens": "espada", "resolucao": null}), "--tela inventario"),
        ] {
            let e = roda(p).unwrap_err();
            assert!(e.contains(certo), "{e}");
        }
    }

    #[test]
    fn ui_reprova_retrato_que_nao_saiu() {
        let d = pasta("ui_retrato");
        let linha = |mais: &[&str]| {
            let l = [&["ui", "madeira", "--dados", "exemplo", "--resolucao", "320x180", "-o", &caminho(&d)], mais].concat().iter().map(|a| a.to_string()).collect::<Vec<_>>();
            ui(&crate::args::parse(&l).unwrap().1).unwrap().0
        };
        // Falta em três telas e pede um conserto só; as telas saem mesmo assim.
        let v = linha(&["--tela", "inventario,status,barra_de_chefe,menu", "--retrato", "rei.png"]);
        let c = conserto(&v);
        assert!(c.len() == 1 && c[0].contains("'rei.png': o arquivo não existe"), "{c:?}");
        assert_eq!(v["telas"].as_array().unwrap().iter().filter(|t| t["aprovado"] == true).count(), 1, "só o menu não mostra ninguém");
        assert!(d.join("status.png").is_file());
        // Da frase só se entendeu a cor: sairia uma pessoa de vermelho.
        let v = linha(&["--tela", "dialogo", "--retrato", "xyzw vermelho"]);
        assert!(conserto(&v).len() == 1 && conserto(&v)[0].contains("não sei desenhar xyzw."), "{:?}", conserto(&v));
        // Sem os movimentos do projeto não há figura: a opção que a mensagem manda usar existe.
        let v = linha(&["--tela", "status", "--assets", &caminho(&d)]);
        assert!(conserto(&v).len() == 1 && conserto(&v)[0].contains("biblioteca de movimentos"), "{:?}", conserto(&v));
        // Palavra que sobra numa frase entendida também: quem pediu não a veria no desenho.
        let v = linha(&["--tela", "status,menu", "--retrato", "anão guerreiro com qwerty"]);
        assert!(conserto(&v).len() == 1 && conserto(&v)[0].contains("qwerty"), "{:?}", conserto(&v));
    }

    /// Tela com a história do exemplo não é entrega: cada uma diz o que falta escrever, e o que se escreve basta.
    #[test]
    fn texto_do_exemplo_reprova_ate_ser_trocado() {
        let d = pasta("ui_exemplo");
        let roda = |t: &str, dados: Value| {
            let mut p = json!({"tema": "madeira", "tela": t, "resolucao": "480x270", "saida": d});
            if !dados.is_null() { p["dados"] = dados; }
            ui(&p).unwrap().0
        };
        let v = roda("todas", Value::Null);
        // A forma que o conserto dá, com os "..." trocados, é a que aprova.
        let mut dados = Map::new();
        for c in conserto(&v) {
            let (i, f) = (c.find('{').unwrap(), c.rfind('}').unwrap());
            dados.extend(serde_json::from_str::<Value>(&c[i..=f].replace("...", "Teste").replace("uma frase, ou a pasta do personagem", "maga elfa").replace("uma frase", "orc")).unwrap().as_object().unwrap().clone());
        }
        let caem: Vec<&str> = v["telas"].as_array().unwrap().iter().filter(|t| t["aprovado"] == false).map(|t| t["nome"].as_str().unwrap()).collect();
        assert_eq!(caem.len(), pf_ui::TELAS.len() - 1, "só a de opções não conta história: {caem:?}");
        let v = roda("todas", Value::Object(dados));
        assert_eq!(v["aprovado"], true, "{:?}", conserto(&v));
        for (t, _, _, _) in pf_ui::TELAS {
            let j = abre(&d.join(format!("{t}.tela.json"))).to_string();
            assert!(Dados::historia().iter().all(|x| !j.contains(&json!(x).to_string())), "{t}");
        }
        // Vazio esconde, e quem só quer ver o estilo diz isso.
        assert_eq!(roda("hud", json!({"personagem": "", "retrato": "", "lugar": "", "missoes": [], "aviso": ""}))["aprovado"], true);
        assert_eq!(roda("todas", json!("exemplo"))["aprovado"], true);
        // Na tela mudada à mão, o texto que ficou é achado pelo nó.
        let v = ui(&json!({"modelo": d.join("menu.tela.json")})).unwrap().0;
        assert!(conserto(&v).len() == 1 && conserto(&v)[0].contains("Sombras de Valdória"), "{:?}", conserto(&v));
    }

    #[test]
    fn hud_mostra_o_lugar_quem_esta_nele_e_o_mapinha_dele() {
        let d = pasta("ui_lugar");
        let roda = |fundo: &str, dados: Value| {
            let v = ui(&json!({"tema": "sombrio", "tela": "hud", "fundo": fundo, "retrato": "anão guerreiro de barba ruiva", "dados": jogo(dados), "saida": d})).unwrap().0;
            assert_eq!(v["aprovado"], true, "{fundo}: {:?}", conserto(&v));
            assert!(v["telas"][0]["cores"].as_u64().unwrap() <= 255);
            let f = |n: &str| abrir_imagem(&d.join(n)).unwrap();
            let rgb = |a: Arte| a.0.px.iter().map(|&i| if i == 0 { [255, 0, 255] } else { a.1.rgb(i) }).collect::<Vec<_>>();
            (rgb(f("hud_fundo.png")), rgb(f("hud_mapa.png")), v)
        };
        // De cima, à noite: com o lobo e sem ele, o mesmo lugar; o mapinha é o do mapa.
        let (so, mapinha, v) = roda("mapa floresta à noite com acampamento", json!({"cena": []}));
        let (com, outro, _) = roda("mapa floresta à noite com acampamento", json!({"cena": ["lobo cinza"]}));
        let muda = |a: &[[u8; 3]], b: &[[u8; 3]]| a.iter().zip(b).filter(|p| p.0 != p.1).count();
        assert!((300..40_000).contains(&muda(&so, &com)), "{}", muda(&so, &com));
        assert!(muda(&mapinha, &outro) < 60 && !v["avisos"].to_string().contains("lugar"), "{} {}", muda(&mapinha, &outro), v["avisos"]);
        assert_eq!(abre(&d.join("hud_dados.json"))["lugar"], "Floresta");
        // De lado: o chão firme cobre a base inteira, até na paisagem que termina em lago.
        let (_, lago, _) = roda("montanha:dia", json!({}));
        assert!(muda(&mapinha, &lago) > 500);
        // A pasta que o comando mapa gravou vale pelo mapa dela.
        crate::mapa::mapa(&json!({"bioma": "vila", "saida": d.join("vila")})).unwrap();
        let (_, vila, _) = roda(&caminho(&d.join("vila")), json!({}));
        assert!(muda(&mapinha, &vila) > 500);
        assert_eq!(abre(&d.join("hud_dados.json"))["lugar"], "Vila");
        assert!(ui(&json!({"tela": "hud", "fundo": caminho(&d.join("nada")), "saida": d})).is_err_and(|e| e.contains("não existe")));
        // Quem não se sabe desenhar reprova; sobre cor lisa ninguém aparece, e isso é dito.
        let v = ui(&json!({"tema": "sombrio", "tela": "hud", "fundo": "floresta", "dados": {"cena": ["xyzw"]}, "saida": d})).unwrap().0;
        assert!(v["aprovado"] == false && conserto(&v)[0].contains("xyzw"), "{:?}", conserto(&v));
        let v = ui(&json!({"tema": "sombrio", "tela": "hud", "fundo": "#203040", "retrato": "", "dados": jogo(json!({"lugar": "Praia", "cena": ["lobo"]})), "saida": d})).unwrap().0;
        assert!(conserto(&v).len() == 1 && conserto(&v)[0].contains("ninguém é desenhado"), "{:?}", conserto(&v));
    }

    #[test]
    fn lista_dos_dados_com_os_desenhos_da_pasta() {
        let (i, d) = (pasta("ui_desenhos"), pasta("ui_lista"));
        crate::cmd::executar("item", &json!({"itens": "espada, escudo:azul, fruta, tocha", "tamanho": 32, "saida": i})).unwrap();
        let v = ui(&json!({"tema": "madeira", "tela": "hotbar", "resolucao": "640x360", "itens": caminho(&i), "dados": {"itens": "maçã:5, escudo:azul, chave", "retrato": "anã"}, "saida": d})).unwrap().0;
        assert_eq!(v["aprovado"], true, "{:?}", conserto(&v));
        let l = abre(Path::new(v["dados"].as_str().unwrap()));
        assert_eq!((l["itens"][0]["item"].as_str(), l["itens"][0]["quantidade"].as_u64(), l["itens"].as_array().unwrap().len()), (Some("maçã"), Some(5), 3), "{}", l["itens"]);
        assert!(v["avisos"].to_string().contains("ficaram de fora: espada, tocha"), "{}", v["avisos"]);
        // Cada um é o desenho da pasta, não outro feito agora. A tecla e a quantidade tapam um canto dele.
        let (icone, tela) = (abrir_imagem(&i.join("icones/escudo_azul.png")).unwrap(), abrir_imagem(&d.join("hotbar.png")).unwrap());
        let pontos: Vec<(i32, i32, [u8; 3])> = (0..32).flat_map(|y| (0..32).map(move |x| (x, y))).filter(|&(x, y)| icone.0.opaque(x, y)).map(|(x, y)| (x, y, icone.1.rgb(icone.0.get(x, y)))).collect();
        let falta = |x: i32, y: i32| pontos.iter().filter(|p| tela.1.rgb(tela.0.get(x + p.0, y + p.1)) != p.2).take(pontos.len() / 5 + 1).count();
        assert!((200..328).any(|y| (0..608).any(|x| falta(x, y) <= pontos.len() / 5)), "o escudo azul da pasta não está na tela");
        // As duas listas: vale a da opção, e isso é dito.
        let v = ui(&json!({"tema": "madeira", "tela": "hotbar", "itens": "espada, chave", "dados": {"itens": "fruta"}, "saida": d})).unwrap().0;
        assert!(v["avisos"].to_string().contains("deixada de lado"), "{}", v["avisos"]);
        assert!(ui(&json!({"tema": "madeira", "tela": "hotbar", "itens": "nada/icones", "saida": d})).is_err_and(|e| e.contains("não existe")));
    }

    #[test]
    fn retrato_sai_da_pasta_do_personagem() {
        let (h, d) = (pasta("ui_heroi"), pasta("ui_pasta"));
        crate::cmd::executar("criar", &json!({"pedido": "maga elfa de cabelo branco, com cajado", "acoes": "idle", "direcoes": "s", "saida": h, "assets": Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")})).unwrap();
        let roda = |quem: &str| ui(&json!({"tema": "gelo", "tela": "status", "retrato": quem, "dados": jogo(json!({})), "saida": d})).unwrap().0;
        let v = roda(&caminho(&h));
        assert_eq!(v["aprovado"], true, "{:?}", conserto(&v));
        let corpo = |n: &str| abrir_imagem(&d.join(n)).unwrap().0.px;
        let da_pasta = corpo("status_retrato.png");
        assert_eq!(roda("maga elfa de cabelo branco, com cajado")["aprovado"], true);
        assert!(da_pasta == corpo("status_retrato.png"), "a pasta e a frase são a mesma pessoa");
        let v = roda("nao/existe");
        assert!(v["aprovado"] == false && conserto(&v)[0].contains("a pasta não existe"), "{:?}", conserto(&v));
    }

    /// A cara do bicho enche o quadro, por menor que ele seja no jogo; quem não tem cabeça aparece inteiro.
    #[test]
    fn retrato_de_criatura_enche_o_quadro() {
        let v = json!({});
        let mut o = oficina(&v);
        let vazio = o.retrato("", 40, 40, true).0;
        for quem in ["lobo cinza", "dragão vermelho", "galinha", "cobra", "gosma verde", "olho voador", "mímico"] {
            let s = o.retrato(quem, 40, 40, true).0;
            let n = s.px.iter().zip(&vazio.px).filter(|(a, b)| a != b).count();
            assert!(n > 40 * 40 * 3 / 10, "{quem}: {n} px");
        }
    }

    #[test]
    fn ui_conta_o_nome_de_quem_foi_pedido_por_sinonimo() {
        let (d, _) = conteudo(&json!({"itens": "maçã, espada, rubi, escudo:azul"}), &["loja".into()], &mut oficina(&json!({}))).unwrap();
        let ficha = |i: &str| d[0].1.ficha(i);
        assert_eq!((ficha("maçã"), ficha("espada")), (pf_ui::ficha("fruta"), pf_ui::ficha("espada")));
        assert_eq!((ficha("rubi").nome.as_str(), ficha("rubi").tipo), ("Rubi", pf_ui::ficha("gema").tipo));
        assert_eq!(ficha("escudo:azul"), pf_ui::ficha("escudo"));
    }

    fn oficina(p: &Value) -> Oficina<'_> {
        Oficina { p, kit: pf_ui::kit("").unwrap(), pasta: PathBuf::new(), prefixo: String::new(), origem: PathBuf::new(), movimentos: None, gente: BTreeMap::new(), mapas: BTreeMap::new(), prontos: BTreeMap::new(), icones: BTreeMap::new(), usados: BTreeSet::new(), motivos: BTreeMap::new(), faltam: BTreeMap::new(), avisos: vec![], falta: BTreeMap::new(), atual: String::new() }
    }
}
