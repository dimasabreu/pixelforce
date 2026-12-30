//! Cabeça desenhada à mão, uma para cada direção, no lugar da cabeça em formas 3D. Rosto pequeno não
//! sobrevive à projeção: girado ou inclinado, o olho perde colunas e vira outra pessoa. Quem faz jogo
//! de 8 direções pinta a cabeça de cada vista. Aqui o desenho é carimbado em pixel inteiro sobre o
//! pescoço, sem reiluminar, sem contorno novo e sem rodar em ângulo quebrado.

use crate::malha::Osso;
use crate::modelo::{CabecaPintada, Forma, Vista};
use crate::pintar::{Quadro, VAZIO};
use crate::DIRECOES;
use glam::Mat3;
use pf_motion::{Bone, Quat, Vec3};

/// Desvio da cabeça (graus) até onde vale o desenho da direção do corpo: sem folga, um golpe que vira
/// a cabeça 25 graus trocaria de vista e voltaria no meio do ciclo.
const SEGUE: f32 = 34.0;
/// Seno da elevação a partir do qual só se vê o alto (ou o queixo por baixo) da cabeça.
const DE_CIMA: f32 = 0.80;

/// Desenho escolhido para um quadro e onde ele cai na tela.
pub struct Carimbo<'a> {
    vista: &'a Vista,
    olhos: Option<&'a Vista>,
    espelho: bool,
    /// Quartos de volta na tela, no sentido do relógio.
    quartos: u8,
    pos: (i32, i32),
    z: f32,
    /// Vista por baixo do queixo: tudo o que está mais perto da câmera passa na frente.
    coberta: bool,
    frente: &'a [String],
}

/// Diferença entre dois ângulos, de 0 a 180.
fn entre(a: f32, b: f32) -> f32 {
    ((a - b + 540.0).rem_euclid(360.0) - 180.0).abs()
}

/// Direção de desenho para uma cabeça virada para `giro` num corpo virado para `corpo`.
pub fn direcao(giro: f32, corpo: f32) -> (&'static str, f32) {
    let perto = |g: f32| DIRECOES.iter().min_by(|a, b| entre(a.1, g).total_cmp(&entre(b.1, g))).map_or(DIRECOES[0], |d| *d);
    let d = perto(corpo);
    if entre(d.1, giro) <= SEGUE { d } else { perto(giro) }
}

/// Giro com que a cabeça aparece no desenho: de pé e virada para uma das 8 direções, por mais que o osso
/// balance. Cabelo preso, fita e lenço saem dela, então têm de usar este e não o do osso.
pub fn como_se_ve(r: Quat) -> Quat {
    if (r * Vec3::Y).y < 0.7 {
        return r;
    }
    let f = r * Vec3::Z;
    let g = f.x.atan2(f.z).to_degrees();
    Quat::from_rotation_y((if g.abs() <= SEGUE { 0.0 } else { (g / 45.0).round() * 45.0 }).to_radians())
}

/// Os olhos estão fechados neste quadro?
pub fn fechado(acao: &str, f: usize, n: usize) -> bool {
    match acao {
        "hurt" => true,
        "death" => f as f32 / n.max(1) as f32 > 0.3,
        // Uma piscada por volta, quando os quadros são muitos o bastante para ser rápida.
        "idle" | "float" => n >= 6 && f == n * 3 / 4,
        _ => false,
    }
}

fn outro_lado(n: &str) -> &str {
    match n {
        "se" => "so",
        "so" => "se",
        "e" => "o",
        "o" => "e",
        "ne" => "no",
        "no" => "ne",
        n => n,
    }
}

/// Escolhe o desenho para a cabeça deste quadro. `None`: não há desenho para o ângulo, e valem as formas 3D.
pub fn escolher<'a>(c: &'a CabecaPintada, cabeca: &Osso, cam: Mat3, corpo: f32, (ox, oy): (f32, f32), fechado: bool) -> Option<Carimbo<'a>> {
    // De onde a câmera vê a cabeça, no referencial dela.
    let olho = cabeca.r.inverse() * (cam.transpose() * Vec3::Z);
    let de_cima = olho.y > DE_CIMA;
    let (nome, alto) = if de_cima {
        // Do alto, a testa aponta para baixo no desenho.
        ("cima", cam * (cabeca.r * -Vec3::Z))
    } else {
        (direcao(-olho.x.atan2(olho.z).to_degrees(), corpo).0, cam * (cabeca.r * Vec3::Y))
    };
    let (vista, chave, espelho) = match (c.vistas.get(nome), c.vistas.get(outro_lado(nome))) {
        (Some(v), _) => (v, nome, false),
        (None, Some(v)) => (v, outro_lado(nome), true),
        _ => return None,
    };
    // Por baixo do queixo não há o que desenhar: vale a vista do lado, com o corpo cobrindo a cabeça.
    let coberta = olho.y < -DE_CIMA;
    let meio = cam * cabeca.a.lerp(cabeca.b, 0.5);
    let p = if de_cima { meio } else { cam * cabeca.a };
    Some(Carimbo {
        vista,
        olhos: c.fechados.get(chave).filter(|_| fechado),
        espelho,
        // Quarto de volta exato não perde um pixel; até 45 graus a cabeça fica de pé.
        quartos: ((alto.x.atan2(alto.y).to_degrees() / 90.0).round() as i32).rem_euclid(4) as u8,
        pos: ((p.x + ox).round() as i32, (oy - p.y).round() as i32),
        z: if coberta { meio.z } else { p.z },
        coberta,
        frente: c.na_frente.get(nome).map_or(&[], |l| l.as_slice()),
    })
}

/// Quem pode passar na frente do desenho por estar mais perto da câmera: braço, mão, arma e perna. O
/// tronco nunca. O braço tem ressalva: do queixo para baixo, o cabelo cai por cima do ombro.
#[derive(Clone, Copy, PartialEq)]
enum Ordem {
    Atras,
    Braco,
    Livre,
}

fn ordem(f: &Forma) -> Ordem {
    match f.ossos.first().and_then(|b| Bone::parse(b)) {
        Some(Bone::Hips | Bone::Spine | Bone::Chest | Bone::Head) | None => Ordem::Atras,
        Some(Bone::ArmL | Bone::ArmR) => Ordem::Braco,
        _ => Ordem::Livre,
    }
}

/// Carimba o desenho no quadro pronto. `folga`: quanto um membro precisa estar à frente do pescoço.
pub fn carimbar(q: &mut Quadro, c: &Carimbo, formas: &[Forma], folga: f32) {
    let (w, h) = (q.sprite.w as i32, q.sprite.h as i32);
    // Quem fica na frente se decide uma vez, antes de pintar.
    let ordens: Vec<Ordem> = formas.iter().map(ordem).collect();
    let livre: Vec<bool> = (0..q.dono.len())
        .map(|i| {
            let f = q.dono[i];
            if f == VAZIO {
                return true;
            }
            let f = f as usize;
            let perto = match ordens[f] {
                _ if c.coberta => return q.z[i] <= c.z,
                Ordem::Atras => false,
                Ordem::Braco => (i as i32 / w) < c.pos.1 - folga as i32,
                Ordem::Livre => true,
            };
            !(c.frente.contains(&formas[f].nome) || (perto && q.z[i] > c.z + folga))
        })
        .collect();
    for v in std::iter::once(c.vista).chain(c.olhos) {
        for (k, linha) in v.grade.iter().enumerate() {
            for (u, b) in linha.bytes().enumerate() {
                let Some(cor) = (b as char).to_digit(36).filter(|&n| n > 0) else { continue };
                let (mut dx, mut dy) = (u as f32 + 0.5 - v.em[0], k as f32 + 0.5 - v.em[1]);
                if c.espelho {
                    dx = -dx;
                }
                for _ in 0..c.quartos {
                    (dx, dy) = (-dy, dx);
                }
                let (x, y) = (c.pos.0 + dx.floor() as i32, c.pos.1 + dy.floor() as i32);
                if x < 0 || y < 0 || x >= w || y >= h {
                    continue;
                }
                let i = (y * w + x) as usize;
                if livre[i] {
                    q.sprite.px[i] = cor as u8;
                    q.z[i] = c.z + folga;
                }
            }
        }
    }
}
