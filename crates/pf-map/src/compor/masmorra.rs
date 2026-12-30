//! Masmorra: salas com função, ligadas por corredores. A parede de frente ocupa três linhas (`|`) abaixo do `#`; o que
//! se pendura nela tem o pé na linha do chão.
use super::{Obra, Pedido};
use crate::modelo::Solo;

/// Sala em letras: `y0` é a primeira linha da parede de frente; o chão vai de `y0 + 3` a `y1`.
#[derive(Clone, Copy, Debug)]
struct Sala {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
}
impl Sala {
    /// Pé da parede de frente, em tiles.
    fn pe(&self) -> f32 {
        self.y0 as f32 + 2.5
    }
    fn cx(&self) -> f32 {
        (self.x0 + self.x1) as f32 / 2.0
    }
    fn cy(&self) -> f32 {
        (self.y0 + 3 + self.y1) as f32 / 2.0
    }
    fn fundo(&self) -> f32 {
        self.y1 as f32 + 0.5
    }
    fn larg(&self) -> i32 {
        self.x1 - self.x0 + 1
    }
}

type Funcao = fn(&mut Obra<'_>, Sala);
/// Salas de função única, na ordem em que são distribuídas.
const FUNCOES: &[(&str, Funcao)] = &[
    ("tesouro", |o, s| o.tesouro(s)), ("trono", |o, s| o.trono(s)), ("capela", |o, s| o.capela(s)), ("biblioteca", |o, s| o.biblioteca(s)), ("cela", |o, s| o.cela(s)),
    ("dormitorio", |o, s| o.dormitorio(s)), ("deposito", |o, s| o.deposito(s)), ("laboratorio", |o, s| o.laboratorio(s)), ("agua", |o, s| o.canal(s)),
];

impl Obra<'_> {
    pub(super) fn masmorra(&mut self, p: &Pedido) -> Option<Vec<String>> {
        let quer = self.escolhe(p);
        let salas = self.salas();
        if salas.is_empty() {
            return None;
        }
        // Liga por uma árvore a partir da entrada, com uma volta a mais aqui e ali.
        let inicio = self.g.i(salas.len());
        let mut dist = vec![-1i32; salas.len()];
        dist[inicio] = 0;
        let mut grau = vec![0; salas.len()];
        let mut pares: Vec<(usize, usize)> = (0..salas.len()).flat_map(|a| (a + 1..salas.len()).map(move |b| (a, b))).collect();
        for k in (1..pares.len()).rev() {
            let j = self.g.i(k + 1);
            pares.swap(k, j);
        }
        while let Some(&(a, b)) = pares.iter().find(|&&(a, b)| (dist[a] < 0) != (dist[b] < 0) && self.vao(salas[a], salas[b]).is_some()) {
            self.corredor(salas[a], salas[b]);
            let (de, para) = if dist[a] >= 0 { (a, b) } else { (b, a) };
            dist[para] = dist[de] + 1;
            grau[a] += 1;
            grau[b] += 1;
            pares.retain(|q| *q != (a, b));
        }
        if dist.contains(&-1) {
            return None;
        }
        for (a, b) in pares {
            if grau[a] + grau[b] < 5 && self.g.f() < 0.35 && self.vao(salas[a], salas[b]).is_some() {
                self.corredor(salas[a], salas[b]);
                grau[a] += 1;
                grau[b] += 1;
            }
        }

        // Saída na sala mais longe; as funções vão para as outras, o tesouro na mais funda delas.
        let mut ordem: Vec<usize> = (0..salas.len()).filter(|&i| i != inicio).collect();
        ordem.sort_by_key(|&i| (-dist[i], grau[i]));
        let saida = ordem.first().copied().unwrap_or(inicio);
        self.porta(salas[inicio], "passagem", "entrada")?;
        self.porta(salas[saida], "porta_masmorra", "saida")?;
        if ordem.len() > 1 {
            ordem.rotate_left(1);
        }
        let mut faltou = vec![];
        let mut livres = ordem.into_iter();
        // Do pedido entra tudo na ordem; do sorteio, o tesouro sempre e as outras em rodízio.
        let mut funcoes: Vec<&(&str, Funcao)> = FUNCOES.iter().filter(|f| quer.contains(&f.0)).collect();
        if p.com.is_none() && funcoes.len() > 2 {
            let k = self.g.i(funcoes.len() - 1);
            funcoes[1..].rotate_left(k);
        }
        for (n, f) in funcoes {
            match livres.next() {
                Some(i) => { f(self, salas[i]); self.entrou(n); }
                None => faltou.push(*n),
            }
        }
        self.vestibulo(salas[inicio]);
        for i in livres {
            self.vestibulo(salas[i]);
        }
        for s in &salas {
            if quer.contains(&"tochas") {
                self.tochas(*s);
                self.entrou("tochas");
            }
        }
        if quer.contains(&"armadilhas") {
            self.armadilhas(&salas);
        }
        for s in &salas {
            self.miudezas(*s);
        }
        for n in ["tochas", "armadilhas"] {
            if quer.contains(&n) && !self.entrou.iter().any(|e| e == n) {
                faltou.push(n);
            }
        }
        Some(self.falta(p, faltou))
    }

    /// Divide o mapa em fileiras de salas de larguras desiguais e cava o chão.
    fn salas(&mut self) -> Vec<Sala> {
        let nl = ((self.h - 1) / 13).max(1);
        let mut v = vec![];
        for l in 0..nl {
            let (ya, yb) = (l * (self.h - 1) / nl, (l + 1) * (self.h - 1) / nl);
            let nc = ((self.w - 1) / (11 + self.g.i(3) as i32)).max(1);
            // Cortes desencontrados entre as fileiras.
            let mut cortes: Vec<i32> = (0..=nc).map(|c| c * (self.w - 1) / nc).collect();
            for c in 1..nc as usize {
                cortes[c] += self.g.i(4) as i32 - 2;
            }
            for c in 0..nc as usize {
                let (xa, xb) = (cortes[c], cortes[c + 1]);
                let folga = |o: &mut Self, n: i32, min: i32| if n > min { o.g.i(2) as i32 } else { 0 };
                let (a, b, t, f) = (folga(self, xb - xa, 11), folga(self, xb - xa, 12), folga(self, yb - ya, 13), folga(self, yb - ya, 12));
                let s = Sala { x0: xa + 1 + a, y0: ya + 1 + t, x1: xb - 1 - b, y1: yb - 1 - f };
                if s.larg() < 5 || s.y1 - s.y0 < 6 {
                    continue;
                }
                for y in s.y0..=s.y1 {
                    for x in s.x0..=s.x1 {
                        self.pinta(x, y, if y < s.y0 + 3 { Solo::Barranco } else { Solo::Piso });
                    }
                }
                v.push(s);
            }
        }
        v
    }

    /// Onde um corredor de 2 tiles liga as duas salas: (deitado, coluna ou linha).
    fn vao(&self, a: Sala, b: Sala) -> Option<(bool, i32)> {
        let (e, d) = if a.x0 < b.x0 { (a, b) } else { (b, a) };
        let (c, f) = if a.y0 < b.y0 { (a, b) } else { (b, a) };
        if d.x0 > e.x1 && d.x0 - e.x1 < 7 {
            // Lado a lado: linhas de chão em comum.
            let (y0, y1) = (a.y0.max(b.y0) + 4, a.y1.min(b.y1) - 2);
            if y0 <= y1 && !self.no_meio(e, d) {
                return Some((true, (y0 + y1) / 2));
            }
        }
        if f.y0 > c.y1 && f.y0 - c.y1 < 7 {
            let (x0, x1) = (a.x0.max(b.x0) + 1, a.x1.min(b.x1) - 2);
            if x0 <= x1 {
                // Numa ponta do trecho em comum: sobra parede inteira para altar, trono e estante.
                return Some((false, if (a.x0 + b.x1 + a.y0) % 2 == 0 { x0 } else { x1 }));
            }
        }
        None
    }
    fn no_meio(&self, e: Sala, d: Sala) -> bool {
        (e.x1 + 1..d.x0).any(|x| self.em(x, (e.y0 + e.y1) / 2) != Solo::Parede)
    }

    fn corredor(&mut self, a: Sala, b: Sala) {
        let Some((deitado, k)) = self.vao(a, b) else { return };
        if deitado {
            let (e, d) = if a.x0 < b.x0 { (a, b) } else { (b, a) };
            for x in e.x1 + 1..d.x0 {
                for y in k - 3..k + 2 {
                    self.pinta(x, y, if y < k { Solo::Barranco } else { Solo::Piso });
                }
            }
            self.reserva(e.x1 - 1, k, d.x0 + 1, k + 1, true);
        } else {
            let (c, f) = if a.y0 < b.y0 { (a, b) } else { (b, a) };
            for y in c.y1 + 1..f.y0 + 3 {
                for x in k..k + 2 {
                    self.pinta(x, y, Solo::Piso);
                }
            }
            self.reserva(k, c.y1 - 1, k + 1, f.y0 + 4, true);
        }
    }

    /// Passagem na parede de frente, com o ponto logo adiante.
    fn porta(&mut self, s: Sala, nome: &str, ponto: &str) -> Option<()> {
        let mut v: Vec<i32> = (s.x0 + 1..s.x1).filter(|&x| self.muro(s, x as f32, 1.0)).collect();
        v.sort_by_key(|&x| (x as f32 - s.cx()).abs() as i32);
        // Nem sempre no meio.
        let x = *v.get(self.g.i(v.len().min(4)))?;
        self.pendura(nome, x as f32, s);
        self.reserva(x - 1, s.y0 + 3, x + 1, s.y0 + 4, true);
        self.ponto(ponto, x as f32, s.pe() + 0.7);
        Some(())
    }

    /// Meio do maior trecho inteiro da parede de frente: lugar da peça principal da sala.
    fn nobre(&self, s: Sala) -> f32 {
        let (mut melhor, mut ini) = ((0, s.cx()), s.x0);
        for x in s.x0..=s.x1 + 1 {
            if x > s.x1 || self.em(x, s.y0 + 1) != Solo::Barranco || self.peca[self.i(x, s.y0 + 3)] {
                if x - ini > melhor.0 {
                    melhor = (x - ini, (ini + x - 1) as f32 / 2.0);
                }
                ini = x + 1;
            }
        }
        melhor.1
    }

    /// A parede de frente está inteira de `x - l` a `x + l`, sem nada pendurado?
    fn muro(&self, s: Sala, x: f32, l: f32) -> bool {
        ((x - l).floor() as i32..=(x + l).ceil() as i32).all(|c| c >= s.x0 - 1 && c <= s.x1 + 1 && self.em(c, s.y0 - 1) == Solo::Parede && (c < s.x0 || c > s.x1 || self.em(c, s.y0 + 1) == Solo::Barranco))
            && self.objetos.iter().all(|o| (o.y - s.pe()).abs() > 0.1 || (o.x - x).abs() >= l + 0.9)
    }
    fn pendura(&mut self, nome: &str, x: f32, s: Sala) {
        self.poe(nome, x, s.pe());
    }

    /// Móvel no chão da sala, se couber sem fechar corredor nem porta.
    pub(super) fn movel(&mut self, nome: &str, x: f32, y: f32) -> bool {
        let nome = self.variante(nome, x, y);
        let b = self.medida(&nome).base.unwrap_or([-0.3, -0.25, 0.3, 0.1]);
        let chao = ((y + b[1] + 0.1).round() as i32..=(y + b[3] - 0.1).round() as i32).all(|l| ((x + b[0] + 0.1).round() as i32..=(x + b[2] - 0.1).round() as i32).all(|c| matches!(self.em(c, l), Solo::Piso | Solo::Tapete) && !self.peca[self.i(c, l)]));
        let cabe = chao && self.solta(&nome, x, y, 0.06);
        if cabe {
            self.poe(&nome, x, y);
        }
        cabe
    }
    fn moveis(&mut self, v: &[(&str, f32, f32)]) {
        for (n, x, y) in v {
            self.movel(n, *x, *y);
        }
    }

    /// Mesa com a cadeira ao lado (`dx`, `dy` a partir dela). Cadeira sem mesa não entra.
    fn mesa(&mut self, x: f32, y: f32, dx: f32, dy: f32) {
        if self.movel("mesa", x, y) {
            self.movel("cadeira", x + dx, y + dy);
        }
    }

    fn tapete(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                if self.em(x, y) == Solo::Piso {
                    self.pinta(x, y, Solo::Tapete);
                }
            }
        }
    }

    fn tochas(&mut self, s: Sala) {
        // Nos cantos e, na sala larga, a cada quatro tiles.
        let n = ((s.larg() as f32 / 4.2).round() as i32).max(2);
        for k in 0..n {
            let x = s.x0 as f32 + 0.6 + k as f32 * (s.larg() as f32 - 2.2) / (n - 1) as f32;
            // Desvia de porta, estandarte e estante: tocha tapada não ilumina.
            let livre = |o: &Self, x: f32| {
                o.muro(s, x, 0.45) && o.objetos.iter().all(|q| {
                    let m = o.medida(&q.nome);
                    q.y < s.pe() + 0.1 || q.y - m.alto > s.pe() - 0.9 || q.y > s.fundo() || x + 0.3 < q.x - m.esq || x - 0.3 > q.x + m.dir
                })
            };
            if let Some(x) = [0.0, 0.9, -0.9, 1.8, -1.8].iter().map(|d| x + d).find(|&x| x > s.x0 as f32 && x < s.x1 as f32 && livre(self, x)) {
                self.pendura("tocha", x, s);
            }
        }
    }

    fn capela(&mut self, s: Sala) {
        let (cx, pe) = (self.nobre(s).round(), s.pe());
        let c = cx as i32;
        self.tapete(c - 1, s.y0 + 4, c + 1, s.y1);
        self.movel("altar", cx, pe + 1.5);
        for d in [-1.0, 1.0] {
            if self.muro(s, cx + d * 2.6, 0.7) {
                self.pendura("estandarte", cx + d * 2.6, s);
            }
            self.movel("velas", cx + d * 2.4, pe + 1.3);
            let mut y = pe + 3.3;
            while y < s.fundo() - 0.4 {
                self.movel("banco", cx + d * 3.1, y);
                y += 1.6;
            }
        }
        self.ponto("altar", cx, pe + 2.1);
    }

    fn biblioteca(&mut self, s: Sala) {
        let (cx, pe) = (s.cx(), s.pe());
        // Estantes encostadas na parede, deixando a fresta da tocha.
        let mut x = s.x0 as f32 + 0.75;
        while x < s.x1 as f32 - 0.2 {
            if self.muro(s, x, 0.8) {
                self.movel("estante", x, pe + 0.7);
            }
            x += 2.25;
        }
        let cy = s.cy() + 1.0;
        let c = cx.round() as i32;
        self.tapete(c - 2, cy as i32 - 1, c + 2, cy as i32 + 1);
        self.mesa(cx, cy + 0.3, -0.6, 0.9);
        for d in [-1.0, 1.0] {
            // Segunda fileira, quando a sala é funda.
            self.moveis(&[("estante", cx + d * (s.larg() as f32 / 2.0 - 1.2), s.fundo() - 0.4), ("vaso", cx + d * (s.larg() as f32 / 2.0 - 0.5), pe + 2.2)]);
        }
        self.ponto("biblioteca", cx + 0.9, cy + 1.1);
    }

    fn dormitorio(&mut self, s: Sala) {
        let pe = s.pe();
        let mut x = s.x0 as f32 + 0.6;
        let mut k = 0;
        while x < s.x1 as f32 + 0.1 {
            // Cama, baú ao pé da vizinha, cama...
            if k % 2 == 0 { self.movel("cama", x, pe + 2.5); } else { let n = ["bau", "vaso", "caixote"][self.g.i(3)]; self.movel(n, x, pe + 0.95); }
            x += 1.75;
            k += 1;
        }
        let (cx, cy) = (s.cx(), s.fundo() - 1.6);
        let c = cx.round() as i32;
        self.tapete(c - 2, cy as i32 - 1, c + 2, cy as i32 + 1);
        self.mesa(cx - 0.4, cy, 2.0, 0.1);
        self.movel("barril", s.x1 as f32, s.fundo() - 0.3);
    }

    fn deposito(&mut self, s: Sala) {
        // Pilhas nos cantos e ao longo da parede; o meio fica livre.
        let n = 3 + s.larg() / 2;
        for k in 0..n * 3 {
            let borda = self.g.f();
            let (x, y) = if borda < 0.55 { (s.x0 as f32 + 0.2 + self.g.f() * (s.larg() as f32 - 1.4), s.pe() + 0.7 + self.g.f() * 0.9) } else { (if self.g.f() < 0.5 { s.x0 as f32 + self.g.f() * 1.2 } else { s.x1 as f32 - self.g.f() * 1.2 }, s.pe() + 1.0 + self.g.f() * (s.fundo() - s.pe() - 1.3)) };
            let nome = ["barril", "caixote", "saco", "barril", "caixote", "vaso"][k as usize % 6];
            self.movel(nome, x, y);
        }
        self.moveis(&[("lenha", s.cx(), s.fundo() - 0.4)]);
    }

    fn cela(&mut self, s: Sala) {
        // Grade de parede a parede, com a porta aberta no meio.
        let l = s.pe() + 3.6;
        let c = s.cx().round() as i32;
        for x in s.x0..=s.x1 {
            // Peças de um tile que encostam uma na outra.
            if x != c && x != c + 1 && !self.peca[self.i(x, l.round() as i32)] && self.em(x, l.round() as i32) == Solo::Piso {
                self.poe("grade", x as f32, l);
            }
        }
        for d in [-1.0f32, 1.0] {
            let x = s.cx() + d * (s.larg() as f32 / 2.0 - 1.4);
            if self.muro(s, x, 0.6) {
                self.pendura("correntes", x, s);
            }
        }
        self.moveis(&[("cama", s.x0 as f32 + 0.4, s.pe() + 2.7), ("ossada", s.x1 as f32 - 1.0, s.pe() + 1.6), ("vaso", s.x1 as f32, s.pe() + 0.9)]);
        let y = s.fundo() - 0.9;
        self.mesa(s.x1 as f32 - 1.6, y, -1.9, 0.1);
        self.moveis(&[("barril", s.x0 as f32 + 0.2, y + 0.4), ("caixote", s.x0 as f32 + 1.4, y + 0.5)]);
        self.ponto("cela", c as f32 + 0.5, s.pe() + 2.2);
    }

    fn tesouro(&mut self, s: Sala) {
        let (cx, pe) = (s.cx(), s.pe());
        let c = self.nobre(s).round() as i32;
        self.tapete(c - 1, s.y0 + 4, c + 1, s.y1 - 1);
        self.movel("bau", c as f32, pe + 1.9);
        for d in [-1.0f32, 1.0] {
            self.moveis(&[("estatua", c as f32 + d * 2.3, pe + 1.6), ("vaso", c as f32 + d * 1.5, pe + 1.0), ("vaso", c as f32 + d * 3.6, pe + 1.0), ("pilar", cx + d * (s.larg() as f32 / 2.0 - 0.6), s.fundo() - 1.0)]);
            if self.muro(s, c as f32 + d * 3.6, 0.7) {
                self.pendura("estandarte", c as f32 + d * 3.6, s);
            }
        }
        self.ponto("bau", c as f32, pe + 2.0);
    }

    fn trono(&mut self, s: Sala) {
        let pe = s.pe();
        let c = self.nobre(s).round() as i32;
        self.tapete(c - 1, s.y0 + 3, c + 1, s.y1);
        self.movel("trono", c as f32, pe + 1.7);
        for d in [-1.0f32, 1.0] {
            if self.muro(s, c as f32 + d * 2.2, 0.7) {
                self.pendura("estandarte", c as f32 + d * 2.2, s);
            }
            // Mais longe que a altura de um pilar, senão viram uma coluna só.
            let mut y = pe + 2.4;
            while y < s.fundo() - 0.2 {
                self.movel("pilar", c as f32 + d * 3.3, y);
                y += 3.7;
            }
        }
        self.ponto("trono", c as f32, pe + 2.6);
    }

    fn laboratorio(&mut self, s: Sala) {
        let (cx, pe) = (s.cx(), s.pe());
        self.moveis(&[
            ("caldeirao", cx, s.cy() + 0.9), ("estante", s.x0 as f32 + 0.8, pe + 0.7), ("estante", s.x1 as f32 - 0.8, pe + 0.7),
            ("velas", cx - 1.4, s.cy() + 0.2), ("velas", cx + 1.4, s.cy() + 0.3), ("velas", cx - 1.0, s.cy() + 1.8), ("velas", cx + 1.0, s.cy() + 1.8),
            ("vaso", s.x0 as f32, s.fundo() - 0.4), ("vaso", s.x0 as f32 + 1.1, s.fundo() - 0.3), ("caixote", s.x1 as f32, s.fundo() - 0.4),
        ]);
        self.mesa(cx + 3.6, s.cy() + 1.0, 0.0, 1.0);
        self.ponto("caldeirao", cx, s.cy() + 1.8);
    }

    /// Canal que atravessa a sala, com ponte de 2 tiles.
    fn canal(&mut self, s: Sala) {
        let c = s.cx().round() as i32;
        let m = ((s.y0 + 3 + s.y1) / 2).clamp(s.y0 + 5, s.y1 - 2);
        for y in s.y0 + 3..=s.y1 {
            for x in c - 1..=c + 1 {
                if self.em(x, y) == Solo::Piso && !self.peca[self.i(x, y)] {
                    self.pinta(x, y, Solo::Agua);
                }
            }
        }
        for y in m..m + 2 {
            for x in c - 2..=c + 2 {
                self.pinta(x, y, Solo::Ponte);
            }
        }
        self.reserva(c - 4, m - 1, c + 4, m + 2, true);
        for d in [-1.0f32, 1.0] {
            self.moveis(&[("pilar", c as f32 + d * 3.0, s.pe() + 3.3), ("vaso", c as f32 + d * 3.2, s.fundo() - 0.4)]);
        }
    }

    fn vestibulo(&mut self, s: Sala) {
        let (cx, cy) = (s.cx(), s.cy());
        let c = cx.round() as i32;
        let k = self.g.f();
        if k < 0.7 {
            self.tapete(c - 1, cy as i32 - 1, c + 1, cy as i32 + 2);
        }
        // Colunas abaixo da linha das tochas, para não tapar nenhuma.
        let l = s.larg() as f32 / 2.0 - 1.4;
        for d in [-1.0f32, 1.0] {
            let n = if self.g.f() < 0.75 { "pilar" } else { "pilar_quebrado" };
            self.moveis(&[(n, cx + d * l, s.pe() + 3.3), ("pilar", cx + d * l, s.fundo() - 0.6)]);
        }
        if k < 0.35 { self.movel("estatua", c as f32, cy + 0.6); } else if k > 0.7 { self.movel("fonte", c as f32, cy + 1.2); }
    }

    /// Sobra de vida nos cantos: osso, caco, cogumelo.
    fn miudezas(&mut self, s: Sala) {
        for _ in 0..(s.larg() * (s.y1 - s.y0 - 2)) / 16 {
            let n = ["pedra_pequena", "ossada", "cogumelo", "escombros", "vaso", "pedra_pequena"][self.g.i(6)];
            let (x, y) = (s.x0 as f32 + self.g.f() * (s.larg() as f32 - 1.0), s.pe() + 0.8 + self.g.f() * (s.fundo() - s.pe() - 1.0));
            // Só perto das paredes e fora do tapete: o meio é de passagem.
            let beira = (x - s.x0 as f32).min(s.x1 as f32 - x).min(y - s.pe()).min(s.fundo() - y);
            if beira < 1.7 && self.em(x.round() as i32, y.round() as i32) == Solo::Piso && self.vao_livre(x, y, 1.2) {
                self.movel(n, x, y);
            }
        }
    }

    /// Espinhos na frente do baú e nos corredores deitados.
    fn armadilhas(&mut self, salas: &[Sala]) {
        let bau = self.pontos.iter().find(|p| p.nome == "bau").map(|p| (p.x, p.y));
        let mut pos: Vec<(f32, f32)> = vec![];
        if let Some((x, y)) = bau {
            pos.extend([-1.0, 0.0, 1.0].map(|d| (x + d, y.round() + 2.25)));
        }
        for s in salas {
            // Um tile de cada lado da passagem: dá para desviar.
            for y in s.y0 + 3..s.y1 {
                let x = s.x1 + 2;
                if self.dentro(x, y) && self.em(x, y) == Solo::Piso && self.em(x, y - 1) == Solo::Barranco && self.g.f() < 0.6 {
                    pos.push((x as f32, y as f32 + self.g.i(2) as f32 + 0.25));
                }
            }
        }
        for (x, y) in pos {
            if matches!(self.em(x.round() as i32, y.round() as i32), Solo::Piso | Solo::Tapete) && self.solta("armadilha", x, y, 0.0) {
                self.poe("armadilha", x, y);
                self.entrou("armadilhas");
            }
        }
    }
}
