param([Parameter(Mandatory = $true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms

$exe = (Resolve-Path -LiteralPath $Executable).Path
$fixture = Join-Path $PSScriptRoot '../tests/fixtures/select-pointer-browser.json'
$cases = Get-Content -LiteralPath $fixture -Raw | ConvertFrom-Json
$selectVariables = @(Get-ChildItem Env:SHADCN_SELECT_* | Select-Object -ExpandProperty Name)
$variables = @('SHADCN_CAPTURE', 'SHADCN_SELECT_MODE', 'SHADCN_SELECT_CASE', 'SHADCN_STYLE', 'SHADCN_SELECT_POINTER') + $selectVariables |
    Sort-Object -Unique
$saved = @{}
foreach ($variable in $variables) { $saved[$variable] = [Environment]::GetEnvironmentVariable($variable) }
$cursor = [Windows.Forms.Cursor]::Position
$desktop = [Windows.Forms.SystemInformation]::VirtualScreen
$failures = [Collections.Generic.List[string]]::new()
try {
    # UiAutomation moves the scene pointer. Park the OS cursor outside the fixture
    # so Windows does not insert an unrelated move as the popup appears beneath it.
    [Windows.Forms.Cursor]::Position = [Drawing.Point]::new($desktop.Right - 4, $desktop.Bottom - 4)
    # The examples share one executable. An inherited scenario can take precedence.
    foreach ($variable in $selectVariables) { Remove-Item -LiteralPath "Env:$variable" }
    $env:SHADCN_CAPTURE = '1'
    $env:SHADCN_SELECT_MODE = 'light'
    $env:SHADCN_SELECT_CASE = 'selected'
    foreach ($case in $cases) {
        $env:SHADCN_STYLE = $case.style
        $env:SHADCN_SELECT_POINTER = $case.name
        $output = & $exe 2>&1
        $name = "$($case.style)/$($case.name)"
        if ($LASTEXITCODE -ne 0 -or "$name matched the single-button browser case" -notin $output) {
            $failures.Add($name)
            Write-Output ($output | Select-Object -First 8)
        }
    }
} finally {
    [Windows.Forms.Cursor]::Position = $cursor
    foreach ($variable in $variables) {
        if ($null -eq $saved[$variable]) {
            Remove-Item -LiteralPath "Env:$variable" -ErrorAction SilentlyContinue
        } else {
            Set-Item -LiteralPath "Env:$variable" -Value $saved[$variable]
        }
    }
}
Write-Output "Windows single-button reference: $($cases.Count - $failures.Count)/$($cases.Count)"
if ($failures.Count) { throw "Select mouse cases failed: $($failures -join ', ')" }
