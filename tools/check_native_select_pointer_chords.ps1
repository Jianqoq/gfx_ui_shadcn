param([Parameter(Mandatory = $true)][string]$Executable, [string]$Case, [string]$Style)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName WindowsBase
if (!('WindowsTouch' -as [type])) { Add-Type -Path (Join-Path $PSScriptRoot 'windows_touch.cs') }
[WindowsTouch]::Initialize()

$automation = [System.Windows.Automation.AutomationElement]
$descendants = [System.Windows.Automation.TreeScope]::Descendants
$expandPattern = [System.Windows.Automation.ExpandCollapsePattern]::Pattern
$valuePattern = [System.Windows.Automation.ValuePattern]::Pattern
$expanded = [System.Windows.Automation.ExpandCollapseState]::Expanded
$fixturePath = Join-Path $PSScriptRoot '../tests/fixtures/select-pointer-chords.json'
$cases = Get-Content -LiteralPath $fixturePath -Raw | ConvertFrom-Json
if ($Case) { $cases = @($cases | Where-Object id -eq $Case) }
if (!$cases.Count) { throw "Unknown Select pointer case: $Case" }
$styles = @('nova', 'vega') | Where-Object { !$Style -or $_ -eq $Style }
if (!$styles) { throw "Unknown Select style: $Style" }
$exe = (Resolve-Path -LiteralPath $Executable).Path

function Find-Part($Window, [string]$Name) {
    $condition = [System.Windows.Automation.PropertyCondition]::new(
        $automation::AutomationIdProperty, "light-selected-$Name")
    $Window.FindFirst($descendants, $condition)
}

function Move-FixtureMouse($Process, [Windows.Point]$Point, [switch]$Activating) {
    $target = $automation::FromPoint($Point)
    if ($target.Current.ProcessId -ne $Process.Id -or
        (!$Activating -and [WindowsTouch]::GetForegroundWindow() -ne $Process.MainWindowHandle)) {
        throw "Select fixture does not own mouse point $Point"
    }
    [WindowsTouch]::MoveMouse([int]$Point.X, [int]$Point.Y)
}

function Target-Point($Window, [string]$Name) {
    if ($Name -eq 'outside') {
        $bounds = $Window.Current.BoundingRectangle
        return [Windows.Point]::new($bounds.X + 0.67 * $bounds.Width, $bounds.Y + 0.66 * $bounds.Height)
    }
    if ($Name -in 'trigger-edge', 'trigger-nudge') {
        $trigger = (Find-Part $Window 'trigger').Current
        $scale = [WindowsTouch]::GetDpiForWindow([IntPtr]$Window.Current.NativeWindowHandle) / 96.0
        $offset = if ($Name -eq 'trigger-edge') { 3 } else { 1 }
        $bounds = $trigger.BoundingRectangle
        return [Windows.Point]::new($bounds.X + $bounds.Width / 2, $bounds.Bottom - $offset * $scale)
    }
    $deadline = [DateTime]::UtcNow.AddMilliseconds(180)
    do {
        $part = Find-Part $Window $Name
        if ($part) { break }
        Start-Sleep -Milliseconds 8
    } while ([DateTime]::UtcNow -lt $deadline)
    if (!$part) { throw "Select fixture has no '$Name' target" }
    $bounds = $part.Current.BoundingRectangle
    [Windows.Point]::new($bounds.X + $bounds.Width / 2, $bounds.Y + $bounds.Height / 2)
}

$failures = [Collections.Generic.List[string]]::new()
foreach ($variant in $styles) {
    $passed = 0
    foreach ($scenario in $cases) {
        $start = [Diagnostics.ProcessStartInfo]::new($exe)
        $start.WorkingDirectory = (Get-Location).Path
        $start.UseShellExecute = $false
        foreach ($name in 'SHADCN_CAPTURE', 'SHADCN_SELECT_ALIGN', 'SHADCN_SELECT_VALUE', 'SHADCN_SELECT_POINTER') {
            [void]$start.Environment.Remove($name)
        }
        $start.Environment['SHADCN_STYLE'] = $variant
        $start.Environment['SHADCN_SELECT_MODE'] = 'light'
        $start.Environment['SHADCN_SELECT_CASE'] = 'selected'
        $process = [Diagnostics.Process]::Start($start)
        $held = [Collections.Generic.HashSet[string]]::new()
        try {
            $trigger = $null
            $deadline = [DateTime]::UtcNow.AddSeconds(10)
            do {
                $process.Refresh()
                if ($process.HasExited) { throw 'Select fixture closed early' }
                if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                    $window = $automation::FromHandle($process.MainWindowHandle)
                    $trigger = Find-Part $window 'trigger'
                    if ($trigger) { break }
                }
                Start-Sleep -Milliseconds 30
            } while ([DateTime]::UtcNow -lt $deadline)
            if (!$trigger) { throw 'Missing Select trigger' }
            [WindowsTouch]::ShowFixture($process.MainWindowHandle)
            if ([WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) {
                $safe = Target-Point $window 'outside'
                Move-FixtureMouse $process $safe -Activating
                [WindowsTouch]::ClickMouse([int]$safe.X, [int]$safe.Y)
            }
            if (!$scenario.start.StartsWith('trigger')) {
                $trigger.GetCurrentPattern($expandPattern).Expand()
            }
            Move-FixtureMouse $process (Target-Point $window $scenario.start)
            Start-Sleep -Milliseconds 16
            for ($index = 0; $index -lt $scenario.actions.Count; $index++) {
                $action = $scenario.actions[$index]
                if ($action -eq 'hold') {
                    Start-Sleep -Milliseconds 480
                } elseif ($action -match '^(left|right|middle)([+-])$') {
                    if ([WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) {
                        throw 'Select fixture lost the foreground'
                    }
                    $button = $Matches[1]
                    $down = $Matches[2] -eq '+'
                    [WindowsTouch]::MouseButton($button, $down)
                    if ($down) { [void]$held.Add($button) } else { [void]$held.Remove($button) }
                } else {
                    Move-FixtureMouse $process (Target-Point $window $action)
                }
                Start-Sleep -Milliseconds 24
                $trigger = Find-Part $window 'trigger'
                $open = $trigger.GetCurrentPattern($expandPattern).Current.ExpandCollapseState -eq $expanded
                $value = $trigger.GetCurrentPattern($valuePattern).Current.Value
                $expected = $scenario.states[$index]
                $wantValue = if ($expected -eq 'blueberry') { 'Blueberry' } else { 'Banana' }
                if ($open -ne ($expected -eq 'open') -or $value -ne $wantValue) {
                    throw "after $action - open=$open, value=$value, expected=$expected"
                }
            }
            $passed++
        } catch {
            $failures.Add("$variant/$($scenario.id) $($_.Exception.Message)")
        } finally {
            foreach ($button in $held) { [WindowsTouch]::MouseButton($button, $false) }
            if (!$process.HasExited) {
                [void]$process.CloseMainWindow()
                if (!$process.WaitForExit(2000)) { $process.Kill() }
            }
            $process.Dispose()
        }
    }
    Write-Output "$variant Windows: $passed/$($cases.Count) pointer chord sequences"
}
if ($failures.Count) { throw ($failures -join [Environment]::NewLine) }
