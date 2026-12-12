[CmdletBinding(DefaultParameterSetName = 'Native')]
param(
    [Parameter(Mandatory = $true, ParameterSetName = 'Native')][string]$Executable,
    [Parameter(Mandatory = $true, ParameterSetName = 'Native')][string]$Output,
    [Parameter(Mandatory = $true, ParameterSetName = 'Browser')][int]$BrowserProcessId,
    [Parameter(Mandatory = $true, ParameterSetName = 'Browser')][string]$NamesJson
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

$root = Split-Path -Parent $PSScriptRoot
$element = [System.Windows.Automation.AutomationElement]
$scope = [System.Windows.Automation.TreeScope]::Descendants
$invoke = [System.Windows.Automation.InvokePattern]
$textPattern = [System.Windows.Automation.ValuePattern]
$rangePattern = [System.Windows.Automation.RangeValuePattern]

function Find-ProgressFixture($Window, [string]$Id) {
    $query = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $Id)
    $Window.FindFirst($scope, $query)
}

function Get-ProgressReading($Node) {
    $text = $null
    $range = $null
    $hasText = $Node.TryGetCurrentPattern($textPattern::Pattern, [ref]$text)
    $hasRange = $Node.TryGetCurrentPattern($rangePattern::Pattern, [ref]$range)
    [ordered]@{
        name = $Node.Current.Name
        role = $Node.Current.ControlType.ProgrammaticName
        focusable = $Node.Current.IsKeyboardFocusable
        enabled = $Node.Current.IsEnabled
        text = if ($hasText) { $text.Current.Value }
        textReadOnly = if ($hasText) { $text.Current.IsReadOnly }
        value = if ($hasRange) { $range.Current.Value }
        min = if ($hasRange) { $range.Current.Minimum }
        max = if ($hasRange) { $range.Current.Maximum }
        rangeReadOnly = if ($hasRange) { $range.Current.IsReadOnly }
        hasRange = $hasRange
        runtimeId = $Node.GetRuntimeId() -join ','
    }
}

function Find-FixtureWindow($Process) {
    $deadline = [DateTime]::UtcNow.AddSeconds(10)
    do {
        $Process.Refresh()
        if ($Process.HasExited) { throw 'Progress fixture exited before UIA discovery' }
        if ($Process.MainWindowHandle -ne [IntPtr]::Zero) {
            $window = $element::FromHandle($Process.MainWindowHandle)
            if ($window.Current.ProcessId -ne $Process.Id) { throw 'Unexpected Progress window owner' }
            return $window
        }
        Start-Sleep -Milliseconds 50
    } while ([DateTime]::UtcNow -lt $deadline)
    throw 'Progress fixture did not open a window'
}

if ($PSCmdlet.ParameterSetName -eq 'Browser') {
    $window = Find-FixtureWindow (Get-Process -Id $BrowserProcessId)
    $controlType = [System.Windows.Automation.ControlType]
    $role = [System.Windows.Automation.PropertyCondition]::new($element::ControlTypeProperty, $controlType::ProgressBar)
    $names = ConvertFrom-Json -InputObject $NamesJson
    $deadline = [DateTime]::UtcNow.AddSeconds(5)
    do {
        $nodes = @{}
        foreach ($node in $window.FindAll($scope, $role)) { $nodes[$node.Current.Name] = $node }
        $missing = @($names | Where-Object { !$nodes.ContainsKey($_) })
        if (!$missing.Count) {
            $readings = foreach ($name in $names) { Get-ProgressReading $nodes[$name] }
            [ordered]@{ controls = @($readings); availableNames = @($nodes.Keys | Sort-Object) } |
                ConvertTo-Json -Depth 4 -Compress
            return
        }
        Start-Sleep -Milliseconds 50
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Missing Chromium progress bars in UI Automation: $missing"
}

function Matches-ProgressReading($Actual, $Expected) {
    $Actual -and $Actual.name -ceq $Expected.name -and $Actual.text -ceq $Expected.valueText -and
    $Actual.role -eq 'ControlType.ProgressBar' -and !$Actual.focusable -and $Actual.enabled -and
    $Actual.textReadOnly -and $Actual.hasRange -eq ($null -ne $Expected.value) -and
    (!$Actual.hasRange -or ($Actual.value -eq $Expected.value -and
        $Actual.min -eq $Expected.min -and $Actual.max -eq $Expected.max -and $Actual.rangeReadOnly))
}

$reference = Join-Path $root 'artifacts/browser-progress-accessibility.json'
$oracle = Get-Content -LiteralPath $reference -Raw | ConvertFrom-Json
$exe = (Resolve-Path -LiteralPath $Executable).Path
$count = 0
$reports = foreach ($profile in $oracle.profiles) {
    $start = [Diagnostics.ProcessStartInfo]::new($exe)
    $start.WorkingDirectory = $root
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.Environment.Remove('SHADCN_CAPTURE') | Out-Null
    $start.Environment['SHADCN_STYLE'] = $profile.style
    $start.Environment['SHADCN_MODE'] = $profile.mode
    $process = [Diagnostics.Process]::Start($start)
    try {
        $window = Find-FixtureWindow $process
        $identities = @{}
        $advancer = $null
        $phases = foreach ($phase in $profile.readings) {
            if ($advancer) { $advancer.GetCurrentPattern($invoke::Pattern).Invoke() }
            $controls = foreach ($case in $phase.controls) {
                $deadline = [DateTime]::UtcNow.AddSeconds(5)
                $actual = $null
                do {
                    $node = Find-ProgressFixture $window $case.id
                    if ($node -and $node.Current.ProcessId -eq $process.Id) {
                        $actual = Get-ProgressReading $node
                        if (Matches-ProgressReading $actual $case) { break }
                    }
                    Start-Sleep -Milliseconds 40
                } while ([DateTime]::UtcNow -lt $deadline)
                if (!(Matches-ProgressReading $actual $case)) {
                    $reading = $actual | ConvertTo-Json -Compress
                    throw "$($profile.style)/$($profile.mode)/$($phase.phase)/$($case.id) UIA got $reading, expected $($case.valueText) / $($case.value)"
                }
                if ($identities.ContainsKey($case.id) -and $identities[$case.id] -ne $actual.runtimeId) {
                    throw "Progress replaced $($case.id) while updating its value"
                }
                $identities[$case.id] = $actual.runtimeId
                $actual.id = $case.id
                $count++
                $actual
            }
            $advancer = Find-ProgressFixture $window 'advance'
            if (!$advancer) { throw 'Progress transition control missing' }
            [ordered]@{ phase = $phase.phase; controls = @($controls) }
        }
        [ordered]@{ style = $profile.style; mode = $profile.mode; readings = @($phases) }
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
$json = $receipt | ConvertTo-Json -Depth 8
[IO.File]::WriteAllText($Output, "$json`n")
"Verified $count Progress states through Windows UI Automation."
