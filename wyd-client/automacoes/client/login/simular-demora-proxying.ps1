# simular-demora-proxying.ps1 - checagem focada do retry de Enviar-Credenciais.
#
# Carrega do proprio testes-login.ps1 a funcao real Enviar-Credenciais e as
# funcoes de espera de status/proxying. Simula uma sessao ECAP com atraso
# controlado no evento {"event":"status","state":"proxying"}: o mark usa o
# Invoke-WydMarca e o wyd-captura.exe mark reais contra um canal de controle
# local simulado; login, foco e clique sao stubs que registram as chamadas.
#
# Uso (via WSL, na raiz do repo):
#   bash wyd-client/automacoes/client/executar.sh login/simular-demora-proxying.ps1
#
# Opcional: -AtrasoMs (padrao 3000) para o cenario com retry e
# -AtrasoControleMs (padrao 300) para o cenario sem retry.

param(
  [int]$AtrasoMs = 3000,
  [int]$AtrasoControleMs = 300,
  [string]$EvidenciasDir = ''
)

$ErrorActionPreference = 'Stop'

$inicio = Get-Date
if (-not $EvidenciasDir) {
  $EvidenciasDir = Join-Path (Join-Path $env:LOCALAPPDATA 'WYD\automacoes\evidencias') ('retry-login-sim-' + $inicio.ToString('yyyyMMdd-HHmmss'))
}
if (-not (Test-Path -LiteralPath $EvidenciasDir)) {
  New-Item -ItemType Directory -Path $EvidenciasDir -Force | Out-Null
}

$comum = Join-Path (Split-Path -Parent $PSScriptRoot) 'comum\wyd-comum.ps1'
$testes = Join-Path $PSScriptRoot 'testes-login.ps1'
if (-not (Test-Path -LiteralPath $comum)) { throw "arquivo ausente: $comum" }
if (-not (Test-Path -LiteralPath $testes)) { throw "arquivo ausente: $testes" }

function Get-DefinicaoAst {
  param(
    [Parameter(Mandatory = $true)]$Ast,
    [Parameter(Mandatory = $true)][string]$Nome,
    [Parameter(Mandatory = $true)][string]$Arquivo
  )
  $defs = @($Ast.FindAll({ param($n) $n -is [System.Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq $Nome }, $true))
  if ($defs.Count -ne 1) { throw "funcao $Nome esperada 1 vez em $Arquivo, encontrada $($defs.Count)" }
  return $defs[0]
}

function Importar-FuncaoReal {
  param(
    [Parameter(Mandatory = $true)]$Def,
    [string]$NomeDestino = ''
  )
  if (-not $NomeDestino) { $NomeDestino = $Def.Name }
  $texto = $Def.Body.Extent.Text.Trim()
  if ($texto.Length -lt 2 -or $texto[0] -ne '{' -or $texto[$texto.Length - 1] -ne '}') {
    throw "corpo inesperado para $($Def.Name)"
  }
  $sb = [ScriptBlock]::Create($texto.Substring(1, $texto.Length - 2))
  Set-Item -Path ('function:global:' + $NomeDestino) -Value $sb -Force
}

$tokens = $null; $erros = $null
$astComum = [System.Management.Automation.Language.Parser]::ParseFile($comum, [ref]$tokens, [ref]$erros)
if ($erros -and $erros.Count -gt 0) { throw "erro de sintaxe em $comum" }
$tokens = $null; $erros = $null
$astTestes = [System.Management.Automation.Language.Parser]::ParseFile($testes, [ref]$tokens, [ref]$erros)
if ($erros -and $erros.Count -gt 0) { throw "erro de sintaxe em $testes" }

Importar-FuncaoReal (Get-DefinicaoAst $astComum 'Get-WydBinDir' $comum)
Importar-FuncaoReal (Get-DefinicaoAst $astComum 'Test-WydEventoNaSessao' $comum)
Importar-FuncaoReal (Get-DefinicaoAst $astComum 'Invoke-WydMarca' $comum) 'Invoke-WydMarcaReal'
Importar-FuncaoReal (Get-DefinicaoAst $astTestes 'Test-WydConexaoAberta' $testes)
Importar-FuncaoReal (Get-DefinicaoAst $astTestes 'Esperar-WydConexaoAberta' $testes)
Importar-FuncaoReal (Get-DefinicaoAst $astTestes 'Enviar-Credenciais' $testes)

if (-not ('WydSimuladorRetry' -as [type])) {
  Add-Type -TypeDefinition @"
using System;
using System.IO;
using System.Net;
using System.Net.Sockets;
using System.Text;
using System.Threading;

public static class WydSimuladorRetry {
    static TcpListener listener;
    static Thread thread;
    static volatile bool running;
    static string eventsPath;
    static int seq;
    public static int Port;
    public static string Erro = "";

    public static void Iniciar(string caminhoEventos) {
        eventsPath = caminhoEventos;
        seq = 1;
        Erro = "";
        listener = new TcpListener(IPAddress.Loopback, 0);
        listener.Start();
        Port = ((IPEndPoint)listener.LocalEndpoint).Port;
        running = true;
        thread = new Thread(Escutar);
        thread.IsBackground = true;
        thread.Start();
    }

    static void Escutar() {
        while (running) {
            try {
                TcpClient cliente = listener.AcceptTcpClient();
                using (cliente) {
                    NetworkStream fluxo = cliente.GetStream();
                    fluxo.ReadTimeout = 3000;
                    fluxo.WriteTimeout = 3000;
                    StreamReader leitor = new StreamReader(fluxo, Encoding.ASCII);
                    string linha = leitor.ReadLine();
                    if (linha == null) { continue; }
                    linha = linha.Trim();
                    string resposta = "{\"event\":\"unknown\"}\n";
                    if (linha.StartsWith("mark ")) {
                        string nome = linha.Substring(5).Trim();
                        seq++;
                        string json = "{\"event\":\"marked\",\"name\":\"" + Escapar(nome) + "\",\"seq\":" + seq + "}\n";
                        File.AppendAllText(eventsPath, json, Encoding.ASCII);
                        resposta = "{\"event\":\"ok\"}\n";
                    }
                    byte[] dados = Encoding.ASCII.GetBytes(resposta);
                    fluxo.Write(dados, 0, dados.Length);
                    fluxo.Flush();
                }
            } catch (Exception ex) {
                if (running) { Erro = ex.Message; }
            }
        }
    }

    static string Escapar(string texto) {
        return texto.Replace("\\", "\\\\").Replace("\"", "\\\"");
    }

    public static void AgendarProxying(string caminhoEventos, int atrasoMs) {
        Thread t = new Thread(delegate() {
            Thread.Sleep(atrasoMs);
            try {
                File.AppendAllText(caminhoEventos, "{\"event\":\"status\",\"state\":\"proxying\"}\n", Encoding.ASCII);
            } catch {}
        });
        t.IsBackground = true;
        t.Start();
    }

    public static void Parar() {
        running = false;
        try { if (listener != null) { listener.Stop(); } } catch {}
    }
}
"@
}

$script:Sim = [pscustomobject]@{
  Marcas    = New-Object System.Collections.ArrayList
  Envios    = New-Object System.Collections.ArrayList
  Cliques   = New-Object System.Collections.ArrayList
  Focos     = 0
  AtrasoMs  = 0
  EventsPath = ''
  T0        = [DateTime]::Now
}

function Get-SimMs {
  return [int]((Get-Date) - $script:Sim.T0).TotalMilliseconds
}

function Focus-WydJanela {
  param($Janela)
  $script:Sim.Focos++
}

function Get-WydLogServidor {
  return @()
}

function Send-WydLogin {
  param($Wyd, [string]$Usuario, [string]$Senha)
  [void]$script:Sim.Envios.Add((Get-SimMs))
  [WydSimuladorRetry]::AgendarProxying($script:Sim.EventsPath, $script:Sim.AtrasoMs)
}

function Invoke-WydCliqueCliente {
  param($Processo, [int]$X, [int]$Y)
  [void]$script:Sim.Cliques.Add([pscustomobject]@{ X = $X; Y = $Y; Ms = (Get-SimMs) })
}

function Invoke-WydMarca {
  param($Sessao, [string]$Nome, [string]$BinDir = '')
  [void]$script:Sim.Marcas.Add([pscustomobject]@{ Nome = $Nome; Ms = (Get-SimMs); Sessao = $Sessao.SessionId })
  return (Invoke-WydMarcaReal -Sessao $Sessao -Nome $Nome -BinDir $BinDir)
}

function Executar-Cenario {
  param([string]$Nome, [int]$Atraso)

  $base = Join-Path $EvidenciasDir $Nome
  $sessaoDir = Join-Path $base 'sessao'
  if (-not (Test-Path -LiteralPath $sessaoDir)) {
    New-Item -ItemType Directory -Path $sessaoDir -Force | Out-Null
  }
  $events = Join-Path $sessaoDir 'events.jsonl'
  Set-Content -LiteralPath $events -Value '{"event":"ready","mode":"simulado"}' -Encoding ASCII

  [WydSimuladorRetry]::Iniciar($events)
  try {
    $porta = [WydSimuladorRetry]::Port
    $cliState = '{"control":"127.0.0.1:' + $porta + '","session_id":"sessao"}'
    Set-Content -LiteralPath (Join-Path $sessaoDir 'cli-state.json') -Value $cliState -Encoding ASCII

    $script:Sim.Marcas.Clear()
    $script:Sim.Envios.Clear()
    $script:Sim.Cliques.Clear()
    $script:Sim.Focos = 0
    $script:Sim.AtrasoMs = $Atraso
    $script:Sim.EventsPath = $events
    $script:Sim.T0 = [DateTime]::Now

    $sessao = [pscustomobject]@{
      SessionId   = 'sessao'
      SessionDir  = $sessaoDir
      CaptureRoot = $base
    }
    $ctx = [pscustomobject]@{
      Nome        = $Nome
      Sessao      = $sessao
      Wyd         = [pscustomobject]@{ Id = 'simulado' }
      Ev          = $base
      LinhasAntes = -1
    }

    $cronometro = [System.Diagnostics.Stopwatch]::StartNew()
    Enviar-Credenciais -Ctx $ctx -Usuario 'usuario-simulado' -Senha 'senha-simulada'
    $cronometro.Stop()
    $totalMs = [int]$cronometro.ElapsedMilliseconds

    $linhas = @(Get-Content -LiteralPath $events)
    $idxCred = -1; $idxRetry = -1; $idxProxy = -1
    for ($i = 0; $i -lt $linhas.Count; $i++) {
      if ($idxCred -lt 0 -and $linhas[$i] -match '"event"\s*:\s*"marked".*"name"\s*:\s*"credencial-enviada"') { $idxCred = $i }
      if ($idxRetry -lt 0 -and $linhas[$i] -match '"event"\s*:\s*"marked".*"name"\s*:\s*"login-clique-repetido"') { $idxRetry = $i }
      if ($idxProxy -lt 0 -and $linhas[$i] -match '"event"\s*:\s*"status".*"state"\s*:\s*"proxying"') { $idxProxy = $i }
    }

    $nomesMarcas = @($script:Sim.Marcas | ForEach-Object { $_.Nome })
    $cliques = @($script:Sim.Cliques)
    $cliqueX = -1; $cliqueY = -1
    if ($cliques.Count -eq 1) {
      $cliqueX = [int]$cliques[0].X
      $cliqueY = [int]$cliques[0].Y
    }

    return [pscustomobject]@{
      Cenario      = $Nome
      AtrasoMs     = $Atraso
      TotalMs      = $totalMs
      Marcas       = $nomesMarcas
      MarcasMs     = @($script:Sim.Marcas | ForEach-Object { [int]$_.Ms })
      Envios       = $script:Sim.Envios.Count
      EnviosMs     = @($script:Sim.Envios | ForEach-Object { [int]$_ })
      Cliques      = $cliques.Count
      CliquesMs    = @($cliques | ForEach-Object { [int]$_.Ms })
      CliqueX      = $cliqueX
      CliqueY      = $cliqueY
      Focos        = $script:Sim.Focos
      TemCred      = ($idxCred -ge 0)
      TemRetry     = ($idxRetry -ge 0)
      TemProxying  = ($idxProxy -ge 0)
      IndiceCred   = $idxCred
      IndiceRetry  = $idxRetry
      IndiceProxy  = $idxProxy
      Eventos      = $linhas
    }
  } finally {
    [WydSimuladorRetry]::Parar()
  }
}

try {
  $resAtraso = Executar-Cenario -Nome 'atraso' -Atraso $AtrasoMs
  $resControle = Executar-Cenario -Nome 'controle' -Atraso $AtrasoControleMs

  $okAtraso = (
    ($resAtraso.Marcas.Count -eq 2) -and
    ($resAtraso.Marcas[0] -eq 'credencial-enviada') -and
    ($resAtraso.Marcas[1] -eq 'login-clique-repetido') -and
    $resAtraso.TemCred -and $resAtraso.TemRetry -and $resAtraso.TemProxying -and
    ($resAtraso.IndiceCred -lt $resAtraso.IndiceRetry) -and
    ($resAtraso.IndiceRetry -lt $resAtraso.IndiceProxy) -and
    ($resAtraso.Envios -eq 1) -and
    ($resAtraso.Cliques -eq 1) -and
    ($resAtraso.CliqueX -eq 357) -and ($resAtraso.CliqueY -eq 330)
  )
  $okControle = (
    ($resControle.Marcas.Count -eq 1) -and
    ($resControle.Marcas[0] -eq 'credencial-enviada') -and
    $resControle.TemCred -and (-not $resControle.TemRetry) -and $resControle.TemProxying -and
    ($resControle.IndiceCred -lt $resControle.IndiceProxy) -and
    ($resControle.Envios -eq 1) -and
    ($resControle.Cliques -eq 0)
  )

  $resultados = @($resAtraso, $resControle)
  $relatorioLinhas = @()
  $relatorioLinhas += '# Checagem focada de retry de login (simulacao de demora)'
  $relatorioLinhas += ''
  $relatorioLinhas += 'Funcao real: Enviar-Credenciais de login/testes-login.ps1.'
  $relatorioLinhas += 'Marks: Invoke-WydMarca e wyd-captura.exe mark reais; controle ECAP e eventos simulados.'
  $relatorioLinhas += 'Login, foco e clique: stubs que registram chamadas.'
  $relatorioLinhas += ''
  $relatorioLinhas += ('- atraso (' + $AtrasoMs + ' ms): ' + $(if ($okAtraso) { 'PASS' } else { 'FALHA' }) + ' marcas=' + ($resAtraso.Marcas -join ',') + ' marcas_ms=' + ($resAtraso.MarcasMs -join ',') + ' envios=' + $resAtraso.Envios + ' envios_ms=' + ($resAtraso.EnviosMs -join ',') + ' cliques=' + $resAtraso.Cliques + ' cliques_ms=' + ($resAtraso.CliquesMs -join ',') + ' clique=' + $resAtraso.CliqueX + ',' + $resAtraso.CliqueY + ' proxying=' + $resAtraso.TemProxying + ' ordem=' + $resAtraso.IndiceCred + '/' + $resAtraso.IndiceRetry + '/' + $resAtraso.IndiceProxy + ' total_ms=' + $resAtraso.TotalMs)
  $relatorioLinhas += ('- controle (' + $AtrasoControleMs + ' ms): ' + $(if ($okControle) { 'PASS' } else { 'FALHA' }) + ' marcas=' + ($resControle.Marcas -join ',') + ' marcas_ms=' + ($resControle.MarcasMs -join ',') + ' envios=' + $resControle.Envios + ' envios_ms=' + ($resControle.EnviosMs -join ',') + ' cliques=' + $resControle.Cliques + ' cliques_ms=' + ($resControle.CliquesMs -join ',') + ' proxying=' + $resControle.TemProxying + ' ordem=' + $resControle.IndiceCred + '/' + $resControle.IndiceRetry + '/' + $resControle.IndiceProxy + ' total_ms=' + $resControle.TotalMs)

  $relatorio = Join-Path $EvidenciasDir 'relatorio.md'
  Set-Content -LiteralPath $relatorio -Value ($relatorioLinhas -join "`n") -Encoding ASCII
  try {
    $resultados | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $EvidenciasDir 'resultado.json') -Encoding UTF8
  } catch {}

  Write-Host ('CENARIO atraso ms=' + $AtrasoMs + ' status=' + $(if ($okAtraso) { 'PASS' } else { 'FALHA' }) + ' marcas=' + ($resAtraso.Marcas -join ',') + ' envios=' + $resAtraso.Envios + ' cliques=' + $resAtraso.Cliques + ' total_ms=' + $resAtraso.TotalMs)
  Write-Host ('CENARIO controle ms=' + $AtrasoControleMs + ' status=' + $(if ($okControle) { 'PASS' } else { 'FALHA' }) + ' marcas=' + ($resControle.Marcas -join ',') + ' envios=' + $resControle.Envios + ' cliques=' + $resControle.Cliques + ' total_ms=' + $resControle.TotalMs)
  Write-Host ('RELATORIO ' + $relatorio)
  Write-Host ('EVIDENCIAS ' + $EvidenciasDir)
  if (-not ($okAtraso -and $okControle)) { exit 1 }
  exit 0
} catch {
  Write-Host ('ERRO ' + [string]$_.Exception.Message)
  exit 1
}
