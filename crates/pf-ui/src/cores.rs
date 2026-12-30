//! Tema sob medida: troca cores de um tema pronto e confere se tudo o que se escreve continua legível.
//! De uma cor sai a rampa inteira, com o mesmo desenho de luz e matiz que o artista deu à rampa do tema.

use crate::no::nao_existe;
use crate::tema::{achar, contraste, tons, Cores, Tema, TEMAS};
use pf_core::color::{hex, oklch, oklch_to_rgb, parse_hex};
use pf_core::{Palette, Res, Rgb};
use std::collections::BTreeMap;

/// (nome aceito em `cores`, o que pinta)
pub const CORES: [(&str, &str); 12] = [
    ("moldura", "borda das janelas e das casas, e o contorno de tudo"),
    ("fundo", "dentro das janelas; claro ou escuro, o texto acompanha"),
    ("destaque", "filetes, setas, títulos e o letreiro"),
    ("botao", "botões, abas e a linha escolhida"),
    ("fita", "etiquetas de nome"),
    ("gema", "pedras e enfeites dos cantos"),
    ("papel", "balões de fala, teclas e cursor"),
    ("texto", "letra das janelas"),
    ("vida", "barra de vida e corações"),
    ("mana", "barra de mana"),
    ("vigor", "barra de vigor"),
    ("xp", "barra de experiência"),
];

/// Rampa do tema levada para outra cor: `ancora` vira a cor pedida e os outros tons guardam a distância de luz,
/// a força e a virada de matiz que tinham em relação a ela.
fn retingir(modelo: &[Rgb], ancora: usize, nova: Rgb) -> Vec<Rgb> {
    let (a, n) = (oklch(modelo[ancora.min(modelo.len() - 1)]), oklch(nova));
    // Sem espaço para clarear ou escurecer, a rampa encolhe em vez de repetir branco ou preto.
    let razao = |antes: f32, depois: f32| (depois / antes.max(0.02)).clamp(0.25, 1.4);
    let (acima, abaixo) = (razao(0.985 - a[0], 0.985 - n[0]), razao(a[0] - 0.08, n[0] - 0.08));
    modelo
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            if i == ancora {
                return nova;
            }
            let m = oklch(c);
            let d = m[0] - a[0];
            let l = (n[0] + d * if d > 0.0 { acima } else { abaixo }).clamp(0.06, 0.985);
            // Cinza não tem matiz: nem empresta virada nem recebe cor.
            let croma = if a[1] < 0.02 { n[1] } else { n[1] * (m[1] / a[1]).min(1.4) };
            let vira = if a[1] < 0.02 || m[1] < 0.02 { 0.0 } else { pf_core::color::hue_diff(a[2], m[2]).clamp(-40.0, 40.0) };
            oklch_to_rgb(l, croma, n[2] + vira)
        })
        .collect()
}

/// Paleta do tema com as cores trocadas. Nome ou cor errados dão erro que diz o certo.
pub(crate) fn paleta(t: &Tema, cores: &BTreeMap<String, String>) -> Res<Palette> {
    let mut p = t.paleta();
    let mut quer: BTreeMap<&str, Rgb> = BTreeMap::new();
    for (k, v) in cores {
        let nomes = CORES.map(|c| c.0);
        let nome = nomes.into_iter().find(|n| *n == crate::simples(k)).ok_or_else(|| format!("cores: {}", nao_existe("cor", k, &nomes)))?;
        quer.insert(nome, parse_hex(v).ok_or_else(|| format!("cores: {nome}: '{v}' não é uma cor; escreva #rrggbb, como #8a5a30"))?);
    }
    if quer.is_empty() {
        return Ok(p);
    }
    let rampa = |p: &Palette, n: &str| -> Vec<Rgb> { p.ramp(n).map(|r| r.idx.iter().map(|&i| p.rgb(i)).collect()).unwrap_or_default() };
    let clara = |c: Rgb| oklch(c)[0] > 0.6;
    let mut novas: BTreeMap<&str, Vec<Rgb>> = BTreeMap::new();
    for (nome, alvo, ancora) in [("moldura", "moldura", 2), ("destaque", "ouro", 3), ("destaque", "letreiro", 3), ("botao", "botao", 2), ("fita", "fita", 2), ("gema", "gema", 2), ("papel", "papel", 2), ("vida", "vida", 2), ("mana", "mana", 2), ("vigor", "vigor", 2), ("xp", "xp", 2)] {
        if let Some(&c) = quer.get(nome) {
            novas.insert(alvo, retingir(&rampa(&p, alvo), ancora, c));
        }
    }
    if let Some(claro) = novas.get_mut("papel").and_then(|v| v.last_mut()) {
        // O tom mais claro do papel é também a letra de botão, etiqueta e contorno: continua quase branco.
        let [_, croma, h] = oklch(*claro);
        *claro = oklch_to_rgb(0.987, croma.min(0.018), h);
    }
    if let Some(&c) = quer.get("moldura") {
        let [_, croma, h] = oklch(c);
        novas.insert("contorno", vec![oklch_to_rgb(0.17, croma.min(0.045), h)]);
    }
    let antes = rampa(&p, "fundo");
    let virou = quer.get("fundo").is_some_and(|&f| clara(f) != clara(antes[1]));
    if let Some(&f) = quer.get("fundo") {
        // Papel claro e metal escuro não têm a mesma rampa: quem troca de um para o outro parte do tema que já é assim.
        let modelo = if virou { achar(if clara(f) { "pergaminho" } else { TEMAS[0].nome }).map(|t| rampa(&t.paleta(), "fundo")) } else { None };
        novas.insert("fundo", retingir(&modelo.unwrap_or(antes), 1, f));
    }
    let fundo = novas.get("fundo").cloned().unwrap_or_else(|| rampa(&p, "fundo"));
    let painel = t.painel(&fundo);
    let pior = |c: Rgb| painel.iter().map(|&f| razao(c, f)).fold(f32::MAX, f32::min);
    let ouro = novas.get("ouro").cloned().unwrap_or_else(|| rampa(&p, "ouro"));
    if virou {
        // Letra e sombra trocam de lado junto com o fundo, puxadas para a cor dele.
        let h = oklch(fundo[1])[2];
        let (l, k) = if clara(fundo[1]) { ([0.44, 0.27], fundo[3]) } else { ([0.72, 0.96], novas.get("contorno").map_or_else(|| p.rgb(tons::<1>(&p, "contorno")[0]), |c| c[0])) };
        novas.insert("texto", l.map(|l| oklch_to_rgb(l, 0.04, h)).to_vec());
        novas.insert("sombra", vec![k]);
    }
    if let Some(&c) = quer.get("texto") {
        // O apagado é a mesma cor a caminho do fundo, até onde ainda se lê.
        let (a, b) = (oklch(c), oklch(fundo[1]));
        let apagado = (0..20).map(|i| 0.5 - i as f32 * 0.025).map(|t| oklch_to_rgb(a[0] + (b[0] - a[0]) * t, a[1], a[2])).find(|&x| pior(x) >= 4.6);
        novas.insert("texto", vec![apagado.unwrap_or(c), c]);
    }
    if virou || quer.contains_key("destaque") || quer.contains_key("fundo") {
        let ordem: &[usize] = if clara(fundo[1]) { &[2, 1, 0] } else { &[4, 5] };
        let serve = |c: Rgb| pior(c) >= 4.5;
        let atual = p.rgb(tons::<1>(&p, "titulo")[0]);
        if quer.contains_key("destaque") || !serve(atual) {
            novas.insert("titulo", vec![ordem.iter().map(|&i| ouro[i.min(ouro.len() - 1)]).find(|&c| serve(c)).unwrap_or(atual)]);
        }
    }
    novas.insert("painel", painel);
    // Paleta refeita do zero: as cores que saíram não ficam ocupando lugar.
    let nomes: Vec<String> = p.ramps.iter().map(|r| r.name.clone()).collect();
    let l: Vec<(String, Vec<Rgb>)> = nomes.into_iter().map(|n| (n.clone(), novas.remove(n.as_str()).unwrap_or_else(|| rampa(&p, &n)))).collect();
    p = Palette::default();
    for (n, c) in &l {
        p.add_ramp(n, c, 0.0);
    }
    Ok(p)
}

fn razao(a: Rgb, b: Rgb) -> f32 {
    let mut p = Palette::default();
    p.colors.extend([a, b]);
    contraste(&p, 1, 2)
}

/// O que não se lê nesta paleta: (cor a mudar, o que se escreve com ela, contraste, mínimo).
pub(crate) fn ilegiveis(p: &Palette) -> Vec<(&'static str, &'static str, f32, f32)> {
    let c = Cores::ler(p);
    let pior = |cor: u8, faces: &[u8]| faces.iter().map(|&f| contraste(p, cor, f)).fold(f32::MAX, f32::min);
    let papel = |n: &str, faces: &[u8]| c.papel(p, n, faces).map_or(0.0, |v| pior(v, faces));
    let mut v = vec![
        ("fundo", "o texto das janelas", pior(c.texto, &c.painel), 4.5),
        ("fundo", "o texto apagado das janelas", papel("apagado", &c.painel), 4.5),
        ("fundo", "o título das caixas", papel("titulo", &c.painel), 4.5),
        ("fundo", "o texto das listas", papel("texto", &c.fundo[..1]), 4.5),
        ("fundo", "as abas de trás", papel("apagado", &[c.fundo[1], c.fundo[3]]), 3.0),
        ("botao", "a aba da frente", papel("texto", &c.bot[1..3]), 4.5),
        ("botao", "a linha escolhida nas listas", papel("texto", &c.linha), 4.5),
        ("fita", "o nome nas etiquetas", pior(c.papel[3], &c.fita[1..3]), 4.5),
        ("papel", "a letra dos balões e das teclas", pior(c.tinta, &c.papel[2..3]), 4.5),
        ("moldura", "a letra com contorno", pior(c.papel[3], &[c.k]), 4.5),
    ];
    for (estado, faces, o_que) in [("normal", [c.bot[2], c.bot[1]], "o texto dos botões"), ("foco", [c.bot[3], c.bot[4]], "o texto do botão em foco"), ("pressionado", [c.bot[1]; 2], "o texto do botão apertado")] {
        v.push(("botao", o_que, pior(c.texto_botao(p, estado), &faces), 4.5));
    }
    v.push((if contraste(p, c.papel[3], c.bot[1]) >= 4.5 { "botao" } else { "fita" }, "o título da janela", papel("titulo", &c.placa), 4.5));
    v.retain(|x| x.2 < x.3);
    v
}

/// Um conserto por cor trocada que ficou ilegível, já com a cor mais próxima que passa.
pub(crate) fn defeitos(tema: &str, cores: &BTreeMap<String, String>) -> Vec<String> {
    let (Some(t), false) = (achar(tema), cores.is_empty()) else { return vec![] };
    let falhas = |c: &BTreeMap<String, String>| paleta(t, c).map(|p| ilegiveis(&p)).unwrap_or_default();
    let l = falhas(cores);
    let mut v: Vec<String> = vec![];
    for (i, (culpada, o_que, k, minimo)) in l.iter().enumerate().filter(|(i, x)| !l[..*i].iter().any(|y| y.0 == x.0)) {
        // Quem mandou foi o jogo: se ele não trocou a cor de baixo, a culpa é da letra que ele escolheu.
        let outros = l[i + 1..].iter().filter(|x| x.0 == *culpada).count();
        let mais = if outros > 0 { format!(" (e mais {outros})") } else { String::new() };
        let dica = [*culpada, "texto", "fundo", "botao", "moldura"].into_iter().filter(|n| cores.contains_key(*n)).find_map(|n| {
            let [luz, c, h] = oklch(parse_hex(&cores[n])?);
            let tenta = |l: f32| {
                let x = hex(oklch_to_rgb(l, c, h));
                let mut novo = cores.clone();
                novo.insert(n.into(), x.clone());
                (!falhas(&novo).iter().any(|y| y.0 == *culpada)).then_some(x)
            };
            (1..45).flat_map(|d| [luz + d as f32 * 0.02, luz - d as f32 * 0.02]).filter(|l| (0.08..0.98).contains(l)).find_map(tenta).map(|x| format!("Troque {n} por {x}"))
        });
        v.push(format!("cores: {o_que}{mais} tem contraste {k:.1}; o mínimo é {minimo}. {}", dica.unwrap_or_else(|| if cores.contains_key("texto") { "Tire texto das cores: o tema escolhe uma letra que se lê".into() } else { format!("Troque também {culpada}, para longe da cor da letra") })));
    }
    v
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_temas_prontos_se_leem_inteiros() {
        for t in TEMAS {
            let l = ilegiveis(&t.paleta());
            assert!(l.is_empty(), "{}: {l:?}", t.nome);
        }
    }
}
