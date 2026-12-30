//! Da foto ou do desenho ao personagem de 8 direções: quem opera descreve em palavras o que vê, e as cores
//! saem da imagem, peça por peça.

use crate::cmd::protegido;
use crate::export::{caminho, gravar};
use pf_core::color::{dist, hex, hue_diff, oklab, oklch, oklch_to_rgb, Rgb};
use pf_core::{io, Palette, Res, Rgba, Sprite};
use pf_vision::partes::{self, CorDaParte};
use pf_volume::{Item, Pedido};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::Path;

/// A pessoa da imagem, com a cor de cada parte do corpo.
pub struct Foto {
    im: Rgba,
    on: Vec<bool>,
    arte: bool,
    pub cores: BTreeMap<&'static str, CorDaParte>,
}

pub fn ler(img: &str, assets: Option<&Path>) -> Res<Foto> {
    let im = io::load_rgba(img)?;
    let a = assets.filter(|a| pf_neural::tem_pose(a)).ok_or("imagem: para tirar as cores da foto é preciso a pasta assets do PixelForce, com modelos/movenet_thunder.onnx. Sem ela, dê as cores com --cores")?;
    let achou = protegido(|| pf_neural::pessoa(a, &im))?;
    let p = achou.ok_or_else(|| format!("imagem: não achei uma pessoa em {img}. Use uma imagem com a figura de frente, da cabeça ao quadril pelo menos; ou tire --imagem e dê as cores com --cores \"principal=#rrggbb,cabelo=...\""))?;
    let cores = partes::cores(&p.im, &p.on, &p.juntas, p.arte);
    Ok(Foto { im: p.im, on: p.on, arte: p.arte, cores })
}

/// O que mais ela veste: muda onde cada peça aparece.
struct Junto {
    /// Há outra peça sobre a camisa.
    por_cima: bool,
    /// Uma peça comprida cobre as coxas.
    comprida: bool,
    /// Bota ou greva cobre a canela.
    bota: bool,
}

/// Onde olhar a cor de uma peça, da parte melhor para a pior.
fn parte_da_peca(p: &str, j: &Junto) -> &'static [&'static str] {
    match p {
        "camisa" | "camiseta" | "regata" | "tunica" | "robe" | "vestido" | "sobretudo" if j.por_cima => &["braco", "antebraco"],
        "robe" | "vestido" | "sobretudo" | "tunica" => &["peito", "coxa", "braco"],
        "camisa" | "camiseta" | "regata" | "colete" => &["peito", "braco"],
        "tabardo" | "avental" | "cota" | "couraca" | "armadura_couro" | "escamas" => &["peito", "coxa"],
        "ombreiras" | "ombreiras_couro" | "ombreiras_espinho" => &["ombro", "peito"],
        "bracadeiras" => &["antebraco"],
        "manoplas" => &["antebraco", "mao"],
        "luvas" => &["mao"],
        // Debaixo de avental ou robe a calça só aparece na canela; com bota, em lugar nenhum.
        "calca" if j.comprida && !j.bota => &["canela"],
        "calca" | "calcao" if j.comprida => &[],
        "calca" | "calcao" | "saia" => &["coxa"],
        "grevas" => &["coxa", "canela"],
        "botas" | "botas_altas" => &["canela", "pe"],
        "botas_metal" | "sapatos" => &["pe"],
        "cinto" | "faixa" => &["cintura"],
        "capa" | "capa_curta" => &["lado"],
        "elmo" | "elmo_fechado" | "elmo_chifres" | "elmo_crista" | "elmo_alado" | "kabuto" | "capacete_campanha" | "capacete_visor" | "chapeu" | "chapeu_mago" | "chapeu_bobo" | "capuz" | "bandana" => &["aro", "cabeca"],
        "mascara" => &["queixo"],
        _ => &[],
    }
}

/// A cor de uma peça é a da parte que recebe luz. Na imagem se vê o tom que mais aparece no corpo, que a
/// rampa faz com `k` da luz dela, um pouco mais perto do azul e do vermelho (medido em 12 cores: 0,78 em
/// roupa). Desfaz as duas coisas, para o sprite mostrar a cor que a imagem mostra. `teto`: a peça não fica
/// mais clara que o tom mais claro que ela tem na imagem.
fn acesa(c: Rgb, k: f32, teto: f32) -> Rgb {
    let [l, ch, h] = oklch(c);
    let m = (l / k).min(teto.min(0.95)).max(l);
    let t = ((m - l) / (0.60 * m + 0.03)).clamp(0.0, 0.9);
    let d = hue_diff(h, 285.0);
    let gira = if ch < 0.02 { 0.0 } else if d.abs() <= 30.0 * (1.0 - t) { d - d / (1.0 - t) } else { -30.0 * t * d.signum() };
    oklch_to_rgb(m, ch / (1.0 + 0.45 * t * (1.0 - t) - 0.22 * t), h + gira)
}

/// Pele de gente: do marrom escuro ao rosado claro. Máscara, elmo e sombra não passam.
fn pele_de_gente(c: Rgb) -> bool {
    let [l, ch, h] = oklch(c);
    (0.30..0.97).contains(&l) && (0.022..0.17).contains(&ch) && (22.0..92.0).contains(&h)
}

fn cobre_a_cabeca(p: &str) -> bool {
    parte_da_peca(p, &Junto { por_cima: false, comprida: false, bota: false }).contains(&"aro")
}
fn cobre_o_rosto(p: &str) -> bool {
    matches!(p, "elmo_fechado" | "capacete_visor" | "mascara_corvo" | "mascara")
}

impl Foto {
    /// Cor de enfeite sobre uma peça de cor `c`: a primeira das `partes` que tem outro matiz. Quase preto só serve
    /// se não houver outra: em sprite costuma ser o contorno da peça vizinha.
    fn friso(&self, c: Rgb, partes: &[&str], barba: Option<Rgb>) -> Option<Rgb> {
        let ab = |c: Rgb| { let q = oklab(c); [q[1], q[2]] };
        let outro = |o: &Rgb| { let (a, b) = (ab(*o), ab(c)); (a[0] - b[0]).hypot(a[1] - b[1]) > 0.045 };
        let l: Vec<Rgb> = partes.iter().filter_map(|p| self.cores.get(p)).flat_map(|p| [p.outra, Some(p.cor)]).flatten().filter(|o| outro(o) && barba.is_none_or(|b| dist(b, *o) > 0.06)).collect();
        l.iter().find(|o| oklch(**o)[0] > 0.26).or(l.first()).map(|o| acesa(*o, 0.90, 1.0))
    }

    /// Pinta o pedido com as cores da imagem. O que a frase ou as opções já disseram (`ditas`) fica.
    pub fn pintar(&self, d: &mut Pedido, ditas: &[String]) -> Value {
        let nome = |i: &Item| match i { Item::Nome(n) => n.split(':').next().unwrap_or("").to_string(), Item::Peca { peca, .. } => peca.clone() };
        let pecas: Vec<String> = d.roupa.iter().map(nome).collect();
        let tem = |v: &[&str]| pecas.iter().any(|p| v.contains(&p.as_str()));
        let junto = Junto {
            por_cima: tem(&["colete", "tabardo", "avental", "couraca", "armadura_couro", "escamas", "cota"]),
            comprida: tem(&["avental", "tabardo", "robe", "vestido", "sobretudo", "saia"]),
            bota: tem(&["botas", "botas_altas", "grevas"]),
        };
        let barba = !d.barba.is_empty() && d.barba != "nenhuma";
        // Barba comprida cai sobre o peito: a cor dela não é a da roupa.
        let da_barba = self.cores.get("queixo").filter(|_| barba).map(|c| c.cor);
        let (mut usei, mut faltou) = (Map::new(), vec![]);
        // Robe e vestido descem até o pé: a canela que se vê é a barra deles, não bota nem couro.
        let barra = tem(&["robe", "vestido"]).then(|| self.cores.get("coxa").map(|c| c.cor)).flatten();
        let coberta = |parte: &str, c: Rgb| parte == "canela" && barra.is_some_and(|b| dist(b, c) < 0.09);
        // A cor da roupa do tronco, já sem a barba.
        let mut corpo: Option<Rgb> = None;
        for i in d.roupa.iter_mut() {
            let n = nome(i);
            if ditas.contains(&n) || d.cores.contains_key(&n) {
                continue;
            }
            // Coroa é o que brilha na beirada da cabeça; sem isso, fica no ouro dela.
            if n == "coroa" || n == "tiara" {
                let croma = |c: &Rgb| oklch(*c)[1];
                if let Some(c) = self.cores.get("aro").and_then(|c| [Some(c.cor), c.outra].into_iter().flatten().max_by(|a, b| croma(a).total_cmp(&croma(b)))).filter(|c| croma(c) > 0.07) {
                    // Na beirada ela está na sombra; no alto da cabeça, acesa.
                    let rosto = self.cores.get("rosto").map(|c| c.cor);
                    let luz = |c: &Rgb| oklch(*c)[0];
                    let alto = self.cores.get("cabeca").into_iter().flat_map(|k| [Some(k.cor), k.outra]).flatten().filter(|k| croma(k) > 0.07 && luz(k) > luz(&c) && hue_diff(oklch(*k)[2], oklch(c)[2]).abs() < 40.0 && rosto.is_none_or(|r| dist(r, *k) > 0.08)).max_by(|a, b| luz(a).total_cmp(&luz(b)));
                    let c = hex(match alto { Some(c) if self.arte => c, _ => acesa(alto.unwrap_or(c), 0.90, 1.0) });
                    usei.insert(n.clone(), json!(c));
                    *i = Item::Peca { peca: n, cor: c, detalhe: String::new() };
                }
                continue;
            }
            let onde = parte_da_peca(&n, &junto);
            let vistas = || onde.iter().filter_map(|p| self.cores.get(p).map(|c| (*p, c))).filter(|(p, c)| da_barba.is_none_or(|b| dist(b, c.cor) > 0.06) && !(n.starts_with("botas") && coberta(p, c.cor)));
            // Roupa comprida é da mesma cor no peito, na coxa e na manga: vale a que se repete, que no peito
            // pode haver barba, cabelo ou enfeite.
            let repete = |c: &CorDaParte| ["peito", "coxa", "braco"].iter().filter_map(|n| self.cores.get(n)).filter(|o| dist(o.cor, c.cor) < 0.09).count() > 1;
            let comprida = matches!(n.as_str(), "robe" | "vestido" | "sobretudo" | "tunica");
            let inteira = self.cores.get("veste").filter(|_| comprida).map(|c| ("coxa", c));
            let Some((parte, c)) = inteira.or_else(|| vistas().find(|(_, c)| comprida && repete(c))).or_else(|| vistas().next()) else {
                // Peça que esta conta não sabe olhar (asas, bolsa) fica como é; as outras, avisa.
                if !onde.is_empty() || matches!(n.as_str(), "calca" | "calcao") {
                    faltou.push(n);
                }
                continue;
            };
            // Cinto e faixa são finos: quase só mostram a parte acesa.
            let k = match n.as_str() {
                _ if parte == "cintura" => if self.arte { 1.0 } else { 0.90 },
                // A trama da malha escurece a peça inteira.
                "cota" | "escamas" => 0.66,
                // De frente se vê a capa por dentro, na sombra.
                "capa" | "capa_curta" if self.arte => 0.66,
                _ => 0.78,
            };
            let cor = acesa(c.cor, k, c.claro);
            // Friso: a segunda cor da parte, se for mesmo outra cor; senão, um tom fechado da própria peça, que a
            // imagem não mostrou ouro nenhum.
            let friso = if d.cores.contains_key("detalhe") { String::new() } else { hex(self.friso(c.cor, &[parte, if comprida { "meio" } else { parte }], da_barba).unwrap_or_else(|| { let [l, ch, h] = oklch(cor); oklch_to_rgb(if l > 0.45 { l - 0.17 } else { l + 0.13 }, ch, h) })) };
            usei.insert(n.clone(), json!(hex(cor)));
            if corpo.is_none() && ["peito", "coxa"].contains(&onde[0]) && !matches!(n.as_str(), "calca" | "calcao" | "saia" | "grevas") {
                corpo = Some(c.cor);
            }
            *i = Item::Peca { peca: n, cor: hex(cor), detalhe: friso };
        }
        if let (false, Some(c)) = (d.cores.contains_key("detalhe"), corpo.or(self.cores.get("peito").map(|c| c.cor)).and_then(|c| self.friso(c, &["peito", "meio", "cintura"], da_barba))) {
            d.cores.insert("detalhe".into(), hex(c));
            usei.insert("detalhe".into(), json!(hex(c)));
        }
        let tapada = pecas.iter().any(|p| cobre_a_cabeca(p));
        let sem_rosto = pecas.iter().any(|p| cobre_o_rosto(p));
        // Rosto coberto por máscara, sombra ou aba não diz a cor da pele de uma pessoa.
        let gente = pf_volume::pele_da_raca(&d.raca).is_some_and(pele_de_gente);
        // Rosto da cor do chapéu ou da roupa é capuz: a rede errou o lugar, ou ele está coberto.
        let pano = |c: Rgb| ["cabeca", "ombro", "peito"].iter().filter_map(|n| self.cores.get(n)).any(|o| dist(o.cor, c) < 0.06);
        let rosto_visto = self.cores.get("rosto").is_some_and(|c| if gente { pele_de_gente(c.cor) } else { !pano(c.cor) });
        // De capuz, o cabelo é o que aparece na testa e não é da cor dele.
        let franja = pecas.iter().any(|p| p == "capuz").then(|| self.cores.get("cabeca").zip(self.cores.get("aro"))).flatten().and_then(|(c, a)| [Some(c.cor), c.outra].into_iter().flatten().find(|x| dist(*x, a.cor) > 0.10 && !(gente && pele_de_gente(*x) && oklch(*x)[0] > 0.62)));
        let cor_de = |parte: &str| self.cores.get(parte).map(|c| c.cor).filter(|c| !coberta(parte, *c));
        // Coroa brilha mais que o cabelo e toma o alto da cabeça: o cabelo é a outra cor dali.
        let aberta = tem(&["coroa", "tiara"]).then(|| {
            let ouro = |c: Rgb| { let [_, ch, h] = oklch(c); ch > 0.07 && hue_diff(h, 80.0).abs() < 35.0 };
            let rosto = self.cores.get("rosto").map(|c| c.cor);
            ["cabeca", "aro"].iter().filter_map(|n| self.cores.get(n)).flat_map(|c| [Some(c.cor), c.outra]).flatten().find(|x| !ouro(*x) && rosto.is_none_or(|r| dist(r, *x) > 0.08) && !(gente && pele_de_gente(*x) && oklch(*x)[0] > 0.62))
        }).flatten().or(cor_de("cabeca"));
        let claro_de = |parte: &str| self.cores.get(parte).map_or(1.0, |c| c.claro);
        for (papel, cor, vale, k, teto) in [("pele", cor_de("rosto"), !sem_rosto && rosto_visto, 0.93, claro_de("rosto")), ("cabelo", if tapada { franja } else { aberta }, true, 0.90, claro_de("cabeca")), ("barba", da_barba, barba, 0.90, claro_de("queixo")), ("principal", corpo.or(cor_de("peito")), true, 0.78, claro_de("peito")), ("secundaria", cor_de("coxa"), true, 0.78, claro_de("coxa")), ("couro", cor_de("canela"), true, 0.78, claro_de("canela"))] {
            if let (true, false, Some(c)) = (vale, d.cores.contains_key(papel), cor) {
                let cor = hex(acesa(c, k, teto));
                d.cores.insert(papel.into(), cor.clone());
                usei.insert(papel.into(), json!(cor));
            }
        }
        if !sem_rosto && !rosto_visto && !d.cores.contains_key("pele") {
            faltou.push("pele".into());
        }
        let vi: Map<String, Value> = self.cores.iter().map(|(n, c)| (n.to_string(), match c.outra { Some(o) => json!([hex(c.cor), hex(o)]), None => json!(hex(c.cor)) })).collect();
        let mut v = json!({"cores": vi, "usei_em": usei});
        if !faltou.is_empty() {
            v["sem_cor_na_imagem"] = json!(faltou);
        }
        v
    }

    /// Imagem para conferir: a original ao lado do sprite de frente.
    pub fn comparar(&self, arq: &Path, s: &Sprite, pal: &Palette) -> Res<String> {
        const ALTO: usize = 560;
        let (w, h) = (self.im.w, self.im.h);
        let dentro: Vec<usize> = (0..w * h).filter(|&i| self.on[i]).collect();
        let (x0, x1) = (dentro.iter().map(|i| i % w).min().unwrap_or(0), dentro.iter().map(|i| i % w).max().unwrap_or(w - 1));
        let (y0, y1) = (dentro.iter().map(|i| i / w).min().unwrap_or(0), dentro.iter().map(|i| i / w).max().unwrap_or(h - 1));
        let (iw, ih) = (x1 - x0 + 1, y1 - y0 + 1);
        let b = s.bbox().unwrap_or(pf_core::Rect { x0: 0, y0: 0, x1: s.w as i32, y1: s.h as i32 });
        let k = (ALTO / b.h().max(1) as usize).max(1);
        let fw = (iw * ALTO / ih).clamp(1, 900);
        let mut o = Rgba::new(fw + b.w() as usize * k + 36, ALTO + 24);
        o.px.fill([70, 70, 82, 255]);
        let ow = o.w;
        for y in 0..ALTO {
            for x in 0..fw {
                // Média da área que cai em cada ponto; ampliada, repete.
                let (a, c) = (x0 + x * iw / fw, (x0 + (x + 1) * iw / fw).max(x0 + x * iw / fw + 1));
                let (e, f) = (y0 + y * ih / ALTO, (y0 + (y + 1) * ih / ALTO).max(y0 + y * ih / ALTO + 1));
                let (mut t, mut n) = ([0u32; 3], 0);
                for v in e..f.min(h) {
                    for u in a..c.min(w) {
                        let p = self.im.px[v * w + u];
                        if p[3] >= 128 {
                            (0..3).for_each(|q| t[q] += p[q] as u32);
                            n += 1;
                        }
                    }
                }
                if n > 0 {
                    o.px[(y + 12) * ow + x + 12] = [(t[0] / n) as u8, (t[1] / n) as u8, (t[2] / n) as u8, 255];
                }
            }
        }
        for y in 0..b.h() as usize * k {
            for x in 0..b.w() as usize * k {
                let q = s.get(b.x0 + (x / k) as i32, b.y0 + (y / k) as i32);
                if q != 0 && y + 12 < o.h {
                    let c = pal.rgb(q);
                    o.px[(y + 12) * ow + fw + 24 + x] = [c[0], c[1], c[2], 255];
                }
            }
        }
        gravar(arq, &io::encode_rgba(&o)?)?;
        Ok(caminho(arq))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn foto(c: &[(&'static str, Rgb, Option<Rgb>)]) -> Foto {
        Foto { im: Rgba::new(4, 4), on: vec![true; 16], arte: true, cores: c.iter().map(|&(n, cor, outra)| (n, CorDaParte { cor, outra, claro: 1.0, area: 50 })).collect() }
    }
    fn pedido(frase: &str) -> (Pedido, Vec<String>) {
        let f = pf_volume::ler_frase(frase);
        (f.pedido, f.cores_ditas)
    }
    fn usei(v: &Value, k: &str) -> Rgb {
        pf_core::color::parse_hex(v["usei_em"][k].as_str().unwrap_or_else(|| panic!("sem {k}: {v}"))).unwrap()
    }

    #[test]
    fn a_cor_vista_vira_a_cor_da_peca() {
        // O tom que mais aparece no corpo é o do meio da rampa de 5; dele tem de sair a cor que a gerou.
        for base in [[232, 176, 64], [116, 60, 31], [63, 143, 74], [43, 61, 142], [115, 72, 168], [194, 58, 58], [122, 130, 149], [230, 235, 250]] {
            let visto = pf_volume::rampa(base, 5, 0.0)[2];
            let volta = acesa(visto, 0.78, 1.0);
            assert!(dist(volta, base) < 0.035, "{} voltou como {}", hex(base), hex(volta));
        }
        // Peça que só mostra o tom claro não clareia mais.
        assert!(dist(acesa([143, 183, 112], 0.78, 0.73), [143, 183, 112]) < 0.04);
    }

    #[test]
    fn a_frase_vale_mais_e_cada_peca_olha_o_seu_lugar() {
        let f = foto(&[("peito", [40, 60, 140], None), ("braco", [200, 200, 205], None), ("coxa", [90, 60, 40], None), ("canela", [30, 30, 34], None), ("cintura", [150, 30, 30], None), ("cabeca", [200, 90, 40], None), ("rosto", [240, 200, 170], None)]);
        let (mut d, ditas) = pedido("guerreiro de camisa verde, colete, calça, cinto e botas");
        let v = f.pintar(&mut d, &ditas);
        assert!(v["usei_em"].get("camisa").is_none(), "a frase disse verde: {v}");
        for (k, quer) in [("colete", [40, 60, 140]), ("calca", [90, 60, 40]), ("botas", [30, 30, 34]), ("cinto", [150, 30, 30]), ("cabelo", [200, 90, 40]), ("pele", [240, 200, 170])] {
            let [a, b] = [usei(&v, k), quer].map(|c| oklch(c)[2]);
            assert!(hue_diff(a, b).abs() < 16.0 || oklch(quer)[1] < 0.02, "{k}: {} de {}", hex(usei(&v, k)), hex(quer));
        }
        // Sem cor escrita, a camisa por baixo do colete é a da manga.
        let (mut d, ditas) = pedido("guerreiro de camisa, colete");
        assert!(oklch(usei(&f.pintar(&mut d, &ditas), "camisa"))[1] < 0.02);
    }

    #[test]
    fn barba_capuz_e_avental_nao_enganam() {
        let (roxo, branco, ouro) = ([79, 41, 139], [168, 171, 186], [188, 117, 0]);
        let f = foto(&[("peito", branco, Some(roxo)), ("coxa", roxo, None), ("braco", roxo, None), ("queixo", branco, None), ("meio", roxo, Some(ouro)), ("canela", roxo, None)]);
        let (mut d, ditas) = pedido("rei de barba, robe");
        let v = f.pintar(&mut d, &ditas);
        assert!(oklch(usei(&v, "robe"))[1] > 0.10, "o robe pegou a cor da barba: {v}");
        assert!(hue_diff(oklch(usei(&v, "detalhe"))[2], oklch(ouro)[2]).abs() < 20.0, "{v}");
        // Capuz pela beirada; o cabelo é o que aparece dentro dele.
        let f = foto(&[("aro", [63, 143, 74], None), ("cabeca", [33, 32, 43], Some([143, 183, 112])), ("rosto", [240, 200, 170], None), ("peito", roxo, None)]);
        let (mut d, ditas) = pedido("ladra de capuz");
        let v = f.pintar(&mut d, &ditas);
        assert!(oklch(usei(&v, "capuz"))[1] > 0.08 && oklch(usei(&v, "cabelo"))[1] < 0.04, "{v}");
        // Calça debaixo do avental: na canela; com bota por cima, não há como saber e isso é dito.
        let f = foto(&[("peito", branco, None), ("coxa", branco, None), ("canela", [43, 61, 142], None), ("braco", [230, 110, 40], None)]);
        let (mut d, ditas) = pedido("padeiro de avental, camisa, calça, sapatos");
        assert!(oklch(usei(&f.pintar(&mut d, &ditas), "calca"))[1] > 0.08);
        let (mut d, ditas) = pedido("padeiro de avental, camisa, calça, botas");
        assert!(f.pintar(&mut d, &ditas)["sem_cor_na_imagem"].as_array().is_some_and(|l| l.contains(&json!("calca"))));
    }

    #[test]
    fn personagem_volta_com_as_mesmas_cores_e_paisagem_da_erro() {
        let Some(raiz) = crate::cmd::achar_raiz().filter(|r| pf_neural::tem_pose(&r.join("assets"))) else { return };
        let dir = std::env::temp_dir().join(format!("pf_foto_{}", std::process::id()));
        let faz = |frase: &str, nome: &str, img: Option<&Path>| {
            let mut q = json!({"pedido": frase, "saida": caminho(&dir.join(nome)), "acoes": "idle", "assets": caminho(&raiz.join("assets"))});
            if let Some(i) = img {
                q["imagem"] = json!(caminho(i));
            }
            crate::criar::criar(&q).map(|r| r.0)
        };
        // Desenha com cores ditas, refaz só pela imagem e compara pixel a pixel.
        faz("rei de barba branca, robe roxo e coroa", "a", None).unwrap();
        let v = faz("rei de barba, robe e coroa", "b", Some(&dir.join("a/a_frente.png"))).unwrap();
        assert_eq!(v["aprovado"], true);
        let abre = |n: &str| io::load_png(dir.join(format!("{n}/{n}_frente.png"))).unwrap();
        let ((a, pa), (b, pb)) = (abre("a"), abre("b"));
        assert_eq!((a.w, a.h), (b.w, b.h));
        let d: Vec<f32> = a.px.iter().zip(&b.px).filter(|(x, y)| **x != 0 && **y != 0).map(|(x, y)| dist(pa.rgb(*x), pb.rgb(*y))).collect();
        let media = d.iter().sum::<f32>() / d.len() as f32;
        assert!(media < 0.06, "as cores mudaram: {media}");
        assert!(dir.join("b/previas/b_imagem.png").is_file());
        // Lugar sem ninguém não vira personagem.
        let e = faz("guerreiro", "c", Some(&raiz.join("assets/refs/lugar.png"))).unwrap_err();
        assert!(e.contains("não achei uma pessoa"), "{e}");
        std::fs::remove_dir_all(&dir).ok();
    }
}
