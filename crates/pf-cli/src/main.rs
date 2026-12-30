//! `pixelforce`: ferramenta de pixel art de ponta a ponta, pensada para ser operada por IAs.
//! Saída padrão: um único objeto JSON por comando. Mensagens para pessoas vão no stderr.

mod args;
mod bicho;
mod cmd;
mod criar;
mod demo;
mod export;
mod foto;
mod gallery;
mod geradores;
mod godot;
mod guide;
mod item;
mod lint;
mod mapa;
mod mcp;
mod modelo3d;
mod pixels;
mod ui;
mod vitrine;

use serde_json::{json, Value};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut argv: Vec<String> = std::env::args().skip(1).collect();
    // --previa vale para qualquer comando: grava a imagem que o MCP devolveria à IA.
    let previa = argv.iter().position(|a| a == "--previa").filter(|&i| i + 1 < argv.len()).map(|i| argv.drain(i..i + 2).nth(1).unwrap_or_default());
    let pede_ajuda = argv.iter().any(|a| matches!(a.as_str(), "--help" | "-h" | "--ajuda"));
    match argv.first().map(|s| s.as_str()) {
        Some("mcp") if !pede_ajuda => return mcp::servir(),
        None | Some("ajuda" | "help" | "--help" | "--ajuda" | "-h") => {
            if let Some(c) = argv.get(1).and_then(|c| args::achar(c)) {
                eprint!("{}", c.ajuda());
                println!("{}", export::formatar(&json!({"ok": true, "uso": c.uso(), "parametros": c.esquema()})));
                return ExitCode::SUCCESS;
            }
            eprint!("{}", args::ajuda_geral());
            let l: Vec<Value> = args::COMANDOS.iter().map(|c| json!({"nome": c.nome, "resumo": c.resumo, "uso": c.uso()})).collect();
            println!("{}", export::formatar(&json!({"ok": true, "comandos": l})));
            return ExitCode::SUCCESS;
        }
        Some(c) if pede_ajuda => {
            let Some(c) = args::achar(c) else {
                eprint!("{}", args::ajuda_geral());
                return ExitCode::SUCCESS;
            };
            eprint!("{}", c.ajuda());
            println!("{}", export::formatar(&json!({"ok": true, "uso": c.uso(), "parametros": c.esquema()})));
            return ExitCode::SUCCESS;
        }
        _ => {}
    }
    let r = args::parse(&argv).and_then(|(c, p)| {
        eprintln!("{}: {}", c.nome, c.resumo);
        cmd::protegido(|| cmd::executar(c.nome, &p))
    });
    let v = match r {
        Ok((mut v, png)) => {
            if let Some(f) = previa {
                match png.ok_or_else(|| "este comando não gera imagem".to_string()).and_then(|b| export::gravar(f.as_ref(), &b)) {
                    Ok(()) => v["imagem_previa"] = json!(f),
                    Err(e) => eprintln!("--previa: {e}"),
                }
            }
            v
        }
        Err(e) => {
            eprintln!("erro: {e}");
            json!({"ok": false, "erro": e})
        }
    };
    println!("{}", export::formatar(&v));
    if v["ok"] == json!(true) { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
