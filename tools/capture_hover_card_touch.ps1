param(
    [Parameter(Mandatory = $true)][string]$Executable,
    [string[]]$Profiles = @('nova-light', 'nova-dark', 'vega-light', 'vega-dark')
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName WindowsBase
Add-Type -AssemblyName System.Windows.Forms
if (!('WindowsTouch' -as [type])) { Add-Type -Path (Join-Path $PSScriptRoot 'windows_touch.cs') }
[WindowsTouch]::Initialize()
$element = [System.Windows.Automation.AutomationElement]
$descendants = [System.Windows.Automation.TreeScope]::Descendants
$valuePattern = [System.Windows.Automation.ValuePattern]::Pattern
$exe = (Resolve-Path -LiteralPath $Executable).Path
$exeHash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()

function Find-HoverPart($Window, [string]$Id) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $Id)
    $Window.FindFirst($descendants, $condition)
}

function Wait-HoverCondition([scriptblock]$Read, [string]$Description) {
    $deadline = [DateTime]::UtcNow.AddSeconds(4)
    do {
        $result = & $Read
        if ($result) { return $result }
        Start-Sleep -Milliseconds 30
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Timed out waiting for $Description"
}

function Get-HoverTarget($Process, $Window, [string]$Id) {
    $target = Wait-HoverCondition { Find-HoverPart $Window $Id } "the Hover Card $Id target"
    $box = $target.Current.BoundingRectangle
    $x = [int]($box.X + $box.Width / 2)
    $y = [int]($box.Y + $box.Height / 2)
    Wait-HoverCondition {
        $hit = $element::FromPoint([Windows.Point]::new($x, $y))
        $hit.Current.ProcessId -eq $Process.Id -and [WindowsTouch]::GetForegroundWindow() -eq $Process.MainWindowHandle
    } "Hover Card fixture ownership of $Id" | Out-Null
    [Windows.Point]::new($x, $y)
}

function Read-HoverValue($Window, [string]$Id) {
    $node = Find-HoverPart $Window $Id
    $pattern = $null
    if (!$node -or !$node.TryGetCurrentPattern($valuePattern, [ref]$pattern)) {
        throw "Missing Windows Value Pattern on Hover Card $Id"
    }
    $pattern.Current.Value
}

function Read-HoverTouchState($Window, [string]$Operation) {
    $events = @(ConvertFrom-Json -InputObject (Read-HoverValue $Window 'events'))
    $open = [bool](Find-HoverPart $Window 'content')
    if ($Operation -ceq 'keyboard') {
        if (!$open -or $events[-1].reason -cne 'trigger-focus') { throw 'Keyboard focus did not open a Hover Card preview' }
    } elseif ($open -or $events.Count) {
        throw "Touch unexpectedly opened Hover Card during '$Operation'. Open $open, events $(ConvertTo-Json $events -Compress)"
    }
    [ordered]@{ operation = $Operation; open = $open; events = $events }
}

function Measure-HoverTouch([string]$Profile) {
    $style, $mode = $Profile -split '-', 2
    $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
    $start.WorkingDirectory = (Get-Location).Path
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    [void]$start.Environment.Remove('SHADCN_CAPTURE')
    $start.Environment['SHADCN_STYLE'] = $style
    $start.Environment['SHADCN_MODE'] = $mode
    $start.Environment['SHADCN_KIND'] = 'default'
    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $window = Wait-HoverCondition {
            $process.Refresh()
            if ($process.HasExited) { throw "Hover Card fixture exited with code $($process.ExitCode)" }
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $root = $element::FromHandle($process.MainWindowHandle)
                if ($root.Current.ProcessId -ne $process.Id) { throw 'Unexpected Hover Card fixture owner' }
                if (Find-HoverPart $root 'trigger') { $root }
            }
        } 'the Hover Card trigger'
        [WindowsTouch]::ShowFixture($process.MainWindowHandle)
        (Find-HoverPart $window 'outside').SetFocus()
        $outside = Get-HoverTarget $process $window 'outside'
        [WindowsTouch]::MoveMouse([int]$outside.X, [int]$outside.Y)
        Start-Sleep -Milliseconds 80
        $point = Get-HoverTarget $process $window 'trigger'
        [WindowsTouch]::Tap([int]$point.X, [int]$point.Y)
        Start-Sleep -Milliseconds 760
        $tap = Read-HoverTouchState $window 'tap'
        $tap['navigations'] = [int](Read-HoverValue $window 'navigation')
        if ($tap['navigations'] -ne 1) { throw 'The touch tap did not activate the anchor exactly once' }
        $states = @($tap)

        $point = Get-HoverTarget $process $window 'second'
        $during = [pscustomobject]@{ State = $null }
        [WindowsTouch]::Swipe([int[]](@([int]$point.X) * 38), [int[]](@([int]$point.Y) * 38), -1, [Action]{
            $during.State = Read-HoverTouchState $window 'held'
        })
        $states += $during.State
        Start-Sleep -Milliseconds 760
        $states += Read-HoverTouchState $window 'released'

        (Find-HoverPart $window 'outside').SetFocus()
        Wait-HoverCondition {
            $focus = $element::FocusedElement.Current
            $focus.ProcessId -eq $process.Id -and $focus.AutomationId -ceq 'outside' -and
                [WindowsTouch]::GetForegroundWindow() -eq $process.MainWindowHandle
        } 'the Hover Card fixture to own the keyboard target' | Out-Null
        [System.Windows.Forms.SendKeys]::SendWait('+{TAB}')
        Wait-HoverCondition { $element::FocusedElement.Current.AutomationId -ceq 'second' } 'keyboard focus on the second anchor' | Out-Null
        Wait-HoverCondition { Find-HoverPart $window 'content' } 'the keyboard-opened preview' | Out-Null
        $states += Read-HoverTouchState $window 'keyboard'

        # Observe real mouse re-entry after touch. Windows may restore its independent hardware
        # cursor at release, so explicitly cross the native trigger boundary on the same HWND.
        [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
        Wait-HoverCondition { !(Find-HoverPart $window 'content') } 'the preview to close after Escape' | Out-Null
        $point = Get-HoverTarget $process $window 'trigger'
        [WindowsTouch]::Tap([int]$point.X, [int]$point.Y)
        Start-Sleep -Milliseconds 760
        if (Find-HoverPart $window 'content') { throw 'The second touch reopened the preview' }
        $before = @(ConvertFrom-Json -InputObject (Read-HoverValue $window 'events')).Count
        $outside = Get-HoverTarget $process $window 'outside'
        [WindowsTouch]::MoveMouse([int]$outside.X, [int]$outside.Y)
        Start-Sleep -Milliseconds 80
        $point = Get-HoverTarget $process $window 'trigger'
        [WindowsTouch]::MoveMouse(([int]$point.X + 2), [int]$point.Y)
        Wait-HoverCondition { Find-HoverPart $window 'content' } 'mouse re-entry to open the preview' | Out-Null
        $events = @(ConvertFrom-Json -InputObject (Read-HoverValue $window 'events') | Select-Object -Skip $before)
        if ($events.Count -ne 1 -or !$events[0].open -or $events[0].reason -cne 'trigger-hover') {
            throw "Mouse re-entry produced unexpected post-touch events: $(ConvertTo-Json $events -Compress)"
        }
        $states += [ordered]@{ operation = 'mouse-reentry'; open = $true; events = $events }
        [ordered]@{ style = $style; mode = $mode; states = $states }
    } catch {
        Write-Host "Windows Hover Card touch profile failed: $Profile"
        throw
    } finally {
        if (!$process.HasExited) {
            [void]$process.CloseMainWindow()
            if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
        }
        $process.Dispose()
    }
}

$reports = @(foreach ($profile in $Profiles) { Measure-HoverTouch $profile })
if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ine $exeHash) { throw 'Hover Card executable changed during capture' }
$output = Join-Path (Get-Location) 'artifacts/native-hover-card-touch.json'
[System.IO.Directory]::CreateDirectory((Split-Path $output)) | Out-Null
$report = [ordered]@{ executable = $exeHash; profiles = $reports }
[System.IO.File]::WriteAllText($output, ((ConvertTo-Json $report -Depth 8) + [Environment]::NewLine))
Write-Output "$($reports.Count) Windows Hover Card touch profiles verified"
