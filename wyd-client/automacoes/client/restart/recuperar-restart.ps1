# recuperar-restart.ps1 - recuperacao da sessao da automacao de Restart/last_city.
#
# Le o estado fora do repositorio em
# %LOCALAPPDATA%\WYD\automacoes\logs\restart-ativa.json, encerra o ECAP/cliente
# da execucao interrompida, fecha a captura, repoe WYD.exe/serverlist.bin/sn.bin
# no diretorio do cliente A e para o relay dev-only iniciado pelo wrapper
# (/tmp/relay-restart.pid). Roda pelo executar.sh em INT/TERM/saida anormal ou
# manualmente:
#   bash wyd-client/automacoes/client/executar.sh restart/recuperar-restart.ps1
# Nao imprime credenciais. Texto ASCII puro (PowerShell 5.1 sem BOM).

param([string]$EstadoArquivo = '')

$ErrorActionPreference = 'Stop'
. (Join-Path (Split-Path -Parent $PSScriptRoot) 'comum\wyd-comum.ps1')

if (-not $EstadoArquivo) {
  $EstadoArquivo = Join-Path (Get-WydLogsRoot) 'restart-ativa.json'
}
if (-not (Test-Path -LiteralPath $EstadoArquivo -PathType Leaf)) {
  Write-Host 'RECUPERACAO_RESTART estado=ausente'
  exit 0
}

$st = $null
try {
  $st = Get-Content -LiteralPath $EstadoArquivo -Raw -ErrorAction Stop | ConvertFrom-Json
} catch {
  Write-Host ('RECUPERACAO_RESTART estado=ilegivel erro=' + [string]$_.Exception.Message)
  exit 1
}

$captureRoot = [string]$st.capture_root
$binDir = [string]$st.bin_dir
if (-not $binDir) { $binDir = Get-WydBinDir }
if (-not $captureRoot) { $captureRoot = Get-WydCaptureRootPadrao }
$cli = Join-Path $binDir 'wyd-captura.exe'

function Get-EcapPid {
  param([string]$SessionDir)
  if (-not $SessionDir) { return 0 }
  $estado = Read-WydCliState -SessionDir $SessionDir
  if ($estado -and $estado.pid) { return [int]$estado.pid }
  return 0
}

function Stop-ProcNome {
  param([string]$Nome)
  foreach ($p in @(Get-Process -Name $Nome -ErrorAction SilentlyContinue)) {
    try { $p | Stop-Process -Force -ErrorAction SilentlyContinue } catch {}
  }
}

foreach ($nomeProc in @('WYD', 'WYDLauncher')) { Stop-ProcNome -Nome $nomeProc }
Start-Sleep -Milliseconds 500

$resultados = @()
$tudoOk = $true
$sessoes = @(
  [pscustomobject]@{ Nome = 'A'; Sessao = [string]$st.sessao_a; ClienteDir = [string]$st.cliente_dir_a }
)

foreach ($s in $sessoes) {
  $okSessao = $true
  $sessionDir = ''
  if ($s.Sessao) { $sessionDir = Join-Path $captureRoot $s.Sessao }
  if ($s.Sessao -and (Test-Path -LiteralPath $sessionDir)) {
    $pidEcap = Get-EcapPid -SessionDir $sessionDir
    $procEcap = if ($pidEcap -gt 0) { Get-Process -Id $pidEcap -ErrorAction SilentlyContinue } else { $null }
    if ($procEcap -and $procEcap.ProcessName -eq 'wyd-capture-endpoint') {
      if (Test-Path -LiteralPath $cli) {
        $outLog = Join-Path (Get-WydLogsRoot) ($s.Sessao + '.recuperar.stop.out.log')
        $errLog = Join-Path (Get-WydLogsRoot) ($s.Sessao + '.recuperar.stop.err.log')
        $argTexto = @('stop', '--capture-root', ('"' + $captureRoot + '"'), '--session-id', ('"' + $s.Sessao + '"')) -join ' '
        try {
          $sp = Start-Process -FilePath $cli -ArgumentList $argTexto -PassThru -WindowStyle Hidden -RedirectStandardOutput $outLog -RedirectStandardError $errLog
          $fimSp = (Get-Date).AddSeconds(4)
          while (-not $sp.HasExited -and (Get-Date) -lt $fimSp) { Start-Sleep -Milliseconds 150 }
          if (-not $sp.HasExited) { try { $sp | Stop-Process -Force -ErrorAction SilentlyContinue } catch {} }
        } catch {}
      }
      $procEcap = Get-Process -Id $pidEcap -ErrorAction SilentlyContinue
      if ($procEcap -and $procEcap.ProcessName -eq 'wyd-capture-endpoint') {
        try { Stop-Process -Id $pidEcap -Force -ErrorAction SilentlyContinue } catch {}
      }
    }
    if (Test-Path -LiteralPath $cli) {
      try { & $cli stop --capture-root $captureRoot --session-id $s.Sessao 2>&1 | Out-Null } catch {}
    }
    try {
      $r = Restore-WydEstadoCliente -ClientDir $s.ClienteDir -SessionDir $sessionDir -CaptureRoot $captureRoot
      if (-not $r.Ok) { $okSessao = $false }
    } catch { $okSessao = $false }
  } elseif ($s.ClienteDir) {
    try {
      $r = Restore-WydEstadoCliente -ClientDir $s.ClienteDir -SessionDir '' -CaptureRoot $captureRoot
      if (-not $r.Ok) { $okSessao = $false }
    } catch { $okSessao = $false }
  }
  $est = $null
  if ($s.ClienteDir) {
    try { $est = Get-WydEstadoCliente -ClientDir $s.ClienteDir } catch { $est = $null }
  }
  $arquivosOk = [bool]($est -and $est.Ok)
  if (-not $arquivosOk) { $okSessao = $false; $tudoOk = $false }
  $resultados += [pscustomobject]@{ Nome = $s.Nome; Sessao = $s.Sessao; Ok = $okSessao; Arquivos = $arquivosOk }
}

Stop-ProcNome -Nome 'wyd-capture-endpoint'
Stop-ProcNome -Nome 'WYD'
Stop-ProcNome -Nome 'WYDLauncher'
foreach ($p in @(Get-Process -Name 'wyd-captura' -ErrorAction SilentlyContinue)) {
  try { $p | Stop-Process -Force -ErrorAction SilentlyContinue } catch {}
}
Start-Sleep -Milliseconds 300

$relayParado = $false
try {
  $cmdRelay = "if [ -f /tmp/relay-restart.pid ]; then p=$(cat /tmp/relay-restart.pid); if ps -p $p -o args= 2>/dev/null | grep -q relay_restart.py; then kill $p 2>/dev/null || true; fi; rm -f /tmp/relay-restart.pid; fi; echo ok"
  $saidaRelay = & wsl.exe -e sh -lc $cmdRelay 2>$null
  $relayParado = [bool]($saidaRelay -match 'ok')
} catch { $relayParado = $false }

$restantes = 0
foreach ($nomeProc in @('WYD', 'WYDLauncher', 'wyd-capture-endpoint', 'wyd-captura')) {
  $restantes += @(Get-Process -Name $nomeProc -ErrorAction SilentlyContinue).Count
}
if ($restantes -gt 0) { $tudoOk = $false }

foreach ($r in $resultados) {
  Write-Host ("RECUPERACAO_RESTART cliente={0} sessao={1} ok={2} arquivos_originais={3}" -f $r.Nome, $r.Sessao, $r.Ok, $r.Arquivos)
}
Write-Host ("RECUPERACAO_RESTART ok={0} processos_restantes={1} relay_parado={2}" -f $tudoOk, $restantes, $relayParado)

if ($tudoOk) {
  try { Remove-Item -LiteralPath $EstadoArquivo -Force -ErrorAction SilentlyContinue } catch {}
  exit 0
}
Write-Host ('RECUPERACAO_RESTART estado_preservado=' + $EstadoArquivo)
exit 1
