# Brief de reprise (pour l'agent suivant) — mis à jour le 2026-11-26 vers 20:55

> **Depuis le 28/11/2026 vers 21 h 55 : une seule branche, `main`, et un seul dossier, `S:\xsrt_port\Halyard`.**
> `main` est la version utilisée (klbf-lab stable v26.11.5 + les correctifs de Halyard du 28/11) ; on lance
> `Lancer_Halyard.cmd`. Les anciennes branches (`lab63`, `lab39`, `v12`, `base-9070`, `halyard-klbf`,
> `archive/cpp-runtime`) sont des étiquettes `archive/...`. Ce qui suit sur les branches est l'histoire d'avant.
> Pour reprendre : [handoff-2026-11-28-nuit.md](handoff-2026-11-28-nuit.md) (résumé) et
> [veille-2026-11-28.md](veille-2026-11-28.md) (le détail, partie par partie).


Ce fichier dit où en est Halyard et comment continuer sans rien redécouvrir. Lire aussi `docs/lancer.md`.

## Le but

Faire tourner le jeu Xbox Series de l'utilisateur sur son PC Windows, jusqu'à ce qu'il soit **jouable, rapide et joli**
(pas de zones noires). PC : Radeon RX 9060 XT 16 Go (RDNA 4), 16 Go de RAM, deux écrans 1080p. L'utilisateur parle
français ; il veut des comptes rendus simples et des images du jeu.

## Règles à respecter absolument

- Dépôt GitHub **privé** `Sc4ros/halyard` : ne jamais le rendre public sans accord. Jamais d'exe, de fichier du jeu, de
  shader généré, de journal, de capture ou de trame dans le dépôt. Ne jamais dire publiquement qu'on a l'exe ni d'où il
  vient.
- Dossier du jeu `S:\GAME.Xbox.v1.0.2.1` en **lecture seule** (jamais écrire dedans). L'exe est à part :
  `S:\xsrt_port\exe\game_scarlett_master.exe` ; `VICTORY_TITLE_DIR` pointe le dossier du jeu.
- **Avant chaque lancement** de `victory.exe` : `scripts\check_blocked.ps1` doit afficher `BLOQUE` (règle pare-feu
  sortante et entrante sur le chemin exact `S:\xsrt_port\victory-target\release\victory.exe`). Toujours compiler vers ce
  même chemin (`CARGO_TARGET_DIR=S:\xsrt_port\victory-target`). Le contrôle prend jusqu'à 2,5 min.
- Ne jamais télécharger ni exécuter de binaire, de build tout fait ou de « patch » (code source GPL seulement). Pas de
  matériel NDA/GDK, pas de clés, pas de déchiffrement, pas de contournement de protection. Ne pas utiliser OpenScarlett.
  Le SDK FidelityFX (binaire AMD) n'a pas été téléchargé : demander à l'utilisateur avant.
- Garder au moins **50 Go libres sur S:** (surveiller avec un moniteur `df`). Ne jamais éteindre/redémarrer le PC.
- Chercher d'abord chez les autres projets avant de corriger soi-même. Pousser chaque étape sur GitHub (privé).
- Commits : terminer par `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Le code

**Depuis le 2026-11-26 vers 20:45, la base de travail est la branche `lab63`** : klbf-lab Lab 63 (branche `beta-2`
de PastiiJay/klbf-lab, commit `bedecd64`, **sans** les deux commits Agility SDK `0379f346`/`3a2c4dd0` qui téléchargent
un binaire Microsoft) + nos ajouts : `VICTORY_TITLE_DIR` (dossier du jeu en lecture seule), éclairage de secours de
victory-perf (`VICTORY_AMBIENT_STUB`, `VICTORY_SHADOWMASK_STUB`), réserve de mémoire validée
(`victory_hle::commit_reserve`, `VICTORY_COMMIT_RESERVE_GB`), reprise des listes de commandes refusées
(`when_memory_frees`), touches du clavier par position (AZERTY : Z Q S D), lanceur, scripts, docs en français.
Lab 63 apporte : textures plafonnées (`VICTORY_TEXTURE_MAX_DIM`, 512 = leur `-LowMemory`, conseillé pour 16 Go), souris
(caméra + gâchettes), panneau F10 / capture F12, verrou du compilateur AMD, réserve de listes plafonnée
(`VICTORY_LIST_POOL_MB=2048`), renderer ports 1 et 2.

**Branche `base-9070` (essayée le 26/11, abandonnée pour ce PC)** : avatarmanz/VIctory-7900XTX + branche `rx9070xt` de
Belobug (~22 images/s chez eux, PC à 64 Go). Ici elle charge jusqu'au monde puis meurt aux premières images 3D :
`E_OUTOFMEMORY` sur les listes de commandes et tampons partagés, **66 Mo de RAM libre** (la mémoire validée, elle,
suffisait grâce à la réserve). Leurs notes : 40-46 Go privés, dont ~9 Go d'allocateurs de listes. À reprendre si
l'utilisateur passe à 32-64 Go de RAM.

- Classement : portwatch-vi.xyz (`/data/tracker.json`). Au 26/11 : Belobug ~22 images/s (RX 9070 XT, 64 Go),
  AvatarManz ~16 vérifié (7900 XTX, 64 Go), klbf Lab 61 ~14 (RX 9070 XT, 32 Go), Kelvaroq ~10 (NVIDIA). DexNom :
  meilleure image et ray tracing sur AMD, 1 à 4 images/s. **Tous ces chiffres viennent de PC à 32-64 Go de RAM.**
- **Mémoire de ce PC** : 16 Go de RAM, fichier d'échange géré par Windows sur S: (17 Go au repos, a grandi à 25 Go).
  S: nettoyé le 26/11 avec l'accord de l'utilisateur (`work\seonida` + `work\palmetto_lib` supprimés) : 150 Go libres.
- Remotes git dans `Halyard` : `klbf`, `belobug`, `avatarmanz`, `dexnom`, `kelvaroq`, `gta6`/`vfork` (fxceless),
  `victory` (Marvisak), `victory-amd`, `anyx`. `git fetch <remote> '+refs/heads/*:refs/remotes/<remote>/*'`.
- Ancienne base klbf Lab 39 (3 à 5 images/s ici) : `main` jusqu'au 26/11 (`7e1a2dda`).

## Préparer et lancer (lab63)

- Compiler : `CARGO_TARGET_DIR=S:\xsrt_port\victory-target CARGO_PROFILE_RELEASE_LTO=false
  CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 cargo build --locked --release -p victory --features diagnostics`
  (même chemin d'exe que la règle du pare-feu).
- Pré-construction (mêmes réglages que le jeu, `scripts/settings.ps1`) :
  `victory.exe translate --cache --pipelines --jobs 8 S:\GAME.Xbox.v1.0.2.1\shaders.rpf`, en boucle jusqu'au code 0.
- Essai : `scripts\run_safe.ps1 -Minutes 20 -Every 30 -More @{VICTORY_KEYS='25:Enter,35:Enter,...'}`
  (`VICTORY_KEYS` marche sans le focus, build diagnostics). `-Textures 1024`, `-NoStandIns`, `-Console series-x`.
- `scripts\check_blocked.ps1` répond en 1,5 s (filtres d'application du programme).

## Où on en est (Halyard main, sur ce PC)

- Démarrage, logo, écrans de premier lancement, générique : OK, ~30 images/s. L'écran de profil attend A :
  `press_key.ps1`, ou `VICTORY_KEYS=30:Enter,40:Enter,50:Enter` avec un build `--features diagnostics`.
- Cinématique d'ouverture et prologue de la prison en 3D : 2 à 4 images/s, 20 min sans plantage. Les zones d'ombre et
  les visages restent noirs : le jeu calcule ces lumières par son propre ray tracing.
- `VICTORY_LEVELS_ON_DEMAND=1` : prologue atteint en 4 min au lieu de 15. `VICTORY_RT_RESOLVE=1` (avec
  `VICTORY_SHADER_OPT=59` et `VICTORY_SKIP_SHADERS=f16876929fa64f9f,c1eee35dbc50a9ef`) : la peau des bras et mains
  devient éclairée, les visages restent sombres.
- Ray tracing : `VICTORY_BVH_BUILDER=1` fait tourner le constructeur entier (53 programmes) sur la Radeon, mais il
  écrit des données fausses dans la mémoire du jeu (plantage 9 s après) ; `VICTORY_BVH_QUARANTINE=1` manque de mémoire.
- Compilateur AMD (`amdxc64.dll`, lecture de 0x8) : causé par la passe de nettoyage REUSE. `VICTORY_SHADER_OPT=59`
  (ou `0`, comme klbf) + les 2 programmes à sauter ci-dessus. Le pré-remplissage `victory warm` doit avoir ces réglages.
- Le clavier ne remplace que les boutons (pas les sticks) : pour bouger, il faut une manette ou le clavier/souris de
  victory-perf (pas encore porté).

## Ce qui était en cours au moment du relais

1. Pré-construction des pipelines de la branche `halyard-klbf` :
   `VICTORY_SHADER_OPT=0`, `VICTORY_SKIP_PIPELINES=39f0e9aeb156a61c`,
   `victory.exe translate --cache --pipelines --jobs 8 S:\GAME.Xbox.v1.0.2.1\shaders.rpf` (relancer jusqu'à une fin sans
   plantage ; journaux `S:\xsrt_port\work\boot\klbf_pipelines_N.log`). L'exe à
   `S:\xsrt_port\victory-target\release\victory.exe` est **celui de la branche klbf** (le rebâtir depuis `Halyard` pour
   revenir à main).
2. Puis lancer en jeu avec les réglages de klbf, sans le SDK FSR :
   `VICTORY_SHADER_OPT=0`, `VICTORY_SKIP_PIPELINES=39f0e9aeb156a61c`, `VICTORY_LATE_WAIT=1`, `VICTORY_WIDE_BACK=1`,
   `VICTORY_PIPELINE_WAIT_MS=24`, `VICTORY_RELAY_COPY_QUEUE=0`, `VICTORY_FFX_SIMPLE=1`, `VICTORY_AMBIENT_STUB=1`,
   `VICTORY_SHADOWMASK_STUB=1`, `VICTORY_LEVELS_ON_DEMAND=1` (à essayer), et l'argument `--console series-s`.
   `scripts\run_safe.ps1` ne passe pas `--console series-s` : l'ajouter (paramètre) ou lancer à la main après
   `check_blocked`.
3. Si klbf + stand-ins est meilleur (visages, murs, ombres éclairées, vitesse) : en faire la base de Halyard (comme on
   l'a fait avec VIctory), reporter nos scripts/docs/SVG, pousser, puis montrer les images à l'utilisateur.

## Résultat du premier essai de `halyard-klbf` (2026-11-25 14:05)

Pipelines pré-construits en 5 tours (17 min ; 2 programmes notés comme faisant planter le pilote, dans
`prebuild-crashed.txt` du cache). En jeu, mode rapide (`--console series-s`, `VICTORY_FFX_SIMPLE=1`) : **4,8 à
5 images/s** dans la scène de la fenêtre (contre 2,2 sur `main`), cadre de fenêtre et murs dessinés. Les stand-ins
s'appliquent (ambiante sur `34fb51b8a0312e82`, ombres sur 4 programmes) mais la pièce reste sombre avec la valeur par
défaut 0,1. Avec `VICTORY_AMBIENT_STUB_VALUE=0.35` (14:15) : la cellule, le t-shirt et le lit superposé sont visibles,
5,0 à 5,2 images/s stables ; quelques murs manquent (le ciel passe au travers : problème connu de klbf, 1 partie sur 6).
Valeur reprise dans `scripts\launch.ps1`. Prochaine étape : faire de `halyard-klbf` la base de Halyard.

## Lanceur pour l'utilisateur

`Lancer_Halyard.cmd` (racine du dépôt) ouvre `scripts\launch.ps1` : menu en français, contrôle du pare-feu, réglages
conseillés (ceux de klbf + stand-ins), mode rapide `--console series-s` + `VICTORY_FFX_SIMPLE=1`, pré-construction des
shaders en boucle. À garder à jour quand les réglages changent.

## Ensuite

- Comparer avec Belobug (n°1 portwatch) ; porter le clavier/souris et l'upscaler de victory-perf ; fusionner les
  commits de vitesse de victory-fork.
- Mettre à jour `README.md`, `docs/lancer.md`, `docs/progress.json` + SVG, et ce brief, à chaque étape.

## Sites de suivi

portwatch-vi.xyz (classement, données dans `/data/tracker.json`), vuyp.github.io/gta6-pc-race, gta6recomp.com/repo.
