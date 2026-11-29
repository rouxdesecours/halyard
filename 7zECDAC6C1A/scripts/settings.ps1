# Halyard : les réglages conseillés, partagés par le lanceur (launch.ps1) et les essais (run_safe.ps1, bench.ps1).
# Base : klbf-lab stable v26.11.5 (28/11, branche stable-amd, ligne Op-lite/victory-scarlett). Réglages de son
# play.ps1 (« the standing set »), tels quels ; à nous : les dossiers (jeu en lecture seule, cache, sauvegardes), la
# liste AMD de 48 programmes et la DLL FSR d'AMD déjà sur ce PC (dossier Ffx, voir scripts\paths.ps1).
# Dot-source : . scripts\settings.ps1 ; Set-HalyardSettings -GameDir ... -Work ... [-RayTracing] [-FsrX] [-More @{}]
# Profil de carte : -Gpu (sauf auto), puis HALYARD_GPU, puis le nom de la carte (Win32_VideoController).
function Get-HalyardGpu {
    param([string]$Gpu = 'auto')
    if ($Gpu -and $Gpu -ne 'auto') { return $Gpu }
    if ($env:HALYARD_GPU) { return $env:HALYARD_GPU.ToLower() }
    $names = @(Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue | ForEach-Object { $_.Name })
    if ($names -match 'RX 9\d{3}') { return 'rdna4' }
    if ($names -match 'RX 7\d{3}') { return 'rdna3' }
    return 'other'
}
function Set-HalyardSettings {
    param(
        [Parameter(Mandatory)][string]$GameDir,
        [Parameter(Mandatory)][string]$Work,
        [switch]$RayTracing,
        [switch]$NoProbeRays,
        # Profil X avec FSR 4 (KLBF_X_FSR) ; le profil S (run --console series-s) prend la DLL FSR de lui-même.
        [switch]$FsrX,
        [ValidateSet('quality', 'balanced', 'performance', 'ultraperformance')][string]$FsrQuality = 'performance',
        [switch]$Hooks,
        # Génération d'images d'AMD (KLBF_FRAMEGEN) : une image fabriquée entre deux vraies ; il faut le chargeur et la DLL
        # de génération d'AMD à côté de la DLL FSR (dossier Ffx, signées AMD, SDK 2.4.0, téléchargées le 28/11).
        [switch]$FrameGen,
        # Avec la liste AMD (ancienne protection) : la v26 corrige elle-même le plantage du compilateur AMD (RX 9000),
        # et la liste retirait des morceaux des visages (28/11). Sans elle : 8,1 i/s, image juste, aucune carte perdue.
        [switch]$SkipList,
        # Profil de carte : auto (detection), rdna4 (RX 9000, la carte de mise au point), rdna3 (RX 7000), other.
        # Ordre : ce parametre, puis HALYARD_GPU, puis la detection (Get-HalyardGpu).
        [ValidateSet('auto', 'rdna4', 'rdna3', 'other')][string]$Gpu = 'auto',
        # Sur rdna3 la liste AMD est mise d'office (voir plus bas) ; -NoSkipList la retire quand meme.
        [switch]$NoSkipList,
        [hashtable]$More = @{})
    $gpuProfile = Get-HalyardGpu -Gpu $Gpu
    # RDNA3 (RX 7000) : rien n'a ete mesure sur ces cartes. La v26 corrige le plantage du compilateur AMD sur les RX 9000
    # seulement ; sur RDNA3 on garde la protection (les 48 programmes de skip-amd.txt) contre la carte perdue
    # (0x887A0007), au prix possible de morceaux de visages. A essayer sans avec -NoSkipList.
    if ($gpuProfile -eq 'rdna3') { $SkipList = $true }
    if ($NoSkipList) { $SkipList = $false }
    Write-Host "Profil carte : $gpuProfile$(if ($SkipList) { ' (liste AMD)' })"
    Get-ChildItem Env:VICTORY_* | ForEach-Object { Remove-Item "Env:$($_.Name)" }
    Get-ChildItem Env:KLBF_* | ForEach-Object { Remove-Item "Env:$($_.Name)" }
    $set = [ordered]@{
        VICTORY_TITLE_DIR = $GameDir; VICTORY_GAME_DIR = $GameDir
        VICTORY_CACHE_DIR = (Join-Path $Work 'cache_v26'); VICTORY_DATA_DIR = (Join-Path $Work 'victory_data')
        KLBF_LAUNCHER = 'play.ps1'; KLBF_LOG_DIR = (Join-Path $Work 'boot')
        # play.ps1 de klbf v26.11.5, tel quel.
        VICTORY_JOIN_COPIES = '1'; VICTORY_REFRESH_ONCE = '1'; VICTORY_CARD_REHASH_RUNS = '1'; VICTORY_BACK_OWN_VIEW = '1'
        VICTORY_WIDE_MERGE = '1'; VICTORY_MIRROR_FAST = '1'; VICTORY_FRAME_LOG = '1'; VICTORY_CARD_METER = '1'
        VICTORY_PIPELINE_WAIT_MS = '500'; VICTORY_ASYNC_SUBMIT = '1'; VICTORY_QUEUE2 = '1'; VICTORY_INDIRECT_WINDOW = '1'
        VICTORY_TEXTURE_NO_WAIT = '1'; VICTORY_COPY_PLAIN = '1'; VICTORY_WIDE_TEXTURES = '1'; VICTORY_INDIRECT_GATHER = '1'
        VICTORY_LATE_WAIT_LISTS = '1024'; VICTORY_CARD_FILLS_BATCH = '0'; VICTORY_GATHER_DISPATCH = '0'
        VICTORY_RELAY = '2'; VICTORY_WIDE_BACK = '1'; VICTORY_RELAY_COPY = '1'; VICTORY_CARD_STEPS = '2'
        VICTORY_INDIRECT_BATCH = '2'; VICTORY_MAP_THREADS = '1'; VICTORY_CARD_AWAKE = '0'; VICTORY_SHOW_AFTER = '1'
        VICTORY_JOIN_PARTS = '8'; VICTORY_UPLOAD_AHEAD = '1'; VICTORY_CARD_BUFFERS_MIN_KB = '64'
        VICTORY_LEVELS_ON_DEMAND = '0'
        VICTORY_POOL_DISCARD = '1'; VICTORY_FILL_TITLE = '1'; VICTORY_PARTIAL_DELTA = '1'; VICTORY_BAKE_DELTA = '1'
        VICTORY_MAP_LOCK_FINE = '1'; VICTORY_POOL_CAP = '1'
        VICTORY_TABLE_MEMO = '1'; VICTORY_LIST_ALIAS_EXACT = '1'
        VICTORY_HEAP_CHANGED_MAX = '0'; VICTORY_HEAP_PASS_MAX = '0'
        VICTORY_PIPELINE_BOOK = '1'
        VICTORY_BAKE_TEXTURES_MS = '10000'
        VICTORY_PLANE_NOW = '1'
        # Halyard, RX 9060 XT + 24 Go (28/11) : textures sur des pages partagées, 8,1 -> 11,4 images/s (médiane 12),
        # moins de mémoire de carte débordée dans la RAM.
        VICTORY_PAGE_POOL = '1'
        # Halyard (28/11) : les rayons des sondes de lumière (CS_ScreenProbes_ActivateRays, ~41 ms de carte par
        # image sur une RX 9060 XT) une image sur deux : 8,1 -> 8,8 images/s, image inchangée.
        VICTORY_ACTIVATE_RAYS_EVERY = '2'
        # Halyard (28/11) : reflet bleu-blanc sur les yeux (sans ray tracing, les reflets rates prennent la lumiere
        # du ciel) : correctif de klbf, qui a besoin de l'eclairage de secours. Yeux normaux et pieces eclairees,
        # confirme par l'utilisateur. Sans effet avec le ray tracing.
        KLBF_EYES_FIX = '1'; VICTORY_AMBIENT = '0.8'
        # Halyard (28/11, d'apres ScarlettPort 399) : les programmes qui ne preparent que la geometrie du ray tracing
        # sont sautes quand il est eteint. Essaye et adopte par l'utilisateur. Sans effet avec le ray tracing.
        VICTORY_BVH_INPUT_SKIP = '1'
        # Halyard (28/11) : les objets laches sont detruits sur un fil a part. Mesure sur deux parties : le relay y
        # restait jusqu'a 186 ms par image aux changements de scene, 2 ms au pire avec.
        VICTORY_BURY_ASIDE = '1'
        # Halyard (28/11) : gardes memoire sans leur verrou aux deux endroits chauds (Op-lite, deja dans la base).
        # Attentes cumulees du verrou 82 -> 47 ms par image ; image jugee normale par l'utilisateur.
        VICTORY_GUARDS_FAST = '1'
        # Halyard (28/11, partie de l'utilisateur en option 8 de 21 h 40) : les fils du jeu ne sont plus epingles sur la
        # disposition de la console (sur un i5-14400F les processeurs 12-15 sont des coeurs lents ; masques 0x1f00 et
        # 0x2000), les tampons d'envoi et partages decoupes dans des tas. Sur les memes 117 s : image moyenne 104-121 -> 87 ms,
        # vraies images 8,2-9,7 -> 11,5, secondes en baisse 14-19 -> 4, pire image 272-525 -> 162 ms. (Priorite haute :
        # pas dans cette partie, essai 7 du lanceur.)
        VICTORY_AFFINITY = 'free'; VICTORY_BUFFER_POOL = '1'
        # Halyard (28/11, d'apres VIctory-NVIDIA 280) : un emplacement ne garde l'ancienne texture le temps de l'envoi
        # que si c'est la meme deplacee ; sinon la texture neutre un instant. Plus de bras multicolores (le gardien du
        # couloir), confirme par l'utilisateur ; 36 094 emplacements neutres un instant, 142 gardes, en 147 s de jeu.
        VICTORY_KEEP_SHOWN = 'checked'
        # Halyard (28/11 nuit, deja dans la base : foxhound 441446d / 8c1fa5d) : les copies en memoire de la carte a
        # renvoyer sont prises dans une liste tenue a mesure qu'on les touche, au lieu d'un parcours des ~3 900 copies a
        # chacun des ~37 envois par image (7 % du fil d'envoi, chronologie de 23 h 21). Banc, meme scene : 12,5 i/s de
        # moyenne (mediane 12,2) -> 14,3 (15,9), puis 13,7 (18,4) sur une deuxieme partie ; image propre.
        VICTORY_CARD_LISTS = '1'
        # Halyard (29/11, 2 h, d'apres kyokyotosh 8eb6f81b) : la passe du tas tourne quand la liste part a la carte,
        # plus a sa fermeture par le fil du jeu. Banc en alternance : sans 16,3 / 18,8 i/s de moyenne, avec 18,4 / 18,9 /
        # 16,6 (gain petit, dans le bruit de +-2 i/s entre parties) ; captures propres ; preferee par l'utilisateur.
        # (VICTORY_SEND_WIDE_KB=256, copies d'envoi reparties des 256 Kio : 18,5 / 16,3, pas de gain net, reste eteint.)
        VICTORY_HEAP_PASS_AT_SUBMIT = '1'
        # Halyard (29/11, 13 h 20, porte de klbf 36068fbb / 836e69d9 / c96d2bc6, par defaut chez eux depuis v26.11.7) :
        # anti-scintillement. Textures du jeu envoyees en tete de liste, une texture neuve montree seulement quand les
        # listes d'avant ont tourne, relecture des tables. Banc 3 + 3 en alternance : captures 6/6 propres avec, 2/6
        # abimees sans (visage ou cou multicolores ; 3/12 en comptant la nuit) ; cout 19,3 -> 18,1 i/s de moyenne.
        KLBF_PRELUDE_UPLOADS = '1'; KLBF_SHOW_NEW_LATER = '1'; KLBF_TABLED_REREAD = '1'
        # Halyard (29/11, 15 h 15, porte de klbf 96f0b90e, d'apres VIctory-NVIDIA #501) : les grosses copies dans la
        # memoire de la carte comparees seulement la ou elles ont ete ecrites recemment. Banc 3 x 4 en alternance :
        # reference 17,4 i/s, 43 % du temps sous 15 ; avec 17,9 i/s, 34 % du temps sous 15 (30 / 33 / 38 contre
        # 38 / 46 / 46) ; captures propres. (Detuilage sur la carte KLBF_GPU_DETILE : 17,4, plancher pire, reste eteint.)
        KLBF_LAZY_COMPARE_MB = '64'; KLBF_LAZY_NARROW = '1'
        # Halyard (29/11, 17 h) : le nettoyage de la memoire (VICTORY_POOL_DISCARD, actif sous 4 Go de RAM libre, donc tout
        # le temps ici) garde le verrou de la table des pages pendant ses remises a zero ; les appels de mappage du jeu
        # attendaient derriere (compteur VICTORY_REMAP_METER). Par morceaux de 64 pages au lieu de 1 024 : banc 3 + 3,
        # 17,0 -> 17,7 i/s, temps sous 15 i/s 46 % -> 38 % (38 / 39 / 38 contre 38 / 48 / 52).
        VICTORY_POOL_DISCARD_PIECE = '64'
    }
    if ($Hooks) { $set.VICTORY_GPU_ONLY = '1'; $set.VICTORY_KNOWN_WRITES = '1' }
    # Les 48 programmes que le compilateur AMD ne passe pas (klbf Lab 39/63, docs/klbf/skip-amd.txt de beta-2) :
    # sans eux la v12 a perdu la carte deux fois ici (27/11, 0x887A0007).
    if ($SkipList) { $set.VICTORY_SKIP_PIPELINES = (Get-Content (Join-Path $PSScriptRoot 'skip-amd.txt') -Raw).Trim() }
    if (-not $NoProbeRays -and -not $RayTracing) { $set.VICTORY_PROBE_RAYS = '1' }
    if ($RayTracing) { $set.VICTORY_BVH_BUILDER = '1' }
    # La DLL FSR d'AMD (signée, 4.1.2) dans le dossier Ffx : le profil S s'en sert toujours ; le profil X avec -FsrX.
    # Dossier : Ffx de halyard.local.ps1 / HALYARD_FFX (scripts\paths.ps1), par defaut le dossier ffx a cote du depot.
    . (Join-Path $PSScriptRoot 'paths.ps1')
    $fsr = Join-Path (Get-HalyardPaths).Ffx 'amd_fidelityfx_upscaler_dx12.dll'
    if (Test-Path $fsr) {
        $set.VICTORY_FSR_DLL = $fsr
        if ($FsrX) { $set.KLBF_X_FSR = '1'; $set.KLBF_X_FSR_QUALITY = $FsrQuality }
        $ffx = Split-Path -Parent $fsr
        if ($FrameGen -and (Test-Path (Join-Path $ffx 'amd_fidelityfx_loader_dx12.dll')) -and
            (Test-Path (Join-Path $ffx 'amd_fidelityfx_framegeneration_dx12.dll'))) { $set.KLBF_FRAMEGEN = '1' }
    }
    foreach ($k in $More.Keys) { $set[$k] = [string]$More[$k] }
    foreach ($k in $set.Keys) { Set-Item "Env:$k" $set[$k] }
    New-Item -ItemType Directory -Force $set.VICTORY_CACHE_DIR, $set.VICTORY_DATA_DIR, (Join-Path $Work 'boot') | Out-Null
}
