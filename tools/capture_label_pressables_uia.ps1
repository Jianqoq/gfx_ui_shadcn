param(
    [Parameter(Mandatory = $true)][string]$Executable,
    [Parameter(Mandatory = $true)][string]$Output,
    [ValidateSet('pressables', 'popups', 'specialized-controls', 'sidebar')][string]$Scenario = 'pressables'
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

$root = Split-Path -Parent $PSScriptRoot
$reference = Join-Path $root "tests/fixtures/label-$Scenario-browser.json"
$oracle = Get-Content -LiteralPath $reference -Raw | ConvertFrom-Json
$exe = (Resolve-Path -LiteralPath $Executable).Path
$element = [System.Windows.Automation.AutomationElement]
$scope = [System.Windows.Automation.TreeScope]::Descendants

$reports = foreach ($profile in $oracle.reports) {
    $expected = if ($Scenario -in @('specialized-controls', 'sidebar')) {
        @($profile.names)
    } else {
        @($profile.phases | Where-Object { !$_.direct })
    }
    $groups = @(
        @{ modal = $false; controls = @($expected | Where-Object id -ne 'dialog-close') }
    )
    $inside = @($expected | Where-Object id -eq 'dialog-close')
    if ($inside.Count -gt 0) {
        $groups += @{ modal = $true; controls = $inside }
    }
    $observed = [ordered]@{}
    foreach ($group in $groups) {
        $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
        $start.WorkingDirectory = $root
        $start.UseShellExecute = $false
        $start.CreateNoWindow = $true
        $start.Environment.Remove('SHADCN_CAPTURE') | Out-Null
        $start.Environment.Remove('SHADCN_LABEL_UIA_OPEN_DIALOG') | Out-Null
        if ($group.modal) { $start.Environment['SHADCN_LABEL_UIA_OPEN_DIALOG'] = '1' }
        $start.Environment['SHADCN_STYLE'] = $profile.style
        $start.Environment['SHADCN_MODE'] = $profile.mode
        $process = [System.Diagnostics.Process]::Start($start)
        try {
            $deadline = [DateTime]::UtcNow.AddSeconds(10)
            do {
                $process.Refresh()
                if ($process.HasExited) { throw 'The example exited before UIA discovery' }
                if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                    $window = $element::FromHandle($process.MainWindowHandle)
                    if ($window.Current.ProcessId -ne $process.Id) { throw 'Unexpected window owner' }
                    foreach ($case in $group.controls) {
                        $condition = [System.Windows.Automation.PropertyCondition]::new(
                            $element::AutomationIdProperty, $case.id
                        )
                        $owner = $window.FindFirst($scope, $condition)
                        if ($owner -and $case.range) {
                            $range = [System.Windows.Automation.PropertyCondition]::new(
                                $element::ControlTypeProperty, [System.Windows.Automation.ControlType]::Slider
                            )
                            $owner = $owner.FindFirst($scope, $range)
                        }
                        if ($owner -and $owner.Current.ProcessId -eq $process.Id) {
                            $observed[$case.id] = [ordered]@{
                                id = $case.id
                                native_name = $owner.Current.Name
                                browser_name = $case.name
                            }
                        }
                    }
                    $missing = @($group.controls | Where-Object { $observed[$_.id].native_name -cne $_.name })
                    if ($missing.Count -eq 0) { break }
                }
                Start-Sleep -Milliseconds 50
            } while ([DateTime]::UtcNow -lt $deadline)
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
        foreach ($case in $group.controls) {
            $name = $observed[$case.id].native_name
            if ($name -cne $case.name) {
                throw "$($profile.style)/$($profile.mode)/$($case.id) UIA name '$name', expected '$($case.name)'"
            }
        }
    }
    [ordered]@{ style = $profile.style; mode = $profile.mode; controls = @($observed.Values) }
}

$receipt = [ordered]@{
    executable_sha256 = (Get-FileHash -LiteralPath $exe).Hash.ToLowerInvariant()
    browser_reference_sha256 = (Get-FileHash -LiteralPath $reference).Hash.ToLowerInvariant()
    profiles = @($reports)
}
$json = $receipt | ConvertTo-Json -Depth 6
[IO.File]::WriteAllText($Output, "$json`n")
"Verified $((@($reports | ForEach-Object { $_.controls })).Count) control names through Windows UI Automation."
