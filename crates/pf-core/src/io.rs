//! Entrada e saída. PNG de sprite é sempre indexado (PNG-8) com transparência binária.

use crate::color::Rgb;
use crate::palette::Palette;
use crate::sprite::{Anim, Sprite};
use std::fs::{create_dir_all, File};
use std::io::{BufReader, BufWriter, Write};
use std::path::Path;

pub type Res<T> = Result<T, String>;

/// Imagem RGBA de entrada (única etapa em que RGB livre existe).
#[derive(Clone, Debug)]
pub struct Rgba {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[u8; 4]>,
}

impl Rgba {
    pub fn new(w: usize, h: usize) -> Self {
        Rgba { w, h, px: vec![[0; 4]; w * h] }
    }
    #[inline]
    pub fn at(&self, x: usize, y: usize) -> [u8; 4] {
        self.px[y * self.w + x]
    }
    #[inline]
    pub fn rgb(&self, x: usize, y: usize) -> Rgb {
        let p = self.px[y * self.w + x];
        [p[0], p[1], p[2]]
    }
}

fn ctx<E: std::fmt::Display>(p: &Path) -> impl Fn(E) -> String + '_ {
    move |e| format!("{}: {e}", p.display())
}

fn parent(p: &Path) -> Res<()> {
    if let Some(d) = p.parent() {
        create_dir_all(d).map_err(ctx(p))?;
    }
    Ok(())
}

pub fn load_rgba(path: impl AsRef<Path>) -> Res<Rgba> {
    let p = path.as_ref();
    let im = image::ImageReader::open(p).map_err(ctx(p))?.with_guessed_format().map_err(ctx(p))?.decode().map_err(ctx(p))?.to_rgba8();
    let (w, h) = im.dimensions();
    Ok(Rgba { w: w as usize, h: h as usize, px: im.pixels().map(|p| p.0).collect() })
}

/// Imagem que já está na memória (textura dentro de um modelo 3D).
pub fn decodificar(b: &[u8]) -> Res<Rgba> {
    let im = image::load_from_memory(b).map_err(|e| format!("imagem embutida: {e}"))?.to_rgba8();
    let (w, h) = im.dimensions();
    Ok(Rgba { w: w as usize, h: h as usize, px: im.pixels().map(|p| p.0).collect() })
}

pub fn save_rgba(path: impl AsRef<Path>, im: &Rgba) -> Res<()> {
    let p = path.as_ref();
    parent(p)?;
    std::fs::write(p, encode_rgba(im)?).map_err(ctx(p))
}

/// Codifica PNG de 32 bits em memória.
pub fn encode_rgba(im: &Rgba) -> Res<Vec<u8>> {
    let mut out = vec![];
    {
        let mut e = png::Encoder::new(&mut out, im.w as u32, im.h as u32);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        let mut w = e.write_header().map_err(|e| e.to_string())?;
        w.write_image_data(&im.px.concat()).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// Codifica PNG-8 em memória.
pub fn encode_indexed(s: &Sprite, pal: &Palette) -> Res<Vec<u8>> {
    let mut out = vec![];
    {
        let mut e = png::Encoder::new(&mut out, s.w as u32, s.h as u32);
        e.set_color(png::ColorType::Indexed);
        e.set_depth(png::BitDepth::Eight);
        e.set_palette(pal.colors.concat());
        e.set_trns(vec![0u8]); // só o índice 0 é transparente; o resto é 100% opaco
        let mut w = e.write_header().map_err(|e| e.to_string())?;
        w.write_image_data(&s.px).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

pub fn save_png(path: impl AsRef<Path>, s: &Sprite, pal: &Palette) -> Res<()> {
    let p = path.as_ref();
    parent(p)?;
    std::fs::write(p, encode_indexed(s, pal)?).map_err(ctx(p))
}

/// Lê um PNG-8 gravado pela ferramenta, devolvendo os índices originais e a paleta.
/// Rampas não cabem no PNG: são remontadas, ou lidas do `.json` ao lado, se existir.
pub fn load_png(path: impl AsRef<Path>) -> Res<(Sprite, Palette)> {
    let p = path.as_ref();
    let mut d = png::Decoder::new(BufReader::new(File::open(p).map_err(ctx(p))?));
    d.set_transformations(png::Transformations::IDENTITY);
    let mut r = d.read_info().map_err(ctx(p))?;
    let info = r.info();
    if info.color_type != png::ColorType::Indexed || info.bit_depth != png::BitDepth::Eight {
        return Err(format!("{}: nao e PNG indexado de 8 bits; passe antes por `pixelize`", p.display()));
    }
    let plte = info.palette.as_ref().ok_or("PNG sem paleta")?.to_vec();
    if info.trns.as_ref().is_some_and(|t| t.iter().any(|&a| a != 0 && a != 255)) {
        return Err(format!("{}: tem transparencia parcial", p.display()));
    }
    let (w, h) = (info.width as usize, info.height as usize);
    let mut buf = vec![0; r.output_buffer_size().ok_or("PNG grande demais")?];
    r.next_frame(&mut buf).map_err(ctx(p))?;
    let mut pal = Palette { colors: plte.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect(), ramps: vec![] };
    let side = p.with_extension("json");
    let from_side = std::fs::read_to_string(&side).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()).and_then(|v| Palette::from_json(v.get("palette").unwrap_or(&v)).ok());
    match from_side {
        Some(q) if q.colors == pal.colors => pal = q,
        _ => pal.build_ramps(),
    }
    buf.truncate(w * h);
    Ok((Sprite { w, h, px: buf }, pal))
}

/// Pré-visualização ampliada (repetição de pixels), com fundo opcional.
pub fn save_preview(path: impl AsRef<Path>, s: &Sprite, pal: &Palette, k: usize, bg: Option<Rgb>) -> Res<()> {
    let big = s.scale_int(k);
    match bg {
        None => save_png(path, &big, pal),
        Some(b) => {
            let mut im = Rgba::new(big.w, big.h);
            for (o, &i) in im.px.iter_mut().zip(&big.px) {
                let c = if i == 0 { b } else { pal.rgb(i) };
                *o = [c[0], c[1], c[2], 255];
            }
            save_rgba(path, &im)
        }
    }
}

/// GIF animado em escala inteira, com a mesma paleta fechada.
pub fn save_gif(path: impl AsRef<Path>, a: &Anim, pal: &Palette, k: usize, bg: Option<Rgb>) -> Res<()> {
    let p = path.as_ref();
    parent(p)?;
    let f0 = a.frames.first().ok_or("animacao sem quadros")?;
    let (w, h) = ((f0.sprite.w * k) as u16, (f0.sprite.h * k) as u16);
    let mut table = pal.colors.clone();
    if let Some(b) = bg {
        table[0] = b;
    }
    let mut e = gif::Encoder::new(BufWriter::new(File::create(p).map_err(ctx(p))?), w, h, &table.concat()).map_err(ctx(p))?;
    e.set_repeat(gif::Repeat::Infinite).map_err(ctx(p))?;
    let mut acc = 0.0f32; // distribui o arredondamento para centésimos de segundo
    for (i, f) in a.frames.iter().enumerate() {
        acc += f.ms as f32 / 10.0;
        // Sem loop: segura o último quadro para dar para ver o fim do golpe.
        let hold = if !a.looped && i + 1 == a.frames.len() { 45.0 } else { 0.0 };
        let cs = (acc.round() + hold).max(2.0);
        acc -= acc.round();
        let mut g = gif::Frame { width: w, height: h, delay: cs as u16, buffer: f.sprite.scale_int(k).px.into(), ..Default::default() };
        if bg.is_none() {
            g.transparent = Some(0);
        }
        g.dispose = gif::DisposalMethod::Background;
        e.write_frame(&g).map_err(ctx(p))?;
    }
    Ok(())
}

/// Quatro casas bastam: tira o ruído de f32 virando f64 (34.4 em vez de 34.400001525878906).
pub fn arredondar(v: &mut serde_json::Value) {
    match v {
        serde_json::Value::Number(n) if n.is_f64() => {
            if let Some(m) = n.as_f64().and_then(|x| serde_json::Number::from_f64((x * 1e4).round() / 1e4)) {
                *n = m;
            }
        }
        serde_json::Value::Array(a) => a.iter_mut().for_each(arredondar),
        serde_json::Value::Object(o) => o.values_mut().for_each(arredondar),
        _ => {}
    }
}

pub fn write_json(path: impl AsRef<Path>, v: &serde_json::Value) -> Res<()> {
    let p = path.as_ref();
    let mut v = v.clone();
    arredondar(&mut v);
    let v = &v;
    parent(p)?;
    let mut f = BufWriter::new(File::create(p).map_err(ctx(p))?);
    serde_json::to_writer_pretty(&mut f, v).map_err(ctx(p))?;
    f.write_all(b"\n").and_then(|_| f.flush()).map_err(ctx(p))
}

pub fn read_json(path: impl AsRef<Path>) -> Res<serde_json::Value> {
    let p = path.as_ref();
    serde_json::from_str(&std::fs::read_to_string(p).map_err(ctx(p))?).map_err(ctx(p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprite::Frame;

    #[test]
    fn json_sem_ruido_de_f32() {
        let mut v = serde_json::json!({"a": [34.4f32, 7, "x"], "b": {"c": 0.12345678}});
        arredondar(&mut v);
        assert_eq!(v.to_string(), r#"{"a":[34.4,7,"x"],"b":{"c":0.1235}}"#);
    }

    #[test]
    fn png_indexado_ida_e_volta() {
        let pal = Palette::from_colors(&[[10, 10, 20], [200, 80, 40], [250, 240, 220]]);
        let mut s = Sprite::new(7, 5);
        for i in 0..35 {
            s.px[i] = (i % 4) as u8;
        }
        let d = std::env::temp_dir().join(format!("pf_core_{}", std::process::id()));
        let f = d.join("a.png");
        save_png(&f, &s, &pal).unwrap();
        let (t, q) = load_png(&f).unwrap();
        assert_eq!(t, s);
        assert_eq!(q.colors, pal.colors);
        let a = Anim { name: "t".into(), frames: vec![Frame { sprite: s, ms: 95 }; 3], looped: true, events: vec![], pivot: (3, 4), speed_px_s: 0.0, source: String::new() };
        save_gif(d.join("a.gif"), &a, &pal, 3, None).unwrap();
        let im = load_rgba(d.join("a.gif")).unwrap();
        assert_eq!((im.w, im.h), (21, 15));
        std::fs::remove_dir_all(d).unwrap();
    }
}
