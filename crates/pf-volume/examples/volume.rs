//! volume modelo.json saida.png acoes [giros] [pitch] [az] [el] [k] : uma linha por ação e direção.
use pf_core::{io, Sprite};
use pf_motion::Library;
use pf_volume::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let m = Modelo::load(a[0].as_ref()).unwrap_or_else(|e| panic!("{e}"));
    let lib = Library::load("assets".as_ref()).unwrap();
    let num = |i: usize, d: f32| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    let giros: Vec<f32> = a.get(3).map(|s| s.split(',').filter_map(|v| v.parse().ok()).collect()).unwrap_or(vec![0.0]);
    let o = VolOpt { luz: Luz { az: num(5, -40.0), el: num(6, 50.0) }, pitch: num(4, 20.0), ..Default::default() };
    let t = std::time::Instant::now();
    let mut linhas = vec![];
    let mut pal = Default::default();
    for ac in a[2].split(',') {
        let so1 = ac.ends_with('!');
        let clip = lib.get(ac.trim_end_matches('!'), &Default::default()).unwrap();
        let (an, p) = animar(&m, &clip, &giros, &o).unwrap();
        pal = p;
        for (g, x) in giros.iter().zip(&an) {
            io::save_gif(a[1].replace(".png", &format!("_{}_{}.gif", x.name, g)), x, &pal, 4, Some([27, 26, 25])).unwrap();
        }
        if so1 {
            let (w, h) = an.iter().fold((0, 0), |q, x| (q.0 + x.frames[0].sprite.w + 4, q.1.max(x.frames[0].sprite.h)));
            let mut l = Sprite::new(w, h);
            let mut x0 = 0;
            for x in &an { let f = &x.frames[0].sprite; l.blit(f, x0, (h - f.h) as i32); x0 += f.w as i32 + 4; }
            linhas.push(l);
        } else {
            for x in &an {
                let (w, h) = (x.frames[0].sprite.w, x.frames[0].sprite.h);
                let mut l = Sprite::new((w + 3) * x.frames.len(), h);
                for (k, f) in x.frames.iter().enumerate() { l.blit(&f.sprite, (k * (w + 3)) as i32, 0); }
                linhas.push(l);
            }
        }
    }
    println!("tempo {:?}", t.elapsed());
    let w = linhas.iter().map(|l| l.w).max().unwrap();
    let h: usize = linhas.iter().map(|l| l.h + 3).sum();
    let mut s = Sprite::new(w, h);
    let mut y = 0;
    for l in &linhas { s.blit(l, 0, y); y += l.h as i32 + 3; }
    let k = num(7, ((1900 / w).clamp(1, 6)) as f32) as usize;
    io::save_preview(&a[1], &s, &pal, k, Some([27, 26, 25])).unwrap();
    println!("{}x{} k{k}", s.w, s.h);
}
