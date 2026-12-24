import re
from pathlib import Path

RAIZ = Path(__file__).resolve().parents[2]
LEGADO_FLUXO = RAIZ / "client" / "login" / "fluxo-login.ps1"
WRAPPER = RAIZ / "client" / "executar.sh"
FLUXO_PY = RAIZ / "src" / "wyd_automacao" / "aplicacao" / "fluxo_login.py"
SOMBRA_PY = RAIZ / "src" / "wyd_automacao" / "aplicacao" / "sombra.py"


def _chaves_resumo_legado() -> list[str]:
    texto = LEGADO_FLUXO.read_text(encoding="utf-8")
    bloco = re.search(r"\$resumo = \[ordered\]@\{(.*?)\n\}", texto, re.S)
    assert bloco is not None
    return re.findall(r"^\s*(\w+)\s*=", bloco.group(1), re.M)


def _chaves_resumo_python() -> list[str]:
    texto = FLUXO_PY.read_text(encoding="utf-8")
    bloco = re.search(r"resumo: dict\[str, Any\] = \{(.*?)\n    \}", texto, re.S)
    assert bloco is not None
    return re.findall(r'^\s*"(\w+)":', bloco.group(1), re.M)


def test_resumo_do_fluxo_python_tem_as_chaves_do_legado() -> None:
    legado = _chaves_resumo_legado()
    python = _chaves_resumo_python()
    assert len(legado) == 17
    assert len(python) == 17
    assert set(python) == set(legado)
    assert python == legado
    assert "ficha" in LEGADO_FLUXO.read_text(encoding="utf-8")
    assert "$resumo['duracao_s']" in LEGADO_FLUXO.read_text(encoding="utf-8")
    assert 'resumo["ficha"] = _ficha_dict(ficha)' in FLUXO_PY.read_text(encoding="utf-8")
    assert 'resumo["duracao_s"] = _duracao_s' in FLUXO_PY.read_text(encoding="utf-8")


def test_ficha_do_fluxo_python_tem_os_campos_do_legado() -> None:
    texto = FLUXO_PY.read_text(encoding="utf-8")
    for chave in (
        "Completa",
        "Motivo",
        "ClientChanged",
        "Registros",
        "BytesC2S",
        "BytesS2C",
        "ShaBruto",
    ):
        assert f'"{chave}":' in texto


def test_evidencias_e_marcas_do_fluxo_python_conferem_com_legado() -> None:
    legado = LEGADO_FLUXO.read_text(encoding="utf-8")
    python = FLUXO_PY.read_text(encoding="utf-8")
    evidencias_legado = set(re.findall(r"Salvar-Evidencia[^\n]*-Nome '([^']+)'", legado))
    evidencias_python = set(re.findall(r'salvar_evidencia\("([^"]+)"\)', python))
    assert evidencias_legado == evidencias_python
    assert "01-launcher" in evidencias_python
    assert "07-selecao-personagem" in evidencias_python
    assert "'erro-' + $etapaAtual" in legado
    assert 'f"erro-{etapa_atual}"' in python
    assert "05-pin.png" in legado
    assert 'evidencias / "05-pin.png"' in python
    assert "-Nome 'recusa'" in legado
    assert 'nome_evidencia="recusa"' in python
    marcas_legado = re.findall(r"Invoke-WydMarca -Sessao \$sessao -Nome '([^']+)'", legado)
    assert marcas_legado == ["credencial-enviada", "handshake_end", "resposta"]
    for marca in marcas_legado:
        assert f'"{marca}"' in python


def test_mensagens_de_erro_do_fluxo_python_conferem_com_legado() -> None:
    legado = LEGADO_FLUXO.read_text(encoding="utf-8")
    python = FLUXO_PY.read_text(encoding="utf-8")
    achados = re.findall(r"throw\s*\(?\s*(['\"])(.*?)\1", legado, re.S)
    assert len(achados) >= 4
    for _quote, mensagem in achados:
        prefixo = mensagem.split("$(")[0].strip()
        if not prefixo:
            continue
        if prefixo.endswith((".", ":")):
            assert prefixo in python, prefixo
        else:
            assert prefixo in python, prefixo
    for erro in re.findall(r"\$resumo\.erro = '([^']+)'", legado):
        assert erro in python, erro
    for linha in ('"RESULTADO"', '"CAPTURA"', 'f"EVIDENCIAS {evidencias}"'):
        assert linha in python
    assert "f\"ERRO {resumo['erro']}\"" in python


def test_executar_sh_corta_login_para_python_com_rollback() -> None:
    texto = WRAPPER.read_text(encoding="utf-8")
    assert 'executor="${WYD_AUTOMACAO_EXECUTOR:-}"' in texto
    assert 'if [[ "$script_rel" == "login/fluxo-login.ps1" ]]; then' in texto
    assert 'executor="python"' in texto
    assert 'executor="ps1"' in texto
    assert "ps1|python|sombra)" in texto
    assert "defina WYD_AUTOMACAO_PYTHON" in texto
    assert 'args_py=("login" "fluxo" "--client-dir" "$client_win")' in texto
    assert 'nome_param="${1,,}"' in texto
    for flag in (
        "-ate)",
        "-sessionid)",
        "-scenario)",
        "-captureroot)",
        "-evidenciasdir)",
        "-semsalvarevidencias)",
        "-usuario|-senha|-pin)",
    ):
        assert flag in texto, flag
    assert "credenciais por parametro nao sao aceitas no executor Python" in texto
    assert "sombra observar" in texto
    assert "--parada" in texto
    assert 'echo "SOMBRA $sombra_saida"' in texto
    assert 'powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$script_win" "$@"' in texto
    assert 'script_rel" != "login/fluxo-login.ps1"' in texto


def test_legado_do_fluxo_login_permanece_para_rollback() -> None:
    legado = LEGADO_FLUXO.read_text(encoding="utf-8")
    assert "param(" in legado
    assert "[switch]$SemSalvarEvidencias" in legado
    assert "Start-WydSessaoCaptura" in legado
    assert "Stop-WydSessaoCaptura" in legado
    assert "exit 2" in legado


def test_sombra_e_passiva_sem_entrada_ou_clique() -> None:
    texto = SOMBRA_PY.read_text(encoding="utf-8")
    corpo = texto.split('"""', 2)[2]
    for proibido in (
        "Entrada",
        "entrada",
        "clicar",
        "enviar_texto",
        "tecla",
        "executar_login",
        "subprocess",
    ):
        assert proibido not in corpo, proibido
    assert "eventos.jsonl" in corpo
    assert "resumo.json" in texto
    assert "arquivo_parada" in texto
