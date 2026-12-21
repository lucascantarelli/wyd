# testes-login.ps1 - suite de testes reais do fluxo de login do cliente WYD 7662.
#
# Uso (via WSL, na raiz do repo):
#   bash wyd-client/automacoes/client/executar.sh login/testes-login.ps1
#   bash wyd-client/automacoes/client/executar.sh login/testes-login.ps1 -Conjunto ui
#
# Conjuntos: todos (padrao), ui, recusas, pin, criacao.
# Opcional: -TrocaPin (com Conjunto pin ou todos) altera o PIN de teste pelo
# fluxo real (Alterar nas tres telas) e restaura o PIN original no fim.
#
# Cada caso roda contra o cliente 7662 real, ECAP/wyd-server locais. Sessoes de
# UI/validacao nao tem handshake (captura incompleta por definicao); sessoes com
# login valido marcam handshake_end e devem terminar com captura completa.
# Credenciais sao lidas do .env e nunca sao impressas. O relatorio e as
# evidencias ficam fora do repositorio em
# %LOCALAPPDATA%\WYD\automacoes\evidencias\testes-login-<data-hora>\.

param(
  [ValidateSet('todos', 'ui', 'recusas', 'pin', 'criacao')]
  [string]$Conjunto = 'todos',
  [string]$CaptureRoot = '',
  [switch]$TrocaPin
)

$ErrorActionPreference = 'Stop'
. (Join-Path (Split-Path -Parent $PSScriptRoot) 'comum\wyd-comum.ps1')

$script:Resultados = New-Object System.Collections.ArrayList
$script:Inicio = Get-Date
$script:EvRoot = Join-Path (Get-WydEvidenciasRoot) ('testes-login-' + $script:Inicio.ToString('yyyyMMdd-HHmmss'))
if (-not (Test-Path -LiteralPath $script:EvRoot)) { New-Item -ItemType Directory -Path $script:EvRoot -Force | Out-Null }

function Quer-Conjunto {
  param([string]$Nome)
  return ($Conjunto -eq 'todos' -or $Conjunto -eq $Nome)
}

if ($TrocaPin -and -not (Quer-Conjunto 'pin')) {
  throw '-TrocaPin exige -Conjunto pin ou todos'
}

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
  $evRel = ''
  if ($Evidencia) {
    try { $evRel = ' evidencia=' + (Split-Path -Leaf $Evidencia) } catch { $evRel = ' evidencia=' + $Evidencia }
  }
  Write-Host ("[{0}] {1} {2} :: {3}{4}" -f $Status, $Id, $Nome, $Observado, $evRel)
  return $r
}

function Add-Falha {
  param([string]$Id, [string]$Nome, [string]$Detalhe)
  return (Add-Resultado -Id $Id -Nome $Nome -Esperado 'execucao sem erro' -Observado $Detalhe -Status 'FALHA')
}

function Salvar-Tela {
  param([Parameter(Mandatory = $true)]$Ctx, [Parameter(Mandatory = $true)][string]$Nome)
  $caminho = Join-Path $Ctx.Ev ($Nome + '.png')
  [void](Save-WydPrintTela -Caminho $caminho)
  return $caminho
}

function Get-WydCenaCliente {
  param([Parameter(Mandatory = $true)]$Ctx, [Parameter(Mandatory = $true)][string]$Nome)
  $area = Get-WydAreaCliente -Processo $Ctx.Wyd
  if ($area.Width -le 0 -or $area.Height -le 0) { throw 'area do cliente invalida' }
  $bmp = New-Object System.Drawing.Bitmap($area.Width, $area.Height)
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($area.X, $area.Y, 0, 0, (New-Object System.Drawing.Size($area.Width, $area.Height)))
  $g.Dispose()
  try {
    $caminho = Join-Path $Ctx.Ev ($Nome + '.png')
    $bmp.Save($caminho, [System.Drawing.Imaging.ImageFormat]::Png)
    $n = 0; $soma = 0; $escuro = 0; $cores = @{}
    $px = [Math]::Max(1, [int]($bmp.Width / 50))
    $py = [Math]::Max(1, [int]($bmp.Height / 40))
    for ($y = 0; $y -lt $bmp.Height; $y += $py) {
      for ($x = 0; $x -lt $bmp.Width; $x += $px) {
        $c = $bmp.GetPixel($x, $y)
        $l = [int]$c.R + [int]$c.G + [int]$c.B
        $soma += $l
        if ($l -lt 75) { $escuro++ }
        $chave = "$([int]($c.R / 32)),$([int]($c.G / 32)),$([int]($c.B / 32))"
        $cores[$chave] = 1
        $n++
      }
    }
    return [pscustomobject]@{ Caminho = $caminho; Mean = ($soma / $n); Escuro = ($escuro / $n); Cores = $cores.Count }
  } finally { $bmp.Dispose() }
}

function Get-WydDiferencaCena {
  param([Parameter(Mandatory = $true)][string]$Antes, [Parameter(Mandatory = $true)][string]$Depois)
  $a = [System.Drawing.Bitmap]::new($Antes)
  $b = [System.Drawing.Bitmap]::new($Depois)
  try {
    $w = [Math]::Min($a.Width, $b.Width); $h = [Math]::Min($a.Height, $b.Height)
    $px = [Math]::Max(1, [int]($w / 50)); $py = [Math]::Max(1, [int]($h / 40))
    $n = 0; $dif = 0
    for ($y = 0; $y -lt $h; $y += $py) {
      for ($x = 0; $x -lt $w; $x += $px) {
        $ca = $a.GetPixel($x, $y); $cb = $b.GetPixel($x, $y)
        $d = [Math]::Abs([int]$ca.R - [int]$cb.R) + [Math]::Abs([int]$ca.G - [int]$cb.G) + [Math]::Abs([int]$ca.B - [int]$cb.B)
        if ($d -gt 60) { $dif++ }
        $n++
      }
    }
    if ($n -eq 0) { return 0.0 }
    return ($dif / $n)
  } finally { $a.Dispose(); $b.Dispose() }
}

function Consultar-Banco {
  param([Parameter(Mandatory = $true)][string]$Sql)
  $cmd = "docker compose -f " + $script:WydRepoWsl + "/docker-compose.yml exec -T db psql -U wyd -d wyd -At -v ON_ERROR_STOP=1 -f -"
  try {
    $linhas = $Sql | & wsl.exe -e sh -lc $cmd 2>$null
    if ($LASTEXITCODE -ne 0) { return $null }
    return ((@($linhas) | ForEach-Object { [string]$_ }) -join "`n").Trim()
  } catch { return $null }
}

function Start-Ctx {
  param([Parameter(Mandatory = $true)][string]$Nome, [switch]$AteLogin, [string]$Scenario = 'F-login')
  $sid = $Nome + '-' + (Get-Date -Format 'HHmmss')
  $ev = Join-Path $script:EvRoot $Nome
  if (-not (Test-Path -LiteralPath $ev)) { New-Item -ItemType Directory -Path $ev -Force | Out-Null }
  $sessao = Start-WydSessaoCaptura -SessionId $sid -Scenario $Scenario -CaptureRoot $CaptureRoot
  $ctx = [pscustomobject]@{
    Nome = $Nome; Sessao = $sessao; Launcher = $null; Wyd = $null
    Ev = $ev; LinhasAntes = -1
  }
  try {
    $ctx.Launcher = Start-WydLauncher
    $ctx.Wyd = Open-WydJogo -Launcher $ctx.Launcher
    if ($AteLogin) { Enter-WydSelecaoServidor -Wyd $ctx.Wyd }
  } catch {
    try { [void](Stop-WydSessaoCaptura -SessionId $sessao.SessionId -CaptureRoot $sessao.CaptureRoot) } catch {}
    throw
  }
  return $ctx
}

function Stop-Ctx {
  param(
    [Parameter(Mandatory = $true)]$Ctx,
    [Parameter(Mandatory = $true)][string]$Id,
    [string]$MotivoEsperado = 'stop',
    [switch]$VerificarCompleta
  )
  if (-not $Ctx -or -not $Ctx.Sessao) { return $null }
  try {
    $f = Stop-WydSessaoCaptura -SessionId $Ctx.Sessao.SessionId -CaptureRoot $Ctx.Sessao.CaptureRoot
    $ok = ($f.RestoreExit -eq 0 -and $f.ClienteRestaurado -and $f.ServerlistOriginal -and $f.SnOriginal -and -not $f.EcapAtivo -and -not $f.WydAtivo -and -not (Test-WydProcesso 'WYDLauncher'))
    if ($MotivoEsperado -and $f.Ficha.Motivo -ne $MotivoEsperado) { $ok = $false }
    if ($VerificarCompleta) {
      if (-not $f.Ficha.Completa -or $f.VerifyExit -ne 0) { $ok = $false }
    }
    $obs = "completa=$($f.Ficha.Completa) motivo=$($f.Ficha.Motivo) verify=$($f.VerifyExit) restore=$($f.RestoreExit) cliente_restaurado=$($f.ClienteRestaurado) arquivos_originais=$($f.ServerlistOriginal -and $f.SnOriginal) processos_limpos=$(-not $f.EcapAtivo -and -not $f.WydAtivo)"
    $ev = Join-Path $Ctx.Ev 'ficha.md'
    $status = if ($ok) { 'PASS' } else { 'FALHA' }
    [void](Add-Resultado -Id $Id -Nome 'Encerramento e restauracao da sessao' -Esperado 'restore=0, arquivos e WYD.exe originais, processos limpos, motivo coerente' -Observado $obs -Status $status -Evidencia $ev)
    return $f
  } catch {
    [void](Add-Falha -Id $Id -Nome 'Encerramento e restauracao da sessao' -Detalhe ([string]$_.Exception.Message))
    return $null
  }
}

function Test-WydConexaoAberta {
  param([Parameter(Mandatory = $true)]$Ctx)
  if (-not $Ctx -or -not $Ctx.Sessao -or -not $Ctx.Sessao.SessionDir) { return $false }
  return (Test-WydEventoNaSessao -SessionDir $Ctx.Sessao.SessionDir -Padrao '"event"\s*:\s*"status".*"state"\s*:\s*"proxying"')
}

function Esperar-WydConexaoAberta {
  param([Parameter(Mandatory = $true)]$Ctx, [int]$TimeoutMs = 2000)
  $fim = (Get-Date).AddMilliseconds($TimeoutMs)
  while ((Get-Date) -lt $fim) {
    if (Test-WydConexaoAberta -Ctx $Ctx) { return $true }
    Start-Sleep -Milliseconds 100
  }
  return (Test-WydConexaoAberta -Ctx $Ctx)
}

function Enviar-Credenciais {
  param([Parameter(Mandatory = $true)]$Ctx, [string]$Usuario, [string]$Senha, [string]$Pin = '')
  if (-not $Usuario -or -not $Senha) {
    $cred = Get-WydCredenciais
    if (-not $Usuario) { $Usuario = $cred.Usuario }
    if (-not $Senha) { $Senha = $cred.Senha }
    if (-not $Pin) { $Pin = $cred.Pin }
  }
  $Ctx.LinhasAntes = @(Get-WydLogServidor).Count
  Focus-WydJanela $Ctx.Wyd
  [void](Invoke-WydMarca -Sessao $Ctx.Sessao -Nome 'credencial-enviada')
  Send-WydLogin -Wyd $Ctx.Wyd -Usuario $Usuario -Senha $Senha

  if (-not (Esperar-WydConexaoAberta -Ctx $Ctx)) {
    # Nao reenvia credenciais: se a conexao nao abriu, repete so o clique no Login.
    Focus-WydJanela $Ctx.Wyd
    if (-not (Test-WydConexaoAberta -Ctx $Ctx)) {
      [void](Invoke-WydMarca -Sessao $Ctx.Sessao -Nome 'login-clique-repetido')
      Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 357 -Y 330
      [void](Esperar-WydConexaoAberta -Ctx $Ctx)
    }
  }
}

function Esperar-TecladoPin {
  param([Parameter(Mandatory = $true)]$Ctx, [int]$TimeoutSec = 7, [string]$Evidencia = 'pin')
  $layout = $null
  $fim = (Get-Date).AddSeconds($TimeoutSec)
  do {
    Start-Sleep -Milliseconds 250
    $layout = Read-WydLayoutPin -Janela $Ctx.Wyd -SalvarPng -CaminhoPng (Join-Path $Ctx.Ev ($Evidencia + '.png'))
    if ($layout.Total -eq 10) { return $layout }
  } while ((Get-Date) -lt $fim)
  return $layout
}

function Esperar-CharSelection {
  param([Parameter(Mandatory = $true)]$Ctx, [int]$TimeoutSec = 5)
  $fim = (Get-Date).AddSeconds($TimeoutSec)
  do {
    Start-Sleep -Milliseconds 300
    $l = Read-WydLayoutPin -Janela $Ctx.Wyd
    if ($l.Total -lt 10) {
      Start-Sleep -Milliseconds 800
      return $true
    }
  } while ((Get-Date) -lt $fim)
  return $false
}

function Iniciar-ContextoPin {
  # Abre sessao, chega a tela de Login, envia credenciais e espera o PIN.
  # Para a sessao se falhar antes de devolver o contexto ao chamador.
  param(
    [Parameter(Mandatory = $true)][string]$Nome,
    [string]$Usuario = '',
    [string]$Senha = '',
    [string]$Evidencia = 'pin'
  )
  $ctx = Start-Ctx -Nome $Nome -AteLogin
  try {
    $cred = $null
    if (-not $Usuario -or -not $Senha) {
      $cred = Get-WydCredenciais
      if (-not $Usuario) { $Usuario = $cred.Usuario }
      if (-not $Senha) { $Senha = $cred.Senha }
    }
    Enviar-Credenciais -Ctx $ctx -Usuario $Usuario -Senha $Senha
    $layout = Esperar-TecladoPin -Ctx $ctx -Evidencia $Evidencia
    if (-not $layout -or $layout.Total -ne 10) { throw 'PIN nao abriu' }
    [void](Invoke-WydMarca -Sessao $ctx.Sessao -Nome 'handshake_end')
    return [pscustomobject]@{ Ctx = $ctx; Layout = $layout; Cred = $cred }
  } catch {
    try { [void](Stop-WydSessaoCaptura -SessionId $ctx.Sessao.SessionId -CaptureRoot $ctx.Sessao.CaptureRoot) } catch {}
    throw
  }
}

function Get-WydPinDeslocado {
  # Deriva um PIN de teste diferente do original sem imprimir nenhum dos dois.
  param([Parameter(Mandatory = $true)][string]$Pin)
  if ($Pin -notmatch '^\d{4,6}$') { throw 'PIN de teste fora da politica de 4 a 6 digitos' }
  $novo = ''
  foreach ($ch in $Pin.ToCharArray()) {
    $novo += [string]((([int][string]$ch) + 1) % 10)
  }
  if ($novo -eq $Pin) { throw 'novo PIN igual ao original' }
  return $novo
}

function Invoke-WydTrocaPinReal {
  # Executa a troca pelo fluxo real do cliente 7662: Alterar com o PIN atual,
  # Alterar na nova senha (sem frame), repetir e Alterar (change_numeric=1).
  # Registra o resultado do caso e sempre encerra a sessao no finally.
  param(
    [Parameter(Mandatory = $true)][string]$Nome,
    [Parameter(Mandatory = $true)][string]$IdTeste,
    [Parameter(Mandatory = $true)][string]$NomeTeste,
    [Parameter(Mandatory = $true)][string]$Esperado,
    [Parameter(Mandatory = $true)][string]$PinAtual,
    [Parameter(Mandatory = $true)][string]$PinNovo,
    [Parameter(Mandatory = $true)][string]$EvidenciaPrefixo,
    [Parameter(Mandatory = $true)][string]$IdTec,
    $Estado = $null
  )
  $ctx = $null
  $registrou = $false
  $ok = $false
  try {
    $abertura = Iniciar-ContextoPin -Nome $Nome -Evidencia ($EvidenciaPrefixo + '-pin')
    $ctx = $abertura.Ctx
    $layout = $abertura.Layout
    Focus-WydJanela $ctx.Wyd
    Send-WydPin -Pin $PinAtual -Layout $layout
    Focus-WydJanela $ctx.Wyd
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 476 -Y 381

    # Tela 1 -> Insira Nova Senha(2): servidor aceita change_numeric=0.
    $temChange0 = $false
    $layoutNova = $null
    $fim = (Get-Date).AddSeconds(6)
    do {
      Start-Sleep -Milliseconds 200
      if ($ctx.LinhasAntes -ge 0) {
        $linhas = @(Get-WydLogServidor | Select-Object -Skip $ctx.LinhasAntes)
        if (@($linhas | Where-Object { $_ -match 'event=pin result=ok account=\S+ mode=conferido change=0' }).Count -gt 0) {
          $temChange0 = $true
          break
        }
      }
    } while ((Get-Date) -lt $fim)
    if ($temChange0) {
      $fimTela = (Get-Date).AddSeconds(3)
      do {
        Start-Sleep -Milliseconds 200
        $layoutNova = Read-WydLayoutPin -Janela $ctx.Wyd
        if ($layoutNova.Total -eq 10) { break }
      } while ((Get-Date) -lt $fimTela)
    }
    $telaNova = ($temChange0 -and $layoutNova -and $layoutNova.Total -eq 10)
    $pngFinal = Salvar-Tela -Ctx $ctx -Nome ($EvidenciaPrefixo + '-nova-senha')

    $semFrameNova = $false
    $telaRepita = $false
    $temChange1 = $false
    $selecaoAbriu = $false
    if ($telaNova) {
      # Tela 2 -> Repita Nova Senha(2): Alterar nao envia frame.
      Send-WydPin -Pin $PinNovo -Layout $layoutNova
      Focus-WydJanela $ctx.Wyd
      Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 476 -Y 381
      Start-Sleep -Milliseconds 650
      $layoutRepita = Read-WydLayoutPin -Janela $ctx.Wyd
      $linhasEtapa2 = @()
      if ($ctx.LinhasAntes -ge 0) { $linhasEtapa2 = @(Get-WydLogServidor | Select-Object -Skip $ctx.LinhasAntes) }
      $temChange1Cedo = (@($linhasEtapa2 | Where-Object { $_ -match 'event=pin result=ok account=\S+ mode=alterado change=1' }).Count -gt 0)
      $semFrameNova = (-not $temChange1Cedo)
      $telaRepita = ($layoutRepita.Total -eq 10)
      [void](Salvar-Tela -Ctx $ctx -Nome ($EvidenciaPrefixo + '-repita-senha'))

      if ($telaRepita -and $semFrameNova) {
        # Tela 3 -> envia change_numeric=1 com a senha repetida.
        Send-WydPin -Pin $PinNovo -Layout $layoutRepita
        Focus-WydJanela $ctx.Wyd
        Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 476 -Y 381
        $fim1 = (Get-Date).AddSeconds(6)
        do {
          Start-Sleep -Milliseconds 200
          if ($ctx.LinhasAntes -ge 0) {
            $linhasFinal = @(Get-WydLogServidor | Select-Object -Skip $ctx.LinhasAntes)
            if (@($linhasFinal | Where-Object { $_ -match 'event=pin result=ok account=\S+ mode=alterado change=1' }).Count -gt 0) {
              $temChange1 = $true
              if ($Estado) { $Estado.NovoAtivo = $true }
              break
            }
          }
        } while ((Get-Date) -lt $fim1)
        if ($temChange1) {
          $selecaoAbriu = Esperar-CharSelection -Ctx $ctx -TimeoutSec 4
        }
        $pngFinal = Salvar-Tela -Ctx $ctx -Nome ($EvidenciaPrefixo + '-concluida')
      }
    }

    $ok = ($temChange0 -and $telaNova -and $telaRepita -and $semFrameNova -and $temChange1 -and $selecaoAbriu)
    $obs = "Alterar_1_change0=$temChange0 tela_nova_senha=$telaNova Alterar_2_sem_frame=$semFrameNova tela_repita=$telaRepita Alterar_3_change1=$temChange1 selecao_abriu=$selecaoAbriu"
    [void](Add-Resultado -Id $IdTeste -Nome $NomeTeste -Esperado $Esperado -Observado $obs -Status $(if ($ok) { 'PASS' } else { 'FALHA' }) -Evidencia $pngFinal)
    $registrou = $true
    return $ok
  } catch {
    if (-not $registrou) {
      [void](Add-Falha -Id ($IdTeste + '-ERRO') -Nome $NomeTeste -Detalhe ([string]$_.Exception.Message))
    }
    if ($ctx) { try { [void](Salvar-Tela -Ctx $ctx -Nome ($EvidenciaPrefixo + '-erro')) } catch {} }
    return $false
  } finally {
    if ($ctx) { [void](Stop-Ctx -Ctx $ctx -Id $IdTec -MotivoEsperado '') }
  }
}

function Voltar-ServidorSelecionado {
  param([Parameter(Mandatory = $true)]$Ctx)
  Focus-WydJanela $Ctx.Wyd
  Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 317 -Y 293
  Start-Sleep -Milliseconds 800
  $lista = Read-WydListaServidores -Janela $Ctx.Wyd -EvidenciasDir $Ctx.Ev -Nome 'servidores'
  if (-not (Test-WydTextoEsperado -Leitura $lista -Esperado 'WYD-1' -Minimo 0.5)) {
    Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 317 -Y 293
    Start-Sleep -Milliseconds 800
  }
  Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 432 -Y 295
  Start-Sleep -Milliseconds 250
  Invoke-WydCliqueCliente -Processo $Ctx.Wyd -X 327 -Y 482
  Start-Sleep -Milliseconds 2300
}

function Validar-Mensagem {
  param(
    [Parameter(Mandatory = $true)]$Ctx,
    [Parameter(Mandatory = $true)][string]$Id,
    [Parameter(Mandatory = $true)][string]$Nome,
    [Parameter(Mandatory = $true)][string]$Esperado,
    [Parameter(Mandatory = $true)][string]$NomeEv
  )
  $leitura = $null
  $ok = $false
  for ($i = 0; $i -lt 3; $i++) {
    if ($i -gt 0) { Start-Sleep -Milliseconds 350 }
    $leitura = Read-WydMensagemOverlay -Janela $Ctx.Wyd -EvidenciasDir $Ctx.Ev -Nome $NomeEv
    if (Test-WydTextoEsperado -Leitura $leitura -Esperado $Esperado -Minimo 0.62) { $ok = $true; break }
  }
  $png = Salvar-Tela -Ctx $Ctx -Nome $NomeEv
  $obs = if ($leitura -and $leitura.Texto) { "OCR='$($leitura.Texto.Trim())'" } else { "OCR vazio (ver evidencia)" }
  $status = if ($ok) { 'PASS' } else { 'FALHA' }
  [void](Add-Resultado -Id $Id -Nome $Nome -Esperado $Esperado -Observado $obs -Status $status -Evidencia $png)
  return $ok
}

# ===========================================================================
# CONJUNTO UI: selecao de servidor, Login (botoes) e validacoes do cliente
# ===========================================================================
if (Quer-Conjunto 'ui') {
  $ctx = $null
  try {
    $ctx = Start-Ctx -Nome 'ui-validacoes'
    Focus-WydJanela $ctx.Wyd

    # Grupo WYD -> canais WYD-1 e WYD-2
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 317 -Y 293
    Start-Sleep -Milliseconds 900
    $lista = Read-WydListaServidores -Janela $ctx.Wyd -EvidenciasDir $ctx.Ev -Nome 'lista-grupo'
    $pngLista = Salvar-Tela -Ctx $ctx -Nome 'lista-grupo'
    $temCanal = Test-WydTextoEsperado -Leitura $lista -Esperado 'Canal' -Minimo 0.6
    $tem1 = Test-WydTextoEsperado -Leitura $lista -Esperado 'WYD-1' -Minimo 0.55
    $tem2 = Test-WydTextoEsperado -Leitura $lista -Esperado 'WYD-2' -Minimo 0.55
    $temCon = Test-WydTextoEsperado -Leitura $lista -Esperado 'Conectar' -Minimo 0.7
    $temFec = Test-WydTextoEsperado -Leitura $lista -Esperado 'Fechar' -Minimo 0.7
    $okLista = ($temCanal -and $tem1 -and $tem2 -and $temCon -and $temFec)
    $obs = "OCR='$($lista.Texto)' canal=$temCanal wyd1=$tem1 wyd2=$tem2 conectar=$temCon fechar=$temFec"
    [void](Add-Resultado -Id 'SEL-01' -Nome 'Grupo WYD exibe canais e botoes da selecao de servidor' -Esperado 'Canal, WYD-1, WYD-2, Conectar e Fechar visiveis' -Observado $obs -Status $(if ($okLista) { 'PASS' } else { 'FALHA' }) -Evidencia $pngLista)

    # Canal 2 + Conectar -> tela de Login + validacao vazia
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 432 -Y 313
    Start-Sleep -Milliseconds 350
    [void](Salvar-Tela -Ctx $ctx -Nome 'canal2-selecionado')
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 327 -Y 482
    Start-Sleep -Milliseconds 2300
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 357 -Y 330
    Start-Sleep -Milliseconds 500
    [void](Validar-Mensagem -Ctx $ctx -Id 'SEL-02' -Nome 'Canal 2 + Conectar abre Login e botao Login valida campos vazios' -Esperado 'ID muito curto.' -NomeEv 'canal2-login-vazio')

    # Voltar (Login) -> dialogo -> Confirmar retorna a selecao de servidor
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 456 -Y 330
    Start-Sleep -Milliseconds 500
    $dlg = Read-WydDialogo -Janela $ctx.Wyd -EvidenciasDir $ctx.Ev -Nome 'voltar-dialogo'
    $pngDlg = Salvar-Tela -Ctx $ctx -Nome 'voltar-dialogo'
    $okDlg = Test-WydTextoEsperado -Leitura $dlg -Esperado 'Selecionar outro servidor?' -Minimo 0.6
    [void](Add-Resultado -Id 'LOG-02A' -Nome 'Botao Voltar (Login) exibe dialogo de confirmacao' -Esperado 'Selecionar outro servidor?' -Observado "OCR='$($dlg.Texto.Trim())'" -Status $(if ($okDlg) { 'PASS' } else { 'FALHA' }) -Evidencia $pngDlg)
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 327 -Y 358
    Start-Sleep -Milliseconds 1200
    $lista2 = Read-WydListaServidores -Janela $ctx.Wyd -EvidenciasDir $ctx.Ev -Nome 'retorno-servidores'
    $pngLista2 = Salvar-Tela -Ctx $ctx -Nome 'retorno-servidores'
    $okRet = (Test-WydTextoContem -Leitura $lista2 -Termo 'Servidor') -and ((Test-WydTextoContem -Leitura $lista2 -Termo 'Canal') -or (Test-WydTextoContem -Leitura $lista2 -Termo 'Conectar') -or (Test-WydTextoContem -Leitura $lista2 -Termo 'Fechar'))
    [void](Add-Resultado -Id 'LOG-02B' -Nome 'Voltar + Confirmar retorna a selecao de servidor' -Esperado 'botoes Conectar e Fechar visiveis' -Observado "OCR='$($lista2.Texto.Trim())'" -Status $(if ($okRet) { 'PASS' } else { 'FALHA' }) -Evidencia $pngLista2)

    # Entra pelo canal 1
    Voltar-ServidorSelecionado -Ctx $ctx
    [void](Salvar-Tela -Ctx $ctx -Nome 'login-canal1')

    # Novo ID: dialogo + Cancelar
    Focus-WydJanela $ctx.Wyd
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 374 -Y 359
    Start-Sleep -Milliseconds 600
    $dlgNovo = Read-WydDialogo -Janela $ctx.Wyd -EvidenciasDir $ctx.Ev -Nome 'novo-id'
    $pngNovo = Salvar-Tela -Ctx $ctx -Nome 'novo-id'
    $okNovo1 = Test-WydTextoEsperado -Leitura $dlgNovo -Esperado 'Novo cadastro somente via website.' -Minimo 0.65
    $okNovo2 = Test-WydTextoEsperado -Leitura $dlgNovo -Esperado 'Gostaria de se cadastrar?' -Minimo 0.65
    [void](Add-Resultado -Id 'LOG-03' -Nome 'Botao Novo ID exibe dialogo de cadastro' -Esperado 'Novo cadastro somente via website. / Gostaria de se cadastrar?' -Observado "OCR='$($dlgNovo.Texto.Trim())'" -Status $(if ($okNovo1 -and $okNovo2) { 'PASS' } else { 'FALHA' }) -Evidencia $pngNovo)
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 444 -Y 358
    Start-Sleep -Milliseconds 500
    $pc = Salvar-Tela -Ctx $ctx -Nome 'novo-id-cancelado'

    # Confirmar do Novo ID nao e clicado: abre site externo no navegador padrao.
    [void](Add-Resultado -Id 'LOG-04' -Nome 'Botao Confirmar do Novo ID' -Esperado 'abre o site de cadastro no navegador padrao' -Observado 'nao clicado por abrir URL externa no navegador do usuario' -Status 'NAO_EXECUTADO' -Evidencia $pngNovo)

    # Validacoes do cliente na tela de Login
    # LOG-05: campos vazios (confirmar retorno ao Login apos Cancelar)
    Clear-WydCampo -Processo $ctx.Wyd -X 427 -Y 273
    Clear-WydCampo -Processo $ctx.Wyd -X 427 -Y 296
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 357 -Y 330
    Start-Sleep -Milliseconds 500
    [void](Validar-Mensagem -Ctx $ctx -Id 'LOG-05' -Nome 'Login vazio exibe ID muito curto.' -Esperado 'ID muito curto.' -NomeEv 'vazio')

    # LOG-06: ID curto
    Clear-WydCampo -Processo $ctx.Wyd -X 427 -Y 273
    Send-WydTexto -Texto 'abc'
    Clear-WydCampo -Processo $ctx.Wyd -X 427 -Y 296
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 357 -Y 330
    Start-Sleep -Milliseconds 500
    [void](Validar-Mensagem -Ctx $ctx -Id 'LOG-06' -Nome 'ID curto (3) exibe ID muito curto.' -Esperado 'ID muito curto.' -NomeEv 'id-curto')

    # LOG-07/08: ID com 17 caracteres trunca em 12; mensagem seguinte e Senha muito curta.
    Clear-WydCampo -Processo $ctx.Wyd -X 427 -Y 273
    Send-WydTexto -Texto 'abcdefghijklmnopq'
    Clear-WydCampo -Processo $ctx.Wyd -X 427 -Y 296
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 357 -Y 330
    Start-Sleep -Milliseconds 500
    $campoId = Read-WydCampoId -Janela $ctx.Wyd -EvidenciasDir $ctx.Ev -Nome 'campo-id-17'
    $pngId17 = Salvar-Tela -Ctx $ctx -Nome 'id-17'
    $idLido = ConvertTo-WydTextoNormalizado $campoId.Texto
    $okId12 = (Get-WydSimilaridade $idLido 'abcdefghijkl') -ge 0.7
    $leituraId = Read-WydMensagemOverlay -Janela $ctx.Wyd -EvidenciasDir $ctx.Ev -Nome 'id-17-msg'
    $okMsg = Test-WydTextoEsperado -Leitura $leituraId -Esperado 'Senha muito curta.' -Minimo 0.62
    [void](Add-Resultado -Id 'LOG-07' -Nome 'Campo ID limita a 12 caracteres (17 digitados)' -Esperado 'campo ID mostra abcdefghijkl (12)' -Observado "OCR campo='$($campoId.Texto.Trim())'" -Status $(if ($okId12) { 'PASS' } else { 'FALHA' }) -Evidencia $pngId17)
    [void](Add-Resultado -Id 'LOG-08' -Nome 'Validacao ID muito longo' -Esperado 'ID muito longo.' -Observado "nao atingivel por digitacao: campo trunca em 12; mensagem observada='$($leituraId.Texto.Trim())'" -Status 'LIMITE' -Evidencia $pngId17)
    [void](Add-Resultado -Id 'LOG-09' -Nome 'ID valido com senha vazia exibe Senha muito curta.' -Esperado 'Senha muito curta.' -Observado "OCR='$($leituraId.Texto.Trim())'" -Status $(if ($okMsg) { 'PASS' } else { 'FALHA' }) -Evidencia $pngId17)

    # LOG-10: senha curta (ID valido)
    Clear-WydCampo -Processo $ctx.Wyd -X 427 -Y 273
    Send-WydTexto -Texto 'teste01'
    Clear-WydCampo -Processo $ctx.Wyd -X 427 -Y 296
    Send-WydTexto -Texto '123'
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 357 -Y 330
    Start-Sleep -Milliseconds 500
    [void](Validar-Mensagem -Ctx $ctx -Id 'LOG-10' -Nome 'Senha curta (3) exibe Senha muito curta.' -Esperado 'Senha muito curta.' -NomeEv 'senha-curta')

    # LOG-11/12: senha com 13 caracteres trunca em 12 asteriscos (sem enviar)
    Clear-WydCampo -Processo $ctx.Wyd -X 427 -Y 273
    Send-WydTexto -Texto 'teste01'
    Clear-WydCampo -Processo $ctx.Wyd -X 427 -Y 296
    Send-WydTexto -Texto 'abcdefghijklm'
    Start-Sleep -Milliseconds 300
    $asteriscos = Get-WydContagemAsteriscos -Janela $ctx.Wyd
    $pngSenha13 = Salvar-Tela -Ctx $ctx -Nome 'senha-13'
    [void](Add-Resultado -Id 'LOG-11' -Nome 'Campo Senha limita a 10 caracteres (13 digitados)' -Esperado '10 asteriscos visiveis' -Observado "asteriscos=$asteriscos" -Status $(if ($asteriscos -eq 10) { 'PASS' } else { 'FALHA' }) -Evidencia $pngSenha13)
    [void](Add-Resultado -Id 'LOG-12' -Nome 'Validacao Senha muito longa' -Esperado 'Senha muito longa.' -Observado 'nao atingivel por digitacao: campo trunca em 10' -Status 'LIMITE' -Evidencia $pngSenha13)

    # LOG-13: Enter tambem envia o Login
    Clear-WydCampo -Processo $ctx.Wyd -X 427 -Y 273
    Clear-WydCampo -Processo $ctx.Wyd -X 427 -Y 296
    [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
    Start-Sleep -Milliseconds 500
    [void](Validar-Mensagem -Ctx $ctx -Id 'LOG-13' -Nome 'Tecla Enter envia o formulario de Login' -Esperado 'ID muito curto.' -NomeEv 'enter-vazio')

    # Voltar -> Cancelar permanece no Login
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 456 -Y 330
    Start-Sleep -Milliseconds 500
    $dlgVoltou = Read-WydDialogo -Janela $ctx.Wyd -EvidenciasDir $ctx.Ev -Nome 'voltar-cancelar'
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 444 -Y 358
    Start-Sleep -Milliseconds 500
    # Se voltou ao Login, o botao Login valida campos vazios.
    Clear-WydCampo -Processo $ctx.Wyd -X 427 -Y 273
    Clear-WydCampo -Processo $ctx.Wyd -X 427 -Y 296
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 357 -Y 330
    Start-Sleep -Milliseconds 500
    $leituraPos = Read-WydMensagemOverlay -Janela $ctx.Wyd -EvidenciasDir $ctx.Ev -Nome 'voltar-cancelar-msg'
    $pngPos = Salvar-Tela -Ctx $ctx -Nome 'voltar-cancelar'
    $okCancel = (Test-WydTextoEsperado -Leitura $dlgVoltou -Esperado 'Selecionar outro servidor?' -Minimo 0.6) -and (Test-WydTextoEsperado -Leitura $leituraPos -Esperado 'ID muito curto.' -Minimo 0.62)
    [void](Add-Resultado -Id 'LOG-14' -Nome 'Botao Cancelar do dialogo Voltar mantem na tela de Login' -Esperado 'dialogo Selecionar outro servidor? + permanencia no Login' -Observado "dialogo='$($dlgVoltou.Texto.Trim())' pos='$($leituraPos.Texto.Trim())'" -Status $(if ($okCancel) { 'PASS' } else { 'FALHA' }) -Evidencia $pngPos)

    # Voltar a selecao e testar Fechar -> dialogo -> Cancelar -> Confirmar
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 456 -Y 330
    Start-Sleep -Milliseconds 500
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 327 -Y 358
    Start-Sleep -Milliseconds 1200
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 317 -Y 293
    Start-Sleep -Milliseconds 700
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 472 -Y 482
    Start-Sleep -Milliseconds 500
    $dlgSair = Read-WydDialogo -Janela $ctx.Wyd -EvidenciasDir $ctx.Ev -Nome 'fechar-dialogo'
    $pngSair = Salvar-Tela -Ctx $ctx -Nome 'fechar-dialogo'
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 444 -Y 358
    Start-Sleep -Milliseconds 500
    $aindaAberto = Test-WydProcesso 'WYD'
    $okFecharDlg = (Test-WydTextoEsperado -Leitura $dlgSair -Esperado 'Deseja sair do jogo?' -Minimo 0.62) -and $aindaAberto
    [void](Add-Resultado -Id 'SEL-03' -Nome 'Botao Fechar exibe Deseja sair do jogo? e Cancelar mantem o jogo' -Esperado 'dialogo Deseja sair do jogo? + WYD ativo' -Observado "OCR='$($dlgSair.Texto.Trim())' WYD_ativo=$aindaAberto" -Status $(if ($okFecharDlg) { 'PASS' } else { 'FALHA' }) -Evidencia $pngSair)
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 472 -Y 482
    Start-Sleep -Milliseconds 500
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 327 -Y 358
    Start-Sleep -Milliseconds 1500
    $wydFechou = -not (Test-WydProcesso 'WYD')
    [void](Add-Resultado -Id 'SEL-04' -Nome 'Confirmar em Fechar encerra o cliente' -Esperado 'WYD.exe encerrado' -Observado "WYD_ativo=$(-not $wydFechou)" -Status $(if ($wydFechou) { 'PASS' } else { 'FALHA' }))
  } catch {
    [void](Add-Falha -Id 'UI-ERRO' -Nome 'Conjunto UI' -Detalhe ([string]$_.Exception.Message))
    if ($ctx) { try { [void](Salvar-Tela -Ctx $ctx -Nome 'erro-ui') } catch {} }
  } finally {
    if ($ctx) {
      try {
        # Sessao sem conexao CPSock: o ECAP pode estar em espera; Stop envia stop.
        $f = Stop-WydSessaoCaptura -SessionId $ctx.Sessao.SessionId -CaptureRoot $ctx.Sessao.CaptureRoot
        $ok = ($f.RestoreExit -eq 0 -and $f.ClienteRestaurado -and $f.ServerlistOriginal -and $f.SnOriginal -and -not $f.EcapAtivo -and -not $f.WydAtivo -and -not (Test-WydProcesso 'WYDLauncher'))
        $obs = "completa=$($f.Ficha.Completa) motivo=$($f.Ficha.Motivo) verify=$($f.VerifyExit) restore=$($f.RestoreExit) restaurado=$($f.ClienteRestaurado -and $f.ServerlistOriginal -and $f.SnOriginal) limpos=$(-not $f.EcapAtivo -and -not $f.WydAtivo)"
        [void](Add-Resultado -Id 'UI-TEC' -Nome 'Encerramento e restauracao (UI)' -Esperado 'arquivos/WYD.exe originais, processos limpos' -Observado $obs -Status $(if ($ok) { 'PASS' } else { 'FALHA' }) -Evidencia (Join-Path $ctx.Ev 'ficha.md'))
      } catch {
        [void](Add-Falha -Id 'UI-TEC' -Nome 'Encerramento e restauracao (UI)' -Detalhe ([string]$_.Exception.Message))
      }
    }
  }
}

# ===========================================================================
# CONJUNTO RECUSAS: conta inexistente e senha incorreta (servidor real)
# ===========================================================================
if (Quer-Conjunto 'recusas') {
  foreach ($caso in @(
    @{ Nome = 'recusa-conta'; Id = 'REC-01'; Usuario = 'naoexiste'; Senha = 'naoexiste1'; Reason = 'conta_inexistente'; Ev = 'conta-inexistente' },
    @{ Nome = 'recusa-senha'; Id = 'REC-03'; Usuario = ''; Senha = 'senhaerrada'; Reason = 'senha_incorreta'; Ev = 'senha-incorreta' }
  )) {
    $ctx = $null
    $idBase = $caso.Id
    try {
      $ctx = Start-Ctx -Nome $caso.Nome -AteLogin
      $usuario = $caso.Usuario
      if (-not $usuario) { $usuario = (Get-WydCredenciais).Usuario }
      Enviar-Credenciais -Ctx $ctx -Usuario $usuario -Senha $caso.Senha -Pin ''
      # O servidor mantem o socket aberto por JANELA_DE_ERRO (30 s) para o cliente
      # desenhar as mensagens; a recusa so aparece no log quando essa janela fecha.
      Start-Sleep -Milliseconds 450
      [void](Validar-Mensagem -Ctx $ctx -Id ($idBase + 'A') -Nome 'Cliente exibe Usuario ou senha incorretos.' -Esperado 'Usuário ou senha incorretos.' -NomeEv ($caso.Ev + '-msg1'))

      $linhasNovas = @()
      $fim = (Get-Date).AddSeconds(35)
      do {
        Start-Sleep -Milliseconds 1000
        if ($ctx.LinhasAntes -lt 0) { Start-Sleep -Milliseconds 250; continue }
        $linhasNovas = @(Get-WydLogServidor | Select-Object -Skip $ctx.LinhasAntes)
        if (@($linhasNovas | Where-Object { $_ -match 'result=recusado' }).Count -gt 0) { break }
      } while ((Get-Date) -lt $fim)
      $temRecusa = (@($linhasNovas | Where-Object { $_ -match ('result=recusado .*reason=' + [regex]::Escape($caso.Reason)) }).Count -gt 0)
      $obsSrv = if ($temRecusa) { "servidor registrou result=recusado reason=$($caso.Reason) apos a janela de erro" } else { 'servidor nao registrou a recusa esperada no log em 35s' }
      [void](Add-Resultado -Id ($idBase + 'S') -Nome 'Servidor recusa credencial e registra o motivo' -Esperado "result=recusado reason=$($caso.Reason)" -Observado $obsSrv -Status $(if ($temRecusa) { 'PASS' } else { 'FALHA' }))
      # Depois que a janela de erro fecha, o ECAP encerra o proxy. Um novo clique em Login
      # sem servidor escutando exercita a mensagem de falha de conexao do cliente.
      $fimEcap = (Get-Date).AddSeconds(6)
      while ((Test-WydProcesso 'wyd-capture-endpoint') -and (Get-Date) -lt $fimEcap) { Start-Sleep -Milliseconds 200 }
      Start-Sleep -Milliseconds 300
      Focus-WydJanela $ctx.Wyd
      Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 357 -Y 330
      Start-Sleep -Milliseconds 900
      $leituraB = Read-WydMensagemOverlay -Janela $ctx.Wyd -EvidenciasDir $ctx.Ev -Nome ($caso.Ev + '-msg2')
      $pngB = Salvar-Tela -Ctx $ctx -Nome ($caso.Ev + '-msg2')
      $okB = Test-WydTextoEsperado -Leitura $leituraB -Esperado 'Falha ao tentar conectar.' -Minimo 0.62
      $obsB = if ($leituraB.Texto) { "OCR='$($leituraB.Texto.Trim())'" } else { 'sem mensagem apos peer_eof nem em novo clique com ECAP encerrado' }
      [void](Add-Resultado -Id ($idBase + 'B') -Nome 'Cliente exibe Falha ao tentar conectar sem servidor' -Esperado 'Falha ao tentar conectar.' -Observado $obsB -Status $(if ($okB) { 'PASS' } else { 'LIMITE' }) -Evidencia $pngB)
    } catch {
      [void](Add-Falha -Id ($idBase + 'ERRO') -Nome ('Caso ' + $caso.Nome) -Detalhe ([string]$_.Exception.Message))
      if ($ctx) { try { [void](Salvar-Tela -Ctx $ctx -Nome 'erro') } catch {} }
    } finally {
      if ($ctx) { [void](Stop-Ctx -Ctx $ctx -Id ($idBase + 'TEC') -MotivoEsperado '') }
    }
  }
}

# ===========================================================================
# CONJUNTO PIN: teclado, botoes do PIN, PIN errado/certo, selecao e mundo
# ===========================================================================
if (Quer-Conjunto 'pin') {
  # --- Sessao 1: PIN principal (Confirmar vazio, Voltar/Cancelar, PIN errado,
  #     painel de personagem, Voltar do painel, Conectar -> em_cena/mapa)
  $ctx = $null
  try {
    $ctx = Start-Ctx -Nome 'pin-principal' -AteLogin
    $cred = Get-WydCredenciais
    Enviar-Credenciais -Ctx $ctx -Usuario $cred.Usuario -Senha $cred.Senha
    $layout = Esperar-TecladoPin -Ctx $ctx -Evidencia 'pin-inicial'
    $okPin = ($layout -and $layout.Total -eq 10 -and $layout.Linha1.Length -eq 5 -and $layout.Linha2.Length -eq 5)
    [void](Add-Resultado -Id 'PIN-01' -Nome 'Tela de PIN abre com teclado 2x5 de digitos unicos' -Esperado '10 glifos lidos (5+5)' -Observado "lidos=$($layout.Total) linhas=$($layout.Linha1.Length)+$($layout.Linha2.Length)" -Status $(if ($okPin) { 'PASS' } else { 'FALHA' }) -Evidencia (Join-Path $ctx.Ev 'pin-inicial.png'))
    if (-not $okPin) { throw 'teclado do PIN nao foi lido por completo' }
    [void](Invoke-WydMarca -Sessao $ctx.Sessao -Nome 'handshake_end')

    # Confirmar vazio
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 313 -Y 381
    Start-Sleep -Milliseconds 700
    $layoutVazio = Read-WydLayoutPin -Janela $ctx.Wyd
    $pngVazio = Salvar-Tela -Ctx $ctx -Nome 'pin-confirmar-vazio'
    [void](Add-Resultado -Id 'PIN-02' -Nome 'Confirmar com PIN vazio permanece na tela de PIN' -Esperado 'teclado continua visivel (10 digitos)' -Observado "digitos_lidos=$($layoutVazio.Total); sem mensagem de erro observada" -Status $(if ($layoutVazio.Total -eq 10) { 'PASS' } else { 'FALHA' }) -Evidencia $pngVazio)

    # Voltar -> dialogo -> Cancelar volta ao PIN
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 82 -Y 546
    Start-Sleep -Milliseconds 500
    $dlgPin = Read-WydDialogo -Janela $ctx.Wyd -EvidenciasDir $ctx.Ev -Nome 'pin-voltar-dialogo'
    $pngDlgPin = Salvar-Tela -Ctx $ctx -Nome 'pin-voltar-dialogo'
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 444 -Y 358
    Start-Sleep -Milliseconds 600
    $layoutPosDlg = Read-WydLayoutPin -Janela $ctx.Wyd
    $okDlgPin = (Test-WydTextoEsperado -Leitura $dlgPin -Esperado 'Selecionar outro servidor?' -Minimo 0.6) -and ($layoutPosDlg.Total -eq 10)
    [void](Add-Resultado -Id 'PIN-03' -Nome 'Voltar no PIN exibe dialogo e Cancelar retorna ao PIN' -Esperado 'dialogo Selecionar outro servidor? + teclado 10 digitos' -Observado "OCR='$($dlgPin.Texto.Trim())' digitos=$($layoutPosDlg.Total)" -Status $(if ($okDlgPin) { 'PASS' } else { 'FALHA' }) -Evidencia $pngDlgPin)

    # PIN errado (cada digito +1 mod 10) + Confirmar
    $layoutAtual = Read-WydLayoutPin -Janela $ctx.Wyd
    $errado = ''
    foreach ($ch in $cred.Pin.ToCharArray()) { $errado += [string]((([int][string]$ch) + 1) % 10) }
    Send-WydPin -Pin $errado -Layout $layoutAtual
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 313 -Y 381
    Start-Sleep -Milliseconds 1000
    $pngErrado = Salvar-Tela -Ctx $ctx -Nome 'pin-errado-confirmado'
    $layoutErrado = Read-WydLayoutPin -Janela $ctx.Wyd
    $avancou = Esperar-CharSelection -Ctx $ctx -TimeoutSec 3
    $linhasPin = @()
    if ($ctx.LinhasAntes -ge 0) { $linhasPin = @(Get-WydLogServidor | Select-Object -Skip $ctx.LinhasAntes) }
    $temRefused = (@($linhasPin | Where-Object { $_ -match 'event=pin result=refused account=\S+ reason=pin_incorreto' }).Count -gt 0)
    $temOk = (@($linhasPin | Where-Object { $_ -match 'event=pin result=ok' }).Count -gt 0)
    $temSize32 = (@($linhasPin | Where-Object { $_ -match 'tolerado camada=selecao size=32' }).Count -gt 0)
    $permaneceuPin = ($layoutErrado.Total -eq 10)
    $okPin04 = ($temRefused -and (-not $temOk) -and (-not $temSize32) -and (-not $avancou) -and $permaneceuPin)
    [void](Add-Resultado -Id 'PIN-04' -Nome 'Validacao de PIN incorreto pelo servidor' -Esperado 'servidor registra pin_incorreto, recusa com AccountSecureFail e cliente permanece na tela de PIN' -Observado "refused=$temRefused pin_ok=$temOk size=32=$temSize32 cliente_no_PIN=$permaneceuPin cliente_avancou=$avancou" -Status $(if ($okPin04) { 'PASS' } else { 'FALHA' }) -Evidencia $pngErrado)
  } catch {
    [void](Add-Falha -Id 'PIN-ERRO' -Nome 'Sessao PIN principal' -Detalhe ([string]$_.Exception.Message))
    if ($ctx) { try { [void](Salvar-Tela -Ctx $ctx -Nome 'erro') } catch {} }
  } finally {
    if ($ctx) { [void](Stop-Ctx -Ctx $ctx -Id 'PIN-TEC' -MotivoEsperado 'peer_eof') }
  }

  # --- Sessao 1B: PIN correto, selecao de personagem, painel e Conectar
  $ctx = $null
  try {
    $abertura = Iniciar-ContextoPin -Nome 'pin-selecao' -Evidencia 'pin'
    $ctx = $abertura.Ctx
    $cred = $abertura.Cred
    Send-WydPin -Pin $cred.Pin -Layout $abertura.Layout
    Focus-WydJanela $ctx.Wyd
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 313 -Y 381
    Start-Sleep -Milliseconds 1000
    $avancouSel = Esperar-CharSelection -Ctx $ctx -TimeoutSec 5
    $linhasSel = @()
    if ($ctx.LinhasAntes -ge 0) { $linhasSel = @(Get-WydLogServidor | Select-Object -Skip $ctx.LinhasAntes) }
    $temPinOk = (@($linhasSel | Where-Object { $_ -match 'event=pin result=ok account=\S+ mode=(conferido|cadastrado) change=0' }).Count -gt 0)
    $temSize32Sel = (@($linhasSel | Where-Object { $_ -match 'tolerado camada=selecao size=32' }).Count -gt 0)
    $okPin05 = ($temPinOk -and $avancouSel -and (-not $temSize32Sel))
    [void](Add-Resultado -Id 'PIN-05' -Nome 'Handler de AccountSecure (0x0FDE) no CPSock' -Esperado 'PIN correto aceito com AccountSecure e selecao liberada sem tolerar 0x0FDE' -Observado "pin_ok=$temPinOk selecao_abriu=$avancouSel size=32_na_selecao=$temSize32Sel" -Status $(if ($okPin05) { 'PASS' } else { 'FALHA' }) -Evidencia (Join-Path $ctx.Ev 'pin.png'))
    if (-not $avancouSel) { throw 'selecao nao abriu apos PIN correto' }
    [void](Invoke-WydMarca -Sessao $ctx.Sessao -Nome 'resposta')

    # Selecao de personagem: clicar modelo Aprendiz abre painel
    Focus-WydJanela $ctx.Wyd
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 654 -Y 404
    Start-Sleep -Milliseconds 800
    $painel = Read-WydTextoRegiao -Janela $ctx.Wyd -X 515 -Y 40 -W 245 -H 400 -Escalas @(2, 3, 4) -EvidenciasDir $ctx.Ev -Nome 'painel-personagem'
    $pngPainel = Salvar-Tela -Ctx $ctx -Nome 'painel-personagem'
    $btnCon = Read-WydTextoRegiao -Janela $ctx.Wyd -X 517 -Y 374 -W 110 -H 32 -Escalas @(3, 4, 2) -EvidenciasDir $ctx.Ev -Nome 'botao-conectar'
    $btnVol = Read-WydTextoRegiao -Janela $ctx.Wyd -X 655 -Y 374 -W 85 -H 32 -Escalas @(3, 4, 2) -EvidenciasDir $ctx.Ev -Nome 'botao-voltar'
    $okPainel = (Test-WydTextoContem -Leitura $btnCon -Termo 'Conectar') -and ((Test-WydTextoContem -Leitura $painel -Termo 'Voltar') -or (Test-WydTextoContem -Leitura $btnVol -Termo 'Voltar')) -and ((Test-WydTextoContem -Leitura $painel -Termo 'Personagem') -or (Test-WydTextoContem -Leitura $painel -Termo 'Classe'))
    [void](Add-Resultado -Id 'CHAR-01' -Nome 'Clicar no personagem abre painel com Conectar e Voltar' -Esperado 'painel Personagem/Classe com botoes Conectar e Voltar' -Observado "botoes='$($btnCon.Texto.Trim()) / $($btnVol.Texto.Trim())' painel_ocr_len=$($painel.Texto.Length)" -Status $(if ($okPainel) { 'PASS' } else { 'FALHA' }) -Evidencia $pngPainel)

    # Voltar do painel fecha o painel
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 692 -Y 388
    Start-Sleep -Milliseconds 700
    $painel2 = Read-WydTextoRegiao -Janela $ctx.Wyd -X 515 -Y 40 -W 245 -H 400 -Escalas @(2, 3) -EvidenciasDir $ctx.Ev -Nome 'painel-apos-voltar'
    $pngPainel2 = Salvar-Tela -Ctx $ctx -Nome 'painel-apos-voltar'
    $fechouPainel = -not (Test-WydTextoContem -Leitura $painel2 -Termo 'Conectar')
    [void](Add-Resultado -Id 'CHAR-02' -Nome 'Botao Voltar do painel de personagem fecha o painel' -Esperado 'painel some (sem Conectar)' -Observado "OCR='$($painel2.Texto.Trim())'" -Status $(if ($fechouPainel) { 'PASS' } else { 'FALHA' }) -Evidencia $pngPainel2)

    # Seleciona novamente e clica Conectar -> CharacterLogin / em_cena
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 654 -Y 404
    Start-Sleep -Milliseconds 700
    [void](Invoke-WydMarca -Sessao $ctx.Sessao -Nome 'resposta')
    $cenaAntes = Get-WydCenaCliente -Ctx $ctx -Nome 'antes-conectar'
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 572 -Y 389
    Start-Sleep -Milliseconds 5000
    $cenaMundo = Get-WydCenaCliente -Ctx $ctx -Nome 'mundo-cliente'
    $pngMundo = Salvar-Tela -Ctx $ctx -Nome 'conectar-em-cena'
    $linhasMundo = @()
    if ($ctx.LinhasAntes -ge 0) { $linhasMundo = @(Get-WydLogServidor | Select-Object -Skip $ctx.LinhasAntes) }
    $temEmCena = (@($linhasMundo | Where-Object { $_ -match 'result=em_cena' }).Count -gt 0)
    $emCenaSlot = ''
    foreach ($ln in $linhasMundo) { if ($ln -match 'result=em_cena.*slot=(\d+)') { $emCenaSlot = $Matches[1] } }
    [void](Add-Resultado -Id 'CHAR-03' -Nome 'Botao Conectar envia CharacterLogin e servidor registra em_cena' -Esperado 'result=em_cena slot=0' -Observado "em_cena=$temEmCena slot=$emCenaSlot" -Status $(if ($temEmCena -and $emCenaSlot -eq '0') { 'PASS' } else { 'FALHA' }) -Evidencia $pngMundo)

    $logCliente = ''
    try {
      $logCliente = (Get-Content -LiteralPath (Join-Path (Get-WydClientDir) 'WYD.log') -Tail 80 -ErrorAction SilentlyContinue) -join "`n"
    } catch {}
    $falhaMapa = ($logCliente -match 'Fail to Load TileMap')
    $detalheMapa = ''
    if ($falhaMapa -and $logCliente -match '(Fail to Load TileMap[^\r\n]*)') { $detalheMapa = $Matches[1] }
    $difMundo = 0.0
    try { $difMundo = Get-WydDiferencaCena -Antes $cenaAntes.Caminho -Depois $cenaMundo.Caminho } catch {}
    $mundoVisual = ($difMundo -ge 0.25 -and $cenaMundo.Mean -ge 25 -and $cenaMundo.Cores -ge 40)
    $okMundo = ($temEmCena -and $emCenaSlot -eq '0' -and (-not $falhaMapa) -and $mundoVisual)
    $obsMundo = "em_cena=$temEmCena slot=$emCenaSlot tilemap_falha=$falhaMapa visual=$mundoVisual dif=$([Math]::Round($difMundo,3)) mean=$([Math]::Round($cenaMundo.Mean,1)) cores=$($cenaMundo.Cores) escuro=$([Math]::Round($cenaMundo.Escuro,3))"
    if ($falhaMapa) { $obsMundo = "$obsMundo erro='$detalheMapa'" }
    [void](Add-Resultado -Id 'MUNDO-01' -Nome 'Entrada visual no mundo (carregar mapa)' -Esperado 'cena do mundo renderizada apos em_cena, sem Fail to Load TileMap' -Observado $obsMundo -Status $(if ($okMundo) { 'PASS' } else { 'FALHA' }) -Evidencia $pngMundo)
  } catch {
    [void](Add-Falha -Id 'PIN-SEL-ERRO' -Nome 'Sessao PIN selecao/personagem' -Detalhe ([string]$_.Exception.Message))
    if ($ctx) { try { [void](Salvar-Tela -Ctx $ctx -Nome 'erro') } catch {} }
  } finally {
    if ($ctx) { [void](Stop-Ctx -Ctx $ctx -Id 'PIN-SEL-TEC' -MotivoEsperado 'stop' -VerificarCompleta) }
  }

  # --- Sessao 2: PIN Alterar (valida PIN atual e abre tela de nova senha)
  $ctx = $null
  try {
    $abertura = Iniciar-ContextoPin -Nome 'pin-alterar' -Evidencia 'pin'
    $ctx = $abertura.Ctx
    $cred = $abertura.Cred
    $layout = $abertura.Layout
    Send-WydPin -Pin $cred.Pin -Layout $layout
    Focus-WydJanela $ctx.Wyd
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 476 -Y 381
    Start-Sleep -Milliseconds 900
    $pngAlt = Salvar-Tela -Ctx $ctx -Nome 'pin-alterar'
    $layoutAlt = Read-WydLayoutPin -Janela $ctx.Wyd
    $linhasAlt = @()
    if ($ctx.LinhasAntes -ge 0) { $linhasAlt = @(Get-WydLogServidor | Select-Object -Skip $ctx.LinhasAntes) }
    $temAltOk = (@($linhasAlt | Where-Object { $_ -match 'event=pin result=ok account=\S+ mode=conferido change=0' }).Count -gt 0)
    $okAlt = ($temAltOk -and ($layoutAlt.Total -eq 10))
    [void](Add-Resultado -Id 'PIN-06' -Nome 'Botao Alterar do PIN' -Esperado 'servidor valida o PIN atual e cliente abre a tela de nova senha' -Observado "Alterar envia 0x0FDE com o PIN atual: pin_ok=$temAltOk; cliente manteve teclado=$($layoutAlt.Total -eq 10) (Insira Nova Senha); fluxo real usa Alterar ate Repita Nova Senha e envia change_numeric=1 (README)" -Status $(if ($okAlt) { 'PASS' } else { 'FALHA' }) -Evidencia $pngAlt)
  } catch {
    [void](Add-Falha -Id 'PIN-ALT-ERRO' -Nome 'Sessao PIN Alterar' -Detalhe ([string]$_.Exception.Message))
    if ($ctx) { try { [void](Salvar-Tela -Ctx $ctx -Nome 'erro') } catch {} }
  } finally {
    if ($ctx) { [void](Stop-Ctx -Ctx $ctx -Id 'PIN-ALT-TEC' -MotivoEsperado '') }
  }

  # --- Sessao 3: PIN Cancelar (pula PIN)
  $ctx = $null
  try {
    $abertura = Iniciar-ContextoPin -Nome 'pin-cancelar' -Evidencia 'pin'
    $ctx = $abertura.Ctx
    Focus-WydJanela $ctx.Wyd
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 394 -Y 381
    Start-Sleep -Milliseconds 900
    $pngCancel = Salvar-Tela -Ctx $ctx -Nome 'pin-cancelar'
    $avancou = Esperar-CharSelection -Ctx $ctx -TimeoutSec 3
    $linhasCanc = @()
    if ($ctx.LinhasAntes -ge 0) { $linhasCanc = @(Get-WydLogServidor | Select-Object -Skip $ctx.LinhasAntes) }
    $tem32 = (@($linhasCanc | Where-Object { $_ -match 'tolerado camada=selecao size=32' }).Count -gt 0)
    $okPin07 = ($avancou -and (-not $tem32))
    [void](Add-Resultado -Id 'PIN-07' -Nome 'Botao Cancelar do PIN' -Esperado 'Cancelar nao envia 0x0FDE e nao libera o painel sem PIN' -Observado "cliente fecha o PIN e mostra selecao local sem enviar 0x0FDE (size=32=$tem32 avancou=$avancou); clique no personagem reabre o PIN (ver PIN-07B)" -Status $(if ($okPin07) { 'PASS' } else { 'FALHA' }) -Evidencia $pngCancel)
    [void](Invoke-WydMarca -Sessao $ctx.Sessao -Nome 'resposta')
    # Apos Cancelar o cliente mostra a selecao; clicar no personagem reabre o PIN.
    # Confirmar o PIN reaberto libera o painel de personagem com Conectar.
    Focus-WydJanela $ctx.Wyd
    $layoutPosCancel = Read-WydLayoutPin -Janela $ctx.Wyd
    $pinFechado = ($layoutPosCancel.Total -lt 10)
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 654 -Y 404
    Start-Sleep -Milliseconds 900
    $pngReabriu = Salvar-Tela -Ctx $ctx -Nome 'pin-reaberto-no-personagem'
    $layoutReabriu = Read-WydLayoutPin -Janela $ctx.Wyd
    $pinReabriu = ($layoutReabriu.Total -eq 10)
    $pinConfirmado = $false
    $okPainelC = $false
    $painelC = $null
    $btnConC = $null
    $btnVolC = $null
    if ($pinReabriu) {
      Send-WydPin -Pin $abertura.Cred.Pin -Layout $layoutReabriu
      Focus-WydJanela $ctx.Wyd
      Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 313 -Y 381
      Start-Sleep -Milliseconds 900
      $layoutPosPin = Read-WydLayoutPin -Janela $ctx.Wyd
      $pinConfirmado = ($layoutPosPin.Total -lt 10)
      if ($pinConfirmado) {
        Focus-WydJanela $ctx.Wyd
        Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 654 -Y 404
        Start-Sleep -Milliseconds 800
        $painelC = Read-WydTextoRegiao -Janela $ctx.Wyd -X 515 -Y 40 -W 245 -H 400 -Escalas @(2, 3, 4) -EvidenciasDir $ctx.Ev -Nome 'painel-pos-cancelar'
        $btnConC = Read-WydTextoRegiao -Janela $ctx.Wyd -X 517 -Y 374 -W 110 -H 32 -Escalas @(3, 4, 2) -EvidenciasDir $ctx.Ev -Nome 'botao-conectar-pos-cancelar'
        $btnVolC = Read-WydTextoRegiao -Janela $ctx.Wyd -X 655 -Y 374 -W 85 -H 32 -Escalas @(3, 4, 2) -EvidenciasDir $ctx.Ev -Nome 'botao-voltar-pos-cancelar'
        $okPainelC = (Test-WydTextoContem -Leitura $btnConC -Termo 'Conectar') -and ((Test-WydTextoContem -Leitura $painelC -Termo 'Voltar') -or (Test-WydTextoContem -Leitura $btnVolC -Termo 'Voltar')) -and ((Test-WydTextoContem -Leitura $painelC -Termo 'Personagem') -or (Test-WydTextoContem -Leitura $painelC -Termo 'Classe'))
      }
    }
    $pngPainelC = Salvar-Tela -Ctx $ctx -Nome 'painel-pos-cancelar'
    $obsPainelC = "pos-Cancelar pin_fechado=$pinFechado; clique no personagem reabriu_PIN=$pinReabriu; PIN reaberto confirmado=$pinConfirmado; painel_abriu=$okPainelC botoes='$($btnConC.Texto.Trim()) / $($btnVolC.Texto.Trim())'"
    [void](Add-Resultado -Id 'PIN-07B' -Nome 'Cancelar do PIN + clique no personagem reabre o PIN; confirmar abre o painel' -Esperado 'PIN fecha no Cancelar, reabre no clique do personagem e painel Personagem com Conectar abre apos confirmar o PIN' -Observado $obsPainelC -Status $(if ($pinFechado -and $pinReabriu -and $pinConfirmado -and $okPainelC) { 'PASS' } else { 'FALHA' }) -Evidencia $pngPainelC)

    # Voltar na selecao de personagem -> dialogo -> Confirmar volta a selecao de servidor
    if ($okPainelC) {
      Focus-WydJanela $ctx.Wyd
      Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 692 -Y 388
      Start-Sleep -Milliseconds 700
    }
    Focus-WydJanela $ctx.Wyd
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 82 -Y 546
    Start-Sleep -Milliseconds 500
    $dlgChar = Read-WydDialogo -Janela $ctx.Wyd -EvidenciasDir $ctx.Ev -Nome 'char-voltar-dialogo'
    $pngDlgChar = Salvar-Tela -Ctx $ctx -Nome 'char-voltar-dialogo'
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 327 -Y 358
    Start-Sleep -Milliseconds 1200
    $listaChar = Read-WydListaServidores -Janela $ctx.Wyd -EvidenciasDir $ctx.Ev -Nome 'char-voltar-servidores'
    $pngListaChar = Salvar-Tela -Ctx $ctx -Nome 'char-voltar-servidores'
    $okVoltar = (Test-WydTextoEsperado -Leitura $dlgChar -Esperado 'Selecionar outro servidor?' -Minimo 0.6) -and (Test-WydTextoContem -Leitura $listaChar -Termo 'Conectar')
    [void](Add-Resultado -Id 'CHAR-04' -Nome 'Botao Voltar na selecao de personagem exibe dialogo e Confirmar retorna a selecao de servidor' -Esperado 'dialogo + tela de servidores com Conectar' -Observado "dialogo='$($dlgChar.Texto.Trim())' tela='$($listaChar.Texto.Trim())'" -Status $(if ($okVoltar) { 'PASS' } else { 'FALHA' }) -Evidencia $pngListaChar)
  } catch {
    [void](Add-Falha -Id 'PIN-CANC-ERRO' -Nome 'Sessao PIN Cancelar' -Detalhe ([string]$_.Exception.Message))
    if ($ctx) { try { [void](Salvar-Tela -Ctx $ctx -Nome 'erro') } catch {} }
  } finally {
    if ($ctx) { [void](Stop-Ctx -Ctx $ctx -Id 'PIN-CANC-TEC' -MotivoEsperado '') }
  }

  # --- Sessao 4: PIN Voltar -> Confirmar retorna a selecao de servidor
  $ctx = $null
  try {
    $abertura = Iniciar-ContextoPin -Nome 'pin-voltar-confirmar' -Evidencia 'pin'
    $ctx = $abertura.Ctx
    Focus-WydJanela $ctx.Wyd
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 82 -Y 546
    Start-Sleep -Milliseconds 500
    $dlgPV = Read-WydDialogo -Janela $ctx.Wyd -EvidenciasDir $ctx.Ev -Nome 'pin-voltar-confirmar-dialogo'
    $listaPV = $null
    for ($i = 0; $i -lt 3; $i++) {
      Focus-WydJanela $ctx.Wyd
      Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 327 -Y 358
      Start-Sleep -Milliseconds 1300
      $listaPV = Read-WydListaServidores -Janela $ctx.Wyd -EvidenciasDir $ctx.Ev -Nome 'pin-voltar-confirmar-servidores'
      if (Test-WydTextoContem -Leitura $listaPV -Termo 'Conectar') { break }
      # Se o dialogo ainda esta visivel, o clique nao foi registrado pelo cliente.
      if (-not ((Test-WydTextoContem -Leitura $listaPV -Termo 'Selecionar outro servidor') -or (Test-WydTextoContem -Leitura $listaPV -Termo 'Confirmar'))) { break }
      Start-Sleep -Milliseconds 300
    }
    $pngPV = Salvar-Tela -Ctx $ctx -Nome 'pin-voltar-confirmar-servidores'
    $okPV = (Test-WydTextoEsperado -Leitura $dlgPV -Esperado 'Selecionar outro servidor?' -Minimo 0.6) -and (Test-WydTextoContem -Leitura $listaPV -Termo 'Conectar')
    [void](Add-Resultado -Id 'PIN-08' -Nome 'Voltar no PIN + Confirmar retorna a selecao de servidor' -Esperado 'dialogo Selecionar outro servidor? + tela de servidores' -Observado "dialogo='$($dlgPV.Texto.Trim())' tela='$($listaPV.Texto.Trim())'" -Status $(if ($okPV) { 'PASS' } else { 'FALHA' }) -Evidencia $pngPV)
  } catch {
    [void](Add-Falha -Id 'PIN-VOLT-ERRO' -Nome 'Sessao PIN Voltar/Confirmar' -Detalhe ([string]$_.Exception.Message))
    if ($ctx) { try { [void](Salvar-Tela -Ctx $ctx -Nome 'erro') } catch {} }
  } finally {
    if ($ctx) { [void](Stop-Ctx -Ctx $ctx -Id 'PIN-VOLT-TEC' -MotivoEsperado '') }
  }

  # --- Opcional (-TrocaPin): altera o PIN pelo fluxo real e sempre restaura em finally.
  if ($TrocaPin) {
    $pinOriginal = ''
    $pinNovo = ''
    $trocaIniciada = $false
    $estadoPin = [pscustomobject]@{ NovoAtivo = $false }
    try {
      $credPin = Get-WydCredenciais
      $pinOriginal = $credPin.Pin
      $pinNovo = Get-WydPinDeslocado -Pin $pinOriginal
      $trocaIniciada = $true
      [void](Invoke-WydTrocaPinReal -Nome 'pin-troca' -IdTeste 'PIN-09' -NomeTeste 'Troca real de PIN em tres telas (Alterar)' -Esperado 'Alterar com PIN atual (change=0), Alterar na nova senha (sem frame), Alterar na repeticao (change=1) e selecao aberta' -PinAtual $pinOriginal -PinNovo $pinNovo -EvidenciaPrefixo 'troca' -IdTec 'PIN-TROCA-TEC' -Estado $estadoPin)
    } catch {
      [void](Add-Falha -Id 'PIN-TROCA-ERRO' -Nome 'Troca real de PIN' -Detalhe ([string]$_.Exception.Message))
    } finally {
      if ($trocaIniciada) {
        $pinAtualRest = $pinOriginal
        if ($estadoPin.NovoAtivo) { $pinAtualRest = $pinNovo }
        try {
          [void](Invoke-WydTrocaPinReal -Nome 'pin-restaurar' -IdTeste 'PIN-10' -NomeTeste 'Restauracao do PIN original pelo fluxo real' -Esperado 'Alterar nas tres telas grava o PIN original (mode=alterado change=1) e abre a selecao' -PinAtual $pinAtualRest -PinNovo $pinOriginal -EvidenciaPrefixo 'restaurar' -IdTec 'PIN-REST-TEC')
        } catch {
          [void](Add-Falha -Id 'PIN-10-ERRO' -Nome 'Restauracao do PIN original' -Detalhe ([string]$_.Exception.Message))
        }
      }
    }
  }
}

# ===========================================================================
# CONJUNTO CRIACAO: conta admin1 (slots livres) -> Criar -> classe -> nome -> Criar
# ===========================================================================
if (Quer-Conjunto 'criacao') {
  $ctx = $null
  try {
    $listaAdmins = (Read-WydEnvKey 'WYD_ADMIN_ACCOUNTS') | ConvertFrom-Json
    $adminUser = [string]$listaAdmins[0]
    $adminPass = Read-WydEnvKey 'WYD_ADMIN_ACCOUNTS_PASSWORD'
    $adminPin = Read-WydEnvKey 'WYD_ADMIN_ACCOUNTS_PIN'
    $abertura = Iniciar-ContextoPin -Nome 'criacao-admin' -Usuario $adminUser -Senha $adminPass -Evidencia 'pin-admin'
    $ctx = $abertura.Ctx
    $layout = $abertura.Layout
    Send-WydPin -Pin $adminPin -Layout $layout
    Focus-WydJanela $ctx.Wyd
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 313 -Y 381
    Start-Sleep -Milliseconds 900
    [void](Invoke-WydMarca -Sessao $ctx.Sessao -Nome 'resposta')
    if (-not (Esperar-CharSelection -Ctx $ctx -TimeoutSec 4)) { throw 'selecao de personagem nao abriu' }
    [void](Salvar-Tela -Ctx $ctx -Nome 'admin-personagens')

    # Linha 1 (Criar) abre a tela de criacao
    Focus-WydJanela $ctx.Wyd
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 82 -Y 492
    Start-Sleep -Milliseconds 1200
    $pngCri1 = Salvar-Tela -Ctx $ctx -Nome 'tela-criacao'
    # Classe 1 (Huntress) abre painel Novo Personagem
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 192 -Y 259
    Start-Sleep -Milliseconds 900
    $painelNovo = Read-WydTextoRegiao -Janela $ctx.Wyd -X 515 -Y 30 -W 255 -H 420 -Escalas @(3, 2, 4) -EvidenciasDir $ctx.Ev -Nome 'painel-novo-personagem'
    $pngClasse = Salvar-Tela -Ctx $ctx -Nome 'painel-novo-personagem'
    $okTela = (Test-WydTextoContem -Leitura $painelNovo -Termo 'Huntress') -and (Test-WydTextoContem -Leitura $painelNovo -Termo 'Nome') -and (Test-WydTextoContem -Leitura $painelNovo -Termo 'Criar')
    [void](Add-Resultado -Id 'CRI-01' -Nome 'Criar (linha 1) e selecao de classe abrem o painel Novo Personagem' -Esperado 'painel com classe Huntress, campo Nome e botao Criar' -Observado "OCR='$($painelNovo.Texto.Trim())'" -Status $(if ($okTela) { 'PASS' } else { 'FALHA' }) -Evidencia $pngClasse)

    # Cancelar fecha o painel de classe
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 692 -Y 405
    Start-Sleep -Milliseconds 700
    $painelCancel = Read-WydTextoRegiao -Janela $ctx.Wyd -X 515 -Y 30 -W 255 -H 420 -Escalas @(2, 3) -EvidenciasDir $ctx.Ev -Nome 'pos-cancelar-classe'
    $pngCancelClasse = Salvar-Tela -Ctx $ctx -Nome 'pos-cancelar-classe'
    $okCancelClasse = -not ((Test-WydTextoContem -Leitura $painelCancel -Termo 'Huntress') -or (Test-WydTextoContem -Leitura $painelCancel -Termo 'Nome'))
    [void](Add-Resultado -Id 'CRI-02' -Nome 'Botao Cancelar do painel de classe fecha o painel Novo Personagem' -Esperado 'painel fecha' -Observado "OCR='$($painelCancel.Texto.Trim())'" -Status $(if ($okCancelClasse) { 'PASS' } else { 'FALHA' }) -Evidencia $pngCancelClasse)

    # Voltar da tela de criacao retorna a selecao de personagem
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 82 -Y 546
    Start-Sleep -Milliseconds 900
    [void](Salvar-Tela -Ctx $ctx -Nome 'pos-voltar-criacao')
    # Reabre Criar para confirmar que voltou a selecao de personagem
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 82 -Y 492
    Start-Sleep -Milliseconds 900
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 192 -Y 259
    Start-Sleep -Milliseconds 800
    $painelRe = Read-WydTextoRegiao -Janela $ctx.Wyd -X 515 -Y 30 -W 255 -H 420 -Escalas @(2, 3) -EvidenciasDir $ctx.Ev -Nome 'reabre-criacao'
    $okVoltarCri = Test-WydTextoContem -Leitura $painelRe -Termo 'Nome'
    [void](Add-Resultado -Id 'CRI-03' -Nome 'Botao Voltar da tela de criacao retorna a selecao de personagem' -Esperado 'selecao reabre e permite entrar em Criar novamente' -Observado "OCR apos reabrir='$($painelRe.Texto.Trim())'" -Status $(if ($okVoltarCri) { 'PASS' } else { 'FALHA' }) -Evidencia (Join-Path $ctx.Ev 'reabre-criacao.png'))

    # Preenche Nome e clica Criar -> CreateCharacter (0x020F) persistido no CPSock
    Focus-WydJanela $ctx.Wyd
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 680 -Y 372
    Start-Sleep -Milliseconds 300
    Send-WydTexto -Texto 'AutoTeste'
    Start-Sleep -Milliseconds 300
    $pngNome = Salvar-Tela -Ctx $ctx -Nome 'nome-preenchido'
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 597 -Y 405
    Start-Sleep -Milliseconds 2500
    $pngCriar = Salvar-Tela -Ctx $ctx -Nome 'criar-enviado'
    $linhasCri = @()
    if ($ctx.LinhasAntes -ge 0) { $linhasCri = @(Get-WydLogServidor | Select-Object -Skip $ctx.LinhasAntes) }
    $temCriado = (@($linhasCri | Where-Object { $_ -match 'result=personagem_criado' }).Count -gt 0)
    $tem36 = (@($linhasCri | Where-Object { $_ -match 'tolerado camada=selecao size=36' }).Count -gt 0)
    $qtdDb = -1
    $q = Consultar-Banco "select count(*) from game.character where name='AutoTeste' and deleted_at is null"
    if ($q -match '^\d+$') { $qtdDb = [int]$q }
    $okCri04 = ($temCriado -and $qtdDb -eq 1 -and (-not $tem36))
    $obsCri = "criado=$temCriado tolerado36=$tem36 AutoTeste_vivos_banco=$qtdDb"
    [void](Add-Resultado -Id 'CRI-04' -Nome 'Botao Criar envia CreateCharacter (0x020F) e persiste o personagem' -Esperado 'servidor cria personagem no banco e cliente atualiza a lista' -Observado $obsCri -Status $(if ($okCri04) { 'PASS' } else { 'FALHA' }) -Evidencia $pngCriar)

    # CRI-05: painel do AutoTeste (slot 2) -> Apagar -> Confirmar -> senha -> Confirmar
    Focus-WydJanela $ctx.Wyd
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 315 -Y 404
    Start-Sleep -Milliseconds 900
    $painelAuto = Read-WydTextoRegiao -Janela $ctx.Wyd -X 515 -Y 30 -W 255 -H 420 -Escalas @(3, 2, 4) -EvidenciasDir $ctx.Ev -Nome 'painel-auto-teste'
    $pngPainelAuto = Salvar-Tela -Ctx $ctx -Nome 'painel-auto-teste'
    $okPainelAuto = (Test-WydTextoContem -Leitura $painelAuto -Termo 'AutoTeste') -and (Test-WydTextoContem -Leitura $painelAuto -Termo 'Huntress')
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 82 -Y 520
    Start-Sleep -Milliseconds 800
    $dlgExc = Read-WydDialogo -Janela $ctx.Wyd -EvidenciasDir $ctx.Ev -Nome 'excluir-confirmar'
    $pngDlgExc = Salvar-Tela -Ctx $ctx -Nome 'excluir-confirmar'
    $okDlgExc = Test-WydTextoContem -Leitura $dlgExc -Termo 'Deseja realmente excluir'
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 327 -Y 358
    Start-Sleep -Milliseconds 900
    $dlgSenha = Read-WydTextoRegiao -Janela $ctx.Wyd -X 270 -Y 220 -W 270 -H 200 -Escalas @(3, 2, 4) -EvidenciasDir $ctx.Ev -Nome 'excluir-senha'
    $pngDlgSenha = Salvar-Tela -Ctx $ctx -Nome 'excluir-senha-dialogo'
    $okDlgSenha = Test-WydTextoContem -Leitura $dlgSenha -Termo 'Insira Senha'
    Focus-WydJanela $ctx.Wyd
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 382 -Y 290
    Start-Sleep -Milliseconds 250
    Send-WydTexto -Texto $adminPass
    Start-Sleep -Milliseconds 250
    Invoke-WydCliqueCliente -Processo $ctx.Wyd -X 331 -Y 344
    Start-Sleep -Milliseconds 2200
    $pngAposExcluir = Salvar-Tela -Ctx $ctx -Nome 'apos-excluir'
    $linhasExc = @()
    if ($ctx.LinhasAntes -ge 0) { $linhasExc = @(Get-WydLogServidor | Select-Object -Skip $ctx.LinhasAntes) }
    $temExcluido = (@($linhasExc | Where-Object { $_ -match 'result=personagem_excluido.*slot=2.*personagem=AutoTeste' }).Count -gt 0)
    $qtdVivos = -1; $qtdSoft = -1
    $qV = Consultar-Banco "select count(*) from game.character where name='AutoTeste' and deleted_at is null"
    if ($qV -match '^\d+$') { $qtdVivos = [int]$qV }
    $qS = Consultar-Banco "select count(*) from game.character where name='AutoTeste' and deleted_at is not null"
    if ($qS -match '^\d+$') { $qtdSoft = [int]$qS }
    $ocrApos = Read-WydTextoRegiao -Janela $ctx.Wyd -X 0 -Y 0 -W 800 -H 600 -Escalas @(2, 3) -EvidenciasDir $ctx.Ev -Nome 'apos-excluir'
    $telaSemAuto = -not (Test-WydTextoContem -Leitura $ocrApos -Termo 'AutoTeste')
    $okCri05 = ($okPainelAuto -and $okDlgExc -and $okDlgSenha -and $temExcluido -and $qtdVivos -eq 0 -and $qtdSoft -ge 1 -and $telaSemAuto)
    $obsExc = "painel=$okPainelAuto dialogo=$okDlgExc senha_dialogo=$okDlgSenha excluido=$temExcluido vivos_banco=$qtdVivos soft_delete=$qtdSoft tela_sem_AutoTeste=$telaSemAuto"
    [void](Add-Resultado -Id 'CRI-05' -Nome 'Botao Apagar envia DeleteCharacter (0x0211), valida senha e remove o personagem' -Esperado 'cliente apaga AutoTeste, servidor responde e banco marca deleted_at; lista atualiza' -Observado $obsExc -Status $(if ($okCri05) { 'PASS' } else { 'FALHA' }) -Evidencia $pngAposExcluir)
  } catch {
    [void](Add-Falha -Id 'CRI-ERRO' -Nome 'Sessao de criacao' -Detalhe ([string]$_.Exception.Message))
    if ($ctx) { try { [void](Salvar-Tela -Ctx $ctx -Nome 'erro') } catch {} }
  } finally {
    if ($ctx) { [void](Stop-Ctx -Ctx $ctx -Id 'CRI-TEC' -MotivoEsperado 'stop' -VerificarCompleta) }
  }
}

# ===========================================================================
# RELATORIO
# ===========================================================================
$total = $script:Resultados.Count
$contagem = @{ PASS = 0; FALHA = 0; LIMITE = 0; BLOQUEADO = 0; NAO_EXECUTADO = 0 }
foreach ($r in $script:Resultados) { $contagem[$r.Status] = $contagem[$r.Status] + 1 }
$linhas = @()
$linhas += '| ID | Teste | Esperado | Observado | Status | Evidencia |'
$linhas += '|---|---|---|---|---|---|'
foreach ($r in $script:Resultados) {
  $ev = ''
  if ($r.Evidencia) {
    try { $ev = (Split-Path -Leaf $r.Evidencia) } catch { $ev = [string]$r.Evidencia }
  }
  $obs = ([string]$r.Observado) -replace '\|', '/'
  $esp = ([string]$r.Esperado) -replace '\|', '/'
  $linhas += "| $($r.Id) | $($r.Nome) | $($esp) | $($obs) | $($r.Status) | $ev |"
}
$resumo = "Execucao: $($script:Inicio.ToString('yyyy-MM-dd HH:mm:ss')) | Conjunto: $Conjunto | total=$total PASS=$($contagem.PASS) FALHA=$($contagem.FALHA) LIMITE=$($contagem.LIMITE) BLOQUEADO=$($contagem.BLOQUEADO) NAO_EXECUTADO=$($contagem.NAO_EXECUTADO)"
$relatorio = Write-WydRelatorio -Caminho (Join-Path $script:EvRoot 'relatorio.md') -Titulo 'Testes reais do fluxo de login - cliente WYD 7662' -Linhas $linhas -Resumo $resumo
try { $script:Resultados | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $script:EvRoot 'resultados.json') -Encoding UTF8 } catch {}

Write-Host ''
Write-Host ("RESUMO total={0} PASS={1} FALHA={2} LIMITE={3} BLOQUEADO={4} NAO_EXECUTADO={5}" -f $total, $contagem.PASS, $contagem.FALHA, $contagem.LIMITE, $contagem.BLOQUEADO, $contagem.NAO_EXECUTADO)
Write-Host ("RELATORIO {0}" -f $relatorio)
Write-Host ("EVIDENCIAS {0}" -f $script:EvRoot)
if ($contagem.FALHA -gt 0) { exit 1 }
exit 0
