param([Parameter(Mandatory=$true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -Path (Join-Path $PSScriptRoot 'windows_uia_properties.cs')

$element = [System.Windows.Automation.AutomationElement]
$toggle = [System.Windows.Automation.TogglePattern]
$invoke = [System.Windows.Automation.InvokePattern]
$scope = [System.Windows.Automation.TreeScope]::Descendants
$ids = @('direct', 'sibling', 'wrapped', 'implicit', 'named', 'adjacent', 'ordered', 'read-only', 'disabled')
$taskInfo = [System.Diagnostics.ProcessStartInfo]::new()
$taskInfo.FileName = (Resolve-Path -LiteralPath $Executable).Path
$taskInfo.WorkingDirectory = Split-Path -Parent $PSScriptRoot
$taskInfo.UseShellExecute = $false
$taskInfo.CreateNoWindow = $true
$taskProcess = [System.Diagnostics.Process]::Start($taskInfo)

function FindFixtureElement($window, [string]$id) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $id)
    $result = $window.FindAll($scope, $condition)
    if($result.Count -gt 1) { throw "Duplicate fixture ID $id" }
    if($result.Count -eq 0) { return $null }
    $ownerPid = $result[0].Current.ProcessId
    if(!$ownerPid) { return $null }
    if($ownerPid -ne $taskProcess.Id) { throw "Element $id belongs to process $ownerPid" }
    return $result[0]
}

function Snapshot($window) {
    $nodes = [ordered]@{}
    $platformProperties = @{}
    foreach($native in [ShadcnPlatformUia.Reader]::Read($taskProcess.MainWindowHandle, $taskProcess.Id)) {
        if($ids -contains $native['id']) { $platformProperties[$native['id']] = $native }
    }
    foreach($id in $ids) {
        $node = FindFixtureElement $window $id
        if(!$node) { throw "Missing fixture UIA element $id" }
        $pattern = $node.GetCurrentPattern($toggle::Pattern)
        $state = $pattern.Current.ToggleState
        if($state -eq [System.Windows.Automation.ToggleState]::Indeterminate) { throw "Unexpected indeterminate state for $id" }
        $nodes[$id] = [ordered]@{
            name = $node.Current.Name
            role = $node.Current.ControlType.ProgrammaticName
            localizedRole = $node.Current.LocalizedControlType
            ariaRole = $platformProperties[$id]['aria_role']
            ariaProperties = $platformProperties[$id]['aria_properties']
            enabled = $node.Current.IsEnabled
            focusable = $node.Current.IsKeyboardFocusable
            required = $node.Current.IsRequiredForForm
            checked = ($state -eq [System.Windows.Automation.ToggleState]::On)
            identity = @($node.GetRuntimeId()) -join '.'
        }
    }
    return $nodes
}

function WaitForSnapshot($window, [scriptblock]$ready) {
    $until = [DateTime]::UtcNow.AddSeconds(4)
    do {
        $snapshot = Snapshot $window
        if (& $ready $snapshot) { return $snapshot }
        Start-Sleep -Milliseconds 25
    } while([DateTime]::UtcNow -lt $until)
    return $snapshot
}

function Toggle($window, [string]$id) {
    $node = FindFixtureElement $window $id
    $pattern = $node.GetCurrentPattern($toggle::Pattern)
    try {
        $pattern.Toggle()
        return 'accepted'
    } catch {
        $errorValue = $_.Exception
        while($errorValue.InnerException) { $errorValue = $errorValue.InnerException }
        if($errorValue -is [System.Windows.Automation.ElementNotEnabledException]) { return 'disabled' }
        throw
    }
}

try {
    $window = $null
    $until = [DateTime]::UtcNow.AddSeconds(10)
    do {
        $taskProcess.Refresh()
        if($taskProcess.HasExited) { throw 'Owned fixture exited before UIA observation' }
        if($taskProcess.MainWindowHandle -ne [IntPtr]::Zero) {
            $window = $element::FromHandle($taskProcess.MainWindowHandle)
            if($window.Current.ProcessId -ne $taskProcess.Id) { throw 'Window belongs to another process' }
            if(FindFixtureElement $window 'update') { break }
        }
        Start-Sleep -Milliseconds 50
    } while([DateTime]::UtcNow -lt $until)
    if(!$window) { throw 'Owned native window is unavailable' }

    $phases = [ordered]@{initial = Snapshot $window}
    $actions = [ordered]@{}
    foreach($id in $ids) {
        $actions[$id] = Toggle $window $id
    }
    $phases.toggled = WaitForSnapshot $window {
        param($nodes)
        $nodes.direct.checked -and $nodes.sibling.checked -and $nodes.wrapped.checked -and
            $nodes.implicit.checked -and $nodes.named.checked -and $nodes.adjacent.checked -and $nodes.ordered.checked
    }
    (FindFixtureElement $window 'update').GetCurrentPattern($invoke::Pattern).Invoke()
    $phases.updated = WaitForSnapshot $window {
        param($nodes)
        !$nodes.direct.enabled -and $nodes.sibling.required -and $nodes.wrapped.name -eq 'Saved archive' -and $nodes.sibling.name -eq 'Auto sync Backup sync' -and
            $nodes.implicit.name -eq 'Local storage Device backup privacy'
    }
    $actions.updated = Toggle $window 'direct'
    $phases.blocked = Snapshot $window
    $labelActivation = @(foreach ($id in @('earlier-adjacent-label', 'adjacent-label')) {
        $previous = (Snapshot $window).adjacent.checked
        (FindFixtureElement $window $id).GetCurrentPattern($invoke::Pattern).Invoke()
        $state = (WaitForSnapshot $window { param($nodes) $nodes.adjacent.checked -ne $previous }).adjacent
        [ordered]@{id=$id; checked=$state.checked; name=$state.name}
    })
    $labelVisibility = @(foreach ($expected in @($false, $true)) {
        (FindFixtureElement $window 'toggle-label-display').GetCurrentPattern($invoke::Pattern).Invoke()
        $deadline = [DateTime]::UtcNow.AddSeconds(4)
        do {
            $visible = [bool](FindFixtureElement $window 'adjacent-label')
            if ($visible -eq $expected) { break }
            Start-Sleep -Milliseconds 25
        } while ([DateTime]::UtcNow -lt $deadline)
        if ($visible -ne $expected) { throw 'Expected Label visibility was not published' }
        $snapshot = Snapshot $window
        $state = $snapshot.adjacent
        if ($state.identity -ne $phases.initial.adjacent.identity) { throw 'Label visibility replaced the Switch' }
        [ordered]@{visible=$visible;name=$state.name;checked=$state.checked;hostName=$snapshot.sibling.name}
    })
    $explicitLabelReferences = @(foreach ($phase in @('explicit', 'missing', 'empty', 'automatic')) {
        $cycle = FindFixtureElement $window 'cycle-label-reference'
        $cycle.GetCurrentPattern($invoke::Pattern).Invoke()
        $deadline = [DateTime]::UtcNow.AddSeconds(4)
        do {
            $current = (FindFixtureElement $window 'cycle-label-reference').Current.Name
            if ($current -eq $phase) { break }
            Start-Sleep -Milliseconds 25
        } while ([DateTime]::UtcNow -lt $deadline)
        if ($current -ne $phase) { throw "Expected authored label reference phase $phase, got $current" }
        $state = (Snapshot $window).ordered
        if ($state.identity -ne $phases.initial.ordered.identity) { throw 'Changing an explicit label reference replaced the Switch' }
        [ordered]@{phase=$phase;name=$state.name;checked=$state.checked}
    })
    [ordered]@{
        phases=$phases;actions=$actions;labelActivation=$labelActivation;labelVisibility=$labelVisibility
        explicitLabelReferences=$explicitLabelReferences
    } | ConvertTo-Json -Depth 10
} finally {
    if(!$taskProcess.HasExited) {
        $taskProcess.CloseMainWindow() | Out-Null
        if(!$taskProcess.WaitForExit(5000)) { Stop-Process -Id $taskProcess.Id }
    }
}
