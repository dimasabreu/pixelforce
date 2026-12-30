//! O que faz um golpe se ler: rastro da arma no ar, clarão e tranco de quem leva.
use pf_core::{Anim, Palette};
use pf_volume::{animar, animar_e_conferir, criar, Conjunto, Ficha, Item, Modelo, Mov, Pedido, VolOpt, ARMAS, DIRECOES};
use rayon::prelude::*;
use std::path::Path;
use std::sync::OnceLock;

fn clip(n: &str) -> pf_motion::Clip {
    static L: OnceLock<pf_motion::Library> = OnceLock::new();
    L.get_or_init(|| pf_motion::Library::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets"))).unwrap()).get(n, &Default::default()).unwrap()
}
/// Quanto o personagem comum é maior que o de 80 px, em que os pontos e limites daqui foram medidos.
const K: f32 = pf_volume::PESSOA / 80.0;
fn giros() -> Vec<f32> {
    DIRECOES.iter().map(|d| d.1).collect()
}
fn faz(m: &Modelo, acao: &str) -> (Vec<Anim>, Palette) {
    animar(m, &clip(acao), &giros(), &VolOpt::default()).unwrap()
}
fn quem(arma: &str, roupa: &[&str]) -> Modelo {
    criar(&Pedido { raca: "humano".into(), arma: arma.into(), roupa: roupa.iter().map(|r| Item::ler(r)).collect(), ..Default::default() }).unwrap().modelo
}

#[test]
fn todo_golpe_de_arma_deixa_rastro_e_so_ele() {
    ARMAS.par_iter().for_each(|&(arma, _, acao)| {
        let com = quem(arma, &[]);
        let sem = Modelo { rastro: "nao".into(), ..com.clone() };
        let (a, pal) = faz(&com, acao);
        let (b, pal_b) = faz(&sem, acao);
        let atira = matches!(acao, "attack_bow" | "attack_crossbow" | "attack_pistol" | "cast" | "attack_unarmed");
        let c = clip(acao);
        let hit = c.events.iter().find(|e| e.name == "golpe").map_or(0, |e| e.frame);
        let preparo = (0..hit).max_by_key(|&k| c.frames[k].ms).unwrap_or(0);
        let mut vistas = 0;
        for (d, (a, b)) in a.iter().zip(&b).enumerate() {
            // Cada desenho tem o seu recorte: compara pelo pivô. A folga é o arredondamento do outro recorte.
            let difere = |f: usize| {
                let (s, t) = (&a.frames[f].sprite, &b.frames[f].sprite);
                let cor = |s: &pf_core::Sprite, p: (i32, i32), x: i32, y: i32| s.get(x + p.0, y + p.1);
                (-200..200).flat_map(|y| (-200..200).map(move |x| (x, y))).filter(|&(x, y)| pal.rgb(cor(s, a.pivot, x, y)) != pal_b.rgb(cor(t, b.pivot, x, y)) || (cor(s, a.pivot, x, y) == 0) != (cor(t, b.pivot, x, y) == 0)).count()
            };
            let mudou: Vec<usize> = (0..a.frames.len()).filter(|&f| difere(f) > 20).collect();
            if atira {
                assert!(mudou.is_empty(), "{arma} não corta, mas mudou {mudou:?}");
            } else {
                assert!(mudou.len() <= 6 && mudou.iter().all(|&f| f > preparo), "{arma} direção {d}: rastro em {mudou:?}, preparo {preparo}, golpe {hit}");
                // O risco fino da estocada cabe na folga; mas ele aumenta o desenho, e o arredondamento não.
                let cresce = |f: usize| a.frames[f].sprite.count_opaque() > b.frames[f].sprite.count_opaque() + 10;
                vistas += (!mudou.is_empty() || (preparo + 1..a.frames.len()).any(cresce)) as usize;
            }
        }
        // De costas o corpo pode tapar o arco inteiro; a estocada para quem olha não tem risco a mostrar.
        assert!(atira || vistas >= if acao == "attack_spear" || arma == "adaga" { 5 } else { 6 }, "{arma}: rastro só em {vistas} direções");
    });
}

#[test]
fn dano_comeca_com_clarao_e_joga_o_corpo_para_tras() {
    let m = quem("espada", &["tunica:azul", "calca:preto", "botas"]);
    let c = clip("hurt");
    assert_eq!(c.events.iter().find(|e| e.name == "clarao").map(|e| e.frame), Some(0));
    let (l, pal) = faz(&m, "hurt");
    let claros = |a: &Anim, f: usize| {
        let s = &a.frames[f].sprite;
        s.px.iter().filter(|&&p| p != 0 && pal.luma(p) > 0.84).count() as f32 / s.count_opaque() as f32
    };
    for a in &l {
        assert!(claros(a, 0) > 0.55 && claros(a, 1) < 0.35, "{} {}", claros(a, 0), claros(a, 1));
    }
    // De perfil para a direita, o tranco é para a esquerda e depois volta.
    let meio = |f: usize| { let b = l[2].frames[f].sprite.bbox().unwrap(); b.x0 };
    let n = l[2].frames.len();
    assert!(meio(1) + 2 < meio(n - 1), "{} {}", meio(1), meio(n - 1));
}

#[test]
fn tronco_arqueado_nao_fura_a_capa() {
    let m = quem("espada", &["regata:amarelo", "calca:preto", "botas", "capa:verde"]);
    for acao in ["hurt", "attack_sword"] {
        let (l, pal) = faz(&m, acao);
        // De costas: dentro da capa só há capa. A regata amarela, sem mangas, denuncia o furo.
        let amarelo = |i: u8| { let [r, g, b] = pal.rgb(i).map(i32::from); r > 155 && g > 90 && b < 80 && r > g };
        let verde = |i: u8| { let [r, g, b] = pal.rgb(i).map(i32::from); g > r + 15 && g > b };
        for (f, q) in l[4].frames.iter().enumerate().skip(1) {
            let s = &q.sprite;
            // A gola da regata aparece no pescoço, acima da beirada da capa: conta daí para baixo.
            let topo = (0..s.h as i32).find(|&y| (0..s.w as i32).any(|x| verde(s.get(x, y)))).unwrap();
            let furos: usize = (topo + (5.0 * K) as i32..s.h as i32)
                .map(|y| {
                    let v: Vec<i32> = (0..s.w as i32).filter(|&x| verde(s.get(x, y))).collect();
                    let (Some(&a), Some(&b)) = (v.first(), v.last()) else { return 0 };
                    (a + 2..b - 1).filter(|&x| amarelo(s.get(x, y))).count()
                })
                .sum();
            assert!(furos < 4, "{acao} quadro {f}: {furos} px de roupa no meio da capa");
        }
    }
}

#[test]
fn capa_cobre_a_saia_com_o_corpo_deitado() {
    // Voando, rolando e caindo o quadril se inclina: a capa tem de medir a saia inclinada junto.
    let casos = [("cajado", vec!["robe:azul", "botas", "capa:vermelho"]), ("espada", vec!["couraca", "grevas", "capa:vermelho"])];
    casos.par_iter().flat_map(|c| ["fly", "roll", "death"].par_iter().map(move |a| (c, *a))).for_each(|((arma, roupa), acao)| {
        let (l, _) = animar_e_conferir(&quem(arma, roupa), &clip(acao), &giros(), &VolOpt::default()).unwrap();
        for ((_, d), (nome, _)) in l.iter().zip(DIRECOES) {
            assert!(d.is_empty(), "{roupa:?} {acao}_{nome}: {}", d[0].defeito);
        }
    });
}

#[test]
fn rastro_da_armadura_modular_vai_na_camada_da_arma() {
    let p = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/modelos3d/Knight.glb"));
    let mut f = Ficha::do_arquivo(p, true, &[]).unwrap();
    f.altura = 48.0;
    f.empunhar("espada", "nenhum").unwrap();
    let c = Conjunto::novo(&f, p.parent().unwrap()).unwrap();
    let arma = c.camadas.iter().position(|x| x.encaixe == "arma").unwrap();
    let (k, risco) = (clip("attack_sword"), &c.pal.ramp("aco").expect("rampa do rastro").idx);
    let hit = k.events.iter().find(|e| e.name == "golpe").unwrap().frame;
    let l = c.animar("attack_sword", &Mov::Clipe(k), &giros(), &VolOpt::default(), true).unwrap();
    // De costas o corpo pode tapar o arco; nas outras direções ele tem de estar lá.
    let px = |x: &pf_volume::Direcao, f: usize| x.camadas[arma].frames[f].sprite.px.iter().filter(|p| risco.contains(p)).count();
    let com: Vec<usize> = (0..8).filter(|&d| px(&l[d], hit + 1) > px(&l[d], 0) + 12).collect();
    assert!(com.len() >= 6 && [0, 1, 2, 7].iter().all(|d| com.contains(d)), "{com:?}");
    for (d, x) in l.iter().enumerate() {
        assert!(x.fiel[0] > 0.93, "direção {d}: empilhado errado, {:?}", x.fiel);
    }
}

/// Pixels que a arma muda no desenho em cada direção: parada, no golpe, e parada em cima do rosto.
fn arma_a_vista(arma: &str, acao: &str) -> [[usize; 3]; 8] {
    let com = Modelo { rastro: "nao".into(), ..quem(arma, &["tunica:azul", "calca:preto", "botas"]) };
    let mut sem = com.clone();
    sem.formas.retain(|f| !f.ossos.iter().any(|o| o.starts_with("weapon_")));
    let mut o = [[0; 3]; 8];
    for (k, nome) in ["idle", acao].into_iter().enumerate() {
        let c = clip(nome);
        let f = c.events.iter().find(|e| k == 1 && ["golpe", "projetil"].contains(&e.name.as_str())).map_or(0, |e| e.frame);
        let ((a, p), (b, q)) = (faz(&com, nome), faz(&sem, nome));
        for (d, (a, b)) in a.iter().zip(&b).enumerate() {
            let cor = |a: &Anim, pal: &Palette, x: i32, y: i32| { let i = a.frames[f].sprite.get(x + a.pivot.0, y + a.pivot.1); (i != 0).then(|| pal.rgb(i)) };
            let muda: Vec<(i32, i32)> = (-210..85).flat_map(|y| (-165..165).map(move |x| (x, y))).filter(|&(x, y)| cor(a, &p, x, y).is_some() && cor(a, &p, x, y) != cor(b, &q, x, y)).collect();
            o[d][k] = muda.len();
            if k == 0 {
                // Só onde há rosto: o vazio ao lado da bochecha não conta. Dos olhos à boca, entre 73% e 85% da altura (o queixo fica em 71%), em volta do meio; na diagonal, para o lado do olhar.
                let alto = b.pivot.1 - b.frames[f].sprite.bbox().unwrap().y0;
                let meio = match d { 1 => 4.0 * K, 7 => -4.0 * K, _ => 0.0 };
                o[d][2] = muda.iter().filter(|&&(x, y)| cor(b, &q, x, y).is_some()).filter(|&&(x, y)| (x as f32 - meio).abs() < 6.0 * K && (alto * 73 / 100..alto * 85 / 100).contains(&-y)).count();
            }
        }
    }
    o
}

#[test]
fn toda_arma_aparece_nas_oito_direcoes_e_nao_tapa_o_rosto() {
    ARMAS.par_iter().filter(|a| a.0 != "nenhuma").for_each(|&(arma, _, acao)| {
        // Varinha, pistola, adaga e tocha são menores que a mão fechada mais o braço: de costas o corpo pode tapá-las.
        let curta = ["varinha", "pistola", "adaga", "tocha"].contains(&arma);
        for (d, [parada, golpe, rosto]) in arma_a_vista(arma, acao).into_iter().enumerate() {
            let nome = DIRECOES[d].0;
            let area = |px: f32| (px * K * K) as usize;
            for (quando, px) in [("parada", parada), ("no golpe", golpe)] {
                assert!(px >= if curta { if (3..6).contains(&d) { 0 } else { area(10.0) } } else { area(15.0) }, "{arma} {quando}, direção {nome}: só {px} px à vista");
            }
            assert!(![0, 1, 7].contains(&d) || rosto < area(6.0), "{arma} parada, direção {nome}: {rosto} px em cima do rosto");
        }
    });
}

/// Armas de um fio só: um ponto fora do fio e outro fora das costas, na mesma altura da lâmina. Em px, no referencial
/// da mão, para quem tem 80 px.
const UM_FIO: [(&str, [f32; 2], [f32; 2], &[&str]); 5] = [
    ("katana", [2.6, 19.7], [-5.2, 19.7], &["attack_sword", "attack_sword_2"]),
    ("cimitarra", [5.6, 18.8], [-3.4, 18.8], &["attack_sword", "attack_sword_2"]),
    ("machado", [-15.6, 20.8], [6.7, 20.8], &["attack_axe", "attack_sword"]),
    ("foice", [-19.0, 30.0], [6.3, 30.0], &["attack_greatsword", "attack_spin"]),
    ("alabarda", [-16.5, 15.7], [12.4, 15.7], &["attack_greatsword", "attack_spin"]),
];

/// No arco, a madeira fica para fora e para baixo, com a corda do lado do corpo; na arma de fogo, o cano vai para onde ele
/// olha e o gatilho fica embaixo. Medido no desenho pronto, com dois pontos de cor na arma.
#[test]
fn arco_e_cano_acompanham_o_olhar() {
    // Arma, osso, a ponta que segue o olhar e a outra, no referencial da mão: +Y a ponta, +Z a frente do arco.
    let casos = [("arco", "weapon_l", [0.0, 0.0, 3.0], [0.0, 0.0, -7.0]), ("mosquete", "weapon_r", [0.0, 20.0, 0.0], [0.0, 4.0, 0.0]), ("fuzil", "weapon_r", [0.0, 18.0, 0.0], [0.0, 4.0, 0.0]), ("pistola", "weapon_r", [0.0, 12.0, 0.0], [0.0, 1.0, 0.0]), ("besta", "weapon_r", [0.0, 15.0, 0.0], [0.0, 2.0, 0.0])];
    let casos: Vec<_> = casos.iter().flat_map(|c| ["idle", "walk", "run", "jump", "hurt"].map(move |a| (*c, a))).collect();
    let ruim: Vec<String> = casos.par_iter().flat_map_iter(|&((arma, osso, frente, tras), acao)| {
        let mut m = quem(arma, &["tunica:azul", "calca:preto", "botas"]);
        for (nome, cor, p) in [("p_frente", "#ff00ff", frente), ("p_tras", "#00ff00", tras)] {
            let cores = m.paleta["colors"].as_array_mut().unwrap();
            cores.push(cor.into());
            let i = cores.len();
            m.paleta["ramps"].as_array_mut().unwrap().push(serde_json::json!({"name": nome, "idx": [i, i, i]}));
            m.formas.push(pf_volume::Forma { nome: nome.into(), tipo: "elipsoide".into(), ossos: vec![osso.into()], centro: p.map(|v: f32| v * K), tamanho: [2.2 * K; 3], rampa: nome.into(), quina: 2.0, tampa: [1.0, 1.0], fino: true, ..Default::default() });
        }
        let (a, pal) = faz(&m, acao);
        let (mut l, mut vistos) = (vec![], 0);
        for (d, a) in a.iter().enumerate() {
            let (nome, giro) = DIRECOES[d];
            for (f, q) in a.frames.iter().enumerate() {
                let meio = |rgb: [u8; 3]| {
                    let s = &q.sprite;
                    let v: Vec<(i32, i32)> = (0..s.h as i32).flat_map(|y| (0..s.w as i32).map(move |x| (x, y))).filter(|&(x, y)| s.get(x, y) != 0 && pal.rgb(s.get(x, y)) == rgb).collect();
                    let n = v.len() as f32;
                    (n > 0.0).then(|| [v.iter().map(|p| p.0).sum::<i32>() as f32 / n, v.iter().map(|p| p.1).sum::<i32>() as f32 / n])
                };
                let (Some(x), Some(y)) = (meio([255, 0, 255]), meio([0, 255, 0])) else { continue };
                let v = [x[0] - y[0], x[1] - y[1]];
                vistos += 1;
                let lado = giro.to_radians().sin();
                let certo = (lado.abs() < 0.1 || v[0] * lado > 0.0) && (if arma == "arco" || d == 0 { v[1] > 0.0 } else { true });
                if !certo {
                    l.push(format!("{arma} {acao}_{nome} quadro {f}: {v:?}"));
                }
            }
        }
        assert!(vistos > 8, "{arma} {acao}: quase não aparece ({vistos} quadros)");
        l
    }).collect();
    assert!(ruim.is_empty(), "aponta para o lado errado em:\n{}", ruim.join("\n"));
}

/// O fio olha para onde o personagem olha, como numa bússola: S embaixo, E à direita, N em cima. Só do arranco ao
/// contato ele vai na frente do movimento. Medido no desenho pronto, com um ponto de cor no fio e outro nas costas.
#[test]
fn o_fio_acompanha_o_olhar() {
    let casos: Vec<(&str, [[f32; 2]; 2], &str)> = UM_FIO.iter().flat_map(|&(arma, fio, costas, golpes)| ["idle", "walk", "run", "jump", "block", "hurt"].iter().chain(golpes).map(move |a| (arma, [fio, costas], *a))).collect();
    let ruim: Vec<String> = casos.par_iter().flat_map_iter(|&(arma, pontos, acao)| {
        let mut m = Modelo { rastro: "nao".into(), ..quem(arma, &["tunica:azul", "calca:preto", "botas"]) };
        for (nome, cor, p) in [("p_fio", "#ff00ff", pontos[0]), ("p_costas", "#00ff00", pontos[1])] {
            let cores = m.paleta["colors"].as_array_mut().unwrap();
            cores.push(cor.into());
            let i = cores.len();
            m.paleta["ramps"].as_array_mut().unwrap().push(serde_json::json!({"name": nome, "idx": [i, i, i]}));
            m.formas.push(pf_volume::Forma { nome: nome.into(), tipo: "elipsoide".into(), ossos: vec!["weapon_r".into()], centro: [p[0] * K, p[1] * K, 0.0], tamanho: [1.5 * K, 1.5 * K, 1.8 * K], rampa: nome.into(), quina: 2.0, tampa: [1.0, 1.0], fino: true, ..Default::default() });
        }
        let c = clip(acao);
        let (a, pal) = faz(&m, acao);
        // Do arranco ao resto do golpe, o fio segue o movimento; no giro completo, até o corpo parar de girar.
        let golpe = |n: &str| c.events.iter().find(|e| e.name == n).map(|e| e.frame);
        let rapido = golpe("golpe").map_or(0..0, |hit| (0..hit).max_by_key(|&k| c.frames[k].ms).unwrap() + 1..hit + 2 + (acao == "attack_spin") as usize * 9);
        let haste = ["foice", "alabarda"].contains(&arma);
        let (mut l, mut vistos) = (vec![], 0);
        for (d, a) in a.iter().enumerate() {
            let (nome, giro) = DIRECOES[d];
            let rumo = [giro.to_radians().sin(), giro.to_radians().cos()];
            let mut para_tras = 0;
            for (f, q) in a.frames.iter().enumerate() {
                let meio = |rgb: [u8; 3]| {
                    let s = &q.sprite;
                    let v: Vec<(i32, i32)> = (0..s.h as i32).flat_map(|y| (0..s.w as i32).map(move |x| (x, y))).filter(|&(x, y)| s.get(x, y) != 0 && pal.rgb(s.get(x, y)) == rgb).collect();
                    let n = v.len() as f32;
                    (n > 0.0).then(|| [v.iter().map(|p| p.0).sum::<i32>() as f32 / n, v.iter().map(|p| p.1).sum::<i32>() as f32 / n])
                };
                let (Some(x), Some(y)) = (meio([255, 0, 255]), meio([0, 255, 0])) else { continue };
                let v = [x[0] - y[0], x[1] - y[1]];
                vistos += 1;
                if rapido.contains(&f) {
                    continue;
                }
                let k = (v[0] * rumo[0] + v[1] * rumo[1]) / v[0].hypot(v[1]).max(1.0);
                // De frente e de costas, a haste em pé mostra a lâmina para fora do corpo.
                let de_fora = haste && [0, 4].contains(&d) && v[0] * if d == 0 { -1.0 } else { 1.0 } > 1.0;
                // Parado ele aponta mesmo; no golpe, a arma às vezes está no próprio rumo e nenhum lado olha para lá, e um
                // quadro rápido pode acabar o movimento do corte.
                if acao.starts_with("attack") && f > 0 && f + 1 < a.frames.len() {
                    para_tras += if k < -0.55 { c.frames[f].ms } else { 0 };
                } else if k < 0.0 && !(de_fora && k > -0.7) {
                    l.push(format!("{arma} {acao}_{nome} quadro {f}: {k:.2}"));
                }
            }
            if para_tras > 100 {
                l.push(format!("{arma} {acao}_{nome}: {para_tras} ms para trás"));
            }
        }
        assert!(vistos > 8, "{arma} {acao}: a lâmina quase não aparece ({vistos} quadros)");
        l
    }).collect();
    assert!(ruim.is_empty(), "o fio olha para trás em:\n{}", ruim.join("\n"));
}
