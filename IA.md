# PixelForce: do pedido à arte pronta

[English](AI.md) · **Português**

Você recebeu o PixelForce. Com ele você entrega pixel art de jogo sem desenhar à mão e sem escrever script: personagens animados em 8 direções, criaturas, itens, mapas, telas, magias e paisagens, a partir de uma frase, de uma imagem ou de um modelo 3D.

**A regra da entrega:** cada comando desenha, confere e responde `aprovado`. Com `false`, `conserto` diz o que mudar no comando: mude e rode de novo. Só entregue o que está com `aprovado: true` **e** que você olhou. Ninguém vai conferir depois de você.

- Executável: `target/release/pixelforce.exe`, na pasta deste arquivo. Nos exemplos, `pixelforce`. Já vem compilado e roda de qualquer pasta.
- `pixelforce ajuda <comando>` mostra todas as opções. `pixelforce guide entrega` mostra este texto.

## 1. Do pedido ao comando

| Pediram | Comando |
|---|---|
| Uma pessoa: herói, vilão, guarda, orc, morto-vivo, homem-lobo | `criar "anão guerreiro de barba ruiva, cota de malha, capa verde e machado" -o arte/heroi` |
| Um bicho ou monstro sem corpo de gente: lobo, gosma, aranha, dragão | `bicho "lobo cinza" -o arte/lobo` |
| Um personagem que já existe em 3D (.glb, .gltf, .vrm, .obj) | `modelo3d guarda.vrm -o arte/guarda --arma espada --acoes "idle,walk,run,attack,hurt,death"` |
| Armaduras que o jogo troca peça por peça | `modelo3d heroi.glb -o arte/heroi --separar` |
| Um personagem que já existe numa foto ou desenho, em 8 direções | `criar "<o que se vê: raça ou ofício, cabelo, roupa, arma>" --imagem foto.jpg -o arte/heroi` |
| Animar o desenho da própria imagem, só do lado que ela mostra | `analyze` → `pixelize` → `rig` → `animate`: leia `guide imagem` |
| Ícones: armas, poções, comida, materiais, roupas | `item "espada flamejante, poção de vida, anel de ouro, chave" --tamanho 32 -o arte/itens` |
| Mapa visto de cima, tileset | `mapa "vila à noite, com poço e fogueira" -o arte/vila` |
| Inventário, HUD, diálogo, loja, menu | `ui madeira --tela "hud,inventario" --itens arte/itens --retrato arte/heroi --fundo arte/vila --dados dados.json -o arte/telas` |
| Uma magia inteira: conjurar, voar e acertar alguém | `skill arte/maga --elemento fogo --alvo arte/lobo -o arte/bola_de_fogo` |
| Um efeito solto: explosão, cura, corte, escudo, poeira | `vfx "explosão de gelo, cura" -o arte/efeitos` |
| Fundo de tela de título ou de jogo de plataforma | `paisagem "castelo na montanha à noite, com chão" -o arte/fundo` |
| Uma foto de lugar em pixel art | `pixelize lugar.jpg --cena --altura 224 -o arte/lugar/sprite.png`, depois `viva` |
| Usar num jogo em JavaScript | copie [js/pixelforce.js](js/pixelforce.js) e a pasta do personagem; [js/exemplo.html](js/exemplo.html) mostra andar e atirar |
| Tudo isso dentro da Godot | `exportar arte -o jogo` |

`criar`, `item`, `bicho`, `mapa`, `ui`, `vfx` e `paisagem`, sem nada depois, listam o que existe no catálogo: raças, roupas, armas, espécies, biomas, temas.

## 2. O ciclo

1. **Gere** cada coisa na sua pasta, todas dentro de uma mesma (`arte/heroi`, `arte/lobo`, `arte/itens`).
2. **Leia** a resposta. `aprovado: false`: aplique o `conserto` e repita. Palavra da frase que não virou desenho também reprova: diga de outro jeito, ou tire-a e conte a quem pediu o que ficou de fora. `avisos` não reprovam: são escolhas a conferir.
3. **Olhe.** As imagens para isso já saem prontas em `previas/`: cada ação ampliada, com a direção e o número de cada quadro. Nos outros comandos, `--previa caminho.png` grava uma. Não escreva script para cortar, juntar ou ampliar. Confira se é o que pediram (cor, arma, roupa, espécie): isso o programa não sabe.
4. **Feche** com `pixelforce lint arte`: um veredito só para a pasta inteira.
5. **Entregue** com `pixelforce exportar arte -o jogo` para a Godot, ou entregue a pasta `arte` (seção 6).

Uma pasta é de uma coisa só. "Três lobos" gera um lobo, que o jogo repete; três pessoas diferentes são três comandos. Refez um personagem? Refaça também a tela e a magia que o mostram, e exporte de novo.

## 3. Um pedido inteiro

> "Quero uma maga elfa, um lobo, a bola de fogo dela, 8 itens, uma vila à noite e as telas de jogo, na Godot."

```sh
pixelforce criar "maga elfa de cabelo branco, robe roxo e cajado" -o arte/maga --acoes "idle,walk,run,attack,cast,hurt,death"
pixelforce bicho "lobo cinza" -o arte/lobo
pixelforce skill arte/maga --elemento fogo --alvo arte/lobo -o arte/bola_de_fogo
pixelforce item "cajado de gelo, poção de vida, chave, anel de ouro, maçã, elmo, pergaminho, machado" --tamanho 32 -o arte/itens
pixelforce mapa "vila à noite, com poço e fogueira" -o arte/vila
pixelforce ui madeira --tela "hud,inventario" --itens arte/itens --retrato arte/maga --fundo arte/vila --dados dados.json -o arte/telas
pixelforce lint arte
pixelforce exportar arte -o jogo --nome "Vila do Poço"
```

`dados.json` leva os textos do jogo:

```json
{"personagem": "Lia", "classe": "Maga", "nivel": 3, "lugar": "Vila do Poço", "aviso": "Pegar água",
 "missoes": [{"nome": "O poço seco", "objetivos": ["Achar uma corda", "Descer ao poço"]}]}
```

Tudo sai em poucos segundos. A resposta do último comando traz `aprovado`, a cena de cada coisa e, em `como_usar`, como tocar animações e mudar barras e textos.

## 4. Escala e coerência

O que faz a arte parecer de um jogo só:

- **Personagem e mapa em par:** pessoa de 110 px com tile de 48 (os dois padrões), 80 px com `--tile 32` ou 40 px com `--tile 16`. A tela do jogo é de 960x540, ampliada 2x em Full HD. O `exportar` reprova o par errado.
- **Deixe as alturas no padrão.** Cada raça e cada espécie já sai no tamanho certo ao lado de um humano de 110 px: anão 88, goblin 83, orc 121. Se mudar uma, mude todas na mesma proporção.
- **Modelo 3D ao lado de personagem de `criar`:** a resposta traz `rosto.cabeca_para_combinar_com_criar`; passe esse número em `--cabeca`, para as cabeças terem o mesmo tamanho.
- **Mesma câmera e mesma luz em tudo.** Os padrões já combinam: `--inclinacao 20`, luz de cima à esquerda. Vista bem de cima: `--inclinacao 45` em todos os personagens e bichos.
- **Itens no mesmo tamanho**, todos num comando só. Telas no mesmo tema.
- Nunca amplie com suavização. Para mostrar maior, escala inteira (2x, 3x).

## 5. Os comandos principais

### `criar`: gente em 8 direções

A frase aceita raça, ofício, corpo, cabelo, barba, olhos, roupa, arma, escudo e a cor de cada um: `"maga elfa de cabelo branco longo, robe roxo com borda dourada, sem chapéu"`. Bicho em pé também é gente aqui: `"lobo guerreiro"`, `"gata maga"`. Também aceita inglês. A resposta traz em `entendi` o que virou desenho. Ofício que ele não conhece se descreve pela roupa: `"barqueiro de colete marrom, camisa bege, chapéu de palha e cajado"`.

- `--acoes`: sem ela saem parado, andar, correr, pular, esquiva, golpes da arma, dano e morte. Nomes em português também valem (`"parado,andar,ataque"`). `todas` traz umas 30, as que servem para a arma dele: rolar, voar, bloquear, conjurar, provocar.
- `attack` é o golpe da arma que ele segura e `attack_2`, o segundo golpe dela, quando há (espada, machado, adaga e foice têm; lança, martelo, cajado e armas de tiro, não). Os arquivos saem com o nome que você pediu, e `movimento` na resposta diz qual golpe é.
- Variações: `--cores "capa=vermelho,cabelo=preto"`, `--porte gordo`, `--arma arco`.
- **Armas:** a da mão é o mesmo desenho do ícone de `item`, e o fio, o arco e o cano acompanham o olhar nas 8 direções. Aceita adjetivos (`"machado flamejante"`, `"arco élfico"`, `"espada longa enferrujada"`) e par (`"duas pistolas"`); em `--arma`, o mesmo texto. Uma cor para cada parte: `"espada de lâmina negra e guarda de ouro"`, ou `--cores "arma=preto,guarda=ouro,cabo=marrom"`. Arma pequena demais, escondida pelo corpo no golpe ou na frente do rosto reprova.
- **Arma ou escudo que não está na lista:** `item --descreve <a mais parecida> -o arte/arma.json`, mude as formas e use o mesmo arquivo nos dois lugares: `criar "..." --arma arte/arma.json` (ou `--escudo`) e `item --modelo arte/arma.json`. Em `na_mao`, `como` diz de que arma ela tem a pose e o golpe; `"como": "adagas"` põe uma em cada mão.
- **A partir de uma imagem:** olhe a foto ou o desenho, descreva em palavras o que a pessoa é, veste e segura, e ponha `--imagem foto.jpg`. Forma e peças vêm da sua frase; as cores vêm da imagem, peça por peça. A resposta traz `da_imagem`: `usei_em` diz a cor de cada peça, `sem_cor_na_imagem` lista o que a imagem não mostra (diga a cor na frase), `tirei` é a capa que o ofício traria e a imagem não tem, e `comparar` é a imagem ao lado do sprite: abra. Cor escrita na frase vale mais que a da imagem.
- Ajuste fino: mude `pedido.json` e rode `criar pedido.json -o ...`; ou mude `modelo.json` (cada peça, em formas) e rode `volume modelo.json -o ...`. Leia `guide volumetrico`.

### `bicho`: criaturas

Espécie com cor, tamanho e adornos: `"filhote de dragão azul com chifres"`. `--nivel elite` ou `chefe` muda tamanho e silhueta. `--descreve` mostra a receita em JSON, para mudar e redesenhar com `--modelo`.

### `modelo3d`: modelo pronto vira sprite

`modelo3d arquivo.glb`, sem mais nada, descreve o arquivo: comece por aí. O rosto é redesenhado em pixels em cada direção, no lugar que o modelo manda. Sem esqueleto, o programa cria um. O sprite é conferido contra o modelo em todas as direções e quadros: cor que se perdeu ou parte que falta reprova, em `contra_modelo`, e `comparar` é a imagem do modelo sobre o sprite: abra. A cabeça redesenhada fica fora dessa conta: olhe você. `--separar` grava capacete, peitoral, calças, luvas, botas, capa, escudo e arma, cada um num sheet, e `vestir` junta as que você escolher. Leia `guide modelos3d`.

### `item`: ícones

Em palavras (`"anel de ouro, espada flamejante, poção verde"`), em português ou inglês; ou `nome:cor:detalhe` para escolher as duas cores (`capa:azul:prata`). Saem o atlas e um PNG por ícone, em `icones/`. `--descreve espada` mostra a receita: mude e desenhe com `--modelo`.

### `mapa`: visto de cima

Biomas: campo, floresta, outono, neve, deserto, vila, cemiterio, masmorra. A frase aceita o que entra, o que sai e a hora: `"floresta ao entardecer, com lago, ponte e 3 baús, sem ruínas"`. `pediu`, na resposta, diz onde ficou cada objeto que você citou. Fora do dia, fogueiras, lampiões e janelas acendem. `--semente` sorteia outro arranjo.

Saem a imagem, o tileset com colisão, o `.tmj` do Tiled, os objetos soltos e um `.mapa.json`: uma letra por tile, fácil de editar e refazer com `--modelo`. Leia `guide mapas`.

### `ui`: telas

Doze telas em sete temas.

- `--itens`: nomes, ou a pasta do comando `item`. `--retrato`: uma frase (gente ou criatura), ou a pasta do personagem que você gerou.
- `--fundo`: a pasta de um mapa ou de uma paisagem sua, uma frase (`"mapa vila à noite"` para vista de cima, `floresta:noite` para vista de lado), `cripta`, um `.png` ou uma cor. No HUD, o herói aparece em pé nesse lugar e o minimapa é o dele.
- `--dados`: nomes, falas, preços, missões, barras e quem mais está em cena, como `"cena": ["esqueleto guerreiro", "bau"]`. A tela com texto do exemplo, que é de outro jogo, reprova, e o `conserto` traz o JSON para preencher; campo vazio esconde. Cada geração grava um `_dados.json` completo, para copiar e mudar. Para ver só o estilo, `--dados exemplo`.

Leia `guide ui`.

### `skill` e `vfx`: magias e efeitos

- **`skill`** usa personagens já gerados: quem lança precisa da ação `cast` (bicho usa `attack`) e o alvo, de `hurt`. Grava os sheets da magia no tamanho de quem lança, com o projétil desenhado nas 8 direções, e a cena montada em `previas/`. Elementos: fogo, gelo, raio, arcano, veneno, sombra, sagrado, agua, terra; com outra cor, `fogo:azul`.
- **`vfx`** grava efeitos soltos: as três fases de cada elemento (`fogo_conjurar`, `fogo_projetil`, `fogo_impacto`), aura, cura, escudo, cortes, estocada, impacto, poeira e fumaça. `efeito:cor` tinge qualquer um: `"corte:vento, escudo:roxo"`. O que tem lado sai com uma animação por direção (`fogo_projetil_ne`): não gire o sprite na engine.

### `paisagem`: vista de lado

Temas: montanha, floresta, costa, deserto, ruinas, com hora, construção e árvore na frase. Grava a cena animada e cada camada com o seu fator de `parallax`; as camadas emendam na horizontal. Para o personagem andar nela, peça `com chão` ou `com piso`. A resposta indica a linha dos pés em `pisa_y`. Para tirar o chão, peça `sem chão`.

## 6. O que sai, e como usar no jogo

**Personagem e bicho:** um sheet por ação, `<nome>_<acao>.png` e `.json` no formato do Aseprite (tipo Array). Cada linha é uma direção e cada direção é uma tag: `walk_s`, `walk_se`, `walk_e`, `walk_ne`, `walk_n`, `walk_no`, `walk_o`, `walk_so`. `s` olha para quem joga e `e` olha para a direita da tela. Todos os quadros de um personagem têm o mesmo tamanho e o mesmo pivô, entre os pés.

A chave `pixelforce` do `.json` traz `pivot`, `quadro`, `palette` e, em `tags.<animação>`, `loop`, `speed_px_s` (a velocidade em que o pé não escorrega) e `eventos`, com quadro e posição: `golpe`, `projetil`, `contato_e`, `contato_d` (nos bichos, `pisada`), `clarao` (o quadro que pisca ao levar dano).

**Godot 4.3 ou mais nova:** `exportar arte -o jogo` cria um projeto que abre e roda: uma cena por personagem, com colisão; uma por mapa, com camadas, árvores que escondem quem passa atrás, pontos com nome e, de noite, as luzes acesas; uma por paisagem, com as camadas andando com a câmera; uma por tela, com botões e barras de verdade; ícones em `.tres`; e uma `demo.tscn` com tudo junto. `--motor godot` em qualquer comando faz o mesmo para uma pasta só. Se `-o` ficar dentro de um projeto que já existe, entram só os arquivos de arte. Os arquivos são conferidos contra o código da engine, mas não foram abertos nela: diga isso a quem recebe.

**Outra engine:** o PNG com o `.json` do Aseprite é o formato que o Phaser lê com `load.aseprite`, e há leitores dele para as outras. O mapa em `.tmj` abre no Tiled. Amplie só em escala inteira e sem suavizar.

## 7. Como falar com o programa

- Cada comando imprime **um objeto JSON** no stdout, com `"ok": true`. Erro: `{"ok": false, "erro": "..."}` e código 1; a mensagem diz o que vale naquele campo. Texto para humano vai no stderr.
- **PowerShell:** rode `[Console]::OutputEncoding = [Text.Encoding]::UTF8` antes, para ler os acentos. Ele apaga as aspas de JSON escrito na linha: ponha o JSON num arquivo e passe o caminho.
- `character.json`, `pedido.json`, `modelo.json` e `veredito.json`, na pasta de saída, servem para refazer e para o `lint`. Pode deixá-los; `previas/` e `gifs/` são só para olhar.
- **MCP:** o projeto já tem `.mcp.json`. Em outro lugar: `claude mcp add pixelforce -- <pasta>\target\release\pixelforce.exe mcp`. As ferramentas têm os nomes dos comandos e devolvem também a imagem. Use caminhos absolutos.

## 8. Quando o catálogo não basta

- **Criatura, armadura, arma ou objeto que não existe na lista:** descreva em formas. `guide volumetrico` para corpo com ossos; `item --descreve` para objeto e arma (seção 5). Corpo com ossos próprios: modelo 3D.
- **Um detalhe errado num desenho certo:** `dump` mostra os pixels em texto, `paint` muda e `load` grava. Leia `guide imagem`, seção 4.
- **Dúvida de técnica** (paleta, contorno, número de quadros, tiles): `pixelforce guide --buscar "palavra"`. São 13 guias e 85 regras, com fonte.

## 9. Limites

- Uma imagem mostra um lado só. `criar --imagem` redesenha a pessoa em 8 direções com as cores dela; não copia bordado, estampa nem traço do rosto. `pixelize` guarda o desenho, mas anima só aquele lado, e foto cheia de detalhe sai picada: ele avisa.
- O programa mede defeito, não beleza nem fidelidade ao pedido. Olhar é com você.
- Não lê `.fbx` nem `.blend`: exporte `.glb` pelo Blender.
- Direitos: o que o programa desenha a partir de palavras é gerado por este código. Imagem e modelo que você trouxer têm a licença de quem os fez. Veja `assets/LICENCAS.md`.
