# Installs devkit for the current user on Windows, in %LOCALAPPDATA%\Programs\devkit:
#
#   irm https://github.com/mijak99/devkit/releases/latest/download/install.ps1 | iex
#
# $env:DEVKIT_VERSION names a version to install instead of the latest release.
# How it works: docs/design/install.md

# One block: a script that arrived only in part does not parse, so nothing runs,
# and no names are left in the user's session. Errors are thrown, since exit
# would close the user's window.
& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    $repo = 'https://github.com/mijak99/devkit'
    $environmentKey = 'Environment'

    if ($env:OS -ne 'Windows_NT') {
        throw "This script is for Windows. For macOS and Linux, see $repo#install"
    }
    # A 32-bit PowerShell gets the real processor in the second variable.
    $processor = if ($env:PROCESSOR_ARCHITEW6432) { $env:PROCESSOR_ARCHITEW6432 } else { $env:PROCESSOR_ARCHITECTURE }
    # Windows 11 on ARM runs x86_64 programs.
    if ($processor -notin 'AMD64', 'ARM64') {
        throw "There is no devkit binary for Windows on $processor. To build it from source, see $repo#build"
    }
    $target = 'x86_64-pc-windows-msvc'
    $dir = Join-Path $env:LOCALAPPDATA 'Programs\devkit'
    $exe = Join-Path $dir 'devkit.exe'

    $wanted = "$env:DEVKIT_VERSION" -replace '^v', ''
    if (-not $wanted) {
        $from = "$repo/releases/latest/download"
    } elseif ($wanted -match '^[0-9]+\.[0-9]+\.[0-9]+$') {
        $from = "$repo/releases/download/v$wanted"
    } else {
        throw "DEVKIT_VERSION is '$wanted', not a version such as 1.2.0"
    }

    # curl.exe is part of Windows. Unlike Invoke-WebRequest in Windows
    # PowerShell, it can refuse a redirect that leaves HTTPS.
    $curl = Join-Path $env:SystemRoot 'System32\curl.exe'
    function Save-Url($url, $path) {
        & $curl -fsSL --proto '=https' -o $path $url
        $LASTEXITCODE -eq 0
    }

    $id = [guid]::NewGuid().ToString('N')
    $tmp = Join-Path ([IO.Path]::GetTempPath()) "devkit-$id"
    $staged = Join-Path $dir "devkit-new-$id.exe"
    $old = Join-Path $dir "devkit-old-$id.exe"
    New-Item -ItemType Directory $tmp | Out-Null
    try {
        $sums = Join-Path $tmp 'SHA256SUMS'
        if (-not (Save-Url "$from/SHA256SUMS" $sums)) {
            $what = if ($wanted) { $wanted } else { 'the latest release' }
            throw "Cannot get the checksums of $what. Does it have binaries? See $repo/releases. Behind a proxy, set HTTPS_PROXY."
        }
        $pattern = "^([0-9a-f]{64})  (devkit-([0-9]+\.[0-9]+\.[0-9]+)-$target)\.zip$"
        $line = Get-Content $sums | Where-Object { $_ -match $pattern } | Select-Object -First 1
        if (-not ($line -match $pattern)) {
            throw "The release has no checksum for a $target archive. See $repo/releases"
        }
        $sum, $name, $version = $Matches[1], $Matches[2], $Matches[3]

        Write-Host "Downloading devkit $version for $target"
        $zip = Join-Path $tmp "$name.zip"
        if (-not (Save-Url "$repo/releases/download/v$version/$name.zip" $zip)) {
            throw "Cannot download $name.zip"
        }
        if ((Get-FileHash $zip -Algorithm SHA256).Hash -ne $sum) {
            throw "The checksum of $name.zip does not match the published one; nothing was installed"
        }
        Expand-Archive $zip $tmp

        # Beside the target, so that the last step is a rename.
        New-Item -ItemType Directory -Force $dir | Out-Null
        Copy-Item (Join-Path $tmp "$name\devkit.exe") $staged
        $reported = & $staged --version
        if ($reported -ne "devkit $version") {
            throw "The downloaded binary reports '$reported', not devkit $version"
        }
        # Windows does not overwrite a running program, but lets it be renamed,
        # which Replace does with the old one.
        if (Test-Path $exe) { [IO.File]::Replace($staged, $exe, $old) } else { Move-Item $staged $exe }
    } finally {
        # Also reached by Ctrl+C.
        if ((Test-Path $old) -and -not (Test-Path $exe)) { Move-Item $old $exe }
        Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
        # An old binary that is still running stays until a later install.
        Remove-Item $staged, (Join-Path $dir 'devkit-old-*.exe') -Force -ErrorAction SilentlyContinue
    }
    Write-Host "Installed devkit ${version}: $exe"

    # The registry directly, to keep %VARIABLES% in the PATH as they are.
    $key = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey($environmentKey)
    try {
        $path = [string]$key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
        $entries = $path -split ';' | ForEach-Object { [Environment]::ExpandEnvironmentVariables($_).TrimEnd('\') }
        if ($entries -notcontains $dir) {
            $kind = if ($key.GetValueNames() -contains 'Path') { $key.GetValueKind('Path') } else { 'ExpandString' }
            $new = if ($path) { $path.TrimEnd(';') + ";$dir" } else { $dir }
            $key.SetValue('Path', $new, $kind)
            # Clearing a variable that does not exist tells running programs
            # that the environment changed, so new terminals see the PATH.
            [Environment]::SetEnvironmentVariable('DEVKIT_INSTALL', $null, 'User')
            Write-Host "Added $dir to your PATH. Terminals that are already open need a restart."
        }
    } finally {
        $key.Dispose()
    }
    if (($env:Path -split ';').TrimEnd('\') -notcontains $dir) { $env:Path += ";$dir" }
    $first = Get-Command devkit -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($first -and $first.Source -ne $exe) {
        Write-Host "Note: another devkit comes first on your PATH: $($first.Source)"
    }
}
