# Windows PowerShell 5.1. Solo lee contadores locales. No abre ni cierra aplicaciones.
param(
    [ValidateSet('growthdock', 'nexus', 'rocketdock')]
    [string]$Dock = 'growthdock',
    [ValidateRange(2, 600)]
    [int]$Samples = 61
)
$ErrorActionPreference = 'Stop'

# Los nombres de los contadores de Windows dependen del idioma instalado.
$perflib = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Perflib'
$labels = (Get-ItemProperty -LiteralPath "$perflib\CurrentLanguage" -Name Counter).Counter
function Get-DockCounterName([string]$Number) {
    $index = [array]::IndexOf($labels, $Number)
    if ($index -lt 0) { throw "Contador de Windows no disponible: $Number" }
    $labels[$index + 1]
}
$category = [System.Diagnostics.PerformanceCounterCategory]::new((Get-DockCounterName 230))
$idKey = Get-DockCounterName 784        # ID Process
$parentKey = Get-DockCounterName 1410  # Creating Process ID
$memoryKey = Get-DockCounterName 1478  # Working Set - Private
$cpuKey = Get-DockCounterName 6        # % Processor Time

function Get-DockSnapshot {
    $data = $category.ReadCategory()
    $names = @($data[$idKey].Keys | Where-Object { $_ -match "^$Dock(#\d+)?$" })
    if ($names.Count -ne 1) { throw "Se necesita una instancia de $Dock. Detectadas: $($names.Count)" }
    $main = $names[0]
    $processIds = @($data[$idKey][$main].RawValue)
    $views = @($data[$idKey].Keys | Where-Object { $_ -match '^msedgewebview2(#\d+)?$' })
    do {
        $children = @($views | Where-Object {
            $_ -notin $names -and $data[$parentKey][$_].RawValue -in $processIds
        })
        foreach ($child in $children) {
            $names += $child
            $processIds += $data[$idKey][$child].RawValue
        }
    } while ($children.Count)
    if ($Dock -eq 'growthdock' -and $names.Count -lt 2) {
        throw 'No se pudo incluir WebView2. Muestra incompleta.'
    }
    $bytes = 0L
    $cpu = 0L
    foreach ($instance in $names) {
        $bytes += $data[$memoryKey][$instance].RawValue
        $cpu += $data[$cpuKey][$instance].RawValue
    }
    [pscustomobject]@{
        Identity = ($processIds | Sort-Object) -join ','
        Count = $names.Count
        Main = $data[$memoryKey][$main].RawValue / 1MB
        Total = $bytes / 1MB
        MainCPU = $data[$cpuKey][$main].RawValue
        CPU = $cpu
        Time = $data[$cpuKey][$main].Sample.TimeStamp100nSec
    }
}

function Get-DockStats($Values) {
    $sorted = @($Values | Sort-Object)
    $half = ($sorted.Count - 1) / 2
    $median = ($sorted[[math]::Floor($half)] + $sorted[[math]::Ceiling($half)]) / 2
    [ordered]@{
        median = [math]::Round($median, 2)
        p95 = [math]::Round($sorted[[math]::Ceiling(0.95 * $sorted.Count) - 1], 2)
        min = [math]::Round($sorted[0], 2)
        max = [math]::Round($sorted[-1], 2)
    }
}

# La primera lectura puede tardar mientras Windows carga los contadores.
$null = Get-DockSnapshot
$clock = [System.Diagnostics.Stopwatch]::StartNew()
$rows = for ($i = 0; $i -lt $Samples; $i++) {
    $delay = $i * 1000 - $clock.ElapsedMilliseconds
    if ($delay -gt 0) { Start-Sleep -Milliseconds $delay }
    $row = Get-DockSnapshot
    if ($i -eq 0) { $identity = $row.Identity; $clock.Restart() }
    if ($row.Identity -ne $identity) { throw 'Cambiaron los procesos del dock. Repite la prueba.' }
    $row
}
$elapsed = $rows[-1].Time - $rows[0].Time
if ($elapsed -le 0) { throw 'Contadores de tiempo no disponibles.' }
$ratio = ($rows[-1].CPU - $rows[0].CPU) / $elapsed / [Environment]::ProcessorCount
[ordered]@{
    dock = $Dock
    samples = $Samples
    seconds = [math]::Round($elapsed / 1e7, 2)
    logicalCPUs = [Environment]::ProcessorCount
    processes = $rows[0].Count
    privateMainMiB = Get-DockStats $rows.Main
    privateWithWebView2MiB = Get-DockStats $rows.Total
    cpuMainPercent = [math]::Round(100 * ($rows[-1].MainCPU - $rows[0].MainCPU) / $elapsed / [Environment]::ProcessorCount, 3)
    cpuPercent = [math]::Round(100 * $ratio, 3)
} | ConvertTo-Json
