param([Parameter(Mandatory = $true)][string]$Executable, [switch]$MultiContactOnly)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName WindowsBase
Add-Type -AssemblyName System.Windows.Forms
if (!('WindowsTouch' -as [type])) { Add-Type -Path (Join-Path $PSScriptRoot 'windows_touch.cs') }
[WindowsTouch]::Initialize()

$automation = [System.Windows.Automation.AutomationElement]
$scope = [System.Windows.Automation.TreeScope]::Descendants
$expand = [System.Windows.Automation.ExpandCollapsePattern]::Pattern
$valuePattern = [System.Windows.Automation.ValuePattern]::Pattern

function Find-Part($Window, [string]$Id) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($automation::AutomationIdProperty, $Id)
    $Window.FindFirst($scope, $condition)
}

function Is-Open($Window, [string]$Key) {
    $trigger = Find-Part $Window "$Key-trigger"
    $pattern = $trigger.GetCurrentPattern($expand)
    $pattern.Current.ExpandCollapseState -eq [System.Windows.Automation.ExpandCollapseState]::Expanded
}

function Read-Value($Window, [string]$Key) {
    $trigger = Find-Part $Window "$Key-trigger"
    $trigger.GetCurrentPattern($valuePattern).Current.Value
}

function Assert-Owned($Process, [int]$X, [int]$Y, [switch]$Activating) {
    $target = $automation::FromPoint([Windows.Point]::new($X, $Y))
    if ($target.Current.ProcessId -ne $Process.Id -or
        (!$Activating -and [WindowsTouch]::GetForegroundWindow() -ne $Process.MainWindowHandle)) {
        throw "Select fixture does not own touch point $X $Y (target=$($target.Current.ProcessId), fixture=$($Process.Id))"
    }
    $target
}

function Read-Option($Process, [string]$Key, [int]$X, [int]$Y) {
    $row = (Assert-Owned $Process $X $Y).Current
    if ($row.AutomationId -notlike "$Key-option-*") { throw "Missing option at $X $Y" }
    [pscustomobject]@{
        Index = [int]($row.AutomationId.Substring("$Key-option-".Length))
        Height = $row.BoundingRectangle.Height
        Top = $row.BoundingRectangle.Y
        Label = $row.Name
    }
}

function Start-Fling($Process, [string]$Key, [int]$X, [int]$Y) {
    $before = Read-Option $Process $Key $X $Y
    $step = [int][Math]::Round(24 * [WindowsTouch]::GetDpiForWindow($Process.MainWindowHandle) / 96)
    [int[]]$xs = @($X) * 6
    [int[]]$ys = @(0..5 | ForEach-Object { $Y - $step * $_ })
    [WindowsTouch]::TimedTrace($xs, $ys, 14, 10)
    $fingerReach = $before.Index + [Math]::Ceiling(5 * $step / $before.Height)
    $deadline = [DateTime]::UtcNow.AddMilliseconds(950)
    do {
        $later = Read-Option $Process $Key $X $Y
        if ($later.Index -gt $fingerReach) { return $later }
        Start-Sleep -Milliseconds 10
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "$Key did not keep scrolling after touch release ($($before.Index) -> $($later.Index), finger reach $fingerReach)"
}

function Test-MultiContactPan($Process, $Window, [string]$Key, [int]$X, [int]$Y) {
    $dpi = [WindowsTouch]::GetDpiForWindow($Process.MainWindowHandle) / 96.0
    $fixture = Get-Content -LiteralPath (Join-Path $PSScriptRoot '../tests/fixtures/select-touch-sequence.json') -Raw | ConvertFrom-Json
    $frames = [Collections.Generic.List[int[]]]::new()
    foreach ($points in $fixture.frames) {
        $frame = [Collections.Generic.List[int]]::new()
        foreach ($point in $points) {
            $px = [int]($X + $point[1] * $dpi)
            $py = [int]($Y + $point[2] * $dpi)
            [void](Assert-Owned $Process $px $py)
            $frame.Add($point[0]); $frame.Add($px); $frame.Add($py)
        }
        $frames.Add($frame.ToArray())
    }

    $samples = [Collections.Generic.List[double]]::new()
    $initial = Read-Option $Process $Key $X $Y
    [WindowsTouch]::ContactFrames($frames.ToArray(), [Action]{
        $row = Read-Option $Process $Key $X $Y
        $samples.Add((($row.Index - $initial.Index) * $initial.Height + $initial.Top - $row.Top) / $dpi)
    })
    $actual = foreach ($checkpoint in $fixture.checkpoints) {
        $delta = $samples[$checkpoint[1]] - $samples[$checkpoint[0]]
        if ([Math]::Abs($delta - $checkpoint[2]) -gt 2) {
            throw "$Key delta $delta differs from $($checkpoint[2]) at [$($checkpoint[0]), $($checkpoint[1])], samples [$($samples -join ', ')]"
        }
        $delta
    }
    if (!(Is-Open $Window $Key) -or (Read-Value $Window $Key) -ne 'Option 25') {
        throw "$Key multi-contact gesture selected an item"
    }
    Write-Output "Multi-contact deltas [$($actual -join ', ')]"
}

foreach ($style in 'nova', 'vega') {
    foreach ($mode in 'light', 'dark') {
        $key = "$mode-scroll"
        $start = [System.Diagnostics.ProcessStartInfo]::new((Resolve-Path -LiteralPath $Executable).Path)
        $start.WorkingDirectory = (Get-Location).Path
        $start.UseShellExecute = $false
        [void]$start.Environment.Remove('SHADCN_CAPTURE')
        $start.Environment['SHADCN_STYLE'] = $style
        $start.Environment['SHADCN_SELECT_MODE'] = $mode
        $start.Environment['SHADCN_SELECT_CASE'] = 'scroll'
        $start.Environment['SHADCN_SELECT_VALUE'] = 'option-25'
        $start.Environment['SHADCN_SELECT_ALIGN'] = 'true'
        $process = [System.Diagnostics.Process]::Start($start)
        try {
            $trigger = $null
            $deadline = [DateTime]::UtcNow.AddSeconds(10)
            do {
                $process.Refresh()
                if ($process.HasExited) { throw 'Select fixture closed early' }
                if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                    $window = $automation::FromHandle($process.MainWindowHandle)
                    $trigger = Find-Part $window "$key-trigger"
                    if ($trigger) { break }
                }
                Start-Sleep -Milliseconds 50
            } while ([DateTime]::UtcNow -lt $deadline)
            if (!$trigger) { throw "Missing $style/$mode Select trigger" }
            [WindowsTouch]::ShowFixture($process.MainWindowHandle)
            $anchor = $trigger.Current.BoundingRectangle
            [int]$tx = $anchor.X + $anchor.Width / 2
            [int]$ty = $anchor.Y + $anchor.Height / 2
            if ([WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) {
                [int]$activateY = $anchor.Top - 16
                [void](Assert-Owned $process $tx $activateY -Activating)
                [WindowsTouch]::Tap($tx, $activateY)
                Start-Sleep -Milliseconds 100
            }
            [void](Assert-Owned $process $tx $ty)
            [WindowsTouch]::Trace(@($tx), @($ty), 20, 4, [Action]{
                if (Is-Open $window $key) { throw "$style/$mode touch opened Select before release" }
            })
            Start-Sleep -Milliseconds 175
            if (!(Is-Open $window $key)) { throw "$style/$mode tap did not open Select" }
            $popup = (Find-Part $window "$key-content").Current.BoundingRectangle
            if ($popup.Top -lt $anchor.Bottom) { throw "$style/$mode touch used selected-item placement" }

            [int]$x = $popup.X + $popup.Width / 2
            [int]$y = $popup.Y + [Math]::Min(225, $popup.Height * 0.65)
            if ($MultiContactOnly) {
                Test-MultiContactPan $process $window $key $x $y
                continue
            }
            $initial = (Assert-Owned $process $x $y).Current.AutomationId
            if ($initial -notlike "$key-option-*") { throw "Missing initial option at the pan location: $initial" }
            [int[]]$xs = @($x) * 8
            [int[]]$ys = @(0..7 | ForEach-Object { $y - 17 * $_ })
            [WindowsTouch]::Trace($xs, $ys, 25, 6, $null)
            Start-Sleep -Milliseconds 175
            if (!(Is-Open $window $key) -or (Read-Value $window $key) -ne 'Option 25') {
                throw "$style/$mode pan selected an item"
            }

            $bounds = $window.Current.BoundingRectangle
            [WindowsTouch]::ResizeFixture($process.MainWindowHandle, ($bounds.Width - 24), $bounds.Height)
            Start-Sleep -Milliseconds 175
            if (!(Is-Open $window $key)) { throw "$style/$mode resize closed the touch popup" }
            if ($window.Current.BoundingRectangle.Width -ge $bounds.Width) { throw 'Select fixture width did not change' }

            $item = Assert-Owned $process $x $y
            if ($item.Current.AutomationId -notlike "$key-option-*" -or $item.Current.AutomationId -eq $initial) {
                throw "$style/$mode touch pan did not bring a new option under the stop point"
            }

            [void](Start-Fling $process $key $x $y)
            $brakeX = if ($style -eq 'vega' -and $mode -eq 'dark') { [int]($popup.Right + 40) } else { $x }
            [void](Assert-Owned $process $brakeX $y)
            [WindowsTouch]::Tap($brakeX, $y)
            Start-Sleep -Milliseconds 80
            $stopped = Read-Option $process $key $x $y
            Start-Sleep -Milliseconds 200
            if (!(Is-Open $window $key) -or (Read-Value $window $key) -ne 'Option 25' -or
                (Read-Option $process $key $x $y).Index -ne $stopped.Index) {
                throw "$style/$mode braking tap selected an item or did not stop scrolling"
            }

            if ($style -eq 'nova' -and $mode -eq 'light') {
                $moving = Start-Fling $process $key $x $y
                [WindowsTouch]::MoveMouse($x, $y)
                [WindowsTouch]::Wheel(0, 120)
                Start-Sleep -Milliseconds 65
                if ((Read-Option $process $key $x $y).Index -le $moving.Index) {
                    throw 'An opposing mouse wheel interrupted the touch fling'
                }
                [System.Windows.Forms.SendKeys]::SendWait('{DOWN}')
                Start-Sleep -Milliseconds 65
                $stopped = Read-Option $process $key $x $y
                Start-Sleep -Milliseconds 180
                if ((Read-Option $process $key $x $y).Index -ne $stopped.Index) {
                    throw 'Keyboard navigation did not interrupt the touch fling'
                }
            }

            $label = $stopped.Label
            [WindowsTouch]::Trace(@($x), @($y), 20, 4, [Action]{
                if (!(Is-Open $window $key)) { throw "$style/$mode option selected before release" }
            })
            Start-Sleep -Milliseconds 175
            if (Is-Open $window $key) { throw "$style/$mode option tap did not close Select" }
            $value = Read-Value $window $key
            if ($value -ne $label) { throw "$style/$mode expected '$label', got '$value'" }

            [void](Assert-Owned $process $tx $ty)
            [WindowsTouch]::ClickMouse($tx, $ty)
            Start-Sleep -Milliseconds 175
            if (!(Is-Open $window $key)) { throw "$style/$mode mouse did not reopen Select" }
            $popup = (Find-Part $window "$key-content").Current.BoundingRectangle
            if ($popup.Top -ge $anchor.Bottom) { throw "$style/$mode mouse inherited touch placement" }

            Write-Output "$style/${mode}: pan and resize keep the anchored popup open, fling stops at $label, next tap selects it, mouse reopens aligned"
        } finally {
            if (!$process.HasExited) {
                [void]$process.CloseMainWindow()
                if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
            }
            $process.Dispose()
        }
    }
}
