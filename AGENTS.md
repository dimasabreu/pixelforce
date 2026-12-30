# PixelForce

Ferramenta de pixel art para jogos, operada por IA. Faz personagens, criaturas, itens, mapas, telas, magias e paisagens, animados e já conferidos, a partir de uma frase, de uma imagem ou de um modelo 3D.

**Pediram arte?** Leia [IA.md](IA.md) antes de começar: ele leva do pedido à entrega. O executável sai em `target/release/pixelforce.exe` depois de compilar (abaixo) e roda de qualquer pasta. Grave a arte na pasta de quem pediu, nunca em `crates/`, `assets/`, `characters/` ou `knowledge/`.

**A regra:** só entregue o que respondeu `aprovado: true` e que você olhou. Quem pediu não vai conferir.

**Vai mexer no código?** `cargo build --release -p pf-cli -j 4` compila; `cargo test --release -j 4` testa. Cada comando tem o texto de ajuda em `crates/pf-cli/src/args.rs`, que também vira a ajuda do terminal e as ferramentas do MCP.
