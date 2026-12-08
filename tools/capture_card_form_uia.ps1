param([Parameter(Mandatory = $true)][string]$Executable)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

$element = [System.Windows.Automation.AutomationElement]
$scope = [System.Windows.Automation.TreeScope]::Descendants
$invokePattern = [System.Windows.Automation.InvokePattern]::Pattern
$togglePattern = [System.Windows.Automation.TogglePattern]::Pattern
$valuePattern = [System.Windows.Automation.ValuePattern]::Pattern
$exe = (Resolve-Path -LiteralPath $Executable).Path
$expected = [ordered]@{
    name = @('Project name', 'ControlType.Edit')
    private = @('Keep project private', 'ControlType.CheckBox')
    notifications = @('Email notifications', 'ControlType.Button')
    save = @('Save changes', 'ControlType.Button')
    reset = @('Reset', 'ControlType.Button')
    size = @('Size', 'ControlType.Button')
    mode = @('Theme', 'ControlType.Button')
}

function Find-Control($window, [string]$id) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $id)
    return $window.FindFirst($scope, $condition)
}

function Read-Controls($window, [int]$owner) {
    $nodes = [ordered]@{}
    foreach ($id in $expected.Keys) {
        $control = Find-Control $window $id
        if (!$control -or $control.Current.ProcessId -ne $owner) { return }
        $current = $control.Current
        $reading = [ordered]@{
            name = $current.Name
            role = $current.ControlType.ProgrammaticName
            focusable = $current.IsKeyboardFocusable
            enabled = $current.IsEnabled
            left = $current.BoundingRectangle.Left
            runtime_id = $control.GetRuntimeId() -join ','
        }
        if ($id -eq 'name') {
            $reading.value = $control.GetCurrentPattern($valuePattern).Current.Value
        } elseif ($id -in 'private', 'notifications') {
            $reading.checked = $control.GetCurrentPattern($togglePattern).Current.ToggleState.ToString()
        }
        $nodes[$id] = $reading
    }
    return $nodes
}

function Wait-Controls($window, [int]$owner, [scriptblock]$condition) {
    $deadline = [DateTime]::UtcNow.AddSeconds(5)
    do {
        $nodes = Read-Controls $window $owner
        if ($nodes -and (& $condition $nodes)) { return $nodes }
        Start-Sleep -Milliseconds 50
    } while ([DateTime]::UtcNow -lt $deadline)
    throw 'Card Form did not publish the expected platform state'
}

function Assert-Controls($nodes, $prior) {
    foreach ($id in $expected.Keys) {
        $control = $nodes[$id]
        if ($control.name -ne $expected[$id][0] -or $control.role -ne $expected[$id][1]) {
            throw "Unexpected Card Form provider name or role for $id"
        }
        if ($prior -and $control.runtime_id -ne $prior[$id].runtime_id) {
            throw "Card Form changed provider identity for $id"
        }
        if ($control.focusable -ne $control.enabled -or (!$control.enabled -and $id -ne 'save')) {
            throw "Unexpected Card Form provider availability for $id"
        }
    }
}

$reports = New-Object System.Collections.Generic.List[object]
foreach ($style in 'nova', 'vega') {
    foreach ($mode in 'light', 'dark') {
        $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
        $start.WorkingDirectory = (Get-Location).Path
        $start.UseShellExecute = $false
        $start.CreateNoWindow = $true
        [void]$start.Environment.Remove('SHADCN_CAPTURE')
        $start.Environment['SHADCN_STYLE'] = $style
        $start.Environment['SHADCN_MODE'] = $mode
        $process = [System.Diagnostics.Process]::Start($start)
        try {
            $deadline = [DateTime]::UtcNow.AddSeconds(10)
            $window = $null
            do {
                $process.Refresh()
                if ($process.HasExited) { throw 'Card Form fixture closed early' }
                if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                    $window = $element::FromHandle($process.MainWindowHandle)
                    if ($window.Current.ProcessId -ne $process.Id) { throw 'Wrong Card Form fixture window' }
                    break
                }
                Start-Sleep -Milliseconds 50
            } while ([DateTime]::UtcNow -lt $deadline)
            if (!$window) { throw 'Card Form fixture did not open a window' }

            $initial = Wait-Controls $window $process.Id {
                param($nodes)
                $nodes.name.value -eq '' -and !$nodes.save.enabled -and
                    $nodes.private.checked -eq 'Off' -and $nodes.notifications.checked -eq 'Off'
            }
            Assert-Controls $initial $null
            (Find-Control $window 'name').GetCurrentPattern($valuePattern).SetValue('Atlas')
            (Find-Control $window 'private').GetCurrentPattern($togglePattern).Toggle()
            (Find-Control $window 'notifications').GetCurrentPattern($togglePattern).Toggle()
            $filled = Wait-Controls $window $process.Id {
                param($nodes)
                $nodes.name.value -eq 'Atlas' -and $nodes.save.enabled -and
                    $nodes.private.checked -eq 'On' -and $nodes.notifications.checked -eq 'On'
            }
            Assert-Controls $filled $initial

            (Find-Control $window 'size').GetCurrentPattern($invokePattern).Invoke()
            $small = Wait-Controls $window $process.Id {
                param($nodes)
                [Math]::Abs($nodes.name.left - $filled.name.left) -ge 1 -and
                    $nodes.name.value -eq 'Atlas' -and $nodes.save.enabled -and
                    $nodes.private.checked -eq 'On' -and $nodes.notifications.checked -eq 'On'
            }
            Assert-Controls $small $initial

            (Find-Control $window 'mode').GetCurrentPattern($invokePattern).Invoke()
            (Find-Control $window 'reset').GetCurrentPattern($invokePattern).Invoke()
            $reset = Wait-Controls $window $process.Id {
                param($nodes)
                $nodes.name.value -eq '' -and !$nodes.save.enabled -and
                    $nodes.private.checked -eq 'Off' -and $nodes.notifications.checked -eq 'Off'
            }
            Assert-Controls $reset $initial

            $labels = [ordered]@{}
            foreach ($id in $expected.Keys) {
                $labels[$id] = [ordered]@{name = $reset[$id].name; role = $reset[$id].role}
            }
            $reports.Add([ordered]@{
                style = $style
                initial_mode = $mode
                controls = $labels
                set_value_and_toggle = $true
                size_reflow = $true
                reset = $true
                stable_providers = $true
            })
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
