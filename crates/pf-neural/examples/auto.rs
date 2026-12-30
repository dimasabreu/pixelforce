//! auto imagem pasta [altura] [cores] acao1,acao2 : tudo automático, da imagem à animação.
use pf_core::{io, Sprite};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let im = io::load_rgba(&a[0]).unwrap();
    let assets = std::path::Path::new("assets");
    std::fs::create_dir_all(&a[1]).unwrap();
    let mut o = pf_vision::PixelizeOpt { height: a.get(2).and_then(|v| v.parse().ok()), ..Default::default() };
    if let Some(c) = a.get(3).and_then(|v| v.parse().ok()) { o.colors = c }
    let t = std::time::Instant::now();
    let (p, pts) = pf_neural::converter(assets, &im, &o).unwrap();
    println!("{} | {:?}", p.report, t.elapsed());
    let mut pal = p.palette.clone();
    let rig = if pts.is_empty() { pf_rig::auto_rig(&p.sprite, &pal) } else { pf_rig::rig_da_pose(&p.sprite, &pal, &pts) };
    let k = (900 / p.sprite.h).max(1);
    io::save_png(format!("{}/sprite.png", a[1]), &p.sprite, &pal).unwrap();
    io::save_rgba(format!("{}/rig.png", a[1]), &pf_rig::overlay(&p.sprite, &pal, &rig, k)).unwrap();
    rig.save(format!("{}/rig.json", a[1]).as_ref()).unwrap();
    let lib = pf_motion::Library::load(assets).unwrap();
    for act in a.get(4).map(|s| s.as_str()).unwrap_or("walk").split(',') {
        let act = pf_rig::resolve_action(&rig, &lib, act);
        let clip = lib.get(&act, &Default::default()).unwrap();
        let an = pf_rig::animate(&p.sprite, &mut pal, &rig, &clip, &Default::default()).unwrap();
        let (w, h) = (an.frames[0].sprite.w, an.frames[0].sprite.h);
        let mut strip = Sprite::new((w + 2) * an.frames.len(), h);
        for (k, f) in an.frames.iter().enumerate() { strip.blit(&f.sprite, (k * (w + 2)) as i32, 0) }
        io::save_preview(format!("{}/{act}.png", a[1]), &strip, &pal, (1900 / strip.w).clamp(1, 6), Some([27, 26, 25])).unwrap();
    }
    println!("total {:?}", t.elapsed());
}
