# usage: scripts\capture_window.ps1 -GamePid <pid> -Out <file.png>
# One capture of the game's largest visible window (PrintWindow, without bringing it to the front); nothing if the
# window is hung (PrintWindow would wait for it). Local files only.
param([Parameter(Mandatory)][int]$GamePid, [Parameter(Mandatory)][string]$Out)
Add-Type -AssemblyName System.Drawing
if (-not ('W4' -as [type])) {
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class W4 {
  delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool IsHungAppWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);
  public struct RECT { public int L, T, R, B; }
  public static IntPtr Find(uint pid) { IntPtr found = IntPtr.Zero; long best = -1;
    EnumWindows((h, l) => { uint p; GetWindowThreadProcessId(h, out p);
      if (p == pid && IsWindowVisible(h)) { RECT r; GetClientRect(h, out r); long a = (long)(r.R - r.L) * (r.B - r.T); if (a > best) { best = a; found = h; } }
      return true; }, IntPtr.Zero); return found; }
}
"@
}
$hw = [W4]::Find([uint32]$GamePid)
if ($hw -eq [IntPtr]::Zero) { 'no window'; exit 1 }
if ([W4]::IsHungAppWindow($hw)) { 'hung'; exit 1 }
$r = New-Object W4+RECT; [void][W4]::GetClientRect($hw, [ref]$r); $wd = $r.R - $r.L; $ht = $r.B - $r.T
if ($wd -le 0 -or $ht -le 0) { 'empty client'; exit 1 }
$bmp = New-Object System.Drawing.Bitmap $wd, $ht; $gr = [System.Drawing.Graphics]::FromImage($bmp)
$hdc = $gr.GetHdc(); [void][W4]::PrintWindow($hw, $hdc, 3); $gr.ReleaseHdc($hdc); $gr.Dispose()
New-Item -ItemType Directory -Force (Split-Path -Parent $Out) | Out-Null
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose()
"captured $Out"
