param(
    [Parameter(Mandatory)][string]$Title,
    [Parameter(Mandatory)][string]$ProcessName
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName WindowsBase
Add-Type -Path (Join-Path $PSScriptRoot 'windows_touch.cs')

$case = [Console]::ReadLine() | ConvertFrom-Json
$targets = @(Get-Process -Name $ProcessName | Where-Object {
    $_.MainWindowHandle -ne [IntPtr]::Zero -and $_.MainWindowTitle.StartsWith($Title)
})
if ($targets.Count -ne 1) { throw 'Expected one isolated browser fixture window' }
$target = $targets[0]
$handle = $target.MainWindowHandle
[WindowsTouch]::ShowFixture($handle)
[WindowsTouch]::Initialize()
$scale = [WindowsTouch]::GetDpiForWindow($handle) / 96.0
$element = [System.Windows.Automation.AutomationElement]
$window = $element::FromHandle($handle)
$filter = [System.Windows.Automation.PropertyCondition]::new(
    $element::ControlTypeProperty, [System.Windows.Automation.ControlType]::Document
)
$document = $window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $filter)
if (!$document -or $document.Current.ProcessId -ne $target.Id) { throw 'Browser document provider missing' }
$bounds = $document.Current.BoundingRectangle

function Confirm-FixturePoint([int]$X, [int]$Y) {
    $point = [Windows.Point]::new($X, $Y)
    if (!$bounds.Contains($point) -or $element::FromPoint($point).Current.ProcessId -ne $target.Id) {
        throw 'Touch point is outside the browser fixture'
    }
}

if ([WindowsTouch]::GetForegroundWindow() -ne $handle) {
    $focusX = [int]($bounds.Right - 15 * $scale)
    $focusY = [int]($bounds.Y + 15 * $scale)
    Confirm-FixturePoint $focusX $focusY
    [WindowsTouch]::Tap($focusX, $focusY)
    Start-Sleep -Milliseconds 350
}

$frames = [Collections.Generic.List[int[]]]::new()
foreach ($sample in $case.frames) {
    $scaled = foreach ($point in $sample) {
        $x = [int]($bounds.X + ($case.origin[0] + $point[1]) * $scale)
        $y = [int]($bounds.Y + ($case.origin[1] + $point[2]) * $scale)
        Confirm-FixturePoint $x $y
        [int]$point[0]
        $x
        $y
    }
    $frames.Add([int[]]@($scaled))
}
if ([WindowsTouch]::GetForegroundWindow() -ne $handle) { throw 'Browser fixture lost focus before touch' }
if ($case.interval) {
    [WindowsTouch]::TimedContactFrames($frames.ToArray(), $case.interval, $case.release)
    if ([WindowsTouch]::GetForegroundWindow() -ne $handle) { throw 'Browser fixture lost focus during touch' }
    return
}
[WindowsTouch]::ContactFrames($frames.ToArray(), [Action]{
    if ([WindowsTouch]::GetForegroundWindow() -ne $handle) { throw 'Browser fixture lost focus during touch' }
    [Console]::WriteLine('sample')
    if ([Console]::ReadLine() -ne 'next') { throw 'Browser stopped collecting samples' }
})
