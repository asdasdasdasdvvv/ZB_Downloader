param([Parameter(Mandatory=$true)][string]$ToolsDir)
$ErrorActionPreference = 'Stop'
$ffmpeg = Join-Path $ToolsDir 'ffmpeg.exe'
$ffprobe = Join-Path $ToolsDir 'ffprobe.exe'
if ((Test-Path $ffmpeg) -and (Test-Path $ffprobe)) { exit 0 }
New-Item -ItemType Directory -Path $ToolsDir -Force | Out-Null
$url = 'https://www.gyan.dev/ffmpeg/builds/packages/ffmpeg-9.0.2-essentials_build.zip'
$sha = '60f467265b1e312373dbcd92200c2618a74850f98d3d078e94296bb3fa2047ba'
$zip = Join-Path $env:TEMP 'zb_ffmpeg-essentials.zip'
$extract = Join-Path $env:TEMP 'zb_ffmpeg-extract'
try {
  [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
  Invoke-WebRequest -Uri $url -OutFile $zip -UseBasicParsing
  $got = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLower()
  if ($got -ne $sha) { throw "SHA-256 mismatch" }
  if (Test-Path $extract) { Remove-Item $extract -Recurse -Force }
  Expand-Archive -LiteralPath $zip -DestinationPath $extract -Force
  $bin = Get-ChildItem $extract -Directory | ForEach-Object { Join-Path $_.FullName 'bin' } |
    Where-Object { Test-Path (Join-Path $_ 'ffmpeg.exe') } | Select-Object -First 1
  if (-not $bin) { throw "ffmpeg.exe not found in package" }
  Copy-Item (Join-Path $bin 'ffmpeg.exe') $ffmpeg -Force
  Copy-Item (Join-Path $bin 'ffprobe.exe') $ffprobe -Force
  exit 0
} catch {
  Write-Host $_.Exception.Message
  exit 1
}
