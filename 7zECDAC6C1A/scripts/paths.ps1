# Halyard : les chemins de ce PC, au même endroit pour tous les scripts.
# Dot-source : . scripts\paths.ps1 ; $p = Get-HalyardPaths
#
# Ordre de priorité, pour chaque chemin :
#   1. le paramètre passé au script (-Exe, -GameDir, -Victory, -Work) ;
#   2. la variable d'environnement (HALYARD_EXE, HALYARD_GAME_DIR, HALYARD_VICTORY, HALYARD_WORK, HALYARD_FFX) ;
#   3. le fichier halyard.local.ps1 à la racine du dépôt (ignoré par git, modèle : halyard.local.example.ps1) ;
#   4. une valeur par défaut, sauf pour l'exécutable et le dossier du jeu, qu'il faut toujours renseigner.

function Get-HalyardRoot { Split-Path -Parent $PSScriptRoot }

function Get-HalyardPaths {
    $root = Get-HalyardRoot
    $local = @{}
    $file = Join-Path $root 'halyard.local.ps1'
    if (Test-Path -LiteralPath $file) {
        $loaded = & $file
        if ($loaded -is [hashtable]) { $local = $loaded }
        else { Write-Warning "$file doit renvoyer une table @{ ... } (voir halyard.local.example.ps1) : ignore." }
    }
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
    $defaultWork = if ($env:LOCALAPPDATA) { Join-Path $env:LOCALAPPDATA 'halyard\work' } else { Join-Path $root 'work' }
    $defaults = @{
        Exe     = ''
        GameDir = ''
        Victory = Join-Path $target 'release\victory.exe'
        Work    = $defaultWork
        # Dossier des DLL AMD FidelityFX (FSR, génération d'images). Par défaut : à côté du dépôt, comme avant.
        Ffx     = Join-Path (Split-Path -Parent $root) 'ffx'
    }
    $envNames = @{ Exe = 'HALYARD_EXE'; GameDir = 'HALYARD_GAME_DIR'; Victory = 'HALYARD_VICTORY'; Work = 'HALYARD_WORK'; Ffx = 'HALYARD_FFX' }
    $out = @{}
    foreach ($k in $defaults.Keys) {
        $fromEnv = [Environment]::GetEnvironmentVariable($envNames[$k])
        $out[$k] = if ($fromEnv) { $fromEnv } elseif ($local[$k]) { [string]$local[$k] } else { $defaults[$k] }
    }
    $out
}

# Remplit les chemins laisses vides par l'appelant (les parametres du script, '' par defaut).
# Renvoie la table complete, ou $null apres un message clair si l'executable ou le dossier du jeu manque.
function Resolve-HalyardPaths([string]$Exe, [string]$GameDir, [string]$Victory, [string]$Work) {
    $p = Get-HalyardPaths
    if ($Exe) { $p.Exe = $Exe }
    if ($GameDir) { $p.GameDir = $GameDir }
    if ($Victory) { $p.Victory = $Victory }
    if ($Work) { $p.Work = $Work }
    $missing = @(@('Exe', 'GameDir') | Where-Object { -not $p[$_] })
    if ($missing.Count -gt 0) {
        $example = Join-Path (Get-HalyardRoot) 'halyard.local.example.ps1'
        Write-Host "  Chemins non renseignes : $($missing -join ', ')." -ForegroundColor Red
        Write-Host "  Copie $example en halyard.local.ps1 (meme dossier) et remplis-le," -ForegroundColor Red
        Write-Host '  ou passe -Exe / -GameDir au script, ou definis HALYARD_EXE / HALYARD_GAME_DIR.' -ForegroundColor Red
        return $null
    }
    $p
}
