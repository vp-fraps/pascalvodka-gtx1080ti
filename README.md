# PascalVODKA, GTX 1080 Ti fork

A small side project built on **[PascalVODKA](https://github.com/CheatoOfficial/pascalvodka)**. It adds features on its own, tuned and measured on a **GTX 1080 Ti**, and offers them back to PascalVODKA.

Everything else (installation, settings, performance, the projects it builds on) is PascalVODKA's: see [its README](https://github.com/CheatoOfficial/pascalvodka#readme). This fork follows PascalVODKA's `main` and changes as little as possible.

**No game files**: like PascalVODKA, this repository contains no game files, code, assets, saves or caches. Supply your own copy of the title.

## What it adds

Every addition is on the **GTX 1080 Ti** page of the F10 menu (between *Untested* and *Controls*) and in the `[gtx1080ti]` section of `settings.ini`. Each one is **off by default**, so the fork behaves like PascalVODKA until you turn one on.

| Setting | What it does |
|---|---|
| **Far shadows, 1 frame in N** (off, 1 in 2, 3, 4, 6) | Keeps the far shadow cascades instead of dropping them (`LARP_SKIP_SHADOW_MESH=far`), and redraws them only one frame in N. Between redraws they are frozen in place, so they do not slide as the camera moves. Applies live, from the next frame. `LARP_SHADOW_FAR_EVERY` sets it from the environment; `LARP_SHADOW_FAR_FREEZE=0` turns the freeze off for testing. Only **1 in 3** has been played so far (on the earlier GTX 10 pack); 2, 4 and 6 run the same code, unit-tested for every N, and are not tried in game yet. Both far cascades are redrawn on the same frame for now (see step 4). |

## Roadmap

One step at a time; each step is tried in game on a GTX 1080 Ti before the next.

1. **Done: the GTX 1080 Ti page in F10**, with *Far shadows, 1 frame in N*.
2. **Done: moved to PascalVODKA 0.8.0** (rebased on VODKA v0.7.0): merged from PascalVODKA's `main`, the fork's additions kept as they were. It builds and the fork's unit tests pass; the in game test comes with step 3.
3. **In game test** of steps 1 and 2: how far the shadows reach, and which N stutters least with MVFG 4x.
   - First try on a GTX 1080 Ti: the far shadows flickered and slid in turns. Cause: the first far draw of each command list was still drawn on resting frames, so the freeze took the atlas for freshly drawn and left the frame's constants alone. Fixed on the branch `ombres-gel-correctif`, which also logs a `shadows: check` line every few seconds (frames drawn and resting, far draws that got through, what the freeze did). To be played again before it goes to `main`.
4. **Even frame pacing for far shadows**: redraw one far cascade per frame instead of both on the same frame, so no frame is heavier than the others with frame generation on.
5. **Small things**:
   - **F10 menu from a controller**: LB + RB + View (or View + Menu) opens and closes it, as in larp. Written, not tested in game yet.
6. **0.9 render scale in the F10 menu** (`upscaler_mode`): PascalVODKA's launcher starts at 0.9, but the menu only offers the named steps.
7. **Offer the tested additions to PascalVODKA**, one proposal each.
8. **A repeatable benchmark**: fixed saves (indoors, street, driving, city, water) and scripted routes, to compare builds and settings against the measured run-to-run noise.
9. **Research: longer shadow range.** Past about 50 m the GTX 10 has no shadows at all (on ray-tracing cards, rays draw them). Look for the title's own cascade sizes and whether they can be widened.

## Using it

There is no release yet. Build `vodka.exe` from this repository as PascalVODKA does (`scripts\build-release.ps1`) and put it in place of the one in a PascalVODKA install.

## Contributing back

Each addition is also kept on its own branch, based on PascalVODKA's `main` with nothing else, so it can be proposed upstream on its own.

## License and credits

GPL-3.0-or-later, as PascalVODKA: see [LICENSE](LICENSE). The full credit chain is in [CREDITS.md](CREDITS.md).
