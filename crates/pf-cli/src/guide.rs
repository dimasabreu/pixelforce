//! Base de conhecimento embutida no executável, consultável por tema ou por busca.

use crate::cmd::{texto, Saida};
use crate::export::formatar;
use pf_core::Res;
use serde_json::{json, Value};
use std::collections::BTreeMap;

macro_rules! temas {
    // O primeiro é o próprio IA.md: como ir do pedido à entrega.
    ($($n:literal),*) => { &[("00_entrega", include_str!("../../../IA.md")), $(($n, include_str!(concat!("../../../knowledge/", $n, ".md")))),*] };
}
static TEMAS: &[(&str, &str)] =
    temas!["01_fundamentos", "02_cor_e_luz", "03_personagens", "04_animacao", "05_mobs", "06_skills_vfx", "07_mapas_tiles", "08_ui", "09_mocap", "10_conversao_imagem", "11_volumetrico", "12_modelos3d", "13_imagem_para_sprite"];
/// O IA.md em inglês. Fica fora de TEMAS para a busca não trazer o mesmo texto duas vezes.
static ENTREGA_EN: &str = include_str!("../../../AI.md");
static REGRAS: &str = include_str!("../../../knowledge/rules.json");

/// Texto máximo devolvido por uma busca, para não estourar o contexto de quem lê.
const MAX_BUSCA: usize = 14_000;

/// Minúsculas e sem acento, para "animação" casar com "animacao".
pub fn simples(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// Regras do rules.json, uma por item.
fn regras() -> Res<Vec<Value>> {
    let v: Value = serde_json::from_str(REGRAS).map_err(|e| format!("rules.json embutido está inválido: {e}"))?;
    v.get("rules").unwrap_or(&v).as_array().cloned().ok_or_else(|| "rules.json embutido não tem a lista 'rules'".into())
}

/// Divide um markdown nas seções de título "#". Ignora "#" dentro de bloco de código.
fn secoes(t: &str) -> Vec<(String, String)> {
    let mut o: Vec<(String, String)> = vec![];
    let mut codigo = false;
    for l in t.lines() {
        if l.trim_start().starts_with("```") {
            codigo = !codigo;
        }
        if !codigo && l.starts_with('#') {
            o.push((l.trim_start_matches('#').trim().to_string(), String::new()));
        } else if o.is_empty() {
            o.push((String::new(), String::new()));
        }
        if let Some(u) = o.last_mut() {
            u.1 += l;
            u.1.push('\n');
        }
    }
    o
}

/// Seções em que todas as palavras aparecem, das mais relevantes para as menos.
fn buscar<'a>(temas: &[(&'a str, &'a str)], q: &str) -> Vec<(&'a str, String, String)> {
    let q = simples(q);
    let palavras: Vec<&str> = q.split_whitespace().collect();
    let mut o = vec![];
    for (nome, t) in temas {
        for (titulo, corpo) in secoes(t) {
            let (c, tt) = (simples(&corpo), simples(&titulo));
            if palavras.is_empty() || !palavras.iter().all(|p| c.contains(p)) {
                continue;
            }
            // Palavra no título vale mais que repetição no corpo.
            let pontos: usize = palavras.iter().map(|p| c.matches(p).count().min(8) + 10 * tt.matches(p).count()).sum();
            o.push((pontos, *nome, titulo, corpo));
        }
    }
    o.sort_by(|a, b| b.0.cmp(&a.0));
    o.into_iter().map(|(_, n, t, c)| (n, t, c)).collect()
}

fn e_regras(t: &str) -> bool {
    ["rules", "regras", "rules.json"].contains(&simples(t).trim())
}

fn achar_tema(q: &str) -> Option<&'static (&'static str, &'static str)> {
    let q = simples(q.trim()).replace(['-', ' '], "_");
    let q = q.trim_end_matches(".md");
    if let Ok(n) = q.parse::<usize>() {
        return TEMAS.get(n);
    }
    let nome = |t: &(&str, &str)| t.0 == q || t.0[3..] == *q;
    // O começo do nome vale mais que o meio: "imagem" é o guia da imagem ao sprite, e não o da conversão de imagem.
    let comeca = |t: &(&str, &str)| q.len() >= 2 && t.0[3..].starts_with(q);
    TEMAS.iter().find(|t| nome(t)).or_else(|| TEMAS.iter().find(|t| comeca(t))).or_else(|| TEMAS.iter().find(|t| q.len() >= 2 && t.0.contains(q)))
}

pub fn comando(p: &Value) -> Saida {
    if let Some(q) = texto(p, "buscar") {
        // Cada regra vira uma seção, para a busca trazer só as que interessam.
        let doc: String = regras()?.iter().map(|r| format!("# {} {}\n{}\n", r["id"].as_str().unwrap_or("regra"), r["nome"].as_str().unwrap_or(""), formatar(r))).collect();
        let mut fontes = TEMAS.to_vec();
        fontes.push(("rules", doc.as_str()));
        if let Some(t) = texto(p, "tema") {
            let so = if e_regras(t) { "rules" } else { achar_tema(t).ok_or_else(|| format!("tema '{t}' não existe"))?.0 };
            fontes.retain(|f| f.0 == so);
        }
        let achados = buscar(&fontes, q);
        let (mut l, mut outras, mut soma) = (vec![], vec![], 0);
        for (tema, titulo, corpo) in &achados {
            if soma > 0 && soma + corpo.len() > MAX_BUSCA {
                outras.push(json!({"tema": tema, "titulo": titulo}));
            } else {
                soma += corpo.len();
                l.push(json!({"tema": tema, "titulo": titulo, "texto": corpo.trim_end()}));
            }
        }
        return Ok((json!({"ok": true, "busca": q, "achados": achados.len(), "secoes": l, "outras": outras}), None));
    }
    match texto(p, "tema") {
        None => {
            let l: Vec<Value> = TEMAS.iter().map(|(n, t)| json!({"tema": n, "titulo": secoes(t).first().map(|s| s.0.clone()), "secoes": secoes(t).into_iter().filter(|s| s.1.starts_with("## ")).map(|s| s.0).collect::<Vec<_>>()})).collect();
            Ok((json!({"ok": true, "temas": l, "regras": "guide rules lista as regras mensuráveis", "dica": "guide <tema>, guide --buscar <palavras>, ou os dois juntos para buscar só naquele tema"}), None))
        }
        Some(t) if e_regras(t) => {
            // Só o índice por área: o arquivo inteiro não cabe bem no contexto de uma IA.
            let mut areas: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for r in regras()? {
                areas.entry(r["area"].as_str().unwrap_or("geral").into()).or_default().push(format!("{}: {}", r["id"].as_str().unwrap_or("?"), r["nome"].as_str().unwrap_or("")));
            }
            Ok((json!({"ok": true, "tema": "rules", "areas": areas, "dica": "guide <ID> mostra a regra completa; guide rules --buscar <palavras> filtra"}), None))
        }
        Some(t) if ["delivery", "ai", "ai.md"].contains(&simples(t).trim()) => Ok((json!({"ok": true, "tema": "delivery", "texto": ENTREGA_EN}), None)),
        Some(t) => {
            if let Some(r) = regras()?.into_iter().find(|r| r["id"].as_str().is_some_and(|i| i.eq_ignore_ascii_case(t.trim()))) {
                return Ok((json!({"ok": true, "tema": "rules", "regra": r}), None));
            }
            let (n, c) = achar_tema(t).ok_or_else(|| {
                let nomes: Vec<&str> = TEMAS.iter().map(|t| t.0).chain(["rules"]).collect();
                format!("tema '{t}' não existe; há {}. Para procurar palavras use --buscar", nomes.join(", "))
            })?;
            Ok((json!({"ok": true, "tema": n, "texto": c}), None))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = "intro solta\n# Dithering\nPadrão xadrez.\n```\n# isto é código\n```\n## Quando evitar\nEm animação o dithering cintila.\n# Luz\nDireção única.\n";

    #[test]
    fn divide_e_busca_sem_acento() {
        let s: Vec<String> = secoes(DOC).into_iter().map(|s| s.0).collect();
        assert_eq!(s, ["", "Dithering", "Quando evitar", "Luz"]);
        let b = buscar(&[("x", DOC)], "DITHERING");
        assert_eq!(b.iter().map(|b| b.1.as_str()).collect::<Vec<_>>(), ["Dithering", "Quando evitar"]);
        assert_eq!(buscar(&[("x", DOC)], "animacao cintila").len(), 1);
        assert!(buscar(&[("x", DOC)], "inexistente").is_empty() && buscar(&[("x", DOC)], " ").is_empty());
    }

    #[test]
    fn temas_por_numero_nome_e_trecho() {
        for (q, n) in [("4", "04_animacao"), ("04", "04_animacao"), ("Animação", "04_animacao"), ("ui", "08_ui"), ("tiles", "07_mapas_tiles"), ("cor e luz", "02_cor_e_luz"), ("10", "10_conversao_imagem"), ("volumetrico", "11_volumetrico"), ("modelos3d", "12_modelos3d"), ("entrega", "00_entrega"), ("imagem para sprite", "13_imagem_para_sprite")] {
            assert_eq!(achar_tema(q).map(|t| t.0), Some(n), "{q}");
        }
        for q in ["14", "culinaria", ""] {
            assert!(achar_tema(q).is_none(), "{q}");
        }
    }

    /// "Leia `guide imagem`, seção 4" tem de abrir o guia que tem essa seção.
    #[test]
    fn todo_guia_indicado_existe_e_tem_a_secao() {
        for (onde, t) in TEMAS {
            for (i, _) in t.match_indices("`guide ") {
                let resto = &t[i + 7..];
                let nome = resto[..resto.find('`').unwrap_or(0)].trim();
                if nome.is_empty() || nome.starts_with('-') || nome.starts_with('<') || e_regras(nome) || regras().unwrap().iter().any(|r| r["id"] == nome) {
                    continue;
                }
                let g = achar_tema(nome).unwrap_or_else(|| panic!("{onde}: não há guia '{nome}'"));
                let depois = &resto[nome.len() + 1..];
                if let Some(n) = depois.strip_prefix(", seção ").map(|d| d.chars().take_while(char::is_ascii_digit).collect::<String>()) {
                    assert!(secoes(g.1).iter().any(|s| s.0.starts_with(&format!("{n}."))), "{onde}: '{nome}' abre {}, que não tem a seção {n}", g.0);
                }
            }
        }
        assert_eq!(achar_tema("imagem").map(|t| t.0), Some("13_imagem_para_sprite"));
    }

    #[test]
    fn comando_responde_indice_tema_regras_e_erro() {
        let base = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../knowledge")).unwrap();
        let arquivos = base.filter(|f| f.as_ref().is_ok_and(|f| f.file_name().to_string_lossy().starts_with(|c: char| c.is_ascii_digit()))).count();
        assert_eq!(comando(&json!({})).unwrap().0["temas"].as_array().unwrap().len(), arquivos + 1, "tema novo precisa entrar em TEMAS");
        assert!(comando(&json!({"tema": "mocap"})).unwrap().0["texto"].is_string());
        assert!(comando(&json!({"tema": "rules"})).is_ok(), "rules.json precisa ser JSON válido");
        assert!(comando(&json!({"tema": "culinaria"})).unwrap_err().contains("01_fundamentos"));
        assert_eq!(comando(&json!({"buscar": "palavraquenaoexiste"})).unwrap().0["achados"], 0);
        // Independe do texto atual da base: cada regra existente abre pelo próprio ID.
        for r in regras().unwrap() {
            let id = r["id"].as_str().expect("regra sem id");
            assert_eq!(comando(&json!({"tema": id})).unwrap().0["regra"], r);
        }
        for (t, _) in TEMAS {
            let v = comando(&json!({"tema": t, "buscar": "a"})).unwrap().0;
            assert!(v["secoes"].as_array().unwrap().iter().all(|s| s["tema"] == *t));
        }
        assert!(comando(&json!({"tema": "culinaria", "buscar": "a"})).is_err());
    }
}
