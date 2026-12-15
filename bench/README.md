# bench: vodka-bench on this package

[vodka-bench](https://github.com/vp-fraps/vodka-bench) measures the port on 26 views along set camera paths, with the time of day held, and runs **series**: several settings against a base and a control, pass after pass, with nobody at the PC, then writes a report view by view. It is a separate program, derived from Kiloutre's open-source benchmark: GPL-3.0-or-later, authors and changes in `NOTICE`, its exact source in `SOURCE.txt`.

*Français plus bas.*

## What it needs

- Windows 10 or 11, the game folder (the one `Run-Pascal.cmd` uses; asked once if it is not known yet).
- **Python 3.11 or later** ([python.org](https://www.python.org/downloads/), tick *Add python.exe to PATH*) for the series. Without Python, one pass can still be run from `vodka-bench.exe`'s own window.
- A **data folder** on a local disk that is not synced: about 3 GB for the shader cache (some 100,000 files) and about 75 MB a pass. The first series asks for it and remembers it; Documents, OneDrive and Synology or Drive folders are refused.

## Every view, in every series

Every ready series runs the complete scenario, `vodka-complet` (599 s of camera path): the 10 views of the standard path (kitchen, yard, roads, a night flight to the city, city streets, the city centre at night, the swamp), 13 places (under the house, the airport, a road, the lake and its shore, the forest and its floor, a mountain, the sea, a club from outside and inside, the city at noon and at 23:00) and 3 fast cameras over the forest, the lake and the coast, measured apart as loading tests. A pass takes **about 26 minutes** on a GTX 1080 Ti (26 min 12 s measured, loading and the path's warm-up run included). No short mode: a few views are too few to conclude, a setting can gain in one place and nothing elsewhere. Each configuration gets **at least 3 passes** after a warm-up pass, with a **control** (the base again). To keep a series to a night: fewer configurations, never fewer views or passes.

The fork's series add `LARP_HIDE_INTERFACE=1` to the base: the title's prompts (the bench's save leaves the character indoors, near things to use) do not show on the captures. That switch is the fork's own.

## Running a series

Double-click `Run-Bench.cmd` and pick a series, or from a console:

```
bench\Run-Bench.cmd first-run                  the first time: one warm-up, one pass of the base
bench\Run-Bench.cmd gtx10-settings --dry-run   the passes and the bench's plan, nothing launched
bench\Run-Bench.cmd gtx10-settings             the series itself
```

| Series | What it compares | Time |
|---|---|---|
| `first-run` | The base alone, after a warm-up pass that builds the shader cache. Run it first. | about 1 h, more the first time |
| `gtx10-settings` | Async compute off, draw distance 90 %, and both together, against the base and a control, three passes each. | about 7 h, a night |
| `far-shadows` | The fork's far shadows: off, 1 frame in 3, 1 frame in 6, against the base and a control, three passes each. | about 7 h, a night |

**Leave the PC alone** until it ends: the game starts and closes by itself, about 26 minutes a pass. Quiet mode suspends the programs listed in `tools\calme.json` (never closes them) and sets the High performance power plan, then puts everything back, even after an error. A series stopped halfway resumes at the missing pass when it is run again the same day (`--fresh` starts over; `--name` sets the name).

**What is measured**: the base is this folder's `Run-Pascal.cmd`, with frame generation off (generated frames are not the game's frames), plus the player's own F10 settings (`settings.ini`, found in the port's data folder; `--settings <file>` names another, `--no-settings` uses the bench's). Each configuration adds its own `LARP_*` switches.

**Results**: `<data folder>\series\<name>\rapport.html` (the report, in French), `vues.csv` (one line per pass and view) and `series.json` (everything). Read it **view by view** (section « Vue par vue »): each configuration against the mean of the base and control passes, with the lowest and highest of each. For a single setting, only trust a difference above 3 % that is also beyond the spread of the base's own passes (the same settings measured twice differ by up to about 2.5 % over a pass, more on one view). But **small costs add up**: a 1 % loss is still a loss, to count in the total, and settings free one by one are also measured together (an *all together* configuration). The picture gap is a distance from the base, not a quality: a picture with shadows the base lacks is as far from it as a worse one, so look at the pictures.

**Your own series**: copy a file of `series\`, change `configs` (the switches worth trying, and what each does, are in `docs\reglages-a-essayer.md`; `"settings_set"` changes F10 settings for one configuration) and run it by its name. Keep `"scenario": "vodka-complet"`, `"short": false`, at least 3 `"repeats"` and a control.

---

## Banc d'essai (français)

[vodka-bench](https://github.com/vp-fraps/vodka-bench) mesure le jeu sur 26 vues le long de parcours de caméra fixés, l'heure tenue, et fait des **séries** : plusieurs réglages contre une base et un témoin, passage après passage, sans personne devant le PC, puis un rapport vue par vue. C'est un programme à part, dérivé du banc libre de Kiloutre : licence GPL-3.0 ou plus récente, auteurs et changements dans `NOTICE`, source exacte dans `SOURCE.txt`.

**Il faut** : Windows 10 ou 11 ; le dossier du jeu (celui de `Run-Pascal.cmd`, demandé une fois s'il n'est pas connu) ; **Python 3.11 ou plus récent** pour les séries (sans Python, un passage seul reste possible depuis la fenêtre de `vodka-bench.exe`) ; un **dossier des données** sur un disque local non synchronisé, environ 3 Go pour le cache de shaders et environ 75 Mo par passage. La première série le demande et le retient ; Documents, OneDrive, Synology et Drive sont refusés.

**Toutes les vues, dans chaque série** : les séries prêtes passent le parcours complet, `vodka-complet` (599 s de parcours) : les 10 vues du parcours standard (cuisine, cour, routes, vol de nuit vers la ville, rues, centre de nuit, marais), 13 lieux (dessous de la maison, aéroport, route, lac et sa rive, forêt et son sol, montagne, mer, boîte dehors et dedans, ville à midi et à 23 h) et 3 caméras qui filent (forêt, lac, côte), mesurées à part comme des tests de chargement. Un passage dure **environ 26 minutes** sur une GTX 1080 Ti (26 min 12 s mesurées, chargement et parcours de chauffe compris). Pas de mode court : quelques vues ne permettent pas de conclure, un réglage peut gagner à un endroit et rien ailleurs. Chaque configuration a **au moins 3 passages** après une chauffe, avec un **témoin** (la base repassée). Pour tenir dans une nuit : moins de configurations, jamais moins de vues ni de passages.

Les séries du fork ajoutent `LARP_HIDE_INTERFACE=1` à la base : les invites du jeu (la sauvegarde du banc laisse le personnage dans la maison, près d'objets utilisables) ne sont plus sur les captures. Cette option n'existe que dans le fork.

**Lancer** : double-cliquer `Run-Bench.cmd` et choisir une série. La première fois, `first-run` (une chauffe, puis la base une fois). `--dry-run` montre les passages et le plan du banc sans rien lancer.

| Série | Ce qu'elle compare | Durée |
|---|---|---|
| `first-run` | La base seule, après un passage de chauffe qui remplit le cache de shaders. À lancer d'abord. | environ 1 h, plus la première fois |
| `gtx10-settings` | Calcul en parallèle coupé, distance de détail 90 %, et les deux ensemble, contre la base et un témoin, trois passages chacun. | environ 7 h, une nuit |
| `far-shadows` | Les ombres lointaines du fork : coupées, 1 image sur 3, 1 image sur 6, contre la base et un témoin, trois passages chacun. | environ 7 h, une nuit |

**Ne pas toucher au PC** pendant la série : le jeu démarre et se ferme tout seul, environ 26 minutes par passage. Le mode calme met en pause les programmes de `tools\calme.json` (sans jamais les fermer) et passe l'alimentation en « Performances élevées », puis remet tout comme avant, même après une erreur. Une série arrêtée reprend au passage manquant si on la relance le même jour (`--fresh` : tout refaire ; `--name` : choisir le nom).

**Ce qui est mesuré** : la base est le `Run-Pascal.cmd` de ce dossier, génération d'images coupée (les images générées ne sont pas des images du jeu), plus les réglages F10 du joueur (`settings.ini`, trouvé dans le dossier de données du jeu ; `--settings <fichier>` pour un autre, `--no-settings` pour ceux du banc). Chaque configuration ajoute ses variables `LARP_*`.

**Résultats** : `<dossier des données>\series\<nom>\rapport.html`, `vues.csv` (une ligne par passage et par vue) et `series.json` pour tout le détail. Lire **vue par vue** (section « Vue par vue ») : chaque configuration contre la moyenne des passages de la base et du témoin, avec le plus bas et le plus haut de chacun. Pour un réglage seul, ne croire qu'aux écarts de plus de 3 % qui dépassent aussi l'écart entre les passages de la base (les mêmes réglages mesurés deux fois varient jusqu'à environ 2,5 % sur un passage, plus sur une vue). Mais **les petits coûts s'additionnent** : une perte de 1 % reste une perte, à compter dans le total, et des réglages gratuits un par un se mesurent aussi ensemble (une configuration « tout ensemble »). L'écart d'image est une distance à la base, pas une qualité : regarder les images.

**Ses propres séries** : copier un fichier de `series\`, changer `configs` (réglages à essayer et leur effet : `docs\reglages-a-essayer.md` ; `"settings_set"` change des réglages F10 pour une configuration), puis la lancer par son nom. Garder `"scenario": "vodka-complet"`, `"short": false`, au moins 3 `"repeats"` et un témoin.
