//! Nome de vitrine, tipo, preço e descrição dos itens do catálogo, para loja e inventário nascerem com texto
//! de jogo pronto. O jogo troca o que quiser em `fichas`, nos dados da tela.

use serde::{Deserialize, Serialize};

/// O que a tela escreve sobre um item.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Ficha {
    pub nome: String,
    pub tipo: String,
    pub preco: u32,
    pub texto: String,
}

/// nome do ícone | nome | tipo | preço | descrição (cabe em duas linhas de caixa pequena)
const FICHAS: &str = "\
espada|Espada longa|Arma|120|Lâmina reta de aço. Boa para qualquer luta.
montante|Montante|Arma de duas mãos|260|Pesado e lento, mas atravessa armaduras.
katana|Katana|Arma|320|Corte veloz que pede mão firme.
adaga|Adaga|Arma|60|Leve e rápida: ataca duas vezes.
adagas|Adagas gêmeas|Arma|140|Uma em cada mão: dobra a rapidez.
machado|Machado|Arma|130|Racha escudos de madeira.
machado_grande|Machado de guerra|Arma de duas mãos|240|Dois gumes forjados por anões. Lento, mas certeiro.
martelo|Martelo de guerra|Arma|210|Atordoa quem usa armadura.
maca|Maça|Arma|110|Cabeça de metal que amassa elmos.
clava|Clava|Arma|25|Madeira com pregos. Rústica e barata.
lanca|Lança|Arma|95|Alcança dois passos à frente.
tridente|Tridente|Arma|180|Três pontas, presente do mar.
foice|Foice|Arma de duas mãos|190|Acerta todos em volta.
cajado|Cajado arcano|Arma mágica|230|O cristal aumenta a força dos feitiços.
varinha|Varinha|Arma mágica|150|Lança faíscas sem gastar mana.
arco|Arco longo|Arma|160|Acerta de longe. Gasta flechas.
besta|Besta|Arma|220|Lenta de armar, difícil de errar.
flecha|Flecha|Munição|2|Ponta de aço e pena de ganso.
picareta|Picareta|Ferramenta|45|Quebra rochas e revela minérios.
pa|Pá|Ferramenta|30|Cava onde houver terra fofa.
tocha|Tocha|Ferramenta|8|Ilumina cavernas e espanta morcegos.
lanterna|Lanterna|Ferramenta|55|Luz que o vento não apaga.
vela|Vela|Ferramenta|3|Uma luz pequena para noites longas.
bomba|Bomba|Ferramenta|35|Abre paredes rachadas. Afaste-se!
ampulheta|Ampulheta|Item mágico|400|Faz o tempo voltar alguns segundos.
corda|Corda|Ferramenta|12|Desce onde a escada não chega.
escudo|Escudo de cavaleiro|Escudo|140|Bloqueia golpes vindos da frente.
redondo|Escudo redondo|Escudo|70|Madeira leve com borda de ferro.
torre|Escudo torre|Escudo|210|Cobre o corpo inteiro. Muito pesado.
elmo|Elmo|Cabeça|90|Protege sem tapar a vista.
elmo_chifres|Elmo com chifres|Cabeça|130|Assusta antes da luta começar.
elmo_fechado|Elmo de cavaleiro|Cabeça|180|Proteção completa, com pluma.
chapeu_mago|Chapéu de mago|Cabeça|110|A mana volta um pouco mais rápido.
chapeu|Chapéu de viajante|Cabeça|40|Sombra no rosto e pena ao vento.
capuz|Capuz|Cabeça|35|Ajuda a passar sem ser visto.
coroa|Coroa|Cabeça|900|Ouro e rubis do antigo reino.
tiara|Tiara|Cabeça|350|A pedra guarda um feitiço de proteção.
bandana|Bandana|Cabeça|15|Estilo de pirata, preço de feira.
mascara|Máscara|Cabeça|20|Esconde o rosto e filtra a poeira.
tapa_olho|Tapa-olho|Cabeça|10|Faz qualquer um parecer capitão.
chifres|Chifres|Cabeça|75|Lembrança de um carneiro da montanha.
camisa|Camisa de linho|Corpo|15|Simples e bem costurada.
camiseta|Camiseta|Corpo|10|Fresca para o verão.
regata|Regata|Corpo|8|Deixa os braços livres.
tunica|Túnica|Corpo|25|Barra bordada e cinto de couro.
robe|Robe de mago|Corpo|160|Tecido que reduz o gasto de mana.
vestido|Vestido|Corpo|60|Feito para o baile da colheita.
sobretudo|Sobretudo|Corpo|90|Muitos bolsos, todos fundos.
colete|Colete|Corpo|30|Aquece sem prender os braços.
cota|Cota de malha|Corpo|200|Mil anéis de aço contra cortes.
couraca|Couraça|Corpo|320|Placas de aço polido. Pesada.
armadura_couro|Armadura de couro|Corpo|110|Protege sem fazer barulho.
escamas|Armadura de escamas|Corpo|380|Escamas de dragão não queimam.
tabardo|Tabardo|Corpo|45|Traz as cores da sua ordem.
avental|Avental|Corpo|12|Farinha, fuligem e boas histórias.
gola_pele|Gola de pele|Corpo|55|Segura o frio da montanha.
cachecol|Cachecol|Corpo|18|Tricotado pela avó de alguém.
ombreiras|Ombreiras de aço|Corpo|85|Desviam golpes que vêm de cima.
ombreiras_couro|Ombreiras de couro|Corpo|40|Leves e silenciosas.
ombreiras_espinho|Ombreiras com espinhos|Corpo|120|Quem agarra se arrepende.
bracadeiras|Braçadeiras|Mãos|35|Firmam o pulso de quem atira.
luvas|Luvas|Mãos|20|Couro macio, bom para escalar.
manoplas|Manoplas|Mãos|95|Punho de aço, aperto de urso.
calca|Calça|Pernas|14|Resiste a espinhos e a tombos.
calcao|Calção|Pernas|9|Para nadar ou correr.
saia|Saia|Pernas|16|Pregas que não atrapalham o passo.
grevas|Grevas|Pernas|100|Aço do joelho ao tornozelo.
botas|Botas de couro|Pés|45|Andam em silêncio pela mata.
botas_altas|Botas altas|Pés|60|Atravessam lama e água rasa.
botas_metal|Botas de aço|Pés|115|Cada passo é um aviso.
sapatos|Sapatos|Pés|12|Lustrados, mas pouco andados.
cinto|Cinto|Acessório|22|Prende até três frascos.
faixa|Faixa|Acessório|10|Marca a cor da sua escola.
bolsa|Bolsa|Acessório|50|Mais quatro lugares para tralhas.
capa|Capa|Costas|70|O vento faz metade do trabalho.
capa_curta|Capa curta|Costas|45|Não enrosca na escada.
mochila|Mochila|Costas|130|Leva o dobro e cansa a metade.
aljava|Aljava|Costas|60|Guarda trinta flechas.
asas|Asas de morcego|Costas|650|Planam, mas não sobem.
anel|Anel|Acessório|280|A pedra brilha perto de magia.
amuleto|Amuleto|Acessório|340|Protege contra maldições.
pocao|Poção|Consumível|30|Ninguém sabe ao certo o que faz.
pocao_vida|Poção de vida|Consumível|25|Recupera 50 pontos de vida.
pocao_mana|Poção de mana|Consumível|30|Recupera 40 pontos de mana.
frasco|Elixir|Consumível|45|Dobra o vigor por um minuto.
veneno|Veneno|Consumível|40|Vai na arma, nunca na comida.
garrafa|Suco de uva|Consumível|18|Da colheita real. Anima o grupo.
caneca|Caneca espumante|Consumível|6|Refresco de raízes da taverna.
pao|Pão|Consumível|4|Casca crocante. Recupera 10 de vida.
carne|Coxa assada|Consumível|12|Sustenta um dia de viagem.
fruta|Maçã|Consumível|3|Doce. Cavalos adoram.
queijo|Queijo|Consumível|6|Curado na caverna do moinho.
peixe|Peixe|Consumível|8|Fresco do rio. Melhor assado.
ovo|Ovo pintado|Consumível|5|Algo se mexe lá dentro...
cogumelo|Cogumelo|Consumível|7|Cura ou dá soluço. Nunca se sabe.
erva|Erva curativa|Consumível|6|Fecha arranhões e acalma a tosse.
flor|Flor|Presente|4|Abre portas que a espada não abre.
chave|Chave antiga|Chave|75|Abre uma porta que você já viu.
moeda|Moeda|Tesouro|1|Ouro de Valdória.
moedas|Pilha de moedas|Tesouro|100|Conte duas vezes.
saco_moedas|Saco de moedas|Tesouro|250|Tilinta a cada passo.
bau|Baú|Tesouro|90|Mais pesado cheio do que vazio.
calice|Cálice|Tesouro|420|Peça que falta no altar.
gema|Gema|Tesouro|500|Lapidada por mestres.
perola|Pérola|Tesouro|380|Nasceu no fundo da baía.
cristal|Cristal|Material|65|Guarda um resto de magia.
lingote|Lingote|Material|80|Pronto para a forja.
minerio|Minério|Material|22|Derreta para obter metal.
pedra|Pedra|Material|1|Serve de peso ou de aviso.
carvao|Carvão|Material|5|Alimenta a forja a noite toda.
madeira|Madeira|Material|4|Carvalho seco, bom de lenha.
osso|Osso|Material|3|Os cães da vila trocam por favores.
caveira|Caveira|Material|15|Sorri para quem a encontra.
pena|Pena|Material|2|Para flechas e para cartas.
couro|Couro|Material|14|Curtido e pronto para o corte.
tecido|Tecido|Material|16|Um rolo inteiro, sem emendas.
livro|Livro de feitiços|Livro|190|As páginas viram sozinhas.
pergaminho|Pergaminho|Pergaminho|60|Um feitiço para usar uma vez.
mapa|Mapa do tesouro|Mapa|150|O X marca o lugar. Será?
carta|Carta lacrada|Missão|1|Entregue sem abrir.
runa|Runa|Item mágico|270|Encaixe numa arma para encantá-la.
coracao|Coração de vida|Relíquia|800|Aumenta a vida máxima.
estrela|Estrela|Relíquia|600|Caiu na noite em que você nasceu.
raio|Raio|Magia|120|Salta de um inimigo para outro.
fogo|Bola de fogo|Magia|120|Queima por três segundos.
gota|Bolha|Magia|110|Prende o alvo e apaga chamas.
gelo|Lança de gelo|Magia|130|Deixa o alvo lento.
folha|Folha|Material|2|Base de todo chá de cura.";

/// Ficha de um ícone. Cor e detalhe ("pocao:azul") não mudam o nome; fora do catálogo, sai o próprio nome arrumado.
pub fn ficha(item: &str) -> Ficha {
    let nome = item.split(':').next().unwrap_or(item).trim();
    let campos = FICHAS.lines().map(|l| l.split('|').collect::<Vec<_>>()).find(|c| c[0] == nome);
    match campos.as_deref() {
        Some([_, n, t, p, x]) => Ficha { nome: n.to_string(), tipo: t.to_string(), preco: p.parse().unwrap_or(0), texto: x.to_string() },
        _ => {
            let n = nome.replace(['_', '-'], " ");
            let mut l = n.chars();
            Ficha { nome: l.next().map_or(String::new(), |c| c.to_uppercase().chain(l).collect()), tipo: "Item".into(), preco: 10, texto: String::new() }
        }
    }
}

/// Nomes de ícone que têm ficha, na ordem do catálogo de itens.
pub fn itens_com_ficha() -> impl Iterator<Item = &'static str> {
    FICHAS.lines().filter_map(|l| l.split('|').next())
}
