# bench: vodka-bench on this package

[vodka-bench](https://github.com/vp-fraps/vodka-bench) measures the port on fixed camera shots, with the time of day and the weather held, and runs **series**: several settings against a base, pass after pass, with nobody at the PC, then writes a report. It is a separate program, derived from Kiloutre's open-source benchmark: GPL-3.0-or-later, authors and changes in `NOTICE`, its exact source in `SOURCE.txt`.

*Français plus bas.*

## What it needs

- Windows 10 or 11, the game folder (the one `Run-Pascal.cmd` uses; asked once if it is not known yet).
- **Python 3.11 or later** ([python.org](https://www.python.org/downloads/), tick *Add python.exe to PATH*) for the series. Without Python, one pass can still be run from `vodka-bench.exe`'s own window.
- A **data folder** on a local disk that is not synced: about 3 GB for the shader cache (some 100,000 files) and 25 MB a pass. The first series asks for it and remembers it; Documents, OneDrive and Synology or Drive folders are refused.

## Running a series

Double-click `Run-Bench.cmd` and pick a series, or from a console:

```
bench\Run-Bench.cmd first-run                  the first time: one warm-up, one pass of the base
bench\Run-Bench.cmd gtx10-settings --dry-run   the passes and the bench's plan, nothing launched
bench\Run-Bench.cmd gtx10-settings             the series itself
```

| Series | What it compares | Time |
|---|---|---|
| `first-run` | The base alone, after a warm-up pass that builds the shader cache. Run it first. | 20-30 min |
| `gtx10-settings` | The base against FSR render scale 0.8, draw distance 90 %, async compute off, one queue, and a control pass (the base again). | about 2 h |
| `far-shadows` | The fork's far shadows: off, 1 frame in 3, 1 frame in 6. | about 1 h 30 |

**Leave the PC alone** until it ends: the game starts and closes by itself, about 9 minutes a pass. Quiet mode suspends the programs listed in `tools\calme.json` (never closes them) and sets the High performance power plan, then puts everything back, even after an error. A series stopped halfway resumes at the missing pass when it is run again the same day (`--fresh` starts over; `--name` sets the name).

**What is measured**: the base is this folder's `Run-Pascal.cmd`, with frame generation off (generated frames are not the game's frames), plus the player's own F10 settings (`settings.ini`, found in the port's data folder; `--settings <file>` names another, `--no-settings` uses the bench's). Each configuration adds its own `LARP_*` switches.

**Results**: `<data folder>\series\<name>\rapport.html` (the report, in French), `series.json` (everything). Only trust a difference above 3 % that is also beyond the spread of the base's own passes: the report says "gain réel" only then. The picture gap is a distance from the base, not a quality: a picture with shadows the base lacks is as far from it as a worse one, so look at the pictures.

**Your own series**: copy a file of `series\`, change `configs` (the switches worth trying, and what each does, are in `docs\reglages-a-essayer.md`) and run it by its name.

---

## Banc d'essai (français)

[vodka-bench](https://github.com/vp-fraps/vodka-bench) mesure le jeu sur des plans de caméra fixes, heure et météo tenues, et fait des **séries** : plusieurs réglages contre une base, passage après passage, sans personne devant le PC, puis un rapport. C'est un programme à part, dérivé du banc libre de Kiloutre : licence GPL-3.0 ou plus récente, auteurs et changements dans `NOTICE`, source exacte dans `SOURCE.txt`.

**Il faut** : Windows 10 ou 11 ; le dossier du jeu (celui de `Run-Pascal.cmd`, demandé une fois s'il n'est pas connu) ; **Python 3.11 ou plus récent** pour les séries (sans Python, un passage seul reste possible depuis la fenêtre de `vodka-bench.exe`) ; un **dossier des données** sur un disque local non synchronisé, environ 3 Go pour le cache de shaders et 25 Mo par passage. La première série le demande et le retient ; Documents, OneDrive, Synology et Drive sont refusés.

**Lancer** : double-cliquer `Run-Bench.cmd` et choisir une série. La première fois, `first-run` (une chauffe, puis la base une fois). `--dry-run` montre les passages et le plan du banc sans rien lancer.

| Série | Ce qu'elle compare | Durée |
|---|---|---|
| `first-run` | La base seule, après un passage de chauffe qui remplit le cache de shaders. À lancer d'abord. | 20 à 30 min |
| `gtx10-settings` | La base contre FSR à 0.8, distance de détail 90 %, calcul en parallèle coupé, une seule file, et un témoin (la base repassée). | environ 2 h |
| `far-shadows` | Les ombres lointaines du fork : coupées, 1 image sur 3, 1 image sur 6. | environ 1 h 30 |

**Ne pas toucher au PC** pendant la série : le jeu démarre et se ferme tout seul, environ 9 minutes par passage. Le mode calme met en pause les programmes de `tools\calme.json` (sans jamais les fermer) et passe l'alimentation en « Performances élevées », puis remet tout comme avant, même après une erreur. Une série arrêtée reprend au passage manquant si on la relance le même jour (`--fresh` : tout refaire ; `--name` : choisir le nom).

**Ce qui est mesuré** : la base est le `Run-Pascal.cmd` de ce dossier, génération d'images coupée (les images générées ne sont pas des images du jeu), plus les réglages F10 du joueur (`settings.ini`, trouvé dans le dossier de données du jeu ; `--settings <fichier>` pour un autre, `--no-settings` pour ceux du banc). Chaque configuration ajoute ses variables `LARP_*`.

**Résultats** : `<dossier des données>\series\<nom>\rapport.html`, et `series.json` pour tout le détail. Ne croire qu'aux écarts de plus de 3 % qui dépassent aussi l'écart entre les passages de la base : c'est ce que le rapport appelle « gain réel ». L'écart d'image est une distance à la base, pas une qualité : regarder les images.

**Ses propres séries** : copier un fichier de `series\`, changer `configs` (réglages à essayer et leur effet : `docs\reglages-a-essayer.md`), puis la lancer par son nom.
