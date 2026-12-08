param(
    [Parameter(Mandatory = $true)][string]$Executable,
    [string[]]$Profiles,
    [switch]$CheckGroupLabel
)
$ErrorActionPreference = 'Stop'
if (!$Profiles) {
    $Profiles = @(foreach ($style in 'nova', 'vega') {
        foreach ($mode in 'light', 'dark') {
            "$style-$mode-ltr-modal"
            "$style-$mode-ltr-nonmodal"
            "$style-$mode-rtl-modal"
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
$toggle = [System.Windows.Automation.TogglePattern]::Pattern
$selection = [System.Windows.Automation.SelectionItemPattern]::Pattern
$exe = (Resolve-Path -LiteralPath $Executable).Path
$exeHash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()

function Find-MenuPart($Window, [string]$Id) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $Id)
    $Window.FindFirst($descendants, $condition)
}

function Wait-MenuCondition([scriptblock]$Read, [string]$Description) {
    $deadline = [DateTime]::UtcNow.AddSeconds(4)
    do {
        $result = & $Read
        if ($result) { return $result }
        Start-Sleep -Milliseconds 30
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Timed out waiting for $Description"
}

function Invoke-MenuTap($Process, $Window, [string]$Id) {
    $target = Wait-MenuCondition { Find-MenuPart $Window $Id } "the Dropdown Menu $Id part"
    $bounds = $target.Current.BoundingRectangle
    $x = [int]($bounds.X + $bounds.Width / 2)
    $y = [int]($bounds.Y + $bounds.Height / 2)
    Wait-MenuCondition {
        $hit = $element::FromPoint([Windows.Point]::new($x, $y))
        $hit.Current.ProcessId -eq $Process.Id -and [WindowsTouch]::GetForegroundWindow() -eq $Process.MainWindowHandle
    } "Dropdown Menu fixture ownership of $Id" | Out-Null
    [WindowsTouch]::Tap($x, $y)
}

function Read-MenuChecked($Control) {
    if (!$Control) { return $null }
    $pattern = $null
    if ($Control.TryGetCurrentPattern($toggle, [ref]$pattern)) {
        return ($pattern.Current.ToggleState.ToString() -eq 'On').ToString().ToLowerInvariant()
    }
    if ($Control.TryGetCurrentPattern($selection, [ref]$pattern)) {
        return $pattern.Current.IsSelected.ToString().ToLowerInvariant()
    }
    throw "No Windows checked or selection state for $($Control.Current.AutomationId)"
}

function Read-MenuTouchState($Process, $Window, [string]$Operation) {
    $focus = $element::FocusedElement.Current
    [ordered]@{
        operation = $Operation
        focus = if ($focus.ProcessId -eq $Process.Id -and $focus.AutomationId) { $focus.AutomationId } else { $null }
        open = [bool](Find-MenuPart $Window 'menu')
        checked = Read-MenuChecked (Find-MenuPart $Window 'grid')
        alphabetical = Read-MenuChecked (Find-MenuPart $Window 'alphabetical')
        submenu = [bool](Find-MenuPart $Window 'submenu')
    }
}

function Wait-MenuFocus($Process, [string]$Id) {
    Wait-MenuCondition {
        $focus = $element::FocusedElement.Current
        $focus.ProcessId -eq $Process.Id -and $focus.AutomationId -ceq $Id
    } "Dropdown Menu focus on $Id" | Out-Null
}

function Measure-MenuTouch([string]$Profile) {
    $style, $mode, $direction, $kind = $Profile -split '-', 4
    $modal = $kind -ceq 'modal'
    $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
    $start.WorkingDirectory = (Get-Location).Path
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    [void]$start.Environment.Remove('SHADCN_CAPTURE')
    $start.Environment['SHADCN_STYLE'] = $style
    $start.Environment['SHADCN_MODE'] = $mode
    $start.Environment['SHADCN_DIRECTION'] = $direction
    $start.Environment['SHADCN_MODAL'] = $modal.ToString().ToLowerInvariant()
    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $window = Wait-MenuCondition {
            $process.Refresh()
            if ($process.HasExited) { throw "Dropdown Menu fixture exited with code $($process.ExitCode)" }
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $root = $element::FromHandle($process.MainWindowHandle)
                if ($root.Current.ProcessId -ne $process.Id) { throw 'Unexpected Dropdown Menu fixture owner' }
                if (Find-MenuPart $root 'trigger') { $root }
            }
        } 'the Dropdown Menu trigger'
        [WindowsTouch]::ShowFixture($process.MainWindowHandle)
        (Find-MenuPart $window 'trigger').SetFocus()
        Invoke-MenuTap $process $window 'trigger'
        $menu = Wait-MenuCondition { Find-MenuPart $window 'menu' } 'the open Dropdown Menu'
        if ($CheckGroupLabel) {
            $condition = [System.Windows.Automation.AndCondition]::new(
                [System.Windows.Automation.PropertyCondition]::new($element::ControlTypeProperty, [System.Windows.Automation.ControlType]::Group),
                [System.Windows.Automation.PropertyCondition]::new($element::NameProperty, 'Editing')
            )
            Wait-MenuCondition { $menu.FindFirst($descendants, $condition) } 'the automatically named Editing group' | Out-Null
        }
        Start-Sleep -Milliseconds 180
        Wait-MenuFocus $process 'menu'
        $states = @(Read-MenuTouchState $process $window 'open')
        Invoke-MenuTap $process $window 'disabled'
        Wait-MenuFocus $process 'menu'
        $states += Read-MenuTouchState $process $window 'disabled'
        Invoke-MenuTap $process $window 'grid'
        Wait-MenuCondition { (Read-MenuChecked (Find-MenuPart $window 'grid')) -ceq 'false' } 'the changed checkbox' | Out-Null
        Wait-MenuFocus $process 'grid'
        $states += Read-MenuTouchState $process $window 'checkbox'
        Invoke-MenuTap $process $window 'alphabetical'
        Wait-MenuCondition { (Read-MenuChecked (Find-MenuPart $window 'alphabetical')) -ceq 'true' } 'the changed radio item' | Out-Null
        Wait-MenuFocus $process 'alphabetical'
        $states += Read-MenuTouchState $process $window 'radio'
        Invoke-MenuTap $process $window 'more'
        Wait-MenuCondition { Find-MenuPart $window 'submenu' } 'the open submenu' | Out-Null
        Start-Sleep -Milliseconds 180
        Wait-MenuFocus $process 'more'
        $states += Read-MenuTouchState $process $window 'submenu'
        Invoke-MenuTap $process $window 'export'
        Wait-MenuCondition { !(Find-MenuPart $window 'menu') -and !(Find-MenuPart $window 'submenu') } 'both menus to close after selection' | Out-Null
        Wait-MenuFocus $process 'trigger'
        $states += Read-MenuTouchState $process $window 'select'
        [ordered]@{ style = $style; mode = $mode; direction = $direction; modal = $modal; states = $states }
    } catch {
        Write-Host "Windows Dropdown Menu touch profile failed: $Profile"
        throw
    } finally {
        if (!$process.HasExited) {
            [void]$process.CloseMainWindow()
            if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
        }
        $process.Dispose()
    }
}

$reports = @(foreach ($profile in $Profiles) { Measure-MenuTouch $profile })
if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ine $exeHash) { throw 'Dropdown Menu executable changed during capture' }
$output = Join-Path (Get-Location) 'artifacts/native-dropdown-menu-touch.json'
[System.IO.Directory]::CreateDirectory((Split-Path $output)) | Out-Null
$report = [ordered]@{ executable = $exeHash; group_checked = [bool]$CheckGroupLabel; profiles = $reports }
[System.IO.File]::WriteAllText($output, ((ConvertTo-Json $report -Depth 7) + [Environment]::NewLine))
Write-Output "$($reports.Count) Windows Dropdown Menu touch profiles verified"
