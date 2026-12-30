//! Gente no mapa: onde ficar em pé para aparecer bem (chão a que se chega andando, sem árvore na frente, fora do que a
//! interface cobre) e como desenhá-la ali. Serve à cena de demonstração e ao que se vê atrás do HUD.
use crate::conferir::{familia, Alcance, Conferente, DE_USO, F, PE};
use crate::montar::{Mapa, ObjetoMapa};
use pf_core::{Palette, Rect, Rgb, Sprite};
use std::collections::HashMap;

/// Pontos que contam melhor o mapa, do mais ao menos vistoso.
const MOSTRA: &[&str] = &["fogueira", "praca", "trono", "altar", "bau", "achado", "circulo", "feira", "caldeirao", "mausoleu", "casa", "lago", "mirante", "biblioteca", "horta", "pomar", "cela", "entrada", "saida"];

/// Onde a câmera para e onde cada um pisa.
#[derive(Clone, Debug, PartialEq)]
pub struct Palco {
    /// Canto de cima, à esquerda, do pedaço do mapa que a tela mostra.
    pub canto: (i32, i32),
    /// Em pixels do mapa, na ordem pedida.
    pub pes: Vec<(i32, i32)>,
}

/// Alguém desenhado, pronto para entrar no mapa.
pub struct Gente<'a> {
    pub sprite: &'a Sprite,
    pub paleta: &'a Palette,
    /// Ponto do sprite que pisa no chão.
    pub pivo: (i32, i32),
    /// Onde pisa, em pixels do mapa.
    pub pe: (i32, i32),
}

/// Sprites do mapa que passam na frente de quem pisa em `pe_y`, com o canto de cada um.
struct Frente<'a>(Vec<(&'a Sprite, (i32, i32))>);
impl Frente<'_> {
    fn em(&self, x: i32, y: i32) -> bool {
        self.0.iter().any(|(s, c)| s.opaque(x - c.0, y - c.1))
    }
}

fn cruza(a: Rect, b: Rect) -> Rect {
    Rect { x0: a.x0.max(b.x0), y0: a.y0.max(b.y0), x1: a.x1.min(b.x1), y1: a.y1.min(b.y1) }
}
fn area(r: Rect) -> i32 {
    if r.x1 > r.x0 && r.y1 > r.y0 { r.w() * r.h() } else { 0 }
}

impl Mapa {
    fn caixa(&self, o: &ObjetoMapa) -> Rect {
        let (s, c) = (&self.artes[o.arte].quadros[0], self.canto(o));
        Rect { x0: c.0, y0: c.1, x1: c.0 + s.w as i32, y1: c.1 + s.h as i32 }
    }

    fn frente(&self, r: Rect, pe_y: i32) -> Frente<'_> {
        Frente(self.objetos.iter().filter(|o| o.pe.1 > pe_y && area(cruza(self.caixa(o), r)) > 0).map(|o| (&self.artes[o.arte].quadros[0], self.canto(o))).collect())
    }

    /// Lugar para cada corpo (largura e altura, em pixels; o primeiro é o principal) numa tela de `janela` pixels.
    /// `tapado` diz se a interface cobre um retângulo da tela. O mapa menor que a tela fica no meio dela.
    /// `centrado`: o pé do principal fica no meio da tela, como faz a câmera de um jogo; sem isso, a cena é composta.
    pub fn palco(&self, corpos: &[(i32, i32)], janela: (i32, i32), centrado: bool, tapado: &dyn Fn(Rect) -> bool) -> Option<Palco> {
        let t = self.tileset.tile as i32;
        let (mw, mh) = (self.largura_px() as i32, self.altura_px() as i32);
        let conf = Conferente::novo(self);
        let entrada = self.modelo.pontos.iter().find(|p| p.nome == "entrada").map_or((self.planta.w as f32 / 2.0, self.planta.h as f32 / 2.0), |p| (p.x, p.y));
        let chega = Alcance::novo(&conf.tudo, &conf.tudo.livres(), entrada.0, entrada.1)?;
        let pisa = |x: i32, y: i32| {
            let (cx, cy) = (x * F / t - PE / 2, y * F / t - PE / 2);
            cx >= 0 && cy >= 0 && cx < chega.w && cy < chega.h && chega.de[(cy * chega.w + cx) as usize] >= 0
        };
        // Do mapa para a tela, com a sobra dos lados quando ele é menor.
        let (w, h) = (janela.0.min(mw), janela.1.min(mh));
        let sobra = ((janela.0 - w) / 2, (janela.1 - h) / 2);
        let corpo = |k: usize, x: i32, y: i32| Rect { x0: x - corpos[k].0 / 2, y0: y - corpos[k].1, x1: x + corpos[k].0 - corpos[k].0 / 2, y1: y + 3 };
        let cabe = |r: Rect| r.x0 >= 2 && r.y0 >= 2 && r.x1 <= janela.0 - 2 && r.y1 <= janela.1 - 2 && !tapado(r);
        // O lugar da tela em que o principal aparece melhor: livre, perto do meio e um pouco abaixo dele.
        let foco = if centrado { (janela.0 / 2, janela.1 / 2) } else {
            (0..=janela.1 / 8)
                .flat_map(|j| (0..=janela.0 / 8).map(move |i| (i * 8, j * 8)))
                .filter(|&(x, y)| cabe(corpo(0, x, y)))
                .min_by_key(|&(x, y)| (x - janela.0 * 47 / 100).pow(2) + (y - janela.1 * 60 / 100).pow(2))?
        };
        let canto_de = |p: (i32, i32)| ((p.0 - foco.0 + sobra.0).clamp(0, mw - w), (p.1 - foco.1 + sobra.1).clamp(0, mh - h));

        // Em volta de um ponto, do mais perto ao mais longe, em quartos de tile.
        let q = (t / 4).max(1);
        let mut volta: Vec<(i32, i32)> = (-24..=24).flat_map(|b| (-24..=24).map(move |a| (a, b))).collect();
        volta.sort_by_key(|p| (p.0 * p.0 + p.1 * p.1, p.1, p.0));
        let uso: Vec<Rect> = self.objetos.iter().filter(|o| DE_USO.iter().any(|d| d.0 == familia(&self.artes[o.arte].nome))).map(|o| self.caixa(o)).collect();

        let mut melhor: Option<(f32, Palco)> = None;
        for p in &self.modelo.pontos {
            let nome = p.nome.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_');
            let ordem = MOSTRA.iter().position(|m| *m == nome).unwrap_or(MOSTRA.len() - 3);
            let alvo = ((p.x * t as f32) as i32, (p.y * t as f32) as i32);
            let mut canto = canto_de(alvo);
            let mut pes: Vec<(i32, i32)> = vec![];
            let mut nota = ordem as f32 * 0.5;
            // Quem está à esquerda e à direita do principal, para abrir a roda para os dois lados.
            let (mut esq, mut dir) = (0, 0);
            for (k, c) in corpos.iter().enumerate() {
                let passo = |lado: i32| lado + c.0 / 2 + t / 3;
                let quer = match k {
                    0 if corpos.len() == 1 => (alvo.0 - t / 2, alvo.1),
                    0 => { esq = c.0 + t / 3; (alvo.0 - c.0 / 2 - t / 6, alvo.1) }
                    _ if dir <= esq => { let x = alvo.0 + passo(dir); dir += c.0 + t / 3; (x, alvo.1 + t / 4) }
                    _ => { let x = alvo.0 - passo(esq); esq += c.0 + t / 3; (x, alvo.1 + t / 3) }
                };
                let serve = |x: i32, y: i32| {
                    let r = corpo(k, x, y);
                    let (cx, cy) = if centrado && k == 0 { canto_de((x, y)) } else { canto };
                    let (cx, cy) = (sobra.0 - cx, sobra.1 - cy);
                    if !pisa(x, y) || !cabe(Rect { x0: r.x0 + cx, y0: r.y0 + cy, x1: r.x1 + cx, y1: r.y1 + cy }) {
                        return false;
                    }
                    if pes.iter().enumerate().any(|(j, o)| (x - o.0).abs() * 100 < (c.0 + corpos[j].0) * 60 && (y - o.1).abs() < c.1.max(corpos[j].1)) {
                        return false;
                    }
                    // Quem está em cena não esconde o baú nem a fogueira, e nada do mapa o esconde.
                    if uso.iter().any(|u| u.y1 <= y + 2 && area(cruza(*u, r)) * 4 > area(*u)) {
                        return false;
                    }
                    let f = self.frente(r, y);
                    f.0.is_empty() || (r.y0..r.y1).flat_map(|b| (r.x0..r.x1).map(move |a| (a, b))).filter(|p| f.em(p.0, p.1)).count() as i32 * 14 < area(r)
                };
                let Some(d) = volta.iter().find(|d| serve(quer.0 + d.0 * q, quer.1 + d.1 * q)) else { break };
                nota += ((d.0 * d.0 + d.1 * d.1) as f32).sqrt() / 4.0;
                pes.push((quer.0 + d.0 * q, quer.1 + d.1 * q));
                if centrado && k == 0 {
                    canto = canto_de(pes[0]);
                }
            }
            if pes.len() == corpos.len() && melhor.as_ref().is_none_or(|m| nota < m.0) {
                melhor = Some((nota, Palco { canto, pes }));
            }
        }
        melhor.map(|m| m.1)
    }

    /// O pedaço `r` do mapa com gente dentro, na cor da hora: árvore da frente tapa, luz ilumina e cada um faz sombra.
    /// Devolve a cor de cada pixel e, ao lado, se é de gente.
    pub fn cena(&self, r: Rect, gente: &[Gente]) -> (Vec<Rgb>, Vec<bool>) {
        let (s, pal) = (self.quadro(0).crop(r), self.paleta());
        let mut px: Vec<Rgb> = s.px.iter().map(|&i| pal.rgb(i)).collect();
        let mut e_gente = vec![false; px.len()];
        let w = s.w as i32;
        let em = |x: i32, y: i32| (x >= r.x0 && y >= r.y0 && x < r.x1 && y < r.y1).then(|| ((y - r.y0) * w + x - r.x0) as usize);
        let mut ordem: Vec<&Gente> = gente.iter().collect();
        ordem.sort_by_key(|g| g.pe.1);
        // A sombra usa cor que o mapa já tem.
        let mut escuro: HashMap<Rgb, Rgb> = HashMap::new();
        for g in ordem {
            let Some(b) = g.sprite.bbox() else { continue };
            let canto = (g.pe.0 - g.pivo.0, g.pe.1 - g.pivo.1);
            let (rx, ry) = ((b.w() as f32 * 0.34).max(3.0), (b.w() as f32 * 0.12).max(2.0));
            let caixa = Rect { x0: canto.0 + b.x0 - 8, y0: canto.1 + b.y0, x1: canto.0 + b.x1 + 8, y1: (canto.1 + b.y1).max(g.pe.1 + ry as i32 + 1) };
            let frente = self.frente(caixa, g.pe.1);
            for y in g.pe.1 - ry as i32 - 1..=g.pe.1 + ry as i32 {
                for x in g.pe.0 - rx as i32 - 1..=g.pe.0 + rx as i32 {
                    let d = ((x as f32 + 0.5 - g.pe.0 as f32) / rx).powi(2) + ((y as f32 + 0.5 - g.pe.1 as f32) / ry).powi(2);
                    if let Some(i) = em(x, y).filter(|_| d <= 1.0 && !frente.em(x, y)) {
                        let c = px[i];
                        px[i] = *escuro.entry(c).or_insert_with(|| pal.rgb(pal.nearest(c.map(|v| (v as f32 * 0.62) as u8))));
                    }
                }
            }
            for y in b.y0..b.y1 {
                for x in b.x0..b.x1 {
                    let (v, mx, my) = (g.sprite.get(x, y), canto.0 + x, canto.1 + y);
                    if let Some(i) = em(mx, my).filter(|_| v != 0 && !frente.em(mx, my)) {
                        let c = g.paleta.rgb(v);
                        (px[i], e_gente[i]) = (self.clima.as_ref().map_or(c, |k| k.em(c, mx, my)), true);
                    }
                }
            }
        }
        (px, e_gente)
    }

    /// O mapa visto de longe, nas cores do dia: uma por bloco de `passo` pixels, a que mais aparece nele.
    /// Devolve largura, altura e as cores.
    pub fn miniatura(&self, passo: usize) -> (usize, usize, Vec<Rgb>) {
        let (s, pal) = (self.quadro_de_dia(0), &self.tileset.palette);
        // Contorno e folha solta não contam: vale a cor que enche o bloco, juntando os tons vizinhos da mesma rampa.
        let rampa: Vec<usize> = (0..pal.colors.len()).map(|i| pal.ramps.iter().position(|r| r.idx.contains(&(i as u8))).unwrap_or(usize::MAX)).collect();
        let (w, h) = (s.w / passo, s.h / passo);
        let bloco = |bx: usize, by: usize| {
            let mut conta = vec![0usize; pal.colors.len()];
            (0..passo * passo).for_each(|k| conta[s.px[(by * passo + k / passo) * s.w + bx * passo + k % passo] as usize] += 1);
            let mut por_rampa: HashMap<usize, usize> = HashMap::new();
            conta.iter().enumerate().skip(1).for_each(|(i, n)| *por_rampa.entry(rampa[i]).or_default() += n);
            let dona = por_rampa.into_iter().max_by_key(|&(r, n)| (n, std::cmp::Reverse(r))).map_or(usize::MAX, |r| r.0);
            let i = (1..conta.len()).filter(|&i| rampa[i] == dona).max_by_key(|&i| (conta[i], i)).unwrap_or(1);
            pal.rgb(i as u8)
        };
        (w, h, (0..w * h).map(|i| bloco(i % w, i / w)).collect())
    }
}
