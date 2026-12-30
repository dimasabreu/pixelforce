//! Rampas por elemento (escuro → claro), sempre com variação de matiz.
use pf_core::color::{oklch, oklch_to_rgb, parse_hex, Rgb};
use pf_core::{Palette, Res};

/// As sete primeiras têm efeitos próprios; as outras tingem qualquer efeito (a primeira cor é a da fumaça).
pub const RAMPAS: [(&str, &[&str]); 15] = [
    ("fogo", &["#735e6e", "#ca5349", "#e4813a", "#ecaa44", "#f6d965", "#fbf6e4"]),
    ("arcano", &["#312c53", "#4d7588", "#a5c8a2", "#fbf6e4"]),
    ("gelo", &["#2a3566", "#3d66a8", "#5fa3d3", "#a3daea", "#f4fbff"]),
    ("raio", &["#38246b", "#6a45bd", "#ab8df0", "#f4e48a", "#fffdf2"]),
    ("aura", &["#23503c", "#4c8a3f", "#9cbd42", "#ead85a", "#fdf8d2"]),
    ("fumaca", &["#33374a", "#4e566c", "#727c93", "#9faabb", "#d2d9df"]),
    ("aco", &["#38425a", "#63738d", "#98abbf", "#d0dde6", "#ffffff"]),
    ("fogo_azul", &["#48557a", "#2a55c4", "#3a8cf0", "#6cc4fa", "#b6ecff", "#f8ffff"]),
    ("agua", &["#2b4a78", "#2a6bb8", "#3f9ade", "#73c7ee", "#b5ebf6", "#f6feff"]),
    ("veneno", &["#46564a", "#2f7a3c", "#57b03a", "#98d63f", "#d6f26a", "#f8ffd8"]),
    ("sombra", &["#2c2540", "#43276b", "#6d34a0", "#a24fd0", "#dc8cf0", "#fbe9ff"]),
    ("sagrado", &["#94735a", "#d08a2e", "#f0b93c", "#fadb6c", "#fdf0ae", "#fffdf0"]),
    ("terra", &["#41332f", "#6b4a35", "#96693f", "#c09257", "#e0bf86", "#f8ecce"]),
    ("sangue", &["#3f2030", "#76172c", "#b3233a", "#dc4450", "#f58a80", "#ffe4d8"]),
    ("vento", &["#56747c", "#6f9a9a", "#9cc6b8", "#c6e4d2", "#e6f6ea", "#ffffff"]),
];

/// Rampa de efeito numa cor qualquer: fumaça apagada, corpo saturado e miolo quase branco, com a luz
/// puxando para o amarelo e a sombra para o azul.
pub fn da_cor(c: Rgb) -> Vec<Rgb> {
    let [_, cr, h] = oklch(c);
    let cr = cr.clamp(0.0, 0.2);
    [(0.42, 0.35, -0.30), (0.46, 1.0, -0.16), (0.61, 1.05, -0.04), (0.76, 0.85, 0.10), (0.88, 0.50, 0.18), (0.975, 0.12, 0.22)].map(|(l, k, d)| {
        // Gira pelo lado mais curto até o amarelo (luz) ou o azul (sombra).
        let alvo: f32 = if d < 0.0 { 4.6 } else { 1.8 };
        let falta = (alvo - h + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        oklch_to_rgb(l, cr * k, h + falta.clamp(-1.0, 1.0) * f32::abs(d))
    }).to_vec()
}

/// Nome canônico do elemento, aceitando acento, maiúscula e sinônimos em inglês.
pub fn canonico(elemento: &str) -> Option<&'static str> {
    let e: String = elemento
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect();
    Some(match e.as_str() {
        "fogo" | "fire" | "flame" | "chama" => "fogo",
        "gelo" | "ice" | "frost" => "gelo",
        "agua" | "water" => "agua",
        "raio" | "lightning" | "thunder" | "electric" | "eletrico" | "relampago" => "raio",
        "aura" | "heal" | "cura" | "nature" | "natureza" => "aura",
        "sagrado" | "sagrada" | "holy" | "luz" | "light" | "divino" => "sagrado",
        "veneno" | "poison" | "acido" | "acid" | "toxico" => "veneno",
        "sombra" | "sombrio" | "shadow" | "dark" | "trevas" | "necro" | "void" => "sombra",
        "terra" | "earth" | "pedra" | "rocha" | "rock" => "terra",
        "sangue" | "blood" => "sangue",
        "vento" | "wind" | "ar" | "air" => "vento",
        "fogo_azul" | "blue_fire" | "azul_fogo" => "fogo_azul",
        "arcano" | "arcane" | "magic" | "magia" => "arcano",
        "fumaca" | "smoke" | "dust" | "poeira" => "fumaca",
        "aco" | "steel" | "metal" | "blade" | "lamina" => "aco",
        _ => return None,
    })
}

/// Garante a rampa na paleta. Se já existir uma com esse nome, ela é respeitada
/// (o artista pode ter ajustado), e chamadas repetidas devolvem sempre o mesmo índice.
pub fn garantir(pal: &mut Palette, elemento: &str) -> Res<usize> {
    // Rampa que quem chama já pôs na paleta, com o nome que quis.
    if let Some(k) = pal.ramps.iter().position(|r| r.name == elemento && !r.idx.is_empty()) {
        return Ok(k);
    }
    let nome = canonico(elemento).ok_or_else(|| {
        let lista: Vec<&str> = RAMPAS.iter().map(|r| r.0).collect();
        format!("elemento desconhecido: {elemento} (use {})", lista.join(", "))
    })?;
    if let Some(k) = pal.ramps.iter().position(|r| r.name == nome && !r.idx.is_empty()) {
        return Ok(k);
    }
    let hexes = RAMPAS.iter().find(|r| r.0 == nome).map(|r| r.1).unwrap_or(&[]);
    let cores: Vec<_> = hexes.iter().filter_map(|h| parse_hex(h)).collect();
    Ok(pal.add_ramp(nome, &cores, 0.05))
}
