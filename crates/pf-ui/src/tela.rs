//! Tela de jogo de exemplo, 480x270: cenário, HUD, atalhos, inventário, minimapa e diálogo.
use crate::cena::{cenario, clarao, desenhar_mapa, encapuzado, tocha};
use crate::fonte::{largura, quebrar, texto, texto_contornado, Fonte};
use crate::icones::icone;
use crate::tema::Cores;
use crate::{barra, Kit};
use pf_core::{Palette, Rect, Res, Sprite};

const W: i32 = 480;
const H: i32 = 270;
/// Linha onde a parede encontra o piso.
const CHAO: i32 = 158;

fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x0: x, y0: y, x1: x + w, y1: y + h }
}

/// Tela completa. `retrato` é o sprite do personagem: aparece no cenário e, recortado no
/// busto, no HUD e no diálogo. Sem ele, uma figura encapuzada ocupa os retratos.
pub fn tela_exemplo(kit: &Kit, retrato: Option<(&Sprite, &Palette)>) -> Res<(Sprite, Palette)> {
    let mut pal = kit.palette.clone();
    let c = Cores::ler(&pal);
    let heroi = retrato.map(|(s, p)| remapear(s, p, &mut pal));
    let mut s = Sprite::new(W as usize, H as usize);

    // Cenário com a luz saindo das tochas e do fogo do personagem.
    let (hx, hy) = (190, 66);
    cenario(&mut s, &mut pal, CHAO, &[(164.0, 86.0, 104.0), (12.0, 86.0, 96.0), (hx as f32 + 87.0, hy as f32 + 42.0, 138.0)]);
    for x in [12, 164] {
        tocha(&mut s, &mut pal, x, 92)?;
    }
    if let Some(h) = &heroi {
        // Pés sempre na mesma linha do piso, qualquer que seja o tamanho do sprite.
        let b = h.bbox().unwrap_or(r(0, 0, 1, 1));
        let (dx, dy) = (242 - (b.x0 + b.x1) / 2, 186 - b.y1);
        s.blit(h, dx, dy);
    }

    hud(&mut s, kit, &c, heroi.as_ref(), &mut pal)?;
    missao(&mut s, kit, &c);
    desenhar_mapa(&mut s, kit, &c, 408, 3, 68);
    kit.painel(&mut s, "aro_mapa", r(408, 3, 68, 68));
    if let Some(b) = kit.peca("brasao") {
        s.blit(&b, 300 - 16, 20);
    }
    placa_titulo(&mut s, kit, &c, 300, 5, "Cripta de São Brás");
    balao(&mut s, kit, &c, 252, 60, "...");
    atalhos(&mut s, kit, &c, &mut pal, 6, 170)?;
    inventario(&mut s, kit, &c, &mut pal, 314, 76)?;
    dialogo(&mut s, kit, &c, heroi.as_ref());
    if let Some(cur) = kit.peca("cursor:clicavel") {
        s.blit(&cur, 338, 181);
    }
    Ok((s, pal))
}

/// Leva um sprite para a paleta da tela, reaproveitando as cores iguais.
fn remapear(s: &Sprite, p: &Palette, pal: &mut Palette) -> Sprite {
    let mut mapa = [0u8; 256];
    for i in s.used() {
        mapa[i as usize] = pal.ensure(p.rgb(i), 0.012);
    }
    let mut o = s.clone();
    o.px.iter_mut().for_each(|v| *v = mapa[*v as usize]);
    o
}

/// Balão de fala com a ponta em (px, py).
fn balao(s: &mut Sprite, kit: &Kit, c: &Cores, px: i32, py: i32, t: &str) {
    let l = largura(Fonte::Media, t);
    let (w, h) = ((l + 16).max(24), 19);
    let a = r(px - w / 2, py - 5 - h, w, h);
    kit.painel(s, "balao", a);
    if let Some(p) = kit.peca("balao_ponta") {
        s.blit(&p, px - 3, a.y1 - 3);
    }
    texto(s, Fonte::Media, a.x0 + (w - l) / 2, a.y0 + 3, t, c.tinta, None);
}

/// Placa com o título centrado em `cx`.
fn placa_titulo(s: &mut Sprite, kit: &Kit, c: &Cores, cx: i32, y: i32, t: &str) {
    let l = largura(Fonte::Media, t);
    let w = l + 38;
    kit.painel(s, "placa", r(cx - w / 2, y, w, 19));
    let cor = if kit.tema == "pergaminho" { c.papel[3] } else { c.titulo };
    texto(s, Fonte::Media, cx - l / 2, y + 5, t, cor, Some(c.k));
}

/// Fundo do retrato (clarão atrás da cabeça) e busto recortado, dentro de `a`.
fn busto(s: &mut Sprite, c: &Cores, heroi: Option<&Sprite>, a: Rect, desce: i32) {
    clarao(s, c, a);
    let Some(h) = heroi else { return encapuzado(s, c, a) };
    let b = h.bbox().unwrap_or(r(0, 0, 1, 1));
    let (ox, oy) = ((b.x0 + b.x1) / 2 - a.w() / 2 + 1, b.y0 + desce);
    for y in 0..a.h() {
        for x in 0..a.w() {
            let v = h.get(ox + x, oy + y);
            if v != 0 {
                s.set(a.x0 + x, a.y0 + y, v);
            }
        }
    }
}

fn hud(s: &mut Sprite, kit: &Kit, c: &Cores, heroi: Option<&Sprite>, pal: &mut Palette) -> Res<()> {
    let (x, y) = (5, 5);
    for (tipo, bx, by, w, h, v, d, t) in [("vida", 47, 3, 136, 14, 0.68, 0.14, "184/270"), ("mana", 47, 18, 118, 12, 0.82, 0.0, "98/120"), ("vigor", 47, 31, 98, 10, 0.45, 0.0, "")] {
        barra(s, kit, tipo, r(x + bx, y + by, w, h), v, d);
        if !t.is_empty() {
            texto_contornado(s, Fonte::Pequena, x + bx + 12, y + by + h / 2 - 3, t, c.papel[3], c.k);
        }
    }
    busto(s, c, heroi, r(x + 4, y + 4, 44, 44), 6);
    kit.painel(s, "moldura", r(x, y, 52, 52));
    if let Some(m) = kit.peca("medalha") {
        s.blit(&m, x + 38, y + 37);
        texto(s, Fonte::Pequena, x + 43, y + 43, "27", c.papel[3], Some(c.k));
    }
    // Efeitos ativos e ouro ao lado da medalha.
    let moeda = icone("moeda", pal)?;
    s.blit(&moeda, x + 62, y + 43);
    texto_contornado(s, Fonte::Pequena, x + 81, y + 48, "1.284", kit_ouro(c), c.k);
    let gema = icone("gema", pal)?;
    s.blit(&gema, x + 110, y + 43);
    texto_contornado(s, Fonte::Pequena, x + 129, y + 48, "36", c.papel[3], c.k);
    Ok(())
}

fn kit_ouro(c: &Cores) -> u8 {
    c.ouro[4]
}

fn missao(s: &mut Sprite, kit: &Kit, c: &Cores) {
    let (x, y) = (8, 110);
    texto_contornado(s, Fonte::Pequena, x, y, "MISSÃO: A ÚLTIMA VELA", c.ouro[4], c.k);
    kit.painel(s, "divisoria", r(x, y + 9, 118, 7));
    for (i, (e, t, cor)) in [("marcada", "Falar com o coveiro", c.papel[1]), ("vazia", "Corações de gelo: 1/3", c.papel[3])].into_iter().enumerate() {
        let yy = y + 18 + 14 * i as i32;
        kit.painel(s, &format!("caixa:{e}"), r(x, yy, 13, 13));
        texto_contornado(s, Fonte::Pequena, x + 17, yy + 3, t, cor, c.k);
    }
}

/// Escurece um retângulo descendo tons na rampa (recarga, item indisponível).
fn escurecer(s: &mut Sprite, pal: &Palette, a: Rect, passos: i32) {
    for y in a.y0..a.y1 {
        for x in a.x0..a.x1 {
            let v = s.get(x, y);
            s.set(x, y, pal.shift(v, None, -passos));
        }
    }
}

fn atalhos(s: &mut Sprite, kit: &Kit, c: &Cores, pal: &mut Palette, x: i32, y: i32) -> Res<()> {
    kit.painel(s, "painel_fino", r(x, y, 160, 32));
    let itens = [("fogo", 0.0, ""), ("gelo", 0.62, "4"), ("raio", 0.0, ""), ("veneno", 0.3, "2"), ("espadao", 0.0, ""), ("pocao_vida", 0.0, "")];
    for (i, (n, rec, seg)) in itens.iter().enumerate() {
        let sx = x + 7 + 25 * i as i32;
        let sy = y + 5;
        kit.slot(s, r(sx, sy, 22, 22), if i == 0 { "selecionado" } else { "ocupado" });
        let ic = icone(n, pal)?;
        s.blit(&ic, sx + 3, sy + 3);
        // Recarga: a parte de cima fica escura e a cor volta de baixo para cima.
        let corte = (rec * 18.0) as i32;
        if corte > 0 {
            escurecer(s, pal, r(sx + 2, sy + 2, 18, corte), 2);
            for q in 0..18 {
                s.set(sx + 2 + q, sy + 2 + corte, c.mol[4]);
            }
            let l = largura(Fonte::Media, seg);
            texto_contornado(s, Fonte::Media, sx + 11 - l / 2, sy + 7, seg, c.papel[3], c.k);
        }
        let tecla = (i + 1).to_string();
        texto_contornado(s, Fonte::Pequena, sx + 9, sy - 5, &tecla, c.ouro[4], c.k);
    }
    barra(s, kit, "xp", r(x, y - 11, 160, 9), 0.37, 0.0);
    Ok(())
}

fn inventario(s: &mut Sprite, kit: &Kit, c: &Cores, pal: &mut Palette, x: i32, y: i32) -> Res<()> {
    let (w, h) = (160, 126);
    kit.painel(s, "painel", r(x, y, w, h));
    placa_titulo(s, kit, c, x + w / 2, y - 5, "Inventário");
    let itens: [(&str, &str); 18] = [
        ("cajado", ""), ("elmo", ""), ("bota", ""), ("anel", ""), ("livro", ""), ("pergaminho", "3"),
        ("pocao_mana", "5"), ("pocao_vida", "8"), ("maca", "12"), ("carne", "2"), ("bomba", "4"), ("chave", ""),
        ("gema", "36"), ("pena", "7"), ("osso", "9"), ("", ""), ("", ""), ("!", ""),
    ];
    for (i, (n, q)) in itens.iter().enumerate() {
        let (sx, sy) = (x + 12 + (i as i32 % 6) * 23, y + 18 + (i as i32 / 6) * 23);
        let sel = i == 7;
        let e = match *n {
            "" => "vazio",
            "!" => "bloqueado",
            _ if sel => "selecionado",
            _ => "ocupado",
        };
        kit.slot(s, r(sx, sy, 22, 22), e);
        if e == "ocupado" || sel {
            let ic = icone(n, pal)?;
            s.blit(&ic, sx + 3, sy + 3);
        }
        if !q.is_empty() {
            texto_contornado(s, Fonte::Pequena, sx + 20 - largura(Fonte::Pequena, q), sy + 13, q, c.papel[3], c.k);
        }
    }
    // Os quatro estados do botão, com o texto acompanhando o afundamento.
    for (t, e, dx, bw) in [("Usar", "foco", 0, 34), ("Dar", "normal", 34, 28), ("Vender", "pressionado", 62, 40), ("Fundir", "desativado", 102, 36)] {
        let (bx, by) = (x + 11 + dx, y + 91);
        kit.painel(s, &format!("botao:{e}"), r(bx, by, bw, 22));
        let l = largura(Fonte::Pequena, t);
        let cor = c.texto_botao(&kit.palette, e);
        texto(s, Fonte::Pequena, bx + (bw - l + 1) / 2, by + 5 + if e == "pressionado" { 3 } else { 0 }, t, cor, None);
    }
    Ok(())
}

fn dialogo(s: &mut Sprite, kit: &Kit, c: &Cores, heroi: Option<&Sprite>) {
    let (x, y) = (74, 205);
    kit.painel(s, "painel", r(x, y, 400, 64));
    busto(s, c, heroi, r(9, y + 1, 60, 60), 0);
    kit.painel(s, "moldura", r(5, y - 3, 68, 67));
    let nome = "Malthus, o Arquimago";
    let l = largura(Fonte::Pequena, nome);
    kit.painel(s, "etiqueta", r(x + 18, y - 5, l + 16, 15));
    texto(s, Fonte::Pequena, x + 26, y - 1, nome, c.papel[3], Some(c.fita[0]));
    let fala = "As chamas não obedecem à coragem, e sim à paciência. Traga-me três *corações *de *gelo antes que a última vela se apague... e então abrirei o portão para você. Não demore: amanhã, até as brasas terão esquecido o seu nome.";
    let mut yy = y + 15;
    for lin in quebrar(Fonte::Pequena, fala, 352) {
        let mut xx = x + 20;
        for p in lin.split(' ') {
            let (p, cor) = p.strip_prefix('*').map_or((p, c.texto), |q| (q, c.titulo));
            xx += texto(s, Fonte::Pequena, xx, yy, p, cor, Some(c.sombra)) + 4;
        }
        yy += 12;
    }
    if let Some(a) = kit.peca("seta:baixa") {
        s.blit(&a, x + 368, y + 43);
    }
}
