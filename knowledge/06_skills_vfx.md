# 06. Skills e efeitos visuais

Para quem: IA que opera a ferramenta e o desenvolvedor do jogo. Os tempos de personagem (conjurar, atacar) estão em `04_animacao.md`; aqui estão os efeitos.

**Como ler os tempos:** tudo em ms por quadro de animação. "GIF" = lido na duração dos quadros do tutorial do saint11, serve de ponto de partida. O que não tem fonte aberta está marcado.

**Regra que vale para tudo:** efeito em pixel art é **forma que muda**, não transparência que some. Cada quadro é desenhado com cores da paleta, bordas duras e sem desfoque.

## Fazer com o programa: comandos `skill` e `vfx`

```sh
pixelforce skill arte/maga --elemento fogo --alvo arte/lobo -o arte/bola_de_fogo   # a magia inteira
pixelforce vfx "bola de fogo, explosão de gelo, cura" -o arte/efeitos              # efeitos soltos
pixelforce vfx                                                                     # sem nada: lista os efeitos
```

**`skill`** monta a magia com personagens que você já gerou: quem lança precisa da ação `cast` (criatura usa `attack`) e o alvo, de `hurt`. Grava conjuração, projétil e impacto no tamanho de quem lança, e a cena em `previas/`: um GIF e um PNG com os três tempos. `eventos`, na resposta, diz o quadro em que o projétil sai da mão.

**`vfx`** grava cada efeito num sheet. Peça pelo nome da tabela ou como se fala; só o elemento (`gelo`) traz as três fases.

| Para | Efeitos |
|---|---|
| Magia inteira | `fogo_`, `gelo_`, `raio_`, `arcano_`, `veneno_`, `sombra_`, `sagrado_`, `agua_` ou `terra_` + `conjurar` (na mão), `projetil` (em voo), `impacto` (no alvo) |
| Suporte | `aura_loop`, `aura_cura`, `escudo` |
| Golpe | `corte_horizontal`, `corte_diagonal`, `estocada`, `impacto` |
| Chão e ar | `poeira`, `fumaca` |

- `--tamanho` é o lado do quadro, de 16 a 512. Para personagem de 110 px: 64 a 88 (padrão) no golpe e no projétil, 132 no impacto grande, 44 na poeira do pé.
- **Cor:** `efeito:cor` tinge qualquer um, com um elemento (`fogo_impacto:fogo_azul`, `corte_horizontal:vento`, `impacto:sangue`), uma cor (`escudo:roxo`) ou `#rrggbb`. `--cor` vale para todos do pedido.
- `--paleta heroi_idle.png` faz o efeito usar as cores do personagem. `--semente` muda o desenho da chama e dos estilhaços.
- **Direção:** projétil, cortes e estocada saem com uma animação por direção (`fogo_projetil_ne`), cada uma desenhada de novo. Não gire o sprite na engine: a grade de pixels quebra.

**Sincronizar com o personagem.** No `.json` do ataque ou da conjuração, `pixelforce.tags.<animação>.eventos` diz o quadro e a posição: `projetil` é onde nasce o projétil, `golpe` é quando acerta (ponha ali `impacto` ou o corte), `contato_e` e `contato_d` são as pisadas da poeira.

## Estrutura de uma skill

### Anatomia: carga, liberação, viagem, impacto, resíduo
- **O que é:** cinco fases com funções diferentes. Skill que pula uma delas parece solta do personagem ou do alvo.
- **Quando usar:** toda magia, tiro ou golpe especial.
- **Como fazer:**

| Fase | O que desenhar | Quadros | ms por quadro | Evento |
|---|---|---|---|---|
| Carga | partículas convergem para a mão, brilho cresce, corpo recolhe | 4 a 8 | 60 a 100 | |
| Liberação | clarão de 1 quadro na mão, braço estendido | 1 a 2 | 50 | `projetil` |
| Viagem | loop curto, forma alongada no sentido do voo | 2 a 6 | 60 | |
| Impacto | quadro de contraste, branco, forma angulosa | 3 a 4 | 50 a 80 | `impacto` |
| Resíduo | fumaça, brasa, rachadura, poça | 6 a 10 | 80 a 100 | |

- **Tempo mínimo da carga:** 250 ms para ser percebida. Se o adversário precisa reagir, some cerca de 400 ms.
- **Skill rápida do jogador:** corte a carga para 0 a 100 ms e compense com clarão e impacto fortes.
- **Erro comum:** gastar todos os quadros no projétil. O jogador lembra do impacto.
- **Fonte:** fases e tempos mínimos em [vfxdoc](https://vfxdoc.readthedocs.io/en/latest/vfx/authoringvfx/); clarão ao nascer e explosão de 3 quadros em [SLYNYRD 31](https://www.slynyrd.com/blog/2020/12/14/pixelblog-31-shmup-sprite-design); ms por quadro em [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Explosion, Bullets, SmokeSheet); número de quadros da carga: `(conhecimento geral, sem fonte aberta)`.

### Curva de energia: explode rápido, some devagar
- **O que é:** ataque, decaimento, sustentação e liberação, como numa nota musical.
- **Como fazer:** o tamanho máximo chega em 1 a 3 quadros. A partir daí cada quadro muda menos que o anterior. Fogo some primeiro, fumaça depois, brasa por último.
- **Números:** numa fumaça de 11 quadros, 1 é contraste, 2 são expansão e cerca de 8 são dissipação.
- **Erro comum:** crescer e encolher no mesmo ritmo: vira balão. Outro: se o efeito parece longo, ele está longo.
- **Fonte:** [vfxdoc](https://vfxdoc.readthedocs.io/en/latest/vfx/authoringvfx/), [saint11](https://saint11.art/blog/pixel-art-tutorials/) (SmokeSheet), [VFX Apprentice](https://www.vfxapprentice.com/blog/10-league-of-legends-vfx-design-tips).

### Quadro de contraste e flash
- **O que é:** um quadro escuro seguido de um quadro branco antes da explosão.
- **Quando usar:** impactos médios e grandes.
- **Como fazer:** quadro 1, forma chapada escura; quadro 2, a mesma forma quase branca; quadro 3, estrela angulosa na cor do elemento. O olho lê a virada como força.
- **Números:** 1 quadro cada, 50 a 80 ms. O clarão no alvo dura 1 a 2 ticks de 60 por segundo (17 a 33 ms).
- **Erro comum:** branco puro em vários quadros. O pico de claridade é só do flash. Ofereça opção para reduzir clarões, por causa de fotossensibilidade.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Explosion), [VFX Apprentice](https://www.vfxapprentice.com/blog/10-league-of-legends-vfx-design-tips), [GamineAI](https://gamineai.com/blog/pixel-art-combat-fx-hitstop-smear-frames-impact-timing-2026); opção de acessibilidade: `(conhecimento geral, sem fonte aberta)`.

### Camadas: atrás e à frente do personagem
- **O que é:** dividir o mesmo efeito em duas folhas, uma desenhada antes do corpo e outra depois.
- **Quando usar:** aura, cura, tornado, escudo, qualquer coisa que envolve.
- **Como fazer:**
  1. Desenhe o anel completo.
  2. Corte na linha dos pés: a metade de cima vai para trás, a de baixo vai para a frente.
  3. A camada da frente ocupa no máximo um terço do corpo e nunca cobre o rosto.
  4. Ordem de desenho: sombra no chão, efeito de trás, personagem, luz no personagem, efeito da frente, partículas.
- **Erro comum:** colar tudo por cima. O personagem parece atrás de um vidro.
- **Fonte:** pacote com cura em camadas de frente e de trás: [Super Pixel Fantasy FX 2](https://untiedgames.itch.io/super-pixel-fantasy-fx-pack-2); passos e limite de um terço: `(conhecimento geral, sem fonte aberta)`.

### Primário e secundário
- **O que é:** o primário informa (onde dói, para onde vai). O secundário enfeita.
- **Como fazer:** dê ao primário o maior contraste, a maior saturação e a borda mais definida. Secundário com menos valor, menor e mais curto. Escale o efeito pela importância da skill: básico pequeno, definitivo grande.
- **Teste:** apague o secundário. Se ainda dá para jogar, a hierarquia está certa.
- **Erro comum:** faísca tão clara quanto o projétil.
- **Fonte:** [VFX Apprentice](https://www.vfxapprentice.com/blog/10-league-of-legends-vfx-design-tips); o teste: `(conhecimento geral, sem fonte aberta)`.

### Tamanho e quantidade de quadros
- **Referências medidas em pacotes prontos:**

| Efeito | Célula (grande / pequena) | Fonte |
|---|---|---|
| Magias variadas | cerca de 64×64, 6 a 12 quadros | [Gothicvania Magic 8](https://ansimuz.itch.io/gothicvania-magic-pack-8) |
| Terra | 160×128 / 80×64 | [Super Pixel Fantasy FX 2](https://untiedgames.itch.io/super-pixel-fantasy-fx-pack-2) |
| Gelo | 192 / 96 | idem |
| Raio | 64×128 / 32×64 | idem |
| Veneno e cura | 128 / 64 | idem |

- **Como fazer:** o pixel do efeito tem o mesmo tamanho do pixel do personagem. Para ficar maior, desenhe maior.
- **Erro comum:** ampliar o efeito no motor: pixels gigantes ao lado de pixels finos.
- **Fonte:** as da tabela; regra de escala em [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Resizing).

## Elementos

### Tabela de cor, forma e movimento
| Elemento | Do claro ao escuro | Forma | Movimento | ms |
|---|---|---|---|---|
| Fogo | creme, amarelo, laranja, vermelho, marrom | gota com línguas em S | sobe | 100 |
| Gelo | branco, ciano, azul, azul-violeta (6 tons) | cristal, rachadura | surge de uma vez, para, quebra | 100 |
| Raio | branco, ciano ou amarelo, azul ou roxo | zigue-zague que ramifica | aparece inteiro e pisca | 80 |
| Vento | 2 cores claras | arco, disco | espiral, zigue-zague | 60 |
| Água | espuma branca, ciano, azul, azul-escuro | oval, lâmina, respingo | escorre, no máximo 1 px por quadro | 100 |
| Terra | bege, marrom, marrom-escuro | bloco anguloso | sobe rápido, cai pesado, quica | 80 |
| Luz | quase branco, amarelo-claro e vizinhos | redonda, quadrada, símbolo | lenta, sobe ou desce | 70 |
| Trevas | roxo, complementar pontual, miolo preto | ponta aguda, espiral | fumaça lenta que gira | 60 |
| Cura | branco, verde-claro, verde | cruz, anel, grão que sobe | sobe suave | 80 |
| Veneno | verde-amarelado, verde-escuro, roxo | bolha, gota, névoa baixa | incha e estoura devagar | 100 |

- **Origem:** ms de fogo, gelo, raio, vento, água, luz e trevas: saint11 (GIF). Cura verde, gelo azul e pólvora laranja: [VFX Apprentice](https://www.vfxapprentice.com/blog/10-league-of-legends-vfx-design-tips). Cores e ms de terra e veneno e ms de cura: `(conhecimento geral, sem fonte aberta)`.
- **Daltonismo:** diferencie também por forma e movimento, nunca só por cor `(conhecimento geral, sem fonte aberta)`.

### Fogo
- **Como fazer:**
  1. Silhueta de gota: base larga e estável, pontas finas em S.
  2. Uma onda nova nasce na base a cada 2 ou 3 quadros e sobe até se soltar.
  3. Claro embaixo e no miolo, escuro nas bordas e no topo.
  4. Pedaços soltos encolhem até 1 px e somem.
  5. Sem contorno preto: a borda é vermelha ou marrom.
- **Rampa medida na referência do projeto:** `#fbf6e4` 73 px, `#f6d965` 74, `#ecaa44` 51, `#e4813a` 61, `#ca5349` 97, `#4f2c27` 41. As faixas têm áreas parecidas; não é um degradê.
- **Loop:** 6 a 8 quadros de 100 ms.
- **Erro comum:** mexer só as pontas; ou base que muda de largura e parece saltar.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Fire); medição própria em `mago.png` (ver 03); tamanho do loop: `(conhecimento geral, sem fonte aberta)`.

### Gelo
- **Como fazer:** rampa de 6 tons com faces chapadas; aresta clara de 1 px; contraluz na borda oposta; rachaduras em linhas quebradas claras; neve assentada só em cima. Surge em 1 a 2 quadros, fica parado, trinca e se parte em lascas triangulares.
- **Erro comum:** cristais iguais e paralelos. Varie altura e ângulo e agrupe em 3 ou 5.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Ice); surgimento e agrupamento: `(conhecimento geral, sem fonte aberta)`.

### Raio
- **Como fazer (7 quadros de 80 ms):** choque → branco grosso → vazio → fino e esmaecido → vazio → dois quadros de restos. Os quadros vazios são de propósito: a intermitência é o que parece eletricidade.
  - Arco contínuo entre dois pontos: 6 quadros, desenho novo a cada quadro.
  - Faísca: 3 quadros.
  - Trajeto em segmentos de tamanho desigual, com ângulos vivos e 1 ou 2 ramos.
- **Erro comum:** o raio desliza de um quadro para o outro. Ele é redesenhado, não movido.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Electric).

### Vento
- **Como fazer:**
  - **Rajada:** arcos finos de 2 cores claras, cheios no meio e finos nas pontas.
  - **Tornado:** discos empilhados que deslizam em zigue-zague, loop de 5 quadros, onda de poeira na base.
  - **Partículas:** grãos de 2×2 px a 1 px por quadro; folha que sobe 1 px em diagonal, desce 1, volta 1, a 200 ms.
  - **Intensidade:** ciclo de 8 quadros para fraco, 6 para médio, 4 para forte.
- **O principal:** mostre o vento pelo que ele empurra (capa, cabelo, grama).
- **Erro comum:** linhas brancas demais, que viram chuva.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Wind), [SLYNYRD 33](https://www.slynyrd.com/blog/2021/7/16/pixelblog-33-wind-effects).

### Água
- **Como fazer:**
  - **Superfície:** duas camadas; a do fundo desliza, a da frente ondula. Nada anda mais de 1 px por quadro.
  - **Onda:** encadeie ovais e apague a metade de baixo.
  - **Jato ou cachoeira:** três peças, boca, fluxo e respingo, em loop de 6 quadros.
  - **Impacto:** coroa que abre rápido, gotas em arco, anel que alarga e afina.
- **Erro comum:** água azul uniforme. A leitura vem da espuma clara na borda e do escuro embaixo.
- **Fonte:** [SLYNYRD 10](https://www.slynyrd.com/blog/2018/10/12/pixelblog-10-water-in-motion), [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Water); impacto em coroa: `(conhecimento geral, sem fonte aberta)`.

### Terra e pedra
- **Como fazer:** o chão treme 1 quadro, blocos sobem em 1 ou 2 quadros, seguram 200 a 300 ms, caem. Impacto → explosão → pedaços → repouso. Pedaços de 3 tamanhos: poucos grandes, vários médios, muitos de 1 a 2 px. Os grandes quicam uma vez; os pequenos não.
- **Cor:** use a rampa do próprio chão, senão parece pedra importada. Poeira bege acompanha.
- **Erro comum:** pedra girando por rotação de filtro. Desenhe 3 ou 4 ângulos.
- **Fonte:** sequência de quebra em [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Breaking, Resizing); o restante: `(conhecimento geral, sem fonte aberta)`.

### Luz
- **Como fazer (70 ms):** cores claras vizinhas (creme, amarelo, rosa ou azul-claro), formas redondas ou quadradas, sem fumaça. Faíscas lentas que sobem. Sequência de efeito grande: chuva de feixes → explosão → símbolo que permanece. A luz bate no personagem por cima.
- **Erro comum:** pontas agudas e fumaça, que levam a leitura para trevas.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (LightMagic).

### Trevas
- **Como fazer (60 ms):** roxo com um toque da cor complementar, formas agudas, miolo quase preto com borda clara fina, fumaça que gira devagar. A luz bate por baixo, o que deixa o rosto ameaçador.
- **Contraste:** em cenário escuro o miolo preto some. A borda clara de 1 px resolve.
- **Erro comum:** roxo escuro sobre fundo escuro, sem nenhum ponto claro.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (DarkMagic, IlluminationTechniques); a borda de 1 px: `(conhecimento geral, sem fonte aberta)`.

### Cura e aura
- **Como fazer:**
  1. Três clipes: **início** (anel abre no chão), **contínuo** em loop, **fim** (anel sobe e some).
  2. Duas camadas, frente e trás.
  3. Cruzes, grãos ou folhas sobem 1 px por quadro e encolhem no topo.
  4. O corpo recebe 1 quadro de brilho verde-claro na borda quando a cura aplica.
- **Aura de poder:** mesma estrutura com chamas curtas acompanhando a silhueta a 2 px de distância.
- **Erro comum:** um clipe único sem parte contínua: o efeito não consegue durar o tempo que o jogo pede.
- **Fonte:** início, contínuo e fim em [Minifantasy Spell Effects](https://krishna-palacio.itch.io/minifantasy-spell-effects); camadas em [Super Pixel Fantasy FX 2](https://untiedgames.itch.io/super-pixel-fantasy-fx-pack-2); cor em [VFX Apprentice](https://www.vfxapprentice.com/blog/10-league-of-legends-vfx-design-tips); passos 3 e 4: `(conhecimento geral, sem fonte aberta)`.

### Veneno e ácido
- **Como fazer:** poça de borda redonda, bolhas que incham em cerca de 7 passos e estouram em 1, gotas que esticam antes de cair. Reflexo pequeno e duro. Névoa baixa, que não passa do joelho. No alvo, gotas subindo a cada 500 ms enquanto durar o estado.
- **Erro comum:** mesmo verde da cura. Puxe para o amarelo, escureça a base e use bolha em vez de cruz.
- **Fonte:** gosma, bolhas e reflexo em [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Goo); aplicação a veneno: `(conhecimento geral, sem fonte aberta)`.

## Formas de ataque

### Corte em crescente
- **O que é:** o rastro da lâmina, no mesmo quadro do smear (ver 04).
- **Como fazer:**
  1. Quadro 1 (50 ms): crescente inteira, já com o arco completo.
  2. Quadro 2 (50 ms): a cauda some primeiro e sobra o terço final, mais fino.
  3. Quadro 3 (50 ms): 2 ou 3 fragmentos.
  - Borda externa clara, interna na cor do elemento. Arma comum: 2 tons.
- **Erro comum:** a crescente cresce aos poucos. O corte já nasce completo; ele só morre aos poucos.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (TopDownAttack), [SLYNYRD 9](https://www.slynyrd.com/blog/2018/9/8/pixelblog-9-melee-attacks), [SLYNYRD 56](https://www.slynyrd.com/blog/2025/5/23/pixelblog-56-top-down-character-attack-animation); detalhamento dos quadros 2 e 3: `(conhecimento geral, sem fonte aberta)`.

### Projétil
- **Como fazer:**
  1. Miolo claro e quente, borda escura e fria. Alongado no sentido do voo.
  2. Contorno duplo, claro por dentro e escuro por fora, para ler em qualquer fundo.
  3. Pisca em 2 quadros ou gira em 2 a 4, a 60 ms.
  4. Nasce com clarão no cano ou na mão e morre com explosão de 3 quadros.
  5. Rastro: 3 a 5 cópias menores e mais escuras, ou partículas.
- **Projétil inimigo:** cor saturada que não aparece em mais nada na tela.
- **Erro comum:** projétil da mesma cor do cenário ou dos itens.
- **Fonte:** [SLYNYRD 31](https://www.slynyrd.com/blog/2020/12/14/pixelblog-31-shmup-sprite-design), [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Bullets); rastro de 3 a 5 cópias: `(conhecimento geral, sem fonte aberta)`.

### Explosão
- **Como fazer (80 ms por quadro):**
  1. Círculo escuro chapado.
  2. Círculo branco.
  3. Estrela de pontas vivas, amarela com miolo branco.
  4. Lóbulos laranja com fumaça escura atrás; faíscas longe do centro.
  5. Um buraco abre no meio e sobram arcos finos de fogo.
  6. a 12. Os arcos quebram, a fumaça vira pontos e tudo some.
- **Mínimo:** 4 quadros. Explosão grande: várias pequenas, com 1 a 2 quadros de defasagem, e um anel fino como onda de choque.
- **Cor no tempo:** branco → quentes → cinza ou roxo frio.
- **Erro comum:** bola laranja que cresce inteira e some por transparência.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Explosion, visto quadro a quadro), [SLYNYRD 31](https://www.slynyrd.com/blog/2020/12/14/pixelblog-31-shmup-sprite-design); defasagem entre explosões: `(conhecimento geral, sem fonte aberta)`.

### Faísca de impacto
- **O que é:** a marca de que um golpe acertou, no ponto de contato.
- **Como fazer:** 2 ou 3 quadros. Estrela de 4 a 6 pontas, a mais longa no sentido do golpe. Solte de 6 a 12 partículas, com 200 a 400 ms de vida, num leque de 90° para o lado oposto ao atacante. Detritos de 3 a 8 px só em golpe pesado.
- **Bloqueio:** forma redonda, sem estilhaços, para não confundir com dano.
- **Erro comum:** faísca no centro do inimigo em vez do ponto de contato.
- **Fonte:** [SLYNYRD 9](https://www.slynyrd.com/blog/2018/9/8/pixelblog-9-melee-attacks), [Free Game Sprites](https://freegamesprites.com/es/news/game-feel-2d-combat-juice-tricks), [GamineAI](https://gamineai.com/blog/pixel-art-combat-fx-hitstop-smear-frames-impact-timing-2026), [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Defend).

### Fumaça
- **Como fazer (100 ms):**
  1. 1 quadro de contraste, 2 de expansão, cerca de 8 de dissipação.
  2. Construa com bolas de tamanhos diferentes; luz em cima, sombra embaixo.
  3. Anime uma bola por vez, com começo defasado.
  4. Para sumir, a bola é comida por dentro: cheia → crescente fina → pontos → nada.
- **Rastro de foguete:** 5 quadros de 60 ms, uma cópia a cada passo do projétil.
- **Erro comum:** todas as bolas somem no mesmo quadro.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (SmokeSheet, RocketTrail, vistos quadro a quadro).

### Poeira de movimento
- **Quando usar:** pouso, arranque, freada, passo pesado, rolamento.
- **Como fazer:** 3 a 5 quadros de 60 a 80 ms. Nasce atrás do pé, abre para os lados e sobe 2 a 4 px. Duas cores da rampa do chão. No pouso, dois tufos simétricos; no arranque, um só, para trás.
- **Ligação:** dispare nos eventos `contato_e`, `contato_d` e `impacto`.
- **Erro comum:** poeira branca em chão escuro, ou poeira em todo passo da caminhada.
- **Fonte:** poeira no pouso em [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Jump); números: `(conhecimento geral, sem fonte aberta)`.

### Partículas
- **O que é:** pontos independentes com posição, velocidade e vida próprias.
- **Como fazer:**

| Tipo | Tamanho | Movimento | Vida |
|---|---|---|---|
| Brasa | 1 px, raro 2 | sobe com vai e vem de 1 px | 400 a 800 ms |
| Faísca | risco de 2 a 4 px que encurta | reto, freia rápido | 150 a 300 ms |
| Cinza / neve | 1 px | desce em zigue-zague | 800 a 1500 ms |
| Magia que converge | 1 a 2 px | espiral até a mão, acelera | 250 a 500 ms |

  - Mude a **cor** conforme a idade, descendo a rampa: claro no começo, escuro no fim.
  - Posição sempre em pixel inteiro. Tamanho muda de 2×2 para 1×1, sem escala intermediária.
- **Erro comum:** partícula girando com cantos fora da grade.
- **Fonte:** partículas que se acumulam como aviso em [Game Developer, telegraphing](https://www.gamedeveloper.com/design/enemy-attacks-and-telegraphing); tabela: `(conhecimento geral, sem fonte aberta)`.

## Integração com a cena

### Luz do efeito sobre o personagem
- **O que é:** o que faz a magia pertencer à cena. É o ponto mais forte da referência `mago.png`.
- **Como fazer:**
  1. Descubra de que lado está a fonte.
  2. Pinte com cores **da rampa do efeito** só as bordas voltadas para ela. Largura de 1 px em tecido.
  3. Metal reage mais: 2 ou 3 px de cor viva, com pontos isolados.
  4. O tom cai com a distância: vivo na manga e no ombro próximos, marrom-escuro no capuz.
  5. O lado oposto não muda, ou recebe a outra luz.
- **Medido no mago:** o fogo dá amarelo e laranja na ombreira direita, 5 px de `#ca5349` na borda de cima da manga e um filete de 1 px marrom (`#794633`, `#4f2c27`) no capuz. A orbe azul dá `#4d7588` na borda da ombreira esquerda.
- **Animado:** alterne duas versões da luz a cada 100 a 150 ms, no ritmo da chama. No clarão da liberação, 1 quadro com a borda inteira acesa.
- **Erro comum:** tingir o personagem inteiro com uma camada de cor. Some o volume.
- **Fonte:** medição própria em `mago.png`; luz de borda fina em [saint11](https://saint11.art/blog/pixel-art-tutorials/) (IlluminationTechniques); animação da luz: `(conhecimento geral, sem fonte aberta)`.

### Halo chapado
- **O que é:** uma mancha de cor única em volta da fonte de luz, no lugar de brilho com transparência.
- **Como fazer:** disco de cor média e pouco saturada, borda em degraus, 6 a 12 px além da chama. No mago é `#735e6e`, 215 px de área, uma cor só. Se animar, alterne dois raios com 1 px de diferença.
- **Erro comum:** degradê radial suave: quebra a paleta e denuncia filtro.
- **Fonte:** medição própria em `mago.png`; faixa de 6 a 12 px e alternância: `(conhecimento geral, sem fonte aberta)`.

### Contraste com o cenário
- **Como fazer:** cenário com pouca saturação, efeito com muita. Uma cor dominante e a complementar só em detalhe. Evite preto e branco puros fora do flash. Teste sobre o fundo mais claro e o mais escuro do jogo.
- **Erro comum:** cinco matizes na mesma skill.
- **Fonte:** [VFX Apprentice](https://www.vfxapprentice.com/blog/10-league-of-legends-vfx-design-tips); teste nos dois fundos: `(conhecimento geral, sem fonte aberta)`.

### Dissipar sem transparência
- **Como fazer, escolha um:**
  1. **Erosão:** buracos crescem do centro ou da cauda.
  2. **Afinamento:** faixa vira linha, linha vira traços.
  3. **Queda na rampa:** a mesma forma, um tom mais escura a cada quadro.
  4. **Fragmentação:** quebra em pedaços que encolhem até 1 px.
- **Combine** erosão com queda na rampa. Últimos 2 quadros com menos de 10 pixels.
- **Erro comum:** cortar de vez um efeito grande; ou apagar com opacidade.
- **Fonte:** observação dos quadros de Explosion, SmokeSheet, Electric e Blood em [saint11](https://saint11.art/blog/pixel-art-tutorials/); limite de 10 pixels: `(conhecimento geral, sem fonte aberta)`.

### Loop que não denuncia a repetição
- **Como fazer:** dê a cada peça do efeito uma duração diferente (por exemplo chama 6 quadros, halo 4, brasas 10). Em uma folha só, use um total que todas dividam. Nada nasce no quadro 1.
- **Erro comum:** todas as línguas de fogo chegam ao topo juntas.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (durações diferentes escondem o loop); números do exemplo: `(conhecimento geral, sem fonte aberta)`.

### Aviso de área no chão
- **Como fazer:** desenhe o contorno exato da área **antes** do dano. Pisca em 2 quadros; o preenchimento cresce até a borda e o golpe sai quando enche. Mínimo de 250 ms para ser notado, 650 ms se o jogador precisa sair. Vermelho ou verde-claro saturado, cor reservada a perigo.
- **Erro comum:** área desenhada menor que a que causa dano.
- **Fonte:** tempos em [vfxdoc](https://vfxdoc.readthedocs.io/en/latest/vfx/authoringvfx/); cor de perigo e luz piscando em [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Hazards); preenchimento crescente: `(conhecimento geral, sem fonte aberta)`.

### Revisão antes de entregar
- **Como fazer:** responda sim a tudo.
  1. Todas as cores estão na paleta e não há semitransparência?
  2. O maior quadro chega nos 3 primeiros?
  3. O fim dura pelo menos o dobro do começo?
  4. O personagem muda de luz quando o efeito acende?
  5. O rosto continua visível?
  6. A área desenhada é igual à que causa dano?
  7. Reconheço o elemento em tons de cinza?
  8. O tamanho do pixel é o mesmo do personagem?
- **Fonte:** resume as seções acima.

## Fontes

- https://saint11.art/blog/pixel-art-tutorials/ (Explosion, Fire, DarkMagic, LightMagic, Electric, Bullets, SmokeSheet, RocketTrail, Impact, Shine, Wind, Ice, Blood, Breaking, Water, Goo, Hazards, Defend, Jump, IlluminationTechniques, vistos)
- https://www.slynyrd.com/blog/2018/9/8/pixelblog-9-melee-attacks
- https://www.slynyrd.com/blog/2018/10/12/pixelblog-10-water-in-motion
- https://www.slynyrd.com/blog/2020/12/14/pixelblog-31-shmup-sprite-design
- https://www.slynyrd.com/blog/2021/7/16/pixelblog-33-wind-effects
- https://www.slynyrd.com/blog/2025/5/23/pixelblog-56-top-down-character-attack-animation
- https://www.vfxapprentice.com/blog/10-league-of-legends-vfx-design-tips
- https://vfxdoc.readthedocs.io/en/latest/vfx/authoringvfx/
- https://www.gamedeveloper.com/design/enemy-attacks-and-telegraphing
- https://gamineai.com/blog/pixel-art-combat-fx-hitstop-smear-frames-impact-timing-2026
- https://freegamesprites.com/es/news/game-feel-2d-combat-juice-tricks
- https://untiedgames.itch.io/super-pixel-fantasy-fx-pack-2
- https://krishna-palacio.itch.io/minifantasy-spell-effects
- https://ansimuz.itch.io/gothicvania-magic-pack-8
- `mago.png` (imagem externa, de autoria desconhecida, não incluída no repositório) (medição própria)

## O que ficou de fora

- **Terra e veneno** não têm tutorial próprio nas páginas abertas. A forma vem de quebra de objetos e de gosma; cores e tempos são sugestão.
- **Efeitos por shader** (dissolver, distorção, brilho em tempo real) não foram pesquisados. Este arquivo cobre só desenho quadro a quadro.
- **Som:** as fontes insistem que som e efeito nascem juntos, mas o tema não foi estudado.
- **Limite de efeitos simultâneos** na tela e custo de desempenho não foram medidos.
- **Efeitos de estado** (congelado, atordoado, sangrando) só aparecem de passagem.
- **Guia oficial de estilo de efeitos do League of Legends:** não foi lido; usei o resumo da VFX Apprentice.
