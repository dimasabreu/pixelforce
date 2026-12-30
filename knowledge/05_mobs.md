# 05. Mobs e chefes

Para quem: IA que opera a ferramenta e o desenvolvedor do jogo. Tempos de personagem humanoide estão em `04_animacao.md`; efeitos em `06_skills_vfx.md`.

O que não tem fonte aberta está marcado como `(conhecimento geral, sem fonte aberta)`. "GIF" = tempo lido na duração dos quadros do tutorial.

## Fazer com o programa: comando `bicho`

```sh
pixelforce bicho "lobo cinza de olhos vermelhos" -o arte/lobo
pixelforce bicho "filhote de dragão azul com chifres" -o arte/dragaozinho
pixelforce bicho lobo --cores corpo=preto,olhos=vermelho --nivel chefe -o arte/lobo_chefe
pixelforce bicho          # sem nada: lista espécies, cores de cada uma, adornos e temas
```

Sai animado em 8 direções, com todas as ações da espécie, já conferido. Monstro com corpo de gente (goblin, orc, zumbi, esqueleto, demônio, golem) é com `criar`.

| Grupo | Espécies (altura padrão em px, para um humano de 110) | Além de parado, andar, atacar, dano e morte |
|---|---|---|
| Feras | lobo 55, pantera 52, tigre 61, leao 63, urso 74 | correr, dormir; segundo golpe, rugir ou uivar |
| Bichos | rato 22, gato 28, raposa 39, cachorro 44, porco 44, ovelha 47, javali 50, cervo 69, vaca 74, cavalo 96 | correr, dormir; o cavalo trota |
| Baixos | lagarto 30, sapo 33, tartaruga 36, galinha 30 | a tartaruga se esconde, a galinha cisca |
| Muitas patas | aranha 39, besouro 36, caranguejo 36, escorpiao 39 | correr; o escorpião tem pinça e ferrão |
| Rastejantes | cobra 44, verme 39, gosma 41 | |
| No ar | corvo 33, morcego 33, abelha 39, olho_voador 41, caveira 47, fantasma 63 | caveira e fantasma conjuram |
| Seres | cogumelo 44, planta 66, mimico 44 | cogumelo solta esporos; planta não anda |
| Elementais | elemental_fogo 85, elemental_gelo 85, elemental_pedra 91 | conjurar |
| Chefão | dragao 151 | correr, voar, segundo golpe, rugir, dormir |

Nos quadrúpedes a altura vai do chão ao alto do lombo, sem a cabeça.

- **Variar sem repetir:** `--nivel elite` cresce 15% e ganha espinhos pequenos e olhos em brasa; `--nivel chefe` cresce metade e ganha espinhos, chifres ou coroa, marcas acesas e cicatriz. A silhueta muda, não só a cor.
- **Tema na frase:** "de fogo", "de gelo", "de veneno", "de sombra", "de pedra", "de água", "de raio", "sagrado", "da floresta", "morto", "de cristal".
- **Adornos:** `--com chifres,espinhos,coroa,asas,sela` põe; `--sem juba,cauda` tira. Fera de quatro patas com `asas` ganha a ação `fly`.
- **Cor por parte:** `--cores corpo=preto,barriga=cinza,olhos=vermelho`. As partes de cada espécie estão no catálogo.
- **Criatura que não está na lista:** `bicho --descreve urso -o meu.json` grava a receita da mais parecida (medidas, partes, olhos, cores e o movimento de cada ação). Mude e desenhe com `bicho --modelo meu.json -o arte/meu`.
- **Eventos no `.json`:** `golpe` marca quando e onde o ataque acerta, `pisada` cada passo, `decola` e `aterrissa` o salto, `clarao` o quadro branco do dano. O impacto é outro sheet: `vfx impacto`.

## Tabela de quadros por arquétipo

| Arquétipo | Parado | Andar / voar | Ataque | Dano | Morte | Origem |
|---|---|---|---|---|---|---|
| Esqueleto | 4 | 4 | 8 (escudo 4) | 4 | 4 | [Monsters Creatures Fantasy](https://luizmelo.itch.io/monsters-creatures-fantasy) |
| Goblin | 4 | 8 | 8 | 4 | 4 | idem |
| Cogumelo | 4 | 8 | 8 | 4 | 4 | idem |
| Olho voador | usa o voo | 8 | 8 | 4 | 4 | idem |
| Golem mecânico | 4 | não tem | 7 corpo a corpo, 9 à distância, 7 + 14 laser | bloqueio 9 | 14 | [Mecha Golem](https://darkpixel-kronovi.itch.io/mecha-golem-free) |
| Ave | usa o voo | 8 × 80 ms | | | | [SLYNYRD 25](https://www.slynyrd.com/blog/2020/1/23/pixelblog-25-motion-cycles) |
| Quadrúpede | 4 a 6 | 8 × 100 ms | 6 a 8 | 2 a 4 | 4 a 6 | andar: SLYNYRD 25; o resto é sugestão |
| Slime | 4 a 6 | 6 a 8 (salto) | 6 a 8 | 2 | 5 a 7 | sugestão |
| Fantasma | 6 a 8 | usa o parado | 6 a 8 | 2 a 4 | 6 a 8 | sugestão |
| Aranha / inseto | 2 a 4 | 4 a 8 | 5 a 7 | 2 | 4 a 5 | sugestão |
| Planta | 6 a 8 | não anda | 6 a 9 | 2 a 4 | 5 a 7 | sugestão |
| Chefe em partes | 8 a 12 por peça | por peça | 10 a 20 | flash na peça | 14 a 30 | morte de 14 no Mecha Golem; o resto é sugestão |

"Sugestão" = `(conhecimento geral, sem fonte aberta)`: ponto de partida para calibrar.

## Princípios

### Ler o arquétipo à distância
- **O que é:** o jogador decide como reagir pela forma, antes de ver detalhe.
- **Como fazer:**

| Forma dominante | Mensagem | Exemplos |
|---|---|---|
| Círculo baixo | lento, fraco | slime, cogumelo |
| Triângulo de ponta para a frente | rápido, ataca reto | lobo, inseto |
| Bloco largo em cima | pesado, golpe de área | golem, gorila |
| V ou W no alto | voa, foge do chão | morcego, ave |
| Muitas linhas finas | anda por qualquer lado | aranha |
| Coluna que afina embaixo | atravessa, flutua | fantasma |
| Base presa ao chão | alcance fixo | planta, torreta |

  - Pontas indicam perigo: coloque-as na parte que machuca.
  - Teste em silhueta preta, ao lado do jogador, no tamanho real.
- **Erro comum:** dois inimigos com a mesma silhueta e comportamentos diferentes.
- **Fonte:** pontas como perigo em [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Silhouette); variar tamanho, geometria, cor e velocidade em [SLYNYRD 31](https://www.slynyrd.com/blog/2020/12/14/pixelblog-31-shmup-sprite-design); tabela: `(conhecimento geral, sem fonte aberta)`.

### Tamanho em relação ao jogador
- **Como fazer (jogador de 32 px):** enxame de 8 a 16 px; comum de 24 a 32; forte de 48 a 64; chefe de 96 ou mais. O chefe pode ultrapassar a tela, desde que o ponto fraco apareça.
- **Projete em volta do que o jogador faz:** altura do pulo, alcance da arma, agachamento. Inimigo baixo pede golpe baixo; voador pede pulo ou tiro.
- **Erro comum:** aumentar por escala. Redesenhe, com o mesmo tamanho de pixel.
- **Fonte:** inimigos desenhados em torno da mobilidade em [SLYNYRD 38](https://www.slynyrd.com/blog/2022/5/24/pixelblog-38-metroid-study); monstros de 64×64 ao lado de cavaleiro de 32×48 em [SLYNYRD 57](https://www.slynyrd.com/blog/2025/7/28/pixelblog-57-knights-monsters-amp-castles); faixas: `(conhecimento geral, sem fonte aberta)`.

### Telegrafar o ataque
- **O que é:** avisar o golpe a tempo de o jogador reagir.
- **Cinco fases:** pose de abertura → sinal → ataque → pose final → retorno.
- **Números de referência:**

| Medida | Valor |
|---|---|
| Reação humana estimada na análise de Dark Souls 3 | cerca de 240 ms (100 + 70 + 70) |
| Mínimo de sinal + ataque para dar chance | 340 ms |
| Aviso visual para ser notado | 250 ms |
| Acréscimo se o jogador precisa agir | 400 ms |

- **Partida por peso do inimigo:** fraco 350 a 500 ms; pesado 500 a 800; golpe de chefe que tira muita vida 650 a 1000.
- **Como desenhar o sinal:**
  1. Uma pose que **só** existe antes daquele golpe.
  2. Segure essa pose: 1 desenho por 200 ms ou mais vale mais que 4 desenhos de 50.
  3. Some um segundo canal: brilho no olho ou na arma, partícula que se junta, som.
  4. Depois do ataque, deixe uma pausa vulnerável de 300 ms ou mais.
- **Erro comum:** começar o sinal e atacar no mesmo ritmo do andar. Outro: dois ataques com o mesmo sinal.
- **Fonte:** [Game Developer, Dark Souls 3](https://www.gamedeveloper.com/game-platforms/anatomy-of-an-enemy-attack-in-dark-souls-3), [Game Developer, telegraphing](https://www.gamedeveloper.com/design/enemy-attacks-and-telegraphing), [vfxdoc](https://vfxdoc.readthedocs.io/en/latest/vfx/authoringvfx/), [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Hazards); faixas por peso e pausa: `(conhecimento geral, sem fonte aberta)`. Um [blog](https://freegamesprites.com/es/news/game-feel-2d-combat-juice-tricks) sugere menos (100 a 170 ms no comum, 250 a 420 no chefe): serve só para jogo muito rápido.

### Conjunto mínimo de animações
- **Como fazer, nesta ordem:** andar → ataque → dano → morte → parado. Com pouco orçamento, o primeiro quadro do andar serve de parado, e o dano é 1 pose mais o flash.
- **Orçamento de um mob comum:** 28 quadros (parado 4, andar 8, ataque 8, dano 4, morte 4). O esqueleto do pacote de referência fecha com 28, contando 4 de escudo.
- **Economia:** 2 quadros de andar já funcionam em esqueleto pequeno, como em Castlevania clássico.
- **Erro comum:** gastar em idle bonito e deixar o ataque com 3 quadros.
- **Fonte:** contagens em [Monsters Creatures Fantasy](https://luizmelo.itch.io/monsters-creatures-fantasy), [SLYNYRD 37](https://www.slynyrd.com/blog/2022/3/19/pixelblog-37-classic-castlevania-study); ordem: `(conhecimento geral, sem fonte aberta)`.

### Reação a dano
- **Como fazer:** um estilo de flash para todos: branco, vermelho ou cores invertidas, por 1 a 2 ticks (17 a 33 ms). Recuo de 2 a 6 px. Com pouca vida, pisque em vermelho em intervalos regulares. Chefe não recua: pisca só a peça atingida.
- **Erro comum:** flash longo que esconde o próximo sinal.
- **Fonte:** [SLYNYRD 31](https://www.slynyrd.com/blog/2020/12/14/pixelblog-31-shmup-sprite-design), [Beau Blyth](https://medium.com/subpixelfilms-com/big-stakes-and-small-details-beau-blyth-on-samurai-gunn-hyper-light-drifter-and-the-joys-and-7c6f51cbb8fa) (inimigo com pouca vida pisca em vermelho); recuo e chefe: `(conhecimento geral, sem fonte aberta)`.

### Variar por paleta, tamanho e acessório
- **Como fazer, do mais barato ao mais caro:**
  1. **Paleta:** novo elemento ou nível. Troque também a cor do ataque.
  2. **Acessório:** chifre, escudo, coroa em camada própria. Muda a silhueta.
  3. **Tempo:** a mesma folha com 20% menos ms é outro inimigo.
  4. **Tamanho:** redesenhe a versão grande com mais detalhe e ritmo mais lento.
  5. **Peças:** cabeças e armas intercambiáveis.
- **Regra:** se o comportamento muda, a silhueta também precisa mudar. Só cor não basta.
- **Erro comum:** cinco cores do mesmo slime com ataques diferentes.
- **Fonte:** eixos de variação em [SLYNYRD 31](https://www.slynyrd.com/blog/2020/12/14/pixelblog-31-shmup-sprite-design); pacote com o mesmo slime em 16×16 e 32×32: [Platformer Slimes](https://pixelsnorf.itch.io/platformer-slimes); regra e porcentagem: `(conhecimento geral, sem fonte aberta)`.

### Animação modular por partes
- **O que é:** o corpo é um conjunto de peças que se movem em pixels inteiros.
- **Quando usar:** criaturas acima de 64 px, muitas pernas, segmentos repetidos.
- **Como fazer:**
  1. Separe onde há junta escondida por material rígido.
  2. Desenhe a parte da peça que fica por baixo da vizinha.
  3. Defina a peça-mãe. Cada filha repete o movimento da mãe 1 ou 2 quadros depois.
  4. Para girar, troque o desenho: de 5 a 8 ângulos prontos.
  5. Una as peças com uma passada final de contorno.
- **Exemplos da SLYNYRD:** tanque-aranha com a mesma animação em todas as pernas, a traseira um passo à frente e as escondidas omitidas; gorila de 6 quadros com cabeça e corpo em uma peça só; torreta voadora com rotor de 2 quadros e canhão em 5 direções.
- **Erro comum:** todas as peças se movem no mesmo quadro: parece recorte de papel.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Modular), [SLYNYRD 64](https://www.slynyrd.com/blog/2026/9/25/pixelblog-64-ninja-platformer), [SLYNYRD 47](https://www.slynyrd.com/blog/2023/11/26/pixelblog-47-tiny-pixels); número de ângulos: `(conhecimento geral, sem fonte aberta)`.

## Arquétipos

### Slime
- **Leitura:** gota baixa, reflexo pequeno e duro, sem cantos vivos.
- **Construção:** 3 tons, miolo mais claro embaixo (luz atravessa), borda escura, 1 reflexo de 2 a 4 px. Algo flutuando dentro (osso, moeda) dá interesse.
- **Ciclo de salto (100 ms por quadro):**
  1. a 2. Comprime: −25% na altura, +25% na largura.
  3. Estica e sai do chão.
  4. No ar, volta ao normal.
  5. Estica para baixo.
  6. a 8. Achata, passa do ponto, assenta.
- **Parado:** alterna largo e alto, 4 a 6 quadros. Bolhas internas sobem devagar, em ciclo de cerca de 7 passos.
- **Sinal de ataque:** fica achatado por 300 ms e treme 1 px.
- **Morte:** achata em poça, estoura em gotas.
- **Erro comum:** perder massa: cada quadro precisa ter quase a mesma área.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Goo, Squash); porcentagens, sinal e morte: `(conhecimento geral, sem fonte aberta)`.

### Morcego e voador
- **Leitura:** corpo pequeno e asas de 3 a 4 vezes a largura dele.
- **Ciclo:** 8 quadros de 80 ms. Asa em cima, descendo (smear), embaixo, recolhida, subindo. O corpo sobe quando a asa desce. Para morcego de até 16 px, 3 ou 4 quadros: em cima, meio, embaixo, meio.
- **Detalhe que melhora:** o quadro com a asa a meio caminho. Marque a junta da asa e deixe a ponta atrasar.
- **Voo:** trajeto em onda, nunca reto. Mergulho = asas fechadas e corpo alongado.
- **Sinal de ataque:** para no ar por 300 a 400 ms, abre as asas por completo, brilho no olho.
- **Parado:** no teto, de cabeça para baixo, 2 quadros. O despertar já é o aviso.
- **Erro comum:** asa subindo e descendo com a mesma velocidade e a mesma forma.
- **Fonte:** [SLYNYRD 25](https://www.slynyrd.com/blog/2020/1/23/pixelblog-25-motion-cycles), [SLYNYRD 37](https://www.slynyrd.com/blog/2022/3/19/pixelblog-37-classic-castlevania-study) (asa a meio), [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Wings); sinal, teto e proporção: `(conhecimento geral, sem fonte aberta)`.

### Quadrúpede
- **Leitura:** corpo horizontal, cabeça à frente. Lobo: cabeça baixa. Cavalo: cabeça alta. Javali: massa toda no ombro.
- **Andar, 8 quadros de 100 ms:**
  1. Pense em dois bípedes ligados por uma coluna, com defasagem.
  2. Ordem das patas: traseira esquerda, dianteira esquerda, traseira direita, dianteira direita. Duas ou três sempre no chão.
  3. Cada pata cumpre contato, arrasto, subida e avanço.
  4. Traseiras e dianteiras andam a mesma distância.
  5. Bacia e ombros sobem e descem em oposição; a cabeça segue os ombros com 1 quadro de atraso.
- **Trote:** as patas trabalham em pares diagonais; a cada 2 quadros um pé toca o chão.
- **Corrida:** corpo encolhe com as quatro patas juntas e depois estica com elas abertas, 6 quadros de 60 a 80 ms.
- **Sinal de ataque:** abaixa a frente e recua 2 a 4 px por 350 ms antes do bote.
- **Erro comum:** joelho traseiro dobrado como o humano. O que parece joelho virado para trás é o calcanhar.
- **Fonte:** [SLYNYRD 25](https://www.slynyrd.com/blog/2020/1/23/pixelblog-25-motion-cycles) (cão de 33×23), [saint11](https://saint11.art/blog/pixel-art-tutorials/) (4LegsWalk), [Horse gait, Wikipedia](https://en.wikipedia.org/wiki/Horse_gait) (ordem das patas, trote em pares diagonais); corrida, sinal e anatomia do calcanhar: `(conhecimento geral, sem fonte aberta)`.

### Esqueleto
- **Leitura:** crânio grande, costelas com buracos mostrando o fundo, membros de 1 a 2 px.
- **Construção:** humanoide do 03 com massa removida. Prioridade no crânio: órbitas, maxila, maçãs do rosto. Osso com 3 tons, sombra puxada para violeta ou marrom.
- **Movimento:** rígido, com ossos que não dobram. Juntas atrasam 1 quadro e o maxilar bate solto. Andar de 4 quadros basta.
- **Defesa:** escudo sobe em 4 quadros.
- **Sinal de ataque:** arma acima da cabeça, segurada por 350 ms, maxilar aberto.
- **Morte:** desmonta: o crânio cai por último e quica. Pode se remontar ao contrário.
- **Erro comum:** costelas com contorno em cada osso: abaixo de 48 px, use 2 ou 3 riscos escuros.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (skull), [Monsters Creatures Fantasy](https://luizmelo.itch.io/monsters-creatures-fantasy) (contagens); sinal, morte e costelas: `(conhecimento geral, sem fonte aberta)`.

### Aranha
- **Leitura:** abdome grande, pernas em arco acima do corpo, pontas finas. Olhos em grupo, com 1 px claro cada.
- **Marcha rápida:** dois grupos de quatro pernas que se alternam. Contando da frente para trás: **esquerda 1 e 3 com direita 2 e 4**, depois o inverso.
- **Ciclo:** 4 quadros (grupo A no chão, passagem, grupo B no chão, passagem) de 60 a 80 ms. Com 8 quadros, acrescente o arco da perna no ar.
- **Corpo:** quase não sobe. No máximo 1 px, para não parecer que pula.
- **Economia:** desenhe 2 pernas e copie com defasagem; omita as que ficam escondidas.
- **Sinal de ataque:** ergue as duas pernas da frente por 350 ms. Teia: o abdome dobra para a frente.
- **Erro comum:** as pernas de um lado andam juntas, como remos.
- **Fonte:** grupos de quatro pernas descritos em [estudo de marcha, PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC5719566/); pernas repetidas e omitidas em [SLYNYRD 64](https://www.slynyrd.com/blog/2026/9/25/pixelblog-64-ninja-platformer); ciclo, corpo e sinal: `(conhecimento geral, sem fonte aberta)`.

### Inseto
- **Leitura:** três blocos (cabeça, tórax, abdome), seis pernas saindo do tórax, antenas.
- **Marcha:**
  - **Rápida (tripé):** dianteira e traseira de um lado com a média do outro. Sempre 3 no chão.
  - **Média:** duas pernas por vez.
  - **Lenta:** uma perna por vez, onda de trás para a frente.
- **Ciclo:** 4 quadros de 50 a 80 ms no tripé. Voo de asa rápida: 2 quadros alternados, asa em mancha clara, e corpo que oscila 1 px.
- **Casca:** trate como metal fosco: face clara dura, sem dobras.
- **Sinal de ataque:** recolhe as pernas e levanta o ferrão ou as mandíbulas.
- **Erro comum:** pernas saindo do abdome.
- **Fonte:** [estudo de marcha de insetos](https://ar5iv.labs.arxiv.org/html/2104.01203), [PMC5719566](https://pmc.ncbi.nlm.nih.gov/articles/PMC5719566/) (tripé alternado), [saint11](https://saint11.art/blog/pixel-art-tutorials/) (asa rápida com poucos quadros); casca, sinal e sentido da onda: `(conhecimento geral, sem fonte aberta)`.

### Fantasma
- **Leitura:** cabeça definida, corpo que se desfaz embaixo, sem pés.
- **Construção:** uma cor fria em 3 ou 4 tons. Sem transparência, fique com contorno e olhos sobre o miolo escuro, ou use trama de pixels alternados.
- **Ciclo:** flutuação em seno, 6 a 8 quadros de 100 ms, com 1 a 2 px de amplitude. Pontas do pano atrasam 2 quadros. Pedaços que se soltam escurecem e encolhem.
- **Sinal de ataque:** some por 200 ms e reaparece perto, já na pose de aviso por 350 ms; ou os olhos acendem.
- **Morte:** dissolve de baixo para cima; os olhos somem por último.
- **Erro comum:** semitransparência de 50% sobre cenário claro: o inimigo desaparece.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Holograms-Ghosts), [SLYNYRD 57](https://www.slynyrd.com/blog/2025/7/28/pixelblog-57-knights-monsters-amp-castles) (alma perdida de 64×64); trama, amplitude, sinal e morte: `(conhecimento geral, sem fonte aberta)`.

### Planta
- **Leitura:** base fixa e larga, caule fino, cabeça ou boca grande. Cor da flor em contraste com o cenário, como aviso.
- **Parada:** 6 a 8 quadros de 120 a 150 ms. O balanço nasce na base e chega à ponta 2 quadros depois. **A raiz não se mexe.**
- **Ataque de mordida:** caule recua em S (400 ms), estica em 1 quadro com smear, morde e segura 100 ms, volta devagar.
- **Ataque de tiro:** bulbo incha em 3 passos, 1 quadro de contração, dispara semente ou veneno.
- **Emboscada:** fechada, parece cenário; dê uma pista de cor ou um balanço contra o vento.
- **Morte:** murcha: a cabeça cai, a cor desce a rampa até o marrom.
- **Erro comum:** a planta inteira desliza. Fixe a coluna de pixels da base.
- **Fonte:** `(conhecimento geral, sem fonte aberta)`. A onda com atraso segue [SLYNYRD 33](https://www.slynyrd.com/blog/2021/7/16/pixelblog-33-wind-effects).

### Golem
- **Leitura:** braços enormes, cabeça pequena e afundada nos ombros, peito em bloco.
- **Construção:** pedras como peças separadas, faces chapadas, vão escuro entre elas. Um núcleo brilhante marca o ponto fraco.
- **Movimento:** lento e com pausa. 125 a 150 ms por quadro no andar. As peças se movem, não se deformam. A cada passo, 1 quadro parado, poeira e tremor de 1 px.
- **Ataque pesado:** levanta por 500 a 800 ms, desce em 1 ou 2 quadros, braço preso no chão por 300 ms ou mais. É a janela do jogador.
- **Referência de folha:** parado 4, brilho 8, ataque à distância 9, corpo a corpo 7, laser 7 mais 14 do feixe, reforço 11, bloqueio 9, derrota 14.
- **Morte:** o núcleo apaga, as pedras caem de cima para baixo.
- **Erro comum:** ritmo de humano num corpo de pedra: perde todo o peso.
- **Fonte:** [Mecha Golem](https://darkpixel-kronovi.itch.io/mecha-golem-free), [SLYNYRD 56](https://www.slynyrd.com/blog/2025/5/23/pixelblog-56-top-down-character-attack-animation) (martelo com 300 ms parado), [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Metal), [Animation Obsessive](https://animationobsessive.substack.com/p/a-subtle-art-with-visceral-power) (gigante em 3s); demais números: `(conhecimento geral, sem fonte aberta)`.

### Humanoide pequeno (goblin, cogumelo)
- **Leitura:** 2 a 3 cabeças de altura, orelhas ou chapéu maiores que o corpo, postura curvada.
- **Ciclo:** corrida de 8 quadros, ataque de 8. O corpo sobe e desce mais que o do jogador (2 px em 32), o que dá agitação.
- **Sinal de ataque:** arma para trás da cabeça, corpo gira, 350 ms.
- **Economia:** reaproveite o esqueleto humanoide do jogador com proporção de 2,5 cabeças. Se usar mocap, aumente a frequência do passo (ver 09).
- **Erro comum:** goblin com proporção de adulto: vira humano verde.
- **Fonte:** contagens em [Monsters Creatures Fantasy](https://luizmelo.itch.io/monsters-creatures-fantasy); goblin de 64×64 em [SLYNYRD 57](https://www.slynyrd.com/blog/2025/7/28/pixelblog-57-knights-monsters-amp-castles); o restante: `(conhecimento geral, sem fonte aberta)`.

### Chefe em várias partes
- **O que é:** criatura grande montada com peças animadas de forma independente.
- **Como fazer:**
  1. **Planeje pelas janelas de ataque**, não pela arte: para cada golpe defina sinal, área e pausa.
  2. **Divida:** núcleo, cabeça, mandíbula, 2 braços com 2 ou 3 segmentos, cauda com 5 a 8 anéis repetidos.
  3. **Hierarquia de detalhe:** cabeça e núcleo com mais contraste; membros mais simples; o fundo do corpo quase chapado.
  4. **Vida em repouso:** cada peça com seu loop e duração diferente (por exemplo respiração 8, mandíbula 6, cauda 10).
  5. **Corrente:** cada anel copia a posição do anterior com 1 a 3 quadros de atraso.
  6. **Fases:** a cada terço da vida, mude silhueta (quebra uma peça), cor de destaque e ritmo.
  7. **Dano por peça:** só a parte atingida pisca.
- **Morte:** 14 quadros ou mais. Explosões pequenas em sequência, pausa, explosão final, peças caindo.
- **Orçamento:** peças repetidas e espelhadas. Animar uma figura de 128 px inteira, quadro a quadro, custa muito mais que mover 10 peças.
- **Erro comum:** chefe parado que só pisca o ponto fraco. Outro: todas as peças em sincronia.
- **Fonte:** inimigos grandes em camadas em [SLYNYRD 47](https://www.slynyrd.com/blog/2023/11/26/pixelblog-47-tiny-pixels), peças em [SLYNYRD 64](https://www.slynyrd.com/blog/2026/9/25/pixelblog-64-ninja-platformer) e [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Modular), morte de 14 quadros em [Mecha Golem](https://darkpixel-kronovi.itch.io/mecha-golem-free), cinco fases do golpe em [Game Developer](https://www.gamedeveloper.com/game-platforms/anatomy-of-an-enemy-attack-in-dark-souls-3); divisão, atrasos e fases por vida: `(conhecimento geral, sem fonte aberta)`.

### Revisão antes de entregar um mob
- **Como fazer:** responda sim a tudo.
  1. Em silhueta, ele é diferente de todos os outros da mesma fase?
  2. Cada ataque tem um sinal só dele, de 250 ms ou mais?
  3. O golpe sai em 1 ou 2 quadros depois do sinal?
  4. Existe pausa vulnerável?
  5. Ele se destaca do cenário mais claro e do mais escuro?
  6. A área de dano acompanha o desenho?
  7. Funciona com 10 iguais na tela?
- **Fonte:** resume as seções acima.

## Fontes

- https://saint11.art/blog/pixel-art-tutorials/ (4LegsWalk, Wings, Goo, Squash, skull, Holograms-Ghosts, Modular, Hazards, Silhouette, Metal, vistos)
- https://www.slynyrd.com/blog/2020/1/23/pixelblog-25-motion-cycles
- https://www.slynyrd.com/blog/2020/12/14/pixelblog-31-shmup-sprite-design
- https://www.slynyrd.com/blog/2021/7/16/pixelblog-33-wind-effects
- https://www.slynyrd.com/blog/2022/3/19/pixelblog-37-classic-castlevania-study (lido em parte)
- https://www.slynyrd.com/blog/2022/5/24/pixelblog-38-metroid-study (lido em parte)
- https://www.slynyrd.com/blog/2023/11/26/pixelblog-47-tiny-pixels (lido em parte)
- https://www.slynyrd.com/blog/2025/5/23/pixelblog-56-top-down-character-attack-animation
- https://www.slynyrd.com/blog/2025/7/28/pixelblog-57-knights-monsters-amp-castles
- https://www.slynyrd.com/blog/2026/9/25/pixelblog-64-ninja-platformer
- https://luizmelo.itch.io/monsters-creatures-fantasy
- https://darkpixel-kronovi.itch.io/mecha-golem-free
- https://pixelsnorf.itch.io/platformer-slimes
- https://www.gamedeveloper.com/game-platforms/anatomy-of-an-enemy-attack-in-dark-souls-3
- https://www.gamedeveloper.com/design/enemy-attacks-and-telegraphing
- https://vfxdoc.readthedocs.io/en/latest/vfx/authoringvfx/
- https://freegamesprites.com/es/news/game-feel-2d-combat-juice-tricks
- https://medium.com/subpixelfilms-com/big-stakes-and-small-details-beau-blyth-on-samurai-gunn-hyper-light-drifter-and-the-joys-and-7c6f51cbb8fa
- https://animationobsessive.substack.com/p/a-subtle-art-with-visceral-power
- https://en.wikipedia.org/wiki/Horse_gait
- https://ar5iv.labs.arxiv.org/html/2104.01203
- https://pmc.ncbi.nlm.nih.gov/articles/PMC5719566/

## O que ficou de fora

- **Planta:** nenhuma página aberta trata dela. A seção inteira é conhecimento geral.
- **Contagem de quadros de slime, fantasma, aranha, inseto e planta:** os pacotes abertos não publicam números; os da tabela são sugestão.
- **Serpente, peixe, dragão e enxame** não foram pesquisados. Serpente e dragão podem partir da corrente de anéis do chefe.
- **Inteligência do inimigo** (patrulha, distância, grupo) está fora do tema.
- **Marcha de aranha em pixel art:** a ordem das pernas vem de biologia; não achei tutorial específico.
- **Chefes de jogos comerciais** não foram medidos quadro a quadro.
