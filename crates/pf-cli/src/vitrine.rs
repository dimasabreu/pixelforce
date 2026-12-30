//! Demonstrações que juntam as peças: skill completa em cena, luz girando e câmeras.

use crate::args::numeros;
use crate::cmd::{self, exige, inteiro, numero, opcoes_render, radical, renderizar, texto, Saida};
use crate::export::{self, n2};
use pf_core::{Anim, AnimEvent, Frame, Palette, Res, Sprite};
use pf_motion::{ClipOpt, Library};
use pf_rig::scene::{compose, Actor, Cue};
use pf_rig::{RenderOpt, Rig};
use pf_vfx::FxOpt;
use rayon::prelude::*;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// Duração de cada quadro das cenas.
const PASSO: u32 = 60;

pub struct Ator {
    pub s: Sprite,
    pub pal: Palette,
    pub rig: Rig,
}

impl Ator {
    pub fn abrir(sprite: &Path, rig: &Path) -> Res<Ator> {
        let (s, pal) = export::abrir_sprite(sprite)?;
        Ok(Ator { s, pal, rig: Rig::load(rig)? })
    }

    fn agir(&self, lib: &Library, acao: &str, opt: &RenderOpt) -> Res<(Anim, Palette)> {
        renderizar(&self.s, &self.pal, &self.rig, acao, &lib.get(acao, &ClipOpt::default())?, opt)
    }
}

/// Ponto do quadro levado ao palco, com o pivô em `at`.
fn no_palco(a: &Anim, at: (i32, i32), flip: bool, x: i32, y: i32) -> (f32, f32) {
    let dx = if flip { a.pivot.0 - x } else { x - a.pivot.0 };
    ((at.0 + dx) as f32, (at.1 + y - a.pivot.1) as f32)
}

/// Caixa do corpo em relação ao pivô: (esquerda, topo, direita), já espelhada.
fn corpo(a: &Anim, flip: bool) -> (i32, i32, i32) {
    let Some(b) = a.frames[0].sprite.bbox() else { return (0, 0, 0) };
    let (e, d) = (b.x0 - a.pivot.0, b.x1 - a.pivot.0);
    let (e, d) = if flip { (-d, -e) } else { (e, d) };
    (e, b.y0 - a.pivot.1, d)
}

fn dura(a: &Anim, ate: usize) -> u32 {
    a.frames[..ate].iter().map(|f| f.ms).sum()
}

fn extra(tipo: &str, o: &RenderOpt) -> Map<String, Value> {
    let v = json!({"tipo": tipo, "luz": {"az": n2(o.light_az), "el": n2(o.light_el), "forca": n2(o.light_strength)}, "camera": {"yaw": n2(o.cam_yaw), "pitch": n2(o.cam_pitch)}, "arma": o.weapon});
    v.as_object().cloned().unwrap_or_default()
}

/// Quem entra na cena: a espera e o que ele faz nela, já desenhados e com a cor de cada um.
struct Papel {
    parado: (Anim, Palette),
    age: (Anim, Palette),
    /// O desenho olha para o lado contrário e entra espelhado.
    vira: bool,
}

/// "fogo", "veneno", "fogo:azul", "roxo" → família do efeito (a que tem projétil e impacto) e a cor dele.
fn magia(escrita: &str) -> Res<(String, String)> {
    let (nome, cor) = escrita.split_once(':').map_or((escrita.trim(), ""), |(a, b)| (a.trim(), b.trim()));
    let nomes: Vec<&str> = pf_vfx::names().iter().map(|n| n.0).chain(pf_vfx::TINGIDOS.iter().map(|t| t.0)).collect();
    let familia = |n: &str| ["_projetil", "_impacto"].iter().all(|s| nomes.contains(&format!("{n}{s}").as_str()));
    let quer = pf_vfx::elemento(nome).unwrap_or(nome);
    if familia(quer) {
        return Ok((quer.into(), cor.into()));
    }
    // Elemento que é só cor (fogo_azul, sangue, vento) e cor pura tingem a família que combina com eles.
    if cor.is_empty() && (pf_vfx::elemento(nome).is_some() || pf_volume::cor(nome).is_ok()) {
        return Ok((if quer.starts_with("fogo") { "fogo" } else { "arcano" }.into(), quer.into()));
    }
    let l: Vec<&str> = nomes.iter().filter_map(|n| n.strip_suffix("_projetil")).filter(|n| familia(n)).collect();
    Err(format!("elemento '{escrita}' não existe; use {}, com ou sem cor (fogo:azul, gelo:#ff66cc)", l.join(", ")))
}

/// Conjuração, projétil saindo da mão, impacto e o alvo levando o golpe. Em `pasta` saem os sheets da magia para o
/// jogo; a cena é um GIF, para olhar.
pub fn compor_skill(lib: &Library, a: &Ator, alvo: Option<&Ator>, elemento: &str, pasta: &Path, nome: &str, p: &Value) -> Saida {
    let opt = opcoes_render(p)?;
    // O alvo usa a própria arma; a pedida é só de quem lança.
    let opt_alvo = RenderOpt { weapon: None, ..opt.clone() };
    let (familia, cor) = magia(elemento)?;
    let quem = Papel { parado: a.agir(lib, "idle", &opt)?, age: a.agir(lib, "cast", &opt)?, vira: a.rig.facing < 0.0 };
    let alvo = alvo.map(|b| Res::Ok(Papel { parado: b.agir(lib, "idle", &opt_alvo)?, age: b.agir(lib, "hurt", &opt_alvo)?, vira: b.rig.facing > 0.0 })).transpose()?;
    // Quem já segura uma chama viva não precisa de outra para conjurar fogo.
    let chama = familia == "fogo" && a.rig.parts.iter().any(|p| p.kind == "flame");
    let (cena, pal) = encenar(quem, alvo.as_ref(), &a.pal, &familia, &cor, 0.0, nome, !chama)?;
    let mut um = [cena];
    export::uniformizar(&mut um);
    let mut ex = extra("skill", &opt);
    ex.insert("elemento".into(), json!(elemento));
    let mut v = export::gravar_sheet(pasta, nome, &um, &pal, ex)?;
    v["ok"] = json!(true);
    descrever(&mut v, &um[0], elemento, alvo.is_some());
    crate::lint::veredito_da_imagem(&mut v, &[(nome.into(), crate::lint::animacao(&um[0], &pal))]);
    Ok((v, em_tres_tempos(&um[0], &pal)))
}

/// A cena numa imagem só, para olhar: conjura, voa e acerta, com o número de cada quadro. Quadro igual ao anterior não entra.
fn em_tres_tempos(cena: &Anim, pal: &Palette) -> Option<Vec<u8>> {
    let n = cena.frames.len();
    let em = |nome: &str, sem: usize| cena.events.iter().find(|e| e.name == nome).map_or(sem, |e| e.frame).min(n);
    let (tiro, acerto) = (em("projetil", n / 3), em("impacto", n * 2 / 3));
    let blocos: Vec<(Anim, Vec<usize>)> = [("conjura", 0..tiro), ("voa", tiro..acerto), ("acerta", acerto..n)]
        .into_iter()
        .filter_map(|(nome, faixa)| {
            let nums: Vec<usize> = faixa.filter(|&k| k == 0 || cena.frames[k].sprite != cena.frames[k - 1].sprite).collect();
            (!nums.is_empty()).then(|| (Anim { name: nome.into(), frames: nums.iter().map(|&k| cena.frames[k].clone()).collect(), ..cena.clone() }, nums))
        })
        .collect();
    let (l, nums): (Vec<Anim>, Vec<Vec<usize>>) = blocos.into_iter().unzip();
    export::conferencia(&l, pal, 1560, false, &|i, j| nums[i][j].to_string())
}

fn descrever(v: &mut Value, cena: &Anim, elemento: &str, alvo: bool) {
    v["elemento"] = json!(elemento);
    v["quadros"] = json!(cena.frames.len());
    v["ms_por_quadro"] = json!(PASSO);
    v["eventos"] = cena.events.iter().map(|e| json!({"nome": e.name, "quadro": e.frame, "x": e.x, "y": e.y})).collect();
    v["alvo"] = json!(alvo);
}

/// Lado do quadro do efeito para um corpo de `h` px.
fn lado(h: i32, f: f32) -> usize {
    ((h as f32 * f / 8.0).round() as usize * 8).clamp(24, 512)
}

/// Tamanho do impacto. O que toca o topo do quadro cai do céu (raio): precisa começar acima do alvo.
fn lado_do_impacto(familia: &str, cor: &str, pal: &Palette, h: i32) -> Res<usize> {
    let (a, _) = cmd::efeito(&format!("{familia}_impacto"), cor, pal, &FxOpt { size: lado(h, 0.85), ..Default::default() })?;
    Ok(lado(h, if a.frames.iter().any(|f| f.sprite.bbox().is_some_and(|b| b.y0 <= 0)) { 1.5 } else { 0.85 }))
}

/// Monta a cena. `giro`: para onde a magia voa na tela (0 = direita, 90 = baixo).
#[allow(clippy::too_many_arguments)]
fn encenar(quem: Papel, alvo: Option<&Papel>, base: &Palette, familia: &str, cor: &str, giro: f32, nome: &str, conjura: bool) -> Res<(Anim, Palette)> {
    let alto = |x: &Papel| x.parado.0.frames[0].sprite.bbox().map_or(64, |b| b.h());
    let h = alvo.map_or(alto(&quem), |b| alto(&quem).max(alto(b)));
    let fx = |sufixo: &str, size: usize| cmd::efeito(&format!("{familia}_{sufixo}"), cor, base, &FxOpt { size, giro, ..Default::default() });
    let vira = quem.vira;
    let mut partes = vec![quem.parado, quem.age, fx("projetil", lado(h, 0.45))?, fx("impacto", lado_do_impacto(familia, cor, base, h)?)?];
    let conjura = conjura.then(|| fx("conjurar", lado(h, 0.5)).ok()).flatten();
    let tem_conj = conjura.is_some();
    partes.extend(conjura);
    if let Some(b) = alvo {
        partes.extend([b.parado.clone(), b.age.clone()]);
    }
    let (mut an, pal) = export::unificar(base, partes)?;
    let reacao = alvo.is_some().then(|| an.split_off(an.len() - 2));
    let mut conj = if tem_conj { an.pop() } else { None };
    let [idle, cast, proj, imp] = &an[..] else { return Err("cena incompleta".into()) };

    // Tempo: respira, conjura, o projétil viaja, estoura e todos voltam à guarda.
    let ev = cast.events.iter().find(|e| e.name == "projetil").or(cast.events.iter().find(|e| e.name == "golpe")).ok_or("a ação de quem lança não marcou o quadro em que a magia sai (evento 'projetil')")?;
    let no_passo = |ms: u32| ms.div_ceil(PASSO) * PASSO;
    let t_cast = 5 * PASSO;
    let t_tiro = no_passo(t_cast + dura(cast, ev.frame));
    let (uy, ux) = giro.to_radians().sin_cos();
    let (ux, uy) = (if ux.abs() < 1e-3 { 0.0 } else { ux }, if uy.abs() < 1e-3 { 0.0 } else { uy });
    // Palco folgado; no fim é cortado pelo conteúdo, então nada sai da tela.
    let folga = 3 * h.max(64);
    let chao = 2 * folga;
    let quem = (folga * 2, chao);
    let (esq_a, topo_a, dir_a) = corpo(idle, vira);
    let mao = no_palco(cast, quem, vira, ev.x, ev.y);
    let r_proj = proj.frames.iter().filter_map(|f| f.sprite.bbox()).map(|b| b.w().max(b.h())).max().unwrap_or(16) as f32 * 0.5;
    let vira_alvo = alvo.is_some_and(|b| b.vira);
    let (esq_b, topo_b, dir_b) = reacao.as_ref().map_or((0, topo_a, 0), |r| corpo(&r[0], vira_alvo));
    // Distância entre os corpos: o bastante para ver o projétil voar, sem um cobrir a cabeça do outro.
    let de_lado = (if ux >= 0.0 { dir_a - esq_b } else { dir_b - esq_a }) as f32 + h as f32 * 0.75;
    let em_pe = h as f32 * 1.85;
    let longe = if uy == 0.0 { [ux.signum() * de_lado, 0.0] } else if ux == 0.0 { [0.0, uy.signum() * em_pe] } else { [ux * de_lado.max(h as f32 * 1.5), uy * de_lado.max(h as f32 * 1.5)] };
    let la = (quem.0 + longe[0] as i32, quem.1 + longe[1] as i32);
    let y_alvo = if uy == 0.0 { mao.1.clamp(la.1 as f32 + topo_b as f32 * 0.8, la.1 as f32 + topo_b as f32 * 0.45) } else { la.1 as f32 + topo_b as f32 * 0.55 };
    let (px, py) = (la.0 as f32 - mao.0, y_alvo - mao.1);
    let voo = px.hypot(py).max(1.0);
    let (dx, dy) = if uy == 0.0 { (ux, 0.0) } else { (px / voo, py / voo) };
    let de = (mao.0 + dx * r_proj * 0.5, mao.1 + dy * r_proj * 0.5);
    let ate = (la.0 as f32 - dx * r_proj * 0.7, y_alvo - dy * r_proj * 0.7);
    let viagem = no_passo(((ate.0 - de.0).hypot(ate.1 - de.1).max(8.0) / 0.32) as u32).max(3 * PASSO);
    let t_hit = t_tiro + viagem;
    let fim_reacao = reacao.as_ref().map_or(0, |r| dura(&r[1], r[1].frames.len()));
    let total = t_hit + dura(imp, imp.frames.len()).max(fim_reacao) + 6 * PASSO;

    // Efeito de chão nasce nos pés do alvo; os outros, no ponto atingido.
    let f = &imp.frames[0].sprite;
    let no_chao = imp.pivot.1 > f.h as i32 * 3 / 4;
    let base = if no_chao { (la.0 as f32, la.1 as f32) } else { (la.0 as f32, y_alvo) };
    let centro = (base.0 + f.w as f32 * 0.5 - imp.pivot.0 as f32, base.1 + f.h as f32 * 0.5 - imp.pivot.1 as f32);
    // De costas, a mão e o projétil estão do outro lado do corpo de quem lança.
    let sobe = uy < 0.0;
    let (atras, frente) = (usize::from(reacao.is_some()), 1 + usize::from(reacao.is_some()));
    let mut cues = vec![
        Cue { fx: proj, start_ms: t_tiro, end_ms: t_hit, from: de, to: ate, depois: if uy == 0.0 { frente } else if sobe { atras } else { 1 } },
        Cue { fx: imp, start_ms: t_hit, end_ms: t_hit + dura(imp, imp.frames.len()), from: centro, to: centro, depois: if sobe { atras } else { frente } },
    ];
    if let Some(c) = &mut conj {
        // Ajusta a conjuração ao tempo de preparo do gesto.
        let (tem, n) = (t_tiro - t_cast, c.frames.len() as u32);
        c.frames.iter_mut().for_each(|f| f.ms = (tem / n).max(1));
        cues.push(Cue { fx: c, start_ms: t_cast, end_ms: t_tiro, from: mao, to: mao, depois: if sobe { atras } else { 1 } });
    }
    let mut atores = vec![Actor { at: quem, plays: vec![(idle, 0), (cast, t_cast), (idle, t_cast + dura(cast, cast.frames.len()))], flip: vira }];
    if let Some(r) = &reacao {
        atores.insert(if sobe { 0 } else { 1 }, Actor { at: la, plays: vec![(&r[0], 0), (&r[1], t_hit), (&r[0], t_hit + fim_reacao)], flip: vira_alvo });
    }
    let palco = ((folga * 4) as usize + 2 * de_lado.max(0.0) as usize, (chao + folga * 2) as usize);
    let mut cena = compose(nome, palco, &atores, &cues, total, PASSO);
    cena.looped = false;
    cena.pivot = quem;
    cena.source = format!("cena: {} + {familia}_projetil + {familia}_impacto{}", cast.name, if reacao.is_some() { " + hurt do alvo" } else { "" });
    let marca = |nome: &str, t: u32, p: (f32, f32)| AnimEvent { frame: (t / PASSO) as usize, name: nome.into(), x: p.0.round() as i32, y: p.1.round() as i32 };
    cena.events = vec![marca("projetil", t_tiro, de), marca("impacto", t_hit, (la.0 as f32, y_alvo))];
    Ok((cena, pal))
}

/// Um personagem que já tem sheets de várias direções (criar, bicho, volume, modelo3d): a pasta dele ou um dos `.json`.
/// `acoes`: as que servem, da preferida para a última.
fn papel(quem: &Path, acoes: &[&str], dir: &str) -> Res<Papel> {
    if !quem.exists() {
        return Err(format!("{} não existe", quem.display()));
    }
    let mut l: Vec<(PathBuf, Value)> = vec![];
    let pasta = if quem.is_dir() { quem } else { quem.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")) };
    let mut arqs: Vec<PathBuf> = std::fs::read_dir(pasta).map_err(|e| format!("{}: {e}", pasta.display()))?.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    arqs.sort();
    for f in arqs {
        if let Ok(v) = pf_core::io::read_json(&f) {
            if export::e_sheet(&v) && v["pixelforce"]["direcoes"].as_array().is_some_and(|d| !d.is_empty()) && v["pixelforce"]["acao"].is_string() {
                l.push((f, v));
            }
        }
    }
    // Na mesma pasta pode haver mais de um: vale o do arquivo dito, ou o primeiro.
    let dono = |f: &Path, v: &Value| radical(f).trim_end_matches(v["pixelforce"]["acao"].as_str().unwrap_or("")).trim_end_matches('_').to_string();
    let nome = l.iter().find(|x| x.0 == quem || !quem.is_file()).map(|x| dono(&x.0, &x.1)).ok_or_else(|| format!("{}: não achei sheet de personagem com direções. Dê a pasta que criar, bicho, volume ou modelo3d gravou", quem.display()))?;
    l.retain(|x| dono(&x.0, &x.1) == nome);
    let tem: Vec<&str> = l.iter().filter_map(|x| x.1["pixelforce"]["acao"].as_str()).collect();
    let abre = |acao: &str| -> Option<Res<(Anim, Palette)>> {
        let f = l.iter().find(|x| x.1["pixelforce"]["acao"] == *acao)?;
        Some(export::ler_sheet(&f.0).and_then(|s| {
            let lados: Vec<String> = s.anims.iter().filter_map(|a| a.name.strip_prefix(&format!("{acao}_")).map(String::from)).collect();
            let a = s.anims.into_iter().find(|a| a.name == format!("{acao}_{dir}")).ok_or_else(|| format!("{}: não tem a direção {dir}; tem {}", f.0.display(), lados.join(", ")))?;
            Ok((a, s.pal))
        }))
    };
    let age = acoes.iter().find_map(|a| abre(a)).ok_or_else(|| {
        // Bicho não conjura: solta a magia no próprio ataque.
        let falta = if acoes[0] == "cast" && l[0].1["pixelforce"]["tipo"] == "bicho" { "attack" } else { acoes[0] };
        format!("{nome}: falta a ação {falta}; tem {}. Gere de novo com --acoes {},{falta}", tem.join(", "), tem.join(","))
    })??;
    let parado = abre("idle").unwrap_or_else(|| Ok(age.clone()))?;
    Ok(Papel { parado, age, vira: false })
}

/// A magia de quem já está desenhado em várias direções: grava os sheets dela no tamanho dele e um GIF da cena.
fn skill_de_sheets(quem: &Path, elemento: &str, pasta: &Path, p: &Value) -> Saida {
    let dirs = crate::geradores::direcoes(Some(&json!(texto(p, "direcao").unwrap_or("e"))))?;
    let [(dir, yaw)] = &dirs[..] else { return Err("direcao: uma só, para a cena (s, se, e, ne, n, no, o, so). Os sheets da magia saem nas 8".into()) };
    let oposta = pf_volume::DIRECOES.iter().find(|d| ((d.1 - yaw).rem_euclid(360.0) - 180.0).abs() < 1.0).map(|d| d.0).ok_or("direcao: use s, se, e, ne, n, no, o ou so")?;
    let (familia, cor) = magia(elemento)?;
    let quem = papel(quem, &["cast", "cast_raise", "attack", "attack_2"], dir)?;
    let alvo = texto(p, "alvo").map(|s| papel(Path::new(s), &["hurt", "idle"], oposta).map_err(|e| format!("alvo: {e}"))).transpose()?;
    let base = quem.parado.1.clone();
    let h = quem.parado.0.frames[0].sprite.bbox().map_or(64, |b| b.h());
    let nome = texto(p, "nome").map(String::from).unwrap_or_else(|| format!("skill_{}", elemento.replace([':', '#', ' '], "_").replace("__", "_")));
    // Os sheets do jogo, no tamanho deste personagem.
    let cada = |sufixo: &str, size: usize| cmd::gravar_efeito(pasta, &format!("{familia}_{sufixo}"), &cor, &base, &FxOpt { size, ..Default::default() }, &crate::geradores::direcoes(None)?);
    let mut feitos = vec![cada("projetil", lado(h, 0.45))?, cada("impacto", lado_do_impacto(&familia, &cor, &base, h)?)?];
    feitos.extend(cada("conjurar", lado(h, 0.5)).ok());
    let mut medidas: Vec<(String, Vec<crate::lint::Regra>)> = feitos.iter().flat_map(|(_, l, q)| l.iter().map(|a| (a.name.clone(), crate::lint::do_tipo(crate::lint::animacao(a, q), "efeito")))).collect();
    medidas.dedup_by(|a, b| a.0 == b.0);
    let (cena, pal) = encenar(quem, alvo.as_ref(), &base, &familia, &cor, 90.0 - yaw, &nome, true)?;
    let mut um = [cena];
    export::uniformizar(&mut um);
    let gif = pasta.join("previas").join(format!("{nome}_{dir}.gif"));
    export::gravar_gif(&gif, &um[0], &pal)?;
    let png = em_tres_tempos(&um[0], &pal);
    let ver = gif.with_extension("png");
    if let Some(b) = &png {
        std::fs::write(&ver, b).map_err(|e| format!("{}: {e}", ver.display()))?;
    }
    let mut v = json!({"ok": true, "cena": export::caminho(&gif), "previas": [export::caminho(&ver)], "direcao": dir, "para_o_jogo": feitos.iter().map(|f| f.0["json"].clone()).collect::<Vec<_>>()});
    descrever(&mut v, &um[0], elemento, alvo.is_some());
    v["como_usar"] = json!("no jogo: toque a ação de quem lança; no quadro do evento 'projetil' dela, solte <elemento>_projetil_<direção> no ponto do evento; quando ele encostar no alvo, troque-o pelo impacto e toque hurt no alvo");
    crate::lint::veredito(&mut v, &medidas);
    Ok((v, png))
}

/// O mesmo quadro com a luz dando a volta: só os índices da rampa mudam.
pub fn girar_luz(lib: &Library, a: &Ator, pasta: &Path, nome: &str, p: &Value) -> Saida {
    let passos = inteiro(p, "passos", 2, 64)?.unwrap_or(16);
    let opt = RenderOpt { light_strength: numero(p, "forca", 0.0, 1.0)?.unwrap_or(1.0), ..opcoes_render(p)? };
    let clipe = lib.get("idle", &ClipOpt::default())?;
    let az: Vec<f32> = (0..passos).map(|k| -120.0 + 240.0 * k as f32 / (passos - 1) as f32).collect();
    let partes = az.par_iter().map(|&az| renderizar(&a.s, &a.pal, &a.rig, "idle", &clipe, &RenderOpt { light_az: az, ..opt.clone() })).collect::<Res<Vec<_>>>()?;
    let (mut anims, pal) = export::unificar(&a.pal, partes)?;
    export::uniformizar(&mut anims);
    let frames = anims.iter().map(|x| Frame { sprite: x.frames[0].sprite.clone(), ms: 110 }).collect();
    let um = [Anim { name: nome.into(), frames, looped: false, events: vec![], pivot: anims[0].pivot, speed_px_s: 0.0, source: "quadro 1 do idle com a luz de -120 a 120 graus".into() }];
    let mut ex = extra("luz", &opt);
    let az: Vec<f64> = az.into_iter().map(n2).collect();
    ex.insert("azimutes".into(), json!(az));
    let mut v = export::gravar_sheet(pasta, nome, &um, &pal, ex)?;
    v["ok"] = json!(true);
    v["azimutes"] = json!(az);
    Ok((v, export::contato(&um, 1500).and_then(|c| export::previa(&c, &pal, 1500))))
}

/// A mesma ação vista de vários giros de câmera, em linhas de um sheet e lado a lado num GIF.
pub fn girar_camera(lib: &Library, a: &Ator, pasta: &Path, nome: &str, p: &Value) -> Saida {
    let acao = texto(p, "acao").unwrap_or("walk");
    let opt = opcoes_render(p)?;
    let giros: Vec<f32> = match p.get("giros").filter(|v| !v.is_null()) {
        None => vec![-45.0, 0.0, 45.0],
        Some(v) => numeros(v, &["g1", "g2", "g3", "g4", "g5", "g6", "g7", "g8"]).map_err(|e| format!("giros: {e}"))?.into_iter().flatten().collect(),
    };
    if giros.is_empty() || giros.iter().any(|g| g.abs() > 180.0) {
        return Err("giros: informe de 1 a 8 ângulos entre -180 e 180".into());
    }
    let r = pf_rig::resolve_action(&a.rig, lib, acao);
    let clipe = lib.get(&r, &ClipOpt::default())?;
    let partes = giros.par_iter().map(|&g| renderizar(&a.s, &a.pal, &a.rig, &format!("{r}_giro_{g}"), &clipe, &RenderOpt { cam_yaw: g, ..opt.clone() })).collect::<Res<Vec<_>>>()?;
    let (mut anims, pal) = export::unificar(&a.pal, partes)?;
    export::uniformizar(&mut anims);
    let mut v = export::gravar_sheet(pasta, nome, &anims, &pal, extra("camera", &opt))?;
    let (w, h, n) = (anims[0].frames[0].sprite.w, anims[0].frames[0].sprite.h, anims[0].frames.len());
    let frames = (0..n)
        .map(|k| {
            let mut s = Sprite::new(w * anims.len(), h);
            anims.iter().enumerate().for_each(|(i, x)| s.blit(&x.frames[k.min(x.frames.len() - 1)].sprite, (i * w) as i32, 0));
            Frame { sprite: s, ms: anims[0].frames[k].ms }
        })
        .collect();
    let junto = Anim { name: nome.into(), frames, looped: anims[0].looped, events: vec![], pivot: anims[0].pivot, speed_px_s: 0.0, source: String::new() };
    let gif = pasta.join("gifs").join(format!("{nome}.gif"));
    export::gravar_gif(&gif, &junto, &pal)?;
    v["ok"] = json!(true);
    v["giros"] = json!(giros.iter().map(|&g| n2(g)).collect::<Vec<_>>());
    v["lado_a_lado"] = json!(export::caminho(&gif));
    Ok((v, export::contato(&anims, 1500).and_then(|c| export::previa(&c, &pal, 1500))))
}

fn entrada(p: &Value) -> Res<(Library, Ator, PathBuf, String)> {
    let sp = PathBuf::from(exige(p, "sprite")?);
    let a = Ator::abrir(&sp, Path::new(exige(p, "rig")?))?;
    Ok((cmd::biblioteca(p)?, a, PathBuf::from(exige(p, "saida")?), radical(&sp)))
}

pub fn skill(p: &Value) -> Saida {
    let el = exige(p, "elemento")?;
    let quem = PathBuf::from(exige(p, "sprite")?);
    // Sem rig, é um personagem que já tem sheets em várias direções.
    if texto(p, "rig").is_none() && (quem.is_dir() || !quem.exists() || quem.extension().is_some_and(|e| e == "json")) {
        return skill_de_sheets(&quem, el, &PathBuf::from(exige(p, "saida")?), p);
    }
    if texto(p, "rig").is_none() {
        return Err("diga quem lança: a pasta de um personagem feito por criar, bicho, volume ou modelo3d; ou um sprite .png com --rig".into());
    }
    let (lib, a, pasta, _) = entrada(p)?;
    let alvo = texto(p, "alvo")
        .map(|s| {
            // Sem rig informado, procura o rig.json ao lado do sprite do alvo.
            let r = texto(p, "rig_alvo").map(PathBuf::from).unwrap_or_else(|| Path::new(s).with_file_name("rig.json"));
            Ator::abrir(Path::new(s), &r).map_err(|e| format!("alvo: {e}"))
        })
        .transpose()?;
    let nome = texto(p, "nome").map(String::from).unwrap_or_else(|| format!("skill_{}", el.replace([':', '#', ' '], "_").replace("__", "_")));
    compor_skill(&lib, &a, alvo.as_ref(), el, &pasta, &nome, p)
}

pub fn luz(p: &Value) -> Saida {
    let (lib, a, pasta, base) = entrada(p)?;
    girar_luz(&lib, &a, &pasta, texto(p, "nome").unwrap_or(&format!("{base}_luz")), p)
}

pub fn camera(p: &Value) -> Saida {
    let (lib, a, pasta, base) = entrada(p)?;
    girar_camera(&lib, &a, &pasta, texto(p, "nome").unwrap_or(&format!("{base}_camera")), p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::ler_sheet;
    use crate::export::tests::pasta;

    /// Boneco de 40x64: cabeça, tronco, braços e pernas em blocos com quatro tons.
    fn ator() -> Ator {
        let pal = Palette::from_colors(&[[20, 18, 30], [70, 50, 80], [130, 90, 110], [190, 140, 130], [240, 210, 170]]);
        let mut s = Sprite::new(40, 64);
        for (x0, y0, x1, y1) in [(15, 2, 25, 15), (12, 14, 28, 37), (6, 15, 12, 38), (28, 15, 34, 38), (13, 36, 19, 62), (21, 36, 27, 62)] {
            for (x, y) in (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))) {
                let borda = x == x0 || x == x1 - 1 || y == y0 || y == y1 - 1;
                s.set(x, y, if borda { 1 } else { 2 + ((x - x0) * 4 / (x1 - x0)) as u8 });
            }
        }
        let rig = pf_rig::auto_rig(&s, &pal);
        Ator { s, pal, rig }
    }

    fn lib() -> Library {
        cmd::biblioteca(&json!({})).unwrap()
    }

    #[test]
    fn skill_sai_da_mao_e_acerta_o_alvo() {
        let (d, a, b) = (pasta("skill"), ator(), ator());
        let com = compor_skill(&lib(), &a, Some(&b), "gelo", &d, "com", &json!({})).unwrap().0;
        let sem = compor_skill(&lib(), &a, None, "gelo", &d, "sem", &json!({})).unwrap().0;
        let (fc, fs) = (ler_sheet(&d.join("com.json")).unwrap(), ler_sheet(&d.join("sem.json")).unwrap());
        let cena = &fc.anims[0];
        assert!(cena.frames.iter().all(|f| f.ms == PASSO) && !cena.looped);
        assert_eq!((cena.events[0].name.as_str(), cena.events[1].name.as_str()), ("projetil", "impacto"));
        let (t, i) = (&cena.events[0], &cena.events[1]);
        assert!(t.frame < i.frame && t.x < i.x && i.frame < cena.frames.len(), "{:?}", cena.events);
        // Nada encosta na borda do palco: ninguém foi cortado.
        for f in &cena.frames {
            let (r, w, h) = (f.sprite.bbox().unwrap(), f.sprite.w as i32, f.sprite.h as i32);
            assert!(r.x0 > 0 && r.y0 > 0 && r.x1 < w && r.y1 < h, "{r:?} em {w}x{h}");
        }
        // O alvo só existe na versão com alvo, e muda de pose depois do impacto.
        assert!(cena.frames[0].sprite.count_opaque() > fs.anims[0].frames[0].sprite.count_opaque() * 3 / 2);
        assert_eq!((&com["alvo"], &sem["alvo"]), (&json!(true), &json!(false)));
        assert!(d.join("gifs/com.gif").is_file());
        // O raio cai de cima: no impacto a cena é mais alta que os dois bonecos parados.
        compor_skill(&lib(), &a, Some(&b), "raio", &d, "raio", &json!({})).unwrap();
        let r = &ler_sheet(&d.join("raio.json")).unwrap().anims[0];
        let topo = |k: usize| r.frames[k].sprite.bbox().unwrap().y0;
        assert!((r.events[1].frame..r.frames.len()).map(topo).min().unwrap() < topo(0) - 5);
        // Elemento com outra cor também serve; o que não existe é dito.
        compor_skill(&lib(), &a, None, "fogo:azul", &d, "azul", &json!({})).unwrap();
        let e = compor_skill(&lib(), &a, None, "queijo", &d, "x", &json!({})).unwrap_err();
        assert!(e.contains("fogo") && e.contains("gelo"), "{e}");
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn skill_de_quem_tem_oito_direcoes() {
        let d = pasta("skill8");
        let (m, l) = (d.join("m"), d.join("l"));
        cmd::executar("criar", &json!({"pedido": "mago de cajado", "saida": m, "altura": 48, "acoes": "idle,cast"})).unwrap();
        cmd::executar("bicho", &json!({"pedido": "lobo", "saida": l, "acoes": "idle"})).unwrap();
        let pede = |quem: &Path, el: &str, dir: &str| cmd::executar("skill", &json!({"sprite": quem, "elemento": el, "alvo": l, "direcao": dir, "saida": d.join("s")}));
        let v = pede(&m, "veneno", "no").unwrap().0;
        assert_eq!((v["aprovado"].clone(), v["alvo"].clone()), (json!(true), json!(true)), "{v}");
        assert!(Path::new(v["cena"].as_str().unwrap()).is_file());
        // Voa para noroeste: o impacto fica acima e à esquerda de onde a magia saiu.
        let (t, i) = (&v["eventos"][0], &v["eventos"][1]);
        assert!(i["x"].as_f64() < t["x"].as_f64() && i["y"].as_f64() < t["y"].as_f64(), "{t} {i}");
        let f = ler_sheet(&d.join("s/veneno_projetil.json")).unwrap();
        assert_eq!(f.anims.len(), 8);
        assert!(d.join("s/veneno_impacto.json").is_file() && d.join("s/veneno_conjurar.json").is_file());
        // O lobo só tem a espera: a resposta diz qual ação falta e como fazer.
        let e = pede(&l, "fogo", "e").unwrap_err();
        assert!(e.contains("--acoes idle,attack"), "{e}");
        assert!(pede(&d.join("nada"), "fogo", "e").unwrap_err().contains("não existe"));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn luz_muda_a_cor_e_nao_a_silhueta() {
        let (d, a) = (pasta("luz"), ator());
        let v = girar_luz(&lib(), &a, &d, "volta", &json!({"passos": 5})).unwrap().0;
        assert_eq!(v["azimutes"], json!([-120.0, -60.0, 0.0, 60.0, 120.0]));
        let f = ler_sheet(&d.join("volta.json")).unwrap();
        let q: Vec<&Sprite> = f.anims[0].frames.iter().map(|f| &f.sprite).collect();
        assert_eq!(q.len(), 5);
        assert!(q.iter().all(|s| s.px.iter().zip(&q[0].px).all(|(a, b)| (*a == 0) == (*b == 0))), "a silhueta mudou com a luz");
        assert_ne!(q[0].px, q[4].px);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn camera_gera_uma_linha_por_giro_e_o_gif_conjunto() {
        let (d, a) = (pasta("camera"), ator());
        let v = girar_camera(&lib(), &a, &d, "giros", &json!({"giros": "-45,0,45"})).unwrap().0;
        let f = ler_sheet(&d.join("giros.json")).unwrap();
        assert_eq!(f.anims.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["walk_giro_-45", "walk_giro_0", "walk_giro_45"]);
        assert_ne!(f.anims[0].frames[0].sprite.px, f.anims[2].frames[0].sprite.px);
        assert!(Path::new(v["lado_a_lado"].as_str().unwrap()).is_file());
        assert!(girar_camera(&lib(), &a, &d, "x", &json!({"giros": "10,400"})).is_err());
        std::fs::remove_dir_all(d).unwrap();
    }
}
