//! Mapas vistos de cima (compostos sozinhos ou descritos em texto, com autotile, objetos, colisão, veredito e `.tmj`) e
//! paisagens em camadas, pixel a pixel.
mod arte;
mod biomas;
mod cena;
mod colisao;
mod compor;
mod conferir;
mod cores;
mod frase;
mod luz;
mod marcos;
mod modelo;
mod montar;
mod nomes;
mod objetos;
mod palco;
mod tiled;
mod tiles;

pub use cena::{padrao, paisagem, pecas, temas, CamadaCena, Cena, CenaOpt, ARVORES, PISADA};
pub use compor::{automatico, elementos, lista, serve_de, Escolha, Pedido};
pub use conferir::{refazer, Pronto};
pub use frase::{ler_frase_de_mapa, ler_frase_de_paisagem, FraseMapa};
pub use luz::{degrau, Clima, Luz, RAIOS};
pub use marcos::MARCOS;
pub use modelo::{bioma, letras, Modelo, Posto, Solo, EXEMPLO};
pub use montar::{altura_para, receita, tile_para, Mapa, LACO_MS, TILE, TILES};
pub use objetos::{familias, soltos, Arte};
pub use palco::{Gente, Palco};
pub use tiled::{arquivos, tiled};
pub use tiles::{TileInfo, Tileset};

/// Biomas do catálogo, com a descrição.
pub fn biomas() -> Vec<(&'static str, &'static str)> {
    biomas::RECEITAS.iter().map(|r| (r.nome, r.desc)).collect()
}
