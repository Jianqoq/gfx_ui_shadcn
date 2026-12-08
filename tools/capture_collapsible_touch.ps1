param([Parameter(Mandatory = $true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName WindowsBase
if (!('WindowsTouch' -as [type])) {
    Add-Type -Path (Join-Path $PSScriptRoot 'windows_touch.cs')
}
[WindowsTouch]::Initialize()

$element = [System.Windows.Automation.AutomationElement]
$treeScope = [System.Windows.Automation.TreeScope]::Descendants
$expand = [System.Windows.Automation.ExpandCollapsePattern]::Pattern
$value = [System.Windows.Automation.ValuePattern]::Pattern
$cases = Get-Content -LiteralPath tests/fixtures/collapsible-touch.json -Raw | ConvertFrom-Json
$exe = (Resolve-Path -LiteralPath $Executable).Path

function Find-DisclosurePart($Window, [string]$Id) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $Id)
    $Window.FindFirst($treeScope, $condition)
}

function Invoke-DisclosureTap($Process, [int]$X, [int]$Y, [bool]$Activating = $false) {
    $owner = $element::FromPoint([Windows.Point]::new($X, $Y))
    if ($owner.Current.ProcessId -ne $Process.Id -or
        (!$Activating -and [WindowsTouch]::GetForegroundWindow() -ne $Process.MainWindowHandle)) {
        throw "Collapsible fixture does not own touch point $X $Y"
    }
    [WindowsTouch]::Tap($X, $Y)
}

function Read-DisclosureState($Window, [string]$Key, [string]$Action) {
    $trigger = Find-DisclosurePart $Window "$Key-trigger"
    $pattern = $null
    if (!$trigger -or !$trigger.TryGetCurrentPattern($expand, [ref]$pattern)) {
        throw "Missing ExpandCollapsePattern for $Key"
    }
    $expanded = $pattern.Current.ExpandCollapseState.ToString() -eq 'Expanded'
    $counter = Find-DisclosurePart $Window "$Key-counter"
    if ($expanded -and (!$counter -or $counter.Current.IsOffscreen)) { throw "Expanded $Key has no visible counter" }
    if (!$expanded -and $counter -and !$counter.Current.IsOffscreen) { throw "Closed $Key exposes its retained counter" }
    $counterText = if ($expanded) { $counter.Current.Name }
    $readout = Find-DisclosurePart $Window 'collapsible-touch-events'
    $valuePattern = $null
    if (!$readout.TryGetCurrentPattern($value, [ref]$valuePattern)) { throw 'Collapsible event readout is missing' }
    $events = @(foreach ($event in (ConvertFrom-Json -InputObject $valuePattern.Current.Value -NoEnumerate)) {
        if ($event.id -ceq $Key) { $event }
    })
    [ordered]@{
        key = $Key; action = $Action; expanded = $expanded
        enabled = $trigger.Current.IsEnabled; name = $trigger.Current.Name
        counter = $counterText; events = $events
    }
}

function Measure-DisclosureTouch([string]$Style) {
    $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
    $start.WorkingDirectory = (Get-Location).Path
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    [void]$start.Environment.Remove('SHADCN_CAPTURE')
    [void]$start.Environment.Remove('SHADCN_CASE')
    $start.Environment['SHADCN_STYLE'] = $Style
    $start.Environment['SHADCN_TEST_DISCLOSURE_TOUCH'] = '1'
    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $first = $null
        $deadline = [DateTime]::UtcNow.AddSeconds(10)
        do {
            $process.Refresh()
            if ($process.HasExited) { throw 'Collapsible fixture closed early' }
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $window = $element::FromHandle($process.MainWindowHandle)
                if ($window.Current.ProcessId -ne $process.Id) { throw 'Unexpected Collapsible window owner' }
                $first = Find-DisclosurePart $window 'light-default'
                if ($first) { break }
            }
            Start-Sleep -Milliseconds 50
        } while ([DateTime]::UtcNow -lt $deadline)
        if (!$first) { throw "Missing Collapsible fixture for $Style" }
        [WindowsTouch]::ShowFixture($process.MainWindowHandle)
        if ([WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) {
            $b = $first.Current.BoundingRectangle
            Invoke-DisclosureTap $process ($b.Right - 6) ($b.Top + 4) $true
        }

        $states = @(foreach ($mode in 'light', 'dark') {
            foreach ($test in $cases) {
                $key = "$mode-$($test.id)"
                foreach ($action in @('initial') + $test.actions) {
                    if ($action -ne 'initial') {
                        $target = Find-DisclosurePart $window "$key-$action"
                        if (!$target -or $target.Current.IsOffscreen) { throw "Missing visible $key-$action" }
                        $b = $target.Current.BoundingRectangle
                        Invoke-DisclosureTap $process ($b.X + $b.Width / 2) ($b.Y + $b.Height / 2)
                        Start-Sleep -Milliseconds 135
                    }
                    if ([WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) {
                        throw 'Collapsible fixture lost foreground before measurement'
                    }
                    Read-DisclosureState $window $key $action
                }
            }
        })
        [ordered]@{ style = $Style; states = $states }
    } finally {
        if (!$process.HasExited) {
            [void]$process.CloseMainWindow()
            if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
        }
        $process.Dispose()
    }
}

$scenes = @(foreach ($style in 'nova', 'vega') { Measure-DisclosureTouch $style })
$output = Join-Path (Get-Location) 'artifacts/native-collapsible-touch.json'
[System.IO.Directory]::CreateDirectory((Split-Path $output)) | Out-Null
[System.IO.File]::WriteAllText($output, ((ConvertTo-Json @{ scenes = $scenes } -Depth 9) + [Environment]::NewLine))
Write-Output "$($scenes.Count) Windows Collapsible touch scenes"
