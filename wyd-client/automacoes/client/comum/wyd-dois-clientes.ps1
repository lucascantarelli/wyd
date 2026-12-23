# wyd-dois-clientes.ps1 - helpers compartilhados para validacoes com dois clientes WYD 7662.
# Requer wyd-comum.ps1 carregado antes e as variaveis script:* definidas pelo chamador.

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
    [Parameter(Mandatory = $true)][string]$Listen,
    [string]$Peer = ''
  )
  $peerUsado = if ($Peer) { $Peer } else { $script:Peer }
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
    '--peer', $peerUsado,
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
  $coarse = @('520,260','280,260','400,380','400,140','520,380','280,140','280,380','520,140','650,260','150,260','400,470','400,50')
  $fine = @('440,260','360,260','400,300','400,220','460,300','340,220','340,300','460,220','425,260','375,260','400,285','400,235','440,285','360,235','360,285','440,235')
  $cliques = 0
  $falhas = 0
  $idx = 0
  $ultimoPasso = ''
  $padraoPasso = 'result=passo sessao=' + $SessaoId + ' pos_x=(-?\d+) pos_y=(-?\d+)'
  $fim = (Get-Date).AddSeconds($TimeoutSec)
  while ((Get-Date) -lt $fim) {
    $dx = 0
    if ($xAtual -lt $AlvoXMin) { $dx = $AlvoXMin - $xAtual } elseif ($xAtual -gt $AlvoXMax) { $dx = $xAtual - $AlvoXMax }
    $dy = 0
    if ($yAtual -lt $AlvoYMin) { $dy = $AlvoYMin - $yAtual } elseif ($yAtual -gt $AlvoYMax) { $dy = $yAtual - $AlvoYMax }
    $dist = $dx + $dy
    if ($dist -eq 0) {
      return [pscustomobject]@{ Ok = $true; Motivo = ''; Cliques = $cliques; X = $xAtual; Y = $yAtual; UltimoPasso = $ultimoPasso }
    }
    $lista = if ($dist -le 6) { $fine } else { $coarse }
    if ($idx -ge $lista.Count) { $idx = 0 }
    $partes = ([string]$lista[$idx]) -split ','
    $pontoX = [int]$partes[0].Trim(); $pontoY = [int]$partes[1].Trim()
    $antes = Get-CursorLog -Caminho $LogCanal
    Focus-WydJanela $Ctx.Wyd
    Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X $pontoX -Y $pontoY
    $cliques++
    $rPasso = Wait-LogPadrao -Caminho $LogCanal -Desde $antes -Padrao $padraoPasso -TimeoutSec 2
    if (-not $rPasso.Ok) {
      $idx = ($idx + 1) % $lista.Count
      $falhas++
    } else {
      $ultimoPasso = [string](@($rPasso.Achadas | Select-Object -Last 1)[0])
      if ($ultimoPasso -match 'pos_x=(-?\d+) pos_y=(-?\d+)') {
        $nx = [int]$Matches[1]; $ny = [int]$Matches[2]
        $ndx = 0
        if ($nx -lt $AlvoXMin) { $ndx = $AlvoXMin - $nx } elseif ($nx -gt $AlvoXMax) { $ndx = $nx - $AlvoXMax }
        $ndy = 0
        if ($ny -lt $AlvoYMin) { $ndy = $AlvoYMin - $ny } elseif ($ny -gt $AlvoYMax) { $ndy = $ny - $AlvoYMax }
        $novaDist = $ndx + $ndy
        $xAtual = $nx; $yAtual = $ny
        if ($novaDist -lt $dist) { $falhas = 0 } else { $idx = ($idx + 1) % $lista.Count; $falhas++ }
        if ($novaDist -eq 0) {
          return [pscustomobject]@{ Ok = $true; Motivo = ''; Cliques = $cliques; X = $xAtual; Y = $yAtual; UltimoPasso = $ultimoPasso }
        }
      } else {
        $idx = ($idx + 1) % $lista.Count
        $falhas++
      }
    }
    if ($falhas -ge 16) { break }
    Start-Sleep -Milliseconds 100
  }
  return [pscustomobject]@{ Ok = $false; Motivo = ("nao chegou ao alvo em " + $cliques + " cliques (pos=" + $xAtual + "," + $yAtual + ")"); Cliques = $cliques; X = $xAtual; Y = $yAtual; UltimoPasso = $ultimoPasso }
}

function Test-DialogoPortalVis {
  param([Parameter(Mandatory = $true)]$Ctx)
  try {
    $area = Get-WydAreaCliente -Processo $Ctx.Wyd
    $bmp = New-Object System.Drawing.Bitmap 1, 1
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen(($area.X + 338), ($area.Y + 370), 0, 0, (New-Object System.Drawing.Size(1, 1)))
    $g.Dispose()
    $p = $bmp.GetPixel(0, 0)
    $bmp.Dispose()
    $lum = 0.299 * $p.R + 0.587 * $p.G + 0.114 * $p.B
    return ($lum -gt 180)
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
  if (-not $nav.Ok) {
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
  for ($tentPortal = 1; $tentPortal -le 3 -and -not $linhaTele -and -not $recusado; $tentPortal++) {
    $posAtual = Get-UltimaPosicaoVis -LogCanal $LogCanal -SessaoId $SessaoId
    $noAlvo = $posAtual.Ok -and $posAtual.X -ge $OrigemXMin -and $posAtual.X -le $OrigemXMax -and $posAtual.Y -ge $OrigemYMin -and $posAtual.Y -le $OrigemYMax
    if (Test-DialogoPortalVis -Ctx $Ctx) {
      Focus-WydJanela $Ctx.Wyd
      Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 338 -Y 370
    } elseif ($noAlvo -and $tentPortal -eq 1) {
      $pontosFora = @('520,300','280,300','400,420','400,180')
      foreach ($pt in $pontosFora) {
        $partes = ([string]$pt) -split ','
        $cursorFora = Get-CursorLog -Caminho $LogCanal
        Focus-WydJanela $Ctx.Wyd
        Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X ([int]$partes[0]) -Y ([int]$partes[1])
        $rFora = Wait-LogPadrao -Caminho $LogCanal -Desde $cursorFora -Padrao ('result=passo sessao=' + $SessaoId + ' ') -TimeoutSec 1.5
        if ($rFora.Ok) { break }
      }
      [void](Invoke-NavegarAteVis -Ctx $Ctx -LogCanal $LogCanal -SessaoId $SessaoId -AlvoXMin $OrigemXMin -AlvoXMax $OrigemXMax -AlvoYMin $OrigemYMin -AlvoYMax $OrigemYMax -TimeoutSec 18)
      Start-Sleep -Milliseconds 500
      if (Test-DialogoPortalVis -Ctx $Ctx) {
        Focus-WydJanela $Ctx.Wyd
        Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 338 -Y 370
      }
    } else {
      [void](Invoke-NavegarAteVis -Ctx $Ctx -LogCanal $LogCanal -SessaoId $SessaoId -AlvoXMin $OrigemXMin -AlvoXMax $OrigemXMax -AlvoYMin $OrigemYMin -AlvoYMax $OrigemYMax -TimeoutSec 12)
      Start-Sleep -Milliseconds 500
      if (Test-DialogoPortalVis -Ctx $Ctx) {
        Focus-WydJanela $Ctx.Wyd
        Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 338 -Y 370
      } else {
        Focus-WydJanela $Ctx.Wyd
        Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 338 -Y 370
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
