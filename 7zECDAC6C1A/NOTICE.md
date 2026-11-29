# Origine et changements

Halyard est une version privée de VIctory, sous la même licence, GPL-3.0-or-later.

## D'où vient le code

| Projet | Auteurs | Ce qu'il apporte |
|---|---|---|
| [VIctory](https://github.com/Marvisak/VIctory) | Marvisak et ses contributeurs | La base complète : chargeur, services système, Direct3D 12.X sur Direct3D 12, traducteur de shaders, formats |
| victory-fork | fxceless | Correctifs pour afficher le monde du jeu |
| [victory-amd](https://github.com/myokex/victory-amd) | myokex | Correctifs pour les cartes AMD (le point de départ de Halyard) |
| [victory-gta6](https://github.com/fxceless/victory-gta6) | fxceless, avec des correctifs de triippywhale, Flyander, AscilCH et d'autres | La première pièce du monde rendue juste, le test de profondeur, le niveau des textures à la demande, le préremplissage du cache (fusionné le 2026-11-25) |
| [klbf-lab](https://github.com/PastiiJay/klbf-lab) | PastiiJay | La base actuelle (depuis le 2026-11-25 après-midi) : correctifs AMD, pré-construction des pipelines, mode Series S |
| [victory-perf](https://github.com/vitutu1/victory-perf) | vitutu1, d'après ScarlettPort (ZigZagBoi1) | L'éclairage de secours (`VICTORY_AMBIENT_STUB`, `VICTORY_SHADOWMASK_STUB`, `VICTORY_EXPOSURE_STUB`) |
| [ScarlettPort](https://github.com/ZigZagBoi1/ScarlettPort) (engine/, GPL-3.0-or-later) | ZigZagBoi1 et contributeurs | La liste des 41 programmes qui ne servent qu'au ray tracing et leur saut (`VICTORY_BVH_INPUT_SKIP`, PR 399) |
| [VIctory-6700XT](https://github.com/kyokyotosh/VIctory-6700XT) (GPL-3.0) | kyokyotosh | Table des textures placées lue sous verrou partagé, tampons de relecture réutilisés (f3c48099) |
| [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) (GPL-3.0) | trustno1-coder et contributeurs | `VICTORY_RAYMISS_LEFT_OUT` (PR 428), `is_miss`, `VICTORY_KEEP_SHOWN=checked` (PR 280), les tampons d'envoi et partagés en blocs (95509b9, réécrit) |
| Halyard (branche `archive/cpp-runtime`) | issu de Leonida | Le premier runtime C++/Vulkan, gardé en archive |

L'historique de VIctory et de ses forks est conservé tel quel sous les commits de Halyard.

## Ce que Halyard change

- Base klbf-lab, avec : `VICTORY_TITLE_DIR` ; l'éclairage de secours de victory-perf ; l'adresse de vue des
  structures de ray tracing (d'après VIctory #2098) ; le lanceur `Lancer_Halyard.cmd` et `scripts/launch.ps1`.
- La fusion de `victory-gta6` dans la base AMD (commit « Merge victory-gta6 »). Quand les deux forks avaient écrit la
  même correction, on garde celle de `victory-gta6` (zones des textures, test de profondeur, taille du tas de vues,
  clé du cache de shaders, pages montrées à plusieurs adresses). On garde de `victory-amd` ce qui lui est propre :
  envois de calcul en plusieurs parts, textures à partir d'un niveau de détail, vues de buffer coupées à leur fin,
  rattrapage des textures en retard et la commande `victory warm` (fonction `warm_caches`).

- `apps/victory/src/run.rs` : `VICTORY_TITLE_DIR` désigne le dossier des fichiers du jeu quand l'exécutable est
  ailleurs. Le dossier du jeu reste ainsi en lecture seule et n'est jamais modifié.
- `xtask/src/policy.rs` : autorise aussi les fichiers `py`, `svg` et `html` (l'image d'avancement, son script et la
  documentation), tous écrits ici.
- `scripts/` : blocage pare-feu (`firewall_block.ps1`, `check_blocked.ps1`), lancement contrôlé (`run_safe.ps1`),
  captures de la fenêtre (`watch_frames.ps1`), touche envoyée à la fenêtre du jeu (`press_key.ps1`), image
  d'avancement (`progress_svg.py`).
- `README.md`, `NOTICE.md`, `docs/lancer.md`, `docs/progress.json` et `docs/progress.svg`, en français. Le README
  d'origine de VIctory est dans `docs/VICTORY_README.md`.
