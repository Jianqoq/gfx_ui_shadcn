param([Parameter(Mandatory = $true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

$element = [System.Windows.Automation.AutomationElement]
$toggle = [System.Windows.Automation.TogglePattern]
$invoke = [System.Windows.Automation.InvokePattern]
$scope = [System.Windows.Automation.TreeScope]::Descendants
$ids = @('controlled', 'uncontrolled', 'custom', 'veto', 'disabled')

$start = [System.Diagnostics.ProcessStartInfo]::new()
$start.FileName = (Resolve-Path -LiteralPath $Executable).Path
$start.WorkingDirectory = Split-Path -Parent $PSScriptRoot
$start.UseShellExecute = $false
$start.CreateNoWindow = $true
$process = [System.Diagnostics.Process]::Start($start)

function FindNode([string]$id) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $id)
    $result = $window.FindAll($scope, $condition)
    if ($result.Count -eq 0) { return $null }
    if ($result.Count -ne 1 -or $result[0].Current.ProcessId -ne $process.Id) { throw "Invalid UIA node $id" }
    return $result[0]
}

function ReadState {
    $nodes = [ordered]@{}
    foreach ($id in $ids) {
        $node = FindNode $id
        $pattern = $node.GetCurrentPattern($toggle::Pattern)
        $state = $pattern.Current.ToggleState
        if ($state -eq [System.Windows.Automation.ToggleState]::Indeterminate) {
            throw "Unexpected mixed pressure for $id"
        }
        $nodes[$id] = [ordered]@{
            name = $node.Current.Name
            role = $node.Current.ControlType.ProgrammaticName
            enabled = $node.Current.IsEnabled
            focusable = $node.Current.IsKeyboardFocusable
            pressed = ($state -eq [System.Windows.Automation.ToggleState]::On)
            identity = $node.GetRuntimeId() -join '.'
        }
    }
    $trace = FindNode 'trace'
    return [ordered]@{nodes = $nodes; trace = $trace.Current.Name}
}

function WaitForState([scriptblock]$predicate) {
    $until = [DateTime]::UtcNow.AddSeconds(4)
    do {
        $state = ReadState
        if (& $predicate $state) { return $state }
        Start-Sleep -Milliseconds 25
    } while ([DateTime]::UtcNow -lt $until)
    throw "The Toggle UIA fixture did not settle: $($state | ConvertTo-Json -Depth 5 -Compress)"
}

function ToggleNode([string]$id) {
    $node = FindNode $id
    try {
        $node.GetCurrentPattern($toggle::Pattern).Toggle()
        return 'accepted'
    } catch {
        $errorValue = $_.Exception
        while ($errorValue.InnerException) { $errorValue = $errorValue.InnerException }
        if ($errorValue -is [System.Windows.Automation.ElementNotEnabledException]) { return 'disabled' }
        throw
    }
}

try {
    $window = $null
    $until = [DateTime]::UtcNow.AddSeconds(10)
    do {
        $process.Refresh()
        if ($process.HasExited) { throw 'The native fixture exited before UIA discovery' }
        if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
            $window = $element::FromHandle($process.MainWindowHandle)
            if ($window.Current.ProcessId -ne $process.Id) { throw 'The discovered window belongs to another process' }
            if (FindNode 'trace') { break }
        }
        Start-Sleep -Milliseconds 50
    } while ([DateTime]::UtcNow -lt $until)
    if (!$window -or !(FindNode 'trace')) { throw 'The owned Toggle fixture is unavailable' }

    $phases = [ordered]@{initial = ReadState}
    $actions = [ordered]@{}
    $count = 0
    foreach ($step in @(
        @('request-on', 'controlled'), @('request-on-again', 'controlled'),
        @('uncontrolled-on', 'uncontrolled'), @('custom-on', 'custom'), @('veto', 'veto'),
        @('published', 'publish'), @('request-off', 'controlled'),
        @('disabled', 'disable')
    )) {
        $phase, $id = $step
        if ($id -eq 'publish') {
            (FindNode $id).GetCurrentPattern($invoke::Pattern).Invoke()
            $phases[$phase] = WaitForState { param($state) $state.nodes.controlled.pressed }
        } elseif ($id -eq 'disable') {
            (FindNode $id).GetCurrentPattern($invoke::Pattern).Invoke()
            $phases[$phase] = WaitForState { param($state) !$state.nodes.controlled.enabled -and !$state.nodes.custom.enabled }
        } else {
            $actions[$phase] = ToggleNode $id
            $count += 1
            $phases[$phase] = WaitForState {
                param($state)
                $hasEvent = @($state.trace -split ' ').Count -eq $count -and $state.trace -ne 'Ready'
                $hasEvent -and ($id -notin @('uncontrolled', 'custom') -or $state.nodes[$id].pressed)
            }
        }
    }
    foreach ($id in @('controlled', 'custom', 'disabled')) {
        $actions['blocked-' + $id] = ToggleNode $id
    }
    $phases.blocked = ReadState
    [ordered]@{phases = $phases; actions = $actions} | ConvertTo-Json -Depth 8
} finally {
    if (!$process.HasExited) {
        $null = $process.CloseMainWindow()
        if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
    }
    $process.Dispose()
}
