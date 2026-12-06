param(
    [Parameter(Mandatory = $true)][string]$Executable,
    [string]$Output
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

$root = Split-Path -Parent $PSScriptRoot
$reference = Join-Path $root 'tests/fixtures/label-multiple-browser.json'
$source = Get-Content -LiteralPath $reference -Raw | ConvertFrom-Json
$expectedProfiles = @('nova/light', 'nova/dark', 'vega/light', 'vega/dark')
$profiles = @($source.reports | ForEach-Object { "$($_.style)/$($_.mode)" })
if ($profiles.Count -ne $expectedProfiles.Count -or
    (Compare-Object -ReferenceObject $expectedProfiles -DifferenceObject $profiles)) {
    throw 'Incomplete browser profile matrix'
}
$exe = (Resolve-Path -LiteralPath $Executable).Path
$element = [System.Windows.Automation.AutomationElement]
$scope = [System.Windows.Automation.TreeScope]::Descendants
$id = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, 'input')
$reports = foreach ($profile in $source.reports) {
    if ([string]::IsNullOrWhiteSpace($profile.browser_computed_name)) {
        throw "Missing browser name for $($profile.style)/$($profile.mode)"
    }
    $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
    $start.WorkingDirectory = $root
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.Environment.Remove('SHADCN_CAPTURE') | Out-Null
    $start.Environment['SHADCN_STYLE'] = $profile.style
    $start.Environment['SHADCN_MODE'] = $profile.mode
    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $deadline = [DateTime]::UtcNow.AddSeconds(10)
        $seenName = $null
        do {
            $process.Refresh()
            if ($process.HasExited) { throw 'The Label fixture exited before UIA discovery' }
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $window = $element::FromHandle($process.MainWindowHandle)
                if ($window.Current.ProcessId -ne $process.Id) { throw 'Unexpected window owner' }
                $inputNode = $window.FindFirst($scope, $id)
                if ($inputNode -and $inputNode.Current.ProcessId -eq $process.Id) {
                    $seenName = $inputNode.Current.Name
                    if ($seenName -ceq $profile.browser_computed_name) {
                        $role = $inputNode.Current.ControlType.ProgrammaticName
                        if ($role -ne 'ControlType.Edit') { throw "Unexpected input role: $role" }
                        [ordered]@{
                            style = $profile.style
                            mode = $profile.mode
                            native_role = $role
                            native_name = $seenName
                            browser_name = $profile.browser_computed_name
                        }
                        break
                    }
                }
            }
            Start-Sleep -Milliseconds 50
        } while ([DateTime]::UtcNow -lt $deadline)
        if ($seenName -cne $profile.browser_computed_name) {
            throw "UIA Name for $($profile.style)/$($profile.mode): '$seenName', expected '$($profile.browser_computed_name)'"
        }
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
$json = $receipt | ConvertTo-Json -Depth 5
if ($Output) { [IO.File]::WriteAllText($Output, "$json`n") }
$json
