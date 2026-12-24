# recuperar-visibilidade.ps1 - recuperacao das duas sessoes da automacao de visibilidade.
#
# Le o estado fora do repositorio em
# %LOCALAPPDATA%\WYD\automacoes\logs\visibilidade-ativa.json, encerra os dois
# ECAPs/clientes da execucao interrompida, fecha as capturas e repoe
# WYD.exe/serverlist.bin/sn.bin nos dois diretorios de cliente. Roda pelo
# executar.sh em INT/TERM/saida anormal ou manualmente:
#   bash wyd-client/automacoes/client/executar.sh visibilidade/recuperar-visibilidade.ps1
# Nao imprime credenciais. Texto ASCII puro (PowerShell 5.1 sem BOM).

param([string]$EstadoArquivo = '')

$ErrorActionPreference = 'Stop'
. (Join-Path (Split-Path -Parent $PSScriptRoot) 'comum\wyd-comum.ps1')

if (-not $EstadoArquivo) {
  $EstadoArquivo = Join-Path (Get-WydLogsRoot) 'visibilidade-ativa.json'
}
if (-not (Test-Path -LiteralPath $EstadoArquivo -PathType Leaf)) {
  Write-Host 'RECUPERACAO_VISIBILIDADE estado=ausente'
  exit 0
}

$st = $null
try {
  $st = Get-Content -LiteralPath $EstadoArquivo -Raw -ErrorAction Stop | ConvertFrom-Json
} catch {
  Write-Host ('RECUPERACAO_VISIBILIDADE estado=ilegivel erro=' + [string]$_.Exception.Message)
  exit 1
}

$sessoes = @(
  [pscustomobject]@{ Nome = 'A'; Sessao = [string]$st.sessao_a; ClienteDir = [string]$st.cliente_dir_a },
  [pscustomobject]@{ Nome = 'B'; Sessao = [string]$st.sessao_b; ClienteDir = [string]$st.cliente_dir_b }
)
$r = Invoke-WydRecuperacaoEstado -Estado $st -Sessoes $sessoes

foreach ($x in @($r.Resultados)) {
  Write-Host ("RECUPERACAO_VISIBILIDADE cliente={0} sessao={1} ok={2} arquivos_originais={3}" -f $x.Nome, $x.Sessao, $x.Ok, $x.Arquivos)
}
Write-Host ("RECUPERACAO_VISIBILIDADE ok={0} processos_restantes={1}" -f $r.Ok, $r.ProcessosRestantes)

if ($r.Ok) {
  try { Remove-Item -LiteralPath $EstadoArquivo -Force -ErrorAction SilentlyContinue } catch {}
  exit 0
}
Write-Host ('RECUPERACAO_VISIBILIDADE estado_preservado=' + $EstadoArquivo)
exit 1
