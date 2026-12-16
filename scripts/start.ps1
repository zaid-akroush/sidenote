# Starts the local model and speech servers, then Sidenote. Stops the servers it started when Sidenote closes.
param(
  [string]$Engine = 'D:\hermes\engine\b13171\llama-server.exe',
  [string]$Models = "$PSScriptRoot\..\models.ini",
  [string]$Speech = "$PSScriptRoot\..\local\ggml-small-q5_1.bin",
  [string]$App    = "$PSScriptRoot\..\src-tauri\target\release\sidenote.exe",
  [switch]$ServersOnly
)
# Also serve every model in the Models folder from Settings, if one is set.
$settingsFile = "$env:APPDATA\local.sidenote.desktop\settings.json"
$dir = if (Test-Path $settingsFile) { (Get-Content $settingsFile -Raw | ConvertFrom-Json).models_dir }
$modelsDir = if ($dir) { "--models-dir `"$dir`"" } else { "" }
$whisper = (Get-ChildItem "$PSScriptRoot\..\local\whisper" -Recurse -Filter whisper-server.exe | Select-Object -First 1).FullName
$started = @()
function Test-Port($p) { [bool](Get-NetTCPConnection -LocalPort $p -State Listen -ErrorAction SilentlyContinue) }
if (-not (Test-Port 8091)) {
  $started += Start-Process $Engine -WindowStyle Hidden -PassThru -ArgumentList "--host 127.0.0.1 --port 8091 --models-preset `"$Models`" $modelsDir --models-max 1 --no-ui --offline --sleep-idle-seconds 900"
}
if (-not (Test-Port 8092)) {
  $started += Start-Process $whisper -WindowStyle Hidden -PassThru -ArgumentList "--host 127.0.0.1 --port 8092 -m `"$Speech`" -t 8 -ac 768 -l en -sns -nt --inference-path /v1/audio/transcriptions"
}
if ($ServersOnly) { $started | ForEach-Object { $_.Id }; return }
try {
  for ($i = 0; $i -lt 120; $i++) { try { Invoke-WebRequest http://127.0.0.1:8091/health -UseBasicParsing -TimeoutSec 2 | Out-Null; break } catch { Start-Sleep -Milliseconds 500 } }
  Start-Process $App -Wait
} finally { $started | Stop-Process -ErrorAction SilentlyContinue }
