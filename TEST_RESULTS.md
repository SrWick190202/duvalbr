# Test results

What was measured, on which PC, and what was not tried. The frame rates are of this PC only.

[How it behaves and why](docs/TECHNICAL_REPORT.md) · [Changes](CHANGELOG.md)

## v1.0.3 development builds

### Gameplay before the latest startup change

Build `6565b52e`, Windows, RTX 5070 12 GB, Ryzen 7 8700F, 32 GB RAM, 1920 × 1080 at 180 Hz, DLSS Frame Generation 2×. The game used NVIDIA Streamline directly. In a manual session on December 31, 2026, 154 readings at roughly five-second intervals covered about 13 minutes of play. We excluded initial loading, a short transition and the exit menu. The figures are averages of the game's own counters.

| Gameplay | Rendered FPS | FPS with 2× | Longest base frame |
|---|---:|---:|---:|
| First three minutes | 28.6 | 58.2 | 59.2 ms |
| Full sample | 28.5 | 57.9 | 179.9 ms |
| Last three minutes | 28.8 | 58.4 | 140.7 ms |
| Last minute | 29.8 | 61.2 | 140.7 ms |

The GPU averaged 97.1% utilization during hardware sampling. Peak memory use was 10.7 GiB across the card and 8.8 GiB locally for the game. No sustained memory displacement occurred. This session cannot establish how the build behaves under that pressure. The game reused 9,108 cached pipeline states and wrote one new state.

Three frames exceeded 100 ms. They took 179.9, 134.3 and 140.7 ms, including 143.7, 107.5 and 109.7 ms respectively waiting for four cached graphics states. Their complete identifiers were missing from the initial queue.

A separate scripted session of 41.7 minutes averaged 65.3 FPS during 96 short runs, moving the player between starting points. In eight comparable night runs, the previous build averaged 63.4 FPS and this one averaged 63.0 FPS. Traffic, obstacles and the camera varied. These tests do not establish a sustained FPS improvement.

### Latest source

The opening queue now includes the four observed states. The catalog tests covered 109,313 entries. With a full history containing zero, two or all four of those states, each was submitted once within the original 3,072-slot baseline. The change keeps existing cache keys. A repeat gameplay session with this change is still pending.

On December 31, the standard suites passed 3,441 native, 4,813 classic, 490 launcher and 21 interface tests. A separate six-test run with the local catalog passed four additional tests normally skipped and repeated two standard checks. Across these runs, 8,769 distinct tests passed, zero failed and 268 remained skipped. Hardware gameplay coverage was limited to the RTX 5070.

## v1.0.2

The same PC and game build, native version, December 29, 2026 (local time).

| What | Result |
| --- | --- |
| The start without the "no controller" notice | Played with mouse and keyboard: the notice is gone, and the player had the pad two seconds after the game began, without a press. Its test passes, with the 481 others of the input. **Not tried with a controller** |
| This version in the game | Played for under three minutes, loading included: no crash and no error in its log. 33 to 41 FPS rendered and 66 to 81 shown with frame generation 2× while playing; the slowest frame after loading took 53 ms |
| Automatic tests of the native version | 2,489 pass, 2 fail, 146 are not run by themselves: the shader compiler's version, as in v1.0.0, and the wait of 2 ms described under v1.0.1, which failed with other heavy work beside it and passed 10 of 10 times alone |
| Automatic tests of the classic version | As in v1.0.1, with the same four of the old shader cache's failing |
| Automatic tests of the launcher | 484 pass, 0 fail; 16 of its interface pass |
| Microsoft Defender | Finds nothing in the package |

## v1.0.1

The same PC and game build, native version, December 29, 2026 (local time).

| What | Result |
| --- | --- |
| The guards against crashes | A build with them was played for ten minutes in the city without a crash. Whether each guard was needed there is not known |
| Memory that comes back first, shorter waits for glass and lights | A build with them was played for under three minutes, loading included, without a stop after loading. **Too short to prove either change** |
| DLSS 5 Style | On the card, without the game: three styles on three pictures of it. Natural against standard: contrast 42.9 to 40.7, 27.9 to 24.9 and 28.2 to 27.5; color 13.2 to 11.0, 17.4 to 13.3 and 84.1 to 82.5 (scale of 0 to 255). A style changed while the model runs gives the same picture as a start with it |
| This version as a whole, in the game | **Not played before it was published** |
| Automatic tests of the native version | 2,488 pass, 3 fail, 146 are not run by themselves. Two are the ones described under v1.0.0, of the shader compiler's version and of the driver's two copies. The third counts on another thread having begun within 2 ms; it failed once, with both suites running side by side, and passed 15 of 15 times after that |
| Automatic tests of the classic version | Graphics 3,739, system 940, game 96 and mods 30 pass. The same four of the old shader cache's fail as in v1.0.0 |
| Automatic tests of the launcher | 484 pass, 0 fail, 10 are not run by themselves; 16 of its interface pass |
| Microsoft Defender | Finds nothing in the package. It still took the small program that one of our tests writes for malware (`Wacatac.C!ml`), so that test runs only when asked for |
| Any Radeon or Arc card | **Not tried** |

### A minute in the city

The build before the DLSS 5 Style, played by hand at 1920 × 1080: DLAA, Ray Reconstruction, neural rendering, ray tracing in hardware, DLSS Frame Generation 2×. 65 seconds, from the end of loading until the map was opened.

| | |
| --- | --- |
| Rendered | 36.6 FPS on average, 33.3 in the slowest five seconds |
| Shown, with the generated frames | 68 to 78 FPS |
| Slowest frame | 49 ms |

One short run, with no measured route: it cannot be held against the 30.9 FPS of v1.0.0 below, which was longer and went through other streets.

## v1.0.0

One PC: Windows 11, Ryzen 7 8700F, 32 GB of memory, GeForce RTX 5070 with 12 GB (driver 621.47), a 1080p screen. Game build 1.0.2.1, native version, December 29, 2026.

| What | Result |
| --- | --- |
| Start, city, playing and closing, native version | Two sessions played by hand and one automatic run. No crash recorded in `crashes.log` |
| First start, no shader prepared | 121,627 pipelines in 13.8 minutes, none failed |
| A new build of the port, the driver's cache still there | The same 121,627 in 4.9 minutes |
| A start with nothing changed | All there, checked in 5 seconds; about 30 seconds from the program's start to the city, intro skipped |
| Automatic tests of the launcher | 483 pass, 0 fail, 10 are not run by themselves; 16 of its interface pass |
| Automatic tests of the native version | 2,476 pass, 1 to 3 fail, 141 are not run by themselves. One depends on the version of the shader compiler and also fails in the version DUVALBR was made from. The other fails about every second time, run alone too: it compares two copies the driver gives of the same pipeline, and 20 of their 1,830 bytes differ now and then. The third watches the memory of the whole of Windows and fails only when other heavy work runs beside it (6 of 6 pass alone) |
| Microsoft Defender | Finds nothing in the package, nor in the program made from the game, with and without FasterMP. On December 29 it took away a file of one of our tests (`Wacatac.C!ml`): a changed copy of Windows' own csrss.exe, which looks like a virus' work. The test now uses a small program of our own |
| Automatic tests of the classic version | Graphics 3,735, system 939, game 95 and mods 30 pass. Four of the old shader cache's fail, the same four as before our changes |
| The mouse and keyboard additions (drill, photo mode, Esc, tabs, weapon wheel) | Played in an earlier build of ours on another base. **Not played again in this version** |
| Frame rate against the version DUVALBR was made from, same scene and settings | **Not measured yet.** See below |
| Any Radeon or Arc card | **Not tried.** Only the automatic tests |
| Classic version, in the game | Not tried in this version |
| 30-series cards and older, less than 12 GB, a 4K screen | Not tried |
| Linux | Not supported for now |

### Frame rate in the city

Everything at its highest at 1920 × 1080: DLAA (DLSS at native resolution), Ray Reconstruction, neural rendering, ray-traced shadows and reflections, full textures. **No generated frames**, no frame limit. Noon, sunny. Each place was measured for five seconds, once, after it had loaded.

| Street level, looking into the city | Rendered FPS | Slowest frame |
| --- | --- | --- |
| Under the elevated train | 30.6 | 46.7 ms |
| Building site by the water | 33.1 | 41.8 ms |
| Car park near downtown | 34.3 | 42.3 ms |
| Avenue with palms | 36.0 | 40.4 ms |
| Under the motorway | 36.0 | 44.8 ms |
| Downtown crossing | 38.8 | 38.9 ms |
| **Average of the six** | **34.8** | |

| Other places of the same run | Rendered FPS |
| --- | --- |
| On the water, three places | 35.4 to 38.6 |
| On roofs with a view, three places | 37.1 to 41.2 |
| Looking down at the ground, on a dock or on a roof's edge, eleven places | 40.4 to 52.7 |
| Under water | 30.9, slowest frame 126.7 ms |

- **The graphics card is the limit**: 97 to 99 % in use at every place but the one under water (85 %).
- Memory on the card: 9.4 to 10.9 GB in use on the whole PC, of 12.
- The run was to visit 30 places and ended at the 25th, where the camera could not follow the player.
- Five seconds and one run are enough to find the slow places, not to prove a difference of a few FPS.

### A session played by hand

Same settings with DLSS Frame Generation 2×; 4.4 minutes in the city, without the first half minute.

| | |
| --- | --- |
| Rendered | 30.9 FPS |
| Shown, with the generated frames | 62.5 FPS |
| Slowest five seconds | 26 FPS rendered |
| Frames over 50 ms | 30 (6.8 a minute). A usual frame was about 33 ms |
| Frames over 100 ms | 1, of 127 ms, waiting for a shader |
| The port's memory on the card | 8.8 GB on average, 10.0 GB at the most |

The entry into the city is the roughest moment: single frames of up to 0.6 seconds.

### A crowd in the street, and another program on the card

One corner downtown at noon, everything at its highest unless said otherwise; 7,000 to 8,000 draws a frame from the people and cars that gathered. Six seconds each. Before the change of the waits below.

| | Rendered FPS | Shown |
| --- | --- | --- |
| DLSS Frame Generation 2×, nothing else on the card | 32 to 36 | 66 to 73 |
| 3×, the same | 29 to 31 | 88 to 93 |
| 4×, the same | 29 | about 115 |
| 2×, neural rendering off | 37 | 74 |
| 2×, DLSS Quality in place of DLAA | 40 | 80 |
| 2×, **a 3D program rendering on the same card** | 18 to 19 | 38 |

- The other program took over 2 GB of the card's memory. Windows gave the port 8.8 GB in place of 10.7 to 11.2 and moved 0.3 to 0.6 GB of it out to the PC's memory. The same surfaces then took the card 18 ms a frame instead of 2 to 4.
- The picture stood still for up to 1.1 s nine times in six minutes of a fight, each time for one shader the driver had to finish. From this version on the world's own drawings wait 4 ms for that at the most. Run once more for three minutes in the full street without an error, at about 34 rendered FPS; no shader was late there, so **the change has not been seen at work in the game yet.**
- The crowd is never the same twice: a difference of three FPS or less says nothing.

### 4K output on 12 GB does not work at these settings

The same settings with the output at 3840 × 2160, still at native resolution, ran at **4 to 8 FPS**: the port wanted 11.5 GB of the 10.8 GB that Windows gives it, so about 1 GB was moved out to the PC's memory. Another program was using the card while this session started and had been closed before most of these numbers; it stayed as slow. Use an upscaler mode below native, turn neural rendering off, or keep the output at the screen's resolution.

### Against the version DUVALBR was made from

There is no fair comparison yet. The only earlier session on this PC was limited to 30 FPS, along another route:

| | Earlier version, 7.1 minutes in the city | DUVALBR, 4.4 minutes in the city |
| --- | --- | --- |
| Limit | 30 FPS | none |
| Rendered | 29.7 FPS | 30.9 FPS |
| Frames over 50 ms, a minute | 4.1 | 6.8 |
| Frames over 100 ms | 12, the longest 662 ms | 1, of 127 ms |
| Memory on the card, at the most | 9.3 GB | 10.0 GB |

**These two columns do not show that either is faster.** All twelve long waits of the earlier session were for shaders met for the first time, and a limit makes the time between frames steadier. DUVALBR's own changes are controls, launcher, parts for Radeon and low latency without NVIDIA's driver; nothing in them is meant to raise the frame rate of a GeForce. A run of both through [the same scene](native/docs/scenes/comparison.txt) is still to be done.

### Do it yourself

The scenes are files that anyone can run, on a **copy** of the data folder:

- [`slow-places.txt`](native/docs/scenes/slow-places.txt): the search above, without the place that ended it.
- [`comparison.txt`](native/docs/scenes/comparison.txt): six places with up to seven settings each, for two builds or two cards. Not run to its end by us yet.
- [`4k-on-12gb.txt`](native/docs/scenes/4k-on-12gb.txt): which settings reach 30 FPS with a 4K output. Not run yet.

Set `LARP_SCENE=<file>`, `LARP_SCENE_END=quit`, `LARP_DATA_DIR=<the copy>` and `LARP_FRAME_TIMES=<file>`, start the game, touch nothing, then:

```
node scripts/scene-report.mjs <native log> <frame times file>
```
