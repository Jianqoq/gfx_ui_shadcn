param(
    [Parameter(Mandatory = $true)][string]$Executable,
    [string[]]$Profiles = @('nova-light-modal', 'nova-dark-modal', 'vega-light-modal', 'vega-dark-modal',
        'nova-light-initial-target', 'nova-dark-initial-target', 'vega-light-initial-target', 'vega-dark-initial-target')
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName WindowsBase
Add-Type -AssemblyName System.Windows.Forms
if (!('WindowsTouch' -as [type])) { Add-Type -Path (Join-Path $PSScriptRoot 'windows_touch.cs') }
[WindowsTouch]::Initialize()
$element = [System.Windows.Automation.AutomationElement]
$descendants = [System.Windows.Automation.TreeScope]::Descendants
$expandPattern = [System.Windows.Automation.ExpandCollapsePattern]::Pattern
$exe = (Resolve-Path -LiteralPath $Executable).Path
$exeHash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()

function Find-DialogPart($Window, [string]$Id) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $Id)
    $Window.FindFirst($descendants, $condition)
}

function Wait-DialogCondition([scriptblock]$Read, [string]$Description) {
    $deadline = [DateTime]::UtcNow.AddSeconds(5)
    do {
        $result = & $Read
        if ($result) { return $result }
        Start-Sleep -Milliseconds 30
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Timed out waiting for $Description"
}

function Wait-DialogFocus($Process, [string]$Id) {
    try {
        Wait-DialogCondition {
            $focus = $element::FocusedElement.Current
            if ($focus.ProcessId -eq $Process.Id -and $focus.AutomationId -ceq $Id) { $focus.AutomationId }
        } "Dialog focus on $Id"
    } catch {
        $actual = $element::FocusedElement.Current
        throw "Expected Dialog focus '$Id' in process $($Process.Id). Got '$($actual.AutomationId)' in process $($actual.ProcessId)."
    }
}

function Invoke-DialogTap($Process, $Window, [string]$Id) {
    $target = Wait-DialogCondition { Find-DialogPart $Window $Id } "the Dialog $Id target"
    $bounds = $target.Current.BoundingRectangle
    $x = [int]($bounds.X + $bounds.Width / 2)
    $y = [int]($bounds.Y + $bounds.Height / 2)
    Wait-DialogCondition {
        $hit = $element::FromPoint([Windows.Point]::new($x, $y))
        $hit.Current.ProcessId -eq $Process.Id -and [WindowsTouch]::GetForegroundWindow() -eq $Process.MainWindowHandle
    } "Dialog fixture ownership of the touch point for $Id" | Out-Null
    [WindowsTouch]::Tap($x, $y)
}

function Invoke-DialogKey($Process, [string]$Key) {
    if ([WindowsTouch]::GetForegroundWindow() -ne $Process.MainWindowHandle -or
        $element::FocusedElement.Current.ProcessId -ne $Process.Id) {
        throw 'Dialog fixture does not own the foreground keyboard target'
    }
    [System.Windows.Forms.SendKeys]::SendWait($Key)
}

function Measure-DialogTouch([string]$Profile) {
    $style, $mode, $kind = $Profile -split '-', 3
    $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
    $start.WorkingDirectory = (Get-Location).Path
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    foreach ($name in 'SHADCN_CAPTURE', 'SHADCN_NARROW', 'SHADCN_DIALOG_SCROLL') {
        [void]$start.Environment.Remove($name)
    }
    $start.Environment['SHADCN_STYLE'] = $style
    $start.Environment['SHADCN_MODE'] = $mode
    $start.Environment['SHADCN_DIALOG_KIND'] = $kind
    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $window = Wait-DialogCondition {
            $process.Refresh()
            if ($process.HasExited) { throw "Dialog fixture exited with code $($process.ExitCode)" }
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $root = $element::FromHandle($process.MainWindowHandle)
                if ($root.Current.ProcessId -ne $process.Id) { throw 'Unexpected Dialog fixture owner' }
                if (Find-DialogPart $root 'trigger') { $root }
            }
        } 'the Dialog opener'
        [WindowsTouch]::ShowFixture($process.MainWindowHandle)
        (Find-DialogPart $window 'trigger').SetFocus()
        Wait-DialogFocus $process 'trigger' | Out-Null
        $states = @(
            Invoke-DialogTap $process $window 'trigger'
            $content = Wait-DialogCondition { Find-DialogPart $window 'content' } 'the open Dialog'
            if ($content.Current.Name -cne 'Edit profile') { throw 'The Dialog title is missing from Windows UI Automation' }
            $entry = if ($kind -ceq 'initial-target') { 'save' } else { 'content' }
            [ordered]@{ operation = 'open'; focus = Wait-DialogFocus $process $entry }
            if ($kind -ceq 'modal') {
                Invoke-DialogKey $process '{TAB}'
                [ordered]@{ operation = 'tab'; focus = Wait-DialogFocus $process 'name' }
                Invoke-DialogTap $process $window 'nested-trigger'
                $nested = Wait-DialogCondition { Find-DialogPart $window 'nested-content' } 'the nested Dialog'
                if ($nested.Current.Name -cne 'Nested dialog') { throw 'The nested Dialog title is missing' }
                [ordered]@{ operation = 'nested'; focus = Wait-DialogFocus $process 'nested-content' }
                Invoke-DialogKey $process '{ESC}'
                Wait-DialogCondition { !(Find-DialogPart $window 'nested-content') } 'nested Escape dismissal' | Out-Null
                [ordered]@{ operation = 'escape-nested'; focus = Wait-DialogFocus $process 'nested-trigger' }
            }
            Invoke-DialogKey $process '{ESC}'
            Wait-DialogCondition { !(Find-DialogPart $window 'content') } 'outer Escape dismissal' | Out-Null
            [ordered]@{ operation = 'escape'; focus = Wait-DialogFocus $process 'trigger' }

            $opener = Find-DialogPart $window 'trigger'
            $opener.GetCurrentPattern($expandPattern).Expand()
            Wait-DialogCondition { Find-DialogPart $window 'content' } 'Dialog reopening through Windows UI Automation' | Out-Null
            $reentry = if ($kind -ceq 'initial-target') { 'save' } else { 'name' }
            [ordered]@{ operation = 'reopen'; focus = Wait-DialogFocus $process $reentry }
            Invoke-DialogKey $process '{ESC}'
            Wait-DialogCondition { !(Find-DialogPart $window 'content') } 'dismissal after reopening' | Out-Null
            [ordered]@{ operation = 'escape-after-reopen'; focus = Wait-DialogFocus $process 'trigger' }
        )
        [ordered]@{ style = $style; mode = $mode; kind = $kind; device = 'touch'; states = $states }
    } catch {
        Write-Host "Windows Dialog profile failed: $Profile"
        throw
    } finally {
        if (!$process.HasExited) {
            [void]$process.CloseMainWindow()
            if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
        }
        $process.Dispose()
    }
}

$reports = @(foreach ($profile in $Profiles) { Measure-DialogTouch $profile })
if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ine $exeHash) {
    throw 'Dialog executable changed during touch capture'
}
$paths = @(
    'Cargo.lock', 'Cargo.toml', 'examples/dialogs.rs', 'examples/dialogs/scenario.rs',
    'reference/capture-dialog-touch.mjs', 'reference/dialogs.tsx',
    'src/dialog/focus.rs', 'src/dialog/lifecycle.rs', 'src/dialog/model.rs', 'src/dialog/root.rs',
    'src/dialog/trigger.rs', 'tools/capture_dialog_touch.ps1', 'tools/windows_touch.cs', 'upstream/base/dialog.tsx'
)
$sources = [ordered]@{}
foreach ($file in $paths) {
    $source = [System.IO.File]::ReadAllText((Resolve-Path -LiteralPath $file).Path).Replace("`r`n", "`n")
    $hash = [System.Security.Cryptography.SHA256]::HashData([System.Text.Encoding]::UTF8.GetBytes($source))
    $sources[$file] = [Convert]::ToHexString($hash).ToLowerInvariant()
}
$report = [ordered]@{ executable = $exeHash; cases = $reports; sources = $sources }
$output = Join-Path (Get-Location) 'artifacts/native-dialog-touch.json'
[System.IO.Directory]::CreateDirectory((Split-Path $output)) | Out-Null
[System.IO.File]::WriteAllText($output, ((ConvertTo-Json $report -Depth 7) + [Environment]::NewLine))
Write-Output "$($reports.Count) Windows Dialog touch profiles verified"
