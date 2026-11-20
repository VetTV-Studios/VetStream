[CmdletBinding()]
param(
    [int] $RecordSeconds = 30,
    [string] $OutFile = "$PSScriptRoot\BENCHMARK.md"
)

$ErrorActionPreference = 'Continue'
$oursExe = 'C:\Users\Vet\vetstream-obs\build_vetstream\rundir\RelWithDebInfo\bin\64bit\obs64.exe'
$stockExe = 'C:\Program Files\obs-studio\bin\64bit\obs64.exe'
$oursRundir = 'C:\Users\Vet\vetstream-obs\build_vetstream\rundir\RelWithDebInfo'

function Get-TreeSizeMB($path, $excludePdb) {
    $files = Get-ChildItem $path -Recurse -File
    if ($excludePdb) { $files = $files | Where-Object { $_.Extension -ne '.pdb' } }
    [math]::Round(($files | Measure-Object Length -Sum).Sum / 1MB, 1)
}

function Invoke-Bench($label, $exe, $extraArgs, $logDir) {
    $before = Get-Date
    $sw = [Diagnostics.Stopwatch]::StartNew()
    $p = Start-Process $exe -ArgumentList (@('--multi', '--disable-updater', '--collection', 'VetStream', '--profile', 'VetStream') + $extraArgs) -WorkingDirectory (Split-Path $exe) -PassThru
    $deadline = (Get-Date).AddSeconds(60)
    while (-not $p.HasExited -and -not $p.MainWindowTitle -and (Get-Date) -lt $deadline) {
        Start-Sleep -Milliseconds 100; $p.Refresh()
    }
    $coldStart = [math]::Round($sw.Elapsed.TotalSeconds, 2)
    Start-Sleep -Seconds $RecordSeconds
    $p.Refresh()
    $idleMB = if (-not $p.HasExited) { [math]::Round($p.WorkingSet64 / 1MB, 1) } else { 0 }
    if (-not $p.HasExited) {
        $p.CloseMainWindow() | Out-Null
        Start-Sleep -Seconds 5
        if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
    }
    Start-Sleep -Seconds 2
    $log = Get-ChildItem $logDir -Filter *.txt | Where-Object LastWriteTime -ge $before.AddSeconds(-2) | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    $lagged = 'n/a'; $skipped = 'n/a'
    if ($log) {
        $text = Get-Content $log.FullName -Raw
        if ($text -match 'Number of lagged frames due to rendering lag/stalls: ([\d,]+)') { $lagged = $Matches[1] }
        if ($text -match 'Number of skipped frames due to encoding lag: ([\d,]+)') { $skipped = $Matches[1] }
    }
    [pscustomobject]@{
        Build = $label
        ColdStartSeconds = $coldStart
        IdleRAMMB = $idleMB
        LaggedFrames = $lagged
        SkippedFrames = $skipped
        Log = if ($log) { $log.Name } else { 'none' }
    }
}

$results = @()
$results += Invoke-Bench 'VetStream (stripped 33.0.1)' $oursExe @('--portable', '--startrecording') "$oursRundir\config\obs-studio\logs"
Start-Sleep -Seconds 5
$results += Invoke-Bench 'Stock OBS 33.0.1' $stockExe @('--startrecording') "$env:APPDATA\obs-studio\logs"

$oursMB = Get-TreeSizeMB $oursRundir $true
$stockMB = Get-TreeSizeMB 'C:\Program Files\obs-studio' $false

$lines = @(
    '# VetStream v1 benchmark gate',
    '',
    "Date: $(Get-Date -Format 'yyyy-MM-dd HH:mm')  |  Machine: $env:COMPUTERNAME (i5-12450H, 32 GB RAM per OBS log)",
    "Install payload: VetStream rundir without PDBs = $oursMB MB; stock OBS install = $stockMB MB.",
    '',
    '| Build | Cold start (s) | Idle RAM (MB) | Lagged frames | Skipped frames |',
    '|---|---|---|---|---|'
)
foreach ($r in $results) {
    $lines += "| $($r.Build) | $($r.ColdStartSeconds) | $($r.IdleRAMMB) | $($r.LaggedFrames) | $($r.SkippedFrames) |"
}
$lines += @(
    '',
    "Method: fresh process per run, time to main-window title, working set after the record window,",
    "recording runs for $RecordSeconds s (--startrecording), then OBS is closed via CloseMainWindow;",
    'same VetStream scene collection + profile for both builds. Lagged/skipped frames are',
    'parsed from each run''s OBS log. Dynamic game content will stress the encoder harder than',
    'the template scenes used here; treat frame numbers as a pipeline sanity gate, not a',
    'worst-case gaming benchmark.'
)
$lines -join "`n" | Set-Content $OutFile -Encoding UTF8
$results | Format-Table -AutoSize
Write-Output "Wrote $OutFile"
