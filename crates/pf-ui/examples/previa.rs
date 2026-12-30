//! Gera as prévias: `cargo run --example previa -- <pasta> [sprite.png do retrato]`.
use pf_core::{io, Rect, Sprite};
use pf_ui::*;

fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x0: x, y0: y, x1: x + w, y1: y + h }
}

fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().collect();
    let dir = a.get(1).cloned().unwrap_or_else(|| "out/ui".into());
    let retrato = a.get(2).map(io::load_png).transpose()?;
    let bg = Some([58, 56, 72]);
    for (tema, _) in temas() {
        let k = kit(tema)?;
        io::save_png(format!("{dir}/atlas_{tema}.png"), &k.atlas, &k.palette)?;
        io::write_json(format!("{dir}/atlas_{tema}.json"), &k.json())?;
        io::save_preview(format!("{dir}/atlas_{tema}_3x.png"), &k.atlas, &k.palette, 3, bg)?;
        let (t, p) = tela_exemplo(&k, retrato.as_ref().map(|r| (&r.0, &r.1)))?;
        io::save_png(format!("{dir}/tela_{tema}.png"), &t, &p)?;
        io::save_preview(format!("{dir}/tela_{tema}_2x.png"), &t, &p, 2, None)?;
        io::save_preview(format!("{dir}/tela_{tema}_4x.png"), &t, &p, 4, None)?;
        for (n, q) in [("hud", r(0, 0, 240, 135)), ("inv", r(240, 0, 240, 200)), ("dial", r(0, 150, 240, 120)), ("dial2", r(240, 150, 240, 120))] {
            io::save_preview(format!("{dir}/rec_{tema}_{n}.png"), &t.crop(q), &p, 4, None)?;
        }
        // Amostra completa das duas fontes.
        let mut a = Sprite::new(256, 176);
        k.painel(&mut a, "painel", r(0, 0, 256, 176));
        let tinta = k.palette.ramp("texto").map_or(1, |r| r.idx[r.idx.len() - 1]);
        let mut y = 18;
        for f in [Fonte::Media, Fonte::Pequena] {
            for l in ["ABCDEFGHIJKLMNOPQRS", "TUVWXYZ ÁÂÃÀÇÉÊÍÓÔÕÚÜ", "abcdefghijklmnopqrstuvwxyz", "áâãàçéêíóôõúü 0123456789", ".,;:!?-+=/%*()[]'\"#&@$<>…ºª"] {
                texto(&mut a, f, 14, y, l, tinta, None);
                y += f.linha() + 1;
            }
        }
        io::save_preview(format!("{dir}/fonte_{tema}.png"), &a, &k.palette, 4, bg)?;
        // Folha de ícones sobre o fundo do inventário.
        let mut f = Sprite::new(8 * 24 + 4, 4 * 24 + 4);
        for (i, n) in icones().iter().enumerate() {
            let (x, y) = (3 + (i as i32 % 8) * 24, 3 + (i as i32 / 8) * 24);
            k.painel(&mut f, "slot:ocupado", r(x, y, 22, 22));
            f.blit(&k.peca(&format!("icone_{n}")).ok_or("icone fora do atlas")?, x + 3, y + 3);
        }
        io::save_preview(format!("{dir}/icones_{tema}.png"), &f, &k.palette, 6, bg)?;
        // Folha de peças: painéis em vários tamanhos, medidores e fonte.
        let mut s = Sprite::new(300, 220);
        k.painel(&mut s, "painel", r(4, 4, 128, 80));
        k.painel(&mut s, "painel_fino", r(140, 4, 70, 40));
        k.painel(&mut s, "recuo", r(140, 50, 70, 30));
        k.painel(&mut s, "moldura", r(216, 4, 48, 48));
        k.painel(&mut s, "placa", r(20, 90, 110, 19));
        k.painel(&mut s, "etiqueta", r(140, 90, 60, 15));
        k.painel(&mut s, "balao", r(216, 60, 70, 34));
        k.painel(&mut s, "divisoria", r(140, 110, 80, 7));
        for (i, e) in ["normal", "foco", "pressionado", "desativado"].iter().enumerate() {
            k.painel(&mut s, &format!("botao:{e}"), r(4 + 60 * i as i32, 116, 56, 22));
        }
        for (i, (t, h)) in [("vida", 14), ("mana", 12), ("vigor", 10), ("xp", 8)].iter().enumerate() {
            barra(&mut s, &k, t, r(4, 142 + 16 * i as i32, 120, *h), 0.62 - 0.1 * i as f32, 0.15);
        }
        let cor = |n: &str, i: usize| k.palette.ramp(n).map_or(1, |r| r.idx[i.min(r.idx.len() - 1)]);
        let (t, so) = (cor("texto", 1), Some(cor("sombra", 0)));
        k.painel(&mut s, "painel_fino", r(130, 140, 166, 78));
        texto(&mut s, Fonte::Media, 138, 150, "Inventário ÇÃO Você", cor("titulo", 0), so);
        texto(&mut s, Fonte::Pequena, 138, 166, "ÁÂÃÀÇÉÊÍÓÔÕÚ ação, coração,", t, so);
        texto(&mut s, Fonte::Pequena, 138, 178, "vocês, pinguim. Lâmina à 25%!", t, so);
        texto(&mut s, Fonte::Pequena, 138, 190, "ABCDEFGHIJKLMNOPQRSTUVWXYZ", t, so);
        texto(&mut s, Fonte::Pequena, 138, 202, "abcdefghijklmnopqrstuvwxyz", cor("texto", 0), so);
        io::save_preview(format!("{dir}/pecas_{tema}.png"), &s, &k.palette, 4, bg)?;
    }
    Ok(())
}
