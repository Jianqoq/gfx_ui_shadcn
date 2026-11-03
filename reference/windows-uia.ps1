# Real Windows UIA transactions, scoped strictly to a browser/native fixture process we own.
param([Parameter(Mandatory=$true)][int]$TargetProcessId, [string]$Action='inspect', [string]$TargetName='', [int]$Occurrence=0)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$scope=[System.Windows.Automation.TreeScope]
$element=[System.Windows.Automation.AutomationElement]
function FindProperty($root,$scopeValue,$property,$value) {
    $root.FindFirst($scopeValue,(New-Object System.Windows.Automation.PropertyCondition($property,$value)))
}
$window=FindProperty $element::RootElement $scope::Children $element::ProcessIdProperty $TargetProcessId
if(!$window){throw 'Owned fixture window is not available'}
$owner=FindProperty $window $scope::Descendants $element::NameProperty 'Fruit'
if(!$owner){throw 'Fixture select is not available'}
$target=$owner
if($TargetName -and $Action -notin @('key','mutate')){
    $matches=$owner.FindAll($scope::Descendants,(New-Object System.Windows.Automation.PropertyCondition($element::NameProperty,$TargetName)))
    if($Occurrence -ge $matches.Count){throw 'Requested option is not exposed'}
    $target=$matches[$Occurrence]
}
function Info($node) {
    $data=@{name=$node.Current.Name;id=$node.Current.AutomationId;type=$node.Current.ControlType.ProgrammaticName;focusable=$node.Current.IsKeyboardFocusable;focused=$node.Current.HasKeyboardFocus;enabled=$node.Current.IsEnabled;offscreen=$node.Current.IsOffscreen;patterns=@($node.GetSupportedPatterns()|ForEach-Object{$_.ProgrammaticName})}
    $p=$null
    if($node.TryGetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern,[ref]$p)){$data.selected=$p.Current.IsSelected}
    $p=$null
    if($node.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern,[ref]$p)){$data.value=$p.Current.Value;$data.readonly=$p.Current.IsReadOnly}
    $p=$null
    if($node.TryGetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern,[ref]$p)){$data.expansion=$p.Current.ExpandCollapseState.ToString()}
    $data
}
$result=@{ok=$true}
try {
    switch($Action) {
        'inspect' {}
        'key' {
            if($TargetName -ne 'ArrowDown'){throw 'Unsupported native fixture key'}
            Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class UiaFixtureKey { [DllImport("user32.dll", SetLastError=true)] public static extern bool PostMessageW(IntPtr hwnd, uint message, UIntPtr key, IntPtr data); }'
            $hwnd=[IntPtr]$window.Current.NativeWindowHandle
            if($hwnd -eq [IntPtr]::Zero){throw 'Owned fixture has no native handle'}
            if(![UiaFixtureKey]::PostMessageW($hwnd,0x100,[UIntPtr]::new([UInt64]40),[IntPtr]::new([Int64]0x01500001))){throw 'Native key press failed'}
            if(![UiaFixtureKey]::PostMessageW($hwnd,0x101,[UIntPtr]::new([UInt64]40),[IntPtr]::new([Int64]0xC1500001L))){throw 'Native key release failed'}
        }
        'mutate' {
            $fixture=FindProperty $window $scope::Descendants $element::AutomationIdProperty 'fixture-command'
            if(!$fixture){throw 'Native fixture mutation endpoint is unavailable'}
            $fixture.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).SetValue($TargetName)
        }
        'focus' {$target.SetFocus()}
        'expand' {$owner.GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern).Expand()}
        'collapse' {$owner.GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern).Collapse()}
        'invoke' {$target.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()}
        'select' {$target.GetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern).Select()}
        'add' {$target.GetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern).AddToSelection()}
        'remove' {$target.GetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern).RemoveFromSelection()}
        default {throw 'Unknown UIA action'}
    }
} catch {
    $errorValue=$_.Exception
    while($errorValue.InnerException){$errorValue=$errorValue.InnerException}
    $result.ok=$false;$result.error=@{hresult=$errorValue.HResult;type=$errorValue.GetType().FullName}
}
$result.owner=Info $owner
$result.children=@($owner.FindAll($scope::Descendants,[System.Windows.Automation.Condition]::TrueCondition)|ForEach-Object{Info $_})
$case=FindProperty $window $scope::Descendants $element::AutomationIdProperty 'case'
if($case){$p=$null;if($case.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern,[ref]$p)){$result.native=$p.Current.Value|ConvertFrom-Json}}
$result|ConvertTo-Json -Depth 12 -Compress
