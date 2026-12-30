//! Redes neurais locais e opcionais: separam o personagem do fundo e acham as articulações.
//! Rodam no processador, em Rust puro, sem enviar a imagem a lugar nenhum. Sem os arquivos de
//! modelo, o programa segue pelo caminho clássico (sem rede).

use pf_core::{Res, Rgba};
use pf_vision::corte::{refinar, Membro};
use rten::Model;
use rten_tensor::prelude::*;
use rten_tensor::NdTensor;
use std::path::{Path, PathBuf};

pub const MASCARA: &str = "u2netp.onnx";
pub const POSE: [&str; 2] = ["movenet_thunder.onnx", "movenet_lightning.onnx"];

/// Articulação achada na imagem, em pixels da imagem de entrada.
#[derive(Clone, Copy, Debug)]
pub struct Ponto {
    pub nome: &'static str,
    pub x: f32,
    pub y: f32,
    pub confianca: f32,
}

/// Ordem de saída do MoveNet. "esq" é o lado esquerdo da pessoa.
pub const NOMES: [&str; 17] = [
    "nariz", "olho_esq", "olho_dir", "orelha_esq", "orelha_dir", "ombro_esq", "ombro_dir", "cotovelo_esq", "cotovelo_dir",
    "pulso_esq", "pulso_dir", "quadril_esq", "quadril_dir", "joelho_esq", "joelho_dir", "tornozelo_esq", "tornozelo_dir",
];

pub fn pasta(assets: &Path) -> PathBuf {
    assets.join("modelos")
}

fn abrir(p: &Path) -> Res<Model> {
    Model::load_file(p).map_err(|e| format!("{}: {e}", p.display()))
}

/// Amostra por média de área (reduz) ou bilinear (amplia), sem serrilhar.
fn amostra(im: &Rgba, x: f32, y: f32, passo: f32) -> [f32; 3] {
    let n = (passo.ceil() as i32).clamp(1, 6);
    let mut s = [0.0f32; 3];
    for j in 0..n {
        for i in 0..n {
            let px = x + ((i as f32 + 0.5) / n as f32 - 0.5) * passo;
            let py = y + ((j as f32 + 0.5) / n as f32 - 0.5) * passo;
            let cx = (px as i32).clamp(0, im.w as i32 - 1) as usize;
            let cy = (py as i32).clamp(0, im.h as i32 - 1) as usize;
            let c = im.at(cx, cy);
            // Transparente vira fundo neutro.
            let a = c[3] as f32 / 255.0;
            for k in 0..3 {
                s[k] += c[k] as f32 * a + 128.0 * (1.0 - a);
            }
        }
    }
    s.map(|v| v / (n * n) as f32)
}

pub fn tem_mascara(assets: &Path) -> bool {
    pasta(assets).join(MASCARA).exists()
}
pub fn tem_pose(assets: &Path) -> bool {
    POSE.iter().any(|m| pasta(assets).join(m).exists())
}

/// Probabilidade (0..1) de cada pixel pertencer ao assunto principal.
pub fn mascara(assets: &Path, im: &Rgba) -> Res<Vec<f32>> {
    mascara_com(&abrir(&pasta(assets).join(MASCARA))?, im)
}

/// Máscara só dentro de um recorte (o resto fica 0): sem a moldura, a rede foca na pessoa.
fn mascara_em(m: &Model, im: &Rgba, c: [f32; 4]) -> Res<Vec<f32>> {
    let (x0, y0) = (c[0].max(0.0) as usize, c[1].max(0.0) as usize);
    let (x1, y1) = ((c[2] as usize).clamp(x0 + 8, im.w.max(x0 + 8)).min(im.w), (c[3] as usize).clamp(y0 + 8, im.h.max(y0 + 8)).min(im.h));
    let mut o = Rgba::new(x1 - x0, y1 - y0);
    let w = o.w;
    for y in y0..y1 {
        o.px[(y - y0) * w..(y - y0 + 1) * w].copy_from_slice(&im.px[y * im.w + x0..y * im.w + x1]);
    }
    let p = mascara_com(m, &o)?;
    let mut out = vec![0.0; im.w * im.h];
    for y in y0..y1 {
        out[y * im.w + x0..y * im.w + x1].copy_from_slice(&p[(y - y0) * w..(y - y0 + 1) * w]);
    }
    Ok(out)
}

fn mascara_com(m: &Model, im: &Rgba) -> Res<Vec<f32>> {
    const N: usize = 320;
    let (fx, fy) = (im.w as f32 / N as f32, im.h as f32 / N as f32);
    let mut px = vec![[0.0f32; 3]; N * N];
    let mut maior = 1e-3f32;
    for y in 0..N {
        for x in 0..N {
            let c = amostra(im, (x as f32 + 0.5) * fx, (y as f32 + 0.5) * fy, fx.max(fy));
            maior = maior.max(c[0]).max(c[1]).max(c[2]);
            px[y * N + x] = c;
        }
    }
    let (me, dp) = ([0.485, 0.456, 0.406], [0.229, 0.224, 0.225]);
    let t = NdTensor::<f32, 4>::from_fn([1, 3, N, N], |[_, c, y, x]| (px[y * N + x][c] / maior - me[c]) / dp[c]);
    let s: NdTensor<f32, 4> = m.run_one(t.view().into(), None).map_err(|e| format!("rede de máscara: {e}"))?.try_into().map_err(|_| "rede de máscara: saída inesperada")?;
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for y in 0..N {
        for x in 0..N {
            lo = lo.min(s[[0, 0, y, x]]);
            hi = hi.max(s[[0, 0, y, x]]);
        }
    }
    let k = 1.0 / (hi - lo).max(1e-6);
    let at = |x: i32, y: i32| (s[[0, 0, y.clamp(0, N as i32 - 1) as usize, x.clamp(0, N as i32 - 1) as usize]] - lo) * k;
    let mut out = vec![0.0; im.w * im.h];
    for y in 0..im.h {
        for x in 0..im.w {
            let (u, v) = ((x as f32 + 0.5) / fx - 0.5, (y as f32 + 0.5) / fy - 0.5);
            let (x0, y0) = (u.floor(), v.floor());
            let (a, b) = (u - x0, v - y0);
            let (x0, y0) = (x0 as i32, y0 as i32);
            out[y * im.w + x] = (at(x0, y0) * (1.0 - a) + at(x0 + 1, y0) * a) * (1.0 - b) + (at(x0, y0 + 1) * (1.0 - a) + at(x0 + 1, y0 + 1) * a) * b;
        }
    }
    Ok(out)
}

/// Articulações do humanoide dentro de `caixa` (x0, y0, x1, y1); sem caixa, usa a imagem toda.
pub fn pose(assets: &Path, im: &Rgba, caixa: Option<[f32; 4]>) -> Res<Vec<Ponto>> {
    let nome = POSE.iter().find(|m| pasta(assets).join(m).exists()).ok_or("modelo de pose não encontrado em assets/modelos")?;
    let m = abrir(&pasta(assets).join(nome))?;
    let n = if nome.contains("thunder") { 256usize } else { 192 };
    let c = caixa.unwrap_or([0.0, 0.0, im.w as f32, im.h as f32]);
    // Quadrado com folga em volta do corpo: o modelo foi treinado assim.
    let lado = (c[2] - c[0]).max(c[3] - c[1]) * 1.2;
    let (x0, y0) = ((c[0] + c[2] - lado) * 0.5, (c[1] + c[3] - lado) * 0.5);
    let k = lado / n as f32;
    let t = NdTensor::<i32, 4>::from_fn([1, n, n, 3], |[_, y, x, q]| {
        let (px, py) = (x0 + (x as f32 + 0.5) * k, y0 + (y as f32 + 0.5) * k);
        if px < 0.0 || py < 0.0 || px >= im.w as f32 || py >= im.h as f32 { 0 } else { amostra(im, px, py, k)[q] as i32 }
    });
    let s: NdTensor<f32, 4> = m.run_one(t.view().into(), None).map_err(|e| format!("rede de pose: {e}"))?.try_into().map_err(|_| "rede de pose: saída inesperada")?;
    Ok((0..17)
        .map(|i| Ponto { nome: NOMES[i], y: y0 + s[[0, 0, i, 0]] * lado, x: x0 + s[[0, 0, i, 1]] * lado, confianca: s[[0, 0, i, 2]] })
        .collect())
}

/// O que as redes entenderam da imagem.
pub struct Entendido {
    /// Um valor por pixel da imagem.
    pub mascara: Vec<bool>,
    /// Articulações (vazio se a imagem não parece ter um humanoide de corpo inteiro).
    pub pontos: Vec<Ponto>,
    pub confianca_da_pose: f32,
}

fn media(p: &[Ponto], ids: &[usize]) -> f32 {
    ids.iter().map(|&i| p[i].confianca).sum::<f32>() / ids.len() as f32
}

/// Membros do corpo com raio de certeza e alcance plausível (roupa, capa, chapéu).
fn membros(p: &[Ponto]) -> Vec<Membro> {
    let at = |i: usize| [p[i].x, p[i].y];
    let mid = |a: [f32; 2], b: [f32; 2], t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    let tornozelos = mid(at(15), at(16), 0.5);
    let h = ((tornozelos[1] - p[0].y).abs() * 1.15).max(8.0);
    let (ombros, quadris) = (mid(at(5), at(6), 0.5), mid(at(11), at(12), 0.5));
    let cabeca = mid(at(3), at(4), 0.5);
    let topo = [cabeca[0] + (cabeca[0] - ombros[0]) * 0.5, cabeca[1] + (cabeca[1] - ombros[1]) * 0.7];
    let mut v = vec![];
    let mut m = |a: [f32; 2], b: [f32; 2], certo: f32, limite: f32| v.push(Membro { a, b, certo: certo * h, limite: limite * h });
    m(cabeca, topo, 0.035, 0.17);
    m(cabeca, ombros, 0.03, 0.16);
    m(ombros, quadris, 0.055, 0.20);
    for s in 0..2 {
        m(at(5 + s), at(11 + s), 0.02, 0.17);
        m(at(5 + s), at(7 + s), 0.014, 0.10);
        let mao = mid(at(7 + s), at(9 + s), 1.35);
        m(at(7 + s), mao, 0.012, 0.09);
        m(at(11 + s), at(13 + s), 0.02, 0.14);
        m(at(13 + s), at(15 + s), 0.015, 0.11);
        let pe = [p[15 + s].x, p[15 + s].y + 0.05 * h];
        m(at(15 + s), pe, 0.012, 0.09);
    }
    v
}

/// Máscara + pose + corte por cor. Tudo local.
pub fn entender(assets: &Path, im: &Rgba) -> Res<Entendido> {
    let rede = abrir(&pasta(assets).join(MASCARA))?;
    let mut p = mascara_com(&rede, im)?;
    let (mut c, mut area) = ([f32::MAX, f32::MAX, 0.0f32, 0.0f32], 0usize);
    for (i, &v) in p.iter().enumerate() {
        if v > 0.5 {
            let (x, y) = ((i % im.w) as f32, (i / im.w) as f32);
            c = [c[0].min(x), c[1].min(y), c[2].max(x), c[3].max(y)];
            area += 1;
        }
    }
    let mut pontos = vec![];
    if tem_pose(assets) {
        let corpo = [5usize, 6, 11, 12, 13, 14, 15, 16];
        let inteira = pose(assets, im, None)?;
        pontos = inteira;
        if area > 0 {
            let na_caixa = pose(assets, im, Some(c))?;
            if media(&na_caixa, &corpo) > media(&pontos, &corpo) {
                pontos = na_caixa;
            }
        }
        // Segunda volta enquadrada no próprio corpo: melhora mãos e pés.
        let q = pontos.iter().fold([f32::MAX, f32::MAX, 0.0f32, 0.0f32], |a, p| [a[0].min(p.x), a[1].min(p.y), a[2].max(p.x), a[3].max(p.y)]);
        let f = (q[3] - q[1]) * 0.12;
        let perto = pose(assets, im, Some([q[0] - f, q[1] - f, q[2] + f, q[3] + f]))?;
        if media(&perto, &corpo) > media(&pontos, &corpo) {
            pontos = perto;
        }
    }
    let conf = if pontos.is_empty() { 0.0 } else { media(&pontos, &[5, 6, 11, 12, 13, 14]) };
    if conf < 0.30 {
        pontos.clear();
    }
    let mb = if pontos.is_empty() { vec![] } else { membros(&pontos) };
    if !pontos.is_empty() {
        // A rede se distrai com molduras, chão e móveis. Enquadrada só no corpo, acerta; o que
        // algum enquadramento justo rejeita com clareza sai da máscara.
        let q = pontos.iter().fold([f32::MAX, f32::MAX, 0.0f32, 0.0f32], |a, p| [a[0].min(p.x), a[1].min(p.y), a[2].max(p.x), a[3].max(p.y)]);
        let h = q[3] - q[1];
        for (cima, lado, baixo) in [(0.16, 0.10, 0.11), (0.24, 0.16, 0.13)] {
            let r = [(q[0] - h * lado).max(0.0), (q[1] - h * cima).max(0.0), (q[2] + h * lado).min(im.w as f32), (q[3] + h * baixo).min(im.h as f32)];
            let t = mascara_em(&rede, im, r)?;
            for y in r[1] as usize..(r[3] as usize).min(im.h) {
                for x in r[0] as usize..(r[2] as usize).min(im.w) {
                    let i = y * im.w + x;
                    p[i] = p[i].min(t[i]);
                }
            }
        }
    }
    Ok(Entendido { mascara: refinar(im, &p, &mb), pontos, confianca_da_pose: conf })
}

/// Pessoa achada numa imagem.
pub struct Pessoa {
    /// A imagem usada: pixel art volta ao tamanho nativo.
    pub im: Rgba,
    /// Onde a pessoa está.
    pub on: Vec<bool>,
    /// Juntas pelo nome, em pixels de `im`, e a certeza.
    pub juntas: Vec<(String, f32, f32, f32)>,
    /// A imagem já era pixel art.
    pub arte: bool,
}

/// A pessoa de corpo inteiro da imagem. None = não há uma pessoa reconhecível.
pub fn pessoa(assets: &Path, im: &Rgba) -> Res<Option<Pessoa>> {
    // Pixel art volta ao tamanho nativo, com o fundo tirado pela cor exata: a rede erra o recorte de desenho.
    let arte = pf_vision::e_pixel_art(im);
    let nativa = if arte {
        let o = pf_vision::pixelize(im, &pf_vision::PixelizeOpt::default())?;
        let (s, p) = (o.sprite, o.palette);
        Some(Rgba { w: s.w, h: s.h, px: s.px.iter().map(|&q| if q == 0 { [0; 4] } else { let c = p.rgb(q); [c[0], c[1], c[2], 255] }).collect() }).filter(|n| n.px.iter().any(|p| p[3] == 0))
    } else {
        None
    };
    let im = nativa.as_ref().unwrap_or(im);
    let recortada = im.px.iter().filter(|p| p[3] < 128).count() * 100 > im.px.len();
    let (on, pontos) = if recortada || !tem_mascara(assets) {
        // Fundo já transparente: a máscara é a própria imagem. Desenho pequeno vai ampliado para a rede, com
        // margem e fundo neutro: colada na borda ela não reconhece a figura.
        let k = (512 / im.w.max(im.h).max(1)).clamp(1, 12);
        let m = im.w.max(im.h) / 4;
        let mut g = Rgba::new((im.w + 2 * m) * k, (im.h + 2 * m) * k);
        for (i, p) in g.px.iter_mut().enumerate() {
            let (x, y) = ((i % g.w / k).wrapping_sub(m), (i / g.w / k).wrapping_sub(m));
            *p = if x < im.w && y < im.h && im.px[y * im.w + x][3] >= 128 { im.px[y * im.w + x] } else { [150, 150, 150, 255] };
        }
        let p = pose(assets, &g, None)?.into_iter().map(|p| Ponto { x: p.x / k as f32 - m as f32, y: p.y / k as f32 - m as f32, ..p }).collect();
        (im.px.iter().map(|p| p[3] >= 128).collect(), p)
    } else {
        let e = entender(assets, im)?;
        (e.mascara, e.pontos)
    };
    // Ombros e quadris decidem, que as pernas podem estar fora da foto. Medido: gente dá de 0,47 para cima,
    // com o tronco em 17% da altura ou mais; uma paisagem deu 0,34 e 6%.
    let y = |a: usize, b: usize| (pontos[a].y + pontos[b].y) * 0.5;
    if pontos.is_empty() || media(&pontos, &[5, 6, 11, 12]) < 0.41 || y(11, 12) - y(5, 6) < im.h as f32 * 0.10 {
        return Ok(None);
    }
    Ok(Some(Pessoa { im: im.clone(), on, juntas: pontos.iter().map(|p| (p.nome.to_string(), p.x, p.y, p.confianca)).collect(), arte }))
}

/// Círculo que cobre dos olhos à boca, quando a rede viu o rosto com clareza. Medido: rosto à
/// mostra dá 0,87 nos olhos; elmo fechado e máscara ficam entre 0,47 e 0,56.
fn rosto(p: &[Ponto]) -> Option<[f32; 3]> {
    let q = |n: &str, min: f32| p.iter().find(|p| p.nome == n && p.confianca >= min);
    let (e, d, n) = (q("olho_esq", 0.62)?, q("olho_dir", 0.62)?, q("nariz", 0.30)?);
    let olhos = ((e.x + d.x) * 0.5, (e.y + d.y) * 0.5);
    let r = ((e.x - d.x).hypot(e.y - d.y) * 1.05).max((n.x - olhos.0).hypot(n.y - olhos.1) * 1.9);
    Some([n.x * 0.7 + olhos.0 * 0.3, n.y * 0.7 + olhos.1 * 0.3, r])
}

/// Conversão completa: usa as redes quando ajudam, senão segue o caminho clássico.
/// Devolve o sprite e as articulações já em pixels do sprite.
pub fn converter(assets: &Path, im: &Rgba, opt: &pf_vision::PixelizeOpt) -> Res<(pf_vision::Pixelized, Vec<(String, f32, f32, f32)>)> {
    let livre = opt.subject && opt.crop.is_none();
    let recortada = im.px.iter().filter(|p| p[3] < 128).count() * 100 > im.px.len();
    if !livre || !(tem_mascara(assets) || tem_pose(assets)) {
        return Ok((pf_vision::pixelize(im, opt)?, vec![]));
    }
    let arte = opt.mode != pf_vision::Mode::Redraw && pf_vision::e_pixel_art(im);
    let mut im2 = im.clone();
    let mut pontos = vec![];
    let mut conf = 0.0;
    if tem_mascara(assets) && !arte && !recortada && opt.mask.is_none() {
        let mut e = entender(assets, im)?;
        // Correção de quem olhou a prévia: vale mais que a rede.
        pf_vision::ajustar_mascara(&mut e.mascara, im.w, im.h, opt);
        for (p, &on) in im2.px.iter_mut().zip(&e.mascara) {
            p[3] = if on { 255 } else { 0 };
        }
        (pontos, conf) = (e.pontos, e.confianca_da_pose);
    } else if tem_pose(assets) {
        pontos = pose(assets, im, None)?;
        conf = media(&pontos, &[5, 6, 11, 12, 13, 14]);
        if conf < 0.30 {
            pontos.clear();
        }
    }
    let mut opt = opt.clone();
    opt.face = opt.face.or_else(|| rosto(&pontos));
    let mut o = pf_vision::pixelize(&im2, &opt)?;
    let (g, c) = (o.report["origem"].clone(), o.report["celula"].clone());
    let n = |v: &serde_json::Value, i: usize| v[i].as_f64().unwrap_or(if i < 2 { 1.0 } else { 0.0 }) as f32;
    let pts: Vec<(String, f32, f32, f32)> = if g.is_array() && c.is_array() {
        pontos.iter().map(|p| (p.nome.to_string(), (p.x - n(&g, 0)) / n(&c, 0).max(0.1), (p.y - n(&g, 1)) / n(&c, 1).max(0.1), p.confianca)).collect()
    } else {
        vec![]
    };
    o.report["redes"] = serde_json::json!({"mascara": !arte && !recortada && opt.mask.is_none() && tem_mascara(assets), "pose": !pts.is_empty(), "confianca_da_pose": conf});
    Ok((o, pts))
}
