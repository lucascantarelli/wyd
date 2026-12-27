"""Vigia de processo: recupera a sessao se o processo principal morrer sem parada limpa."""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

from wyd_automacao.aplicacao.recuperacao_sessao import (
    RecuperadorSessao,
    ResultadoRecuperacaoSessao,
)
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.relogio import Relogio

INTERVALO_GUARDA_S = 0.35


@dataclass(frozen=True, slots=True)
class ParametrosVigia:
    """Dados fixos do processo de guarda."""

    pai: int
    session_id: str
    capture_root: Path
    client_dir: Path
    bin_dir: Path
    parar: Path | None = None
    logs_dir: Path | None = None
    incompletas_root: Path | None = None


def _registrar(arquivos: Arquivos, relogio: Relogio, log_arquivo: Path | None, texto: str) -> None:
    if log_arquivo is None:
        return
    linha = f"{relogio.agora_utc()[:19]} {texto}\n"
    try:
        arquivos.anexar_texto(log_arquivo, linha)
    except OSError:
        return


def vigiar(
    *,
    parametros: ParametrosVigia,
    arquivos: Arquivos,
    processos: Processos,
    relogio: Relogio,
    recuperador: RecuperadorSessao,
    log_arquivo: Path | None = None,
    ao_recuperar: Callable[[ResultadoRecuperacaoSessao], None] | None = None,
    intervalo_s: float = INTERVALO_GUARDA_S,
) -> ResultadoRecuperacaoSessao | None:
    """Espera o pai morrer sem parada limpa e recupera a sessao; devolve o resultado."""
    _registrar(
        arquivos,
        relogio,
        log_arquivo,
        f"guarda iniciada sessao={parametros.session_id} pai={parametros.pai}",
    )
    while True:
        relogio.dormir(intervalo_s)
        if parametros.parar is not None and arquivos.eh_arquivo(parametros.parar):
            _registrar(arquivos, relogio, log_arquivo, "parada solicitada pelo processo principal")
            return None
        if not processos.vivo(parametros.pai):
            break
    _registrar(arquivos, relogio, log_arquivo, "processo principal encerrou sem parada limpa")
    resultado = recuperador.recuperar(
        parametros.session_id,
        capture_root=parametros.capture_root,
        client_dir=parametros.client_dir,
        bin_dir=parametros.bin_dir,
        motivo="guarda",
        logs_dir=parametros.logs_dir,
        incompletas_root=parametros.incompletas_root,
    )
    _registrar(
        arquivos,
        relogio,
        log_arquivo,
        f"recuperacao ok={resultado.ok} wyd={resultado.wyd_original}"
        f" serverlist={resultado.serverlist_original} sn={resultado.sn_original}"
        f" processos={resultado.processos_limpos} sessao={resultado.sessao_final}",
    )
    if ao_recuperar is not None:
        ao_recuperar(resultado)
    return resultado
