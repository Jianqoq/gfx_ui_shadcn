param([Parameter(Mandatory = $true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

$automation = [System.Windows.Automation.AutomationElement]
$descendants = [System.Windows.Automation.TreeScope]::Descendants
$children = [System.Windows.Automation.TreeScope]::Children
$labels = [ordered]@{
    'default-start-content' = 'default / start'
    'default-end-content' = 'default / end'
    'default-start-reactions' = '+2'
    'default-end-reactions' = '+2'
}
$reports = foreach ($style in 'nova', 'vega') {
    foreach ($mode in 'light', 'dark') {
        $start = [System.Diagnostics.ProcessStartInfo]::new()
        $start.FileName = (Resolve-Path -LiteralPath $Executable).Path
        $start.WorkingDirectory = (Get-Location).Path
        $start.UseShellExecute = $false
        $start.CreateNoWindow = $true
        [void]$start.Environment.Remove('SHADCN_CAPTURE')
        [void]$start.Environment.Remove('SHADCN_CAPTURE_BUBBLE_REACTION_PADDING')
        $start.Environment['SHADCN_STYLE'] = $style
        $start.Environment['SHADCN_MODE'] = $mode
        $process = [System.Diagnostics.Process]::Start($start)
        try {
            $deadline = [DateTime]::UtcNow.AddSeconds(10)
            do {
                $nodes = [ordered]@{}
                $process.Refresh()
                if ($process.HasExited) { throw 'Bubble fixture closed before capture' }
                if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                    $window = $automation::FromHandle($process.MainWindowHandle)
                    if ($window.Current.ProcessId -ne $process.Id) { throw 'Unexpected fixture owner' }
                    foreach ($id in $labels.Keys) {
                        $match = [System.Windows.Automation.PropertyCondition]::new($automation::AutomationIdProperty, $id)
                        $owner = $window.FindFirst($descendants, $match)
                        if (!$owner) { continue }
                        $text = [System.Windows.Automation.PropertyCondition]::new($automation::NameProperty, $labels[$id])
                        $node = $owner.FindFirst($children, $text)
                        if (!$node) { continue }
                        $current = $node.Current
                        $nodes[$id] = [ordered]@{
                            name = $current.Name
                            role = $current.ControlType.ProgrammaticName
                            focusable = $current.IsKeyboardFocusable
                            content = $current.IsContentElement
                        }
                    }
                }
                if ($nodes.Count -eq $labels.Count) { break }
                Start-Sleep -Milliseconds 50
            } while ([DateTime]::UtcNow -lt $deadline)
            foreach ($id in $labels.Keys) {
                $textNode = $nodes[$id]
                if (!$textNode -or $textNode.role -ne 'ControlType.Text' -or $textNode.focusable -or !$textNode.content) {
                    throw "Bubble text missing or interactive in UIA ($style/$mode/$id)"
                }
            }
            [ordered]@{ style = $style; mode = $mode; nodes = $nodes }
        } finally {
            if (!$process.HasExited) {
                [void]$process.CloseMainWindow()
                if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
            }
            $process.Dispose()
        }
    }
}
ConvertTo-Json $reports -Depth 6
