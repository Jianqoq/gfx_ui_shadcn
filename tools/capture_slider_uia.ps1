param(
    [Parameter(Mandatory=$true)][string]$Executable,
    [string]$TargetCase='label-and-reference',
    [ValidateSet('nova','vega')][string]$Style='nova',
    [ValidateSet('light','dark')][string]$Mode='light',
    [Parameter(Mandatory=$true)][string]$Output
)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -Path (Join-Path $PSScriptRoot 'windows_uia_properties.cs')
$taskExecutable=(Resolve-Path -LiteralPath $Executable).Path
$taskHash=(Get-FileHash -LiteralPath $taskExecutable -Algorithm SHA256).Hash.ToLowerInvariant()
$env:SHADCN_STYLE=$Style
$env:SHADCN_MODE=$Mode
$env:SHADCN_SLIDER_CASE=$TargetCase
Remove-Item Env:\SHADCN_CAPTURE -ErrorAction SilentlyContinue
$taskInfo=[System.Diagnostics.ProcessStartInfo]::new()
$taskInfo.FileName=$taskExecutable
$taskInfo.WorkingDirectory=Split-Path -Parent $PSScriptRoot
$taskInfo.UseShellExecute=$false
# Hide the helper console while allowing the owned native regression window to render.
$taskInfo.CreateNoWindow=$true
$taskProcess=[System.Diagnostics.Process]::Start($taskInfo)
try {
    for($taskTry=0;$taskTry -lt 50;$taskTry++) {
        Start-Sleep -Milliseconds 100
        $taskProcess.Refresh()
        if($taskProcess.HasExited){throw 'Owned example exited before UIA observation'}
        if($taskProcess.MainWindowHandle -ne [IntPtr]::Zero){break}
    }
    if($taskProcess.MainWindowHandle -eq [IntPtr]::Zero){throw 'No owned native window handle'}
    $taskElement=[System.Windows.Automation.AutomationElement]::FromHandle($taskProcess.MainWindowHandle)
    if($taskElement.Current.ProcessId -ne $taskProcess.Id){throw 'UIA handle belongs to another process'}
    $taskResults=@()
    for($taskTry=0;$taskTry -lt 20;$taskTry++) {
        Start-Sleep -Milliseconds 100
        $taskNodes=[ShadcnPlatformUia.Reader]::Read($taskProcess.MainWindowHandle,$taskProcess.Id)
        $taskResults=@(foreach($taskNode in $taskNodes) {
            $taskType=[System.Windows.Automation.ControlType]::LookupById([int]$taskNode['control_type'])
            [pscustomobject]@{id=$taskNode['id'];role=$taskType.ProgrammaticName;name=$taskNode['name'];help=$taskNode['help'];full_description=$taskNode['full_description']}
        })
        if(@($taskResults|Where-Object role -eq 'ControlType.Slider').Count -gt 0){break}
    }
    if((Get-FileHash -LiteralPath $taskExecutable -Algorithm SHA256).Hash.ToLowerInvariant() -ne $taskHash){throw 'Executable changed during UIA observation'}
    $taskResult=[pscustomobject]@{
        scope='Public Windows UIA COM name, FullDescription and HelpText from only the newly spawned native example; actual speech is not measured'
        style=$Style;mode=$Mode;case=$TargetCase;native_executable_sha256=$taskHash
        full_component_parity=$false
        nodes=$taskResults
    }
    [System.IO.File]::WriteAllText([System.IO.Path]::GetFullPath($Output),($taskResult|ConvertTo-Json -Depth 7)+[char]10,[System.Text.UTF8Encoding]::new($false))
} finally {
    if(-not $taskProcess.HasExited) {
        $taskProcess.CloseMainWindow()|Out-Null
        if(-not $taskProcess.WaitForExit(5000)){Stop-Process -Id $taskProcess.Id}
    }
}
