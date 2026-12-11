param(
  [string]$Fixture = "tests\fixtures\aspect-gates.json"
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
  Aim = 15
  School = 20
  Precision = 15
  Effect = 15
  Clarity = 15
  Truth = 20
}

foreach ($dimension in $expectedCaps.Keys) {
  if ($proof.dimensionCaps.$dimension -ne $expectedCaps[$dimension]) {
    throw "Unexpected $dimension cap in $fixturePath."
  }
}

foreach ($case in $proof.cases) {
  $total = 0
  foreach ($dimension in $expectedCaps.Keys) {
    $score = $case.scores.$dimension
    if ($null -eq $score -or $score -lt 0 -or $score -gt $expectedCaps[$dimension]) {
      throw "Case '$($case.id)' has an invalid $dimension score."
    }
    $total += $score
  }

  if ($total -ne $case.expectedTotal) {
    throw "Case '$($case.id)' expected total $($case.expectedTotal), calculated $total."
  }

  $gate = if ($case.coercionConfirmed -or $total -lt 60) { "ADVISORY" } else { "PASS" }
  if ($gate -ne $case.expectedGate) {
    throw "Case '$($case.id)' expected gate $($case.expectedGate), calculated $gate."
  }
}

Write-Output "SCENE proof passed: $($proof.cases.Count) ASPECT gate cases."
