//! Núcleo do PixelForce: sprite indexado, paleta com rampas, cor, dithering e arquivos.

pub mod color;
pub mod dither;
pub mod io;
pub mod palette;
pub mod reduz;
pub mod sprite;

pub use color::Rgb;
pub use dither::Dither;
pub use io::{Res, Rgba};
pub use palette::{Palette, Ramp};
pub use reduz::reduzir;
pub use sprite::{Anim, AnimEvent, Frame, Rect, Sprite, N4, N8};
