# Runs rustyfiles on a separate, never-shown desktop and saves a PrintWindow picture of its window.
# Nothing appears on the owner's screen; keys and mouse are not touched.
param([string]$Exe, [string]$Out, [string]$CfgDir, [string]$AppData, [int]$WaitSec = 8)
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices; using System.Text; using System.Collections.Generic;
public static class HD {
  [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)] public struct SI { public int cb; public string r; public string desk; public string title; public int x,y,w,h,cx,cy,fill,flags; public short show, r2; public IntPtr r3, i, o, e; }
  [StructLayout(LayoutKind.Sequential)] public struct PI { public IntPtr hp, ht; public int pid, tid; }
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L,T,R,B; }
  [DllImport("user32.dll", CharSet=CharSet.Unicode, SetLastError=true)] public static extern IntPtr CreateDesktop(string n, IntPtr d, IntPtr m, int f, uint a, IntPtr s);
  [DllImport("user32.dll")] public static extern bool CloseDesktop(IntPtr h);
  [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)] public static extern bool CreateProcess(string app, StringBuilder cmd, IntPtr pa, IntPtr ta, bool inh, uint flags, IntPtr env, string dir, ref SI si, out PI pi);
  public delegate bool EP(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumDesktopWindows(IntPtr d, EP f, IntPtr l);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  public static List<IntPtr> Wins(IntPtr desk, uint pid) { var r = new List<IntPtr>(); EnumDesktopWindows(desk, (h,l) => { uint p; GetWindowThreadProcessId(h, out p); if (p == pid && IsWindowVisible(h)) r.Add(h); return true; }, IntPtr.Zero); return r; }
}
"@
$name = "rf-hidden-" + [guid]::NewGuid().ToString("N").Substring(0, 8)
$desk = [HD]::CreateDesktop($name, [IntPtr]::Zero, [IntPtr]::Zero, 0, 0x10000000, [IntPtr]::Zero)
if ($desk -eq [IntPtr]::Zero) { throw "CreateDesktop failed" }
$env:RUSTYFILES_CONFIG_DIR = $CfgDir; $env:APPDATA = $AppData; $env:RUSTYFILES_MULTI_INSTANCE = "1"; $env:RUSTYFILES_NO_DOCK = "1"
$si = New-Object HD+SI; $si.cb = [Runtime.InteropServices.Marshal]::SizeOf($si); $si.desk = "WinSta0\$name"
$pi = New-Object HD+PI
if (-not [HD]::CreateProcess([NullString]::Value, (New-Object Text.StringBuilder "`"$Exe`""), [IntPtr]::Zero, [IntPtr]::Zero, $false, 0, [IntPtr]::Zero, [NullString]::Value, [ref]$si, [ref]$pi)) { $e=[Runtime.InteropServices.Marshal]::GetLastWin32Error(); [HD]::CloseDesktop($desk) | Out-Null; throw "CreateProcess failed: $e" }
Start-Sleep $WaitSec
$wins = [HD]::Wins($desk, [uint32]$pi.pid)
"pid=$($pi.pid) windows=$($wins.Count)"
$best = $null; $area = 0
foreach ($h in $wins) { $r = New-Object HD+RECT; [HD]::GetWindowRect($h, [ref]$r) | Out-Null; $a = ($r.R-$r.L)*($r.B-$r.T); if ($a -gt $area) { $area = $a; $best = $h; $br = $r } }
if ($best) {
  $bmp = New-Object System.Drawing.Bitmap ($br.R-$br.L), ($br.B-$br.T); $g = [System.Drawing.Graphics]::FromImage($bmp); $dc = $g.GetHdc()
  $ok = [HD]::PrintWindow($best, $dc, 2); $g.ReleaseHdc($dc); $bmp.Save($Out); $g.Dispose(); $bmp.Dispose(); "printed=$ok size=$($br.R-$br.L)x$($br.B-$br.T)"
}
Stop-Process -Id $pi.pid -Force -ErrorAction SilentlyContinue
Get-Process directlook -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq ($Exe -replace 'rustyfiles.exe$','directlook.exe') } | Stop-Process -Force
Start-Sleep 1; [HD]::CloseDesktop($desk) | Out-Null


