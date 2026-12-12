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

One step at a time, in this order; each step is tried in game on a GTX 1080 Ti before the next.

- [x] **The GTX 1080 Ti page in F10**, with *Far shadows, 1 frame in N*.
- [x] **Moved to PascalVODKA 0.8.0** (rebased on VODKA v0.7.0): merged from PascalVODKA's `main`, the fork's additions kept as they were. It builds and the fork's unit tests pass; the in game test is the next line.
- [ ] **In game test** of the two lines above: how far the shadows reach, and which N stutters least with MVFG 4x.
- [ ] **Even frame pacing for far shadows**: redraw one far cascade per frame instead of both on the same frame, so no frame is heavier than the others with frame generation on.
- [ ] **Small things**:
  - [ ] **F10 menu from a controller**: LB + RB + View (or View + Menu) opens and closes it, as in larp. Written, not tested in game yet.
- [ ] **0.9 render scale in the F10 menu** (`upscaler_mode`): PascalVODKA's launcher starts at 0.9, but the menu only offers the named steps.
- [ ] **Offer the tested additions to PascalVODKA**, one proposal each.
- [ ] **A repeatable benchmark**: fixed saves (indoors, street, driving, city, water) and scripted routes, to compare builds and settings against the measured run-to-run noise.
- [ ] **Research: longer shadow range.** Past about 50 m the GTX 10 has no shadows at all (on ray-tracing cards, rays draw them). Look for the title's own cascade sizes and whether they can be widened.

<details><summary>Done / Archive</summary>

</details>

<!-- Keep "Roadmap" and "Feuille de route (français)" identical: same lines in the same order, same boxes ticked, at every update. When the ticked boxes get many, move the oldest into each "Done / Archive" fold. -->

## Feuille de route (français)

Une étape à la fois, dans cet ordre ; chaque étape est essayée en jeu sur une GTX 1080 Ti avant la suivante.

- [x] **La page GTX 1080 Ti dans le menu F10**, avec *Far shadows, 1 frame in N*.
- [x] **Passage à PascalVODKA 0.8.0** (refaite sur VODKA v0.7.0) : fusionnée depuis le `main` de PascalVODKA, les ajouts du fork gardés tels quels. Elle se compile et les tests du fork passent ; l'essai en jeu est la ligne suivante.
- [ ] **Essai en jeu** des deux lignes du dessus : jusqu'où portent les ombres, et quel N saccade le moins avec MVFG 4x.
- [ ] **Rythme régulier pour les ombres lointaines** : redessiner une seule cascade lointaine par image, au lieu des deux sur la même image, pour qu'aucune image ne soit plus lourde que les autres quand la génération d'images est active.
- [ ] **Petites choses** :
  - [ ] **Menu F10 à la manette** : LB + RB + View (ou View + Menu) l'ouvre et le ferme, comme dans larp. Écrit, pas encore essayé en jeu.
- [ ] **Échelle de rendu 0.9 dans le menu F10** (`upscaler_mode`) : le lanceur de PascalVODKA démarre à 0.9, mais le menu ne propose que les paliers nommés.
- [ ] **Proposer à PascalVODKA les ajouts essayés**, une proposition par ajout.
- [ ] **Un banc d'essai répétable** : des sauvegardes fixes (intérieur, rue, conduite, ville, eau) et des trajets automatiques, pour comparer les versions et les réglages en tenant compte de l'écart mesuré d'un passage à l'autre.
- [ ] **Recherche : des ombres qui portent plus loin.** Au-delà d'environ 50 m, la GTX 10 n'a plus d'ombres du tout (sur les cartes à lancer de rayons, ce sont les rayons qui les dessinent). Chercher les tailles de cascades du jeu et voir si on peut les élargir.

<details><summary>Fait / Archives</summary>

</details>

## Using it

There is no release yet. Build `vodka.exe` from this repository as PascalVODKA does (`scripts\build-release.ps1`) and put it in place of the one in a PascalVODKA install.

## Contributing back

Each addition is also kept on its own branch, based on PascalVODKA's `main` with nothing else, so it can be proposed upstream on its own.

## License and credits

GPL-3.0-or-later, as PascalVODKA: see [LICENSE](LICENSE). The full credit chain is in [CREDITS.md](CREDITS.md).
