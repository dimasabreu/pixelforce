# PixelForce

A pixel art tool for games, operated by AI. It makes characters, creatures, items, maps, screens, spells and landscapes, animated and already checked, from a sentence, an image or a 3D model.

**Were you asked for art?** Read [AI.md](AI.md) first (em português: [IA.md](IA.md)): it takes you from request to delivery. The executable is `target/release/pixelforce` (`.exe` on Windows) after you build it (below), and it runs from any folder. Save the art in the folder of whoever asked for it, never in `crates/`, `assets/`, `characters/` or `knowledge/`.

**The rule:** only deliver what answered `aprovado: true` (approved) and that you have looked at. The person who asked will not check it.

**Changing the code?** `cargo build --release -p pf-cli -j 4` builds; `cargo test --release -j 4` tests. Each command's help text is in `crates/pf-cli/src/args.rs`, which is also the source of the terminal help and the MCP tools. `AI.md` and `IA.md` are the same guide in two languages: change both.
