//! `bicho`: criaturas que não têm corpo de gente, animadas em 8 direções e conferidas.

use crate::args::{lista, numeros};
use crate::cmd::{exige, inteiro, numero, protegido, texto, Saida};
use crate::export::{self, caminho, gravar_json, n2};
use crate::geradores::{direcoes, mosaico, objeto};
use crate::lint;
use pf_core::{io, Anim, Res};
use pf_volume::{Bicho, BichoOpt, Defeito, PedidoBicho, MAX_CORES};
use rayon::prelude::*;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

fn par(l: &[(&'static str, &'static str)]) -> Map<String, Value> {
    l.iter().map(|(n, d)| (n.to_string(), json!(d))).collect()
}

fn catalogo() -> Res<Value> {
    let mut especies = Map::new();
    for e in pf_volume::ESPECIES {
        let b = pf_volume::criar_bicho(&PedidoBicho { especie: e.nome.into(), ..Default::default() })?;
        let cores = b.cores.iter().map(|(p, c)| format!("{p}={c}")).collect::<Vec<_>>().join(", ");
        especies.insert(e.nome.into(), json!({"sobre": e.sobre, "altura": e.altura, "acoes": b.em_ordem().join(", "), "cores": cores, "tambem": pf_volume::outros_nomes(e.nome).join(", ")}));
    }
    Ok(json!({
        "ok": true,
        "frase": "pixelforce bicho \"lobo cinza de olhos vermelhos\" -o lobo",
        "exemplo": "pixelforce bicho lobo --cores corpo=cinza,olhos=vermelho --nivel chefe --altura 56 -o lobo_chefe",
        "como_escrever": "a frase aceita espécie, cor do corpo, cor por parte (barriga, dorso, olhos, asas...), filhote, tamanho (pequeno, grande, gigante, 48px), porte, nível, tema (de fogo, de gelo...), adornos (com chifres) e o que tirar (sem juba)",
        "fora_do_catalogo": "pixelforce bicho --descreve lobo -o meu.json grava a receita; mude medidas, partes, olhos e cores e desenhe com: pixelforce bicho --modelo meu.json -o pasta",
        "especies": especies,
        "portes": pf_volume::PORTES_DE_BICHO,
        "niveis": {"comum": "", "elite": "15% maior, espinhos pequenos, marcas e olhos em brasa", "chefe": "metade maior, encorpado, espinhos, chifres ou coroa, marcas acesas e cicatriz"},
        "com": par(&pf_volume::ADORNOS),
        "sem": pf_volume::TIRAVEIS,
        "temas": pf_volume::temas(),
        "cores": pf_volume::CORES.iter().map(|c| (c.0.to_string(), json!(c.1))).collect::<Map<String, Value>>(),
        "corpo_de_gente": "goblin, orc, zumbi, esqueleto, golem, lobisomem, minotauro e homem-lagarto são com criar",
    }))
}

/// Objeto escrito em arquivo, em texto JSON ou direto.
fn ler_json(v: &Value, campo: &str) -> Res<Value> {
    match v {
        Value::String(s) if s.trim_start().starts_with('{') => serde_json::from_str(s).map_err(|e| format!("{campo}: {e}")),
        Value::String(s) if !Path::new(s.trim()).is_file() => Err(format!("{campo}: o arquivo '{s}' não existe")),
        Value::String(s) => io::read_json(s.trim()),
        v => Ok(v.clone()),
    }
}

/// A receita pronta e, quando o pedido veio em frase, o que se entendeu dela, o que sobrou e se eram vários.
fn receita(p: &Value) -> Res<(Bicho, PedidoBicho, Option<Vec<String>>, bool)> {
    let tem = |k: &str| p.get(k).filter(|v| !v.is_null());
    let (mut d, mut sobrou, mut base, mut varios) = (PedidoBicho::default(), None, None, false);
    if let Some(v) = tem("modelo") {
        base = Some(Bicho::ler(ler_json(v, "modelo")?)?);
    }
    match tem("pedido").or(tem("descreve")) {
        Some(Value::String(s)) if !s.trim_start().starts_with('{') && !s.trim().to_lowercase().ends_with(".json") => {
            let f = pf_volume::ler_frase_de_bicho(s);
            (d, sobrou, varios) = (f.pedido, Some(f.sobrou), f.varios);
        }
        Some(v) => {
            let v = ler_json(v, "pedido")?;
            // Quem passa a receita no lugar do pedido quer desenhá-la.
            if v.get("plano").is_some() {
                base = Some(Bicho::ler(v)?);
            } else {
                d = serde_json::from_value(v).map_err(|e| format!("pedido: {e}"))?;
            }
        }
        None => {}
    }
    if let Some(h) = numero(p, "altura", 6.0, 400.0)? {
        d.altura = h;
    }
    for (k, campo) in [("porte", &mut d.porte), ("nivel", &mut d.nivel)] {
        if let Some(v) = texto(p, k) {
            *campo = v.into();
        }
    }
    for (k, campo) in [("com", &mut d.com), ("sem", &mut d.sem)] {
        if let Some(v) = tem(k) {
            campo.extend(lista(v).map_err(|e| format!("{k}: {e}"))?);
        }
    }
    match tem("cores") {
        None => {}
        Some(Value::String(s)) if !s.trim_start().starts_with('{') => {
            for t in s.split(',').filter(|t| !t.trim().is_empty()) {
                let (a, b) = t.split_once(['=', ':']).ok_or_else(|| format!("cores: esperava papel=cor, veio '{t}'"))?;
                d.cores.insert(a.trim().into(), b.trim().into());
            }
        }
        Some(v) => {
            let v = ler_json(v, "cores")?;
            for (k, c) in v.as_object().ok_or("cores: esperava {\"papel\": \"cor\"}")? {
                d.cores.insert(k.clone(), c.as_str().ok_or_else(|| format!("cores.{k}: esperava o nome da cor"))?.into());
            }
        }
    }
    let b = match base {
        Some(b) => pf_volume::mudar_bicho(&b, &d)?,
        None => pf_volume::criar_bicho(&d)?,
    };
    Ok((b, d, sobrou, varios))
}

/// `--descreve`: a receita, com tudo o que é preciso saber para mudá-la.
fn descrever(p: &Value) -> Saida {
    let (b, ..) = receita(p)?;
    let v = b.enxuto()?;
    let ajuda = json!({
        "medidas": pf_volume::medidas_do_plano(&b.plano).iter().map(|m| (m.0.to_string(), json!(m.2))).collect::<Map<String, Value>>(),
        "ossos": pf_volume::ossos_do_plano(&b).join(", "),
        "movimentos": par(pf_volume::movimentos_do_plano(&b.plano)),
        "tipos_de_parte": par(&pf_volume::TIPOS_DE_PARTE),
        "tipos_de_olho": par(&pf_volume::TIPOS_DE_OLHO),
        "planos": par(&pf_volume::PLANOS),
        "unidade": "todo comprimento conta em altura: 0.5 é metade dela. Eixos: x para a esquerda do bicho, y para cima, z para a frente",
    });
    let Some(s) = texto(p, "saida") else {
        return Ok((json!({"ok": true, "receita": v, "ajuda": ajuda, "proximo": "salve receita em um .json, mude e rode: pixelforce bicho --modelo arquivo.json -o pasta"}), None));
    };
    let s = if s.to_lowercase().ends_with(".json") { PathBuf::from(s) } else { Path::new(s).join("modelo.json") };
    gravar_json(&s, &v)?;
    Ok((json!({"ok": true, "arquivo": caminho(&s), "ajuda": ajuda, "proximo": format!("mude a receita e rode: pixelforce bicho --modelo {} -o pasta", caminho(&s))}), None))
}

/// Nomes de ação que se dizem em português.
const ACOES: [(&str, &str); 16] = [
    ("idle", "parado espera respira"), ("walk", "andar anda passo caminhar rastejar"), ("trot", "trote trotar"), ("run", "correr corre corrida galope"),
    ("jump", "pular pulo salto"), ("fly", "voar voo voa"), ("attack", "atacar ataque golpe mordida bote"), ("attack_2", "ataque_2 segundo_ataque attack2"),
    ("cast", "conjurar magia feitico"), ("howl", "uivar uivo"), ("roar", "rugir rugido"), ("eat", "comer pastar"),
    ("sleep", "dormir sono"), ("hide", "esconder"), ("hurt", "dano machucado apanhar"), ("death", "morrer morte die"),
];

/// As ações pedidas, na ordem de um jogo, só entre as que ele sabe fazer.
fn acoes_pedidas(v: Option<&Value>, b: &Bicho) -> Res<Vec<String>> {
    let todas = b.em_ordem();
    let Some(v) = v.filter(|v| *v != "todas" && *v != "auto") else { return Ok(todas) };
    let mut o: Vec<String> = vec![];
    for n in lista(v).map_err(|e| format!("acoes: {e}"))? {
        let l = pf_volume::limpar_nome(&n);
        let a = ACOES.iter().find(|a| a.1.split(' ').any(|x| x == l)).map_or(l.as_str(), |a| a.0);
        if !todas.iter().any(|t| t == a) {
            return Err(format!("acoes: esta criatura não faz '{n}'; use {}", todas.join(", ")));
        }
        o.push(a.into());
    }
    o.dedup();
    if o.is_empty() { Err("acoes: lista vazia".into()) } else { Ok(o) }
}

pub fn bicho(p: &Value) -> Saida {
    let tem = |k: &str| p.get(k).filter(|v| !v.is_null());
    if tem("descreve").is_some() {
        return descrever(p);
    }
    if tem("pedido").is_none() && tem("modelo").is_none() {
        return Ok((catalogo()?, None));
    }
    let (mut b, d, sobrou, varios) = receita(p)?;
    let pasta = PathBuf::from(exige(p, "saida").map_err(|_| "saida: falta a pasta onde gravar, por exemplo -o lobo")?);
    b.nome = texto(p, "nome").map(String::from).unwrap_or_else(|| pasta.file_name().map_or_else(|| b.nome.clone(), |n| n.to_string_lossy().into()));
    let nome = b.nome.clone();
    if nome.is_empty() || nome.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) {
        return Err(format!("nome: '{nome}' não serve para nome de arquivo"));
    }
    let mut o = BichoOpt::default();
    if let Some(i) = numero(p, "inclinacao", 0.0, 80.0)? {
        o.vol.pitch = i;
    }
    if let Some(v) = tem("luz") {
        let n = numeros(v, &["az", "el", "forca"]).map_err(|e| format!("luz: {e}"))?;
        o.vol.luz.az = n[0].unwrap_or(o.vol.luz.az);
        o.vol.luz.el = n[1].unwrap_or(o.vol.luz.el);
    }
    o.quadros = inteiro(p, "quadros", 2, 32)?;
    o.exagero = numero(p, "exagero", 0.0, 2.5)?.unwrap_or(1.0);
    let dirs = direcoes(p.get("direcoes"))?;
    let giros: Vec<f32> = dirs.iter().map(|d| d.1).collect();
    let acoes = acoes_pedidas(tem("acoes"), &b)?;
    let feitas: Vec<_> = acoes.par_iter().map(|a| (a.clone(), protegido(|| pf_volume::animar_bicho(&b, a, &giros, &o)))).collect();
    let (mut nomes, mut partes, mut corpo, mut falhas, mut base) = (vec![], vec![], vec![], vec![], None);
    for (n, r) in feitas {
        match r {
            Ok((l, q)) => {
                nomes.push(n.clone());
                base.get_or_insert(q.clone());
                for ((mut a, d), dir) in l.into_iter().zip(&dirs) {
                    a.name = format!("{n}_{}", dir.0);
                    corpo.extend(d.into_iter().map(|x| Defeito { direcao: a.name.clone(), ..x }));
                    partes.push((a, q.clone()));
                }
            }
            Err(e) => falhas.push(json!({"acao": n, "erro": e})),
        }
    }
    let Some(base) = base else { return Err(format!("nenhuma ação foi gerada ({})", falhas.iter().map(|f| format!("{}: {}", f["acao"], f["erro"])).collect::<Vec<_>>().join(" | "))) };
    // Quadro e pivô iguais em todas as ações e direções: trocar de sheet não desloca o bicho.
    let (mut anims, pal) = export::unificar(&base, partes)?;
    export::uniformizar(&mut anims);
    std::fs::create_dir_all(&pasta).map_err(|e| format!("{}: {e}", pasta.display()))?;
    let modelo = pasta.join("modelo.json");
    gravar_json(&modelo, &b.enxuto()?)?;
    gravar_json(&pasta.join("character.json"), &json!({"nome": nome, "tipo": "bicho", "modelo": "modelo.json", "acoes": nomes}))?;
    let extra = |acao: &str| {
        objeto(json!({"tipo": "bicho", "acao": acao, "modelo": "modelo.json", "direcoes": dirs.iter().map(|d| json!({"nome": d.0, "giro": n2(d.1)})).collect::<Vec<_>>(),
            "inclinacao": n2(o.vol.pitch), "luz": {"az": n2(o.vol.luz.az), "el": n2(o.vol.luz.el), "forca": 1.0}, "camera": {"yaw": 0.0, "pitch": n2(o.vol.pitch)}}))
    };
    let nomes_dirs: Vec<String> = dirs.iter().map(|d| d.0.clone()).collect();
    let feitas = nomes
        .par_iter()
        .zip(anims.par_chunks(dirs.len()))
        .map(|(n, l)| {
            let base = format!("{nome}_{n}");
            let mut v = export::gravar_folha(&pasta, &base, l, &pal, extra(n))?;
            let gif = pasta.join("gifs").join(format!("{base}.gif"));
            export::gravar_gif(&gif, &mosaico(&base, l).ok_or("sem quadros")?, &pal)?;
            let medidas: Vec<(String, Vec<lint::Regra>)> = l.iter().map(|a| (a.name.clone(), lint::animacao(a, &pal))).collect();
            v["nome"] = json!(n);
            v["gif"] = json!(caminho(&gif));
            v["previas"] = json!(export::gravar_previas(&pasta, &base, l, &nomes_dirs, &pal)?);
            v["quadros"] = json!(l[0].frames.len());
            v["loop"] = json!(l[0].looped);
            v["speed_px_s"] = json!(n2(l[0].speed_px_s));
            v["lint_pior_direcao"] = json!(medidas.iter().map(|m| lint::nota(&m.1)).min());
            Ok((v, medidas))
        })
        .collect::<Res<Vec<_>>>()?;
    let (acoes, medidas): (Vec<Value>, Vec<_>) = feitas.into_iter().unzip();
    let medidas: Vec<(String, Vec<lint::Regra>)> = medidas.into_iter().flatten().collect();
    let frente = pasta.join(format!("{nome}_frente.png"));
    io::save_png(&frente, &anims[0].frames[0].sprite, &pal)?;
    let meio: Vec<Anim> = nomes
        .iter()
        .zip(anims.chunks(dirs.len()))
        .map(|(n, l)| {
            let k = l[0].frames.len() / 3;
            Anim { name: n.clone(), frames: l.iter().map(|a| a.frames[k].clone()).collect(), ..l[0].clone() }
        })
        .collect();
    let png = export::conferencia(&meio, &pal, 1560, true, &|_, d| dirs[d].0.clone());
    corpo.extend(da_imagem(&medidas, pal.len()));
    let mut v = json!({"ok": true, "nome": nome, "altura": n2(b.altura), "acoes": acoes, "modelo": caminho(&modelo), "frente": caminho(&frente), "direcoes": dirs.iter().map(|d| d.0.clone()).collect::<Vec<_>>(), "cores": pal.len(), "falhas": falhas});
    v["corpo"] = json!({"aprovado": corpo.is_empty(), "defeitos": corpo});
    if !d.especie.is_empty() {
        let ped = pasta.join("pedido.json");
        let mut e = serde_json::to_value(&d).map_err(|e| e.to_string())?;
        if let Some(m) = e.as_object_mut() {
            m.retain(|_, x| !(x == "" || x == 0.0 || x == false || *x == json!([]) || *x == json!({})));
        }
        gravar_json(&ped, &e)?;
        v["pedido"] = json!(caminho(&ped));
        v["entendi"] = e;
    }
    lint::veredito(&mut v, &medidas);
    if let Some(l) = sobrou.filter(|l| !l.is_empty()) {
        lint::faltou(&mut v, format!("fora do desenho: {}. Troque por um nome do catálogo (rode bicho sem nada) ou acrescente a parte na receita: bicho --modelo {} -o pasta. {}", l.join(", "), caminho(&modelo), crate::cmd::TIRE));
        v["nao_entendi"] = json!(l);
    }
    if varios {
        lint::avisar(&mut v, crate::cmd::UM_SO.to_string());
    }
    Ok((v, png))
}

/// O que só se vê com todas as ações prontas: cores demais e tom que pisca.
fn da_imagem(medidas: &[(String, Vec<lint::Regra>)], cores: usize) -> Vec<Defeito> {
    let mut l = vec![];
    if cores > MAX_CORES {
        l.push(Defeito { direcao: "paleta".into(), defeito: format!("{cores} cores; o limite é {MAX_CORES}"), conserto: "em cores, dê a mesma cor a dois papéis parecidos, ou tire um adorno".into() });
    }
    // O dobro do que o lint aponta como aviso: aí o olho já vê o chuvisco.
    let pior = medidas.iter().flat_map(|(n, r)| r.iter().filter(|x| x.id() == "tremulacao" && x.valor > 2.0 * x.limite).map(move |x| (n, x.valor))).max_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((n, x)) = pior {
        l.push(Defeito { direcao: n.clone(), defeito: format!("{:.1}% dos pixels piscam de um quadro para o outro", x), conserto: "altura maior, ou menos textura, manchas e peças finas em partes".into() });
    }
    l
}
