param(
    [Parameter(Mandatory = $true)][string]$Executable,
    [string[]]$Profiles
)
$ErrorActionPreference = 'Stop'
if (!$Profiles) {
    $Profiles = @(foreach ($style in 'nova', 'vega') {
        foreach ($mode in 'light', 'dark') {
            foreach ($direction in 'down', 'up', 'left', 'right', 'snap', 'nested') { "$style-$mode-$direction" }
        }
    })
}
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName WindowsBase
if (!('WindowsTouch' -as [type])) { Add-Type -Path (Join-Path $PSScriptRoot 'windows_touch.cs') }
[WindowsTouch]::Initialize()
$element = [System.Windows.Automation.AutomationElement]
$descendants = [System.Windows.Automation.TreeScope]::Descendants
$exe = (Resolve-Path -LiteralPath $Executable).Path
$exeHash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()

function Find-DrawerPart($Window, [string]$Id) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $Id)
    $Window.FindFirst($descendants, $condition)
}

function Wait-DrawerCondition([scriptblock]$Read, [string]$Description) {
    $deadline = [DateTime]::UtcNow.AddSeconds(4)
    do {
        $result = & $Read
        if ($result) { return $result }
        Start-Sleep -Milliseconds 30
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Timed out waiting for $Description"
}

function Assert-Target($Process, [int]$X, [int]$Y) {
    Wait-DrawerCondition {
        $hit = $element::FromPoint([Windows.Point]::new($X, $Y))
        $hit.Current.ProcessId -eq $Process.Id -and [WindowsTouch]::GetForegroundWindow() -eq $Process.MainWindowHandle
    } 'the Drawer fixture to own the touch point' | Out-Null
}

function Invoke-DrawerTap($Process, $Window, [string]$Id) {
    $target = Wait-DrawerCondition { Find-DrawerPart $Window $Id } "the Drawer $Id target"
    $bounds = $target.Current.BoundingRectangle
    $x = [int]($bounds.X + $bounds.Width / 2)
    $y = [int]($bounds.Y + $bounds.Height / 2)
    Assert-Target $Process $x $y
    [WindowsTouch]::Tap($x, $y)
}

function Wait-DrawerFocus($Process, [string]$Id) {
    Wait-DrawerCondition {
        $focus = $element::FocusedElement.Current
        $focus.ProcessId -eq $Process.Id -and $focus.AutomationId -ceq $Id
    } "Drawer focus on $Id" | Out-Null
}

function Invoke-DrawerSwipe($Process, $Window, [string]$Popup, [string]$Direction, [int]$Distance, [int]$SecondContactStep = -1) {
    $popupNode = Find-DrawerPart $Window $Popup
    $base = $popupNode.Current.BoundingRectangle
    $scale = [WindowsTouch]::GetDpiForWindow($Process.MainWindowHandle) / 96.0
    $inset = 6 * $scale
    $travel = $Distance * $scale
    $x = $base.X + $base.Width / 2
    $y = $base.Y + $base.Height / 2
    $dx = 0
    $dy = 0
    switch ($Direction) {
        'down' { $y = $base.Y + $inset; $dy = $travel }
        'up' { $y = $base.Bottom - $inset; $dy = -$travel }
        'left' { $x = $base.Right - $inset; $dx = -$travel }
        'right' { $x = $base.X + $inset; $dx = $travel }
        default { throw "Invalid Drawer direction $Direction" }
    }
    $xs = [int[]]@(0..12 | ForEach-Object { [int]($x + $dx * $_ / 12) })
    $ys = [int[]]@(0..12 | ForEach-Object { [int]($y + $dy * $_ / 12) })
    Assert-Target $Process $xs[0] $ys[0]
    $reading = [pscustomobject]@{ Delta = 0.0 }
    [WindowsTouch]::Swipe($xs, $ys, $SecondContactStep, [Action]{
        $during = $popupNode.Current.BoundingRectangle
        $reading.Delta = if ($dx) { $during.X - $base.X } else { $during.Y - $base.Y }
    })
    $pixelTarget = if ($dx) { $xs[-1] - $xs[0] } else { $ys[-1] - $ys[0] }
    if ($SecondContactStep -lt 0 -and [math]::Abs($reading.Delta - $pixelTarget) -gt 2) {
        throw "Drawer $Popup followed touch by $($reading.Delta) px while contact was held, expected $pixelTarget px"
    }
    if ($SecondContactStep -gt 0 -and [math]::Abs($reading.Delta) -gt 2) {
        throw "Drawer $Popup did not settle when a second finger cancelled the swipe"
    }
    $base
}

function Measure-DrawerTouch([string]$Profile) {
    $style, $mode, $scene = $Profile -split '-', 3
    $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
    $start.WorkingDirectory = (Get-Location).Path
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    foreach ($name in 'SHADCN_CAPTURE', 'SHADCN_MOTION') { [void]$start.Environment.Remove($name) }
    $start.Environment['SHADCN_STYLE'] = $style
    $start.Environment['SHADCN_MODE'] = $mode
    $start.Environment['SHADCN_CASE'] = $scene
    $start.Environment['SHADCN_DRAWER_INSTANT'] = '1'
    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $window = Wait-DrawerCondition {
            $process.Refresh()
            if ($process.HasExited) { throw "Drawer fixture exited with code $($process.ExitCode)" }
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $root = $element::FromHandle($process.MainWindowHandle)
                if ($root.Current.ProcessId -ne $process.Id) { throw 'Unexpected Drawer fixture owner' }
                if (Find-DrawerPart $root 'trigger') { $root }
            }
        } 'the Drawer opener'
        [WindowsTouch]::ShowFixture($process.MainWindowHandle)
        (Find-DrawerPart $window 'trigger').SetFocus()
        Wait-DrawerFocus $process 'trigger'
        Invoke-DrawerTap $process $window 'trigger'
        Wait-DrawerFocus $process 'popup'
        $popup = Find-DrawerPart $window 'popup'
        if ($popup.Current.Name -cne 'Replay settings') { throw 'The Drawer accessible name is missing' }
        # The pre-fix executable opens with the production transition enabled.
        Start-Sleep -Milliseconds 460
        $states = @([ordered]@{ operation = 'open'; focus = 'popup' })
        $interrupted = $false

        if ($scene -eq 'snap') {
            $base = Invoke-DrawerSwipe $process $window 'popup' 'down' -175
            Wait-DrawerCondition {
                $offset = $base.Y - (Find-DrawerPart $window 'popup').Current.BoundingRectangle.Y
                $scale = [WindowsTouch]::GetDpiForWindow($process.MainWindowHandle) / 96.0
                [math]::Abs($offset - 173.6 * $scale) -lt 2
            } 'the next snap point' | Out-Null
            $states += [ordered]@{ operation = 'snap'; selected = 0.56 }
            # Go to the fully revealed stop so the footer is reachable by touch.
            $base = Invoke-DrawerSwipe $process $window 'popup' 'down' -138
            Wait-DrawerCondition {
                $offset = $base.Y - (Find-DrawerPart $window 'popup').Current.BoundingRectangle.Y
                $scale = [WindowsTouch]::GetDpiForWindow($process.MainWindowHandle) / 96.0
                [math]::Abs($offset - 176.8 * $scale) -lt 2
            } 'the fully revealed snap point' | Out-Null
            $states += [ordered]@{ operation = 'snap-full'; selected = 1 }
        } elseif ($scene -eq 'nested') {
            Invoke-DrawerTap $process $window 'nested-trigger'
            Wait-DrawerFocus $process 'nested-popup'
            $states += [ordered]@{ operation = 'nested'; focus = 'nested-popup' }
            Invoke-DrawerSwipe $process $window 'nested-popup' 'down' 228 | Out-Null
            Wait-DrawerCondition { !(Find-DrawerPart $window 'nested-popup') } 'nested Drawer swipe dismissal' | Out-Null
            Wait-DrawerFocus $process 'nested-trigger'
            $states += [ordered]@{ operation = 'nested-dismiss'; focus = 'nested-trigger' }
        } else {
            $base = Invoke-DrawerSwipe $process $window 'popup' $scene 48
            Wait-DrawerCondition { (Find-DrawerPart $window 'popup').Current.BoundingRectangle -eq $base } 'small swipe rebound' | Out-Null
            $states += [ordered]@{ operation = 'rebound'; open = $true }
            $dismiss = if ($scene -eq 'left') { 276 } elseif ($scene -eq 'right') { 246 } else { 162 }
            if ($scene -eq 'down') {
                Invoke-DrawerSwipe $process $window 'popup' $scene $dismiss 5 | Out-Null
                Wait-DrawerCondition { (Find-DrawerPart $window 'popup').Current.BoundingRectangle -eq $base } 'interrupted swipe rebound' | Out-Null
                $interrupted = $true
            }
            Invoke-DrawerSwipe $process $window 'popup' $scene $dismiss | Out-Null
            Wait-DrawerCondition { !(Find-DrawerPart $window 'popup') } 'Drawer swipe dismissal' | Out-Null
            Wait-DrawerFocus $process 'trigger'
            $states += [ordered]@{ operation = 'dismiss'; focus = 'trigger' }
            Invoke-DrawerTap $process $window 'trigger'
            Wait-DrawerFocus $process 'popup'
        }

        Invoke-DrawerTap $process $window 'close'
        Wait-DrawerCondition { !(Find-DrawerPart $window 'popup') } 'Drawer close button dismissal' | Out-Null
        Wait-DrawerFocus $process 'trigger'
        $states += [ordered]@{ operation = 'tap-close'; focus = 'trigger' }
        [ordered]@{ profile = $Profile; states = $states; interrupted = $interrupted }
    } catch {
        Write-Host "Windows Drawer touch profile failed: $Profile"
        throw
    } finally {
        if (!$process.HasExited) {
            [void]$process.CloseMainWindow()
            if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
        }
        $process.Dispose()
    }
}

$reports = @(foreach ($profile in $Profiles) { Measure-DrawerTouch $profile })
if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ine $exeHash) { throw 'Drawer executable changed during capture' }
$output = Join-Path (Get-Location) 'artifacts/native-drawer-touch.json'
[System.IO.Directory]::CreateDirectory((Split-Path $output)) | Out-Null
$report = [ordered]@{ executable = $exeHash; profiles = $reports }
[System.IO.File]::WriteAllText($output, ((ConvertTo-Json $report -Depth 6) + [Environment]::NewLine))
Write-Output "$($reports.Count) Windows Drawer touch profiles verified"
