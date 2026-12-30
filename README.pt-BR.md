# PixelForce

[English](README.md) · **Português**

**O PixelForce foi criado para que IAs consigam gerar pixel art.** Modelos de linguagem entendem bem o que você quer, mas são ruins em posicionar pixels. O PixelForce faz essa parte: a IA descreve a arte, e o programa desenha, anima e confere.

Ele faz personagens, criaturas, itens, mapas, telas de jogo, magias e paisagens. É um programa de linha de comando em Rust, roda no seu computador e não usa modelo de geração de imagem.

## Como funciona

1. **Você pede a arte à sua IA**, em palavras. Uma imagem ou um modelo 3D de exemplo ajuda muito.
2. **A IA roda um comando do PixelForce** com a descrição do que desenhar.
3. **O PixelForce desenha.** O código calcula formas, luz, paleta e movimento, e cada pixel é uma cor de uma paleta fechada.
4. **O PixelForce confere** e responde em JSON: `aprovado`, ou o que consertar.
5. **A IA olha a imagem**, compara com o pedido e tenta de novo se precisar.

## Com exemplos, sai melhor

Uma frase basta para começar, mas **os resultados saem melhores quando você dá exemplos** à IA:

| Dê a ela | Para que serve |
|---|---|
| Um modelo 3D (`.glb`, `.gltf`, `.vrm`, `.obj`) | A melhor opção para um personagem específico: a forma real aparece em todos os ângulos |
| Uma imagem do personagem | A IA descreve o que vê, e `criar --imagem` tira as cores da imagem |
| Arte no estilo que você gosta | A IA tem com o que comparar ao escolher proporção, cor e detalhe |
| Uma frase detalhada | Raça, corpo, cabelo, cada peça de roupa, a arma e a cor de cada uma |

O PixelForce não aprende com os exemplos nem os copia. Eles ajudam a IA a descrever melhor a arte e a julgar o resultado. Use só imagens e modelos que você tem direito de usar.

**Para ver o que ele faz:** compile com `cargo build --release -p pf-cli`, rode `target/release/pixelforce demo` e abra `out/index.html` no navegador. Depois de compilado, não precisa de internet.

## Entregar a outro agente

- **No Claude Code:** abra a pasta do projeto. O [CLAUDE.md](CLAUDE.md) já explica a ferramenta e o arquivo `.mcp.json` oferece os comandos como ferramentas. Para ter isso em qualquer pasta, copie `.claude\skills\pixelforce` para `C:\Users\<você>\.claude\skills`. Fora da pasta do projeto, troque o caminho relativo do executável pelo completo.
- **Em outro agente:** diga "leia o `IA.md` do PixelForce e faça a arte que eu pedir". Ele só precisa poder rodar programas e abrir imagens.

Depois peça, por exemplo: *"quero um anão guerreiro ruivo, um lobo, 8 itens, uma vila e as telas de jogo, na Godot"*. O [IA.md](IA.md) leva o agente do pedido à entrega.

**Você não precisa validar.** Cada comando mede o que desenhou e responde `aprovado` ou o que consertar; o agente repete até passar e olha a imagem. O programa pega defeito: rosto ilegível, peça solta, texto cortado, caminho fechado no mapa, cor fora da paleta. Se ficou bonito e parecido com o pedido, quem julga é o agente.

## O que ele faz

| A partir de | Sai |
|---|---|
| Uma frase | Pessoa de 35 raças, com 84 peças de roupa e 31 armas, em 8 direções: andar, correr, pular, golpes da arma, magia, bloqueio, dano, morte e outras ações |
| Uma frase | Criatura de 39 espécies (lobo, gosma, aranha, dragão...), em 8 direções, na versão comum, elite, chefe ou filhote |
| Um modelo 3D (.glb, .gltf, .vrm, .obj) | O personagem em 8 direções, inteiro ou separado em capacete, peitoral, calças, luvas, botas, capa, escudo e arma |
| Uma foto ou desenho de personagem | O personagem redesenhado em 8 direções, com as cores da imagem e as ações de jogo; ou o próprio desenho animado, só do lado que ela mostra |
| Uma foto de lugar | Cenário em pixel art, com água, folhas e pétalas em movimento |
| Uma lista de itens em palavras | Ícones, todos com a mesma luz e a mesma paleta: "anel de ouro, espada flamejante, poção verde" |
| Uma frase | Mapa visto de cima com o que você citar ("vila à noite, com poço e 3 casas"), tileset, objetos e colisão; ou paisagem lateral em camadas |
| Um tema | 12 telas de jogo montadas, com o seu personagem, os seus itens e o seu mapa: inventário, HUD, diálogo, loja, menu e outras |
| Um elemento ou uma cor | Magias, golpes, curas e poeira; ou a magia inteira, do gesto de quem lança ao dano no alvo |

Os sheets saem em PNG com JSON no formato do Aseprite; os mapas, no do Tiled. O comando `exportar` junta tudo num projeto da Godot 4.3 ou mais nova.

**Por que não é "imagem HD cortada":** o desenho guarda o número da cor na paleta, nunca a cor em si. Nenhuma etapa mistura cores, nem quando gira um braço ou muda a luz. O comando `lint` confere isso em cada arquivo.

## De onde vem cada movimento

| Movimento | Origem |
|---|---|
| Andar, correr, pular, rolar | Captura de movimento real, do banco da Universidade Carnegie Mellon |
| Parado | Postura de captura real; a respiração é calculada |
| Ataques corpo a corpo, besta, esquiva, magias, bloqueio, dano, morte, provocação | Clipes feitos à mão por animador (KayKit). **Não são captura de movimento** |
| Arco, flutuar, voar e tudo das criaturas | Calculados por este programa |

O JSON de cada ação repete a origem no campo `origem`. Endereços e licenças estão em [assets/LICENCAS.md](assets/LICENCAS.md).

## O que esperar, e o que não

- **Godot:** os arquivos são conferidos contra o código da engine, mas nunca foram abertos nela. Também não testei no Tiled nem no Phaser.
- **Uma imagem mostra um lado só.** Em 8 direções, as cores vêm dela e a forma vem do que o agente descreve: bordado, estampa e traço do rosto não são copiados. Fiel em todos os ângulos, só com modelo 3D.
- **Foto cheia de detalhe fica ruidosa**, e a conversão sozinha sai mais chapada que um desenho. O esqueleto automático é um palpite: manto e arma na mão pedem correção.
- **Modelos 3D realistas** ficam com pernas e braços finos em sprite pequeno. Não lê FBX nem Blend: exporte `.glb` pelo Blender.
- **Armaduras modulares:** peças do mesmo esqueleto encaixam sozinhas; peça solta é encaixada por estimativa. Uma peça não faz sombra na outra.
- **Casaco comprido** visto de costas parece um robe, e a ponta da arma pode sumir na armadura da mesma cor.
- **Mapas** só de cima; vista de lado é com paisagem.
- **O GIF arredonda o tempo** para passos de 10 ms. Use o sheet no jogo e o GIF só para olhar.

## A base de técnicas

A pasta [knowledge/](knowledge) reúne mais de 360 técnicas de pixel art em português, com a fonte de cada uma, e 85 regras mensuráveis: fundamentos, cor e luz, personagens, animação, criaturas, skills, mapas, interface, captura de movimento e conversão de imagem. A IA consulta com `pixelforce guide`.

Ela não tem "todas" as técnicas que existem, porque isso ninguém consegue garantir. [knowledge/FONTES.md](knowledge/FONTES.md) lista as fontes e o que ficou de fora. As maiores lacunas: nenhum vídeo foi assistido, os tutoriais do catálogo do Lospec não foram lidos um a um, e boa parte dos limites numéricos é estimativa nossa.

## Pastas

| Pasta | Conteúdo |
|---|---|
| `characters/` | Os personagens da demonstração: imagem, frase ou modelo de cada um |
| `out/` | Tudo o que a demonstração gera. Pode apagar: `pixelforce demo` recria |
| `knowledge/` | A base de técnicas |
| `assets/` | Capturas de movimento, modelos 3D de exemplo, redes neurais locais e imagens de referência |
| `crates/` | O código |
| `target/` | Arquivos de compilação, alguns GB. Contém o executável; `cargo build --release -p pf-cli` recria |

## Avisos

- **Privacidade:** tudo roda no seu computador. As redes neurais são locais e nenhuma imagem é enviada.
