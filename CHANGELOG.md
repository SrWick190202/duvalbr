# Changelog

## v1.0.3 (not released yet)

- **Launcher.** Play, hardware detection and presets share the native adapter ranking. A start filters options for the selected vendor without changing a saved profile. With FSR available on Radeon, an imported DLSS selection can use FSR for the session. Automatic RTX 50 starts use Streamline directly. Custom paths, INT8 and standalone XeMFG remain explicit choices. The launcher reuses its GPU query and diagnostic buffer.
- **Frame times.** Record waits for NVIDIA feature access separately. Keep ordinary command recording outside that lock. On larger cards with sustained displacement, use tighter local texture gaps and allow a small, bounded compaction during streaming. Short pressure spikes can keep a resident neural model alive. The shader keys and graphics presets are unchanged.

- **Buffer bursts.** When Windows displaces memory on direct-upload cards with at least 10 GiB, a background worker can prepare up to 48 MiB of buffer space from shared memory. Local space is used first. Shared buffer allocations are capped at 128 MiB on this path. No live geometry is moved.
- **Neural rendering.** On 10–12 GiB budgets, an already running model can survive a brief dip in available memory. Sustained pressure and critical shortages still pause it. Automatic recovery uses the existing background preparation queue when available.
- **Texture transfers.** Cards with at least 10 GiB keep streamed textures local under measured pressure. The renderer still trims caches and can use shared memory if a local allocation fails again after reclamation. Manual placement and the policy for smaller cards remain available. During streaming, routine compaction backs off. The CPU tracks partially occupied local buffer heaps so new tiles can fill holes without copying live buffers.
- **Area loading.** After entering the world, the existing background worker can prepare a catalogued pipeline when the engine creates it for an area. It reuses existing states and checks frame time, memory and pending work before requesting a missing state. The queue is bounded and adds no overlay. `LARP_PC_AREA_WARMUP=0` disables these hints.
- **First draws.** Startup prioritizes 70 observed pipeline states, including the four involved in three stalls on an RTX 5070. With a long local history the renderer now queues missing priority states before the rest of that history fills the available slots. This uses the existing memory budget and cache. Automatic loading can use up to 64 spare slots for related states already cached on disk. If another program prevents writing the cache, gameplay can still read complete, compatible entries. New entries can be saved again on the next writable start.

- **Smaller updates.** The launcher leaves identical files in place, including shader files and Direct3D. During preparation, the native renderer can share byte-identical pipeline data between names. Existing caches remain readable. Changes to the driver or rendering inputs may still require preparation.
- **Less background work.** The hidden launcher reads the native log less often and limits the memory used by its console. The game keeps its full log.
- **RTX 40 guidance.** The launcher explains 2× DLSS Frame Generation and labels the optional, unsigned openNR path for DLSS 5 as experimental. No settings change automatically.
- **Release signatures.** Signed builds have a separate signature for the portable archive and another for its checksums. See [verification instructions](docs/SIGNATURES.md).

- **A look of our own, and themes to choose from:** the launcher has a new picture, drawn from nothing for DUVALBR: the beach, with its wide sand, pink parasols, the yellow lifeguard tower, the bushes and trees of the dune and the hotels behind them. It comes at night (black, the new default), at sunset and in the morning (a light theme), each with its own colors, beside the plain Obsidian, Paper and Ink. The new "Theme" button at the top changes it at once, and the panels in the game (F9, F10) follow at the next start.
- **Memory in long sessions.** The native renderer keeps the previous texture priorities. When Windows repeatedly moves data off the card, the renderer releases idle depth scratch copies in smaller batches. Original depth images stay intact. The usual 1,800-frame wait still applies outside recovery with the default settings. The frame rate impact still needs in-game testing.
- **Clean photos (native version):** a photo of Photo Mode no longer has the frame rate panel or the "Photo saved" notice of the one before on it. They stay on the screen.
- **Photos without a stop (native version):** taking a photo or a screenshot held the game for a whole frame, 30 to 40 ms. Now it goes on, and the picture is written beside it.
- **The card's memory (native version):** the port learns how much the card really holds. Windows promises more than there is: on a card with 12 GB, memory went out of the card nearly 2 GB before the promised limit, and frames took up to four times as long. What is only kept for later goes back before that point, and when something had to leave all the same, textures make room for what the picture is drawn into (`LARP_PC_VRAM_EDGE=0`: as before).

## v1.0.2 (2026-12-30)

- **No more "no controller" notice at the start (native version):** with a mouse and keyboard or with a controller, the game knows at once that there is something to play with. Before, it said so until the first key. With mouse and keyboard turned off and no controller, it still says it.
- **PC setup page:** its button is in Portuguese (Brazil) too when there is nothing to fix.

## v1.0.1 (2026-12-30)

- **DLSS 5 Style:** natural, standard or cinematic, in the launcher (Upscaling) and in F10, at once. Natural is the usual one now: on pictures of the game it had deeper blacks and up to 30% more color than standard, which every version before had. A style chosen in the older menu, or under VODKA's name for it (`neural_rendering_style`), is kept.
- **Memory comes back to the card (native version):** when Windows moves part of the card's memory out, the game's textures move back as soon as there is room. In busy places that could stand still for minutes behind work that was allowed to wait, and the picture stayed slow. It goes first now (`LARP_PC_RECOVERY_FIRST=0`: as before).
- **Fewer stops for glass, smoke and lights (native version):** they wait 4 ms at the most for a program the driver still has to finish, like the rest of the world, and show as soon as it is ready. One had held the game for 0.8 seconds (`LARP_PC_RENDER_WORLD_WAIT_BLENDED=0`: as before).
- **Fewer crashes (native version):** eight faults of the game's own that could close it or leave it frozen are guarded: two objects touching while one of them is taken away, something hanging on an object that breaks, legs and feet of a character without a physical body, hair, cloth and chains whose memory moved, an area cleared while it is being filled (also on fast travel), an interior still loading, and two small pools of jobs that ran empty in busy places. Found and corrected by PengVIn; each can be turned off by its own variable. They have been tested against the game's program, not yet over long play.
- **Updates page:** says who makes DUVALBR, beside the link to GitHub.

## v1.0.0 (2026-12-29): first release of DUVALBR

- **Safe drill:** the left and right mouse buttons work the meter on their own side.
- **Photo mode:** camera with the mouse, zoom on its buttons, options on the wheel.
- **Esc goes back** in menus, on the map, on the phone and in photo mode.
- **Menus:** tabs can be clicked and the row under the pointer is highlighted.
- **Weapons:** the wheel changes the weapon on foot through the game's weapon wheel.
- **Radeon (native version):** the draws that made drivers stop are spaced out, by itself on every Radeon; a grid of bright dots in fog is gone on the RX 9000 series; AMD Anti-Lag 2 and keeping the game's memory ready are new options (Settings, Advanced). None of this has been played on a Radeon by us yet.
- **Low latency on every card (native version):** without NVIDIA's driver the port holds the game's ticks itself.
- **Windows only for now.** The scripts for Linux are gone; see [docs/ROADMAP.md](docs/ROADMAP.md).
- **Launcher:** new layout with an icon rail, logo, colours, icon and opening; the in-game panels follow them. Complete Portuguese (Brazil) texts.
- **F10 panel:** the launcher's layout (icon rail, sunset, page titles) and the launcher's language. Portuguese (Brazil) is complete; the other languages have the common words, and longer explanations may still be in English.
- **Fewer stops in play (native version):** a drawing whose program the driver still has to finish no longer holds the whole game. The world waits 4 ms for it at the most and shows it as soon as it is ready. What the driver lost of the prepared programs is found and made again before the next start, on every PC.
- **F10 panel, mouse wheel:** it scrolls the list three rows a notch, in both versions; while a value is being chosen it steps through the values. The game does not get the wheel meanwhile.
- **Updates page:** says whether there is a newer version, that this one is the latest, that none has been published, or why the check failed. New versions come from this repository only.
- **Page headers:** an icon, the title and one short line. The settings' sub-pages are one bar with icons; search and Reset tab stand below it, and Share settings is on Game & Paths.
- **Quick settings** in three groups: picture, smoothness, how the game runs.
- **Memory warning:** Play says when the chosen resolution and options may not fit the card's memory, and offers a smaller one.

What came before this version, and by whom, is in [ATTRIBUTION.md](ATTRIBUTION.md).
