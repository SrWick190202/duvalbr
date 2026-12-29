# The launcher's design

One picture carries it: **a sunset over the sea lies across the top of the window**, with the chrome logo in front of it. Everything else is sheets of dark, frosted glass that stay quiet.

- **Frame** (`src/ui.css`): the pages' names on the first bar; under it an information bar with the state of the game, the graphics card, the engine, the problem report and the version. No footer.
- **Colours** (`src/theme.css`): violet night `#0e0819`, plum `#1f1236`, sunset pink `#ff7a9e` for what is chosen, a gradient from orange to pink with dark ink for the main button, warm white `#fff5f0` for text. The in-game panels use the same ones (`crates/larp-gpu/src/overlay/theme.rs`).
- **Light:** the sheets brighten softly under the pointer, on their edge and inside (`src/liquid-glass.ts`, `--sheet-glow` and `--sheet-lamp`).
- **Type:** Unbounded for titles and buttons, Archivo for all else. Sentence case, no spaced capitals, no single coloured word in a title.
- **Movement:** the opening film of the logo, the piece of glass under a chosen tab or option, and the light under the pointer. Nothing moves behind a running game, and reduced motion is respected.
- **Pictures:** the logo (`src/logo3d.ts`), the scene and the icon were drawn for this project; none comes from the game.
