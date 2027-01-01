import os
import subprocess
import urllib.error
from pathlib import Path
from types import SimpleNamespace
from typing import Any

import pytest
from apoio_f6 import cenario_captura

from wyd_automacao.adaptadores import captura as captura_mod
from wyd_automacao.adaptadores.captura import CapturaCliSistema
from wyd_automacao.adaptadores.config import ambiente
from wyd_automacao.adaptadores.config.credenciais import (
    CredenciaisAdminSistema,
    CredenciaisAmbienteSistema,
    interpretar_env,
)
from wyd_automacao.adaptadores.config.wsl import caminho_unc_wsl
from wyd_automacao.adaptadores.log_servidor import CAMINHO_PADRAO, LogServidorSistema
from wyd_automacao.adaptadores.processo import ProcessosSistema
from wyd_automacao.dominio.login import Credenciais
from wyd_automacao.dominio.sessao import SessaoCaptura


def _sessao(session_id: str = "sid") -> SessaoCaptura:
    return SessaoCaptura(
        session_id=session_id,
        session_dir=f"/tmp/capturas/{session_id}",  # noqa: S108 - contrato legado
        capture_root="/tmp/capturas",  # noqa: S108 - contrato legado
    )


def test_credenciais_le_ambiente(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("WYD_SERVER_LOGIN_USER", "usuario")
    monkeypatch.setenv("WYD_SERVER_LOGIN_PASSWORD", "segredo")
    monkeypatch.setenv("WYD_SERVER_LOGIN_PIN", "1234")
    cred = CredenciaisAmbienteSistema().obter()
    assert cred == Credenciais(usuario="usuario", senha="segredo", pin="1234")


def test_credenciais_le_env_file_uma_vez(monkeypatch: pytest.MonkeyPatch, tmp_path: Path) -> None:
    for chave in ("WYD_SERVER_LOGIN_USER", "WYD_SERVER_LOGIN_PASSWORD", "WYD_SERVER_LOGIN_PIN"):
        monkeypatch.delenv(chave, raising=False)
    env_file = tmp_path / ".env"
    env_file.write_text(
        "export WYD_SERVER_LOGIN_USER=usuario\n"
        "WYD_SERVER_LOGIN_PASSWORD='senha com espaco'\n"
        "WYD_SERVER_LOGIN_PIN=123456\r\n",
        encoding="utf-8",
    )
    original = Path.read_text
    leituras: list[Path] = []

    def contar(caminho: Path, *args: Any, **kwargs: Any) -> str:
        leituras.append(caminho)
        return original(caminho, *args, **kwargs)

    monkeypatch.setattr(Path, "read_text", contar)
    sistema = CredenciaisAmbienteSistema(env_file=env_file)
    assert sistema.obter() == Credenciais(usuario="usuario", senha="senha com espaco", pin="123456")
    monkeypatch.setenv("WYD_SERVER_LOGIN_USER", "ambiente")
    assert sistema.obter().usuario == "ambiente"
    assert leituras == [env_file]


def test_interpretar_env_ignora_comentarios_e_aspas() -> None:
    assert interpretar_env(
        "# comentario\n\nWYD_A='valor'\nexport WYD_B=\"com espaco\"\nsem_igual\n"
    ) == {"WYD_A": "valor", "WYD_B": "com espaco"}


def test_credenciais_chave_ausente_levanta_erro(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    for chave in ("WYD_SERVER_LOGIN_USER", "WYD_SERVER_LOGIN_PASSWORD", "WYD_SERVER_LOGIN_PIN"):
        monkeypatch.delenv(chave, raising=False)
    vazio = tmp_path / ".env"
    vazio.write_text("", encoding="utf-8")
    with pytest.raises(RuntimeError, match=r"chave ausente no \.env: WYD_SERVER_LOGIN_USER"):
        CredenciaisAmbienteSistema(env_file=vazio).obter()


def test_credenciais_arquivo_ausente_levanta_erro(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    for chave in ("WYD_SERVER_LOGIN_USER", "WYD_SERVER_LOGIN_PASSWORD", "WYD_SERVER_LOGIN_PIN"):
        monkeypatch.delenv(chave, raising=False)
    with pytest.raises(RuntimeError, match=r"arquivo \.env ilegivel"):
        CredenciaisAmbienteSistema(env_file=tmp_path / ".env").obter()


def test_credenciais_admin_por_indice_e_erro_fora_da_lista(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setenv("WYD_ADMIN_ACCOUNTS", '["admin1", "admin2"]')
    monkeypatch.setenv("WYD_ADMIN_ACCOUNTS_PASSWORD", "senha")
    monkeypatch.setenv("WYD_ADMIN_ACCOUNTS_PIN", "123456")
    sistema = CredenciaisAdminSistema(env_file=Path("ignorado"))
    assert sistema.obter_b().usuario == "admin1"
    assert sistema.obter_indice(1) == Credenciais(usuario="admin2", senha="senha", pin="123456")
    with pytest.raises(RuntimeError, match="indice 2"):
        sistema.obter_indice(2)
    with pytest.raises(RuntimeError, match="indice -1"):
        sistema.obter_indice(-1)


def test_credenciais_repo_invalido_levanta_erro(monkeypatch: pytest.MonkeyPatch) -> None:
    for chave in ("WYD_SERVER_LOGIN_USER", "WYD_SERVER_LOGIN_PASSWORD", "WYD_SERVER_LOGIN_PIN"):
        monkeypatch.delenv(chave, raising=False)
    with pytest.raises(ValueError, match=r"caminho do \.env invalido"):
        CredenciaisAmbienteSistema(repo_wsl="relativo").obter()


def test_credenciais_caminho_unc_no_windows(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(os, "name", "nt")
    monkeypatch.delenv("WYD_WSL_DISTRO", raising=False)
    caminho = CredenciaisAmbienteSistema()._caminho_env()
    assert str(caminho) == str(caminho_unc_wsl("/home/lucas/repositorios/wyd/.env"))


def test_log_servidor_le_arquivo_local(tmp_path: Path) -> None:
    arquivo = tmp_path / "server.log"
    arquivo.write_text("linha1\nlinha2\r\n", encoding="utf-8")
    assert LogServidorSistema(caminho=str(arquivo)).linhas() == ("linha1", "linha2")
    assert LogServidorSistema(caminho=str(tmp_path / "ausente.log")).linhas() == ()


def test_log_servidor_usa_unc_no_windows(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(os, "name", "nt")
    monkeypatch.delenv("WYD_WSL_DISTRO", raising=False)
    assert str(LogServidorSistema().caminho_arquivo()) == str(caminho_unc_wsl(CAMINHO_PADRAO))


def test_log_servidor_rejeita_caminho_wsl_invalido() -> None:
    with pytest.raises(ValueError, match="caminho WSL do log invalido"):
        LogServidorSistema(caminho="/tmp/x; rm -rf /")  # noqa: S108 - caminho invalido de teste


def test_ambiente_defaults_e_overrides(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("LOCALAPPDATA", str(tmp_path))
    monkeypatch.setenv("WYD_CLIENTE_DIR", str(tmp_path / "cli"))
    monkeypatch.setenv("WYD_CAPTURE_ROOT", str(tmp_path / "cap"))
    assert ambiente.client_dir_padrao() == tmp_path / "cli"
    assert ambiente.capture_root_padrao() == tmp_path / "cap"
    monkeypatch.delenv("WYD_CLIENTE_DIR")
    monkeypatch.delenv("WYD_CAPTURE_ROOT")
    assert ambiente.client_dir_padrao() == Path("D:\\wyd-client\\client")
    assert ambiente.capture_root_padrao() == tmp_path / "WYD" / "automacoes" / "sessoes"
    assert ambiente.automacoes_root() == tmp_path / "WYD" / "automacoes"


class PopenFalso:
    def __init__(
        self,
        comando: list[str],
        *,
        ready: bool = True,
        session_dir: Path | None = None,
        exit_code: int | None = None,
        **kwargs: Any,
    ) -> None:
        self.comando = comando
        self.kwargs = kwargs
        self.pid = 4242
        self.returncode = exit_code
        self._exit_code = exit_code
        if ready and session_dir is not None:
            session_dir.mkdir(parents=True, exist_ok=True)
            (session_dir / "events.jsonl").write_text(
                '{"event":"ready","listen":"127.0.0.1:8281","control":"127.0.0.1:8282"}\n',
                encoding="utf-8",
            )

    def poll(self) -> int | None:
        return self._exit_code

    def wait(self, timeout: float | None = None) -> int:
        _ = timeout
        self.returncode = 0 if self._exit_code is None else self._exit_code
        return self.returncode

    def terminate(self) -> None:
        return None


def test_captura_iniciar_exige_cli_ecap_e_servidor(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    c = cenario_captura(tmp_path, com_bin=False)
    servico = CapturaCliSistema()
    with pytest.raises(RuntimeError, match="CLI ausente"):
        servico.iniciar(
            session_id="sessao-1",
            scenario="F-login",
            client_dir=c.client_dir,
            capture_root=c.capture_root,
            bin_dir=c.bin_dir,
            logs_dir=c.logs_dir,
        )
    c.bin_dir.mkdir(parents=True, exist_ok=True)
    (c.bin_dir / "wyd-captura.exe").write_bytes(b"cli")
    with pytest.raises(RuntimeError, match="ECAP ausente"):
        servico.iniciar(
            session_id="sessao-1",
            scenario="F-login",
            client_dir=c.client_dir,
            capture_root=c.capture_root,
            bin_dir=c.bin_dir,
            logs_dir=c.logs_dir,
        )
    (c.bin_dir / "wyd-capture-endpoint.exe").write_bytes(b"ecap")
    monkeypatch.setattr(servico, "_health_ok", lambda: False)
    with pytest.raises(RuntimeError, match="wyd-server nao respondeu"):
        servico.iniciar(
            session_id="sessao-1",
            scenario="F-login",
            client_dir=c.client_dir,
            capture_root=c.capture_root,
            bin_dir=c.bin_dir,
            logs_dir=c.logs_dir,
        )


def test_captura_iniciar_le_enderecos_da_infra_do_ambiente(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    c = cenario_captura(tmp_path)
    monkeypatch.setenv("WYD_CAPTURE_HEALTH_URL", "http://127.0.0.1:7101/health")
    monkeypatch.setenv("WYD_CAPTURE_LISTEN", "127.0.0.1:8281")
    monkeypatch.setenv("WYD_CAPTURE_PEER", "127.0.0.1:8281")
    servico = CapturaCliSistema()
    assert servico._health_url == "http://127.0.0.1:7101/health"
    monkeypatch.setattr(servico, "_health_ok", lambda: True)
    criados: list[PopenFalso] = []
    session_dir = c.capture_root / "sessao-env"

    def popen(comando: list[str], **kwargs: Any) -> PopenFalso:
        processo = PopenFalso(comando, session_dir=session_dir, **kwargs)
        criados.append(processo)
        return processo

    monkeypatch.setattr(captura_mod.subprocess, "Popen", popen)
    servico.iniciar(
        session_id="sessao-env",
        scenario="F-login",
        client_dir=c.client_dir,
        capture_root=c.capture_root,
        bin_dir=c.bin_dir,
        logs_dir=c.logs_dir,
    )
    comando = criados[0].comando
    assert comando[comando.index("--listen") + 1] == "127.0.0.1:8281"
    assert comando[comando.index("--peer") + 1] == "127.0.0.1:8281"


def test_captura_iniciar_cria_tunel_loopback_para_peer_remoto(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    c = cenario_captura(tmp_path)
    monkeypatch.setenv("WYD_CAPTURE_PEER", "192.0.2.10:8281")
    servico = CapturaCliSistema()
    monkeypatch.setattr(servico, "_health_ok", lambda: True)
    criados: list[PopenFalso] = []
    session_dir = c.capture_root / "sessao-tunel"

    def popen(comando: list[str], **kwargs: Any) -> PopenFalso:
        processo = PopenFalso(comando, session_dir=session_dir, **kwargs)
        criados.append(processo)
        return processo

    monkeypatch.setattr(captura_mod.subprocess, "Popen", popen)
    sessao = servico.iniciar(
        session_id="sessao-tunel",
        scenario="F-login",
        client_dir=c.client_dir,
        capture_root=c.capture_root,
        bin_dir=c.bin_dir,
        logs_dir=c.logs_dir,
    )
    comando = criados[0].comando
    peer = comando[comando.index("--peer") + 1]
    assert peer.startswith("127.0.0.1:")
    assert peer != "127.0.0.1:8281"
    assert "sessao-tunel" in servico._tunels
    servico.finalizar_inicio(sessao)
    assert "sessao-tunel" not in servico._tunels


def test_captura_iniciar_espera_ready_e_guarda_processo(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    c = cenario_captura(tmp_path)
    servico = CapturaCliSistema()
    monkeypatch.setattr(servico, "_health_ok", lambda: True)
    criados: list[PopenFalso] = []
    session_dir = c.capture_root / "sessao-1"

    def popen(comando: list[str], **kwargs: Any) -> PopenFalso:
        processo = PopenFalso(comando, session_dir=session_dir, **kwargs)
        criados.append(processo)
        return processo

    monkeypatch.setattr(captura_mod.subprocess, "Popen", popen)
    sessao = servico.iniciar(
        session_id="sessao-1",
        scenario="F-login",
        client_dir=c.client_dir,
        capture_root=c.capture_root,
        bin_dir=c.bin_dir,
        logs_dir=c.logs_dir,
    )
    assert sessao.session_id == "sessao-1"
    assert sessao.session_dir == str(session_dir)
    assert sessao.listen == "127.0.0.1:8281"
    assert sessao.control == "127.0.0.1:8282"
    assert len(criados) == 1
    comando = criados[0].comando
    assert comando[0] == str(c.bin_dir / "wyd-captura.exe")
    assert comando[1] == "start"
    for trecho in (
        "--scenario",
        "F-login",
        "--client",
        str(c.client_dir / "WYD.exe"),
        "--client-dir",
        str(c.client_dir),
        "--adapter",
        "serverlist-7662",
        "--listen",
        "127.0.0.1:8281",
        "--peer",
        "127.0.0.1:18281",
        "--capture-root",
        str(c.capture_root),
        "--session-id",
        "sessao-1",
        "--ecap",
        str(c.bin_dir / "wyd-capture-endpoint.exe"),
        "--operator",
        "Automacao Dev",
    ):
        assert trecho in comando
    assert criados[0].kwargs["cwd"] == str(c.client_dir)
    assert criados[0].kwargs["close_fds"] is True
    env = criados[0].kwargs["env"]
    assert env["WYD_CAPTURE_SEM_CLIENTE_SECS"] == "600"
    assert env["WYD_CAPTURE_MAX_SESSAO_SECS"] == "1800"
    assert env["WYD_CAPTURE_OCIOSO_SECS"] == "300"
    assert (c.logs_dir / "sessao-1.start.out.log").is_file()
    assert (c.logs_dir / "sessao-1.start.err.log").is_file()
    assert servico.finalizar_inicio(sessao) is None
    assert servico._ativos == {}


def test_captura_iniciar_processo_morre_sem_ready(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    c = cenario_captura(tmp_path)
    servico = CapturaCliSistema()
    monkeypatch.setattr(servico, "_health_ok", lambda: True)
    monkeypatch.setattr(
        captura_mod.subprocess,
        "Popen",
        lambda comando, **kwargs: PopenFalso(comando, ready=False, exit_code=1, **kwargs),
    )
    with pytest.raises(RuntimeError, match=r"CLI start terminou sem ready \(exit 1\)"):
        servico.iniciar(
            session_id="sessao-1",
            scenario="F-login",
            client_dir=c.client_dir,
            capture_root=c.capture_root,
            bin_dir=c.bin_dir,
            logs_dir=c.logs_dir,
        )
    assert servico._ativos == {}


def test_captura_iniciar_sem_ready_no_prazo(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    c = cenario_captura(tmp_path)
    servico = CapturaCliSistema()
    monkeypatch.setattr(servico, "_health_ok", lambda: True)
    monkeypatch.setattr(captura_mod, "ESPERA_READY_S", 0.03)
    monkeypatch.setattr(captura_mod, "INTERVALO_READY_S", 0.01)
    monkeypatch.setattr(
        captura_mod.subprocess,
        "Popen",
        lambda comando, **kwargs: PopenFalso(comando, ready=False, **kwargs),
    )
    with pytest.raises(RuntimeError, match="sessao nao ficou ready em 0s: sessao-1"):
        servico.iniciar(
            session_id="sessao-1",
            scenario="F-login",
            client_dir=c.client_dir,
            capture_root=c.capture_root,
            bin_dir=c.bin_dir,
            logs_dir=c.logs_dir,
        )
    assert servico._ativos == {}


def test_captura_marcar_exige_evento_ok(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    servico = CapturaCliSistema()
    chamadas: list[tuple[list[str], float]] = []

    def executar(comando: list[str], timeout_segundos: float) -> tuple[int, str, str]:
        chamadas.append((comando, timeout_segundos))
        return 0, '{"event":"ok"}\n', ""

    monkeypatch.setattr(servico, "_executar", executar)
    servico.marcar(_sessao(), "credencial-enviada", bin_dir=tmp_path)
    assert chamadas[0][0] == [
        str(tmp_path / "wyd-captura.exe"),
        "mark",
        "credencial-enviada",
        "--capture-root",
        "/tmp/capturas",  # noqa: S108 - contrato legado
        "--session-id",
        "sid",
    ]
    assert chamadas[0][1] == 10.0

    monkeypatch.setattr(servico, "_executar", lambda comando, timeout: (0, "sem json", ""))
    with pytest.raises(RuntimeError, match="falha ao marcar credencial-enviada na captura"):
        servico.marcar(_sessao(), "credencial-enviada", bin_dir=tmp_path)

    monkeypatch.setattr(servico, "_executar", lambda comando, timeout: (2, "", "erro"))
    with pytest.raises(RuntimeError, match=r"\(exit 2\): erro"):
        servico.marcar(_sessao(), "credencial-enviada", bin_dir=tmp_path)


def test_captura_parar_verificar_restaurar_comandos(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    servico = CapturaCliSistema()
    chamadas: list[tuple[list[str], float]] = []

    def executar(comando: list[str], timeout_segundos: float) -> tuple[int, str, str]:
        chamadas.append((comando, timeout_segundos))
        return 0, "", ""

    monkeypatch.setattr(servico, "_executar", executar)
    cli = tmp_path / "wyd-captura.exe"
    assert servico.parar(cli, tmp_path, "sid", 5.0) == 0
    assert servico.verificar(cli, tmp_path, "sid", 10.0) == 0
    assert servico.restaurar(cli, tmp_path, "sid", 10.0) == 0
    assert [item[0][1] for item in chamadas] == ["stop", "verify", "restore"]
    for comando, _timeout in chamadas:
        assert comando[0] == str(cli)
        assert comando[2:] == ["--capture-root", str(tmp_path), "--session-id", "sid"]
    assert [item[1] for item in chamadas] == [5.0, 10.0, 10.0]


def test_captura_executar_mapeia_timeout_e_erro(monkeypatch: pytest.MonkeyPatch) -> None:
    servico = CapturaCliSistema()

    def timeout(_comando: list[str], **_kwargs: Any) -> Any:
        raise subprocess.TimeoutExpired(["x"], 1.0)

    monkeypatch.setattr(captura_mod.subprocess, "run", timeout)
    assert servico._executar(["x"], 1.0) == (124, "", "timeout")

    def oserror(_comando: list[str], **_kwargs: Any) -> Any:
        raise OSError("sem exec")

    monkeypatch.setattr(captura_mod.subprocess, "run", oserror)
    assert servico._executar(["x"], 1.0) == (127, "", "sem exec")

    monkeypatch.setattr(
        captura_mod.subprocess,
        "run",
        lambda _comando, **_kwargs: SimpleNamespace(returncode=3, stdout="o", stderr="e"),
    )
    assert servico._executar(["x"], 1.0) == (3, "o", "e")


def test_captura_health_ok_interpreta_resposta(monkeypatch: pytest.MonkeyPatch) -> None:
    servico = CapturaCliSistema(health_url="http://exemplo/health")
    monkeypatch.setattr(captura_mod, "_sem_proxy", lambda url, timeout: (200, '{"ok": true}'))
    assert servico._health_ok() is True
    monkeypatch.setattr(captura_mod, "_sem_proxy", lambda url, timeout: (200, '{"ok": false}'))
    assert servico._health_ok() is False
    monkeypatch.setattr(captura_mod, "_sem_proxy", lambda url, timeout: (200, '{"pronto": true}'))
    assert servico._health_ok() is True
    monkeypatch.setattr(captura_mod, "_sem_proxy", lambda url, timeout: (200, '{"pronto": false}'))
    assert servico._health_ok() is False
    monkeypatch.setattr(captura_mod, "_sem_proxy", lambda url, timeout: (200, "nao-json"))
    assert servico._health_ok() is False
    monkeypatch.setattr(captura_mod, "_sem_proxy", lambda url, timeout: (0, ""))
    assert servico._health_ok() is False


class RespostaFalsa:
    status = 200

    def __init__(self, corpo: bytes) -> None:
        self._corpo = corpo

    def __enter__(self) -> RespostaFalsa:
        return self

    def __exit__(self, *_args: object) -> None:
        return None

    def read(self) -> bytes:
        return self._corpo


def test_sem_proxy_le_resposta_e_trata_erros(monkeypatch: pytest.MonkeyPatch) -> None:
    class OpenerOk:
        def open(self, url: str, timeout: float) -> RespostaFalsa:
            _ = (url, timeout)
            return RespostaFalsa(b'{"ok": true}')

    monkeypatch.setattr(captura_mod.urllib.request, "build_opener", lambda _handler: OpenerOk())
    assert captura_mod._sem_proxy("http://x/health", timeout=1.0) == (200, '{"ok": true}')

    class OpenerHttpError:
        def open(self, url: str, timeout: float) -> RespostaFalsa:
            _ = (url, timeout)
            raise urllib.error.HTTPError(url, 503, "erro", {}, None)

    monkeypatch.setattr(
        captura_mod.urllib.request, "build_opener", lambda _handler: OpenerHttpError()
    )
    assert captura_mod._sem_proxy("http://x/health", timeout=1.0) == (503, "")

    class OpenerOsError:
        def open(self, url: str, timeout: float) -> RespostaFalsa:
            _ = (url, timeout)
            raise OSError("sem rede")

    monkeypatch.setattr(
        captura_mod.urllib.request, "build_opener", lambda _handler: OpenerOsError()
    )
    assert captura_mod._sem_proxy("http://x/health", timeout=1.0) == (0, "")


class ProcessoPreso:
    def __init__(self) -> None:
        self.returncode: int | None = None
        self.pid = 1
        self.chamadas_wait = 0
        self.terminates = 0

    def poll(self) -> int | None:
        return None

    def wait(self, timeout: float | None = None) -> int:
        _ = timeout
        self.chamadas_wait += 1
        if self.chamadas_wait == 1:
            raise subprocess.TimeoutExpired(["x"], 5.0)
        self.returncode = 0
        return 0

    def terminate(self) -> None:
        self.terminates += 1


class ProcessoQueIgnoraTerminate(ProcessoPreso):
    def __init__(self) -> None:
        super().__init__()
        self.kills = 0

    def wait(self, timeout: float | None = None) -> int:
        _ = timeout
        self.chamadas_wait += 1
        if self.kills == 0:
            raise subprocess.TimeoutExpired(["x"], 2.0)
        self.returncode = 0
        return 0

    def kill(self) -> None:
        self.kills += 1


def test_captura_finalizar_inicio_mata_se_terminate_nao_bastar(tmp_path: Path) -> None:
    servico = CapturaCliSistema()
    processo = ProcessoQueIgnoraTerminate()
    saida = (tmp_path / "out.log").open("w", encoding="utf-8")
    erro = (tmp_path / "err.log").open("w", encoding="utf-8")
    servico._ativos["sid"] = (processo, saida, erro)
    servico.finalizar_inicio(_sessao())
    assert processo.chamadas_wait == 3
    assert processo.terminates == 1
    assert processo.kills == 1
    assert saida.closed
    assert erro.closed
    assert servico._ativos == {}


def test_guarda_parar_encerra_processo_mesmo_sem_sentinela(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    from wyd_automacao.adaptadores.guarda import GuardaSistema

    monkeypatch.setenv("LOCALAPPDATA", str(tmp_path))
    servico = GuardaSistema()

    class ProcessoFalso:
        def __init__(self) -> None:
            self.esperas = 0

        def wait(self, timeout: float | None = None) -> int:
            _ = timeout
            self.esperas += 1
            return 0

    processo = ProcessoFalso()
    servico._processos["sid"] = processo  # type: ignore[assignment]

    def falhar_escrita(self: Path, *args: Any, **kwargs: Any) -> int:
        _ = (self, args, kwargs)
        raise OSError("sem permissao")

    monkeypatch.setattr(Path, "write_text", falhar_escrita)
    servico.parar("sid")
    assert processo.esperas == 1


def test_processos_windows_encerrar_sem_arvore_nao_usa_taskkill_t(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    comandos: list[list[str]] = []
    monkeypatch.setattr(os, "name", "nt")
    processos = ProcessosSistema()
    monkeypatch.setattr(processos, "_executar", lambda comando: comandos.append(comando) or "")
    processos.encerrar(101)
    processos.encerrar_sem_arvore(102)
    processos.encerrar_sem_arvore(0)
    assert comandos == [
        ["taskkill", "/PID", "101", "/T", "/F"],
        ["taskkill", "/PID", "102", "/F"],
    ]


def test_captura_finalizar_inicio_termina_se_nao_sair(tmp_path: Path) -> None:
    servico = CapturaCliSistema()
    processo = ProcessoPreso()
    saida = (tmp_path / "out.log").open("w", encoding="utf-8")
    erro = (tmp_path / "err.log").open("w", encoding="utf-8")
    servico._ativos["sid"] = (processo, saida, erro)
    servico.finalizar_inicio(_sessao())
    assert processo.chamadas_wait == 2
    assert processo.terminates == 1
    assert saida.closed
    assert erro.closed
    assert servico._ativos == {}
    servico.finalizar_inicio(_sessao())
    assert processo.terminates == 1
