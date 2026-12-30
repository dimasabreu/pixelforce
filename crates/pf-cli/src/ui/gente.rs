//! Quem aparece na interface: o rosto no quadro do retrato e o corpo em pé no cenário. Vem de uma frase, de um pedido ou
//! de um personagem já feito pelo programa; neste caso o retrato é refeito das formas dele, no tamanho do quadro.

use super::{abrir_imagem, Arte, Oficina, COMO_RETRATO};
use crate::cmd::{biblioteca, TIRE};
use crate::export;
use pf_core::{io, Palette, Res, Sprite};
use pf_motion::Clip;
use pf_volume::{Bicho, BichoOpt, Conjunto, Ficha, Modelo, Mov, Pedido, PedidoBicho, VolOpt};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Alguém desenhado.
#[derive(Clone)]
pub(super) struct Figura {
    pub arte: Arte,
    /// Ponto que pisa no chão.
    pub pivo: (i32, i32),
    /// Linha em que começa o crânio, quando se sabe: acima dela é cabelo ou chapéu.
    pub cranio: Option<i32>,
    /// Refeito em qualquer altura; folha e imagem prontas têm a delas.
    elastica: bool,
    /// Baú, fogueira: não é gente nem bicho.
    pub coisa: bool,
}

impl Figura {
    /// Coisa que já vem desenhada, sem outra altura.
    pub(super) fn parada(arte: Arte, pivo: (i32, i32)) -> Figura {
        Figura { arte, pivo, cranio: None, elastica: false, coisa: true }
    }
}

/// Para que serve o desenho.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Uso {
    /// De perto, no quadro do retrato.
    Busto,
    /// Corpo inteiro, no quadro.
    Corpo,
    /// Em pé no cenário: quem já tem folha entra como ela é no jogo.
    Cena,
}

/// De onde sai o desenho.
enum Fonte {
    Pedido(Box<Pedido>),
    Modelo(Box<Modelo>),
    Bicho(Box<Bicho>),
    Malha(Box<Ficha>, PathBuf),
    Folha(PathBuf),
    Imagem(PathBuf),
}

/// Pedido na altura do quadro. De perto, corpo de quatro cabeças: o rosto enche o quadro sem a pessoa virar outra.
fn no_tamanho(d: Pedido, altura: i32, busto: bool) -> Res<Modelo> {
    let cabecas = if busto && d.cabecas == 0.0 { 4.0 } else { d.cabecas };
    Ok(pf_volume::criar(&Pedido { altura: altura as f32, cabecas, ..d })?.modelo)
}

/// O primeiro quadro do bicho parado, sem a sombra: quem compõe a cena desenha a dela.
fn bicho_parado(b: &Bicho, giro: i32) -> Res<(Sprite, Palette, (i32, i32))> {
    let (l, pal) = pf_volume::animar_bicho(b, "idle", &[giro as f32], &BichoOpt { sombra: false, ..Default::default() })?;
    let a = l.into_iter().next().ok_or("nenhum quadro")?.0;
    Ok((a.frames.into_iter().next().ok_or("nenhum quadro")?.sprite, pal, a.pivot))
}

/// A cara do bicho enchendo o quadro, com o corpo atrás dela, e a linha em que o desenho começa.
fn cara_de_bicho(b: &Bicho, w: i32, h: i32) -> Res<(Arte, Option<i32>)> {
    let so = pf_volume::so_a_cabeca(b);
    let desenha = |b: &Bicho, altura: f32| -> Res<_> {
        let (s, pal, pivo) = bicho_parado(&Bicho { altura, ..b.clone() }, 0)?;
        let r = s.bbox().ok_or("desenho vazio")?;
        Ok((s, pal, pivo, r))
    };
    let medida = 80.0;
    let r = desenha(&so, medida)?.3;
    let k = (w as f32 * 0.82 / r.w().max(1) as f32).min(h as f32 * 0.74 / r.h().max(1) as f32);
    let altura = (medida * k).clamp(10.0, 400.0);
    let ((_, _, p, r), (s, pal, q, _)) = (desenha(&so, altura)?, desenha(b, altura)?);
    let (x0, y0) = ((r.x0 + r.x1) / 2 - p.0 + q.0 - w / 2, (r.y0 + r.y1) / 2 - p.1 + q.1 - h * 53 / 100);
    let s = s.crop(pf_core::Rect { x0, y0, x1: x0 + w, y1: y0 + h });
    let topo = s.bbox().map(|b| b.y0);
    Ok(((s, pal), topo))
}

/// Do chão ao alto do crânio, em px, pelas medidas do esqueleto.
fn altura_do_modelo(m: &Modelo) -> f32 {
    let cabeca = m.cabeca_3d.as_ref().filter(|c| c.altura > 0.0).map_or(m.corpo.cabeca * m.perna, |c| c.altura + c.pescoco.unwrap_or(c.altura * 0.12));
    m.perna * (1.0 + m.corpo.quadril * 0.3 + m.corpo.espinha + m.corpo.peito) + cabeca
}

/// Quem está em volta da folha: o pedido, o modelo ou a ficha de que ela foi feita.
fn origem_da_folha(arq: &Path, v: &Value) -> Option<Fonte> {
    let pasta = arq.parent()?;
    let ler = |n: &str| io::read_json(pasta.join(n)).ok();
    if let Some(m) = ler("modelo.json") {
        if m.get("plano").is_some() {
            return Some(Fonte::Bicho(Box::new(Bicho::ler(m).ok()?)));
        }
        let modelo = Modelo::load(&pasta.join("modelo.json")).ok()?;
        // O pedido só vale enquanto ninguém mexeu no modelo que saiu dele.
        let pedido = ler("pedido.json").and_then(|p| serde_json::from_value::<Pedido>(p).ok()).filter(|p| pf_volume::criar(p).and_then(|c| c.modelo.enxuto()).is_ok_and(|x| x["formas"] == m["formas"] && x["cabeca_3d"] == m["cabeca_3d"] && x["paleta"] == m["paleta"]));
        return Some(pedido.map_or(Fonte::Modelo(Box::new(modelo)), |p| Fonte::Pedido(Box::new(p))));
    }
    let ficha = pasta.join(format!("{}_ficha.json", v["pixelforce"]["nome"].as_str()?.trim_end_matches(&format!("_{}", v["pixelforce"]["acao"].as_str().unwrap_or("")))));
    ficha.is_file().then(|| Ficha::load(&ficha).ok()).flatten().map(|f| Fonte::Malha(Box::new(f), pasta.to_path_buf()))
}

/// A folha do personagem parado; na falta dela, a primeira da pasta.
fn folha_da_pasta(p: &Path) -> Res<PathBuf> {
    let mut l: Vec<PathBuf> = std::fs::read_dir(p).map_err(|e| format!("{}: {e}", p.display()))?.filter_map(|f| f.ok()).map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e == "json")).collect();
    l.sort_by_key(|f| (!f.file_stem().is_some_and(|n| n.to_string_lossy().ends_with("_idle")), f.clone()));
    l.into_iter().find(|f| io::read_json(f).is_ok_and(|v| export::e_sheet(&v))).ok_or_else(|| format!("{}: não há folha de personagem nesta pasta. {COMO_RETRATO}", export::caminho(p)))
}

impl Oficina<'_> {
    /// Arquivo citado: ao lado dos dados ou contado de onde o comando rodou.
    pub(super) fn arquivo(&self, nome: &str) -> PathBuf {
        let ao_lado = self.origem.join(nome);
        if ao_lado.exists() { ao_lado } else { PathBuf::from(nome) }
    }

    /// É pasta, arquivo ou JSON, e não uma frase? Pasta sem personagem com nome de gente ("cavaleiro") continua frase.
    pub(super) fn e_arquivo(&self, quem: &str) -> bool {
        let caminho = quem.contains(['/', '\\']) || quem.ends_with(".png") || quem.ends_with(".json") || quem.trim_start().starts_with('{');
        caminho || (!quem.trim().is_empty() && self.arquivo(quem).is_dir() && folha_da_pasta(&self.arquivo(quem)).is_ok())
    }

    /// Reescreve os arquivos citados nos dados em relação à pasta onde eles vão morar.
    pub(super) fn mudar_de_pasta(&self, v: &mut Value, pasta: &Path) {
        match v {
            Value::String(s) => {
                let a = self.arquivo(s);
                if a.is_file() || (a.is_dir() && folha_da_pasta(&a).is_ok()) {
                    *s = export::visto_de(pasta, &a);
                }
            }
            Value::Array(l) => l.iter_mut().for_each(|x| self.mudar_de_pasta(x, pasta)),
            Value::Object(m) => m.values_mut().for_each(|x| self.mudar_de_pasta(x, pasta)),
            _ => {}
        }
    }

    fn fonte(&mut self, quem: &str, uso: Uso) -> Res<Fonte> {
        let mut arq = self.arquivo(quem);
        if self.e_arquivo(quem) && !quem.trim_start().starts_with('{') {
            if !arq.exists() {
                return Err(format!("{} não existe. {COMO_RETRATO}", if quem.ends_with(".png") || quem.ends_with(".json") { "o arquivo" } else { "a pasta" }));
            }
            if arq.is_dir() {
                arq = folha_da_pasta(&arq)?;
            }
        }
        match arq.extension().and_then(|e| e.to_str()) {
            Some("png") => Ok(Fonte::Imagem(arq)),
            Some("json") => {
                let v = io::read_json(&arq)?;
                if export::e_sheet(&v) {
                    // No cenário vale o quadro do jogo; no quadro do retrato, o mesmo personagem visto de perto.
                    return Ok(if uso == Uso::Cena { None } else { origem_da_folha(&arq, &v) }.unwrap_or(Fonte::Folha(arq)));
                }
                if v["acoes"].is_array() && v["modelo"].is_string() {
                    let p = folha_da_pasta(arq.parent().unwrap_or(Path::new("")))?;
                    return self.fonte(&p.to_string_lossy(), uso);
                }
                if v.get("plano").is_some() {
                    return Ok(Fonte::Bicho(Box::new(Bicho::ler(v)?)));
                }
                if v["corpo"]["arquivo"].is_string() && v["pecas"].is_array() {
                    let pasta = arq.parent().map(Path::to_path_buf).unwrap_or_default();
                    return Ok(Fonte::Malha(Box::new(Ficha::load(&arq)?), pasta));
                }
                if v["especie"].is_string() {
                    let d: PedidoBicho = serde_json::from_value(v).map_err(|e| format!("{quem}: {e}"))?;
                    return Ok(Fonte::Bicho(Box::new(pf_volume::criar_bicho(&d)?)));
                }
                Ok(match serde_json::from_value::<Pedido>(v) {
                    Ok(d) => Fonte::Pedido(Box::new(d)),
                    Err(_) => Fonte::Modelo(Box::new(Modelo::load(&arq)?)),
                })
            }
            _ => {
                let f = pf_volume::ler_frase(quem);
                // Só a cor foi entendida: "dragão vermelho" sairia uma pessoa de vermelho.
                if (f.ninguem && !f.sobrou.is_empty()) || f.recusa.is_some() {
                    let b = pf_volume::ler_frase_de_bicho(quem);
                    if let Ok(r) = pf_volume::criar_bicho(&b.pedido) {
                        if !b.sobrou.is_empty() {
                            self.faltou(format!("retrato '{quem}': fora do desenho: {}. {TIRE}", b.sobrou.join(", ")));
                        }
                        return Ok(Fonte::Bicho(Box::new(r)));
                    }
                    return Err(f.recusa.unwrap_or_else(|| format!("não sei desenhar {}. {COMO_RETRATO}", f.sobrou.join(", "))));
                }
                if let Some(x) = &f.parecido {
                    self.avisar(format!("retrato: {x}"));
                }
                if !f.sobrou.is_empty() {
                    self.faltou(format!("retrato '{quem}': fora do desenho: {}. {TIRE}", f.sobrou.join(", ")));
                }
                Ok(Fonte::Pedido(Box::new(f.pedido)))
            }
        }
    }

    /// Altura de quem entra no cenário com o tamanho que já tem.
    pub(super) fn altura_pronta(&mut self, quem: &str) -> Option<i32> {
        let f = self.gente(quem, 80, 0, Uso::Cena).ok().filter(|f| !f.elastica)?;
        f.arte.0.bbox().map(|b| f.pivo.1 - b.y0)
    }

    /// Personagem em pé, virado para `giro`. Frase e pedido saem na altura dada; bicho, na proporção de uma pessoa
    /// dessa altura; no cenário, folha pronta entra como está.
    pub(super) fn gente(&mut self, quem: &str, altura: i32, giro: i32, uso: Uso) -> Res<Figura> {
        let chave = (quem.to_string(), altura, giro, uso);
        if let Some(a) = self.gente.get(&chave) {
            return Ok(a.clone());
        }
        let f = match self.fonte(quem, uso)? {
            Fonte::Imagem(p) => {
                let a = abrir_imagem(&p)?;
                let pivo = a.0.bbox().map_or((0, 0), |b| ((b.x0 + b.x1) / 2, b.y1));
                Figura { arte: a, pivo, cranio: None, elastica: false, coisa: false }
            }
            Fonte::Folha(p) => {
                let f = export::ler_sheet(&p)?;
                let dir = pf_volume::DIRECOES.iter().min_by_key(|d| { let v = (d.1 as i32 - giro).rem_euclid(360); v.min(360 - v) }).map_or("s", |d| d.0);
                let k = f.anims.iter().position(|a| a.name.rsplit('_').next() == Some(dir)).unwrap_or(0);
                let a = f.anims.into_iter().nth(k).ok_or_else(|| format!("{quem}: sem quadros"))?;
                let q = a.frames.into_iter().next().ok_or_else(|| format!("{quem}: sem quadros"))?;
                Figura { arte: (q.sprite, f.pal), pivo: a.pivot, cranio: None, elastica: false, coisa: false }
            }
            Fonte::Bicho(b) => {
                let b = Bicho { altura: (b.altura * altura as f32 / pf_volume::PESSOA).max(6.0), ..*b };
                let (s, pal, pivo) = bicho_parado(&b, giro)?;
                Figura { pivo, arte: (s, pal), cranio: None, elastica: true, coisa: false }
            }
            Fonte::Malha(f, dir) => {
                let c = Conjunto::novo(&Ficha { altura: altura as f32, perna: 0.0, sombra: false, ..*f }, &dir)?;
                let mov = if c.humanoide() { Mov::Clipe(self.parado()?) } else { Mov::Parado };
                let l = c.animar("idle", &mov, &[giro as f32], &VolOpt { sombra: 0.5, preenche: 0.28, ..Default::default() }, false)?;
                let a = l.into_iter().next().ok_or("nenhum quadro")?.completo;
                Figura { pivo: a.pivot, arte: (a.frames.into_iter().next().ok_or("nenhum quadro")?.sprite, c.pal.clone()), cranio: None, elastica: true, coisa: false }
            }
            Fonte::Pedido(d) => self.do_modelo(no_tamanho(*d, altura, uso == Uso::Busto)?, giro, Some(altura as f32))?,
            Fonte::Modelo(m) => {
                let k = altura as f32 / altura_do_modelo(&m);
                match m.ampliar(k).filter(|_| uso != Uso::Cena) {
                    Some(m) => self.do_modelo(m, giro, Some(altura as f32))?,
                    None => Figura { elastica: false, ..self.do_modelo(*m, giro, None)? },
                }
            }
        };
        self.gente.insert(chave, f.clone());
        Ok(f)
    }

    /// Quantas cabeças de altura ele tem de perto.
    fn cabecas(&mut self, quem: &str) -> Res<f32> {
        Ok(match self.fonte(quem, Uso::Busto)? {
            Fonte::Pedido(d) if d.cabecas > 0.0 => d.cabecas,
            Fonte::Modelo(m) => m.cabeca_3d.as_ref().filter(|c| c.altura > 0.0).map_or(4.0, |c| altura_do_modelo(&m) / c.altura),
            // Do queixo ao alto do crânio vão três meias larguras de rosto.
            Fonte::Malha(f, dir) => Conjunto::novo(&Ficha { altura: 80.0, perna: 0.0, sombra: false, ..*f }, &dir)?.rosto().map_or(4.0, |(m, _)| 80.0 / (m.meia * 3.12)),
            _ => 4.0,
        })
    }

    /// O primeiro quadro do personagem parado.
    fn parado(&mut self) -> Res<Clip> {
        if self.movimentos.is_none() {
            self.movimentos = Some(biblioteca(self.p)?);
        }
        let c = self.movimentos.as_ref().ok_or("sem movimentos")?.get("idle", &Default::default())?;
        Ok(Clip { frames: c.frames[..1].to_vec(), ..c })
    }

    fn do_modelo(&mut self, mut m: Modelo, giro: i32, altura: Option<f32>) -> Res<Figura> {
        // A sombra do chão depende do lugar: quem compõe a cena desenha a dela.
        m.sombra = 0;
        let (l, pal) = pf_volume::animar(&m, &self.parado()?, &[giro as f32], &Default::default())?;
        let a = l.into_iter().next().ok_or("nenhum quadro")?;
        // A câmera olha um pouco de cima: em pé, o corpo aparece com 95% da altura.
        let cranio = altura.map(|h| a.pivot.1 - (h * 0.948) as i32);
        Ok(Figura { pivo: a.pivot, arte: (a.frames.into_iter().next().ok_or("nenhum quadro")?.sprite, pal), cranio, elastica: true, coisa: false })
    }

    /// Retrato na medida do quadro. Chapéu e cabelo contam: a pessoa encolhe para o rosto continuar inteiro.
    pub(super) fn retrato(&mut self, quem: &str, w: i32, h: i32, busto: bool) -> Arte {
        // Vazio é ninguém: o quadro fica vago.
        if quem.trim().is_empty() {
            return pf_ui::retrato(&self.kit, None, w, h, None);
        }
        match self.enquadrar(quem, w, h, busto) {
            Ok((a, topo)) => {
                if !busto && topo.is_some() {
                    self.avisar(format!("retrato: {quem} é mais alto que o quadro de {h} px e aparece da cabeça para baixo"));
                }
                pf_ui::retrato(&self.kit, Some(&a), w, h, topo)
            }
            Err(e) => {
                self.faltam.insert(quem.into(), e);
                pf_ui::retrato(&self.kit, None, w, h, None)
            }
        }
    }

    /// Personagem na altura que serve para o quadro e a linha em que o busto começa (None = corpo inteiro).
    fn enquadrar(&mut self, quem: &str, w: i32, h: i32, busto: bool) -> Res<(Arte, Option<i32>)> {
        let margem = (h / 9).max(3);
        let topo = |a: &Figura| a.arte.0.bbox().map_or(0, |b| b.y0);
        if busto {
            if let Fonte::Bicho(b) = self.fonte(quem, Uso::Busto)? {
                return cara_de_bicho(&b, w, h);
            }
            // Cabeçudo: o corpo entra menor, para o rosto inteiro caber no quadro.
            let h_corpo = h as f32 * (self.cabecas(quem)? / 4.0).clamp(0.3, 1.0);
            let a = self.gente(quem, (h_corpo * 2.65).round() as i32, 0, Uso::Busto)?;
            let Some(c) = a.cranio.filter(|c| c - topo(&a) > h / 8) else { return Ok((a.arte, Some(margem))) };
            // Com chapéu, cabeça menor e parte da copa à vista.
            let a = self.gente(quem, (h_corpo * 2.2).round() as i32, 0, Uso::Busto)?;
            let copa = a.cranio.unwrap_or(c) - topo(&a);
            return Ok((a.arte, Some(copa.min(h * 27 / 100).max(margem) - copa)));
        }
        let livre = h - (h / 14).max(3) - 4;
        let mut altura = livre - 4;
        let mut a = self.gente(quem, altura.max(24), 0, Uso::Corpo)?;
        let bicho = a.elastica && a.cranio.is_none();
        while let Some(b) = a.arte.0.bbox().filter(|_| a.elastica) {
            // O bicho largo também tem de caber de lado.
            let cabe = b.h() <= livre && (!bicho || b.w() <= w - 4);
            if cabe || altura <= 24 {
                break;
            }
            let k = (livre as f32 / b.h() as f32).min(if bicho { (w - 4) as f32 / b.w() as f32 } else { 1.0 });
            altura = ((altura as f32 * k) as i32).min(altura - 1);
            a = self.gente(quem, altura.max(24), 0, Uso::Corpo)?;
        }
        let cabe = a.arte.0.bbox().is_some_and(|b| b.h() <= h - 2);
        Ok((a.arte, (!cabe).then_some(margem)))
    }
}
