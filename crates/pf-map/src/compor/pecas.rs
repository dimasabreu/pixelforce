//! Ar livre: rio, ponte, platô, trilha e as peças (praça, acampamento, ruína, casa...). Cada peça conhece o tamanho das
//! suas artes, reserva o próprio terreno e diz de onde sai o caminho até a trilha.
use super::{Obra, Pedido};
use crate::modelo::Solo;
use std::f32::consts::TAU;

impl Obra<'_> {
    /// Sorteia o que entra. Pedido explícito vale à risca; o do bioma varia com a semente, para dois mapas não saírem iguais.
    pub(super) fn escolhe(&mut self, p: &Pedido) -> Vec<&'static str> {
        let mut v: Vec<&'static str> = match &p.com {
            Some(v) => v.clone(),
            // Quanto maior o mapa, mais do bioma aparece nele.
            None => {
                let vezes = ((self.w * self.h) as f32 / 1320.0).max(1.0);
                self.r.padrao.iter().filter(|e| self.g.f() < 1.0 - (1.0 - e.1).powf(vezes)).map(|e| e.0).collect()
            }
        };
        v.retain(|n| !p.sem.contains(n));
        // Ponte precisa de rio.
        if v.contains(&"ponte") && !v.contains(&"rio") {
            if p.com.is_some() && !p.sem.contains(&"rio") { v.push("rio") } else { v.retain(|n| *n != "ponte") }
        }
        // No sorteio, um mapa não leva mais peças do que respira: o rio e a trilha já contam.
        if p.com.is_none() && !self.r.masmorra {
            let cabem = (self.w * self.h / 230).max(1) as usize;
            // O que o bioma tem sempre (o oásis do deserto, as casas da vila) não entra no corte.
            let sobra = |v: &[&str]| -> Vec<usize> { (0..v.len()).filter(|&k| v[k] != "rio" && self.r.padrao.iter().any(|e| e.0 == v[k] && e.1 < 1.0)).collect() };
            while v.iter().filter(|n| !matches!(**n, "rio" | "ponte")).count() > cabem {
                let k = sobra(&v);
                if k.is_empty() {
                    break;
                }
                v.remove(k[self.g.i(k.len())]);
            }
        }
        v
    }

    pub(super) fn ar_livre(&mut self, p: &Pedido) -> Option<Vec<String>> {
        let quer = self.escolhe(p);
        self.ar_livre_com(p, quer)
    }

    pub(super) fn ar_livre_com(&mut self, p: &Pedido, quer: Vec<&'static str>) -> Option<Vec<String>> {
        let tem = |n: &str| quer.contains(&n);
        let mut faltou: Vec<&str> = vec![];
        // A trilha segue o lado comprido na maioria das vezes; o rio a corta, ou corre ao lado quando não há ponte.
        let deitada = self.g.f() < if self.w * 5 < self.h * 6 { 0.35 } else { 0.68 };
        let mut pontes = vec![];
        if tem("rio") {
            let em_pe = deitada == tem("ponte");
            let lado = if em_pe { self.w } else { self.h };
            if lado < 15 {
                faltou.push("rio");
            } else {
                let f = if !tem("ponte") { 0.16 } else if em_pe { self.g.r(0.30, 0.42) } else { self.g.r(0.46, 0.56) };
                let c = if em_pe && self.g.f() < 0.5 || !tem("ponte") && self.g.f() < 0.5 { 1.0 - f } else { f };
                self.rio(em_pe, c * lado as f32);
                self.entrou("rio");
                if tem("ponte") {
                    pontes = self.ponte(em_pe)?;
                    self.entrou("ponte");
                }
            }
        }
        if tem("plato") {
            if self.plato() { self.entrou("plato") } else { faltou.push("plato") }
            // Mapa grande tem serra em mais de um lugar.
            for _ in 0..self.w * self.h / 2600 {
                self.plato();
            }
        }
        let mut portas: Vec<[(i32, i32); 2]> = pontes.into_iter().collect();
        if tem("praca") {
            match self.praca(deitada) {
                Some(q) => { portas.push(q); self.entrou("praca"); }
                None => faltou.push("praca"),
            }
        }
        self.trilha(deitada, portas)?;
        // Das maiores para as menores: a que sobra ainda acha lugar.
        type Peca = for<'x, 'y> fn(&'x mut Obra<'y>) -> bool;
        let pecas: [(&str, Peca); 9] = [
            ("cemiterio", |o| o.cemiterio()), ("casas", |o| { let n = o.casas.unwrap_or(if o.r.nome == "vila" { 3 } else { 1 }); (0..n).filter(|_| o.casa()).count() > 0 }), ("ruinas", |o| o.ruinas()), ("lago", |o| o.lago()), ("acampamento", |o| o.acampamento()),
            ("pomar", |o| o.pomar()), ("feira", |o| o.feira()), ("circulo_de_pedras", |o| o.circulo()), ("horta", |o| o.horta()),
        ];
        for (n, f) in pecas {
            if tem(n) {
                if f(self) { self.entrou(n) } else { faltou.push(n) }
            }
        }
        if p.com.is_none() && self.centros.is_empty() {
            // O sorteado não coube num mapa pequeno: entra a primeira peça do bioma que couber.
            let outras: Vec<&'static str> = self.r.padrao.iter().map(|e| e.0).filter(|e| !p.sem.contains(e)).collect();
            match outras.into_iter().find_map(|e| pecas.iter().find(|q| q.0 == e && q.1(self))) {
                Some(q) => self.entrou(q.0),
                None => self.achado(&p.sem),
            }
        }
        // Mapa grande: uma peça para cada pedaço de uns 20×20 tiles, repetindo as que ele já tem.
        let repete: Vec<Peca> = pecas.iter().filter(|q| self.entrou.iter().any(|e| e == q.0) && !(q.0 == "casas" && self.casas.is_some())).map(|q| q.1).collect();
        let mut recusas = 0;
        while !repete.is_empty() && self.centros.len() < (self.w * self.h / 420) as usize && recusas < repete.len() * 2 {
            let k = self.g.i(repete.len());
            recusas = if repete[k](self) { 0 } else { recusas + 1 };
        }
        if !self.ligar() {
            return None;
        }
        self.margens();
        self.vestir();
        Some(self.falta(p, faltou))
    }

    /// O que ficou de fora e faz falta: tudo o que foi pedido, e do sorteio só o que o bioma tem sempre (cemitério sem
    /// túmulo não serve).
    pub(super) fn falta(&self, p: &Pedido, faltou: Vec<&str>) -> Vec<String> {
        let sempre = |n: &str| self.r.padrao.iter().any(|e| e.0 == n && e.1 >= 1.0);
        faltou.into_iter().filter(|n| p.com.is_some() || sempre(n)).map(String::from).collect()
    }

    pub(super) fn entrou(&mut self, n: &str) {
        if !self.entrou.iter().any(|e| e == n) {
            self.entrou.push(n.into());
        }
    }

    /// Rio de borda a borda: o eixo serpenteia e a largura respira.
    fn rio(&mut self, em_pe: bool, centro: f32) {
        let n = if em_pe { self.h } else { self.w };
        let larg = self.g.r(4.0, 5.4);
        let (a1, a2) = (self.g.r(1.2, 2.4), self.g.r(0.5, 1.1));
        let (f1, f2) = (self.g.f() * TAU, self.g.f() * TAU);
        for i in 0..n {
            let u = i as f32;
            let c = centro + a1 * (u / 17.0 * TAU + f1).sin() + a2 * (u / 7.5 * TAU + f2).sin();
            let l = larg + (self.ruido(u, 0.0, 0.16, 0x9A) - 0.5) * 3.0;
            for j in (c - l / 2.0).ceil() as i32..=(c + l / 2.0).floor() as i32 {
                if em_pe { self.pinta(j, i, Solo::Agua) } else { self.pinta(i, j, Solo::Agua) }
            }
        }
    }

    /// Ponte de 2 tiles no trecho mais estreito e reto do rio. Devolve os nós da trilha nas duas pontas.
    fn ponte(&mut self, em_pe: bool) -> Option<Vec<[(i32, i32); 2]>> {
        // Trabalha em (ao longo do rio, através dele).
        let (n, lado) = if em_pe { (self.h, self.w) } else { (self.w, self.h) };
        let agua = |o: &Self, u: i32, v: i32| (if em_pe { o.em(v, u) } else { o.em(u, v) }) == Solo::Agua;
        let alvo = n as f32 * self.g.r(0.42, 0.66);
        let vao = |o: &Self, u: i32| {
            let v: Vec<i32> = (0..lado).filter(|&v| (0..2).any(|k| agua(o, u + k, v))).collect();
            (*v.first().unwrap_or(&0), *v.last().unwrap_or(&0))
        };
        let u = (4..n - 5).min_by_key(|&u| { let (a, b) = vao(self, u); (b - a) * 30 + ((u as f32 - alvo).abs() * 14.0) as i32 })?;
        let (a, b) = vao(self, u);
        if a < 4 || b > lado - 5 {
            return None;
        }
        let p = |u: i32, v: i32| if em_pe { (v, u) } else { (u, v) };
        for v in a - 1..=b + 1 {
            for k in 0..2 {
                let (x, y) = p(u + k, v);
                self.pinta(x, y, Solo::Ponte);
            }
        }
        let (q, r) = (p(u - 1, a - 2), p(u + 2, b + 2));
        self.reserva(q.0, q.1 - (!em_pe) as i32, r.0, r.1, true);
        let nos = [p(u, a - 3), p(u, b + 2)];
        self.abre(&nos, 2);
        Some(vec![nos])
    }

    /// Platô de contorno irregular, solto ou saindo da borda de cima do mapa, com escada e um achado no alto.
    fn plato(&mut self) -> bool {
        const F: i32 = 2;
        let mut lugar = None;
        for (pw, ph) in [(14, 7), (12, 6), (10, 6), (9, 5), (7, 4)] {
            if pw * 2 > self.w || (ph + F + 2) * 2 > self.h {
                continue;
            }
            let mut v = vec![];
            for y in 0..=(self.h / 2 - ph).max(0) {
                for x in 0..=self.w - pw {
                    if y == 1 || x == 1 || x == self.w - pw - 1 {
                        continue;
                    }
                    let livre = (y - 1..=y + ph + F + 2).all(|l| (x - 2..=x + pw + 1).all(|c| !self.dentro(c, l) || self.solo[self.i(c, l)] == Solo::Grama && !self.peca[self.i(c, l)]));
                    if livre {
                        // Saindo da borda parece continuação da serra; solto, uma mesa.
                        v.push((if y == 0 { 3.0 } else { 0.0 } + if x == 0 || x == self.w - pw { 1.5 } else { 0.0 } + self.ruido(x as f32, y as f32, 0.4, 0x91A) * 7.0, x, y));
                    }
                }
            }
            if let Some(m) = v.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)) {
                lugar = Some((m.1, m.2, pw, ph));
                break;
            }
        }
        let Some((x0, y0, pw, ph)) = lugar else { return false };
        let (xe, xd) = (x0 > 0, x0 + pw < self.w);
        // Beira de baixo em patamares de 3 colunas ou mais; os cantos livres recuam.
        let fundo = y0 + ph - 1;
        let mut linha = vec![fundo; pw as usize];
        let mut c = 0;
        while c < pw {
            let n = (3 + self.g.i(4) as i32).min(pw - c);
            let n = if pw - c - n < 3 { pw - c } else { n };
            let k = if self.g.f() < 0.45 { 1 } else { 0 };
            (c..c + n).for_each(|i| linha[i as usize] = fundo - k);
            c += n;
        }
        let meio = |c: i32| (c as f32 - (pw - 1) as f32 / 2.0).abs() < pw as f32 / 2.0 - 2.5;
        let topo: Vec<i32> = (0..pw).map(|c| if y0 == 0 { 0 } else { y0 + if !meio(c) { 1 } else { (self.ruido(c as f32, 7.0, 0.3, 0x55) > 0.55) as i32 } }).collect();
        for c in 0..pw {
            let canto = xe && c == 0 || xd && c == pw - 1;
            let l1 = linha[c as usize] - canto as i32;
            linha[c as usize] = l1;
            for l in topo[c as usize]..=l1 {
                self.pinta(x0 + c, l, Solo::Plato);
            }
            for k in 1..=F {
                self.pinta(x0 + c, l1 + k, Solo::Barranco);
            }
        }
        // Escada no patamar reto mais comprido.
        let ls = if pw >= 12 && self.g.f() < 0.5 { 3 } else { 2 };
        let cabe = |c: i32| c >= 1 && c + ls < pw && (c - 1..=c + ls).all(|i| linha[i as usize] == linha[c as usize]);
        let cs: Vec<i32> = (0..pw).filter(|&c| cabe(c)).collect();
        let Some(&c) = cs.get(self.g.i(cs.len().max(1))) else { return false };
        let l = linha[c as usize];
        for i in 0..ls {
            for k in 1..=F {
                self.pinta(x0 + c + i, l + k, Solo::Escada);
            }
        }
        self.reserva(x0 - 1, y0 - 1, x0 + pw, fundo + F, false);
        // Pé da escada livre e à vista; subida desimpedida no alto.
        self.reserva(x0 + c - 1, l - 1, x0 + c + ls, l + F + 2, true);
        for y in l + F + 1..=l + F + 2 {
            for i in 0..ls {
                if self.dentro(x0 + c + i, y) {
                    let k = self.i(x0 + c + i, y);
                    self.peca[k] = false;
                }
            }
        }
        self.ramais.push((x0 + c + (ls - 2) / 2, l + F + 1, 2));
        self.centros.push((x0 as f32 + pw as f32 / 2.0, y0 as f32 + ph as f32 / 2.0));
        self.ponto("mirante", (x0 + c) as f32 + (ls - 1) as f32 / 2.0, l as f32 - 0.5);
        // O achado: no lado do platô mais longe da escada.
        let esq = c + ls / 2 > pw / 2;
        let ax = x0 as f32 + if esq { 2.5 } else { pw as f32 - 3.5 };
        let ay = topo[0].max(if y0 == 0 { 2 } else { y0 }) as f32 + (l - y0) as f32 * 0.45;
        match self.g.i(4) {
            0 | 1 => {
                self.poe("bau", ax, ay);
                self.ponto("bau", ax, ay);
                self.poe("pedra_media", ax + if esq { 1.8 } else { -1.8 }, ay - 0.3);
            }
            2 => {
                self.poe("estatua", ax, ay);
                self.poe("flores", ax - 1.2, ay + 0.5);
                self.poe("flores", ax + 1.2, ay + 0.4);
            }
            _ => {
                for (k, d) in [(-1.3f32, 0.0), (0.0, -0.7), (1.3, 0.1)] {
                    self.poe("menir", ax + k, ay + d);
                }
            }
        }
        self.reserva(ax as i32 - 1, ay as i32 - 2, ax as i32 + 2, ay as i32 + 1, true);
        // Mata no alto, sem tampar a subida nem o achado: é ela que faz o platô parecer parte do lugar.
        for k in 0..pw * ph / 3 {
            let (a, b) = (x0 as f32 + self.g.r(0.4, pw as f32 - 1.4), y0 as f32 + 1.0 + self.g.r(0.0, ph as f32 - 1.8));
            let n = if k < pw / 2 { self.especie(a, b) } else { let r = self.g.f(); if r > 0.8 { "pedra_pequena" } else { super::mata::pesa(self.r.sub, r / 0.8) } };
            let n = self.variante(n, a, b);
            if self.cabe(&n, a, b, if k < pw / 2 { 0.5 } else { 0.2 }, &|s| s == Solo::Plato) && self.vao_livre(a, b, if k < pw / 2 { 1.7 } else { 0.8 }) {
                self.poe(&n, a, b);
            }
        }
        true
    }

    /// Praça de pedra atravessada pela trilha. Devolve os nós de entrada e saída dela.
    fn praca(&mut self, deitada: bool) -> Option<[(i32, i32); 2]> {
        let (cx, cy) = (self.w as f32 / 2.0, self.h as f32 / 2.0);
        for (w, h) in [(9, 7), (8, 6), (7, 6)] {
            if w + 6 > self.w || h + 5 > self.h {
                continue;
            }
            // Perto do meio, no rumo da trilha.
            let gosto = |x: f32, y: f32| -(if deitada { (y - cy).abs() * 1.6 + (x - cx).abs() * 0.4 } else { (x - cx).abs() * 1.6 + (y - cy).abs() * 0.4 });
            // Folga para a trilha entrar e sair.
            let Some((x, y)) = self.lugar(w + 2, h + 2, &gosto) else { continue };
            let (x, y) = (x + 1, y + 1);
            self.largo(x, y, w, h);
            let (mx, my) = (x + (w - 2) / 2, y + (h - 2) / 2);
            let nos = if deitada { [(x - 2, my), (x + w, my)] } else { [(mx, y - 2), (mx, y + h)] };
            self.abre(&nos, 2);
            return Some(nos);
        }
        None
    }

    /// O chão e os móveis da praça.
    pub(super) fn largo(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for l in 0..h {
            for c in 0..w {
                if !((c == 0 || c == w - 1) && (l == 0 || l == h - 1)) {
                    self.pinta(x + c, y + l, Solo::Pedra);
                }
            }
        }
        self.reserva(x - 1, y - 1, x + w, y + h, true);
        let (cx, cy) = (x as f32 + (w - 1) as f32 / 2.0, y as f32 + (h - 1) as f32 / 2.0);
        let vila = matches!(self.r.nome, "vila" | "neve");
        match self.g.i(3) {
            0 => self.poe("estatua", cx, cy + 0.6),
            1 if vila => self.poe("poco", cx, cy + 0.8),
            _ => self.poe("fonte", cx, cy + 0.9),
        }
        let quina = [(x as f32 + 0.5, y as f32 + 0.8), ((x + w) as f32 - 1.5, y as f32 + 0.8), (x as f32 + 0.5, (y + h) as f32 - 1.1), ((x + w) as f32 - 1.5, (y + h) as f32 - 1.1)];
        let luz = vila || self.g.f() < 0.35;
        for (px, py) in quina {
            let n = if luz { "lampiao" } else if self.g.f() < 0.62 { "pilar" } else { "pilar_quebrado" };
            self.poe(n, px, py);
        }
        for d in [-1.0, 1.0] {
            if w >= 9 {
                self.poe("banco", cx + d * (w as f32 / 2.0 - 3.0), y as f32 + 0.7);
            }
        }
        self.ponto("praca", cx, cy + 1.9);
    }

    /// Trilha de borda a borda, passando pela ponte e pela praça na ordem em que aparecem.
    fn trilha(&mut self, deitada: bool, mut portas: Vec<[(i32, i32); 2]>) -> Option<()> {
        portas.sort_by_key(|q| if deitada { q[0].0 } else { q[0].1 });
        let (n, lado) = if deitada { (self.h, self.w) } else { (self.w, self.h) };
        // Em mapa baixo, a trilha corre por um lado e deixa o outro inteiro para as peças.
        let meio = n as f32 * if n >= 20 { 0.5 } else if self.g.f() < 0.5 { 0.26 } else { 0.70 };
        // Ponta na borda: chão livre com folga, perto da altura do primeiro destino (com algum desvio).
        let ponta = |o: &mut Self, v: i32, perto: Option<(i32, i32)>| {
            let alvo = perto.map_or(meio, |q| if deitada { q.1 } else { q.0 } as f32) + o.g.r(-0.22, 0.22) * if n >= 20 { n } else { 6 } as f32;
            (2..n - 3)
                .filter(|&u| (-2..4).all(|k| (0..2).all(|d| {
                    let (x, y) = if deitada { (v + d, u + k) } else { (u + k, v + d) };
                    o.dentro(x, y) && !o.peca[o.i(x, y)] && matches!(o.em(x, y), Solo::Grama | Solo::Mato)
                })))
                .min_by(|a, b| (*a as f32 - alvo).abs().total_cmp(&(*b as f32 - alvo).abs()))
                .map(|u| if deitada { (v, u) } else { (u, v) })
        };
        let ini = ponta(self, 0, portas.first().map(|q| q[0]))?;
        let fim = ponta(self, lado - 2, portas.last().map(|q| q[1]))?;
        let mut de = ini;
        for q in portas.iter().chain(&[[fim, fim]]) {
            let v = self.rota(de, 2, &|x, y| (x, y) == q[0])?;
            self.abre(&v, 2);
            de = q[1];
        }
        // Barrigas: a beira da trilha não é régua.
        for y in 1..self.h - 1 {
            for x in 1..self.w - 1 {
                let i = self.i(x, y);
                let t = |a: i32, b: i32| self.em(x + a, y + b) == Solo::Trilha;
                if self.solo[i] == Solo::Grama && !self.peca[i] && (t(1, 0) || t(-1, 0) || t(0, 1) || t(0, -1)) && self.ruido(x as f32, y as f32, 0.23, 0xBA) > 0.66 {
                    self.peca[i] = true;
                }
            }
        }
        for i in 0..self.solo.len() {
            if self.peca[i] && self.solo[i] == Solo::Grama && self.ruido((i as i32 % self.w) as f32, (i as i32 / self.w) as f32, 0.23, 0xBA) > 0.66 {
                let (x, y) = (i as i32 % self.w, i as i32 / self.w);
                if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| self.em(x + d.0, y + d.1) == Solo::Trilha) && !self.visto[i] {
                    self.solo[i] = Solo::Trilha;
                    self.peca[i] = false;
                }
            }
        }
        let p = |q: (i32, i32), fim: bool| if deitada { (if fim { self.w as f32 - 0.6 } else { 0.6 }, q.1 as f32 + 0.5) } else { (q.0 as f32 + 0.5, if fim { self.h as f32 - 0.6 } else { 0.6 }) };
        let (a, b) = (p(ini, false), p(fim, true));
        self.ponto("entrada", a.0, a.1);
        self.ponto("saida", b.0, b.1);
        Some(())
    }

    /// Lado do terreno mais perto da trilha: de onde sai o caminho, e o chão batido do meio da peça até lá.
    fn frente(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let (cx, cy) = (x + w / 2, y + h / 2);
        let trilhas: Vec<(i32, i32)> = (0..self.w * self.h).filter(|&i| self.solo[i as usize] == Solo::Trilha).map(|i| (i % self.w, i / self.w)).collect();
        let longe = |q: (i32, i32)| trilhas.iter().map(|t| (t.0 - q.0).abs() + (t.1 - q.1).abs()).min().unwrap_or(0);
        let lados = [(cx, y + h), (x - 1, cy), (x + w, cy), (cx, y - 1)];
        let Some(&q) = lados.iter().filter(|q| self.dentro(q.0, q.1) && self.em(q.0, q.1) != Solo::Agua).min_by_key(|q| longe(**q)) else { return };
        let (dx, dy) = ((cx - q.0).signum(), (cy - q.1).signum());
        let (mut a, mut b) = q;
        while self.dentro(a, b) && self.em(a, b) == Solo::Grama && (a, b) != (cx, cy) {
            self.pinta(a, b, Solo::Trilha);
            (a, b) = (a + dx, b + dy);
        }
        self.ramais.push((q.0, q.1, 1));
    }

    /// Mancha arredondada de um solo, de beira irregular.
    fn mancha(&mut self, x: i32, y: i32, w: i32, h: i32, s: Solo) {
        let (cx, cy) = (x as f32 + (w - 1) as f32 / 2.0, y as f32 + (h - 1) as f32 / 2.0);
        for l in y..y + h {
            for c in x..x + w {
                let (u, v) = ((c as f32 - cx) / (w as f32 / 2.0), (l as f32 - cy) / (h as f32 / 2.0));
                if u * u + v * v < 0.82 + self.ruido(c as f32, l as f32, 0.3, 0x3E1) * 0.42 {
                    self.pinta(c, l, s);
                }
            }
        }
    }

    fn acampamento(&mut self) -> bool {
        let Some((x, y)) = [(11, 8), (10, 7)].into_iter().find_map(|(w, h)| self.lugar(w, h, &|_, _| 0.0)) else { return false };
        self.mancha(x, y + 1, 10, 6, Solo::Terra);
        self.reserva(x, y, x + 9, y + 6, true);
        let (cx, cy) = (x as f32 + 4.5, y as f32 + 3.4);
        let k = if self.g.f() < 0.5 { 1.0 } else { -1.0 };
        self.poe("fogueira", cx + 0.6 * k, cy + 1.3);
        self.poe("tenda", cx - 2.4 * k, cy + 0.5);
        if self.g.f() < 0.5 {
            self.poe("tenda", cx + 2.8 * k, cy - 0.1);
            self.poe("toco", cx + 2.6 * k, cy + 1.7);
        } else {
            self.poe("toco", cx + 2.3 * k, cy + 0.6);
            self.poe("lenha", cx + 3.4 * k, cy + 1.7);
            self.poe("caixote", cx + 0.6 * k, cy - 1.0);
        }
        self.poe("tronco", cx + 0.7 * k, cy + 2.7);
        let carga = ["saco", "barril"][self.g.i(2)];
        self.poe(carga, cx - 1.6 * k, cy + 1.7);
        self.ponto("fogueira", cx + 0.6 * k, cy + 1.5);
        self.frente(x, y, 10, 7);
        true
    }

    /// Mapa de uma tela só: um achado de poucas letras, para o lugar ter um centro.
    fn achado(&mut self, sem: &[&str]) {
        let Some((x, y)) = [(6, 5), (5, 4), (4, 4)].into_iter().find_map(|(w, h)| self.lugar(w, h, &|_, _| 0.0)) else { return };
        self.reserva(x, y, x + 3, y + 3, true);
        let (cx, cy) = (x as f32 + 1.5, y as f32 + 2.4);
        let trio: [(&str, f32, f32); 3] = match self.r.nome {
            "cemiterio" => [("tumulo", -1.0, 0.0), ("tumulo", 1.0, 0.0), ("velas", 0.0, 0.5)],
            "deserto" => [("pilar_quebrado", -1.0, -0.4), ("ossada", 1.0, 0.0), ("vaso", 0.2, 0.6)],
            "neve" => [("fogueira", 0.0, 0.2), ("toco", 1.4, 0.3), ("lenha", -0.4, -1.0)],
            _ => [("fogueira", 0.0, 0.0), ("toco", 1.5, 0.3), ("tronco", 0.0, 1.5)],
        };
        // Fogueira com assento é acampamento, mesmo pequeno.
        let trio = if !sem.contains(&"acampamento") || trio[0].0 != "fogueira" {
            trio
        } else if sem.contains(&"circulo_de_pedras") {
            [("tronco", 0.0, 0.2), ("toco", 1.6, 0.5), ("arbusto", -1.6, 0.3)]
        } else {
            [("menir", 0.0, 0.0), ("pedra_pequena", 1.1, 0.4), ("arbusto", -1.4, 0.3)]
        };
        for (n, dx, dy) in trio {
            self.poe(n, cx + dx, cy + dy);
        }
        self.ponto("achado", cx, cy + 1.0);
    }

    fn ruinas(&mut self) -> bool {
        let Some((x, y)) = self.lugar(10, 10, &|_, _| 0.0).or_else(|| self.lugar(9, 9, &|_, _| 0.0)) else { return false };
        let (w, h, c) = (9, 9, x + 4);
        for l in y + 2..y + h - 1 {
            for a in x + 1..x + w - 1 {
                // Laje que falta: o chão de pedra foi comido pelo mato, menos no caminho do meio.
                let beira = a == x + 1 || a == x + w - 2 || l == y + 2;
                if !beira || (a - c).abs() < 2 || self.ruido(a as f32, l as f32, 0.55, 0x44E) > 0.46 {
                    self.pinta(a, l, Solo::Pedra);
                }
            }
        }
        self.reserva(x, y, x + w - 1, y + h - 1, true);
        let (cx, fy, topo) = (c as f32, (y + h) as f32 - 1.6, y as f32 + 3.0);
        let lado = if self.g.f() < 0.5 { 1.0 } else { -1.0 };
        let mut bau = (cx, topo + 0.4);
        if self.g.f() < 0.45 {
            // Templo: duas fileiras de pilares levam à estátua ou ao altar; no meio delas, só tocos de coluna.
            let n = if self.g.f() < 0.5 { "estatua" } else { "altar" };
            self.poe(n, cx, topo + 0.2);
            for k in [-1.0f32, 1.0] {
                for (l, inteiro) in [(0.4, 0.8), (2.5, 0.0), (4.6, 0.55)] {
                    let n = if self.g.f() < inteiro { "pilar" } else { "pilar_quebrado" };
                    self.poe(n, cx + 2.9 * k, topo + l);
                }
            }
            bau.0 += 1.6 * lado;
        } else {
            // Pátio: o arco na frente, colunas nas quinas, e quem o guardava ainda de pé (ou não).
            self.poe("arco", cx, fy);
            for (k, l) in [(-1.0, 0.0), (1.0, 0.0), (-1.0, 2.3), (1.0, 2.3)] {
                let n = if self.g.f() < 0.5 { "pilar" } else { "pilar_quebrado" };
                self.poe(n, cx + 3.2 * k, topo + l);
            }
            if self.g.f() < 0.5 {
                self.poe("estatua", cx - 1.3, topo);
                self.poe("estatua", cx + 1.3, topo);
            } else {
                self.poe("escombros", cx + 1.7 * lado, topo + 2.0);
            }
            self.poe("escombros", cx - 2.9, fy + 0.1);
        }
        self.poe("bau", bau.0, bau.1);
        self.ponto("bau", bau.0, bau.1 + 0.1);
        for _ in 0..3 {
            let (a, b) = (cx + self.g.r(-3.6, 3.6), y as f32 + self.g.r(4.0, 8.2));
            let n = if self.g.f() < 0.6 { "capim" } else { "pedra_pequena" };
            if (a - cx).abs() > 0.9 && self.solta(n, a, b, 0.1) {
                self.poe(n, a, b);
            }
        }
        self.pinta(c, y + h - 1, Solo::Trilha);
        self.ramais.push((c, y + h, 1));
        true
    }

    /// Cabe dentro de uma peça: só as bases contam.
    pub(super) fn solta(&self, nome: &str, x: f32, y: f32, folga: f32) -> bool {
        let b = self.medida(nome).base.unwrap_or([-0.3, -0.25, 0.3, 0.1]);
        let (x0, y0, x1, y1) = (x + b[0] - folga, y + b[1] - folga, x + b[2] + folga, y + b[3] + folga);
        !self.bases.iter().any(|q| q[0] < x1 && q[2] > x0 && q[1] < y1 && q[3] > y0)
    }

    /// Casa ou cabana com quintal. A porta manda: o caminho sai dela.
    fn casa(&mut self) -> bool {
        let rustica = matches!(self.r.nome, "floresta" | "neve" | "cemiterio") || self.g.f() < 0.35;
        let nomes: [&str; 3] = if self.r.nome == "vila" { ["casa_a", "loja_a", "cabana_a"] } else if rustica { ["cabana_a", "cabana_b", "cabana_b"] } else { ["casa_a", "casa_b", "casa_c"] };
        let k = self.g.i(3);
        let mut l = vec![nomes[k], nomes[(k + 1) % 3], nomes[(k + 2) % 3], "cabana_b"];
        if self.casas.is_some() {
            // Muitas casas: primeiro as que menos se repetiram.
            l.extend(if rustica { ["casa_a", "casa_c"] } else { ["casa_b", "loja_b"] });
            l.sort_by_key(|n| self.objetos.iter().filter(|o| o.nome == *n).count());
        }
        for n in l {
            // Na vila, uma de cada antes de repetir.
            if self.r.nome == "vila" && self.casas.is_none() && self.objetos.iter().any(|o| o.nome == n) {
                continue;
            }
            let m = self.medida(n);
            let (w, h) = ((m.esq + m.dir).ceil() as i32 + 3, m.alto.ceil() as i32 + 2);
            if let Some((x, y)) = self.lugar(w, h + 1, &|_, y| -y * 0.1) {
                self.lar(n, x, y, w);
                return true;
            }
        }
        false
    }

    /// A casa `n` no terreno de largura `w` que começa em (x, y): porta, caminho e o que se guarda em volta.
    pub(super) fn lar(&mut self, n: &str, x: i32, y: i32, w: i32) -> (i32, i32) {
        let m = self.medida(n);
        let (c, l) = (x + 1 + m.esq.ceil() as i32, y + m.alto.ceil() as i32);
        self.reserva(x, y, x + w - 1, l + 1, true);
        let (cx, base) = (c as f32, l as f32);
        self.poe(n, cx, base);
        for a in c - 1..=c + 1 {
            self.pinta(a, l + 1, Solo::Terra);
        }
        self.pinta(c, l, Solo::Terra);
        self.pinta(c, l + 1, Solo::Trilha);
        // Encostado no lado de fora da parede.
        let parede = cx + m.base.map_or(m.dir, |b| b[2]) + 0.1;
        for (n, dy) in [(["lenha", "caixote"][self.g.i(2)], -0.9), ("barril", 0.1)] {
            let meia = self.medida(n).base.map_or(0.5, |b| b[2]);
            self.poe(n, parede + meia, base + dy);
        }
        // Canteiro rente à fachada, longe da porta.
        let mut a = cx - m.esq + 1.2;
        while a < cx + m.dir - 1.0 {
            if (a - cx).abs() > 1.4 {
                let n = match self.g.i(4) { 0 => "arbusto_c", 3 => "capim", _ => "flores" };
                if self.r.nome != "neve" || n == "arbusto_c" {
                    if self.solta(n, a, base + 0.55, 0.0) {
                        self.poe(n, a, base + 0.55);
                    }
                }
            }
            a += 1.2 + self.g.f() * 0.7;
        }
        // Do lado oposto à carga, sem cobrir porta nem janela.
        let enfeite = match self.r.nome { "neve" => "boneco_neve", "outono" => "abobora", _ => "lampiao" };
        let ex = cx - m.esq - 0.15;
        if self.solta(enfeite, ex, base + 0.5, 0.1) {
            self.poe(enfeite, ex, base + 0.5);
        }
        self.ponto("casa", cx, base + 0.9);
        self.ramais.push((c, l + 2, 1));
        (c, l + 2)
    }

    fn horta(&mut self) -> bool {
        let Some((x, y)) = [(9, 8), (8, 7)].into_iter().find_map(|(w, h)| self.lugar(w, h, &|_, _| 0.0)) else { return false };
        self.canteiro(x, y + 1, 8, 6);
        true
    }

    /// Horta cercada de `w`×`h` letras, com portão embaixo.
    pub(super) fn canteiro(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.reserva(x - 1, y - 1, x + w, y + h, true);
        let g = x + w / 2 - 1;
        for l in 0..h {
            for c in 0..w {
                let borda = c == 0 || l == 0 || c == w - 1 || l == h - 1;
                self.pinta(x + c, y + l, if borda { Solo::Cerca } else if l < h - 2 { Solo::Horta } else { Solo::Trilha });
            }
        }
        self.pinta(g, y + h - 1, Solo::Portao);
        self.pinta(g + 1, y + h - 1, Solo::Portao);
        let tipo = self.g.i(3);
        for l in 1..h - 2 {
            for c in 1..w - 1 {
                if self.em(x + c, y + l) == Solo::Horta && self.g.f() < 0.9 {
                    let n = format!("verdura_{}", ['a', 'b', 'c'][(tipo + l as usize) % 3]);
                    self.poe(&n, (x + c) as f32, (y + l) as f32 + 0.3);
                }
            }
        }
        if self.g.f() < 0.6 && w > 6 {
            // O espantalho toma o lugar de uma planta do meio.
            let (ex, ey) = ((x + w / 2) as f32, (y + 2) as f32 + 0.3);
            self.objetos.retain(|o| (o.x, o.y) != ((ex * 8.0).round() / 8.0, (ey * 8.0).round() / 8.0));
            self.poe("espantalho", ex, ey);
        }
        self.ponto("horta", g as f32 + 0.5, (y + h) as f32 - 0.2);
        self.ramais.push((g, y + h, 2));
    }

    fn feira(&mut self) -> bool {
        let Some((x, y)) = self.lugar(12, 8, &|_, _| 0.0) else { return false };
        self.bancas(x, y, 11);
        self.ramais.push((x + 5, y + 7, 2));
        true
    }

    /// Barracas lado a lado num chão batido de `w` letras.
    pub(super) fn bancas(&mut self, x: i32, y: i32, w: i32) {
        self.mancha(x, y + 2, w, 6, Solo::Terra);
        self.reserva(x, y, x + w - 1, y + 6, true);
        for c in x + 4..x + w - 4 {
            self.pinta(c, y + 6, Solo::Terra);
        }
        let (fx, fy) = (x as f32, y as f32);
        let n = w / 5;
        for k in 0..n {
            let c = fx + 2.4 + k as f32 * 5.2;
            self.poe("barraca", c, fy + 4.2);
            let carga = [["caixote", "saco", "barril"][self.g.i(3)], ["saco", "barril", "abobora"][self.g.i(3)]];
            self.poe(carga[0], c + 2.6, fy + 4.1);
            if self.g.f() < 0.6 {
                self.poe(carga[1], c + 2.5, fy + 5.2);
            }
        }
        self.poe("lampiao", fx + 0.2, fy + 5.4);
        self.ponto("feira", fx + w as f32 / 2.0, fy + 5.6);
    }

    fn pomar(&mut self) -> bool {
        let Some((x, y, w)) = [(12, 9), (9, 9)].into_iter().find_map(|(w, h)| self.lugar(w, h, &|_, _| 0.0).map(|q| (q.0, q.1, w))) else { return false };
        self.arvoredo(x, y, w - 1);
        true
    }

    /// Macieiras em fileiras de `w` letras, com cerca na frente.
    pub(super) fn arvoredo(&mut self, x: i32, y: i32, w: i32) {
        self.reserva(x, y, x + w - 1, y + 7, true);
        let n = w / 3;
        let arvore = match self.r.nome { "deserto" => "palmeira", "neve" => "pinheiro", "cemiterio" => "arvore_seca", _ => "macieira" };
        for l in 0..2 {
            for c in 0..n {
                self.poe(arvore, x as f32 + 1.2 + c as f32 * 3.1 + l as f32 * 0.3, y as f32 + 3.2 + l as f32 * 2.7);
            }
        }
        let g = x + w / 2 - 1;
        for c in 0..w {
            self.pinta(x + c, y + 7, if c == g - x || c == g - x + 1 { Solo::Portao } else { Solo::Cerca });
        }
        for c in [0, w - 1] {
            for l in 5..7 {
                self.pinta(x + c, y + l, Solo::Cerca);
            }
        }
        self.poe("caixote", (g + 3) as f32, y as f32 + 6.6);
        self.poe("saco", (g - 1) as f32, y as f32 + 6.6);
        self.reserva(g - 1, y + 7, g + 2, y + 8, true);
        self.ramais.push((g, y + 8, 2));
        self.ponto("pomar", g as f32 + 0.5, y as f32 + 6.9);
    }

    fn cemiterio(&mut self) -> bool {
        let grande = self.r.nome == "cemiterio";
        let tamanhos: &[(i32, i32)] = if grande { &[(21, 15), (17, 14), (13, 12)] } else { &[(15, 13), (13, 12)] };
        let Some((x, y, w, h)) = tamanhos.iter().find_map(|&(w, h)| self.lugar(w + 1, h + 1, &|_, y| -y * 0.2).map(|q| (q.0, q.1, w, h))) else { return false };
        let y = y + 1;
        let h = h - 1;
        self.reserva(x - 1, y - 1, x + w, y + h, true);
        let g = x + w / 2 - 1;
        for l in 0..h {
            for c in 0..w {
                if c == 0 || l == 0 || c == w - 1 || l == h - 1 {
                    self.pinta(x + c, y + l, Solo::Cerca);
                }
            }
        }
        // Alameda do portão ao mausoléu.
        let gx = g as f32 + 0.5;
        let my = y as f32 + 6.6;
        for l in y + 7..y + h - 1 {
            self.pinta(g, l, Solo::Pedra);
            self.pinta(g + 1, l, Solo::Pedra);
        }
        self.pinta(g, y + h - 1, Solo::Portao);
        self.pinta(g + 1, y + h - 1, Solo::Portao);
        self.poe("mausoleu", gx, my);
        self.poe("lampiao", gx - 1.7, (y + h) as f32 - 2.2);
        self.poe("lampiao", gx + 1.7, (y + h) as f32 - 2.2);
        let mut l = y as f32 + 2.6;
        while l < (y + h) as f32 - 1.6 {
            let mut c = x as f32 + 1.5;
            while c < (x + w) as f32 - 2.0 {
                let perto = (c - gx).abs();
                if perto > if l < my + 0.3 { 3.6 } else { 1.9 } && !(l > (y + h) as f32 - 3.4 && perto < 2.6) {
                    if self.g.f() < 0.86 {
                        self.poe("tumulo", c, l);
                        match self.g.i(7) {
                            0 => self.poe("velas", c + 0.1, l + 0.5),
                            1 => self.poe("flores", c, l + 0.55),
                            _ => {}
                        }
                    } else {
                        self.poe("capim", c, l);
                    }
                }
                c += 2.0;
            }
            l += 2.1;
        }
        self.ponto("mausoleu", gx, my + 0.9);
        self.ramais.push((g, y + h, 2));
        true
    }

    fn circulo(&mut self) -> bool {
        let Some((x, y)) = self.lugar(10, 9, &|_, _| 0.0) else { return false };
        self.reserva(x, y, x + 8, y + 7, true);
        let (cx, cy) = (x as f32 + 4.0, y as f32 + 4.6);
        self.frente(x, y, 9, 8);
        // Oito pedras em roda; onde o caminho entra não há pedra, e a do lado dele tombou.
        let mut tombada = false;
        for k in 0..8 {
            let a = (k as f32 + 0.5) / 8.0 * TAU;
            let (px, py) = (cx + a.cos() * 3.3, cy + a.sin() * 2.5);
            let via = |d: f32| self.em((px + d).round() as i32, (py - 0.1).round() as i32) == Solo::Trilha;
            if via(-0.45) || via(0.45) {
                tombada = true;
            } else if std::mem::take(&mut tombada) {
                self.poe("escombros", px, py);
            } else {
                self.poe("menir", px, py);
            }
        }
        for k in 0..9 {
            self.pinta(x + 3 + k % 3, y + 3 + k / 3, Solo::Pedra);
        }
        if self.g.f() < 0.5 { self.poe("altar", cx, cy + 0.2) } else { self.poe("estatua", cx, cy + 0.1) }
        self.ponto("circulo", cx, cy + 1.2);
        true
    }

    fn lago(&mut self) -> bool {
        let Some((x, y, w, h)) = [(13, 10), (11, 9), (9, 7)].into_iter().find_map(|(w, h)| self.lugar(w, h, &|_, _| 0.0).map(|q| (q.0, q.1, w, h))) else { return false };
        self.espelho(x, y, w, h);
        true
    }

    /// Lago dentro de `w`×`h` letras: margem irregular, praia de um lado, plantas do outro.
    pub(super) fn espelho(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let (cx, cy) = (x as f32 + (w - 1) as f32 / 2.0, y as f32 + (h - 1) as f32 / 2.0);
        let (f1, f2, praia) = (self.g.f() * TAU, self.g.f() * TAU, self.g.f() * TAU);
        for l in y..y + h {
            for c in x..x + w {
                let (u, v) = ((c as f32 - cx) / (w as f32 / 2.0 - 1.2), (l as f32 - cy) / (h as f32 / 2.0 - 1.2));
                let a = v.atan2(u);
                let r = 0.94 + 0.14 * (2.0 * a + f1).sin() + 0.10 * (3.0 * a + f2).sin();
                let d = u.hypot(v);
                if d < r {
                    self.pinta(c, l, Solo::Agua);
                } else if d < r + 0.42 && (a - praia).cos() > 0.45 {
                    self.pinta(c, l, Solo::Terra);
                }
            }
        }
        // Alisa: letra de água com pouca água em volta vira margem, e a baía fechada enche.
        let antes = self.solo.clone();
        let molhado = |a: i32, b: i32| self.dentro(a, b) && antes[self.i(a, b)] == Solo::Agua;
        let conta: Vec<(i32, i32, usize)> = (y..y + h).flat_map(|l| (x..x + w).map(move |c| (c, l))).map(|(c, l)| (c, l, (0..9).filter(|k| molhado(c - 1 + k % 3, l - 1 + k / 3)).count())).collect();
        for (c, l, n) in conta {
            if n >= 6 {
                self.pinta(c, l, Solo::Agua);
            } else if n <= 3 && self.em(c, l) == Solo::Agua {
                self.pinta(c, l, Solo::Terra);
            }
        }
        self.reserva(x, y, x + w - 1, y + h - 1, false);
        for i in 0..self.solo.len() {
            if matches!(self.solo[i], Solo::Terra | Solo::Agua) && (x..x + w).contains(&(i as i32 % self.w)) && (y..y + h).contains(&(i as i32 / self.w)) {
                self.visto[i] = true;
            }
        }
        // Assento na praia, de frente para a água.
        let (bx, by) = (cx + praia.cos() * (w as f32 / 2.0 + 0.1), cy + praia.sin() * (h as f32 / 2.0 + 0.1));
        let n = if self.g.f() < 0.5 { "banco" } else { "tronco" };
        if by < self.h as f32 - 1.0 && self.em(bx.round() as i32, by.round() as i32) != Solo::Agua && self.solta(n, bx, by, 0.2) && self.g.f() < 0.7 {
            let livre = (-1..=1).all(|d| self.em(bx.round() as i32 + d, by.round() as i32) != Solo::Agua);
            if livre {
                self.poe(n, bx, by);
            }
        }
        self.ponto("lago", bx.clamp(1.0, self.w as f32 - 1.0), (by + 0.6).clamp(1.0, self.h as f32 - 0.6));
    }
}
