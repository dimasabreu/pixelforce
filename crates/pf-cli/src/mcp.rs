//! Servidor MCP por stdio: JSON-RPC 2.0, uma mensagem por linha. O stdout só leva JSON.

use crate::{args, cmd, export};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::process::ExitCode;

const VERSOES: [&str; 4] = ["2024-11-05", "2025-03-26", "2025-06-18", "2025-11-25"];
const PADRAO: &str = "2025-06-18";

const INSTRUCOES: &str = "PixelForce entrega pixel art de jogo pronta, sem script e sem desenhar à mão. Do pedido à ferramenta: \
gente em 8 direções → criar; bicho ou monstro → bicho; ícones → item; mapa visto de cima → mapa; inventário, HUD, diálogo e menus → ui; magia de um personagem → skill; efeito solto → vfx; fundo → paisagem; \
modelo 3D → modelo3d (com separar e vestir, armaduras em peças); personagem de uma imagem → criar com imagem (8 direções, cores da imagem) ou, só daquele lado, analyze, pixelize, rig, animate; foto de lugar → pixelize com cena, depois viva. \
Todos aceitam frase; sem parâmetros, listam o catálogo. \
Cada resposta traz aprovado: com false, faça o que conserto manda e rode de novo. Olhe a imagem devolvida e compare com o pedido: isso o programa não sabe. \
No fim, lint na pasta inteira e exportar para a Godot. Use caminhos absolutos. guide entrega traz o passo a passo; guide com buscar responde dúvida de técnica.";

pub fn base64(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            // Um byte gera 2 letras e dois geram 3; o resto é preenchido com "=".
            o.push(if k <= c.len() { T[(n >> (18 - 6 * k)) as usize & 63] as char } else { '=' });
        }
    }
    o
}

fn ferramentas() -> Value {
    let l: Vec<Value> = args::COMANDOS
        .iter()
        .map(|c| {
            json!({"name": c.nome, "title": c.resumo, "description": format!("{} {}", c.resumo, c.quando), "inputSchema": c.esquema(),
                "annotations": {"readOnlyHint": c.leitura, "openWorldHint": false}})
        })
        .collect();
    json!({"tools": l})
}

fn chamar(p: &Value) -> Result<Value, (i64, String)> {
    let nome = p.get("name").and_then(|n| n.as_str()).ok_or((-32602, "tools/call: falta 'name'".to_string()))?;
    let c = args::achar(nome).ok_or_else(|| (-32602, format!("ferramenta desconhecida: {nome}")))?;
    eprintln!("mcp: {nome}");
    let r = c.normalizar(p.get("arguments").unwrap_or(&Value::Null)).and_then(|a| cmd::protegido(|| cmd::executar(nome, &a)));
    Ok(match r {
        Ok((v, png)) => {
            let mut partes = vec![json!({"type": "text", "text": export::formatar(&v)})];
            if let Some(b) = png {
                partes.push(json!({"type": "image", "data": base64(&b), "mimeType": "image/png"}));
            }
            json!({"content": partes, "isError": v["ok"] != json!(true)})
        }
        Err(e) => json!({"content": [{"type": "text", "text": json!({"ok": false, "erro": e}).to_string()}], "isError": true}),
    })
}

fn metodo(nome: &str, p: &Value) -> Result<Value, (i64, String)> {
    match nome {
        "initialize" => {
            let v = p.get("protocolVersion").and_then(|v| v.as_str()).filter(|v| VERSOES.contains(v)).unwrap_or(PADRAO);
            Ok(json!({"protocolVersion": v, "capabilities": {"tools": {"listChanged": false}},
                "serverInfo": {"name": "pixelforce", "title": "PixelForce", "version": env!("CARGO_PKG_VERSION")}, "instructions": INSTRUCOES}))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(ferramentas()),
        "tools/call" => chamar(p),
        _ => Err((-32601, format!("método desconhecido: {nome}"))),
    }
}

fn erro(id: Value, codigo: i64, msg: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": codigo, "message": msg}})
}

fn mensagem(m: &Value) -> Option<Value> {
    let Some(o) = m.as_object() else { return Some(erro(Value::Null, -32600, "a mensagem deve ser um objeto JSON-RPC")) };
    let id = o.get("id").cloned();
    match (o.get("method").and_then(|n| n.as_str()), id) {
        // Notificação: nunca tem resposta, nem de erro.
        (Some(_), None) => None,
        (Some(n), Some(id)) => Some(match metodo(n, o.get("params").unwrap_or(&Value::Null)) {
            Ok(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
            Err((c, e)) => erro(id, c, &e),
        }),
        // Resposta do cliente a algo que nunca pedimos.
        (None, _) if o.contains_key("result") || o.contains_key("error") => None,
        (None, id) => Some(erro(id.unwrap_or(Value::Null), -32600, "falta 'method'")),
    }
}

/// Trata uma linha recebida. `None` = nada a responder.
pub fn tratar(linha: &str) -> Option<String> {
    let l = linha.trim().trim_start_matches('\u{feff}');
    if l.is_empty() {
        return None;
    }
    let r = match serde_json::from_str::<Value>(l) {
        Err(e) => Some(erro(Value::Null, -32700, &format!("JSON inválido: {e}"))),
        // Lotes existem na versão 2025-03-26 do protocolo.
        Ok(Value::Array(a)) if !a.is_empty() => {
            let v: Vec<Value> = a.iter().filter_map(mensagem).collect();
            (!v.is_empty()).then_some(Value::Array(v))
        }
        Ok(m) => mensagem(&m),
    };
    r.map(|v| v.to_string())
}

pub fn servir() -> ExitCode {
    eprintln!("pixelforce mcp: pronto (JSON-RPC por stdio, uma mensagem por linha)");
    let (mut ent, mut sai) = (std::io::stdin().lock(), std::io::stdout().lock());
    let mut b = vec![];
    loop {
        b.clear();
        match ent.read_until(b'\n', &mut b) {
            Ok(0) => return ExitCode::SUCCESS,
            Ok(_) => {}
            Err(e) => {
                eprintln!("mcp: falha ao ler: {e}");
                return ExitCode::FAILURE;
            }
        }
        if let Some(r) = tratar(&String::from_utf8_lossy(&b)) {
            if writeln!(sai, "{r}").and_then(|_| sai.flush()).is_err() {
                return ExitCode::SUCCESS; // o cliente fechou o canal
            }
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn de_base64(s: &str) -> Vec<u8> {
        let v = |c: u8| match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            _ => 63,
        } as u32;
        let mut o = vec![];
        for q in s.as_bytes().chunks(4) {
            let n = q.iter().fold(0u32, |n, &c| n << 6 | if c == b'=' { 0 } else { v(c) });
            let k = 3 - q.iter().filter(|&&c| c == b'=').count();
            o.extend(&n.to_be_bytes()[1..1 + k]);
        }
        o
    }

    fn pede(v: Value) -> Value {
        serde_json::from_str(&tratar(&v.to_string()).expect("resposta")).unwrap()
    }

    #[test]
    fn base64_vetores_da_rfc() {
        for (a, b) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")] {
            assert_eq!(base64(a.as_bytes()), b);
        }
        for n in 0..70usize {
            let b: Vec<u8> = (0..n).map(|i| (i * 37 + n * 11) as u8).collect();
            assert_eq!(de_base64(&base64(&b)), b);
        }
        assert_eq!(base64(&[0xfb, 0xff, 0xfe]), "+//+");
    }

    #[test]
    fn initialize_ping_e_notificacoes() {
        for v in VERSOES {
            assert_eq!(pede(json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": v}}))["result"]["protocolVersion"], v);
        }
        let r = pede(json!({"jsonrpc": "2.0", "id": "abc", "method": "initialize", "params": {"protocolVersion": "1999-01-01"}}));
        assert_eq!((&r["id"], &r["result"]["protocolVersion"]), (&json!("abc"), &json!(PADRAO)));
        assert!(r["result"]["capabilities"]["tools"].is_object());
        assert_eq!(pede(json!({"jsonrpc": "2.0", "id": 0, "method": "ping"}))["result"], json!({}));
        for n in ["notifications/initialized", "notifications/cancelled", "qualquer"] {
            assert!(tratar(&json!({"jsonrpc": "2.0", "method": n}).to_string()).is_none());
        }
        assert!(tratar("  \r\n").is_none());
        assert!(tratar(r#"{"jsonrpc":"2.0","id":5,"result":{}}"#).is_none());
    }

    #[test]
    fn erros_de_protocolo() {
        let r = |s: &str| serde_json::from_str::<Value>(&tratar(s).unwrap()).unwrap();
        let e = r("{quebrado");
        assert_eq!((&e["error"]["code"], &e["id"]), (&json!(-32700), &Value::Null));
        assert_eq!(r(r#"{"jsonrpc":"2.0","id":3,"method":"foo/bar"}"#)["error"]["code"], -32601);
        assert_eq!(r(r#"{"jsonrpc":"2.0","id":3}"#)["error"]["code"], -32600);
        assert_eq!(r("42")["error"]["code"], -32600);
        assert_eq!(r(r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"voar"}}"#)["error"]["code"], -32602);
        let lote = r(r#"[{"jsonrpc":"2.0","id":1,"method":"ping"},{"jsonrpc":"2.0","method":"x"},{"jsonrpc":"2.0","id":2,"method":"ping"}]"#);
        assert_eq!(lote.as_array().unwrap().len(), 2);
    }

    #[test]
    fn lista_de_ferramentas_bem_formada() {
        let r = pede(json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}));
        let l = r["result"]["tools"].as_array().unwrap();
        assert_eq!(l.len(), args::COMANDOS.len());
        for t in l {
            let e = &t["inputSchema"];
            assert_eq!(e["type"], "object");
            for q in e["required"].as_array().unwrap() {
                assert!(e["properties"][q.as_str().unwrap()].is_object(), "{}: {q}", t["name"]);
            }
            for (k, p) in e["properties"].as_object().unwrap() {
                assert!(p["type"].is_string() && p["description"].as_str().unwrap().len() > 8, "{k}");
            }
            assert!(t["description"].as_str().unwrap().len() > 60);
        }
    }

    #[test]
    fn chamada_com_imagem_e_erro_de_ferramenta() {
        let d = crate::export::tests::pasta("mcp");
        let png = d.join("m.png").to_str().unwrap().to_string();
        let r = pede(json!({"jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": {"name": "load", "arguments": {"texto": "0102\n0201", "paleta": "#101018,#f0e0c0", "saida": png}}}));
        assert_eq!(r["result"]["isError"], false, "{r}");
        let c = &r["result"]["content"];
        assert!(serde_json::from_str::<Value>(c[0]["text"].as_str().unwrap()).unwrap()["ok"] == json!(true));
        assert_eq!(c[1]["mimeType"], "image/png");
        assert_eq!(&de_base64(c[1]["data"].as_str().unwrap())[..8], b"\x89PNG\r\n\x1a\n");
        for ruim in [json!({"name": "lint", "arguments": {"caminho": "nada.png"}}), json!({"name": "lint"}), json!({"name": "lint", "arguments": {"arquivo": "x"}})] {
            let r = pede(json!({"jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": ruim}));
            assert_eq!(r["result"]["isError"], true);
            assert!(r["result"]["content"][0]["text"].as_str().unwrap().contains("erro"));
        }
        std::fs::remove_dir_all(d).unwrap();
    }
}
