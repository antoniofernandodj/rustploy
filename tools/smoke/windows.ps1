# Abre o app num Windows de verdade e prova que a janela aparece: usado pelo CI (windows-smoke.yml e release.yml).
#   powershell -File tools/smoke/windows.ps1 -Exe CAMINHO\rustploy-gui.exe -Out PASTA
param([Parameter(Mandatory)][string]$Exe, [Parameter(Mandatory)][string]$Out, [int]$Seconds = 25)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Out = (Resolve-Path $Out).Path
$env:RUST_BACKTRACE = '1'
Get-CimInstance Win32_VideoController | Select-Object Name, DriverVersion | Format-List | Out-String | Write-Host

$Start = Get-Date
$App = Start-Process -FilePath $Exe -PassThru -WorkingDirectory (Split-Path $Exe) `
    -RedirectStandardError "$Out\stderr.txt" -RedirectStandardOutput "$Out\stdout.txt"
$null = $App.Handle   # sem isto o ExitCode vem vazio
Start-Sleep -Seconds $Seconds
$App.Refresh()

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$Area = [System.Windows.Forms.SystemInformation]::VirtualScreen
$Shot = New-Object System.Drawing.Bitmap $Area.Width, $Area.Height
[System.Drawing.Graphics]::FromImage($Shot).CopyFromScreen($Area.Location, [System.Drawing.Point]::Empty, $Area.Size)
$Shot.Save("$Out\tela.png")

Get-Content "$Out\stderr.txt", "$Out\stdout.txt" | Select-Object -First 60 | Write-Host
Get-WinEvent -FilterHashtable @{ LogName = 'Application'; Level = 2; StartTime = $Start } -ErrorAction SilentlyContinue |
    Select-Object -First 5 -ExpandProperty Message | Write-Host
if ($App.HasExited) { throw "o app fechou sozinho (código $($App.ExitCode))" }
if ($App.MainWindowHandle -eq 0) { throw 'o app está rodando, mas sem janela' }
Write-Host "janela aberta: '$($App.MainWindowTitle)', $([int]($App.WorkingSet64 / 1MB)) MB"
$App | Stop-Process -Force
