param(
    [Parameter(Mandatory = $true)][string]$SurfaceExecutable,
    [Parameter(Mandatory = $true)][string]$GroupExecutable
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName WindowsBase
if (!('WindowsTouch' -as [type])) {
    Add-Type -Path (Join-Path $PSScriptRoot 'windows_touch.cs')
}
[WindowsTouch]::Initialize()

$element = [System.Windows.Automation.AutomationElement]
$descendants = [System.Windows.Automation.TreeScope]::Descendants
$togglePattern = [System.Windows.Automation.TogglePattern]::Pattern
$valuePattern = [System.Windows.Automation.ValuePattern]::Pattern
$fixture = Get-Content -LiteralPath tests/fixtures/checkbox-touch.json -Raw | ConvertFrom-Json -AsHashtable
$executables = @{
    surface = (Resolve-Path -LiteralPath $SurfaceExecutable).Path
    group = (Resolve-Path -LiteralPath $GroupExecutable).Path
}

function Find-CheckboxPart($Window, [string]$Id) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $Id)
    $Window.FindFirst($descendants, $condition)
}

function Read-TogglePattern($Control) {
    $pattern = $null
    if (!$Control -or !$Control.TryGetCurrentPattern($togglePattern, [ref]$pattern)) {
        throw 'Checkbox has no Windows TogglePattern'
    }
    return $pattern
}

function Invoke-FixtureTap($Process, [int]$X, [int]$Y) {
    $owner = $element::FromPoint([Windows.Point]::new($X, $Y))
    if ($owner.Current.ProcessId -ne $Process.Id -or
        [WindowsTouch]::GetForegroundWindow() -ne $Process.MainWindowHandle) {
        throw "Checkbox fixture does not own touch point $X $Y"
    }
    [WindowsTouch]::Tap($X, $Y)
}

function Measure-CheckboxTouch([string]$Style, [string]$Mode, [string]$Kind) {
    $start = [System.Diagnostics.ProcessStartInfo]::new($executables[$Kind])
    $start.WorkingDirectory = (Get-Location).Path
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    [void]$start.Environment.Remove('SHADCN_CHECKBOX_ARTIFACTS')
    [void]$start.Environment.Remove('SHADCN_CHECKBOX_GROUP_ARTIFACTS')
    $start.Environment['SHADCN_STYLE'] = $Style
    $start.Environment['SHADCN_MODE'] = $Mode
    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $config = $fixture[$Kind]
        $first = $null
        $deadline = [DateTime]::UtcNow.AddSeconds(10)
        do {
            $process.Refresh()
            if ($process.HasExited) { throw 'Checkbox fixture closed early' }
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $window = $element::FromHandle($process.MainWindowHandle)
                if ($window.Current.ProcessId -ne $process.Id) { throw 'Unexpected Checkbox window owner' }
                $first = Find-CheckboxPart $window $config.ids[0]
                if ($first) { break }
            }
            Start-Sleep -Milliseconds 50
        } while ([DateTime]::UtcNow -lt $deadline)
        if (!$first) { throw "Missing $Kind fixture for $Style $Mode" }

        [WindowsTouch]::ShowFixture($process.MainWindowHandle)
        $bounds = $first.Current.BoundingRectangle
        # Convert fixture logical points using the 16 px Checkbox UIA bounds.
        $scale = $bounds.Width / 16
        $originX = $bounds.X - $scale * $(if ($Kind -eq 'surface') { 56 } else { 24 })
        $originY = $bounds.Y - $scale * $(if ($Kind -eq 'surface') { 32 } else { 30 })
        if ([WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) {
            $blankX = [int]($originX + 6 * $scale)
            $blankY = [int]($originY + 20 * $scale)
            $background = $element::FromPoint([Windows.Point]::new($blankX, $blankY))
            if ($background.Current.ProcessId -ne $process.Id) { throw 'Checkbox fixture margin is covered' }
            [WindowsTouch]::Tap($blankX, $blankY)
        }

        $states = foreach ($step in $config.steps) {
            if ($step.Contains('point')) {
                Invoke-FixtureTap $process ($originX + $step.point[0] * $scale) ($originY + $step.point[1] * $scale)
            }
            if ($step.Contains('activate')) {
                (Read-TogglePattern (Find-CheckboxPart $window $step.activate)).Toggle()
            }
            if ($step.Contains('point') -or $step.Contains('activate')) { Start-Sleep -Milliseconds 140 }
            if ([WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) {
                throw 'Checkbox fixture lost foreground before its state was measured'
            }
            $checks = [System.Collections.Generic.List[string]]::new()
            $enabled = [System.Collections.Generic.List[bool]]::new()
            foreach ($id in $config.ids) {
                $control = Find-CheckboxPart $window $id
                if (!$control -or $control.Current.Name -cne $id) { throw "Missing named Checkbox $id" }
                $pattern = Read-TogglePattern $control
                $checks.Add($(switch ($pattern.Current.ToggleState.ToString()) {
                    'Off' { 'false' }
                    'On' { 'true' }
                    'Indeterminate' { 'mixed' }
                    default { throw "Unexpected ToggleState for $id" }
                }))
                $enabled.Add($control.Current.IsEnabled)
            }
            $changes = $null
            if ($Kind -eq 'surface') {
                $readout = Find-CheckboxPart $window 'changes'
                $value = $null
                if (!$readout.TryGetCurrentPattern($valuePattern, [ref]$value)) { throw 'Checkbox callback counter is missing' }
                $changes = ConvertFrom-Json -InputObject $value.Current.Value -NoEnumerate
            }
            [ordered]@{
                phase = $step.phase
                checked = $checks.ToArray()
                enabled = $enabled.ToArray()
                changes = $changes
            }
        }
        [ordered]@{ style = $Style; mode = $Mode; kind = $Kind; states = @($states) }
    } finally {
        if (!$process.HasExited) {
            [void]$process.CloseMainWindow()
            if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
        }
        $process.Dispose()
    }
}

$scenes = @(foreach ($style in 'nova', 'vega') {
    foreach ($mode in 'light', 'dark') {
        foreach ($kind in 'surface', 'group') { Measure-CheckboxTouch $style $mode $kind }
    }
})
$output = Join-Path (Get-Location) 'artifacts/native-checkbox-touch.json'
[System.IO.Directory]::CreateDirectory((Split-Path $output)) | Out-Null
[System.IO.File]::WriteAllText($output, ((ConvertTo-Json @{ scenes = $scenes } -Depth 8) + [Environment]::NewLine))
Write-Output "$($scenes.Count) Checkbox Windows touch and TogglePattern scenes"
