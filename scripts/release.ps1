<#
.SYNOPSIS
  Setzt die Version in den drei Dateien, prueft, committet chore(release), taggt und pusht (docs/conventions/releases.md).
.EXAMPLE
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1 -Version 0.88.0 -DryRun
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1 -Version 0.88.0
#>
param(
  [Parameter(Mandatory = $true)]
  [ValidatePattern('^\d+\.\d+\.\d+$')]
  [string]$Version,
  # Prueft die Voraussetzungen und nennt die Aenderungen, schreibt nichts.
  [switch]$DryRun,
  [string]$LogPath = (Join-Path ([System.IO.Path]::GetTempPath()) 'verwalter-release-check.log')
)

$repoRoot = Split-Path -Parent $PSScriptRoot
$tag = "v$Version"
$lockFile = 'src-tauri/Cargo.lock'
$versionFiles = @(
  @{ Path = 'package.json'; Pattern = '(?m)^(\s*"version":\s*")[^"]+(")' },
  @{ Path = 'src-tauri/tauri.conf.json'; Pattern = '(?m)^(\s*"version":\s*")[^"]+(")' },
  @{ Path = 'src-tauri/Cargo.toml'; Pattern = '(?ms)(^\[package\].*?^version\s*=\s*")[^"]+(")' }
)
$releasePaths = @($versionFiles | ForEach-Object { $_.Path }) + $lockFile

function Stop-Release([string]$Message) {
  Write-Output "ABBRUCH: $Message"
  exit 1
}

function Undo-VersionFiles {
  # Die vier Dateien waren vor dem Lauf unveraendert (oben geprueft).
  git checkout -q -- $releasePaths
}

$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
  $env:Path = "$cargoBin;$env:Path"
}

Set-Location $repoRoot

Write-Output "[1/5] Voraussetzungen fuer $tag"
$branch = git rev-parse --abbrev-ref HEAD
if ($branch -ne 'main') { Stop-Release "Branch ist '$branch', nicht main." }
if (git diff --cached --name-only) { Stop-Release 'Im Index liegen schon gestagte Aenderungen.' }
if (git status --porcelain -- $releasePaths) { Stop-Release 'Versionsdateien oder Cargo.lock sind bereits geaendert.' }
if (git tag -l $tag) { Stop-Release "Tag $tag gibt es schon." }

$utf8 = New-Object System.Text.UTF8Encoding $false
$updates = @()
foreach ($file in $versionFiles) {
  $path = Join-Path $repoRoot $file.Path
  $text = [System.IO.File]::ReadAllText($path, $utf8)
  $regex = New-Object System.Text.RegularExpressions.Regex $file.Pattern
  if (-not $regex.IsMatch($text)) { Stop-Release "Keine Version in $($file.Path) gefunden." }
  $updates += @{ Path = $path; Name = $file.Path; Text = $regex.Replace($text, "`${1}$Version`${2}", 1) }
}

if ($DryRun) {
  $updates | ForEach-Object { Write-Output "wuerde $($_.Name) auf $Version setzen" }
  Write-Output 'DryRun: nichts geschrieben.'
  exit 0
}

Write-Output '[2/5] Version setzen und Cargo.lock nachziehen'
$updates | ForEach-Object { [System.IO.File]::WriteAllText($_.Path, $_.Text, $utf8) }
cargo check -q --manifest-path src-tauri/Cargo.toml
if ($LASTEXITCODE -ne 0) { Undo-VersionFiles; Stop-Release 'cargo check ist rot, Versionsdateien zurueckgesetzt.' }

Write-Output '[3/5] Pruefkette'
powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'check.ps1') -SkipFormat -LogPath $LogPath
if ($LASTEXITCODE -ne 0) { Undo-VersionFiles; Stop-Release 'Pruefkette ist rot, Versionsdateien zurueckgesetzt.' }

Write-Output "[4/5] Commit und Tag $tag"
git add -- $releasePaths
git commit -q -m "chore(release): $tag"
if ($LASTEXITCODE -ne 0) { Stop-Release 'Commit gescheitert.' }
git tag -a $tag -m $tag
if ($LASTEXITCODE -ne 0) { Stop-Release 'Tag gescheitert; der Release-Commit liegt lokal.' }

Write-Output '[5/5] Push'
git push --atomic origin main $tag
if ($LASTEXITCODE -ne 0) { Stop-Release "Push gescheitert; Commit und Tag $tag liegen lokal." }
$remote = (git remote get-url origin) -replace '^git@github\.com:', 'https://github.com/' -replace '\.git$', ''
Write-Output "$tag gepusht, Release-Lauf angestossen: $remote/actions"
