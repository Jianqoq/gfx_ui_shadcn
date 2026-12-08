param([Parameter(Mandatory = $true)][string]$Executable)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$element = [System.Windows.Automation.AutomationElement]
$scope = [System.Windows.Automation.TreeScope]::Descendants
$condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, 'subject')
$exe = (Resolve-Path -LiteralPath $Executable).Path
$hash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()

function Read-ItemLink([string]$Style, [string]$Mode) {
    $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
    $start.WorkingDirectory = (Get-Location).Path
    $start.UseShellExecute = $false
    [void]$start.Environment.Remove('SHADCN_ITEM_MOTION')
    $start.Environment['SHADCN_STYLE'] = $Style
    $start.Environment['SHADCN_MODE'] = $Mode
    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $link = $null
        $deadline = [DateTime]::UtcNow.AddSeconds(5)
        do {
            if ($process.HasExited) { throw "Item fixture exited with $($process.ExitCode)" }
            $process.Refresh()
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $root = $element::FromHandle($process.MainWindowHandle)
                if ($root.Current.ProcessId -eq $process.Id) {
                    $link = $root.FindFirst($scope, $condition)
                }
            }
            if (!$link) { Start-Sleep -Milliseconds 35 }
        } while (!$link -and [DateTime]::UtcNow -lt $deadline)
        if (!$link) { throw "No Item link appeared in the fixture $Style/$Mode" }
        $name = $link.Current.Name
        $role = $link.Current.ControlType.ProgrammaticName
        if ($name -cne 'Release notes' -or $role -cne 'ControlType.Hyperlink') {
            throw "Windows UIA reported Item '$name' with $role in $Style/$Mode"
        }
        [ordered]@{ style = $Style; mode = $Mode; name = $name; role = $role }
    } finally {
        if (!$process.HasExited) {
            [void]$process.CloseMainWindow()
            if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
        }
        $process.Dispose()
    }
}

$profiles = @(foreach ($style in @('nova', 'vega')) {
    foreach ($mode in @('light', 'dark')) { Read-ItemLink $style $mode }
})
if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ine $hash) {
    throw 'The Item fixture changed during UIA capture'
}
$directory = Join-Path (Get-Location) 'artifacts/item-motion'
[void][IO.Directory]::CreateDirectory($directory)
[IO.File]::WriteAllText((Join-Path $directory 'windows-names.json'),
    ([ordered]@{ executable = $hash; profiles = $profiles } | ConvertTo-Json -Depth 5) +
    [Environment]::NewLine)
"Four Windows Item link names verified"
