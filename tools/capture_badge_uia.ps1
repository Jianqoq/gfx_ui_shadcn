param([Parameter(Mandatory = $true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$element=[System.Windows.Automation.AutomationElement]
$scope=[System.Windows.Automation.TreeScope]::Descendants
$exe = (Resolve-Path -LiteralPath $Executable).Path
$reports=New-Object System.Collections.Generic.List[object]
$labels = [ordered]@{
    'plain-label' = 'Verified'
    'leading-label' = 'Verified'
    'placeholder-label' = 'Placeholder'
    'invalid-label' = 'Invalid'
}
$ids = @($labels.Keys) + @('link-default', 'custom')
foreach ($profile in @(@('nova','light'),@('nova','dark'),@('vega','light'),@('vega','dark'))) {
    $start=[System.Diagnostics.ProcessStartInfo]::new()
    $start.FileName=(Resolve-Path -LiteralPath $exe).Path
    $start.WorkingDirectory=(Get-Location).Path
    $start.UseShellExecute=$false
    $start.CreateNoWindow=$true
    [void]$start.Environment.Remove('SHADCN_CAPTURE')
    $start.Environment['SHADCN_STYLE']=$profile[0]
    $start.Environment['SHADCN_MODE']=$profile[1]
    $process=[System.Diagnostics.Process]::Start($start)
    try {
        $deadline=[DateTime]::UtcNow.AddSeconds(10)
        do {
            $nodes=[ordered]@{}
            $process.Refresh()
            if ($process.HasExited) { throw 'Badge scene closed too early' }
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $window=$element::FromHandle($process.MainWindowHandle)
                if ($window.Current.ProcessId -ne $process.Id) { throw 'Unexpected fixture owner' }
                foreach ($id in $ids) {
                    $condition=[System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty,$id)
                    $node=$window.FindFirst($scope,$condition)
                    if ($node -and $node.Current.ProcessId -eq $process.Id) {
                        $nodes[$id]=[ordered]@{
                            name=$node.Current.Name
                            role=$node.Current.ControlType.ProgrammaticName
                            focusable=$node.Current.IsKeyboardFocusable
                            enabled=$node.Current.IsEnabled
                            control=$node.Current.IsControlElement
                            content=$node.Current.IsContentElement
                        }
                    }
                }
            }
            if ($nodes.Count -eq $ids.Count) { break }
            Start-Sleep -Milliseconds 50
        } while ([DateTime]::UtcNow -lt $deadline)
        foreach ($id in $labels.Keys) {
            $label = $nodes[$id]
            if ($null -eq $label -or $label.role -ne 'ControlType.Text' -or $label.name -ne $labels[$id] -or $label.focusable) {
                throw "Badge label $id does not expose the expected static text in $($profile -join '/')"
            }
        }
        if ($nodes['link-default'].role -ne 'ControlType.Hyperlink' -or $nodes['link-default'].name -ne 'default' -or !$nodes['link-default'].focusable) {
            throw 'The Badge render link lost its accessible name, role or focus'
        }
        if ($nodes['custom'].role -ne 'ControlType.Button' -or $nodes['custom'].name -ne 'Custom button' -or !$nodes['custom'].focusable) {
            throw 'The Badge render button lost its accessible name, role or focus'
        }
        $reports.Add([ordered]@{style=$profile[0];mode=$profile[1];nodes=$nodes})
    } finally {
        if (!$process.HasExited) {
            [void]$process.CloseMainWindow()
            if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
        }
        $process.Dispose()
    }
}
ConvertTo-Json $reports -Depth 6
