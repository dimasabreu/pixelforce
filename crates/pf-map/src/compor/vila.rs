//! Vila: ruas, praça no cruzamento e um lote para cada coisa. As portas olham para o sul, então cada rua leva a sua
//! fileira de lotes ao norte.
use super::{Obra, Pedido};
use crate::modelo::Solo;

#[derive(Clone, Copy, PartialEq)]
enum Lote {
    Predio(&'static str),
    Horta,
    Feira,
    Pomar,
    Lago,
}

impl Obra<'_> {
    pub(super) fn vila(&mut self, p: &Pedido) -> Option<Vec<String>> {
        let quer = self.escolhe(p);
        let tem = |n: &str| quer.contains(&n);
        // Povoado pequeno, ou com rio e ruína no meio: vale a composição de campo.
        if self.w < 26 || self.h < 18 || quer.iter().any(|n| !matches!(*n, "casas" | "praca" | "horta" | "feira" | "pomar" | "lago")) {
            return self.ar_livre_com(p, quer);
        }
        let mut faltou = vec![];
        // Uma rua a cada 13 linhas e uma travessa a cada 40 colunas; a praça fica no cruzamento do meio.
        let ya = 11 + self.g.i(2) as i32;
        let yb = if self.h >= 25 { self.h - 5 - self.g.i(2) as i32 } else { ya };
        // Havendo segunda rua, a travessa chega nela, mesmo com um quarteirão mais baixo.
        let n = ((yb - ya) / 13).max((yb > ya) as i32);
        let ruas: Vec<i32> = (0..=n).map(|k| ya + (yb - ya) * k / n.max(1)).collect();
        let m = (self.w / 42).max(1);
        let travessas: Vec<i32> = (0..m).map(|k| (2 * k + 1) * self.w / (2 * m) + self.g.i(7) as i32 - 3).collect();
        for &y in &ruas {
            for x in 0..self.w {
                self.pinta(x, y, Solo::Trilha);
                self.pinta(x, y + 1, Solo::Trilha);
            }
        }
        for &x in &travessas {
            for y in ya..=yb {
                self.pinta(x, y, Solo::Trilha);
                self.pinta(x + 1, y, Solo::Trilha);
            }
        }
        self.ponto("entrada", 0.6, ya as f32 + 0.5);
        self.ponto("saida", self.w as f32 - 0.6, yb as f32 + 0.5);
        let (cx, cy) = (travessas[travessas.len() / 2], ruas[ruas.len() / 3]);
        if tem("praca") {
            self.largo(cx - 4, cy - 2, 10, 7);
            self.entrou("praca");
        }

        // Faixas de lotes: ao norte de cada rua, cortadas pela praça e pelas travessas.
        let mut faixas = vec![];
        for (k, &y) in ruas.iter().enumerate() {
            let y0 = if k == 0 { 0 } else { ruas[k - 1] + 3 };
            let mut x0 = 1;
            for &t in &travessas {
                let praca = tem("praca") && (t, y) == (cx, cy);
                faixas.push((x0, if praca { t - 5 } else { t - 1 }, y0, y - 1));
                x0 = if praca { t + 7 } else { t + 3 };
                // Na rua mais ao norte não há travessa acima da praça: cabe um lote de frente para ela.
                if praca && k == 0 {
                    faixas.push((t - 4, t + 6, y0, y - 4));
                }
            }
            faixas.push((x0, self.w - 1, y0, y - 1));
        }
        if ruas.len() == 1 {
            faixas.push((1, self.w - 1, ya + 3, self.h - 2));
        }

        // A fila: um de cada pedido primeiro, depois casas até encher. Vila grande repete tudo.
        let mut casas = vec!["casa_a", "loja_a", "cabana_b", "casa_b", "casa_c", "loja_b", "cabana_a"];
        let k = self.g.i(casas.len());
        casas.rotate_left(k);
        let extras: Vec<Lote> = [("horta", Lote::Horta), ("feira", Lote::Feira), ("pomar", Lote::Pomar), ("lago", Lote::Lago)].into_iter().filter(|e| tem(e.0)).map(|e| e.1).collect();
        let mut fila: Vec<Lote> = vec![];
        let voltas = (faixas.iter().map(|f| (f.1 - f.0) as usize).sum::<usize>() / 100).max(1);
        for _ in 0..voltas {
            let mut volta: Vec<Lote> = if tem("casas") { casas.iter().map(|n| Lote::Predio(n)).collect() } else { vec![] };
            for (i, e) in extras.iter().enumerate() {
                volta.insert((1 + i * 2 + self.g.i(2)).min(volta.len()), *e);
            }
            fila.extend(volta);
        }
        if let Some(k) = self.casas.filter(|_| tem("casas")) {
            // O número pedido: corta as que sobram, ou repete.
            let mut ha = 0;
            fila.retain(|l| !matches!(l, Lote::Predio(_)) || { ha += 1; ha <= k });
            fila.extend((ha..k).map(|i| Lote::Predio(casas[i % casas.len()])));
        }
        for f in faixas {
            self.faixa(f, &mut fila);
        }
        for (n, l) in [("horta", Lote::Horta), ("feira", Lote::Feira), ("pomar", Lote::Pomar), ("lago", Lote::Lago)] {
            // Falta quem ficou inteiro na fila.
            if fila.iter().filter(|q| **q == l).count() == voltas { faltou.push(n) } else if tem(n) { self.entrou(n) }
        }
        if self.objetos.iter().any(|o| ["casa_", "loja_", "cabana_"].iter().any(|c| o.nome.starts_with(c))) { self.entrou("casas") } else if tem("casas") { faltou.push("casas") }
        if !self.ligar() {
            return None;
        }
        // Lampiões na beira das ruas, longe das portas.
        for y in ruas {
            let mut x = 3.0 + self.g.r(0.0, 3.0);
            while x < self.w as f32 - 2.0 {
                if self.cabe("lampiao", x, y as f32 + 2.2, 0.15, &|s| s == Solo::Grama) {
                    self.poe("lampiao", x, y as f32 + 2.2);
                }
                x += 8.0 + self.g.r(0.0, 2.0);
            }
        }
        self.margens();
        self.vestir();
        Some(self.falta(p, faltou))
    }

    /// Enche uma faixa (x0..x1, da linha y0 até a linha `y1`, encostada na rua) com o que couber da fila, na ordem.
    fn faixa(&mut self, (x0, x1, y0, y1): (i32, i32, i32, i32), fila: &mut Vec<Lote>) {
        let mut x = x0;
        while x < x1 {
            // O fundo do lote pode esbarrar na praça da rua de cima.
            let livre = |o: &Self, a: i32, w: i32, h: i32| a + w <= x1 && y1 - h + 1 >= y0 && (y1 - h + 1..=y1).all(|l| (a..a + w).all(|c| !o.dentro(c, l) || !o.peca[o.i(c, l)]));
            let Some((k, w, h)) = fila.iter().enumerate().find_map(|(k, l)| { let (w, h) = self.terreno(*l); livre(self, x, w, h).then_some((k, w, h)) }) else {
                x += 1;
                continue;
            };
            let l = fila.remove(k);
            // A sobra vira vão entre os lotes, para as casas não ficarem coladas nem na mesma régua.
            let vao = self.g.i((x1 - x - w).clamp(1, 4) as usize) as i32;
            let (a, b) = (if livre(self, x + vao, w, h) { x + vao } else { x }, y1 - h + 1);
            match l {
                Lote::Predio(n) => {
                    let (c, l) = self.lar(n, a, b, w);
                    if self.g.f() < 0.55 {
                        self.cerca_da_frente(a, a + w - 1, c, l - 1);
                    }
                }
                Lote::Horta => self.canteiro(a + 1, b, w - 2, h - 1),
                Lote::Feira => {
                    self.bancas(a, b, w);
                    self.ramais.push((a + w / 2, b + 7, 2));
                }
                Lote::Pomar => self.arvoredo(a, b, w),
                Lote::Lago => self.espelho(a, b, w, h),
            }
            self.centros.push((a as f32 + w as f32 / 2.0, b as f32 + h as f32 / 2.0));
            x = a + w + 1;
        }
    }

    /// Letras que cada lote ocupa, com o recuo até a rua.
    fn terreno(&self, l: Lote) -> (i32, i32) {
        match l {
            Lote::Predio(n) => { let m = self.medida(n); ((m.esq + m.dir).ceil() as i32 + 2, m.alto.ceil() as i32 + 2) }
            Lote::Horta => (10, 7),
            Lote::Feira => (11, 7),
            Lote::Pomar => (10, 8),
            Lote::Lago => (11, 8),
        }
    }

    /// Cerca baixa na linha `l`, aberta na frente da porta (coluna `c`).
    fn cerca_da_frente(&mut self, x0: i32, x1: i32, c: i32, l: i32) {
        for x in (x0..c - 1).chain(c + 2..=x1) {
            if self.em(x, l) == Solo::Grama {
                self.pinta(x, l, Solo::Cerca);
            }
        }
        // A cerca passa por cima do canteiro: some o que ela pisaria.
        let y = l as f32;
        self.objetos.retain(|o| !((o.y - y).abs() < 0.55 && o.x > x0 as f32 - 0.6 && o.x < x1 as f32 + 0.6 && !o.nome.starts_with("lampiao")));
    }
}
