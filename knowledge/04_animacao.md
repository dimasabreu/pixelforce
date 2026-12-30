# 04. Animação em pixel art

Para quem: IA que opera a ferramenta e o desenvolvedor do jogo. Cada seção diz o que é, quando usar, como fazer com números, o erro comum e a fonte.

## Fazer com o programa: `--acoes`

`criar`, `modelo3d`, `volume` e `animate` já animam; aqui se escolhe o quê. Os nomes também valem em português (`"parado,andar,ataque"`).

| Para | Ação |
|---|---|
| Locomoção | `idle`, `walk`, `run`, `jump`, `float`, `fly` |
| Defesa | `dodge` (e `dodge_forward`, `dodge_left`, `dodge_right`), `roll`, `block` |
| Golpe | `attack`, o da arma que ele segura; `attack_2`, o segundo golpe dela, quando há (espada, machado, adaga e foice têm; lança, martelo, cajado e armas de tiro, não). `attack_axe`, `attack_bow` e os outros pedem um golpe pelo nome |
| Magia | `cast` (lança), `cast_raise` (ergue as mãos), `cast_long` (canaliza), `cast_summon` (invoca) |
| Reação | `hurt`, `death`, `taunt` |

- `movimento`, na resposta, diz qual golpe `attack` virou. Os arquivos saem com o nome pedido: o jogo toca `attack` com qualquer arma.
- Em arma de um fio só, o lado que corta aponta para onde o personagem olha, parado e no golpe, nas 8 direções. O programa cuida disso.
- `--quadros` muda o número de desenhos por ação e `--exagero` o tamanho do gesto (1,2 é o padrão). Os tempos de cada quadro vão no `.json`.
- Criatura: `bicho` tem ações próprias por espécie, em `05_mobs.md`.

## Antes de ler os números

**Há dois relógios.** Misturar os dois é a causa mais comum de tempo errado.

| Relógio | Unidade | Uso |
|---|---|---|
| Animação | pose de 50 a 300 ms | quanto cada desenho fica na tela |
| Jogo | tick de 16,7 ms (60 por segundo) | hit-stop, tremor, invulnerabilidade, entrada do jogador |

Conversão rápida: 2 ticks = 33 ms, 4 = 67 ms, 6 = 100 ms, 10 = 167 ms, 18 = 300 ms. Neste arquivo tudo está em ms; quando a fonte fala em ticks, isso é dito.

**De onde vem cada valor.** "Texto" = a fonte escreve o número. "GIF" = lido na duração dos quadros do tutorial, vale como ponto de partida. O que não tem fonte aberta está marcado como `(conhecimento geral, sem fonte aberta)`.

## Tabela de tempos por ação

| Ação | Quadros | ms por quadro | Total | Origem |
|---|---|---|---|---|
| Idle simples | 2 a 6 | 100 a 200 | 400 a 800 | [saint11](https://saint11.art/blog/pixel-art-tutorials/) (GIF), [SLYNYRD 8](https://www.slynyrd.com/blog/2018/8/19/pixelblog-8-intro-to-animation) |
| Idle de luta (48×92) | 8 | 100×4 + 50×4 | 600 | [SLYNYRD 52](https://www.slynyrd.com/blog/2024/9/26/pixelblog-52-idle-fighting-stance) |
| Andar de lado | 8 | 120 a 140 | 960 a 1120 | [SLYNYRD 25](https://www.slynyrd.com/blog/2020/1/23/pixelblog-25-motion-cycles), [run-n-gun](https://www.slynyrd.com/blog/2026/1/26/side-view-run-n-gun) |
| Andar detalhado | 12 | 100 | 1200 | saint11 (GIF) |
| Andar visto de cima | 6 | 100 | 600 | saint11 (GIF) |
| Correr de lado | 8 | 80 | 640 | [SLYNYRD 8](https://www.slynyrd.com/blog/2018/8/19/pixelblog-8-intro-to-animation) (texto) |
| Correr econômico | 4 | 160 | 640 | SLYNYRD 8 (texto) |
| Correr, sprite de 8×16 | 8 | 60 | 480 | [run-n-gun](https://www.slynyrd.com/blog/2026/1/26/side-view-run-n-gun) |
| Correr visto de cima | 6 | 100 | 600 | [SLYNYRD 58](https://www.slynyrd.com/blog/2025/10/2/pixelblog-58-top-down-character-animation-part-3) |
| Pular | 1 de subida + 3 de inversão no topo | 80 | conforme a física | saint11 (GIF) |
| Cair | loop de 2 | 80 | até tocar o chão | saint11 (GIF) |
| Pousar | 4, interrompível | 80 | 320 | saint11 (GIF) |
| Rolamento | 7 | 80 | 560 | saint11 (GIF) |
| Dash / investida | loop de 2 a 3 | 80 | enquanto durar | saint11 (GIF) |
| Deslizar | 1 preparo + loop + 2 saída | 80 | variável | saint11 (GIF) |
| Soco rápido (jab) | 5 | 50/100/50/50/50 | 300 | [SLYNYRD 53](https://www.slynyrd.com/blog/2024/11/25/pixelblog-53-punches-and-kicks) |
| Soco forte (cross) | 7 | 50/50/50/100/100/50/50 | 450 | SLYNYRD 53 |
| Espada de lado | 7 | 50/100/50/100/50/50/50 | 450 | [SLYNYRD 9](https://www.slynyrd.com/blog/2018/9/8/pixelblog-9-melee-attacks) |
| Espada vista de cima | 6 | 100/50/50/50/100/50 | 400 | [SLYNYRD 56](https://www.slynyrd.com/blog/2025/5/23/pixelblog-56-top-down-character-attack-animation) |
| Estocada de lança | 6 | 200/50/50/50/150/50 | 550 | SLYNYRD 56 |
| Martelo (pesado) | 6 | 250/50/50/50/300/100 | 800 | SLYNYRD 56 |
| Tiro de arma | 3 | 60 | 180 | run-n-gun |
| Arco | 13 | não publicado | não publicado | [LPC](https://github.com/LiberatedPixelCup/Universal-LPC-Spritesheet-Character-Generator) |
| Conjurar | 7 | não publicado | não publicado | LPC |
| Bloquear | 4 | 80 | 320 | contagem: [Monsters Creatures Fantasy](https://luizmelo.itch.io/monsters-creatures-fantasy); ms: saint11 (GIF) |
| Levar dano | 4 a 6 | 50 a 100 | 200 a 500 | contagem: LPC e Monsters Creatures; ms: `(conhecimento geral, sem fonte aberta)` |
| Morrer (inimigo comum) | 4 | 100 | 400 | contagem: Monsters Creatures; ms: saint11 (GIF) |
| Morrer (chefe) | 14 | 100 | 1400 | contagem: [Mecha Golem](https://darkpixel-kronovi.itch.io/mecha-golem-free); ms: saint11 (GIF) |
| Voar batendo asas | 7 a 8 | 80 | 560 a 640 | SLYNYRD 25, saint11 (GIF) |
| Flutuar | 6 a 8 | 100 a 150 | 600 a 1200 | saint11 (forma da onda); contagem: `(conhecimento geral, sem fonte aberta)` |
| Planar | 2 a 4 em loop | 120 a 200 | 240 a 800 | `(conhecimento geral, sem fonte aberta)` |

Sugestão para as duas linhas sem tempo publicado, a calibrar no jogo: arco com 60 a 80 ms nos quadros de puxar, 150 a 250 ms na mira, 50 ms na soltura; conjurar com 80 ms nos gestos e 150 a 200 ms na pose de liberação `(conhecimento geral, sem fonte aberta)`.

## Fundamentos

### Os 12 princípios traduzidos para pixels
- **O que é:** a lista clássica da animação, reescrita para uma grade pequena.
- **Quando usar:** como revisão de qualquer animação que "não convence".
- **Como fazer:**

| Princípio | Em pixel art |
|---|---|
| Comprimir e esticar | 1 px a menos na altura, 1 px a mais na largura; massa constante |
| Antecipação | 1 pose no sentido contrário, 50 a 250 ms conforme o peso |
| Encenação | silhueta legível em preto puro |
| Direto x pose a pose | pose a pose para personagem; direto para fogo e fumaça |
| Continuidade e sobreposição | cabelo e capa atrasam 1 ou 2 quadros |
| Acelerar e desacelerar | mais tempo nos extremos, não mais desenhos |
| Arcos | mão e ponta da arma seguem curva; confira ligando os pontos |
| Ação secundária | respiração, olhar, brilho do metal |
| Tempo | muda peso: mesmos desenhos, ms diferentes |
| Exagero | braço e arma alongados no quadro extremo |
| Desenho sólido | volume e tamanho iguais entre quadros |
| Apelo | uma ideia forte por pose |

- **Erro comum:** aplicar tudo ao mesmo tempo num sprite de 16 px. Em baixa resolução, tempo e silhueta rendem mais que detalhe.
- **Fonte:** princípios em [Creative Bloq](https://www.creativebloq.com/advice/understand-the-12-principles-of-animation); a tradução em pixels combina saint11, SLYNYRD e prática geral.

### Poses-chave primeiro, intermediárias depois
- **O que é:** decidir as poses que contam a ação e só então preencher.
- **Quando usar:** sempre que houver personagem.
- **Como fazer:**
  1. Desenhe as poses extremas em massas chapadas, uma cor por membro.
  2. Rode em loop com o tempo final. Se a ação já se entende, as chaves estão certas.
  3. Acrescente intermediária só onde o olho "pula".
  4. Detalhe, luz e contorno entram por último.
- **Números:** uma corrida se resolve com 3 poses (passada, passagem, passada oposta) mais a passagem repetida; o ciclo completo usa 8.
- **Erro comum:** excesso de intermediárias. A animação fica lisa e perde energia.
- **Fonte:** [SLYNYRD 8](https://www.slynyrd.com/blog/2018/8/19/pixelblog-8-intro-to-animation), [SLYNYRD 25](https://www.slynyrd.com/blog/2020/1/23/pixelblog-25-motion-cycles), [saint11](https://saint11.art/blog/pixel-art-tutorials/).

### Cadência em 1s, 2s e 3s
- **O que é:** quantos quadros de filme cada desenho dura. A 24 por segundo, em 1s são 24 desenhos, em 2s são 12, em 3s são 8.
- **Quando usar:** para escolher a taxa de amostragem ao partir de vídeo, 3D ou mocap.
- **Como fazer:** normal em 2s (cerca de 83 ms), ação rápida em 1s (42 ms), criatura gigante em 3s (125 ms). Varie dentro da mesma animação.
- **Erro comum:** taxa fixa em tudo, o que tira o peso do golpe.
- **Fonte:** [iD Tech](https://www.idtech.com/blog/what-does-animating-on-ones-twos-and-threes-mean), [Animation Obsessive](https://animationobsessive.substack.com/p/a-subtle-art-with-visceral-power).

### Limite de pixels por quadro
- **O que é:** quanto cada parte pode andar entre dois quadros sem parecer teleporte ou tremor.
- **Quando usar:** ao converter movimento contínuo em poses, e ao revisar um loop.
- **Como fazer (sprite de 48×92, idle):** cabeça e tronco 1 px, ombros e cotovelos 2 px, punho até 4 px. Quanto mais longe do centro, maior o passo.
- **Ajuste por tamanho:** em 16 a 32 px, 1 px já é muito; mova só uma parte por quadro. Em corrida de 26×32 a cabeça faz −1, −1, +2 px.
- **Ataque é exceção:** no golpe a mão atravessa a tela em um quadro, e o smear cobre o vazio.
- **Erro comum:** tudo se move 1 px junto. O corpo vira um elevador.
- **Fonte:** [SLYNYRD 52](https://www.slynyrd.com/blog/2024/9/26/pixelblog-52-idle-fighting-stance), [SLYNYRD 55](https://www.slynyrd.com/blog/2025/3/24/pixelblog-55-top-down-character-animation).

### Aceleração por passos inteiros
- **O que é:** curva de movimento quantizada na grade.
- **Quando usar:** pulos, quedas, projéteis, menus.
- **Como fazer:** subida de bola em passos de 4, 3, 2, 1 px e uma pausa no topo; descida ao contrário. Para golpe, apague o quadro do meio: o olho completa. Para chegada com peso, passe 1 px do ponto e volte.
- **Erro comum:** passos como 2, 3, 2, 3, que são lidos como tremor.
- **Fonte:** [saint11, artigo 3](https://saint11.art/pixel_art_articles/article3/), [saint11, tutoriais](https://saint11.art/blog/pixel-art-tutorials/) (Easings).

## Locomoção

### Idle que respira
- **O que é:** o loop mais visto do jogo.
- **Como fazer:**
  1. Quadro A: pose neutra. Quadro B: o tronco desce 1 px, os joelhos dobram, os braços abrem 1 px. Pés parados.
  2. Com 6 quadros ou mais, o cabelo e a capa repetem o movimento 1 quadro depois.
  3. O rosto se move depois da silhueta da cabeça.
  4. Segure os extremos por mais tempo que as passagens.
  5. A cada 4 a 8 ciclos, um extra: piscar, olhar para o lado, coçar.
- **Números:** 600 ms para lutador tenso (descida mais rápida que a subida), 800 a 1200 ms para personagem calmo.
- **Erro comum:** esticar e encolher a figura inteira por escala. As pernas precisam absorver o movimento.
- **Fonte:** [SLYNYRD 52](https://www.slynyrd.com/blog/2024/9/26/pixelblog-52-idle-fighting-stance), [saint11](https://saint11.art/blog/pixel-art-tutorials/); duração do personagem calmo e intervalo do extra: `(conhecimento geral, sem fonte aberta)`.

### Caminhada de 8 poses
- **O que é:** quatro poses por passo, repetidas com a outra perna.
- **Quando usar:** personagem principal, de 24 px para cima.
- **Como fazer:**

| Quadro | % do ciclo | Pose | Perna da frente | Perna de trás | Braços | Corpo |
|---|---|---|---|---|---|---|
| 1 | 0 | contato | esticada, calcanhar no chão | ponta do pé | mais abertos | a meia altura |
| 2 | 12,5 | baixo | dobra e recebe o peso | sai do chão | começam a voltar | mais baixo |
| 3 | 25 | passagem | reta, sustenta | joelho cruza a de apoio | junto ao corpo | subindo |
| 4 | 37,5 | alto | empurra na ponta | avança | começam a abrir | mais alto |
| 5 a 8 | 50 a 87,5 | iguais com a outra perna | | | | |

  - Braço da frente é sempre o oposto da perna da frente.
  - O pé apoiado anda para trás a mesma distância em cada quadro. É isso que impede o deslizamento.
  - A cabeça atrasa e oscila só 1 px em sprites de até 48 px.
- **Duas convenções, não misture:**
  - **Desenho clássico, como em saint11:** é a da coluna "Corpo" acima. Mais baixo logo depois do contato, mais alto na pose "alto". Tem mais peso e mais caricatura.
  - **Biomecânica e SLYNYRD 50:** corpo mais baixo no contato (quadro 1) e mais alto na passagem (quadro 3). É a que o mocap entrega.
- **Erro comum:** pé de apoio com passo irregular; braço e perna do mesmo lado juntos.
- **Fonte:** [SLYNYRD 50](https://www.slynyrd.com/blog/2024/5/24/pixelblog-50-human-walk-cycle), [SLYNYRD 25](https://www.slynyrd.com/blog/2020/1/23/pixelblog-25-motion-cycles), [saint11](https://saint11.art/blog/pixel-art-tutorials/), [Gait, Wikipedia](https://en.wikipedia.org/wiki/Gait_(human)).

### Caminhada econômica de 4 e 6 quadros
- **O que é:** corte do ciclo de 8 mantendo a duração total.
- **Quando usar:** sprites de 16 a 24 px, figurantes, 8 direções.
- **Como fazer:** com 6, retire a pose "baixo" de cada passo. Com 4, fique com contato e passagem de cada lado e dobre o tempo (160 ms em vez de 80). Com 3 desenhos, faça passo A, neutro, passo B e repita o neutro.
- **Erro comum:** cortar quadros e manter os ms: o ciclo dobra de velocidade.
- **Fonte:** [SLYNYRD 8](https://www.slynyrd.com/blog/2018/8/19/pixelblog-8-intro-to-animation), [SLYNYRD 22](https://www.slynyrd.com/blog/2019/10/21/pixelblog-22-top-down-character-sprites), [RPG Maker MZ](https://rpgmakerofficial.com/product/MZ_help-en/01_11_01.html) (3 padrões por direção).

### Corrida
- **O que é:** ciclo com fase aérea. Em algum quadro nenhum pé toca o chão; se isso não existe, é caminhada rápida.
- **Como fazer (8 quadros, 80 ms):**
  1. Contato: perna da frente quase reta, tronco inclinado para a frente.
  2. Recuo: ponto mais baixo e mais estreito.
  3. Passagem: joelho livre sobe, perna de apoio empurra.
  4. Salto: ponto mais alto, pernas abertas no ar.
  5. a 8. Repita com a outra perna.
  - Cotovelos perto de 90°, passada maior que a da caminhada.
  - Com 6 quadros retire o recuo; com 4 fique com contato e passagem.
- **Erro comum:** corrida igual à caminhada com tempo menor. Mude inclinação, passada e altura do joelho.
- **Fonte:** [SLYNYRD 8](https://www.slynyrd.com/blog/2018/8/19/pixelblog-8-intro-to-animation), [saint11](https://saint11.art/blog/pixel-art-tutorials/), [Running, Wikipedia](https://en.wikipedia.org/wiki/Running).

### Andar e correr em vista de cima
- **O que é:** o ciclo com a passada quase escondida pela câmera.
- **Como fazer:** desenhe 3 quadros e espelhe para os outros 3. O que conta a passada é a altura do corpo, o joelho que avança e a troca dos braços. Subindo a tela, mexa menos: o corpo cobre as pernas. Em 26×32, corrida de 6 quadros a 100 ms, cabeça −1, −1, +2 px.
- **Camadas:** anime primeiro o corpo sem equipamento; capa, espada e escudo em camadas próprias. Reduza o balanço do braço que carrega a arma.
- **Erro comum:** cores demais em figura pequena: a cada quadro o miolo tremula. Reduza cores antes de corrigir desenho.
- **Fonte:** [SLYNYRD 55](https://www.slynyrd.com/blog/2025/3/24/pixelblog-55-top-down-character-animation), [SLYNYRD 58](https://www.slynyrd.com/blog/2025/10/2/pixelblog-58-top-down-character-animation-part-3), [saint11](https://saint11.art/blog/pixel-art-tutorials/).

### Pulo, queda e pouso
- **O que é:** quatro clipes, não um: subir, inverter, cair, pousar. A física do jogo decide quanto cada um dura.
- **Como fazer:**
  1. **Subir:** 1 pose esticada, segurada enquanto a velocidade for para cima. Para o jogador, sem preparo: a resposta precisa ser imediata.
  2. **Inverter:** 3 quadros de 80 ms no topo.
  3. **Cair:** loop de 2 quadros; braços sobem, cabelo e roupa tremulam para cima.
  4. **Pousar:** 4 quadros com o corpo comprimido, e poeira. Deve poder ser interrompido por andar, pular ou atacar.
- **Sprite de 8×16:** 2 poses bastam (subindo, descendo) e o pouso reaproveita o agachado.
- **Erro comum:** tocar o pulo como clipe de duração fixa. Em altura diferente, os pés chegam antes da pose.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/), [run-n-gun](https://www.slynyrd.com/blog/2026/1/26/side-view-run-n-gun).

### Esquiva: rolamento, dash e deslize
- **O que é:** deslocamento curto com invulnerabilidade.
- **Como fazer:**
  - **Rolamento, 7 quadros de 80 ms:** 1 mãos no chão; 2 a 5 giro, com cada quadro redesenhado; 6 passa do ponto; 7 volta ao idle.
  - **Dash:** loop de 2 a 3 quadros com pose alongada e linhas de velocidade.
  - **Deslize:** 1 preparo, loop, 2 de saída.
  - **Leitura:** troque a cor por instantes. Em Hyper Light Drifter o dash pisca em ciano e fúcsia.
- **Eventos:** `invulneravel_ini` no primeiro quadro, `invulneravel_fim` antes da recuperação. Referência medida em Dark Souls 3: 433 ms de invulnerabilidade desde o início do rolamento médio.
- **Erro comum:** girar o sprite por rotação de 45°: os pixels se quebram. Redesenhe.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/), [Game Developer, Dark Souls 3](https://www.gamedeveloper.com/game-platforms/anatomy-of-an-enemy-attack-in-dark-souls-3), [Beau Blyth](https://medium.com/subpixelfilms-com/big-stakes-and-small-details-beau-blyth-on-samurai-gunn-hyper-light-drifter-and-the-joys-and-7c6f51cbb8fa).

### Voar, flutuar e planar
- **Voar com asas (8 quadros de 80 ms):** a asa funciona como um braço, com ombro, cotovelo e pulso; a ponta atrasa. Quando a asa desce, o corpo sobe. Curva vertical do corpo em saint11: +1, +1, +1, −3, −1, +1, 0 (positivo = desce). Extremos nos quadros 1 e 4, smear no 3.
- **Flutuar (mago, fantasma):** deslocamento por seno, `y = A · sen(t)`, com A de 1 px até 32 px de altura e de 2 a 3 px até 96 px. Pernas soltas, pontas dos pés para baixo, barra do manto atrasada 1 ou 2 quadros. A sombra no chão encolhe quando a figura sobe.
- **Planar:** asas ou capa abertas e quase fixas; 2 a 4 quadros só de tremor na borda; corpo inclinado de 10° a 20° no sentido do voo.
- **Erro comum:** asa que sobe e desce como tábua; sombra parada durante a flutuação.
- **Fonte:** [SLYNYRD 25](https://www.slynyrd.com/blog/2020/1/23/pixelblog-25-motion-cycles), [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Wings, Holograms-Ghosts). Amplitude por altura, sombra e a linha de planar: `(conhecimento geral, sem fonte aberta)`.

## Combate

### Anatomia de um ataque
- **O que é:** a sequência que toda arma segue. Na linguagem de jogos de luta: preparo (startup), ativo (active), recuperação (recovery).
- **Como fazer:** postura → antecipação → smear → acerto → continuação → recuperação → passa do ponto → idle.
  - O acerto dura mais que os vizinhos (100 ms contra 50). Segurar a pose é o que dá impacto.
  - A continuação é o acerto com +1 px no mesmo sentido.
  - "Passa do ponto" é o idle com −1 px.
- **Peso muda o tempo, não o smear:** arma pesada ganha ms na antecipação e na recuperação; o smear continua em 50 ms.
- **Jogador x inimigo:** no jogador, preparo mínimo ou nenhum, porque a resposta ao botão vale mais. No inimigo, preparo longo e visível (ver 05). As fontes divergem em recomendar antecipação; esta divisão resolve o conflito.
- **Erro comum:** distribuir o tempo por igual entre os quadros.
- **Fonte:** [SLYNYRD 9](https://www.slynyrd.com/blog/2018/9/8/pixelblog-9-melee-attacks), [SLYNYRD 53](https://www.slynyrd.com/blog/2024/11/25/pixelblog-53-punches-and-kicks), [saint11](https://saint11.art/blog/pixel-art-tutorials/), [Dustloop](https://www.dustloop.com/w/Using_Frame_Data).

### Ataque por tipo de arma
- **Quando usar:** ao escolher o clipe conforme o equipamento.

| Arma | Caminho | Preparo | Golpe | Pose segurada | Particularidade |
|---|---|---|---|---|---|
| Punho / adaga | reto, curto | nenhum | 50 ms | 100 ms | smear pequeno, encadeia em combo |
| Espada | arco de 90° ou mais | 100 ms | 3 × 50 ms | 100 ms | crescente; volta por outro arco |
| Lança | reto e longo | 200 ms | 3 × 50 ms | 150 ms | braço alongado, smear fino |
| Martelo / machado | arco de cima | 250 ms | 2 × 50 ms + rebote de 50 | 300 ms | tremor de tela, volta lenta (100 ms) |
| Arco | puxa para trás | mira segurada | soltura em 1 quadro | curta | corda e braço voltam antes do corpo |
| Cajado | sobe e aponta | gesto de 2 a 4 quadros | liberação em 1 quadro | 150 a 200 ms | a luz do efeito banha o corpo (ver 06) |

- **Erro comum:** um único golpe reaproveitado para todas as armas. O jogador lê a arma pelo caminho e pelo tempo.
- **Fonte:** [SLYNYRD 9](https://www.slynyrd.com/blog/2018/9/8/pixelblog-9-melee-attacks), [SLYNYRD 56](https://www.slynyrd.com/blog/2025/5/23/pixelblog-56-top-down-character-attack-animation); linhas de arco e cajado: `(conhecimento geral, sem fonte aberta)`, com contagem de quadros do LPC.

### Smear (borrão desenhado)
- **O que é:** um quadro em que a arma ou o membro vira uma mancha no trajeto.
- **Quando usar:** quando a parte atravessa mais que a própria largura em um quadro.
- **Como fazer:**
  1. Quadros de 50 ms: 1 só em golpe lateral curto; 2 ou 3 seguidos em arco longo visto de cima.
  2. Forma em crescente ou cunha, com ponta fina na origem e cheia no destino.
  3. Duas ou três cores chapadas da própria arma: clara na borda de ataque, escura na cauda.
  4. Só no sentido do golpe. Nunca na antecipação nem na recuperação.
  5. Cantos angulosos dão corte; cantos redondos dão peso mole.
- **Erro comum:** desfoque com transparência em degradê, que quebra a paleta e parece filtro.
- **Fonte:** [SLYNYRD 9](https://www.slynyrd.com/blog/2018/9/8/pixelblog-9-melee-attacks), [SLYNYRD 53](https://www.slynyrd.com/blog/2024/11/25/pixelblog-53-punches-and-kicks), [SLYNYRD 56](https://www.slynyrd.com/blog/2025/5/23/pixelblog-56-top-down-character-attack-animation), [GamineAI](https://gamineai.com/blog/pixel-art-combat-fx-hitstop-smear-frames-impact-timing-2026).

### Bloquear
- **O que é:** pose segurada que reage só quando é atingida.
- **Como fazer:** entrada de 1 quadro; pose estável em loop; ao ser atingido, um quadro de contraste e recuo de 1 a 2 px apenas na região do escudo; faísca redonda, sem estilhaços, para não parecer dano. Quem usa armadura mexe pouco e demora mais a voltar.
- **Erro comum:** o corpo inteiro reage: o jogador entende que levou dano.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Defend); recuo em px: `(conhecimento geral, sem fonte aberta)`.

### Levar dano
- **O que é:** confirmação de que o golpe valeu.
- **Como fazer:** o primeiro quadro já é a pose mais exagerada, sem aceleração. Pisca 1 a 2 ticks em branco, vermelho **ou** cores invertidas, um estilo só no jogo inteiro. Depois 2 a 4 quadros de volta.
- **Erro comum:** começar devagar. Impacto é instantâneo; lenta é a recuperação.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Death), [SLYNYRD 31](https://www.slynyrd.com/blog/2020/12/14/pixelblog-31-shmup-sprite-design), [GamineAI](https://gamineai.com/blog/pixel-art-combat-fx-hitstop-smear-frames-impact-timing-2026).

### Morrer
- **Humanoide:** impacto (1 quadro, o mais forte) → tentativa de se manter → desiste (joelhos cedem, braços e cabeça atrasam) → chão (afunda 1 px, braço quica, repouso). 100 ms por quadro.
- **Inimigo pequeno:** espreme → comprime → quadro de contraste → explosão em pedaços.
- **Erro comum:** girar o sprite 90° e apagar. Outro: corpo que continua respirando no último quadro.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/).

### Hit-stop (congelamento no impacto)
- **O que é:** parar atacante e alvo por alguns ticks no momento do acerto.
- **Quando usar:** todo golpe corpo a corpo que acerta. Nunca em golpe no ar.
- **Valores de partida, em ticks de 60 por segundo:**

| Golpe | Ticks | ms |
|---|---|---|
| Leve | 2 a 4 | 33 a 67 |
| Médio | 4 a 6 | 67 a 100 |
| Pesado | 6 a 10 | 100 a 167 |
| Chefe / finalização | 12 a 18 | 200 a 300 |

- **Como fazer:** congele no quadro de acerto, não no smear. As partículas continuam. Durante a pausa o alvo pode tremer 1 px.
- **Erro comum:** congelar o jogo inteiro, incluindo a entrada do jogador.
- **Fonte:** [GamineAI](https://gamineai.com/blog/pixel-art-combat-fx-hitstop-smear-frames-impact-timing-2026), [Free Game Sprites](https://freegamesprites.com/es/news/game-feel-2d-combat-juice-tricks), [Saltmire](https://dev.to/saltmire/godot-4-screen-shake-and-hit-stop-in-one-script-11eh) (60 a 120 ms), [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Impact). As três primeiras são blogs: trate como valor inicial.

### Tremor de tela
- **O que é:** deslocar a câmera por pouco tempo.
- **Como fazer:** guarde um valor "trauma" de 0 a 1; some a cada impacto, reduza com o tempo e use **trauma ao quadrado** como intensidade. Golpe leve: 1 a 2 px por 100 ms. Pesado: 4 a 8 px por 250 ms. Desloque em pixels inteiros da resolução do jogo.
- **Erro comum:** tremor em golpe leve repetido. Cansa e esconde a leitura. Ofereça opção de desligar.
- **Fonte:** [Saltmire](https://dev.to/saltmire/godot-4-screen-shake-and-hit-stop-in-one-script-11eh), [Free Game Sprites](https://freegamesprites.com/es/news/game-feel-2d-combat-juice-tricks); pixels inteiros e opção de desligar: `(conhecimento geral, sem fonte aberta)`.

### Eventos de jogo dentro do clipe
- **O que é:** marcas em quadros específicos para o motor disparar som, dano e efeitos.
- **Como fazer:**

| Evento | Onde marcar |
|---|---|
| `contato_e`, `contato_d` | quadros 1 e 5 da caminhada de 8 (som e poeira do passo) |
| `golpe` | primeiro quadro em que a lâmina alcança o alvo |
| `projetil` | pose de liberação, com a mão ou a ponta do cajado estendida |
| `impacto` | quadro que toca o chão (pouso, martelo) |
| `invulneravel_ini`, `invulneravel_fim` | início da esquiva e antes da recuperação |

  - A caixa de acerto cobre o smear e o quadro de acerto, nada além.
  - A caixa do corpo do jogador deve ser menor que o desenho; não inclua chapéu, capa e cabelo.
- **Erro comum:** a caixa segue o contorno do sprite e muda a cada quadro do idle.
- **Fonte:** noção de preparo/ativo/recuperação em [Dustloop](https://www.dustloop.com/w/Using_Frame_Data); os nomes são os usados pela ferramenta; tamanho das caixas: `(conhecimento geral, sem fonte aberta)`.

## Acabamento

### Movimento secundário com atraso
- **O que é:** capa, cabelo, manto, fita e cauda chegam depois do corpo.
- **Como fazer:**
  1. Divida a peça em 3 ou 4 nós, da raiz à ponta.
  2. A raiz acompanha o corpo; cada nó repete o anterior 1 quadro depois.
  3. A ponta passa do lugar e volta quando o corpo para: 2 a 4 quadros.
  4. Em repouso, onda de seno defasada: 8 quadros para vento fraco, 6 para médio, 4 para forte.
- **Números de tecido ao vento:** pontos de fluxo a cada 12 px, andando 2 px por quadro. A onda cresce da raiz para a ponta.
- **Erro comum:** o tecido inteiro balança como uma placa.
- **Fonte:** [SLYNYRD 33](https://www.slynyrd.com/blog/2021/7/16/pixelblog-33-wind-effects), [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Fabric); nós e quadros para assentar: `(conhecimento geral, sem fonte aberta)`.

### Comprimir e esticar
- **O que é:** deformar para mostrar força, mantendo a massa.
- **Como fazer:** perdeu 2 px de altura, ganhe largura equivalente na mesma área. Prepare no sentido oposto ao do movimento. Pouso: comprimido 1 quadro, depois normal.
- **Limite:** carne, gosma e pano deformam. Metal, osso e pedra não: mova as peças.
- **Erro comum:** escalar o sprite no motor, o que cria pixels de tamanhos diferentes.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Squash, Metal, Resizing).

### Animação subpixel
- **O que é:** simular meio pixel trocando cores no miolo, sem mover o contorno.
- **Quando usar:** idle, respiração, tecido lento, luz que passa.
- **Como fazer:** avance a quebra entre luz e sombra em 1 px enquanto a silhueta fica parada; no quadro seguinte mova a silhueta. Use só cores que já estão na rampa. Um exemplo comentado é Fio, um sprite de 34 px cujo idle quase só troca cores.
- **Erro comum:** tons demais no meio do caminho: a figura fica borrada.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Subpixel), [Some Animator Wannabe](https://someanimatorwannabe.substack.com/p/animator-techniques-sub-pixel-animation).

### Limpeza de loop
- **O que é:** a última passada antes de exportar.
- **Como fazer:**
  1. O último quadro não repete o primeiro.
  2. Procure pixel órfão que aparece em um quadro só: em loop ele pisca.
  3. Fixe pontos de tensão das dobras; mova apenas o que está entre eles.
  4. Confira o volume: sobreponha dois quadros com 50% de opacidade.
  5. Em peças independentes, use durações diferentes para esconder a repetição.
  6. Personagem assimétrico não pode ter meio ciclo espelhado.
- **Fonte:** [SLYNYRD 8](https://www.slynyrd.com/blog/2018/8/19/pixelblog-8-intro-to-animation), [SLYNYRD 50](https://www.slynyrd.com/blog/2024/5/24/pixelblog-50-human-walk-cycle), [saint11](https://saint11.art/blog/pixel-art-tutorials/); sobreposição a 50%: `(conhecimento geral, sem fonte aberta)`.

## Exportar para o jogo

### Sprite sheet sem surpresa
- **Como fazer:**
  1. Célula de tamanho único para todos os clipes do personagem, dimensionada pelo maior quadro (o ataque).
  2. Âncora fixa: centro entre os pés, na mesma coluna e linha em todos os quadros.
  3. Uma linha por animação; direções em linhas seguidas.
  4. Margem de 1 a 2 px entre células, ou borda repetida (extrude), para não vazar vizinho.
  5. PNG com transparência, sem redimensionar e sem compressão com perda.
- **Padrões prontos:** LPC usa 64×64, 4 direções e células de 128 px para armas grandes. RPG Maker MZ usa 48×48, 3 padrões × 4 direções.
- **Erro comum:** recortar cada quadro ao mínimo sem guardar o deslocamento: o personagem samba.
- **Fonte:** [LPC](https://github.com/LiberatedPixelCup/Universal-LPC-Spritesheet-Character-Generator), [RPG Maker MZ](https://rpgmakerofficial.com/product/MZ_help-en/01_11_01.html), [Aseprite CLI](https://www.aseprite.org/docs/cli/), [SLYNYRD 38](https://www.slynyrd.com/blog/2022/5/24/pixelblog-38-metroid-study) (âncora na mesma coluna).

### JSON no formato do Aseprite
- **O que é:** o formato de metadados mais aceito por ferramentas e motores.
- **Como fazer:** gere a imagem e um JSON com:
  - `frames[]`: `filename`, `frame {x,y,w,h}`, `rotated`, `trimmed`, `spriteSourceSize`, `sourceSize`, `duration` em **ms**.
  - `meta`: `image`, `size`, `scale` e, para cada animação, um item em `frameTags` com nome, quadro inicial, quadro final e direção (ida, volta, vai e vem).
  - No Aseprite: `--sheet`, `--data`, `--format json-array`, `--list-tags`, `--shape-padding`, `--extrude`, `--trim`.
- **Erro comum:** `trimmed: true` sem `spriteSourceSize` correto.
- **Fonte:** [CLI](https://www.aseprite.org/docs/cli/), [sprite sheet](https://www.aseprite.org/docs/sprite-sheet/), [tags](https://www.aseprite.org/docs/tags/), [exemplo de JSON](https://gist.github.com/dacap/a32adb9248320326733a).

### Godot
- **Como fazer:** `AnimatedSprite2D` com um recurso `SpriteFrames`. Cada animação tem FPS e modo de loop próprios. A duração do quadro é **relativa**: em `add_frame(anim, textura, duration)`, 1.0 = um quadro no FPS da animação. Para converter de ms: escolha FPS 20 (50 ms) e use `duration = ms / 50`. Assim 100 ms = 2.0 e 250 ms = 5.0.
- **Erro comum:** gravar ms direto em `duration`; filtro de textura ligado, que borra.
- **Fonte:** [animação 2D](https://docs.godotengine.org/en/stable/tutorials/2d/2d_sprite_animation.html), [SpriteFrames](https://docs.godotengine.org/en/stable/classes/class_spriteframes.html); filtro: `(conhecimento geral, sem fonte aberta)`.

### Unity
- **Como fazer:** Filter Mode = Point, Compression = None, o mesmo Pixels Per Unit em todos os sprites, pivô definido em pixels, encaixe de grade = 1/PPU, componente Pixel Perfect Camera. O pacote Aseprite Importer lê o arquivo original e gera os clipes e o Animator.
- **Erro comum:** PPU diferente entre personagem e cenário: os pixels ficam de tamanhos diferentes.
- **Fonte:** [Sprite](https://docs.unity3d.com/Manual/texture-type-sprite.html), [Pixel Perfect](https://docs.unity3d.com/Packages/com.unity.2d.pixel-perfect@5.0/manual/index.html), [Aseprite Importer](https://docs.unity3d.com/Packages/com.unity.2d.aseprite@1.1/manual/index.html).

### Revisão antes de entregar
- **Como fazer:** responda sim a tudo.
  1. Em silhueta preta, dá para saber a ação em cada pose-chave?
  2. O pé de apoio anda passos iguais?
  3. Há fase aérea na corrida?
  4. O acerto dura mais que o smear?
  5. Capa e cabelo chegam depois do corpo?
  6. A âncora está no mesmo pixel em todos os quadros?
  7. Nenhum quadro foi escalado ou girado por filtro?
  8. A paleta é a mesma do idle?
- **Fonte:** resume as seções acima; teste de silhueta em [Game Developer, 5 dicas](https://www.gamedeveloper.com/art/5-tips-for-making-great-animations-for-2d-games).

## Fontes

SLYNYRD (artigos abertos):
- https://www.slynyrd.com/blog/2018/8/19/pixelblog-8-intro-to-animation
- https://www.slynyrd.com/blog/2018/9/8/pixelblog-9-melee-attacks
- https://www.slynyrd.com/blog/2019/10/21/pixelblog-22-top-down-character-sprites
- https://www.slynyrd.com/blog/2020/1/23/pixelblog-25-motion-cycles
- https://www.slynyrd.com/blog/2020/12/14/pixelblog-31-shmup-sprite-design
- https://www.slynyrd.com/blog/2021/7/16/pixelblog-33-wind-effects
- https://www.slynyrd.com/blog/2022/5/24/pixelblog-38-metroid-study (lido em parte)
- https://www.slynyrd.com/blog/2024/5/24/pixelblog-50-human-walk-cycle
- https://www.slynyrd.com/blog/2024/9/26/pixelblog-52-idle-fighting-stance
- https://www.slynyrd.com/blog/2024/11/25/pixelblog-53-punches-and-kicks
- https://www.slynyrd.com/blog/2025/3/24/pixelblog-55-top-down-character-animation
- https://www.slynyrd.com/blog/2025/5/23/pixelblog-56-top-down-character-attack-animation
- https://www.slynyrd.com/blog/2025/10/2/pixelblog-58-top-down-character-animation-part-3
- https://www.slynyrd.com/blog/2026/1/26/side-view-run-n-gun

saint11 (página de tutoriais e imagens animadas vistas uma a uma):
- https://saint11.art/blog/pixel-art-tutorials/
- https://saint11.art/pixel_art_articles/article3/

Princípios, cadência e tempo de jogo:
- https://www.creativebloq.com/advice/understand-the-12-principles-of-animation
- https://www.idtech.com/blog/what-does-animating-on-ones-twos-and-threes-mean
- https://animationobsessive.substack.com/p/a-subtle-art-with-visceral-power
- https://www.gamedeveloper.com/art/5-tips-for-making-great-animations-for-2d-games
- https://www.gamedeveloper.com/game-platforms/anatomy-of-an-enemy-attack-in-dark-souls-3
- https://www.dustloop.com/w/Using_Frame_Data
- https://gamineai.com/blog/pixel-art-combat-fx-hitstop-smear-frames-impact-timing-2026
- https://freegamesprites.com/es/news/game-feel-2d-combat-juice-tricks
- https://dev.to/saltmire/godot-4-screen-shake-and-hit-stop-in-one-script-11eh
- https://someanimatorwannabe.substack.com/p/animator-techniques-sub-pixel-animation
- https://medium.com/subpixelfilms-com/big-stakes-and-small-details-beau-blyth-on-samurai-gunn-hyper-light-drifter-and-the-joys-and-7c6f51cbb8fa
- https://en.wikipedia.org/wiki/Gait_(human)
- https://en.wikipedia.org/wiki/Running

Folhas, formatos e motores:
- https://github.com/LiberatedPixelCup/Universal-LPC-Spritesheet-Character-Generator
- https://rpgmakerofficial.com/product/MZ_help-en/01_11_01.html
- https://luizmelo.itch.io/monsters-creatures-fantasy
- https://darkpixel-kronovi.itch.io/mecha-golem-free
- https://www.aseprite.org/docs/cli/
- https://www.aseprite.org/docs/sprite-sheet/
- https://www.aseprite.org/docs/tags/
- https://gist.github.com/dacap/a32adb9248320326733a
- https://docs.godotengine.org/en/stable/tutorials/2d/2d_sprite_animation.html
- https://docs.godotengine.org/en/stable/classes/class_spriteframes.html
- https://docs.unity3d.com/Manual/texture-type-sprite.html
- https://docs.unity3d.com/Packages/com.unity.2d.pixel-perfect@5.0/manual/index.html
- https://docs.unity3d.com/Packages/com.unity.2d.aseprite@1.1/manual/index.html

## O que ficou de fora

- **Tempos oficiais de arco e de conjuração.** Só achei contagem de quadros (13 e 7, no LPC). Os ms aqui são sugestão para calibrar.
- **Planar e flutuar** não têm contagem publicada nas páginas abertas.
- **Hit-stop e tremor** vêm de blogs, não de estúdios. Afirmações desses blogs sobre jogos famosos não foram repetidas, porque não pude confirmar.
- **Contagens de Hyper Light Drifter, Owlboy e Metal Slug:** as entrevistas abertas não trazem números de quadros.
- **Nadar, escalar, agarrar, montar e combos longos** não foram pesquisados. O LPC tem escalada de 6 quadros.
- **Animação esquelética 2D em tempo real** (Spine, DragonBones) não foi pesquisada.
