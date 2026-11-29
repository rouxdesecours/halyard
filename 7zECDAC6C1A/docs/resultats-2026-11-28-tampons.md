# 28/11/2026, 20 h 30 — petits tampons placés (VICTORY_PLACED_BUFFERS, commit 1230f94e)

Suite de `docs/handoff-2026-11-28-soir.md`. Série `work\boot\series_placed_buffers.ps1` : une partie sans, une avec.

## Prouvé : la mémoire
| | sans (20 h 21) | avec (20 h 24) | référence res_off (19 h 50) |
|---|---|---|---|
| carte, usage réel en fin de partie | 16 936 Mo | **10 461 Mo** | 17 304 Mo |
| budget donné par Windows | ~13 100 | 15 419 puis ~13 100 | ~13 100 |
| mémoire privée max | 35,1 Go | **27,7 Go** | 34,7 Go |
| copies de textures vivantes | 1 491 Mo | 3 921 Mo | 1 592 Mo |
| copies « laissées faute de place » | 3 271 Mo | 961 Mo | 4 630 Mo |
| copies de tampons refusées (lignes du journal) | 72 | 0 | — |

8 732 petits tampons vivants tiennent dans 11 tas (704 Mo) ; à 2 Mio pièce : 17 464 Mo. 481 remises à zéro = 109 ms
en tout. Correction du handoff : « 18 415 Mo » est le net (réserve des cibles comprise), l'usage réel était 17 304.

## Pas prouvé : la vitesse
- avec : 9,0 i/s (médiane 9,4) ; sans : 4,3 (médiane 5) **puis plantage** ; référence de 19 h 50, mêmes réglages : 9,1
  (médiane 9,9). La partie « sans » est anormale : elle ne sert pas de témoin. Contre la référence : **pas de gain
  mesuré** en moyenne. Par tranche : moins bien de 0 à 60 s (5,6-6,0 contre 7,4-9,5), mieux de 80 à 120 s
  (15,0 / 12,8 contre 10,5 / 11,1). Une seule partie de chaque, scènes pas alignées.
- Conditions différentes : captures 1920×1009 dans cette série, 1818×993 à 19 h 50 ; RAM libre au départ différente.
- Carte occupée 19-50 % avec le correctif : le temps d'image est ailleurs (préparation 34-65 ms, reste à attribuer).
- Le coût d'ActivateRays n'a pas été remesuré (ni RGP ni RMV) : on ne sait pas si descripteurs, code et scratch sont
  revenus en mémoire locale.

## Vérifié
- Les 3 avertissements de vues de tampons existent dans les parties d'avant : pas liés.
- Zones noires sur les personnages : aussi sans le correctif (placed_off, tex_low). Rien ne désigne le correctif, mais
  une seule partie « avec » ne suffit pas à l'innocenter.
- Plantage de la partie « sans » : code du jeu +0x4e9b54a (lecture à 0xc), adresse jamais vue avant ; RAM libre min 0,2 Go.
  Cause inconnue.
- Monde en 83 s au lieu de 42 : ~40 s à 30 i/s sur un écran à ~10 objets avant le chargement (menu ; cause non cherchée).

## Nouvelle piste
Le budget passe de 15 419 à ~13 100 Mo quand la carte atteint ~10,2 Go, dans les trois parties, et il oscille
plusieurs fois par image autour de ce seuil (19 h 27 min 36). La règle de place des textures se cale sur la valeur basse.

## Suite
1. Refaire sans/avec en alternance (3 + 3 parties, ~25 min), PC libre, même taille de fenêtre.
2. Trace RMV avec le correctif : où sont le tas de vues, le code des pipelines et le scratch ?
3. Le même gaspillage côté RAM : `shared_buffer` / `upload_buffer` (8 362 tampons partagés faits, 6 933 Mo).

## 20 h 45 — deux parties de plus (série 3 + 3 arrêtée après 2)
Série `series_placed_buffers6.ps1` : arrêtée une première fois par un défaut du script (il prenait la partie précédente
qui se fermait pour un jeu de l'utilisateur ; corrigé), puis partie 3 fermée à la main et série arrêtée à sa demande.

| | p6_1 avec | p6_2 sans |
|---|---|---|
| images/s, moyenne (médiane) | 10,0 (11,6) | 10,8 (12,3) |
| de 80 à 120 s (scène chargée) | 13,1 puis 13,9 | 13,3 puis 13,9 |
| carte, usage réel | 9 820 Mo | 17 166 Mo |
| mémoire privée max | 27,5 Go | 34,6 Go |
| textures envoyées dans les 20 premières secondes | 3 393 Mo | 2 142 Mo |
| RAM libre en fin de partie | ~4,4 Go | ~2,6 Go |

- Même vitesse une fois la scène chargée : 52-56 ms de préparation sur 72 ms, c'est le processeur qui limite.
- Avis de l'utilisateur sur p6_1 (avec) : la meilleure, « ça va plus vite et tout charge ». Les chiffres confirment le
  chargement des textures, pas la moyenne d'images/s (plus basse de 20 à 60 s : 8,1 / 7,2 contre 10,9 / 11,8, pendant que
  plus de textures arrivent ; lien non prouvé). Capture à 90 s : même scène, quasi identique.
- Les objets « dropped without a host pipeline » (265 par image, ~3 000 en cinématique) sont tous des étapes du
  constructeur de ray tracing, éteint exprès (journal de diagnostic de 17 h 06) : pas des shaders manquants.

## Reflet bleu-blanc sur les yeux (signalé par l'utilisateur ; présent avec et sans les tampons placés)
Cause décrite par klbf (f88d1ca9, d'après kyokyotosh et zzz/avatarmanz) et VIctory-NVIDIA (2db59d4) : sans ray tracing,
les rayons de reflet ratés (`CS_RayMiss`) reçoivent la lumière du ciel (10 à 30 contre 0,01 à 0,1 pour la pièce).
Notre v26 a déjà le correctif, `KLBF_EYES_FIX=1`, éteint ; il ne fait rien sans l'éclairage de secours
(`VICTORY_AMBIENT` ou `KLBF_AMBIENT_EST`), éteint aussi dans `scripts/settings.ps1`. PAS ENCORE ESSAYÉ ici.
Essai : `bench.ps1 -Label eyes_on -More @{ KLBF_EYES_FIX='1'; VICTORY_AMBIENT='0.8' }` ; regarder la capture à 45 s.
Si insuffisant : porter `VICTORY_AMBIENT_SPECULAR` de VIctory-NVIDIA (estimation dans la direction du reflet, GPL-3.0).
