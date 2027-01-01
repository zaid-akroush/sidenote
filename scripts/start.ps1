# Starts the local model and speech servers, then Sidenote. Stops the servers it started when Sidenote closes.
# Layout (see docs/SETUP.md): local\llama\llama-server.exe, local\whisper\...\whisper-server.exe,
# local\models\ for .gguf models and ggml-small-q5_1.bin. models.ini, if present, adds models from elsewhere.
param(
  [string]$Engine = '',
  [string]$Models = "$PSScriptRoot\..\models.ini",
  [string]$Speech = '',
  [string]$App    = '',
  [switch]$ServersOnly
)
$root = (Resolve-Path "$PSScriptRoot\..").Path
if (-not $Engine) {
  $Engine = @("$root\local\llama\llama-server.exe", (Get-Command llama-server -ErrorAction SilentlyContinue).Source) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
}
if (-not $App) {
  # release\ holds a build moved out of Cargo's folder, so an open Sidenote does not block the next build.
  $App = (Get-Item "$root\release\sidenote.exe", "$root\src-tauri\target\release\sidenote.exe" -ErrorAction SilentlyContinue | Sort-Object LastWriteTime | Select-Object -Last 1).FullName
}
if (-not $Speech) {
  # The larger model is more accurate and, on a GPU, just as fast; the small one suits CPU-only machines.
  $Speech = @("$root\local\models\ggml-large-v3-turbo-q5_0.bin", "$root\local\models\ggml-small-q5_1.bin", "$root\local\ggml-small-q5_1.bin") | Where-Object { Test-Path $_ } | Select-Object -First 1
}
$whisper = (Get-ChildItem "$root\local\whisper" -Recurse -Filter whisper-server.exe -ErrorAction SilentlyContinue | Select-Object -First 1).FullName

# Every model in the Models folder from Settings (default local\models) is served, and "Load model..." adds to it.
# models.ini, if present, adds its own. A quote in the folder could add flags, so it is refused.
$settingsFile = "$env:APPDATA\local.sidenote.desktop\settings.json"
$dir = if (Test-Path $settingsFile) { (Get-Content $settingsFile -Raw | ConvertFrom-Json).models_dir }
if (-not $dir -or $dir.Contains('"')) {
  $dir = "$root\local\models"
  New-Item -ItemType Directory -Force $dir | Out-Null  # llama-server does not start without it
}
$modelArgs = "--models-dir `"$dir`""
if (Test-Path $Models) { $modelArgs += " --models-preset `"$Models`"" }

$started = @()
function Test-Port($p) { [bool](Get-NetTCPConnection -LocalPort $p -State Listen -ErrorAction SilentlyContinue) }
# Each id is printed as soon as its server starts, so Sidenote can stop it even if it quits during startup.
if (-not (Test-Port 8091)) {
  if (-not $Engine) { [Console]::Error.WriteLine("llama-server not found: put it in local\llama or on PATH (see docs/SETUP.md)") }
  else {
    $p = Start-Process $Engine -WindowStyle Hidden -PassThru -ArgumentList "--host 127.0.0.1 --port 8091 $modelArgs --models-max 1 --no-ui --offline --sleep-idle-seconds 900"
    $started += $p; if ($ServersOnly) { $p.Id }
  }
}
if (-not (Test-Port 8092)) {
  if (-not ($whisper -and $Speech)) { [Console]::Error.WriteLine("whisper-server or ggml-small-q5_1.bin not found in local\ (see docs/SETUP.md)") }
  else {
    $p = Start-Process $whisper -WindowStyle Hidden -PassThru -ArgumentList "--host 127.0.0.1 --port 8092 -m `"$Speech`" -ac 768 -l en -sns -nt --inference-path /v1/audio/transcriptions"
    $started += $p; if ($ServersOnly) { $p.Id }
  }
}
if ($ServersOnly) { return }
if (-not $App) { $started | Stop-Process -ErrorAction SilentlyContinue; throw 'sidenote.exe not found: build it first (see docs/SETUP.md)' }
try {
  for ($i = 0; $i -lt 120; $i++) { try { Invoke-WebRequest http://127.0.0.1:8091/health -UseBasicParsing -TimeoutSec 2 | Out-Null; break } catch { Start-Sleep -Milliseconds 500 } }
  Start-Process $App -Wait
} finally { $started | Stop-Process -ErrorAction SilentlyContinue }
