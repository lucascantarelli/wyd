# wyd-comum.ps1 - funcoes compartilhadas das automacoes do cliente WYD 7662.
#
# Uso: dot-source este arquivo nos scripts de automacao:
#   . "$PSScriptRoot\..\comum\wyd-comum.ps1"
#
# Regras:
# - Credenciais (usuario, senha, PIN) nunca sao impressas nem gravadas em log.
# - Nada do cliente (screenshots, capturas) e gravado dentro do repositorio.
# - Texto dos .ps1 em ASCII puro para funcionar no PowerShell 5.1 sem BOM.
# - Scripts leem o .env do repositorio via WSL quando o caminho e UNC.

$ErrorActionPreference = 'Stop'

$script:WydRepoWsl = if ($env:WYD_REPO_WSL) { $env:WYD_REPO_WSL } else { '/home/lucas/repositorios/wyd' }
$script:WydEnvCache = @{}
$script:WydOcrPronto = $false
$script:WydOcrAsTask = $null
$script:WydHashClienteOriginal = '04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8'
$script:WydHashServerlistOriginal = 'd835aef985d7256683f5370a526bf783c72a611cccb62eba714e483370e8cec0'
$script:WydHashSnOriginal = '6ab77fae68f77b29d53f1375c6eaeabe85728b21b8a8f0013d0bf99513cd047a'

# ---------------------------------------------------------------------------
# Configuracao e ambiente
# ---------------------------------------------------------------------------

function Get-WydBinDir {
  if ($env:WYD_BIN_CAPTURA) { return $env:WYD_BIN_CAPTURA }
  return (Join-Path $env:LOCALAPPDATA 'WYD\bin\captura-2026-12-20')
}

function Get-WydClientDir {
  if ($env:WYD_CLIENTE_DIR) { return $env:WYD_CLIENTE_DIR }
  return 'D:\wyd-client\client'
}

function Get-WydCaptureRootPadrao {
  if ($env:WYD_CAPTURE_ROOT) { return $env:WYD_CAPTURE_ROOT }
  return (Join-Path $env:LOCALAPPDATA 'WYD\automacoes\sessoes')
}

function Get-WydEvidenciasRoot {
  if ($env:WYD_EVIDENCIAS_ROOT) { return $env:WYD_EVIDENCIAS_ROOT }
  return (Join-Path $env:LOCALAPPDATA 'WYD\automacoes\evidencias')
}

function Get-WydLogsRoot {
  return (Join-Path $env:LOCALAPPDATA 'WYD\automacoes\logs')
}

function Read-WydEnvKey {
  param([Parameter(Mandatory = $true)][string]$Key)
  if ($Key -notmatch '^[A-Za-z0-9_]+$') { throw 'chave de ambiente invalida' }
  if ($script:WydEnvCache.ContainsKey($Key)) { return $script:WydEnvCache[$Key] }

  $valor = [Environment]::GetEnvironmentVariable($Key)
  if ($null -ne $valor -and $valor -ne '') {
    $script:WydEnvCache[$Key] = $valor
    return $valor
  }

  $encontrado = $null

  # Le o .env do repositorio via WSL (o PowerShell 5.1 no Windows nao le UNC do WSL).
  $envLinux = ($script:WydRepoWsl.TrimEnd('/')) + '/.env'
  $cmd = "grep -E '^(export )?" + $Key + "=' '" + $envLinux + "' | tail -n 1 | cut -d= -f2- | tr -d '\r'"
  $saida = & wsl.exe -e sh -lc $cmd 2>$null
  if ($LASTEXITCODE -eq 0 -and $saida) {
    $encontrado = (($saida | ForEach-Object { [string]$_ }) -join "`n").TrimEnd("`n")
  }

  if ($null -eq $encontrado -or $encontrado -eq '') {
    throw "chave ausente no .env: $Key"
  }
  $encontrado = $encontrado.TrimEnd("`r", "`n")
  if ($encontrado.Length -ge 2) {
    $primeiro = $encontrado[0]
    $ultimo = $encontrado[$encontrado.Length - 1]
    if (($primeiro -eq '"' -and $ultimo -eq '"') -or ($primeiro -eq "'" -and $ultimo -eq "'")) {
      $encontrado = $encontrado.Substring(1, $encontrado.Length - 2)
    }
  }
  $script:WydEnvCache[$Key] = $encontrado
  return $encontrado
}

function Get-WydCredenciais {
  return [pscustomobject]@{
    Usuario = Read-WydEnvKey 'WYD_SERVER_LOGIN_USER'
    Senha   = Read-WydEnvKey 'WYD_SERVER_LOGIN_PASSWORD'
    Pin     = Read-WydEnvKey 'WYD_SERVER_LOGIN_PIN'
  }
}

function Test-WydProcesso {
  param([Parameter(Mandatory = $true)][string]$Nome)
  return [bool](Get-Process -Name $Nome -ErrorAction SilentlyContinue)
}

function Test-WydServidor {
  param([string]$Url = 'http://127.0.0.1:17101/health')
  try {
    $r = Invoke-WebRequest -Uri $Url -UseBasicParsing -TimeoutSec 3
    return ($r.StatusCode -eq 200 -and $r.Content -match '"ok"\s*:\s*true')
  } catch {
    return $false
  }
}

function Get-WydLogServidor {
  # Retorna as linhas do log do wyd-server (canal 1) rodando no WSL.
  $cmd = "test -f /tmp/wyd-server-1.log && cat /tmp/wyd-server-1.log || true"
  $linhas = & wsl.exe -e sh -lc $cmd 2>$null
  $resultado = @()
  foreach ($l in $linhas) { $resultado += [string]$l }
  return $resultado
}

# ---------------------------------------------------------------------------
# Win32: janela, clique, teclado
# ---------------------------------------------------------------------------

if (-not ('WydWin32' -as [type])) {
  Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class WydWin32 {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extraInfo);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
  [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr hWnd, ref POINT point);
  [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hWnd, out RECT rect);
  public static void Click(int x, int y) {
    SetCursorPos(x, y);
    System.Threading.Thread.Sleep(70);
    mouse_event(2, 0, 0, 0, UIntPtr.Zero);
    System.Threading.Thread.Sleep(110);
    mouse_event(4, 0, 0, 0, UIntPtr.Zero);
    System.Threading.Thread.Sleep(160);
  }
}
"@
}
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing

function Wait-WydProcesso {
  param(
    [Parameter(Mandatory = $true)][string]$Nome,
    [int]$TimeoutSec = 20,
    [switch]$ComJanela
  )
  $fim = (Get-Date).AddSeconds($TimeoutSec)
  do {
    $p = Get-Process -Name $Nome -ErrorAction SilentlyContinue
    if ($ComJanela) {
      $p = $p | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
    } else {
      $p = $p | Select-Object -First 1
    }
    if ($p) { return $p }
    Start-Sleep -Milliseconds 200
  } while ((Get-Date) -lt $fim)
  throw "processo nao apareceu: $Nome"
}

function Focus-WydJanela {
  param([Parameter(Mandatory = $true)]$Processo)
  try { $null = $Processo.Refresh() } catch {}
  $h = $Processo.MainWindowHandle
  if ($h -eq [IntPtr]::Zero) { throw "janela sem handle: $($Processo.ProcessName)" }
  [void][WydWin32]::ShowWindow($h, 9)
  [void][WydWin32]::SetForegroundWindow($h)
  Start-Sleep -Milliseconds 200
}

function Get-WydAreaCliente {
  param([Parameter(Mandatory = $true)]$Processo)
  try { $null = $Processo.Refresh() } catch {}
  $h = $Processo.MainWindowHandle
  $r = New-Object WydWin32+RECT
  [void][WydWin32]::GetClientRect($h, [ref]$r)
  $p = New-Object WydWin32+POINT
  [void][WydWin32]::ClientToScreen($h, [ref]$p)
  return [pscustomobject]@{
    Handle = $h
    X      = $p.X
    Y      = $p.Y
    Width  = ($r.Right - $r.Left)
    Height = ($r.Bottom - $r.Top)
  }
}

function Invoke-WydCliqueCliente {
  param(
    [Parameter(Mandatory = $true)]$Processo,
    [Parameter(Mandatory = $true)][int]$X,
    [Parameter(Mandatory = $true)][int]$Y
  )
  $area = Get-WydAreaCliente -Processo $Processo
  [WydWin32]::Click(($area.X + $X), ($area.Y + $Y))
}

function Invoke-WydCliqueTela {
  param([Parameter(Mandatory = $true)][int]$X, [Parameter(Mandatory = $true)][int]$Y)
  [WydWin32]::Click($X, $Y)
}

function ConvertTo-WydSendKeysTexto {
  param([Parameter(Mandatory = $true)][string]$Texto)
  $t = $Texto
  $t = $t.Replace('{', '{{}').Replace('}', '{}}')
  $t = $t.Replace('+', '{+}').Replace('^', '{^}').Replace('%', '{%}').Replace('~', '{~}')
  $t = $t.Replace('(', '{(}').Replace(')', '{)}').Replace('[', '{[}').Replace(']', '{]}')
  return $t
}

function Send-WydTexto {
  param([Parameter(Mandatory = $true)][string]$Texto)
  [System.Windows.Forms.SendKeys]::SendWait((ConvertTo-WydSendKeysTexto -Texto $Texto))
  Start-Sleep -Milliseconds 100
}

function Clear-WydCampo {
  param(
    [Parameter(Mandatory = $true)]$Processo,
    [Parameter(Mandatory = $true)][int]$X,
    [Parameter(Mandatory = $true)][int]$Y
  )
  Invoke-WydCliqueCliente -Processo $Processo -X $X -Y $Y
  Start-Sleep -Milliseconds 100
  [System.Windows.Forms.SendKeys]::SendWait('{END}')
  Start-Sleep -Milliseconds 50
  [System.Windows.Forms.SendKeys]::SendWait('{BACKSPACE 24}')
  Start-Sleep -Milliseconds 80
  [System.Windows.Forms.SendKeys]::SendWait('{DELETE 12}')
  Start-Sleep -Milliseconds 80
}

# ---------------------------------------------------------------------------
# Captura de tela e OCR
# ---------------------------------------------------------------------------

function Get-WydPrintTela {
  $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $bmp = New-Object System.Drawing.Bitmap($b.Width, $b.Height)
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
  $g.Dispose()
  return $bmp
}

function Save-WydPrintTela {
  param([Parameter(Mandatory = $true)][string]$Caminho)
  $dir = Split-Path -Parent $Caminho
  if ($dir -and -not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
  $bmp = Get-WydPrintTela
  try { $bmp.Save($Caminho, [System.Drawing.Imaging.ImageFormat]::Png) } finally { $bmp.Dispose() }
  return $Caminho
}

function Save-WydPrintRegiaoCliente {
  param(
    [Parameter(Mandatory = $true)]$Janela,
    [Parameter(Mandatory = $true)][string]$Caminho,
    [int]$X = 0, [int]$Y = 0, [int]$W = 0, [int]$H = 0, [int]$Scale = 1
  )
  $area = Get-WydAreaCliente -Processo $Janela
  if ($W -le 0) { $W = $area.Width }
  if ($H -le 0) { $H = $area.Height }
  $dir = Split-Path -Parent $Caminho
  if ($dir -and -not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
  $bmp = New-Object System.Drawing.Bitmap($W, $H)
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen(($area.X + $X), ($area.Y + $Y), 0, 0, (New-Object System.Drawing.Size($W, $H)))
  $g.Dispose()
  if ($Scale -gt 1) {
    $big = New-Object System.Drawing.Bitmap ($W * $Scale), ($H * $Scale)
    $g2 = [System.Drawing.Graphics]::FromImage($big)
    $g2.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g2.DrawImage($bmp, 0, 0, ($W * $Scale), ($H * $Scale))
    $g2.Dispose()
    $bmp.Dispose()
    try { $big.Save($Caminho, [System.Drawing.Imaging.ImageFormat]::Png) } finally { $big.Dispose() }
  } else {
    try { $bmp.Save($Caminho, [System.Drawing.Imaging.ImageFormat]::Png) } finally { $bmp.Dispose() }
  }
  return $Caminho
}

function Initialize-WydOcr {
  if ($script:WydOcrPronto) { return }
  Add-Type -AssemblyName System.Runtime.WindowsRuntime
  $null = [Windows.Storage.StorageFile, Windows.Storage, ContentType = WindowsRuntime]
  $null = [Windows.Graphics.Imaging.BitmapDecoder, Windows.Graphics.Imaging, ContentType = WindowsRuntime]
  $null = [Windows.Media.Ocr.OcrEngine, Windows.Foundation, ContentType = WindowsRuntime]
  $script:WydOcrAsTask = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
    $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
  })[0]
  $script:WydOcrPronto = $true
}

function Wait-WydAsync {
  param($Operacao, [Type]$Tipo)
  $m = $script:WydOcrAsTask.MakeGenericMethod($Tipo)
  $t = $m.Invoke($null, @($Operacao))
  $t.Wait(-1) | Out-Null
  return $t.Result
}

function Get-WydOcrLinhas {
  param([Parameter(Mandatory = $true)][string]$CaminhoPng)
  Initialize-WydOcr
  $motor = [Windows.Media.Ocr.OcrEngine]::TryCreateFromUserProfileLanguages()
  if (-not $motor) { throw 'motor OCR indisponivel' }
  $arquivo = Wait-WydAsync ([Windows.Storage.StorageFile]::GetFileFromPathAsync($CaminhoPng)) ([Windows.Storage.StorageFile])
  $stream = Wait-WydAsync ($arquivo.OpenAsync([Windows.Storage.FileAccessMode]::Read)) ([Windows.Storage.Streams.IRandomAccessStream])
  try {
    $decoder = Wait-WydAsync ([Windows.Graphics.Imaging.BitmapDecoder]::CreateAsync($stream)) ([Windows.Graphics.Imaging.BitmapDecoder])
    $bmp = Wait-WydAsync ($decoder.GetSoftwareBitmapAsync()) ([Windows.Graphics.Imaging.SoftwareBitmap])
    $resultado = Wait-WydAsync ($motor.RecognizeAsync($bmp)) ([Windows.Media.Ocr.OcrResult])
    $linhas = @()
    foreach ($linha in $resultado.Lines) { $linhas += [string]$linha.Text }
    return $linhas
  } finally {
    try { $stream.Dispose() } catch {}
  }
}

function ConvertTo-WydTextoNormalizado {
  param([string]$Texto)
  if ($null -eq $Texto) { return '' }
  $decomposto = $Texto.Normalize([System.Text.NormalizationForm]::FormD)
  $sb = New-Object System.Text.StringBuilder
  foreach ($ch in $decomposto.ToCharArray()) {
    $cat = [System.Globalization.CharUnicodeInfo]::GetUnicodeCategory($ch)
    if ($cat -ne [System.Globalization.UnicodeCategory]::NonSpacingMark) { [void]$sb.Append($ch) }
  }
  $t = $sb.ToString().ToLowerInvariant() -replace '[^a-z0-9 ]', ' '
  $t = $t -replace '\s+', ' '
  return $t.Trim()
}

function Get-WydSimilaridade {
  param([string]$A, [string]$B)
  $a = ConvertTo-WydTextoNormalizado $A
  $b = ConvertTo-WydTextoNormalizado $B
  if ($a.Length -eq 0 -and $b.Length -eq 0) { return 1.0 }
  if ($a.Length -eq 0 -or $b.Length -eq 0) { return 0.0 }
  $la = $a.Length; $lb = $b.Length
  $ant = New-Object int[] ($lb + 1)
  $cur = New-Object int[] ($lb + 1)
  for ($j = 0; $j -le $lb; $j++) { $ant[$j] = $j }
  for ($i = 1; $i -le $la; $i++) {
    $cur[0] = $i
    $ca = $a[$i - 1]
    for ($j = 1; $j -le $lb; $j++) {
      $custo = if ($ca -eq $b[$j - 1]) { 0 } else { 1 }
      $v = $ant[$j - 1] + $custo
      $d = $cur[$j - 1] + 1
      $u = $ant[$j] + 1
      if ($d -lt $v) { $v = $d }
      if ($u -lt $v) { $v = $u }
      $cur[$j] = $v
    }
    $tmp = $ant; $ant = $cur; $cur = $tmp
  }
  $dist = $ant[$lb]
  $max = [Math]::Max($la, $lb)
  return [double](1.0 - ($dist / $max))
}

function Read-WydTextoRegiao {
  # Captura a regiao (relativa ao cliente), amplia e devolve as linhas OCR.
  # Retorna objeto { Texto; Linhas; Png; Escala }.
  param(
    [Parameter(Mandatory = $true)]$Janela,
    [int]$X, [int]$Y, [int]$W, [int]$H,
    [int[]]$Escalas = @(3, 2, 4),
    [string]$EvidenciasDir = '',
    [string]$Nome = 'ocr'
  )
  $melhorTexto = ''
  $melhorLinhas = @()
  $melhorPng = ''
  $melhorEscala = 0
  $melhorPeso = -1
  foreach ($esc in $Escalas) {
    $tmp = Join-Path $env:TEMP ("wyd-ocr-" + [Guid]::NewGuid().ToString('N') + ".png")
    try {
      [void](Save-WydPrintRegiaoCliente -Janela $Janela -Caminho $tmp -X $X -Y $Y -W $W -H $H -Scale $esc)
      $linhas = @(Get-WydOcrLinhas -CaminhoPng $tmp)
      $texto = ($linhas -join ' ').Trim()
      # Escolhe pelo texto normalizado: menos ruido de pontuacao vence texto longo com simbolos.
      $peso = (ConvertTo-WydTextoNormalizado $texto).Length
      if ($peso -gt $melhorPeso) {
        $melhorTexto = $texto
        $melhorLinhas = $linhas
        $melhorEscala = $esc
        $melhorPeso = $peso
        if (-not $EvidenciasDir) {
          if ($melhorPng -and (Test-Path -LiteralPath $melhorPng)) { Remove-Item -LiteralPath $melhorPng -Force -ErrorAction SilentlyContinue }
          $melhorPng = $tmp
          $tmp = $null
        }
      }
    } catch {
      # tenta a proxima escala
    } finally {
      if ($tmp -and (Test-Path -LiteralPath $tmp)) { Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue }
    }
  }
  if ($EvidenciasDir) {
    $caminho = Join-Path $EvidenciasDir ("ocr-" + $Nome + ".png")
    [void](Save-WydPrintRegiaoCliente -Janela $Janela -Caminho $caminho -X $X -Y $Y -W $W -H $H -Scale ([Math]::Max($melhorEscala, 3)))
    $melhorPng = $caminho
  }
  return [pscustomobject]@{
    Texto  = $melhorTexto
    Linhas = $melhorLinhas
    Png    = $melhorPng
    Escala = $melhorEscala
  }
}

function Test-WydTextoEsperado {
  param(
    [Parameter(Mandatory = $true)]$Leitura,
    [Parameter(Mandatory = $true)][string]$Esperado,
    [double]$Minimo = 0.62
  )
  $alvo = ConvertTo-WydTextoNormalizado $Esperado
  if (-not $Leitura -or -not $Leitura.Texto) { return $false }
  $texto = ConvertTo-WydTextoNormalizado $Leitura.Texto
  if ($texto -eq $alvo) { return $true }
  if ($texto.Contains($alvo)) { return $true }
  $sim = Get-WydSimilaridade $texto $alvo
  if ($sim -ge $Minimo) { return $true }
  foreach ($linha in $Leitura.Linhas) {
    if ((Get-WydSimilaridade $linha $Esperado) -ge $Minimo) { return $true }
  }
  return $false
}

function Test-WydTextoContem {
  # Verifica se o termo normalizado aparece no texto OCR (tolerante a linhas mescladas).
  param([Parameter(Mandatory = $true)]$Leitura, [Parameter(Mandatory = $true)][string]$Termo)
  if (-not $Leitura -or -not $Leitura.Texto) { return $false }
  $t = ConvertTo-WydTextoNormalizado $Leitura.Texto
  $n = ConvertTo-WydTextoNormalizado $Termo
  if (-not $n) { return $false }
  return $t.Contains($n)
}

function Read-WydMensagemOverlay {
  # Faixa superior central onde o cliente 7662 desenha mensagens de validacao
  # (ex.: "ID muito curto.", "Usuario ou senha incorretos.").
  param(
    [Parameter(Mandatory = $true)]$Janela,
    [string]$EvidenciasDir = '',
    [string]$Nome = 'mensagem'
  )
  return (Read-WydTextoRegiao -Janela $Janela -X 250 -Y 68 -W 420 -H 52 -Escalas @(4, 5, 3, 2) -EvidenciasDir $EvidenciasDir -Nome $Nome)
}

function Read-WydDialogo {
  # Regiao dos dialogos modais (Informacao / Selecionar outro servidor?).
  param([Parameter(Mandatory = $true)]$Janela, [string]$EvidenciasDir = '', [string]$Nome = 'dialogo')
  return (Read-WydTextoRegiao -Janela $Janela -X 270 -Y 140 -W 270 -H 210 -Escalas @(3, 2, 4) -EvidenciasDir $EvidenciasDir -Nome $Nome)
}

function Read-WydListaServidores {
  # Lista Servidor/Canal + botoes Conectar/Fechar.
  param([Parameter(Mandatory = $true)]$Janela, [string]$EvidenciasDir = '', [string]$Nome = 'servidores')
  return (Read-WydTextoRegiao -Janela $Janela -X 267 -Y 224 -W 300 -H 280 -Escalas @(3, 2, 4) -EvidenciasDir $EvidenciasDir -Nome $Nome)
}

function Read-WydCampoId {
  # Texto do campo ID na tela de Login.
  param([Parameter(Mandatory = $true)]$Janela, [string]$EvidenciasDir = '', [string]$Nome = 'campo-id')
  return (Read-WydTextoRegiao -Janela $Janela -X 379 -Y 262 -W 132 -H 26 -Escalas @(4, 3, 5) -EvidenciasDir $EvidenciasDir -Nome $Nome)
}

function Get-WydContagemAsteriscos {
  # Conta os asteriscos visiveis no campo Senha (tela de Login).
  param([Parameter(Mandatory = $true)]$Janela)
  $area = Get-WydAreaCliente -Processo $Janela
  $x0 = $area.X + 379; $y0 = $area.Y + 285; $w = 132; $h = 26
  $bmp = New-Object System.Drawing.Bitmap($w, $h)
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($x0, $y0, 0, 0, (New-Object System.Drawing.Size($w, $h)))
  $g.Dispose()
  try {
    $pts = @{}
    for ($y = 0; $y -lt $h; $y++) {
      for ($x = 0; $x -lt $w; $x++) {
        $p = $bmp.GetPixel($x, $y)
        if ((0.299 * $p.R + 0.587 * $p.G + 0.114 * $p.B) -gt 150) { $pts["$x,$y"] = 1 }
      }
    }
    $vistos = @{}
    $cont = 0
    foreach ($k in @($pts.Keys)) {
      if ($vistos.ContainsKey($k)) { continue }
      $pilha = New-Object System.Collections.Stack
      $pilha.Push($k); $vistos[$k] = 1
      $minx = 9999; $maxx = 0; $miny = 9999; $maxy = 0; $n = 0
      while ($pilha.Count -gt 0) {
        $atual = [string]$pilha.Pop(); $q = $atual.Split(',')
        $cx = [int]$q[0]; $cy = [int]$q[1]; $n++
        if ($cx -lt $minx) { $minx = $cx }; if ($cx -gt $maxx) { $maxx = $cx }
        if ($cy -lt $miny) { $miny = $cy }; if ($cy -gt $maxy) { $maxy = $cy }
        foreach ($ox in -1..1) { foreach ($oy in -1..1) {
          $nk = "$($cx + $ox),$($cy + $oy)"
          if ($pts.ContainsKey($nk) -and -not $vistos.ContainsKey($nk)) { $vistos[$nk] = 1; $pilha.Push($nk) }
        } }
      }
      $ww = $maxx - $minx + 1; $hh = $maxy - $miny + 1
      if ($hh -ge 3 -and $hh -le 10 -and $ww -ge 2 -and $ww -le 8 -and $n -ge 4) { $cont++ }
    }
    return $cont
  } finally { $bmp.Dispose() }
}

# ---------------------------------------------------------------------------
# Leitura do teclado numerico do PIN (glifos brancos 3-5 x 7 px)
# ---------------------------------------------------------------------------

$script:WydGlifosPin = @{
  '###./...#/...#/.##./...#/...#/###.' = '3'
  '.##./#..#/#..#/.##./#..#/#..#/.##.' = '8'
  '.##./#..#/#..#/.###/...#/...#/.##.' = '9'
  '####/#.../#.../###./...#/...#/###.' = '5'
  '.#./##./.#./.#./.#./.#./###'        = '1'
  '.##./#..#/#..#/#..#/#..#/#..#/.##.' = '0'
  '...#./..##./.#.#./#..#./#####/...#./...#.' = '4'
  '####/...#/..#./..#./.#../.#../#...' = '7'
  '.##./#.../#.../###./#..#/#..#/.##.' = '6'
  '###./...#/...#/..#./.#../#.../####' = '2'
}

function Read-WydTecladoPin {
  # Le os 10 digitos do teclado do PIN a partir de um Bitmap da tela inteira.
  # Retorna lista de objetos { Digito; X; Y } em coordenadas de tela.
  # X/Y sao o canto superior esquerdo da regiao do teclado na tela.
  param(
    [Parameter(Mandatory = $true)][System.Drawing.Bitmap]$Bitmap,
    [int]$X = 270,
    [int]$Y = 280
  )

  $x0 = $X; $y0 = $Y; $w = 275; $h = 95
  $pts = @{}
  $maxX = [Math]::Min($x0 + $w, $Bitmap.Width - 1)
  $maxY = [Math]::Min($y0 + $h, $Bitmap.Height - 1)
  for ($y = $y0; $y -le $maxY; $y++) {
    for ($x = $x0; $x -le $maxX; $x++) {
      $p = $Bitmap.GetPixel($x, $y)
      $lum = 0.299 * $p.R + 0.587 * $p.G + 0.114 * $p.B
      if ($lum -gt 190) { $pts["$x,$y"] = 1 }
    }
  }
  $vistos = @{}
  $achados = @()
  foreach ($k in @($pts.Keys)) {
    if ($vistos.ContainsKey($k)) { continue }
    $pilha = New-Object System.Collections.Stack
    $pilha.Push($k)
    $vistos[$k] = 1
    $coords = New-Object System.Collections.ArrayList
    while ($pilha.Count -gt 0) {
      $atual = [string]$pilha.Pop()
      $q = $atual.Split(',')
      $cx = [int]$q[0]; $cy = [int]$q[1]
      [void]$coords.Add(@($cx, $cy))
      foreach ($ox in -1..1) {
        foreach ($oy in -1..1) {
          $nk = "$($cx + $ox),$($cy + $oy)"
          if ($pts.ContainsKey($nk) -and -not $vistos.ContainsKey($nk)) {
            $vistos[$nk] = 1
            $pilha.Push($nk)
          }
        }
      }
    }
    $minx = [int]($coords | ForEach-Object { $_[0] } | Measure-Object -Minimum).Minimum
    $maxx = [int]($coords | ForEach-Object { $_[0] } | Measure-Object -Maximum).Maximum
    $miny = [int]($coords | ForEach-Object { $_[1] } | Measure-Object -Minimum).Minimum
    $maxy = [int]($coords | ForEach-Object { $_[1] } | Measure-Object -Maximum).Maximum
    $ww = $maxx - $minx + 1
    $hh = $maxy - $miny + 1
    if ($hh -ne 7 -or $ww -lt 2 -or $ww -gt 5 -or $coords.Count -lt 8) { continue }
    $linhas = @()
    for ($y = $miny; $y -le $maxy; $y++) {
      $linha = ''
      for ($x = $minx; $x -le $maxx; $x++) {
        if ($pts.ContainsKey("$x,$y")) { $linha += '#' } else { $linha += '.' }
      }
      $linhas += $linha
    }
    $sig = ($linhas -join '/')
    if ($script:WydGlifosPin.ContainsKey($sig)) {
      $achados += [pscustomobject]@{
        Digito = $script:WydGlifosPin[$sig]
        X      = [int](($minx + $maxx) / 2)
        Y      = [int](($miny + $maxy) / 2)
      }
    }
  }
  return @($achados | Sort-Object Y, X)
}

function Read-WydLayoutPin {
  # Captura a tela, le o teclado e devolve layout + mapa digito -> coordenada.
  # Com -Janela, usa a area atual do cliente (o cliente pode estar em outro canto da tela).
  param([switch]$SalvarPng, [string]$CaminhoPng = '', $Janela = $null)
  $x0 = 270; $y0 = 280; $limiteY = 330
  if ($Janela) {
    $area = Get-WydAreaCliente -Processo $Janela
    $x0 = $area.X + 267
    $y0 = $area.Y + 254
    $limiteY = $area.Y + 304
  }
  $bmp = Get-WydPrintTela
  try {
    if ($SalvarPng -and $CaminhoPng) {
      $dir = Split-Path -Parent $CaminhoPng
      if ($dir -and -not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
      $bmp.Save($CaminhoPng, [System.Drawing.Imaging.ImageFormat]::Png)
    }
    $glifos = @(Read-WydTecladoPin -Bitmap $bmp -X $x0 -Y $y0)
  } finally {
    $bmp.Dispose()
  }
  $linha1 = ($glifos | Where-Object { $_.Y -lt $limiteY } | Sort-Object X | ForEach-Object { $_.Digito }) -join ''
  $linha2 = ($glifos | Where-Object { $_.Y -ge $limiteY } | Sort-Object X | ForEach-Object { $_.Digito }) -join ''
  $mapa = @{}
  foreach ($g in $glifos) { $mapa[[string]$g.Digito] = @($g.X, $g.Y) }
  return [pscustomobject]@{
    Total  = $glifos.Count
    Linha1 = $linha1
    Linha2 = $linha2
    Mapa   = $mapa
  }
}

function Send-WydPin {
  # Clica os digitos do PIN no teclado da tela (coordenadas de tela).
  param(
    [Parameter(Mandatory = $true)][string]$Pin,
    [Parameter(Mandatory = $true)]$Layout
  )
  if ($Layout.Total -ne 10) { throw "teclado PIN incompleto: $($Layout.Total) digitos lidos" }
  foreach ($ch in $Pin.ToCharArray()) {
    $d = [string]$ch
    if (-not $Layout.Mapa.ContainsKey($d)) { throw "digito ausente no teclado: $d" }
    $p = $Layout.Mapa[$d]
    Invoke-WydCliqueTela -X $p[0] -Y $p[1]
    Start-Sleep -Milliseconds 130
  }
}

# ---------------------------------------------------------------------------
# Janela do launcher e do cliente
# ---------------------------------------------------------------------------

function Start-WydLauncher {
  param([string]$ClientDir = '')
  if (-not $ClientDir) { $ClientDir = Get-WydClientDir }
  $exe = Join-Path $ClientDir 'WYDLauncher.exe'
  if (-not (Test-Path -LiteralPath $exe)) { throw "launcher nao encontrado: $exe" }
  $p = Start-Process -FilePath $exe -WorkingDirectory $ClientDir -PassThru
  $w = Wait-WydProcesso -Nome 'WYDLauncher' -TimeoutSec 20 -ComJanela
  Start-Sleep -Milliseconds 1600
  Focus-WydJanela $w
  return $w
}

function Open-WydJogo {
  param([Parameter(Mandatory = $true)]$Launcher)
  Focus-WydJanela $Launcher
  Start-Sleep -Milliseconds 250
  Invoke-WydCliqueCliente -Processo $Launcher -X 447 -Y 309
  # O launcher pode ignorar o primeiro clique enquanto a janela termina de
  # inicializar (visto em 2026-12-21 no caso recusa-conta). Repete o clique com
  # foco na janela enquanto o processo WYD nao aparece, dentro do mesmo teto de 25s.
  $w = $null
  $fimWyd = (Get-Date).AddSeconds(25)
  $proximoClique = (Get-Date).AddSeconds(7)
  do {
    $w = Get-Process -Name 'WYD' -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
    if ($w) { break }
    if ((Get-Date) -ge $proximoClique) {
      $launcherAtivo = Get-Process -Name 'WYDLauncher' -ErrorAction SilentlyContinue | Select-Object -First 1
      if ($launcherAtivo) {
        Focus-WydJanela $launcherAtivo
        Start-Sleep -Milliseconds 250
        Invoke-WydCliqueCliente -Processo $launcherAtivo -X 447 -Y 309
        $proximoClique = (Get-Date).AddSeconds(7)
      }
    }
    Start-Sleep -Milliseconds 200
  } while ((Get-Date) -lt $fimWyd)
  if (-not $w) { throw 'processo nao apareceu: WYD' }
  # Espera a tela de selecao de servidor sair do preto de carregamento.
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

function Enter-WydSelecaoServidor {
  # Da tela de grupos de servidor ate a tela de login (grupo WYD, canal 1, Conectar).
  param([Parameter(Mandatory = $true)]$Wyd)
  Focus-WydJanela $Wyd
  Invoke-WydCliqueCliente -Processo $Wyd -X 317 -Y 293
  Start-Sleep -Milliseconds 900
  Invoke-WydCliqueCliente -Processo $Wyd -X 432 -Y 295
  Start-Sleep -Milliseconds 250
  Invoke-WydCliqueCliente -Processo $Wyd -X 327 -Y 482
  Start-Sleep -Milliseconds 2500
}

function Send-WydLogin {
  param(
    [Parameter(Mandatory = $true)]$Wyd,
    [Parameter(Mandatory = $true)][string]$Usuario,
    [Parameter(Mandatory = $true)][string]$Senha,
    [switch]$Enter
  )
  Focus-WydJanela $Wyd
  Clear-WydCampo -Processo $Wyd -X 427 -Y 273
  Send-WydTexto -Texto $Usuario
  Clear-WydCampo -Processo $Wyd -X 427 -Y 296
  Send-WydTexto -Texto $Senha
  if ($Enter) {
    [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
  } else {
    Invoke-WydCliqueCliente -Processo $Wyd -X 357 -Y 330
  }
}

function Close-WydCliente {
  # Fecha o cliente e o launcher e espera o auxiliar restaurar o WYD.exe original.
  param([string]$ClientDir = '')
  if (-not $ClientDir) { $ClientDir = Get-WydClientDir }
  $w = Get-Process -Name 'WYD' -ErrorAction SilentlyContinue
  if ($w) {
    [void]$w.CloseMainWindow()
    Start-Sleep -Milliseconds 900
    $w = Get-Process -Name 'WYD' -ErrorAction SilentlyContinue
    if ($w) { $w | Stop-Process -Force -ErrorAction SilentlyContinue }
    $fim = (Get-Date).AddSeconds(8)
    do {
      Start-Sleep -Milliseconds 150
      $hash = Get-WydArquivoHash -Caminho (Join-Path $ClientDir 'WYD.exe')
    } while ($hash -ne $script:WydHashClienteOriginal -and (Get-Date) -lt $fim)
  }
  $l = Get-Process -Name 'WYDLauncher' -ErrorAction SilentlyContinue
  if ($l) { $l | Stop-Process -Force -ErrorAction SilentlyContinue }
  Start-Sleep -Milliseconds 300
}

# ---------------------------------------------------------------------------
# Sessao de captura (CLI wyd-captura + ECAP)
# ---------------------------------------------------------------------------

function Get-WydFicha {
  param([Parameter(Mandatory = $true)][string]$SessionDir)
  $caminho = Join-Path $SessionDir 'ficha.md'
  if (-not (Test-Path -LiteralPath $caminho)) { return $null }
  $texto = Get-Content -LiteralPath $caminho -Raw
  $ficha = [ordered]@{
    Completa      = $false
    Motivo        = ''
    ClientChanged = $true
    Registros     = 0
    BytesC2S      = 0
    BytesS2C      = 0
    ShaBruto      = ''
  }
  $bytesVistos = 0
  foreach ($linha in ($texto -split "`n")) {
    if ($linha -notmatch '^\|\s*(.+?)\s*\|\s*(.*?)\s*\|') { continue }
    $k = $Matches[1]; $v = $Matches[2]
    if ($k -match 'Completa') { $ficha.Completa = ($v -eq 'true') }
    elseif ($k -match 'Motivo') { $ficha.Motivo = $v }
    elseif ($k -match 'client_changed') { $ficha.ClientChanged = ($v -eq 'true') }
    elseif ($k -match 'Registros') { $ficha.Registros = [int]$v }
    elseif ($k -match 'Bytes') {
      if ($bytesVistos -eq 0) { $ficha.BytesC2S = [int]$v } else { $ficha.BytesS2C = [int]$v }
      $bytesVistos++
    }
    elseif ($k -match 'SHA-256 do bruto') { $ficha.ShaBruto = $v }
  }
  return [pscustomobject]$ficha
}

# ---------------------------------------------------------------------------
# Recuperacao: backup persistente, guarda e sessao interrompida
# ---------------------------------------------------------------------------

function Get-WydArquivoHash {
  param([Parameter(Mandatory = $true)][string]$Caminho)
  if (-not (Test-Path -LiteralPath $Caminho -PathType Leaf)) { return '' }
  try {
    return ((Get-FileHash -LiteralPath $Caminho -Algorithm SHA256).Hash).ToLowerInvariant()
  } catch { return '' }
}

function Get-WydEstadoCliente {
  # Confere os tres hashes originais do cliente de uma vez.
  param([string]$ClientDir = '')
  if (-not $ClientDir) { $ClientDir = Get-WydClientDir }
  $hWyd = Get-WydArquivoHash -Caminho (Join-Path $ClientDir 'WYD.exe')
  $hSl = Get-WydArquivoHash -Caminho (Join-Path $ClientDir 'serverlist.bin')
  $hSn = Get-WydArquivoHash -Caminho (Join-Path $ClientDir 'sn.bin')
  $wydOk = ($hWyd -eq $script:WydHashClienteOriginal)
  $slOk = ($hSl -eq $script:WydHashServerlistOriginal)
  $snOk = ($hSn -eq $script:WydHashSnOriginal)
  return [pscustomobject]@{
    Ok = ($wydOk -and $slOk -and $snOk)
    WydOriginal = $wydOk
    ServerlistOriginal = $slOk
    SnOriginal = $snOk
    ClienteHash = $hWyd
  }
}

function Get-WydAutomacoesRoot {
  return (Join-Path $env:LOCALAPPDATA 'WYD\automacoes')
}

function Get-WydOriginaisBackupDir {
  return (Join-Path (Get-WydAutomacoesRoot) 'originais')
}

function Get-WydSessoesIncompletasRoot {
  param([string]$CaptureRoot = '')
  if (-not $CaptureRoot) { $CaptureRoot = Get-WydCaptureRootPadrao }
  $padrao = Join-Path (Get-WydAutomacoesRoot) 'sessoes'
  if ($CaptureRoot.TrimEnd('\') -ieq $padrao) {
    return (Join-Path (Get-WydAutomacoesRoot) 'sessoes-incompletas')
  }
  return ($CaptureRoot.TrimEnd('\') + '-incompletas')
}

function Write-WydLogRecuperacao {
  param(
    [Parameter(Mandatory = $true)][string]$SessionId,
    [Parameter(Mandatory = $true)][string]$Mensagem,
    [string]$LogArquivo = ''
  )
  try {
    if (-not $LogArquivo) {
      $logDir = Get-WydLogsRoot
      if (-not (Test-Path -LiteralPath $logDir)) { New-Item -ItemType Directory -Path $logDir -Force | Out-Null }
      $LogArquivo = Join-Path $logDir ($SessionId + '.recuperacao.log')
    }
    $linha = (Get-Date -Format 'yyyy-MM-ddTHH:mm:ss') + ' ' + $Mensagem
    Add-Content -LiteralPath $LogArquivo -Value $linha -Encoding UTF8
  } catch {}
}

function Read-WydCliState {
  param([Parameter(Mandatory = $true)][string]$SessionDir)
  $caminho = Join-Path $SessionDir 'cli-state.json'
  if (-not (Test-Path -LiteralPath $caminho)) { return $null }
  try {
    return (Get-Content -LiteralPath $caminho -Raw -ErrorAction Stop | ConvertFrom-Json)
  } catch { return $null }
}

function Backup-WydOriginais {
  # Copia WYD.exe/serverlist.bin/sn.bin originais para fora do cliente, antes de
  # qualquer sessao adaptar ou ajustar os arquivos. Nunca sobrescreve um backup
  # valido com arquivo que nao confere com o hash original.
  param([string]$ClientDir = '')
  if (-not $ClientDir) { $ClientDir = Get-WydClientDir }
  $dir = Get-WydOriginaisBackupDir
  if (-not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
  $mapa = [ordered]@{
    'WYD.exe' = $script:WydHashClienteOriginal
    'serverlist.bin' = $script:WydHashServerlistOriginal
    'sn.bin' = $script:WydHashSnOriginal
  }
  $ok = $true
  foreach ($nome in $mapa.Keys) {
    $esperado = $mapa[$nome]
    $origem = Join-Path $ClientDir $nome
    $destino = Join-Path $dir $nome
    if ((Get-WydArquivoHash -Caminho $origem) -eq $esperado) {
      if ((Get-WydArquivoHash -Caminho $destino) -ne $esperado) {
        try { Copy-Item -LiteralPath $origem -Destination $destino -Force -ErrorAction Stop } catch { $ok = $false }
      }
    } elseif ((Get-WydArquivoHash -Caminho $destino) -ne $esperado) {
      $ok = $false
    }
  }
  return $ok
}

function Restore-WydArquivoOriginal {
  # Repoe um arquivo original conferindo o SHA-256; tenta varias fontes e espera
  # o arquivo liberar (ex.: WYD.exe ainda em uso por um processo que acabou).
  param(
    [Parameter(Mandatory = $true)][string]$ClientDir,
    [Parameter(Mandatory = $true)][string]$Nome,
    [Parameter(Mandatory = $true)][string]$HashEsperado,
    [string[]]$FontesExtras = @()
  )
  $destino = Join-Path $ClientDir $Nome
  if ((Get-WydArquivoHash -Caminho $destino) -eq $HashEsperado) { return $true }
  $fontes = @()
  if ($Nome -eq 'WYD.exe') { $fontes += (Join-Path $ClientDir 'WYD.exe.original-wydlauncher') }
  $fontes += (Join-Path (Get-WydOriginaisBackupDir) $Nome)
  if ($FontesExtras) { $fontes += $FontesExtras }
  foreach ($fonte in $fontes) {
    if (-not $fonte) { continue }
    if (-not (Test-Path -LiteralPath $fonte -PathType Leaf)) { continue }
    if ((Get-WydArquivoHash -Caminho $fonte) -ne $HashEsperado) { continue }
    for ($i = 0; $i -lt 10; $i++) {
      $tmp = $destino + '.recuperacao.tmp'
      try {
        Copy-Item -LiteralPath $fonte -Destination $tmp -Force -ErrorAction Stop
        Move-Item -LiteralPath $tmp -Destination $destino -Force -ErrorAction Stop
      } catch {
        try { if (Test-Path -LiteralPath $tmp) { Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue } } catch {}
      }
      if ((Get-WydArquivoHash -Caminho $destino) -eq $HashEsperado) { return $true }
      Start-Sleep -Milliseconds 250
    }
  }
  return $false
}

function Stop-WydProcessosAutomacao {
  # Fecha o cliente e forca a saida de WYD/WYDLauncher/ECAP/peer remanescentes.
  param([string]$ClientDir = '', [int]$PeerPid = 0)
  if (-not $ClientDir) { $ClientDir = Get-WydClientDir }
  try { Close-WydCliente -ClientDir $ClientDir } catch {}
  foreach ($nome in @('WYD', 'WYDLauncher', 'wyd-capture-endpoint', 'wyd-peer-a1')) {
    $procs = @(Get-Process -Name $nome -ErrorAction SilentlyContinue)
    if ($procs.Count -gt 0) { $procs | Stop-Process -Force -ErrorAction SilentlyContinue }
  }
  if ($PeerPid -gt 0) {
    try { Stop-Process -Id $PeerPid -Force -ErrorAction SilentlyContinue } catch {}
  }
  Start-Sleep -Milliseconds 300
}

function Restore-WydEstadoCliente {
  # Repoe WYD.exe, serverlist.bin e sn.bin e confere os tres hashes originais.
  param(
    [string]$ClientDir = '',
    [string]$SessionDir = '',
    [string]$CaptureRoot = ''
  )
  if (-not $ClientDir) { $ClientDir = Get-WydClientDir }
  $fontesSl = @()
  $fontesSn = @()
  if ($SessionDir) {
    $fontesSl += (Join-Path $SessionDir 'originais\serverlist.bin')
    $fontesSn += (Join-Path $SessionDir 'originais\sn.bin')
  }
  if ($CaptureRoot -and (Test-Path -LiteralPath $CaptureRoot)) {
    $dirs = @(Get-ChildItem -LiteralPath $CaptureRoot -Directory -ErrorAction SilentlyContinue)
    foreach ($d in $dirs) {
      $fontesSl += (Join-Path $d.FullName 'originais\serverlist.bin')
      $fontesSn += (Join-Path $d.FullName 'originais\sn.bin')
    }
  }
  $wydOk = Restore-WydArquivoOriginal -ClientDir $ClientDir -Nome 'WYD.exe' -HashEsperado $script:WydHashClienteOriginal
  $slOk = Restore-WydArquivoOriginal -ClientDir $ClientDir -Nome 'serverlist.bin' -HashEsperado $script:WydHashServerlistOriginal -FontesExtras $fontesSl
  $snOk = Restore-WydArquivoOriginal -ClientDir $ClientDir -Nome 'sn.bin' -HashEsperado $script:WydHashSnOriginal -FontesExtras $fontesSn
  if ($wydOk) {
    $bk = Join-Path $ClientDir 'WYD.exe.original-wydlauncher'
    if ((Get-WydArquivoHash -Caminho $bk) -eq $script:WydHashClienteOriginal) {
      try { Remove-Item -LiteralPath $bk -Force -ErrorAction SilentlyContinue } catch {}
    }
  }
  return [pscustomobject]@{
    Ok = ($wydOk -and $slOk -and $snOk)
    WydOriginal = $wydOk
    ServerlistOriginal = $slOk
    SnOriginal = $snOk
  }
}

function Stop-WydProcessoCliStart {
  # Encerra o `wyd-captura start` orfao da sessao (o pai PowerShell pode ter morrido).
  param([Parameter(Mandatory = $true)][string]$SessionId)
  try {
    $procs = @(Get-CimInstance Win32_Process -Filter "Name='wyd-captura.exe'" -ErrorAction SilentlyContinue)
    foreach ($p in $procs) {
      $cmd = [string]$p.CommandLine
      if (-not $cmd) { continue }
      if ($cmd -match '(^|\s)start(\s|$)' -and $cmd.IndexOf($SessionId, [System.StringComparison]::OrdinalIgnoreCase) -ge 0) {
        try { Stop-Process -Id ([int]$p.ProcessId) -Force -ErrorAction SilentlyContinue } catch {}
      }
    }
  } catch {}
}

function Start-WydGuarda {
  # Sobe um processo separado que vigia o PowerShell principal. Se ele morrer
  # sem parada limpa (timeout, kill, Ctrl+C sem finally), a guarda recupera.
  param(
    [Parameter(Mandatory = $true)][string]$SessionId,
    [string]$CaptureRoot = '',
    [string]$ClientDir = '',
    [string]$BinDir = ''
  )
  if (-not $CaptureRoot) { $CaptureRoot = Get-WydCaptureRootPadrao }
  if (-not $ClientDir) { $ClientDir = Get-WydClientDir }
  if (-not $BinDir) { $BinDir = Get-WydBinDir }
  $guarda = Join-Path $PSScriptRoot 'wyd-guarda.ps1'
  if (-not (Test-Path -LiteralPath $guarda)) { throw "script de guarda ausente: $guarda" }
  $logDir = Get-WydLogsRoot
  if (-not (Test-Path -LiteralPath $logDir)) { New-Item -ItemType Directory -Path $logDir -Force | Out-Null }
  $parar = Join-Path $logDir ($SessionId + '.guarda.parar')
  $log = Join-Path $logDir ($SessionId + '.guarda.log')
  if (Test-Path -LiteralPath $parar) { Remove-Item -LiteralPath $parar -Force -ErrorAction SilentlyContinue }
  $argTexto = @(
    '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', ('"' + $guarda + '"'),
    '-ParentPid', [string]$PID,
    '-SessionId', ('"' + $SessionId + '"'),
    '-CaptureRoot', ('"' + $CaptureRoot + '"'),
    '-ClientDir', ('"' + $ClientDir + '"'),
    '-BinDir', ('"' + $BinDir + '"'),
    '-PararArquivo', ('"' + $parar + '"'),
    '-LogArquivo', ('"' + $log + '"')
  ) -join ' '
  $p = Start-Process -FilePath 'powershell.exe' -ArgumentList $argTexto -PassThru -WindowStyle Hidden
  $script:WydGuardaAtual = [pscustomobject]@{
    Process = $p
    PararArquivo = $parar
    Log = $log
    SessionId = $SessionId
  }
  return $script:WydGuardaAtual
}

function Stop-WydGuarda {
  param([string]$SessionId = '')
  $g = $script:WydGuardaAtual
  if (-not $g) { return }
  if ($SessionId -and $g.SessionId -ne $SessionId) { return }
  try { Set-Content -LiteralPath $g.PararArquivo -Value 'parar' -Encoding ASCII -ErrorAction SilentlyContinue } catch {}
  if ($g.Process) {
    $fim = (Get-Date).AddSeconds(3)
    while (-not $g.Process.HasExited -and (Get-Date) -lt $fim) { Start-Sleep -Milliseconds 100 }
    if (-not $g.Process.HasExited) {
      try { $g.Process | Stop-Process -Force -ErrorAction SilentlyContinue } catch {}
    }
  }
  try { if (Test-Path -LiteralPath $g.PararArquivo) { Remove-Item -LiteralPath $g.PararArquivo -Force -ErrorAction SilentlyContinue } } catch {}
  $script:WydGuardaAtual = $null
}

function Invoke-WydRecuperacaoSessao {
  # Recupera uma sessao interrompida: encerra processos, fecha a captura se
  # possivel, repoe os tres arquivos e tira a sessao sem ficha do caminho da
  # proxima execucao (move para sessoes-incompletas).
  param(
    [Parameter(Mandatory = $true)][string]$SessionId,
    [string]$CaptureRoot = '',
    [string]$ClientDir = '',
    [string]$BinDir = '',
    [string]$Motivo = 'recuperacao'
  )
  if (-not $CaptureRoot) { $CaptureRoot = Get-WydCaptureRootPadrao }
  if (-not $ClientDir) { $ClientDir = Get-WydClientDir }
  if (-not $BinDir) { $BinDir = Get-WydBinDir }
  $sessionDir = Join-Path $CaptureRoot $SessionId
  $estado = Read-WydCliState -SessionDir $sessionDir
  if ($estado -and $estado.client_dir) { $ClientDir = [string]$estado.client_dir }
  $temSessao = Test-Path -LiteralPath $sessionDir
  $temFicha = $false
  if ($temSessao) { $temFicha = Test-Path -LiteralPath (Join-Path $sessionDir 'ficha.md') }

  Write-WydLogRecuperacao -SessionId $SessionId -Mensagem ("inicio motivo=$Motivo ficha=$temFicha")

  if (-not $temFicha) {
    Stop-WydProcessoCliStart -SessionId $SessionId
    if ($temSessao -and $null -ne $estado) {
      try {
        [void](Stop-WydSessaoCaptura -SessionId $SessionId -CaptureRoot $CaptureRoot -BinDir $BinDir -ClientDir $ClientDir -TimeoutEcapSec 10 -ManterGuarda)
      } catch {
        Write-WydLogRecuperacao -SessionId $SessionId -Mensagem ("stop falhou: " + [string]$_.Exception.Message)
      }
    }
    $peerPid = 0
    if ($estado -and $estado.peer_pid) { $peerPid = [int]$estado.peer_pid }
    Stop-WydProcessosAutomacao -ClientDir $ClientDir -PeerPid $peerPid
  }

  $rest = Restore-WydEstadoCliente -ClientDir $ClientDir -SessionDir $sessionDir -CaptureRoot $CaptureRoot

  $sessaoFinal = 'inexistente'
  if ($temSessao) {
    $fichaAgora = Test-Path -LiteralPath (Join-Path $sessionDir 'ficha.md')
    if ($fichaAgora) {
      $sessaoFinal = 'fechada'
    } else {
      $temConteudo = ($null -ne $estado) -or (Test-Path -LiteralPath (Join-Path $sessionDir 'originais\sha256.txt')) -or (Test-Path -LiteralPath (Join-Path $sessionDir 'capture.wydcap'))
      if ($temConteudo) {
        $raizInc = Get-WydSessoesIncompletasRoot -CaptureRoot $CaptureRoot
        try {
          if (-not (Test-Path -LiteralPath $raizInc)) { New-Item -ItemType Directory -Path $raizInc -Force | Out-Null }
          $destino = Join-Path $raizInc $SessionId
          if (Test-Path -LiteralPath $destino) { $destino = $destino + '-' + (Get-Date -Format 'yyyyMMdd-HHmmss') }
          Move-Item -LiteralPath $sessionDir -Destination $destino -Force -ErrorAction Stop
          $sessaoFinal = 'movida=' + $destino
        } catch {
          $sessaoFinal = 'falha_mover: ' + [string]$_.Exception.Message
        }
      } else {
        $sessaoFinal = 'sem_estado'
      }
    }
  }

  $processosLimpos = (-not (Test-WydProcesso 'WYD')) -and (-not (Test-WydProcesso 'WYDLauncher')) -and (-not (Test-WydProcesso 'wyd-capture-endpoint')) -and (-not (Test-WydProcesso 'wyd-peer-a1'))
  $resultado = [pscustomobject]@{
    Ok = ($rest.Ok -and $processosLimpos)
    SessionId = $SessionId
    Motivo = $Motivo
    WydOriginal = $rest.WydOriginal
    ServerlistOriginal = $rest.ServerlistOriginal
    SnOriginal = $rest.SnOriginal
    ProcessosLimpos = $processosLimpos
    SessaoFinal = $sessaoFinal
    ClientDir = $ClientDir
  }
  Write-WydLogRecuperacao -SessionId $SessionId -Mensagem ("fim ok=$($resultado.Ok) wyd=$($resultado.WydOriginal) serverlist=$($resultado.ServerlistOriginal) sn=$($resultado.SnOriginal) processos=$processosLimpos sessao=$sessaoFinal")
  return $resultado
}

function Invoke-WydRecuperacaoPendente {
  # Antes de iniciar uma sessao nova: recupera sessoes sem ficha que nao tem ECAP
  # vivo e garante os originais quando nenhum cliente/ECAP esta ativo.
  param([string]$CaptureRoot = '', [string]$ClientDir = '', [string]$BinDir = '')
  if (-not $CaptureRoot) { $CaptureRoot = Get-WydCaptureRootPadrao }
  if (-not $ClientDir) { $ClientDir = Get-WydClientDir }
  if (-not $BinDir) { $BinDir = Get-WydBinDir }
  $recuperadas = @()
  $ecapAtivo = Test-WydProcesso 'wyd-capture-endpoint'
  if (Test-Path -LiteralPath $CaptureRoot) {
    $dirs = @(Get-ChildItem -LiteralPath $CaptureRoot -Directory -ErrorAction SilentlyContinue)
    foreach ($d in $dirs) {
      if (Test-Path -LiteralPath (Join-Path $d.FullName 'ficha.md')) { continue }
      $estado = Read-WydCliState -SessionDir $d.FullName
      $temConteudo = ($null -ne $estado) -or (Test-Path -LiteralPath (Join-Path $d.FullName 'originais\sha256.txt')) -or (Test-Path -LiteralPath (Join-Path $d.FullName 'capture.wydcap'))
      if (-not $temConteudo) { continue }
      $ativo = $false
      if ($ecapAtivo -and $null -ne $estado -and $estado.pid) {
        if (Get-Process -Id ([int]$estado.pid) -ErrorAction SilentlyContinue) { $ativo = $true }
      }
      if ($ativo) { continue }
      $recuperadas += (Invoke-WydRecuperacaoSessao -SessionId $d.Name -CaptureRoot $CaptureRoot -ClientDir $ClientDir -BinDir $BinDir -Motivo 'inicio')
    }
  }
  $processosAtivos = (Test-WydProcesso 'wyd-capture-endpoint') -or (Test-WydProcesso 'WYD') -or (Test-WydProcesso 'WYDLauncher')
  if ($processosAtivos) {
    $estadoFinal = Get-WydEstadoCliente -ClientDir $ClientDir
  } else {
    $estadoFinal = Restore-WydEstadoCliente -ClientDir $ClientDir -SessionDir '' -CaptureRoot $CaptureRoot
  }
  return [pscustomobject]@{ Recuperadas = @($recuperadas); Estado = $estadoFinal }
}

function Stop-WydProcessoPorNome {
  param([Parameter(Mandatory = $true)][string]$Nome)
  foreach ($p in @(Get-Process -Name $Nome -ErrorAction SilentlyContinue)) {
    try { $p | Stop-Process -Force -ErrorAction SilentlyContinue } catch {}
  }
}

function Get-WydEcapPidSessao {
  param([string]$SessionDir)
  if (-not $SessionDir) { return 0 }
  $estado = Read-WydCliState -SessionDir $SessionDir
  if ($estado -and $estado.pid) { return [int]$estado.pid }
  return 0
}

function Invoke-WydRecuperacaoEstado {
  # Le um estado JSON de execucao ativa (sessao_a/cliente_dir_a e opcional *_b),
  # encerra clientes/ECAP/CLI, fecha as capturas, restaura os originais e para
  # o relay dev-only quando pedido. Retorna os resultados para o chamador imprimir.
  param(
    [Parameter(Mandatory = $true)]$Estado,
    [Parameter(Mandatory = $true)][object[]]$Sessoes,
    [switch]$PararRelay
  )
  $captureRoot = [string]$Estado.capture_root
  $binDir = [string]$Estado.bin_dir
  if (-not $binDir) { $binDir = Get-WydBinDir }
  if (-not $captureRoot) { $captureRoot = Get-WydCaptureRootPadrao }
  $cli = Join-Path $binDir 'wyd-captura.exe'

  foreach ($nomeProc in @('WYD', 'WYDLauncher')) { Stop-WydProcessoPorNome -Nome $nomeProc }
  Start-Sleep -Milliseconds 500

  $resultados = @()
  $tudoOk = $true
  foreach ($s in $Sessoes) {
    $okSessao = $true
    $sessionDir = ''
    if ($s.Sessao) { $sessionDir = Join-Path $captureRoot $s.Sessao }
    if ($s.Sessao -and (Test-Path -LiteralPath $sessionDir)) {
      $pidEcap = Get-WydEcapPidSessao -SessionDir $sessionDir
      $procEcap = if ($pidEcap -gt 0) { Get-Process -Id $pidEcap -ErrorAction SilentlyContinue } else { $null }
      if ($procEcap -and $procEcap.ProcessName -eq 'wyd-capture-endpoint') {
        if (Test-Path -LiteralPath $cli) {
          $outLog = Join-Path (Get-WydLogsRoot) ($s.Sessao + '.recuperar.stop.out.log')
          $errLog = Join-Path (Get-WydLogsRoot) ($s.Sessao + '.recuperar.stop.err.log')
          $argTexto = @('stop', '--capture-root', ('"' + $captureRoot + '"'), '--session-id', ('"' + $s.Sessao + '"')) -join ' '
          try {
            $sp = Start-Process -FilePath $cli -ArgumentList $argTexto -PassThru -WindowStyle Hidden -RedirectStandardOutput $outLog -RedirectStandardError $errLog
            $fimSp = (Get-Date).AddSeconds(4)
            while (-not $sp.HasExited -and (Get-Date) -lt $fimSp) { Start-Sleep -Milliseconds 150 }
            if (-not $sp.HasExited) { try { $sp | Stop-Process -Force -ErrorAction SilentlyContinue } catch {} }
          } catch {}
        }
        $procEcap = Get-Process -Id $pidEcap -ErrorAction SilentlyContinue
        if ($procEcap -and $procEcap.ProcessName -eq 'wyd-capture-endpoint') {
          try { Stop-Process -Id $pidEcap -Force -ErrorAction SilentlyContinue } catch {}
        }
      }
      if (Test-Path -LiteralPath $cli) {
        try { & $cli stop --capture-root $captureRoot --session-id $s.Sessao 2>&1 | Out-Null } catch {}
      }
      try {
        $r = Restore-WydEstadoCliente -ClientDir $s.ClienteDir -SessionDir $sessionDir -CaptureRoot $captureRoot
        if (-not $r.Ok) { $okSessao = $false }
      } catch { $okSessao = $false }
    } elseif ($s.ClienteDir) {
      try {
        $r = Restore-WydEstadoCliente -ClientDir $s.ClienteDir -SessionDir '' -CaptureRoot $captureRoot
        if (-not $r.Ok) { $okSessao = $false }
      } catch { $okSessao = $false }
    }
    $est = $null
    if ($s.ClienteDir) {
      try { $est = Get-WydEstadoCliente -ClientDir $s.ClienteDir } catch { $est = $null }
    }
    $arquivosOk = [bool]($est -and $est.Ok)
    if (-not $arquivosOk) { $okSessao = $false; $tudoOk = $false }
    $resultados += [pscustomobject]@{ Nome = $s.Nome; Sessao = $s.Sessao; Ok = $okSessao; Arquivos = $arquivosOk }
  }

  foreach ($nomeProc in @('wyd-capture-endpoint', 'WYD', 'WYDLauncher', 'wyd-captura')) {
    Stop-WydProcessoPorNome -Nome $nomeProc
  }
  Start-Sleep -Milliseconds 300

  $relayParado = $false
  if ($PararRelay) {
    try {
      $cmdRelay = 'p=$(cat /tmp/relay-restart.pid 2>/dev/null); if [ -n $p ]; then kill $p 2>/dev/null || true; sleep 0.3; fi; rm -f /tmp/relay-restart.pid; if [ -n $p ] && ps -p $p -o args= 2>/dev/null | grep -q relay_restart.py; then echo falhou; else echo ok; fi'
      $saidaRelay = & wsl.exe -e sh -c $cmdRelay 2>$null
      $relayParado = [bool]($saidaRelay -match 'ok')
    } catch { $relayParado = $false }
    if (-not $relayParado) { $tudoOk = $false }
  }

  $restantes = 0
  foreach ($nomeProc in @('WYD', 'WYDLauncher', 'wyd-capture-endpoint', 'wyd-captura')) {
    $restantes += @(Get-Process -Name $nomeProc -ErrorAction SilentlyContinue).Count
  }
  if ($restantes -gt 0) { $tudoOk = $false }

  return [pscustomobject]@{
    Resultados         = $resultados
    Ok                 = $tudoOk
    ProcessosRestantes = $restantes
    RelayParado        = $relayParado
  }
}

# ---------------------------------------------------------------------------
# Sessao de captura (start/guarda) e encerramento
# ---------------------------------------------------------------------------

function Start-WydSessaoCaptura {
  param(
    [string]$SessionId = '',
    [string]$Scenario = 'F-login',
    [string]$CaptureRoot = '',
    [string]$ClientDir = '',
    [string]$BinDir = '',
    [string]$Peer = '127.0.0.1:18281',
    [string]$Listen = '127.0.0.1:8281',
    [string]$Operator = 'Automacao Dev'
  )
  if (-not $SessionId) { $SessionId = 'auto-' + (Get-Date -Format 'yyyyMMdd-HHmmss') }
  if (-not $CaptureRoot) { $CaptureRoot = Get-WydCaptureRootPadrao }
  if (-not $ClientDir) { $ClientDir = Get-WydClientDir }
  if (-not $BinDir) { $BinDir = Get-WydBinDir }
  $cli = Join-Path $BinDir 'wyd-captura.exe'
  $ecap = Join-Path $BinDir 'wyd-capture-endpoint.exe'
  if (-not (Test-Path -LiteralPath $cli)) { throw "CLI ausente: $cli" }
  if (-not (Test-Path -LiteralPath $ecap)) { throw "ECAP ausente: $ecap" }
  if (-not (Test-WydServidor)) { throw 'wyd-server nao respondeu em http://127.0.0.1:17101/health' }

  # Recupera restos de execucao interrompida e guarda os originais antes de adaptar.
  [void](Invoke-WydRecuperacaoPendente -CaptureRoot $CaptureRoot -ClientDir $ClientDir -BinDir $BinDir)
  if (-not (Backup-WydOriginais -ClientDir $ClientDir)) {
    throw "originais do cliente indisponiveis ou corrompidos em $ClientDir; recupere antes de iniciar"
  }

  if (Test-WydProcesso 'WYD') { throw 'WYD.exe ja esta aberto; feche antes' }
  if (Test-WydProcesso 'WYDLauncher') { throw 'WYDLauncher.exe ja esta aberto; feche antes' }
  if (Test-WydProcesso 'wyd-capture-endpoint') { throw 'ECAP anterior ainda ativo; pare a sessao antes' }

  $sessionDir = Join-Path $CaptureRoot $SessionId
  if (Test-Path -LiteralPath (Join-Path $sessionDir 'capture.wydcap')) {
    throw "sessao ja existe com captura: $sessionDir"
  }
  $logDir = Get-WydLogsRoot
  if (-not (Test-Path -LiteralPath $logDir)) { New-Item -ItemType Directory -Path $logDir -Force | Out-Null }
  $outLog = Join-Path $logDir ($SessionId + '.start.out.log')
  $errLog = Join-Path $logDir ($SessionId + '.start.err.log')
  $env:WYD_CAPTURE_SEM_CLIENTE_SECS = '600'
  $env:WYD_CAPTURE_MAX_SESSAO_SECS = '1800'
  $env:WYD_CAPTURE_OCIOSO_SECS = '300'

  $cliArgs = @(
    'start', '--scenario', $Scenario,
    '--client', (Join-Path $ClientDir 'WYD.exe'),
    '--client-dir', $ClientDir,
    '--adapter', 'serverlist-7662',
    '--listen', $Listen,
    '--peer', $Peer,
    '--capture-root', $CaptureRoot,
    '--session-id', $SessionId,
    '--ecap', $ecap,
    '--operator', $Operator
  )
  $quoted = @()
  foreach ($a in $cliArgs) { $quoted += ('"' + ([string]$a).Replace('"', '\"') + '"') }

  [void](Start-WydGuarda -SessionId $SessionId -CaptureRoot $CaptureRoot -ClientDir $ClientDir -BinDir $BinDir)
  try {
    $proc = Start-Process -FilePath $cli -ArgumentList ($quoted -join ' ') -PassThru -WindowStyle Hidden -RedirectStandardOutput $outLog -RedirectStandardError $errLog

    $events = Join-Path $sessionDir 'events.jsonl'
    $fim = (Get-Date).AddSeconds(20)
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
    if (-not $pronto) { throw "sessao nao ficou ready em 20s: $SessionId" }

    $readyLine = Get-Content -LiteralPath $events | Where-Object { $_ -match '"event"\s*:\s*"ready"' } | Select-Object -First 1
    $ready = $readyLine | ConvertFrom-Json
    $sessao = [pscustomobject]@{
      SessionId  = $SessionId
      SessionDir = $sessionDir
      CaptureRoot = $CaptureRoot
      Capture    = $ready.capture
      Control    = $ready.control
      Listen     = $ready.listen
      StartProc  = $proc
      StartOut   = $outLog
      StartErr   = $errLog
    }
    return $sessao
  } catch {
    $temMudanca = (Test-Path -LiteralPath (Join-Path $sessionDir 'cli-state.json')) -or (Test-Path -LiteralPath (Join-Path $sessionDir 'originais\sha256.txt'))
    if ($temMudanca) {
      try { [void](Invoke-WydRecuperacaoSessao -SessionId $SessionId -CaptureRoot $CaptureRoot -ClientDir $ClientDir -BinDir $BinDir -Motivo 'falha_inicio') } catch {}
    }
    Stop-WydGuarda -SessionId $SessionId
    throw
  }
}

function Invoke-WydMarca {
  # Registra uma marca de operador na captura (ex.: credencial-enviada, handshake_end).
  param(
    [Parameter(Mandatory = $true)]$Sessao,
    [Parameter(Mandatory = $true)][string]$Nome,
    [string]$BinDir = ''
  )
  if (-not $BinDir) { $BinDir = Get-WydBinDir }
  $cli = Join-Path $BinDir 'wyd-captura.exe'
  $saida = & $cli mark $Nome --capture-root $Sessao.CaptureRoot --session-id $Sessao.SessionId 2>&1
  $exit = $LASTEXITCODE
  $texto = (@($saida | ForEach-Object { [string]$_ }) -join ' ')
  if ($exit -ne 0 -or $texto -notmatch '"event"\s*:\s*"ok"') {
    throw "falha ao marcar $Nome na captura (exit $exit): $texto"
  }
  return $true
}

function Test-WydEventoNaSessao {
  param([Parameter(Mandatory = $true)][string]$SessionDir, [Parameter(Mandatory = $true)][string]$Padrao)
  $events = Join-Path $SessionDir 'events.jsonl'
  if (-not (Test-Path -LiteralPath $events)) { return $false }
  try {
    $conteudo = Get-Content -LiteralPath $events -Raw -ErrorAction SilentlyContinue
    return [bool]($conteudo -and $conteudo -match $Padrao)
  } catch { return $false }
}

function Stop-WydSessaoCaptura {
  # Encerra a sessao de captura com o fluxo validado: pede stop, fecha o cliente,
  # espera o ECAP sair, roda stop de novo para atualizar a ficha e confere
  # verify/restore. Funciona tambem quando a sessao ja terminou sozinha
  # (peer_eof/client_eof): nesse caso so fecha o cliente e atualiza a ficha.
  param(
    [Parameter(Mandatory = $true)][string]$SessionId,
    [string]$CaptureRoot = '',
    [string]$BinDir = '',
    [string]$ClientDir = '',
    [int]$TimeoutEcapSec = 12,
    [switch]$ManterGuarda
  )
  if (-not $CaptureRoot) { $CaptureRoot = Get-WydCaptureRootPadrao }
  if (-not $BinDir) { $BinDir = Get-WydBinDir }
  if (-not $ClientDir) { $ClientDir = Get-WydClientDir }
  $cli = Join-Path $BinDir 'wyd-captura.exe'
  $sessionDir = Join-Path $CaptureRoot $SessionId
  $logDir = Get-WydLogsRoot
  if (-not (Test-Path -LiteralPath $logDir)) { New-Item -ItemType Directory -Path $logDir -Force | Out-Null }

  $stopProc = $null
  if (Test-WydProcesso 'wyd-capture-endpoint') {
    $jaFechou = (Test-WydEventoNaSessao -SessionDir $sessionDir -Padrao '"event"\s*:\s*"closed"')
    if (-not $jaFechou) {
      $stopOut = Join-Path $logDir ($SessionId + '.stop1.out.log')
      $stopErr = Join-Path $logDir ($SessionId + '.stop1.err.log')
      $stopProc = Start-Process -FilePath $cli -ArgumentList @('stop', '--capture-root', $CaptureRoot, '--session-id', $SessionId) -PassThru -WindowStyle Hidden -RedirectStandardOutput $stopOut -RedirectStandardError $stopErr
      $fimStop = (Get-Date).AddSeconds(3)
      do {
        Start-Sleep -Milliseconds 150
        if (Test-WydEventoNaSessao -SessionDir $sessionDir -Padrao '"event"\s*:\s*"stopping"') { break }
      } while ((Get-Date) -lt $fimStop)
    }
  }

  # Fecha o cliente (e o launcher); o auxiliar restaura o WYD.exe.
  Close-WydCliente -ClientDir $ClientDir

  # Espera o ECAP sair.
  $fim = (Get-Date).AddSeconds($TimeoutEcapSec)
  while ((Test-WydProcesso 'wyd-capture-endpoint') -and (Get-Date) -lt $fim) { Start-Sleep -Milliseconds 200 }

  if ($stopProc) {
    $fimProc = (Get-Date).AddSeconds(2)
    while (-not $stopProc.HasExited -and (Get-Date) -lt $fimProc) { Start-Sleep -Milliseconds 100 }
    if (-not $stopProc.HasExited) { try { $stopProc | Stop-Process -Force -ErrorAction SilentlyContinue } catch {} }
  }

  # Fecha launcher remanescente.
  $l = Get-Process -Name 'WYDLauncher' -ErrorAction SilentlyContinue
  if ($l) { $l | Stop-Process -Force -ErrorAction SilentlyContinue }

  # Garante WYD.exe/serverlist.bin/sn.bin originais mesmo se o auxiliar do
  # launcher nao voltou (ex.: recuperacao depois de kill) antes do stop final.
  try { [void](Restore-WydEstadoCliente -ClientDir $ClientDir -SessionDir $sessionDir -CaptureRoot $CaptureRoot) } catch {}

  # stop final: atualiza a ficha (client_changed=false) e restaura arquivos.
  $finalOut = @()
  $finalExit = 0
  try {
    $finalOut = & $cli stop --capture-root $CaptureRoot --session-id $SessionId 2>&1
    $finalExit = $LASTEXITCODE
  } catch {
    $finalOut = @([string]$_)
    $finalExit = 1
  }

  $verifyExit = -1
  $verifyOut = @()
  $restoreExit = -1
  $restoreOut = @()
  if (Test-Path -LiteralPath (Join-Path $sessionDir 'capture.wydcap')) {
    try {
      $verifyOut = & $cli verify --capture-root $CaptureRoot --session-id $SessionId 2>&1
      $verifyExit = $LASTEXITCODE
      $restoreOut = & $cli restore --capture-root $CaptureRoot --session-id $SessionId 2>&1
      $restoreExit = $LASTEXITCODE
    } catch {
      $verifyExit = 1
    }
  }

  $ficha = Get-WydFicha -SessionDir $sessionDir
  $hashes = Get-WydEstadoCliente -ClientDir $ClientDir

  $resultado = [pscustomobject]@{
    SessionId          = $SessionId
    SessionDir         = $sessionDir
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
    ClienteHash        = $hashes.ClienteHash
    EcapAtivo          = (Test-WydProcesso 'wyd-capture-endpoint')
    WydAtivo           = (Test-WydProcesso 'WYD')
  }
  if (-not $ManterGuarda) { Stop-WydGuarda -SessionId $SessionId }
  return $resultado
}

# ---------------------------------------------------------------------------
# Evidencias e relatorio
# ---------------------------------------------------------------------------

function Write-WydRelatorio {
  param(
    [Parameter(Mandatory = $true)][string]$Caminho,
    [Parameter(Mandatory = $true)][string]$Titulo,
    [Parameter(Mandatory = $true)]$Linhas,
    [string]$Resumo = ''
  )
  $dir = Split-Path -Parent $Caminho
  if ($dir -and -not (Test-Path -LiteralPath $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
  $cab = @('# ' + $Titulo, '')
  if ($Resumo) { $cab += $Resumo; $cab += '' }
  $texto = (($cab + $Linhas) -join "`n")
  Set-Content -LiteralPath $Caminho -Value $texto -Encoding UTF8
  return $Caminho
}

function New-WydResultado {
  param(
    [string]$Id, [string]$Nome, [string]$Esperado, [string]$Observado,
    [ValidateSet('PASS', 'FALHA', 'LIMITE', 'BLOQUEADO', 'NAO_EXECUTADO')][string]$Status,
    [string]$Evidencia = ''
  )
  return [pscustomobject]@{
    Id = $Id; Nome = $Nome; Esperado = $Esperado; Observado = $Observado; Status = $Status; Evidencia = $Evidencia
  }
}
