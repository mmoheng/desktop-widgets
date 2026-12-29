# Starts the built app on a real Windows desktop and checks where the clock sits.
param([Parameter(Mandatory)][string]$Exe, [string]$OutDir = "smoke")
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force $OutDir | Out-Null

Add-Type @"
using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class Win {
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string c, string t);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetTopWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetWindow(IntPtr h, uint c);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] static extern void keybd_event(byte k, byte s, uint f, UIntPtr e);
  public static void WinD() { keybd_event(0x5B,0,0,UIntPtr.Zero); keybd_event(0x44,0,0,UIntPtr.Zero); keybd_event(0x44,0,2,UIntPtr.Zero); keybd_event(0x5B,0,2,UIntPtr.Zero); }
  public static void Focus(IntPtr h) { keybd_event(0x87,0,0,UIntPtr.Zero); keybd_event(0x87,0,2,UIntPtr.Zero); SetForegroundWindow(h); }
  [DllImport("user32.dll", EntryPoint="GetWindowLongPtrW")] public static extern IntPtr GetWindowLongPtr(IntPtr h, int i);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  public static string ClassOf(IntPtr h) { var s = new StringBuilder(256); GetClassName(h, s, 256); return s.ToString(); }
  public static List<IntPtr> Stack() { var l = new List<IntPtr>(); for (var h = GetTopWindow(IntPtr.Zero); h != IntPtr.Zero; h = GetWindow(h, 2)) if (IsWindowVisible(h)) l.Add(h); return l; }
}
"@
Add-Type -AssemblyName System.Windows.Forms, System.Drawing

function Assert($condition, $message) {
  if (-not $condition) { Save-Screen "failed"; throw "FAILED: $message" }
  Write-Host "ok: $message"
}
function Save-Screen($name) {
  try {
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $image = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    [System.Drawing.Graphics]::FromImage($image).CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
    $image.Save((Join-Path (Resolve-Path $OutDir) "$name.png"))
  } catch { Write-Host "Screenshot '$name' unavailable: $_" }
}

$app = Start-Process $Exe -PassThru
$note = $null
try {
  $clock = [IntPtr]::Zero
  for ($i = 0; $i -lt 40 -and $clock -eq [IntPtr]::Zero; $i++) {
    Start-Sleep -Milliseconds 500
    $clock = [Win]::FindWindow([NullString]::Value, "Desktop Widgets Clock")
  }
  Assert ($clock -ne [IntPtr]::Zero) "clock window opened"
  $waited = [System.Diagnostics.Stopwatch]::StartNew()
  while (-not [Win]::IsWindowVisible($clock) -and $waited.Elapsed.TotalSeconds -lt 60 -and -not $app.HasExited) { Start-Sleep -Milliseconds 200 }
  Write-Host ("Waited {0:n1}s to show. App exited: {1}. Extended style: 0x{2:X}" -f $waited.Elapsed.TotalSeconds, $app.HasExited, [Win]::GetWindowLongPtr($clock, -20).ToInt64())
  Assert ([Win]::IsWindowVisible($clock)) "clock is visible"
  Start-Sleep 3
  Write-Host ("Extended style after settling: 0x{0:X}" -f [Win]::GetWindowLongPtr($clock, -20).ToInt64())
  Assert (([Win]::GetWindowLongPtr($clock, -20).ToInt64() -band 0x80) -ne 0) "clock is hidden from Alt+Tab"
  Save-Screen "1-desktop"
  $shot = Join-Path $OutDir "1-desktop.png"
  if (Test-Path $shot) {
    $image = [System.Drawing.Bitmap]::FromFile((Resolve-Path $shot))
    $colors = @{}
    for ($x = $image.Width - 230; $x -lt $image.Width - 40; $x += 2) { for ($y = 40; $y -lt 150; $y += 2) { $colors[$image.GetPixel($x, $y).ToArgb()] = 1 } }
    $image.Dispose()
    Write-Host "Clock pixels: $($colors.Count) distinct colours"
    Assert ($colors.Count -gt 8) "clock text is drawn"
  }

  $note = Start-Process notepad -PassThru
  Start-Sleep 4
  $note.Refresh()
  $stack = [Win]::Stack()
  Assert ($stack.IndexOf($note.MainWindowHandle) -ge 0) "Notepad opened"
  Assert ($stack.IndexOf($note.MainWindowHandle) -lt $stack.IndexOf($clock)) "Notepad is above the clock"
  Save-Screen "2-window-open"

  $progman = [Win]::FindWindow("Progman", [NullString]::Value)
  function Get-Place($hwnd) { [Win]::Stack().IndexOf($hwnd) }
  function Test-DesktopRaised { (Get-Place $progman) -lt (Get-Place $note.MainWindowHandle) -or [Win]::IsIconic($note.MainWindowHandle) }

  # Odd rounds start in Notepad. Even rounds start with the wallpaper already focused.
  foreach ($round in 1..6) {
    $start = if ($round % 2) { $note.MainWindowHandle } else { $progman }
    [Win]::Focus($start)
    Start-Sleep 2
    $from = [Win]::ClassOf([Win]::GetForegroundWindow())
    Assert ([Win]::GetForegroundWindow() -eq $start) "round ${round}: starts with $from focused"
    Assert (-not (Test-DesktopRaised)) "round ${round}: Notepad is open"
    Assert ((Get-Place $note.MainWindowHandle) -lt (Get-Place $clock)) "round ${round}: clock is behind Notepad"

    [Win]::WinD()
    Start-Sleep 2
    if ($round -eq 1) { Save-Screen "3-show-desktop" }
    Assert (Test-DesktopRaised) "round ${round}: Win+D showed the desktop"
    Assert ((Get-Place $clock) -ge 0 -and (Get-Place $clock) -lt (Get-Place $progman)) "round ${round}: clock stays visible after Win+D"

    [Win]::WinD()
    Start-Sleep 2
    Assert (-not (Test-DesktopRaised)) "round ${round}: Win+D brought Notepad back"
    Assert ((Get-Place $note.MainWindowHandle) -lt (Get-Place $clock)) "round ${round}: clock goes back behind Notepad"
  }
  Assert (([Win]::GetWindowLongPtr($clock, -20).ToInt64() -band 0x8) -eq 0) "clock is not always-on-top"
} finally {
  if ($note) { Stop-Process -Id $note.Id -Force -ErrorAction SilentlyContinue }
  Stop-Process -Id $app.Id -Force -ErrorAction SilentlyContinue
}
