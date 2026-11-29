# firewall_block.ps1 <exe> [<exe> ...] : adds Windows Firewall Block rules (inbound and outbound, group XSRT-BLOCK)
# for each exact executable path. Needs an ADMINISTRATOR PowerShell. Existing rules are kept; nothing is removed.
# Block xsrt.exe (the process that runs the game) and any other program you launch from the build.
param([Parameter(Mandatory = $true, ValueFromRemainingArguments = $true)][string[]]$Exe)
$admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
    [Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $admin) { Write-Output "Run this in an administrator PowerShell."; exit 1 }
$failed = 0
foreach ($e in $Exe) {
    $p = [System.IO.Path]::GetFullPath($e)
    $existing = @(Get-NetFirewallRule -Group 'XSRT-BLOCK' -ErrorAction SilentlyContinue | Where-Object {
        $_.Action -eq 'Block' -and (($_ | Get-NetFirewallApplicationFilter).Program -ieq $p) })
    foreach ($dir in 'Outbound', 'Inbound') {
        if ($existing | Where-Object { [string]$_.Direction -eq $dir }) { Write-Output "kept     $dir $p"; continue }
        try {
            New-NetFirewallRule -DisplayName "XSRT block $dir $(Split-Path $p -Leaf)" -Group 'XSRT-BLOCK' -Direction $dir `
                -Action Block -Program $p -Profile Any -Enabled True -ErrorAction Stop | Out-Null
            Write-Output "added    $dir $p"
        } catch { Write-Output "FAILED   $dir $p : $($_.Exception.Message)"; $failed++ }
    }
}
exit [int]($failed -gt 0)
