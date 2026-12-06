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
$selectors = [ordered]@{
    input = 'browser_computed_name'
    other = 'browser_fragment_name'
}
$reports = foreach ($profile in $source.reports) {
    foreach ($selector in $selectors.Keys) {
        if ([string]::IsNullOrWhiteSpace($profile.($selectors[$selector]))) {
            throw "Missing browser name for $($profile.style)/$($profile.mode)/$selector"
        }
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
        $observed = [ordered]@{}
        do {
            $process.Refresh()
            if ($process.HasExited) { throw 'The Label fixture exited before UIA discovery' }
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $window = $element::FromHandle($process.MainWindowHandle)
                if ($window.Current.ProcessId -ne $process.Id) { throw 'Unexpected window owner' }
                foreach ($selector in $selectors.Keys) {
                    $condition = [System.Windows.Automation.PropertyCondition]::new(
                        $element::AutomationIdProperty, $selector
                    )
                    $inputNode = $window.FindFirst($scope, $condition)
                    if ($inputNode -and $inputNode.Current.ProcessId -eq $process.Id) {
                        $role = $inputNode.Current.ControlType.ProgrammaticName
                        if ($role -ne 'ControlType.Edit') { throw "Unexpected input role: $role" }
                        $observed[$selector] = [ordered]@{
                            native_role = $role
                            native_name = $inputNode.Current.Name
                            browser_name = $profile.($selectors[$selector])
                        }
                    }
                }
                $matching = @($observed.Values | Where-Object { $_.native_name -ceq $_.browser_name })
                if ($matching.Count -eq $selectors.Count) { break }
            }
            Start-Sleep -Milliseconds 50
        } while ([DateTime]::UtcNow -lt $deadline)
        foreach ($selector in $selectors.Keys) {
            $record = $observed[$selector]
            if (!$record -or $record.native_name -cne $record.browser_name) {
                $expected = $profile.($selectors[$selector])
                throw "UIA Name for $($profile.style)/$($profile.mode)/$($selector): '$($record.native_name)', expected '$expected'"
            }
        }
        [ordered]@{
            style = $profile.style
            mode = $profile.mode
            controls = $observed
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
