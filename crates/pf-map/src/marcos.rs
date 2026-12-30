//! Construções em destaque na paisagem: pagode, castelo, cabana, moinho, torre, farol e templo.
//! Todas têm a luz no alto à esquerda e o pé em `base`; o tamanho é o da tela de 384×216.
use crate::arte::*;
use crate::cena::Ctx;
use crate::cores::Hora;
use pf_core::dither::hash;
use std::f32::consts::{FRAC_PI_2, TAU};

/// (nome, descrição).
pub const MARCOS: &[(&str, &str)] = &[
    ("pagode", "pagode de três telhados com janelas acesas"),
    ("castelo", "castelo de pedra com muro, portão, torres e bandeira"),
    ("cabana", "cabana de toras com fumaça na chaminé"),
    ("moinho", "moinho de vento com as pás girando"),
    ("torre", "torre de vigia em ruína, coberta de hera"),
    ("farol", "farol listrado com a lanterna acesa"),
    ("templo", "templo de colunas com frontão"),
    ("nenhum", "só a natureza"),
];

/// Desenha o marco pedido com o pé em (x, base). `neve`: telhado de cabana nevado.
pub fn desenhar(s: &mut Faixa, cx: &Ctx, seed: u32, x: f32, base: f32, fase: f32, neve: bool) {
    match cx.marco {
        "pagode" => pagode(s, cx, x, base),
        "castelo" => castelo(s, cx, seed, x, base, fase),
        "cabana" => cabana(s, cx, seed, x, base, fase, neve),
        "moinho" => moinho(s, cx, seed, x, base, fase),
        "torre" => ruina(s, cx, seed, x, base),
        "farol" => farol(s, cx, x, base),
        "templo" => templo(s, cx, seed, x, base),
        _ => {}
    }
}

fn acesa(cx: &Ctx) -> bool {
    cx.hora != Hora::Dia
}

/// Tom de pedra num cilindro ou parede iluminada pela esquerda, com fiadas de blocos de 4 px.
fn bloco(seed: u32, ix: i32, k: i32, t: i32) -> i32 {
    let fiada = k.div_euclid(4);
    let junta = (ix + 60 + fiada.rem_euclid(2) * 3).rem_euclid(6) == 0;
    let marca = (k.rem_euclid(4) == 3 && hash((ix + 60) / 3, fiada, seed) < 0.42) || (junta && hash(ix, fiada, seed ^ 5) < 0.5);
    t - marca as i32
}

/// Fresta de janela, acesa quando não é dia.
fn fresta(s: &mut Faixa, cx: &Ctx, x: i32, y: i32, alt: i32) {
    if acesa(cx) {
        ret(s, x, y, x + 2, y + alt, tom(&cx.c.luz, 1));
        ret(s, x + 1, y, x + 2, y + alt, tom(&cx.c.luz, 0));
    } else {
        ret(s, x, y, x + 2, y + alt, tom(&cx.c.rocha, 0));
    }
}

/// Torre redonda com coroa mais larga. `cone` = altura do telhado; 0 = ameias.
#[allow(clippy::too_many_arguments)]
fn torre(s: &mut Faixa, cx: &Ctx, seed: u32, x: f32, base: f32, alt: i32, m: i32, cone: i32) {
    let (rc, tl) = (&cx.c.rocha, &cx.c.telha);
    let (x, topo) = (x as i32, base as i32 - alt);
    let luz = |u: f32| if u < -0.72 { 3 } else if u < -0.12 { 4 } else if u < 0.30 { 3 } else if u < 0.70 { 2 } else { 1 };
    for k in 0..alt {
        let l = if k < 6 { m + 2 } else { m };
        for ix in -l..=l {
            let mut t = bloco(seed, ix, k, luz(ix as f32 / l as f32));
            // Sombra da coroa no fuste.
            if k == 6 || k == 7 {
                t = (t - 2).max(0);
            } else if k == 0 {
                t += 1;
            } else if k == 5 {
                t -= 1;
            }
            s.set(x + ix, topo + k, tom(rc, t));
        }
    }
    if cone == 0 {
        for ix in -(m + 2)..=m + 2 {
            if (ix + m + 2) % 5 < 3 {
                for k in 1..=4 {
                    let t = luz(ix as f32 / (m + 2) as f32) + (k == 4) as i32;
                    s.set(x + ix, topo - k, tom(rc, t));
                }
            }
        }
        return;
    }
    let beira = m + 4;
    for j in 0..cone {
        let l = beira as f32 * (j + 1) as f32 / cone as f32;
        for ix in (-l) as i32..=l as i32 {
            let u = ix as f32 / l.max(1.0);
            let mut t = if u < -0.15 { 3 } else if u < 0.28 { 2 } else if u < 0.66 { 1 } else { 0 };
            if (cone - j) % 4 == 0 && u.abs() < 0.9 {
                t -= 1;
            }
            s.set(x + ix, topo - cone + j, tom(tl, t));
        }
    }
    // Sombra do beiral.
    ret(s, x - m - 1, topo, x + m + 2, topo + 1, tom(rc, 1));
}

/// Flâmula que tremula na ponta de um mastro.
fn flamula(s: &mut Faixa, cx: &Ctx, x: i32, topo: i32, fase: f32) {
    let c = &cx.c;
    ret(s, x, topo - 11, x + 1, topo, tom(&c.casca, 2));
    for i in 0..9 {
        let y = topo - 11 + (((fase - i as f32 * 0.13) * TAU).sin() * (0.4 + i as f32 * 0.14)).round() as i32;
        let l = 5 - i / 2;
        ret(s, x + 1 + i, y, x + 2 + i, y + l, tom(&c.flor, if i % 4 == 3 { 2 } else { 3 }));
        s.set(x + 1 + i, y, tom(&c.flor, 4));
    }
}

/// Muro com ameias e passadiço.
#[allow(clippy::too_many_arguments)]
fn muro(s: &mut Faixa, cx: &Ctx, seed: u32, x0: i32, x1: i32, topo: i32, base: i32, claro: i32) {
    let rc = &cx.c.rocha;
    for y in topo - 4..base {
        for x in x0..x1 {
            let k = y - topo;
            if k < 0 && (x - x0) % 7 >= 4 {
                continue;
            }
            let t = match k {
                -4 => claro + 1,
                3 => claro - 2,
                _ => bloco(seed, x - x0, k + 40, claro),
            };
            s.set(x, y, tom(rc, t));
        }
    }
}

fn castelo(s: &mut Faixa, cx: &Ctx, sd: u32, x: f32, base: f32, fase: f32) {
    let (c, xi, b) = (&cx.c, x as i32, base as i32);
    // Atrás: a torre fina e a menagem quadrada.
    torre(s, cx, sd ^ 0xC1, x + 17.0, base - 58.0, 36, 5, 18);
    fresta(s, cx, xi + 16, b - 84, 5);
    muro(s, cx, sd ^ 0xC2, xi - 13, xi + 12, b - 70, b - 20, 3);
    muro(s, cx, sd ^ 0xC3, xi + 12, xi + 28, b - 70, b - 20, 1);
    for (dx, dy) in [(-7, 60), (2, 60), (-7, 46), (2, 46)] {
        fresta(s, cx, xi + dx, b - dy, 5);
    }
    fresta(s, cx, xi + 19, b - 54, 5);
    torre(s, cx, sd ^ 0xC4, x - 22.0, base - 24.0, 40, 6, 20);
    fresta(s, cx, xi - 23, b - 50, 5);
    // Muro da frente com o portão.
    muro(s, cx, sd ^ 0xC5, xi - 42, xi + 44, b - 27, b, 3);
    for x in xi + 14..xi + 44 {
        for y in b - 31..b {
            // O muro vira para a sombra depois do portão.
            let v = s.get(x, y);
            if let Some(k) = c.rocha.iter().position(|&q| q == v) {
                s.set(x, y, tom(&c.rocha, k as i32 - 1));
            }
        }
    }
    let gx = xi - 4;
    for y in 0..19i32 {
        let m = if y < 8 { ((64 - (8 - y) * (8 - y)) as f32).sqrt() as i32 } else { 8 };
        for ix in -m - 2..=m + 2 {
            let (px, py) = (gx + ix, b - 19 + y);
            let v = if ix.abs() > m || y == 0 {
                tom(&c.rocha, if ix < 0 { 4 } else { 2 })
            } else if ix.rem_euclid(4) == 0 || y % 5 == 4 {
                tom(&c.madeira, if y < 12 { 1 } else { 0 })
            } else if acesa(cx) && y > 4 {
                tom(&c.luz, (ix.abs() < 4 && y > 9) as i32)
            } else {
                tom(&c.rocha, 0)
            };
            s.set(px, py, v);
        }
    }
    torre(s, cx, sd ^ 0xC6, x - 42.0, base + 3.0, 56, 9, 24);
    torre(s, cx, sd ^ 0xC7, x + 44.0, base + 3.0, 46, 9, 0);
    for (dx, dy) in [(-44, 42), (-40, 26), (42, 34)] {
        fresta(s, cx, xi + dx, b - dy, 6);
    }
    flamula(s, cx, xi + 44, b - 46, fase);
    flamula(s, cx, xi + 17, b - 111, fase + 0.4);
}

fn cabana(s: &mut Faixa, cx: &Ctx, sd: u32, x: f32, base: f32, fase: f32, neve: bool) {
    let (md, ca, tl, nv) = (&cx.c.madeira, &cx.c.casca, &cx.c.telha, &cx.c.neve);
    let (x, b) = (x as i32, base as i32);
    let (alt, bico) = (17, 17);
    // Fumaça: três novelos que sobem, crescem e trocam de lugar entre si.
    for i in 0..3 {
        let t = (i as f32 + fase) / 3.0;
        let (px, py) = (x as f32 + 16.0 + t * 9.0 + (t * TAU).sin() * 2.0, (b - alt - bico - 10) as f32 - t * 26.0);
        let r = 1.4 + t * 3.4 * (1.0 - t * 0.35);
        if t < 0.92 {
            elipse(s, px, py, r, r * 0.8, tom(nv, 2));
            elipse(s, px - r * 0.3, py - r * 0.3, r * 0.55, r * 0.45, tom(nv, 3));
        }
    }
    // Chaminé de pedra.
    ret(s, x + 13, b - alt - bico - 8, x + 19, b - alt - 6, tom(&cx.c.rocha, 2));
    ret(s, x + 13, b - alt - bico - 8, x + 15, b - alt - 6, tom(&cx.c.rocha, 3));
    ret(s, x + 12, b - alt - bico - 9, x + 20, b - alt - bico - 7, tom(&cx.c.rocha, if neve { 4 } else { 1 }));
    // Parede do lado, na sombra, e a da frente, na luz: toras deitadas de 4 px.
    for y in b - alt..b {
        for ix in -20..28 {
            let k = (b - y - 1) % 4;
            let frente = ix < 2;
            let t = match k { 3 => 3, 2 | 1 => 2, _ => 0 } - if frente { 0 } else { 1 };
            // Ponta das toras no canto.
            let t = if (1..3).contains(&ix) { if k == 0 { 0 } else { 3 } } else { t };
            s.set(x + ix, y, tom(md, t));
        }
    }
    // Empena da frente.
    for j in 0..bico {
        let m = 11 * (j + 1) / bico;
        for ix in -m..=m {
            s.set(x - 9 + ix, b - alt - bico + j, tom(md, if (ix + 30) % 4 == 0 { 0 } else { 2 }));
        }
    }
    // Água do telhado que desce para a direita, em fiadas; a neve cobre o alto.
    let desce = bico + 3;
    for j in 0..desce {
        let t = j as f32 / desce as f32;
        let (a, e) = (lerp(-9.0, 5.0, t) as i32, lerp(20.0, 31.0, t) as i32);
        for ix in a..=e {
            let fim = 0.62 + 0.22 * zz(ix as f32 / 3.5, sd ^ 0xCA);
            let v = if neve && t < fim {
                tom(nv, if j < 2 || ix < a + 2 { 4 } else { 3 })
            } else if neve && t < fim + 0.09 {
                tom(nv, 1)
            } else {
                tom(tl, if j % 4 == 3 || (ix + j / 4 % 2 * 3) % 6 == 0 { 0 } else { 1 })
            };
            s.set(x + ix, b - alt - bico + j, v);
        }
    }
    // Beirais da empena: dois barrotes grossos.
    for j in 0..desce {
        let d = 11 * (j + 1) / bico;
        for w in 0..3 {
            let v = |claro: bool| if neve && w == 0 { tom(nv, 4) } else { tom(ca, if claro { 3 - w } else { 1 }) };
            s.set(x - 9 - d - 2 + w, b - alt - bico + j, v(true));
            s.set(x - 9 + d + w, b - alt - bico + j, v(false));
        }
    }
    // Porta na empena e janela de cruz na parede do lado.
    ret(s, x - 13, b - 12, x - 5, b, tom(md, 0));
    ret(s, x - 12, b - 11, x - 6, b, tom(ca, 1));
    ret(s, x - 12, b - 11, x - 10, b, tom(ca, 2));
    s.set(x - 7, b - 6, tom(&cx.c.luz, 1));
    let (a, d) = if acesa(cx) { (tom(&cx.c.luz, 1), tom(&cx.c.luz, 0)) } else { (tom(nv, 1), tom(nv, 0)) };
    for (wx, wy, l) in [(x + 11, b - 12, 7), (x - 11, b - alt - 6, 4)] {
        ret(s, wx - 1, wy - 1, wx + l + 1, wy + l, tom(ca, 3));
        ret(s, wx, wy, wx + l, wy + l - 1, a);
        ret(s, wx + l / 2 + 1, wy, wx + l, wy + l - 1, d);
        ret(s, wx + l / 2, wy, wx + l / 2 + 1, wy + l - 1, tom(md, 0));
        if l > 4 {
            ret(s, wx, wy + l / 2 - 1, wx + l, wy + l / 2, tom(md, 0));
        }
    }
}

fn moinho(s: &mut Faixa, cx: &Ctx, sd: u32, x: f32, base: f32, fase: f32) {
    let (nv, md, tl, ca) = (&cx.c.neve, &cx.c.madeira, &cx.c.telha, &cx.c.casca);
    let (xi, b) = (x as i32, base as i32);
    let alt = 54;
    for k in 0..alt {
        let m = lerp(9.0, 15.0, k as f32 / alt as f32);
        for ix in (-m) as i32..=m as i32 {
            let u = ix as f32 / m;
            let mut t = if u < -0.7 { 3 } else if u < 0.0 { 4 } else if u < 0.42 { 3 } else if u < 0.76 { 2 } else { 1 };
            // Reboco caído mostra a pedra.
            let falha = zz(ix as f32 / 4.0, sd ^ 0x31) + zz(k as f32 / 5.0, sd ^ 0x32) > 1.05;
            if k < 3 {
                t = (t - 2).max(0);
            }
            s.set(xi + ix, b - alt + k, if falha { tom(&cx.c.rocha, bloco(sd, ix, k, t - 1)) } else { tom(nv, t) });
        }
    }
    // Capuz de tábuas.
    for j in 0..15 {
        let m = 12.5 * ((j as f32 + 1.0) / 15.0).powf(0.62);
        for ix in (-m) as i32..=m as i32 {
            let u = ix as f32 / m;
            let t = if u < -0.2 { 3 } else if u < 0.25 { 2 } else if u < 0.65 { 1 } else { 0 };
            s.set(xi + ix, b - alt - 15 + j, tom(tl, t - (j % 4 == 3) as i32));
        }
    }
    ret(s, xi - 12, b - alt, xi + 13, b - alt + 1, tom(ca, 0));
    fresta(s, cx, xi + 3, b - 34, 5);
    fresta(s, cx, xi - 6, b - 26, 5);
    ret(s, xi - 5, b - 13, xi + 4, b, tom(md, 0));
    ret(s, xi - 4, b - 12, xi + 3, b, tom(ca, 1));
    ret(s, xi - 4, b - 12, xi - 2, b, tom(ca, 2));
    // Pás: um quarto de volta por loop, e o desenho se repete.
    let (hx, hy) = (x - 1.0, (b - alt - 4) as f32);
    for p in 0..4 {
        let a = fase * FRAC_PI_2 + 0.42 + p as f32 * FRAC_PI_2;
        let (sa, ca_) = a.sin_cos();
        // Pano entre a haste e a borda, com ripas a cada 5 px.
        for r in 16..72 {
            let r = r as f32 * 0.5;
            for l in 0..14 {
                let l = l as f32 * 0.5;
                let (px, py) = (hx + ca_ * r - sa * l, hy + sa * r + ca_ * l);
                let v = if l < 0.9 { tom(md, 1) } else if l > 6.0 || r > 35.0 || (r - 8.0).rem_euclid(6.0) < 0.9 { tom(md, 2) } else { tom(nv, if -sa * 0.8 - ca_ * 0.5 > 0.0 { 4 } else { 3 }) };
                s.set(px.round() as i32, py.round() as i32, v);
            }
        }
        linha(s, hx, hy, hx + ca_ * 9.0, hy + sa * 9.0, tom(md, 1));
    }
    elipse(s, hx, hy, 2.4, 2.4, tom(md, 0));
    elipse(s, hx - 0.5, hy - 0.5, 1.2, 1.2, tom(md, 3));
}

/// Torre de vigia sem telhado, com o topo comido e hera subindo.
fn ruina(s: &mut Faixa, cx: &Ctx, sd: u32, x: f32, base: f32) {
    let rc = &cx.c.rocha;
    let (xi, b, alt, m) = (x as i32, base as i32, 82, 14);
    for k in 0..alt {
        let l = if k > alt - 5 { m + 2 } else { m };
        for ix in -l..=l {
            let u = ix as f32 / l as f32;
            // O lado direito desabou mais.
            let come = 9.0 + u * 11.0 + zz(ix as f32 / 2.6, sd ^ 0x51) * 5.0;
            if (k as f32) < come {
                continue;
            }
            let t = if u < -0.72 { 3 } else if u < -0.12 { 4 } else if u < 0.30 { 3 } else if u < 0.70 { 2 } else { 1 };
            let t = if (k as f32) < come + 1.0 { t + 1 } else { bloco(sd ^ 0x52, ix, k, t) };
            s.set(xi + ix, b - alt + k, tom(rc, t));
        }
    }
    // Porta em arco e janelas.
    for y in 0..15i32 {
        let l = if y < 5 { ((25 - (5 - y) * (5 - y)) as f32).sqrt() as i32 } else { 5 };
        ret(s, xi - 4 - l, b - 15 + y, xi - 3 + l, b - 14 + y, tom(rc, 0));
    }
    for (dx, dy) in [(3, 34), (-7, 50)] {
        ret(s, xi + dx, b - dy, xi + dx + 3, b - dy + 7, tom(rc, 0));
        ret(s, xi + dx - 1, b - dy + 7, xi + dx + 4, b - dy + 8, tom(rc, 4));
    }
    let mut g = Rng::novo(sd ^ 0x53);
    for i in 0..20 {
        let t = i as f32 / 19.0;
        bolha(s, sd ^ (0x5400 + i), x - 11.0 + (t * 6.0).sin() * 4.0 + g.r(-2.0, 2.0), base - 2.0 - t * 62.0, 4.6 - t * 2.0, 3.4 - t, &cx.c.verde);
    }
    for i in 0..5 {
        pedra(s, sd ^ (0x5500 + i), x + g.r(8.0, 30.0), base + g.r(-2.0, 2.0), g.r(3.0, 6.0), g.r(2.4, 4.4), rc);
    }
}

fn farol(s: &mut Faixa, cx: &Ctx, fx: f32, fb: f32) {
    let c = &cx.c;
    let ft = fb - 66.0;
    for y in ft as i32..fb as i32 {
        let t = (y as f32 - ft) / 66.0;
        let m = 5.0 + t * 4.0;
        for ix in (-m) as i32..=m as i32 {
            let u = ix as f32 / m;
            let faixa = (t * 5.0) as i32 % 2 == 1;
            let k = if u < -0.4 { 0 } else if u < 0.3 { 1 } else { 2 };
            let cor = if faixa { [tom(&c.flor, 4), tom(&c.flor, 3), tom(&c.flor, 2)][k] } else { [tom(&c.neve, 4), tom(&c.neve, 3), tom(&c.neve, 2)][k] };
            s.set((fx + ix as f32) as i32, y, if u > 0.8 { tom(&c.rocha, 1) } else { cor });
        }
    }
    let (ix, iy) = (fx as i32, ft as i32);
    ret(s, ix - 8, iy - 2, ix + 9, iy, tom(&c.rocha, 1));
    ret(s, ix - 8, iy - 3, ix + 9, iy - 2, tom(&c.rocha, 4));
    ret(s, ix - 4, iy - 11, ix + 5, iy - 3, tom(&c.luz, 1));
    ret(s, ix + 1, iy - 11, ix + 5, iy - 3, tom(&c.luz, 0));
    for k in [-4, 0, 4] {
        ret(s, ix + k, iy - 11, ix + k + 1, iy - 3, tom(&c.rocha, 0));
    }
    for j in 0..5 {
        ret(s, ix - 6 + j, iy - 12 - j, ix + 7 - j, iy - 11 - j, tom(&c.flor, if j == 0 { 2 } else { 3 }));
    }
    ret(s, ix, iy - 20, ix + 1, iy - 16, tom(&c.rocha, 1));
}

/// Casinha de um andar com telhado de beiral.
pub fn casa(s: &mut Faixa, cx: &Ctx, x: f32, base: f32) {
    andar(s, cx, x, base - 15.0, base, 14.0, true);
    telhado(s, cx, x, base - 27.0, base - 14.0, 9.0, 20.0, 2.0, false);
}

fn templo(s: &mut Faixa, cx: &Ctx, sd: u32, x: f32, base: f32) {
    let rc = &cx.c.rocha;
    let (xi, b) = (x as i32, base as i32);
    // Interior escuro com a porta ao fundo.
    ret(s, xi - 37, b - 50, xi + 38, b - 8, tom(rc, 1));
    ret(s, xi - 37, b - 50, xi + 38, b - 45, tom(rc, 0));
    ret(s, xi - 6, b - 34, xi + 7, b - 8, tom(rc, 0));
    if acesa(cx) {
        ret(s, xi - 4, b - 31, xi + 5, b - 8, tom(&cx.c.luz, 0));
        ret(s, xi - 2, b - 27, xi + 3, b - 8, tom(&cx.c.luz, 1));
    }
    // Degraus.
    for k in 0..3 {
        let (m, y) = (47 - k * 3, b - 3 - k * 3);
        ret(s, xi - m, y, xi + m + 1, y + 3, tom(rc, 2));
        ret(s, xi - m, y, xi + m + 1, y + 1, tom(rc, 4));
        ret(s, xi + m / 2, y + 1, xi + m + 1, y + 3, tom(rc, 1));
    }
    for i in 0..6 {
        coluna(s, sd ^ (0x61 + i), x - 35.0 + i as f32 * 14.0, base - 9.0, 39.0, 3.0, false, rc);
    }
    // Arquitrave e frontão.
    for (y0, y1, m, t) in [(54, 48, 42, 3), (56, 54, 44, 4)] {
        ret(s, xi - m, b - y0, xi + m + 1, b - y1, tom(rc, t));
        ret(s, xi + m / 2, b - y0, xi + m + 1, b - y1, tom(rc, t - 1));
    }
    ret(s, xi - 42, b - 49, xi + 43, b - 48, tom(rc, 1));
    for i in 0..14 {
        ret(s, xi - 40 + i * 6, b - 53, xi - 38 + i * 6, b - 50, tom(rc, 2));
    }
    for j in 0..17 {
        let m = 44i32 * (j + 1) / 17;
        for ix in -m..=m {
            let bd = m - ix.abs();
            let t = if bd < 4 { if ix < 0 { 4 } else { 3 } } else if bd < 7 { 1 } else { 2 };
            s.set(xi + ix, b - 73 + j, tom(rc, t));
        }
    }
    elipse(s, x + 0.5, base - 61.0, 3.4, 3.4, tom(&cx.c.madeira, 2));
    elipse(s, x, base - 61.6, 2.0, 2.0, tom(&cx.c.madeira, 3));
}

/// Telhado oriental: água côncava, beiral que sobe nas pontas, telhas em escama.
#[allow(clippy::too_many_arguments)]
fn telhado(s: &mut Faixa, cx: &Ctx, x: f32, yt: f32, ye: f32, ht: f32, he: f32, sobe: f32, frontao: bool) {
    let (tl, md) = (&cx.c.telha, &cx.c.madeira);
    let beiral = |dx: f32| ye - sobe * (dx.abs() / he).powf(3.2);
    let sup = |dx: f32| {
        if dx.abs() <= ht {
            yt
        } else {
            let q = (dx.abs() - ht) / (he - ht);
            let ponta = ye - sobe;
            yt + (ponta - yt) * (1.0 - (1.0 - q).powf(2.1))
        }
    };
    let quina = he * 0.22;
    for ix in (-he) as i32..=he as i32 {
        let dx = ix as f32;
        let (a, b) = (sup(dx), beiral(dx));
        let px = (x + dx).round() as i32;
        for y in a.round() as i32..=b.round() as i32 {
            let v = ((y as f32 - a) / (b - a).max(1.0)).clamp(0.0, 1.0);
            let luz = dx < quina - v * he * 0.1;
            let fila = ((b - y as f32) / 2.0) as i32;
            let col = (dx / (0.65 + 0.5 * v) * 1.0) as i32 + fila % 2 * 2 + 400;
            let esc = (b as i32 - y).rem_euclid(2) == 0;
            let t = if luz {
                if esc && col % 4 != 0 { 3 } else if col % 4 == 0 { 1 } else { 2 }
            } else if esc && col % 4 == 1 {
                1
            } else {
                0
            };
            let t = if luz && v < 0.16 { t - 1 } else { t };
            s.set(px, y, tom(tl, t));
        }
        // Beiral dourado com contas e sombra embaixo.
        let yb = b.round() as i32;
        let luz = dx < quina;
        s.set(px, yb, tom(md, if luz { 3 } else { 1 }));
        s.set(px, yb + 1, tom(md, if ix.rem_euclid(3) == 0 { if luz { 2 } else { 1 } } else { 0 }));
        if dx.abs() < he * 0.86 {
            s.set(px, yb + 2, tom(tl, 0));
        }
        // Cumeeira.
        let ya = a.round() as i32;
        s.set(px, ya, tom(md, if dx < 0.0 { 2 } else { 0 }));
        if dx.abs() < ht {
            s.set(px, ya - 1, tom(md, if dx < quina { 3 } else { 1 }));
        }
    }
    // Pontas com remate para cima.
    for sg in [-1.0f32, 1.0] {
        let (px, py) = ((x + sg * he) as i32, (ye - sobe) as i32);
        for k in 0..4 {
            s.set(px + if k > 1 { sg as i32 } else { 0 }, py - k, tom(md, if sg < 0.0 && k < 3 { 2 } else { 0 }));
        }
    }
    // Espigão da quina entre a face clara e a escura.
    for i in 0..=20 {
        let t = i as f32 / 20.0;
        let dx = lerp(ht * 0.55, quina, t.powf(0.8));
        let y = lerp(yt, beiral(quina), 1.0 - (1.0 - t).powf(1.35));
        s.set((x + dx) as i32, y as i32, tom(md, 3));
        s.set((x + dx) as i32 + 1, y as i32, tom(md, 1));
    }
    if frontao {
        // Frontão triangular com aba curva e entalhe.
        let (gx, gh, gw) = (x - he * 0.30, (ye - yt) * 0.86, he * 0.34);
        let gy = ye - 1.0;
        for j in 0..gh as i32 {
            let t = j as f32 / gh; // 0 = bico
            let m = gw * t.powf(1.35) + 0.6;
            let y = (gy - gh) as i32 + j;
            for ix in (-m) as i32..=m as i32 {
                let bd = m - (ix as f32).abs();
                let px = (gx + ix as f32) as i32;
                let k = if bd < 1.0 { 3 } else if bd < 2.0 { 2 } else if bd < 3.4 { 0 } else if (ix + 40) % 3 == 0 || j % 5 == 4 { 2 } else { 1 };
                let k = if ix > 0 && bd < 2.0 { k - 1 } else { k };
                s.set(px, y, tom(md, k));
            }
        }
        s.set(gx as i32, (gy - gh) as i32 - 1, tom(md, 3));
    }
}

/// Corpo de um andar: colunas claras, janelas e vigas; terço direito na sombra.
fn andar(s: &mut Faixa, cx: &Ctx, x: f32, y0: f32, y1: f32, hw: f32, porta: bool) {
    let (md, rc, tl) = (&cx.c.madeira, &cx.c.rocha, &cx.c.telha);
    let acesa = cx.hora != Hora::Dia;
    let (y0, y1) = (y0 as i32, y1 as i32);
    for ix in -(hw as i32)..=hw as i32 {
        let px = (x + ix as f32) as i32;
        let luz = (ix as f32) < hw * 0.3;
        let col = (ix + hw as i32).rem_euclid(5);
        for y in y0..y1 {
            let viga = y <= y0 + 1 || y >= y1 - 1 || (y1 - y0 > 14 && y == y0 + 7);
            let v = if luz {
                if viga {
                    tom(md, if y == y0 || y == y1 - 1 || y == y0 + 7 { 2 } else { 3 })
                } else if col == 0 {
                    tom(rc, 4)
                } else if col == 1 {
                    tom(rc, 2)
                } else if acesa && y > y0 + 3 && y < y0 + 7 && y1 - y0 < 16 {
                    tom(&cx.c.luz, (y == y0 + 4) as i32)
                } else {
                    tom(md, 0)
                }
            } else if viga {
                tom(md, if y == y0 { 1 } else { 0 })
            } else if col == 0 {
                tom(tl, 1)
            } else if acesa && col == 2 && y > y0 + 3 && y < y0 + 6 {
                tom(&cx.c.luz, 0)
            } else {
                tom(tl, 0)
            };
            s.set(px, y, v);
        }
    }
    if porta {
        let (a, b) = ((x - hw * 0.52) as i32, (x - hw * 0.05) as i32);
        ret(s, a, y1 - 11, b, y1, tom(md, 0));
        ret(s, a - 1, y1 - 12, b + 1, y1 - 11, tom(md, 3));
        ret(s, a - 1, y1 - 12, a, y1, tom(md, 2));
        ret(s, b, y1 - 12, b + 1, y1, tom(md, 1));
        if acesa {
            ret(s, a + 2, y1 - 9, b - 2, y1, tom(&cx.c.luz, 0));
            ret(s, a + 3, y1 - 7, b - 4, y1 - 1, tom(&cx.c.luz, 1));
        }
    }
}

fn pagode(s: &mut Faixa, cx: &Ctx, x: f32, base: f32) {
    let md = &cx.c.madeira;
    // Agulha com anéis.
    let topo = base - 128.0;
    for j in 0..30 {
        let t = j as f32 / 29.0;
        let anel = j % 3 == 0 && j > 8;
        let m = if j < 9 { 0.4 } else { 0.8 + t * 5.0 + if anel { 1.2 } else { 0.0 } };
        for ix in (-m).round() as i32..=m.round() as i32 {
            let k = if (ix as f32) < -m * 0.25 { 3 } else if (ix as f32) < m * 0.35 { 2 } else { 0 };
            s.set((x + ix as f32) as i32, topo as i32 + j, tom(md, if anel || j < 9 { k } else { k - 1 }));
        }
    }
    // (corpo y0, y1, meia largura) e telhado (topo, beiral, meia cumeeira, meio beiral, curva)
    andar(s, cx, x, base - 81.0, base - 70.0, 13.0, false);
    telhado(s, cx, x, base - 99.0, base - 80.0, 6.0, 30.0, 9.0, true);
    andar(s, cx, x, base - 54.0, base - 37.0, 21.0, false);
    telhado(s, cx, x, base - 72.0, base - 53.0, 14.0, 41.0, 11.0, true);
    andar(s, cx, x, base - 20.0, base, 31.0, true);
    telhado(s, cx, x, base - 40.0, base - 19.0, 24.0, 55.0, 13.0, true);
}

/// Coluna canelada, inteira ou quebrada no topo.
pub fn coluna(s: &mut Faixa, seed: u32, x: f32, base: f32, alt: f32, m: f32, quebrada: bool, c: &[u8]) {
    for y in (base - alt) as i32..base as i32 {
        let k = base as i32 - y;
        let cap = (!quebrada && (alt as i32 - k) < 5) || k <= 4;
        let l = if cap { m + 2.0 } else { m };
        for ix in (-l) as i32..=l as i32 {
            if quebrada && (alt as i32 - k) < (zz(ix as f32 / 2.0, seed) * 4.0 + 4.0) as i32 {
                continue;
            }
            let u = ix as f32 / l;
            let mut t = if u < -0.55 { 4 } else if u < 0.05 { 3 } else if u < 0.5 { 2 } else { 1 };
            if !cap && (ix + 40) % 3 == 0 { t -= 1 }
            if cap && (k == 4 || k == 1 || alt as i32 - k == 4) { t -= 2 }
            if !cap && k % 15 == 0 { t = 0 } else if !cap && k % 15 == 14 { t += 1 }
            if u > 0.88 { t = 0 }
            s.set((x + ix as f32) as i32, y, tom(c, t));
        }
    }
}
