import hashlib
import json
from pathlib import Path

from apoio_f5 import RelogioFalso
from apoio_f6 import CapturaFalsa, ProcessosComEncerrar, cenario_captura
from typer.testing import CliRunner

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.adaptadores.config import ambiente
from wyd_automacao.aplicacao.guarda import ParametrosVigia, vigiar
from wyd_automacao.aplicacao.recuperacao_sessao import (
    RecuperadorSessao,
    ResultadoRecuperacaoSessao,
)
from wyd_automacao.cli.app import app

runner = CliRunner()


def _estado_json(session_id: str, client_dir: Path, pid: int = 101) -> str:
    return json.dumps(
        {
            "pid": pid,
            "session_id": session_id,
            "client_sha256": hashlib.sha256(b"qualquer").hexdigest(),
            "client_size": 8,
            "client_dir": str(client_dir),
        },
        ensure_ascii=True,
    )


def _recuperador(
    c: object, processos: ProcessosComEncerrar, captura: CapturaFalsa | None = None
) -> RecuperadorSessao:
    return RecuperadorSessao(
        arquivos=ArquivosSistema(),
        processos=processos,
        relogio=RelogioFalso(),
        captura=captura or CapturaFalsa(),
        originais_dir=c.originais_dir,  # type: ignore[attr-defined]
        hashes_originais=c.hashes,  # type: ignore[attr-defined]
    )


def test_recuperar_sessao_sem_ficha_restaura_move_e_encerra(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    session_dir = c.capture_root / "sessao-1"
    session_dir.mkdir(parents=True)
    (session_dir / "cli-state.json").write_text(
        _estado_json("sessao-1", c.client_dir),
        encoding="utf-8",
    )
    (session_dir / "capture.wydcap").write_bytes(b"cap")
    (c.client_dir / "WYD.exe").write_bytes(b"modificado")
    processos = ProcessosComEncerrar()
    processos.por_nome["WYD"] = [201]
    processos.por_nome["WYDLauncher"] = [202]
    incompletas = tmp_path / "sessoes-incompletas"

    resultado = _recuperador(c, processos).recuperar(
        "sessao-1",
        capture_root=c.capture_root,
        client_dir=c.client_dir,
        bin_dir=c.bin_dir,
        motivo="guarda",
        logs_dir=c.logs_dir,
        incompletas_root=incompletas,
    )

    assert resultado.ok is True
    assert resultado.wyd_original is True
    assert resultado.processos_limpos is True
    assert resultado.sessao_final == f"movida={incompletas / 'sessao-1'}"
    assert not session_dir.exists()
    assert (incompletas / "sessao-1" / "capture.wydcap").is_file()
    assert (c.client_dir / "WYD.exe").read_bytes() == b"original-WYD.exe"
    assert (c.logs_dir / "sessao-1.recuperacao.log").is_file()
    assert processos.por_nome == {}


def test_recuperar_sessao_com_ficha_fecha_sem_mover(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    session_dir = c.capture_root / "sessao-2"
    session_dir.mkdir(parents=True)
    (session_dir / "ficha.md").write_text("| Campo | Valor |\n", encoding="utf-8")
    (session_dir / "capture.wydcap").write_bytes(b"cap")
    processos = ProcessosComEncerrar()

    resultado = _recuperador(c, processos).recuperar(
        "sessao-2",
        capture_root=c.capture_root,
        client_dir=c.client_dir,
        bin_dir=c.bin_dir,
        incompletas_root=tmp_path / "sessoes-incompletas",
    )

    assert resultado.ok is True
    assert resultado.sessao_final == "fechada"
    assert session_dir.is_dir()


def test_recuperar_sessao_sem_estado_nao_move(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    session_dir = c.capture_root / "sessao-3"
    session_dir.mkdir(parents=True)
    processos = ProcessosComEncerrar()

    resultado = _recuperador(c, processos).recuperar(
        "sessao-3",
        capture_root=c.capture_root,
        client_dir=c.client_dir,
        bin_dir=c.bin_dir,
        incompletas_root=tmp_path / "sessoes-incompletas",
    )

    assert resultado.ok is True
    assert resultado.sessao_final == "sem_estado"
    assert session_dir.is_dir()


def test_recuperar_pendentes_ignora_ecap_vivo_e_recupera_restante(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    ativa = c.capture_root / "ativa"
    ativa.mkdir(parents=True)
    (ativa / "cli-state.json").write_text(
        _estado_json("ativa", c.client_dir, pid=101), encoding="utf-8"
    )
    (ativa / "capture.wydcap").write_bytes(b"cap")
    pendente = c.capture_root / "pendente"
    pendente.mkdir(parents=True)
    (pendente / "cli-state.json").write_text(
        _estado_json("pendente", c.client_dir, pid=102), encoding="utf-8"
    )
    (pendente / "capture.wydcap").write_bytes(b"cap")
    processos = ProcessosComEncerrar()
    processos.por_nome["wyd-capture-endpoint"] = [101]

    resultado = _recuperador(c, processos).recuperar_pendentes(
        capture_root=c.capture_root,
        client_dir=c.client_dir,
        bin_dir=c.bin_dir,
        logs_dir=c.logs_dir,
        incompletas_root=tmp_path / "sessoes-incompletas",
    )

    assert [item.session_id for item in resultado.recuperadas] == ["pendente"]
    assert resultado.ok is True
    assert ativa.is_dir()
    assert not pendente.exists()


class RecuperadorStub:
    def __init__(self) -> None:
        self.chamadas: list[tuple[str, str]] = []

    def recuperar(self, session_id: str, **kwargs: object) -> ResultadoRecuperacaoSessao:
        self.chamadas.append((session_id, str(kwargs["motivo"])))
        return ResultadoRecuperacaoSessao(
            session_id=session_id,
            motivo=str(kwargs["motivo"]),
            ok=True,
            wyd_original=True,
            serverlist_original=True,
            sn_original=True,
            processos_limpos=True,
            sessao_final="fechada",
            client_dir=str(kwargs["client_dir"]),
        )


def _parametros(tmp_path: Path, parar: Path | None = None) -> ParametrosVigia:
    return ParametrosVigia(
        pai=999,
        session_id="sessao-1",
        capture_root=tmp_path / "capture",
        client_dir=tmp_path / "client",
        bin_dir=tmp_path / "bin",
        parar=parar,
        logs_dir=tmp_path / "logs",
        incompletas_root=tmp_path / "incompletas",
    )


def test_vigia_recupera_quando_pai_morre_sem_parada(tmp_path: Path) -> None:
    stub = RecuperadorStub()
    resultado = vigiar(
        parametros=_parametros(tmp_path),
        arquivos=ArquivosSistema(),
        processos=ProcessosComEncerrar(),
        relogio=RelogioFalso(),
        recuperador=stub,  # type: ignore[arg-type]
        log_arquivo=tmp_path / "guarda.log",
    )
    assert resultado is not None
    assert stub.chamadas == [("sessao-1", "guarda")]
    log = (tmp_path / "guarda.log").read_text(encoding="utf-8")
    assert "guarda iniciada sessao=sessao-1" in log
    assert "recuperacao ok=True" in log


def test_vigia_respeita_parada_limpa(tmp_path: Path) -> None:
    parar = tmp_path / "sessao-1.guarda.parar"
    parar.write_text("parar\n", encoding="utf-8")
    stub = RecuperadorStub()
    resultado = vigiar(
        parametros=_parametros(tmp_path, parar=parar),
        arquivos=ArquivosSistema(),
        processos=ProcessosComEncerrar(),
        relogio=RelogioFalso(),
        recuperador=stub,  # type: ignore[arg-type]
    )
    assert resultado is None
    assert stub.chamadas == []


def test_cli_captura_recuperar_sessoes_pendentes_json(tmp_path: Path, monkeypatch) -> None:
    config = tmp_path / "appdata"
    monkeypatch.setenv("LOCALAPPDATA", str(config))
    client_dir = tmp_path / "/client"
    capture_root = tmp_path / "capture"
    capture_root.mkdir()
    resultado = runner.invoke(
        app,
        [
            "captura",
            "recuperar",
            "--sessoes-pendentes",
            "--capture-root",
            str(capture_root),
            "--client-dir",
            str(client_dir),
            "--logs-dir",
            str(tmp_path / "logs"),
            "--json",
        ],
    )
    assert resultado.exit_code == 1, resultado.output
    dados = json.loads(resultado.output.strip().splitlines()[-1])
    assert dados["ok"] is False
    assert dados["recuperadas"] == []
    assert dados["estado"]["ok"] is False
    assert (tmp_path / "logs" / "execucao.lock").exists()
    assert (
        ambiente.sessoes_incompletas_root(capture_root).name == f"{capture_root.name}-incompletas"
    )


def test_cli_captura_sessoes_pendentes_recusa_combinacao() -> None:
    resultado = runner.invoke(
        app,
        ["captura", "recuperar", "--sessoes-pendentes", "--fluxo", "restart"],
    )
    assert resultado.exit_code == 2
