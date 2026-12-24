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

$sessoes = @(
  [pscustomobject]@{ Nome = 'A'; Sessao = [string]$st.sessao_a; ClienteDir = [string]$st.cliente_dir_a }
)
$r = Invoke-WydRecuperacaoEstado -Estado $st -Sessoes $sessoes -PararRelay

foreach ($x in @($r.Resultados)) {
  Write-Host ("RECUPERACAO_RESTART cliente={0} sessao={1} ok={2} arquivos_originais={3}" -f $x.Nome, $x.Sessao, $x.Ok, $x.Arquivos)
}
Write-Host ("RECUPERACAO_RESTART ok={0} processos_restantes={1} relay_parado={2}" -f $r.Ok, $r.ProcessosRestantes, $r.RelayParado)

if ($r.Ok) {
  try { Remove-Item -LiteralPath $EstadoArquivo -Force -ErrorAction SilentlyContinue } catch {}
  exit 0
}
Write-Host ('RECUPERACAO_RESTART estado_preservado=' + $EstadoArquivo)
exit 1
