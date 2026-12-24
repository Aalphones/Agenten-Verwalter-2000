<#
.SYNOPSIS
  Gibt beim Start einer Station Teile des Plans aus (.verwalter/stationen.json): -Part Phase die Datei der Phase und den Kopf der STATE.md, -Part Plan die Plan-README.
.EXAMPLE
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts/station-start.ps1 -PlanDir docs/planning/<plan> -Phase 2 -Part Phase
#>
param(
  [Parameter(Mandatory = $true)]
  [string]$PlanDir,
  [Parameter(Mandatory = $true)]
  [string]$Phase,
  [Parameter(Mandatory = $true)]
  [ValidateSet('Phase', 'Plan')]
  [string]$Part
)

$ErrorActionPreference = 'Stop'
$utf8 = New-Object System.Text.UTF8Encoding $false
[Console]::OutputEncoding = $utf8

$stateHeadLines = 20
$repoRoot = Split-Path -Parent $PSScriptRoot
$plan = if ([System.IO.Path]::IsPathRooted($PlanDir)) { $PlanDir } else { Join-Path $repoRoot $PlanDir }

# Der Schluessel der Phase ist frei waehlbar: "2" und "phase-2" meinen dieselbe Datei.
$Phase = $Phase -replace '^phase-', ''

function Write-PlanFile([string]$Path) {
  Write-Output "===== $Path"
  Write-Output ([System.IO.File]::ReadAllText($Path, $utf8))
}

# Kopf der STATE.md (Stand der Umsetzung), damit die Station sie nicht selbst einsammelt.
function Write-StateHead {
  $state = Join-Path $repoRoot 'STATE.md'
  if (Test-Path -LiteralPath $state) {
    Write-Output "===== $state (erste $stateHeadLines Zeilen)"
    Write-Output ((Get-Content -LiteralPath $state -TotalCount $stateHeadLines -Encoding UTF8) -join "`n")
  }
}

# Die Quelle ist nicht immer ein Plan in diesem Repo; dann startet die Station ohne diesen Block.
if (-not (Test-Path -LiteralPath $plan)) {
  if ($Part -eq 'Phase') { Write-StateHead }
  else { Write-Output "Kein Plan unter $PlanDir in diesem Repository." }
  exit 0
}

if (Test-Path -LiteralPath $plan -PathType Leaf) {
  if ($Part -eq 'Phase') { Write-StateHead }
  else { Write-PlanFile (Resolve-Path -LiteralPath $plan).Path }
  exit 0
}

$dir = (Resolve-Path -LiteralPath $plan).Path

if ($Part -eq 'Plan') {
  $readme = Join-Path $dir 'README.md'
  if (Test-Path -LiteralPath $readme) { Write-PlanFile $readme }
  exit 0
}

# Die Phasen-Datei steht vorn: eine Kuerzung trifft dann den Stand, nicht den Auftrag.
$phaseFiles = @(Get-ChildItem -LiteralPath $dir -Filter "phase-$Phase-*.md")
if ($phaseFiles.Count -eq 0) { Write-Output "Keine Datei phase-$Phase-*.md in $PlanDir." }
$phaseFiles | ForEach-Object { Write-PlanFile $_.FullName }
Write-StateHead
