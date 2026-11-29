<p align="center">
  <img src="docs/brand/github/halyard-banner.svg" alt="Halyard" width="100%">
</p>

**Fait tourner un jeu Xbox Series (X|S) sur un PC Windows, à partir de ta propre copie du jeu.**

![Avancement de Halyard vers un jeu jouable](docs/progress.svg)

> **Dépôt privé, travail en cours.** L'image ci-dessus montre l'état réel. Elle est redessinée à chaque étape avec
> `python -I scripts/progress_svg.py`, à partir de [docs/progress.json](docs/progress.json).

## Où on en est, en clair

Sur ce PC (Radeon RX 9060 XT 16 Go, Core i5-14400F, 24 Go de RAM), le jeu démarre, passe les écrans de profil, le logo,
les réglages et le générique, puis **les cinématiques et la prison du prologue se jouent en 3D**. Base : klbf-lab
stable v26.11.5, plus les correctifs de Halyard du 28/11 : mémoire de la carte allégée (17 → 10 Go), reflet des yeux,
bras multicolores, fils du jeu laissés à Windows au lieu d'être épinglés sur les coeurs lents, préparation du ray
tracing sautée quand il est éteint. Mesuré en jeu : **~11-12 vraies images/s, ~24 affichées** avec la génération
d'images d'AMD, peu de baisses, pas de plantage dans les parties du soir. Au banc (même scène, sans génération
d'images), `VICTORY_CARD_LISTS` par défaut depuis le 28/11 23 h 45 : **12,5 → 13,7-14,3 vraies images/s de moyenne**
([docs/veille-2026-11-28.md](docs/veille-2026-11-28.md), dernière section). Le ray tracing du jeu (ombres, lumière
indirecte) est remplacé par l'éclairage de secours. Restent : le téléphone illisible, le zoom sur photo tout noir,
quelques textures unies une demi-seconde, le son des appels, et la vitesse (objectif 30 vraies images/s).

**Pour jouer : double-cliquer sur `Lancer_Halyard.cmd`, option 1.** Ce qui a été mesuré, partie par partie :
[docs/veille-2026-11-28.md](docs/veille-2026-11-28.md).

| Étape | État |
|---|---|
| Image dans la fenêtre du jeu | ✅ |
| Première vraie image | ✅ |
| Logo et générique d'intro | ✅ |
| Écrans de démarrage (profil, réglages, mentions) | ✅ |
| Scène 3D (cinématique, monde) | ✅ yeux et bras corrigés ; restent le téléphone et le zoom photo |
| Manette, clavier et son | ⏳ clavier et souris ; pas de son dans les appels |
| Jouable : monde fluide et stable | ⏳ ~11-12 vraies images/s, ~24 affichées, peu de baisses |

## D'où vient Halyard

Halyard est une version privée de **[VIctory](https://github.com/Marvisak/VIctory)** (GPL-3.0-or-later), par
Marvisak et ses contributeurs. Depuis le 2026-11-25 (après-midi), sa base est
**[klbf-lab](https://github.com/PastiiJay/klbf-lab)** (PastiiJay), une version pour cartes AMD issue de
**victory-gta6** (fxceless) : sur ce PC, elle tourne deux fois plus vite que l'ancienne base (5 images/s dans le
prologue) et dessine les murs et la fenêtre. On y a ajouté l'éclairage de secours (« stand-ins ») de
**[victory-perf](https://github.com/vitutu1/victory-perf)** (vitutu1, d'après ScarlettPort de ZigZagBoi1), qui
éclaire les zones que le ray tracing du jeu laisse noires. L'ancienne base (victory-amd + victory-gta6) reste dans
l'historique de `main`. Le README de klbf-lab est dans [docs/KLBF_README.md](docs/KLBF_README.md). Ce que Halyard
ajoute est listé dans [NOTICE.md](NOTICE.md).

Le premier Halyard, un runtime C++ sur Vulkan issu du projet communautaire Leonida, est gardé dans la branche
`archive/cpp-runtime` (tag `cpp-runtime-final`). On y reprendra ce qui peut servir, par exemple la réparation du
désassemblage des registres larges ou les tests de couleur.

## Comment ça marche

Le code x86-64 du jeu tourne tel quel dans le processus : il n'y a pas d'émulation du processeur. Halyard fournit ce
qui manque au PC :

- **le chargeur**, qui ouvre l'exécutable du jeu et ses DLL et relie chaque import à notre implémentation, à celle de
  Windows ou à celle du jeu ;
- **les services système de la console** : utilisateur hors ligne, sauvegardes, fichiers, DirectStorage, manette,
  son ;
- **Direct3D 12.X** (la version console) traduit vers le Direct3D 12 du PC ;
- **le traducteur de shaders**, qui recompile le code GPU de la console (AMD RDNA2) en DXIL au premier usage et le
  garde en cache.

Le détail, en anglais : [docs/architecture.md](docs/architecture.md). Le README d'origine de VIctory est dans
[docs/VICTORY_README.md](docs/VICTORY_README.md).

## Lancer le jeu

Tout est expliqué dans [docs/lancer.md](docs/lancer.md). En bref : compiler avec Rust, bloquer l'exécutable dans le
pare-feu (`scripts\firewall_block.ps1`, en administrateur), puis lancer `scripts\run_safe.ps1`. Le script refuse de
démarrer si le blocage n'est pas en place.

## Ce que ce dépôt ne contient jamais

Aucun fichier du jeu, aucun exécutable, aucune clé, aucun contenu extrait, aucune capture d'écran ni journal. Rien ici
ne déchiffre quoi que ce soit ni ne contourne une protection. Il faut sa propre copie du jeu, obtenue légalement.
`cargo xtask policy` vérifie à chaque commit que seuls nos fichiers texte entrent dans le dépôt.

## Licence

GPL-3.0-or-later ([LICENSE](LICENSE)), héritée de VIctory. Les parties tierces gardent leur propre licence.
