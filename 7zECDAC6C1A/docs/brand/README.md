# Halyard — le logo

<p align="center">
  <img src="github/halyard-banner.svg" alt="Halyard" width="100%">
</p>

## L'idée
Une drisse (*halyard*), c'est le cordage qui hisse la voile. Le voilier dit « on hisse le jeu jusqu'au PC », sans
dessiner de manette ni de console. Les deux voiles sont séparées par un vide : ce vide, c'est le mât.

## Les versions

| Aperçu | Fichier | Quand l'utiliser |
|---|---|---|
| <img src="icon/halyard-icon.svg" width="64" alt=""> | [`icon/halyard-icon.svg`](icon/halyard-icon.svg) | **Version principale.** Avatar GitHub, favicon, raccourci, partout où il faut un carré. |
| <img src="icon/halyard-icon-light.svg" width="64" alt=""> | [`icon/halyard-icon-light.svg`](icon/halyard-icon-light.svg) | Variante claire, sur fond coloré ou chargé. |
| <img src="lockup/halyard-lockup-light.svg" width="200" alt=""> | [`lockup/halyard-lockup-light.svg`](lockup/halyard-lockup-light.svg) | Icône + nom, sur fond clair. |
| <img src="lockup/halyard-lockup-dark.svg" width="200" alt=""> | [`lockup/halyard-lockup-dark.svg`](lockup/halyard-lockup-dark.svg) | Icône + nom, sur fond sombre. |
| <img src="lockup/halyard-lockup-black.svg" width="200" alt=""> | [`lockup/halyard-lockup-black.svg`](lockup/halyard-lockup-black.svg) · [`-white.svg`](lockup/halyard-lockup-white.svg) | Une seule couleur : impression, gravure, autocollant découpé. |
| <img src="symbol/halyard-symbol.svg" width="64" alt=""> | [`symbol/halyard-symbol.svg`](symbol/halyard-symbol.svg) | Voilier seul, sans tuile, sur fond clair. |
| <img src="symbol/halyard-symbol-on-dark.svg" width="64" alt=""> | [`symbol/halyard-symbol-on-dark.svg`](symbol/halyard-symbol-on-dark.svg) | Voilier seul, sur fond sombre (coque blanche). |
| <img src="symbol/halyard-symbol-violet.svg" width="64" alt=""> | [`symbol/`](symbol/) `-violet`, `-ink`, `-black`, `-white` | Voilier seul, une couleur. |
| <img src="github/halyard-banner.svg" width="200" alt=""> | [`github/halyard-banner.svg`](github/halyard-banner.svg) | Bannière en haut du README. |
| <img src="github/halyard-social-preview.svg" width="200" alt=""> | [`github/halyard-social-preview.svg`](github/halyard-social-preview.svg) | Aperçu des liens (1280×640) : GitHub → Settings → Social preview. |
| <img src="web/favicon.svg" width="32" alt=""> | [`web/favicon.svg`](web/favicon.svg) · [`web/icon-full-bleed.svg`](web/icon-full-bleed.svg) | Favicon et icône pleine (si une page web arrive un jour). |

Le dépôt ne garde que du texte (règle de [docs/asset-policy.md](../asset-policy.md), vérifiée par `cargo xtask
policy`) : les logos y sont en SVG. Les exports PNG et ICO du kit (icônes 16 à 1024 px, favicons, aperçu social en
PNG, à envoyer tel quel dans Settings → Social preview) restent hors du dépôt, dans `halyard-logo-kit.zip`.

## Couleurs

| Rôle | HEX | RGB |
|---|---|---|
| Violet (haut du dégradé) | `#6A3BF0` | 106, 59, 240 |
| Magenta | `#D23BDA` | 210, 59, 218 |
| Rose | `#FF4F8B` | 255, 79, 139 |
| Orange (bas du dégradé) | `#FF9A3C` | 255, 154, 60 |
| Violet nuit (texte, coque) | `#1C0A36` | 28, 10, 54 |

Dégradé : en diagonale, violet en haut à gauche → orange en bas à droite.
Une seule couleur à choisir : violet `#6A3BF0`, ou violet nuit `#1C0A36`.

## Espace et tailles
- **Marge autour du logo :** au moins la hauteur de la coque du voilier, sur les quatre côtés.
- **Taille minimum :** icône 16 px (favicon) ; logo avec le nom, 24 px de haut à l'écran.
- En dessous de 24 px, utiliser l'icône seule, jamais le logo avec le nom.

## À ne pas faire
- Déformer, étirer, pencher ou faire tourner le logo.
- Changer les couleurs du dégradé, ou en ajouter.
- Ajouter une ombre, un contour ou un effet lumineux.
- Mettre le voilier blanc sur un fond clair, ou la coque violet nuit sur un fond sombre.
- Réécrire « HALYARD » avec une autre police : les lettres sont dessinées, utiliser les fichiers.

## Dans un README
```markdown
<p align="center">
  <img src="docs/brand/github/halyard-banner.svg" alt="Halyard" width="100%">
</p>
```

## Favicon (si une page web arrive un jour)
```html
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
```
(`favicon.ico` et `apple-touch-icon.png` sont dans le kit, hors du dépôt.)

## Bon à savoir
Les lettres de « HALYARD » sont dessinées à la main en tracés : aucune police à installer, aucune licence à gérer.
Seule la phrase de la bannière et de l'aperçu social est du texte, affiché avec la police du système (Inter, Segoe UI,
Helvetica ou Arial). Le logo ne reprend aucun élément de Rockstar ni de Microsoft (pas de « VI », pas de logo Xbox).
