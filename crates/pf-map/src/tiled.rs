//! Saída `.tmj` do Tiled 1.10, que é também o contrato de quem leva o mapa para um motor: o terreno num atlas com
//! autotile e colisão por polígono, os objetos numa coleção de imagens com pivô e base sólida, e os pontos com nome.
use crate::colisao::Poligono;
use crate::luz::RAIOS;
use crate::montar::Mapa;
use crate::objetos::Arte;
use crate::tiles::{TileInfo, Tileset};
use pf_core::{color::hex, Rect, Rgb, Sprite};
use serde_json::{json, Value};

/// Onde cada canto da máscara (bits 1=NO, 2=NE, 4=SO, 8=SE) fica no `wangid`, que dá a volta a partir do topo.
const CANTOS: [usize; 4] = [7, 1, 5, 3];

/// Arquivo de cada quadro de um objeto: `poco.png` ou, animado, `fogueira_0.png`, `fogueira_1.png`...
pub fn arquivos(a: &Arte) -> Vec<(String, &Sprite)> {
    let nome = |q: usize| if a.quadros.len() == 1 { format!("{}.png", a.nome) } else { format!("{}_{q}.png", a.nome) };
    a.quadros.iter().enumerate().map(|(q, s)| (nome(q), s)).collect()
}

fn prop(nome: &str, tipo: &str, valor: Value) -> Value {
    json!({"name": nome, "type": tipo, "value": valor})
}

/// Cor no formato das propriedades do Tiled.
fn argb(c: Rgb) -> String {
    hex(c).replace('#', "#ff")
}

fn caixa(r: Rect) -> Value {
    json!({"x": r.x0, "y": r.y0, "width": r.w(), "height": r.h()})
}

/// Quatro cantos alinhados viram retângulo, que todo motor lê melhor; o resto é polígono, com os pontos contados do
/// canto do tile.
fn forma(p: &Poligono) -> Value {
    let r = p.iter().fold(Rect { x0: i32::MAX, y0: i32::MAX, x1: 0, y1: 0 }, |r, q| r.union(&Rect { x0: q.0, y0: q.1, x1: q.0, y1: q.1 }));
    if p.len() == 4 && p.iter().all(|q| (q.0 == r.x0 || q.0 == r.x1) && (q.1 == r.y0 || q.1 == r.y1)) {
        return caixa(r);
    }
    json!({"x": 0, "y": 0, "width": 0, "height": 0, "polygon": p.iter().map(|q| json!({"x": q.0, "y": q.1})).collect::<Vec<_>>()})
}

/// Grupo de colisão de um tile ou de uma imagem.
fn colisao(formas: Vec<Value>) -> Value {
    let formas: Vec<Value> = formas.into_iter().enumerate().map(|(i, mut f)| {
        for (k, v) in [("id", json!(i + 1)), ("name", json!("")), ("type", json!("")), ("rotation", json!(0)), ("visible", json!(true))] {
            f[k] = v;
        }
        f
    }).collect();
    json!({"type": "objectgroup", "name": "", "draworder": "index", "opacity": 1, "visible": true, "x": 0, "y": 0, "objects": formas})
}

fn animacao(id: usize, quadros: usize, ms: u32) -> Value {
    (0..quadros).map(|q| json!({"tileid": id + q, "duration": ms})).collect()
}

fn terreno(id: usize, i: &TileInfo) -> Value {
    let mut v = json!({"id": id, "type": i.terreno, "properties": [
        prop("mascara", "int", json!(i.mascara.map_or(-1, i32::from))), prop("nome", "string", json!(i.nome)), prop("solido", "bool", json!(!i.colisao.is_empty())),
    ]});
    if i.peso != 1.0 {
        v["probability"] = json!(i.peso);
    }
    if i.quadros > 1 {
        v["animation"] = animacao(id, i.quadros, i.ms);
    }
    if !i.colisao.is_empty() {
        v["objectgroup"] = colisao(i.colisao.iter().map(forma).collect());
    }
    v
}

/// Um pincel por terreno com autotile: quem abre o mapa pinta o chão sem escolher tile à mão.
fn pinceis(t: &Tileset) -> Vec<Value> {
    // As peças de encaixe e os quadros seguintes de uma animação não são escolha do pincel.
    let serve = |i: &TileInfo| i.mascara.is_some_and(|m| m > 0) && !i.recorte && i.quadros > 0;
    let mut nomes: Vec<&str> = vec![];
    for i in t.tiles.iter().filter(|i| serve(i)) {
        if !nomes.contains(&i.terreno.as_str()) {
            nomes.push(&i.terreno);
        }
    }
    nomes.into_iter().map(|n| {
        let l: Vec<(usize, u8)> = t.tiles.iter().enumerate().filter(|(_, i)| i.terreno == n && serve(i)).map(|(id, i)| (id, i.mascara.unwrap_or(0))).collect();
        let cheio = l.iter().find(|x| x.1 == 15).map_or(l[0].0, |x| x.0);
        let tiles: Vec<Value> = l.iter().map(|&(id, m)| {
            let mut w = [0u8; 8];
            (0..4).for_each(|c| w[CANTOS[c]] = m >> c & 1);
            json!({"tileid": id, "wangid": w})
        }).collect();
        // A cor do pincel no editor é a que mais aparece no miolo do terreno.
        let (x, y) = t.origem(cheio);
        let mut conta = [0usize; 256];
        (0..(t.tile * t.tile) as i32).for_each(|k| conta[t.atlas.get(x + k % t.tile as i32, y + k / t.tile as i32) as usize] += 1);
        let cor = (1..256).max_by_key(|&c| (conta[c], 256 - c)).unwrap_or(1);
        json!({"name": n, "type": "corner", "tile": cheio, "wangtiles": tiles,
            "colors": [{"name": n, "color": hex(t.palette.rgb(cor as u8)), "probability": 1, "tile": cheio}]})
    }).collect()
}

/// O mapa inteiro. `atlas` e `pasta` são os caminhos da imagem do terreno e da pasta de objetos, contados do `.tmj`.
pub fn tiled(m: &Mapa, atlas: &str, pasta: &str) -> Value {
    let t = &m.tileset;
    let (tl, primeiro) = (t.tile, t.tiles.len() + 1);
    // Coleção: um tile por objeto; os quadros seguintes de um animado vêm logo depois dele.
    let (mut colecao, mut ids) = (vec![], vec![]);
    for a in &m.artes {
        ids.push(colecao.len());
        for (q, (arq, s)) in arquivos(a).into_iter().enumerate() {
            let id = colecao.len();
            let mut v = json!({"id": id, "type": if q == 0 { "objeto" } else { "quadro" }, "image": format!("{pasta}/{arq}"), "imagewidth": s.w, "imageheight": s.h, "properties": [
                prop("nome", "string", json!(a.nome)), prop("pivo_x", "int", json!(a.pivo.0)), prop("pivo_y", "int", json!(a.pivo.1)), prop("solido", "bool", json!(!a.base.is_empty())),
            ]});
            if q == 0 && a.quadros.len() > 1 {
                v["animation"] = animacao(id, a.quadros.len(), a.ms);
            }
            if q == 0 && !a.base.is_empty() {
                v["objectgroup"] = colisao(a.base.iter().map(|r| caixa(*r)).collect());
            }
            colecao.push(v);
        }
    }
    let maior = |f: &dyn Fn(&Sprite) -> usize| m.artes.iter().map(|a| f(&a.quadros[0])).max().unwrap_or(0);

    let (w, h) = (m.planta.w, m.planta.h);
    let mut camadas: Vec<Value> = m.camadas.iter().map(|c| json!({"name": c.nome, "type": "tilelayer", "width": w, "height": h, "data": c.tiles})).collect();
    // Na ordem do pivô, de trás para a frente: `draworder` "index" desenha assim mesmo.
    let postos = m.objetos.iter().map(|o| {
        let (a, c) = (&m.artes[o.arte], m.canto(o));
        let s = &a.quadros[0];
        json!({"name": a.nome, "type": "", "gid": primeiro + ids[o.arte], "x": c.0, "y": c.1 + s.h as i32, "width": s.w, "height": s.h})
    });
    let pontos = m.modelo.pontos.iter().map(|p| json!({"name": p.nome, "type": "ponto", "point": true, "x": p.x * tl as f32, "y": p.y * tl as f32, "width": 0, "height": 0}));
    let mut prox = 0;
    let mut numera = |l: Vec<Value>| -> Vec<Value> {
        l.into_iter().map(|mut v| { prox += 1; v["id"] = json!(prox); v["rotation"] = json!(0); v["visible"] = json!(true); v }).collect()
    };
    let (postos, pontos) = (numera(postos.collect()), numera(pontos.collect()));
    camadas.push(json!({"name": "objetos", "type": "objectgroup", "draworder": "index", "objects": postos}));
    let luzes = m.clima.as_ref().map_or(vec![], |c| {
        // O Tiled multiplica a camada pela cor, como o motor faz com o ambiente.
        camadas.iter_mut().for_each(|l| l["tintcolor"] = json!(hex(c.ambiente)));
        numera(c.luzes.iter().map(|l| json!({"name": "luz", "type": "luz", "ellipse": true, "x": l.x - l.rx, "y": l.y - l.ry, "width": 2 * l.rx, "height": 2 * l.ry})).collect())
    });
    if let Some(c) = &m.clima {
        camadas.push(json!({"name": "luzes", "type": "objectgroup", "draworder": "topdown", "objects": luzes, "color": hex(c.luz), "properties": [
            prop("cor", "color", json!(argb(c.luz))),
            // Fração do raio e quanto da luz chega ali, de fora para dentro.
            prop("degraus", "string", json!(RAIOS.iter().zip(c.degraus).map(|(r, k)| format!("{r}:{k}")).collect::<Vec<_>>().join(","))),
        ]}));
    }
    camadas.push(json!({"name": "pontos", "type": "objectgroup", "draworder": "topdown", "objects": pontos}));
    for (i, c) in camadas.iter_mut().enumerate() {
        for (k, v) in [("id", json!(i + 1)), ("x", json!(0)), ("y", json!(0)), ("opacity", json!(1)), ("visible", json!(true))] {
            c[k] = v;
        }
    }
    let mut v = json!({
        "type": "map", "version": "1.10", "tiledversion": "1.10.2", "orientation": "orthogonal", "renderorder": "right-down", "infinite": false, "compressionlevel": -1,
        "width": w, "height": h, "tilewidth": tl, "tileheight": tl, "nextlayerid": camadas.len() + 1, "nextobjectid": m.objetos.len() + m.modelo.pontos.len() + 1,
        "layers": camadas,
        "tilesets": [
            {"firstgid": 1, "name": "terreno", "image": atlas, "imagewidth": t.atlas.w, "imageheight": t.atlas.h, "tilewidth": tl, "tileheight": tl, "tilecount": t.tiles.len(), "columns": t.colunas,
                "margin": 0, "spacing": 0, "tiles": t.tiles.iter().enumerate().filter(|(_, i)| i.terreno != "vazio").map(|(id, i)| terreno(id, i)).collect::<Vec<_>>(), "wangsets": pinceis(t)},
            {"firstgid": primeiro, "name": "objetos", "tilewidth": maior(&|s| s.w), "tileheight": maior(&|s| s.h), "tilecount": colecao.len(), "columns": 0, "margin": 0, "spacing": 0,
                "grid": {"orientation": "orthogonal", "width": 1, "height": 1}, "tiles": colecao},
        ]
    });
    if let Some(c) = &m.clima {
        v["nextobjectid"] = json!(m.objetos.len() + m.modelo.pontos.len() + c.luzes.len() + 1);
        v["properties"] = json!([prop("ambiente", "color", json!(argb(c.ambiente))), prop("hora", "string", json!(m.modelo.hora))]);
    }
    v
}
