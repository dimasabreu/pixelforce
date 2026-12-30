//! O que se vê atrás e dentro da interface: cripta, paisagem ou mapa, com gente em pé no chão dele, e o mapinha do lugar.

use super::gente::{Figura, Uso};
use super::{abrir_imagem, Arte, Oficina};
use crate::cmd::TIRE;
use crate::export::caminho;
use crate::lint;
use pf_core::{io, Palette, Rect, Res, Rgb};
use pf_map::{CenaOpt, FraseMapa, Gente, Pedido, Pronto};
use pf_ui::{Dados, Marca, Miniatura, No, Tela};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Vista de lado na cripta: (tela, centro de cada um em fração da largura, pés abaixo da linha do piso em alturas do herói).
const NA_CRIPTA: [(&str, [f32; 2], [f32; 2]); 4] = [
    ("hud", [0.44, 0.56], [0.22, 0.26]),
    ("dialogo", [0.30, 0.48], [0.24, 0.24]),
    ("barra_de_chefe", [0.30, 0.62], [1.0, 1.1]),
    ("hotbar", [0.20, 0.34], [0.55, 0.55]),
];
/// Do pé à base do desenho, na paisagem, quando a interface não cobre essa linha.
const CHAO: i32 = 11;
/// Telas que mostram gente no cenário.
pub(super) const COM_GENTE: [&str; 4] = ["hud", "hotbar", "dialogo", "barra_de_chefe"];

/// O lugar pedido em `fundo`, ainda sem ninguém.
pub(super) enum Cenario {
    Liso,
    Imagem(Arte),
    Cripta,
    Paisagem(Box<CenaOpt>),
    Mapa(Rc<Pronto>),
}

/// O que fica atrás da interface: a cor de cada pixel (`None` = nada ali) e se é de gente.
pub(super) struct Fundo {
    w: usize,
    px: Vec<Rgb>,
    gente: Vec<bool>,
    /// Imagem de fora com pixel vazio: entra como veio.
    pronta: Option<Arte>,
    /// Onde estão o herói e os outros, em pixels do mapa.
    no_mapa: Vec<(i32, i32)>,
    /// Quem está em cena é bicho ou inimigo?
    hostil: Vec<bool>,
}

impl Fundo {
    fn de(a: Arte) -> Fundo {
        let vazia = a.0.px.contains(&0);
        Fundo { w: a.0.w, px: a.0.px.iter().map(|&i| a.1.rgb(i)).collect(), gente: vec![false; a.0.px.len()], pronta: vazia.then_some(a), no_mapa: vec![], hostil: vec![] }
    }

    /// O desenho com no máximo `vaga` cores; gente perde cor por último.
    pub(super) fn fechar(self, vaga: usize) -> Arte {
        if let Some(a) = self.pronta {
            return a;
        }
        let (s, p, _) = pf_core::reduzir(&self.px, self.w, vaga.max(24), |i| if self.gente[i] { 6.0 } else { 1.0 });
        (s, p)
    }
}

/// Áreas da tela que a interface ocupa. Grupo sem peça conta só pelo que tem dentro.
pub(crate) fn ocupado(t: &Tela) -> Vec<Rect> {
    fn junta(n: &No, x: i32, y: i32, v: &mut Vec<Rect>) {
        let (x, y) = (x + n.x.unwrap_or(0), y + n.y.unwrap_or(0));
        if n.tipo == "grupo" && n.peca.is_empty() {
            n.filhos.iter().for_each(|f| junta(f, x, y, v));
        } else {
            v.push(Rect { x0: x - 3, y0: y - 3, x1: x + n.w + 3, y1: y + n.h + 3 });
        }
    }
    let mut v = vec![];
    t.nos.iter().for_each(|n| junta(n, 0, 0, &mut v));
    v
}

/// Quem entra em cena: quem é, altura em alturas do herói e para onde olha. O primeiro é o principal.
fn elenco(tela: &str, d: &Dados) -> Vec<(String, f32, i32)> {
    let mut l = match tela {
        "hud" | "hotbar" => vec![(d.retrato.clone(), 1.0, 45)],
        "dialogo" => vec![(d.retrato.clone(), 1.0, 60), (d.falas.first().map(|f| f.retrato.clone()).unwrap_or_default(), 1.0, -45)],
        "barra_de_chefe" => vec![(d.retrato.clone(), 1.0, 60), (d.chefe.retrato.clone(), 1.8, -45)],
        _ => return vec![],
    };
    l.extend(d.cena.iter().map(|c| (c.clone(), 1.0, -45)));
    l
}

/// Alguém além do que o exemplo já traz.
fn pediu_gente(t: &Tela, d: &Dados) -> bool {
    !d.cena.is_empty() && d.cena != Dados::exemplo(&t.nome).cena
}

fn cruza(a: Rect, b: &Rect) -> bool {
    a.x0 < b.x1 && b.x0 < a.x1 && a.y0 < b.y1 && b.y0 < a.y1
}

/// Medida do corpo, contada do pé: a arma estendida para o lado conta pela metade. Objeto tem de aparecer inteiro.
fn corpo(f: &Figura) -> (i32, i32) {
    let parte = if f.coisa { 5 } else { 4 };
    f.arte.0.bbox().map_or((8, 8), |b| ((b.w() * parte / 5).max(8), (f.pivo.1 - b.y0).max(8)))
}

/// O .json do mapa ou da paisagem que está numa pasta.
fn lugar_da_pasta(p: &Path) -> Option<PathBuf> {
    let mut l: Vec<PathBuf> = std::fs::read_dir(p).ok()?.flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e == "json")).collect();
    l.sort();
    l.into_iter().find(|f| io::read_json(f).is_ok_and(|v| ["mapa", "paisagem"].contains(&v["pixelforce"]["tipo"].as_str().unwrap_or(""))))
}

impl Oficina<'_> {
    /// Pasta de mapa ou paisagem vale pelo .json dela; o resto fica como veio. Pasta sem lugar nenhum e com nome de tema
    /// ("floresta") continua sendo a frase.
    fn sem_pasta(&self, receita: &str) -> Res<String> {
        let receita = receita.trim();
        let arq = self.arquivo(receita);
        if receita.is_empty() || arq.is_file() || [".png", ".json"].iter().any(|e| receita.to_lowercase().ends_with(e)) {
            return Ok(receita.into());
        }
        if let Some(f) = lugar_da_pasta(&arq) {
            return Ok(caminho(&f));
        }
        if receita.contains(['/', '\\']) {
            return Err(format!("fundo: {receita} {}. Use a pasta que o comando mapa ou paisagem gravou", if arq.is_dir() { "não tem mapa nem paisagem" } else { "não existe" }));
        }
        Ok(receita.into())
    }

    /// Altura do herói na tela, e se ele já veio desenhado.
    fn heroi(&mut self, d: &Dados, w: i32, h: i32) -> (i32, bool) {
        let (w, h) = (w as f32, h as f32);
        let livre = (0.23 * w.min(h * 1.2).min(h)) as i32;
        self.altura_pronta(&d.retrato).map_or((livre, false), |a| (a, true))
    }

    /// Mapa de uma frase, com o tile que combina com o herói.
    fn mapa_da_frase(&mut self, f: FraseMapa, heroi: i32) -> Res<Rc<Pronto>> {
        let tile = pf_map::tile_para(heroi as i64);
        if !f.sobrou.is_empty() {
            self.faltou(format!("mapa: fora do desenho: {}. {TIRE}", f.sobrou.join(", ")));
        }
        let chave = format!("{} {} {:?} {:?} {:?} {:?} {:?} {tile}", f.bioma, f.hora, f.com, f.sem, f.quer, f.tira, f.tamanho);
        if let Some(m) = self.mapas.get(&chave) {
            return Ok(m.clone());
        }
        let (w, h) = f.tamanho.unwrap_or((44, 30));
        let q = Rc::new(pf_map::automatico(&Pedido { bioma: f.bioma, tile, w, h, semente: 7, hora: f.hora, com: Some(f.com).filter(|c| !c.is_empty()), sem: f.sem, quer: f.quer, vem: f.vem, tira: f.tira })?);
        self.mapas.insert(chave, q.clone());
        Ok(q)
    }

    /// O que `receita` pede: "cripta", "floresta:noite" (de lado), "mapa vila à noite" (de cima), um .json do programa ou um .png.
    fn cenario(&mut self, receita: &str, w: i32, h: i32, d: &Dados) -> Res<Cenario> {
        let receita = &self.sem_pasta(receita)?;
        let baixo = receita.to_lowercase();
        if receita.is_empty() || receita.starts_with('#') {
            return Ok(Cenario::Liso);
        }
        if baixo == "cripta" {
            return Ok(Cenario::Cripta);
        }
        if baixo.ends_with(".png") {
            let a = abrir_imagem(&self.arquivo(receita))?;
            if a.0.w < w as usize || a.0.h < h as usize {
                self.avisar(format!("fundo: {receita} tem {}x{} e a tela {w}x{h}; o que falta fica liso", a.0.w, a.0.h));
            }
            return Ok(Cenario::Imagem(a));
        }
        let lado = |o: CenaOpt| Cenario::Paisagem(Box::new(CenaOpt { w: (w as usize).clamp(160, 1280), h: (h as usize).clamp(96, 720), quadros: 1, ..o }));
        if baixo.ends_with(".json") {
            let arq = self.arquivo(receita);
            let v = io::read_json(&arq)?;
            let pf = &v["pixelforce"];
            if let Some(q) = crate::mapa::pronto(&arq, &v)? {
                return Ok(Cenario::Mapa(Rc::new(q)));
            }
            if pf["tipo"] == "paisagem" {
                let c = |k: &str| pf[k].as_str().unwrap_or("").to_string();
                let sem = pf["sem"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect();
                return Ok(lado(CenaOpt { tema: c("tema"), hora: c("hora"), marco: c("marco"), arvore: c("arvore"), sem, seed: pf["semente"].as_u64().unwrap_or(7) as u32, ..Default::default() }));
            }
            return Err(format!("fundo: {receita} não é mapa nem paisagem. Use o .json que o comando mapa ou paisagem gravou"));
        }
        let frase = receita.replace(':', " ");
        let palavras: Vec<String> = frase.split_whitespace().map(pf_volume::limpar_nome).collect();
        // Quem diz mapa quer a vista de cima; o nome sozinho de um tema é a paisagem dele.
        let de_cima = palavras.iter().any(|p| ["mapa", "cima", "topdown", "top_down"].contains(&p.as_str()));
        let mapa = pf_map::ler_frase_de_mapa(&frase);
        let temas: Vec<&str> = ["cripta"].into_iter().chain(pf_map::temas().into_iter().map(|t| t.0)).collect();
        if !de_cima {
            let (tema, hora) = receita.split_once(':').unwrap_or((receita, "dia"));
            if temas.contains(&tema) {
                return Ok(lado(CenaOpt { tema: tema.into(), hora: hora.into(), ..Default::default() }));
            }
            let base = CenaOpt { hora: "dia".into(), ..Default::default() };
            if let Some((o, sobrou)) = pf_map::ler_frase_de_paisagem(&frase, &base).filter(|x| mapa.as_ref().is_none_or(|m| x.1.len() <= m.sobrou.len())) {
                if !sobrou.is_empty() && palavras.len() == sobrou.len() {
                    return Err(self.sem_fundo(tema, &temas));
                }
                if !sobrou.is_empty() {
                    self.faltou(format!("fundo: fora do desenho: {}. {TIRE}", sobrou.join(", ")));
                }
                return Ok(lado(o));
            }
        }
        match mapa {
            Some(f) => {
                let alto = self.heroi(d, w, h).0;
                Ok(Cenario::Mapa(self.mapa_da_frase(f, alto)?))
            }
            None if de_cima => Err(format!("fundo: '{receita}' não diz que mapa é. Use mapa e um bioma: {}", pf_map::biomas().iter().map(|b| b.0).collect::<Vec<_>>().join(", "))),
            None => Err(self.sem_fundo(receita.split(':').next().unwrap_or(receita), &temas)),
        }
    }

    /// Nome para o lugar do fundo, quando ninguém deu um.
    pub(super) fn nome_do_lugar(&self, receita: &str) -> Option<&'static str> {
        const NOMES: [(&str, &str); 12] = [
            ("floresta", "Floresta"), ("outono", "Bosque de outono"), ("neve", "Campos gelados"), ("deserto", "Deserto"), ("vila", "Vila"), ("cemiterio", "Cemitério"),
            ("masmorra", "Masmorra"), ("campo", "Campos"), ("montanha", "Montanhas"), ("costa", "Costa"), ("ruinas", "Ruínas"), ("cripta", "Cripta"),
        ];
        let receita = &self.sem_pasta(receita).ok()?;
        let frase = if receita.ends_with(".json") {
            let pf = io::read_json(&self.arquivo(receita)).ok()?["pixelforce"].take();
            pf["bioma"].as_str().or(pf["tema"].as_str())?.to_string()
        } else {
            receita.replace(':', " ")
        };
        let achado = pf_map::ler_frase_de_mapa(&frase).map(|m| m.bioma.to_string()).or_else(|| pf_map::ler_frase_de_paisagem(&frase, &CenaOpt::default()).map(|p| p.0.tema)).unwrap_or(frase);
        NOMES.iter().find(|n| n.0 == achado).map(|n| n.1)
    }

    fn sem_fundo(&self, tema: &str, temas: &[&str]) -> String {
        format!("{}, com a hora depois de dois-pontos (floresta:noite); de cima, \"mapa vila à noite\"; ou o .json de um mapa ou paisagem, um .png ou uma cor #rrggbb", pf_ui::nao_existe("fundo", tema, temas))
    }

    /// Objeto do cenário pelo nome ("bau", "fogueira"): no mapa, com a arte do bioma; de lado, o ícone grande.
    fn objeto(&mut self, nome: &str, heroi: i32, mapa: Option<&Pronto>) -> Option<Figura> {
        let limpo = pf_volume::limpar_nome(nome);
        if let Some(m) = mapa {
            let familia = pf_map::familias().into_iter().find(|f| f.0 == limpo)?.0;
            let (pal, artes) = pf_map::soltos(m.mapa.receita.nome, m.mapa.tileset.tile, familia).ok()?;
            let a = artes.into_iter().next()?;
            return Some(Figura::parada((a.quadros.into_iter().next()?, pal), a.pivo));
        }
        let item = pf_volume::achar_nome(&limpo, &pf_volume::ITENS.map(|i| i.0))?;
        let opt = pf_volume::ItemOpt { tamanho: (heroi * 56 / 100).clamp(16, 96) as usize, ..Default::default() };
        let (l, pal) = pf_volume::itens(&[pf_volume::Item::ler(item).into()], &opt).ok()?;
        let s = l.into_iter().next()?.sprite;
        let pivo = s.bbox().map(|b| ((b.x0 + b.x1) / 2, b.y1))?;
        Some(Figura::parada((s, pal), pivo))
    }

    /// Desenha quem a tela mostra em cena. Quem não sai vai para o conserto.
    fn atores(&mut self, tela: &str, d: &Dados, heroi: i32, mapa: Option<&Pronto>) -> Vec<(Figura, bool)> {
        let mut v = vec![];
        for (k, (quem, alto, giro)) in elenco(tela, d).into_iter().enumerate().filter(|x| !x.1 .0.trim().is_empty()) {
            let de_objeto = if k > 0 && !quem.contains(' ') && !quem.contains('.') { self.objeto(&quem, heroi, mapa) } else { None };
            let hostil = k > 0 && de_objeto.is_none() && tela != "dialogo";
            match de_objeto.map_or_else(|| self.gente(&quem, (alto * heroi as f32).round() as i32, giro, Uso::Cena), Ok) {
                Ok(f) => v.push((f, hostil)),
                Err(e) => drop(self.faltam.insert(quem, e)),
            }
        }
        v
    }

    /// O cenário inteiro, com a gente da tela no chão dele.
    pub(super) fn fundo(&mut self, t: &Tela, d: &Dados) -> Res<Option<(Cenario, Fundo)>> {
        let (w, h) = (t.largura, t.altura);
        let c = self.cenario(&t.fundo, w, h, d)?;
        let (mut heroi, pronto) = self.heroi(d, w, h);
        let livre = ocupado(t);
        let tapado = |r: Rect| livre.iter().any(|o| cruza(r, o));
        if matches!(c, Cenario::Liso | Cenario::Imagem(_)) && pediu_gente(t, d) {
            self.faltou(format!("tela {}: ninguém é desenhado sobre cor lisa ou .png. Para mostrar {}, use em fundo a cripta, uma paisagem ou um mapa", t.nome, d.cena.join(" e ")));
        }
        let f = match &c {
            Cenario::Liso => return Ok(None),
            Cenario::Imagem(a) => Fundo::de(a.clone()),
            Cenario::Cripta => {
                let mut a = Fundo::de(pf_ui::cripta(w, h)?);
                // Em tela baixa a caixa de atalhos taparia os pés da figura.
                if let Some((_, xs, ys)) = NA_CRIPTA.iter().find(|p| p.0 == t.nome && (t.nome != "hotbar" || h >= 230)) {
                    let piso = pf_ui::chao_da_cripta(w, h);
                    for (k, (f, _)) in self.atores(&t.nome, d, heroi, None).iter().enumerate() {
                        let x = xs.get(k).copied().unwrap_or(xs[1] + 0.13 * (k as f32 - 1.0));
                        a.pintar(f, (x * w as f32) as i32, piso + (ys[k.min(1)] * heroi as f32) as i32);
                    }
                }
                a
            }
            Cenario::Paisagem(o) => self.de_lado(o, t, d, heroi, &tapado)?,
            Cenario::Mapa(m) => {
                if !pronto {
                    heroi = m.mapa.tileset.tile as i32 * 5 / 2;
                }
                self.de_cima(m, t, d, heroi, &tapado)
            }
        };
        Ok(Some((c, f)))
    }

    /// Quem foi pedido em `cena` e não apareceu reprova; o herói que a tela põe por conta própria só avisa.
    fn sem_lugar(&mut self, t: &Tela, d: &Dados, diz: &str) {
        let diz = format!("tela {}: {diz}", t.nome);
        if pediu_gente(t, d) { self.faltou(diz) } else { self.avisar(diz) }
    }

    /// Paisagem: todos pisam na mesma linha, em chão firme. Se a interface cobre a base da tela, o chão começa acima dela.
    fn de_lado(&mut self, o: &CenaOpt, t: &Tela, d: &Dados, heroi: i32, tapado: &dyn Fn(Rect) -> bool) -> Res<Fundo> {
        let (w, h, alto) = (t.largura, t.altura, o.h as i32);
        let atores = self.atores(&t.nome, d, heroi, None);
        let quer: &[f32] = match t.nome.as_str() { "hud" => &[0.22, 0.33, 0.70, 0.82], "hotbar" => &[0.16, 0.28, 0.72, 0.84], "dialogo" => &[0.30, 0.48, 0.62, 0.74], _ => &[0.30, 0.62, 0.78, 0.46] };
        // Um lugar para cada um na linha `y`: o livre mais perto do que se quer.
        let na_linha = |y: i32| -> Option<Vec<i32>> {
            let mut v: Vec<i32> = vec![];
            for (k, (f, _)) in atores.iter().enumerate().take(quer.len()) {
                let (cw, ch) = corpo(f);
                let x0 = (quer[k] * w as f32) as i32;
                let serve = |x: &i32| {
                    let r = Rect { x0: x - cw / 2, y0: y - ch, x1: x + cw / 2, y1: y + 3 };
                    r.x0 >= 2 && r.x1 <= w - 2 && r.y0 >= 2 && !tapado(r) && v.iter().enumerate().all(|(j, q)| (x - q).abs() * 2 > cw + corpo(&atores[j].0).0 + 8)
                };
                v.push((0..w / 5).flat_map(|p| [x0 - p, x0 + p]).find(serve)?);
            }
            Some(v)
        };
        let pisa = pf_map::PISADA as i32;
        let achado = if atores.is_empty() { None } else { (alto / 2 + pisa..=alto.min(h) - CHAO).rev().find_map(|y| na_linha(y).map(|x| (y, x))) };
        if achado.is_none() && !atores.is_empty() {
            self.sem_lugar(t, d, "não há lugar livre para mostrar quem está em cena; use outra paisagem ou um mapa, ou tire alguém");
        }
        let chao = achado.as_ref().map_or(o.chao, |a| (alto - a.0 + pisa) as usize);
        let c = pf_map::paisagem(&CenaOpt { chao, ..o.clone() })?;
        let q = c.anim.frames.into_iter().next().ok_or("fundo vazio")?.sprite;
        let mut a = Fundo::de((q, c.palette));
        if let Some((y, xs)) = achado {
            atores.iter().zip(xs).for_each(|((f, _), x)| a.pintar(f, x, y));
        }
        Ok(a)
    }

    /// Mapa: a câmera para onde há o que ver, com a gente em volta.
    fn de_cima(&mut self, m: &Pronto, t: &Tela, d: &Dados, heroi: i32, tapado: &dyn Fn(Rect) -> bool) -> Fundo {
        let (w, h) = (t.largura, t.altura);
        let (mw, mh) = (m.mapa.largura_px() as i32, m.mapa.altura_px() as i32);
        if mw < w || mh < h {
            self.avisar(format!("fundo: o mapa tem {mw}x{mh} px e a tela {w}x{h}; o que falta fica liso"));
        }
        let mut atores = self.atores(&t.nome, d, heroi, Some(m));
        let mut palco = None;
        while !atores.is_empty() && palco.is_none() {
            let corpos: Vec<(i32, i32)> = atores.iter().map(|a| corpo(&a.0)).collect();
            palco = m.mapa.palco(&corpos, (w, h), false, tapado);
            if palco.is_none() {
                atores.pop();
                self.sem_lugar(t, d, "nem todos couberam no mapa atrás da interface; tire alguém de cena ou use um mapa mais aberto");
            }
        }
        // Sem ninguém em cena, o meio do mapa ou o lugar mais vistoso dele.
        let palco = palco.or_else(|| m.mapa.palco(&[(heroi / 3, heroi)], (w, h), false, &|_| false).map(|p| pf_map::Palco { pes: vec![], ..p }));
        let canto = palco.as_ref().map_or(((mw - w).max(0) / 2, (mh - h).max(0) / 2), |p| p.canto);
        let r = Rect { x0: canto.0, y0: canto.1, x1: (canto.0 + w).min(mw), y1: (canto.1 + h).min(mh) };
        let pes = palco.map(|p| p.pes).unwrap_or_default();
        let gente: Vec<Gente> = atores.iter().zip(&pes).map(|(a, p)| Gente { sprite: &a.0.arte.0, paleta: &a.0.arte.1, pivo: a.0.pivo, pe: *p }).collect();
        let (px, e_gente) = m.mapa.cena(r, &gente);
        Fundo { w: r.w() as usize, px, gente: e_gente, pronta: None, hostil: atores.iter().map(|a| a.1).collect(), no_mapa: pes }
    }

    /// O mapinha: o do mapa que está no fundo, o que os dados pedem ou o do lugar que a paisagem mostra.
    pub(super) fn mapinha(&mut self, lado: i32, d: &Dados, atras: Option<&(Cenario, Fundo)>) -> Res<Arte> {
        let pedido = d.minimapa.trim().to_string();
        if pedido.to_lowercase().ends_with(".png") {
            let a = abrir_imagem(&self.arquivo(&pedido))?;
            if lint::ampliacao(&[&a.0]) > 1 || a.0.w as i32 != lado || a.0.h as i32 != lado {
                self.avisar(format!("minimapa: {pedido} tem {}x{} e o lugar dele é {lado}x{lado}; passe a frase ou o .json do mapa que o programa o desenha na medida", a.0.w, a.0.h));
            }
            return Ok(a);
        }
        let (m, quem) = match (pedido.is_empty(), atras) {
            (false, _) => {
                let q = if pedido.ends_with(".json") || pedido.contains("mapa") { pedido.clone() } else { format!("mapa {pedido}") };
                match self.cenario(&q, 640, 360, d).map_err(|e| e.replacen("fundo:", "minimapa:", 1))? {
                    Cenario::Mapa(m) => (m, vec![]),
                    _ => return Err(format!("minimapa: '{pedido}' não é um mapa. Use a frase dele (\"floresta com lago\") ou o .json que o comando mapa gravou")),
                }
            }
            (true, Some((Cenario::Mapa(m), f))) => (m.clone(), f.no_mapa.iter().copied().zip(f.hostil.iter().copied()).collect()),
            (true, Some((Cenario::Paisagem(o), _))) => {
                let f = match o.tema.as_str() {
                    "floresta" => "floresta",
                    "deserto" => "deserto",
                    "costa" => "campo com lago",
                    "ruinas" => "campo com ruinas",
                    _ => "campo com rio, ponte e plato",
                };
                (self.mapa_da_frase(pf_map::ler_frase_de_mapa(f).unwrap_or_default(), 40)?, vec![])
            }
            (true, _) => return Ok(pf_ui::minimapa(&self.kit, lado)),
        };
        let passo = (m.mapa.tileset.tile / 2).max(1);
        let (w, h, cores) = m.mapa.miniatura(passo);
        let casa = |x: f32, y: f32| ((x * 2.0) as i32, (y * 2.0) as i32);
        let ponto = |n: &str| m.mapa.modelo.pontos.iter().find(|p| p.nome == n).map(|p| casa(p.x, p.y));
        let mut marcas: Vec<(Marca, i32, i32)> = vec![];
        marcas.extend(ponto("saida").map(|p| (Marca::Saida, p.0, p.1)));
        marcas.extend(ponto("bau").map(|p| (Marca::Achado, p.0, p.1)));
        let eu = quem.first().map(|q| (q.0 .0 / passo as i32, q.0 .1 / passo as i32)).or_else(|| ["praca", "fogueira", "achado", "entrada"].iter().find_map(|n| ponto(n))).unwrap_or((w as i32 / 2, h as i32 / 2));
        marcas.push((Marca::Jogador, eu.0, eu.1));
        marcas.extend(quem.iter().skip(1).filter(|q| q.1).map(|q| (Marca::Inimigo, q.0 .0 / passo as i32, q.0 .1 / passo as i32)));
        Ok(pf_ui::minimapa_de(&self.kit, lado, &Miniatura { w: w as i32, h: h as i32, cores, marcas }))
    }
}

impl Fundo {
    /// Põe uma figura no chão, com o pé em (x, y) e a sombra na cor mais escura que o cenário já tem.
    fn pintar(&mut self, f: &Figura, x: i32, y: i32) {
        let Some(b) = f.arte.0.bbox() else { return };
        let (w, h) = (self.w as i32, (self.px.len() / self.w.max(1)) as i32);
        let mut cores = self.px.clone();
        cores.sort_unstable();
        cores.dedup();
        let pal = Palette { colors: std::iter::once([255, 0, 255]).chain(cores.into_iter().take(255)).collect(), ramps: vec![] };
        // Figura larga demais para o pé (baú, bicho) faz sombra pelo corpo.
        let (rx, ry) = ((b.w() as f32 * 0.40).max(4.0), (b.w() as f32 * 0.10).max(3.0));
        let em = |x: i32, y: i32| (x >= 0 && y >= 0 && x < w && y < h).then(|| (y * w + x) as usize);
        for j in -ry as i32..=ry as i32 {
            for i in -rx as i32..=rx as i32 {
                if let Some(k) = em(x + i, y - 2 + j).filter(|_| (i as f32 / rx).powi(2) + (j as f32 / ry).powi(2) <= 1.0) {
                    self.px[k] = pal.rgb(pal.nearest(self.px[k].map(|c| (c as f32 * 0.45) as u8)));
                }
            }
        }
        for j in b.y0..b.y1 {
            for i in b.x0..b.x1 {
                let v = f.arte.0.get(i, j);
                if let Some(k) = em(x - f.pivo.0 + i, y - f.pivo.1 + j).filter(|_| v != 0) {
                    (self.px[k], self.gente[k]) = (f.arte.1.rgb(v), true);
                }
            }
        }
    }
}
