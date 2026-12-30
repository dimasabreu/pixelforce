use pf_core::{Palette, Rect, Sprite};
use pf_map::*;
use rayon::prelude::*;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

fn dentro_da_paleta(s: &Sprite, p: &Palette) {
    assert!(s.px.iter().all(|&v| (v as usize) < p.colors.len()), "indice fora da paleta");
    for r in &p.ramps {
        assert!(r.idx.iter().all(|&i| i != 0 && (i as usize) < p.colors.len()), "rampa {} invalida", r.name);
    }
}

fn dif(a: &Sprite, b: &Sprite) -> usize {
    a.px.iter().zip(&b.px).filter(|(x, y)| x != y).count()
}

fn pedido(bioma: &'static str, w: usize, h: usize, tile: usize, semente: u32) -> Pedido {
    Pedido { bioma, tile, w, h, semente, ..Default::default() }
}

/// Mapa automático, que tem de sair aprovado.
fn aprovado(p: &Pedido) -> Pronto {
    let q = automatico(p).unwrap_or_else(|e| panic!("{p:?}: {e}"));
    assert!(q.conserto().is_empty(), "{p:?}: {:?}", q.conserto());
    q
}

fn nomes() -> Vec<&'static str> {
    biomas().iter().map(|b| b.0).collect()
}

fn arquivo(m: &Mapa) -> Value {
    tiled(m, "atlas.png", "objetos")
}

/// Valor de uma propriedade do Tiled.
fn prop<'a>(v: &'a Value, nome: &str) -> &'a Value {
    v["properties"].as_array().unwrap().iter().find(|p| p["name"] == nome).map(|p| &p["value"]).unwrap_or_else(|| panic!("sem propriedade {nome}"))
}

fn lista<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v[k].as_array().map_or(&[], |x| x.as_slice())
}

fn num(v: &Value) -> f32 {
    v.as_f64().unwrap() as f32
}

#[test]
fn mapa_deterministico_por_semente() {
    nomes().par_iter().for_each(|b| {
        let o = pedido(b, 24, 18, 16, 7);
        let (q1, q2, q3) = (aprovado(&o), aprovado(&o), aprovado(&Pedido { semente: 8, ..o.clone() }));
        assert!(q1.mapa.tileset.atlas == q2.mapa.tileset.atlas && q1.img == q2.img, "{b}: mesma semente, outro desenho");
        assert!(q1.mapa.modelo.texto() == q2.mapa.modelo.texto() && arquivo(&q1.mapa) == arquivo(&q2.mapa), "{b}: mesma semente, outro arquivo");
        assert!(q1.mapa.modelo.desenho != q3.mapa.modelo.desenho, "{b}: semente nao muda o mapa");
    });
    assert!(bioma("nao_existe").is_err());
}

#[test]
fn cores_dentro_da_paleta_e_mapa_sem_buraco() {
    nomes().par_iter().for_each(|b| {
        let q = aprovado(&pedido(b, 44, 30, 16, 7));
        let pal = &q.mapa.tileset.palette;
        assert!(pal.len() <= 64, "{b}: {} cores", pal.len());
        dentro_da_paleta(&q.mapa.tileset.atlas, pal);
        for k in 0..4 {
            let s = q.mapa.quadro(k * 220);
            dentro_da_paleta(&s, pal);
            assert_eq!(s.count_opaque(), s.w * s.h, "{b}: pixel vazio no mapa");
        }
    });
}

#[test]
fn todas_as_16_mascaras_em_todos_os_terrenos() {
    for (b, terrenos) in [("campo", &["terra", "grama", "grama_alta", "pedra", "plato"][..]), ("masmorra", &["piso", "tapete", "parede"][..])] {
        let q = aprovado(&pedido(b, 24, 18, 32, 7));
        for ter in terrenos {
            let ms: HashSet<u8> = q.mapa.tileset.tiles.iter().filter(|i| i.terreno == *ter).filter_map(|i| i.mascara).collect();
            assert!((0..16).all(|m| ms.contains(&m)), "{b}: {ter} so tem {ms:?}");
        }
    }
}

/// Dois tiles vizinhos com os mesmos cantos em comum não podem abrir degrau na emenda, nem na arte nem na colisão.
#[test]
fn bordas_do_autotile_encaixam() {
    let q = aprovado(&pedido("campo", 24, 18, 32, 7));
    let t = &q.mapa.tileset;
    let tl = t.tile as i32;
    for ter in ["terra", "grama", "pedra", "grama_alta"] {
        let ids: Vec<(usize, u8)> = t.tiles.iter().enumerate().filter(|(_, i)| i.terreno == ter && !i.nome.contains('#') && !i.recorte).filter_map(|(k, i)| Some((k, i.mascara?))).collect();
        assert!(ids.len() >= 15, "{ter}: {} tiles", ids.len());
        for &(a, ma) in &ids {
            for &(b, mb) in &ids {
                // b à direita de a: cantos NE/SE de a = NO/SO de b.
                if (ma >> 1 & 1, ma >> 3 & 1) != (mb & 1, mb >> 2 & 1) {
                    continue;
                }
                let (pa, pb) = (t.origem(a), t.origem(b));
                let ruins = (0..tl).filter(|&y| t.atlas.opaque(pa.0 + tl - 1, pa.1 + y) != t.atlas.opaque(pb.0, pb.1 + y)).count();
                assert!(ruins <= 4, "{ter} {ma:04b}|{mb:04b}: {ruins} px fora");
            }
        }
    }
}

/// O `.tmj` é contrato: atlas de terreno com pincéis, coleção de objetos com pivô e base, camadas e pontos.
#[test]
fn tiled_com_ids_validos() {
    nomes().par_iter().for_each(|b| {
        let q = aprovado(&pedido(b, 44, 30, 16, 7));
        let v = arquivo(&q.mapa);
        assert!(v["version"] == "1.10" && v["orientation"] == "orthogonal" && v["infinite"] == false);
        let (ts, ob) = (&v["tilesets"][0], &v["tilesets"][1]);
        let n = ts["tilecount"].as_u64().unwrap();
        assert_eq!(ts["imagewidth"].as_u64().unwrap(), ts["columns"].as_u64().unwrap() * ts["tilewidth"].as_u64().unwrap());
        assert!(n <= ts["columns"].as_u64().unwrap() * ts["imageheight"].as_u64().unwrap() / ts["tileheight"].as_u64().unwrap());

        // Terreno: tipo, máscara e colisão em cada tile; a água se mexe.
        let mut mascara = HashMap::new();
        let mut animados = 0;
        for t in lista(ts, "tiles") {
            let id = t["id"].as_u64().unwrap();
            assert!(id < n && !t["type"].as_str().unwrap().is_empty() && !prop(t, "nome").as_str().unwrap().is_empty());
            mascara.insert(id, prop(t, "mascara").as_i64().unwrap());
            let formas = lista(&t["objectgroup"], "objects");
            assert_eq!(prop(t, "solido").as_bool().unwrap(), !formas.is_empty(), "{b}: tile {id}");
            for f in formas {
                let dentro = |x: f32, y: f32| (0.0..=16.0).contains(&x) && (0.0..=16.0).contains(&y);
                let (x, y) = (num(&f["x"]), num(&f["y"]));
                assert!(dentro(x, y) && dentro(x + num(&f["width"]), y + num(&f["height"])), "{b}: colisao fora do tile {id}");
                assert!(lista(f, "polygon").iter().all(|p| dentro(x + num(&p["x"]), y + num(&p["y"]))), "{b}: poligono fora do tile {id}");
            }
            for q in lista(t, "animation") {
                assert!(q["tileid"].as_u64().unwrap() < n && q["duration"].as_u64().unwrap() > 0);
                animados += 1;
            }
        }
        assert!(*b == "vila" || animados > 0, "{b}: agua parada");

        // Pincel de terreno: os quatro cantos, na volta do Tiled a partir do topo, iguais à máscara do tile.
        let pinceis = lista(ts, "wangsets");
        assert!(pinceis.len() >= 3, "{b}: {} pinceis", pinceis.len());
        for w in pinceis {
            assert!(w["type"] == "corner" && lista(w, "colors").len() == 1);
            for t in lista(w, "wangtiles") {
                let g: Vec<i64> = lista(t, "wangid").iter().map(|x| x.as_i64().unwrap()).collect();
                assert!(g.len() == 8 && g.iter().step_by(2).all(|&x| x == 0));
                assert_eq!(g[7] + g[1] * 2 + g[5] * 4 + g[3] * 8, mascara[&t["tileid"].as_u64().unwrap()], "{b}: pincel {}", w["name"]);
            }
        }

        // Coleção: uma imagem por quadro, com a base dentro dela. O pivô do que pende da parede é o pé da parede, abaixo da imagem.
        let primeiro = ob["firstgid"].as_u64().unwrap();
        assert!(primeiro == n + 1 && ob["columns"] == 0 && ob.get("image").is_none());
        let arqs: HashSet<String> = q.mapa.artes.iter().flat_map(|a| arquivos(a).into_iter().map(|x| format!("objetos/{}", x.0))).collect();
        let colecao = lista(ob, "tiles");
        assert_eq!(colecao.len() as u64, ob["tilecount"].as_u64().unwrap());
        for t in colecao {
            assert!(arqs.contains(t["image"].as_str().unwrap()), "{b}: {} sem arquivo", t["image"]);
            let (w, h) = (num(&t["imagewidth"]), num(&t["imageheight"]));
            assert!((0.0..=w).contains(&num(prop(t, "pivo_x"))) && (0.0..=h + 16.0).contains(&num(prop(t, "pivo_y"))), "{b}: pivo fora de {}", t["image"]);
            for r in lista(&t["objectgroup"], "objects") {
                assert!(num(&r["width"]) > 0.0 && num(&r["x"]) + num(&r["width"]) <= w && num(&r["y"]) + num(&r["height"]) <= h, "{b}: base fora de {}", t["image"]);
            }
            for q in lista(t, "animation") {
                assert!(q["tileid"].as_u64().unwrap() < colecao.len() as u64 && q["duration"].as_u64().unwrap() > 0);
            }
        }

        // Camadas: gid certo em cada uma, e objeto apoiado pela base.
        let mut ids = HashSet::new();
        let camadas = lista(&v, "layers");
        assert!(camadas[camadas.len() - 2]["name"] == "objetos" && camadas[camadas.len() - 1]["name"] == "pontos");
        for l in camadas {
            if let Some(d) = l["data"].as_array() {
                assert_eq!(d.len(), 44 * 30);
                assert!(d.iter().all(|g| g.as_u64().unwrap() <= n));
            }
            for o in lista(l, "objects") {
                assert!(ids.insert(o["id"].as_u64().unwrap()), "id repetido");
                let Some(g) = o.get("gid") else {
                    assert!(l["name"] == "pontos" && o["point"] == true);
                    continue;
                };
                let t = &colecao[(g.as_u64().unwrap() - primeiro) as usize];
                assert!(t["type"] == "objeto" && *prop(t, "nome") == o["name"] && t["imagewidth"] == o["width"] && t["imageheight"] == o["height"]);
            }
        }
        assert!(v["nextobjectid"].as_u64().unwrap() > ids.iter().copied().max().unwrap_or(0));
        for (o, p) in lista(&camadas[camadas.len() - 2], "objects").iter().zip(&q.mapa.objetos) {
            let c = q.mapa.canto(p);
            assert!(num(&o["x"]) == c.0 as f32 && num(&o["y"]) == (c.1 + q.mapa.artes[p.arte].quadros[0].h as i32) as f32, "{b}: {} fora do lugar", o["name"]);
        }
    });
}

#[test]
fn objetos_do_mapa_tem_arte() {
    nomes().par_iter().for_each(|b| {
        let q = aprovado(&pedido(b, 44, 30, 16, 7));
        assert!(q.mapa.objetos.len() > 30, "{b}: so {} objetos", q.mapa.objetos.len());
        for o in &q.mapa.objetos {
            let a = &q.mapa.artes[o.arte];
            assert!(a.quadros[0].count_opaque() > 20, "{b}: {} vazio", a.nome);
        }
    });
}

/// Todo o catálogo, nos dois tamanhos obrigatórios: justo, com pivô na base, e desenhado no tamanho em que sai.
#[test]
fn catalogo_inteiro_desenhado_no_tamanho_certo() {
    let folha = |t| soltos("campo", t, "tudo").unwrap().1;
    let (pequeno, grande) = (folha(16), folha(32));
    assert!(pequeno.len() == grande.len() && grande.len() >= familias().iter().map(|f| f.1).sum::<usize>());
    for (a, g) in pequeno.iter().zip(&grande) {
        for (x, t) in [(a, 16), (g, 32)] {
            let (w, h) = (x.quadros[0].w as i32, x.quadros[0].h as i32);
            assert!(x.quadros.iter().all(|q| (q.w as i32, q.h as i32) == (w, h)), "{}@{t}: quadros de tamanhos diferentes", x.nome);
            assert!((0..=w).contains(&x.pivo.0) && (h / 3..=h + t).contains(&x.pivo.1), "{}@{t}: pivo {:?} em {w}x{h}", x.nome, x.pivo);
            assert!(x.base.iter().all(|r| r.x0 >= 0 && r.y0 >= 0 && r.x1 <= w && r.y1 <= h && r.w() > 0 && r.h() > 0), "{}@{t}: base fora", x.nome);
            // O laço de tudo o que se mexe fecha em 880 ms: o GIF do mapa não dá salto.
            assert!(x.quadros.len() == 1 || 880 % (x.ms * x.quadros.len() as u32) == 0, "{}@{t}: {} x {} ms", x.nome, x.quadros.len(), x.ms);
        }
        // Pixel dobrado: blocos de 2×2 iguais por toda a arte denunciam desenho pequeno ampliado.
        let s = &g.quadros[0];
        let blocos = |dx: i32, dy: i32| {
            let v: Vec<bool> = (0..(s.h as i32 - dy) / 2).flat_map(|y| (0..(s.w as i32 - dx) / 2).map(move |x| (x * 2 + dx, y * 2 + dy))).filter(|p| s.opaque(p.0, p.1)).map(|(x, y)| [(1, 0), (0, 1), (1, 1)].iter().all(|d| s.get(x + d.0, y + d.1) == s.get(x, y))).collect();
            v.iter().filter(|b| **b).count() as f32 / v.len().max(1) as f32
        };
        let maior = [(0, 0), (1, 0), (0, 1), (1, 1)].iter().map(|d| blocos(d.0, d.1)).fold(0.0, f32::max);
        assert!(maior < 0.97, "{}: arte ampliada ({maior:.2})", g.nome);
    }
    // Proporção com o personagem de 80 px: árvore adulta é maior que ele e a porta o deixa passar.
    let alto = |n: &str| grande.iter().find(|a| a.nome == n).map(|a| a.pivo.1).unwrap();
    assert!(alto("carvalho_a") > 110 && alto("pinheiro_a") > 110 && alto("casa_a") > 150 && alto("bau") < 50);
    // E com o de 110 px, o padrão, no tile 48.
    let folha = folha(48);
    let alto = |n: &str| folha.iter().find(|a| a.nome == n).map(|a| a.pivo.1).unwrap();
    assert!(alto("carvalho_a") > 151 && alto("pinheiro_a") > 151 && alto("casa_a") > 206 && alto("bau") < 69);
}

/// Colisão como um motor a leria: só do `.tmj`, em pixels.
struct Mundo {
    w: i32,
    h: i32,
    t: i32,
    solido: Vec<bool>,
    pontos: Vec<(String, f32, f32)>,
}
impl Mundo {
    fn ler(v: &Value) -> Mundo {
        let t = v["tilewidth"].as_i64().unwrap() as i32;
        let (cols, lins) = (v["width"].as_i64().unwrap() as i32, v["height"].as_i64().unwrap() as i32);
        let mut m = Mundo { w: cols * t, h: lins * t, t, solido: vec![false; (cols * t * lins * t) as usize], pontos: vec![] };
        // Forma de colisão de cada gid: os vértices, contados do canto do tile ou da imagem.
        let mut formas: HashMap<u64, Vec<Vec<(f32, f32)>>> = HashMap::new();
        for ts in lista(v, "tilesets") {
            for q in lista(ts, "tiles") {
                let f = lista(&q["objectgroup"], "objects").iter().map(|o| {
                    let (x, y, w, h) = (num(&o["x"]), num(&o["y"]), num(&o["width"]), num(&o["height"]));
                    let p = lista(o, "polygon");
                    if p.is_empty() { vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)] } else { p.iter().map(|p| (x + num(&p["x"]), y + num(&p["y"]))).collect() }
                });
                formas.insert(ts["firstgid"].as_u64().unwrap() + q["id"].as_u64().unwrap(), f.collect());
            }
        }
        for l in lista(v, "layers") {
            for (i, g) in lista(l, "data").iter().enumerate().filter(|x| x.1.as_u64() != Some(0)) {
                let (x, y) = (i as i32 % cols * t, i as i32 / cols * t);
                formas.get(&g.as_u64().unwrap()).into_iter().flatten().for_each(|f| m.pinta(f, x as f32, y as f32));
            }
            for o in lista(l, "objects") {
                let (x, y) = (num(&o["x"]), num(&o["y"]));
                match o["gid"].as_u64() {
                    Some(g) => formas.get(&g).into_iter().flatten().for_each(|f| m.pinta(f, x, y - num(&o["height"]))),
                    None => m.pontos.push((o["name"].as_str().unwrap().into(), x, y)),
                }
            }
        }
        m
    }
    fn pinta(&mut self, p: &[(f32, f32)], dx: f32, dy: f32) {
        let lim = |f: fn(&(f32, f32)) -> f32| p.iter().map(f).fold((f32::MAX, f32::MIN), |a, v| (a.0.min(v), a.1.max(v)));
        let ((x0, x1), (y0, y1)) = (lim(|q| q.0), lim(|q| q.1));
        for y in ((y0 + dy) as i32).max(0)..((y1 + dy).ceil() as i32).min(self.h) {
            for x in ((x0 + dx) as i32).max(0)..((x1 + dx).ceil() as i32).min(self.w) {
                let (a, b) = (x as f32 + 0.5 - dx, y as f32 + 0.5 - dy);
                let cruza = (0..p.len()).filter(|&i| { let (u, v) = (p[i], p[(i + 1) % p.len()]); (u.1 > b) != (v.1 > b) && a < u.0 + (b - u.1) / (v.1 - u.1) * (v.0 - u.0) }).count();
                if cruza % 2 == 1 {
                    self.solido[(y * self.w + x) as usize] = true;
                }
            }
        }
    }
    fn solido(&self, x: f32, y: f32) -> bool {
        self.solido[(y * self.t as f32) as usize * self.w as usize + (x * self.t as f32) as usize]
    }
    /// Pontos com nome aonde um pé de 0,6 tile chega saindo da entrada.
    fn alcanca(&self) -> HashSet<String> {
        let pe = (self.t as f32 * 0.6).round() as i32;
        let cabe = |x: i32, y: i32| x >= 0 && y >= 0 && x + pe <= self.w && y + pe <= self.h && (0..pe).all(|k| [(x + k, y), (x + k, y + pe - 1), (x, y + k), (x + pe - 1, y + k)].iter().all(|p| !self.solido[(p.1 * self.w + p.0) as usize]));
        let e = self.pontos.iter().find(|p| p.0 == "entrada").unwrap();
        let ini = (0..self.t * self.t * 4).map(|i| (e.1 as i32 - self.t - pe / 2 + i % (self.t * 2), e.2 as i32 - self.t - pe / 2 + i / (self.t * 2))).filter(|p| cabe(p.0, p.1)).min_by_key(|p| (p.0 + pe / 2 - e.1 as i32).abs() + (p.1 + pe / 2 - e.2 as i32).abs());
        let mut visto = vec![false; self.solido.len()];
        let mut fila: Vec<(i32, i32)> = ini.into_iter().collect();
        let mut chegou = HashSet::new();
        while let Some((x, y)) = fila.pop() {
            if !cabe(x, y) || std::mem::replace(&mut visto[(y * self.w + x) as usize], true) {
                continue;
            }
            let perto = |p: &&(String, f32, f32)| (p.1 - (x + pe / 2) as f32).hypot(p.2 - (y + pe / 2) as f32) < self.t as f32 * 1.1;
            chegou.extend(self.pontos.iter().filter(perto).map(|p| p.0.clone()));
            fila.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
        }
        chegou
    }
}

/// Quem só tem o arquivo anda no mapa: da entrada à saída e a cada ponto, pela colisão que saiu no `.tmj`.
#[test]
fn da_para_andar_so_com_o_arquivo() {
    nomes().par_iter().for_each(|b| {
        for semente in [3, 11] {
            let q = aprovado(&pedido(b, 40, 28, 16, semente));
            let m = Mundo::ler(&arquivo(&q.mapa));
            let chegou = m.alcanca();
            assert!(m.pontos.len() >= 3 && ["entrada", "saida"].iter().all(|n| m.pontos.iter().any(|p| p.0 == *n)), "{b}: pontos {:?}", m.pontos);
            for p in &m.pontos {
                assert!(chegou.contains(&p.0), "{b} semente {semente}: '{}' fora de alcance", p.0);
            }
            assert_eq!(m.pontos.iter().map(|p| &p.0).collect::<HashSet<_>>().len(), m.pontos.len(), "{b}: ponto com nome repetido");
        }
    });
}

/// Ponte passa por cima da água sem bloquear, nas duas direções; do lado dela a água segura, e a margem é da terra.
#[test]
fn ponte_passa_e_agua_segura() {
    let deitada = Modelo::ler(EXEMPLO).unwrap();
    // O mesmo rio atravessado de norte a sul: desenho transposto.
    let mut em_pe = Modelo { objetos: vec![], legenda: Default::default(), ..deitada.clone() };
    let limpo: Vec<Vec<char>> = em_pe.desenho.iter().map(|l| l.chars().map(|c| if matches!(c, '~' | '=' | ':') { c } else { '.' }).collect()).collect();
    em_pe.desenho = (0..26).map(|x| (0..14).map(|y| limpo[y][x]).collect()).collect();
    em_pe.pontos = deitada.pontos.iter().filter(|p| p.nome != "bau").map(|p| Posto { nome: p.nome.clone(), x: p.y, y: p.x }).collect();
    for (nome, m, troca) in [("deitada", deitada, false), ("em pe", em_pe, true)] {
        let q = refazer(&m).unwrap();
        assert!(q.conserto().is_empty(), "{nome}: {:?}", q.conserto());
        let w = Mundo::ler(&arquivo(&q.mapa));
        let s = |x: f32, y: f32| if troca { w.solido(y, x) } else { w.solido(x, y) };
        // Rio nas colunas 10 a 13 da linha 10; ponte nas linhas 8 e 9.
        assert!((0..30).all(|k| !s(8.0 + k as f32 * 0.25, 8.6)), "{nome}: ponte bloqueada");
        assert!(s(11.5, 11.4) && s(12.0, 6.2), "{nome}: agua passavel");
        assert!(!s(8.4, 10.6) && !s(14.6, 10.6), "{nome}: margem bloqueada");
    }
}

/// O modelo de exemplo, estragado.
fn estragado(f: &dyn Fn(&mut Modelo)) -> (Modelo, Pronto) {
    // As posições dos casos foram escolhidas no tile 32.
    let mut m = Modelo { tile: 32, ..Modelo::ler(EXEMPLO).unwrap() };
    f(&mut m);
    let q = refazer(&m).unwrap();
    (m, q)
}
fn letra(m: &mut Modelo, x: usize, y: usize, c: char) {
    let mut l: Vec<char> = m.desenho[y].chars().collect();
    l[x] = c;
    m.desenho[y] = l.into_iter().collect();
}
fn poe(m: &mut Modelo, nome: &str, x: f32, y: f32) {
    m.objetos.push(Posto { nome: nome.into(), x, y });
}

/// O veredito reprova de verdade: cada estrago é apontado com o lugar e a saída.
#[test]
fn estrago_provocado_e_apontado() {
    let (_, q) = estragado(&|_| {});
    assert!(q.conserto().is_empty(), "exemplo: {:?}", q.conserto());
    // Cerca fechada em volta da fogueira.
    let cerca = |m: &mut Modelo| (2..8).flat_map(|x| [(x, 10), (x, 13)]).chain((10..14).flat_map(|y| [(2, y), (7, y)])).for_each(|(x, y)| letra(m, x, y, 'f'));
    type Estrago<'a> = (&'a str, &'a dyn Fn(&mut Modelo), &'a [&'a str]);
    let casos: &[Estrago] = &[
        ("trilha", &|m| (m.objetos[3].x, m.objetos[3].y) = (6.0, 8.5), &["objetos[3] 'fogueira' em (6, 8.5)", "em cima da trilha", "mude para"]),
        ("ponte", &|m| poe(m, "barril", 12.0, 8.5), &["objetos[4] 'barril'", "em cima da ponte"]),
        ("escada", &|m| poe(m, "caixote", 3.5, 4.4), &["em cima da escada"]),
        ("agua", &|m| poe(m, "barril", 13.5, 4.0), &["dentro da água", "mude para"]),
        ("barranco", &|m| poe(m, "pedra_grande", 6.5, 4.6), &["dentro do barranco"]),
        ("fora", &|m| poe(m, "bau", 30.0, 5.0), &["fora do mapa"]),
        ("dentro de outro", &|m| poe(m, "bau", 19.5, 8.4), &["está dentro de objetos[2] 'poco'"]),
        ("planta da agua", &|m| poe(m, "junco", 20.0, 12.0), &["planta da água"]),
        ("tocha ao ar livre", &|m| poe(m, "tocha", 20.0, 12.0), &["encostado numa parede"]),
        ("repetido", &|m| { poe(m, "carvalho_a", 18.0, 12.4); poe(m, "carvalho_a", 19.0, 12.6) }, &["repete a mesma arte colada", "'carvalho_b'"]),
        ("tapado", &|m| poe(m, "carvalho_a", 6.5, 3.3), &["tapa objetos[0] 'bau'", "mude para"]),
        ("casa na beira de baixo", &|m| poe(m, "casa", 20.0, 13.9), &["objetos[4] 'casa'", "porta sem chão na frente", "mude para"]),
        ("passagem fechada", &|m| poe(m, "pedra_grande", 3.6, 3.0), &["fecha a passagem até", "mude para"]),
        ("rio sem ponte", &|m| m.desenho.iter_mut().for_each(|l| *l = l.replace('=', "~")), &["o ponto 'saida'", "a água separa", "ponte de '='"]),
        ("ponte furada", &|m| letra(m, 11, 8, '~'), &["ponte das linhas 8 a 9", "retângulo cheio"]),
        ("ponte curta", &|m| { letra(m, 14, 8, '~'); letra(m, 14, 9, '~') }, &["não chega em terra firme"]),
        ("escada curta", &|m| { letra(m, 3, 5, '|'); letra(m, 4, 5, '|') }, &["escada na linha 4, coluna 3", "2 linhas"]),
        ("plato sem escada", &|m| for y in 4..6 { letra(m, 3, y, '|'); letra(m, 4, y, '|') }, &["o ponto 'bau'", "o barranco separa", "'/' nas linhas 4 e 5, colunas 6 e 7"]),
        ("plato com a escada onde o conserto mandou", &|m| for y in 4..6 { for (x, c) in [(3, '|'), (4, '|'), (6, '/'), (7, '/')] { letra(m, x, y, c) } }, &[]),
        ("cercado", &|m| cerca(m), &["'fogueira'", "a cerca fecha", "'f' da linha 10, coluna 4 por 'p'"]),
        ("cercado, com o conserto", &|m| { cerca(m); letra(m, 4, 10, 'p') }, &[]),
        ("sem entrada", &|m| { m.pontos.remove(0); }, &["falta o ponto 'entrada'"]),
        ("entrada na agua", &|m| (m.pontos[0].x, m.pontos[0].y) = (13.0, 2.0), &["'entrada'", "não tem chão livre"]),
    ];
    for (nome, f, diz) in casos {
        let (mut m, q) = estragado(f);
        let c = q.conserto();
        assert!(c.iter().any(|t| diz.iter().all(|d| t.contains(d))) || diz.is_empty() && c.is_empty(), "{nome}: queria {diz:?}, veio {c:?}");
        // Quando o conserto dá o lugar novo, obedecer basta.
        if let [(i, Some((x, y)))] = q.defeitos.iter().filter_map(|d| d.mexer).collect::<Vec<_>>()[..] {
            (m.objetos[i].x, m.objetos[i].y) = (x, y);
            let c = refazer(&m).unwrap().conserto();
            assert!(c.is_empty(), "{nome}: obedeci ao conserto e veio {c:?}");
        }
    }
}

/// O arquivo gravado refaz o mapa: mesmos pixels e mesmo `.tmj`, em qualquer bioma.
#[test]
fn modelo_gravado_refaz_o_mesmo_mapa() {
    nomes().par_iter().for_each(|b| {
        let q = aprovado(&pedido(b, 36, 24, 16, 5));
        let t = q.mapa.modelo.texto();
        let r = refazer(&Modelo::ler(&t).unwrap()).unwrap();
        assert!(r.conserto().is_empty() && r.img == q.img && arquivo(&r.mapa) == arquivo(&q.mapa), "{b}: refeito saiu diferente");
        assert!(r.mapa.modelo.texto() == t, "{b}: texto mudou na volta");
        // Uma letra por tile, linhas iguais, e uma mudança à mão aparece.
        assert!(q.mapa.modelo.desenho.len() == 24 && q.mapa.modelo.desenho.iter().all(|l| l.chars().count() == 36));
        let mut m = q.mapa.modelo.clone();
        m.objetos.pop();
        assert!(refazer(&m).unwrap().img != q.img, "{b}: tirar um objeto nao mudou nada");
    });
}

/// A hora é um banho sobre o mesmo mapa: tiles, objetos e letras são os do dia, e só perto de quem está aceso clareia.
#[test]
fn hora_banha_o_mesmo_mapa_e_acende_as_luzes() {
    let casos: Vec<(&'static str, &str)> = nomes().into_iter().flat_map(|b| ["noite", "entardecer", "amanhecer"].map(|h| (b, h))).collect();
    casos.par_iter().for_each(|&(b, hora)| {
        let dia = pedido(b, 36, 24, 16, 5);
        let (d, q) = (aprovado(&dia), aprovado(&Pedido { hora: hora.into(), ..dia }));
        assert!(d.mapa.clima.is_none() && !d.mapa.modelo.texto().contains("\"hora\""), "{b}: dia com banho");
        assert!(q.mapa.modelo.desenho == d.mapa.modelo.desenho && q.mapa.modelo.objetos == d.mapa.modelo.objetos, "{b} {hora}: a hora mudou o mapa");
        assert!(q.mapa.tileset.atlas == d.mapa.tileset.atlas && q.mapa.tileset.palette.colors == d.mapa.tileset.palette.colors, "{b} {hora}: a hora mudou os tiles");
        let (c, pal) = (q.mapa.clima.as_ref().unwrap(), q.mapa.paleta());
        assert!(pal.len() <= 255, "{b} {hora}: {} cores", pal.len());
        (0..4).for_each(|k| dentro_da_paleta(&q.mapa.quadro(k * 220), pal));
        // Refeito do texto, sai igual.
        let r = refazer(&Modelo::ler(&q.mapa.modelo.texto()).unwrap()).unwrap();
        assert!(r.img == q.img && arquivo(&r.mapa) == arquivo(&q.mapa), "{b} {hora}: refeito saiu diferente");
        // De noite, longe do fogo todo pixel escurece; no centro de cada luz, clareia mais que a cor banhada.
        let soma = |p: &Palette, i: u8| p.rgb(i).iter().map(|&v| v as u32).sum::<u32>();
        let w = q.img.w as i32;
        let perto = |x: i32, y: i32| c.luzes.iter().map(|l| degrau(x - l.x, y - l.y, l.rx as f32, l.ry as f32)).max().unwrap_or(0);
        for i in 0..q.img.px.len() as i32 {
            let (x, y) = (i % w, i / w);
            let (de, para) = (d.img.get(x, y), q.img.get(x, y));
            let nivel = perto(x, y) as usize;
            assert_eq!(para as usize, de as usize + nivel * d.mapa.paleta().len(), "{b} {hora}: ({x}, {y})");
            assert!(hora != "noite" || nivel > 0 || soma(pal, para) <= soma(d.mapa.paleta(), de), "{b}: ({x}, {y}) mais claro de noite");
        }
        // O arquivo leva o banho e as mesmas luzes.
        let v = arquivo(&q.mapa);
        let cor = format!("#{:02x}{:02x}{:02x}", c.ambiente[0], c.ambiente[1], c.ambiente[2]);
        assert_eq!((prop(&v, "hora"), prop(&v, "ambiente").as_str().unwrap().len()), (&Value::from(hora), 9));
        let camadas = lista(&v, "layers");
        assert!(camadas.iter().filter(|c| c["type"] == "tilelayer").all(|c| c["tintcolor"] == cor.as_str()), "{b} {hora}: camada sem banho");
        let luzes = camadas.iter().find(|c| c["name"] == "luzes").map_or(0, |c| lista(c, "objects").len());
        assert_eq!(luzes, c.luzes.len(), "{b} {hora}");
    });
    // Quem tem fogo acende: a vila tem lampião ou janela, a masmorra tem tocha.
    for b in ["vila", "masmorra"] {
        let q = aprovado(&Pedido { hora: "noite".into(), ..pedido(b, 36, 24, 16, 5) });
        assert!(!q.mapa.clima.unwrap().luzes.is_empty(), "{b} apagada");
    }
    assert!(refazer(&Modelo { hora: "meia_noite".into(), ..Modelo::ler(EXEMPLO).unwrap() }).is_err());
}

/// "sem acampamento" tira também a fogueira que o mapa pequeno acende para não ficar vazio.
#[test]
fn sem_acampamento_nao_sobra_fogueira() {
    let casos: Vec<(&'static str, u32)> = nomes().into_iter().filter(|b| !receita(b).masmorra).flat_map(|b| (1..=8).map(move |s| (b, s))).collect();
    casos.par_iter().for_each(|&(b, s)| {
        let q = aprovado(&Pedido { sem: vec!["acampamento"], ..pedido(b, 24, 18, 16, s) });
        assert!(!q.mapa.modelo.objetos.iter().any(|o| o.nome.starts_with("fogueira")), "{b} {s}");
    });
}

#[test]
fn erro_no_modelo_diz_onde() {
    let ler = |t: &str| Modelo::ler(t).and_then(|m| refazer(&m).map(|_| ())).err().unwrap_or_default();
    let casos: &[(String, &[&str])] = &[
        (EXEMPLO.replace("...::......~~~~", "...::..x...~~~~"), &["linha 6, coluna 7", "letra 'x'", "legenda"]),
        (EXEMPLO.replace("\"carvalho\"", "\"carvaio\""), &["legenda 'C'", "carvaio", "Quis dizer 'carvalho'"]),
        (EXEMPLO.replace("\"fogueira\"", "\"foguera\""), &["objetos[3]", "Quis dizer 'fogueira'"]),
        (EXEMPLO.replace("\"tile\": 48", "\"tile\": 20"), &["tile 20", "16, 24, 32 ou 48"]),
        (EXEMPLO.replace("\"campo\"", "\"camo\""), &["bioma desconhecido: 'camo'", "Quis dizer 'campo'"]),
        (EXEMPLO.replace("\"semente\"", "\"semete\""), &["linha 4", "campo desconhecido 'semete'", "semente"]),
        (EXEMPLO.replace("\"x\": 6.5, \"y\": 2.5", "\"x\": \"6\", \"y\": 2.5"), &["linha 23, coluna 28", "aqui vai um número"]),
        (EXEMPLO.replace("\"tile\": 48,", "\"tile\": 48"), &["linha 4", "vírgula"]),
        ("{\"bioma\": \"campo\"}".into(), &["não tem 'desenho'"]),
        ("{\"bioma\": \"campo\", \"desenho\": [\"....\"]}".into(), &["4×1", "de 8 a 200"]),
        (EXEMPLO.replace(".........~~~~.............", ".pppp....~~~~............."), &["linha 11, coluna 1", "portão de 4"]),
    ];
    for (t, diz) in casos {
        let e = ler(t);
        assert!(diz.iter().all(|d| e.contains(d)), "queria {diz:?}, veio: {e}");
    }
    // Linha curta não é erro: completa e avisa.
    let q = refazer(&Modelo::ler(&EXEMPLO.replace("..........~~~~....####....", "..........~~~~....####")).unwrap()).unwrap();
    assert!(q.mapa.planta.avisos.iter().any(|a| a.contains("10 (22)")), "{:?}", q.mapa.planta.avisos);
}

/// O pedido manda: cada elemento entra quando é pedido, e o que está em `sem` não aparece.
#[test]
fn com_e_sem_mandam_no_mapa() {
    let pede = |b: &'static str, com: &str, sem: &str| {
        let r = receita(b);
        Pedido { com: (!com.is_empty()).then(|| pf_map::lista(com, r).unwrap().elementos), sem: pf_map::lista(sem, r).unwrap().elementos, ..pedido(b, 44, 30, 16, 4) }
    };
    let todos: Vec<(&'static str, &'static str)> = elementos(false).iter().map(|e| ("campo", e.0)).chain(elementos(true).iter().map(|e| ("masmorra", e.0))).collect();
    todos.par_iter().for_each(|(b, n)| {
        let q = aprovado(&pede(b, n, ""));
        assert!(q.elementos.iter().any(|e| e == n), "{b}: pedi {n} e veio {:?}", q.elementos);
    });
    let tem = |q: &Pronto, c: char| q.mapa.modelo.desenho.iter().any(|l| l.contains(c));
    // Ponte sozinha traz o rio que ela atravessa.
    let q = aprovado(&pede("floresta", "ponte", ""));
    assert!(tem(&q, '=') && tem(&q, '~') && !tem(&q, '^'));
    for semente in 1..5 {
        let q = aprovado(&Pedido { semente, ..pede("floresta", "", "rio, lago, platô") });
        assert!(!tem(&q, '~') && !tem(&q, '=') && !tem(&q, '^') && !tem(&q, '/'), "sem rio, lago e plato: {:?}", q.elementos);
    }
    let e = pf_map::lista("rio, ponti", receita("campo")).unwrap_err();
    assert!(e.contains("'ponti'") && e.contains("Quis dizer 'ponte'"), "{e}");
    // O que não cabe não some calado: reprova e diz o tamanho que serve.
    let q = automatico(&Pedido { w: 18, h: 14, ..pede("campo", "rio,ponte,plato,praca,acampamento,ruinas,casas", "") }).unwrap();
    let c = q.conserto().join(" ");
    assert!(c.contains("não coube em 18×14") && c.contains("largura"), "{c}");
}

/// Qualquer semente, qualquer tamanho e qualquer tile saem aprovados, com alguma coisa para ver.
#[test]
fn qualquer_semente_sai_aprovada() {
    let mut v: Vec<Pedido> = vec![];
    for b in nomes() {
        v.extend((1..=6).map(|s| pedido(b, 44, 30, 16, s)));
        v.extend((1..=6).map(|s| pedido(b, 24, 18, 16, s)));
        v.extend(TILES.map(|t| pedido(b, 20, 14, t, 3)));
        v.extend([(12, 40), (64, 12), (9, 9)].map(|(w, h)| pedido(b, w, h, 16, 2)));
        v.push(pedido(b, 90, 60, 16, 2));
    }
    // O maior mapa aceito: conta quadrática nos objetos aparece aqui como bateria lenta.
    v.push(pedido("floresta", 200, 200, 16, 3));
    v.par_iter().for_each(|p| {
        let q = aprovado(p);
        let (s, t) = (&q.img, p.tile);
        assert!(s.w == p.w * t && s.h == p.h * t && s.count_opaque() == s.w * s.h, "{p:?}: imagem {}x{}", s.w, s.h);
        assert!(p.w * p.h < 1300 || q.elementos.len() >= 2, "{p:?}: so {:?}", q.elementos);
    });
    let e = automatico(&pedido("masmorra", 8, 8, 16, 1)).err().unwrap_or_default();
    assert!(e.contains("pelo menos 9×9"), "{e}");
}

#[test]
fn paisagem_deterministica_na_paleta_e_em_loop() {
    for (tema, _) in temas() {
        for hora in ["amanhecer", "dia", "entardecer", "noite"] {
            let o = CenaOpt { tema: tema.into(), hora: hora.into(), ..Default::default() };
            let c = paisagem(&o).unwrap();
            assert!(c.palette.len() <= 48, "{tema}/{hora}: {} cores", c.palette.len());
            assert_eq!(c.anim.frames.len(), 8);
            for f in &c.anim.frames {
                dentro_da_paleta(&f.sprite, &c.palette);
                assert_eq!(f.sprite.count_opaque(), 384 * 216, "{tema}/{hora}: buraco na cena");
            }
            // Loop: o salto do último para o primeiro quadro é do tamanho dos outros.
            let fs = &c.anim.frames;
            let d: Vec<usize> = (0..8).map(|i| dif(&fs[i].sprite, &fs[(i + 1) % 8].sprite)).collect();
            let maior = d[..7].iter().max().unwrap();
            assert!(d[0] > 0 && d[7] as f32 <= *maior as f32 * 1.25, "{tema}/{hora}: salto no loop {d:?}");
            // Camadas: a de trás é cheia, as da frente têm recorte; parallax cresce.
            assert!(c.camadas.windows(2).all(|w| w[0].parallax < w[1].parallax));
            for k in &c.camadas[1..] {
                assert!(k.quadros.iter().all(|s| s.count_opaque() > 0 && s.count_opaque() < 384 * 216), "{tema}/{hora}: {}", k.nome);
            }
        }
        let o = CenaOpt { tema: tema.into(), quadros: 2, ..Default::default() };
        assert_eq!(paisagem(&o).unwrap().anim, paisagem(&o).unwrap().anim);
    }
    assert!(paisagem(&CenaOpt { tema: "x".into(), ..Default::default() }).is_err());
    assert!(paisagem(&CenaOpt { hora: "x".into(), ..Default::default() }).is_err());
}

/// Repetida lado a lado, nenhuma camada mostra onde uma cópia acaba e a outra começa.
#[test]
fn camadas_da_paisagem_emendam() {
    for (tema, _) in temas() {
        // Na semente de referência nenhuma camada andou: a emenda do desenho cai na borda da imagem.
        for arvore in ["", "pinheiro", "seca"] {
            let arvore = if matches!(tema, "montanha" | "ruinas") { arvore } else { "" };
            let c = paisagem(&CenaOpt { tema: tema.into(), quadros: 1, arvore: arvore.into(), ..Default::default() }).unwrap();
            for k in &c.camadas {
                let s = &k.quadros[0];
                let w = s.w as i32;
                // Quanto o contorno e a cor mudam de uma coluna para a seguinte.
                let muda = |x: i32| (0..s.h as i32).filter(|&y| s.get(x, y) != s.get((x + 1) % w, y)).count();
                let mut l: Vec<usize> = (0..w - 1).map(muda).collect();
                l.sort_unstable();
                let (emenda, teto) = (muda(w - 1), l[l.len() * 98 / 100] + 6);
                assert!(emenda <= teto, "{tema} {arvore} {}: {emenda} na emenda, {teto} no resto", k.nome);
            }
        }
    }
}

/// Outra semente é outra composição; marco, árvore e peças trocam o que se vê.
#[test]
fn paisagem_muda_com_o_pedido() {
    let o = |seed: u32, marco: &str, arvore: &str, sem: &[&str]| CenaOpt { quadros: 1, seed, marco: marco.into(), arvore: arvore.into(), sem: sem.iter().map(|x| x.to_string()).collect(), ..Default::default() };
    let q = |o: &CenaOpt| {
        let c = paisagem(o).unwrap();
        let p = &c.palette;
        c.anim.frames[0].sprite.px.iter().map(|&i| p.colors[i as usize]).collect::<Vec<_>>()
    };
    let (a, tudo) = (q(&o(7, "", "", &[])), 384 * 216);
    let difere = |b: &[pf_core::Rgb]| a.iter().zip(b).filter(|(x, y)| x != y).count() * 100 / tudo;
    for s in [1, 2, 3] {
        assert!(difere(&q(&o(s, "", "", &[]))) > 45, "semente {s}: {}%", difere(&q(&o(s, "", "", &[]))));
    }
    for (m, _) in MARCOS.iter().filter(|m| m.0 != "castelo") {
        assert!(difere(&q(&o(7, m, "", &[]))) >= 2, "{m}");
    }
    for (v, _) in ARVORES.iter().filter(|v| v.0 != "pinheiro") {
        assert!(difere(&q(&o(7, "", v, &[]))) >= 5, "{v}");
    }
    for (tema, _) in temas() {
        for x in pecas(tema) {
            paisagem(&CenaOpt { tema: tema.into(), quadros: 1, sem: vec![x.to_string()], ..Default::default() }).unwrap_or_else(|e| panic!("{tema} sem {x}: {e}"));
        }
        let tudo_fora = CenaOpt { tema: tema.into(), quadros: 1, marco: "nenhum".into(), sem: pecas(tema).iter().map(|x| x.to_string()).collect(), ..Default::default() };
        assert_eq!(paisagem(&tudo_fora).unwrap().anim.frames[0].sprite.count_opaque(), 384 * 216, "{tema}");
    }
    let e = paisagem(&o(7, "", "", &["pagode"])).err().unwrap();
    assert!(e.contains("marco nenhum") && e.contains("passaros"), "{e}");
    assert!(paisagem(&CenaOpt { tema: "costa".into(), arvore: "pinheiro".into(), ..Default::default() }).is_err());
}

/// O chão firme cobre a base inteira, com a beira em nível, e a vista fica sem buraco em cima dele.
#[test]
fn chao_firme_da_paisagem_e_em_nivel() {
    let o = |tema: &str, h: usize, chao: usize| CenaOpt { h, chao, quadros: 1, tema: tema.into(), ..Default::default() };
    for (tema, _) in temas() {
        for (h, chao) in [(216, 44), (96, 20), (360, 180)] {
            let c = paisagem(&o(tema, h, chao)).unwrap();
            let k = c.camadas.last().unwrap();
            assert_eq!((k.nome.as_str(), c.pisa), ("chao", Some((h - chao + PISADA) as i32)), "{tema}");
            let (s, y0) = (&k.quadros[0], (h - chao) as i32);
            // A beira oscila até 2 px; só o mato passa dela.
            for x in 0..s.w as i32 {
                assert!((y0 + 2..h as i32).all(|y| s.opaque(x, y)) && (0..y0 - 12).all(|y| !s.opaque(x, y)), "{tema} {h}: coluna {x}");
            }
            let altas = (0..s.w as i32).filter(|&x| s.opaque(x, y0 - 3)).count();
            assert!(altas * 3 < s.w, "{tema} {h}: beira tapada em {altas} colunas");
            assert_eq!(c.anim.frames[0].sprite.count_opaque(), 384 * h, "{tema} {h}");
            let muda = |x: i32| (0..h as i32).filter(|&y| s.get(x, y) != s.get((x + 1) % s.w as i32, y)).count();
            let mut l: Vec<usize> = (0..s.w as i32 - 1).map(muda).collect();
            l.sort_unstable();
            assert!(muda(s.w as i32 - 1) <= l[l.len() * 98 / 100] + 6, "{tema} {h}: emenda");
        }
        assert!(paisagem(&o(tema, 216, 0)).unwrap().pisa.is_none());
    }
    assert!(paisagem(&o("costa", 216, 10)).is_err() && paisagem(&o("costa", 216, 109)).is_err());
}

/// Em todo bioma há onde pôr um herói e outro alguém à vista: em chão a que se chega, separados e dentro da tela.
#[test]
fn palco_acha_lugar_em_todo_bioma() {
    for (b, _) in biomas() {
        let q = automatico(&Pedido { hora: "noite".into(), ..pedido(b, 44, 30, 32, 7) }).unwrap();
        let m = &q.mapa;
        // A interface cobre a faixa de baixo e o canto de cima.
        let tapado = |r: Rect| r.y1 > 300 || (r.x0 < 220 && r.y0 < 90);
        let corpos = [(34, 78), (44, 50)];
        let p = m.palco(&corpos, (640, 360), false, &tapado).unwrap_or_else(|| panic!("{b}: ninguém coube"));
        assert_eq!(p.pes.len(), 2, "{b}");
        for (c, pe) in corpos.iter().zip(&p.pes) {
            let r = Rect { x0: pe.0 - c.0 / 2 - p.canto.0, y0: pe.1 - c.1 - p.canto.1, x1: pe.0 + c.0 / 2 - p.canto.0, y1: pe.1 + 3 - p.canto.1 };
            assert!(r.x0 >= 0 && r.y0 >= 0 && r.x1 <= 640 && !tapado(r), "{b}: {r:?}");
        }
        assert!((p.pes[0].0 - p.pes[1].0).abs() >= 46, "{b}: {:?}", p.pes);
        assert_eq!(Some(p.clone()), m.palco(&corpos, (640, 360), false, &tapado), "{b}: muda a cada vez");
        // Com a câmera do jogo no herói, ele fica no meio da tela, a não ser junto da beira do mapa.
        let c = m.palco(&corpos, (640, 360), true, &tapado).unwrap_or_else(|| panic!("{b}: ninguém coube no centro"));
        let certo = ((c.pes[0].0 - 320).clamp(0, 1408 - 640), (c.pes[0].1 - 180).clamp(0, 960 - 360));
        assert_eq!(c.canto, certo, "{b}");
        // Desenhado, ninguém some atrás de árvore: quase todo o corpo aparece.
        let (mut s, mut pal) = (Sprite::new(34, 78), Palette::default());
        let i = pal.ensure([200, 40, 40], 0.0);
        s.px.fill(i);
        let r = Rect { x0: p.canto.0, y0: p.canto.1, x1: p.canto.0 + 640, y1: p.canto.1 + 360 };
        let (px, gente) = m.cena(r, &[Gente { sprite: &s, paleta: &pal, pivo: (17, 77), pe: p.pes[0] }]);
        let n = gente.iter().filter(|g| **g).count();
        assert!(px.len() == 640 * 360 && n * 100 > 34 * 78 * 90, "{b}: {n} px à vista");
        let (w, h, cores) = m.miniatura(16);
        assert_eq!((w, h, cores.len()), (88, 60, 88 * 60), "{b}");
    }
}

#[test]
fn paisagem_em_outros_tamanhos() {
    for (w, h) in [(160, 96), (320, 180), (640, 360)] {
        for (tema, _) in temas() {
            let c = paisagem(&CenaOpt { w, h, tema: tema.into(), quadros: 1, ..Default::default() }).unwrap();
            assert_eq!(c.anim.frames[0].sprite.count_opaque(), w * h, "{tema} {w}x{h}");
        }
    }
}

#[test]
fn quantidade_pedida_e_a_que_sai() {
    let pede = |f: &str, semente: u32| {
        let f = pf_map::ler_frase_de_mapa(f).unwrap();
        assert!(f.sobrou.is_empty(), "{:?}", f.sobrou);
        aprovado(&Pedido { com: Some(f.com).filter(|c| !c.is_empty()), vem: f.vem, quer: f.quer, ..pedido(f.bioma, 44, 30, 16, semente) })
    };
    let conta = |q: &pf_map::Pronto, n: &str| q.mapa.modelo.objetos.iter().filter(|o| pf_map::serve_de(&o.nome, n)).count();
    for s in [7, 8, 9] {
        let q = pede("vila com 4 casas e 3 baús", s);
        assert_eq!((conta(&q, "casa"), q.sem_lugar.len()), (4, 0), "semente {s}");
        assert!(conta(&q, "bau") >= 3);
        // Barril mora na feira, mas aqui já há barris: a feira que não coube não faz falta.
        assert!(conta(&pede("vila com 5 casas, duas fogueiras e vários barris", s), "barril") >= 3);
    }
    assert!(conta(&pede("neve com 3 bonecos de neve", 7), "boneco_neve") >= 3);
}
