param([Parameter(Mandatory = $true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

$element = [System.Windows.Automation.AutomationElement]
$treeScope = [System.Windows.Automation.TreeScope]::Descendants
$textType = [System.Windows.Automation.ControlType]::Text
$invoke = [System.Windows.Automation.InvokePattern]::Pattern
$exe = (Resolve-Path -LiteralPath $Executable).Path
$exeHash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
$browser = Get-Content -LiteralPath artifacts/browser-code-block.json -Raw | ConvertFrom-Json

function Find-CodePart($Window, [string]$Id) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($element::AutomationIdProperty, $Id)
    $Window.FindFirst($treeScope, $condition)
}

function Read-CodeBlockScene($Scene) {
    $expected = $Scene.phases[0].state.readable
    if ($null -eq $expected) { throw 'Browser capture is missing Code Block readable text' }
    $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
    $start.WorkingDirectory = (Get-Location).Path
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    foreach ($key in 'SHADCN_CAPTURE', 'SHADCN_TEST_CODE_RAIL', 'SHADCN_TEST_CODE_NESTED') {
        [void]$start.Environment.Remove($key)
    }
    $start.Environment['SHADCN_STYLE'] = $Scene.style
    $start.Environment['SHADCN_MODE'] = $Scene.mode
    $start.Environment['SHADCN_CASE'] = $Scene.kind
    $process = [System.Diagnostics.Process]::Start($start)
    $key = "$($Scene.style)-$($Scene.mode)-$($Scene.kind)"
    try {
        $source = $null
        $deadline = [DateTime]::UtcNow.AddSeconds(10)
        do {
            $process.Refresh()
            if ($process.HasExited) { throw "Code Block fixture $key closed early" }
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) {
                $window = $element::FromHandle($process.MainWindowHandle)
                if ($window.Current.ProcessId -ne $process.Id) { throw 'Unexpected Code Block window owner' }
                $source = Find-CodePart $window 'code-source'
                if ($source) { break }
            }
            Start-Sleep -Milliseconds 50
        } while ([DateTime]::UtcNow -lt $deadline)
        if (!$source) { throw "Missing Code Block source for $key" }
        $viewport = Find-CodePart $window 'code-viewport'
        if ($viewport.Current.Name -cne $expected.viewport -or !$viewport.Current.IsKeyboardFocusable) {
            throw "Code Block viewport must be named and keyboard focusable in $key"
        }

        $data = $source.Current
        if ($data.ControlType -ne $textType -or $data.Name -cne $expected.source) {
            throw "Code Block source in $key published $($data.ControlType.ProgrammaticName) and text '$($data.Name)'"
        }
        $title = Find-CodePart $window 'code-title'
        if ($null -ne $expected.title -and
            (!$title -or $title.Current.ControlType -ne $textType -or $title.Current.Name -cne $expected.title)) {
            throw "Missing readable Code Block title in $key"
        }
        $footer = Find-CodePart $window 'code-footer'
        $footerName = $null
        if ($null -ne $expected.footer) {
            if (!$footer) { throw "Missing Code Block footer in $key" }
            $condition = [System.Windows.Automation.PropertyCondition]::new($element::ControlTypeProperty, $textType)
            $footerName = $footer.FindFirst($treeScope, $condition).Current.Name
            if ($footerName -cne $expected.footer) { throw "Missing readable Code Block footer in $key" }
        }
        $copy = Find-CodePart $window 'code-copy'
        $copyName = $null
        if ($copy) {
            $action = $null
            if ($copy.Current.Name -cne 'Copy' -or !$copy.Current.IsKeyboardFocusable -or
                !$copy.TryGetCurrentPattern($invoke, [ref]$action)) {
                throw "Code Block copy action is not exposed in $key"
            }
            $copyName = $copy.Current.Name
        }
        if ($copyName -cne $Scene.phases[0].state.copy) { throw "Unexpected Code Block copy presence in $key" }
        [ordered]@{
            scene = $key; viewport = $viewport.Current.Name; source = $data.Name
            title = $(if ($title) { $title.Current.Name }); footer = $footerName; copy = $copyName
        }
    } finally {
        if (!$process.HasExited) {
            [void]$process.CloseMainWindow()
            if (!$process.WaitForExit(2500)) { $process.Kill(); $process.WaitForExit() }
        }
        $process.Dispose()
    }
}

$states = @(foreach ($scene in $browser.scenes) { Read-CodeBlockScene $scene })
if ($states.Count -ne 24) { throw "Expected 24 Code Block accessibility scenarios" }
if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ine $exeHash) {
    throw 'Code Block executable changed during capture'
}
$paths = @(
    'Cargo.lock', 'examples/code_block.rs', 'examples/code_block/scene.rs',
    'reference/capture-code-block.mjs', 'reference/code-block.tsx', 'reference/package-lock.json',
    'src/code_block/chrome.rs', 'src/code_block/content/body.rs', 'src/code_block/document.rs',
    'src/code_block/tests.rs', 'tools/capture_code_block_uia.ps1', 'upstream/base/code-block.tsx'
)
$sources = [ordered]@{}
foreach ($path in $paths) {
    $resolved = (Resolve-Path -LiteralPath $path).Path
    $content = [System.IO.File]::ReadAllText($resolved).Replace("`r`n", "`n")
    $hash = [System.Security.Cryptography.SHA256]::HashData([System.Text.Encoding]::UTF8.GetBytes($content))
    $sources[$path] = [Convert]::ToHexString($hash).ToLowerInvariant()
}
$report = [ordered]@{ browser = $browser.browser; executable = $exeHash; scenes = $states; sources = $sources }
$output = Join-Path (Get-Location) 'artifacts/code-block-uia.json'
[System.IO.File]::WriteAllText($output, ((ConvertTo-Json $report -Depth 5) + [Environment]::NewLine))
Write-Output "$($states.Count) Code Block Windows UI Automation scenes matched the browser content"
