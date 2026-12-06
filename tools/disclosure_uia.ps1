param(
    [Parameter(Mandatory = $true)][int]$TargetProcessId,
    [Parameter(Mandatory = $true)][string]$Target,
    [ValidateSet('Id', 'Name')][string]$By = 'Id',
    [ValidateSet('Inspect', 'Expand', 'Collapse')][string]$Action = 'Inspect',
    [ValidateSet('Collapsed', 'Expanded', '')][string]$Expected = ''
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

$element = [System.Windows.Automation.AutomationElement]
$expandCollapse = [System.Windows.Automation.ExpandCollapsePattern]
$process = Get-Process -Id $TargetProcessId
$property = if ($By -eq 'Id') { $element::AutomationIdProperty } else { $element::NameProperty }
$condition = [System.Windows.Automation.AndCondition]::new(
    [System.Windows.Automation.PropertyCondition]::new($property, $Target),
    [System.Windows.Automation.PropertyCondition]::new(
        $element::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button
    )
)

function Find-Button {
    $process.Refresh()
    if ($process.HasExited) { throw 'Owned disclosure fixture exited' }
    if ($process.MainWindowHandle -eq [IntPtr]::Zero) { return }
    $window = $element::FromHandle($process.MainWindowHandle)
    if ($window.Current.ProcessId -ne $process.Id) { throw 'Unexpected window owner' }
    $matches = $window.FindAll([System.Windows.Automation.TreeScope]::Descendants, $condition)
    if ($matches.Count -gt 1) { throw "Expected one fixture button, found $($matches.Count) for $Target" }
    if ($matches.Count -eq 0) { return }
    if ($matches[0].Current.ProcessId -ne $process.Id) { throw 'Unexpected disclosure owner' }
    return $matches[0]
}

function Read-Button($button) {
    $pattern = $null
    $state = if ($button.TryGetCurrentPattern($expandCollapse::Pattern, [ref]$pattern)) {
        $pattern.Current.ExpandCollapseState.ToString()
    }
    [ordered]@{
        name = $button.Current.Name
        enabled = $button.Current.IsEnabled
        focusable = $button.Current.IsKeyboardFocusable
        identity = @($button.GetRuntimeId()) -join '.'
        state = $state
    }
}

$deadline = [DateTime]::UtcNow.AddSeconds(8)
do {
    $button = Find-Button
    if ($button) { break }
    Start-Sleep -Milliseconds 35
} while ([DateTime]::UtcNow -lt $deadline)
if (!$button) { throw "No UIA button found for $Target" }
$before = Read-Button $button
$errorType = $null
if ($Action -ne 'Inspect') {
    try {
        $pattern = $button.GetCurrentPattern($expandCollapse::Pattern)
        if ($Action -eq 'Expand') { $pattern.Expand() } else { $pattern.Collapse() }
    } catch {
        $cause = $_.Exception
        while ($cause.InnerException) { $cause = $cause.InnerException }
        $errorType = $cause.GetType().FullName
    }
}
$after = Read-Button $button
if ($Expected -and !$errorType) {
    $deadline = [DateTime]::UtcNow.AddSeconds(2)
    while ($after.state -ne $Expected -and [DateTime]::UtcNow -lt $deadline) {
        Start-Sleep -Milliseconds 25
        $after = Read-Button (Find-Button)
    }
}
[ordered]@{ before = $before; after = $after; error = $errorType } | ConvertTo-Json -Depth 5 -Compress
