# wyd-recuperar.ps1 - recuperacao manual ou por sinal das automacoes do cliente.
#
# Uso via executar.sh:
#   bash wyd-client/automacoes/client/executar.sh comum/wyd-recuperar.ps1
#   bash wyd-client/automacoes/client/executar.sh comum/wyd-recuperar.ps1 -SessionId <id>
#
# Sem -SessionId: recupera sessoes sem ficha que nao tem ECAP vivo e repoe os
# originais do cliente. Com -SessionId: recupera apenas aquela sessao.
# Texto ASCII puro (PowerShell 5.1 sem BOM). Nao imprime credenciais.

param(
  [string]$SessionId = '',
  [string]$CaptureRoot = '',
  [string]$ClientDir = ''
)

$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'wyd-comum.ps1')

if ($SessionId) {
  $r = Invoke-WydRecuperacaoSessao -SessionId $SessionId -CaptureRoot $CaptureRoot -ClientDir $ClientDir -Motivo 'manual'
  Write-Host ("RECUPERACAO sessao={0} ok={1} wyd={2} serverlist={3} sn={4} processos={5} destino={6}" -f $r.SessionId, $r.Ok, $r.WydOriginal, $r.ServerlistOriginal, $r.SnOriginal, $r.ProcessosLimpos, $r.SessaoFinal)
  if (-not $r.Ok) { exit 1 }
  exit 0
}

$p = Invoke-WydRecuperacaoPendente -CaptureRoot $CaptureRoot -ClientDir $ClientDir
$qtd = @($p.Recuperadas).Count
Write-Host ("RECUPERACAO sessoes={0} ok={1} wyd={2} serverlist={3} sn={4}" -f $qtd, $p.Estado.Ok, $p.Estado.WydOriginal, $p.Estado.ServerlistOriginal, $p.Estado.SnOriginal)
foreach ($r in @($p.Recuperadas)) {
  Write-Host ("  sessao={0} ok={1} destino={2}" -f $r.SessionId, $r.Ok, $r.SessaoFinal)
}
if (-not $p.Estado.Ok) { exit 1 }
exit 0
