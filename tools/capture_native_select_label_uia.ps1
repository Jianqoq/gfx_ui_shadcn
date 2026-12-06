param(
    [Parameter(Mandatory = $true)][string]$Executable,
    [Parameter(Mandatory = $true)][string]$Output
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

$root = Split-Path -Parent $PSScriptRoot
$reference = Join-Path $root 'tests/fixtures/label-native-select-browser.json'
$oracle = Get-Content -LiteralPath $reference -Raw | ConvertFrom-Json
$exe = (Resolve-Path -LiteralPath $Executable).Path
$element = [System.Windows.Automation.AutomationElement]
$scope = [System.Windows.Automation.TreeScope]::Descendants
$condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, 'fruit')
$cases = @('implicit', 'disabled', 'multiple', 'authored_name')

$reports = foreach ($profile in $oracle.reports) {
    $phases = foreach ($phase in $cases) {
        $expected = $profile.phases | Where-Object phase -eq $phase
        if (!$expected.name) { throw "Missing browser name for $($profile.style)/$($profile.mode)/$phase" }
        $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
        $start.WorkingDirectory = $root
        $start.UseShellExecute = $false
        $start.CreateNoWindow = $true
        $start.Environment.Remove('SHADCN_CAPTURE') | Out-Null
        $start.Environment['SHADCN_STYLE'] = $profile.style
        $start.Environment['SHADCN_MODE'] = $profile.mode
        $start.Environment['SHADCN_LABEL_SELECT_INITIAL'] = $phase
        $process = [System.Diagnostics.Process]::Start($start)
        try {
            $deadline = [DateTime]::UtcNow.AddSeconds(10)
            $observed = $null
            do {
                $process.Refresh()
                if ($process.HasExited) { throw 'The NativeSelect example exited before discovery' }
                if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                    $window = $element::FromHandle($process.MainWindowHandle)
                    if ($window.Current.ProcessId -ne $process.Id) { throw 'Unexpected window owner' }
                    $owner = $window.FindFirst($scope, $condition)
                    if ($owner -and $owner.Current.ProcessId -eq $process.Id) {
                        $observed = [ordered]@{
                            phase = $phase
                            native_name = $owner.Current.Name
                            browser_name = $expected.name
                            native_role = $owner.Current.ControlType.ProgrammaticName
                            native_enabled = $owner.Current.IsEnabled
                        }
                        if ($observed.native_name -ceq $expected.name) { break }
                    }
                }
                Start-Sleep -Milliseconds 50
            } while ([DateTime]::UtcNow -lt $deadline)
            if (!$observed -or $observed.native_name -cne $expected.name) {
                throw "UIA Name for $($profile.style)/$($profile.mode)/$phase was '$($observed.native_name)', expected '$($expected.name)'"
            }
            $role = if ($phase -eq 'multiple') { 'ControlType.List' } else { 'ControlType.ComboBox' }
            if ($observed.native_role -ne $role -or $observed.native_enabled -ne ($phase -ne 'disabled')) {
                throw "Unexpected UIA role or enabled state for $phase"
            }
            $observed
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
    [ordered]@{ style = $profile.style; mode = $profile.mode; phases = @($phases) }
}
$receipt = [ordered]@{
    executable_sha256 = (Get-FileHash -LiteralPath $exe).Hash.ToLowerInvariant()
    browser_reference_sha256 = (Get-FileHash -LiteralPath $reference).Hash.ToLowerInvariant()
    profiles = @($reports)
}
$json = $receipt | ConvertTo-Json -Depth 6
[IO.File]::WriteAllText($Output, "$json`n")
"Verified $($reports.Count * $cases.Count) NativeSelect names through Windows UI Automation."
