param([Parameter(Mandatory = $true)][string]$Executable, [string]$CaseId)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName WindowsBase
if (!('WindowsTouch' -as [type])) { Add-Type -Path (Join-Path $PSScriptRoot 'windows_touch.cs') }
[WindowsTouch]::Initialize()
$element = [System.Windows.Automation.AutomationElement]
$scope = [System.Windows.Automation.TreeScope]::Descendants
$root = Split-Path -Parent $PSScriptRoot
$exe = (Resolve-Path -LiteralPath $Executable).Path
$cases = Get-Content -LiteralPath (Join-Path $root 'tests/fixtures/drawer-scroll-touch-cases.json') -Raw | ConvertFrom-Json
if ($CaseId) { $cases = @($cases | Where-Object id -eq $CaseId) }
if (!$cases) { throw 'No matching Drawer scroll touch case' }

function Find-Part($Window, [string]$Id) {
    $filter = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $Id)
    $Window.FindFirst($scope, $filter)
}

function Wait-For([scriptblock]$Read, [string]$Description) {
    $deadline = [DateTime]::UtcNow.AddSeconds(6)
    do {
        $value = & $Read
        if ($value) { return $value }
        Start-Sleep -Milliseconds 30
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Timed out waiting for $Description"
}

function Measure-Case($Case) {
    $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
    $start.WorkingDirectory = $root
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.Environment['SHADCN_DRAWER_TOUCH_CASE'] = $Case.id
    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $window = Wait-For {
            $process.Refresh()
            if ($process.HasExited) { throw "Drawer fixture exited with $($process.ExitCode)" }
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $candidate = $element::FromHandle($process.MainWindowHandle)
                if ($candidate.Current.ProcessId -eq $process.Id -and (Find-Part $candidate 'popup')) { $candidate }
            }
        } 'Drawer fixture popup'
        [WindowsTouch]::ShowFixture($process.MainWindowHandle)
        $viewport = Wait-For { Find-Part $window 'viewport' } 'scroll viewport'
        $content = Wait-For { Find-Part $window 'scrolled-content' } 'scroll content'
        $popup = Wait-For { Find-Part $window 'popup' } 'Drawer popup'
        $scale = [WindowsTouch]::GetDpiForWindow($process.MainWindowHandle) / 96.0

        function Read-State {
            $v = $viewport.Current.BoundingRectangle
            $c = $content.Current.BoundingRectangle
            $p = $popup.Current.BoundingRectangle
            $offsetX = if ($Case.rtl) { $c.Right - $v.Right } else { $v.X - $c.X }
            [ordered]@{ scroll = @(($offsetX / $scale), (($v.Y - $c.Y) / $scale)); popup = @(($p.X / $scale), ($p.Y / $scale)) }
        }
        Wait-For {
            $m = Read-State
            [Math]::Abs($m.scroll[0] - $Case.offset[0]) -lt 0.6 -and [Math]::Abs($m.scroll[1] - $Case.offset[1]) -lt 0.6
        } "$($Case.id) initial scroll position $($Case.offset -join ',')" | Out-Null
        $before = Read-State
        $bounds = $viewport.Current.BoundingRectangle
        $x = $bounds.X + 150 * $scale
        $y = $bounds.Y + 115 * $scale
        $xs = [int[]]@(0..12 | ForEach-Object { [int]($x + $Case.delta[0] * $scale * $_ / 12) })
        $ys = [int[]]@(0..12 | ForEach-Object { [int]($y + $Case.delta[1] * $scale * $_ / 12) })
        $hit = $element::FromPoint([Windows.Point]::new($xs[0], $ys[0]))
        if ($hit.Current.ProcessId -ne $process.Id -or [WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) {
            throw 'Drawer fixture must own the touch point'
        }
        $state = [pscustomobject]@{ Held = $null }
        [WindowsTouch]::Trace($xs, $ys, 20, 145, [Action]{ $state.Held = Read-State })
        Start-Sleep -Milliseconds 180
        [ordered]@{ id = $Case.id; before = $before; held = $state.Held; open = $null -ne (Find-Part $window 'popup') }
    } finally {
        if (!$process.HasExited) {
            [void]$process.CloseMainWindow()
            if (!$process.WaitForExit(2000)) { $process.Kill() }
        }
        $process.Dispose()
    }
}

$reports = @(foreach ($case in $cases) { Measure-Case $case })
$artifacts = Join-Path $root 'artifacts'
[void](New-Item -ItemType Directory -Path $artifacts -Force)
$reports | ConvertTo-Json -Depth 10 -AsArray | Set-Content -LiteralPath (Join-Path $artifacts 'native-drawer-scroll-touch.json') -Encoding utf8
Write-Output "$($reports.Count) Windows Drawer scroll touch cases captured"
