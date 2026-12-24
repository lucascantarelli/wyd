import re
from pathlib import Path

from wyd_automacao.dominio.casos_login import (
    CASOS_LOGIN,
    CASOS_POR_ID,
    casos_do_conjunto,
)

RAIZ = Path(__file__).resolve().parents[2]
LEGADO = RAIZ / "client" / "login" / "testes-login.ps1"


def _ids_do_legado() -> set[str]:
    texto = LEGADO.read_text(encoding="utf-8")
    estaticos = set(re.findall(r"Add-Resultado -Id '([A-Z0-9-]+)'", texto))
    mensagens = set(re.findall(r"Validar-Mensagem [^\n]*?-Id '([A-Z0-9-]+)'", texto))
    id_testes = set(re.findall(r"-IdTeste '([A-Z0-9-]+)'", texto))
    id_tec = set(re.findall(r"-IdTec '([A-Z0-9-]+)'", texto))
    stop_ctx = set(re.findall(r"Stop-Ctx -Ctx \$ctx -Id '([A-Z0-9-]+)'", texto))
    recusas_dinamicas = {f"REC-0{n}{sufixo}" for n in (1, 3) for sufixo in ("A", "S", "B", "TEC")}
    return estaticos | mensagens | id_testes | id_tec | stop_ctx | recusas_dinamicas


def test_catalogo_python_cobre_todos_os_ids_do_testes_login_ps1() -> None:
    ids_legado = _ids_do_legado()
    ids_python = {caso.id for caso in CASOS_LOGIN}
    assert len(ids_legado) == 56
    assert ids_python == ids_legado


def test_catalogo_python_copia_nome_e_esperado_do_legado() -> None:
    texto = LEGADO.read_text(encoding="utf-8")
    padroes = (
        re.compile(
            r"Add-Resultado\s+-Id\s+'([A-Z0-9-]+)'\s+-Nome\s+'([^']*)'\s+-Esperado\s+'([^']*)'",
            re.DOTALL,
        ),
        re.compile(
            r"Validar-Mensagem\s+-Ctx\s+\$ctx\s+-Id\s+'([A-Z0-9-]+)'"
            r"\s+-Nome\s+'([^']*)'\s+-Esperado\s+'([^']*)'",
            re.DOTALL,
        ),
        re.compile(
            r"-IdTeste\s+'([A-Z0-9-]+)'\s+-NomeTeste\s+'([^']*)'\s+-Esperado\s+'([^']*)'",
            re.DOTALL,
        ),
    )
    achados: dict[str, tuple[str, str]] = {}
    for padrao in padroes:
        for m in padrao.finditer(texto):
            achados.setdefault(m.group(1), (m.group(2), m.group(3)))
    assert len(achados) >= 40
    for caso_id, (nome, esperado) in achados.items():
        caso = CASOS_POR_ID[caso_id]
        assert caso.nome == nome
        assert caso.esperado == esperado


def test_catalogo_python_mantem_contagens_por_conjunto() -> None:
    assert len(casos_do_conjunto("ui")) == 19
    assert len(casos_do_conjunto("recusas")) == 8
    assert len(casos_do_conjunto("pin")) == 19
    assert len(casos_do_conjunto("pin", troca_pin=True)) == 23
    assert len(casos_do_conjunto("criacao")) == 6
    assert len(casos_do_conjunto("todos")) == 52
    assert len(casos_do_conjunto("todos", troca_pin=True)) == 56
