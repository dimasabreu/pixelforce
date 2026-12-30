# 03. Personagens

Para quem: IA que opera a ferramenta e o desenvolvedor do jogo. Primeiro a leitura técnica da imagem que serve de meta (`mago.png`, um mago esqueleto em pixel art de autoria desconhecida, que não vem no repositório); depois as técnicas, da proporção às variações.

O que não tem fonte aberta está marcado como `(conhecimento geral, sem fonte aberta)`. "Medição própria" = contagem de pixels feita na referência.

## Fazer com o programa: comando `criar`

Um comando faz a pessoa inteira a partir de uma frase, em 8 direções e animada.

```sh
pixelforce criar "anão guerreiro de barba ruiva, cota de malha, capa verde e machado" -o arte/heroi
pixelforce criar arte/heroi/pedido.json --cores "capa=vermelho" -o arte/heroi_b     # o mesmo, com outra cor
pixelforce criar        # sem nada: raças, roupas, armas, escudos, cabelos, barbas, cores
```

1. **Diga na frase** raça, ofício, porte, cabelo, barba, roupa, arma, escudo e a cor de cada peça (`capa verde com borda dourada`). `sem chapéu` tira o que o ofício traria. A ordem não importa.
2. **Leia `entendi` e `nao_entendi`.** Palavra em `nao_entendi` não entrou no desenho e reprova: troque por uma do catálogo, ou tire-a da frase e conte a quem pediu.
3. **Leia `aprovado`.** Se for `false`, `conserto` diz a opção e o valor.
4. **Olhe** com `--previa`: a frente, a diagonal, o perfil e as costas têm de ser a mesma pessoa.

| Para mudar | Use |
|---|---|
| Ações | `--acoes "idle,walk,run,attack,hurt,death"`; `attack` é o golpe da arma que ele segura; `todas` traz umas 30, as que servem para a arma dele |
| Corpo | `--raca`, `--porte` (medio, o padrão, já é robusto; atletico, forte, robusto, atarracado, esguio, gordo; magro só para quem deve parecer fraco), `--altura` (o padrão já é o da raça, em escala com as outras), `--cabecas` (não diga: o padrão, perto de 3,5, é o do estilo; acima de 4,5 a cabeça some) |
| Cor | `--cores "capa=vermelho,cabelo=#cc5a2c"`: uma peça que ele veste, ou um papel: pele, olhos, cabelo, barba, principal (roupa de cima), secundaria (calça), detalhe, couro, metal, madeira |
| Peça por peça | `--roupa "cota,capa:verde:ouro,calca,botas"`: `peça:cor:detalhe` |
| Arma | `--arma katana`, `--escudo torre`; cor de cada parte com os papéis `arma` (lâmina), `guarda`, `cabo`, `escudo` e `aro`. Fora da lista: a seção "Arma fora do catálogo", abaixo |
| Rosto | `--cabeca '{"olhos":{"cor":"#226fd6"},"boca":"sorriso","orelhas":"elfo"}'` (no PowerShell, ponha no `pedido.json`) |
| Forma de uma peça | edite `modelo.json` e rode `volume modelo.json -o ...` (`guide volumetrico`) |

**Vários personagens do mesmo jogo:** não mude `--altura`, `--inclinacao` nem `--luz` de um só. Variação de tropa: a mesma frase com `--cores`, `--porte` ou `--arma` diferentes, uma pasta para cada.

### Arma fora do catálogo

A arma da mão e o ícone de `item` são o mesmo desenho. Para uma arma nova, parta da mais parecida:

```sh
pixelforce item --descreve espada -o arte/arma.json              # a receita: mude nome, formas e cores
pixelforce item --modelo arte/arma.json -o arte/itens            # o ícone
pixelforce criar "guerreiro de cota e capa azul" --arma arte/arma.json -o arte/heroi    # na mão, com o golpe dela
```

- As formas usam frações do item: +Y é a ponta, +Z é quem olha. `pixelforce item`, sem nada, explica cada tipo de forma em `formas` e cada campo de `na_mao`.
- `na_mao.como` é a arma do catálogo de que ela tem a pose, o golpe e o risco no ar; `tamanho` é quanto mede um lado 1 das formas, em alturas de quem segura (espada 0,45; montante 0,67); `mao` é onde a mão fecha. `"como": "adagas"` põe uma em cada mão: é assim que se faz quem luta com duas espadas.
- O programa mede a arma e acha o lado do fio: não é preciso dizer qual é.
- Ela sai rígida: corrente e chicote não balançam.

### O que o programa confere na arma

| Regra | Por quê |
|---|---|
| O fio acompanha o olhar: em cada direção, o lado que corta aponta para onde o personagem olha | De costas para o alvo, a lâmina parece de brinquedo. O programa gira o punho sozinho |
| Arco à espera: braço baixo, arco deitado, a madeira para fora e para baixo e a corda do lado do corpo. Só ao atirar ele fica em pé | Com a corda para fora, o arco parece segurado ao contrário |
| Arma de fogo e besta à espera: coladas ao corpo, com as duas mãos, o cano baixo e no rumo do olhar | Em pé e longe do corpo, ninguém carrega assim |
| No quadro do contato, a arma mostra área suficiente nas direções em que a mão está à vista | Arma fina some no jogo. `conserto`: engrossar ou aumentar |
| O corpo não esconde a arma no golpe | O jogador precisa ver o ataque |
| Parada, ela não tapa o rosto | O rosto é o que identifica o personagem |

O resto deste guia é a técnica por trás: use para julgar a imagem.

## A meta: leitura técnica de mago.png

**Como foi medido.** O arquivo tem 526×592 px, mas é uma captura de tela ampliada: cada pixel da arte ocupa cerca de 4,56 px, um número que não é inteiro. A arte foi reconstruída nessa grade e as 2.999 cores cruas foram agrupadas. Tamanho e número de cores são, portanto, **estimativas com margem de 1 a 2 px e de 1 ou 2 cores**. Alguns pixels cinza no canto superior esquerdo são resto de interface e devem ser ignorados.

### Tamanho e proporção
- **Tela nativa:** cerca de 114×129 px. **Figura:** 113 px de altura com chapéu, 95 sem.
- **Cabeça:** cerca de 16 px, o que dá **6 cabeças de altura** sem o chapéu. É proporção heroica compacta, não realista (8) nem chibi (2 a 3).
- **Chapéu:** 26 px de altura por 49 de largura: quase um quarto da altura total, e a aba mede três vezes a altura da cabeça.
- **Mãos:** a do cajado tem 8×11 px, a palma com fogo 18×8. São grandes de propósito: carregam a ação.
- **Cajado:** 3 a 4 px de largura, contando o contorno.
- **Pose:** três quartos de frente, pernas abertas, peso baixo. A silhueta é assimétrica: ponta do chapéu e capa vão para a esquerda, braço e fogo para a direita.
- **Fonte:** medição própria.

### Paleta de 17 cores
| Cor | Pixels | Papel |
|---|---|---|
| `#1b1a19` | 8517 | fundo |
| `#0f0c16` | 1511 | contorno e sombra mais funda (violeta quase preto) |
| `#312c53` | 899 | tecido, tom médio |
| `#181730` | 885 | tecido, sombra |
| `#3d3f52` | 882 | tecido claro e sombra no chão |
| `#29151e` | 419 | couro e madeira, sombra |
| `#4f2c27` | 375 | couro, tom médio |
| `#794633` | 223 | couro claro, barra da túnica |
| `#735e6e` | 222 | halo do fogo |
| `#4d7588` | 137 | luz fria: orbe, ombro, peito |
| `#75755e` | 115 | metal e osso, tom médio |
| `#ca5349` | 107 | borda do fogo e luz quente forte |
| `#fbf6e4` | 99 | miolo das duas luzes |
| `#a5c8a2` | 97 | osso claro e orbe |
| `#f6d965` | 82 | fogo e brilho de metal |
| `#e4813a` | 67 | fogo |
| `#ecaa44` | 65 | fogo e brilho de metal |

- **O que aprender:** sem contar os efeitos e a sombra do chão, a figura tem cerca de 4.790 px, e **94% deles estão em 7 cores escuras** (as sete primeiras da tabela depois do fundo). As cores claras e vivas somam só 5%, cerca de 260 px, quase todos no rosto, nas ombreiras, no peito com o cinto e nas mãos. É por isso que o olho vai direto para lá, e para as duas luzes.
- **Erro comum:** distribuir cor viva por toda a roupa.
- **Fonte:** medição própria.

### Duas rampas que dividem as pontas
- **Fria (tecido, osso, orbe):** `#0f0c16` → `#181730` → `#312c53` → `#3d3f52` → `#4d7588` → `#a5c8a2` → `#fbf6e4`. Luminosidade 6, 13, 24, 28, 41, 70, 93.
- **Quente (couro, fogo):** `#29151e` → `#4f2c27` → `#794633` → `#ca5349` → `#e4813a` → `#ecaa44` → `#f6d965` → `#fbf6e4`. Luminosidade 12, 23, 33, 53, 56, 59, 68, 93.
- **O que aprender:**
  1. O matiz muda ao longo da rampa: do violeta ao verde na fria, do vinho ao amarelo na quente.
  2. As duas terminam no mesmo creme e quase no mesmo escuro. Isso une a imagem.
  3. `#75755e` é ponte: serve de meio-tom para osso e para metal.
  4. A distância entre tons é grande nas luzes e pequena nas sombras do tecido, o que deixa a capa calma.
- **Erro comum:** uma rampa separada para cada material. Com 17 cores, elas precisam ser compartilhadas.
- **Fonte:** medição própria.

### Contorno seletivo
- **Medido em 437 px de borda da figura:** 64% `#0f0c16`, 15% `#181730`, 6% `#4f2c27`, 6% `#3d3f52`, 5% `#312c53` e 4% de outros marrons.
- **O que aprender:** o contorno existe, mas é **mais escuro que o fundo e violeta**, não preto. No lado do fogo ele vira marrom, como se a luz o queimasse.
- **Efeitos não têm contorno escuro:** a borda do fogo é 31% `#ca5349` e 21% `#4f2c27`; a da orbe é `#4d7588`.
- **Erro comum:** linha preta uniforme em volta de tudo, inclusive da chama.
- **Fonte:** medição própria.

### Duas luzes, um corpo
- **Orbe fria à esquerda:** miolo 26 px, anel `#a5c8a2` 41, anel `#4d7588` 85. Pinta a borda da ombreira esquerda, a testa e a lateral esquerda da caveira.
- **Fogo quente à direita:** pinta de amarelo e laranja a ombreira direita, põe 5 px de `#ca5349` na borda de cima da manga e desce um filete de 1 px marrom pelo capuz e pelo ombro.
- **Halo do fogo:** uma mancha única de `#735e6e`, 215 px, sem degradê.
- **Sombra no chão:** elipse chapada `#3d3f52` de cerca de 100×11 px, com borda em degraus. É **mais clara** que o fundo, para separar as botas.
- **O que aprender:** a luz entra como cor de outra rampa nas bordas, nunca como camada transparente.
- **Fonte:** medição própria.

### Pixel isolado: o que é de propósito e o que é ruído
- **Contagem:** 366 pixels não têm vizinho da mesma cor. Olhando o contraste com os vizinhos:

| Tipo | Quantidade | Leitura |
|---|---|---|
| Claro forte (20 pontos de luminosidade ou mais) | 51 | **de propósito**: brilho e acento |
| Solto fora da figura | 9 | **de propósito**: fagulhas da orbe e brasas do fogo |
| Claro médio | 69 | ambíguo |
| Escuro | 96 | quase sempre ruído ou resto de sombra |
| Quase igual aos vizinhos | 141 | **ruído** da captura ampliada |

- **Onde estão os propositais:**
  - **Metal lavrado:** ombreiras (laranja e amarelo sobre `#75755e`) e fivela do cinto (um `#ecaa44`). Pontos quentes soltos parecem relevo gravado.
  - **Broche do chapéu:** um pixel laranja.
  - **Mão com fogo:** ossos claros alternados com amarelo.
  - **Orbe e chama:** partículas de 1 px na direção em que a energia sobe.
  - **Barra da túnica:** um pixel vermelho que marca costura.
- **Onde não estão:** capa e saia. Tecido grande usa só três tons em manchas largas (237, 182 e 151 px numa área de 30×32).
- **Regra para a ferramenta:** remova pixel isolado cuja diferença para os vizinhos é menor que 8 pontos de luminosidade. Mantenha o que é claro forte **e** está em metal, olho, joia ou borda de efeito. Em tecido e pele, funda no vizinho.
- **Fonte:** medição própria; princípio do órfão só como detalhe forte em [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Fundamentals).

### Receita para chegar ao mesmo resultado
1. Tela de 128×144 e figura de 113 px, 6 cabeças, pose de três quartos.
2. Silhueta em uma cor. Ajuste até reconhecer mago, cajado e fogo só pela forma.
3. Massas: tecido, couro, osso, metal, efeitos. Uma cor média por material.
4. Sombra por oclusão: `#0f0c16` onde as peças se sobrepõem (sob a aba, dentro das mangas, entre as pernas).
5. Capa e saia com 3 tons em manchas longas, que seguem a queda do pano.
6. Rosto por último entre as formas grandes e primeiro em contraste.
7. Contorno seletivo.
8. Luz da orbe e do fogo nas bordas.
9. Acentos de 1 px: até cerca de 60 na figura inteira.
10. Halo e sombra do chão chapados.
- **Fonte:** síntese da medição própria com o processo de [SLYNYRD 57](https://www.slynyrd.com/blog/2025/7/28/pixelblog-57-knights-monsters-amp-castles).

## Proporção e construção

### Escolher a altura do sprite
| Altura | Cabeças | Cabeça | O que cabe | Referência aberta |
|---|---|---|---|---|
| 8 a 16 px | 2 a 3 | 4 a 7 px | silhueta, uma cor por peça, olho de 1 px | [8×8](https://www.slynyrd.com/blog/2023/11/26/pixelblog-47-tiny-pixels), [8×16](https://www.slynyrd.com/blog/2026/1/26/side-view-run-n-gun), [ninja 16×16](https://www.slynyrd.com/blog/2026/9/25/pixelblog-64-ninja-platformer) |
| 24 px | 2,5 a 3 | 8 a 10 px | olhos, cabelo com volume, arma de 1 a 2 px | |
| 32 px | 2 a 3 (de cima) ou 4 | 8 a 16 px | expressão simples, cinto, bota | [16×32, cabeça de 1/3 a 1/2](https://www.slynyrd.com/blog/2019/10/21/pixelblog-22-top-down-character-sprites), [26×32](https://www.slynyrd.com/blog/2025/3/24/pixelblog-55-top-down-character-animation) |
| 48 px | 4 a 5 | 10 a 12 px | peças de armadura, mão com polegar | [cavaleiro 32×48, cerca de 8 cores](https://www.slynyrd.com/blog/2025/7/28/pixelblog-57-knights-monsters-amp-castles), [Dead Cells, cerca de 50 px](https://www.gamedeveloper.com/production/art-design-deep-dive-using-a-3d-pipeline-for-2d-animation-in-i-dead-cells-i-) |
| 64 px | 4 a 6 | 11 a 16 px | rosto com nariz e boca, dobras de pano | [célula LPC 64×64](https://github.com/LiberatedPixelCup/Universal-LPC-Spritesheet-Character-Generator) |
| 78 a 96 px | 6 a 8 | 12 a 13 px | anatomia realista | [29×78 = 6 cabeças, 29×96 = 8](https://www.slynyrd.com/blog/2024/3/25/pixelblog-49-realistic-human-anatomy) |
| 113 a 128 px | 6 a 7 | 16 a 20 px | material distinto por textura, luz de duas fontes | `mago.png` |

- **Como escolher:** decida pela menor tela em que o jogo roda e pelo número de quadros. Dobrar a altura costuma multiplicar o trabalho por três ou quatro.
- **Limite:** abaixo de 78 px a anatomia de 6 cabeças precisa virar abstração.
- **Erro comum:** proporção de 8 cabeças em 32 px: a cabeça fica com 4 px e sem rosto.
- **Fonte:** as da tabela. Cabeças por altura nas linhas sem referência e custo de trabalho: `(conhecimento geral, sem fonte aberta)`.

### Cabeças de altura e personalidade
- **O que é:** quantas vezes a cabeça cabe na altura do corpo. É o principal controle de estilo.
- **Como fazer:** 2 a 3 fofo; menos de 4 ainda é fofo; 5 a 6 heroico compacto; 7 a 8 realista. Criança e fofura pedem cabeça grande, olhos baixos e membros curtos.
- **Mantenha igual em todo o elenco.** Mude idade e porte por altura e largura, não pela regra.
- **Erro comum:** aumentar o corpo e manter a cabeça ao redimensionar.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Cuteness), [SLYNYRD 17](https://www.slynyrd.com/blog/2019/5/21/pixelblog-17-human-anatomy) (6 cabeças), [SLYNYRD 49](https://www.slynyrd.com/blog/2024/3/25/pixelblog-49-realistic-human-anatomy) (8 cabeças).

### Medidas rápidas do corpo
- **Como fazer (modelo de 6 cabeças):**
  - Pescoço: entre metade e dois terços da largura da cabeça.
  - Cotovelo na altura do umbigo; pulso na altura da virilha.
  - Pernas: perto da metade da altura total.
  - Ombros: 2 larguras de cabeça em figura comum, 3 em guerreiro.
- **Erro comum:** braço curto. A mão deve chegar ao meio da coxa.
- **Fonte:** [SLYNYRD 17](https://www.slynyrd.com/blog/2019/5/21/pixelblog-17-human-anatomy), [SLYNYRD 49](https://www.slynyrd.com/blog/2024/3/25/pixelblog-49-realistic-human-anatomy); pernas, ombros e o meio da coxa: `(conhecimento geral, sem fonte aberta)`.

### Silhueta antes de detalhe
- **O que é:** a figura precisa ser reconhecida em uma cor só.
- **Como fazer:**
  1. Preencha tudo de preto sobre branco e olhe no tamanho real.
  2. Dê a cada personagem **um** elemento grande que ninguém mais tem: chapéu, escudo, cauda.
  3. Afaste braço e arma do tronco: 2 px de fundo entre eles em sprites de 48 px ou mais.
  4. Formas redondas acalmam, retas dão firmeza, pontas ameaçam.
- **Erro comum:** resolver com cor o que a forma não disse.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Silhouette), [Owlboy, Game Developer](https://www.gamedeveloper.com/art/using-graphics-to-express-character-and-theme-in-i-owlboy-i-), [Game Developer, 5 dicas](https://www.gamedeveloper.com/art/5-tips-for-making-great-animations-for-2d-games); os 2 px: `(conhecimento geral, sem fonte aberta)`.

### Construir por formas, do boneco ao detalhe
- **Como fazer:**
  1. Boneco de linhas com a pose.
  2. Formas simples: cabeça, tórax, bacia, cilindros. Uma cor por membro.
  3. Peças de roupa por cima, em cor base chapada.
  4. Luz e sombra com 2 ou 3 tons por material.
  5. Detalhe só onde há foco: rosto, mãos, arma, peito.
  6. Contorno tingido com o tom escuro de cada material.
- **Erro comum:** começar pelo rosto a 100% de detalhe e ajustar o corpo depois.
- **Fonte:** [SLYNYRD 57](https://www.slynyrd.com/blog/2025/7/28/pixelblog-57-knights-monsters-amp-castles), [SLYNYRD 17](https://www.slynyrd.com/blog/2019/5/21/pixelblog-17-human-anatomy).

### Manchas em vez de pontos
- **O que é:** controlar grupos de pixels da mesma cor (clusters).
- **Como fazer:** cada tom ocupa poucas manchas grandes, de borda limpa. Em 32 px, mancha mínima de 3 a 4 px. Junte as que estão a 1 px de distância. Um pixel sozinho só como detalhe forte.
- **Erro comum:** textura espalhada por todo o corpo: não há onde olhar, e ela ferve na animação.
- **Fonte:** [SLYNYRD 57](https://www.slynyrd.com/blog/2025/7/28/pixelblog-57-knights-monsters-amp-castles), [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Fundamentals); mancha mínima: `(conhecimento geral, sem fonte aberta)`.

### Mudar de tamanho é redesenhar
- **Como fazer:** nunca escale nem gire a arte pronta. Use a versão antiga como guia, refaça a silhueta no novo tamanho e recupere os detalhes que couberem.
- **Exceção:** ampliar por número inteiro (2×, 3×) só para exibir.
- **Erro comum:** reduzir uma pintura HD e chamar de pixel art.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Resizing); ampliação inteira: `(conhecimento geral, sem fonte aberta)`.

## Rosto, mãos e cabelo

### Rosto em poucos pixels
- **Regras de posição:** olhos na metade da altura da cabeça; nariz no meio entre olhos e queixo; boca entre um terço e metade do caminho do nariz ao queixo; um olho de distância entre os olhos; boca da largura entre as pupilas.
- **Quanto cabe:**

| Altura da cabeça | Olhos | Nariz | Boca |
|---|---|---|---|
| 4 a 6 px | 1 px cada, 2 px de distância | nenhum | nenhuma |
| 7 a 10 px | 1×2 px | nenhum ou 1 px de sombra | nenhuma ou 2 px |
| 11 a 16 px | 2×2 px, 1 px de brilho | 1 a 2 px de sombra | 2 a 3 px |
| 17 a 24 px | 3×3 px e sobrancelha | 2 a 3 px | 4 px e sombra do lábio |

- **Ordem de sacrifício:** tire primeiro o nariz, depois a boca. Olhos e sobrancelha ficam: são eles que dão expressão.
- **Erro comum:** contornar olho, nariz e boca com a cor do contorno externo. Use a sombra da pele.
- **Fonte:** posições em [SLYNYRD 17](https://www.slynyrd.com/blog/2019/5/21/pixelblog-17-human-anatomy); estilo anime (olhos grandes, boca pequena, nariz quase nulo) em [SLYNYRD 29](https://www.slynyrd.com/blog/2020/7/28/pixelblog-29-anime-faces-and-hair); tabela e ordem: `(conhecimento geral, sem fonte aberta)`.

### O mesmo rosto em todos os ângulos
A vista de frente define o personagem. As outras não são desenhos novos: são a **mesma cabeça girada**. Antes de desenhar a diagonal, saiba onde cada parte fica em profundidade.

- **Regra curta:** de frente, simetria. Na diagonal, assimetria com profundidade. De perfil, manda a silhueta: testa, nariz, boca e queixo.
- **O que nunca muda ao girar:** altura da cabeça, linha dos olhos, tamanho e formato do cabelo, comprimento de braços e pernas, cores e estilo do contorno.

**Anatomia medida.** Cabeça 3D CC0 de proporção de anime. Unidade: 1 = meia largura do rosto. Altura 0 = olhos. Profundidade 0 = eixo do pescoço.

| Ponto | Altura | Profundidade |
|---|---|---|
| Testa | acima de +0,3 | 1,05 |
| Entre as sobrancelhas | +0,1 | 0,99 |
| Ponta do nariz | -0,37 | **1,17** |
| Boca | -0,62 | 1,06 |
| Queixo | -1,00 | 0,88 |
| Olho, de 0,27 a 0,70 para o lado | 0 | 0,79 |
| Orelha, até 1,16 para o lado | +0,22 a -0,48 | -0,43 a +0,03 |
| Nuca | +0,2 | -1,27 |

Três conclusões: o nariz passa da testa só 0,12 (1 px num rosto de 17 px); a orelha fica **atrás** do meio da cabeça; e o crânio ocupa mais espaço atrás do pescoço do que o rosto na frente.

**Largura visível do olho ao girar** (de frente = 100%):

| Giro | Olho próximo | Olho distante |
|---|---|---|
| 15° | 107% | 89% |
| 30° | 107% | 67% |
| 45° | 100% | 40% |
| 60° | 84% | 18% |
| 75° | 62% | escondido |
| 90° | 40% | escondido |

Em pixel, arredonde o olho distante para **pelo menos metade** do próximo: com 40% de 4 px ele viraria um risco. Os dois ficam sempre nas mesmas linhas. A 45° o espaço entre eles cai para 68% do que era de frente.

- **Frente:** olhos espelhados pixel a pixel. Só o brilho da íris fica do lado da luz nos dois.
- **Diagonal (45°):** a cabeça inteira gira. O rosto estreita e a parte de trás do crânio aparece. O nariz anda na direção do giro, com 1 px de sombra embaixo e 1 de luz em cima. Boca e queixo seguem o eixo do nariz, e a boca fica mais curta. A bochecha próxima aparece inteira; a mandíbula distante some em parte. Contorno do lado distante, medido do eixo: testa 1,03, bochecha 0,98, boca 0,90, queixo 0,69.
- **Perfil (90°):** testa quase vertical; nariz de poucos pixels; boca logo abaixo, com leve saliência; queixo de base reta, quase alinhado à testa; mandíbula subindo suave até embaixo da orelha. **Um olho só**, estreito, encostado na frente. Volume de crânio atrás e orelha no meio da cabeça.
- **Costas:** nenhum traço do rosto. Na diagonal de costas aparece só a curva da bochecha.
- **Corpo junto:** na diagonal um ombro avança, o peito estreita mas mantém volume, os braços podem se sobrepor e uma perna fica à frente. De perfil os ombros coincidem, o peito tem profundidade e os pés apontam para o lado. A luz segue o volume girado, não a mancha da frente.
- **Erros comuns:** espremer o rosto de frente para fazer o perfil; só deslocar olhos, nariz e boca para o lado; cabeça diagonal em corpo de frente; cabeça que cresce na diagonal.
- **Conferência rápida:** olhos à vista por direção: frente 2, diagonal 2, perfil 1, costas 0.
- **Na ferramenta:** `modelo3d` faz tudo isso sozinho a partir do 3D e confere o resultado em `rosto.aprovado` (guia 12).
- **Fonte:** medição própria sobre o modelo `Base_Female` (CC0) e regras definidas pelo dono do projeto.

### Caveira e máscara
- **Como fazer:** desenhe nesta ordem de importância: órbitas, maxila, maçãs do rosto, dentes, buraco do nariz, mandíbula, têmporas. Em pouco espaço corte do fim para o começo.
- **No mago (15 px visíveis):** osso claro `#a5c8a2`, meio-tom `#75755e`, órbitas em `#0f0c16`, testa sob a aba em azul `#4d7588`. Boca em vinho, com linha de dentes de um tom só.
- **Expressão:** incline o topo das órbitas para dentro e a caveira fica zangada.
- **Erro comum:** dentes separados um a um em menos de 16 px. Viram ruído.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (skull); medição própria; expressão e dentes: `(conhecimento geral, sem fonte aberta)`.

### Mãos
- **Como fazer por tamanho:**

| Altura do sprite | Mão |
|---|---|
| 16 a 24 px | 1 a 2 px, cor da pele |
| 32 px | 2×2 a 3×3, bloco único |
| 48 a 64 px | 4×4 a 5×5, polegar separado por 1 px de sombra |
| 96 a 128 px | 8×11, dedos em 2 ou 3 grupos |

  - Desenhe a mão como luva: um bloco mais o polegar. Separe dedos com a sombra, não com o contorno.
  - Mão que segura algo: primeiro o objeto, depois os dedos por cima.
  - Mão que faz magia: aberta e **maior** que o natural.
- **Erro comum:** cinco dedos iguais, que viram garfo.
- **Fonte:** medida da última linha: medição própria em `mago.png`; o restante: `(conhecimento geral, sem fonte aberta)`.

### Cabelo
- **Como fazer:**
  1. Marque o redemoinho e trace linhas de fluxo a partir dele.
  2. Preencha a massa em uma cor. Confira a silhueta.
  3. Sombra na nuca, atrás das orelhas e sob as mechas grandes.
  4. Faixa de brilho na curva do crânio, interrompida pelas mechas.
  5. 3 tons bastam até 64 px.
- **Em movimento:** o brilho quase não se mexe; as mechas atrasam 1 quadro.
- **Erro comum:** fio a fio. Desenhe de 3 a 7 mechas.
- **Fonte:** [SLYNYRD 29](https://www.slynyrd.com/blog/2020/7/28/pixelblog-29-anime-faces-and-hair), [SLYNYRD 55](https://www.slynyrd.com/blog/2025/3/24/pixelblog-55-top-down-character-animation); número de tons e de mechas: `(conhecimento geral, sem fonte aberta)`.

### Retrato para diálogo
- **Quando usar:** quando o sprite não mostra expressão.
- **Como fazer:** de 48×48 a 96×96 px. Linha → cores base → luz de um lado → detalhe, suavização manual de borda e contraluz. Faça uma cabeça base e troque só olhos, sobrancelha e boca para criar de 4 a 6 expressões.
- **Coerência:** use a mesma paleta do sprite, com até o dobro de tons na pele.
- **Erro comum:** retrato em outro ângulo de luz ou com cores que o sprite não tem.
- **Fonte:** etapas em [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Portrait); tamanhos, expressões e coerência: `(conhecimento geral, sem fonte aberta)`.

## Materiais

### Tabela de leitura
| Material | Tons | Contraste | Brilho | Borda das manchas |
|---|---|---|---|---|
| Tecido | 3 | baixo | nenhum | longa, segue a queda |
| Couro | 3 | médio | 1 a 2 px, tom claro da rampa | arredondada |
| Metal | 4 a 5 | alto, claro ao lado do escuro | forte e pequeno | dura, reta |
| Osso | 3 a 4 | médio | leve | curta, angulosa |
| Pele | 3 | baixo | quase nenhum | macia |

- **Regra:** o que separa os materiais é **contraste e forma das manchas**, não o matiz.
- **Fonte:** tecido e metal em [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Fabric, Metal); demais linhas a partir de `mago.png` e `(conhecimento geral, sem fonte aberta)`.

### Tecido e dobras
- **Como fazer:**
  1. Poucas dobras: de 2 a 4 por peça em 64 px.
  2. Pano **esticado**: dobras paralelas entre os dois pontos de tensão.
  3. Pano **comprimido** (cotovelo, cintura): dobras curtas que abrem em leque.
  4. Pano **pendurado**: linhas longas que alargam para baixo.
  5. Sombra suave, sem ponto de brilho.
- **Em movimento:** fixe os pontos de tensão e mova só o que há entre eles.
- **Erro comum:** riscos paralelos iguais em toda a roupa.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Fabric), [SLYNYRD 50](https://www.slynyrd.com/blog/2024/5/24/pixelblog-50-human-walk-cycle); dobras penduradas e quantidade: `(conhecimento geral, sem fonte aberta)`.

### Manto e capa
- **O que é:** a maior mancha do personagem. Dá peso, direção e movimento.
- **Como fazer:**
  - 3 tons em áreas largas. No mago: 42% sombra, 32% médio, 27% oclusão na aba esquerda da capa.
  - Barra irregular, com 2 ou 3 pontas de tamanhos diferentes.
  - Avesso um tom mais escuro ou de outro matiz.
  - Camada separada do corpo, para animar com atraso e trocar de cor.
- **Erro comum:** capa colada ao corpo, sem fundo aparecendo entre ela e as pernas.
- **Fonte:** medição própria; capa em camada em [SLYNYRD 55](https://www.slynyrd.com/blog/2025/3/24/pixelblog-55-top-down-character-animation) e [SLYNYRD 58](https://www.slynyrd.com/blog/2025/10/2/pixelblog-58-top-down-character-animation-part-3); barra e avesso: `(conhecimento geral, sem fonte aberta)`.

### Chapéu e capuz
- **Como fazer:** exagere: aba de 2 a 3 larguras de cabeça, copa com uma quebra. A aba lança sombra sobre a testa: escureça o terço de cima do rosto. Um acento único na faixa (broche de 1 a 3 px). No capuz, deixe 2 a 3 px de escuro entre pano e rosto.
- **No mago:** aba de 49 px para cabeça de 16; parte de baixo da aba em marrom-vinho no lado do fogo.
- **Erro comum:** chapéu pousado como tampa. A copa deve engolir o topo do crânio.
- **Fonte:** medição própria; faixas de tamanho: `(conhecimento geral, sem fonte aberta)`.

### Couro
- **Como fazer:** 3 tons de marrom com sombra avermelhada; no mago `#29151e`, `#4f2c27`, `#794633`. Luz em manchas arredondadas no alto das dobras. Tiras: 2 px, claro em cima e escuro embaixo. Costura: 1 px a cada 3, no tom médio. Fivela é metal: use a ponte `#75755e` mais 1 px claro.
- **Erro comum:** marrom amarelado sem variação de matiz: parece papelão. Brilho branco: parece plástico.
- **Fonte:** cores: medição própria; o restante: `(conhecimento geral, sem fonte aberta)`.

### Metal e armadura
- **Como fazer:**
  1. Forma em faces chapadas.
  2. Luz e sombra lado a lado, sem meio-tom longo entre elas.
  3. Contraluz fina na borda oposta à luz.
  4. Brilho pequeno e duro: de 1 a 3 px do tom mais claro.
  5. Luz mais fria e menos saturada; sombra mais quente e saturada.
  6. Reflexo da cor vizinha: capa vermelha, borda avermelhada.
- **Metal lavrado ou sujo:** base média com pontos quentes isolados, como nas ombreiras do mago.
- **Construção:** capacete, ombreira, peito, manopla e greva como peças separadas. Ao animar, **mova** as peças; metal não deforma.
- **Erro comum:** degradê do claro ao escuro: vira tubo de plástico.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Metal), [SLYNYRD 57](https://www.slynyrd.com/blog/2025/7/28/pixelblog-57-knights-monsters-amp-castles); metal lavrado: medição própria.

### Armas
- **Como fazer:**
  - Largura mínima de lâmina: 1 px em 16, 2 px em 32, 3 px em 64. Dois tons: fio claro, dorso escuro.
  - Comprimento de espada: de um terço a dois terços da altura do personagem. Exagere.
  - Cabo e guarda em cor quente ou escura, para a lâmina se destacar.
  - Desenhe 3 a 5 ângulos prontos (0°, 22°, 45°, 67°, 90°) e espelhe.
  - Camada própria e ponto de encaixe fixo na mão.
  - Arma de um fio só (katana, machado, foice): o fio fica do lado para onde o personagem olha, em todas as vistas.
- **Erro comum:** lâmina diagonal com degraus desiguais. Mantenha passos regulares: 1-1-1, 2-2-2 ou 1-2-1-2.
- **Fonte:** redesenhar por ângulo em [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Resizing); arma alongada em [SLYNYRD 9](https://www.slynyrd.com/blog/2018/9/8/pixelblog-9-melee-attacks); arma em camada em [SLYNYRD 58](https://www.slynyrd.com/blog/2025/10/2/pixelblog-58-top-down-character-animation-part-3); medidas: `(conhecimento geral, sem fonte aberta)`.

## Vistas e direções

### Lateral, frontal, três quartos e de cima
| Vista | Usar em | Cuidados |
|---|---|---|
| Lateral | plataforma, luta | perfil claro; os dois braços e as duas pernas distinguíveis por um tom |
| Frontal | seleção, diálogo | simetria demais fica dura: desloque o peso para uma perna |
| Três quartos | arte de apresentação, RPG tático | ombro e perna de trás menores; o mago está assim |
| De cima (cerca de 60°) | RPG, ação | cabeça grande cobre o tronco; pernas curtas; topo da cabeça visível |

- **De cima, na prática:** cabeça com 1/3 a 1/2 da altura; luz do alto; ordem de desenho pela linha dos pés (Y), mais um ajuste para quem voa ou pula.
- **Erro comum:** corpo de perfil com chão visto de cima.
- **Fonte:** [guia LPC](https://lpc.opengameart.org/static/LPC-Style-Guide/build/styleguide.html) (câmera de cerca de 60°, luz de cima), [SLYNYRD 22](https://www.slynyrd.com/blog/2019/10/21/pixelblog-22-top-down-character-sprites), [saint11](https://saint11.art/blog/pixel-art-tutorials/) (TopDownTricks); cuidados das três primeiras linhas: `(conhecimento geral, sem fonte aberta)`.

### 4 direções, 8 direções e espelhamento
- **Quanto desenhar:**

| Sistema | Desenhos únicos | Espelhados |
|---|---|---|
| Lateral | 1 | 1 |
| 4 direções | 3 (baixo, cima, lado) | 1 |
| 8 direções | 5 (baixo, baixo-lado, lado, cima-lado, cima) | 3 |

  - Andar em 8 direções com desenhos de só 4 é aceitável em sprite pequeno.
  - **Não espelhe** se houver arma em uma mão, tapa-olho, brasão ou luz lateral. Nesse caso desenhe todas ou ponha o item assimétrico em camada própria.
  - Teste girando o personagem no lugar: a cabeça não pode mudar de tamanho nem de altura.
- **Erro comum:** espelhar com a luz pintada de um lado: ela troca de lugar a cada virada.
- **Fonte:** [SLYNYRD 22](https://www.slynyrd.com/blog/2019/10/21/pixelblog-22-top-down-character-sprites), [SLYNYRD 55](https://www.slynyrd.com/blog/2025/3/24/pixelblog-55-top-down-character-animation).

## Variações

### Troca de paleta
- **O que é:** o mesmo desenho com outra tabela de cores. Rende equipes, níveis de raridade e elementos.
- **Como fazer:**
  1. Cada material usa uma faixa própria de índices.
  2. Troque a faixa inteira, do escuro ao claro, mantendo a **luminosidade** de cada degrau.
  3. Mude o matiz da sombra junto com o da luz.
  4. Compartilhe o contorno e o creme do brilho entre as versões.
- **Erro comum:** girar o matiz da imagem toda: a pele fica verde. Outro: dois materiais que dividem o mesmo índice não podem ser trocados em separado.
- **Fonte:** `(conhecimento geral, sem fonte aberta)`.

### Camadas de equipamento
- **Como fazer:**
  1. Corpo base sem roupa, animado e aprovado.
  2. Cada peça em camada com o **mesmo número de quadros, célula e âncora** do corpo.
  3. Ordem típica de trás para a frente: capa, braço de trás, corpo, calça, bota, túnica, armadura, cabelo, chapéu, braço da frente, arma.
  4. A ordem muda conforme a direção: de costas, a capa fica por cima.
- **Referência pronta:** o gerador LPC monta personagens assim, com célula de 64×64 e folha de 128 px para armas grandes.
- **Licença:** a arte do LPC exige crédito aos autores, e parte dela obriga a manter a mesma licença.
- **Erro comum:** peça desenhada só no idle: ela flutua quando o corpo anda.
- **Fonte:** [LPC](https://github.com/LiberatedPixelCup/Universal-LPC-Spritesheet-Character-Generator), [SLYNYRD 58](https://www.slynyrd.com/blog/2025/10/2/pixelblog-58-top-down-character-animation-part-3); ordem das camadas: `(conhecimento geral, sem fonte aberta)`.

### Personagem em peças móveis
- **O que é:** cabeça, tronco, braços e pernas como peças separadas, movidas por posição.
- **Como fazer:** desenhe também o que fica escondido atrás de cada peça. Esconda as juntas sob material rígido (ombreira, joelheira). Mova em pixels inteiros. Troque a peça por outro desenho em vez de girar.
- **Quando usar:** muitos equipamentos, figurantes, chefes grandes.
- **Erro comum:** girar a peça por filtro, o que mistura pixels de ângulos diferentes.
- **Fonte:** [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Modular).

### Revisão antes de animar
- **Como fazer:** responda sim a tudo.
  1. Reconheço em silhueta preta, no tamanho real?
  2. O rosto é o ponto de maior contraste depois da arma ou do efeito?
  3. A paleta tem de 12 a 20 cores, com rampas compartilhadas?
  4. Tecido, metal e couro se distinguem em tons de cinza?
  5. Não há pixel isolado em tecido nem em pele?
  6. O contorno muda de cor conforme o material e a luz?
  7. Capa, arma e corpo estão em camadas?
- **Fonte:** resume as seções acima; faixa de cores baseada em `mago.png`.

## Fontes

SLYNYRD (artigos abertos):
- https://www.slynyrd.com/blog/2018/9/8/pixelblog-9-melee-attacks
- https://www.slynyrd.com/blog/2019/5/21/pixelblog-17-human-anatomy
- https://www.slynyrd.com/blog/2019/10/21/pixelblog-22-top-down-character-sprites
- https://www.slynyrd.com/blog/2020/7/28/pixelblog-29-anime-faces-and-hair
- https://www.slynyrd.com/blog/2023/11/26/pixelblog-47-tiny-pixels (lido em parte)
- https://www.slynyrd.com/blog/2024/3/25/pixelblog-49-realistic-human-anatomy
- https://www.slynyrd.com/blog/2024/5/24/pixelblog-50-human-walk-cycle
- https://www.slynyrd.com/blog/2025/3/24/pixelblog-55-top-down-character-animation
- https://www.slynyrd.com/blog/2025/7/28/pixelblog-57-knights-monsters-amp-castles
- https://www.slynyrd.com/blog/2025/10/2/pixelblog-58-top-down-character-animation-part-3
- https://www.slynyrd.com/blog/2026/1/26/side-view-run-n-gun
- https://www.slynyrd.com/blog/2026/9/25/pixelblog-64-ninja-platformer

Outras:
- https://saint11.art/blog/pixel-art-tutorials/ (Portrait, Silhouette, Fabric, Metal, Resizing, Cuteness, TopDownTricks, Fundamentals, Modular, skull, vistos)
- https://www.gamedeveloper.com/art/using-graphics-to-express-character-and-theme-in-i-owlboy-i-
- https://www.gamedeveloper.com/art/5-tips-for-making-great-animations-for-2d-games
- https://www.gamedeveloper.com/production/art-design-deep-dive-using-a-3d-pipeline-for-2d-animation-in-i-dead-cells-i-
- https://github.com/LiberatedPixelCup/Universal-LPC-Spritesheet-Character-Generator
- https://lpc.opengameart.org/static/LPC-Style-Guide/build/styleguide.html
- `mago.png` (imagem externa, de autoria desconhecida, não incluída no repositório) (medição própria)

## O que ficou de fora

- **Couro, mãos, chapéu e troca de paleta** não tiveram tutorial próprio aberto. As cores vêm da medição do mago; o restante é conhecimento geral.
- **Autor e origem de `mago.png`:** não identificados. A imagem serve como meta de qualidade; copiar o desenho dela no jogo exige saber de quem é.
- **Tamanho nativo exato do mago:** a ampliação não é inteira, então pode haver diferença de 1 a 2 px. O arquivo original resolveria.
- **Vista isométrica de personagem** e **corpos não humanos vestidos** não foram pesquisados.
- **Tons de pele** diversos e **roupas de época** não foram cobertos.
- **Suavização manual de borda, pontilhado e teoria de cor** pertencem a outros arquivos desta base.
