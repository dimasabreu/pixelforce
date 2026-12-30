//! Letra grande de título, com serifa: nome do jogo, "Fim de jogo". Cada letra é um conjunto de formas
//! (haste, faixa inclinada, anel) amostradas no centro do pixel do tamanho pedido, então cada tamanho é
//! desenhado de novo, nunca ampliado. Minúscula sai como versalete: a maiúscula desenhada menor.

/// Medidas de um tamanho: altura da maiúscula, haste grossa, traço fino e ponta da serifa.
#[derive(Clone, Copy)]
struct Corpo {
    h: f32,
    s: f32,
    t: f32,
    e: f32,
}

enum F {
    /// x0, y0, x1, y1
    Ret(f32, f32, f32, f32),
    /// Faixa inclinada: x e y no alto, x e y embaixo, largura horizontal.
    Inc(f32, f32, f32, f32, f32),
    /// Anel: caixa de fora, espessura dos lados e do alto/baixo, e a janela em que vale.
    Anel([f32; 4], f32, f32, [f32; 4]),
    /// Pena de s por t arrastada por uma curva.
    Pena(Vec<[f32; 2]>, f32, f32),
    /// Tira o que já foi desenhado nesta caixa.
    Menos(f32, f32, f32, f32),
}
use F::*;

const TUDO: [f32; 4] = [-999.0, -999.0, 999.0, 999.0];

impl F {
    fn dentro(&self, x: f32, y: f32) -> bool {
        // Um pouco mais quadrado que a elipse: a letra enche melhor a grade de pixels.
        let elipse = |c: &[f32; 4], ds: f32, dt: f32| {
            let (rx, ry) = ((c[2] - c[0]) / 2.0 - ds, (c[3] - c[1]) / 2.0 - dt);
            rx > 0.0 && ry > 0.0 && (((x - (c[0] + c[2]) / 2.0) / rx).abs().powf(2.3) + ((y - (c[1] + c[3]) / 2.0) / ry).abs().powf(2.3)) <= 1.0
        };
        match self {
            Ret(x0, y0, x1, y1) | Menos(x0, y0, x1, y1) => x >= *x0 && x < *x1 && y >= *y0 && y < *y1,
            Inc(xa, ya, xb, yb, l) => {
                let a = xa + (xb - xa) * (y - ya) / (yb - ya);
                y >= *ya && y < *yb && x >= a && x < a + l
            }
            Anel(c, s, t, j) => x >= j[0] && y >= j[1] && x < j[2] && y < j[3] && elipse(c, 0.0, 0.0) && !elipse(c, *s, *t),
            // Ponta arredondada: com pena reta as voltas do S sairiam com quina.
            Pena(p, s, t) => p.iter().any(|q| ((x - q[0]).abs() * 2.0 / s).powi(3) + ((y - q[1]).abs() * 2.0 / t).powi(3) < 1.0),
        }
    }
}

/// Curva suave que passa por perto dos pontos (Bézier de grau 3 em trechos).
fn curva(p: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut v = vec![];
    for q in p.windows(4).step_by(3) {
        for i in 0..=60 {
            let t = i as f32 / 60.0;
            let b = [(1.0 - t).powi(3), 3.0 * t * (1.0 - t).powi(2), 3.0 * t * t * (1.0 - t), t.powi(3)];
            v.push(std::array::from_fn(|k| (0..4).map(|j| b[j] * q[j][k]).sum()));
        }
    }
    v
}

impl Corpo {
    fn novo(h: f32) -> Corpo {
        Corpo { h, s: (h * 0.23).round().max(2.0), t: (h * 0.105).round().max(1.0), e: (h * 0.1).round().max(1.0) }
    }
    /// Fração da altura, arredondada ao pixel.
    fn f(&self, k: f32) -> f32 {
        (self.h * k).round()
    }
    /// Serifa de uma haste [x0, x1): alarga aos poucos até a ponta.
    fn serifa(&self, v: &mut Vec<F>, x0: f32, x1: f32, alto: bool) {
        let n = self.t as i32;
        for i in 0..n {
            let a = (self.e * (1.0 - i as f32 / n as f32)).ceil();
            let y = if alto { i as f32 } else { self.h - 1.0 - i as f32 };
            v.push(Ret(x0 - a, y, x1 + a, y + 1.0));
        }
    }
    /// Haste grossa com serifa nas duas pontas.
    fn haste(&self, v: &mut Vec<F>, x: f32, l: f32) {
        v.push(Ret(x, 0.0, x + l, self.h));
        self.serifa(v, x, x + l, true);
        self.serifa(v, x, x + l, false);
    }
    /// Barriga à direita da haste: reta até o meio e meia elipse até x1.
    fn barriga(&self, v: &mut Vec<F>, x0: f32, y0: f32, x1: f32, y1: f32) {
        let r = ((y1 - y0) / 2.0).min((x1 - x0) * 0.75);
        let c = [x1 - 2.0 * r, y0, x1, y1];
        v.push(Anel(c, self.s, self.t, [x1 - r, y0, x1, y1]));
        v.push(Ret(x0, y0, x1 - r, y0 + self.t));
        v.push(Ret(x0, y1 - self.t, x1 - r, y1));
    }

    /// Desenho de uma maiúscula, algarismo ou sinal: largura e formas.
    fn letra(&self, c: char) -> Option<(f32, Vec<F>)> {
        let Corpo { h, s, t, e } = *self;
        let f = |k: f32| self.f(k);
        let mut v = vec![];
        let v = &mut v;
        let w = match c {
            'A' => {
                let w = f(0.98);
                let meio = (w - s) / 2.0;
                v.push(Inc(meio + s * 0.35, 0.0, e + t * 0.2, h, t));
                v.push(Inc(meio - s * 0.1, 0.0, w - e - s, h, s));
                let y = f(0.62);
                v.push(Ret(w * 0.27, y, w * 0.72, y + t));
                self.serifa(v, e, e + t, false);
                self.serifa(v, w - e - s, w - e, false);
                w
            }
            'B' => {
                let w = e + f(0.74);
                let m = f(0.47);
                self.haste(v, e, s);
                self.barriga(v, e, 0.0, w - f(0.06), m + t);
                self.barriga(v, e, m, w, h);
                w
            }
            'C' | 'G' => {
                let w = f(if c == 'C' { 0.82 } else { 0.9 });
                v.push(Anel([0.0, 0.0, w + f(0.08), h], s, t, TUDO));
                v.push(Menos(w * 0.62, f(0.3), 999.0, f(0.68)));
                v.push(Menos(w - t, -9.0, 999.0, 999.0));
                v.push(Ret(w - t, t * 0.5, w, f(0.33)));
                if c == 'C' {
                    v.push(Ret(w - t, f(0.72), w, h - f(0.12)));
                } else {
                    v.push(Ret(w - e - s, f(0.56), w - e, h - t * 0.5));
                    v.push(Ret(w - 2.0 * e - s - 1.0, f(0.56), w, f(0.56) + t));
                }
                w
            }
            'D' => {
                let w = e + f(0.86);
                self.haste(v, e, s);
                self.barriga(v, e, 0.0, w, h);
                w
            }
            'E' | 'F' => {
                let w = e + s + f(if c == 'E' { 0.46 } else { 0.42 });
                self.haste(v, e, s);
                v.push(Ret(e, 0.0, w, t));
                v.push(Ret(w - t, 0.0, w, f(0.28)));
                let m = f(0.45);
                v.push(Ret(e, m, w - t - 1.0, m + t));
                v.push(Ret(w - 2.0 * t, m - t * 0.5 - 0.5, w - t, m + t + t * 0.5 + 0.5));
                if c == 'E' {
                    v.push(Ret(e, h - t, w, h));
                    v.push(Ret(w - t, f(0.7), w, h));
                }
                w
            }
            'H' => {
                let w = 2.0 * (e + s) + f(0.36);
                self.haste(v, e, s);
                self.haste(v, w - e - s, s);
                v.push(Ret(e, f(0.45), w - e, f(0.45) + t));
                w
            }
            'I' => {
                self.haste(v, e, s);
                s + 2.0 * e
            }
            'J' => {
                let w = f(0.56);
                let x = w - e - s;
                v.push(Ret(x, 0.0, x + s, h * 0.72));
                self.serifa(v, x, x + s, true);
                v.push(Anel([-f(0.1), h - 2.0 * f(0.29), x + s, h], s, t, [0.0, h - f(0.29), 999.0, 999.0]));
                v.push(Ret(0.0, f(0.7), s * 0.75, f(0.88)));
                w
            }
            'K' => {
                let w = e + s + f(0.66);
                self.haste(v, e, s);
                let m = f(0.54);
                v.push(Inc(w - e - t - 1.0, 0.0, e + s - 1.0, m, t + 1.0));
                v.push(Inc(e + s + f(0.06), f(0.36), w - e - s, h, s));
                self.serifa(v, w - e - t - 1.0, w - e, true);
                self.serifa(v, w - e - s, w - e, false);
                w
            }
            'L' => {
                let w = e + s + f(0.46);
                self.haste(v, e, s);
                v.push(Ret(e, h - t, w, h));
                v.push(Ret(w - t, f(0.66), w, h));
                w
            }
            'M' => {
                let w = f(1.2);
                v.push(Ret(e, 0.0, e + t, h));
                v.push(Ret(w - e - s, 0.0, w - e, h));
                let (m, b) = ((w - s * 0.4) / 2.0, h - f(0.1));
                v.push(Inc(e, 0.0, m - s / 2.0, b, s));
                v.push(Inc(w - e - s + 0.5, 0.0, m + s / 2.0 - t, b, t));
                self.serifa(v, e, e + t, true);
                self.serifa(v, w - e - s, w - e, true);
                self.serifa(v, e, e + t, false);
                self.serifa(v, w - e - s, w - e, false);
                w
            }
            'N' => {
                let w = f(1.0);
                v.push(Ret(e, 0.0, e + t, h));
                v.push(Ret(w - e - t, 0.0, w - e, h));
                v.push(Inc(e, 0.0, w - e - s, h, s));
                self.serifa(v, e, e + t, true);
                self.serifa(v, w - e - t, w - e, true);
                self.serifa(v, e, e + t, false);
                w
            }
            'O' | 'Q' | '0' => {
                let w = f(if c == '0' { 0.7 } else { 0.9 });
                v.push(Anel([0.0, 0.0, w, h], s, t, TUDO));
                if c == 'Q' {
                    v.push(Inc(w * 0.46, f(0.72), w * 0.8, h + f(0.14), s));
                }
                w
            }
            'P' | 'R' => {
                let w = e + f(if c == 'P' { 0.72 } else { 0.86 });
                let m = f(0.54);
                self.haste(v, e, s);
                self.barriga(v, e, 0.0, e + f(0.72), m);
                if c == 'R' {
                    v.push(Inc(e + f(0.3), m - t, w - e - s, h, s));
                    self.serifa(v, w - e - s, w - e, false);
                }
                w
            }
            'S' => {
                // Duas curvas que se encontram no meio; a pena é mais estreita que a haste para as bocas não fecharem.
                let w = f(0.74);
                let (s, t) = (s - 0.4, t + 0.4);
                let (a, b, g) = (s / 2.0, w - s / 2.0, t / 2.0);
                let m = h / 2.0;
                v.push(Pena(curva(&[[b - 0.5, f(0.2)], [w * 0.86, g], [w * 0.7, g], [w * 0.5, g], [w * 0.16, g], [a, h * 0.12], [a, h * 0.26], [a, h * 0.42], [w * 0.3, m - h * 0.05], [w * 0.5, m]]), s, t));
                v.push(Pena(curva(&[[a + 0.5, h - f(0.2)], [w * 0.14, h - g], [w * 0.3, h - g], [w * 0.5, h - g], [w * 0.84, h - g], [b, h * 0.88], [b, h * 0.74], [b, h * 0.58], [w * 0.7, m + h * 0.05], [w * 0.5, m]]), s, t));
                v.push(Menos(w - t, -9.0, 999.0, f(0.3)));
                v.push(Menos(-9.0, h - f(0.3), t, 99.0));
                v.push(Ret(w - t, 0.0, w, f(0.3)));
                v.push(Ret(0.0, h - f(0.3), t, h));
                w
            }
            'T' => {
                let w = f(0.9);
                let x = ((w - s) / 2.0).round();
                v.push(Ret(x, 0.0, x + s, h));
                v.push(Ret(0.0, 0.0, w, t));
                v.push(Ret(0.0, 0.0, t, f(0.28)));
                v.push(Ret(w - t, 0.0, w, f(0.28)));
                self.serifa(v, x, x + s, false);
                w
            }
            'U' => {
                let w = 2.0 * e + s + t + f(0.4);
                let r = f(0.36);
                v.push(Ret(e, 0.0, e + s, h - r));
                v.push(Ret(w - e - t, 0.0, w - e, h - r));
                v.push(Anel([e, h - 2.0 * r, w - e, h], s, t, [e, h - r, w * 0.5, h]));
                v.push(Anel([e, h - 2.0 * r, w - e, h], t, t, [w * 0.5, h - r, w, h]));
                self.serifa(v, e, e + s, true);
                self.serifa(v, w - e - t, w - e, true);
                w
            }
            'V' => {
                let w = f(0.96);
                let m = (w - s) / 2.0;
                v.push(Inc(e, 0.0, m + s * 0.1, h, s));
                v.push(Inc(w - e - t, 0.0, m + s * 0.6, h, t));
                self.serifa(v, e, e + s, true);
                self.serifa(v, w - e - t, w - e, true);
                w
            }
            'W' => {
                let w = f(1.42);
                let (a, b, m) = (w * 0.27, w * 0.66, w * 0.5);
                v.push(Inc(e, 0.0, a - s * 0.3, h, s));
                v.push(Inc(m + s * 0.1, f(0.12), a + s * 0.2, h, t));
                v.push(Inc(m - s * 0.4, 0.0, b - s * 0.3, h, s));
                v.push(Inc(w - e - t, 0.0, b + s * 0.2, h, t));
                self.serifa(v, e, e + s, true);
                self.serifa(v, w - e - t, w - e, true);
                w
            }
            'X' => {
                let w = f(0.96);
                v.push(Inc(e, 0.0, w - e - s, h, s));
                v.push(Inc(w - e - t - 1.0, 0.0, e, h, t + 1.0));
                self.serifa(v, e, e + s, true);
                self.serifa(v, w - e - t - 1.0, w - e, true);
                self.serifa(v, e, e + t + 1.0, false);
                self.serifa(v, w - e - s, w - e, false);
                w
            }
            'Y' => {
                let w = f(0.96);
                let (m, x) = (f(0.54), ((w - s) / 2.0).round());
                v.push(Inc(e, 0.0, x, m, s));
                v.push(Inc(w - e - t, 0.0, x + s - t, m, t));
                v.push(Ret(x, m, x + s, h));
                self.serifa(v, e, e + s, true);
                self.serifa(v, w - e - t, w - e, true);
                self.serifa(v, x, x + s, false);
                w
            }
            'Z' => {
                let w = f(0.8);
                v.push(Ret(0.0, 0.0, w, t));
                v.push(Ret(0.0, 0.0, t, f(0.26)));
                v.push(Inc(w - s - 1.0, 0.0, 0.0, h, s + 1.0));
                v.push(Ret(0.0, h - t, w, h));
                v.push(Ret(w - t, f(0.74), w, h));
                w
            }
            '1' => {
                let x = e + f(0.12);
                v.push(Ret(x, 0.0, x + s, h));
                self.serifa(v, x, x + s, false);
                v.push(Inc(x, 0.0, x - f(0.16), f(0.22), t + 1.0));
                x + s + e
            }
            '2' => {
                let w = f(0.66);
                v.push(Anel([0.0, 0.0, w, f(0.62)], s, t, [0.0, 0.0, 999.0, f(0.31)]));
                v.push(Ret(0.0, f(0.2), s * 0.8, f(0.34)));
                v.push(Pena(curva(&[[w - s / 2.0, f(0.3)], [w - s / 2.0, f(0.52)], [w * 0.36, f(0.66)], [s * 0.45, h - t]]), s, t));
                v.push(Ret(0.0, h - t, w, h));
                v.push(Ret(w - t, h - f(0.2), w, h));
                w
            }
            '3' => {
                let w = f(0.66);
                let m = f(0.47);
                v.push(Anel([0.0, 0.0, w - f(0.04), m + t], s, t, TUDO));
                v.push(Anel([0.0, m, w, h], s, t, TUDO));
                v.push(Menos(-9.0, f(0.24), w * 0.45, f(0.76)));
                v.push(Ret(w * 0.36, m, w * 0.6, m + t));
                w
            }
            '4' => {
                let w = f(0.74);
                let x = w - s - e - 1.0;
                v.push(Ret(x, 0.0, x + s, h));
                v.push(Inc(x, 0.0, 0.0, f(0.72), t + 1.0));
                v.push(Ret(0.0, f(0.66), w, f(0.66) + t));
                self.serifa(v, x, x + s, false);
                w
            }
            '5' => {
                let w = f(0.66);
                v.push(Ret(s * 0.3, 0.0, w - 1.0, t));
                v.push(Ret(s * 0.3, 0.0, s * 0.3 + t, f(0.5)));
                v.push(Anel([-f(0.04), f(0.36), w, h], s, t, TUDO));
                v.push(Menos(-9.0, f(0.52), w * 0.42, f(0.78)));
                w
            }
            '6' | '9' => {
                let w = f(0.7);
                let gira = |a: [f32; 4]| if c == '6' { a } else { [w - a[2], h - a[3], w - a[0], h - a[1]] };
                v.push(Anel([0.0, 0.0, w, h], s, t, TUDO));
                let q = gira([w * 0.6, f(0.2), 999.0, f(0.5)]);
                v.push(Menos(q[0], q[1], q[2], q[3]));
                v.push(Anel(gira([0.0, f(0.38), w, h]), s, t, TUDO));
                w
            }
            '7' => {
                let w = f(0.66);
                v.push(Ret(0.0, 0.0, w, t));
                v.push(Ret(0.0, 0.0, t, f(0.24)));
                v.push(Inc(w - s, 0.0, f(0.14), h, s));
                w
            }
            '8' => {
                let w = f(0.7);
                let m = f(0.46);
                v.push(Anel([f(0.04), 0.0, w - f(0.04), m + t], s - 0.5, t, TUDO));
                v.push(Anel([0.0, m, w, h], s, t, TUDO));
                w
            }
            '&' => {
                let w = f(0.98);
                v.push(Anel([f(0.14), 0.0, f(0.6), f(0.5)], s * 0.8, t, TUDO));
                v.push(Anel([0.0, f(0.42), f(0.7), h], s, t, TUDO));
                v.push(Inc(f(0.2), f(0.34), w - s, h, s));
                v.push(Inc(w - t - 1.0, f(0.44), f(0.56), h - t, t));
                w
            }
            '.' | '…' => {
                let n = if c == '.' { 1 } else { 3 };
                (0..n).for_each(|i| v.push(Ret(i as f32 * (s + 2.0), h - s, i as f32 * (s + 2.0) + s, h)));
                n as f32 * (s + 2.0) - 2.0
            }
            ',' | '\'' | '’' | '‘' => {
                let y = if c == ',' { h - s } else { 0.0 };
                v.push(Ret(0.0, y, s, y + s));
                v.push(Inc(s - t - 0.5, y + s, 0.0, y + s + f(0.14), t));
                s
            }
            '"' | '“' | '”' => {
                v.push(Inc(0.0, 0.0, 1.0, f(0.34), t + 1.0));
                v.push(Inc(t + 3.0, 0.0, t + 4.0, f(0.34), t + 1.0));
                2.0 * t + 5.0
            }
            ':' => {
                v.push(Ret(0.0, f(0.3), s, f(0.3) + s));
                v.push(Ret(0.0, h - s, s, h));
                s
            }
            '!' => {
                v.push(Inc(0.0, 0.0, s * 0.3, h - s - f(0.1), s));
                v.push(Menos(s, f(0.3), 99.0, h - s));
                v.push(Ret(0.0, h - s, s, h));
                s
            }
            '?' => {
                let w = f(0.6);
                v.push(Anel([0.0, 0.0, w, f(0.58)], s, t, [0.0, 0.0, 999.0, f(0.29)]));
                v.push(Ret(0.0, f(0.2), s * 0.8, f(0.32)));
                v.push(Pena(curva(&[[w - s / 2.0, f(0.28)], [w - s / 2.0, f(0.46)], [w * 0.5, f(0.44)], [w * 0.5, f(0.66)]]), s * 0.8, t));
                v.push(Ret(w * 0.5 - s / 2.0, h - s, w * 0.5 + s / 2.0, h));
                w
            }
            '-' | '–' | '—' => {
                let w = f(if c == '-' { 0.36 } else { 0.7 });
                v.push(Ret(0.0, f(0.52), w, f(0.52) + t + 1.0));
                w
            }
            '+' => {
                let (w, y) = (f(0.56), f(0.56));
                let m = ((w - t - 1.0) / 2.0).round();
                v.push(Ret(0.0, y - (t + 1.0) / 2.0, w, y + (t + 1.0) / 2.0));
                v.push(Ret(m, y - w / 2.0, m + t + 1.0, y + w / 2.0));
                w
            }
            '/' => {
                let w = f(0.5);
                v.push(Inc(w - t - 1.0, 0.0, 0.0, h, t + 1.0));
                w
            }
            '(' | ')' => {
                let w = f(0.3);
                let x = if c == '(' { 0.0 } else { -w - s };
                v.push(Anel([x, 0.0, x + 2.0 * w + s, h], s * 0.8, t * 0.5, if c == '(' { [0.0, 0.0, w, h] } else { [0.0, 0.0, 999.0, h] }));
                w
            }
            '%' => {
                let w = f(1.0);
                v.push(Anel([0.0, 0.0, f(0.44), f(0.5)], t + 0.5, t, TUDO));
                v.push(Anel([w - f(0.44), f(0.5), w, h], t + 0.5, t, TUDO));
                v.push(Inc(w * 0.66, 0.0, w * 0.2, h, t));
                w
            }
            _ => return None,
        };
        Some((w, std::mem::take(v)))
    }

    /// Acento sobre (ou sob) a letra, centrado em `cx`; devolve as formas.
    fn marca(&self, m: char, cx: f32) -> Vec<F> {
        let Corpo { h, s, t, .. } = *self;
        let (a, y) = (self.f(0.2).max(3.0), -self.f(0.12).max(2.0));
        let topo = y - a;
        match m {
            '´' => vec![Inc(cx + s * 0.35, topo, cx - s * 0.75, y, s * 0.8)],
            '`' => vec![Inc(cx - s * 1.1, topo, cx, y, s * 0.8)],
            '^' => vec![Inc(cx - t * 0.5, topo, cx - s * 1.15, y, t + 0.5), Inc(cx - t * 0.5, topo, cx + s * 1.15 - t, y, t + 0.5)],
            '~' => vec![Pena(curva(&[[cx - s * 1.2, y - t * 0.6], [cx - s * 0.6, topo - t], [cx + s * 0.4, y + t], [cx + s * 1.2, topo + t * 0.6]]), t + 0.6, t + 0.2)],
            '¨' => vec![Ret(cx - s, y - t - 1.0, cx - s + t + 1.0, y), Ret(cx + s - t - 1.0, y - t - 1.0, cx + s, y)],
            _ => vec![Ret(cx - t * 0.5, h, cx + t * 0.5, h + 1.0 + t * 0.5), Inc(cx - t * 0.2, h + t * 0.5, cx - t * 0.8, h + t + self.f(0.08), s * 0.7)],
        }
    }
}

/// Largura e pixels de um caractere com maiúscula de `h` px; None = a fonte não tem.
pub(crate) fn glifo(c: char, h: i32) -> Option<(i32, Vec<(i32, i32)>)> {
    let (base, acento) = crate::fonte::decompor(c).unwrap_or((c, ' '));
    let base = if base == 'ı' { 'i' } else { base };
    let menor = base.is_lowercase();
    let k = Corpo::novo(if menor { (h as f32 * 0.78).round() } else { h as f32 });
    let desce = h as f32 - k.h;
    let (w, mut formas) = k.letra(base.to_uppercase().next()?)?;
    if acento != ' ' {
        formas.extend(k.marca(acento, w / 2.0));
    }
    let mut px = vec![];
    for y in -h..h * 2 {
        for x in -4..w as i32 + 4 {
            let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5 - desce);
            let cheio = formas.iter().fold(false, |a, f| if matches!(f, Menos(..)) { a && !f.dentro(cx, cy) } else { a || f.dentro(cx, cy) });
            if cheio {
                px.push((x, y));
            }
        }
    }
    // A letra começa na coluna 0, mesmo quando o acento passa da largura dela.
    let x0 = px.iter().map(|p| p.0).min()?.min(0);
    let x1 = px.iter().map(|p| p.0).max()? + 1;
    px.iter_mut().for_each(|p| p.0 -= x0);
    Some((x1.max(w as i32) - x0, px))
}
