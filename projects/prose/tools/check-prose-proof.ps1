param(
  [string]$Fixture = "tests\fixtures\prose-gates.json"
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$fixturePath = if ([System.IO.Path]::IsPathRooted($Fixture)) {
  $Fixture
} else {
  Join-Path $repoRoot $Fixture
}

$proof = Get-Content -LiteralPath $fixturePath -Raw | ConvertFrom-Json
$expectedCaps = [ordered]@{
  Purpose = 15
  Reader = 15
  Organization = 25
  Style = 25
  Economy = 20
}

foreach ($dimension in $expectedCaps.Keys) {
  if ($proof.dimensionCaps.$dimension -ne $expectedCaps[$dimension]) {
    throw "Unexpected $dimension cap in $fixturePath."
  }
}

foreach ($case in $proof.cases) {
  $summaryPath = Join-Path $repoRoot $case.summary
  $summary = Get-Content -LiteralPath $summaryPath -Raw
  $total = 0.0

  foreach ($dimension in $expectedCaps.Keys) {
    $escapedDimension = [regex]::Escape($dimension)
    $scorePattern = "(?m)^\|\s*$escapedDimension\s*\|\s*([0-9]+(?:\.[0-9]+)?)\s*\|\s*([0-9]+)\s*\|\s*$"
    $scoreMatch = [regex]::Match($summary, $scorePattern)
    if (-not $scoreMatch.Success) {
      throw "Case '$($case.id)' is missing the $dimension score row."
    }

    $score = [double]$scoreMatch.Groups[1].Value
    $cap = [int]$scoreMatch.Groups[2].Value
    if ($cap -ne $expectedCaps[$dimension] -or $score -lt 0 -or $score -gt $cap) {
      throw "Case '$($case.id)' has an invalid $dimension score or cap."
    }
    $total += $score
  }

  $declaredTotalMatch = [regex]::Match(
    $summary,
    "(?m)^\|\s*\*\*Total\*\*\s*\|\s*\*\*([0-9]+(?:\.[0-9]+)?)\*\*\s*\|\s*\*\*100\*\*\s*\|\s*$"
  )
  if (-not $declaredTotalMatch.Success) {
    throw "Case '$($case.id)' is missing its declared total."
  }

  $declaredTotal = [double]$declaredTotalMatch.Groups[1].Value
  if ([math]::Abs($total - $declaredTotal) -gt 0.001 -or
      [math]::Abs($declaredTotal - [double]$case.expectedTotal) -gt 0.001) {
    throw "Case '$($case.id)' has inconsistent calculated, declared, or expected totals."
  }

  $gateMatch = [regex]::Match($summary, "(?m)^\*\*Gate:\s*(PASS|ADVISORY)")
  if (-not $gateMatch.Success) {
    throw "Case '$($case.id)' is missing its gate."
  }

  $calculatedGate = if ($declaredTotal -lt 60) { "ADVISORY" } else { "PASS" }
  if ($gateMatch.Groups[1].Value -ne $calculatedGate -or
      $calculatedGate -ne $case.expectedGate) {
    throw "Case '$($case.id)' has inconsistent declared, calculated, or expected gates."
  }
}

Write-Output "PROSE proof passed: $($proof.cases.Count) retained corpus cases."
