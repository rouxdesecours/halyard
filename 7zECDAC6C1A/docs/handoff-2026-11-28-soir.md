# Passation du 28/11/2026, 20 h 15 — ActivateRays et la mémoire de la carte

Suite de `docs/handoff-2026-11-28.md` (18 h). Branche privée `v26.11.5-halyard`, copie de travail
`S:\xsrt_port\halyard-v26`. PC : RX 9060 XT 16 Go, 24 Go de RAM, i5-14400F.

## État au moment de la passation
- L'exe `S:\xsrt_port\victory-target\release\victory.exe` est la v26 de ce commit, bloquée par le pare-feu
  (`scripts\check_blocked.ps1` → BLOQUE). Le traducteur n'a pas changé depuis 18 h : le cache
  `work\cache_v26` et le warm (83 197 pipelines, 692 s, fini à 18 h 08) restent valides
  (vérifié : même clé de cache pour ActivateRays).
- Seul changement de code de ce commit : `VICTORY_PAGES_LINE=1` imprime la ligne du pool de pages de
  textures (« texture pages (VICTORY_PAGE_POOL=…) ») dans un build normal, toutes les 5 s (avant :
  build `diagnostics` seulement). Sans l'interrupteur, rien ne change.
- Aucun jeu ne tourne. La dernière partie de test (`pages_line`) a été arrêtée par l'utilisateur avant
  la fin : la ligne du pool de pages n'a pas encore été lue.

## Ce qui a été trouvé (dans l'ordre)

### 1. ActivateRays analysé hors du jeu (RGA)
- Conteneur du shader 39f0e9aeb156a61c extrait de `shaders.rpf` (enregistrement SGD5, deflate brut) :
  `work\analysis\activate_one\activate.cdxil`. Traduit seul dans un cache à part avec les réglages
  normaux (même entrée que le cache du jeu), DXIL 121 Ko.
- Compilé pour gfx1200 avec `rga -s dx12 -c gfx1200 --cs-blob <dxil> --rs-bin rs.bin` (signature racine
  fabriquée par `make_rs.py` : 8 constantes racine, 2 samplers statiques, tas indexés directement ;
  `--rs-hlsl` ne connaît pas l'indexation directe).
- Résultat : **256 VGPR + 2 592 octets de scratch par thread, 102 SGPR sur 106, 24 606 v_readfirstlane**.
  La version console : 49 VGPR, 99 SGPR, pas de scratch.
- Boucle d'essai : `work\analysis\activate_one\variant.ps1 <nom> VAR=VALEUR` (traduction seule + RGA,
  ~2-3 min). Autres outils là : `dec_entry.py` (lit une entrée du cache VSH1/VSH2), `dxil_live.py`
  (pression de registres du DXIL, sur `dxc -dumpbin`), `variant_vn.ps1` (même chose pour un autre exe).
- Le DXIL n'est pas gonflé : ~170 valeurs vivantes au pic, 136 à travers la zone de recherche. C'est le
  compilateur AMD qui fait exploser la pression. Formes du programme : tout le shader est dans deux
  boucles console (garde `icmp ult .., 4096`), trois jonctions à 222/211/179 prédécesseurs (blocs
  13844, 7718, 7704 : sorties anticipées de la recherche de voisins déroulée), tables de constantes
  compilées par la console en chaînes de 32 comparaisons.
- Essais sans gain (tous retirés, patchs dans `work\analysis\`) : index de tas « base + constante »
  (`view_base_fold.patch` : le pilote garde un registre de décalage par descripteur), passes
  `VICTORY_SHADER_OPT` 59/47 (pire / pareil ; =0 bloque RGA), zéro par thread dans chaque écriture de
  VGPR (`vgpr_diverge.patch` : readfirstlane 24 606 → 524 mais scratch 2 592 → 3 792).
- VIctory-NVIDIA (`refs\vnvidia`, compilé par l'utilisateur : le classificateur m'a refusé de compiler
  un exe tiers à l'emplacement bloqué) : traduction d'ActivateRays **identique** (256 VGPR, même
  scratch). Leur « quelques ms » (issue #504) était un temps d'image sur un PC limité par le processeur.

### 2. Capture RGP en jeu (`work\analysis\rgp\activate_1128_185234.rgp`)
- Script `work\boot\rgp_capture.ps1` : RadeonDeveloperPanelCLI `--mode profiling
  --rgp-instruction-tracing`, partie de banc normale avec `VICTORY_ACTIVATE_RAYS_EVERY=1`, capture
  envoyée sur l'entrée standard (octets bruts `\r\nc\r\n`) 40 s après le monde.
- ActivateRays = `Dispatch(920,1,1)`, 94,5 ms sous traçage, **seul sur la carte**, 5 vagues sur 16 par
  SIMD (limité par les VGPR), **30,5 ms par vague pour ~15 600 instructions** (≈ 4 500 cycles
  d'attente par instruction). Trace complète, pas de boucle infinie (première boucle : 4 tours).
- Liste d'instructions copiée (presse-papiers autorisé) → `work\analysis\rgp\activate_instr.txt` :
  **> 80 % du coût = trafic de débordement** : ~3 400 accès scratch par vague contre ~30 vraies
  lectures ; `s_wait_loadcnt` 62 % (attentes de 150 000 à 650 000 cycles), écritures scratch 11,5 %.

### 3. Trace mémoire RMV (`work\analysis\rgp\memory_1128_193829.rmv`)
- Script `work\boot\rmv_capture.ps1` (même principe, `--mode memory`). ETW pas entièrement configuré.
- **Blocs vitaux relégués dans la RAM du PC** : notre tas de vues visible des shaders (Descriptors,
  128 Mio, préféré Local, 120 Mio en Host), le bloc de code des pipelines du pilote (729 ressources,
  128 Mio, 120 Mio en Host), un bloc de 82 Mio sans ressource = l'anneau de scratch dimensionné pour
  ActivateRays (2 592 × 32 × 1 024 vagues ; 77 Mio en Host). Les shaders vont donc chercher
  instructions, descripteurs et débordements à travers le PCIe.
- Cause : dépassement de la mémoire de la carte. Ligne du jeu : « card 18 415 MB in use of 13 123 MB ».
- Vue des tas : Local 15,4 Go demandés sur 15,9 ; Host 6,9 Go. Total alloué 28 Go dont seulement
  11,3 Go liés à des ressources. **En Local, les ressources ne font que 3,7 Go** (32 372 ressources) :
  ~11,7 Go de la carte sont des allocations sans ressource visible (dont beaucoup de blocs de 64 Mio,
  0 ressource, tas « Unspecified », tout en Local ; une partie est sans doute le pool de pages de
  textures, dont RMV ne voit pas les textures mappées).
- Ligne du jeu : copies de textures vivantes 1,6 Go, fenêtres 785 / 3,2 Go, espace libre dans les tas
  0,4 Go : elle n'explique pas les ~13 Go restants.

### 4. Priorités de résidence (tout retiré)
- `ID3D12Device1::SetResidencyPriority` **refuse les pipeline states et les tas de descripteurs**
  (E_INVALIDARG) et la carte a été perdue juste après (2 parties sur 2 : plantage dans
  amdxc64.dll+0x14186a, device removed). Ne jamais leur passer ces objets.
- Tas de textures (`pool.rs`, `pool/pages.rs`) en priorité LOW (`textures_low.patch`) : accepté mais
  **pire : 6,4 images/s contre 9,1**.

## Mesures (banc, réglages par défaut : Series S, PAGE_POOL, ACTIVATE_RAYS_EVERY=2)
- `res_off` 28/11 19 h 50 : 9,1 images/s en moyenne, médiane 9,9, monde en 48 s, 34,7 Go privés.
- Sous capture RGP (ActivateRays chaque image) : 4,9 ; sous trace RMV : 4,9.

## Prochaines étapes conseillées
1. Partie de banc avec `-More @{ VICTORY_PAGES_LINE = '1' }` et lire la dernière ligne « texture pages
   (VICTORY_PAGE_POOL=…) » du journal : tas du pool, pages vivantes / libres / au repos, tas d'avance.
2. Trouver à qui sont les ~11,7 Go de la carte sans ressource (blocs de 64 Mio vides, préférence
   « Unspecified ») : pool de pages (tas gardés, pages au repos), `pool.rs` (BLOCK), fenêtres sur la
   mémoire du jeu, listes hôtes (1 003 vivantes). Objectif : **libérer ~5 Go** pour repasser sous le
   budget (~13-14 Go).
3. Refaire une trace RMV : vérifier que le tas de vues, le code des pipelines et le scratch repassent en
   Local. Si oui, ActivateRays devrait fondre (son coût est surtout des accès PCIe) et tout le reste
   accélérer.
4. Les correctifs mémoire de `main` (be28182c petites textures/tampons placés, 65db84fb textures
   limitées dans les tas, 34617f1d spans + VICTORY_VRAM_SITES) ne sont pas dans la v26 : elle n'a ni
   `placement.rs` ni `vram.rs` ; à réécrire sur son système (`pool.rs`, `pool/pages.rs`,
   `resource.rs`) si l'étape 2 montre le même gaspillage (ressources dédiées de 2 Mio pour de petits
   objets).

## Rappels
- Parties de test : seulement quand l'utilisateur ne touche pas aux fenêtres (prévenir avant).
- Un exe d'un autre projet : c'est l'utilisateur qui le compile (le classificateur refuse que je le
  fasse à l'emplacement bloqué). Remettre ensuite le nôtre (`cargo build --release --locked -p victory`
  avec `CARGO_TARGET_DIR=S:\xsrt_port\victory-target`, ~50 s) et revérifier le blocage.
- RGP/RMV : ouvrir par `request_access` sur le chemin complet de l'exe (pas son nom) ; mettre la fenêtre
  au premier plan avec ShowWindow/SetForegroundWindow (open_application lance une seconde instance) ;
  RGP ne trie pas la liste d'instructions : la copier (Ctrl+A, Ctrl+C, presse-papiers autorisé).
