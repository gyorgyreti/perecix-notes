# Trial on a clean Windows: Perecix Notes is installed next to a running old Post-it that starts with the computer,
# takes over the notes, then we try the notes with a real mouse and keyboard, and finally uninstall it.
# Only for disposable machines: it writes into the folder where the notes are.
param([string]$Setup, [string]$Shots)
$ErrorActionPreference = "Stop"
if ($env:GITHUB_ACTIONS -ne "true" -and -not ($env:PERECIX_GUEST -eq "1" -and (Test-Path -LiteralPath 'C:\ProgramData\perecix-disposable' -PathType Leaf))) { throw "Requires a disposable desktop" }

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @"
using System; using System.Collections.Generic; using System.Runtime.InteropServices; using System.Text;
public static class W {
  public struct RECT { public int L, T, R, B; }
  delegate bool Cb(IntPtr h, IntPtr p);
  [DllImport("user32.dll")] static extern bool EnumWindows(Cb f, IntPtr p);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern int GetWindowLong(IntPtr h, int i);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, int d, IntPtr e);
  [DllImport("user32.dll")] public static extern void keybd_event(byte k, byte s, uint f, IntPtr e);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  public static List<IntPtr> Of(uint pid) {
    var l = new List<IntPtr>();
    EnumWindows((h, p) => { uint q; GetWindowThreadProcessId(h, out q); var s = new StringBuilder(99); GetWindowText(h, s, 99);
      if (q == pid && IsWindowVisible(h) && s.ToString() == "Perecix Notes") l.Add(h); return true; }, IntPtr.Zero);
    return l;
  }
}
"@
[W]::SetProcessDPIAware() | Out-Null
New-Item -ItemType Directory -Force $Shots | Out-Null

function Fail($m) { Shot "error"; echo "::error title=Trial::$m"; exit 1 }
function Ok($m) { echo "::notice title=Trial::$m" }
function Shot($name) {
  $b = [Windows.Forms.SystemInformation]::VirtualScreen
  $img = New-Object Drawing.Bitmap $b.Width, $b.Height
  [Drawing.Graphics]::FromImage($img).CopyFromScreen($b.Location, [Drawing.Point]::Empty, $b.Size)
  $img.Save((Join-Path (Resolve-Path $Shots) "$name.png"))
}
function Until($seconds, [scriptblock]$cond) {
  $t = Get-Date
  while (((Get-Date) - $t).TotalSeconds -lt $seconds) { if (& $cond) { return $true }; Start-Sleep -Milliseconds 300 }
  return $false
}

$run = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
$data = Join-Path $env:APPDATA "Perecix Notes"
$fixture = "crates\notes-core\tests-data\post-it-13"

# --- the old program is running, and it starts with the computer ---
$oldDir = Join-Path $env:TEMP "postit"
New-Item -ItemType Directory -Force $oldDir | Out-Null
Copy-Item (Join-Path $PSScriptRoot "old-postit.py") "$oldDir\postit_server.py"  # a stand-in with the old program's API
Copy-Item "$fixture\notes*.json", "$fixture\sync*.json", "$fixture\settings.json" $oldDir
$pyw = (Get-Command pythonw.exe).Source
if (-not (Test-Path $run)) { New-Item $run | Out-Null }
Set-ItemProperty $run "PostIt" "`"$pyw`" `"$oldDir\postit_server.py`" --no-browser"
$oldProc = Start-Process $pyw -ArgumentList "`"$oldDir\postit_server.py`"", "--no-browser" -PassThru
if (-not (Until 40 { try { Invoke-RestMethod "http://127.0.0.1:8765/api/version" -TimeoutSec 2 } catch { $false } })) { Fail "the old program did not start" }
$body = [Text.Encoding]::UTF8.GetBytes('{"text":"Fresh note from the old one","color":"#b3dcff","x":420,"y":120,"rotation":0}')
Invoke-RestMethod "http://127.0.0.1:8765/api/notes" -Method Post -ContentType "application/json" -Body $body | Out-Null
Shot "1-old"

# --- install and first start ---
$p = Start-Process $Setup -ArgumentList "/S" -Wait -PassThru
if ($p.ExitCode) { Fail "the installer's exit code is $($p.ExitCode)" }
$dir = Join-Path $env:LOCALAPPDATA "Perecix Notes"
$exe = Join-Path $dir "perecix-notes.exe"
if (-not (Test-Path $exe)) { Fail "the app is not here: $exe" }
if (-not (Test-Path (Join-Path ([Environment]::GetFolderPath("Programs")) "Perecix Notes.lnk"))) { Fail "there is no shortcut in the Start menu" }
$app = Start-Process $exe -PassThru
function Windows { [W]::Of($app.Id) }
function NoteWindows { Windows | Where-Object { [W]::GetWindowLong($_, -20) -band 0x80 } }
function Notes { Get-Content "$data\notes.json" -Raw -Encoding utf8 | ConvertFrom-Json }
if (-not (Until 60 { @(NoteWindows).Count -ge 2 -and @(Windows).Count -ge 3 })) { Fail "the notes and the main window did not appear (notes: $(@(NoteWindows).Count), all: $(@(Windows).Count))" }
Start-Sleep 3
Shot "2-taken-over"
if (-not $oldProc.HasExited) { Fail "the old program is still running" }
$texts = (Notes).text
if ($texts -notcontains "helyi" -or $texts -notcontains "Fresh note from the old one") { Fail "missing notes: $($texts -join ' | ')" }
if (-not (Test-Path "$oldDir\notes.json")) { Fail "the old notes file is gone" }
$r = Get-ItemProperty $run
if ($r.PSObject.Properties["PostIt"]) { Fail "the old program still starts with the computer" }
if ($r."Perecix Notes" -notlike "*perecix-notes.exe*--autostart*") { Fail "the automatic start was not taken over: $($r.'Perecix Notes')" }
if ((Get-Content "$data\settings.json" -Raw | ConvertFrom-Json).language -ne "hu") { Fail "the app did not stay Hungarian after the move" }
Ok "the old program has stopped, the notes and the automatic start were taken over"

# --- mouse and keyboard on a note ---
function MoveTo($x, $y) { [W]::SetCursorPos($x, $y) | Out-Null; Start-Sleep -Milliseconds 40 }
function Down { [W]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 80 }
function Up { [W]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 80 }
function Rect($h) { $q = New-Object W+RECT; [W]::GetWindowRect($h, [ref]$q) | Out-Null; $q }
function Fresh { Notes | Where-Object { $_.color -eq "#b3dcff" } }

$n = Fresh
$h = NoteWindows | Where-Object { [math]::Abs((Rect $_).L - $n.x) -lt 60 -and [math]::Abs((Rect $_).T - $n.y) -lt 60 } | Select-Object -First 1
if (-not $h) { Fail "the window of the note taken over is not in its place" }
if (-not ([W]::GetWindowLong($h, -20) -band 8)) { Fail "the note is not always on top" }
$q = Rect $h
MoveTo ($q.L + 150) ($q.T + 180); Start-Sleep -Milliseconds 400
Down; foreach ($i in 1..12) { MoveTo ($q.L + 150 + $i * 10) ($q.T + 180 + $i * 8) }; Up
if (-not (Until 6 { $m = Fresh; [math]::Abs($m.x - $n.x - 120) -le 12 -and [math]::Abs($m.y - $n.y - 96) -le 12 })) { $m = Fresh; Fail "dragging did not move it well: $($n.x),$($n.y) -> $($m.x),$($m.y)" }
$q = Rect $h
MoveTo ($q.L + 160) ($q.T + 180); Start-Sleep -Milliseconds 400
Down; Up; Start-Sleep 1
if ([W]::GetForegroundWindow() -ne $h) { Fail "the note did not become the active window on a click" }
[Windows.Forms.SendKeys]::SendWait("^{END} and new text")
if (-not (Until 6 { (Fresh).text -like "*and new text*" })) { Fail "the typed text was not saved: $((Fresh).text)" }
Shot "3-editing"
[Windows.Forms.SendKeys]::SendWait("{ESC}")
$w0 = (Fresh).w
$q = Rect $h
MoveTo ($q.R - 34) ($q.B - 34); Start-Sleep -Milliseconds 400
Down; foreach ($i in 1..10) { MoveTo ($q.R - 34 + $i * 6) ($q.B - 34 + $i * 4) }; Up
if (-not (Until 6 { [math]::Abs((Fresh).w - $w0 - 60) -le 10 })) { Fail "resizing did not work: $w0 -> $((Fresh).w)" }
# The transparent strip next to the paper lets the click through.
$q = Rect $h
MoveTo ($q.L + 4) ($q.T + 4); Start-Sleep -Milliseconds 400
if (-not ([W]::GetWindowLong($h, -20) -band 0x20)) { Fail "the empty part next to the paper catches the click" }
MoveTo ($q.L + 150) ($q.T + 150); Start-Sleep -Milliseconds 400
if ([W]::GetWindowLong($h, -20) -band 0x20) { Fail "the paper can't be clicked" }
# The hotkey opens a new note, and it can be written at once.
$count = @(Notes).Count
MoveTo 700 500; Start-Sleep -Milliseconds 400
$codes = (Get-Content "$data\settings.json" -Raw | ConvertFrom-Json).hotkey_new -split "\+" | ForEach-Object {
  if ($_ -eq "win") { 0x5B } elseif ($_ -eq "shift") { 0x10 } elseif ($_ -eq "alt") { 0x12 } elseif ($_ -eq "ctrl") { 0x11 } elseif ($_ -match "^f(\d+)$") { 0x6F + $Matches[1] } else { [int][char]$_.ToUpper() }
}
foreach ($c in $codes) { [W]::keybd_event($c, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 40 }
foreach ($c in $codes) { [W]::keybd_event($c, 0, 2, [IntPtr]::Zero) }
Start-Sleep 4
[Windows.Forms.SendKeys]::SendWait("second note")
if (-not (Until 6 { @(Notes).Count -eq $count + 1 -and (Notes).text -contains "second note" })) { Fail "the new note did not open for writing ($(@(Notes).Count) notes)" }
Shot "4-new-note"
Ok "dragging, writing, resizing, a new note and clicking through are fine"

# --- update over the running app: the built-in updater starts the installer with these switches ---
$p = Start-Process $Setup -ArgumentList "/P", "/UPDATE", "/R", "/ARGS" -PassThru
if (-not $p.WaitForExit(120000)) { Fail "the update got stuck" }
if ($p.ExitCode) { Fail "the update's exit code is $($p.ExitCode)" }
if (-not (Until 30 { $script:app = Get-Process perecix-notes -ErrorAction SilentlyContinue | Select-Object -First 1; $app -and @(NoteWindows).Count -ge 3 })) { Fail "the app did not start again after the update" }
if ((Notes).text -notcontains "second note") { Fail "notes are missing after the update" }
Ok "it started again by itself after the update, the notes were kept"

# --- starting several times: the notes must always be above the other windows ---
$bad = 0
foreach ($i in 1..8) {
  $app | Stop-Process -Force
  Start-Sleep 1
  $app = Start-Process $exe -ArgumentList "--autostart" -PassThru
  if (-not (Until 30 { @(NoteWindows).Count -ge 3 })) { Fail "the notes did not appear at start $i" }
  Start-Sleep -Milliseconds 700
  $low = @(NoteWindows | Where-Object { -not ([W]::GetWindowLong($_, -20) -band 8) }).Count
  if ($low) { $bad++; echo "start ${i}: $low notes are not on top" }
}
if ($bad) { Fail "in $bad of 8 starts there was a note that was not always on top" }
Ok "every note is always on top after 8 starts too"

# --- uninstall ---
$app | Stop-Process -Force
Start-Sleep 1
Start-Process (Join-Path $dir "uninstall.exe") -ArgumentList "/S" -Wait
if (-not (Until 20 { -not (Test-Path $exe) })) { Fail "the uninstaller left the app there" }
if ((Get-ItemProperty $run).PSObject.Properties["Perecix Notes"]) { Fail "the uninstaller left the automatic start there" }
if (-not (Test-Path "$data\notes.json")) { Fail "the uninstaller deleted the notes" }
Ok "the notes were kept after the uninstall"
