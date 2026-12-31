# PixelForce: from request to finished art

**English** · [Português](IA.md)

You have been given PixelForce. It lets you deliver game pixel art without drawing by hand and without writing scripts: characters animated in 8 directions, creatures, items, maps, screens, spells and landscapes, from a sentence, an image or a 3D model.

**The delivery rule:** every command draws, checks and answers `aprovado` (approved). When it is `false`, `conserto` (fix) says what to change in the command: change it and run again. Only deliver what has `aprovado: true` **and** that you have looked at. Nobody will check after you.

- Executable: `target/release/pixelforce` in this folder (`pixelforce.exe` on Windows). If it is not there, build it with `cargo build --release -p pf-cli`. It runs from any folder. The examples call it `pixelforce`.
- `pixelforce ajuda <command>` shows every option. `pixelforce guide delivery` shows this text.

## Language

Command names, options, JSON keys and messages are in Portuguese. Descriptions can be written in English. When a word is not understood, the command does not approve and `conserto` starts with `fora do desenho:` (left out of the drawing), followed by the word. Say it another way, or use the Portuguese word.

| Key in the answer | Meaning |
|---|---|
| `aprovado` | Approved: `true` or `false` |
| `conserto` | What to change before running again |
| `avisos` | Warnings: they do not fail the art, but check them |
| `erro` | Error: the command did not run |
| `entendi` | What the sentence was turned into |
| `previas/` | Folder with enlarged pictures for you to look at |

One known gap in English is the use of `gold` before an item name. Use `golden` as in `golden ring`.

## 1. From request to command

| They asked for | Command |
|---|---|
| A person: hero, villain, guard, orc, undead, werewolf | `criar "red-bearded dwarf warrior, chain mail, green cape and axe" -o art/hero` |
| An animal or monster without a human body: wolf, slime, spider, dragon | `bicho "grey wolf" -o art/wolf` |
| A character that already exists in 3D (.glb, .gltf, .vrm, .obj) | `modelo3d guard.vrm -o art/guard --arma espada --acoes "idle,walk,run,attack,hurt,death"` |
| Armor that the game swaps piece by piece | `modelo3d hero.glb -o art/hero --separar` |
| A character that exists in a photo or drawing, in 8 directions | `criar "<what you see: race or job, hair, clothes, weapon>" --imagem photo.jpg -o art/hero` |
| Animate the drawing in the image itself, only from the side it shows | `analyze` → `pixelize` → `rig` → `animate`: read `guide imagem` |
| Icons: weapons, potions, food, materials, clothes | `item "flaming sword, health potion, shield, key" --tamanho 32 -o art/items` |
| Top-down map, tileset | `mapa "village at night, with well and campfire" -o art/village` |
| Inventory, HUD, dialogue, shop, menu | `ui madeira --tela "hud,inventario" --itens art/items --retrato art/hero --fundo art/village --dados data.json -o art/screens` |
| A whole spell: cast, fly and hit someone | `skill art/mage --elemento fogo --alvo art/wolf -o art/fireball` |
| A loose effect: explosion, heal, slash, shield, dust | `vfx "ice explosion, heal" -o art/effects` |
| Background for a title screen or a platformer | `paisagem "castle on a mountain at night, with ground" -o art/background` |
| A photo of a place as pixel art | `pixelize place.jpg --cena --altura 224 -o art/place/sprite.png`, then `viva` |
| Use it in a JavaScript game | copy [js/pixelforce.js](js/pixelforce.js) and the character's folder; [js/exemplo.html](js/exemplo.html) shows walking and shooting |
| All of this inside Godot | `exportar art -o game` |

`criar`, `item`, `bicho`, `mapa`, `ui`, `vfx` and `paisagem`, with nothing after them, list what the catalog has: races, clothes, weapons, species, biomes, themes.

## 2. The cycle

1. **Generate** each thing in its own folder, all inside the same one (`art/hero`, `art/wolf`, `art/items`).
2. **Read** the answer. `aprovado: false`: apply `conserto` and repeat. A word in the sentence that did not become part of the drawing also fails: say it another way, or remove it and tell the person what was left out. `avisos` do not fail: they are choices to check.
3. **Look.** The pictures for this are ready in `previas/`: each action enlarged, with the direction and number of every frame. In the other commands, `--previa path.png` saves one. Do not write scripts to crop, join or enlarge. Check that it is what they asked for (color, weapon, clothes, species): the program cannot know that.
4. **Close** with `pixelforce lint art`: a single verdict for the whole folder.
5. **Deliver** with `pixelforce exportar art -o game` for Godot, or hand over the `art` folder (section 6).

One folder holds one thing. "Three wolves" makes one wolf, which the game repeats; three different people are three commands. Did you redo a character? Also redo the screen and the spell that show it, and export again.

## 3. A whole request

> "I want an elf mage, a wolf, her fireball, 8 items, a village at night and the game screens, in Godot."

```sh
pixelforce criar "elf mage with white hair, purple robe and staff" -o art/mage --acoes "idle,walk,run,attack,cast,hurt,death"
pixelforce bicho "grey wolf" -o art/wolf
pixelforce skill art/mage --elemento fogo --alvo art/wolf -o art/fireball
pixelforce item "ice staff, health potion, key, golden ring, apple, helmet, scroll, axe" --tamanho 32 -o art/items
pixelforce mapa "village at night, with well and campfire" -o art/village
pixelforce ui madeira --tela "hud,inventario" --itens art/items --retrato art/mage --fundo art/village --dados data.json -o art/screens
pixelforce lint art
pixelforce exportar art -o game --nome "Well Village"
```

`data.json` carries the game's texts. The keys stay in Portuguese and the values are yours:

```json
{"personagem": "Lia", "classe": "Mage", "nivel": 3, "lugar": "Well Village", "aviso": "Draw water",
 "missoes": [{"nome": "The dry well", "objetivos": ["Find a rope", "Climb down the well"]}]}
```

Everything comes out in a few seconds. The last command's answer has `aprovado`, the scene of each thing and, in `como_usar` (how to use), how to play animations and change bars and texts.

## 4. Scale and consistency

What makes the art look like it belongs to one game:

- **Match character and map:** a 110 px person with 48 px tiles (both are defaults), 80 px with `--tile 32`, or 40 px with `--tile 16`. The game screen is 960x540, enlarged 2x in Full HD. `exportar` rejects a mismatched pair.
- **Leave heights at the default.** Each race and species already comes out at the right size next to a 110 px human: dwarf 88, goblin 83, orc 121. If you change one, change all of them by the same proportion.
- **3D model next to a character from `criar`:** the answer has `rosto.cabeca_para_combinar_com_criar`; pass that number in `--cabeca` so that the heads have the same size.
- **Same camera and same light everywhere.** The defaults already match: `--inclinacao 20`, light from the upper left. For a steeper top-down view, use `--inclinacao 45` for every character and creature.
- **Items at the same size**, all in a single command. Screens in the same theme.
- Never enlarge with smoothing. To show it bigger, use whole-number scales (2x, 3x).

## 5. The main commands

### `criar`: people in 8 directions

The sentence accepts race, job, body, hair, beard, eyes, clothes, weapon, shield and the color of each: `"elf mage with long white hair, purple robe and staff"`. Animals that stand upright are also people here: `"female cat mage"`. The answer's `entendi` shows what became part of the drawing. Describe a job it does not know by its clothes: `"man with brown vest, beige shirt, straw hat and staff"`.

- `--acoes` (actions): without it you get idle, walk, run, jump, dodge, the weapon's attacks, hurt and death. `todas` (all) brings about 30, the ones that suit the weapon: roll, fly, block, cast, taunt.
- `attack` is the attack of the weapon it holds and `attack_2` is that weapon's second attack, when there is one (sword, axe, dagger and scythe have it; spear, hammer, staff and ranged weapons do not). Files are named as you asked, and `movimento` in the answer says which attack it is.
- Variations: `--cores "capa=vermelho,cabelo=preto"` (cape=red, hair=black), `--porte gordo` (heavy build), `--arma arco` (bow). A color can also be `#rrggbb`.
- **Weapons:** the one in the hand is the same drawing as the `item` icon, and the edge, bow and barrel follow the gaze in all 8 directions. Adjectives (`"flaming axe"`) and pairs (`"two pistols"`) work; `--arma` takes the same text. Give each part a color with `--cores "arma=preto,guarda=ouro,cabo=marrom"` (weapon=black, guard=gold, grip=brown). A weapon that is too small, hidden by the body during the attack or in front of the face fails.
- **Weapon or shield that is not on the list:** run `item --descreve <the closest one> -o art/weapon.json`, change the shapes and use the same file in both places: `criar "..." --arma art/weapon.json` (or `--escudo`) and `item --modelo art/weapon.json`. In `na_mao`, `como` says which weapon it takes its pose and attack from; `"como": "adagas"` puts one in each hand.
- **From an image:** look at the photo or drawing, describe in words what the person is, wears and holds, and add `--imagem photo.jpg`. Shape and pieces come from your sentence; colors come from the image, piece by piece. The answer has `da_imagem`: `usei_em` gives the color of each piece, `sem_cor_na_imagem` lists what the image does not show (say the color in the sentence), `tirei` is the cape that the job would bring and the image does not have, and `comparar` is the image next to the sprite: open it. A color written in the sentence beats the one in the image.
- Fine tuning: change `pedido.json` and run `criar pedido.json -o ...`; or change `modelo.json` (each piece, in shapes) and run `volume modelo.json -o ...`. Read `guide volumetrico`.

### `bicho`: creatures

Species with color, size and ornaments: `"blue baby dragon with horns"`. `--nivel elite` or `chefe` (boss) changes size and silhouette. `--descreve` shows the recipe in JSON, to change and redraw with `--modelo`.

### `modelo3d`: a finished model becomes a sprite

`modelo3d file.glb`, with nothing else, describes the file: start there. The face is redrawn in pixels for each direction, where the model puts it. Without a skeleton, the program creates one. The sprite is checked against the model in every direction and frame: a lost color or a missing part fails, in `contra_modelo`, and `comparar` is the picture of the model over the sprite: open it. The redrawn head is outside this check: look at it yourself. `--separar` saves helmet, chest, pants, gloves, boots, cape, shield and weapon, each in its own sheet, and `vestir` joins the ones you choose. Read `guide modelos3d`.

### `item`: icons

In words (`"flaming sword, health potion, shield"`), in English or Portuguese; or `name:color:detail` to choose both colors (`capa:azul:prata`: cape, blue, silver). You get the atlas and one PNG per icon, in `icones/`. `--descreve espada` shows the recipe: change it and draw it with `--modelo`.

### `mapa`: top-down view

Biomes: campo (field), floresta (forest), outono (autumn), neve (snow), deserto (desert), vila (village), cemiterio (graveyard), masmorra (dungeon). The sentence accepts what goes in, what stays out and the time of day: `"forest at dusk, with lake, bridge and 3 chests, without ruins"`. `pediu`, in the answer, says where each object you mentioned ended up. Outside daytime, campfires, lamps and windows light up. `--semente` (seed) draws another arrangement.

You get the image, the tileset with collision, the Tiled `.tmj`, the loose objects and a `.mapa.json`: one letter per tile, easy to edit and rebuild with `--modelo`. Read `guide mapas`.

### `ui`: screens

Twelve screens in seven themes.

- `--itens`: names, or the folder of the `item` command. `--retrato`: a sentence (person or creature), or the folder of a character you generated.
- `--fundo`: the folder of one of your maps or landscapes, a sentence (`"mapa vila à noite"` for a top-down view, `floresta:noite` for a side view), `cripta`, a `.png` or a color. In the HUD, the hero stands in that place and the minimap is taken from it.
- `--dados`: names, lines, prices, quests, bars and who else is in the scene, such as `"cena": ["esqueleto guerreiro", "bau"]`. A screen that still has the example's text, which belongs to another game, fails, and `conserto` brings the JSON to fill in; an empty field hides it. Every run saves a complete `_dados.json` to copy and change. To see only the style, use `--dados exemplo`.

Read `guide ui`.

### `skill` and `vfx`: spells and effects

- **`skill`** uses characters that you already generated: the caster needs the `cast` action (creatures use `attack`) and the target needs `hurt`. It saves the spell's sheets at the caster's size, with the projectile drawn in all 8 directions, and the finished scene in `previas/`. Elements: fogo (fire), gelo (ice), raio (lightning), arcano (arcane), veneno (poison), sombra (shadow), sagrado (holy), agua (water), terra (earth); with another color, `fogo:azul`.
- **`vfx`** saves loose effects: the three phases of each element (`fogo_conjurar`, `fogo_projetil`, `fogo_impacto`), aura, heal, shield, slashes, thrust, impact, dust and smoke. `effect:color` tints any of them: `"corte:vento, escudo:roxo"`. Effects with a facing come with one animation per direction (`fogo_projetil_ne`): do not rotate the sprite in the engine.

### `paisagem`: side view

Themes: montanha (mountain), floresta (forest), costa (coast), deserto (desert), ruinas (ruins), with time of day, building and tree in the sentence. It saves the animated scene and each layer with its `parallax` factor; the layers tile horizontally. Use `with ground` or `with floor` to add a surface the character can walk on. The answer gives the y-coordinate of the character's feet in `pisa_y`. Use `without ground` to omit the surface.

## 6. What comes out, and how to use it in the game

**Character and creature:** one sheet per action, `<name>_<action>.png` and `.json` in Aseprite format (Array type). Each row is a direction and each direction is a tag. Directions use Portuguese letters, where `o` (oeste) is west:

| Tag | `s` | `se` | `e` | `ne` | `n` | `no` | `o` | `so` |
|---|---|---|---|---|---|---|---|---|
| Direction | south | southeast | east | northeast | north | **northwest** | **west** | **southwest** |

`walk_s` faces the player and `walk_e` faces the right side of the screen. All frames of a character have the same size and the same pivot, between the feet.

The `pixelforce` key of the `.json` has `pivot`, `quadro` (frame size), `palette` and, in `tags.<animation>`, `loop`, `speed_px_s` (the speed at which the feet do not slide) and `eventos` (events), with frame and position: `golpe` (hit), `projetil` (projectile), `contato_e` and `contato_d` (left and right foot touching the ground; in creatures, `pisada`), `clarao` (the frame that flashes when taking damage).

**Godot 4.3 or newer:** `exportar art -o game` creates a project: one scene per character, with collision; one per map, with layers, trees that hide whoever passes behind them, named points and, at night, the lights on; one per landscape, with layers that follow the camera; one per screen, with real buttons and bars; icons in `.tres`; and a `demo.tscn` with everything together. `--motor godot` in any command does the same for a single folder. If `-o` is inside an existing project, only the art files go in. The files are checked against the engine's code, but have not been opened in it: say so to whoever receives them.

**Another engine:** the PNG with the Aseprite `.json` is the format that Phaser reads with `load.aseprite`, and other engines have readers for it. The `.tmj` map is made for Tiled. Only enlarge by whole numbers and without smoothing.

## 7. How to talk to the program

- Each command prints **one JSON object** to stdout, with `"ok": true`. On error: `{"ok": false, "erro": "..."}` and exit code 1; the message says what is valid in that field. Text for humans goes to stderr.
- **PowerShell:** run `[Console]::OutputEncoding = [Text.Encoding]::UTF8` first, to read the accents. PowerShell removes the quotes from JSON typed on the command line: put the JSON in a file and pass its path.
- `character.json`, `pedido.json`, `modelo.json` and `veredito.json`, in the output folder, are used to redo the art and by `lint`. You can leave them there; `previas/` and `gifs/` are only for looking.
- **MCP:** the project already has `.mcp.json`. Elsewhere: `claude mcp add pixelforce -- <folder>/target/release/pixelforce mcp`. The tools have the names of the commands and also return the image. Use absolute paths.

## 8. When the catalog is not enough

- **A creature, armor, weapon or object that is not on the list:** describe it in shapes. `guide volumetrico` for a body with bones; `item --descreve` for an object or weapon (section 5). For a body with its own bones, use a 3D model.
- **One wrong detail in a good drawing:** `dump` shows the pixels as text, `paint` changes them and `load` saves. Read `guide imagem`, section 4.
- **A question about technique** (palette, outline, number of frames, tiles): `pixelforce guide --buscar "word"`. There are 13 guides and 85 rules, with sources. They are in Portuguese, so search with Portuguese words.

## 9. Limits

- An image shows only one side. `criar --imagem` redraws the person in 8 directions with the image's colors; it does not copy embroidery, prints or facial features. `pixelize` keeps the drawing but animates only that side, and a photo full of detail comes out noisy: it warns you.
- The program measures defects, not beauty or how well the art matches the request. Looking is up to you.
- It does not read `.fbx` or `.blend`: export `.glb` from Blender.
- Rights: what the program draws from words is generated by this code. Images and models that you bring keep the license of whoever made them. See `assets/LICENCAS.md`.
