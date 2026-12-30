# 10 — Converter imagem em pixel art de verdade

Pixel art de verdade tem **uma grade inteira, uma paleta fechada e pixels decididos um a um**. Uma foto reduzida, ou uma imagem de IA "com cara de pixel", falha em pelo menos um desses três pontos. Este arquivo mostra como converter e como provar que o resultado passou.

Como ler as marcações:

- **Fonte** traz só página que foi aberta.
- **(heurística do projeto)** é um limite numérico escolhido por nós. Serve de ponto de partida e deve ser calibrado com exemplos.
- **(conhecimento geral, sem fonte aberta)** é prática comum que não foi confirmada em página lida.
- Os códigos em maiúsculas (ex.: `CONV-GRADE-INTEIRA`) são regras do `rules.json`.

---

## 1. Por que os atalhos não funcionam

### 1.1 Redução suave (caixa, bicúbica, Lanczos) não é pixel art
- **O que é:** cada pixel novo vira a média dos vizinhos. O filtro de caixa e o bicúbico borram; o Lanczos e a nitidez posterior criam halos nas bordas.
- **Quando usar:** só como passo interno, para analisar valor e composição. Nunca como resultado.
- **Como fazer (o que pôr no lugar):** agrupe os pixels por região e cor (seção 3.3), escolha uma paleta fechada e atribua **uma cor da paleta** a cada pixel de saída.
- **Erro comum → detectar e corrigir:** a imagem fica "pequena e borrada", com cores que só existem entre duas outras. Conte as cores: se um sprite de 64×64 tem mais de 64 cores, houve média (heurística do projeto). Corrija quantizando para a paleta e refazendo o contorno, não aplicando nitidez.
- **Fonte:** https://www.cl.cam.ac.uk/~aco41/Files/Sig15PerceptualDownscaling.pdf ; https://www.mdpi.com/2076-3417/16/5/2314

### 1.2 Imagem de IA generativa com "cara de pixel" ainda precisa de conversão
- **O que é:** o gerador imita a aparência, mas não obedece a uma grade. Os "pixels" variam de tamanho e posição, a grade escorrega ao longo da imagem, a borda de cada bloco é borrada e não existe paleta rígida.
- **Quando usar:** como referência ou rascunho, nunca como arte final.
- **Como fazer:** 1) quantize para juntar os ruídos de cor; 2) descubra o período da grade pelas bordas (4.2); 3) ajuste uma grade elástica (4.4); 4) reduza cada célula a uma cor por voto da maioria (4.5); 5) feche a paleta; 6) limpe à mão.
- **Erro comum → detectar e corrigir:** dividir a imagem por um fator inteiro "que parece certo". Se a largura dividida pelo tamanho do bloco não dá inteiro, ou se cada célula tem várias cores, a grade é falsa. Volte ao passo 2.
- **Fonte:** https://github.com/Hugo-Dz/spritefusion-pixel-snapper ; https://dev.to/handsupmin/why-ai-pixel-art-looks-fake-and-how-i-turned-it-into-real-pixel-art-5b1b

### 1.3 Prova de aceite: "isto é pixel art?"
- **O que é:** uma lista curta de testes que um programa consegue rodar antes de aceitar a imagem.
- **Quando usar:** no fim de toda conversão e na entrada de qualquer imagem que alguém chame de pixel art.
- **Como fazer:** aprove só se **todos** passarem: 1) a escala é inteira e reversível (8.1); 2) o número de cores cabe na paleta escolhida; 3) toda cor está na paleta; 4) o alfa é 0 ou 255; 5) os pixels órfãos ficam abaixo de 2% (heurística do projeto); 6) o arquivo é PNG ou GIF, nunca JPG.
- **Erro comum → detectar e corrigir:** confiar no olho com a imagem ampliada. O olho perdoa grade torta; o teste de reversibilidade não.
- **Fonte:** https://pixeljoint.com/forum/forum_posts.asp?TID=11299 (controle por pixel, poucas cores, nada de JPG) ; https://www.mdpi.com/2076-3417/16/5/2314 (métricas)

---

## 2. Fluxo completo

### 2.1 Triagem da entrada
- **O que é:** decidir qual caminho seguir, porque cada tipo de imagem pede outro algoritmo.
- **Quando usar:** sempre, como primeiro passo.
- **Como fazer:**

| Tipo | Sinal medido | Caminho |
|---|---|---|
| A. Foto, pintura ou render HD | sem período no gradiente, muitas cores | seção 3 |
| B. Pixel art ampliada e limpa | divisor comum inteiro, blocos de cor única | 4.1 |
| C. "Pixel art" suja (IA, JPG, captura redimensionada) | período claro, mas fracionário ou com borda borrada | 4.2 a 4.7 |
| D. Pixel art já em tamanho 1:1 | poucas cores e blocos de 1 px | só validar e limpar (seção 5) |

- **Erro comum → detectar e corrigir:** tratar o tipo C como A. O algoritmo de foto borra detalhes que já eram pixels bons. Rode a detecção de período **antes** de qualquer redução.
- **Fonte:** https://pypi.org/project/proper-pixel-art/ ; https://github.com/theamusing/perfectPixel (detecção); a tabela é do projeto.

### 2.2 Ordem das etapas
- **O que é:** a sequência que evita refazer trabalho.
- **Quando usar:** em toda conversão de foto ou ilustração.
- **Como fazer:** 1) recorte e separe o assunto do fundo; 2) decida câmera, direção da luz e tamanho final; 3) escolha a paleta ou o número de cores; 4) reduza com segmentação e paleta juntas; 5) funda cores quase iguais; 6) remova órfãos; 7) regularize linhas e contorno; 8) refaça a luz em faixas; 9) valide; 10) amplie por fator inteiro só para mostrar.
- **Erro comum → detectar e corrigir:** aplicar contorno antes de limpar os órfãos: cada ruído ganha uma borda. Se o contorno tem ilhas de menos de 4 px, volte ao passo 6.
- **Fonte:** ordem do projeto, apoiada em https://www.derekyu.com/makegames/pixelart.html (paleta primeiro, contorno limpo, cor, luz, AA e detalhes nessa ordem)

---

## 3. De foto ou ilustração HD para pixel art

### 3.1 Preparar a imagem
- **O que é:** simplificar a foto antes de reduzir, para que o algoritmo gaste cores no que importa.
- **Quando usar:** em fotos com fundo cheio, sombra dura ou assunto pequeno.
- **Como fazer:** 1) recorte até o assunto ocupar 80–90% da altura do quadro (heurística do projeto); 2) separe o fundo em outra camada; 3) aplique filtro bilateral, que alisa textura sem apagar borda; 4) estique o valor para usar do escuro ao claro; 5) guarde a proporção original.
- **Erro comum → detectar e corrigir:** deixar o fundo competir pela paleta. Se mais de um terço das cores finais só aparece no fundo, converta fundo e assunto em separado, cada um com sua paleta.
- **Fonte:** https://cragl.cs.gmu.edu/pixelate/pixelated_image_abstraction-journal.pdf (a falha mostrada no artigo vem de luz e fundo muito variados, resolvida restringindo o fundo)

### 3.2 Escolher a resolução pelo menor detalhe necessário
- **O que é:** a resolução nasce da menor coisa que precisa ser lida, não do tamanho da foto.
- **Quando usar:** antes de reduzir.
- **Como fazer:** 1) liste o menor detalhe obrigatório (nos personagens, os olhos); 2) decida quantos pixels ele precisa (olho legível: 1×2 a 2×3 px, heurística do projeto); 3) calcule `altura_final = altura_da_figura_na_foto × px_do_detalhe / altura_do_detalhe_na_foto`; 4) arredonde para o múltiplo de tile do jogo (16, 24, 32, 48…); 5) na dúvida, escolha o menor.
- **Erro comum → detectar e corrigir:** resolução alta demais, em que a arte vira "foto em mosaico". Se dá para apagar uma em cada duas linhas sem perder leitura, reduza.
- **Fonte:** https://pixelparmesan.com/blog/choosing-the-right-resolution-for-your-pixel-art

### 3.3 PIA, parte 1: superpixels com SLIC modificado
- **O que é:** o método de Gerstner e colegas, *Pixelated Image Abstraction* (PIA, 2012). A foto é dividida em N regiões, e cada região vira **um** pixel de saída. A região se deforma para seguir as bordas da imagem, e é isso que evita o borrão.
- **Quando usar:** é o motor recomendado para foto e ilustração (tipo A).
- **Como fazer:** com `M` pixels de entrada e `N = largura × altura` de saída, em CIELAB:
  1. ponha os centros das regiões em grade regular;
  2. associe cada pixel `p` à região `s` de menor custo: `d = dist_cor(Lab(p), cor_da_paleta(s)) + 45 · √(N/M) · dist_xy(p, centro(s))`;
  3. recalcule centro e cor média de cada região;
  4. mova cada centro 40% na direção da média dos 4 vizinhos (suavização laplaciana);
  5. passe um filtro bilateral nas cores médias.
- **Erro comum → detectar e corrigir:** usar a cor média da região no custo. O método usa a **cor da paleta** já atribuída a ela. Outro erro é manter o peso 45 com outra escala de cor: ele só vale para Lab com L de 0 a 100. Em OKLab (L de 0 a 1), recalibre. Se as regiões ficam esfiapadas, aumente o peso; se ignoram as bordas da foto, diminua.
- **Fonte:** https://pixl.cs.princeton.edu/pubs/Gerstner_2012_PIA/Gerstner_2012_PIA_small.pdf (confirma m = 45 e 40%; o SLIC original sugere de 0 a 20) ; https://cragl.cs.gmu.edu/pixelate/gerstner_thesis.pdf (fórmula completa)

### 3.4 PIA, parte 2: paleta por recozimento
- **O que é:** a paleta não é calculada antes nem depois. Ela cresce **junto** com as regiões, de 1 cor até K, enquanto uma "temperatura" cai. O nome técnico é *mass-constrained deterministic annealing* (MCDA).
- **Quando usar:** quando você não tem paleta fixa e quer que o programa escolha as K melhores cores.
- **Como fazer:**

```
paleta = { cor média da imagem };  P(c) = 1;  P(s) = 1/N
Tc = 2 × variância das cores no eixo principal;  T = 1,1 × Tc
repita:
    uma rodada da parte 1 (3.3)                  # regiões; m_s = cor suavizada
    P(c|s) ∝ P(c) · exp( −‖m_s − c‖ / T )        # associação suave
    P(c)   = Σ_s P(c|s) · P(s)
    c      = Σ_s m_s · P(c|s) · P(s) / P(c)      # refina a paleta
    se a paleta mudou menos que ε:
        se T já chegou a Tf = 1: fim
        T = max(1, 0,7 × T)                      # esfria
        divide as cores cujos dois subgrupos se afastaram, até haver K
no fim: cada pixel recebe a cor de maior P(c|s)
```

- **Erro comum → detectar e corrigir:** quantizar com corte mediano e depois reduzir. No artigo, o caminho "bilateral + corte mediano + vizinho mais próximo" sai salpicado, e o "bicúbico + corte mediano" sai lavado. Se a saída tem pontos soltos ou cinzas no lugar da cor da pele, você caiu em um dos dois.
- **Fonte:** https://cragl.cs.gmu.edu/pixelate/gerstner_thesis.pdf ; https://cragl.cs.gmu.edu/pixelate/pixelated_image_abstraction-journal.pdf ; código-fonte na página https://cragl.cs.gmu.edu/pixelate/

### 3.5 PIA: tabela de constantes confirmadas
- **O que é:** os valores do artigo, para implementar sem adivinhar.
- **Quando usar:** como padrão inicial; mude um de cada vez.
- **Como fazer:**

| Parâmetro | Valor | Função |
|---|---|---|
| `m` | 45 | peso da posição contra a cor |
| suavização laplaciana | 40% | quão regular fica a malha |
| `T0` | 1,1 × Tc | temperatura inicial |
| `Tc` | 2 × variância no eixo principal | temperatura crítica |
| `α` | 0,7 | fator de resfriamento |
| `Tf` | 1 | temperatura final |
| saturação | × 1,1 em `a` e `b` | compensa a perda de cor |

- **Erro comum → detectar e corrigir:** esfriar rápido demais, com α perto de 0,3. A paleta trava em cores parecidas. Se duas cores finais ficam a menos de 0,05 em OKLab (`COR-QUASE-IGUAIS`), suba o α e rode de novo.
- **Fonte:** https://pixl.cs.princeton.edu/pubs/Gerstner_2012_PIA/Gerstner_2012_PIA_small.pdf (todas confirmadas no texto do PDF). O valor de ε e o limite que decide a divisão de cores **não** foram confirmados aqui.

### 3.6 Mapa de importância
- **O que é:** uma imagem em tons de cinza que diz onde a paleta deve ser gasta. Entra no algoritmo como `P(s)` diferente para cada região.
- **Quando usar:** em rostos, mãos, armas e emblemas, sempre que o fundo ocupa mais área que o assunto.
- **Como fazer:** pinte 1,0 no rosto, 0,5 no corpo e 0,1 no fundo; normalize para a soma dar 1; use no lugar de `1/N`.
- **Erro comum → detectar e corrigir:** esperar que o mapa dê mais **pixels** ao rosto. Ele dá mais **cores**. Para mais pixels, recorte ou exagere a proporção da cabeça.
- **Fonte:** https://cragl.cs.gmu.edu/pixelate/pixelated_image_abstraction-journal.pdf (exemplos de 64×58 com 16 cores e 64×43 com 12 cores)

### 3.7 Travas de pixel e de paleta, com nova rodada
- **O que é:** o artista, ou a IA operadora, fixa algumas decisões e o algoritmo se reorganiza em volta delas.
- **Quando usar:** quando a conversão erra poucos pontos, como um olho, um símbolo ou uma cor de uniforme.
- **Como fazer:** 1) trave a cor de um pixel ou limite-o a um subconjunto da paleta; 2) edite uma cor da paleta ou iguale-a à média de uma região boa; 3) marque-a como fixa; 4) rode de novo mantendo `T = 1`. A convergência costuma levar menos de um segundo, porque a solução já está perto.
- **Erro comum → detectar e corrigir:** reiniciar do zero a cada ajuste, o que muda a imagem inteira. Continue da solução anterior.
- **Fonte:** https://cragl.cs.gmu.edu/pixelate/pixelated_image_abstraction-journal.pdf

### 3.8 Realce de saturação no fim
- **O que é:** um pequeno ganho de cor, porque agrupar regiões sempre puxa para o cinza.
- **Quando usar:** depois da paleta pronta, uma única vez.
- **Como fazer:** multiplique `a` e `b` (Lab) de cada cor da paleta por **1,1**. O brilho L não muda. Se a cor sair do sRGB, reduza o ganho só dela.
- **Erro comum → detectar e corrigir:** saturar a foto antes de reduzir. Os brilhos estouram e viram manchas. Verifique se há cores com S e V acima de 90% ao mesmo tempo (`COR-SV-ALTOS`).
- **Fonte:** https://pixl.cs.princeton.edu/pubs/Gerstner_2012_PIA/Gerstner_2012_PIA_small.pdf

### 3.9 Redução adaptativa ao conteúdo
- **O que é:** alternativa de Kopf, Shamir e Peers (2013). Cada pixel de saída tem um núcleo que combina uma gaussiana no espaço com outra na cor. A forma e a posição de cada núcleo são otimizadas para que a imagem original possa ser bem reconstruída a partir da pequena.
- **Quando usar:** em desenho vetorial, logotipo e ilustração de linha: o próprio resumo do trabalho cita a criação de pixel art a partir de vetor, porque as linhas ficam nítidas e conectadas.
- **Como fazer:** otimize os núcleos com uma variação restrita do algoritmo EM (esperança-maximização) e depois **quantize**, pois o método não limita o número de cores.
- **Erro comum → detectar e corrigir:** parar na saída do filtro. Ela é nítida, mas ainda não tem paleta. Outro trabalho aponta que o método pode deixar bordas serrilhadas; passe a regularização de linhas (5.3).
- **Fonte:** https://history.siggraph.org/?p=208338 (resumo) ; https://www.cl.cam.ac.uk/~aco41/Files/Sig15PerceptualDownscaling.pdf (comparação). O artigo completo **não** abriu; faltam os detalhes numéricos.

### 3.10 Redução perceptual
- **O que é:** método de Öztireli e Gross (2015) que escolhe os pixels de saída para maximizar a semelhança estrutural (SSIM) com o original. Conserva microcontraste sem criar halo e é muito mais rápido que o de Kopf.
- **Quando usar:** em texturas de fundo e cenários com muito detalhe fino, como folhagem e pedra, antes da quantização.
- **Como fazer:** reduza pelo método, depois aplique paleta fixa e limpeza de órfãos. Em sprite pequeno, prefira o PIA.
- **Erro comum → detectar e corrigir:** o contraste local extra aumenta os pontos isolados. Se os órfãos passam de 2%, limpe ou troque de método.
- **Fonte:** https://www.cl.cam.ac.uk/~aco41/Files/Sig15PerceptualDownscaling.pdf (lido em parte)

### 3.11 Quantizar para uma paleta fixa
- **O que é:** trocar cada cor pela mais próxima de uma paleta que você já escolheu, como a do jogo.
- **Quando usar:** sempre que a arte precisa combinar com um conjunto existente.
- **Como fazer:** 1) converta as cores para OKLab (fórmula em `02_cor_e_luz.md`); 2) para cada pixel, pegue a cor de menor distância euclidiana; 3) antes disso, ajuste brilho e contraste da imagem para cobrir a faixa de L da paleta; 4) revise pele e cinzas, que são os que mais trocam de matiz.
- **Erro comum → detectar e corrigir:** medir distância em RGB. Azuis e roxos trocam de matiz e a pele esverdeia. Se uma área lisa da foto virou um salpicado de duas cores, falta uma cor intermediária na paleta ou falta alisar a entrada.
- **Fonte:** https://bottosson.github.io/posts/oklab/ (espaço de cor) ; o procedimento é conhecimento geral, sem fonte aberta

### 3.12 Dithering na conversão: só onde ajuda
- **O que é:** alternar duas cores em padrão fixo para sugerir uma terceira.
- **Quando usar:** em céus, névoa e gradientes grandes. Evite em pele, rostos e sprites pequenos.
- **Como fazer:** para cada pixel, `cor = mais_próxima( c + r · (B[y mod n][x mod n] / n² − ½) )`, com matriz de Bayer `B` de 2×2, 4×4 ou 8×8 e `r` igual à distância típica entre cores vizinhas da paleta. Aplique com máscara, só nas regiões escolhidas. Matrizes prontas em `01_fundamentos.md`.
- **Erro comum → detectar e corrigir:** ligar o dithering na imagem inteira. O artigo do PIA avisa que o uso uniforme cria texturas indesejadas em superfícies como a pele. Se há padrão alternado dentro do rosto, exclua a máscara.
- **Fonte:** https://en.wikipedia.org/wiki/Ordered_dithering ; https://cragl.cs.gmu.edu/pixelate/pixelated_image_abstraction-journal.pdf

### 3.13 Pintura por índice (valor primeiro, cor depois)
- **O que é:** trabalhar em tons de cinza e deixar a paleta para o fim. Uma camada de padrão de dithering e uma posterização transformam o cinza em faixas; um mapa de gradiente troca cada faixa por uma cor.
- **Quando usar:** em rochas, nuvens, montanhas e texturas grandes, geradas por ruído ou por foto dessaturada.
- **Como fazer:** 1) pinte ou gere em cinza de 8 bits; 2) some um padrão de até 16×16 px em baixa opacidade; 3) posterize em N níveis; 4) mapeie os N níveis para a rampa. Para mudar bioma ou horário, troque só a rampa.
- **Erro comum → detectar e corrigir:** usar mais níveis que cores da rampa. Cheque se o número de níveis é igual ao número de cores.
- **Fonte:** http://danfessler.com/blog/hd-index-painting-in-photoshop

### 3.14 Roupa escura não desce até o preto
- **O que é:** um piso de claridade para a cor escura que ocupa área grande. O contorno precisa ficar abaixo dela, e a sombra precisa de um degrau livre.
- **Quando usar:** sempre que você esticar o valor da imagem (3.1) e o personagem vestir azul-marinho, marrom ou preto.
- **Como fazer:** 1) meça quanto do personagem tem L (OKLab) abaixo de 0,42; 2) de 15% a 35%, aplique o piso aos poucos; acima disso, por inteiro; 3) piso = o menor entre o L original e 0,36.
- **Erro comum → detectar e corrigir:** túnica `#333d50` virar `#1d233b` e se fundir com o contorno. Cubra a cor da borda com o dedo: se a roupa e a linha têm o mesmo valor, suba a roupa.
- **Fonte:** medido neste projeto, ao converter um modelo 3D de roupa azul-marinho

### 3.15 Rosto à mostra não passa pela simplificação
- **O que é:** olhos, nariz e boca ficam com 1 ou 2 pixels. O mesmo filtro que limpa a textura da roupa apaga essas feições.
- **Quando usar:** quando o raio do rosto passa de 5 px finais (cabeça grande a partir de 96 px de altura). Abaixo disso, desenhe só os olhos.
- **Como fazer:** 1) ache olhos e nariz com a rede de pose; 2) trace um círculo dos olhos à boca; 3) ali, use a imagem sem filtro, dê peso maior ao pixel que destoa, realce a borda e só funda manchas com diferença de cor menor que 0,06; 4) conte as cores do rosto em dobro na paleta.
- **Erro comum → detectar e corrigir:** ligar isso num elmo ou máscara, que vira ruído. Rosto à mostra deu 0,87 de confiança nos olhos; elmo e máscara, de 0,47 a 0,56. O corte usado é 0,62.
- **Fonte:** medido neste projeto (uma personagem renderizada e duas fotos de armadura; amostra pequena)

### 3.16 Realçar a dobra que a imagem só insinua
- **O que é:** ampliar a diferença entre o pixel e a média do mesmo material em volta. Render e desenho costumam ter sombra suave demais: na paleta curta, ela some e a roupa fica chapada.
- **Quando usar:** em imagem lisa. Foto já tem contraste local de sobra.
- **Como fazer:** 1) média e desvio de L num raio de 1/18 da altura, contando só cores a menos de 0,11 em OKLab; 2) some até 3× a diferença, com teto de 0,07; 3) reduza o ganho a zero conforme o desvio vai de 0,02 a 0,05.
- **Erro comum → detectar e corrigir:** halo na emenda entre duas roupas. Aparece quando a média mistura os materiais: filtre por cor antes.
- **Fonte:** medido neste projeto (desvio mediano de 0,020 no render e de 0,048 a 0,054 nas fotos)

---

## 4. Recuperar a grade de uma imagem que já parece pixel art

### 4.1 Grade inteira por divisores comuns
- **O que é:** pixel art ampliada por fator inteiro volta ao tamanho original sem perda.
- **Quando usar:** em arquivos limpos (tipo B).
- **Como fazer:** 1) liste os divisores comuns de largura e altura, do maior para o menor; 2) para cada `k`, reduza por vizinho mais próximo e amplie de novo por `k`; 3) se o resultado é **idêntico** ao original, `k` é a escala; 4) guarde a versão reduzida como fonte.
- **Erro comum → detectar e corrigir:** aceitar o primeiro `k` que "parece bom". O teste é igualdade exata. Se só `k = 1` passa, a imagem ou já é 1:1, ou mistura tamanhos de pixel (*mixels*), ou tem grade fracionária: siga para 4.2.
- **Fonte:** https://www.mdpi.com/2076-3417/16/5/2314

### 4.2 Grade fracionária por periodicidade das bordas
- **O que é:** descobrir o tamanho real da célula quando a imagem foi redimensionada por um fator quebrado, como 3,2 ou 1,46.
- **Quando usar:** em imagem de IA, captura de tela, JPG e imagem de rede social (tipo C).
- **Como fazer:**
  1. perfil horizontal: `g(x) = Σ_y |I(x+1, y) − I(x, y)|`; faça o mesmo na vertical;
  2. autocorrelação normalizada de `g`: picos em `P, 2P, 3P…` revelam o período aproximado;
  3. refine: teste `P` de 2 a 24 em passos de 0,01 e fique com o maior `|Σ_x g(x) · e^(−2πi·x/P)|`;
  4. a fase desse máximo dá a posição da primeira linha da grade;
  5. repita por faixas da imagem para saber se a grade escorrega;
  6. **confirme com 4.7**: célula menor que 2 px recebe aqui um período falso (1,46 aparece como 3,18).
- **Erro comum → detectar e corrigir:** arredondar `P`. Se a célula tem 3,2 px e você usa 3, o erro chega a uma célula inteira a cada 16. Trabalhe com `P` decimal.
- **Fonte:** https://github.com/theamusing/perfectPixel (FFT para o tamanho e Sobel para refinar) ; https://dev.to/handsupmin/why-ai-pixel-art-looks-fake-and-how-i-turned-it-into-real-pixel-art-5b1b (perfil de bordas e período). O procedimento numérico é do projeto; testado na referência, ele devolveu um **período falso** (4.8).

### 4.3 Linhas de grade por detecção de retas
- **O que é:** achar as linhas verticais e horizontais que separam as células e tirar o espaçamento típico.
- **Quando usar:** quando o perfil de bordas é fraco, em imagem com muita área lisa.
- **Como fazer:** 1) alfa abaixo de 50% vira fundo; 2) amplie 2× por vizinho mais próximo; 3) bordas por Canny e fechamento morfológico; 4) retas por Hough probabilístico; 5) encaixe cada reta no pico mais próximo do perfil de gradiente; 6) espaçamento = mediana das distâncias ou autocorrelação; 7) complete as linhas que faltam.
- **Erro comum → detectar e corrigir:** usar a média das distâncias. Uma linha perdida dobra um intervalo e estraga a média. Use a mediana.
- **Fonte:** https://pypi.org/project/proper-pixel-art/

### 4.4 Grade elástica para compensar a deriva
- **O que é:** em vez de linhas a distâncias iguais, cada linha pode andar um pouco até a borda real mais próxima.
- **Quando usar:** quando o período muda entre faixas da imagem, típico de IA.
- **Como fazer:** 1) parta das posições `x_i = φ + i·P`; 2) procure o maior valor de `g` na janela de ±0,35·P (heurística do projeto); 3) limite cada célula ao intervalo de 0,6·P a 1,4·P; 4) mantenha a mesma contagem de linhas e colunas em toda a imagem.
- **Erro comum → detectar e corrigir:** deixar as linhas livres demais, com células fantasmas de 1 px. Se alguma célula sai do intervalo permitido, volte à posição teórica.
- **Fonte:** https://dev.to/handsupmin/why-ai-pixel-art-looks-fake-and-how-i-turned-it-into-real-pixel-art-5b1b ; https://github.com/Hugo-Dz/spritefusion-pixel-snapper

### 4.5 Uma cor por célula, pela maioria
- **O que é:** decidir a cor de cada célula por voto, não por média.
- **Quando usar:** sempre que a célula tem mais de uma cor, por borrão ou JPG.
- **Como fazer:** 1) quantize antes, para que ruídos da mesma cor votem juntos; 2) conte só o miolo da célula (os 60% centrais, heurística do projeto); 3) vence a cor mais frequente; 4) em célula de até 3 px, use a mediana ou o pixel central.
- **Erro comum → detectar e corrigir:** a média cria cores novas na fronteira entre células. Se surgiram cores que não existiam na versão quantizada, a média entrou no cálculo.
- **Fonte:** https://github.com/theamusing/perfectPixel (centro, mediana ou maioria) ; https://pypi.org/project/proper-pixel-art/ (cor dominante)

### 4.6 Não confundir a grade com o seu múltiplo
- **O que é:** o detector pode travar em 2× o tamanho verdadeiro, porque toda borda da grade certa também se alinha com o múltiplo.
- **Quando usar:** como checagem depois de 4.2 ou 4.3.
- **Como fazer:** calcule a variância de cor dentro das células para `P`, `P/2` e `2P`. Escolha o **maior** período cuja variância interna continua baixa.
- **Erro comum → detectar e corrigir:** olhos de personagem que somem ou viram um bloco único indicam grade duas vezes maior. Refaça com `P/2`.
- **Fonte:** https://pypi.org/project/proper-pixel-art/

### 4.7 Período falso: célula com menos de 2 px
- **O que é:** quando a célula tem menos de 2 px, as bordas se repetem rápido demais para os pixels do arquivo. O método de 4.2 devolve então um valor falso (*alias*): a célula `P` aparece como `P/(P−1)`. O dithering resolve a dúvida, porque o xadrez se repete a cada **2** células e ainda cabe na medida.
- **Quando usar:** sempre que houver céu, água ou sombra pontilhada na imagem, e sempre que o resultado de 4.2 ficar entre 2 e 6 px.
- **Como fazer:**
  1. calcule o espectro 2D do **brilho** (e não das bordas) em uma área pontilhada;
  2. um pico forte com `fx = fy = f` é a assinatura do xadrez; a célula mede `1 / (2·f)`;
  3. confira em 3 ou 4 áreas distantes: o valor tem de se repetir;
  4. leia o centro das células com esse `P`: no lugar certo, o pontilhado alterna célula a célula;
  5. se a célula tem **menos de 2 px**, não há informação para recuperar cada pixel. Trabalhe na metade da resolução: tire a média de blocos de 2×2 células, o que desfaz o pontilhado; quantize; e refaça o dithering com o seu próprio padrão.
- **Erro comum → detectar e corrigir:** céu regradeado com quadrados claros e escuros grandes, em tabuleiro. É moiré: o período está errado. Regra `CONV-MOIRE`; tente `P/(P−1)` e depois `P/2`.
- **Fonte:** medição própria (4.8) ; a relação `P/(P−1)` é a conta usual de *aliasing* (conhecimento geral, sem fonte aberta)

### 4.8 Exemplo medido: a referência `paisagem.png`
- **O que é:** uma imagem de cenário de terceiros, analisada com 4.2 e 4.7. É também um caso real em que o primeiro método falhou.
- **Quando usar:** como caso de teste do detector de grade.
- **Como fazer (o que medimos):**

| Medida | Valor |
|---|---|
| Tamanho do arquivo | 940 × 452 px |
| Cores únicas | 182.453 em 424.880 pixels; as 40 mais comuns cobrem só 13% |
| Só pelas bordas (4.2) | picos em 3, 6, 9 e 12 px; refinado para 3,18 px: **período falso**, pois 3,18 / 2,18 = 1,46 |
| Espectro do brilho (4.7) | pico em 0,342 ciclo por px nos dois eixos, igual no céu, no lago, na neve e na moita |
| Célula real | **1,46 px**, valor a que as duas medidas chegam (o xadrez se repete a cada 2,92 px) |
| Tela original estimada | cerca de 640 × 309 px |
| Prova | alternância do pontilhado no céu: 0,57 com 1,46 px, contra 0,07 com 3,18 px |
| Borda direita | faixa escura a partir de x ≈ 930; recorte antes |

  Caminho que funcionou no teste: recortar em x = 930; tirar a média de blocos de 2,924 px (2×2 células), o que dá **318 × 154 px**; quantizar para as 26 cores de `07_mapas_tiles.md` (7.2). O erro médio foi de 0,030 em OKLab, e o visual se manteve. Falta refazer à mão o dithering, os detalhes finos e os órfãos.
- **Erro comum → detectar e corrigir:** tratar o arquivo como pixel art limpa. Ele **reprova** nas regras de grade e de número de cores, porque foi redimensionado por fator quebrado, com interpolação. É um alvo de aparência, não um arquivo-fonte.
- **Fonte:** medição própria em `paisagem.png` (imagem externa, de autoria desconhecida, não incluída no repositório)

---

## 5. Limpeza depois da conversão

### 5.1 Fundir cores quase iguais
- **O que é:** juntar entradas da paleta que o olho não separa.
- **Quando usar:** logo depois de quantizar.
- **Como fazer:** calcule a distância em OKLab entre todos os pares; abaixo de **0,05**, mantenha a mais usada e troque a outra. Repita até não sobrar par. O limite vem de cinco paletas publicadas, em que a menor distância medida foi 0,051.
- **Erro comum → detectar e corrigir:** fundir a cor do olho ou de um brilho com a vizinha. Proteja cores usadas em áreas pequenas, mas de contraste alto.
- **Fonte:** https://pypi.org/project/proper-pixel-art/ (funde quase duplicadas) ; https://www.derekyu.com/makegames/pixelart2.html (cada cor precisa de identidade própria)

### 5.2 Remover órfãos e ilhas pequenas
- **O que é:** órfão é um pixel sem vizinho da mesma cor. Em conversão automática ele quase sempre é ruído.
- **Quando usar:** antes de desenhar contorno.
- **Como fazer:** 1) marque componentes de 1 e 2 px (vizinhança de 8); 2) troque cada um pela cor mais comum entre os vizinhos; 3) **não** toque em olhos, brilhos especulares, estrelas, pixels de AA e áreas de dithering.
- **Erro comum → detectar e corrigir:** limpar tudo e perder o brilho do olho. Use uma máscara de proteção e compare antes e depois a 100%.
- **Fonte:** https://pixeljoint.com/forum/forum_posts.asp?TID=11299

### 5.3 Regularizar contornos e degraus
- **O que é:** transformar a borda irregular da conversão em linhas com ritmo.
- **Quando usar:** na silhueta e nas linhas internas importantes.
- **Como fazer:** 1) extraia o contorno e meça o comprimento de cada degrau; 2) em retas, deixe degraus iguais ou com diferença máxima de 1 (2,2,3,2,2,3); 3) em curvas, faça os degraus crescerem ou diminuírem sem voltar atrás; 4) apague o canto em "L" que engrossa a linha.
- **Erro comum → detectar e corrigir:** resolver serrilhado com AA. Primeiro conserte os degraus; o AA vem depois e só por dentro. Detalhes em `01_fundamentos.md`.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Fundamentals2.gif ; https://pixeljoint.com/forum/forum_posts.asp?TID=11299

### 5.4 Refazer a luz em vez de herdar a da foto
- **O que é:** a foto traz luz difusa e gradientes que viram faixas sujas. Pixel art precisa de uma luz decidida.
- **Quando usar:** em personagens, objetos e qualquer peça que vá para o jogo.
- **Como fazer:** 1) separe a cor de cada material e pinte-a lisa; 2) escolha a direção da luz do projeto (por exemplo, alto à esquerda, um pouco à frente); 3) estime o volume pela distância à borda da máscara ou por um mapa de normais; 4) corte a luz em 3 a 5 faixas; 5) troque cada faixa pela cor correspondente da rampa; 6) reponha brilho e sombra projetada.
- **Erro comum → detectar e corrigir:** usar a distância à borda como se fosse a luz. Isso dá *pillow shading*, a sombra em anéis. A distância serve para estimar a **forma**; a luz vem do produto da normal com a direção da luz. Meça com `LUZ-PILLOW`.
- **Fonte:** https://pixeljoint.com/forum/forum_posts.asp?TID=11299 (pillow shading) ; https://ar5iv.labs.arxiv.org/html/2212.09692 (normais por distância à borda) ; a combinação dos passos é do projeto

### 5.5 Alfa binário
- **O que é:** cada pixel é totalmente opaco ou totalmente transparente.
- **Quando usar:** em todo sprite e tile. Meia transparência só em efeitos.
- **Como fazer:** alfa ≥ 128 vira 255; o resto vira 0. Depois confira se a borda não guardou a cor do fundo antigo: compare a cor dos pixels de borda com a do fundo removido.
- **Erro comum → detectar e corrigir:** a franja clara em volta do sprite. Troque os pixels de borda contaminados pela cor de contorno do material.
- **Fonte:** https://pypi.org/project/proper-pixel-art/ (corte em 50%) ; https://pixelparmesan.com/anti-aliasing-fundamentals-for-pixel-artists (AA dentro do sprite, semitransparência só em efeitos)

### 5.6 Passe final guiado, pixel a pixel
- **O que é:** a etapa em que alguém decide. Conversão automática entrega a base, não a arte.
- **Quando usar:** sempre, nas peças principais.
- **Como fazer:** nesta ordem: 1) olhos e rosto; 2) mãos e arma; 3) silhueta; 4) emendas entre materiais; 5) brilhos; 6) espelhe a imagem e veja em cinza para achar erros. Um artista relata cerca de **seis horas** de trabalho em uma peça de 200×200 feita a partir de imagem de IA.
- **Erro comum → detectar e corrigir:** corrigir detalhe em zoom de 800% e nunca voltar a 100%. Alterne as duas vistas.
- **Fonte:** https://pixelparmesan.com/blog/ai-and-the-future-of-pixel-art ; https://www.derekyu.com/makegames/pixelart.html

### 5.7 Redesenhar por cima da conversão
- **O que é:** guardar da conversão a silhueta, a proporção e as juntas, e repintar o miolo com rampas próprias.
- **Quando usar:** no personagem principal, quando o convertido ficou correto porém chapado: roupa de uma cor só, cabelo sem mechas, rosto sem expressão.
- **Como fazer:** 1) exporte a grade em texto com `dump`; 2) monte uma rampa de 3 a 5 tons por material, com a sombra fria e a luz quente; 3) repinte nesta ordem: olhos, boca, mechas do cabelo, dobras, bainhas e fivelas; 4) importe com `load` e confira a 100%; 5) refaça o esqueleto sobre o sprite repintado, em vez de reaproveitar o da versão convertida.
- **Erro comum → detectar e corrigir:** usar o recorte de partes antigo no desenho novo. A silhueta muda um pouco (9% dos pixels, num sprite de 130 px), e o que ficou fora do recorte se solta: no teste, uma mecha flutuava ao lado do ombro. Anime `idle` e `walk` e procure pixels que não acompanham a parte.
- **Fonte:** medido neste projeto, com um só personagem

---

## 6. Escalar e girar sem estragar

### 6.1 Ampliar por fator inteiro, sem filtro
- **O que é:** cada pixel vira um bloco k×k da mesma cor.
- **Quando usar:** só para mostrar ou publicar. Guarde o arquivo 1:1.
- **Como fazer:** k = 2, 3, 4…, com vizinho mais próximo. Nunca 250% ou 193,5%.
- **Erro comum → detectar e corrigir:** ampliar arte já ampliada e perder a conta. Rode 4.1 e volte ao 1:1 antes.
- **Fonte:** https://www.derekyu.com/makegames/pixelart.html ; https://www.slynyrd.com/blog/2018/5/16/pixelblog-5-back-to-basics

### 6.2 Scale2x (EPX)
- **O que é:** dobra o tamanho e arredonda diagonais **sem criar cor nova**.
- **Quando usar:** para dar partida em uma versão maior, que depois será corrigida à mão.
- **Como fazer:** para o pixel `E`, com `B` acima, `D` à esquerda, `F` à direita e `H` abaixo:

```
se B ≠ H e D ≠ F:
    E0 = (D == B) ? D : E      E1 = (B == F) ? F : E
    E2 = (D == H) ? D : E      E3 = (H == F) ? F : E
senão: E0 = E1 = E2 = E3 = E
```

- **Erro comum → detectar e corrigir:** usar em sprite com dithering: o xadrez vira manchas. Aplique só em áreas lisas ou refaça o padrão.
- **Fonte:** https://www.scale2x.it/algorithm

### 6.3 Scale3x e Scale4x
- **O que é:** a mesma família para 3× (regra própria de 3×3) e 4× (Scale2x aplicado duas vezes).
- **Quando usar:** nas mesmas situações de 6.2.
- **Como fazer:** siga a tabela de regras da página; para 4×, rode 2× duas vezes.
- **Erro comum → detectar e corrigir:** publicar o resultado como arte nova. A resolução subiu, mas não há mais informação. Reduza por 2 e compare: se for igual ao original, falta o trabalho manual (6.6).
- **Fonte:** https://www.scale2x.it/algorithm

### 6.4 Girar com RotSprite
- **O que é:** rotação que evita o serrilhado do vizinho mais próximo e não inventa cores.
- **Quando usar:** em armas, projéteis e destroços giratórios. Para membros de personagem, prefira redesenhar.
- **Como fazer:** no código do Aseprite: aplique Scale2x três vezes (8×), gire nessa escala e reduza de volta. A descrição da Wikipédia acrescenta que o original trata cores **parecidas** como iguais, pode escolher o deslocamento que evita pixels de fronteira e, no fim, pode restaurar detalhes de 1 px.
- **Erro comum → detectar e corrigir:** girar várias vezes o quadro já girado. Parta sempre do original. Depois, corrija os degraus da borda.
- **Fonte:** https://raw.githubusercontent.com/aseprite/aseprite/main/src/doc/algorithm/rotsprite.cpp ; https://en.wikipedia.org/wiki/Pixel-art_scaling_algorithms

### 6.5 Filtros de emulador não servem para a arte-fonte
- **O que é:** hqx, xBR, 2xSaI e parecidos suavizam a imagem na tela, e vários criam cores intermediárias.
- **Quando usar:** só como opção de exibição para o jogador, nunca no arquivo.
- **Como fazer:** se quiser oferecer, aplique como filtro de tela sobre a imagem pronta.
- **Erro comum → detectar e corrigir:** a arte com aspecto de "pintura a óleo" e o dobro de cores. Volte ao original.
- **Fonte:** https://en.wikipedia.org/wiki/Pixel-art_scaling_algorithms ; https://www.mdpi.com/2076-3417/16/5/2314

### 6.6 Mudar de resolução é redesenhar
- **O que é:** o automático dá o rascunho; o tamanho novo exige decisões novas.
- **Quando usar:** ao passar um personagem de 32 para 48 px, ou ao unificar pacotes de arte.
- **Como fazer:** **para menor:** reduza, conserte silhueta e contorno, corte detalhes, refaça sombra e dithering. **Para maior:** amplie, procure os blocos quadrados, redesenhe as linhas quebradas e só então acrescente detalhe.
- **Erro comum → detectar e corrigir:** misturar sprites em densidades diferentes na mesma tela. Todos devem ter o mesmo tamanho de pixel (`ESCALA-DENSIDADE`).
- **Fonte:** https://saint11.art/img/pixel-tutorials/Resizing.gif

---

## 7. Animação

### 7.1 Uma grade e uma paleta para todos os quadros
- **O que é:** detectar a grade e montar a paleta uma vez, para a sequência inteira.
- **Quando usar:** ao converter vídeo, GIF ou quadros de captura de movimento.
- **Como fazer:** 1) junte os quadros em uma imagem só para calcular a grade e a paleta; 2) aplique ambas em cada quadro; 3) alinhe pelo ponto de apoio (pé ou quadril); 4) no PIA, comece cada quadro com as regiões do anterior (ideia do projeto, a testar).
- **Erro comum → detectar e corrigir:** cores que "piscam" entre quadros. Compare os conjuntos de cores: se um quadro tem cor que os outros não têm, a paleta foi calculada por quadro.
- **Fonte:** https://pypi.org/project/proper-pixel-art/

### 7.2 Dithering que não treme
- **O que é:** o padrão ordenado depende só da posição, então fica parado entre quadros. A difusão de erro muda inteira a cada alteração.
- **Quando usar:** em qualquer animação ou câmera em movimento.
- **Como fazer:** use Bayer ancorado: no **objeto**, para sprites; no **cenário**, para fundos. Não ancore na tela se o objeto anda.
- **Erro comum → detectar e corrigir:** fervura de pixels em área parada. Conte os pixels que mudam onde nada se moveu: o certo é zero.
- **Fonte:** https://en.wikipedia.org/wiki/Ordered_dithering (menos tremor que a difusão de erro) ; a ancoragem no objeto é conhecimento geral, sem fonte aberta

### 7.3 Cabeça em bloco nos ciclos
- **O que é:** parado, andando e correndo, a cabeça só se desloca em pixels inteiros. O giro fica fixo no ciclo, e o rosto sai idêntico em todos os quadros.
- **Quando usar:** em todo ciclo com rosto visível. Em golpe, use a 7.4.
- **Como fazer:** 1) tire a média do giro da cabeça no ciclo; 2) se ele varia menos de 9 graus, fixe-o na média, ou em zero quando a média é menor que 12; 3) arredonde a posição **na tela**, já com a inclinação da câmera, e não a do espaço 3D.
- **Erro comum → detectar e corrigir:** a boca parece falar. Compare o rosto entre os quadros: qualquer pixel diferente é reamostragem.
- **Fonte:** medido neste projeto: com o arredondamento errado, o rosto parado saía de 76% a 90% igual ao desenho

### 7.4 Cabeça em passos de 15 graus nos golpes
- **O que é:** fora dos ciclos, a cabeça inclina em saltos de 15 graus, com cerca de 60% da amplitude do movimento original.
- **Quando usar:** em golpe, magia, dano e pulo. Na queda, mantenha os passos com a amplitude inteira. No rolamento e no golpe giratório, deixe girar livre.
- **Como fazer:** 1) separe o giro no plano da tela do resto; 2) multiplique por 0,6 e arredonde ao múltiplo de 15; 3) descarte até 25 graus do giro que sai do plano, que só achata o rosto; 4) acima de 50 graus, não reduza.
- **Erro comum → detectar e corrigir:** giro de 3 a 7 graus. Não se nota como pose e já rasga os olhos, porque metade das linhas do rosto pula 1 pixel. Se o rosto muda e a pose não, o giro é pequeno demais: zere-o.
- **Fonte:** medido neste projeto; os valores foram escolhidos olhando 24 ações de uma personagem de 130 px

### 7.5 Nada cruza o rosto
- **O que é:** no golpe, arma, braço e antebraço abrem o ângulo até passar ao lado da cabeça.
- **Quando usar:** em ataque e magia vistos de frente ou em três quartos. Não vale para bloqueio, arco e besta, em que a mão junto do rosto é a própria pose, nem para golpe giratório.
- **Como fazer:** 1) trate a cabeça como um círculo na tela; 2) se o osso ou a lâmina corta o círculo, gire-o até a tangente; 3) escolha o lado mais próximo, e para o braço o lado do próprio ombro; 4) desenhe o rastro do golpe atrás da cabeça.
- **Erro comum → detectar e corrigir:** o clipe 3D está certo e o quadro não se lê: a lâmina de 3 px tapa os dois olhos. Veja o quadro de preparo a 100%; se não dá para dizer para onde o personagem olha, abra o ângulo.
- **Fonte:** medido neste projeto; a prioridade do rosto é prática comum, sem fonte aberta

### 7.6 Pedaço de mão solto
- **O que é:** a mão que passa por trás do corpo reaparece como alguns pixels de pele entre as pernas ou ao lado da coxa. A geometria está certa e o desenho, errado: sem o braço ligado, aquilo não se lê como mão.
- **Quando usar:** ao conferir todo ciclo de caminhada, corrida, queda e rolamento.
- **Como fazer:** 1) braço livre que recua vai inteiro para trás do tronco e das pernas; 2) marque os grupos de pixels do braço que não tocam o próprio braço; 3) apague os que estão cercados pelas pernas ou são finos demais para ler; 4) refaça esses pixels com o que havia atrás. Não aplique na mão que segura algo: o cabo separa os dedos do resto.
- **Erro comum → detectar e corrigir:** nota 100 no `lint` com a lasca lá: nenhuma regra de pixel percebe. Só olhando quadro a quadro.
- **Fonte:** medido neste projeto, com uma personagem de mãos livres em 24 ações

---

## 8. Medir o resultado

### 8.1 Reversibilidade, tamanho de bloco e perda de cor
- **O que é:** três medidas que dizem se uma imagem ampliada é pixel art íntegra.
- **Quando usar:** no fim da conversão e em testes automáticos.
- **Como fazer:** **reversibilidade:** reduza por `k` e amplie; tem de ser idêntica. **Consistência de bloco:** porcentagem de blocos k×k com uma única cor; o alvo é 100%. **Perda de cor:** cores do original que sumiram, mais cores novas que surgiram; o alvo é 0.
- **Erro comum → detectar e corrigir:** reescalar 42 → 56 px (1,33×) e tentar voltar. Não há volta: parte das linhas se duplicou e parte não. Peça o arquivo original.
- **Fonte:** https://www.mdpi.com/2076-3417/16/5/2314

### 8.2 Erro de cor contra a imagem de entrada
- **O que é:** a soma das distâncias em Lab entre a saída e a entrada, para comparar métodos com o mesmo tamanho e as mesmas K cores.
- **Quando usar:** para escolher entre duas configurações do conversor.
- **Como fazer:** amplie a saída, some as distâncias por pixel e compare. No artigo, o PIA teve erro 47% menor que o caminho "vizinho mais próximo" e 83,5% menor que o "bicúbico".
- **Erro comum → detectar e corrigir:** otimizar só esse número. Ele não enxerga silhueta nem legibilidade. Use junto com o teste visual a 100% e com as regras de linha e de luz.
- **Fonte:** https://cragl.cs.gmu.edu/pixelate/pixelated_image_abstraction-journal.pdf

---

## Fontes

Abertas e usadas neste arquivo:

- Gerstner et al., PIA, páginas do projeto: https://pixl.cs.princeton.edu/pubs/Gerstner_2012_PIA/index.php e https://cragl.cs.gmu.edu/pixelate/
- Artigo de 2012 (PDF): https://pixl.cs.princeton.edu/pubs/Gerstner_2012_PIA/Gerstner_2012_PIA_small.pdf
- Dissertação de Gerstner (PDF): https://cragl.cs.gmu.edu/pixelate/gerstner_thesis.pdf
- Versão estendida com restrições do usuário (PDF, lida em parte): https://cragl.cs.gmu.edu/pixelate/pixelated_image_abstraction-journal.pdf
- Öztireli e Gross, 2015 (PDF, lido em parte): https://www.cl.cam.ac.uk/~aco41/Files/Sig15PerceptualDownscaling.pdf
- Kopf et al., 2013 (só o resumo): https://history.siggraph.org/?p=208338
- Detecção de grade e métricas: https://www.mdpi.com/2076-3417/16/5/2314 ; https://pypi.org/project/proper-pixel-art/ ; https://github.com/theamusing/perfectPixel ; https://github.com/Hugo-Dz/spritefusion-pixel-snapper ; https://dev.to/handsupmin/why-ai-pixel-art-looks-fake-and-how-i-turned-it-into-real-pixel-art-5b1b
- Escala e rotação: https://www.scale2x.it/algorithm ; https://en.wikipedia.org/wiki/Pixel-art_scaling_algorithms ; https://raw.githubusercontent.com/aseprite/aseprite/main/src/doc/algorithm/rotsprite.cpp
- Cor e dithering: https://bottosson.github.io/posts/oklab/ ; https://en.wikipedia.org/wiki/Ordered_dithering ; http://danfessler.com/blog/hd-index-painting-in-photoshop
- Prática de artistas: https://pixeljoint.com/forum/forum_posts.asp?TID=11299 ; https://www.derekyu.com/makegames/pixelart.html ; https://www.derekyu.com/makegames/pixelart2.html ; https://www.slynyrd.com/blog/2018/5/16/pixelblog-5-back-to-basics ; https://pixelparmesan.com/blog/choosing-the-right-resolution-for-your-pixel-art ; https://pixelparmesan.com/blog/ai-and-the-future-of-pixel-art ; https://pixelparmesan.com/anti-aliasing-fundamentals-for-pixel-artists ; https://saint11.art/img/pixel-tutorials/Fundamentals2.gif ; https://saint11.art/img/pixel-tutorials/Resizing.gif
- Normais em sprites: https://ar5iv.labs.arxiv.org/html/2212.09692

## O que ficou de fora

- **Artigo completo de Kopf (2013):** o site do autor não respondeu. Só o resumo foi lido, então não há constantes nem pseudocódigo.
- **PIA:** o valor de ε e o limite que separa os subgrupos de cor não foram confirmados. Estão no código-fonte publicado, que não foi lido.
- **Página do RotSprite no Sega Retro:** bloqueou o acesso automático. A descrição vem do código do Aseprite e da Wikipédia, que diferem em detalhes.
- **Conversores com rede neural** treinados para pixel art não foram pesquisados.
- **Estimativa automática de volume e pose a partir da foto** (para refazer a luz) aparece só como ideia; faltam testes.
- **Limites marcados como heurística** ainda não foram calibrados com um conjunto de imagens.
