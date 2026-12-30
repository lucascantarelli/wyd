"""Launcher e navegacao inicial: abertura do jogo com retry e selecao de servidor."""

from __future__ import annotations

from contextlib import suppress
from dataclasses import dataclass
from pathlib import Path

from wyd_automacao.aplicacao.tempo import RelogioMedido
from wyd_automacao.aplicacao.ui import clicar_cliente, focar
from wyd_automacao.dominio.coordenadas import (
    C_CANAL_1,
    C_CONECTAR_SELECAO,
    C_GRUPO_WYD,
    C_LAUNCHER_JOGAR,
)
from wyd_automacao.dominio.tela import pixel_aceso
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.entrada import Entrada
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.relogio import Relogio
from wyd_automacao.portas.tela import Tela


@dataclass(frozen=True, slots=True)
class ProcessoJanela:
    """Processo e handle da janela principal encontrada."""

    pid: int
    handle: int


def _procurar_janela(
    processos: Processos,
    janela: Janela,
    nome: str,
    pids_anteriores: tuple[int, ...] = (),
) -> ProcessoJanela | None:
    for pid in processos.pids_por_nome(nome):
        if pid in pids_anteriores:
            continue
        handle = janela.principal(pid)
        if handle:
            return ProcessoJanela(pid=pid, handle=handle)
    return None


def _pixel_aceso(tela: Tela, janela: Janela, handle: int) -> bool | None:
    try:
        area = janela.area_cliente(handle)
        imagem = tela.capturar_regiao(area.x + 400, area.y + 300, 1, 1)
        return pixel_aceso(imagem, 0, 0)
    except Exception:
        return None


def iniciar_launcher(
    *,
    processos: Processos,
    janela: Janela,
    arquivos: Arquivos,
    relogio: Relogio,
    client_dir: Path,
    timeout_s: float = 20.0,
    intervalo_s: float = 0.2,
    espera_janela_s: float = 1.6,
    pids_anteriores: tuple[int, ...] = (),
    sem_sincronizar_canais: bool = False,
) -> ProcessoJanela:
    """Inicia `WYDLauncher.exe` e espera a janela com prazo de 20 s.

    Com `sem_sincronizar_canais=True`, o launcher herda `WYD_LAUNCHER_SEM_CANAIS=1` e nao
    sobrescreve `serverlist.bin`/`sn.bin` adaptados pelo ECAP.
    """
    executavel = client_dir / "WYDLauncher.exe"
    if not arquivos.existe(executavel):
        raise RuntimeError(f"launcher nao encontrado: {executavel}")
    if sem_sincronizar_canais:
        processos.iniciar(
            executavel,
            client_dir,
            ambiente={"WYD_LAUNCHER_SEM_CANAIS": "1"},
        )
    else:
        processos.iniciar(executavel, client_dir)
    cron = RelogioMedido(relogio)
    encontrado: ProcessoJanela | None = None
    while True:
        encontrado = _procurar_janela(processos, janela, "WYDLauncher", pids_anteriores)
        if encontrado is not None:
            break
        if cron.decorrido >= timeout_s:
            raise RuntimeError("processo nao apareceu: WYDLauncher")
        cron.dormir(intervalo_s)
    cron.dormir(espera_janela_s)
    focar(janela, cron, encontrado.handle)
    return encontrado


def abrir_jogo(
    *,
    processos: Processos,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    relogio: Relogio,
    launcher: ProcessoJanela,
    timeout_wyd_s: float = 25.0,
    intervalo_poll_s: float = 0.2,
    intervalo_reclique_s: float = 7.0,
    timeout_carregamento_s: float = 35.0,
    intervalo_carregamento_s: float = 0.3,
    tempo_aceso_s: float = 0.8,
    pids_anteriores: tuple[int, ...] = (),
) -> ProcessoJanela:
    """Clica JOGAR e repete foco/clique a cada 7 s ate o `WYD` abrir."""
    cron = RelogioMedido(relogio)
    focar(janela, cron, launcher.handle)
    cron.dormir(0.25)
    clicar_cliente(janela, entrada, launcher.handle, *C_LAUNCHER_JOGAR)
    inicio_wyd = cron.decorrido
    proximo_reclique = inicio_wyd + intervalo_reclique_s
    encontrado: ProcessoJanela | None = None
    while cron.decorrido - inicio_wyd < timeout_wyd_s:
        encontrado = _procurar_janela(processos, janela, "WYD", pids_anteriores)
        if encontrado is not None:
            break
        if cron.decorrido >= proximo_reclique and janela.existe(launcher.handle):
            focar(janela, cron, launcher.handle)
            cron.dormir(0.25)
            clicar_cliente(janela, entrada, launcher.handle, *C_LAUNCHER_JOGAR)
            proximo_reclique = cron.decorrido + intervalo_reclique_s
        cron.dormir(intervalo_poll_s)
    if encontrado is None:
        raise RuntimeError("processo nao apareceu: WYD")
    fechar_launcher(processos=processos, janela=janela, relogio=cron, launcher=launcher)

    inicio_carga = cron.decorrido
    pronto_desde: float | None = None
    carregou = False
    while cron.decorrido - inicio_carga < timeout_carregamento_s:
        cron.dormir(intervalo_carregamento_s)
        aceso = _pixel_aceso(tela, janela, encontrado.handle)
        if aceso is not None:
            if aceso:
                if pronto_desde is None:
                    pronto_desde = cron.decorrido
                if cron.decorrido - pronto_desde >= tempo_aceso_s:
                    carregou = True
                    break
            else:
                pronto_desde = None
    if not carregou:
        raise RuntimeError("cliente WYD nao saiu da tela preta em 35s")
    cron.dormir(0.6)
    focar(janela, cron, encontrado.handle)
    return encontrado


def fechar_launcher(
    *,
    processos: Processos,
    janela: Janela,
    relogio: Relogio,
    launcher: ProcessoJanela,
) -> None:
    """Fecha a janela do launcher e encerra o processo se ele ainda estiver vivo."""
    if janela.existe(launcher.handle):
        with suppress(Exception):
            janela.fechar(launcher.handle)
    relogio.dormir(0.3)
    if processos.vivo(launcher.pid):
        processos.encerrar_sem_arvore(launcher.pid)


def entrar_selecao_servidor(
    *,
    janela: Janela,
    entrada: Entrada,
    relogio: Relogio,
    wyd: ProcessoJanela,
) -> None:
    """Reproduz `Enter-WydSelecaoServidor`: grupo WYD, canal 1 e Conectar."""
    cron = RelogioMedido(relogio)
    focar(janela, cron, wyd.handle)
    clicar_cliente(janela, entrada, wyd.handle, *C_GRUPO_WYD)
    cron.dormir(0.9)
    clicar_cliente(janela, entrada, wyd.handle, *C_CANAL_1)
    cron.dormir(0.25)
    clicar_cliente(janela, entrada, wyd.handle, *C_CONECTAR_SELECAO)
    cron.dormir(2.5)
