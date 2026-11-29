# usage: scripts/run_safe.ps1 [-Minutes 25] [-Every 10] [-Console series-s|series-x] [-RayTracing] [-NoProbeRays]
#                            [-More @{VICTORY_X='1'}] [-Exe ...] [-GameDir ...] [-Victory ...] [-Work ...]
# Runs the title with Halyard's victory.exe. REFUSES to start unless scripts\check_blocked.ps1 says victory.exe has
# enabled Block rules inbound and outbound (scripts\firewall_block.ps1, as administrator, adds them). The title's files
# are read from -GameDir through VICTORY_TITLE_DIR, so the executable can stay outside a read-only game folder that is
# never written. Cache, saves, logs and window captures go under -Work (local only, never committed).
# Settings: scripts\settings.ps1 (the ones the launcher uses).
param(
    [string]$Exe = '',
    [string]$GameDir = '',
    [string]$Victory = '',
    [string]$Work = '',
    [int]$Minutes = 25,
    [int]$Every = 10,
    [string]$Console = 'series-x',
    [switch]$RayTracing,
    [switch]$NoProbeRays,
    [hashtable]$More = @{})
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
. (Join-Path $here 'paths.ps1')
$paths = Resolve-HalyardPaths -Exe $Exe -GameDir $GameDir -Victory $Victory -Work $Work
if (-not $paths) { exit 2 }
$Exe = $paths.Exe; $GameDir = $paths.GameDir; $Victory = $paths.Victory; $Work = $paths.Work
& (Join-Path $here 'check_blocked.ps1') $Victory
if ($LASTEXITCODE -ne 0) { "NOT RUN: $Victory is not blocked in both directions (scripts\firewall_block.ps1, as administrator)."; exit 3 }
. (Join-Path $here 'settings.ps1')
Set-HalyardSettings -GameDir $GameDir -Work $Work -RayTracing:$RayTracing -NoProbeRays:$NoProbeRays -More $More
$logs = Join-Path $Work 'boot'
$stamp = Get-Date -Format 'MMdd_HHmmss'; $frames = Join-Path $Work "frames\halyard_$stamp"
"halyard  $Victory`nstamp    $stamp`nconsole  $Console"
Get-ChildItem Env:VICTORY_* | Sort-Object Name | ForEach-Object { "  $($_.Name)=$($_.Value)" }
$runArgs = @('run', $Exe, '--execute')
if ($Console) { $runArgs = @('run', '--console', $Console, $Exe, '--execute') }
$p = Start-Process -FilePath $Victory -ArgumentList $runArgs -WorkingDirectory $Work `
     -RedirectStandardError (Join-Path $logs "halyard_${stamp}_stderr.log") `
     -RedirectStandardOutput (Join-Path $logs "halyard_${stamp}_stdout.log") -PassThru -NoNewWindow
"pid $($p.Id)"
& (Join-Path $here 'watch_frames.ps1') -GamePid $p.Id -Dir $frames -Minutes $Minutes -Every $Every -Class '*'
