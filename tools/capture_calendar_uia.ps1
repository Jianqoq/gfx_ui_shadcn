param([Parameter(Mandatory = $true)][string]$Executable)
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

$cases = [ordered]@{
    single = @('October 2025', 'November 2025')
    dropdown = @('October 2025', 'November 2025')
    static = @('September 2025', 'October 2025')
    'custom-footer' = @('September 2025', 'October 2025')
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
