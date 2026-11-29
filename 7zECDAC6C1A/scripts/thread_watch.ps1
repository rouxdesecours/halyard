# usage: scripts\thread_watch.ps1 -Out <file.csv> [-WaitSeconds 60]
# Waits for victory.exe, then notes once a second until it ends, from outside (nothing is changed in the game):
# processor time used by the title's threads and by the layer's own (named victory-*), in cores; the busiest three
# threads; bytes the process read from files; its page faults; pages the system read back from disk; free RAM.
# Last columns: the title's busiest thread since the start (its main one) and the title's ten busiest together, looked
# at eight times a second: running, or waiting and for what (lock = a lock or WaitOnAddress, event = an object,
# sleep, pagein = a page read from disk, queue, other).
# Read beside the game's log, it says what the title does while a frame drops: computing, reading, or waiting.
# Local file only.
param([Parameter(Mandatory)][string]$Out, [int]$WaitSeconds = 60, [string]$Name = 'victory', [int]$MaxSeconds = 36000)
if (-not ('ThreadWatch' -as [type])) {
Add-Type @"
using System; using System.Collections.Generic; using System.Runtime.InteropServices; using System.Text;
public static class ThreadWatch {
  [DllImport("kernel32.dll")] static extern IntPtr OpenThread(uint access, bool inherit, uint id);
  [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
  [DllImport("kernel32.dll")] static extern bool GetThreadTimes(IntPtr h, out long c, out long e, out long k, out long u);
  [DllImport("kernel32.dll")] static extern int GetThreadDescription(IntPtr h, out IntPtr text);
  [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr p);
  [DllImport("kernel32.dll")] static extern bool GetProcessIoCounters(IntPtr h, out IO io);
  [DllImport("psapi.dll")] static extern bool GetProcessMemoryInfo(IntPtr h, out MEM m, uint size);
  [StructLayout(LayoutKind.Sequential)] public struct IO { public ulong ro, wo, oo, rb, wb, ob; }
  [StructLayout(LayoutKind.Sequential)] public struct MEM { public uint cb, faults; public UIntPtr a, ws, c, d, e, f, g, h; }
  static Dictionary<int, long> last = new Dictionary<int, long>();
  static Dictionary<int, string> names = new Dictionary<int, string>();
  // Processor time since the last look, ms: title's threads; ours; then the three busiest as "name=ms".
  public static string Look(int[] ids, double seconds) {
    double title = 0, ours = 0; int busy = 0; var top = new List<KeyValuePair<double, string>>();
    foreach (int id in ids) {
      IntPtr h = OpenThread(0x0800, false, (uint)id); // THREAD_QUERY_LIMITED_INFORMATION
      if (h == IntPtr.Zero) continue;
      long c, e, k, u;
      if (GetThreadTimes(h, out c, out e, out k, out u)) {
        long now = k + u, was; bool known = last.TryGetValue(id, out was); last[id] = now;
        string name;
        if (!names.TryGetValue(id, out name) || name == "") {
          IntPtr t; name = "";
          if (GetThreadDescription(h, out t) >= 0 && t != IntPtr.Zero) { name = Marshal.PtrToStringUni(t); LocalFree(t); }
          names[id] = name;
        }
        if (known) {
          double ms = (now - was) / 10000.0;
          if (name.StartsWith("victory")) ours += ms; else title += ms;
          if (ms > seconds * 500) busy++;
          if (ms > 20) top.Add(new KeyValuePair<double, string>(ms, (name == "" ? "tid" + id : name).Replace(",", " ").Replace(";", " ")));
        }
      }
      CloseHandle(h);
    }
    top.Sort((a, b) => b.Key.CompareTo(a.Key));
    var s = new StringBuilder();
    for (int i = 0; i < Math.Min(6, top.Count); i++) s.Append(i > 0 ? ";" : "").Append(top[i].Value).Append("=").Append((int)(top[i].Key / seconds));
    var inv = System.Globalization.CultureInfo.InvariantCulture;
    return (title / seconds / 1000).ToString("F2", inv) + "," + (ours / seconds / 1000).ToString("F2", inv) + "," + busy + "," + s;
  }
  [DllImport("ntdll.dll")] static extern int NtQuerySystemInformation(int c, byte[] b, int n, out int got);
  // Pages read back from disk since the start, and free memory in MB (SYSTEM_PERFORMANCE_INFORMATION).
  public static uint[] Sys() { var b = new byte[1024]; int got; if (NtQuerySystemInformation(2, b, b.Length, out got) < 0) return new uint[] { 0, 0 };
    return new uint[] { BitConverter.ToUInt32(b, 80), BitConverter.ToUInt32(b, 44) / 256 }; }
  [DllImport("ntdll.dll", EntryPoint = "NtQuerySystemInformation")] static extern int NtQueryPtr(int c, IntPtr b, int n, out int got);
  static IntPtr buffer = IntPtr.Zero; static int size = 1 << 21;
  static Dictionary<int, long> total = new Dictionary<int, long>();
  static int[] main = new int[7], ten = new int[7];
  static int Kind(int state, int why) {
    if (state == 2 || state == 1 || state == 3 || state == 7) return 0; // running, ready, standby, deferred ready
    if (state != 5) return 6;
    if (why == 37) return 1;                       // WrAlertByThreadId: SRW locks, WaitOnAddress, Rust's locks
    if (why == 6 || why == 13 || why == 0 || why == 7) return 2; // an object (event, semaphore, thread)
    if (why == 4 || why == 11) return 3;           // Sleep
    if (why == 2 || why == 9 || why == 1 || why == 8 || why == 18 || why == 19) return 4; // page in, free page, virtual memory
    if (why == 15) return 5;                       // a completion queue
    return 6;
  }
  // One look at the threads of process `pid`: what the busiest title thread and the ten busiest are doing.
  public static void Peek(int pid) {
    if (buffer == IntPtr.Zero) buffer = Marshal.AllocHGlobal(size);
    int got;
    while (NtQueryPtr(5, buffer, size, out got) == unchecked((int)0xC0000004)) { size *= 2; Marshal.FreeHGlobal(buffer); buffer = Marshal.AllocHGlobal(size); }
    long at = buffer.ToInt64();
    while (true) {
      int next = Marshal.ReadInt32((IntPtr)at), n = Marshal.ReadInt32((IntPtr)(at + 4));
      if (Marshal.ReadInt64((IntPtr)(at + 80)) == pid) {
        var all = new List<KeyValuePair<long, int>>();
        for (int i = 0; i < n; i++) {
          long t = at + 256 + i * 80; int tid = (int)Marshal.ReadInt64((IntPtr)(t + 48)); string name;
          if (names.TryGetValue(tid, out name) && name.StartsWith("victory")) continue;
          long cpu = Marshal.ReadInt64((IntPtr)t) + Marshal.ReadInt64((IntPtr)(t + 8));
          all.Add(new KeyValuePair<long, int>(cpu, Kind(Marshal.ReadInt32((IntPtr)(t + 68)), Marshal.ReadInt32((IntPtr)(t + 72)))));
        }
        all.Sort((a, b) => b.Key.CompareTo(a.Key));
        if (all.Count > 0) main[all[0].Value]++;
        for (int i = 0; i < Math.Min(10, all.Count); i++) ten[all[i].Value]++;
        return;
      }
      if (next == 0) return;
      at += next;
    }
  }
  static string Say(int[] c) {
    string[] what = { "run", "lock", "event", "sleep", "pagein", "queue", "other" }; int sum = 0; foreach (int v in c) sum += v;
    var s = new StringBuilder();
    for (int i = 0; i < 7; i++) { if (c[i] > 0) s.Append(s.Length > 0 ? ";" : "").Append(what[i]).Append("=").Append(100 * c[i] / Math.Max(1, sum)); c[i] = 0; }
    return s.ToString();
  }
  public static string Doing() { return Say(main) + "," + Say(ten); }
  public static ulong ReadBytes(IntPtr h) { IO io; return GetProcessIoCounters(h, out io) ? io.rb : 0; }
  public static uint Faults(IntPtr h) { MEM m; return GetProcessMemoryInfo(h, out m, (uint)Marshal.SizeOf(typeof(MEM))) ? m.faults : 0; }
}
"@
}
$limit = (Get-Date).AddSeconds($WaitSeconds)
while (-not ($p = Get-Process $Name -ErrorAction SilentlyContinue | Select-Object -First 1) -and (Get-Date) -lt $limit) { Start-Sleep -Milliseconds 500 }
if (-not $p) { exit 1 }
'utc,title_cores,layer_cores,threads_over_half,read_MB,faults,pages_in,free_MB,busiest_ms_per_s,main_thread_pct,ten_busiest_pct' | Out-File -LiteralPath $Out -Encoding ascii
$clock = [Diagnostics.Stopwatch]::StartNew()
$was = 0.0; $read = [ThreadWatch]::ReadBytes($p.Handle); $faults = [ThreadWatch]::Faults($p.Handle); $pages = $null
while (-not $p.HasExited -and $clock.Elapsed.TotalSeconds -lt $MaxSeconds) {
    try {
        for ($i = 0; $i -lt 8; $i++) { Start-Sleep -Milliseconds 105; [ThreadWatch]::Peek($p.Id) }
        $p.Refresh()
        $ids = [int[]]@($p.Threads | ForEach-Object { $_.Id })
        $now = $clock.Elapsed.TotalSeconds; $s = [math]::Max(0.1, $now - $was); $was = $now
        $look = [ThreadWatch]::Look($ids, $s).Split(',', 4)
        $r = [ThreadWatch]::ReadBytes($p.Handle); $f = [ThreadWatch]::Faults($p.Handle)
        $m = [ThreadWatch]::Sys()
        $in = if ($null -ne $pages) { [long](([long]$m[0] - [long]$pages) / $s) } else { 0 }
        $pages = $m[0]
        $line = '{0},{1},{2},{3},{4},{5},{6},{7},{8},{9}' -f (Get-Date).ToUniversalTime().ToString('HH:mm:ss'), $look[0], $look[1], $look[2],
            [long](($r - $read) / 1MB / $s), [long]([math]::Max(0, [long]$f - [long]$faults) / $s), $in, $m[1], $look[3], [ThreadWatch]::Doing()
        $read = $r; $faults = $f
        $line | Out-File -LiteralPath $Out -Append -Encoding ascii
    } catch { if ($p.HasExited) { break } }
}
