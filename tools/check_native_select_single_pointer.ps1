param([Parameter(Mandatory = $true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms

$exe = (Resolve-Path -LiteralPath $Executable).Path
$fixture = Join-Path $PSScriptRoot '../tests/fixtures/select-pointer-browser.json'
$cases = Get-Content -LiteralPath $fixture -Raw | ConvertFrom-Json
$optional = 'SHADCN_SELECT_CANCEL', 'SHADCN_SELECT_ALIGN', 'SHADCN_SELECT_VALUE'
$variables = @('SHADCN_CAPTURE', 'SHADCN_SELECT_MODE', 'SHADCN_SELECT_CASE', 'SHADCN_STYLE', 'SHADCN_SELECT_POINTER') + $optional
$saved = @{}
foreach ($variable in $variables) { $saved[$variable] = [Environment]::GetEnvironmentVariable($variable) }
$cursor = [Windows.Forms.Cursor]::Position
$desktop = [Windows.Forms.SystemInformation]::VirtualScreen
$failures = [Collections.Generic.List[string]]::new()
try {
    # UiAutomation moves the scene pointer. Park the OS cursor outside the fixture
    # so Windows does not insert an unrelated move as the popup appears beneath it.
    [Windows.Forms.Cursor]::Position = [Drawing.Point]::new($desktop.Right - 4, $desktop.Bottom - 4)
    foreach ($variable in $optional) { Remove-Item -LiteralPath "Env:$variable" -ErrorAction SilentlyContinue }
    $env:SHADCN_CAPTURE = '1'
    $env:SHADCN_SELECT_MODE = 'light'
    $env:SHADCN_SELECT_CASE = 'selected'
    foreach ($case in $cases) {
        $env:SHADCN_STYLE = $case.style
        $env:SHADCN_SELECT_POINTER = $case.name
        $output = & $exe 2>&1
        if ($LASTEXITCODE) {
            $failures.Add("$($case.style)/$($case.name)")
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
