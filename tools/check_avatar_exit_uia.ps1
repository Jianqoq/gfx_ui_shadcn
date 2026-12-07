param(
    [Parameter(Mandatory)][string]$Executable,
    [Parameter(Mandatory)][string]$Output
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

$element = [System.Windows.Automation.AutomationElement]
$scope = [System.Windows.Automation.TreeScope]::Descendants
$invoke = [System.Windows.Automation.InvokePattern]

function Find-FixtureNode($Window, $Property, [string]$Value) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($Property, $Value)
    $Window.FindFirst($scope, $condition)
}

function Wait-FixtureNode($Window, $Property, [string]$Value, [bool]$Present, [int]$TimeoutMs) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    do {
        $node = Find-FixtureNode $Window $Property $Value
        if ([bool]$node -eq $Present) { return $node }
        Start-Sleep -Milliseconds 15
    } while ($clock.ElapsedMilliseconds -lt $TimeoutMs)
    throw "Unexpected UI Automation presence for '$Value' (expected present: $Present)"
}

function Find-FixtureWindow($Process) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    do {
        $Process.Refresh()
        if ($Process.HasExited) { throw 'Avatar fixture closed before UI Automation discovery' }
        if ($Process.MainWindowHandle -ne [IntPtr]::Zero) {
            $window = $element::FromHandle($Process.MainWindowHandle)
            if ($window.Current.ProcessId -ne $Process.Id) { throw 'Unexpected Avatar window owner' }
            return $window
        }
        Start-Sleep -Milliseconds 30
    } while ($clock.ElapsedMilliseconds -lt 10000)
    throw 'Avatar fixture did not open a window'
}

$root = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path -LiteralPath $Executable).Path
$idProperty = $element::AutomationIdProperty
$nameProperty = $element::NameProperty
$reports = foreach ($style in @('nova', 'vega')) {
    foreach ($mode in @('light', 'dark')) {
        $start = [Diagnostics.ProcessStartInfo]::new($exe)
        $start.WorkingDirectory = $root
        $start.UseShellExecute = $false
        $start.CreateNoWindow = $true
        $start.Environment['SHADCN_STYLE'] = $style
        $start.Environment['SHADCN_MODE'] = $mode
        $null = $start.Environment.Remove('SHADCN_CAPTURE')
        $process = [Diagnostics.Process]::Start($start)
        try {
            $window = Find-FixtureWindow $process
            $portrait = Wait-FixtureNode $window $idProperty 'portrait' $true 3000
            $originalId = $portrait.GetRuntimeId() -join ','
            $button = Wait-FixtureNode $window $idProperty 'change-source' $true 3000
            $change = $button.GetCurrentPattern($invoke::Pattern)
            Start-Sleep -Milliseconds 900

            $exit = [Diagnostics.Stopwatch]::StartNew()
            $change.Invoke()
            $null = Wait-FixtureNode $window $idProperty 'avatar-motion-fallback' $true 700
            $null = Wait-FixtureNode $window $nameProperty 'AL' $true 700
            $retained = Find-FixtureNode $window $idProperty 'portrait'
            $sampleMs = $exit.ElapsedMilliseconds
            if ($sampleMs -ge 760) { throw 'UI Automation sample arrived too late for the 800 ms exit' }
            if (!$retained -or ($retained.GetRuntimeId() -join ',') -cne $originalId -or
                $retained.Current.Name -cne 'Portrait' -or
                $retained.Current.ControlType.ProgrammaticName -cne 'ControlType.Image') {
                throw 'The exiting portrait must keep its accessible image role, name and runtime ID'
            }
            $action = $null
            if ($retained.Current.IsKeyboardFocusable -or $retained.TryGetCurrentPattern($invoke::Pattern, [ref]$action)) {
                throw 'The exiting portrait must remain passive'
            }

            $change.Invoke()
            $null = Wait-FixtureNode $window $idProperty 'avatar-motion-fallback' $false 1500
            $resumed = Wait-FixtureNode $window $idProperty 'portrait' $true 1500
            if (($resumed.GetRuntimeId() -join ',') -cne $originalId) {
                throw 'Reversal must preserve the portrait runtime ID'
            }
            Start-Sleep -Milliseconds 900

            $change.Invoke()
            $null = Wait-FixtureNode $window $nameProperty 'AL' $true 700
            $null = Wait-FixtureNode $window $idProperty 'portrait' $false 1500
            $null = Wait-FixtureNode $window $nameProperty 'AL' $true 700
            [ordered]@{
                style = $style
                mode = $mode
                exitSampleMs = $sampleMs
                retainedImageAndFallback = $true
                reversedSameRuntimeId = $true
                removedImageAfterExit = $true
            }
        } finally {
            if (!$process.HasExited) {
                $null = $process.CloseMainWindow()
                if (!$process.WaitForExit(2000)) { $process.Kill() }
            }
            $process.Dispose()
        }
    }
}

ConvertTo-Json -InputObject @($reports) | Set-Content -LiteralPath $Output -Encoding utf8
Write-Output "Avatar UI Automation: $(@($reports).Count) profiles passed"
