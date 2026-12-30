//! entender imagem saida.png : mostra a máscara final e o esqueleto achado.
use pf_core::io;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut im = io::load_rgba(&a[0]).unwrap();
    let t = std::time::Instant::now();
    let e = pf_neural::entender("assets".as_ref(), &im).unwrap();
    println!("{:?} pose {:.2}", t.elapsed(), e.confianca_da_pose);
    let mut rec = im.clone();
    for (i, &on) in e.mascara.iter().enumerate() {
        if !on { rec.px[i][3] = 0; for c in 0..3 { im.px[i][c] /= 4; } im.px[i][2] = im.px[i][2].saturating_add(70); }
    }
    let r = (im.h / 150).max(2) as i32;
    for q in &e.pontos { for dy in -r..=r { for dx in -r..=r { let (x, y) = (q.x as i32 + dx, q.y as i32 + dy); if dx*dx+dy*dy <= r*r && x >= 0 && y >= 0 && (x as usize) < im.w && (y as usize) < im.h { im.px[y as usize * im.w + x as usize] = if q.nome.ends_with("esq") { [60, 255, 90, 255] } else { [255, 70, 70, 255] }; } } } }
    io::save_rgba(&a[1], &im).unwrap();
    io::save_rgba(a[1].replace(".png", "_rec.png"), &rec).unwrap();
}
