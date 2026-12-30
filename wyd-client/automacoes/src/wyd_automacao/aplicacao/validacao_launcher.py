"""Validacao real do launcher: sync de canais sem alterar o `Config.bin`."""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path

from wyd_automacao.aplicacao.launcher import ProcessoJanela, fechar_launcher, iniciar_launcher
from wyd_automacao.dominio.canais_binario import conferir_serverlist, conferir_sn, sn_esperado
from wyd_automacao.dominio.canais_portal import montar_esperado
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.canais import PortalCanais
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.relogio import Relogio


@dataclass(frozen=True, slots=True)
class ResultadoValidacaoLauncher:
    """Resultado da abertura real do launcher e da conferencia dos arquivos."""

    ok: bool
    client_dir: str
    canais_url: str
    canais_url_final: str
    list_version: str
    canais: int
    grupos: int
    config_inalterado: bool
    config_sha256_antes: str
    config_sha256_depois: str
    serverlist_ok: bool
    sn_ok: bool
    serverlist_sha256_antes: str
    serverlist_sha256_depois: str
    sn_sha256_antes: str
    sn_sha256_depois: str
    launcher_pid: int
    erros: tuple[str, ...]

    def para_dict(self, *, evidencias: str = "") -> dict[str, object]:
        """Formato `--json` e conteudo do `resumo.json`."""
        return {
            "ok": self.ok,
            "client_dir": self.client_dir,
            "canais_url": self.canais_url,
            "canais_url_final": self.canais_url_final,
            "list_version": self.list_version,
            "canais": self.canais,
            "grupos": self.grupos,
            "config_inalterado": self.config_inalterado,
            "config_sha256_antes": self.config_sha256_antes,
            "config_sha256_depois": self.config_sha256_depois,
            "serverlist_ok": self.serverlist_ok,
            "sn_ok": self.sn_ok,
            "serverlist_sha256_antes": self.serverlist_sha256_antes,
            "serverlist_sha256_depois": self.serverlist_sha256_depois,
            "sn_sha256_antes": self.sn_sha256_antes,
            "sn_sha256_depois": self.sn_sha256_depois,
            "launcher_pid": self.launcher_pid,
            "erros": list(self.erros),
            "evidencias": evidencias,
        }

    def linhas(self) -> tuple[str, ...]:
        """Saida humana da validacao."""
        status = "PASS" if self.ok else "FALHA"
        linhas = [
            f"[{status}] LAUNCHER list_version={self.list_version}"
            f" canais={self.canais} grupos={self.grupos} pid={self.launcher_pid}"
            f" url_final={self.canais_url_final}",
            f"[{'PASS' if self.config_inalterado else 'FALHA'}] CONFIG.bin inalterado"
            f" antes={self.config_sha256_antes} depois={self.config_sha256_depois}",
            f"[{'PASS' if self.serverlist_ok else 'FALHA'}] SERVERLIST.bin sincronizado"
            f" antes={self.serverlist_sha256_antes} depois={self.serverlist_sha256_depois}",
            f"[{'PASS' if self.sn_ok else 'FALHA'}] SN.bin sincronizado"
            f" antes={self.sn_sha256_antes} depois={self.sn_sha256_depois}",
        ]
        linhas.extend(f"[FALHA] {erro}" for erro in self.erros)
        return tuple(linhas)


def validar_launcher(
    *,
    client_dir: Path,
    canais_url: str,
    processos: Processos,
    janela: Janela,
    arquivos: Arquivos,
    relogio: Relogio,
    portal: PortalCanais,
) -> ResultadoValidacaoLauncher:
    """Abre o launcher real, fecha a janela e confere os arquivos resultantes."""
    executavel = client_dir / "WYDLauncher.exe"
    if not arquivos.eh_arquivo(executavel):
        raise RuntimeError(f"launcher nao encontrado: {executavel}")
    if processos.pids_por_nome("WYDLauncher"):
        raise RuntimeError("WYDLauncher.exe ja esta aberto; feche antes")

    resposta = portal.obter(canais_url)
    esperado = montar_esperado(resposta.dados, resposta.url_final)

    config = client_dir / "Config.bin"
    serverlist = client_dir / "serverlist.bin"
    sn = client_dir / "sn.bin"
    config_existia = arquivos.existe(config)
    config_antes = arquivos.hash_sha256(config)
    sn_antes = arquivos.ler_bytes(sn) if arquivos.eh_arquivo(sn) else None
    sl_hash_antes = arquivos.hash_sha256(serverlist)
    sn_hash_antes = arquivos.hash_sha256(sn)

    launcher: ProcessoJanela | None = None
    try:
        launcher = iniciar_launcher(
            processos=processos,
            janela=janela,
            arquivos=arquivos,
            relogio=relogio,
            client_dir=client_dir,
            pids_anteriores=processos.pids_por_nome("WYDLauncher"),
        )
    finally:
        if launcher is not None:
            fechar_launcher(
                processos=processos,
                janela=janela,
                relogio=relogio,
                launcher=launcher,
            )
        elif processos.pids_por_nome("WYDLauncher"):
            processos.encerrar_por_nome("WYDLauncher")

    config_depois = arquivos.hash_sha256(config)
    config_existe_depois = arquivos.existe(config)
    config_inalterado = config_existia == config_existe_depois and config_antes == config_depois
    sl_depois = arquivos.ler_bytes(serverlist) if arquivos.eh_arquivo(serverlist) else b""
    sn_depois = arquivos.ler_bytes(sn) if arquivos.eh_arquivo(sn) else b""
    sl_hash_depois = arquivos.hash_sha256(serverlist)
    sn_hash_depois = arquivos.hash_sha256(sn)

    erros_config = () if config_inalterado else ("Config.bin foi alterado durante o fluxo",)
    erros_sl = conferir_serverlist(sl_depois, esperado)
    try:
        sn_alvo = sn_esperado(sn_antes, esperado.grupos)
    except ValueError as exc:
        erros_sn: tuple[str, ...] = (f"sn.bin esperado invalido: {exc}",)
    else:
        erros_sn = conferir_sn(sn_depois, sn_alvo)
    erros = (*erros_config, *erros_sl, *erros_sn)
    serverlist_ok = not erros_sl
    sn_ok = not erros_sn
    return ResultadoValidacaoLauncher(
        ok=config_inalterado and serverlist_ok and sn_ok,
        client_dir=str(client_dir),
        canais_url=canais_url,
        canais_url_final=resposta.url_final,
        list_version=esperado.list_version,
        canais=esperado.total_canais,
        grupos=len(esperado.grupos),
        config_inalterado=config_inalterado,
        config_sha256_antes=config_antes,
        config_sha256_depois=config_depois,
        serverlist_ok=serverlist_ok,
        sn_ok=sn_ok,
        serverlist_sha256_antes=sl_hash_antes,
        serverlist_sha256_depois=sl_hash_depois,
        sn_sha256_antes=sn_hash_antes,
        sn_sha256_depois=sn_hash_depois,
        launcher_pid=launcher.pid if launcher is not None else 0,
        erros=erros,
    )
