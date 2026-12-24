import hashlib
import re
from pathlib import Path

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.adaptadores.relogio import RelogioSistema
from wyd_automacao.dominio.validacao import validar_utc


def test_operacoes_de_arquivo_e_hash(tmp_path: Path) -> None:
    arquivos = ArquivosSistema()
    diretorio = tmp_path / "dir"
    assert not arquivos.existe(diretorio)
    diretorio.mkdir()
    assert arquivos.existe(diretorio)
    assert arquivos.eh_diretorio(diretorio)
    assert not arquivos.eh_arquivo(diretorio)
    assert arquivos.listar_diretorios(tmp_path) == (diretorio,)
    assert arquivos.listar_diretorios(tmp_path / "nao-existe") == ()

    arquivo = diretorio / "a.txt"
    arquivos.escrever_atomico(arquivo, "conteudo")
    assert arquivos.ler_texto(arquivo) == "conteudo"
    assert arquivos.eh_arquivo(arquivo)
    assert arquivos.hash_sha256(arquivo) == hashlib.sha256(b"conteudo").hexdigest()
    assert not list(diretorio.glob("*.tmp"))
    assert arquivos.hash_sha256(diretorio / "ausente") == ""
    assert arquivos.hash_sha256(diretorio) == ""

    copia = diretorio / "b.txt"
    arquivos.copiar(arquivo, copia)
    assert arquivos.ler_texto(copia) == "conteudo"
    movido = diretorio / "c.txt"
    arquivos.mover(copia, movido)
    assert not copia.exists()
    assert arquivos.ler_texto(movido) == "conteudo"
    arquivos.remover(movido)
    assert not movido.exists()
    arquivos.remover(movido)


def test_relogio_sistema_utc_com_milissegundos() -> None:
    relogio = RelogioSistema()
    instante = relogio.agora_utc()
    assert re.match(r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z$", instante)
    assert validar_utc(instante, "instante") == instante
    relogio.dormir(0.0)
