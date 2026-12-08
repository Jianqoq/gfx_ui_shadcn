param([Parameter(Mandatory = $true)][string]$Executable)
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
$exe = (Resolve-Path -LiteralPath $Executable).Path

function Find-ChartPart($Window, [string]$Id) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $Id)
    $Window.FindFirst($descendants, $condition)
}

function Measure-ChartTouch([string]$Profile, $Reference) {
    $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
    $start.WorkingDirectory = (Get-Location).Path
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    [void]$start.Environment.Remove('SHADCN_CAPTURE')
    $start.Environment['SHADCN_CHART'] = $Profile
    $start.Environment['SHADCN_CHART_KIND'] = [string]$Reference.kind
    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $chart = $null
        $deadline = [DateTime]::UtcNow.AddSeconds(10)
        do {
            $process.Refresh()
            if ($process.HasExited) { throw 'Chart fixture closed early' }
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $window = $element::FromHandle($process.MainWindowHandle)
                if ($window.Current.ProcessId -ne $process.Id) { throw 'Unexpected Chart window owner' }
                $chart = Find-ChartPart $window 'chart'
                if ($chart) { break }
            }
            Start-Sleep -Milliseconds 50
        } while ([DateTime]::UtcNow -lt $deadline)
        if (!$chart) { throw "Chart fixture did not expose the chart for $Profile $($Reference.kind)" }

        [WindowsTouch]::ShowFixture($process.MainWindowHandle)
        $bounds = $chart.Current.BoundingRectangle
        # A blank margin tap both activates the fixture and clears any prior mouse hover.
        $marginX = [int]($bounds.X - 12)
        $marginY = [int]($bounds.Y + 40)
        $margin = $element::FromPoint([Windows.Point]::new($marginX, $marginY))
        if ($margin.Current.ProcessId -ne $process.Id) { throw 'Chart fixture margin is covered' }
        [WindowsTouch]::Tap($marginX, $marginY)
        Start-Sleep -Milliseconds 100
        if (Find-ChartPart $window 'tip') { throw 'Chart unexpectedly shows a tooltip before touch' }

        $x = [int]($bounds.X + $Reference.pointer[0] - $Reference.idle.root.x)
        $y = [int]($bounds.Y + $Reference.pointer[1] - $Reference.idle.root.y)
        $xs = [int[]](0..12 | ForEach-Object { $x - (12 - $_) * 3 })
        $ys = [int[]](0..12 | ForEach-Object { $y })
        $hit = $element::FromPoint([Windows.Point]::new($xs[0], $ys[0]))
        if ($hit.Current.ProcessId -ne $process.Id -or
            [WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) {
            throw 'Chart fixture never acquired the foreground touch point'
        }
        [WindowsTouch]::Swipe($xs, $ys, -1)
        Start-Sleep -Milliseconds 220
        if ([WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) {
            throw 'Chart fixture lost foreground during touch input'
        }

        $tooltip = Find-ChartPart $window 'tip'
        $pattern = $null
        if (!$tooltip -or $tooltip.Current.Name -ne 'Chart tooltip' -or
            !$tooltip.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$pattern)) {
            throw "Chart tooltip has no named ValuePattern for $Profile $($Reference.kind)"
        }
        $value = $pattern.Current.Value
        if ($value -cne $Reference.touch.after -or !$pattern.Current.IsReadOnly) {
            throw "Unexpected Chart tooltip value or writeability for $Profile $($Reference.kind)"
        }
        [ordered]@{
            profile = $Profile
            kind = $Reference.kind
            name = $tooltip.Current.Name
            after = $value
            read_only = $pattern.Current.IsReadOnly
        }
    } finally {
        if (!$process.HasExited) {
            [void]$process.CloseMainWindow()
            if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
        }
        $process.Dispose()
    }
}

$scenes = foreach ($style in 'nova', 'vega') {
    foreach ($mode in 'light', 'dark') {
        foreach ($width in 360, 700) {
            $profile = "$style-$mode-$width"
            $records = Get-Content -LiteralPath "artifacts/browser-chart-$profile.json" -Raw | ConvertFrom-Json
            foreach ($reference in $records) {
                if (!$reference.touch.after) { throw 'Run reference/capture-chart.mjs --touch first' }
                Measure-ChartTouch $profile $reference
            }
            Write-Host "Verified Chart touch and Windows UIA for $profile"
        }
    }
}
$report = @( $scenes )
if ($report.Count -ne 56) { throw "Expected 56 touch states, measured $($report.Count)" }
[System.IO.File]::WriteAllText((Join-Path (Get-Location) 'artifacts/native-chart-touch.json'),
    ((ConvertTo-Json @{ scenes = $report } -Depth 8) + [Environment]::NewLine))
Write-Output "$($report.Count) native Chart touch and Windows UIA states"
