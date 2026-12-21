# Teste de fumaça do instalador NSIS no Windows.
#
# Instala em modo silencioso (por usuário), abre o app, espera o WebView2 subir, fecha a janela
# como o usuário faria (WM_CLOSE) e confere que ele continua na bandeja; abre de novo (a segunda
# instância só traz a janela de volta); encerra com `--quit` e confere: código de saída 0,
# "encerrando" no log, WAL vazio e nenhum processo do app ou do WebView2 restante. Por fim, desinstala.
#
# Uso: pwsh scripts/smoke-windows.ps1 -Installer <LawCRM_x.y.z_x64-setup.exe> [-Out smoke-out]
param(
  [Parameter(Mandatory = $true)][string]$Installer,
  [string]$Out = "smoke-out"
)
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $Out | Out-Null

function Fail($msg) { Write-Host "`nFALHOU: $msg" -ForegroundColor Red; exit 1 }
function Step($msg) { Write-Host "`n==> $msg" }

$InstallDir = Join-Path $env:LOCALAPPDATA "LawCRM"
$DataDir = Join-Path $env:APPDATA "seuescritorio\LawCRM\data"
$WebViewDir = Join-Path $env:LOCALAPPDATA "br.com.seuescritorio.lawcrm"

function WebViewProcs {
  Get-CimInstance Win32_Process -Filter "Name = 'msedgewebview2.exe'" |
    Where-Object { $_.CommandLine -like "*br.com.seuescritorio.lawcrm*" }
}
function LogFile { Get-ChildItem (Join-Path $DataDir "logs") -Filter "lawcrm.*.log" -ErrorAction SilentlyContinue | Select-Object -First 1 }

Step "Instalando (silencioso, por usuário)"
$p = Start-Process -FilePath (Resolve-Path $Installer) -ArgumentList "/S" -Wait -PassThru
if ($p.ExitCode -ne 0) { Fail "instalador saiu com $($p.ExitCode)" }
$exe = Get-ChildItem $InstallDir -Filter "*.exe" | Where-Object { $_.Name -notlike "uninstall*" } | Select-Object -First 1
if (-not $exe) { Fail "executável não encontrado em $InstallDir" }
Write-Host "instalado: $($exe.FullName)"
if (-not (Test-Path (Join-Path $InstallDir "uninstall.exe"))) { Fail "desinstalador ausente" }

Step "Abrindo o app"
$app = Start-Process -FilePath $exe.FullName -PassThru
$ok = $false
for ($i = 0; $i -lt 90; $i++) {
  Start-Sleep -Seconds 1
  if ($app.HasExited) { Fail "o app terminou sozinho (código $($app.ExitCode))" }
  $app.Refresh()
  $log = LogFile
  $db = Test-Path (Join-Path $DataDir "lawcrm.sqlite3")
  if ($log -and $db -and $app.MainWindowHandle -ne 0 -and (WebViewProcs)) { $ok = $true; break }
}
if (-not $ok) { Fail "janela/WebView2/banco não apareceram em 90 s" }
if (-not (Select-String -Path (LogFile).FullName -Pattern "iniciando LawCRM" -Quiet)) { Fail "log sem 'iniciando LawCRM'" }
if (-not (Test-Path (Join-Path $DataDir "lawcrm.sqlite3"))) { Fail "banco não foi criado em $DataDir" }
Start-Sleep -Seconds 5
if ($app.HasExited) { Fail "o app caiu após abrir" }
Get-CimInstance Win32_Process | Where-Object { $_.Name -eq $exe.Name -or $_.CommandLine -like "*br.com.seuescritorio.lawcrm*" } |
  Select-Object ProcessId, ParentProcessId, Name | Format-Table | Out-String | Set-Content (Join-Path $Out "processos.txt")

Step "Fechando a janela (WM_CLOSE): deve continuar na bandeja"
if (-not $app.CloseMainWindow()) { Fail "CloseMainWindow falhou" }
Start-Sleep -Seconds 3
if ($app.HasExited) { Fail "fechar a janela deveria manter o app rodando na bandeja" }
if (-not (WebViewProcs)) { Fail "WebView2 encerrou com o app na bandeja" }

Step "Abrindo de novo: a segunda instância só traz a janela de volta"
$second = Start-Process -FilePath $exe.FullName -PassThru
if (-not $second.WaitForExit(30000)) { Fail "a segunda instância não saiu" }
$shown = $false
for ($i = 0; $i -lt 15; $i++) {
  Start-Sleep -Seconds 1
  $app.Refresh()
  if ($app.MainWindowHandle -ne 0) { $shown = $true; break }
}
if (-not $shown) { Fail "a janela não voltou ao abrir o app de novo" }
if ($app.HasExited) { Fail "o app principal encerrou" }

Step "Encerrando com --quit"
$quit = Start-Process -FilePath $exe.FullName -ArgumentList "--quit" -PassThru
if (-not $quit.WaitForExit(30000)) { Fail "lawcrm --quit não saiu" }
if (-not $app.WaitForExit(30000)) { Fail "o app não encerrou em 30 s após --quit" }
if ($app.ExitCode -ne 0) { Fail "código de saída $($app.ExitCode)" }

$left = $null
for ($i = 0; $i -lt 15; $i++) {
  Start-Sleep -Seconds 1
  $left = @(WebViewProcs) + @(Get-Process -Name $exe.BaseName -ErrorAction SilentlyContinue)
  if ($left.Count -eq 0) { break }
}
if ($left.Count -ne 0) { $left | Format-Table | Out-String | Write-Host; Fail "processos restantes após fechar" }

$logPath = (LogFile).FullName
Copy-Item $logPath (Join-Path $Out "lawcrm.log")
if (-not (Select-String -Path $logPath -Pattern "encerrando LawCRM" -Quiet)) { Fail "log sem 'encerrando LawCRM'" }
$wal = Join-Path $DataDir "lawcrm.sqlite3-wal"
if ((Test-Path $wal) -and ((Get-Item $wal).Length -gt 0)) { Fail "WAL não foi esvaziado no encerramento" }

Step "Desinstalando"
Start-Process -FilePath (Join-Path $InstallDir "uninstall.exe") -ArgumentList "/S" -Wait | Out-Null
# o desinstalador NSIS se copia para %TEMP% e termina em segundo plano
for ($i = 0; $i -lt 30 -and (Test-Path $exe.FullName); $i++) { Start-Sleep -Seconds 1 }
if (Test-Path $exe.FullName) { Fail "executável continua instalado após desinstalar" }
if (-not (Test-Path (Join-Path $DataDir "lawcrm.sqlite3"))) { Fail "desinstalar não deve apagar os dados do usuário" }

Write-Host "`n==> OK: instalou, abriu, ficou na bandeja ao fechar, voltou ao abrir de novo, encerrou limpo com --quit (código 0, sem processos restantes) e desinstalou mantendo os dados." -ForegroundColor Green
