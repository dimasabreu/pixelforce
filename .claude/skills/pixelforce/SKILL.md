---
name: pixelforce
description: Makes game-ready pixel art - characters animated in 8 directions, creatures, item icons, maps and tilesets, screens (HUD, inventory, shop, menu), spells and landscapes - from a sentence, an image or a 3D model, and exports to Godot. Use when asked for a sprite, sprite sheet, pixel art, tileset, item icon or game interface, or to turn an image or 3D model into pixel art. Também em português - sprite, ícone de item, mapa, tela de jogo, magia.
---

# PixelForce

The executable is `target/release/pixelforce` (`.exe` on Windows), at the root of the PixelForce repository, and it runs from any folder. If it does not exist yet, build it with `cargo build --release -p pf-cli`.

1. Read `AI.md` at the root of the repository (em português: `IA.md`): it says which command answers each request and how to close the delivery.
2. Generate each thing in its own folder, inside the project of whoever asked.
3. Only deliver what answered `aprovado: true` (approved) and that you have looked at (the pictures are in `previas/`, in each folder). The person who asked will not check it.
