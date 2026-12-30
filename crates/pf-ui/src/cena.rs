//! O que fica atrás ou dentro da interface de exemplo: a cripta com tochas, o retrato sobre o clarão e o mapinha.
use crate::desenho::Arte;
use crate::icones::icone;
use crate::pecas::carimbo;
use crate::tema::{cores_hex, tons, Cores};
use crate::Kit;
use pf_core::dither::{hash, Dither};
use pf_core::{Palette, Rect, Res, Rgb, Sprite};

/// Vão entre pilares; no meio de cada pilar fica uma tocha.
const VAO: i32 = 152;

/// Linha em que a parede da cripta encontra o piso. Em tela em pé o piso sobe, para a cena caber acima da interface.
pub fn chao_da_cripta(w: i32, h: i32) -> i32 {
    if h > w { h * 2 / 5 } else { h * 158 / 270 }
}

/// Cripta de tela cheia em qualquer tamanho, iluminada pelas tochas.
pub fn cripta(w: i32, h: i32) -> Res<Arte> {
    let mut pal = Palette::default();
    let mut s = Sprite::new(w.max(1) as usize, h.max(1) as usize);
    let chao = chao_da_cripta(w, h);
    let tochas: Vec<i32> = (0..).map(|i| 12 + i * VAO).take_while(|&x| x < w + 40).collect();
    cenario(&mut s, &mut pal, chao, &tochas.iter().map(|&x| (x as f32, chao as f32 - 72.0, 112.0)).collect::<Vec<_>>());
    for x in tochas {
        tocha(&mut s, &mut pal, x, chao - 66)?;
    }
    Ok((s, pal))
}

/// Parede de blocos e piso de lajes, escurecidos pela distância às luzes (x, y, alcance).
pub(crate) fn cenario(s: &mut Sprite, pal: &mut Palette, chao: i32, luzes: &[(f32, f32, f32)]) {
    let k = pal.add_ramp("cena", &cores_hex("0b0913 121020 1b1832 272346 393160 56456f 80586a ab7560"), 0.0);
    let rampa = pal.ramps[k].idx.clone();
    let n = rampa.len() as f32;
    let meio = s.w as i32 / 2;
    for y in 0..s.h as i32 {
        for x in 0..s.w as i32 {
            let luz: f32 = luzes
                .iter()
                .map(|&(lx, ly, a)| {
                    let (dx, dy) = (x as f32 - lx, (y as f32 - ly) * 1.1);
                    (1.0 - (dx * dx + dy * dy).sqrt() / a).max(0.0).powf(1.5)
                })
                .fold(0.0, |a, b| (a * a + b * b).sqrt());
            // Material: 0 fresta .. 1 aresta clara. A parede conta a altura a partir do chão, para o capitel
            // e a base do pilar caírem no mesmo lugar em qualquer resolução.
            let m = if y < chao { parede(x, y - chao + 158) } else { piso(x - meio, y - chao) };
            let base = 0.12 + 0.12 * m + luz * (0.22 + 0.66 * m);
            let sombra = if (chao..chao + 4).contains(&y) { 0.7 } else { 1.0 };
            let t = (base * sombra).clamp(0.0, 0.98) * (n - 1.0);
            let q = Dither::Xadrez.pick(t.fract(), x, y) as usize;
            s.set(x, y, rampa[(t as usize + q).min(rampa.len() - 1)]);
        }
    }
}

/// `y` conta com o piso em 158.
fn parede(x: i32, y: i32) -> f32 {
    const CHAO: i32 = 158;
    // Pilar com capitel e base.
    let p = (x - 148).rem_euclid(VAO);
    if p < 32 {
        let larg = if y < 74 || y > CHAO - 12 { 0 } else { 4 };
        if p >= larg && p < 32 - larg {
            if [73, 74, CHAO - 12, CHAO - 1].contains(&y) {
                return 0.0;
            }
            if y == 72 || y == CHAO - 11 || y == 75 {
                return 1.0;
            }
            let u = (p - larg) as f32 / (31 - 2 * larg) as f32;
            if (y - 74).rem_euclid(26) == 0 && larg > 0 {
                return 0.05;
            }
            return [0.35, 0.9, 0.95, 0.8, 0.6, 0.45, 0.3, 0.1][((u * 8.0) as usize).min(7)];
        }
        if larg > 0 {
            return 0.05;
        }
    }
    let fila = y.div_euclid(12);
    let xx = x + if fila % 2 == 0 { 0 } else { 13 };
    let (bx, by, col) = (xx.rem_euclid(26), y.rem_euclid(12), xx.div_euclid(26));
    let sorte = hash(col, fila, 3);
    if by == 11 || bx == 25 {
        return 0.0;
    }
    let tom = 0.32 + 0.3 * sorte;
    if by == 0 || bx == 0 {
        return tom + 0.28;
    }
    if by == 10 || bx == 24 {
        return tom - 0.2;
    }
    // Lascas em alguns blocos.
    let lx = 6 + (sorte * 11.0) as i32;
    if sorte > 0.55 && (bx - lx).abs() + (by - 5).abs() < 2 {
        return if by < 5 { 0.05 } else { tom + 0.2 };
    }
    tom
}

/// Lajes em perspectiva, com `x` a partir do meio da tela: filas mais altas perto da câmera, juntas abrindo do centro.
fn piso(x: i32, y: i32) -> f32 {
    const FILAS: [i32; 10] = [0, 6, 15, 27, 42, 62, 90, 126, 172, 230];
    let f = FILAS.iter().rposition(|&v| y >= v).unwrap_or(0);
    let esc = 1.0 + y as f32 / 60.0;
    let u = x as f32 / esc + if f % 2 == 0 { 0.0 } else { 17.0 };
    let (col, fx) = ((u / 34.0).floor(), u.rem_euclid(34.0));
    if y == FILAS[f] || fx < 1.0 / esc {
        return 0.0;
    }
    let tom = 0.42 + 0.26 * hash(col as i32, f as i32, 11);
    if y == FILAS[f] + 1 { tom + 0.3 } else { tom }
}

pub(crate) fn tocha(s: &mut Sprite, pal: &mut Palette, x: i32, y: i32) -> Res<()> {
    let f = icone("fogo", pal)?;
    let [k, m1, m2, o1, o2] = [[15, 12, 22], [79, 44, 39], [121, 70, 51], [185, 122, 53], [246, 217, 101]].map(|c| pal.ensure(c, 0.0));
    carimbo(s, x - 5, y, "kkkkkkkkkkk\nkeddddcccck\n.kccccbbbk.\n..knmmmmk..\n..knmmmmk..\n...knmmk...\n...knmmk...\n...keddk...\n...knmmk...\n....knk....\n....knk....\n.....k.....", |ch| match ch {
        'k' => k,
        'm' => m1,
        'n' => m2,
        'b' | 'c' => o1,
        'd' | 'e' => o2,
        _ => 0,
    });
    s.blit(&f, x - 8, y - 14);
    Ok(())
}

/// Clarão pontilhado do tema, mais forte atrás da cabeça.
pub(crate) fn clarao(s: &mut Sprite, c: &Cores, a: Rect) {
    let (cx, cy) = ((a.x0 + a.x1) / 2, a.y0 + a.h() * 2 / 5);
    let raio = (a.w().max(a.h() * 3 / 4)) as f32 * 0.62;
    for y in a.y0..a.y1 {
        for x in a.x0..a.x1 {
            let d = (((x - cx).pow(2) + (y - cy).pow(2)) as f32).sqrt() / raio;
            let t = (1.0 - d).clamp(0.0, 1.0) * 2.6;
            let i = (t as usize + Dither::Xadrez.pick(t.fract(), x, y) as usize).min(2);
            s.set(x, y, [c.k, c.bot[0], c.bot[1]][i]);
        }
    }
}

/// Figura encapuzada para quando não há retrato: capuz, sombra do rosto e dois olhos.
pub(crate) fn encapuzado(s: &mut Sprite, c: &Cores, a: Rect) {
    let cx = (a.x0 + a.x1) / 2;
    for y in a.y0..a.y1 {
        for x in a.x0..a.x1 {
            let (dx, dy) = ((x - cx) as f32 / a.w() as f32, (y - a.y0) as f32 / a.h() as f32);
            let capuz = dx.abs() < 0.30 * ((dy - 0.12).max(0.0) / 0.4).sqrt().min(1.0) || (dy > 0.62 && dx.abs() < 0.3 + (dy - 0.62) * 0.6);
            let rosto = (dx / 0.17).powi(2) + ((dy - 0.47) / 0.17).powi(2) < 1.0;
            if rosto {
                s.set(x, y, c.k);
            } else if capuz {
                s.set(x, y, if dx < -0.12 { c.mol[2] } else if dx > 0.14 { c.mol[0] } else { c.mol[1] });
            }
        }
    }
    for d in [-3, 2] {
        s.set(cx + d, a.y0 + a.h() / 2 - 1, c.gema[3]);
        s.set(cx + d + 1, a.y0 + a.h() / 2 - 1, c.gema[2]);
    }
}

/// Personagem dentro do quadro do retrato, em tamanho nativo. De corpo inteiro, pisa no chão perto da base;
/// de busto, `topo` diz em que linha do quadro ele começa (negativo corta a ponta do chapéu).
pub fn retrato(kit: &Kit, heroi: Option<&Arte>, w: i32, h: i32, topo: Option<i32>) -> Arte {
    let c = Cores::ler(&kit.palette);
    let mut pal = kit.palette.clone();
    let mut s = Sprite::new(w.max(1) as usize, h.max(1) as usize);
    let a = Rect { x0: 0, y0: 0, x1: w, y1: h };
    clarao(&mut s, &c, a);
    let Some((p, q)) = heroi else {
        encapuzado(&mut s, &c, a);
        return (s, pal);
    };
    let mapa: Vec<u8> = (0..=255u8).map(|i| if i == 0 || i as usize >= q.colors.len() || !p.px.contains(&i) { 0 } else { pal.ensure(q.rgb(i), 0.0) }).collect();
    let b = p.bbox().unwrap_or(a);
    let corpo = topo.is_none();
    let topo = topo.unwrap_or_else(|| (h - (h / 14).max(3) - b.h()).max(2));
    // Centrado pelo peso do corpo: arma estendida e capa não empurram a pessoa para o lado.
    let (soma, n) = (b.x0..b.x1).flat_map(|x| (b.y0..b.y1).map(move |y| (x, y))).filter(|&(x, y)| p.opaque(x, y)).fold((0i64, 0i64), |a, q| (a.0 + q.0 as i64, a.1 + 1));
    let dx = w / 2 - (soma / n.max(1)) as i32;
    let dx = if b.w() <= w - 4 { dx.clamp(2 - b.x0, w - 2 - b.x1) } else { dx };
    if corpo {
        // Chão: sem ele o corpo boia no meio do quadro.
        let (cy, rx, ry) = ((topo + b.h() - 2) as f32, b.w() as f32 * 0.5, (h as f32 / 26.0).max(2.5));
        for y in 0..h {
            for x in 0..w {
                if ((x as f32 + 0.5 - w as f32 / 2.0) / rx).powi(2) + ((y as f32 + 0.5 - cy) / ry).powi(2) <= 1.0 {
                    s.set(x, y, c.k);
                }
            }
        }
    }
    for y in b.y0..b.y1 {
        for x in b.x0..b.x1 {
            let v = mapa[p.get(x, y) as usize];
            if v != 0 {
                s.set(x + dx, y - b.y0 + topo, v);
            }
        }
    }
    (s, pal)
}

const MAPA: &str = "
..............................
.......#######................
.......#ooooo#....######......
.......#ooooo######oooo#......
.......#ooooooooooooooo#......
.......#ooooo######oooo#......
.......###o###....#oooo#......
.........#o#......###o##......
.........#o#........#o#.......
...#######o##########o####....
...#ooooooooooo#oooooooooo#...
...#ooooooooooo#ooooooooooo#..
...#ooooooooooooooooooooooo#..
...#ooooooooooo#oooo~~~oooo#..
...#ooooooooooo#ooo~~~~~ooo#..
...######o######ooo~~~~~ooo#..
........#o#....#oooo~~~oooo#..
........#o#....######o#####...
...######o####......#o#.......
...#ooooooooo#......#o#.......
...#ooooooooo########o##......
...#oooooooooooooooooooo#.....
...#ooooooooo##########o#.....
...###########........###.....
..............................";

/// Mapinha redondo de exemplo, com o jogador, a saída e três inimigos. `lado` é o do aro; o mapa fica dentro.
pub fn minimapa(kit: &Kit, lado: i32) -> Arte {
    let c = Cores::ler(&kit.palette);
    let mut s = Sprite::new(lado.max(1) as usize, lado.max(1) as usize);
    desenhar_mapa(&mut s, kit, &c, 0, 0, lado);
    (s, kit.palette.clone())
}

pub(crate) fn desenhar_mapa(s: &mut Sprite, kit: &Kit, c: &Cores, x: i32, y: i32, lado: i32) {
    let agua = tons::<4>(&kit.palette, "mana");
    let g: Vec<&[u8]> = MAPA.trim().lines().map(str::as_bytes).collect();
    // Casa de 2 px no aro de 68; em aro maior a casa cresce em px inteiros.
    let casa = (lado / 34).max(1);
    let raio = lado - 15;
    for j in 0..lado {
        for i in 0..lado {
            let (dx, dy) = (2 * i - lado + 1, 2 * j - lado + 1);
            if dx * dx + dy * dy > raio * raio {
                continue;
            }
            let (gx, gy) = ((i - (lado - 30 * casa) / 2).div_euclid(casa), (j - (lado - 25 * casa) / 2).div_euclid(casa));
            let v = match g.get(gy as usize).and_then(|l| l.get(gx as usize)) {
                Some(b'o') => c.mol[2],
                Some(b'#') => c.mol[4],
                Some(b'~') => if (i / casa + j / (casa - 1).max(1)) % 4 == 0 { agua[2] } else { agua[1] },
                _ => if (i + j) % 8 == 0 { c.mol[0] } else { c.k },
            };
            s.set(x + i, y + j, v);
        }
    }
    // Marcas no centro das casas do mapa, para acompanhar o tamanho dele.
    let em = |gx: i32, gy: i32| (x + (lado - 30 * casa) / 2 + gx * casa, y + (lado - 25 * casa) / 2 + gy * casa);
    for (m, gx, gy) in [(Marca::Jogador, 9, 11), (Marca::Saida, 21, 4), (Marca::Inimigo, 19, 11), (Marca::Inimigo, 25, 14), (Marca::Inimigo, 8, 21)] {
        marcar(s, kit, c, m, em(gx, gy));
    }
}

/// Quem aparece no mapinha.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marca {
    Jogador,
    Saida,
    Achado,
    Inimigo,
}

fn marcar(s: &mut Sprite, kit: &Kit, c: &Cores, m: Marca, (x, y): (i32, i32)) {
    let verm = tons::<4>(&kit.palette, "vida");
    let (d, a, b) = match m {
        Marca::Jogador => ("...k...\n..kak..\n..kak..\n.kaabk.\n.kabbk.\nkabkbbk\nkkk.kkk", c.papel[3], c.papel[1]),
        Marca::Saida => ("..k..\n.kak.\nkaabk\n.kbk.\n..k..", c.ouro[5], c.ouro[3]),
        Marca::Achado => ("kkkkk\nkaaak\nkbkbk\nkaaak\nkkkkk", c.ouro[5], c.ouro[2]),
        Marca::Inimigo => (".kk.\nkabk\nkbbk\n.kk.", verm[3], verm[2]),
    };
    let l = d.lines().next().map_or(0, str::len) as i32;
    carimbo(s, x - l / 2, y - l / 2, d, |ch| match ch {
        'k' => c.k,
        'a' => a,
        'b' => b,
        _ => 0,
    });
}

/// Um mapa de verdade para o mapinha: a cor de cada pixel dele e quem aparece, nas mesmas casas.
#[derive(Clone, Debug, Default)]
pub struct Miniatura {
    pub w: i32,
    pub h: i32,
    pub cores: Vec<Rgb>,
    pub marcas: Vec<(Marca, i32, i32)>,
}

/// Mapinha redondo de um mapa, com o jogador no meio: só perto da beira do mapa ele sai do centro.
pub fn minimapa_de(kit: &Kit, lado: i32, m: &Miniatura) -> Arte {
    let c = Cores::ler(&kit.palette);
    let mut pal = kit.palette.clone();
    let mut s = Sprite::new(lado.max(1) as usize, lado.max(1) as usize);
    let raio = (lado - 15) / 2;
    let eu = m.marcas.iter().find(|q| q.0 == Marca::Jogador).map_or((m.w / 2, m.h / 2), |q| (q.1, q.2));
    let meio = |p: i32, t: i32| if t > 2 * raio { p.clamp(raio, t - raio) } else { t / 2 };
    // O mapa é quadrado e o mapinha, redondo: no canto do mapa o jogador cairia fora do círculo.
    let (mut cx, mut cy) = (meio(eu.0, m.w), meio(eu.1, m.h));
    let (d, cabe) = (((eu.0 - cx) as f32).hypot((eu.1 - cy) as f32), (raio - 7) as f32);
    if d > cabe {
        let k = 1.0 - cabe / d;
        (cx, cy) = (cx + ((eu.0 - cx) as f32 * k).round() as i32, cy + ((eu.1 - cy) as f32 * k).round() as i32);
    }
    let (ox, oy) = (cx - lado / 2, cy - lado / 2);
    let dentro = |i: i32, j: i32, r: i32| { let (dx, dy) = (2 * i - lado + 1, 2 * j - lado + 1); dx * dx + dy * dy <= 4 * r * r };
    for j in 0..lado {
        for i in (0..lado).filter(|&i| dentro(i, j, raio)) {
            let (x, y) = (ox + i, oy + j);
            let v = if x >= 0 && y >= 0 && x < m.w && y < m.h { pal.ensure(m.cores[(y * m.w + x) as usize], 0.03) } else if (i + j) % 8 == 0 { c.mol[0] } else { c.k };
            s.set(i, j, v);
        }
    }
    // O jogador por último, por cima de tudo.
    let mut l: Vec<_> = m.marcas.iter().map(|q| (q.0, (q.1 - ox, q.2 - oy))).filter(|q| dentro(q.1 .0, q.1 .1, raio - 3)).collect();
    l.sort_by_key(|q| q.0 == Marca::Jogador);
    l.into_iter().for_each(|(k, p)| marcar(&mut s, kit, &c, k, p));
    (s, pal)
}
