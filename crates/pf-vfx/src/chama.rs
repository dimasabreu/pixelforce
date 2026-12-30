//! Chama viva. Cada faixa de cor é uma silhueta de fogo própria (bojo + línguas), aninhada
//! na anterior e com o fundo mais alto; por isso as faixas comprimem embaixo e esticam para
//! cima, sem gradiente nem anéis.
use crate::base::*;
use pf_core::{Sprite, N4};

/// Uma faixa de cor: tom semântico, raio do bojo, altura do fundo, e escala das línguas.
#[derive(Clone, Copy)]
struct Faixa {
    k: u8,
    bojo: f32,
    fundo: f32,
    larg: f32,
    alt: f32,
}

const FAIXAS: [Faixa; 5] = [
    Faixa { k: 1, bojo: 1.00, fundo: 0.00, larg: 1.00, alt: 1.00 },
    Faixa { k: 2, bojo: 0.84, fundo: 0.05, larg: 0.72, alt: 0.95 },
    Faixa { k: 3, bojo: 0.73, fundo: 0.11, larg: 0.52, alt: 0.89 },
    Faixa { k: 4, bojo: 0.63, fundo: 0.15, larg: 0.36, alt: 0.68 },
    Faixa { k: 5, bojo: 0.45, fundo: 0.25, larg: 0.15, alt: 0.42 },
];

struct Lingua {
    x: f32,
    larg: f32,
    /// Altura onde nasce e altura da ponta neste instante.
    h0: f32,
    h: f32,
    /// Fase própria e quanto a ponta solta já viajou (`None`: ainda presa).
    ph: f32,
    solta: Option<f32>,
}

/// `alto` estica as línguas (1 = chama parada; o projétil usa mais para virar cauda).
#[allow(clippy::too_many_arguments)]
pub fn chama(out: &mut Sprite, ramp: &[u8], cx: f32, cy: f32, raio: f32, fase: f32, seed: u32, alto: f32) {
    acender(out, ramp, [cx, cy], raio, fase, seed, alto, [0.0, -1.0], [1.0, 0.0]);
}

/// A chama com as línguas para o lado de `rumo`: a cauda da bola de fogo.
#[allow(clippy::too_many_arguments)]
pub fn chama_para(out: &mut Sprite, ramp: &[u8], cx: f32, cy: f32, raio: f32, fase: f32, seed: u32, alto: f32, rumo: [f32; 2]) {
    let l = rumo[0].hypot(rumo[1]).max(1e-3);
    let reto = |v: f32| if v.abs() < 1e-4 { 0.0 } else if v.abs() > 1.0 - 1e-6 { v.signum() } else { v };
    let u = [reto(rumo[0] / l), reto(rumo[1] / l)];
    acender(out, ramp, [cx, cy], raio, fase, seed, alto, u, [u[1], -u[0]]);
}

/// `u`: para onde o fogo sobe; `v`: o lado direito dele.
#[allow(clippy::too_many_arguments)]
fn acender(out: &mut Sprite, ramp: &[u8], [cx, cy]: [f32; 2], raio: f32, fase: f32, seed: u32, alto: f32, u: [f32; 2], v: [f32; 2]) {
    if ramp.is_empty() || !(raio > 0.0) || !cx.is_finite() || !cy.is_finite() || !fase.is_finite() {
        return;
    }
    // (lado, altura) na chama ↔ ponto no papel.
    let em = |x: f32, alt: f32| [cx + u[0] * alt + v[0] * x, cy + u[1] * alt + v[1] * x];
    let de = |px: f32, py: f32| { let d = [px - cx, py - cy]; (d[0] * v[0] + d[1] * v[1], d[0] * u[0] + d[1] * u[1]) };
    let em_pe = u == [0.0, -1.0];
    let r = raio.max(1.5);
    let t = fr(fase);
    let (w, h) = (out.w as i32, out.h as i32);
    let ph0 = sorte(seed, 1);
    let lado0 = if sorte(seed, 2) < 0.5 { -1.0 } else { 1.0 };

    // Ondulação em S que viaja para cima: cresce com a altura, zero na base.
    let dobra = |alt: f32, ph: f32| -> f32 {
        let g = suave((alt / r - 0.6) / 1.5);
        r * (0.36 * g * onda(alt / (2.1 * r * alto) - t + ph) + 0.05 * onda(alt / (1.1 * r) - t + ph + 0.3))
    };

    // Língua: cresce, a ponta se solta e ela recomeça mais baixa (dente de serra).
    let mut linguas = vec![];
    let ciclo = fr(t + ph0);
    linguas.push(Lingua { x: 0.0, larg: 0.84 * r, h0: 0.95 * r, h: r * alto * lerp(2.45, 3.0, suave(ciclo * 1.15)), ph: ph0, solta: Some(ciclo) });
    let n = if r < 5.0 { 1 } else if r < 9.0 { 2 } else if r < 18.0 { 3 } else { 5 };
    for j in 0..n {
        let lado = if j % 2 == 0 { lado0 } else { -lado0 };
        let x = lado * (0.40 + 0.22 * fr(j as f32 * 0.618 + sorte(seed, 10 + j) * 0.4));
        let c = fr(t + (j as f32 + 0.35) / n as f32 + ph0);
        let topo = alto * (lerp(2.5, 1.8, x.abs() * 1.3) + 0.12 * sorte2(seed, 20 + j));
        linguas.push(Lingua {
            x: x * r,
            larg: (if r < 14.0 { 0.33 } else { 0.40 } + 0.06 * sorte(seed, 30 + j)) * r,
            h0: 0.75 * r,
            h: r * lerp(1.25, topo, suave(c * 1.2)),
            ph: ph0 + 0.21 * (j + 1) as f32,
            solta: Some(c),
        });
    }

    let faixas: Vec<Faixa> = FAIXAS.iter().copied().filter(|f| if r < 4.5 { f.k % 2 == 1 } else { r >= 7.0 || f.k != 3 }).collect();
    let mut niv = vec![0u8; out.px.len()];
    // Os trechos que a chama cobre numa altura: (de, até, tom, vira fio de 1 px em vez de sumir).
    let trechos = |alt: f32| -> Vec<(f32, f32, u8, bool)> {
        let mut o = vec![];
        for f in &faixas {
            let kf = f.k as f32;
            // Borda viva: cada faixa ondula no próprio passo, e cada lado também.
            let am = 0.075 * r * suave(alt / r + 0.2);
            let el = am * onda(alt / (0.95 * r) - t + 0.37 * kf + ph0);
            let er = am * onda(alt / (1.15 * r) - t + 0.61 * kf + ph0 * 1.7 + 0.4);
            let rb = f.bojo * r;
            let cb = (f.fundo + f.bojo) * r;
            let v = (alt - cb) / rb;
            if v.abs() < 1.0 {
                let ombro = if v > 0.0 { 1.0 - 0.30 * v } else { 1.0 };
                let m = rb * (1.0 - v * v).sqrt() * ombro;
                let d = dobra(alt, ph0);
                o.push((d - m + el, d + m + er, f.k, false));
            }
            for l in &linguas {
                let topo = l.h0 + (l.h - l.h0) * f.alt;
                let u = (alt - l.h0) / (topo - l.h0);
                if !(0.0..1.0).contains(&u) {
                    continue;
                }
                // Inclinada, a língua afinaria na perpendicular; compensa pela inclinação.
                let forca = if l.x == 0.0 { 1.0 } else { 0.55 };
                let incl = (dobra(alt + 1.0, l.ph) - dobra(alt - 1.0, l.ph)) * 0.5 * forca;
                let m = l.larg * f.larg * (1.0 - u).powf(if l.x == 0.0 { 1.25 } else { 0.85 }) * (1.0 + incl * incl).sqrt();
                if l.x != 0.0 && f.k >= 4 && m < 0.07 * r {
                    continue; // fiapo claro dentro do corpo vira risco solto
                }
                // Línguas internas nascem mais perto do centro; senão sobra um degrau reto.
                let puxa = l.x * lerp(1.0, f.bojo, 0.9) * (1.0 - 0.35 * suave(u));
                let c = puxa + dobra(alt, l.ph) * forca;
                o.push((c - m + el * 0.6, c + m + er * 0.6, f.k, f.k <= 2));
            }
        }
        o
    };
    // Pixel entra se o centro está dentro; a ponta nunca some por arredondamento.
    let nivel = |l: &[(f32, f32, u8, bool)], x: f32| l.iter().filter(|q| (x >= q.0 && x <= q.1) || (q.3 && q.1 - q.0 < 1.0 && (x - (q.0 + q.1) * 0.5).abs() <= 0.5)).map(|q| q.2).max().unwrap_or(0);
    let topo = 3.4 * r * alto;
    // Caixa da chama no papel.
    let cantos = [em(-2.2 * r, -1.0), em(2.2 * r, -1.0), em(-2.2 * r, topo), em(2.2 * r, topo)];
    let ponta = |k: usize, f: fn(f32, f32) -> f32, i: f32| cantos.iter().map(|p| p[k]).fold(i, f);
    let (x0, x1) = ((ponta(0, f32::min, f32::MAX).floor() as i32).max(0), (ponta(0, f32::max, f32::MIN).ceil() as i32).min(w));
    let (y0, y1) = ((ponta(1, f32::min, f32::MAX).floor() as i32).max(0), (ponta(1, f32::max, f32::MIN).ceil() as i32).min(h));
    // Deitada, a altura muda de pixel em pixel: uma tabela de quartos de pixel evita refazer as contas.
    const Q: f32 = 4.0;
    let tabela: Vec<Vec<(f32, f32, u8, bool)>> = if em_pe { vec![] } else { (0..((topo + 2.0) * Q) as i32).map(|k| trechos(k as f32 / Q - 1.0)).collect() };
    for iy in y0..y1 {
        let linha = if em_pe { trechos(cy - (iy as f32 + 0.5)) } else { vec![] };
        for ix in x0..x1 {
            let (x, alt) = de(ix as f32 + 0.5, iy as f32 + 0.5);
            let l = if em_pe { Some(&linha) } else { tabela.get(((alt + 1.0) * Q).round().max(0.0) as usize) };
            niv[(iy * w + ix) as usize] = l.map_or(0, |l| nivel(l, x));
        }
    }

    // Salto máximo de tom entre vizinhos: evita branco colado no fundo, mas deixa pular
    // faixas (contorno irregular, nunca cebola).
    let salto = if r < 7.0 { 3 } else { 2 };
    for _ in 0..5 {
        let mut mudou = false;
        for y in y0..y1 {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if niv[i] == 0 {
                    continue;
                }
                let mut m = 9;
                for (dx, dy) in N4 {
                    let (nx, ny) = (x + dx, y + dy);
                    m = m.min(if nx < 0 || ny < 0 || nx >= w || ny >= h { niv[i] } else { niv[(ny * w + nx) as usize] });
                }
                if niv[i] > m + salto {
                    niv[i] = m + salto;
                    mudou = true;
                }
            }
        }
        if !mudou {
            break;
        }
    }

    let mut corpo = Sprite::new(out.w, out.h);
    for (p, &k) in corpo.px.iter_mut().zip(&niv) {
        if k > 0 {
            *p = tom(ramp, k as usize, 6);
        }
    }
    limpar(&mut corpo, if r < 6.0 { 2 } else { (r * r / 32.0).clamp(3.0, 28.0) as u32 });

    // Pontas que se soltaram: carimbos desenhados à mão que sobem, encolhem e esfriam.
    // Dígitos = tom semântico; espaço = vazio.
    const SOLTAS: [&[&str]; 4] = [&[" 2", "23", "33", "2 "], &[" 1", "22", "2 "], &["1", "1"], &["0"]];
    for l in &linguas {
        let Some(c) = l.solta else { continue };
        let q = c / 0.66;
        if q >= 1.0 {
            continue;
        }
        let topo = if l.x == 0.0 { 2.95 * r * alto } else { l.h.max(1.9 * r * alto) };
        let alt = topo + r * lerp(0.0, 0.65, q);
        let x = l.x * 0.7 + dobra(alt, l.ph) * if l.x == 0.0 { 1.0 } else { 0.55 };
        let est = ((q * 4.0) as usize).min(3).max(if r < 6.0 { 2 } else if l.x != 0.0 && r < 14.0 { 1 } else { 0 });
        let car = SOLTAS[est];
        let mut m = Sprite::new(car[0].len(), car.len());
        for (yy, lin) in car.iter().enumerate() {
            for (xx, ch) in lin.bytes().enumerate() {
                if ch != b' ' {
                    m.set(xx as i32, yy as i32, tom(ramp, (ch - b'0') as usize, 6));
                }
            }
        }
        if r >= 16.0 {
            m = m.scale2x();
        }
        if dobra(alt + 0.4 * r, l.ph) < dobra(alt, l.ph) {
            m = m.flip_h();
        }
        let [px, py] = em(x, alt);
        corpo.blit_under(&m, (px - m.w as f32 * 0.5).round() as i32, (py - m.h as f32 * 0.5).round() as i32);
    }

    // Halo: mancha chapada e arredondada que não segue as línguas. Vai para trás do que já
    // está em `out`, como na referência (a mão fica na frente do brilho).
    if r >= 4.0 {
        let mut halo = Sprite::new(out.w, out.h);
        let hr = r * if r < 7.0 { 1.24 } else { 1.34 };
        let [hx, hy] = em(0.0, 1.02 * r);
        // Em pé basta a caixa justa; deitado, o mesmo tamanho para todo lado.
        let (cima, baixo, lados) = if em_pe { (1.7 * hr, 1.3 * hr, 1.4 * hr) } else { (1.7 * hr, 1.7 * hr, 1.7 * hr) };
        for iy in ((hy - cima).floor() as i32).max(0)..((hy + baixo).ceil() as i32).min(h) {
            for ix in ((hx - lados).floor() as i32).max(0)..((hx + lados).ceil() as i32).min(w) {
                let (dx, alt) = de(ix as f32 + 0.5, iy as f32 + 0.5);
                let dy = 1.02 * r - alt;
                let a = dy.atan2(dx) / TAU;
                let cima = (-dy / hr).max(0.0);
                let rr = hr * (1.0 + 0.035 * onda(2.0 * a + t + ph0) + 0.035 * onda(3.0 * a - t + ph0 * 2.0) + 0.02 * onda(7.0 * a + t));
                // Gota larga e baixa: a língua principal tem de sair dela.
                let ex = dx * (1.0 + 0.16 * cima);
                let ey = if dy < 0.0 { dy * 1.2 / alto } else { dy * 1.05 };
                // Um chifre de brilho do lado oposto à língua, como na referência.
                let hc = (-dy - 0.55 * hr) / (0.62 * hr * alto);
                let chifre = (0.0..1.0).contains(&hc) && (dx - lado0 * hr * (0.42 - 0.10 * hc) - dobra(1.4 * r + hc * r, ph0 + 0.5) * 0.5).abs() < 0.26 * hr * (1.0 - hc).powf(1.2);
                if ex * ex + ey * ey < rr * rr || chifre {
                    halo.set(ix, iy, tom(ramp, 0, 6));
                }
            }
        }
        limpar(&mut halo, 3);
        out.blit_under(&halo, 0, 0);
    }
    out.blit(&corpo, 0, 0);

    // Faíscas: nascem na lateral do bojo, sobem em zigue-zague e apagam.
    let nf = if r < 5.0 { 1 } else if r < 14.0 { 2 } else { 4 };
    for j in 0..nf {
        let p = fr(t + (j as f32 + 0.5 * sorte(seed, 40 + j)) / nf as f32);
        if p > 0.86 {
            continue;
        }
        let lado = if j % 2 == 0 { -lado0 } else { lado0 };
        let alt = r * lerp(1.3, 3.05, p) * alto;
        let x = lado * r * lerp(0.95, 0.45, p) + 0.14 * r * onda(p * 1.5 + sorte(seed, 50 + j));
        let c = tom(ramp, if p < 0.35 { 3 } else if p < 0.65 { 1 } else { 0 }, 6);
        let [px, py] = em(x, alt);
        let (ix, iy) = (px.floor() as i32, py.floor() as i32);
        let g = if r >= 14.0 && p < 0.5 { 2 } else { 1 };
        for yy in 0..g {
            for xx in 0..g {
                if !corpo.opaque(ix + xx, iy + yy) {
                    out.set(ix + xx, iy + yy, c);
                }
            }
        }
    }
}
