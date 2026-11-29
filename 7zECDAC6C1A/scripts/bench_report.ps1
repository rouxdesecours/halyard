# usage: scripts\bench_report.ps1 [-Skip 20] [-Seconds 100] [-Filter 's2_*']
# Reads the bench logs (work\boot\bench_<label>_<stamp>_stderr.log) again and gives, per run, the frame rate in 3D
# from -Skip seconds after the first world frame (the driver still makes effects then) over -Seconds seconds, the
# draws left out in that window, and how the run ended.
param([int]$Skip = 20, [int]$Seconds = 100, [string]$Filter = '*', [string]$Logs = '')
if (-not $Logs) { . (Join-Path $PSScriptRoot 'paths.ps1'); $Logs = Join-Path (Get-HalyardPaths).Work 'boot' }
$rx = 'host: ([0-9.]+) fps, ([0-9.]+) ms/frame.*?, ([0-9]+) draws/frame, dropped ([0-9]+)'
$ansi = [string][char]27 + '\[[0-9;]*m'
Get-ChildItem -LiteralPath $Logs -Filter "bench_${Filter}_stderr.log" | Sort-Object LastWriteTime | ForEach-Object {
    $clean = Get-Content -LiteralPath $_.FullName | ForEach-Object { $_ -replace $ansi, '' }
    $lines = $clean | Select-String -Pattern "^([0-9-]+T[0-9:.]+)Z.*$rx" | ForEach-Object {
        $g = $_.Matches[0].Groups
        [pscustomobject]@{ At = [datetime]$g[1].Value; Fps = [double]$g[2].Value; Draws = [int]$g[4].Value; Dropped = [int]$g[5].Value }
    }
    $world = $lines | Where-Object { $_.Draws -ge 1000 } | Select-Object -First 1
    $label = $_.Name -replace '^bench_', '' -replace '_stderr\.log$', ''
    if (-not $world) { "{0,-34} pas de 3D" -f $label; return }
    $from = $world.At.AddSeconds($Skip); $to = $from.AddSeconds($Seconds)
    $w = @($lines | Where-Object { $_.At -ge $from -and $_.At -le $to })
    $fps = @($w | ForEach-Object { $_.Fps } | Sort-Object)
    $closed = [bool]($clean | Select-String -Pattern 'window closed' -Quiet)
    $failed = [bool]($clean | Select-String -Pattern 'host GPU failure|unhandled exception' -Quiet)
    $end = if ($failed) { 'plantage' } elseif ($closed -and $w.Count -lt ($Seconds / 6)) { 'ferme tot' } else { 'ok' }
    if (-not $fps.Count) { "{0,-34} 3D trop courte ({1})" -f $label, $end; return }
    "{0,-34} {1,5:N1} i/s moy  {2,5:N1} med  {3,5:N1} min | {4,5} objets {5,4} perdus | {6} mesures | {7}" -f $label,
        ($fps | Measure-Object -Average).Average, $fps[[int]($fps.Count / 2)], $fps[0],
        [int](($w | Measure-Object Draws -Average).Average), [int](($w | Measure-Object Dropped -Average).Average), $fps.Count, $end
}
