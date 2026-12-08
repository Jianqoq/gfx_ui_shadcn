param([Parameter(Mandatory = $true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$element = [System.Windows.Automation.AutomationElement]
$descendants = [System.Windows.Automation.TreeScope]::Descendants
$pattern = [System.Windows.Automation.ValuePattern]::Pattern
$exe = (Resolve-Path -LiteralPath $Executable).Path
$executableHash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()

function Wait-Otp([scriptblock]$Read, [string]$Description) {
    $deadline = [DateTime]::UtcNow.AddSeconds(4)
    do {
        $value = & $Read
        if ($value) { return $value }
        Start-Sleep -Milliseconds 35
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Input OTP timed out waiting for $Description"
}

function Find-OtpEditor($Process) {
    $Process.Refresh()
    if ($Process.HasExited) { throw "Input OTP fixture exited with code $($Process.ExitCode)" }
    if ($Process.MainWindowHandle -eq [IntPtr]::Zero) { return }
    $root = $element::FromHandle($Process.MainWindowHandle)
    if ($root.Current.ProcessId -ne $Process.Id) { throw 'Unexpected Input OTP fixture owner' }
    $byId = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, 'otp')
    $root.FindFirst($descendants, $byId)
}

function Measure-Otp([string]$Style, [string]$Mode) {
    $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
    $start.WorkingDirectory = (Get-Location).Path
    $start.UseShellExecute = $false
    [void]$start.Environment.Remove('SHADCN_CAPTURE')
    $start.Environment['SHADCN_STYLE'] = $Style
    $start.Environment['SHADCN_MODE'] = $Mode
    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $field = Wait-Otp { Find-OtpEditor $process } 'the editor'
        if ($field.Current.ProcessId -ne $process.Id) { throw 'Unexpected Input OTP editor owner' }
        $provider = $null
        if (!$field.TryGetCurrentPattern($pattern, [ref]$provider)) { throw 'Missing OTP Value Pattern' }
        $states = @(foreach ($phase in 'empty', 'entered', 'cleared') {
            if ($phase -eq 'entered') {
                $provider.SetValue('12')
                $expectedValue = '12'
                $expectedHelp = ''
            } else {
                if ($phase -eq 'cleared') { $provider.SetValue('') }
                $expectedValue = ''
                $expectedHelp = 'Six-digit code'
            }
            try {
                Wait-Otp {
                    $provider.Current.Value -ceq $expectedValue -and
                        [string]$field.Current.HelpText -ceq $expectedHelp
                } "$phase value and HelpText" | Out-Null
            } catch {
                throw "$Style/$Mode $phase has value '$($provider.Current.Value)' and HelpText '$($field.Current.HelpText)'"
            }
            if ($field.Current.Name -cne 'Verification code') {
                throw 'Input OTP accessible name changed when its HelpText updated'
            }
            [ordered]@{
                phase = $phase
                name = $field.Current.Name
                help_text = [string]$field.Current.HelpText
                value = $provider.Current.Value
            }
        })
        [ordered]@{ style = $Style; mode = $Mode; states = $states }
    } finally {
        if (!$process.HasExited) {
            [void]$process.CloseMainWindow()
            if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
        }
        $process.Dispose()
    }
}

$profiles = @(foreach ($style in 'nova', 'vega') {
    foreach ($mode in 'light', 'dark') { Measure-Otp $style $mode }
})
if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ine $executableHash) {
    throw 'The Input OTP executable changed during capture'
}
$output = Join-Path (Get-Location) 'artifacts/native-input-otp-placeholder.json'
[System.IO.Directory]::CreateDirectory((Split-Path $output)) | Out-Null
$report = [ordered]@{ executable = $executableHash; profiles = $profiles }
[System.IO.File]::WriteAllText($output, (ConvertTo-Json $report -Depth 7) + [Environment]::NewLine)
"$($profiles.Count) Windows Input OTP HelpText profiles verified"
