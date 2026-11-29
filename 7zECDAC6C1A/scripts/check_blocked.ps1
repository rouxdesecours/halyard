# check_blocked.ps1 <exe> : exit 0 only if this exact path has an ENABLED Block rule in BOTH directions (group XSRT-BLOCK).
# Read-only (no admin needed). Used before every launch of the game; a non-zero exit means: do not run.
# The rules are found from the program's application filters (about 1.5 s), not by walking every rule of the
# group and asking each for its filter (up to 2.5 min).
param([Parameter(Mandatory = $true)][string]$Exe)
$p = [System.IO.Path]::GetFullPath($Exe).ToLower()
$ok = @{ Outbound = $false; Inbound = $false }
foreach ($f in @(Get-NetFirewallApplicationFilter -Program $Exe -ErrorAction SilentlyContinue)) {
    if (-not $f.Program -or $f.Program.ToLower() -ne $p) { continue }
    foreach ($r in @($f | Get-NetFirewallRule -ErrorAction SilentlyContinue)) {
        if ($r.Group -ne 'XSRT-BLOCK' -or $r.Enabled -ne 'True' -or $r.Action -ne 'Block') { continue }
        $ok[[string]$r.Direction] = $true
    }
}
$msg = "sortant={0} entrant={1} : {2}" -f $ok.Outbound, $ok.Inbound, $Exe
if ($ok.Outbound -and $ok.Inbound) { Write-Output "BLOQUE  $msg"; exit 0 }
Write-Output "NON BLOQUE (ne pas lancer)  $msg"; exit 1
