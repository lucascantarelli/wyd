from pathlib import Path

import pytest
from pydantic import ValidationError

from wyd_automacao.dominio.manifesto import (
    ArtefatoManifesto,
    Manifesto,
    normalizar_caminho,
    sha256_de_bytes,
)

FIXTURES = Path(__file__).resolve().parents[1] / "fixtures"


def test_sha256_de_bytes_vazio_e_conhecido() -> None:
    assert sha256_de_bytes(b"") == (
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    )
    assert len(sha256_de_bytes(b"abc")) == 64


def test_normalizar_caminho() -> None:
    assert normalizar_caminho("cliente-a\\ficha.md") == "cliente-a/ficha.md"
    assert normalizar_caminho(" ./a//b/./c ") == "a/b/c"


@pytest.mark.parametrize(
    "caminho",
    ["", "   ", "/abs/a", "C:\\x\\y", "a/../b", "..", "."],
)
def test_normalizar_caminho_recusa_invalido(caminho: str) -> None:
    with pytest.raises(ValueError):
        normalizar_caminho(caminho)


def test_artefato_de_bytes_e_confere() -> None:
    artefato = ArtefatoManifesto.de_bytes("sub\\arquivo.txt", b"conteudo")
    assert artefato.caminho == "sub/arquivo.txt"
    assert artefato.tamanho == len(b"conteudo")
    assert artefato.sha256 == sha256_de_bytes(b"conteudo")
    assert artefato.confere(b"conteudo") is True
    assert artefato.confere(b"outro") is False
    assert artefato.confere(b"conteudo-maior") is False


def test_artefato_recusa_campos_invalidos() -> None:
    with pytest.raises(ValidationError):
        ArtefatoManifesto(caminho="a", sha256="A" * 64, tamanho=0)
    with pytest.raises(ValidationError):
        ArtefatoManifesto(caminho="a", sha256="a" * 63, tamanho=0)
    with pytest.raises(ValidationError):
        ArtefatoManifesto(caminho="a", sha256="a" * 64, tamanho=-1)
    with pytest.raises(ValidationError):
        ArtefatoManifesto.model_validate(
            {"caminho": "a", "sha256": "a" * 64, "tamanho": 0, "extra": 1}
        )


def test_manifesto_de_arquivos_ordenado_e_consultas() -> None:
    manifesto = Manifesto.de_arquivos(
        run_id="run-1",
        gerado_em_utc="2026-12-23T20:41:24Z",
        arquivos=[("b.txt", b"b"), ("a\\a.txt", b"a")],
    )
    assert [a.caminho for a in manifesto.artefatos] == ["a/a.txt", "b.txt"]
    assert manifesto.artefato("a\\a.txt") == manifesto.artefatos[0]
    assert manifesto.artefato("nao-existe") is None
    assert manifesto.conferir({"a/a.txt": b"a", "b.txt": b"b"}) == ()
    assert manifesto.conferir({"a/a.txt": b"a"}) == ("b.txt",)
    assert manifesto.conferir({"a/a.txt": b"x", "b.txt": b"b"}) == ("a/a.txt",)


def test_manifesto_json_roundtrip() -> None:
    manifesto = Manifesto.de_arquivos(
        run_id="run-1",
        gerado_em_utc="2026-12-23T20:41:24Z",
        arquivos=[("a.txt", b"a")],
    )
    texto = manifesto.para_json()
    assert "a.txt" in texto
    assert Manifesto.de_json(texto) == manifesto
    assert Manifesto.de_json("\ufeff" + texto) == manifesto


def test_manifesto_ordena_artefatos_de_json_fora_de_ordem() -> None:
    primeiro = ArtefatoManifesto.de_bytes("a.txt", b"a")
    segundo = ArtefatoManifesto.de_bytes("b.txt", b"b")
    texto = (
        '{"run_id":"run-1","gerado_em_utc":"2026-12-23T20:41:24Z",'
        '"artefatos":['
        f'{{"caminho":"{segundo.caminho}","sha256":"{segundo.sha256}",'
        f'"tamanho":{segundo.tamanho}}},'
        f'{{"caminho":"{primeiro.caminho}","sha256":"{primeiro.sha256}",'
        f'"tamanho":{primeiro.tamanho}}}'
        "]}"
    )
    manifesto = Manifesto.de_json(texto)
    assert [item.caminho for item in manifesto.artefatos] == ["a.txt", "b.txt"]


def test_manifesto_recusa_duplicados_e_campos_invalidos() -> None:
    artefato = ArtefatoManifesto.de_bytes("a.txt", b"a")
    with pytest.raises(ValidationError, match="duplicados"):
        Manifesto(
            run_id="run-1",
            gerado_em_utc="2026-12-23T20:41:24Z",
            artefatos=(artefato, artefato),
        )
    with pytest.raises(ValidationError):
        Manifesto(run_id=" run", gerado_em_utc="2026-12-23T20:41:24Z")
    with pytest.raises(ValidationError):
        Manifesto(run_id="run", gerado_em_utc="2026-12-23T20:41:24")
    with pytest.raises(ValidationError):
        Manifesto(run_id="run", gerado_em_utc="2026-12-23T20:41:24Z", versao=0)
    with pytest.raises(ValidationError):
        Manifesto.model_validate(
            {"run_id": "run", "gerado_em_utc": "2026-12-23T20:41:24Z", "extra": 1}
        )
    with pytest.raises(ValidationError):
        Manifesto.de_json("{invalido}")


def test_manifesto_do_fixture_20261223_confere_arquivos() -> None:
    texto = (FIXTURES / "manifesto-evidencia-20261223.json").read_text(encoding="utf-8")
    manifesto = Manifesto.de_json(texto)
    assert manifesto.run_id == "recuperacao-interrupcao-20261223-204124"
    assert manifesto.gerado_em_utc == "2026-12-23T20:41:24Z"
    nomes = [artefato.caminho for artefato in manifesto.artefatos]
    assert nomes == [
        "estado-restart-ativa-20261223.json",
        "ficha-restart-d4-152824-20261223.md",
        "log-servidor-20261223.log",
    ]
    arquivos = {nome: (FIXTURES / nome).read_bytes() for nome in nomes}
    assert manifesto.conferir(arquivos) == ()
    assert manifesto.conferir({"estado-restart-ativa-20261223.json": b"x"}) == tuple(nomes)
