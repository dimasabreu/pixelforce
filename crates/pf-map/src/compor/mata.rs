//! Vegetação e miudeza: mata em bolsões com clareiras, campo com manchas de flor, margem com junco. Tudo rareia perto
//! da trilha e nada tapa o que se precisa ver.
use super::Obra;
use crate::arte::Rng;
use crate::biomas::Pesos;
use crate::modelo::Solo;

fn relva(s: Solo) -> bool {
    matches!(s, Solo::Grama | Solo::Mato)
}

/// Sorteio por peso com `r` em 0..1.
pub(super) fn pesa(p: Pesos, r: f32) -> &'static str {
    let total: f32 = p.iter().map(|x| x.1).sum();
    let mut r = r * total;
    p.iter().find(|x| { r -= x.1; r < 0.0 }).unwrap_or(&p[p.len() - 1]).0
}

impl Obra<'_> {
    /// Distância (em letras, 4 lados) até a letra mais perto que `alvo` aceita.
    fn distancia(&self, alvo: impl Fn(Solo) -> bool) -> Vec<i32> {
        self.distancia_em(&self.solo, alvo)
    }
    fn distancia_em(&self, solo: &[Solo], alvo: impl Fn(Solo) -> bool) -> Vec<i32> {
        let mut d = vec![99; solo.len()];
        let mut fila: Vec<usize> = (0..d.len()).filter(|&i| alvo(solo[i])).collect();
        fila.iter().for_each(|&i| d[i] = 0);
        let mut k = 0;
        while k < fila.len() {
            let i = fila[k];
            k += 1;
            let (x, y) = (i as i32 % self.w, i as i32 / self.w);
            for (a, b) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if self.dentro(a, b) && d[self.i(a, b)] == 99 {
                    let j = self.i(a, b);
                    d[j] = d[i] + 1;
                    fila.push(j);
                }
            }
        }
        d
    }

    /// Beira de rio e lago: praia em trechos, junco e vitória-régia em grupos.
    pub(super) fn margens(&mut self) {
        let da = self.distancia(|s| s == Solo::Agua);
        for y in 0..self.h {
            for x in 0..self.w {
                let i = self.i(x, y);
                if self.solo[i] == Solo::Grama && !self.peca[i] {
                    let r = self.ruido(x as f32, y as f32, 0.13, 0x9E3);
                    if da[i] == 1 && r > 0.53 || da[i] == 2 && r > 0.60 {
                        self.solo[i] = Solo::Terra;
                    }
                }
            }
        }
        self.apara();
        if self.r.nome == "neve" {
            return;
        }
        let seco = self.distancia(|s| s != Solo::Agua);
        for y in 0..self.h {
            for x in 0..self.w {
                let i = self.i(x, y);
                if self.solo[i] != Solo::Agua || self.peca[i] && self.em(x, y - 1) == Solo::Ponte {
                    continue;
                }
                let r = self.ruido(x as f32, y as f32, 0.21, 0x51D);
                let (px, py) = (x as f32 + self.g.r(-0.3, 0.3), y as f32 + self.g.r(-0.25, 0.3));
                let perto_da_ponte = (-2..=2).any(|a| (-1..=2).any(|b| self.em(x + a, y + b) == Solo::Ponte));
                if perto_da_ponte || py > self.h as f32 - 0.2 || px.min(py) < 0.2 || px > self.w as f32 - 0.2 {
                    continue;
                }
                if seco[i] == 1 && r > 0.55 && self.g.f() < 0.55 && self.solta("junco", px, py, 0.25) {
                    self.poe("junco", px, py);
                } else if seco[i] >= 2 && r < 0.42 && self.g.f() < 0.34 {
                    self.poe("vitoria_regia", px, py);
                }
            }
        }
    }

    pub(super) fn vestir(&mut self) {
        let dt = self.distancia(|s| matches!(s, Solo::Trilha | Solo::Ponte));
        let da = self.distancia(|s| s == Solo::Agua);
        let (r, n) = (self.r, self.solo.len());
        let at = |i: usize, w: i32| (i as i32 % w, i as i32 / w);
        let w = self.w;

        // Onde a mata fecha: os pontos mais altos de um ruído, puxados para a borda do mapa e para longe da trilha. Por
        // quantil: qualquer semente tem a mesma cobertura.
        let livres: Vec<usize> = (0..n).filter(|&i| !self.peca[i] && relva(self.solo[i])).collect();
        let forca = |o: &Self, i: usize| {
            let (x, y) = at(i, w);
            let beira = x.min(y).min(o.w - 1 - x).min(o.h - 1 - y) as f32;
            o.ruido(x as f32, y as f32, 0.10, 0x3A7A) + 0.20 * (1.0 - beira / 5.0).max(0.0) - if dt[i] < 3 { 0.12 } else { 0.0 }
        };
        let corte = |v: &mut Vec<f32>, q: f32| { v.sort_by(f32::total_cmp); if v.is_empty() || q <= 0.0 { f32::MAX } else { v[((v.len() - 1) as f32 * (1.0 - q)) as usize] } };
        let lim = corte(&mut livres.iter().map(|&i| forca(self, i)).collect(), r.mata);
        let mata: Vec<bool> = (0..n).map(|i| forca(self, i) >= lim).collect();

        // Mato alto: manchas na beira da mata e no campo.
        let moita = |o: &Self, i: usize| { let (x, y) = at(i, w); o.ruido(x as f32, y as f32, 0.14, 0x6A70) + 0.22 * (o.ruido(x as f32, y as f32, 0.5, 0x6A71) - 0.5) };
        let lm = corte(&mut livres.iter().map(|&i| moita(self, i)).collect(), r.mato * 0.62);
        // Longe do terreno das peças: senão a mancha acaba em linha reta na divisa.
        let dp: Vec<i32> = { let v: Vec<Solo> = (0..n).map(|i| if self.peca[i] { Solo::Pedra } else { Solo::Grama }).collect(); self.distancia_em(&v, |s| s == Solo::Pedra) };
        let alto: Vec<usize> = livres.iter().copied().filter(|&i| {
            dt[i] > 1 && da[i] > 1 && self.solo[i] == Solo::Grama && moita(self, i) >= lm + (2 - dp[i]).max(0) as f32 * 0.05
        }).collect();
        alto.iter().for_each(|&i| self.solo[i] = Solo::Mato);
        // Sem fiapo: só fica a letra que faz parte de um bloco de 3×2 ou 2×3 de mato.
        let m = |o: &Self, x: i32, y: i32| o.dentro(x, y) && o.solo[o.i(x, y)] == Solo::Mato;
        let bloco = |o: &Self, x: i32, y: i32, l: i32, a: i32| (0..l * a).any(|k| { let (x0, y0) = (x - k % l, y - k / l); (0..l * a).all(|j| m(o, x0 + j % l, y0 + j / l)) });
        let some: Vec<usize> = alto.iter().copied().filter(|&i| { let (x, y) = at(i, w); !(bloco(self, x, y, 3, 2) && bloco(self, x, y, 2, 3)) }).collect();
        some.into_iter().for_each(|i| self.solo[i] = Solo::Grama);
        // Mancha miúda parece erro, não mato.
        let mut visto = vec![false; n];
        for &i in &alto {
            if visto[i] || self.solo[i] != Solo::Mato {
                continue;
            }
            let (mut grupo, mut k) = (vec![i], 0);
            visto[i] = true;
            while k < grupo.len() {
                let (x, y) = at(grupo[k], w);
                k += 1;
                for (a, b) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if m(self, a, b) && !visto[self.i(a, b)] {
                        visto[self.i(a, b)] = true;
                        grupo.push(self.i(a, b));
                    }
                }
            }
            if grupo.len() < 11 {
                grupo.into_iter().for_each(|i| self.solo[i] = Solo::Grama);
            }
        }

        self.placas();

        // Árvores em fileiras desencontradas, de trás para a frente; cada bosque puxa para uma espécie.
        let mut troncos: Vec<(f32, f32, f32)> = self.objetos.iter().filter(|o| r.arvores.iter().any(|a| o.nome.starts_with(a.0))).map(|o| (o.x, o.y, 3.0)).collect();
        let afasta = |t: &[(f32, f32, f32)], x: f32, y: f32, l: f32, dy: f32| t.iter().all(|q| ((q.0 - x) / (0.27 * (q.2 + l))).powi(2) + ((q.1 - y) / dy).powi(2) >= 1.0);
        let (mut y, mut f) = (1.6, 0);
        while y < self.h as f32 {
            let mut x = (f % 2) as f32 * 1.0 + 0.2;
            while x < self.w as f32 {
                let (px, py) = (x + self.g.r(-0.45, 0.45), y + self.g.r(-0.4, 0.4));
                let (c, l) = (px.round() as i32, py.round() as i32);
                if self.dentro(c, l) && mata[self.i(c, l)] {
                    let nome = self.especie(px, py);
                    let nome = self.variante(nome, px, py);
                    let m = self.medida(&nome);
                    let larg = m.esq + m.dir;
                    if afasta(&troncos, px, py, larg, 1.35) && self.cabe(&nome, px, py, 0.3, &relva) {
                        self.poe(&nome, px, py);
                        troncos.push((px, py, larg));
                    }
                }
                x += 1.55;
            }
            y += 1.15;
            f += 1;
        }

        // Árvores soltas no campo aberto.
        for _ in 0..n / 40 {
            let (x, y) = (self.g.r(0.5, self.w as f32 - 0.5), self.g.r(2.0, self.h as f32 - 0.3));
            let i = self.i(x as i32, y as i32);
            if mata[i] || !troncos.iter().all(|q| (q.0 - x).hypot((q.1 - y) * 1.2) > 4.6) {
                continue;
            }
            let nome = self.especie(x, y);
            let nome = self.variante(nome, x, y);
            if self.cabe(&nome, x, y, 0.45, &relva) {
                self.poe(&nome, x, y);
                troncos.push((x, y, 3.0));
            }
        }

        // Pedras em família: uma grande, uma média encostada, uma miúda.
        for _ in 0..n / 120 {
            let (x, y) = (self.g.r(1.0, self.w as f32 - 1.0), self.g.r(1.5, self.h as f32 - 0.6));
            let d = if self.g.f() < 0.5 { 1.0 } else { -1.0 };
            let grande = self.g.f() < 0.45;
            let trio = [(if grande { "pedra_grande" } else { "pedra_media" }, 0.0, 0.0), (if grande { "pedra_media" } else { "pedra_pequena" }, if grande { 1.55 } else { 1.05 } * d, 0.25), ("pedra_pequena", -1.3 * d, 0.45)];
            if self.cabe(trio[0].0, x, y, 0.35, &relva) {
                for (nome, dx, dy) in trio {
                    if self.cabe(nome, x + dx, y + dy, 0.02, &relva) {
                        self.poe(nome, x + dx, y + dy);
                    }
                }
            }
        }

        // Perto da trilha quase nada; longe, cheio.
        let raro = |o: &mut Self, x: f32, y: f32| { let i = o.i((x as i32).clamp(0, o.w - 1), (y as i32).clamp(0, o.h - 1)); o.g.f() < ((dt[i] as f32 - 0.6) / 3.0).clamp(0.18, 1.0) };
        let vezes = (livres.len() as f32 * r.miudo * 0.34) as usize;
        for k in 0..vezes {
            let nome = pesa(r.sub, self.g.f());
            let na_mata = matches!(nome, "samambaia" | "cogumelo" | "tronco" | "toco" | "arbusto") && !troncos.is_empty() && self.g.f() < 0.85;
            let (x, y) = if na_mata {
                // Encosta no pé de uma árvore, de preferência na frente.
                let q = troncos[self.g.i(troncos.len())];
                (q.0 + self.g.r(-2.1, 2.1), q.1 + self.g.r(-0.4, 1.7))
            } else {
                (self.g.r(1.0, self.w as f32 - 1.5), self.g.r(0.8, self.h as f32 - 0.6))
            };
            if !raro(self, x, y) {
                continue;
            }
            // Flor e capim nascem em touceira: a mesma cor, em volta de um centro.
            if matches!(nome, "flores" | "capim") {
                let v = self.variante(nome, x, y);
                let mut g = Rng::novo(self.sd ^ (k as u32 * 977 + 5));
                for j in 0..2 + g.i(5) {
                    let (a, raio) = (g.r(0.0, 6.28), 0.75 * (j as f32).sqrt());
                    let (px, py) = (x + a.cos() * raio * 1.35 + g.r(-0.2, 0.2), y + a.sin() * raio + g.r(-0.15, 0.15));
                    let nome = if j % 4 == 3 { nome } else { &v };
                    if self.cabe(nome, px, py, 0.04, &relva) && self.vao_livre(px, py, 0.7) {
                        self.poe(nome, px, py);
                    }
                }
            } else if self.cabe(nome, x, y, 0.12, &relva) && self.vao_livre(x, y, if na_mata { 0.8 } else { 1.0 }) {
                self.poe(nome, x, y);
            }
        }
    }

    /// Árvore do bosque em (x, y): espécies em regiões, não misturadas por igual. No deserto, a água chama palmeira.
    pub(super) fn especie(&mut self, x: f32, y: f32) -> &'static str {
        if self.r.nome == "deserto" {
            let (c, l) = (x.round() as i32, y.round() as i32);
            let oasis = (-4..=4).any(|b| (-4..=4).any(|a| self.dentro(c + a, l + b) && self.em(c + a, l + b) == Solo::Agua));
            return if self.g.f() < if oasis { 0.85 } else { 0.12 } { "palmeira" } else { "cacto" };
        }
        let q = (self.ruido(x, y, 0.075, 0xE5) - 0.5) * 2.4 + 0.5 + self.g.r(-0.13, 0.13);
        pesa(self.r.arvores, q.clamp(0.0, 0.999))
    }

    /// Ninguém com o pé perto demais: nem os sem base.
    pub(super) fn vao_livre(&self, x: f32, y: f32, d: f32) -> bool {
        self.objetos.iter().all(|o| (o.x - x).hypot((o.y - y) * 1.3) >= d)
    }

    /// Placa na entrada e no começo do ramal do platô.
    fn placas(&mut self) {
        let mut v: Vec<(f32, f32)> = self.pontos.iter().filter(|p| p.nome == "entrada").flat_map(|p| [(p.x + 2.2, p.y - 1.4), (p.x + 1.6, p.y + 2.0), (p.x - 1.5, p.y + 2.5), (p.x + 2.0, p.y + 2.5)]).collect();
        let onde = v.iter().copied().find(|q| self.cabe("placa", q.0, q.1, 0.1, &relva));
        if let Some(q) = onde {
            self.poe("placa", q.0, q.1);
            self.reserva((q.0 - 0.7) as i32, q.1 as i32 - 1, (q.0 + 0.7).ceil() as i32, q.1 as i32, true);
        }
        v = self.pontos.iter().filter(|p| p.nome == "mirante").flat_map(|p| [(p.x + 1.9, p.y + 3.4), (p.x - 1.9, p.y + 3.4), (p.x + 2.4, p.y + 3.6), (p.x - 2.4, p.y + 3.6)]).collect();
        let onde = v.into_iter().find(|q| self.cabe("placa", q.0, q.1, 0.0, &relva));
        if let Some(q) = onde {
            self.poe("placa", q.0, q.1);
            self.reserva((q.0 - 0.7) as i32, q.1 as i32 - 1, (q.0 + 0.7).ceil() as i32, q.1 as i32, true);
        }
    }
}
