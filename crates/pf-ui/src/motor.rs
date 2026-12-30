//! O que o tema de um motor de jogo precisa e não é peça do atlas: a cor de cada letra e os
//! enchimentos do tamanho exato de cada medidor.

use crate::tema::Cores;
use crate::{barra, Kit};
use pf_core::{Rect, Rgb, Sprite};

/// Cor de cada letra, já escolhida para se ler no lugar em que aparece.
pub struct CoresDoTema {
    /// Botão normal, em foco, pressionado e desativado.
    pub botao: [Rgb; 4],
    /// Aba ativa e inativa.
    pub aba: [Rgb; 2],
    /// Dentro das janelas.
    pub texto: Rgb,
    pub titulo: Rgb,
    pub apagado: Rgb,
    pub dica: Rgb,
    /// Com contorno, sobre o jogo: quantidade e tecla das casas, rótulo dos medidores.
    pub claro: Rgb,
    pub tecla: Rgb,
    /// Linha que separa a parte ainda em recarga.
    pub fio: Rgb,
    pub contorno: Rgb,
    pub fundo: Rgb,
}

pub fn cores_do_tema(kit: &Kit) -> CoresDoTema {
    let (p, c) = (&kit.palette, Cores::ler(&kit.palette));
    let papel = |n: &str, faces: &[u8]| p.rgb(c.papel(p, n, faces).unwrap_or(c.texto));
    let painel = [c.fundo[1], c.fundo[2]];
    CoresDoTema {
        botao: ["normal", "foco", "pressionado", "desativado"].map(|e| p.rgb(c.texto_botao(p, e))),
        aba: [papel("texto", &[c.bot[1], c.bot[2]]), papel("apagado", &[c.fundo[1], c.fundo[3]])],
        texto: papel("texto", &painel),
        titulo: papel("titulo", &painel),
        apagado: papel("apagado", &painel),
        dica: papel("texto", &[c.fundo[1]]),
        claro: p.rgb(c.papel[3]),
        tecla: papel("ouro", &[c.k]),
        fio: p.rgb(c.mol[4]),
        contorno: p.rgb(c.k),
        fundo: p.rgb(c.fundo[0]),
    }
}

/// Enchimento de um medidor de `w`×`h`, do começo ao fim, mais uma coluna com a frente do líquido.
/// Como peça de margens [1, 0, 1, 0] e miolo repetido, dá o desenho de `barra` em qualquer valor.
/// `rastro`: o do dano recente.
pub fn enchimento(kit: &Kit, tipo: &str, w: i32, h: i32, rastro: bool) -> Sprite {
    let [e, t, d, b] = kit.conteudo(if tipo == "chefe" { "chefe_trilho" } else { "barra_trilho" });
    let util = Rect { x0: e, y0: t, x1: (w - d).max(e + 1), y1: (h - b).max(t + 1) };
    let desenho = |valor: f32, dano: f32| {
        let mut s = Sprite::new(w.max(1) as usize, h.max(1) as usize);
        barra(&mut s, kit, tipo, Rect { x0: 0, y0: 0, x1: w, y1: h }, valor, dano);
        s.crop(util)
    };
    let cheio = if rastro { desenho(0.0, 1.0) } else { desenho(1.0, 0.0) };
    // Um pixel antes do fim, a última coluna acesa é a frente.
    let n = util.w();
    let quase = if rastro { desenho(0.0, 1.0) } else { desenho((n - 1) as f32 / n as f32, 0.0) };
    let mut o = Sprite::new(n as usize + 1, util.h() as usize);
    o.blit(&cheio, 0, 0);
    for y in 0..util.h() {
        o.set(n, y, quase.get(if rastro { n - 1 } else { (n - 2).max(0) }, y));
    }
    o
}

/// Parte percorrida do deslizante, na altura do trilho: 2 px de folga à esquerda, o resto se repete.
pub fn percorrido(kit: &Kit) -> Sprite {
    let mut s = Sprite::new(10, 7);
    kit.painel(&mut s, "deslizante_cheio", Rect { x0: 2, y0: 2, x1: 10, y1: 5 });
    s
}
