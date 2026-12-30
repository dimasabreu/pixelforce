//! Completa, desenha e confere a árvore da tela. O que não cabe, não se lê, sai da tela ou cobre o vizinho
//! vira falha com o nome do nó e o número a mudar: é o que deixa quem não enxerga a imagem consertar a tela.

use crate::fonte::{cartaz, largura, quebrar, tem_glifo, texto, texto_contornado, Fonte};
use crate::no::{nao_existe, No, Posto, Tela, ANCORAS};
use crate::tema::{contraste, tons, Cores, PAPEIS};
use crate::{barra, Kit};
use pf_core::color::{hex, parse_hex};
use pf_core::{Palette, Rect, Res, Rgb, Sprite, N8};
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub type Arte = (Sprite, Palette);

/// O que vem de fora do kit. Quem chama resolve arquivos e desenha os itens; aqui só entra pixel pronto.
#[derive(Clone, Debug, Default)]
pub struct Recursos {
    /// (nome como está na tela, lado em px) → ícone desenhado nesse tamanho.
    pub icones: BTreeMap<(String, i32), Arte>,
    /// Campo `arquivo` → imagem.
    pub imagens: BTreeMap<String, Arte>,
    pub fundo: Option<Arte>,
    /// O que há de errado com um ícone ou arquivo, para quem o usa: nome que não existe, desenho ampliado...
    pub motivos: BTreeMap<String, String>,
}

/// Um defeito da tela: em que nó e o que mudar.
#[derive(Clone, Debug, PartialEq)]
pub struct Falha {
    pub no: String,
    pub erro: String,
}

pub struct Montada {
    /// A tela pedida com nomes, medidas, posições e cores preenchidos.
    pub tela: Tela,
    pub sprite: Sprite,
    pub palette: Palette,
    pub falhas: Vec<Falha>,
    pub avisos: Vec<String>,
}

/// Ícone que cabe numa casa deste lado, com folga até a moldura. Sempre um tamanho nativo: ícone não se amplia.
pub fn lado_do_icone(casa: i32) -> i32 {
    [16, 20, 24, 32, 40, 48, 64, 96].into_iter().rfind(|&l| l <= casa - 6).unwrap_or(16)
}

/// Ícones que a tela usa: (nome, lado).
pub fn pedidos(t: &Tela) -> BTreeSet<(String, i32)> {
    let mut v = BTreeSet::new();
    let casa = |l: i32| lado_do_icone(if l > 0 { l } else { SLOT });
    t.cada(|n| match n.tipo.as_str() {
        "slot" if !n.icone.is_empty() => v.extend([(n.icone.clone(), casa(n.w))]),
        "icone" => v.extend([(n.icone.clone(), if n.w > 0 { n.w } else { 16 })]),
        "grade" => v.extend(n.itens.iter().filter(|p| !p.item.is_empty()).map(|p| (p.item.clone(), casa(n.lado)))),
        _ => {}
    });
    v
}

/// Casa padrão: pede ícone de 20, o menor em que todo item do catálogo se lê.
const SLOT: i32 = 26;

fn fonte_de(n: &No) -> Fonte {
    Fonte::achar(&n.fonte).unwrap_or(Fonte::Pequena)
}

fn linhas_de(n: &No, f: Fonte, w: i32) -> Vec<String> {
    let t = n.texto.replace("\\n", "\n");
    if n.quebra { quebrar(f, &t, w) } else { t.split('\n').map(String::from).collect() }
}

/// Peça que desenha uma caixa de marcar, no estado certo.
fn peca_da_caixa(n: &No) -> String {
    let foco = if n.estado == "foco" { "_foco" } else { "" };
    match n.estilo.as_str() {
        "chave" => format!("chave:{}{foco}", if n.marcada { "ligada" } else { "desligada" }),
        "opcao" => format!("opcao:{}{foco}", if n.marcada { "marcada" } else { "vazia" }),
        _ => format!("caixa:{}{foco}", if n.marcada { "marcada" } else { "vazia" }),
    }
}

fn larguras_das_abas(n: &No, f: Fonte) -> Vec<i32> {
    n.abas.iter().map(|a| largura(f, a) + 20).collect()
}

/// Completa a árvore: nome de quem não tem, medida pelo conteúdo e posição pela âncora. Repetir não muda nada.
pub fn arrumar(t: &mut Tela, kit: &Kit, rec: &Recursos) {
    let mut usados = BTreeSet::new();
    t.cada(|n| usados.extend([n.nome.clone()]));
    let mut k = 0;
    t.cada_mut(|n| {
        while n.nome.is_empty() {
            k += 1;
            let nome = format!("{}_{k}", n.tipo);
            if usados.insert(nome.clone()) {
                n.nome = nome;
            }
        }
    });
    let pai = (t.largura, t.altura);
    for n in &mut t.nos {
        medir(n, "", kit, rec);
        posicionar(n, pai);
    }
}

fn medir(n: &mut No, atras: &str, kit: &Kit, rec: &Recursos) {
    let dentro = if n.peca.is_empty() { atras.to_string() } else { n.peca.clone() };
    n.filhos.iter_mut().for_each(|f| medir(f, &dentro, kit, rec));
    if n.tipo == "texto" {
        for (campo, valor) in [(&mut n.fonte, "pequena"), (&mut n.cor, "texto"), (&mut n.efeito, if atras.is_empty() { "contorno" } else { "sombra" })] {
            if campo.is_empty() {
                *campo = valor.into();
            }
        }
    }
    if n.tipo == "grade" {
        (n.colunas, n.linhas) = (n.colunas.max(1), n.linhas.max(1));
        n.lado = if n.lado > 0 { n.lado } else { SLOT };
        let passo = n.lado + n.espaco;
        (n.w, n.h) = (n.colunas * passo - n.espaco, n.linhas * passo - n.espaco);
    }
    let (w, h) = natural(n, kit, rec);
    n.w = if n.w > 0 { n.w } else { w };
    n.h = if n.h > 0 { n.h } else { h };
}

/// Medida pelo conteúdo, para quem não disse w ou h.
fn natural(n: &No, kit: &Kit, rec: &Recursos) -> (i32, i32) {
    let f = fonte_de(n);
    let maior = |l: &[String]| l.iter().map(|l| largura(f, l)).max().unwrap_or(0);
    match n.tipo.as_str() {
        "texto" => {
            let l = linhas_de(n, f, if n.w > 0 { n.w } else { i32::MAX });
            (maior(&l).max(1), l.len().max(1) as i32 * f.linha())
        }
        "botao" => (largura(f, &n.texto) + 26, 22),
        "slot" => (SLOT, SLOT),
        "barra" if n.estilo == "chefe" => (240, 26),
        "barra" => (100, 12),
        "marcas" => {
            let (w, h) = kit.medida(if n.estilo == "estrela" { "estrela" } else { "coracao" }).unwrap_or((15, 13));
            ((n.maximo.ceil() as i32).max(1) * (w + 1) - 1, h)
        }
        "imagem" => n.recorte.map(|r| (r[2], r[3])).or_else(|| rec.imagens.get(&n.arquivo).map(|a| (a.0.w as i32, a.0.h as i32))).unwrap_or((16, 16)),
        "caixa" => kit.medida(&peca_da_caixa(n)).unwrap_or((13, 13)),
        "deslizante" => (100, 15),
        "abas" => {
            let l = larguras_das_abas(n, f);
            (l.iter().sum::<i32>() + (l.len() as i32 - 1).max(0) * 2, 18)
        }
        "rolagem" => (9, 60),
        "dica" => {
            let l = linhas_de(n, f, if n.w > 0 { n.w - 14 } else { 160 });
            (maior(&l) + 14, l.len() as i32 * f.linha() + 6 + if n.estado == "solta" { 0 } else { 5 })
        }
        "tecla" => ((largura(f, &n.texto) + 10).max(17), 17),
        "peca" => kit.medida(&if n.estado.is_empty() { n.peca.clone() } else { format!("{}:{}", n.peca, n.estado) }).unwrap_or((16, 16)),
        "grupo" => {
            let m = kit.conteudo(&n.peca);
            (n.filhos.iter().map(|f| f.x.unwrap_or(m[0]) + f.w).max().unwrap_or(16) + m[2], n.filhos.iter().map(|f| f.y.unwrap_or(m[1]) + f.h).max().unwrap_or(16) + m[3])
        }
        _ => (16, 16),
    }
}

fn posicionar(n: &mut No, pai: (i32, i32)) {
    let livre = (pai.0 - n.w, pai.1 - n.h);
    let a = n.ancora.as_str();
    n.x.get_or_insert(if a.ends_with("esquerda") || a.is_empty() { 0 } else if a.ends_with("direita") { livre.0 } else { livre.0 / 2 });
    n.y.get_or_insert(if a.starts_with("topo") || a.is_empty() { 0 } else if a.starts_with("base") { livre.1 } else { livre.1 / 2 });
    let eu = (n.w, n.h);
    n.filhos.iter_mut().for_each(|f| posicionar(f, eu));
}

/// Leva uma arte para a paleta comum com as mesmas cores. Devolve também quantas não couberam nas 255.
/// As cores entram na ordem em que aparecem na imagem: a mesma arte vinda de outro arquivo dá os mesmos bytes.
fn unir(pal: &mut Palette, onde: &mut HashMap<Rgb, u8>, (s, p): &Arte) -> (Sprite, usize) {
    let mut mapa = [0u8; 256];
    let mut fora = 0;
    for &i in &s.px {
        if i == 0 || mapa[i as usize] != 0 {
            continue;
        }
        let c = p.rgb(i);
        mapa[i as usize] = match onde.get(&c) {
            Some(&k) => k,
            None if pal.colors.len() < 256 => {
                pal.colors.push(c);
                let k = (pal.colors.len() - 1) as u8;
                onde.insert(c, k);
                k
            }
            None => {
                fora += 1;
                pal.nearest(c)
            }
        };
    }
    let mut o = s.clone();
    o.px.iter_mut().for_each(|v| *v = mapa[*v as usize]);
    (o, fora)
}

/// O que há atrás de quem se desenha agora.
struct Atras {
    peca: String,
    faces: Vec<u8>,
}

struct Pincel<'a> {
    kit: &'a Kit,
    c: Cores,
    s: Sprite,
    pal: Palette,
    icones: BTreeMap<(String, i32), Sprite>,
    imagens: BTreeMap<String, Sprite>,
    motivos: &'a BTreeMap<String, String>,
    falhas: Vec<Falha>,
}

/// Desenha a tela e confere. Só devolve erro quando não há o que desenhar; o resto vem em `falhas`.
pub fn montar(t: &Tela, kit: &Kit, rec: &Recursos) -> Res<Montada> {
    if !(64..=1920).contains(&t.largura) || !(64..=1920).contains(&t.altura) {
        return Err(format!("tela: {}x{} não serve; use largura e altura de 64 a 1920 (o comum é 640x360)", t.largura, t.altura));
    }
    let mut t = t.clone();
    arrumar(&mut t, kit, rec);
    let mut pal = kit.palette.clone();
    let mut onde: HashMap<Rgb, u8> = HashMap::new();
    for (i, &c) in pal.colors.iter().enumerate().skip(1) {
        onde.entry(c).or_insert(i as u8);
    }
    let mut avisos = vec![];
    let mut fora = 0;
    let mut junta = |a: &Arte| {
        let (s, f) = unir(&mut pal, &mut onde, a);
        fora += f;
        s
    };
    let icones = rec.icones.iter().map(|(k, a)| (k.clone(), junta(a))).collect();
    let imagens = rec.imagens.iter().map(|(k, a)| (k.clone(), junta(a))).collect();
    let c = Cores::ler(&kit.palette);
    let mut falhas = vec![];
    if fora > 0 {
        falhas.push(Falha { no: t.nome.clone(), erro: format!("as imagens e os ícones somam mais de 255 cores com o tema ({fora} ficaram de fora). Use retrato ou imagem com menos cores") });
    }
    // O fundo entra por último na paleta: se faltar lugar, é ele que cede.
    let atras = rec.fundo.as_ref().map(|(s, p)| {
        let escuro = kit.palette.rgb(c.k);
        let e = t.escurecer.clamp(0.0, 1.0);
        let mut p = p.clone();
        // Escurecer é trocar a paleta do fundo: cada cor anda para a do contorno, sem misturar pixel.
        p.colors.iter_mut().skip(1).for_each(|c| *c = std::array::from_fn(|i| (c[i] as f32 * (1.0 - e) + escuro[i] as f32 * e).round() as u8));
        let (s, f) = unir(&mut pal, &mut onde, &(s.clone(), p));
        if f > 0 {
            avisos.push(format!("{f} cores do fundo foram trocadas pela mais próxima para a tela caber em 255"));
        }
        s
    });
    let mut s = Sprite::new(t.largura as usize, t.altura as usize);
    s.px.fill(parse_hex(&t.fundo).map_or(c.fundo[0], |f| pal.ensure(f, 0.0)));
    if let Some(a) = atras {
        // Imagem de outro tamanho fica centrada: ampliar mudaria a densidade dos pixels.
        s.blit(&a, (t.largura - a.w as i32) / 2, (t.altura - a.h as i32) / 2);
    }
    let mut p = Pincel { kit, c, s, pal, icones, imagens, motivos: &rec.motivos, falhas };
    let mut vistos = BTreeSet::new();
    t.cada(|n| {
        if !vistos.insert(n.nome.clone()) {
            p.falhas.push(Falha { no: n.nome.clone(), erro: "nome repetido: na cena do jogo cada nó precisa do seu. Troque o 'nome' de um deles".into() });
        }
    });
    let area = Rect { x0: 0, y0: 0, x1: t.largura, y1: t.altura };
    let mut nos = std::mem::take(&mut t.nos);
    let atras = Atras { peca: String::new(), faces: vec![p.c.k] };
    p.irmaos(&mut nos, area, area, "", &atras);
    t.nos = nos;
    Ok(Montada { tela: t, sprite: p.s, palette: p.pal, falhas: p.falhas, avisos })
}

fn cruza(a: Rect, b: Rect) -> (i32, i32) {
    (a.x1.min(b.x1) - a.x0.max(b.x0), a.y1.min(b.y1) - a.y0.max(b.y0))
}

impl Pincel<'_> {
    fn falha(&mut self, n: &No, erro: impl Into<String>) {
        self.falhas.push(Falha { no: n.nome.clone(), erro: erro.into() });
    }

    /// Desenha os filhos de uma área. `util` é a parte dela onde eles podem ficar.
    fn irmaos(&mut self, nos: &mut [No], area: Rect, util: Rect, pai: &str, atras: &Atras) {
        let tela = Rect { x0: 0, y0: 0, x1: self.s.w as i32, y1: self.s.h as i32 };
        let mut feitos: Vec<(String, Rect)> = vec![];
        for n in nos.iter_mut() {
            let (x, y) = (area.x0 + n.x.unwrap_or(0), area.y0 + n.y.unwrap_or(0));
            let r = Rect { x0: x, y0: y, x1: x + n.w, y1: y + n.h };
            if !n.ancora.is_empty() && !ANCORAS.contains(&n.ancora.as_str()) {
                self.falha(n, nao_existe("âncora", &n.ancora, &ANCORAS));
            }
            // De propósito por cima (placa na borda, cursor), só não pode sair da tela.
            let (limite, onde) = if n.sobre { (tela, "") } else { (util, pai) };
            self.dentro(n, r, limite, onde);
            if !n.sobre {
                for (outro, q) in &feitos {
                    let (w, h) = cruza(r, *q);
                    if w > 0 && h > 0 {
                        let conserto = if h <= w { format!("y: {} → {}", n.y.unwrap_or(0), n.y.unwrap_or(0) + h) } else { format!("x: {} → {}", n.x.unwrap_or(0), n.x.unwrap_or(0) + w) };
                        self.falha(n, format!("cobre '{outro}' em {w}x{h} px. Mude {conserto}, ou marque \"sobre\": true se for de propósito"));
                    }
                }
                feitos.push((n.nome.clone(), r));
            }
            self.no(n, r, atras);
        }
    }

    /// Confere se o nó cabe no espaço do pai ("" = a tela toda).
    fn dentro(&mut self, n: &No, r: Rect, l: Rect, pai: &str) {
        let (x, y) = (n.x.unwrap_or(0), n.y.unwrap_or(0));
        let (em, de, qual) = if pai.is_empty() { ("na tela".to_string(), "da tela".to_string(), "a resolução".to_string()) } else { (format!("em '{pai}'"), format!("do espaço de '{pai}'"), format!("'{pai}'")) };
        if r.w() > l.w() || r.h() > l.h() {
            let (campo, tem, cabe) = if r.w() > l.w() { ("w", r.w(), l.w()) } else { ("h", r.h(), l.h()) };
            return self.falha(n, format!("não cabe {em}: tem {campo}: {tem} e o espaço é {cabe}. Faltam {} px: diminua {campo} ou aumente {qual}", tem - cabe));
        }
        for (passa, lado, conserto) in [
            (l.x0 - r.x0, "à esquerda", format!("x: {x} → {}", x + l.x0 - r.x0)),
            (r.x1 - l.x1, "à direita", format!("x: {x} → {}", x - (r.x1 - l.x1))),
            (l.y0 - r.y0, "em cima", format!("y: {y} → {}", y + l.y0 - r.y0)),
            (r.y1 - l.y1, "embaixo", format!("y: {y} → {}", y - (r.y1 - l.y1))),
        ] {
            if passa > 0 {
                self.falha(n, format!("sai {passa} px {de}, {lado}. Mude {conserto}"));
            }
        }
    }

    /// Peça em qualquer tamanho; a de tamanho fixo não aceita outra medida.
    fn peca(&mut self, n: &No, nome: &str, estado: &str, r: Rect) {
        let kit = self.kit;
        let Some(it) = kit.itens.iter().find(|i| i.nome == nome) else {
            let nomes: Vec<&str> = kit.itens.iter().map(|i| i.nome.as_str()).filter(|n| !n.starts_with("icone_")).collect();
            return self.falha(n, nao_existe("peça", nome, &nomes));
        };
        if !estado.is_empty() && !it.estados.iter().any(|e| e == estado) {
            return self.falha(n, format!("peça {nome}: {}", nao_existe("estado", estado, &it.estados.iter().map(String::as_str).collect::<Vec<_>>())));
        }
        let q = it.estado(0);
        if it.fatias.is_none() && (r.w(), r.h()) != (q.w(), q.h()) {
            self.falha(n, format!("'{nome}' tem tamanho fixo {}x{} e o nó pede {}x{}. Mude w e h", q.w(), q.h(), r.w(), r.h()));
        }
        if let Some([e, t, d, b]) = it.fatias.filter(|_| r.w() > 0 && r.h() > 0) {
            if r.w() < e + d || r.h() < t + b {
                self.falha(n, format!("'{nome}' precisa de pelo menos {}x{} para os cantos caberem; o nó tem {}x{}", e + d, t + b, r.w(), r.h()));
            }
        }
        let nome = if estado.is_empty() { nome.to_string() } else { format!("{nome}:{estado}") };
        kit.painel(&mut self.s, &nome, r);
    }

    fn fonte(&mut self, n: &No) -> Fonte {
        if !n.fonte.is_empty() && Fonte::achar(&n.fonte).is_none() {
            self.falha(n, nao_existe("fonte", &n.fonte, &Fonte::TODAS.map(Fonte::nome)));
        }
        let f = fonte_de(n);
        let mut faltam: Vec<char> = [&n.texto, &n.rotulo, &n.tecla].into_iter().chain(&n.abas).flat_map(|t| t.chars()).filter(|&c| !c.is_whitespace() && !tem_glifo(f, c)).collect();
        faltam.sort_unstable();
        faltam.dedup();
        if !faltam.is_empty() {
            self.falha(n, format!("a fonte {} não tem o desenho de {}. Tire do texto{}", f.nome(), faltam.iter().map(|c| format!("'{c}'")).collect::<Vec<_>>().join(", "), if f.cartaz() { " ou use a fonte media" } else { "" }));
        }
        f
    }

    /// Índice da cor pedida, já escolhida para se ler sobre o que está atrás.
    fn cor(&mut self, n: &No, papel: &str, faces: &[u8]) -> u8 {
        if let Some(c) = parse_hex(papel).filter(|_| papel.starts_with('#')) {
            return self.pal.ensure(c, 0.0);
        }
        self.c.papel(&self.pal, papel, faces).unwrap_or_else(|| {
            self.falha(n, format!("{}, ou #rrggbb", nao_existe("cor", papel, &PAPEIS)));
            self.c.texto
        })
    }

    /// Contorno de uma letra. No motor do jogo, letra e contorno são a mesma textura e a cor tinge os dois.
    fn contorno(&mut self, letra: u8) -> u8 {
        let (k, l) = (self.pal.rgb(self.c.k), self.pal.rgb(letra));
        let c: Rgb = std::array::from_fn(|i| ((k[i] as u32 * l[i] as u32 + 127) / 255) as u8);
        if (0..3).all(|i| c[i].abs_diff(k[i]) <= 6) { self.c.k } else { self.pal.ensure(c, 0.0) }
    }

    /// Contraste entre a letra e os pixels que a cercam: o décimo pior, que é onde a leitura falha.
    fn ler_contraste(&mut self, n: &No, letra: &Sprite, x: i32, y: i32, cor: u8, minimo: f32) {
        let mut v = vec![];
        for j in 0..letra.h as i32 {
            for i in 0..letra.w as i32 {
                if !letra.opaque(i, j) && N8.iter().any(|&(a, b)| letra.opaque(i + a, j + b)) {
                    let f = self.s.get(x + i, y + j);
                    if f != 0 {
                        v.push(contraste(&self.pal, cor, f));
                    }
                }
            }
        }
        v.sort_by(f32::total_cmp);
        let k = v.get(v.len() / 10).copied().unwrap_or(21.0);
        if k < minimo {
            let dica = if n.efeito == "contorno" || n.tipo != "texto" { "Use uma cor mais afastada da do fundo" } else { "Troque \"cor\" por \"texto\" ou use \"efeito\": \"contorno\"" };
            self.falha(n, format!("a letra tem contraste {k:.1} com o que está atrás; o mínimo é {minimo}. {dica}"));
        }
    }

    /// Escreve linhas numa caixa e confere se cabem. Devolve a cor usada e a da sombra.
    #[allow(clippy::too_many_arguments)]
    fn escrever(&mut self, n: &No, linhas: &[String], f: Fonte, r: Rect, efeito: &str, cor: u8, sombra: Option<u8>, minimo: f32) {
        let (ah, av) = (n.alinha.as_str(), n.vertical.as_str());
        let maior = linhas.iter().map(|l| largura(f, l)).max().unwrap_or(0);
        if maior > r.w() {
            let l = linhas.iter().max_by_key(|l| largura(f, l)).cloned().unwrap_or_default();
            self.falha(n, format!("o texto \"{l}\" não cabe: faltam {} px de largura (cabem {}). Encurte, aumente w{}", maior - r.w(), r.w(), if n.tipo == "texto" && !n.quebra { " ou use \"quebra\": true" } else { "" }));
        }
        let alto = linhas.len() as i32 * f.linha();
        let coube = maior <= r.w() && (alto <= r.h() || n.tipo != "texto");
        if alto > r.h() && n.tipo == "texto" {
            self.falha(n, format!("o texto tem {} linha{} e só cabe{} {}: faltam {} px de altura. Encurte ou aumente h para {alto}", linhas.len(), if linhas.len() > 1 { "s" } else { "" }, if r.h() / f.linha() > 1 { "m" } else { "" }, r.h() / f.linha(), alto - r.h()));
        }
        let y0 = r.y0 + match av { "meio" => (r.h() - alto) / 2, "base" => r.h() - alto, _ => 0 } + f.sobra().0;
        for (i, l) in linhas.iter().enumerate() {
            let w = largura(f, l);
            let (x, y) = (r.x0 + match ah { "centro" => (r.w() - w) / 2, "direita" => r.w() - w, _ => 0 }, y0 + i as i32 * f.linha());
            match efeito {
                "contorno" => { let k = self.contorno(cor); texto_contornado(&mut self.s, f, x, y, l, cor, k); }
                "sombra" => drop(texto(&mut self.s, f, x, y, l, cor, sombra)),
                _ => drop(texto(&mut self.s, f, x, y, l, cor, None)),
            }
            // Letra fora do lugar cai sobre outras coisas: o contraste só diz algo depois de caber.
            if !coube {
                continue;
            }
            // A mesma linha numa folha à parte diz quais pixels são letra.
            let mut m = Sprite::new((w + 2).max(1) as usize, f.linha() as usize + 2);
            texto(&mut m, f, 1, f.sobra().0 + 1, l, 1, None);
            self.ler_contraste(n, &m, x - 1, y - f.sobra().0 - 1, cor, minimo);
        }
    }

    /// Ícone pedido por `n`. Sem ele, a falha diz o motivo e uma interrogação marca o lugar no desenho.
    fn icone(&mut self, n: &No, nome: &str, lado: i32, r: Rect) -> Option<Sprite> {
        let achado = self.icones.get(&(nome.to_string(), lado)).cloned().or_else(|| (lado == 16).then(|| self.kit.peca(&format!("icone_{nome}"))).flatten());
        match self.motivos.get(nome) {
            Some(m) => self.falha(n, format!("item '{nome}': {m}")),
            None if achado.is_none() => self.falha(n, format!("não há ícone '{nome}' em {lado} px")),
            None => {}
        }
        if achado.is_none() {
            let f = Fonte::Media;
            texto_contornado(&mut self.s, f, (r.x0 + r.x1 - largura(f, "?")) / 2, (r.y0 + r.y1 - f.altura()) / 2, "?", self.c.perigo[4], self.c.k);
        }
        achado
    }

    /// Uma casa com o que houver dentro: ícone, recarga, quantidade e tecla.
    fn casa(&mut self, n: &No, p: &Posto, r: Rect, estado: &str) {
        self.kit.slot(&mut self.s, r, estado);
        let lado = lado_do_icone(r.w());
        if !p.item.is_empty() && estado != "bloqueado" {
            if let Some(i) = self.icone(n, &p.item, lado, r) {
                if i.w as i32 > r.w() - 4 || i.h as i32 > r.h() - 4 {
                    self.falha(n, format!("o ícone '{}' tem {}x{} e não cabe na casa de {}. Use casa de {} ou mais", p.item, i.w, i.h, r.w(), i.w.max(i.h) + 6));
                }
                self.s.blit(&i, r.x0 + (r.w() - i.w as i32) / 2, r.y0 + (r.h() - i.h as i32) / 2);
            }
        }
        // Recarga: a parte de cima fica escura e a cor volta de baixo para cima.
        let corte = ((r.h() - 6) as f32 * p.recarga.clamp(0.0, 1.0)).round() as i32;
        if corte > 0 {
            let mut mapa: BTreeMap<u8, u8> = BTreeMap::new();
            for y in r.y0 + 3..r.y0 + 3 + corte {
                for x in r.x0 + 3..r.x1 - 3 {
                    let v = self.s.get(x, y);
                    let e = *mapa.entry(v).or_insert_with(|| self.pal.nearest(self.pal.rgb(v).map(|c| (c as f32 * 0.42) as u8)));
                    self.s.set(x, y, e);
                }
            }
            for x in r.x0 + 3..r.x1 - 3 {
                self.s.set(x, r.y0 + 2 + corte, self.c.mol[4]);
            }
        }
        let f = if r.w() >= 56 { Fonte::Media } else { Fonte::Pequena };
        let claro = self.c.papel[3];
        if p.quantidade > 1 {
            let q = p.quantidade.to_string();
            let l = largura(f, &q);
            if l > r.w() - 6 {
                self.falha(n, format!("a quantidade {q} não cabe na casa de {}: faltam {} px", r.w(), l - r.w() + 6));
            }
            let k = self.contorno(claro);
            texto_contornado(&mut self.s, f, r.x1 - 3 - l, r.y1 - 4 - f.altura(), &q, claro, k);
        }
        if !p.tecla.is_empty() {
            let cor = self.c.papel(&self.pal, "ouro", &[self.c.k]).unwrap_or(claro);
            let k = self.contorno(cor);
            texto_contornado(&mut self.s, f, r.x0 + 4, r.y0 + 4, &p.tecla, cor, k);
        }
    }

    fn valor(&mut self, n: &No) -> f32 {
        if n.maximo <= 0.0 || n.valor < 0.0 || n.valor > n.maximo {
            self.falha(n, format!("valor {} e máximo {}: use máximo maior que 0 e valor de 0 até ele", n.valor, n.maximo));
        }
        n.valor / n.maximo.max(1e-6)
    }

    fn no(&mut self, n: &mut No, r: Rect, atras: &Atras) {
        let f = self.fonte(n);
        match n.tipo.as_str() {
            "grupo" => {
                let mut util = r;
                let mut dentro = Atras { peca: atras.peca.clone(), faces: atras.faces.clone() };
                if !n.peca.is_empty() {
                    self.peca(n, &n.peca, &n.estado, r);
                    let m = self.kit.conteudo(&n.peca);
                    util = Rect { x0: r.x0 + m[0], y0: r.y0 + m[1], x1: r.x1 - m[2], y1: r.y1 - m[3] };
                    if let Some(l) = self.c.faces(&n.peca, &n.estado) {
                        dentro = Atras { peca: n.peca.clone(), faces: l };
                    }
                }
                let mut filhos = std::mem::take(&mut n.filhos);
                self.irmaos(&mut filhos, r, util, &n.nome, &dentro);
                n.filhos = filhos;
            }
            "peca" => self.peca(n, &n.peca, &n.estado, r),
            "texto" => self.texto(n, r, f, atras),
            "botao" => {
                let estado = if n.estado.is_empty() { "normal" } else { &n.estado };
                self.peca(n, "botao", estado, r);
                if estado == "foco" {
                    self.kit.painel(&mut self.s, "realce", Rect { x0: r.x0 - 2, y0: r.y0 - 2, x1: r.x1 + 2, y1: r.y1 + 2 });
                }
                // Sem sombra: botão de motor de jogo não tem, e a tela tem de sair igual lá.
                let cor = self.c.texto_botao(&self.pal, estado);
                n.rgb = hex(self.pal.rgb(cor));
                let desce = if estado == "pressionado" { 3 } else { 0 };
                let q = Rect { x0: r.x0 + 8, y0: r.y0 + 2 + desce, x1: r.x1 - 8, y1: r.y1 - 8 + desce };
                let meio = No { alinha: "centro".into(), vertical: "meio".into(), ..n.clone() };
                self.escrever(&meio, std::slice::from_ref(&n.texto), f, q, "liso", cor, None, if estado == "desativado" { 3.0 } else { 4.5 });
            }
            "slot" => {
                let p = Posto { item: n.icone.clone(), quantidade: n.quantidade, tecla: n.tecla.clone(), recarga: n.recarga };
                let estado = if !n.estado.is_empty() { n.estado.as_str() } else if n.icone.is_empty() { "vazio" } else { "ocupado" };
                if !["vazio", "ocupado", "selecionado", "bloqueado"].contains(&estado) {
                    return self.falha(n, nao_existe("estado", estado, &["vazio", "ocupado", "selecionado", "bloqueado"]));
                }
                self.casa(n, &p, r, estado);
            }
            "grade" => self.grade(n, r),
            "barra" => {
                let estilos = ["vida", "mana", "vigor", "xp", "chefe"];
                let estilo = if n.estilo.is_empty() { "vida" } else { &n.estilo };
                if !estilos.contains(&estilo) {
                    self.falha(n, nao_existe("estilo", estilo, &estilos));
                }
                let v = self.valor(n);
                barra(&mut self.s, self.kit, estilo, r, v, n.dano / n.maximo.max(1e-6));
                if !n.rotulo.is_empty() {
                    let meio = No { alinha: "centro".into(), vertical: "meio".into(), ..n.clone() };
                    let folga = if estilo == "chefe" { 26 } else { 4 };
                    let q = Rect { x0: r.x0 + folga, x1: r.x1 - folga, ..r };
                    let cor = self.c.papel[3];
                    self.escrever(&meio, std::slice::from_ref(&n.rotulo), f, q, "contorno", cor, None, 4.5);
                    n.rgb = hex(self.pal.rgb(cor));
                }
            }
            "marcas" => {
                self.valor(n);
                crate::marcas(&mut self.s, self.kit, &n.estilo, r.x0, r.y0, n.valor, n.maximo);
            }
            "imagem" => self.imagem(n, r),
            "icone" => {
                if let Some(i) = self.icone(n, &n.icone, r.w(), r) {
                    if (i.w as i32, i.h as i32) != (r.w(), r.h()) {
                        self.falha(n, format!("o ícone '{}' tem {}x{} e o nó pede {}x{}: ícone não se amplia. Mude w e h", n.icone, i.w, i.h, r.w(), r.h()));
                    }
                    self.s.blit(&i, r.x0, r.y0);
                }
            }
            "caixa" => {
                let p = peca_da_caixa(n);
                let (nome, estado) = p.split_once(':').unwrap_or((&p, ""));
                self.peca(n, nome, estado, r);
            }
            "deslizante" => {
                let v = self.valor(n);
                crate::deslizante(&mut self.s, self.kit, r, v, n.estado == "foco");
            }
            "abas" => {
                if !(0..n.abas.len().max(1) as i32).contains(&n.ativa) {
                    self.falha(n, format!("ativa: {} não existe; são {} abas, contando do 0", n.ativa, n.abas.len()));
                }
                let mut x = r.x0;
                for (i, (t, w)) in n.abas.clone().iter().zip(larguras_das_abas(n, f)).enumerate() {
                    let ativa = i as i32 == n.ativa;
                    let q = Rect { x0: x, x1: x + w, ..r };
                    self.kit.painel(&mut self.s, if ativa { "aba:ativa" } else { "aba:inativa" }, q);
                    let faces = if ativa { vec![self.c.bot[1], self.c.bot[2]] } else { vec![self.c.fundo[1], self.c.fundo[3]] };
                    let cor = self.cor(n, if ativa { "claro" } else { "apagado" }, &faces);
                    let cor = if ativa { self.c.papel(&self.pal, "texto", &faces).unwrap_or(cor) } else { cor };
                    let meio = No { alinha: "centro".into(), vertical: "meio".into(), ..n.clone() };
                    self.escrever(&meio, std::slice::from_ref(t), f, Rect { x0: x + 4, y0: r.y0 + 3, x1: x + w - 4, y1: r.y1 }, "liso", cor, None, if ativa { 4.5 } else { 3.0 });
                    if ativa {
                        n.rgb = hex(self.pal.rgb(cor));
                    }
                    x += w + 2;
                }
            }
            "rolagem" => {
                if n.maximo < 1.0 || n.valor < 0.0 || n.valor > n.maximo - 1.0 {
                    self.falha(n, format!("valor {} e máximo {}: o máximo conta quantos trechos à vista existem (1 ou mais) e o valor vai de 0 a máximo - 1", n.valor, n.maximo));
                }
                crate::rolagem(&mut self.s, self.kit, r, n.valor, n.maximo);
            }
            "dica" => {
                let ponta = if n.estado == "solta" { 0 } else { 5 };
                let cima = n.estado == "cima";
                let q = Rect { y0: r.y0 + if cima { ponta } else { 0 }, y1: r.y1 - if cima { 0 } else { ponta }, ..r };
                self.kit.painel(&mut self.s, "dica", q);
                if ponta > 0 {
                    let x = (r.x0 + r.x1) / 2 - 5;
                    self.kit.painel(&mut self.s, if cima { "dica_ponta:cima" } else { "dica_ponta:baixo" }, Rect { x0: x, x1: x + 11, y0: if cima { r.y0 } else { q.y1 - 2 }, y1: r.y1 });
                }
                let faces = self.c.faces("dica", "").unwrap_or_default();
                let cor = self.cor(n, "texto", &faces);
                (n.rgb, n.rgb_sombra) = (hex(self.pal.rgb(cor)), hex(self.pal.rgb(self.c.sombra)));
                let l = linhas_de(n, f, r.w() - 14);
                self.escrever(n, &l, f, Rect { x0: q.x0 + 7, y0: q.y0 + 3, x1: q.x1 - 7, y1: q.y1 - 3 }, "sombra", cor, Some(self.c.sombra), 4.5);
            }
            "tecla" => {
                let estado = if n.estado.is_empty() { "normal" } else { &n.estado };
                self.peca(n, "tecla", estado, r);
                let desce = if estado == "pressionada" { 2 } else { 0 };
                let meio = No { alinha: "centro".into(), ..n.clone() };
                let cor = self.c.tinta;
                self.escrever(&meio, std::slice::from_ref(&n.texto), f, Rect { x0: r.x0 + 3, y0: r.y0 + 1 + desce, x1: r.x1 - 3, y1: r.y1 }, "liso", cor, None, 4.5);
                n.rgb = hex(self.pal.rgb(cor));
            }
            t => self.falha(n, nao_existe("tipo", t, &crate::no::TIPOS.map(|t| t.0))),
        }
    }

    fn texto(&mut self, n: &mut No, r: Rect, f: Fonte, atras: &Atras) {
        let l = linhas_de(n, f, r.w());
        for (campo, valor, aceita) in [("alinha", &n.alinha, &["esquerda", "centro", "direita"]), ("vertical", &n.vertical, &["topo", "meio", "base"]), ("efeito", &n.efeito, &["liso", "sombra", "contorno"])] {
            if !valor.is_empty() && !aceita.contains(&valor.as_str()) {
                self.falhas.push(Falha { no: n.nome.clone(), erro: nao_existe(campo, valor, aceita) });
            }
        }
        if f.cartaz() {
            // Letra de cartaz já traz degradê e contorno: a cor escolhe só a rampa.
            let rampa: [u8; 6] = tons(&self.pal, if ["ruim", "vida"].contains(&n.cor.as_str()) { "perigo" } else { "letreiro" });
            let k = self.c.k;
            let maior = l.iter().map(|l| largura(f, l)).max().unwrap_or(0);
            if maior > r.w() {
                self.falha(n, format!("o título não cabe: faltam {} px de largura (cabem {}). Encurte, use \"quebra\": true ou a fonte media", maior - r.w(), r.w()));
            }
            if l.len() as i32 * f.linha() > r.h() {
                self.falha(n, format!("o título tem {} linhas: aumente h para {}", l.len(), l.len() as i32 * f.linha()));
            }
            for (i, t) in l.iter().enumerate() {
                let w = largura(f, t);
                let x = r.x0 + match n.alinha.as_str() { "centro" => (r.w() - w) / 2, "direita" => r.w() - w, _ => 0 };
                cartaz(&mut self.s, f, x, r.y0 + f.sobra().0 + i as i32 * f.linha(), t, &rampa, k);
            }
            n.rgb = "#ffffff".into();
            return;
        }
        let faces = if n.efeito == "contorno" { vec![self.c.k] } else { atras.faces.clone() };
        let cor = self.cor(n, &n.cor.clone(), &faces);
        let sombra = self.c.sombra_de(&self.pal, &atras.peca, cor, &faces).filter(|_| n.efeito == "sombra");
        n.rgb = hex(self.pal.rgb(cor));
        n.rgb_sombra = sombra.map_or(String::new(), |s| hex(self.pal.rgb(s)));
        self.escrever(n, &l, f, r, &n.efeito, cor, sombra, 4.5);
    }

    fn grade(&mut self, n: &No, r: Rect) {
        let casas = n.colunas * n.linhas;
        if n.itens.len() as i32 > casas {
            self.falha(n, format!("{} itens para {casas} casas ({}x{}). Aumente linhas para {} ou tire itens", n.itens.len(), n.colunas, n.linhas, (n.itens.len() as i32 + n.colunas - 1) / n.colunas));
        }
        for (campo, i) in n.selecionado.iter().map(|&i| ("selecionado", i)).chain(n.trancados.iter().map(|&i| ("trancados", i))) {
            if !(0..casas).contains(&i) {
                self.falha(n, format!("{campo}: a casa {i} não existe; vão de 0 a {}", casas - 1));
            }
        }
        for i in 0..casas {
            let (x, y) = (r.x0 + i % n.colunas * (n.lado + n.espaco), r.y0 + i / n.colunas * (n.lado + n.espaco));
            let p = n.itens.get(i as usize).cloned().unwrap_or_default();
            let estado = if n.trancados.contains(&i) { "bloqueado" } else if n.selecionado == Some(i) { "selecionado" } else if p.item.is_empty() { "vazio" } else { "ocupado" };
            self.casa(n, &p, Rect { x0: x, y0: y, x1: x + n.lado, y1: y + n.lado }, estado);
        }
    }

    fn imagem(&mut self, n: &No, r: Rect) {
        match (self.motivos.get(&n.arquivo), self.imagens.contains_key(&n.arquivo)) {
            (Some(m), _) => self.falha(n, m),
            (None, false) => self.falha(n, format!("não achei a imagem '{}'", n.arquivo)),
            _ => {}
        }
        let Some(i) = self.imagens.get(&n.arquivo) else { return };
        let [x, y, w, h] = n.recorte.unwrap_or([0, 0, i.w as i32, i.h as i32]);
        let (iw, ih) = (i.w as i32, i.h as i32);
        if x < 0 || y < 0 || x + w > iw || y + h > ih {
            return self.falha(n, format!("recorte {x},{y},{w},{h} passa da imagem, que tem {iw}x{ih}"));
        }
        let q = i.crop(Rect { x0: x, y0: y, x1: x + w, y1: y + h });
        if (w, h) != (r.w(), r.h()) {
            self.falha(n, format!("a imagem tem {w}x{h} e o nó pede {}x{}: imagem não se amplia. Mude w e h, ou use \"recorte\": [x, y, {}, {}]", r.w(), r.h(), r.w().min(iw), r.h().min(ih)));
        }
        self.s.blit(&q, r.x0, r.y0);
    }
}
