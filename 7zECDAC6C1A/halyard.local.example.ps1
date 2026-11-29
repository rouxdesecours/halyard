# Copie ce fichier en halyard.local.ps1 (même dossier, ignoré par git) et mets les chemins de TON PC.
# Les chemins doivent être hors du dépôt. Les variables HALYARD_* et les paramètres des scripts passent avant.
@{
    # L'exécutable du jeu.
    Exe     = 'D:\halyard-data\exe\game_scarlett_master.exe'
    # Le dossier des fichiers du jeu (lu seulement, jamais modifié).
    GameDir = 'D:\halyard-data\game'
    # victory.exe compilé (par défaut : <dépôt>\target\release\victory.exe, ou $env:CARGO_TARGET_DIR\release).
    # Victory = 'D:\halyard-data\victory-target\release\victory.exe'
    # Cache, sauvegardes, journaux, captures (par défaut : %LOCALAPPDATA%\halyard\work).
    # Work    = 'D:\halyard-data\work'
    # DLL AMD FidelityFX : FSR, et génération d'images (par défaut : le dossier ffx à côté du dépôt).
    # Ffx     = 'D:\halyard-data\ffx'
}
