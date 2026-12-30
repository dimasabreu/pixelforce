//! O mapa presta? Um pé de personagem anda pela colisão que sai no `.tmj` (não pelas letras) e diz aonde chega. Cada
//! defeito vem com o lugar e com o que mudar no modelo; o gerador automático aplica o conserto sozinho.
use crate::colisao::contem;
use crate::modelo::{Modelo, Solo};
use crate::montar::{montar, Mapa, ObjetoMapa, Origem};
use crate::objetos::{interior::PAREDE, FAMILIAS};
use crate::tiles::altura_face;
use pf_core::{Rect, Res, Sprite};
use std::collections::HashMap;

/// Células da simulação por tile, e o lado do pé (0,6 tile).
pub(crate) const F: i32 = 16;
pub(crate) const PE: i32 = 10;

#[derive(Clone, Debug)]
pub struct Defeito {
    pub texto: String,
    /// Objeto da lista do modelo que causa o defeito, e o lugar livre mais perto para ele (`None` = tirar).
    pub mexer: Option<(usize, Option<(f32, f32)>)>,
}
impl Defeito {
    fn novo(texto: String) -> Self {
        Defeito { texto, mexer: None }
    }
}

/// Mapa montado, desenhado e conferido.
pub struct Pronto {
    pub mapa: Mapa,
    /// O mapa no primeiro instante.
    pub img: Sprite,
    pub defeitos: Vec<Defeito>,
    /// O que a composição automática pôs, e o que foi pedido e não coube.
    pub elementos: Vec<String>,
    pub faltou: Vec<String>,
    /// Objetos pedidos pelo nome que não acharam lugar.
    pub sem_lugar: Vec<(String, usize)>,
}
impl Pronto {
    /// O que mudar no modelo ou no pedido. Vazio = aprovado.
    pub fn conserto(&self) -> Vec<String> {
        let (w, h) = (self.mapa.planta.w, self.mapa.planta.h);
        let coube = (!self.faltou.is_empty()).then(|| {
            // Cada peça pede uns 260 tiles, com o respiro em volta; mantém a proporção do pedido.
            let area = ((self.elementos.len() + self.faltou.len() + 1) * 260).max(w * h * 5 / 4) as f32;
            let k = (area / (w * h) as f32).sqrt();
            let maior = |v: usize| ((v as f32 * k).ceil() as usize).min(200);
            format!("não coube em {w}×{h} tiles: {}. Aumente o mapa (largura {}, altura {}) ou tire da lista 'com'", self.faltou.join(", "), maior(w), maior(h))
        });
        self.defeitos.iter().map(|d| d.texto.clone()).chain(coube).collect()
    }
}

/// Refaz o mapa descrito, sem mexer em nada: o conserto é de quem escreveu.
pub fn refazer(m: &Modelo) -> Res<Pronto> {
    let mapa = montar(m)?;
    let img = mapa.quadro(0);
    let defeitos = Conferente::novo(&mapa).defeitos(&mapa.quadro_de_dia(0));
    Ok(Pronto { mapa, img, defeitos, elementos: vec![], faltou: vec![], sem_lugar: vec![] })
}

/// Precisam de alguém na frente: não podem ficar presos nem escondidos. `true`: vale a frente (porta), não a volta toda.
pub(crate) const DE_USO: &[(&str, bool)] = &[
    ("bau", false), ("bau_aberto", false), ("placa", false), ("poco", false), ("fogueira", false), ("altar", false), ("alcapao", false), ("caldeirao", false), ("banco", false), ("trono", false),
    ("casa", true), ("cabana", true), ("loja", true), ("barraca", true), ("tenda", true), ("mausoleu", true), ("porta_masmorra", true), ("passagem", true),
];
const DA_AGUA: &[&str] = &["junco", "vitoria_regia"];
/// Onde se pisa sem depender de ponte, escada ou portão.
const CHAO: &[Solo] = &[Solo::Grama, Solo::Mato, Solo::Trilha, Solo::Terra, Solo::Pedra, Solo::Horta];
const NA_PAREDE: &[&str] = &["tocha", "correntes", "estandarte", "porta_masmorra", "passagem"];
/// Iguais em fila por natureza: colunata, estante, plantação.
const EM_SERIE: &[&str] = &["pilar", "pilar_quebrado", "estante", "lampiao", "verdura", "cama", "correntes", "estandarte"];

/// Família de um nome de variante (`carvalho_b` → `carvalho`).
pub fn familia(nome: &str) -> &str {
    if FAMILIAS.iter().any(|f| f.nome == nome) {
        return nome;
    }
    nome.rsplit_once('_').map_or(nome, |p| p.0)
}

/// Colisão rasterizada e, para cada posição do pé, se ele cabe ali.
pub(crate) struct Chao {
    w: i32,
    h: i32,
    solido: Vec<bool>,
}
impl Chao {
    fn em(&self, x: i32, y: i32) -> bool {
        x < 0 || y < 0 || x >= self.w || y >= self.h || self.solido[(y * self.w + x) as usize]
    }
    /// O mesmo chão com mais caixas sólidas em cima.
    fn com<'a>(&self, caixas: impl Iterator<Item = &'a Rect>, tile: usize) -> Chao {
        let mut c = Chao { solido: self.solido.clone(), ..*self };
        for (x, y) in caixas.flat_map(|r| celulas(r, tile)).filter(|p| p.0 >= 0 && p.1 >= 0 && p.0 < c.w && p.1 < c.h) {
            c.solido[(y * c.w + x) as usize] = true;
        }
        c
    }
    /// Posições (canto do pé) em que nenhuma célula bate.
    pub(crate) fn livres(&self) -> Vec<bool> {
        let n = (self.w + 1) as usize;
        let mut s = vec![0u32; n * (self.h + 1) as usize];
        for y in 0..self.h as usize {
            let mut l = 0;
            for x in 0..self.w as usize {
                l += self.solido[y * self.w as usize + x] as u32;
                s[(y + 1) * n + x + 1] = s[y * n + x + 1] + l;
            }
        }
        (0..self.w * self.h)
            .map(|i| {
                let (x, y) = (i % self.w, i / self.w);
                let at = |a: i32, b: i32| s[b as usize * n + a as usize];
                x + PE <= self.w && y + PE <= self.h && at(x + PE, y + PE) + at(x, y) == at(x + PE, y) + at(x, y + PE)
            })
            .collect()
    }
}

/// Até onde o pé chega a partir de um ponto. `de` guarda o passo anterior, para refazer o caminho.
pub(crate) struct Alcance {
    pub w: i32,
    pub h: i32,
    pub de: Vec<i32>,
}
impl Alcance {
    pub(crate) fn novo(c: &Chao, livre: &[bool], x: f32, y: f32) -> Option<Alcance> {
        let mut a = Alcance { w: c.w, h: c.h, de: vec![-1; livre.len()] };
        // Começa na posição livre mais perto do ponto.
        let (px, py) = ((x * F as f32) as i32 - PE / 2, (y * F as f32) as i32 - PE / 2);
        let perto = (0..livre.len() as i32).filter(|&i| livre[i as usize]).map(|i| ((i % c.w - px).pow(2) + (i / c.w - py).pow(2), i)).min()?;
        if perto.0 > (F * F) * 3 / 2 {
            return None;
        }
        a.de[perto.1 as usize] = perto.1;
        let mut fila = vec![perto.1];
        let mut k = 0;
        while k < fila.len() {
            let i = fila[k];
            k += 1;
            let (x, y) = (i % c.w, i / c.w);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (x, y) = (x + dx, y + dy);
                if x >= 0 && y >= 0 && x < c.w && y < c.h {
                    let j = y * c.w + x;
                    if a.de[j as usize] < 0 && livre[j as usize] {
                        a.de[j as usize] = i;
                        fila.push(j);
                    }
                }
            }
        }
        Some(a)
    }
    /// Alguma posição alcançada encosta na caixa (em tiles) aumentada de `folga`? Devolve a mais perto do meio dela.
    fn encosta(&self, c: [f32; 4], folga: f32) -> Option<i32> {
        let f = F as f32;
        let (x0, y0) = (((c[0] - folga) * f) as i32 - PE, ((c[1] - folga) * f) as i32 - PE);
        let (x1, y1) = (((c[2] + folga) * f) as i32, ((c[3] + folga) * f) as i32);
        let m = (((c[0] + c[2]) * 0.5 * f) as i32 - PE / 2, ((c[1] + c[3]) * 0.5 * f) as i32 - PE / 2);
        (y0.max(0)..=y1.min(self.h - 1))
            .flat_map(|y| (x0.max(0)..=x1.min(self.w - 1)).map(move |x| (x, y)))
            .filter(|p| self.de[(p.1 * self.w + p.0) as usize] >= 0)
            .min_by_key(|p| (p.0 - m.0).pow(2) + (p.1 - m.1).pow(2))
            .map(|p| p.1 * self.w + p.0)
    }
    fn caminho(&self, mut i: i32) -> Vec<i32> {
        let mut v = vec![i];
        while self.de[i as usize] != i {
            i = self.de[i as usize];
            v.push(i);
        }
        v.reverse();
        v
    }
}

/// Número de tile como se escreve no modelo.
fn n(v: f32) -> String {
    let t = format!("{v:.2}");
    t.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Caminhos que têm de continuar abertos.
struct Vias {
    /// Células por onde o pé passa.
    passa: Vec<bool>,
    ate: Option<Alcance>,
}

pub(crate) struct Conferente<'a> {
    m: &'a Mapa,
    /// Caixas sólidas de cada objeto, em pixels do mapa.
    bases: Vec<Vec<Rect>>,
    /// Só o terreno, e terreno com objetos.
    terreno: Chao,
    pub tudo: Chao,
    /// Posições em que o pé cabe só com o terreno.
    cabe: Vec<bool>,
}

impl<'a> Conferente<'a> {
    pub(crate) fn novo(m: &'a Mapa) -> Self {
        let t = m.tileset.tile;
        let (w, h) = (m.planta.w as i32 * F, m.planta.h as i32 * F);
        let mut solido = vec![false; (w * h) as usize];
        let k = t as f32 / F as f32;
        let mut feitos: HashMap<u32, Vec<bool>> = HashMap::new();
        for c in &m.camadas {
            for (i, &v) in c.tiles.iter().enumerate().filter(|x| *x.1 > 0) {
                let info = &m.tileset.tiles[v as usize - 1];
                if info.colisao.is_empty() {
                    continue;
                }
                let r = feitos.entry(v).or_insert_with(|| (0..F * F).map(|q| info.colisao.iter().any(|p| contem(p, ((q % F) as f32 + 0.5) * k, ((q / F) as f32 + 0.5) * k))).collect());
                let (cx, cy) = ((i % m.planta.w) as i32 * F, (i / m.planta.w) as i32 * F);
                for q in (0..F * F).filter(|&q| r[q as usize]) {
                    solido[((cy + q / F) * w + cx + q % F) as usize] = true;
                }
            }
        }
        let bases: Vec<Vec<Rect>> = m.objetos.iter().map(|o| base_em(m, o, o.pe)).collect();
        let terreno = Chao { w, h, solido };
        let tudo = terreno.com(bases.iter().flatten(), t);
        let cabe = terreno.livres();
        Conferente { m, bases, terreno, tudo, cabe }
    }

    fn nome(&self, o: &ObjetoMapa) -> &'a str {
        &self.m.artes[o.arte].nome
    }
    /// Como o objeto aparece no modelo: é por aqui que se acha o que mexer.
    fn rotulo(&self, o: &ObjetoMapa) -> String {
        match o.origem {
            Origem::Lista(i) => { let q = &self.m.modelo.objetos[i]; format!("objetos[{i}] '{}' em ({}, {})", q.nome, n(q.x), n(q.y)) }
            Origem::Letra(c, l) => format!("'{}' da letra na linha {l}, coluna {c}", self.nome(o)),
        }
    }
    fn solo(&self, x: f32, y: f32) -> Solo {
        self.m.planta.em(x.round() as i32, y.round() as i32)
    }

    /// A base do objeto, posta em `pe`, está num lugar bom? Devolve o que ela encontra e, se for outro objeto, qual.
    fn problema(&self, k: usize, o: &ObjetoMapa, pe: (i32, i32)) -> Option<(&'static str, Option<usize>)> {
        let do_chao = |t: &'static str| Some((t, None));
        let t = self.m.tileset.tile as f32;
        let (x, y) = (pe.0 as f32 / t, pe.1 as f32 / t);
        let fam = familia(self.nome(o));
        let (w, h) = (self.m.planta.w as f32, self.m.planta.h as f32);
        if x < 0.0 || y < 0.0 || x > w || y > h {
            return do_chao("está fora do mapa");
        }
        let s = self.solo(x, y);
        if DA_AGUA.contains(&fam) {
            return if s == Solo::Agua { None } else { do_chao("é planta da água e está no seco") };
        }
        if NA_PAREDE.contains(&fam) {
            // A face acaba meia linha abaixo da última das suas linhas.
            let r = (y - PAREDE as f32 - 0.5).round();
            let ok = self.m.receita.masmorra && (y - r - PAREDE as f32 - 0.5).abs() < 0.35 && self.solo(x, r) == Solo::Parede && self.solo(x, r + 1.0) != Solo::Parede;
            return if ok { None } else { do_chao("tem de ficar encostado numa parede de frente (y = última linha de '#' + 3.5)") };
        }
        if s == Solo::Agua {
            return do_chao("está dentro da água");
        }
        // Metade da base basta para atrapalhar; a beirada, não.
        let bases = base_em(self.m, o, pe);
        let (mut total, mut ruim, mut via, mut dentro) = (0, 0, 0, None);
        for r in &bases {
            // A parte que sai pela beira do mapa não atrapalha ninguém.
            for (a, b) in celulas(r, self.m.tileset.tile).filter(|c| c.0 >= 0 && c.1 >= 0 && c.0 < self.terreno.w && c.1 < self.terreno.h) {
                total += 1;
                ruim += self.terreno.em(a, b) as i32;
                let q = self.solo((a as f32 + 0.5) / F as f32, (b as f32 + 0.5) / F as f32);
                via += matches!(q, Solo::Trilha | Solo::Escada | Solo::Ponte | Solo::Portao) as i32;
            }
            // Dentro de outro objeto: sobreposição de verdade, não encosto.
            let toca = |j: usize| j != k && self.m.objetos[j].origem != o.origem && self.bases[j].iter().any(|q| r.x1.min(q.x1) - r.x0.max(q.x0) > 2 && r.y1.min(q.y1) - r.y0.max(q.y0) > 2);
            dentro = dentro.or_else(|| (0..self.bases.len()).find(|&j| toca(j)));
        }
        // O arco é feito para a trilha passar por baixo.
        let na_via = |s: Solo| matches!(s, Solo::Trilha | Solo::Escada | Solo::Ponte | Solo::Portao);
        if bases.is_empty() && na_via(s) || total > 0 && via * 5 > total && fam != "arco" {
            return do_chao(match s { Solo::Escada => "está em cima da escada", Solo::Ponte => "está em cima da ponte", Solo::Portao => "está no vão do portão", _ => "está em cima da trilha" });
        }
        if total > 0 && ruim * 5 > total || bases.is_empty() && self.terreno.em(pe.0 * F / t as i32, pe.1 * F / t as i32) {
            return do_chao("está dentro do barranco, da parede ou da água");
        }
        if self.de_uso(k) == Some(true) && !self.pisa_na_frente(x, y) {
            return do_chao("está com a porta sem chão na frente");
        }
        dentro.map(|j| ("está dentro de", Some(j)))
    }

    /// Alguém consegue parar logo abaixo de (x, y), contando só o terreno e a beira do mapa?
    fn pisa_na_frente(&self, x: f32, y: f32) -> bool {
        let (cx, cy) = ((x * F as f32) as i32 - PE / 2, (y * F as f32).ceil() as i32);
        (cy..cy + F / 2).flat_map(|b| (cx - F / 4..=cx + F / 4).map(move |a| (a, b))).any(|(a, b)| a >= 0 && b >= 0 && a < self.terreno.w && b < self.terreno.h && self.cabe[(b * self.terreno.w + a) as usize])
    }

    /// Objeto que precisa de alguém na frente: vale só a frente dele (porta) ou a volta toda?
    fn de_uso(&self, k: usize) -> Option<bool> {
        let fam = familia(self.nome(&self.m.objetos[k]));
        DE_USO.iter().find(|d| d.0 == fam).map(|d| d.1)
    }

    /// A caixa (em tiles) em que o pé tem de encostar para usar o objeto, se ele estiver em `pe`.
    fn frente(&self, k: usize, pe: (i32, i32)) -> Option<[f32; 4]> {
        let porta = self.de_uso(k)?;
        let o = &self.m.objetos[k];
        let t = self.m.tileset.tile as f32;
        let (x, y) = (pe.0 as f32 / t, pe.1 as f32 / t);
        let b = base_em(self.m, o, pe);
        Some(if porta || b.is_empty() { [x - 0.2, y, x + 0.2, y + 0.3] } else { b.iter().fold([x, y, x, y], |c, r| [c[0].min(r.x0 as f32 / t), c[1].min(r.y0 as f32 / t), c[2].max(r.x1 as f32 / t), c[3].max(r.y1 as f32 / t)]) })
    }

    /// O objeto `f`, em `pf`, esconde boa parte do objeto de uso `k`, em `pe`?
    fn tapa(&self, k: usize, pe: (i32, i32), f: usize, pf: (i32, i32)) -> bool {
        let (o, g) = (&self.m.objetos[k], &self.m.objetos[f]);
        if (pf.1, f) <= (pe.1, k) {
            return false;
        }
        let canto = |o: &ObjetoMapa, pe| self.m.canto(&ObjetoMapa { pe, ..*o });
        let (s, c) = (&self.m.artes[o.arte].quadros[0], canto(o, pe));
        let (q, d) = (&self.m.artes[g.arte].quadros[0], canto(g, pf));
        let (x0, y0) = (c.0.max(d.0), c.1.max(d.1));
        let (x1, y1) = ((c.0 + s.w as i32).min(d.0 + q.w as i32), (c.1 + s.h as i32).min(d.1 + q.h as i32));
        if x1 <= x0 || y1 <= y0 || self.de_uso(k).is_none() {
            return false;
        }
        let n = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).filter(|p| s.opaque(p.0 - c.0, p.1 - c.1) && q.opaque(p.0 - d.0, p.1 - d.1)).count();
        n * 5 > s.count_opaque() * 2
    }

    /// Lugar bom mais perto, em passos de um quarto de tile: livre, fora das passagens, sem tapar nem ser tapado.
    fn vaga(&self, k: usize, vias: &Vias) -> Option<(f32, f32)> {
        let o = &self.m.objetos[k];
        let t = self.m.tileset.tile as i32;
        let q = t / 4;
        let mut v: Vec<(i32, i32)> = (-20..=20).flat_map(|b| (-20..=20).map(move |a| (a, b))).collect();
        v.sort_by_key(|p| (p.0 * p.0 + p.1 * p.1, p.1, p.0));
        let (x, y) = ((o.pe.0 + q / 2).div_euclid(q) * q, (o.pe.1 + q / 2).div_euclid(q) * q);
        let bom = |p: (i32, i32)| {
            self.problema(k, o, p).is_none()
                && !base_em(self.m, o, p).iter().flat_map(|r| celulas(r, t as usize)).any(|c| c.0 >= 0 && c.1 >= 0 && c.0 < self.tudo.w && c.1 < self.tudo.h && vias.passa[(c.1 * self.tudo.w + c.0) as usize])
                && self.frente(k, p).is_none_or(|c| vias.ate.as_ref().is_none_or(|a| a.encosta(c, 0.4).is_some()))
                && (0..self.m.objetos.len()).all(|j| j == k || !self.tapa(j, self.m.objetos[j].pe, k, p) && !self.tapa(k, p, j, self.m.objetos[j].pe))
        };
        v.iter().map(|p| (x + p.0 * q, y + p.1 * q)).find(|&p| bom(p)).map(|p| (p.0 as f32 / t as f32, p.1 as f32 / t as f32))
    }

    fn mexe(&self, k: usize, porque: &str, vias: &Vias) -> Defeito {
        let o = &self.m.objetos[k];
        let r = self.rotulo(o);
        match o.origem {
            Origem::Lista(i) => {
                let v = self.vaga(k, vias);
                let faz = v.map_or("tire da lista".to_string(), |p| format!("mude para \"x\": {}, \"y\": {} ou tire da lista", n(p.0), n(p.1)));
                Defeito { texto: format!("{r} {porque}: {faz}"), mexer: Some((i, v)) }
            }
            _ => Defeito::novo(format!("{r} {porque}: troque a letra")),
        }
    }

    /// Todos os defeitos do mapa. `img` = o mapa desenhado.
    fn defeitos(&self, img: &Sprite) -> Vec<Defeito> {
        let mut v = vec![];
        let t = self.m.tileset.tile as i32;
        if let Some(i) = img.px.iter().position(|&c| c == 0) {
            let (x, y) = (i as i32 % img.w as i32 / t, i as i32 / img.w as i32 / t);
            v.push(Defeito::novo(format!("buraco no chão no tile ({x}, {y}): a combinação de terrenos em volta não tem tile; troque a letra da linha {y}, coluna {x}")));
        }
        self.estruturas(&mut v);
        // Quem tem de sair do lugar, e por quê.
        let mut sai = vec![];
        for (k, o) in self.m.objetos.iter().enumerate() {
            // Cerca, portão e corrimão saem das próprias letras.
            let nome = self.nome(o);
            if nome.starts_with("cerca_") || nome.starts_with("corrimao") || matches!(nome, "portao" | "porteira") {
                continue;
            }
            match self.problema(k, o, o.pe) {
                // Do par, só o menor sai do lugar: se os dois saíssem, um perseguiria o outro.
                Some((p, Some(j))) if j < k => {
                    let area = |i: usize| self.bases[i].iter().map(|r| r.w() * r.h()).sum::<i32>();
                    let (menor, fica) = if area(k) > area(j) { (j, k) } else { (k, j) };
                    sai.push((menor, format!("{p} {}", self.rotulo(&self.m.objetos[fica]))));
                }
                Some((p, None)) => sai.push((k, p.to_string())),
                _ => {}
            }
        }
        if v.is_empty() && sai.is_empty() {
            self.repetidos(&mut v);
            self.escondidos(&mut sai);
            self.caminhos(&mut v, &mut sai);
        }
        if !sai.is_empty() {
            let vias = self.vias(&sai.iter().map(|s| s.0).collect::<Vec<_>>());
            v.extend(sai.iter().map(|(k, porque)| self.mexe(*k, porque, &vias)));
        }
        v
    }

    /// Ponte e escada do desenho têm forma certa?
    fn estruturas(&self, v: &mut Vec<Defeito>) {
        let p = &self.m.planta;
        let anda = |x: i32, y: i32| !p.dentro(x, y) || !matches!(p.em(x, y), Solo::Agua | Solo::Barranco | Solo::Plato | Solo::Parede | Solo::Cerca);
        for q in &self.m.pontes {
            let onde = format!("ponte das linhas {} a {}, colunas {} a {}", q.l0, q.l1, q.c0, q.c1);
            if !q.cheia {
                v.push(Defeito::novo(format!("{onde}: não é um retângulo cheio de '='; complete ou tire as letras que sobram")));
                continue;
            }
            let pontas: Vec<(i32, i32)> = if q.deitada { (q.l0..=q.l1).flat_map(|l| [(q.c0 - 1, l), (q.c1 + 1, l)]).collect() } else { (q.c0..=q.c1).flat_map(|c| [(c, q.l0 - 1), (c, q.l1 + 1)]).collect() };
            if let Some(c) = pontas.iter().find(|c| !anda(c.0, c.1)) {
                v.push(Defeito::novo(format!("{onde}: a ponta não chega em terra firme na linha {}, coluna {}; continue o '=' até uma letra depois da margem", c.1, c.0)));
            }
        }
        let alt = altura_face(self.m.receita.masmorra);
        let e = |x: i32, y: i32| p.dentro(x, y) && p.em(x, y) == Solo::Escada;
        for y in 0..p.h as i32 {
            for x in 0..p.w as i32 {
                // Uma vez por escada: no canto de cima, à esquerda.
                if !e(x, y) || e(x - 1, y) || e(x, y - 1) {
                    continue;
                }
                let l = (0..).take_while(|&k| e(x + k, y)).count() as i32;
                let a = (0..).take_while(|&k| e(x, y + k)).count() as i32;
                let cheia = (0..a).all(|j| (0..l).all(|i| e(x + i, y + j)) && !e(x + l, y + j) && !e(x - 1, y + j));
                let onde = format!("escada na linha {y}, coluna {x}");
                if !cheia || a != alt {
                    v.push(Defeito::novo(format!("{onde}: use um retângulo de '/' com {alt} linhas (a altura do barranco) e 2 ou 3 colunas")));
                } else if !(0..l).all(|i| p.dentro(x + i, y - 1) && p.em(x + i, y - 1) == Solo::Plato) {
                    v.push(Defeito::novo(format!("{onde}: a linha de cima tem de ser platô ('^') em todas as colunas da escada")));
                } else if !(0..l).all(|i| anda(x + i, y + a)) {
                    v.push(Defeito::novo(format!("{onde}: o pé dela precisa de chão livre na linha {}", y + a)));
                }
            }
        }
    }

    /// A mesma variante lado a lado salta aos olhos.
    fn repetidos(&self, v: &mut Vec<Defeito>) {
        let obs = &self.m.objetos;
        for (k, o) in obs.iter().enumerate() {
            let a = &self.m.artes[o.arte];
            let fam = familia(&a.nome);
            let Some(f) = FAMILIAS.iter().find(|f| f.nome == fam && f.variantes > 1) else { continue };
            let (w, h) = (a.quadros[0].w as i32, a.quadros[0].h as i32);
            if EM_SERIE.contains(&fam) || h * 2 < self.m.tileset.tile as i32 * 3 {
                continue;
            }
            for o2 in obs[..k].iter().filter(|q| q.arte == o.arte) {
                if (o.pe.0 - o2.pe.0).abs() * 4 < w * 3 && (o.pe.1 - o2.pe.1).abs() * 2 < h {
                    let outra = (0..f.variantes).map(|j| crate::objetos::nome_variante(f, j)).find(|n| *n != a.nome).unwrap_or_default();
                    let mexer = match o.origem { Origem::Lista(i) => Some((i, None)), _ => None };
                    v.push(Defeito { texto: format!("{} repete a mesma arte colada em {}: troque um dos dois por '{outra}' ou use só '{fam}', que varia sozinho", self.rotulo(o), self.rotulo(o2)), mexer });
                    break;
                }
            }
        }
    }

    /// Objeto de uso (baú, porta, placa) tapado por outro que está na frente.
    fn escondidos(&self, sai: &mut Vec<(usize, String)>) {
        let obs = &self.m.objetos;
        for k in (0..obs.len()).filter(|&k| self.de_uso(k).is_some()) {
            sai.extend((k + 1..obs.len()).filter(|&j| self.tapa(k, obs[k].pe, j, obs[j].pe)).map(|j| (j, format!("tapa {}", self.rotulo(&obs[k])))));
        }
    }

    /// Aonde é preciso chegar: cada ponto com nome e a frente de cada objeto de uso. Nome, caixa em tiles e folga.
    fn alvos(&self) -> Vec<(Option<usize>, String, [f32; 4], f32)> {
        let pontos = self.m.modelo.pontos.iter().filter(|p| p.nome != "entrada").map(|p| (None, format!("o ponto '{}' em ({}, {})", p.nome, n(p.x), n(p.y)), [p.x, p.y, p.x, p.y], 0.6));
        let objetos = self.m.objetos.iter().enumerate().filter_map(|(k, o)| Some((Some(k), self.rotulo(o), self.frente(k, o.pe)?, 0.4)));
        pontos.chain(objetos).collect()
    }

    /// Por onde se anda sem os objetos de `fora`: quem muda de lugar não pode parar no meio de um destes caminhos.
    fn vias(&self, fora: &[usize]) -> Vias {
        let mut passa = vec![false; self.terreno.solido.len()];
        let c = self.terreno.com(self.bases.iter().enumerate().filter(|b| !fora.contains(&b.0)).flat_map(|b| b.1), self.m.tileset.tile);
        let ate = self.m.modelo.pontos.iter().find(|p| p.nome == "entrada").and_then(|e| Alcance::novo(&c, &c.livres(), e.x, e.y));
        if let Some(a) = &ate {
            let mut visto = vec![false; passa.len()];
            for alvo in self.alvos().iter().filter(|x| x.0.is_none_or(|k| !fora.contains(&k))) {
                for i in a.encosta(alvo.2, alvo.3).map_or(vec![], |i| a.caminho(i)) {
                    if !std::mem::replace(&mut visto[i as usize], true) {
                        (0..PE * PE).for_each(|q| passa[(i + q / PE * c.w + q % PE) as usize] = true);
                    }
                }
            }
        }
        Vias { passa, ate }
    }

    /// Da entrada à saída, a cada ponto com nome e a cada objeto de uso.
    fn caminhos(&self, v: &mut Vec<Defeito>, sai: &mut Vec<(usize, String)>) {
        let pontos = &self.m.modelo.pontos;
        for nome in ["entrada", "saida"] {
            if !pontos.iter().any(|p| p.nome == nome) {
                v.push(Defeito::novo(format!("falta o ponto '{nome}': acrescente em \"pontos\" {{\"nome\": \"{nome}\", \"x\": ..., \"y\": ...}} num lugar livre, de preferência na trilha")));
            }
        }
        let Some(e) = pontos.iter().find(|p| p.nome == "entrada") else { return };
        let livre = self.tudo.livres();
        let Some(a) = Alcance::novo(&self.tudo, &livre, e.x, e.y) else {
            v.push(Defeito::novo(format!("o ponto 'entrada' em ({}, {}) não tem chão livre: ponha em cima da trilha", n(e.x), n(e.y))));
            return;
        };
        let presos: Vec<_> = self.alvos().into_iter().filter(|x| a.encosta(x.2, x.3).is_none()).collect();
        if presos.is_empty() {
            return;
        }
        // Sem os objetos dá para chegar? Então algum deles fecha a passagem.
        let so = Alcance::novo(&self.terreno, &self.terreno.livres(), e.x, e.y);
        let t = self.m.tileset.tile as i32;
        for (dono, nome, c, folga) in presos {
            let Some(cam) = so.as_ref().and_then(|s| s.encosta(c, folga + 0.6).map(|i| s.caminho(i))) else {
                v.push(Defeito::novo(format!("não dá para chegar até {nome}: {}", self.abrir((e.x, e.y), ((c[0] + c[2]) / 2.0, c[3])))));
                continue;
            };
            let fecha = cam.iter().find(|&&i| !livre[i as usize]).and_then(|&i| {
                let (x, y) = (i % self.tudo.w * t / F, i / self.tudo.w * t / F);
                let l = PE * t / F;
                self.bases.iter().position(|b| b.iter().any(|r| r.x0 < x + l && r.x1 > x && r.y0 < y + l && r.y1 > y))
            });
            match fecha {
                // Um conserto por objeto, mesmo que ele feche o caminho de vários lugares.
                Some(k) if sai.iter().any(|s| s.0 == k) => {}
                Some(k) if dono == Some(k) => sai.push((k, "está num canto em que ninguém chega à frente dele".into())),
                Some(k) if self.nome(&self.m.objetos[k]).starts_with("cerca_") => v.push(Defeito::novo(format!("não dá para chegar até {nome}: {}", self.portao((c[0] + c[2]) / 2.0, c[3])))),
                Some(k) => sai.push((k, format!("fecha a passagem até {nome}"))),
                None => v.push(Defeito::novo(format!("não dá para chegar até {nome}: afaste os objetos em volta"))),
            }
        }
    }

    /// A letra (coluna, linha) mais perto de (x, y) que serve. `boa` recebe o teste "a letra (c, l) é um destes solos".
    fn letra_perto(&self, x: f32, y: f32, boa: impl Fn(&dyn Fn(i32, i32, &[Solo]) -> bool, i32, i32) -> bool) -> Option<(i32, i32)> {
        let p = &self.m.planta;
        let eh = |c: i32, l: i32, s: &[Solo]| p.dentro(c, l) && s.contains(&p.em(c, l));
        let longe = |q: &(i32, i32)| (((q.0 as f32 - x).powi(2) + (q.1 as f32 - y).powi(2)) * 16.0) as i32;
        (0..p.h as i32).flat_map(|l| (0..p.w as i32).map(move |c| (c, l))).filter(|q| boa(&eh, q.0, q.1)).min_by_key(longe)
    }

    /// Onde abrir a cerca: num trecho deitado, com chão dos dois lados.
    fn portao(&self, x: f32, y: f32) -> String {
        match self.letra_perto(x, y, |eh, c, l| (-1..=1).all(|d| eh(c + d, l, &[Solo::Cerca])) && [-1, 1].iter().all(|d| eh(c, l + d, CHAO))) {
            Some((c, l)) => format!("a cerca fecha; troque o 'f' da linha {l}, coluna {c} por 'p' (portão)"),
            None => "a cerca fecha; troque uma das letras 'f' por '.'".into(),
        }
    }

    /// Onde cabe uma escada: duas colunas de barranco com platô em cima e chão embaixo.
    fn escada(&self, x: f32, y: f32) -> String {
        let alt = altura_face(self.m.receita.masmorra);
        match self.letra_perto(x, y, |eh, c, l| (c..c + 2).all(|c| eh(c, l - 1, &[Solo::Plato]) && (l..l + alt).all(|l| eh(c, l, &[Solo::Barranco])) && eh(c, l + alt, CHAO))) {
            Some((c, l)) => format!("o barranco separa; ponha uma escada: '/' nas linhas {l} e {}, colunas {c} e {}", l + 1, c + 1),
            None => "o barranco separa; deixe um trecho reto de 2 colunas na beira de baixo do platô e troque ali o '|' por '/' (escada)".into(),
        }
    }

    /// O terreno separa os dois pontos: diz a primeira barreira do caminho mais fácil e a letra que a abre.
    fn abrir(&self, de: (f32, f32), ate: (f32, f32)) -> String {
        let p = &self.m.planta;
        let (w, h) = (p.w as i32, p.h as i32);
        let cel = |q: (f32, f32)| (q.1.round().clamp(0.0, (h - 1) as f32) as i32) * w + q.0.round().clamp(0.0, (w - 1) as f32) as i32;
        let barra = |s: Solo| matches!(s, Solo::Agua | Solo::Barranco | Solo::Cerca | Solo::Parede);
        let (ini, fim) = (cel(de), cel(ate));
        // Busca 0-1: chão livre não custa, barreira custa.
        let mut custo = vec![(i32::MAX, -1); (w * h) as usize];
        custo[ini as usize] = (0, ini);
        let mut fila = std::collections::VecDeque::from([ini]);
        while let Some(i) = fila.pop_front() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (x, y) = (i % w + dx, i / w + dy);
                if !p.dentro(x, y) {
                    continue;
                }
                let (a, b) = (p.em(i % w, i / w), p.em(x, y));
                // Subir no platô fora da escada também é barreira.
                let degrau = (a == Solo::Plato) != (b == Solo::Plato) && a != Solo::Escada && b != Solo::Escada;
                let c = custo[i as usize].0 + (barra(b) || degrau) as i32;
                let j = y * w + x;
                if c < custo[j as usize].0 {
                    custo[j as usize] = (c, i);
                    if c > custo[i as usize].0 { fila.push_back(j) } else { fila.push_front(j) }
                }
            }
        }
        let mut cam = vec![fim];
        while *cam.last().unwrap() != ini && custo[*cam.last().unwrap() as usize].1 >= 0 {
            cam.push(custo[*cam.last().unwrap() as usize].1);
        }
        cam.reverse();
        let Some(k) = (1..cam.len()).find(|&k| custo[cam[k] as usize].0 > 0) else { return "aproxime da trilha".into() };
        let lc = |i: i32| format!("linha {}, coluna {}", i / w, i % w);
        let s = |k: usize| p.em(cam[k] % w, cam[k] / w);
        match s(k) {
            Solo::Agua => {
                let f = (k..cam.len()).find(|&j| s(j) != Solo::Agua).unwrap_or(cam.len() - 1);
                format!("a água separa; faça uma ponte de '=' (2 letras de largura) da {} até a {}", lc(cam[k - 1]), lc(cam[f]))
            }
            Solo::Cerca => self.portao((cam[k] % w) as f32, (cam[k] / w) as f32),
            Solo::Parede => format!("a parede fecha; abra trocando '#' por '.' a partir da {}", lc(cam[k])),
            _ => self.escada(ate.0, ate.1),
        }
    }
}

/// Caixas sólidas do objeto com o pivô em `pe`, em pixels do mapa.
fn base_em(m: &Mapa, o: &ObjetoMapa, pe: (i32, i32)) -> Vec<Rect> {
    let a = &m.artes[o.arte];
    let (dx, dy) = (pe.0 - a.pivo.0, pe.1 - a.pivo.1);
    a.base.iter().map(|r| Rect { x0: r.x0 + dx, y0: r.y0 + dy, x1: r.x1 + dx, y1: r.y1 + dy }).collect()
}

/// Células da simulação cujo centro cai na caixa.
fn celulas(r: &Rect, t: usize) -> impl Iterator<Item = (i32, i32)> {
    let k = F as f32 / t as f32;
    let a = |v: i32| (v as f32 * k - 0.5).ceil() as i32;
    let (x0, x1, y0, y1) = (a(r.x0), a(r.x1), a(r.y0), a(r.y1));
    (y0..y1).flat_map(move |y| (x0..x1).map(move |x| (x, y)))
}
