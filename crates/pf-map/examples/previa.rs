//! Prévia rápida de um mapa descrito: `previa <modelo.json> <saida.png> [ampliação]`. Mostra o que falta consertar.
use pf_core::io;

fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [modelo, saida, resto @ ..] = &a[..] else { return Err("uso: previa <modelo.json> <saida.png> [ampliação]".into()) };
    let k = resto.first().map_or(Ok(1), |k| k.parse()).map_err(|_| "a ampliação é um número inteiro")?;
    let p = pf_map::refazer(&pf_map::Modelo::ler(&std::fs::read_to_string(modelo).map_err(|e| format!("{modelo}: {e}"))?)?)?;
    p.conserto().iter().for_each(|c| println!("{c}"));
    io::save_preview(saida, &p.img, &p.mapa.tileset.palette, k, None)
}
