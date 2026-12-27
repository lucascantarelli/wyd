"""Casos de uso de pidfile, status e parada do relay de Restart."""

from __future__ import annotations

from pathlib import Path

from wyd_automacao.dominio.recuperacao import PidfileRelay
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.relogio import Relogio

ESPERA_PARADA_RELAY = 0.3
TENTATIVAS_PARADA_RELAY = 10


def ler_pid(arquivos: Arquivos, pidfile: Path) -> int | None:
    """Le o PID do pidfile; devolve None se ausente, invalido ou nao positivo."""
    if not arquivos.eh_arquivo(pidfile):
        return None
    try:
        texto = arquivos.ler_texto(pidfile).strip()
    except OSError:
        return None
    if not texto:
        return None
    try:
        pid = int(texto.splitlines()[0].strip())
    except ValueError:
        return None
    return pid if pid > 0 else None


_NOMES_RELAY_WINDOWS = frozenset({"python", "pythonw", "wyd-automacao", "wyd_automacao", "relay"})


def _parece_relay(argumentos: str | None, nome: str | None = None) -> bool:
    """Confirma o relay pela linha de comando (POSIX) ou pelo nome do processo (Windows)."""
    if argumentos is None:
        if nome is None:
            return True
        return nome.lower().removesuffix(".exe") in _NOMES_RELAY_WINDOWS
    minusculo = argumentos.lower()
    return "relay" in minusculo and ("wyd_automacao" in minusculo or "wyd-automacao" in minusculo)


def consultar_pidfile(
    pidfile: Path,
    *,
    arquivos: Arquivos,
    processos: Processos,
) -> PidfileRelay:
    """Informa o PID e se ele ainda esta vivo como processo de relay."""
    presente = arquivos.eh_arquivo(pidfile)
    pid = ler_pid(arquivos, pidfile) if presente else None
    vivo = bool(
        pid is not None
        and processos.vivo(pid)
        and _parece_relay(processos.argumentos(pid), processos.nome(pid))
    )
    return PidfileRelay(str(pidfile), presente, pid, vivo)


def verificar_pidfile(
    pidfile: Path,
    *,
    arquivos: Arquivos,
    processos: Processos,
) -> int | None:
    """Devolve o PID vivo ou remove o pidfile vencido/ocioso."""
    if not arquivos.eh_arquivo(pidfile):
        return None
    pid = ler_pid(arquivos, pidfile)
    if (
        pid is not None
        and processos.vivo(pid)
        and _parece_relay(processos.argumentos(pid), processos.nome(pid))
    ):
        return pid
    arquivos.remover(pidfile)
    return None


def escrever_pidfile(pidfile: Path, pid: int, *, arquivos: Arquivos) -> None:
    """Grava o PID do relay de forma atomica."""
    arquivos.escrever_atomico(pidfile, f"{pid}\n")


def remover_pidfile(pidfile: Path, pid: int, *, arquivos: Arquivos) -> None:
    """Remove o pidfile somente se ele ainda aponta para o PID informado."""
    if ler_pid(arquivos, pidfile) == pid:
        arquivos.remover(pidfile)


def parar_relay(
    pidfile: Path,
    *,
    arquivos: Arquivos,
    processos: Processos,
    relogio: Relogio,
    espera: float = ESPERA_PARADA_RELAY,
) -> bool:
    """Para o relay registrado no pidfile, como o bloco shell da recuperacao."""
    if not arquivos.eh_arquivo(pidfile):
        return True
    pid = ler_pid(arquivos, pidfile)
    if pid is None:
        arquivos.remover(pidfile)
        return True
    if not processos.vivo(pid):
        arquivos.remover(pidfile)
        return True
    if not _parece_relay(processos.argumentos(pid), processos.nome(pid)):
        arquivos.remover(pidfile)
        return True
    processos.encerrar(pid)
    for _ in range(TENTATIVAS_PARADA_RELAY):
        relogio.dormir(espera)
        if not processos.vivo(pid):
            arquivos.remover(pidfile)
            return True
    return False
