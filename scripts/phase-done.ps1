<#
.SYNOPSIS
  Hakt eine Phase im Plan ab: alle offenen Checkboxen der Phasen-Datei und den Status in der Tabelle der Plan-README.
.DESCRIPTION
  Sucht in <PlanDir> die Datei phase-<Phase>-*.md und setzt jedes "- [ ]" auf "- [x]".
  Setzt in README.md in der Tabellenzeile "| <Phase> | ..." die Spalte "Status" auf -Status (Vorgabe: complete).
  Gibt danach die Phasentabelle und die Zahl noch offener Checkboxen aus (0 = nichts uebersehen).
  STATE.md bleibt Handarbeit, weil die Zeile Freitext ist.
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts/phase-done.ps1 -PlanDir docs/planning/2026-12-02_speicheranzeige -Phase 3
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts/phase-done.ps1 -PlanDir docs/planning/2026-12-02_speicheranzeige -Phase 3 -Status "in progress"
#>
param(
  [Parameter(Mandatory)][string]$PlanDir,
  [Parameter(Mandatory)][int]$Phase,
  [string]$Status = 'complete'
)

$ErrorActionPreference = 'Stop'
$utf8 = New-Object System.Text.UTF8Encoding $false
$dir = (Resolve-Path -LiteralPath $PlanDir).Path

$phaseFile = Get-ChildItem -LiteralPath $dir -Filter "phase-$Phase-*.md" | Select-Object -First 1
if (-not $phaseFile) { throw "Keine Datei phase-$Phase-*.md in $dir" }
$readme = Join-Path $dir 'README.md'
if (-not (Test-Path -LiteralPath $readme)) { throw "Keine README.md in $dir" }

# Checkboxen: Zeilenenden bleiben unveraendert, weil nur das Kreuz ersetzt wird.
$text = [System.IO.File]::ReadAllText($phaseFile.FullName, $utf8)
$boxes = [regex]::Matches($text, '(?m)^(\s*)- \[ \] ').Count
$text = [regex]::Replace($text, '(?m)^(\s*)- \[ \] ', '$1- [x] ')
[System.IO.File]::WriteAllText($phaseFile.FullName, $text, $utf8)

# Status in der Tabellenzeile der Phase. Nur Tabellen mit einer Spalte "Status" zaehlen: andere
# (etwa der Kontrakt) fuehren die Phasennummer ebenfalls vorn.
$lines = [System.IO.File]::ReadAllText($readme, $utf8) -split '(?<=\n)'
$rowHit = 0
$column = -1
$inTable = $false
$table = @()
for ($i = 0; $i -lt $lines.Count; $i++) {
  $eol = [regex]::Match($lines[$i], '\r?\n$').Value
  $body = $lines[$i].TrimEnd("`r", "`n")
  if (-not $body.StartsWith('|')) { $inTable = $false; continue }
  $cells = $body -split '(?<!\\)\|'
  if (-not $inTable) {
    $inTable = $true
    $column = [Array]::IndexOf([string[]]@($cells | ForEach-Object { $_.Trim() }), 'Status')
  }
  elseif ($column -ge 0 -and $body -match "^\|\s*$Phase\s*\|") {
    $cells[$column] = " $Status "
    $body = $cells -join '|'
    $lines[$i] = $body + $eol
    $rowHit++
  }
  if ($column -ge 0) { $table += $body }
}
if ($rowHit -ne 1) { throw "Tabellenzeile fuer Phase $Phase in README.md: $rowHit Treffer, erwartet 1 - nichts in der README geschrieben" }
[System.IO.File]::WriteAllText($readme, ($lines -join ''), $utf8)

$open = [regex]::Matches([System.IO.File]::ReadAllText($phaseFile.FullName, $utf8), '(?m)^\s*- \[ \] ').Count
Write-Output "Phase $Phase : $boxes Checkboxen abgehakt in $($phaseFile.Name), offen: $open"
$table | ForEach-Object { $_.Substring(0, [Math]::Min(120, $_.Length)) }
