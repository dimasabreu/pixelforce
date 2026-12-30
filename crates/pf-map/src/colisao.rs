//! Colisão tirada do desenho: a máscara de pixels sólidos vira polígono, e o polígono exportado é o mesmo que o
//! veredito usa para simular o passo. Assim o personagem para na beira da água, não na beira do tile.

/// Contorno fechado, em pixels do tile (cantos de pixel, não centros).
pub type Poligono = Vec<(i32, i32)>;

/// Transforma a máscara `t`×`t` em polígonos simples. Ilhas de menos de `minimo` pixels somem.
pub fn poligonos(m: &[bool], t: usize, minimo: usize) -> Vec<Poligono> {
    let n = t as i32;
    let em = |x: i32, y: i32| x >= 0 && y >= 0 && x < n && y < n && m[(y * n + x) as usize];
    let mut rotulo = vec![0u32; m.len()];
    let (mut saida, mut prox) = (vec![], 0);
    for i in 0..m.len() {
        if !m[i] || rotulo[i] != 0 {
            continue;
        }
        prox += 1;
        rotulo[i] = prox;
        let mut pilha = vec![i as i32];
        let mut area = 0;
        while let Some(k) = pilha.pop() {
            area += 1;
            let (x, y) = (k % n, k / n);
            for (a, b) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if em(a, b) && rotulo[(b * n + a) as usize] == 0 {
                    rotulo[(b * n + a) as usize] = prox;
                    pilha.push(b * n + a);
                }
            }
        }
        if area >= minimo {
            // O primeiro pixel achado é o mais alto e, nele, o mais à esquerda: canto certo para começar a volta.
            let dentro = |x: i32, y: i32| x >= 0 && y >= 0 && x < n && y < n && rotulo[(y * n + x) as usize] == prox;
            saida.push(simplifica(&volta(dentro, (i as i32 % n, i as i32 / n)), n));
        }
    }
    saida
}

/// Anda pela borda de fora com o sólido à direita, de canto em canto.
fn volta(dentro: impl Fn(i32, i32) -> bool, ini: (i32, i32)) -> Poligono {
    let (mut p, mut d) = (ini, 0usize);
    let mut v = vec![];
    const PASSO: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    loop {
        v.push(p);
        p = (p.0 + PASSO[d].0, p.1 + PASSO[d].1);
        // Pixels à frente, à esquerda e à direita do canto, na direção em que se anda.
        let (esq, dir) = match d {
            0 => (dentro(p.0, p.1 - 1), dentro(p.0, p.1)),
            1 => (dentro(p.0, p.1), dentro(p.0 - 1, p.1)),
            2 => (dentro(p.0 - 1, p.1), dentro(p.0 - 1, p.1 - 1)),
            _ => (dentro(p.0 - 1, p.1 - 1), dentro(p.0, p.1 - 1)),
        };
        d = if !dir { (d + 1) % 4 } else if esq { (d + 3) % 4 } else { d };
        if p == ini && d == 0 {
            return v;
        }
    }
}

/// Tira os degraus de 1 px das curvas (Douglas-Peucker), mas prende os pontos em que o contorno toca a beira do tile:
/// neles o vizinho continua.
fn simplifica(p: &Poligono, n: i32) -> Poligono {
    let k = p.len();
    let beira = |q: (i32, i32)| q.0 == 0 || q.1 == 0 || q.0 == n || q.1 == n;
    let dir = |a: (i32, i32), b: (i32, i32)| (b.0 - a.0, b.1 - a.1);
    let mut fixos: Vec<usize> = (0..k).filter(|&i| beira(p[i]) && dir(p[(i + k - 1) % k], p[i]) != dir(p[i], p[(i + 1) % k])).collect();
    if fixos.len() < 2 {
        // Forma solta no meio do tile: prende o primeiro ponto e o mais distante dele.
        let longe = (0..k).max_by_key(|&i| (p[i].0 - p[0].0).pow(2) + (p[i].1 - p[0].1).pow(2)).unwrap_or(0);
        fixos = vec![0, longe.max(1)];
    }
    let mut v = vec![];
    for (j, &a) in fixos.iter().enumerate() {
        let b = fixos[(j + 1) % fixos.len()];
        let trecho: Poligono = (0..=(b + k - a) % k).map(|i| p[(a + i) % k]).collect();
        dp(&trecho, &mut v);
    }
    // Lasca fina: a simplificação achata a forma numa reta. Ficam os cantos do contorno, sem simplificar.
    if v.len() < 3 || area2(&v) == 0 {
        v = (0..k).filter(|&i| dir(p[(i + k - 1) % k], p[i]) != dir(p[i], p[(i + 1) % k])).map(|i| p[i]).collect();
    }
    v
}

/// Dobro da área, com sinal.
fn area2(p: &Poligono) -> i32 {
    (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()])).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum()
}

/// Acrescenta os pontos do trecho que importam, menos o último (que abre o trecho seguinte).
fn dp(p: &[(i32, i32)], v: &mut Poligono) {
    let (a, b) = (p[0], p[p.len() - 1]);
    let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
    let l = (dx * dx + dy * dy).sqrt().max(0.001);
    let pior = p.iter().enumerate().skip(1).take(p.len().saturating_sub(2)).map(|(i, q)| (i, (((q.0 - a.0) as f32 * dy - (q.1 - a.1) as f32 * dx) / l).abs())).fold((0, 0.0), |m, c| if c.1 > m.1 { c } else { m });
    if pior.1 > 1.0 {
        dp(&p[..=pior.0], v);
        dp(&p[pior.0..], v);
    } else {
        v.push(a);
    }
}

/// O ponto está dentro do polígono?
pub fn contem(p: &Poligono, x: f32, y: f32) -> bool {
    let mut d = false;
    for i in 0..p.len() {
        let ((x0, y0), (x1, y1)) = (p[i], p[(i + 1) % p.len()]);
        let (x0, y0, x1, y1) = (x0 as f32, y0 as f32, x1 as f32, y1 as f32);
        if (y0 > y) != (y1 > y) && x < x0 + (y - y0) / (y1 - y0) * (x1 - x0) {
            d = !d;
        }
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poligono_acompanha_a_mascara() {
        let t = 32usize;
        for (nome, f) in [
            ("canto", Box::new(|x: i32, y: i32| x + y < 16) as Box<dyn Fn(i32, i32) -> bool>),
            ("metade", Box::new(|_, y: i32| y >= 16)),
            ("cheio", Box::new(|_, _| true)),
            ("disco", Box::new(|x: i32, y: i32| (x - 15).pow(2) + (y - 15).pow(2) < 100)),
            ("faixa", Box::new(|x: i32, y: i32| (x - y).abs() < 3)),
        ] {
            let m: Vec<bool> = (0..t * t).map(|i| f((i % t) as i32, (i / t) as i32)).collect();
            let p = poligonos(&m, t, 6);
            assert_eq!(p.len(), 1, "{nome}");
            let fora = (0..t * t).filter(|&i| contem(&p[0], (i % t) as f32 + 0.5, (i / t) as f32 + 0.5) != m[i]).count();
            assert!(fora <= t, "{nome}: {fora} px fora do poligono");
            assert!(p[0].len() <= 16, "{nome}: {} pontos", p[0].len());
        }
        assert!(poligonos(&vec![false; t * t], t, 6).is_empty());
    }

    /// Qualquer ilha, por mais fina, vira polígono de 3 pontos ou mais, com área e sem perder a forma.
    #[test]
    fn lasca_fina_nao_vira_reta() {
        let t = 16usize;
        let lascas: [&[(usize, usize)]; 5] = [
            &[(9, 7), (10, 7), (11, 7), (12, 7), (13, 7)],
            &[(3, 7), (4, 7), (5, 7), (6, 7), (6, 8), (7, 8), (8, 8)],
            &[(5, 3), (5, 4), (5, 5), (5, 6)],
            &[(0, 7), (1, 7), (2, 7), (3, 7)],
            &[(8, 8), (9, 8), (8, 9), (9, 9)],
        ];
        for (k, l) in lascas.iter().enumerate() {
            let m: Vec<bool> = (0..t * t).map(|i| l.contains(&(i % t, i / t))).collect();
            let p = poligonos(&m, t, 1);
            assert!(p.len() == 1 && p[0].len() >= 3 && area2(&p[0]) != 0, "lasca {k}: {p:?}");
            assert!(l.iter().any(|&(x, y)| contem(&p[0], x as f32 + 0.5, y as f32 + 0.5)), "lasca {k}: {p:?}");
        }
    }
}
