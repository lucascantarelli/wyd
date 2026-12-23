# validar-dois-clientes.ps1 - validacao assistida de visibilidade com dois clientes reais WYD 7662.
#
# Execucao depende do operador e do cliente 7662 instalado localmente, com dois
# diretorios de cliente distintos e dois ECAPs (127.0.0.1:8281 e 127.0.0.2:8281)
# apontando para o mesmo canal real do wyd-server (canal 2 por padrao). O cliente
# A seleciona o canal 1 e o B o canal 2; os dois chegam ao mesmo servidor real.
#
# Cobre: selecao/entrada (CreateMob bilateral), passo na vista (Action), travessia
# de vista (RemoveMob/CreateMob), teleporte dev-only Armia<->Noatum (Action Effect=1
# + delta) e logout (RemoveMob LOGOUT), conferindo os logs do canal 2 e as duas
# capturas. O passo, a travessia e o teleporte usam cliques automaticos; a
# automacao aproxima B do portal, navega A ate o portal, clica para abrir o
# dialogo e clica em Confirmar. Se o cliente 7662 bloquear ou nao gerar Action,
# o operador assume o movimento e a automacao confere o log.
#
# Uso (via WSL, na raiz do repo):
#   bash wyd-client/automacoes/client/executar.sh visibilidade/validar-dois-clientes.ps1
#   bash wyd-client/automacoes/client/executar.sh visibilidade/validar-dois-clientes.ps1 ^
#     -ClientDirA "D:\wyd-client\client" -ClientDirB "C:\WYD\cliente-b"
#
# Nada do cliente, capturas ou evidencias e gravado no repositorio: evidencias em
# %LOCALAPPDATA%\WYD\automacoes\evidencias\visibilidade-dois-clientes-<data-hora>,
# sessoes em %LOCALAPPDATA%\WYD\automacoes\sessoes e logs em
# %LOCALAPPDATA%\WYD\automacoes\logs. Credenciais sao lidas do .env e nunca sao
# impressas. Texto ASCII puro (PowerShell 5.1 sem BOM).

param(
  [string]$CaptureRoot = '',
  [string]$ClientDirA = 'D:\wyd-client\client',
  [string]$ClientDirB = 'C:\WYD\cliente-b',
  [string]$Peer = '127.0.0.1:18282',
  [string]$HealthUrl = 'http://127.0.0.1:17102/ready',
  [string]$LogServidor = '/tmp/wyd-server-2.log',
  [string]$SessionIdBase = '',
  [string]$Scenario = 'F-cena',
  [string]$Operador = 'Automacao Dev',
  [string]$EvidenciasDir = '',
  [switch]$SemSalvarEvidencias
)

$ErrorActionPreference = 'Stop'
. (Join-Path (Split-Path -Parent $PSScriptRoot) 'comum\wyd-comum.ps1')

$script:Inicio = Get-Date
$script:SemSalvarEvidencias = [bool]$SemSalvarEvidencias
$script:EvRoot = $EvidenciasDir
$script:LogCanal = $LogServidor
$script:BinDir = Get-WydBinDir
$script:CaptureRoot = if ($CaptureRoot) { $CaptureRoot } else { Get-WydCaptureRootPadrao }
$script:ClientDirA = $ClientDirA.TrimEnd('\')
$script:ClientDirB = $ClientDirB.TrimEnd('\')
$script:Peer = $Peer
$script:Scenario = $Scenario
$script:Operador = $Operador
$script:Resultados = New-Object System.Collections.ArrayList
$script:EstadoArquivo = ''
$script:EstadoGravado = $false
$script:LogsDir = Get-WydLogsRoot
$script:FluxoOk = $false

if (-not $script:EvRoot) {
  $script:EvRoot = Join-Path (Get-WydEvidenciasRoot) ('visibilidade-dois-clientes-' + $script:Inicio.ToString('yyyyMMdd-HHmmss'))
}
$script:EvA = Join-Path $script:EvRoot 'cliente-a'
$script:EvB = Join-Path $script:EvRoot 'cliente-b'
$script:EstadoArquivo = Join-Path $script:LogsDir 'visibilidade-ativa.json'

if ($script:EvRoot -match '(?i)repositorios[\\/]wyd' -or $script:EvRoot -match '(?i)^\\\\wsl') {
  throw 'evidencias nao podem ficar no repositorio; use um diretorio fora de wyd'
}
if ($script:CaptureRoot -match '(?i)repositorios[\\/]wyd' -or $script:CaptureRoot -match '(?i)^\\\\wsl') {
  throw 'capturas nao podem ficar no repositorio; use um diretorio fora de wyd'
}
if ($script:ClientDirA -ieq $script:ClientDirB) {
  throw 'ClientDirA e ClientDirB precisam ser diretorios distintos'
}
if ($script:Scenario -notmatch '^[A-Za-z0-9._-]+$') { throw 'Scenario invalido' }
if ($script:Peer -notmatch '^127\.\d+\.\d+\.\d+:\d+$') { throw 'Peer deve ser host IPv4 de loopback e porta (ex.: 127.0.0.1:18282)' }
if ($script:LogCanal.StartsWith('/') -and $script:LogCanal -notmatch '^/[A-Za-z0-9._/-]+$') {
  throw 'caminho WSL do log invalido'
}

if (-not (Test-Path -LiteralPath $script:EvRoot)) {
  New-Item -ItemType Directory -Path $script:EvRoot -Force | Out-Null
}
foreach ($dir in @($script:EvA, $script:EvB)) {
  if (-not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
}
if (-not (Test-Path -LiteralPath $script:LogsDir)) {
  New-Item -ItemType Directory -Path $script:LogsDir -Force | Out-Null
}

if (-not $SessionIdBase) { $SessionIdBase = 'visib-auto-' + $script:Inicio.ToString('yyyyMMdd-HHmmss') }
if ($SessionIdBase -notmatch '^[A-Za-z0-9._-]+$') { throw 'SessionIdBase invalido' }
$script:IdSessaoA = $SessionIdBase + '-a'
$script:IdSessaoB = $SessionIdBase + '-b'

# ---------------------------------------------------------------------------
# Utilidades gerais
# ---------------------------------------------------------------------------

function Add-Resultado {
  param(
    [Parameter(Mandatory = $true)][string]$Id,
    [Parameter(Mandatory = $true)][string]$Nome,
    [Parameter(Mandatory = $true)][string]$Esperado,
    [Parameter(Mandatory = $true)][string]$Observado,
    [Parameter(Mandatory = $true)][ValidateSet('PASS', 'FALHA', 'LIMITE', 'BLOQUEADO', 'NAO_EXECUTADO')][string]$Status,
    [string]$Evidencia = ''
  )
  $r = New-WydResultado -Id $Id -Nome $Nome -Esperado $Esperado -Observado $Observado -Status $Status -Evidencia $Evidencia
  [void]$script:Resultados.Add($r)
  $sufixo = ''
  if ($Evidencia) { try { $sufixo = ' evidencia=' + (Split-Path -Leaf $Evidencia) } catch { $sufixo = ' evidencia=' + $Evidencia } }
  Write-Host ("[{0}] {1} {2} :: {3}{4}" -f $Status, $Id, $Nome, $Observado, $sufixo)
  return $r
}

function Add-Falha {
  param([string]$Id, [string]$Nome, [string]$Detalhe)
  return (Add-Resultado -Id $Id -Nome $Nome -Esperado 'execucao sem erro' -Observado $Detalhe -Status 'FALHA')
}

function Add-ResultadoOuFalhar {
  param(
    [Parameter(Mandatory = $true)][string]$Id,
    [Parameter(Mandatory = $true)][string]$Nome,
    [Parameter(Mandatory = $true)][string]$Esperado,
    [Parameter(Mandatory = $true)][string]$Observado,
    [Parameter(Mandatory = $true)][bool]$Ok,
    [string]$Evidencia = ''
  )
  $status = if ($Ok) { 'PASS' } else { 'FALHA' }
  [void](Add-Resultado -Id $Id -Nome $Nome -Esperado $Esperado -Observado $Observado -Status $status -Evidencia $Evidencia)
  if (-not $Ok) { throw ("$Id falhou: $Observado") }
}

function Get-LinhasLog {
  param([Parameter(Mandatory = $true)][string]$Caminho)
  $resultado = @()
  if (-not $Caminho) { return $resultado }
  if ($Caminho.StartsWith('/')) {
    if ($Caminho -notmatch '^/[A-Za-z0-9._/-]+$') { throw 'caminho WSL do log invalido' }
    $cmd = "test -f '" + $Caminho + "' && cat '" + $Caminho + "' || true"
    $linhas = & wsl.exe -e sh -lc $cmd 2>$null
    if ($linhas) { foreach ($l in $linhas) { $resultado += [string]$l } }
    return $resultado
  }
  if (Test-Path -LiteralPath $Caminho -PathType Leaf) {
    try {
      foreach ($l in (Get-Content -LiteralPath $Caminho -ErrorAction Stop)) { $resultado += [string]$l }
    } catch {}
  }
  return $resultado
}

function Test-LogExiste {
  param([Parameter(Mandatory = $true)][string]$Caminho)
  if ($Caminho.StartsWith('/')) {
    $cmd = "test -f '" + $Caminho + "' && echo ok || true"
    $saida = & wsl.exe -e sh -lc $cmd 2>$null
    return [bool]($saida -match 'ok')
  }
  return (Test-Path -LiteralPath $Caminho -PathType Leaf)
}

function Get-CursorLog {
  param([Parameter(Mandatory = $true)][string]$Caminho)
  return @(Get-LinhasLog -Caminho $Caminho).Count
}

function Get-LinhasDesdeLog {
  param([Parameter(Mandatory = $true)][string]$Caminho, [int]$Desde = 0)
  $todas = @(Get-LinhasLog -Caminho $Caminho)
  if ($Desde -lt 0) { $Desde = 0 }
  if ($Desde -gt $todas.Count) { $Desde = $todas.Count }
  return [pscustomobject]@{ Total = $todas.Count; Linhas = @($todas | Select-Object -Skip $Desde) }
}

function Wait-LogPadrao {
  param(
    [Parameter(Mandatory = $true)][string]$Caminho,
    [Parameter(Mandatory = $true)][int]$Desde,
    [Parameter(Mandatory = $true)][string]$Padrao,
    [Parameter(Mandatory = $true)][int]$TimeoutSec,
    [string]$Descricao = ''
  )
  $fim = (Get-Date).AddSeconds($TimeoutSec)
  do {
    $r = Get-LinhasDesdeLog -Caminho $Caminho -Desde $Desde
    $achadas = @($r.Linhas | Where-Object { $_ -match $Padrao })
    if ($achadas.Count -gt 0) {
      return [pscustomobject]@{ Ok = $true; Linhas = $r.Linhas; Total = $r.Total; Achadas = $achadas }
    }
    Start-Sleep -Milliseconds 250
  } while ((Get-Date) -lt $fim)
  $fimLinhas = Get-LinhasDesdeLog -Caminho $Caminho -Desde $Desde
  return [pscustomobject]@{ Ok = $false; Linhas = $fimLinhas.Linhas; Total = $fimLinhas.Total; Achadas = @() }
}

function Get-CampoLog {
  param([Parameter(Mandatory = $true)][string]$Linha, [Parameter(Mandatory = $true)][string]$Campo)
  if ($Linha -match ('(?:^|\s)' + [regex]::Escape($Campo) + '=([^\s]+)')) { return $Matches[1] }
  return ''
}

function Resumir-Linhas {
  param([string[]]$Linhas, [int]$Max = 3)
  $arr = @($Linhas | Where-Object { $_ } | Select-Object -Last $Max)
  if ($arr.Count -eq 0) { return '(sem linhas)' }
  $txt = ($arr -join ' | ')
  if ($txt.Length -gt 700) { $txt = $txt.Substring(0, 700) + '...' }
  return $txt
}

function Test-LinhasFalhaVisibilidade {
  param([string[]]$Linhas)
  return @($Linhas | Where-Object { $_ -match 'result=visibilidade_entrega_falhou|result=visibilidade_construcao_falhou' })
}

function Test-LinhasComFalhasConstrucao {
  param([string[]]$Linhas)
  $ruins = @()
  foreach ($l in @($Linhas)) {
    if ($l -match 'falhas_construcao=(\d+)' -and [int]$Matches[1] -gt 0) { $ruins += $l }
  }
  return $ruins
}

function Test-TcpConecta {
  param([Parameter(Mandatory = $true)][string]$Endereco, [Parameter(Mandatory = $true)][int]$Porta, [int]$TimeoutMs = 500)
  $cli = New-Object System.Net.Sockets.TcpClient
  try {
    $ar = $cli.BeginConnect($Endereco, $Porta, $null, $null)
    if (-not $ar.AsyncWaitHandle.WaitOne($TimeoutMs, $false)) { return $false }
    $cli.EndConnect($ar)
    return $true
  } catch {
    return $false
  } finally {
    try { $cli.Close() } catch {}
  }
}

function Test-PortaLivre {
  param([Parameter(Mandatory = $true)][string]$Endereco, [Parameter(Mandatory = $true)][int]$Porta)
  return (-not (Test-TcpConecta -Endereco $Endereco -Porta $Porta -TimeoutMs 300))
}

function Test-ServidorPronto {
  param([Parameter(Mandatory = $true)][string]$Url)
  try {
    $r = Invoke-WebRequest -Uri $Url -UseBasicParsing -TimeoutSec 3
    return ($r.StatusCode -eq 200 -and $r.Content -match '"pronto"\s*:\s*true')
  } catch {
    return $false
  }
}

function Get-IdsProcesso {
  param([Parameter(Mandatory = $true)][string]$Nome)
  $ids = @()
  foreach ($p in @(Get-Process -Name $Nome -ErrorAction SilentlyContinue)) { $ids += [int]$p.Id }
  return $ids
}

function Wait-NovoProcesso {
  param(
    [Parameter(Mandatory = $true)][string]$Nome,
    [int[]]$IdsAntes = @(),
    [int]$TimeoutSec = 20,
    [switch]$ComJanela
  )
  $fim = (Get-Date).AddSeconds($TimeoutSec)
  do {
    foreach ($p in @(Get-Process -Name $Nome -ErrorAction SilentlyContinue)) {
      if ($IdsAntes -contains [int]$p.Id) { continue }
      try { $p.Refresh() } catch {}
      if (-not $ComJanela -or $p.MainWindowHandle -ne [IntPtr]::Zero) { return $p }
    }
    Start-Sleep -Milliseconds 200
  } while ((Get-Date) -lt $fim)
  throw "processo nao apareceu: $Nome"
}

function Save-TelaCtx {
  param([Parameter(Mandatory = $true)]$Ctx, [Parameter(Mandatory = $true)][string]$Nome)
  if ($script:SemSalvarEvidencias -or -not $Ctx -or -not $Ctx.Wyd) { return '' }
  try {
    Focus-WydJanela $Ctx.Wyd
    Start-Sleep -Milliseconds 150
    $dir = if ($Ctx.Rotulo -eq 'A') { $script:EvA } else { $script:EvB }
    if (-not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
    $caminho = Join-Path $dir ($Nome + '.png')
    return (Save-WydPrintTela -Caminho $caminho)
  } catch {
    return ''
  }
}

function Read-Operador {
  param([Parameter(Mandatory = $true)][string]$Mensagem)
  Write-Host ''
  Write-Host ('OPERADOR: ' + $Mensagem)
  $r = Read-Host 'Pressione Enter quando terminar'
  return $r
}

# ---------------------------------------------------------------------------
# Estado fora do repositorio e recuperacao
# ---------------------------------------------------------------------------

function Write-EstadoVisibilidade {
  param([string]$Status = 'ativa')
  $obj = [ordered]@{
    status        = $Status
    inicio_utc    = $script:Inicio.ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
    operador      = $script:Operador
    capture_root  = $script:CaptureRoot
    bin_dir       = $script:BinDir
    evidencias    = $script:EvRoot
    sessao_a      = $script:IdSessaoA
    cliente_dir_a = $script:ClientDirA
    sessao_b      = $script:IdSessaoB
    cliente_dir_b = $script:ClientDirB
    log_canal     = $script:LogCanal
  }
  $obj | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $script:EstadoArquivo -Encoding UTF8
  $script:EstadoGravado = $true
}

function Remove-EstadoVisibilidade {
  try {
    if (Test-Path -LiteralPath $script:EstadoArquivo) {
      Remove-Item -LiteralPath $script:EstadoArquivo -Force -ErrorAction SilentlyContinue
    }
  } catch {}
  $script:EstadoGravado = $false
}

function ConvertTo-ArgCli {
  param([Parameter(Mandatory = $true)][string]$Valor)
  return ('"' + $Valor.Replace('"', '\"') + '"')
}

# ---------------------------------------------------------------------------
# Sessoes de captura simultaneas (uma por cliente/diretorio/ECAP)
# ---------------------------------------------------------------------------

function Get-EcapPidSessao {
  param([Parameter(Mandatory = $true)][string]$SessionDir)
  $estado = Read-WydCliState -SessionDir $SessionDir
  if ($estado -and $estado.pid) { return [int]$estado.pid }
  return 0
}

function Test-EcapSessaoAtivo {
  param([Parameter(Mandatory = $true)][string]$SessionDir)
  $pidEcap = Get-EcapPidSessao -SessionDir $SessionDir
  if ($pidEcap -le 0) { return $false }
  return [bool](Get-Process -Id $pidEcap -ErrorAction SilentlyContinue)
}

function Start-SessaoCapturaVis {
  param(
    [Parameter(Mandatory = $true)][string]$SessionId,
    [Parameter(Mandatory = $true)][string]$ClientDir,
    [Parameter(Mandatory = $true)][string]$Listen
  )
  $cli = Join-Path $script:BinDir 'wyd-captura.exe'
  $ecap = Join-Path $script:BinDir 'wyd-capture-endpoint.exe'
  if (-not (Test-Path -LiteralPath $cli)) { throw "CLI ausente: $cli" }
  if (-not (Test-Path -LiteralPath $ecap)) { throw "ECAP ausente: $ecap" }
  if (-not (Test-ServidorPronto -Url $HealthUrl)) { throw "canal real nao respondeu pronto em $HealthUrl" }
  if (-not (Backup-WydOriginais -ClientDir $ClientDir)) {
    throw "originais do cliente indisponiveis ou corrompidos em $ClientDir; recupere antes de iniciar"
  }
  $sessionDir = Join-Path $script:CaptureRoot $SessionId
  if (Test-Path -LiteralPath (Join-Path $sessionDir 'capture.wydcap')) {
    throw "sessao ja existe com captura: $sessionDir"
  }
  $outLog = Join-Path $script:LogsDir ($SessionId + '.start.out.log')
  $errLog = Join-Path $script:LogsDir ($SessionId + '.start.err.log')
  $env:WYD_CAPTURE_SEM_CLIENTE_SECS = '900'
  $env:WYD_CAPTURE_MAX_SESSAO_SECS = '3600'
  $env:WYD_CAPTURE_OCIOSO_SECS = '600'
  $cliArgs = @(
    'start', '--scenario', $script:Scenario,
    '--client', (Join-Path $ClientDir 'WYD.exe'),
    '--client-dir', $ClientDir,
    '--adapter', 'serverlist-7662', '--dois-canais',
    '--listen', $Listen,
    '--peer', $script:Peer,
    '--capture-root', $script:CaptureRoot,
    '--session-id', $SessionId,
    '--ecap', $ecap,
    '--operator', $script:Operador
  )
  $quoted = @()
  foreach ($a in $cliArgs) { $quoted += (ConvertTo-ArgCli ([string]$a)) }
  $proc = $null
  try {
    $proc = Start-Process -FilePath $cli -ArgumentList ($quoted -join ' ') -PassThru -WindowStyle Hidden -RedirectStandardOutput $outLog -RedirectStandardError $errLog
    $events = Join-Path $sessionDir 'events.jsonl'
    $fim = (Get-Date).AddSeconds(25)
    $pronto = $false
    do {
      Start-Sleep -Milliseconds 200
      if (Test-Path -LiteralPath $events) {
        try {
          $conteudo = Get-Content -LiteralPath $events -Raw -ErrorAction SilentlyContinue
          if ($conteudo -and $conteudo -match '"event"\s*:\s*"ready"') { $pronto = $true }
        } catch {}
      }
      if ($proc.HasExited -and -not $pronto) {
        $err = ''
        if (Test-Path -LiteralPath $errLog) { $err = (Get-Content -LiteralPath $errLog -Raw -ErrorAction SilentlyContinue) }
        throw "CLI start terminou sem ready (exit $($proc.ExitCode)): $($err.Trim())"
      }
    } while (-not $pronto -and (Get-Date) -lt $fim)
    if (-not $pronto) { throw "sessao nao ficou ready em 25s: $SessionId" }
    $readyLine = Get-Content -LiteralPath $events | Where-Object { $_ -match '"event"\s*:\s*"ready"' } | Select-Object -First 1
    $ready = $readyLine | ConvertFrom-Json
    $sessao = [pscustomobject]@{
      SessionId   = $SessionId
      SessionDir  = $sessionDir
      CaptureRoot = $script:CaptureRoot
      Capture     = $ready.capture
      Control     = $ready.control
      Listen      = $ready.listen
      StartProc   = $proc
      StartOut    = $outLog
      StartErr    = $errLog
      EcapPid     = (Get-EcapPidSessao -SessionDir $sessionDir)
    }
    return $sessao
  } catch {
    if ($proc -and -not $proc.HasExited) {
      try { $proc | Stop-Process -Force -ErrorAction SilentlyContinue } catch {}
    }
    $pidEcap = Get-EcapPidSessao -SessionDir $sessionDir
    if ($pidEcap -gt 0) { try { Stop-Process -Id $pidEcap -Force -ErrorAction SilentlyContinue } catch {} }
    if (Test-Path -LiteralPath $sessionDir) {
      try { & $cli stop --capture-root $script:CaptureRoot --session-id $SessionId 2>&1 | Out-Null } catch {}
      try { [void](Restore-WydEstadoCliente -ClientDir $ClientDir -SessionDir $sessionDir -CaptureRoot $script:CaptureRoot) } catch {}
    }
    throw
  }
}

function Close-ClienteIndividual {
  param([Parameter(Mandatory = $true)]$Ctx, [switch]$ManterLauncher)
  if ($Ctx -and $Ctx.Wyd) {
    $w = Get-Process -Id ([int]$Ctx.Wyd.Id) -ErrorAction SilentlyContinue
    if ($w) {
      try { [void]$w.CloseMainWindow() } catch {}
      Start-Sleep -Milliseconds 900
      $w = Get-Process -Id ([int]$Ctx.Wyd.Id) -ErrorAction SilentlyContinue
      if ($w) { try { $w | Stop-Process -Force -ErrorAction SilentlyContinue } catch {} }
      $fim = (Get-Date).AddSeconds(8)
      do {
        Start-Sleep -Milliseconds 150
        $hash = Get-WydArquivoHash -Caminho (Join-Path $Ctx.ClientDir 'WYD.exe')
      } while ($hash -ne $script:WydHashClienteOriginal -and (Get-Date) -lt $fim)
    }
    $Ctx.WydFechado = $true
  }
  if (-not $ManterLauncher -and $Ctx -and $Ctx.Launcher) {
    $l = Get-Process -Id ([int]$Ctx.Launcher.Id) -ErrorAction SilentlyContinue
    if ($l) { try { $l | Stop-Process -Force -ErrorAction SilentlyContinue } catch {} }
  }
  Start-Sleep -Milliseconds 200
}

function Start-ParadaSessao {
  param([Parameter(Mandatory = $true)]$Sessao)
  $cli = Join-Path $script:BinDir 'wyd-captura.exe'
  $stopProc = $null
  if (Test-WydProcesso 'wyd-capture-endpoint') {
    $jaFechou = Test-WydEventoNaSessao -SessionDir $Sessao.SessionDir -Padrao '"event"\s*:\s*"closed"'
    if (-not $jaFechou) {
      $stopOut = Join-Path $script:LogsDir ($Sessao.SessionId + '.stop1.out.log')
      $stopErr = Join-Path $script:LogsDir ($Sessao.SessionId + '.stop1.err.log')
      $argLista = @('stop', '--capture-root', $Sessao.CaptureRoot, '--session-id', $Sessao.SessionId)
      Write-Host ("PARADA pedindo stop sessao=" + $Sessao.SessionId)
      try {
        $stopProc = Start-Process -FilePath $cli -ArgumentList $argLista -PassThru -WindowStyle Hidden -RedirectStandardOutput $stopOut -RedirectStandardError $stopErr
      } catch {
        Write-Host ("PARADA erro_start=" + [string]$_.Exception.Message)
        throw
      }
      $fimStop = (Get-Date).AddSeconds(3)
      do {
        Start-Sleep -Milliseconds 150
        if (Test-WydEventoNaSessao -SessionDir $Sessao.SessionDir -Padrao '"event"\s*:\s*"stopping"') { break }
      } while ((Get-Date) -lt $fimStop)
    }
  }
  return $stopProc
}

function Complete-ParadaSessao {
  param(
    [Parameter(Mandatory = $true)]$Sessao,
    [Parameter(Mandatory = $true)]$Ctx,
    [Parameter(Mandatory = $true)][string]$ClientDir,
    $StopProc = $null,
    [int]$TimeoutEcapSec = 12,
    [switch]$ManterCliente
  )
  if (-not $ManterCliente) { Close-ClienteIndividual -Ctx $Ctx }
  $pidEcap = Get-EcapPidSessao -SessionDir $Sessao.SessionDir
  if ($pidEcap -gt 0) {
    $fim = (Get-Date).AddSeconds($TimeoutEcapSec)
    while ((Get-Process -Id $pidEcap -ErrorAction SilentlyContinue) -and (Get-Date) -lt $fim) { Start-Sleep -Milliseconds 200 }
    if (Get-Process -Id $pidEcap -ErrorAction SilentlyContinue) {
      try { Stop-Process -Id $pidEcap -Force -ErrorAction SilentlyContinue } catch {}
      Start-Sleep -Milliseconds 300
    }
  }
  if ($StopProc) {
    $fimProc = (Get-Date).AddSeconds(3)
    while (-not $StopProc.HasExited -and (Get-Date) -lt $fimProc) { Start-Sleep -Milliseconds 100 }
    if (-not $StopProc.HasExited) { try { $StopProc | Stop-Process -Force -ErrorAction SilentlyContinue } catch {} }
  }
  if ($Ctx -and $Ctx.Launcher) {
    $l = Get-Process -Id ([int]$Ctx.Launcher.Id) -ErrorAction SilentlyContinue
    if ($l) { try { $l | Stop-Process -Force -ErrorAction SilentlyContinue } catch {} }
  }
  try { [void](Restore-WydEstadoCliente -ClientDir $ClientDir -SessionDir $Sessao.SessionDir -CaptureRoot $Sessao.CaptureRoot) } catch {}
  $cli = Join-Path $script:BinDir 'wyd-captura.exe'
  $finalOut = @()
  $finalExit = 0
  try {
    $finalOut = & $cli stop --capture-root $Sessao.CaptureRoot --session-id $Sessao.SessionId 2>&1
    $finalExit = $LASTEXITCODE
  } catch {
    $finalOut = @([string]$_)
    $finalExit = 1
  }
  $verifyExit = -1
  $verifyOut = @()
  $restoreExit = -1
  $restoreOut = @()
  if (Test-Path -LiteralPath (Join-Path $Sessao.SessionDir 'capture.wydcap')) {
    try {
      $verifyOut = & $cli verify --capture-root $Sessao.CaptureRoot --session-id $Sessao.SessionId 2>&1
      $verifyExit = $LASTEXITCODE
      $restoreOut = & $cli restore --capture-root $Sessao.CaptureRoot --session-id $Sessao.SessionId 2>&1
      $restoreExit = $LASTEXITCODE
    } catch {
      $verifyExit = 1
    }
  }
  $ficha = Get-WydFicha -SessionDir $Sessao.SessionDir
  $hashes = Get-WydEstadoCliente -ClientDir $ClientDir
  $wydAtivo = $false
  if ($Ctx -and $Ctx.Wyd) { $wydAtivo = [bool](Get-Process -Id ([int]$Ctx.Wyd.Id) -ErrorAction SilentlyContinue) }
  return [pscustomobject]@{
    SessionId          = $Sessao.SessionId
    SessionDir         = $Sessao.SessionDir
    StopFinalExit      = $finalExit
    StopFinalSaida     = (@($finalOut | ForEach-Object { [string]$_ }) -join ' ')
    VerifyExit         = $verifyExit
    VerifySaida        = (@($verifyOut | ForEach-Object { [string]$_ }) -join ' ')
    RestoreExit        = $restoreExit
    RestoreSaida       = (@($restoreOut | ForEach-Object { [string]$_ }) -join ' ')
    Ficha              = $ficha
    ClienteRestaurado  = $hashes.WydOriginal
    ServerlistOriginal = $hashes.ServerlistOriginal
    SnOriginal         = $hashes.SnOriginal
    EcapAtivo          = (Test-EcapSessaoAtivo -SessionDir $Sessao.SessionDir)
    WydAtivo           = $wydAtivo
  }
}

function Stop-SessaoIndividual {
  param(
    [Parameter(Mandatory = $true)]$Sessao,
    [Parameter(Mandatory = $true)]$Ctx,
    [Parameter(Mandatory = $true)][string]$ClientDir
  )
  $proc = $null
  try { $proc = Start-ParadaSessao -Sessao $Sessao } catch {}
  return (Complete-ParadaSessao -Sessao $Sessao -Ctx $Ctx -ClientDir $ClientDir -StopProc $proc)
}

# ---------------------------------------------------------------------------
# Cliente 7662: launcher, jogo, login, PIN e selecao de personagem
# ---------------------------------------------------------------------------

function Start-LauncherVis {
  param([Parameter(Mandatory = $true)][string]$ClientDir)
  $exe = Join-Path $ClientDir 'WYDLauncher.exe'
  if (-not (Test-Path -LiteralPath $exe)) { throw "launcher nao encontrado: $exe" }
  $antes = @(Get-IdsProcesso -Nome 'WYDLauncher')
  [void](Start-Process -FilePath $exe -WorkingDirectory $ClientDir -PassThru)
  $w = Wait-NovoProcesso -Nome 'WYDLauncher' -IdsAntes $antes -TimeoutSec 20 -ComJanela
  Start-Sleep -Milliseconds 1600
  Focus-WydJanela $w
  return $w
}

function Open-JogoVis {
  param([Parameter(Mandatory = $true)]$Launcher)
  Focus-WydJanela $Launcher
  Start-Sleep -Milliseconds 250
  $antes = @(Get-IdsProcesso -Nome 'WYD')
  Invoke-WydCliqueCliente -Processo $Launcher -X 447 -Y 309
  $w = Wait-NovoProcesso -Nome 'WYD' -IdsAntes $antes -TimeoutSec 25 -ComJanela
  $fim = (Get-Date).AddSeconds(35)
  $carregou = $false
  $prontoDesde = $null
  do {
    Start-Sleep -Milliseconds 300
    try {
      $area = Get-WydAreaCliente -Processo $w
      $px = New-Object System.Drawing.Bitmap 1, 1
      $g = [System.Drawing.Graphics]::FromImage($px)
      $g.CopyFromScreen(($area.X + 400), ($area.Y + 300), 0, 0, (New-Object System.Drawing.Size(1, 1)))
      $g.Dispose()
      $cor = $px.GetPixel(0, 0)
      $px.Dispose()
      if (($cor.R + $cor.G + $cor.B) -gt 30) {
        if (-not $prontoDesde) { $prontoDesde = Get-Date }
        if (((Get-Date) - $prontoDesde).TotalMilliseconds -ge 800) { $carregou = $true }
      } else {
        $prontoDesde = $null
      }
    } catch {}
  } while (-not $carregou -and (Get-Date) -lt $fim)
  if (-not $carregou) { throw 'cliente WYD nao saiu da tela preta em 35s' }
  Start-Sleep -Milliseconds 600
  Focus-WydJanela $w
  return $w
}

function SelecionarServidorVis {
  param([Parameter(Mandatory = $true)]$Ctx)
  Focus-WydJanela $Ctx.Wyd
  Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 317 -Y 293
  Start-Sleep -Milliseconds 900
  if ($Ctx.Canal -eq 1) { $yCanal = 295 } else { $yCanal = 313 }
  Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 432 -Y $yCanal
  Start-Sleep -Milliseconds 250
  Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 327 -Y 482
  Start-Sleep -Milliseconds 2500
  Focus-WydJanela $Ctx.Wyd
}

function Invoke-LoginVis {
  param(
    [Parameter(Mandatory = $true)]$Ctx,
    [Parameter(Mandatory = $true)][string]$Usuario,
    [Parameter(Mandatory = $true)][string]$Senha,
    [Parameter(Mandatory = $true)][string]$Pin,
    [Parameter(Mandatory = $true)][string]$LogCanal
  )
  $evDir = if ($Ctx.Rotulo -eq 'A') { $script:EvA } else { $script:EvB }
  if (-not (Test-Path -LiteralPath $evDir)) { New-Item -ItemType Directory -Path $evDir -Force | Out-Null }
  $cursor = Get-CursorLog -Caminho $LogCanal
  Focus-WydJanela $Ctx.Wyd
  [void](Invoke-WydMarca -Sessao $Ctx.Sessao -Nome 'credencial-enviada')
  Send-WydLogin -Wyd $Ctx.Wyd -Usuario $Usuario -Senha $Senha
  $padraoProxy = '"event"\s*:\s*"status".*"state"\s*:\s*"proxying"'
  $abriu = $false
  $fim = (Get-Date).AddMilliseconds(2500)
  while ((Get-Date) -lt $fim) {
    if (Test-WydEventoNaSessao -SessionDir $Ctx.Sessao.SessionDir -Padrao $padraoProxy) { $abriu = $true; break }
    Start-Sleep -Milliseconds 100
  }
  if (-not $abriu) {
    Focus-WydJanela $Ctx.Wyd
    Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 357 -Y 330
    $fim = (Get-Date).AddMilliseconds(2500)
    while ((Get-Date) -lt $fim) {
      if (Test-WydEventoNaSessao -SessionDir $Ctx.Sessao.SessionDir -Padrao $padraoProxy) { break }
      Start-Sleep -Milliseconds 100
    }
  }
  $layout = $null
  $recusa = $false
  $pinPng = Join-Path $evDir '03-pin.png'
  $fim = (Get-Date).AddSeconds(10)
  do {
    Start-Sleep -Milliseconds 250
    $novas = @((Get-LinhasDesdeLog -Caminho $LogCanal -Desde $cursor).Linhas)
    if (@($novas | Where-Object { $_ -match 'result=recusado' }).Count -gt 0) { $recusa = $true; break }
    $layout = Read-WydLayoutPin -Janela $Ctx.Wyd -SalvarPng:(-not $script:SemSalvarEvidencias) -CaminhoPng $pinPng
    if ($layout.Total -eq 10) { break }
  } while ((Get-Date) -lt $fim)
  if ($recusa) {
    [void](Save-TelaCtx -Ctx $Ctx -Nome '03-recusa-login')
    throw ('login recusado pelo servidor no cliente ' + $Ctx.Rotulo)
  }
  if (-not $layout -or $layout.Total -ne 10) {
    [void](Save-TelaCtx -Ctx $Ctx -Nome '03-pin-nao-abriu')
    throw ("tela do PIN nao apareceu no cliente " + $Ctx.Rotulo)
  }
  [void](Invoke-WydMarca -Sessao $Ctx.Sessao -Nome 'handshake_end')
  Send-WydPin -Pin $Pin -Layout $layout
  Start-Sleep -Milliseconds 300
  Focus-WydJanela $Ctx.Wyd
  Start-Sleep -Milliseconds 250
  Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 313 -Y 381
  Start-Sleep -Milliseconds 500
  $l2 = Read-WydLayoutPin -Janela $Ctx.Wyd
  if ($l2.Total -ge 10) {
    Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 313 -Y 381
    Start-Sleep -Milliseconds 500
  }
  $fechou = $false
  $fim = (Get-Date).AddSeconds(6)
  do {
    Start-Sleep -Milliseconds 250
    $l2 = Read-WydLayoutPin -Janela $Ctx.Wyd
    if ($l2.Total -lt 10) { $fechou = $true; break }
  } while ((Get-Date) -lt $fim)
  if (-not $fechou) {
    [void](Save-TelaCtx -Ctx $Ctx -Nome '03-pin-nao-fechou')
    throw ('PIN nao foi aceito no cliente ' + $Ctx.Rotulo)
  }
  $rPin = Wait-LogPadrao -Caminho $LogCanal -Desde $cursor -Padrao 'event=pin result=ok' -TimeoutSec 4
  if (-not $rPin.Ok) {
    [void](Save-TelaCtx -Ctx $Ctx -Nome '03-sem-pin-ok')
    throw ('servidor nao registrou event=pin result=ok para o cliente ' + $Ctx.Rotulo)
  }
  Start-Sleep -Milliseconds 900
  [void](Invoke-WydMarca -Sessao $Ctx.Sessao -Nome 'resposta')
  [void](Save-TelaCtx -Ctx $Ctx -Nome '04-selecao-personagem')
}

function EntrarPersonagemVis {
  param(
    [Parameter(Mandatory = $true)]$Ctx,
    [Parameter(Mandatory = $true)][int]$Slot,
    [Parameter(Mandatory = $true)][int]$ModeloX,
    [Parameter(Mandatory = $true)][string]$LogCanal
  )
  $cursor = Get-CursorLog -Caminho $LogCanal
  $padraoEmCena = 'result=em_cena sessao=(\d+) conta=\d+ personagem=(\d+) slot=' + $Slot + '(?:\s|$)'
  $r = $null
  for ($tentativa = 1; $tentativa -le 2; $tentativa++) {
    Focus-WydJanela $Ctx.Wyd
    Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X $ModeloX -Y 404
    Start-Sleep -Milliseconds 1000
    Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 572 -Y 389
    $r = Wait-LogPadrao -Caminho $LogCanal -Desde $cursor -Padrao $padraoEmCena -TimeoutSec 8
    if ($r.Ok) { break }
    Start-Sleep -Milliseconds 500
  }
  if (-not $r -or -not $r.Ok) {
    [void](Save-TelaCtx -Ctx $Ctx -Nome '04-sem-em-cena')
    throw ("em_cena nao observado para o cliente " + $Ctx.Rotulo + " slot=" + $Slot)
  }
  $linha = @($r.Achadas | Select-Object -Last 1)[0]
  $sessaoServidor = 0
  $personagem = 0
  if ($linha -match 'result=em_cena sessao=(\d+) conta=\d+ personagem=(\d+) slot=(\d+)') {
    $sessaoServidor = [int]$Matches[1]
    $personagem = [int]$Matches[2]
  }
  Start-Sleep -Milliseconds 5000
  [void](Save-TelaCtx -Ctx $Ctx -Nome '05-mundo')
  [void](Invoke-WydMarca -Sessao $Ctx.Sessao -Nome 'cena-carregada')
  return [pscustomobject]@{
    SessaoServidor = $sessaoServidor
    Personagem     = $personagem
    Slot           = $Slot
    LinhaEmCena    = $linha
  }
}

# ---------------------------------------------------------------------------
# Movimento, travessia de vista e teleporte
# ---------------------------------------------------------------------------

function Invoke-CaminharVis {
  param(
    [Parameter(Mandatory = $true)]$Ctx,
    [Parameter(Mandatory = $true)][string]$LogCanal,
    [Parameter(Mandatory = $true)][int]$SessaoId,
    [Parameter(Mandatory = $true)][int]$CliqueX,
    [Parameter(Mandatory = $true)][int]$CliqueY,
    [string[]]$Pontos = @(),
    [Parameter(Mandatory = $true)][string]$PadraoDelta,
    [int]$MaxCliques = 24,
    [int]$TimeoutPassoSec = 2,
    [int]$MaxCliquesPorPonto = 10
  )
  $lista = @()
  if ($Pontos.Count -gt 0) {
    foreach ($p in $Pontos) {
      $partes = ([string]$p) -split ','
      if ($partes.Count -eq 2) {
        $lista += [pscustomobject]@{ X = [int]$partes[0].Trim(); Y = [int]$partes[1].Trim() }
      }
    }
  }
  if ($lista.Count -eq 0) { $lista = @([pscustomobject]@{ X = $CliqueX; Y = $CliqueY }) }
  $cliques = 0
  $ultimoPasso = ''
  $idxPonto = 0
  $usosPonto = 0
  $padraoPasso = 'result=passo sessao=' + $SessaoId + ' pos_x=(-?\d+) pos_y=(-?\d+)'
  $padraoVis = 'result=visibilidade sessao=' + $SessaoId + ' acoes=\d+ remocoes=\d+ criacoes=\d+ falhas_construcao=\d+'
  while ($cliques -lt $MaxCliques) {
    $ponto = $lista[$idxPonto]
    $antes = Get-CursorLog -Caminho $LogCanal
    Focus-WydJanela $Ctx.Wyd
    Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X $ponto.X -Y $ponto.Y
    $cliques++
    $usosPonto++
    $rPasso = Wait-LogPadrao -Caminho $LogCanal -Desde $antes -Padrao $padraoPasso -TimeoutSec $TimeoutPassoSec
    if (-not $rPasso.Ok) {
      if ($lista.Count -gt 1) {
        $idxPonto = ($idxPonto + 1) % $lista.Count
        $usosPonto = 0
        continue
      }
      return [pscustomobject]@{ Ok = $false; Motivo = ("sem result=passo apos clique " + $cliques); Cliques = $cliques; UltimoPasso = $ultimoPasso }
    }
    $ultimoPasso = @($rPasso.Achadas | Select-Object -Last 1)[0]
    $rVis = Wait-LogPadrao -Caminho $LogCanal -Desde $antes -Padrao $padraoVis -TimeoutSec 1
    if ($rVis.Ok) {
      $novas = @((Get-LinhasDesdeLog -Caminho $LogCanal -Desde $antes).Linhas)
      $ach = @($novas | Where-Object { $_ -match $PadraoDelta })
      if ($ach.Count -gt 0) {
        return [pscustomobject]@{ Ok = $true; Motivo = ''; Cliques = $cliques; UltimoPasso = $ultimoPasso }
      }
    }
    if ($usosPonto -ge $MaxCliquesPorPonto -and $lista.Count -gt 1) {
      $idxPonto = ($idxPonto + 1) % $lista.Count
      $usosPonto = 0
    }
    Start-Sleep -Milliseconds 150
  }
  return [pscustomobject]@{ Ok = $false; Motivo = ("sem delta de visibilidade em " + $MaxCliques + " cliques"); Cliques = $cliques; UltimoPasso = $ultimoPasso }
}

function Get-UltimaPosicaoVis {
  param(
    [Parameter(Mandatory = $true)][string]$LogCanal,
    [Parameter(Mandatory = $true)][int]$SessaoId
  )
  $linhas = @(Get-LinhasLog -Caminho $LogCanal)
  $px = $null
  $py = $null
  $linha = ''
  $pPasso = 'result=passo sessao=' + $SessaoId + ' pos_x=(-?\d+) pos_y=(-?\d+)'
  $pDest = 'result=(?:teleporte|restart) sessao=' + $SessaoId + ' pos_x=(-?\d+) pos_y=(-?\d+) destino_x=(-?\d+) destino_y=(-?\d+)'
  foreach ($l in $linhas) {
    if ($l -match $pPasso) {
      $px = [int]$Matches[1]; $py = [int]$Matches[2]; $linha = [string]$l
    } elseif ($l -match $pDest) {
      $px = [int]$Matches[3]; $py = [int]$Matches[4]; $linha = [string]$l
    }
  }
  if ($null -eq $px -or $null -eq $py) {
    return [pscustomobject]@{ Ok = $false; X = 0; Y = 0; Linha = '' }
  }
  return [pscustomobject]@{ Ok = $true; X = $px; Y = $py; Linha = $linha }
}

function Invoke-NavegarAteVis {
  param(
    [Parameter(Mandatory = $true)]$Ctx,
    [Parameter(Mandatory = $true)][string]$LogCanal,
    [Parameter(Mandatory = $true)][int]$SessaoId,
    [Parameter(Mandatory = $true)][int]$AlvoXMin,
    [Parameter(Mandatory = $true)][int]$AlvoXMax,
    [Parameter(Mandatory = $true)][int]$AlvoYMin,
    [Parameter(Mandatory = $true)][int]$AlvoYMax,
    [int]$TimeoutSec = 55
  )
  $pos = Get-UltimaPosicaoVis -LogCanal $LogCanal -SessaoId $SessaoId
  if (-not $pos.Ok) {
    return [pscustomobject]@{ Ok = $false; Motivo = 'posicao inicial desconhecida no log'; Cliques = 0; X = 0; Y = 0; UltimoPasso = '' }
  }
  $xAtual = [int]$pos.X; $yAtual = [int]$pos.Y
  $cliques = 0
  $ultimoPasso = ''
  $padraoPasso = 'result=passo sessao=' + $SessaoId + ' pos_x=(-?\d+) pos_y=(-?\d+)'
  $fim = (Get-Date).AddSeconds($TimeoutSec)
  while ((Get-Date) -lt $fim) {
    $noAlvo = ($xAtual -ge $AlvoXMin -and $xAtual -le $AlvoXMax -and $yAtual -ge $AlvoYMin -and $yAtual -le $AlvoYMax)
    if ($noAlvo) {
      return [pscustomobject]@{ Ok = $true; Motivo = ''; Cliques = $cliques; X = $xAtual; Y = $yAtual; UltimoPasso = $ultimoPasso }
    }
    $cands = @()
    for ($xx = $AlvoXMin; $xx -le $AlvoXMax; $xx++) {
      if ((($xx - $xAtual) % 2) -ne 0) { continue }
      for ($yy = $AlvoYMin; $yy -le $AlvoYMax; $yy++) {
        if ((($yy - $yAtual) % 2) -ne 0) { continue }
        $dx = $xx - $xAtual; $dy = $yy - $yAtual
        if ($dx -eq 0 -and $dy -eq 0) { continue }
        $cands += [pscustomobject]@{ X = $xx; Y = $yy; DX = $dx; DY = $dy; Ambos = ($dx -ne 0 -and $dy -ne 0); Dist = ([Math]::Abs($dx) + [Math]::Abs($dy)) }
      }
    }
    $escolha = $null
    if ($cands.Count -gt 0) {
      $comAmbos = @($cands | Where-Object { $_.Ambos } | Sort-Object Dist)
      if ($comAmbos.Count -gt 0) { $escolha = $comAmbos[0] } else { $escolha = @($cands | Sort-Object Dist)[0] }
    }
    if (-not $escolha) {
      $tx = [Math]::Max($AlvoXMin, [Math]::Min($AlvoXMax, $xAtual))
      $ty = [Math]::Max($AlvoYMin, [Math]::Min($AlvoYMax, $yAtual))
      if ($tx -eq $xAtual) {
        if (($tx + 2) -le $AlvoXMax) { $tx = $tx + 2 } elseif (($tx - 2) -ge $AlvoXMin) { $tx = $tx - 2 }
      }
      if ($ty -eq $yAtual) {
        if (($ty + 2) -le $AlvoYMax) { $ty = $ty + 2 } elseif (($ty - 2) -ge $AlvoYMin) { $ty = $ty - 2 }
      }
      $escolha = [pscustomobject]@{ DX = ($tx - $xAtual); DY = ($ty - $yAtual) }
    }
    $pontoX = 400; $pontoY = 380
    if ($escolha.DX -gt 0 -and $escolha.DY -gt 0) { $pontoX = 400; $pontoY = 140 }
    elseif ($escolha.DX -lt 0 -and $escolha.DY -lt 0) { $pontoX = 400; $pontoY = 380 }
    elseif ($escolha.DX -gt 0 -and $escolha.DY -lt 0) { $pontoX = 520; $pontoY = 260 }
    elseif ($escolha.DX -lt 0 -and $escolha.DY -gt 0) { $pontoX = 280; $pontoY = 260 }
    elseif ($escolha.DX -gt 0) { $pontoX = 400; $pontoY = 300 }
    elseif ($escolha.DX -lt 0) { $pontoX = 280; $pontoY = 260 }
    elseif ($escolha.DY -gt 0) { $pontoX = 400; $pontoY = 220 }
    elseif ($escolha.DY -lt 0) { $pontoX = 400; $pontoY = 380 }
    $antes = Get-CursorLog -Caminho $LogCanal
    Focus-WydJanela $Ctx.Wyd
    Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X $pontoX -Y $pontoY
    $cliques++
    [void](Wait-LogPadrao -Caminho $LogCanal -Desde $antes -Padrao $padraoPasso -TimeoutSec 1.5)
    Start-Sleep -Milliseconds 650
    $novas = @((Get-LinhasDesdeLog -Caminho $LogCanal -Desde $antes).Linhas)
    $passos = @($novas | Where-Object { $_ -match $padraoPasso })
    if ($passos.Count -gt 0) {
      $ultimoPasso = [string]$passos[$passos.Count - 1]
      if ($ultimoPasso -match 'pos_x=(-?\d+) pos_y=(-?\d+)') {
        $nx = [int]$Matches[1]; $ny = [int]$Matches[2]
        Write-Host ("NAV ponto=" + $pontoX + "," + $pontoY + " pos=" + $xAtual + "," + $yAtual + " -> " + $nx + "," + $ny)
        $xAtual = $nx; $yAtual = $ny
      }
    } else {
      Start-Sleep -Milliseconds 250
    }
  }
  return [pscustomobject]@{ Ok = $false; Motivo = ("nao chegou ao alvo em " + $cliques + " cliques (pos=" + $xAtual + "," + $yAtual + ")"); Cliques = $cliques; X = $xAtual; Y = $yAtual; UltimoPasso = $ultimoPasso }
}

function Test-DialogoPortalVis {
  param([Parameter(Mandatory = $true)]$Ctx)
  try {
    $area = Get-WydAreaCliente -Processo $Ctx.Wyd
    $bmp = New-Object System.Drawing.Bitmap 78, 31
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen(($area.X + 300), ($area.Y + 354), 0, 0, (New-Object System.Drawing.Size(78, 31)))
    $g.Dispose()
    $claros = 0
    for ($yy = 0; $yy -lt 31; $yy++) {
      for ($xx = 0; $xx -lt 78; $xx++) {
        $p = $bmp.GetPixel($xx, $yy)
        $lum = 0.299 * $p.R + 0.587 * $p.G + 0.114 * $p.B
        if ($lum -gt 180) { $claros++ }
      }
    }
    $bmp.Dispose()
    return ($claros -ge 30)
  } catch { return $false }
}

function Invoke-TeleporteVis {
  param(
    [Parameter(Mandatory = $true)]$Ctx,
    [Parameter(Mandatory = $true)][string]$LogCanal,
    [Parameter(Mandatory = $true)][int]$SessaoId,
    [Parameter(Mandatory = $true)][string]$PromptOperador,
    [Parameter(Mandatory = $true)][int]$OrigemXMin,
    [Parameter(Mandatory = $true)][int]$OrigemXMax,
    [Parameter(Mandatory = $true)][int]$OrigemYMin,
    [Parameter(Mandatory = $true)][int]$OrigemYMax,
    [Parameter(Mandatory = $true)][int]$DestinoX,
    [Parameter(Mandatory = $true)][int]$DestinoY,
    [Parameter(Mandatory = $true)][string]$PadraoVis,
    [Parameter(Mandatory = $true)][string]$PadraoMover,
    [Parameter(Mandatory = $true)][string]$NomeEvidencia,
    [switch]$MarcarMapa
  )
  $nav = Invoke-NavegarAteVis -Ctx $Ctx -LogCanal $LogCanal -SessaoId $SessaoId -AlvoXMin $OrigemXMin -AlvoXMax $OrigemXMax -AlvoYMin $OrigemYMin -AlvoYMax $OrigemYMax -TimeoutSec 55
  Start-Sleep -Milliseconds 600
  $posPosNav = Get-UltimaPosicaoVis -LogCanal $LogCanal -SessaoId $SessaoId
  $aindaNoAlvo = $posPosNav.Ok -and $posPosNav.X -ge $OrigemXMin -and $posPosNav.X -le $OrigemXMax -and $posPosNav.Y -ge $OrigemYMin -and $posPosNav.Y -le $OrigemYMax
  if ($nav.Ok -and -not $aindaNoAlvo) {
    $nav = Invoke-NavegarAteVis -Ctx $Ctx -LogCanal $LogCanal -SessaoId $SessaoId -AlvoXMin $OrigemXMin -AlvoXMax $OrigemXMax -AlvoYMin $OrigemYMin -AlvoYMax $OrigemYMax -TimeoutSec 12
    Start-Sleep -Milliseconds 600
    $posPosNav = Get-UltimaPosicaoVis -LogCanal $LogCanal -SessaoId $SessaoId
    $aindaNoAlvo = $posPosNav.Ok -and $posPosNav.X -ge $OrigemXMin -and $posPosNav.X -le $OrigemXMax -and $posPosNav.Y -ge $OrigemYMin -and $posPosNav.Y -le $OrigemYMax
  }
  if (-not $nav.Ok -or -not $aindaNoAlvo) {
    [void](Read-Operador -Mensagem ("A navegacao automatica nao chegou ao portal ($($nav.Motivo)). " + $PromptOperador))
  }
  $antes = Get-CursorLog -Caminho $LogCanal
  $linhaTele = ''
  $recusado = ''
  $padraoTele = 'result=teleporte sessao=' + $SessaoId + ' pos_x=(-?\d+) pos_y=(-?\d+) destino_x=(-?\d+) destino_y=(-?\d+)'
  $padraoRec = 'result=teleporte_recusado sessao=' + $SessaoId + ' '
  $fim = (Get-Date).AddSeconds(1)
  while (-not $linhaTele -and -not $recusado -and (Get-Date) -lt $fim) {
    $novas = @((Get-LinhasDesdeLog -Caminho $LogCanal -Desde $antes).Linhas)
    $l = @($novas | Where-Object { $_ -match $padraoTele } | Select-Object -Last 1)
    if ($l.Count -gt 0) { $linhaTele = [string]$l[0]; break }
    $rec = @($novas | Where-Object { $_ -match $padraoRec } | Select-Object -Last 1)
    if ($rec.Count -gt 0) { $recusado = [string]$rec[0]; break }
    Start-Sleep -Milliseconds 250
  }
  for ($tentPortal = 1; $tentPortal -le 4 -and -not $linhaTele -and -not $recusado; $tentPortal++) {
    $posAtual = Get-UltimaPosicaoVis -LogCanal $LogCanal -SessaoId $SessaoId
    $noAlvo = $posAtual.Ok -and $posAtual.X -ge $OrigemXMin -and $posAtual.X -le $OrigemXMax -and $posAtual.Y -ge $OrigemYMin -and $posAtual.Y -le $OrigemYMax
    if (-not $noAlvo) {
      [void](Invoke-NavegarAteVis -Ctx $Ctx -LogCanal $LogCanal -SessaoId $SessaoId -AlvoXMin $OrigemXMin -AlvoXMax $OrigemXMax -AlvoYMin $OrigemYMin -AlvoYMax $OrigemYMax -TimeoutSec 12)
      Start-Sleep -Milliseconds 400
      $posAtual = Get-UltimaPosicaoVis -LogCanal $LogCanal -SessaoId $SessaoId
      $noAlvo = $posAtual.Ok -and $posAtual.X -ge $OrigemXMin -and $posAtual.X -le $OrigemXMax -and $posAtual.Y -ge $OrigemYMin -and $posAtual.Y -le $OrigemYMax
    }
    if (-not $noAlvo) { continue }
    if (-not (Test-DialogoPortalVis -Ctx $Ctx)) {
      Focus-WydJanela $Ctx.Wyd
      Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 338 -Y 370
      Start-Sleep -Milliseconds 700
    }
    $posAtual = Get-UltimaPosicaoVis -LogCanal $LogCanal -SessaoId $SessaoId
    $noAlvo = $posAtual.Ok -and $posAtual.X -ge $OrigemXMin -and $posAtual.X -le $OrigemXMax -and $posAtual.Y -ge $OrigemYMin -and $posAtual.Y -le $OrigemYMax
    if (Test-DialogoPortalVis -Ctx $Ctx) {
      Focus-WydJanela $Ctx.Wyd
      if ($noAlvo) {
        Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 338 -Y 370
        Start-Sleep -Milliseconds 700
      } else {
        Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 446 -Y 365
        Start-Sleep -Milliseconds 500
      }
    }
    $r = Wait-LogPadrao -Caminho $LogCanal -Desde $antes -Padrao ('result=(teleporte sessao=' + $SessaoId + ' |teleporte_recusado sessao=' + $SessaoId + ')') -TimeoutSec 5
    if ($r.Ok) {
      $ach = [string](@($r.Achadas | Select-Object -Last 1)[0])
      if ($ach -match 'teleporte_recusado') { $recusado = $ach } else { $linhaTele = $ach }
      break
    }
    Start-Sleep -Milliseconds 500
  }
  if ($recusado) {
    [void](Save-TelaCtx -Ctx $Ctx -Nome ($NomeEvidencia + '-recusado'))
    return [pscustomobject]@{ Ok = $false; Motivo = $recusado; LinhaTele = ''; LinhaVis = ''; LinhaMover = ''; Linhas = @((Get-LinhasDesdeLog -Caminho $LogCanal -Desde $antes).Linhas) }
  }
  if (-not $linhaTele) {
    [void](Save-TelaCtx -Ctx $Ctx -Nome ($NomeEvidencia + '-sem-teleporte'))
    return [pscustomobject]@{ Ok = $false; Motivo = 'result=teleporte nao observado no log do servidor'; LinhaTele = ''; LinhaVis = ''; LinhaMover = ''; Linhas = @((Get-LinhasDesdeLog -Caminho $LogCanal -Desde $antes).Linhas) }
  }
  if ($linhaTele -notmatch $padraoTele) {
    return [pscustomobject]@{ Ok = $false; Motivo = ('linha de teleporte inesperada: ' + $linhaTele); LinhaTele = $linhaTele; LinhaVis = ''; LinhaMover = ''; Linhas = @() }
  }
  $px = [int]$Matches[1]; $py = [int]$Matches[2]; $dx = [int]$Matches[3]; $dy = [int]$Matches[4]
  if ($px -lt $OrigemXMin -or $px -gt $OrigemXMax -or $py -lt $OrigemYMin -or $py -gt $OrigemYMax -or $dx -ne $DestinoX -or $dy -ne $DestinoY) {
    return [pscustomobject]@{ Ok = $false; Motivo = ("origem/destino fora da rota esperada: " + $linhaTele); LinhaTele = $linhaTele; LinhaVis = ''; LinhaMover = ''; Linhas = @() }
  }
  $rVis = Wait-LogPadrao -Caminho $LogCanal -Desde $antes -Padrao $PadraoVis -TimeoutSec 4
  $rMov = Wait-LogPadrao -Caminho $LogCanal -Desde $antes -Padrao $PadraoMover -TimeoutSec 2
  $linhaVis = ''
  $linhaMover = ''
  if ($rVis.Ok) { $linhaVis = [string](@($rVis.Achadas | Select-Object -Last 1)[0]) }
  if ($rMov.Ok) { $linhaMover = [string](@($rMov.Achadas | Select-Object -Last 1)[0]) }
  Start-Sleep -Milliseconds 2000
  [void](Save-TelaCtx -Ctx $Ctx -Nome $NomeEvidencia)
  if ($MarcarMapa) { [void](Invoke-WydMarca -Sessao $Ctx.Sessao -Nome 'mapa-trocado') }
  $todas = @((Get-LinhasDesdeLog -Caminho $LogCanal -Desde $antes).Linhas)
  return [pscustomobject]@{
    Ok         = ($rVis.Ok -and $rMov.Ok)
    Motivo     = ''
    LinhaTele  = $linhaTele
    LinhaVis   = $linhaVis
    LinhaMover = $linhaMover
    Linhas     = $todas
  }
}

# ---------------------------------------------------------------------------
# Credenciais e resultados de captura
# ---------------------------------------------------------------------------

function Get-CredenciaisClienteB {
  $raw = Read-WydEnvKey 'WYD_ADMIN_ACCOUNTS'
  $usuario = ''
  try {
    # No PowerShell 5.1 o ConvertFrom-Json de um array vira um unico Object[];
    # nao envolver em @() para nao aninhar e concatenar os nomes com espaco.
    $parsed = $raw | ConvertFrom-Json
    if ($parsed -is [System.Array]) {
      if ($parsed.Count -gt 0) { $usuario = [string]$parsed[0] }
    } elseif ($parsed -is [string]) {
      $usuario = $parsed
    }
  } catch {}
  if (-not $usuario) {
    $contas = @($raw -split '[,;\s]+' | Where-Object { $_ })
    if ($contas.Count -gt 0) { $usuario = [string]$contas[0] }
  }
  if (-not $usuario) { throw 'WYD_ADMIN_ACCOUNTS vazio no .env' }
  return [pscustomobject]@{
    Usuario = $usuario
    Senha   = Read-WydEnvKey 'WYD_ADMIN_ACCOUNTS_PASSWORD'
    Pin     = Read-WydEnvKey 'WYD_ADMIN_ACCOUNTS_PIN'
  }
}

function Add-ResultadoCapturaVis {
  param([Parameter(Mandatory = $true)][string]$Id, [Parameter(Mandatory = $true)][string]$Rotulo, $Fim)
  if (-not $Fim -or -not $Fim.Ficha) {
    [void](Add-Resultado -Id $Id -Nome ("Captura do cliente " + $Rotulo) -Esperado 'captura completa, verify=0, restore=0, arquivos originais' -Observado 'sem ficha de encerramento' -Status 'FALHA')
    return $false
  }
  $f = $Fim.Ficha
  $ok = ($f.Completa -and $f.Motivo -eq 'stop' -and $Fim.VerifyExit -eq 0 -and $Fim.RestoreExit -eq 0 -and $Fim.ClienteRestaurado -and $Fim.ServerlistOriginal -and $Fim.SnOriginal -and -not $Fim.EcapAtivo -and -not $Fim.WydAtivo -and -not $f.ClientChanged)
  $obs = "completa=$($f.Completa) motivo=$($f.Motivo) verify=$($Fim.VerifyExit) restore=$($Fim.RestoreExit) cliente_restaurado=$($Fim.ClienteRestaurado) arquivos_originais=$($Fim.ServerlistOriginal -and $Fim.SnOriginal) client_changed=$($f.ClientChanged) processos_limpos=$(-not $Fim.EcapAtivo -and -not $Fim.WydAtivo)"
  $status = if ($ok) { 'PASS' } else { 'FALHA' }
  $ev = Join-Path $Fim.SessionDir 'ficha.md'
  [void](Add-Resultado -Id $Id -Nome ("Captura do cliente " + $Rotulo) -Esperado 'completa=true, motivo=stop, verify=0, restore=0, client_changed=false, arquivos originais, processos limpos' -Observado $obs -Status $status -Evidencia $ev)
  return $ok
}

function Write-RelatorioVisibilidade {
  param([bool]$Ok, [string]$Erro, [double]$DuracaoS)
  $linhas = @()
  $linhas += '## Resultado'
  $linhas += ''
  $linhas += 'ok=' + [string]$Ok + ' duracao_s=' + $DuracaoS + ' erro=' + $(if ($Erro) { $Erro } else { '(nenhum)' })
  $linhas += ''
  $linhas += '## Sessoes e caminhos (fora do repositorio)'
  $linhas += ''
  $linhas += '- Sessao A: ' + $script:IdSessaoA + ' | cliente: ' + $script:ClientDirA + ' | ECAP: 127.0.0.1:8281 | peer: ' + $script:Peer
  $linhas += '- Sessao B: ' + $script:IdSessaoB + ' | cliente: ' + $script:ClientDirB + ' | ECAP: 127.0.0.2:8281 | peer: ' + $script:Peer
  $linhas += '- Capturas: ' + $script:CaptureRoot
  $linhas += '- Log do canal: ' + $script:LogCanal
  $linhas += '- Evidencias: ' + $script:EvRoot
  $linhas += ''
  $linhas += '## Resultados'
  $linhas += ''
  $linhas += '| Id | Status | Nome | Esperado | Observado |'
  $linhas += '|---|---|---|---|---|'
  foreach ($r in @($script:Resultados)) {
    $obs = [string]$r.Observado
    $obs = $obs.Replace('|', '/')
    $esp = [string]$r.Esperado
    $esp = $esp.Replace('|', '/')
    $linhas += '| ' + $r.Id + ' | ' + $r.Status + ' | ' + $r.Nome + ' | ' + $esp + ' | ' + $obs + ' |'
  }
  $linhas += ''
  $linhas += '## Como repetir'
  $linhas += ''
  $linhas += '```bash'
  $linhas += 'bash wyd-client/automacoes/client/executar.sh visibilidade/validar-dois-clientes.ps1 -ClientDirA "' + $script:ClientDirA + '" -ClientDirB "' + $script:ClientDirB + '" -Peer ' + $script:Peer + ' -HealthUrl ' + $HealthUrl + ' -LogServidor "' + $script:LogCanal + '" -SessionIdBase ' + $SessionIdBase + ' -Operador "' + $script:Operador + '"'
  $linhas += '```'
  $linhas += ''
  $linhas += 'A execucao real depende do operador e do cliente 7662; este relatorio e registro de validacao, nao substitui segunda leitura/golden.'
  $resumo = 'Automacao assistida de visibilidade com dois clientes reais. Evidencias e capturas fora do repositorio.'
  try { [void](Write-WydRelatorio -Caminho (Join-Path $script:EvRoot 'relatorio.md') -Titulo ('Validacao de visibilidade com dois clientes - ' + $script:Inicio.ToString('yyyy-MM-dd HH:mm:ss')) -Linhas $linhas -Resumo $resumo) } catch {}
  try {
    $json = [ordered]@{
      ok = $Ok
      duracao_s = $DuracaoS
      erro = $Erro
      inicio_utc = $script:Inicio.ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
      operador = $script:Operador
      sessao_a = $script:IdSessaoA
      sessao_b = $script:IdSessaoB
      cliente_dir_a = $script:ClientDirA
      cliente_dir_b = $script:ClientDirB
      capture_root = $script:CaptureRoot
      log_canal = $script:LogCanal
      evidencias = $script:EvRoot
      total = @($script:Resultados).Count
      pass = @($script:Resultados | Where-Object { $_.Status -eq 'PASS' }).Count
      falha = @($script:Resultados | Where-Object { $_.Status -eq 'FALHA' }).Count
      resultados = @($script:Resultados)
    }
    $json | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $script:EvRoot 'resumo.json') -Encoding UTF8
  } catch {}
}

$script:CtxA = $null
$script:CtxB = $null
$script:SessaoA = $null
$script:SessaoB = $null
$script:SessaoAParada = $false
$script:SessaoBParada = $false
$script:CapturaAAdicionada = $false
$script:CapturaBAdicionada = $false
$script:RestauradoA = $false
$script:RestauradoB = $false
$script:Erro = ''
$script:Ok = $false
$script:FimA = $null
$script:FimB = $null
$script:SessaoServidorA = 0
$script:SessaoServidorB = 0
$script:CursorRun = 0
$script:CursorBEntrada = 0

# ---------------------------------------------------------------------------
# Execucao
# ---------------------------------------------------------------------------

try {
  Write-Host '== Pre-voo =='
  if (Test-Path -LiteralPath $script:EstadoArquivo) {
    throw "estado de execucao anterior presente em $($script:EstadoArquivo); rode visibilidade/recuperar-visibilidade.ps1 antes"
  }
  foreach ($nomeProc in @('WYD', 'WYDLauncher', 'wyd-capture-endpoint', 'wyd-captura')) {
    if (@(Get-Process -Name $nomeProc -ErrorAction SilentlyContinue).Count -gt 0) {
      throw "processo ja ativo antes da sessao: $nomeProc; feche/recupere antes"
    }
  }
  foreach ($dir in @($script:ClientDirA, $script:ClientDirB)) {
    foreach ($nomeArq in @('WYD.exe', 'WYDLauncher.exe', 'serverlist.bin', 'sn.bin')) {
      if (-not (Test-Path -LiteralPath (Join-Path $dir $nomeArq) -PathType Leaf)) {
        throw "arquivo ausente em ${dir}: $nomeArq"
      }
    }
    $est = Get-WydEstadoCliente -ClientDir $dir
    if (-not $est.Ok) {
      throw "arquivos originais do cliente nao conferem em $dir; restaure antes de iniciar"
    }
  }
  $partesPeer = $script:Peer -split ':'
  $peerHost = $partesPeer[0]
  $peerPort = [int]$partesPeer[1]
  if (-not (Test-TcpConecta -Endereco $peerHost -Porta $peerPort -TimeoutMs 700)) {
    throw "canal real nao escuta em $($script:Peer); suba os canais reais conforme o roteiro 12.3"
  }
  if (-not (Test-ServidorPronto -Url $HealthUrl)) {
    throw "canal real nao respondeu pronto em $HealthUrl"
  }
  foreach ($par in @(@('127.0.0.1', 8281), @('127.0.0.2', 8281), @('127.0.0.1', 80), @('127.0.0.2', 80))) {
    if (-not (Test-PortaLivre -Endereco $par[0] -Porta $par[1])) {
      throw ("porta ocupada antes de iniciar: " + $par[0] + ':' + $par[1])
    }
  }
  if (-not (Test-LogExiste -Caminho $script:LogCanal)) {
    throw "log do canal ausente: $($script:LogCanal); suba o canal 2 com log redirecionado"
  }
  [void](Add-Resultado -Id 'PRE-01' -Nome 'Pre-voo de ambiente, clientes, portas, canal e log' -Esperado 'sem WYD/ECAP ativos, dois clientes originais distintos, canal pronto, portas livres e log presente' -Observado "clientes=A:$($script:ClientDirA) B:$($script:ClientDirB) peer=$($script:Peer) health=$HealthUrl log=$($script:LogCanal)" -Status 'PASS')

  Write-EstadoVisibilidade

  Write-Host '== Sessoes de captura =='
  $script:SessaoA = Start-SessaoCapturaVis -SessionId $script:IdSessaoA -ClientDir $script:ClientDirA -Listen '127.0.0.1:8281'
  $script:SessaoB = Start-SessaoCapturaVis -SessionId $script:IdSessaoB -ClientDir $script:ClientDirB -Listen '127.0.0.2:8281'
  $script:CursorRun = Get-CursorLog -Caminho $script:LogCanal
  Write-Host ("SESSOES iniciadas A=$($script:IdSessaoA) B=$($script:IdSessaoB)")

  Write-Host '== Cliente A: login, PIN e selecao (slot 0) =='
  $script:CtxA = [pscustomobject]@{ Rotulo = 'A'; Nome = 'cliente-a'; ClientDir = $script:ClientDirA; Canal = 1; Sessao = $script:SessaoA; Launcher = $null; Wyd = $null; WydFechado = $false; EvDir = $script:EvA }
  $script:CtxA.Launcher = Start-LauncherVis -ClientDir $script:CtxA.ClientDir
  [void](Save-TelaCtx -Ctx $script:CtxA -Nome '01-launcher')
  $script:CtxA.Wyd = Open-JogoVis -Launcher $script:CtxA.Launcher
  $areaA = Get-WydAreaCliente -Processo $script:CtxA.Wyd
  if ($areaA.Width -ne 800 -or $areaA.Height -ne 600) {
    throw "cliente A abriu com area inesperada: $($areaA.Width)x$($areaA.Height)"
  }
  [void](Save-TelaCtx -Ctx $script:CtxA -Nome '02-selecao-servidor')
  SelecionarServidorVis -Ctx $script:CtxA
  [void](Save-TelaCtx -Ctx $script:CtxA -Nome '03-login')
  $credA = Get-WydCredenciais
  Invoke-LoginVis -Ctx $script:CtxA -Usuario $credA.Usuario -Senha $credA.Senha -Pin $credA.Pin -LogCanal $script:LogCanal
  $cursorAEntrada = Get-CursorLog -Caminho $script:LogCanal
  $resA = EntrarPersonagemVis -Ctx $script:CtxA -Slot 0 -ModeloX 654 -LogCanal $script:LogCanal
  $script:SessaoServidorA = [int]$resA.SessaoServidor
  if ($script:SessaoServidorA -le 0) { throw 'sessao do servidor nao identificada para o cliente A' }

  Write-Host '== Cliente B: login, PIN e selecao (slot 1) =='
  $credB = Get-CredenciaisClienteB
  $script:CtxB = [pscustomobject]@{ Rotulo = 'B'; Nome = 'cliente-b'; ClientDir = $script:ClientDirB; Canal = 2; Sessao = $script:SessaoB; Launcher = $null; Wyd = $null; WydFechado = $false; EvDir = $script:EvB }
  $script:CtxB.Launcher = Start-LauncherVis -ClientDir $script:CtxB.ClientDir
  [void](Save-TelaCtx -Ctx $script:CtxB -Nome '01-launcher')
  $script:CtxB.Wyd = Open-JogoVis -Launcher $script:CtxB.Launcher
  $areaB = Get-WydAreaCliente -Processo $script:CtxB.Wyd
  if ($areaB.Width -ne 800 -or $areaB.Height -ne 600) {
    throw "cliente B abriu com area inesperada: $($areaB.Width)x$($areaB.Height)"
  }
  [void](Save-TelaCtx -Ctx $script:CtxB -Nome '02-selecao-servidor')
  SelecionarServidorVis -Ctx $script:CtxB
  [void](Save-TelaCtx -Ctx $script:CtxB -Nome '03-login')
  Invoke-LoginVis -Ctx $script:CtxB -Usuario $credB.Usuario -Senha $credB.Senha -Pin $credB.Pin -LogCanal $script:LogCanal
  $script:CursorBEntrada = Get-CursorLog -Caminho $script:LogCanal
  $resB = EntrarPersonagemVis -Ctx $script:CtxB -Slot 1 -ModeloX 485 -LogCanal $script:LogCanal
  $script:SessaoServidorB = [int]$resB.SessaoServidor
  if ($script:SessaoServidorB -le 0) { throw 'sessao do servidor nao identificada para o cliente B' }
  Write-Host ("SESSOES_SERVIDOR A=$($script:SessaoServidorA) B=$($script:SessaoServidorB)")

  Write-Host '== Validacao: selecao/entrada =='
  $linhasSel = @((Get-LinhasDesdeLog -Caminho $script:LogCanal -Desde $script:CursorBEntrada).Linhas)
  $falhasSel = @(Test-LinhasFalhaVisibilidade -Linhas $linhasSel)
  $linhaEnt = @($linhasSel | Where-Object { $_ -match ('result=visibilidade_entrada sessao=' + $script:SessaoServidorB + ' criacoes=\d+ pk_infos=\d+ falhas_construcao=\d+') } | Select-Object -Last 1)
  $linhaPres = @($linhasSel | Where-Object { $_ -match ('result=visibilidade_presentes sessao=' + $script:SessaoServidorB + ' criacoes=\d+ pk_infos=\d+ falhas_construcao=\d+') } | Select-Object -Last 1)
  $obsSel = ''
  $okSel = $false
  if ($linhaEnt.Count -gt 0 -and $linhaPres.Count -gt 0) {
    $lEnt = [string]$linhaEnt[0]
    $lPres = [string]$linhaPres[0]
    $criEnt = [int](Get-CampoLog -Linha $lEnt -Campo 'criacoes')
    $pkEnt = [int](Get-CampoLog -Linha $lEnt -Campo 'pk_infos')
    $fcEnt = [int](Get-CampoLog -Linha $lEnt -Campo 'falhas_construcao')
    $criPres = [int](Get-CampoLog -Linha $lPres -Campo 'criacoes')
    $fcPres = [int](Get-CampoLog -Linha $lPres -Campo 'falhas_construcao')
    $okSel = ($criEnt -ge 1 -and $pkEnt -ge 1 -and $fcEnt -eq 0 -and $criPres -ge 1 -and $fcPres -eq 0 -and $falhasSel.Count -eq 0)
    $obsSel = "A.em_cena=$($script:SessaoServidorA) B.em_cena=$($script:SessaoServidorB) entrada='$lEnt' presentes='$lPres' falhas_log=$($falhasSel.Count)"
  } else {
    $obsSel = "sem linha de visibilidade da entrada de B; entrada=$($linhaEnt.Count) presentes=$($linhaPres.Count) falhas_log=$($falhasSel.Count) linhas='$(Resumir-Linhas -Linhas $linhasSel -Max 2)'"
  }
  Add-ResultadoOuFalhar -Id 'VIS-01' -Nome 'Selecao/entrada: CreateMob bilateral entre A e B' -Esperado 'result=visibilidade_entrada de B com criacoes>=1 e result=visibilidade_presentes de B com criacoes>=1, falhas_construcao=0' -Observado $obsSel -Ok $okSel -Evidencia (Join-Path $script:EvA '05-mundo.png')

  Write-Host '== Validacao: passo na vista =='
  $cursorStep = Get-CursorLog -Caminho $script:LogCanal
  $padraoVisPasso = 'result=visibilidade sessao=' + $script:SessaoServidorA + ' acoes=\d+ remocoes=\d+ criacoes=\d+ falhas_construcao=\d+'
  $rStep = $null
  $modoPasso = 'auto'
  for ($tentStep = 1; $tentStep -le 2; $tentStep++) {
    Focus-WydJanela $script:CtxA.Wyd
    Invoke-WydCliqueCliente -Processo $script:CtxA.Wyd -X 520 -Y 340
    $rStep = Wait-LogPadrao -Caminho $script:LogCanal -Desde $cursorStep -Padrao $padraoVisPasso -TimeoutSec 6
    if ($rStep.Ok) { break }
    Start-Sleep -Milliseconds 500
  }
  if (-not $rStep.Ok) {
    $modoPasso = 'operador'
    [void](Read-Operador -Mensagem 'A automacao clicou duas vezes em (520,340) no cliente A e o canal nao gerou result=visibilidade de A. Com foco no cliente A, de um passo curto com A (tecla de movimento ou um clique no chao, dentro da vista de B) e pressione Enter. Mantenha B parado.')
    [void](Wait-LogPadrao -Caminho $script:LogCanal -Desde $cursorStep -Padrao $padraoVisPasso -TimeoutSec 120)
  }
  $linhasStep = @((Get-LinhasDesdeLog -Caminho $script:LogCanal -Desde $cursorStep).Linhas)
  $falhasStep = @(Test-LinhasFalhaVisibilidade -Linhas $linhasStep)
  $passoLinhas = @($linhasStep | Where-Object { $_ -match ('result=passo sessao=' + $script:SessaoServidorA + ' pos_x=-?\d+ pos_y=-?\d+') })
  $visStepLinhas = @($linhasStep | Where-Object { $_ -match ('result=visibilidade sessao=' + $script:SessaoServidorA + ' acoes=\d+ remocoes=\d+ criacoes=\d+ falhas_construcao=\d+') })
  $okStep = $false
  $obsStep = ''
  if ($passoLinhas.Count -gt 0 -and $visStepLinhas.Count -gt 0) {
    $lPasso = [string](@($passoLinhas | Select-Object -Last 1)[0])
    $lVis = [string](@($visStepLinhas | Select-Object -Last 1)[0])
    $acoesStep = [int](Get-CampoLog -Linha $lVis -Campo 'acoes')
    $remStep = [int](Get-CampoLog -Linha $lVis -Campo 'remocoes')
    $criStep = [int](Get-CampoLog -Linha $lVis -Campo 'criacoes')
    $fcStep = [int](Get-CampoLog -Linha $lVis -Campo 'falhas_construcao')
    $okStep = ($acoesStep -ge 1 -and $remStep -eq 0 -and $criStep -eq 0 -and $fcStep -eq 0 -and ($passoLinhas.Count -ge 1) -and $falhasStep.Count -eq 0)
    $obsStep = "modo=$modoPasso passo='$lPasso' visibilidade='$lVis' falhas_log=$($falhasStep.Count)"
  } else {
    $obsStep = "modo=$modoPasso passo=$($passoLinhas.Count) visibilidade=$($visStepLinhas.Count) falhas_log=$($falhasStep.Count) linhas='$(Resumir-Linhas -Linhas $linhasStep -Max 2)'"
  }
  Add-ResultadoOuFalhar -Id 'VIS-02' -Nome 'Passo na vista: Action para B e resposta ao movente' -Esperado 'result=passo de A, result=visibilidade de A com acoes>=1, remocoes=0, criacoes=0, falhas_construcao=0' -Observado $obsStep -Ok $okStep -Evidencia (Join-Path $script:EvA '06-passo.png')
  [void](Save-TelaCtx -Ctx $script:CtxA -Nome '06-passo')

  Write-Host '== Validacao: travessia de vista (saida) =='
  $cursorSaida = Get-CursorLog -Caminho $script:LogCanal
  $padraoDeltaSaida = 'result=visibilidade sessao=' + $script:SessaoServidorA + ' acoes=[1-9]\d* remocoes=[1-9]\d* criacoes=0 falhas_construcao=0'
  $autoSaida = Invoke-CaminharVis -Ctx $script:CtxA -LogCanal $script:LogCanal -SessaoId $script:SessaoServidorA -CliqueX 520 -CliqueY 340 -Pontos @('520,340','660,340','520,460','660,460','400,420','280,340','400,180','620,300') -PadraoDelta $padraoDeltaSaida -MaxCliques 24 -TimeoutPassoSec 2 -MaxCliquesPorPonto 6
  $modoSaida = 'auto'
  if (-not $autoSaida.Ok) {
    $modoSaida = 'operador'
    [void](Read-Operador -Mensagem ("A automacao nao concluiu a saida de vista ($($autoSaida.Motivo); ultimo passo: $($autoSaida.UltimoPasso)). Com foco no cliente A, ande para longe de B ate A sair da vista de B (mais de 16 tiles em x ou y) e pressione Enter quando B deixar de ver A. Mantenha B parado."))
    [void](Wait-LogPadrao -Caminho $script:LogCanal -Desde $cursorSaida -Padrao $padraoDeltaSaida -TimeoutSec 120)
  }
  $linhasSaida = @((Get-LinhasDesdeLog -Caminho $script:LogCanal -Desde $cursorSaida).Linhas)
  $falhasSaida = @(Test-LinhasFalhaVisibilidade -Linhas $linhasSaida)
  $linhaVisSaida = @($linhasSaida | Where-Object { $_ -match $padraoDeltaSaida } | Select-Object -Last 1)
  $linhaMovSaida = @($linhasSaida | Where-Object { $_ -match ('result=visibilidade_mover sessao=' + $script:SessaoServidorA + ' remocoes=[1-9]\d* criacoes=0 pk_infos=0 falhas_construcao=0') } | Select-Object -Last 1)
  $okSaida = ($linhaVisSaida.Count -gt 0 -and $linhaMovSaida.Count -gt 0 -and $falhasSaida.Count -eq 0)
  $obsSaida = "modo=$modoSaida cliques=$($autoSaida.Cliques) visibilidade='$([string]$linhaVisSaida)' mover='$([string]$linhaMovSaida)' falhas_log=$($falhasSaida.Count)"
  if (-not $okSaida) { $obsSaida = "$obsSaida linhas='$(Resumir-Linhas -Linhas $linhasSaida -Max 2)'" }
  Add-ResultadoOuFalhar -Id 'VIS-03' -Nome 'Travessia de vista na saida: B perde A com RemoveMob' -Esperado 'result=visibilidade de A com acoes>=1, remocoes>=1, criacoes=0 e result=visibilidade_mover de A com remocoes>=1, criacoes=0, falhas_construcao=0' -Observado $obsSaida -Ok $okSaida -Evidencia (Join-Path $script:EvA '07-travessia-saida.png')
  [void](Save-TelaCtx -Ctx $script:CtxA -Nome '07-travessia-saida')

  Write-Host '== Validacao: travessia de vista (retorno) =='
  $cursorRetorno = Get-CursorLog -Caminho $script:LogCanal
  $padraoDeltaRetorno = 'result=visibilidade sessao=' + $script:SessaoServidorA + ' acoes=[1-9]\d* remocoes=0 criacoes=[1-9]\d* falhas_construcao=0'
  $autoRetorno = $null
  if ($modoSaida -eq 'auto') {
    $autoRetorno = Invoke-CaminharVis -Ctx $script:CtxA -LogCanal $script:LogCanal -SessaoId $script:SessaoServidorA -CliqueX 280 -CliqueY 260 -Pontos @('280,260','140,260','280,380','140,380','400,180','520,260','180,300','620,300') -PadraoDelta $padraoDeltaRetorno -MaxCliques 24 -TimeoutPassoSec 2 -MaxCliquesPorPonto 6
  }
  $modoRetorno = 'auto'
  if (-not $autoRetorno -or -not $autoRetorno.Ok) {
    $modoRetorno = 'operador'
    $motivoAuto = if ($autoRetorno) { $autoRetorno.Motivo } else { 'saida feita pelo operador' }
    [void](Read-Operador -Mensagem ("A automacao nao concluiu o retorno de vista ($motivoAuto). Com foco no cliente A, ande de volta para perto de B ate B voltar a ver A e pressione Enter quando A reaparecer na tela de B. Mantenha B parado."))
    [void](Wait-LogPadrao -Caminho $script:LogCanal -Desde $cursorRetorno -Padrao $padraoDeltaRetorno -TimeoutSec 120)
  }
  $linhasRetorno = @((Get-LinhasDesdeLog -Caminho $script:LogCanal -Desde $cursorRetorno).Linhas)
  $falhasRetorno = @(Test-LinhasFalhaVisibilidade -Linhas $linhasRetorno)
  $linhaVisRetorno = @($linhasRetorno | Where-Object { $_ -match $padraoDeltaRetorno } | Select-Object -Last 1)
  $linhaMovRetorno = @($linhasRetorno | Where-Object { $_ -match ('result=visibilidade_mover sessao=' + $script:SessaoServidorA + ' remocoes=0 criacoes=[1-9]\d* pk_infos=\d+ falhas_construcao=0') } | Select-Object -Last 1)
  $okRetorno = ($linhaVisRetorno.Count -gt 0 -and $linhaMovRetorno.Count -gt 0 -and $falhasRetorno.Count -eq 0)
  $cliquesRet = if ($autoRetorno) { $autoRetorno.Cliques } else { 0 }
  $obsRetorno = "modo=$modoRetorno cliques=$cliquesRet visibilidade='$([string]$linhaVisRetorno)' mover='$([string]$linhaMovRetorno)' falhas_log=$($falhasRetorno.Count)"
  if (-not $okRetorno) { $obsRetorno = "$obsRetorno linhas='$(Resumir-Linhas -Linhas $linhasRetorno -Max 2)'" }
  Add-ResultadoOuFalhar -Id 'VIS-04' -Nome 'Travessia de vista no retorno: B volta a ver A com CreateMob' -Esperado 'result=visibilidade de A com acoes>=1, remocoes=0, criacoes>=1 e result=visibilidade_mover de A com criacoes>=1, remocoes=0, falhas_construcao=0' -Observado $obsRetorno -Ok $okRetorno -Evidencia (Join-Path $script:EvA '08-travessia-retorno.png')
  [void](Save-TelaCtx -Ctx $script:CtxA -Nome '08-travessia-retorno')

  Write-Host '== Validacao: teleporte Armia -> Noatum =='
  $promptIda = 'Com o cliente A, leve o personagem ao portal de Armia em (2116,2100) (aceito x=2116..2119, y=2100..2103). Mantenha B perto do portal, dentro da vista de A (ex.: B em (2100,2092) ou mais perto); os dois precisam aparecer na tela. Nao clique em Confirmar: a automacao tenta detectar e clicar. Pressione Enter quando A estiver no portal e B na vista.'
  $posB = Get-UltimaPosicaoVis -LogCanal $script:LogCanal -SessaoId $script:SessaoServidorB
  if (-not $posB.Ok -or $posB.X -lt 2106) {
    for ($mB = 0; $mB -lt 6; $mB++) {
      if ($posB.Ok -and ($posB.X -ge 2106 -or $posB.X -gt 2112 -or $posB.Y -gt 2104)) { break }
      $cursorB = Get-CursorLog -Caminho $script:LogCanal
      Focus-WydJanela $script:CtxB.Wyd
      Invoke-WydCliqueCliente -Processo $script:CtxB.Wyd -X 400 -Y 140
      [void](Wait-LogPadrao -Caminho $script:LogCanal -Desde $cursorB -Padrao ('result=passo sessao=' + $script:SessaoServidorB + ' ') -TimeoutSec 2)
      Start-Sleep -Milliseconds 200
      $posB = Get-UltimaPosicaoVis -LogCanal $script:LogCanal -SessaoId $script:SessaoServidorB
      if ($posB.Ok -and $posB.X -ge 2106) { break }
    }
    $posB = Get-UltimaPosicaoVis -LogCanal $script:LogCanal -SessaoId $script:SessaoServidorB
    if ($posB.Ok) { Write-Host ("B_APROXIMADO pos=" + $posB.X + "," + $posB.Y) } else { Write-Host 'B_APROXIMADO sem_passo' }
  }
  $rIda = Invoke-TeleporteVis -Ctx $script:CtxA -LogCanal $script:LogCanal -SessaoId $script:SessaoServidorA -PromptOperador $promptIda -OrigemXMin 2116 -OrigemXMax 2119 -OrigemYMin 2100 -OrigemYMax 2103 -DestinoX 1044 -DestinoY 1724 -PadraoVis ('result=visibilidade sessao=' + $script:SessaoServidorA + ' acoes=[1-9]\d* remocoes=[1-9]\d* criacoes=0 falhas_construcao=0') -PadraoMover ('result=visibilidade_mover sessao=' + $script:SessaoServidorA + ' remocoes=[1-9]\d* criacoes=0 pk_infos=0 falhas_construcao=0') -NomeEvidencia '06-teleporte-ida' -MarcarMapa
  $falhasIda = @(Test-LinhasFalhaVisibilidade -Linhas @($rIda.Linhas))
  $falhasConstIda = @(Test-LinhasComFalhasConstrucao -Linhas @($rIda.Linhas))
  $okIda = ($rIda.Ok -and $rIda.LinhaTele -and $rIda.LinhaVis -and $rIda.LinhaMover -and $falhasIda.Count -eq 0 -and $falhasConstIda.Count -eq 0)
  $obsIda = "teleporte='$($rIda.LinhaTele)' visibilidade='$($rIda.LinhaVis)' mover='$($rIda.LinhaMover)' falhas_log=$($falhasIda.Count) falhas_construcao=$($falhasConstIda.Count)"
  if ($rIda.Motivo) { $obsIda = "$obsIda motivo='$($rIda.Motivo)'" }
  Add-ResultadoOuFalhar -Id 'VIS-05' -Nome 'Teleporte Armia->Noatum: Action Effect=1 e B recebe RemoveMob' -Esperado 'result=teleporte de A em 2116..2119,2100..2103 -> 1044,1724; visibilidade de A com acoes>=1, remocoes>=1, criacoes=0; mover com remocoes>=1, criacoes=0; sem falhas' -Observado $obsIda -Ok $okIda -Evidencia (Join-Path $script:EvA '06-teleporte-ida.png')

  Write-Host '== Validacao: teleporte Noatum -> Armia =='
  $promptVolta = 'No cliente A (agora em Noatum), leve o personagem ao portal em (1044,1724) (aceito x=1044..1047, y=1724..1727). B deve continuar em Armia, perto do portal de Armia. Nao clique em Confirmar: a automacao tenta detectar e clicar. Pressione Enter quando A estiver no portal de Noatum.'
  $rVolta = Invoke-TeleporteVis -Ctx $script:CtxA -LogCanal $script:LogCanal -SessaoId $script:SessaoServidorA -PromptOperador $promptVolta -OrigemXMin 1044 -OrigemXMax 1047 -OrigemYMin 1724 -OrigemYMax 1727 -DestinoX 2116 -DestinoY 2100 -PadraoVis ('result=visibilidade sessao=' + $script:SessaoServidorA + ' acoes=[1-9]\d* remocoes=0 criacoes=[1-9]\d* falhas_construcao=0') -PadraoMover ('result=visibilidade_mover sessao=' + $script:SessaoServidorA + ' remocoes=0 criacoes=[1-9]\d* pk_infos=[1-9]\d* falhas_construcao=0') -NomeEvidencia '07-teleporte-volta'
  $falhasVolta = @(Test-LinhasFalhaVisibilidade -Linhas @($rVolta.Linhas))
  $falhasConstVolta = @(Test-LinhasComFalhasConstrucao -Linhas @($rVolta.Linhas))
  $okVolta = ($rVolta.Ok -and $rVolta.LinhaTele -and $rVolta.LinhaVis -and $rVolta.LinhaMover -and $falhasVolta.Count -eq 0 -and $falhasConstVolta.Count -eq 0)
  $obsVolta = "teleporte='$($rVolta.LinhaTele)' visibilidade='$($rVolta.LinhaVis)' mover='$($rVolta.LinhaMover)' falhas_log=$($falhasVolta.Count) falhas_construcao=$($falhasConstVolta.Count)"
  if ($rVolta.Motivo) { $obsVolta = "$obsVolta motivo='$($rVolta.Motivo)'" }
  Add-ResultadoOuFalhar -Id 'VIS-06' -Nome 'Teleporte Noatum->Armia: Action Effect=1 e B volta a ver A' -Esperado 'result=teleporte de A em 1044..1047,1724..1727 -> 2116,2100; visibilidade de A com acoes>=1, remocoes=0, criacoes>=1; mover com criacoes>=1, remocoes=0; sem falhas' -Observado $obsVolta -Ok $okVolta -Evidencia (Join-Path $script:EvA '07-teleporte-volta.png')

  Write-Host '== Validacao: logout de A com B ainda em cena =='
  [void](Read-Operador -Mensagem 'Vamos validar o logout de A: mantenha o cliente B aberto e A visivel para B (apos a volta do teleporte os dois devem estar na vista). Pressione Enter para encerrar A com stop limpo da captura A.')
  $cursorLogout = Get-CursorLog -Caminho $script:LogCanal
  $stopProcLogoutA = $null
  try { $stopProcLogoutA = Start-ParadaSessao -Sessao $script:SessaoA } catch {}
  Close-ClienteIndividual -Ctx $script:CtxA
  $rLogout = Wait-LogPadrao -Caminho $script:LogCanal -Desde $cursorLogout -Padrao ('result=visibilidade_saida sessao=' + $script:SessaoServidorA + ' remocoes=(\d+)') -TimeoutSec 12
  $linhasLogout = @((Get-LinhasDesdeLog -Caminho $script:LogCanal -Desde $cursorLogout).Linhas)
  $falhasLogout = @(Test-LinhasFalhaVisibilidade -Linhas $linhasLogout)
  $linhaLogout = ''
  $remLogout = 0
  $okLogout = $false
  if ($rLogout.Ok) {
    $linhaLogout = [string](@($rLogout.Achadas | Select-Object -Last 1)[0])
    $remLogout = [int](Get-CampoLog -Linha $linhaLogout -Campo 'remocoes')
    $okLogout = ($remLogout -ge 1 -and $falhasLogout.Count -eq 0)
  }
  $script:FimA = Complete-ParadaSessao -Sessao $script:SessaoA -Ctx $script:CtxA -ClientDir $script:ClientDirA -StopProc $stopProcLogoutA -ManterCliente
  $script:SessaoAParada = $true
  $obsLogout = "result='$linhaLogout' remocoes=$remLogout falhas_log=$($falhasLogout.Count)"
  if (-not $okLogout -and $linhasLogout.Count -gt 0) { $obsLogout = "$obsLogout linhas='$(Resumir-Linhas -Linhas $linhasLogout -Max 2)'" }
  Add-ResultadoOuFalhar -Id 'VIS-07' -Nome 'Logout de A: B recebe RemoveMob LOGOUT' -Esperado 'result=visibilidade_saida de A com remocoes>=1 (B ainda em cena) e sem falha de entrega' -Observado $obsLogout -Ok $okLogout -Evidencia (Join-Path $script:EvA 'ficha.md')
  $script:CapturaAAdicionada = $true
  $capA = Add-ResultadoCapturaVis -Id 'CAP-01' -Rotulo 'A' -Fim $script:FimA
  if (-not $capA) { throw 'CAP-01 falhou' }

  Write-Host '== Encerrando B =='
  $stopProcB = $null
  try { $stopProcB = Start-ParadaSessao -Sessao $script:SessaoB } catch {}
  $script:FimB = Complete-ParadaSessao -Sessao $script:SessaoB -Ctx $script:CtxB -ClientDir $script:ClientDirB -StopProc $stopProcB
  $script:SessaoBParada = $true
  $script:CapturaBAdicionada = $true
  $capB = Add-ResultadoCapturaVis -Id 'CAP-02' -Rotulo 'B' -Fim $script:FimB
  if (-not $capB) { throw 'CAP-02 falhou' }

  $linhasRun = @((Get-LinhasDesdeLog -Caminho $script:LogCanal -Desde $script:CursorRun).Linhas)
  $falhasRun = @(Test-LinhasFalhaVisibilidade -Linhas $linhasRun)
  $construcaoRun = @(Test-LinhasComFalhasConstrucao -Linhas $linhasRun)
  Add-ResultadoOuFalhar -Id 'VIS-08' -Nome 'Logs do canal sem falhas de entrega/construcao' -Esperado 'nenhuma linha result=visibilidade_entrega_falhou, result=visibilidade_construcao_falhou ou falhas_construcao>0 no canal' -Observado "falhas_entrega_ou_construcao=$($falhasRun.Count) falhas_construcao=$($construcaoRun.Count) linhas_novas=$($linhasRun.Count)" -Ok ($falhasRun.Count -eq 0 -and $construcaoRun.Count -eq 0)
  $script:FluxoOk = $true

} catch {
  $script:Erro = [string]$_.Exception.Message
  try { [void](Save-TelaCtx -Ctx $script:CtxA -Nome 'erro-cliente-a') } catch {}
  try { [void](Save-TelaCtx -Ctx $script:CtxB -Nome 'erro-cliente-b') } catch {}
  if (@($script:Resultados | Where-Object { $_.Status -eq 'FALHA' }).Count -eq 0) {
    [void](Add-Falha -Id 'ERRO' -Nome 'Execucao da automacao' -Detalhe $script:Erro)
  }
} finally {
  $ctxCleanA = $script:CtxA
  if (-not $ctxCleanA) { $ctxCleanA = [pscustomobject]@{ Rotulo = 'A'; ClientDir = $script:ClientDirA; Wyd = $null; Launcher = $null } }
  $ctxCleanB = $script:CtxB
  if (-not $ctxCleanB) { $ctxCleanB = [pscustomobject]@{ Rotulo = 'B'; ClientDir = $script:ClientDirB; Wyd = $null; Launcher = $null } }

  if ($script:SessaoA -and -not $script:SessaoAParada) {
    try {
      $script:FimA = Stop-SessaoIndividual -Sessao $script:SessaoA -Ctx $ctxCleanA -ClientDir $script:ClientDirA
      $script:SessaoAParada = $true
    } catch {
      try { Close-ClienteIndividual -Ctx $ctxCleanA } catch {}
      $pidEcap = Get-EcapPidSessao -SessionDir $script:SessaoA.SessionDir
      if ($pidEcap -gt 0) { try { Stop-Process -Id $pidEcap -Force -ErrorAction SilentlyContinue } catch {} }
      if ($script:SessaoA.StartProc -and -not $script:SessaoA.StartProc.HasExited) { try { $script:SessaoA.StartProc | Stop-Process -Force -ErrorAction SilentlyContinue } catch {} }
      $script:SessaoAParada = $true
    }
  }
  if ($script:SessaoB -and -not $script:SessaoBParada) {
    try {
      $script:FimB = Stop-SessaoIndividual -Sessao $script:SessaoB -Ctx $ctxCleanB -ClientDir $script:ClientDirB
      $script:SessaoBParada = $true
    } catch {
      try { Close-ClienteIndividual -Ctx $ctxCleanB } catch {}
      $pidEcap = Get-EcapPidSessao -SessionDir $script:SessaoB.SessionDir
      if ($pidEcap -gt 0) { try { Stop-Process -Id $pidEcap -Force -ErrorAction SilentlyContinue } catch {} }
      if ($script:SessaoB.StartProc -and -not $script:SessaoB.StartProc.HasExited) { try { $script:SessaoB.StartProc | Stop-Process -Force -ErrorAction SilentlyContinue } catch {} }
      $script:SessaoBParada = $true
    }
  }

  if ($script:SessaoA -or $script:SessaoB) {
    foreach ($nomeProc in @('WYD', 'WYDLauncher', 'wyd-capture-endpoint', 'wyd-captura')) {
      foreach ($p in @(Get-Process -Name $nomeProc -ErrorAction SilentlyContinue)) {
        try { $p | Stop-Process -Force -ErrorAction SilentlyContinue } catch {}
      }
    }
    Start-Sleep -Milliseconds 300
  }

  $restErrA = ''
  $restErrB = ''
  try {
    $sdirA = if ($script:SessaoA) { $script:SessaoA.SessionDir } else { '' }
    $rRestA = Restore-WydEstadoCliente -ClientDir $script:ClientDirA -SessionDir $sdirA -CaptureRoot $script:CaptureRoot
    $estA = Get-WydEstadoCliente -ClientDir $script:ClientDirA
    $script:RestauradoA = ($rRestA.Ok -and $estA.Ok)
  } catch { $restErrA = [string]$_.Exception.Message }
  try {
    $sdirB = if ($script:SessaoB) { $script:SessaoB.SessionDir } else { '' }
    $rRestB = Restore-WydEstadoCliente -ClientDir $script:ClientDirB -SessionDir $sdirB -CaptureRoot $script:CaptureRoot
    $estB = Get-WydEstadoCliente -ClientDir $script:ClientDirB
    $script:RestauradoB = ($rRestB.Ok -and $estB.Ok)
  } catch { $restErrB = [string]$_.Exception.Message }

  if ($script:SessaoA -and -not $script:CapturaAAdicionada) {
    $script:CapturaAAdicionada = $true
    [void](Add-ResultadoCapturaVis -Id 'CAP-01' -Rotulo 'A' -Fim $script:FimA)
  }
  if ($script:SessaoB -and -not $script:CapturaBAdicionada) {
    $script:CapturaBAdicionada = $true
    [void](Add-ResultadoCapturaVis -Id 'CAP-02' -Rotulo 'B' -Fim $script:FimB)
  }

  $procsRestantes = @()
  foreach ($nomeProc in @('WYD', 'WYDLauncher', 'wyd-capture-endpoint', 'wyd-captura')) {
    $procsRestantes += @(Get-Process -Name $nomeProc -ErrorAction SilentlyContinue)
  }
  $paradaOkA = ((-not $script:SessaoA) -or $script:SessaoAParada)
  $paradaOkB = ((-not $script:SessaoB) -or $script:SessaoBParada)
  $stSessaoA = if (-not $script:SessaoA) { 'nao_iniciada' } elseif ($script:SessaoAParada) { 'parada' } else { 'ativa' }
  $stSessaoB = if (-not $script:SessaoB) { 'nao_iniciada' } elseif ($script:SessaoBParada) { 'parada' } else { 'ativa' }
  $okEnc = ($script:RestauradoA -and $script:RestauradoB -and $procsRestantes.Count -eq 0 -and $paradaOkA -and $paradaOkB)
  if ($script:EstadoGravado) {
    $obsEnc = "arquivos_originais_A=$($script:RestauradoA) arquivos_originais_B=$($script:RestauradoB) processos_restantes=$($procsRestantes.Count) sessoes=A:$stSessaoA B:$stSessaoB"
    if ($restErrA) { $obsEnc = "$obsEnc erro_restore_a='$restErrA'" }
    if ($restErrB) { $obsEnc = "$obsEnc erro_restore_b='$restErrB'" }
    $stEnc = if ($okEnc) { 'PASS' } else { 'FALHA' }
    [void](Add-Resultado -Id 'ENC-01' -Nome 'Restauracao dos dois clientes e limpeza de processos' -Esperado 'arquivos originais nos dois diretorios, nenhum WYD/WYDLauncher/ECAP/CLI ativo e as sessoes iniciadas encerradas' -Observado $obsEnc -Status $stEnc)
  }

  try {
    $linhasRunFinal = @((Get-LinhasDesdeLog -Caminho $script:LogCanal -Desde $script:CursorRun).Linhas)
    $filtradas = @($linhasRunFinal | Where-Object { $_ -match 'result=(visibilidade|passo|teleporte|em_cena)' })
    Set-Content -LiteralPath (Join-Path $script:EvRoot 'log-canal-visibilidade.txt') -Value ($filtradas -join "`n") -Encoding UTF8
  } catch {}

  $falhasFinais = @($script:Resultados | Where-Object { $_.Status -eq 'FALHA' })
  $limpo = ($paradaOkA -and $paradaOkB -and $script:RestauradoA -and $script:RestauradoB -and $procsRestantes.Count -eq 0)
  $script:Ok = ($script:FluxoOk -and $falhasFinais.Count -eq 0 -and -not $script:Erro -and $okEnc)
  if ($script:EstadoGravado -and ($script:Ok -or $limpo)) {
    Remove-EstadoVisibilidade
  }
  $duracaoS = [Math]::Round(((Get-Date) - $script:Inicio).TotalSeconds, 1)
  Write-RelatorioVisibilidade -Ok $script:Ok -Erro $script:Erro -DuracaoS $duracaoS
}

$pass = @($script:Resultados | Where-Object { $_.Status -eq 'PASS' }).Count
$falha = @($script:Resultados | Where-Object { $_.Status -eq 'FALHA' }).Count
$idsFluxoFalha = @($script:Resultados | Where-Object { $_.Status -eq 'FALHA' -and ($_.Id -match '^(VIS-|PRE-)' -or $_.Id -match '^ERRO') })
$exitCode = 0
if (-not $script:Ok) {
  if ($idsFluxoFalha.Count -gt 0) { $exitCode = 1 } else { $exitCode = 2 }
}
"RESULTADO ok=$($script:Ok) total=$(@($script:Resultados).Count) PASS=$pass FALHA=$falha sessao_a=$($script:IdSessaoA) sessao_b=$($script:IdSessaoB) sessoes_servidor_a=$($script:SessaoServidorA) sessoes_servidor_b=$($script:SessaoServidorB)"
if ($script:FimA -or $script:FimB) {
  $ca = if ($script:FimA -and $script:FimA.Ficha) { "completa=$($script:FimA.Ficha.Completa) motivo=$($script:FimA.Ficha.Motivo) verify=$($script:FimA.VerifyExit) restore=$($script:FimA.RestoreExit)" } else { 'sem ficha' }
  $cb = if ($script:FimB -and $script:FimB.Ficha) { "completa=$($script:FimB.Ficha.Completa) motivo=$($script:FimB.Ficha.Motivo) verify=$($script:FimB.VerifyExit) restore=$($script:FimB.RestoreExit)" } else { 'sem ficha' }
  "CAPTURAS A=$ca B=$cb"
}
"EVIDENCIAS $($script:EvRoot)"
if ($script:Erro) { "ERRO $($script:Erro)" }
exit $exitCode
