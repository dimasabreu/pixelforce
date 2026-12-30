//! Desenho das peças do atlas. Luz sempre do alto, à esquerda.
use crate::tema::{Cores, Estilo};
use pf_core::dither::hash;
use pf_core::Sprite;

pub(crate) struct Peca {
    pub nome: &'static str,
    pub fatias: Option<[i32; 4]>,
    pub estados: Vec<(&'static str, Sprite)>,
}

fn ret(s: &mut Sprite, x0: i32, y0: i32, x1: i32, y1: i32, c: u8) {
    for y in y0..y1 {
        for x in x0..x1 {
            s.set(x, y, c);
        }
    }
}

/// Carimba um desenho ASCII; `cor` traduz cada letra (0 = deixa como está).
pub(crate) fn carimbo(s: &mut Sprite, x0: i32, y0: i32, linhas: &str, cor: impl Fn(char) -> u8) {
    for (y, l) in linhas.lines().map(str::trim).filter(|l| !l.is_empty()).enumerate() {
        for (x, ch) in l.chars().enumerate() {
            let c = cor(ch);
            if c != 0 {
                s.set(x0 + x as i32, y0 + y as i32, c);
            }
        }
    }
}

/// Textura do miolo. Período 16 nos dois eixos, para repetir sem emenda.
pub(crate) fn miolo(c: &Cores, e: Estilo, x: i32, y: i32) -> u8 {
    let f = &c.fundo;
    match e {
        Estilo::Metal => {
            let (u, v) = ((x + y).rem_euclid(16), (x - y).rem_euclid(16));
            if u == 0 || v == 0 { f[2] } else if (u == 8) && (v == 8) { f[2] } else { f[1] }
        }
        Estilo::Madeira => {
            let (yy, xx) = (y.rem_euclid(8), x.rem_euclid(16));
            let fila = y.div_euclid(8).rem_euclid(2);
            if yy == 7 {
                c.painel[2]
            } else if yy == 0 {
                f[2]
            } else if (yy == 3 && (xx + fila * 7) % 16 < 9) || (yy == 5 && (xx + 5 + fila * 9) % 16 < 5) {
                f[2]
            } else {
                f[1]
            }
        }
        Estilo::Papel => {
            let h = hash(x.rem_euclid(16), y.rem_euclid(16), 5);
            if h > 0.965 { f[2] } else { f[1] }
        }
        Estilo::Tec => {
            let (xx, yy) = (x.rem_euclid(8), y.rem_euclid(8));
            if xx == 0 && yy == 0 { f[3] } else if y.rem_euclid(2) == 0 { f[2] } else { f[1] }
        }
        Estilo::Fofo => {
            // Bolinhas de 3 px em fileiras alternadas.
            let (xx, yy) = ((x + y.div_euclid(8).rem_euclid(2) * 8).rem_euclid(16), y.rem_euclid(8));
            let (dx, dy) = ((xx - 4).abs(), (yy - 4).abs());
            if dx + dy <= 1 { f[2] } else { f[1] }
        }
        Estilo::Gelo => {
            // Riscos de geada, inclinados e interrompidos.
            let (u, v) = ((x + y).rem_euclid(16), y.rem_euclid(16));
            match u {
                0 if v < 9 => f[2],
                1 if (2..6).contains(&v) => f[3],
                7 if (6..14).contains(&v) => f[2],
                _ => f[1],
            }
        }
        Estilo::Ferro => {
            // Malha: arcos em fileiras desencontradas.
            let (xx, yy) = ((x + y.div_euclid(4).rem_euclid(2) * 4).rem_euclid(8), y.rem_euclid(4));
            match (yy, xx) {
                (0, 3 | 4) | (1, 2 | 5) | (2, 1 | 6) => f[2],
                (3, 0 | 7) => c.painel[2],
                _ => f[1],
            }
        }
    }
}

/// Lado mais próximo da borda: 0 topo, 1 esquerda, 2 direita, 3 base; e a distância.
fn lado(x: i32, y: i32, w: i32, h: i32) -> (usize, i32) {
    let d = [y, x, w - 1 - x, h - 1 - y];
    let m = *d.iter().min().unwrap_or(&0);
    (d.iter().position(|&v| v == m).unwrap_or(0), m)
}

/// Moldura por perfil: para cada lado, a lista de cores de fora para dentro.
pub(crate) fn perfil(s: &mut Sprite, lados: [&[u8]; 4], dentro: impl Fn(i32, i32) -> u8) {
    perfil_redondo(s, 0, lados, dentro);
}

/// O mesmo perfil com os cantos em arco de raio `r`; fora do arco fica transparente.
fn perfil_redondo(s: &mut Sprite, r: i32, lados: [&[u8]; 4], dentro: impl Fn(i32, i32) -> u8) {
    let (w, h) = (s.w as i32, s.h as i32);
    for y in 0..h {
        for x in 0..w {
            let (l, d) = lado(x, y, w, h);
            let d = fundura(x, y, w, h, r).unwrap_or(d);
            let v = if d < 0 { 0 } else { lados[l].get(d as usize).copied().unwrap_or_else(|| dentro(x, y)) };
            s.set(x, y, v);
        }
    }
}

/// Dentro do canto arredondado: distância em px até a borda do arco (negativa fora dele). Fora do canto, None.
fn fundura(x: i32, y: i32, w: i32, h: i32, r: i32) -> Option<i32> {
    let (a, b) = (r - x.min(w - 1 - x), r - y.min(h - 1 - y));
    (a > 0 && b > 0).then(|| {
        let (a, b) = (a as f32 - 0.5, b as f32 - 0.5);
        (r as f32 - (a * a + b * b).sqrt()).floor() as i32
    })
}

pub(crate) fn arredondar(s: &mut Sprite, k: u8, n: i32) {
    // Corta os cantos em degraus e refaz o contorno por dentro.
    let (w, h) = (s.w as i32, s.h as i32);
    for y in 0..h {
        for x in 0..w {
            let (a, b) = (x.min(w - 1 - x), y.min(h - 1 - y));
            if a + b < n {
                s.set(x, y, 0);
            } else if a + b == n {
                s.set(x, y, k);
            }
        }
    }
}

/// Tom de um anel com relevo: a face de fora olha para a luz no alto-esquerda, a de dentro ao contrário.
pub(crate) fn luz(x: i32, y: i32) -> f32 {
    let r = ((x * x + y * y) as f32).sqrt().max(0.5);
    -(0.55 * x as f32 + 0.83 * y as f32) / r
}
pub(crate) fn passo(r: &[u8], lo: usize, hi: usize, l: f32) -> u8 {
    let t = ((l + 1.0) / 2.0).clamp(0.0, 0.999);
    r[(lo + (t * (hi - lo + 1) as f32) as usize).min(r.len() - 1)]
}

/// Broche de ouro com gema, 13x13, centrado em (cx, cy).
fn broche(s: &mut Sprite, cx: i32, cy: i32, c: &Cores) {
    for y in -6..=6 {
        for x in -6..=6 {
            let l = luz(x, y);
            let v = match x * x + y * y {
                0..=5 => match (x, y) {
                    (-1, -1) => c.gema[3],
                    (1, 1) | (0, 2) | (2, 0) => c.gema[2],
                    _ if x + y < 0 => c.gema[2],
                    _ => c.gema[1],
                },
                6..=8 => c.gema[0],
                9..=13 => c.k,
                14..=22 => passo(&c.ouro, 1, 3, -l),
                23..=32 => passo(&c.ouro, 1, 5, l),
                33..=44 => c.k,
                _ => continue,
            };
            s.set(cx + x, cy + y, v);
        }
    }
}

/// Janela principal com cantos trabalhados. Medida mínima 32x32; os cantos ocupam 16.
pub(crate) fn janela(c: &Cores, e: Estilo, w: i32, h: i32) -> Sprite {
    let mut s = Sprite::new(w as usize, h as usize);
    let (k, m, o, f) = (c.k, &c.mol, &c.ouro, &c.fundo);
    match e {
        Estilo::Papel => perfil(
            &mut s,
            [
                &[0, 0, k, m[3], m[2], m[1], k, f[0], f[2]],
                &[0, 0, k, m[2], m[2], m[1], k, f[0], f[2]],
                &[0, 0, k, m[0], m[1], m[2], k, f[2], f[3]],
                &[0, 0, k, m[0], m[1], m[2], k, f[0], f[2]],
            ],
            |x, y| miolo(c, e, x, y),
        ),
        Estilo::Fofo => perfil_redondo(
            &mut s,
            14,
            [
                &[0, 0, k, m[4], m[3], m[3], m[2], m[1], f[3]],
                &[0, 0, k, m[4], m[3], m[3], m[2], m[1], f[3]],
                &[0, 0, k, m[1], m[2], m[3], m[2], m[1], f[2]],
                &[0, 0, k, m[1], m[2], m[3], m[2], m[1], f[2]],
            ],
            |x, y| miolo(c, e, x, y),
        ),
        _ => perfil(
            &mut s,
            [
                &[0, 0, k, m[4], m[3], m[2], m[0], o[4], o[2], k, f[0]],
                &[0, 0, k, m[3], m[2], m[1], m[0], o[3], o[1], k, f[0]],
                &[0, 0, k, m[0], m[1], m[2], m[0], o[1], o[3], k],
                &[0, 0, k, m[0], m[1], m[2], m[0], o[1], o[3], k],
            ],
            |x, y| miolo(c, e, x, y),
        ),
    }
    if e == Estilo::Fofo {
        // Renda: ponto claro a cada 8 px no meio da moldura.
        for i in (16..w - 16).filter(|i| i % 8 == 3) {
            for y in [4, h - 6] {
                ret(&mut s, i, y, i + 2, y + 2, m[4]);
            }
        }
        for j in (16..h - 16).filter(|j| j % 8 == 3) {
            for x in [4, w - 6] {
                ret(&mut s, x, j, x + 2, j + 2, m[4]);
            }
        }
    } else if e != Estilo::Papel {
        // Rebite gravado no meio de cada trecho de 16 px.
        for i in (16..w - 16).filter(|i| i % 16 == 7) {
            for (y, claro, esc) in [(4, m[4], k), (h - 6, m[3], k)] {
                s.set(i, y, claro);
                s.set(i + 1, y, esc);
                s.set(i, y + 1, esc);
                s.set(i + 1, y + 1, m[0]);
            }
        }
        for j in (16..h - 16).filter(|j| j % 16 == 7) {
            for x in [4, w - 6] {
                s.set(x, j, m[4]);
                s.set(x + 1, j, k);
                s.set(x, j + 1, k);
                s.set(x + 1, j + 1, m[0]);
            }
        }
    } else {
        // Costura do couro: ponto claro a cada 4 px.
        for i in 0..w {
            for j in 0..h {
                let (l, d) = lado(i, j, w, h);
                let along = if l == 0 || l == 3 { i } else { j };
                if d == 4 && along % 4 < 2 {
                    s.set(i, j, if l == 0 || l == 1 { m[4] } else { m[3] });
                }
            }
        }
    }
    if e == Estilo::Gelo {
        // Pingentes sob o filete de cima, cada um com a luz à esquerda; repetem com o trecho de 16 px.
        for i in 10..w - 10 {
            for (j, l) in ["cbbcbbbcbbcbbbbc", "cb.cbb.cb.cbb.cb", ".b.cb..c..cb..cb", ".b..b......b...b"].iter().enumerate() {
                match l.as_bytes()[(i % 16) as usize] {
                    b'b' => s.set(i, 10 + j as i32, m[2]),
                    b'c' => s.set(i, 10 + j as i32, m[3]),
                    _ => {}
                }
            }
        }
    }
    cantos(&mut s, c, e, w, h);
    s
}

/// Desenho solto com contorno: `cor` diz o tom de cada ponto (None = fora), contado do centro (cx, cy).
fn figura(s: &mut Sprite, cx: i32, cy: i32, raio: i32, k: u8, cor: impl Fn(i32, i32) -> Option<u8>) {
    for y in -raio - 1..=raio + 1 {
        for x in -raio - 1..=raio + 1 {
            if let Some(v) = cor(x, y) {
                s.set(cx + x, cy + y, v);
            } else if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(a, b)| cor(x + a, y + b).is_some()) {
                s.set(cx + x, cy + y, k);
            }
        }
    }
}

/// Coração de 13x12 centrado em (cx, cy), sempre em pé.
fn coracaozinho(s: &mut Sprite, cx: i32, cy: i32, c: &Cores) {
    carimbo(s, cx - 6, cy - 5, "..kkk...kkk..\n.kddcckcccbk.\nkddccccccccbk\nkdcccccccccbk\nkccccccccccbk\nkcccccccccbbk\n.kcccccccbbk.\n..kcccccbbk..\n...kcccbbk...\n....kcbbk....\n.....kak.....\n......k......", |ch| match ch {
        'k' => c.k,
        'a'..='d' => c.gema[ch as usize - 'a' as usize],
        _ => 0,
    });
}

/// Três cristais que saem do canto para fora, cada um com uma face clara e outra escura. (sx, sy) aponta para fora.
fn cristais(s: &mut Sprite, cx: i32, cy: i32, sx: i32, sy: i32, c: &Cores) {
    let g = &c.gema;
    // (direção, comprimento, meia largura), do fundo para a frente.
    for (dx, dy, l, m) in [(1.0, -0.1, 9.5, 1.6), (-0.1, 1.0, 9.5, 1.6), (0.71, 0.71, 12.6, 2.4)] {
        let (dx, dy) = (dx * sx as f32, dy * sy as f32);
        // A face virada para o alto e a esquerda é a clara.
        let clara = if -dy * 0.55 + dx * 0.83 > 0.0 { 1.0 } else { -1.0 };
        figura(s, cx, cy, 13, c.k, |x, y| {
            let (x, y) = (x as f32, y as f32);
            let (t, p) = (x * dx + y * dy, (x * dy - y * dx) * clara);
            // Prisma: largura cheia no corpo, ponta no último terço.
            let larg = m * ((l - t) / (l * 0.38)).clamp(0.0, 1.0);
            (t >= -1.0 && t <= l && p.abs() <= larg).then(|| if p > larg * 0.45 { g[3] } else if p > -larg * 0.15 { g[2] } else { g[1] })
        });
    }
}

/// Cravo de ferro com quatro pontas e uma pedra no meio.
fn cravo(s: &mut Sprite, cx: i32, cy: i32, c: &Cores) {
    let (m, g) = (&c.mol, &c.gema);
    figura(s, cx, cy, 7, c.k, |x, y| {
        let (a, b) = (x.abs() as f32, y.abs() as f32);
        let ponta = a.min(b) <= (7.6 - a.max(b)) * 0.34;
        let r = x * x + y * y;
        (ponta || r <= 17).then(|| match r {
            0..=2 => if x + y < 0 { g[3] } else { g[2] },
            3..=5 => c.k,
            6..=17 => passo(m, 1, 4, luz(x, y)),
            // Ponta: uma aresta clara e outra escura, conforme o lado da luz.
            _ if x == 0 || y == 0 => if luz(x, y) > -0.2 { m[4] } else { m[2] },
            _ => if y < 0 || x < 0 { m[3] } else { m[1] },
        })
    });
}

/// Cantoneiras: folha de ouro que acompanha o filete e o broche por cima, ou o enfeite próprio do tema.
fn cantos(s: &mut Sprite, c: &Cores, e: Estilo, w: i32, h: i32) {
    let o = &c.ouro;
    if e == Estilo::Fofo {
        [(7, 7), (w - 8, 7), (7, h - 8), (w - 8, h - 8)].iter().for_each(|&(x, y)| coracaozinho(s, x, y, c));
        return;
    }
    for (fx, fy) in [(false, false), (true, false), (false, true), (true, true)] {
        let px = |x: i32, y: i32| (if fx { w - 1 - x } else { x }, if fy { h - 1 - y } else { y });
        // Folha ao longo das duas laterais, afinando até sumir no filete.
        let folha: [(i32, i32, usize); 13] = [
            (12, 9, 3), (13, 9, 3), (14, 9, 2), (12, 10, 1), (13, 10, 1), (12, 6, 3), (13, 6, 2),
            (11, 11, 4), (12, 12, 3), (13, 13, 1), (12, 11, 2), (10, 12, 2), (11, 12, 2),
        ];
        for (x, y, t) in folha.into_iter().filter(|_| e != Estilo::Gelo) {
            for (a, b) in [(x, y), (y, x)] {
                let (p, q) = px(a, b);
                let t = if fy && t > 1 { t - 1 } else { t };
                s.set(p, q, o[t]);
            }
        }
        let (cx, cy) = px(6, 6);
        match e {
            Estilo::Gelo => {
                let (cx, cy) = px(10, 10);
                cristais(s, cx, cy, if fx { 1 } else { -1 }, if fy { 1 } else { -1 }, c);
            }
            Estilo::Ferro => cravo(s, cx + if fx { -1 } else { 1 }, cy + if fy { -1 } else { 1 }, c),
            _ => broche(s, cx, cy, c),
        }
    }
}

/// Painel fino para dicas, listas e molduras secundárias (fatias de 6).
fn painel_fino(c: &Cores, e: Estilo) -> Sprite {
    let mut s = Sprite::new(28, 28);
    let (k, o, f) = (c.k, &c.ouro, &c.fundo);
    perfil(
        &mut s,
        [&[k, o[3], o[1], k, f[0]], &[k, o[3], o[1], k, f[0]], &[k, o[1], o[2], k], &[k, o[1], o[2], k]],
        |x, y| miolo(c, e, x, y),
    );
    arredondar(&mut s, k, 1);
    for (x, y) in [(2, 2), (24, 2), (2, 24), (24, 24)] {
        // Cravo 3x3 nos cantos.
        ret(&mut s, x - 1, y - 1, x + 3, y + 3, k);
        ret(&mut s, x, y, x + 2, y + 2, o[3]);
        s.set(x, y, o[5]);
        s.set(x + 1, y + 1, o[1]);
    }
    s
}

/// Área rebaixada: sombra em cima, luz embaixo.
fn recuo(c: &Cores) -> Sprite {
    let mut s = Sprite::new(16, 16);
    let (k, m, f) = (c.k, &c.mol, &c.fundo);
    perfil(&mut s, [&[m[0], k, f[0]], &[m[0], k, f[0]], &[m[2], k], &[m[3], k]], |_, _| f[0]);
    s.set(0, 0, 0);
    s.set(15, 0, 0);
    s.set(0, 15, 0);
    s.set(15, 15, 0);
    s
}

/// Botão 40x22. Margem de 2 px reservada para as marcas de foco; corpo de 17 px + 3 de espessura.
fn botao(c: &Cores, est: usize) -> Sprite {
    let (w, h) = (40, 22);
    let mut s = Sprite::new(w as usize, h as usize);
    let (k, o) = (c.k, &c.ouro);
    let b = if est == 3 { c.cinza } else { c.bot };
    let dy = if est == 2 { 3 } else { 0 };
    // Espessura embaixo (some quando pressionado).
    if est != 2 {
        let esp = if est == 3 { c.cinza[0] } else { o[0] };
        for y in 15..21 {
            for x in 2..w - 2 {
                let a = (x - 2).min(w - 3 - x) + (20 - y);
                if a >= 2 {
                    s.set(x, y, if y == 20 || a == 2 || x == 2 || x == w - 3 { k } else { esp });
                }
            }
        }
    }
    // Aro e face.
    let aro = match est {
        0 => [o[4], o[3], o[1], o[1]],
        1 => [o[5], o[4], o[3], o[3]],
        2 => [o[1], o[1], o[2], o[3]],
        _ => [c.cinza[3], c.cinza[3], c.cinza[2], c.cinza[2]],
    };
    let face = |y: i32| -> u8 {
        match (est, y) {
            (1, 2..=4) => b[4],
            (1, _) if y < 14 => b[3],
            (1, _) => b[2],
            (2, 2 | 3) => b[0],
            (2, _) => b[1],
            (_, 2) => b[3],
            (_, 3..=8) => b[2],
            (_, 9..=13) => b[1],
            _ => b[0],
        }
    };
    let (bw, bh) = (w - 4, 18);
    for y in 0..bh {
        for x in 0..bw {
            let a = x.min(bw - 1 - x);
            let q = a + y.min(bh - 1 - y);
            if q < 2 {
                continue;
            }
            let (l, d) = lado(x, y, bw, bh);
            let v = if d == 0 || q == 2 { k } else if d == 1 || q == 3 { aro[l] } else { face(y) };
            s.set(x + 2, y + dy, v);
        }
    }
    if est == 1 {
        // Foco: setas laterais e cantos claros, além da cor.
        for (x, sx) in [(0, 1), (w - 1, -1)] {
            for (i, r) in [(0, 2), (1, 1)] {
                for y in -r..=r {
                    s.set(x + i * sx, 9 + y, if y.abs() == r { k } else { o[5] });
                }
            }
        }
    }
    s
}

/// Casa de item. O miolo (8 a 13) é liso, porque é ele que se repete quando a casa cresce; o cadeado e a marca
/// de vaga são peças à parte, que `Kit::slot` põe no centro.
fn slot(c: &Cores, est: usize) -> Sprite {
    let mut s = Sprite::new(22, 22);
    let (k, m, o, f) = (c.k, &c.mol, &c.ouro, &c.fundo);
    let sel = est == 2;
    let l: [[u8; 3]; 4] = if sel {
        [[k, o[4], o[2]], [k, o[4], o[2]], [k, o[3], o[1]], [k, o[3], o[1]]]
    } else {
        [[k, m[1], k], [k, m[1], k], [k, m[2], k], [k, m[3], k]]
    };
    perfil(&mut s, [&l[0], &l[1], &l[2], &l[3]], |x, y| {
        // Distância à parede de dentro: a sombra se junta nos cantos.
        let (a, b) = (x.min(21 - x) - 3, y.min(21 - y) - 3);
        let canto = a + b < 3;
        match est {
            0 | 3 => if y == 3 || x == 3 { k } else { f[0] },
            1 => if a == 0 || b == 0 || canto { f[1] } else { f[2] },
            _ => if a == 0 || b == 0 || canto { f[3] } else { m[1] },
        }
    });
    for (x, y) in [(0, 0), (21, 0), (0, 21), (21, 21)] {
        s.set(x, y, 0);
    }
    if sel {
        for (x, y, sx, sy) in [(0, 0, 1, 1), (21, 0, -1, 1), (0, 21, 1, -1), (21, 21, -1, -1)] {
            for i in 0..6 {
                s.set(x + sx * i, y, o[5]);
                s.set(x, y + sy * i, o[5]);
                if i > 0 && i < 5 {
                    s.set(x + sx * i, y + sy, o[4]);
                    s.set(x + sx, y + sy * i, o[4]);
                }
            }
        }
    }
    s
}

/// Trilho de medidor: ponta de ouro, fundo escuro. O enchimento é desenhado por `barra`.
fn trilho(c: &Cores) -> Sprite {
    let mut s = Sprite::new(24, 12);
    let (k, o) = (c.k, &c.ouro);
    perfil(
        &mut s,
        [&[k, o[3], k], &[k, o[4], o[2], k], &[k, o[1], o[2], k], &[k, o[1], k]],
        |_, _| k,
    );
    for (x, y) in [(0, 0), (23, 0), (0, 11), (23, 11)] {
        s.set(x, y, 0);
    }
    s
}

/// Moldura vazada de retrato (o meio é transparente).
fn moldura(c: &Cores) -> Sprite {
    let mut s = Sprite::new(40, 40);
    let (k, m, o) = (c.k, &c.mol, &c.ouro);
    perfil(
        &mut s,
        [
            &[0, k, o[4], o[2], m[1], k],
            &[0, k, o[3], o[1], m[1], k],
            &[0, k, o[1], o[3], m[1], k],
            &[0, k, o[1], o[3], m[1], k],
        ],
        |_, _| 0,
    );
    for (cx, cy) in [(4, 4), (35, 4), (4, 35), (35, 35)] {
        for y in -4i32..=4 {
            for x in -4i32..=4 {
                let l = luz(x, y);
                let v = match x.abs() + y.abs() {
                    0 => c.gema[3],
                    1 => c.gema[if x + y < 0 { 2 } else { 1 }],
                    2 => k,
                    3 => passo(o, 1, 5, l),
                    4 => k,
                    _ => continue,
                };
                s.set(cx + x, cy + y, v);
            }
        }
    }
    s
}

/// Aro redondo vazado para o minimapa, com quatro cravos. O de 96 é o mesmo desenho com faixas mais largas,
/// para telas em que o de 68 ficaria perdido.
fn aro(c: &Cores, n: i32) -> Sprite {
    let mut s = Sprite::new(n as usize, n as usize);
    let (k, m, o) = (c.k, &c.mol, &c.ouro);
    let grosso = n as f32 / 68.0;
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = (2 * x - n + 1, 2 * y - n + 1);
            // Px da borda de fora para dentro.
            let e = (n as f32 / 2.0 - 1.6 - ((dx * dx + dy * dy) as f32).sqrt() / 2.0) / grosso;
            let l = luz(dx, dy);
            let v = match e {
                e if e < 0.0 => continue,
                e if e < 1.0 / grosso => k,
                e if e < 2.0 => passo(m, 1, 4, l),
                e if e < 3.1 => passo(m, 1, 3, l * 0.6),
                e if e < 4.1 => m[0],
                e if e < 5.2 => passo(o, 1, 4, l),
                e if e < 6.2 => passo(o, 1, 3, -l),
                e if e < 7.2 => k,
                _ => continue,
            };
            s.set(x, y, v);
        }
    }
    let (h, g) = (n / 2, if n > 80 { 1 } else { 0 });
    for (cx, cy) in [(h, 4 + g), (4 + g, h), (n - 5 - g, h), (h, n - 5 - g)] {
        for y in -5i32..=5 {
            for x in -5i32..=5 {
                let v = match x.abs() + y.abs() - g {
                    -1 | 0 => c.gema[3],
                    1 => c.gema[if x + y < 0 { 2 } else { 1 }],
                    2 => k,
                    3 => passo(o, 1, 5, luz(x, y)),
                    4 => k,
                    _ => continue,
                };
                s.set(cx + x, cy + y, v);
            }
        }
    }
    s
}

/// Placa de título com pontas em seta (altura fixa de 19).
fn placa(c: &Cores) -> Sprite {
    let (w, h) = (48i32, 19i32);
    let mut s = Sprite::new(w as usize, h as usize);
    let (k, o, [meio, borda]) = (c.k, &c.ouro, c.placa);
    for y in 0..h {
        let v = (y - 9).abs(); // distância ao meio: a ponta avança no centro
        let ini = v * 2 / 3;
        for x in 0..w {
            let a = x.min(w - 1 - x) - ini;
            if a < 0 {
                continue;
            }
            let d = a.min(y).min(h - 1 - y);
            let dir = x >= w / 2;
            let cor = match d {
                0 => k,
                1 => if y < 9 && a > 2 { o[4] } else if y <= 9 && !dir { o[4] } else if y < 9 { o[3] } else { o[1] },
                2 => if y < 9 { o[2] } else if y > 15 { o[3] } else { o[1] },
                3 => k,
                _ => if (5..=10).contains(&y) { meio } else { borda },
            };
            s.set(x, y, cor);
        }
    }
    for x0 in [5, w - 10] {
        carimbo(&mut s, x0, 7, "..e..\n.edb.\nedcba\n.cba.\n..a..", |ch| match ch {
            'a' => o[1],
            'b' => o[2],
            'c' => o[3],
            'd' => o[4],
            'e' => o[5],
            _ => 0,
        });
    }
    s
}

/// Etiqueta de nome: fita de tecido com filete.
fn etiqueta(c: &Cores) -> Sprite {
    let mut s = Sprite::new(24, 15);
    let (k, o, f) = (c.k, &c.ouro, &c.fita);
    perfil(&mut s, [&[k, o[4]], &[k, o[3]], &[k, o[1]], &[k, o[1]]], |_, y| match y {
        2 => f[3],
        3..=7 => f[2],
        _ => f[1],
    });
    arredondar(&mut s, k, 2);
    for (x, c) in [(1, o[4]), (22, o[2])] {
        s.set(x, 2, c);
        s.set(x, 12, o[1]);
    }
    s
}

/// Balão de fala claro; a ponta é a peça `balao_ponta`, que cobre as 3 últimas linhas dele.
fn balao(c: &Cores) -> Sprite {
    let mut s = Sprite::new(24, 24);
    let (k, p) = (c.k, &c.papel);
    perfil(&mut s, [&[k, p[3]], &[k, p[3]], &[k, p[1]], &[k, p[0], p[1]]], |_, _| p[2]);
    arredondar(&mut s, k, 3);
    for (x, y, c) in [(3, 1, p[3]), (1, 3, p[3]), (2, 2, p[3]), (21, 21, p[0]), (20, 21, p[0]), (2, 21, p[1])] {
        s.set(x, y, c);
    }
    s
}

fn ponta(c: &Cores) -> Sprite {
    let mut s = Sprite::new(11, 9);
    let (k, p) = (c.k, &c.papel);
    carimbo(&mut s, 0, 0, "..22222221.\n..2222221..\n.k222221k..\n.k22221k...\n..k221k....\n..k21k.....\n...k1k.....\n...kk......", |ch| match ch {
        'k' => k,
        '1' => p[1],
        '2' => p[2],
        _ => 0,
    });
    s
}

fn medalha(c: &Cores) -> Sprite {
    let mut s = Sprite::new(19, 19);
    for y in -9i32..=9 {
        for x in -9i32..=9 {
            let l = luz(x, y);
            let v = match x * x + y * y {
                0..=36 => c.placa[(y >= -2) as usize],
                37..=45 => c.k,
                46..=58 => passo(&c.ouro, 1, 3, -l),
                59..=72 => passo(&c.ouro, 1, 5, l),
                73..=90 => c.k,
                _ => continue,
            };
            s.set(9 + x, 9 + y, v);
        }
    }
    s
}

fn aba(c: &Cores, ativa: bool) -> Sprite {
    let mut s = Sprite::new(28, 18);
    let (k, o, b, f) = (c.k, &c.ouro, &c.bot, &c.fundo);
    let y0 = if ativa { 0 } else { 3 };
    for y in y0..18 {
        for x in 0..28 {
            let a = x.min(27 - x);
            let q = a + (y - y0);
            if q < 2 {
                continue;
            }
            let v = if a == 0 || y == y0 || q == 2 {
                k
            } else if y == y0 + 1 || q == 3 {
                if ativa { o[4] } else { c.mol[2] }
            } else if a == 1 {
                if ativa { if x < 14 { o[3] } else { o[1] } } else { c.mol[1] }
            } else if ativa {
                if y < 5 { b[2] } else { b[1] }
            } else if y < 8 { f[3] } else { f[1] };
            s.set(x, y, v);
        }
    }
    s
}

fn caixa(c: &Cores, marcada: bool, foco: bool) -> Sprite {
    let mut s = Sprite::new(13, 13);
    let (k, o, f) = (c.k, &c.ouro, &c.fundo);
    let (a, b) = if foco { (o[5], o[4]) } else { (o[2], o[3]) };
    perfil(&mut s, [&[k, a, k], &[k, a, k], &[k, b, k], &[k, b, k]], |_, _| f[0]);
    if marcada {
        carimbo(&mut s, 2, 0, ".........bk\n........bak\n.......bak.\nb.....bak..\nab...bak...\nkab.bak....\n.kabak.....\n..kak......\n...k.......", |ch| match ch {
            'a' => o[4],
            'b' => o[5],
            'k' => k,
            _ => 0,
        });
    }
    s
}

fn divisoria(c: &Cores) -> Sprite {
    let mut s = Sprite::new(40, 7);
    let (k, o) = (c.k, &c.ouro);
    for x in 0..40 {
        let a = x.min(39 - x);
        s.set(x, 3, if a < 3 { o[0] } else if a < 7 { o[1] } else { o[3] });
        if a >= 2 {
            s.set(x, 4, k);
        }
    }
    for x0 in [10, 25] {
        carimbo(&mut s, x0, 1, "..e..\n.edc.\nedcba", |ch| match ch { 'a' => o[1], 'b' => o[1], 'c' => o[2], 'd' => o[3], 'e' => o[4], _ => 0 });
        carimbo(&mut s, x0, 4, ".cba.\n..a..", |ch| match ch { 'a' => o[1], 'b' => o[2], 'c' => o[3], _ => 0 });
    }
    s
}

/// Brasão para o meio da borda superior da janela.
fn brasao(c: &Cores) -> Sprite {
    let mut s = Sprite::new(33, 13);
    let o = c.ouro;
    for (x, y, t) in asas() {
        let v = if t == 9 { c.k } else { o[t] };
        s.set(16 + x, y, v);
        let e = if t == 9 { c.k } else { o[(t + 1).min(5)] };
        s.set(16 - x, y, e);
    }
    for y in -5i32..=5 {
        for x in -5i32..=5 {
            let v = match x.abs() + y.abs() {
                0 | 1 => if x + y < 0 { c.gema[3] } else { c.gema[2] },
                2 => if x + y < 0 { c.gema[2] } else { c.gema[1] },
                3 => c.k,
                4 => passo(&o, 1, 5, luz(x, y)),
                5 => c.k,
                _ => continue,
            };
            s.set(16 + x, 6 + y, v);
        }
    }
    s
}

/// Metade direita das asas do brasão: (x a partir do centro, y, tom; 9 = contorno).
fn asas() -> Vec<(i32, i32, usize)> {
    let d = "....kkkkk........\n...kddddckkkk....\n...kcccccdddckkk.\n....kkbbbccccccck\n...kdckkkbbbbbkk.\n...kccccbkkkkk...\n....kkbbbbbk.....\n......kkkkk......";
    let mut v = vec![];
    for (y, l) in d.lines().enumerate() {
        for (x, ch) in l.chars().enumerate() {
            let t = match ch {
                'k' => 9,
                'b' => 1,
                'c' => 2,
                'd' => 3,
                _ => continue,
            };
            v.push((x as i32, y as i32 + 2, t));
        }
    }
    v
}

fn cursor(c: &Cores, est: usize) -> Sprite {
    let mut s = Sprite::new(16, 16);
    let d = match est {
        0 => "k...............\nkk..............\nkwk.............\nkwwk............\nkwwwk...........\nkwwwwk..........\nkwwwwpk.........\nkwwwwwpk........\nkwwwwwwpk.......\nkwwwwwppok......\nkwwpwwokkkk.....\nkwpkkwpk........\nkpk.kwwok.......\nkk...kwpk.......\nk....kwok.......\n......kk........",
        1 => ".....kk.........\n....kwwk........\n....kwpk........\n....kwpk........\n....kwpkkk......\n....kwpkwpkkk...\n.kk.kwpkwpkwpkk.\nkwwkkwpwwpwwpkpk\nkwwwkwwwwwwwwwpk\n.kwwwwwwwwwwwwpk\n..kwwwwwwwwwwwpk\n...kwwwwwwwwwpk.\n....kwwwwwwwppk.\n.....kwwwwwppk..\n.....kddddccbk..\n......kkkkkkk...",
        2 => "kkk.............\nkwwkk...........\nkwwwwk..........\n.kwwwpk.........\n.kwwwppk........\n..kwpppok.......\n...kppooek......\n....kkoekk..kk..\n......kkkek.kck.\n........kkekkdk.\n.........kkddkk.\n.......kkkdckk..\n.......kccckbbk.\n........kkkkabbk\n............kabk\n.............kk.",
        _ => ".....kkkkkk.....\n...kkuuuuuukk...\n..kuuttttttuuk..\n.kuttkkkkkkttuk.\n.kuttuk...kktsk.\nkutkkttk...kktsk\nkutk.kttk...ktsk\nkutk..kttk..ktsk\nkutk...kttk.ktsk\nkutk....kttkktsk\nkutkk....kttktsk\n.ktskk...ktttsk.\n.ktsskkkkkkssk..\n..kssssssssssk..\n...kkssssssk....\n.....kkkkkk.....",
    };
    let (p, o) = (&c.papel, &c.ouro);
    carimbo(&mut s, 0, 0, d, |ch| match ch {
        'k' => c.k,
        'w' => p[3],
        'p' => p[2],
        'o' => p[1],
        'e' => p[0],
        'a' => o[1],
        'b' => o[2],
        'c' => o[3],
        'd' => o[4],
        // Proibido é vermelho em qualquer tema.
        's' => c.perigo[1],
        't' => c.perigo[2],
        'u' => c.perigo[4],
        _ => 0,
    });
    s
}

fn seta(c: &Cores, dy: i32) -> Sprite {
    let mut s = Sprite::new(11, 9);
    let o = &c.ouro;
    carimbo(&mut s, 0, dy, "kkkkkkkkkkk\nkeeddddcccbk\n.kdddccccbk.\n..kdccccbk..\n...kcccbk...\n....kcbk....\n.....kk.....", |ch| match ch {
        'k' => c.k,
        'b' => o[2],
        'c' => o[3],
        'd' => o[4],
        'e' => o[5],
        _ => 0,
    });
    s
}

fn rolagem(c: &Cores, puxador: bool) -> Sprite {
    let mut s = Sprite::new(9, if puxador { 17 } else { 12 });
    let (k, m, o) = (c.k, &c.mol, &c.ouro);
    if puxador {
        perfil(&mut s, [&[k, o[4], o[3]], &[k, o[4], o[3]], &[k, o[1], o[2]], &[k, o[1], o[2]]], |_, _| o[3]);
        for y in [6, 8, 10] {
            ret(&mut s, 3, y, 6, y + 1, o[1]);
        }
        arredondar(&mut s, k, 1);
    } else {
        perfil(&mut s, [&[k, m[0]], &[k, m[0]], &[k, m[1]], &[k, m[2]]], |_, _| c.fundo[0]);
    }
    s
}

/// Enchimento de medidor: 4 tons, luz no topo. Repete na horizontal.
fn enchimento(r: &[u8; 4]) -> Sprite {
    let mut s = Sprite::new(8, 6);
    for y in 0..6 {
        ret(&mut s, 0, y, 8, y + 1, tom_barra(r, y, 6));
    }
    s
}

pub(crate) fn tom_barra(r: &[u8; 4], y: i32, h: i32) -> u8 {
    if h >= 4 && y == 0 {
        r[3]
    } else if y * 2 < h + (h >= 4) as i32 {
        r[2]
    } else if y == h - 1 && h >= 5 {
        r[0]
    } else {
        r[1]
    }
}

/// Até onde a moldura de cada peça avança: esquerda, topo, direita, base. O conteúdo fica para dentro disso.
pub(crate) fn conteudo(nome: &str) -> [i32; 4] {
    match nome {
        "painel" => [12; 4],
        "painel_fino" | "moldura" => [6; 4],
        "moldura_fina" => [4; 4],
        "recuo" => [3; 4],
        "placa" => [16, 2, 16, 2],
        "placa_grande" => [22, 2, 22, 2],
        "etiqueta" => [7, 1, 7, 1],
        "balao" | "dica" => [6, 3, 6, 3],
        "botao" => [8, 2, 8, 8],
        "slot" => [3; 4],
        "aba" => [4, 3, 4, 0],
        "linha_lista" => [4, 1, 4, 1],
        "tecla" => [3, 1, 3, 4],
        "barra_trilho" => [4, 3, 4, 3],
        "chefe_trilho" => [24, 8, 24, 8],
        "rolagem_trilho" => [1; 4],
        _ => [0; 4],
    }
}

pub(crate) fn todas(c: &Cores, e: Estilo, p: &pf_core::Palette) -> Vec<Peca> {
    let um = |nome, fatias, s| Peca { nome, fatias, estados: vec![("normal", s)] };
    let enche = |nome: &'static str, r: &str| um(nome, Some([1, 0, 1, 0]), enchimento(&crate::tema::tons(p, r)));
    let risco = divisoria(c);
    let controles = crate::controles::todas(c, p, &risco);
    let mut v = vec![
        um("painel", Some([16; 4]), janela(c, e, 48, 48)),
        um("painel_fino", Some([6; 4]), painel_fino(c, e)),
        um("recuo", Some([4; 4]), recuo(c)),
        um("moldura", Some([10; 4]), moldura(c)),
        um("aro_mapa", None, aro(c, 68)),
        um("aro_mapa_grande", None, aro(c, 96)),
        um("placa", Some([16, 9, 16, 9]), placa(c)),
        um("etiqueta", Some([6, 7, 6, 7]), etiqueta(c)),
        um("brasao", None, brasao(c)),
        um("medalha", None, medalha(c)),
        um("divisoria", Some([16, 3, 16, 3]), risco),
        um("balao", Some([8; 4]), balao(c)),
        um("balao_ponta", None, ponta(c)),
        Peca { nome: "botao", fatias: Some([8, 9, 8, 12]), estados: vec![("normal", botao(c, 0)), ("foco", botao(c, 1)), ("pressionado", botao(c, 2)), ("desativado", botao(c, 3))] },
        Peca { nome: "slot", fatias: Some([8; 4]), estados: vec![("vazio", slot(c, 0)), ("ocupado", slot(c, 1)), ("selecionado", slot(c, 2)), ("bloqueado", slot(c, 3))] },
        Peca { nome: "aba", fatias: Some([6, 8, 6, 4]), estados: vec![("ativa", aba(c, true)), ("inativa", aba(c, false))] },
        Peca { nome: "caixa", fatias: None, estados: vec![("vazia", caixa(c, false, false)), ("marcada", caixa(c, true, false)), ("vazia_foco", caixa(c, false, true)), ("marcada_foco", caixa(c, true, true))] },
        Peca { nome: "cursor", fatias: None, estados: vec![("normal", cursor(c, 0)), ("clicavel", cursor(c, 1)), ("ataque", cursor(c, 2)), ("proibido", cursor(c, 3))] },
        Peca { nome: "seta", fatias: None, estados: vec![("alta", seta(c, 0)), ("baixa", seta(c, 1))] },
        um("rolagem_trilho", Some([3; 4]), rolagem(c, false)),
        um("rolagem_puxador", Some([3, 6, 3, 6]), rolagem(c, true)),
        um("barra_trilho", Some([5, 4, 5, 4]), trilho(c)),
        enche("barra_vida", "vida"),
        enche("barra_mana", "mana"),
        enche("barra_vigor", "vigor"),
        enche("barra_xp", "xp"),
        enche("barra_chefe", "perigo"),
    ];
    v.extend(controles);
    v
}
