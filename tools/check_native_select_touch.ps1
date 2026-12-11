param([Parameter(Mandatory = $true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName WindowsBase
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

            $label = $item.Current.Name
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

            Write-Output "$style/${mode}: touch opens anchored, pan and resize keep it open, tap selects $label, mouse reopens aligned"
        } finally {
            if (!$process.HasExited) {
                [void]$process.CloseMainWindow()
                if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
            }
            $process.Dispose()
        }
    }
}
