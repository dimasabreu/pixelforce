# Origem e licença do que veio de fora

Tudo o que está em `assets/` foi baixado em 25/12/2026, com exceção de `refs/lugar.png`, desenhada pelo próprio programa. O que os comandos `criar`, `bicho`, `item`, `volume`, `mapa`, `paisagem`, `ui` e `vfx` desenham é gerado por este código, sem arte de terceiros.

Todo o material permite uso comercial, segundo os textos abaixo.

## Imagens

| Arquivo | O que é | Licença |
|---|---|---|
| `refs/lugar.png` | Cenário feito com `pixelforce paisagem`, usado nos testes | Do projeto |
| `refs/cavaleiro_foto.jpg` | [Armadura de Henrique II da França, The Met, DP256960](https://commons.wikimedia.org/wiki/File:Armor_of_Henry_II,_King_of_France_(reigned_1547%E2%80%9359)_MET_DP256960.jpg) | CC0, segundo a página |
| `refs/foto_hd_armadura_detalhe.jpg` | [Armadura de George Clifford, The Met, DP295743](https://commons.wikimedia.org/wiki/File:Armor_Garniture_of_George_Clifford_(1558%E2%80%931605),_Third_Earl_of_Cumberland_MET_DP295743.jpg). Não entra na demonstração: mostra um pedaço da armadura, não o corpo inteiro | CC0, segundo a página |
| `refs/samurai_foto.jpg` | [Samurai em armadura completa, foto de Felice Beato, década de 1860](https://commons.wikimedia.org/wiki/File:Samurai.jpg) | Domínio público, segundo a página |

## Movimento

| Pasta | O que é | Licença |
|---|---|---|
| `mocap/cmu` | 10 capturas reais do banco da Universidade Carnegie Mellon, na conversão BVH de Bruce Hahne, via [una-dinosauria/cmu-mocap](https://github.com/una-dinosauria/cmu-mocap) | Uso livre, inclusive comercial, segundo o texto abaixo |
| `mocap/kaykit` | Clipes animados à mão por Kay Lousberg: [Adventurers 1.0](https://github.com/KayKit-Game-Assets/KayKit-Character-Pack-Adventures-1.0) e [Skeletons 1.0](https://github.com/KayKit-Game-Assets/KayKit-Character-Pack-Skeletons-1.0) | CC0, com o texto na própria pasta |

O arquivo `mocap/cmu/READMEFIRST.txt` transcreve a permissão do CMU:

> Use this data! This data is free for use in research and commercial projects worldwide. If you publish results obtained using this data, we would appreciate it if you would send the citation to your published paper [...] and also would add this text to your acknowledgments section: "The data used in this project was obtained from mocap.cs.cmu.edu. The database was created with funding from NSF EIA-0196217."

O site oficial (mocap.cs.cmu.edu) estava fora do ar, então o texto foi conferido só nessa cópia.

## Modelos 3D

| Arquivo | O que é | Licença |
|---|---|---|
| `modelos3d/Knight.glb`, `modelos3d/Barbarian.glb` | Personagens de Kay Lousberg, do pacote [KayKit Adventurers 1.0](https://github.com/KayKit-Game-Assets/KayKit-Character-Pack-Adventures-1.0). A demonstração do guarda-roupa usa os dois e mais o `Mage.glb` de `mocap/kaykit` | CC0, com o texto na própria pasta |

## Godot

Só servem para conferir o que o `exportar` escreve; nada disso vai para o jogo.

| Arquivo | O que é | Licença |
|---|---|---|
| `crates/pf-cli/src/godot/classes_4_3.txt` | Nomes e tipos de propriedades, tirados da referência de classes da [Godot 4.3](https://github.com/godotengine/godot/tree/4.3-stable/doc/classes) | MIT |
| `crates/pf-cli/tests/godot/` | 7 arquivos dos [projetos de demonstração da Godot](https://github.com/godotengine/godot-demo-projects), usados nos testes | MIT, com o texto na própria pasta |

## Redes neurais

Rodam no seu computador. Nenhuma imagem sai dele. Se apagar os dois arquivos, o programa continua funcionando pelo método clássico.

| Arquivo | O que faz | Licença | SHA-256 |
|---|---|---|---|
| `modelos/u2netp.onnx` (4,6 MB) | Separa a pessoa do fundo. [U²-Net](https://github.com/xuebinqin/U-2-Net), baixada do [rembg](https://github.com/danielgatis/rembg/releases) | Apache-2.0, com o texto em `modelos/LICENSE-APACHE-2.0.txt` | `309c8469258dda742793dce0ebea8e6dd393174f89934733ecc8b14c76f4ddd8` |
| `modelos/movenet_thunder.onnx` (25 MB) | Acha as articulações. MoveNet Thunder, do Google, [convertida para ONNX](https://huggingface.co/Xenova/movenet-singlepose-thunder) | Apache-2.0 | `3dca9f6e5f8a64dc9935a5be06fd8bf81bf01e696c9c05c6f2a650e0a401b763` |

## Código de terceiros

O programa usa 71 pacotes Rust (contando os que só valem em outros sistemas), todos com licença permissiva: MIT, Apache-2.0, BSD, Zlib, Unlicense ou Unicode-3.0. Para listar uma por uma: `cargo metadata --format-version 1`.
