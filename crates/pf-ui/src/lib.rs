//! Interface de jogo em pixel art, desenhada por código só com índices de paleta:
//! atlas de peças 9-slice, medidores, ícones 16x16, fonte com acentos e tela de exemplo.
use pf_core::{Palette, Rect, Res, Sprite};
use std::collections::BTreeMap;

mod bmfont;
mod cena;
mod controles;
mod cores;
mod dados;
mod desenho;
mod fonte;
mod icones;
mod itens;
mod motor;
mod no;
mod pecas;
mod tela;
mod telas;
mod tema;
mod titulo;

pub use bmfont::{fontes, FonteGravada};
pub use cena::{chao_da_cripta, cripta, minimapa, minimapa_de, retrato, Marca, Miniatura};
pub use controles::{deslizante, marcas, rolagem};
pub use cores::CORES;
pub use dados::{Ajuste, Chefe, Dados, Fala, Missao, Objetivo};
pub use desenho::{arrumar, lado_do_icone, montar, pedidos, Arte, Falha, Montada, Recursos};
pub use fonte::{caracteres, cartaz, largura, quebrar, tem_glifo, texto, texto_contornado, Fonte};
pub use icones::{icone, icones};
pub use itens::{ficha, itens_com_ficha, Ficha};
pub use motor::{cores_do_tema, enchimento, percorrido, CoresDoTema};
pub use no::{nao_existe, parecido, simples, No, Posto, Tela, ANCORAS, TIPOS};
pub use tela::tela_exemplo;
pub use telas::{tela_pronta, TELAS};

/// (nome, descrição) dos temas; o primeiro é o padrão.
pub fn temas() -> Vec<(&'static str, &'static str)> {
    tema::TEMAS.iter().map(|t| (t.nome, t.desc)).collect()
}

/// Uma peça do atlas. Os estados ficam lado a lado, da esquerda para a direita, com a
/// mesma largura: `area` cobre a tira inteira.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub nome: String,
    pub area: Rect,
    /// Margens do 9-slice: esquerda, topo, direita, base. `None` = tamanho fixo.
    pub fatias: Option<[i32; 4]>,
    pub estados: Vec<String>,
}

impl Item {
    /// Retângulo de um estado no atlas.
    pub fn estado(&self, i: usize) -> Rect {
        let n = self.estados.len().max(1) as i32;
        let w = self.area.w() / n;
        let x0 = self.area.x0 + w * (i as i32).min(n - 1);
        Rect { x0, x1: x0 + w, ..self.area }
    }
}

/// Kit completo de um tema. As cores ficam em rampas nomeadas na paleta ("ouro", "vida",
/// "texto"...), então o jogo pode pegar os mesmos tons.
#[derive(Clone, Debug)]
pub struct Kit {
    pub tema: String,
    /// Cores trocadas do tema, como em `Tela::cores`.
    pub cores: BTreeMap<String, String>,
    pub atlas: Sprite,
    pub palette: Palette,
    pub itens: Vec<Item>,
}

const LARGURA_ATLAS: i32 = 256;

/// Desenha o kit de um tema (veja `temas`), já com os 32 ícones no atlas.
pub fn kit(nome: &str) -> Res<Kit> {
    kit_com(nome, &BTreeMap::new())
}

/// Kit de um tema com cores trocadas: {"moldura": "#8a5a30", "fundo": "#201810"}. Os nomes estão em `CORES`.
pub fn kit_com(nome: &str, cores: &BTreeMap<String, String>) -> Res<Kit> {
    let nome = if nome.is_empty() { tema::TEMAS[0].nome } else { nome };
    let t = tema::achar(&simples(nome)).ok_or_else(|| nao_existe("tema", nome, &tema::TEMAS.iter().map(|t| t.nome).collect::<Vec<_>>()))?;
    let mut palette = cores::paleta(t, cores)?;
    let mut tiras: Vec<(String, Option<[i32; 4]>, Vec<String>, Sprite)> = vec![];
    for p in pecas::todas(&tema::Cores::ler(&palette), t.estilo, &palette) {
        let (w, h) = (p.estados[0].1.w, p.estados[0].1.h);
        let mut tira = Sprite::new(w * p.estados.len(), h);
        for (i, (_, s)) in p.estados.iter().enumerate() {
            tira.blit(s, (i * w) as i32, 0);
        }
        tiras.push((p.nome.into(), p.fatias, p.estados.iter().map(|e| e.0.to_string()).collect(), tira));
    }
    for n in icones() {
        tiras.push((format!("icone_{n}"), None, vec!["normal".into()], icone(n, &mut palette)?));
    }
    // Prateleiras: da mais alta para a mais baixa, 1 px livre entre vizinhas.
    let mut ordem: Vec<usize> = (0..tiras.len()).collect();
    ordem.sort_by_key(|&i| std::cmp::Reverse(tiras[i].3.h));
    let (mut x, mut y, mut alt) = (1, 1, 0);
    let mut pos = vec![(0, 0); tiras.len()];
    for i in ordem {
        let (w, h) = (tiras[i].3.w as i32, tiras[i].3.h as i32);
        if x + w + 1 > LARGURA_ATLAS {
            x = 1;
            y += alt + 1;
            alt = 0;
        }
        pos[i] = (x, y);
        x += w + 1;
        alt = alt.max(h);
    }
    let mut atlas = Sprite::new(LARGURA_ATLAS as usize, (y + alt + 1) as usize);
    let mut itens = vec![];
    for ((nome, fatias, estados, s), (x, y)) in tiras.into_iter().zip(pos) {
        atlas.blit(&s, x, y);
        itens.push(Item { nome, area: Rect { x0: x, y0: y, x1: x + s.w as i32, y1: y + s.h as i32 }, fatias, estados });
    }
    Ok(Kit { tema: t.nome.into(), cores: cores.clone(), atlas, palette, itens })
}

impl Kit {
    /// Acha "nome" (primeiro estado) ou "nome:estado".
    fn achar(&self, nome: &str) -> Option<(&Item, Rect)> {
        let (n, e) = nome.split_once(':').map_or((nome, None), |(n, e)| (n, Some(e)));
        let it = self.itens.iter().find(|i| i.nome == n)?;
        let k = match e {
            None => 0,
            Some(e) => it.estados.iter().position(|x| x == e)?,
        };
        Some((it, it.estado(k)))
    }

    /// Peça recortada: "botao", "botao:foco", "icone_espada"...
    pub fn peca(&self, nome: &str) -> Option<Sprite> {
        self.achar(nome).map(|(_, r)| self.atlas.crop(r))
    }

    /// Estica o miolo por repetição (nunca escala), mantendo cantos e bordas. Aceita
    /// "nome:estado". Peça sem fatias sai no tamanho original; nome desconhecido não desenha.
    pub fn painel(&self, out: &mut Sprite, nome: &str, area: Rect) {
        let Some((it, r)) = self.achar(nome) else { return };
        let Some([e, t, d, b]) = it.fatias else {
            out.blit(&self.atlas.crop(r), area.x0, area.y0);
            return;
        };
        for y in 0..area.h() {
            let sy = fatia(y, area.h(), r.h(), t, b);
            for x in 0..area.w() {
                let v = self.atlas.get(r.x0 + fatia(x, area.w(), r.w(), e, d), r.y0 + sy);
                if v != 0 {
                    out.set(area.x0 + x, area.y0 + y, v);
                }
            }
        }
    }

    /// Casa de item em qualquer tamanho: moldura que se repete e, no centro, o cadeado ou a marca de vaga.
    pub fn slot(&self, out: &mut Sprite, area: Rect, estado: &str) {
        self.painel(out, &format!("slot:{estado}"), area);
        let marca = match estado {
            "vazio" => "marca_vazio",
            "bloqueado" => "cadeado",
            _ => return,
        };
        let grande = area.w().min(area.h()) >= 40;
        if let Some(m) = self.peca(&if grande { format!("{marca}_grande") } else { marca.to_string() }) {
            out.blit(&m, area.x0 + (area.w() - m.w as i32) / 2, area.y0 + (area.h() - m.h as i32) / 2);
        }
    }

    /// Quanto da peça a moldura ocupa em cada lado: esquerda, topo, direita, base.
    pub fn conteudo(&self, nome: &str) -> [i32; 4] {
        pecas::conteudo(nome)
    }

    /// Tamanho natural de uma peça ("nome" ou "nome:estado").
    pub fn medida(&self, nome: &str) -> Option<(i32, i32)> {
        self.achar(nome).map(|(_, r)| (r.w(), r.h()))
    }

    /// O que as cores trocadas deixaram ilegível, com a cor que resolve. Tema sem troca devolve vazio.
    pub fn defeitos(&self) -> Vec<String> {
        cores::defeitos(&self.tema, &self.cores)
    }

    /// O miolo muda ao longo de x e de y? Se não muda, esticar dá o mesmo que repetir.
    fn repete(&self, i: &Item) -> Option<[bool; 2]> {
        let [e, t, d, b] = i.fatias?;
        let l: Vec<Sprite> = (0..i.estados.len()).map(|k| self.atlas.crop(i.estado(k))).collect();
        let muda = |f: &dyn Fn(&Sprite, i32, i32) -> bool| l.iter().any(|s| (0..s.h as i32).any(|y| (0..s.w as i32).any(|x| f(s, x, y))));
        Some([
            muda(&|s, x, y| x > e && x < s.w as i32 - d && s.get(x, y) != s.get(x - 1, y)),
            muda(&|s, x, y| y > t && y < s.h as i32 - b && s.get(x, y) != s.get(x, y - 1)),
        ])
    }

    /// Descrição do atlas para o motor do jogo. Quem grava acrescenta os nomes de arquivo, as fontes e os ícones.
    pub fn json(&self) -> serde_json::Value {
        let ret = |r: Rect| serde_json::json!({"x": r.x0, "y": r.y0, "w": r.w(), "h": r.h()});
        let lados = |[e, t, d, b]: [i32; 4]| serde_json::json!({"esq": e, "topo": t, "dir": d, "base": b});
        let c = tema::Cores::ler(&self.palette);
        let sobre = |faces: &[u8]| tema::PAPEIS.iter().filter_map(|n| c.papel(&self.palette, n, faces).map(|v| (n.to_string(), pf_core::color::hex(self.palette.rgb(v)).into()))).collect::<serde_json::Map<String, serde_json::Value>>();
        let itens: Vec<_> = self
            .itens
            .iter()
            .map(|i| {
                let mut v = serde_json::json!({
                    "nome": i.nome,
                    "area": ret(i.area),
                    "fatias": i.fatias.map(lados),
                    // Onde o que vai dentro da peça pode começar. Botão apertado: soma 3 px ao topo e tira da base.
                    "conteudo": lados(self.conteudo(&i.nome)),
                    "repete": self.repete(i).map(|[x, y]| serde_json::json!({"x": x, "y": y})),
                    "estados": i.estados.iter().enumerate().map(|(k, e)| serde_json::json!({"nome": e, "area": ret(i.estado(k))})).collect::<Vec<_>>(),
                });
                if i.nome == "cursor" {
                    v["pontos_ativos"] = serde_json::json!([[0, 0], [5, 0], [0, 0], [8, 8]]);
                }
                v
            })
            .collect();
        serde_json::json!({
            "tema": self.tema,
            "cores": self.cores,
            // Cor de cada papel de texto dentro das janelas e, com contorno, sobre o jogo.
            "papeis": {"painel": sobre(&c.painel), "contorno": sobre(&[c.k])},
            "largura": self.atlas.w,
            "altura": self.atlas.h,
            "paleta": self.palette.to_json(),
            "itens": itens,
            "nota": "medidas em pixels nativos; amplie so em escala inteira e com filtro 'vizinho mais proximo'; o miolo das fatias se repete, nao estica"
        })
    }
}

/// Coordenada de destino → coordenada na peça: pontas fixas, miolo repetido. Área menor
/// que as duas pontas mostra metade de cada uma.
fn fatia(i: i32, dst: i32, src: i32, a: i32, b: i32) -> i32 {
    let meio = src - a - b;
    let (a2, b2) = if dst >= a + b { (a, b) } else { (a.min((dst + 1) / 2).max(dst - b), b.min(dst / 2).max(dst - a)) };
    if i < a2 {
        i
    } else if i >= dst - b2 {
        src - (dst - i)
    } else if meio > 0 {
        a + (i - a2) % meio
    } else {
        a - 1
    }
}

/// Pixels cheios de um medidor: nunca vazio com valor > 0, nunca cheio abaixo de 1.
fn cheios(v: f32, w: i32) -> i32 {
    if v.is_nan() || v <= 0.0 {
        0
    } else if v >= 1.0 {
        w
    } else {
        ((w as f32 * v).round() as i32).clamp(1.min(w), (w - 1).max(1.min(w)))
    }
}

/// Medidor completo (trilho e enchimento). `tipo`: vida, mana, vigor, xp ou chefe (outro nome usa
/// "vida"). `valor` 0..1; `dano_recente` 0..1 aparece como rastro claro à frente do valor.
pub fn barra(out: &mut Sprite, kit: &Kit, tipo: &str, area: Rect, valor: f32, dano_recente: f32) {
    let chefe = tipo == "chefe";
    let trilho = if chefe { "chefe_trilho" } else { "barra_trilho" };
    kit.painel(out, trilho, area);
    let p = &kit.palette;
    let r: [u8; 4] = tema::tons(p, if chefe { "perigo" } else if ["vida", "mana", "vigor", "xp"].contains(&tipo) { tipo } else { "vida" });
    let ra: [u8; 3] = tema::tons(p, "rastro");
    let m = pecas::conteudo(trilho);
    let (x0, y0, w, h) = (area.x0 + m[0], area.y0 + m[1], area.w() - m[0] - m[2], area.h() - m[1] - m[3]);
    if w <= 0 || h <= 0 {
        return;
    }
    let n = cheios(valor, w);
    let fim = if dano_recente > 0.0 { cheios((valor.max(0.0) + dano_recente).min(1.0), w).max(n) } else { n };
    for y in 0..h {
        for x in 0..fim {
            let v = if x >= n {
                if y == 0 { ra[2] } else if y == h - 1 && h > 2 { ra[0] } else { ra[1] }
            } else if x == n - 1 && n < w && y < h - 1 {
                r[3] // frente do líquido
            } else if y == 0 && h >= 4 && x % 14 == 9 {
                r[2] // quebra no brilho, para não parecer plástico
            } else {
                pecas::tom_barra(&r, y, h)
            };
            out.set(x0 + x, y0 + y, v);
        }
    }
    // Marcas de quarto, gravadas no próprio tom.
    for q in 1..4 {
        let x = w * q / 4;
        if w >= 40 && x < n {
            for y in h / 2..h {
                out.set(x0 + x, y0 + y, r[0]);
            }
        }
    }
}
