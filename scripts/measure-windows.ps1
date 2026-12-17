# Measures the two Windows apps the same way: size on disk, time until the window appears,
# and memory after it settles. Run from the chefs folder in PowerShell:
#
#   powershell -ExecutionPolicy Bypass -File scripts\measure-windows.ps1 -Uno "C:\path\to\uno.chefs"
#   (add -UnoBuild C:\temp\uno-x64 to measure a build you published yourself)
#
# The FerroUI app is target\release\chefs.exe (cargo build --release first).
# The Uno app is its desktop (Skia) build, published in Release by this script if it isn't yet.
# "Window appears" is when Windows reports the app's main window, not the first drawn screen.

param(
    [Parameter(Mandatory = $true)][string]$Uno,
    # A folder that already holds Uno's Chefs.exe (e.g. a self-contained win-x64 publish).
    [string]$UnoBuild = "",
    [int]$Runs = 5,
    [int]$SettleSeconds = 10
)

$ErrorActionPreference = "Stop"

function Get-FolderMB($path) {
    $bytes = (Get-ChildItem -Path $path -Recurse -File | Measure-Object -Property Length -Sum).Sum
    return [math]::Round($bytes / 1MB, 1)
}

function Measure-App($name, $exe, $workdir) {
    $times = @()
    $memory = @()
    # One run first to warm the disk cache, not counted.
    for ($i = 0; $i -le $Runs; $i++) {
        $watch = [System.Diagnostics.Stopwatch]::StartNew()
        $p = Start-Process -FilePath $exe -WorkingDirectory $workdir -PassThru
        while ($true) {
            $p.Refresh()
            if ($p.HasExited) { throw "$name exited during start" }
            if ($p.MainWindowHandle -ne [IntPtr]::Zero) { break }
            if ($watch.Elapsed.TotalSeconds -gt 60) { throw "$name showed no window in 60 s" }
            Start-Sleep -Milliseconds 10
        }
        $ms = $watch.ElapsedMilliseconds
        Start-Sleep -Seconds $SettleSeconds
        $p.Refresh()
        $mb = [math]::Round($p.PrivateMemorySize64 / 1MB)
        Stop-Process -Id $p.Id -Force
        Start-Sleep -Seconds 2
        if ($i -gt 0) {
            $times += $ms
            $memory += $mb
            Write-Host ("  {0} run {1}: window after {2} ms, {3} MB" -f $name, $i, $ms, $mb)
        }
    }
    $sortedT = $times | Sort-Object
    $sortedM = $memory | Sort-Object
    return [pscustomobject]@{
        App              = $name
        "Window (ms)"    = $sortedT[[int][math]::Floor($Runs / 2)]
        "Memory (MB)"    = $sortedM[[int][math]::Floor($Runs / 2)]
    }
}

# FerroUI
$ferro = Join-Path (Get-Location) "target\release\chefs.exe"
if (-not (Test-Path $ferro)) { throw "No ${ferro}: run cargo build --release first" }

# Uno: publish the desktop build in Release if needed
$unoProject = Join-Path $Uno "Chefs\Chefs.csproj"
if (-not (Test-Path $unoProject)) { throw "No ${unoProject}: -Uno must be the uno.chefs folder" }
$unoOut = if ($UnoBuild) { $UnoBuild } else { Join-Path $Uno "Chefs\bin\Release\net10.0-desktop\publish-measure" }
if (-not (Test-Path (Join-Path $unoOut "Chefs.exe"))) {
    Write-Host "Publishing Uno's desktop build (Release), once..."
    dotnet publish $unoProject -c Release -f net10.0-desktop -p:TargetFrameworkOverride=net10.0-desktop -o $unoOut
    if ($LASTEXITCODE -ne 0) { throw "dotnet publish failed" }
}
$unoExe = Join-Path $unoOut "Chefs.exe"

Write-Host "Measuring FerroUI..."
$a = Measure-App "FerroUI" $ferro (Split-Path $ferro)
Write-Host "Measuring Uno..."
$b = Measure-App "Uno" $unoExe $unoOut

$a | Add-Member -NotePropertyName "Size (MB)" -NotePropertyValue ([math]::Round((Get-Item $ferro).Length / 1MB, 1))
$b | Add-Member -NotePropertyName "Size (MB)" -NotePropertyValue (Get-FolderMB $unoOut)
$a | Add-Member -NotePropertyName "Files" -NotePropertyValue 1
$b | Add-Member -NotePropertyName "Files" -NotePropertyValue ((Get-ChildItem -Path $unoOut -Recurse -File).Count)

Write-Host ""
Write-Host ("Median of {0} runs, memory after {1} s:" -f $Runs, $SettleSeconds)
$a, $b | Format-Table -AutoSize
