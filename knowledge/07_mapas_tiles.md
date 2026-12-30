# 07 — Mapas, tiles e cenários

Mapa bom é aquele em que **a grade desaparece e o jogador sabe onde pisar**. Este arquivo cobre tile, autotile, projeções, natureza, céu, parallax, iluminação de mapa e a análise da referência `paisagem.png`. Cor e luz em geral estão em `02_cor_e_luz.md`.

Como ler as marcações:

- **Fonte** traz só página que foi aberta.
- **(heurística do projeto)** é um limite numérico escolhido por nós, a calibrar.
- **(medição própria)** veio de script nosso.
- **(conhecimento geral, sem fonte aberta)** é prática comum não confirmada em página lida.
- Os códigos em maiúsculas são regras do `rules.json`.

Nos autotiles, os vizinhos são N, S, L (leste), O (oeste) e as diagonais NO, NE, SO, SE.

---

## 0. Fazer com o programa: comando `mapa`

Um comando compõe o mapa visto de cima, com colisão, e confere se dá para andar da entrada até a saída.

```sh
pixelforce mapa "vila à noite, com poço, fogueira e 3 casas, sem feira" -o mapas
pixelforce mapa floresta --com "rio, ponte, plato, 3 baus" --semente 3 -o mapas
pixelforce mapa --modelo mapas/mapa_floresta.mapa.json -o mapas     # refaz o que você editou
pixelforce mapa campo --objetos "carvalho,casa,poço" -o objetos     # só as peças soltas
pixelforce mapa        # sem nada: biomas, elementos, letras, objetos e um modelo de exemplo
```

**Biomas:** campo, floresta, outono, neve, deserto, vila, cemiterio, masmorra.

**Elementos de fora:** acampamento, casas, cemiterio, circulo_de_pedras, feira, horta, lago, plato, pomar, ponte, praca, rio, ruinas.
**Da masmorra:** agua, armadilhas, biblioteca, capela, cela, deposito, dormitorio, laboratorio, tesouro, tochas, trono.

**Hora:** `--hora` (ou na frase) é amanhecer, dia, entardecer ou noite. Fora do dia, fogueira, lampião, tocha e janela acendem, e a cena da Godot leva as luzes de verdade.

1. Na frase ou em `--com` e `--sem` vão elementos e objetos (`poço`, `baú`, `placa`), com a quantidade, até 20. `--com` troca o sorteio do bioma; `--com "padrao, feira"` soma a ele. `pediu`, na resposta, diz onde ficou cada objeto citado. `--semente` sorteia outro arranjo. `--largura` e `--altura` vão de 8 a 200 tiles (padrão 44×30).
2. `--tile` é 16, 24, 32 ou 48 (padrão). Tile 48 é a escala de um personagem de 110 px; tile 32, a de um de 73 a 80 px; tile 16, a de um de 40 px.
3. Leia `aprovado`. Se for `false`, `conserto` traz o lugar e o que mudar. O que não coube também aparece ali, com o tamanho que serve.
4. Olhe o `.png`. Gostou do lugar mas não de um canto? Edite o `.mapa.json` em vez de trocar a semente.

### Desenhar o mapa que foi pedido

Todo mapa sai com um `<nome>.mapa.json`, e você também pode escrever um do zero:

- **`desenho`**: uma letra por tile; linhas e colunas contam de 0. Todas as linhas têm o mesmo comprimento.
- **`objetos`** e **`pontos`**: listas de `{"nome", "x", "y"}` em tiles, com fração. `x` e `y` são o **meio da base** do objeto, com `y` para baixo: x 5.5, y 4 pisa no fim da linha 3, no meio da coluna 5.
- **`legenda`**: letra sua para um objeto que se repete, como `"C": "carvalho"`. `carvalho` varia sozinho; `carvalho_b` escolhe a segunda variante.
- **`pontos`** precisa de `entrada` e `saida`. Ponha também onde nasce inimigo, conversa ou evento: o veredito anda até cada um, e até baús, portas e placas.

| Letra | Vira | Regra |
|---|---|---|
| `.` `,` | grama, mato alto | |
| `:` `_` `#` | trilha, terra, pedra | |
| `~` | água | junco e vitória-régia só entram aqui |
| `=` | ponte | retângulo cheio, com passagem de 2 letras de largura; vai até uma letra depois de cada margem e encosta em terra firme |
| `^` e `\|` | platô e barranco | o barranco ocupa as 2 linhas de baixo do platô |
| `/` | escada | 2 linhas × 2 ou 3 colunas, no lugar do barranco: platô em cima, chão livre embaixo |
| `f` `p` | cerca, portão | `pp` faz portão de 2 tiles |
| `%` | horta | |

Na **masmorra**: `#` parede, `.` piso, `:` tapete, `~` água, `=` ponte. A face da parede ocupa as 3 linhas de baixo dela (`\|`). Tocha, estandarte, correntes e porta ficam em `y` = última linha de parede + 3,5.

**Reprovações mais comuns:** objeto em cima de trilha, ponte, escada ou água; duas árvores iguais coladas (troque a variante ou afaste); ponto a que não se chega andando.

### O que é gravado

- `<nome>.png` (o mapa montado) e `gifs/<nome>.gif` (com água e fogo em movimento).
- `<nome>.tmj`: mapa do Tiled 1.10, com camadas, colisão, pincéis de terreno e animação; `<nome>_tileset.png` e `objetos/`.
- `<nome>.json` (ficha, com pontos e objetos em pixels) e `<nome>.mapa.json` (para editar).

**No jogo.** `pixelforce exportar mapas -o jogo`, ou `--motor godot` no próprio comando, monta camadas de tiles, colisão, objetos que passam na frente e atrás do personagem e um marcador por ponto.

### Vista de lado: comando `paisagem`

```sh
pixelforce paisagem "castelo na montanha à noite, com pinheiros e com chão" -o fundo
```

Temas: montanha, floresta, costa, deserto, ruinas. Grava a cena animada e cada camada em PNG, com o seu fator de `parallax`; todas emendam na horizontal. `com chão` (ou `--chao 40`) põe um piso em nível na base, e `pisa_y` é a linha dos pés. Na Godot sai uma cena em que as camadas andam com a câmera.

**Limites.** O `mapa` é só visto de cima. Só se movem água, fogueira, tocha, fonte, altar, velas, caldeirão e armadilha. Em 16×12 tiles cabe cerca de um elemento; masmorra pede 9×9 ou mais. O `.tmj` é conferido pelo formato, não foi aberto no Tiled. Em tocha, correntes e estandarte, `pivo_y` passa da altura da imagem de propósito: eles ficam pendurados na parede, acima do ponto em que o objeto "pisa".

---

## 1. O tile

### 1.1 Tamanho do tile
- **O que é:** a unidade que se repete no mapa. O mais comum é 16×16.
- **Quando usar:** decida antes de desenhar; ele define a escala do personagem e da câmera.
- **Como fazer:** **8×8** para estilo minúsculo; **16×16** como padrão; **24 ou 32** quando o cenário é a estrela. Slynyrd considera acima de 32 um exagero. Use dimensão par e, de preferência, potência de 2.
- **Erro comum → detectar e corrigir:** objetos que não fecham em múltiplos do tile. Projete árvore, casa e móvel dentro da grade e corte em tiles depois. Regra `TILE-DIMENSAO`.
- **Fonte:** https://www.slynyrd.com/blog/2019/8/27/pixelblog-20-top-down-tiles ; https://www.slynyrd.com/blog/2023/11/26/pixelblog-47-tiny-pixels ; https://www.slynyrd.com/blog/2019/9/18/pixelblog-21-top-down-objects

### 1.2 Tile mestre sem emenda
- **O que é:** o tile de preenchimento que encaixa em si mesmo dos quatro lados. Dele saem bordas e variantes.
- **Quando usar:** no início de cada terreno.
- **Como fazer:** 1) desenhe a textura; 2) **desloque o tile em 50%** na horizontal e na vertical, com retorno; 3) a emenda aparece como uma cruz no centro: conserte ali; 4) desloque de volta; 5) deixe alguns grupos atravessarem a borda.
- **Erro comum → detectar e corrigir:** todos os detalhes param antes da borda e surge uma moldura vazia em cada tile. Regra `TILE-COSTURA`; veja sempre em mosaico de 3×3.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Tiles.gif ; https://www.slynyrd.com/blog/2019/8/27/pixelblog-20-top-down-tiles

### 1.3 Peso visual uniforme
- **O que é:** nenhum canto do tile chama mais atenção que outro.
- **Quando usar:** em todo tile de preenchimento.
- **Como fazer:** poucas cores; grupos importantes **sem encostar** um no outro (tocar pela quina pode); áreas movimentadas ao lado de áreas calmas; contraste baixo.
- **Erro comum → detectar e corrigir:** uma pedrinha clara que vira papel de parede de bolinhas. Regra `TILE-EQUILIBRIO`; mande a pedrinha para uma variante rara.
- **Fonte:** https://www.slynyrd.com/blog/2019/8/27/pixelblog-20-top-down-tiles

### 1.4 Variantes que encaixam
- **O que é:** versões do mesmo tile com o miolo diferente e a **borda igual**.
- **Quando usar:** pelo menos uma para cada tile usado em fila, como chão de plataforma, muro e grama.
- **Como fazer:** copie o mestre, congele a moldura de 1 px e mude só o centro. Sorteie com peso: 70% liso, 20% com detalhe, 10% raro (heurística do projeto). Fixe a semente do sorteio pela posição para o mapa não mudar a cada carga.
- **Erro comum → detectar e corrigir:** variante com borda alterada, que cria riscos aleatórios. Regra `TILE-VARIANTE-BORDA`.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Tiles.gif ; https://www.slynyrd.com/blog/2020/5/21/pixelblog-28-side-view-tiles

### 1.5 Quebrar a repetição
- **O que é:** esconder a grade em áreas grandes.
- **Quando usar:** em campo, areia, mar e parede longa.
- **Como fazer:** 1) tenha ao menos dois tiles de grama: um cheio e um quase liso; 2) agrupe o detalhe em **ilhas** e deixe vazio em volta; 3) misture flores, pedras e tufos soltos em camada própria; 4) faça as variantes "rimarem", com as mesmas formas em outra ordem.
- **Erro comum → detectar e corrigir:** sortear detalhes uniformemente, que vira chuvisco. Regra `TILE-REPETICAO`; concentre em manchas.
- **Fonte:** https://androidarts.com/pixtut/pixelart.htm ; https://www.slynyrd.com/blog/2019/8/27/pixelblog-20-top-down-tiles

### 1.6 Jogo mínimo de bordas
- **O que é:** as peças que cercam um terreno: 4 lados, 4 cantos externos, 4 cantos internos e o centro, no total de 13.
- **Quando usar:** ao montar à mão, sem autotile, ou como base para gerar os outros.
- **Como fazer:** desenhe o centro; "apare" o centro para criar os lados; combine lados para os cantos externos; faça os internos por último. Em vista lateral, separe topo, meio e base.
- **Erro comum → detectar e corrigir:** esquecer os cantos internos, o que deixa um buraco nas reentrâncias. Teste com um mapa em forma de "S".
- **Fonte:** https://saint11.art/img/pixel-tutorials/Tiles.gif ; https://www.slynyrd.com/blog/2023/3/26/pixelblog-43-top-down-tiles-part-2

### 1.7 Camadas em vez de tiles prontos
- **O que é:** texturas com fundo transparente empilhadas: terra, grama, sombra, objeto.
- **Quando usar:** quando há 3 terrenos ou mais. Evita desenhar cada par de transição.
- **Como fazer:** ordem usada por Slynyrd no mapa de 8×8, de baixo para cima: 1) terra; 2) grama; 3) sombras 1; 4) árvores e pedras; 5) penhascos 1; 6) sombras 2; 7) penhascos 2.
- **Erro comum → detectar e corrigir:** sombra pintada dentro do tile, que obriga a refazer o tile para cada piso. Deixe a sombra em camada própria.
- **Fonte:** https://www.slynyrd.com/blog/2023/11/26/pixelblog-47-tiny-pixels ; https://www.slynyrd.com/blog/2023/3/26/pixelblog-43-top-down-tiles-part-2

---

## 2. Autotile: o programa escolhe a peça

### 2.1 Qual método escolher
- **O que é:** autotile é a regra que escolhe o desenho de cada célula olhando os vizinhos.
- **Quando usar:** em qualquer mapa editável ou gerado por código.
- **Como fazer:**

| Método | Peças | Olha | Bom para |
|---|---|---|---|
| Marching squares / grade dupla | 16 (15 + vazio) | 4 cantos | terreno orgânico; **padrão do projeto** |
| Wang de borda | 16 | 4 lados | caminhos, cercas, canos |
| Blob | 47 | 8 vizinhos | cantos detalhados, muros |
| Quartos de tile | 20 quartos | 3 vizinhos por quarto | gerar os 47 com pouca arte |

  Com rotação permitida, os 16 de canto caem para 6, contando o vazio. O blob cai para 15 com rotação e 14 com rotação e espelhamento (conta nossa, por script; a fonte cita 16). Rotação só serve quando não há luz lateral.
- **Erro comum → detectar e corrigir:** desenhar 47 tiles para um chão que se resolveria com 15. Comece pela grade dupla.
- **Fonte:** https://www.boristhebrave.com/2021/11/14/classification-of-tilesets/ ; https://www.spritecook.ai/blog/dual-grid-tilesets-explained

### 2.2 Marching squares (cantos)
- **O que é:** cada tile é definido pelo que há em seus quatro cantos.
- **Quando usar:** quando o mapa guarda o terreno nos **vértices**.
- **Como fazer:** `índice = NO + 2·NE + 4·SO + 8·SE`, com 1 para cheio e 0 para vazio.

| Índice | Forma |
|---|---|
| 0 / 15 | vazio / cheio |
| 1, 2, 4, 8 | um canto cheio (canto externo) |
| 3, 12, 5, 10 | lado de cima, de baixo, esquerdo, direito |
| 7, 11, 13, 14 | três cantos cheios (canto interno) |
| 6, 9 | diagonais |

- **Erro comum → detectar e corrigir:** esquecer que 6 e 9 precisam de desenho próprio e decidir se as pontas se tocam ou não. Regra `TILE-DUAL16`.
- **Fonte:** https://www.boristhebrave.com/2013/07/14/tileset-roundup/

### 2.3 Wang de borda
- **O que é:** cada **lado** do tile tem um tipo, e lados vizinhos precisam combinar.
- **Quando usar:** em estradas, rios finos, trilhos, cercas e canos.
- **Como fazer:** `índice = N + 2·L + 4·S + 8·O` (a ordem dos pesos é convenção; fixe uma). São 16 peças: isolada, 4 pontas, 2 retas, 4 curvas, 4 em T e 1 cruz.
- **Erro comum → detectar e corrigir:** usar para áreas cheias. O método não enxerga diagonais e deixa furos nos cantos internos. Para áreas, use 2.2 ou 2.4.
- **Fonte:** https://www.boristhebrave.com/2021/11/14/classification-of-tilesets/ ; a ordem dos pesos é do projeto

### 2.4 Blob de 47 peças
- **O que é:** olha os 8 vizinhos. São 256 combinações, mas só **47** desenhos diferentes, porque uma diagonal só importa se os dois lados ao lado dela existem.
- **Quando usar:** em muros, penhascos e plataformas com cantos trabalhados.
- **Como fazer:**

```
m = NO·1 + N·2 + NE·4 + O·8 + L·16 + SO·32 + S·64 + SE·128
se não (N e O): apague NO      se não (N e L): apague NE
se não (S e O): apague SO      se não (S e L): apague SE
tile = tabela[m]
```

  Tabela `máscara:tile`: 0:0, 2:1, 8:2, 10:3, 11:4, 16:5, 18:6, 22:7, 24:8, 26:9, 27:10, 30:11, 31:12, 64:13, 66:14, 72:15, 74:16, 75:17, 80:18, 82:19, 86:20, 88:21, 90:22, 91:23, 94:24, 95:25, 104:26, 106:27, 107:28, 120:29, 122:30, 123:31, 126:32, 127:33, 208:34, 210:35, 214:36, 216:37, 218:38, 219:39, 222:40, 223:41, 248:42, 250:43, 251:44, 254:45, 255:46.
- **Erro comum → detectar e corrigir:** consultar a tabela sem limpar as diagonais, o que dá "tile não encontrado". Regras `TILE-MASCARA-CANTO` e `TILE-BLOB47`. Conferimos por script: as 256 máscaras viram exatamente estas 47.
- **Fonte:** https://www.boristhebrave.com/2013/07/14/tileset-roundup/

### 2.5 Grade dupla (dual grid)
- **O que é:** duas grades. A **lógica** guarda o terreno por célula; a **visual** é deslocada em meia célula, e cada peça desenhada cobre o encontro de 4 células lógicas.
- **Quando usar:** como primeira opção para terreno: 15 peças, cantos arredondados e nenhum tile ambíguo.
- **Como fazer:** 1) a grade visual tem uma coluna e uma linha a mais; 2) desenhe-a deslocada em −½ tile nos dois eixos; 3) para cada peça visual, leia as 4 células lógicas e aplique o índice de 2.2; 4) com rotação bastam 5 desenhos: lado, canto interno, canto externo, cheio e cantos opostos.
- **Erro comum → detectar e corrigir:** colidir com a grade visual. A colisão usa a **lógica**. Se o personagem pisa meio tile para fora, a grade errada está em uso.
- **Fonte:** https://www.boristhebrave.com/2023/05/31/quarter-tile-autotiling/ ; https://excaliburjs.com/blog/Dual%20Tilemap%20Autotiling%20Technique ; https://www.spritecook.ai/blog/dual-grid-tilesets-explained

### 2.6 Quartos de tile (sub-tiles)
- **O que é:** cada tile é montado com 4 quartos, e cada quarto olha só 3 vizinhos. Com 5 desenhos por quadrante (20 quartos) se geram as 47 peças do blob.
- **Quando usar:** para economizar arte e para gerar conjuntos por código.
- **Como fazer:** para o quarto de cima à esquerda, com os vizinhos O, N e NO:

| O | N | NO | Quarto |
|---|---|---|---|
| 0 | 0 | — | canto externo |
| 1 | 0 | — | borda de cima |
| 0 | 1 | — | borda da esquerda |
| 1 | 1 | 0 | canto interno |
| 1 | 1 | 1 | cheio |

  Repita para os outros três com os vizinhos correspondentes. Gere as 47 peças uma vez e grave na folha, em vez de montar a cada quadro. É a família de formato do RPG Maker: no MV, o tile tem 48×48 e o padrão básico ocupa 2×3 tiles; o quarto tem, portanto, 24×24 (conta nossa).
- **Erro comum → detectar e corrigir:** curvas maiores que meio tile, que não cabem no método e se quebram no meio. Limite o raio a meio tile.
- **Fonte:** https://www.boristhebrave.com/2013/07/14/tileset-roundup/ ; https://www.boristhebrave.com/2023/05/31/quarter-tile-autotiling/ ; https://rpgmakerofficial.com/product/MV_Help/page/01_11_01.html

### 2.7 Vários terrenos juntos
- **O que é:** água, areia, grama e pedra se encontrando no mesmo mapa.
- **Quando usar:** a partir de 3 terrenos.
- **Como fazer:** dê uma **ordem de prioridade** (água < areia < grama < pedra). Cada terreno é uma camada com borda transparente, desenhada sobre as de prioridade menor. Assim, N terrenos pedem N jogos de peças, e não um para cada par. Só com 3 terrenos nos cantos, o jogo completo sem camadas já exigiria 81 peças.
- **Erro comum → detectar e corrigir:** três terrenos no mesmo canto com emenda seca. Garanta que a camada de baixo esteja preenchida por inteiro sob a borda da de cima.
- **Fonte:** https://www.boristhebrave.com/2023/05/31/quarter-tile-autotiling/ ; https://www.boristhebrave.com/2021/11/14/classification-of-tilesets/ ; https://www.slynyrd.com/blog/2023/3/26/pixelblog-43-top-down-tiles-part-2

---

## 3. Projeções, paredes e construções

### 3.1 Lateral (plataforma)
- **O que é:** corte vertical do mundo, com chão, paredes e fundos em camadas.
- **Quando usar:** em plataforma e ação lateral.
- **Como fazer:** 1) tiles de 16×16 e paleta de cerca de 16 cores; 2) incline a face externa do chão em 3/4 para dar volume; 3) ponha uma faixa de grama **acima** da linha de colisão, desenhada na frente do pé do personagem; 4) crie tiles de apoio (raízes, vigas) sob plataformas soltas; 5) use vários fundos simples em vez de um complexo.
- **Erro comum → detectar e corrigir:** não saber o que é sólido. O sólido tem borda clara e contraste; o fundo não tem. Regra `TILE-FUNDO-DISCRETO`.
- **Fonte:** https://www.slynyrd.com/blog/2020/5/21/pixelblog-28-side-view-tiles ; https://saint11.art/img/pixel-tutorials/Vegetation2.gif

### 3.2 De cima em 3/4
- **O que é:** câmera a cerca de 45°, com topo e frente visíveis.
- **Quando usar:** em RPG e aventura.
- **Como fazer:** separe **chão** (sem altura), **frente** (parede) e **topo** (teto do muro). Desníveis e bordas de penhasco criam profundidade sem precisar de perspectiva.
- **Erro comum → detectar e corrigir:** desnível lido como mudança de cor. Acrescente uma frente mais escura de ao menos 1 tile e uma sombra curta na base.
- **Fonte:** https://www.slynyrd.com/blog/2018/3/14/pixelblog-3-graphical-projections-1

### 3.3 Isométrico
- **O que é:** mapa em losangos 2:1.
- **Quando usar:** em construção, tática e cidades.
- **Como fazer:** losango com largura = 2 × altura e dimensões pares (Slynyrd usa peças de 36×36 com o cubo inteiro); a textura precisa fechar nos 4 lados de **cada** face; desenhe do fundo para a frente. Conversão: `tela_x = (x − y)·larg/2` ; `tela_y = (x + y)·alt/2 − z·altura`. Blocos sem contorno encaixam melhor. Folhagem isométrica: ovais perto de 3:2.
- **Erro comum → detectar e corrigir:** fresta de 1 px entre losangos. A ponta do losango tem 2 px de largura; confira a linha central.
- **Fonte:** https://www.slynyrd.com/blog/2022/11/28/pixelblog-41-isometric-pixel-art ; https://www.slynyrd.com/blog/2025/1/23/pixelblog-54-isometric-pixel-art ; https://pixelparmesan.com/blog/fundamentals-of-isometric-pixel-art ; as fórmulas são conhecimento geral, sem fonte aberta

### 3.4 Paredes na vista 3/4
- **O que é:** muro com topo e frente, usado em casas, masmorras e penhascos.
- **Quando usar:** em todo interior e cidade vista de cima.
- **Como fazer:** 1) desenhe a textura da frente; 2) derive a versão inclinada a 45° para as laterais; 3) espelhe e **repinte** pela luz; 4) topo um tom mais claro que a frente; 5) tijolos das laterais mais curtos; 6) use **colunas** nos encontros: servem de canto universal; 7) ao menos uma variante rachada.
- **Erro comum → detectar e corrigir:** topo e frente com o mesmo tom, o que achata o muro. Regra `TILE-TOPO-PAREDE`.
- **Fonte:** https://www.slynyrd.com/blog/2023/7/21/pixelblog-45-bricks-walls-doors-and-more ; https://www.slynyrd.com/blog/2023/3/26/pixelblog-43-top-down-tiles-part-2

### 3.5 Tijolos que fecham a conta
- **O que é:** medida de tijolo que repete sem sobra.
- **Quando usar:** em muro, piso e telhado de telha regular.
- **Como fazer:** em tile de 16 com rejunte de 1 px, o tijolo mede **15, 7, 3 ou 1**. Desloque as fileiras alternadas em metade do módulo. Mostre tijolos em grupos, com áreas lisas entre eles.
- **Erro comum → detectar e corrigir:** desenhar todos os tijolos da parede: vira uma grade ruidosa. Apague o rejunte em parte da área. Regra `TILE-TIJOLO`.
- **Fonte:** https://www.slynyrd.com/blog/2023/7/21/pixelblog-45-bricks-walls-doors-and-more ; https://www.slynyrd.com/blog/2018/2/15/pixelblog-2-texture

### 3.6 Sombras de mapa
- **O que é:** sombra simplificada, que não segue a altura real.
- **Quando usar:** ao lado de muros, árvores e penhascos.
- **Como fazer:** tiles de sombra universais em camada própria; no máximo **1 tile** de comprimento; para um lado e levemente para baixo; uma cor só. Quando a sombra cabe no quadro do objeto, como numa árvore isolada, ela pode vir junto.
- **Erro comum → detectar e corrigir:** sombra longa que cruza outros objetos. Regra `TILE-SOMBRA-CURTA`.
- **Fonte:** https://www.slynyrd.com/blog/2023/7/21/pixelblog-45-bricks-walls-doors-and-more ; https://www.slynyrd.com/blog/2019/9/18/pixelblog-21-top-down-objects

### 3.7 Ordem de desenho pelo pé
- **O que é:** regra que decide quem fica na frente na vista de cima.
- **Quando usar:** em todo mapa 3/4 ou isométrico com objetos altos.
- **Como fazer:** `ordem = y do ponto de apoio`, e não y do topo do sprite. Objeto que voa usa o y do **contato no chão**. Divida em partes o que tem vão, como arcos e pontes. O colisor é a projeção no chão, não o sprite inteiro.
- **Erro comum → detectar e corrigir:** personagem que passa por cima da árvore ao andar atrás dela. Regra `TILE-ORDEM-Y`.
- **Fonte:** https://saint11.art/img/pixel-tutorials/TopDownTricks.gif

### 3.8 Casas e telhados
- **O que é:** construção vista de cima em 3/4, com telhado dominante.
- **Quando usar:** em vilas e cidades.
- **Como fazer:** 1) uma caixa; 2) telhado **maior** que a caixa; 3) curve um pouco as linhas para tirar a rigidez; 4) marque porta e janelas em blocos; 5) luz; 6) textura; 7) para plantas em L ou T, combine duas caixas; 8) uma base de pedra no rodapé.
- **Erro comum → detectar e corrigir:** porta maior ou menor que o personagem. Use a altura do personagem mais 2 a 4 px (heurística do projeto).
- **Fonte:** https://saint11.art/img/pixel-tutorials/Top-Down-Houses-Compressed.gif

### 3.9 Interiores
- **O que é:** cômodos montados com moldura de parede, piso, tapete e móveis.
- **Quando usar:** em casas, lojas e masmorras habitadas.
- **Como fazer:** desenhe os móveis dentro da grade de 16×16, para virarem tiles; faça a escada em proporção ao personagem, com corrimão em camada acima; fundo com pouca saturação e contraste, objetos de frente mais saturados; uma oscilação leve da luz dá vida.
- **Erro comum → detectar e corrigir:** cômodo do tamanho real, que parece vazio. Aproxime os móveis e reduza o cômodo.
- **Fonte:** https://www.slynyrd.com/blog/2021/11/30/pixelblog-35-top-down-interiors ; https://saint11.art/img/pixel-tutorials/indoors.gif

### 3.10 Cidade e ruínas
- **O que é:** repetição geométrica com variação pequena.
- **Quando usar:** em cenário urbano, de ficção científica ou abandonado.
- **Como fazer:** **cidade:** cada prédio em camada própria, vários duplicados com pequenas mudanças; luz de um canto de cima, para contrastar as duas faces; céu e fundo com 2 ou 3 cores. **Ruína:** quebre a **silhueta** primeiro; rachaduras se ramificam como galhos; tijolos gastos perto das quinas; mato nas juntas.
- **Erro comum → detectar e corrigir:** ruína feita só com riscos por dentro. Se a silhueta continua reta, falta demolir.
- **Fonte:** https://www.slynyrd.com/blog/2019/2/23/pixelblog-14-cityscapes ; https://saint11.art/img/pixel-tutorials/City.gif ; https://saint11.art/img/pixel-tutorials/Ruins.gif

---

## 4. Natureza

### 4.1 Grama
- **O que é:** textura de base da maioria dos mapas.
- **Quando usar:** em campo, bosque e topo de plataforma.
- **Como fazer:** fundo liso, tufos de 3 a 5 px em ilhas e 2 ou 3 tons próximos. Na paisagem com profundidade: **perto**, lâminas grossas; **plano seguinte**, grupos de 1 a 2 px; **longe**, nenhuma textura.
- **Erro comum → detectar e corrigir:** lâminas iguais em todo o tile. Regra `TILE-EQUILIBRIO`.
- **Fonte:** https://androidarts.com/pixtut/pixelart.htm ; https://www.slynyrd.com/blog/2026/5/27/pixelblog-62-landscape-backgrounds ; o tamanho do tufo é heurística do projeto

### 4.2 Areia e terra
- **O que é:** superfície quase lisa com ondas suaves.
- **Quando usar:** em praia, deserto, estrada e margem.
- **Como fazer:** linhas em **"S" longo e irregular**; borda dura no lado da sombra e suave no da luz; sombra fria, luz quente; poucas pedrinhas.
- **Erro comum → detectar e corrigir:** pontilhado uniforme. Troque por 2 ou 3 ondas por tile.
- **Fonte:** https://www.slynyrd.com/blog/2023/3/26/pixelblog-43-top-down-tiles-part-2 ; https://saint11.art/img/pixel-tutorials/Sand.gif

### 4.3 Água parada em tile
- **O que é:** superfície com uma rede de linhas claras que respira.
- **Quando usar:** em lago, mar calmo e fosso.
- **Como fazer:** **desenho:** rede de linhas de 1 px em formato de bolhas, interrompida, com brilhos e uma cópia mais escura cerca de **2 px abaixo**. **Movimento, opção A:** 2 quadros mais um intermediário misturado a 50%. **Opção B:** duas camadas: a de cima muda de **tamanho** sem sair do lugar mais que 1 px; a de baixo desliza em velocidade constante. Uma onda por grupo.
- **Erro comum → detectar e corrigir:** linhas que pulam de lugar. Regra `TILE-AGUA-PASSO`.
- **Fonte:** https://www.slynyrd.com/blog/2023/3/26/pixelblog-43-top-down-tiles-part-2 ; https://saint11.art/img/pixel-tutorials/Water.gif

### 4.4 Rio, cachoeira e ondas
- **O que é:** água com direção.
- **Quando usar:** em cenários com corrente, queda ou mar.
- **Como fazer:** **cachoeira:** boca clara no topo, corpo com faixas que descem e escurecem, espuma embaixo; ciclo de 6 quadros. **Rio:** pequenas linhas que crescem e somem na direção da corrente. **Onda:** seno construído com ovais encadeados, com **cristas mais íngremes que os vales**. No RPG Maker MV, a água usa 3 padrões lado a lado, e a cachoeira, 3 na vertical.
- **Erro comum → detectar e corrigir:** faixas de mesma largura e velocidade, com cara de esteira. Varie a largura e o atraso.
- **Fonte:** https://www.slynyrd.com/blog/2018/10/12/pixelblog-10-water-in-motion ; https://rpgmakerofficial.com/product/MV_Help/page/01_11_01.html

### 4.5 Reflexo na água
- **O que é:** a cena virada de cabeça para baixo, simplificada.
- **Quando usar:** em lagos calmos com horizonte visível.
- **Como fazer:** 1) espelhe na vertical; 2) encurte um pouco; 3) desça um tom na rampa e reduza a saturação; 4) corte com linhas horizontais claras; 5) desloque linhas alternadas em 1 px para animar. Lua e sol viram uma coluna de tracinhos.
- **Erro comum → detectar e corrigir:** reflexo tão nítido quanto o original. Reduza a 3 ou 4 cores.
- **Fonte:** https://www.slynyrd.com/blog/2018/10/12/pixelblog-10-water-in-motion ; os passos 3 e 5 são heurística do projeto

### 4.6 Rochas de cenário
- **O que é:** pedras soltas, paredões e degraus naturais.
- **Quando usar:** em margens, trilhas, montanhas e bordas de mapa.
- **Como fazer:** pequena: blocos de cor e depois cinzel. Grande: contorno anguloso, planos, fendas. A face voltada para a luz recebe 1 tom claro e **quinas** quase brancas; o lado oposto vai ao tom mais escuro. Musgo na parte de cima e nas fendas. Mantenha o matiz do solo.
- **Erro comum → detectar e corrigir:** pedras todas do mesmo tamanho. Use grupos de 1 grande, 2 médias e 3 pequenas (heurística do projeto).
- **Fonte:** https://www.slynyrd.com/blog/2019/1/22/pixelblog-13-rocks ; https://saint11.art/img/pixel-tutorials/Rock.gif

### 4.7 Árvore por módulos
- **O que é:** a copa inteira nasce de **um** maço de folhas repetido.
- **Quando usar:** em florestas, para produzir rápido e com unidade.
- **Como fazer:** 1) desenhe um maço em bola, com folhas simples (trapézio, quadrado 2×2 ou círculo) e 4 ou 5 cores; 2) faça 3 versões: média, um passo mais escura e um passo mais clara; 3) empilhe: escuras embaixo e no lado da sombra, claras no alto do lado da luz; 4) escureça uma meia-lua embaixo e clareie um círculo no alto; 5) para o vento, mova as camadas em 1 px com atraso.
- **Erro comum → detectar e corrigir:** copa com luz igual em toda parte, com cara de brócolis chapado. Confira se o topo está ao menos 2 tons acima da base.
- **Fonte:** https://www.slynyrd.com/blog/2023/5/22/pixelblog-44-top-down-trees ; https://www.slynyrd.com/blog/2018/2/15/pixelblog-2-texture ; https://www.slynyrd.com/blog/2019/9/18/pixelblog-21-top-down-objects

### 4.8 Troncos, galhos e pinheiros
- **O que é:** a estrutura que sustenta a copa.
- **Quando usar:** em árvores de perto e em molduras de cena.
- **Como fazer:** **tronco:** cilindro com faixas verticais largas no centro e estreitas nas bordas; afine nas bifurcações; raízes abertas na base. **Pinheiro:** uma vara como guia e galhos de cima para baixo, cada camada mais larga que a de cima e com sombra por baixo. **Moldura:** tronco torcido em "S", com galhos que entram na cena.
- **Erro comum → detectar e corrigir:** tronco reto de largura constante. Varie a largura em 1 a 2 px a cada trecho.
- **Fonte:** https://www.slynyrd.com/blog/2023/5/22/pixelblog-44-top-down-trees ; a parte da moldura foi observada na referência do projeto

### 4.9 Folhagem e vegetação em camadas
- **O que é:** arbustos, trepadeiras e plantas de frente e de fundo.
- **Quando usar:** para esconder emendas, dar vida e criar profundidade.
- **Como fazer:** 1) silhueta; 2) luz; 3) detalhe só na **borda** e na transição, com miolo calmo; 4) cerca de metade da rampa em verdes claros; 5) luz quente e sombra fria; 6) plantas da frente desenhadas por cima do jogador, acima da linha de colisão; 7) ao longe, a cor se dissolve no céu.
- **Erro comum → detectar e corrigir:** cada folha desenhada. Sugira folhas em 20% a 30% da área (heurística do projeto) e deixe o resto liso.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Vegetation.gif ; https://saint11.art/img/pixel-tutorials/Vegetation2.gif ; https://saint11.art/img/pixel-tutorials/Vegetation3.gif ; https://www.slynyrd.com/blog/2019/3/7/pixelblog-15-plant-life

### 4.10 Montanhas e neve
- **O que é:** grandes pedras pontudas, em 1 a 3 planos de distância.
- **Quando usar:** em fundos de paisagem.
- **Como fazer:** 1) linha de crista irregular; 2) uma aresta principal que desce em zigue-zague e separa a face clara da escura; 3) arestas secundárias paralelas à encosta; 4) sombra com as **cores do céu**; 5) faixa de névoa na base. **Neve:** clara e quase branca nas faces para a luz, azul-acinzentada na sombra, só nas superfícies onde pousaria; rocha aparente nas paredes verticais.
- **Erro comum → detectar e corrigir:** triângulos iguais em fila. Varie altura, largura e sobreposição.
- **Fonte:** https://www.slynyrd.com/blog/2019/1/22/pixelblog-13-rocks ; https://www.slynyrd.com/blog/2026/5/27/pixelblog-62-landscape-backgrounds ; https://saint11.art/img/pixel-tutorials/Ice.gif

---

## 5. Céu, profundidade e composição

### 5.1 Céu em faixas com dithering
- **O que é:** degradê feito de poucas cores sólidas, com o padrão só nas fronteiras.
- **Quando usar:** em fundos de paisagem, amanhecer e entardecer.
- **Como fazer:** 1) escolha de 5 a 8 cores, do alto ao horizonte; 2) faça faixas horizontais, mais estreitas perto do horizonte se quiser reforçar a distância; 3) em cada fronteira, uma faixa de xadrez de 50% (como na referência) ou uma sequência de 25%, 50% e 75%, mais suave; 4) passe por um cinza neutro ao ir do azul ao laranja, para não surgir verde; 5) o halo da lua ou do sol usa o mesmo sistema, em anéis.
- **Erro comum → detectar e corrigir:** céu inteiro em xadrez. Deixe ao menos metade de cada faixa lisa (heurística do projeto).
- **Fonte:** https://www.slynyrd.com/blog/2026/5/27/pixelblog-62-landscape-backgrounds ; https://pixelparmesan.com/blog/dithering-for-pixel-artists ; a faixa de 50% e os passos 4 e 5 foram medidos ou observados na referência ; o passo 2 é heurística do projeto

### 5.2 Nuvens
- **O que é:** agrupamentos de esferas com base reta.
- **Quando usar:** em céu aberto e em parallax.
- **Como fazer:** 1) mancha com arcos de tamanhos diferentes; 2) base plana; 3) cor lisa de fundo e 2 ou 3 tons de sombra com matiz deslocado; 4) contraste baixo; 5) contra a luz, borda clara; 6) as mais próximas têm mais contraste, as distantes quase somem.
- **Erro comum → detectar e corrigir:** contorno de bolinhas iguais. Alterne arcos de 3, 7 e 12 px (exemplo do projeto).
- **Fonte:** https://saint11.art/img/pixel-tutorials/CLouds.gif ; https://www.slynyrd.com/blog/2018/2/15/pixelblog-2-texture ; https://www.slynyrd.com/blog/2026/5/27/pixelblog-62-landscape-backgrounds

### 5.3 Estrelas e lua
- **O que é:** pontos de luz no céu noturno.
- **Quando usar:** em noite e espaço.
- **Como fazer:** estrelas de 1 px em 2 ou 3 variações de cor; poucas em cruz; algumas mais fortes dão ritmo. Para piscar: poucos quadros, mudança pequena de cor, só parte delas e **fora de sincronia**. Lua cheia: disco claro e halo em anéis; planeta: dois círculos deslocados para a sombra. Evite fundo 100% preto.
- **Erro comum → detectar e corrigir:** estrelas espalhadas por igual. Agrupe em manchas e deixe vazios.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Stars.gif

### 5.4 Parallax em jogo
- **O que é:** camadas que andam em velocidades diferentes para simular distância.
- **Quando usar:** em jogo lateral e em menus.
- **Como fazer:** `posição_na_tela = arredonda((posição − câmera) × fator + deslocamento)`. Fatores de exemplo do projeto: céu 0; montanhas 0,1; colinas 0,3; árvores 0,6; jogo **1**; folhagem da frente 1,3; interface 0. **Perto:** saturado, contrastado, quente e detalhado. **Longe:** o oposto.
- **Erro comum → detectar e corrigir:** arredondar a câmera antes de multiplicar, o que faz as camadas tremerem. Guarde a posição com decimais e arredonde só no desenho. Regra `PARALLAX-ORDEM`.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Parallax.gif ; o detalhe do arredondamento é conhecimento geral, sem fonte aberta

### 5.5 Parallax em ciclo perfeito
- **O que é:** animação pronta (GIF, vídeo, menu) que volta ao início sem salto.
- **Quando usar:** em cenas de apresentação e fundos animados.
- **Como fazer:** cada camada anda um número **inteiro** de pixels por quadro, e esse número divide a largura. Com 96 px: 1, 2, 3, 4, 6, 8, 12, 16, 24, 32 ou 48. A camada mais distante usa 1; as outras, os valores seguintes. Quadros = largura (96), a 0,08 s. Ciclos internos, como rodas, precisam dividir o total. Outro exemplo publicado: tela de 192×96, 192 quadros a 0,05 s e 9 camadas.
- **Erro comum → detectar e corrigir:** 0,5 px por quadro, que treme. Regras `PARALLAX-INTEIRO` e `ANIM-CICLO-DIVISOR`.
- **Fonte:** https://www.slynyrd.com/blog/2019/11/12/pixelblog-23-parallax-scrolling ; https://www.slynyrd.com/blog/2023/9/25/pixelblog-46-anti-gravity-racing-scene

### 5.6 Compor uma paisagem do zero
- **O que é:** método de poucas cores para fundos completos.
- **Quando usar:** em qualquer cenário amplo.
- **Como fazer:** 1) tela pequena, por exemplo 192×144; 2) até 16 cores; 3) barras horizontais: defina o **horizonte**; 4) divida céu e chão em faixas; 5) encaixe os planos: longe (claro, sem textura), médio, perto (escuro, saturado, mais contraste); 6) ponha o ponto de interesse fora do centro; 7) linhas que levem o olho até ele (escada, rio, galho); 8) moldura escura na frente; 9) por último, detalhes minúsculos como pássaros.
- **Erro comum → detectar e corrigir:** começar pelo detalhe. Se a cena não funciona em barras e manchas, volte ao passo 3.
- **Fonte:** https://www.slynyrd.com/blog/2026/5/27/pixelblog-62-landscape-backgrounds ; https://www.slynyrd.com/blog/2018/11/16/pixelblog-11-landscape-pixeling ; os passos 6 a 9 foram observados na referência

### 5.7 Fundo que não atrapalha o jogo
- **O que é:** cenário apagado de propósito.
- **Quando usar:** em jogo de ação, luta e tiro.
- **Como fazer:** menos saturação, menos contraste e nenhum contorno no fundo; reserve as cores vivas e os escuros mais fortes para personagem, inimigo e item. Clareie ou enevoe a faixa onde a ação acontece.
- **Erro comum → detectar e corrigir:** procurar o personagem na tela. Regras `TILE-FUNDO-DISCRETO` e `COR-TESTE-CINZA`.
- **Fonte:** https://www.slynyrd.com/blog/2026/5/27/pixelblog-62-landscape-backgrounds ; https://saint11.art/img/pixel-tutorials/indoors.gif

---

## 6. Iluminação de mapa

### 6.1 Horário por rampa
- **O que é:** dia, tarde e noite com o mesmo desenho e rampas diferentes.
- **Quando usar:** em ciclo de dia e noite ou em biomas com clima.
- **Como fazer:** guarde os tiles em índices; crie uma paleta por horário com o mesmo número de cores; transite por passos discretos (4 a 8 paletas intermediárias, heurística do projeto).
- **Erro comum → detectar e corrigir:** retângulo azul transparente por cima, que cria cores fora da paleta. Se usar camada de cor, faça na resolução base e quantize depois.
- **Fonte:** (conhecimento geral, sem fonte aberta) ; troca de rampa em http://danfessler.com/blog/hd-index-painting-in-photoshop

### 6.2 Luz local em faixas
- **O que é:** tocha, janela ou lampião que clareia tiles ao redor.
- **Quando usar:** em masmorra, vila à noite e interior.
- **Como fazer:** 1) escureça o ambiente; 2) dê ao raio 2 ou 3 anéis; 3) cada anel sobe um tom na rampa, com matiz quente; 4) borda do anel irregular ou com Bayer; 5) oscile o raio em 1 px; 6) paredes voltadas para a luz clareiam mais que o chão.
- **Erro comum → detectar e corrigir:** círculo perfeito com degradê liso. Reduza a faixas na resolução base.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Darkness.gif ; https://www.gdquest.com/library/lighting_with_normal_maps (luz 2D sobre ambiente escurecido) ; os anéis são heurística do projeto

---

## 7. Uma referência medida: `paisagem.png` (imagem externa, de autoria desconhecida, não incluída no repositório)

### 7.1 O que a imagem mostra
- **O que é:** entardecer com lua, lago, montanhas nevadas, um pico rochoso, um pagode sobre pedras e cerejeiras. O arquivo tem 940×452 px, com célula de arte de cerca de 1,46 px, o que indica uma tela original perto de 640×309 (medida em `10_conversao_imagem.md`, 4.8).
- **Quando usar:** como alvo de aparência para cenários.
- **Como fazer (planos observados, do fundo para a frente):** as medidas em pixels valem para uma versão de **320 px de largura**, metade da original.

| Plano | Onde | Técnica visível |
|---|---|---|
| Céu | topo até 45% da altura | poucas cores sólidas, do azul-ardósia ao pêssego, com uma faixa de xadrez de 50% entre cada par |
| Lua | 19% da largura, 11% da altura | disco de cerca de 10 px e halo em anéis pontilhados |
| Pássaros | em volta da lua | marcas de 1 a 3 px, em bando irregular |
| Montanhas nevadas | faixa central esquerda | poucos tons azul-cinza; neve em grupos diagonais |
| Pico rochoso | 32% da largura | facetas verticais, mata verde, mastro vermelho fino |
| Lago | horizonte a cerca de 69% da altura | linha rosa de 1 px no horizonte, tracinhos sob a lua |
| Arbustos | margem esquerda | maços rosa iluminados por cima e base índigo |
| Pagode | 69% da largura | telhado escuro com brilho nas quinas, madeira quente nas vigas |
| Pedras e escada | centro para baixo | quinas claras, musgo, degraus que levam ao pagode |
| Tronco e copa | direita | moldura escura e retorcida; folhagem rosa em maços |
| Moita escura | canto direito | massa quase preta, com textura mínima |

- **Erro comum → detectar e corrigir:** copiar os detalhes e perder os planos. Reduza a referência a 5 tons de cinza: os planos precisam continuar separados.
- **Fonte:** observação e medição próprias

### 7.2 Rampas medidas na referência
- **O que é:** cores médias por região, do escuro ao claro. São **aproximadas**: o arquivo foi redimensionado com interpolação, então nenhuma delas é "a cor original".
- **Quando usar:** como ponto de partida da paleta do cenário.
- **Como fazer:**

| Região | Tons medidos (L OKLab do primeiro ao último) |
|---|---|
| Céu, do alto ao horizonte | 546276 757b84 99999a a6a6a6 b8b6b5 d9bcaf f8c5a8 (0,49 → 0,86) |
| Halo e lua | 9a9c9e b6b6b7 c5c5c6 d6d7d9 fdfdfd (0,69 → 0,99) |
| Montanha nevada | 225740 (mata) 576c89 6d819e 959fae d7d3d0 (0,41 → 0,87) |
| Pico rochoso | 202830 333e44 3f5d4e 777c74 9e9996 bfb7b9 (0,27 → 0,79) |
| Mata do pico | 233035 206143 (0,30 → 0,44) |
| Lago distante | 22283b 53647e 8ca9be, e d25684 na linha do horizonte |
| Lago próximo | 242b35 234e40 1f567a 157d99 (0,29 → 0,55) |
| Cerejeira | 202328 50454c a22f4d dc3470 ec6fa1 (0,25 → 0,70) |
| Índigo na sombra da folhagem | 18192c 232748 2d3064 4b537d (0,22 → 0,45) |
| Pagode, telhado e massa | 111418 323135 5c5452 6a7486 (0,19 → 0,56) |
| Pagode, madeira iluminada | 302116 4e3622 765234 a97b59 e9b390 (0,26 → 0,81) |
| Pedras próximas | 151a20 252d31 324535 595963 7d7674 aca5a0 (0,22 → 0,73) |
| Musgo | 344635 507832 (0,37 → 0,53) |
| Tronco | 14181e 2b323c 585858 a48d7a (0,21 → 0,66) |
| Moita da frente | 0b0f14 16191e 22262d (0,17 → 0,27) |

  **Paleta pronta de 26 cores**, obtida ao fundir a tabela com distância de 0,05 em OKLab:

```
546276 757b84 99999a b8b6b5 d9bcaf f8c5a8 d6d7d9 fdfdfd 225740 202830 333e44 8ca9be d25684
1f567a 157d99 50454c a22f4d dc3470 ec6fa1 111418 5c5452 4e3622 765234 a97b59 507832 2d3064
```

  **Parte dessas cores é mistura de dithering, não cor de verdade.** Certas: `757b84` (meio entre `546276` e `99999a`) e `d9bcaf` (meio entre `b8b6b5` e `f8c5a8`). Suspeitas: `d6d7d9`, `202830`, `333e44`, `1f567a` e `50454c`. No céu, os valores exatos mais comuns são `4e5f79`, `9c9c9c`, `b8b8b8` e `f8c0a7`: são essas as cores sólidas. A paleta real tem, portanto, menos de 26 cores.

  Testada na própria referência em 318×154 px, deu erro médio de 0,030 em OKLab e manteve o visual. Áreas aproximadas: escuros 111418 e 202830, 30%; azuis-cinza 546276 e 757b84, 23%; rosas a22f4d, dc3470 e ec6fa1, 5%.

  Leitura: os escuros de todos os materiais convergem para o mesmo azul quase preto, o que é a "sombra compartilhada" de `02_cor_e_luz.md`. O rosa é o único matiz muito saturado e funciona como destaque, com pouca área. O céu vai do frio ao quente **passando por cinza neutro**.
- **Erro comum → detectar e corrigir:** somar todas as linhas da tabela e chegar a mais de 60 cores. Use a paleta fundida.
- **Fonte:** medição própria (agrupamento de cores em cerca de 41 mil pontos da imagem, em grade regular)

### 7.3 Receita para gerar algo desse nível
- **O que é:** a ordem de construção que reproduz o visual sem copiar a imagem.
- **Quando usar:** ao pedir um cenário "igual à foto".
- **Como fazer:**
  1. tela base de 320×180, ou 320×154 para manter a proporção da referência; horizonte perto de 69% da altura;
  2. luz fria vinda de trás e do alto à esquerda, mais brilho quente do horizonte;
  3. céu com as cores sólidas `4e5f79`, `9c9c9c`, `b8b8b8` e `f8c0a7` e uma faixa de **xadrez de 50%** entre cada par; halo da lua em 4 anéis, no mesmo sistema;
  4. montanhas em 4 tons: crista, aresta em zigue-zague, neve em grupos diagonais de 2 a 5 px;
  5. pico rochoso com facetas verticais de 3 a 6 px de largura e luz no lado esquerdo;
  6. lago: cor lisa, linha clara no horizonte, reflexos horizontais de 2 a 12 px;
  7. construção com telhados curvos: massa quase preta, quinas claras de 1 px, madeira quente só onde há luz;
  8. pedras: massas verticais arredondadas com topo claro e fenda escura; escada em degraus de 2 px alternando claro e escuro;
  9. folhagem em maços: sombra quase preta, índigo, vinho, rosa e rosa-claro, com o claro **em cima** de cada maço;
  10. moldura escura à direita e embaixo;
  11. limpeza de órfãos, checagem de banding e validação com `rules.json`.

  Os tamanhos em pixels são heurísticas do projeto, tiradas da observação da imagem ampliada.
- **Erro comum → detectar e corrigir:** reduzir a própria referência e chamar de resultado. O arquivo reprova em `CONV-GRADE-FRACIONARIA` e `CONV-DENSIDADE-COR`; ele é alvo de comparação, não matéria-prima. Meça a semelhança pela distribuição de L por plano e pela área de rosa, perto de 5%.
- **Fonte:** receita do projeto, com base nas técnicas deste arquivo

---

## Fontes

Abertas e usadas neste arquivo:

- Autotile: https://www.boristhebrave.com/2021/11/14/classification-of-tilesets/ ; https://www.boristhebrave.com/2013/07/14/tileset-roundup/ ; https://www.boristhebrave.com/2023/05/31/quarter-tile-autotiling/ ; https://www.spritecook.ai/blog/dual-grid-tilesets-explained ; https://excaliburjs.com/blog/Dual%20Tilemap%20Autotiling%20Technique ; https://rpgmakerofficial.com/product/MV_Help/page/01_11_01.html
- Slynyrd, tiles e construções: https://www.slynyrd.com/blog/2019/8/27/pixelblog-20-top-down-tiles ; https://www.slynyrd.com/blog/2019/9/18/pixelblog-21-top-down-objects ; https://www.slynyrd.com/blog/2020/5/21/pixelblog-28-side-view-tiles ; https://www.slynyrd.com/blog/2021/11/30/pixelblog-35-top-down-interiors ; https://www.slynyrd.com/blog/2022/11/28/pixelblog-41-isometric-pixel-art ; https://www.slynyrd.com/blog/2023/3/26/pixelblog-43-top-down-tiles-part-2 ; https://www.slynyrd.com/blog/2023/5/22/pixelblog-44-top-down-trees ; https://www.slynyrd.com/blog/2023/7/21/pixelblog-45-bricks-walls-doors-and-more ; https://www.slynyrd.com/blog/2023/11/26/pixelblog-47-tiny-pixels ; https://www.slynyrd.com/blog/2025/1/23/pixelblog-54-isometric-pixel-art
- Slynyrd, natureza e fundos: https://www.slynyrd.com/blog/2018/2/15/pixelblog-2-texture ; https://www.slynyrd.com/blog/2018/3/14/pixelblog-3-graphical-projections-1 ; https://www.slynyrd.com/blog/2018/10/12/pixelblog-10-water-in-motion ; https://www.slynyrd.com/blog/2018/11/16/pixelblog-11-landscape-pixeling ; https://www.slynyrd.com/blog/2019/1/22/pixelblog-13-rocks ; https://www.slynyrd.com/blog/2019/2/23/pixelblog-14-cityscapes ; https://www.slynyrd.com/blog/2019/3/7/pixelblog-15-plant-life ; https://www.slynyrd.com/blog/2019/11/12/pixelblog-23-parallax-scrolling ; https://www.slynyrd.com/blog/2023/9/25/pixelblog-46-anti-gravity-racing-scene ; https://www.slynyrd.com/blog/2026/5/27/pixelblog-62-landscape-backgrounds
- saint11 (imagens lidas em `https://saint11.art/img/pixel-tutorials/`): Tiles.gif, TopDownTricks.gif, Top-Down-Houses-Compressed.gif, indoors.gif, City.gif, Ruins.gif, Sand.gif, Water.gif, Rock.gif, Vegetation.gif, Vegetation2.gif, Vegetation3.gif, Ice.gif, CLouds.gif, Stars.gif, Parallax.gif e Darkness.gif
- Outras: https://androidarts.com/pixtut/pixelart.htm ; https://pixelparmesan.com/blog/fundamentals-of-isometric-pixel-art ; https://pixelparmesan.com/blog/dithering-for-pixel-artists ; https://www.gdquest.com/library/lighting_with_normal_maps ; http://danfessler.com/blog/hd-index-painting-in-photoshop
- Medição própria sobre `paisagem.png` (imagem externa, de autoria desconhecida, não incluída no repositório)

## O que ficou de fora

- **Geração de mapas por código** (ruído, colapso de função de onda, salas e corredores): fora do tema pesquisado.
- **Construtor de cidades isométrico** (Pixelblog 51): a página foi baixada, mas não lida.
- **Red Blob Games sobre autotile:** a página procurada não traz tutorial de autotile, por isso não é citada.
- **Oskar Stålberg:** a grade dupla é atribuída a ele por Boris the Brave; nenhum material do próprio foi aberto.
- **Tiles hexagonais, lava, pântano, neve em tile e estações do ano** não têm técnica própria.
- **Horário por rampa (6.1)** vem de conhecimento geral. Falta fonte aberta.
- **Tamanhos em pixels da receita 7.3** são leitura visual, ainda sem teste contra o gerador do projeto.
