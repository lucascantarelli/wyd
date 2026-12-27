import json
import re
from pathlib import Path

RAIZ = Path(__file__).resolve().parents[2]
FIXTURES = RAIZ / "tests" / "fixtures"
LEGADO = json.loads((FIXTURES / "legado-paridade-f6.json").read_text(encoding="utf-8"))
FLUXO_PY = RAIZ / "src" / "wyd_automacao" / "aplicacao" / "fluxo_login.py"
SOMBRA_PY = RAIZ / "src" / "wyd_automacao" / "aplicacao" / "sombra.py"


def _chaves_resumo_python() -> list[str]:
    texto = FLUXO_PY.read_text(encoding="utf-8")
    bloco = re.search(r"resumo: dict\[str, Any\] = \{(.*?)\n    \}", texto, re.S)
    assert bloco is not None
    return re.findall(r'^\s*"(\w+)":', bloco.group(1), re.M)


def test_resumo_do_fluxo_python_tem_as_chaves_do_legado() -> None:
    legado = list(LEGADO["resumo_chaves"])
    python = _chaves_resumo_python()
    assert len(legado) == 17
    assert len(python) == 17
    assert set(python) == set(legado)
    assert python == legado
    assert LEGADO["ficha_no_resumo"] is True
    assert LEGADO["duracao_no_resumo"] is True
    texto = FLUXO_PY.read_text(encoding="utf-8")
    assert 'resumo["ficha"] = _ficha_dict(ficha)' in texto
    assert 'resumo["duracao_s"] = _duracao_s' in texto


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
    python = FLUXO_PY.read_text(encoding="utf-8")
    evidencias_python = set(re.findall(r'salvar_evidencia\("([^"]+)"\)', python))
    assert set(LEGADO["evidencias"]) == evidencias_python
    assert "01-launcher" in evidencias_python
    assert "07-selecao-personagem" in evidencias_python
    assert LEGADO["erro_etapa_atual"] is True
    assert 'f"erro-{etapa_atual}"' in python
    assert LEGADO["pin_png"] is True
    assert 'evidencias / "05-pin.png"' in python
    assert LEGADO["evidencia_recusa"] is True
    assert 'nome_evidencia="recusa"' in python
    assert LEGADO["marcas"] == ["credencial-enviada", "handshake_end", "resposta"]
    for marca in LEGADO["marcas"]:
        assert f'"{marca}"' in python


def test_mensagens_de_erro_do_fluxo_python_conferem_com_legado() -> None:
    python = FLUXO_PY.read_text(encoding="utf-8")
    assert len(LEGADO["mensagens_erro"]) >= 4
    for prefixo in LEGADO["mensagens_erro"]:
        assert prefixo in python, prefixo
    for erro in LEGADO["erros_resumo"]:
        assert erro in python, erro
    for linha in ('"RESULTADO"', '"CAPTURA"', 'f"EVIDENCIAS {evidencias}"'):
        assert linha in python
    assert "f\"ERRO {resumo['erro']}\"" in python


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
