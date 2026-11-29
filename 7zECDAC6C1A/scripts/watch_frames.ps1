# usage: watch_frames.ps1 -GamePid <xsrt pid> -Dir <frames dir> [-Minutes 40] [-Every 10]
# Captures the title's window ("Americas", sgaWindowClass) of a running boot without ever blocking on it: a window that
# Windows reports as hung (its thread is busy, e.g. creating pipelines) is skipped, because PrintWindow would wait for it.
# Prints one line per capture (mean colour) or "hung". Stops the game after -Minutes. Local files only.
param([int]$GamePid, [string]$Dir, [int]$Minutes = 40, [int]$Every = 10, [string]$Class = 'sgaWindowClass')  # -Class '*': the largest visible window
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Text; using System.Runtime.InteropServices;
public static class W3 {
  delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool IsHungAppWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);
  public struct RECT { public int L, T, R, B; }
  public static IntPtr Find(uint pid, string cls) { IntPtr found = IntPtr.Zero; long best = -1;
    EnumWindows((h, l) => { uint p; GetWindowThreadProcessId(h, out p);
      if (p == pid) { var c = new StringBuilder(256); GetClassName(h, c, 256);
        if (cls != "*" && c.ToString() == cls) { found = h; return false; }
        if (cls == "*" && IsWindowVisible(h)) { RECT r; GetClientRect(h, out r); long a = (long)(r.R - r.L) * (r.B - r.T); if (a > best) { best = a; found = h; } } }
      return true; }, IntPtr.Zero); return found; }
}
"@
New-Item -ItemType Directory -Force $Dir | Out-Null
$t0 = Get-Date; $last = ''
while ($true) {
  $g = Get-Process -Id $GamePid -ErrorAction SilentlyContinue
  if (-not $g) { "{0:HH:mm:ss} game exited" -f (Get-Date); break }
  $min = ((Get-Date) - $t0).TotalMinutes
  if ($min -ge $Minutes) { Stop-Process -Id $GamePid -Force; "{0:HH:mm:ss} stopped the game after {1} min" -f (Get-Date), $Minutes; break }
  $hw = [W3]::Find([uint32]$GamePid, $Class)
  if ($hw -eq [IntPtr]::Zero -or -not [W3]::IsWindowVisible($hw)) { $s = 'no window' }
  elseif ([W3]::IsHungAppWindow($hw)) { $s = 'hung' }
  else {
    $r = New-Object W3+RECT; [void][W3]::GetClientRect($hw, [ref]$r); $wd = $r.R - $r.L; $ht = $r.B - $r.T
    if ($wd -le 0 -or $ht -le 0) { $s = 'empty client' } else {
      $bmp = New-Object System.Drawing.Bitmap $wd, $ht; $gr = [System.Drawing.Graphics]::FromImage($bmp)
      $hdc = $gr.GetHdc(); [void][W3]::PrintWindow($hw, $hdc, 3); $gr.ReleaseHdc($hdc); $gr.Dispose()
      $sum = 0.0; $k = 0; $rs = 0.0; $gs = 0.0; $bs = 0.0
      for ($y = 0; $y -lt $ht; $y += [Math]::Max(1, [int]($ht / 24))) { for ($x = 0; $x -lt $wd; $x += [Math]::Max(1, [int]($wd / 32))) {
        $c = $bmp.GetPixel($x, $y); $rs += $c.R; $gs += $c.G; $bs += $c.B; $k++ } }
      $f = '{0}\title_{1:HHmmss}.png' -f $Dir, (Get-Date); $bmp.Save($f, [System.Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose()
      $s = 'capture {0}x{1} mean RGB {2:N0},{3:N0},{4:N0} {5}' -f $wd, $ht, ($rs / $k), ($gs / $k), ($bs / $k), (Split-Path $f -Leaf)
    }
  }
  if ($s -ne $last -or $s -like 'capture*') { "{0:HH:mm:ss} {1}" -f (Get-Date), $s; $last = $s }
  Start-Sleep -Seconds $Every
}
