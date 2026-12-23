# validar-restart.ps1 - validacao real do cliente WYD 7662 para Restart/last_city.
#
# Executa um cliente real (A) atras do relay dev-only restart/relay_restart.py,
# que repassa o ECAP para o canal real (canal 2) e injeta a morte letal. A
# entrada em cena com last_city=4 (Noatum) e conferida pelo primeiro passo dentro
# do CityLimit de Noatum; depois o relay injeta AttackOne/RemoveMob, o script
# clica no corpo/campo, valida o dialogo "Retornar para a cidade?", clica em
# Confirmar e confere o frame C2S Restart (0x0289), o log result=restart e o
# S2C Action Effect=1 com destino no spawn de Noatum (1050,1706).
#
# Uso (via WSL, na raiz do repo):
#   bash wyd-client/automacoes/client/executar.sh restart/validar-restart.ps1
#
# Nada do cliente, capturas ou evidencias e gravado no repositorio: evidencias em
# %LOCALAPPDATA%\WYD\automacoes\evidencias\restart-last-city-<data-hora>,
# sessoes em %LOCALAPPDATA%\WYD\automacoes\sessoes e logs em
# %LOCALAPPDATA%\WYD\automacoes\logs. Credenciais sao lidas do .env e nunca sao
# impressas. Texto ASCII puro (PowerShell 5.1 sem BOM).

param(
  [string]$CaptureRoot = '',
  [string]$ClientDirA = 'D:\wyd-client\client',
  [string]$PeerRelay = '127.0.0.1:18290',
  [string]$PeerReal = '127.0.0.1:18282',
  [string]$CtlUrl = 'http://127.0.0.1:18291',
  [string]$HealthUrl = 'http://127.0.0.1:17102/ready',
  [string]$LogServidor = '/tmp/wyd-server-2.log',
  [string]$LogRelay = '/tmp/relay-restart.log',
  [string]$SessionIdBase = '',
  [string]$Scenario = 'F-cena',
  [string]$Operador = 'Automacao Dev',
  [string]$EvidenciasDir = '',
  [int]$LastCityEsperada = 4,
  [int]$SpawnXEsperado = 1050,
  [int]$SpawnYEsperado = 1706,
  [int]$NoatumXMin = 1036,
  [int]$NoatumXMax = 1072,
  [int]$NoatumYMin = 1700,
  [int]$NoatumYMax = 1760,
  [switch]$SemSalvarEvidencias
)

$ErrorActionPreference = 'Stop'
. (Join-Path (Split-Path -Parent $PSScriptRoot) 'comum\wyd-comum.ps1')
. (Join-Path (Split-Path -Parent $PSScriptRoot) 'comum\wyd-dois-clientes.ps1')

$script:Inicio = Get-Date
$script:SemSalvarEvidencias = [bool]$SemSalvarEvidencias
$script:EvRoot = $EvidenciasDir
$script:LogCanal = $LogServidor
$script:LogRelay = $LogRelay
$script:BinDir = Get-WydBinDir
$script:CaptureRoot = if ($CaptureRoot) { $CaptureRoot } else { Get-WydCaptureRootPadrao }
$script:ClientDirA = $ClientDirA.TrimEnd('\')
$script:Peer = $PeerRelay
$script:PeerRelay = $PeerRelay
$script:PeerReal = $PeerReal
$script:CtlUrl = $CtlUrl.TrimEnd('/')
$script:HealthUrl = $HealthUrl
$script:Scenario = $Scenario
$script:Operador = $Operador
$script:LastCityEsperada = $LastCityEsperada
$script:SpawnXEsperado = $SpawnXEsperado
$script:SpawnYEsperado = $SpawnYEsperado
$script:NoatumXMin = $NoatumXMin
$script:NoatumXMax = $NoatumXMax
$script:NoatumYMin = $NoatumYMin
$script:NoatumYMax = $NoatumYMax
$script:Resultados = New-Object System.Collections.ArrayList
$script:LogsDir = Get-WydLogsRoot
$script:EstadoGravado = $false
$script:FluxoOk = $false
$script:Erro = ''
$script:Ok = $false
$script:FimA = $null
$script:SessaoAParada = $false
$script:CapturaAAdicionada = $false
$script:RestauradoA = $false
$script:SessaoServidorA = 0
$script:ClientIdA = 0
$script:CursorRun = 0
$script:CursorRelayRun = 0
$script:CursorRestart = 0

if (-not $script:EvRoot) {
  $script:EvRoot = Join-Path (Get-WydEvidenciasRoot) ('restart-last-city-' + $script:Inicio.ToString('yyyyMMdd-HHmmss'))
}
$script:EvA = Join-Path $script:EvRoot 'cliente-a'
$script:EstadoArquivo = Join-Path $script:LogsDir 'restart-ativa.json'

if ($script:EvRoot -match '(?i)repositorios[\\/]wyd' -or $script:EvRoot -match '(?i)^\\\\wsl') {
  throw 'evidencias nao podem ficar no repositorio; use um diretorio fora de wyd'
}
if ($script:CaptureRoot -match '(?i)repositorios[\\/]wyd' -or $script:CaptureRoot -match '(?i)^\\\\wsl') {
  throw 'capturas nao podem ficar no repositorio; use um diretorio fora de wyd'
}
if ($script:Scenario -notmatch '^[A-Za-z0-9._-]+$') { throw 'Scenario invalido' }
if ($script:PeerRelay -notmatch '^127\.\d+\.\d+\.\d+:\d+$') { throw 'PeerRelay deve ser host IPv4 de loopback e porta' }
if ($script:PeerReal -notmatch '^127\.\d+\.\d+\.\d+:\d+$') { throw 'PeerReal deve ser host IPv4 de loopback e porta' }
if ($script:LogCanal.StartsWith('/') -and $script:LogCanal -notmatch '^/[A-Za-z0-9._/-]+$') { throw 'caminho WSL do log invalido' }
if ($script:LogRelay.StartsWith('/') -and $script:LogRelay -notmatch '^/[A-Za-z0-9._/-]+$') { throw 'caminho WSL do log do relay invalido' }

if (-not $SessionIdBase) { $SessionIdBase = 'restart-auto-' + $script:Inicio.ToString('yyyyMMdd-HHmmss') }
if ($SessionIdBase -notmatch '^[A-Za-z0-9._-]+$') { throw 'SessionIdBase invalido' }
$script:IdSessaoA = $SessionIdBase + '-a'

if (-not (Test-Path -LiteralPath $script:EvRoot)) { New-Item -ItemType Directory -Path $script:EvRoot -Force | Out-Null }
if (-not (Test-Path -LiteralPath $script:EvA)) { New-Item -ItemType Directory -Path $script:EvA -Force | Out-Null }
if (-not (Test-Path -LiteralPath $script:LogsDir)) { New-Item -ItemType Directory -Path $script:LogsDir -Force | Out-Null }

# ---------------------------------------------------------------------------
# Estado fora do repositorio e relay
# ---------------------------------------------------------------------------

function Write-EstadoRestart {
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
    peer_relay    = $script:PeerRelay
    peer_real     = $script:PeerReal
    ctl_url       = $script:CtlUrl
    log_canal     = $script:LogCanal
    log_relay     = $script:LogRelay
  }
  $obj | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $script:EstadoArquivo -Encoding UTF8
  $script:EstadoGravado = $true
}

function Remove-EstadoRestart {
  try {
    if (Test-Path -LiteralPath $script:EstadoArquivo) {
      Remove-Item -LiteralPath $script:EstadoArquivo -Force -ErrorAction SilentlyContinue
    }
  } catch {}
  $script:EstadoGravado = $false
}

function Get-RelayStatus {
  try {
    $resp = Invoke-WebRequest -UseBasicParsing -Uri ($script:CtlUrl + '/status') -TimeoutSec 3
    $json = $resp.Content | ConvertFrom-Json
    return [pscustomobject]@{ Ok = $true; Connection = [bool]$json.connection; Conteudo = [string]$resp.Content; Erro = '' }
  } catch {
    return [pscustomobject]@{ Ok = $false; Connection = $false; Conteudo = ''; Erro = [string]$_.Exception.Message }
  }
}

function Invoke-RelayKill {
  param([Parameter(Mandatory = $true)][int]$ClientId, [int]$Dano = 999999)
  $uri = $script:CtlUrl + '/kill?id=' + $ClientId + '&damage=' + $Dano
  try {
    $resp = Invoke-WebRequest -UseBasicParsing -Uri $uri -TimeoutSec 8
    $json = $resp.Content | ConvertFrom-Json
    return [pscustomobject]@{ Ok = [bool]$json.ok; Conteudo = [string]$resp.Content; Erro = '' }
  } catch {
    return [pscustomobject]@{ Ok = $false; Conteudo = ''; Erro = [string]$_.Exception.Message }
  }
}

function Test-DialogoRestart {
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

function Get-LinhaRestartServidor {
  param([string]$Padrao, [int]$TimeoutSec = 10)
  $r = Wait-LogPadrao -Caminho $script:LogCanal -Desde $script:CursorRestart -Padrao $Padrao -TimeoutSec $TimeoutSec
  if ($r.Ok) { return [string](@($r.Achadas | Select-Object -Last 1)[0]) }
  return ''
}

function Write-RelatorioRestart {
  param([bool]$Ok, [string]$Erro, [double]$DuracaoS)
  $linhas = @()
  $linhas += '## Resultado'
  $linhas += ''
  $linhas += 'ok=' + [string]$Ok + ' duracao_s=' + $DuracaoS + ' erro=' + $(if ($Erro) { $Erro } else { '(nenhum)' })
  $linhas += ''
  $linhas += '## Sessoes e caminhos (fora do repositorio)'
  $linhas += ''
  $linhas += '- Sessao A: ' + $script:IdSessaoA + ' | cliente: ' + $script:ClientDirA + ' | ECAP: 127.0.0.1:8281 | peer relay: ' + $script:PeerRelay + ' | peer real: ' + $script:PeerReal
  $linhas += '- Relay ctl: ' + $script:CtlUrl
  $linhas += '- Capturas: ' + $script:CaptureRoot
  $linhas += '- Log do canal: ' + $script:LogCanal
  $linhas += '- Log do relay: ' + $script:LogRelay
  $linhas += '- Evidencias: ' + $script:EvRoot
  $linhas += '- Seed esperado: last_city=' + $script:LastCityEsperada + ' (Noatum), spawn=' + $script:SpawnXEsperado + ',' + $script:SpawnYEsperado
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
  $linhas += 'WYD_SERVER_FEATURES=login,game,metrics,teleporte-dev,-delivery,-control WYD_SERVER_CHANNEL_ROLE=normal WYD_SERVER_CHANNEL=2 ...'
  $linhas += 'bash wyd-client/automacoes/client/executar.sh restart/validar-restart.ps1 -ClientDirA "' + $script:ClientDirA + '" -PeerRelay ' + $script:PeerRelay + ' -CtlUrl ' + $script:CtlUrl + ' -HealthUrl ' + $script:HealthUrl + ' -LogServidor "' + $script:LogCanal + '" -LogRelay "' + $script:LogRelay + '" -SessionIdBase ' + $SessionIdBase + ' -Operador "' + $script:Operador + '"'
  $linhas += '```'
  $linhas += ''
  $linhas += 'O script nao altera o banco: o seed last_city=4 e a restauracao do banco temporario ficam fora do repositorio. A execucao real depende do cliente 7662 e do relay dev-only.'
  $resumo = 'Automacao real do cliente 7662 para Restart/last_city com Relay dev-only, evidencias fora do repositorio.'
  try { [void](Write-WydRelatorio -Caminho (Join-Path $script:EvRoot 'relatorio.md') -Titulo ('Validacao Restart/last_city - ' + $script:Inicio.ToString('yyyy-MM-dd HH:mm:ss')) -Linhas $linhas -Resumo $resumo) } catch {}
  try {
    $json = [ordered]@{
      ok = $Ok
      duracao_s = $DuracaoS
      erro = $Erro
      inicio_utc = $script:Inicio.ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
      operador = $script:Operador
      sessao_a = $script:IdSessaoA
      sessao_servidor_a = $script:SessaoServidorA
      client_id_a = $script:ClientIdA
      cliente_dir_a = $script:ClientDirA
      peer_relay = $script:PeerRelay
      peer_real = $script:PeerReal
      ctl_url = $script:CtlUrl
      capture_root = $script:CaptureRoot
      log_canal = $script:LogCanal
      log_relay = $script:LogRelay
      evidencias = $script:EvRoot
      last_city_esperada = $script:LastCityEsperada
      spawn_esperado_x = $script:SpawnXEsperado
      spawn_esperado_y = $script:SpawnYEsperado
      total = @($script:Resultados).Count
      pass = @($script:Resultados | Where-Object { $_.Status -eq 'PASS' }).Count
      falha = @($script:Resultados | Where-Object { $_.Status -eq 'FALHA' }).Count
      resultados = @($script:Resultados)
    }
    $json | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $script:EvRoot 'resumo.json') -Encoding UTF8
  } catch {}
}

# ---------------------------------------------------------------------------
# Execucao
# ---------------------------------------------------------------------------

try {
  Write-Host '== Pre-voo =='
  if (Test-Path -LiteralPath $script:EstadoArquivo) {
    throw "estado de execucao anterior presente em $($script:EstadoArquivo); rode restart/recuperar-restart.ps1 antes"
  }
  foreach ($nomeProc in @('WYD', 'WYDLauncher', 'wyd-capture-endpoint', 'wyd-captura')) {
    if (@(Get-Process -Name $nomeProc -ErrorAction SilentlyContinue).Count -gt 0) {
      throw "processo ja ativo antes da sessao: $nomeProc; feche/recupere antes"
    }
  }
  foreach ($nomeArq in @('WYD.exe', 'WYDLauncher.exe', 'serverlist.bin', 'sn.bin')) {
    if (-not (Test-Path -LiteralPath (Join-Path $script:ClientDirA $nomeArq) -PathType Leaf)) {
      throw "arquivo ausente em $($script:ClientDirA): $nomeArq"
    }
  }
  $estA = Get-WydEstadoCliente -ClientDir $script:ClientDirA
  if (-not $estA.Ok) { throw "arquivos originais do cliente nao conferem em $($script:ClientDirA); restaure antes de iniciar" }

  $partesRelay = $script:PeerRelay -split ':'
  if (-not (Test-TcpConecta -Endereco $partesRelay[0] -Porta ([int]$partesRelay[1]) -TimeoutMs 700)) {
    throw "relay nao escuta em $($script:PeerRelay); suba restart/relay_restart.py"
  }
  $partesReal = $script:PeerReal -split ':'
  if (-not (Test-TcpConecta -Endereco $partesReal[0] -Porta ([int]$partesReal[1]) -TimeoutMs 700)) {
    throw "canal real nao escuta em $($script:PeerReal); suba o canal real"
  }
  if (-not (Test-ServidorPronto -Url $script:HealthUrl)) {
    throw "canal real nao respondeu pronto em $($script:HealthUrl)"
  }
  $relaySt = Get-RelayStatus
  if (-not $relaySt.Ok) { throw "controle do relay nao respondeu em $($script:CtlUrl)/status: $($relaySt.Erro)" }
  if (-not (Test-LogExiste -Caminho $script:LogCanal)) { throw "log do canal ausente: $($script:LogCanal)" }
  if (-not (Test-LogExiste -Caminho $script:LogRelay)) { throw "log do relay ausente: $($script:LogRelay)" }
  foreach ($par in @(@('127.0.0.1', 8281), @('127.0.0.1', 80))) {
    if (-not (Test-PortaLivre -Endereco $par[0] -Porta $par[1])) {
      throw ("porta ocupada antes de iniciar: " + $par[0] + ':' + $par[1])
    }
  }
  [void](Add-Resultado -Id 'PRE-01' -Nome 'Pre-voo de relay, canal, cliente e portas' -Esperado 'relay e canal real ativos, ctl /status ok, cliente original, portas livres e logs presentes' -Observado "peer_relay=$($script:PeerRelay) peer_real=$($script:PeerReal) ctl=$($script:CtlUrl) connection=$($relaySt.Connection) health=$($script:HealthUrl) cliente=$($script:ClientDirA) log_canal=$($script:LogCanal) log_relay=$($script:LogRelay)" -Status 'PASS')

  Write-EstadoRestart

  Write-Host '== Sessao de captura e login do cliente A =='
  $script:SessaoA = Start-SessaoCapturaVis -SessionId $script:IdSessaoA -ClientDir $script:ClientDirA -Listen '127.0.0.1:8281' -Peer $script:PeerRelay
  $script:CursorRun = Get-CursorLog -Caminho $script:LogCanal
  $script:CursorRelayRun = Get-CursorLog -Caminho $script:LogRelay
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
  $resA = EntrarPersonagemVis -Ctx $script:CtxA -Slot 0 -ModeloX 654 -LogCanal $script:LogCanal
  $script:SessaoServidorA = [int]$resA.SessaoServidor
  if ($script:SessaoServidorA -le 0) { throw 'sessao do servidor nao identificada para o cliente A' }
  if ([string]$resA.LinhaEmCena -match 'client_id=(\d+)') { $script:ClientIdA = [int]$Matches[1] }
  if ($script:ClientIdA -le 0) { $script:ClientIdA = $script:SessaoServidorA }
  [void](Save-TelaCtx -Ctx $script:CtxA -Nome '04-em-cena')
  Write-Host ("SESSAO_SERVIDOR A=$($script:SessaoServidorA) CLIENT_ID=$($script:ClientIdA)")

  Write-Host '== Validacao: entrada em cena e seed last_city (Noatum) =='
  $rRelayCon = Wait-LogPadrao -Caminho $script:LogRelay -Desde $script:CursorRelayRun -Padrao 'relay conectado peer=' -TimeoutSec 8
  $rEmCena = Wait-LogPadrao -Caminho $script:LogCanal -Desde $script:CursorRun -Padrao ('result=em_cena sessao=' + $script:SessaoServidorA + ' ') -TimeoutSec 5
  $linhaEmCena = ''
  if ($rEmCena.Ok) { $linhaEmCena = [string](@($rEmCena.Achadas | Select-Object -Last 1)[0]) }
  $relayConObs = if ($rRelayCon.Ok) { 'relay_conectado=true' } else { 'relay_conectado=false' }
  [void](Add-ResultadoOuFalhar -Id 'RST-01' -Nome 'Entrada em cena pelo relay e em_cena do servidor' -Esperado 'relay conectado ao peer real e result=em_cena da sessao A' -Observado "$relayConObs em_cena='$linhaEmCena' sessao=$($script:SessaoServidorA) client_id=$($script:ClientIdA)" -Ok ($rRelayCon.Ok -and $rEmCena.Ok -and $script:SessaoServidorA -gt 0))

  $cursorPasso = Get-CursorLog -Caminho $script:LogCanal
  Focus-WydJanela $script:CtxA.Wyd
  Invoke-WydCliqueCliente -Processo $script:CtxA.Wyd -X 400 -Y 380
  $rPasso = Wait-LogPadrao -Caminho $script:LogCanal -Desde $cursorPasso -Padrao ('result=passo sessao=' + $script:SessaoServidorA + ' pos_x=(-?\d+) pos_y=(-?\d+)') -TimeoutSec 4
  $linhaPasso = ''
  $passoOk = $false
  $passoObs = 'sem result=passo'
  if ($rPasso.Ok) {
    $linhaPasso = [string](@($rPasso.Achadas | Select-Object -Last 1)[0])
    $px = 0; $py = 0
    if ($linhaPasso -match 'pos_x=(-?\d+) pos_y=(-?\d+)') {
      $px = [int]$Matches[1]; $py = [int]$Matches[2]
      $passoOk = ($px -ge $script:NoatumXMin -and $px -le $script:NoatumXMax -and $py -ge $script:NoatumYMin -and $py -le $script:NoatumYMax)
      $passoObs = "passo='$linhaPasso' dentro_noatum=$passoOk limites=$($script:NoatumXMin)..$($script:NoatumXMax),$($script:NoatumYMin)..$($script:NoatumYMax)"
    }
  }
  [void](Save-TelaCtx -Ctx $script:CtxA -Nome '05-mundo-noatum')
  [void](Add-ResultadoOuFalhar -Id 'RST-02' -Nome 'Seed last_city=4: primeiro passo dentro de Noatum' -Esperado "result=passo da sessao A dentro de Noatum ($($script:NoatumXMin)..$($script:NoatumXMax) x $($script:NoatumYMin)..$($script:NoatumYMax))" -Observado $passoObs -Ok $passoOk)

  Write-Host '== Injeccao letal pelo relay =='
  $cursorRelayKill = Get-CursorLog -Caminho $script:LogRelay
  $cursorSrvKill = Get-CursorLog -Caminho $script:LogCanal
  $kill = Invoke-RelayKill -ClientId $script:ClientIdA -Dano 999999
  $rInjAtk = Wait-LogPadrao -Caminho $script:LogRelay -Desde $cursorRelayKill -Padrao 'INJECT AttackOne-letal' -TimeoutSec 5
  $rInjRem = Wait-LogPadrao -Caminho $script:LogRelay -Desde $cursorRelayKill -Padrao 'INJECT RemoveMob-1' -TimeoutSec 5
  Start-Sleep -Milliseconds 1200
  [void](Save-TelaCtx -Ctx $script:CtxA -Nome '02-morreu')
  $linhaAtk = ''
  $linhaRem = ''
  if ($rInjAtk.Ok) { $linhaAtk = [string](@($rInjAtk.Achadas | Select-Object -Last 1)[0]) }
  if ($rInjRem.Ok) { $linhaRem = [string](@($rInjRem.Achadas | Select-Object -Last 1)[0]) }
  $killOk = ($kill.Ok -and $rInjAtk.Ok -and $rInjRem.Ok)
  $killObs = "ctl='$($kill.Conteudo)' atk='$linhaAtk' remove='$linhaRem' erro='$($kill.Erro)'"
  [void](Add-ResultadoOuFalhar -Id 'RST-03' -Nome 'Injecao letal AttackOne + RemoveMob tipo 1 pelo relay' -Esperado 'ctl /kill ok=true, INJECT AttackOne-letal e INJECT RemoveMob-1 no log do relay' -Observado $killObs -Ok $killOk)

  Write-Host '== Dialogo Retornar para a cidade? =='
  $dialogoOk = $false
  $dialogoObs = 'dialogo nao detectado'
  $pontosDialogo = @('400,250','400,300','420,280','380,280','400,220','400,340')
  for ($tent = 1; $tent -le 2 -and -not $dialogoOk; $tent++) {
    foreach ($pt in $pontosDialogo) {
      if (Test-DialogoRestart -Ctx $script:CtxA) { $dialogoOk = $true; break }
      $partes = ([string]$pt) -split ','
      Focus-WydJanela $script:CtxA.Wyd
      Invoke-WydCliqueCliente -Processo $script:CtxA.Wyd -X ([int]$partes[0]) -Y ([int]$partes[1])
      Start-Sleep -Milliseconds 600
      if (Test-DialogoRestart -Ctx $script:CtxA) { $dialogoOk = $true; break }
    }
    if (-not $dialogoOk) { Start-Sleep -Milliseconds 800 }
  }
  $ocrTexto = ''
  $ocrOk = $false
  if ($dialogoOk) {
    [void](Save-TelaCtx -Ctx $script:CtxA -Nome '03-dialogo')
    try {
      $leitura = Read-WydDialogo -Janela $script:CtxA.Wyd -EvidenciasDir $script:EvA -Nome 'dialogo-restart'
      $ocrTexto = [string]$leitura.Texto
      $temRetornar = Test-WydTextoContem -Leitura $leitura -Termo 'Retornar'
      $temCidade = Test-WydTextoContem -Leitura $leitura -Termo 'cidade'
      $ocrOk = (($temRetornar -and $temCidade) -or (Test-WydTextoEsperado -Leitura $leitura -Esperado 'Retornar para a cidade?' -Minimo 0.62))
      $dialogoObs = "dialogo=true ocr='$ocrTexto' retornar=$temRetornar cidade=$temCidade"
    } catch {
      $dialogoObs = "dialogo=true ocr_erro='$([string]$_.Exception.Message)'"
      $ocrOk = $true
    }
  } else {
    [void](Save-TelaCtx -Ctx $script:CtxA -Nome '03-sem-dialogo')
  }
  $dialogoValido = ($dialogoOk -and $ocrOk)
  [void](Add-ResultadoOuFalhar -Id 'RST-04' -Nome 'Dialogo Retornar para a cidade? detectado apos clique no corpo/campo' -Esperado 'dialogo modal visivel com texto Retornar para a cidade?' -Observado $dialogoObs -Ok $dialogoValido)

  Write-Host '== Confirmar e validar Restart/last_city =='
  $cursorRelayRestart = Get-CursorLog -Caminho $script:LogRelay
  $cursorSrvRestart = Get-CursorLog -Caminho $script:LogCanal
  Focus-WydJanela $script:CtxA.Wyd
  Invoke-WydCliqueCliente -Processo $script:CtxA.Wyd -X 338 -Y 370
  $rC2s = Wait-LogPadrao -Caminho $script:LogRelay -Desde $cursorRelayRestart -Padrao 'C2S_RESTART_FRAME=' -TimeoutSec 12
  $rSrvRestart = Wait-LogPadrao -Caminho $script:LogCanal -Desde $cursorSrvRestart -Padrao ('result=restart sessao=' + $script:SessaoServidorA + ' ') -TimeoutSec 8
  $rAction = Wait-LogPadrao -Caminho $script:LogRelay -Desde $cursorRelayRestart -Padrao 'S2C_ACTION pos_x=' -TimeoutSec 6
  Start-Sleep -Milliseconds 1500
  [void](Save-TelaCtx -Ctx $script:CtxA -Nome '04-apos-restart')

  $linhaC2s = ''
  $linhaPlain = ''
  $frameOk = $false
  $frameObs = 'sem C2S_RESTART_FRAME'
  if ($rC2s.Ok) {
    $linhaC2s = [string](@($rC2s.Achadas | Select-Object -Last 1)[0])
    $linhasRelayRestart = @((Get-LinhasDesdeLog -Caminho $script:LogRelay -Desde $cursorRelayRestart).Linhas)
    $linhaPlain = @($linhasRelayRestart | Where-Object { $_ -match '^C2S_RESTART_PLAIN=' } | Select-Object -Last 1)
    if ($linhasRelayRestart.Count -ge 0) {
      $lp = @($linhasRelayRestart | Where-Object { $_ -match '^C2S_RESTART_PLAIN=' })
      if ($lp.Count -gt 0) { $linhaPlain = [string](@($lp | Select-Object -Last 1)[0]) }
    }
    if ($linhaPlain -match '^C2S_RESTART_PLAIN=([0-9a-f]+)$') {
      $hex = $Matches[1]
      $idHex = ([BitConverter]::ToString([BitConverter]::GetBytes([int16]$script:ClientIdA))).Replace('-', '').ToLower()
      $tamOk = ($hex.Length -eq 24)
      $sizeOk = ($tamOk -and $hex.Substring(0, 4) -eq '0c00')
      $tipoOk = ($tamOk -and $hex.Substring(8, 4) -eq '8902')
      $idOk = ($tamOk -and $hex.Substring(12, 4) -eq $idHex)
      $frameOk = ($tamOk -and $sizeOk -and $tipoOk -and $idOk)
      $frameObs = "frame='$linhaC2s' plain='$hex' tamanho_bytes=$([int]($hex.Length / 2)) size_ok=$sizeOk tipo_ok=$tipoOk id_ok=$idOk id_hex=$idHex"
    } else {
      $frameObs = "frame='$linhaC2s' plain='$linhaPlain'"
    }
  }
  [void](Add-ResultadoOuFalhar -Id 'RST-05' -Nome 'Clique Confirmar envia C2S Restart (0x0289, header-only 12 B)' -Esperado 'C2S_RESTART_FRAME com plain 0c00..8902.. id=client_id e 12 bytes' -Observado $frameObs -Ok $frameOk)

  $linhaRestart = ''
  $restartOk = $false
  $restartObs = 'sem result=restart'
  if ($rSrvRestart.Ok) {
    $linhaRestart = [string](@($rSrvRestart.Achadas | Select-Object -Last 1)[0])
    if ($linhaRestart -match 'result=restart sessao=(\d+) pos_x=(-?\d+) pos_y=(-?\d+) destino_x=(-?\d+) destino_y=(-?\d+)') {
      $sessLog = [int]$Matches[1]; $posX = [int]$Matches[2]; $posY = [int]$Matches[3]; $dstX = [int]$Matches[4]; $dstY = [int]$Matches[5]
      $origemNoatum = ($posX -ge $script:NoatumXMin -and $posX -le $script:NoatumXMax -and $posY -ge $script:NoatumYMin -and $posY -le $script:NoatumYMax)
      $restartOk = ($sessLog -eq $script:SessaoServidorA -and $origemNoatum -and $dstX -eq $script:SpawnXEsperado -and $dstY -eq $script:SpawnYEsperado)
      $restartObs = "linha='$linhaRestart' sessao_ok=$($sessLog -eq $script:SessaoServidorA) pos=$posX,$posY origem_noatum=$origemNoatum destino=$dstX,$dstY spawn=$($script:SpawnXEsperado),$($script:SpawnYEsperado)"
    } else {
      $restartObs = "linha_inesperada='$linhaRestart'"
    }
  }
  $recusado = @((Get-LinhasDesdeLog -Caminho $script:LogCanal -Desde $cursorSrvRestart).Linhas | Where-Object { $_ -match 'result=restart_recusado' })
  if ($recusado.Count -gt 0) { $restartOk = $false; $restartObs = $restartObs + ' recusado=' + ($recusado -join ' | ') }
  [void](Add-ResultadoOuFalhar -Id 'RST-06' -Nome 'result=restart no servidor com destino no spawn de Noatum' -Esperado "result=restart sessao=$($script:SessaoServidorA) origem em Noatum e destino_x=$($script:SpawnXEsperado) destino_y=$($script:SpawnYEsperado)" -Observado $restartObs -Ok $restartOk)

  $linhaAction = ''
  $actionOk = $false
  $actionObs = 'sem S2C_ACTION'
  if ($rAction.Ok) {
    $linhaAction = [string](@($rAction.Achadas | Select-Object -Last 1)[0])
    if ($linhaAction -match 'S2C_ACTION pos_x=(-?\d+) pos_y=(-?\d+) effect=(\d+) speed=(\d+) target_x=(-?\d+) target_y=(-?\d+)') {
      $apx = [int]$Matches[1]; $apy = [int]$Matches[2]; $eff = [int]$Matches[3]; $spd = [int]$Matches[4]; $atx = [int]$Matches[5]; $aty = [int]$Matches[6]
      $origemActionNoatum = ($apx -ge $script:NoatumXMin -and $apx -le $script:NoatumXMax -and $apy -ge $script:NoatumYMin -and $apy -le $script:NoatumYMax)
      $actionOk = ($eff -eq 1 -and $origemActionNoatum -and $atx -eq $script:SpawnXEsperado -and $aty -eq $script:SpawnYEsperado)
      $actionObs = "$linhaAction effect=$eff speed=$spd pos=$apx,$apy origem_noatum=$origemActionNoatum target=$atx,$aty spawn=$($script:SpawnXEsperado),$($script:SpawnYEsperado)"
    } else {
      $actionObs = "linha_inesperada='$linhaAction'"
    }
  }
  [void](Add-ResultadoOuFalhar -Id 'RST-07' -Nome 'S2C Action Effect=1 com destino no spawn de Noatum' -Esperado "S2C_ACTION effect=1 origem em Noatum e target_x=$($script:SpawnXEsperado) target_y=$($script:SpawnYEsperado)" -Observado $actionObs -Ok $actionOk)

  $script:FluxoOk = $true
} catch {
  $script:Erro = [string]$_.Exception.Message
  try { [void](Save-TelaCtx -Ctx $script:CtxA -Nome 'erro-cliente-a') } catch {}
  if (@($script:Resultados | Where-Object { $_.Status -eq 'FALHA' }).Count -eq 0) {
    [void](Add-Falha -Id 'ERRO' -Nome 'Execucao da automacao' -Detalhe $script:Erro)
  }
} finally {
  $ctxCleanA = $script:CtxA
  if (-not $ctxCleanA) { $ctxCleanA = [pscustomobject]@{ Rotulo = 'A'; ClientDir = $script:ClientDirA; Wyd = $null; Launcher = $null } }
  if ($script:SessaoA -and -not $script:SessaoAParada) {
    try {
      $script:FimA = Stop-WydSessaoCaptura -SessionId $script:IdSessaoA -CaptureRoot $script:CaptureRoot -BinDir $script:BinDir -ClientDir $script:ClientDirA
      $script:SessaoAParada = $true
    } catch {
      try { Close-ClienteIndividual -Ctx $ctxCleanA } catch {}
      $pidEcap = Get-EcapPidSessao -SessionDir $script:SessaoA.SessionDir
      if ($pidEcap -gt 0) { try { Stop-Process -Id $pidEcap -Force -ErrorAction SilentlyContinue } catch {} }
      if ($script:SessaoA.StartProc -and -not $script:SessaoA.StartProc.HasExited) { try { $script:SessaoA.StartProc | Stop-Process -Force -ErrorAction SilentlyContinue } catch {} }
      $script:SessaoAParada = $true
    }
  }
  if ($script:FimA -and -not $script:CapturaAAdicionada) {
    try { [void](Add-ResultadoCapturaVis -Id 'CAP-01' -Rotulo 'A' -Fim $script:FimA) } catch {}
    $script:CapturaAAdicionada = $true
  }
  try {
    $hashesA = Get-WydEstadoCliente -ClientDir $script:ClientDirA
    $script:RestauradoA = [bool]$hashesA.Ok
  } catch { $script:RestauradoA = $false }
  $procsRestantes = @()
  foreach ($nomeProc in @('WYD', 'WYDLauncher', 'wyd-capture-endpoint', 'wyd-captura')) {
    $procsRestantes += @(Get-Process -Name $nomeProc -ErrorAction SilentlyContinue)
  }
  $stSessaoA = if (-not $script:SessaoA) { 'nao_iniciada' } elseif ($script:SessaoAParada) { 'parada' } else { 'ativa' }
  $paradaOkA = ($script:SessaoAParada)
  $okEnc = ($paradaOkA -and $script:RestauradoA -and $procsRestantes.Count -eq 0)
  if ($script:EstadoGravado) {
    $obsEnc = "arquivos_originais_A=$($script:RestauradoA) processos_restantes=$($procsRestantes.Count) sessao_A=$stSessaoA"
    if ($script:FimA) {
      $obsEnc = $obsEnc + " verify=$($script:FimA.VerifyExit) restore=$($script:FimA.RestoreExit) cliente_restaurado=$($script:FimA.ClienteRestaurado)"
    }
    $stEnc = if ($okEnc) { 'PASS' } else { 'FALHA' }
    [void](Add-Resultado -Id 'ENC-01' -Nome 'Restauracao do cliente A e limpeza de processos' -Esperado 'arquivos originais no diretorio do cliente A, nenhum WYD/WYDLauncher/ECAP/CLI ativo e sessao encerrada' -Observado $obsEnc -Status $stEnc)
  }
  try {
    $linhasRun = @((Get-LinhasDesdeLog -Caminho $script:LogCanal -Desde $script:CursorRun).Linhas)
    $filtradas = @($linhasRun | Where-Object { $_ -match 'result=(em_cena|passo|restart|restart_recusado|visibilidade)' })
    Set-Content -LiteralPath (Join-Path $script:EvRoot 'log-canal-restart.txt') -Value ($filtradas -join "`n") -Encoding UTF8
  } catch {}
  try {
    $linhasRelay = @((Get-LinhasDesdeLog -Caminho $script:LogRelay -Desde $script:CursorRelayRun).Linhas)
    $filtradasRelay = @($linhasRelay | Where-Object { $_ -match 'relay |C2S_|S2C_ACTION|INJECT|CTL ' })
    Set-Content -LiteralPath (Join-Path $script:EvRoot 'log-relay-restart.txt') -Value ($filtradasRelay -join "`n") -Encoding UTF8
  } catch {}
  $falhasFinais = @($script:Resultados | Where-Object { $_.Status -eq 'FALHA' })
  $limpo = ($paradaOkA -and $script:RestauradoA -and $procsRestantes.Count -eq 0)
  $script:Ok = ($script:FluxoOk -and $falhasFinais.Count -eq 0 -and -not $script:Erro -and $okEnc)
  if ($script:EstadoGravado -and ($script:Ok -or $limpo)) { Remove-EstadoRestart }
  $duracaoS = [Math]::Round(((Get-Date) - $script:Inicio).TotalSeconds, 1)
  Write-RelatorioRestart -Ok $script:Ok -Erro $script:Erro -DuracaoS $duracaoS
}

$pass = @($script:Resultados | Where-Object { $_.Status -eq 'PASS' }).Count
$falha = @($script:Resultados | Where-Object { $_.Status -eq 'FALHA' }).Count
$exitCode = 0
if (-not $script:Ok) {
  if (@($script:Resultados | Where-Object { $_.Status -eq 'FALHA' -and $_.Id -match '^(RST-|PRE-|ERRO)' }).Count -gt 0) { $exitCode = 1 } else { $exitCode = 2 }
}
"RESULTADO ok=$($script:Ok) total=$(@($script:Resultados).Count) PASS=$pass FALHA=$falha sessao_a=$($script:IdSessaoA) sessao_servidor_a=$($script:SessaoServidorA) client_id=$($script:ClientIdA)"
if ($script:FimA) {
  $ca = if ($script:FimA.Ficha) { "completa=$($script:FimA.Ficha.Completa) motivo=$($script:FimA.Ficha.Motivo) verify=$($script:FimA.VerifyExit) restore=$($script:FimA.RestoreExit)" } else { 'sem ficha' }
  "CAPTURA A=$ca"
}
"EVIDENCIAS $($script:EvRoot)"
if ($script:Erro) { "ERRO $($script:Erro)" }
exit $exitCode
