# Measures Quick Resume (prototype) on a real game, once a second, while you play:
#   powershell -NoProfile -ExecutionPolicy Bypass -File qa\quick-resume.ps1 -Name DeadCells
# -Name is the game's program without ".exe". Switch Quick Resume on in the game's options, play,
# press PS, wait, start another game, come back. The summary comes after -Seconds (60), when the
# game closes, or on Ctrl+C.
# It only reads. The numbers are for the game's own process, in MB.
param([Parameter(Mandatory)][string]$Name, [string]$Out = "$env:TEMP\quick-resume-$Name.csv", [int]$Seconds = 60)

$game = Get-Process -Name $Name -ErrorAction SilentlyContinue | Sort-Object WorkingSet64 -Descending | Select-Object -First 1
if (-not $game) { Write-Host "$Name is not running. Start it, then run this again."; exit 1 }
$rows = [Collections.Generic.List[object]]::new()
$mb = { param($v) [int]($v / 1MB) }
Write-Host "Watching $Name ($($game.Id)). Ctrl+C ends."
$end = (Get-Date).AddSeconds($Seconds)
try {
    while (-not $game.HasExited -and (Get-Date) -lt $end) {
        $t0 = Get-Date
        $game.Refresh()
        $held = -not ($game.Threads | Where-Object { $_.ThreadState -ne 'Wait' -or $_.WaitReason -ne 'Suspended' })
        $gpu = Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUProcessMemory -Filter "Name LIKE 'pid[_]$($game.Id)[_]%'" -ErrorAction SilentlyContinue
        $os = Get-CimInstance Win32_OperatingSystem
        $row = [pscustomobject]@{
            Time = $t0.ToString('HH:mm:ss'); Held = $held; Answers = $game.Responding
            Memory = & $mb $game.WorkingSet64; Private = & $mb $game.PrivateMemorySize64
            Video = & $mb ($gpu | Measure-Object DedicatedUsage -Sum).Sum
            VideoInRam = & $mb ($gpu | Measure-Object SharedUsage -Sum).Sum
            FreeRam = [int]($os.FreePhysicalMemory / 1KB); Cpu = [math]::Round($game.TotalProcessorTime.TotalSeconds, 1)
        }
        $rows.Add($row)
        Write-Host ("{0}  {1,-7}  memory {2,6}  video {3,6}  free RAM {4,6}" -f $row.Time, $(if ($held) { 'held' } else { 'running' }), $row.Memory, $row.Video, $row.FreeRam)
        Start-Sleep -Milliseconds ([math]::Max(0, 1000 - ((Get-Date) - $t0).TotalMilliseconds))
    }
} finally {
    $rows | Export-Csv -NoTypeInformation -Path $Out
    $run = $rows | Where-Object { -not $_.Held }; $held = $rows | Where-Object Held
    Write-Host "`n$Name, saved to $Out"
    Write-Host "  running: memory up to $(($run | Measure-Object Memory -Maximum).Maximum) MB, video up to $(($run | Measure-Object Video -Maximum).Maximum) MB"
    if ($held) { Write-Host "  held:    memory down to $(($held | Measure-Object Memory -Minimum).Minimum) MB, video down to $(($held | Measure-Object Video -Minimum).Minimum) MB, $(@($held).Count) samples" }
    else { Write-Host "  never held: is Quick Resume on for it, and is anti-cheat software running? sofa.exe --log says why." }
    Write-Host "  $(if ($game.HasExited) { 'The game ended.' } else { 'The game is still running.' })"
}
