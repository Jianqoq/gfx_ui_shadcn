param([Parameter(Mandatory = $true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName WindowsBase
Add-Type @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
public static class ComboBoxFixtureInput
{
    [DllImport("user32.dll")]
    static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);

    [DllImport("user32.dll", SetLastError = true)]
    static extern bool PostMessageW(IntPtr window, uint message, UIntPtr wParam, IntPtr lParam);

    public static void CommitCharacter(IntPtr window, uint expectedProcess, char character)
    {
        const uint WmChar = 0x0102;
        if (GetWindowThreadProcessId(window, out uint process) == 0 || process != expectedProcess)
            throw new InvalidOperationException("Unexpected Combobox input owner");
        if (!PostMessageW(window, WmChar, new UIntPtr((uint)character), new IntPtr(1)))
            throw new Win32Exception(Marshal.GetLastWin32Error(), "Combobox character delivery failed");
    }
}
'@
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

function Find-ComboboxPart($Window, [string]$Id) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $Id)
    $Window.FindFirst($descendants, $condition)
}

function Wait-ComboboxCondition([scriptblock]$Read, [string]$Description) {
    $deadline = [DateTime]::UtcNow.AddSeconds(5)
    do {
        $result = & $Read
        if ($result) { return $result }
        Start-Sleep -Milliseconds 35
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Timed out waiting for $Description"
}

function Read-ComboboxFocus([string]$Expected, $Process) {
    Wait-ComboboxCondition {
        $focus = $element::FocusedElement
        if ($focus.Current.ProcessId -eq $Process.Id -and $focus.Current.AutomationId -ceq $Expected) {
            $focus.Current.AutomationId
        }
    } "projected focus on $Expected"
}

function Measure-ComboboxAccessibility([string]$Style, [string]$Mode) {
    $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
    $start.WorkingDirectory = (Get-Location).Path
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    [void]$start.Environment.Remove('SHADCN_CAPTURE')
    $start.Environment['SHADCN_STYLE'] = $Style
    $start.Environment['SHADCN_MODE'] = $Mode
    $start.Environment['SHADCN_COMBOBOX_CASE'] = 'single'
    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $window = Wait-ComboboxCondition {
            $process.Refresh()
            if ($process.HasExited) { throw 'Combobox fixture closed early' }
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $root = $element::FromHandle($process.MainWindowHandle)
                if ($root.Current.ProcessId -ne $process.Id) { throw 'Unexpected Combobox fixture owner' }
                if (Find-ComboboxPart $root 'input') { $root }
            }
        } 'the named Combobox editor'

        [WindowsTouch]::ShowFixture($process.MainWindowHandle)
        $input = Find-ComboboxPart $window 'input'
        if ($input.Current.Name -cne 'Fruit' -or $input.Current.ControlType -ne [System.Windows.Automation.ControlType]::ComboBox) {
            throw 'Missing named ComboBox'
        }
        $input.SetFocus()
        $value = $input.GetCurrentPattern($valuePattern)
        $expansion = $input.GetCurrentPattern($expandPattern)
        $states = @(
            [ordered]@{ operation = 'initial'; focus = Read-ComboboxFocus 'input' $process; input = $value.Current.Value }
            $value.SetValue('a')
            $cafe = Wait-ComboboxCondition { Find-ComboboxPart $window 'item-Café' } 'Café in the filtered popup'
            if ($expansion.Current.ExpandCollapseState.ToString() -cne 'Expanded') { throw 'UIA value edit did not open the popup' }
            if (Find-ComboboxPart $window 'item-Blueberry') { throw 'The filter exposes a hidden UIA row' }
            $statesAfterFilter = $value.Current.Value
            if ($statesAfterFilter -cne 'a') { throw 'Accessibility value edit was not retained' }
            [ordered]@{ operation = 'filter'; input = $statesAfterFilter; expanded = $true; absent = 'Blueberry' }

            $cafe.SetFocus()
            $focus = Read-ComboboxFocus 'item-Café' $process
            $selected = $cafe.GetCurrentPattern($selectionItem).Current.IsSelected
            if ($selected -or $value.Current.Value -cne 'a') { throw 'Virtual focus committed a selection' }
            [ordered]@{ operation = 'virtual-focus'; focus = $focus; input = $value.Current.Value; selected = $selected }

            $banana = Find-ComboboxPart $window 'item-Banana'
            if (!$banana -or $banana.Current.IsEnabled -or $banana.Current.IsKeyboardFocusable) { throw 'Disabled option is exposed as focusable' }
            try { $banana.SetFocus() } catch [System.InvalidOperationException] {}
            $focus = Read-ComboboxFocus 'item-Café' $process
            [ordered]@{ operation = 'disabled-focus'; focus = $focus; input = $value.Current.Value; enabled = $false }

            if ([WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle -or
                $element::FocusedElement.Current.ProcessId -ne $process.Id) {
                throw 'Combobox fixture does not own the foreground keyboard target'
            }
            # Exercise a committed Win32 character independently of the user's active IME.
            [ComboBoxFixtureInput]::CommitCharacter($process.MainWindowHandle, $process.Id, 'p')
            $edited = Wait-ComboboxCondition {
                if ($value.Current.Value -cne 'a') { $value.Current.Value }
            } 'the original editor to accept p'
            if ($edited -cne 'ap') { throw "Keyboard input changed the editor value to '$edited'" }
            Wait-ComboboxCondition { !(Find-ComboboxPart $window 'item-Café') } 'the new query to filter out Café' | Out-Null
            [ordered]@{ operation = 'commit-after-option-focus'; input = $edited; absent = 'Café' }

            $apple = Wait-ComboboxCondition { Find-ComboboxPart $window 'item-Apple' } 'Apple after the second edit'
            $apple.GetCurrentPattern($selectionItem).Select()
            $committed = Wait-ComboboxCondition {
                if ($value.Current.Value -ceq 'Apple' -and $expansion.Current.ExpandCollapseState.ToString() -ceq 'Collapsed') {
                    $value.Current.Value
                }
            } 'the explicit UIA selection and popup dismissal'
            [ordered]@{ operation = 'select'; input = $committed; focus = Read-ComboboxFocus 'input' $process; expanded = $false }

            $value.SetValue('bl')
            $blueberry = Wait-ComboboxCondition { Find-ComboboxPart $window 'item-Blueberry' } 'Blueberry in the reopened popup'
            $bounds = $blueberry.Current.BoundingRectangle
            $x = [int]($bounds.X + $bounds.Width / 2)
            $y = [int]($bounds.Y + $bounds.Height / 2)
            $hit = $element::FromPoint([Windows.Point]::new($x, $y))
            if ($hit.Current.ProcessId -ne $process.Id -or [WindowsTouch]::GetForegroundWindow() -ne $process.MainWindowHandle) {
                throw 'Combobox fixture does not own the touch point'
            }
            [WindowsTouch]::Tap($x, $y)
            $tapped = Wait-ComboboxCondition {
                if ($value.Current.Value -ceq 'Blueberry' -and $expansion.Current.ExpandCollapseState.ToString() -ceq 'Collapsed') {
                    $value.Current.Value
                }
            } 'single-contact choice and popup dismissal'
            [ordered]@{ operation = 'tap-option'; input = $tapped; focus = Read-ComboboxFocus 'input' $process; expanded = $false }
        )
        [ordered]@{ style = $Style; mode = $Mode; states = $states }
    } finally {
        if (!$process.HasExited) {
            [void]$process.CloseMainWindow()
            if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
        }
        $process.Dispose()
    }
}

$scenes = @(foreach ($style in 'nova', 'vega') {
    foreach ($mode in 'light', 'dark') { Measure-ComboboxAccessibility $style $mode }
})
if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ine $exeHash) { throw 'Combobox executable changed during capture' }
$paths = @(
    'Cargo.lock', 'examples/combobox.rs', 'examples/combobox/fixture.rs',
    'src/combobox/item.rs', 'src/combobox/editor.rs', 'src/combobox/model/node.rs',
    'tools/capture_combobox_uia.ps1', 'tools/windows_touch.cs', 'upstream/base/combobox.tsx'
)
$sources = [ordered]@{}
foreach ($file in $paths) {
    $content = [System.IO.File]::ReadAllText((Resolve-Path -LiteralPath $file).Path).Replace("`r`n", "`n")
    $sha = [System.Security.Cryptography.SHA256]::HashData([System.Text.Encoding]::UTF8.GetBytes($content))
    $sources[$file] = [Convert]::ToHexString($sha).ToLowerInvariant()
}
$output = Join-Path (Get-Location) 'artifacts/combobox-uia.json'
[System.IO.Directory]::CreateDirectory((Split-Path $output)) | Out-Null
$report = [ordered]@{ executable = $exeHash; scenes = $scenes; sources = $sources }
[System.IO.File]::WriteAllText($output, ((ConvertTo-Json $report -Depth 7) + [Environment]::NewLine))
Write-Output "$($scenes.Count) Windows Combobox profiles verified through UI Automation"
