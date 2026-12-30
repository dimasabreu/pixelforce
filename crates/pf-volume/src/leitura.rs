//! A arma se lê na mão? Mede, no quadro pronto, quanto dela se vê: ela não pode sumir atrás do corpo, ficar pequena
//! demais para a altura do personagem nem tapar o rosto de quem espera.

use crate::pintar::{Quadro, VAZIO};
use crate::rosto::Defeito;

/// A arma num quadro, em pixels da cor dela, sem o contorno.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Leitura {
    pub vista: usize,
    /// Os que ela teria sem nada na frente.
    pub inteira: usize,
}

/// `so`: a arma sozinha na mesma tela. `dela`: a forma é da arma? `viva`: pixels do fogo ou do cristal que ela leva.
/// `traco`: a cor de contorno da forma.
pub(crate) fn medir(q: &Quadro, so: &Quadro, dela: &dyn Fn(u16) -> bool, viva: &[bool], traco: &dyn Fn(u16) -> u8) -> Leitura {
    let cor = |q: &Quadro, i: usize| q.sprite.px[i] != 0 && q.dono[i] != VAZIO && dela(q.dono[i]) && q.sprite.px[i] != traco(q.dono[i]);
    let conta = |q: &Quadro| (0..viva.len()).filter(|&i| viva[i] || cor(q, i)).count();
    Leitura { vista: conta(q), inteira: conta(so) }
}

/// O mínimo de cor que diz que há uma arma ali, para quem tem `altura` px.
fn minimo(altura: f32) -> usize {
    (altura * altura * 0.008).max(10.0) as usize
}

/// Quanto da arma precisa aparecer quando a mão está do lado de cá, e quanto do rosto ela pode tapar com o corpo parado.
const A_VISTA: f32 = 0.45;
const TAPA: f32 = 0.30;

/// Os defeitos de uma arma numa direção. `golpe`: é o quadro do contato, e não o corpo à espera. `esquerda`: ela está na
/// mão esquerda. `giro`: para onde o personagem olha, em graus. `rosto`: a parte dele que a arma tapa.
pub(crate) fn defeitos(l: Leitura, golpe: bool, esquerda: bool, giro: f32, rosto: f32, altura: f32) -> Vec<Defeito> {
    let giro = (giro + 180.0).rem_euclid(360.0) - 180.0;
    let quando = if golpe { "no golpe" } else { "com ele parado" };
    let novo = |defeito: String, conserto: &str| Defeito { direcao: String::new(), defeito, conserto: conserto.into() };
    let mut o = vec![];
    // Só se cobra de onde a mão da arma está à vista. De frente, no golpe, ela vem para quem olha e encolhe.
    let para_ca = (-60.0..=110.0).contains(&if esquerda { -giro } else { giro });
    if para_ca {
        let min = minimo(altura);
        if l.inteira < min && !(golpe && giro.abs() < 30.0) {
            o.push(novo(format!("a arma mal se vê {quando}: {} px de cor, e precisa de {min}", l.inteira), "a altura do personagem para cima, ou uma arma maior; na descrita em formas, na_mao.tamanho para cima ou as formas finas mais grossas"));
        } else if (l.vista as f32) < l.inteira as f32 * A_VISTA {
            o.push(novo(format!("o corpo esconde a arma {quando}: só {}% dela à vista", l.vista * 100 / l.inteira.max(1)), "tire a peça larga que passa na frente dela (capa, asas, manga ou saia rodada, escudo), ou use uma arma mais comprida"));
        }
    }
    if !golpe && giro.abs() < 60.0 && rosto > TAPA {
        o.push(novo(format!("a arma tapa {:.0}% do rosto {quando}", rosto * 100.0), "uma arma menor ou mais fina; na descrita em formas, na_mao.tamanho para baixo ou na_mao.mao em outro ponto do cabo"));
    }
    o
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_reprova_a_arma_que_nao_se_le() {
        let l = |vista, inteira| Leitura { vista, inteira };
        let n = |l, golpe, giro: f32, rosto| defeitos(l, golpe, false, giro, rosto, 80.0).len();
        assert_eq!(n(l(70, 80), false, 0.0, 0.1), 0);
        // Fina demais; escondida; e, das costas, onde o corpo a tapa mesmo, nada se cobra.
        assert_eq!((n(l(30, 32), false, 45.0, 0.0), n(l(20, 200), true, 90.0, 0.0), n(l(5, 200), false, 180.0, 0.0), n(l(5, 200), false, 270.0, 0.0)), (1, 1, 0, 0));
        // Apontada para quem olha, ela encolhe.
        assert_eq!((n(l(20, 22), true, 0.0, 0.0), n(l(20, 22), false, 0.0, 0.0)), (0, 1));
        // Na mira, a coronha encosta no rosto; parado, não.
        assert_eq!((n(l(200, 220), true, 45.0, 0.5), n(l(200, 220), false, 45.0, 0.5)), (0, 1));
        // A da mão esquerda se cobra do outro lado.
        assert_eq!((defeitos(l(5, 200), false, true, 90.0, 0.0, 80.0).len(), defeitos(l(5, 200), false, true, -90.0, 0.0, 80.0).len()), (0, 1));
    }
}
