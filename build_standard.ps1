param(
    [string]$CargoExe = 'cargo',
    [Parameter(Mandatory = $true)][string]$InnoCompiler
)
$ErrorActionPreference = 'Stop'
$src = Split-Path -Parent $MyInvocation.MyCommand.Path
$assets = Join-Path $src 'build-assets'
$stage = Join-Path $src 'staging-lite'
New-Item -ItemType Directory -Path $assets, "$stage\tools", "$stage\licenses" -Force | Out-Null

$components = @(
    @{Name='yt-dlp.exe'; Url='https://github.com/yt-dlp/yt-dlp/releases/download/2026.11.23/yt-dlp.exe'; SHA256='622ed48023cac1daa52a3bf3a6ac38f03514de214b5f0fa069389fd0f6d17e5c'},
    @{Name='ffmpeg-release-essentials.zip'; Url='https://www.gyan.dev/ffmpeg/builds/packages/ffmpeg-9.0.2-essentials_build.zip'; SHA256='60f467265b1e312373dbcd92200c2618a74850f98d3d078e94296bb3fa2047ba'}
)
foreach ($component in $components) {
    $path = Join-Path $assets $component.Name
    if (!(Test-Path -LiteralPath $path)) { Invoke-WebRequest -Uri $component.Url -OutFile $path }
    $got = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
    if ($got -ne $component.SHA256) { throw "SHA-256 mismatch: $($component.Name)" }
}

Add-Type -AssemblyName System.IO.Compression.FileSystem
$ffmpegZip = [IO.Compression.ZipFile]::OpenRead((Join-Path $assets 'ffmpeg-release-essentials.zip'))
try {
    foreach ($entry in $ffmpegZip.Entries) {
        $name = [IO.Path]::GetFileName($entry.FullName)
        if ($name -in @('ffmpeg.exe','ffprobe.exe')) {
            # Retry: realtime AV / OneDrive can briefly lock a freshly written exe.
            $dest = Join-Path $stage "tools\$name"
            $done = $false
            for ($i = 1; $i -le 10 -and -not $done; $i++) {
                try {
                    [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $dest, $true)
                    $done = $true
                } catch {
                    if ($i -eq 10) { throw }
                    Start-Sleep -Seconds 3
                }
            }
        }
    }
} finally { $ffmpegZip.Dispose() }

Copy-Item (Join-Path $assets 'yt-dlp.exe') (Join-Path $stage 'tools\yt-dlp.exe') -Force
Copy-Item (Join-Path $src 'app.ico'), (Join-Path $src 'README.txt'), (Join-Path $src 'CHANGELOG_v12_Defender.md'), (Join-Path $src 'THIRD_PARTY_COMPONENTS.txt') -Destination $stage -Force
Copy-Item (Join-Path $src 'licenses\*') -Destination (Join-Path $stage 'licenses') -Force

Push-Location $src
try {
    # v13: Rust build. Version resources come from app.rc (build.rs).
    # v13.02: panic messages embed source paths (cargo registry under the
    # user profile, and this folder); remap them so no user name ends up in the exe.
    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
    $rustSysroot = (& rustc --print sysroot).Trim()
    $env:RUSTFLAGS = "--remap-path-prefix=$cargoHome=/cargo --remap-path-prefix=$rustSysroot=/rust --remap-path-prefix=$src=/src"
    # cmd /c: cargo writes progress to stderr, which Windows PowerShell 5.1
    # turns into a terminating error under ErrorActionPreference=Stop.
    cmd /c "`"$CargoExe`" build --release --locked 2>&1"
    if ($LASTEXITCODE -ne 0) { throw 'Failed to build application' }
    Copy-Item 'target\release\ZB_Downloader.exe', 'target\release\zbdl.exe' -Destination 'staging-lite' -Force
    & $InnoCompiler 'installer\ZB_Downloader.iss'
    if ($LASTEXITCODE -ne 0) { throw 'Failed to build installer' }
} finally { Pop-Location }
