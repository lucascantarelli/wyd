import subprocess
from collections.abc import Mapping
from pathlib import Path

import pytest
from apoio_f5 import JanelaFalsa, RelogioFalso
from apoio_f6 import ProcessosComEncerrar
from typer.testing import CliRunner

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.adaptadores.rede import RedeSistema
from wyd_automacao.aplicacao.validacao_launcher import validar_launcher
from wyd_automacao.cli.app import app
from wyd_automacao.dominio.canais_binario import (
    ADDR_LEN,
    OBFUSCATION_KEY,
    SERVERLIST_SIZE,
    conferir_serverlist,
    decodificar_sn,
    sn_esperado,
)
from wyd_automacao.dominio.canais_portal import CHANNEL_COUNT, montar_esperado
from wyd_automacao.portas.canais import RespostaPortal

URL_LOOPBACK = "http://127.0.0.1:3000/api/canais"
URL_REMOTA = "http://172.25.163.142:3000/api/canais"
DADOS_PORTAL: dict[str, object] = {
    "list_version": "teste-1",
    "channels": [
        {"group_id": 0, "channel": 1, "host": "127.0.0.1", "enabled": True},
        {
            "group_id": 1,
            "channel": 0,
            "status_url": "http://127.0.0.1/serv00.htm",
            "enabled": True,
            "maintenance": False,
        },
        {"group_id": 1, "channel": 1, "host": "127.0.0.1", "enabled": True},
        {"group_id": 1, "channel": 2, "host": "127.0.0.2", "enabled": True},
        {
            "group_id": 2,
            "channel": 1,
            "host": "127.0.0.3",
            "enabled": True,
            "maintenance": True,
        },
    ],
}


def _codificar_serverlist(celulas: dict[tuple[int, int], str]) -> bytes:
    buf = bytearray(SERVERLIST_SIZE)
    for (grupo, canal), texto in celulas.items():
        inicio = (grupo * CHANNEL_COUNT + canal) * ADDR_LEN
        dados = texto.encode("ascii")
        buf[inicio : inicio + len(dados)] = dados
    for slot in range(0, SERVERLIST_SIZE, ADDR_LEN):
        for i in range(ADDR_LEN):
            buf[slot + i] = (buf[slot + i] + OBFUSCATION_KEY[ADDR_LEN - 1 - i]) & 0xFF
    return bytes(buf)


class PortalFalso:
    def __init__(self, dados: dict[str, object]) -> None:
        self.dados = dados
        self.urls: list[str] = []

    def obter(self, url: str, timeout_s: float = 5.0) -> RespostaPortal:
        _ = timeout_s
        self.urls.append(url)
        return RespostaPortal(self.dados, url)


class ProcessosSincronizam(ProcessosComEncerrar):
    def __init__(
        self,
        client_dir: Path,
        serverlist: bytes,
        sn: bytes,
        *,
        alterar_config: bool = False,
    ) -> None:
        super().__init__()
        self._client_dir = client_dir
        self._serverlist = serverlist
        self._sn = sn
        self._alterar_config = alterar_config

    def iniciar(
        self,
        executavel: Path,
        diretorio: Path,
        *,
        ambiente: Mapping[str, str] | None = None,
    ) -> int:
        pid = super().iniciar(executavel, diretorio, ambiente=ambiente)
        (self._client_dir / "serverlist.bin").write_bytes(self._serverlist)
        (self._client_dir / "sn.bin").write_bytes(self._sn)
        if self._alterar_config:
            (self._client_dir / "Config.bin").write_bytes(b"config-alterado")
        return pid


def _cenario(tmp_path: Path) -> tuple[Path, bytes, bytes, bytes]:
    client_dir = tmp_path / "client"
    client_dir.mkdir()
    (client_dir / "WYDLauncher.exe").write_bytes(b"launcher")
    config = b"config-atual"
    (client_dir / "Config.bin").write_bytes(config)
    sn_antes = sn_esperado(None, (1,))
    (client_dir / "sn.bin").write_bytes(sn_antes)
    serverlist_antes = _codificar_serverlist({(1, 1): "192.168.100.3"})
    (client_dir / "serverlist.bin").write_bytes(serverlist_antes)
    return client_dir, config, sn_antes, serverlist_antes


def test_montar_esperado_usa_loopback_e_ignora_inativo() -> None:
    esperado = montar_esperado(DADOS_PORTAL, URL_LOOPBACK)

    assert esperado.list_version == "teste-1"
    assert esperado.grupos == (1,)
    assert esperado.total_canais == 2
    assert esperado.mapa() == {
        (1, 0): "http://127.0.0.1/serv00.htm",
        (1, 1): "127.0.0.1",
        (1, 2): "127.0.0.2",
    }


def test_montar_esperado_mapeia_loopback_quando_url_e_remota() -> None:
    esperado = montar_esperado(DADOS_PORTAL, URL_REMOTA)

    assert esperado.mapa() == {
        (1, 0): "http://172.25.163.142/serv00.htm",
        (1, 1): "172.25.163.142",
        (1, 2): "172.25.163.143",
    }


def test_montar_esperado_recusa_canal_duplicado() -> None:
    dados = {
        "list_version": "x",
        "channels": [
            {"group_id": 1, "channel": 1, "host": "127.0.0.1", "enabled": True},
            {"group_id": 1, "channel": 1, "host": "127.0.0.2", "enabled": False},
        ],
    }

    with pytest.raises(ValueError, match="duplicado"):
        montar_esperado(dados, URL_LOOPBACK)


def test_sn_esperado_preserva_nome_anterior_e_limpa_grupo_inativo() -> None:
    anterior = bytearray(sn_esperado(None, (1,)))
    for pos in range(9, 18):
        anterior[pos] = 0
    anterior[9:12] = b"ABC"
    after = sn_esperado(bytes(anterior), (1, 2))

    lido = decodificar_sn(after)
    assert lido.first_byte == 0xD6
    assert lido.names[1] == "ABC"
    assert lido.names[2] == "WYD"
    assert lido.names[3] == ""
    assert lido.counters[:3] == (3, 2, 3)


def test_conferir_serverlist_detecta_celula_errada() -> None:
    esperado = montar_esperado(DADOS_PORTAL, URL_LOOPBACK)
    certo = _codificar_serverlist(esperado.mapa())
    assert conferir_serverlist(certo, esperado) == ()

    errado = _codificar_serverlist({(1, 1): "127.0.0.9"})
    erros = conferir_serverlist(errado, esperado)
    assert any("grupo 1 canal 1" in erro for erro in erros)


def test_validar_launcher_sincroniza_e_preserva_config(tmp_path: Path) -> None:
    client_dir, config, sn_antes, _ = _cenario(tmp_path)
    esperado = montar_esperado(DADOS_PORTAL, URL_LOOPBACK)
    serverlist_depois = _codificar_serverlist(esperado.mapa())
    sn_depois = sn_esperado(sn_antes, esperado.grupos)
    processos = ProcessosSincronizam(client_dir, serverlist_depois, sn_depois)
    janela = JanelaFalsa()
    janela.principais[101] = 10
    portal = PortalFalso(DADOS_PORTAL)

    resultado = validar_launcher(
        client_dir=client_dir,
        canais_url=URL_LOOPBACK,
        processos=processos,
        janela=janela,
        arquivos=ArquivosSistema(),
        relogio=RelogioFalso(),
        portal=portal,
    )

    assert resultado.ok is True
    assert resultado.config_inalterado is True
    assert resultado.serverlist_ok is True
    assert resultado.sn_ok is True
    assert resultado.canais == 2
    assert resultado.grupos == 1
    assert resultado.list_version == "teste-1"
    assert resultado.canais_url_final == URL_LOOPBACK
    assert resultado.config_sha256_antes == resultado.config_sha256_depois
    assert (client_dir / "Config.bin").read_bytes() == config
    assert (client_dir / "serverlist.bin").read_bytes() == serverlist_depois
    assert (client_dir / "sn.bin").read_bytes() == sn_depois
    assert portal.urls == [URL_LOOPBACK]
    assert janela.fechadas == [10]
    assert processos.encerrados_sem_arvore == [101]
    assert processos.iniciados == [(client_dir / "WYDLauncher.exe", client_dir)]


def test_validar_launcher_falha_quando_config_muda(tmp_path: Path) -> None:
    client_dir, _, sn_antes, _ = _cenario(tmp_path)
    esperado = montar_esperado(DADOS_PORTAL, URL_LOOPBACK)
    processos = ProcessosSincronizam(
        client_dir,
        _codificar_serverlist(esperado.mapa()),
        sn_esperado(sn_antes, esperado.grupos),
        alterar_config=True,
    )
    janela = JanelaFalsa()
    janela.principais[101] = 10

    resultado = validar_launcher(
        client_dir=client_dir,
        canais_url=URL_LOOPBACK,
        processos=processos,
        janela=janela,
        arquivos=ArquivosSistema(),
        relogio=RelogioFalso(),
        portal=PortalFalso(DADOS_PORTAL),
    )

    assert resultado.ok is False
    assert resultado.config_inalterado is False
    assert "Config.bin" in resultado.erros[0]
    assert janela.fechadas == [10]


def test_rede_obter_faz_queda_do_loopback_para_ip_do_wsl() -> None:
    class RedeFallback(RedeSistema):
        def _baixar_json(self, url: str, timeout_s: float) -> dict[str, object]:
            _ = timeout_s
            if "127.0.0.1" in url:
                raise RuntimeError("loopback indisponivel")
            return DADOS_PORTAL

        def _ipv4_wsl(self) -> str | None:
            return "172.25.163.142"

    resposta = RedeFallback().obter(URL_LOOPBACK)

    assert resposta.url_final == URL_REMOTA
    assert resposta.dados == DADOS_PORTAL
    with pytest.raises(RuntimeError, match="recusada"):
        RedeFallback().obter(URL_REMOTA)


def test_ipv4_wsl_trata_timeout(monkeypatch: pytest.MonkeyPatch) -> None:
    def estourar(*_args: object, **_kwargs: object) -> None:
        raise subprocess.TimeoutExpired(cmd="wsl.exe", timeout=3.0)

    monkeypatch.setattr("wyd_automacao.adaptadores.rede.subprocess.run", estourar)

    assert RedeSistema()._ipv4_wsl() is None


def test_launcher_validar_exige_windows(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr("os.name", "posix")
    runner = CliRunner()

    resultado = runner.invoke(app, ["launcher", "validar"])

    assert resultado.exit_code == 1
    assert "exige Windows" in resultado.output
    ajuda = runner.invoke(app, ["launcher", "--help"])
    assert ajuda.exit_code == 0
    assert "validar" in ajuda.output


def test_ambiente_le_url_de_canais(monkeypatch: pytest.MonkeyPatch) -> None:
    from wyd_automacao.adaptadores.config import ambiente

    monkeypatch.delenv("WYD_LAUNCHER_CANAIS_URL", raising=False)
    assert ambiente.launcher_canais_url_padrao() == "http://127.0.0.1:3000/api/canais"
    monkeypatch.setenv("WYD_LAUNCHER_CANAIS_URL", "http://exemplo.invalid/api/canais")
    assert ambiente.launcher_canais_url_padrao() == "http://exemplo.invalid/api/canais"
