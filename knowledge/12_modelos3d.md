# 12 — Modelo 3D em pixel art e armaduras modulares

Um modelo 3D pronto (`.glb`, `.gltf`, `.obj` ou `.vrm`) vira sprite em qualquer direção, com as mesmas ações, luz e paleta fechada dos outros caminhos. O programa também corta o modelo em **capacete, peitoral, calças, luvas e botas**, mais capa, escudo e arma, e grava um sheet por peça. Todas as peças usam a mesma grade, o mesmo tamanho de quadro e o mesmo pivô: no jogo, trocar de capacete é trocar um arquivo.

**Resumo em 10 regras**

1. Primeiro inspecione: `pixelforce modelo3d arquivo.glb`, sem `--saida`, mostra objetos, materiais, movimentos e o que ele reconheceu.
2. O melhor formato é `.glb` (ou `.vrm`) com esqueleto. Sem esqueleto, o programa cria um pela forma do corpo (seção 8). `.fbx`, `.blend` e `.dae`: abra no Blender e exporte em glTF Binary.
3. Modelar cada peça como **objeto separado, com nome claro** (`Elmo`, `Peitoral`, `Botas`), dá o melhor corte. Sem isso, o programa corta pela região do corpo.
4. Peças de arquivos diferentes combinam quando usam o mesmo tipo de esqueleto. As proporções podem variar um pouco.
5. Uma ficha `.json` junta conjuntos inteiros. Todas as peças da ficha dividem uma paleta só.
6. A mesma peça em aço, ouro e carmim é um arquivo só: troque a rampa com `cores`.
7. Arma e escudo em arquivo próprio: a origem do modelo deve ficar no cabo, com a lâmina para cima.
8. Personagem com rosto: a resposta traz `rosto.aprovado`. Se vier `false`, siga o `conserto` de cada item de `rosto.defeitos` antes de entregar.
9. Olhe a prévia. O número `empilhado_pct` diz se as camadas empilhadas refazem o personagem; não diz se ele está bonito.
10. O sprite é conferido contra o modelo: leia `contra_modelo` e abra a imagem de `comparar` (seção 7).

## 1. Do arquivo ao sprite

```sh
# Só olhar: objetos, ossos, movimentos, materiais e uma prévia de 4 ângulos
pixelforce modelo3d heroi.glb

# Personagem inteiro, 8 direções
pixelforce modelo3d heroi.glb -o heroi --altura 84 --acoes "idle,walk,attack_sword"

# Modelo de mãos vazias: arma e escudo do catálogo de `criar`, já na mão, com o golpe certo
pixelforce modelo3d guarda.vrm -o guarda --arma espada --escudo escudo --acoes "idle,walk,run,attack,hurt,death"

# Separado em peças, com uma arma que já vem no arquivo
pixelforce modelo3d heroi.glb -o heroi --separar --mao "1H_Sword" --acoes "idle,walk"

# Qualquer combinação das peças geradas
pixelforce vestir heroi/heroi_conjunto.json -o heroi/teste --pecas "capacete,botas"
```

`--acoes` aceita as ações da biblioteca (`walk`, `run`, `cast`, `block`, `death`...; todas em `04_animacao.md`), os movimentos que vêm dentro do arquivo, pelo nome, e `parado`, a pose original. `attack` sozinho vira o golpe da arma que ele segura.

A resposta traz `aprovado`. Se for `false`, cada linha de `conserto` diz o que mudar no comando: mude, rode de novo, e só entregue com `true`.

O que sai na pasta:

| Arquivo | Conteúdo |
|---|---|
| `<nome>_<acao>.png` e `.json` | Personagem completo. Linha = direção, coluna = quadro |
| `pecas/<camada>/<acao>.png` e `.json` | Uma peça sozinha, na mesma grade |
| `<nome>_conjunto.json` | Como empilhar: camadas, ordem por quadro, tempos, pivô e paleta |
| `<nome>_ficha.json` | A ficha usada. Edite cores, cortes e peças e rode de novo a partir dela |
| `gifs/`, `<nome>_frente.png` | Prévias |

### O rosto é desenhado, não reduzido

Um olho de 4 pixels some quando a imagem é só diminuída. Por isso o programa procura no modelo **onde estão** olhos, nariz, boca e queixo e desenha esses traços em pixels inteiros, no lugar que o giro manda. O cabelo sai em mechas, com sombra e brilho. O rosto é o mesmo nas 8 direções e em todas as ações: pisca no `idle` e fecha os olhos em `hurt` e `death`.

Como ele acha o rosto: primeiro pelo nome dos materiais (`Eye`, `Iris`, `Brow`, `Mouth`, `Hair`, `Skin`, `Olho`, `Cabelo`, `Pele`...); sem nomes, por dois borrões iguais cercados de pele. Chapéu, elmo e barba são respeitados.

O que vem em `rosto`:

| Campo | O que diz |
|---|---|
| `achado` | `false` traz o `motivo`: caveira, modelo sem esqueleto humano, sem olhos visíveis |
| `aprovado` | O desenho pronto passou nas 8 direções: olhos certos em cada uma, na mesma linha, espelhados de frente, cabeça sempre do mesmo tamanho |
| `defeitos` | Direção, problema e **`conserto`**, com o valor a usar |
| `olho_px` | Largura e altura do olho de frente. Abaixo de 3 px de largura o olho vira um ponto escuro, sem íris |
| `cabeca` | Quanto a cabeça cresceu. Em proporção realista ela cresce sozinha até 1,5 vez, para os olhos caberem |

| Quero | Opção |
|---|---|
| Proporção exata do modelo | `--cabeca 1` |
| Personagem cabeçudo | `--cabeca 2` (vai até 3) |
| Conversão comum, sem redesenhar | `--rosto nao` |

Tamanho mínimo com rosto legível: **32 px** para personagem cabeçudo (KayKit) e **64 px** para proporção realista. Íris colorida aparece a partir de 96 px na realista.

## 2. Como o corte funciona

O programa reconhece o esqueleto pelo nome das juntas e pela hierarquia. Os nomes de Mixamo, Unreal, Rigify, VRM e 3ds Max Biped passam nos testes; com arquivo de verdade, foram usados KayKit e Mixamo. Se não reconhecer, a resposta lista as juntas: aponte as que faltam em `corpo.ossos`.

Cada triângulo segue o osso que mais o move. Nas emendas, a malha é cortada por um plano, então a borda sai reta:

| Encaixe | Região | Onde corta (campo de `corte`) |
|---|---|---|
| `capacete` | Objeto com nome de capacete, chapéu ou capuz | — |
| `peitoral` | Tronco acima da cintura, braços e parte alta do antebraço | `cintura` 0,25: 0 = quadril, 1 = peito |
| `calcas` | Quadril, coxas e parte alta da canela | |
| `luvas` | Parte baixa do antebraço e mãos | `luvas` 0,55: 0 = cotovelo, 1 = punho |
| `botas` | Parte baixa da canela e pés | `botas` 0,45: 0 = joelho, 1 = tornozelo |
| `capa`, `escudo`, `arma` | Objetos com esses nomes | — |

- **O nome do objeto vence a região.** `Knight_Helmet` vai inteiro para o capacete. O programa entende os nomes comuns em português e inglês (elmo, helmet, hat, peitoral, breastplate, calças, pants, luvas, gauntlets, botas, boots, capa, cloak...).
- **Luvas e botas viram duas camadas**, `_e` (esquerda do personagem) e `_d`, porque uma passa na frente do corpo enquanto a outra passa atrás.
- **Cabeça, rosto e cabelo ficam no corpo.** Se o elmo faz parte da malha da cabeça, use `"corte": {"cabeca": true}`: a cabeça inteira vira capacete e o corpo de baixo ganha uma cabeça simples, sem rosto.
- **O corpo de baixo é criado.** Um personagem de armadura não tem nada dentro. Com `"manequim": "auto"`, o programa mede o modelo e desenha braços, pernas, camiseta e calção, com a cor de pele do rosto. `"#c98f6b"` escolhe a cor; `"nao"` desliga.

## 3. Ficha de um guarda-roupa

Exemplo real em `characters/guarda_roupa/ficha.json`. O esqueleto dela é este:

```json
{
  "nome": "guarda_roupa",
  "altura": 84,
  "corpo": { "arquivo": "cavaleiro.glb", "manequim": "auto" },
  "pecas": [
    { "nome": "elmo_aco", "encaixe": "capacete", "conjunto": "aco" },
    { "nome": "peitoral_aco", "encaixe": "peitoral", "conjunto": "aco" },
    { "nome": "elmo_ouro", "encaixe": "capacete", "conjunto": "ouro", "cores": { "#899297": { "cor": "#d9a13b", "metal": 0.5 } } },
    { "nome": "chapeu_mago", "encaixe": "capacete", "conjunto": "mago", "arquivo": "mago.glb" },
    { "nome": "espada", "encaixe": "arma", "conjunto": "aco", "objetos": ["1H_Sword"] }
  ],
  "materiais": 14
}
```

Os caminhos partem da pasta da ficha. A **primeira peça de cada encaixe** forma o visual completo; as outras são alternativas para o vestiário. Nome de campo errado dá erro.

**Raiz**

| Campo | Padrão | Para que serve |
|---|---|---|
| `altura` | 80 | Altura em pixels, com chapéu e tudo. `perna` é a alternativa: comprimento da perna |
| `corpo` | — | `arquivo`, ou `modelo` (um `modelo.json` do guia 11); `manequim`; `objetos` (quais são o corpo); `ossos`; `esqueleto` (`auto`, `forma` ou `nao`); `gira` |
| `pecas` | — | Lista abaixo |
| `corte` | veja a seção 2 | `cintura`, `luvas`, `botas`, `cabeca` |
| `rosto`, `cabeca` | `"auto"` e 0 | Veja "O rosto é desenhado". `cabeca` 0 = tamanho automático |
| `materiais`, `tons` | 8 e 5 | Quantas cores de base e quantos tons por rampa. Vários arquivos juntos pedem 12 a 16 materiais |
| `cores` | — | Troca a cor de um material em **todas** as peças. Aceita também `pele`, `roupa` e `contorno` |
| `segura_l`, `segura_r` | automático | Pose dos braços com escudo e arma, no formato do guia 11 |
| `sombra` | `true` | Sombra no chão |

**Peça**

| Campo | Para que serve |
|---|---|
| `nome`, `encaixe` | Obrigatórios. O nome vira pasta: use letras sem acento |
| `conjunto` | Agrupa as peças de um set nos botões do vestiário |
| `arquivo` | Outro modelo 3D. Vazio = o do corpo |
| `objetos` | Quais objetos do arquivo formam a peça. Aceita final `*`. Vazio = descobre pelo nome e pela região |
| `cores` | Cores só desta peça |
| `modelo`, `formas` | Peça descrita em texto (seção 5) |
| `catalogo` | Arma ou escudo pronto de `criar`: `{"nome": "espada", "encaixe": "arma", "catalogo": "espada"}`. No lugar do nome vai também a descrição de `item --descreve`, inteira |
| `escala`, `gira`, `move_px` | Ajuste à mão de peça sem esqueleto |
| `folga` | Quantos pixels a peça vence o corpo. Aumente se a pele atravessa a armadura |

**Cores.** A chave é o nome do material (`cinza`, `roxo_2`) ou uma cor parecida (`"#899297"`). Prefira a cor: os nomes mudam quando entram peças novas. O valor aceita `cor` (a rampa é refeita a partir dela, com sombra fria e brilho quente), `rampa` (tons escritos por você), `metal` de 0 a 1 e `tom` (clareia ou escurece).

## 4. Peças em arquivo próprio

- **Com o mesmo esqueleto do corpo** (o caso ideal): a peça segue as juntas dela e estica só ao longo do osso para caber no corpo. Funciona entre modelos de proporções parecidas.
- **Roupa sem esqueleto**: cada ponto segue o osso mais próximo do corpo. Se a peça estiver fora de lugar ou em outra escala, o programa a encaixa pela caixa da região e avisa em `avisos`. É uma **estimativa**: confira e ajuste com `escala`, `gira` e `move_px`.
- **Capacete sem esqueleto**: elmo fechado fica centrado na cabeça; gorro e chapéu começam na testa. Aba larga engana o cálculo, então chapéu de mago costuma pedir `escala`.
- **Arma e escudo**: vão rígidos na mão. O ideal é a origem no cabo, a lâmina para +Y e a frente do escudo para +Z. Se vier deitada, em centímetros ou longe da origem, o programa vira, redimensiona e escolhe o cabo, e avisa.
- **Capa importada é rígida**: segue o peito, sem balançar.

## 5. Peça descrita em texto

A armadura não precisa existir em 3D. Escreva as formas num `modelo.json` (guia 11) e vista-as sobre qualquer corpo:

```json
{ "nome": "elmo_placas", "encaixe": "capacete", "modelo": "../cavaleiro_3d/modelo.json", "formas": ["elmo", "viseira", "pluma"] }
```

- `"elmo"` traz junto a cópia espelhada; `"saiote*"` traz tudo o que começa assim. Sem `formas`, vai o modelo inteiro.
- O tamanho se ajusta pela perna do corpo. Um elmo de proporção realista não cobre a cabeça grande de um personagem cabeçudo: refaça as medidas.
- O corpo também pode ser descrito em texto: `"corpo": {"modelo": "modelo.json", "manequim": "#c98f6b"}`. O que nenhuma peça pedir continua no corpo.

## 6. Empilhar no jogo

Para cada quadro, desenhe as camadas escolhidas **no mesmo ponto**, na ordem que o `_conjunto.json` manda. A ordem muda com a direção e com o quadro: no meio do passo, a mão da frente vira a de trás.

```js
const o = conj.ordens[conj.acoes[acao].ordem[direcao][quadro]];   // de trás para a frente
for (const camada of o) {
  if (!vestida(camada)) continue;            // não vestiu, pula
  desenha(folha[camada][acao], quadro * W, linhaDaDirecao * H, W, H, x - pivot.x, y - pivot.y);
}
```

- `corpo` entra sempre e vem primeiro. A sombra do chão está nele.
- `ms`, `loop` e `speed_px_s` por ação também estão no arquivo.
- Para jogo que não empilha camadas, `vestir` grava o personagem já montado.
- O vestiário da galeria (`pixelforce gallery -o heroi`) é um exemplo funcionando em JavaScript.

`empilhado_pct` compara a pilha com o personagem desenhado de uma vez, na pior direção. `peca_certa` acima de 92 é o normal; abaixo de 85, alguma peça atravessa outra: aumente a `folga` dela. `tom_identico` costuma ficar entre 75 e 97, porque uma peça solta **não faz sombra na outra**.

## 7. Cor, luz e tamanho

O programa junta as cores das texturas em poucos materiais e refaz cada um como rampa. A textura continua influenciando: parte escura da imagem escurece o tom.

**Conferência contra o modelo.** O programa desenha o modelo de novo, sem luz, com as cores lidas direto da textura, na mesma pose e câmera, e compara com o sprite em cada quadro e direção.

- `cor_certa_pct`: quanto do corpo saiu na cor certa. Vale o matiz; claro e escuro são trabalho da luz. Reprova a cor que cobre 3% ou mais do corpo e virou outra.
- `contorno`: % que falta ou sobra no pior quadro. Reprova acima de 6%.
- `comparar`: uma coluna por direção; em cima o modelo, no meio o sprite, embaixo a diferença (laranja = outra cor, vermelho = falta, azul = sobra). Pontos laranja soltos nas emendas são normais; mancha inteira, não.
- **Não confere** a cabeça redesenhada, armas do catálogo e peças descritas em texto, nem se o esqueleto dobrou certo: a pose é a mesma nos dois lados. Isso se olha.

| Problema | Ajuste |
|---|---|
| Dois tecidos viraram a mesma cor | `--materiais` maior |
| Cores demais, visual picado | `--materiais` 5 ou 6. Se alguma cor se perder, `contra_modelo` reprova e diz qual |
| Corpo escuro | `--preenche 0.35` (padrão 0,28; 0 = luz dramática) |
| Metal sem brilho | `cores` com `metal` de 0,4 a 0,8 |
| Rosto recusado (`rosto.aprovado: false`) | O valor escrito em `conserto`: `--altura` maior ou `--cabeca` maior |
| Não achou o rosto | Leia `rosto.motivo`. Dê nome aos materiais dos olhos (`Eye`) e da pele (`Skin`), ou corrija a frente com `--gira` |
| Modelo deitado ou de costas | `--gira "90,0,0"` ou `"0,180,0"` (graus em x, y, z) |
| Vista de RPG de cima | `--inclinacao 45` |

## 8. Sem esqueleto, bichos e objetos

- **Pessoa sem ossos** (escultura, `.obj`, saída de gerador de 3D): o programa mede o corpo, cria o esqueleto e anima como qualquer outro. A resposta conta em `avisos` que criou e o que precisou girar ou deixar de fora. Funciona melhor em pose de T ou com os braços a 45°. Braço colado no corpo, manga larga ou corpo muito cabeçudo podem ser recusados: o erro diz por quê, e a saída é abrir os braços no Blender ou pedir `--acoes parado`.

- **Animal ou monstro com movimentos próprios**: `--acoes "Walk,Run"`, com os nomes do arquivo. Sem `--acoes`, saem os dois primeiros.
- **Objeto parado** (baú, espada, casa): sai em `parado`, nas 8 direções. `--giratoria` faz a volta completa.
- As ações da biblioteca só servem a corpo humanoide. Bicho sem modelo 3D: `pixelforce bicho`.

## 9. Limites conhecidos

- Não lê FBX, Blend nem DAE, nem glTF com compressão Draco ou meshopt.
- Lê a cor de base e o valor de metal do material. Mapas de relevo, brilho e luz própria são ignorados.
- Um triângulo tem uma cor só quando o modelo usa cor por vértice.
- Expressão de rosto (morph target) não é aplicada. Olhos fechados são desenhados pelo programa.
- Objeto e bicho sem esqueleto só saem na pose parada.
- Caveira e rosto que não seja humano (focinho, bico) ficam com a conversão comum.
- Só o manequim é feito para caber dentro das peças. Um corpo modelado de verdade pode atravessar uma armadura justa: use `folga`.
- O capacete não esconde o cabelo: cabelo volumoso aparece por fora de um elmo justo. Use um corpo sem cabelo, ou aumente a `folga` do elmo.

## Fontes

Regras medidas neste projeto com modelos do KayKit (CC0) e com amostras públicas de glTF. A técnica de camadas empilhadas ("paper doll") e a de renderizar 3D em baixa resolução vêm das fontes dos guias 03 e 04; o caso mais conhecido é o [pipeline de Dead Cells](https://www.gamedeveloper.com/production/art-design-deep-dive-using-a-3d-pipeline-for-2d-animation-in-i-dead-cells-i-).
