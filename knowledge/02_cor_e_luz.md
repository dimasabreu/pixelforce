# 02 — Cor e luz

Regra que resume o arquivo: **escolha primeiro o brilho, depois o matiz, e uma única direção de luz para a cena inteira**. Quase todo sprite "sem vida" tem um destes três erros: pouca diferença de brilho, rampa sem mudança de matiz ou luz sem direção.

Como ler as marcações:

- **Fonte** traz só página que foi aberta.
- **(heurística do projeto)** é um limite numérico escolhido por nós, a calibrar.
- **(medição própria)** foi calculado por nosso script sobre paletas publicadas.
- **(conhecimento geral, sem fonte aberta)** é prática comum não confirmada em página lida.
- Os códigos em maiúsculas são regras do `rules.json`.

Termos: **rampa** é a sequência de tons de um material, do escuro ao claro. **Matiz** é a cor em si (0–360°). **L** é o brilho percebido no espaço OKLab, de 0 a 1.

---

## 1. Cor

### 1.1 Brilho percebido vem antes do matiz
- **O que é:** o olho lê forma e profundidade pelo brilho. O "V" do HSV não serve para isso: amarelo e azul com o mesmo V têm brilhos percebidos bem diferentes.
- **Quando usar:** sempre que ordenar uma rampa, comparar cores ou quantizar.
- **Como fazer:** converta para OKLab e use o L.

```
linear(c) = c ≤ 0,04045 ? c/12,92 : ((c+0,055)/1,055)^2,4      # c de 0 a 1 (sRGB)
l = 0.4122214708 R + 0.5363325363 G + 0.0514459929 B
m = 0.2119034982 R + 0.6806995451 G + 0.1073969566 B
s = 0.0883024619 R + 0.2817188376 G + 0.6299787005 B
l' = ∛l ; m' = ∛m ; s' = ∛s
L = 0.2104542553 l' + 0.7936177850 m' − 0.0040720468 s'
a = 1.9779984951 l' − 2.4285922050 m' + 0.4505937099 s'
b = 0.0259040371 l' + 0.7827717662 m' − 0.8086757660 s'
```

  Distância entre duas cores = distância euclidiana em (L, a, b). Croma = √(a² + b²).
- **Erro comum → detectar e corrigir:** uma rampa que parece certa em cores e embaralhada em cinza. Teste com `COR-RAMPA-MONOTONA` e reordene pelo L.
- **Fonte:** https://bottosson.github.io/posts/oklab/ (matrizes) ; https://pixelparmesan.com/blog/color-theory-for-pixel-artists-its-all-relative ; a conversão sRGB → linear é conhecimento geral, sem fonte aberta

### 1.2 Montar uma rampa com números
- **O que é:** gerar os tons de um material a partir de uma cor média.
- **Quando usar:** ao criar material novo ou completar uma paleta.
- **Como fazer:** 1) escolha a cor do **meio**, a mais viva que você aceita; 2) ande para os dois lados girando o matiz: a receita de Slynyrd usa 9 tons com **+20° por tom**, e ele diz que 20° é perto do máximo que usa; 3) o brilho sempre sobe e quase nunca começa em 0; 4) a saturação tem pico no meio e nunca chega a 0 nem a 100; 5) os passos de saturação são maiores nas pontas, e os de brilho encolhem perto de 100%.

  Ponto de partida para 5 tons (heurística do projeto):

| Tom | Matiz | S | V |
|---|---|---|---|
| sombra funda | base − 40° | 45% | 25% |
| sombra | base − 20° | 58% | 45% |
| médio | base | 65% | 66% |
| luz | base + 15° | 50% | 85% |
| brilho | base + 30° | 28% | 97% |

  O sinal do giro acompanha o material: a luz vai para o amarelo e a sombra vai para o azul ou roxo, pelo caminho mais curto na roda de cores.
- **Erro comum → detectar e corrigir:** a "rampa reta", que só muda o brilho. Some a variação de matiz: abaixo de 15° no total, gire mais (`COR-RAMPA-MATIZ`).
- **Fonte:** https://www.slynyrd.com/blog/2018/1/10/pixelblog-1-color-palettes

### 1.3 Quanto variar o matiz: números medidos
- **O que é:** valores reais de rampas publicadas, para calibrar o gerador.
- **Quando usar:** ao conferir se uma rampa criada está dentro do que artistas usam.
- **Como fazer:** compare com a tabela. Δmatiz é HSV por passo; ΔL é OKLab por passo.

| Rampa (paleta) | Cores, do escuro ao claro | Δ matiz por passo | Δ L por passo |
|---|---|---|---|
| Quente (Sweetie 16) | 5d275d b13e53 ef7d57 ffcd75 | +49°, +26°, +23° | 0,16 / 0,18 / 0,16 |
| Verde (Sweetie 16) | 257179 38b764 a7f070 | −45°, −47° | 0,19 / 0,19 |
| Azul (Sweetie 16) | 29366f 3b5dc9 41a6f6 73eff7 | −3°, −19°, −23° | 0,16 / 0,19 / 0,18 |
| Pele (Endesga 32) | 733e39 b86f50 e4a672 ead4aa | +13°, +9°, +12° | 0,19 / 0,16 / 0,11 |
| Folhagem (Endesga 32) | 193c3e 265c42 3e8948 63c74d | −32°, −23°, −19° | 0,10 / 0,14 / 0,18 |
| Fogo (Endesga 32) | a22633 e43b44 f77622 feae34 fee761 | +3°, +27°, +13°, +15° | 0,14 / 0,10 / 0,10 / 0,11 |
| Água (Endesga 32) | 124e89 0099db 2ce8f5 | −12°, −14° | 0,23 / 0,20 |
| Madeira (DB32) | 45283c 663931 8f563b d9a066 eec39a | +50°, +10°, +11°, −1° | 0,08 / 0,11 / 0,24 / 0,10 |

  Resumo: passo de brilho entre **0,08 e 0,24** (o Game Boy, com 4 tons, chega a 0,28); passo de matiz típico entre **10° e 50°**; a luz caminha para o amarelo (ou para o ciano, nos azuis).
- **Erro comum → detectar e corrigir:** aplicar o mesmo giro a tudo. Pele usa giros pequenos (9° a 13°); o fundo do poço da sombra aceita saltos grandes (até 50°).
- **Fonte:** medição própria sobre https://lospec.com/palette-list/sweetie-16.json , https://lospec.com/palette-list/endesga-32.json e https://lospec.com/palette-list/dawnbringer-32.json

### 1.4 Curva de saturação
- **O que é:** a saturação sobe da sombra ao meio-tom e cai na luz.
- **Quando usar:** em todo material opaco. Exceções: fogo, neon, magia e metal.
- **Como fazer:** ponha o pico no segundo ou terceiro tom. Nos **verdes** isso não se confirma: em Endesga 32, DB32 e Sweetie 16, o verde mais claro é o mais saturado (medição própria). Lembre que cada matiz tem seu auge em um brilho próprio: o amarelo é mais vivo claro, o vermelho no médio e o azul no escuro.
- **Erro comum → detectar e corrigir:** luz muito saturada, que "queima". Conte cores com S > 90% e V > 90% juntas (`COR-SV-ALTOS`) e baixe a saturação das claras.
- **Fonte:** https://www.slynyrd.com/blog/2018/1/10/pixelblog-1-color-palettes ; https://pixelparmesan.com/blog/color-theory-for-pixel-artists-its-all-relative

### 1.5 Economia de paleta: tons compartilhados e cinza-ponte
- **O que é:** rampas diferentes dividem as mesmas cores nas pontas, e um cinza neutro liga materiais que não se falam.
- **Quando usar:** sempre que a paleta passar do orçamento.
- **Como fazer:** 1) uma única sombra funda para todos os materiais; 2) um único tom mais claro; 3) nos médios, um cinza que sirva a duas rampas. Um cinza cercado por laranja parece azulado; cercado por azul, parece quente. Por isso ele faz papel de duas cores.
- **Erro comum → detectar e corrigir:** uma cor que "fura" a imagem por não pertencer a nenhuma rampa. Se uma cor não é vizinha de outra em nenhuma rampa, integre-a ou remova-a.
- **Fonte:** https://pixeljoint.com/forum/forum_posts.asp?TID=11299 ; https://pixelparmesan.com/blog/color-theory-for-pixel-artists-its-all-relative

### 1.6 Quantas cores usar
- **O que é:** o orçamento de cores por peça.
- **Quando usar:** antes de pintar ou converter.
- **Como fazer:** defina o teto e só suba se faltar informação, não por gosto.

| Peça | Cores | Base |
|---|---|---|
| Treino e estudo | cerca de 5 | recomendação de Slynyrd para iniciantes |
| Item de 16×16 | até 6 | referência de Slynyrd para itens |
| Personagem de 16–32 px | 8 a 12 | heurística do projeto |
| Personagem de 48–64 px | 12 a 16 | heurística do projeto |
| Cenário inteiro | 15 a 16 | fundos de 192×144 do Pixelblog 62 |
| Cenário detalhado, como a referência do projeto | 24 a 32 | 26 bastaram no nosso teste (`07_mapas_tiles.md`, 7.2) |

- **Erro comum → detectar e corrigir:** somar cor para resolver forma. Se a peça não se lê com 5 tons, o problema é silhueta ou brilho.
- **Fonte:** https://www.slynyrd.com/blog/2018/7/14/pixelblog-7-developing-style ; https://www.slynyrd.com/blog/2019/12/21/pixelblog-24-items ; https://www.slynyrd.com/blog/2026/5/27/pixelblog-62-landscape-backgrounds

### 1.7 Paletas prontas, com os códigos
- **O que é:** conjuntos publicados que já têm rampas equilibradas.
- **Quando usar:** no início de um projeto, em protótipo e em teste do conversor.
- **Como fazer:** adote uma inteira ou recorte rampas dela. Valores conferidos com os arquivos do Lospec:
  - **PICO-8 (16):** 000000 1D2B53 7E2553 008751 AB5236 5F574F C2C3C7 FFF1E8 FF004D FFA300 FFEC27 00E436 29ADFF 83769C FF77A8 FFCCAA. Vibrante e contrastada, boa para arcade.
  - **DawnBringer 16:** 140c1c 442434 30346d 4e4a4e 854c30 346524 d04648 757161 597dce d27d2c 8595a1 6daa2c d2aa99 6dc2ca dad45e deeed6. Natural, boa para RPG.
  - **DawnBringer 32:** 000000 222034 45283c 663931 8f563b df7126 d9a066 eec39a fbf236 99e550 6abe30 37946e 4b692f 524b24 323c39 3f3f74 306082 5b6ee1 639bff 5fcde4 cbdbfc ffffff 9badb7 847e87 696a6a 595652 76428a ac3232 d95763 d77bba 8f974a 8a6f30. Uso geral.
  - **Endesga 32:** be4a2f d77643 ead4aa e4a672 b86f50 733e39 3e2731 a22633 e43b44 f77622 feae34 fee761 63c74d 3e8948 265c42 193c3e 124e89 0099db 2ce8f5 ffffff c0cbdc 8b9bb4 5a6988 3a4466 262b44 181425 ff0044 68386c b55088 f6757a e8b796 c28569. Quente e saturada, com cinzas azulados.
  - **Sweetie 16:** 1a1c2c 5d275d b13e53 ef7d57 ffcd75 a7f070 38b764 257179 29366f 3b5dc9 41a6f6 73eff7 f4f4f4 94b0c2 566c86 333c57. Rampas com giro forte de matiz.
  - **Game Boy (bgb):** 081820 346856 88c070 e0f8d0.
  - **Commodore 64:** 000000 626262 898989 adadad ffffff 9f4e44 cb7e75 6d5412 a1683c c9d487 9ae29b 5cab5e 6abfc6 887ecb 50459b a057a3.
  - **ZX Spectrum:** 000000 0000d8 0000ff d80000 ff0000 d800d8 ff00ff 00d800 00ff00 00d8d8 00ffff d8d800 ffff00 d8d8d8 ffffff.
- **Erro comum → detectar e corrigir:** misturar duas paletas prontas no mesmo jogo. Junte as duas, funda as cores a menos de 0,05 (OKLab) e publique uma paleta única.
- **Fonte:** https://lospec.com/palette-list/pico-8.json ; https://lospec.com/palette-list/dawnbringer-16.json ; https://lospec.com/palette-list/dawnbringer-32.json ; https://lospec.com/palette-list/endesga-32.json ; https://lospec.com/palette-list/sweetie-16.json ; https://lospec.com/palette-list/nintendo-gameboy-bgb.json ; https://lospec.com/palette-list/commodore64.json ; https://lospec.com/palette-list/zx-spectrum.json (os comentários de uso são nossos)

### 1.8 Limites de console, para imitar um estilo
- **O que é:** as regras de cor do hardware antigo. São elas que dão o "cheiro" de cada época.
- **Quando usar:** quando o estilo pedido é 8-bit, Game Boy ou 16-bit.
- **Como fazer:** ative a restrição no validador.

| Aparelho | Cores possíveis | Na tela | Por sprite ou bloco |
|---|---|---|---|
| Atari 2600 | 128 (NTSC) / 104 (PAL) | — | — |
| NES | 54 úteis (há fontes que citam de 52 a 55) | 25 (13 no fundo + 12 nos sprites) | 3 por área de 16×16 + fundo; sprite com 3 + transparência |
| Game Boy | 4 tons | 4 | sprite com 3 + transparência |
| Game Boy Color | 32.768 | até 56 | 8 paletas de 4 no fundo, 8 de 3 nos sprites |
| Master System | 64 | 32 | — |
| Mega Drive | 512 | 61 | 4 linhas de 16 |
| Super Nintendo | 32.768 | 256 | paletas de 15 + transparência |
| Game Boy Advance | 32.768 | — | — |

- **Erro comum → detectar e corrigir:** usar a paleta do NES sem o limite por bloco. A cor fica certa, mas o jogo não parece NES. Rode `COR-CONSOLE-NES`.
- **Fonte:** https://en.wikipedia.org/wiki/List_of_video_game_console_palettes (a página traz avisos de citação pendente; confira antes de afirmar algo como fato histórico)

### 1.9 Contraste e teste do cinza
- **O que é:** ver a imagem sem cor para conferir se a leitura se sustenta só no brilho.
- **Quando usar:** ao terminar cada sprite e ao juntar personagem e cenário.
- **Como fazer:** 1) troque cada cor por um cinza de mesmo L; 2) aperte os olhos ou reduza a 50%; 3) a figura precisa se destacar do fundo em pelo menos 70% do contorno, com diferença de L ≥ 0,12 (heurística do projeto).
- **Erro comum → detectar e corrigir:** vermelho sobre verde de mesmo brilho: ótimo em cores, invisível em cinza. Mude o brilho de um deles. Regra `COR-TESTE-CINZA`.
- **Fonte:** https://www.derekyu.com/makegames/pixelart.html ; https://pixeljoint.com/forum/forum_posts.asp?TID=11299

### 1.10 Temperatura é relativa
- **O que é:** luz quente pede sombra relativamente fria, e luz fria pede sombra relativamente quente. "Frio" quer dizer mais frio **que a luz**, não necessariamente azul.
- **Quando usar:** ao escolher a sombra de qualquer material.
- **Como fazer:** ao ar livre, luz amarelada e sombra puxada para o azul ou roxo. À luz do luar, inverta: luz azulada e sombra puxada para o roxo quente. Em interiores com fogo, a luz é laranja e a sombra, roxa ou azul-escura.
- **Erro comum → detectar e corrigir:** sombra feita com preto por cima. Compare o matiz da sombra com o do tom médio: se for igual, gire de 10° a 30°.
- **Fonte:** https://pixelparmesan.com/blog/color-theory-for-pixel-artists-its-all-relative ; https://androidarts.com/pixtut/pixelart.htm

### 1.11 Principal, secundária e destaque
- **O que é:** divisão de área que dá hierarquia: uma cor domina, outra apoia e uma terceira, rara, chama a atenção.
- **Quando usar:** em personagem, cenário e interface.
- **Como fazer:** principal com a maior parte da área; destaque com **10 a 20%**; secundária com o resto. Ponha o destaque no ponto de interesse. Na referência do projeto, o cor-de-rosa das cerejeiras faz esse papel contra os cinzas-azulados.
- **Erro comum → detectar e corrigir:** destaque por toda parte. Meça a área (`COR-ACENTO`) e troque o excesso por tom neutro.
- **Fonte:** https://pixelparmesan.com/blog/color-theory-for-pixel-artists-its-all-relative

### 1.12 Sem cor "pura" de objeto
- **O que é:** a cor de um objeto muda com a luz da cena. Grama à noite não é verde de dia escurecido.
- **Quando usar:** ao reaproveitar sprites em cenas com outra iluminação.
- **Como fazer:** misture todas as cores da peça com a cor da luz: de 10% a 25% em cenas suaves e de 30% a 50% em cenas de cor forte (heurística do projeto). Depois encaixe na paleta.
- **Erro comum → detectar e corrigir:** personagem que parece recortado e colado. Compare a média de matiz da peça com a do cenário e aumente a mistura.
- **Fonte:** https://www.derekyu.com/makegames/pixelart2.html ; os percentuais são heurística do projeto

---

## 2. Luz

### 2.1 Fixar a direção da luz antes de pintar
- **O que é:** uma decisão única para a cena: de onde vem a luz principal e a que altura.
- **Quando usar:** no primeiro passo de qualquer peça ou conversão.
- **Como fazer:** a escolha mais comum é **alto e à esquerda ou à direita, um pouco à frente**. O vetor abaixo aponta **do objeto para a luz**, com x para a direita, y para baixo e z para quem vê:

| Luz | Vetor (x, y, z) | Uso |
|---|---|---|
| Alto à esquerda, frontal | (−0,50; −0,50; 0,71) | padrão do projeto |
| Direto de cima | (0; −0,80; 0,60) | tiles e sprites que serão espelhados |
| Baixa e lateral (fim de tarde) | (−0,85; −0,25; 0,46) | cena dramática |
| Por trás | (−0,40; −0,55; −0,73) | contraluz e silhueta |
| De baixo | (0; 0,70; 0,71) | terror, magia sombria |

  Intensidade: `I = ambiente + (1 − ambiente) · max(0, n · luz)`, com ambiente entre 0,15 e 0,35. Para 4 tons, corte em 0,30 / 0,55 / 0,85. Números do projeto, a calibrar.
- **Erro comum → detectar e corrigir:** cada sprite com uma luz. Meça o vetor entre a massa escura e a clara (`LUZ-DIRECAO`) e repinte quem desviar mais de 45°.
- **Fonte:** https://www.slynyrd.com/blog/2018/6/15/pixelblog-6-light-and-shadow ; https://androidarts.com/pixtut/pixelart.htm ; https://www.derekyu.com/makegames/pixelart.html

### 2.2 Comprimir as partes da luz em 3 a 5 tons
- **O que é:** um volume real tem centro de luz, meio-tom, terminador (a fronteira da sombra), sombra própria, luz rebatida e brilho. Em pixel art não cabem todos.
- **Quando usar:** ao decidir quantos tons cada material terá.
- **Como fazer:** com **3 tons**: luz, médio e sombra. Com **4**: acrescente brilho ou sombra funda. Com **5**: os dois. Junte terminador com sombra própria, e centro de luz com meio-tom.
- **Erro comum → detectar e corrigir:** seis faixas finas de 1 px em um braço de 4 px. Se a faixa média tem menos de 2 px de largura, corte tons.
- **Fonte:** https://pixelparmesan.com/blog/color-theory-for-pixel-artists-its-all-relative ; https://saint11.art/img/pixel-tutorials/Shading.gif

### 2.3 Distância entre luz e sombra
- **O que é:** quanto o brilho cai do lado iluminado para o lado escuro.
- **Quando usar:** ao escolher os dois tons principais do material.
- **Como fazer:** numa escala de brilho de 1 a 10, use cerca de **5 passos** entre luz e sombra sob sol forte, e menos com névoa ou muita luz rebatida. Sob sol, um objeto preto iluminado pode ficar mais claro que um branco na sombra.
- **Erro comum → detectar e corrigir:** "medo de escurecer". Se L varia menos de 0,45 em um personagem (`LUZ-FAIXA-VALOR`), abra a faixa.
- **Fonte:** https://pixelparmesan.com/blog/color-theory-for-pixel-artists-its-all-relative

### 2.4 Sombra própria e sombra projetada
- **O que é:** a própria fica no lado do objeto que a luz não alcança. A projetada é a que o objeto lança sobre outra superfície.
- **Quando usar:** em toda peça com mais de um volume.
- **Como fazer:** borda da projetada **dura**; borda da própria **mais suave**, com uma faixa intermediária. A projetada segue a forma de quem **recebe**: dobra no degrau e curva no cilindro.
- **Erro comum → detectar e corrigir:** as duas com o mesmo tom e a mesma borda, o que funde os volumes. Deixe a projetada um tom mais escura junto ao ponto de contato.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Shading.gif

### 2.5 Construir a sombra projetada
- **O que é:** um método geométrico simples que serve a qualquer câmera.
- **Quando usar:** em mapas, isométrico e cenas com vários objetos.
- **Como fazer:** 1) dos cantos da base do objeto, trace linhas **paralelas** na direção oposta à luz; 2) dê a todas o mesmo comprimento: `comprimento = altura / tan(elevação da luz)`; 3) ligue as pontas; 4) preencha com um tom único. Luz mais alta, sombra mais curta. No isométrico, uma sombra horizontal alinhada à grade é a mais limpa. Para lâmpada ou tocha, trace duas retas da fonte até as bordas do objeto.
- **Erro comum → detectar e corrigir:** sombras em ângulos diferentes na mesma cena. Regra `LUZ-SOMBRA-PROJETADA`.
- **Fonte:** https://pixelparmesan.com/blog/fundamentals-of-isometric-pixel-art ; https://saint11.art/img/pixel-tutorials/Darkness.gif ; a fórmula da tangente é conhecimento geral, sem fonte aberta

### 2.6 Luz de preenchimento e luz rebatida
- **O que é:** a sombra não é preta porque o céu e o chão devolvem luz.
- **Quando usar:** na borda do lado escuro, em especial em metal, pele e pedra clara.
- **Como fazer:** ponha um tom **mais claro que a sombra, mas mais escuro que o meio-tom**, em faixa de 1 a 2 px perto da borda oposta à luz. Tinja com a cor do chão ou do céu.
- **Erro comum → detectar e corrigir:** rebatida tão clara quanto a luz principal, o que achata o volume. Exija `L_rebatida < L_médio`.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Shading.gif ; https://saint11.art/img/pixel-tutorials/IlluminationTechniques.gif

### 2.7 Contraluz (rim light)
- **O que é:** um fio claro na borda, vindo de uma fonte atrás do objeto. Separa a figura do fundo.
- **Quando usar:** em cena escura, chefe, silhueta e entrada dramática.
- **Como fazer:** 1) escolha a borda voltada para a fonte de trás; 2) pinte 1 px com a cor dessa fonte, em trechos interrompidos; 3) escureça o miolo. No contraluz total (*contre-jour*), a figura vira silhueta e só o fio aparece.
- **Erro comum → detectar e corrigir:** fio contínuo em volta de tudo, que vira contorno branco. Limite a cerca de um terço a metade do perímetro (heurística do projeto).
- **Fonte:** https://saint11.art/img/pixel-tutorials/IlluminationTechniques.gif

### 2.8 Luz de baixo
- **O que é:** iluminar pelo lado "errado". O cérebro estranha, porque a luz natural vem de cima.
- **Quando usar:** em terror, magia sombria, fogueira e lava.
- **Como fazer:** vire o vetor para (0; 0,70; 0,71): acenda queixo, nariz por baixo e parte inferior da sobrancelha; escureça testa e ombros.
- **Erro comum → detectar e corrigir:** deixar as luzes de cima no lugar. Apague primeiro a luz antiga e só depois pinte a nova.
- **Fonte:** https://saint11.art/img/pixel-tutorials/IlluminationTechniques.gif ; https://saint11.art/img/pixel-tutorials/DarkMagic.gif

### 2.9 Feixe de luz no ar
- **O que é:** o facho visível de uma janela, lanterna ou farol. Só aparece quando há poeira, névoa ou fumaça.
- **Quando usar:** em interiores, florestas e cavernas.
- **Como fazer:** desenhe um cone ou paralelogramo, mais claro no centro; use 2 faixas ou dithering na borda; acrescente poucas partículas em movimento lento. Clareie o que está dentro com um tom acima na rampa, não com branco transparente.
- **Erro comum → detectar e corrigir:** facho branco sobre fundo claro, que some. O fundo atrás do facho precisa ser escuro.
- **Fonte:** https://saint11.art/img/pixel-tutorials/IlluminationTechniques.gif ; a troca de rampa é heurística do projeto

### 2.10 Luz de fogo
- **O que é:** fonte quente, baixa e instável, que muda a cena inteira.
- **Quando usar:** em tocha, fogueira, forja e explosão.
- **Como fazer:** 1) na chama, as cores claras ficam **embaixo** e a ponta escurece e afina; 2) rampa: `a22633 → e43b44 → f77622 → feae34 → fee761`; 3) no cenário, um halo de 2 ou 3 anéis com tons subindo na rampa, não em cinza; 4) o anel oscila 1 px a cada poucos quadros; 5) quadros de fogo de 0,1 s com 6 quadros, e brilhos com 0,05 s.
- **Erro comum → detectar e corrigir:** halo perfeitamente circular e parado. Deforme a borda e alterne dois raios.
- **Fonte:** https://saint11.art/img/pixel-tutorials/Fire.gif ; https://www.slynyrd.com/blog/2023/7/21/pixelblog-45-bricks-walls-doors-and-more ; a rampa é da Endesga 32

### 2.11 Luz mágica: clara e sombria
- **O que é:** a cor e a direção dizem se a magia é boa ou má antes de qualquer texto.
- **Quando usar:** em habilidades, itens raros e portais.
- **Como fazer:**

| | Magia clara | Magia sombria |
|---|---|---|
| Direção | de cima | de baixo |
| Cores | vizinhas, claras e saturadas (branco, ciano, amarelo) | complementares e contrastadas (roxo com verde, preto ao fundo) |
| Formas | redondas ou quadradas, em sequência ordenada | pontudas, sobrepostas, caóticas |
| Partículas | faíscas pequenas e lentas; trilhas que começam rápidas e freiam | fumaça fluida que se desfaz em espiral |
| Evite | fumaça e excesso de explosões | simetria limpa |

  No personagem, some a contraluz (2.7) na cor da magia no lado do efeito.
- **Erro comum → detectar e corrigir:** efeito lindo que não ilumina nada. Ao menos 1 tom do chão e do corpo por perto deve mudar enquanto ele dura.
- **Fonte:** https://saint11.art/img/pixel-tutorials/LightMagic.gif ; https://saint11.art/img/pixel-tutorials/DarkMagic.gif

### 2.12 Oclusão: escurecer onde a luz não entra
- **O que é:** frestas, dobras e o encontro com o chão recebem menos luz de todos os lados.
- **Quando usar:** entre braço e tronco, sob o queixo, sob a borda do telhado e na base dos objetos.
- **Como fazer:** 1 px do tom mais escuro da rampa na junção, em segmento curto. No chão, uma mancha estreita **sem** contorno preto por baixo. Em mapa de altura, escureça o pixel cujos vizinhos estão mais altos.
- **Erro comum → detectar e corrigir:** contornar toda divisão interna com preto, o que achata e suja. Use o tom escuro do próprio material.
- **Fonte:** https://androidarts.com/pixtut/pixelart.htm (sem linha preta na base; excesso de linha preta achata) ; o cálculo por altura é conhecimento geral, sem fonte aberta

### 2.13 Perspectiva atmosférica
- **O que é:** o ar entre o olho e a montanha apaga contraste e empurra a cor para a do céu.
- **Quando usar:** em toda paisagem com mais de um plano.
- **Como fazer:** com `d` de 0 (perto) a 1 (horizonte): `cor = mistura(cor_local, cor_do_céu_no_horizonte, 0,85·d)`. Reduza os tons por plano: 5–6 perto, 3–4 no meio e 1–2 longe (números do projeto). Perto do horizonte, tudo é mais claro e menos saturado; nas montanhas, reaproveite as cores do céu. Ponha uma faixa de névoa na base delas.
- **Erro comum → detectar e corrigir:** montanha distante com sombra preta. Exija que contraste e croma caiam de plano em plano (`LUZ-ATMOSFERA`). Inversão proposital: em floresta fechada, o perto pode ser escuro e frio, e o fundo claro e quente.
- **Fonte:** https://www.slynyrd.com/blog/2018/11/16/pixelblog-11-landscape-pixeling ; https://www.slynyrd.com/blog/2026/5/27/pixelblog-62-landscape-backgrounds

### 2.14 Noite e escuridão
- **O que é:** noite não é imagem de dia com menos brilho. É pouca informação e pontos de luz fortes.
- **Quando usar:** em fase noturna, caverna e furtividade.
- **Como fazer:** 1) funda os tons escuros do objeto com os do fundo; 2) deixe um fundo de uma cor só em grandes áreas; 3) concentre o detalhe nos pontos iluminados e nas contraluzes; 4) evite preto puro no céu e use azul ou roxo muito escuro.
- **Erro comum → detectar e corrigir:** tudo visível, só mais escuro. Meça: em cena noturna, mais de metade da área pode ficar em 3 tons ou menos (heurística do projeto).
- **Fonte:** https://saint11.art/img/pixel-tutorials/Darkness.gif ; https://saint11.art/img/pixel-tutorials/Stars.gif

### 2.15 Clima pela qualidade da luz
- **O que é:** a borda e o comprimento da sombra contam como está o ar.
- **Quando usar:** ao pedir ou gerar uma cena com humor definido.
- **Como fazer:** **ar limpo:** sombras escuras e de borda dura. **Névoa ou nublado:** sombras claras e difusas. **Espaço:** sombras longas e cortadas à navalha. **Entardecer:** luz baixa e quente, sombra fria e comprida. **Deserto:** céu do laranja ao amarelo-claro e ao azul-claro, com sombras do vermelho-escuro ao violeta.
- **Erro comum → detectar e corrigir:** céu nublado com sombra dura no chão. Suba o L da sombra e quebre a borda com uma faixa intermediária.
- **Fonte:** https://www.slynyrd.com/blog/2018/6/15/pixelblog-6-light-and-shadow ; https://www.slynyrd.com/blog/2026/5/27/pixelblog-62-landscape-backgrounds

### 2.16 Brilho especular por material
- **O que é:** o reflexo da fonte de luz. Tamanho e contraste dizem do que a peça é feita.
- **Quando usar:** no último passe, com parcimônia.
- **Como fazer:** **brilhante (verniz, olho, água):** poucos pixels, quase brancos, com borda dura. **Metal:** rampa longa, com faixas claras e escuras alternadas. **Pele e couro:** mancha média, um tom acima. **Tecido e pedra fosca:** nenhum brilho, só o tom de luz. O amarelo claro costuma funcionar bem como brilho.
- **Erro comum → detectar e corrigir:** ponto branco em tudo, que faz tudo parecer plástico. Se mais de um terço dos materiais tem brilho, retire dos foscos.
- **Fonte:** https://androidarts.com/pixtut/pixelart.htm ; https://pixelparmesan.com/blog/color-theory-for-pixel-artists-its-all-relative ; https://saint11.art/img/pixel-tutorials/Metal.gif

---

## 3. Cor e luz no motor do jogo

### 3.1 Color cycling (animar trocando a paleta)
- **O que é:** a imagem não muda; as cores da paleta é que giram. Uma única imagem de 256 cores pode ter chuva, ondas, neblina e cachoeira ao mesmo tempo.
- **Quando usar:** em água, lava, fumaça, neon e energia; também quando memória e número de quadros importam.
- **Como fazer:** 1) reserve índices seguidos, por exemplo do 32 ao 39; 2) pinte as faixas em ordem, na direção do movimento; 3) a cada passo, faça `cor[i] = cor[i−1]` com retorno; 4) guarde a lista dos pixels que usam esses índices e redesenhe só eles; 5) para suavizar, interpole entre um passo e o próximo (*BlendShift*).
- **Erro comum → detectar e corrigir:** salto visível no fim do ciclo. A última cor precisa ser vizinha da primeira (`COR-CICLO-FECHADO`).
- **Fonte:** https://www.effectgames.com/effect/article-Old_School_Color_Cycling_with_HTML5.html ; https://handwiki.org/wiki/Color_cycling

### 3.2 Troca de paleta para variações
- **O que é:** o mesmo desenho com outra rampa vira outro time, outra raridade, outro bioma ou outro horário.
- **Quando usar:** em variações de inimigo, itens por nível e ciclo de dia e noite.
- **Como fazer:** guarde o sprite em **índices**, não em cores finais. Faça cada rampa com o mesmo número de tons e L parecido em cada posição, para manter o volume.
- **Erro comum → detectar e corrigir:** trocar só o matiz. O azul fica escuro demais e o amarelo, claro demais. Alinhe o L de cada tom com o da rampa original, com tolerância de 0,05 (heurística do projeto).
- **Fonte:** http://danfessler.com/blog/hd-index-painting-in-photoshop (troca da rampa por mapa de gradiente) ; o restante é conhecimento geral, sem fonte aberta

### 3.3 Mapa de normais em sprites
- **O que é:** uma segunda imagem em que o RGB guarda para onde cada pixel "olha". Com ela, o motor ilumina o sprite em tempo real. (128,128,255) é de frente para quem vê.
- **Quando usar:** em jogos com luz móvel, tochas e ciclo de dia e noite.
- **Como fazer:**

| Método | Resultado relatado |
|---|---|
| Pintar à mão | melhor controle |
| Pintar um mapa de altura e aplicar Sobel | limpo, formas simples |
| Chanfro: distância à silhueta e às bordas internas, suavização e Sobel | bom; depende de contornos claros |
| Pintar o sprite com 4 luzes e combinar | perto do feito à mão |
| Sobel direto na cor do sprite | ruim: cria sulcos onde há sombra pintada |

  Mantenha a folha de normais com a mesma disposição da folha de sprites. No Godot, ajuste a altura da luz e escureça o ambiente.
- **Erro comum → detectar e corrigir:** sprite já sombreado **mais** luz do motor: a sombra dobra. Para luz dinâmica, use cor quase lisa. Valide com `LUZ-NORMAL-UNITARIA`.
- **Fonte:** https://ar5iv.labs.arxiv.org/html/2212.09692 ; https://www.gdquest.com/library/lighting_with_normal_maps

### 3.4 Luz dinâmica que continua pixel art
- **O que é:** fazer a luz do motor cair em faixas da rampa, e não em gradiente liso.
- **Quando usar:** com mapa de normais ou luz 2D.
- **Como fazer:** 1) calcule a intensidade na **resolução base**; 2) corte em 3 a 5 níveis; 3) cada nível é um deslocamento na rampa do material (−2, −1, 0, +1, +2), via tabela de cores; 4) se a fronteira ficar dura, aplique Bayer 4×4 só nela.
- **Erro comum → detectar e corrigir:** multiplicar a cor por um cinza, o que tira a cor da paleta. Conte as cores da tela final (`COR-PALETA-FECHADA`).
- **Fonte:** (conhecimento geral, sem fonte aberta)

---

## 4. Ângulo de câmera

### 4.1 Lateral
- **O que é:** visão de frente para o plano de jogo, sem topo visível.
- **Quando usar:** em plataforma, luta e corrida lateral.
- **Como fazer:** o chão mostra a face frontal. Para dar volume, incline levemente a face externa e deixe ver uma faixa do topo, com a linha de colisão um pouco abaixo da grama.
- **Erro comum → detectar e corrigir:** objetos do cenário com topo visível e personagem sem ele. Escolha um dos dois e aplique a todos.
- **Fonte:** https://www.slynyrd.com/blog/2020/5/21/pixelblog-28-side-view-tiles

### 4.2 De cima em 3/4 (a visão dos RPGs)
- **O que é:** câmera a cerca de 45° acima. Vê-se o topo **e** a frente dos objetos, cada um encurtado para perto de 3/4 do tamanho.
- **Quando usar:** em RPG, aventura e simulação de fazenda.
- **Como fazer:** topo mais claro que a frente; fachada mais baixa que a altura real; o objeto se apoia na base do sprite; a sombra é curta. No personagem, a cabeça cobre parte do tronco.
- **Erro comum → detectar e corrigir:** parede desenhada de frente total ao lado de telhado visto de cima. Meça a proporção entre topo e frente em objetos do mesmo tipo: ela deve se repetir.
- **Fonte:** https://www.slynyrd.com/blog/2018/3/14/pixelblog-3-graphical-projections-1

### 4.3 Lateral em 3/4
- **O que é:** o objeto aparece girado perto de 45°, com a lateral encurtada para cerca de 3/4 da largura e **sem** ponto de fuga.
- **Quando usar:** em prédios, veículos e naves em cenas laterais.
- **Como fazer:** desenhe a face frontal; acrescente a lateral com linhas de ângulo limpo; luz de um dos cantos de cima, para as duas faces contrastarem bem.
- **Erro comum → detectar e corrigir:** faces com brilho parecido, sem profundidade. Garanta diferença de L ≥ 0,10 entre elas (heurística do projeto).
- **Fonte:** https://www.slynyrd.com/blog/2019/2/23/pixelblog-14-cityscapes ; https://www.slynyrd.com/blog/2018/3/14/pixelblog-3-graphical-projections-1

### 4.4 De cima, a 90°
- **O que é:** a câmera olha reto para baixo. Só se vê o topo.
- **Quando usar:** em jogos de nave, carros, tática e miras em 360°.
- **Como fazer:** a altura só se percebe por sombra e luz: use sombra projetada longa e topo claro. O personagem vira cabeça e ombros, e pode ser girado.
- **Erro comum → detectar e corrigir:** girar o sprite com a luz já pintada: a luz gira junto. Use luz central, ou desenhe 8 direções, ou use mapa de normais.
- **Fonte:** (conhecimento geral, sem fonte aberta)

### 4.5 Isométrico 2:1
- **O que é:** três faces visíveis e nenhum ponto de fuga. As linhas do chão andam 2 px na horizontal para cada 1 na vertical: 26,565°, e não os 30° do isométrico matemático.
- **Quando usar:** em construção, tática e dioramas.
- **Como fazer:** 1) desenhe a base em losango 2:1; 2) copie-a para cima; 3) ligue por verticais retas; 4) dê um tom a cada face: topo claro, um lado médio, outro escuro; 5) nas arestas internas, troque a linha por mudança de tom ou canto claro; 6) tiles de dimensão par.
- **Erro comum → detectar e corrigir:** ângulo de 30°, que dá degraus irregulares. Regra `CAMERA-ISO-2-1`. Linhas internas escuras também achatam o volume.
- **Fonte:** https://en.wikipedia.org/wiki/Isometric_video_game_graphics ; https://pixelparmesan.com/blog/fundamentals-of-isometric-pixel-art ; https://www.slynyrd.com/blog/2018/4/12/pixelblog-4-graphical-projection-part-2 ; https://saint11.art/img/pixel-tutorials/Isometric.gif

### 4.6 Uma projeção só, e quantas direções desenhar
- **O que é:** toda a cena obedece à mesma câmera, e ela define quantas vistas o personagem pede.
- **Quando usar:** no início do projeto. Mudar depois custa refazer tudo.
- **Como fazer:** **lateral:** 1 vista, espelhada. **3/4 de cima:** 3 vistas (frente, costas, lado), com o lado espelhado. **Isométrico com personagem simétrico:** 2 diagonais, espelhadas. Com arma em uma das mãos ou luz lateral, o espelho deixa de servir.
- **Erro comum → detectar e corrigir:** espelhar e trocar a espada de mão ou a luz de lado. Verifique `TILE-ESPELHO-LUZ` e a marca "assimétrico" do personagem.
- **Fonte:** https://www.slynyrd.com/blog/2018/3/14/pixelblog-3-graphical-projections-1 (não misturar) ; https://pixelparmesan.com/blog/fundamentals-of-isometric-pixel-art (duas diagonais) ; a contagem das outras câmeras é conhecimento geral, sem fonte aberta

---

## Fontes

Abertas e usadas neste arquivo:

- Pixel Joint (cure): https://pixeljoint.com/forum/forum_posts.asp?TID=11299
- Pixel Parmesan: https://pixelparmesan.com/blog/color-theory-for-pixel-artists-its-all-relative ; https://pixelparmesan.com/blog/fundamentals-of-isometric-pixel-art
- Slynyrd: https://www.slynyrd.com/blog/2018/1/10/pixelblog-1-color-palettes ; https://www.slynyrd.com/blog/2018/3/14/pixelblog-3-graphical-projections-1 ; https://www.slynyrd.com/blog/2018/4/12/pixelblog-4-graphical-projection-part-2 ; https://www.slynyrd.com/blog/2018/6/15/pixelblog-6-light-and-shadow ; https://www.slynyrd.com/blog/2018/7/14/pixelblog-7-developing-style ; https://www.slynyrd.com/blog/2018/11/16/pixelblog-11-landscape-pixeling ; https://www.slynyrd.com/blog/2019/2/23/pixelblog-14-cityscapes ; https://www.slynyrd.com/blog/2019/12/21/pixelblog-24-items ; https://www.slynyrd.com/blog/2020/5/21/pixelblog-28-side-view-tiles ; https://www.slynyrd.com/blog/2023/7/21/pixelblog-45-bricks-walls-doors-and-more ; https://www.slynyrd.com/blog/2026/5/27/pixelblog-62-landscape-backgrounds
- Arne: https://androidarts.com/pixtut/pixelart.htm
- Derek Yu: https://www.derekyu.com/makegames/pixelart.html ; https://www.derekyu.com/makegames/pixelart2.html
- saint11 (imagens lidas): https://saint11.art/img/pixel-tutorials/Shading.gif ; https://saint11.art/img/pixel-tutorials/IlluminationTechniques.gif ; https://saint11.art/img/pixel-tutorials/Darkness.gif ; https://saint11.art/img/pixel-tutorials/Metal.gif ; https://saint11.art/img/pixel-tutorials/Isometric.gif ; https://saint11.art/img/pixel-tutorials/Fire.gif ; https://saint11.art/img/pixel-tutorials/LightMagic.gif ; https://saint11.art/img/pixel-tutorials/DarkMagic.gif ; https://saint11.art/img/pixel-tutorials/Stars.gif
- Espaço de cor: https://bottosson.github.io/posts/oklab/
- Paletas (arquivos do Lospec): links na técnica 1.7
- Consoles e isométrico: https://en.wikipedia.org/wiki/List_of_video_game_console_palettes ; https://en.wikipedia.org/wiki/Isometric_video_game_graphics
- Color cycling: https://www.effectgames.com/effect/article-Old_School_Color_Cycling_with_HTML5.html ; https://handwiki.org/wiki/Color_cycling
- Normais: https://ar5iv.labs.arxiv.org/html/2212.09692 ; https://www.gdquest.com/library/lighting_with_normal_maps
- Pintura por índice: http://danfessler.com/blog/hd-index-painting-in-photoshop

## O que ficou de fora

- **Palestra de Mark Ferrari na GDC** (https://gdcvault.com/play/1023586/8-Bit-8-Bitish-Graphics): só o resumo foi lido. Os detalhes do método dele para color cycling não foram confirmados.
- **Paletas grandes** como Resurrect 64 e AAP-64, e a lista oficial de cores do NES em hexadecimal, não foram conferidas.
- **Daltonismo:** a regra "cor mais forma" está em `08_ui.md`; não há aqui simulação de tipos de daltonismo.
- **Calibração de telas e simulação de monitor de tubo (CRT)** não foram pesquisadas.
- **Luz em faixas no motor (3.4) e vista de cima a 90° (4.4)** vêm de conhecimento geral; falta uma fonte aberta.
- **Números marcados como heurística** precisam de teste com arte do projeto.
