# DUVALBR

A free, open-source port layer that runs the Xbox Series version of GTA VI on Windows, with its own launcher, real mouse and keyboard controls and an in-game panel for every graphics option.

![The launcher](docs/images/launcher.png)

**[Download](https://github.com/SrWick190202/duvalbr/releases)** · [Changes](CHANGELOG.md) · [Test results](TEST_RESULTS.md) · [Credits](ATTRIBUTION.md) · [Buy me a coffee](https://buymeacoffee.com/srwick190202) · [Em português](#em-português)

> **You need your own copy of the game.** No game files, keys or links to them are here, and no NVIDIA, AMD or Intel DLLs. Not affiliated with or endorsed by Rockstar Games, Take-Two or Microsoft.

**This repository is the only official place to download DUVALBR.** Copies elsewhere are not checked by us. Every release comes with `SHA256SUMS.txt`, so you can tell whether your file is the original.

DUVALBR is a modified version of an existing GPL port, changed by SrWick190202 from December 29, 2026 on. The people whose work it stands on are named in [ATTRIBUTION.md](ATTRIBUTION.md). They neither made nor endorse this version, so please report problems here and not to them.

## In the game

Played with v1.0.2 on an RTX 5070 at 1080p, native version, with frame generation 2×.

https://github.com/user-attachments/assets/a9805de8-82c7-4364-a069-9a7eee82e1ee

Pictures from the game's own photo mode, with the FPS panel left on. Four of them are cropped at the bottom.

<table>
<tr>
<td width="50%"><img src="docs/images/gallery/motorcycle-against-the-sun.jpg" alt="The green motorcycle against the sun, towers behind it"></td>
<td width="50%"><img src="docs/images/gallery/jet-ski-and-the-skyline.jpg" alt="A jet ski on the sea, the hotels of the beach behind it"></td>
</tr>
<tr>
<td width="50%"><img src="docs/images/gallery/by-the-sea.jpg" alt="Close portrait at the edge of the sea"></td>
<td width="50%"><img src="docs/images/gallery/motorcycle-close-up.jpg" alt="The motorcycle from close up, with mud on its side"></td>
</tr>
<tr>
<td width="50%"><img src="docs/images/gallery/on-the-street.jpg" alt="Two people on a street in the sun"></td>
<td width="50%"><img src="docs/images/gallery/jet-ski-close-up.jpg" alt="The jet ski from close up"></td>
</tr>
<tr>
<td width="50%"><img src="docs/images/gallery/on-the-beach.jpg" alt="On the beach, with the jet ski on the sand"></td>
<td width="50%"><img src="docs/images/gallery/jet-ski-at-sea.jpg" alt="The jet ski on open water"></td>
</tr>
<tr>
<td width="50%"><img src="docs/images/gallery/in-the-shade.jpg" alt="In the shade of a stone wall, the street in the sun behind"></td>
<td width="50%"><img src="docs/images/gallery/portrait.jpg" alt="Portrait in the shade"></td>
</tr>
</table>

## What is different here

**Mouse and keyboard that fit the game**
- Safe drill: the left button works the left meter, the right button the right one.
- Photo mode: the mouse turns the camera, its buttons zoom, the wheel changes the options.
- Esc goes back in menus, on the map, on the phone and in photo mode.
- Menu tabs can be clicked, and the wheel changes weapons on foot.
- Each of these can be turned off.

**A launcher and an F10 panel that match**
- Quick settings in three groups: picture, smoothness, how the game runs.
- A warning before you play if the resolution may not fit your card's memory.
- F10 changes the graphics while you play, in the launcher's language. The mouse wheel scrolls it.
- Portuguese (Brazil) is complete.

**Fewer stops in play (native version)**
- A shader that is not ready no longer holds the whole game: the picture waits 4 ms for it at the most.
- What the driver lost of the prepared shaders is found and made again at the next start.

![The F10 panel, shown with sample values](docs/images/f10-panel.png)

## How it runs

The v1.0.3 test build averaged **57.9 FPS with 2× frame generation** during a 13-minute gameplay sample on an RTX 5070. Three frames took over 100 ms while waiting for cached graphics pipelines. The latest source prioritizes those four states at startup. The new order passed catalog tests and still needs a repeat drive. See the [measurements and test limits](TEST_RESULTS.md).

### Earlier measurements

Measured on one PC: RTX 5070 12 GB, Ryzen 7 8700F, 32 GB, 1080p, native version. Everything at its highest: DLAA, Ray Reconstruction, neural rendering, ray-traced shadows and reflections.

| | Rendered | Shown |
|---|---|---|
| Six places in the city, no generated frames | 31 to 39 FPS | the same |
| A minute in the city, frame generation 2× (v1.0.1) | 33 to 38 FPS | 68 to 78 FPS |
| Street full of people, frame generation 2× | 32 to 36 FPS | 66 to 73 FPS |
| The same street, 3× | 29 to 31 FPS | 88 to 93 FPS |

**Known limits:** 4K at native resolution does not fit in 12 GB (4 to 8 FPS). Other programs that use the graphics card, such as a 3D render in the background, cut these numbers in half. How each figure was taken is in the [test results](TEST_RESULTS.md).

## What works

The table covers v1.0.3 development builds and earlier checks on the PC above.

| Part | Status |
|---|---|
| Start, city, playing and closing, native version | Works, played |
| DLSS, Ray Reconstruction, neural rendering, frame generation 2× to 4× | Works, measured in the game |
| F10 panel, launcher, updates page | Works |
| Drill, photo mode, Esc, menu tabs, weapon wheel with the mouse | Played in an earlier build, not again in this one |
| DLSS 5 Style (natural, standard, cinematic) | Checked on the card with pictures of the game in an earlier build |
| Start without the "no controller" notice, with mouse and keyboard | Checked in v1.0.2 |
| Eight guards against crashes of the game | Checked against the game's program in an earlier build |
| Memory recovery and shader waits | Played for 42 minutes in a scripted test without sustained displacement. Recovery under sustained pressure still needs verification |
| Classic version | 4,813 automated checks passed. Gameplay in this version remains untested |
| Radeon and Arc | Experimental. Automatic tests only |
| 4K at native resolution on 12 GB | Too slow to play |
| Linux | Not supported for now, see the [roadmap](docs/ROADMAP.md) |

## Graphics cards

| | GeForce RTX | Radeon | Arc |
|---|---|---|---|
| Upscaling | DLSS, FSR, XeSS | FSR, XeSS | XeSS, FSR |
| Frame generation | DLSS 2× to 4×, FSR 2×, XeSS 2× | FSR 2×, XeSS 2× | XeSS 2× to 4×, FSR 2× |
| Low latency | Reflex | the port's own, or Anti-Lag 2 (experimental) | the port's own |
| Ray Reconstruction, neural rendering | yes | no | no |

**Radeon and Arc have not been played on by us.** The parts for them pass their automatic tests, and that is all we know. If you have such a card, a report helps more than anything else: launcher, *Report a problem*.

You also need a processor with AVX2, 16 GB of memory (32 GB is better), an SSD and Windows 10 or 11, 64-bit.

## Install

1. Download `duvalbr-win64.zip` from Releases and extract it into a new folder, not into the game's.
2. Run `duvalbr-launcher.exe` and choose your game folder.
3. Install what the **Runtimes** page lists.
4. Coming from another port of this family? **PC Setup** brings over saves, settings, mods and prepared shaders, and changes nothing in the old folder.

The first start prepares the shaders, which takes from a few minutes to half an hour. Later starts reuse compatible shaders. Windows may still show an unknown publisher. When a release includes a `.sig` file, [verify the archive signature](docs/SIGNATURES.md) before extracting it.

More: [recommended settings](docs/RECOMMENDED_CONFIG.md) · [mods](docs/mods.md) · [how it behaves](docs/TECHNICAL_REPORT.md) · [roadmap](docs/ROADMAP.md)

## Copies and forks

The code is free under [GPL-3.0-or-later](LICENSE): you may change and share it if you keep the credits, say what you changed and publish your source too. The **DUVALBR name and logo** are not part of that. A modified version needs a name and a logo of its own; see [the terms](ATTRIBUTION.md#the-name-and-the-logo).

## Em português

O DUVALBR roda no Windows a versão de Xbox Series do GTA VI, com launcher próprio, controles de mouse e teclado de verdade e um painel no jogo (F10) para mudar os gráficos. É gratuito, de código aberto e totalmente traduzido.

1. Baixe o `duvalbr-win64.zip` em Releases e extraia numa pasta nova, fora da pasta do jogo.
2. Abra o `duvalbr-launcher.exe` e escolha a pasta do seu jogo.
3. Instale o que a página **Runtimes** listar.

Você precisa ter a sua própria cópia do jogo: aqui não há nenhum arquivo dele. A primeira abertura prepara os shaders e demora; as próximas são rápidas. Ainda não testamos em placas Radeon e Arc. **O único download oficial é o desta página.** O código é livre, mas versões modificadas precisam de outro nome e outro logo, e têm que manter os créditos.

Quando a versão incluir um arquivo `.sig`, [confira a assinatura de SrWick190202](docs/SIGNATURES.md) antes de extrair o ZIP. O Windows ainda pode mostrar “editor desconhecido”.

Achou um problema? Use *Relatar um problema* no launcher e abra uma issue aqui.

## The Native Version (optional)

DUVALBR can also run the game as a Windows program of its own, made on your PC from your own copy of the game. The classic version stays the default, and it starts by itself whenever the native one cannot.

- **Turn it on:** launcher → **Play** → **Experimental: Native PC renderer** (off by default). Saves, `settings.ini`, key bindings and mods are the same for both.
- **The first start prepares the game once.** The **Play** tab shows both steps and the time left:
  1. *Converting the game's shaders*, about 10 minutes on a fast processor.
  2. *Building pipelines*, a few minutes up to half an hour. **Play now** starts the game and leaves the rest for after you close it.
- **You can stop at any time** with **Cancel**. What is made is kept, and the next start goes on from there. Later starts have nothing to prepare.
- **After an update** the shaders are converted again only if the new DUVALBR makes them differently. **Play now** uses the old ones for that session.
- **Space:** 7.5 GB free on the drive with DUVALBR for the first start, of which about 1.5 GB stay in use, and up to 3 GB for pipelines in the cache folder.
- **Where it is:** everything lies in the `native` folder beside `duvalbr.exe`. Nothing is written to the game's folder. `native\render.pack` and `native\duvalbr.exe` are made from your game: do not share them.
- **Options without effect there:** Kept mips, Texture streaming policy, LOD fade variants, Rain streak barrier fix, Shader Preparation and Lazy Pipeline Compilation belong to parts only the classic version has. The launcher says so at each of them.
- **If it does not start,** the reason is in the launcher's **Console**; its log is `duvalbr-native.log` behind **Open Logs Folder** there.

The native version comes from Hustler, Darner and LarpSandwich Native, among others; see [ATTRIBUTION.md](ATTRIBUTION.md).

---

## How it works

The game's processor code is ordinary x86-64, so it runs as it is. What a PC lacks is the console around it, and DUVALBR supplies that:

- **Loader** (`larp-loader`, `larp-pe`): a PE32+ loader that maps your copy of the program, lets Windows do the relocation and the TLS set-up, and connects its imports.
- **System** (`larp-hle`): the console's own libraries written anew, among them `xgameruntime`, `xmem` and `d3d12_xs`, with DirectStorage reads, saves, sound and controllers.
- **Graphics** (`larp-gpu`): the console's D3D12 calls carried out on the PC's Direct3D 12: command lists, descriptor heaps, root signatures and pipelines.
- **Shaders** (`larp-shader`): a recompiler that takes the console GPU's RDNA2 code and writes DXIL for your card. Programs that need care have HLSL replacements in `shaders/`.
- **Formats** (`larp-formats`): tiled textures, BCPack, and XMA2 and Opus sound.
- **Native version** (`native/`): makes a Windows program from your copy of the game, with a renderer of its own in `duvalbr-pc`.

There is more in [how it behaves](docs/TECHNICAL_REPORT.md) and in [the native renderer](native/docs/PC_RENDER.md).

## Tests

More than 7,000 automatic tests cover the port and its launcher, run with `cargo test` in the main folder, in `native` and in `launcher/src-tauri`. A handful fail, and [TEST_RESULTS.md](TEST_RESULTS.md) says which and why, together with everything measured in the game.

## Building from source (Windows x64)

Requirements: the Rust toolchain named in `rust-toolchain.toml` (`x86_64-pc-windows-msvc`), the Windows SDK with `dxc.exe`, and Node.js 22 or later.

`scripts\build-release.ps1` builds the whole package: the launcher's pages, the native version (`native/`, a workspace of its own), the program and the launcher. Its first lines describe what it needs.
