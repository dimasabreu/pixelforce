# 09. Captura de movimento, rotoscopia e 3D para pixel

Para quem: IA que opera a ferramenta e o desenvolvedor do jogo. Objetivo: usar movimento humano real como base e entregar poses de pixel art, não vídeo encolhido.

**O caminho em uma linha:** gravar → limpar → resolver o esqueleto → redirecionar para o personagem → extrair o ciclo → reduzir a poses-chave → exagerar e retimar → encaixar na grade → limpar à mão.

As cinco primeiras etapas são iguais às de cinema e de jogos 3D. As quatro últimas são o que falta quando mocap em pixel art fica ruim.

## Como se captura

### Óptico com marcadores passivos
- **O que é:** o ator veste bolinhas que refletem luz; câmeras em volta triangulam cada ponto em 3D. É o padrão de cinema e de jogos de grande orçamento.
- **Quando usar:** quando se precisa de precisão e de vários atores, e há estúdio.
- **Números:** de 2 a 48 câmeras em sistemas típicos, cerca de 120 a 160 quadros por segundo; roupa de corpo inteiro com 41 marcadores no conjunto Baseline da OptiTrack.
- **Erro comum:** esconder marcador com o próprio corpo. O ponto some e a trajetória fica com buraco.
- **Fonte:** [Motion capture, Wikipedia](https://en.wikipedia.org/wiki/Motion_capture), [OptiTrack Baseline 41](https://docs.optitrack.com/markersets/full-body/baseline-41).

### Óptico com marcadores ativos
- **O que é:** cada marcador é um LED que emite a própria luz e pode ser identificado.
- **Quando usar:** ambientes com luz difícil ou quando a troca de identidade entre marcadores atrapalha.
- **Erro comum:** achar que o LED resolve a oclusão. Se a câmera não vê, o ponto some do mesmo jeito.
- **Fonte:** [Motion capture, Wikipedia](https://en.wikipedia.org/wiki/Motion_capture).

### Inercial (sensores no corpo)
- **O que é:** sensores com giroscópio, acelerômetro e magnetômetro presos aos membros medem rotação; um modelo do corpo reconstrói a pose.
- **Quando usar:** gravar fora de estúdio, em espaço grande, sem câmeras. O banco 100STYLE foi gravado assim, com um traje Xsens.
- **Erro comum:** confiar na posição no mundo. A rotação é boa; a posição global deriva com o tempo. Use as rotações e refaça o deslocamento a partir do pé de apoio.
- **Fonte:** [Motion capture, Wikipedia](https://en.wikipedia.org/wiki/Motion_capture), [100STYLE](https://www.ianxmason.com/100style/); a deriva e a correção pelo pé: `(conhecimento geral, sem fonte aberta)`.

### Sem marcador (vídeo e visão computacional)
- **O que é:** um programa encontra as juntas direto na imagem.
- **Quando usar:** protótipo e pixel art. A grade é tão grossa que o erro costuma caber em 1 px.
- **Como fazer:** câmera parada, corpo inteiro no quadro, roupa justa e contrastante, perfil exato para andar e correr. Um personagem de cada vez.
- **Erro comum:** membros cruzados ou encostados no tronco: o programa troca esquerda por direita.
- **Fonte:** [Motion capture, Wikipedia](https://en.wikipedia.org/wiki/Motion_capture); dicas de gravação: `(conhecimento geral, sem fonte aberta)`.

### Cinema e jogos: o que muda
- **Cinema:** captura também rosto e dedos, junto com a câmera virtual e os objetos de cena. Quando inclui expressão facial, recebe o nome de performance capture. O resultado é uma tomada fechada, polida quadro a quadro.
- **Jogos:** o alvo são clipes curtos e repetíveis (andar, correr, atacar) que precisam ligar uns nos outros e responder ao botão.
- **Para nós:** interessa o lado dos jogos. Clipe curto, em loop, com começo e fim compatíveis com o idle.
- **Fonte:** [Motion capture, Wikipedia](https://en.wikipedia.org/wiki/Motion_capture), [Motion Graphs](https://research.cs.wisc.edu/graphics/Gallery/kovar.vol/MoGraphs/) (ligar trechos por poses parecidas); a comparação de polimento: `(conhecimento geral, sem fonte aberta)`.

## Do palco ao arquivo

### Limpeza de lacunas e ruído
- **O que é:** consertar buracos e tremor antes de mexer no esqueleto.
- **Como fazer:**
  1. Lacuna de 1 a 3 quadros: linha reta entre os pontos.
  2. Lacuna de até 10 a 15 quadros: curva suave (spline).
  3. Lacuna maior: reconstrua a partir dos outros marcadores do mesmo osso rígido, ou regrave.
  4. Tremor: filtro passa-baixa Butterworth entre 6 e 12 Hz.
- **Erro comum:** filtrar demais. O movimento passa a flutuar e o contato do pé perde a batida. Filtre menos nos pés e nas mãos.
- **Fonte:** [guia de limpeza, MoCap Online](https://mocaponline.com/blogs/mocap-news/motion-capture-cleanup-guide).

### Solução do esqueleto
- **O que é:** transformar nuvem de pontos em rotações de juntas.
- **Como fazer:** defina um esqueleto com ossos de comprimento fixo medido no ator; para cada quadro, ache as rotações que melhor explicam os marcadores. A pose em T no início serve de referência.
- **Saída esperada:** posição e rotação da bacia, mais rotação das demais juntas. É esse formato que o BVH guarda.
- **Erro comum:** esqueleto com proporção errada. O joelho dobra quando deveria estar reto.
- **Fonte:** formato em [BVH, Univ. de Wisconsin](https://research.cs.wisc.edu/graphics/Courses/cs-838-1999/Jeff/BVH.html); processo: `(conhecimento geral, sem fonte aberta)`.

### Redirecionamento para outro corpo
- **O que é:** passar o movimento do ator para um personagem de proporções diferentes.
- **Como fazer:**
  1. Copie **orientação global** de cada osso, não a posição da mão ou do pé.
  2. Mantenha o comprimento dos ossos do personagem.
  3. Multiplique o deslocamento da bacia pela razão entre as pernas (perna do personagem ÷ perna do ator).
  4. Corrija os pés no chão no fim.
- **Em chibi (cabeça grande, perna curta):** a passada encolhe com a perna. Aumente a frequência ou exagere o joelho, senão ele patina.
- **Erro comum:** copiar posições absolutas: braço atravessa o corpo e pé afunda.
- **Fonte:** [Animated Drawings](https://ar5iv.labs.arxiv.org/html/2303.12741) (orientação global e escala da raiz), [Motion capture, Wikipedia](https://en.wikipedia.org/wiki/Motion_capture) (proporção diferente gera defeito); a nota sobre chibi: `(conhecimento geral, sem fonte aberta)`.

### Pé deslizante
- **O que é:** o pé que deveria estar parado escorrega. É o defeito mais visível de mocap.
- **Como fazer:**
  1. Detecte apoio: velocidade do tornozelo quase zero e altura perto do chão por vários quadros.
  2. Trave o pé nessa posição.
  3. Recalcule joelho e quadril por cinemática inversa.
  4. Misture a correção nos quadros vizinhos.
  5. Se a perna não alcança, mova a bacia um pouco ou aceite variação mínima no comprimento da perna.
- **Em pixels:** o pé apoiado deve recuar o mesmo número inteiro de pixels por quadro, igual à velocidade do personagem no jogo.
- **Erro comum:** corrigir quadro a quadro sem misturar. O joelho estala entre reto e dobrado.
- **Fonte:** [Footskate Cleanup](https://research.cs.wisc.edu/graphics/Gallery/kovar.vol/Cleanup), [MoCap Online](https://mocaponline.com/blogs/mocap-news/motion-capture-cleanup-guide); regra em pixels: [SLYNYRD 25](https://www.slynyrd.com/blog/2020/1/23/pixelblog-25-motion-cycles) e [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Walk).

## Formatos de arquivo

### Qual formato pedir
| Formato | Guarda | Texto? | Quando usar |
|---|---|---|---|
| BVH | hierarquia, deslocamentos e rotações por quadro | sim | entrada preferida: simples de ler, muito comum em bancos |
| C3D | posição 3D dos marcadores e sinais analógicos | não | dado bruto de laboratório; ainda não tem esqueleto |
| glTF / GLB | malha, pele, esqueleto e animações por canais | JSON + binário | personagem 3D completo, bom para render em pixels |
| FBX | malha, esqueleto, animação | em geral não | troca com Maya, Blender e Mixamo; converta para GLB |

- **Erro comum:** pedir C3D achando que vem pose. Vêm só pontos.
- **Fonte:** [BVH](https://research.cs.wisc.edu/graphics/Courses/cs-838-1999/Jeff/BVH.html), [C3D](https://www.c3d.org/), [glTF 2.0](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html); linha do FBX: `(conhecimento geral, sem fonte aberta)`.

### Ler um BVH sem errar
- **Estrutura:** `HIERARCHY` com `ROOT`, `JOINT`, `OFFSET`, `CHANNELS` e `End Site`; depois `MOTION` com `Frames`, `Frame Time` e uma linha de números por quadro.
- **Passos:**
  1. A raiz costuma ter 6 canais (3 de posição, 3 de rotação). As demais juntas, 3 rotações.
  2. Leia a **ordem declarada em `CHANNELS`** de cada junta e multiplique as rotações nessa ordem.
  3. `OFFSET` é a distância até a junta-pai na pose de referência.
  4. `Frame Time: 0.033333` = 30 quadros por segundo; `0.0083333` = 120.
  5. Y costuma ser para cima. A unidade de comprimento **não** é declarada: meça a altura da figura e normalize.
- **Erro comum:** fixar a ordem Z, X, Y. Funciona num banco e torce o corpo em outro.
- **Fonte:** [BVH, Univ. de Wisconsin](https://research.cs.wisc.edu/graphics/Courses/cs-838-1999/Jeff/BVH.html).

## Esqueleto humanoide

### Juntas mínimas para sprite
- **O que é:** o menor conjunto que ainda conta a ação.
- **Hierarquia:**

```
bacia (raiz)
├─ coluna → peito → pescoço → cabeça
│            ├─ ombro E → cotovelo E → pulso E
│            └─ ombro D → cotovelo D → pulso D
├─ quadril E → joelho E → tornozelo E → ponta do pé E
└─ quadril D → joelho D → tornozelo D → ponta do pé D
```

- **Por tamanho:** até 24 px bastam bacia, cabeça, mãos e pés. De 32 a 64 px acrescente joelhos e cotovelos. Acima disso, pontas dos pés e mãos com direção.
- **Atalho útil:** quando falta a raiz, use a média dos quadris; quando falta o peito, a média dos ombros.
- **Extras do personagem:** chapéu, capa, manga e arma não vêm do mocap. Prenda cada um a uma junta e simule com atraso (ver 04).
- **Erro comum:** importar dedos e torções de antebraço para um sprite de 48 px. É ruído.
- **Fonte:** [Animated Drawings](https://ar5iv.labs.arxiv.org/html/2303.12741) (juntas e médias); conjunto por tamanho: `(conhecimento geral, sem fonte aberta)`.

## Marcha humana em números

### Apoio e balanço
- **O que é:** o ciclo vai de um contato do calcanhar até o próximo contato **do mesmo pé**.
- **Porcentagens da caminhada:**

| Evento | % do ciclo |
|---|---|
| Contato do calcanhar | 0 |
| Duplo apoio inicial | 0 a 10–12 |
| Calcanhar sobe | cerca de 35 |
| Contato do outro pé | 50 |
| Duplo apoio final | 50 a 60–62 |
| Dedo sai do chão | cerca de 60 |
| Balanço | 60 a 100 |

  - Apoio: cerca de 60%. Balanço: cerca de 40%. Os dois pés no chão: 20% a 24% somados.
  - Joelho: cerca de 15° ao receber o peso, cerca de 60° no máximo durante o balanço.
  - Centro de massa: mais baixo no contato, mais alto no meio do apoio.
- **Erro comum:** perna de apoio rígida. Os 15° de joelho são o que dá peso.
- **Fonte:** [terminologia da marcha, OUHSC](https://ouhsc.edu/bserdac/dthompso/web/gait/terms.htm), [Gait, Wikipedia](https://en.wikipedia.org/wiki/Gait_(human)), [Human Neuromechanics](https://pressbooks.calstate.edu/humanneuromechanics/?p=48).

### Da porcentagem para 8 quadros
- **O que é:** onde amostrar o ciclo real para obter as poses do pixel art.
- **Como fazer:** cada quadro vale 12,5% do ciclo.

| Quadro | % | Nome no desenho | O que há no mocap |
|---|---|---|---|
| 1 | 0 | contato | calcanhar toca, passada mais aberta |
| 2 | 12,5 | baixo | fim do duplo apoio, joelho a 15° |
| 3 | 25 | passagem | meio do apoio, corpo no topo |
| 4 | 37,5 | alto | calcanhar de apoio já saiu do chão |
| 5 | 50 | contato oposto | outro calcanhar toca |
| 6 a 8 | 62,5 a 87,5 | iguais, lado trocado | |

- **Atenção:** o corpo real está mais alto no quadro 3. O desenho clássico empurra o topo para o quadro 4 e o fundo para o 2. Decida a convenção e, se quiser a clássica, desloque a curva vertical 1 quadro **depois** de amostrar.
- **Erro comum:** amostrar 8 quadros igualmente espaçados sem alinhar o primeiro no contato. Nenhuma pose sai forte.
- **Fonte:** cálculo próprio a partir de [OUHSC](https://ouhsc.edu/bserdac/dthompso/web/gait/terms.htm); convenções em [SLYNYRD 50](https://www.slynyrd.com/blog/2024/5/24/pixelblog-50-human-walk-cycle) e [saint11](https://saint11.art/blog/pixel-art-tutorials/).

### Andar x correr
| | Andar | Correr |
|---|---|---|
| Dois pés no chão | sim, 20% a 24% | nunca |
| Nenhum pé no chão | nunca | sim, fase aérea |
| Apoio por passo | cerca de 60% do ciclo | menos de 50% |
| Joelho e cotovelo | braço quase reto | cotovelo perto de 90° |
| Tronco | vertical | leve inclinação para a frente |

- **Números:** apoio de cerca de 260 ms em corrida medida em laboratório.
- **Teste automático:** existe instante com os dois tornozelos acima do limiar de chão? É corrida. Existe instante com os dois no chão? É caminhada.
- **Fonte:** [Running, Wikipedia](https://en.wikipedia.org/wiki/Running), [estudo de corrida, PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC3266867); "menos de 50%": decorre da fase aérea, porcentagem exata `(conhecimento geral, sem fonte aberta)`.

### Extrair um ciclo perfeito
- **O que é:** achar no arquivo longo um trecho que repete sem emenda.
- **Como fazer:**
  1. Descarte o começo e o fim da gravação e a pose em T, se houver.
  2. Marque os contatos do mesmo pé: mínimo de altura do tornozelo com velocidade perto de zero.
  3. Para cada par de contatos seguidos, compare as poses inicial e final. Fique com o par de menor diferença.
  4. Remova o deslocamento horizontal da bacia; guarde a velocidade média para o jogo.
  5. Espalhe a diferença que sobrar entre fim e início pelos quadros do ciclo.
- **Números:** a 120 quadros por segundo, um ciclo de caminhada tem cerca de 120 a 140 amostras. Sobram 8.
- **Erro comum:** cortar de contato a contato de pés diferentes. Vira meio ciclo e o personagem manca.
- **Fonte:** comparação de poses em [Motion Graphs](https://research.cs.wisc.edu/graphics/Gallery/kovar.vol/MoGraphs/); os passos: `(conhecimento geral, sem fonte aberta)`.

## Do movimento real para o pixel

### Por que mocap cru parece mole
- **Motivos:**
  1. O corpo real distribui o esforço; o desenho concentra.
  2. Dezenas de amostras por segundo eliminam as pausas que dão peso.
  3. Movimentos de meio pixel viram tremor na grade.
  4. O ser humano não estica o braço nem segura a pose; o personagem precisa.
- **Remédio, nesta ordem:** reduzir → exagerar → retimar → encaixar. As quatro seções abaixo.
- **Fonte:** o princípio aparece em [Prince of Persia e Karateka](https://animationobsessive.substack.com/p/how-the-little-guy-moved) (limpeza e exagero depois do decalque), em [Dead Cells](https://www.gamedeveloper.com/production/art-design-deep-dive-using-a-3d-pipeline-for-2d-animation-in-i-dead-cells-i-) (chaves com o mínimo de quadros) e em [ProPixelizer](https://propixelizer.github.io/docs/usage/stepped-animation) (animação em degraus).

### Reduzir a poses-chave
- **Como fazer:**
  1. Para locomoção, amostre nas fases da marcha, não em tempo uniforme.
  2. Para ataques, escolha os extremos: maior recuo, maior velocidade (vira smear), maior alcance, repouso.
  3. Não interpole entre as poses: cada uma fica parada até a próxima.
  4. Alvo: 8 para andar e correr, 6 a 7 para ataque.
- **Critério automático:** extremos são os quadros em que a velocidade da mão ou da arma muda de sinal; o smear é o pico de velocidade.
- **Erro comum:** ligar interpolação no render. Aparecem dezenas de quadros quase iguais, com pixels fervendo.
- **Fonte:** [ProPixelizer, degraus](https://propixelizer.github.io/docs/usage/stepped-animation) (cerca de 5 quadros, sem interpolação), [Dead Cells](https://www.gamedeveloper.com/production/art-design-deep-dive-using-a-3d-pipeline-for-2d-animation-in-i-dead-cells-i-); critério automático: `(conhecimento geral, sem fonte aberta)`.

### Exagerar
- **Como fazer (valores de partida):**
  - Afaste cada pose da pose média em 20% a 40%: `pose = média + 1,3 × (pose − média)`.
  - Amplitude vertical da bacia: no mínimo 1 px na grade final. Se o real dá 0,4 px, arredonde para 1, não para 0.
  - Alongue braço e arma em 1 a 3 px no alcance máximo.
  - Incline o tronco 5° a 10° a mais na corrida.
- **Limite:** pare quando o pé de apoio sair do lugar ou o joelho dobrar ao contrário.
- **Erro comum:** exagerar a cabeça. Ela é o ponto que o olho segue; mantenha-a estável.
- **Fonte:** exagero e braço alongado em [SLYNYRD 9](https://www.slynyrd.com/blog/2018/9/8/pixelblog-9-melee-attacks) e [Game Developer, 5 dicas](https://www.gamedeveloper.com/art/5-tips-for-making-great-animations-for-2d-games); porcentagens e fórmula: `(conhecimento geral, sem fonte aberta)`.

### Retimar em 2s e 3s
- **Como fazer:** jogue fora a duração original do ataque e aplique a tabela do 04. Pose forte 100 ms ou mais, smear 50 ms. Locomoção mantém a duração do ciclo, dividida em 8.
- **Referência:** em 24 quadros por segundo, 2s = 83 ms e 3s = 125 ms por desenho.
- **Erro comum:** manter o golpe no tempo real. O preparo humano é longo e o jogo parece lento.
- **Fonte:** [iD Tech](https://www.idtech.com/blog/what-does-animating-on-ones-twos-and-threes-mean), [Animation Obsessive](https://animationobsessive.substack.com/p/a-subtle-art-with-visceral-power), [SLYNYRD 53](https://www.slynyrd.com/blog/2024/11/25/pixelblog-53-punches-and-kicks).

### Projetar em 2D sem encurtar os membros
- **O que é:** escolher o plano em que a ação se lê e girar as peças nele.
- **Como fazer:**
  1. Analise a direção de maior variação das juntas, separando braços e pernas.
  2. Pernas de quem anda: plano lateral. Polichinelo: plano frontal. Cada grupo pode usar um plano diferente (perspectiva torcida, comum em desenho).
  3. Copie só o ângulo de cada osso no plano; mantenha o comprimento.
  4. Defina à mão a ordem de profundidade: perna de trás, tronco, perna da frente, braço da frente.
- **Erro comum:** projeção correta em 3/4, que encurta o braço para 2 px e apaga o gesto.
- **Fonte:** [Animated Drawings](https://arxiv.org/abs/2303.12741) ([texto completo](https://ar5iv.labs.arxiv.org/html/2303.12741)). O artigo avisa que falha quando membros se tocam no desenho.

### Encaixar na grade
- **Como fazer:**
  1. Arredonde a posição da bacia para pixel inteiro **primeiro**; calcule os membros a partir dela.
  2. Arredonde pés de apoio para passos iguais.
  3. Elimine vai e volta de 1 px em juntas que deveriam estar paradas.
  4. Redesenhe as peças por ângulo (8 ou 16 posições) em vez de girar pixels.
  5. Reaplique paleta e contorno depois da pose final.
- **Erro comum:** arredondar cada junta por conta própria: o braço muda de tamanho a cada quadro.
- **Fonte:** encaixe de posição e ângulo em [ProPixelizer, pixel creep](https://propixelizer.github.io/docs/usage/eliminate-pixel-creep); redesenhar em vez de girar em [saint11](https://saint11.art/blog/pixel-art-tutorials/) (Resizing); ordem dos passos: `(conhecimento geral, sem fonte aberta)`.

## Rotoscopia: o mocap antes do mocap

### Karateka e Prince of Persia
- **O que é:** Jordan Mechner filmou pessoas e decalcou quadro a quadro.
- **Como ele fez:**
  - **Karateka:** filme Super 8, visto numa Moviola, decalcado e passado ao computador com uma mesa VersaWriter.
  - **Prince of Persia:** vídeo VHS do irmão, foto da tela a cada 3 quadros (de 24 para 8 por segundo), silhueta reforçada com marcador e corretivo, fotocópia, digitalização e limpeza pixel a pixel. A luta partiu de cerca de 6 segundos de um duelo em perfil num filme de Robin Hood.
  - Nos dois casos houve limpeza e exagero depois do decalque.
- **O que copiar hoje:** perfil exato, 8 poses por segundo, **silhueta cheia antes de qualquer detalhe**, ajuste à mão.
- **Fonte:** [How the Little Guy Moved, Animation Obsessive](https://animationobsessive.substack.com/p/how-the-little-guy-moved).

### Receita com vídeo de celular
- **Como fazer:**
  1. Câmera parada na altura do quadril, a 4 m ou mais, corpo de perfil.
  2. Extraia 8 imagens entre dois contatos do mesmo pé.
  3. Reduza cada uma à altura do sprite só como guia, em camada separada.
  4. Marque cabeça, ombro, cotovelo, pulso, quadril, joelho, tornozelo.
  5. Desenhe por cima com massas chapadas, uma cor por membro, na proporção do seu personagem.
  6. Apague a guia. Aplique exagero, tempo e limpeza.
- **Erro comum:** usar o vídeo reduzido como arte final. É exatamente a "imagem HD cortada" que a ferramenta não deve produzir.
- **Fonte:** passos adaptados de [How the Little Guy Moved](https://animationobsessive.substack.com/p/how-the-little-guy-moved) e [SLYNYRD 50](https://www.slynyrd.com/blog/2024/5/24/pixelblog-50-human-walk-cycle) (vídeo de 72 quadros reduzido a 8); distância e altura da câmera: `(conhecimento geral, sem fonte aberta)`.

## De 3D para pixel

### Dead Cells: render pequeno sem suavização
- **O que é:** personagem 3D simples renderizado direto em baixa resolução, com cerca de 50 px de altura.
- **Como fazem:**
  1. Folha de modelo em 2D, com silhueta e cores.
  2. Modelo e esqueleto no 3ds Max, com pouquíssimo detalhe.
  3. Poses-chave primeiro, com o mínimo de quadros, até o golpe funcionar no jogo.
  4. Interpolação acrescentada **antes ou depois** das chaves, nunca entre elas.
  5. Exportação em FBX para um programa próprio, que renderiza pequeno, sem antisserrilhado, e gera PNG mais mapa de normais.
  6. No motor, sombreado em degraus (toon) usando o mapa de normais.
- **Ganho:** refazer um golpe é mover chaves, e armas e esqueletos se reaproveitam.
- **Limite admitido pelo autor:** tremulação de pixels e pouco detalhe não foram totalmente resolvidos.
- **Fonte:** [Art Design Deep Dive, Game Developer](https://www.gamedeveloper.com/production/art-design-deep-dive-using-a-3d-pipeline-for-2d-animation-in-i-dead-cells-i-); a [80.lv](https://80.lv/articles/case-study-dead-cells-character-art-pipeline) apenas aponta um vídeo sobre iluminar sprite com mapa de normais.

### Guilty Gear Xrd: 3D que age como desenho
- **O que é:** o caso oposto, em alta resolução. Vale pelas regras de movimento.
- **O que aproveitar:**
  - Só poses-chave, sem interpolação: cada pose congela até a próxima.
  - Luz própria para cada personagem, que não segue o cenário.
  - Cores de luz e sombra escolhidas por textura; não depende de mapa de normais.
  - Linhas pretas acompanham as bordas dos polígonos (modelos de cerca de 40 mil).
- **Não confunda com Dead Cells:** lá há mapa de normais e alguma interpolação; aqui, não.
- **Fonte:** [Game Watch](https://game.watch.impress.co.jp/docs/news/20150307_691725.html) (em japonês), [página da palestra na GDC](https://gdcvault.com/play/1022031/GuiltyGearXrd-s-Art-Style-The), [Game Developer](https://www.gamedeveloper.com/art/video-behind-the-scenes-of-i-guilty-gear-xrd-i-s-striking-2d-3d-art).

### Pixels fervendo (pixel creep)
- **O que é:** o contorno muda de forma quando o objeto anda menos que um pixel.
- **Como evitar:**
  1. Câmera **ortográfica**. Em perspectiva o problema não some por completo.
  2. Encaixe a posição do objeto na grade de pixels da câmera.
  3. Encaixe também o ângulo em passos fixos.
  4. Renderize em cadência baixa (poses, não 60 por segundo).
- **Erro comum:** tentar resolver com suavização: troca tremor por borrão.
- **Fonte:** [ProPixelizer](https://propixelizer.github.io/docs/usage/eliminate-pixel-creep).

## Bancos de movimento e licenças

### O que pode entrar num jogo à venda
| Banco | Origem do movimento | Conteúdo | Licença | Jogo comercial? |
|---|---|---|---|---|
| [CMU](https://github.com/una-dinosauria/cmu-mocap) (espelho em BVH) | mocap óptico | grande variedade de ações, 120 quadros/s | uso livre, inclusive comercial; pedem citação ([READMEFIRST](https://raw.githubusercontent.com/una-dinosauria/cmu-mocap/master/READMEFIRST.txt)) | sim |
| [100STYLE](https://www.ianxmason.com/100style/) | mocap inercial (Xsens) | 100 estilos de locomoção, 60 quadros/s, 28 ossos | CC BY 4.0 | sim, com crédito: "The 100STYLE Dataset - Ian Mason" |
| [LaFAN1](https://github.com/ubisoft/ubisoft-laforge-animation-dataset) | mocap | 77 sequências, 496.672 quadros a 30/s | CC BY-NC-ND 4.0 | **não**; nem derivados |
| [KayKit](https://kaylousberg.itch.io/kaykit-character-animations) | a página não menciona mocap | 161 animações, FBX e GLTF, com magia, esquiva e bloqueio | CC0 | sim |
| [Quaternius](https://quaternius.com/packs/universalanimationlibrary.html) | feito à mão no Blender, segundo o autor | mais de 120 animações, FBX, GLB e Blend | CC0 neste pacote; confira os outros no [FAQ](https://quaternius.com/faq.html) | sim |
| Mixamo | não verificado | biblioteca grande em FBX | uso comercial livre no produto final; **proibido** redistribuir os arquivos crus e treinar modelos de IA ([Adobe](https://community.adobe.com/questions-696/mixamo-faq-licensing-royalties-ownership-eula-and-tos-589400)) | sim, com essas restrições |

- **Para o pixelforce:** embutir na ferramenta só CC0 (KayKit, Quaternius) ou CC BY com crédito visível (100STYLE). Não embutir Mixamo, porque seria redistribuir os arquivos. Não usar LaFAN1 em nada que vá ser vendido.
- **Cuidados com o CMU:** a pose em T foi acrescentada no primeiro quadro, não há clavícula, os dedos não têm dado confiável e o ruído original foi mantido.
- **Cuidado com o 100STYLE:** use o arquivo `Frame_Cuts.csv` para cortar as poses em T.
- **Erro comum:** guardar o arquivo sem anotar origem e licença. Grave os dois junto com o clipe.
- **Aviso:** é leitura técnica das páginas, não parecer jurídico. Confira a licença na data do uso.

## Fontes

Captura, limpeza e esqueleto:
- https://en.wikipedia.org/wiki/Motion_capture
- https://docs.optitrack.com/markersets/full-body/baseline-41
- https://mocaponline.com/blogs/mocap-news/motion-capture-cleanup-guide
- https://research.cs.wisc.edu/graphics/Gallery/kovar.vol/Cleanup
- https://research.cs.wisc.edu/graphics/Gallery/kovar.vol/MoGraphs/
- https://arxiv.org/abs/2303.12741
- https://ar5iv.labs.arxiv.org/html/2303.12741

Formatos:
- https://research.cs.wisc.edu/graphics/Courses/cs-838-1999/Jeff/BVH.html
- https://www.c3d.org/
- https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html (só a estrutura geral)

Marcha:
- https://ouhsc.edu/bserdac/dthompso/web/gait/terms.htm
- https://en.wikipedia.org/wiki/Gait_(human)
- https://en.wikipedia.org/wiki/Running
- https://pressbooks.calstate.edu/humanneuromechanics/?p=48
- https://pmc.ncbi.nlm.nih.gov/articles/PMC3266867

Rotoscopia, 3D para pixel e desenho:
- https://animationobsessive.substack.com/p/how-the-little-guy-moved
- https://animationobsessive.substack.com/p/a-subtle-art-with-visceral-power
- https://www.idtech.com/blog/what-does-animating-on-ones-twos-and-threes-mean
- https://www.gamedeveloper.com/production/art-design-deep-dive-using-a-3d-pipeline-for-2d-animation-in-i-dead-cells-i-
- https://80.lv/articles/case-study-dead-cells-character-art-pipeline
- https://game.watch.impress.co.jp/docs/news/20150307_691725.html
- https://gdcvault.com/play/1022031/GuiltyGearXrd-s-Art-Style-The
- https://www.gamedeveloper.com/art/video-behind-the-scenes-of-i-guilty-gear-xrd-i-s-striking-2d-3d-art
- https://www.gamedeveloper.com/art/5-tips-for-making-great-animations-for-2d-games
- https://propixelizer.github.io/docs/usage/stepped-animation
- https://propixelizer.github.io/docs/usage/eliminate-pixel-creep
- https://www.slynyrd.com/blog/2018/9/8/pixelblog-9-melee-attacks
- https://www.slynyrd.com/blog/2020/1/23/pixelblog-25-motion-cycles
- https://www.slynyrd.com/blog/2024/5/24/pixelblog-50-human-walk-cycle
- https://www.slynyrd.com/blog/2024/11/25/pixelblog-53-punches-and-kicks
- https://saint11.art/blog/pixel-art-tutorials/

Bancos e licenças:
- https://github.com/una-dinosauria/cmu-mocap
- https://raw.githubusercontent.com/una-dinosauria/cmu-mocap/master/READMEFIRST.txt
- https://github.com/ubisoft/ubisoft-laforge-animation-dataset
- https://www.ianxmason.com/100style/
- https://kaylousberg.itch.io/kaykit-character-animations
- https://quaternius.com/packs/universalanimationlibrary.html
- https://quaternius.com/faq.html
- https://community.adobe.com/questions-696/mixamo-faq-licensing-royalties-ownership-eula-and-tos-589400

## O que ficou de fora

- **Site oficial do CMU:** não respondeu. A licença foi lida no arquivo do espelho.
- **FAQ oficial do Mixamo:** recusou o acesso. Usei a versão publicada no fórum da Adobe.
- **Slides da palestra do Guilty Gear Xrd:** não abertos. Li a cobertura do Game Watch e a página da palestra.
- **FBX por dentro:** formato fechado, sem fonte aberta aqui.
- **Porcentagens exatas da corrida:** os estudos que as detalham não abriram; por isso só afirmo que o apoio fica abaixo de 50%.
- **Mãos, rosto e dedos em mocap** e **captura de animais** não foram pesquisados.
- **Comparação de programas de captura por vídeo** não foi feita, e as licenças deles precisam ser verificadas antes de usar.
