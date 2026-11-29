# Passation du 28/11/2026, 22 h 10 — tout ce qui a été fait ce soir (20 h 15 → 22 h 05)

Suite de `docs/handoff-2026-11-28-soir.md` (20 h 15). Le détail partie par partie, avec les tableaux de mesures, est dans
[veille-2026-11-28.md](veille-2026-11-28.md). Ce fichier-ci est le résumé pour reprendre.

PC : Radeon RX 9060 XT 16 Go, Core i5-14400F (6 coeurs rapides = processeurs 0-11, 4 coeurs lents = 12-15), 24 Go de RAM,
fichier d'échange sur le NVMe S:.

## Où sont les choses
- **Un seul dossier : `S:\xsrt_port\Halyard`**, une seule branche : **`main`** (GitHub `Sc4ros/halyard`, privé).
  Rangement fait vers 21 h 55 à la demande de l'utilisateur : `main` = la version utilisée (klbf-lab stable v26.11.5 +
  correctifs de Halyard), l'ancien `main` (klbf Lab 63) reste dans l'historique (fusion `116c1492`), les anciennes branches
  sont des étiquettes `archive/lab63`, `archive/lab39`, `archive/v12`, `archive/base-9070`, `archive/halyard-klbf`,
  `archive/cpp-runtime`. Les dossiers `halyard-v26` et `halyard-klbf` n'existent plus.
- **Pour jouer : `S:\xsrt_port\Halyard\Lancer_Halyard.cmd`, option 1.**
- Compiler : `cargo build --release --locked -p victory` avec `CARGO_TARGET_DIR=S:\xsrt_port\victory-target` (~50 s-1 min 30),
  puis `scripts\check_blocked.ps1 S:\xsrt_port\victory-target\release\victory.exe` doit dire BLOQUE. Tests :
  `CARGO_TARGET_DIR=S:\xsrt_port\victory-target-test cargo test --release --locked -p victory-gpu --lib` (465 passent).
- Exe d'avant chaque étape gardés : `S:\xsrt_port\work\boot\victory_<commit>.exe.bak` (bc4fb740, 1230f94e, 04c52d15,
  ce09a772, fc787a2e). L'exe actuel (21 h 52) correspond à `main`.
- Image d'avancement : `docs/progress.json` -> `python -I scripts/progress_svg.py` (73 % le 28/11 à 22 h 03).

## Le lanceur
| Option | Contenu |
|---|---|
| 1 | Series S + FSR 4 + génération d'images AMD + tous les réglages par défaut ci-dessous |
| 2 | La même sans génération d'images |
| 3 / 4 | Series X ; Series X avec ray tracing (lent) |
| 5 | Préparer les shaders |
| 7 | Essai : + priorité haute (`KLBF_PRIORITY=1`) : pas de gain mesuré |
| 8 | Retour arrière : fils du jeu placés comme sur la console (`VICTORY_AFFINITY=console`) |
| 9 | Retour arrière : sans le correctif des bras (`VICTORY_KEEP_SHOWN=1`) |

Chaque partie lancée écrit `work\boot\play_<date>_stderr.log` et, par l'observateur `scripts\thread_watch.ps1`,
`play_<date>_threads.csv` : chaque seconde, coeurs du jeu et des nôtres, lectures, défauts de page, RAM libre, et ce que
fait le fil principal du jeu (calcul, verrou, événement, disque), 8 fois par seconde.

## Ajouté ce soir aux réglages par défaut (`scripts\settings.ps1`), dans l'ordre
| Réglage | Ce qu'il fait | Mesuré |
|---|---|---|
| `VICTORY_PLACED_BUFFERS` (code, actif) | Petits tampons de la carte placés dans des tas de 64 Mio (`pool/buffers.rs`) au lieu de 2 Mio chacun | Carte 16,9-17,2 -> 9,8-10,5 Go ; mémoire du jeu 35 -> 27,5 Go |
| `KLBF_EYES_FIX=1` + `VICTORY_AMBIENT=0.8` | Reflets ratés tenus à la lumière de la pièce + éclairage de secours (klbf) | Yeux normaux, pièces éclairées (utilisateur) |
| `VICTORY_BVH_INPUT_SKIP=1` | Saute les 41 programmes qui ne préparent que la géométrie du ray tracing (ScarlettPort #399) | « Incroyable » (utilisateur) ; 30 affichées en cinématique |
| `VICTORY_BURY_ASIDE=1` | Les objets lâchés sont détruits sur un fil à part | Blocage du relay aux changements de scène 186 -> 2 ms |
| `VICTORY_GUARDS_FAST=1` | Gardes mémoire sans verrou aux deux endroits chauds (base) | Attentes du verrou 82 -> 47 ms cumulées par image |
| `VICTORY_AFFINITY=free` | Les fils du jeu ne sont plus épinglés sur la disposition de la console (masques 0x1f00, 0x2000 sur des coeurs lents) | **Le plus gros gain** : voir ci-dessous |
| `VICTORY_BUFFER_POOL=1` (code) | Tampons d'envoi et partagés découpés dans des tas (d'après VIctory-NVIDIA 95509b9) | Attentes de résidence 27 000 -> 1 000 ; vitesse inchangée seule |
| `VICTORY_KEEP_SHOWN=checked` (code) | Un emplacement ne garde l'ancienne texture que si c'est la même déplacée (VIctory-NVIDIA #280) | Plus de bras multicolores (utilisateur) ; texture unie une demi-seconde par moments |

Toujours dans le code, éteints : `VICTORY_RAYMISS_LEFT_OUT=1` (VIctory-NVIDIA #428, autre correctif des reflets, pas
nécessaire). Verrous de kyokyotosh f3c48099 (table des textures placées sous verrou partagé, tampons de relecture réutilisés) :
toujours actifs, pas d'interrupteur.

## Vitesse, mêmes 10-127 s de 3D (parties de l'utilisateur avec génération d'images)
| Partie | Image moyenne | Vraies i/s | Secondes en baisse | Pire image | Affichées (médiane) |
|---|---|---|---|---|---|
| 20 h 52 (saut RT seul) | 112 ms | 8,9 | 26 | 366 ms | 20,7 |
| 21 h 06 (+ objets à part, gardes rapides) | 106 ms | 9,4 | 15 | 272 ms | 21,7 |
| 21 h 27 (+ tampons en blocs) | 121 ms | 8,2 | 19 | 525 ms | 19,4 |
| **21 h 40 (+ coeurs libres)** | **86,7 ms** | **11,5** | **4** | **162 ms** | 23,2 |
| 21 h 44 (+ priorité haute) | 86,5 ms | 11,6 | 1 | 159 ms | 23,6 |
| 21 h 57 (+ correctif des bras) | 100 ms (60-127 s : 79,7) | 10,0 (60-127 s : 12,5) | 23 | 197 ms | 22,8 |

Une seule partie par ligne, scènes pas parfaitement alignées. La première minute de la dernière partie est plus lente :
à surveiller (le correctif des bras lit 8 Kio de mémoire par emplacement déplacé, 36 236 fois en 147 s).

## Essayé et écarté
- Crochets mémoire + `KLBF_TEX_TRIM` (réglages du banc klbf #165) : pas mieux, chargement plus long.
- Cinq réglages de la base (`BATCH_KEEP`, `BIND_FILTER`, `CARD_LISTS`, `ALLOC_OUTSIDE`, `KLBF_SAMPLER_ORDER`) : pas mieux,
  une texture fausse vue.
- Correctif « prelude » de VIctory-NVIDIA #33 : ne s'applique pas (notre base n'a pas ces envois).
- Instructions AMD émulées sur ce processeur Intel : ~65 000 en 3 min, négligeable (les fréquentes déjà remplacées).

## Ce qui reste
1. **Vitesse** (priorité de l'utilisateur). Notre fil `victory-submit` travaille ~57 ms par image ; dont **~26 ms de copies**
   (~55 Mo des données du jeu par image), 3,4 ms à sortir les octets envoyés, et la passe du tas (~23 ms, autre fil). Le fil
   principal du jeu calcule ~52-58 % du temps et attend un événement le reste. Pistes : VIctory-NVIDIA 041d0ee (copies de
   `send::take` réparties sur plusieurs fils), 7ab985d (`VICTORY_WIDE_CHUNK`), a115e71 (`VICTORY_WAIT_SPIN`), kyokyotosh
   8eb6f81b (`VICTORY_HEAP_PASS_AT_SUBMIT`, -3 ms chez lui). Les attentes de 760-880 ms au chargement restent (textures).
2. **Téléphone illisible** (toutes les versions). Sur nos captures du diner l'écran se lit mais la traduction en bas est
   blanche sur une table surexposée ; VIctory-NVIDIA #545 (écran noir : exposition bloquée à 2^-10) sans correctif. Il faut
   une capture de ce que voit l'utilisateur.
3. **Zoom sur photo (LT) tout noir** : capture « ZOOMER RT » ; rien de public (#1388 : photos noires dans la galerie, piste
   d'une texture écrite par la carte que le processeur relit, `VICTORY_TEXTURE_BACK`).
4. Textures unies une demi-seconde, couloirs sombres (VIctory-NVIDIA #475 : `VICTORY_AMBIENT_LEAST`, plancher de lumière),
   son des appels téléphoniques absent (connu chez klbf #143).

## Outils d'analyse
`S:\xsrt_port\work\analysis\tools\` : `claude_play.py` (résumé d'une partie), `claude_cross.py` / `claude_cmp*.py`
(comparaisons sur les mêmes secondes), `claude_main.py` (ce que fait le fil principal), `claude_waits.py` (attentes de
résidence). Ils lisent les journaux nettoyés des codes de couleur (`sed 's/\x1b\[[0-9;]*m//g'`).

## Rappels
- Les parties : c'est l'utilisateur qui joue (option du lanceur) ; ne pas compiler ni lancer de partie pendant qu'il joue.
- Lire « priorité haute » dans un journal : la ligne `the process runs above normal priority ... high=true|false`, pas le
  mot `KLBF_PRIORITY` seul (erreur faite ce soir, corrigée).
- Rien de public : pas de fichiers du jeu, pas de journaux, pas de provenance de l'exe.
