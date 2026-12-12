# PascalVODKA, GTX 1080 Ti fork

A small side project built on **[PascalVODKA](https://github.com/CheatoOfficial/pascalvodka)**. It adds features on its own, tuned and measured on a **GTX 1080 Ti**, and offers them back to PascalVODKA.

Everything else (installation, settings, performance, the projects it builds on) is PascalVODKA's: see [its README](https://github.com/CheatoOfficial/pascalvodka#readme). This fork follows PascalVODKA's `main` and changes as little as possible.

**No game files**: like PascalVODKA, this repository contains no game files, code, assets, saves or caches. Supply your own copy of the title.

## What it adds

Every addition is on the **GTX 1080 Ti** page of the F10 menu (between *Untested* and *Controls*) and in the `[gtx1080ti]` section of `settings.ini`. Each one is **off by default**, so the fork behaves like PascalVODKA until you turn one on.

| Setting | What it does |
|---|---|
| **Far shadows, 1 frame in N** (off, 1 in 2, 3, 4, 6) | Keeps the far shadow cascades instead of dropping them (`LARP_SKIP_SHADOW_MESH=far`), and redraws them only one frame in N. Between redraws they are frozen in place, so they do not slide as the camera moves. Applies live, from the next frame. `LARP_SHADOW_FAR_EVERY` sets it from the environment; `LARP_SHADOW_FAR_FREEZE=0` turns the freeze off for testing. |

## Roadmap

- [x] **The GTX 1080 Ti page in F10**, with *Far shadows, 1 frame in N*.
- [x] **Moved to PascalVODKA 0.8.0** (rebased on VODKA v0.7.0): merged from PascalVODKA's `main`, the fork's additions kept as they were.

### To do, in this order

Each one is tried in game on a GTX 1080 Ti before the next.

- [ ] **A repeatable benchmark** (the next thing to do): fixed saves (indoors, street, driving, city, water) and scripted routes, to compare builds and settings against the measured run-to-run noise.
- [ ] **Measure what each stage of a frame costs on the 1080 Ti** (shadows, lighting, water, fog, reflections, upscaling…) to know where the card spends its time, then lighten the three or four most expensive ones.
- [ ] **F10 menu from a controller**: LB + RB + View (or View + Menu) opens and closes it, as in larp. Written, to be tried in game.
- [ ] **Far shadows without jolts**: instead of redrawing both far cascades on the same frame (one frame in N is heavier, which makes frame generation stutter), redraw one of them per frame.

### Later

- [ ] **Offer the tested additions to PascalVODKA**, one proposal each.
- [ ] **Research: longer shadow range** (paused: nothing found so far). Past about 50 m the GTX 10 has no shadows at all (on ray-tracing cards, rays draw them). Look for the title's own cascade sizes and whether they can be widened.

<details><summary>Done / Archive</summary>

</details>

<!-- Keep "Roadmap" and "Feuille de route (français)" identical: same lines in the same order, same boxes ticked, at every update. When the ticked boxes get many, move the oldest into each "Done / Archive" fold. -->

## Feuille de route (français)

- [x] **La page GTX 1080 Ti dans le menu F10**, avec *Far shadows, 1 frame in N*.
- [x] **Passage à PascalVODKA 0.8.0** (refaite sur VODKA v0.7.0) : fusionnée depuis le `main` de PascalVODKA, les ajouts du fork gardés tels quels.

### À faire, dans l'ordre

Chaque point est essayé en jeu sur une GTX 1080 Ti avant le suivant.

- [ ] **Un banc d'essai répétable** (la prochaine chose à faire) : des sauvegardes fixes (intérieur, rue, conduite, ville, eau) et des trajets automatiques, pour comparer les versions et les réglages en tenant compte de l'écart mesuré d'un passage à l'autre.
- [ ] **Mesurer le coût de chaque étape de l'image sur la 1080 Ti** (ombres, éclairage, eau, brouillard, reflets, agrandissement…) pour savoir où la carte passe son temps, puis alléger les trois ou quatre plus chères.
- [ ] **Menu F10 à la manette** : LB + RB + View (ou View + Menu) l'ouvre et le ferme, comme dans larp. Écrit, à essayer en jeu.
- [ ] **Ombres lointaines sans à-coups** : au lieu de redessiner les deux cascades lointaines sur la même image (une image sur N plus lourde, ce qui fait saccader la génération d'images), en redessiner une par image.

### Plus tard

- [ ] **Proposer à PascalVODKA les ajouts essayés**, une proposition par ajout.
- [ ] **Recherche : des ombres qui portent plus loin** (en pause : rien trouvé pour l'instant). Au-delà d'environ 50 m, la GTX 10 n'a plus d'ombres du tout (sur les cartes à lancer de rayons, ce sont les rayons qui les dessinent). Chercher les tailles de cascades du jeu et voir si on peut les élargir.

<details><summary>Fait / Archives</summary>

</details>

## Using it

There is no release yet. Build `vodka.exe` from this repository as PascalVODKA does (`scripts\build-release.ps1`) and put it in place of the one in a PascalVODKA install.

## Contributing back

Each addition is also kept on its own branch, based on PascalVODKA's `main` with nothing else, so it can be proposed upstream on its own.

## License and credits

GPL-3.0-or-later, as PascalVODKA: see [LICENSE](LICENSE). The full credit chain is in [CREDITS.md](CREDITS.md).
