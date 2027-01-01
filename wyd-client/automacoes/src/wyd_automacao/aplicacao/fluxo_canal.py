"""Helpers dos fluxos com canal real: sessao, login, entrada, parada e estado."""

from __future__ import annotations

import json
import re
from collections.abc import Callable, Mapping
from contextlib import suppress
from dataclasses import dataclass
from pathlib import Path

from wyd_automacao.aplicacao.launcher import ProcessoJanela, abrir_jogo, iniciar_launcher
from wyd_automacao.aplicacao.leitura_ocr import ler_layout_pin, ler_regiao_ocr
from wyd_automacao.aplicacao.restauracao import RestauradorCliente
from wyd_automacao.aplicacao.sessao_captura import (
    TEMPO_STOP_INICIAL_S,
    Encerramento,
    garantir_backup,
    validar_entrada_sessao,
)
from wyd_automacao.aplicacao.tempo import RelogioMedido
from wyd_automacao.aplicacao.ui import (
    clicar_cliente,
    enviar_login_cliente,
    enviar_pin_cliente,
    focar,
)
from wyd_automacao.aplicacao.validacao import ColetorValidacao, esperar_log
from wyd_automacao.dominio.coordenadas import (
    C_CANAL_1,
    C_CANAL_2,
    C_CONECTAR_SELECAO,
    C_GRUPO_WYD,
    C_LOGIN,
    C_PAINEL_CONECTAR,
    C_PIN_CONFIRMAR,
)
from wyd_automacao.dominio.estado import interpretar_estado_cli
from wyd_automacao.dominio.ficha import FichaCaptura, ler_ficha
from wyd_automacao.dominio.login import Credenciais, LayoutPin, ResultadoParada
from wyd_automacao.dominio.originais import HASHES_ORIGINAIS
from wyd_automacao.dominio.sessao import SessaoCaptura
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.captura import Captura
from wyd_automacao.portas.entrada import Entrada
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.ocr import Ocr
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.relogio import Relogio
from wyd_automacao.portas.tela import Tela

ESPERA_ECAP_S = 12.0
INTERVALO_ECAP_S = 0.2
ESPERA_FECHAR_WYD_S = 0.9
ESPERA_HASH_WYD_S = 8.0
INTERVALO_HASH_WYD_S = 0.15
ESPERA_LAUNCHER_S = 0.2
TEMPO_STOP_FINAL_S = 10.0
ESPERA_PROXYING_S = 2.5
ESPERA_PIN_ABRE_S = 10.0
ESPERA_PIN_FECHA_S = 6.0
ESPERA_PIN_OK_S = 4.0
ESPERA_EM_CENA_S = 8.0
_PADRAO_PROXYING = re.compile(r'"event"\s*:\s*"status".*"state"\s*:\s*"proxying"')
_PADRAO_EVENTO_CLOSED = re.compile(r'"event"\s*:\s*"closed"')


@dataclass(frozen=True, slots=True)
class ResultadoEntradaCanal:
    """Sessao do servidor e personagem depois de `result=em_cena`."""

    sessao_servidor: int
    personagem: int
    linha_em_cena: str
    selecao_ocr: str = ""


def caminho_seguro_evidencia(ev_dir: Path, nome: str) -> Path:
    return ev_dir / f"{nome}.png"


def salvar_tela(
    *,
    tela: Tela,
    janela: Janela,
    relogio: Relogio,
    handle: int,
    ev_dir: Path,
    nome: str,
    salvar: bool,
    arquivos: Arquivos,
) -> str:
    """Reproduz `Save-TelaCtx`: foca, espera e salva a tela inteira."""
    if not salvar:
        return ""
    try:
        arquivos.garantir_diretorio(ev_dir)
        focar(janela, relogio, handle)
        relogio.dormir(0.15)
        caminho = caminho_seguro_evidencia(ev_dir, nome)
        imagem = tela.capturar_tela()
        tela.salvar(imagem, caminho)
        return str(caminho)
    except Exception:
        return ""


def salvar_tela_rotulada(
    *,
    tela: Tela,
    janela: Janela,
    relogio: Relogio,
    handle: int,
    ev_dir: Path,
    nome: str,
    salvar: bool,
    arquivos: Arquivos,
    svg: list[str],
    rotulo: str,
) -> str:
    """Salva a tela e registra o nome do PNG em `svg` quando gerado."""
    caminho = salvar_tela(
        tela=tela,
        janela=janela,
        relogio=relogio,
        handle=handle,
        ev_dir=ev_dir,
        nome=nome,
        salvar=salvar,
        arquivos=arquivos,
    )
    if caminho:
        svg.append(f"{rotulo}_tela='{Path(caminho).name}'")
    return caminho


def preparar_sessao_canal(
    *,
    captura: Captura,
    arquivos: Arquivos,
    relogio: Relogio,
    session_id: str,
    scenario: str,
    client_dir: Path,
    capture_root: Path,
    bin_dir: Path,
    logs_dir: Path,
    originais_dir: Path,
    operator: str,
    listen: str,
    peer: str,
    dois_canais: bool = True,
    canal2_host: str = "",
    hashes_originais: Mapping[str, str] = HASHES_ORIGINAIS,
) -> SessaoCaptura:
    """Sobe uma sessao de captura sem checar ECAP de outra sessao (dois clientes)."""
    validar_entrada_sessao(
        arquivos=arquivos,
        bin_dir=bin_dir,
        capture_root=capture_root,
        session_id=session_id,
    )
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
        listen=listen,
        peer=peer,
        dois_canais=dois_canais,
        canal2_host=canal2_host,
        sem_cliente_secs=900,
        max_sessao_secs=3600,
        ocioso_secs=600,
        espera_ready_s=90.0,
    )


def abrir_cliente(
    *,
    processos: Processos,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    arquivos: Arquivos,
    relogio: Relogio,
    client_dir: Path,
    ev_dir: Path,
    salvar: bool,
) -> tuple[ProcessoJanela, ProcessoJanela]:
    """Abre launcher + WYD de um cliente, salvando `01-launcher` e `02-selecao-servidor`."""
    launcher = iniciar_launcher(
        processos=processos,
        janela=janela,
        arquivos=arquivos,
        relogio=relogio,
        client_dir=client_dir,
        pids_anteriores=processos.pids_por_nome("WYDLauncher"),
        sem_sincronizar_canais=True,
    )
    salvar_tela(
        tela=tela,
        janela=janela,
        relogio=relogio,
        handle=launcher.handle,
        ev_dir=ev_dir,
        nome="01-launcher",
        salvar=salvar,
        arquivos=arquivos,
    )
    wyd = abrir_jogo(
        processos=processos,
        janela=janela,
        entrada=entrada,
        tela=tela,
        relogio=relogio,
        launcher=launcher,
        pids_anteriores=processos.pids_por_nome("WYD"),
    )
    area = janela.area_cliente(wyd.handle)
    if area.largura != 800 or area.altura != 600:
        raise RuntimeError(f"cliente abriu com area inesperada: {area.largura}x{area.altura}")
    salvar_tela(
        tela=tela,
        janela=janela,
        relogio=relogio,
        handle=wyd.handle,
        ev_dir=ev_dir,
        nome="02-selecao-servidor",
        salvar=salvar,
        arquivos=arquivos,
    )
    return launcher, wyd


def selecionar_servidor(
    *,
    janela: Janela,
    entrada: Entrada,
    relogio: Relogio,
    handle: int,
    canal: int,
) -> None:
    """Reproduz `SelecionarServidorVis` (canal 1 ou 2)."""
    cron = RelogioMedido(relogio)
    focar(janela, cron, handle)
    clicar_cliente(janela, entrada, handle, *C_GRUPO_WYD)
    cron.dormir(0.9)
    clicar_cliente(janela, entrada, handle, *(C_CANAL_1 if canal == 1 else C_CANAL_2))
    cron.dormir(0.25)
    clicar_cliente(janela, entrada, handle, *C_CONECTAR_SELECAO)
    cron.dormir(2.5)
    focar(janela, cron, handle)


def _tem_evento_sessao(arquivos: Arquivos, session_dir: Path, padrao: re.Pattern[str]) -> bool:
    events = session_dir / "events.jsonl"
    if not arquivos.eh_arquivo(events):
        return False
    try:
        return bool(padrao.search(arquivos.ler_texto(events)))
    except OSError:
        return False


def _esperar_evento_sessao(
    *,
    arquivos: Arquivos,
    session_dir: Path,
    padrao: re.Pattern[str],
    relogio: Relogio,
    timeout_s: float,
) -> bool:
    cron = RelogioMedido(relogio)
    while True:
        if _tem_evento_sessao(arquivos, session_dir, padrao):
            return True
        if cron.decorrido >= timeout_s:
            return False
        cron.dormir(0.1)


def executar_login_canal(
    *,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    relogio: Relogio,
    arquivos: Arquivos,
    captura: Captura,
    sessao: SessaoCaptura,
    bin_dir: Path,
    handle: int,
    ev_dir: Path,
    salvar: bool,
    credenciais: Credenciais,
    ler_log: Callable[[], tuple[str, ...]],
) -> None:
    """Reproduz `Invoke-LoginVis`: credenciais, PIN e `event=pin result=ok`."""
    cron = RelogioMedido(relogio)
    cursor = len(ler_log())
    session_dir = Path(sessao.session_dir)
    focar(janela, cron, handle)
    captura.marcar(sessao, "credencial-enviada", bin_dir=bin_dir)
    enviar_login_cliente(
        janela=janela,
        entrada=entrada,
        relogio=cron,
        handle=handle,
        usuario=credenciais.usuario,
        senha=credenciais.senha,
    )
    abriu = _esperar_evento_sessao(
        arquivos=arquivos,
        session_dir=session_dir,
        padrao=_PADRAO_PROXYING,
        relogio=cron,
        timeout_s=ESPERA_PROXYING_S,
    )
    if not abriu:
        focar(janela, cron, handle)
        clicar_cliente(janela, entrada, handle, *C_LOGIN)
        _ = _esperar_evento_sessao(
            arquivos=arquivos,
            session_dir=session_dir,
            padrao=_PADRAO_PROXYING,
            relogio=cron,
            timeout_s=ESPERA_PROXYING_S,
        )
    layout = LayoutPin()
    recusa = False
    pin_png = caminho_seguro_evidencia(ev_dir, "03-pin") if salvar else None
    inicio_pin = cron.decorrido
    while True:
        cron.dormir(0.25)
        if any("result=recusado" in linha for linha in ler_log()[cursor:]):
            recusa = True
            break
        layout = ler_layout_pin(
            tela=tela,
            janela=janela,
            handle=handle,
            capturar_png=pin_png,
        )
        if layout.total == 10:
            break
        if cron.decorrido - inicio_pin >= ESPERA_PIN_ABRE_S:
            break
    if recusa:
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle,
            ev_dir=ev_dir,
            nome="03-recusa-login",
            salvar=salvar,
            arquivos=arquivos,
        )
        raise RuntimeError("login recusado pelo servidor no cliente")
    if layout.total != 10:
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle,
            ev_dir=ev_dir,
            nome="03-pin-nao-abriu",
            salvar=salvar,
            arquivos=arquivos,
        )
        raise RuntimeError("tela do PIN nao apareceu")
    captura.marcar(sessao, "handshake_end", bin_dir=bin_dir)
    enviar_pin_cliente(entrada, cron, credenciais.pin, layout)
    cron.dormir(0.3)
    focar(janela, cron, handle)
    cron.dormir(0.25)
    clicar_cliente(janela, entrada, handle, *C_PIN_CONFIRMAR)
    cron.dormir(0.5)
    depois = ler_layout_pin(tela=tela, janela=janela, handle=handle)
    if depois.total >= 10:
        clicar_cliente(janela, entrada, handle, *C_PIN_CONFIRMAR)
        cron.dormir(0.5)
    fechou = False
    inicio_fecha = cron.decorrido
    while True:
        cron.dormir(0.25)
        depois = ler_layout_pin(tela=tela, janela=janela, handle=handle)
        if depois.total < 10:
            fechou = True
            break
        if cron.decorrido - inicio_fecha >= ESPERA_PIN_FECHA_S:
            break
    if not fechou:
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle,
            ev_dir=ev_dir,
            nome="03-pin-nao-fechou",
            salvar=salvar,
            arquivos=arquivos,
        )
        raise RuntimeError("PIN nao foi aceito")
    espera = esperar_log(
        ler_log=ler_log,
        desde=cursor,
        padrao=r"event=pin result=ok",
        timeout_s=ESPERA_PIN_OK_S,
        relogio=cron,
    )
    if not espera.ok:
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle,
            ev_dir=ev_dir,
            nome="03-sem-pin-ok",
            salvar=salvar,
            arquivos=arquivos,
        )
        raise RuntimeError("servidor nao registrou event=pin result=ok")
    cron.dormir(0.9)
    captura.marcar(sessao, "resposta", bin_dir=bin_dir)
    salvar_tela(
        tela=tela,
        janela=janela,
        relogio=cron,
        handle=handle,
        ev_dir=ev_dir,
        nome="04-selecao-personagem",
        salvar=salvar,
        arquivos=arquivos,
    )


def entrar_personagem(
    *,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    relogio: Relogio,
    arquivos: Arquivos,
    captura: Captura,
    sessao: SessaoCaptura,
    bin_dir: Path,
    handle: int,
    slot: int,
    modelo_x: int,
    ev_dir: Path,
    salvar: bool,
    ler_log: Callable[[], tuple[str, ...]],
    capturar_painel: bool = False,
    ocr: Ocr | None = None,
) -> ResultadoEntradaCanal:
    """Reproduz `EntrarPersonagemVis`: slot, Conectar e espera `result=em_cena`."""
    cron = RelogioMedido(relogio)
    selecao_ocr = ""
    cursor = len(ler_log())
    padrao = rf"result=em_cena sessao=(\d+) conta=\d+ personagem=(\d+) slot={slot}(?:\s|$)"
    linha = ""
    for _ in range(2):
        focar(janela, cron, handle)
        clicar_cliente(janela, entrada, handle, modelo_x, 404)
        cron.dormir(1.0)
        if capturar_painel and ocr is not None:
            salvar_tela(
                tela=tela,
                janela=janela,
                relogio=cron,
                handle=handle,
                ev_dir=ev_dir,
                nome="04-painel-personagem",
                salvar=salvar,
                arquivos=arquivos,
            )
            try:
                leitura = ler_regiao_ocr(
                    tela=tela,
                    ocr=ocr,
                    janela=janela,
                    arquivos=arquivos,
                    handle=handle,
                    regiao="painel_personagem",
                    temp_dir=ev_dir,
                    evidencias_dir=ev_dir if salvar else None,
                    nome_evidencia="painel-personagem",
                )
                selecao_ocr = leitura.texto
            except Exception:
                selecao_ocr = ""
        clicar_cliente(janela, entrada, handle, *C_PAINEL_CONECTAR)
        espera = esperar_log(
            ler_log=ler_log,
            desde=cursor,
            padrao=padrao,
            timeout_s=ESPERA_EM_CENA_S,
            relogio=cron,
        )
        if espera.ok:
            linha = espera.achadas[-1]
            break
        cron.dormir(0.5)
    if not linha:
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle,
            ev_dir=ev_dir,
            nome="04-sem-em-cena",
            salvar=salvar,
            arquivos=arquivos,
        )
        raise RuntimeError(f"em_cena nao observado para slot={slot}")
    achado = re.search(padrao, linha)
    sessao_servidor = int(achado.group(1)) if achado is not None else 0
    personagem = int(achado.group(2)) if achado is not None else 0
    cron.dormir(5.0)
    salvar_tela(
        tela=tela,
        janela=janela,
        relogio=cron,
        handle=handle,
        ev_dir=ev_dir,
        nome="05-mundo",
        salvar=salvar,
        arquivos=arquivos,
    )
    captura.marcar(sessao, "cena-carregada", bin_dir=bin_dir)
    return ResultadoEntradaCanal(sessao_servidor, personagem, linha, selecao_ocr)


def fechar_cliente_individual(
    *,
    processos: Processos,
    janela: Janela,
    arquivos: Arquivos,
    relogio: Relogio,
    client_dir: Path,
    wyd: ProcessoJanela | None,
    launcher: ProcessoJanela | None,
    manter_launcher: bool = False,
    hash_wyd: str = HASHES_ORIGINAIS["WYD.exe"],
) -> None:
    """Reproduz `Close-ClienteIndividual`: fecha o WYD deste cliente e espera o hash."""
    cron = RelogioMedido(relogio)
    if wyd is not None and processos.vivo(wyd.pid):
        with suppress(Exception):
            janela.fechar(wyd.handle)
        cron.dormir(ESPERA_FECHAR_WYD_S)
        if processos.vivo(wyd.pid):
            processos.encerrar(wyd.pid)
        inicio = cron.decorrido
        while (
            arquivos.hash_sha256(client_dir / "WYD.exe") != hash_wyd
            and cron.decorrido - inicio < ESPERA_HASH_WYD_S
        ):
            cron.dormir(INTERVALO_HASH_WYD_S)
    if not manter_launcher and launcher is not None and processos.vivo(launcher.pid):
        processos.encerrar(launcher.pid)
    cron.dormir(ESPERA_LAUNCHER_S)


def _pid_ecap_sessao(arquivos: Arquivos, session_dir: Path) -> int:
    caminho = session_dir / "cli-state.json"
    if not arquivos.eh_arquivo(caminho):
        return 0
    try:
        return interpretar_estado_cli(arquivos.ler_texto(caminho)).pid
    except OSError, ValueError:
        return 0


def solicitar_parada_sessao(
    *,
    captura: Captura,
    processos: Processos,
    arquivos: Arquivos,
    sessao: SessaoCaptura,
    bin_dir: Path,
) -> None:
    """Pede o `stop` inicial antes de fechar o cliente (`Start-ParadaSessao`)."""
    session_dir = Path(sessao.session_dir)
    if not processos.pids_por_nome("wyd-capture-endpoint"):
        return
    if _tem_evento_sessao(arquivos, session_dir, _PADRAO_EVENTO_CLOSED):
        return
    captura.parar(
        bin_dir / "wyd-captura.exe",
        Path(sessao.capture_root),
        sessao.session_id,
        TEMPO_STOP_INICIAL_S,
    )


def parar_sessao_cliente(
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
    wyd: ProcessoJanela | None,
    launcher: ProcessoJanela | None,
    hashes_originais: Mapping[str, str] = HASHES_ORIGINAIS,
    timeout_ecap_s: float = ESPERA_ECAP_S,
) -> Encerramento:
    """Reproduz `Complete-ParadaSessao` para um cliente (sem encerrar o outro)."""
    cron = RelogioMedido(relogio)
    session_dir = Path(sessao.session_dir)
    capture_root = Path(sessao.capture_root)
    cli = bin_dir / "wyd-captura.exe"
    solicitar_parada_sessao(
        captura=captura,
        processos=processos,
        arquivos=arquivos,
        sessao=sessao,
        bin_dir=bin_dir,
    )
    fechar_cliente_individual(
        processos=processos,
        janela=janela,
        arquivos=arquivos,
        relogio=cron,
        client_dir=client_dir,
        wyd=wyd,
        launcher=launcher,
        hash_wyd=hashes_originais["WYD.exe"],
    )
    pid_ecap = _pid_ecap_sessao(arquivos, session_dir)
    if pid_ecap > 0 and processos.vivo(pid_ecap):
        inicio = cron.decorrido
        while processos.vivo(pid_ecap) and cron.decorrido - inicio < timeout_ecap_s:
            cron.dormir(INTERVALO_ECAP_S)
        if processos.vivo(pid_ecap):
            processos.encerrar(pid_ecap)
            cron.dormir(0.3)
    restaurador = RestauradorCliente(arquivos, originais_dir, cron, hashes_originais)
    with suppress(Exception):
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
        ecap_ativo=processos.vivo(pid_ecap) if pid_ecap > 0 else False,
        wyd_ativo=processos.vivo(wyd.pid) if wyd is not None else False,
    )
    return Encerramento(
        parada=parada,
        ficha=ficha,
        launcher_ativo=processos.vivo(launcher.pid) if launcher is not None else False,
        stop_final_exit=stop_final_exit,
    )


def gravar_estado_ativo(
    *,
    arquivos: Arquivos,
    caminho: Path,
    campos: dict[str, object],
) -> None:
    """Grava `*-ativa.json` de forma atomica (fora do repositorio)."""
    arquivos.escrever_atomico(
        caminho,
        json.dumps(campos, ensure_ascii=True, indent=2) + "\n",
    )


def remover_estado_ativo(*, arquivos: Arquivos, caminho: Path) -> None:
    with suppress(Exception):
        if arquivos.existe(caminho):
            arquivos.remover(caminho)


def resultado_captura_cliente(
    *,
    id: str,
    rotulo: str,
    fim: Encerramento | None,
    coletor: ColetorValidacao,
    evidencia: str = "",
) -> bool:
    """Reproduz `Add-ResultadoCapturaVis`; adiciona CAP-0x ao coletor."""
    if fim is None or fim.ficha is None:
        coletor.adicionar(
            id=id,
            nome=f"Captura do cliente {rotulo}",
            esperado="captura completa, verify=0, restore=0, arquivos originais",
            observado="sem ficha de encerramento",
            status="FALHA",
        )
        return False
    ficha = fim.ficha
    parada = fim.parada
    ok = (
        ficha.completa
        and ficha.motivo == "stop"
        and parada.verify_exit == 0
        and parada.restore_exit == 0
        and parada.cliente_restaurado
        and parada.serverlist_original
        and parada.sn_original
        and not parada.ecap_ativo
        and not parada.wyd_ativo
        and not ficha.client_changed
    )
    observado = (
        f"completa={ficha.completa} motivo={ficha.motivo}"
        f" verify={parada.verify_exit} restore={parada.restore_exit}"
        f" cliente_restaurado={parada.cliente_restaurado}"
        f" arquivos_originais={parada.serverlist_original and parada.sn_original}"
        f" client_changed={ficha.client_changed}"
        f" processos_limpos={not parada.ecap_ativo and not parada.wyd_ativo}"
    )
    coletor.adicionar(
        id=id,
        nome=f"Captura do cliente {rotulo}",
        esperado=(
            "completa=true, motivo=stop, verify=0, restore=0, client_changed=false,"
            " arquivos originais, processos limpos"
        ),
        observado=observado,
        status="PASS" if ok else "FALHA",
        evidencia=evidencia,
    )
    return ok
