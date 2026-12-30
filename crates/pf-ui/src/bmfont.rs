//! Fontes gravadas para o motor do jogo, em BMFont de texto (.fnt + .png), que a Godot e quase todo motor leem.
//! A letra lisa é branca, para o jogo tingir; a de contorno já traz a borda do tema; a de cartaz vem pintada.

use crate::fonte::{caracteres, glifo, letra_de_cartaz, Fonte};
use crate::tema::{tons, Cores};
use crate::Kit;
use pf_core::{Palette, Rect, Sprite, N8};
use serde_json::{json, Value};
use std::fmt::Write;

/// Um caractere na folha: onde está, quanto se desloca do canto da linha e quanto a escrita avança.
struct Letra {
    c: char,
    area: Rect,
    desvio: (i32, i32),
    avanco: i32,
}

/// Uma fonte pronta para gravar.
pub struct FonteGravada {
    /// Nome da fonte e, se houver, a variante: media, media_contorno, titulo, titulo_ruim.
    pub nome: String,
    pub fonte: Fonte,
    /// Em que textos usar: os que têm este `efeito` (liso serve também para sombra) ou esta `cor` no cartaz.
    pub variante: &'static str,
    pub sprite: Sprite,
    pub palette: Palette,
    letras: Vec<Letra>,
}

/// As fontes do tema: pequena e media, lisas e com contorno; titulo e gigante, na cor do letreiro e na de perigo.
pub fn fontes(kit: &Kit) -> Vec<FonteGravada> {
    let c = Cores::ler(&kit.palette);
    let borda = kit.palette.rgb(c.k);
    let mut v = vec![];
    for f in Fonte::TODAS {
        for variante in if f.cartaz() { ["letreiro", "ruim"] } else { ["liso", "contorno"] } {
            let mut palette = Palette::default();
            let letras: Vec<(char, Sprite, (i32, i32))> = if f.cartaz() {
                let rampa: [u8; 6] = tons(&kit.palette, if variante == "ruim" { "perigo" } else { "letreiro" });
                let k = palette.ensure(borda, 0.0);
                let nome = if variante == "ruim" { "perigo" } else { "letreiro" };
                palette.add_ramp(nome, &rampa.map(|i| kit.palette.rgb(i)), 0.0);
                let t = rampa.map(|i| palette.ensure(kit.palette.rgb(i), 0.0));
                caracteres(f).into_iter().map(|c| { let (s, d) = letra_de_cartaz(f, c, &t, k); (c, s, d) }).collect()
            } else {
                palette.colors.push([255; 3]);
                let com = variante == "contorno";
                if com {
                    palette.colors.push(borda);
                }
                caracteres(f).into_iter().map(|c| { let (s, d) = miuda(f, c, com); (c, s, d) }).collect()
            };
            let nome = if ["liso", "letreiro"].contains(&variante) { f.nome().to_string() } else { format!("{}_{variante}", f.nome()) };
            let (sprite, letras) = arranjar(f, letras);
            v.push(FonteGravada { nome, fonte: f, variante, sprite, palette, letras });
        }
    }
    v
}

/// Letra pequena ou média, recortada rente. Com contorno, a célula ganha 1 px de cada lado.
fn miuda(f: Fonte, c: char, contorno: bool) -> (Sprite, (i32, i32)) {
    let g = glifo(f, c);
    let (x0, y0) = g.px.iter().fold((i32::MAX, i32::MAX), |a, p| (a.0.min(p.0), a.1.min(p.1)));
    let (x1, y1) = g.px.iter().fold((i32::MIN, i32::MIN), |a, p| (a.0.max(p.0 + 1), a.1.max(p.1 + 1)));
    if g.px.is_empty() {
        return (Sprite::new(0, 0), (0, 0));
    }
    let b = contorno as i32;
    let mut s = Sprite::new((x1 - x0 + 2 * b) as usize, (y1 - y0 + 2 * b) as usize);
    if contorno {
        for &(x, y) in &g.px {
            N8.iter().for_each(|&(a, d)| s.set(x - x0 + b + a, y - y0 + b + d, 2));
        }
    }
    g.px.iter().for_each(|&(x, y)| s.set(x - x0 + b, y - y0 + b, 1));
    (s, (x0 - b, y0 - b))
}

/// Arruma as letras em fileiras, com 1 px livre entre vizinhas, na menor largura de textura que não fica alta demais.
fn arranjar(f: Fonte, letras: Vec<(char, Sprite, (i32, i32))>) -> (Sprite, Vec<Letra>) {
    let mut ordem: Vec<usize> = (0..letras.len()).collect();
    ordem.sort_by_key(|&i| std::cmp::Reverse(letras[i].1.h));
    let mut pos = vec![(0, 0); letras.len()];
    let mut medida = (0, 0);
    for larg in [64, 128, 256, 512, 1024] {
        let (mut x, mut y, mut alt) = (0, 0, 0);
        for &i in &ordem {
            let (w, h) = (letras[i].1.w as i32, letras[i].1.h as i32);
            if x + w > larg {
                (x, y, alt) = (0, y + alt + 1, 0);
            }
            pos[i] = (x, y);
            x += w + 1;
            alt = alt.max(h);
        }
        medida = (larg, y + alt);
        if y + alt <= larg {
            break;
        }
    }
    let mut folha = Sprite::new(medida.0 as usize, medida.1 as usize);
    let l = letras
        .into_iter()
        .zip(pos)
        .map(|((c, s, d), (x, y))| {
            folha.blit(&s, x, y);
            // O desenho conta a altura a partir do topo das maiúsculas; o motor, a partir do alto da linha.
            let vazia = s.px.iter().all(|&v| v == 0);
            let area = if vazia { Rect { x0: 0, y0: 0, x1: 0, y1: 0 } } else { Rect { x0: x, y0: y, x1: x + s.w as i32, y1: y + s.h as i32 } };
            Letra { c, area, desvio: if vazia { (0, 0) } else { (d.0, d.1 + f.sobra().0) }, avanco: glifo(f, c).w + f.vao() }
        })
        .collect();
    (folha, l)
}

impl FonteGravada {
    /// Do alto da linha até onde a letra pousa.
    pub fn base(&self) -> i32 {
        self.fonte.sobra().0 + self.fonte.altura()
    }

    /// Conteúdo do .fnt. `png` é o nome da folha, na mesma pasta dele.
    pub fn fnt(&self, png: &str) -> String {
        let (l, n) = (self.fonte.linha(), self.letras.len());
        let mut t = format!(
            "info face=\"PixelForce {}\" size={l} bold=0 italic=0 charset=\"\" unicode=1 stretchH=100 smooth=0 aa=1 padding=0,0,0,0 spacing=1,1 outline=0\n\
             common lineHeight={l} base={} scaleW={} scaleH={} pages=1 packed=0 alphaChnl=0 redChnl=0 greenChnl=0 blueChnl=0\n\
             page id=0 file=\"{png}\"\nchars count={n}\n",
            self.nome,
            self.base(),
            self.sprite.w,
            self.sprite.h,
        );
        for g in &self.letras {
            let _ = writeln!(t, "char id={} x={} y={} width={} height={} xoffset={} yoffset={} xadvance={} page=0 chnl=15", g.c as u32, g.area.x0, g.area.y0, g.area.w(), g.area.h(), g.desvio.0, g.desvio.1, g.avanco);
        }
        t.push_str("kernings count=0\n");
        t
    }

    /// Entrada da fonte na ficha do atlas. `fnt` e `png` são caminhos a partir dela.
    pub fn ficha(&self, fnt: &str, png: &str) -> Value {
        json!({"nome": self.nome, "fonte": self.fonte.nome(), "variante": self.variante, "fnt": fnt, "png": png, "tamanho": self.fonte.linha(), "linha": self.fonte.linha(), "base": self.base()})
    }
}
