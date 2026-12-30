//! Telas prontas. Cada uma corta a tela em pedaços conforme a resolução e o conteúdo e devolve a árvore de nós;
//! nenhuma desenha, então o que sai daqui é o mesmo que volta do .json gravado.

use crate::dados::Dados;
use crate::fonte::{largura, quebrar, Fonte};
use crate::no::{nao_existe, No, Posto, Tela};
use crate::Kit;
use pf_core::Res;

mod janelas;
mod soltas;

/// (nome, o que é, fundo de exemplo, quanto ele escurece)
pub const TELAS: [(&str, &str, &str, f32); 12] = [
    ("inventario", "bolsa em casas, personagem equipado, descrição do item e botões", "floresta:entardecer", 0.55),
    ("hud", "durante o jogo: retrato, medidores, minimapa, missão e atalhos", "cripta", 0.0),
    ("dialogo", "fala com retrato, nome e respostas", "cripta", 0.0),
    ("loja", "lista de itens com preço, detalhe do escolhido e moedas", "costa:dia", 0.6),
    ("menu", "abertura: nome do jogo e opções", "montanha:noite", 0.0),
    ("pausa", "jogo parado, com opções", "cripta", 0.6),
    ("status", "ficha do personagem: medidores, atributos e equipamento", "ruinas:entardecer", 0.6),
    ("missoes", "diário de missões: lista, objetivos e recompensa", "floresta:noite", 0.55),
    ("opcoes", "ajustes de som, vídeo e controles", "montanha:entardecer", 0.6),
    ("fim_de_jogo", "derrota: título grande, números da partida e opções", "ruinas:noite", 0.72),
    ("barra_de_chefe", "nome e vida do chefe sobre o jogo", "cripta", 0.0),
    ("hotbar", "fila de atalhos com tecla, recarga e quantidade", "deserto:dia", 0.0),
];

/// Retângulo que se corta em pedaços.
#[derive(Clone, Copy, Debug)]
struct Q {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl Q {
    fn novo(x: i32, y: i32, w: i32, h: i32) -> Q {
        Q { x, y, w, h }
    }
    fn dentro(self, m: i32) -> Q {
        Q { x: self.x + m, y: self.y + m, w: self.w - 2 * m, h: self.h - 2 * m }
    }
    /// Tira uma fatia de cima e deixa `vao` até o resto. As três seguintes fazem o mesmo nos outros lados.
    fn topo(&mut self, h: i32, vao: i32) -> Q {
        let q = Q { h, ..*self };
        self.y += h + vao;
        self.h -= h + vao;
        q
    }
    fn base(&mut self, h: i32, vao: i32) -> Q {
        self.h -= h + vao;
        Q { y: self.y + self.h + vao, h, ..*self }
    }
    fn esq(&mut self, w: i32, vao: i32) -> Q {
        let q = Q { w, ..*self };
        self.x += w + vao;
        self.w -= w + vao;
        q
    }
    fn dir(&mut self, w: i32, vao: i32) -> Q {
        self.w -= w + vao;
        Q { x: self.x + self.w + vao, w, ..*self }
    }
    fn centro(self, w: i32, h: i32) -> Q {
        Q { x: self.x + (self.w - w) / 2, y: self.y + (self.h - h) / 2, w, h }
    }
}

/// Faixa de uma linha de texto no meio da altura de `q`.
fn linha_em(q: Q, f: Fonte) -> Q {
    Q { y: q.y + (q.h - f.linha()) / 2, h: f.linha(), ..q }
}

/// Medidas que dependem da resolução.
struct Med {
    w: i32,
    h: i32,
    /// 0 = 320x180 e 384x216, 1 = 480x270, 2 = 640x360, 3 = 960x540.
    c: usize,
    /// Tela em pé, de celular: tudo empilhado e botões que cabem no dedo.
    em_pe: bool,
    corpo: Fonte,
    forte: Fonte,
    lado: i32,
    esp: i32,
    pad: i32,
    vao: i32,
    margem: i32,
    bot: i32,
    /// Distância entre a interface solta (HUD, diálogo) e a borda da tela.
    borda: i32,
}

impl Med {
    fn novo(w: i32, h: i32, casa: Option<i32>) -> Med {
        let em_pe = h > w;
        let base = if em_pe { h.min(w * 16 / 9) } else { w.min(h * 16 / 9) };
        let c = [430, 560, 800].iter().filter(|&&b| base >= b).count();
        let (lado, esp, pad, vao, margem, bot) = [(26, 2, 12, 4, 4, 22), (30, 2, 14, 6, 6, 22), (40, 2, 18, 8, 12, 22), (56, 3, 22, 12, 20, 26)][c];
        // Em pé é celular: casa e botão do tamanho do dedo, e margem mínima.
        let (lado, bot, margem) = if em_pe { (lado.max(40), bot.max(32), 4) } else { (lado, bot, margem) };
        Med { w, h, c, em_pe, corpo: if c == 3 { Fonte::Media } else { Fonte::Pequena }, forte: if c == 0 { Fonte::Pequena } else { Fonte::Media }, lado: casa.unwrap_or(lado), esp, pad, vao, margem, bot, borda: [6, 8, 10, 16][c] }
    }
    fn tela(&self) -> Q {
        Q::novo(0, 0, self.w, self.h)
    }
    /// Lado de `n` casas em fila.
    fn casas(&self, n: i32) -> i32 {
        n * (self.lado + self.esp) - self.esp
    }
    /// Valor desta classe de tela.
    fn por<T: Copy>(&self, l: [T; 4]) -> T {
        l[self.c]
    }
    /// Respiro dentro de uma caixa.
    fn folga(&self) -> i32 {
        self.por([7, 8, 10, 12])
    }
    /// Placa do título da janela: peça, altura, fonte e quanto ela sobe acima da borda.
    fn placa(&self) -> (&'static str, i32, Fonte, i32) {
        if self.c == 3 { ("placa_grande", 33, Fonte::Titulo, 14) } else { ("placa", 19, Fonte::Media, 7) }
    }
}

struct Obra<'a> {
    m: Med,
    d: &'a Dados,
}

fn no(tipo: &str, nome: impl Into<String>, q: Q) -> No {
    No { tipo: tipo.into(), nome: nome.into(), x: Some(q.x), y: Some(q.y), w: q.w, h: q.h, ..Default::default() }
}
fn peca(nome: impl Into<String>, p: &str, q: Q) -> No {
    let (p, e) = p.split_once(':').unwrap_or((p, ""));
    No { peca: p.into(), estado: e.into(), ..no("peca", nome, q) }
}
/// Grupo com fundo. Os filhos chegam na posição da tela e saem na posição do grupo.
fn grupo(nome: impl Into<String>, p: &str, q: Q, mut filhos: Vec<No>) -> No {
    for f in &mut filhos {
        f.x = f.x.map(|x| x - q.x);
        f.y = f.y.map(|y| y - q.y);
    }
    let (p, e) = p.split_once(':').unwrap_or((p, ""));
    No { peca: p.into(), estado: e.into(), filhos, ..no("grupo", nome, q) }
}
fn escrita(nome: impl Into<String>, q: Q, t: impl Into<String>, f: Fonte, cor: &str) -> No {
    No { texto: t.into(), fonte: f.nome().into(), cor: cor.into(), ..no("texto", nome, q) }
}
fn meio(n: No) -> No {
    No { alinha: "centro".into(), ..n }
}
fn direita(n: No) -> No {
    No { alinha: "direita".into(), ..n }
}
fn contorno(n: No) -> No {
    No { efeito: "contorno".into(), ..n }
}
fn sobre(n: No) -> No {
    No { sobre: true, ..n }
}
fn ancorado(a: &str, n: No) -> No {
    No { ancora: a.into(), ..n }
}

/// 1284 → "1.284".
fn milhar(n: u32) -> String {
    let t = n.to_string();
    t.char_indices().fold(String::new(), |mut s, (i, c)| {
        if i > 0 && (t.len() - i) % 3 == 0 {
            s.push('.');
        }
        s.push(c);
        s
    })
}

impl Obra<'_> {
    /// Janela com o nome numa placa sobre a borda de cima.
    fn janela(&self, nome: &str, q: Q, mut filhos: Vec<No>) -> No {
        let t = self.d.titulo.as_str();
        if !t.is_empty() {
            let (p, h, f, sobe) = self.m.placa();
            let w = (largura(f, t) + if self.m.c == 3 { 64 } else { 40 } + 1) & !1;
            let r = Q::novo(q.x + (q.w - w) / 2, q.y - sobe, w, h);
            let letra = Q { y: r.y + (h - f.linha()) / 2, h: f.linha(), ..r.dentro(0) };
            let recuo = if self.m.c == 3 { 22 } else { 16 };
            let letra = Q { x: letra.x + recuo, w: letra.w - 2 * recuo, ..letra };
            filhos.push(sobre(grupo(format!("placa_{nome}"), p, r, vec![meio(escrita(format!("titulo_{nome}"), letra, t, f, "titulo"))])));
        }
        grupo(nome, "painel", q, filhos)
    }

    /// Maior janela possível com este miolo, no centro da tela, já contando a placa.
    fn moldura_de(&self, w: i32, h: i32) -> (Q, Q) {
        let sobe = if self.d.titulo.is_empty() { 0 } else { self.m.placa().3 };
        let mut t = self.m.tela();
        t.topo(sobe, 0);
        let q = t.centro(w + 2 * self.m.pad, h + 2 * self.m.pad);
        (q, q.dentro(self.m.pad))
    }
    /// Espaço para o miolo de uma janela que ocupe a tela toda.
    fn livre(&self) -> (i32, i32) {
        let m = &self.m;
        (m.w - 2 * m.margem - 2 * m.pad, m.h - 2 * m.margem - m.placa().3 - 2 * m.pad)
    }

    /// Botões lado a lado, todos com a largura do maior. O primeiro tem o foco.
    fn botoes(&self, q: Q, l: &[&str], foco: bool) -> Vec<No> {
        let w = self.largura_do_botao(l);
        l.iter()
            .enumerate()
            .map(|(i, t)| No { texto: t.to_string(), fonte: self.m.forte.nome().into(), estado: if foco && i == 0 { "foco" } else { "normal" }.into(), ..no("botao", format!("botao_{}", crate::simples(t)), Q { x: q.x + i as i32 * (w + self.m.vao / 2 + 2), w, ..q }) })
            .collect()
    }
    fn largura_do_botao(&self, l: &[&str]) -> i32 {
        l.iter().map(|t| largura(self.m.forte, t)).max().unwrap_or(0).max(self.m.por([28, 32, 42, 56])) + 26
    }

    /// Imagem com moldura vazada por cima. `arquivo` começa com @: quem monta troca pelo retrato do jogo.
    fn retrato(&self, nome: &str, arquivo: &str, q: Q) -> Vec<No> {
        let fina = q.w < 48;
        let m = if fina { 2 } else { 4 };
        vec![No { arquivo: arquivo.into(), ..no("imagem", nome, q.dentro(m)) }, sobre(peca(format!("moldura_{nome}"), if fina { "moldura_fina" } else { "moldura" }, q))]
    }

    /// Nome à esquerda, número à direita e a barra embaixo; sem altura para isso, o número vai dentro da barra.
    fn medidor(&self, q: Q, nome: &str, estilo: &str, v: [f32; 2], dano: f32) -> Vec<No> {
        let m = &self.m;
        let n = format!("{}/{}", v[0].round(), v[1].round());
        let barra = No { estilo: estilo.into(), valor: v[0], maximo: v[1], dano, ..no("barra", format!("barra_{estilo}"), q) };
        let l = m.corpo.linha();
        if q.h < l + 9 {
            return vec![No { rotulo: n, ..barra }];
        }
        let mut r = q;
        let linha = r.topo(l, 0);
        vec![
            escrita(format!("nome_{estilo}"), Q { w: largura(m.corpo, nome), ..linha }, nome, m.corpo, "texto"),
            direita(escrita(format!("valor_{estilo}"), { let w = largura(m.corpo, &n); Q { x: linha.x + linha.w - w, w, ..linha } }, n, m.corpo, "texto")),
            No { h: r.h, y: Some(r.y), ..barra },
        ]
    }

    /// Ícone e número lado a lado; devolve também a largura usada.
    fn contador(&self, nome: &str, icone: &str, t: &str, q: Q, lado: i32, cor: &str) -> (Vec<No>, i32) {
        let f = self.m.forte;
        let w = largura(f, t);
        let v = vec![
            No { icone: icone.into(), ..no("icone", format!("icone_{nome}"), Q::novo(q.x, q.y + (q.h - lado) / 2, lado, lado)) },
            escrita(format!("valor_{nome}"), Q::novo(q.x + lado + 4, q.y + (q.h - f.linha()) / 2, w, f.linha()), t, f, cor),
        ];
        (v, lado + 4 + w)
    }

    /// Texto corrido: pede a altura das linhas que tem, até a que há. Se faltar, a conferência diz quanto.
    fn corrido(&self, nome: &str, q: Q, t: &str, f: Fonte, cor: &str) -> No {
        let n = quebrar(f, t, q.w).len().max(1) as i32;
        No { quebra: true, ..escrita(nome, Q { h: f.linha() * n.min((q.h / f.linha()).max(1)), ..q }, t, f, cor) }
    }

    /// Botões empilhados, na largura de `q`. O primeiro tem o foco.
    fn pilha(&self, q: Q, l: &[String], vao: i32) -> Vec<No> {
        l.iter()
            .enumerate()
            .map(|(i, t)| No { texto: t.clone(), fonte: self.m.forte.nome().into(), estado: if i == 0 { "foco" } else { "normal" }.into(), ..no("botao", format!("botao_{}", crate::simples(t)), Q { y: q.y + i as i32 * (self.m.bot + vao), h: self.m.bot, ..q }) })
            .collect()
    }

    /// Lista de `n` linhas de altura `alto` num recuo, com barra de rolagem se não couberem todas.
    /// `linha` enche uma delas; a escolhida fica sempre à vista.
    fn lista(&self, nome: &str, q: Q, alto: i32, n: usize, escolhida: usize, linha: impl Fn(usize, Q) -> Vec<No>) -> No {
        let dentro = q.dentro(3);
        let cabem = (dentro.h / alto).max(1) as usize;
        let rola = n > cabem;
        let w = dentro.w - if rola { 11 } else { 0 };
        let de = (escolhida + 1).saturating_sub(cabem);
        let mut v: Vec<No> = (de..n.min(de + cabem))
            .map(|i| {
                let r = Q { y: dentro.y + (i - de) as i32 * alto, w, h: alto, ..dentro };
                grupo(format!("{nome}_{}", i + 1), if i == escolhida { "linha_lista:foco" } else { "linha_lista" }, r, linha(i, Q { x: r.x + 5, w: r.w - 10, ..r }))
            })
            .collect();
        if rola {
            v.push(No { valor: de as f32 / cabem as f32, maximo: n as f32 / cabem as f32, ..no("rolagem", format!("rolagem_{nome}"), Q::novo(dentro.x + dentro.w - 9, dentro.y, 9, dentro.h)) });
        }
        grupo(nome, "recuo", q, v)
    }

    fn abas(&self, q: Q) -> No {
        No { abas: self.d.abas.clone(), fonte: self.m.corpo.nome().into(), ..no("abas", "abas", Q { w: 0, h: 18, ..q }) }
    }

    /// Classe e nível em até `w` px: classe de nome comprido abrevia o nível em vez de passar da coluna.
    fn classe_e_nivel(&self, w: i32) -> String {
        let l = match (self.d.classe.as_str(), self.d.nivel) {
            (c, 0) => vec![c.to_string()],
            ("", n) => vec![format!("Nível {n}")],
            (c, n) => vec![format!("{c}, nível {n}"), format!("{c}, nv. {n}"), c.to_string()],
        };
        l.iter().find(|t| largura(self.m.corpo, t) <= w).unwrap_or(&l[0]).clone()
    }

    /// Nome em destaque: na fonte forte ou, se for comprido demais para `q`, na pequena.
    fn destaque(&self, nome: &str, q: Q, t: &str, cor: &str) -> No {
        let f = if largura(self.m.forte, t) <= q.w { self.m.forte } else { Fonte::Pequena };
        escrita(nome, linha_em(q, f), t, f, cor)
    }

    /// Caixa de moedas na medida do número, encostada à direita de `q`, que fica com o que sobra.
    fn moedas(&self, q: &mut Q) -> No {
        let r = q.dir(36 + largura(self.m.forte, &milhar(self.d.moedas)), self.m.vao);
        self.moedas_em(r.centro(r.w, r.h.min(22)))
    }
    fn moedas_em(&self, q: Q) -> No {
        let t = milhar(self.d.moedas);
        let w = 20 + largura(self.m.forte, &t);
        grupo("moedas", "recuo", q, self.contador("moedas", "moeda", &t, q.centro(w, q.h), 16, "ouro").0)
    }

    /// Nome numa fita, centrada em `cx`, por cima da borda do que houver atrás.
    fn etiqueta(&self, nome: &str, t: &str, cx: i32, y: i32) -> No {
        let f = self.m.forte;
        let w = (largura(f, t) + 17) & !1;
        let q = Q::novo(cx - w / 2, y, w, (f.linha() + 2).max(15));
        sobre(grupo(nome, "etiqueta", q, vec![meio(escrita(format!("{nome}_texto"), linha_em(Q { x: q.x + 7, w: w - 14, ..q }, f), t, f, "claro"))]))
    }

    /// Pares nome e valor, um por linha.
    fn numeros(&self, q: Q, l: &[(String, String)]) -> Vec<No> {
        let f = self.m.corpo;
        let mut r = q;
        l.iter()
            .flat_map(|(n, x)| {
                let mut a = r.topo(f.linha(), 0);
                let nome = crate::simples(n);
                let valor = direita(escrita(format!("valor_{nome}"), a.dir(largura(f, x), 6), x, f, "texto"));
                [escrita(format!("nome_{nome}"), a, n, f, "apagado"), valor]
            })
            .collect()
    }
}

/// Monta uma tela pronta para esta resolução. `casa` troca o lado das casas de item.
pub fn tela_pronta(nome: &str, kit: &Kit, largura: i32, altura: i32, casa: Option<i32>, d: &Dados) -> Res<Tela> {
    let t = TELAS.iter().find(|t| t.0 == nome).ok_or_else(|| nao_existe("tela", nome, &TELAS.map(|t| t.0)))?;
    if !(240..=1920).contains(&largura) || !(160..=1920).contains(&altura) {
        return Err(format!("resolucao {largura}x{altura}: as telas prontas vão de 240x160 a 1920x1920. As comuns são 320x180, 384x216, 480x270, 640x360, 960x540 e, em pé, 270x480"));
    }
    if casa.is_some_and(|c| !(22..=80).contains(&c)) {
        return Err(format!("slot {}: use de 22 a 80 px", casa.unwrap_or(0)));
    }
    let o = Obra { m: Med::novo(largura, altura, casa), d };
    let nos = match nome {
        "inventario" => o.inventario(),
        "hud" => o.hud(),
        "dialogo" => o.dialogo(),
        "loja" => o.loja(),
        "menu" => o.menu(),
        "pausa" => o.pausa(),
        "status" => o.status(),
        "missoes" => o.missoes(),
        "opcoes" => o.opcoes(),
        "fim_de_jogo" => o.fim_de_jogo(),
        "barra_de_chefe" => o.barra_de_chefe(),
        _ => o.hotbar(),
    };
    Ok(Tela { nome: nome.into(), tema: kit.tema.clone(), cores: kit.cores.clone(), largura, altura, fundo: t.2.into(), escurecer: t.3, nos, ..Default::default() })
}
