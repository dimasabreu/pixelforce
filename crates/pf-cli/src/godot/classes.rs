//! O que cada classe da Godot 4.3 aceita. As propriedades fixas vêm da referência de classes
//! (`classes_4_3.txt`); as que a engine monta na hora (`theme_override_*`, `0:0/0/...`) seguem
//! os métodos `_set` do código da 4.3-stable.

use std::collections::HashMap;
use std::sync::OnceLock;

pub struct Classe {
    pai: &'static str,
    props: HashMap<&'static str, &'static str>,
    tema: HashMap<&'static str, Vec<&'static str>>,
    sinais: Vec<&'static str>,
}

pub fn classes() -> &'static HashMap<&'static str, Classe> {
    static T: OnceLock<HashMap<&'static str, Classe>> = OnceLock::new();
    T.get_or_init(|| {
        include_str!("classes_4_3.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
            .map(|l| {
                let mut partes = l.split(' ');
                let (nome, pai) = partes.next().unwrap_or("").split_once('<').unwrap_or(("", ""));
                let mut c = Classe { pai, props: HashMap::new(), tema: HashMap::new(), sinais: vec![] };
                for p in partes {
                    if let Some(s) = p.strip_prefix('!') {
                        c.sinais = s.split(',').collect();
                    } else if let Some((k, v)) = p.strip_prefix('~').and_then(|s| s.split_once(':')) {
                        c.tema.insert(k, v.split(',').collect());
                    } else if let Some((k, v)) = p.split_once(':') {
                        c.props.insert(k, v);
                    }
                }
                (nome, c)
            })
            .collect()
    })
}

pub fn conhece(classe: &str) -> bool {
    classes().contains_key(classe)
}

/// A classe e os seus ancestrais conhecidos.
fn linhagem(classe: &str) -> impl Iterator<Item = &'static Classe> {
    let mut atual = classes().get(classe);
    std::iter::from_fn(move || {
        let c = atual?;
        atual = classes().get(c.pai);
        Some(c)
    })
}

pub fn herda(classe: &str, de: &str) -> bool {
    classe == de || linhagem(classe).any(|c| c.pai == de)
}

pub fn tem_sinal(classe: &str, sinal: &str) -> bool {
    linhagem(classe).any(|c| c.sinais.contains(&sinal))
}

/// `tipo` é o da referência: style, color, constant, font, font_size ou icon.
pub fn tem_item_de_tema(classe: &str, tipo: &str, item: &str) -> bool {
    linhagem(classe).any(|c| c.tema.get(tipo).is_some_and(|v| v.contains(&item)))
}

/// Seção do tema → (tipo na referência, tipo do valor).
pub fn secao_de_tema(s: &str) -> Option<(&'static str, &'static str)> {
    Some(match s {
        "icons" => ("icon", "Texture2D"),
        "styles" => ("style", "StyleBox"),
        "fonts" => ("font", "Font"),
        "font_sizes" => ("font_size", "int"),
        "colors" => ("color", "Color"),
        "constants" => ("constant", "int"),
        _ => return None,
    })
}

#[derive(Debug, PartialEq)]
pub enum Achado {
    Tipo(&'static str),
    /// A classe é conhecida e não tem essa propriedade.
    NaoExiste,
    /// Fora da tabela: não dá para afirmar nada.
    SemTabela,
}

/// Número no fim de `prefixo_N`.
pub fn indice(s: &str, prefixo: &str) -> Option<usize> {
    s.strip_prefix(prefixo)?.parse().ok()
}

/// `x:y` de um tile do atlas.
pub fn coord(s: &str) -> Option<(i32, i32)> {
    let (x, y) = s.split_once(':')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

const VIZINHOS: &[&str] = &[
    "right_side",
    "right_corner",
    "bottom_right_side",
    "bottom_right_corner",
    "bottom_side",
    "bottom_corner",
    "bottom_left_side",
    "bottom_left_corner",
    "left_side",
    "left_corner",
    "top_left_side",
    "top_left_corner",
    "top_side",
    "top_corner",
    "top_right_side",
    "top_right_corner",
];

fn dinamica(classe: &str, prop: &str) -> Option<Achado> {
    use Achado::*;
    let p: Vec<&str> = prop.splitn(3, '/').collect();
    if p[0] == "metadata" && p.len() == 2 {
        return Some(Tipo("Variant"));
    }
    if prop == "script" {
        return Some(Tipo("Script"));
    }
    if herda(classe, "Control") {
        if matches!(prop, "layout_mode" | "anchors_preset") {
            return Some(Tipo("int"));
        }
        if let Some(s) = p[0].strip_prefix("theme_override_") {
            let (tipo, valor) = secao_de_tema(s)?;
            return Some(if p.len() == 2 && tem_item_de_tema(classe, tipo, p[1]) { Tipo(valor) } else { NaoExiste });
        }
    }
    match classe {
        "SpriteFrames" if prop == "animations" => Some(Tipo("Array")),
        "Theme" if p.len() == 2 && p[1] == "base_type" => Some(Tipo("StringName")),
        "Theme" if p.len() == 3 => Some(secao_de_tema(p[1]).map_or(NaoExiste, |s| Tipo(s.1))),
        "TileSet" if p.len() == 2 && p[0] == "sources" => Some(p[1].parse::<u32>().map_or(NaoExiste, |_| Tipo("TileSetSource"))),
        "TileSet" if p.len() >= 2 => Some(tileset(&p)),
        "TileSet" if indice(p[0], "pattern_").is_some() => Some(SemTabela),
        "TileSetAtlasSource" if coord(p[0]).is_some() => Some(tile(&p)),
        "TileSetScenesCollectionSource" if p[0] == "scenes" => Some(SemTabela),
        "FontFile" if p[0] == "cache" || p[0] == "data" || p[0] == "fallbacks" || p[0].contains("_support_override") => Some(SemTabela),
        "Animation" if p[0] == "tracks" && p.len() == 3 && p[1].parse::<u32>().is_ok() => Some(match p[2] {
            "type" => Tipo("String"),
            "imported" | "enabled" | "loop_wrap" => Tipo("bool"),
            "interp" => Tipo("int"),
            "path" => Tipo("NodePath"),
            // Dicionário nas trilhas de valor e de chamada; lista de números nas de posição 3D.
            "keys" => Tipo("Variant"),
            "compressed_track" | "use_blend" => SemTabela,
            _ => NaoExiste,
        }),
        "AnimationLibrary" if prop == "_data" => Some(Tipo("Dictionary")),
        "AnimationPlayer" if prop == "libraries" => Some(Tipo("Dictionary")),
        "AnimationPlayer" | "Animation" | "AnimationLibrary" => {
            linhagem(classe).any(|c| c.props.contains_key(prop)).then_some(()).map_or(Some(SemTabela), |_| None)
        }
        _ => None,
    }
}

fn tileset(p: &[&str]) -> Achado {
    use Achado::*;
    let camada = |pre: &str| indice(p[0], pre).is_some() && p.len() == 2;
    if camada("physics_layer_") {
        return match p[1] {
            "collision_layer" | "collision_mask" => Tipo("int"),
            "physics_material" => Tipo("PhysicsMaterial"),
            _ => NaoExiste,
        };
    }
    if camada("occlusion_layer_") {
        return match p[1] {
            "light_mask" => Tipo("int"),
            "sdf_collision" => Tipo("bool"),
            _ => NaoExiste,
        };
    }
    if camada("navigation_layer_") && p[1] == "layers" {
        return Tipo("int");
    }
    if camada("custom_data_layer_") {
        return match p[1] {
            "name" => Tipo("String"),
            "type" => Tipo("int"),
            _ => NaoExiste,
        };
    }
    if indice(p[0], "terrain_set_").is_some() {
        return match (p[1], p.get(2)) {
            ("mode", None) => Tipo("int"),
            (t, Some(&"name")) if indice(t, "terrain_").is_some() => Tipo("String"),
            (t, Some(&"color")) if indice(t, "terrain_").is_some() => Tipo("Color"),
            _ => NaoExiste,
        };
    }
    if p[0] == "tile_proxies" && matches!(p[1], "source_level" | "coords_level" | "alternative_level") {
        return Tipo("Array");
    }
    NaoExiste
}

/// Propriedades de um tile do atlas: `x:y/...`.
fn tile(p: &[&str]) -> Achado {
    use Achado::*;
    let Some(&a) = p.get(1) else { return NaoExiste };
    match (a, p.get(2)) {
        ("size_in_atlas" | "animation_separation", None) => return Tipo("Vector2i"),
        ("next_alternative_id" | "animation_columns" | "animation_mode" | "animation_frames_count", None) => return Tipo("int"),
        ("animation_speed", None) => return Tipo("float"),
        (f, Some(&"duration")) if indice(f, "animation_frame_").is_some() => return Tipo("float"),
        _ => {}
    }
    if a.parse::<u32>().is_err() {
        return NaoExiste;
    }
    let Some(resto) = p.get(2) else { return Tipo("int") };
    if let Some(&t) = classes().get("TileData").and_then(|c| c.props.get(resto)) {
        return Tipo(t);
    }
    let q: Vec<&str> = resto.splitn(3, '/').collect();
    if indice(q[0], "physics_layer_").is_some() {
        return match (q.get(1).copied().unwrap_or(""), q.get(2)) {
            ("linear_velocity", None) => Tipo("Vector2"),
            ("angular_velocity", None) => Tipo("float"),
            ("polygons_count", None) => Tipo("int"),
            (g, Some(&"points")) if indice(g, "polygon_").is_some() => Tipo("PackedVector2Array"),
            (g, Some(&"one_way")) if indice(g, "polygon_").is_some() => Tipo("bool"),
            (g, Some(&"one_way_margin")) if indice(g, "polygon_").is_some() => Tipo("float"),
            _ => NaoExiste,
        };
    }
    match (q[0], q.get(1)) {
        ("terrains_peering_bit", Some(v)) if VIZINHOS.contains(v) => Tipo("int"),
        (c, Some(&"polygon")) if indice(c, "occlusion_layer_").is_some() => Tipo("OccluderPolygon2D"),
        (c, Some(&"polygon")) if indice(c, "navigation_layer_").is_some() => Tipo("NavigationPolygon"),
        (c, None) if indice(c, "custom_data_").is_some() => Tipo("Variant"),
        _ => NaoExiste,
    }
}

pub fn propriedade(classe: &str, prop: &str) -> Achado {
    if let Some(a) = dinamica(classe, prop) {
        return a;
    }
    if !conhece(classe) {
        return Achado::SemTabela;
    }
    match linhagem(classe).find_map(|c| c.props.get(prop)) {
        Some(t) => Achado::Tipo(t),
        None => Achado::NaoExiste,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Achado::*;

    #[test]
    fn tabela_responde_por_heranca_e_por_padrao() {
        assert!(classes().len() > 90 && herda("Button", "Control") && !herda("Node2D", "Control"));
        assert!(tem_sinal("Button", "pressed") && tem_sinal("Button", "tree_entered") && !tem_sinal("Button", "clicado"));
        for (c, p, a) in [
            ("AnimatedSprite2D", "texture_filter", Tipo("int")),
            ("AnimatedSprite2D", "sprite_frame", NaoExiste),
            ("Button", "theme_override_styles/hover", Tipo("StyleBox")),
            ("Button", "theme_override_styles/hovar", NaoExiste),
            ("Label", "layout_mode", Tipo("int")),
            ("Node2D", "layout_mode", NaoExiste),
            ("Theme", "Button/colors/font_color", Tipo("Color")),
            ("Theme", "Botao/base_type", Tipo("StringName")),
            ("TileSet", "physics_layer_0/collision_layer", Tipo("int")),
            ("TileSet", "terrain_set_0/terrain_1/name", Tipo("String")),
            ("TileSetAtlasSource", "3:1/0", Tipo("int")),
            ("TileSetAtlasSource", "3:1/0/physics_layer_0/polygon_0/points", Tipo("PackedVector2Array")),
            ("TileSetAtlasSource", "3:1/0/terrains_peering_bit/top_side", Tipo("int")),
            ("TileSetAtlasSource", "3:1/animation_frame_2/duration", Tipo("float")),
            ("TileSetAtlasSource", "3:1/0/z_index", Tipo("int")),
            ("TileSetAtlasSource", "3:1/0/zindex", NaoExiste),
            ("CPUParticles2D", "amount", SemTabela),
        ] {
            assert_eq!(propriedade(c, p), a, "{c}.{p}");
        }
    }
}
