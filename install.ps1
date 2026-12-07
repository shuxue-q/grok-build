# Install grok from GitHub Releases (shuxue-q/grok-build by default).
# Windows PowerShell 5.1+ and PowerShell 7+.
param(
    [Parameter(Mandatory = $false)]
    [string]$Version = ""
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
} catch {
}

function Strip-LeadingV([string]$Value) {
    $Value = $Value.Trim()
    if ($Value.StartsWith("v") -or $Value.StartsWith("V")) {
        return $Value.Substring(1)
    }
    return $Value
}

function Test-SemVer([string]$Value) {
    return $Value -match '^\d+\.\d+\.\d+([-+][0-9A-Za-z.-]+)?$'
}

function Test-NumericIdent([string]$Ident) {
    return $Ident -match '^(0|[1-9][0-9]*)$'
}

function Compare-Ident([string]$Left, [string]$Right) {
    $leftNum = Test-NumericIdent $Left
    $rightNum = Test-NumericIdent $Right
    if ($leftNum -and $rightNum) {
        $a = [int64]$Left
        $b = [int64]$Right
        if ($a -gt $b) { return 1 }
        if ($a -lt $b) { return -1 }
        return 0
    }
    if ($leftNum -and -not $rightNum) { return -1 }
    if (-not $leftNum -and $rightNum) { return 1 }
    return [string]::Compare($Left, $Right, [System.StringComparison]::Ordinal)
}

function Split-SemVer([string]$Value) {
    $withoutBuild = $Value.Split('+')[0]
    $dash = $withoutBuild.IndexOf('-')
    $core = $withoutBuild
    $pre = ""
    if ($dash -ge 0) {
        $core = $withoutBuild.Substring(0, $dash)
        $pre = $withoutBuild.Substring($dash + 1)
    }
    $nums = $core.Split('.')
    return @{
        Major = [int64]$nums[0]
        Minor = [int64]$nums[1]
        Patch = [int64]$nums[2]
        Pre = $pre
    }
}

function Compare-SemVer([string]$Left, [string]$Right) {
    $a = Split-SemVer $Left
    $b = Split-SemVer $Right
    if ($a.Major -ne $b.Major) { if ($a.Major -gt $b.Major) { return 1 } else { return -1 } }
    if ($a.Minor -ne $b.Minor) { if ($a.Minor -gt $b.Minor) { return 1 } else { return -1 } }
    if ($a.Patch -ne $b.Patch) { if ($a.Patch -gt $b.Patch) { return 1 } else { return -1 } }
    if (-not $a.Pre -and -not $b.Pre) { return 0 }
    if (-not $a.Pre) { return 1 }
    if (-not $b.Pre) { return -1 }
    $aIds = $a.Pre.Split('.')
    $bIds = $b.Pre.Split('.')
    $n = $aIds.Length
    if ($bIds.Length -lt $n) { $n = $bIds.Length }
    for ($i = 0; $i -lt $n; $i++) {
        $cmp = Compare-Ident $aIds[$i] $bIds[$i]
        if ($cmp -ne 0) { return $cmp }
    }
    if ($aIds.Length -gt $bIds.Length) { return 1 }
    if ($aIds.Length -lt $bIds.Length) { return -1 }
    return 0
}

function Get-ExpectedHash([string]$SumsPath, [string]$Name) {
    foreach ($line in [System.IO.File]::ReadAllLines($SumsPath)) {
        $trim = $line.Trim()
        if (-not $trim -or $trim.StartsWith("#")) { continue }
        $parts = $trim -split '\s+'
        if ($parts.Length -lt 2) { continue }
        $hex = $parts[0]
        if ($hex.Length -ne 64) { continue }
        $file = $parts[1]
        if ($file.StartsWith("*")) { $file = $file.Substring(1) }
        if ($file -eq $Name) { return $hex.ToLowerInvariant() }
    }
    return $null
}

function Assert-Sha256([string]$File, [string]$Name, [string]$SumsPath) {
    $expected = Get-ExpectedHash $SumsPath $Name
    if (-not $expected) {
        throw "checksum error: SHA256SUMS does not list $Name"
    }
    $actual = (Get-FileHash -LiteralPath $File -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $expected) {
        throw "checksum error: SHA256 mismatch for ${Name}: expected $expected, got $actual"
    }
}

function Expand-GzipFile([string]$Source, [string]$Destination) {
    Add-Type -AssemblyName System.IO.Compression
    $inStream = [System.IO.File]::OpenRead($Source)
    try {
        $gzip = New-Object System.IO.Compression.GZipStream(
            $inStream,
            [System.IO.Compression.CompressionMode]::Decompress)
        try {
            $outStream = [System.IO.File]::Create($Destination)
            try {
                $gzip.CopyTo($outStream)
            } finally {
                $outStream.Dispose()
            }
        } finally {
            $gzip.Dispose()
        }
    } finally {
        $inStream.Dispose()
    }
}

function Install-GrokExe([string]$Source, [string]$Destination) {
    $destDir = Split-Path -Parent $Destination
    if (-not (Test-Path -LiteralPath $destDir)) {
        New-Item -ItemType Directory -Path $destDir -Force | Out-Null
    }
    if (Test-Path -LiteralPath $Destination) {
        try {
            Remove-Item -LiteralPath $Destination -Force -ErrorAction Stop
        } catch {
            $oldName = (Split-Path -Leaf $Destination) + ".old"
            $oldPath = Join-Path $destDir $oldName
            if (Test-Path -LiteralPath $oldPath) {
                Remove-Item -LiteralPath $oldPath -Force -ErrorAction SilentlyContinue
            }
            Rename-Item -LiteralPath $Destination -NewName $oldName -Force
        }
    }
    Copy-Item -LiteralPath $Source -Destination $Destination -Force
}

function Update-InstallerConfig([string]$Path) {
    $installerLine = 'installer = "internal"'
    $utf8 = New-Object System.Text.UTF8Encoding $false
    if (-not (Test-Path -LiteralPath $Path)) {
        [System.IO.File]::WriteAllText($Path, "[cli]`r`n$installerLine`r`n", $utf8)
        return
    }
    $raw = [System.IO.File]::ReadAllText($Path)
    $lines = $raw -split "`r?`n", -1
    $out = New-Object System.Collections.Generic.List[string]
    $inCli = $false
    $sawCli = $false
    $wrote = $false
    foreach ($line in $lines) {
        if ($line -match '^\[') {
            if ($inCli -and -not $wrote) {
                $out.Add($installerLine)
                $wrote = $true
            }
            $inCli = $line -match '^\[cli\]\s*(#.*)?$'
            if ($inCli) { $sawCli = $true }
            $out.Add($line)
            continue
        }
        if ($inCli -and $line -match '^\s*installer\s*=') {
            $out.Add($installerLine)
            $wrote = $true
            continue
        }
        $out.Add($line)
    }
    if ($inCli -and -not $wrote) { $out.Add($installerLine) }
    if (-not $sawCli) {
        if ($out.Count -gt 0 -and $out[$out.Count - 1] -ne "") { $out.Add("") }
        $out.Add("[cli]")
        $out.Add($installerLine)
    }
    $text = ($out -join "`r`n")
    if (-not $text.EndsWith("`r`n")) { $text = $text + "`r`n" }
    [System.IO.File]::WriteAllText($Path, $text, $utf8)
}

function Add-UserPathEntry([string]$Dir) {
    $normalized = $Dir.TrimEnd('\')
    $current = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (-not $current) { $current = "" }
    $present = $false
    foreach ($part in ($current -split ';')) {
        if ($part.TrimEnd('\') -ieq $normalized) { $present = $true }
    }
    if (-not $present) {
        $updated = $normalized
        if ($current) { $updated = "$current;$normalized" }
        [Environment]::SetEnvironmentVariable('Path', $updated, 'User')
        Write-Host "Added $normalized to the user Path."
    }
    $inSession = $false
    foreach ($part in ($env:Path -split ';')) {
        if ($part.TrimEnd('\') -ieq $normalized) { $inSession = $true }
    }
    if (-not $inSession) {
        if ($env:Path) { $env:Path = "$env:Path;$normalized" } else { $env:Path = $normalized }
    }
}

$Repo = "shuxue-q/grok-build"
if ($env:GROK_GITHUB_REPO) { $Repo = $env:GROK_GITHUB_REPO.Trim() }
$Channel = "stable"
if ($env:GROK_CHANNEL) { $Channel = $env:GROK_CHANNEL.Trim() }
if ($env:GROK_HOME) {
    $GrokHome = $env:GROK_HOME
} else {
    $GrokHome = Join-Path $HOME ".grok"
}
if ($env:GROK_BIN_DIR) {
    $BinDir = $env:GROK_BIN_DIR
} else {
    $BinDir = Join-Path $GrokHome "bin"
}
$DownloadDir = Join-Path $GrokHome "downloads"
$Headers = @{
    "User-Agent" = "grok-installer"
    "Accept"     = "application/vnd.github+json"
}

$scratch = Join-Path ([System.IO.Path]::GetTempPath()) ("grok-install-" + [guid]::NewGuid().ToString("n"))
New-Item -ItemType Directory -Path $scratch -Force | Out-Null

try {
    if (-not $Version -and $env:GROK_VERSION) { $Version = $env:GROK_VERSION }
    if ($Version) { $Version = Strip-LeadingV $Version }

    $procArch = $env:PROCESSOR_ARCHITECTURE
    $w6432 = $env:PROCESSOR_ARCHITEW6432
    if ($procArch -eq "ARM64" -or $w6432 -eq "ARM64") {
        Write-Host "Note: no native windows-aarch64 release asset; installing windows-x86_64."
    }

    if (-not $Version) {
        $api = "https://api.github.com/repos/$Repo/releases/latest"
        if ($Channel -eq "alpha") {
            $api = "https://api.github.com/repos/$Repo/releases?per_page=20"
        }
        try {
            $payload = Invoke-RestMethod -Uri $api -Headers $Headers
        } catch {
            throw "No releases found in $Repo"
        }
        if ($Channel -eq "alpha") {
            $best = $null
            foreach ($rel in @($payload)) {
                if ($rel.draft) { continue }
                $tag = Strip-LeadingV ([string]$rel.tag_name)
                if (-not (Test-SemVer $tag)) { continue }
                if ($null -eq $best -or (Compare-SemVer $tag $best) -gt 0) { $best = $tag }
            }
            if (-not $best) { throw "No releases found in $Repo" }
            $Version = $best
        } else {
            if ($payload.draft) { throw "latest release for $Repo is a draft" }
            $Version = Strip-LeadingV ([string]$payload.tag_name)
            if (-not $Version) { throw "No releases found in $Repo" }
            if (-not (Test-SemVer $Version)) {
                throw "invalid release tag for ${Repo}: $($payload.tag_name)"
            }
        }
    }
    if (-not (Test-SemVer $Version)) { throw "invalid version: $Version" }

    if ($env:GROK_RELEASE_BASE_URL) {
        $base = $env:GROK_RELEASE_BASE_URL.TrimEnd("/")
    } else {
        $base = "https://github.com/$Repo/releases/download/v$Version"
    }

    New-Item -ItemType Directory -Path $DownloadDir -Force | Out-Null
    New-Item -ItemType Directory -Path $BinDir -Force | Out-Null

    $gzName = "grok-$Version-windows-x86_64.exe.gz"
    $zipName = "grok-$Version-windows-x86_64.zip"
    $assetName = $gzName
    $assetFile = Join-Path $scratch $gzName
    $usedZip = $false
    Write-Host "Downloading $gzName..."
    $downloaded = $false
    try {
        Invoke-WebRequest -Uri "$base/$gzName" -OutFile $assetFile -UseBasicParsing -Headers $Headers
        $downloaded = $true
    } catch {
        $downloaded = $false
    }
    if (-not $downloaded) {
        Write-Host "  $gzName was not found; trying $zipName..."
        $assetName = $zipName
        $assetFile = Join-Path $scratch $zipName
        $usedZip = $true
        try {
            Invoke-WebRequest -Uri "$base/$zipName" -OutFile $assetFile -UseBasicParsing -Headers $Headers
        } catch {
            throw "failed to download $gzName or $zipName from $base"
        }
    }

    $sumsPath = Join-Path $scratch "SHA256SUMS"
    $haveSums = $false
    try {
        Invoke-WebRequest -Uri "$base/SHA256SUMS" -OutFile $sumsPath -UseBasicParsing -Headers $Headers
        $haveSums = $true
    } catch {
        $haveSums = $false
    }
    if ($haveSums) {
        Assert-Sha256 $assetFile $assetName $sumsPath
    } else {
        Write-Host "  SHA256SUMS not published; continuing without a checksum."
    }

    $dest = Join-Path $DownloadDir "grok-$Version-windows-x86_64.exe"
    if (-not $usedZip) {
        Expand-GzipFile $assetFile $dest
    } else {
        $extract = Join-Path $scratch "zip"
        New-Item -ItemType Directory -Path $extract -Force | Out-Null
        Expand-Archive -LiteralPath $assetFile -DestinationPath $extract -Force
        $found = Get-ChildItem -LiteralPath $extract -Recurse -File -Filter "grok.exe" | Select-Object -First 1
        if (-not $found) { throw "zip did not contain grok.exe" }
        Copy-Item -LiteralPath $found.FullName -Destination $dest -Force
    }

    & $dest --version
    if ($LASTEXITCODE -ne 0) {
        Remove-Item -LiteralPath $dest -Force -ErrorAction SilentlyContinue
        throw "downloaded grok failed the --version smoke check (exit $LASTEXITCODE)"
    }

    Install-GrokExe $dest (Join-Path $BinDir "grok.exe")
    Install-GrokExe $dest (Join-Path $BinDir "agent.exe")
    Update-InstallerConfig (Join-Path $GrokHome "config.toml")
    Add-UserPathEntry $BinDir

    Write-Host "Installed grok $Version to $BinDir\grok.exe"
} catch {
    Write-Host ("Error: " + $_.Exception.Message) -ForegroundColor Red
    exit 1
} finally {
    if ($scratch -and (Test-Path -LiteralPath $scratch)) {
        Remove-Item -LiteralPath $scratch -Recurse -Force -ErrorAction SilentlyContinue
    }
}
