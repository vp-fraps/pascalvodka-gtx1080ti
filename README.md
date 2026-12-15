# PascalVODKA, GTX 1080 Ti fork

A small side project built on **[PascalVODKA](https://github.com/CheatoOfficial/pascalvodka)**. It adds features on its own, tuned and measured on a **GTX 1080 Ti**, and offers them back to PascalVODKA.

Everything else (installation, settings, performance, the projects it builds on) is PascalVODKA's: see [its README](https://github.com/CheatoOfficial/pascalvodka#readme). This fork follows PascalVODKA's `main` and changes as little as possible.

**No game files**: like PascalVODKA, this repository contains no game files, code, assets, saves or caches. Supply your own copy of the title.

## What it adds

Most additions are on the **GTX 1080 Ti** page of the F10 menu (between *Untested* and *Controls*) and in the `[gtx1080ti]` section of `settings.ini`. Each one keeps **PascalVODKA's behaviour by default** (off; *Async compute* on, as in VODKA), so the fork behaves like PascalVODKA until you change one.

| Setting | What it does |
|---|---|
| **Far shadows, 1 frame in N** (off, 1 in 3, 1 in 6) | Keeps the far shadow cascades instead of dropping them (`LARP_SKIP_SHADOW_MESH=far`), and redraws them only one frame in N. Between redraws they are frozen in place, so they do not slide as the camera moves. Applies live, from the next frame. `LARP_SHADOW_FAR_EVERY` (`3` or `6`) sets it from the environment; `LARP_SHADOW_FAR_FREEZE=0` turns the freeze off for testing. Both rhythms have been played on a GTX 1080 Ti: no flicker, no shift; in 1 in 6 the far shadows advance in small steps when driving. Both far cascades are redrawn on the same frame for now (see *Far shadows without jolts* in the roadmap). |
| **Sun shadow range** (normal, x1.5, x2, x3, x4) and **Sun shadow split** (game, sharp near) | How far the sun's shadows reach. The title keeps one number that scales the distances of its four sun shadow cascades; this multiplies it (game build 1.0.2.1 only). At x2 the farthest cascade ends at about 320 m instead of 160 m, at x4 about 640 m: far trees and houses get their shadows. The price: near shadows get softer, since the same shadow map covers more ground. *Sharp near* keeps the near cascades tighter (split 0.99 instead of the title's 0.96). Applies live; the shadows follow within a second. `LARP_SUN_SHADOW_RANGE` (`normal`, `1.5`, `2`, `3`, `4`) and `LARP_SUN_SHADOW_SPLIT` (`game`, `sharp near`) set them from the environment. The number is found by its neighbours in the title's data at each start, and only if they are there once; otherwise nothing is written. The log says what was done (`shadows: sun shadow range …`, then the cutoffs in metres). The two far cascades must be drawn for the far part to show: with *Far shadows, 1 frame in N* off and `LARP_SKIP_SHADOW_MESH=far` (as `Run-Pascal.cmd` has it) they are left empty, and only the two near cascades reach further (about 45 m at x4). |
| **Relief** (off, soft, normal, strong) | Darkens the diffuse indirect light the ambient stand-in leaves (the title's share too) from the depth within a few metres: corners, under cars and trees, between houses. It is the occlusion ray-tracing cards get from their probe rays. Needs the ambient stand-in (`LARP_AMBIENT`, set by `Run-Pascal.cmd`). Applies live. `LARP_RELIEF` sets it from the environment. Played on a GTX 1080 Ti (normal, then soft): it shows mostly up close. |
| **Rain fix (VODKA 0.7.4)** (off, on) | VODKA 0.7.4's Rain Fix, ported: rain that did not fall falls, and the title's damp seasonal weathers rain (missions and cutscenes keep their own). Adapted to this fork's older card copy: enhanced barriers around `card_constants_at`. Applies live; `LARP_RAIN_FIX` sets it. On the bench the log shows the rain it drives (`rain fix: driving falling rain`), but no drops were seen on the bench's views yet (see the roadmap). |
| **Async compute** (on, off) | VODKA's own compute queue beside the picture, as a switch (on, as in VODKA). Taken at the next start: the queues are made once. `LARP_ASYNC_COMPUTE` wins over the file. First measures on a GTX 1080 Ti, on 4 views only: off is 3.8 % faster in the kitchen, the same elsewhere. |
| **Render size in F10** (*Upscaler mode*, Picture page) | 0.9, 0.8, 0.7 and 0.6 between the named modes, so the render size is picked in play from 0.9 down to 0.4. `Run-Pascal.cmd` sets `LARP_UPSCALER_SCALE=0.9`, which wins over the file: put `rem` before that line to choose in F10. |
| **Bench options** (environment only, off by default) | For unattended benchmark runs. `LARP_HIDE_INTERFACE=1` does not show the interface plane (the title's prompts and markers, drawn in a plane of their own with the Series S profile), so a prompt near the character does not show over a view far from it. `LARP_INPUT_SCRIPT` steps may wait on a mark file (`<mark>+<seconds>s`), so a bench starts pad presses when it wants. `LARP_WEATHER_FORCE=<type>` or `LARP_WEATHER_FORCE_FILE=<file>` forces a weather: the base types 0 to 16 (7 drizzle, 8 rain, 10 thunderstorm, 11 hurricane, 12 shower) and the day patterns' types (17 and up). Checked in game on 15/12. |

Beside the F10 page, the package has a **benchmark**, `bench\`: [vodka-bench](https://github.com/vp-fraps/vodka-bench) (a separate GPL program) with ready series for a GTX 10, settings measured against the package's own with nobody at the PC and a report at the end. **vodka-bench v2**: every series runs the complete scenario, `vodka-complet`, 26 views (the 10 of the standard path, 13 places, 3 fast cameras), about 26 minutes a pass, at least 3 passes a setting with a control, and the report compares the settings view by view. See [bench/README.md](bench/README.md).

## Roadmap

- [x] **Sun shadow range** (F10): the number that scales the sun's four shadow cascades, found in the title's memory (build 1.0.2.1), multiplied up to x4 (far trees shaded to about 640 m), with a *sharp near* split. Checked in game: written at load and held, log line with the cutoffs.
- [x] **Relief and sun shadow range in play**: the player plays with the relief (normal, then soft: it shows mostly up close) and the range at x2 since 15/12. At x4 the far trees get their shadows, but small black grains show (see *Later*). Their first costs, on 4 views, are within the noise: to measure again on all views.
- [x] **Render size in F10**: 0.9, 0.8, 0.7 and 0.6 in *Upscaler mode*, played since 15/12 (the log shows `upscaler_mode=0.9`).
- [x] **Bench options** (environment only, off by default): the interface hidden on captures, timed pad steps, forced weather (the base types too). Checked in game on 15/12: no more prompts on the captures, the forced weathers change the sky, the pad steps start on time.
- [x] **vodka-bench v2**: the complete scenario `vodka-complet`, 26 views (the 10 standard ones, 13 places, 3 fast cameras), **26 min 12 s a pass** (measured on 15/12, loading and warm-up run included), and a report view by view against the mean of the base and the control, with their lowest and highest passes. No more short mode: 4 views are too few to conclude.
- [x] **Rain fix (VODKA 0.7.4)** (F10, off) and **Async compute** (F10, on, taken at the next start): built and run on the bench on 15/12; the log shows the rain driven and the true async compute queue. The player's game runs this build (`1abfcbc`).

### To do, in this order

Each one is tried in game on a GTX 1080 Ti before the next.

- [ ] **The bench from an installed package** (the next thing to do): `first-run`, then `gtx10-settings`, from `bench\Run-Bench.cmd` in an install (so far checked by tests and `--dry-run` only).
- [ ] **Move to PascalVODKA 0.8.2** (its benchmark mode, `scripts/bench.ps1`): merged the same way.
- [ ] **Measure what each stage of a frame costs on the 1080 Ti** (shadows, lighting, water, fog, reflections, upscaling…) to know where the card spends its time, then lighten the three or four most expensive ones.
- [ ] **Measured settings for the GTX 1080 Ti**: what each of the game's settings costs against what it brings on screen, view by view. A first night on 4 views (too few to conclude): only global illumination ultra cost clearly (-11 %).
- [ ] **Far shadows without jolts**: instead of redrawing both far cascades on the same frame (one frame in N is heavier, which makes frame generation stutter), redraw one of them per frame.

### Later

- [ ] **Night series on all views**: `vodka-complet`, 3 passes a setting, a control and an *all together* configuration: async compute off, the F10 settings raised together, the sun shadow range and the relief. Small costs add up: a 1 % loss is still a loss, and settings free one by one are measured together too.
- [ ] **Rain drops on the bench**: forced rain (types 7, 8, 10, 11, 12) turns the sky grey and the ground darker but shows no drops, with or without the rain fix. Hypothesis to check: the character stays in the house, indoors, so no rain falls around him.
- [ ] **A car or a cutscene in the bench**: the intro of a new game, ViceHook's *flow jump* to a mission, or a car driven by the title's AI (`TASK_VEHICLE_DRIVE_TO_COORD`). The bench's save leaves the character upstairs, far from a car: a blind drive was dropped.
- [ ] **The black grains of the x4 range**: small black grains in the sun's shadows at x4 (the shadow bias likely left at the title's size; leads: a bias computed in the shader, or a cap at x2).
- [ ] **Offer the bench options to PascalVODKA** (`LARP_HIDE_INTERFACE`, timed pad steps, forced weather), so its bench's captures lose the title's prompts and a view can hold its weather.
- [ ] **Offer the tested additions to PascalVODKA**, one proposal each. The bench's is open, [pull request #34](https://github.com/CheatoOfficial/pascalvodka/pull/34), brought to vodka-bench v2 on 15/12 (all views, 3 passes a setting, a control).
- [ ] **Bench places of one's own without a rebuild**: they are recorded from the game (`tools/vodka_lieu.py` in vodka-bench), but vodka-bench must be rebuilt to run them.
- [ ] **Smoother far shadows**: redraw a piece of them every frame instead of all of them one frame in N.

<details><summary>Done / Archive</summary>

- [x] **The GTX 1080 Ti page in F10**, with *Far shadows, 1 frame in N*.
- [x] **Moved to PascalVODKA 0.8.0** (rebased on VODKA v0.7.0): merged from PascalVODKA's `main`, the fork's additions kept as they were.
- [x] **Moved to PascalVODKA 0.8.1** (native rendering: the render scale holds with the upscaler off, FSR's native mode): merged the same way.
- [x] **Far shadows offered to PascalVODKA**: [pull request #13](https://github.com/CheatoOfficial/pascalvodka/pull/13), on its Picture page, off by default.
- [x] **Far shadows that hold between redraws** (fix): on the first try on a GTX 1080 Ti the far shadows flickered and slid in turns. Cause: the first far draw of each command list was still drawn on resting frames, so the freeze took the atlas for freshly drawn and left the frame's constants alone. Fixed, and played in 1 in 3 and in 1 in 6: no flicker, no shift (in 1 in 6 the far shadows advance in small steps when driving). The setting now offers these two rhythms only. The log has a `shadows: check` line every few seconds (frames drawn and resting, far draws that got through, what the freeze did).
- [x] **F10 menu from a controller**: LB + RB + View (or View + Menu) opens and closes it, as in larp. Played.
- [x] **A repeatable benchmark**: [vodka-bench](https://github.com/vp-fraps/vodka-bench), in the package as `bench\` with ready series for a GTX 10: frozen camera shots (time held), settings run against a base with nobody at the PC, a report. Two identical passes differ by 1.6 to 7 % (0.6 to 2.5 % on the still shots), so only a gap over 3 % counts. First series on a GTX 1080 Ti: render scale 0.8 is 10.7 % faster than 0.9; far shadows 1 in 3 cost nothing measurable; `LARP_DEFER_LISTS=0` is 9 % slower.
- [x] **Research: longer shadow range**: found in the title's memory, see *Sun shadow range*. Past about 50 m the GTX 10 had no sun shadows at all (on ray-tracing cards, rays draw them).

</details>

<!-- Keep "Roadmap" and "Feuille de route (français)" identical: same lines in the same order, same boxes ticked, at every update. When the ticked boxes get many, move the oldest into each "Done / Archive" fold. -->

## Feuille de route (français)

- [x] **Portée des ombres du soleil** (F10) : le nombre qui règle la portée des quatre zones d'ombre du soleil, trouvé dans la mémoire du jeu (version 1.0.2.1), multiplié jusqu'à x4 (arbres ombrés jusqu'à environ 640 m), avec une répartition *sharp near* qui garde les ombres proches nettes. Vérifié en jeu : écrit au chargement et tenu, ligne du journal avec les distances de coupure.
- [x] **Relief et portée des ombres en jeu** : le joueur joue avec le relief (normal, puis soft : il se voit surtout de près) et la portée en x2 depuis le 15/12. En x4, les arbres du fond ont leurs ombres, mais de petits grains noirs apparaissent (voir *Plus tard*). Leurs premiers coûts, sur 4 vues, sont dans le bruit : à mesurer de nouveau sur toutes les vues.
- [x] **Taille de rendu dans F10** : 0.9, 0.8, 0.7 et 0.6 dans *Upscaler mode*, jouée depuis le 15/12 (le journal montre `upscaler_mode=0.9`).
- [x] **Options de banc** (variables d'environnement seulement, coupées par défaut) : l'interface cachée sur les captures, des appuis de manette minutés, une météo forcée (les types de base aussi). Vérifié en jeu le 15/12 : plus d'invites sur les captures, les météos forcées changent le ciel, les appuis partent à l'heure.
- [x] **vodka-bench v2** : le scénario complet `vodka-complet`, 26 vues (les 10 standard, 13 lieux, 3 caméras qui filent), **26 min 12 s par passage** (mesuré le 15/12, chargement et parcours de chauffe compris), et un rapport vue par vue contre la moyenne de la base et du témoin, avec leurs passages le plus bas et le plus haut. Plus de mode court : 4 vues ne permettent pas de conclure.
- [x] **Rain fix (VODKA 0.7.4)** (F10, coupé) et **Async compute** (F10, allumé, pris au lancement suivant) : compilés et passés au banc le 15/12 ; le journal montre la pluie pilotée et la vraie file de calcul en parallèle. Le jeu du joueur tourne avec cette version (`1abfcbc`).

### À faire, dans l'ordre

Chaque point est essayé en jeu sur une GTX 1080 Ti avant le suivant.

- [ ] **Le banc depuis un paquet installé** (la prochaine chose à faire) : `first-run`, puis `gtx10-settings`, par `bench\Run-Bench.cmd` dans une installation (vérifié jusqu'ici par les tests et `--dry-run` seulement).
- [ ] **Passage à PascalVODKA 0.8.2** (son mode banc d'essai, `scripts/bench.ps1`) : fusionnée de la même façon.
- [ ] **Mesurer le coût de chaque étape de l'image sur la 1080 Ti** (ombres, éclairage, eau, brouillard, reflets, agrandissement…) pour savoir où la carte passe son temps, puis alléger les trois ou quatre plus chères.
- [ ] **Réglages mesurés pour la GTX 1080 Ti** : le coût de chaque réglage du jeu contre ce qu'il apporte à l'écran, vue par vue. Une première nuit sur 4 vues (trop peu pour conclure) : seule l'illumination globale ultra coûtait nettement (-11 %).
- [ ] **Ombres lointaines sans à-coups** : au lieu de redessiner les deux cascades lointaines sur la même image (une image sur N plus lourde, ce qui fait saccader la génération d'images), en redessiner une par image.

### Plus tard

- [ ] **Séries de nuit sur toutes les vues** : `vodka-complet`, 3 passages par réglage, un témoin et une configuration *tout ensemble* : calcul en parallèle coupé, les réglages F10 montés ensemble, la portée des ombres et le relief. Les petits coûts s'additionnent : une perte de 1 % reste une perte, et des réglages gratuits un par un se mesurent aussi ensemble.
- [ ] **Les gouttes de pluie au banc** : la pluie forcée (types 7, 8, 10, 11, 12) rend le ciel gris et le sol plus sombre, mais aucune goutte n'est visible, avec ou sans le rain fix. Hypothèse à vérifier : le personnage reste dans la maison, en intérieur, donc aucune pluie ne tombe autour de lui.
- [ ] **Une voiture ou une cinématique dans le banc** : l'intro d'une nouvelle partie, le *flow jump* de ViceHook jusqu'à une mission, ou une voiture conduite par l'IA du jeu (`TASK_VEHICLE_DRIVE_TO_COORD`). La sauvegarde du banc laisse le personnage à l'étage, loin d'une voiture : le trajet à l'aveugle est abandonné.
- [ ] **Les grains noirs de la portée x4** : de petits grains noirs dans les ombres du soleil en x4 (le biais d'ombre sans doute resté à la taille du jeu ; pistes : un biais calculé dans le shader, ou plafonner à x2).
- [ ] **Proposer les options de banc à PascalVODKA** (`LARP_HIDE_INTERFACE`, appuis minutés, météo forcée), pour que les captures de son banc perdent les invites du jeu et qu'une vue puisse tenir sa météo.
- [ ] **Proposer à PascalVODKA les ajouts essayés**, une proposition par ajout. Celle du banc est ouverte, [pull request n° 34](https://github.com/CheatoOfficial/pascalvodka/pull/34), mise au niveau de vodka-bench v2 le 15/12 (toutes les vues, 3 passages par réglage, un témoin).
- [ ] **Des lieux de banc à soi sans recompiler** : ils s'enregistrent depuis le jeu (`tools/vodka_lieu.py` dans vodka-bench), mais il faut recompiler vodka-bench pour les passer.
- [ ] **Ombres lointaines plus douces** : en redessiner un morceau à chaque image au lieu de tout une image sur N.

<details><summary>Fait / Archives</summary>

- [x] **La page GTX 1080 Ti dans le menu F10**, avec *Far shadows, 1 frame in N*.
- [x] **Passage à PascalVODKA 0.8.0** (refaite sur VODKA v0.7.0) : fusionnée depuis le `main` de PascalVODKA, les ajouts du fork gardés tels quels.
- [x] **Passage à PascalVODKA 0.8.1** (rendu natif : l'échelle de rendu agit sans upscaler, mode natif de FSR) : fusionnée de la même façon.
- [x] **Ombres lointaines proposées à PascalVODKA** : [pull request n° 13](https://github.com/CheatoOfficial/pascalvodka/pull/13), dans sa page Picture, coupées par défaut.
- [x] **Ombres lointaines qui tiennent entre deux dessins** (correctif) : au premier essai sur une GTX 1080 Ti, les ombres lointaines clignotaient et glissaient dans les virages. Cause : sur les images où les cascades lointaines se reposent, le premier dessin lointain de chaque liste de commandes était quand même dessiné ; le gel croyait alors l'atlas fraîchement redessiné et laissait les constantes de l'image telles quelles. Corrigé, et joué en 1 in 3 et en 1 in 6 : ni clignotement ni décalage (en 1 in 6, les ombres lointaines avancent par petits pas en voiture). Le réglage ne propose plus que ces deux rythmes. Le journal a une ligne `shadows: check` toutes les quelques secondes (images dessinées et au repos, dessins lointains passés quand même, ce que le gel a fait).
- [x] **Menu F10 à la manette** : LB + RB + View (ou View + Menu) l'ouvre et le ferme, comme dans larp. Joué.
- [x] **Un banc d'essai répétable** : [vodka-bench](https://github.com/vp-fraps/vodka-bench), dans le paquet sous `bench\` avec des séries prêtes pour une GTX 10 : plans de caméra figés (heure tenue), réglages passés contre une base sans personne devant le PC, un rapport. Deux passages identiques diffèrent de 1,6 à 7 % (0,6 à 2,5 % sur les plans fixes) : seul un écart de plus de 3 % compte. Première série sur une GTX 1080 Ti : l'échelle de rendu 0.8 est 10,7 % plus rapide que 0.9 ; les ombres lointaines 1 sur 3 ne coûtent rien de mesurable ; `LARP_DEFER_LISTS=0` est 9 % plus lent.
- [x] **Recherche : des ombres qui portent plus loin** : trouvé dans la mémoire du jeu, voir *Portée des ombres du soleil*. Au-delà d'environ 50 m, la GTX 10 n'avait plus d'ombres du soleil du tout (sur les cartes à lancer de rayons, ce sont les rayons qui les dessinent).

</details>

## Using it

There is no release yet. Build `vodka.exe` from this repository as PascalVODKA does (`scripts\build-release.ps1`) and put it in place of the one in a PascalVODKA install.

`scripts\build-release.ps1` also puts the bench into the package, from a [vodka-bench](https://github.com/vp-fraps/vodka-bench) checkout beside this one (or `-BenchRepo <checkout>`; `-NoBench` leaves it out): its `dist\vodka-bench.exe` (built by its own `scripts\build-release.ps1`) and its series tools. Into an existing install: `scripts\package-bench.ps1 -BenchRepo <checkout> -Destination <install>`. Both refuse an exe whose source is not published (GPL) or that still holds a path of the build machine.

## Contributing back

Each addition is also kept on its own branch, based on PascalVODKA's `main` with nothing else, so it can be proposed upstream on its own.

## License and credits

GPL-3.0-or-later, as PascalVODKA: see [LICENSE](LICENSE). The full credit chain is in [CREDITS.md](CREDITS.md).
