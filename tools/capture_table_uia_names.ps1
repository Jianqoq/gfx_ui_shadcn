param(
    [Parameter(Mandatory = $true)][string]$Executable,
    [ValidateSet('nova', 'vega')][string]$Style = 'nova'
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

$element = [System.Windows.Automation.AutomationElement]
$scope = [System.Windows.Automation.TreeScope]::Descendants
# The .NET UIA client exposes Name publicly, but its property schema predates AriaRole.
# Read the standard Windows property from the same provider node and validate both values.
$nodeHandle = $element.GetField('_hnode', [Reflection.BindingFlags]'Instance,NonPublic')
$core = $element.Assembly.GetType('MS.Internal.Automation.UiaCoreApi')
$getProperty = $core.GetMethod('UiaGetPropertyValue', [Reflection.BindingFlags]'Static,NonPublic')
$ariaRoleProperty = 30101

$root = Split-Path -Parent $PSScriptRoot
$cases = Get-Content -LiteralPath (Join-Path $root 'tests/fixtures/table-header-role-cases.json') -Raw | ConvertFrom-Json
$expected = [ordered]@{}
$hidden = @()
foreach ($mode in @('light', 'dark')) {
    foreach ($example in $cases) {
        $prefix = "$mode-$($example.id)"
        $expected["$prefix-table"] = @{ name = $example.id; aria = 'table'; type = 'ControlType.Table' }
        for ($index = 0; $index -lt $example.cells.Count; $index++) {
            $cell = $example.cells[$index]
            $id = "$prefix-$index"
            if ($cell.hidden) {
                $hidden += $id
            } else {
                $aria = if ($cell.role) { $cell.role } else { 'cell' }
                $expected[$id] = @{ name = ([string]$cell.text).Trim(); aria = $aria; type = 'ControlType.DataItem' }
            }
        }
    }
}

function Find-UiNode($window, [string]$id) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $id)
    $window.FindFirst($scope, $condition)
}

$start = [System.Diagnostics.ProcessStartInfo]::new()
$start.FileName = (Resolve-Path -LiteralPath $Executable).Path
$start.WorkingDirectory = $root
$start.UseShellExecute = $false
$start.CreateNoWindow = $true
$start.Environment['SHADCN_STYLE'] = $Style
$start.Environment['SHADCN_TEST_TABLE_HEADER_ROLES'] = '1'
[void]$start.Environment.Remove('SHADCN_CAPTURE')
$process = [System.Diagnostics.Process]::Start($start)

try {
    $deadline = [DateTime]::UtcNow.AddSeconds(15)
    do {
        $nodes = [ordered]@{}
        $process.Refresh()
        if ($process.HasExited) { throw 'The Table fixture exited before UIA discovery' }
        if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
            $window = $element::FromHandle($process.MainWindowHandle)
            if ($window.Current.ProcessId -ne $process.Id) { throw 'Unexpected window owner' }
            foreach ($id in $expected.Keys) {
                $node = Find-UiNode $window $id
                if ($node -and $node.Current.ProcessId -eq $process.Id) {
                    $nodes[$id] = $node
                }
            }
            if ($nodes.Count -eq $expected.Count) {
                foreach ($id in $expected.Keys) {
                    $node = $nodes[$id]
                    $current = $node.Current
                    $arguments = [object[]]@($nodeHandle.GetValue($node), $ariaRoleProperty, $null)
                    $getProperty.Invoke($null, $arguments)
                    $aria = $arguments[2]
                    $want = $expected[$id]
                    if ($current.Name -cne $want.name -or $aria -cne $want.aria -or
                        $current.ControlType.ProgrammaticName -cne $want.type) {
                        throw "$id expected '$($want.name)' ($($want.aria), $($want.type)) but got '$($current.Name)' ($aria, $($current.ControlType.ProgrammaticName))"
                    }
                }
                foreach ($id in $hidden) {
                    if (Find-UiNode $window $id) { throw "Hidden cell $id appeared in Windows UIA" }
                }
                [pscustomobject]@{ style = $Style; verified = $nodes.Count; hidden = $hidden.Count } | ConvertTo-Json -Compress
                return
            }
        }
        Start-Sleep -Milliseconds 50
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Only $($nodes.Count) of $($expected.Count) Table nodes entered Windows UIA"
} finally {
    if (!$process.HasExited) {
        $null = $process.CloseMainWindow()
        if (!$process.WaitForExit(2500)) {
            $process.Kill()
            $process.WaitForExit()
        }
    }
    $process.Dispose()
}
