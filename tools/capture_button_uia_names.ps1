param([Parameter(Mandatory = $true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

$element = [System.Windows.Automation.AutomationElement]
$scope = [System.Windows.Automation.TreeScope]::Descendants
$ids = @('native', 'link', 'custom')
$start = [System.Diagnostics.ProcessStartInfo]::new()
$start.FileName = (Resolve-Path -LiteralPath $Executable).Path
$start.WorkingDirectory = Split-Path -Parent $PSScriptRoot
$start.UseShellExecute = $false
$start.CreateNoWindow = $true
$start.Environment['SHADCN_BUTTON_UIA'] = '1'
$process = [System.Diagnostics.Process]::Start($start)

try {
    $deadline = [DateTime]::UtcNow.AddSeconds(10)
    do {
        $nodes = [ordered]@{}
        $process.Refresh()
        if ($process.HasExited) { throw 'The Button fixture exited before UIA discovery' }
        if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
            $window = $element::FromHandle($process.MainWindowHandle)
            if ($window.Current.ProcessId -ne $process.Id) { throw 'Unexpected window owner' }
            foreach ($id in $ids) {
                $condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $id)
                $node = $window.FindFirst($scope, $condition)
                if ($node -and $node.Current.ProcessId -eq $process.Id) {
                    $nodes[$id] = [ordered]@{
                        name = $node.Current.Name
                        role = $node.Current.ControlType.ProgrammaticName
                    }
                }
            }
            if ($nodes.Count -eq $ids.Count) {
                $nodes | ConvertTo-Json -Depth 3
                return
            }
        }
        Start-Sleep -Milliseconds 50
    } while ([DateTime]::UtcNow -lt $deadline)
    throw 'The native Button controls did not enter the UIA tree'
} finally {
    if (!$process.HasExited) {
        $null = $process.CloseMainWindow()
        if (!$process.WaitForExit(2500)) {
            $process.Kill()
            $process.WaitForExit()
        }
    }
    $process.Dispose()
}
