from datetime import UTC, date, datetime, timedelta
from pathlib import Path

from wyd_ops.gate.checks import frescor
from wyd_ops.gate.workspace import Workspace


def _hoje() -> date:
    """Mesma referência do check: data em UTC, não no fuso local."""
    return datetime.now(UTC).date()


def _pauta(tmp_path: Path, data: str) -> Path:
    caminho = tmp_path / frescor.PAUTA
    caminho.parent.mkdir(parents=True)
    partes = [
        "# Pauta",
        "",
        "## 4.1 Frescor das premissas — grep datado (2026-12-06)",
        "",
        "| Item | Premissa | Frescor |",
        "|---|---|---|",
        f"| `P1` | não existe | ({data}) `grep -n x` = 0 |",
        "",
        "## 8.2 Árvore",
        "",
        "| Item | Premissa | Frescor |",
        "|---|---|---|",
        f"| `ORG-01` | não versionado | ({data}) `git ls-files x` = 0 |",
        "",
    ]
    for item in frescor.ITENS:
        partes += [f"### {item}", "", f"**Frescor ({data}):** `grep -n x` = 0", ""]
    caminho.write_text("\n".join(partes), encoding="utf-8")
    return caminho


def test_passa_com_data_de_hoje(tmp_path: Path) -> None:
    _pauta(tmp_path, _hoje().isoformat())
    resultado = frescor.run(Workspace(tmp_path))
    assert resultado.ok, resultado.problems


def test_reprova_item_sem_frescor(tmp_path: Path) -> None:
    caminho = _pauta(tmp_path, _hoje().isoformat())
    texto = caminho.read_text(encoding="utf-8").replace(
        "### LPRT-03\n\n**Frescor",
        "### LPRT-03\n\n**Sem frescor",
    )
    caminho.write_text(texto, encoding="utf-8")
    resultado = frescor.run(Workspace(tmp_path))
    assert not resultado.ok
    assert any("LPRT-03" in problema for problema in resultado.problems)


def test_reprova_data_vencida(tmp_path: Path) -> None:
    _pauta(tmp_path, (_hoje() - timedelta(days=31)).isoformat())
    resultado = frescor.run(Workspace(tmp_path))
    assert not resultado.ok
    assert any("dias" in problema for problema in resultado.problems)
