# PascalVODKA, GTX 1080 Ti fork

A small side project built on **[PascalVODKA](https://github.com/CheatoOfficial/pascalvodka)**. It adds features on its own, tuned and measured on a **GTX 1080 Ti**, and offers them back to PascalVODKA.

Everything else (installation, settings, performance, the projects it builds on) is PascalVODKA's: see [its README](https://github.com/CheatoOfficial/pascalvodka#readme). This fork follows PascalVODKA's `main` and changes as little as possible.

**No game files**: like PascalVODKA, this repository contains no game files, code, assets, saves or caches. Supply your own copy of the title.

## What it adds

Every addition is on the **GTX 1080 Ti** page of the F10 menu (between *Untested* and *Controls*) and in the `[gtx1080ti]` section of `settings.ini`. Each one is **off by default**, so the fork behaves like PascalVODKA until you turn one on.

| Setting | What it does |
|---|---|
| **Far shadows, 1 frame in N** (off, 1 in 3, 1 in 6) | Keeps the far shadow cascades instead of dropping them (`LARP_SKIP_SHADOW_MESH=far`), and redraws them only one frame in N. Between redraws they are frozen in place, so they do not slide as the camera moves. Applies live, from the next frame. `LARP_SHADOW_FAR_EVERY` (`3` or `6`) sets it from the environment; `LARP_SHADOW_FAR_FREEZE=0` turns the freeze off for testing. Both rhythms have been played on a GTX 1080 Ti: no flicker, no shift; in 1 in 6 the far shadows advance in small steps when driving. Both far cascades are redrawn on the same frame for now (see *Far shadows without jolts* in the roadmap). |
| **Sun shadow range** (normal, x1.5, x2, x3, x4) and **Sun shadow split** (game, sharp near) | How far the sun's shadows reach. The title keeps one number that scales the distances of its four sun shadow cascades; this multiplies it (game build 1.0.2.1 only). At x2 the farthest cascade ends at about 320 m instead of 160 m, at x4 about 640 m: far trees and houses get their shadows. The price: near shadows get softer, since the same shadow map covers more ground. *Sharp near* keeps the near cascades tighter (split 0.99 instead of the title's 0.96). Applies live; the shadows follow within a second. `LARP_SUN_SHADOW_RANGE` (`normal`, `1.5`, `2`, `3`, `4`) and `LARP_SUN_SHADOW_SPLIT` (`game`, `sharp near`) set them from the environment. The number is found by its neighbours in the title's data at each start, and only if they are there once; otherwise nothing is written. The log says what was done (`shadows: sun shadow range …`, then the cutoffs in metres). The two far cascades must be drawn for the far part to show: with *Far shadows, 1 frame in N* off and `LARP_SKIP_SHADOW_MESH=far` (as `Run-Pascal.cmd` has it) they are left empty, and only the two near cascades reach further (about 45 m at x4). |

Beside the F10 page, the package has a **benchmark**, `bench\`: [vodka-bench](https://github.com/vp-fraps/vodka-bench) (a separate GPL program) with ready series for a GTX 10, settings measured against the package's own on frozen camera shots, with nobody at the PC and a report at the end. See [bench/README.md](bench/README.md).

## Roadmap

- [x] **The GTX 1080 Ti page in F10**, with *Far shadows, 1 frame in N*.
- [x] **Moved to PascalVODKA 0.8.0** (rebased on VODKA v0.7.0): merged from PascalVODKA's `main`, the fork's additions kept as they were.
- [x] **Moved to PascalVODKA 0.8.1** (native rendering: the render scale holds with the upscaler off, FSR's native mode): merged the same way.
- [x] **Far shadows offered to PascalVODKA**: [pull request #13](https://github.com/CheatoOfficial/pascalvodka/pull/13), on its Picture page, off by default.
- [x] **Far shadows that hold between redraws** (fix): on the first try on a GTX 1080 Ti the far shadows flickered and slid in turns. Cause: the first far draw of each command list was still drawn on resting frames, so the freeze took the atlas for freshly drawn and left the frame's constants alone. Fixed, and played in 1 in 3 and in 1 in 6: no flicker, no shift (in 1 in 6 the far shadows advance in small steps when driving). The setting now offers these two rhythms only. The log has a `shadows: check` line every few seconds (frames drawn and resting, far draws that got through, what the freeze did).
- [x] **F10 menu from a controller**: LB + RB + View (or View + Menu) opens and closes it, as in larp. Played.
- [x] **A repeatable benchmark**: [vodka-bench](https://github.com/vp-fraps/vodka-bench), in the package as `bench\` with ready series for a GTX 10: frozen camera shots (time and weather held), settings run against a base with nobody at the PC, a report. Two identical passes differ by 1.6 to 7 % (0.6 to 2.5 % on the still shots), so only a gap over 3 % counts. First series on a GTX 1080 Ti: render scale 0.8 is 10.7 % faster than 0.9; far shadows 1 in 3 cost nothing measurable; `LARP_DEFER_LISTS=0` is 9 % slower.
- [x] **Sun shadow range** (F10): the number that scales the sun's four shadow cascades, found in the title's memory (build 1.0.2.1), multiplied up to x4 (far trees shaded to about 640 m), with a *sharp near* split. Checked in game: written at load and held, log line with the cutoffs.

### To do, in this order

Each one is tried in game on a GTX 1080 Ti before the next.

- [ ] **The bench from an installed package** (the next thing to do): `first-run`, then `gtx10-settings`, from `bench\Run-Bench.cmd` in an install (so far checked by tests and `--dry-run` only).
- [ ] **Move to PascalVODKA 0.8.2** (its benchmark mode, `scripts/bench.ps1`): merged the same way.
- [ ] **Measure what each stage of a frame costs on the 1080 Ti** (shadows, lighting, water, fog, reflections, upscaling…) to know where the card spends its time, then lighten the three or four most expensive ones.
- [ ] **Measured settings for the GTX 1080 Ti**: what each of the game's settings costs against what it brings on screen.
- [ ] **Play the sun shadow range**: x2 and x4 on foot and driving, indoors, after a change in F10; its cost measured with the bench.
- [ ] **Far shadows without jolts**: instead of redrawing both far cascades on the same frame (one frame in N is heavier, which makes frame generation stutter), redraw one of them per frame.
- [ ] **Relief** (F10, `LARP_RELIEF`, off by default; built, not yet played): the diffuse indirect light the ambient stand-in leaves, the title's share too, occluded from the depth within a few metres (corners, under cars and trees, between houses), the occlusion ray-tracing cards get from their probe rays. To play with the player: off against normal and strong, outdoors in the shade, indoors, at night; its cost.

### Later

- [ ] **Offer the tested additions to PascalVODKA**, one proposal each. The bench's is written, to send once it has run from a package.
- [ ] **More bench shots** (seaside, driving), and a simple way for anyone to add their own.
- [ ] **Smoother far shadows**: redraw a piece of them every frame instead of all of them one frame in N.
- [x] **Research: longer shadow range**: found in the title's memory, see *Sun shadow range*. Past about 50 m the GTX 10 had no sun shadows at all (on ray-tracing cards, rays draw them).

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
- [x] **Un banc d'essai répétable** : [vodka-bench](https://github.com/vp-fraps/vodka-bench), dans le paquet sous `bench\` avec des séries prêtes pour une GTX 10 : plans de caméra figés (heure et météo tenues), réglages passés contre une base sans personne devant le PC, un rapport. Deux passages identiques diffèrent de 1,6 à 7 % (0,6 à 2,5 % sur les plans fixes) : seul un écart de plus de 3 % compte. Première série sur une GTX 1080 Ti : l'échelle de rendu 0.8 est 10,7 % plus rapide que 0.9 ; les ombres lointaines 1 sur 3 ne coûtent rien de mesurable ; `LARP_DEFER_LISTS=0` est 9 % plus lent.
- [x] **Portée des ombres du soleil** (F10) : le nombre qui règle la portée des quatre zones d'ombre du soleil, trouvé dans la mémoire du jeu (version 1.0.2.1), multiplié jusqu'à x4 (arbres ombrés jusqu'à environ 640 m), avec une répartition *sharp near* qui garde les ombres proches nettes. Vérifié en jeu : écrit au chargement et tenu, ligne du journal avec les distances de coupure.

### À faire, dans l'ordre

Chaque point est essayé en jeu sur une GTX 1080 Ti avant le suivant.

- [ ] **Le banc depuis un paquet installé** (la prochaine chose à faire) : `first-run`, puis `gtx10-settings`, par `bench\Run-Bench.cmd` dans une installation (vérifié jusqu'ici par les tests et `--dry-run` seulement).
- [ ] **Passage à PascalVODKA 0.8.2** (son mode banc d'essai, `scripts/bench.ps1`) : fusionnée de la même façon.
- [ ] **Mesurer le coût de chaque étape de l'image sur la 1080 Ti** (ombres, éclairage, eau, brouillard, reflets, agrandissement…) pour savoir où la carte passe son temps, puis alléger les trois ou quatre plus chères.
- [ ] **Réglages mesurés pour la GTX 1080 Ti** : le coût de chaque réglage du jeu contre ce qu'il apporte à l'écran.
- [ ] **Jouer la portée des ombres** : x2 et x4 à pied et en voiture, dans un intérieur, après un changement dans F10 ; son coût mesuré au banc.
- [ ] **Ombres lointaines sans à-coups** : au lieu de redessiner les deux cascades lointaines sur la même image (une image sur N plus lourde, ce qui fait saccader la génération d'images), en redessiner une par image.
- [ ] **Relief** (F10, `LARP_RELIEF`, coupé par défaut ; compilé, pas encore joué) : la lumière indirecte diffuse que laisse le remplaçant, la part du jeu comprise, assombrie d'après la profondeur à quelques mètres (coins, dessous des voitures et des arbres, entre les maisons), l'occlusion que les cartes à rayons tirent des rayons de leurs sondes. À jouer avec le joueur : off contre normal et strong, dehors à l'ombre, en intérieur, la nuit ; son coût.

### Plus tard

- [ ] **Proposer à PascalVODKA les ajouts essayés**, une proposition par ajout. Celle du banc est écrite, à envoyer quand il aura tourné depuis un paquet.
- [ ] **D'autres plans pour le banc** (bord de mer, conduite), et un moyen simple pour que chacun ajoute les siens.
- [ ] **Ombres lointaines plus douces** : en redessiner un morceau à chaque image au lieu de tout une image sur N.
- [x] **Recherche : des ombres qui portent plus loin** : trouvé dans la mémoire du jeu, voir *Portée des ombres du soleil*. Au-delà d'environ 50 m, la GTX 10 n'avait plus d'ombres du soleil du tout (sur les cartes à lancer de rayons, ce sont les rayons qui les dessinent).

<details><summary>Fait / Archives</summary>

</details>

## Using it

There is no release yet. Build `vodka.exe` from this repository as PascalVODKA does (`scripts\build-release.ps1`) and put it in place of the one in a PascalVODKA install.

`scripts\build-release.ps1` also puts the bench into the package, from a [vodka-bench](https://github.com/vp-fraps/vodka-bench) checkout beside this one (or `-BenchRepo <checkout>`; `-NoBench` leaves it out): its `dist\vodka-bench.exe` (built by its own `scripts\build-release.ps1`) and its series tools. Into an existing install: `scripts\package-bench.ps1 -BenchRepo <checkout> -Destination <install>`. Both refuse an exe whose source is not published (GPL) or that still holds a path of the build machine.

## Contributing back

Each addition is also kept on its own branch, based on PascalVODKA's `main` with nothing else, so it can be proposed upstream on its own.

## License and credits

GPL-3.0-or-later, as PascalVODKA: see [LICENSE](LICENSE). The full credit chain is in [CREDITS.md](CREDITS.md).
