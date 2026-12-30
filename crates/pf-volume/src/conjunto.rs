//! Modelo 3D pronto para virar sprite: peças de armadura separadas por parte do corpo, corpo
//! de base por baixo e camadas que se empilham no jogo na mesma grade e no mesmo pivô.

use crate::achar::{self, classe_do_nome, Classe, Marcos};
use crate::armas;
use crate::cabeca::fechado;
use crate::empunha::{self, Arma};
use crate::esqueleto::{palavras, Boneco, Esqueleto, Medida};
use crate::importar::{abrir, Objeto};
use crate::fiel;
use crate::inteiro;
use crate::malha::{self, Cor, Grade, Pose};
use crate::modelo::{Forma, Modelo, Segura, Vivo};
use crate::pintar::{self, VAZIO};
use crate::rastro::{self, Rastro};
use crate::rosto::{self, Pedaco, Rosto};
use crate::tinta::{self, Tinta};
use crate::{camera, giro_no_quadro, intercalar, queda_espelhada, quieto, vira_esquerda, VolOpt};
use glam::{Affine3A, Mat3};
use pf_core::{color, Anim, AnimEvent, Frame, Palette, Rect, Res, Sprite};
use pf_motion::{Bone, Clip, Vec2, Vec3, BONES};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Encaixes de equipamento, na ordem em que costumam se sobrepor.
pub const ENCAIXES: [&str; 9] = ["corpo", "calcas", "botas", "peitoral", "luvas", "capacete", "capa", "escudo", "arma"];

/// Onde cada peça começa, em fração do osso.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Corte {
    /// Do quadril (0) ao peito (1): acima é peitoral, abaixo é calça.
    pub cintura: f32,
    /// Do cotovelo (0) ao punho (1): daqui em diante é luva.
    pub luvas: f32,
    /// Do joelho (0) ao tornozelo (1): daqui para baixo é bota.
    pub botas: f32,
    /// Modelo de malha única com elmo fechado: a cabeça inteira vira o capacete, e o corpo de baixo
    /// ganha uma cabeça simples, sem rosto.
    pub cabeca: bool,
}
impl Default for Corte {
    fn default() -> Self {
        Corte { cintura: 0.25, luvas: 0.55, botas: 0.45, cabeca: false }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FichaCorpo {
    /// Modelo 3D com o esqueleto (.glb, .gltf).
    pub arquivo: String,
    /// Corpo descrito em formas (modelo.json), no lugar de um arquivo 3D.
    pub modelo: String,
    /// Objetos do arquivo que são o corpo por baixo das peças. Vazio = descobre pelo nome e pela região.
    pub objetos: Vec<String>,
    /// Corpo simples criado embaixo das peças: "auto", "nao" ou a cor da pele em hex.
    pub manequim: String,
    /// Junta do arquivo para cada osso, quando o nome não basta: {"arm_l": "Bone.012"}.
    pub ossos: BTreeMap<String, String>,
    pub gira: [f32; 3],
    /// Modelo humano sem esqueleto, ou com um que não reconheço, ganha um pela forma do corpo. "nao": deixa como
    /// veio; "forma": cria mesmo que o arquivo já traga um.
    pub esqueleto: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FichaPeca {
    pub nome: String,
    /// capacete, peitoral, calcas, luvas, botas, capa, escudo, arma ou outro nome.
    pub encaixe: String,
    /// Conjunto a que pertence ("aco", "couro"). Peças do primeiro conjunto formam o visual completo.
    pub conjunto: String,
    /// Vazio = o arquivo do corpo.
    pub arquivo: String,
    /// Objetos do arquivo que formam a peça. Vazio = a região do corpo que o encaixe cobre.
    pub objetos: Vec<String>,
    /// Peça descrita em formas: o modelo.json que as contém (vazio = o do corpo).
    pub modelo: String,
    /// Quais formas do modelo.json fazem a peça: "elmo" (traz a espelhada junto) ou "elmo*" (começa com).
    /// Com `modelo` e sem lista, todas.
    pub formas: Vec<String>,
    /// Arma ou escudo do catálogo de `criar`: "espada", "arco", "redondo". O encaixe diz a mão. Um item descrito em
    /// formas, com `na_mao`, também serve.
    pub catalogo: armas::Empunhado,
    /// Ajuste manual para peça sem esqueleto: graus, escala e deslocamento em px. Em peça do catálogo ou feita
    /// de formas só a escala vale.
    pub gira: [f32; 3],
    pub escala: f32,
    pub move_px: [f32; 3],
    /// Quantos px a peça ganha do corpo. Aumente se o corpo atravessa a peça; 0 = automático.
    pub folga: f32,
    /// Cores só desta peça: a mesma armadura em aço, ouro ou carmim.
    pub cores: BTreeMap<String, FichaTinta>,
    pub ossos: BTreeMap<String, String>,
}

/// Troca de cor ou de acabamento de um material encontrado no modelo.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FichaTinta {
    /// Nova cor de base; a rampa é refeita a partir dela.
    pub cor: String,
    /// Rampa escrita à mão, do escuro ao claro.
    pub rampa: Vec<String>,
    pub metal: Option<f32>,
    pub tom: Option<f32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Ficha {
    pub nome: String,
    /// Altura do personagem em pixels (com chapéu e tudo).
    pub altura: f32,
    /// Alternativa à altura: comprimento da perna em pixels.
    pub perna: f32,
    pub corpo: FichaCorpo,
    pub pecas: Vec<FichaPeca>,
    pub corte: Corte,
    /// Máximo de materiais e tons por rampa.
    pub materiais: usize,
    pub tons: usize,
    /// Troca de cor em todas as peças. A chave é o nome do material ou uma cor: "#8a9297" vale pelo mais parecido.
    pub cores: BTreeMap<String, FichaTinta>,
    /// Tamanho da cabeça: 1 = a do modelo. 0 = automático: cresce até 1.5 quando os olhos não caberiam em pixels.
    pub cabeca: f32,
    /// "auto": acha o rosto no modelo e o redesenha em cada direção; "nao": só a conversão comum.
    pub rosto: String,
    /// Sombra no chão.
    pub sombra: bool,
    /// Pose dos braços que seguram algo, como no modelo.json. Vazio = automático quando há escudo ou arma.
    pub segura_l: Option<Segura>,
    pub segura_r: Option<Segura>,
}
impl Default for Ficha {
    fn default() -> Self {
        Ficha { nome: String::new(), altura: crate::criar::PESSOA, perna: 0.0, corpo: Default::default(), pecas: vec![], corte: Default::default(), materiais: 8, tons: 5, cores: BTreeMap::new(), cabeca: 0.0, rosto: "auto".into(), sombra: true, segura_l: None, segura_r: None }
    }
}

impl Ficha {
    pub fn load(p: &Path) -> Res<Ficha> {
        serde_json::from_value(pf_core::io::read_json(p)?).map_err(|e| format!("{}: {e}", p.display()))
    }

    /// Põe na mão uma arma e um escudo: do catálogo de `criar`, ou descritos em formas.
    pub fn empunhar(&mut self, arma: impl Into<armas::Empunhado>, escudo: impl Into<armas::Empunhado>) -> Res<()> {
        let (mut arma, mut escudo) = (arma.into(), escudo.into());
        let (a, e, _) = armas::ocupar(&arma, &escudo)?;
        // Daqui em diante cada um tem o nome do catálogo: "sword" é a espada. Quem traz adjetivo já o tem, e "duas
        // espadas" luta como as adagas sem deixar de ser espada.
        if arma.jeitos().is_empty() {
            *arma = a.into();
        }
        *escudo = e.into();
        for (n, e) in [(arma, "arma"), (escudo, "escudo")] {
            if n.starts_with("nenhum") {
                continue;
            }
            let nome = n.descrito().map_or_else(|| n.to_string(), |d| limpo(&d.nome));
            self.pecas.push(FichaPeca { nome: if nome.is_empty() { e.into() } else { nome }, encaixe: e.into(), catalogo: n, ..Default::default() });
        }
        Ok(())
    }

    /// Ficha de um arquivo só. `separar`: uma peça por encaixe encontrado no modelo.
    pub fn do_arquivo(p: &Path, separar: bool, mao: &[String]) -> Res<Ficha> {
        let arquivo = p.display().to_string();
        let mut f = Ficha { corpo: FichaCorpo { arquivo: arquivo.clone(), manequim: if separar { "auto" } else { "nao" }.into(), ..Default::default() }, ..Default::default() };
        let m = abrir(p)?;
        if separar {
            for e in ["calcas", "botas", "peitoral", "luvas", "capacete"] {
                f.pecas.push(FichaPeca { nome: e.into(), encaixe: e.into(), ..Default::default() });
            }
            if m.objetos.iter().any(|o| encaixe_do_nome(&o.nome) == Some("capa")) {
                f.pecas.push(FichaPeca { nome: "capa".into(), encaixe: "capa".into(), ..Default::default() });
            }
        }
        for n in mao {
            let o = m.objetos.iter().find(|o| &o.nome == n).ok_or_else(|| format!("mao: objeto '{n}' não existe; o arquivo tem: {}. Para uma arma que não está no arquivo, use arma ou escudo", m.objetos.iter().map(|o| o.nome.as_str()).collect::<Vec<_>>().join(", ")))?;
            let e = if encaixe_do_nome(&o.nome) == Some("escudo") { "escudo" } else { "arma" };
            f.pecas.push(FichaPeca { nome: limpo(n), encaixe: e.into(), objetos: vec![n.clone()], ..Default::default() });
        }
        Ok(f)
    }
}

/// Nome seguro para arquivo.
pub fn limpo(n: &str) -> String {
    let s: String = n.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
    s.trim_matches('_').to_string()
}

/// Encaixe que o nome do objeto indica.
pub fn encaixe_do_nome(n: &str) -> Option<&'static str> {
    let p = palavras(n);
    let tem = |l: &[&str]| p.iter().any(|w| l.iter().any(|k| w == k || (k.len() >= 5 && w.contains(k))));
    Some(if tem(&["cape", "cloak", "capa", "manto", "mantle"]) {
        "capa"
    } else if tem(&["helmet", "helm", "hat", "hood", "capacete", "elmo", "chapeu", "coroa", "crown", "capuz", "headgear"]) {
        "capacete"
    } else if tem(&["shield", "escudo", "buckler"]) {
        "escudo"
    } else if tem(&["sword", "axe", "staff", "wand", "dagger", "knife", "crossbow", "bow", "spear", "mace", "hammer", "weapon", "espada", "machado", "cajado", "arco", "adaga", "arma", "lanca", "gun", "rifle", "spellbook", "book", "mug", "quiver", "arrow", "scythe"]) {
        "arma"
    } else if tem(&["glove", "gloves", "gauntlet", "gauntlets", "bracer", "bracers", "luva", "luvas", "manopla", "manoplas"]) {
        "luvas"
    } else if tem(&["boot", "boots", "shoe", "shoes", "bota", "botas", "sabaton", "sabatons", "greave", "greaves", "sapato"]) {
        "botas"
    } else if tem(&["pants", "trousers", "leggings", "calca", "calcas", "skirt", "saia", "shorts", "tassets", "cuisses"]) {
        "calcas"
    } else if tem(&["chestplate", "breastplate", "cuirass", "peitoral", "armor", "armour", "armadura", "tunic", "tunica", "shirt", "camisa", "pauldron", "pauldrons", "jacket", "vest", "robe"]) {
        "peitoral"
    } else if tem(&["head", "face", "hair", "eye", "eyes", "jaw", "skull", "beard", "teeth", "brow", "brows", "cabeca", "cabelo", "rosto", "olhos", "skin", "naked", "nude", "ears", "ear"]) {
        "corpo"
    } else {
        return None;
    })
}

/// Pedaço de malha de uma peça, com um material só (ou uma textura só).
struct Parte {
    camada: usize,
    boneco: usize,
    /// Primeira forma da camada; o material soma a ela.
    forma: usize,
    p: Vec<Vec3>,
    n: Vec<Vec3>,
    j: Vec<[u16; 4]>,
    w: Vec<[f32; 4]>,
    tri: Arc<Vec<[u32; 3]>>,
    cor: Cor,
    /// A cor como está no arquivo, para conferir o sprite.
    crua: Arc<fiel::Crua>,
}

#[derive(Clone, Debug)]
pub struct Camada {
    pub nome: String,
    pub encaixe: String,
    pub conjunto: String,
    /// 'e' ou 'd' quando a peça tem um lado por camada (luvas, botas).
    pub lado: Option<char>,
    /// Entra no visual completo.
    pub usada: bool,
    pub triangulos: usize,
}

enum Corpo {
    Arquivo(usize),
    Ficha(Box<Modelo>),
}

pub struct Conjunto {
    pub nome: String,
    pub pal: Palette,
    pub tintas: Vec<Tinta>,
    pub camadas: Vec<Camada>,
    pub avisos: Vec<String>,
    /// Objetos de mão que ficaram de fora, para escolher pelo nome.
    pub de_mao: Vec<String>,
    bonecos: Vec<Boneco>,
    corpo: Corpo,
    formas: Vec<Forma>,
    /// Camada de cada forma.
    dona: Vec<usize>,
    /// Modelo que carrega as formas (manequim ou corpo descrito).
    simples: Option<Modelo>,
    /// Quantas formas simples vêm antes das de malha.
    n_simples: usize,
    partes: Vec<Parte>,
    sombra: u8,
    /// Meia largura da sombra no chão, em pixels.
    chao: f32,
    segura: [Option<Segura>; 2],
    pub perna: f32,
    /// Quanto a cabeça foi ampliada em relação ao modelo.
    pub cabeca: f32,
    /// Altura pedida, em pixels.
    pub altura: f32,
    rosto: Option<Rosto>,
    /// Por que não há rosto redesenhado, em palavras.
    pub sem_rosto: String,
    /// Há arma na mão, de peça, do catálogo ou do próprio arquivo.
    pub armado: bool,
    /// Primeira forma de cada camada: dona dos pixels da cabeça desenhada.
    primeira: Vec<usize>,
    /// Rastro de golpe de cada camada: a rampa (vazia sem arma) e se a arma não tem corte.
    risco: Vec<(Vec<u8>, bool)>,
    /// Chama, orbe e clarão de tiro das armas do catálogo, com a camada de cada um.
    vivos: Vec<(usize, Vivo)>,
    /// Troca de cores do quadro em que leva dano.
    clarao: [u8; 256],
}

/// Movimento a aplicar: da biblioteca ou de dentro do arquivo.
pub enum Mov {
    Clipe(Clip),
    /// Nome no arquivo e número de quadros.
    Arquivo(String, Option<usize>),
    /// Pose de repouso do arquivo.
    Parado,
}

pub struct Direcao {
    pub completo: Anim,
    pub camadas: Vec<Anim>,
    /// Ordem de empilhar em cada quadro, de trás para a frente.
    pub ordem: Vec<Vec<u8>>,
    /// Camadas empilhadas contra o desenho completo (0 a 1): pixels com a peça certa por cima e
    /// pixels idênticos. A diferença entre os dois é a sombra que uma peça faz na outra.
    pub fiel: [f64; 2],
    /// Parte do corpo solta no ar ou reduzida a contorno.
    pub defeitos: Vec<rosto::Defeito>,
    /// Cada quadro contra o modelo do arquivo.
    pub fidelidade: Vec<fiel::Medida>,
    /// O primeiro quadro: modelo, sprite e onde discordam.
    pub prova: Option<fiel::Prova>,
}

/// Um vértice novo entre `a` e `b`.
fn corta(o: &mut Objeto, a: usize, b: usize, t: f32) -> u32 {
    o.p.push(o.p[a].lerp(o.p[b], t));
    o.n.push(o.n[a].lerp(o.n[b], t).normalize_or(o.n[a]));
    o.uv.push(o.uv[a].lerp(o.uv[b], t));
    o.cor.push(std::array::from_fn(|i| o.cor[a][i] * (1.0 - t) + o.cor[b][i] * t));
    let mut l: Vec<(u16, f32)> = vec![];
    for (k, f) in [(a, 1.0 - t), (b, t)] {
        for i in 0..4 {
            let (j, w) = (o.j[k][i], o.w[k][i] * f);
            if w > 0.0 {
                match l.iter_mut().find(|x| x.0 == j) {
                    Some(x) => x.1 += w,
                    None => l.push((j, w)),
                }
            }
        }
    }
    l.sort_by(|a, b| b.1.total_cmp(&a.1));
    l.resize(4, (0, 0.0));
    let s: f32 = l.iter().map(|x| x.1).sum::<f32>().max(1e-6);
    o.j.push(std::array::from_fn(|i| l[i].0));
    o.w.push(std::array::from_fn(|i| l[i].1 / s));
    o.p.len() as u32 - 1
}

/// Corta um triângulo no plano; devolve os pedaços de cada lado (positivo primeiro).
fn fatiar(o: &mut Objeto, t: [u32; 3], d: impl Fn(Vec3) -> f32) -> (Vec<[u32; 3]>, Vec<[u32; 3]>) {
    let v = t.map(|i| d(o.p[i as usize]));
    if v.iter().all(|&x| x >= 0.0) {
        return (vec![t], vec![]);
    }
    if v.iter().all(|&x| x < 0.0) {
        return (vec![], vec![t]);
    }
    // Gira até o vértice sozinho ficar em primeiro.
    let k = (0..3).find(|&k| (v[k] >= 0.0) != (v[(k + 1) % 3] >= 0.0) && (v[k] >= 0.0) != (v[(k + 2) % 3] >= 0.0)).unwrap_or(0);
    let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
    let (va, vb, vc) = (v[k], v[(k + 1) % 3], v[(k + 2) % 3]);
    let ab = corta(o, a as usize, b as usize, va / (va - vb));
    let ac = corta(o, a as usize, c as usize, va / (va - vc));
    let (so, par) = (vec![[a, ab, ac]], vec![[ab, b, c], [ab, c, ac]]);
    if va >= 0.0 { (so, par) } else { (par, so) }
}

/// Osso que mais pesa num triângulo.
fn dominante(o: &Objeto, t: &[u32; 3], e: &Esqueleto) -> usize {
    let mut s = [0.0f32; BONES];
    for &i in t {
        for k in 0..4 {
            // Arma encaixada por nós usa um nó que o esqueleto não tem: o dela.
            s[e.de_no.get(o.j[i as usize][k] as usize).copied().unwrap_or(Bone::WeaponR as usize)] += o.w[i as usize][k];
        }
    }
    (0..BONES).max_by(|&a, &b| s[a].total_cmp(&s[b])).unwrap_or(0)
}

/// Divide um objeto por região do corpo: (encaixe, lado) de cada triângulo.
fn regioes(o: &mut Objeto, e: &Esqueleto, c: &Corte) -> Vec<(&'static str, Option<char>)> {
    use Bone::*;
    let (tri, mat) = (std::mem::take(&mut o.tri), std::mem::take(&mut o.mat));
    let mut de = vec![];
    let cintura = e.pos[Hips as usize].y + (e.pos[Chest as usize].y - e.pos[Hips as usize].y) * c.cintura;
    for (t, m) in tri.into_iter().zip(mat) {
        let b = Bone::ALL[dominante(o, &t, e)];
        let lado = match b {
            ArmL | ForearmL | HandL | ThighL | ShinL | FootL | WeaponL => 'e',
            _ => 'd',
        };
        let plano = |f: f32| {
            let (a, z) = (e.pos[b as usize], e.fim[b as usize]);
            let d = (z - a).normalize_or(Vec3::NEG_Y);
            let q = a + (z - a) * f;
            move |p: Vec3| (p - q).dot(d)
        };
        let ((dentro, fora), x, y) = match b {
            Hips | Spine | Chest | ThighL | ThighR => (fatiar(o, t, |p| p.y - cintura), ("peitoral", None), ("calcas", None)),
            ForearmL | ForearmR => { let f = plano(c.luvas); (fatiar(o, t, f), ("luvas", Some(lado)), ("peitoral", None)) }
            ShinL | ShinR => { let f = plano(c.botas); (fatiar(o, t, f), ("botas", Some(lado)), ("calcas", None)) }
            ArmL | ArmR => ((vec![t], vec![]), ("peitoral", None), ("peitoral", None)),
            HandL | HandR | WeaponL | WeaponR => ((vec![t], vec![]), ("luvas", Some(lado)), ("luvas", None)),
            FootL | FootR => ((vec![t], vec![]), ("botas", Some(lado)), ("botas", None)),
            Head => ((vec![t], vec![]), (if c.cabeca { "capacete" } else { "corpo" }, None), ("corpo", None)),
        };
        for (l, r) in [(dentro, x), (fora, y)] {
            for t in l {
                o.tri.push(t);
                o.mat.push(m);
                de.push(r);
            }
        }
    }
    de
}

/// Lado de cada triângulo pelo osso que o move.
fn lados(o: &Objeto, e: &Esqueleto) -> Vec<Option<char>> {
    use Bone::*;
    o.tri
        .iter()
        .map(|t| match Bone::ALL[dominante(o, t, e)] {
            ArmL | ForearmL | HandL | ThighL | ShinL | FootL | WeaponL => Some('e'),
            ArmR | ForearmR | HandR | ThighR | ShinR | FootR | WeaponR => Some('d'),
            _ => Some(if t.iter().map(|&i| o.p[i as usize].x).sum::<f32>() >= 0.0 { 'e' } else { 'd' }),
        })
        .collect()
}

/// Ossos que uma peça sem esqueleto pode seguir.
fn ossos_do_encaixe(e: &str) -> &'static [Bone] {
    use Bone::*;
    match e {
        "capacete" => &[Head],
        "peitoral" => &[Spine, Chest, ArmL, ForearmL, ArmR, ForearmR],
        "calcas" => &[Hips, ThighL, ShinL, ThighR, ShinR],
        "luvas" => &[ForearmL, HandL, ForearmR, HandR],
        "botas" => &[ShinL, FootL, ShinR, FootR],
        "capa" => &[Chest],
        "escudo" => &[HandL],
        "arma" => &[HandR],
        _ => &[Hips, Spine, Chest, Head],
    }
}

/// Prende uma peça solta (sem esqueleto) ao corpo: cada vértice segue o osso da superfície mais
/// próxima do corpo, entre os ossos do encaixe. Devolve o que foi ajustado.
fn prender(objs: &mut [Objeto], corpo: &Boneco, alvo: &[(Vec3, usize)], f: &FichaPeca) -> Res<Option<String>> {
    let e = corpo.esq.as_ref().ok_or("o corpo não tem esqueleto humanoide para receber a peça")?;
    let ossos = ossos_do_encaixe(&f.encaixe);
    let caixa = |l: &mut dyn Iterator<Item = Vec3>| l.fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, b), p| (a.min(p), b.max(p)));
    let perto: Vec<&(Vec3, usize)> = alvo.iter().filter(|a| ossos.iter().any(|&b| b as usize == a.1)).collect();
    if perto.is_empty() {
        return Err(format!("o corpo não tem malha na região de '{}'", f.encaixe));
    }
    let (ca, cb) = caixa(&mut perto.iter().map(|a| a.0));
    let (pa, pb) = caixa(&mut objs.iter().flat_map(|o| o.p.iter().copied()));
    let mut nota = None;
    // Peça modelada em outra escala ou na origem: encaixa pela caixa da região.
    let (tc, tp) = (cb - ca, pb - pa);
    let fora = ((ca + cb) * 0.5 - (pa + pb) * 0.5).abs() / tc.max(Vec3::splat(1e-6));
    let longe = fora.x > 0.3 || fora.y > 0.45 || fora.z > 0.5;
    let k = tc / tp.max(Vec3::splat(1e-6));
    let razao = if f.encaixe == "capacete" { k.x.max(k.z).max(k.y * 0.85) } else { k.x.min(k.y) };
    if f.escala <= 0.0 && f.move_px == [0.0; 3] && (longe || !(0.55..1.8).contains(&razao)) {
        let s = razao * 1.08;
        let mut para = (ca + cb) * 0.5;
        if f.encaixe == "capacete" {
            // Medido em capacetes modelados no corpo: o fechado envolve a cabeça toda; gorro e
            // chapéu começam na testa. Os dois avançam um pouco para a frente.
            para.y = ca.y + if tp.y * s > tc.y * 1.1 { tc.y * 0.52 } else { tc.y * 0.25 + tp.y * s * 0.5 };
            para.z = ca.z + tc.z * 0.56;
        }
        for p in objs.iter_mut().flat_map(|o| o.p.iter_mut()) {
            *p = (*p - (pa + pb) * 0.5) * s + para;
        }
        nota = Some(format!("{}: peça estava fora de lugar; encaixada na região '{}' com escala {s:.3} (ajuste com escala, gira e move_px)", f.nome, f.encaixe));
    }
    for o in objs.iter_mut() {
        for i in 0..o.p.len() {
            let mut m: Vec<(f32, usize)> = vec![];
            if let [b] = ossos {
                m.push((1.0, *b as usize));
            } else {
                // Os 4 pontos do corpo mais próximos dividem o peso.
                let mut v: Vec<(f32, usize)> = perto.iter().map(|a| ((a.0 - o.p[i]).length_squared(), a.1)).collect();
                let q = v.len().min(6);
                v.select_nth_unstable_by(q - 1, |a, b| a.0.total_cmp(&b.0));
                for (d, b) in &v[..q] {
                    let w = 1.0 / (d + 0.5);
                    match m.iter_mut().find(|x| x.1 == *b) {
                        Some(x) => x.0 += w,
                        None => m.push((w, *b)),
                    }
                }
                m.sort_by(|a, b| b.0.total_cmp(&a.0));
            }
            m.resize(4, (0.0, m[0].1));
            let s: f32 = m.iter().map(|x| x.0).sum();
            o.j[i] = std::array::from_fn(|k| e.no[m[k].1].unwrap_or(0) as u16);
            o.w[i] = std::array::from_fn(|k| m[k].0 / s);
        }
    }
    Ok(nota)
}

/// Arma ou escudo num arquivo próprio: vai rígido na mão, pelo cabo. Lâmina para cima e frente do
/// escudo para a frente; `gira` na ficha desliga o alinhamento automático. As juntas usadas são as
/// duas extras que `montar` acrescenta depois dos nós do arquivo: arma direita e arma esquerda.
fn empunhar(objs: &mut [Objeto], corpo: &Boneco, peca: &Boneco, f: &FichaPeca) -> Res<Option<String>> {
    let e = corpo.esq.as_ref().ok_or("o corpo não tem esqueleto humanoide para receber a peça")?;
    let escudo = f.encaixe == "escudo";
    let (osso, junta) = if escudo { (Bone::WeaponL as usize, corpo.m.nos.len() + 1) } else { (Bone::WeaponR as usize, corpo.m.nos.len()) };
    // Onde caiu a origem do arquivo: em arma feita para jogo, ela fica no cabo.
    let origem = peca.norma.transform_point3(Vec3::ZERO);
    let mut giro = Mat3::IDENTITY;
    let caixa = |g: Mat3| objs.iter().flat_map(|o| &o.p).fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, b), &p| { let q = g * (p - origem); (a.min(q), b.max(q)) });
    let mut nota = vec![];
    if f.gira == [0.0; 3] {
        let (a, b) = caixa(giro);
        let t = b - a;
        let q = std::f32::consts::FRAC_PI_2;
        if escudo {
            // O lado fino vira a frente.
            if t.x < t.z && t.x < t.y {
                giro = Mat3::from_rotation_y(-q);
            } else if t.y < t.x && t.y < t.z {
                giro = Mat3::from_rotation_x(q);
            }
        } else if t.x > t.y && t.x >= t.z {
            giro = Mat3::from_rotation_z(q);
        } else if t.z > t.y {
            giro = Mat3::from_rotation_x(-q);
        }
        let (a, b) = caixa(giro);
        // Cabo em cima: vira de ponta-cabeça.
        if !escudo && b.y < -a.y {
            giro = Mat3::from_rotation_x(q * 2.0) * giro;
        }
        if giro != Mat3::IDENTITY {
            nota.push("virada para ficar em pé");
        }
    }
    let (a, b) = caixa(giro);
    let t = b - a;
    // Tamanho em relação à altura do corpo: a perna engana em personagem cabeçudo.
    let (tam, faixa, alvo) = if escudo { (t.x.max(t.y), 0.12..0.9, 0.35) } else { (t.y.max(t.x), 0.15..1.4, 0.5) };
    let r = tam / corpo.altura.max(1.0);
    let k = if f.escala > 0.0 || faixa.contains(&r) { 1.0 } else { nota.push("em outra escala, ajustada ao corpo"); alvo / r.max(1e-6) };
    // Origem fora da peça não é cabo: usa a ponta de baixo da arma ou o centro das costas do escudo.
    let dentro = a.cmple(Vec3::splat(tam * 0.05)).all() && b.cmpge(Vec3::splat(-tam * 0.05)).all();
    let cabo = if dentro {
        Vec3::ZERO
    } else {
        nota.push("sem a origem no cabo, presa por estimativa");
        let c = (a + b) * 0.5;
        if escudo { Vec3::new(c.x, c.y, a.z) } else { Vec3::new(c.x, a.y + t.y * 0.12, c.z) }
    };
    let volta = Mat3::from_quat(e.al[osso].inverse());
    let mv = Vec3::from(f.move_px);
    for o in objs.iter_mut() {
        for p in &mut o.p {
            *p = e.pos[osso] + volta * ((giro * (*p - origem) - cabo) * k + mv);
        }
        o.n.iter_mut().for_each(|n| *n = volta * (giro * *n));
        o.j.fill([junta as u16; 4]);
        o.w.fill([1.0, 0.0, 0.0, 0.0]);
    }
    Ok((!nota.is_empty()).then(|| format!("{}: {} (ajuste com gira, escala e move_px)", f.nome, nota.join("; "))))
}

/// Raio do corpo em torno de um osso, entre as frações `a` e `b` (mediana dos vértices).
fn raio(objs: &[Objeto], e: &Esqueleto, b: Bone, a: f32, z: f32) -> f32 {
    let (p0, p1) = (e.pos[b as usize], e.fim[b as usize]);
    let d = p1 - p0;
    let mut r: Vec<f32> = objs
        .iter()
        .filter(|o| o.rigido.is_none())
        .flat_map(|o| o.p.iter().zip(&o.j).zip(&o.w))
        .filter(|((_, j), w)| { let k = (0..4).max_by(|&x, &y| w[x].total_cmp(&w[y])).unwrap_or(0); e.de_no[j[k] as usize] == b as usize })
        .filter_map(|((p, _), _)| {
            let t = (*p - p0).dot(d) / d.length_squared().max(1e-6);
            (a..=z).contains(&t).then(|| (*p - p0 - d * t).length())
        })
        .collect();
    if r.is_empty() {
        return d.length() * 0.22;
    }
    r.sort_by(f32::total_cmp);
    r[r.len() / 2]
}

/// Meia largura e meia profundidade do tronco numa faixa de altura.
fn tronco(objs: &[Objeto], e: &Esqueleto, y0: f32, y1: f32) -> (f32, f32) {
    let (mut x, mut z): (Vec<f32>, Vec<f32>) = (vec![], vec![]);
    for o in objs.iter().filter(|o| o.rigido.is_none()) {
        for ((p, j), w) in o.p.iter().zip(&o.j).zip(&o.w) {
            let k = (0..4).max_by(|&a, &b| w[a].total_cmp(&w[b])).unwrap_or(0);
            if e.de_no[j[k] as usize] <= 2 && (y0..=y1).contains(&p.y) {
                x.push(p.x.abs());
                z.push((p.z - e.pos[0].z).abs());
            }
        }
    }
    let q = |v: &mut Vec<f32>, f: f32| { v.sort_by(f32::total_cmp); v.get((v.len() as f32 * f) as usize).copied() };
    let l = (e.pos[Bone::ArmL as usize].x - e.pos[Bone::ArmR as usize].x).abs() * 0.4;
    (q(&mut x, 0.75).unwrap_or(l), q(&mut z, 0.75).unwrap_or(l * 0.6))
}

/// Medidas do corpo de baixo, em pixels.
struct Medidas {
    /// Do quadril à base da cabeça.
    alt: f32,
    /// Meia largura e meia profundidade no quadril, na cintura e no peito.
    tronco: [(f32, f32); 3],
    /// Raio do braço, do cotovelo e do punho; do meio da coxa, do joelho e do tornozelo.
    braco: [f32; 3],
    perna: [f32; 3],
    mao: f32,
    coxa: f32,
    /// Altura do tornozelo, começo e fim do pé para a frente, meia largura.
    pe: [f32; 4],
    /// Cabeça simples, quando o modelo não traz uma: raio.
    cabeca: Option<f32>,
}

/// Tira as medidas da malha do modelo, um pouco menores para caber dentro das peças.
fn medir(b: &Boneco, e: &Esqueleto, cabeca: bool) -> Medidas {
    use Bone::*;
    let ob = &b.m.objetos;
    let k = 0.78;
    let (hy, ny) = (e.pos[0].y, e.pos[3].y);
    let alt = (ny - hy).max(2.0);
    let fatia = |a: f32, z: f32| { let (x, z) = tronco(ob, e, hy + alt * a, hy + alt * z); (x * k, z * k * 0.92) };
    let (q, c, p) = (fatia(-0.2, 0.15), fatia(0.15, 0.5), fatia(0.5, 0.9));
    // Os dois lados juntos: a mediana de um lado só varia com detalhes da malha.
    let r = |l: Bone, d: Bone, a: f32, z: f32| (raio(ob, e, l, a, z) + raio(ob, e, d, a, z)) * 0.5 * k;
    let (h, mut pe) = (e.pos[FootL as usize].y, [0.0; 4]);
    pe[0] = h;
    (pe[2], pe[3]) = (h, h * 0.5);
    for o in ob.iter().filter(|o| o.rigido.is_none()) {
        for ((p, j), w) in o.p.iter().zip(&o.j).zip(&o.w) {
            if w[0] > 0.5 && e.de_no[j[0] as usize] == FootL as usize {
                let d = *p - e.pos[FootL as usize];
                pe = [h, pe[1].min(d.z), pe[2].max(d.z), pe[3].max(d.x.abs())];
            }
        }
    }
    let braco = [r(ArmL, ArmR, 0.1, 0.6), r(ForearmL, ForearmR, 0.0, 0.4), r(ForearmL, ForearmR, 0.6, 1.0)];
    Medidas {
        alt,
        tronco: [q, (c.0.min(q.0 * 1.05), c.1.min(q.1 * 1.05)), p],
        braco,
        perna: [r(ThighL, ThighR, 0.2, 0.7), r(ShinL, ShinR, 0.0, 0.4), r(ShinL, ShinR, 0.5, 1.0)],
        mao: r(HandL, HandR, -0.5, 9.0).max(braco[2] * 0.8),
        coxa: (e.fim[ThighL as usize] - e.pos[ThighL as usize]).length(),
        pe,
        cabeca: cabeca.then(|| (e.fim[Head as usize].y - e.pos[Head as usize].y) * 0.44),
    }
}

/// Medidas humanas, para corpo descrito em modelo.json.
fn medidas_padrao(m: &Modelo) -> Medidas {
    let p = m.perna;
    Medidas {
        alt: (m.corpo.espinha + m.corpo.peito) * p,
        // O peito vai até perto da junta do ombro, qualquer que seja a largura do corpo descrito.
        tronco: [(0.155 * p, 0.10 * p), (0.13 * p, 0.09 * p), ((m.corpo.ombro * 0.82).max(0.17) * p, 0.115 * p)],
        braco: [0.052 * p, 0.044 * p, 0.036 * p],
        perna: [0.078 * p, 0.058 * p, 0.045 * p],
        mao: 0.05 * p,
        coxa: pf_motion::body::THIGH * p,
        pe: [0.07 * p, -0.06 * p, 0.2 * p, 0.05 * p],
        cabeca: Some(m.corpo.cabeca * p * 0.5),
    }
}

/// Corpo simples, para o que as peças não cobrem: pele, camiseta e calção.
fn manequim(m: &Medidas) -> Vec<Forma> {
    use Bone::*;
    let v = |x: f32, y: f32, z: f32| [x, y, z];
    let f = |nome: &str, tipo: &str, ossos: &[Bone], rampa: &str| Forma { nome: nome.into(), tipo: tipo.into(), ossos: ossos.iter().map(|b| b.name().into()).collect(), rampa: rampa.into(), quina: 2.2, tampa: [1.0, 1.0], ..Default::default() };
    let mut o = vec![];
    let (alt, [(w0, d0), (wm, dm), (w1, d1)]) = (m.alt, m.tronco);
    // No referencial do osso: a coluna sobe em +Y.
    o.push(Forma { caminho: vec![v(0.0, -0.05 * alt, 0.0), v(0.0, 0.5 * alt, 0.0), v(0.0, 0.92 * alt, 0.0)], perfil: vec![v(0.0, w0 * 0.95, d0), v(0.45, wm * 0.95, dm), v(0.8, w1, d1), v(1.0, w1 * 0.6, d1 * 0.65)], ..f("tronco", "tubo", &[Hips], "roupa") });
    o.push(Forma { centro: v(0.0, -0.02 * alt, 0.0), tamanho: v(w0, alt * 0.2, d0 * 1.02), ..f("quadril", "elipsoide", &[Hips], "roupa") });
    o.push(Forma { caminho: vec![v(0.0, -0.25 * alt, 0.0), v(0.0, 0.08 * alt, 0.0)], perfil: vec![v(0.0, w1 * 0.38, w1 * 0.38), v(1.0, w1 * 0.38, w1 * 0.38)], ..f("pescoco", "tubo", &[Head], "pele") });
    if let Some(r) = m.cabeca {
        o.push(Forma { centro: v(0.0, r, r * 0.08), tamanho: v(r * 0.76, r, r * 0.86), ..f("cabeca", "elipsoide", &[Head], "pele") });
    }
    let ([a0, a1, a2], [l0, l1, l2]) = (m.braco, m.perna);
    let [h, z0, z1, lx] = m.pe;
    for s in 0..2 {
        let ([ua, fa, ma, _], [th, sh, ft]) = (pf_motion::body::ARM[s], pf_motion::body::LEG[s]);
        o.push(Forma { perfil: vec![v(0.0, a0, a0), v(0.5, (a0 + a1) * 0.45, (a0 + a1) * 0.45), v(1.0, a2 * 0.85, a2 * 0.85)], ..f("braco", "tubo", &[ua, fa], "pele") });
        // Ombro: manga curta que fecha o vão entre o tronco e o braço em qualquer pose.
        o.push(Forma { centro: v(0.0, -a0 * 0.35, 0.0), tamanho: v(a0 * 1.25, a0 * 1.5, a0 * 1.25), ..f("ombro", "elipsoide", &[ua], "roupa") });
        o.push(Forma { centro: v(0.0, -m.mao * 0.7, 0.0), tamanho: v(m.mao * 0.8, m.mao, m.mao * 0.9), ..f("mao", "elipsoide", &[ma], "pele") });
        o.push(Forma { perfil: vec![v(0.0, l0, l0), v(0.5, (l0 + l1) * 0.48, (l0 + l1) * 0.48), v(1.0, l2 * 0.85, l2 * 0.85)], ..f("perna", "tubo", &[th, sh], "pele") });
        o.push(Forma { caminho: vec![v(0.0, m.coxa * 0.05, 0.0), v(0.0, -m.coxa * 0.45, 0.0)], perfil: vec![v(0.0, l0 * 1.12, l0 * 1.12), v(1.0, l0 * 1.1, l0 * 1.1)], ..f("calcao", "tubo", &[th], "roupa") });
        o.push(Forma { centro: v(0.0, -h * 0.55, (z0 + z1) * 0.5), tamanho: v(lx * 0.8, h * 0.42, (z1 - z0) * 0.42), quina: 2.6, ..f("pe", "elipsoide", &[ft], "pele") });
    }
    o
}

/// Leva as medidas em pixels de uma forma para outro tamanho de corpo.
pub(crate) fn escalar(f: &mut Forma, k: f32) {
    f.caminho.iter_mut().flatten().chain(&mut f.centro).chain(&mut f.tamanho).chain([&mut f.funda]).for_each(|v| *v *= k);
    f.perfil.iter_mut().for_each(|p| (p[1], p[2]) = (p[1] * k, p[2] * k));
    f.faces.iter_mut().flat_map(|l| &mut l.0).flatten().for_each(|v| *v *= k);
    f.contornos.iter_mut().for_each(|c| *c = c.vezes(k));
    f.vulto = f.vulto.map(|v| v.vezes(k));
    if let Some(o) = &mut f.orla {
        o.1 *= k;
    }
}

const ESCUDO: &str = r#"{"braco":[0.42,-0.88,0.18],"antebraco":[0.3,-0.15,0.9],"arma":[0,1,0],"peso":1,"acoes":{"block":{"braco":[0.1,-0.42,0.9],"antebraco":[-0.5,0.42,0.75],"arma":[0,1,0]},"attack":{"braco":[0.5,-0.8,0.3],"antebraco":[0.05,0.05,1],"arma":[0,1,0.1],"peso":0.95},"hurt":{"braco":[0.3,-0.7,0.6],"antebraco":[-0.2,0.2,0.9],"arma":[0,1,0],"peso":0.9}}}"#;
const ARMA: &str = r#"{"braco":[-0.42,-0.9,0.12],"antebraco":[-0.35,-0.3,0.85],"arma":[-0.28,1,0.1],"peso":0.9}"#;

fn casa(padrao: &str, n: &str) -> bool {
    match padrao.strip_suffix('*') {
        Some(p) => n.starts_with(p),
        None => n == padrao,
    }
}

/// Forma pedida pelo nome: "pe" traz junto a cópia espelhada "pe_r", mas não "perna".
fn casa_forma(padrao: &str, n: &str) -> bool {
    casa(padrao, n) || n.strip_suffix("_r") == Some(padrao)
}

impl Conjunto {
    /// `dir`: pasta em relação à qual os arquivos da ficha são procurados.
    pub fn novo(f: &Ficha, dir: &Path) -> Res<Conjunto> {
        let monta = |cabeca: f32| Self::construir(&Ficha { cabeca, ..f.clone() }, dir);
        if f.cabeca > 0.0 {
            return monta(f.cabeca);
        }
        let c = monta(1.0)?;
        let k = c.rosto.as_ref().map_or(1.0, |r| r.escala_boa());
        if k < 1.05 {
            return Ok(c);
        }
        monta(k)
    }

    fn construir(f: &Ficha, dir: &Path) -> Res<Conjunto> {
        let acha = |a: &str| -> PathBuf { let p = dir.join(a); if p.exists() { p } else { PathBuf::from(a) } };
        let mut avisos = vec![];
        let mut bonecos: Vec<Boneco> = vec![];
        let mut abertos: Vec<String> = vec![];
        // 1. Corpo.
        let conta = |n: &str| !matches!(encaixe_do_nome(n), Some("arma" | "escudo" | "capa"));
        let (corpo, perna) = if !f.corpo.modelo.is_empty() {
            let mut m = Modelo::load(&acha(&f.corpo.modelo))?;
            if f.perna > 0.0 {
                return Err("corpo descrito em modelo.json: a perna é definida lá, não na ficha".into());
            }
            m.formas = m.abertas();
            let p = m.perna;
            (Corpo::Ficha(Box::new(m)), p)
        } else if !f.corpo.arquivo.is_empty() {
            let medida = if f.perna > 0.0 { Medida::Perna(f.perna) } else { Medida::Altura(f.altura) };
            let mut m = abrir(&acha(&f.corpo.arquivo))?;
            let (mut gira, mut ossos) = (f.corpo.gira, &f.corpo.ossos);
            let nenhum = BTreeMap::new();
            if !["", "auto", "forma", "nao"].contains(&f.corpo.esqueleto.as_str()) {
                return Err(format!("esqueleto: '{}' não existe; use auto, forma ou nao", f.corpo.esqueleto));
            }
            if f.corpo.esqueleto != "nao" && (f.corpo.esqueleto == "forma" || !crate::esqueleto::humano(&m, ossos)?) {
                match crate::autorig::dar_ossos(&mut m, &conta, (gira != [0.0; 3]).then(|| crate::esqueleto::giro(gira))) {
                    Ok(n) => {
                        avisos.push(n);
                        (gira, ossos) = ([0.0; 3], &nenhum);
                    }
                    Err(e) => avisos.push(format!("não é um boneco com esqueleto e não consegui criar um: {e}")),
                }
            }
            let b = Boneco::novo(m, medida, gira, ossos, f.cabeca, conta)?;
            let p = b.perna;
            bonecos.push(b);
            abertos.push(f.corpo.arquivo.clone());
            (Corpo::Arquivo(0), p)
        } else {
            return Err("a ficha precisa de corpo.arquivo (modelo 3D) ou corpo.modelo (modelo.json)".into());
        };
        let humano = matches!(corpo, Corpo::Ficha(_)) || bonecos[0].esq.is_some();
        if !humano && f.pecas.iter().any(|p| p.objetos.is_empty() && p.formas.is_empty()) {
            return Err(format!("não reconheci um esqueleto humanoide, então não sei separar as peças por região. Juntas do arquivo: {}. Aponte as juntas em corpo.ossos ou diga os objetos de cada peça", crate::esqueleto::juntas(&bonecos[0].m).join(", ")));
        }

        // 2. Camadas e a malha de cada uma: (camada, boneco, objeto já recortado).
        let mut camadas = vec![Camada { nome: "corpo".into(), encaixe: "corpo".into(), conjunto: String::new(), lado: None, usada: true, triangulos: 0 }];
        let mut malhas: Vec<(usize, usize, Objeto)> = vec![];
        let mut de_mao = vec![];
        // Pose dos braços que vem com a arma do catálogo: esquerdo, direito.
        let mut pegada: [Option<Segura>; 2] = [None, None];
        // O corpo já traz algo na mão.
        let mut na_malha = false;
        // Peças em formas: (camada, forma, paleta de origem se não for a do corpo).
        let mut descritas: Vec<(usize, Forma, Option<Palette>)> = vec![];
        // O que vive nas armas do catálogo, e o rastro que cada uma deixa.
        let mut vivas: Vec<(usize, Vivo, Palette)> = vec![];
        let mut rastro_de: Vec<(usize, String)> = vec![];
        // Objetos citados por nome não entram nas regiões automáticas.
        let citados: Vec<(String, String)> = f.pecas.iter().flat_map(|p| p.objetos.iter().map(|o| (if p.arquivo.is_empty() { f.corpo.arquivo.clone() } else { p.arquivo.clone() }, o.clone()))).collect();
        let citado = |arq: &str, n: &str| citados.iter().any(|c| c.0 == arq && casa(&c.1, n));
        let primeiro = |p: &FichaPeca, i: usize| !f.pecas[..i].iter().any(|q| q.encaixe == p.encaixe);
        for (i, p) in f.pecas.iter().enumerate() {
            let e = |m: String| format!("peça '{}': {m}", p.nome);
            if p.nome.is_empty() || p.encaixe.is_empty() {
                return Err(e("precisa de nome e encaixe".into()));
            }
            if f.pecas[..i].iter().any(|q| q.nome == p.nome) || p.nome == "corpo" {
                return Err(e("nome repetido".into()));
            }
            let usada = primeiro(p, i);
            let nova = |lado: Option<char>, camadas: &mut Vec<Camada>| -> usize {
                let nome = lado.map_or(p.nome.clone(), |l| format!("{}_{l}", p.nome));
                camadas.iter().position(|c| c.nome == nome).unwrap_or_else(|| {
                    camadas.push(Camada { nome, encaixe: p.encaixe.clone(), conjunto: p.conjunto.clone(), lado, usada, triangulos: 0 });
                    camadas.len() - 1
                })
            };
            if !p.formas.is_empty() || !p.modelo.is_empty() || !p.catalogo.is_empty() {
                let sobra: Vec<&str> = [("gira", p.gira != [0.0; 3]), ("move_px", p.move_px != [0.0; 3]), ("folga", p.folga > 0.0), ("arquivo", !p.arquivo.is_empty()), ("objetos", !p.objetos.is_empty()), ("ossos", !p.ossos.is_empty())].into_iter().filter(|x| x.1).map(|x| x.0).collect();
                if !sobra.is_empty() {
                    return Err(e(format!("{} só vale em peça que vem de um arquivo 3D. Aqui: 'escala' muda o tamanho, 'segura_r' e 'segura_l' (na raiz da ficha) mudam o jeito de segurar, e o resto se muda nas formas do modelo.json", sobra.join(", "))));
                }
                let de_fora = if !p.catalogo.is_empty() {
                    let vazia = armas::Empunhado::default();
                    let (arma, escudo) = if p.encaixe == "escudo" { (&vazia, &p.catalogo) } else { (&p.catalogo, &vazia) };
                    let cores = p.cores.iter().map(|(n, c)| (n.clone(), c.cor.clone())).collect();
                    // Mede pela altura do corpo; quando a ficha só diz a perna, por ela.
                    let alto = if f.perna > 0.0 || matches!(corpo, Corpo::Ficha(_)) { perna * 2.1 } else { f.altura };
                    let (mut m, mut s) = armas::de_mao(alto, arma, escudo, &cores).map_err(e)?;
                    let outra = f.pecas.iter().any(|q| q.nome != p.nome && matches!(q.encaixe.as_str(), "arma" | "escudo"));
                    // A segunda pega vem na medida da arma; aqui ela conta em pernas deste corpo.
                    let k = m.perna / perna * if p.escala > 0.0 { p.escala } else { 1.0 };
                    s.iter_mut().flatten().for_each(|s| s.outra = s.outra.filter(|_| !outra).map(|v| v.map(|v| v * k)));
                    m.perna = perna;
                    for (i, s) in s.into_iter().enumerate().filter(|s| s.1.is_some()) {
                        // Com a outra mão ocupada por outra peça, cada uma manda no seu braço.
                        if !outra || (i == 0) == (p.encaixe == "escudo") {
                            pegada[i] = s;
                        }
                    }
                    Some(m)
                } else if p.modelo.is_empty() {
                    None
                } else {
                    Some(Modelo::load(&acha(&p.modelo)).map_err(e)?)
                };
                let (m, lista) = match (&de_fora, &corpo) {
                    (Some(m), _) => (m, m.abertas()),
                    (None, Corpo::Ficha(m)) => (&**m, m.formas.clone()),
                    _ => return Err(e("'formas' precisa de 'modelo' (um modelo.json) quando o corpo é um arquivo 3D".into())),
                };
                let k = perna / m.perna * if p.escala > 0.0 { p.escala } else { 1.0 };
                let quer = |n: &str| p.formas.is_empty() || p.formas.iter().any(|q| casa_forma(q, n));
                let mut minhas: Vec<Forma> = lista.iter().filter(|x| quer(&x.nome)).cloned().collect();
                if minhas.is_empty() {
                    return Err(e(format!("nenhuma forma casa com {}; o modelo tem: {}", p.formas.join(", "), lista.iter().map(|x| x.nome.as_str()).collect::<Vec<_>>().join(", "))));
                }
                minhas.iter_mut().for_each(|x| escalar(x, k));
                let par = matches!(p.encaixe.as_str(), "luvas" | "botas");
                if let Some(m) = &de_fora {
                    let c = nova(None, &mut camadas);
                    if !m.rastro.is_empty() {
                        rastro_de.push((c, m.rastro.clone()));
                    }
                    for v in &m.vivos {
                        let mut v = v.clone();
                        v.em.iter_mut().chain([&mut v.acima, &mut v.raio]).for_each(|x| *x *= k);
                        vivas.push((c, v, m.palette()?));
                    }
                }
                for x in minhas {
                    let l = par.then(|| if x.ossos.first().is_some_and(|b| b.ends_with("_l")) { 'e' } else { 'd' });
                    let c = nova(l, &mut camadas);
                    descritas.push((c, x, de_fora.as_ref().map(|m| m.palette()).transpose()?));
                }
                continue;
            }
            let arq = if p.arquivo.is_empty() { &f.corpo.arquivo } else { &p.arquivo };
            if arq.is_empty() {
                return Err(e("diga o arquivo 3D ou as formas".into()));
            }
            let bi = match abertos.iter().position(|a| a == arq) {
                Some(k) => k,
                None => {
                    let m = abrir(&acha(arq)).map_err(e)?;
                    // Mesmo esqueleto humanoide: mesma perna. Peça solta: mantém a medida do corpo e ajusta depois.
                    let pele = m.juntas.iter().any(|&j| j);
                    let escala = if p.escala > 0.0 { p.escala } else { 1.0 };
                    let base = bonecos.first().map_or(1.0, |b| b.norma.matrix3.determinant().abs().cbrt());
                    let b = Boneco::novo(m, if pele { Medida::Perna(perna * escala) } else { Medida::Escala(base * escala) }, p.gira, &p.ossos, if pele { f.cabeca } else { 1.0 }, |_| true).map_err(e)?;
                    bonecos.push(b);
                    abertos.push(arq.clone());
                    bonecos.len() - 1
                }
            };
            let b = &bonecos[bi];
            let mut objs: Vec<Objeto> = b
                .m
                .objetos
                .iter()
                .filter(|o| if p.objetos.is_empty() { !citado(arq, &o.nome) && encaixe_do_nome(&o.nome).is_none_or(|x| x == p.encaixe) } else { p.objetos.iter().any(|q| casa(q, &o.nome)) })
                .cloned()
                .collect();
            if objs.is_empty() {
                let msg = e(format!("nada no arquivo serve; objetos: {}", b.m.objetos.iter().map(|o| o.nome.as_str()).collect::<Vec<_>>().join(", ")));
                if p.objetos.is_empty() {
                    avisos.push(msg);
                    continue;
                }
                return Err(msg);
            }
            let par = matches!(p.encaixe.as_str(), "luvas" | "botas");
            let mut achou = false;
            match &b.esq {
                Some(esq) => {
                    for o in &mut objs {
                        // Objeto escolhido pelo nome vai inteiro; os outros, só a região do encaixe.
                        let inteiro = !p.objetos.is_empty() || encaixe_do_nome(&o.nome) == Some(p.encaixe.as_str());
                        let de: Vec<Option<Option<char>>> = if inteiro {
                            if par { lados(o, esq).into_iter().map(Some).collect() } else { vec![Some(None); o.tri.len()] }
                        } else if o.rigido.is_some_and(|n| esq.de_no[n] >= Bone::WeaponR as usize) {
                            continue;
                        } else {
                            regioes(o, esq, &f.corte).into_iter().map(|(s, l)| (s == p.encaixe).then_some(l)).collect()
                        };
                        for l in [None, Some('e'), Some('d')] {
                            let mut q = o.clone();
                            let fica: Vec<usize> = (0..o.tri.len()).filter(|&k| de[k] == Some(l)).collect();
                            if fica.is_empty() {
                                continue;
                            }
                            (q.tri, q.mat) = fica.iter().map(|&k| (o.tri[k], o.mat[k])).unzip();
                            let c = nova(l, &mut camadas);
                            malhas.push((c, bi, q));
                            achou = true;
                        }
                    }
                }
                None if bi == 0 && matches!(corpo, Corpo::Arquivo(_)) => {
                    let c = nova(None, &mut camadas);
                    malhas.extend(objs.into_iter().map(|o| (c, bi, o)));
                    achou = true;
                }
                None => {
                    let Corpo::Arquivo(ci) = corpo else { return Err(e("peça sem esqueleto só veste corpo que veio de arquivo 3D".into())) };
                    let c = &bonecos[ci];
                    let ce = c.esq.as_ref().ok_or_else(|| e("o corpo não tem esqueleto humanoide".into()))?;
                    if matches!(p.encaixe.as_str(), "arma" | "escudo") {
                        if let Some(n) = empunhar(&mut objs, c, b, p).map_err(e)? {
                            avisos.push(n);
                        }
                        let k = nova(None, &mut camadas);
                        malhas.extend(objs.into_iter().map(|o| (k, ci, o)));
                        continue;
                    }
                    let alvo: Vec<(Vec3, usize)> = c.m.objetos.iter().filter(|o| o.rigido.is_none()).flat_map(|o| o.p.iter().zip(&o.j).zip(&o.w).map(|((p, j), w)| { let k = (0..4).max_by(|&x, &y| w[x].total_cmp(&w[y])).unwrap_or(0); (*p, ce.de_no[j[k] as usize]) })).collect();
                    let mv = Vec3::from(p.move_px);
                    objs.iter_mut().flat_map(|o| o.p.iter_mut()).for_each(|q| *q += mv);
                    if let Some(n) = prender(&mut objs, c, &alvo, p).map_err(e)? {
                        avisos.push(n);
                    }
                    for o in objs {
                        let l = if par { lados(&o, ce) } else { vec![] };
                        for s in if par { vec![Some('e'), Some('d')] } else { vec![None] } {
                            let mut q = o.clone();
                            (q.tri, q.mat) = (0..o.tri.len()).filter(|&k| s.is_none() || l[k] == s).map(|k| (o.tri[k], o.mat[k])).unzip();
                            if !q.tri.is_empty() {
                                let k = nova(s, &mut camadas);
                                malhas.push((k, ci, q));
                                achou = true;
                            }
                        }
                    }
                }
            }
            if !achou {
                let dica = if p.encaixe == "capacete" { ". Se o elmo faz parte da malha da cabeça, use \"corte\": {\"cabeca\": true} na ficha" } else { "" };
                avisos.push(e(format!("o modelo não tem malha na região de '{}'{dica}", p.encaixe)));
            }
        }
        // 3. O que sobra do arquivo do corpo é o corpo.
        if let Corpo::Arquivo(ci) = corpo {
            let b = &bonecos[ci];
            // Ficha só com armas não mexe na roupa: chapéu e capa continuam no corpo.
            let troca_roupa = f.pecas.iter().any(|p| !matches!(p.encaixe.as_str(), "arma" | "escudo"));
            // Sem manequim não há nada por baixo: a peça que vem de fora veste o corpo inteiro. Só a que foi
            // recortada da própria malha deixa o lugar vazio, porque já está desenhada na camada dela.
            let veste = !matches!(f.corpo.manequim.as_str(), "" | "nao" | "não");
            let recortada = |p: &FichaPeca| p.modelo.is_empty() && p.formas.is_empty() && p.catalogo.is_empty() && (p.arquivo.is_empty() || p.arquivo == f.corpo.arquivo);
            let saiu = |e: &str| f.pecas.iter().any(|p| p.encaixe == e && (veste || recortada(p)));
            for o in &b.m.objetos {
                if citado(&f.corpo.arquivo, &o.nome) {
                    continue;
                }
                let mao = b.esq.as_ref().is_some_and(|e| o.rigido.is_some_and(|n| e.de_no[n] >= Bone::WeaponR as usize));
                let pedido = f.corpo.objetos.iter().any(|q| casa(q, &o.nome));
                if mao && !pedido {
                    de_mao.push(o.nome.clone());
                    continue;
                }
                na_malha |= mao || matches!(encaixe_do_nome(&o.nome), Some("arma"));
                if !f.corpo.objetos.is_empty() {
                    if pedido {
                        malhas.push((0, ci, o.clone()));
                    }
                    continue;
                }
                if f.pecas.is_empty() {
                    malhas.push((0, ci, o.clone()));
                    continue;
                }
                let mut o = o.clone();
                match (encaixe_do_nome(&o.nome), &b.esq) {
                    (Some("corpo"), _) => malhas.push((0, ci, o)),
                    (Some(e), _) if !matches!(e, "arma" | "escudo") && if veste { !troca_roupa } else { !saiu(e) } => malhas.push((0, ci, o)),
                    // Tem dono pelo nome: já virou peça ou ficou de fora de propósito.
                    (Some(e), _) if e != "corpo" => {
                        if !f.pecas.iter().any(|p| p.encaixe == e) {
                            avisos.push(format!("'{}' ficou de fora: nenhuma peça da ficha usa o encaixe '{e}'", o.nome));
                        }
                    }
                    (_, Some(e)) => {
                        let r = regioes(&mut o, e, &f.corte);
                        let fica: Vec<usize> = (0..o.tri.len()).filter(|&k| r[k].0 == "corpo" || !saiu(r[k].0)).collect();
                        (o.tri, o.mat) = fica.iter().map(|&k| (o.tri[k], o.mat[k])).unzip();
                        if !o.tri.is_empty() {
                            malhas.push((0, ci, o));
                        }
                    }
                    _ => malhas.push((0, ci, o)),
                }
            }
        }

        // Rosto: o que a cabeça do modelo tem de olhos, nariz, boca e queixo.
        let cabeca_de = |bi: usize, o: &Objeto| -> Vec<bool> { bonecos[bi].esq.as_ref().map_or(vec![false; o.tri.len()], |e| o.tri.iter().map(|t| dominante(o, t, e) == Bone::Head as usize).collect()) };
        let da_cabeca: Vec<Vec<bool>> = malhas.iter().map(|(_, bi, o)| cabeca_de(*bi, o)).collect();
        let e_corpo = |c: usize, o: &Objeto| c == 0 && !matches!(encaixe_do_nome(&o.nome), Some("capacete" | "arma" | "escudo" | "capa"));
        let achado: Result<(Marcos, achar::Cores), String> = match (&corpo, f.rosto.as_str()) {
            (_, "nao" | "não") => Err("desligado por rosto: \"nao\"".into()),
            (Corpo::Ficha(_), _) => Err("corpo descrito em modelo.json: a cabeça é a das formas ou a de cabeca_3d".into()),
            (Corpo::Arquivo(ci), "" | "auto") if bonecos[*ci].esq.is_some() => {
                let es: Vec<achar::Entrada> = malhas
                    .iter()
                    .zip(&da_cabeca)
                    .filter(|x| x.1.iter().any(|&b| b))
                    .filter_map(|((c, bi, o), l)| Some(achar::Entrada { m: &bonecos[*bi].m, o, tri: (0..o.tri.len() as u32).filter(|&t| l[t as usize]).collect(), junta: bonecos[*bi].esq.as_ref()?.pos[Bone::Head as usize], corpo: e_corpo(*c, o) }))
                    .collect();
                achar::achar(&es)
            }
            (_, "" | "auto") => Err("o modelo não tem esqueleto humanoide".into()),
            (_, x) => return Err(format!("rosto: use \"auto\" ou \"nao\", não '{x}'")),
        };

        // 4. Materiais: uma paleta só para o corpo e todas as peças. Com o rosto redesenhado, olhos e
        // boca têm cores próprias e não gastam vaga de material.
        let sem_tracos: Vec<Option<Objeto>> = malhas
            .iter()
            .map(|(_, bi, o)| {
                let traco = |k: u16| matches!(classe_do_nome(&bonecos[*bi].m.materiais[k as usize].nome, &o.nome), Some(Classe::Olho | Classe::Cilio | Classe::Sobrancelha | Classe::Boca));
                (achado.is_ok() && o.mat.iter().any(|&k| traco(k))).then(|| {
                    let mut q = o.clone();
                    (q.tri, q.mat) = o.tri.iter().zip(&o.mat).filter(|x| !traco(*x.1)).map(|x| (*x.0, *x.1)).unzip();
                    q
                })
            })
            .collect();
        let usados = |bi: usize| malhas.iter().zip(&sem_tracos).filter(move |m| m.0 .1 == bi).map(|m| m.1.as_ref().unwrap_or(&m.0 .2)).collect::<Vec<_>>();
        let lisas: Vec<Vec<Option<tinta::Lisa>>> = bonecos.iter().enumerate().map(|(i, b)| tinta::lisas(&b.m, &usados(i))).collect();
        // Pele e cabelo com nome no modelo têm rampa própria: roupa bege não vira pele, nem o contrário.
        let grupo = |bi: usize, k: usize| match classe_do_nome(&bonecos[bi].m.materiais[k].nome, "") {
            Some(Classe::Pele) if achado.is_ok() => tinta::PELE,
            Some(Classe::Cabelo) if achado.is_ok() => tinta::CABELO,
            _ => tinta::COMUM,
        };
        let mut am: [Vec<tinta::Amostra>; 3] = Default::default();
        for (i, b) in bonecos.iter().enumerate() {
            for (g, am) in am.iter_mut().enumerate() {
                tinta::amostrar(&b.m, &lisas[i], &usados(i), &|_, k| grupo(i, k as usize) == g as u8, am);
            }
        }
        let area = am.each_ref().map(|a| a.iter().map(|x| x.1).sum::<f32>());
        let mut dedicadas = tinta::agrupar_como(&am[1], "pele", tinta::PELE, achado.as_ref().ok().map(|a| a.1.pele), 3, f.tons);
        dedicadas.extend(tinta::agrupar_como(&am[2], "cabelo", tinta::CABELO, None, 4, f.tons));
        let mut tintas = tinta::agrupar(&am[0], f.materiais.saturating_sub(dedicadas.len()).max(2), f.tons);
        tintas.retain(|_| !am[0].is_empty());
        tintas.append(&mut dedicadas);
        tintas.iter_mut().for_each(|t| t.parte *= area[t.grupo as usize] / area.iter().sum::<f32>().max(1e-6));
        tintas.sort_by(|a, b| b.parte.total_cmp(&a.parte));
        let tem_pele = tintas.iter().any(|t| t.nome == "pele");
        for (n, c) in &f.cores {
            if (n == "pele" && !tem_pele) || n == "roupa" || n == "contorno" {
                continue;
            }
            let i = material(&tintas, n).map_err(|e| format!("{e}, e ainda pele, roupa e contorno"))?;
            let t = &mut tintas[i];
            t.metal = c.metal.unwrap_or(t.metal);
            t.tom = c.tom.unwrap_or(t.tom);
            if let Some(r) = rampa_da_ficha(n, c, f.tons, t.metal)? {
                t.rampa = r;
            } else if c.metal.is_some() {
                t.rampa = tinta::rampa(t.base, f.tons, t.metal);
            }
        }
        let mut pal = match &corpo {
            Corpo::Ficha(m) => m.palette()?,
            Corpo::Arquivo(_) => Palette::from_colors(&[]),
        };
        let fixa = |n: &str, cor: color::Rgb, tons: usize| -> Res<Vec<color::Rgb>> { Ok(f.cores.get(n).map(|c| rampa_da_ficha(n, c, tons, 0.0)).transpose()?.flatten().unwrap_or_else(|| tinta::rampa(cor, tons, 0.0))) };
        let ficha = matches!(corpo, Corpo::Ficha(_));
        if !ficha {
            // Contorno escuro com o matiz do material que mais aparece, nunca preto puro.
            let h = tintas.first().map_or(280.0, |t| color::oklch(t.base)[2]);
            let c = color::oklch_to_rgb(0.17, 0.035, h + color::hue_diff(h, 285.0) * 0.7);
            let c = f.cores.get("contorno").and_then(|c| color::parse_hex(&c.cor)).unwrap_or(c);
            pal.add_ramp("contorno", &[c, color::oklch_to_rgb(0.26, 0.05, 285.0)], 0.0);
        }
        for t in &tintas {
            pal.add_ramp(&nome_livre(&pal, &t.nome), &t.rampa, 0.022);
        }
        let pele_id = achado.as_ref().ok().map(|(_, c)| tinta::classificar(&tintas, c.pele.map(color::srgb_to_linear), tinta::PELE).0 as usize);
        let tintas_rosto = achado.as_ref().ok().zip(pele_id).map(|((_, c), i)| tintas_do_rosto(&mut pal, c, &tintas[i].nome));
        // 5. Corpo de baixo.
        let simples: Option<Modelo>;
        let mut formas: Vec<Forma> = vec![];
        let mut dona: Vec<usize> = vec![];
        let quer = f.corpo.manequim.as_str();
        let veste = !f.pecas.is_empty() && !matches!(quer, "" | "nao" | "não");
        let mut pele = color::parse_hex(quer);
        if veste && pele.is_none() && quer != "auto" {
            return Err(format!("corpo.manequim: use \"auto\", \"nao\" ou uma cor #rrggbb, não '{quer}'"));
        }
        let mut medidas = None;
        match &corpo {
            Corpo::Ficha(m) => {
                // O corpo fica com as formas que nenhuma peça pediu.
                let pedida = |n: &str| f.pecas.iter().any(|p| p.modelo.is_empty() && p.formas.iter().any(|q| casa_forma(q, n)));
                formas.extend(m.formas.iter().filter(|x| !pedida(&x.nome)).cloned());
                let mut md = medidas_padrao(m);
                if formas.iter().any(|x| x.ossos == ["head"]) {
                    md.cabeca = None;
                }
                medidas = Some(md);
                simples = Some((**m).clone());
            }
            Corpo::Arquivo(ci) => {
                let b = &bonecos[*ci];
                if let (Some(e), true) = (&b.esq, veste) {
                    medidas = Some(medir(b, e, f.corte.cabeca));
                    if pele.is_none() && !tem_pele {
                        // Pele: a cor mais comum da cabeça que parece pele.
                        let cab: Vec<&Objeto> = malhas.iter().filter(|m| m.0 == 0).map(|m| &m.2).collect();
                        let mut a = vec![];
                        tinta::amostrar(&b.m, &lisas[*ci], &cab, &|_, _| true, &mut a);
                        pele = tinta::agrupar(&a, 6, 5).iter().map(|t| t.base).find(|&c| { let [l, k, h] = color::oklch(c); l > 0.45 && k > 0.03 && (25.0..95.0).contains(&h) });
                    }
                }
                // Só para as formas simples: pernas do mesmo tamanho, sem paleta própria.
                simples = Some(serde_json::from_value(serde_json::json!({"nome": "simples", "perna": perna.clamp(6.0, 400.0), "paleta": {"colors": []}, "formas": []})).map_err(|e| e.to_string())?);
            }
        }
        if let (Some(m), true) = (medidas, veste) {
            if !tem_pele {
                pal.add_ramp("pele", &fixa("pele", pele.unwrap_or([201, 143, 107]), f.tons)?, 0.022);
            }
            pal.add_ramp("roupa", &fixa("roupa", [150, 160, 178], f.tons)?, 0.022);
            formas.extend(manequim(&m));
        }
        dona.resize(formas.len(), 0);
        for (c, mut x, de) in descritas {
            if let Some(q) = de {
                x.rampa = levar(&mut pal, &q, &x.rampa);
                if let Some(o) = &mut x.orla {
                    o.0 = levar(&mut pal, &q, &o.0);
                }
                if let Some(d) = &mut x.decalque {
                    for l in &mut d.grade {
                        *l = l.chars().map(|k| k.to_digit(36).filter(|&i| i > 0).and_then(|i| char::from_digit(pal.ensure(q.rgb(i as u8), 0.022) as u32, 36)).unwrap_or('.')).collect();
                    }
                }
            }
            camadas[c].triangulos += 1;
            formas.push(x);
            dona.push(c);
        }
        let mut vivos = vec![];
        for (c, mut v, q) in vivas {
            v.rampa = levar(&mut pal, &q, &v.rampa);
            if !pal.ramps.iter().any(|r| r.name == v.rampa) {
                pf_vfx::ensure_ramp(&mut pal, &v.rampa)?;
            }
            vivos.push((c, v));
        }
        // Formas do corpo primeiro; depois, uma por material em cada camada.
        // Peça solta foi encaixada por estimativa: precisa de mais folga para o corpo não atravessar.
        let ficha_de = |c: &Camada| f.pecas.iter().find(|p| c.nome == p.nome || c.nome == format!("{}_{}", p.nome, c.lado.unwrap_or(' ')));
        let folgas: Vec<f32> = camadas.iter().map(|c| {
            let p = ficha_de(c);
            let solta = p.is_some_and(|p| abertos.iter().zip(&bonecos).any(|(a, b)| a == &p.arquivo && b.esq.is_none()));
            match p { Some(p) if p.folga > 0.0 => p.folga, _ => if solta { perna * 0.3 } else { (perna * 0.05).clamp(0.8, 3.0) } }
        }).collect();
        for (x, &c) in formas.iter_mut().zip(&dona) {
            x.frente = if c > 0 { folgas[c] } else { 0.0 };
        }
        let n_simples = formas.len();
        let base: Vec<usize> = (0..camadas.len()).map(|c| n_simples + c * tintas.len()).collect();
        for (c, cam) in camadas.iter().enumerate() {
            // Cores próprias da peça: rampa nova, com o nome da peça na frente.
            let mut proprias: BTreeMap<usize, (Option<String>, &FichaTinta)> = BTreeMap::new();
            if let Some(p) = ficha_de(cam).filter(|p| p.catalogo.is_empty()) {
                for (n, x) in &p.cores {
                    let e = |m: String| format!("peça '{}': {m}", p.nome);
                    let i = material(&tintas, n).map_err(e)?;
                    let r = rampa_da_ficha(n, x, f.tons, x.metal.unwrap_or(tintas[i].metal)).map_err(e)?;
                    let nome = format!("{}_{}", p.nome, tintas[i].nome);
                    if let Some(r) = r.as_ref().filter(|_| !pal.ramps.iter().any(|q| q.name == nome)) {
                        pal.add_ramp(&nome, r, 0.022);
                    }
                    proprias.insert(i, (r.map(|_| nome), x));
                }
            }
            for (i, t) in tintas.iter().enumerate() {
                let x = proprias.get(&i);
                let rampa = x.and_then(|x| x.0.clone()).unwrap_or_else(|| t.nome.clone());
                let (metal, tom) = (x.and_then(|x| x.1.metal).unwrap_or(t.metal), x.and_then(|x| x.1.tom).unwrap_or(t.tom));
                formas.push(Forma { nome: format!("{}/{}", cam.nome, t.nome), tipo: "malha".into(), rampa, metal, tom, frente: if c > 0 { folgas[c] } else { 0.0 }, por_fora: matches!(cam.encaixe.as_str(), "arma" | "escudo"), ..Default::default() });
                dona.push(c);
            }
        }
        // Com o rosto redesenhado, a malha da cabeça só faz sombra no corpo.
        let mut ocultas = base.clone();
        if achado.is_ok() {
            for c in 0..camadas.len() {
                ocultas[c] = formas.len();
                for i in 0..tintas.len() {
                    let x = Forma { oculta: true, ..formas[base[c] + i].clone() };
                    formas.push(x);
                    dona.push(c);
                }
            }
        }
        let mut pedacos: Vec<Pedaco> = vec![];
        // 6. Partes prontas para desenhar.
        let mapas: Vec<Vec<Option<Arc<tinta::Mapa>>>> = lisas.iter().enumerate().map(|(i, l)| l.iter().enumerate().map(|(k, x)| x.as_ref().map(|x| Arc::new(tinta::mapa(x, &tintas, grupo(i, k))))).collect()).collect();
        let mut partes = vec![];
        let junta_de = |bi: usize| bonecos[bi].esq.as_ref().map_or(Vec3::ZERO, |e| e.pos[Bone::Head as usize]);
        for ((c, bi, o), cab) in malhas.into_iter().zip(da_cabeca) {
            camadas[c].triangulos += o.tri.len();
            let mut ms: Vec<(u16, bool)> = o.mat.iter().copied().zip(cab.iter().map(|&b| b && achado.is_ok())).collect();
            ms.sort();
            ms.dedup();
            for (k, da_cab) in ms {
                let mut novo = vec![u32::MAX; o.p.len()];
                let mut id: Vec<usize> = vec![];
                let mut tri = vec![];
                for ((t, _), _) in o.tri.iter().zip(&o.mat).zip(&cab).filter(|x| *x.0 .1 == k && (*x.1 && achado.is_ok()) == da_cab) {
                    tri.push(t.map(|i| {
                        if novo[i as usize] == u32::MAX {
                            novo[i as usize] = id.len() as u32;
                            id.push(i as usize);
                        }
                        novo[i as usize]
                    }));
                }
                let cor = match &mapas[bi][k as usize] {
                    Some(m) => Cor::Mapa { m: m.clone(), uv: Arc::new(id.iter().map(|&i| o.uv[i]).collect::<Vec<Vec2>>()) },
                    None => {
                        let mt = bonecos[bi].m.materiais[k as usize].cor;
                        Cor::Tri(Arc::new(tri.iter().map(|t| {
                            let m: [f32; 3] = std::array::from_fn(|j| mt[j] * t.iter().map(|&i| o.cor[id[i as usize]][j]).sum::<f32>() / 3.0);
                            tinta::classificar(&tintas, m, grupo(bi, k as usize))
                        }).collect()))
                    }
                };
                let crua = {
                    let mt = &bonecos[bi].m.materiais[k as usize];
                    let textura = mt.textura.filter(|&t| mapas[bi][k as usize].is_some() && t < bonecos[bi].m.texturas.len());
                    Arc::new(fiel::Crua { textura, cor: mt.cor, recorte: mt.recorte, uv: if textura.is_some() { id.iter().map(|&i| o.uv[i]).collect() } else { vec![] }, vertice: if textura.is_none() { id.iter().map(|&i| o.cor[i]).collect() } else { vec![] } })
                };
                let parte = |forma: usize, tri: Arc<Vec<[u32; 3]>>, cor: Cor| Parte { crua: crua.clone(), camada: c, boneco: bi, forma, p: id.iter().map(|&i| o.p[i]).collect(), n: id.iter().map(|&i| o.n[i]).collect(), j: id.iter().map(|&i| o.j[i]).collect(), w: id.iter().map(|&i| o.w[i]).collect(), tri, cor };
                let (Ok((marcos, _)), true) = (&achado, da_cab) else {
                    partes.push(parte(base[c], Arc::new(tri), cor));
                    continue;
                };
                let junta = junta_de(bi);
                let p: Vec<Vec3> = id.iter().map(|&i| o.p[i] - junta).collect();
                let corpo = e_corpo(c, &o);
                let classe = classe_do_nome(&bonecos[bi].m.materiais[k as usize].nome, &o.nome);
                // Pescoço preso à junta da cabeça fica com o corpo, senão abre um vão quando o tronco inclina.
                let cor_de = |t: usize| match &cor {
                    Cor::Mapa { m, uv } => m.em((uv[tri[t][0] as usize] + uv[tri[t][1] as usize] + uv[tri[t][2] as usize]) / 3.0).0,
                    Cor::Tri(l) => l[t].0,
                };
                let colo: Vec<usize> = (0..tri.len()).filter(|&t| corpo && matches!(classe, None | Some(Classe::Pele)) && (classe.is_some() || Some(cor_de(t) as usize) == pele_id) && tri[t].iter().any(|&i| rosto::pescoco(marcos, p[i as usize]))).collect();
                if !colo.is_empty() {
                    let cor = match &cor { Cor::Tri(l) => Cor::Tri(Arc::new(colo.iter().map(|&t| l[t]).collect())), c => c.clone() };
                    partes.push(parte(base[c], Arc::new(colo.iter().map(|&t| tri[t]).collect()), cor));
                }
                let mecha = rosto::mechas(&p, &tri);
                pedacos.push(Pedaco { camada: c, forma: base[c], n: id.iter().map(|&i| o.n[i]).collect(), classe: vec![classe; tri.len()], mecha, cor: cor.clone(), corpo, aba: None, tri: tri.clone(), p });
                partes.push(parte(ocultas[c], Arc::new(tri), cor));
            }
        }
        let materiais: Vec<rosto::Material> = formas
            .iter()
            .enumerate()
            .map(|(i, x)| rosto::Material { rampa: pal.ramps.iter().find(|r| r.name == x.rampa).map(|r| r.idx.clone()).unwrap_or_default(), tom: x.tom, metal: x.metal, pele: i >= base[0] && Some((i - base[0]) % tintas.len().max(1)) == pele_id })
            .collect();
        let (rosto, sem_rosto) = match (achado, tintas_rosto) {
            (Ok((m, _)), Some(t)) => (Some(Rosto::novo(m, t, pedacos, materiais)), String::new()),
            (Err(e), _) => (None, e),
            _ => (None, String::new()),
        };
        // Escudo em pé na frente do corpo e lâmina erguida: legíveis em qualquer direção.
        let pose = |l: &str| serde_json::from_str::<Segura>(l).map_err(|e| e.to_string());
        let tem = |e: &str| camadas.iter().any(|c| c.encaixe == e && c.usada);
        // Vale o que a ficha escreveu; depois, o jeito da arma do catálogo; depois, o do próprio corpo descrito.
        let ([pl, pr], [cl, cr]) = (pegada, match &corpo { Corpo::Ficha(m) => [m.segura_l.clone(), m.segura_r.clone()], _ => [None, None] });
        let mut segura = [f.segura_l.clone().or(pl).or(cl), f.segura_r.clone().or(pr).or(cr)];
        if segura[0].is_none() && tem("escudo") {
            segura[0] = Some(pose(ESCUDO)?);
        }
        if segura[1].is_none() && tem("arma") && !f.pecas.iter().any(|p| p.encaixe == "arma" && p.catalogo == "arco") {
            segura[1] = Some(pose(ARMA)?);
        }
        let mut corpo = corpo;
        if let Corpo::Ficha(m) = &mut corpo {
            (m.segura_l, m.segura_r) = (segura[0].clone(), segura[1].clone());
        }
        let armado = na_malha || tem("arma");
        let sombra = if !f.sombra { 0 } else if let Corpo::Ficha(m) = &corpo { m.sombra } else { pal.ensure([44, 38, 58], 0.03) };
        // Sombra pouco mais larga que os ombros: serve para corpo comprido e para cabeçudo de perna curta.
        let chao = match (&corpo, bonecos.first().and_then(|b| b.esq.as_ref())) {
            (Corpo::Arquivo(_), Some(e)) => (e.pos[Bone::ArmL as usize] - e.pos[Bone::ArmR as usize]).length() * 0.5 * 1.45 + 1.0,
            _ => perna * 0.42,
        };
        let mut risco = vec![(vec![], false); camadas.len()];
        for c in (0..camadas.len()).filter(|&c| camadas[c].encaixe == "arma") {
            let r = rastro_de.iter().find(|r| r.0 == c).map_or("", |r| r.1.as_str());
            if r != "nao" {
                let k = pf_vfx::ensure_ramp(&mut pal, if matches!(r, "" | "pancada") { "aco" } else { r })?;
                risco[c] = (pal.ramps[k].idx.clone(), r == "pancada");
            }
        }
        let clarao = pal.clarao();
        Ok(Conjunto { risco, vivos, clarao, nome: f.nome.clone(), pal, tintas, camadas, avisos, de_mao, bonecos, corpo, formas, dona, simples, n_simples, partes, sombra, chao, segura, perna, cabeca: if f.cabeca > 0.0 { f.cabeca } else { 1.0 }, altura: f.altura, rosto, sem_rosto, armado, primeira: base })
    }

    pub fn humanoide(&self) -> bool {
        matches!(self.corpo, Corpo::Ficha(_)) || self.bonecos[0].esq.is_some()
    }

    /// Medidas do rosto encontrado e o tamanho do olho de frente, em pixels.
    pub fn rosto(&self) -> Option<(&Marcos, [i32; 2])> {
        self.rosto.as_ref().map(|r| (&r.marcos, r.olho_px()))
    }

    /// Valor de `cabeca` que deixa este corpo com a proporção das pessoas feitas por descrição, para os dois tipos
    /// andarem no mesmo jogo.
    pub fn cabeca_do_elenco(&self) -> Option<f32> {
        let r = self.rosto.as_ref()?;
        let m = crate::criar(&crate::Pedido::default()).ok()?.modelo;
        let meia = crate::cabeca3d::medidas(m.cabeca_3d.as_ref()?, m.perna).ok()?.0;
        Some((self.cabeca * meia / m.perna * self.perna / r.marcos.meia).clamp(0.5, 3.0))
    }

    /// Confere o rosto pronto nas 8 direções, com as camadas em uso. Vazio = aprovado.
    pub fn conferir_rosto(&self, o: &VolOpt) -> Vec<rosto::Defeito> {
        let usa = self.camadas.iter().enumerate().fold(0u32, |a, (i, c)| a | ((c.usada as u32) << i.min(31)));
        let cresce = |k: f32| {
            let (a, c) = ((self.altura * k).ceil(), (self.cabeca * k * 10.0).ceil() / 10.0);
            if c <= 3.0 { format!("altura {a:.0}; ou, mantendo o tamanho, cabeca {c:.1} (personagem cabeçudo)") } else { format!("altura {a:.0}") }
        };
        self.rosto.as_ref().map_or(vec![], |r| r.conferir((o.pitch - 22.0).clamp(0.0, 40.0), o.luz.direcao(), usa, &self.pal, &cresce))
    }

    /// Clipes que vêm dentro do arquivo do corpo.
    pub fn proprios(&self) -> Vec<(String, f32)> {
        match self.corpo {
            Corpo::Arquivo(i) => self.bonecos[i].proprios().into_iter().map(|(n, d)| (n.to_string(), d)).collect(),
            _ => vec![],
        }
    }

    /// Objetos do arquivo do corpo.
    pub fn objetos(&self) -> Vec<String> {
        match self.corpo {
            Corpo::Arquivo(i) => self.bonecos[i].m.objetos.iter().map(|o| o.nome.clone()).collect(),
            _ => vec![],
        }
    }

    pub fn juntas(&self) -> Vec<String> {
        match self.corpo {
            Corpo::Arquivo(i) => crate::esqueleto::juntas(&self.bonecos[i].m),
            _ => vec![],
        }
    }
}

/// Cores que só existem no rosto. A íris ganha contraste: em 3 pixels, tom parecido vira mancha.
pub fn tintas_do_rosto(pal: &mut Palette, c: &achar::Cores, pele: &str) -> rosto::Tintas {
    let lch = |c: color::Rgb| color::oklch(c);
    let iris: Vec<u8> = if c.iris.len() == 3 {
        let h: Vec<[f32; 3]> = c.iris.iter().map(|&x| lch(x)).collect();
        let vivo = h.iter().map(|x| x[1]).fold(0.0, f32::max);
        let m = h[1];
        let cor = |l: f32, k: f32, i: usize| color::oklch_to_rgb(l, if vivo < 0.03 { vivo } else { (vivo * k).clamp(0.06, 0.19) }, if h[i][1] > vivo * 0.4 { h[i][2] } else { m[2] });
        let l = m[0].clamp(0.42, 0.62);
        let v = [cor((l * 0.62).min(0.36), 0.95, 1), cor(l, 1.15, 1), cor((l + 0.22).min(0.84), 1.05, 2)];
        pal.add_ramp(&nome_livre(pal, "olhos"), &v, 0.0);
        pal.ramps.last().map(|r| r.idx.clone()).unwrap_or_default()
    } else {
        vec![]
    };
    let [_, k, h] = lch(c.cilio);
    let cilio = pal.ensure(color::oklch_to_rgb(lch(c.cilio)[0].min(0.24), k.min(0.06), h), 0.012);
    // Esclera colorida de verdade (bicho, monstro) fica como é; a quase branca vira branco azulado.
    let branco = pal.ensure(c.branco.map_or([238, 240, 248], |b| { let [l, k, h] = lch(b); if k > 0.08 { b } else { color::oklch_to_rgb(l.clamp(0.90, 0.95), k.min(0.02), h) } }), 0.012);
    let brilho = pal.ensure([255, 255, 255], 0.012);
    let r: Vec<u8> = pal.ramps.iter().find(|r| r.name == pele).map(|r| r.idx.clone()).unwrap_or_default();
    let [lp, kp, hp] = lch(c.pele);
    // Boca: linha mais escura e mais vermelha que a sombra da pele, nunca preta nem cinza.
    let [lb, kb, hb] = lch(c.boca);
    let boca = pal.ensure(color::oklch_to_rgb(lb.clamp(lp * 0.52, lp * 0.62), kb.clamp((kp * 1.4).clamp(0.075, 0.14), 0.15), if kb > 0.06 { hb } else { hp - 26.0 }), 0.012);
    let sobrancelha = c.sobrancelha.map_or(0, |s| { let [l, k, h] = lch(s); pal.ensure(color::oklch_to_rgb(l.min(lp * 0.72), k, h), 0.012) });
    rosto::Tintas { pele: r, cilio, iris, branco, brilho, sobrancelha, boca, ..Default::default() }
}

/// Traz a rampa `n` da paleta de uma peça para a comum, e diz com que nome ela ficou.
fn levar(pal: &mut Palette, q: &Palette, n: &str) -> String {
    let Some(r) = q.ramps.iter().find(|r| r.name == n) else { return n.into() };
    let cores: Vec<color::Rgb> = r.idx.iter().map(|&i| q.rgb(i)).collect();
    if let Some(k) = pal.ramps.iter().find(|k| (k.name == n || k.name.starts_with(&format!("{n}_"))) && k.idx.len() == cores.len() && k.idx.iter().zip(&cores).all(|(&i, &c)| color::dist(pal.rgb(i), c) < 0.03)) {
        return k.name.clone();
    }
    let livre = nome_livre(pal, n);
    pal.add_ramp(&livre, &cores, 0.022);
    livre
}

fn nome_livre(p: &Palette, n: &str) -> String {
    let mut k = n.to_string();
    let mut i = 2;
    while p.ramps.iter().any(|r| r.name == k) {
        k = format!("{n}_{i}");
        i += 1;
    }
    k
}

/// Material citado na ficha, pelo nome ou pela cor mais parecida.
fn material(tintas: &[Tinta], n: &str) -> Res<usize> {
    if let Some(i) = tintas.iter().position(|t| t.nome == n) {
        return Ok(i);
    }
    let c = color::parse_hex(n).filter(|_| n.starts_with('#'));
    c.and_then(|c| (0..tintas.len()).min_by(|&a, &b| color::dist(tintas[a].base, c).total_cmp(&color::dist(tintas[b].base, c))))
        .ok_or_else(|| format!("cores: material '{n}' não existe; este modelo tem {}. Aceita também uma cor #rrggbb parecida", tintas.iter().map(|t| format!("{} ({})", t.nome, color::hex(t.base))).collect::<Vec<_>>().join(", ")))
}

fn rampa_da_ficha(n: &str, c: &FichaTinta, tons: usize, metal: f32) -> Res<Option<Vec<color::Rgb>>> {
    let le = |h: &str| color::parse_hex(h).ok_or_else(|| format!("cores.{n}: '{h}' não é cor #rrggbb"));
    if !c.rampa.is_empty() {
        return c.rampa.iter().map(|h| le(h)).collect::<Res<Vec<_>>>().map(Some);
    }
    Ok(if c.cor.is_empty() { None } else { Some(tinta::rampa(le(&c.cor)?, tons, metal)) })
}

/// Um quadro posado: posição dos ossos (se humanoide) e grades de cada camada.
struct Posado {
    pose: Option<Pose>,
    grades: Vec<(usize, Grade)>,
    ms: u32,
}

impl Conjunto {
    /// `dada`: a pose de cada quadro, quando não é a do movimento.
    fn montar(&self, mov: &Mov, dada: Option<&[Pose]>) -> Res<(Vec<Posado>, f32)> {
        // Matrizes de cada nó de cada arquivo, por quadro, e a pose canônica.
        let ids = Bone::ALL.map(|b| b as usize);
        let (poses, proprias, ms, vel): (Vec<Option<Pose>>, Vec<Option<Vec<Affine3A>>>, Vec<u32>, f32) = match mov {
            Mov::Clipe(c) => {
                let p = match &self.corpo {
                    _ if dada.is_some() => dada.unwrap_or_default().to_vec(),
                    Corpo::Ficha(m) => malha::posar(m, c),
                    Corpo::Arquivo(i) => {
                        let b = &self.bonecos[*i];
                        let e = b.esq.as_ref().ok_or_else(|| format!("não reconheci um esqueleto humanoide em {} juntas; use os movimentos do próprio arquivo ({}) ou aponte as juntas em corpo.ossos", self.juntas().len(), self.proprios().iter().map(|p| p.0.as_str()).take(12).collect::<Vec<_>>().join(", ")))?;
                        e.posar(b.perna, c, [&self.segura[0], &self.segura[1]])
                    }
                };
                let n = p.len();
                (p.into_iter().map(Some).collect(), vec![None; n], c.frames.iter().map(|f| f.ms).collect(), c.speed)
            }
            _ => {
                let Corpo::Arquivo(i) = self.corpo else { return Err("o corpo descrito em modelo.json não traz movimentos próprios".into()) };
                let b = &self.bonecos[i];
                let (l, ms, vel) = proprio(b, mov)?;
                // Para as peças de outros arquivos e o manequim: a pose equivalente.
                let p = l.iter().map(|m| b.esq.as_ref().map(|e| {
                    ids.map(|k| {
                        let no = e.no[k].or(Bone::ALL[k].parent().and_then(|p| e.no[p as usize])).unwrap_or(0);
                        let mt = m[no];
                        let r = glam::Quat::from_mat3(&Mat3::from(mt.matrix3)).normalize() * e.al[k].inverse();
                        malha::Osso { a: mt.transform_point3(e.pos[k]), b: mt.transform_point3(e.fim[k]), r }
                    })
                })).collect();
                (p, l.into_iter().map(Some).collect(), ms, vel)
            }
        };
        // Formas simples (manequim ou corpo descrito), com tecido e molas.
        let vazio = Clip { name: String::new(), looped: false, frames: ms.iter().map(|&ms| pf_motion::ClipFrame { ms, ..Default::default() }).collect(), events: vec![], speed: 0.0, source: String::new() };
        let clip = if let Mov::Clipe(c) = mov { c } else { &vazio };
        let mut simples: Vec<Vec<Grade>> = match (&self.simples, poses.iter().cloned().collect::<Option<Vec<Pose>>>()) {
            (Some(m), Some(p)) => malha::montar(&self.formas[..self.n_simples], m, &p, clip),
            _ => poses.iter().map(|_| vec![]).collect(),
        };
        let comp = match self.corpo {
            Corpo::Arquivo(i) => self.bonecos[i].esq.as_ref().map(|e| e.comprimentos()),
            _ => None,
        };
        let out = (0..poses.len())
            .into_par_iter()
            .map(|f| {
                let nos: Vec<Vec<Affine3A>> = self
                    .bonecos
                    .iter()
                    .enumerate()
                    .map(|(i, b)| {
                        let dono = matches!(self.corpo, Corpo::Arquivo(k) if k == i);
                        if let (true, Some(m)) = (dono, &proprias[f]) {
                            let mut m = m.clone();
                            if let (Some(e), Some(p)) = (&b.esq, &poses[f]) {
                                let x = e.matrizes(p, None);
                                m.extend([x[Bone::WeaponR as usize], x[Bone::WeaponL as usize]]);
                            }
                            return m;
                        }
                        match (&b.esq, &poses[f]) {
                            (Some(e), Some(p)) => {
                                let l: Option<[f32; BONES]> = if dono { None } else { comp.or_else(|| Some(p.map(|o| (o.b - o.a).length()))) };
                                let m = e.matrizes(p, l.as_ref());
                                // Depois dos nós do arquivo, os dois encaixes de mão (veja `empunhar`).
                                e.de_no.iter().copied().chain([Bone::WeaponR as usize, Bone::WeaponL as usize]).map(|k| m[k]).collect()
                            }
                            _ => vec![Affine3A::IDENTITY; b.m.nos.len()],
                        }
                    })
                    .collect();
                let grades = self
                    .partes
                    .iter()
                    .map(|q| {
                        let m = &nos[q.boneco];
                        let mut p = Vec::with_capacity(q.p.len());
                        let mut n = Vec::with_capacity(q.p.len());
                        for i in 0..q.p.len() {
                            let (mut a, mut b) = (Vec3::ZERO, Vec3::ZERO);
                            for k in 0..4 {
                                let w = q.w[i][k];
                                if w > 0.0 {
                                    let t = &m[q.j[i][k] as usize];
                                    a += t.transform_point3(q.p[i]) * w;
                                    b += t.transform_vector3(q.n[i]) * w;
                                }
                            }
                            p.push(a);
                            n.push(b.normalize_or(Vec3::Y));
                        }
                        (q.camada, Grade { forma: q.forma, nu: 0, nv: 0, volta: false, p, l: vec![], n, dois_lados: true, tri: Some(q.tri.clone()), cor: Some(q.cor.clone()) })
                    })
                    .collect::<Vec<_>>();
                grades
            })
            .collect::<Vec<_>>();
        let r = out
            .into_iter()
            .enumerate()
            .map(|(f, mut g)| {
                g.extend(std::mem::take(&mut simples[f]).into_iter().map(|x| (self.dona[x.forma], x)));
                Posado { pose: poses[f], grades: g, ms: ms[f] }
            })
            .collect();
        Ok((r, vel))
    }

    /// Desenha a ação em cada direção: o conjunto completo e, com `separar`, uma camada por peça.
    pub fn animar(&self, nome: &str, mov: &Mov, giros: &[f32], o: &VolOpt, separar: bool) -> Res<Vec<Direcao>> {
        let qual = vira_esquerda(giros);
        if let Some(e) = (if let Mov::Clipe(c) = mov { queda_espelhada(c) } else { None }).filter(|_| qual.contains(&true)) {
            let so = |k: bool| giros.iter().zip(&qual).filter(|q| *q.1 == k).map(|q| *q.0).collect::<Vec<f32>>();
            let (a, b) = (self.animar(nome, mov, &so(false), o, separar)?, self.animar(nome, &Mov::Clipe(e), &so(true), o, separar)?);
            return Ok(intercalar(a, b, &qual));
        }
        let (quadros, vel) = self.montar(mov, None)?;
        let contorno = self.pal.ramps.iter().position(|r| r.name == "contorno").or_else(|| match &self.corpo { Corpo::Ficha(m) => self.pal.ramps.iter().position(|r| r.name == m.contorno), _ => None });
        let n = quadros.len();
        let usa: Vec<bool> = self.camadas.iter().map(|c| c.usada).collect();
        let arquivo = |i: usize| self.partes.iter().find(|p| i >= self.n_simples && p.camada == self.dona[i]).map(|p| p.boneco);
        let partes = inteiro::Partes::novas(&self.formas, &self.pal, contorno, &|i| !matches!(self.camadas[self.dona[i]].encaixe.as_str(), "arma" | "escudo") && !self.formas[i].solta, &arquivo);
        // Bicho ou objeto pode ter partes que flutuam: só o corpo humano tem de ser um pedaço só.
        let humano = self.humanoide();
        // Como cada arma se mostra em cada direção decide-se com o corpo parado, à espera.
        let parado: Option<Posado> = match mov {
            Mov::Clipe(_) if humano && self.camadas.iter().any(|c| c.encaixe == "arma") => self.montar(&Mov::Clipe(quieto()), None)?.0.pop(),
            _ => None,
        };
        let armas: Vec<(usize, Arma)> = parado
            .iter()
            .filter_map(|p| Some((p, p.pose.as_ref()?)))
            .flat_map(|(p, pose)| (0..self.camadas.len()).filter(|&k| self.camadas[k].encaixe == "arma").filter_map(move |k| {
                let malhas: Vec<&Grade> = p.grades.iter().filter(|g| g.0 == k).map(|g| &g.1).collect();
                let meio = malhas.iter().flat_map(|g| &g.p).copied().sum::<Vec3>() / malhas.iter().map(|g| g.p.len()).sum::<usize>().max(1) as f32;
                let b = [Bone::WeaponR, Bone::WeaponL].into_iter().min_by(|a, b| pose[*a as usize].a.distance(meio).total_cmp(&pose[*b as usize].a.distance(meio)))?;
                let seg = self.segura[(b == Bone::WeaponR) as usize].as_ref();
                Arma::nova(b, &pose[b as usize], &malhas, seg).map(|a| (k, a))
            }))
            .collect();
        let clareia = |f: usize| matches!(mov, Mov::Clipe(c) if c.events.iter().any(|e| e.name == "clarao" && e.frame == f));
        // Rastro de cada arma: fica na camada dela, para sair e entrar junto.
        let rastros: Vec<Option<Rastro>> = match (mov, quadros.iter().map(|q| q.pose).collect::<Option<Vec<Pose>>>()) {
            (Mov::Clipe(c), Some(pose)) => (0..self.camadas.len())
                .map(|k| (self.camadas[k].encaixe == "arma").then(|| Rastro::novo(c, &pose, &quadros.iter().map(|q| q.grades.iter().filter(|g| g.0 == k).map(|g| &g.1).collect()).collect::<Vec<_>>(), armas.iter().find(|a| a.0 == k).map(|a| &a.1), self.risco[k].1)).flatten())
                .collect(),
            _ => self.camadas.iter().map(|_| None).collect(),
        };
        giros
            .par_iter()
            .map(|&dir| -> Res<Direcao> {
                let do_clipe = |f: usize| if let Mov::Clipe(c) = mov { c.frames[f].giro } else { 0.0 };
                let giros: Vec<f32> = (0..n).map(|f| if let Mov::Clipe(c) = mov { giro_no_quadro(dir, &c.frames[f]) } else { dir }).collect();
                let cams: Vec<Mat3> = giros.iter().map(|&g| camera(o.pitch, g)).collect();
                let mut rastros: Vec<Option<Rastro>> = rastros.iter().map(|r| r.as_ref().map(|r| r.girar(glam::Quat::IDENTITY))).collect();
                let novos: Vec<Posado>;
                let mut jeitos: Vec<Vec<empunha::Jeito>> = vec![];
                // Grades de cada quadro, com a arma como o punho a mostra nesta direção.
                let mut grades: Vec<Vec<(usize, std::borrow::Cow<Grade>)>> = quadros.iter().map(|q| q.grades.iter().map(|g| (g.0, std::borrow::Cow::Borrowed(&g.1))).collect()).collect();
                if let (Mov::Clipe(clip), Some((resto, pose0)), Some(pose)) = (mov, parado.as_ref().and_then(|p| Some((&p.grades, p.pose.as_ref()?))), quadros.iter().map(|q| q.pose).collect::<Option<Vec<Pose>>>()) {
                    for (k, a) in &armas {
                        let cam0 = camera(o.pitch, dir);
                        // O corpo sem arma nenhuma, à espera ou num quadro da ação.
                        let sem_ela = |f: Option<usize>| -> empunha::Corpo {
                            let (l, p, cam, giro) = f.map_or((resto, pose0, cam0, dir), |f| (&quadros[f].grades, &pose[f], cams[f], giros[f] + do_clipe(f)));
                            let corpo: Vec<&Grade> = l.iter().filter(|g| usa[g.0] && self.camadas[g.0].encaixe != "arma").map(|g| &g.1).collect();
                            let h = &p[Bone::Head as usize];
                            let tela = empunha::tela(corpo.iter().copied(), cam, a, &p[a.osso as usize], cam * h.a, self.rosto.as_ref().map_or((h.b - h.a).length() * 0.52, |r| r.raio()));
                            let mut q = pintar::quadro(&self.formas, &corpo, cam, &tela, &self.pal, o, &[], contorno, None);
                            if let Some(r) = &self.rosto {
                                let bits = (0..self.camadas.len().min(32)).filter(|&k| usa[k]).fold(0, |a, k| a | 1u32 << k);
                                rosto::desenhar(&mut q, r, h, cam, giro, o, &tela, bits, false, &self.pal, &|k| self.primeira[k] as u16, &|_| false, &|f| self.formas[f as usize].por_fora);
                            }
                            let cara = empunha::rosto_a_vista(cam).then(|| match &self.rosto {
                                Some(r) => (rosto::onde(r.marcos.meio_do_rosto(), h, cam, giro, o.pitch, (tela.ox, tela.oy)).into(), r.marcos.meia * 1.15),
                                None => empunha::cara_da_malha(h, cam, &tela),
                            });
                            let cabeca = (0..q.dono.len()).map(|i| q.dono[i] != VAZIO && na_cabeca(h, cam, &tela, i)).collect();
                            empunha::Corpo::novo(q, tela, cabeca, cara)
                        };
                        let malhas: Vec<Vec<&Grade>> = quadros.iter().map(|q| q.grades.iter().filter(|g| g.0 == *k).map(|g| &g.1).collect()).collect();
                        let parada: Vec<&Grade> = resto.iter().filter(|g| g.0 == *k).map(|g| &g.1).collect();
                        let (l, giro) = a.dirigir(clip, &pose, &malhas, &cams, cam0, pose0, &parada, &sem_ela, rastros[*k].as_ref());
                        if let Some(r) = &mut rastros[*k] {
                            *r = r.girar(giro);
                        }
                        for (g, j) in grades.iter_mut().zip(&l) {
                            g.iter_mut().filter(|g| g.0 == *k).for_each(|g| { let pende = self.formas[g.1.forma].mola > 0.0; g.1 = std::borrow::Cow::Owned(j.grade(&g.1, pende)) });
                        }
                        jeitos.push(l);
                    }
                    // A outra mão vai atrás do cabo: monta-se o corpo de novo, com o braço dela no lugar.
                    let medidas: Vec<Arma> = armas.iter().map(|a| a.1.clone()).collect();
                    if let Some((_, nova)) = crate::bracos::seguir([&self.segura[0], &self.segura[1]], clip, &pose, self.perna, &medidas, &jeitos) {
                        novos = self.montar(mov, Some(&nova))?.0;
                        for (l, q) in grades.iter_mut().zip(&novos) {
                            l.iter_mut().zip(&q.grades).filter(|(g, _)| !armas.iter().any(|a| a.0 == g.0)).for_each(|(g, n)| g.1 = std::borrow::Cow::Borrowed(&n.1));
                        }
                    }
                }
                for (r, k) in rastros.iter_mut().zip(&self.risco) {
                    if k.0.is_empty() {
                        *r = None;
                    }
                }
                let rastros = rastros;
                // O que vive na arma vai com ela, do jeito que o punho a mostra.
                let tiro = if let Mov::Clipe(c) = mov { c.events.iter().find(|e| e.name == "projetil").map(|e| e.frame) } else { None };
                let da_arma = |f: usize, c: usize, p: Vec3| armas.iter().position(|a| a.0 == c).and_then(|k| jeitos.get(k)).map_or(p, |j| j[f].em(p));
                let vivos: Vec<Vec<(usize, &Vivo, Vec3, Vec3)>> = quadros
                    .iter()
                    .enumerate()
                    .map(|(f, q)| {
                        self.vivos
                            .iter()
                            .filter(|(c, v)| usa[*c] && crate::modelo::na_acao(&v.acoes, nome) && (v.tipo != "disparo" || tiro.is_some_and(|t| f == t || f == t + 1)))
                            .filter_map(|(c, v)| {
                                let o = q.pose.as_ref()?[Bone::parse(&v.osso)? as usize];
                                let (p, b) = (da_arma(f, *c, o.a + o.r * Vec3::from(v.em)), da_arma(f, *c, o.a));
                                Some((*c, v, cams[f] * p + Vec3::Y * v.acima, cams[f] * (da_arma(f, *c, o.a + o.r * Vec3::Y) - b)))
                            })
                            .collect()
                    })
                    .collect();
                let sr = self.chao;
                let (mut lo, mut hi) = (Vec3::new(-sr - 2.0, -sr, 0.0), Vec3::new(sr + 2.0, 0.0, 0.0));
                for (l, cam) in grades.iter().zip(&cams) {
                    for p in l.iter().flat_map(|g| &g.1.p) {
                        let c = *cam * *p;
                        lo = lo.min(c);
                        hi = hi.max(c);
                    }
                }
                for p in rastros.iter().flatten().flat_map(|r| r.pontos()) {
                    lo = lo.min(cams[0] * p);
                    hi = hi.max(cams[0] * p);
                }
                for (_, v, p, _) in vivos.iter().flatten() {
                    let r = v.raio * 3.2;
                    (lo, hi) = (lo.min(*p - Vec3::splat(r)), hi.max(*p + Vec3::splat(r)));
                }
                if let Some(r) = &self.rosto {
                    // A cabeça desenhada fica de pé mesmo quando a do modelo deita.
                    for (p, cam) in quadros.iter().zip(&cams).filter_map(|(q, c)| Some((q.pose.as_ref()?, c))) {
                        let c = *cam * p[Bone::Head as usize].a;
                        lo = lo.min(c - Vec3::splat(r.raio()));
                        hi = hi.max(c + Vec3::splat(r.raio()));
                    }
                }
                let (ox, oy) = ((-lo.x).ceil() + 3.0, hi.y.ceil() + 3.0);
                let tela = pintar::Tela { w: (hi.x + ox).ceil() as usize + 3, h: (oy - lo.y).ceil() as usize + 3, ox, oy };
                if tela.w > 1400 || tela.h > 1400 {
                    return Err(format!("quadro de {}x{} px: reduza a altura", tela.w, tela.h));
                }
                // Cada quadro: completo, camadas, ordem e fidelidade.
                type Feito = (Sprite, Vec<Sprite>, Vec<u8>, [f64; 2], Vec<inteiro::Quebra>, (fiel::Medida, Option<fiel::Prova>));
                let feitos: Vec<Feito> = quadros
                    .par_iter()
                    .enumerate()
                    .map(|(f, q)| {
                        let (cam, giro) = (cams[f], giros[f] + do_clipe(f));
                        // Encaixe na grade: o corpo anda em pixels inteiros, sem nadar.
                        let t = match &q.pose {
                            Some(p) => { let h = cam * p[0].a; pintar::Tela { ox: tela.ox + h.x.round() - h.x, oy: tela.oy - h.y.round() + h.y, ..tela } }
                            None => tela.clone(),
                        };
                        // `so`: camada que interessa; o resto do desenho só precisa existir em volta dela.
                        let pinta = |c: &dyn Fn(usize) -> bool, so: Option<usize>| {
                            let (dono, g): (Vec<usize>, Vec<&Grade>) = grades[f].iter().filter(|g| c(g.0)).map(|g| (g.0, g.1.as_ref())).unzip();
                            let foco = |i: usize| Some(dono[i]) == so;
                            let mut x = pintar::quadro(&self.formas, &g, cam, &t, &self.pal, o, &[], contorno, so.map(|_| &foco as &dyn Fn(usize) -> bool));
                            if let (Some(r), Some(p)) = (&self.rosto, &q.pose) {
                                let bits = (0..self.camadas.len().min(32)).filter(|&k| c(k)).fold(0, |a, k| a | 1u32 << k);
                                rosto::desenhar(&mut x, r, &p[Bone::Head as usize], cam, giro, o, &t, bits, fechado(nome, f, n), &self.pal, &|k| self.primeira[k] as u16, &|_| false, &|f| self.formas[f as usize].por_fora);
                            }
                            x
                        };
                        let dona = |f: u16| if f == VAZIO { u8::MAX } else { self.dona[f as usize] as u8 };
                        let mut todo = pinta(&|c| usa[c], None);
                        let quebras = if humano { inteiro::quadro(&todo, &partes, giros[f] + do_clipe(f)) } else { vec![] };
                        // Contra o modelo, antes de rastro, brilho e sombra.
                        let fiel = {
                            let pecas: Vec<fiel::Peca> = grades[f].iter().enumerate().filter(|(_, g)| usa[g.0]).map(|(i, g)| {
                                let (grade, forma) = (g.1.as_ref(), &self.formas[g.1.forma]);
                                let crua = self.partes.get(i).filter(|_| !forma.oculta).map(|p| (p.crua.as_ref(), p.crua.textura.map(|t| &self.bonecos[p.boneco].m.texturas[t])));
                                fiel::Peca { grade, crua, frente: forma.frente }
                            }).collect();
                            let material = |f: u16| (f as usize).checked_sub(self.n_simples).filter(|_| !self.tintas.is_empty()).map(|i| i % self.tintas.len());
                            let cabeca = |i: usize| q.pose.as_ref().is_some_and(|p| na_cabeca(&p[Bone::Head as usize], cam, &t, i));
                            fiel::quadro(&pecas, cam, &t, &todo.sprite, &todo.dono, &self.tintas, &material, self.rosto.is_some().then_some(&cabeca as &dyn Fn(usize) -> bool), f == 0)
                        };
                        let riscos: Vec<Option<(Sprite, Vec<f32>)>> = rastros
                            .iter()
                            .enumerate()
                            .map(|(c, r)| {
                                let mut l = r.as_ref()?.desenhar(f, cam, &t, &self.risco[c].0)?;
                                let z = l.1.clone();
                                rastro::limpar(&mut l, &|i| todo.dono[i] != VAZIO && q.pose.as_ref().is_some_and(|p| na_cabeca(&p[Bone::Head as usize], cam, &t, i)), &|i| todo.sprite.px[i] == 0 || z[i] > todo.z[i]);
                                Some(l)
                            })
                            .collect();
                        // Onde cada rastro aparece, contra o conjunto completo sem a arma titular.
                        let livres: Vec<Vec<usize>> = riscos
                            .iter()
                            .enumerate()
                            .map(|(_, r)| r.as_ref().map_or(vec![], |(s, z)| (0..s.px.len()).filter(|&i| s.px[i] != 0 && (todo.sprite.px[i] == 0 || z[i] > todo.z[i] || (todo.dono[i] != VAZIO && self.camadas[self.dona[todo.dono[i] as usize]].encaixe == "arma"))).collect()))
                            .collect();
                        for (c, r) in riscos.iter().enumerate().filter(|(c, _)| usa[*c]) {
                            if let Some(r) = r {
                                let dono = &todo.dono;
                                let postos = rastro::compor(&mut todo.sprite, &mut todo.z, r, &|i| dona(dono[i]) == c as u8);
                                postos.into_iter().for_each(|i| todo.dono[i] = self.primeira[c] as u16);
                            }
                        }
                        // Fogo, cristal e clarão: (camada, desenho, profundidade).
                        let luzes: Vec<(usize, Sprite, f32)> = vivos[f]
                            .iter()
                            .map(|&(c, v, p, rumo)| {
                                let r = self.pal.ramps.iter().find(|r| r.name == v.rampa).map(|r| r.idx.clone()).unwrap_or_default();
                                let mut fx = Sprite::new(tela.w, tela.h);
                                let (cx, cy, fase) = ((p.x + t.ox).round(), (t.oy - p.y).round(), f as f32 / n as f32);
                                match v.tipo.as_str() {
                                    "chama" => pf_vfx::draw_flame(&mut fx, &r, cx, cy, v.raio, fase, 7),
                                    "disparo" => pf_vfx::draw_shot(&mut fx, &r, cx, cy, v.raio, [rumo.x, -rumo.y], tiro != Some(f)),
                                    _ => pf_vfx::draw_orb(&mut fx, &r, cx, cy, v.raio, fase, 7),
                                }
                                (c, fx, p.z + v.raio * 0.5)
                            })
                            .collect();
                        for (c, fx, z) in &luzes {
                            for i in (0..fx.px.len()).filter(|&i| fx.px[i] != 0) {
                                if todo.sprite.px[i] == 0 || *z > todo.z[i] {
                                    (todo.sprite.px[i], todo.dono[i], todo.z[i]) = (fx.px[i], self.primeira[*c] as u16, *z);
                                }
                            }
                        }
                        let mut s = todo.sprite.clone();
                        if clareia(f) {
                            s.trocar(&self.clarao);
                        }
                        self.no_chao(&mut s, q, cam, &tela, sr, o.pitch);
                        if !separar {
                            return (s, vec![], vec![], [1.0; 2], quebras, fiel);
                        }
                        let l: Vec<Sprite> = (0..self.camadas.len())
                            .into_par_iter()
                            .map(|c| {
                                let x = pinta(&|k| k == 0 || k == c, (c > 0).then_some(c));
                                let mut s = x.sprite;
                                if clareia(f) {
                                    s.trocar(&self.clarao);
                                }
                                if c == 0 {
                                    self.no_chao(&mut s, q, cam, &tela, sr, o.pitch);
                                } else {
                                    s.px.iter_mut().zip(&x.dono).filter(|(_, &d)| dona(d) != c as u8).for_each(|(p, _)| *p = 0);
                                    if let Some((r, z)) = &riscos[c] {
                                        // A arma fica por cima do próprio rastro; o corpo pode tapá-lo.
                                        for &i in &livres[c] {
                                            if s.px[i] == 0 && (x.dono[i] == VAZIO || z[i] > x.z[i]) {
                                                s.px[i] = r.px[i];
                                            }
                                        }
                                    }
                                    for (_, fx, z) in luzes.iter().filter(|l| l.0 == c) {
                                        for i in (0..fx.px.len()).filter(|&i| fx.px[i] != 0) {
                                            if x.dono[i] == VAZIO || *z > x.z[i] {
                                                s.px[i] = fx.px[i];
                                            }
                                        }
                                    }
                                }
                                s
                            })
                            .collect();
                        let dono: Vec<u8> = todo.dono.iter().map(|&f| dona(f)).collect();
                        let ordem = self.ordenar(&dono, &l);
                        let pilha = empilhar(&l, &ordem, &usa);
                        let (mut certa, mut ig, mut tot) = (0, 0, 0);
                        for i in (0..s.px.len()).filter(|&i| pilha.px[i] != 0 || s.px[i] != 0) {
                            tot += 1;
                            ig += (pilha.px[i] == s.px[i]) as usize;
                            // De quem é o pixel de cima. A sombra no chão conta como corpo.
                            let topo = ordem.iter().rev().find(|&&c| usa[c as usize] && l[c as usize].px[i] != 0).copied();
                            certa += (topo == Some(if dono[i] == u8::MAX { 0 } else { dono[i] })) as usize;
                        }
                        (s, l, ordem, [certa as f64 / tot.max(1) as f64, ig as f64 / tot.max(1) as f64], quebras, fiel)
                    })
                    .collect();
                let bb = feitos.iter().flat_map(|f| f.1.iter().chain([&f.0])).filter_map(|s| s.bbox()).reduce(|a, b| a.union(&b)).ok_or("modelo vazio")?;
                let r = Rect { x0: bb.x0 - 1, y0: bb.y0 - 1, x1: bb.x1 + 1, y1: bb.y1 + 1 };
                let clip = if let Mov::Clipe(c) = mov { Some(c) } else { None };
                let events = clip
                    .iter()
                    .flat_map(|c| &c.events)
                    .filter(|e| e.frame < n)
                    .filter_map(|e| {
                        let p = quadros[e.frame].pose.as_ref()?;
                        let b = match e.name.as_str() {
                            "contato_e" => p[Bone::FootL as usize].b,
                            "contato_d" => p[Bone::FootR as usize].b,
                            "golpe" => p[Bone::WeaponR as usize].b,
                            "projetil" if nome == "attack_bow" => p[Bone::HandL as usize].b,
                            "projetil" if rastro::atira(nome) => {
                                let boca = vivos[e.frame].iter().find(|v| v.1.tipo == "disparo").map(|v| v.2);
                                let ponta = armas.iter().find(|a| usa[a.0] && a.1.osso == Bone::WeaponR).map(|(c, a)| cams[e.frame] * da_arma(e.frame, *c, a.ponta(&p[Bone::WeaponR as usize])));
                                cams[e.frame].transpose() * boca.or(ponta).unwrap_or(cams[e.frame] * p[Bone::HandR as usize].b)
                            }
                            "projetil" => p[Bone::HandR as usize].b,
                            _ => p[0].a,
                        };
                        let c = cams[e.frame] * b;
                        Some(AnimEvent { frame: e.frame, name: e.name.clone(), x: (c.x + tela.ox).round() as i32 - r.x0, y: (tela.oy - c.y).round() as i32 - r.y0 })
                    })
                    .collect::<Vec<_>>();
                let (looped, source) = match mov {
                    Mov::Clipe(c) => (c.looped, c.source.clone()),
                    Mov::Arquivo(a, _) => (vel >= 0.0, format!("clipe '{a}' do próprio arquivo")),
                    Mov::Parado => (true, "pose de repouso do arquivo".into()),
                };
                let passo = match (&self.corpo, clip) {
                    (Corpo::Arquivo(i), Some(_)) => self.bonecos[*i].esq.as_ref().map_or(1.0, |e| e.passo(self.perna)),
                    _ => 1.0,
                };
                let anim = |f: &dyn Fn(usize) -> Sprite, ev: Vec<AnimEvent>| Anim {
                    name: nome.into(),
                    frames: (0..n).map(|i| Frame { sprite: f(i).crop(r), ms: quadros[i].ms }).collect(),
                    looped,
                    events: ev,
                    pivot: (tela.ox as i32 - r.x0, tela.oy as i32 - r.y0),
                    speed_px_s: vel.max(0.0) * self.perna * passo,
                    source: source.clone(),
                };
                let quebras: Vec<(usize, inteiro::Quebra)> = feitos.iter().enumerate().flat_map(|(f, x)| x.4.iter().map(move |q| (f, q.clone()))).collect();
                // Peça que vem de arquivo não se edita: o que a afasta do corpo é a folga dela.
                let folga = |a: u16, b: u16| {
                    let c = [b, a].into_iter().map(usize::from).find(|&i| i >= self.n_simples && self.dona[i] > 0).map(|i| &self.camadas[self.dona[i]])?;
                    let peca = c.lado.and_then(|l| c.nome.strip_suffix(&format!("_{l}"))).unwrap_or(&c.nome);
                    Some(format!("dê mais folga à peça: \"folga\" (em px) de '{peca}', na ficha"))
                };
                Ok(Direcao {
                    fidelidade: feitos.iter().map(|f| f.5 .0.clone()).collect(),
                    prova: feitos[0].5 .1.clone(),
                    defeitos: inteiro::resumir(n, &quebras, &|f| self.formas[f as usize].nome.clone(), &folga),
                    completo: anim(&|i| feitos[i].0.clone(), events.clone()),
                    camadas: if separar { (0..self.camadas.len()).map(|c| anim(&|i| feitos[i].1[c].clone(), if c == 0 { events.clone() } else { vec![] })).collect() } else { vec![] },
                    ordem: feitos.iter().map(|f| f.2.clone()).collect(),
                    fiel: [0, 1].map(|k| feitos.iter().map(|f| f.3[k]).sum::<f64>() / n as f64),
                })
            })
            .collect()
    }

    /// Sombra no chão, só onde não há boneco.
    fn no_chao(&self, s: &mut Sprite, q: &Posado, cam: Mat3, tela: &pintar::Tela, sr: f32, pitch: f32) {
        let (Some(p), true) = (&q.pose, self.sombra > 0) else { return };
        let pes = [Bone::FootL, Bone::FootR].map(|b| p[b as usize].a.y);
        let alto = (pes[0].min(pes[1]) - self.perna * 0.2).max(0.0) / self.perna;
        let k = (1.0 - alto * 0.5).clamp(0.45, 1.0);
        let c = cam * Vec3::new(p[0].a.x, 0.0, p[0].a.z);
        let (rx, ry) = (sr * k, sr * k * pitch.to_radians().sin().max(0.16));
        let (cx, cy) = (c.x + tela.ox, tela.oy - c.y);
        for y in (cy - ry) as i32 - 1..=(cy + ry) as i32 + 1 {
            for x in (cx - rx) as i32 - 1..=(cx + rx) as i32 + 1 {
                let d = ((x as f32 + 0.5 - cx) / rx).powi(2) + ((y as f32 + 0.5 - cy) / ry).powi(2);
                if d <= 1.0 && !s.opaque(x, y) {
                    s.set(x, y, self.sombra);
                }
            }
        }
    }

    /// Ordem de empilhar que mais se parece com o desenho completo: em cada par de camadas que se
    /// sobrepõem, fica por cima a que venceu em mais pixels.
    fn ordenar(&self, dono: &[u8], l: &[Sprite]) -> Vec<u8> {
        let n = l.len();
        // Peça alternativa ocupa o lugar da titular do mesmo encaixe e lado.
        let titular = |c: usize| (0..n).find(|&k| self.camadas[k].usada && self.camadas[k].encaixe == self.camadas[c].encaixe && self.camadas[k].lado == self.camadas[c].lado).unwrap_or(c);
        let prior = |c: usize| ENCAIXES.iter().position(|e| *e == self.camadas[c].encaixe).unwrap_or(ENCAIXES.len());
        let mut v: Vec<usize> = (1..n).filter(|&c| titular(c) == c).collect();
        v.sort_by_key(|&c| prior(c));
        let mut ganha = vec![0i32; n * n];
        for (i, &d) in dono.iter().enumerate() {
            let d = d as usize;
            if d < n && d > 0 {
                v.iter().filter(|&&c| c != d && l[c].px[i] != 0).for_each(|&c| ganha[d * n + c] += 1);
            }
        }
        for _ in 0..v.len() {
            for i in 0..v.len().saturating_sub(1) {
                let (a, b) = (v[i], v[i + 1]);
                if ganha[a * n + b] > ganha[b * n + a] {
                    v.swap(i, i + 1);
                }
            }
        }
        let mut o = vec![0u8];
        for t in v {
            o.push(t as u8);
            o.extend((1..n).filter(|&c| c != t && titular(c) == t).map(|c| c as u8));
        }
        o
    }
}

/// Empilha as camadas usadas, de trás para a frente. O corpo vem primeiro.
pub fn empilhar(l: &[Sprite], ordem: &[u8], usa: &[bool]) -> Sprite {
    let mut s = Sprite::new(l[0].w, l[0].h);
    for &c in ordem.iter().filter(|&&c| usa[c as usize]) {
        s.px.iter_mut().zip(&l[c as usize].px).filter(|(_, &q)| q != 0).for_each(|(p, q)| *p = *q);
    }
    s
}

/// Quadros de um clipe do próprio arquivo, sem o deslocamento constante. Velocidade negativa = não é loop.
#[allow(clippy::type_complexity)]
fn proprio(b: &Boneco, mov: &Mov) -> Res<(Vec<Vec<Affine3A>>, Vec<u32>, f32)> {
    let Mov::Arquivo(nome, quadros) = mov else { return Ok((vec![b.do_arquivo(None, 0.0)], vec![200], 0.0)) };
    let g = b.m.glb.as_ref().ok_or("o arquivo não tem animações")?;
    let a = g.anims.iter().find(|a| &a.name == nome).ok_or_else(|| format!("o arquivo não tem o movimento '{nome}'; tem: {}", g.anims.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", ")))?;
    let d = a.duration.max(0.05);
    let (i, z) = (b.do_arquivo(Some(a), 0.0), b.do_arquivo(Some(a), d));
    // O que anda é a raiz: o quadril ou a primeira junta.
    let raiz = b.esq.as_ref().and_then(|e| e.no[0]).or_else(|| b.m.juntas.iter().position(|&j| j)).unwrap_or(0);
    let r0 = b.norma.transform_point3(Vec3::from(b.m.nos[raiz].rep.translation));
    let anda = { let v = z[raiz].transform_point3(r0) - i[raiz].transform_point3(r0); Vec3::new(v.x, 0.0, v.z) };
    let abre: f32 = b.m.nos.iter().enumerate().filter(|(k, _)| b.m.juntas[*k] || !b.m.juntas.iter().any(|&j| j)).map(|(k, n)| { let p = b.norma.transform_point3(Vec3::from(n.rep.translation)); (z[k].transform_point3(p) - i[k].transform_point3(p) - anda).length() }).fold(0.0, f32::max);
    let ciclo = abre < b.altura * 0.03;
    let n = quadros.unwrap_or(((d / 0.1).round() as usize).clamp(4, 16)).max(1);
    let anda = if ciclo { anda } else { Vec3::ZERO };
    let l = (0..n)
        .map(|k| {
            let u = k as f32 / if ciclo { n } else { (n - 1).max(1) } as f32;
            let volta = Affine3A::from_translation(-anda * u);
            b.do_arquivo(Some(a), d * u).into_iter().map(|m| volta * m).collect()
        })
        .collect();
    let ms = ((d * 1000.0 / n as f32) as u32).max(20);
    let vel = if ciclo { anda.length() / d / b.perna.max(1.0) } else { -1.0 };
    Ok((l, vec![ms; n], vel))
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Quat;
    use pf_motion::glb::Glb;

    fn kay(n: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/mocap/kaykit").join(format!("{n}.glb"))
    }
    fn boneco(n: &str) -> Boneco {
        Boneco::novo(abrir(&kay(n)).unwrap(), Medida::Altura(80.0), [0.0; 3], &BTreeMap::new(), 1.0, |_| true).unwrap()
    }

    #[test]
    fn repouso_devolve_a_malha_do_arquivo() {
        for n in ["Mage", "Skeleton_Mage"] {
            let b = boneco(n);
            let e = b.esq.as_ref().expect("esqueleto humanoide");
            // Pose canônica desfeita: cada osso volta à orientação de repouso.
            let p: Pose = std::array::from_fn(|i| malha::Osso { a: e.pos[i], b: e.fim[i], r: e.al[i].inverse() });
            let m = e.matrizes(&p, None);
            let mut pior = 0.0f32;
            for o in &b.m.objetos {
                for ((v, j), w) in o.p.iter().zip(&o.j).zip(&o.w) {
                    let q: Vec3 = (0..4).map(|k| m[e.de_no[j[k] as usize]].transform_point3(*v) * w[k]).sum();
                    pior = pior.max((q - *v).length());
                }
            }
            assert!(pior < 0.01, "{n}: vértice saiu {pior} px do lugar");
            // O esquerdo do personagem fica em +X, ele está em pé e com os pés no chão.
            assert!(e.pos[Bone::ArmL as usize].x > 0.0 && e.pos[Bone::Head as usize].y > e.pos[0].y, "{n}: {:?}", e.pos);
            let chao = b.m.objetos.iter().filter(|o| o.rigido.is_none()).flat_map(|o| &o.p).map(|p| p.y).fold(f32::MAX, f32::min);
            assert!(chao.abs() < 0.8, "{n}: chão em {chao}");
        }
    }

    #[test]
    fn clipe_convertido_bate_com_o_do_arquivo() {
        let b = boneco("Mage");
        let e = b.esq.as_ref().unwrap();
        let g = Glb::parse(&std::fs::read(kay("Mage")).unwrap()).unwrap();
        for (clipe, lim) in [("Walking_A", 2.5), ("1H_Melee_Attack_Chop", 3.0), ("Spellcast_Shoot", 3.0)] {
            let t = pf_motion::retarget::from_glb(&g, clipe).unwrap();
            let a = g.anim(clipe).unwrap();
            for k in 0..8 {
                let x = a.duration * k as f32 / 8.0;
                let q = t.at(x);
                let f = pf_motion::ClipFrame { root: q.hip - Vec3::Y, rot: q.rot, ..Default::default() };
                let c = Clip { name: clipe.into(), looped: false, frames: vec![f], events: vec![], speed: 0.0, source: String::new() };
                let p = e.posar(b.perna, &c, [&None, &None])[0];
                let m = b.do_arquivo(Some(a), x);
                let quadril = m[e.no[0].unwrap()].transform_point3(e.pos[0]);
                // Mãos e cabeça em relação ao quadril, em pixels de um boneco de 80 px.
                for o in [Bone::Head, Bone::HandL, Bone::HandR, Bone::ForearmL, Bone::ForearmR] {
                    let no = e.no[o as usize].unwrap();
                    let real = m[no].transform_point3(e.pos[o as usize]) - quadril;
                    let meu = p[o as usize].a - p[0].a;
                    assert!((real - meu).length() < lim, "{clipe} t={x:.2} {:?}: {:.2} px de diferença ({real} e {meu})", o, (real - meu).length());
                    let r = Quat::from_mat3(&Mat3::from(m[no].matrix3)).normalize();
                    let ang = r.angle_between(p[o as usize].r * e.al[o as usize]).to_degrees();
                    assert!(ang < 6.0, "{clipe} t={x:.2} {o:?}: girado {ang:.1} graus");
                }
            }
        }
    }

    #[test]
    fn camadas_empilhadas_refazem_o_personagem() {
        let mut f = Ficha::do_arquivo(&kay("Mage"), true, &["2H_Staff".into()]).unwrap();
        f.altura = 80.0;
        let c = Conjunto::novo(&f, Path::new("")).unwrap();
        for e in ["corpo", "calcas", "botas_e", "botas_d", "peitoral", "luvas_e", "luvas_d", "capacete", "capa", "2h_staff"] {
            assert!(c.camadas.iter().any(|k| k.nome == e && (k.triangulos > 0)), "faltou '{e}': {:?}", c.camadas.iter().map(|c| (&c.nome, c.triangulos)).collect::<Vec<_>>());
        }
        let r = c.animar("parado", &Mov::Parado, &[0.0, 90.0, 180.0], &VolOpt::default(), true).unwrap();
        for d in &r {
            assert!(d.fiel[0] > 0.90 && d.fiel[1] > 0.7, "peça certa em {:.1}% e tom igual em {:.1}%", d.fiel[0] * 100.0, d.fiel[1] * 100.0);
            let t = &d.completo.frames[0].sprite;
            assert!(d.camadas.iter().all(|a| (a.frames[0].sprite.w, a.frames[0].sprite.h) == (t.w, t.h) && a.pivot == d.completo.pivot));
        }
    }

    /// Modelo pronto não se conserta por aqui: friso branco no meio do aço é estampa, não peça atravessada.
    #[test]
    fn modelo_pronto_sai_sem_defeito() {
        let anda = pf_motion::retarget::from_glb(&Glb::parse(&std::fs::read(kay("Mage")).unwrap()).unwrap(), "Walking_A").unwrap();
        let frames = (0..6).map(|k| { let q = anda.at(anda.duration() * k as f32 / 6.0); pf_motion::ClipFrame { root: q.hip - Vec3::Y, rot: q.rot, ..Default::default() } }).collect();
        let c = Clip { name: "walk".into(), looped: true, frames, events: vec![], speed: 0.0, source: String::new() };
        for n in ["Knight", "Barbarian"] {
            for (altura, separar) in [(64.0, false), (80.0, true)] {
                let f = Ficha { altura, ..Ficha::do_arquivo(&Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../assets/modelos3d/{n}.glb")), separar, &[]).unwrap() };
                let r = Conjunto::novo(&f, Path::new("")).unwrap().animar("walk", &Mov::Clipe(c.clone()), &crate::DIRECOES.map(|d| d.1), &VolOpt::default(), separar).unwrap();
                let l: Vec<&crate::rosto::Defeito> = r.iter().flat_map(|d| &d.defeitos).collect();
                assert!(l.is_empty(), "{n} {altura}: {l:?}");
            }
        }
    }

    #[test]
    fn nome_de_forma_traz_a_espelhada_e_mais_nada() {
        assert!(casa_forma("pe", "pe") && casa_forma("pe", "pe_r") && !casa_forma("pe", "perna") && casa_forma("pe*", "perna"));
        assert_eq!(encaixe_do_nome("Knight_Helmet"), Some("capacete"));
        assert_eq!(encaixe_do_nome("Barbarian_Round_Shield"), Some("escudo"));
        assert_eq!(encaixe_do_nome("vanguard_Mesh"), None);
    }

    #[test]
    fn arma_de_outro_arquivo_vai_em_pe_na_mao() {
        // Barra deitada em X, em centímetros e longe da origem: tudo o que costuma vir errado.
        let d = std::env::temp_dir().join(format!("pf_volume_arma_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let v: String = (0..8).map(|i| format!("v {} {} {}\n", if i & 1 == 0 { 300.0 } else { 420.0 }, if i & 2 == 0 { -4.0 } else { 4.0 }, if i & 4 == 0 { -2.0 } else { 2.0 })).collect();
        std::fs::write(d.join("barra.obj"), format!("o barra\n{v}f 5 6 8 7\nf 2 1 3 4\nf 1 5 7 3\nf 6 2 4 8\nf 7 8 4 3\nf 1 2 6 5\n")).unwrap();
        let f: Ficha = serde_json::from_value(serde_json::json!({"altura": 80, "corpo": {"arquivo": kay("Mage")}, "pecas": [{"nome": "barra", "encaixe": "arma", "arquivo": "barra.obj"}]})).unwrap();
        let c = Conjunto::novo(&f, &d).unwrap();
        assert!(c.avisos.iter().any(|a| a.starts_with("barra:") && a.contains("em pé") && a.contains("escala") && a.contains("cabo")), "{:?}", c.avisos);
        let clip = Clip { name: "idle".into(), looped: true, frames: vec![pf_motion::ClipFrame { ms: 100, ..Default::default() }], events: vec![], speed: 0.0, source: String::new() };
        let r = c.animar("idle", &Mov::Clipe(clip), &[0.0], &VolOpt { pitch: 0.0, ..Default::default() }, true).unwrap();
        let b = r[0].camadas[1].frames[0].sprite.bbox().expect("a arma aparece");
        assert!(b.h() > b.w() * 2 && (25..60).contains(&b.h()), "{b:?}");
        // Mão direita do personagem: metade esquerda da tela.
        assert!((b.x0 + b.x1) / 2 < r[0].completo.pivot.0, "{b:?}");
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn peca_descrita_veste_por_cima_sem_apagar_o_corpo() {
        let d = std::env::temp_dir().join(format!("pf_volume_short_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let short = serde_json::json!({"nome": "short", "perna": 40, "paleta": {"colors": ["#101018", "#3a3f58", "#6c7899"], "ramps": [{"name": "pano", "idx": [1, 2, 3, 3]}]},
            "formas": [{"nome": "short", "tipo": "tubo", "ossos": ["thigh_l"], "rampa": "pano", "perfil": [[0.0, 4.0, 4.0], [1.0, 4.0, 4.0]], "espelha": true}]});
        std::fs::write(d.join("short.json"), short.to_string()).unwrap();
        // Área do corpo sem a peça, com ela por cima (sem manequim) e no lugar da calça (manequim por baixo).
        let area = |manequim: &str, pecas: serde_json::Value| -> f32 {
            let f: Ficha = serde_json::from_value(serde_json::json!({"altura": 80, "corpo": {"arquivo": kay("Mage"), "manequim": manequim}, "pecas": pecas})).unwrap();
            let c = Conjunto::novo(&f, &d).unwrap();
            c.partes.iter().filter(|p| p.camada == 0).flat_map(|q| q.tri.iter().map(|t| { let [a, b, d] = t.map(|i| q.p[i as usize]); (b - a).cross(d - a).length() * 0.5 })).sum()
        };
        let p = serde_json::json!([{"nome": "short", "encaixe": "calcas", "modelo": "short.json"}]);
        let (inteiro, por_cima, no_lugar) = (area("nao", serde_json::json!([])), area("nao", p.clone()), area("auto", p));
        assert!((por_cima / inteiro - 1.0).abs() < 0.002 && no_lugar < inteiro * 0.95, "{inteiro} {por_cima} {no_lugar}");
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn arma_do_catalogo_muda_de_tamanho_e_recusa_giro() {
        let monta = |mais: serde_json::Value| {
            let mut p = serde_json::json!({"nome": "espada", "encaixe": "arma", "catalogo": "espada"});
            p.as_object_mut().unwrap().extend(mais.as_object().unwrap().clone());
            Conjunto::novo(&serde_json::from_value(serde_json::json!({"altura": 80, "corpo": {"arquivo": kay("Mage")}, "pecas": [p]})).unwrap(), Path::new(""))
        };
        let tinta = |c: Conjunto| {
            let k = c.camadas.iter().position(|k| k.nome == "espada").unwrap();
            c.animar("parado", &Mov::Parado, &[90.0], &VolOpt::default(), true).unwrap()[0].camadas[k].frames[0].sprite.px.iter().filter(|p| **p != 0).count()
        };
        let (normal, meia) = (tinta(monta(serde_json::json!({})).unwrap()), tinta(monta(serde_json::json!({"escala": 0.5})).unwrap()));
        assert!(meia > 5 && meia * 10 < normal * 5, "{normal} {meia}");
        assert!(monta(serde_json::json!({"gira": [0, 90, 0]})).is_err_and(|e| e.contains("segura_r") && e.contains("escala")));
    }

    #[test]
    fn cor_da_peca_nao_vaza_para_as_outras() {
        let f = |cores: serde_json::Value| -> Ficha {
            serde_json::from_value(serde_json::json!({"altura": 60, "corpo": {"arquivo": kay("Mage")}, "pecas": [{"nome": "chapeu", "encaixe": "capacete", "cores": cores}, {"nome": "roupa", "encaixe": "peitoral"}]})).unwrap()
        };
        let c = Conjunto::novo(&f(serde_json::json!({"#4e4b75": {"cor": "#d9a13b"}})), Path::new("")).unwrap();
        let nova = c.pal.ramps.iter().find(|r| r.name.starts_with("chapeu_")).expect("rampa da peça").idx.clone();
        let r = c.animar("parado", &Mov::Parado, &[0.0], &VolOpt::default(), true).unwrap();
        let usa = |k: usize| r[0].camadas[k].frames[0].sprite.px.iter().filter(|p| nova[1..].contains(p)).count();
        let i = |n: &str| c.camadas.iter().position(|k| k.nome == n).unwrap();
        assert!(usa(i("chapeu")) > 100 && usa(i("roupa")) == 0 && usa(0) == 0);
        assert!(Conjunto::novo(&f(serde_json::json!({"lilas": {}})), Path::new("")).is_err_and(|e| e.contains("lilas") && e.contains("roxo")));
    }
}

/// O pixel `i` cai sobre a cabeça do modelo importado?
fn na_cabeca(h: &crate::malha::Osso, cam: Mat3, t: &pintar::Tela, i: usize) -> bool {
    let (meio, raio) = (cam * h.a.lerp(h.b, 0.5), (h.b - h.a).length() * 0.52);
    Vec2::new((i % t.w) as f32 + 0.5 - t.ox - meio.x, t.oy - (i / t.w) as f32 - 0.5 - meio.y).length() < raio
}
