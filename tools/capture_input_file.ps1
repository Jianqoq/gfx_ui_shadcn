param(
    [Parameter(Mandatory = $true)][string]$Executable,
    [ValidateSet('nova', 'vega')][string[]]$Style = @('nova', 'vega'),
    [ValidateSet('light', 'dark')][string[]]$Mode = @('light', 'dark')
)

$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class FileInputFixtureDialog
{
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern IntPtr FindWindowEx(IntPtr parent, IntPtr previous, string cls, string name);
    [DllImport("user32.dll")]
    private static extern uint GetWindowThreadProcessId(IntPtr window, out int pid);
    [DllImport("user32.dll")]
    private static extern IntPtr GetWindow(IntPtr window, uint command);
    [DllImport("user32.dll")]
    private static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] public static extern bool IsWindow(IntPtr window);
    [DllImport("user32.dll")] private static extern IntPtr GetDlgItem(IntPtr dialog, int id);
    [DllImport("user32.dll")] private static extern bool PostMessage(IntPtr window, uint message, IntPtr wparam, IntPtr lparam);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern IntPtr SendMessageTimeout(IntPtr window, uint message, IntPtr wparam, string text,
        uint flags, uint timeout, out IntPtr result);

    public static bool Choose(IntPtr dialog, string filenames)
    {
        const uint setText = 0x000C;
        const uint abortIfHung = 0x0002;
        var filename = GetDlgItem(dialog, 1148);
        if (filename == IntPtr.Zero) return false;
        var combo = FindWindowEx(filename, IntPtr.Zero, "ComboBox", null);
        if (combo == IntPtr.Zero) return false;
        var edit = FindWindowEx(combo, IntPtr.Zero, "Edit", null);
        if (edit == IntPtr.Zero) return false;
        IntPtr status;
        if (SendMessageTimeout(edit, setText, IntPtr.Zero, filenames, abortIfHung, 3000, out status) == IntPtr.Zero
            || status == IntPtr.Zero)
            throw new InvalidOperationException("The native file name field rejected the test paths");
        return Press(dialog, 1);
    }

    public static bool Press(IntPtr dialog, int id)
    {
        const uint buttonClick = 0x00F5;
        var button = GetDlgItem(dialog, id);
        return button != IntPtr.Zero && PostMessage(button, buttonClick, IntPtr.Zero, IntPtr.Zero);
    }

    public static IntPtr Find(int processId)
    {
        const uint ownerCommand = 4;
        var window = IntPtr.Zero;
        while ((window = FindWindowEx(IntPtr.Zero, window, "#32770", "shadcn/ui - Select fixture files")) != IntPtr.Zero)
        {
            int dialogProcess, ownerProcess;
            GetWindowThreadProcessId(window, out dialogProcess);
            var owner = GetWindow(window, ownerCommand);
            if (dialogProcess == processId && owner != IntPtr.Zero && IsWindowVisible(window))
            {
                GetWindowThreadProcessId(owner, out ownerProcess);
                if (ownerProcess == processId) return window;
            }
        }
        return IntPtr.Zero;
    }
}
'@
$exe = (Resolve-Path -LiteralPath $Executable).Path
$output = Join-Path (Get-Location) 'artifacts/input-desktop'
$data = Join-Path $output 'chooser-files'
[void][IO.Directory]::CreateDirectory($data)
$paths = @('Lighthouse.png', '雨.jpg') | ForEach-Object {
    $file = Join-Path $data $_
    [IO.File]::WriteAllBytes($file, [byte[]]@(0))
    $file
}

function Wait-For([scriptblock]$Read, [string]$Description, $Process) {
    $deadline = [DateTime]::UtcNow.AddSeconds(10)
    do {
        $value = & $Read
        if ($value) { return $value }
        if ($Process.HasExited) { throw "The file input fixture exited with code $($Process.ExitCode)" }
        Start-Sleep -Milliseconds 30
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "The file input fixture did not reach $Description"
}

function Read-Dialog($Process) {
    # The shell's UIA view exposes its item browser separately from the native dialog controls.
    $window = [FileInputFixtureDialog]::Find($Process.Id)
    if ($window -ne [IntPtr]::Zero) { $window }
}

$executableHash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
$runs = @(foreach ($skin in $Style) {
    foreach ($scheme in $Mode) {
        foreach ($multiple in @($false, $true)) {
            $suffix = $multiple.ToString().ToLowerInvariant()
            $report = Join-Path $output "native-file-input-$skin-$scheme-$suffix.json"
            $started = [DateTime]::UtcNow
            $start = [System.Diagnostics.ProcessStartInfo]::new($exe)
            $start.WorkingDirectory = (Get-Location).Path
            $start.UseShellExecute = $false
            $start.Environment['SHADCN_STYLE'] = $skin
            $start.Environment['SHADCN_MODE'] = $scheme
            $start.Environment['SHADCN_CAPTURE'] = '1'
            [void]$start.Environment.Remove('SHADCN_MULTIPLE')
            if ($multiple) { $start.Environment['SHADCN_MULTIPLE'] = '1' }
            $process = [System.Diagnostics.Process]::Start($start)
            try {
                $open = Wait-For { Read-Dialog $process } 'the Windows Open dialog' $process
                $chosen = if ($multiple) { ($paths | ForEach-Object { '"' + $_ + '"' }) -join ' ' } else { $paths[0] }
                Wait-For { [FileInputFixtureDialog]::Choose($open, $chosen) } 'file selection' $process | Out-Null
                Wait-For { ![FileInputFixtureDialog]::IsWindow($open) } 'the first chooser closing' $process | Out-Null
                $open = Wait-For { Read-Dialog $process } 'the second Windows Open dialog' $process
                Wait-For { [FileInputFixtureDialog]::Press($open, 2) } 'the Cancel button' $process | Out-Null
                Wait-For {
                    $item = Get-Item -LiteralPath $report -ErrorAction SilentlyContinue
                    $item -and $item.LastWriteTimeUtc -ge $started
                } 'the native interaction report' $process | Out-Null
                if (!$process.WaitForExit(10000)) { throw 'The file input fixture did not close after capture' }
                if ($process.ExitCode -ne 0) { throw "File input fixture exited with code $($process.ExitCode)" }
                Write-Host "$skin/$scheme multiple=$multiple chose existing files and cancelled a second dialog"
                [ordered]@{ style = $skin; mode = $scheme; multiple = $multiple; picked = $true; cancelled = $true }
            } finally {
                if (!$process.HasExited) {
                    [void]$process.CloseMainWindow()
                    if (!$process.WaitForExit(2000)) { $process.Kill(); $process.WaitForExit() }
                }
                $process.Dispose()
            }
        }
    }
})

if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant() -ne $executableHash) {
    throw 'The capture used different executable builds'
}
[IO.File]::WriteAllText((Join-Path $output 'windows-dialogs.json'), (
    [ordered]@{ executable = $executableHash; profiles = $runs } | ConvertTo-Json -Depth 5
) + [Environment]::NewLine)
