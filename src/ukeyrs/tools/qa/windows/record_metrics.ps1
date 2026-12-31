[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateNotNullOrEmpty()][int[]]$ProcessId,
    [Parameter(Mandatory)][ValidateSet('Off', 'On')][string]$Mode,
    [Parameter(Mandatory)][ValidateSet('Idle', 'Typing', 'AfterTyping', 'AfterSwitch', 'AfterRest')][string]$Phase,
    [Parameter(Mandatory)][ValidateSet('Idle', 'Cpu', 'Memory')][string]$Load,
    [Parameter(Mandatory)][ValidateRange(1, 3)][int]$Trial,
    [ValidateRange(1, 86400)][int]$Samples = 30
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT') { throw 'Windows performance counters are required.' }
if ($ProcessId.Count -ne @($ProcessId | Sort-Object -Unique).Count -or @($ProcessId | Where-Object { $_ -le 0 }).Count -gt 0) {
    throw 'Specify distinct positive process IDs.'
}
$processes = @(Get-Process -Id $ProcessId)
foreach ($process in $processes) { $null = $process.Handle }
Add-Type -AssemblyName System.Windows.Forms
$filter = ($ProcessId | ForEach-Object { "IDProcess = $_" }) -join ' OR '
$remote = [System.Windows.Forms.SystemInformation]::TerminalServerSession
$cores = [Environment]::ProcessorCount
$peak = @{}
$clock = [Diagnostics.Stopwatch]::StartNew()

function New-SampleRow([string]$Id, [long]$PrivateBytes, [long]$WorkingSet, [double]$Cpu) {
    $peak[$Id] = [Math]::Max([long]$peak[$Id], $PrivateBytes)
    [pscustomobject]@{
        Trial = $Trial; Mode = $Mode; Phase = $Phase; Load = $Load; Remote = $remote
        Sample = $index; ElapsedMs = $elapsed; ProcessId = $Id
        PrivateMiB = $PrivateBytes / 1MB; WorkingSetMiB = $WorkingSet / 1MB
        SampledPeakPrivateMiB = $peak[$Id] / 1MB; CpuPercent = $Cpu / $cores
        SystemCpuPercent = $systemCpu; AvailableMiB = $available
    }
}

for ($index = 1; $index -le $Samples; $index++) {
    if ($index -gt 1) { Start-Sleep -Seconds 1 }
    $systemCpu = (Get-CimInstance Win32_PerfFormattedData_PerfOS_Processor -Filter "Name='_Total'" -Property PercentProcessorTime).PercentProcessorTime
    $available = (Get-CimInstance Win32_PerfFormattedData_PerfOS_Memory -Property AvailableMBytes).AvailableMBytes
    $rows = @(Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Filter $filter -Property IDProcess,PrivateBytes,WorkingSet,PercentProcessorTime)
    $elapsed = $clock.ElapsedMilliseconds
    # PID が再利用された場合、別プロセスの値を同じ試行に混ぜない。
    # Không gộp số liệu của tiến trình khác vào cùng lượt khi Windows tái sử dụng PID.
    foreach ($process in $processes) {
        if ($process.HasExited -or @($rows | Where-Object IDProcess -eq $process.Id).Count -ne 1) {
            throw "Process $($process.Id) exited or its counters are unavailable. Discard this trial."
        }
    }
    $privateTotal = $workingTotal = $cpuTotal = 0L
    foreach ($row in $rows) {
        $privateTotal += $row.PrivateBytes
        $workingTotal += $row.WorkingSet
        $cpuTotal += $row.PercentProcessorTime
        New-SampleRow $row.IDProcess $row.PrivateBytes $row.WorkingSet $row.PercentProcessorTime
    }
    New-SampleRow 'Group' $privateTotal $workingTotal $cpuTotal
}
