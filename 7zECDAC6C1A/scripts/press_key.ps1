# usage: scripts\press_key.ps1 -GamePid <pid> [-Key Enter] [-Times 1] [-HoldMs 150] [-GapMs 800]
# Presses a key in the game's window (the keyboard stands in for the pad: Enter or Space = A, Escape = B).
# The window is brought to the front first, and NOTHING is sent unless it really is the foreground window, so a key
# never lands in another program. Prints what it did.
param(
    [Parameter(Mandatory = $true)][int]$GamePid,
    [ValidateSet('Enter', 'Space', 'Escape', 'Up', 'Down', 'Left', 'Right')][string]$Key = 'Enter',
    [int]$Times = 1,
    [int]$HoldMs = 150,
    [int]$GapMs = 800)
Add-Type -Namespace Halyard -Name Keys -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool SetForegroundWindow(System.IntPtr hWnd);
[DllImport("user32.dll")] public static extern System.IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern bool ShowWindow(System.IntPtr hWnd, int nCmdShow);
[DllImport("user32.dll")] public static extern bool IsIconic(System.IntPtr hWnd);
[DllImport("user32.dll")] public static extern void keybd_event(byte bVk, byte bScan, uint dwFlags, System.UIntPtr dwExtraInfo);
'@
$vk = @{ Enter = 0x0D; Space = 0x20; Escape = 0x1B; Up = 0x26; Down = 0x28; Left = 0x25; Right = 0x27 }[$Key]
$p = Get-Process -Id $GamePid -ErrorAction SilentlyContinue
if (-not $p -or $p.MainWindowHandle -eq [IntPtr]::Zero) { "NOT SENT: no window for pid $GamePid"; exit 2 }
$h = $p.MainWindowHandle
for ($i = 1; $i -le $Times; $i++) {
    if ([Halyard.Keys]::GetForegroundWindow() -ne $h) {
        if ([Halyard.Keys]::IsIconic($h)) { [Halyard.Keys]::ShowWindow($h, 9) | Out-Null }
        # A tap of Alt lets a background process bring a window to the front.
        [Halyard.Keys]::keybd_event(0x12, 0, 0, [UIntPtr]::Zero); [Halyard.Keys]::keybd_event(0x12, 0, 2, [UIntPtr]::Zero)
        [Halyard.Keys]::SetForegroundWindow($h) | Out-Null
        Start-Sleep -Milliseconds 300
    }
    if ([Halyard.Keys]::GetForegroundWindow() -ne $h) { "NOT SENT: the game window is not in front (press $i of $Times)"; exit 1 }
    [Halyard.Keys]::keybd_event([byte]$vk, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds $HoldMs
    [Halyard.Keys]::keybd_event([byte]$vk, 0, 2, [UIntPtr]::Zero)
    "pressed $Key ($i of $Times)"
    if ($i -lt $Times) { Start-Sleep -Milliseconds $GapMs }
}
