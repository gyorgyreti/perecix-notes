# Próba egy tiszta Windowson: egy futó, automatikusan induló régi Post-it mellé települ a Perecix Notes, átveszi
# a cetliket, majd valódi egérrel és billentyűzettel kipróbáljuk a cetliket, végül eltávolítjuk.
param([string]$Setup, [string]$Old, [string]$Shots)
$ErrorActionPreference = "Stop"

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

function Fail($m) { Shot "hiba"; echo "::error title=Próba::$m"; exit 1 }
function Ok($m) { echo "::notice title=Próba::$m" }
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

# --- a régi program fut, és a géppel indul ---
$oldDir = Join-Path $env:TEMP "postit"
New-Item -ItemType Directory -Force $oldDir | Out-Null
Copy-Item "$Old\postit_server.py", "$Old\index.html" $oldDir
Copy-Item "$fixture\notes*.json", "$fixture\sync*.json", "$fixture\settings.json" $oldDir
$pyw = (Get-Command pythonw.exe).Source
if (-not (Test-Path $run)) { New-Item $run | Out-Null }
Set-ItemProperty $run "PostIt" "`"$pyw`" `"$oldDir\postit_server.py`" --no-browser"
$oldProc = Start-Process $pyw -ArgumentList "`"$oldDir\postit_server.py`"", "--no-browser" -PassThru
if (-not (Until 40 { try { Invoke-RestMethod "http://127.0.0.1:8765/api/version" -TimeoutSec 2 } catch { $false } })) { Fail "a régi program nem indult el" }
$body = [Text.Encoding]::UTF8.GetBytes('{"text":"Friss cetli a régiből","color":"#b3dcff","x":420,"y":120,"rotation":0}')
Invoke-RestMethod "http://127.0.0.1:8765/api/notes" -Method Post -ContentType "application/json" -Body $body | Out-Null
Shot "1-regi"

# --- telepítés és első indítás ---
$p = Start-Process $Setup -ArgumentList "/S" -Wait -PassThru
if ($p.ExitCode) { Fail "a telepítő kilépési kódja $($p.ExitCode)" }
$dir = Join-Path $env:LOCALAPPDATA "Perecix Notes"
$exe = Join-Path $dir "perecix-notes.exe"
if (-not (Test-Path $exe)) { Fail "nincs meg a program itt: $exe" }
if (-not (Test-Path (Join-Path ([Environment]::GetFolderPath("Programs")) "Perecix Notes.lnk"))) { Fail "nincs parancsikon a Start menüben" }
$app = Start-Process $exe -PassThru
function Windows { [W]::Of($app.Id) }
function NoteWindows { Windows | Where-Object { [W]::GetWindowLong($_, -20) -band 0x80 } }
function Notes { Get-Content "$data\notes.json" -Raw -Encoding utf8 | ConvertFrom-Json }
if (-not (Until 60 { @(NoteWindows).Count -ge 2 -and @(Windows).Count -ge 3 })) { Fail "nem jelentek meg a cetlik és a főablak (cetli: $(@(NoteWindows).Count), összes: $(@(Windows).Count))" }
Start-Sleep 3
Shot "2-atvett"
if (-not $oldProc.HasExited) { Fail "a régi program tovább fut" }
$texts = (Notes).text
if ($texts -notcontains "helyi" -or $texts -notcontains "Friss cetli a régiből") { Fail "hiányzó cetlik: $($texts -join ' | ')" }
if (-not (Test-Path "$oldDir\notes.json")) { Fail "eltűnt a régi cetlifájl" }
$r = Get-ItemProperty $run
if ($r.PSObject.Properties["PostIt"]) { Fail "a régi program továbbra is a géppel indul" }
if ($r."Perecix Notes" -notlike "*perecix-notes.exe*--autostart*") { Fail "az automatikus indítás nem került át: $($r.'Perecix Notes')" }
if ((Get-Content "$data\settings.json" -Raw | ConvertFrom-Json).language -ne "hu") { Fail "az átállás után nem magyar maradt a program" }
Ok "a régi program leállt, a cetlik és az automatikus indítás átkerült"

# --- egér és billentyűzet egy cetlin ---
function MoveTo($x, $y) { [W]::SetCursorPos($x, $y) | Out-Null; Start-Sleep -Milliseconds 40 }
function Down { [W]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 80 }
function Up { [W]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 80 }
function Rect($h) { $q = New-Object W+RECT; [W]::GetWindowRect($h, [ref]$q) | Out-Null; $q }
function Fresh { Notes | Where-Object { $_.color -eq "#b3dcff" } }

$n = Fresh
$h = NoteWindows | Where-Object { [math]::Abs((Rect $_).L - $n.x) -lt 60 -and [math]::Abs((Rect $_).T - $n.y) -lt 60 } | Select-Object -First 1
if (-not $h) { Fail "nincs a helyén az átvett cetli ablaka" }
if (-not ([W]::GetWindowLong($h, -20) -band 8)) { Fail "a cetli nincs mindig felül" }
$q = Rect $h
MoveTo ($q.L + 150) ($q.T + 180); Start-Sleep -Milliseconds 400
Down; foreach ($i in 1..12) { MoveTo ($q.L + 150 + $i * 10) ($q.T + 180 + $i * 8) }; Up
if (-not (Until 6 { $m = Fresh; [math]::Abs($m.x - $n.x - 120) -le 12 -and [math]::Abs($m.y - $n.y - 96) -le 12 })) { $m = Fresh; Fail "a húzás nem mozgatta el jól: $($n.x),$($n.y) -> $($m.x),$($m.y)" }
$q = Rect $h
MoveTo ($q.L + 160) ($q.T + 180); Start-Sleep -Milliseconds 400
Down; Up; Start-Sleep 1
if ([W]::GetForegroundWindow() -ne $h) { Fail "kattintásra nem a cetli lett az aktív ablak" }
[Windows.Forms.SendKeys]::SendWait("^{END} es uj szoveg")
if (-not (Until 6 { (Fresh).text -like "*es uj szoveg*" })) { Fail "a beírt szöveg nem mentődött: $((Fresh).text)" }
Shot "3-szerkesztes"
[Windows.Forms.SendKeys]::SendWait("{ESC}")
$w0 = (Fresh).w
$q = Rect $h
MoveTo ($q.R - 34) ($q.B - 34); Start-Sleep -Milliseconds 400
Down; foreach ($i in 1..10) { MoveTo ($q.R - 34 + $i * 6) ($q.B - 34 + $i * 4) }; Up
if (-not (Until 6 { [math]::Abs((Fresh).w - $w0 - 60) -le 10 })) { Fail "az átméretezés nem sikerült: $w0 -> $((Fresh).w)" }
# A papír melletti átlátszó sáv átengedi a kattintást.
$q = Rect $h
MoveTo ($q.L + 4) ($q.T + 4); Start-Sleep -Milliseconds 400
if (-not ([W]::GetWindowLong($h, -20) -band 0x20)) { Fail "a papír melletti üres rész elfogja a kattintást" }
MoveTo ($q.L + 150) ($q.T + 150); Start-Sleep -Milliseconds 400
if ([W]::GetWindowLong($h, -20) -band 0x20) { Fail "a papír nem kattintható" }
# A „+” gomb új cetlit nyit, és az rögtön írható.
$count = @(Notes).Count
MoveTo ($q.L + 46) ($q.T + 43); Start-Sleep -Milliseconds 400
Down; Up; Start-Sleep 4
[Windows.Forms.SendKeys]::SendWait("masodik cetli")
if (-not (Until 6 { @(Notes).Count -eq $count + 1 -and (Notes).text -contains "masodik cetli" })) { Fail "az új cetli nem nyílt meg írásra ($(@(Notes).Count) cetli)" }
Shot "4-uj-cetli"
Ok "húzás, írás, átméretezés, új cetli és átkattintás rendben"

# --- frissítés a futó program fölé: ezekkel a kapcsolókkal indítja a beépített frissítő a telepítőt ---
$p = Start-Process $Setup -ArgumentList "/P", "/UPDATE", "/R", "/ARGS" -PassThru
if (-not $p.WaitForExit(120000)) { Fail "a frissítés elakadt" }
if ($p.ExitCode) { Fail "a frissítés kilépési kódja $($p.ExitCode)" }
if (-not (Until 30 { $script:app = Get-Process perecix-notes -ErrorAction SilentlyContinue | Select-Object -First 1; $app -and @(NoteWindows).Count -ge 3 })) { Fail "a program nem indult újra a frissítés után" }
if ((Notes).text -notcontains "masodik cetli") { Fail "a frissítés után hiányoznak cetlik" }
Ok "frissítés után magától újraindult, a cetlik megmaradtak"

# --- többszöri indulás: a cetliknek mindig a többi ablak fölött kell lenniük ---
$bad = 0
foreach ($i in 1..8) {
  $app | Stop-Process -Force
  Start-Sleep 1
  $app = Start-Process $exe -ArgumentList "--autostart" -PassThru
  if (-not (Until 30 { @(NoteWindows).Count -ge 3 })) { Fail "a(z) $i. induláskor nem jelentek meg a cetlik" }
  Start-Sleep -Milliseconds 700
  $low = @(NoteWindows | Where-Object { -not ([W]::GetWindowLong($_, -20) -band 8) }).Count
  if ($low) { $bad++; echo "$i. indulás: $low cetli nincs felül" }
}
if ($bad) { Fail "8 indulásból $bad alkalommal volt olyan cetli, amelyik nem volt mindig felül" }
Ok "8 indulás után is minden cetli mindig felül van"

# --- eltávolítás ---
$app | Stop-Process -Force
Start-Sleep 1
Start-Process (Join-Path $dir "uninstall.exe") -ArgumentList "/S" -Wait
if (-not (Until 20 { -not (Test-Path $exe) })) { Fail "az eltávolító ott hagyta a programot" }
if ((Get-ItemProperty $run).PSObject.Properties["Perecix Notes"]) { Fail "az eltávolító ott hagyta az automatikus indítást" }
if (-not (Test-Path "$data\notes.json")) { Fail "az eltávolító törölte a cetliket" }
Ok "eltávolítás után a cetlik megmaradtak"
