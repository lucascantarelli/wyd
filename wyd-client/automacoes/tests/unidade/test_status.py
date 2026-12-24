import json
from pathlib import Path

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.aplicacao.status import consultar_status_captura
from wyd_automacao.dominio.recuperacao import PidfileRelay

FIXTURES = Path(__file__).resolve().parents[1] / "fixtures"


class ControleRelayFalso:
    def __init__(self, estado: PidfileRelay) -> None:
        self.estado = estado

    def consultar_pidfile(self, pidfile: Path) -> PidfileRelay:
        _ = pidfile
        return self.estado

    def parar(self, pidfile: Path) -> bool:
        _ = pidfile
        return True


def test_status_vazio(tmp_path: Path) -> None:
    pidfile = tmp_path / "relay.pid"
    status = consultar_status_captura(
        arquivos=ArquivosSistema(),
        relay=ControleRelayFalso(PidfileRelay(str(pidfile), False, None, False)),
        logs_dir=tmp_path,
        pidfile=pidfile,
    )
    assert [fluxo.fluxo for fluxo in status.fluxos] == ["restart", "visibilidade"]
    assert all(not fluxo.presente for fluxo in status.fluxos)
    assert status.relay.presente is False
    dados = status.para_dict()
    assert json.loads(json.dumps(dados))["relay"]["vivo"] is False


def test_status_le_estado_valido_e_ilegivel(tmp_path: Path) -> None:
    logs = tmp_path / "logs"
    logs.mkdir()
    restart = (FIXTURES / "estado-restart-ativa-20261223.json").read_text(encoding="utf-8")
    (logs / "restart-ativa.json").write_text(restart, encoding="utf-8")
    (logs / "visibilidade-ativa.json").write_text("{quebrado", encoding="utf-8")
    pidfile = tmp_path / "relay.pid"
    status = consultar_status_captura(
        arquivos=ArquivosSistema(),
        relay=ControleRelayFalso(PidfileRelay(str(pidfile), True, 77, True)),
        logs_dir=logs,
        pidfile=pidfile,
    )
    restart_status, visibilidade_status = status.fluxos
    assert restart_status.presente and restart_status.valido
    assert restart_status.inicio_utc == "2026-12-23T20:41:24Z"
    assert [(s.nome, s.sessao) for s in restart_status.sessoes] == [("A", "restart-auto-204124-a")]
    assert visibilidade_status.presente and not visibilidade_status.valido
    assert visibilidade_status.erro
    assert status.relay.presente and status.relay.pid == 77 and status.relay.vivo
    dados = status.para_dict()
    assert isinstance(dados["fluxos"], list)
