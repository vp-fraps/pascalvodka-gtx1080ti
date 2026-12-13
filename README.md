# PascalVODKA, GTX 1080 Ti fork

A small side project built on **[PascalVODKA](https://github.com/CheatoOfficial/pascalvodka)**. It adds features on its own, tuned and measured on a **GTX 1080 Ti**, and offers them back to PascalVODKA.

Everything else (installation, settings, performance, the projects it builds on) is PascalVODKA's: see [its README](https://github.com/CheatoOfficial/pascalvodka#readme). This fork follows PascalVODKA's `main` and changes as little as possible.

**No game files**: like PascalVODKA, this repository contains no game files, code, assets, saves or caches. Supply your own copy of the title.

## What it adds

Every addition is on the **GTX 1080 Ti** page of the F10 menu (between *Untested* and *Controls*) and in the `[gtx1080ti]` section of `settings.ini`. Each one is **off by default**, so the fork behaves like PascalVODKA until you turn one on.

| Setting | What it does |
|---|---|
| **Far shadows, 1 frame in N** (off, 1 in 3, 1 in 6) | Keeps the far shadow cascades instead of dropping them (`LARP_SKIP_SHADOW_MESH=far`), and redraws them only one frame in N. Between redraws they are frozen in place, so they do not slide as the camera moves. Applies live, from the next frame. `LARP_SHADOW_FAR_EVERY` (`3` or `6`) sets it from the environment; `LARP_SHADOW_FAR_FREEZE=0` turns the freeze off for testing. Both rhythms have been played on a GTX 1080 Ti: no flicker, no shift; in 1 in 6 the far shadows advance in small steps when driving. Both far cascades are redrawn on the same frame for now (see *Far shadows without jolts* in the roadmap). |

## Roadmap

- [x] **The GTX 1080 Ti page in F10**, with *Far shadows, 1 frame in N*.
- [x] **Moved to PascalVODKA 0.8.0** (rebased on VODKA v0.7.0): merged from PascalVODKA's `main`, the fork's additions kept as they were.
- [x] **Moved to PascalVODKA 0.8.1** (native rendering: the render scale holds with the upscaler off, FSR's native mode): merged the same way.
- [x] **Far shadows offered to PascalVODKA**: [pull request #13](https://github.com/CheatoOfficial/pascalvodka/pull/13), on its Picture page, off by default.
- [x] **Far shadows that hold between redraws** (fix): on the first try on a GTX 1080 Ti the far shadows flickered and slid in turns. Cause: the first far draw of each command list was still drawn on resting frames, so the freeze took the atlas for freshly drawn and left the frame's constants alone. Fixed, and played in 1 in 3 and in 1 in 6: no flicker, no shift (in 1 in 6 the far shadows advance in small steps when driving). The setting now offers these two rhythms only. The log has a `shadows: check` line every few seconds (frames drawn and resting, far draws that got through, what the freeze did).
- [x] **F10 menu from a controller**: LB + RB + View (or View + Menu) opens and closes it, as in larp. Played.

### To do, in this order

Each one is tried in game on a GTX 1080 Ti before the next.

- [ ] **A repeatable benchmark** (the next thing to do): fixed saves (indoors, street, driving, city, water) and scripted routes, to compare builds and settings against the measured run-to-run noise.
- [ ] **Measure what each stage of a frame costs on the 1080 Ti** (shadows, lighting, water, fog, reflections, upscaling…) to know where the card spends its time, then lighten the three or four most expensive ones.
- [ ] **Measured settings for the GTX 1080 Ti**: what each of the game's settings costs against what it brings on screen.
- [ ] **Far shadows without jolts**: instead of redrawing both far cascades on the same frame (one frame in N is heavier, which makes frame generation stutter), redraw one of them per frame.

### Later

- [ ] **Offer the tested additions to PascalVODKA**, one proposal each.
- [ ] **Smoother far shadows**: redraw a piece of them every frame instead of all of them one frame in N.
- [ ] **Research: longer shadow range** (paused: nothing found so far). Past about 50 m the GTX 10 has no shadows at all (on ray-tracing cards, rays draw them). Look for the title's own cascade sizes and whether they can be widened.

<details><summary>Done / Archive</summary>

</details>

<!-- Keep "Roadmap" and "Feuille de route (français)" identical: same lines in the same order, same boxes ticked, at every update. When the ticked boxes get many, move the oldest into each "Done / Archive" fold. -->

## Feuille de route (français)

- [x] **La page GTX 1080 Ti dans le menu F10**, avec *Far shadows, 1 frame in N*.
- [x] **Passage à PascalVODKA 0.8.0** (refaite sur VODKA v0.7.0) : fusionnée depuis le `main` de PascalVODKA, les ajouts du fork gardés tels quels.
- [x] **Passage à PascalVODKA 0.8.1** (rendu natif : l'échelle de rendu agit sans upscaler, mode natif de FSR) : fusionnée de la même façon.
- [x] **Ombres lointaines proposées à PascalVODKA** : [pull request n° 13](https://github.com/CheatoOfficial/pascalvodka/pull/13), dans sa page Picture, coupées par défaut.
- [x] **Ombres lointaines qui tiennent entre deux dessins** (correctif) : au premier essai sur une GTX 1080 Ti, les ombres lointaines clignotaient et glissaient dans les virages. Cause : sur les images où les cascades lointaines se reposent, le premier dessin lointain de chaque liste de commandes était quand même dessiné ; le gel croyait alors l'atlas fraîchement redessiné et laissait les constantes de l'image telles quelles. Corrigé, et joué en 1 in 3 et en 1 in 6 : ni clignotement ni décalage (en 1 in 6, les ombres lointaines avancent par petits pas en voiture). Le réglage ne propose plus que ces deux rythmes. Le journal a une ligne `shadows: check` toutes les quelques secondes (images dessinées et au repos, dessins lointains passés quand même, ce que le gel a fait).
- [x] **Menu F10 à la manette** : LB + RB + View (ou View + Menu) l'ouvre et le ferme, comme dans larp. Joué.

### À faire, dans l'ordre

Chaque point est essayé en jeu sur une GTX 1080 Ti avant le suivant.

- [ ] **Un banc d'essai répétable** (la prochaine chose à faire) : des sauvegardes fixes (intérieur, rue, conduite, ville, eau) et des trajets automatiques, pour comparer les versions et les réglages en tenant compte de l'écart mesuré d'un passage à l'autre.
- [ ] **Mesurer le coût de chaque étape de l'image sur la 1080 Ti** (ombres, éclairage, eau, brouillard, reflets, agrandissement…) pour savoir où la carte passe son temps, puis alléger les trois ou quatre plus chères.
- [ ] **Réglages mesurés pour la GTX 1080 Ti** : le coût de chaque réglage du jeu contre ce qu'il apporte à l'écran.
- [ ] **Ombres lointaines sans à-coups** : au lieu de redessiner les deux cascades lointaines sur la même image (une image sur N plus lourde, ce qui fait saccader la génération d'images), en redessiner une par image.

### Plus tard

- [ ] **Proposer à PascalVODKA les ajouts essayés**, une proposition par ajout.
- [ ] **Ombres lointaines plus douces** : en redessiner un morceau à chaque image au lieu de tout une image sur N.
- [ ] **Recherche : des ombres qui portent plus loin** (en pause : rien trouvé pour l'instant). Au-delà d'environ 50 m, la GTX 10 n'a plus d'ombres du tout (sur les cartes à lancer de rayons, ce sont les rayons qui les dessinent). Chercher les tailles de cascades du jeu et voir si on peut les élargir.

<details><summary>Fait / Archives</summary>

</details>

## Using it

There is no release yet. Build `vodka.exe` from this repository as PascalVODKA does (`scripts\build-release.ps1`) and put it in place of the one in a PascalVODKA install.

## Contributing back

Each addition is also kept on its own branch, based on PascalVODKA's `main` with nothing else, so it can be proposed upstream on its own.

## License and credits

GPL-3.0-or-later, as PascalVODKA: see [LICENSE](LICENSE). The full credit chain is in [CREDITS.md](CREDITS.md).
