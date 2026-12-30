//! Muitas cores num sprite de paleta fechada, sem inventar nenhuma: some a que menos falta faz.
use crate::color::{dist_lab, oklab, Rgb};
use crate::{Palette, Sprite};
use std::collections::HashMap;

/// Leva uma imagem de cores soltas a no máximo `max` cores. Junta sempre o par mais parecido, e fica a cor que cobre
/// mais da imagem. `peso` acima de 1 protege os pixels que importam mais, como um rosto.
/// Devolve também quantas cores saíram.
pub fn reduzir(px: &[Rgb], w: usize, max: usize, peso: impl Fn(usize) -> f32) -> (Sprite, Palette, usize) {
    let mut onde: HashMap<Rgb, usize> = HashMap::new();
    let mut cores: Vec<(Rgb, f32)> = vec![];
    let mut quem = Vec::with_capacity(px.len());
    for (i, c) in px.iter().enumerate() {
        let k = *onde.entry(*c).or_insert(cores.len());
        if k == cores.len() {
            cores.push((*c, 0.0));
        }
        cores[k].1 += peso(i);
        quem.push(k);
    }
    let n = cores.len();
    let max = max.clamp(1, 255);
    let lab: Vec<[f32; 3]> = cores.iter().map(|c| oklab(c.0)).collect();
    let mut dono: Vec<usize> = (0..n).collect();
    if n > max {
        let mut vivos: Vec<usize> = (0..n).collect();
        // Quanto se perde ao juntar duas cores: a distância entre elas, menor quando uma delas quase não aparece.
        let vizinho = |a: usize, vivos: &[usize], cores: &[(Rgb, f32)]| {
            vivos.iter().filter(|&&b| b != a).map(|&b| (dist_lab(lab[a], lab[b]).powi(2) * cores[a].1.min(cores[b].1).sqrt(), b)).min_by(|x, y| x.0.total_cmp(&y.0)).unwrap_or((f32::MAX, a))
        };
        let mut perto: Vec<(f32, usize)> = (0..n).map(|a| vizinho(a, &vivos, &cores)).collect();
        while vivos.len() > max {
            let Some(&a) = vivos.iter().min_by(|x, y| perto[**x].0.total_cmp(&perto[**y].0)) else { break };
            let b = perto[a].1;
            let (fica, sai) = if cores[a].1 >= cores[b].1 { (a, b) } else { (b, a) };
            cores[fica].1 += cores[sai].1;
            dono[sai] = fica;
            vivos.retain(|&v| v != sai);
            for i in vivos.clone() {
                if i == fica || perto[i].1 == sai || perto[i].1 == fica {
                    perto[i] = vizinho(i, &vivos, &cores);
                }
            }
        }
    }
    // As cores entram na paleta na ordem em que aparecem.
    let mut pal = Palette::default();
    let mut indice = vec![0u8; n];
    let mut s = Sprite::new(w, px.len() / w.max(1));
    for (p, mut k) in s.px.iter_mut().zip(quem) {
        while dono[k] != k {
            k = dono[k];
        }
        if indice[k] == 0 {
            pal.colors.push(cores[k].0);
            indice[k] = pal.len() as u8;
        }
        *p = indice[k];
    }
    let ficou = pal.len();
    (s, pal, n.saturating_sub(max).min(n - ficou))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junta_as_parecidas_e_nao_cria_cor() {
        // Um degradê comprido de cinza e um ponto vermelho.
        let mut px: Vec<Rgb> = (0..240).map(|i| [i as u8; 3]).collect();
        px.extend([[200, 30, 30]; 16]);
        let (s, p, saiu) = reduzir(&px, 16, 12, |_| 1.0);
        assert!(p.len() == 12 && saiu == 241 - 12 && s.h == 16, "{} cores, {saiu} fora", p.len());
        assert!(p.colors[1..].iter().all(|c| px.contains(c)), "cor inventada");
        assert_eq!(p.rgb(s.get(15, 15)), [200, 30, 30], "o vermelho não tem parecida");
        assert!(px.iter().zip(&s.px).all(|(c, &i)| (c[0] as i32 - p.rgb(i)[0] as i32).abs() < 40));
        // Cabendo, sai igual.
        let (s, p, saiu) = reduzir(&px[..200], 20, 255, |_| 1.0);
        assert!(saiu == 0 && px.iter().zip(&s.px).all(|(c, &i)| p.rgb(i) == *c));
    }
}
