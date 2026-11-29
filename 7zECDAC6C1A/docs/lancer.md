# Compiler et lancer Halyard

## Ce qu'il faut

- Windows 10 ou 11 en 64 bits, un processeur avec AVX2.
- Une carte graphique Direct3D 12 avec le Shader Model 6.6 et les mesh shaders.
- Rust, installé par `rustup`. La version exacte est fixée par `rust-toolchain.toml` et s'installe toute seule.
- Les outils de compilation C++ de Visual Studio (Build Tools) et le Windows SDK, qui fournit `dxil.dll`.
- Ta propre copie du jeu : un dossier avec ses fichiers, et son exécutable.
- **Beaucoup de mémoire** : cette base utilise 37 à 45 Go (mémoire « validée »). Avec 16 Go de RAM, Windows agrandit
  tout seul le fichier d'échange (il faut donc de la place sur le disque système : 25 Go et plus). Les autres projets
  conseillent 32 Go de RAM au minimum, 64 Go idéalement.

## Pas à pas (première fois)

1. **Installer Rust** : <https://rustup.rs>, lancer `rustup-init.exe`, choix par défaut.
2. **Installer les Build Tools** de Visual Studio 2022 ou 2026 : cocher « Développement Desktop en C++ ».
3. **Récupérer le dépôt** : `git clone https://github.com/rouxdesecours/halyard`, puis ouvrir un **nouveau** terminal
   PowerShell dans le dossier du projet (`7zECDAC6C1A`).
4. **Renseigner les chemins** : copier `halyard.local.example.ps1` en `halyard.local.ps1` et y mettre `Exe` et `GameDir`
   (voir « Les chemins de ton PC »).
5. **Compiler** : `cargo build --locked --release -p victory --features diagnostics` (la première fois : 10 à 30 min).
   L'exe est `target\release\victory.exe`.
6. **Bloquer le réseau**, une fois, dans un PowerShell **administrateur** :
   `powershell -ExecutionPolicy Bypass -File scripts\firewall_block.ps1 <chemin complet de target\release\victory.exe>`.
   Vérifier avec `scripts\check_blocked.ps1` : il doit afficher `BLOQUE`.
7. **(Facultatif) DLL FSR d'AMD** : les mettre dans le dossier `Ffx` ; sans elles, utiliser l'option 3 du lanceur.
8. **Lancer** : double-cliquer sur `Lancer_Halyard.cmd`, d'abord l'option **5** (préparer les shaders, une fois par
   version), puis l'option **1** (ou **3** sans FSR).

Le détail de chaque étape est dans les sections suivantes.

## Installer les outils (une fois)

1. **Rust** : télécharger et lancer `rustup-init.exe` depuis <https://rustup.rs>, choix par défaut. La version exacte
   (`rust-toolchain.toml`) s'installe toute seule à la première compilation.
2. **Build Tools de Visual Studio 2022 ou 2026** : depuis <https://visualstudio.microsoft.com/fr/downloads/> (section « Outils pour
   Visual Studio »), cocher la charge de travail **« Développement Desktop en C++ »** (elle inclut le Windows SDK).
3. **Git** : <https://git-scm.com>, puis `git clone https://github.com/rouxdesecours/halyard`.

Ouvrir ensuite un nouveau terminal PowerShell (pour que `cargo` soit trouvé) dans le dossier du projet.

## Selon ta carte graphique

Les réglages de `scripts\settings.ps1` ont été mis au point sur une Radeon RX 9060 XT (RDNA4). Le script choisit un
profil selon la carte détectée (affiché au lancement : « Profil carte : ... ») :

- `rdna4` (RX 9000) : les réglages tels quels.
- `rdna3` (RX 7000) : mêmes réglages, plus la liste AMD (les 48 programmes de `skip-amd.txt`), car le correctif du
  compilateur AMD de la v26 ne vise que les RX 9000. Non mesuré sur RDNA3. Si des visages sont abîmés et que ça ne
  plante pas sans, passer `-NoSkipList`.
- `other` : les réglages tels quels, sans garantie ; si ça plante, essayer l'option 3 du lanceur, puis `-SkipList`.

Pour forcer un profil : `HALYARD_GPU=rdna3` (ou `rdna4`, `other`) dans l'environnement, ou `-Gpu` sur `Set-HalyardSettings`.
Sur une carte NVIDIA, partir de `scripts\play-3070.ps1`. FSR et la génération d'images d'AMD demandent les DLL FidelityFX dans le dossier `Ffx`.

## Les chemins de ton PC

Copie `halyard.local.example.ps1` en `halyard.local.ps1` (à la racine, ignoré par git) et renseigne au moins `Exe` et
`GameDir`. `Victory` (par défaut `target\release\victory.exe`), `Work` (par défaut `%LOCALAPPDATA%\halyard\work`) et
`Ffx` (DLL AMD FidelityFX) sont facultatifs. Les variables `HALYARD_*` et les paramètres `-Exe`, `-GameDir`, `-Victory`,
`-Work` des scripts passent avant le fichier. Plus bas, `<victory.exe>` et `<Work>` désignent ces chemins.

## Le lanceur (le plus simple)

Double-cliquer sur `Lancer_Halyard.cmd`, à la racine du dépôt. Menu :

1. **Jouer** : mode Series S + FSR 4 + génération d'images d'AMD, le plus fluide à l'écran.
2. **Jouer sans génération** : mode Series S + FSR 4, vraies images seulement, commandes plus directes.
3. **Jouer, mode Series X** : plus net, plus lent ; marche aussi sans les DLL FSR.
4. **Jouer avec ray tracing** : les pièces sont éclairées par le ray tracing du jeu lui-même, beaucoup plus lent.
5. **Préparer les shaders** : une fois après chaque mise à jour (quelques minutes).
6. **Quitter**.
7. **Plus rapide** : comme 1 sans l'anti-scintillement (environ 1 image/s de plus, visages multicolores possibles).
8. **Retour arrière** : comme 1, fils du jeu placés comme sur la console.
9. **Sans correctif des bras** : comme 1, l'ancienne texture gardée (bras multicolores possibles).
10. **Qualité basse** : comme 1, détail au loin, petits objets, ombres et rendu baissés.

Il vérifie le blocage du pare-feu avant chaque lancement (1 à 2 secondes) et refuse de démarrer sinon. Les réglages
sont dans `scripts\settings.ps1`. En haut à gauche de l'image : images/s, temps par image, mémoire vidéo et RAM
(F3 le cache ou le montre).

## Les commandes dans le jeu

Le clavier fait manette (touches par position : sur un clavier AZERTY, ce sont les touches **Z Q S D** qui font
avancer, aller à gauche, reculer, aller à droite, comme W A S D sur un clavier américain) :

| Touche (position QWERTY) | Sur AZERTY | Manette |
|---|---|---|
| W A S D | Z Q S D | stick gauche (marcher) |
| I J K L | I J K L | stick droit (caméra) |
| Z / C | W / C | gâchettes gauche / droite |
| Q / E | A / E | LB / RB |
| Entrée | Entrée | A |
| Retour arrière | Retour arrière | B |
| X / Y | X / Y | X / Y |
| Échap / Tab | Échap / Tab | Menu / Vue |
| flèches | flèches | croix |

Une manette Xbox branchée marche aussi. Fermer la fenêtre arrête le jeu.

## Compiler

```powershell
# Facultatif : compiler ailleurs que dans <dépôt>\target (mettre alors Victory dans halyard.local.ps1).
# $env:CARGO_TARGET_DIR = 'D:\halyard-data\victory-target'
$env:CARGO_PROFILE_RELEASE_LTO = 'false'; $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '16'
cargo build --locked --release -p victory --features diagnostics
```

L'exécutable est `target\release\victory.exe` (ou `$env:CARGO_TARGET_DIR\release\victory.exe`) : c'est `<victory.exe>`. Garde toujours le même chemin, parce que le
blocage du pare-feu est lié au chemin exact. (`diagnostics` donne le compteur à l'écran et les journaux détaillés.)

## Bloquer le réseau (une seule fois, en administrateur)

```powershell
powershell -ExecutionPolicy Bypass -File scripts\firewall_block.ps1 <victory.exe>
```

`scripts\check_blocked.ps1` vérifie le blocage sans droits administrateur. Il affiche `BLOQUE` quand le blocage est en
place, et `NON BLOQUE (ne pas lancer)` sinon.

## Préparer les shaders (une fois par version)

```powershell
$env:VICTORY_GAME_DIR = '<dossier du jeu>'; $env:VICTORY_CACHE_DIR = '<Work>\cache_v26'
<victory.exe> shaders <dossier du jeu>\shaders.rpf
```

Le processeur traduit d'avance tous les shaders du jeu (25 694 en 3 minutes ici). Après une première partie,
`victory.exe warm --used` prépare aussi dans le pilote les pipelines que cette partie a utilisés.

## Lancer à la main (essais)

```powershell
powershell -ExecutionPolicy Bypass -File scripts\run_safe.ps1 -Minutes 20 -Every 30
```

Le script refuse de démarrer si `victory.exe` n'est pas bloqué dans les deux sens, lit les fichiers du jeu sans jamais
y écrire, range cache, sauvegardes, journaux et captures dans `<Work>`, capture la fenêtre régulièrement et
arrête le jeu après `-Minutes`. Options : `-RayTracing`, `-NoProbeRays`, `-Console series-s`,
`-More @{VICTORY_KEYS='25:Enter,35:Enter'}` (touches simulées, même sans le focus).
