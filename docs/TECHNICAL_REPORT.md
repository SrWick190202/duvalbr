# How DUVALBR behaves, and why

What was done for v1.0.0, how each part behaves in play and what is known not to be good yet. The numbers behind it are in [TEST_RESULTS.md](../TEST_RESULTS.md), whose work each part is built on is in [ATTRIBUTION.md](../ATTRIBUTION.md).

## What was done

| Part | What changed | How it behaves |
| --- | --- | --- |
| Safe drill | The meter takes the left and right mouse button, each for its side | Only while the drill's screen is open |
| Photo mode | Camera with the mouse, zoom on its buttons, options on the wheel | Only in photo mode; the pad works as before |
| Esc | Goes one step back in menus, the map, the phone and photo mode | On foot it opens the pause menu as before |
| Menus | Tabs can be clicked, the row under the pointer lights up | |
| Weapons | The wheel changes the weapon on foot through the game's own weapon wheel | |
| Launcher | Icon rail, one information bar at the top, own colours, logo and opening; Portuguese (Brazil) complete | Its own data folder. Updates only from this repository |
| Radeon | Draws at which drivers stopped are spaced out; own shadow programs on the RX 6000; no grid of dots in fog on the RX 9000 | By themselves on those cards. A GeForce does not run them |
| Radeon, optional | AMD Anti-Lag 2; the game's memory kept ready for the card | Off until chosen in Settings, Advanced |
| Low latency | Without NVIDIA's driver the port holds the game's ticks itself | On Radeon and Arc. On a GeForce Reflex does it, as before |
| Linux | Its scripts are gone | See the [roadmap](ROADMAP.md) |

The switches of the parts for Radeon, with what each does, are in the table of [PC_RENDER.md](../native/docs/PC_RENDER.md).

## Starting

1. **The first start prepares every shader**, 121,627 pipelines. On an 8-core processor that took 13.8 minutes, on all its cores. It happens once for a card, a driver and a build of the port.
2. **A new build of the port** prepares them again. What the driver still has makes that much shorter, 4.9 minutes here.
3. **A start with nothing changed** only checks them, 5 seconds here.

Moving or copying the folder can count as a new program for the graphics driver. Then the long preparation begins again.

## Frame rate

- **At 1080p with everything on, the graphics card decides.** An RTX 5070 was 97 to 99 % busy at 23 of 24 places. A faster processor would not help there; a lower upscaler mode does.
- **Generated frames cost real ones.** With 2× on, the screen gets twice the frames that are rendered, but fewer are rendered, because the card also has to make the others. How it feels under the hand follows the rendered ones.
- **Where it is slow:** wide views at street level into the city, with traffic, trees and glass. The slowest place found was under the elevated train.
- **A frame limit steadies it.** Without one the frame rate follows the view, here from 31 to 53 rendered.

## Hitches

| When | Why | What helps |
| --- | --- | --- |
| Entering the city, up to 0.6 s | The world, its textures and its first shaders come in together | Nothing to be done by the player; it ends within the first half minute |
| Now and then in play, 60 to 130 ms here | A shader is met that was not ready | Fewer with every session, as they stay on the disk |
| 50 to 55 ms, a few a minute with everything on | A usual frame takes 33 ms there; busy moments take one and a half times that | A lower upscaler mode, or a frame limit |

The log names the longest causes of every long frame (`long frame` in the native log).

## Memory on the card

- 1080p with everything on: up to 10.0 GB for the port. A 12 GB card manages, with little to spare for other programs.
- **4K output drawn at full 4K does not fit in 12 GB** with neural rendering, ray tracing and full textures. The rest is moved to the PC's memory and the frame rate falls to 4 to 8. The port does not lower anything by itself then.
- An upscaler mode below native draws a smaller picture: Performance draws 4K from 1920 × 1080, Quality from 2560 × 1440.
- On a 1080p screen a 4K output only smooths edges. It costs four times the pixels.

## Known issues and what is open

- No Radeon and no Arc card has been tried by us.
- The mouse and keyboard additions were played in an earlier build, not again in this one.
- The scene that compares two builds has not been run to its end.
- The memory warning on the Play page is an estimate, set by what was measured on one 12 GB card. It warns; it changes nothing by itself.
- In the F10 panel, long explanations are in English in some languages. The F9 readings and the performance alerts are in English in all of them.
- Windows only.

## Reporting

Launcher, **Report a problem**: it makes a zip with the logs and the settings. Say the card, the driver, the resolution and what you were doing.
