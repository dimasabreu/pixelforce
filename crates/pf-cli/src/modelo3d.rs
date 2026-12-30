//! Modelos 3D prontos e armaduras modulares: do arquivo .glb/.gltf/.obj às camadas de sprite.

use crate::args::{lista, numeros};
use crate::cmd::{biblioteca, clipes_pedidos, exige, flag, inteiro, numero, protegido, radical, texto, Saida};
use crate::export::{self, caminho, gravar_json, n2};
use crate::geradores::{direcoes, mosaico, objeto};
use crate::lint;
use pf_core::{color::hex, io, Anim, Frame, Palette, Res, Sprite};
use pf_volume::{Conjunto, Direcao, Empunhado, Ficha, Mov, VolOpt};
use rayon::prelude::*;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

fn ficha(p: &Value, arq: &Path) -> Res<(Ficha, PathBuf)> {
    let e_ficha = arq.extension().is_some_and(|e| e.eq_ignore_ascii_case("json"));
    let mao = p.get("mao").filter(|v| !v.is_null()).map(lista).transpose().map_err(|e| format!("mao: {e}"))?.unwrap_or_default();
    let mut f = if e_ficha {
        if !mao.is_empty() || flag(p, "separar") {
            return Err("com ficha .json, as peças e as armas são as da ficha; tire --separar e --mao".into());
        }
        Ficha::load(arq)?
    } else {
        Ficha::do_arquivo(arq, flag(p, "separar"), &mao)?
    };
    let mao = |k: &str| -> Res<(Empunhado, Vec<(&'static str, String)>)> {
        let Some(v) = p.get(k).filter(|v| !v.is_null() && *v != "do_modelo") else { return Ok(Default::default()) };
        let (v, cores, _) = crate::criar::mao_dita(v, k)?;
        Ok((serde_json::from_value(v).map_err(|e| format!("{k}: {e}"))?, cores))
    };
    let ((arma, da_arma), (escudo, do_escudo)) = (mao("arma")?, mao("escudo")?);
    f.empunhar(arma, escudo)?;
    for (encaixe, cores) in [("arma", da_arma), ("escudo", do_escudo)] {
        if let Some(q) = f.pecas.iter_mut().rev().find(|q| q.encaixe == encaixe && !q.catalogo.is_empty()) {
            cores.into_iter().for_each(|(papel, cor)| q.cores.entry(papel.into()).or_default().cor = cor);
        }
    }
    if let Some(a) = numero(p, "altura", 12.0, 600.0)? {
        (f.altura, f.perna) = (a, 0.0);
    }
    if let Some(k) = numero(p, "cabeca", 0.5, 3.0)? {
        f.cabeca = k;
    }
    if let Some(r) = texto(p, "rosto") {
        f.rosto = r.into();
    }
    if let Some(n) = inteiro(p, "materiais", 2, 24)? {
        f.materiais = n;
    }
    if let Some(n) = inteiro(p, "tons", 3, 9)? {
        f.tons = n;
    }
    if let Some(v) = p.get("gira").filter(|v| !v.is_null()) {
        let n = numeros(v, &["x", "y", "z"]).map_err(|e| format!("gira: {e}"))?;
        (0..3).for_each(|i| f.corpo.gira[i] = n[i].unwrap_or(0.0));
    }
    if let Some(e) = texto(p, "esqueleto") {
        f.corpo.esqueleto = e.into();
    }
    if let Some(n) = texto(p, "nome") {
        f.nome = n.into();
    } else if f.nome.is_empty() {
        f.nome = pf_volume::limpo(&radical(arq));
    }
    let dir = if e_ficha { arq.parent().unwrap_or(Path::new("")).to_path_buf() } else { PathBuf::new() };
    Ok((f, dir))
}

fn descricao(c: &Conjunto, o: &VolOpt) -> Map<String, Value> {
    let defeitos = c.conferir_rosto(o);
    objeto(json!({
        "humanoide": c.humanoide(),
        "camadas": c.camadas.iter().map(|k| json!({"nome": k.nome, "encaixe": k.encaixe, "conjunto": k.conjunto, "usada": k.usada, "triangulos": k.triangulos})).collect::<Vec<_>>(),
        "objetos": c.objetos(),
        "objetos_de_mao": c.de_mao,
        "movimentos_do_arquivo": c.proprios().iter().map(|m| m.0.clone()).collect::<Vec<_>>(),
        "materiais": c.tintas.iter().map(|t| json!({"nome": t.nome, "cor": hex(t.base), "parte": n2(t.parte), "metal": n2(t.metal)})).collect::<Vec<_>>(),
        "rosto": match c.rosto() {
            Some((m, o)) => json!({"achado": true, "olho_px": o, "meia_largura_px": n2(m.meia), "cabeca": n2(c.cabeca), "cabeca_para_combinar_com_criar": c.cabeca_do_elenco().map(n2), "aprovado": defeitos.is_empty(), "defeitos": defeitos, "medidas": m}),
            None => json!({"achado": false, "motivo": c.sem_rosto}),
        },
        "avisos": c.avisos,
    }))
}

/// Converte o modelo e, se pedido, uma camada por peça.
pub fn modelo3d(p: &Value) -> Saida {
    let arq = PathBuf::from(exige(p, "arquivo")?);
    let (f, dir) = ficha(p, &arq)?;
    let c = Conjunto::novo(&f, &dir)?;
    // Sombra mais leve que a do personagem descrito: chapéu e escudo grandes não apagam o rosto.
    let mut o = VolOpt { sombra: 0.5, preenche: 0.28, ..Default::default() };
    if let Some(v) = numero(p, "preenche", 0.0, 0.6)? {
        o.preenche = v;
    }
    if let Some(i) = numero(p, "inclinacao", 0.0, 80.0)? {
        o.pitch = i;
    }
    if let Some(v) = p.get("luz").filter(|v| !v.is_null()) {
        let n = numeros(v, &["az", "el", "forca"]).map_err(|e| format!("luz: {e}"))?;
        o.luz.az = n[0].unwrap_or(o.luz.az);
        o.luz.el = n[1].unwrap_or(o.luz.el);
    }
    let Some(pasta) = texto(p, "saida").map(PathBuf::from) else {
        // Só inspeção: o modelo de frente, de lado e de costas.
        let r = c.animar("parado", &Mov::Parado, &[0.0, 45.0, 90.0, 180.0], &o, false)?;
        let png = lado_a_lado(r.iter().map(|d| &d.completo.frames[0].sprite)).and_then(|s| export::previa(&s, &c.pal, 1200));
        let mut v = json!({"ok": true, "nome": f.nome});
        v.as_object_mut().ok_or("json")?.extend(descricao(&c, &o));
        if !c.humanoide() {
            v["juntas"] = json!(c.juntas());
        }
        return Ok((v, png));
    };
    let nome = f.nome.clone();
    let dirs = direcoes(p.get("direcoes"))?;
    let giros: Vec<f32> = dirs.iter().map(|d| d.1).collect();
    // Só a arma na mão não faz um conjunto: sairia o mesmo personagem duas vezes na exportação.
    let separar = flag(p, "separar") || c.camadas.iter().any(|k| k.nome != "corpo" && (!k.usada || !["arma", "escudo"].contains(&k.encaixe.as_str())));

    // Com arma do catálogo sabemos qual golpe combina; com a do arquivo, só que há uma.
    let do_catalogo = f.pecas.iter().find(|q| q.encaixe == "arma" && !q.catalogo.is_empty()).map(|q| q.catalogo.como());
    let armado = |a: &str| match do_catalogo { Some(n) => pf_volume::arma_serve(a, n), None => c.armado || texto(p, "arma") == Some("do_modelo") };

    // Ações: da biblioteca, do próprio arquivo ou a pose parada.
    let proprios: Vec<String> = c.proprios().into_iter().map(|m| m.0).collect();
    let pedidas = p.get("acoes").filter(|v| !v.is_null() && **v != "todas").map(lista).transpose().map_err(|e| format!("acoes: {e}"))?;
    let quadros = inteiro(p, "quadros", 1, 64)?;
    let (mut movs, mut falhas): (Vec<(String, Mov)>, Vec<Value>) = (vec![], vec![]);
    let mut da_lib = vec![];
    match &pedidas {
        None if !c.humanoide() => {
            // Sem esqueleto conhecido, valem os movimentos do arquivo, ou a pose parada.
            let todas = p.get("acoes").is_some_and(|v| v == "todas");
            movs.extend(proprios.iter().take(if todas { usize::MAX } else { 2 }).map(|n| (pf_volume::limpo(n), Mov::Arquivo(n.clone(), quadros))));
            if movs.is_empty() {
                movs.push(("parado".into(), Mov::Parado));
            }
        }
        None => da_lib.push(None),
        Some(l) => {
            for a in l {
                if a == "parado" {
                    movs.push((a.clone(), Mov::Parado));
                } else if proprios.contains(a) {
                    movs.push((pf_volume::limpo(a), Mov::Arquivo(a.clone(), quadros)));
                } else {
                    da_lib.push(Some(a.clone()));
                }
            }
        }
    }
    if !da_lib.is_empty() {
        let mut q = p.clone();
        if let Some(l) = da_lib.into_iter().collect::<Option<Vec<String>>>() {
            q["acoes"] = json!(l);
        }
        let lib = biblioteca(p)?;
        let golpes = pf_volume::golpes_da_arma(do_catalogo.unwrap_or(if c.armado { "espada" } else { "nenhuma" }));
        let (mut l, e) = clipes_pedidos(&lib, &q, &golpes)?;
        if p.get("acoes").is_some_and(|v| v == "todas") {
            l.retain(|x| pf_volume::pede_arma(&x.1.name).is_none() || armado(&x.1.name));
        }
        movs.extend(l.into_iter().map(|(n, c)| (n, Mov::Clipe(c))));
        falhas.extend(e);
    }

    let feitas: Vec<(String, Res<Vec<Direcao>>)> = movs.par_iter().map(|(n, m)| (n.clone(), protegido(|| c.animar(n, m, &giros, &o, separar)))).collect();
    // Qual movimento cada ação usa, para quem abre o JSON e para saber se pede arma.
    let movimento = |n: &str| movs.iter().find(|m| m.0 == n).map_or(String::new(), |m| match &m.1 { Mov::Clipe(c) => c.name.clone(), Mov::Arquivo(a, _) => a.clone(), Mov::Parado => "parado".into() });
    let mut acoes: Vec<(String, Vec<Direcao>)> = vec![];
    for (n, r) in feitas {
        match r {
            Ok(l) => acoes.push((n, l)),
            Err(e) => falhas.push(json!({"acao": n, "erro": e})),
        }
    }
    if acoes.is_empty() {
        return Err(format!("nenhuma ação foi gerada ({})", falhas.iter().map(|f| format!("{}: {}", f["acao"], f["erro"])).collect::<Vec<_>>().join(" | ")));
    }

    // Quadro e pivô iguais em tudo: ações, direções e peças.
    let (nd, nc) = (dirs.len(), if separar { c.camadas.len() } else { 0 });
    let mut plano: Vec<Anim> = vec![];
    let mut corpo: Vec<pf_volume::Defeito> = vec![];
    for (n, l) in &mut acoes {
        for (d, x) in l.iter_mut().zip(&dirs) {
            corpo.extend(std::mem::take(&mut d.defeitos).into_iter().map(|q| pf_volume::Defeito { direcao: format!("{n}_{}", x.0), ..q }));
            for a in std::iter::once(&mut d.completo).chain(&mut d.camadas) {
                a.name = format!("{n}_{}", x.0);
                plano.push(a.clone());
            }
        }
    }
    export::uniformizar(&mut plano);
    // plano[ação][direção][0 = completo, 1.. = camadas]
    let pega = |a: usize, d: usize, k: usize| &plano[(a * nd + d) * (nc + 1) + k];
    let linha = |a: usize, k: usize| -> Vec<Anim> { (0..nd).map(|d| pega(a, d, k).clone()).collect() };
    let extra = |tipo: &str, acao: &str| {
        objeto(json!({"tipo": tipo, "acao": acao, "movimento": movimento(acao), "modelo": export::visto_de(&pasta, &arq), "direcoes": dirs.iter().map(|d| json!({"nome": d.0, "giro": n2(d.1)})).collect::<Vec<_>>(),
            "inclinacao": n2(o.pitch), "luz": {"az": n2(o.luz.az), "el": n2(o.luz.el), "forca": 1.0}, "camera": {"yaw": 0.0, "pitch": n2(o.pitch)}}))
    };
    let nomes_dirs: Vec<String> = dirs.iter().map(|d| d.0.clone()).collect();
    let mut saidas = (0..acoes.len())
        .into_par_iter()
        .map(|i| {
            let (n, l) = (&acoes[i].0, linha(i, 0));
            let base = format!("{nome}_{n}");
            let mut v = export::gravar_folha(&pasta, &base, &l, &c.pal, extra("modelo3d", n))?;
            let gif = pasta.join("gifs").join(format!("{base}.gif"));
            export::gravar_gif(&gif, &mosaico(&base, &l).ok_or("sem quadros")?, &c.pal)?;
            let medidas: Vec<(String, Vec<lint::Regra>)> = l.iter().map(|a| (a.name.clone(), lint::animacao(a, &c.pal))).collect();
            (0..nc).into_par_iter().try_for_each(|k| {
                let e = objeto(json!({"tipo": "peca", "acao": n, "peca": c.camadas[k].nome, "encaixe": c.camadas[k].encaixe}));
                export::gravar_folha(&pasta.join("pecas").join(&c.camadas[k].nome), n, &linha(i, k + 1), &c.pal, e).map(|_| ())
            })?;
            v["nome"] = json!(n);
            v["movimento"] = json!(movimento(n));
            v["gif"] = json!(caminho(&gif));
            v["previas"] = json!(export::gravar_previas(&pasta, &base, &l, &nomes_dirs, &c.pal)?);
            v["quadros"] = json!(l[0].frames.len());
            v["loop"] = json!(l[0].looped);
            v["origem"] = json!(l[0].source);
            v["lint_pior_direcao"] = json!(medidas.iter().map(|m| lint::nota(&m.1)).min());
            if separar {
                let f = [0, 1].map(|k| (acoes[i].1.iter().map(|d| d.fiel[k]).fold(1.0, f64::min) * 1000.0).floor() / 10.0);
                v["empilhado_pct"] = json!({"peca_certa": f[0], "tom_identico": f[1]});
            }
            Ok((v, medidas))
        })
        .collect::<Res<Vec<_>>>()?;
    let medidas: Vec<(String, Vec<lint::Regra>)> = saidas.iter_mut().flat_map(|a| std::mem::take(&mut a.1)).collect();
    let mut saidas: Vec<Value> = saidas.into_iter().map(|a| a.0).collect();

    let mut v = json!({"ok": true, "nome": nome});
    if separar {
        let q = &pega(0, 0, 0).frames[0].sprite;
        let piv = pega(0, 0, 0).pivot;
        let mut ordens: Vec<Vec<u8>> = vec![];
        let mut por_acao = Map::new();
        for (i, (n, l)) in acoes.iter().enumerate() {
            let a = pega(i, 0, 0);
            let mut od = Map::new();
            for (d, x) in l.iter().zip(&dirs) {
                let idx: Vec<usize> = d.ordem.iter().map(|o| ordens.iter().position(|k| k == o).unwrap_or_else(|| { ordens.push(o.clone()); ordens.len() - 1 })).collect();
                od.insert(x.0.clone(), json!(idx));
            }
            por_acao.insert(n.clone(), json!({"quadros": a.frames.len(), "ms": a.frames.iter().map(|f| f.ms).collect::<Vec<_>>(), "loop": a.looped, "speed_px_s": n2(a.speed_px_s), "ordem": od}));
        }
        let j = json!({
            "app": "pixelforce", "tipo": "conjunto", "nome": nome,
            "como_usar": "Cada peça tem um sheet por ação em pecas/<camada>/<acao>.png: linha = direção, coluna = quadro. Para vestir, desenhe no mesmo ponto as camadas escolhidas, na sequência de ordens[ acoes[acao].ordem[direcao][quadro] ], de trás para a frente. Camada não vestida é só pular.",
            "quadro": {"w": q.w, "h": q.h}, "pivot": {"x": piv.0, "y": piv.1},
            "direcoes": dirs.iter().map(|d| d.0.clone()).collect::<Vec<_>>(),
            "camadas": c.camadas.iter().map(|k| json!({"nome": k.nome, "encaixe": k.encaixe, "conjunto": k.conjunto, "lado": k.lado, "usada": k.usada, "pasta": format!("pecas/{}", k.nome)})).collect::<Vec<_>>(),
            "ordens": ordens.iter().map(|o| o.iter().map(|&k| c.camadas[k as usize].nome.clone()).collect::<Vec<_>>()).collect::<Vec<_>>(),
            "acoes": por_acao, "palette": c.pal.to_json(),
        });
        let f = pasta.join(format!("{nome}_conjunto.json"));
        gravar_json(&f, &j)?;
        v["conjunto"] = json!(caminho(&f));
    }
    if flag(p, "giratoria") {
        let mov = match &movs[0].1 {
            Mov::Clipe(k) => Mov::Clipe(pf_motion::Clip { frames: k.frames[..1].to_vec(), events: vec![], ..k.clone() }),
            _ => Mov::Parado,
        };
        let l = c.animar("giro", &mov, &(0..24).map(|k| k as f32 * 15.0).collect::<Vec<_>>(), &o, false)?;
        let mut l: Vec<Anim> = l.into_iter().map(|d| d.completo).collect();
        export::uniformizar(&mut l);
        let base = format!("{nome}_giratoria");
        let um = [Anim { name: base.clone(), frames: l.iter().map(|a| Frame { sprite: a.frames[0].sprite.clone(), ms: 90 }).collect(), looped: true, events: vec![], pivot: l[0].pivot, speed_px_s: 0.0, source: "câmera dando a volta no modelo".into() }];
        let g = export::gravar_sheet(&pasta, &base, &um, &c.pal, extra("giro", "giratoria"))?;
        saidas.push(json!({"nome": "giratoria", "sheet": g["sheet"], "json": g["json"], "gif": g["gifs"][0], "quadros": 24}));
    }
    let frente = pasta.join(format!("{nome}_frente.png"));
    io::save_png(&frente, &pega(0, 0, 0).frames[0].sprite, &c.pal)?;
    // A ficha usada: edite cores, cortes e peças e rode de novo a partir dela.
    let fi = pasta.join(format!("{nome}_ficha.json"));
    let mut g = f.clone();
    for a in [&mut g.corpo.arquivo, &mut g.corpo.modelo].into_iter().chain(g.pecas.iter_mut().flat_map(|q| [&mut q.arquivo, &mut q.modelo])).filter(|a| !a.is_empty()) {
        let ao_lado = dir.join(&*a);
        *a = export::visto_de(&pasta, if ao_lado.exists() { &ao_lado } else { Path::new(&*a) });
    }
    gravar_json(&fi, &serde_json::to_value(&g).map_err(|e| e.to_string())?)?;

    // Prévia: um quadro de cada ação em cada direção e, embaixo, as peças separadas.
    let mut l: Vec<Anim> = (0..acoes.len())
        .map(|i| { let q = linha(i, 0); let k = q[0].frames.len() / 3; Anim { name: acoes[i].0.clone(), frames: q.iter().map(|a| a.frames[k].clone()).collect(), ..q[0].clone() } })
        .collect();
    if separar {
        let q: Vec<Frame> = (0..nc).map(|k| pega(0, 0, k + 1).frames[0].clone()).collect();
        l.extend(q.chunks(8).map(|c| Anim { name: "pecas".into(), frames: c.to_vec(), ..pega(0, 0, 0).clone() }));
    }
    let png = export::conferencia(&l, &c.pal, 1560, true, &|i, q| if i < acoes.len() { dirs[q].0.clone() } else { c.camadas[(i - acoes.len()) * 8 + q].nome.clone() });
    v["acoes"] = json!(saidas);
    v["frente"] = json!(caminho(&frente));
    v["ficha"] = json!(caminho(&fi));
    v["direcoes"] = json!(dirs.iter().map(|d| d.0.clone()).collect::<Vec<_>>());
    v["cores"] = json!(c.pal.len());
    let mut d = descricao(&c, &o);
    d.retain(|k, x| !(x.as_array().is_some_and(|a| a.is_empty()) || k == "objetos" || k == "movimentos_do_arquivo"));
    v.as_object_mut().ok_or("json")?.extend(d);
    v["falhas"] = json!(falhas);
    if c.humanoide() {
        v["corpo"] = json!({"aprovado": corpo.is_empty(), "defeitos": corpo});
    }
    let quadros_medidos: Vec<(String, pf_volume::Fidelidade)> = acoes.iter().flat_map(|(n, l)| l.iter().zip(&dirs).flat_map(move |(d, x)| d.fidelidade.iter().enumerate().map(move |(q, m)| (format!("{n}_{}, quadro {q}", x.0), m.clone())))).collect();
    if let Some(r) = pf_volume::resumir_fidelidade(&quadros_medidos, &c.tintas) {
        let arq = pasta.join("previas").join(format!("{nome}_contra_modelo.png"));
        export::gravar(&arq, &io::encode_rgba(&contra_modelo(&acoes[0].1, &c.pal))?)?;
        v["contra_modelo"] = fidelidade(&r, &c, &f, &arq);
    }
    let feitos: Vec<String> = acoes.iter().map(|a| movimento(&a.0)).collect();
    lint::mao_vazia(&mut v, feitos.iter().map(String::as_str), &armado, if c.de_mao.is_empty() { String::new() } else { format!("mao com um objeto do arquivo ({}), ou ", c.de_mao.join(", ")) } + "arma com um nome do catálogo; se a arma já faz parte da malha, arma do_modelo");
    lint::veredito(&mut v, &medidas);
    Ok((v, png))
}

/// O relatório em JSON, com o que mudar em cada defeito.
fn fidelidade(r: &pf_volume::Relatorio, c: &Conjunto, f: &Ficha, comparar: &Path) -> Value {
    let mut defeitos: Vec<Value> = r.cores_trocadas.iter().map(|x| json!({
        "defeito": format!("{} {} do modelo, {}% do corpo, saiu como {}", x.nome, x.cor, (x.parte * 100.0).round(), x.saiu_como),
        "conserto": if f.materiais < 24 && c.tintas.len() >= f.materiais { format!("materiais {}", (f.materiais + 4).min(24)) } else { format!("a cor não coube na paleta: troque a de um material parecido em cores, na ficha {}_ficha.json, ou siga com ela e avise quem pediu", f.nome) },
    })).collect();
    if !r.aprovado && r.cores_trocadas.is_empty() {
        defeitos.push(json!({"defeito": format!("o contorno difere do modelo em {}: falta {}% e sobra {}%", r.pior_contorno, n2(r.falta_pct), n2(r.sobra_pct)), "conserto": "altura maior: há parte fina demais para este tamanho"}));
    }
    json!({"aprovado": r.aprovado, "cor_certa_pct": n2(r.cor_certa_pct), "contorno": {"falta_pct": n2(r.falta_pct), "sobra_pct": n2(r.sobra_pct), "pior": r.pior_contorno}, "sem_conferir": if c.rosto().is_some() { "a cabeça, que é redesenhada, e o que não veio do arquivo: olhe" } else { "o que não veio do arquivo: olhe" }, "defeitos": defeitos, "comparar": caminho(comparar)})
}

/// Uma coluna por direção: o modelo sem luz, o sprite e onde os dois discordam (laranja = outra cor,
/// vermelho = falta, azul = sobra).
fn contra_modelo(l: &[Direcao], pal: &Palette) -> pf_core::Rgba {
    let l: Vec<&pf_volume::Prova> = l.iter().filter_map(|d| d.prova.as_ref()).collect();
    let k = 2;
    let (larg, alt) = (l.iter().map(|p| p.sprite.w).sum::<usize>(), l.iter().map(|p| p.sprite.h).max().unwrap_or(1));
    let k = if larg * k > 1560 { 1 } else { k };
    let mut o = pf_core::Rgba::new((larg * k).max(1), alt * 3 * k);
    o.px.fill([70, 70, 82, 255]);
    let mut x0 = 0;
    for p in l {
        let (w, h) = (p.sprite.w, p.sprite.h);
        for y in 0..h * k {
            for x in 0..w * k {
                let i = y / k * w + x / k;
                let s = p.sprite.px[i];
                let c = pal.rgb(s);
                for (n, q) in [p.modelo.px[i], [c[0], c[1], c[2], if s == 0 { 0 } else { 255 }], p.erro.px[i]].into_iter().enumerate() {
                    if q[3] > 0 {
                        o.px[(n * alt * k + y) * larg * k + x0 + x] = q;
                    }
                }
            }
        }
        x0 += w * k;
    }
    o
}

fn lado_a_lado<'a>(l: impl Iterator<Item = &'a Sprite>) -> Option<Sprite> {
    let l: Vec<&Sprite> = l.collect();
    let mut s = Sprite::new(l.iter().map(|s| s.w + 4).sum(), l.iter().map(|s| s.h).max()?);
    let mut x = 2;
    for q in l {
        s.blit(q, x, (s.h - q.h) as i32);
        x += q.w as i32 + 4;
    }
    Some(s)
}

/// Junta as peças escolhidas de um conjunto já gerado.
pub fn vestir(p: &Value) -> Saida {
    let arq = PathBuf::from(exige(p, "conjunto")?);
    let pasta = PathBuf::from(exige(p, "saida")?);
    let v = io::read_json(&arq)?;
    if v["tipo"] != "conjunto" {
        return Err(format!("{}: não é o _conjunto.json do modelo3d", arq.display()));
    }
    let raiz = arq.parent().unwrap_or(Path::new(""));
    let txt = |v: &Value| v.as_str().unwrap_or("").to_string();
    let cam = v["camadas"].as_array().ok_or("conjunto sem camadas")?;
    let nomes: Vec<String> = cam.iter().map(|c| txt(&c["nome"])).collect();
    // "luvas" vale pelas duas: luvas_e e luvas_d.
    let peca = |i: usize| cam[i]["lado"].as_str().map_or(nomes[i].clone(), |l| nomes[i].trim_end_matches(&format!("_{l}")).to_string());
    let usa: Vec<bool> = match p.get("pecas").filter(|v| !v.is_null()) {
        None => cam.iter().map(|c| c["usada"] == true).collect(),
        Some(q) if q == "nenhuma" => nomes.iter().map(|n| n == "corpo").collect(),
        Some(q) => {
            let l = lista(q).map_err(|e| format!("pecas: {e}"))?;
            if let Some(x) = l.iter().find(|x| !(0..cam.len()).any(|i| peca(i) == **x || nomes[i] == **x)) {
                let mut t: Vec<String> = (1..cam.len()).map(peca).collect();
                t.dedup();
                return Err(format!("peça '{x}' não existe; o conjunto tem: {}", t.join(", ")));
            }
            (0..cam.len()).map(|i| nomes[i] == "corpo" || l.contains(&peca(i)) || l.contains(&nomes[i])).collect()
        }
    };
    let acoes = v["acoes"].as_object().ok_or("conjunto sem ações")?;
    let pedidas = match p.get("acoes").filter(|v| !v.is_null() && **v != "todas") {
        Some(l) => lista(l).map_err(|e| format!("acoes: {e}"))?,
        None => acoes.keys().cloned().collect(),
    };
    if let Some(a) = pedidas.iter().find(|a| !acoes.contains_key(*a)) {
        return Err(format!("o conjunto não tem a ação '{a}'; tem: {}", acoes.keys().cloned().collect::<Vec<_>>().join(", ")));
    }
    let nome = texto(p, "nome").map(String::from).unwrap_or_else(|| format!("{}_vestido", txt(&v["nome"])));
    let dirs: Vec<String> = v["direcoes"].as_array().ok_or("conjunto sem direções")?.iter().map(txt).collect();
    let mut previas = vec![];
    let mut saidas = vec![];
    let mut medidas = vec![];
    let mut pal: Option<Palette> = None;
    for a in &pedidas {
        let folhas = (0..cam.len())
            .into_par_iter()
            .map(|i| if usa[i] { export::ler_sheet(&raiz.join(txt(&cam[i]["pasta"])).join(format!("{a}.json"))).map(Some) } else { Ok(None) })
            .collect::<Res<Vec<_>>>()?;
        let corpo = folhas[0].as_ref().ok_or("conjunto sem corpo")?;
        let mut l = corpo.anims.clone();
        for (d, an) in l.iter_mut().enumerate() {
            for (q, fr) in an.frames.iter_mut().enumerate() {
                let o = &v["ordens"][acoes[a]["ordem"][&dirs[d]][q].as_u64().ok_or("ordem inválida")? as usize];
                let mut s = Sprite::new(fr.sprite.w, fr.sprite.h);
                for n in o.as_array().ok_or("ordem inválida")? {
                    let i = nomes.iter().position(|x| n == x.as_str()).ok_or("ordem cita camada que não existe")?;
                    if let Some(f) = &folhas[i] {
                        s.blit(&f.anims[d].frames[q].sprite, 0, 0);
                    }
                }
                fr.sprite = s;
            }
        }
        let base = format!("{nome}_{a}");
        let mut r = export::gravar_folha(&pasta, &base, &l, &corpo.pal, objeto(json!({"tipo": "vestido", "acao": a, "pecas": (0..cam.len()).filter(|&i| usa[i]).map(|i| nomes[i].clone()).collect::<Vec<_>>()})))?;
        let gif = pasta.join("gifs").join(format!("{base}.gif"));
        export::gravar_gif(&gif, &mosaico(&base, &l).ok_or("sem quadros")?, &corpo.pal)?;
        r["nome"] = json!(a);
        r["gif"] = json!(caminho(&gif));
        r["previas"] = json!(export::gravar_previas(&pasta, &base, &l, &dirs, &corpo.pal)?);
        saidas.push(r);
        medidas.extend(l.iter().map(|x| (x.name.clone(), lint::animacao(x, &corpo.pal))));
        let k = l[0].frames.len() / 3;
        previas.push(Anim { name: a.clone(), frames: l.iter().map(|x| x.frames[k].clone()).collect(), ..l[0].clone() });
        pal = Some(corpo.pal.clone());
    }
    let png = pal.and_then(|q| export::conferencia(&previas, &q, 1560, true, &|_, d| v["direcoes"][d].as_str().unwrap_or("").to_string()));
    let mut r = json!({"ok": true, "nome": nome, "vestidas": (1..cam.len()).filter(|&i| usa[i]).map(|i| nomes[i].clone()).collect::<Vec<_>>(), "acoes": saidas});
    lint::veredito(&mut r, &medidas);
    Ok((r, png))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::tests::pasta;

    fn raiz() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }
    fn knight() -> PathBuf {
        raiz().join("assets/modelos3d/Knight.glb")
    }

    #[test]
    fn pecas_se_empilham_no_jogo() {
        let d = pasta("pecas3d");
        let (v, png) = modelo3d(&json!({"arquivo": knight(), "separar": true, "mao": ["1H_Sword"], "altura": 60, "acoes": "walk", "direcoes": "s,e", "saida": d, "assets": raiz().join("assets")})).unwrap();
        assert!(png.is_some() && v["falhas"] == json!([]), "{v}");
        let nomes: Vec<&str> = v["camadas"].as_array().unwrap().iter().map(|c| c["nome"].as_str().unwrap()).collect();
        for n in ["corpo", "calcas", "botas_e", "botas_d", "peitoral", "luvas_e", "luvas_d", "capacete", "capa", "1h_sword"] {
            assert!(nomes.contains(&n), "faltou {n}: {nomes:?}");
        }
        let c = io::read_json(v["conjunto"].as_str().unwrap()).unwrap();
        // Toda ordem cita cada camada uma vez, com o corpo atrás.
        for o in c["ordens"].as_array().unwrap() {
            let mut l: Vec<&str> = o.as_array().unwrap().iter().map(|n| n.as_str().unwrap()).collect();
            assert_eq!(l[0], "corpo");
            l.sort();
            let mut n = nomes.clone();
            n.sort();
            assert_eq!(l, n);
        }
        // Cada peça tem o mesmo tamanho de sheet e o mesmo pivô do personagem inteiro.
        let todo = export::ler_sheet(Path::new(v["acoes"][0]["json"].as_str().unwrap())).unwrap();
        for n in &nomes {
            let f = export::ler_sheet(&d.join("pecas").join(n).join("walk.json")).unwrap();
            assert_eq!(f.anims.len(), 2);
            for (a, b) in f.anims.iter().zip(&todo.anims) {
                assert_eq!((a.pivot, a.frames.len(), a.frames[0].sprite.w, a.frames[0].sprite.h), (b.pivot, b.frames.len(), b.frames[0].sprite.w, b.frames[0].sprite.h), "{n}");
            }
        }
        // Vestir tudo refaz o personagem; vestir nada deixa só o corpo; uma peça fica no meio.
        let conta = |pecas: Value, nome: &str| {
            let (r, _) = vestir(&json!({"conjunto": v["conjunto"], "pecas": pecas, "nome": nome, "saida": d.join("v")})).unwrap();
            let f = export::ler_sheet(Path::new(r["acoes"][0]["json"].as_str().unwrap())).unwrap();
            let igual: usize = f.anims.iter().zip(&todo.anims).flat_map(|(a, b)| a.frames.iter().zip(&b.frames)).map(|(a, b)| a.sprite.px.iter().zip(&b.sprite.px).filter(|(p, q)| p == q && **q != 0).count()).sum();
            (igual, r["vestidas"].as_array().unwrap().len())
        };
        let total: usize = todo.anims.iter().flat_map(|a| &a.frames).map(|f| f.sprite.px.iter().filter(|&&p| p != 0).count()).sum();
        let (tudo, elmo, nada) = (conta(Value::Null, "tudo"), conta(json!("capacete,luvas"), "elmo"), conta(json!("nenhuma"), "nada"));
        assert!(tudo.0 * 10 > total * 8, "{} de {total} pixels iguais", tudo.0);
        assert!(tudo.0 > elmo.0 && elmo.0 > nada.0, "{tudo:?} {elmo:?} {nada:?}");
        assert_eq!((elmo.1, nada.1), (3, 0), "luvas vale pelas duas");
        assert!(vestir(&json!({"conjunto": v["conjunto"], "pecas": "asa", "saida": d})).is_err_and(|e| e.contains("capacete")));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn arma_na_mao_nao_vira_conjunto_e_a_ficha_vale_de_outra_pasta() {
        let d = pasta("ficha_muda_de_lugar");
        let a = d.join("feito");
        // Modelo e saída na mesma árvore, como na pasta de um jogo.
        std::fs::create_dir_all(d.join("modelos")).unwrap();
        std::fs::copy(knight(), d.join("modelos/guarda.glb")).unwrap();
        let base = json!({"acoes": "idle", "direcoes": "s", "altura": 60, "assets": raiz().join("assets")});
        let pede = |extra: Value| { let mut p = base.clone(); p.as_object_mut().unwrap().extend(objeto(extra)); modelo3d(&p).unwrap().0 };
        let v = pede(json!({"arquivo": d.join("modelos/guarda.glb"), "arma": "espada", "saida": a}));
        assert!(v.get("conjunto").is_none() && !a.join("pecas").exists(), "a arma sozinha não faz um conjunto modular");
        let f = io::read_json(v["ficha"].as_str().unwrap()).unwrap();
        assert_eq!(f["corpo"]["arquivo"], "../modelos/guarda.glb");
        assert_eq!(io::read_json(v["acoes"][0]["json"].as_str().unwrap()).unwrap()["pixelforce"]["modelo"], "../modelos/guarda.glb");
        // Mudou a árvore inteira de lugar: a ficha continua valendo, e o desenho é o mesmo.
        let outro = pasta("ficha_noutro_lugar");
        std::fs::remove_dir_all(&outro).unwrap();
        std::fs::rename(&d, &outro).unwrap();
        let r = pede(json!({"arquivo": outro.join("feito/guarda_ficha.json"), "saida": outro.join("de_novo")}));
        let bytes = |p: &Path| std::fs::read(p).unwrap();
        assert!(bytes(Path::new(r["acoes"][0]["sheet"].as_str().unwrap())) == bytes(&outro.join("feito/guarda_idle.png")), "a ficha refeita saiu diferente");
        std::fs::remove_dir_all(outro).unwrap();
    }

    #[test]
    fn sem_saida_so_descreve_o_arquivo() {
        let (v, png) = modelo3d(&json!({"arquivo": knight()})).unwrap();
        assert!(png.is_some() && v["humanoide"] == true && v.get("acoes").is_none());
        assert!(v["objetos"].as_array().unwrap().len() > 5 && v["objetos_de_mao"].as_array().unwrap().iter().any(|n| n == "1H_Sword"));
        assert!(v["materiais"].as_array().unwrap().len() >= 3);
        let d = pasta("fbx3d");
        std::fs::write(d.join("x.fbx"), "Kaydara FBX Binary").unwrap();
        let e = modelo3d(&json!({"arquivo": d.join("x.fbx")})).unwrap_err();
        assert!(e.contains(".glb"), "{e}");
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn obj_sem_esqueleto_vira_objeto_em_oito_direcoes() {
        let d = pasta("obj3d");
        // Caixa mais alta que larga, com a frente vermelha.
        std::fs::write(d.join("c.mtl"), "newmtl a\nKd 0.6 0.1 0.1\nnewmtl b\nKd 0.2 0.3 0.7\n").unwrap();
        let v: String = (0..8).map(|i| format!("v {} {} {}\n", if i & 1 == 0 { -1.0 } else { 1.0 }, if i & 2 == 0 { 0.0 } else { 3.0 }, if i & 4 == 0 { -0.5 } else { 0.5 })).collect();
        std::fs::write(d.join("c.obj"), format!("mtllib c.mtl\no caixa\n{v}usemtl a\nf 5 6 8 7\nusemtl b\nf 2 1 3 4\nf 1 5 7 3\nf 6 2 4 8\nf 7 8 4 3\nf 1 2 6 5\n")).unwrap();
        let (v, _) = modelo3d(&json!({"arquivo": d.join("c.obj"), "altura": 40, "saida": d.join("sai"), "inclinacao": 0})).unwrap();
        assert_eq!((&v["humanoide"], &v["acoes"][0]["nome"]), (&json!(false), &json!("parado")));
        let f = export::ler_sheet(Path::new(v["acoes"][0]["json"].as_str().unwrap())).unwrap();
        assert_eq!(f.anims.len(), 8);
        let b = f.anims[0].frames[0].sprite.bbox().unwrap();
        assert!((38..=42).contains(&b.h()) && b.w() < b.h(), "{b:?}");
        let cor = |k: usize| { let s = &f.anims[k].frames[0].sprite; let b = s.bbox().unwrap(); f.pal.rgb(s.get((b.x0 + b.x1) / 2, (b.y0 + b.y1) / 2)) };
        let (frente, costas) = (cor(0), cor(4));
        assert!(frente[0] > frente[2] && costas[2] > costas[0], "frente {frente:?}, costas {costas:?}");
        std::fs::remove_dir_all(d).unwrap();
    }

    /// Cor do modelo que some no sprite reprova, e o conserto que a resposta manda resolve.
    #[test]
    fn cor_perdida_reprova_e_o_conserto_resolve() {
        let d = pasta("cor3d");
        let cores = ["0.4 0.05 0.05", "0.05 0.3 0.08", "0.06 0.1 0.45", "0.5 0.4 0.05"];
        std::fs::write(d.join("c.mtl"), cores.iter().enumerate().map(|(i, c)| format!("newmtl m{i}\nKd {c}\n")).collect::<String>()).unwrap();
        // Quatro caixas empilhadas, uma de cada cor.
        let mut t = String::from("mtllib c.mtl\no torre\n");
        for k in 0..4 {
            (0..8).for_each(|i| t += &format!("v {} {} {}\n", if i & 1 == 0 { -1 } else { 1 }, k + (i >> 1 & 1), if i & 4 == 0 { -1 } else { 1 }));
            let f = |l: [usize; 4]| format!("f {}\n", l.map(|i| (i + 8 * k).to_string()).join(" "));
            t += &format!("usemtl m{k}\n");
            [[5, 6, 8, 7], [2, 1, 3, 4], [1, 5, 7, 3], [6, 2, 4, 8], [7, 8, 4, 3], [1, 2, 6, 5]].map(f).iter().for_each(|x| t += x);
        }
        std::fs::write(d.join("c.obj"), t).unwrap();
        let faz = |n: usize| modelo3d(&json!({"arquivo": d.join("c.obj"), "altura": 40, "direcoes": "s,e", "materiais": n, "saida": d.join(n.to_string())})).unwrap().0;
        let v = faz(2);
        assert_eq!((&v["aprovado"], &v["contra_modelo"]["aprovado"]), (&json!(false), &json!(false)), "{v}");
        assert!(v["conserto"].as_array().unwrap().iter().any(|c| c.as_str().unwrap().contains("Mude: materiais 6")), "{}", v["conserto"]);
        assert!(Path::new(v["contra_modelo"]["comparar"].as_str().unwrap()).exists());
        let v = faz(6);
        assert_eq!(v["contra_modelo"]["aprovado"], json!(true), "{}", v["contra_modelo"]);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn ficha_errada_explica_o_que_falta() {
        let d = pasta("ficha3d");
        let testa = |j: Value| {
            let f = d.join("f.json");
            std::fs::write(&f, j.to_string()).unwrap();
            modelo3d(&json!({"arquivo": f, "saida": d, "acoes": "idle", "direcoes": "s", "assets": raiz().join("assets")})).unwrap_err()
        };
        let corpo = json!({"arquivo": knight()});
        assert!(testa(json!({"corpo": corpo, "peca": []})).contains("peca"));
        assert!(testa(json!({"corpo": {}})).contains("corpo.arquivo"));
        assert!(testa(json!({"corpo": corpo, "pecas": [{"nome": "a", "encaixe": "arma", "objetos": ["Lanca"]}]})).contains("1H_Sword"));
        assert!(testa(json!({"corpo": corpo, "cores": {"lilas": {"cor": "#ff00ff"}}})).contains("lilas"));
        std::fs::remove_dir_all(d).unwrap();
    }
}
