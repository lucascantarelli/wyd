# wyd-guarda.ps1 - guarda de recuperacao das automacoes do cliente WYD 7662.
#
# Uso interno: Start-WydGuarda (em wyd-comum.ps1) sobe este script em um
# processo separado. Ele espera o PowerShell principal encerrar. Se a parada
# foi pedida pelo proprio script (arquivo .guarda.parar), sai sem fazer nada.
# Se o processo principal morreu sem parada limpa (timeout, kill, Ctrl+C sem
# finally), recupera a sessao: encerra processos, repoe WYD.exe/serverlist.bin/
# sn.bin e tira a sessao sem ficha do caminho da proxima execucao.
#
# Texto ASCII puro (PowerShell 5.1 sem BOM). Nao imprime credenciais.

param(
  [Parameter(Mandatory = $true)][int]$ParentPid,
  [Parameter(Mandatory = $true)][string]$SessionId,
  [string]$CaptureRoot = '',
  [string]$ClientDir = '',
  [string]$BinDir = '',
  [string]$PararArquivo = '',
  [string]$LogArquivo = ''
)

$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'wyd-comum.ps1')

function Write-GuardaLog {
  param([string]$Mensagem)
  try {
    $linha = (Get-Date -Format 'yyyy-MM-ddTHH:mm:ss') + ' ' + $Mensagem
    if ($LogArquivo) {
      Add-Content -LiteralPath $LogArquivo -Value $linha -Encoding UTF8
    }
  } catch {}
}

Write-GuardaLog ("guarda iniciada sessao=$SessionId pai=$ParentPid")

while ($true) {
  Start-Sleep -Milliseconds 350
  if ($PararArquivo -and (Test-Path -LiteralPath $PararArquivo)) {
    Write-GuardaLog 'parada solicitada pelo script principal'
    exit 0
  }
  $pai = Get-Process -Id $ParentPid -ErrorAction SilentlyContinue
  if (-not $pai) { break }
}

Write-GuardaLog 'processo principal encerrou sem parada limpa; recuperando'
try {
  $r = Invoke-WydRecuperacaoSessao -SessionId $SessionId -CaptureRoot $CaptureRoot -ClientDir $ClientDir -BinDir $BinDir -Motivo 'guarda'
  Write-GuardaLog ("recuperacao ok=$($r.Ok) wyd=$($r.WydOriginal) serverlist=$($r.ServerlistOriginal) sn=$($r.SnOriginal) processos=$($r.ProcessosLimpos) sessao=$($r.SessaoFinal)")
} catch {
  Write-GuardaLog ('erro na recuperacao: ' + [string]$_.Exception.Message)
}
exit 0
