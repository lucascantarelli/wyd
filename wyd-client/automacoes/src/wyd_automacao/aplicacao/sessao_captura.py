"""Sessao de captura e encerramento (porte de Start/Stop-WydSessaoCaptura)."""

from __future__ import annotations

from collections.abc import Mapping
from contextlib import suppress
from dataclasses import dataclass
from pathlib import Path

from wyd_automacao.aplicacao.restauracao import RestauradorCliente
from wyd_automacao.dominio.ficha import FichaCaptura, ler_ficha
from wyd_automacao.dominio.log import ler_eventos_jsonl, tem_evento
from wyd_automacao.dominio.login import ResultadoParada
from wyd_automacao.dominio.originais import HASHES_ORIGINAIS, NOMES_ORIGINAIS
from wyd_automacao.dominio.sessao import SessaoCaptura
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.captura import Captura
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.relogio import Relogio

ESPERA_ECAP_S = 12.0
INTERVALO_ECAP_S = 0.2
ESPERA_FECHAR_WYD_S = 0.9
ESPERA_HASH_WYD_S = 8.0
INTERVALO_HASH_WYD_S = 0.15
ESPERA_LAUNCHER_S = 0.3
TEMPO_STOP_INICIAL_S = 5.0
TEMPO_STOP_FINAL_S = 10.0
NOME_CLI = "wyd-captura.exe"


@dataclass(frozen=True, slots=True)
class Encerramento:
    """Resultado de `parar_sessao`, com a ficha e o estado dos processos."""

    parada: ResultadoParada
    ficha: FichaCaptura | None
    launcher_ativo: bool
    stop_final_exit: int


def garantir_backup(
    *,
    arquivos: Arquivos,
    originais_dir: Path,
    client_dir: Path,
    hashes_originais: Mapping[str, str] = HASHES_ORIGINAIS,
) -> bool:
    """Reproduz `Backup-WydOriginais`: copia originais validos para fora do cliente."""
    ok = True
    arquivos.garantir_diretorio(originais_dir)
    for nome in NOMES_ORIGINAIS:
        esperado = hashes_originais[nome]
        origem = client_dir / nome
        destino = originais_dir / nome
        if arquivos.hash_sha256(origem) == esperado:
            if arquivos.hash_sha256(destino) != esperado:
                try:
                    arquivos.copiar(origem, destino)
                except OSError:
                    ok = False
        elif arquivos.hash_sha256(destino) != esperado:
            ok = False
    return ok


def _mensagem_processo_ativo(nome: str) -> str:
    if nome == "WYD":
        return "WYD.exe ja esta aberto; feche antes"
    if nome == "WYDLauncher":
        return "WYDLauncher.exe ja esta aberto; feche antes"
    return "ECAP anterior ainda ativo; pare a sessao antes"


def validar_entrada_sessao(
    *,
    arquivos: Arquivos,
    bin_dir: Path,
    capture_root: Path,
    session_id: str,
) -> Path:
    """Confere CLI/ECAP e ausencia de captura previa; devolve o diretorio da sessao."""
    cli = bin_dir / NOME_CLI
    ecap = bin_dir / "wyd-capture-endpoint.exe"
    if not arquivos.eh_arquivo(cli):
        raise RuntimeError(f"CLI ausente: {cli}")
    if not arquivos.eh_arquivo(ecap):
        raise RuntimeError(f"ECAP ausente: {ecap}")
    session_dir = capture_root / session_id
    if arquivos.eh_arquivo(session_dir / "capture.wydcap"):
        raise RuntimeError(f"sessao ja existe com captura: {session_dir}")
    return session_dir


def preparar_sessao(
    *,
    captura: Captura,
    processos: Processos,
    arquivos: Arquivos,
    relogio: Relogio,
    session_id: str,
    scenario: str,
    client_dir: Path,
    capture_root: Path,
    bin_dir: Path,
    logs_dir: Path,
    originais_dir: Path,
    operator: str = "Automacao Dev",
    hashes_originais: Mapping[str, str] = HASHES_ORIGINAIS,
) -> SessaoCaptura:
    """Recupera restos, garante backup, valida processos e inicia a captura."""
    validar_entrada_sessao(
        arquivos=arquivos,
        bin_dir=bin_dir,
        capture_root=capture_root,
        session_id=session_id,
    )
    ativos = {
        "WYD": processos.pids_por_nome("WYD"),
        "WYDLauncher": processos.pids_por_nome("WYDLauncher"),
        "wyd-capture-endpoint": processos.pids_por_nome("wyd-capture-endpoint"),
    }
    for nome, pids in ativos.items():
        if pids:
            raise RuntimeError(_mensagem_processo_ativo(nome))
    restaurador = RestauradorCliente(arquivos, originais_dir, relogio, hashes_originais)
    restaurador.restaurar(client_dir, capture_root=capture_root)
    if not garantir_backup(
        arquivos=arquivos,
        originais_dir=originais_dir,
        client_dir=client_dir,
        hashes_originais=hashes_originais,
    ):
        raise RuntimeError(
            f"originais do cliente indisponiveis ou corrompidos em {client_dir};"
            " recupere antes de iniciar"
        )
    return captura.iniciar(
        session_id=session_id,
        scenario=scenario,
        client_dir=client_dir,
        capture_root=capture_root,
        bin_dir=bin_dir,
        logs_dir=logs_dir,
        operator=operator,
    )


def fechar_cliente(
    *,
    processos: Processos,
    janela: Janela,
    arquivos: Arquivos,
    relogio: Relogio,
    client_dir: Path,
    hashes_originais: Mapping[str, str] = HASHES_ORIGINAIS,
) -> None:
    """Reproduz `Close-WydCliente`: fecha WYD/launcher e espera o WYD original."""
    pids = processos.pids_por_nome("WYD")
    if pids:
        for pid in pids:
            handle = janela.principal(pid)
            if handle:
                with suppress(Exception):
                    janela.fechar(handle)
        relogio.dormir(ESPERA_FECHAR_WYD_S)
        if processos.pids_por_nome("WYD"):
            processos.encerrar_por_nome("WYD")
        esperado = hashes_originais["WYD.exe"]
        passos = max(1, round(ESPERA_HASH_WYD_S / INTERVALO_HASH_WYD_S))
        for _ in range(passos):
            if arquivos.hash_sha256(client_dir / "WYD.exe") == esperado:
                break
            relogio.dormir(INTERVALO_HASH_WYD_S)
    processos.encerrar_por_nome("WYDLauncher")
    relogio.dormir(ESPERA_LAUNCHER_S)


def _tem_evento_closed(arquivos: Arquivos, session_dir: Path) -> bool:
    events = session_dir / "events.jsonl"
    if not arquivos.eh_arquivo(events):
        return False
    try:
        eventos = ler_eventos_jsonl(arquivos.ler_texto(events))
    except OSError:
        return False
    return tem_evento(eventos, "closed")


def parar_sessao(
    *,
    captura: Captura,
    processos: Processos,
    janela: Janela,
    arquivos: Arquivos,
    relogio: Relogio,
    sessao: SessaoCaptura,
    client_dir: Path,
    bin_dir: Path,
    originais_dir: Path,
    hashes_originais: Mapping[str, str] = HASHES_ORIGINAIS,
) -> Encerramento:
    """Reproduz `Stop-WydSessaoCaptura` e devolve ficha, hashes e processos."""
    capture_root = Path(sessao.capture_root)
    session_dir = Path(sessao.session_dir)
    cli = bin_dir / NOME_CLI
    if processos.pids_por_nome("wyd-capture-endpoint") and not _tem_evento_closed(
        arquivos, session_dir
    ):
        captura.parar(cli, capture_root, sessao.session_id, TEMPO_STOP_INICIAL_S)
    fechar_cliente(
        processos=processos,
        janela=janela,
        arquivos=arquivos,
        relogio=relogio,
        client_dir=client_dir,
        hashes_originais=hashes_originais,
    )
    passos = max(1, round(ESPERA_ECAP_S / INTERVALO_ECAP_S))
    for _ in range(passos):
        if not processos.pids_por_nome("wyd-capture-endpoint"):
            break
        relogio.dormir(INTERVALO_ECAP_S)
    processos.encerrar_por_nome("WYDLauncher")
    restaurador = RestauradorCliente(arquivos, originais_dir, relogio, hashes_originais)
    restaurador.restaurar(client_dir, session_dir=session_dir, capture_root=capture_root)
    stop_final_exit = (
        captura.parar(cli, capture_root, sessao.session_id, TEMPO_STOP_FINAL_S)
        if arquivos.eh_arquivo(cli)
        else 127
    )
    captura.finalizar_inicio(sessao)
    verify_exit = -1
    restore_exit = -1
    if arquivos.eh_arquivo(session_dir / "capture.wydcap") and arquivos.eh_arquivo(cli):
        verify_exit = captura.verificar(cli, capture_root, sessao.session_id, TEMPO_STOP_FINAL_S)
        restore_exit = captura.restaurar(cli, capture_root, sessao.session_id, TEMPO_STOP_FINAL_S)
    # A CLI repoe o backup da sessao; o original validado tem a palavra final.
    with suppress(Exception):
        restaurador.restaurar(client_dir, session_dir=session_dir, capture_root=capture_root)
    ficha_path = session_dir / "ficha.md"
    ficha: FichaCaptura | None = None
    if arquivos.eh_arquivo(ficha_path):
        ficha = ler_ficha(arquivos.ler_texto(ficha_path))
    estado = restaurador.estado(client_dir)
    parada = ResultadoParada(
        completa=ficha.completa if ficha is not None else False,
        motivo=ficha.motivo if ficha is not None else "",
        verify_exit=verify_exit,
        restore_exit=restore_exit,
        cliente_restaurado=estado.wyd_original,
        serverlist_original=estado.serverlist_original,
        sn_original=estado.sn_original,
        ecap_ativo=bool(processos.pids_por_nome("wyd-capture-endpoint")),
        wyd_ativo=bool(processos.pids_por_nome("WYD")),
    )
    return Encerramento(
        parada=parada,
        ficha=ficha,
        launcher_ativo=bool(processos.pids_por_nome("WYDLauncher")),
        stop_final_exit=stop_final_exit,
    )
