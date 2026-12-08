param([Parameter(Mandatory = $true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName WindowsBase
Add-Type -AssemblyName System.Windows.Forms
if (!('WindowsTouch' -as [type])) {
    Add-Type -Path (Join-Path $PSScriptRoot 'windows_touch.cs')
}
[WindowsTouch]::Initialize()

$element = [System.Windows.Automation.AutomationElement]
$descendants = [System.Windows.Automation.TreeScope]::Descendants
$valuePattern = [System.Windows.Automation.ValuePattern]::Pattern
$selectionItem = [System.Windows.Automation.SelectionItemPattern]::Pattern
$expandPattern = [System.Windows.Automation.ExpandCollapsePattern]::Pattern
$exe = (Resolve-Path -LiteralPath $Executable).Path
$exeHash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()

function Find-CommandPart($Window, [string]$Id) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $Id)
    $Window.FindFirst($descendants, $condition)
}

function Find-CommandDialog($Window) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($element::NameProperty, 'Run a command')
    $Window.FindFirst($descendants, $condition)
}

function Wait-CommandCondition([scriptblock]$Read, [string]$Description) {
    $deadline = [DateTime]::UtcNow.AddSeconds(5)
    do {
        $result = & $Read
        if ($result) { return $result }
        Start-Sleep -Milliseconds 35
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Timed out waiting for $Description"
}

function Wait-CommandFocus($Process, [string]$Id) {
    try {
        Wait-CommandCondition {
            $focus = $element::FocusedElement
            if ($focus.Current.ProcessId -eq $Process.Id -and $focus.Current.AutomationId -ceq $Id) {
                $focus.Current.AutomationId
            }
        } "Command focus on $Id"
    } catch {
        $actual = $element::FocusedElement.Current
        throw "Expected Command focus '$Id' in process $($Process.Id). Got '$($actual.AutomationId)' ($($actual.ControlType.ProgrammaticName)) in process $($actual.ProcessId). Foreground: $([WindowsTouch]::GetForegroundWindow()), fixture: $($Process.MainWindowHandle)."
    }
}

function Read-CommandRuns($Window) {
    $palette = Find-CommandPart $Window 'command'
    $value = $palette.GetCurrentPattern($valuePattern).Current.Value
    foreach ($event in (ConvertFrom-Json -InputObject $value -NoEnumerate)) {
        if ($event[0] -ceq 'run') { [string]$event[1] }
    }
}

function Invoke-CommandTap($Process, $Target) {
    $bounds = $Target.Current.BoundingRectangle
    $x = [int]($bounds.X + $bounds.Width / 2)
    $y = [int]($bounds.Y + $bounds.Height / 2)
    $hit = $element::FromPoint([Windows.Point]::new($x, $y))
    if ($hit.Current.ProcessId -ne $Process.Id -or [WindowsTouch]::GetForegroundWindow() -ne $Process.MainWindowHandle) {
        throw 'Command fixture does not own the tap point'
    }
    [WindowsTouch]::Tap($x, $y)
}

function Measure-CommandAccessibility([string]$Style, [string]$Mode, [string]$Kind) {
    $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
    $start.WorkingDirectory = (Get-Location).Path
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    [void]$start.Environment.Remove('SHADCN_CAPTURE')
    $start.Environment['SHADCN_STYLE'] = $Style
    $start.Environment['SHADCN_MODE'] = $Mode
    $start.Environment['SHADCN_CASE'] = $Kind
    $start.Environment['SHADCN_TEST_COMMAND_UIA'] = '1'
    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $firstId = if ($Kind -eq 'dialog') { 'open' } else { 'input' }
        $window = Wait-CommandCondition {
            $process.Refresh()
            if ($process.HasExited) { throw "Command fixture $Style/$Mode/$Kind closed early with exit code $($process.ExitCode)" }
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $root = $element::FromHandle($process.MainWindowHandle)
                if ($root.Current.ProcessId -ne $process.Id) { throw 'Unexpected Command fixture owner' }
                if (Find-CommandPart $root $firstId) { $root }
            }
        } "the Command $firstId"
        [WindowsTouch]::ShowFixture($process.MainWindowHandle)

        $states = @(
            if ($Kind -eq 'dialog') {
                $opener = Find-CommandPart $window 'open'
                $opener.GetCurrentPattern($expandPattern).Expand()
                $dialog = Wait-CommandCondition { Find-CommandDialog $window } 'the named Command dialog'
                [ordered]@{ operation = 'open'; dialog = $dialog.Current.Name }
            }
            $editor = Wait-CommandCondition { Find-CommandPart $window 'input' } 'the Command editor'
            if ($editor.Current.Name -cne 'Commands' -or $editor.Current.ControlType -ne [System.Windows.Automation.ControlType]::ComboBox) {
                throw 'Command input is missing the named ComboBox semantics'
            }
            if ($Kind -eq 'inline') { $editor.SetFocus() }
            # The pointer can already be over a row at window entry. UIA should project
            # the selected option in either case, and disabled activation must preserve it.
            $entry = Wait-CommandCondition {
                $focused = $element::FocusedElement
                $current = $focused.Current
                if ($current.ProcessId -eq $process.Id -and $current.IsEnabled -and
                    $current.ControlType -eq [System.Windows.Automation.ControlType]::ListItem -and
                    $focused.GetCurrentPattern($selectionItem).Current.IsSelected) {
                    $current.AutomationId
                }
            } 'the selected Command option to receive projected focus'
            [ordered]@{ operation = 'entry'; input = $editor.Current.Name; focus = $entry }

            $disabled = Wait-CommandCondition { Find-CommandPart $window 'calculator' } 'the Calculator option'
            if ($disabled.Current.IsEnabled) { throw 'Calculator is exposed as enabled' }
            try { $disabled.GetCurrentPattern($selectionItem).Select() }
            catch {
                $reason = $_.Exception.GetBaseException()
                if ($reason -isnot [System.InvalidOperationException] -and
                    $reason -isnot [System.Windows.Automation.ElementNotEnabledException]) { throw }
            }
            $focus = Wait-CommandFocus $process $entry
            if (@(Read-CommandRuns $window).Count) { throw 'Disabled Calculator ran' }
            [ordered]@{ operation = 'disabled'; focus = $focus; enabled = $false; runs = @() }

            # UIA Select is idempotent for the option it already reports as selected.
            $targetId = if ($entry -ceq 'preferences') { 'calendar' } else { 'preferences' }
            $target = Wait-CommandCondition { Find-CommandPart $window $targetId } "the $targetId option"
            $target.GetCurrentPattern($selectionItem).Select()
            Wait-CommandCondition { @(Read-CommandRuns $window).Count -ge 1 } 'the UIA action callback' | Out-Null
            $focus = Wait-CommandFocus $process $targetId
            $runs = @(Read-CommandRuns $window)
            if ($runs.Count -ne 1 -or $runs[0] -cne $targetId) { throw "UIA did not run $targetId exactly once" }
            [ordered]@{ operation = 'select'; focus = $focus; runs = $runs }

            $query = $editor.GetCurrentPattern($valuePattern)
            $query.SetValue('memo')
            $note = Wait-CommandCondition {
                $result = Find-CommandPart $window 'note'
                if ($result -and !(Find-CommandPart $window $targetId)) { $result }
            } "the keyword filter to remove $targetId"
            $focus = Wait-CommandFocus $process 'note'
            if (@(Read-CommandRuns $window).Count -ne 1 -or $query.Current.Value -cne 'memo') {
                throw 'Command search changed the executed actions or lost its query'
            }
            [ordered]@{ operation = 'search'; focus = $focus; query = $query.Current.Value; runs = @(Read-CommandRuns $window) }

            Invoke-CommandTap $process $note
            Wait-CommandCondition { @(Read-CommandRuns $window).Count -ge 2 } 'the touch activation' | Out-Null
            $runs = @(Read-CommandRuns $window)
            if ($runs.Count -ne 2 -or $runs[1] -cne 'note') { throw 'Touch did not run New note exactly once' }
            [ordered]@{ operation = 'tap'; runs = $runs }

            if ($Kind -eq 'dialog') {
                if ([WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle -or
                    $element::FocusedElement.Current.ProcessId -ne $process.Id) {
                    throw 'Command fixture does not own the foreground keyboard target'
                }
                [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
                Wait-CommandCondition { !(Find-CommandDialog $window) } 'dismissal of the Command dialog' | Out-Null
                [ordered]@{ operation = 'dismiss'; focus = Wait-CommandFocus $process 'open' }
            }
        )
        [ordered]@{ style = $Style; mode = $Mode; kind = $Kind; states = $states }
    } catch {
        Write-Host "Windows Command profile failed: $Style/$Mode/$Kind"
        throw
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
        foreach ($kind in 'inline', 'dialog') { Measure-CommandAccessibility $style $mode $kind }
    }
})
if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ine $exeHash) { throw 'Command executable changed during capture' }
$paths = @(
    'Cargo.lock', 'examples/command.rs', 'examples/command/scene.rs',
    'src/command/input.rs', 'src/command/list.rs', 'src/command/model.rs', 'src/command/parts.rs',
    'src/dialog/trigger.rs', 'tests/dialog_root.rs', 'tools/capture_command_uia.ps1',
    'tools/windows_touch.cs', 'upstream/base/command.tsx'
)
$sources = [ordered]@{}
foreach ($file in $paths) {
    $content = [System.IO.File]::ReadAllText((Resolve-Path -LiteralPath $file).Path).Replace("`r`n", "`n")
    $sha = [System.Security.Cryptography.SHA256]::HashData([System.Text.Encoding]::UTF8.GetBytes($content))
    $sources[$file] = [Convert]::ToHexString($sha).ToLowerInvariant()
}
$output = Join-Path (Get-Location) 'artifacts/command-uia.json'
[System.IO.Directory]::CreateDirectory((Split-Path $output)) | Out-Null
$report = [ordered]@{ executable = $exeHash; scenes = $scenes; sources = $sources }
[System.IO.File]::WriteAllText($output, ((ConvertTo-Json $report -Depth 7) + [Environment]::NewLine))
Write-Output "$($scenes.Count) Windows Command profiles verified through UI Automation"
