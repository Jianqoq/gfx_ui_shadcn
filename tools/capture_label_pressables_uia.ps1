param(
    [Parameter(Mandatory = $true)][string]$Executable,
    [Parameter(Mandatory = $true)][string]$Output
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

$root = Split-Path -Parent $PSScriptRoot
$reference = Join-Path $root 'tests/fixtures/label-pressables-browser.json'
$oracle = Get-Content -LiteralPath $reference -Raw | ConvertFrom-Json
$exe = (Resolve-Path -LiteralPath $Executable).Path
$element = [System.Windows.Automation.AutomationElement]
$scope = [System.Windows.Automation.TreeScope]::Descendants

$reports = foreach ($profile in $oracle.reports) {
    $expected = @($profile.phases | Where-Object { !$_.direct })
    $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
    $start.WorkingDirectory = $root
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.Environment.Remove('SHADCN_CAPTURE') | Out-Null
    $start.Environment['SHADCN_STYLE'] = $profile.style
    $start.Environment['SHADCN_MODE'] = $profile.mode
    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $observed = [ordered]@{}
        $deadline = [DateTime]::UtcNow.AddSeconds(10)
        do {
            $process.Refresh()
            if ($process.HasExited) { throw 'The example exited before UIA discovery' }
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $window = $element::FromHandle($process.MainWindowHandle)
                if ($window.Current.ProcessId -ne $process.Id) { throw 'Unexpected window owner' }
                foreach ($case in $expected) {
                    $condition = [System.Windows.Automation.PropertyCondition]::new(
                        $element::AutomationIdProperty, $case.id
                    )
                    $owner = $window.FindFirst($scope, $condition)
                    if ($owner -and $owner.Current.ProcessId -eq $process.Id) {
                        $observed[$case.id] = [ordered]@{
                            id = $case.id
                            native_name = $owner.Current.Name
                            browser_name = $case.name
                        }
                    }
                }
                if (@($observed.Values | Where-Object { $_.native_name -ceq $_.browser_name }).Count -eq $expected.Count) {
                    break
                }
            }
            Start-Sleep -Milliseconds 50
        } while ([DateTime]::UtcNow -lt $deadline)
        foreach ($case in $expected) {
            $name = $observed[$case.id].native_name
            if ($name -cne $case.name) {
                throw "$($profile.style)/$($profile.mode)/$($case.id) UIA name '$name', expected '$($case.name)'"
            }
        }
        [ordered]@{ style = $profile.style; mode = $profile.mode; controls = @($observed.Values) }
    } finally {
        if (!$process.HasExited) {
            $null = $process.CloseMainWindow()
            if (!$process.WaitForExit(2500)) {
                $process.Kill()
                $process.WaitForExit()
            }
        }
        $process.Dispose()
    }
}

$receipt = [ordered]@{
    executable_sha256 = (Get-FileHash -LiteralPath $exe).Hash.ToLowerInvariant()
    browser_reference_sha256 = (Get-FileHash -LiteralPath $reference).Hash.ToLowerInvariant()
    profiles = @($reports)
}
$json = $receipt | ConvertTo-Json -Depth 6
[IO.File]::WriteAllText($Output, "$json`n")
"Verified $((@($reports | ForEach-Object { $_.controls })).Count) native button names through Windows UI Automation."
