# 13 — Da imagem ao sprite animado

O personagem **já existe numa imagem**. Há dois caminhos, e a escolha vem antes de tudo:

| O jogo precisa de | Caminho |
|---|---|
| 8 direções, armas e ações de jogo (quase sempre) | `criar "<o que se vê>" --imagem heroi.jpg -o heroi`: seção 0 |
| O desenho da própria imagem se mexendo, só daquele lado (retrato, tela de título, luta lateral) | `analyze` → `pixelize` → `rig` → `animate`: seções 1 a 4 |

Com um modelo 3D do personagem, `modelo3d` é melhor que os dois.

## 0. Da foto ao personagem de 8 direções
```sh
pixelforce criar "samurai de kabuto e máscara, sobretudo, cinto, calça e botas" --imagem samurai.jpg -o heroi --acoes "idle,walk,run,attack,hurt,death"
```

1. **Olhe a imagem e descreva** raça ou ofício, corpo, cabelo, cada peça de roupa e o que ele segura. A forma vem das suas palavras: o que você não disser não aparece.
2. **As cores saem da imagem**, peça por peça: o programa acha a pessoa, mede cada parte do corpo sem o fundo, sem o brilho e sem a sombra, e desfaz o escurecimento que o sprite vai aplicar. Serve foto, desenho e pixel art, de corpo inteiro ou da cabeça ao quadril.
3. **Leia `da_imagem`.** `usei_em`: a cor dada a cada peça. `sem_cor_na_imagem`: peça que você pediu e a imagem não mostra; escreva a cor na frase.
4. **Abra `comparar`** (a imagem ao lado do sprite). Cor trocada se corrige na frase (`kabuto preto`) ou com `--cores "kabuto=#2a2428"`: o que está escrito vale mais que a imagem.

Bordado, estampa e traço do rosto não vêm: a 80 px eles não cabem.

**Resumo em 7 regras (para animar o desenho da própria imagem)**

1. `analyze` primeiro: ele diz se já é pixel art, o tamanho nativo e os parâmetros sugeridos.
2. Olhe a imagem de cada etapa antes de seguir. Nota alta no lint não substitui o olho.
3. Personagem: 48 a 160 px de altura e 12 a 24 cores. Cena: 180 a 270 px e 40 cores, com `--cena`.
4. O esqueleto automático é um primeiro palpite. Confira junta por junta em `conferir.png` antes de animar.
5. `_l` é o lado esquerdo **do personagem**, que aparece à direita de quem olha.
6. Valide com `idle,walk`; só depois peça todas as ações.
7. Se saiu certo mas chapado, repinte por cima (seção 3) e refaça o esqueleto no sprite repintado.

## 1. Fluxo
```sh
# 1. Entender a imagem: tipo, tamanho nativo, fundo, paleta, luz e uma sugestão de parâmetros.
#    "humanoide" diz se há uma pessoa de corpo inteiro e onde estão as articulações
pixelforce analyze heroi.jpg

# 2. Redesenhar em pixel art. Grava sprite.png, sprite.json (paleta) e sprite_x4.png (prévia)
pixelforce pixelize heroi.jpg -o heroi/sprite.png --altura 128 --cores 20

# 3. Abra heroi/sprite_x4.png. Se algo estiver ruim, mude os parâmetros e repita (tabela abaixo)

# 4. Esqueleto automático e imagem de conferência. "metodo" diz de onde veio:
#    "rede de pose" (achou a pessoa) ou "silhueta" (palpite pela forma; confira junta por junta).
#    "duvidosas" lista as juntas em que a rede teve pouca certeza: comece por elas
pixelforce rig heroi/sprite.png -o heroi/rig.json --conferir heroi/conferir.png

# 5. Abra heroi/conferir.png, corrija heroi/rig.json à mão e confira de novo sem recalcular
pixelforce rig heroi/sprite.png --rig heroi/rig.json --conferir heroi/conferir.png

# 6. Valide com duas ações; só depois peça todas
pixelforce animate heroi/sprite.png --rig heroi/rig.json -o heroi --nome heroi --acoes "idle,walk"
pixelforce animate heroi/sprite.png --rig heroi/rig.json -o heroi --nome heroi --acoes todas --luz "-40,50,0.6" --camera "25,8" --exagero 1.2

# 7. Medir
pixelforce lint heroi/heroi.json
pixelforce gallery heroi

# 8. Corrigir pixels e animar de novo
pixelforce dump heroi/sprite.png --area "18,0,18,24"
pixelforce paint heroi/sprite.png --ops ops.json -o heroi/sprite.png
```

O que mudar no `pixelize` depois de olhar a prévia:

| Problema | Ajuste |
|---|---|
| Rosto, mão ou arma ilegível | `--altura` maior (personagem 48 a 160; cena 180 a 270) |
| Ruído, textura picada | `--cores` menor (12 a 24) ou `--simplificar 1`. Acima disso o rosto e a armadura derretem: se o aviso de textura continuar, use a seção 0 |
| Detalhe fino sumiu | `--simplificar 0.4`, ou 0 para desligar. Olhos, nariz e boca de rosto à mostra já são preservados a partir de 96 px |
| Cor apagada, ou sombra cinza | `--vivacidade 1`; `--saturacao 1.4`; `--matiz 0.8` (sombra mais fria, luz mais quente) |
| Sobrou chão, sombra ou objeto no personagem | `--tirar "0.7,0.8;1,0.8;1,1;0.7,1"` (polígono em fração da imagem; vários separados por <code>&#124;</code>) |
| Sumiu um pedaço (chifre, lança, capa) | `--manter "0.48,0.06;0.56,0.08;0.52,0.13"`, no mesmo formato |
| O recorte automático errou tudo | `--mascara "0.2,0;0.8,0;0.9,1;0.1,1"` substitui o recorte; `--sem-redes` usa só o método clássico |
| Só interessa uma parte | `--recorte "0.1,0,0.9,1"` (x0,y0,x1,y1 em fração) |
| A imagem já é pixel art ampliada | `--modo grid` recupera os pixels originais. Pixel art já em tamanho nativo fica como está; foto ou desenho sem grade dá erro |
| Correto, mas chapado: sem mechas, sem dobras, rosto sem expressão | Repinte por cima com `dump` e `load`; veja "Do convertido ao desenhado" |
| É cenário, não personagem | `--cena --altura 224 --cores 40` |
| Céu em faixas, ou pontilhado demais | `--dither xadrez` (padrão em cena), `bayer2`, `bayer4` ou `nenhum` |
| Precisa usar uma paleta fixa | `--paleta paleta.json` (também .hex, um sprite .png ou `"#101018,#a04030"`) |

**Outros comandos deste caminho**

```sh
pixelforce skill heroi/sprite.png --rig heroi/rig.json --elemento fogo --alvo vilao/sprite.png -o heroi
pixelforce luz heroi/sprite.png --rig heroi/rig.json -o heroi
pixelforce camera heroi/sprite.png --rig heroi/rig.json --acao walk --giros "-45,0,45" -o heroi
pixelforce palette heroi/sprite.png --rampas
pixelforce palette --gerar "#8a5a2b" --passos 5 --nome couro -o couro.json
```

- `skill` junta a conjuração, o projétil, o impacto e o alvo levando o golpe. O jogo usa os sheets separados, que saem na mesma pasta. Quem lança e o alvo também podem ser a pasta de um personagem de `criar`, sem rig: veja `06_skills_vfx.md`.
- `luz` dá a volta com a luz de -120 a 120 graus: serve para escolher o azimute e conferir o volume do rig.
- `camera` põe a mesma ação lado a lado em vários giros.
- **Luz**: `azimute,elevação[,força]` em graus. Azimute 0 vem da frente, 90 da direita da tela, -90 da esquerda. Força de 0 a 1.
- **Câmera**: `giro,inclinação`. Giro 25 e inclinação 8 dão a vista em três quartos dos exemplos.
- **Perfil**: `--perfil` de 0 a 1 (padrão 1) vira golpes, quedas e voo de lado, onde a silhueta lê melhor.
- **Armas** (`--arma`) do `animate`: `sword greatsword dagger axe spear staff bow crossbow shield`, combinações como `"sword+shield"`, `none`, ou `rig` para a arma da imagem. Sem a opção, cada ataque escolhe a sua.

## 2. Corrigir o esqueleto (rig)
O rig automático serve para corpo inteiro, em pé e visto de frente. Ele prende à cabeça o cabelo comprido, as orelhas, os chifres e a aba do chapéu, solta a maior mecha para balançar, abaixa os braços de quem está em pose de A ou de T e estima a luz da imagem. Com manto, arma na mão, perfil ou membro escondido, corrija. Exemplos prontos: `characters/cavaleiro/rig.json` (simples) e `characters/mago/rig.json` (manto, capa, cajado e fogo).

**Ler a imagem de conferência.** A régua fica no topo e à esquerda: traço cinza a cada 10 px nativos, amarelo a cada 50. As linhas finas marcam os mesmos 10 px. Cada pixel do sprite virou um quadrado de `k` pontos depois de uma margem de 14: `nativo = (ponto - 14) / k`. O comando informa `k` no campo `escala` e a margem em `margem`. Ossos do lado `_l` em verde, `_r` em vermelho, centro em azul, correntes em amarelo. A moldura colorida de cada quadrado diz a que parte ele pertence.

**Passo a passo**

1. Lado certo: `_l` é o lado **esquerdo do personagem**, que aparece à **direita** de quem olha.
2. Juntas (`joints`): ponha cada uma no centro da articulação, não na borda. Comece por `hips`, `neck`, ombros e quadris; depois cotovelos, joelhos, pulsos e tornozelos.
3. Partes (`parts`): cada pixel deve ter a moldura da parte certa. Se a mão pegou pixels do manto, aperte o `poly` ou limite as cores com `colors`.
4. Áreas cobertas: se o braço tapa o tronco, dê ao tronco um `fill` com a área real. Sem isso, abre um buraco quando o braço sai da frente. A cor vem do lado espelhado da própria parte ou, se não houver, do material visível mais próximo, um degrau mais escuro; contorno e detalhes de até 3 pixels não são copiados. Se sair manchado, encolha o `fill` para longe da mancha.
5. Rode o `rig` com `--rig` e olhe de novo. Depois anime `"idle,walk"` e abra o GIF.

```json
{
  "name": "heroi",
  "joints": { "hips": [26.5, 64], "neck": [26.5, 25], "shoulder_l": [40, 31], "elbow_l": [46, 49], "...": [0, 0] },
  "parts": [
    { "name": "tronco", "bones": ["hips", "spine", "chest"], "z": 1, "round": 10,
      "poly": [[14, 22], [39, 22], [38, 68], [14, 68]], "fill": [[12, 22], [41, 22], [40, 72], [12, 72]] },
    { "name": "braco_d", "bones": ["arm_r", "forearm_r"], "z": 3, "own": 2.5, "round": 4,
      "poly": [[4, 24], [16, 25], [15, 67], [1, 67]], "ramps": ["ouro"] },
    { "name": "capa", "bones": ["capa_a"], "z": -2, "kind": "cloth", "round": 3, "soft": 5, "poly": [[20, 30], [34, 30], [30, 98], [8, 98]] },
    { "name": "fogo", "bones": ["hand_l"], "z": 7, "kind": "flame", "poly": [[74, 0], [104, 0], [104, 41], [74, 41]] }
  ],
  "chains": [ { "name": "capa_a", "parent": "chest", "points": [[28, 32], [24, 60], [16, 96]], "stiffness": 0.4, "damping": 0.45, "drag": 1 } ],
  "facing": 1, "cast_hand": "l", "weapon": "sword", "trail": "aco", "hold_r": 0.25, "legs": 1, "light": [20, 45], "ground": 128
}
```

Juntas obrigatórias: `hips spine chest neck head_top` e, com `_l` e `_r`, `shoulder elbow wrist hand hip knee ankle toe`. Opcionais: `weapon_tip_r`, `weapon_tip_l`. Ossos aceitos em `bones`: `hips spine chest head` e, com `_l` e `_r`, `arm forearm hand thigh shin foot weapon`, além dos nomes das correntes.

| Campo da parte | Para que serve |
|---|---|
| `poly` | Contorno na imagem. Vazio pega os pixels sem dono mais próximos dos ossos |
| `runs` | Trechos exatos de pixels `[y, x inicial, x final]`, para forma que polígono não descreve (o rig automático usa no cabelo) |
| `colors` | Só estes índices de cor pertencem à parte |
| `z` | Ordem de desenho: maior fica na frente (1 = 4 px de profundidade) |
| `own` | Quem ganha o pixel quando dois polígonos se cruzam, se for diferente de `z` |
| `fill` | Área real da parte, incluindo o que outra cobre |
| `round` | Volume em px: tronco 10, cabeça 8, braço 4, tecido 3 |
| `soft` | Suavidade da dobra: corpo 1.3, tecido 4 |
| `ramps` | Rampas usadas quando a luz muda |
| `kind` | `body`, `cloth`, `weapon`, `shadow` (fica no chão), `flame`, `orb` (efeitos vivos), `none` (descarta) |

| Campo do rig | Para que serve |
|---|---|
| `facing` | 1 se a imagem olha para a direita da tela, -1 para a esquerda |
| `cast_hand` | Mão que lança magia: `r` ou `l`. Prefira a do lado para onde ele olha (`l` com `facing` 1): a outra cruza a barriga e o gesto some |
| `weapon` | Arma já desenhada na imagem, ou a que ele carrega sempre. O automático põe `none`: anda de mãos vazias e cada ataque traz a sua |
| `trail` | Rampa do rastro dos golpes (`aco`, `arcano`, `fogo`...) |
| `hold_l`, `hold_r` | 0 a 1: quanto o braço mantém a pose ao andar (1 = segura algo parado) |
| `relax` | 0 a 1: quanto os braços descem ao lado do corpo parado e flutuando. 1 para imagem em pose de A ou de T |
| `legs` | Amplitude das pernas; manto longo pede 0.8 |
| `light` | Luz já pintada na imagem: [azimute, elevação] |
| `ground` | y do chão |
| `chains` | Capa, barra do manto, cabelo: pontos do preso ao solto; `stiffness` 0 solto, 1 rígido; `limit` é o giro máximo em graus (cabelo preso pede 14 a 35); `follow: ["thigh_r", 0.35]` faz o joelho empurrar o pano. Ponha o primeiro ponto onde a peça sai do corpo, não no meio dele |

**O que o motor já resolve sozinho, e você não precisa contornar no rig**

- Parado, andando e correndo, a cabeça só anda em pixels inteiros, e o rosto não se deforma. Nos golpes, ela inclina em passos de 15 graus.
- Em ataque e magia, arma e braço abrem o ângulo para não cruzar o rosto, e o rastro passa por trás da cabeça.
- O braço livre que recua vai para trás do corpo, e pedaços soltos de mão entre as pernas são apagados.

## 3. Do convertido ao desenhado
A conversão acerta silhueta, proporção e esqueleto, mas costuma sair chapada. Em personagem principal, repinte por cima. No teste do projeto, a conversão saiu com 28 cores e a versão repintada, com 30.

1. `dump` do sprite em arquivo de texto. Edite o texto: cada par de dígitos é um pixel.
2. Uma rampa por material, de 3 a 5 tons, em um `.json` no mesmo formato de `sprite.json`. `palette --gerar` sugere os tons a partir de uma cor.
3. Repinte nesta ordem: olhos, boca, mechas, dobras, bainhas, fivelas. Mantenha a silhueta.
4. `load` com `--paleta`: a paleta nova (`.json`) ou o sprite de origem, se manteve as cores. No segundo caso a pose já medida vem junto; no primeiro, o `rig` procura a pose no próprio desenho.
5. Olhe a prévia ampliada e depois em tamanho real. Só então rode `rig` **no sprite repintado** e `animate`. Não reaproveite o `rig.json` da versão convertida: ele guarda os pixels exatos do cabelo antigo, e as mechas novas ficariam soltas.

## 4. Editar pixel a pixel
`dump` mostra dois dígitos **hexadecimais** por pixel e `..` para transparente, com régua. Use `--area "x,y,largura,altura"` para ler só o rosto ou a mão. No `paint`, `i` é o índice em **decimal** (`0a` no dump é `10` no paint).

```json
[
  {"op": "set", "x": 24, "y": 12, "i": 7},
  {"op": "line", "x0": 10, "y0": 40, "x1": 18, "y1": 44, "i": 1},
  {"op": "rect", "x": 20, "y": 60, "w": 12, "h": 3, "i": 3, "vazado": true},
  {"op": "fill", "x": 26, "y": 61, "i": 4},
  {"op": "replace", "de": 9, "para": 10, "area": [0, 0, 52, 40]},
  {"op": "ramp", "area": [14, 24, 12, 40], "passos": -1},
  {"op": "mirror", "eixo_x": 26, "de": "esquerda"},
  {"op": "outline", "i": 1},
  {"op": "stamp", "x": 24, "y": 10, "texto": "0105\n..06"},
  {"op": "recolor", "i": 6, "cor": "#f0b040"}
]
```

- `i: 0` apaga. `ramp` clareia (positivo) ou escurece (negativo) andando na rampa de cada cor.
- `mirror` com `eixo_x: 26` espelha entre as colunas 25 e 26; `26.5` usa a coluna 26 como centro.
- `recolor` muda a cor do índice no sprite inteiro. No próximo índice livre, cria uma cor nova.
- Se uma operação falhar, nada é gravado e o erro diz qual foi.

## 5. Cenário com movimento
`viva` anima um cenário convertido sem inventar cor: só troca pixels entre cores que você escolhe. O loop fecha sozinho.

```sh
pixelforce pixelize lugar.jpg -o lugar/sprite.png --cena --altura 224 --cores 40
pixelforce palette lugar/sprite.png
pixelforce viva lugar/sprite.png --regioes lugar/regioes.json -o lugar
```

```json
{
  "quadros": 16, "ms": 110,
  "regioes": [
    { "tipo": "agua", "area": [[0, 157], [212, 157], [182, 190], [0, 176]], "cores": ["#4d607c", "#5c7295", "#6f87aa"], "forca": 1 },
    { "tipo": "folhas", "cores": ["#9b3553", "#cd235e", "#f8337e"], "forca": 1 },
    { "tipo": "petalas", "area": [[210, 0], [460, 0], [460, 105]], "cores": ["#f8337e", "#ff68a3"], "n": 36, "vento": [-1.5, 1] }
  ]
}
```

- `tipo`: `agua` ondula na horizontal, `folhas` balançam, `petalas` caem com o vento, `cintila` pisca (estrela, brilho, vaga-lume).
- `area` é um polígono em pixels nativos; sem ela, vale a imagem toda. `cores` diz quais cores podem se mexer: é o que impede a água de arrastar a margem.
- `pixels_que_mudam` igual a 0 quer dizer que a cor ou a área está errada.

## 6. Medir: as regras do lint
Cada regra traz `valor`, `limite`, `ok` e `onde` (posições `[x,y]`, ou `[quadro,x,y]` em animação). `legenda` explica como corrigir as que reprovaram. Reprovar uma regra grave limita a nota a 40.

| Regra | Reprova quando |
|---|---|
| `cores_fora_da_paleta` (grave) | algum pixel usa cor fora da paleta |
| `transparencia_parcial` (grave) | há alfa que não é 0 nem 255 |
| `nao_nativo` (grave) | a imagem é pixel art ampliada: cada pixel virou um bloco |
| `qtde_cores` | mais de 48 cores |
| `pixels_orfaos` | mais de 2% dos pixels não têm vizinho da mesma cor (suavização e brilho não contam); em animação menor que 64 px o limite cresce até 4% |
| `serrilhado` | mais de 3 degraus irregulares ou pontas soltas por 100 px de contorno |
| `banding` | a faixa de tom de dentro copia mais de 35% dos degraus do contorno |
| `pillow_shading` | mais de 30% do sombreado segue a borda, e não a luz |
| `contraste` | a diferença entre sombra e brilho é menor que 0,35 (escala de 0 a 1) |
| `tremulacao` | mais de 1,5% dos pixels piscam em ilhas de até 4 px |
| `emenda_do_loop` | o salto do último quadro para o primeiro passa de 2 vezes o normal |
| `pivo_estavel` | a sola varia mais de 2 px (ou 2,5% da altura) entre os quadros de contato |
| `quadros_iguais` | algum quadro da ação tem tamanho diferente dos outros |

Limites do próprio lint: ele não sabe se o desenho está bonito, se a mão tem dedos demais ou se a arma atravessa o corpo. `tremulacao` quase nunca reprova e não prova que a animação está limpa: no `idle`, desconfie de valor acima de 0,5; em ação rápida ela não separa ruído de movimento, então olhe o GIF. Também não percebe arma ou rastro cortado na borda do quadro.

## 7. Lote: character.json
`pixelforce demo` lê `characters/<pasta>/character.json` e grava em `out/<pasta>`. Depois abra `out/index.html`.

```json
{
  "name": "Cavaleiro", "image": "../../assets/refs/cavaleiro_foto.jpg",
  "pixelize": { "modo": "grid", "cores": 16, "simplificar": 0.7, "matiz": 0.5, "mascara": "0,0;1,0;1,1;0,1", "recorte": "0,0,1,1" },
  "rig": "rig.json", "weapon": "rig", "profile": 1,
  "light": { "az": 40, "el": 50, "forca": 0.6 }, "camera": { "yaw": 25, "pitch": 8 },
  "actions": ["idle", "walk", "cast"],
  "skills": ["fogo", "gelo", "raio"], "alvo": "goblin", "luz_giratoria": true
}
```

- `"rig_ajustes": {"weapon": "sword"}` muda campos do rig automático sem precisar copiar o arquivo.
- Sem `rig`, usa o automático e o grava em `out/<pasta>/rig.json`: copie para a pasta do personagem, corrija e aponte `"rig"` para ele.
- `"sprite": "sprite.png"` usa a arte retocada em vez de converter a imagem de novo.
- `"tipo": "cena"` converte e mede, sem rig. Com um objeto `"viva"` (o mesmo de `regioes`), também anima o cenário.
- `"tipo": "volume"` desenha um modelo em 8 direções: `{"nome": "Goblin", "tipo": "volume", "modelo": "modelo.json", "acoes": ["idle", "walk"], "direcoes": ["s", "se", "e"], "inclinacao": 20}`.
- `"tipo": "modelo3d"` é igual, com `"arquivo"` no lugar de `"modelo"`: um .glb ou uma ficha de armaduras.
- `alvo` é a pasta do personagem que recebe as magias. `"ordem": 1` põe o personagem no começo da galeria.
- `demo` gera também os 5 mapas, 6 paisagens, 4 interfaces e todos os efeitos.

## Fontes

Procedimentos e limites medidos neste projeto. As técnicas por trás de cada etapa, com autor e endereço, estão nos guias 01, 02, 04 e 10.
