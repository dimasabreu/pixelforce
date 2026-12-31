//! Tabela única de comandos. Dela saem o parser da linha de comando, a ajuda e os
//! esquemas das ferramentas MCP, então pessoa e IA enxergam sempre os mesmos parâmetros.

use serde_json::{json, Map, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tipo {
    Texto,
    Inteiro,
    Numero,
    /// Liga/desliga: na linha de comando não consome o próximo argumento.
    Flag,
    /// Texto no formato "a,b,c"; arquivos JSON também podem trazer lista ou objeto.
    Livre,
    /// Como `Livre`, mas na linha de comando aceita vários argumentos: `a b c` vale "a,b,c".
    Varios,
    /// Lista de operações, ou caminho de um .json que a contenha.
    Ops,
}

pub struct Par {
    /// Nome longo com hífen ("sem-contorno"); a chave JSON usa sublinhado.
    pub nome: &'static str,
    pub tipo: Tipo,
    pub obrig: bool,
    pub ajuda: &'static str,
    /// Valores aceitos (vazio = livre).
    pub opcoes: &'static [&'static str],
}

pub struct Comando {
    pub nome: &'static str,
    pub resumo: &'static str,
    /// Texto para a IA: quando usar e o que fazer com o resultado.
    pub quando: &'static str,
    pub pos: &'static [Par],
    pub opts: &'static [Par],
    /// Não grava nada em disco.
    pub leitura: bool,
}

const fn op(nome: &'static str, tipo: Tipo, ajuda: &'static str) -> Par {
    Par { nome, tipo, obrig: false, ajuda, opcoes: &[] }
}
const fn ob(nome: &'static str, tipo: Tipo, ajuda: &'static str) -> Par {
    Par { nome, tipo, obrig: true, ajuda, opcoes: &[] }
}
const fn en(nome: &'static str, ajuda: &'static str, opcoes: &'static [&'static str]) -> Par {
    Par { nome, tipo: Tipo::Texto, obrig: false, ajuda, opcoes }
}

use Tipo::*;

const ARMAS: &str = "sword, greatsword, dagger, axe, spear, staff, bow, crossbow, shield, combinação com + (sword+shield), none ou rig (a da imagem). Sem ela, cada ataque escolhe a arma certa";
const LUZ: &str = "azimute,elevação[,força] em graus; 0 = frente, 90 = direita da tela; força 0 a 1 (padrão -40,50,0.6: de cima, à esquerda, como nos outros comandos)";
const CAMERA: &str = "giro,inclinação em graus (yaw,pitch; padrão 25,8)";
const PERFIL: &str = "Quanto golpes, quedas e voo viram de perfil para ler melhor: 0 a 1 (padrão 1)";
const ASSETS: &str = "Pasta com mocap/ e modelos/ (padrão: assets do projeto)";
const SEM_REDES: &str = "Não usa as redes neurais locais (máscara e pose); fica só com o método clássico";

/// As ações da biblioteca de movimento, na ordem dela (um teste compara as duas listas).
macro_rules! acoes {
    ($antes:literal, $depois:literal) => {
        concat!($antes, "idle, walk, run, jump, dodge, dodge_forward, dodge_left, dodge_right, roll, float, fly, attack_sword, attack_sword_2, attack_stab, attack_greatsword, attack_spin, attack_dagger, attack_spear, attack_bow, attack_crossbow, attack_pistol, attack_staff, attack_axe, attack_unarmed, attack_kick, cast, cast_raise, cast_long, cast_summon, block, hurt, death, throw, taunt", $depois)
    };
}
const GOLPES: &str = acoes!("Lista separada por vírgula, ou \"todas\" (padrão: idle,walk). attack = o golpe da arma que ele segura; attack_2 = o segundo golpe dela. Existem: ", "");

pub static COMANDOS: &[Comando] = &[
    Comando {
        nome: "analyze",
        resumo: "Entende a imagem: tamanho, se já é pixel art, grade, fundo, paleta, luz e se há uma pessoa.",
        quando: "Primeiro passo com qualquer imagem nova. Em 'sugestao' vem o comando a usar: criar com imagem para personagem de jogo em 8 direções, pixelize para lugar ou para animar só o lado que a imagem mostra.",
        pos: &[ob("imagem", Texto, "Caminho da imagem (png, jpg, webp, gif, bmp)")],
        opts: &[op("sem-redes", Flag, SEM_REDES), op("assets", Texto, ASSETS)],
        leitura: true,
    },
    Comando {
        nome: "pixelize",
        resumo: "Redesenha a imagem como pixel art indexada, com paleta fechada.",
        quando: "Depois do analyze, para lugar ou para animar um personagem só do lado que a imagem mostra. Para 8 direções use criar com imagem. Grava o PNG indexado, um .json ao lado (paleta com rampas e relatório) e uma prévia _x4.png. Olhe sempre a prévia: se o rosto ou a arma sumirem, aumente a altura; se houver ruído, reduza as cores; se sobrar fundo ou faltar um pedaço, use tirar e manter.",
        pos: &[ob("imagem", Texto, "Caminho da imagem de entrada")],
        opts: &[
            ob("saida", Texto, "PNG de saída (ex.: sprite.png)"),
            op("altura", Inteiro, "Altura do desenho em pixels nativos (personagem: 48 a 160; cena: 180 a 270). O arquivo de personagem sai com 1 px de margem de cada lado"),
            op("cores", Inteiro, "Máximo de cores da paleta (12 a 32 costuma bastar); cores quase iguais são fundidas"),
            en("modo", "auto decide sozinho; grid recupera pixel art ampliada; redraw redesenha imagem HD", &["auto", "grid", "redraw"]),
            op("cena", Flag, "A imagem é um cenário: não remove o fundo"),
            en("dither", "Pontilhado entre tons vizinhos (padrão: xadrez em cena, nenhum em personagem)", &["nenhum", "xadrez", "bayer2", "bayer4"]),
            op("paleta", Livre, "Paleta imposta: .json, .hex, sprite .png ou lista \"#rrggbb,#rrggbb\""),
            op("sem-contorno", Flag, "Não desenha contorno escuro"),
            op("saturacao", Numero, "Ganho de saturação antes de escolher a paleta (padrão 1.1)"),
            op("matiz", Numero, "Variação de matiz nas rampas: 0 = cores da foto, 1 = forte (padrão 0.5)"),
            op("simplificar", Numero, "Apaga textura menor que N pixels finais: 0 desliga, 0.6 a 1 para fotos (padrão 0.75; cena 0)"),
            op("mascara", Livre, "Polígono do personagem em fração da imagem, quando o fundo confunde: \"0.2,0.1;0.8,0.1;0.7,1;0.3,1\""),
            op("tirar", Livre, "Corrige a máscara automática: polígonos a apagar, em fração da imagem, separados por | (ex.: chão colado no pé \"0.7,0.8;1,0.8;1,1;0.7,1\")"),
            op("manter", Livre, "Corrige a máscara automática: polígonos que pertencem ao personagem (ex.: chifre ou ponta de arma que sumiu)"),
            op("recorte", Livre, "Usa só esta parte da imagem, em fração: x0,y0,x1,y1"),
            op("vivacidade", Numero, "Reaviva foto lavada: 0 = cores como estão, 1 = croma de sprite (padrão 0.7)"),
            op("sem-redes", Flag, SEM_REDES),
            op("assets", Texto, ASSETS),
        ],
        leitura: false,
    },
    Comando {
        nome: "rig",
        resumo: "Cria o esqueleto do sprite e a imagem de conferência.",
        quando: "Depois do pixelize, antes do animate. Olhe a conferência: cada junta deve cair em cima do ombro, cotovelo, joelho e pé certos. Corrija o rig.json à mão e rode de novo com o parâmetro rig para conferir sem perder a correção.",
        pos: &[ob("sprite", Texto, "Sprite .png gerado pelo pixelize")],
        opts: &[
            op("saida", Texto, "Arquivo rig.json a gravar"),
            op("conferir", Texto, "PNG de conferência com juntas, ossos e partes"),
            op("rig", Texto, "Rig já existente: só desenha a conferência, sem recalcular"),
            op("sem-redes", Flag, SEM_REDES),
            op("assets", Texto, ASSETS),
        ],
        leitura: false,
    },
    Comando {
        nome: "animate",
        resumo: "Anima o personagem e grava sheet, JSON no formato Aseprite e GIFs.",
        quando: "Com sprite e rig prontos. Comece com acoes \"idle,walk\" para validar o rig e só depois peça \"todas\". Em seguida rode lint no .json gerado.",
        pos: &[ob("sprite", Texto, "Sprite .png")],
        opts: &[
            ob("rig", Texto, "Arquivo rig.json"),
            ob("saida", Texto, "Pasta de saída"),
            op("nome", Texto, "Nome dos arquivos (padrão: nome do sprite)"),
            op("acoes", Livre, GOLPES),
            op("arma", Texto, ARMAS),
            op("luz", Livre, LUZ),
            op("camera", Livre, CAMERA),
            op("perfil", Numero, PERFIL),
            op("exagero", Numero, "1.0 = movimento original; pixel art pede 1.2 a 1.5 (padrão 1.2)"),
            op("quadros", Inteiro, "Número de quadros por ação (padrão: o da ação)"),
            op("assets", Texto, ASSETS),
        ],
        leitura: false,
    },
    Comando {
        nome: "skill",
        resumo: "Compõe uma magia inteira: conjura, projétil voa, acerta e o alvo leva o golpe.",
        quando: "Para ver personagem e efeito funcionando juntos antes de levar ao jogo, que usa os sheets separados. Com alvo, o outro personagem reage; sem alvo, o projétil estoura no ar.",
        pos: &[ob("sprite", Texto, "Quem lança: a pasta de um personagem de criar, bicho, volume ou modelo3d, com a ação cast; ou um sprite .png, com --rig")],
        opts: &[
            ob("elemento", Texto, "fogo, gelo, raio, arcano, veneno, sombra, sagrado, agua ou terra; com outra cor, fogo:azul ou gelo:#ff66cc"),
            ob("saida", Texto, "Pasta de saída: os sheets da magia, no tamanho do personagem e com o projétil nas 8 direções, e a cena em previas/, em GIF e em um PNG com os três tempos"),
            op("alvo", Texto, "Quem recebe: a pasta de outro personagem ou bicho, com a ação hurt; ou um sprite .png"),
            en("direcao", "Para onde a magia voa na cena (padrão: e)", &["s", "se", "e", "ne", "n", "no", "o", "so"]),
            op("rig", Texto, "rig.json de quem lança, quando é um sprite"),
            op("rig-alvo", Texto, "rig.json do alvo (padrão: rig.json ao lado do sprite dele)"),
            op("nome", Texto, "Nome dos arquivos (padrão: skill_<elemento>)"),
            op("arma", Texto, ARMAS),
            op("luz", Livre, LUZ),
            op("camera", Livre, CAMERA),
            op("perfil", Numero, PERFIL),
            op("assets", Texto, ASSETS),
        ],
        leitura: false,
    },
    Comando {
        nome: "luz",
        resumo: "Mostra o mesmo quadro com a luz dando a volta no personagem.",
        quando: "Para escolher o azimute da luz e conferir se o volume do rig está certo: a sombra deve andar pelo corpo sem criar manchas.",
        pos: &[ob("sprite", Texto, "Sprite .png")],
        opts: &[
            ob("rig", Texto, "Arquivo rig.json"),
            ob("saida", Texto, "Pasta de saída"),
            op("nome", Texto, "Nome dos arquivos (padrão: <sprite>_luz)"),
            op("passos", Inteiro, "Posições da luz entre -120 e 120 graus (padrão 16)"),
            op("forca", Numero, "Força da luz, de 0 a 1 (padrão 1)"),
            op("camera", Livre, CAMERA),
            op("assets", Texto, ASSETS),
        ],
        leitura: false,
    },
    Comando {
        nome: "camera",
        resumo: "Mostra a mesma ação vista de vários giros de câmera, lado a lado.",
        quando: "Para escolher o ângulo de câmera do jogo antes de gerar todas as ações.",
        pos: &[ob("sprite", Texto, "Sprite .png")],
        opts: &[
            ob("rig", Texto, "Arquivo rig.json"),
            ob("saida", Texto, "Pasta de saída"),
            op("nome", Texto, "Nome dos arquivos (padrão: <sprite>_camera)"),
            op("acao", Texto, "Ação a mostrar (padrão: walk)"),
            op("giros", Livre, "Até 8 ângulos em graus (padrão: -45,0,45)"),
            op("arma", Texto, ARMAS),
            op("luz", Livre, LUZ),
            op("assets", Texto, ASSETS),
        ],
        leitura: false,
    },
    Comando {
        nome: "criar",
        resumo: "Cria um personagem a partir de palavras: raça, corpo, cabelo, roupa, armadura e arma. Sai em 8 direções, animado e conferido.",
        quando: "Quando o pedido é um texto (\"anão de barba ruiva com cota de malha, capa verde e machado\"), e também quando é uma foto ou um desenho de uma pessoa que precisa andar em 8 direções: olhe a imagem, descreva-a na frase e passe --imagem. Sem parâmetros, lista raças, peças de roupa, armas, cores e cortes de cabelo. A resposta traz aprovado e, se for false, conserto com o que mudar. Grava pedido.json (mude e rode de novo), modelo.json (ajuste fino com volume) e um sheet por ação.",
        pos: &[op("pedido", Livre, "Uma frase (\"maga elfa de cabelo branco, robe roxo e cajado\"), ou arquivo .json, ou o JSON em texto com os mesmos campos das opções; o que vier nas opções vale mais")],
        opts: &[
            op("saida", Texto, "Pasta de saída, uma por personagem"),
            op("imagem", Texto, "Foto ou desenho de uma pessoa, de frente e de preferência de corpo inteiro: descreva em 'pedido' o que se vê (raça ou ofício, roupa, arma) e as cores saem dela, peça por peça. Cor escrita na frase vale mais"),
            op("nome", Texto, "Prefixo dos arquivos (padrão: nome da pasta)"),
            en("raca", "Corpo, rosto e cores de partida (padrão: humano)", RACAS),
            en("genero", "Corpo e traços de mulher em qualquer raça (padrão: os da raça)", &["feminino", "masculino"]),
            op("altura", Numero, "Dos pés ao alto da cabeça, em pixels nativos. Padrão: a da raça, para o elenco sair em escala (humano 110, anao 88, goblin 83, orc 121). 48 a 160 é o comum"),
            op("cabecas", Numero, "Quantas cabeças de altura. Deixe sem dizer: o padrão, perto de 3,5, é a proporção do estilo da casa e deixa o rosto legível. 2,6 = cabeçudo; acima de 4,5 a cabeça fica pequena"),
            en("porte", "Estilo do corpo. medio já é robusto e serve para quase todos (padrão). forte = ombro e braço largos; robusto = largo por inteiro; atarracado = baixo de perna, cabeça grande; esguio = comprido; magro só para quem deve parecer fraco", &["magro", "medio", "atletico", "forte", "gordo", "esguio", "robusto", "atarracado"]),
            en("cabelo", "Corte de cabelo (padrão: o da raça)", &["careca", "raspado", "curto", "medio", "longo", "rabo", "coque", "trancas", "moicano", "espetado", "afro"]),
            en("franja", "Franja (padrão: a que combina com o corte)", &["nenhuma", "reta", "lateral", "dividida", "cobre_olho"]),
            en("barba", "Barba (padrão: a da raça)", &["nenhuma", "curta", "bigode", "cavanhaque", "cheia", "longa", "trancada"]),
            op("roupa", Livre, "Peças separadas por vírgula, cada uma peca, peca:cor ou peca:cor:detalhe. Ex.: \"cota,capa:verde:ouro,calca,botas\""),
            op("sem", Livre, "Partes da raça que este não tem: cauda, chifres, garras, cascos, crista"),
            op("arma", Texto, "Mão direita: espada, montante, katana, cimitarra, florete, adaga, adagas, machado, machado_grande, martelo, maca, clava, chave_inglesa, lanca, tridente, alabarda, foice, cajado, cetro, varinha, bengala, vassoura, vara_pesca, alaude, arco, besta, pistola, mosquete, fuzil, picareta, tocha ou nenhuma. Arma fora da lista: descreva-a em formas (item --descreve <a mais parecida> -o arma.json) e passe o arquivo"),
            op("escudo", Texto, "Mão esquerda: escudo, redondo, torre, livro, chama, frasco, lanterna, archote (tocha com a arma na outra mão), gancho ou nenhum; ou um .json de item --descreve"),
            op("cores", Livre, "\"capa=vermelho,cabelo=#cc5a2c\": uma peça que ele veste, ou um papel: pele, claro (focinho e barriga), olhos, cabelo, barba, principal, secundaria, detalhe, couro, metal, madeira, magia, arma (lâmina ou cabeça), guarda, cabo, escudo, aro (borda do escudo). Cor: nome ou #rrggbb"),
            en("rastro", "Do que é o risco do golpe (padrão: o da arma; pancada = riscos finos, de arma sem corte)", &["aco", "pancada", "fogo", "gelo", "raio", "arcano", "aura", "fumaca", "nao"]),
            op("cabeca", Livre, "Ajuste fino do rosto em JSON: {\"olhos\":{\"cor\":\"#226fd6\"},\"boca\":\"sorriso\",\"orelhas\":\"elfo\"}"),
            op("acoes", Livre, acoes!("auto = parado, andar, correr, pular, golpes da arma, esquiva, dano e morte (padrão); \"todas\"; ou lista separada por vírgula. attack = o golpe da arma que ele segura; attack_2 = o segundo golpe dela. Existem: ", "")),
            op("direcoes", Livre, "quantas (1, 4 ou 8) ou quais: s, se, e, ne, n, no, o, so (padrão: as 8)"),
            op("inclinacao", Numero, "Câmera: 0 = de lado, 20 = levemente de cima (padrão), 45 = RPG visto de cima"),
            op("luz", Livre, "azimute,elevação em graus; 0 = da câmera, 90 = direita da tela (padrão -40,50)"),
            op("giratoria", Flag, "Gera também a volta completa em 24 ângulos"),
            op("so-ficha", Flag, "Grava só pedido.json e modelo.json, sem desenhar"),
            op("exagero", Numero, "1.0 = movimento original; pixel art pede 1.2 a 1.5 (padrão 1.2)"),
            op("quadros", Inteiro, "Número de quadros por ação (padrão: o da ação)"),
            op("assets", Texto, ASSETS),
        ],
        leitura: false,
    },
    Comando {
        nome: "item",
        resumo: "Desenha ícones de inventário a partir de nomes: armas, poções, comida, tesouro, materiais, roupas e símbolos.",
        quando: "Para itens, loot, inventário e lojas. Peça todos de uma vez: saem com a mesma luz, o mesmo contorno e uma paleta só, um PNG por item mais a folha com JSON. Sem parâmetros, lista os itens. A resposta traz aprovado e, se for false, conserto.",
        pos: &[op("itens", Livre, "Itens separados por vírgula, em palavras (\"anel de ouro, espada flamejante, poção verde\") ou nome:cor:detalhe (\"escudo:azul:ouro\")")],
        opts: &[
            op("saida", Texto, "Pasta de saída"),
            op("modelo", Livre, "Itens fora do catálogo, descritos em formas: caminho de um .json (ou o próprio JSON) com {\"nome\", \"formas\"}"),
            op("descreve", Livre, "Mostra a receita de um item do catálogo em JSON, para copiar e mudar. Ex.: espada:vermelho. Com --saida, grava o arquivo. Arma e escudo descritos vão também à mão: criar --arma arquivo.json"),
            op("nome", Texto, "Prefixo da folha (padrão: nome da pasta)"),
            op("tamanho", Inteiro, "Lado do ícone em px, de 12 a 256 (padrão 32; 16, 24, 32 e 48 são os comuns)"),
            op("colunas", Inteiro, "Colunas da folha (padrão: folha quase quadrada)"),
            op("luz", Livre, "azimute,elevação em graus (padrão -40,50, de cima à esquerda)"),
        ],
        leitura: false,
    },
    Comando {
        nome: "bicho",
        resumo: "Cria uma criatura que não é humanoide (gosma, lobo, morcego, aranha, dragão...), animada em 8 direções e conferida.",
        quando: "Para monstros, animais e montarias. Sem parâmetros, lista as espécies. Personagem com corpo de gente (goblin, orc, zumbi, demônio) é com criar. A resposta traz aprovado e, se for false, conserto.",
        pos: &[op("pedido", Livre, "Uma frase (\"filhote de dragão azul com chifres\"), a espécie, ou um pedido .json")],
        opts: &[
            op("saida", Texto, "Pasta de saída, uma por criatura"),
            op("nome", Texto, "Prefixo dos arquivos (padrão: nome da pasta)"),
            op("altura", Numero, "Altura em px: da cernelha nos quadrúpedes, total nos demais. Padrão da espécie, para um humano de 110 px"),
            op("cores", Livre, "papel=cor separados por vírgula: corpo=preto,barriga=cinza,olhos=vermelho. Os papéis de cada espécie estão no catálogo"),
            en("porte", "Corpo da criatura (padrão: o normal da espécie)", &["magro", "normal", "forte", "gordo"]),
            en("nivel", "elite e chefe mudam tamanho, silhueta e marcas", &["comum", "elite", "chefe"]),
            op("com", Livre, "Adornos a mais: chifres, espinhos, coroa, marcas, cicatriz, asas, sela, coleira, juba"),
            op("sem", Livre, "O que tirar da espécie: chifres, juba, crina, crista, asas, cauda, presas, sela, coleira, listras, manchas..."),
            op("acoes", Livre, "auto = todas as da espécie (padrão); ou lista: idle,walk,run,attack,hurt,death"),
            op("direcoes", Livre, "quantas (1, 4 ou 8) ou quais: s, se, e, ne, n, no, o, so (padrão: as 8)"),
            op("inclinacao", Numero, "Câmera: 0 = de lado, 20 = padrão, 35 = mais de cima"),
            op("luz", Livre, "az,el em graus (padrão -40,50 = de cima, à esquerda)"),
            op("exagero", Numero, "Tamanho dos gestos: 1 = normal, 0,5 = contido, 1,5 = cartum"),
            op("quadros", Inteiro, "Quadros por ação, no lugar dos de cada uma"),
            op("descreve", Livre, "Espécie ou frase: mostra a receita em JSON (com saida .json, grava) para mudar e desenhar com modelo"),
            op("modelo", Livre, "Receita própria: um .json tirado de descreve, com medidas, partes, olhos e cores"),
        ],
        leitura: false,
    },
    Comando {
        nome: "exportar",
        resumo: "Junta personagens, itens, efeitos, mapas e telas num projeto da Godot que abre e roda.",
        quando: "Último passo, com tudo gerado e aprovado. Passe as pastas criadas pelos outros comandos: saem cenas (.tscn), animações e recursos (.tres), telas com tema, project.godot e uma cena que já roda: demo.tscn (mapa, personagens e HUD) ou vitrine.tscn, sem script. Cada arquivo é conferido contra a Godot 4.3 e o desenho das cenas é comparado com o original; também acusa arte reprovada e personagem fora da escala do mapa. aprovado false traz o conserto. como_usar diz como tocar cada coisa. Para levar um só à pasta dele, use motor no próprio comando que gera.",
        pos: &[ob("pastas", Varios, "Uma pasta com tudo dentro, ou as pastas criadas por criar, bicho, item, modelo3d, volume, animate, vfx, skill, mapa, paisagem e ui")],
        opts: &[
            ob("saida", Texto, "Pasta do projeto. Dentro de um projeto que já existe, entram só os arquivos de arte"),
            op("nome", Texto, "Nome do projeto (padrão: nome da pasta)"),
            op("sem-demo", Flag, "Não cria project.godot nem demo.tscn"),
        ],
        leitura: false,
    },
    Comando {
        nome: "volume",
        resumo: "Desenha um personagem descrito em formas 3D (JSON), em 8 direções, já animado.",
        quando: "Quando o jogo precisa de costas, perfil ou 8 direções, ou quando não há imagem de partida: você escreve o corpo em modelo.json (formas presas a ossos, com rampas de cor) e recebe pixel art animada. Leia guide volumetrico e copie um characters/*_3d/modelo.json como base. Gera um sheet por ação, com uma linha por direção.",
        pos: &[ob("modelo", Texto, "Arquivo modelo.json")],
        opts: &[
            ob("saida", Texto, "Pasta de saída"),
            op("nome", Texto, "Prefixo dos arquivos (padrão: nome da pasta do modelo)"),
            op("acoes", Livre, GOLPES),
            op("direcoes", Livre, "quantas (1, 4 ou 8) ou quais: s, se, e, ne, n, no, o, so (s = de frente para quem olha), ou graus. Padrão: as 8"),
            op("inclinacao", Numero, "Câmera: 0 = de lado, 20 = levemente de cima (padrão), 45 = RPG visto de cima"),
            op("luz", Livre, "azimute,elevação em graus; 0 = da câmera, 90 = direita da tela (padrão -40,50)"),
            op("giratoria", Flag, "Gera também a volta completa em 24 ângulos"),
            op("exagero", Numero, "1.0 = movimento original; pixel art pede 1.2 a 1.5 (padrão 1.2)"),
            op("quadros", Inteiro, "Número de quadros por ação (padrão: o da ação)"),
            op("assets", Texto, ASSETS),
        ],
        leitura: false,
    },
    Comando {
        nome: "modelo3d",
        resumo: "Transforma um modelo 3D (.glb, .gltf, .vrm, .obj) em pixel art animada, inteiro ou em peças de armadura.",
        quando: "Quando existe um modelo 3D. Sem --saida, só descreve o arquivo: objetos, ossos, movimentos e materiais. Com --separar, corta o modelo em capacete, peitoral, calças, luvas e botas, um sheet por peça, todos na mesma grade e no mesmo pivô, para o jogo trocar peça por peça. Para misturar arquivos e conjuntos, passe uma ficha .json (veja guide modelos3d). Modelo em .fbx ou .blend: exporte .glb pelo Blender.",
        pos: &[ob("arquivo", Texto, "Modelo .glb, .gltf, .vrm ou .obj, ou ficha .json de um conjunto de armaduras")],
        opts: &[
            op("saida", Texto, "Pasta de saída; sem ela, só inspeciona o arquivo"),
            op("nome", Texto, "Prefixo dos arquivos (padrão: nome do modelo)"),
            op("altura", Numero, "Altura em pixels nativos (padrão 110, a de uma pessoa comum em criar), com chapéu e tudo"),
            op("separar", Flag, "Uma camada por peça: corpo, capacete, peitoral, calças, luvas, botas e capa"),
            op("mao", Livre, "Objetos do arquivo que vão na mão (arma, escudo), pelo nome"),
            op("arma", Texto, "Arma do catálogo de criar para a mão: espada, katana, montante, adaga, machado, martelo, lanca, cajado, arco, tocha... (rode criar sem nada para a lista), ou um .json de item --descreve. do_modelo = a arma já faz parte da malha"),
            op("escudo", Texto, "Escudo do catálogo de criar (escudo, redondo, torre, livro, chama...), ou um .json de item --descreve"),
            op("acoes", Livre, acoes!("Lista separada por vírgula, ou \"todas\" (padrão: idle,walk). Aceita também os movimentos que vêm dentro do arquivo e \"parado\". attack = o golpe da arma que ele segura; attack_2 = o segundo golpe dela. Existem: ", "")),
            op("direcoes", Livre, "quantas (1, 4 ou 8) ou quais: s, se, e, ne, n, no, o, so (s = de frente para quem olha), ou graus. Padrão: as 8"),
            op("inclinacao", Numero, "Câmera: 0 = de lado, 20 = levemente de cima (padrão), 45 = RPG visto de cima"),
            op("luz", Livre, "azimute,elevação em graus; 0 = da câmera, 90 = direita da tela (padrão -40,50)"),
            op("preenche", Numero, "Luz de preenchimento: clareia rosto e peito, 0 (dramático) a 0.6 (chapado); padrão 0.28"),
            op("cabeca", Numero, "Tamanho da cabeça: sem isto cresce sozinha, até 1.5, quando os olhos não caberiam em pixels; 1 = exatamente a do modelo. No mesmo jogo que os de criar, use o valor de rosto.cabeca_para_combinar_com_criar da resposta"),
            en("rosto", "auto acha olhos, nariz e boca no modelo e os redesenha em cada direção (padrão); nao deixa só a conversão comum", &["auto", "nao"]),
            op("materiais", Inteiro, "Máximo de cores de base tiradas das texturas, 2 a 24 (padrão 8)"),
            op("tons", Inteiro, "Tons de cada rampa, 3 a 9 (padrão 5)"),
            op("gira", Livre, "Correção em graus x,y,z para modelo deitado ou de costas"),
            en("esqueleto", "auto cria um esqueleto pela forma do corpo quando o modelo humano veio sem ossos (padrão); forma cria mesmo que ele já tenha um; nao deixa como veio", &["auto", "forma", "nao"]),
            op("giratoria", Flag, "Gera também a volta completa em 24 ângulos"),
            op("exagero", Numero, "1.0 = movimento original; pixel art pede 1.2 a 1.5 (padrão 1.2)"),
            op("quadros", Inteiro, "Número de quadros por ação (padrão: o da ação)"),
            op("assets", Texto, ASSETS),
        ],
        leitura: false,
    },
    Comando {
        nome: "vestir",
        resumo: "Junta as peças escolhidas de um conjunto num sheet só.",
        quando: "Depois de modelo3d com peças. Mostra qualquer combinação de armaduras, inclusive de conjuntos diferentes, ou grava o personagem vestido para jogos que não empilham camadas.",
        pos: &[ob("conjunto", Texto, "Arquivo <nome>_conjunto.json gerado pelo modelo3d")],
        opts: &[
            ob("saida", Texto, "Pasta de saída"),
            op("pecas", Livre, "Peças vestidas, por nome (padrão: as do visual completo). \"nenhuma\" = só o corpo"),
            op("acoes", Livre, "Ações, por nome (padrão: todas as do conjunto)"),
            op("nome", Texto, "Prefixo dos arquivos (padrão: <conjunto>_vestido)"),
        ],
        leitura: false,
    },
    Comando {
        nome: "viva",
        resumo: "Põe movimento num cenário convertido: água, folhas, pétalas e brilho, em loop perfeito.",
        quando: "Depois de pixelize com cena. Olhe a imagem, marque as áreas de água, copa e céu em pixels nativos e diga as cores que podem se mexer (veja palette). Só troca pixels entre cores da paleta.",
        pos: &[ob("sprite", Texto, "Cenário .png gerado pelo pixelize")],
        opts: &[
            ob("regioes", Livre, "Arquivo .json, ou o JSON em texto: {\"quadros\":16,\"ms\":110,\"regioes\":[{\"tipo\":\"agua|folhas|petalas|cintila\",\"area\":[[x,y],...],\"cores\":[\"#rrggbb\"],\"forca\":1,\"n\":36,\"vento\":[-1.5,1]}]}"),
            ob("saida", Texto, "Pasta de saída"),
            op("nome", Texto, "Nome dos arquivos (padrão: <sprite>_viva)"),
            op("quadros", Inteiro, "Número de quadros do loop"),
            op("ms", Inteiro, "Duração de cada quadro"),
        ],
        leitura: false,
    },
    Comando {
        nome: "mapa",
        resumo: "Compõe um mapa visto de cima, com trilha, rio, ponte, platô, casas, árvores e colisão, pronto para o Tiled.",
        quando: "Para o cenário do jogo visto de cima. Sem parâmetros, lista biomas, elementos, letras, objetos e um modelo de exemplo. Todo mapa sai com um <nome>.mapa.json (uma letra por tile, mais objetos e pontos): edite e refaça com modelo. A resposta diz aprovado ou conserto, com o lugar e o que mudar.",
        pos: &[op("bioma", Texto, "campo, floresta, outono, neve, deserto, vila, cemiterio ou masmorra; ou uma frase: \"vila à noite, com poço, fogueira e 3 casas, sem feira\"")],
        opts: &[
            op("saida", Texto, "Pasta de saída"),
            op("nome", Texto, "Nome dos arquivos (padrão: mapa_<bioma>)"),
            op("com", Texto, "O que entra, no lugar do sorteio do bioma: elementos e objetos, com a quantidade se quiser: \"rio, ponte, 3 baus\" (\"padrao, feira\" soma ao sorteio)"),
            op("sem", Texto, "O que fica de fora, elemento ou objeto: \"rio, ruinas, placa\""),
            en("hora", "Hora do dia (padrão: dia). Fora do dia, fogueira, lampião, tocha e janela acendem", &["amanhecer", "dia", "entardecer", "noite"]),
            op("largura", Inteiro, "Largura em tiles, de 8 a 200 (padrão 44)"),
            op("altura", Inteiro, "Altura em tiles, de 8 a 200 (padrão 30)"),
            op("tile", Inteiro, "Lado do tile: 16, 24, 32 ou 48 (padrão 48, para personagem de 110 px)"),
            op("semente", Inteiro, "Outra semente, outro mapa (padrão 7)"),
            op("modelo", Livre, "Refaz o mapa descrito: arquivo .mapa.json ou o JSON em texto"),
            op("objetos", Texto, "Só os objetos, soltos, sem mapa: \"carvalho,casa\" ou tudo"),
        ],
        leitura: false,
    },
    Comando {
        nome: "paisagem",
        resumo: "Desenha uma paisagem lateral em camadas de parallax, animada.",
        quando: "Para fundo de jogo de plataforma ou tela de título sem imagem de partida. Sem parâmetros, lista temas, marcos, árvores e o que dá para tirar. Grava a composição animada e cada camada em PNG, que emenda na horizontal, com o seu fator de parallax. A resposta traz aprovado.",
        pos: &[op("tema", Texto, "Uma frase (\"castelo na montanha à noite, com pinheiros, sem pássaros\") ou um tema: montanha, floresta, costa, deserto, ruinas")],
        opts: &[
            op("saida", Texto, "Pasta de saída"),
            en("hora", "Hora do dia (padrão: entardecer)", &["amanhecer", "dia", "entardecer", "noite"]),
            en("marco", "Construção em destaque (padrão: a do tema)", &["pagode", "castelo", "cabana", "moinho", "torre", "farol", "templo", "nenhum"]),
            en("arvore", "Árvore do primeiro plano, em montanha e ruinas", &["cerejeira", "carvalho", "pinheiro", "seca", "nenhuma"]),
            op("sem", Livre, "O que tirar, separado por vírgula: astro (sol ou lua), nuvens, passaros, petalas e as peças do tema"),
            op("chao", Inteiro, "Altura do chão firme por onde o personagem anda, de 20 px até metade da altura da tela. O padrão é sem chão. A frase \"com chão\" usa um quinto da altura da tela, com mínimo de 20 px. A ficha traz a linha dos pés em pisa_y"),
            op("nome", Texto, "Nome dos arquivos (padrão: paisagem_<tema>_<hora>)"),
            op("largura", Inteiro, "Largura em pixels (padrão 384)"),
            op("altura", Inteiro, "Altura em pixels (padrão 216)"),
            op("quadros", Inteiro, "Quadros do loop (padrão 8)"),
            op("semente", Inteiro, "Outra semente, outra composição: serra, astro, marco e árvore mudam de lugar (padrão 7)"),
        ],
        leitura: false,
    },
    Comando {
        nome: "ui",
        resumo: "Monta telas de jogo prontas (inventário, HUD, diálogo, loja, menu...) e grava o kit: peças 9-slice, ícones e fontes.",
        quando: "Para qualquer interface: HUD, inventário, diálogo, loja, menus. Sem parâmetros, lista temas, telas e os nós de uma tela em JSON. Com tela, grava o .png e o .tela.json, que se edita e volta por modelo. Só com o tema, grava o kit e uma tela de exemplo. A resposta traz aprovado e, se for false, conserto.",
        pos: &[op("tema", Texto, "Nome do tema (padrão sombrio); rode sem nada para ver a lista")],
        opts: &[
            op("tela", Livre, "Telas prontas, separadas por vírgula, ou todas: inventario, hud, dialogo, loja, menu, pausa, status, missoes, opcoes, fim_de_jogo, barra_de_chefe, hotbar"),
            op("saida", Texto, "Pasta de saída (com modelo, o padrão é a pasta dele)"),
            op("resolucao", Texto, "Largura x altura em pixels nativos (padrão 960x540, para personagem de 110 px; também 320x180, 384x216, 480x270, 640x360 e, em pé, 270x480)"),
            op("itens", Livre, "Itens nas casas, com a quantidade depois de dois-pontos: \"espada flamejante, poção de vida:5, chave\". Ou a pasta ou folha .json gravada pelo comando item"),
            op("dados", Livre, "Conteúdo das telas em JSON (arquivo ou texto): personagem, lugar, falas, preços, missões, barras e, em cena, quem mais aparece. Toda tela grava o seu em _dados.json, pronto para mudar. Texto do exemplo reprova; a palavra exemplo o aceita, para ver só o estilo"),
            op("titulo", Texto, "Nome do jogo no menu, ou título da janela nas outras telas"),
            op("retrato", Texto, "Quem aparece na tela: a pasta de um personagem ou criatura, uma frase (\"anão guerreiro de barba ruiva\", \"lobo cinza\") ou um .png em tamanho nativo"),
            op("slot", Inteiro, "Lado das casas de item em px, de 22 a 80 (o ícone sai desenhado nesse tamanho)"),
            op("cores", Livre, "Troca cores do tema: \"moldura=#8a5a30, fundo=#201810, destaque=#e0b040\". Também botao, fita, gema, papel, texto, vida, mana, vigor e xp"),
            op("fundo", Texto, "Atrás da tela: a pasta de um mapa ou de uma paisagem; uma frase, como \"mapa vila à noite\" (visto de cima) ou floresta:noite (de lado); cripta; uma cor #rrggbb ou um .png"),
            op("modelo", Livre, "Tela em JSON (.tela.json): refaz a imagem a partir dela, com o que você tiver mudado"),
            op("nome", Texto, "Nome dos arquivos (padrão: o da tela, e ui_<tema> para o kit)"),
            op("texto", Texto, "Escreve este texto num painel do tema (acentos do português incluídos)"),
            op("assets", Texto, ASSETS),
        ],
        leitura: false,
    },
    Comando {
        nome: "vfx",
        resumo: "Gera efeitos de skill (fogo, raio, golpe...) em sheet e GIF.",
        quando: "Para magias, impactos e rastros. Passe a paleta do personagem para o efeito combinar com ele. Sem nome, lista os efeitos.",
        pos: &[op("nome", Texto, "Efeitos separados por vírgula, pelo nome ou como se fala: \"bola de fogo, explosão de gelo, cura\"; só o elemento (\"fogo\") traz as três fases; \"todos\"; vazio lista os disponíveis")],
        opts: &[
            op("saida", Texto, "Pasta de saída"),
            op("cor", Texto, "Tinge o efeito: um elemento (veneno, sombra, sagrado, agua, terra, sangue, vento, fogo_azul), uma cor (roxo) ou #rrggbb. Para cada um: \"fogo_impacto:veneno,estocada:roxo\""),
            op("direcoes", Livre, "Para onde voa o projétil e corta o golpe: quantas (1, 4 ou 8) ou quais: s, se, e, ne, n, no, o, so. Cada uma é uma animação, desenhada de novo (fogo_projetil_ne). Explosão e aura não têm lado. Padrão: as 8"),
            op("paleta", Livre, "Sprite ou paleta a reaproveitar"),
            op("tamanho", Inteiro, "Lado do quadro em pixels, de 16 a 512 (padrão 88, para personagem de 110 px)"),
            op("quadros", Inteiro, "Número de quadros"),
            op("semente", Inteiro, "Semente do ruído (mesma semente = mesmo efeito)"),
        ],
        leitura: false,
    },
    Comando {
        nome: "lint",
        resumo: "Confere a entrega: uma pasta inteira num veredito só, ou um arquivo com cada defeito e a posição dele.",
        quando: "Antes de entregar, na pasta com tudo: aprovado é o veredito, conserto diz o que mudar e reprovados lista os arquivos. Num .png ou num sheet .json, depois de cada correção com paint: cada regra traz valor, limite e posições; corrija primeiro as de maior peso.",
        pos: &[ob("caminho", Texto, "Pasta (com as subpastas), PNG ou sheet .json")],
        opts: &[],
        leitura: true,
    },
    Comando {
        nome: "guide",
        resumo: "Base de conhecimento sobre pixel art, por tema ou por busca.",
        quando: "Antes de decidir paleta, luz, proporção, quadros por ação, tiles ou UI. Sem parâmetros devolve o índice; com buscar devolve só as seções que casam.",
        pos: &[op("tema", Texto, "Número ou nome do tema (ex.: 04, animacao, rules)")],
        opts: &[op("buscar", Texto, "Palavras a procurar (ex.: dithering)")],
        leitura: true,
    },
    Comando {
        nome: "dump",
        resumo: "Mostra o sprite em texto: 2 dígitos hex por pixel, \"..\" transparente.",
        quando: "Para ler pixels exatos antes de corrigir com paint. Use area para recortar só o rosto ou a mão e economizar texto.",
        pos: &[ob("sprite", Texto, "Sprite .png indexado")],
        opts: &[op("area", Livre, "x,y,largura,altura"), op("saida", Texto, "Grava também em .txt, que o load sabe ler")],
        leitura: false,
    },
    Comando {
        nome: "load",
        resumo: "Transforma texto (formato do dump) em sprite .png.",
        quando: "Para desenhar do zero pixel por pixel ou regravar um dump editado.",
        pos: &[op("arquivo", Texto, "Arquivo .txt no formato do dump")],
        opts: &[
            op("texto", Texto, "O próprio texto, no lugar do arquivo (linhas separadas por quebra de linha)"),
            ob("paleta", Livre, "Paleta: .json, .hex, sprite .png ou lista \"#rrggbb,#rrggbb\" (índices começam em 1)"),
            ob("saida", Texto, "PNG de saída"),
        ],
        leitura: false,
    },
    Comando {
        nome: "paint",
        resumo: "Edita o sprite pixel a pixel com uma lista de operações.",
        quando: "Para corrigir o que o lint apontou ou redesenhar detalhes. Operações: set{x,y,i} line{x0,y0,x1,y1,i} rect{x,y,w,h,i,vazado} fill{x,y,i} replace{de,para,area} ramp{area,passos} mirror{eixo_x,de} outline{i,dentro} stamp{x,y,texto} recolor{i,cor}. i = 0 apaga; recolor com i igual ao próximo índice livre cria uma cor.",
        pos: &[ob("sprite", Texto, "Sprite .png indexado")],
        opts: &[
            ob("ops", Ops, "Lista [{\"op\":\"set\",\"x\":3,\"y\":4,\"i\":2},...] ou caminho de um .json com ela"),
            ob("saida", Texto, "PNG de saída (pode ser o mesmo sprite)"),
        ],
        leitura: false,
    },
    Comando {
        nome: "palette",
        resumo: "Mostra a paleta e as rampas; gera rampa com variação de matiz.",
        quando: "Para saber que índice usar no paint. Com gerar, cria uma rampa em que a sombra puxa para o frio e a luz para o quente.",
        pos: &[op("sprite", Texto, "Sprite .png ou paleta .json")],
        opts: &[
            op("rampas", Flag, "Mostra só as rampas"),
            op("gerar", Texto, "Cor base \"#rrggbb\" da rampa nova"),
            op("passos", Inteiro, "Tons da rampa nova (padrão 5)"),
            op("matiz-sombra", Numero, "Matiz da sombra em graus Oklch (padrão 285, azul-roxo)"),
            op("matiz-luz", Numero, "Matiz da luz em graus Oklch (padrão 95, amarelo)"),
            op("desvio", Numero, "Desvio máximo de matiz em graus (padrão 25)"),
            op("nome", Texto, "Nome da rampa nova (padrão \"nova\")"),
            op("saida", Texto, "Grava a paleta resultante em .json"),
        ],
        leitura: false,
    },
    Comando {
        nome: "demo",
        resumo: "Processa todos os characters/*/character.json e monta a galeria.",
        quando: "Para regenerar tudo de uma vez depois de mudar opções dos personagens.",
        pos: &[],
        opts: &[op("saida", Texto, "Pasta de saída (padrão: out do projeto)"), op("raiz", Texto, "Pasta do projeto, que contém characters/ e assets/")],
        leitura: false,
    },
    Comando {
        nome: "gallery",
        resumo: "Monta a página index.html com tudo o que há na pasta de saída.",
        quando: "Depois de gerar ou regerar sheets, para uma pessoa ver as animações no navegador.",
        pos: &[op("pasta", Texto, "Pasta com os sheets; a página sai nela (padrão: out do projeto)")],
        opts: &[op("saida", Texto, "O mesmo que pasta")],
        leitura: false,
    },
];

pub fn achar(nome: &str) -> Option<&'static Comando> {
    COMANDOS.iter().find(|c| c.nome == nome)
}

pub fn chave(nome: &str) -> String {
    nome.replace('-', "_")
}

fn apelido(n: &str) -> &str {
    match n {
        "o" | "out" | "output" => "saida",
        "ações" => "acoes",
        "câmera" => "camera",
        n => n,
    }
}

/// Como a ficha, o inglês ou outro programa chamam a mesma opção. Só valem onde o nome da direita existe
/// e o da esquerda não.
const OUTROS_NOMES: &[(&str, &str)] = &[
    ("veste", "roupa"), ("roupas", "roupa"), ("pecas", "roupa"), ("clothes", "roupa"), ("outfit", "roupa"),
    ("acao", "acoes"), ("acoes", "acao"), ("action", "acoes"), ("actions", "acoes"), ("animacoes", "acoes"), ("animations", "acoes"),
    ("direcao", "direcoes"), ("direcoes", "direcao"), ("direction", "direcoes"), ("directions", "direcoes"),
    ("weapon", "arma"), ("armas", "arma"), ("shield", "escudo"), ("race", "raca"), ("hair", "cabelo"), ("beard", "barba"), ("gender", "genero"), ("sexo", "genero"),
    ("name", "nome"), ("image", "imagem"), ("foto", "imagem"), ("prompt", "pedido"), ("frase", "pedido"), ("descricao", "pedido"),
    ("light", "luz"), ("engine", "motor"), ("color", "cor"), ("colors", "cores"), ("cor", "cores"), ("palette", "paleta"), ("frames", "quadros"),
    ("height", "altura"), ("width", "largura"), ("size", "tamanho"), ("seed", "semente"), ("theme", "tema"), ("biome", "bioma"), ("screen", "tela"),
    ("title", "titulo"), ("level", "nivel"), ("without", "sem"), ("pitch", "inclinacao"), ("icons", "itens"), ("icones", "itens"), ("items", "itens"),
];

/// Opções que todo comando lê, porque valem em algum: `Comando::traduzir` acha o nome certo.
const EMPRESTADAS: &[&str] = &["assets", "altura", "largura", "tamanho", "resolucao"];

/// Comandos que sabem deixar a saída pronta para uma engine, com a opção que todos ganham.
/// As raças de `criar`, na ordem da tabela de `pf_volume`.
const RACAS: &[&str] = &["humano", "humana", "elfo", "elfa", "anao", "goblin", "orc", "morto", "demonio", "felino", "crianca", "gnomo", "halfling", "vampiro", "troll", "ogro", "mumia", "esqueleto", "golem", "robo", "lobisomem", "raposa", "urso", "leao", "tigre", "pantera", "gato", "cachorro", "rato", "coelho", "javali", "minotauro", "lagarto", "draconato", "passaro"];
const PARA_O_JOGO: &[&str] = &["criar", "item", "bicho", "volume", "modelo3d", "vestir", "animate", "vfx", "mapa", "ui"];
static MOTOR: Par = en("motor", "Escreve também os arquivos da engine na pasta de saída (Godot 4.3+: cenas .tscn e recursos .tres, já conferidos)", &["godot"]);

impl Comando {
    pub fn pars(&self) -> impl Iterator<Item = &'static Par> {
        self.pos.iter().chain(self.opcoes())
    }

    fn opcoes(&self) -> impl Iterator<Item = &'static Par> {
        self.opts.iter().chain(PARA_O_JOGO.contains(&self.nome).then_some(&MOTOR))
    }

    /// O nome que este comando dá à opção `n`, venha ela em inglês, com acento ou com o nome da ficha.
    fn nome_da_opcao(&self, n: &str) -> String {
        let n = apelido(n).replace('_', "-");
        let tem = |n: &str| self.pars().any(|p| p.nome == n);
        if tem(&n) || EMPRESTADAS.contains(&n.as_str()) {
            return n;
        }
        let limpo = pf_volume::limpar_nome(&n).replace('_', "-");
        if tem(&limpo) {
            return limpo;
        }
        OUTROS_NOMES.iter().find(|(de, para)| *de == limpo && (tem(para) || EMPRESTADAS.contains(para))).map_or(n, |x| x.1.to_string())
    }

    /// " Quis dizer 'x'?" quando a opção errada parece uma que existe.
    fn quis_dizer(&self, n: &str) -> String {
        let nomes: Vec<&'static str> = self.pars().map(|p| p.nome).collect();
        pf_volume::nome_parecido(n, &nomes).map_or(String::new(), |k| format!(" Quis dizer '{}'?", if k == "saida" { "-o" } else { k }))
    }

    pub fn uso(&self) -> String {
        let mut s = format!("pixelforce {}", self.nome);
        for p in self.pos {
            s += &if p.obrig { format!(" <{}>", p.nome) } else { format!(" [{}]", p.nome) };
        }
        for p in self.opcoes() {
            let nome = if p.nome == "saida" { "-o".to_string() } else { format!("--{}", p.nome) };
            let v = match p.tipo {
                Flag => String::new(),
                _ if !p.opcoes.is_empty() => format!(" {}", p.opcoes.join("|")),
                Inteiro => " N".into(),
                Numero => " 1.0".into(),
                _ => " X".into(),
            };
            s += &if p.obrig { format!(" {nome}{v}") } else { format!(" [{nome}{v}]") };
        }
        s
    }

    pub fn ajuda(&self) -> String {
        let mut s = format!("{}\n\nUso: {}\n\n", self.resumo, self.uso());
        for p in self.pars() {
            s += &format!("  {:<14} {}{}\n", p.nome, p.ajuda, if p.obrig { " (obrigatório)" } else { "" });
        }
        s + "\n" + self.quando + "\n"
    }

    /// Esquema JSON dos parâmetros, para o `tools/list` do MCP.
    pub fn esquema(&self) -> Value {
        let mut props = Map::new();
        let mut req = vec![];
        for p in self.pars() {
            let mut e = match p.tipo {
                Texto | Livre | Varios => json!({"type": "string"}),
                Inteiro => json!({"type": "integer"}),
                Numero => json!({"type": "number"}),
                Flag => json!({"type": "boolean"}),
                Ops => json!({"type": "array", "items": {"type": "object", "properties": {"op": {"type": "string",
                    "enum": ["set", "line", "rect", "fill", "replace", "ramp", "mirror", "outline", "stamp", "recolor"]}}, "required": ["op"]}}),
            };
            e["description"] = json!(p.ajuda);
            if !p.opcoes.is_empty() {
                e["enum"] = json!(p.opcoes);
            }
            props.insert(chave(p.nome), e);
            if p.obrig {
                req.push(chave(p.nome));
            }
        }
        json!({"type": "object", "properties": props, "required": req, "additionalProperties": false})
    }

    /// Troca o nome que outro comando usa para a mesma coisa pelo nome deste: quem decorou
    /// `--altura` em `criar` não erra em `item`, e quem fez a paisagem não erra em `ui`.
    fn traduzir(&self, m: &mut Map<String, Value>) -> Result<(), String> {
        let tem = |n: &str| self.pars().any(|p| p.nome == n);
        if !tem("assets") {
            m.remove("assets");
        }
        for (de, para) in [("tamanho", "altura"), ("altura", "tamanho"), ("tamanho", "resolucao")] {
            if !tem(de) && tem(para) && !tem("largura") && !m.contains_key(para) {
                if let Some(v) = m.remove(de) {
                    m.insert(para.into(), v);
                }
            }
        }
        if tem("resolucao") && (m.contains_key("largura") || m.contains_key("altura")) {
            let (Some(l), Some(a)) = (m.remove("largura"), m.remove("altura")) else {
                return Err(format!("{}: diga a largura e a altura juntas, ou resolucao \"640x360\"", self.nome));
            };
            let n = |v: Value| v.as_str().map(String::from).unwrap_or_else(|| v.to_string());
            m.insert("resolucao".into(), json!(format!("{}x{}", n(l), n(a))));
        }
        // Em mapa a largura é em tiles: ali "640x360" não quer dizer nada.
        if tem("largura") && !tem("tile") {
            for de in ["resolucao", "tamanho"] {
                let Some(v) = m.remove(de) else { continue };
                let par = v.as_str().and_then(|s| s.split_once(['x', 'X', '×'])).ok_or_else(|| format!("{}: {de} espera \"640x360\", veio {v}", self.nome))?;
                m.insert("largura".into(), json!(par.0));
                m.insert("altura".into(), json!(par.1));
            }
        }
        Ok(())
    }

    /// Confere nomes, tipos e obrigatórios, convertendo "64" em 64 quando faz sentido.
    pub fn normalizar(&self, v: &Value) -> Result<Value, String> {
        let vazio = Map::new();
        let m = match v {
            Value::Null => &vazio,
            Value::Object(m) => m,
            _ => return Err("os parâmetros devem ser um objeto JSON".into()),
        };
        let mut m = m.clone();
        self.traduzir(&mut m)?;
        let mut o = Map::new();
        for (k, v) in &m {
            let nome = self.nome_da_opcao(k);
            let p = self.pars().find(|p| p.nome == nome).ok_or_else(|| {
                let aceitos: Vec<String> = self.pars().map(|p| chave(p.nome)).collect();
                format!("{}: parâmetro desconhecido '{k}'.{} Aceitos: {}", self.nome, self.quis_dizer(k), aceitos.join(", "))
            })?;
            if !v.is_null() {
                o.insert(chave(p.nome), converter(p, v)?);
            }
        }
        for p in self.pars().filter(|p| p.obrig) {
            if !o.contains_key(&chave(p.nome)) {
                let nome = if p.nome == "saida" { "saida (-o)" } else { p.nome };
                return Err(format!("{}: falta {nome} — {}. Uso: {}", self.nome, p.ajuda, self.uso()));
            }
        }
        Ok(Value::Object(o))
    }
}

fn converter(p: &Par, v: &Value) -> Result<Value, String> {
    let erro = |esperado: &str| format!("{}: esperava {esperado}, veio {v}", p.nome);
    let r = match p.tipo {
        Texto => match v {
            Value::String(s) => json!(s),
            Value::Number(n) => json!(n.to_string()),
            _ => return Err(erro("texto")),
        },
        Inteiro => match v {
            Value::String(s) => json!(s.trim().parse::<i64>().map_err(|_| erro("número inteiro"))?),
            v => {
                let n = v.as_f64().filter(|n| n.fract() == 0.0).ok_or_else(|| erro("número inteiro"))?;
                json!(n as i64)
            }
        },
        Numero => match v {
            Value::String(s) => json!(s.trim().parse::<f64>().ok().filter(|n| n.is_finite()).ok_or_else(|| erro("número"))?),
            v => json!(v.as_f64().ok_or_else(|| erro("número"))?),
        },
        Flag => match v {
            Value::Bool(b) => json!(b),
            Value::String(s) => match s.as_str() {
                "true" | "sim" | "1" => json!(true),
                "false" | "nao" | "não" | "0" => json!(false),
                _ => return Err(erro("verdadeiro ou falso")),
            },
            _ => return Err(erro("verdadeiro ou falso")),
        },
        Livre | Varios | Ops => v.clone(),
    };
    if !p.opcoes.is_empty() {
        // "Anão" e "anao" são a mesma opção.
        let igual = r.as_str().map(pf_volume::limpar_nome).and_then(|r| p.opcoes.iter().find(|o| pf_volume::limpar_nome(o) == r));
        return igual.map(|o| json!(o)).ok_or_else(|| format!("{}: valor {v} não aceito; use {}", p.nome, p.opcoes.join(", ")));
    }
    Ok(r)
}

/// Linha de comando → (comando, parâmetros). Só as flags dispensam valor; qualquer outra
/// opção consome o argumento seguinte, mesmo que comece com "-" (ex.: `--luz -30,45`).
pub fn parse(argv: &[String]) -> Result<(&'static Comando, Value), String> {
    let nome = argv.first().ok_or("falta o comando; rode `pixelforce ajuda`")?;
    let cmd = achar(nome).ok_or_else(|| {
        let todos: Vec<&str> = COMANDOS.iter().map(|c| c.nome).chain(["mcp"]).collect();
        format!("comando desconhecido '{nome}'; use um destes: {}", todos.join(", "))
    })?;
    let mut m = Map::new();
    let mut pos = cmd.pos.iter();
    let mut it = argv[1..].iter();
    while let Some(a) = it.next() {
        let opcao = a.len() > 1 && a.starts_with('-') && !a[1..].starts_with(|c: char| c.is_ascii_digit() || c == '.');
        let (nome, v) = if opcao {
            let corpo = a.trim_start_matches('-');
            let (n, colado) = match corpo.split_once('=') {
                Some((n, v)) => (n, Some(v.to_string())),
                None => (corpo, None),
            };
            let n = cmd.nome_da_opcao(n);
            let tipo = match cmd.pars().find(|p| p.nome == n) {
                Some(p) => p.tipo,
                None if EMPRESTADAS.contains(&n.as_str()) => Texto,
                None => return Err(format!("opção desconhecida '{a}'.{} Uso: {}", cmd.quis_dizer(&n), cmd.uso())),
            };
            let v = match (tipo, colado) {
                (_, Some(v)) => json!(v),
                (Flag, None) => json!(true),
                _ => json!(it.next().ok_or_else(|| format!("a opção {a} precisa de um valor"))?),
            };
            (n, v)
        } else {
            let Some(p) = pos.next() else {
                // Só o último posicional pode se repetir.
                let u = cmd.pos.last().filter(|p| p.tipo == Varios).ok_or_else(|| format!("argumento a mais: '{a}'. Uso: {}", cmd.uso()))?;
                let antes = m.get(u.nome).and_then(Value::as_str).unwrap_or("").to_string();
                m.insert(chave(u.nome), json!(format!("{antes},{a}")));
                continue;
            };
            (p.nome.to_string(), json!(a))
        };
        if m.insert(chave(&nome), v).is_some() {
            return Err(format!("'{nome}' apareceu duas vezes"));
        }
    }
    Ok((cmd, cmd.normalizar(&Value::Object(m))?))
}

/// Lê "a,b,c", [a,b,c] ou {"nome": a}, na ordem de `nomes`.
pub fn numeros(v: &Value, nomes: &[&str]) -> Result<Vec<Option<f32>>, String> {
    let ruim = || format!("esperava \"{}\", veio {v}", nomes.join(","));
    let lista: Vec<Option<f32>> = match v {
        Value::String(s) => s.split(',').map(|t| t.trim().parse::<f32>().ok().filter(|n| n.is_finite()).map(Some).ok_or_else(ruim)).collect::<Result<_, _>>()?,
        Value::Array(a) => a.iter().map(|n| n.as_f64().map(|n| Some(n as f32)).ok_or_else(ruim)).collect::<Result<_, _>>()?,
        Value::Object(m) => {
            if m.keys().any(|k| !nomes.contains(&k.as_str())) {
                return Err(ruim());
            }
            nomes.iter().map(|n| m.get(*n).map(|x| x.as_f64().map(|x| x as f32).ok_or_else(ruim)).transpose()).collect::<Result<_, _>>()?
        }
        _ => return Err(ruim()),
    };
    if lista.len() > nomes.len() {
        return Err(ruim());
    }
    Ok((0..nomes.len()).map(|i| lista.get(i).copied().flatten()).collect())
}

/// Lê "a,b,c" ou ["a","b"].
pub fn lista(v: &Value) -> Result<Vec<String>, String> {
    let l: Vec<String> = match v {
        Value::String(s) => s.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect(),
        Value::Array(a) => a.iter().map(|t| t.as_str().map(|s| s.to_string()).ok_or_else(|| format!("esperava texto, veio {t}"))).collect::<Result<_, _>>()?,
        _ => return Err(format!("esperava lista de nomes, veio {v}")),
    };
    if l.is_empty() { Err("lista vazia".into()) } else { Ok(l) }
}

pub fn ajuda_geral() -> String {
    let mut s = String::from("PixelForce: transforma imagens em pixel art indexada e anima personagens para jogos.\n\nUso: pixelforce <comando> [opções]\n\n");
    for c in COMANDOS {
        s += &format!("  {:<9} {}\n", c.nome, c.resumo);
    }
    s + "  mcp       Servidor MCP por stdio, para IAs.\n\n--previa arquivo.png grava a imagem de conferência de qualquer comando que gere imagem.\nDetalhes: pixelforce ajuda <comando>\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Result<Value, String> {
        parse(&s.split(' ').map(String::from).collect::<Vec<_>>()).map(|r| r.1)
    }

    /// Quem lê a ajuda acha tudo o que existe, e só o que existe.
    #[test]
    fn as_listas_da_ajuda_sao_as_das_tabelas() {
        let par = |c: &str, o: &str| { let c = achar(c).unwrap(); c.opts.iter().chain(c.pos).find(|x| x.nome == o).unwrap_or_else(|| panic!("{} {o}", c.nome)) };
        assert_eq!(RACAS, pf_volume::nomes_das_racas());
        let sem_nada = |v: &[&str]| v.iter().filter(|x| !matches!(**x, "nenhum" | "nenhuma")).map(|x| x.to_string()).collect::<Vec<_>>();
        for (o, tabela) in [("marco", pf_map::MARCOS), ("arvore", pf_map::ARVORES)] {
            assert_eq!(sem_nada(par("paisagem", o).opcoes), sem_nada(&tabela.iter().map(|x| x.0).collect::<Vec<_>>()), "{o}");
        }
        for (c, o, nomes) in [
            ("criar", "arma", pf_volume::ARMAS.iter().map(|a| a.0).collect::<Vec<_>>()),
            ("criar", "escudo", pf_volume::ESCUDOS.iter().map(|a| a.0).collect()),
            ("paisagem", "tema", pf_map::temas().iter().map(|a| a.0).collect()),
        ] {
            let ajuda = par(c, o).ajuda;
            nomes.iter().for_each(|n| assert!(ajuda.split(|x: char| !x.is_alphanumeric() && x != '_').any(|p| p == *n), "{c} --{o}: falta {n}"));
        }
        assert_eq!(par("mapa", "hora").opcoes, par("paisagem", "hora").opcoes);
        for h in par("mapa", "hora").opcoes {
            assert_eq!(pf_map::ler_frase_de_mapa(&format!("floresta, {h}")).unwrap().hora, *h, "a frase entende a hora");
        }
        let lib = pf_motion::Library::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets"))).unwrap();
        let acoes: Vec<&str> = lib.actions().iter().map(|a| a.0).collect();
        for c in ["animate", "criar", "volume", "modelo3d"] {
            assert!(par(c, "acoes").ajuda.ends_with(&format!("Existem: {}", acoes.join(", "))), "{c}");
        }
    }

    #[test]
    fn valores_negativos_e_flags() {
        let v = p("animate s.png --rig r.json -o saida --luz -30,45 --camera -25,8 --exagero 1.3").unwrap();
        assert_eq!(v, json!({"sprite": "s.png", "rig": "r.json", "saida": "saida", "luz": "-30,45", "camera": "-25,8", "exagero": 1.3}));
        let v = p("pixelize a.jpg --cena --altura 96 -o b.png --sem-contorno --cores=16").unwrap();
        assert_eq!(v, json!({"imagem": "a.jpg", "cena": true, "altura": 96, "saida": "b.png", "sem_contorno": true, "cores": 16}));
    }

    #[test]
    fn erros_do_parser_sao_claros() {
        for (linha, trecho) in [
            ("voar x", "comando desconhecido"),
            ("pixelize a.jpg", "falta saida"),
            ("pixelize -o b.png", "falta imagem"),
            ("pixelize a.jpg -o", "precisa de um valor"),
            ("pixelize a.jpg -o b.png --altura alta", "número inteiro"),
            ("pixelize a.jpg -o b.png --modo hd", "não aceito"),
            ("pixelize a.jpg -o b.png --zoom 3", "opção desconhecida"),
            ("analyze a b", "argumento a mais"),
            ("analyze a --imagem b", "duas vezes"),
        ] {
            let e = p(linha).unwrap_err();
            assert!(e.contains(trecho), "{linha}: {e}");
        }
        assert!(parse(&[]).is_err());
    }

    #[test]
    fn a_opcao_atende_pelo_nome_que_a_ficha_e_o_ingles_dao_a_ela() {
        for (linha, chave, valor) in [
            ("criar maga -o x --veste capuz", "roupa", json!("capuz")),
            ("criar maga -o x --actions idle", "acoes", json!("idle")),
            ("criar maga -o x --raça elfa", "raca", json!("elfa")),
            ("criar maga -o x --direction s", "direcoes", json!("s")),
            ("mapa vila -o x --seed 3", "semente", json!(3)),
        ] {
            let v = p(linha).unwrap_or_else(|e| panic!("{linha}: {e}"));
            assert_eq!(v[chave], valor, "{linha}: {v}");
        }
        let e = p("criar maga -o x --cabeloo longo").unwrap_err();
        assert!(e.contains("Quis dizer 'cabelo'?"), "{e}");
        // Um nome que dois comandos usam não troca de sentido em quem já o tem.
        for c in COMANDOS {
            for (de, _) in OUTROS_NOMES.iter().filter(|(de, _)| c.pars().any(|p| p.nome == *de)) {
                assert_eq!(c.nome_da_opcao(de), *de, "{}", c.nome);
            }
        }
    }

    #[test]
    fn normaliza_parametros_vindos_de_ia() {
        let c = achar("pixelize").unwrap();
        let v = c.normalizar(&json!({"imagem": "a", "saida": "b", "altura": "64", "sem-contorno": true, "cores": null})).unwrap();
        assert_eq!(v, json!({"imagem": "a", "saida": "b", "altura": 64, "sem_contorno": true}));
        assert!(c.normalizar(&json!({"imagem": "a", "saida": "b", "altura": 6.5})).is_err());
        assert!(c.normalizar(&json!({"imagem": "a", "saida": "b", "grossura": 6})).unwrap_err().contains("Aceitos"));
        assert!(c.normalizar(&json!([1])).is_err());
    }

    #[test]
    fn o_tamanho_atende_pelo_nome_de_qualquer_comando() {
        for (linha, chave, valor) in [
            ("criar maga -o x --tamanho 96", "altura", json!(96.0)),
            ("item moeda -o x --altura 48", "tamanho", json!(48)),
            ("vfx fogo -o x --altura 48", "tamanho", json!(48)),
            ("pixelize a.jpg -o b.png --tamanho 96", "altura", json!(96)),
            ("ui madeira -o x --largura 480 --altura 270", "resolucao", json!("480x270")),
            ("ui madeira -o x --tamanho 480x270", "resolucao", json!("480x270")),
            ("paisagem costa -o x --resolucao 640x360", "largura", json!(640)),
            ("paisagem costa -o x --resolucao 640x360", "altura", json!(360)),
        ] {
            let v = p(linha).unwrap_or_else(|e| panic!("{linha}: {e}"));
            assert_eq!(v[chave], valor, "{linha}: {v}");
        }
        let v = achar("ui").unwrap().normalizar(&json!({"tema": "madeira", "saida": "x", "largura": 480, "altura": 270})).unwrap();
        assert_eq!(v["resolucao"], json!("480x270"));
        assert!(p("ui madeira -o x --largura 480").unwrap_err().contains("juntas"));
        assert!(p("mapa vila -o x --resolucao 640x360").unwrap_err().contains("desconhecido"));
        assert!(p("paisagem costa -o x --resolucao grande").unwrap_err().contains("640x360"));
        for c in COMANDOS {
            let v = json!({"assets": "a"});
            assert!(!c.normalizar(&v).is_err_and(|e| e.contains("desconhecido")), "{}", c.nome);
        }
    }

    #[test]
    fn listas_e_numeros_em_tres_formatos() {
        let n = ["az", "el", "forca"];
        let esperado = vec![Some(-30.0), Some(45.0), None];
        assert_eq!(numeros(&json!("-30, 45"), &n).unwrap(), esperado);
        assert_eq!(numeros(&json!([-30, 45]), &n).unwrap(), esperado);
        assert_eq!(numeros(&json!({"az": -30, "el": 45}), &n).unwrap(), esperado);
        for ruim in [json!("a,b"), json!("1,2,3,4"), json!({"azimute": 1}), json!(true), json!("nan,1")] {
            assert!(numeros(&ruim, &n).is_err(), "{ruim}");
        }
        assert_eq!(lista(&json!("idle, walk")).unwrap(), lista(&json!(["idle", "walk"])).unwrap());
        assert!(lista(&json!("")).is_err());
    }

    #[test]
    fn tabela_coerente() {
        for c in COMANDOS {
            let nomes: Vec<&str> = c.pars().map(|p| p.nome).collect();
            for (i, n) in nomes.iter().enumerate() {
                assert!(!nomes[..i].contains(n), "{}: {n} repetido", c.nome);
                assert_eq!(apelido(n), *n);
            }
            let e = c.esquema();
            assert_eq!(e["properties"].as_object().unwrap().len(), nomes.len());
            assert!(!c.quando.is_empty() && !c.uso().is_empty() && c.ajuda().contains(c.resumo));
        }
    }
}
