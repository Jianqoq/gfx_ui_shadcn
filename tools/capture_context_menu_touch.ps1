param(
    [Parameter(Mandatory = $true)][string]$Executable,
    [string[]]$Profiles = @('nova-light-ltr', 'nova-light-rtl', 'nova-dark-ltr', 'nova-dark-rtl',
        'vega-light-ltr', 'vega-light-rtl', 'vega-dark-ltr', 'vega-dark-rtl')
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName WindowsBase
Add-Type -AssemblyName System.Windows.Forms
$touchSource = [System.IO.File]::ReadAllText((Join-Path $PSScriptRoot 'windows_touch.cs'))
Add-Type -TypeDefinition ($touchSource + [Environment]::NewLine + @'
public static class ContextTouchReplay
{
    public static System.Threading.Tasks.Task HoldAsync(int[] xs, int[] ys, int secondContactAt)
    {
        return System.Threading.Tasks.Task.Run(() => WindowsTouch.Swipe(xs, ys, secondContactAt));
    }
}
'@)
[WindowsTouch]::Initialize()
$element = [System.Windows.Automation.AutomationElement]
$descendants = [System.Windows.Automation.TreeScope]::Descendants
$togglePattern = [System.Windows.Automation.TogglePattern]::Pattern
$exe = (Resolve-Path -LiteralPath $Executable).Path
$exeHash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()

function Find-ContextPart($Window, [string]$Id) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $Id)
    $Window.FindFirst($descendants, $condition)
}

function Wait-ContextCondition([scriptblock]$Read, [string]$Description) {
    $deadline = [DateTime]::UtcNow.AddSeconds(5)
    do {
        $result = & $Read
        if ($result) { return $result }
        Start-Sleep -Milliseconds 30
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Timed out waiting for $Description"
}

function Assert-ContextTouchTarget($Process, [int]$X, [int]$Y) {
    try {
        Wait-ContextCondition {
            $hit = $element::FromPoint([Windows.Point]::new($X, $Y))
            $hit.Current.ProcessId -eq $Process.Id -and [WindowsTouch]::GetForegroundWindow() -eq $Process.MainWindowHandle
        } 'the fixture to own the foreground touch point' | Out-Null
    } catch {
        $hit = $element::FromPoint([Windows.Point]::new($X, $Y))
        throw "Context Menu fixture $($Process.Id) does not own ($X, $Y). Hit process $($hit.Current.ProcessId), foreground $([WindowsTouch]::GetForegroundWindow()), fixture $($Process.MainWindowHandle)."
    }
}

function Start-ContextHold([int]$X, [int]$Y, [int]$DeltaX, [int]$DeltaY, [int]$SecondContactAt = -1) {
    $xs = [int[]](@($X, $X, $X, $X, $X) + (@($X + $DeltaX) * 50))
    $ys = [int[]](@($Y, $Y, $Y, $Y, $Y) + (@($Y + $DeltaY) * 50))
    [ContextTouchReplay]::HoldAsync($xs, $ys, $SecondContactAt)
}

function Measure-ContextTouch([string]$Profile) {
    $style, $mode, $direction = $Profile -split '-'
    $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
    $start.WorkingDirectory = (Get-Location).Path
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    [void]$start.Environment.Remove('SHADCN_CAPTURE')
    $start.Environment['SHADCN_STYLE'] = $style
    $start.Environment['SHADCN_MODE'] = $mode
    $start.Environment['SHADCN_DIRECTION'] = $direction
    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $window = Wait-ContextCondition {
            $process.Refresh()
            if ($process.HasExited) { throw "Context Menu fixture exited with code $($process.ExitCode)" }
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $root = $element::FromHandle($process.MainWindowHandle)
                if ($root.Current.ProcessId -ne $process.Id) { throw 'Unexpected Context Menu window owner' }
                if (Find-ContextPart $root 'zone') { $root }
            }
        } 'the Context Menu test zone'
        [WindowsTouch]::ShowFixture($process.MainWindowHandle)
        (Find-ContextPart $window 'outside').SetFocus()
        $zone = (Find-ContextPart $window 'zone').Current.BoundingRectangle
        $scale = $zone.Width / 336
        $x = [int]($zone.Left + 81 * $scale)
        $y = [int]($zone.Top + 40 * $scale)
        Assert-ContextTouchTarget $process $x $y
        [WindowsTouch]::Tap($x, $y)
        Start-Sleep -Milliseconds 570
        if (Find-ContextPart $window 'menu') { throw 'A short tap opened the context menu' }

        Assert-ContextTouchTarget $process $x $y
        (Start-ContextHold $x $y ([int](16 * $scale)) 0).GetAwaiter().GetResult()
        if (Find-ContextPart $window 'menu') { throw 'A touch that exceeded the motion threshold opened the context menu' }

        Assert-ContextTouchTarget $process $x $y
        (Start-ContextHold $x $y 0 0 5).GetAwaiter().GetResult()
        if (Find-ContextPart $window 'menu') { throw 'An overlapping contact opened a pending Windows hold' }

        (Find-ContextPart $window 'outside').SetFocus()
        Wait-ContextCondition {
            $current = $element::FocusedElement.Current
            $current.ProcessId -eq $process.Id -and $current.AutomationId -ceq 'outside'
        } 'the outside button to own focus before the hold' | Out-Null
        Assert-ContextTouchTarget $process $x $y
        $delta = if ($direction -ceq 'rtl') { 8 } else { 0 }
        $physicalDelta = [int]($delta * $scale)
        $previousFocus = @{ id = 'outside' }
        $contact = Start-ContextHold $x $y $physicalDelta $physicalDelta
        try {
            Start-Sleep -Milliseconds 200
            if (Find-ContextPart $window 'menu') { throw 'The context menu opened before the long press delay' }
            $menu = Wait-ContextCondition {
                $popup = Find-ContextPart $window 'menu'
                if ($popup) { return $popup }
                # Windows can focus the trigger when it promotes early motion to a primary press.
                # Escape must restore the actual focus owner immediately preceding the popup.
                $current = $element::FocusedElement.Current
                if ($current.ProcessId -eq $process.Id -and
                    $current.AutomationId -in 'outside', 'zone', 'zone-content') {
                    $previousFocus.id = $current.AutomationId
                }
            } 'the context menu to open during a touch hold within the movement limit'
            if ($contact.IsCompleted) { throw 'The context menu opened only after the touch was released' }
            $focus = Wait-ContextCondition {
                $current = $element::FocusedElement.Current
                if ($current.ProcessId -eq $process.Id -and $current.AutomationId -ceq 'menu') { $current.AutomationId }
            } 'UI Automation focus on the touch-opened Menu'
            if ($menu.Current.ControlType -ne [System.Windows.Automation.ControlType]::Menu) {
                throw 'The touch-opened popup did not expose Menu semantics'
            }
        } finally { $contact.GetAwaiter().GetResult() }
        $menu = Find-ContextPart $window 'menu'
        if (!$menu) { throw 'Releasing the long press closed the context menu' }
        # The live popup animates in during the hold. Its settled rectangle uses the
        # original contact point plus the Base touch anchor and alignment offset.
        $box = $menu.Current.BoundingRectangle
        $offsetX = ($box.X - $x) / $scale
        $offsetY = ($box.Y - $y) / $scale
        if ([Math]::Abs($offsetX - 10) -gt 1 -or [Math]::Abs($offsetY - 4) -gt 1) {
            throw "Wrong touch anchor. Settled popup offset was ($offsetX, $offsetY), expected (10, 4)."
        }

        $grid = Wait-ContextCondition { Find-ContextPart $window 'grid' } 'the menu checkbox'
        $toggle = $grid.GetCurrentPattern($togglePattern)
        $before = $toggle.Current.ToggleState
        $row = $grid.Current.BoundingRectangle
        $rowX = [int]($row.X + $row.Width / 2)
        $rowY = [int]($row.Y + $row.Height / 2)
        Assert-ContextTouchTarget $process $rowX $rowY
        [WindowsTouch]::Tap($rowX, $rowY)
        $after = Wait-ContextCondition {
            $checked = $toggle.Current.ToggleState
            if ($checked -ne $before) { $checked.ToString() }
        } 'ordinary touch activation of the checkbox after the long press'
        if ([WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) {
            throw 'Context Menu fixture does not own the foreground keyboard target'
        }
        [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
        Wait-ContextCondition { !(Find-ContextPart $window 'menu') } 'Escape dismissal' | Out-Null
        try {
            $restored = Wait-ContextCondition {
                $current = $element::FocusedElement.Current
                if ($current.ProcessId -eq $process.Id -and $current.AutomationId -ceq $previousFocus.id) { $current.AutomationId }
            } 'restoration of the last focus owner before the popup'
        } catch {
            $actual = $element::FocusedElement.Current
            throw "Expected Escape to restore '$($previousFocus.id)'. Got '$($actual.AutomationId)' in process $($actual.ProcessId)."
        }
        [ordered]@{
            profile = $Profile; tap = $false; movedHold = $false; overlappingHold = $false; shortHold = $false
            heldMotion = @($delta, $delta); openedWhileHeld = $true; focus = $focus
            anchorOffset = @($offsetX, $offsetY); afterRelease = $true; tapCheckbox = $after
            previousFocus = $previousFocus.id; restoredFocus = $restored
        }
    } catch {
        Write-Host "Windows Context Menu profile failed: $Profile"
        throw
    } finally {
        if (!$process.HasExited) {
            [void]$process.CloseMainWindow()
            if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
        }
        $process.Dispose()
    }
}

$reports = @(foreach ($profile in $Profiles) { Measure-ContextTouch $profile })
if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ine $exeHash) {
    throw 'Context Menu executable changed during touch capture'
}
$paths = @(
    'Cargo.lock', 'Cargo.toml', 'examples/context_menu.rs', 'examples/context_menu/scene.rs',
    'reference/capture-context-menu.mjs', 'src/context_menu.rs', 'src/context_menu/trigger.rs',
    'src/context_menu/trigger/keyboard.rs', 'src/context_menu/trigger/touch.rs',
    'tools/capture_context_menu_touch.ps1',
    'tools/windows_touch.cs', 'upstream/base/context-menu.tsx'
)
$sources = [ordered]@{}
foreach ($file in $paths) {
    $source = [System.IO.File]::ReadAllText((Resolve-Path -LiteralPath $file).Path).Replace("`r`n", "`n")
    $hash = [System.Security.Cryptography.SHA256]::HashData([System.Text.Encoding]::UTF8.GetBytes($source))
    $sources[$file] = [Convert]::ToHexString($hash).ToLowerInvariant()
}
$report = [ordered]@{ executable = $exeHash; scenes = $reports; sources = $sources }
$output = Join-Path (Get-Location) 'artifacts/context-menu-touch.json'
[System.IO.Directory]::CreateDirectory((Split-Path $output)) | Out-Null
[System.IO.File]::WriteAllText($output, ((ConvertTo-Json $report -Depth 7) + [Environment]::NewLine))
Write-Output "$($reports.Count) Windows Context Menu touch profiles verified"
