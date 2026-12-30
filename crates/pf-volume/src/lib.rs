//! Personagem volumétrico: a IA descreve o corpo em JSON (formas presas a ossos) e o programa
//! desenha em pixel art por qualquer ângulo de câmera, com qualquer luz, em todas as ações.

mod bicho;
mod bracos;
mod achar;
mod adereco;
mod armas;
mod autorig;
mod cabeca;
mod cabeca3d;
mod conjunto;
mod criar;
mod empunha;
mod equipamentos;
mod esqueleto;
mod fiel;
mod figura;
mod frase;
mod importar;
mod inteiro;
mod leitura;
mod item;
mod jeito;
mod malha;
mod modelo;
mod nomes;
mod objetos;
mod oficios;
mod pintar;
mod racas;
mod rastro;
mod receitas;
mod rosto;
mod tinta;

pub use bicho::{animar_bicho, criar_bicho, ler_frase_de_bicho, medidas_do_plano, movimentos_do_plano, mudar_bicho, nomes_das_especies, ossos_do_plano, outros_nomes, so_a_cabeca, temas, Bicho, BichoOpt, FraseBicho, Olho, Parte, PedidoBicho, Risco, Zona, ADORNOS, ESPECIES, MAX_CORES, NIVEIS, PLANOS, PORTES_DE_BICHO, TIPOS_DE_OLHO, TIPOS_DE_PARTE, TIRAVEIS};
pub use conjunto::{empilhar, encaixe_do_nome, limpo, Camada, Conjunto, Corte, Direcao, Ficha, FichaCorpo, FichaPeca, FichaTinta, Mov, ENCAIXES};
pub use achar::Marcos;
pub use cabeca3d::{opcoes as opcoes_da_cabeca, Barba, Cabeca3D, Cabelo, Olhos};
pub use armas::{arma_serve, fora_do_catalogo, golpes_da_arma, pede_arma, Empunhado, ARMAS, ESCUDOS};
pub use jeito::adjetivos;
pub use criar::{altura_da_raca, PESSOA, pele_da_raca, roupa_comum, cor, criar, Criado, Item, Pedido, CORES, PECAS, PORTES};
pub use frase::{ler_frase, Frase};
pub use oficios::nomes_dos_oficios;
pub use nomes::{achar as achar_nome, limpar as limpar_nome, parecido as nome_parecido};
pub use fiel::{resumir as resumir_fidelidade, Medida as Fidelidade, Prova, Relatorio};
pub use figura::{Contorno, Vulto};
pub use item::{descrever, entender_item, ler_na_mao, itens, Icone, ItemDescrito, ItemOpt, NaMao, Passo, Pedir, VivoDito, CAMPOS, NA_MAO};
pub use racas::{nomes_das_racas, raca, Raca, RACAS};
pub use receitas::ITENS;
pub use rosto::Defeito;
pub use tinta::{rampa, Tinta};
pub use modelo::{CabecaPintada, Corpo, Decalque, Forma, Modelo, PoseBraco, Segura, Vista, Vivo};
use pf_core::{Anim, AnimEvent, Frame, Palette, Rect, Res, Sprite};
use glam::Mat3;
use pf_motion::{Bone, Clip, ClipFrame, Vec3};
use rayon::prelude::*;
use std::sync::Arc;

/// Oito direções no sentido em que o personagem olha na tela (s = para o observador).
pub const DIRECOES: [(&str, f32); 8] = [("s", 0.0), ("se", 45.0), ("e", 90.0), ("ne", 135.0), ("n", 180.0), ("no", -135.0), ("o", -90.0), ("so", -45.0)];

#[derive(Clone, Copy, Debug)]
pub struct Luz {
    /// Azimute (0 = da câmera, 90 = da direita da tela) e elevação em graus.
    pub az: f32,
    pub el: f32,
}
impl Luz {
    pub fn direcao(&self) -> Vec3 {
        let (a, e) = (self.az.to_radians(), self.el.to_radians());
        Vec3::new(a.sin() * e.cos(), e.sin(), a.cos() * e.cos()).normalize()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct VolOpt {
    pub luz: Luz,
    /// Inclinação da câmera: 0 = de lado, 35 = visão 3/4 de cima.
    pub pitch: f32,
    /// Quanto uma parte escurece a outra ao fazer sombra (0 a 1).
    pub sombra: f32,
    /// Luz de preenchimento: clareia o que está virado para a câmera. Modelos prontos usam para o
    /// rosto e o peito saírem na cor da textura; nos personagens descritos as rampas já contam com zero.
    pub preenche: f32,
    pub traco: Traco,
}
impl Default for VolOpt {
    fn default() -> Self {
        VolOpt { luz: Luz { az: -40.0, el: 50.0 }, pitch: 20.0, sombra: 0.85, preenche: 0.0, traco: Traco::default() }
    }
}

/// Como o desenho fecha as formas. O padrão é o de personagem; ícone usa o seu.
#[derive(Clone, Copy, Debug)]
pub struct Traco {
    /// Contorno no último pixel de dentro da silhueta.
    pub borda: bool,
    /// Px de profundidade a partir dos quais uma peça ganha linha escura atrás de outra.
    pub degrau: f32,
    /// Junta pixel solto ao grupo vizinho.
    pub limpa: bool,
}
impl Default for Traco {
    fn default() -> Self {
        Traco { borda: true, degrau: 3.2, limpa: true }
    }
}

/// Cabeça descrita pronta para desenhar, com o que ela acrescenta ao corpo.
struct Cabeca {
    rosto: rosto::Rosto,
    /// Só faz sombra: é a dona dos pixels da cabeça.
    forma: usize,
    /// Rabo de cavalo e tranças.
    soltas: std::ops::Range<usize>,
}

/// Monta a cabeça de `m.cabeca_3d`. As formas rígidas presas à cabeça (chapéu, elmo) entram no desenho
/// dela e somem do corpo; o pescoço, o rabo de cavalo e as tranças entram em `formas`.
fn montar_cabeca(m: &Modelo, acao: &str, formas: &mut Vec<Forma>, pal: &mut Palette) -> Res<Option<Cabeca>> {
    let Some(d) = &m.cabeca_3d else { return Ok(None) };
    let mut c = cabeca3d::montar(d, m.perna, m.corpo.cabeca * m.perna)?;
    let rampa = |pal: &Palette, n: &str| pal.ramps.iter().find(|r| r.name == n).map(|r| r.idx.clone()).unwrap_or_default();
    // Cores do rosto a partir das rampas do personagem.
    let na = |pal: &Palette, n: &str, de_cima: usize| -> Option<pf_core::color::Rgb> { let r = rampa(pal, n); (!r.is_empty()).then(|| pal.rgb(r[r.len().saturating_sub(de_cima)])) };
    let pele = na(pal, &c.rampas[0], 2).ok_or("cabeca_3d: rampa da pele vazia")?;
    c.cores.pele = pele;
    // Lábio: avermelhado em pele de gente; em pele verde ou cinza, um tom mais escuro dela mesma.
    let [l, k, h] = pf_core::color::oklch(pele);
    c.cores.boca = if (15.0..100.0).contains(&h) { pf_core::color::oklch_to_rgb(l * 0.56, k.max(0.10), 28.0) } else { pf_core::color::oklch_to_rgb(l * 0.45, k.clamp(0.061, 0.10), h) };
    let careca = matches!(d.cabelo.estilo.as_str(), "" | "careca");
    c.cores.sobrancelha = if careca && matches!(d.barba.estilo.as_str(), "" | "nenhuma") { na(pal, &c.rampas[0], 4) } else { na(pal, &c.rampas[if careca { 2 } else { 1 }], 3) };
    let mut tintas = conjunto::tintas_do_rosto(pal, &c.cores, &c.rampas[0]);
    if c.estilo.rubor || c.estilo.boca == "aberta" {
        let [l, k, h] = pf_core::color::oklch(pele);
        tintas.rubor = pal.ensure(pf_core::color::oklch_to_rgb(l * 0.90, k * 1.35 + 0.02, h - 16.0), 0.012);
    }
    for (cor, onde) in [(c.acesas.olho, &mut tintas.aceso), (c.acesas.nariz, &mut tintas.nariz), (c.acesas.argola, &mut tintas.argola)] {
        if let Some(x) = cor {
            *onde = pal.ensure(x, 0.012);
        }
    }
    let mut materiais: Vec<rosto::Material> = c.rampas.iter().enumerate().map(|(i, r)| rosto::Material { rampa: rampa(pal, r), pele: i == 0 || i == cabeca3d::FOCINHO, ..Default::default() }).collect();
    let mut pecas = std::mem::take(&mut c.pecas);
    let parada: malha::Pose = [malha::Osso { a: Vec3::ZERO, b: Vec3::Y, r: pf_motion::Quat::IDENTITY }; pf_motion::BONES];
    let quieto = Clip { name: acao.into(), looped: false, frames: vec![Default::default()], events: vec![], speed: 0.0, source: String::new() };
    for (i, f) in formas.iter_mut().enumerate().filter(|(_, f)| cabeca3d::rigida(f) && modelo::na_acao(&f.acoes, acao)) {
        let Some(g) = malha::montar(std::slice::from_ref(f), m, &[parada], &quieto).pop().and_then(|mut v| v.pop()) else { continue };
        pecas.push(cabeca3d::enfeite(f, &g, materiais.len(), 1000 + i as u32));
        for r in [Some(&f.rampa), f.orla.as_ref().map(|o| &o.0)] {
            materiais.push(rosto::Material { rampa: rampa(pal, r.unwrap_or(&f.rampa)), tom: f.tom, pele: false, metal: f.metal });
        }
        f.oculta = true;
    }
    cabeca3d::amassar(&mut pecas, c.marcos.olhos[0].dentro[1], c.marcos.meia);
    // O pescoço é do corpo; o cabelo que balança é da cabeça.
    c.soltas.sort_by_key(|f| f.nome != "pescoco_3d");
    let soltas = formas.len() + 1..formas.len() + c.soltas.len();
    formas.extend(c.soltas);
    let forma = formas.len();
    formas.push(Forma { nome: "cabeca_3d".into(), tipo: "malha".into(), ossos: vec!["head".into()], rampa: c.rampas[0].clone(), oculta: true, ..Default::default() });
    let mut r = rosto::Rosto::novo(c.marcos, tintas, pecas, materiais);
    r.estilo = c.estilo;
    Ok(Some(Cabeca { rosto: r, forma, soltas }))
}

/// Rampa do rastro de golpe, garantida na paleta em todas as ações para que ela seja sempre a mesma.
/// Vazia quando o personagem não tem arma ou pediu para não ter rastro.
fn rampa_do_rastro(m: &Modelo, pal: &mut Palette) -> Res<Vec<u8>> {
    if m.rastro == "nao" || !m.formas.iter().any(|f| f.ossos.first().is_some_and(|o| o == "weapon_r")) {
        return Ok(vec![]);
    }
    let k = pf_vfx::ensure_ramp(pal, if matches!(m.rastro.as_str(), "" | "pancada") { "aco" } else { &m.rastro })?;
    Ok(pal.ramps[k].idx.clone())
}

/// A luz pedida com os ajustes que o próprio modelo traz.
fn luz_do_modelo(m: &Modelo, o: &VolOpt) -> VolOpt {
    VolOpt { preenche: m.preenche.unwrap_or(o.preenche).clamp(0.0, 0.6), sombra: m.sombra_propria.unwrap_or(o.sombra).clamp(0.0, 1.0), ..*o }
}

/// Confere o rosto de `cabeca_3d` nas 8 direções: medidas, tamanho do olho em px e defeitos (vazio =
/// aprovado). `None`: o personagem não usa `cabeca_3d`. `cresce`: em palavras, como quem pediu o personagem
/// deixa o rosto tantas vezes maior; sem isso, o conserto fala dos campos do modelo.json.
pub fn conferir_rosto(m: &Modelo, o: &VolOpt, cresce: Option<&dyn Fn(f32) -> String>) -> Res<Option<(Marcos, [i32; 2], Vec<Defeito>)>> {
    m.validar()?;
    let mut pal = m.palette()?;
    let Some(c) = montar_cabeca(m, "idle", &mut m.abertas(), &mut pal)? else { return Ok(None) };
    let atual = m.cabeca_3d.as_ref().map_or(0.0, |d| if d.altura > 0.0 { d.altura } else { m.corpo.cabeca * m.perna });
    let no_modelo = |k: f32| format!("cabeca_3d.altura {:.0} (agora {atual:.0} px), ou perna {:.0} para crescer o personagem todo", (atual * k).ceil(), (m.perna * k).ceil());
    let l = c.rosto.conferir((o.pitch - 22.0).clamp(0.0, 40.0), o.luz.direcao(), u32::MAX, &pal, cresce.unwrap_or(&no_modelo));
    Ok(Some((c.rosto.marcos.clone(), c.rosto.olho_px(), l)))
}

/// Giro da câmera num quadro. A queda já vem virada para quem olha de frente; vista de outro lado, o corpo
/// acabaria com os pés ou a cabeça para a câmera, um borrão. Cada direção troca esse giro pelo que deita o corpo
/// de través na tela dela.
fn giro_no_quadro(dir: f32, q: &ClipFrame) -> f32 {
    if q.giro == 0.0 {
        return dir;
    }
    dir + q.giro.abs() * ate(dir, 90.0 * q.giro.signum()) / 90.0 - q.giro
}

/// Graus, com sinal, do giro `dir` até `alvo`.
fn ate(dir: f32, alvo: f32) -> f32 {
    (alvo - dir + 540.0).rem_euclid(360.0) - 180.0
}

/// Na queda, as direções que terminam viradas para a esquerda da tela usam o movimento espelhado: dos dois lados
/// o rosto do caído fica para quem olha. `None`: a ação não tem queda.
fn queda_espelhada(clip: &Clip) -> Option<Clip> {
    clip.frames.iter().any(|f| f.giro > 0.0).then(|| espelhar(clip))
}

/// Junta duas listas na ordem de `esquerda`.
fn intercalar<T>(direita: Vec<T>, esquerda: Vec<T>, qual: &[bool]) -> Vec<T> {
    let (mut d, mut e) = (direita.into_iter(), esquerda.into_iter());
    qual.iter().filter_map(|&k| if k { e.next() } else { d.next() }).collect()
}

/// Direções cuja queda fica virada para a esquerda.
fn vira_esquerda(giros: &[f32]) -> Vec<bool> {
    giros.iter().map(|&g| ate(g, -90.0).abs() < ate(g, 90.0).abs()).collect()
}

fn camera(pitch: f32, giro: f32) -> Mat3 {
    Mat3::from_rotation_x(pitch.to_radians()) * Mat3::from_rotation_y(giro.to_radians())
}

/// Corpo parado, à espera: é nele que se decide como cada arma fica na mão.
fn quieto() -> Clip {
    Clip { name: "idle".into(), looped: true, frames: vec![Default::default()], events: vec![], speed: 0.0, source: String::new() }
}

/// Gera a ação em cada direção pedida (graus de giro). As malhas são montadas uma vez só.
pub fn animar(m: &Modelo, clip: &Clip, giros: &[f32], o: &VolOpt) -> Res<(Vec<Anim>, Palette)> {
    animar_e_conferir(m, clip, giros, o).map(|(l, p)| (l.into_iter().map(|x| x.0).collect(), p))
}

/// Como `animar`, com o que se quebrou no corpo em cada direção: parte solta no ar ou reduzida a contorno.
pub fn animar_e_conferir(m: &Modelo, clip: &Clip, giros: &[f32], o: &VolOpt) -> Res<(Vec<(Anim, Vec<Defeito>)>, Palette)> {
    let qual = vira_esquerda(giros);
    if let Some(e) = queda_espelhada(clip).filter(|_| qual.contains(&true)) {
        let so = |k: bool| giros.iter().zip(&qual).filter(|q| *q.1 == k).map(|q| *q.0).collect::<Vec<f32>>();
        let ((a, p), (b, _)) = (animar_e_conferir(m, clip, &so(false), o)?, animar_e_conferir(m, &e, &so(true), o)?);
        return Ok((intercalar(a, b, &qual), p));
    }
    m.validar()?;
    let o = &luz_do_modelo(m, o);
    if clip.frames.is_empty() {
        return Err(format!("clipe '{}' sem quadros", clip.name));
    }
    let mut pal = m.palette()?;
    for v in &m.vivos {
        if !pal.ramps.iter().any(|r| r.name == v.rampa) {
            pf_vfx::ensure_ramp(&mut pal, &v.rampa)?;
        }
    }
    let mut m = m.clone();
    m.vivos.retain(|v| modelo::na_acao(&v.acoes, &clip.name));
    let m = &m;
    let clip = &if m.conjura_l && (clip.name.starts_with("cast") || clip.name == "throw") { espelhar(clip) } else { clip.clone() };
    let mut formas = m.abertas();
    let mut cabeca = montar_cabeca(m, &clip.name, &mut formas, &mut pal)?;
    // Por último: as cores de efeito não mudam as do personagem.
    let risco = rampa_do_rastro(m, &mut pal)?;
    let clarao = pal.clarao();
    if let Some(c) = &mut cabeca {
        c.rosto.preenche = o.preenche;
    }
    let cabeca = cabeca;
    let pose = malha::posar(m, clip);
    let mut grades = malha::montar(&formas, m, &pose, clip);
    if let Some(c) = &cabeca {
        // A cabeça desenhada continua fazendo sombra no corpo.
        for (g, p) in grades.iter_mut().zip(&pose) {
            let h = &p[Bone::Head as usize];
            for q in c.rosto.pecas().iter().filter(|q| q.corpo) {
                g.push(malha::Grade { forma: c.forma, nu: 0, nv: 0, volta: false, p: q.p.iter().map(|&v| h.a + h.r * v).collect(), l: vec![], n: q.n.iter().map(|&n| h.r * n).collect(), dois_lados: true, tri: Some(Arc::new(q.tri.clone())), cor: None });
            }
        }
    }
    // Armas nas mãos, medidas com o corpo parado.
    let na_mao = |g: &malha::Grade, b: Bone| formas[g.forma].ossos.first().is_some_and(|o| o == b.name());
    let espera = quieto();
    let em_repouso = malha::posar(m, &espera);
    let parado = malha::montar(&formas, m, &em_repouso, &espera).remove(0);
    let (pega, pega_parada) = (pose.iter().map(bracos::na_pega).collect::<Vec<_>>(), bracos::na_pega(&em_repouso[0]));
    let armas: Vec<empunha::Arma> = [(Bone::WeaponR, &m.segura_r), (Bone::WeaponL, &m.segura_l)]
        .into_iter()
        .filter_map(|(b, s)| empunha::Arma::nova(b, &pega_parada[b as usize], &parado.iter().filter(|g| na_mao(g, b)).collect::<Vec<_>>(), s.as_ref()))
        .collect();
    // O rastro também guia a escolha do golpe em cada direção: existe mesmo quando não é para desenhar.
    let rastros: Vec<rastro::Rastro> = [Bone::WeaponR, Bone::WeaponL]
        .into_iter()
        // A mão esquerda só golpeia com uma arma em cada mão; o escudo não corta.
        .filter(|b| *b == Bone::WeaponR || clip.name == "attack_dagger")
        .filter_map(|b| {
            let malhas: Vec<Vec<&malha::Grade>> = grades.iter().map(|g| g.iter().filter(|g| na_mao(g, b)).collect()).collect();
            rastro::Rastro::novo(clip, &pega, &malhas, armas.iter().find(|a| a.osso == b), m.rastro == "pancada")
        })
        .collect();
    let contorno = pal.ramps.iter().position(|r| r.name == m.contorno);
    let partes = inteiro::Partes::novas(&formas, &pal, contorno, &|i| !formas[i].solta && !formas[i].ossos.first().is_some_and(|b| b.starts_with("weapon")), &|_| None);
    // Com a cabeça pintada, as formas dela só fazem sombra.
    let sem_cabeca: Vec<Forma> = match &m.cabeca_pintada {
        Some(c) => formas.iter().map(|f| Forma { oculta: c.formas.contains(&f.nome), ..f.clone() }).collect(),
        None => vec![],
    };
    let da_cabeca = |&f: &u16| f != pintar::VAZIO && (cabeca.as_ref().is_some_and(|c| c.forma == f as usize) || formas[f as usize].ossos.first().is_some_and(|b| b == "head"));
    // Grades do quadro `f` vistas de `cam`: a arma como o punho a mostra, e o que pende da cabeça saindo do lugar
    // em que ela é desenhada.
    let no_lugar = |f: usize, cam: Mat3, giro: f32, t: (f32, f32), jeitos: &[Vec<empunha::Jeito>], braco: &[Vec<malha::Grade>]| -> Vec<std::borrow::Cow<malha::Grade>> {
        grades[f]
            .iter()
            .map(|g| {
                if let Some(b) = braco.get(f).and_then(|l| l.iter().find(|b| b.forma == g.forma)) {
                    return std::borrow::Cow::Owned(b.clone());
                }
                if let Some(k) = armas.iter().position(|a| na_mao(g, a.osso)) {
                    return std::borrow::Cow::Owned(jeitos[k][f].grade(g, formas[g.forma].mola > 0.0));
                }
                let Some(raiz) = cabeca.as_ref().and_then(|_| malha::pende_da_cabeca(&formas[g.forma])).filter(|_| g.nu > 0) else { return std::borrow::Cow::Borrowed(g) };
                let la = rosto::onde(raiz, &pose[f][Bone::Head as usize], cam, giro, o.pitch, t);
                let ca = cam * (g.p[..g.nu].iter().copied().sum::<Vec3>() / g.nu as f32);
                let falta = cam.transpose() * Vec3::new(la.0 - (ca.x + t.0), t.1 - ca.y - la.1, 0.0);
                let mut g = g.clone();
                g.p.iter_mut().for_each(|p| *p += falta);
                std::borrow::Cow::Owned(g)
            })
            .collect()
    };
    let n = clip.frames.len();
    let tiro = clip.events.iter().find(|e| e.name == "projetil").map(|e| e.frame);
    let nivel = |f: usize, v: &Vivo| -> f32 {
        if v.tipo == "disparo" {
            return tiro.map_or(0.0, |t| if f == t { 1.0 } else if f == t + 1 { 0.4 } else { 0.0 });
        }
        let t = f as f32 / (n - 1).max(1) as f32;
        let na_mao = v.osso == if m.conjura_l { "hand_l" } else { "hand_r" };
        match (clip.name.as_str(), tiro) {
            ("death", _) => 1.0 - ((t - 0.25) / 0.5).clamp(0.0, 1.0),
            (a, Some(e)) if na_mao && a.starts_with("cast") => match f as i32 - e as i32 {
                i32::MIN..=-1 => 1.0,
                0 | 1 if n > e + 2 => 0.0,
                d => (0.25 + 0.75 * d as f32 / (n - 1 - e).max(1) as f32).min(1.0),
            },
            _ => 1.0,
        }
    };
    // O quadro em que a arma precisa se ler: o do contato, no golpe dela, e o primeiro com o corpo à espera.
    let no_golpe = clip.events.iter().find(|e| clip.name.starts_with("attack") && matches!(e.name.as_str(), "golpe" | "projetil")).map(|e| e.frame).filter(|&f| f < n);
    let medida = no_golpe.or((clip.name == "idle").then_some(0));
    let altura = m.perna * (1.05 + m.corpo.espinha + m.corpo.peito) + m.cabeca_3d.as_ref().map(|c| c.altura).filter(|h| *h > 0.0).unwrap_or(m.corpo.cabeca * m.perna);
    let out = giros
        .par_iter()
        .map(|&dir| -> Res<(Anim, Vec<Defeito>)> {
            let giros: Vec<f32> = clip.frames.iter().map(|q| giro_no_quadro(dir, q)).collect();
            let cams: Vec<Mat3> = giros.iter().map(|&g| camera(o.pitch, g)).collect();
            // Para onde o corpo olha na tela, contando o que já girou no próprio movimento.
            let corpo: Vec<f32> = giros.iter().zip(&clip.frames).map(|(g, q)| g + q.giro).collect();
            // Como cada arma fica na mão nesta direção, e o rastro que ela deixa.
            let mut rastros: Vec<rastro::Rastro> = rastros.iter().map(|r| r.girar(glam::Quat::IDENTITY)).collect();
            let mut jeitos: Vec<Vec<empunha::Jeito>> = vec![];
            // Quanto do rosto cada arma tapa no quadro em que ela é medida.
            let mut tapa: Vec<f32> = vec![];
            for a in &armas {
                let cam0 = camera(o.pitch, dir);
                let dela = |l: &[malha::Grade]| -> Vec<usize> { (0..l.len()).filter(|&i| na_mao(&l[i], a.osso)).collect() };
                // O corpo sem esta arma, à espera ou num quadro da ação.
                let sem_ela = |f: Option<usize>| -> empunha::Corpo {
                    let (l, p, cam, giro) = f.map_or((&parado, &em_repouso[0], cam0, dir), |f| (&grades[f], &pose[f], cams[f], corpo[f]));
                    let resto: Vec<&malha::Grade> = l.iter().filter(|g| !na_mao(g, a.osso)).collect();
                    let raio = cabeca.as_ref().map_or(0.0, |c| c.rosto.raio());
                    let tela = empunha::tela(resto.iter().copied(), cam, a, &p[a.osso as usize], cam * p[Bone::Head as usize].a, raio);
                    let mut q = pintar::quadro(&formas, &resto, cam, &tela, &pal, o, &[], contorno, None);
                    if let Some(c) = &cabeca {
                        rosto::desenhar(&mut q, &c.rosto, &p[Bone::Head as usize], cam, giro, o, &tela, u32::MAX, false, &pal, &|_| c.forma as u16, &|f| c.soltas.contains(&(f as usize)), &|f| formas[f as usize].por_fora);
                    }
                    let h = &p[Bone::Head as usize];
                    let cara = empunha::rosto_a_vista(cam).then(|| match &cabeca {
                        Some(c) => (rosto::onde(c.rosto.marcos.meio_do_rosto(), h, cam, giro, o.pitch, (tela.ox, tela.oy)).into(), c.rosto.marcos.meia * 1.15),
                        None => empunha::cara_da_malha(h, cam, &tela),
                    });
                    let cabeca = q.dono.iter().map(da_cabeca).collect();
                    empunha::Corpo::novo(q, tela, cabeca, cara)
                };
                let malhas: Vec<Vec<&malha::Grade>> = grades.iter().map(|g| dela(g).into_iter().map(|i| &g[i]).collect()).collect();
                let parada: Vec<&malha::Grade> = dela(&parado).into_iter().map(|i| &parado[i]).collect();
                let (l, giro) = a.dirigir(clip, &pega, &malhas, &cams, cam0, &pega_parada, &parada, &sem_ela, rastros.iter().find(|r| r.osso == a.osso));
                rastros.iter_mut().filter(|r| r.osso == a.osso).for_each(|r| *r = r.girar(giro));
                tapa.push(medida.filter(|_| no_golpe.is_none()).map_or(0.0, |f| a.tapa_o_rosto(&l[f], &pega[f][a.osso as usize], &malhas[f], cams[f], &sem_ela(Some(f)))));
                jeitos.push(l);
            }
            // A outra mão vai atrás do cabo: só o braço dela se monta de novo.
            let braco: Vec<Vec<malha::Grade>> = bracos::seguir([&m.segura_l, &m.segura_r], clip, &pose, m.perna, &armas, &jeitos).map_or(vec![], |(lado, pose)| {
                let quais: Vec<usize> = (0..formas.len()).filter(|&i| bracos::do_braco(&formas[i], lado)).collect();
                let so: Vec<Forma> = quais.iter().map(|&i| formas[i].clone()).collect();
                malha::montar(&so, m, &pose, clip).into_iter().map(|l| l.into_iter().map(|g| malha::Grade { forma: quais[g.forma], ..g }).collect()).collect()
            });
            if risco.is_empty() {
                rastros.clear();
            }
            let rastros = rastros;
            let da_arma = |f: usize, osso: Bone, p: Vec3| armas.iter().position(|a| a.osso == osso).map_or(p, |k| jeitos[k][f].em(p));
            let vivo_em = |f: usize, v: &Vivo| da_arma(f, Bone::parse(&v.osso).unwrap_or(Bone::Hips), ponto_vivo(&pose[f], v));
            // Enquadramento comum a todos os quadros.
            let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            for f in 0..n {
                let cam = cams[f];
                for g in no_lugar(f, cam, corpo[f], (0.0, 0.0), &jeitos, &braco) {
                    for &p in &g.p {
                        let c = cam * p;
                        lo = lo.min(c);
                        hi = hi.max(c);
                    }
                }
                if let Some(c) = &cabeca {
                    // A cabeça desenhada fica de pé mesmo quando o corpo deita.
                    let r = Vec3::splat(c.rosto.raio());
                    let h = cam * pose[f][Bone::Head as usize].a;
                    lo = lo.min(h - r);
                    hi = hi.max(h + r);
                }
                for v in &m.vivos {
                    let c = cam * vivo_em(f, v) + Vec3::Y * v.acima;
                    let r = match v.tipo.as_str() {
                        "chama" => v.raio * 3.2,
                        "disparo" => if nivel(f, v) > 0.0 { v.raio * 3.0 } else { 0.0 },
                        _ => v.raio * 1.7,
                    };
                    lo = lo.min(c - Vec3::splat(r));
                    hi = hi.max(c + Vec3::splat(r));
                }
            }
            for p in rastros.iter().flat_map(|r| r.pontos()) {
                lo = lo.min(cams[0] * p);
                hi = hi.max(cams[0] * p);
            }
            let sr = m.perna * 0.42;
            lo = lo.min(Vec3::new(-sr - 2.0, -sr, 0.0));
            hi = hi.max(Vec3::new(sr + 2.0, 0.0, 0.0));
            let (ox, oy) = ((-lo.x).ceil() + 3.0, hi.y.ceil() + 3.0);
            let tela = pintar::Tela { w: (hi.x + ox).ceil() as usize + 3, h: (oy - lo.y).ceil() as usize + 3, ox, oy };
            if tela.w > 1400 || tela.h > 1400 {
                return Err(format!("quadro de {}x{} px: reduza 'perna'", tela.w, tela.h));
            }
            let prontos: Vec<(Sprite, Vec<inteiro::Quebra>, Vec<leitura::Leitura>)> = (0..n)
                .into_par_iter()
                .map(|f| {
                    let (cam, giro) = (cams[f], corpo[f]);
                    // Encaixe do quadril na grade: o corpo anda em pixels inteiros, sem nadar.
                    let hip = cam * pose[f][0].a;
                    let enc = Vec3::new(hip.x.round() - hip.x, hip.y.round() - hip.y, 0.0);
                    let t2 = pintar::Tela { ox: tela.ox + enc.x, oy: tela.oy - enc.y, ..tela };
                    let vivos: Vec<(usize, Vec3, f32)> = m.vivos.iter().enumerate().map(|(i, v)| (i, cam * vivo_em(f, v) + Vec3::Y * v.acima, nivel(f, v))).collect();
                    let pontos: Vec<pintar::Ponto> = vivos
                        .iter()
                        .filter_map(|&(i, p, k)| {
                            let (r, alc, forca) = m.vivos[i].ilumina.as_ref()?;
                            // O clarão do tiro só ilumina no próprio quadro.
                            let k = if m.vivos[i].tipo == "disparo" && k < 1.0 { 0.0 } else { k };
                            Some(pintar::Ponto { p, rampa: pal.ramps.iter().position(|q| &q.name == r)?, alcance: *alc, forca: forca * k })
                        })
                        .collect();
                    let fase = f as f32 / n as f32;
                    let fechado = cabeca::fechado(&clip.name, f, n);
                    let carimbo = m.cabeca_pintada.as_ref().and_then(|c| cabeca::escolher(c, &pose[f][Bone::Head as usize], cam, giro, (t2.ox, t2.oy), fechado));
                    let vistas = if carimbo.is_some() { &sem_cabeca } else { &formas };
                    let malhas = no_lugar(f, cam, giro, (t2.ox, t2.oy), &jeitos, &braco);
                    let mut q = pintar::quadro(vistas, &malhas.iter().map(|g| g.as_ref()).collect::<Vec<_>>(), cam, &t2, &pal, o, &pontos, contorno, None);
                    if let Some(c) = &carimbo {
                        cabeca::carimbar(&mut q, c, &formas, m.perna * 0.10);
                    }
                    if let Some(c) = &cabeca {
                        rosto::desenhar(&mut q, &c.rosto, &pose[f][Bone::Head as usize], cam, giro, o, &t2, u32::MAX, fechado, &pal, &|_| c.forma as u16, &|f| c.soltas.contains(&(f as usize)), &|f| formas[f as usize].por_fora);
                    }
                    let quebras = inteiro::quadro(&q, &partes, corpo[f]);
                    for r in &rastros {
                        if let Some(mut l) = r.desenhar(f, cam, &t2, &risco) {
                            let dono = &q.dono;
                            let z = l.1.clone();
                            rastro::limpar(&mut l, &|i| da_cabeca(&dono[i]), &|i| q.sprite.px[i] == 0 || z[i] > q.z[i]);
                            rastro::compor(&mut q.sprite, &mut q.z, &l, &|i| formas.get(dono[i] as usize).is_some_and(|f| f.ossos.first().is_some_and(|b| b.starts_with("weapon"))));
                        }
                    }
                    let mut viva = vec![false; q.dono.len()];
                    for &(i, p, k) in &vivos {
                        if k < 0.18 {
                            continue;
                        }
                        let v = &m.vivos[i];
                        let da_mao = v.tipo != "disparo" && v.osso.starts_with("weapon");
                        let r = pal.ramps.iter().find(|r| r.name == v.rampa).map(|r| r.idx.clone()).unwrap_or_default();
                        let mut fx = Sprite::new(tela.w, tela.h);
                        let (cx, cy) = ((p.x + t2.ox).round(), (t2.oy - p.y).round());
                        if v.tipo == "chama" {
                            pf_vfx::draw_flame(&mut fx, &r, cx, cy, v.raio * k, fase, 7);
                        } else if v.tipo == "disparo" {
                            let b = Bone::parse(&v.osso).unwrap_or(Bone::WeaponR);
                            let o = &pose[f][b as usize];
                            let rumo = cam * (da_arma(f, b, o.a + o.r * Vec3::Y) - da_arma(f, b, o.a));
                            pf_vfx::draw_shot(&mut fx, &r, cx, cy, v.raio, [rumo.x, -rumo.y], k < 1.0);
                        } else {
                            pf_vfx::draw_orb(&mut fx, &r, cx, cy, v.raio * k, fase, 7);
                        }
                        for j in 0..fx.px.len() {
                            if fx.px[j] != 0 && (q.sprite.px[j] == 0 || p.z + v.raio * 0.5 > q.z[j]) {
                                q.sprite.px[j] = fx.px[j];
                                viva[j] |= da_mao;
                            }
                        }
                    }
                    let lidas: Vec<leitura::Leitura> = if medida != Some(f) { vec![] } else {
                        let traco = |f: u16| pal.ramps.iter().find(|r| r.name == formas[f as usize].rampa).and_then(|r| r.idx.first().copied()).unwrap_or(0);
                        armas.iter().map(|a| {
                            let so = pintar::quadro(vistas, &malhas.iter().filter(|g| na_mao(g, a.osso)).map(|g| g.as_ref()).collect::<Vec<_>>(), cam, &t2, &pal, o, &[], contorno, None);
                            leitura::medir(&q, &so, &|f| formas[f as usize].ossos.first().is_some_and(|b| b == a.osso.name()), &viva, &traco)
                        }).collect()
                    };
                    if clip.events.iter().any(|e| e.name == "clarao" && e.frame == f) {
                        q.sprite.trocar(&clarao);
                    }
                    if m.sombra > 0 {
                        // Sombra no chão sob o quadril; encolhe quando o corpo sobe.
                        let pes = [Bone::FootL, Bone::FootR].map(|b| pose[f][b as usize].a);
                        let alto = (pes[0].y.min(pes[1].y) - m.perna * 0.07).max(0.0) / m.perna;
                        let k = (1.0 - alto * 0.5).clamp(0.45, 1.0);
                        let quadril = pose[f][0].a;
                        let c = cam * Vec3::new(quadril.x, 0.0, quadril.z);
                        let (rx, ry) = (sr * k, sr * k * o.pitch.to_radians().sin().max(0.16));
                        let (cx, cy) = (c.x + tela.ox, tela.oy - c.y);
                        for y in (cy - ry) as i32 - 1..=(cy + ry) as i32 + 1 {
                            for x in (cx - rx) as i32 - 1..=(cx + rx) as i32 + 1 {
                                let d = ((x as f32 + 0.5 - cx) / rx).powi(2) + ((y as f32 + 0.5 - cy) / ry).powi(2);
                                if d <= 1.0 && !q.sprite.opaque(x, y) {
                                    q.sprite.set(x, y, m.sombra);
                                }
                            }
                        }
                    }
                    (q.sprite, quebras, lidas)
                })
                .collect();
            let (mut frames, mut quebras, mut defeitos_da_arma) = (vec![], vec![], vec![]);
            for (f, (s, l, lidas)) in prontos.into_iter().enumerate() {
                frames.push(s);
                quebras.extend(l.into_iter().map(|q| (f, q)));
                for ((a, l), tapa) in armas.iter().zip(lidas).zip(&tapa) {
                    defeitos_da_arma.extend(leitura::defeitos(l, no_golpe.is_some(), a.osso == Bone::WeaponL, dir, *tapa, altura));
                }
            }
            let mut defeitos = inteiro::resumir(n, &quebras, &|f| formas[f as usize].nome.clone(), &|_, _| None);
            defeitos.extend(defeitos_da_arma);
            let bb = frames.iter().filter_map(|f| f.bbox()).reduce(|a, b| a.union(&b)).ok_or("modelo vazio")?;
            let r = Rect { x0: bb.x0 - 1, y0: bb.y0 - 1, x1: bb.x1 + 1, y1: bb.y1 + 1 };
            let ponto = |f: usize, p: Vec3| { let c = cams[f] * p; ((c.x + tela.ox).round() as i32 - r.x0, (tela.oy - c.y).round() as i32 - r.y0, f) };
            // De onde sai o tiro: a boca do cano, a ponta da besta ou a mão do arco.
            let saida = |f: usize| -> Option<Vec3> {
                if clip.name == "attack_bow" {
                    return Some(pose[f][Bone::HandL as usize].b);
                }
                if !rastro::atira(&clip.name) {
                    return None;
                }
                m.vivos.iter().find(|v| v.tipo == "disparo").map(|v| vivo_em(f, v)).or_else(|| armas.iter().find(|a| a.osso == Bone::WeaponR).map(|a| da_arma(f, a.osso, a.ponta(&pega[f][a.osso as usize]))))
            };
            let events = clip
                .events
                .iter()
                .filter(|e| e.frame < n)
                .map(|e| {
                    let mao = if m.conjura_l { Bone::HandL } else { Bone::HandR };
                    let p = match e.name.as_str() {
                        "contato_e" => pose[e.frame][Bone::FootL as usize].b,
                        "contato_d" => pose[e.frame][Bone::FootR as usize].b,
                        "golpe" => da_arma(e.frame, Bone::WeaponR, pose[e.frame][Bone::WeaponR as usize].b),
                        "projetil" => saida(e.frame).unwrap_or(pose[e.frame][mao as usize].b),
                        _ => pose[e.frame][0].a,
                    };
                    let q = ponto(e.frame, p);
                    AnimEvent { frame: e.frame, name: e.name.clone(), x: q.0, y: q.1 }
                })
                .collect();
            let a = Anim {
                name: clip.name.clone(),
                frames: frames.iter().zip(&clip.frames).map(|(s, f)| Frame { sprite: s.crop(r), ms: f.ms }).collect(),
                looped: clip.looped,
                events,
                pivot: (tela.ox as i32 - r.x0, tela.oy as i32 - r.y0),
                speed_px_s: clip.speed * m.perna,
                source: clip.source.clone(),
            };
            Ok((a, defeitos))
        })
        .collect::<Res<Vec<_>>>()?;
    Ok((out, pal))
}

fn ponto_vivo(p: &malha::Pose, v: &Vivo) -> Vec3 {
    let o = &p[Bone::parse(&v.osso).unwrap_or(Bone::Hips) as usize];
    o.a + o.r * Vec3::from(v.em)
}

fn espelhar(c: &Clip) -> Clip {
    let mut o = c.clone();
    for f in &mut o.frames {
        f.rot = pf_motion::body::mirror(&f.rot);
        f.root.x = -f.root.x;
        f.giro = -f.giro;
        f.contact.swap(0, 1);
    }
    o
}
