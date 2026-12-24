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
. (Join-Path (Split-Path -Parent $PSScriptRoot) 'comum\wyd-dois-clientes.ps1')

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
