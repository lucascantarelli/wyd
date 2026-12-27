import json
from collections.abc import Callable
from pathlib import Path
from types import SimpleNamespace

import pytest
import typer
from typer.testing import CliRunner

from wyd_automacao.adaptadores.trava import TravaArquivo
from wyd_automacao.aplicacao.fluxo_restart import DependenciasRestart
from wyd_automacao.cli import login as login_cli
from wyd_automacao.cli import restart as restart_cli
from wyd_automacao.cli import visibilidade as visibilidade_cli
from wyd_automacao.cli.app import app
from wyd_automacao.cli.execucao import adquirir_trava_execucao

runner = CliRunner()


def test_captura_status_json_vazio(tmp_path: Path) -> None:
    resultado = runner.invoke(
        app,
        [
            "captura",
            "status",
            "--logs-dir",
            str(tmp_path),
            "--pidfile",
            str(tmp_path / "relay.pid"),
            "--json",
        ],
    )
    assert resultado.exit_code == 0
    dados = json.loads(resultado.output.strip().splitlines()[-1])
    assert dados["logs_dir"] == str(tmp_path)
    assert [item["fluxo"] for item in dados["fluxos"]] == ["restart", "visibilidade"]
    assert all(not item["presente"] for item in dados["fluxos"])
    assert dados["relay"]["presente"] is False


def test_captura_status_humano_e_ilegivel(tmp_path: Path) -> None:
    (tmp_path / "restart-ativa.json").write_text("{ruim", encoding="utf-8")
    resultado = runner.invoke(
        app,
        [
            "captura",
            "status",
            "--logs-dir",
            str(tmp_path),
            "--pidfile",
            str(tmp_path / "relay.pid"),
        ],
    )
    assert resultado.exit_code == 0
    assert "CAPTURA fluxo=restart estado=ilegivel" in resultado.output
    assert "CAPTURA fluxo=visibilidade estado=ausente" in resultado.output
    assert "CAPTURA relay pidfile=" in resultado.output


def test_captura_recuperar_ausente_e_json(tmp_path: Path) -> None:
    logs = tmp_path / "logs"
    resultado = runner.invoke(
        app,
        [
            "captura",
            "recuperar",
            "--fluxo",
            "restart",
            "--logs-dir",
            str(logs),
            "--pidfile",
            str(tmp_path / "relay.pid"),
            "--json",
        ],
    )
    assert resultado.exit_code == 0
    dados = json.loads(resultado.output.strip().splitlines()[-1])
    assert dados["ok"] is True
    assert dados["fluxos"][0]["estado"] == "ausente"
    assert (logs / "execucao.lock").exists()


def test_captura_recuperar_estado_ilegivel(tmp_path: Path) -> None:
    arquivo = tmp_path / "estado.json"
    arquivo.write_text('{"status": "ativa"}', encoding="utf-8")
    resultado = runner.invoke(
        app,
        [
            "captura",
            "recuperar",
            "--fluxo",
            "restart",
            "--estado-arquivo",
            str(arquivo),
            "--logs-dir",
            str(tmp_path),
            "--pidfile",
            str(tmp_path / "relay.pid"),
        ],
    )
    assert resultado.exit_code == 1
    assert "RECUPERACAO_RESTART estado=ilegivel" in resultado.output


def test_captura_recuperar_recusa_fluxo_e_estado_arquivo(tmp_path: Path) -> None:
    assert runner.invoke(app, ["captura", "recuperar", "--fluxo", "outro"]).exit_code == 2
    assert (
        runner.invoke(
            app,
            [
                "captura",
                "recuperar",
                "--estado-arquivo",
                str(tmp_path / "estado.json"),
            ],
        ).exit_code
        == 2
    )


def test_captura_recuperar_bloqueado_pela_trava(tmp_path: Path) -> None:
    logs = tmp_path / "logs"
    with TravaArquivo(logs / "execucao.lock"):
        resultado = runner.invoke(
            app,
            [
                "captura",
                "recuperar",
                "--fluxo",
                "restart",
                "--logs-dir",
                str(logs),
                "--pidfile",
                str(tmp_path / "relay.pid"),
            ],
        )
        json_bloqueado = runner.invoke(
            app,
            [
                "captura",
                "recuperar",
                "--fluxo",
                "restart",
                "--logs-dir",
                str(logs),
                "--pidfile",
                str(tmp_path / "relay.pid"),
                "--json",
            ],
        )
    assert resultado.exit_code == 3
    assert "RECUPERACAO bloqueado=execucao_em_andamento" in resultado.output
    assert json_bloqueado.exit_code == 3
    assert json.loads(json_bloqueado.output.strip().splitlines()[-1]) == {
        "ok": False,
        "bloqueado": "execucao_em_andamento",
    }
    json_resultado = runner.invoke(
        app,
        [
            "captura",
            "recuperar",
            "--fluxo",
            "restart",
            "--logs-dir",
            str(logs),
            "--pidfile",
            str(tmp_path / "relay.pid"),
            "--json",
        ],
    )
    assert json_resultado.exit_code == 0


def test_trava_execucao_bloqueia_com_json_e_sem_json(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setenv("LOCALAPPDATA", str(tmp_path))
    logs = tmp_path / "WYD" / "automacoes" / "logs"
    with TravaArquivo(logs / "execucao.lock"):
        with pytest.raises(typer.Exit) as json_exit:
            adquirir_trava_execucao(json_saida=True)
        assert json_exit.value.exit_code == 3
        dados = json.loads(capsys.readouterr().out.strip().splitlines()[-1])
        assert dados == {"ok": False, "bloqueado": "execucao_em_andamento"}
        with pytest.raises(typer.Exit) as texto_exit:
            adquirir_trava_execucao(json_saida=False)
        assert texto_exit.value.exit_code == 3
        assert "EXECUCAO bloqueado=execucao_em_andamento" in capsys.readouterr().err
    trava = adquirir_trava_execucao(json_saida=True)
    trava.liberar()


class _Dummy:
    def __init__(self, *args: object, **kwargs: object) -> None:
        del args, kwargs


class _ArquivosFalsos:
    def garantir_diretorio(self, caminho: Path) -> None:
        caminho.mkdir(parents=True, exist_ok=True)


class _RelogioFalso:
    def agora_utc(self) -> str:
        return "2026-01-01T00:00:00Z"


class _RecuperadorFalso:
    def __init__(self, *args: object, **kwargs: object) -> None:
        del args, kwargs

    def recuperar_pendentes(self, **kwargs: object) -> None:
        del kwargs


class _RecuperadorComErro(_RecuperadorFalso):
    def recuperar_pendentes(self, **kwargs: object) -> None:
        del kwargs
        raise RuntimeError("falha simulada na recuperacao")


class _GuardaFalsa:
    def iniciar(self, **kwargs: object) -> None:
        del kwargs

    def parar(self, session_id: str) -> None:
        del session_id


class _GuardaComErro(_GuardaFalsa):
    def iniciar(self, **kwargs: object) -> None:
        del kwargs
        raise RuntimeError("falha simulada ao iniciar guarda")


class _CredenciaisAdminFalsa:
    def __init__(self, *args: object, **kwargs: object) -> None:
        del args, kwargs

    def obter_b(self) -> SimpleNamespace:
        return SimpleNamespace(usuario="cliente-b", senha="senha-b", pin="123678")


class _CredenciaisAdminComErro(_CredenciaisAdminFalsa):
    def obter_b(self) -> SimpleNamespace:
        raise RuntimeError("credenciais admin ausentes")


def _resultado_login_fluxo(tmp_path: Path) -> SimpleNamespace:
    return SimpleNamespace(
        ok=True,
        codigo_saida=0,
        evidencias=tmp_path / "evidencias-login",
        resumo={"ok": True},
        linhas=(),
    )


def _resultado_suite_login(tmp_path: Path) -> SimpleNamespace:
    resumo = SimpleNamespace(
        exit_code=0,
        total=1,
        passou=1,
        falhou=0,
        limite=0,
        bloqueado=0,
        nao_executado=0,
    )
    return SimpleNamespace(
        resumo=resumo,
        conjunto="ui",
        troca_pin=False,
        relatorio=tmp_path / "relatorio-login.md",
        evidencias=tmp_path / "evidencias-suite",
        resultados=(),
    )


def _resultado_validacao(tmp_path: Path) -> SimpleNamespace:
    return SimpleNamespace(
        ok=True,
        codigo_saida=0,
        evidencias=tmp_path / "evidencias-validacao",
        relatorio=tmp_path / "relatorio-validacao.md",
        resumo_json=tmp_path / "resumo-validacao.json",
        coletor=SimpleNamespace(total=0, passou=0, falhou=0, resultados=[]),
        linhas=(),
    )


def _fabrica_retorno(resultado: SimpleNamespace) -> Callable[..., SimpleNamespace]:
    def _retorno(*args: object, **kwargs: object) -> SimpleNamespace:
        del args, kwargs
        return resultado

    return _retorno


def _criar_banco_nulo(*args: object, **kwargs: object) -> None:
    del args, kwargs


def _configurar_comando(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    comando: str,
    *,
    erro: bool,
    capturar_deps: dict[str, object] | None = None,
) -> list[str]:
    monkeypatch.setenv("LOCALAPPDATA", str(tmp_path))
    client_a = tmp_path / "cliente-a"
    client_b = tmp_path / "cliente-b"
    captura = tmp_path / "capturas"
    evidencias = tmp_path / "evidencias"
    log_servidor = tmp_path / "servidor.log"
    if comando == "login-fluxo":
        monkeypatch.setattr(login_cli, "os", SimpleNamespace(name="nt"))
        monkeypatch.setattr(login_cli, "RelogioSistema", _RelogioFalso)
        monkeypatch.setattr(login_cli, "ArquivosSistema", _ArquivosFalsos)
        monkeypatch.setattr(login_cli, "GuardaSistema", _Dummy)
        monkeypatch.setattr(login_cli, "CredenciaisAmbienteSistema", _Dummy)
        monkeypatch.setattr(login_cli, "LogServidorSistema", _Dummy)
        monkeypatch.setattr(login_cli, "CapturaCliSistema", _Dummy)
        monkeypatch.setattr(login_cli, "ProcessosWindows", _Dummy)
        monkeypatch.setattr(login_cli, "JanelaWindows", _Dummy)
        monkeypatch.setattr(login_cli, "EntradaWindows", _Dummy)
        monkeypatch.setattr(login_cli, "TelaMss", _Dummy)
        monkeypatch.setattr(login_cli, "OcrWinRt", _Dummy)
        monkeypatch.setattr(
            login_cli,
            "RecuperadorSessao",
            _RecuperadorComErro if erro else _RecuperadorFalso,
        )
        monkeypatch.setattr(
            login_cli,
            "executar_fluxo_login",
            _fabrica_retorno(_resultado_login_fluxo(tmp_path)),
        )
        return [
            "login",
            "fluxo",
            "--ate",
            "selecao-servidor",
            "--sessao",
            "s-teste",
            "--scenario",
            "F-login",
            "--client-dir",
            str(client_a),
            "--capture-root",
            str(captura),
            "--evidencias-dir",
            str(evidencias),
            "--log-servidor",
            str(log_servidor),
            "--json",
        ]
    if comando == "login-testar":
        monkeypatch.setattr(login_cli, "os", SimpleNamespace(name="nt"))
        monkeypatch.setattr(login_cli, "RelogioSistema", _RelogioFalso)
        monkeypatch.setattr(login_cli, "ArquivosSistema", _ArquivosFalsos)
        monkeypatch.setattr(login_cli, "CredenciaisAmbienteSistema", _Dummy)
        monkeypatch.setattr(login_cli, "LogServidorSistema", _Dummy)
        monkeypatch.setattr(login_cli, "CapturaCliSistema", _Dummy)
        monkeypatch.setattr(login_cli, "ProcessosWindows", _Dummy)
        monkeypatch.setattr(login_cli, "JanelaWindows", _Dummy)
        monkeypatch.setattr(login_cli, "EntradaWindows", _Dummy)
        monkeypatch.setattr(login_cli, "TelaMss", _Dummy)
        monkeypatch.setattr(login_cli, "OcrWinRt", _Dummy)
        monkeypatch.setattr(login_cli, "SuiteLoginReal", _Dummy)
        monkeypatch.setattr(login_cli, "criar_banco_ambiente", _criar_banco_nulo)
        monkeypatch.setattr(login_cli, "RecuperadorSessao", _RecuperadorFalso)
        monkeypatch.setattr(
            login_cli,
            "CredenciaisAdminSistema",
            _CredenciaisAdminComErro if erro else _CredenciaisAdminFalsa,
        )
        monkeypatch.setattr(
            login_cli,
            "executar_suite_login",
            _fabrica_retorno(_resultado_suite_login(tmp_path)),
        )
        return [
            "login",
            "testar",
            "--conjunto",
            "todos" if erro else "ui",
            "--client-dir",
            str(client_a),
            "--capture-root",
            str(captura),
            "--evidencias-dir",
            str(evidencias),
            "--log-servidor",
            str(log_servidor),
            "--json",
        ]
    if comando == "restart-validar":
        monkeypatch.setattr(restart_cli, "os", SimpleNamespace(name="nt"))
        monkeypatch.setattr(restart_cli, "RelogioSistema", _RelogioFalso)
        monkeypatch.setattr(restart_cli, "ArquivosSistema", _ArquivosFalsos)
        for classe in (
            "CapturaCliSistema",
            "CredenciaisAmbienteSistema",
            "LogServidorSistema",
            "ProcessosWindows",
            "JanelaWindows",
            "EntradaWindows",
            "TelaMss",
            "OcrWinRt",
            "RedeSistema",
            "ControleRelayHttp",
        ):
            monkeypatch.setattr(restart_cli, classe, _Dummy)
        monkeypatch.setattr(
            restart_cli,
            "GuardaSistema",
            _GuardaComErro if erro else _GuardaFalsa,
        )
        if capturar_deps is None:
            monkeypatch.setattr(
                restart_cli,
                "executar_fluxo_restart",
                _fabrica_retorno(_resultado_validacao(tmp_path)),
            )
        else:

            def capturar_restart(*args: object, **kwargs: object) -> SimpleNamespace:
                del args
                capturar_deps["deps"] = kwargs.get("deps")
                return _resultado_validacao(tmp_path)

            monkeypatch.setattr(restart_cli, "executar_fluxo_restart", capturar_restart)
        return [
            "restart",
            "validar",
            "--client-dir-a",
            str(client_a),
            "--capture-root",
            str(captura),
            "--log-servidor",
            str(log_servidor),
            "--log-relay",
            str(tmp_path / "relay.log"),
            "--session-id-base",
            "s-teste",
            "--scenario",
            "F-cena",
            "--evidencias-dir",
            str(evidencias),
            "--json",
        ]
    if comando == "visibilidade-validar":
        monkeypatch.setattr(visibilidade_cli, "os", SimpleNamespace(name="nt"))
        monkeypatch.setattr(visibilidade_cli, "RelogioSistema", _RelogioFalso)
        monkeypatch.setattr(visibilidade_cli, "ArquivosSistema", _ArquivosFalsos)
        for classe in (
            "CapturaCliSistema",
            "CredenciaisAmbienteSistema",
            "LogServidorSistema",
            "ProcessosWindows",
            "JanelaWindows",
            "EntradaWindows",
            "TelaMss",
            "RedeSistema",
        ):
            monkeypatch.setattr(visibilidade_cli, classe, _Dummy)
        monkeypatch.setattr(
            visibilidade_cli,
            "CredenciaisAdminSistema",
            _CredenciaisAdminFalsa,
        )
        monkeypatch.setattr(
            visibilidade_cli,
            "GuardaSistema",
            _GuardaComErro if erro else _GuardaFalsa,
        )
        monkeypatch.setattr(
            visibilidade_cli,
            "executar_fluxo_visibilidade",
            _fabrica_retorno(_resultado_validacao(tmp_path)),
        )
        return [
            "visibilidade",
            "validar",
            "--client-dir-a",
            str(client_a),
            "--client-dir-b",
            str(client_b),
            "--capture-root",
            str(captura),
            "--log-servidor",
            str(log_servidor),
            "--session-id-base",
            "s-teste",
            "--scenario",
            "F-cena",
            "--evidencias-dir",
            str(evidencias),
            "--json",
        ]
    raise AssertionError(f"comando desconhecido: {comando}")


def test_restart_validar_repassa_posicao_salva_para_fluxo(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    capturado: dict[str, object] = {}
    args = _configurar_comando(
        monkeypatch, tmp_path, "restart-validar", erro=False, capturar_deps=capturado
    )
    args.extend(["--posicao-salva-x", "1044", "--posicao-salva-y", "1724"])
    resultado = runner.invoke(app, args)
    assert resultado.exit_code == 0
    deps = capturado["deps"]
    assert isinstance(deps, DependenciasRestart)
    assert (deps.posicao_salva_x, deps.posicao_salva_y) == (1044, 1724)


@pytest.mark.parametrize(
    "comando",
    ["login-fluxo", "login-testar", "restart-validar", "visibilidade-validar"],
)
def test_comandos_reais_bloqueados_pela_trava_com_codigo_3(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, comando: str
) -> None:
    args = _configurar_comando(monkeypatch, tmp_path, comando, erro=False)
    lock = tmp_path / "WYD" / "automacoes" / "logs" / "execucao.lock"
    with TravaArquivo(lock):
        resultado = runner.invoke(app, args)
    assert resultado.exit_code == 3
    assert json.loads(resultado.output.strip().splitlines()[-1]) == {
        "ok": False,
        "bloqueado": "execucao_em_andamento",
    }


@pytest.mark.parametrize(
    "comando",
    ["login-fluxo", "login-testar", "restart-validar", "visibilidade-validar"],
)
@pytest.mark.parametrize("modo", ["fluxo", "erro-pre-sessao"])
def test_comandos_reais_liberam_trava_apos_fluxo_ou_erro_pre_sessao(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, comando: str, modo: str
) -> None:
    erro = modo == "erro-pre-sessao"
    args = _configurar_comando(monkeypatch, tmp_path, comando, erro=erro)
    lock = tmp_path / "WYD" / "automacoes" / "logs" / "execucao.lock"
    resultado = runner.invoke(app, args)
    if erro:
        assert resultado.exit_code == 1
    else:
        assert resultado.exit_code == 0
        dados = json.loads(resultado.output.strip().splitlines()[-1])
        assert dados["ok"] is True
    with TravaArquivo(lock):
        pass
    segunda = runner.invoke(app, args)
    assert segunda.exit_code == resultado.exit_code


def test_relay_status_sem_servidor(tmp_path: Path) -> None:
    from socket import AF_INET, SOCK_STREAM, socket

    with socket(AF_INET, SOCK_STREAM) as sock:
        sock.bind(("127.0.0.1", 0))
        porta = sock.getsockname()[1]
    resultado = runner.invoke(
        app,
        [
            "relay",
            "status",
            "--ctl-url",
            f"http://127.0.0.1:{porta}",
            "--pidfile",
            str(tmp_path / "relay.pid"),
            "--json",
        ],
    )
    assert resultado.exit_code == 1
    dados = json.loads(resultado.output.strip().splitlines()[-1])
    assert dados["ok"] is False
    assert dados["vivo"] is False
    assert dados["url"].endswith("/status")
