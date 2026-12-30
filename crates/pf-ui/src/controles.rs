//! Peças de controle e de aviso: chave, deslizante, teclas, botões de controle, corações, setas, dica, barra de chefe.
use crate::fonte::{largura, texto, Fonte};
use crate::pecas::{arredondar, carimbo, luz, passo, perfil, Peca};
use crate::tema::{tons, Cores};
use crate::Kit;
use pf_core::{Palette, Rect, Sprite, N8};

/// Fila de corações ou estrelas, com 1 px entre um e outro. `valor` aceita meio (2.5 = dois cheios e um pela metade).
pub fn marcas(out: &mut Sprite, kit: &Kit, estilo: &str, x: i32, y: i32, valor: f32, maximo: f32) {
    let (peca, e) = if estilo == "estrela" { ("estrela", ["cheia", "meia", "vazia"]) } else { ("coracao", ["cheio", "meio", "vazio"]) };
    let (w, h) = kit.medida(peca).unwrap_or((15, 13));
    for i in 0..maximo.ceil().clamp(0.0, 99.0) as i32 {
        let k = valor - i as f32;
        let nome = format!("{peca}:{}", if k >= 0.75 { e[0] } else if k >= 0.25 { e[1] } else { e[2] });
        let x = x + i * (w + 1);
        kit.painel(out, &nome, Rect { x0: x, y0: y, x1: x + w, y1: y + h });
    }
}

/// Controle deslizante com o punho em `valor`, de 0 a 1. O punho anda dentro do trilho: nas pontas encosta na borda.
pub fn deslizante(out: &mut Sprite, kit: &Kit, area: Rect, valor: f32, foco: bool) {
    let y = area.y0 + (area.h() - 7) / 2;
    kit.painel(out, "deslizante_trilho", Rect { y0: y, y1: y + 7, ..area });
    // Corta a fração, como o controle da Godot: o punho cai no mesmo pixel.
    let px = area.x0 + ((area.w() - 11) as f32 * valor.clamp(0.0, 1.0)) as i32;
    kit.painel(out, "deslizante_cheio", Rect { x0: area.x0 + 2, y0: y + 2, x1: px + 5, y1: y + 5 });
    let y = area.y0 + (area.h() - 15) / 2;
    kit.painel(out, if foco { "deslizante_puxador:foco" } else { "deslizante_puxador" }, Rect { x0: px, y0: y, x1: px + 11, y1: y + 15 });
}

/// Barra de rolagem vertical. `maximo` conta quantos trechos à vista existem no total e `valor` onde este começa.
pub fn rolagem(out: &mut Sprite, kit: &Kit, area: Rect, valor: f32, maximo: f32) {
    kit.painel(out, "rolagem_trilho", area);
    let total = maximo.max(1.0);
    // A conta da Godot: 17 px de punho mais a parte à vista do que sobra do trilho.
    let livre = (area.h() - 17).max(0) as f32;
    let h = (livre / total + 17.0).round() as i32;
    let y = area.y0 + (livre * (valor / total).clamp(0.0, 1.0)).round() as i32;
    kit.painel(out, "rolagem_puxador", Rect { y0: y, y1: y + h, ..area });
}

/// Desenho ASCII do tamanho do próprio texto.
fn arte(linhas: &str, cor: impl Fn(char) -> u8) -> Sprite {
    let l: Vec<&str> = linhas.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let mut s = Sprite::new(l.iter().map(|l| l.len()).max().unwrap_or(1), l.len());
    carimbo(&mut s, 0, 0, linhas, cor);
    s
}

/// Letras comuns a todos os desenhos daqui: k contorno, a..f ouro do escuro ao claro.
fn ouro(c: &Cores) -> impl Fn(char) -> u8 + '_ {
    move |ch| match ch {
        'k' => c.k,
        'a'..='f' => c.ouro[ch as usize - 'a' as usize],
        _ => 0,
    }
}

/// Disco com relevo: contorno, corpo em dois tons e um crescente de luz no alto, à esquerda.
fn disco(s: &mut Sprite, cx: f32, cy: f32, raio: f32, k: u8, r: &[u8]) {
    let n = r.len() - 1;
    for y in 0..s.h as i32 {
        for x in 0..s.w as i32 {
            let (dx, dy) = (x as f32 - cx, y as f32 - cy);
            let d = (dx * dx + dy * dy).sqrt();
            if d > raio + 0.35 {
                continue;
            }
            let l = -(0.55 * dx + 0.83 * dy) / raio;
            let v = if d > raio - 0.75 { k } else if d > raio - 1.9 && l > 0.45 { r[n] } else if l > -0.25 { r[n - 1] } else { r[n.saturating_sub(2)] };
            s.set(x, y, v);
        }
    }
}

fn coracao(c: &Cores, p: &Palette, est: usize) -> Sprite {
    let r: [u8; 4] = tons(p, "vida");
    let mut s = arte(
        "..kkkk...kkkk..\n.kuuttk.kttttk.\nkuuttttkttttssk\nkutttttttttttsk\nkutttttttttttsk\nktttttttttttssk\nkttttttttttsssk\n.kttttttttsssk.\n..kttttttsssk..\n...kttttsssk...\n....kttsssk....\n.....kssrk.....\n......kkk......",
        |ch| match ch {
            'k' => c.k,
            'u' => r[3],
            't' => r[2],
            's' => r[1],
            'r' => r[0],
            _ => 0,
        },
    );
    // Vazio e metade: a parte sem vida vira um fundo cavado, com a sombra em cima.
    if est > 0 {
        esvaziar(&mut s, c, if est == 1 { 7 } else { 0 });
    }
    s
}

fn estrela(c: &Cores, p: &Palette, est: usize) -> Sprite {
    let r: [u8; 4] = tons(p, "estrela");
    let mut s = arte(
        ".......k.......\n......kek......\n.....keeck.....\n.....keeck.....\nkkkkkeeddckkkkk\nkeeeeeddddddcck\n.kedddddddddck.\n..kdddddddcck..\n...kddddddck...\n..kdddddddcck..\n..kdddckcdcbk..\n.kdddck.kccbbk.\n.kdckk...kkcbk.\n.kkk.......kkk.",
        |ch| match ch {
            'k' => c.k,
            'b' => r[0],
            'c' => r[1],
            'd' => r[2],
            'e' => r[3],
            _ => 0,
        },
    );
    if est > 0 {
        esvaziar(&mut s, c, if est == 1 { 7 } else { 0 });
    }
    s
}

/// Da coluna `x0` em diante, troca o recheio por um vão escuro.
fn esvaziar(s: &mut Sprite, c: &Cores, x0: i32) {
    let antes = s.clone();
    for y in 0..s.h as i32 {
        for x in x0..s.w as i32 {
            let v = antes.get(x, y);
            if v != 0 && v != c.k {
                let topo = antes.get(x, y - 1) == c.k || antes.get(x - 1, y) == c.k;
                let base = antes.get(x, y + 1) == c.k || antes.get(x + 1, y) == c.k;
                s.set(x, y, if topo { c.cinza[0] } else if base { c.cinza[2] } else { c.cinza[1] });
            }
        }
    }
}

/// Seta cheia de seleção, com a ponta para a direita; `volta` espelha.
fn seta_lado(c: &Cores, volta: bool) -> Sprite {
    let s = arte(
        "kk........\nkfkk......\nkfeekk....\nkfeeedkk..\nkeeeeeddkk\nkeeedddcck\nkeddddcckk\nkdddcckk..\nkdcckk....\nkckk......\nkk........",
        ouro(c),
    );
    if volta { s.flip_h() } else { s }
}

/// Chave liga/desliga. Além da cor, muda o lado do botão e a marca (traço ou círculo).
fn chave(c: &Cores, p: &Palette, ligada: bool, foco: bool) -> Sprite {
    let (w, h) = (30i32, 15i32);
    let mut s = Sprite::new(w as usize, h as usize);
    let v: [u8; 4] = tons(p, "vigor");
    let (esc, meio) = if ligada { (v[0], v[1]) } else { (c.cinza[0], c.cinza[1]) };
    let raio = 7.0f32;
    for y in 0..h {
        for x in 0..w {
            let cx = (x as f32).clamp(raio, w as f32 - 1.0 - raio);
            let d = ((x as f32 - cx).powi(2) + (y as f32 - 7.0).powi(2)).sqrt();
            let t = match d {
                d if d > 7.35 => continue,
                d if d > 6.3 => c.k,
                d if d > 5.2 => if foco { c.ouro[5] } else if y < 7 { c.ouro[3] } else { c.ouro[1] },
                d if d > 4.2 => c.k,
                _ => if y < 6 { esc } else { meio },
            };
            s.set(x, y, t);
        }
    }
    if ligada {
        carimbo(&mut s, 8, 5, "x\nx\nx\nx\nx", |_| v[3]);
    } else {
        carimbo(&mut s, 18, 5, ".xx.\nx..x\nx..x\nx..x\n.xx.", |ch| if ch == 'x' { c.cinza[3] } else { 0 });
    }
    disco(&mut s, if ligada { 22.0 } else { 7.0 }, 7.0, 7.0, c.k, &if foco { [c.ouro[2], c.ouro[4], c.ouro[5]] } else { [c.ouro[1], c.ouro[3], c.ouro[5]] });
    s
}

/// Opção redonda (escolhe uma entre várias).
fn opcao(c: &Cores, marcada: bool, foco: bool) -> Sprite {
    let mut s = Sprite::new(13, 13);
    for y in 0..13 {
        for x in 0..13 {
            let (dx, dy) = (x - 6, y - 6);
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            let v = match d {
                d if d > 6.4 => continue,
                d if d > 5.4 => c.k,
                d if d > 4.3 => if foco { c.ouro[5] } else { passo(&c.ouro, 1, 4, luz(dx, dy)) },
                d if d > 3.3 => c.k,
                d if marcada && d < 2.9 => passo(&c.ouro, 2, 5, luz(dx, dy)),
                _ => c.fundo[0],
            };
            s.set(x, y, v);
        }
    }
    s
}

fn deslizante_trilho(c: &Cores) -> Sprite {
    let mut s = Sprite::new(16, 7);
    let (k, m) = (c.k, &c.mol);
    perfil(&mut s, [&[k, m[0]], &[k, m[0]], &[k, m[1]], &[k, m[2]]], |_, _| c.fundo[0]);
    arredondar(&mut s, k, 1);
    s
}

/// Parte já percorrida do deslizante. Repete na horizontal.
fn deslizante_cheio(c: &Cores) -> Sprite {
    let mut s = Sprite::new(8, 3);
    s.px.iter_mut().enumerate().for_each(|(i, v)| *v = c.ouro[[4, 3, 1][i / 8]]);
    s
}

/// Punho do deslizante, com três ranhuras.
fn deslizante_puxador(c: &Cores, foco: bool) -> Sprite {
    let mut s = Sprite::new(11, 15);
    let (k, o) = (c.k, &c.ouro);
    let (cl, md, es) = if foco { (o[5], o[4], o[2]) } else { (o[4], o[3], o[1]) };
    perfil(&mut s, [&[k, cl], &[k, cl], &[k, es], &[k, es, es]], |_, y| if y < 8 { md } else { o[if foco { 3 } else { 2 }] });
    arredondar(&mut s, k, 2);
    for x in [3, 5, 7] {
        for y in 4..10 {
            s.set(x, y, o[if foco { 1 } else { 0 }]);
        }
    }
    s
}

/// Linha de lista: faixa rebaixada; em foco vira faixa clara com moldura e marca à esquerda.
fn linha_lista(c: &Cores, est: usize) -> Sprite {
    let mut s = Sprite::new(24, 18);
    let (k, o, f, m) = (c.k, &c.ouro, &c.fundo, &c.mol);
    match est {
        1 => perfil(&mut s, [&[k, o[4]], &[k, o[4], o[3]], &[k, o[2]], &[k, o[2]]], |_, y| c.linha[(y == 2) as usize]),
        _ => perfil(&mut s, [&[k, f[0]], &[k, f[0]], &[m[0], f[0]], &[m[0], f[0]]], |_, _| f[0]),
    }
    arredondar(&mut s, if est == 1 { k } else { m[0] }, 1);
    s
}

fn moldura_fina(c: &Cores) -> Sprite {
    let mut s = Sprite::new(24, 24);
    let (k, o) = (c.k, &c.ouro);
    perfil(&mut s, [&[k, o[4], o[2], k], &[k, o[3], o[1], k], &[k, o[1], o[3], k], &[k, o[1], o[2], k]], |_, _| 0);
    arredondar(&mut s, k, 1);
    for (cx, cy) in [(3, 3), (20, 3), (3, 20), (20, 20)] {
        for y in -3i32..=3 {
            for x in -3i32..=3 {
                let v = match x.abs() + y.abs() {
                    0 => o[5],
                    1 | 2 => passo(o, 1, 5, luz(x, y)),
                    3 => k,
                    _ => continue,
                };
                s.set(cx + x, cy + y, v);
            }
        }
    }
    s
}

fn dica(c: &Cores) -> Sprite {
    let mut s = Sprite::new(16, 16);
    let (k, o, f) = (c.k, &c.ouro, &c.fundo);
    perfil(&mut s, [&[k, o[3]], &[k, o[3]], &[k, o[1]], &[k, o[1]]], |_, _| f[1]);
    arredondar(&mut s, k, 2);
    s
}

/// Ponta da dica: cobre 2 linhas da borda para o miolo continuar dentro dela.
fn dica_ponta(c: &Cores, cima: bool) -> Sprite {
    let cor = |ch: char| match ch {
        'k' => c.k,
        'x' => c.fundo[1],
        'l' => c.ouro[if cima { 3 } else { 1 }],
        _ => 0,
    };
    if cima {
        arte(".....k.....\n....klk....\n...klxlk...\n..klxxxlk..\n.klxxxxxlk.\nklxxxxxxxlk\n.xxxxxxxxx.", cor)
    } else {
        arte(".xxxxxxxxx.\nklxxxxxxxlk\n.klxxxxxlk.\n..klxxxlk..\n...klxlk...\n....klk....\n.....k.....", cor)
    }
}

/// Tampa de tecla lisa. Pressionada, desce 2 px e perde a frente.
fn tecla(c: &Cores, apertada: bool) -> Sprite {
    let (w, h) = (17i32, 17i32);
    let mut s = Sprite::new(w as usize, h as usize);
    let (k, p) = (c.k, &c.papel);
    let (y0, frente) = if apertada { (2, 1) } else { (0, 3) };
    let fim = h - 1 - frente; // primeira linha da frente da tampa
    for y in y0..h {
        for x in 0..w {
            let q = x.min(w - 1 - x) + (y - y0).min(h - 1 - y);
            if q < 1 {
                continue;
            }
            let borda = x == 0 || x == w - 1 || y == y0 || y == h - 1 || q == 1;
            let v = if borda {
                k
            } else if y >= fim {
                p[0]
            } else if y == y0 + 1 || x == 1 {
                p[3]
            } else if y == fim - 1 || x == w - 2 {
                p[1]
            } else {
                p[2]
            };
            s.set(x, y, v);
        }
    }
    s
}

/// Tecla pronta com o nome escrito, ou com o desenho dado.
fn tecla_com(c: &Cores, t: &str, desenho: Option<&str>) -> Sprite {
    let base = tecla(c, false);
    let dentro = desenho.map_or_else(|| largura(Fonte::Pequena, t), |d| d.lines().map(|l| l.trim().len()).max().unwrap_or(5) as i32);
    let w = (dentro + 10).max(17);
    let mut s = Sprite::new(w as usize, base.h);
    for y in 0..base.h as i32 {
        for x in 0..w {
            s.set(x, y, base.get(if x < 6 { x } else if x >= w - 6 { 17 - (w - x) } else { 8 }, y));
        }
    }
    let x = (w - dentro) / 2;
    match desenho {
        Some(d) => carimbo(&mut s, x, 5, d, |ch| if ch == 'x' { c.tinta } else { 0 }),
        None => drop(texto(&mut s, Fonte::Pequena, x, 4, t, c.tinta, None)),
    }
    s
}

const SETAS: [&str; 4] = ["..x..\n.xxx.\nxxxxx\n.....\n.....", "...x.\n..xx.\n.xxx.\n..xx.\n...x.", ".....\nxxxxx\n.xxx.\n..x..\n.....", ".x...\n.xx..\n.xxx.\n.xx..\n.x..."];

/// Quatro teclas em T invertido: em cima a de subir; embaixo esquerda, baixo e direita.
fn quatro(l: [Sprite; 4]) -> Sprite {
    let mut s = Sprite::new(17 * 3 + 2, 17 * 2 + 1);
    for (t, (x, y)) in l.iter().zip([(18, 0), (0, 18), (18, 18), (36, 18)]) {
        s.blit(t, x, y);
    }
    s
}

/// Botão redondo de controle: a cor é a do console mais comum e a letra garante a leitura sem cor.
fn redondo(c: &Cores, p: &Palette, letra: &str, rampa: &str) -> Sprite {
    let mut s = Sprite::new(17, 17);
    let r: [u8; 4] = tons(p, rampa);
    disco(&mut s, 8.0, 8.0, 8.0, c.k, &[r[0], r[1], r[2]]);
    let l = largura(Fonte::Pequena, letra);
    texto(&mut s, Fonte::Pequena, 8 - l / 2, 5, letra, c.papel[3], Some(r[0]));
    s
}

/// Gatilho de ombro (L, R).
fn ombro(c: &Cores, letra: &str) -> Sprite {
    let mut s = Sprite::new(21, 14);
    let (k, z) = (c.k, &c.cinza);
    perfil(&mut s, [&[k, z[4]], &[k, z[3]], &[k, z[1]], &[k, z[0], z[0]]], |_, y| if y < 7 { z[2] } else { z[1] });
    arredondar(&mut s, k, 3);
    texto(&mut s, Fonte::Pequena, 10 - largura(Fonte::Pequena, letra) / 2, 3, letra, c.papel[3], Some(k));
    s
}

fn direcional(c: &Cores) -> Sprite {
    let z = &c.cinza;
    arte(
        "......kkkkk......\n.....kdddddk.....\n.....kdcfccbk....\n.....kdfffcbk....\n.....kdccccbk....\n.kkkkkdccccbkkkk.\nkddddddccccdddddk\nkdcfccccccccccfbk\nkdffcccbbccccffbk\nkdcfccccccccccfbk\nkbbbbbbccccbbbbbk\n.kkkkkdccccbkkkk.\n.....kdccccbk....\n.....kdfffcbk....\n.....kdcfccbk....\n.....kbbbbbk.....\n......kkkkk......",
        |ch| match ch {
            'k' => c.k,
            'b' => z[0],
            'c' => z[2],
            'd' => z[3],
            'f' => c.papel[3],
            _ => 0,
        },
    )
}

/// Mouse com o botão usado aceso.
fn mouse(c: &Cores, p: &Palette, direito: bool) -> Sprite {
    let r: [u8; 4] = tons(p, "vida");
    let s = arte(
        "...kkkkkkk...\n.kkuuukcccKk.\nkuuttkkccbbk.\nkutttkkccbbbk\nkutttkkccbbbk\nkttttkkcbbbbk\nkssskkkkbbbbk\nkkkkkddkkkkkk\nkddddcccccbbk\nkdcccccccccbk\nkdcccccccccbk\nkdccccccccbbk\nkdccccccccbbk\n.kcccccccbbk.\n.kkcccbbbbkk.\n...kkkkkkk...",
        |ch| match ch {
            'k' | 'K' => c.k,
            'u' => r[3],
            't' => r[2],
            's' => r[1],
            'b' => c.papel[1],
            'c' => c.papel[2],
            'd' => c.papel[3],
            _ => 0,
        },
    );
    if direito { s.flip_h() } else { s }
}

/// Aviso redondo sobre um ícone ou missão: novo, dúvida, feito.
fn selo(c: &Cores, p: &Palette, est: usize) -> Sprite {
    let mut s = Sprite::new(13, 13);
    let r: [u8; 4] = tons(p, ["vida", "mana", "vigor"][est]);
    disco(&mut s, 6.0, 6.0, 6.0, c.k, &[r[0], r[1], r[2]]);
    let d = [".xx.\n.xx.\n.xx.\n....\n.xx.", "xxx.\n..xx\n.xx.\n....\n.xx.", "....x\n...xx\nx.xx.\nxxx..\n.x..."][est];
    carimbo(&mut s, 4, 4, d, |ch| if ch == 'x' { c.papel[3] } else { 0 });
    s
}

/// Quatro cantos que marcam o que está em foco sem cobrir o que há dentro.
fn realce(c: &Cores) -> Sprite {
    let mut s = Sprite::new(20, 20);
    let claros: Vec<(i32, i32)> = (1..6).flat_map(|i| [(i, 1), (1, i)]).flat_map(|(x, y)| [(x, y), (19 - x, y), (x, 19 - y), (19 - x, 19 - y)]).collect();
    claros.iter().flat_map(|&(x, y)| N8.map(|(a, b)| (x + a, y + b))).for_each(|(x, y)| s.set(x, y, c.k));
    claros.iter().for_each(|&(x, y)| s.set(x, y, c.ouro[if y < 10 { 5 } else { 4 }]));
    s
}

fn cadeado(c: &Cores, grande: bool) -> Sprite {
    // A argola atravessa o contorno do corpo: sobre a casa escura, uma linha entre os dois pareceria cadeado aberto.
    let d = if grande {
        "....kkkkkkk....\n...kdddddcck...\n..kddkkkkkcck..\n..kdkk...kkck..\n..kdk.....kck..\n..kdk.....kck..\n.kkdkkkkkkkckk.\nkeddddddddddcbk\nkedcccccccccbbk\nkedccckkkcccbbk\nkedccckkkcccbbk\nkedcccckccccbbk\nkedccckkkcccbbk\nkedcccccccccbbk\nkccbbbbbbbbbbak\n.kkkkkkkkkkkkk."
    } else {
        "..kkkkk..\n.kdddcck.\n.kdkkkck.\n.kdk.kck.\nkkdkkkckk\nkeddddcbk\nkddckccbk\nkdckkkcbk\nkdcckccbk\nkccccbbbk\n.kkkkkkk."
    };
    arte(d, |ch| match ch {
        'k' => c.k,
        'a' => c.cinza[0],
        'b' => c.cinza[1],
        'c' => c.cinza[2],
        'd' => c.cinza[3],
        'e' => c.cinza[4],
        _ => 0,
    })
}

fn marca_vazio(c: &Cores, grande: bool) -> Sprite {
    let d = if grande { "...aaaa...\n.aa....aa.\n.a......a.\na........a\na........a\na........a\na........a\n.a......a.\n.aa....aa.\n...aaaa..." } else { "..aa..\n.a..a.\na....a\na....a\n.a..a.\n..aa.." };
    arte(d, |ch| if ch == 'a' { c.fundo[3] } else { 0 })
}

/// Trilho da barra de chefe: canal largo entre duas pontas com chifre e gema.
fn chefe_trilho(c: &Cores) -> Sprite {
    let (w, h) = (72i32, 26i32);
    let mut s = Sprite::new(w as usize, h as usize);
    let (k, o) = (c.k, &c.ouro);
    // Canal: contorno, filete de ouro em relevo, contorno e fundo escuro.
    for y in 5..21 {
        for x in 14..w - 14 {
            let v = match y {
                5 | 20 => k,
                6 => o[4],
                7 => o[2],
                18 => o[2],
                19 => o[1],
                _ => k,
            };
            s.set(x, y, v);
        }
    }
    // Ponta esquerda desenhada; a direita é o espelho com a luz trocada de lado.
    let d = "\
..kk....................
.kfek...................
.kfeek..................
..kfeek......kkkkk......
..kkfeekk..kkkeeekkk....
...kkfeeekkkeeedddeekkkk
....kkfeeeeeeddkkkddeeee
.....kkddddddkkuutkkdccc
......kkkdddkkuuttskkkkk
.....kkkkdddkuuttttskkkk
....kddddddkkuttttsskkkk
...kdddddddkutttttssrkkk
..kcccccccdkutttttssrkkk
..kbbbbbcccktttttsssrkkk
...kbbbbbbckkttttssrkkkk
....kaaabbbkkttsssrrkkkk
.....kkkkbbbkkssssrkkkkk
......kkkbbbkkkssrkkkkkk
.....kkbbbbbbkkrrkkccbbb
....kkbbbbbbbcckkkccbbbb
...kkbbbakkkbbbccbbbkkkk
..kkbbakk..kkkbbbkkk....
..kbbak......kkkkk......
.kbbak..................
.kbak...................
..kk....................";
    let l: Vec<&str> = d.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    for (y, l) in l.iter().enumerate() {
        for (x, ch) in l.chars().enumerate() {
            let cor = |e: bool| match ch {
                'k' => k,
                'a'..='f' => {
                    let t = ch as usize - 'a' as usize;
                    o[if e { t.saturating_sub((t > 2) as usize) } else { t }]
                }
                'r' => c.gema[0],
                's' => c.gema[1],
                't' => c.gema[2],
                'u' => c.gema[3],
                _ => 0,
            };
            if ch != '.' {
                s.set(x as i32, y as i32, cor(false));
                s.set(w - 1 - x as i32, y as i32, cor(true));
            }
        }
    }
    s
}

/// Marca de fase sobre a barra de chefe.
fn chefe_fase(c: &Cores) -> Sprite {
    arte("..k..\n.kek.\nkeedk\nkedck\n.kck.\n.kck.\n.kck.\n.kck.\n.kck.\n.kck.\n.kck.\n.kbk.\nkccbk\nkcbbk\n.kbk.\n..k..", ouro(c))
}

/// Placa alta para título em letra grande.
fn placa_grande(c: &Cores) -> Sprite {
    let (w, h) = (72i32, 33i32);
    let mut s = Sprite::new(w as usize, h as usize);
    let (k, o) = (c.k, &c.ouro);
    let m = h / 2;
    for y in 0..h {
        let ini = (y - m).abs() * 2 / 3;
        for x in 0..w {
            let a = x.min(w - 1 - x) - ini;
            if a < 0 {
                continue;
            }
            let (d, dir, alto) = (a.min(y).min(h - 1 - y), x >= w / 2, y < m);
            let v = match d {
                0 => k,
                1 => if alto && a > 2 || !dir && y <= m { o[4] } else if alto { o[3] } else { o[1] },
                2 => if alto { o[3] } else { o[1] },
                3 => if alto { o[1] } else { o[3] },
                4 => k,
                _ => c.placa[(y < 7 || y > m + 5) as usize],
            };
            s.set(x, y, v);
        }
    }
    for x0 in [9, w - 18] {
        carimbo(&mut s, x0, m - 4, "....f....\n...fek...\n..feedk..\n.feeddck.\nfeeddccbk\n.kddccbk.\n..kccbk..\n...kbk...\n....k....", ouro(c));
    }
    s
}

fn espelhar(s: &Sprite) -> Sprite {
    let mut o = Sprite::new(s.h, s.w);
    for y in 0..s.h as i32 {
        for x in 0..s.w as i32 {
            o.set(y, x, s.get(x, y));
        }
    }
    o
}

pub(crate) fn todas(c: &Cores, p: &Palette, divisoria: &Sprite) -> Vec<Peca> {
    let um = |nome, fatias, s| Peca { nome, fatias, estados: vec![("normal", s)] };
    let varios = |nome, fatias, estados| Peca { nome, fatias, estados };
    let letra = |t: &str| tecla_com(c, t, None);
    vec![
        varios("coracao", None, vec![("cheio", coracao(c, p, 0)), ("meio", coracao(c, p, 1)), ("vazio", coracao(c, p, 2))]),
        varios("estrela", None, vec![("cheia", estrela(c, p, 0)), ("meia", estrela(c, p, 1)), ("vazia", estrela(c, p, 2))]),
        varios("seta_lado", None, vec![("direita", seta_lado(c, false)), ("esquerda", seta_lado(c, true))]),
        varios("chave", None, vec![("desligada", chave(c, p, false, false)), ("ligada", chave(c, p, true, false)), ("desligada_foco", chave(c, p, false, true)), ("ligada_foco", chave(c, p, true, true))]),
        varios("opcao", None, vec![("vazia", opcao(c, false, false)), ("marcada", opcao(c, true, false)), ("vazia_foco", opcao(c, false, true)), ("marcada_foco", opcao(c, true, true))]),
        um("deslizante_trilho", Some([4, 3, 4, 3]), deslizante_trilho(c)),
        um("deslizante_cheio", Some([1, 0, 1, 0]), deslizante_cheio(c)),
        varios("deslizante_puxador", None, vec![("normal", deslizante_puxador(c, false)), ("foco", deslizante_puxador(c, true))]),
        varios("linha_lista", Some([5; 4]), vec![("normal", linha_lista(c, 0)), ("foco", linha_lista(c, 1))]),
        um("moldura_fina", Some([8; 4]), moldura_fina(c)),
        um("divisoria_vertical", Some([3, 16, 3, 16]), espelhar(divisoria)),
        um("dica", Some([5; 4]), dica(c)),
        varios("dica_ponta", None, vec![("baixo", dica_ponta(c, false)), ("cima", dica_ponta(c, true))]),
        varios("tecla", Some([6, 5, 6, 6]), vec![("normal", tecla(c, false)), ("pressionada", tecla(c, true))]),
        um("tecla_e", None, letra("E")),
        um("tecla_f", None, letra("F")),
        um("tecla_i", None, letra("I")),
        um("tecla_q", None, letra("Q")),
        um("tecla_r", None, letra("R")),
        um("tecla_esc", None, letra("Esc")),
        um("tecla_tab", None, letra("Tab")),
        um("tecla_enter", None, letra("Enter")),
        um("tecla_shift", None, letra("Shift")),
        um("tecla_espaco", None, letra("Espaço")),
        um("teclas_wasd", None, quatro(["W", "A", "S", "D"].map(letra))),
        um("teclas_setas", None, quatro(SETAS.map(|d| tecla_com(c, "", Some(d))))),
        um("mouse_esquerdo", None, mouse(c, p, false)),
        um("mouse_direito", None, mouse(c, p, true)),
        um("controle_a", None, redondo(c, p, "A", "vigor")),
        um("controle_b", None, redondo(c, p, "B", "vida")),
        um("controle_x", None, redondo(c, p, "X", "mana")),
        um("controle_y", None, redondo(c, p, "Y", "estrela")),
        um("controle_l", None, ombro(c, "L")),
        um("controle_r", None, ombro(c, "R")),
        um("controle_direcional", None, direcional(c)),
        varios("selo", None, vec![("novo", selo(c, p, 0)), ("duvida", selo(c, p, 1)), ("feito", selo(c, p, 2))]),
        um("realce", Some([7; 4]), realce(c)),
        um("cadeado", None, cadeado(c, false)),
        um("cadeado_grande", None, cadeado(c, true)),
        um("marca_vazio", None, marca_vazio(c, false)),
        um("marca_vazio_grande", None, marca_vazio(c, true)),
        um("chefe_trilho", Some([24, 12, 24, 12]), chefe_trilho(c)),
        um("chefe_fase", None, chefe_fase(c)),
        um("placa_grande", Some([26, 16, 26, 16]), placa_grande(c)),
    ]
}
