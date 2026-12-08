param(
    [Parameter(Mandatory=$true)][string]$Ustx,
    [Parameter(Mandatory=$true)][string]$OutputBase,
    [Parameter(Mandatory=$true)][string]$OpenUtauRoot,
    [Parameter(Mandatory=$true)][string]$SingerId,
    [string]$VoiceColor = ''
)
$ErrorActionPreference = 'Stop'
$core = Join-Path $OpenUtauRoot 'OpenUtau.Core.dll'
[System.Reflection.Assembly]::LoadFrom($core) | Out-Null
$pm = [OpenUtau.Core.PathManager]::Inst
foreach ($name in @('RootPath', 'DataPath', 'CachePath')) {
    $value = if ($name -eq 'CachePath') { Join-Path $OpenUtauRoot 'Cache' } else { $OpenUtauRoot }
    $pm.GetType().GetProperty($name).GetSetMethod($true).Invoke($pm, [object[]]@([string]$value)) | Out-Null
}
$doc = [OpenUtau.Core.DocManager]::Inst
$doc.Initialize([System.Threading.Thread]::CurrentThread, [System.Threading.Tasks.TaskScheduler]::Default)
$null = Add-Type -TypeDefinition 'public static class PerformHeadlessPost { private static readonly System.Collections.Concurrent.ConcurrentQueue<System.Action> Queue = new System.Collections.Concurrent.ConcurrentQueue<System.Action>(); public static void Post(System.Action action) { Queue.Enqueue(action); } public static void Drain() { System.Action action; while (Queue.TryDequeue(out action)) { action(); } } }' -PassThru
$post = [System.Delegate]::CreateDelegate([System.Action[System.Action]], [PerformHeadlessPost].GetMethod('Post'))
$doc.PostOnUIThread = $post
$flags = [System.Reflection.BindingFlags]'Instance,Public,NonPublic'
[OpenUtau.Core.SingerManager]::Inst.SearchAllSingers()
$project = [OpenUtau.Core.Format.Ustx]::Load((Resolve-Path -LiteralPath $Ustx).Path)
$doc.GetType().GetProperty('Project', $flags).GetSetMethod($true).Invoke($doc, [object[]]@($project)) | Out-Null
if ($project.tracks.Count -ne 1 -or $project.parts.Count -ne 1) { throw 'engine host requires one track and one voice part' }
foreach ($track in $project.tracks) {
    if ([OpenUtau.Core.Ustx.UTrack].GetField('singer').GetValue($track) -ne $SingerId) { throw 'USTX singer differs from engine job' }
    $singer = [OpenUtau.Core.Ustx.UTrack].GetProperty('Singer').GetValue($track)
    if ($null -eq $singer) { throw 'registered singer was not found by OpenUtau' }
    [OpenUtau.Core.Ustx.USinger].GetMethod('EnsureLoaded').Invoke($singer, @()) | Out-Null
}
$project.ValidateFull()
if ($VoiceColor) {
    $track = $project.tracks[0]
    [OpenUtau.Core.Ustx.UTrack].GetMethod('GetSupportedExps').Invoke($track, [object[]]@($project)) | Out-Null
    $descriptor = [OpenUtau.Core.Ustx.UTrack].GetProperty('VoiceColorExp').GetValue($track)
    if ($null -eq $descriptor) { throw 'singer has no voice-color expression' }
    $options = [OpenUtau.Core.Ustx.UExpressionDescriptor].GetField('options').GetValue($descriptor)
    $colorIndex = [Array]::IndexOf($options, $VoiceColor)
    if ($colorIndex -lt 0) { throw "singer does not provide voice color: $VoiceColor" }
    [OpenUtau.Core.Ustx.UExpressionDescriptor].GetProperty('CustomDefaultValue').SetValue($descriptor, [float]$colorIndex)
}
$until = [DateTime]::UtcNow.AddSeconds(30)
do {
    [PerformHeadlessPost]::Drain()
    $phonemeCount = [OpenUtau.Core.Ustx.UVoicePart].GetField('phonemes').GetValue($project.parts[0]).Count
    if ($phonemeCount -gt 0) { break }
    Start-Sleep -Milliseconds 20
} while ([DateTime]::UtcNow -lt $until)
if ($phonemeCount -eq 0) { throw 'phonemizer produced no phonemes within 30 seconds' }
$outputDirectory = Split-Path -Parent $OutputBase
New-Item -ItemType Directory -Force -Path $outputDirectory | Out-Null
$renderTask = [OpenUtau.Core.PlaybackManager]::Inst.RenderToFiles($project, $OutputBase)
while (-not $renderTask.IsCompleted) {
    [PerformHeadlessPost]::Drain()
    Start-Sleep -Milliseconds 20
}
[PerformHeadlessPost]::Drain()
$renderTask.GetAwaiter().GetResult() | Out-Null
$outputs = @(Get-ChildItem -LiteralPath $outputDirectory -Filter '*.wav' | Where-Object { $_.Name.StartsWith([IO.Path]::GetFileNameWithoutExtension($OutputBase) + '_') })
if ($outputs.Count -ne 1 -or $outputs[0].Length -le 46) { throw 'OpenUtau did not create one nonempty track WAV' }
Write-Output $outputs[0].FullName
