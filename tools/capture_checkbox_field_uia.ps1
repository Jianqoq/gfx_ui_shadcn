param(
    [Parameter(Mandatory=$true)][int]$TargetProcessId,
    [string]$AutomationIds = 'group,a,b,solo'
)
$ErrorActionPreference = 'Stop'
Add-Type -Path (Join-Path $PSScriptRoot 'windows_uia_properties.cs')

$process = Get-Process -Id $TargetProcessId
if ($process.MainWindowHandle -eq [IntPtr]::Zero) {
    throw "The owned Field fixture has no UIA window"
}
$expected = $AutomationIds -split ','
$nodes = [ordered]@{}
foreach ($node in [ShadcnPlatformUia.Reader]::Read($process.MainWindowHandle, $TargetProcessId)) {
    $id = $node['id']
    if ($id -in $expected) {
        if ($nodes.Contains($id)) { throw "Duplicate fixture automation ID $id" }
        $description = $node['full_description']
        if (-not $description) { $description = $node['help'] }
        $nodes[$id] = [ordered]@{name = $node['name']; description = $description}
    }
}
if ($nodes.Count -ne $expected.Count) { throw "The native provider published $($nodes.Count) of $($expected.Count) Field controls" }
$nodes | ConvertTo-Json -Compress -Depth 4