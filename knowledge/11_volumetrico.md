# 11 — Personagem volumétrico: escrever um `modelo.json` do zero

Um personagem volumétrico é uma ficha JSON com 10 a 40 formas simples (tubos, elipsoides, caixas, saias e panos) presas aos ossos de um esqueleto. O programa (`crates/pf-volume`) desenha essa ficha em pixel art de verdade, em qualquer direção, com luz, sombra projetada e as ações de movimento já prontas. Este guia ensina a escrever a ficha: eixos, campos, receitas de cada peça, proporções, paleta, poses e os erros que apareceram na prática. Os números vêm de cinco modelos que funcionam: `characters/mago_3d`, `cavaleiro_3d`, `goblin`, `golem` e `esqueleto`.

**Antes de escrever do zero:** se for gente (35 raças, de humano e orc a esqueleto, golem e robô), peça primeiro em palavras: `pixelforce criar "anão de barba ruiva com cota de malha e machado" -o anao`. Sai pronto, conferido, e com um `modelo.json` neste mesmo formato. Mude nele só o que faltar e rode `volume anao/modelo.json -o anao`. Este guia serve para esse ajuste e para o que o catálogo não tem (armadura viva, estátua, espantalho).

**Resumo em 8 regras**

1. Faça primeiro só a silhueta (10 a 14 formas), veja as 8 direções e só depois detalhe.
2. Todas as medidas são pixels nativos. `perna` define o tamanho; `corpo` é proporção da perna.
3. `tamanho` e `perfil` são **raios**, não larguras: raio 8 dá 16 px de largura.
4. Peça com raio menor que 1,3 px precisa de `"fino": true`.
5. Peças vizinhas da mesma rampa só se separam com mais de 3,2 px de degrau de profundidade ou com `tom` diferente (0,1 a 0,15).
6. Toda rampa começa quase preta e termina clara, com 4 a 6 tons (até 8 para metal nobre).
7. Rosto, viseira, runa e emblema são `decalque`, desenhados pixel a pixel. Olho tem 2 px de largura, nunca 1.
8. Nome de campo errado **dá erro**, e a mensagem lista os campos aceitos. Leia-a antes de procurar o problema em outro lugar.

## 1. Passo a passo

1. **Paleta**: 14 a 20 cores, com uma rampa por material (seção 6).
2. **Proporções**: escolha `perna` e `corpo` na tabela da seção 5.
3. **Silhueta**: tronco, cabeça, braço, mão, perna, pé, mais a peça que identifica o personagem (chapéu, orelhas, escudo, ombros).
4. **Primeira imagem**: 8 direções paradas.
   `pixelforce volume modelo.json -o prova --acoes idle --previa prova/idle.png`
   A prévia traz um quadro de cada direção, na ordem s, se, e, ne, n, no, o, so.
5. **Valores**: ajuste claro e escuro com `tom` por peça. Não mexa na paleta para clarear uma peça só.
6. **Detalhes**: decalques, orlas, fivelas, pregos, cipós.
7. **Movimento**: `pixelforce volume modelo.json -o prova --acoes "walk,attack_sword,death" --direcoes se`. Abra os GIFs. A morte mostra a peça por todos os lados e denuncia buracos.
8. **Zoom**: repita o passo 4 com `--direcoes s`, depois `so` e `n`: com uma direção só, a prévia sai bem maior. Erros de rosto só aparecem assim.

Cada imagem leva menos de 1 segundo. Vale mais gerar e olhar do que calcular.

## 2. Eixos, ossos e onde cada coisa fica

- **x** = lado esquerdo do personagem (direita de quem olha de frente). **y** = para cima. **z** = para a frente.
- As coordenadas de uma forma partem do **início do osso**, nos eixos do mundo, com o corpo em pé e os braços pendendo.
- Tronco e cabeça crescem em +y. Braços e pernas pendem em -y. Pés apontam para +z. Armas apontam para +y a partir da mão.

Altura do início de cada osso, com `P = perna`:

| Osso | Altura (y) | Lado (x) | Comprimento |
|---|---|---|---|
| `hips` | P | 0 | — |
| `spine` | P | 0 | espinha × P |
| `chest` | P × (1 + espinha) | 0 | peito × P |
| `head` | P × (1 + espinha + peito) | 0 | cabeca × P |
| `arm_l` / `arm_r` | altura de `head` − 0,05 × P | ± ombro × P | braco × P |
| `forearm_*` | fim do braço | | antebraco × P |
| `hand_*` | fim do antebraço | | mao × P |
| `weapon_*` | fim da mão | | P (só referência) |
| `thigh_*` | P | ± quadril × P | 0,49 × P |
| `shin_*` | 0,51 × P | | 0,44 × P |
| `foot_*` | 0,07 × P | | 0,20 × P, para a frente |

Consequência prática: o tornozelo fica a só 0,07 × P do chão (3,4 px com perna 48; 1,8 px com perna 26). Se o raio vertical do pé passar muito disso, o pé entra no chão.

O tamanho da cabeça que aparece vem das **formas** presas em `head`, não de `corpo.cabeca`.

## 3. Tabela de campos

**Raiz**

| Campo | O que faz |
|---|---|
| `nome`, `perna` | `perna` vai de 6 a 400 px |
| `corpo` | `quadril`, `espinha`, `peito`, `cabeca`, `ombro`, `braco`, `antebraco`, `mao`, em frações da perna |
| `paleta` | `colors` (hex) e `ramps` (`name`, `idx`). Os índices começam em **1**; 0 é transparente |
| `contorno` | nome da rampa cujo primeiro tom vira contorno externo |
| `sombra` | índice da cor da sombra no chão; 0 desliga |
| `segura_l`, `segura_r` | pose fixa de braço (seção 8) |
| `vivos` | orbe ou chama com luz própria (seção 9) |
| `conjura_l` | magias saem pela mão esquerda |
| `cabeca_3d` | cabeça pronta, com rosto em todas as direções (abaixo) |
| `cabeca_pintada` | cabeça desenhada à mão em cada direção: `formas` que ela substitui, `vistas` (`s`, `se`, `e`, `ne`, `n`, `no`, `o`, `so`, `cima`), `fechados` (olhos fechados) e `na_frente` |
| `preenche` | luz de frente, 0 a 0,6: clareia o que está virado para a câmera. `criar` usa 0,15 |
| `sombra_propria` | quanto uma parte escurece a outra, 0 a 1 (padrão 0,85). `criar` usa 0,6 |
| `rastro` | rastro da arma no golpe: vazio = aço; `pancada` = riscos finos, de arma sem corte; `fogo`, `gelo`, `raio`, `arcano`, `aura`, `fumaca`; `nao` desliga |
| `formas` | lista de peças |

**Forma**

| Campo | Vale em | O que faz |
|---|---|---|
| `tipo` | — | `tubo`, `elipsoide`, `caixa`, `saia`, `pano`; `figura` e `facetas`, para lâmina e peça de metal |
| `ossos` | todos | tubo sem `caminho` percorre a lista (`["thigh_l","shin_l"]`); nos outros vale só o primeiro |
| `perfil` | tubo, saia, pano | lista de `[t, raio x, raio z]`, com t de 0 a 1; em pano é `[t, meia largura, abraço]`: 0 = quase reto, 0,9 = dá a volta até o lado do corpo (avental, tabardo largo) |
| `caminho` | tubo, saia, pano | linha central em px, a partir do osso |
| `centro`, `tamanho` | elipsoide, caixa | posição e **raios** |
| `contornos` | figura | desenho plano, em px, no plano XY do osso: `{"reto": [[x, y]...]}` (cantos vivos), `{"macio": [...]}` (curva), `{"faixa": [[x, y, meia largura]...]}` ou `{"roda": [cx, cy, rx, ry]}`. Um dentro do outro é furo |
| `vulto` | figura | como o desenho ganha corpo: `{"fofo": k}`, `{"vinco": k}` (lâmina), `{"quilha": k}` ou `{"chapa": [espessura, borda]}` |
| `chato` | figura | `true` = relevo só na frente (+z): escudo, medalha, máscara |
| `faces`, `liso` | facetas | faces planas `[[[x, y, z]...], tom]`; `liso` 0 = a luz desenha, 1 = só o tom |
| `tiro` | na arma | `corda`: o meio dela vai com a outra mão até o disparo; `municao`: some no disparo |
| `gira` | elipsoide, caixa, figura, facetas e tubo com `caminho` | graus em x, y, z; no tubo, gira em torno do osso (bom para angular escudo) |
| `rampa`, `tom` | todos | material; `tom` soma claridade (+0,1 = meio degrau numa rampa de 5) |
| `metal` | todos | 0 fosco; 0,3 a 0,6 bom para armadura; acima disso estoura |
| `quina` | todos menos pano | 2 elipse; 3 pedra; 6 caixa; 1,4 a 1,8 losango (lâmina, viseira, cristal) |
| `dobras`, `funda` | saia, pano, tubo | número e profundidade das dobras |
| `mola` | saia, pano, tubo com `caminho` | 0 rígido; 0,3 a 0,55 tecido ou pluma |
| `prende` | o que tem `mola` | quantos graus o tecido pode se afastar do repouso; 0 = sem limite. Rabo de cavalo e ponta de lenço usam 55 a 70 |
| `tampa` | tubo | `[começo, fim]`: 1 arredondada, 0 cortada |
| `orla` | todos | `["rampa", largura]`, faixa de outro material |
| `textura` | todos | `{"tipo": "malha", "passo": 2}`: cota de `malha`, `escama` (passo 4 ou 5), `pelo` ou `listras` na cor da `orla` |
| `acoes` | todos | só existe nestas ações, pelo começo do nome: `["attack_bow"]` tira o arco das costas na hora de atirar |
| `aba` | peça chata na cabeça | graus a mais em que ela é vista de cima; com `cabeca_3d`, aba de chapéu pede 14 a 20 |
| `solta` | todos | `true` = flutua de propósito (auréola, pedra que orbita); sem isto, pedaço longe do corpo reprova |
| `fino` | todos | não some entre dois pixels |
| `espelha` | todos | cria a cópia do outro lado (troca `_l` por `_r`, inverte x) |
| `decalque` | todos | desenho colado na metade da frente (+z) |

**Cabeça pronta.** Gente não precisa de rosto feito com formas e decalques. Escreva só isto na raiz e as 8 direções saem com o mesmo rosto, conferido:

```json
"cabeca_3d": {"raca": "anao", "altura": 25, "pele": "pele", "cabelo": {"estilo": "medio", "franja": "nenhuma", "rampa": "cabelo"}, "barba": {"estilo": "longa", "rampa": "cabelo"}, "olhos": {"cor": "#4a3020"}, "boca": "seria"}
```

- `altura` é do queixo ao alto do crânio, em px. `pele` e `rampa` são nomes de rampas da `paleta`; a penúltima cor da rampa é a da parte iluminada.
- Os valores aceitos estão na resposta de `pixelforce criar` sem parâmetros, em `cabeca`. Nome errado dá erro com a lista.
- Chapéu, elmo, chifre e tiara são formas comuns presas em `head`, e são desenhados junto com ela. O que balança (pluma, rabo de cavalo) é tubo com `caminho` e `mola`.

Como a `orla` mede:

- **saia**: a partir da barra, para cima;
- **pano**: bordas laterais e barra;
- **tubo**: os primeiros N px do **começo** do caminho; com N negativo, os últimos N px, na **ponta final** (punho de manga, cano de bota);
- **elipsoide e caixa**: tudo que está abaixo de y local = N, e N pode ser negativo. Com `tamanho` y = 6,6 e `orla` −3, só a parte de baixo da ombreira muda de material.

## 4. Receitas

Os números servem para perna entre 44 e 50. Para outro tamanho, multiplique por `perna / 48`.

**Tronco**: tubo em `["spine","chest"]`. Cintura estreita, peito largo, pescoço fino.
`"perfil": [[0,8.8,7.2],[0.28,8.4,7],[0.62,11.4,8.8],[0.88,10.6,7.6],[1,6,5]]`
Para um peitoral de placa, some um elipsoide em `chest` com `centro [0,4.4,3.4]` e `tamanho [9.2,8,6.6]`: ele cria o volume que pega luz.

**Braço e perna**: tubo de dois ossos com `espelha`.
Braço `[[0,4.4,4.4],[0.5,3.4,3.4],[1,3,3]]`; perna `[[0,5.4,5.8],[0.45,4.4,4.6],[1,3.2,3.4]]`.

**Osso à mostra**: mesmo tubo, um por osso, com pontas grossas e `fino`: `[[0,2,2],[0.14,1.25,1.25],[0.86,1.25,1.25],[1,1.9,1.9]]`.

**Costela**: tubo fino em `chest` que dá a volta, com `espelha`:
`"caminho": [[1,7.6,-4.4],[6.1,7.9,-3.6],[7.6,6.6,0.4],[5.7,5.3,4.6],[1.6,4.8,6.2]]`, raio 1,1. Faça 4, a cada 3,4 px. Ponha dentro um elipsoide escuro (`tom` −0,55): é ele que faz as costelas saltarem.

**Mão**: elipsoide em `hand_l`, `centro [0,-2.4,0.4]`, `tamanho [3,3.4,3]`.

**Pé**: tubo em `foot_l`, `caminho [[0,-0.4,-2.6],[0,-0.7,3],[0,-1.4,10]]`, `perfil [[0,3.6,2.9],[0.5,4.1,2.8],[1,2.4,1.6]]`.

**Saia**: `hips`, caminho do topo à barra. Mago (longa): `[[0,3,0],[0,-14,-0.5],[0,-31,-1],[0,-43,-2]]` com `perfil [[0,10.2,8.2],[0.4,13,11.5],[1,20,17]]`, 8 dobras, `funda` 2, `mola` 0,5. As pernas empurram a saia sozinhas.

**Saiote de placas**: três saias curtas, cada uma começando 5 a 6 px abaixo da anterior e abrindo na barra, com `orla` de outro metal de 1,5 px e `mola` 0,1. A orla é o que faz ler "placas"; sem ela vira uma saia lisa.

**Tabardo, tanga, trapo**: pano em `hips`, começando à frente da saia (`z` maior que o raio z dela). `[[0,3,10],[0,-8,13.4],[0,-21,15]]`, `perfil [[0,2.6,0],[0.8,3.6,0],[1,0.8,0]]`. O último ponto estreito faz a ponta.

**Capa**: pano em `chest` com z negativo: `[[0,11,-8],[0,-6,-12],[0,-28,-15.5],[0,-50,-19]]`, meia largura de 9 a 22, `dobras` 3, `mola` 0,55.

**Elmo fechado**: três peças em `head`.
1. Casco: elipsoide `[0,8.6,-0.2]` / `[7.8,9,8.4]`. O decalque traz a fenda: 2 linhas inteiras de cor 1, com uma linha clara logo acima.
2. Viseira: elipsoide `[0,3.2,3]` / `[6.8,4,7.4]`, `quina` 1,8 (faz o bico), com furos no decalque.
3. Babeira: elipsoide de outro metal em `[0,-0.8,1.4]`, que separa a cabeça do peito.

O topo da viseira precisa ficar 1 a 2 px **abaixo** da fenda, ou ela a esconde.

**Pluma**: tubo com `mola` 0,35, `dobras` 5 e `funda` 0,9, em arco: sobe 10 px, vai para trás e desce. Desvie x em 5 a 9 px ao longo do caminho; reta para trás ela some na vista de frente.
`[[0,17,-3],[1.5,23,-4.5],[4,27,-8],[7,25.5,-13],[9,19,-16.5],[9.5,10,-17]]`, raio 1,6 → 3,6 → 3,6 → 0,7.

**Orelha longa** (perna 26): tubo fino em `head` com `espelha`: `[[8,7,1],[13,9,0],[19,12.4,-2],[25,17.5,-4]]`, `perfil [[0,2.6,1.6],[0.3,3.8,1.5],[0.7,2.4,1],[1,0.4,0.4]]`. Uma segunda, menor, 1 px à frente e avermelhada, faz o lado de dentro.

**Nariz**: tubo de z 9 a z 15, descendo 3 px, com `tom` +0,14. É o ponto mais claro do rosto e aparece de lado.

**Chifre**: tubo fino que sai para o lado e sobe: `[[6.6,13,0],[11,14.4,0.4],[13.6,18,1],[13.4,23.5,1.6]]`, raio 2,1 → 0,4. Quebre um deles: a assimetria melhora a silhueta.

**Ombreira**: elipsoide em `arm_l`, `centro [1.8,1.2,0]`, `tamanho [8.2,6.6,8.2]`, `metal` 0,55, `tom` −0,14, `orla ["aco",-3]`. Uma segunda, 5 px abaixo e de outro metal, faz a lâmina.

**Espada**: quatro peças em `weapon_r`.
Punho: tubo de y −3,4 a 3,6, raio 1,3. Pomo: elipsoide em y −4,6, raio 2. Guarda: caixa em y 4,4, `tamanho [6.4,1.3,1.6]`. Lâmina: tubo `[[0,5.4,0],[0,30,0],[0,41,0]]`, `perfil [[0,2.6,1],[0.82,2.1,0.9],[1,0.4,0.4]]`, `quina` 1,5, `fino`, `tom` +0,34 (sem o tom ela some contra o fundo escuro).

**Clava**: tubo de raio 1,3 na mão a 3,6 na ponta. Pregos são tubos finos de 5 px com `tom` +0,3.

**Escudo**: dois tubos achatados em `weapon_l`, de **baixo para cima** (senão o emblema sai de cabeça para baixo).
Campo: `[[0,-17.4,3.4],[0,-8,4.4],[0,4,4.4],[0,10.6,3.8]]`, `perfil [[0,0.8,1.2],[0.18,4,1.8],[0.45,7.8,2.2],[0.75,9,2.2],[1,9.2,1.8]]`, `quina` 2,6, `tampa [1,0]`.
Aro: o mesmo desenho, 2 px maior e 1 px atrás, em outra rampa. Com menos de 2 px o contorno escuro come o aro.
Use `segura_l` com `"arma": [0,1,0]` para ele ficar de pé e virado para a frente.

**Pedra**: elipsoide com `quina` 2,8 a 3; punho e pé com caixa de `quina` 6. Rachaduras são decalques de 1 px na cor mais escura.

**Musgo**: elipsoide de outra rampa por cima da pedra, um pouco deslocado. **Cipó**: tubo fino com `mola` 0,5, pendurado 2 px à frente da peça.

**Cristal**: tubo com `quina` 1,4, raio 4 → 3,4 → 0,4, `metal` 0,5. Bom para dar interesse às costas.

## 5. Proporções

Altura total em cabeças = altura do topo ÷ altura da forma da cabeça.

| Tipo | perna | espinha / peito | ombro | braço / antebraço | raio da cabeça | cabeças |
|---|---|---|---|---|---|---|
| Aldeão (mínimo) | 32 | 0,27 / 0,27 | 0,24 | 0,32 / 0,28 | 6,4 × 7 | 4,5 |
| Herói realista (cavaleiro) | 48 | 0,26 / 0,27 | 0,265 | 0,30 / 0,26 | 7,8 × 9 | 5 |
| Esqueleto (magro) | 46 | 0,27 / 0,27 | 0,225 | 0,31 / 0,28 | 7 × 7,2 | 6 |
| Mob cabeçudo (goblin) | 26 | 0,30 / 0,30 | 0,31 | 0,40 / 0,40 | 9,8 × 8,2 | 3,4 |
| Chibi | 18 | 0,32 / 0,32 | 0,28 | 0,36 / 0,32 | 8,6 × 9,5 | 2,5 |
| Brutamontes (golem) | 44 | 0,30 / 0,36 | 0,50 | 0,46 / 0,52 | 7,6 × 6,4 | 6,6 |

- **Ombro**: `ombro × perna` deve ficar igual à meia largura do peito, com até 1 px a mais. Com mais que isso abre um vão preto entre braço e tronco; ou cubra com ombreira.
- **Brutamontes**: cabeça pequena, com o centro dela **abaixo** do topo dos ombros e 9 px à frente. Os antebraços (raio 9,8) são mais grossos que os braços (raio 7). Mãos na altura do joelho ou mais baixo.
- **Mob pequeno**: cabeça mais larga que o tronco e uma peça que sai da silhueta (orelhas de 25 px para cada lado).
- Todo personagem deve ser reconhecível em preto chapado. Se dois ficarem parecidos, mude a silhueta, não a cor.

## 6. Paleta, rampas e valores

Como o programa escolhe a cor: ele calcula uma claridade `t` de 0,10 (sombra) a cerca de 1,0 (luz de frente), soma `tom` e pega o tom número `t × quantidade de tons`. Então:

- rampa de 5 tons: cada degrau vale 0,20 de `tom`; de 8 tons, 0,125;
- a maior parte do corpo cai entre 0,2 e 0,7. O último tom só aparece em ponto de luz;
- repetir um índice (`[1,3,5,7,7,11]`) alarga aquele tom;
- o contorno e as linhas internas usam os dois **primeiros** tons. Rampa que começa clara fica sem linha.

Regras de cor:

- cor 1 quase preta e com matiz (`#0d1016`, `#100e18`), nunca `#000000`;
- a sombra puxa para frio e a luz para quente. Pele do goblin: `#13282e → #1c453c → #336b3a → #67993a → #a8c04a → #e4e07c`. Pedra: `#232239 → #3b3e58 → #5c6271 → #878880 → #b8b094 → #e8deb6`;
- uma cor de destaque que não existe no resto do corpo (vermelho da tanga, ciano do núcleo);
- rampa de 6 tons com contorno quase preto: `[2,2,3,4,5,6,7]` na pele e `contorno` em outra rampa que comece na cor 1. A sombra fica colorida e o contorno continua escuro (goblin, golem e esqueleto);
- metal: `metal` 0,3 a 0,6 **com** `tom` de −0,05 a −0,14. Sem o `tom` negativo o brilho vira uma mancha branca;
- peça embaixo de outra (barriga, coxa, queixo) recebe sombra projetada e fica preta. Compense com `tom` de +0,05 a +0,2.

## 7. Decalques

`"decalque": {"em": [x, y], "grade": ["..11..", "..."]}`: cada caractere é 1 px, `.` não pinta, e `1-9a-z` é o índice da paleta (a = 10, f = 15, k = 20).

- Todas as linhas com o mesmo comprimento; largura ímpar centraliza.
- `em` é onde cai o **centro** do desenho. Em elipsoide e caixa, conta do centro da forma. Em tubo, y é a distância desde o **começo** do caminho (se a `orla` for negativa, desde a ponta final).
- Largura útil: até uns 80% da largura da forma. O pixel que cai no contorno não é pintado.
- **Olho com 2 px de largura** ou mais. Coluna de 1 px some quando a cabeça não cai alinhada à grade (aconteceu com o esqueleto: um olho aceso e outro apagado).
- Se o rosto fica sob chapéu ou elmo, desenhe também a **pele clara** no decalque. O decalque escurece no máximo um degrau na sombra; a forma comum fica preta.
- Em `pano` e saia, y conta a partir da **barra**, para cima: num tabardo de 28 px, `em [0, 20]` põe o emblema no peito.
- Com `cabeca_3d`, decalque em peça presa à cabeça dá erro: faça o detalhe com uma forma pequena.
- Só existe na metade da frente. De lado aparece meio desenho, então a silhueta precisa contar o resto (nariz, bico da viseira).

## 8. Poses de braço

`"segura_r": {"braco": [-0.42,-0.9,0.12], "antebraco": [-0.35,-0.3,0.85], "arma": [-0.28,1,0.1], "peso": 0.9}`

- `braco` e `antebraco` são direções a partir do peito. `arma` é a direção da arma.
- Lado direito usa x **negativo**.
- Para a arma não cobrir o corpo, incline-a para fora (x de −0,25 a −0,35).
- `outra` é onde a outra mão segura uma arma de duas mãos, em `weapon_r` (+y é a ponta), em pernas: o braço se dobra sozinho até lá. Com `"outra_so_no_golpe": true`, ela só ajuda nos ataques.
- `peso` de 0,85 a 1 segura firme; 0,5 deixa o braço balançar.
- Em ataques, o braço direito ignora `segura_r` e segue o golpe. O esquerdo mantém 60% do peso.
- **`vira`**: em cada direção, a lâmina mostra o lado chato e o punho se inclina só onde a arma sumiria ou taparia o rosto. Sem nada escrito, vale para armas e não para o que é largo como um escudo. `"vira": false` deixa a arma como está escrita; `true` vira sempre.
- **Pose por ação**: `"acoes"` dentro de `segura_l` ou `segura_r` troca a pose em ações cujo nome começa com a chave. `"attack"` vale para todos os ataques. Exemplo do cavaleiro, que ergue o escudo ao bloquear: `"acoes": {"block": {"braco": [0.1,-0.42,0.9], "antebraco": [-0.5,0.42,0.75], "arma": [0,1,0], "peso": 1}}`.

## 9. Orbe e chama

`{"tipo":"orbe","osso":"chest","em":[0,5.5,17.5],"raio":5.5,"rampa":"arcano","ilumina":["runa",24,0.9]}`

- O centro precisa ficar na superfície ou à frente dela: `em` z igual ou maior que o raio z do peito (15,5 no golem). Mais fundo, o corpo cobre.
- `ilumina` = rampa usada nas superfícies atingidas, alcance em px, força. A rampa de `ilumina` precisa existir na paleta. Já `rampa` aceita uma rampa da paleta ou um elemento embutido: `fogo`, `arcano`, `gelo`, `raio`, `aura`, `fumaca`, `aco`.
- Um elipsoide escuro atrás (`tom` −0,30, 2 px maior que o orbe) faz o encaixe e aumenta o contraste.
- O orbe apaga sozinho na morte.

## 10. Erros que aconteceram e como foram resolvidos

| Sintoma | Causa | Solução |
|---|---|---|
| Barriga do cavaleiro toda preta | peitoral projetava sombra e `metal` tira 0,1 de claridade | `tom` de −0,10 para +0,10 no tronco |
| Ombreiras com mancha branca enorme | `metal` 0,7 numa rampa de 8 tons | `metal` 0,55 e `tom` −0,14 |
| Fenda do elmo não aparecia | viseira mais alta que a fenda (câmera a 20° vê de cima) | baixar a viseira 1,2 px e subir a fenda |
| Saiote parecia pano liso | placas da mesma rampa, sem degrau | `orla` de aço de 1,5 px em cada camada |
| Boca do goblin invisível | o queixo, outra forma, cobria o decalque da cabeça | pôr a boca no decalque do queixo |
| Olhos viraram uma máscara preta | cor 1 em volta de tudo | contorno do olho com o tom 3 da pele; cor 1 só na sobrancelha |
| Um olho do esqueleto apagado | olho com 1 px de largura | 2 px de largura |
| Rosto do esqueleto preto | aba do elmo projetava sombra | elmo mais alto e osso claro desenhado no decalque |
| Musgo parecia capacete verde | cobria metade do ombro | peça menor, deslocada, mais 3 cipós |
| Cristais pareciam orelhas de coelho | dois iguais, um de cada lado da cabeça | grupo assimétrico, um grande e dois menores |
| Erro "`gira` só vale em..." | tubo por ossos, saia e pano seguem o corpo | gire os pontos do `caminho` |
| Escudo deitou no ataque | fora das ações calmas o braço segue o clipe | pose própria em `segura_l.acoes.attack` |
| Erro "unknown field" | nome de campo errado | a mensagem lista os campos aceitos |

Lido no código, sem ter causado erro aqui: `espelha` troca `_l` por `_r` também em `weapon_*`, então um prego espelhado na clava iria para a outra mão; escreva as duas peças.

Índice de decalque ou de `sombra` fora da paleta, rampa de `contorno` inexistente e `vivos.tipo` desconhecido também dão erro, com a lista do que vale.

## 11. Modelo mínimo completo

Nove formas, 14 cores, testado em `idle`, `walk`, `attack_unarmed` e `death`. Copie, renderize e troque uma coisa por vez.

```json
{
 "nome": "Aldeao minimo", "perna": 32,
 "corpo": {"quadril": 0.12, "espinha": 0.27, "peito": 0.27, "cabeca": 0.36, "ombro": 0.24, "braco": 0.32, "antebraco": 0.28, "mao": 0.08},
 "paleta": {
  "colors": ["#12101a", "#2a2038", "#4d3350", "#8a4f52", "#c98463", "#f0c08a", "#fbe6bd", "#17263a", "#24506a", "#3f8a8c", "#8cc4a0", "#3a2226", "#6e4030", "#a86c3e"],
  "ramps": [
   {"name": "pele", "idx": [1, 3, 4, 5, 6, 7]},
   {"name": "roupa", "idx": [1, 8, 9, 10, 11]},
   {"name": "couro", "idx": [1, 12, 13, 14, 5]}
  ]
 },
 "contorno": "roupa", "sombra": 2,
 "formas": [
  {"nome": "tronco", "tipo": "tubo", "ossos": ["spine", "chest"], "rampa": "roupa", "perfil": [[0, 6, 4.8], [0.6, 7.4, 5.4], [1, 4, 3.4]]},
  {"nome": "barra", "tipo": "saia", "ossos": ["hips"], "rampa": "roupa", "caminho": [[0, 2, 0], [0, -4, 0], [0, -10, 0]], "perfil": [[0, 6.2, 5], [1, 9, 8]], "dobras": 6, "funda": 1, "mola": 0.4, "orla": ["couro", 1.4]},
  {"nome": "cinto", "tipo": "elipsoide", "ossos": ["hips"], "rampa": "couro", "centro": [0, 2.4, 0], "tamanho": [7, 1.6, 5.8], "tom": 0.1},
  {"nome": "cabeca", "tipo": "elipsoide", "ossos": ["head"], "rampa": "pele", "centro": [0, 6.4, 0.8], "tamanho": [6.4, 7, 6.6], "tom": 0.1, "decalque": {"em": [0, -1], "grade": ["..33...33..", "..71...17..", "..71...17..", "...........", ".....4.....", "....333....", "..........."]}},
  {"nome": "cabelo", "tipo": "elipsoide", "ossos": ["head"], "rampa": "couro", "centro": [0, 10.4, -1.8], "tamanho": [7, 4.6, 6.8]},
  {"nome": "braco", "tipo": "tubo", "ossos": ["arm_l", "forearm_l"], "rampa": "roupa", "perfil": [[0, 2.9, 2.9], [0.6, 2.4, 2.4], [1, 2.6, 2.6]], "tom": 0.04, "espelha": true},
  {"nome": "mao", "tipo": "elipsoide", "ossos": ["hand_l"], "rampa": "pele", "centro": [0, -1.8, 0.3], "tamanho": [2.2, 2.8, 2.2], "espelha": true},
  {"nome": "perna", "tipo": "tubo", "ossos": ["thigh_l", "shin_l"], "rampa": "couro", "perfil": [[0, 3.4, 3.6], [0.5, 2.8, 3], [1, 2.4, 2.6]], "tom": 0.05, "espelha": true},
  {"nome": "pe", "tipo": "tubo", "ossos": ["foot_l"], "rampa": "couro", "caminho": [[0, -0.2, -1.8], [0, -0.4, 2], [0, -0.8, 6]], "perfil": [[0, 2.5, 2], [0.5, 2.7, 1.8], [1, 1.8, 1.1]], "tom": 0.08, "espelha": true}
 ]
}
```

Ao lado dele vai o `character.json`:

```json
{"nome":"Aldeão","tipo":"volume","modelo":"modelo.json","acoes":["idle","walk","run","hurt","death"],"direcoes":["s","se","e","ne","n","no","o","so"],"inclinacao":20}
```

## 12. Conferência final

- [ ] As 8 direções foram abertas e olhadas, inclusive a de costas.
- [ ] A silhueta é reconhecível sem cor e diferente dos outros personagens.
- [ ] O rosto (ou a viseira) é legível em 0 e em ±45 graus com escala 1.
- [ ] Nenhuma área grande está no tom mais escuro, e nenhuma mancha no mais claro.
- [ ] `walk`, um ataque e `death` foram vistos quadro a quadro.
- [ ] A arma não atravessa o corpo parado nem cobre o rosto.
- [ ] Nenhuma peça fina pisca entre quadros.
