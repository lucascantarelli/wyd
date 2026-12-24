from pathlib import Path

from wyd_automacao.dominio.estado import (
    interpretar_estado_cli,
    interpretar_estado_execucao,
)
from wyd_automacao.dominio.ficha import ler_ficha
from wyd_automacao.dominio.log import (
    ler_eventos_jsonl,
    ler_registros,
    linhas_desde,
    slot_em_cena,
    tem_pin_ok,
    tem_recusa,
    tem_status_proxying,
    tem_tolerado,
)
from wyd_automacao.dominio.manifesto import Manifesto

FIXTURES = Path(__file__).resolve().parents[1] / "fixtures"


def test_paridade_ficha_recusa_conta_001025() -> None:
    ficha = ler_ficha(
        (FIXTURES / "ficha-recusa-conta-001025-20261221.md").read_text(encoding="utf-8")
    )
    assert (
        ficha.completa,
        ficha.motivo,
        ficha.client_changed,
        ficha.registros,
        ficha.bytes_c2s,
        ficha.bytes_s2c,
        ficha.sha_bruto,
    ) == (False, "stop", False, 0, 0, 0, "")
    assert ficha.marcas == ("capture_start", "capture_stop")


def test_paridade_estado_e_cli_state_dos_fixtures() -> None:
    restart = interpretar_estado_execucao(
        (FIXTURES / "estado-restart-ativa-20261223.json").read_text(encoding="utf-8")
    )
    visibilidade = interpretar_estado_execucao(
        (FIXTURES / "estado-visibilidade-ativa-20261223.json").read_text(encoding="utf-8")
    )
    cli = interpretar_estado_cli((FIXTURES / "cli-state-20261221.json").read_text(encoding="utf-8"))
    assert [s.nome for s in restart.sessoes()] == ["A"]
    assert [s.nome for s in visibilidade.sessoes()] == ["A", "B"]
    assert cli.session_id == "recusa-conta-001025"
    assert cli.peer_pid == 0 and cli.peer_spawned is False


def test_paridade_parser_log_e_eventos() -> None:
    log21 = tuple((FIXTURES / "log-servidor-20261221.log").read_text(encoding="utf-8").splitlines())
    log23 = tuple((FIXTURES / "log-servidor-20261223.log").read_text(encoding="utf-8").splitlines())
    assert tem_pin_ok(log23)
    assert tem_recusa(log21, "conta_inexistente")
    assert tem_recusa(log21, "senha_incorreta")
    assert tem_tolerado(log21, camada="selecao", size=16)
    assert slot_em_cena(log21) == 0
    assert linhas_desde(log21, 4).total == len(log21)
    assert all(r.evento or r.resultado for r in ler_registros(log23))
    assert tem_status_proxying(
        ler_eventos_jsonl((FIXTURES / "events-pin-20261221.jsonl").read_text(encoding="utf-8"))
    )
    assert not tem_status_proxying(
        ler_eventos_jsonl(
            (FIXTURES / "events-recusa-conta-20261221.jsonl").read_text(encoding="utf-8")
        )
    )


def test_paridade_manifesto_com_os_fixtures() -> None:
    manifesto = Manifesto.de_json(
        (FIXTURES / "manifesto-evidencia-20261223.json").read_text(encoding="utf-8")
    )
    arquivos = {
        artefato.caminho: (FIXTURES / artefato.caminho).read_bytes()
        for artefato in manifesto.artefatos
    }
    assert manifesto.conferir(arquivos) == ()
