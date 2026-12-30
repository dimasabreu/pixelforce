//! O desenho pronto está inteiro? Defeitos que o lint de pixels não vê, porque cada pixel está certo e só o
//! conjunto está errado: parte que virou só contorno, pedaço do corpo solto no ar e peça furando outra.

use crate::modelo::Forma;
use crate::pintar::{Quadro, VAZIO};
use crate::rosto::Defeito;
use pf_core::{Palette, N4, N8};

/// O que cada forma é, para o conferente: preparado uma vez por personagem.
pub struct Partes {
    /// Cor do contorno que fecha a forma.
    traco: Vec<u8>,
    /// A cor da forma se distingue do contorno? Meia preta com contorno preto não tem o que apagar.
    clara: Vec<bool>,
    /// Faz parte do corpo. Arma, escudo e o que flutua de propósito podem ficar longe dele.
    corpo: Vec<bool>,
    /// Folha de pano: de quase todo lado só aparece uma fresta dela, na sombra do corpo. +1 cai na frente do corpo,
    /// -1 nas costas, 0 não é pano.
    pano: Vec<f32>,
    /// Da cintura para baixo: é o que anda por baixo da capa e do avental.
    baixo: Vec<bool>,
    /// Peça de vestir e de qual ela é: a cor, ou o arquivo 3D de onde veio, onde o branco no meio do cinza é estampa.
    /// Cabelo, detalhe fino e rosto aparecem em pedaços de propósito.
    veste: Vec<Option<String>>,
}

impl Partes {
    pub fn novas(formas: &[Forma], pal: &Palette, contorno: Option<usize>, corpo: &dyn Fn(usize) -> bool, arquivo: &dyn Fn(usize) -> Option<usize>) -> Self {
        let rampa = |f: &Forma| pal.ramps.iter().find(|r| r.name == f.rampa).map(|r| r.idx.as_slice()).unwrap_or(&[]);
        let traco: Vec<u8> = formas.iter().map(|f| contorno.and_then(|c| pal.ramps[c].idx.first()).or(rampa(f).first()).copied().unwrap_or(0)).collect();
        let clara = formas.iter().zip(&traco).map(|(f, &t)| { let r = rampa(f); r.len() > 2 && pal.luma(r[r.len() - 2]) - pal.luma(t) > 0.18 }).collect();
        let veste = formas.iter().enumerate().map(|(i, f)| (corpo(i) && !f.fino && f.mola < 0.5 && !f.ossos.iter().any(|o| o == "head") && !f.oculta).then(|| arquivo(i).map_or_else(|| f.rampa.clone(), |a| a.to_string()))).collect();
        let pano = formas.iter().map(|f| if f.tipo == "pano" { f.caminho.last().map_or(1.0, |c| if c[2] < 0.0 { -1.0 } else { 1.0 }) } else { 0.0 }).collect();
        let do_quadril = |o: &str| o == "hips" || ["thigh", "shin", "foot"].iter().any(|p| o.starts_with(p));
        let baixo = formas.iter().enumerate().map(|(i, f)| corpo(i) && !f.fino && !f.oculta && (f.tipo == "saia" || (f.tipo != "pano" && f.mola <= 0.0)) && f.ossos.first().is_some_and(|o| do_quadril(o))).collect();
        Partes { traco, clara, corpo: (0..formas.len()).map(corpo).collect(), pano, baixo, veste }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tipo {
    /// Não encosta no resto do corpo.
    Solta,
    /// Só se vê o contorno: a cor da parte sumiu.
    Apagada,
    /// Aparece em lascas no meio de outra: as duas superfícies se cruzam.
    Fura(u16),
}

#[derive(Clone, Debug)]
pub struct Quebra {
    pub tipo: Tipo,
    pub forma: u16,
    pub px: usize,
}

/// Grupos de pixels vizinhos que `igual` aceita. Fora de `vale` não há grupo.
fn grupos(w: usize, h: usize, vale: &dyn Fn(usize) -> bool, igual: &dyn Fn(usize, usize) -> bool) -> Vec<Vec<usize>> {
    let mut visto = vec![false; w * h];
    let mut out = vec![];
    for i in 0..w * h {
        if visto[i] || !vale(i) {
            continue;
        }
        visto[i] = true;
        let mut g = vec![i];
        let mut n = 0;
        while n < g.len() {
            let (x, y) = ((g[n] % w) as i32, (g[n] / w) as i32);
            for &(dx, dy) in &N8 {
                let (a, b) = (x + dx, y + dy);
                if a >= 0 && b >= 0 && a < w as i32 && b < h as i32 {
                    let k = b as usize * w + a as usize;
                    if !visto[k] && vale(k) && igual(g[n], k) {
                        visto[k] = true;
                        g.push(k);
                    }
                }
            }
            n += 1;
        }
        out.push(g);
    }
    out
}

/// Confere um quadro, antes de entrarem a sombra do chão e os efeitos. `giro`: para onde o corpo olha, em graus.
pub fn quadro(q: &Quadro, p: &Partes, giro: f32) -> Vec<Quebra> {
    let (w, h, px) = (q.sprite.w, q.sprite.h, &q.sprite.px);
    let tem = |i: usize| px[i] != 0 && q.dono[i] != VAZIO;
    let mut out = vec![];
    // Apagada: de cada trecho visível de uma parte, quanto é só contorno. Lasca atrás de outra parte não
    // conta: ali o contorno grosso é o que se espera.
    let corpo = |i: usize| tem(i) && p.corpo[q.dono[i] as usize];
    let total = (0..w * h).filter(|&i| corpo(i)).count();
    for g in grupos(w, h, &|i| corpo(i) && p.clara[q.dono[i] as usize], &|a, b| q.dono[a] == q.dono[b]) {
        if g.len() < (total / 80).max(8) {
            continue;
        }
        let f = q.dono[g[0]];
        let so = g.iter().filter(|&&i| px[i] == p.traco[f as usize]).count();
        let encosta = g.iter().filter(|&&i| N4.iter().any(|&(dx, dy)| {
            let (x, y) = ((i % w) as i32 + dx, (i / w) as i32 + dy);
            x >= 0 && y >= 0 && x < w as i32 && y < h as i32 && { let k = y as usize * w + x as usize; tem(k) && q.dono[k] != f }
        })).count();
        if so * 5 >= g.len() * 4 && encosta * 5 <= g.len() * if p.pano[f as usize] != 0.0 { 1 } else { 2 } {
            out.push(Quebra { tipo: Tipo::Apagada, forma: f, px: g.len() });
        }
    }
    // Solta: a arma na frente não corta o corpo em dois, então ela liga os pedaços, mas não conta como um.
    let mut l = grupos(w, h, &tem, &|_, _| true);
    l.iter_mut().for_each(|g| g.retain(|&i| corpo(i)));
    l.sort_by_key(|g| std::cmp::Reverse(g.len()));
    for g in l.iter().skip(1).filter(|g| g.len() >= 6 && g.len() * 80 >= total) {
        // A parte que mais aparece no pedaço dá nome a ele.
        let f = g.iter().map(|&i| q.dono[i]).max_by_key(|f| g.iter().filter(|&&i| q.dono[i] == *f).count()).unwrap_or(VAZIO);
        out.push(Quebra { tipo: Tipo::Solta, forma: f, px: g.len() });
    }
    // Fura: lascas de uma peça cercadas por outra de outra cor. Uma só pode ser um detalhe; a peça que tem corpo
    // em outro lugar, ou que aparece em várias lascas, está atravessando.
    let l = grupos(w, h, &tem, &|a, b| q.dono[a] == q.dono[b]);
    // Quem cerca um grupo: a parte que mais encosta nele, quantos lados são dela e quantos há.
    let cerca = |g: &[usize], dele: &dyn Fn(u16) -> bool| -> Option<(u16, usize, usize)> {
        let mut volta: Vec<(u16, usize)> = vec![];
        let mut n = 0;
        for &i in g {
            for &(dx, dy) in &N4 {
                let (x, y) = ((i % w) as i32 + dx, (i / w) as i32 + dy);
                let k = if x >= 0 && y >= 0 && x < w as i32 && y < h as i32 { y as usize * w + x as usize } else { i };
                if k != i && tem(k) && dele(q.dono[k]) {
                    continue;
                }
                n += 1;
                if k == i || !tem(k) {
                    continue;
                }
                match volta.iter_mut().find(|v| v.0 == q.dono[k]) { Some(v) => v.1 += 1, None => volta.push((q.dono[k], 1)) }
            }
        }
        volta.into_iter().max_by_key(|v| v.1).map(|(b, m)| (b, m, n))
    };
    let mut lascas: Vec<(u16, u16, usize)> = vec![];
    for g in l.iter().filter(|g| g.len() <= (total / 250).max(6)) {
        let f = q.dono[g[0]];
        let Some(cor) = &p.veste[f as usize] else { continue };
        if let Some((b, m, n)) = cerca(g, &|d| d == f) {
            if m * 5 >= n * 4 && p.veste[b as usize].as_ref().is_some_and(|c| c != cor) {
                lascas.push((f, b, g.len()));
            }
        }
    }
    let mut pares: Vec<(u16, u16)> = lascas.iter().map(|x| (x.0, x.1)).collect();
    pares.sort_unstable();
    pares.dedup();
    for (f, b) in pares {
        let meus: Vec<usize> = lascas.iter().filter(|x| (x.0, x.1) == (f, b)).map(|x| x.2).collect();
        let px: usize = meus.iter().sum();
        let corpo_dela = l.iter().filter(|g| q.dono[g[0]] == f).map(|g| g.len()).max().unwrap_or(0);
        if px >= 3 && (meus.len() > 1 || corpo_dela > px * 3) {
            out.push(Quebra { tipo: Tipo::Fura(b), forma: f, px });
        }
    }
    // Perna ou barra de saia no meio da capa vista por fora, com pano em volta: ela a atravessou. Do outro lado, a
    // capa é o fundo da perna, e isso é o certo.
    let baixo = |f: u16| p.baixo[f as usize];
    for g in grupos(w, h, &|i| tem(i) && baixo(q.dono[i]), &|_, _| true).iter().filter(|g| g.len() >= 3) {
        if let Some((b, m, n)) = cerca(g, &baixo) {
            if m * 20 >= n * 17 && p.pano[b as usize] * giro.to_radians().cos() > 0.5 {
                let f = g.iter().map(|&i| q.dono[i]).max_by_key(|f| g.iter().filter(|&&i| q.dono[i] == *f).count()).unwrap_or(VAZIO);
                out.push(Quebra { tipo: Tipo::Fura(b), forma: f, px: g.len() });
            }
        }
    }
    out
}

/// Junta as quebras de uma ação numa direção. Só conta a que se repete: solta em um quarto dos quadros,
/// apagada na metade deles. Um trapo na sombra atrás da perna passa por isso sem estar quebrado; nos
/// personagens conferidos a olho ele não passa de 40% dos quadros, e um braço apagado fica entre 50% e 100%.
/// `saida`: o que fazer quando a primeira peça fura a segunda, se não for mexer nas formas.
pub fn resumir(quadros: usize, l: &[(usize, Quebra)], nome: &dyn Fn(u16) -> String, saida: &dyn Fn(u16, u16) -> Option<String>) -> Vec<Defeito> {
    let mut out: Vec<Defeito> = vec![];
    let mut tipos = vec![Tipo::Solta, Tipo::Apagada];
    tipos.extend(l.iter().map(|q| q.1.tipo).filter(|t| matches!(t, Tipo::Fura(_))));
    tipos.sort_unstable();
    tipos.dedup();
    for tipo in tipos {
        let mut formas: Vec<u16> = l.iter().filter(|q| q.1.tipo == tipo).map(|q| q.1.forma).collect();
        formas.sort_unstable();
        formas.dedup();
        for f in formas {
            let meus: Vec<&(usize, Quebra)> = l.iter().filter(|q| q.1.tipo == tipo && q.1.forma == f).collect();
            let mut em: Vec<usize> = meus.iter().map(|q| q.0).collect();
            em.dedup();
            if em.len() * if tipo == Tipo::Solta { 4 } else { 2 } < quadros || (em.len() < 2 && quadros > 1) {
                continue;
            }
            let (n, px) = (nome(f), meus.iter().map(|q| q.1.px).max().unwrap_or(0));
            let (d, c) = match tipo {
                Tipo::Solta => (format!("'{n}' solta do corpo ({px} px no ar, em {} de {quadros} quadros)", em.len()), format!("o que liga '{n}' ao corpo sumiu ou não chega até ela: aproxime ou alongue as formas vizinhas, ou confira se uma peça apagou o corpo por baixo")),
                Tipo::Apagada => (format!("'{n}' virou só contorno ({px} px, em {} de {quadros} quadros)", em.len()), format!("'{n}' está fina ou escura demais: engrosse a forma, aumente a altura ou clareie a rampa")),
                Tipo::Fura(b) => (format!("'{n}' fura '{}' ({px} px, em {} de {quadros} quadros)", nome(b), em.len()), saida(f, b).unwrap_or_else(|| format!("as duas ocupam o mesmo lugar: afaste '{n}' de '{}', ou tire uma delas", nome(b)))),
            };
            out.push(Defeito { direcao: String::new(), defeito: d, conserto: c });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use pf_core::Sprite;

    /// Desenho em letras: maiúscula = cor da parte, minúscula = contorno dela, ponto = vazio.
    /// T/t tronco (0), B/b braço (1), E/e espada (2, não é corpo), A/a auréola (3, flutua de propósito).
    fn confere(l: &[&str], pano: usize) -> Vec<Quebra> {
        de_lado(l, pano, 1.0, 0.0)
    }
    /// `cai`: +1 o pano cai na frente, -1 nas costas. O tronco conta como perna quando há pano.
    fn de_lado(l: &[&str], pano: usize, cai: f32, giro: f32) -> Vec<Quebra> {
        let (w, h) = (l[0].len(), l.len());
        let mut q = Quadro { sprite: Sprite::new(w, h), z: vec![0.0; w * h], dono: vec![VAZIO; w * h] };
        for (i, c) in l.iter().flat_map(|l| l.chars()).enumerate().filter(|x| x.1 != '.') {
            q.dono[i] = "TBEA".find(c.to_ascii_uppercase()).unwrap() as u16;
            q.sprite.px[i] = if c.is_uppercase() { 2 } else { 1 };
        }
        let p = Partes { traco: vec![1; 4], clara: vec![true; 4], corpo: vec![true, true, false, false], pano: (0..4).map(|k| if k == pano { cai } else { 0.0 }).collect(), baixo: (0..4).map(|k| k == 0 && pano < 4).collect(), veste: (0..4).map(|k| (k < 2 && k != pano).then(|| k.to_string())).collect() };
        quadro(&q, &p, giro)
    }
    fn com_pano(l: &[&str], pano: usize) -> Vec<(Tipo, u16)> {
        confere(l, pano).iter().map(|q| (q.tipo, q.forma)).collect()
    }
    fn tipos(l: &[&str]) -> Vec<(Tipo, u16)> {
        com_pano(l, 9)
    }

    #[test]
    fn braco_reduzido_a_contorno_reprova_e_com_uma_coluna_de_cor_passa() {
        let so = ["tttttt....", "tTTTTtbb..", "tTTTTt.bb.", "tTTTTt.bb.", "tTTTTt.bb.", "tTTTTt.bb.", "tttttt.bb."];
        assert_eq!(tipos(&so), [(Tipo::Apagada, 1)]);
        let cor = so.map(|l| l.replace("bb", "Bb"));
        assert_eq!(tipos(&cor.each_ref().map(|l| l.as_str())), []);
        // Lasca de braço colada no tronco: ali o contorno grosso é o esperado.
        assert_eq!(tipos(&["tTTTTtbb..", "tTTTTtbb..", "tTTTTtbb..", "tTTTTtbb..", "tTTTTtbb.."]), []);
    }

    #[test]
    fn fresta_de_capa_e_normal_mas_manga_do_mesmo_tamanho_nao() {
        // Três colunas escuras saindo de trás do tronco: só um terço delas encosta nele.
        let l = ["tTTTTtbbb.", "tTTTTtbbb.", "tTTTTtbbb.", "tTTTTtbbb.", "tTTTTtbbb."];
        assert_eq!(tipos(&l), [(Tipo::Apagada, 1)]);
        assert_eq!(com_pano(&l, 1), []);
        // Capa que nem encosta no corpo e não tem cor nenhuma continua reprovada.
        assert_eq!(com_pano(&["tTTTTt....", "tTTTTtbbbb", "tTTTTt.bbb", "tTTTTt.bbb", "tTTTTt.bbb"], 1), [(Tipo::Apagada, 1)]);
    }

    #[test]
    fn pedaco_no_ar_reprova_mas_arma_na_frente_e_aureola_nao() {
        let solto = ["tttttt....", "tTTTTt.bbb", "tTTTTt.BBb", "tTTTTt.BBb", "tttttt.bbb"];
        assert_eq!(tipos(&solto), [(Tipo::Solta, 1)]);
        // A espada cruza na frente e divide o tronco em dois: continua inteiro.
        assert_eq!(tipos(&["tttttt", "tTTTTt", "eeeeee", "EEEEEE", "tTTTTt", "tttttt"]), []);
        assert_eq!(tipos(&["aAAAAa", "aaaaaa", "......", "tttttt", "tTTTTt", "tTTTTt", "tttttt"]), []);
    }

    #[test]
    fn peca_em_lascas_no_meio_de_outra_reprova() {
        // O braço cruza a superfície do tronco: aparece em duas lascas longe do resto dele.
        assert_eq!(tipos(&["TTTTTTTT..", "TBTTTTTTBB", "TBTTTTTTBB", "TTTTBTTTBB", "TTTTBTTTBB", "TTTTTTTTBB"]), [(Tipo::Fura(0), 1)]);
        // Uma lasca só, sem corpo em outro lugar, é detalhe: botão, broche, remendo.
        assert_eq!(tipos(&["TTTTTTTT", "TTBBTTTT", "TTBTTTTT", "TTTTTTTT"]), []);
        // Encostada na beirada ela não está cercada.
        assert_eq!(tipos(&["TTTTTTTT..", "BTTTTTTTBB", "BTTTTTTTBB", "BTTTTTTTBB", "TTTTTTTTBB"]), []);
        let l = resumir(4, &(0..2).map(|f| (f, Quebra { tipo: Tipo::Fura(0), forma: 1, px: 5 })).collect::<Vec<_>>(), &|f| ["saia", "cinto"][f as usize].into(), &|_, _| None);
        assert_eq!((l[0].defeito.as_str(), l[0].conserto.as_str()), ("'cinto' fura 'saia' (5 px, em 2 de 4 quadros)", "as duas ocupam o mesmo lugar: afaste 'cinto' de 'saia', ou tire uma delas"));
    }

    #[test]
    fn perna_que_atravessa_a_capa_reprova_so_do_lado_de_fora_dela() {
        let l = ["BBBBBBBB", "BBBBBBBB", "BBBTTBBB", "BBBTTBBB", "BBBTTBBB", "BBBTTBBB", "BBBBBBBB"];
        let fura = |l: &[&str], cai, giro| de_lado(l, 1, cai, giro).iter().map(|q| (q.tipo, q.forma)).collect::<Vec<_>>();
        // Capa nas costas: de costas reprova; de frente e de perfil a perna está na frente dela.
        assert_eq!(fura(&l, -1.0, 180.0), [(Tipo::Fura(1), 0)]);
        assert_eq!(fura(&l, -1.0, -135.0), [(Tipo::Fura(1), 0)]);
        assert_eq!(fura(&l, -1.0, 0.0), []);
        assert_eq!(fura(&l, -1.0, 90.0), []);
        // Avental: o contrário.
        assert_eq!(fura(&l, 1.0, 0.0), [(Tipo::Fura(1), 0)]);
        assert_eq!(fura(&l, 1.0, 180.0), []);
        // Pé que sai por baixo da barra não atravessou nada.
        assert_eq!(fura(&["BBBBBBBB", "BBBBBBBB", "BBBTTBBB", "BBBTTBBB", "...TT...", "...TT..."], -1.0, 180.0), []);
    }

    #[test]
    fn so_o_que_se_repete_nos_quadros_vira_defeito() {
        let q = |tipo, n: usize| -> Vec<(usize, Quebra)> { (0..n).map(|f| (f, Quebra { tipo, forma: 1, px: 20 })).collect() };
        let n = |tipo, k: usize| resumir(10, &q(tipo, k), &|_| "braco".into(), &|_, _| None).len();
        assert_eq!((n(Tipo::Solta, 2), n(Tipo::Solta, 3)), (0, 1));
        assert_eq!((n(Tipo::Apagada, 4), n(Tipo::Apagada, 5)), (0, 1));
        assert_eq!(resumir(1, &q(Tipo::Solta, 1), &|_| "braco".into(), &|_, _| None)[0].defeito, "'braco' solta do corpo (20 px no ar, em 1 de 1 quadros)");
    }
}
