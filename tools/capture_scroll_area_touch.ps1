param([Parameter(Mandatory = $true)][string]$Executable, [string]$CaseId, [switch]$Fling, [switch]$Interruptions, [switch]$MixedWheel, [switch]$Sequence, [switch]$SequenceFling)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName WindowsBase
if (!('WindowsTouch' -as [type])) { Add-Type -Path (Join-Path $PSScriptRoot 'windows_touch.cs') }
[WindowsTouch]::Initialize()

$element = [System.Windows.Automation.AutomationElement]
$scope = [System.Windows.Automation.TreeScope]::Descendants
$exe = (Resolve-Path -LiteralPath $Executable).Path
$root = Split-Path -Parent $PSScriptRoot
$timed = $Fling -or $Interruptions -or $MixedWheel
$fixture = if ($SequenceFling) { 'sequence-fling' } elseif ($Sequence) { 'sequence' } elseif ($MixedWheel) { 'wheel' } elseif ($timed) { 'fling' } else { 'touch' }
$matrix = if ($MixedWheel) { 'mixed-wheel' } elseif ($Interruptions) { 'fling-interruptions' } else { $fixture }
$cases = Get-Content -LiteralPath (Join-Path $root "tests/fixtures/scroll-area-$fixture-cases.json") -Raw | ConvertFrom-Json
$cases = @($cases | Where-Object { [bool]$_.interrupt -eq [bool]$Interruptions })
if ($CaseId) { $cases = @($cases | Where-Object id -eq $CaseId) }
if (!$cases) { throw 'No matching Scroll Area touch case' }

function Find-Part($Window, [string]$Id) {
    $filter = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $Id)
    $Window.FindFirst($scope, $filter)
}

function Read-Offset($View, $Body, [bool]$Rtl, [double]$Scale) {
    $v = $View.Current.BoundingRectangle
    $b = $Body.Current.BoundingRectangle
    $x = if ($Rtl) { $v.Right - $b.Right } else { $v.X - $b.X }
    @(($x / $Scale), (($v.Y - $b.Y) / $Scale))
}

function Measure-Touch($Case, [string]$Style, [string]$Mode) {
    $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
    $start.WorkingDirectory = $root
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    [void]$start.Environment.Remove('SHADCN_CAPTURE')
    [void]$start.Environment.Remove('SHADCN_SCROLL_KEYBOARD')
    $start.Environment['SHADCN_STYLE'] = $Style
    $start.Environment['SHADCN_MODE'] = $Mode
    $start.Environment['SHADCN_FOCUS_CASE'] = $Case.fixture
    $start.Environment['SHADCN_SCROLL_TOUCH'] = $Case.id
    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $deadline = [DateTime]::UtcNow.AddSeconds(12)
        do {
            if ($process.HasExited) { throw 'Scroll Area touch fixture exited early' }
            $process.Refresh()
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $window = $element::FromHandle($process.MainWindowHandle)
                $setup = Find-Part $window 'setup'
                $outer = Find-Part $window 'outer'
                $body = Find-Part $window 'outer-body'
                if ($setup -and $outer -and $body) { break }
            }
            Start-Sleep -Milliseconds 45
        } while ([DateTime]::UtcNow -lt $deadline)
        if (!$setup -or !$outer -or !$body -or $window.Current.ProcessId -ne $process.Id) { throw 'Scroll Area test providers missing' }
        [WindowsTouch]::ShowFixture($process.MainWindowHandle)
        $dpi = [WindowsTouch]::GetDpiForWindow($process.MainWindowHandle)
        $scale = $dpi / 96.0
        if ([WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) {
            $bounds = $window.Current.BoundingRectangle
            $focusX = [int]($bounds.X + 16 * $scale)
            $focusY = [int]($bounds.Y + 45 * $scale)
            if ($element::FromPoint([Windows.Point]::new($focusX, $focusY)).Current.ProcessId -eq $process.Id) {
                [WindowsTouch]::Tap($focusX, $focusY)
            }
        }
        $setup.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 80
        $nested = $null -ne $Case.inner
        $rtl = $Case.fixture.EndsWith('rtl')
        $inner = if ($nested) { Find-Part $window 'inner' } else { $null }
        $innerBody = if ($nested) { Find-Part $window 'inner-body' } else { $null }
        $peer = if ($Case.peer) { Find-Part $window 'peer' } else { $null }
        $peerBody = if ($peer) { Find-Part $window 'peer-body' } else { $null }
        if ($Case.peer -and (!$peer -or !$peerBody)) { throw 'Scroll Area peer providers missing' }
        $value = $setup.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
        function Read-State {
            $innerOffset = if ($nested) { @(Read-Offset $inner $innerBody $rtl $scale) } else { $null }
            $state = [ordered]@{ outer = @(Read-Offset $outer $body $rtl $scale); inner = $innerOffset }
            if ($MixedWheel) {
                $state.peer = if ($peer) { @(Read-Offset $peer $peerBody $false $scale) } else { $null }
                $state.wheelEvents = [int]$value.Current.Value
            } else {
                $state.activations = [int]$value.Current.Value
            }
            $state
        }
        $initial = Read-State
        $bounds = if ($nested) { $inner.Current.BoundingRectangle } else { $outer.Current.BoundingRectangle }
        $x = $bounds.X + $Case.origin[0] * $scale
        $y = $bounds.Y + $Case.origin[1] * $scale
        if ($Sequence -or $SequenceFling) {
            $startPoint = [Windows.Point]::new($x + $Case.frames[0][0][1] * $scale, $y + $Case.frames[0][0][2] * $scale)
        } else {
            $xs = [int[]]@($Case.path | ForEach-Object { [int]($x + $_[0] * $scale) })
            $ys = [int[]]@($Case.path | ForEach-Object { [int]($y + $_[1] * $scale) })
            $startPoint = [Windows.Point]::new($xs[0], $ys[0])
        }
        $hit = $element::FromPoint($startPoint)
        if ($hit.Current.ProcessId -ne $process.Id -or [WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) {
            throw "Fixture does not own the foreground touch point for $Style $Mode $($Case.id)"
        }
        $state = @{ held = $null; wheel = $null; frames = [Collections.Generic.List[object]]::new() }
        function Invoke-MixedWheel {
            Start-Sleep -Milliseconds $Case.wheel.after
            $before = Read-State
            $view = if ($Case.wheel.part -eq 'peer') { $peer } else { $outer }
            $bounds = $view.Current.BoundingRectangle
            $x = $bounds.X + $(if ($Case.wheel.part -eq 'vertical') { $bounds.Width - 5 * $scale } else { $bounds.Width / 2 })
            $y = $bounds.Y + $(if ($Case.wheel.part -eq 'horizontal') { $bounds.Height - 5 * $scale } else { $bounds.Height / 2 })
            if ($element::FromPoint([Windows.Point]::new($x, $y)).Current.ProcessId -ne $process.Id -or
                [WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) { throw 'Wheel point outside fixture' }
            [WindowsTouch]::MoveMouse([int]$x, [int]$y)
            # Let the move publish the position that native wheel dispatch reads.
            Start-Sleep -Milliseconds 32
            if ([WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) { throw 'Fixture lost focus before wheel' }
            [WindowsTouch]::Wheel(3 * $Case.wheel.delta[0], -3 * $Case.wheel.delta[1])
            Start-Sleep -Milliseconds 50
            $state.wheel = [ordered]@{before = $before; after = (Read-State) }
        }
        $interruption = $null
        if ($Sequence -or $SequenceFling) {
            $frames = [Collections.Generic.List[int[]]]::new()
            foreach ($sample in $Case.frames) {
                $scaled = foreach ($point in $sample) {
                    $px = [int]($x + $point[1] * $scale)
                    $py = [int]($y + $point[2] * $scale)
                    if ($element::FromPoint([Windows.Point]::new($px, $py)).Current.ProcessId -ne $process.Id) {
                        throw "Contact frame extends outside fixture for $($Case.id)"
                    }
                    [int]$point[0]; $px; $py
                }
                $frames.Add([int[]]@($scaled))
            }
            if ($SequenceFling) {
                [WindowsTouch]::TimedContactFrames($frames.ToArray(), $Case.interval, $Case.release)
                Start-Sleep -Milliseconds 2300
            } else {
                [WindowsTouch]::ContactFrames($frames.ToArray(), [Action]{
                    if ([WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) {
                        throw 'Fixture lost the foreground during its touch sequence'
                    }
                    $state.frames.Add((Read-State))
                })
                Start-Sleep -Milliseconds 300
            }
        } elseif ($timed) {
            if ($Interruptions) {
                $outerBounds = $outer.Current.BoundingRectangle
                $tapX = [int]($outerBounds.X + $Case.interrupt[0] * $scale)
                $tapY = [int]($outerBounds.Y + $Case.interrupt[1] * $scale)
                if ($element::FromPoint([Windows.Point]::new($tapX, $tapY)).Current.ProcessId -ne $process.Id) {
                    throw "Fixture does not own interruption point for $($Case.id)"
                }
            }
            $duringContact = if ($MixedWheel -and $Case.wheel.duringContact) { [Action]{ Invoke-MixedWheel } } else { $null }
            [WindowsTouch]::TimedTrace($xs, $ys, $Case.interval, $Case.release, $duringContact)
            if ($Interruptions) {
                Start-Sleep -Milliseconds 75
                $before = Read-State
                [WindowsTouch]::Tap($tapX, $tapY)
                Start-Sleep -Milliseconds 50
                $interruption = [ordered]@{ before = $before; after = (Read-State); followup = $null }
            }
            if ($MixedWheel -and !$Case.wheel.duringContact) { Invoke-MixedWheel }
            Start-Sleep -Milliseconds $(if ($Interruptions -or $MixedWheel) { 650 } else { 2300 })
        } else {
            $duration = if ($xs.Length -eq 1) { 45 } else { 55 }
            $hold = if ($xs.Length -eq 1) { 0 } else { 3 }
            [WindowsTouch]::Trace($xs, $ys, $duration, $hold, [Action]{ $state.held = Read-State })
            Start-Sleep -Milliseconds 300
        }
        if ([WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) { throw 'Fixture lost the foreground during its touch trace' }
        $result = [ordered]@{ style = $Style; mode = $Mode; id = $Case.id; dpi = $dpi; initial = $initial; held = $state.held; settled = (Read-State) }
        if ($MixedWheel) { $result.wheel = $state.wheel }
        if ($Sequence) { $result.frames = $state.frames.ToArray() }
        if ($Interruptions) {
            if ($Case.interruptButton) {
                [WindowsTouch]::Tap($tapX, $tapY)
                Start-Sleep -Milliseconds 400
                $interruption.followup = Read-State
            }
            $result.interruption = $interruption
        }
        $result
    } finally {
        if (!$process.HasExited) {
            [void]$process.CloseMainWindow()
            if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
        }
        $process.Dispose()
    }
}

$reports = @(foreach ($style in 'nova', 'vega') {
    foreach ($mode in 'light', 'dark') {
        foreach ($case in $cases) {
            $result = Measure-Touch $case $style $mode
            Write-Host "$style $mode $($case.id) -> $($result.settled.outer -join ',') / $($result.settled.inner -join ',')"
            $result
        }
    }
})
$suffix = if ($CaseId) { "-$CaseId" } else { '' }
$out = Join-Path $root "artifacts/scroll-area-$matrix$suffix-native.json"
[IO.Directory]::CreateDirectory((Split-Path $out)) | Out-Null
[IO.File]::WriteAllText($out, ((ConvertTo-Json @{ reports = $reports } -Depth 9) + "`n"))
