# Abre o app num Windows de verdade e prova que a janela aparece: usado pelo CI (windows-smoke.yml e release.yml).
#   powershell -File tools/smoke/windows.ps1 -Exe CAMINHO\rustploy-gui.exe -Out PASTA
# -Crash panic|fault|abort derruba a partida com a placa de vídeo: o app tem de aparecer mesmo assim, por software
# (sozinho em panic e fault; no segundo clique em abort, que não dá para interceptar).
param([Parameter(Mandatory)][string]$Exe, [Parameter(Mandatory)][string]$Out, [int]$Seconds = 20, [string]$Crash = '')
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Out = (Resolve-Path $Out).Path
$env:RUST_BACKTRACE = '1'
Get-CimInstance Win32_VideoController | Select-Object Name, DriverVersion | Format-List | Out-String | Write-Host

if ($Crash) { $env:RUSTPLOY_SIMULATE_CRASH = $Crash; Remove-Item "$env:APPDATA\rustploy\startup-state" -ErrorAction SilentlyContinue }
$Start = Get-Date
$App = Start-Process -FilePath $Exe -PassThru -WorkingDirectory (Split-Path $Exe) `
    -RedirectStandardError "$Out\stderr.txt" -RedirectStandardOutput "$Out\stdout.txt"
$null = $App.Handle   # sem isto o ExitCode vem vazio
Start-Sleep -Seconds $Seconds
$App.Refresh()
$Data = "$env:APPDATA\rustploy"
if ($Crash) {
    if (-not $App.HasExited) { throw "a queda simulada ($Crash) não derrubou o app" }
    Write-Host "queda simulada: código $($App.ExitCode)"
    if ($Crash -eq 'abort') { Start-Process -FilePath $Exe; Start-Sleep -Seconds $Seconds }
    $App = Get-Process rustploy-gui -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $App) { throw 'o app não se reabriu depois da queda' }
    $null = $App.Handle
}
Get-Content "$Data\rustploy-gui.log" -Encoding UTF8 -ErrorAction SilentlyContinue | Select-Object -First 25 | Write-Host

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
$App | Wait-Process -Timeout 10 -ErrorAction SilentlyContinue
# O app trava este arquivo, e o Windows só solta a trava um instante depois de o processo acabar.
$State = $null
for ($Try = 1; $null -eq $State; $Try++) {
    try { $State = "$(Get-Content "$Data\startup-state" -ErrorAction Stop)" } catch {
        Write-Host "startup-state, tentativa ${Try}: $($_.Exception.Message)"
        if ($Try -ge 20) { throw }
        Start-Sleep -Milliseconds 500
    }
}
Write-Host "startup-state: '$State'"
if ($Crash -and $State -notlike 'software *') { throw 'depois da queda, a partida deveria ficar por software' }
if (-not $Crash -and $State) { throw 'uma partida boa deveria apagar a marca' }
