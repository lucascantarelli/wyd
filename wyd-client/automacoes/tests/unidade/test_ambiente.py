from pathlib import Path

import pytest

from wyd_automacao.adaptadores.config import ambiente


def test_evidencias_root_usa_override_e_local_appdata(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("WYD_EVIDENCIAS_ROOT", str(tmp_path / "ev"))
    assert ambiente.evidencias_root() == tmp_path / "ev"
    monkeypatch.delenv("WYD_EVIDENCIAS_ROOT")
    monkeypatch.setenv("LOCALAPPDATA", str(tmp_path / "local"))
    assert ambiente.evidencias_root() == tmp_path / "local" / "WYD" / "automacoes" / "evidencias"
