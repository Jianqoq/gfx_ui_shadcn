param(
    [Parameter(Mandatory = $true)][string]$Executable,
    [switch]$Touch
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

$automation = [System.Windows.Automation.AutomationElement]
$scope = [System.Windows.Automation.TreeScope]
$statusType = [System.Windows.Automation.ControlType]::StatusBar
$statusCondition = [System.Windows.Automation.PropertyCondition]::new($automation::ControlTypeProperty, $statusType)
$textCondition = [System.Windows.Automation.PropertyCondition]::new($automation::ControlTypeProperty, [System.Windows.Automation.ControlType]::Text)

function Find-Part($Root, [string]$Id) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($automation::AutomationIdProperty, $Id)
    $Root.FindFirst($scope::Descendants, $condition)
}

function Wait-Until([scriptblock]$Check, [string]$Message) {
    $deadline = [DateTime]::UtcNow.AddSeconds(5)
    do {
        if (& $Check) { return }
        Start-Sleep -Milliseconds 30
    } while ([DateTime]::UtcNow -lt $deadline)
    throw $Message
}

function Tap-Part($Window, [string]$Id) {
    $part = Find-Part $Window $Id
    if (!$part) { throw "Missing touch target $Id" }
    $bounds = $part.Current.BoundingRectangle
    if ($bounds.IsEmpty -or $bounds.Width -le 0 -or $bounds.Height -le 0) {
        throw "Touch target has empty bounds $Id"
    }
    $x = [int]($bounds.X + $bounds.Width / 2)
    $y = [int]($bounds.Y + $bounds.Height / 2)
    $target = $automation::FromPoint([Windows.Point]::new($x, $y))
    if ($target.Current.ProcessId -ne $Window.Current.ProcessId) {
        throw "Touch target is covered $Id"
    }
    [CalendarTouch]::Tap($x, $y)
}

function Test-DateSelected($Window, [string]$Date) {
    $part = Find-Part $Window "month-0.day-$Date"
    $part -and $part.Current.Name.EndsWith(', selected')
}

function Test-CalendarTouch($Window, [string]$Case) {
    Wait-Until { Find-Part $Window 'month-0.day-2025-10-20' } "Missing date grid for $Case touch"
    if ($Case -eq 'single') {
        Tap-Part $Window 'month-0.day-2025-10-21'
        Wait-Until { Test-DateSelected $Window '2025-10-21' } 'Tap did not select October 21'
        $disabled = Find-Part $Window 'month-0.day-2025-10-25'
        if (!$disabled -or $disabled.Current.IsEnabled) { throw 'Expected a disabled Saturday' }
        Tap-Part $Window 'month-0.day-2025-10-25'
        Start-Sleep -Milliseconds 140
        if (!(Test-DateSelected $Window '2025-10-21') -or (Test-DateSelected $Window '2025-10-25')) {
            throw 'A disabled Saturday changed the selection'
        }
        Tap-Part $Window 'next'
        Wait-Until { Find-Part $Window 'month-0.day-2025-11-14' } 'Tap did not advance the calendar'
    } else {
        Tap-Part $Window 'month-0.day-2025-10-20'
        Wait-Until { Test-DateSelected $Window '2025-10-20' } 'Tap did not start the range'
        Tap-Part $Window 'month-0.day-2025-10-22'
        Wait-Until {
            (Test-DateSelected $Window '2025-10-20') -and
                (Test-DateSelected $Window '2025-10-21') -and
                (Test-DateSelected $Window '2025-10-22')
        } 'Tap did not complete the three-date range'
    }
}

$cases = [ordered]@{
    single = @('October 2025', 'November 2025')
    dropdown = @('October 2025', 'November 2025')
    static = @('September 2025', 'October 2025')
    'custom-footer' = @('September 2025', 'October 2025')
}
if ($Touch) {
    Add-Type -AssemblyName WindowsBase
    if (!('CalendarTouch' -as [type])) {
        Add-Type -Path (Join-Path $PSScriptRoot 'calendar_touch.cs')
    }
    [CalendarTouch]::Initialize()
    $cases = [ordered]@{ single = $null; range = $null }
}
$results = foreach ($style in 'nova', 'vega') {
    foreach ($mode in 'light', 'dark') {
        foreach ($case in $cases.Keys) {
            $start = [System.Diagnostics.ProcessStartInfo]::new()
            $start.FileName = (Resolve-Path -LiteralPath $Executable).Path
            $start.WorkingDirectory = (Get-Location).Path
            $start.UseShellExecute = $false
            $start.CreateNoWindow = $true
            [void]$start.Environment.Remove('SHADCN_CAPTURE')
            $start.Environment['SHADCN_CASE'] = $case
            $start.Environment['SHADCN_STYLE'] = $style
            $start.Environment['SHADCN_MODE'] = $mode
            $process = [System.Diagnostics.Process]::Start($start)
            try {
                $caption = $null
                $deadline = [DateTime]::UtcNow.AddSeconds(10)
                do {
                    $process.Refresh()
                    if ($process.HasExited) { throw "Calendar closed before $case capture" }
                    if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                        $window = $automation::FromHandle($process.MainWindowHandle)
                        if ($window.Current.ProcessId -ne $process.Id) { throw 'Unexpected Calendar window' }
                        $caption = Find-Part $window 'month-0.caption'
                    }
                    if (!$caption) { Start-Sleep -Milliseconds 50 }
                } while (!$caption -and [DateTime]::UtcNow -lt $deadline)
                if (!$caption) { throw "Missing caption in $case" }

                if ($Touch) {
                    [void][CalendarTouch]::SetForegroundWindow($process.MainWindowHandle)
                    Test-CalendarTouch $window $case
                    [ordered]@{ style = $style; mode = $mode; case = $case; touched = $true }
                    continue
                }

                $statuses = $caption.FindAll($scope::Children, $statusCondition)
                if ($statuses.Count -ne 1) { throw "Expected one caption status in $case" }
                $month = $statuses[0]
                $before, $after = $cases[$case]
                if ($month.Current.Name -ne $before -or $month.Current.IsKeyboardFocusable) {
                    throw "Unexpected caption status in $case ($($month.Current.Name))"
                }
                $footer = Find-Part $window 'calendar-footer'
                $footerName = switch ($case) {
                    'static' { 'Exchange calendar' }
                    'custom-footer' { 'Market closed' }
                }
                if ($footerName) {
                    if (!$footer -or $footer.Current.ControlType -ne $statusType -or $footer.Current.IsKeyboardFocusable) {
                        throw "Missing readable, nonfocusable footer in $case"
                    }
                    $footerText = if ($case -eq 'custom-footer') {
                        $footer.FindFirst($scope::Descendants, $textCondition)
                    } else { $footer }
                    if (!$footerText -or $footerText.Current.Name -ne $footerName -or $footerText.Current.IsKeyboardFocusable) {
                        throw "Missing footer text in $case"
                    }
                } elseif ($footer) { throw "Unexpected footer in $case" }
                $id = $month.GetRuntimeId() -join ','
                $next = Find-Part $window 'next'
                $next.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
                $deadline = [DateTime]::UtcNow.AddSeconds(5)
                while ($month.Current.Name -ne $after -and [DateTime]::UtcNow -lt $deadline) {
                    Start-Sleep -Milliseconds 30
                }
                $following = $caption.FindFirst($scope::Children, $statusCondition)
                if (!$following -or $following.Current.Name -ne $after -or
                    ($following.GetRuntimeId() -join ',') -ne $id -or $following.Current.IsKeyboardFocusable) {
                    throw "Caption status did not update on its existing node in $case"
                }
                if ($case -eq 'custom-footer' -and $footerText.Current.Name -ne 'Market open') {
                    throw 'Authored footer text did not update on its existing node'
                }
                [ordered]@{ style = $style; mode = $mode; case = $case; before = $before; after = $after; stable = $true }
            } finally {
                if (!$process.HasExited) {
                    [void]$process.CloseMainWindow()
                    if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
                }
                $process.Dispose()
            }
        }
    }
}
ConvertTo-Json -InputObject @($results) -Depth 5
