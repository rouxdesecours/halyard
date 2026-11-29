# Compiler et lancer Halyard

## Ce qu'il faut

- Windows 10 ou 11 en 64 bits, un processeur avec AVX2.
- Une carte graphique Direct3D 12 avec le Shader Model 6.6 et les mesh shaders.
- Rust, installé par `rustup`. La version exacte est fixée par `rust-toolchain.toml` et s'installe toute seule.
- Les outils de compilation C++ de Visual Studio (Build Tools) et le Windows SDK, qui fournit `dxil.dll`.
- Ta propre copie du jeu : un dossier avec ses fichiers, et son exécutable.
- **Beaucoup de mémoire** : cette base utilise 37 à 45 Go (mémoire « validée »). Avec 16 Go de RAM, Windows agrandit
  tout seul le fichier d'échange (il faut donc de la place sur son disque : ici S:, 25 Go et plus). Les autres projets
  conseillent 32 Go de RAM au minimum, 64 Go idéalement.

## Le lanceur (le plus simple)

Double-cliquer sur `Lancer_Halyard.cmd`, à la racine du dépôt (`S:\xsrt_port\Halyard\Lancer_Halyard.cmd`). Menu :

1. **Jouer, mode rapide** : mode Series S (1080p), le plus fluide.
2. **Jouer, mode qualité** : mode Series X, plus net, plus lent.
3. **Jouer avec ray tracing** : les pièces sont éclairées par le ray tracing du jeu lui-même, environ deux fois plus lent.
4. **Jouer, mode sûr** : sans les optimisations récentes (si le 1 plante).
5. **Préparer les shaders** : une fois après chaque mise à jour (quelques minutes).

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
$env:CARGO_TARGET_DIR = 'S:\xsrt_port\victory-target'
$env:CARGO_PROFILE_RELEASE_LTO = 'false'; $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '16'
cargo build --locked --release -p victory --features diagnostics
```

L'exécutable est `S:\xsrt_port\victory-target\release\victory.exe`. Garde toujours le même chemin, parce que le
blocage du pare-feu est lié au chemin exact. (`diagnostics` donne le compteur à l'écran et les journaux détaillés.)

## Bloquer le réseau (une seule fois, en administrateur)

```powershell
powershell -ExecutionPolicy Bypass -File scripts\firewall_block.ps1 S:\xsrt_port\victory-target\release\victory.exe
```

`scripts\check_blocked.ps1` vérifie le blocage sans droits administrateur. Il affiche `BLOQUE` quand le blocage est en
place, et `NON BLOQUE (ne pas lancer)` sinon.

## Préparer les shaders (une fois par version)

```powershell
$env:VICTORY_GAME_DIR = '<dossier du jeu>'; $env:VICTORY_CACHE_DIR = 'S:\xsrt_port\work\victory_cache'
S:\xsrt_port\victory-target\release\victory.exe shaders <dossier du jeu>\shaders.rpf
```

Le processeur traduit d'avance tous les shaders du jeu (25 694 en 3 minutes ici). Après une première partie,
`victory.exe warm --used` prépare aussi dans le pilote les pipelines que cette partie a utilisés.

## Lancer à la main (essais)

```powershell
powershell -ExecutionPolicy Bypass -File scripts\run_safe.ps1 -Minutes 20 -Every 30
```

Le script refuse de démarrer si `victory.exe` n'est pas bloqué dans les deux sens, lit les fichiers du jeu sans jamais
y écrire, range cache, sauvegardes, journaux et captures dans `S:\xsrt_port\work`, capture la fenêtre régulièrement et
arrête le jeu après `-Minutes`. Options : `-Safe`, `-RayTracing`, `-NoPorts`, `-Console series-x`,
`-More @{VICTORY_KEYS='25:Enter,35:Enter'}` (touches simulées, même sans le focus).
