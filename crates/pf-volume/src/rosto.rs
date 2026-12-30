//! Desenha a cabeça de um modelo 3D em pixel art, em qualquer ângulo, com o mesmo rosto em todos.
//!
//! Um olho de 4 pixels não sobrevive à projeção comum: a média por área o apaga. Aqui o modelo diz onde
//! cada coisa está e o desenho é feito como o artista faz: a silhueta e as massas (pele, cabelo, orelha)
//! vêm da geometria girada; olhos, nariz e boca são pixels inteiros postos no lugar que o giro manda.

use crate::achar::{camera, Classe, Marcos, Traco};
use crate::malha::{Cor, Osso};
use crate::pintar::{Quadro, Tela, VAZIO};
use crate::racas::Nariz;
use crate::VolOpt;
use glam::{Mat3, Vec3};
use pf_core::Palette;
use rayon::prelude::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Triângulos da cabeça de um objeto, em relação à junta da cabeça e em pixels.
pub struct Pedaco {
    pub camada: usize,
    /// Primeira forma da camada; o material soma a ela.
    pub forma: usize,
    pub p: Vec<Vec3>,
    pub n: Vec<Vec3>,
    pub tri: Vec<[u32; 3]>,
    /// Pelo nome; `None` = decide pela cor.
    pub classe: Vec<Option<Classe>>,
    /// Pedaço solto da malha a que o triângulo pertence: numa cabeleira, a mecha.
    pub mecha: Vec<u32>,
    pub cor: Cor,
    pub corpo: bool,
    /// Aba de chapéu: altura do centro e radianos a mais em que ela é vista de cima.
    pub aba: Option<(f32, f32)>,
}

/// Índices de paleta do que só existe no rosto.
#[derive(Clone, Debug, Default)]
pub struct Tintas {
    pub pele: Vec<u8>,
    pub cilio: u8,
    /// Do escuro (em cima) ao claro (embaixo). Vazio = olho de uma cor só.
    pub iris: Vec<u8>,
    pub branco: u8,
    pub brilho: u8,
    pub sobrancelha: u8,
    pub boca: u8,
    /// Bochecha corada; 0 = sem.
    pub rubor: u8,
    /// Olho que brilha, nariz de bicho e argola; 0 = não tem.
    pub aceso: u8,
    pub nariz: u8,
    pub argola: u8,
}

/// Aparência de cada forma (material de uma camada).
#[derive(Clone, Debug, Default)]
pub struct Material {
    pub rampa: Vec<u8>,
    pub tom: f32,
    pub pele: bool,
    pub metal: f32,
}

/// Humor e jeito do rosto. O padrão é o dos modelos prontos: o que o arquivo mostra, sem acréscimo.
#[derive(Clone, Debug, Default)]
pub struct Estilo {
    /// neutra | sorriso | seria | aberta | presas | caninos | dentes | grade | nenhuma; vazio = neutra.
    pub boca: String,
    /// Sobrancelha: "grossa" e "brava" têm duas linhas em rosto grande.
    pub cenho: String,
    pub rubor: bool,
    /// Medidas escolhidas, e não medidas num modelo: valem ao pé da letra.
    pub livre: bool,
    /// Órbitas vazias e buraco no lugar do nariz.
    pub caveira: bool,
    pub focinho: Option<FocinhoPx>,
    /// Largura em px de cada volta de faixa da múmia; 0 = sem.
    pub faixas: f32,
}

/// O focinho no espaço da cabeça, em px: onde vão o nariz e o risco da boca.
#[derive(Clone, Debug)]
pub struct FocinhoPx {
    pub nariz: Nariz,
    /// Alto da ponta, e a meia largura e a meia altura dela.
    pub ponta: Vec3,
    pub meia: f32,
    pub alto: f32,
    /// Do meio da ponta à bochecha esquerda.
    pub boca: Vec<Vec3>,
    pub presa: i8,
    pub argola: bool,
}

/// Uma vista pronta da cabeça.
pub struct Desenho {
    pub w: i32,
    pub h: i32,
    /// Pixel onde cai a junta da cabeça.
    pub ox: f32,
    pub oy: f32,
    pub px: Vec<u8>,
    /// Cor da borda quando há corpo encostado nela: linha interna, mais clara que o contorno.
    pub dentro: Vec<u8>,
    /// Profundidade em relação à junta.
    pub z: Vec<f32>,
    pub camada: Vec<u8>,
    /// Olhos desenhados: x0, y0, x1, y1.
    pub olhos: Vec<[i32; 4]>,
    /// Olhos que o ângulo mostraria, mas o cabelo, o chapéu ou o próprio rosto tapa.
    pub cobertos: usize,
}

/// Um problema do rosto pronto e o que fazer para resolver.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Defeito {
    pub direcao: String,
    pub defeito: String,
    pub conserto: String,
}

pub struct Rosto {
    pub marcos: Marcos,
    pub tintas: Tintas,
    pecas: Vec<Pedaco>,
    materiais: Vec<Material>,
    pub estilo: Estilo,
    /// Luz de preenchimento nos chapéus e elmos, como em `VolOpt::preenche`.
    pub preenche: f32,
    cache: Mutex<HashMap<Chave, Arc<Desenho>>>,
    cortes: Mutex<HashMap<(i32, i32, i32), Arc<Cortes>>>,
}

type Chave = (i32, i32, i32, i32, bool, u32);

/// Limites de tom tirados das 8 direções juntas: a mesma mecha não muda de brilho por girar.
struct Cortes {
    cabelo: [f32; 3],
    pele: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Massa {
    Nada,
    Rosto,
    Orelha,
    /// Embaixo da mandíbula e a nuca: pele na sombra, que faz a linha do queixo aparecer.
    Colo,
    Cabelo,
    Outro,
}

/// Uma amostra dentro do pixel.
#[derive(Clone, Copy)]
struct Sub {
    m: Massa,
    forma: u16,
    tom: i8,
    z: f32,
    n: Vec3,
    rep: Vec3,
    mecha: u32,
    camada: u8,
}

#[derive(Clone, Copy)]
struct Cel {
    m: Massa,
    forma: u16,
    tom: f32,
    z: f32,
    n: Vec3,
    /// Posição média no modelo em repouso.
    rep: Vec3,
    mecha: u32,
    camada: u8,
}
const VAZIA: Cel = Cel { m: Massa::Nada, forma: 0, tom: 0.0, z: f32::MIN, n: Vec3::Z, rep: Vec3::ZERO, mecha: 0, camada: 0 };

/// Vista rasterizada, antes da pintura.
struct Chapa {
    w: i32,
    h: i32,
    ox: f32,
    oy: f32,
    c: Vec<Cel>,
}
impl Chapa {
    fn em(&self, x: i32, y: i32) -> &Cel {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { &VAZIA } else { &self.c[(y * self.w + x) as usize] }
    }
}

const V4: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
const V8: [(i32, i32); 8] = [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)];

/// Ilhas de uma malha: triângulos que se tocam por vértice na mesma posição.
pub fn mechas(p: &[Vec3], tri: &[[u32; 3]]) -> Vec<u32> {
    let mut dono: HashMap<[i32; 3], u32> = HashMap::new();
    let mut pai: Vec<u32> = (0..tri.len() as u32).collect();
    fn raiz(pai: &mut [u32], mut i: u32) -> u32 {
        while pai[i as usize] != i {
            pai[i as usize] = pai[pai[i as usize] as usize];
            i = pai[i as usize];
        }
        i
    }
    for (t, v) in tri.iter().enumerate() {
        for &i in v {
            let q = (p[i as usize] * 512.0).round();
            match dono.entry([q.x as i32, q.y as i32, q.z as i32]) {
                std::collections::hash_map::Entry::Occupied(o) => {
                    let (a, b) = (raiz(&mut pai, *o.get()), raiz(&mut pai, t as u32));
                    pai[a.max(b) as usize] = a.min(b);
                }
                std::collections::hash_map::Entry::Vacant(v) => {
                    v.insert(t as u32);
                }
            }
        }
    }
    (0..tri.len() as u32).map(|i| raiz(&mut pai, i)).collect()
}

/// Abaixo do queixo já é pescoço, que fica com o corpo.
pub fn pescoco(m: &Marcos, p: Vec3) -> bool {
    p.y < m.queixo[1] - 0.05 * m.meia
}

/// Abaixo da linha da mandíbula, que sobe do queixo até a orelha.
fn sob_mandibula(m: &Marcos, p: Vec3) -> bool {
    let (q, o) = (Vec3::from(m.queixo), Vec3::from(m.olhos[0].fora));
    let (zo, yo) = (o.z - 0.95 * m.meia, m.olhos[0].dentro[1] - 0.5 * m.meia);
    let t = ((q.z - p.z) / (q.z - zo).max(0.1)).clamp(0.0, 1.0);
    p.y < q.y + (yo - q.y).max(0.0) * t - 0.06 * m.meia
}

impl Rosto {
    pub fn novo(marcos: Marcos, tintas: Tintas, pecas: Vec<Pedaco>, materiais: Vec<Material>) -> Rosto {
        Rosto { marcos, tintas, pecas, materiais, estilo: Estilo::default(), preenche: 0.28, cache: Default::default(), cortes: Default::default() }
    }

    pub fn pecas(&self) -> &[Pedaco] {
        &self.pecas
    }

    /// Distância da junta ao ponto mais afastado da cabeça.
    pub fn raio(&self) -> f32 {
        self.pecas.iter().flat_map(|q| q.p.iter()).map(|p| p.length()).fold(1.0, f32::max)
    }

    /// Quanto a cabeça precisa crescer para a abertura do olho ter uns 4 pixels e meio: cílio, íris e branco
    /// só cabem a partir daí. Olho de uma cor só já se lê com 2 pixels.
    pub fn escala_boa(&self) -> f32 {
        let quer = if self.tintas.iris.is_empty() { 1.6 } else { 4.4 };
        let k = quer / self.marcos.olhos[0].larg().max(0.1);
        (k.clamp(1.0, 1.5) * 20.0).round() / 20.0
    }

    /// Tamanho do olho de frente, em pixels, já com a linha do cílio. Olho de sprite é quase quadrado:
    /// em 5 pixels de largura, uma fenda de 3 parece sono.
    pub fn olho_px(&self) -> [i32; 2] {
        let t = &self.marcos.olhos[0];
        let w = (t.larg().round() as i32).max(if self.marcos.meia >= 4.5 { 2 } else { 1 });
        let h = (t.alto - t.baixo).round() as i32;
        [w, if self.tintas.iris.is_empty() || w < 3 { h.max(2) } else { (h + 1).max(w) }]
    }

    /// Sem espaço para cílio, íris e branco, o olho é um ponto escuro, como em todo sprite pequeno.
    fn olho_liso(&self) -> bool {
        self.tintas.iris.is_empty() || self.olho_px()[0] < 3
    }

    /// Confere o desenho pronto nas 8 direções. Vazio = rosto aprovado. `cresce`: em palavras, como
    /// deixar o rosto tantas vezes maior.
    pub fn conferir(&self, inclina: f32, luz: Vec3, usa: u32, pal: &Palette, cresce: &dyn Fn(f32) -> String) -> Vec<Defeito> {
        let mut o: Vec<Defeito> = vec![];
        let mut diz = |direcao: &str, defeito: String, conserto: String| o.push(Defeito { direcao: direcao.into(), defeito, conserto });
        let m = &self.marcos;
        if m.meia < 4.0 {
            diz("todas", format!("rosto com {:.0} px de largura: não cabem olhos e boca", m.meia * 2.0), cresce(4.2 / m.meia));
        }
        let mut linhas: Option<(i32, i32, i32)> = None;
        for (nome, giro) in crate::DIRECOES {
            let d = self.vista(giro, inclina, luz, usa, false, pal);
            let l = &d.olhos;
            let quer = match nome { "s" | "se" | "so" => 2, "e" | "o" => 1, _ => 0 };
            let cobre = d.cobertos;
            if l.len() + cobre < quer || l.len() > quer {
                diz(nome, format!("{} olho(s) à vista, o esperado é {quer}", l.len()), "confira a frente do modelo (opção gira) e se os olhos são uma malha ou cor própria".into());
                continue;
            }
            let topo = |y: i32| y - (d.oy - 0.5).floor() as i32;
            if l.windows(2).any(|w| w[0][1] != w[1][1] || w[0][3] != w[1][3]) {
                diz(nome, "um olho mais alto que o outro".into(), "o modelo está torto ou não olha para a frente: corrija com gira".into());
            }
            if let (true, [a, b]) = (nome == "s", l.as_slice()) {
                let soma = (2.0 * (m.eixo + d.ox)).round() as i32 - 1;
                if a[0] + b[2] != soma || a[2] + b[0] != soma {
                    diz(nome, "olhos sem simetria na vista de frente".into(), "o modelo não olha para a frente: corrija com gira".into());
                }
            }
            if let (true, [a, b]) = (nome != "s", l.as_slice()) {
                let (p, q) = (a[2] - a[0] + 1, b[2] - b[0] + 1);
                if p.min(q) * 2 < p.max(q) {
                    diz(nome, format!("olho distante com {} px e o próximo com {}", p.min(q), p.max(q)), cresce(1.25));
                }
            }
            // Cada olho no lugar em que o modelo o mostra.
            let r = camera(giro, inclina);
            // O olho distante recua um pouco para não encostar no contorno.
            let folga = 0.16 * m.meia + 1.2;
            let q = m.olhos.each_ref().map(|t| r * t.meio());
            // Os dois na mesma linha: a do meio, mesmo com a câmera alta.
            let linha = d.oy - (q[0].y + q[1].y) * 0.5;
            for e in l {
                let meio = ((e[0] + e[2] + 1) as f32 * 0.5, (e[1] + e[3] + 1) as f32 * 0.5);
                let perto = q.iter().map(|q| (d.ox + q.x - meio.0).abs()).fold(f32::MAX, f32::min).max((linha - meio.1).abs());
                if perto > folga {
                    diz(nome, format!("olho a {perto:.0} px de onde o modelo o mostra"), cresce(1.25));
                }
            }
            // Mesma linha dos olhos e mesma altura de cabeça em todas as direções.
            let (y0, y1) = (0..d.h).filter(|y| (0..d.w).any(|x| d.px[(y * d.w + x) as usize] > 0)).fold((i32::MAX, i32::MIN), |a, y| (a.0.min(y), a.1.max(y)));
            if let (Some(e), None) = (l.first(), linhas) {
                linhas = Some((topo(e[1]), y1 - y0, 0));
            } else if let Some((y, h, _)) = linhas {
                if inclina == 0.0 && l.first().is_some_and(|e| topo(e[1]) != y) {
                    diz(nome, "olhos em linha diferente da vista de frente".into(), "o modelo está inclinado: corrija com gira".into());
                }
                // Mecha espetada e chapéu mudam o alto da cabeça de um lado para outro: folga maior.
                let folga = if self.estilo.livre { (h / 8).max(3) } else { (h / 25).max(1) };
                if inclina == 0.0 && (y1 - y0 - h).abs() > folga {
                    diz(nome, format!("cabeça com {} px de altura, contra {} de frente", y1 - y0 + 1, h + 1), "relate: a vista girada mudou de tamanho".into());
                }
            }
        }
        o
    }

    /// Vista pronta. `giro` e `inclina` em graus, `usa`: camadas que entram (bits).
    pub fn vista(&self, giro: f32, inclina: f32, luz: Vec3, usa: u32, fechado: bool, pal: &Palette) -> Arc<Desenho> {
        let q = |v: f32| (v * 100.0).round() as i32;
        let k = (q(giro), q(inclina), q(luz.x), q(luz.y), fechado, usa);
        if let Some(d) = self.cache.lock().ok().and_then(|c| c.get(&k).cloned()) {
            return d;
        }
        let cortes = self.cortes(inclina, luz);
        let d = Arc::new(self.pintar(giro, inclina, luz, usa, fechado, &cortes, pal));
        if let Ok(mut c) = self.cache.lock() {
            c.insert(k, d.clone());
        }
        d
    }

    fn cortes(&self, inclina: f32, luz: Vec3) -> Arc<Cortes> {
        let k = ((inclina * 100.0) as i32, (luz.x * 100.0) as i32, (luz.y * 100.0) as i32);
        if let Some(c) = self.cortes.lock().ok().and_then(|c| c.get(&k).cloned()) {
            return c;
        }
        let v: Vec<(Vec<f32>, Vec<f32>)> = (0..8)
            .into_par_iter()
            .map(|i| {
                let r = camera(i as f32 * 45.0, inclina);
                let ch = self.chapa(r, u32::MAX);
                let t = self.tons(&ch, r, luz);
                let pega = |m: Massa| ch.c.iter().zip(&t).filter(|x| x.0.m == m).map(|x| *x.1).collect::<Vec<f32>>();
                (pega(Massa::Cabelo), if i == 0 || i == 1 || i == 7 { pega(Massa::Rosto) } else { vec![] })
            })
            .collect();
        let junta = |f: &dyn Fn(&(Vec<f32>, Vec<f32>)) -> &Vec<f32>| { let mut o: Vec<f32> = v.iter().flat_map(|x| f(x).iter().copied()).collect(); o.sort_by(f32::total_cmp); o };
        let (c, p) = (junta(&|x| &x.0), junta(&|x| &x.1));
        let q = |v: &[f32], a: f32| v.get(((v.len().max(1) - 1) as f32 * a) as usize).copied().unwrap_or(0.0);
        let o = Arc::new(Cortes { cabelo: [q(&c, 0.16), q(&c, 0.46), q(&c, 0.88)], pele: q(&p, 0.13) });
        if let Ok(mut m) = self.cortes.lock() {
            m.insert(k, o.clone());
        }
        o
    }

    /// Gira a cabeça e resolve, em cada pixel, o que manda ali.
    fn chapa(&self, r: Mat3, usa: u32) -> Chapa {
        let m = &self.marcos;
        let ss = if m.meia > 22.0 { 4usize } else { 8 };
        let s = ss as f32;
        let entra = |c: usize| usa >> c.min(31) & 1 == 1;
        // A aba do chapéu é vista um pouco de cima, mesmo com o rosto de frente.
        let sobe = r.y_axis.z.clamp(-1.0, 1.0).asin();
        let vira = |q: &Pedaco| q.aba.map(|(y, a)| (r * Vec3::Y * y, Mat3::from_rotation_x((a - sobe).max(0.0))));
        let giradas: Vec<Vec<Vec3>> = self
            .pecas
            .iter()
            .map(|q| match (entra(q.camada), vira(q)) {
                (false, _) => vec![],
                (_, None) => q.p.iter().map(|&p| r * p).collect(),
                (_, Some((c, v))) => q.p.iter().map(|&p| c + v * (r * p - c)).collect(),
            })
            .collect();
        let (mut lo, mut hi) = (Vec3::splat(-1.0), Vec3::splat(1.0));
        for (q, g) in self.pecas.iter().zip(&giradas).filter(|x| !x.1.is_empty()) {
            for &i in q.tri.iter().flatten() {
                lo = lo.min(g[i as usize]);
                hi = hi.max(g[i as usize]);
            }
        }
        // Fase da grade: o eixo do rosto cai na divisa entre dois pixels (largura par) ou no meio de
        // um (ímpar), para a frente sair simétrica; e o alto do olho cai numa divisa de linha.
        let larg = (2.0 * m.meia).round() as i32;
        let fase = if larg % 2 == 0 { 0.0 } else { 0.5 };
        let centro = r * Vec3::new(m.eixo, m.olhos[0].alto, m.olhos[0].dentro[2]);
        let reto = r.y_axis.z.abs() < 0.02;
        let ox = ((-lo.x).ceil() + 3.0) + fase - m.eixo;
        let oy = { let b = hi.y.ceil() + 3.0; let y = if reto { m.olhos[0].alto } else { centro.y }; b + (y - y.floor()) };
        let (w, h) = ((ox + hi.x).ceil() as i32 + 4, (oy - lo.y).ceil() as i32 + 4);
        let (lw, lh) = (w as usize * ss, h as usize * ss);
        let nada = Sub { m: Massa::Nada, forma: 0, tom: 0, z: f32::MIN, n: Vec3::Z, rep: Vec3::ZERO, mecha: 0, camada: 0 };
        let mut sub = vec![nada; lw * lh];
        let z_orelha = m.olhos[0].fora[2] - 0.62 * m.meia;
        for (k, (q, g)) in self.pecas.iter().zip(&giradas).enumerate().filter(|x| !x.1 .1.is_empty()) {
            let gira = vira(q).map_or(r, |(_, v)| v * r);
            // A aba inclinou e o cabelo não: o que está embaixo dela continua coberto.
            let cobre = if vira(q).is_some_and(|(_, v)| v != Mat3::IDENTITY) { 0.8 * m.meia } else { 0.0 };
            let nn: Vec<Vec3> = q.n.iter().map(|&n| gira * n).collect();
            for (t, v) in q.tri.iter().enumerate() {
                let v = v.map(|i| i as usize);
                let c = v.map(|i| Vec3::new((g[i].x + ox) * s, (oy - g[i].y) * s, g[i].z));
                let area = (c[1].x - c[0].x) * (c[2].y - c[0].y) - (c[2].x - c[0].x) * (c[1].y - c[0].y);
                if area.abs() < 1e-7 {
                    continue;
                }
                let x0 = (c[0].x.min(c[1].x).min(c[2].x).floor() as i32).max(0);
                let x1 = (c[0].x.max(c[1].x).max(c[2].x).ceil() as i32).min(lw as i32 - 1);
                let y0 = (c[0].y.min(c[1].y).min(c[2].y).floor() as i32).max(0);
                let y1 = (c[0].y.max(c[1].y).max(c[2].y).ceil() as i32).min(lh as i32 - 1);
                let inv = 1.0 / area;
                let face = (g[v[1]] - g[v[0]]).cross(g[v[2]] - g[v[0]]);
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        let w1 = ((px - c[0].x) * (c[2].y - c[0].y) - (c[2].x - c[0].x) * (py - c[0].y)) * inv;
                        let w2 = ((c[1].x - c[0].x) * (py - c[0].y) - (px - c[0].x) * (c[1].y - c[0].y)) * inv;
                        let w0 = 1.0 - w1 - w2;
                        if w0 < -1e-4 || w1 < -1e-4 || w2 < -1e-4 {
                            continue;
                        }
                        let z = w0 * c[0].z + w1 * c[1].z + w2 * c[2].z;
                        let i = y as usize * lw + x as usize;
                        if z + if sub[i].m == Massa::Cabelo { cobre } else { 0.0 } <= sub[i].z {
                            continue;
                        }
                        let (id, tom) = match &q.cor {
                            Cor::Mapa { m, uv } => m.em(uv[v[0]] * w0 + uv[v[1]] * w1 + uv[v[2]] * w2),
                            Cor::Tri(l) => l[t],
                        };
                        let traco = matches!(q.classe[t], Some(Classe::Olho | Classe::Cilio | Classe::Sobrancelha | Classe::Boca));
                        if id == u8::MAX || (traco && q.classe[t] != Some(Classe::Olho)) {
                            continue; // cílio, sobrancelha e lábio são desenhados depois, em pixel inteiro
                        }
                        let rep = q.p[v[0]] * w0 + q.p[v[1]] * w1 + q.p[v[2]] * w2;
                        let forma = q.forma + id as usize;
                        let pele = match q.classe[t] {
                            Some(Classe::Pele | Classe::Olho | Classe::Face | Classe::Orelha) => true,
                            Some(_) => false,
                            None => q.corpo && (self.materiais[forma].pele || self.no_traco(rep)),
                        };
                        let orelha = q.classe[t] == Some(Classe::Orelha);
                        if pele && !orelha && pescoco(m, rep) {
                            continue;
                        }
                        let massa = if pele {
                            if orelha {
                                Massa::Orelha
                            } else if sob_mandibula(m, rep) {
                                Massa::Colo
                            } else if q.classe[t] == Some(Classe::Face) {
                                Massa::Rosto
                            } else if (rep.x - m.eixo).abs() > m.meia * 0.80 && rep.z < z_orelha { Massa::Orelha } else { Massa::Rosto }
                        } else if q.classe[t] == Some(Classe::Cabelo) || (q.corpo && q.classe[t].is_none()) {
                            Massa::Cabelo
                        } else {
                            Massa::Outro
                        };
                        let mut n = (nn[v[0]] * w0 + nn[v[1]] * w1 + nn[v[2]] * w2).normalize_or(Vec3::Z);
                        if (if face.dot(n) < 0.0 { -face.z } else { face.z }) < 0.0 {
                            n = -n; // avesso
                        }
                        n.z = n.z.max(0.0);
                        sub[i] = Sub { m: massa, forma: forma as u16, tom, z, n: n.normalize_or(Vec3::Z), rep, mecha: q.mecha[t].wrapping_mul(31).wrapping_add(k as u32), camada: q.camada as u8 };
                    }
                }
            }
        }
        let cheio = (ss * ss) as u32;
        let c: Vec<Cel> = (0..(w * h) as usize)
            .into_par_iter()
            .with_min_len(512)
            .map(|i| {
                let (x, y) = (i % w as usize, i / w as usize);
                let meus = |f: &mut dyn FnMut(&Sub)| (0..ss * ss).for_each(|k| f(&sub[(y * ss + k / ss) * lw + x * ss + k % ss]));
                let mut v = [0u32; 6];
                meus(&mut |s| v[s.m as usize] += 1);
                let tem = cheio - v[Massa::Nada as usize];
                // Ponta de cabelo é fina: aparece com um pouco menos de meio pixel.
                let basta = if v[Massa::Cabelo as usize] * 2 > tem { cheio * 42 / 100 } else { cheio / 2 };
                if tem < basta.max(1) {
                    return VAZIA;
                }
                let ordem = [Massa::Rosto, Massa::Orelha, Massa::Colo, Massa::Cabelo, Massa::Outro];
                let massa = ordem.into_iter().max_by_key(|&o| v[o as usize] * if o == Massa::Outro { 12 } else { 10 }).unwrap_or(Massa::Rosto);
                // Mecha e material: os mais comuns entre as amostras da massa vencedora.
                let mut ids: Vec<(u32, u16, u8, u32)> = vec![];
                let (mut n, mut z, mut rep, mut tom, mut q) = (Vec3::ZERO, 0.0, Vec3::ZERO, 0.0, 0.0);
                meus(&mut |s| {
                    if s.m != massa {
                        return;
                    }
                    match ids.iter_mut().find(|k| (k.0, k.1, k.2) == (s.mecha, s.forma, s.camada)) {
                        Some(k) => k.3 += 1,
                        None => ids.push((s.mecha, s.forma, s.camada, 1)),
                    }
                    n += s.n;
                    z += s.z;
                    rep += s.rep;
                    tom += s.tom as f32 * 0.01;
                    q += 1.0;
                });
                let Some(&(mecha, forma, camada, _)) = ids.iter().max_by_key(|k| k.3) else { return VAZIA };
                Cel { m: massa, forma, tom: tom / q, z: z / q, n: n.normalize_or(Vec3::Z), rep: rep / q, mecha, camada }
            })
            .collect();
        let mut ch = Chapa { w, h, ox, oy, c };
        self.arrumar(&mut ch);
        ch
    }

    /// O ponto cai em cima de um olho, sobrancelha ou boca do modelo (que serão redesenhados)?
    fn no_traco(&self, p: Vec3) -> bool {
        let m = &self.marcos;
        let f = m.meia * 0.05;
        let dentro = |t: &Traco| {
            let (a, b) = (t.dentro[0].min(t.fora[0]), t.dentro[0].max(t.fora[0]));
            p.x > a - f && p.x < b + f && p.y > t.baixo - f && p.y < t.alto + f && p.z > t.dentro[2].min(t.fora[2]) - m.meia * 0.35
        };
        m.olhos.iter().chain(m.sobrancelhas.iter().flatten()).chain(&m.boca).any(dentro)
    }

    /// Pixel do focinho ou de dentro da orelha, que têm a sua própria rampa.
    fn no_focinho(&self, c: &Cel) -> bool {
        self.estilo.livre && c.forma as usize == crate::cabeca3d::FOCINHO && matches!(c.m, Massa::Rosto | Massa::Orelha | Massa::Colo)
    }

    /// Junta migalhas: couro cabeludo que aparece entre mechas, fiapo de cabelo solto no rosto.
    fn arrumar(&self, ch: &mut Chapa) {
        let mut visto = vec![false; ch.c.len()];
        for s in 0..ch.c.len() {
            if visto[s] || ch.c[s].m == Massa::Nada {
                continue;
            }
            let m = ch.c[s].m;
            visto[s] = true;
            let (mut pilha, mut pts) = (vec![s], vec![]);
            while let Some(i) = pilha.pop() {
                pts.push(i);
                let (x, y) = (i as i32 % ch.w, i as i32 / ch.w);
                for (a, b) in V4 {
                    let (x, y) = (x + a, y + b);
                    if x >= 0 && y >= 0 && x < ch.w && y < ch.h {
                        let j = (y * ch.w + x) as usize;
                        if !visto[j] && ch.c[j].m == m {
                            visto[j] = true;
                            pilha.push(j);
                        }
                    }
                }
            }
            let limite = match m { Massa::Rosto => 4, Massa::Cabelo => 2, _ => 1 };
            if pts.len() > limite {
                continue;
            }
            for &i in &pts {
                let (x, y) = (i as i32 % ch.w, i as i32 / ch.w);
                let viz = V4.iter().map(|&(a, b)| *ch.em(x + a, y + b)).filter(|c| c.m != m).collect::<Vec<_>>();
                let novo = viz.iter().max_by_key(|c| viz.iter().filter(|o| o.m == c.m).count()).copied().unwrap_or(VAZIA);
                ch.c[i] = if novo.m == Massa::Nada { VAZIA } else { Cel { z: ch.c[i].z, rep: ch.c[i].rep, ..novo } };
            }
        }
    }

    /// Claridade de cada pixel antes de virar degrau de cor.
    fn tons(&self, ch: &Chapa, r: Mat3, luz: Vec3) -> Vec<f32> {
        let m = &self.marcos;
        let w = m.meia;
        let centro = Vec3::new(m.eixo, m.olhos[0].dentro[1] + 0.40 * w, m.olhos[0].dentro[2] - 0.95 * w);
        // No rosto a luz vem mais de frente: meia cara na sombra não se lê como rosto em 20 pixels.
        let suave = Vec3::new(luz.x * 0.35, luz.y * 0.8, luz.z + 0.25).normalize_or(Vec3::Z);
        (0..ch.c.len())
            .map(|i| {
                let c = &ch.c[i];
                if c.m == Massa::Nada {
                    return 0.0;
                }
                // Volume grande: uma bola em cima, um cilindro para o que pende.
                let mut e = (c.rep - centro) / Vec3::new(1.15 * w, 1.25 * w, 1.25 * w);
                if e.y < 0.0 {
                    e.y *= if c.m == Massa::Cabelo { 0.2 } else { 0.8 };
                }
                let e = r * e.normalize_or(Vec3::Z);
                match c.m {
                    // O focinho tem o próprio volume: o lado que foge da luz escurece.
                    Massa::Rosto if self.no_focinho(c) => (e * 0.45 + c.n * 0.55).normalize_or(Vec3::Z).dot(suave),
                    Massa::Rosto | Massa::Orelha | Massa::Colo => e.dot(suave),
                    Massa::Cabelo => {
                        let (x, y) = (i as i32 % ch.w, i as i32 / ch.w);
                        // Sulco: mais fundo que os vizinhos de cabelo.
                        let (mut s, mut n) = (0.0, 0.0);
                        for b in -2..=2i32 {
                            for a in -2..=2i32 {
                                let q = ch.em(x + a, y + b);
                                if q.m == Massa::Cabelo && a * a + b * b <= 5 {
                                    s += q.z;
                                    n += 1.0;
                                }
                            }
                        }
                        let sulco = ((s / n - c.z) / (0.14 * w)).clamp(-1.0, 1.0);
                        (e * 0.55 + c.n * 0.45).normalize_or(Vec3::Z).dot(luz) - 0.32 * sulco + c.tom * 0.5
                    }
                    _ => {
                        // A mesma conta das peças do corpo (veja `pintar`), para o elmo casar com a couraça.
                        let (d, metal) = (c.n.dot(luz).max(0.0), self.materiais[c.forma as usize].metal);
                        let t = 0.10 + 0.17 * (0.5 + 0.5 * c.n.y) + (0.10 + self.preenche) * c.n.z + 0.62 * d + c.tom;
                        let brilho = c.n.dot((luz + Vec3::Z).normalize_or(Vec3::Z)).max(0.0).powf(18.0);
                        t + metal * (-0.10 + 0.10 * (c.n.y * 7.0 + c.n.x * 3.0).sin() + 0.55 * brilho + 0.12 * (d - 0.4))
                    }
                }
            })
            .collect()
    }

    #[allow(clippy::too_many_arguments)]
    fn pintar(&self, giro: f32, inclina: f32, luz: Vec3, usa: u32, fechado: bool, cortes: &Cortes, pal: &Palette) -> Desenho {
        let m = &self.marcos;
        let r = camera(giro, inclina);
        let ch = self.chapa(r, usa);
        let t = self.tons(&ch, r, luz);
        let (w, h) = (ch.w, ch.h);
        let n = (w * h) as usize;
        let mut d = Desenho { w, h, ox: ch.ox, oy: ch.oy, px: vec![0; n], dentro: vec![0; n], z: ch.c.iter().map(|c| c.z).collect(), camada: ch.c.iter().map(|c| c.camada).collect(), olhos: vec![], cobertos: 0 };
        let pele = &self.tintas.pele;
        let base = pele.len().saturating_sub(2);
        // 1. Degrau de cada pixel, dentro da rampa do que ele é.
        let mut nivel: Vec<i32> = vec![-1; n];
        for i in 0..n {
            let c = &ch.c[i];
            let (x, y) = (i as i32 % w, i as i32 / w);
            nivel[i] = match c.m {
                Massa::Nada => -1,
                Massa::Colo => (base as i32 - 2).max(1),
                Massa::Rosto | Massa::Orelha => {
                    let mut k = base as i32;
                    if t[i] < cortes.pele && c.m == Massa::Rosto {
                        k -= 1;
                    }
                    // Sombra do cabelo ou do chapéu na testa: uma linha.
                    let tapa = ch.em(x, y - 1);
                    if c.m == Massa::Rosto && matches!(tapa.m, Massa::Cabelo | Massa::Outro) && tapa.z > c.z {
                        k -= 1;
                    }
                    if c.m == Massa::Orelha && (c.n.dot(luz) < 0.25 || c.tom < -0.08) {
                        k -= 1;
                    }
                    // Beirada das faixas: riscos tortos que dão a volta na cabeça, fora da linha dos olhos.
                    if self.estilo.faixas > 0.0 {
                        let v = (c.rep.y - m.olhos[0].alto + 0.30 * (c.rep.x + c.rep.z * 0.5)) / self.estilo.faixas.max(3.0);
                        if v.rem_euclid(1.0) * self.estilo.faixas.max(3.0) < 1.0 {
                            k -= 1;
                        }
                    }
                    // Um rosto atrás do focinho fica na sombra dele: é o que o faz sair para a frente.
                    if c.m == Massa::Rosto && !self.no_focinho(c) && V4.iter().any(|&(a, b)| { let o = ch.em(x + a, y + b); o.m == Massa::Rosto && self.no_focinho(o) && o.z > c.z + 0.30 * m.meia }) {
                        k -= 1;
                    }
                    // A orelha faz sombra no rosto atrás dela: é o que a separa da bochecha no perfil.
                    if c.m == Massa::Rosto && [(-1, 0), (0, -1)].iter().any(|&(a, b)| { let o = ch.em(x + a, y + b); o.m == Massa::Orelha && o.z > c.z + 0.02 * m.meia }) {
                        k -= 1;
                    }
                    k.max(1)
                }
                Massa::Cabelo => {
                    let q = self.materiais[c.forma as usize].rampa.len() as i32;
                    let k = cortes.cabelo.iter().filter(|&&l| t[i] >= l).count() as i32;
                    (q - 4 + k).clamp(1.min(q - 1), q - 1)
                }
                Massa::Outro => {
                    let mt = &self.materiais[c.forma as usize];
                    let q = mt.rampa.len() as f32;
                    ((t[i] + mt.tom) * q).floor().clamp(0.0, q - 1.0) as i32
                }
            };
        }
        // 2. Cabelo: ilha de tom com 1 ou 2 pixels vira o tom de volta, para as mechas serem massas.
        for _ in 0..3 {
            ilhas(&mut nivel, w, h, 2, &|i| ch.c[i].m == Massa::Cabelo);
        }
        // 3. Linhas: onde uma massa passa na frente de outra e onde a cabeça acaba.
        let corta: Vec<bool> = {
            let v: Vec<bool> = (0..n)
                .map(|i| {
                    let (c, x, y) = (&ch.c[i], i as i32 % w, i as i32 / w);
                    c.m == Massa::Cabelo && V4.iter().any(|&(a, b)| { let o = ch.em(x + a, y + b); o.m == Massa::Cabelo && o.mecha != c.mecha && o.z > c.z + 0.09 * m.meia })
                })
                .collect();
            // Linha de verdade tem pelo menos três pixels seguidos.
            let mut k: Vec<i32> = v.iter().map(|&b| b as i32).collect();
            ilhas8(&mut k, w, h, 2);
            k.into_iter().map(|v| v == 1).collect()
        };
        for i in 0..n {
            let c = &ch.c[i];
            if c.m == Massa::Nada {
                continue;
            }
            let (x, y) = (i as i32 % w, i as i32 / w);
            let borda = V4.iter().any(|&(a, b)| ch.em(x + a, y + b).m == Massa::Nada);
            let rampa: &[u8] = match c.m {
                Massa::Rosto | Massa::Orelha | Massa::Colo if self.no_focinho(c) => &self.materiais[c.forma as usize].rampa,
                Massa::Rosto | Massa::Orelha | Massa::Colo => pele,
                _ => &self.materiais[c.forma as usize].rampa,
            };
            let q = rampa.len() as i32;
            let mut k = nivel[i];
            let frente = |p: f32| V4.iter().any(|&(a, b)| { let o = ch.em(x + a, y + b); o.m != Massa::Nada && o.z > c.z + p });
            if borda {
                k = 0;
                d.dentro[i] = rampa[1.min(q as usize - 1)];
            } else {
                match c.m {
                    // Mecha atrás de mecha: um degrau abaixo; em cabelo claro, até a linha aparecer.
                    Massa::Cabelo => {
                        if corta[i] || frente(0.30 * m.meia) {
                            let claro = pal.luma(rampa[k.clamp(0, q - 1) as usize]);
                            k = (k - 1).clamp(1, (q - 3).max(1));
                            while k > 1 && claro - pal.luma(rampa[k as usize]) < 0.10 {
                                k -= 1;
                            }
                        }
                    }
                    Massa::Rosto => {
                        if V4.iter().any(|&(a, b)| ch.em(x + a, y + b).m == Massa::Cabelo && ch.em(x + a, y + b).z > c.z) {
                            k = k.min(base as i32 - 1).max(1);
                        }
                    }
                    Massa::Orelha => {
                        if frente(0.10 * m.meia) {
                            k = 1;
                        }
                    }
                    Massa::Colo => {}
                    _ => {
                        if frente(0.30 * m.meia) {
                            k = (k - 1).clamp(0, 1);
                        }
                    }
                }
            }
            d.px[i] = rampa[k.clamp(0, q - 1) as usize];
        }
        self.tracos(&mut d, &ch, r, fechado, pal);
        d
    }

    /// Olhos, sobrancelhas, nariz e boca em pixels inteiros, no lugar que o giro manda.
    fn tracos(&self, d: &mut Desenho, ch: &Chapa, r: Mat3, fechado: bool, _pal: &Palette) {
        let m = &self.marcos;
        let c = &self.tintas;
        let tela = |p: Vec3| { let q = r * p; (q.x + ch.ox, ch.oy - q.y, q.z) };
        let frente = r * Vec3::Z;
        // Para que lado da tela o rosto aponta, e quanto (0 = de frente, 1 = perfil).
        let lado = if frente.x >= 0.0 { 1 } else { -1 };
        let vira = frente.x.abs();
        if frente.z < -0.20 {
            return; // de costas
        }
        let pele = &c.pele;
        let base = pele.len().saturating_sub(2);
        let rosto = |x: i32, y: i32| matches!(ch.em(x, y).m, Massa::Rosto);
        // Até onde vai o rosto numa linha, do lado para onde ele aponta.
        let ponta = |y: i32| -> Option<i32> { let mut v = (0..ch.w).filter(|&x| rosto(x, y)); if lado > 0 { v.next_back() } else { v.next() } };

        // Olhos. Linhas iguais para os dois em qualquer giro.
        let [w0, h0] = self.olho_px();
        let (t0, t1) = (&m.olhos[0], &m.olhos[1]);
        let alto = [t0, t1].map(|t| tela(Vec3::new(t.meio().x, t.alto, t.meio().z)).1);
        let hh = if r.y_axis.y > 0.95 { h0 } else { ((h0 as f32 * r.y_axis.y.abs()).round() as i32).max(2) };
        // O cílio fica na borda de cima da abertura; o que o olho cresceu vai metade para cada lado.
        let liso = self.olho_liso();
        let sobra = if liso { 0 } else { 1 + (h0 - 1 - (t0.alto - t0.baixo).round() as i32).max(0) / 2 };
        let y0 = ((alto[0] + alto[1]) * 0.5).round() as i32 - sobra;
        let y1 = y0 + hh - 1;
        let mut feitos: Vec<(f32, [i32; 2], [i32; 2], i32, bool)> = vec![];
        for (s, t) in m.olhos.iter().enumerate() {
            let sg = if s == 0 { 1.0 } else { -1.0 };
            // O olho aponta um pouco para fora: some antes no lado que se afasta.
            let normal = r * Vec3::new(sg * 0.375, 0.0, 0.927);
            if normal.z < 0.13 {
                continue;
            }
            let (a, b) = (tela(t.a()), tela(t.b()));
            let meio = tela(Vec3::from(t.meio()));
            // Tapado pelo nariz, pela face ou pelo cabelo?
            let (cx, cy) = (meio.0.floor() as i32, (y0 + y1) / 2);
            let perto = ch.em(cx, cy);
            if perto.m == Massa::Nada || (perto.m == Massa::Rosto && perto.z > meio.2 + 0.30 * m.meia) {
                d.cobertos += 1;
                continue;
            }
            let visivel = ((b.0 - a.0).abs() / t.larg().max(0.1)).max(0.5).min(1.0);
            let larg = ((w0 as f32 * visivel).round() as i32).max(if w0 >= 3 { 2 } else { 1 }).max(1);
            let x0 = (meio.0 - larg as f32 * 0.5).round() as i32;
            feitos.push((meio.2, [x0, x0 + larg - 1], [0, 0], if (b.0 - a.0) >= 0.0 { 1 } else { -1 }, normal.x.abs() > 0.80));
            // Íris: o centro projetado, com a largura que sobra.
            let k = feitos.len() - 1;
            let (ic, ir) = m.iris[s];
            let li = if ir <= 0.0 { larg } else { ((ir * 2.0 / t.larg().max(0.1) * larg as f32).round() as i32).clamp(if self.estilo.livre { 1 } else { (larg + 1) / 2 }, larg) };
            let ix = tela(Vec3::from(ic)).0;
            let i0 = if ir <= 0.0 { x0 } else { ((ix - li as f32 * 0.5).round() as i32).clamp(x0, x0 + larg - li) };
            feitos[k].2 = [i0, i0 + li - 1];
        }
        // De frente os dois são espelhos exatos um do outro.
        if vira < 0.05 && feitos.len() == 2 {
            let soma = (2.0 * (m.eixo + ch.ox)).round() as i32 - 1;
            let f = feitos[0];
            feitos[1].1 = [soma - f.1[1], soma - f.1[0]];
            feitos[1].2 = [soma - f.2[1], soma - f.2[0]];
        }
        // O olho distante não encosta no contorno nem no outro olho.
        if feitos.len() == 2 && vira >= 0.05 {
            let longe = if (lado > 0) == (feitos[0].1[0] > feitos[1].1[0]) { 0 } else { 1 };
            let perto = 1 - longe;
            // Só o contorno de verdade empurra: rosto cortado pela viseira do elmo continua atrás dela.
            let contorno = |y: i32| ponta(y).filter(|&p| ch.em(p + lado, y).m == Massa::Nada);
            if let Some(p) = (y0..=y1).filter_map(contorno).reduce(|a, b| if lado > 0 { a.min(b) } else { a.max(b) }) {
                let sobra = if lado > 0 { feitos[longe].1[1] - (p - 1) } else { (p + 1) - feitos[longe].1[0] };
                let sobra = sobra.min((0.12 * m.meia).ceil() as i32 + 1);
                if sobra > 0 {
                    for v in feitos[longe].1.iter_mut() {
                        *v -= lado * sobra;
                    }
                    for v in feitos[longe].2.iter_mut() {
                        *v -= lado * sobra;
                    }
                }
            }
            let vao = if lado > 0 { feitos[longe].1[0] - feitos[perto].1[1] - 1 } else { feitos[perto].1[0] - feitos[longe].1[1] - 1 };
            let falta = (if w0 >= 4 { 2 } else { 1 }) - vao;
            if falta > 0 {
                for v in feitos[perto].1.iter_mut() {
                    *v -= lado * falta;
                }
                for v in feitos[perto].2.iter_mut() {
                    *v -= lado * falta;
                }
            }
        }
        // Franja fina deixa o olho aparecer; chapéu e elmo, não.
        let vale = |x: i32, y: i32| !matches!(ch.em(x, y).m, Massa::Nada | Massa::Outro);
        let mut olhos: Vec<[i32; 4]> = vec![];
        let mut cobertos = 0;
        let mut poe = |x: i32, y: i32, cor: u8, z: Option<f32>| {
            if x >= 0 && y >= 0 && x < ch.w && y < ch.h && cor > 0 && vale(x, y) {
                let i = (y * ch.w + x) as usize;
                d.px[i] = cor;
                d.dentro[i] = 0;
                if let Some(z) = z {
                    d.z[i] = d.z[i].max(z);
                }
            }
        };
        for (z, [x0, x1], [i0, i1], fora, perfil) in feitos {
            // Franja ou chapéu cobrindo quase tudo: o olho fica escondido.
            let (mut tapado, mut total) = (0, 0);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    total += 1;
                    tapado += !matches!(ch.em(x, y).m, Massa::Rosto) as i32;
                }
            }
            if tapado * 100 > total * 80 {
                cobertos += 1;
                continue;
            }
            olhos.push([x0, y0, x1, y1]);
            let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
            let e = |x: i32| if fora > 0 { x == x1 } else { x == x0 };
            if fechado {
                let y = y0 + (h * 3 + 2) / 5;
                (x0..=x1).for_each(|x| poe(x, y - (w >= 5 && (x == x0 || x == x1)) as i32, c.cilio, Some(z)));
                continue;
            }
            if liso && c.aceso > 0 {
                // Aceso: a cor inteira embaixo de uma linha de sombra. Na caveira, um ponto no fundo da órbita.
                let osso = self.estilo.caveira;
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        let canto = (x == x0 || x == x1) && (y == y0 || y == y1);
                        if !(canto && w >= 4 && h >= 4) {
                            poe(x, y, if osso || (y == y0 && h >= 3) { c.cilio } else { c.aceso }, Some(z));
                        }
                    }
                }
                if osso {
                    let g = if w >= 6 && h >= 6 { 2 } else { 1 };
                    let (px, py) = (x0 + (w - g) / 2, y0 + (h - g + 1) / 2);
                    (0..g * g).for_each(|k| poe(px + k % g, py + k / g, c.aceso, Some(z)));
                } else if w >= 3 && h >= 3 {
                    poe(x0 + (w >= 5) as i32, y0 + 1, c.brilho, Some(z));
                }
                continue;
            }
            if liso {
                // Olho de uma cor só: um bloco escuro de cantos cortados, com um brilho.
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        let canto = (x == x0 || x == x1) && (y == y0 || y == y1);
                        if !(canto && w >= 4 && h >= 4) {
                            poe(x, y, c.cilio, Some(z));
                        }
                    }
                }
                if w >= 2 && h >= 3 && c.iris.is_empty() {
                    poe(x0 + (w >= 3) as i32, y0 + (h >= 4) as i32, c.brilho, Some(z));
                }
                continue;
            }
            let li = i1 - i0 + 1;
            let ni = c.iris.len();
            for y in y0 + 1..=y1 {
                let f = if h <= 2 { 0.5 } else { (y - y0 - 1) as f32 / (h - 2).max(1) as f32 };
                let cor = c.iris[if f < 0.40 { 0 } else if f < 0.75 { ni / 2 } else { ni - 1 }];
                let fim = y == y1 && h >= 4;
                for x in x0..=x1 {
                    if x >= i0 && x <= i1 {
                        // Base da íris arredondada.
                        let apara = fim && ((li >= 4 && (x == i0 || x == i1)) || (li == 3 && if fora > 0 { x == i1 } else { x == i0 }));
                        if !apara {
                            poe(x, y, cor, Some(z));
                        }
                    } else if !fim {
                        poe(x, y, c.branco, Some(z));
                    }
                }
            }
            // Cílio de cima; em olho grande a ponta de fora desce uma linha e passa um pixel.
            let grande = w >= 5 && h >= 5;
            for x in x0..=x1 {
                poe(x, y0 + (grande && e(x)) as i32, c.cilio, Some(z));
            }
            if (grande && w >= 6) || (perfil && w >= 3) {
                let x = if fora > 0 { x1 + 1 } else { x0 - 1 };
                if rosto(x, y0 + 1) {
                    poe(x, y0 + 1, c.cilio, Some(z));
                }
            }
            // Brilho do lado da luz (alto, à esquerda da tela).
            if h >= 4 && li >= 2 {
                poe(i0 + (li >= 4) as i32, y0 + 1 + (h >= 5) as i32, c.brilho, Some(z));
            }
        }

        // Bochecha corada, embaixo da metade de fora de cada olho.
        if self.estilo.rubor && c.rubor > 0 && m.meia >= 6.0 {
            for (s, t) in m.olhos.iter().enumerate() {
                let sg = if s == 0 { 1.0 } else { -1.0 };
                if (r * Vec3::new(sg * 0.60, 0.0, 0.80)).z < 0.25 {
                    continue;
                }
                let p = tela(Vec3::new(t.fora[0] - sg * 0.15 * m.meia, t.baixo - 0.16 * m.meia, t.fora[2]));
                let l = ((0.32 * m.meia * (r * Vec3::new(sg * 0.60, 0.0, 0.80)).z.min(1.0)).round() as i32).max(1);
                let x0 = (p.0 - l as f32 * 0.5 + 0.001 * sg).round() as i32;
                for x in x0..x0 + l {
                    if rosto(x, y1 + 2) {
                        poe(x, y1 + 2, c.rubor, None);
                    }
                }
            }
        }

        // Sobrancelha: só onde há pele à mostra.
        if m.meia >= 7.0 && c.sobrancelha > 0 {
            for (s, t) in m.sobrancelhas.iter().enumerate() {
                let sg = if s == 0 { 1.0 } else { -1.0 };
                let (Some(t), true) = (t, (r * Vec3::new(sg * 0.375, 0.0, 0.927)).z > 0.2) else { continue };
                let (a, b) = (tela(t.a()), tela(t.b()));
                let reta = (tela(Vec3::new(t.meio().x, (t.alto + t.baixo) * 0.5, t.meio().z)).1.floor() as i32).min(y0 - 2);
                let (p, q) = (a.0.min(b.0).round() as i32, a.0.max(b.0).round() as i32);
                let duas = self.estilo.livre && (m.meia >= 16.0 || m.meia >= 11.0 && matches!(self.estilo.cenho.as_str(), "grossa" | "brava"));
                for x in p..q.max(p + 1) {
                    // Inclinação só quando foi escolhida; a medida num modelo é ruído de meio pixel.
                    let y = if self.estilo.livre {
                        let u = ((x as f32 + 0.5 - a.0) / (b.0 - a.0 + 1e-4)).clamp(0.0, 1.0);
                        ((a.1 + (b.1 - a.1) * u).floor() as i32).min(y0 - 1)
                    } else {
                        reta
                    };
                    for y in (y - duas as i32)..=y {
                        if rosto(x, y) {
                            poe(x, y, c.sobrancelha, None);
                        }
                    }
                }
            }
        }

        if let Some(f) = &self.estilo.focinho {
            // Nariz e boca de bicho: o risco da boca corre pela superfície, dos dois lados da ponta.
            let na_cara = |x: i32, y: i32| ch.em(x, y).m == Massa::Rosto;
            let centro = m.eixo + ch.ox;
            for (lado_b, sg) in [(0, 1.0f32), (1, -1.0)] {
                let mut antes = (i32::MIN, i32::MIN);
                let mut feitos = 0;
                for p in &f.boca {
                    let mut p = *p;
                    p.x = m.eixo + (p.x - m.eixo) * sg;
                    let q = tela(p);
                    // De frente, um lado é o espelho exato do outro.
                    let x = if vira < 0.05 && lado_b == 1 { (2.0 * centro).round() as i32 - 1 - (2.0 * centro - q.0).floor() as i32 } else { q.0.floor() as i32 };
                    let y = q.1.floor() as i32;
                    if (x, y) == antes || !na_cara(x, y) || ch.em(x, y).z > q.2 + 0.30 * m.meia {
                        continue;
                    }
                    antes = (x, y);
                    feitos += 1;
                    poe(x, y, c.boca, None);
                    // Presa: um pixel branco logo atrás da ponta; a de baixo sobe.
                    if f.presa != 0 && feitos == if m.meia >= 7.0 { 3 } else { 2 } {
                        let y2 = y + f.presa as i32;
                        if na_cara(x, y2) {
                            poe(x, y2, c.brilho, None);
                        }
                        if f.presa < 0 && m.meia >= 7.0 && na_cara(x, y2 - 1) {
                            poe(x, y2 - 1, c.brilho, None);
                        }
                    }
                }
            }
            let p = tela(f.ponta);
            let alto = ((f.alto * 0.95).min(m.meia * if f.nariz == Nariz::Disco { 0.45 } else { 0.30 }).round() as i32).clamp(1, 5);
            let y0 = p.1.floor() as i32;
            // Nariz de focinho largo não é largo: ocupa o meio.
            let botao = (f.meia * 1.50).min(m.meia * 0.46);
            // Largura do nariz neste giro, com a paridade do eixo quando ele está de frente.
            let par = (2.0 * centro).round() as i32 % 2;
            let larg = |l: f32| { let mut l = (l * (1.0 - 0.45 * vira)).round().max(1.0) as i32; if vira < 0.05 && l % 2 != par { l += 1; } l };
            let inicio = |l: i32, y: i32| -> i32 {
                if vira < 0.05 {
                    return (centro - l as f32 * 0.5).round() as i32;
                }
                let x = (p.0 - l as f32 * 0.5).round() as i32;
                // De lado o nariz encosta no contorno da ponta.
                match ponta(y) {
                    Some(q) if vira > 0.60 => if lado > 0 { q - l + 1 } else { q },
                    Some(q) if lado > 0 => x.min(q - l),
                    Some(q) => x.max(q + 1),
                    None => x,
                }
            };
            match f.nariz {
                Nariz::Botao => {
                    for k in 0..alto {
                        // Mais estreito embaixo.
                        let l = larg(botao - if k > 0 && k == alto - 1 { 1.6 } else { 0.0 });
                        let x = inicio(l, y0 + k);
                        (x..x + l).for_each(|x| if na_cara(x, y0 + k) || vira > 0.60 { poe(x, y0 + k, c.nariz, None) });
                    }
                    if botao >= 5.0 && vira < 0.60 {
                        poe(inicio(larg(botao), y0) + 1, y0, pele[base], None);
                    }
                    // Risco do nariz à boca.
                    let yb = tela(f.boca[0]).1.floor() as i32;
                    if vira < 0.05 && m.meia >= 6.0 {
                        for y in y0 + alto..yb {
                            let l = larg(1.0);
                            let x = inicio(l, y);
                            (x..x + l).for_each(|x| if na_cara(x, y) { poe(x, y, c.boca, None) });
                        }
                    }
                }
                Nariz::Furos | Nariz::Disco => {
                    // Dois furos afastados do eixo; de lado, só o de cá.
                    let disco = f.nariz == Nariz::Disco;
                    let h = if disco && f.alto >= 3.0 { 2 } else { 1 };
                    let y = y0 + if disco { (alto / 2 - 1).max(0) } else { 0 };
                    if disco && vira < 0.60 && m.meia >= 5.0 {
                        // O disco: a ponta chata, um tom mais escura.
                        let mt = &self.materiais[crate::cabeca3d::FOCINHO].rampa;
                        let cor = mt[mt.len().saturating_sub(3).max(1)];
                        let l = larg(f.meia * 1.70);
                        for k in 0..alto {
                            let l = if alto >= 3 && (k == 0 || k == alto - 1) { (l - 2).max(1) } else { l };
                            let x = inicio(l, y0 + k);
                            (x..x + l).for_each(|x| if na_cara(x, y0 + k) { poe(x, y0 + k, cor, None) });
                        }
                    }
                    let l = larg(f.meia * if disco { 1.30 } else { 1.10 }).max(if vira < 0.60 { 3 } else { 1 });
                    let x = inicio(l, y);
                    let xs = if vira < 0.60 { vec![x, x + l - 1] } else { vec![x - lado * if disco { 1 } else { 1 }] };
                    for x in xs {
                        (0..h).for_each(|k| if na_cara(x, y + k) { poe(x, y + k, c.nariz, None) });
                    }
                    if f.argola && c.argola > 0 && m.meia >= 5.0 {
                        let yb = y0 + alto;
                        if vira < 0.05 {
                            let l = if par == 0 { 4 } else { 3 };
                            let x = inicio(l, yb);
                            (0..l).for_each(|k| poe(x + k, yb + (k > 0 && k < l - 1) as i32, c.argola, None));
                        } else {
                            let x = inicio(1, yb);
                            let x = x - lado;
                            poe(x, yb, c.argola, None);
                            poe(x, yb + 1, c.argola, None);
                            poe(x + lado, yb + 1, c.argola, None);
                        }
                    }
                }
                Nariz::Nenhum => {}
            }
            d.olhos = olhos;
            d.cobertos += cobertos;
            return;
        }

        // Nariz.
        let nz = tela(Vec3::from(m.nariz));
        let (nx, ny) = (nz.0, nz.1);
        let ly = (ny - 0.3).floor() as i32;
        let sombra = pele[base.saturating_sub(1).max(1)];
        let livre = |x: i32, y: i32| rosto(x, y) && !olhos.iter().any(|e| x >= e[0] && x <= e[2] && y >= e[1] && y <= e[3]);
        // Quanto a ponta passa do plano dos olhos: nariz de anão e de goblin é uma massa, não um traço.
        let bico = (m.nariz[2] - m.olhos[0].dentro[2]) / m.meia;
        let grande = self.estilo.livre && bico > 0.45 && m.meia >= 6.0;
        if m.meia < 4.0 {
            // Rosto minúsculo: só os olhos.
        } else if self.estilo.caveira {
            // Buraco do nariz: um triângulo escuro; de lado, um corte no contorno.
            let h = if m.meia >= 7.0 { 3 } else { 2 };
            for k in 0..h {
                let mut l = if k == 0 { 1 } else if m.meia >= 9.0 { 3 } else { 2 };
                if vira < 0.05 && l % 2 != (2.0 * (m.eixo + ch.ox)).round() as i32 % 2 {
                    l = if l == 1 { 2 } else if m.meia >= 7.0 { l + 1 } else { l - 1 };
                }
                let l = if vira > 0.60 { 1 } else { l };
                let y = ly - h + 1 + k;
                let x = if vira < 0.05 { (m.eixo + ch.ox - l as f32 * 0.5).round() as i32 } else if vira > 0.90 { match ponta(y) { Some(p) => p - lado, None => continue } } else { (nx - l as f32 * 0.5).round() as i32 - lado };
                (x..x + l).for_each(|x| if livre(x, y) { poe(x, y, c.cilio, None) });
            }
        } else if self.estilo.livre && m.nariz[2] - m.olhos[0].dentro[2] < 0.02 * m.meia {
            // Rosto liso: múmia, pedra, lata.
        } else if grande && vira < 0.90 {
            let raiz = tela(Vec3::new(m.eixo, m.nariz[1], m.olhos[0].dentro[2])).0;
            let meia = (bico * 0.34 * m.meia).max(1.0);
            // Vai da raiz até a ponta; de frente, os dois lados são iguais.
            let (p, q) = if vira < 0.05 { let q = (m.eixo + ch.ox + meia).round() as i32; ((2.0 * (m.eixo + ch.ox)).round() as i32 - q, q) } else { ((raiz.min(nx) - meia * 0.7).round() as i32, (raiz.max(nx) + meia * 0.45).round() as i32) };
            let alto = ((bico * 0.52 * m.meia).round() as i32).clamp(2, 7);
            let (luz, meio, escuro) = (pele[pele.len() - 1], if self.estilo.rubor && c.rubor > 0 { c.rubor } else { pele[base] }, pele[base.saturating_sub(2).max(1)]);
            for y in ly - alto + 1..=ly {
                for x in p..q {
                    // Embaixo a sombra, à direita a face que foge da luz, no alto à esquerda o brilho.
                    let ponta = (y == ly || y == ly - alto + 1) && (x == p || x == q - 1);
                    if !livre(x, y) || (ponta && q - p > 3) {
                        continue;
                    }
                    let cor = if y == ly { escuro } else if x == q - 1 { sombra } else if x == p + 1 && y < ly - 1 || (alto < 3 && x == p) { luz } else { meio };
                    poe(x, y, cor, None);
                }
            }
        } else if vira < 0.25 {
            let x = (m.eixo + ch.ox) as i32;
            if ((m.eixo + ch.ox).fract() - 0.5).abs() < 0.1 {
                poe(x, ly, sombra, None);
            } else if m.meia >= 6.0 {
                poe(x - 1, ly, sombra, None);
                poe(x, ly, sombra, None);
            } else {
                poe(x, ly, sombra, None);
            }
        } else if vira < 0.90 {
            // Diagonal: a ponta vira um pixel de sombra embaixo e um de luz em cima.
            let x = if lado > 0 { nx.floor() as i32 } else { nx.ceil() as i32 - 1 };
            if livre(x, ly) {
                poe(x, ly, sombra, None);
                if m.meia >= 8.0 {
                    if livre(x, ly - 1) {
                        poe(x, ly - 1, pele[pele.len() - 1], None);
                    }
                    if livre(x - lado, ly) {
                        poe(x - lado, ly, sombra, None);
                    }
                }
            }
        }

        // Boca.
        let bt = m.boca.unwrap_or_else(|| {
            let (nz, q) = (Vec3::from(m.nariz), Vec3::from(m.queixo));
            let p = nz.lerp(q, 0.42);
            let l = m.meia * 0.20;
            Traco { dentro: [m.eixo - l, p.y, p.z], fora: [m.eixo + l, p.y, p.z - 0.05 * m.meia], alto: p.y + 0.3, baixo: p.y - 0.3 }
        });
        let by = tela(bt.meio()).1.floor() as i32;
        let jeito = self.estilo.boca.as_str();
        if matches!(jeito, "dentes" | "grade") && m.meia >= 4.0 {
            // Fileira de dentes de um pixel: osso e vão. Na caveira grande, duas fileiras e a linha entre elas.
            let (a, b) = (tela(bt.a()).0, tela(bt.b()).0);
            let l = ((bt.larg() * (1.0 - 0.35 * vira)).round() as i32).max(3);
            let l = if vira < 0.05 && l % 2 != (2.0 * (m.eixo + ch.ox)).round() as i32 % 2 { l + 1 } else { l };
            let mut x0 = if vira < 0.05 { (m.eixo + ch.ox - l as f32 * 0.5).round() as i32 } else { ((a + b) * 0.5 - l as f32 * 0.5).round() as i32 };
            if vira > 0.60 {
                if let Some(p) = ponta(by) {
                    x0 = if lado > 0 { p - l } else { p + 1 };
                }
            }
            let duas = m.meia >= 7.0 && jeito == "dentes";
            for x in x0..x0 + l {
                // O vão conta do meio: os dois lados da frente saem iguais.
                let k = if vira < 0.05 { (2 * (x - x0) - (l - 1)).abs() / 2 } else { x - x0 };
                let vao = if vira < 0.05 && l % 2 == 0 { k % 2 == 0 } else { k % 2 == 1 };
                if vao && rosto(x, by) {
                    poe(x, by, c.cilio, None);
                }
                if duas && rosto(x, by + 1) && x > x0 && x < x0 + l - 1 {
                    poe(x, by + 1, c.cilio, None);
                }
                if duas && vao && x > x0 && x < x0 + l - 1 && rosto(x, by + 2) {
                    poe(x, by + 2, c.boca, None);
                }
            }
        } else if jeito != "nenhuma" && by > ly && m.meia >= 4.5 {
            let (a, b) = (tela(bt.a()).0, tela(bt.b()).0);
            let cheia = bt.larg().clamp(m.meia * 0.30, m.meia * 0.62);
            if vira < 0.90 {
                let par = (vira < 0.05) as i32;
                let mut l = ((cheia * (1.0 - 0.45 * vira)).round() as i32).max(if m.meia >= 7.0 { 2 } else { 1 });
                if par == 1 && l % 2 != (2.0 * (m.eixo + ch.ox)).round() as i32 % 2 {
                    l += 1; // de frente, centrada no eixo
                }
                let meio = (a + b) * 0.5;
                let x0 = (meio - l as f32 * 0.5).round() as i32;
                let sobe = match jeito { "seria" | "presas" | "aberta" | "caninos" => false, "sorriso" => l >= 3, _ => l >= 5 };
                for x in x0..x0 + l {
                    let canto = x == x0 || x == x0 + l - 1;
                    if rosto(x, by) {
                        poe(x, by - (sobe && canto) as i32, c.boca, None);
                    }
                    if jeito == "aberta" && !canto && rosto(x, by + 1) {
                        poe(x, by + 1, c.rubor.max(1), None);
                    }
                    // Caninos de cima: descem um pixel, para dentro dos cantos.
                    if jeito == "caninos" && (if l >= 4 { x == x0 + 1 || x == x0 + l - 2 } else { canto }) && rosto(x, by + 1) {
                        poe(x, by + 1, c.brilho, None);
                    }
                    // Presas de baixo: sobem dos cantos da boca.
                    if jeito == "presas" && canto {
                        for y in (by - if m.meia >= 12.0 { 2 } else { 1 })..by {
                            if rosto(x, y) {
                                poe(x, y, c.brilho, None);
                            }
                        }
                    }
                }
            } else if let Some(p) = ponta(by) {
                // Perfil: um corte discreto que entra a partir do contorno.
                for k in 1..=(if m.meia >= 7.0 { 2 } else { 1 }) {
                    poe(p - lado * k, by, c.boca, None);
                }
            }
        }
        d.olhos = olhos;
        d.cobertos += cobertos;
    }
}

/// Por onde a câmera vê a cabeça num quadro.
struct Vez {
    giro: f32,
    inclina: f32,
    /// Quartos de volta na tela, no sentido do relógio.
    quartos: u8,
    pos: (i32, i32),
    z: f32,
}

/// Vista para a cabeça deste quadro: uma das 8 direções, de pé, até 45 graus de inclinação; daí em
/// diante, vista do alto ou por baixo. Poucas vistas fixas não tremem de um quadro para o outro.
fn vez(cabeca: &Osso, cam: Mat3, corpo: f32, camera_inclinada: f32, (ox, oy): (f32, f32)) -> Vez {
    let olho = cabeca.r.inverse() * (cam.transpose() * Vec3::Z);
    let el = olho.y.clamp(-1.0, 1.0).asin().to_degrees();
    let giro = crate::cabeca::direcao(-olho.x.atan2(olho.z).to_degrees(), corpo).1;
    // Quase tudo em jogo de cima mostra o rosto mais de frente do que a câmera pediria.
    let parado = (camera_inclinada - 22.0).clamp(0.0, 40.0);
    let (giro, inclina, alto) = if el > 70.0 {
        (0.0, 88.0, -Vec3::Z)
    } else if el < -70.0 {
        (0.0, -88.0, Vec3::Z)
    } else if el.abs() > 60.0f32.max(camera_inclinada + 20.0) {
        (giro, 50.0 * el.signum(), Vec3::Y)
    } else {
        (giro, parado, Vec3::Y)
    };
    let a = cam * (cabeca.r * alto);
    let p = cam * cabeca.a;
    Vez { giro, inclina, quartos: ((a.x.atan2(a.y).to_degrees() / 90.0).round() as i32).rem_euclid(4) as u8, pos: ((p.x + ox).round() as i32, (oy - p.y).round() as i32), z: p.z }
}

/// Onde um ponto preso à cabeça cai na tela, no desenho deste quadro. Ela é desenhada de pé, em 8 direções
/// e em quartos de volta: o que pende dela precisa sair daqui, e não de onde o osso está.
pub fn onde(p: Vec3, cabeca: &Osso, cam: Mat3, corpo: f32, inclinacao: f32, (ox, oy): (f32, f32)) -> (f32, f32) {
    let v = vez(cabeca, cam, corpo, inclinacao, (ox, oy));
    let p = camera(v.giro, v.inclina) * p;
    let (mut dx, mut dy) = (p.x, -p.y);
    for _ in 0..v.quartos {
        (dx, dy) = (-dy, dx);
    }
    (v.pos.0 as f32 + dx, v.pos.1 as f32 + dy)
}

/// Desenha a cabeça deste quadro: escolhe a vista e a põe sobre o corpo já pintado. `usa`: camadas que
/// entram (bits); `forma_de`: forma dona dos pixels de cada camada; `solta`: forma que é parte da cabeça
/// (rabo de cavalo, trança) e só fica atrás dela se estiver mesmo atrás.
#[allow(clippy::too_many_arguments)]
pub fn desenhar(q: &mut Quadro, r: &Rosto, cabeca: &Osso, cam: Mat3, corpo: f32, o: &VolOpt, t: &Tela, usa: u32, fechado: bool, pal: &Palette, forma_de: &dyn Fn(usize) -> u16, solta: &dyn Fn(u16) -> bool, na_mao: &dyn Fn(u16) -> bool) {
    let v = vez(cabeca, cam, corpo, o.pitch, (t.ox, t.oy));
    let d = r.vista(v.giro, v.inclina, o.luz.direcao(), usa, fechado, pal);
    carimbar(q, &d, &v, &|f| if solta(f) { -0.02 * r.marcos.meia } else { r.marcos.meia * 0.4 }, forma_de, na_mao);
}

/// Põe a cabeça desenhada no quadro. `folga`: quanto cada forma precisa estar à frente dela
/// para passar por cima. `forma_de`: forma que passa a ser dona do pixel, por camada. `na_mao`: arma, que não é
/// parte do corpo: contra ela a cabeça fecha o contorno como fecha contra o vazio.
fn carimbar(q: &mut Quadro, d: &Desenho, v: &Vez, folga: &dyn Fn(u16) -> f32, forma_de: &dyn Fn(usize) -> u16, na_mao: &dyn Fn(u16) -> bool) {
    let (w, h) = (q.sprite.w as i32, q.sprite.h as i32);
    let corpo: Vec<bool> = q.sprite.px.iter().zip(&q.dono).map(|(&p, &f)| p != 0 && (f == VAZIO || !na_mao(f))).collect();
    let vai = |u: i32, k: i32| -> (i32, i32) {
        let (mut dx, mut dy) = (u as f32 + 0.5 - d.ox, k as f32 + 0.5 - d.oy);
        for _ in 0..v.quartos {
            (dx, dy) = (-dy, dx);
        }
        (v.pos.0 + dx.floor() as i32, v.pos.1 + dy.floor() as i32)
    };
    for k in 0..d.h {
        for u in 0..d.w {
            let i = (k * d.w + u) as usize;
            if d.px[i] == 0 {
                continue;
            }
            let (x, y) = vai(u, k);
            if x < 0 || y < 0 || x >= w || y >= h {
                continue;
            }
            let j = (y * w + x) as usize;
            let z = v.z + d.z[i];
            if q.dono[j] != VAZIO && q.z[j] > z + folga(q.dono[j]) {
                continue;
            }
            // Borda encostada no corpo: linha interna. Encostada no vazio: contorno.
            let fora = V4.iter().any(|&(a, b)| {
                let (p, r) = (u + a, k + b);
                let vazio = p < 0 || r < 0 || p >= d.w || r >= d.h || d.px[(r * d.w + p) as usize] == 0;
                let (x, y) = vai(p, r);
                vazio && !(x >= 0 && y >= 0 && x < w && y < h && corpo[(y * w + x) as usize])
            });
            q.sprite.px[j] = if d.dentro[i] > 0 && !fora { d.dentro[i] } else { d.px[i] };
            q.z[j] = z;
            q.dono[j] = forma_de(d.camada[i] as usize);
        }
    }
}

/// Troca ilhas de até `max` pixels de mesmo valor pelo valor mais comum em volta. Só mexe onde `vale`.
fn ilhas(v: &mut [i32], w: i32, h: i32, max: usize, vale: &dyn Fn(usize) -> bool) {
    let a = v.to_vec();
    let mut visto = vec![false; v.len()];
    for s in 0..v.len() {
        if visto[s] || !vale(s) {
            continue;
        }
        visto[s] = true;
        let (mut pilha, mut pts, mut em_volta) = (vec![s], vec![], vec![]);
        while let Some(i) = pilha.pop() {
            pts.push(i);
            let (x, y) = (i as i32 % w, i as i32 / w);
            for (p, q) in V4 {
                let (x, y) = (x + p, y + q);
                if x < 0 || y < 0 || x >= w || y >= h || !vale((y * w + x) as usize) {
                    continue;
                }
                let j = (y * w + x) as usize;
                if a[j] != a[s] {
                    em_volta.push(a[j]);
                } else if !visto[j] {
                    visto[j] = true;
                    pilha.push(j);
                }
            }
        }
        if pts.len() <= max && !em_volta.is_empty() {
            em_volta.sort();
            let novo = em_volta.iter().max_by_key(|x| (em_volta.iter().filter(|y| y == x).count(), -(**x - a[s]).abs())).copied().unwrap_or(a[s]);
            pts.iter().for_each(|&i| v[i] = novo);
        }
    }
}

/// Apaga marcas (1) que formam grupos de até `max` pixels, contando as diagonais como vizinhas.
fn ilhas8(v: &mut [i32], w: i32, h: i32, max: usize) {
    let mut visto = vec![false; v.len()];
    for s in 0..v.len() {
        if visto[s] || v[s] != 1 {
            continue;
        }
        visto[s] = true;
        let (mut pilha, mut pts) = (vec![s], vec![]);
        while let Some(i) = pilha.pop() {
            pts.push(i);
            let (x, y) = (i as i32 % w, i as i32 / w);
            for (p, q) in V8 {
                let (x, y) = (x + p, y + q);
                let j = (y * w + x) as usize;
                if x >= 0 && y >= 0 && x < w && y < h && v[j] == 1 && !visto[j] {
                    visto[j] = true;
                    pilha.push(j);
                }
            }
        }
        if pts.len() <= max {
            pts.iter().for_each(|&i| v[i] = 0);
        }
    }
}
