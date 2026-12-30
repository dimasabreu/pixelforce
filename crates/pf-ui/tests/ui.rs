use pf_core::{Palette, Rect, Sprite};
use pf_ui::*;

const PT: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789áàâãéêíóôõúüçÁÀÂÃÉÊÍÓÔÕÚÜÇ.,;:!?'\"()[]-–—+=/%*#&@$<>_ºª°…";

fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x0: x, y0: y, x1: x + w, y1: y + h }
}

#[test]
fn areas_dentro_do_atlas_sem_sobrepor_e_com_indices_validos() {
    for (t, _) in temas() {
        let k = kit(t).unwrap();
        assert!(k.atlas.px.iter().all(|&p| (p as usize) < k.palette.colors.len()), "{t}");
        for (i, a) in k.itens.iter().enumerate() {
            let q = a.area;
            assert!(q.x0 >= 0 && q.y0 >= 0 && q.x1 <= k.atlas.w as i32 && q.y1 <= k.atlas.h as i32, "{t}/{}", a.nome);
            assert!(q.w() > 0 && q.h() > 0 && !a.estados.is_empty() && q.w() % a.estados.len() as i32 == 0, "{t}/{}", a.nome);
            for b in &k.itens[i + 1..] {
                let o = b.area;
                assert!(q.x1 <= o.x0 || o.x1 <= q.x0 || q.y1 <= o.y0 || o.y1 <= q.y0, "{t}: {} sobre {}", a.nome, b.nome);
                assert_ne!(a.nome, b.nome);
            }
            for e in &a.estados {
                assert!(k.peca(&format!("{}:{e}", a.nome)).unwrap().count_opaque() > 0);
            }
        }
        assert!(k.peca("nao_existe").is_none() && k.peca("botao:nao_existe").is_none());
    }
    assert!(kit("nao_existe").is_err());
}

#[test]
fn painel_repete_o_miolo_sem_buraco() {
    for (t, _) in temas() {
        let k = kit(t).unwrap();
        for it in &k.itens {
            let Some([e, c, d, b]) = it.fatias else { continue };
            for (n, est) in it.estados.iter().enumerate() {
                let f = it.estado(n);
                let nome = format!("{}:{est}", it.nome);
                assert!(e >= 0 && c >= 0 && d >= 0 && b >= 0 && e + d < f.w() && c + b < f.h(), "{t}/{nome}: fatias sem miolo");
                for (w, h) in [(e + d, c + b), (e + d + 1, c + b + 1), (e + d + 13, c + b + 29), (133, 97), (200, 64)] {
                    let mut s = Sprite::new(w as usize + 4, h as usize + 4);
                    k.painel(&mut s, &nome, r(2, 2, w, h));
                    let origem = |i: i32, dst: i32, src: i32, a: i32, z: i32| if i < a { i } else if i >= dst - z { src - dst + i } else { a + (i - a) % (src - a - z) };
                    for y in 0..h {
                        for x in 0..w {
                            let v = k.atlas.get(f.x0 + origem(x, w, f.w(), e, d), f.y0 + origem(y, h, f.h(), c, b));
                            assert_eq!(s.get(x + 2, y + 2), v, "{t}/{nome} {w}x{h} em {x},{y}");
                        }
                    }
                    // Nada vaza para fora da área pedida.
                    assert!((0..w + 4).all(|x| s.get(x, 1) == 0 && s.get(x, h + 2) == 0), "{nome}");
                }
                // Área menor que as pontas: não pode dar pane.
                for (w, h) in [(0, 0), (1, 1), (3, 2), (7, 40), (-4, 9)] {
                    k.painel(&mut Sprite::new(50, 50), &nome, r(0, 0, w, h));
                }
            }
        }
        // A janela é opaca, fora a margem de 2 px das cantoneiras e o que sobra por fora do canto enfeitado.
        for (w, h) in [(48, 48), (101, 77), (160, 126)] {
            let mut s = Sprite::new(w as usize, h as usize);
            k.painel(&mut s, "painel", r(0, 0, w, h));
            let canto = |v: i32, n: i32| v < 14 || v >= n - 14;
            for y in 2..h - 2 {
                for x in 2..w - 2 {
                    let borda = x.min(y).min(w - 1 - x).min(h - 1 - y);
                    assert!(s.opaque(x, y) || borda < 8 && canto(x, w) && canto(y, h), "{t}: buraco em {x},{y} de {w}x{h}");
                }
            }
        }
    }
}

#[test]
fn fonte_tem_todo_o_portugues_e_mede_certo() {
    for f in [Fonte::Pequena, Fonte::Media] {
        let mut vistos: Vec<(char, Vec<u8>)> = vec![];
        for c in PT.chars() {
            assert!(tem_glifo(f, c), "{f:?} sem '{c}'");
            let mut s = Sprite::new(16, 24);
            let l = texto(&mut s, f, 1, 6, &c.to_string(), 1, None);
            let b = s.bbox().unwrap_or_else(|| panic!("'{c}' vazio"));
            assert!(b.x0 >= 1 && b.x1 <= 1 + l, "{f:?} '{c}' passa da largura");
            assert!(b.y0 >= 6 - 3 && b.y1 <= 6 + f.altura() + 3, "{f:?} '{c}' passa da linha: {b:?}");
            if let Some(o) = vistos.iter().find(|v| v.1 == s.px) {
                panic!("{f:?}: '{c}' igual a '{}'", o.0);
            }
            vistos.push((c, s.px));
        }
        let frase = "ÁÂÃÀÇÉÊÍÓÔÕÚ ação, coração, vocês, pinguim";
        let mut s = Sprite::new(600, 30);
        assert_eq!(texto(&mut s, f, 0, 8, frase, 1, None), largura(f, frase));
        assert_eq!(s.bbox().unwrap().x1, largura(f, frase));
        assert_eq!(largura(f, ""), 0);
        for l in quebrar(f, frase, 120) {
            assert!(largura(f, &l) <= 120);
        }
    }
}

#[test]
fn sao_32_icones_de_16x16_com_silhuetas_diferentes() {
    let nomes = icones();
    assert_eq!(nomes.len(), 32);
    let mut formas: Vec<Vec<bool>> = vec![];
    // Paleta vazia e paleta de jogo já existente.
    for mut pal in [Palette::default(), Palette::from_colors(&[[15, 12, 22], [246, 217, 101], [80, 80, 90]])] {
        for n in &nomes {
            let s = icone(n, &mut pal).unwrap();
            assert_eq!((s.w, s.h), (16, 16), "{n}");
            assert!(s.px.iter().all(|&p| (p as usize) < pal.colors.len()), "{n}");
            assert!(s.count_opaque() > 50 && (4..=12).contains(&s.used().len()), "{n}: {} px, {} cores", s.count_opaque(), s.used().len());
            formas.push(s.px.iter().map(|&p| p != 0).collect());
        }
    }
    for i in 0..32 {
        for j in i + 1..32 {
            let dif = formas[i].iter().zip(&formas[j]).filter(|(a, b)| a != b).count();
            assert!(dif > 12, "{} e {} têm quase a mesma silhueta ({dif})", nomes[i], nomes[j]);
        }
    }
    assert!(icone("nao_existe", &mut Palette::default()).is_err());
}

#[test]
fn barra_nao_mente() {
    let k = kit("sombrio").unwrap();
    let vida = k.palette.ramp("vida").unwrap().idx.clone();
    let cheio = |v: f32, d: f32| {
        let mut s = Sprite::new(108, 14);
        barra(&mut s, &k, "vida", r(0, 0, 108, 14), v, d);
        (4..104).filter(|&x| vida.contains(&s.get(x, 6))).count()
    };
    assert_eq!((cheio(0.0, 0.0), cheio(1.0, 0.0), cheio(0.5, 0.2)), (0, 100, 50));
    assert_eq!((cheio(0.0001, 0.0), cheio(0.9999, 0.0)), (1, 99));
    assert_eq!((cheio(-3.0, 0.0), cheio(f32::NAN, f32::NAN), cheio(9.0, 9.0)), (0, 0, 100));
    for (w, h) in [(0, 0), (3, 3), (9, 7), (12, 40)] {
        barra(&mut Sprite::new(20, 20), &k, "outra", r(1, 1, w, h), 0.4, 0.4);
    }
}

#[test]
fn tela_completa_em_todos_os_temas() {
    let mut p = Palette::from_colors(&[[30, 30, 60], [200, 90, 40]]);
    p.colors.push([1, 2, 3]);
    let mut h = Sprite::new(40, 60);
    (0..2400).for_each(|i| h.px[i] = (i % 4) as u8);
    for (t, _) in temas() {
        let k = kit(t).unwrap();
        for re in [None, Some((&h, &p)), Some((&Sprite::new(1, 1), &p))] {
            let (s, pal) = tela_exemplo(&k, re).unwrap();
            assert_eq!((s.w, s.h), (480, 270));
            assert!(s.px.iter().all(|&v| v != 0 && (v as usize) < pal.colors.len()), "{t}");
            assert!(pal.len() < 200, "{t}: {} cores", pal.len());
            assert_eq!(pal.colors[..k.palette.colors.len()], k.palette.colors[..]);
        }
    }
}

#[test]
fn json_descreve_cada_estado() {
    let k = kit("").unwrap();
    let v = k.json();
    assert_eq!(v["tema"], "sombrio");
    let b = v["itens"].as_array().unwrap().iter().find(|i| i["nome"] == "botao").unwrap();
    assert_eq!(b["estados"].as_array().unwrap().len(), 4);
    assert!(b["fatias"]["esq"].as_i64().unwrap() > 0);
    assert_eq!(Palette::from_json(&v["paleta"]).unwrap(), k.palette);
}

/// Campo `chave=valor` de uma linha do .fnt.
fn campo(l: &str, k: &str) -> i32 {
    l.split_whitespace().find_map(|p| p.strip_prefix(k)?.strip_prefix('=')).and_then(|v| v.parse().ok()).unwrap_or_else(|| panic!("falta {k} em {l}"))
}

/// Escreve como o motor escreve: só com o .fnt e o .png, letra por letra, da esquerda para a direita.
fn pelo_fnt(out: &mut Sprite, fnt: &str, png: &Sprite, x: i32, y: i32, t: &str) {
    let mut x = x;
    for c in t.chars() {
        let l = fnt.lines().find(|l| l.starts_with("char ") && campo(l, "id") == c as i32).unwrap_or_else(|| panic!("sem '{c}'"));
        let q = r(campo(l, "x"), campo(l, "y"), campo(l, "width"), campo(l, "height"));
        out.blit(&png.crop(q), x + campo(l, "xoffset"), y + campo(l, "yoffset"));
        x += campo(l, "xadvance");
    }
}

#[test]
fn fnt_redesenha_o_mesmo_texto() {
    for (t, _) in temas() {
        let k = kit(t).unwrap();
        let contorno = k.palette.ramp("contorno").unwrap().idx[0];
        let l = fontes(&k);
        assert_eq!(l.len(), 8, "{t}");
        for f in &l {
            let fnt = f.fnt("folha.png");
            let (linha, base) = (f.fonte.linha(), f.base());
            // O leitor da Godot: altura da fonte = size, subida = base, descida = lineHeight - base.
            let (info, comum) = (fnt.lines().next().unwrap(), fnt.lines().nth(1).unwrap());
            assert_eq!((campo(info, "size"), campo(info, "unicode"), campo(info, "outline")), (linha, 1, 0), "{}", f.nome);
            assert_eq!((campo(comum, "lineHeight"), campo(comum, "base"), campo(comum, "pages"), campo(comum, "packed")), (linha, base, 1, 0), "{}", f.nome);
            assert_eq!((campo(comum, "scaleW") as usize, campo(comum, "scaleH") as usize), (f.sprite.w, f.sprite.h), "{}", f.nome);
            assert!(fnt.contains("page id=0 file=\"folha.png\"") && f.sprite.w <= 1024, "{}", f.nome);
            assert!(PT.chars().filter(|&c| tem_glifo(f.fonte, c)).all(|c| fnt.contains(&format!("char id={} ", c as u32))), "{}", f.nome);
            assert_eq!(fnt.lines().filter(|l| l.starts_with("char ")).count(), caracteres(f.fonte).len(), "{}", f.nome);
            let frase = "Ação! Coração, pinguim: 12/40 (já)";
            let (w, h) = (largura(f.fonte, frase) as usize + 8, linha as usize + 8);
            let (mut a, mut b) = (Sprite::new(w, h), Sprite::new(w, h));
            pelo_fnt(&mut a, &fnt, &f.sprite, 4, 4, frase);
            let topo = 4 + base - f.fonte.altura();
            match f.variante {
                "liso" => drop(texto(&mut b, f.fonte, 4, topo, frase, 1, None)),
                "contorno" => drop(texto_contornado(&mut b, f.fonte, 4, topo, frase, 1, 2)),
                v => {
                    let i = &k.palette.ramp(if v == "ruim" { "perigo" } else { "letreiro" }).unwrap().idx;
                    cartaz(&mut b, f.fonte, 4, topo, frase, &std::array::from_fn(|j| i[j]), contorno);
                }
            }
            // Compara as cores: cada fonte grava a própria paleta. Lisa e contorno usam 1 = branco e 2 = borda.
            let pal = |i: u8| if f.fonte.cartaz() { k.palette.rgb(i) } else { [[0; 3], [255; 3], k.palette.rgb(contorno)][i as usize] };
            let difere = (0..a.px.len()).filter(|&i| (a.px[i] == 0) != (b.px[i] == 0) || a.px[i] != 0 && f.palette.rgb(a.px[i]) != pal(b.px[i])).count();
            assert_eq!(difere, 0, "{t}/{}: {difere} px diferentes", f.nome);
        }
    }
}
