//! Medidas de qualidade de pixel art. Cada regra tem definição exata, limite e posições,
//! para uma IA saber o que corrigir e onde. Nenhuma medida olha a imagem original.

use crate::cmd::{exige, radical, Saida};
use crate::export::{self, caminho};
use pf_core::color::{dist_lab, oklab};
use pf_core::{io, Anim, Palette, Res, Sprite, N4, N8};
use rayon::prelude::*;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

type Pos = (i32, i32);

struct Def {
    id: &'static str,
    /// `true`: passa se valor >= limite. `false`: passa se valor <= limite.
    minimo: bool,
    limite: f64,
    peso: f64,
    /// Regra que define se aquilo é pixel art de verdade; reprovar derruba a nota.
    grave: bool,
    mede: &'static str,
    /// O que fazer com o desenho pronto.
    corrigir: &'static str,
    /// O que mudar no pedido quando a imagem saiu de um gerador (criar, volume, modelo3d, item).
    gerado: &'static str,
}

#[rustfmt::skip]
static DEFS: [Def; 13] = [
    Def { id: "cores_fora_da_paleta", minimo: false, limite: 0.0, peso: 3.0, grave: true,
        mede: "pixels com cor que não está na paleta declarada (PLTE ou .json ao lado); sem paleta, pixels além das 255 cores mais usadas",
        corrigir: "passe a imagem pelo pixelize ou troque as cores com paint replace", gerado: "gere de novo; se repetir, é defeito do programa" },
    Def { id: "transparencia_parcial", minimo: false, limite: 0.0, peso: 3.0, grave: true,
        mede: "pixels com alfa diferente de 0 e 255", corrigir: "passe pelo pixelize; sprite só tem pixel cheio ou vazio", gerado: "gere de novo; se repetir, é defeito do programa" },
    Def { id: "nao_nativo", minimo: false, limite: 1.0, peso: 3.0, grave: true,
        mede: "maior k tal que todas as trocas de cor caem em múltiplos de k (1 = resolução nativa)",
        corrigir: "a imagem está ampliada k vezes: rode pixelize com modo grid", gerado: "use a imagem em tamanho nativo, não a ampliada" },
    Def { id: "qtde_cores", minimo: false, limite: 48.0, peso: 1.5, grave: false,
        mede: "cores distintas em uso", corrigir: "refaça com menos cores ou junte tons vizinhos com paint replace", gerado: "repita a mesma cor em mais peças, ou tire uma peça de cor própria" },
    Def { id: "pixels_orfaos", minimo: false, limite: 2.0, peso: 2.0, grave: false,
        mede: "% dos pixels opacos sem nenhum dos 8 vizinhos da mesma cor, fora suavização (contraste < 0.08) e brilho especular",
        corrigir: "pinte o ponto com a cor do vizinho (paint set) ou aumente o grupo", gerado: "aumente a altura, ou tire a peça de detalhe menor que um pixel" },
    Def { id: "serrilhado", minimo: false, limite: 3.0, peso: 2.0, grave: false,
        mede: "degraus da silhueta fora de progressão (ex.: 3,1,3) e pontas ou falhas soltas de 1 px, por 100 px de contorno",
        corrigir: "acerte os comprimentos para subir ou descer aos poucos (ex.: 4,3,2,1)", gerado: "aumente a altura, ou engrosse a peça mais fina da silhueta" },
    Def { id: "banding", minimo: false, limite: 35.0, peso: 1.5, grave: false,
        mede: "% dos degraus da silhueta cuja faixa interna tem exatamente o mesmo início e fim",
        corrigir: "desloque ou alongue a faixa interna para não copiar o contorno", gerado: "gire a luz uns 15 graus (luz)" },
    Def { id: "pillow_shading", minimo: false, limite: 30.0, peso: 2.0, grave: false,
        mede: "% da área em regiões cuja luz cresce da borda para o centro (correlação > 0.6) sem direção de luz (correlação < 0.4)",
        corrigir: "escolha um lado para a luz e escureça o oposto com paint ramp", gerado: "leve a luz para um lado (luz -40,50)" },
    Def { id: "contraste", minimo: true, limite: 0.35, peso: 1.5, grave: false,
        mede: "faixa de luminosidade Oklab entre os percentis 2 e 98 (0 a 1)",
        corrigir: "escureça as sombras e clareie os brilhos com paint recolor", gerado: "as cores estão parecidas demais: clareie uma peça grande e escureça outra" },
    Def { id: "tremulacao", minimo: false, limite: 1.5, peso: 2.0, grave: false,
        mede: "% dos pixels que piscam (A, B, A em 3 quadros seguidos) em ilhas de até 4 px, com cor que não havia ali perto e sem a silhueta mudar em volta (5x5)",
        corrigir: "repita no quadro do meio a cor dos vizinhos no tempo", gerado: "aumente a altura, ou tire textura e peça fina que se mexe" },
    Def { id: "emenda_do_loop", minimo: false, limite: 2.0, peso: 2.0, grave: false,
        mede: "diferença do último quadro para o primeiro, dividida pelo passo típico entre quadros vizinhos (a mediana, ou metade do maior passo)",
        corrigir: "ajuste os quadros finais para se aproximarem do primeiro", gerado: "use outro número de quadros (quadros)" },
    Def { id: "pivo_estavel", minimo: false, limite: 2.0, peso: 1.5, grave: false,
        mede: "variação em px da distância entre a base do sprite e o pivô, nos quadros com evento de contato",
        corrigir: "desloque o quadro para a sola encostar na linha do pivô", gerado: "encurte a peça que passa abaixo do pé, como capa ou haste" },
    Def { id: "quadros_iguais", minimo: true, limite: 1.0, peso: 1.0, grave: false,
        mede: "1 se todos os quadros da ação têm o mesmo tamanho", corrigir: "exporte de novo com animate", gerado: "gere de novo; se repetir, é defeito do programa" },
];

pub struct Regra {
    def: &'static Def,
    pub valor: f64,
    pub limite: f64,
    pub onde: Vec<Value>,
}

impl Regra {
    fn nova(id: &str, valor: f64, onde: Vec<Value>) -> Regra {
        let def = DEFS.iter().find(|d| d.id == id).expect("regra cadastrada");
        Regra { def, valor, limite: def.limite, onde }
    }
    pub fn id(&self) -> &'static str {
        self.def.id
    }
    pub fn ok(&self) -> bool {
        if self.def.minimo { self.valor >= self.limite } else { self.valor <= self.limite }
    }
    /// 0 = passou; 0.4 a 1 = reprovada, conforme o tamanho do excesso.
    fn falta(&self) -> f64 {
        if self.ok() {
            return 0.0;
        }
        let e = (self.valor - self.limite).abs() / self.limite.abs().max(1e-6);
        (0.4 + 0.6 * e).min(1.0)
    }
}

/// Nota 0 a 100: média ponderada das regras que se aplicam. Reprovar numa regra grave
/// limita a nota a 40, porque então não é pixel art de verdade.
pub fn nota(r: &[Regra]) -> i64 {
    let peso: f64 = r.iter().map(|x| x.def.peso).sum();
    let perda: f64 = r.iter().map(|x| x.def.peso * x.falta()).sum();
    let n = 100.0 * (1.0 - perda / peso.max(1e-6));
    (if r.iter().any(|x| x.def.grave && !x.ok()) { n.min(40.0) } else { n }).round() as i64
}

fn arred(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn em_json(r: &[Regra], todas_posicoes: bool) -> Value {
    let l: Vec<Value> = r
        .iter()
        .map(|x| {
            let onde: &[Value] = if todas_posicoes || !x.ok() { &x.onde[..x.onde.len().min(20)] } else { &[] };
            json!({"id": x.def.id, "valor": arred(x.valor), "limite": arred(x.limite), "ok": x.ok(), "onde": onde})
        })
        .collect();
    json!({"nota": nota(r), "aprovado": aprovado(r), "regras": l})
}

fn aprovado(r: &[Regra]) -> bool {
    nota(r) >= 70 && !r.iter().any(|x| x.def.grave && !x.ok())
}

fn reprovadas(r: &[Regra]) -> impl Iterator<Item = &'static str> + '_ {
    r.iter().filter(|x| !x.ok()).map(Regra::id)
}

/// Golpe de arma com a mão vazia entra em `falhas`: o desenho sai limpo, mas o ataque não se lê.
/// `como`: o que a pessoa ou IA deve passar para pôr a arma.
pub fn mao_vazia<'a>(v: &mut Value, acoes: impl Iterator<Item = &'a str>, armado: &dyn Fn(&str) -> bool, como: String) {
    let l: Vec<Value> = acoes
        .filter(|a| !armado(a))
        .filter_map(|a| pf_volume::pede_arma(a).map(|serve| json!({"acao": a, "erro": format!("sem {} na mão o golpe não se lê. Passe {como} (do catálogo serve {serve}), ou troque a ação", if matches!(a, "attack_bow" | "attack_crossbow" | "attack_pistol") { serve } else { "uma arma dessas" })})))
        .collect();
    if !l.is_empty() {
        let antes = v["falhas"].as_array().cloned().unwrap_or_default();
        v["falhas"] = json!(antes.into_iter().chain(l).collect::<Vec<_>>());
    }
}

/// Acrescenta um aviso à resposta: passou, mas quem pediu precisa saber.
pub fn avisar(v: &mut Value, m: impl Into<String>) {
    match v["avisos"].as_array_mut() {
        Some(l) => l.push(json!(m.into())),
        None => v["avisos"] = json!([m.into()]),
    }
}

/// Parte do pedido que não está no desenho: reprova, para ninguém entregar sem saber. Vem depois do `veredito`.
pub fn faltou(v: &mut Value, m: impl Into<String>) {
    let mut l = vec![json!(m.into())];
    l.extend(v["conserto"].as_array().cloned().unwrap_or_default());
    v["aprovado"] = json!(false);
    v["conserto"] = json!(l);
}

/// O veredito de uma geração: `aprovado`, `conserto` (o que mudar, do mais grave ao mais leve) e
/// `avisos` (o que passou, mas pode melhorar). Junta as ações que falharam, o rosto e o lint.
pub fn veredito(v: &mut Value, medidas: &[(String, Vec<Regra>)]) {
    veredito_de(v, medidas, |d| d.gerado)
}

/// O mesmo para o que nasceu de uma imagem: o conserto é no desenho, não no pedido.
pub fn veredito_da_imagem(v: &mut Value, medidas: &[(String, Vec<Regra>)]) {
    veredito_de(v, medidas, |d| d.corrigir)
}

fn veredito_de(v: &mut Value, medidas: &[(String, Vec<Regra>)], como: fn(&Def) -> &'static str) {
    let (mut conserto, mut avisos): (Vec<String>, Vec<String>) = (vec![], vec![]);
    let s = |v: &Value| v.as_str().unwrap_or("").to_string();
    for f in v["falhas"].as_array().into_iter().flatten() {
        conserto.push(format!("ação {}: {}", s(&f["acao"]), s(&f["erro"])));
    }
    let mut vistos: Vec<String> = vec![];
    for d in v["rosto"]["defeitos"].as_array().into_iter().flatten() {
        // O mesmo conserto resolve o mesmo defeito em várias direções.
        let c = s(&d["conserto"]);
        if !vistos.contains(&c) {
            conserto.push(format!("rosto (direção {}): {}. Mude: {c}", s(&d["direcao"]), s(&d["defeito"])));
            vistos.push(c);
        }
    }
    // Corpo: a mesma parte quebrada em várias ações é um conserto só, com a conta de onde aparece.
    let l: Vec<[String; 3]> = v["corpo"]["defeitos"].as_array().into_iter().flatten().map(|d| [s(&d["direcao"]), s(&d["defeito"]), s(&d["conserto"])]).collect();
    for (i, d) in l.iter().enumerate().filter(|(i, d)| !l[..*i].iter().any(|x| x[2] == d[2])) {
        let mais = l[i..].iter().filter(|x| x[2] == d[2]).count() - 1;
        conserto.push(format!("corpo ({}{}): {}. Mude: {}", d[0], if mais > 0 { format!(" e mais {mais}") } else { String::new() }, d[1], d[2]));
    }
    // Várias cores perdidas costumam ter o mesmo conserto: uma linha para cada um.
    let l: Vec<[String; 2]> = v["contra_modelo"]["defeitos"].as_array().into_iter().flatten().map(|d| [s(&d["defeito"]), s(&d["conserto"])]).collect();
    for (i, d) in l.iter().enumerate().filter(|(i, d)| !l[..*i].iter().any(|x| x[1] == d[1])) {
        let juntos: Vec<&str> = l[i..].iter().filter(|x| x[1] == d[1]).map(|x| x[0].as_str()).collect();
        conserto.push(format!("contra o modelo: {}. Mude: {}", juntos.join("; "), d[1]));
    }
    for d in &DEFS {
        // Uma linha por regra, com a pior animação.
        let l: Vec<(&String, &Regra, bool)> = medidas.iter().flat_map(|(n, r)| r.iter().filter(|x| x.def.id == d.id && !x.ok()).map(move |x| (n, x, !aprovado(r)))).collect();
        let Some(pior) = l.iter().max_by(|a, b| a.1.falta().total_cmp(&b.1.falta())) else { continue };
        let t = format!("{}: {} em {} (limite {}){}. Mude: {}", d.id, arred(pior.1.valor), pior.0, arred(pior.1.limite), if l.len() > 1 { format!(", e em mais {}", l.len() - 1) } else { String::new() }, como(d));
        // Passou no conjunto e está rente ao limite: avisar só faria quem lê mexer no que já está bom.
        let longe = |r: &Regra| if d.minimo { r.valor * 2.0 < r.limite } else { r.valor > r.limite * 2.0 };
        if l.iter().any(|x| x.2) { conserto.push(t) } else if longe(pior.1) { avisos.push(t) }
    }
    v["aprovado"] = json!(conserto.is_empty());
    if !conserto.is_empty() {
        v["conserto"] = json!(conserto);
    }
    avisos.into_iter().for_each(|a| avisar(v, a));
}

/// Versão curta para embutir na resposta de outros comandos.
pub fn resumo(r: &[Regra]) -> Value {
    let rep: Vec<Value> = r.iter().filter(|x| !x.ok()).map(|x| json!({"id": x.def.id, "valor": arred(x.valor), "limite": arred(x.limite)})).collect();
    json!({"nota": nota(r), "reprovadas": rep})
}

/// Explica só as regras reprovadas: a IA lê esta resposta a cada volta do laço, e a tabela com
/// todas já está no IA.md.
fn legenda(reprovadas: &[&str]) -> Value {
    let m: serde_json::Map<String, Value> = DEFS
        .iter()
        .filter(|d| reprovadas.contains(&d.id))
        .map(|d| (d.id.to_string(), json!({"mede": d.mede, "passa_se": format!("valor {} limite", if d.minimo { ">=" } else { "<=" }), "corrigir": d.corrigir})))
        .collect();
    json!({"regras": m, "onde": "posições [x,y], ou [quadro,x,y] em animações; no máximo 20 por regra", "nota": "0 a 100; aprovado com 70 ou mais e nenhuma regra grave reprovada"})
}

// ---------------------------------------------------------------- medidas

/// Luminosidade e cor de cada índice possível (índice inválido vira magenta).
fn labs(pal: &Palette) -> Vec<[f32; 3]> {
    (0..=255u8).map(|i| oklab(pal.rgb(i))).collect()
}

fn mdc(a: usize, b: usize) -> usize {
    if b == 0 { a } else { mdc(b, a % b) }
}

/// Fator de ampliação: maior k que divide todas as distâncias entre trocas de cor.
/// Com menos de 4 fronteiras em um dos eixos não há evidência, e o resultado é 1.
pub fn ampliacao(quadros: &[&Sprite]) -> usize {
    let (mut g, mut nx, mut ny) = (0, 0, 0);
    for s in quadros {
        let xs: Vec<usize> = (1..s.w).filter(|&x| (0..s.h).any(|y| s.px[y * s.w + x] != s.px[y * s.w + x - 1])).collect();
        let ys: Vec<usize> = (1..s.h).filter(|&y| s.px[y * s.w..(y + 1) * s.w] != s.px[(y - 1) * s.w..y * s.w]).collect();
        nx = nx.max(xs.len());
        ny = ny.max(ys.len());
        for f in [xs, ys] {
            g = f.windows(2).fold(g, |g, w| mdc(g, w[1] - w[0]));
        }
    }
    if nx < 4 || ny < 4 { 1 } else { g.max(1) }
}

/// Quanto da área, em %, está em manchas de uma cor só com até 6 pixels.
pub fn picado(s: &Sprite) -> f32 {
    let mut visto = vec![false; s.px.len()];
    let (mut area, mut miuda) = (0usize, 0usize);
    for i in 0..s.px.len() {
        if s.px[i] == 0 || visto[i] {
            continue;
        }
        let (mut fila, mut n) = (vec![i], 0);
        visto[i] = true;
        while let Some(k) = fila.pop() {
            n += 1;
            let (x, y) = ((k % s.w) as i32, (k / s.w) as i32);
            for (dx, dy) in N8 {
                if s.get(x + dx, y + dy) == s.px[i] {
                    let q = (y + dy) as usize * s.w + (x + dx) as usize;
                    if !std::mem::replace(&mut visto[q], true) {
                        fila.push(q);
                    }
                }
            }
        }
        area += n;
        miuda += if n <= 6 { n } else { 0 };
    }
    miuda as f32 * 100.0 / area.max(1) as f32
}

pub fn orfaos(s: &Sprite, lab: &[[f32; 3]], pal: &Palette) -> Vec<Pos> {
    let mut o = vec![];
    let tramas: Vec<&[u8]> = pal.ramps.iter().filter(|r| r.trama).map(|r| r.idx.as_slice()).collect();
    for y in 0..s.h as i32 {
        for x in 0..s.w as i32 {
            let p = s.get(x, y);
            if p == 0 {
                continue;
            }
            let viz = N8.map(|(dx, dy)| s.get(x + dx, y + dy));
            if viz.contains(&p) {
                continue;
            }
            let eu = lab[p as usize];
            let cheios = viz.iter().filter(|&&v| v != 0);
            let perto = cheios.clone().map(|&v| dist_lab(eu, lab[v as usize])).fold(f32::MAX, f32::min);
            let brilho = eu[0] > 0.8 && viz.iter().all(|&v| v != 0 && eu[0] > lab[v as usize][0] + 0.05);
            // Elo de malha e brilho de escama: um pixel no meio dos outros tons da mesma trama.
            let elo = || tramas.iter().any(|t| t.contains(&p) && viz.iter().filter(|&v| t.contains(v)).count() >= 3);
            if perto >= 0.08 && !brilho && !elo() {
                o.push((x, y));
            }
        }
    }
    o
}

/// Contornos da silhueta em trechos retos: (direção, comprimento, pixel). Direções 0..3 =
/// direita, baixo, esquerda, cima; o lado cheio fica sempre à direita de quem anda.
fn contornos(s: &Sprite) -> Vec<Vec<(u8, i32, Pos)>> {
    let (w, h) = (s.w as i32 + 1, s.h as i32 + 1);
    let cheio = |x: i32, y: i32| s.opaque(x, y);
    let aresta = |x: i32, y: i32, d: u8| match d {
        0 => cheio(x, y) && !cheio(x, y - 1),
        1 => cheio(x - 1, y) && !cheio(x, y),
        2 => cheio(x - 1, y - 1) && !cheio(x - 1, y),
        _ => cheio(x, y - 1) && !cheio(x - 1, y - 1),
    };
    let pixel = |x: i32, y: i32, d: u8| match d {
        0 => (x, y),
        1 => (x - 1, y),
        2 => (x - 1, y - 1),
        _ => (x, y - 1),
    };
    let mut visto = vec![false; (w * h * 4) as usize];
    let id = |x: i32, y: i32, d: u8| ((y * w + x) * 4 + d as i32) as usize;
    let mut o = vec![];
    for y0 in 0..h {
        for x0 in 0..w {
            for d0 in 0..4u8 {
                if visto[id(x0, y0, d0)] || !aresta(x0, y0, d0) {
                    continue;
                }
                let (mut x, mut y, mut d) = (x0, y0, d0);
                let mut t: Vec<(u8, i32, Pos)> = vec![];
                loop {
                    visto[id(x, y, d)] = true;
                    match t.last_mut() {
                        Some(u) if u.0 == d => u.1 += 1,
                        _ => t.push((d, 1, pixel(x, y, d))),
                    }
                    let (dx, dy) = [(1, 0), (0, 1), (-1, 0), (0, -1)][d as usize];
                    x += dx;
                    y += dy;
                    // Vira primeiro à esquerda: pixels em diagonal fazem parte do mesmo contorno.
                    match [(d + 3) % 4, d, (d + 1) % 4].into_iter().find(|&n| aresta(x, y, n) && !visto[id(x, y, n)]) {
                        Some(n) => d = n,
                        None => break,
                    }
                }
                if t.len() > 1 && t[0].0 == t[t.len() - 1].0 {
                    let u = t.pop().unwrap_or((0, 0, (0, 0)));
                    t[0].1 += u.1;
                    t[0].2 = u.2;
                }
                o.push(t);
            }
        }
    }
    o
}

/// Degraus fora de progressão na silhueta. Devolve (perímetro, posições).
/// Uma diferença de 1 px entre degraus é tolerada: retas de Bresenham alternam assim.
pub fn serrilhado(s: &Sprite) -> (usize, Vec<Pos>) {
    let (mut per, mut o) = (0, vec![]);
    for t in contornos(s) {
        per += t.iter().map(|r| r.1 as usize).sum::<usize>();
        let n = t.len();
        if n < 6 {
            continue;
        }
        for i in 0..n {
            let [a, m1, b, m2, c] = [0, 1, 2, 3, 4].map(|k| t[(i + k) % n]);
            if a.0 != b.0 || b.0 != c.0 || m1.1 != 1 || m2.1 != 1 {
                continue;
            }
            let irregular = if m1.0 == m2.0 {
                b.1 + 2 <= a.1.min(c.1) || b.1 >= a.1.max(c.1) + 2 // escada: 3,1,3 ou 1,3,1
            } else {
                b.1 == 1 && a.1.min(c.1) >= 2 // sobe e desce: ponta ou falha de 1 px
            };
            if irregular {
                o.push(b.2);
            }
        }
    }
    (per, o)
}

/// Degraus da silhueta copiados pela faixa logo abaixo. Devolve (degraus, posições).
pub fn banding(s: &Sprite) -> (usize, Vec<Pos>) {
    let (w, h) = (s.w as i32, s.h as i32);
    let (mut total, mut o) = (0, vec![]);
    // Quatro lados da silhueta: (u, v) anda ao longo da borda e v cresce para dentro.
    for lado in 0..4 {
        let (lu, lv) = if lado < 2 { (w, h) } else { (h, w) };
        let xy = |u: i32, v: i32| match lado {
            0 => (u, v),
            1 => (u, h - 1 - v),
            2 => (v, u),
            _ => (w - 1 - v, u),
        };
        let g = |u: i32, v: i32| {
            let (x, y) = xy(u, v);
            s.get(x, y)
        };
        for v in 0..lv {
            let mut u = 0;
            while u < lu {
                let c = g(u, v);
                let borda = |u: i32| u < lu && g(u, v) == c && g(u, v - 1) == 0;
                if c == 0 || !borda(u) {
                    u += 1;
                    continue;
                }
                let u0 = u;
                while borda(u) {
                    u += 1;
                }
                let dentro = g(u0, v + 1);
                // Só degraus de escada (o contorno continua na linha de dentro) com 2 px ou mais.
                let escada = g(u0 - 1, v + 1) != 0 || g(u, v + 1) != 0;
                if u - u0 < 2 || dentro == 0 || !escada || g(u0 - 1, v) == c || g(u, v) == c {
                    continue;
                }
                total += 1;
                let igual = dentro != c && (u0..u).all(|k| g(k, v + 1) == dentro) && g(u0 - 1, v + 1) != dentro && g(u, v + 1) != dentro;
                if igual {
                    o.push((u - u0, xy(u0, v)));
                }
            }
        }
    }
    // Os degraus mais longos são os que mais aparecem: vêm primeiro.
    o.sort_by_key(|q| std::cmp::Reverse(q.0));
    (total, o.into_iter().map(|q| q.1).collect())
}

fn correlacao(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len() as f64;
    let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        ab += (x - ma) * (y - mb);
        aa += (x - ma) * (x - ma);
        bb += (y - mb) * (y - mb);
    }
    if aa * bb <= 1e-12 { 0.0 } else { ab / (aa * bb).sqrt() }
}

/// Correlação múltipla de `l` com um plano em (x, y): quanto a luz tem direção.
fn direcao(l: &[f64], x: &[f64], y: &[f64]) -> f64 {
    let (a, b, c) = (correlacao(l, x), correlacao(l, y), correlacao(x, y));
    if 1.0 - c * c < 1e-6 {
        return a.abs().max(b.abs());
    }
    ((a * a + b * b - 2.0 * a * b * c) / (1.0 - c * c)).max(0.0).sqrt()
}

/// Sombreado "almofada" por região de mesma rampa. Devolve (% da área, centros).
pub fn pillow(s: &Sprite, pal: &Palette, lab: &[[f32; 3]]) -> (f64, Vec<Pos>) {
    let (w, h) = (s.w, s.h);
    let grupo: Vec<u8> = (0..=255u8).map(|i| pal.ramp_of(i).map_or(i, |r| (r % 255) as u8 + 1)).collect();
    // O contorno da silhueta fica de fora: ele é escuro por estilo, não por sombreado.
    let mut reg = Sprite::new(w, h);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            if s.opaque(x, y) && N4.iter().all(|&(dx, dy)| s.opaque(x + dx, y + dy)) {
                reg.set(x, y, grupo[s.get(x, y) as usize].max(1));
            }
        }
    }
    let (rot, tam) = reg.clusters(false);
    let mut px: Vec<Vec<usize>> = vec![vec![]; tam.len()];
    for (i, &r) in rot.iter().enumerate() {
        if reg.px[i] != 0 && tam[r as usize] >= 40 {
            px[r as usize].push(i);
        }
    }
    // Distância em camadas (vizinhança 4) até a borda da própria região.
    let mut dist = vec![0u32; w * h];
    let (mut area, mut ruim, mut onde) = (0usize, 0usize, vec![]);
    for p in px.iter().filter(|p| !p.is_empty()) {
        area += p.len();
        let r = rot[p[0]];
        let viz = |i: usize| N4.map(|(dx, dy)| {
            let (x, y) = ((i % w) as i32 + dx, (i / w) as i32 + dy);
            (x >= 0 && y >= 0 && x < w as i32 && y < h as i32).then(|| y as usize * w + x as usize).filter(|&j| rot[j] == r)
        });
        let mut fila: std::collections::VecDeque<usize> = p.iter().copied().filter(|&i| viz(i).iter().any(|v| v.is_none())).collect();
        fila.iter().for_each(|&i| dist[i] = 1);
        while let Some(i) = fila.pop_front() {
            for j in viz(i).into_iter().flatten() {
                if dist[j] == 0 {
                    dist[j] = dist[i] + 1;
                    fila.push_back(j);
                }
            }
        }
        let l: Vec<f64> = p.iter().map(|&i| lab[s.px[i] as usize][0] as f64).collect();
        let media = l.iter().sum::<f64>() / l.len() as f64;
        let desvio = (l.iter().map(|v| (v - media).powi(2)).sum::<f64>() / l.len() as f64).sqrt();
        if desvio < 0.02 {
            continue; // região chapada
        }
        let d: Vec<f64> = p.iter().map(|&i| dist[i] as f64).collect();
        let x: Vec<f64> = p.iter().map(|&i| (i % w) as f64).collect();
        let y: Vec<f64> = p.iter().map(|&i| (i / w) as f64).collect();
        if correlacao(&l, &d) > 0.6 && direcao(&l, &x, &y) < 0.4 {
            ruim += p.len();
            let n = p.len() as f64;
            onde.push(((x.iter().sum::<f64>() / n) as i32, (y.iter().sum::<f64>() / n) as i32));
        }
    }
    (100.0 * ruim as f64 / area.max(1) as f64, onde)
}

pub fn contraste(s: &Sprite, lab: &[[f32; 3]]) -> f64 {
    let mut l: Vec<f32> = s.px.iter().filter(|&&p| p != 0).map(|&p| lab[p as usize][0]).collect();
    if l.is_empty() {
        return 0.0;
    }
    l.sort_by(f32::total_cmp);
    let q = |t: f64| l[((l.len() - 1) as f64 * t).round() as usize] as f64;
    q(0.98) - q(0.02)
}

/// A troca de cor em (x, y) se explica por movimento? Sim, se a cor nova já encostava no pixel
/// em `a` (borda entre tons andou 1 px) ou se o desenho em volta já existia a até 3 px dali.
fn deslocou(a: &Sprite, b: &Sprite, x: i32, y: i32) -> bool {
    let v = b.get(x, y);
    if N8.iter().any(|&(dx, dy)| a.get(x + dx, y + dy) == v) {
        return true;
    }
    (-3..=3).any(|dy| {
        (-3..=3).any(|dx| (dx, dy) != (0, 0) && a.get(x + dx, y + dy) == v && N8.iter().filter(|&&(u, w)| a.get(x + dx + u, y + dy + w) == b.get(x + u, y + w)).count() >= 7)
    })
}

/// Pixels que piscam (A, B, A) sem movimento em volta. Devolve (%, [quadro, x, y]).
pub fn tremulacao(a: &Anim) -> Option<(f64, Vec<Value>)> {
    let n = a.frames.len();
    if n < 3 {
        return None;
    }
    let trios: Vec<usize> = if a.looped { (0..n).collect() } else { (0..n - 2).collect() };
    let (mut base, mut onde) = (0usize, vec![]);
    let mut total = 0usize;
    for i in trios {
        let [p, q, r] = [i, (i + 1) % n, (i + 2) % n].map(|k| &a.frames[k].sprite);
        if (p.w, p.h) != (q.w, q.h) || (q.w, q.h) != (r.w, r.h) {
            return None;
        }
        base += q.count_opaque();
        let mut pisca = Sprite::new(q.w, q.h);
        for y in 0..q.h as i32 {
            for x in 0..q.w as i32 {
                let (u, v, t) = (p.get(x, y), q.get(x, y), r.get(x, y));
                if u != t || u == v || u == 0 || v == 0 {
                    continue;
                }
                let parado = (-2..=2).all(|dy| (-2..=2).all(|dx| {
                    let o = q.opaque(x + dx, y + dy);
                    p.opaque(x + dx, y + dy) == o && r.opaque(x + dx, y + dy) == o
                }));
                if parado && !deslocou(p, q, x, y) {
                    pisca.set(x, y, 1);
                }
            }
        }
        // Mancha grande que vai e volta é algo passando na frente (o pé sobre a sombra).
        let (ilha, area) = pisca.clusters(true);
        for k in (0..pisca.px.len()).filter(|&k| pisca.px[k] != 0 && area[ilha[k] as usize] <= 4) {
            total += 1;
            if onde.len() < 20 {
                onde.push(json!([(i + 1) % n, k % q.w, k / q.w]));
            }
        }
    }
    Some((100.0 * total as f64 / base.max(1) as f64, onde))
}

/// Diferença último→primeiro em relação à mediana das diferenças entre vizinhos.
pub fn emenda(a: &Anim) -> Option<f64> {
    let n = a.frames.len();
    if !a.looped || n < 3 {
        return None;
    }
    let dif = |i: usize, j: usize| a.frames[i].sprite.px.iter().zip(&a.frames[j].sprite.px).filter(|(p, q)| p != q).count() as f64;
    let mut d: Vec<f64> = (0..n - 1).map(|i| dif(i, i + 1)).collect();
    d.sort_by(f64::total_cmp);
    // Corpo que respira em pixels inteiros tem muitos passos quase nulos e um ou dois degraus: a volta ao
    // começo só é um salto se passar também do maior degrau do meio do ciclo.
    let med = ((d[(n - 1) / 2] + d[(n - 2) / 2]) / 2.0).max(d[n - 2] / 2.0);
    let fim = dif(n - 1, 0);
    // Animação quase parada: abaixo de 1 pixel de mediana a razão perde o sentido.
    Some(if med < 1.0 { if fim < 1.0 { 1.0 } else { 1.0 + fim } } else { fim / med })
}

/// Quanto a base do sprite varia em relação ao pivô entre os quadros de contato. Uma
/// distância constante é aceita: sombra no chão ou barra da capa ficam abaixo do pé.
pub fn pivo(a: &Anim) -> Option<(f64, Vec<Value>)> {
    let mut q: Vec<usize> = a.events.iter().filter(|e| e.name.starts_with("contato") || e.name == "aterrissa").map(|e| e.frame).filter(|&f| f < a.frames.len()).collect();
    q.sort_unstable();
    q.dedup();
    let base: Vec<(usize, i32)> = q.into_iter().filter_map(|f| Some((f, a.frames[f].sprite.bbox()?.y1 - 1))).collect();
    if base.len() < 2 {
        return None;
    }
    let (min, max) = (base.iter().map(|b| b.1).min()?, base.iter().map(|b| b.1).max()?);
    let onde = base.iter().take(20).map(|&(f, y)| json!([f, a.pivot.0, y])).collect();
    Some(((max - min) as f64, onde))
}

// ---------------------------------------------------------------- montagem

fn posicoes(p: &[Pos], quadro: Option<usize>) -> Vec<Value> {
    p.iter().take(20).map(|&(x, y)| quadro.map_or(json!([x, y]), |q| json!([q, x, y]))).collect()
}

/// Regras que valem para um conjunto de quadros da mesma arte (1 para sprite parado).
fn comuns(quadros: &[&Sprite], pal: &Palette, anim: bool) -> Vec<Regra> {
    let lab = labs(pal);
    struct M {
        fora: Vec<Pos>,
        orf: (f64, Vec<Pos>),
        ser: (f64, Vec<Pos>),
        ban: (f64, Vec<Pos>),
        pil: (f64, Vec<Pos>),
        con: f64,
    }
    let m: Vec<M> = quadros
        .par_iter()
        .map(|s| {
            let cheios = s.count_opaque().max(1) as f64;
            let fora = (0..s.px.len()).filter(|&i| s.px[i] as usize >= pal.colors.len()).map(|i| ((i % s.w) as i32, (i / s.w) as i32)).collect();
            let o = orfaos(s, &lab, pal);
            let (per, j) = serrilhado(s);
            let (deg, b) = banding(s);
            M {
                fora,
                orf: (100.0 * o.len() as f64 / cheios, o),
                ser: (100.0 * j.len() as f64 / per.max(1) as f64, j),
                // Poucos degraus não formam padrão.
                ban: (if deg < 6 { 0.0 } else { 100.0 * b.len() as f64 / deg as f64 }, b),
                pil: pillow(s, pal, &lab),
                con: contraste(s, &lab),
            }
        })
        .collect();
    let n = m.len().max(1) as f64;
    // Média dos quadros; as posições vêm primeiro dos piores.
    let media = |id: &str, f: &dyn Fn(&M) -> &(f64, Vec<Pos>)| {
        let mut ordem: Vec<usize> = (0..m.len()).collect();
        ordem.sort_by(|&a, &b| f(&m[b]).0.total_cmp(&f(&m[a]).0));
        let onde = ordem.iter().flat_map(|&q| posicoes(&f(&m[q]).1, anim.then_some(q))).take(20).collect();
        Regra::nova(id, m.iter().map(|x| f(x).0).sum::<f64>() / n, onde)
    };
    let mut usa = [0usize; 256];
    quadros.iter().for_each(|s| s.px.iter().for_each(|&p| usa[p as usize] += 1));
    let mut raras: Vec<usize> = (1..256).filter(|&i| usa[i] > 0).collect();
    let cores = raras.len();
    raras.sort_by_key(|&i| usa[i]);
    let raras = raras.iter().take(8).map(|&i| json!({"i": i, "cor": pf_core::color::hex(pal.rgb(i as u8)), "px": usa[i]})).collect();
    let mut r = vec![
        Regra::nova("cores_fora_da_paleta", m.iter().map(|x| x.fora.len()).sum::<usize>() as f64, m.iter().enumerate().flat_map(|(q, x)| posicoes(&x.fora, anim.then_some(q))).take(20).collect()),
        Regra::nova("transparencia_parcial", 0.0, vec![]),
        Regra::nova("nao_nativo", ampliacao(quadros) as f64, vec![]),
        Regra::nova("qtde_cores", cores as f64, raras),
        media("pixels_orfaos", &|x| &x.orf),
        media("serrilhado", &|x| &x.ser),
        media("banding", &|x| &x.ban),
        media("pillow_shading", &|x| &x.pil),
        Regra::nova("contraste", m.iter().map(|x| x.con).sum::<f64>() / n, vec![]),
    ];
    if anim {
        folga_do_miudo(&mut r, quadros);
    }
    r
}

/// O que se mede em porcentagem e pesa mais em desenho pequeno.
const DE_MIUDO: [&str; 2] = ["pixels_orfaos", "serrilhado"];

/// Em sprite pequeno, olho, botão e fio de lâmina têm um pixel cada, e o contorno é todo de degraus curtos: a
/// mesma conta pesa mais na porcentagem.
fn folga_do_miudo(r: &mut [Regra], quadros: &[&Sprite]) {
    let alt = quadros.iter().filter_map(|s| s.bbox()).map(|b| b.h()).max().unwrap_or(64).max(1);
    let k = (64.0 / alt as f64).clamp(1.0, 2.0);
    r.iter_mut().filter(|x| DE_MIUDO.contains(&x.def.id)).for_each(|x| x.limite *= k);
}

/// Regras de um ícone que o programa desenhou. Friso de baú acompanha a beirada de propósito, e a bola de um
/// frasco clareia no meio: faixa copiada e almofada não dizem nada aqui. Se ele se lê, quem mede é o item.
pub fn icone(s: &Sprite, pal: &Palette) -> Vec<Regra> {
    let mut r = estatico(s, pal);
    r.retain(|x| !["banding", "pillow_shading"].contains(&x.def.id));
    folga_do_miudo(&mut r, &[s]);
    r
}

pub fn estatico(s: &Sprite, pal: &Palette) -> Vec<Regra> {
    comuns(&[s], pal, false)
}

/// Regras de um sheet já aberto. Na demonstração de luz as cores mudam de propósito, então as
/// regras de tempo não se aplicam.
pub fn da_folha(f: &export::Folha, a: &Anim) -> Vec<Regra> {
    do_tipo(animacao(a, &f.pal), f.json["pixelforce"]["tipo"].as_str().unwrap_or(""))
}

/// Tira as regras que não valem para aquele tipo de desenho.
pub fn do_tipo(mut r: Vec<Regra>, tipo: &str) -> Vec<Regra> {
    let fora: &[&str] = match tipo {
        // A luz muda de propósito a cada quadro.
        "luz" => &["tremulacao", "emenda_do_loop"],
        // Clarão brilha do centro para fora, e faísca é pixel solto.
        "efeito" => &["pillow_shading", "contraste", "pixels_orfaos", "banding"],
        _ => &[],
    };
    r.retain(|x| !fora.contains(&x.def.id));
    // O desconto do sprite pequeno é para arte gerada. Na que veio de imagem, pixel solto é resto da foto.
    if !["volume", "modelo3d", "bicho", "vestido", "peca"].contains(&tipo) {
        r.iter_mut().filter(|x| DE_MIUDO.contains(&x.def.id)).for_each(|x| x.limite = x.def.limite);
    }
    r
}

pub fn animacao(a: &Anim, pal: &Palette) -> Vec<Regra> {
    let q: Vec<&Sprite> = a.frames.iter().map(|f| &f.sprite).collect();
    let mut r = comuns(&q, pal, true);
    let iguais = q.windows(2).all(|w| (w[0].w, w[0].h) == (w[1].w, w[1].h));
    r.push(Regra::nova("quadros_iguais", iguais as u8 as f64, vec![]));
    if let Some((v, onde)) = tremulacao(a) {
        r.push(Regra::nova("tremulacao", v, onde));
    }
    if let Some(v) = emenda(a).filter(|_| iguais) {
        r.push(Regra::nova("emenda_do_loop", v, vec![json!([a.frames.len() - 1]), json!([0])]));
    }
    if let Some((v, onde)) = pivo(a) {
        let mut x = Regra::nova("pivo_estavel", v, onde);
        // Em sprite alto, 2.5% da altura ainda não se percebe.
        let alt = q.iter().filter_map(|s| s.bbox()).map(|b| b.h()).max().unwrap_or(0);
        x.limite = (alt as f64 * 0.025).round().max(2.0);
        r.push(x);
    }
    r
}

/// Lint de um PNG qualquer, inclusive os que o carregador indexado recusa.
pub fn arquivo_png(p: &Path) -> Res<Vec<Regra>> {
    let (s, pal, mut fora, parcial) = match export::abrir_sprite(p) {
        Ok((s, pal)) => (s, pal, vec![], vec![]),
        Err(_) => export::indexar(&io::load_rgba(p)?),
    };
    // Paleta declarada no .json ao lado manda mais que a do PNG.
    let lado = std::fs::read_to_string(p.with_extension("json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| export::paleta_do_json(&v).ok());
    if let Some(q) = lado {
        let intrusa: Vec<bool> = (0..=255u8).map(|i| i != 0 && !q.colors[1..].contains(&pal.rgb(i))).collect();
        fora = (0..s.px.len()).filter(|&i| intrusa[s.px[i] as usize]).collect();
    }
    let mut r = estatico(&s, &pal);
    let pos = |v: &[usize]| v.iter().take(20).map(|&i| json!([i % s.w, i / s.w])).collect::<Vec<_>>();
    if !fora.is_empty() {
        r[0] = Regra::nova("cores_fora_da_paleta", fora.len() as f64, pos(&fora));
    }
    r[1] = Regra::nova("transparencia_parcial", parcial.len() as f64, pos(&parcial));
    Ok(r)
}

/// Lint de cada animação do sheet: (nome, regras).
pub fn arquivo_sheet(p: &Path) -> Res<Vec<(String, Vec<Regra>)>> {
    let f = export::ler_sheet(p)?;
    // Alfa parcial só pode vir de sheet de terceiros gravado em RGBA.
    let parcial = if io::load_png(&f.png).is_ok() { 0 } else { io::load_rgba(&f.png)?.px.iter().filter(|c| c[3] != 0 && c[3] != 255).count() };
    Ok(f.anims
        .iter()
        .map(|a| {
            let mut r = da_folha(&f, a);
            r[1].valor = parcial as f64;
            (a.name.clone(), r)
        })
        .collect())
}

/// Folha de quadros animados. A de ícones (frames por nome) é avaliada como imagem parada.
fn json_e_sheet(p: &Path) -> bool {
    io::read_json(p).is_ok_and(|v| export::e_sheet(&v) && v["frames"].is_array())
}

/// Arquivos avaliáveis de uma pasta: sheets e sprites, sem prévias, conferências e originais.
pub fn listar(pasta: &Path) -> Res<Vec<PathBuf>> {
    let mut o = vec![];
    let mut pilha = vec![(pasta.to_path_buf(), 0)];
    while let Some((d, nivel)) = pilha.pop() {
        let mut itens: Vec<PathBuf> = std::fs::read_dir(&d).map_err(|e| format!("{}: {e}", d.display()))?.filter_map(|e| e.ok().map(|e| e.path())).collect();
        itens.sort();
        for p in itens {
            let nome = radical(&p).to_lowercase();
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
            if p.is_dir() {
                if nivel < 4 && nome != "gifs" && nome != "previas" {
                    pilha.push((p, nivel + 1));
                }
            } else if ext == "json" {
                if json_e_sheet(&p) {
                    o.push(p);
                }
            } else if ext == "png" && !nome.ends_with("_x4") && !["confer", "overlay", "original"].iter().any(|k| nome.contains(k)) {
                let j = p.with_extension("json");
                if !(j.exists() && json_e_sheet(&j)) {
                    o.push(p);
                }
            }
        }
    }
    o.sort();
    Ok(o)
}

/// Nome do arquivo em que cada comando deixa o próprio veredito, na pasta de saída.
pub const VEREDITO: &str = "veredito.json";

/// Anota na pasta o que o comando achou do que fez. Rosto, corpo e textos não se medem de novo só
/// pelo PNG: sem isto, um personagem reprovado chegaria à entrega sem ninguém notar.
pub fn anotar(pasta: &Path, comando: &str, v: &Value) {
    let f = pasta.join(VEREDITO);
    let mut m = io::read_json(&f).ok().and_then(|v| v.as_object().cloned()).unwrap_or_default();
    // Refazer a mesma pessoa por outro comando (volume, depois de criar) troca o veredito dela.
    let lugar = if matches!(comando, "criar" | "volume" | "bicho" | "modelo3d" | "vestir" | "animate") { "personagem" } else { comando };
    let lista = |x: &Value| x["conserto"].as_array().cloned().unwrap_or_default();
    let mut por = |x: &Value, aprovado: bool, conserto: &[Value]| {
        // O arquivo principal diz qual das coisas da pasta é esta, e se ela ainda está lá.
        let arq = ["/json", "/acoes/0/json", "/frente", "/para_o_jogo/0", "/efeitos/0/json"].iter().find_map(|k| Path::new(x.pointer(k)?.as_str()?).strip_prefix(pasta).ok().map(Path::to_path_buf));
        let nome = x["nome"].as_str().map(String::from).filter(|_| x["png"].is_null()).or_else(|| arq.as_ref().filter(|_| comando != "vfx").map(|a| radical(a).trim_end_matches(".tela").to_string()));
        let com = |a: &str| nome.as_ref().map_or(a.to_string(), |n| format!("{a} {n}"));
        m.insert(com(lugar), json!({"feito_por": com(comando), "arquivo": arq.map(|a| caminho(&a)), "aprovado": aprovado, "conserto": conserto}));
    };
    // Cada tela é uma entrega: refazer só o HUD não mexe no veredito do inventário.
    let telas = v["telas"].as_array().cloned().unwrap_or_default();
    telas.iter().for_each(|t| por(t, t["aprovado"] == json!(true), &lista(t)));
    let delas: Vec<Value> = telas.iter().flat_map(lista).collect();
    let resto: Vec<Value> = lista(v).into_iter().filter(|c| !delas.contains(c)).collect();
    por(v, if telas.is_empty() { v["aprovado"] == json!(true) } else { resto.is_empty() }, &resto);
    let _ = export::gravar_json(&f, &Value::Object(m));
}

/// Junta os vereditos guardados na pasta e abaixo dela: (quantos, o que falta consertar).
fn anotados(pasta: &Path, nivel: usize) -> (usize, Vec<String>) {
    let (mut n, mut o) = (0, vec![]);
    for (quem, v) in io::read_json(pasta.join(VEREDITO)).ok().and_then(|v| v.as_object().cloned()).unwrap_or_default() {
        // O que foi apagado da pasta não entra na entrega.
        if v["arquivo"].as_str().is_some_and(|a| !pasta.join(a).exists()) {
            continue;
        }
        let quem = v["feito_por"].as_str().unwrap_or(&quem);
        n += 1;
        if v["aprovado"] == json!(false) {
            let l: Vec<&str> = v["conserto"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            o.extend(l.iter().map(|c| format!("{} ({quem}): {c}", caminho(pasta))));
            if l.is_empty() {
                o.push(format!("{} ({quem}): reprovado; rode o comando de novo e siga o conserto", caminho(pasta)));
            }
        }
    }
    if nivel < 5 {
        let mut d: Vec<PathBuf> = std::fs::read_dir(pasta).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        d.sort();
        for p in d {
            let (k, l) = anotados(&p, nivel + 1);
            n += k;
            o.extend(l);
        }
    }
    (n, o)
}

/// O que se mede na arte de uma pasta ou arquivo.
pub struct Medicao {
    pub conserto: Vec<String>,
    /// Desenhos com alguma regra reprovada, do pior para o melhor.
    itens: Vec<Value>,
    regras: Vec<&'static str>,
    notas: Vec<i64>,
    vereditos: usize,
}

/// Mede sheets e sprites e junta os vereditos que os comandos deixaram guardados.
pub fn medir(c: &Path) -> Res<Medicao> {
    let arqs = if c.is_dir() { listar(c)? } else { vec![c.to_path_buf()] };
    let base = if c.is_dir() { c } else { c.parent().unwrap_or(c) };
    let (vereditos, mut conserto) = anotados(base, 0);
    // (arquivo, ação, regras) de cada desenho, medido agora.
    type Medido = (PathBuf, Res<Vec<(Option<String>, Vec<Regra>)>>);
    let medidos: Vec<Medido> = arqs
        .par_iter()
        .map(|a| {
            let r = if a.extension().is_some_and(|e| e == "json") { arquivo_sheet(a).map(|l| l.into_iter().map(|(t, r)| (Some(t), r)).collect()) } else { arquivo_png(a).map(|r| vec![(None, r)]) };
            (a.clone(), r)
        })
        .collect();
    let (mut itens, mut regras, mut notas) = (vec![], vec![], vec![]);
    for (a, r) in &medidos {
        let nome = a.strip_prefix(base).map(caminho).unwrap_or_else(|_| caminho(a));
        match r {
            Err(e) => {
                conserto.push(format!("{nome}: {e}"));
                itens.push(json!({"arquivo": nome, "erro": e}));
            }
            Ok(l) => {
                for (acao, r) in l {
                    notas.push(nota(r));
                    if reprovadas(r).next().is_none() {
                        continue;
                    }
                    let mut v = resumo(r);
                    v["arquivo"] = json!(nome);
                    v["aprovado"] = json!(aprovado(r));
                    if let Some(t) = acao {
                        v["acao"] = json!(t);
                    }
                    itens.push(v);
                    regras.extend(reprovadas(r));
                }
                // Um conserto por arquivo e regra, com a pior ação.
                for d in &DEFS {
                    let ruins: Vec<(&Option<String>, &Regra)> = l.iter().filter(|x| !aprovado(&x.1)).flat_map(|(t, r)| r.iter().filter(|x| x.def.id == d.id && !x.ok()).map(move |x| (t, x))).collect();
                    let Some(p) = ruins.iter().max_by(|a, b| a.1.falta().total_cmp(&b.1.falta())) else { continue };
                    conserto.push(format!("{nome}{}: {} = {} (limite {}). Mude: {}; se veio de criar, bicho, volume, modelo3d ou item: {}", p.0.as_ref().map_or(String::new(), |t| format!(" ({t})")), d.id, arred(p.1.valor), arred(p.1.limite), d.corrigir, d.gerado));
                }
            }
        }
    }
    itens.sort_by_key(|i| (i["aprovado"] == json!(true), i["nota"].as_i64().unwrap_or(0)));
    Ok(Medicao { conserto, itens, regras, notas, vereditos })
}

/// Portão da entrega: tudo o que há na pasta (sheets, sprites, vereditos guardados e arquivos da
/// Godot) num `aprovado` só, com a lista do que consertar.
pub fn portao(c: &Path) -> Res<Value> {
    let m = medir(c)?;
    let godot = crate::godot::conferir::conferir(c);
    let conserto: Vec<&String> = m.conserto.iter().chain(&godot.erros).chain(&godot.avisos).collect();
    let n = m.notas.len();
    if n + m.vereditos + godot.arquivos + m.itens.len() == 0 {
        return Err(format!("{}: nenhum sprite, sheet nem arquivo da Godot nesta pasta", c.display()));
    }
    let (ruins, bons): (Vec<&Value>, Vec<&Value>) = m.itens.iter().partition(|i| i["aprovado"] != json!(true));
    // Aprovado com alguma medida fora: só a conta, para ninguém gastar tempo com o que passou.
    let mut ressalvas: std::collections::BTreeMap<&str, usize> = Default::default();
    for r in bons.iter().flat_map(|i| i["reprovadas"].as_array().into_iter().flatten()) {
        *ressalvas.entry(r["id"].as_str().unwrap_or("")).or_default() += 1;
    }
    let mut v = json!({"ok": true, "caminho": caminho(c), "aprovado": conserto.is_empty(), "conserto": conserto, "nota": m.notas.iter().sum::<i64>() / n.max(1) as i64,
        "conferidos": {"desenhos": n, "reprovados": ruins.len(), "vereditos": m.vereditos, "arquivos_godot": godot.arquivos}});
    if !ruins.is_empty() {
        v["itens"] = json!(ruins[..ruins.len().min(40)]);
        v["legenda"] = legenda(&m.regras);
        v["dica"] = json!("rode lint num arquivo de itens para ver as posições de cada defeito");
    }
    if !ressalvas.is_empty() {
        v["ressalvas"] = json!({"quantos": ressalvas, "nota": "medidas fora do ideal em arquivos aprovados: não precisam de conserto"});
    }
    Ok(v)
}

pub fn comando(p: &Value) -> Saida {
    let c = PathBuf::from(exige(p, "caminho")?);
    if c.is_dir() {
        return Ok((portao(&c)?, None));
    }
    let lado = c.with_extension("json");
    let sheet = if c.extension().is_some_and(|e| e.eq_ignore_ascii_case("json")) {
        let v = io::read_json(&c)?;
        // Folha de ícones: avalia a imagem para a qual ela aponta.
        if let Some(i) = v["meta"]["image"].as_str().filter(|_| v["frames"].is_object()) {
            return comando(&json!({"caminho": caminho(&c.with_file_name(i))}));
        }
        if !json_e_sheet(&c) {
            return Err(format!("{}: não é folha de quadros nem de ícones. Passe o .json do sheet, um .png ou a pasta inteira", c.display()));
        }
        Some(c.clone())
    } else {
        Some(lado).filter(|j| j.exists() && json_e_sheet(j))
    };
    let mut rep = vec![];
    let mut v = match sheet {
        Some(j) => {
            let l = arquivo_sheet(&j)?;
            let media = l.iter().map(|x| nota(&x.1)).sum::<i64>() / l.len().max(1) as i64;
            let ok = l.iter().all(|x| aprovado(&x.1));
            let a: Vec<Value> = l
                .iter()
                .map(|(nome, r)| {
                    rep.extend(reprovadas(r));
                    let mut v = em_json(r, false);
                    v["nome"] = json!(nome);
                    v
                })
                .collect();
            json!({"nota": media, "aprovado": ok, "animacoes": a})
        }
        None => {
            let r = arquivo_png(&c)?;
            rep.extend(reprovadas(&r));
            em_json(&r, true)
        }
    };
    v["ok"] = json!(true);
    v["caminho"] = json!(caminho(&c));
    v["legenda"] = legenda(&rep);
    Ok((v, None))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::tests::{anim, pasta};
    use pf_core::{AnimEvent, Rgba};

    /// Rampa neutra: índice 1 (escuro) a 6 (claro).
    fn cinza() -> Palette {
        Palette::from_colors(&[[24, 24, 28], [62, 62, 66], [104, 104, 108], [148, 148, 152], [196, 196, 200], [246, 246, 248]])
    }

    fn disco(lado: i32, f: impl Fn(f32, f32, f32) -> u8) -> Sprite {
        let mut s = Sprite::new(lado as usize, lado as usize);
        // Raio quebrado: com raio inteiro sobra 1 px solto em cada ponta, defeito que o lint acusa.
        let (c, r) = (lado as f32 / 2.0 - 0.5, lado as f32 / 2.0 - 1.2);
        for y in 0..lado {
            for x in 0..lado {
                let (dx, dy) = ((x as f32 - c) / r, (y as f32 - c) / r);
                let d = (dx * dx + dy * dy).sqrt();
                if d <= 1.0 {
                    s.set(x, y, f(dx, dy, d));
                }
            }
        }
        s
    }
    /// Esfera com luz vinda do alto à esquerda.
    fn esfera_boa() -> Sprite {
        disco(34, |x, y, d| {
            let l = (-0.55 * x - 0.6 * y + 0.58 * (1.0 - d * d).max(0.0).sqrt()).clamp(0.0, 0.999);
            2 + (l * 5.0) as u8
        })
    }
    /// Camadas concêntricas por erosão: banding e almofada ao mesmo tempo.
    fn esfera_almofada() -> Sprite {
        let mut s = disco(34, |_, _, _| 6);
        for tom in 1..6u8 {
            let borda: Vec<Pos> = (0..34 * 34).map(|i| (i % 34, i / 34)).filter(|&(x, y)| s.get(x, y) == 6 && N4.iter().any(|&(dx, dy)| s.get(x + dx, y + dy) < 6 && s.get(x + dx, y + dy) + 1 == tom)).collect();
            borda.iter().for_each(|&(x, y)| s.set(x, y, tom));
        }
        s
    }
    fn valor(r: &[Regra], id: &str) -> f64 {
        r.iter().find(|x| x.id() == id).unwrap_or_else(|| panic!("sem {id}")).valor
    }
    fn passa(r: &[Regra], id: &str) -> bool {
        r.iter().find(|x| x.id() == id).unwrap_or_else(|| panic!("sem {id}")).ok()
    }

    #[test]
    fn sprite_bom_passa_em_tudo() {
        let r = estatico(&esfera_boa(), &cinza());
        for x in &r {
            assert!(x.ok(), "{} = {} (limite {})", x.id(), x.valor, x.limite);
        }
        assert_eq!(nota(&r), 100);
    }

    #[test]
    fn nao_nativo_detecta_ampliacao_e_so_ela() {
        let s = esfera_boa();
        assert_eq!(ampliacao(&[&s]), 1);
        for k in [2, 3, 5] {
            let g = s.scale_int(k);
            assert_eq!(ampliacao(&[&g]), k);
            assert!(nota(&estatico(&g, &cinza())) <= 40);
            // Deslocar a imagem ampliada não esconde a ampliação.
            let mut d = Sprite::new(g.w + 7, g.h + 5);
            d.blit(&g, 1, 3);
            assert_eq!(ampliacao(&[&d]), k);
        }
        // Forma simples demais não prova nada.
        let mut q = Sprite::new(32, 32);
        (0..64).for_each(|i| q.set(8 + i % 8, 8 + i / 8, 1));
        assert_eq!(ampliacao(&[&q]), 1);
        assert_eq!(ampliacao(&[&Sprite::new(8, 8)]), 1);
    }

    #[test]
    fn picado_separa_mosaico_de_mancha_larga() {
        let mut s = Sprite::new(12, 12);
        s.px.fill(1);
        assert_eq!(picado(&s), 0.0);
        // Metade em blocos de 2x2 de cores alternadas: cada um tem 4 pixels.
        (0..12).for_each(|y| (0..6).for_each(|x| s.set(x, y, 2 + ((x / 2 + (y / 2) * 2) % 4) as u8)));
        assert!((picado(&s) - 50.0).abs() < 0.1, "{}", picado(&s));
        assert_eq!(picado(&Sprite::new(4, 4)), 0.0);
    }

    #[test]
    fn orfaos_positivos_e_tolerancias() {
        let lab = labs(&cinza());
        let mut s = Sprite::new(20, 20);
        s.px.fill(2);
        assert!(orfaos(&s, &lab, &cinza()).is_empty());
        s.set(5, 5, 4); // ruído de contraste alto
        s.set(12, 12, 6); // brilho especular cercado
        assert_eq!(orfaos(&s, &lab, &cinza()), vec![(5, 5)]);
        s.set(9, 5, 4);
        s.set(10, 6, 4); // par em diagonal já é grupo
        assert_eq!(orfaos(&s, &lab, &cinza()), vec![(5, 5)]);
        // Contraste baixo contra o vizinho conta como suavização.
        let p = Palette::from_colors(&[[100, 100, 100], [106, 106, 106]]);
        let mut s = Sprite::new(9, 9);
        s.px.fill(1);
        s.set(4, 4, 2);
        assert!(orfaos(&s, &labs(&p), &p).is_empty());
        // Pixel solto no vazio é órfão.
        let mut s = Sprite::new(9, 9);
        s.set(4, 4, 1);
        assert_eq!(orfaos(&s, &lab, &cinza()).len(), 1);
        // Escama: o pixel claro no meio dos outros tons da trama faz parte dela; no meio de outra cor, não.
        let mut p = cinza();
        p.ramps = vec![pf_core::Ramp { name: "aco".into(), idx: vec![2, 3, 4], trama: true }];
        let mut s = Sprite::new(9, 9);
        s.px.fill(2);
        s.set(4, 4, 4);
        assert!(orfaos(&s, &lab, &p).is_empty());
        s.px.fill(1);
        s.set(4, 4, 4);
        assert_eq!(orfaos(&s, &lab, &p), vec![(4, 4)]);
    }

    /// Silhueta com topo em escada, de degraus dados.
    fn escada(deg: &[i32]) -> Sprite {
        let w: i32 = deg.iter().sum();
        let h = deg.len() as i32 + 6;
        let mut s = Sprite::new(w as usize, h as usize);
        let mut x = 0;
        for (k, &l) in deg.iter().enumerate() {
            for i in 0..l {
                (h - 6 - k as i32..h).for_each(|y| s.set(x + i, y, 1));
            }
            x += l;
        }
        s
    }

    #[test]
    fn serrilhado_so_em_degraus_irregulares() {
        assert_eq!(serrilhado(&escada(&[3, 1, 3])).1.len(), 1);
        assert_eq!(serrilhado(&escada(&[2, 5, 2, 2])).1.len(), 1);
        for bom in [&[6, 4, 3, 2, 1, 1][..], &[1, 1, 2, 3, 5], &[3, 3, 3, 3], &[3, 2, 3, 2, 3]] {
            assert!(serrilhado(&escada(bom)).1.is_empty(), "{bom:?}");
        }
        for lado in [16, 33, 64] {
            let (per, j) = serrilhado(&disco(lado, |_, _, _| 1));
            assert!(j.is_empty() && per as i32 > 2 * lado, "círculo de {lado}: {j:?}");
        }
        // Borda ruidosa reprova pela regra completa.
        let limpo = disco(40, |_, _, _| 1);
        let mut s = limpo.clone();
        for (x, y) in (0..1600).map(|i| (i % 40, i / 40)) {
            if N4.iter().any(|&(a, b)| !limpo.opaque(x + a, y + b)) && pf_core::dither::hash(x, y, 3) > 0.5 {
                s.set(x, y, 0);
            }
        }
        assert!(passa(&estatico(&limpo, &cinza()), "serrilhado"));
        let r = estatico(&s, &cinza());
        assert!(!passa(&r, "serrilhado"), "{}", valor(&r, "serrilhado"));
        // Um pixel solto em cima de uma reta, e a falha equivalente.
        for y in [3, 4] {
            let mut s = Sprite::new(20, 12);
            (4 * 20..200).filter(|i| i % 20 > 1 && i % 20 < 18).for_each(|i| s.px[i] = 1);
            s.set(9, y, if y == 3 { 1 } else { 0 });
            assert_eq!(serrilhado(&s).1.len(), 1);
        }
    }

    #[test]
    fn banding_e_almofada() {
        let (ruim, boa) = (estatico(&esfera_almofada(), &cinza()), estatico(&esfera_boa(), &cinza()));
        assert!(valor(&ruim, "banding") > 80.0, "{}", valor(&ruim, "banding"));
        assert!(valor(&boa, "banding") < 25.0, "{}", valor(&boa, "banding"));
        assert_eq!(valor(&ruim, "pillow_shading"), 100.0);
        assert_eq!(valor(&boa, "pillow_shading"), 0.0);
        // Chapado com contorno não é almofada nem banding.
        let chapado = disco(34, |_, _, d| if d > 0.93 { 1 } else { 4 });
        let r = estatico(&chapado, &cinza());
        assert!(passa(&r, "pillow_shading") && passa(&r, "banding"), "{}", valor(&r, "banding"));
    }

    #[test]
    fn contraste_e_qtde_de_cores() {
        assert!(passa(&estatico(&esfera_boa(), &cinza()), "contraste"));
        let r = estatico(&disco(30, |x, _, _| if x < 0.0 { 3 } else { 4 }), &cinza());
        assert!(!passa(&r, "contraste") && passa(&r, "qtde_cores"));
        let muitas: Vec<[u8; 3]> = (0..60).map(|i| [i * 4, 90, 200 - i * 3]).collect();
        let mut s = Sprite::new(60, 10);
        (0..600).for_each(|i| s.px[i] = (i % 60) as u8 + 1);
        assert_eq!(valor(&estatico(&s, &Palette::from_colors(&muitas)), "qtde_cores"), 60.0);
    }

    #[test]
    fn folga_do_miudo_e_so_da_arte_gerada() {
        let limite = |lado: usize, tipo: &str| {
            let mut a = parada(4);
            a.frames.iter_mut().for_each(|f| { f.sprite = Sprite::new(lado, lado); f.sprite.px.fill(2); });
            do_tipo(animacao(&a, &cinza()), tipo).iter().find(|r| r.id() == "pixels_orfaos").unwrap().limite
        };
        assert_eq!((limite(32, "volume"), limite(40, "bicho"), limite(80, "volume")), (4.0, 3.2, 2.0));
        // Foto reduzida e sheet sem tipo ficam no limite cheio.
        assert_eq!((limite(32, "personagem"), limite(32, "")), (2.0, 2.0));
        let mut s = Sprite::new(16, 16);
        s.px.fill(2);
        let de = |r: Vec<Regra>| r.iter().find(|r| r.id() == "serrilhado").unwrap().limite;
        assert_eq!((de(icone(&s, &cinza())), de(estatico(&s, &cinza()))), (6.0, 3.0));
    }

    #[test]
    fn indice_fora_da_paleta() {
        let mut s = esfera_boa();
        assert!(passa(&estatico(&s, &cinza()), "cores_fora_da_paleta"));
        s.set(15, 15, 77);
        let r = estatico(&s, &cinza());
        assert_eq!((valor(&r, "cores_fora_da_paleta"), &r[0].onde), (1.0, &vec![json!([15, 15])]));
        assert!(nota(&r) <= 40);
    }

    #[test]
    fn png_comum_com_alfa_parcial_e_cores_livres() {
        let d = pasta("lint_png");
        let mut im = Rgba::new(40, 40);
        for (i, p) in im.px.iter_mut().enumerate() {
            *p = [(i % 40 * 6) as u8, (i / 40 * 6) as u8, (i % 7 * 30) as u8, 255];
        }
        im.px[3][3] = 120;
        io::save_rgba(d.join("hd.png"), &im).unwrap();
        let r = arquivo_png(&d.join("hd.png")).unwrap();
        assert_eq!(valor(&r, "transparencia_parcial"), 1.0);
        assert!(valor(&r, "cores_fora_da_paleta") > 500.0 && nota(&r) <= 40);
        // Sprite gravado pela ferramenta: nada fora e nada parcial.
        crate::cmd::gravar_sprite(&d.join("bom.png"), &esfera_boa(), &cinza(), None).unwrap();
        let r = arquivo_png(&d.join("bom.png")).unwrap();
        assert!(passa(&r, "transparencia_parcial") && passa(&r, "cores_fora_da_paleta"));
        // Cor trocada no PNG, mas não na paleta declarada ao lado.
        let mut q = cinza();
        q.colors[3] = [255, 0, 0];
        io::save_png(d.join("bom.png"), &esfera_boa(), &q).unwrap();
        assert!(!passa(&arquivo_png(&d.join("bom.png")).unwrap(), "cores_fora_da_paleta"));
        let v = comando(&json!({"caminho": d.to_str().unwrap()})).unwrap().0;
        assert_eq!(v["itens"].as_array().unwrap().len(), 2);
        // A legenda explica o que reprovou em qualquer dos arquivos, e só isso.
        let l = v["legenda"]["regras"].as_object().unwrap();
        assert!(l.contains_key("cores_fora_da_paleta") && !l.contains_key("tremulacao"), "{l:?}");
        std::fs::remove_dir_all(d).unwrap();
    }

    fn parada(n: usize) -> Anim {
        let mut a = anim("idle", n, 20, 24, 3);
        let s = a.frames[0].sprite.clone();
        a.frames.iter_mut().for_each(|f| f.sprite = s.clone());
        a.events.clear();
        a
    }

    #[test]
    fn tremulacao_so_conta_pisca_sem_movimento() {
        assert_eq!(tremulacao(&parada(4)).unwrap().0, 0.0);
        let mut a = parada(4);
        a.frames[2].sprite.set(9, 9, 5);
        let (v, onde) = tremulacao(&a).unwrap();
        assert!(v > 0.0);
        assert_eq!(onde, vec![json!([2, 9, 9])]);
        // Um pé que passa um quadro sobre a sombra vai e volta, mas é grande: não pisca.
        let mut a = parada(4);
        (0..12).for_each(|i| a.frames[2].sprite.set(7 + i % 4, 8 + i / 4, 5));
        assert_eq!(tremulacao(&a).unwrap().0, 0.0);
        // Borda entre dois tons que anda 1 px e volta também não.
        let mut a = parada(4);
        a.frames[1].sprite.set(8, 12, 3); // o tom 3 ocupa a metade de cima, até a linha 11
        assert_eq!(tremulacao(&a).unwrap().0, 0.0);
        // Mudança que fica (A, B, B, B) não pisca: só a volta do loop conta, e aqui não há loop.
        let mut a = parada(4);
        a.looped = false;
        (1..4).for_each(|k| a.frames[k].sprite.set(9, 9, 5));
        assert_eq!(tremulacao(&a).unwrap().0, 0.0);
        // Corpo com textura que sobe 1 px e volta: tudo muda, nada pisca.
        let mut b = parada(4);
        for (k, f) in b.frames.iter_mut().enumerate() {
            f.sprite = Sprite::new(30, 30);
            for (x, y) in (0..400).map(|i| (i % 20, i / 20)) {
                f.sprite.set(5 + x, 5 + y - (k % 2) as i32, 1 + (pf_core::dither::hash(x, y, 1) * 5.0) as u8);
            }
        }
        assert_eq!(tremulacao(&b).unwrap().0, 0.0);
        b.frames[1].sprite.set(15, 15, 6); // e um ponto que pisca no meio dele ainda aparece
        assert_eq!(tremulacao(&b).unwrap().1, vec![json!([1, 15, 15])]);
        let m = anim("walk", 4, 20, 24, 3);
        assert_eq!(tremulacao(&m).unwrap().0, 0.0);
        assert!(tremulacao(&parada(2)).is_none());
    }

    #[test]
    fn emenda_mede_salto_do_loop() {
        // Barra que anda 1 px por quadro: só a volta é um salto.
        let mut a = parada(6);
        for (k, f) in a.frames.iter_mut().enumerate() {
            f.sprite = Sprite::new(30, 12);
            (0..48).for_each(|i| f.sprite.set(2 + k as i32 + i % 4, i / 4, 1));
        }
        assert!(emenda(&a).unwrap() > 2.0);
        // Vai e volta: emenda perfeita.
        let ida = a.frames.clone();
        a.frames = [0, 1, 2, 3, 2, 1].map(|k| ida[k].clone()).to_vec();
        assert_eq!(emenda(&a), Some(1.0));
        assert_eq!(emenda(&parada(4)), Some(1.0));
        // Respira: parado, desce 1 px, parado, sobe na volta. O degrau é o mesmo dos dois lados.
        a.frames = [0, 0, 0, 1, 1, 1].map(|k| ida[k].clone()).to_vec();
        assert!(emenda(&a).unwrap() <= 2.0);
        a.looped = false;
        assert!(emenda(&a).is_none() && !animacao(&a, &cinza()).iter().any(|r| r.id() == "emenda_do_loop"));
    }

    #[test]
    fn pivo_compara_sola_e_chao() {
        let mut a = parada(4); // última linha da sola é a 21; pivô logo abaixo, na 22
        assert!(pivo(&a).is_none());
        a.events = vec![AnimEvent { frame: 0, name: "contato_e".into(), x: 0, y: 0 }, AnimEvent { frame: 2, name: "contato_d".into(), x: 0, y: 0 }];
        assert_eq!(pivo(&a).unwrap().0, 0.0);
        let s = a.frames[2].sprite.clone();
        a.frames[2].sprite = Sprite::new(20, 24);
        a.frames[2].sprite.blit(&s, 0, -6);
        assert_eq!(pivo(&a).unwrap().0, 6.0);
        assert!(!passa(&animacao(&a, &cinza()), "pivo_estavel"));
        // O mesmo salto num quadro sem contato é um pulo legítimo.
        a.events[1].frame = 3;
        assert_eq!(pivo(&a).unwrap().0, 0.0);
        // Pivô sempre 5 px acima da base (sombra no chão) continua estável.
        a.pivot.1 -= 5;
        assert_eq!(pivo(&a).unwrap().0, 0.0);
        a.events.pop();
        assert!(pivo(&a).is_none());
    }

    #[test]
    fn quadros_de_tamanhos_diferentes() {
        let mut a = parada(3);
        assert!(passa(&animacao(&a, &cinza()), "quadros_iguais"));
        a.frames[1].sprite = Sprite::new(5, 5);
        let r = animacao(&a, &cinza());
        assert!(!passa(&r, "quadros_iguais"));
    }

    #[test]
    fn lint_de_sheet_por_animacao() {
        let d = pasta("lint_sheet");
        let a = vec![parada(4), { let mut b = anim("walk", 6, 20, 24, 3); b.events.clear(); b }];
        export::gravar_sheet(&d, "h", &a, &cinza(), Default::default()).unwrap();
        for alvo in ["h.json", "h.png"] {
            let v = comando(&json!({"caminho": d.join(alvo).to_str().unwrap()})).unwrap().0;
            assert_eq!(v["animacoes"].as_array().unwrap().len(), 2, "{alvo}");
            assert_eq!(v["animacoes"][1]["nome"], "walk");
        }
        std::fs::remove_dir_all(d).unwrap();
        assert!(comando(&json!({"caminho": "nao_existe.png"})).is_err());
    }

    #[test]
    fn portao_junta_desenhos_e_vereditos() {
        let d = pasta("lint_portao");
        let lint = |c: &Path| comando(&json!({"caminho": c.to_str().unwrap()})).unwrap().0;
        let boa = [Anim { looped: false, events: vec![], ..parada(4) }];
        export::gravar_sheet(&d.join("a"), "h", &boa, &cinza(), Default::default()).unwrap();
        anotar(&d.join("a"), "criar", &json!({"nome": "h", "aprovado": true}));
        let v = lint(&d);
        assert_eq!((&v["aprovado"], &v["conferidos"]["vereditos"]), (&json!(true), &json!(1)), "{v}");
        // Imagem ampliada reprova a pasta inteira e diz qual é.
        io::save_png(d.join("a/grande.png"), &esfera_boa().scale_int(3), &cinza()).unwrap();
        let v = lint(&d);
        assert!(v["aprovado"] == json!(false) && v["conserto"][0].as_str().unwrap().starts_with("a/grande.png: nao_nativo"), "{v}");
        std::fs::remove_file(d.join("a/grande.png")).unwrap();
        // Rosto ruim não se vê no PNG: o veredito guardado reprova, e refazer limpa.
        anotar(&d.join("a"), "criar", &json!({"nome": "h", "aprovado": false, "conserto": ["olho some"]}));
        anotar(&d.join("a"), "item", &json!({"aprovado": true}));
        let v = lint(&d);
        assert!(v["conserto"][0].as_str().unwrap().ends_with("(criar h): olho some"), "{v}");
        // A mesma pessoa, refeita pela receita retocada.
        anotar(&d.join("a"), "volume", &json!({"nome": "h", "aprovado": true}));
        assert_eq!(lint(&d)["aprovado"], json!(true));
        // Cada tela responde por si: refazer uma não limpa a outra, e a que foi apagada não conta.
        let t = d.join("t");
        let tela = |n: &str, c: &[&str]| { let j = t.join(format!("{n}.tela.json")); export::gravar(&j, b"{}").unwrap(); json!({"nome": n, "png": "x", "json": caminho(&j), "aprovado": c.is_empty(), "conserto": c}) };
        let ui = |l: Vec<Value>| { let c: Vec<Value> = l.iter().flat_map(|t| t["conserto"].as_array().unwrap().clone()).collect(); json!({"aprovado": c.is_empty(), "conserto": c, "telas": l}) };
        anotar(&t, "ui", &ui(vec![tela("hud", &["sem missão"]), tela("menu", &["sem título"])]));
        let faltam = || lint(&t)["conserto"].as_array().unwrap().iter().map(|c| c.as_str().unwrap().rsplit("(").next().unwrap().to_string()).collect::<Vec<_>>();
        assert_eq!(faltam(), ["ui hud): sem missão", "ui menu): sem título"]);
        anotar(&t, "ui", &ui(vec![tela("menu", &[])]));
        assert_eq!(faltam(), ["ui hud): sem missão"]);
        std::fs::remove_file(t.join("hud.tela.json")).unwrap();
        assert!(faltam().is_empty());
        std::fs::remove_dir_all(d).unwrap();
    }
}
