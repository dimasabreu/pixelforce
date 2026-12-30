//! Telas sem janela, soltas sobre o jogo ou o cenário: HUD, diálogo, abertura, fim de jogo, chefe e atalhos.

use super::*;

impl Obra<'_> {
    /// Retrato com o nível no canto, nome e medidores.
    fn jogador(&self, x: i32, y: i32) -> No {
        let (m, d) = (&self.m, self.d);
        let (hn, hb) = (m.por([0, 14, 14, 18]), m.por([12, 12, 14, 20]));
        let (foto, w) = (hn + 3 * hb + 4, m.por([84, 112, 140, 220]));
        let q = Q::novo(x, y, foto + 4 + w, foto);
        let mut v = self.retrato("retrato", "@heroi_busto", Q { w: foto, ..q });
        let mut r = Q { x: x + foto + 4, w, ..q };
        if hn > 0 {
            v.push(self.destaque("nome_heroi", Q { h: m.forte.linha().min(hn), ..r.topo(hn, 0) }, &d.personagem, "titulo"));
        }
        // Cada medidor um pouco mais curto que o de cima: a vida manda.
        for (k, (estilo, x, dano)) in [("vida", d.vida, d.dano), ("mana", d.mana, 0.0), ("vigor", d.vigor, 0.0)].into_iter().enumerate() {
            let b = Q { w: (w * (100 - 12 * k as i32) / 100) & !1, ..r.topo(hb, 2) };
            v.push(No { estilo: estilo.into(), valor: x[0], maximo: x[1], dano, rotulo: format!("{}/{}", x[0].round(), x[1].round()), fonte: m.corpo.nome().into(), ..no("barra", format!("barra_{estilo}"), b) });
        }
        if d.nivel > 0 {
            let q = Q::novo(x - 4, y + foto - 14, 19, 19);
            let f = Fonte::Pequena;
            v.push(sobre(grupo("nivel", "medalha", q, vec![contorno(meio(escrita("numero_nivel", linha_em(q, f), d.nivel.to_string(), f, "claro")))])));
        }
        ancorado("topo_esquerda", grupo("jogador", "", q, v))
    }

    /// Atalhos em casas, centrados, com a base em `y`. Devolve também o lugar que ocupam.
    fn atalhos(&self, y: i32) -> (No, Q) {
        let (m, d) = (&self.m, self.d);
        let n = (d.itens.len() as i32).max(1);
        let cabem = ((m.w - 2 * m.borda - 16 + m.esp) / (m.lado + m.esp)).max(1);
        // Mais de uma fila: reparte por igual, para não sobrar casa vazia no fim.
        let linhas = (n + cabem - 1) / cabem;
        let colunas = (n + linhas - 1) / linhas;
        let q = Q::novo((m.w - m.casas(colunas)) / 2, y - m.casas(linhas), m.casas(colunas), m.casas(linhas));
        (No { colunas, linhas, lado: m.lado, espaco: m.esp, itens: d.itens.clone(), selecionado: Some((d.selecionado as i32).min(n - 1)), ..no("grade", "atalhos", q) }, q)
    }
    fn experiencia(&self, q: Q) -> No {
        No { estilo: "xp".into(), valor: self.d.xp[0], maximo: self.d.xp[1], ..no("barra", "barra_xp", q) }
    }

    pub(super) fn hud(&self) -> Vec<No> {
        let (m, d) = (&self.m, self.d);
        let e = m.borda;
        let j = self.jogador(e, e);
        let mut y = e + j.h + m.por([3, 4, 6, 10]);
        let mut v = vec![j];
        let (c, w) = self.contador("moedas", "moeda", &milhar(d.moedas), Q::novo(e + 20, y, 0, 16), 16, "ouro");
        v.push(ancorado("topo_esquerda", grupo("moedas", "", Q::novo(e + 20, y, w, 16), c)));
        y += 16 + m.por([8, 14, 20, 30]);
        // Missão em curso, sem caixa: contorno na letra basta e não tapa o jogo.
        if let Some(x) = d.missoes.first() {
            let f = m.corpo;
            // Em tela pequena, só o que falta fazer agora.
            let l: Vec<&crate::Objetivo> = if m.c == 0 { x.objetivos.iter().filter(|o| !o.feito).take(1).collect() } else { x.objetivos.iter().take(4).collect() };
            let w = l.iter().map(|o| largura(f, &o.texto) + 18).chain([largura(m.forte, &x.nome)]).max().unwrap_or(0);
            let passo = f.linha() + 3;
            let q = Q::novo(e, y, w, m.forte.linha() + 2 + passo * l.len() as i32);
            let mut r = q;
            let mut b = vec![escrita("nome_da_missao", r.topo(m.forte.linha(), 2), &x.nome, m.forte, "titulo")];
            for (k, o) in l.into_iter().enumerate() {
                let mut a = r.topo(passo, 0);
                b.push(No { estilo: "caixa".into(), marcada: o.feito, ..no("caixa", format!("caixa_{}", k + 1), a.esq(13, 5).centro(13, 13)) });
                b.push(escrita(format!("objetivo_{}", k + 1), linha_em(a, f), &o.texto, f, if o.feito { "apagado" } else { "texto" }));
            }
            v.push(ancorado("esquerda", grupo("missao", "", q, b)));
        }
        let (aro, lado) = if m.c == 3 { ("aro_mapa_grande", 96) } else { ("aro_mapa", 68) };
        let mapa = m.h >= 200;
        if mapa {
            let q = Q::novo(m.w - e - lado, e, lado, lado);
            v.push(ancorado("topo_direita", grupo("minimapa", "", q, vec![No { arquivo: "@minimapa".into(), ..no("imagem", "mapa", q) }, sobre(peca("aro_do_mapa", aro, q))])));
        }
        if !d.lugar.is_empty() {
            let w = largura(m.corpo, &d.lugar);
            // Centrado no mapa, sem passar da borda.
            let x = (m.w - e - lado / 2 - w / 2).min(m.w - e - w);
            v.push(ancorado("topo_direita", escrita("lugar", Q::novo(x, if mapa { e + lado + 1 } else { e }, w, m.corpo.linha()), &d.lugar, m.corpo, "claro")));
        }
        let (grade, q) = self.atalhos(m.h - e);
        let hx = m.por([8, 8, 10, 12]);
        // Com um ou dois atalhos a barra ainda tem de se ler.
        let w = q.w.max(m.casas(4));
        let xp = Q { x: (m.w - w) / 2, y: q.y - hx - 2, w, h: hx };
        if !d.itens.is_empty() {
            v.extend([ancorado("base", self.experiencia(xp)), ancorado("base", grade)]);
        }
        if !d.aviso.is_empty() {
            let w = 17 + 6 + largura(m.forte, &d.aviso);
            let a = Q::novo((m.w - w) / 2, xp.y - 17 - m.por([4, 6, 10, 14]), w, 17);
            let mut r = a;
            v.push(ancorado("base", grupo("aviso", "", a, vec![No { texto: "E".into(), ..no("tecla", "tecla_aviso", r.esq(17, 6)) }, escrita("texto_aviso", linha_em(r, m.forte), &d.aviso, m.forte, "claro")])));
        }
        v
    }

    /// Caixa de fala embaixo, com retrato, nome na borda e, se houver, as respostas em cima à direita.
    pub(super) fn dialogo(&self) -> Vec<No> {
        let (m, d) = (&self.m, self.d);
        let fala = d.falas.first().cloned().unwrap_or_default();
        let f = m.forte;
        let foto = if m.em_pe { 72 } else { m.por([46, 60, 80, 112]) };
        let pad = m.por([7, 9, 12, 18]);
        // Linha de até 80 letras: passando disso o olho se perde na volta.
        let w = (m.w - 2 * m.borda).min(foto + 3 * pad + 80 * m.por([5, 6, 6, 7]));
        let mut util = w - 2 * pad;
        if !m.em_pe {
            util -= foto + pad;
        }
        let n = quebrar(f, &fala.texto, util).len().max(3) as i32;
        let h = if m.em_pe { foto + pad / 2 + n * f.linha() + 2 * pad } else { foto.max(n * f.linha() + m.por([2, 4, 6, 8])) + 2 * pad };
        let q = Q::novo((m.w - w) / 2, m.h - m.borda - h, w, h);
        let mut r = q.dentro(pad);
        let mut v = if m.em_pe { self.retrato("retrato", "@fala_busto", Q { w: foto, ..r.topo(foto, pad / 2) }) } else { self.retrato("retrato", "@fala_busto", Q { h: foto, ..r.esq(foto, pad) }) };
        let mut l = r;
        l.topo(m.por([2, 4, 6, 8]), 0);
        let texto = if m.em_pe { r } else { l };
        v.push(self.corrido("fala", texto, &fala.texto, f, "texto"));
        if !fala.quem.is_empty() {
            let w = largura(f, &fala.quem) + 17;
            let x = if m.em_pe { q.x + pad + foto + pad } else { r.x - 2 };
            v.push(self.etiqueta("quem_fala", &fala.quem, x + w / 2, q.y - f.linha() / 2 + if m.em_pe { pad + foto / 2 } else { 0 }));
        }
        if d.respostas.is_empty() {
            v.push(sobre(peca("continuar", "seta:baixa", Q::novo(q.x + w - pad - 11, q.y + h - pad - 4, 11, 9))));
        }
        let caixa = ancorado("base", grupo("caixa_de_fala", if m.c < 2 { "painel_fino" } else { "painel" }, q, v));
        if d.respostas.is_empty() {
            return vec![caixa];
        }
        let alto = f.linha() + m.por([4, 5, 6, 10]) + if m.em_pe { 10 } else { 0 };
        let rw = d.respostas.iter().map(|t| largura(f, t)).max().unwrap_or(0) + 28;
        let rh = alto * d.respostas.len() as i32;
        let folga = 7;
        let a = Q::novo(q.x + w - rw - 2 * folga, q.y - rh - 2 * folga - m.por([4, 6, 8, 12]), rw + 2 * folga, rh + 2 * folga);
        let mut r = a.dentro(folga);
        let linhas = d
            .respostas
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let q = r.topo(alto, 0);
                let foco = i == d.selecionado as usize;
                let texto = escrita(format!("resposta_{}_texto", i + 1), linha_em(Q { x: q.x + 20, w: q.w - 26, ..q }, f), t, f, "texto");
                let seta = peca("escolha", "seta_lado:direita", Q { x: q.x + 5, w: 10, ..q }.centro(10, 11));
                grupo(format!("resposta_{}", i + 1), if foco { "linha_lista:foco" } else { "" }, q, if foco { vec![seta, texto] } else { vec![texto] })
            })
            .collect();
        vec![caixa, ancorado("base_direita", grupo("respostas", "painel_fino", a, linhas))]
    }

    /// Título em letra de cartaz, no maior tamanho em que ele cabe na largura e deixa `resto` livre embaixo.
    /// Nome comprido em tela pequena sai na fonte media.
    fn cartaz(&self, nome: &str, t: &str, cor: &str, y: i32, resto: i32) -> (No, i32) {
        let m = &self.m;
        let livre = m.w - 2 * m.borda;
        let cabe = |f: Fonte| {
            let l = quebrar(f, t, livre);
            l.iter().all(|l| largura(f, l) <= livre) && y + l.len() as i32 * f.linha() + resto <= m.h
        };
        let f = [Fonte::Gigante, Fonte::Titulo, Fonte::Media].into_iter().find(|&f| cabe(f)).unwrap_or(Fonte::Titulo);
        let h = quebrar(f, t, livre).len() as i32 * f.linha();
        (contorno(No { quebra: true, ..meio(escrita(nome, Q::novo(m.borda, y, livre, h), t, f, cor)) }), y + h)
    }

    pub(super) fn menu(&self) -> Vec<No> {
        let (m, d) = (&self.m, self.d);
        let n = d.opcoes.len() as i32;
        let l: Vec<&str> = d.opcoes.iter().map(String::as_str).collect();
        let w = self.largura_do_botao(&l).max(m.por([100, 120, 150, 200]));
        let vao = m.por([2, 4, 6, 10]);
        let bloco = n * (m.bot + vao) - vao;
        let hs = if d.subtitulo.is_empty() { 0 } else { m.forte.linha() + 4 };
        let topo = m.h / m.por([14, 14, 11, 11]);
        let (t, fim) = self.cartaz("titulo", &d.titulo, "titulo", topo, hs + m.por([4, 8, 16, 24]) + bloco + m.borda);
        let mut v = vec![ancorado("topo", t)];
        if hs > 0 {
            v.push(ancorado("topo", meio(escrita("subtitulo", Q::novo(m.borda, fim + 2, m.w - 2 * m.borda, m.forte.linha()), &d.subtitulo, m.forte, "claro"))));
        }
        // Botões no meio do que sobra, um pouco abaixo do centro da tela.
        let livre = m.h - m.borda - (fim + hs);
        let y = fim + hs + (livre - bloco) * 3 / 5;
        v.push(ancorado("centro", grupo("opcoes", "", Q::novo((m.w - w) / 2, y, w, bloco), self.pilha(Q::novo((m.w - w) / 2, y, w, 0), &d.opcoes, vao))));
        if !d.aviso.is_empty() {
            let w = largura(Fonte::Pequena, &d.aviso);
            v.push(ancorado("base_direita", escrita("aviso", Q::novo(m.w - m.borda - w, m.h - m.borda / 2 - 12, w, 12), &d.aviso, Fonte::Pequena, "apagado")));
        }
        v
    }

    pub(super) fn fim_de_jogo(&self) -> Vec<No> {
        let (m, d) = (&self.m, self.d);
        let l: Vec<&str> = d.opcoes.iter().map(String::as_str).collect();
        let (vao, pad) = (m.por([4, 6, 8, 12]), m.folga());
        let (n, passo) = (l.len() as i32, self.largura_do_botao(&l) + m.vao / 2 + 2);
        // Até três botões por fila; em pé, um embaixo do outro.
        let colunas = if m.em_pe { 1 } else if n == 4 { 2 } else { n.clamp(1, 3) }.min((m.w - 2 * m.borda + m.vao / 2 + 2) / passo).max(1);
        let hb = (n + colunas - 1) / colunas * (m.bot + vao) - vao;
        let hn = if d.estatisticas.is_empty() { 0 } else { d.estatisticas.len() as i32 * m.corpo.linha() + 2 * pad };
        let hs = if d.subtitulo.is_empty() { 0 } else { m.forte.linha() + 2 };
        let entre = m.por([6, 10, 18, 28]);
        let resto = hs + entre + hn + entre + hb;
        // O bloco inteiro fica um pouco acima do meio.
        let y = ((m.h - 48 - resto) * 2 / 5).max(m.borda);
        let (t, mut y) = self.cartaz("titulo", &d.titulo, "ruim", y, resto + m.borda);
        let mut v = vec![t];
        if hs > 0 {
            v.push(meio(escrita("subtitulo", Q::novo(m.borda, y, m.w - 2 * m.borda, m.forte.linha()), &d.subtitulo, m.forte, "claro")));
            y += hs;
        }
        y += entre;
        if hn > 0 {
            let w = m.por([180, 200, 240, 340]);
            let q = Q::novo((m.w - w) / 2, y, w, hn);
            v.push(grupo("numeros", "painel_fino", q, self.numeros(q.dentro(pad), &d.estatisticas)));
            y += hn + entre;
        }
        if n > 0 {
            let w = colunas * passo - m.vao / 2 - 2;
            let q = Q::novo((m.w - w) / 2, y, w, hb);
            let em = |(i, b): (usize, No)| No { x: Some(q.x + i as i32 % colunas * passo), y: Some(q.y + i as i32 / colunas * (m.bot + vao)), ..b };
            v.push(grupo("opcoes", "", q, self.botoes(Q { h: m.bot, ..q }, &l, true).into_iter().enumerate().map(em).collect()));
        }
        v.into_iter().map(|n| ancorado("centro", n)).collect()
    }

    /// Nome e vida do chefe no alto, com as fases marcadas na barra.
    pub(super) fn barra_de_chefe(&self) -> Vec<No> {
        let (m, c) = (&self.m, &self.d.chefe);
        let w = if m.em_pe { m.w - 2 * m.borda } else { (m.w * 5 / 8) & !1 };
        let x = (m.w - w) / 2;
        let f = if m.c >= 2 { Fonte::Titulo } else { Fonte::Media };
        let f = if largura(f, &c.nome) > m.w - 2 * m.borda { Fonte::Media } else { f };
        let y = m.borda + f.linha();
        let nome = meio(escrita("nome_do_chefe", Q::novo(m.borda, m.borda, m.w - 2 * m.borda, f.linha()), &c.nome, f, "titulo"));
        let q = Q::novo(x, y + 1, w, 26);
        let mut v = vec![ancorado("topo", nome), ancorado("topo", No { estilo: "chefe".into(), valor: c.vida[0], maximo: c.vida[1], dano: c.dano, ..no("barra", "vida_do_chefe", q) })];
        let fases = c.fases.clamp(1, 8) as i32;
        v.extend((1..fases).map(|i| ancorado("topo", sobre(peca(format!("fase_{i}"), "chefe_fase", Q::novo(x + 24 + (w - 48) * i / fases - 2, q.y + 5, 5, 16))))));
        v
    }

    /// Atalhos numa caixa, com vidas, experiência e moedas em cima e a dica do item escolhido.
    pub(super) fn hotbar(&self) -> Vec<No> {
        let (m, d) = (&self.m, self.d);
        let pad = 8;
        let (grade, casas) = self.atalhos(m.h - m.borda - pad);
        let colunas = grade.colunas;
        // Cada coração vale 20 de vida.
        let maximo = (d.vida[1] / 20.0).ceil().clamp(1.0, 10.0);
        let vidas = maximo as i32 * 16 - 1;
        let t = milhar(d.moedas);
        let moedas = 20 + largura(m.forte, &t);
        // Com poucos atalhos, quem dá a largura da caixa é a fila de cima.
        let larg = casas.w.max(vidas + moedas + 12);
        let q = Q { x: (m.w - larg) / 2, w: larg, ..casas };
        // A experiência fica entre as vidas e as moedas; sem espaço, ganha uma fila só dela.
        let meio = q.w - vidas - moedas - 20;
        let fila = if meio >= 48 { 0 } else { 14 };
        let mut r = Q { y: q.y - 20 - fila, h: 20 + fila + q.h, ..q };
        let caixa = r.dentro(-pad);
        let mut topo = r.topo(16, 4);
        let xp = if fila > 0 { r.topo(10, 4) } else { Q { x: q.x + vidas + 10, w: meio, ..topo }.centro(meio, 10) };
        let v = vec![
            No { estilo: "coracao".into(), valor: (d.vida[0] / d.vida[1].max(1.0) * maximo * 2.0).round() / 2.0, maximo, ..no("marcas", "vidas", Q { w: vidas, ..topo.centro(topo.w, 13) }) },
            self.experiencia(xp),
            {
                let r = topo.dir(moedas, 0);
                grupo("moedas", "", r, self.contador("moedas", "moeda", &t, r, 16, "ouro").0)
            },
            grade,
        ];
        let mut v = vec![ancorado("base", grupo("caixa_de_atalhos", "painel_fino", caixa, v))];
        let i = (d.selecionado as i32).min(d.itens.len() as i32 - 1).max(0);
        if let Some(p) = d.itens.get(i as usize).filter(|p| !p.item.is_empty()) {
            let nome = d.ficha(&p.item).nome;
            let (w, h) = (largura(m.corpo, &nome) + 14, m.corpo.linha() + 11);
            let x = (casas.x + i % colunas * (m.lado + m.esp) + m.lado / 2 - w / 2).clamp(m.borda, m.w - m.borda - w);
            v.push(ancorado("base", No { texto: nome, fonte: m.corpo.nome().into(), estado: "baixo".into(), ..no("dica", "dica_do_item", Q::novo(x, caixa.y - h - 2, w, h)) }));
        }
        v
    }
}
