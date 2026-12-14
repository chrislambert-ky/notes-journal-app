param(
    [string]$OutputDirectory
)

$ErrorActionPreference = 'Stop'

$projectRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$manifest = Join-Path $projectRoot 'Cargo.toml'
$target = 'x86_64-pc-windows-msvc'
$dist = if ($OutputDirectory) { [System.IO.Path]::GetFullPath($OutputDirectory) } else { Join-Path $projectRoot 'dist' }

$noticeLocks = Get-Content -Raw -LiteralPath (Join-Path $projectRoot 'packaging\licenses\dependency-locks.json') | ConvertFrom-Json
$lockfiles = @(
    @{ Path = 'Cargo.lock'; Expected = $noticeLocks.cargo },
    @{ Path = 'web\package-lock.json'; Expected = $noticeLocks.npm }
)
foreach ($lockfile in $lockfiles) {
    $text = [System.IO.File]::ReadAllText((Join-Path $projectRoot $lockfile.Path)).Replace("`r`n", "`n")
    $sha256 = [System.Security.Cryptography.SHA256]::Create()
    try {
        $actual = [BitConverter]::ToString($sha256.ComputeHash([System.Text.Encoding]::UTF8.GetBytes($text))).Replace('-', '')
    } finally {
        $sha256.Dispose()
    }
    if (-not $lockfile.Expected -or $actual -ne $lockfile.Expected) {
        throw "Dependency notices do not match $($lockfile.Path). Update and review the notices and lockfile hashes before packaging."
    }
}

$rustSysroot = & rustc --print sysroot
if ($LASTEXITCODE -ne 0) { throw "Rust toolchain lookup failed with exit code $LASTEXITCODE." }
$rustStdNotices = Join-Path $rustSysroot 'share\doc\rust\COPYRIGHT-library.html'
if (-not (Test-Path -LiteralPath $rustStdNotices -PathType Leaf)) {
    throw 'Rust standard library notices are missing. Install the rust-docs component before packaging.'
}

$metadataJson = & cargo metadata --format-version 1 --no-deps --locked --manifest-path $manifest
if ($LASTEXITCODE -ne 0) { throw "Cargo metadata failed with exit code $LASTEXITCODE." }
$metadata = $metadataJson | ConvertFrom-Json
$storagePackage = $metadata.packages | Where-Object { $_.name -eq 'notes-journal-app' }
$tauriPackage = $metadata.packages | Where-Object { $_.name -eq 'notes-journal-tauri' }
if (-not $storagePackage -or -not $tauriPackage -or $storagePackage.version -ne $tauriPackage.version) {
    throw 'The storage and Tauri package versions must match.'
}
$version = $tauriPackage.version
$tauriConfig = Get-Content -Raw -LiteralPath (Join-Path $projectRoot 'src-tauri\tauri.conf.json') | ConvertFrom-Json
$webPackage = Get-Content -Raw -LiteralPath (Join-Path $projectRoot 'web\package.json') | ConvertFrom-Json
if ($tauriConfig.version -ne $version -or $webPackage.version -ne $version) {
    throw 'The Rust, Tauri configuration, and web package versions must match.'
}

$packages = @(@{ Name = "notes-journal-$version-windows-x64"; Binary = 'notes-journal-tauri.exe' })
foreach ($package in $packages) {
    $package.Zip = Join-Path $dist "$($package.Name).zip"
    $package.Hash = "$($package.Zip).sha256"
    if ((Test-Path -LiteralPath $package.Zip) -or (Test-Path -LiteralPath $package.Hash)) {
        throw "Output already exists for $($package.Name). Move it aside before packaging."
    }
}

Push-Location $projectRoot
try {
    & npm run tauri:build --prefix web -- --target $target -- --locked
    if ($LASTEXITCODE -ne 0) { throw "Tauri build failed with exit code $LASTEXITCODE." }
} finally {
    Pop-Location
}

New-Item -ItemType Directory -Force -Path $dist | Out-Null
$buildDir = Join-Path $metadata.target_directory "$target\release"
Add-Type -AssemblyName System.IO.Compression.FileSystem
foreach ($package in $packages) {
    $binary = Join-Path $buildDir $package.Binary
    if (-not (Test-Path -LiteralPath $binary -PathType Leaf)) {
        throw "Built executable not found: $binary"
    }
    $stage = Join-Path $dist (".portable-stage-" + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $stage | Out-Null
    try {
        Copy-Item -LiteralPath $binary -Destination (Join-Path $stage 'NotesJournal.exe')
        Copy-Item -LiteralPath (Join-Path $projectRoot 'packaging\PORTABLE-README.txt') -Destination (Join-Path $stage 'README.txt')
        New-Item -ItemType File -Path (Join-Path $stage '.notes-journal-portable') | Out-Null
        $licenses = Join-Path $stage 'licenses'
        New-Item -ItemType Directory -Path $licenses | Out-Null
        Copy-Item -LiteralPath (Join-Path $projectRoot 'assets\fonts\Roboto-OFL.txt') -Destination $licenses
        Copy-Item -LiteralPath (Join-Path $projectRoot 'assets\fonts\MaterialSymbols-LICENSE.txt') -Destination $licenses
        Copy-Item -LiteralPath (Join-Path $projectRoot 'packaging\licenses\WebView2-SDK-LICENSE.txt') -Destination $licenses
        Copy-Item -LiteralPath (Join-Path $projectRoot 'packaging\licenses\Rust-DEPENDENCY-NOTICES.txt') -Destination $licenses
        Copy-Item -LiteralPath (Join-Path $projectRoot 'packaging\licenses\Frontend-DEPENDENCY-NOTICES.txt') -Destination $licenses
        Copy-Item -LiteralPath (Join-Path $projectRoot 'packaging\licenses\Rust-STD-LICENSE-MIT.txt') -Destination $licenses
        Copy-Item -LiteralPath $rustStdNotices -Destination (Join-Path $licenses 'Rust-STD-COPYRIGHT.html')
        [System.IO.Compression.ZipFile]::CreateFromDirectory($stage, $package.Zip)
        $digest = (Get-FileHash -LiteralPath $package.Zip -Algorithm SHA256).Hash.ToLowerInvariant()
        $hashStream = [System.IO.File]::Open($package.Hash, [System.IO.FileMode]::CreateNew)
        try {
            $writer = [System.IO.StreamWriter]::new($hashStream, [System.Text.UTF8Encoding]::new($false))
            try { $writer.WriteLine("$digest  $([System.IO.Path]::GetFileName($package.Zip))") }
            finally { $writer.Dispose() }
        } finally {
            $hashStream.Dispose()
        }
        Write-Output "Created $($package.Zip) and $($package.Hash)"
    } finally {
        Remove-Item -LiteralPath $stage -Recurse -Force
    }
}
Write-Warning 'This is an unsigned preview package; Windows may display an unknown-publisher warning.'
