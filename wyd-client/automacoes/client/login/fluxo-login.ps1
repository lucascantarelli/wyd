# fluxo-login.ps1 - fluxo automatizado de login do cliente WYD 7662.
#
# Executa: sessao de captura -> launcher -> JOGAR -> selecao de servidor
# (grupo WYD, canal 1, Conectar) -> login -> (PIN lido da tela) -> selecao de
# personagem -> encerra a sessao com stop e restaura o cliente.
#
# Uso (via WSL, na raiz do repo):
#   bash wyd-client/automacoes/client/executar.sh login/fluxo-login.ps1
#   bash wyd-client/automacoes/client/executar.sh login/fluxo-login.ps1 -Ate pin
#
# Etapas (-Ate):
#   selecao-servidor : abre o jogo e para na tela de selecao de servidor
#   login            : seleciona servidor/canal, conecta e para na tela de Login
#   pin              : faz login valido e para na tela do PIN (teclado lido)
#   personagens      : digita o PIN, confirma e para na selecao de personagem (padrao)
#
# Credenciais: lidas do .env (WYD_SERVER_LOGIN_USER/PASSWORD/PIN) via WSL.
# Nunca sao impressas. Evidencias (screenshots) ficam fora do repositorio em
# %LOCALAPPDATA%\WYD\automacoes\evidencias\fluxo-login-<data-hora>\.
# Limites reais do cliente: ID trunca em 12 caracteres e Senha trunca em 10.

param(
  [ValidateSet('selecao-servidor', 'login', 'pin', 'personagens')]
  [string]$Ate = 'personagens',
  [string]$SessionId = '',
  [string]$Scenario = 'F-login',
  [string]$CaptureRoot = '',
  [string]$EvidenciasDir = '',
  [string]$Usuario = '',
  [string]$Senha = '',
  [string]$Pin = '',
  [switch]$SemSalvarEvidencias
)

$ErrorActionPreference = 'Stop'
. (Join-Path (Split-Path -Parent $PSScriptRoot) 'comum\wyd-comum.ps1')

$inicio = Get-Date
if (-not $SessionId) { $SessionId = 'auto-login-' + $inicio.ToString('yyyyMMdd-HHmmss') }
if (-not $EvidenciasDir) {
  $EvidenciasDir = Join-Path (Get-WydEvidenciasRoot) ('fluxo-login-' + $inicio.ToString('yyyyMMdd-HHmmss'))
}
if (-not (Test-Path -LiteralPath $EvidenciasDir)) { New-Item -ItemType Directory -Path $EvidenciasDir -Force | Out-Null }

function Salvar-Evidencia {
  param([Parameter(Mandatory = $true)]$Janela, [Parameter(Mandatory = $true)][string]$Nome)
  if ($SemSalvarEvidencias) { return '' }
  $caminho = Join-Path $EvidenciasDir ($Nome + '.png')
  return (Save-WydPrintTela -Caminho $caminho)
}

$resumo = [ordered]@{
  ok                 = $false
  etapa              = ''
  sessao             = $SessionId
  evidencias         = $EvidenciasDir
  teclado_pin_lido   = $false
  login_aceito       = $false
  servidor_aceito    = $false
  servidor_accountsecure = $false
  personagens        = $false
  captura_completa   = $false
  captura_motivo     = ''
  verify_exit        = -1
  restore_exit       = -1
  cliente_restaurado = $false
  arquivos_originais = $false
  processos_limpos   = $false
  erro               = ''
}
$etapaAtual = 'inicio'
$sessao = $null
$linhasAntes = -1

try {
  if ($Ate -ne 'selecao-servidor' -and (-not $Usuario -or -not $Senha)) {
    $cred = Get-WydCredenciais
    if (-not $Usuario) { $Usuario = $cred.Usuario }
    if (-not $Senha) { $Senha = $cred.Senha }
    if (-not $Pin) { $Pin = $cred.Pin }
  }

  $sessao = Start-WydSessaoCaptura -SessionId $SessionId -Scenario $Scenario -CaptureRoot $CaptureRoot
  $etapaAtual = 'launcher'
  $launcher = Start-WydLauncher
  [void](Salvar-Evidencia -Janela $launcher -Nome '01-launcher')

  $etapaAtual = 'jogo'
  $wyd = Open-WydJogo -Launcher $launcher
  $areaWyd = Get-WydAreaCliente -Processo $wyd
  if ($areaWyd.Width -ne 800 -or $areaWyd.Height -ne 600) {
    throw "cliente abriu com area inesperada: $($areaWyd.Width)x$($areaWyd.Height)"
  }
  [void](Salvar-Evidencia -Janela $wyd -Nome '02-selecao-servidor')
  $resumo.etapa = 'selecao-servidor'
  $resumo.ok = ($Ate -eq 'selecao-servidor')

  if ($Ate -ne 'selecao-servidor') {
    $etapaAtual = 'servidor'
    Focus-WydJanela $wyd
    Invoke-WydCliqueCliente -Processo $wyd -X 317 -Y 293
    Start-Sleep -Milliseconds 900
    [void](Salvar-Evidencia -Janela $wyd -Nome '03-grupo-wyd')
    Invoke-WydCliqueCliente -Processo $wyd -X 432 -Y 295
    Start-Sleep -Milliseconds 250
    Invoke-WydCliqueCliente -Processo $wyd -X 327 -Y 482
    Start-Sleep -Milliseconds 2500
    [void](Salvar-Evidencia -Janela $wyd -Nome '04-login')
    $resumo.etapa = 'login'
    $resumo.ok = ($Ate -eq 'login')

    if ($Ate -ne 'login') {
      $etapaAtual = 'login'
      $linhasAntes = @(Get-WydLogServidor).Count
      Focus-WydJanela $wyd
      [void](Invoke-WydMarca -Sessao $sessao -Nome 'credencial-enviada')
      Send-WydLogin -Wyd $wyd -Usuario $Usuario -Senha $Senha
      Start-Sleep -Milliseconds 400
      [void](Salvar-Evidencia -Janela $wyd -Nome '05-login-enviado')

      # Espera o teclado do PIN ou uma recusa do servidor.
      $layout = $null
      $recusa = $false
      $fim = (Get-Date).AddSeconds(7)
      do {
        Start-Sleep -Milliseconds 250
        $linhasNovas = @(Get-WydLogServidor | Select-Object -Skip $linhasAntes)
        if (@($linhasNovas | Where-Object { $_ -match 'result=recusado' }).Count -gt 0) {
          $recusa = $true
          break
        }
        $layout = Read-WydLayoutPin -Janela $wyd -SalvarPng:(-not $SemSalvarEvidencias) -CaminhoPng (Join-Path $EvidenciasDir '05-pin.png')
        if ($layout.Total -eq 10) { $resumo.teclado_pin_lido = $true; break }
      } while ((Get-Date) -lt $fim)

      if ($recusa) {
        Start-Sleep -Milliseconds 500
        $leitura = Read-WydMensagemOverlay -Janela $wyd -EvidenciasDir $EvidenciasDir -Nome 'recusa'
        [void](Salvar-Evidencia -Janela $wyd -Nome '05-recusa')
        throw ('login recusado pelo servidor; mensagem lida na tela: ' + $leitura.Texto)
      }
      if (-not $layout -or $layout.Total -ne 10) {
        [void](Salvar-Evidencia -Janela $wyd -Nome '05-erro-pin-nao-abriu')
        throw "tela do PIN nao apareceu (teclado lido: $($layout.Total) digitos)"
      }
      [void](Invoke-WydMarca -Sessao $sessao -Nome 'handshake_end')
      $resumo.login_aceito = $true
      $resumo.etapa = 'pin'
      $resumo.ok = ($Ate -eq 'pin')

      if ($Ate -eq 'personagens') {
        $resumo.ok = $false
        $etapaAtual = 'pin'
        Send-WydPin -Pin $Pin -Layout $layout
        Invoke-WydCliqueCliente -Processo $wyd -X 313 -Y 381
        Start-Sleep -Milliseconds 500
        [void](Salvar-Evidencia -Janela $wyd -Nome '06-pin-confirmado')

        $fim = (Get-Date).AddSeconds(5)
        $saiuDoPin = $false
        do {
          Start-Sleep -Milliseconds 300
          $layoutDepois = Read-WydLayoutPin -Janela $wyd
          if ($layoutDepois.Total -lt 10) { $saiuDoPin = $true; break }
        } while ((Get-Date) -lt $fim)
        if (-not $saiuDoPin) {
          [void](Salvar-Evidencia -Janela $wyd -Nome '06-erro-pin-nao-saiu')
          throw 'tela do PIN continuou aberta depois de Confirmar'
        }
        Start-Sleep -Milliseconds 900
        [void](Invoke-WydMarca -Sessao $sessao -Nome 'resposta')
        [void](Salvar-Evidencia -Janela $wyd -Nome '07-selecao-personagem')

        $resumo.personagens = $true
        $resumo.etapa = 'personagens'
        $resumo.ok = $true
      }
    }
  }
} catch {
  $resumo.erro = [string]$_.Exception.Message
  try {
    $w = Get-Process -Name 'WYD' -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
    if ($w) { [void](Salvar-Evidencia -Janela $w -Nome ('erro-' + $etapaAtual)) }
  } catch {}
} finally {
  if ($sessao) {
    try {
      $fim = Stop-WydSessaoCaptura -SessionId $sessao.SessionId -CaptureRoot $sessao.CaptureRoot
      $resumo.captura_completa = $fim.Ficha.Completa
      $resumo.captura_motivo = $fim.Ficha.Motivo
      $resumo.verify_exit = $fim.VerifyExit
      $resumo.restore_exit = $fim.RestoreExit
      $resumo.cliente_restaurado = $fim.ClienteRestaurado
      $resumo.arquivos_originais = ($fim.ServerlistOriginal -and $fim.SnOriginal)
      $resumo.processos_limpos = (-not $fim.EcapAtivo -and -not $fim.WydAtivo -and -not (Test-WydProcesso 'WYDLauncher'))
      $resumo['ficha'] = $fim.Ficha
      if ($linhasAntes -ge 0) {
        $novas = @(Get-WydLogServidor | Select-Object -Skip $linhasAntes)
        $resumo.servidor_aceito = (@($novas | Where-Object { $_ -match 'result=aceito' }).Count -gt 0)
        # PIN aceito pelo CPSock atual: event=pin result=ok mode=conferido|cadastrado.
        $resumo.servidor_accountsecure = (@($novas | Where-Object { $_ -match 'event=pin result=ok .*mode=(conferido|cadastrado)' }).Count -gt 0)
        if ($resumo.ok) {
          if (($resumo.etapa -eq 'personagens') -and -not $resumo.servidor_aceito) {
            $resumo.ok = $false
            if (-not $resumo.erro) { $resumo.erro = 'servidor nao registrou result=aceito para o login' }
          } elseif (($resumo.etapa -eq 'personagens') -and -not $resumo.servidor_accountsecure) {
            $resumo.ok = $false
            if (-not $resumo.erro) { $resumo.erro = 'servidor nao registrou event=pin result=ok (PIN aceito)' }
          }
        }
      }
    } catch {
      if (-not $resumo.erro) { $resumo.erro = [string]$_.Exception.Message }
    }
  }
  $fimEm = Get-Date
  $resumo['duracao_s'] = [Math]::Round(($fimEm - $inicio).TotalSeconds, 1)
  try {
    $jsonPath = Join-Path $EvidenciasDir 'resumo.json'
    $resumo | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $jsonPath -Encoding UTF8
  } catch {}
}

# Saida curta (sem credenciais).
"RESULTADO ok=$($resumo.ok) etapa=$($resumo.etapa) teclado_pin_lido=$($resumo.teclado_pin_lido) login_aceito=$($resumo.login_aceito) personagens=$($resumo.personagens)"
"CAPTURA completa=$($resumo.captura_completa) motivo=$($resumo.captura_motivo) verify=$($resumo.verify_exit) restore=$($resumo.restore_exit) cliente_restaurado=$($resumo.cliente_restaurado) arquivos_originais=$($resumo.arquivos_originais) processos_limpos=$($resumo.processos_limpos)"
"EVIDENCIAS $EvidenciasDir"
if ($resumo.erro) { "ERRO $($resumo.erro)" }
if (-not $resumo.ok) { exit 1 }
if (-not $resumo.captura_completa -or $resumo.captura_motivo -ne 'stop' -or $resumo.verify_exit -ne 0 -or $resumo.restore_exit -ne 0 -or -not $resumo.cliente_restaurado -or -not $resumo.arquivos_originais -or -not $resumo.processos_limpos) { exit 2 }
exit 0
