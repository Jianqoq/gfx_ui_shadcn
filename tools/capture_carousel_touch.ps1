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
$scope = [System.Windows.Automation.TreeScope]::Descendants
$executablePath = (Resolve-Path -LiteralPath $Executable).Path

function Find-Part($Window, [string]$Id) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $Id)
    $Window.FindFirst($scope, $condition)
}

function Invoke-CarouselSwipe([string]$Style, [string]$Mode, [string]$Kind, [string]$Phase) {
    $start = [System.Diagnostics.ProcessStartInfo]::new($executablePath)
    $start.WorkingDirectory = (Get-Location).Path
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    [void]$start.Environment.Remove('SHADCN_CAPTURE')
    $start.Environment['SHADCN_STYLE'] = $Style
    $start.Environment['SHADCN_MODE'] = $Mode
    $start.Environment['SHADCN_CASE'] = $Kind
    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $window = $null
        $region = $null
        $surface = $null
        $previous = $null
        $slide = $null
        $deadline = [DateTime]::UtcNow.AddSeconds(10)
        do {
            $process.Refresh()
            if ($process.HasExited) { throw 'Carousel fixture exited early' }
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $window = $element::FromHandle($process.MainWindowHandle)
                if ($window.Current.ProcessId -ne $process.Id) { throw 'Unexpected Carousel fixture process' }
                $region = Find-Part $window 'carousel'
                $surfaceId = if ($Kind -eq 'editable') { 'carousel-editor' } else { 'carousel-viewport' }
                $surface = Find-Part $window $surfaceId
                $previous = Find-Part $window 'carousel-previous'
                $slide = Find-Part $window 'slide-0'
                if ($region -and $surface -and $previous -and $slide) { break }
            }
            Start-Sleep -Milliseconds 50
        } while ([DateTime]::UtcNow -lt $deadline)
        if (!$region -or !$surface -or !$previous -or !$slide -or $previous.Current.IsEnabled) {
            throw "Missing initial Carousel providers for $Style $Mode $Kind"
        }
        if ($region.Current.Name -ne 'Slide gallery' -or $slide.Current.Name -ne 'Slide 1') {
            throw 'Carousel provider names changed'
        }
        if ($Kind -eq 'editable' -and $surface.Current.Name -ne 'Edit slide') {
            throw 'Carousel editor name changed'
        }

        $roles = @($region.Current.LocalizedControlType, $slide.Current.LocalizedControlType)
        if (($roles -join ',') -ne 'carousel,slide') {
            throw "Unexpected Windows Carousel role descriptions ($($roles -join ', '))"
        }
        [WindowsTouch]::ShowFixture($process.MainWindowHandle)
        if ([WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) {
            # Win32 can decline foreground requests from a background test launcher.
            # Activate only our fixture, using its blank left margin.
            $client = $window.Current.BoundingRectangle
            $focusX = [int]($client.X + 20)
            $focusY = [int]($client.Y + 75)
            $background = $element::FromPoint([Windows.Point]::new($focusX, $focusY))
            if ($background.Current.ProcessId -eq $process.Id) {
                [WindowsTouch]::Tap($focusX, $focusY)
            }
        }
        $bounds = $surface.Current.BoundingRectangle
        $vertical = $Kind -eq 'vertical'
        $origin = if ($vertical) { $bounds.Y } else { $bounds.X }
        $crossOrigin = if ($vertical) { $bounds.X } else { $bounds.Y }
        $length = if ($vertical) { $bounds.Height } else { $bounds.Width }
        $crossLength = if ($vertical) { $bounds.Width } else { $bounds.Height }
        $crossFirst = $Phase -eq 'cross-first'
        $overlap = $Phase -eq 'overlap'
        $steps = if ($overlap) { 24 } else { 12 }
        $secondContact = if ($overlap) { 14 } else { -1 }
        $xs = [int[]]::new($steps + 1)
        $ys = [int[]]::new($steps + 1)
        for ($i = 0; $i -le $steps; $i++) {
            $main = $origin + $length * 0.82
            $cross = $crossOrigin + $crossLength * 0.28
            if ($crossFirst -and $i -le 3) {
                $main -= $length * 0.012 * $i
                $cross += $crossLength * 0.12 * $i
            } else {
                $progress = if ($overlap -and $i -lt 3) { 0.13 * $i / 3.0 }
                    elseif ($overlap) { 0.13 + 0.87 * [Math]::Max(0, $i - $secondContact) / ($steps - $secondContact) }
                    elseif ($crossFirst) { ($i - 3) / 9.0 }
                    else { $i / $steps }
                $main -= $length * 0.67 * $progress
                if ($crossFirst) { $cross += $crossLength * 0.36 }
            }
            $xs[$i] = if ($vertical) { [int]$cross } else { [int]$main }
            $ys[$i] = if ($vertical) { [int]$main } else { [int]$cross }
        }
        $deadline = [DateTime]::UtcNow.AddSeconds(5)
        do {
            $hit = $element::FromPoint([Windows.Point]::new($xs[0], $ys[0]))
            $ready = $hit.Current.ProcessId -eq $process.Id -and
                [WindowsTouch]::GetForegroundWindow() -eq $process.MainWindowHandle
            if (!$ready) { Start-Sleep -Milliseconds 40 }
        } while (!$ready -and [DateTime]::UtcNow -lt $deadline)
        if (!$ready) { throw 'Carousel fixture never owned the foreground touch point' }
        [WindowsTouch]::Swipe($xs, $ys, $secondContact)
        Start-Sleep -Milliseconds 850
        if ([WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) {
            throw 'Carousel fixture lost foreground during touch input'
        }
        $advanced = (Find-Part $window 'carousel-previous').Current.IsEnabled
        if ($advanced -ne ($Phase -eq 'main')) {
            throw "Unexpected native Carousel navigation for $Style $Mode $Kind $Phase ($advanced)"
        }
        [ordered]@{ phase = $Phase; state = [ordered]@{ advanced = $advanced; roles = $roles } }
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
        foreach ($kind in 'horizontal', 'vertical', 'editable') {
            $phases = if ($kind -eq 'editable') { @('editable') } else { @('main', 'cross-first', 'overlap') }
            $states = @(foreach ($phase in $phases) { Invoke-CarouselSwipe $style $mode $kind $phase })
            [ordered]@{ style = $style; mode = $mode; kind = $kind; phases = $states }
        }
    }
}
$artifact = Join-Path (Get-Location) 'artifacts/native-carousel-touch.json'
[System.IO.Directory]::CreateDirectory((Split-Path $artifact)) | Out-Null
[System.IO.File]::WriteAllText($artifact, ((ConvertTo-Json @{ scenes = @($scenes) } -Depth 8) + [Environment]::NewLine))
Write-Output "$(@($scenes).Count) native Carousel touch scenes and $(@($scenes.phases).Count) states"
