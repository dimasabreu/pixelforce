//! Construções: casa de água frontal, cabana de empena, loja, casa de barro do deserto, barraca de feira e tenda.
//! A porta mede um personagem mais uma folga; tudo o resto sai dela.
use super::pincel::*;
use super::Arte;
use crate::arte::*;
use pf_core::{dither::hash, Rect, Sprite};

/// Altura da porta (personagem de 80 px no tile 32, mais a folga da cabeça).
const PORTA: f32 = 84.0;

/// Fecha a construção: contorno, sombra à direita e base sólida que deixa o personagem aparecer por cima do telhado
/// quando passa por trás.
fn obra(m: &Mao, mut s: Sprite, cx: i32, base: i32, x0: i32, x1: i32, fundo: f32) -> Arte {
    m.contorno(&mut s);
    // Sombra no chão: faixa curta para a direita e para baixo, na projeção da parede.
    let mut o = Sprite::new(s.w, s.h);
    let (l, a) = (m.m(9.0, 4), m.m(5.0, 2));
    ret(&mut o, x0 + l / 2, base - m.u(30.0), x1 + l, base + a, m.b.sombra[0]);
    for i in 0..l {
        // Canto de cima da sombra em diagonal: segue a luz.
        ret(&mut o, x1 + i, base - m.u(30.0), x1 + i + 1, base - m.u(30.0) + i, 0);
    }
    o.blit(&s, 0, 0);
    Arte::nova(vec![o], 0, (cx, base), vec![rect(x0, base - m.u(fundo), x1, base)])
}

/// Parede rebocada: manchas largas, sombra do beiral em cima e pé de pedra.
fn reboco(s: &mut Sprite, m: &Mao, r: Rect, pe: i32) {
    let c = &m.b.reboco;
    for y in r.y0..r.y1 - pe {
        for x in r.x0..r.x1 {
            let n = pf_core::dither::fbm(x as f32 / m.f(16.0), y as f32 / m.f(9.0), 2, m.sd ^ 0x3E);
            let k = if n > 0.66 { 3 } else if n < 0.30 { 1 } else { 2 };
            let k = if x > r.x1 - m.u(10.0) { k.min(2) - 1 } else { k };
            s.set(x, y, tom(c, k.max(0)));
        }
    }
    // Reboco caído: dois ou três tijolos à vista, junto do pé.
    if m.fino() {
        for (fx, fy, n) in [(0.16, 0.30, 2), (0.86, 0.55, 2)] {
            let (x, y) = (lerp(r.x0 as f32, r.x1 as f32, fx) as i32, lerp((r.y1 - pe) as f32, r.y0 as f32, fy * 0.5) as i32);
            for j in 0..n {
                for i in 0..2 - j % 2 {
                    let (a, b) = (x + i * m.u(8.0) + (j % 2) * m.u(4.0), y + j * m.u(4.0));
                    placa(s, rect(a, b, a + m.u(7.0), b + m.u(4.0) - 1), &m.b.telha, 1);
                }
            }
        }
    }
    alvenaria(s, rect(r.x0, r.y1 - pe, r.x1, r.y1), &m.b.pedra, (pe / 2).max(3), 2, m.sd ^ 0x11);
}

/// Sombra que o beiral joga na parede.
fn sombra_beiral(s: &mut Sprite, m: &Mao, x0: i32, x1: i32, y: i32, alt: i32) {
    for yy in y..y + alt {
        for x in x0..x1 {
            let v = s.get(x, yy);
            if v != 0 {
                s.set(x, yy, desce(m, v, if yy < y + alt / 2 { 2 } else { 1 }));
            }
        }
    }
}

/// O mesmo material, `n` tons abaixo.
fn desce(m: &Mao, v: u8, n: usize) -> u8 {
    let b = m.b;
    for r in [&b.reboco, &b.madeira, &b.pedra, &b.telha, &b.rocha, &b.grama] {
        if let Some(p) = r.iter().position(|&i| i == v) {
            return r[p.saturating_sub(n)];
        }
    }
    v
}

/// Viga aparente: 1 px de luz, corpo e 1 px de sombra.
fn viga(s: &mut Sprite, m: &Mao, x0: i32, y0: i32, x1: i32, y1: i32) {
    let c = &m.b.madeira;
    let deitada = x1 - x0 > y1 - y0;
    for y in y0..y1 {
        for x in x0..x1 {
            let (p, l) = if deitada { (y - y0, y1 - y0) } else { (x - x0, x1 - x0) };
            let h = hash(if deitada { x / m.m(9.0, 5) } else { x }, if deitada { y } else { y / m.m(9.0, 5) }, m.sd ^ 0x61);
            let k = if p == 0 { 3 } else if p == l - 1 { 0 } else if h < 0.2 { 1 } else { 2 };
            s.set(x, y, tom(c, k));
        }
    }
}

/// Escora em diagonal entre duas vigas.
fn escora(s: &mut Sprite, m: &Mao, x0: i32, y0: i32, x1: i32, y1: i32, l: i32) {
    let n = (y1 - y0).abs().max(1);
    for i in 0..=n {
        let x = x0 + (x1 - x0) * i / n;
        let y = y0 + (y1 - y0) * i / n;
        for q in 0..l {
            s.set(x + q, y, tom(&m.b.madeira, if q == 0 { 3 } else if q == l - 1 { 0 } else { 2 }));
        }
    }
}

/// Porta de tábuas com batente, dobradiças e soleira. Devolve o centro.
fn porta(s: &mut Sprite, m: &Mao, x: i32, base: i32, arco: bool) {
    let b = m.b;
    let (l, h) = (m.u(38.0) / 2, m.u(PORTA));
    let q = m.m(4.0, 2);
    let topo = base - h;
    for y in topo..base {
        for px in x - l..x + l {
            let u = (px as f32 + 0.5 - x as f32) / l as f32;
            let dy = (y - topo) as f32 / m.f(14.0);
            if arco && dy < 1.0 && u.abs() > (1.0 - (1.0 - dy).powi(2)).sqrt() {
                continue;
            }
            let borda = px < x - l + q || px >= x + l - q || y < topo + q || arco && dy < 1.0 && u.abs() * l as f32 + q as f32 > l as f32 * (1.0 - (1.0 - dy).powi(2)).sqrt();
            let k = if borda {
                if px < x - l + 1 || y == topo { 4 } else if px >= x + l - q { 1 } else { 3 }
            } else {
                let p = (px - x + l - q) % m.m(7.0, 4);
                let sombra = y < topo + q + m.m(3.0, 1) || px < x - l + q + 1;
                (if p == m.m(7.0, 4) - 1 { 0 } else if p == 0 { 3 } else { 2 }) - sombra as i32
            };
            s.set(px, y, tom(&b.madeira, k.max(0)));
        }
    }
    // Dobradiças compridas e maçaneta.
    for f in [0.24, 0.74] {
        let y = topo + (h as f32 * f) as i32;
        ret(s, x - l + q, y, x + l / 4, y + m.m(3.0, 1), b.pedra[1]);
        ret(s, x - l + q, y, x + l / 4 - 1, y + 1, b.pedra[2]);
    }
    let y = base - (h as f32 * 0.46) as i32;
    let r = m.m(4.0, 2);
    ret(s, x + l - q - r - m.m(2.0, 1), y, x + l - q - m.m(2.0, 1), y + r, b.ouro[1]);
    s.set(x + l - q - r - m.m(2.0, 1), y, b.ouro[2]);
    ret(s, x + l - q - r - m.m(2.0, 1), y + r, x + l - q - m.m(2.0, 1), y + r + 1, b.ouro[0]);
    // Degrau de pedra.
    placa(s, rect(x - l - m.u(4.0), base - m.m(4.0, 2), x + l + m.u(4.0), base + m.m(3.0, 1)), &b.pedra, 3);
}

/// Janela acesa com caixilho em cruz; venezianas e floreira quando cabem.
fn janela(s: &mut Sprite, m: &Mao, x: i32, y: i32, w: f32, h: f32, folhas: Option<&[u8]>, flores: bool) {
    let b = m.b;
    let (w, h) = (m.u(w), m.u(h));
    let q = m.m(3.0, 1);
    let (x0, y0) = (x - w / 2, y);
    if let Some(c) = folhas {
        let lf = m.u(9.0);
        for (a, z) in [(x0 - lf, x0), (x0 + w, x0 + w + lf)] {
            for yy in y0..y0 + h {
                for xx in a..z {
                    // Ripas deitadas.
                    let f = (yy - y0) % m.m(4.0, 2);
                    let k = if xx == a || yy == y0 { 3 } else if xx == z - 1 || yy == y0 + h - 1 { 0 } else if f == 0 { 1 } else { 2 };
                    s.set(xx, yy, tom(c, k));
                }
            }
        }
    }
    for yy in y0..y0 + h {
        for xx in x0..x0 + w {
            let aro = xx < x0 + q || xx >= x0 + w - q || yy < y0 + q || yy >= y0 + h - q;
            let cruz = (xx - x0 - w / 2).abs() < m.m(1.0, 1) || (yy - y0 - h * 2 / 5).abs() < m.m(1.0, 1);
            let c = if aro {
                tom(&b.madeira, if xx < x0 + 1 || yy < y0 + 1 { 4 } else if xx >= x0 + w - q || yy >= y0 + h - q { 1 } else { 3 })
            } else if cruz {
                b.madeira[2]
            } else {
                // Luz de dentro: mais forte no meio, com um reflexo em diagonal.
                let (u, v) = ((xx - x0) as f32 / w as f32 - 0.5, (yy - y0) as f32 / h as f32 - 0.55);
                let d = (u * u + v * v).sqrt();
                if d < 0.24 { b.ouro[2] } else if yy < y0 + q + 2 { b.ouro[0] } else { b.ouro[1] }
            };
            s.set(xx, yy, c);
        }
    }
    let ps = y0 + h;
    if flores {
        let hf = m.m(7.0, 3);
        ret(s, x0 - m.u(3.0), ps, x0 + w + m.u(3.0), ps + hf, b.madeira[2]);
        ret(s, x0 - m.u(3.0), ps, x0 + w + m.u(3.0), ps + 1, b.madeira[4]);
        ret(s, x0 - m.u(3.0), ps + hf - 1, x0 + w + m.u(3.0), ps + hf, b.madeira[0]);
        for xx in x0 - m.u(2.0)..x0 + w + m.u(2.0) {
            let k = (hash(xx / 2, 4, m.sd) * m.f(6.0)) as i32;
            for j in 0..=k {
                s.set(xx, ps - j, tom(&b.folha, if j == k { 3 } else { 2 - (xx % 3 == 0) as i32 }));
            }
        }
        for i in 0..w / m.m(6.0, 3) {
            let (fx, fy) = (x0 + i * m.m(6.0, 3) + (i % 2), ps - m.u(4.0) - (i % 2) * m.m(2.0, 1));
            let c = if i % 3 == 1 { [b.ouro[2], b.ouro[1]] } else { [b.flor[4], b.flor[2]] };
            let r = m.m(3.0, 1);
            for dy in 0..r {
                for dx in 0..r {
                    if r < 3 || (dx, dy) != (0, 0) && (dx, dy) != (2, 2) {
                        s.set(fx + dx, fy + dy, c[(dx + dy > r - 1) as usize]);
                    }
                }
            }
        }
    } else {
        placa(s, rect(x0 - m.m(2.0, 1), ps, x0 + w + m.m(2.0, 1), ps + m.m(4.0, 2)), &b.madeira, 3);
    }
}

/// Telhado de duas águas visto pela frente larga: fiadas de telhas, cumeeira, testeira e beiral.
fn telhado(s: &mut Sprite, m: &Mao, x0: i32, x1: i32, y0: i32, y1: i32, rec: i32, c: &[u8]) {
    let (w, h) = (m.m(9.0, 4), m.m(8.0, 4));
    let meio = (x0 + x1) as f32 / 2.0;
    let m1 = (x1 - x0) as f32 / 2.0;
    for y in y0..y1 {
        let t = (y - y0) as f32 / (y1 - y0) as f32;
        let l = m1 - rec as f32 * (1.0 - t);
        for x in (meio - l).round() as i32..(meio + l).round() as i32 {
            let u = (x as f32 + 0.5 - meio) / l;
            let a = (u * m1) as i32 + 2000;
            let mut k = telha(a, y - y0 - 1, w, h, 2, m.sd ^ 0x44);
            // Luz: o alto da água pega mais sol; o lado direito cai um tom.
            if t < 0.22 && k == 2 {
                k = 3;
            }
            if u > 0.86 && k > 0 {
                k -= 1;
            }
            // Testeira de telhas viradas nas pontas.
            if (1.0 - u.abs()) * l < m.f(5.0).max(2.0) {
                let q = (y - y0) % h;
                k = if q == h - 1 { 0 } else if u < 0.0 { 3 } else { 1 };
            }
            s.set(x, y, tom(c, k));
        }
    }
    // Cumeeira: gomos claros.
    let g = m.m(10.0, 5);
    let hc = m.m(6.0, 3);
    for x in x0 + rec - m.u(3.0)..x1 - rec + m.u(3.0) {
        for y in 0..hc {
            let p = (x - x0).rem_euclid(g);
            let k = if p == g - 1 { 0 } else if y == 0 { 3 } else if y == hc - 1 { 1 } else if p == 0 { 3 } else { 2 };
            s.set(x, y0 - hc / 2 + y, tom(c, k));
        }
    }
    // Testeira de madeira embaixo.
    let ht = m.m(5.0, 2);
    for x in x0 + 1..x1 - 1 {
        for y in 0..ht {
            s.set(x, y1 + y, tom(&m.b.madeira, if y == 0 { 3 } else if y == ht - 1 { 0 } else { 2 }));
        }
    }
    neve_no_telhado(s, m, x0, x1, y0 - hc / 2, y1);
}

/// Na neve, a cobertura branca desce do alto em línguas desiguais.
fn neve_no_telhado(s: &mut Sprite, m: &Mao, x0: i32, x1: i32, y0: i32, y1: i32) {
    if !m.b.neve() {
        return;
    }
    let c = &m.b.grama;
    for x in x0..x1 {
        let n = pf_core::dither::noise(x as f32 / m.f(9.0), 3.0, m.sd ^ 0x5E);
        let fim = lerp(y0 as f32, y1 as f32, 0.52 + n * 0.40) as i32;
        let mut comeca = true;
        for y in y0..fim {
            if s.opaque(x, y) {
                let k = if y >= fim - m.m(2.0, 1) { 1 } else if comeca || y < y0 + m.m(5.0, 2) { 4 } else if pf_core::dither::noise(x as f32 / m.f(14.0), y as f32 / m.f(7.0), m.sd) < 0.36 { 2 } else { 3 };
                s.set(x, y, tom(c, k));
                comeca = false;
            }
        }
    }
}

fn chamine(s: &mut Sprite, m: &Mao, x: i32, y0: i32, y1: i32) {
    let l = m.u(9.0);
    alvenaria(s, rect(x - l, y0, x + l, y1), &m.b.pedra, m.m(6.0, 3), 2, m.sd ^ 0x99);
    for y in y0..y1 {
        for xx in x + l - m.m(4.0, 2)..x + l {
            let v = s.get(xx, y);
            s.set(xx, y, desce(m, v, 1));
        }
    }
    placa(s, rect(x - l - m.m(2.0, 1), y0 - m.m(4.0, 2), x + l + m.m(2.0, 1), y0 + m.m(1.0, 0)), &m.b.pedra, 3);
    ret(s, x - l + m.m(3.0, 1), y0 - m.m(4.0, 2), x + l - m.m(3.0, 1), y0 - m.m(2.0, 1), m.b.pedra[0]);
    if m.b.neve() {
        ret(s, x - l - 1, y0 - m.m(6.0, 3), x + l + 1, y0 - m.m(3.0, 1), m.b.grama[4]);
    }
}

/// Casa de família: reboco com vigas aparentes, porta, janelas acesas, chaminé. A variante muda planta e telhado.
pub fn casa(m: &Mao, v: usize) -> Arte {
    if m.b.nome == "deserto" {
        return barro(m, v);
    }
    let b = m.b;
    let (larg, alt, agua, dp) = [(216.0, 98.0, 84.0, -44.0), (184.0, 98.0, 78.0, 34.0), (248.0, 98.0, 90.0, 0.0)][v];
    let mut s = m.tela(larg + 44.0, alt + agua + 50.0);
    let (x0, x1) = (m.u(22.0), m.u(22.0 + larg));
    let base = m.u(alt + agua + 34.0);
    let (ymin, cx) = (base - m.u(alt), (x0 + x1) / 2);
    let xp = cx + m.u(dp);
    reboco(&mut s, m, rect(x0, ymin, x1, base), m.u(13.0));
    // Estrutura: cantos, travessa alta, travessa do meio e escoras.
    let l = m.m(6.0, 3);
    let pe = base - m.u(13.0);
    let ym = ymin + m.u(alt * 0.60);
    viga(&mut s, m, x0, ymin + m.u(10.0), x1, ymin + m.u(10.0) + l);
    let vaos: Vec<i32> = match v {
        0 => vec![x0, xp - m.u(27.0), xp + m.u(21.0), x1 - m.u(46.0), x1 - l],
        1 => vec![x0, x0 + m.u(80.0), xp - m.u(27.0), xp + m.u(21.0), x1 - l],
        _ => vec![x0, x0 + m.u(74.0), xp - m.u(27.0), xp + m.u(21.0), x1 - m.u(80.0), x1 - l],
    };
    for (i, w) in vaos.windows(2).enumerate() {
        let (a, z) = (w[0] + l, w[1]);
        // Travessa do meio só fora do vão da porta; escora nas pontas, abaixo dela.
        if a > xp || z < xp {
            viga(&mut s, m, a, ym, z, ym + l);
            if i == 0 {
                escora(&mut s, m, a, pe, a + m.u(18.0), ym + l, l);
            } else if i == vaos.len() - 2 {
                escora(&mut s, m, z - l, pe, z - m.u(18.0) - l, ym + l, l);
            }
        }
    }
    for x in &vaos {
        viga(&mut s, m, *x, ymin, x + l, pe);
    }
    let cor: Vec<u8> = match v { 1 => vec![b.folha[0], b.folha[1], b.folha[2], b.folha[3]], _ => vec![b.agua[0], b.agua[1], b.agua[1], b.agua[2]] };
    let yj = ymin + m.u(24.0);
    let jan: &[(f32, bool)] = [&[(26.0, true), (70.0, false)][..], &[(-46.0, true)][..], &[(-84.0, true), (84.0, true)][..]][v];
    for &(dx, fl) in jan {
        let largo = if v == 0 && dx > 60.0 { 22.0 } else { 30.0 };
        janela(&mut s, m, cx + m.u(dx), yj, largo, 32.0, (largo > 25.0).then_some(&cor[..]), fl && !b.neve());
    }
    porta(&mut s, m, xp, base, v == 2);
    let c = if v == 1 { vec![b.pedra[0], b.agua[0], b.agua[1], b.agua[2]] } else { b.telha.clone() };
    let (yt, yb) = (ymin - m.u(agua), ymin + m.u(6.0));
    sombra_beiral(&mut s, m, x0, x1, yb, m.u(12.0));
    chamine(&mut s, m, if v == 1 { x0 + m.u(38.0) } else { x1 - m.u(44.0) }, yt - m.u(16.0), yt + m.u(34.0));
    telhado(&mut s, m, x0 - m.u(13.0), x1 + m.u(13.0), yt, yb, m.u(12.0), &c);
    // A chaminé atravessa o telhado: a base dela fica na água da frente.
    if v == 2 {
        agua_furtada(&mut s, m, cx, yt + m.u(20.0), &c);
    }
    let xc = if v == 1 { x0 + m.u(38.0) } else { x1 - m.u(44.0) };
    chamine(&mut s, m, xc, yt - m.u(16.0), yt + m.u(20.0));
    obra(m, s, xp, base, x0, x1, alt + agua - 66.0)
}

/// Janela no telhado, com o seu próprio telhadinho.
fn agua_furtada(s: &mut Sprite, m: &Mao, x: i32, y: i32, c: &[u8]) {
    let (l, h) = (m.u(20.0), m.u(36.0));
    for yy in y + m.u(10.0)..y + h {
        for xx in x - l..x + l {
            s.set(xx, yy, tom(&m.b.reboco, if xx > x + l - m.u(5.0) { 1 } else { 2 }));
        }
    }
    janela(s, m, x, y + m.u(15.0), 22.0, 19.0, None, false);
    let n = m.u(26.0);
    for i in 0..n {
        let yy = y + m.u(18.0) - i * m.u(20.0) / n;
        for q in 0..m.m(8.0, 4) {
            for d in [-1, 1] {
                let xx = x + d * (n - i);
                let k = if q == 0 { 3 } else if q >= m.m(8.0, 4) - 1 { 0 } else if (i + q) % m.m(6.0, 3) == 0 { 1 } else { 2 };
                s.set(xx, yy - m.m(8.0, 4) + q + m.u(4.0), tom(c, if d > 0 { k - 1 } else { k }));
            }
        }
    }
    neve_no_telhado(s, m, x - n, x + n, y - m.u(8.0), y + m.u(14.0));
}

/// Cabana de toras: empena de frente, telhado em V com as duas águas subindo para o fundo.
pub fn cabana(m: &Mao, v: usize) -> Arte {
    let b = m.b;
    let (larg, alt) = [(164.0, 92.0), (140.0, 90.0)][v];
    let empena = larg * 0.44;
    let fundo = 46.0;
    let mut s = m.tela(larg + 52.0, alt + empena + fundo + 34.0);
    let (x0, x1) = (m.u(26.0), m.u(26.0 + larg));
    let base = m.u(alt + empena + fundo + 18.0);
    let (ymin, cx) = (base - m.u(alt), (x0 + x1) / 2);
    let c = &b.madeira;
    // Toras deitadas: cada uma é um cilindro; as pontas aparecem nos cantos.
    let h = m.m(11.0, 5);
    let n = (base - m.u(8.0) - ymin + h - 1) / h;
    for j in 0..n {
        let y1 = base - m.u(8.0) - j * h;
        for y in y1 - h..y1 {
            let t = (y - (y1 - h)) as f32 / h as f32;
            for x in x0..x1 {
                let vz = hash(x / m.m(12.0, 6), y / 2, m.sd ^ j as u32);
                let k = if t < 0.16 { 3 } else if t < 0.55 { if vz > 0.86 { 3 } else { 2 } } else if t < 0.84 { if vz < 0.2 { 0 } else { 1 } } else { 0 };
                s.set(x, y, tom(c, k));
            }
        }
        for x in [x0, x1] {
            let r = h as f32 * 0.52;
            let des = if j % 2 == 0 { 0.6 } else { 0.0 };
            let xc = x as f32 + if x == x0 { -r * des } else { r * des };
            oval(&mut s, xc, y1 as f32 - r, r, r, c, |_, _| 1);
            oval(&mut s, xc, y1 as f32 - r, r - 1.0, r - 1.0, c, |u, w| if (u * u + w * w) < 0.16 { 2 } else { 4 });
        }
    }
    alvenaria(&mut s, rect(x0 - m.u(3.0), base - m.u(8.0), x1 + m.u(3.0), base), &b.pedra, m.m(8.0, 4), 2, m.sd);
    // Empena de tábuas em pé.
    let topo = ymin - m.u(empena);
    let l = (x1 - x0) as f32 / 2.0;
    poligono(&mut s, &[(x0 as f32, ymin as f32), (cx as f32, topo as f32), (x1 as f32, ymin as f32)], |x, y| {
        let p = (x - x0) % m.m(9.0, 4);
        let k = if p == m.m(9.0, 4) - 1 { 0 } else if p == 0 { 3 } else { 2 };
        tom(c, if y > ymin - m.m(3.0, 1) { 0 } else { k })
    });
    let xp = if v == 0 { cx - m.u(26.0) } else { cx };
    porta(&mut s, m, xp, base, false);
    if v == 0 {
        janela(&mut s, m, cx + m.u(36.0), ymin + m.u(18.0), 32.0, 32.0, Some(&[b.verm[0], b.verm[0], b.verm[1], b.telha[2]]), !b.neve());
    }
    janela(&mut s, m, cx, ymin - m.u(empena * 0.50), 22.0, 22.0, None, false);
    // Sombra do beiral sobre a parede, acompanhando o V.
    let beira = m.u(12.0);
    let incl = m.f(empena) / l;
    let linha_beiral = |x: i32| ymin as f32 + beira as f32 * incl - (l + beira as f32 - (x as f32 + 0.5 - cx as f32).abs()) * incl;
    let esp = m.u(9.0);
    for x in x0..x1 {
        let y = linha_beiral(x) as i32 + esp;
        for yy in y..y + m.u(9.0) {
            let w = s.get(x, yy);
            if w != 0 {
                s.set(x, yy, desce(m, w, if yy < y + m.u(5.0) { 2 } else { 1 }));
            }
        }
    }
    // As duas águas: fiadas paralelas à cumeeira, que sobe na tela porque foge para o fundo.
    let f = m.f(fundo);
    let (tw, th) = (m.m(9.0, 4), m.m(9.0, 5));
    let palha = v == 1;
    let ct: Vec<u8> = if palha { vec![b.madeira[1], b.ouro[0], b.madeira[4], b.ouro[1]] } else { b.telha.clone() };
    for x in x0 - beira..x1 + beira {
        let d = (x as f32 + 0.5 - cx as f32).abs();
        let yb = linha_beiral(x);
        for y in (yb - f) as i32..yb as i32 {
            let a = (y as f32 - yb) as i32 + 1000;
            let desc = (l + beira as f32 - d) as i32;
            let esq = x < cx;
            let mut k = if palha {
                let q = hash(desc / 2, a / m.m(6.0, 3), m.sd);
                if desc % th == 0 { 0 } else if q < 0.25 { 1 } else if q > 0.80 { 3 } else { 2 }
            } else {
                telha(a, (l + beira as f32) as i32 - desc, tw, th, 2, m.sd ^ 3)
            };
            if !esq && k > 0 { k -= 1 } else if esq && k == 2 && hash(a / 7, desc / th, m.sd) < 0.3 { k = 3 }
            s.set(x, y, tom(&ct, k));
        }
        // Testeira: tábua grossa acompanhando a empena.
        for y in yb as i32..yb as i32 + esp {
            let q = y - yb as i32;
            s.set(x, y, tom(c, if q == 0 { 4 } else if q >= esp - m.m(2.0, 1) { 0 } else if x < cx { 3 } else { 2 }));
        }
    }
    // Cumeeira e neve por cima de tudo.
    let yc = linha_beiral(cx);
    for y in (yc - f) as i32 - 1..yc as i32 + 1 {
        for q in -m.m(3.0, 1)..=m.m(3.0, 1) {
            s.set(cx + q, y + q.abs() / 2, tom(&ct, if q < 0 { 3 } else if q == 0 { 2 } else { 1 }));
        }
    }
    if b.neve() {
        for x in x0 - beira..x1 + beira {
            let yb = linha_beiral(x);
            let nz = pf_core::dither::noise(x as f32 / m.f(8.0), 1.0, m.sd ^ 0x5E);
            for y in (yb - f) as i32 - 1..(yb - f * (0.05 + 0.35 * nz)) as i32 {
                if s.opaque(x, y) {
                    s.set(x, y, tom(&b.grama, if x < cx { if y < (yb - f) as i32 + 3 { 4 } else { 3 } } else { 2 }));
                }
            }
        }
    }
    if v == 0 {
        chamine(&mut s, m, x1 - m.u(26.0), topo - m.u(16.0), ymin - m.u(empena * 0.52));
    }
    obra(m, s, xp, base, x0 - m.u(3.0), x1 + m.u(3.0), alt + empena + fundo - 74.0)
}

/// Toldo listrado com barra em ondas.
fn toldo(s: &mut Sprite, m: &Mao, x0: i32, x1: i32, y0: i32, y1: i32, cor: &[u8], lista: f32) {
    let l = m.m(lista, 4);
    let n = ((x1 - x0) as f32 / l as f32).round().max(1.0);
    let claro = [m.b.reboco[1], m.b.reboco[2], m.b.reboco[3], m.b.reboco[3]];
    let onda = m.m(6.0, 3);
    let abre = m.f(7.0);
    for y in y0..y1 + onda {
        let t = ((y - y0) as f32 / (y1 - y0) as f32).min(1.0);
        let (a, z) = (x0 as f32 + abre * (1.0 - t), x1 as f32 - abre * (1.0 - t));
        for x in a as i32..z as i32 {
            let u = (x as f32 + 0.5 - a) / (z - a) * n;
            let (i, f) = (u as i32, u.fract());
            // Barra: cada lista termina em meia-lua.
            if y >= y1 && (y - y1) as f32 >= onda as f32 * (1.0 - (f * 2.0 - 1.0).powi(2)).sqrt() {
                continue;
            }
            let c: &[u8] = if i % 2 == 0 { cor } else { &claro };
            let k = if t < 0.10 { 3 } else if y >= y1 { 1 } else if t > 0.86 { 1 } else if f > 0.86 { 1 } else { 2 };
            s.set(x, y, tom(c, k - (y >= y1 && f > 0.6) as i32));
        }
    }
}

/// Loja: vitrine larga com mercadoria, toldo e placa pendurada com o desenho do que vende.
pub fn loja(m: &Mao, v: usize) -> Arte {
    let b = m.b;
    let (larg, alt, agua) = (212.0, 104.0, 76.0);
    let mut s = m.tela(larg + 60.0, alt + agua + 50.0);
    let (x0, x1) = (m.u(24.0), m.u(24.0 + larg));
    let base = m.u(alt + agua + 34.0);
    let ymin = base - m.u(alt);
    let barro = b.nome == "deserto";
    reboco(&mut s, m, rect(x0, ymin, x1, base), m.u(13.0));
    let l = m.m(6.0, 3);
    let xp = x0 + m.u(40.0);
    if !barro {
        for x in [x0, xp + m.u(26.0), x1 - l] {
            viga(&mut s, m, x, ymin, x + l, base - m.u(13.0));
        }
    }
    // Vitrine: vão escuro com prateleiras cheias.
    let (vx0, vx1, vy0, vy1) = (xp + m.u(40.0), x1 - m.u(16.0), ymin + m.u(40.0), base - m.u(22.0));
    placa(&mut s, rect(vx0 - m.u(4.0), vy0 - m.u(4.0), vx1 + m.u(4.0), vy1 + m.u(4.0)), &b.madeira, 3);
    ret(&mut s, vx0, vy0, vx1, vy1, b.madeira[0]);
    ret(&mut s, vx0, vy0, vx1, vy0 + m.u(9.0), b.ouro[0]);
    let mut g = Rng::novo(m.sd ^ v as u32);
    let passo = m.m(12.0, 6);
    for y in [vy0 + m.u(22.0), vy1 - m.u(1.0)] {
        ret(&mut s, vx0, y, vx1, y + m.m(3.0, 1), b.madeira[2]);
        ret(&mut s, vx0, y, vx1, y + 1, b.madeira[4]);
        for i in 0..(vx1 - vx0) / passo {
            mercadoria(&mut s, m, v, vx0 + i * passo + passo / 2, y, g.i(3));
        }
    }
    porta(&mut s, m, xp, base, false);
    let cor: Vec<u8> = if v == 0 { vec![b.verm[0], b.verm[0], b.verm[1], b.telha[2]] } else { vec![b.folha[0], b.folha[1], b.folha[2], b.folha[3]] };
    toldo(&mut s, m, xp + m.u(32.0), x1 + m.u(4.0), ymin + m.u(16.0), ymin + m.u(38.0), &cor, 13.0);
    let c = if v == 0 { b.telha.clone() } else { vec![b.madeira[0], b.madeira[1], b.madeira[2], b.madeira[3]] };
    let yb = ymin + m.u(4.0);
    if barro {
        platibanda(&mut s, m, x0, x1, ymin);
    } else {
        sombra_beiral(&mut s, m, x0, x1, yb, m.u(10.0));
        telhado(&mut s, m, x0 - m.u(12.0), x1 + m.u(12.0), ymin - m.u(agua), yb, m.u(12.0), &c);
    }
    // Placa pendurada num braço de ferro, com o desenho do que se vende.
    let (px, py) = (x0 - m.u(2.0), ymin + m.u(20.0));
    ret(&mut s, px - m.u(20.0), py, px + m.u(4.0), py + m.m(2.0, 1), b.pedra[1]);
    let (a0, a1, b0, b1) = (px - m.u(20.0), px - m.u(1.0), py + m.m(5.0, 2), py + m.m(25.0, 12));
    for x in [a0 + m.m(3.0, 1), a1 - m.m(4.0, 2)] {
        ret(&mut s, x, py, x + 1, b0, b.pedra[2]);
    }
    placa(&mut s, rect(a0, b0, a1, b1), &b.madeira, 3);
    mercadoria(&mut s, m, v, (a0 + a1) / 2, b1 - m.m(4.0, 2), 0);
    obra(m, s, xp, base, x0, x1, alt + if barro { 0.0 } else { agua - 66.0 })
}

/// Uma peça na prateleira: frasco (0) ou pão, queijo e fruta (1).
fn mercadoria(s: &mut Sprite, m: &Mao, v: usize, x: i32, y: i32, k: usize) {
    let b = m.b;
    let r = m.f(4.4).max(2.0);
    let (xf, yf) = (x as f32, y as f32);
    if v == 0 {
        let c = [[b.verm[0], b.verm[1], b.telha[3]], [b.agua[1], b.agua[2], b.agua[3]], [b.verde()[1], b.verde()[3], b.verde()[4]]][k];
        oval(s, xf, yf - r, r, r, &c, |u, w| if u + w < -0.5 { 2 } else if u + w > 0.5 { 0 } else { 1 });
        ret(s, x - m.m(1.0, 1), y - (r * 2.0) as i32 - m.m(3.0, 1), x + m.m(1.0, 0), y - (r * 2.0) as i32 + 1, b.reboco[3]);
        ret(s, x - m.m(2.0, 1), y - (r * 2.0) as i32 - m.m(4.0, 2), x + m.m(2.0, 1), y - (r * 2.0) as i32 - m.m(2.0, 1), b.madeira[3]);
    } else {
        let c = [[b.madeira[2], b.madeira[3], b.madeira[4]], [b.ouro[0], b.ouro[1], b.ouro[2]], [b.verm[0], b.verm[1], b.telha[3]]][k];
        oval(s, xf, yf - r * 0.8, r * [1.2, 1.1, 0.95][k], r * 0.8, &c, |u, w| if u + w < -0.4 { 2 } else if u + w > 0.6 { 0 } else { 1 });
    }
}

/// Alto da parede no deserto: platibanda com vigas de madeira que atravessam o barro.
fn platibanda(s: &mut Sprite, m: &Mao, x0: i32, x1: i32, y: i32) {
    let c = &m.b.reboco;
    // Terraço visto de cima, com mureta em volta.
    let h = m.u(34.0);
    for yy in y - h..y {
        for x in x0..x1 {
            let q = m.m(6.0, 3);
            let k = if yy < y - h + q || x < x0 + q { 3 } else if x >= x1 - q { 2 } else if yy < y - h + q + m.u(5.0) || x < x0 + q + m.u(4.0) { 0 } else { 1 };
            s.set(x, yy, tom(c, k));
        }
    }
    ret(s, x0, y - m.m(6.0, 3), x1, y + m.m(2.0, 1), c[3]);
    ret(s, x0, y + m.m(2.0, 1), x1, y + m.m(4.0, 2), c[1]);
    let p = m.m(24.0, 12);
    let mut x = x0 + p / 2;
    while x < x1 - p / 3 {
        let r = m.f(3.6).max(1.6);
        ret(s, x + 1, y + m.u(13.0), x + (r * 2.0) as i32 + 1, y + m.u(22.0), c[1]);
        oval(s, x as f32 + r * 0.6, y as f32 + m.f(11.0), r, r, &m.b.madeira, |u, w| if (u * u + w * w) > 0.6 { 1 } else { 3 });
        x += p;
    }
}

/// Casa de barro do deserto: paredes grossas, terraço e pano na janela.
fn barro(m: &Mao, v: usize) -> Arte {
    let b = m.b;
    let (larg, alt, dp) = [(180.0, 102.0, -34.0), (148.0, 100.0, 24.0), (224.0, 104.0, 0.0)][v];
    let mut s = m.tela(larg + 40.0, alt + 100.0);
    let (x0, x1) = (m.u(16.0), m.u(16.0 + larg));
    let base = m.u(alt + 84.0);
    let (ymin, cx) = (base - m.u(alt), (x0 + x1) / 2);
    let xp = cx + m.u(dp);
    if v == 2 {
        // Segundo volume, mais alto e recuado.
        let (a, z) = (cx - m.u(46.0), cx + m.u(56.0));
        reboco(&mut s, m, rect(a, ymin - m.u(54.0), z, ymin), 0);
        platibanda(&mut s, m, a, z, ymin - m.u(46.0));
        janela(&mut s, m, cx + m.u(6.0), ymin - m.u(30.0), 20.0, 22.0, None, false);
    }
    reboco(&mut s, m, rect(x0, ymin, x1, base), m.u(9.0));
    platibanda(&mut s, m, x0, x1, ymin);
    let jan: &[f32] = [&[36.0][..], &[-38.0][..], &[-70.0, 70.0][..]][v];
    for &dx in jan {
        let (x, y) = (cx + m.u(dx), ymin + m.u(32.0));
        janela(&mut s, m, x, y, 28.0, 30.0, None, false);
        toldo(&mut s, m, x - m.u(21.0), x + m.u(21.0), y - m.u(10.0), y + m.u(5.0), &[b.verm[0], b.verm[0], b.verm[1], b.telha[2]], 10.0);
    }
    porta(&mut s, m, xp, base, true);
    obra(m, s, xp, base, x0, x1, alt - 20.0 + if v == 2 { 30.0 } else { 0.0 })
}

pub fn barraca(m: &Mao, v: usize) -> Arte {
    let b = m.b;
    let mut s = m.tela(136.0, 122.0);
    let (x0, x1, base) = (m.u(16.0), m.u(120.0), m.u(113.0));
    let c = &b.madeira;
    // Fundo de pano, postes, balcão de tábuas e as caixas de mercadoria inclinadas para o freguês.
    ret(&mut s, x0 + m.u(4.0), m.u(28.0), x1 - m.u(4.0), m.u(74.0), b.madeira[0]);
    for x in [x0, x1 - m.u(5.0)] {
        ret(&mut s, x, m.u(20.0), x + m.m(5.0, 2), base, c[2]);
        ret(&mut s, x, m.u(20.0), x + m.m(2.0, 1), base, c[3]);
    }
    let (yb, yf) = (m.u(66.0), m.u(82.0));
    let n = 4;
    let lc = (x1 - x0 - m.u(8.0)) / n;
    for i in 0..n {
        let (a, z) = (x0 + m.u(4.0) + i * lc, x0 + m.u(4.0) + (i + 1) * lc);
        ret(&mut s, a, yb, z, yf, c[1]);
        placa(&mut s, rect(a, yb, z, yb + m.m(2.0, 1)), c, 3);
        let cor = match (i as usize + v) % 4 {
            0 => [b.verm[0], b.verm[1], b.telha[3]],
            1 => [b.ouro[0], b.ouro[1], b.ouro[2]],
            2 => [b.folha[1], b.verde()[3], b.verde()[4]],
            _ => [b.telha[1], b.telha[2], b.ouro[1]],
        };
        let r = m.f(3.8).max(1.7);
        for j in 0..3 {
            for k in 0..((z - a) as f32 / (r * 1.8)) as i32 {
                let x = a as f32 + r + 1.0 + k as f32 * r * 1.8 + (j % 2) as f32 * r * 0.6;
                if x < z as f32 - r * 0.6 {
                    oval(&mut s, x, yb as f32 + m.f(4.0) + j as f32 * r * 1.05, r, r, &cor, |u, w| if u + w < -0.45 { 2 } else if u + w > 0.5 { 0 } else { 1 });
                }
            }
        }
        for x in [a, z - 1] {
            ret(&mut s, x, yb, x + 1, yf, c[3]);
        }
    }
    placa(&mut s, rect(x0 - m.u(3.0), yf, x1 + m.u(3.0), yf + m.m(5.0, 2)), c, 3);
    tabuas(&mut s, rect(x0, yf + m.m(5.0, 2), x1, base), c, m.m(9.0, 4), true, 2, m.sd);
    for x in x0..x1 {
        for y in 0..m.m(3.0, 1) {
            s.set(x, yf + m.m(5.0, 2) + y, c[0]);
        }
    }
    let cor: Vec<u8> = match v { 0 => vec![b.verm[0], b.verm[0], b.verm[1], b.telha[2]], _ => vec![b.agua[0], b.agua[1], b.agua[2], b.agua[3]] };
    toldo(&mut s, m, x0 - m.u(9.0), x1 + m.u(9.0), m.u(8.0), m.u(36.0), &cor, 14.0);
    obra(m, s, (x0 + x1) / 2, base, x0, x1, 40.0)
}

pub fn tenda(m: &Mao, v: usize) -> Arte {
    let b = m.b;
    let mut s = m.tela(128.0, 108.0);
    let (cx, base) = (m.f(64.0), m.f(98.0));
    let c: Vec<u8> = match v { 0 => b.reboco.clone(), _ => vec![b.verm[0], b.verm[0], b.verm[1], b.telha[2]] };
    let claro = [b.reboco[1], b.reboco[2], b.reboco[3]];
    let topo = m.f(12.0);
    let meia = m.f(50.0);
    // Pano: duas águas que descem do mastro, com barriga; listras que nascem na ponta.
    for y in topo as i32..base as i32 {
        let t = (y as f32 + 0.5 - topo) / (base - topo);
        let l = meia * (t * 0.86 + 0.14 * t * t) + m.f(1.6);
        for x in (cx - l) as i32..=(cx + l) as i32 {
            let u = (x as f32 + 0.5 - cx) / l;
            let faixa = ((u + 1.0) * 4.0) as i32;
            let lista = v == 1 && faixa % 2 == 1;
            let vinco = m.fino() && ((u + 1.0) * 4.0).fract() < 0.10;
            let k = if u < -0.42 { 3 } else if u < 0.30 { 2 } else { 1 };
            let k = if vinco || t > 0.94 { k - 1 } else { k };
            s.set(x, y, if lista { tom(&claro, k - 1) } else { tom(&c, k) });
        }
    }
    // Abertura escura com as abas presas para os lados.
    let ya = m.f(40.0);
    for y in ya as i32..base as i32 {
        let t = (y as f32 - ya) / (base - ya);
        let l = m.f(17.0) * t.powf(0.8);
        for x in (cx - l) as i32..=(cx + l) as i32 {
            s.set(x, y, if t > 0.80 && x > (cx - l * 0.4) as i32 { b.madeira[1] } else { b.madeira[0] });
        }
        for d in [-1.0f32, 1.0] {
            let a = m.f(7.0) * (t * 2.4).sin().max(0.0) + 1.0;
            for q in 0..=a as i32 {
                let x = (cx + d * (l + q as f32)) as i32;
                s.set(x, y, tom(if v == 1 { &claro } else { &c }, if q == 0 { 1 } else if d < 0.0 { 3 } else { 2 }));
            }
        }
    }
    // Mastro, cordas e estacas.
    for y in topo as i32 - m.u(8.0)..topo as i32 + 2 {
        ret(&mut s, cx as i32 - m.m(1.0, 1), y, cx as i32 + m.m(2.0, 1), y + 1, b.madeira[3]);
    }
    for d in [-1.0f32, 1.0] {
        linha(&mut s, cx + d * meia * 0.72, base - m.f(24.0), cx + d * m.f(60.0), base - m.f(1.0), b.reboco[1]);
        ret(&mut s, (cx + d * m.f(60.0)) as i32 - 1, base as i32 - m.u(5.0), (cx + d * m.f(60.0)) as i32 + m.m(2.0, 1), base as i32 + 1, b.madeira[2]);
    }
    m.contorno(&mut s);
    let s = m.com_sombra(&s, cx, base - m.f(4.0), m.f(54.0), m.f(11.0));
    let (x, y) = (cx as i32, base as i32);
    Arte::nova(vec![s], 0, (x, y), vec![rect(x - meia as i32, y - m.u(34.0), x + meia as i32, y)])
}
