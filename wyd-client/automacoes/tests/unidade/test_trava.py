from pathlib import Path

import pytest

from wyd_automacao.adaptadores.trava import TravaArquivo, TravaOcupadaError


def test_trava_exclusiva_e_liberacao(tmp_path: Path) -> None:
    caminho = tmp_path / "sub" / "execucao.lock"
    primeira = TravaArquivo(caminho, '{"pid": 1}\n')
    primeira.adquirir()
    assert caminho.read_text(encoding="utf-8") == '{"pid": 1}\n'
    segunda = TravaArquivo(caminho, '{"pid": 2}\n')
    with pytest.raises(TravaOcupadaError):
        segunda.adquirir()
    primeira.liberar()
    with TravaArquivo(caminho, '{"pid": 3}\n') as terceira:
        assert terceira.caminho == caminho
        assert "3" in caminho.read_text(encoding="utf-8")
    assert caminho.read_text(encoding="utf-8") == ""


def test_trava_sem_conteudo_fica_vazia(tmp_path: Path) -> None:
    caminho = tmp_path / "execucao.lock"
    with TravaArquivo(caminho):
        assert caminho.read_text(encoding="utf-8") == ""
    with TravaArquivo(caminho):
        pass
