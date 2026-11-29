# usage: scripts\bench.ps1 -Label <name> [-Seconds3D 120] [-Console series-s|series-x] [-More @{VICTORY_X='1'}] [-MaxMinutes 12] [-FsrX] [-Hooks]
# A repeatable measurement on this PC: the title starts with the settings of scripts\settings.ps1 (plus -More), the
# opening movie plays the same scene each time, and once the world is drawn (1,000 draws a frame or more) the frame
# rate is measured for -Seconds3D seconds; then the title is ended. Prints one line and adds it to
# work\boot\bench_results.csv: time to the first 3D frame, average / median / lowest fps in 3D, draws, dropped draws,
# peak private memory, lowest free RAM, and how it ended. Refuses to start unless check_blocked.ps1 says BLOQUE.
param(
    [Parameter(Mandatory)][string]$Label,
    [int]$Seconds3D = 120,
    [string]$Console = 'series-s',
    [hashtable]$More = @{},
    [int]$MaxMinutes = 12,
    [switch]$FsrX,
    [switch]$Hooks,
    [switch]$SkipList,
    [ValidateSet('Normal', 'AboveNormal', 'High')][string]$Priority = 'Normal',
    [string]$Exe = '',
    [string]$GameDir = '',
    [string]$Victory = '',
    [string]$Work = '')
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
. (Join-Path $here 'paths.ps1')
$paths = Resolve-HalyardPaths -Exe $Exe -GameDir $GameDir -Victory $Victory -Work $Work
if (-not $paths) { exit 2 }
$Exe = $paths.Exe; $GameDir = $paths.GameDir; $Victory = $paths.Victory; $Work = $paths.Work
& (Join-Path $here 'check_blocked.ps1') $Victory | Out-Null
if ($LASTEXITCODE -ne 0) { "NOT RUN: $Victory is not blocked in both directions."; exit 3 }
. (Join-Path $here 'settings.ps1')
# A pressed by itself for the first 130 s (every 4 s, without the focus): the profile screen sometimes asks for it,
# and the world comes after that.
if (-not $More.ContainsKey('VICTORY_AUTO_A')) { $More['VICTORY_AUTO_A'] = '130' }
Set-HalyardSettings -GameDir $GameDir -Work $Work -FsrX:$FsrX -Hooks:$Hooks -SkipList:$SkipList -More $More
$logs = Join-Path $Work 'boot'
$stamp = Get-Date -Format 'MMdd_HHmmss'
$err = Join-Path $logs "bench_${Label}_${stamp}_stderr.log"
$p = Start-Process -FilePath $Victory -ArgumentList @('run', '--console', $Console, $Exe, '--execute') -WorkingDirectory $Work `
    -RedirectStandardError $err -RedirectStandardOutput (Join-Path $logs "bench_${Label}_${stamp}_stdout.log") -PassThru -NoNewWindow
if ($Priority -ne 'Normal') { try { $p.PriorityClass = $Priority } catch { "priority not set: $_" } }
$started = Get-Date
$peak = [long]0; $minFree = [double]::MaxValue; $t3d = $null; $end = 'time limit'
$shots = New-Object System.Collections.Generic.HashSet[int]
$rx = 'host: ([0-9.]+) fps, ([0-9.]+) ms/frame.*?, ([0-9]+) draws/frame, dropped ([0-9]+)'
# The log's lines carry colour codes: taken out before reading them.
$ansi = [string][char]27 + '\[[0-9;]*m'
while ($true) {
    Start-Sleep 2
    $p.Refresh()
    if ($p.HasExited) { $end = 'exited'; break }
    $peak = [math]::Max([long]$peak, [long]$p.PrivateMemorySize64)
    $free = (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory * 1KB
    $minFree = [math]::Min($minFree, $free)
    if (-not $t3d) {
        $tail = Get-Content -LiteralPath $err -Tail 300 -ErrorAction SilentlyContinue | ForEach-Object { $_ -replace $ansi, '' }
        $last = $tail | Select-String -Pattern $rx | Select-Object -Last 1
        if ($last -and [int]$last.Matches[0].Groups[3].Value -ge 1000) { $t3d = Get-Date }
    } else {
        # Two captures at the same moments of the scene in every run, to compare pictures.
        $in = ((Get-Date) - $t3d).TotalSeconds
        foreach ($at in 45, 90) {
            if ($in -ge $at -and -not $shots.Contains($at)) {
                [void]$shots.Add($at)
                & (Join-Path $here 'capture_window.ps1') -GamePid $p.Id -Out (Join-Path $Work "frames\bench\${Label}_${stamp}_${at}s.png") | Out-Null
            }
        }
        if ($in -ge $Seconds3D) { $end = 'measured'; break }
    }
    if (((Get-Date) - $started).TotalMinutes -ge $MaxMinutes) { break }
}
if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue; Start-Sleep 3 }
# The frame lines, with the log's own clock.
$clean = Get-Content -LiteralPath $err | ForEach-Object { $_ -replace $ansi, '' }
$lines = $clean | Select-String -Pattern "^([0-9-]+T[0-9:.]+)Z.*$rx" | ForEach-Object {
    $g = $_.Matches[0].Groups
    [pscustomobject]@{ At = [datetime]$g[1].Value; Fps = [double]$g[2].Value; Draws = [int]$g[4].Value; Dropped = [int]$g[5].Value }
}
$first = ($lines | Select-Object -First 1).At
$world = $lines | Where-Object { $_.Draws -ge 1000 } | Select-Object -First 1
$toWorld = if ($world -and $first) { [int]($world.At - $first).TotalSeconds } else { -1 }
$in3d = if ($world) { $lines | Where-Object { $_.At -ge $world.At -and $_.At -le $world.At.AddSeconds($Seconds3D) } } else { @() }
$fps = @($in3d | ForEach-Object { $_.Fps } | Sort-Object)
$avg = if ($fps.Count) { ($fps | Measure-Object -Average).Average } else { 0 }
$med = if ($fps.Count) { $fps[[int]($fps.Count / 2)] } else { 0 }
$low = if ($fps.Count) { $fps[0] } else { 0 }
# (29/11) The drops: the frame rate 10 % of the samples are under, the share of samples under 15 fps, and the
# average of the first 30 s in 3D (the world still loading around the player).
$p10 = if ($fps.Count) { $fps[[int][math]::Floor($fps.Count / 10)] } else { 0 }
$under15 = if ($fps.Count) { [math]::Round(100 * @($fps | Where-Object { $_ -lt 15 }).Count / $fps.Count) } else { 0 }
$first30 = @($in3d | Where-Object { $_.At -le $world.At.AddSeconds(30) } | ForEach-Object { $_.Fps })
$load30 = if ($first30.Count) { [math]::Round(($first30 | Measure-Object -Average).Average, 1) } else { 0 }
$draws = if ($in3d.Count) { [int](($in3d | Measure-Object Draws -Average).Average) } else { 0 }
$dropped = if ($in3d.Count) { [int](($in3d | Measure-Object Dropped -Average).Average) } else { 0 }
$fail = $clean | Select-String -Pattern 'host GPU failure|unhandled exception|E_OUTOFMEMORY|0x8007000E' | Select-Object -First 1
if ($fail -and $end -ne 'measured') { $end = 'crash' }
$row = [pscustomobject]@{
    Label = $Label; Stamp = $stamp; ToWorld_s = $toWorld; Avg = [math]::Round($avg, 1); Median = $med; Lowest = $low
    Draws = $draws; Dropped = $dropped; PeakPrivate_GB = [math]::Round($peak / 1GB, 1)
    MinFreeRAM_GB = [math]::Round($minFree / 1GB, 1); End = $end; Settings = ((@("v26 console=$Console fsrx=$FsrX hooks=$Hooks skiplist=$SkipList") + @($More.GetEnumerator() | ForEach-Object { "$($_.Key)=$($_.Value)" })) -join ' ')
}
$csv = Join-Path $logs 'bench_results.csv'
$row | Export-Csv -LiteralPath $csv -Append -NoTypeInformation -Encoding utf8
# The drops in a file of their own (the columns of bench_results.csv stay as they were).
[pscustomobject]@{ Label = $Label; Stamp = $stamp; Avg = $row.Avg; Median = $med; P10 = $p10; Under15_pct = $under15; Load30 = $load30; End = $end } |
    Export-Csv -LiteralPath (Join-Path $logs 'bench_drops.csv') -Append -NoTypeInformation -Encoding utf8
"{0}: monde 3D apres {1} s | {2} i/s en moyenne (mediane {3}, mini {4}, 10 % sous {10}, {11} % du temps sous 15, 30 premieres s {12}) | {5} objets, {6} perdus | memoire max {7} Go, RAM libre mini {8} Go | {9}" -f `
    $Label, $toWorld, $row.Avg, $med, $low, $draws, $dropped, $row.PeakPrivate_GB, $row.MinFreeRAM_GB, $end, $p10, $under15, $load30
if ($fail) { "  " + $fail.Line.Substring(0, [math]::Min(220, $fail.Line.Length)) }
