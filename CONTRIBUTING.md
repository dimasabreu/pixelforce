# Contributing to PixelForce

Thank you for helping! Issues and pull requests are welcome in English or Portuguese.

## Setup

```sh
cargo build --release -p pf-cli -j 4
cargo test --release -j 4
```

Use `--release`: the tests draw many images.

## Pull requests

1. For anything large, open an issue first.
2. Keep one change per pull request.
3. Run the tests. If the drawing changes, include a before and after image.
4. Only add art, models or data that you made or whose license allows it. Record the source in `assets/LICENCAS.md`.
5. AI-assisted work is welcome. Say so, and review and test it yourself.

## Starter tasks

| Task | Where to start |
|---|---|
| Try PixelForce on Linux or macOS and report what happens | [README](README.md) |
| Open an exported project in Godot 4.3+ and report what breaks | `crates/pf-cli/src/export.rs` |
| Open a generated `.tmj` map in Tiled and report what breaks | `crates/pf-map` |
| Load a sprite sheet in Phaser and share a minimal example | `js/` |
| Translate [IA.md](IA.md), the guide for agents, into English | `IA.md` |
| Translate one technique guide into English | `knowledge/` |
| Translate command help into English | `crates/pf-cli/src/args.rs` |
| Add missing English words for races, clothes or weapons | `crates/pf-volume/src/frase.rs` |
| Add a profession, with its clothes and weapon | `crates/pf-volume/src/oficios.rs` |
| Add a creature species | `crates/pf-volume/src/bicho/especies.rs` |
| Add a landmark for landscapes | `crates/pf-map/src/marcos.rs` |
| Add a tree or another map object | `crates/pf-map/src/objetos/` |

Comment on an issue, or open one, before you start so that nobody does the same work twice.
