//! Telas em janela: inventário, loja, personagem, missões, opções e pausa.

use super::*;

impl Obra<'_> {
    /// Casas de equipamento dos dois lados do retrato: cabeça, corpo e pés; arma, escudo e acessório.
    fn equipado(&self, q: Q, rw: i32) -> Vec<No> {
        let m = &self.m;
        let tres = m.casas(3);
        let t = Q { x: q.x + (q.w - rw) / 2, w: rw, y: q.y, h: tres };
        let mut v = self.retrato("retrato", "@heroi_corpo", t);
        for (i, nome) in ["cabeca", "corpo", "pes", "arma", "escudo", "acessorio"].iter().enumerate() {
            let i = i as i32;
            let x = if i < 3 { t.x - m.vao.min(6) - m.lado } else { t.x + rw + m.vao.min(6) };
            let p = self.d.equipados.get(i as usize).cloned().unwrap_or_default();
            v.push(No { icone: p.item, ..no("slot", format!("equipado_{nome}"), Q::novo(x, q.y + i % 3 * (m.lado + m.esp), m.lado, m.lado)) });
        }
        v
    }

    /// Caixa com medidores e os dois primeiros atributos; em tela baixa ficam só as barras.
    fn resumo(&self, q: Q) -> Vec<No> {
        let (m, d) = (&self.m, self.d);
        let (pad, hb) = (if m.c == 1 { 8 } else { 10 }, m.corpo.linha() + if m.c == 3 { 14 } else { 10 });
        if q.h < 2 * (pad + hb) + 3 {
            let h = ((q.h - 2) / 2).min(14);
            return [self.medidor(Q { h, ..q }, "Vida", "vida", d.vida, d.dano), self.medidor(Q { y: q.y + h + 2, h, ..q }, "Mana", "mana", d.mana, 0.0)].concat();
        }
        let mut r = q.dentro(pad);
        let ic = if m.c == 3 { 24 } else { 20 };
        let mut v = self.medidor(r.topo(hb, 3), "Vida", "vida", d.vida, d.dano);
        v.extend(self.medidor(r.topo(hb, 4), "Mana", "mana", d.mana, 0.0));
        if r.h >= hb + 4 + 7 + ic + 12 {
            v.extend(self.medidor(r.topo(hb, 4), "Vigor", "vigor", d.vigor, 0.0));
        }
        if r.h >= 7 + ic && d.atributos.len() >= 2 {
            let sobra = r.h - 7 - ic;
            let risco = r.topo(7, 0);
            v.push(peca("risco_resumo", "divisoria", risco.centro(risco.w - 8, 7)));
            r.topo(sobra / 2, 0);
            let f = m.forte;
            let l: Vec<(&str, &String, i32)> = d.atributos.iter().take(2).zip(["espada", "escudo:azul"]).map(|(a, i)| (i, &a.1, ic + 4 + largura(f, &a.1))).collect();
            let vao = (r.w - l.iter().map(|x| x.2).sum::<i32>()) / 3;
            let mut x = r.x + vao;
            for ((i, t, w), nome) in l.into_iter().zip(["ataque", "defesa"]) {
                v.extend(self.contador(nome, i, t, Q { x, w, h: ic, ..r }, ic, "texto").0);
                x += w + vao;
            }
        }
        vec![grupo("resumo", "painel_fino", q, v)]
    }

    /// Caixa que descreve um item: casa com o ícone, nome, tipo e texto.
    fn descricao(&self, q: Q, p: &Posto) -> No {
        let m = &self.m;
        let fi = self.d.ficha(&p.item);
        let mut r = q.dentro(if m.c == 3 { 12 } else if m.c == 0 { 7 } else { 9 });
        let mut v = vec![];
        if m.c > 0 && r.h >= m.lado {
            let c = r.esq(m.lado, m.vao + 2);
            v.push(No { icone: p.item.clone(), ..no("slot", "casa_do_item", c.centro(m.lado, m.lado)) });
        }
        // Tela pequena: a tecla de usar divide a linha com o nome, porque não há rodapé para botões.
        if m.c == 0 && !m.em_pe {
            let mut l = r.topo(17, 1);
            v.push(escrita("acao_usar", linha_em(l.dir(largura(m.corpo, "Usar"), 3), m.corpo), "Usar", m.corpo, "texto"));
            v.push(No { texto: "E".into(), ..no("tecla", "tecla_usar", l.dir(17, 6)) });
            v.push(self.destaque("nome_do_item", l, &fi.nome, "titulo"));
        } else {
            v.push(self.destaque("nome_do_item", r.topo(m.forte.linha(), 0), &fi.nome, "titulo"));
            if r.h >= 2 * m.corpo.linha() && !fi.tipo.is_empty() {
                v.push(escrita("tipo_do_item", r.topo(m.corpo.linha(), 0), fi.tipo, m.corpo, "bom"));
            }
        }
        let n = quebrar(m.corpo, &fi.texto, r.w).len() as i32;
        v.push(No { quebra: true, ..escrita("texto_do_item", Q { h: r.h.min(n * m.corpo.linha()).max(m.corpo.linha()), ..r }, fi.texto, m.corpo, "texto") });
        grupo("descricao", "painel_fino", q, v)
    }

    pub(super) fn inventario(&self) -> Vec<No> {
        let (m, d) = (&self.m, self.d);
        let (lw, lh) = self.livre();
        let tres = m.casas(3);
        let rw = (m.lado * 19 / 10) & !1;
        let esquerda = rw + 2 * (m.lado + m.vao.min(6));
        let entre = if m.c == 0 { 8 } else { m.vao * 2 };
        let passo = m.lado + m.esp;
        let folga = if m.c == 3 { 24 } else if m.c == 0 { 14 } else { 18 };
        let (fim, h_desc) = if m.c == 0 && !m.em_pe { (0, 18 + 2 * m.corpo.linha() + folga) } else { (m.bot + m.vao, (m.forte.linha() + 3 * m.corpo.linha()).max(m.lado) + folga) };
        // Casas que cabem, deixando `reserva` px para a barra de rolagem.
        let cabem = |reserva: i32| {
            if m.em_pe {
                // Em pé: personagem em cima, bolsa embaixo.
                let gasto = tres + m.forte.linha() + m.corpo.linha() + 2 * m.vao + 30 + m.vao + h_desc + m.vao + fim;
                return (((lw - reserva + m.esp) / passo).clamp(3, 8), ((lh - gasto + m.esp) / passo).clamp(1, 6));
            }
            (((lw - reserva - esquerda - entre + m.esp) / passo).clamp(3, 8), ((lh - h_desc - m.vao - fim + m.esp) / passo).clamp(2, 5))
        };
        let usadas = d.itens.len() as i32 + d.trancados as i32;
        let (mut colunas, mut linhas) = cabem(0);
        // Bolsa maior que a janela rola de fila em fila, com a do item escolhido à vista.
        let rola = usadas > colunas * linhas;
        let barra = if rola { 12 } else { 0 };
        if rola {
            (colunas, linhas) = cabem(barra);
        }
        let (gw, gh) = (m.casas(colunas), m.casas(linhas));
        let total = colunas * linhas;
        let filas = (usadas + colunas - 1) / colunas;
        let escolhido = (d.selecionado as i32).min(d.itens.len() as i32 - 1).max(0);
        let de = (escolhido / colunas + 1 - linhas).max(0);
        let selecionado = escolhido - de * colunas;
        let trancados = if rola { (d.itens.len() as i32 - de * colunas).max(0)..((filas - de) * colunas).min(total) } else { total - (d.trancados as i32).min(total)..total };
        let grade = |q: Q, v: &mut Vec<No>| {
            let itens = d.itens.iter().skip((de * colunas) as usize).take(total as usize).cloned().collect();
            v.push(No { colunas, linhas, lado: m.lado, espaco: m.esp, itens, selecionado: Some(selecionado), trancados: trancados.clone().collect(), ..no("grade", "bolsa", Q { w: gw, h: gh, ..q }) });
            if rola {
                v.push(No { valor: de as f32 / linhas as f32, maximo: filas as f32 / linhas as f32, ..no("rolagem", "rolagem_bolsa", Q::novo(q.x + gw + 3, q.y, 9, gh)) });
            }
        };
        let atual = d.itens.get(d.selecionado as usize).cloned().unwrap_or_default();
        let mut v = vec![];
        let (janela, onde);
        if m.em_pe {
            let w = (gw + barra).max(esquerda);
            let alto = tres + m.vao / 2 + m.forte.linha() + m.corpo.linha() + m.vao / 2 + 30 + m.vao + gh + m.vao + h_desc + fim;
            let (q, mut r) = self.moldura_de(w, alto);
            v.extend(self.equipado(r.topo(tres, m.vao / 2), rw));
            v.push(meio(self.destaque("nome_heroi", r.topo(m.forte.linha(), 0), &d.personagem, "titulo")));
            v.push(meio(escrita("classe_heroi", r.topo(m.corpo.linha(), m.vao / 2), self.classe_e_nivel(r.w), m.corpo, "apagado")));
            v.extend(self.resumo(r.topo(30, m.vao)));
            let g = r.topo(gh, m.vao);
            onde = Q { x: g.x + (g.w - gw - barra) / 2, ..g };
            grade(onde, &mut v);
            v.push(self.descricao(r.topo(h_desc, m.vao), &atual));
            v.extend(self.rodape(r));
            janela = q;
        } else {
            let (q, mut r) = self.moldura_de(esquerda + entre + gw + barra, gh + m.vao + h_desc + fim);
            let mut e = r.esq(esquerda, entre);
            v.extend(self.equipado(e.topo(tres, m.vao / 2), rw));
            v.push(meio(self.destaque("nome_heroi", e.topo(m.forte.linha(), 0), &d.personagem, "titulo")));
            if m.c > 0 {
                v.push(meio(escrita("classe_heroi", e.topo(m.corpo.linha(), m.vao / 2), self.classe_e_nivel(e.w), m.corpo, "apagado")));
            }
            v.extend(self.resumo(e));
            onde = r.topo(gh, m.vao);
            grade(onde, &mut v);
            v.push(self.descricao(r.topo(h_desc, m.vao), &atual));
            if m.c > 0 {
                v.extend(self.rodape(r));
            }
            janela = q;
        }
        // Mãozinha com a ponta do dedo dentro da casa escolhida.
        let mao = Q::novo(onde.x + selecionado % colunas * passo + m.lado * 5 / 8, onde.y + selecionado / colunas * passo + m.lado * 5 / 8, 16, 16);
        v.push(sobre(peca("cursor", "cursor:clicavel", mao)));
        vec![self.janela("inventario", janela, v)]
    }

    /// Ações à esquerda, moedas e saída à direita.
    fn rodape(&self, mut r: Q) -> Vec<No> {
        r.h = self.m.bot;
        let w = self.largura_do_botao(&["Fechar"]);
        let mut v = self.botoes(r, &["Usar", "Largar"], true);
        let usado: i32 = v.iter().map(|b| b.x.unwrap_or(0) + b.w).max().unwrap_or(0) - r.x;
        let cabe_tudo = r.w - usado >= w + self.m.vao * 2 + 80;
        if cabe_tudo {
            let q = r.dir(w, self.m.vao);
            v.push(No { x: Some(q.x), ..self.botoes(q, &["Fechar"], false).remove(0) });
        }
        v.push(self.moedas(&mut r));
        v
    }

    /// Preço com a moeda à direita, encostado no fim de `q`; devolve o espaço que sobra à esquerda.
    fn preco(&self, nome: String, q: Q, preco: u32, f: Fonte, moeda: bool) -> (Vec<No>, Q) {
        let t = milhar(preco);
        let (mut r, mut v) = (q, vec![]);
        if moeda {
            v.push(No { icone: "moeda".into(), ..no("icone", format!("moeda_{nome}"), r.dir(16, 3).centro(16, 16)) });
        }
        v.push(direita(escrita(format!("preco_{nome}"), linha_em(r.dir(largura(f, &t), 6), f), t, f, "ouro")));
        (v, r)
    }

    pub(super) fn loja(&self) -> Vec<No> {
        let (m, d) = (&self.m, self.d);
        let (lw, lh) = self.livre();
        let n = d.itens.len();
        let i = (d.selecionado as usize).min(n.saturating_sub(1));
        let atual = d.itens.get(i).cloned().unwrap_or_default();
        let (ic, alto) = if m.em_pe { (24, 30) } else { (m.por([20, 20, 24, 32]), m.por([22, 24, 28, 36])) };
        let linha = |i: usize, q: Q| {
            let p = &d.itens[i];
            let fi = d.ficha(&p.item);
            let (mut v, mut r) = self.preco((i + 1).to_string(), q, fi.preco, m.corpo, m.c > 0);
            v.push(No { icone: p.item.clone(), ..no("icone", format!("icone_{}", i + 1), r.esq(ic, 5).centro(ic, ic)) });
            v.push(escrita(format!("nome_{}", i + 1), linha_em(r, m.corpo), fi.nome, m.corpo, "texto"));
            v
        };
        let mut v = vec![];
        if m.em_pe {
            let (janela, mut r) = self.moldura_de(lw, lh);
            let mut topo = r.topo(64, m.vao);
            v.extend(self.retrato("retrato", "@fala_busto", topo.esq(64, m.vao)));
            v.extend(self.falas_da_loja(topo, false));
            let mut faixa = r.topo(22, 2);
            v.push(self.moedas(&mut faixa));
            v.push(self.abas(Q { y: faixa.y + 4, ..faixa }));
            let pe = r.base(m.bot, m.vao);
            v.extend(self.botoes(pe, &["Comprar", "Sair"], true));
            let detalhe = r.base(m.lado + 3 * m.corpo.linha() + 2 * m.folga(), m.vao);
            v.push(self.lista("lista", r, alto, n, i, linha));
            v.push(self.descricao(detalhe, &atual));
            return vec![self.janela("loja", janela, v)];
        }
        // A altura acompanha a lista, sem passar da tela nem ficar menor que a coluna do detalhe.
        let h = (24 + alto * n as i32).clamp(m.por([lh, lh, 270, 360]).min(lh), lh);
        let (janela, mut r) = self.moldura_de(lw, h);
        let entre = m.vao + m.por([2, 4, 4, 4]);
        if m.c >= 2 {
            let mut a = r.esq(m.por([0, 0, 140, 200]), entre);
            v.push(self.moedas_em(a.base(22, m.vao)));
            v.extend(self.falas_da_loja(a, true));
        }
        let mut c = r.dir(m.por([118, 176, 184, 260]), entre);
        if m.c < 2 {
            v.push(self.moedas_em(c.topo(22, 2)));
        }
        let mut b = r;
        v.push(self.abas(b.topo(18, 0)));
        v.push(self.lista("lista", b, alto, n, i, linha));
        v.push(self.oferta(c, &atual));
        vec![self.janela("loja", janela, v)]
    }

    /// Fala de quem vende. Em coluna, o balão fica em cima, com a ponta para o retrato.
    fn falas_da_loja(&self, q: Q, coluna: bool) -> Vec<No> {
        let m = &self.m;
        let f = self.d.falas.first().cloned().unwrap_or_default();
        let texto = |q: Q| grupo("balao", "balao", q, vec![self.corrido("fala", Q::novo(q.x + 7, q.y + 4, q.w - 14, q.h - 8), &f.texto, m.corpo, "tinta")]);
        let alto = |w: i32| quebrar(m.corpo, &f.texto, w - 14).len().max(1) as i32 * m.corpo.linha() + 8;
        if !coluna {
            let mut r = q;
            let nome = r.topo(m.forte.linha(), 2);
            return vec![escrita("quem_vende", nome, f.quem.clone(), m.forte, "titulo"), texto(Q { h: alto(r.w).min(r.h), ..r })];
        }
        let mut r = q;
        let mut v = vec![];
        if !f.texto.is_empty() {
            let b = r.topo(alto(r.w), 7);
            v.push(texto(b));
            v.push(sobre(peca("ponta_do_balao", "balao_ponta", Q::novo(b.x + b.w / 2 - 5, b.y + b.h - 2, 11, 9))));
        }
        let lado = r.w.min(r.h);
        let quadro = Q { h: lado, ..r };
        v.extend(self.retrato("retrato", "@fala_busto", quadro));
        if !f.quem.is_empty() {
            v.push(self.etiqueta("quem_vende", &f.quem, quadro.x + quadro.w / 2, quadro.y + lado - 10));
        }
        v
    }

    /// Item escolhido: ícone grande, o que é, preço e os botões.
    fn oferta(&self, q: Q, p: &Posto) -> No {
        let m = &self.m;
        let fi = self.d.ficha(&p.item);
        let mut r = q.dentro(m.folga());
        let mut v = vec![];
        let largo = self.largura_do_botao(&["Comprar"]);
        if m.c == 0 {
            v.extend(self.botoes(r.base(m.bot, 2).centro(largo, m.bot), &["Comprar"], true));
        } else {
            let par = 2 * largo + m.vao / 2 + 2;
            v.extend(self.botoes(r.base(m.bot, m.vao).centro(par, m.bot), &["Comprar", "Sair"], true));
        }
        if m.c >= 1 {
            let lado = m.por([0, 40, 56, 78]);
            v.push(No { icone: p.item.clone(), ..no("slot", "casa_do_item", r.topo(lado, m.vao).centro(lado, lado)) });
        }
        v.push(meio(self.destaque("nome_do_item", r.topo(m.forte.linha(), 0), &fi.nome, "titulo")));
        v.push(meio(escrita("tipo_do_item", r.topo(m.corpo.linha(), m.por([0, 1, 4, 6])), fi.tipo, m.corpo, "bom")));
        let total = r.base(if m.c == 0 { 16 } else { 18 }, m.vao / 2);
        if m.c >= 2 {
            let linha = r.base(18, 0);
            v.extend(self.quantidade(linha));
            v.push(peca("risco_oferta", "divisoria", r.topo(7, 4).centro(r.w - 8, 7)));
        }
        let (mut preco, resto) = self.preco("total".into(), total, fi.preco, m.forte, true);
        preco.push(escrita("rotulo_preco", linha_em(resto, m.corpo), "Preço", m.corpo, "apagado"));
        v.extend(preco);
        v.push(meio(self.corrido("texto_do_item", r, &fi.texto, m.corpo, "texto")));
        grupo("oferta", "painel_fino", q, v)
    }

    /// Quantidade com setas dos dois lados.
    fn quantidade(&self, q: Q) -> Vec<No> {
        let m = &self.m;
        let mut r = q;
        let s = |nome: &str, lado: &str, q: Q| peca(nome, &format!("seta_lado:{lado}"), q.centro(10, 11));
        let dir = s("mais", "direita", r.dir(10, 4));
        let n = meio(escrita("quantos", linha_em(r.dir(20, 4), m.forte), "1", m.forte, "texto"));
        let esq = s("menos", "esquerda", r.dir(10, 4));
        vec![escrita("rotulo_quantos", linha_em(r, m.corpo), "Quantidade", m.corpo, "apagado"), esq, n, dir]
    }

    /// Ficha do personagem: equipamento e retrato, medidores e atributos.
    pub(super) fn status(&self) -> Vec<No> {
        let (m, d) = (&self.m, self.d);
        let (lw, lh) = self.livre();
        let tres = m.casas(3);
        let rw = (m.lado * 19 / 10) & !1;
        let esquerda = rw + 2 * (m.lado + m.vao.min(6));
        let hb = if m.c == 0 && !m.em_pe { 12 } else { m.corpo.linha() + m.por([10, 10, 10, 14]) };
        let linha = m.por([12, 16, 19, 27]);
        let pares = (d.atributos.len() as i32 + 1) / 2;
        let folga = m.folga();
        let h_med = 3 * hb + 2 * m.por([2, 3, 5, 8]) + 2 * folga;
        let h_atr = if pares > 0 { pares * linha + 2 * folga } else { 0 };
        let h_xp = hb;
        let mut v = vec![];
        let heroi = |r: &mut Q, v: &mut Vec<No>| {
            v.extend(self.equipado(r.topo(tres, m.vao / 2), rw));
            v.push(meio(self.destaque("nome_heroi", r.topo(m.forte.linha(), 0), &d.personagem, "titulo")));
            v.push(meio(escrita("classe_heroi", r.topo(m.corpo.linha(), m.vao / 2), self.classe_e_nivel(r.w), m.corpo, "apagado")));
        };
        let numeros = |r: &mut Q, v: &mut Vec<No>| {
            let q = r.topo(h_med, m.vao);
            let mut a = q.dentro(folga);
            let l = [("Vida", "vida", d.vida, d.dano), ("Mana", "mana", d.mana, 0.0), ("Vigor", "vigor", d.vigor, 0.0)];
            let b = l.iter().flat_map(|&(n, e, x, dano)| self.medidor(a.topo(hb, m.por([2, 3, 5, 8])), n, e, x, dano)).collect();
            v.push(grupo("medidores", "painel_fino", q, b));
            if pares == 0 {
                return;
            }
            let q = r.topo(h_atr, m.vao);
            let a = q.dentro(folga);
            let entre = m.por([10, 16, 20, 32]);
            let w = (a.w - entre) / 2;
            let mut b = vec![];
            for (i, (n, x)) in d.atributos.iter().enumerate() {
                let i = i as i32;
                // Desce a primeira coluna e depois a segunda, como se lê uma ficha.
                let mut r = Q::novo(a.x + i / pares * (w + entre), a.y + i % pares * linha, w, linha);
                let valor = r.dir(largura(m.forte, x), 4);
                b.push(direita(escrita(format!("numero_{}", crate::simples(n)), linha_em(valor, m.forte), x, m.forte, "texto")));
                b.push(escrita(format!("atributo_{}", crate::simples(n)), linha_em(r, m.corpo), n, m.corpo, "apagado"));
            }
            // O risco só separa colunas que existem e têm altura para ele.
            if entre >= 16 && a.h >= 32 {
                b.push(peca("risco_atributos", "divisoria_vertical", Q::novo(a.x + w + entre / 2 - 3, a.y, 7, a.h)));
            }
            v.push(grupo("atributos", "painel_fino", q, b));
        };
        let xp = |q: Q| self.medidor(q, "Experiência", "xp", d.xp, 0.0);
        if m.em_pe {
            let alto = tres + m.vao / 2 + m.forte.linha() + m.corpo.linha() + m.vao / 2 + h_xp + m.vao + h_med + m.vao + h_atr + m.vao + m.bot;
            let (janela, mut r) = self.moldura_de(lw.min(esquerda + 40), alto.min(lh));
            heroi(&mut r, &mut v);
            v.extend(xp(r.topo(h_xp, m.vao)));
            numeros(&mut r, &mut v);
            v.extend(self.botoes(r, &["Fechar"], true));
            return vec![self.janela("status", janela, v)];
        }
        let direita = m.por([172, 210, 270, 400]).min(lw - esquerda - m.vao * 2);
        let pe = if m.c == 0 { 0 } else { m.vao + m.bot };
        let alto = (tres + m.vao / 2 + m.forte.linha() + m.corpo.linha() + m.vao / 2 + h_xp).max(h_med + m.vao + h_atr + pe);
        let (janela, mut r) = self.moldura_de(esquerda + m.vao * 2 + direita, alto.min(lh));
        let mut e = r.esq(esquerda, m.vao * 2);
        heroi(&mut e, &mut v);
        v.extend(xp(e.base(h_xp, 0)));
        if m.c > 0 {
            let mut pe = r.base(m.bot, m.vao);
            v.push(self.moedas(&mut pe));
            v.extend(self.botoes(pe, &["Fechar"], true));
        }
        numeros(&mut r, &mut v);
        vec![self.janela("status", janela, v)]
    }

    /// Diário: lista de missões e, da escolhida, o texto, os objetivos e a recompensa.
    pub(super) fn missoes(&self) -> Vec<No> {
        let (m, d) = (&self.m, self.d);
        let (lw, lh) = self.livre();
        let n = d.missoes.len();
        let i = (d.selecionado as usize).min(n.saturating_sub(1));
        let alto = if m.em_pe { 28 } else { m.por([18, 22, 26, 34]) };
        let linha = |i: usize, q: Q| {
            let x = &d.missoes[i];
            let mut r = q;
            let selo = match x.tipo.as_str() { "concluida" => "selo:feito", "secundaria" => "selo:duvida", _ => "selo:novo" };
            let s = peca(format!("selo_{}", i + 1), selo, r.esq(13, 5).centro(13, 13));
            vec![s, escrita(format!("missao_{}", i + 1), linha_em(r, m.corpo), &x.nome, m.corpo, if x.tipo == "concluida" { "apagado" } else { "texto" })]
        };
        let mut v = vec![];
        let (janela, mut r);
        if m.em_pe {
            (janela, r) = self.moldura_de(lw, lh);
            let pe = r.base(m.bot, m.vao);
            v.extend(self.botoes(pe, &["Rastrear", "Fechar"], true));
            v.push(self.lista("lista", r.topo(alto * (n as i32).clamp(1, 5) + 6, m.vao), alto, n, i, linha));
        } else {
            (janela, r) = self.moldura_de(lw.min(m.por([lw, lw, 540, 780])), lh.min(m.por([lh, lh, 270, 400])));
            let e = r.esq(m.por([126, 160, 190, 280]), m.vao + m.por([2, 4, 4, 4]));
            v.push(self.lista("lista", e, alto, n, i, linha));
            if m.c > 0 {
                let pe = r.base(m.bot, m.vao);
                v.extend(self.botoes(pe, &["Rastrear", "Fechar"], true));
            }
        }
        v.push(match d.missoes.get(i) {
            Some(x) => self.missao(r, x),
            None => grupo("missao", "painel_fino", r, vec![meio(escrita("sem_missao", linha_em(r.dentro(m.folga()), m.corpo), "Nenhuma missão no diário.", m.corpo, "apagado"))]),
        });
        vec![self.janela("missoes", janela, v)]
    }

    fn missao(&self, q: Q, x: &crate::Missao) -> No {
        let m = &self.m;
        let mut r = q.dentro(m.folga());
        let mut v = vec![];
        v.push(self.destaque("nome_da_missao", r.topo(m.forte.linha(), m.por([3, 0, 0, 0])), &x.nome, "titulo"));
        if m.c > 0 {
            let tipo = match x.tipo.as_str() { "concluida" => "Concluída", "secundaria" => "Missão secundária", _ => "Missão principal" };
            let t = if x.quem.is_empty() { tipo.to_string() } else { format!("{tipo}, pedida por {}", x.quem) };
            v.push(escrita("tipo_da_missao", r.topo(m.corpo.linha(), m.vao / 2), t, m.corpo, "bom"));
        }
        let casa = m.por([26, 26, 38, 46]);
        if !x.recompensa.is_empty() {
            let mut b = r.base(casa, m.vao / 2);
            if m.c > 0 {
                v.push(escrita("titulo_recompensa", r.base(m.corpo.linha(), m.vao / 2), "Recompensa", m.corpo, "titulo"));
            }
            for (k, p) in x.recompensa.iter().enumerate() {
                if b.w >= casa {
                    v.push(No { icone: p.item.clone(), quantidade: p.quantidade, ..no("slot", format!("recompensa_{}", k + 1), b.esq(casa, m.esp + 1)) });
                }
            }
        }
        let passo = m.corpo.linha() + m.por([1, 3, 4, 8]);
        // Em tela pequena, o texto só entra se couber inteiro: os objetivos valem mais.
        let livre = r.h - passo * x.objetivos.len() as i32 - m.vao / 2;
        if m.c > 0 || quebrar(m.corpo, &x.texto, r.w).len() as i32 * m.corpo.linha() <= livre {
            let texto = self.corrido("texto_da_missao", Q { h: livre, ..r }, &x.texto, m.corpo, "texto");
            r.topo(texto.h, m.por([2, 6, 8, 12]));
            v.push(texto);
        }
        for (k, o) in x.objetivos.iter().enumerate() {
            let mut l = r.topo(passo, 0);
            v.push(No { estilo: "caixa".into(), marcada: o.feito, ..no("caixa", format!("caixa_{}", k + 1), l.esq(13, 5).centro(13, 13)) });
            v.push(escrita(format!("objetivo_{}", k + 1), linha_em(l, m.corpo), &o.texto, m.corpo, if o.feito { "apagado" } else { "texto" }));
        }
        grupo("missao", "painel_fino", q, v)
    }

    /// Ajustes em linhas: nome à esquerda, controle à direita.
    pub(super) fn opcoes(&self) -> Vec<No> {
        let (m, d) = (&self.m, self.d);
        let (lw, lh) = self.livre();
        let n = d.ajustes.len() as i32;
        let alto = if m.em_pe { 32 } else { m.por([18, 24, 28, 38]) };
        let com_pe = m.c > 0;
        let abas = if d.abas.is_empty() { 0 } else { 18 };
        let h = abas + n * alto + 2 * m.folga() + if com_pe { m.vao + m.bot } else { 0 };
        let (janela, mut r) = self.moldura_de(lw.min(m.por([264, 340, 400, 560])), h.min(lh));
        let mut v = vec![];
        if com_pe {
            v.extend(self.botoes(r.base(m.bot, m.vao), &["Salvar", "Cancelar"], false));
        }
        if abas > 0 {
            v.push(self.abas(r.topo(abas, 0)));
        }
        let mut dentro = r.dentro(m.folga());
        let controle = if m.em_pe { 110 } else { m.por([110, 140, 170, 240]) };
        let mut linhas = vec![];
        // Ajustes demais para a janela rolam, com o escolhido à vista.
        let cabem = (dentro.h / alto).max(1) as usize;
        let de = if d.ajustes.len() > cabem { (d.selecionado as usize + 1).min(d.ajustes.len()).saturating_sub(cabem) } else { 0 };
        if d.ajustes.len() > cabem {
            linhas.push(No { valor: de as f32 / cabem as f32, maximo: n as f32 / cabem as f32, ..no("rolagem", "rolagem_ajustes", dentro.dir(9, 2)) });
        }
        for (i, a) in d.ajustes.iter().enumerate().skip(de).take(cabem) {
            let q = dentro.topo(alto, 0);
            let foco = i == d.selecionado as usize;
            let mut l = Q { x: q.x + 6, w: q.w - 12, ..q };
            let c = l.dir(controle, 6);
            let nome = crate::simples(&a.nome);
            let mut f = vec![escrita(format!("nome_{nome}"), linha_em(l, m.forte), &a.nome, m.forte, "texto")];
            f.extend(self.controle(&nome, a, c, foco));
            linhas.push(if foco { grupo(format!("ajuste_{nome}"), "linha_lista:foco", q, f) } else { grupo(format!("ajuste_{nome}"), "", q, f) });
        }
        v.push(grupo("ajustes", "painel_fino", r, linhas));
        vec![self.janela("opcoes", janela, v)]
    }

    fn controle(&self, nome: &str, a: &crate::Ajuste, q: Q, foco: bool) -> Vec<No> {
        let m = &self.m;
        let estado = if foco { "foco" } else { "" };
        let mut r = q;
        match a.tipo.as_str() {
            "chave" => {
                let marcada = a.valor >= 0.5;
                let t = if marcada { "Sim" } else { "Não" };
                let c = No { estilo: "chave".into(), marcada, estado: estado.into(), ..no("caixa", format!("chave_{nome}"), r.dir(30, 6).centro(30, 15)) };
                vec![c, direita(escrita(format!("valor_{nome}"), linha_em(r, m.corpo), t, m.corpo, "apagado"))]
            }
            "opcao" => {
                let t = a.escolhas.get(a.valor.max(0.0) as usize).cloned().unwrap_or_default();
                let dir = peca(format!("proximo_{nome}"), "seta_lado:direita", r.dir(10, 4).centro(10, 11));
                let esq = peca(format!("anterior_{nome}"), "seta_lado:esquerda", r.esq(10, 4).centro(10, 11));
                vec![esq, meio(escrita(format!("valor_{nome}"), linha_em(r, m.forte), t, m.forte, "texto")), dir]
            }
            _ => {
                let t = format!("{}%", a.valor.round());
                let n = direita(escrita(format!("valor_{nome}"), linha_em(r.dir(largura(m.corpo, "100%"), 6), m.corpo), t, m.corpo, "texto"));
                vec![No { valor: a.valor, maximo: 100.0, estado: estado.into(), ..no("deslizante", format!("volume_{nome}"), r.centro(r.w, 15)) }, n]
            }
        }
    }

    pub(super) fn pausa(&self) -> Vec<No> {
        let (m, d) = (&self.m, self.d);
        let l: Vec<&str> = d.opcoes.iter().map(String::as_str).collect();
        let n = l.len() as i32;
        let w = self.largura_do_botao(&l).max(m.por([120, 140, 160, 220])).max(largura(m.corpo, &d.lugar));
        let cabeca = if d.lugar.is_empty() { 0 } else { m.corpo.linha() + m.vao / 2 };
        let numeros = if m.c == 0 { &[][..] } else { &d.estatisticas[..] };
        let pe = numeros.len() as i32 * m.corpo.linha();
        let alto = |vao: i32, cabeca: i32| cabeca + n * (m.bot + vao) - vao + if pe > 0 { m.vao / 2 + 7 + pe } else { 0 };
        // Com opções demais, os botões se juntam; se ainda não couber, o nome do lugar sai.
        let livre = self.livre().1;
        let vao = (1..=m.por([2, 4, 6, 8])).rev().find(|&v| alto(v, cabeca) <= livre).unwrap_or(1);
        let cabeca = if alto(vao, cabeca) <= livre { cabeca } else { 0 };
        let (janela, mut r) = self.moldura_de(w, alto(vao, cabeca));
        let mut v = vec![];
        if cabeca > 0 {
            v.push(meio(escrita("lugar", r.topo(m.corpo.linha(), m.vao / 2), &d.lugar, m.corpo, "apagado")));
        }
        v.extend(self.pilha(r.topo(n * (m.bot + vao) - vao, m.vao / 2), &d.opcoes, vao));
        if pe > 0 {
            v.push(peca("risco_pausa", "divisoria", r.topo(7, 0).centro(w - 8, 7)));
            v.extend(self.numeros(r, numeros));
        }
        vec![self.janela("pausa", janela, v)]
    }
}
