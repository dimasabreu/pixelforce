# 01 — Fundamentos de pixel art

Pixel art é desenho em que **cada pixel foi decidido**. A resolução baixa é consequência; o que define a técnica é o controle. Este arquivo cobre forma, linha, suavização, sombra, contorno, materiais e estilos. Cor e luz estão em `02_cor_e_luz.md`, e a conversão de fotos, em `10_conversao_imagem.md`.

Como ler as marcações:

- **Fonte** traz só página que foi aberta.
- **(heurística do projeto)** é um limite numérico escolhido por nós, a calibrar.
- **(conhecimento geral, sem fonte aberta)** é prática comum não confirmada em página lida.
- Os códigos em maiúsculas são regras do `rules.json`.

Termos usados em todo o arquivo:

- **Degrau:** trecho reto de pixels em uma linha inclinada. Uma linha com degraus 3,3,3 anda 3 px, desce 1, anda 3 px, e assim por diante.
- **Grupo (cluster):** conjunto de pixels vizinhos da mesma cor.
- **Rampa:** tons de um material, do escuro ao claro.
- **AA (anti-aliasing):** pixels de tom intermediário que suavizam uma borda.

---

## 1. Decisões iniciais

### 1.1 O que conta como pixel art
- **O que é:** imagem em que o artista, ou a IA, controla posição e cor de cada pixel. Borrão, degradê automático, pincel macio e centenas de cores são sinais do contrário.
- **Quando usar:** como critério de aceite de qualquer peça.
- **Como fazer:** use lápis de 1 px, balde de tinta e linha reta; trabalhe com paleta fechada; salve em PNG ou GIF.
- **Erro comum → detectar e corrigir:** imagem HD reduzida apresentada como pixel art. Conte as cores e teste a grade (`CONV-GRADE-INTEIRA`, `CONV-DENSIDADE-COR`); se reprovar, siga `10_conversao_imagem.md`.
- **Fonte:** https://pixeljoint.com/forum/forum_posts.asp?TID=11299 ; https://www.slynyrd.com/blog/2018/5/16/pixelblog-5-back-to-basics

### 1.2 Escolher a resolução pelo menor detalhe
- **O que é:** o tamanho da peça sai da menor coisa que precisa ser lida.
- **Quando usar:** antes do primeiro pixel.
- **Como fazer:** 1) pergunte qual é o menor detalhe obrigatório (em personagem, os olhos); 2) defina quantos pixels ele precisa; 3) calcule o resto por proporção; 4) na dúvida, vá para o **menor**. Um hambúrguer, por exemplo, fica ideal em 32×32, ainda bom em 48 e quase grande demais em 64. Uma pose inclinada mostra mais informação no mesmo espaço.
- **Erro comum → detectar e corrigir:** resolução alta "para caber detalhe". Mais pixels dão mais trabalho em linha, AA e animação. Se dá para reduzir pela metade sem perder leitura, reduza.
- **Fonte:** https://pixelparmesan.com/blog/choosing-the-right-resolution-for-your-pixel-art

### 1.3 Tamanhos de partida
- **O que é:** uma tabela para não começar do zero.
- **Quando usar:** ao abrir um projeto ou pedir um recurso novo.
- **Como fazer:**

| Peça | Tamanho | Base |
|---|---|---|
| Personagem minúsculo | 8 px de altura | Pixelblog 59 |
| Tile padrão | 16×16 | Pixelblog 20 e 35 |
| Personagem de RPG | 16×32 | medida usual de Slynyrd (Pixelblog 47) |
| Item | igual ao tile, 16×16 | Pixelblog 24 |
| Personagem com expressão | 32 a 48 px de altura | heurística do projeto |
| Retrato ou chefe | 64 a 96 px | heurística do projeto |
| Fundo de paisagem | 192×144 mostrado a 4× | Pixelblog 62 |

  Deixe 1 px de folga no quadro: um corpo de 23 px em quadro de 24 pode balançar 1 px.
- **Erro comum → detectar e corrigir:** itens, personagem e cenário em densidades diferentes. Regra `ESCALA-DENSIDADE`.
- **Fonte:** https://www.slynyrd.com/blog/2019/8/27/pixelblog-20-top-down-tiles ; https://www.slynyrd.com/blog/2023/11/26/pixelblog-47-tiny-pixels ; https://www.slynyrd.com/blog/2025/11/28/pixelblog-59-tiny-sci-fi-pixels ; https://www.slynyrd.com/blog/2019/12/21/pixelblog-24-items ; https://www.slynyrd.com/blog/2026/5/27/pixelblog-62-landscape-backgrounds ; https://androidarts.com/pixtut/pixelart.htm

### 1.4 Escala inteira
- **O que é:** mostrar a arte 2×, 3×, 4×… sem filtro.
- **Quando usar:** em toda exibição e publicação. O arquivo-fonte fica em 1:1.
- **Como fazer:** vizinho mais próximo e fator inteiro. 200% sim; 250% e 193,5% não.
- **Erro comum → detectar e corrigir:** colunas com larguras diferentes. Regra `ESCALA-INTEIRA`.
- **Fonte:** https://www.derekyu.com/makegames/pixelart.html ; https://www.slynyrd.com/blog/2018/5/16/pixelblog-5-back-to-basics

### 1.5 Fluxo para sprite grande (perto de 96×96)
- **O que é:** partir da linha. Funciona quando há espaço para contorno.
- **Quando usar:** em retratos, chefes e personagens de luta.
- **Como fazer:** 1) paleta de 16 ou 32 cores; 2) rascunho solto do contorno; 3) linha limpa de 1 px; 4) cores lisas; 5) luz de cima e um pouco à frente, com sombras em grupos grandes; 6) AA nas junções internas; 7) contorno seletivo; 8) brilhos e detalhes; 9) espelhe, veja em cinza e aperte os olhos.
- **Erro comum → detectar e corrigir:** detalhar antes de a silhueta funcionar. Pinte tudo de uma cor só e confira se a pose se lê.
- **Fonte:** https://www.derekyu.com/makegames/pixelart.html

### 1.6 Fluxo para sprite pequeno (até 32×32)
- **O que é:** partir da mancha. Em 32 px não cabe rascunho de linha.
- **Quando usar:** em personagens de jogo, itens e inimigos.
- **Como fazer:** 1) blocos de cor lisa para cabeça, tronco e membros; 2) ajuste a silhueta; 3) uma sombra por material; 4) uma luz; 5) olhos e emblema; 6) contorno, se o estilo pedir.
- **Erro comum → detectar e corrigir:** contorno preto que come metade do sprite. Em 16 px, 1 px de contorno em cada lado ocupa 12,5% da largura.
- **Fonte:** https://www.derekyu.com/makegames/pixelart.html ; https://www.slynyrd.com/blog/2019/9/18/pixelblog-21-top-down-objects

### 1.7 Ferramentas e preparo do espaço
- **O que é:** o mínimo para trabalhar sem enganar o olho.
- **Quando usar:** ao configurar editor ou ferramenta própria.
- **Como fazer:** fundo de trabalho **cinza neutro**; uma janela a 100% sempre aberta ao lado da ampliada; suavização e pressão da caneta desligadas; modo de repetição (*tiled*) para tiles. Programas citados pelos artistas: Aseprite, Photoshop, Pixel Studio e Pyxel Edit.
- **Erro comum → detectar e corrigir:** julgar a arte só com zoom. O que parece feio a 800% pode ser certo a 100%, e o contrário também.
- **Fonte:** https://www.slynyrd.com/blog/2018/5/16/pixelblog-5-back-to-basics ; https://www.slynyrd.com/blog/2019/8/27/pixelblog-20-top-down-tiles ; https://pixelparmesan.com/anti-aliasing-fundamentals-for-pixel-artists

---

## 2. Forma e linha

### 2.1 Silhueta primeiro
- **O que é:** a peça tem de ser reconhecida só pela sombra preta.
- **Quando usar:** antes de qualquer cor e a cada pose de animação.
- **Como fazer:** 1) desenhe a massa em uma cor; 2) exagere o elemento único (chapéu, arma, cauda); 3) abra buracos entre braço e tronco e entre as pernas, com pelo menos 2 px; 4) só então acrescente detalhes e anime.
- **Erro comum → detectar e corrigir:** arma na frente do corpo, que some na silhueta. Gire a pose ou desloque a arma para fora. Compare silhuetas do elenco com `UI-ICONE-SILHUETA`.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Silhouette.gif ; o vão de 2 px é heurística do projeto

### 2.2 Retas perfeitas
- **O que é:** reta com todos os degraus iguais. Só horizontal, vertical e 45° são limpas por natureza; depois vêm 2:1, 3:1 e 4:1.
- **Quando usar:** em arquitetura, armas, interface e isométrico.
- **Como fazer:** troque o ângulo desejado pelo mais próximo da lista: 45° (1:1), 26,6° (2:1), 18,4° (3:1), 14° (4:1) e os mesmos valores na vertical.
- **Erro comum → detectar e corrigir:** degraus 3,1,4,2. Regra `LINHA-RETA-REGULAR`.
- **Fonte:** https://pixeljoint.com/forum/forum_posts.asp?TID=11299 ; https://saint11.art/img/pixel-tutorials/Fundamentals2.gif

### 2.3 Retas com ritmo irregular
- **O que é:** quando o ângulo não cabe em degraus iguais, alternam-se dois números vizinhos em padrão regular.
- **Quando usar:** em qualquer reta fora dos ângulos perfeitos.
- **Como fazer:** use só `n` e `n+1`, bem distribuídos: 2,2,3,2,2,3. O algoritmo de Bresenham já entrega esse padrão.
- **Erro comum → detectar e corrigir:** juntar os degraus longos: 2,2,2,3,3,3 parece uma curva. Espalhe os longos.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Fundamentals2.gif ; a nota sobre Bresenham é conhecimento geral, sem fonte aberta

### 2.4 Curvas
- **O que é:** a curva se faz com degraus que encolhem até o "canto" e depois crescem.
- **Quando usar:** em cabeças, músculos, folhagem e rodas.
- **Como fazer:** de uma horizontal para uma vertical: 5,3,2,1,1 e, na vertical, 1,1,2,3,5. Curvas suaves aceitam repetição: 1,1,2,3.
- **Erro comum → detectar e corrigir:** degrau que volta atrás (4,2,3,1), que cria uma quina. Regra `LINHA-CURVA-MONOTONA`.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Fundamentals2.gif ; https://androidarts.com/pixtut/pixelart.htm

### 2.5 Serrilhado se conserta no degrau
- **O que é:** *jaggies* são quebras de ritmo na linha: um degrau curto ou longo demais no lugar errado.
- **Quando usar:** ao revisar contorno, antes de qualquer AA.
- **Como fazer:** 1) percorra a linha e anote os degraus; 2) ache o que quebra a sequência; 3) mude o comprimento dele em 1 px; 4) repita até o ritmo ficar regular.
- **Erro comum → detectar e corrigir:** esconder o defeito com AA, que só borra a quina. Retire o AA e corrija a linha.
- **Fonte:** https://pixeljoint.com/forum/forum_posts.asp?TID=11299

### 2.6 Sem canto em L na linha fina
- **O que é:** em linha de 1 px, os degraus se tocam na **diagonal**. Um pixel a mais no canto faz um ponto grosso.
- **Quando usar:** em todo contorno e linha interna.
- **Como fazer:** percorra a linha; se um pixel tem vizinho horizontal e vertical na linha e os dois já se tocam na diagonal, apague-o. É o modo "pixel perfect" dos editores.
- **Erro comum → detectar e corrigir:** apagar também cantos retos de propósito, como os de uma caixa. Regra `LINHA-CANTO-L`, com exceção para ângulos de 90° longos.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Fundamentals2.gif ; https://saint11.art/img/pixel-tutorials/Outlines.gif

### 2.7 Nada com 1 px de espessura
- **O que é:** pernas, braços, espadas e cabos com pelo menos 2 px, mesmo que fique "grosso demais". Derek Yu chama de *chunky pixels*.
- **Quando usar:** em qualquer parte que se move ou precisa ser vista de longe.
- **Como fazer:** corpo da peça com 2 px ou mais; contorno por fora. Uma espada de 16 px fica bem com 2 px de lâmina mais contorno.
- **Erro comum → detectar e corrigir:** arma que some ao girar. Regra `LINHA-ESPESSURA-MINIMA`.
- **Fonte:** https://www.derekyu.com/makegames/pixelart2.html

### 2.8 Poucos grupos, com forma clara
- **O que é:** o olho lê grupos, não pixels. Grupos angulosos parecem limpos e duros; os orgânicos parecem naturais.
- **Quando usar:** ao sombrear e ao texturizar.
- **Como fazer:** 1) comece por grupos grandes; 2) quebre só onde há informação; 3) repita 2 ou 3 formas de grupo na mesma superfície; 4) na animação, mova o grupo inteiro em vez de refazê-lo.
- **Erro comum → detectar e corrigir:** superfície salpicada. Regra `CLUSTER-TAMANHO`; junte os grupos menores.
- **Fonte:** https://www.slynyrd.com/blog/2018/5/16/pixelblog-5-back-to-basics ; https://saint11.art/img/pixel-tutorials/Fundamentals.gif

### 2.9 Pixels órfãos
- **O que é:** pixel sozinho, sem vizinho da mesma cor.
- **Quando usar:** só como AA, brilho especular ou detalhe pequeno e indispensável, como olho e estrela.
- **Como fazer:** una o órfão ao grupo mais próximo ou apague-o. Em textura, use pares ou trios.
- **Erro comum → detectar e corrigir:** "textura" feita de pontos soltos. Regra `CLUSTER-ORFAOS`.
- **Fonte:** https://pixeljoint.com/forum/forum_posts.asp?TID=11299 ; https://saint11.art/img/pixel-tutorials/Fundamentals.gif

### 2.10 Quadrados acidentais
- **O que é:** blocos 2×2 ou 3×3 perfeitos que parecem um pixel gigante.
- **Quando usar:** como checagem depois de sombrear ou de ampliar uma arte.
- **Como fazer:** tire um canto, estique um lado ou desloque a linha de baixo em 1 px, como tijolos.
- **Erro comum → detectar e corrigir:** olhos 2×2 são aceitáveis; sombra 2×2 repetida, não. Regra `CLUSTER-QUADRADO`.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Fundamentals2.gif ; https://saint11.art/img/pixel-tutorials/Resizing.gif

---

## 3. Suavização

### 3.1 AA manual
- **O que é:** um tom intermediário posto à mão na junção dos degraus, para representar a fração da célula que a linha cobriria.
- **Quando usar:** em curvas e retas de degrau longo, **dentro** do sprite, a partir de uns 32 px.
- **Como fazer:**
  1. ache a junção entre dois degraus;
  2. ponha o AA encostado na ponta, sobre a parte externa da quina;
  3. **degrau longo, AA longo:** com um tom, cubra perto de metade do degrau (6 px → 3 px); degrau de 1 px não leva AA;
  4. escolha o tom pelo **brilho**: célula 50% coberta pede 50% do caminho entre as duas cores; 25% coberta pede 25%;
  5. use cor que já existe na paleta; o matiz importa pouco.
- **Erro comum → detectar e corrigir:** 1) AA demais, que borra; 2) AA de 1 px em degrau de 8, que só cega a ponta; 3) AA que termina junto com o degrau, que engrossa a linha. Regras `AA-COMPRIMENTO`, `AA-VALOR` e `AA-ALINHADO`.
- **Fonte:** https://pixelparmesan.com/anti-aliasing-fundamentals-for-pixel-artists ; https://pixeljoint.com/forum/forum_posts.asp?TID=11299

### 3.2 AA com dois tons
- **O que é:** dois tons em sequência no mesmo degrau, para transições longas.
- **Quando usar:** em degraus de 8 px ou mais, em arte grande.
- **Como fazer:** o tom mais parecido com a linha ocupa **mais** pixels; o mais fraco ocupa menos. Em degrau de 9 px: 4 px do forte e 2 px do fraco (exemplo do projeto).
- **Erro comum → detectar e corrigir:** inverter as medidas, o que afina a linha. Compare a 100% com e sem AA.
- **Fonte:** https://pixelparmesan.com/anti-aliasing-fundamentals-for-pixel-artists

### 3.3 Borda externa sem AA
- **O que é:** o sprite de jogo passa por fundos diferentes. AA para fora só serve a um fundo.
- **Quando usar:** esta regra vale para todo sprite e ícone.
- **Como fazer:** leve o AA para dentro do contorno. Só aceite AA externo em arte de fundo conhecido e fixo.
- **Erro comum → detectar e corrigir:** franja clara no cenário escuro. Regra `AA-EXTERNO`.
- **Fonte:** https://www.derekyu.com/makegames/pixelart.html ; https://pixeljoint.com/forum/forum_posts.asp?TID=11299

### 3.4 Quando não usar AA
- **O que é:** situações em que ele vira ruído.
- **Quando usar:** em sprites de 16 px, em estilo 1-bit ou 8-bit e em animação com muitos quadros.
- **Como fazer:** corrija os degraus e deixe a borda dura. Alternativa sem cor nova: **interrompa** a linha interna em alguns pontos, para ela parecer mais leve.
- **Erro comum → detectar e corrigir:** olho e boca borrados. Retire o AA do rosto primeiro.
- **Fonte:** https://pixelparmesan.com/anti-aliasing-fundamentals-for-pixel-artists

### 3.5 Animação subpixel
- **O que é:** sugerir um movimento menor que 1 px mudando **tons**, e não posições. É o AA aplicado ao tempo.
- **Quando usar:** em respiração, cabelo, tecido e rosto, quando 1 px já é movimento demais. A fonte cita sprites de 16 px como bom caso.
- **Como fazer:** 1) mantenha a silhueta quase parada; 2) mova a luz, não a forma; 3) mova o miolo um quadro antes ou depois da borda; 4) divida o deslocamento de 1 px em vários quadros por troca gradual de tom (o exemplo da fonte usa 5); 5) deslize 1 px extra ao longo de uma linha.
- **Erro comum → detectar e corrigir:** tons demais, que borram. Use só cores da rampa. Pixels que piscam em área parada reprovam em `ANIM-AREA-PARADA`.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Subpixel.gif ; https://pixelparmesan.com/anti-aliasing-fundamentals-for-pixel-artists

---

## 4. Dithering

### 4.1 Padrões prontos
- **O que é:** matrizes que dizem, para cada posição, a partir de que valor o pixel troca de cor. São as matrizes de Bayer.
- **Quando usar:** sempre que o dithering for calculado por programa.
- **Como fazer:** `t = (B[y mod n][x mod n] + 0,5) / n²`; se o valor do pixel, de 0 a 1 entre as duas cores, for maior que `t`, use a clara.

```
2×2:  0 2      4×4:  0  8  2 10
      3 1           12  4 14  6
                     3 11  1  9
                    15  7 13  5

8×8:   0 32  8 40  2 34 10 42
      48 16 56 24 50 18 58 26
      12 44  4 36 14 46  6 38
      60 28 52 20 62 30 54 22
       3 35 11 43  1 33  9 41
      51 19 59 27 49 17 57 25
      15 47  7 39 13 45  5 37
      63 31 55 23 61 29 53 21
```

  Para manter cara de feito à mão, use poucos níveis: 25%, 50% e 75%.
- **Erro comum → detectar e corrigir:** ruído aleatório ou difusão de erro. Ficam sujos parados e tremem em movimento. Troque pelo padrão ordenado.
- **Fonte:** https://en.wikipedia.org/wiki/Ordered_dithering (matrizes conferidas por script) ; o centro de faixa `+ 0,5` é conhecimento geral, sem fonte aberta

### 4.2 Dithering de preenchimento
- **O que é:** um xadrez de 50% cobre uma área inteira e faz o papel de uma terceira cor.
- **Quando usar:** em 1-bit e em paletas de 3 ou 4 cores.
- **Como fazer:** escolha duas cores de brilho próximo; preencha com 50%; deixe a borda da área em cor sólida, para ela não se desmanchar.
- **Erro comum → detectar e corrigir:** cobrir perto de metade do sprite. Nesse ponto, vale mais acrescentar uma cor. Regra `DITHER-AREA`.
- **Fonte:** https://pixelparmesan.com/blog/dithering-for-pixel-artists ; https://pixeljoint.com/forum/forum_posts.asp?TID=11299

### 4.3 Dithering de transição
- **O que é:** o padrão ocupa só a fronteira entre duas faixas de cor.
- **Quando usar:** em céus, água, névoa e esferas grandes.
- **Como fazer:** 1) entre a cor A e a B, use linhas com 25%, 50% e 75%; 2) quanto maior o contraste, mais fileiras; 3) prefira **acrescentar cores intermediárias e repetir poucos padrões** a inventar muitos padrões com duas cores; 4) varie a altura das fileiras; 5) bordas a 45° sofrem menos.
- **Erro comum → detectar e corrigir:** contraste alto demais, com o xadrez virando textura. Regra `DITHER-CONTRASTE`.
- **Fonte:** https://pixelparmesan.com/blog/dithering-for-pixel-artists

### 4.4 Dithering estilizado
- **O que é:** padrão com forma própria: linhas alternadas, losangos, tracinhos ou folhas.
- **Quando usar:** quando a textura do material pede, como pano grosso, grama ou pedra porosa.
- **Como fazer:** desenhe um módulo pequeno, de 4×4 a 8×8, que se repita sem emenda; aplique só na transição.
- **Erro comum → detectar e corrigir:** pontos sorteados. Aleatório parece defeito. Desenhe o módulo.
- **Fonte:** https://pixeljoint.com/forum/forum_posts.asp?TID=11299

### 4.5 Quando não usar dithering
- **O que é:** o caso mais comum. A maioria dos sprites é pequena demais para ele, sobretudo quando se movem.
- **Quando usar:** evite em sprites de até 32 px, rosto, pele, metal polido e tudo que anima quadro a quadro.
- **Como fazer:** troque por faixa lisa com um tom a mais. Exceção: nuvens e céus grandes aguentam bastante.
- **Erro comum → detectar e corrigir:** 25% com um pixel solto por janela parece sujeira, porque são órfãos em fila. Regra `DITHER-SPRITE-PEQUENO`.
- **Fonte:** https://pixelparmesan.com/blog/dithering-for-pixel-artists ; https://pixeljoint.com/forum/forum_posts.asp?TID=11299

---

## 5. Defeitos de sombreado

### 5.1 Banding por abraço
- **O que é:** *banding* é quando fileiras de cores vizinhas terminam no mesmo ponto e a grade aparece. No abraço, a faixa acompanha o contorno por dentro, com o mesmo comprimento.
- **Quando usar:** procure em todo sombreado junto à borda.
- **Como fazer (evitar):** faça a sombra encostar no contorno em alguns trechos e se afastar em outros.
- **Erro comum → detectar e corrigir:** contorno que parece ter 2 px. Regra `BANDING-ABRACO`; desloque um dos extremos.
- **Fonte:** https://pixeljoint.com/forum/forum_posts.asp?TID=11299

### 5.2 Banding em escada e pixel gordo
- **O que é:** as fronteiras de duas ou mais faixas sobem os degraus nas mesmas colunas e formam blocos.
- **Quando usar:** procure em esferas, braços e capas.
- **Como fazer (evitar):** **desencontre** os degraus das faixas vizinhas, como as juntas de uma parede de tijolos.
- **Erro comum → detectar e corrigir:** quadrados 2×2 em fila ao longo da sombra. Regra `BANDING-ESCADA`.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Alignment.png ; https://pixeljoint.com/forum/forum_posts.asp?TID=11299

### 5.3 Banding que pula um pixel
- **O que é:** há uma fileira de outra cor no meio, mas os extremos continuam alinhados e o olho lê faixa do mesmo jeito.
- **Quando usar:** confira depois de "consertar" um abraço.
- **Como fazer (evitar):** mude o comprimento de uma das fileiras, não só a distância.
- **Erro comum → detectar e corrigir:** achar que afastar 1 px resolve. Regra `BANDING-PULA-UM`.
- **Fonte:** https://pixeljoint.com/forum/forum_posts.asp?TID=11299

### 5.4 Banding a 45°
- **O que é:** diagonais de 1 px, de cores vizinhas, coladas e do mesmo tamanho.
- **Quando usar:** procure em lâminas, telhados e dobras de tecido.
- **Como fazer (evitar):** varie a largura: uma faixa de 1 px, outra de 3 px; ou comece uma delas mais adiante.
- **Erro comum → detectar e corrigir:** lâmina que parece escada. Regra `BANDING-45`.
- **Fonte:** https://pixeljoint.com/forum/forum_posts.asp?TID=11299

### 5.5 Comprimir as faixas na virada da sombra
- **O que é:** em vez de faixas de largura igual, as intermediárias ficam estreitas perto da virada da sombra, e as áreas de luz e de sombra ficam largas.
- **Quando usar:** em volumes redondos com 4 ou mais tons.
- **Como fazer:** numa esfera de 32 px: luz 12, meio-tom 4, virada 3, sombra 13 (exemplo do projeto). Outra saída é quebrar a fronteira em grupos irregulares, que servem também de textura.
- **Erro comum → detectar e corrigir:** arco-íris de faixas iguais, com cara de degradê automático. Meça as larguras: se todas diferem menos de 1 px, redistribua.
- **Fonte:** https://androidarts.com/pixtut/pixelart.htm ; https://saint11.art/img/pixel-tutorials/Shading.gif

### 5.6 Pillow shading (sombra em almofada)
- **O que é:** anéis que escurecem da borda para dentro ou de dentro para a borda, seguindo o contorno, sem fonte de luz.
- **Quando usar:** nunca. Luz frontal é legítima, mas segue os **volumes**, não o contorno.
- **Como fazer (evitar):** decida a direção da luz e desloque a área clara para esse lado; no lado oposto, sombra com luz rebatida.
- **Erro comum → detectar e corrigir:** sprite "inflado". Regra `LUZ-PILLOW`, que compara o brilho com a distância à borda e com a direção da luz.
- **Fonte:** https://pixeljoint.com/forum/forum_posts.asp?TID=11299 ; https://www.derekyu.com/makegames/pixelart2.html

---

## 6. Contorno

### 6.1 Contorno preto contínuo
- **O que é:** linha escura e fechada em volta de toda a peça.
- **Quando usar:** em cenários coloridos ou imprevisíveis, estilo 8-bit, desenho animado e quando a animação precisa ser rápida de produzir.
- **Como fazer:** 1 px, sem canto em L, cor quase preta tirada da paleta. Reserve 2 px do quadro para ele em cada eixo.
- **Erro comum → detectar e corrigir:** linhas pretas também em todas as divisões internas, que achatam e sujam. Por dentro, use o tom escuro do material.
- **Fonte:** https://pixelparmesan.com/anti-aliasing-fundamentals-for-pixel-artists ; https://androidarts.com/pixtut/pixelart.htm ; https://saint11.art/img/pixel-tutorials/Outlines.gif

### 6.2 Contorno colorido
- **O que é:** cada trecho usa uma versão bem escura da cor que contorna.
- **Quando usar:** em RPG e plataforma de 16-bit em diante, com fundo de contraste médio.
- **Como fazer:** pegue o tom de sombra funda do material e desça um passo; troque o preto trecho a trecho. Verde-escuro na capa, vinho na pele.
- **Erro comum → detectar e corrigir:** contorno claro demais, que some no cenário. Exija L do contorno ao menos 0,15 abaixo do tom médio (heurística do projeto).
- **Fonte:** https://saint11.art/img/pixel-tutorials/Outlines.gif

### 6.3 Contorno seletivo (sel-out)
- **O que é:** o contorno clareia ou some onde a luz bate e escurece na sombra.
- **Quando usar:** em sprites a partir de uns 24 px, com luz bem definida.
- **Como fazer:** 1) comece com contorno escuro; 2) no lado da luz, troque pelo tom médio do material ou apague; 3) no lado da sombra, mantenha; 4) embaixo, junto ao chão, remova.
- **Erro comum → detectar e corrigir:** quebrar a linha com pixels misturados ao **fundo**. Isso só funciona em fundo conhecido; em cenário variado, a borda fica roída. Clareie pela luz, não pelo fundo.
- **Fonte:** https://pixeljoint.com/forum/forum_posts.asp?TID=11299 ; https://androidarts.com/pixtut/pixelart.htm

### 6.4 Sem contorno
- **O que é:** as formas se separam só por cor e brilho.
- **Quando usar:** em sprites muito pequenos, cenários, estilo pictórico e fundos controlados.
- **Como fazer:** garanta diferença de L ≥ 0,12 entre a peça e o fundo e entre partes vizinhas (heurística do projeto). Economiza 2 px por eixo.
- **Erro comum → detectar e corrigir:** personagem que some em algum cenário do jogo. Teste contra **todos** os fundos (`COR-TESTE-CINZA`). Com paleta muito limitada, o contorno volta a ser necessário.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Outlines.gif ; https://www.slynyrd.com/blog/2025/11/28/pixelblog-59-tiny-sci-fi-pixels

### 6.5 Linhas internas: subtrair, perder e somar
- **O que é:** três formas de separar partes sem riscar tudo: linha escura (subtrai), linha que some (perdida) e linha clara (soma).
- **Quando usar:** entre braço e tronco, entre placas de armadura e em dedos.
- **Como fazer:** linha escura só na oclusão; linha perdida onde os tons já separam; linha clara na quina iluminada. Evite pôr contorno em volta de outro contorno.
- **Erro comum → detectar e corrigir:** "vitral": tudo cercado de preto. Se mais de 20% dos pixels internos são da cor de contorno, troque parte deles (heurística do projeto).
- **Fonte:** https://androidarts.com/pixtut/pixelart.htm

### 6.6 Contato com o chão
- **O que é:** a linha de baixo do sprite, onde ele pisa.
- **Quando usar:** em personagem, árvore, pedra e móvel.
- **Como fazer:** sem linha preta na base; ponha sombra de contato no chão, 1 tom abaixo da cor do piso.
- **Erro comum → detectar e corrigir:** objeto que flutua. Regra `LUZ-CONTATO-SOLO`.
- **Fonte:** https://androidarts.com/pixtut/pixelart.htm ; https://pixelparmesan.com/blog/fundamentals-of-isometric-pixel-art

---

## 7. Materiais

### 7.1 Método geral de textura
- **O que é:** sugerir o material com poucos grupos repetidos, sem desenhar cada fio ou grão.
- **Quando usar:** antes de qualquer material desta seção.
- **Como fazer:** 1) sombreie o volume liso; 2) escolha 2 ou 3 grupos típicos do material; 3) espalhe-os mais densos na virada da sombra; 4) deixe áreas vazias; 5) afaste e veja se ainda se lê o volume.
- **Erro comum → detectar e corrigir:** textura uniforme em tudo, que apaga o volume. Retire a textura da área mais clara e da mais escura.
- **Fonte:** https://www.slynyrd.com/blog/2018/2/15/pixelblog-2-texture

### 7.2 Metal
- **O que é:** superfície que reflete o ambiente: muitas faixas claras e escuras, com contraste alto.
- **Quando usar:** em armas, armaduras, canos e máquinas.
- **Como fazer:** 1) forma lisa; 2) luz de base; 3) sombra de base; 4) contraluz e brilho; 5) faixas de reflexo. As luzes são mais frias e menos saturadas; os escuros, mais quentes e saturados. Rampa longa, de 5 a 7 tons. Na animação, a peça rígida se move inteira.
- **Erro comum → detectar e corrigir:** metal cinza com uma sombra só, que parece plástico. Acrescente ao menos uma faixa escura **entre** duas claras.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Metal.gif ; https://androidarts.com/pixtut/pixelart.htm ; o número de tons é heurística do projeto

### 7.3 Tecido
- **O que é:** superfície fosca que dobra. Transições suaves e nenhum brilho duro.
- **Quando usar:** em capa, roupa, bandeira e cortina.
- **Como fazer:** poucas dobras; elas **irradiam** do ponto de compressão (cotovelo, cinto) e ficam **paralelas** sob tensão. Menos detalhe na sombra. No vento, a onda é um seno que caminha do ponto preso para a ponta livre, com atraso.
- **Erro comum → detectar e corrigir:** dobras paralelas e iguais no pano solto. Varie o comprimento e junte duas no ponto de apoio.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Fabric.gif

### 7.4 Madeira
- **O que é:** tábua, tronco ou cabo, com veios e quinas gastas.
- **Quando usar:** em móveis, casas, árvores e cabos de ferramenta.
- **Como fazer:** **tábua:** chanfre grande primeiro (quina clara em cima, escura embaixo), veios depois, mais contraste nos encontros. **Tronco:** cor média, casca como escamas, cada uma com luz própria **e** o tronco inteiro com luz de cilindro. **Corte:** anéis. Sombra com matiz deslocado e transições lentas.
- **Erro comum → detectar e corrigir:** veios em linhas retas paralelas de ponta a ponta. Interrompa-os e una dois de vez em quando.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Wood.gif

### 7.5 Pedra
- **O que é:** três famílias com leituras diferentes: **sedimentar** (camadas, brilho suave), **metamórfica** (blocos grandes, brilho forte) e **ígnea** (arredondada, porosa).
- **Quando usar:** em chão, muralhas, penhascos e golens.
- **Como fazer:** 1) silhueta; 2) sombras em planos; 3) camadas ou fendas; 4) luz nas quinas de cima; 5) contraluz e redução do ruído; 6) farelos na base. Pedra pequena se faz em blocos; pedra grande e angulosa, pelo contorno. Use matizes do solo do lugar.
- **Erro comum → detectar e corrigir:** batata cinza: contorno redondo com sombra em anel. Corte planos retos e dê um tom a cada um.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Rock.gif ; https://www.slynyrd.com/blog/2019/1/22/pixelblog-13-rocks ; https://www.slynyrd.com/blog/2019/9/18/pixelblog-21-top-down-objects

### 7.6 Pele
- **O que é:** superfície quente e pouco brilhante.
- **Quando usar:** em rosto, mãos e corpo.
- **Como fazer:** sombra em **roxo quente acinzentado**, médio **alaranjado** e luz **amarelada**. Exemplo da Endesga 32: `733e39 → b86f50 → e4a672 → ead4aa`. De 3 a 4 tons bastam. Para pele escura, desça a rampa inteira e mantenha o brilho contrastado (conhecimento geral, sem fonte aberta).
- **Erro comum → detectar e corrigir:** sombra marrom-acinzentada sem matiz, com cara de doente. Gire a sombra na direção do vermelho-arroxeado.
- **Fonte:** https://androidarts.com/pixtut/pixelart.htm ; https://lospec.com/palette-list/endesga-32.json

### 7.7 Cabelo
- **O que é:** massa com direção, não fios.
- **Quando usar:** em personagens e retratos.
- **Como fazer:** 1) imagine linhas de fluxo que nascem do redemoinho, perto do alto da nuca; 2) preencha a massa com uma cor; 3) recorte as mechas principais (3 a 6 em sprite pequeno); 4) sombra na raiz e sob as mechas; 5) brilho por último, em faixa que atravessa as mechas.
- **Erro comum → detectar e corrigir:** riscos de 1 px imitando fios. Junte-os em mechas de 2 px ou mais.
- **Fonte:** https://www.slynyrd.com/blog/2020/7/28/pixelblog-29-anime-faces-and-hair ; a quantidade de mechas é heurística do projeto

### 7.8 Vidro
- **O que é:** o vidro é visto pelas bordas e pelos reflexos; o meio mostra o que está atrás.
- **Quando usar:** em frascos, janelas, visores e lâmpadas.
- **Como fazer:** 1) borda de 1 px um pouco mais clara ou mais escura que o fundo; 2) um brilho branco curto junto à borda do lado da luz; 3) um segundo brilho fraco no lado oposto; 4) o conteúdo líquido com linha de superfície clara; 5) em janela, uma ou duas faixas diagonais. Sem semitransparência: desenhe o fundo já tingido.
- **Erro comum → detectar e corrigir:** azul-claro chapado. Se não há brilho duro nem borda, não se lê como vidro.
- **Fonte:** (conhecimento geral, sem fonte aberta)

### 7.9 Gelo e gema
- **O que é:** materiais translúcidos com facetas. A luz entra por um lado e acende o lado oposto.
- **Quando usar:** em cristais, itens raros e cenários de gelo.
- **Como fazer:** **gema:** ponto de brilho, reflexo do brilho, luz, médio, sombra, **refração clara dentro da sombra** e sombra funda; cada faceta tem um tom só e acende inteira. **Gelo:** rampa com luz da neve, sombra da neve, brilho do gelo, base, sombra e fundo; a neve só se acumula em superfícies horizontais.
- **Erro comum → detectar e corrigir:** degradê dentro da faceta. Faceta plana leva cor lisa.
- **Fonte:** https://saint11.art/img/pixel-tutorials/gems.gif ; https://saint11.art/img/pixel-tutorials/Ice.gif

---

## 8. Estilos

### 8.1 1-bit
- **O que é:** só duas cores.
- **Quando usar:** em jogo minimalista, ícone e protótipo.
- **Como fazer:** poucos blocos sólidos de sombra; dithering só para sombra suave; contorno branco ou preto conforme o fundo; cada ícone com **um** traço reconhecível; animação fluida, porque o movimento compensa a falta de tons.
- **Erro comum → detectar e corrigir:** pixel solto grudado em uma linha, que a deforma. Revise as linhas a 100%.
- **Fonte:** https://saint11.art/img/pixel-tutorials/1-bit.gif

### 8.2 8-bit (NES)
- **O que é:** tela de 256×240, sprites com 3 cores mais transparência e cenário com 3 cores mais o fundo por bloco de 16×16.
- **Quando usar:** quando o pedido é "retrô de verdade".
- **Como fazer:** paleta do NES, uma cor escura para contorno e olhos, uma média e uma clara; formas grandes; tiles de 8×8 agrupados em 16×16. É possível usar só a paleta e ignorar os limites, como faz Slynyrd, desde que se assuma a escolha. Nesse caso o contorno ajuda a separar o sprite do fundo.
- **Erro comum → detectar e corrigir:** 6 cores em um sprite "de NES". Regra `COR-CONSOLE-NES`.
- **Fonte:** https://en.wikipedia.org/wiki/List_of_video_game_console_palettes ; https://www.slynyrd.com/blog/2018/5/16/pixelblog-5-back-to-basics ; https://www.slynyrd.com/blog/2025/11/28/pixelblog-59-tiny-sci-fi-pixels

### 8.3 16-bit (Super Nintendo e Mega Drive)
- **O que é:** sprites com até 15 cores, contorno colorido, mudança de matiz e fundos em camadas.
- **Quando usar:** em RPG, plataforma e luta com visual clássico.
- **Como fazer:** tiles de 16×16, personagem de 16×32 a 48 px, de 3 a 4 tons por material, contorno seletivo e parallax. No Mega Drive, a tela inteira tem 61 cores; no Super Nintendo, 256.
- **Erro comum → detectar e corrigir:** 30 cores por sprite. Volte a 15 e compartilhe a sombra.
- **Fonte:** https://en.wikipedia.org/wiki/List_of_video_game_console_palettes ; https://www.slynyrd.com/blog/2021/11/30/pixelblog-35-top-down-interiors ; a receita visual é conhecimento geral, sem fonte aberta

### 8.4 Hi-bit
- **O que é:** pixel art atual, sem limites de aparelho: animação com muitos quadros, luz dinâmica, partículas e telas largas, com a grade ainda respeitada.
- **Quando usar:** em jogo independente moderno. É o alvo mais próximo da referência do projeto.
- **Como fazer:** resolução base de 320×180 a 640×360; paleta de 32 a 64 cores; mapa de normais ou luz em faixas; tudo desenhado na resolução base antes de ampliar.
- **Erro comum → detectar e corrigir:** partículas e textos em alta resolução por cima da arte. Regra `ESCALA-DENSIDADE`.
- **Fonte:** (conhecimento geral, sem fonte aberta)

### 8.5 HD-2D
- **O que é:** sprites 2D em um cenário 3D completo, com luz pontual que projeta sombra, foco seletivo, brilho difuso, névoa e partículas. Ficou conhecido com *Octopath Traveler* (2018).
- **Quando usar:** quando há motor 3D e equipe para fazer cenário tridimensional.
- **Como fazer:** personagem como placa que encara a câmera; texturas do cenário em pixel art; luzes reais; efeito maquete (*tilt-shift*).
- **Erro comum → detectar e corrigir:** desfoque sobre o personagem principal, que destrói os pixels. Mantenha a figura em foco e sem filtro.
- **Fonte:** https://en.wikipedia.org/wiki/HD-2D ; o cuidado com o foco é heurística do projeto

### 8.6 Minúsculo (8×8)
- **O que é:** personagens de cerca de 8 px de altura e tiles de 8×8. A falta de detalhe convida a imaginação.
- **Quando usar:** em jam de jogos, estratégia com muitas unidades e protótipo rápido.
- **Como fazer:** um elemento forte por personagem, como o cabelo vermelho; mover 1 ou 2 px já é uma pose; ciclo de corrida com 4 a 6 quadros; sombra em camada própria.
- **Erro comum → detectar e corrigir:** tentar rosto completo. Um ou dois pixels de olho bastam.
- **Fonte:** https://www.slynyrd.com/blog/2023/11/26/pixelblog-47-tiny-pixels ; https://www.slynyrd.com/blog/2025/11/28/pixelblog-59-tiny-sci-fi-pixels

---

## Fontes

Abertas e usadas neste arquivo:

- Pixel Joint (tutorial de cure): https://pixeljoint.com/forum/forum_posts.asp?TID=11299
- Pixel Parmesan: https://pixelparmesan.com/anti-aliasing-fundamentals-for-pixel-artists ; https://pixelparmesan.com/blog/dithering-for-pixel-artists ; https://pixelparmesan.com/blog/choosing-the-right-resolution-for-your-pixel-art ; https://pixelparmesan.com/blog/fundamentals-of-isometric-pixel-art
- Derek Yu: https://www.derekyu.com/makegames/pixelart.html ; https://www.derekyu.com/makegames/pixelart2.html
- Arne: https://androidarts.com/pixtut/pixelart.htm
- Slynyrd: https://www.slynyrd.com/blog/2018/2/15/pixelblog-2-texture ; https://www.slynyrd.com/blog/2018/5/16/pixelblog-5-back-to-basics ; https://www.slynyrd.com/blog/2019/1/22/pixelblog-13-rocks ; https://www.slynyrd.com/blog/2019/8/27/pixelblog-20-top-down-tiles ; https://www.slynyrd.com/blog/2019/9/18/pixelblog-21-top-down-objects ; https://www.slynyrd.com/blog/2019/12/21/pixelblog-24-items ; https://www.slynyrd.com/blog/2020/7/28/pixelblog-29-anime-faces-and-hair ; https://www.slynyrd.com/blog/2021/11/30/pixelblog-35-top-down-interiors ; https://www.slynyrd.com/blog/2023/11/26/pixelblog-47-tiny-pixels ; https://www.slynyrd.com/blog/2025/11/28/pixelblog-59-tiny-sci-fi-pixels ; https://www.slynyrd.com/blog/2026/5/27/pixelblog-62-landscape-backgrounds
- saint11 (imagens lidas; índice em https://saint11.art/blog/pixel-art-tutorials/): Fundamentals.gif, Fundamentals2.gif, Silhouette.gif, Outlines.gif, Shading.gif, Alignment.png, Subpixel.gif, Resizing.gif, Metal.gif, Fabric.gif, Wood.gif, Rock.gif, gems.gif, Ice.gif e 1-bit.gif, todas em `https://saint11.art/img/pixel-tutorials/`
- Wikipédia: https://en.wikipedia.org/wiki/Ordered_dithering ; https://en.wikipedia.org/wiki/List_of_video_game_console_palettes ; https://en.wikipedia.org/wiki/HD-2D
- Paleta Endesga 32: https://lospec.com/palette-list/endesga-32.json

## O que ficou de fora

- **MortMort e AdamCYounis:** publicam sobretudo em vídeo; nenhum vídeo foi assistido.
- **Mark Ferrari sobre dithering:** só há relato indireto, no texto do Pixel Parmesan. A palestra dele não foi vista.
- **Catálogo do Lospec** (586 tutoriais): a página do índice foi baixada, mas os tutoriais não foram lidos um a um.
- **Vidro, hi-bit e parte da receita 16-bit** vêm de conhecimento geral. Falta fonte aberta.
- **Couro, plástico, pelo e escamas** não têm seção própria.
- **Curso Les Forges** (https://opengameart.org/content/les-forges-pixel-art-course): só a introdução foi lida.
- **Limites marcados como heurística** ainda não foram testados com um conjunto de sprites.
