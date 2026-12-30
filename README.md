# PixelForce ⚔️

**Type a sentence. Get game-ready pixel art, animated in 8 directions.**

**English** · [Português](README.pt-BR.md)

![Samurai attacking in 8 directions](docs/img/samurai.gif)

**PixelForce was created so that AIs can make pixel art.** Language models are good at understanding what you want, but bad at placing pixels. PixelForce gives them the hands: the AI describes the art, and the program draws it, animates it and checks it.

It makes characters, creatures, items, maps, game screens, spells and landscapes. It is a command-line tool written in Rust, runs on your computer and needs no image-generation model.

## How it works

1. **You ask your AI** for the art, in plain words. An example image or 3D model helps a lot.
2. **The AI runs a PixelForce command** with a description of what to draw.
3. **PixelForce draws it.** Code computes the shapes, light, palette and movement, and every pixel is a color from a closed palette.
4. **PixelForce checks the result** and answers in JSON: `aprovado` (approved), or what to fix.
5. **The AI looks at the image,** compares it with your request and tries again if needed.

```sh
pixelforce criar "samurai with red armor and katana" -o art/samurai
pixelforce bicho "red dragon" -o art/dragon
pixelforce mapa "vila com fonte e 3 casas" -o art/village
```

You can type these commands yourself, but the tool, its answers and its guides were designed for an AI agent. An MCP server is included.

## Better results with examples

A sentence is enough to start, but **results come out better when you give the AI examples** of what you want:

| Give it | What it helps with |
|---|---|
| A 3D model (`.glb`, `.gltf`, `.vrm`, `.obj`) | The best option for a specific character: the real shape is seen from every angle |
| An image of the character | The AI describes what it sees, and `criar --imagem` takes the colors from the image |
| Art in the style you like | The AI has a target to compare with when choosing proportions, colors and details |
| A detailed sentence | Race, body, hair, each piece of clothing, weapon and the color of each one |

PixelForce does not learn from examples or copy them. They help the AI describe the art better and judge the result. Only use images and models that you have the right to use.

Example request: *"Read AI.md. Make the knight in this image, with idle, walk and attack in 8 directions. Match its colors and compare the result with the image before you deliver."*

## What it makes

| | |
|---|---|
| ![Dragon](docs/img/dragon.gif) | ![Wizard](docs/img/wizard.gif) |
| ![Wolf](docs/img/wolf.gif) | ![Castle landscape](docs/img/castle.gif) |
| ![Village map](docs/img/village.png) | ![Inventory screen](docs/img/inventory.png) |

![Item icons](docs/img/items.png)

| Command | Result |
|---|---|
| `criar` | People from a sentence: 35 races, 84 clothing pieces and 31 weapons |
| `bicho` | 39 creature species, in common, elite, boss and baby versions |
| `item` | Inventory icons that share one light and one palette |
| `mapa` | Top-down maps with tileset, objects and collision, in Tiled format |
| `ui` | Inventory, HUD, dialogue, shop, menus and other screens |
| `skill`, `vfx` | Full spells, or loose effects such as slashes and explosions |
| `paisagem` | Animated side-view landscapes in parallax layers |
| `modelo3d` | A `.glb`, `.gltf`, `.vrm` or `.obj` model turned into 8-direction sprites, with separable armor |
| `pixelize` | A photo or drawing converted to pixel art |

Sprite sheets are PNG plus Aseprite-style JSON. `exportar` writes a Godot 4.3+ project, and [js/](js) has a small canvas player with no dependencies.

## Quick start

You need [Rust](https://rustup.rs).

```sh
git clone https://github.com/dimasabreu/pixelforce.git
cd pixelforce
cargo build --release -p pf-cli
./target/release/pixelforce demo
```

Then open `out/index.html`. Run any command without arguments to list its catalog.

**With an AI agent:** open this folder in Claude Code, which reads `CLAUDE.md` and `.mcp.json`, or tell another agent to read [AI.md](AI.md). The bundled MCP configuration points to the Windows executable; on another system, remove `.exe` from `.mcp.json`.

## Good to know

- **Command names and messages are in Portuguese.** Most descriptions can be written in English, and [AI.md](AI.md), the guide for agents, explains the Portuguese keys. A full English interface is one of the best ways to help.
- **Only tested on Windows so far.** Reports from Linux and macOS are welcome.
- Godot exports are checked against the engine's documentation and demo files, but have not been opened in Godot. Tiled and Phaser are untested too.
- One image shows one side. For a faithful character from every angle, start from a 3D model.

## Contributing

Small contributions count: a creature, a weapon, a palette, a translation. See [CONTRIBUTING.md](CONTRIBUTING.md) for starter tasks.

## License and credits

The code is under the [MIT license](LICENSE). Bundled third-party material keeps its own license, listed in [assets/LICENCAS.md](assets/LICENCAS.md): KayKit models and animations by Kay Lousberg (CC0), museum photos, and the U²-Net and MoveNet models (Apache-2.0).

The data used in this project was obtained from mocap.cs.cmu.edu. The database was created with funding from NSF EIA-0196217.

Built with help from AI tools.
