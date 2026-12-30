//! cargo run -p pf-vision --example ver -- entrada.png saida.png [altura] [cores] [cena] [dither]
use pf_core::{io, Dither};
use pf_vision::{analyze, pixelize, PixelizeOpt};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let im = io::load_rgba(&a[1]).unwrap();
    let t = std::time::Instant::now();
    if a.len() < 4 {
        println!("{}", serde_json::to_string_pretty(&analyze(&im)).unwrap());
    }
    let mut o = PixelizeOpt { height: a.get(3).and_then(|v| v.parse().ok()), ..Default::default() };
    if let Some(c) = a.get(4).and_then(|v| v.parse().ok()) { o.colors = c }
    if a.get(5).is_some_and(|v| v == "cena") { o.subject = false; o.simplify = 0.0; o.crop = Some([0.0, 0.0, 0.988, 1.0]) }
    if let Some(v) = std::env::var("SIMP").ok().and_then(|v| v.parse().ok()) { o.simplify = v }
    if let Some(v) = std::env::var("HUE").ok().and_then(|v| v.parse().ok()) { o.hue_shift = v }
    if let Some(d) = a.get(6) { o.dither = Dither::parse(d).unwrap() }
    if let Some(v) = std::env::var("SAT").ok().and_then(|v| v.parse().ok()) { o.saturation = v }
    if let Ok(v) = std::env::var("PAL") { o.palette = Some(pf_core::Palette::from_json(&io::read_json(v).unwrap()).unwrap()) }
    let p = pixelize(&im, &o).unwrap();
    println!("{} | {:?}", p.report, t.elapsed());
    for r in &p.palette.ramps { println!("  {} {:?} {}", r.name, r.idx, r.idx.iter().map(|&i| pf_core::color::hex(p.palette.rgb(i))).collect::<Vec<_>>().join(" ")); }
    io::save_png(&a[2], &p.sprite, &p.palette).unwrap();
    io::write_json(std::path::Path::new(&a[2]).with_extension("json"), &serde_json::json!({"palette": p.palette.to_json(), "report": p.report})).unwrap();
    let k = (900 / p.sprite.h.max(p.sprite.w)).max(1);
    io::save_preview(a[2].replace(".png", "_prev.png"), &p.sprite, &p.palette, k, Some([27, 26, 25])).unwrap();
}
