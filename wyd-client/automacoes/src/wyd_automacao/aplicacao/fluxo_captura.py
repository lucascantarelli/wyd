"""Captura automatica no mundo: login, entrada, acoes do cenario e encerramento."""

from __future__ import annotations

import json
import re
from collections.abc import Callable, Mapping
from contextlib import suppress
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from wyd_automacao.adaptadores.apoio_troca_canal import ApoioTrocaCanal
from wyd_automacao.aplicacao.fluxo_canal import (
    _PADRAO_PROXYING,
    ESPERA_PROXYING_S,
    _esperar_evento_sessao,
    abrir_cliente,
    entrar_personagem,
    executar_login_canal,
    parar_sessao_cliente,
    preparar_sessao_canal,
    salvar_tela,
    selecionar_servidor,
)
from wyd_automacao.aplicacao.launcher import ProcessoJanela
from wyd_automacao.aplicacao.navegacao import navegar_rota_visibilidade
from wyd_automacao.aplicacao.sessao_captura import Encerramento
from wyd_automacao.aplicacao.tempo import RelogioMedido
from wyd_automacao.aplicacao.ui import (
    clicar_cliente,
    focar,
    limpar_campo_cliente,
)
from wyd_automacao.dominio.coordenadas import (
    C_CAMPO_ID,
    C_CAMPO_SENHA,
    C_LOGIN,
    C_MENU_ESC_PERSONAGEM,
    C_MENU_ESC_SERVIDOR,
    C_MENU_SERVIDOR_WYD2,
    C_PAINEL_CONECTAR,
    C_PORTAL_TELEPORTE,
)
from wyd_automacao.dominio.ficha import FichaCaptura
from wyd_automacao.dominio.login import Credenciais
from wyd_automacao.dominio.originais import HASHES_ORIGINAIS
from wyd_automacao.dominio.rota_visibilidade import ETAPAS_ARMIA, ponto_de_clique
from wyd_automacao.dominio.roteiro_captura import CenarioCaptura
from wyd_automacao.dominio.sessao import SessaoCaptura
from wyd_automacao.dominio.tela import pixel_portal_claro
from wyd_automacao.dominio.teleporte import ultima_posicao_vis
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.captura import Captura
from wyd_automacao.portas.entrada import Entrada
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.log_servidor import LogServidor
from wyd_automacao.portas.ocr import Ocr
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.relogio import Relogio
from wyd_automacao.portas.tela import Tela

PROCESSOS_VERIFICADOS = ("WYD", "WYDLauncher", "wyd-capture-endpoint", "wyd-captura")
SENHA_INVALIDA = "credencial-invalida-automacao"
ESPERA_RECUSA_S = 20.0
ESPERA_TELEPORTE_S = 12.0
ESPERA_PASSO_S = 4.0
_PONTO_FORA_PORTAL = (520, 300)
MODELO_X_POR_SLOT = {0: 654, 1: 485}


@dataclass(frozen=True, slots=True)
class DependenciasCapturaMundo:
    """Configuracao da captura automatica de um cenario no mundo."""

    sessao_id: str
    cenario: CenarioCaptura
    client_dir: Path
    capture_root: Path
    bin_dir: Path
    logs_dir: Path
    originais_dir: Path
    evidencias_dir: Path
    credenciais_admin: Credenciais | None = None
    operador: str = "Automacao Dev"
    listen: str = "127.0.0.2:8281"
    peer: str = "127.0.0.1:8281"
    peer_canal2: str = ""
    canal: int = 1
    slot: int = 0
    credencial_invalida: bool = False
    salvar_evidencias: bool = True
    hashes_originais: Mapping[str, str] = HASHES_ORIGINAIS

    def modelo_x(self) -> int:
        return MODELO_X_POR_SLOT.get(self.slot, 654)


@dataclass(frozen=True, slots=True)
class ResultadoCapturaMundo:
    """Resultado da captura automatica com resumo, linhas e codigo de saida."""

    ok: bool
    codigo_saida: int
    linhas: tuple[str, ...]
    evidencias: Path
    resumo_json: Path
    resumo: dict[str, Any]


def _ficha_dict(ficha: FichaCaptura | None) -> dict[str, Any] | None:
    if ficha is None:
        return None
    return {
        "Completa": ficha.completa,
        "Motivo": ficha.motivo,
        "ClientChanged": ficha.client_changed,
        "Registros": ficha.registros,
        "BytesC2S": ficha.bytes_c2s,
        "BytesS2C": ficha.bytes_s2c,
        "ShaBruto": ficha.sha_bruto,
    }


def _dialogo_portal_detectado(*, tela: Tela, janela: Janela, handle: int) -> bool:
    try:
        area = janela.area_cliente(handle)
        imagem = tela.capturar_regiao(
            area.x + C_PORTAL_TELEPORTE[0], area.y + C_PORTAL_TELEPORTE[1], 1, 1
        )
        return pixel_portal_claro(imagem, 0, 0)
    except Exception:
        return False


def _esperar_padrao(
    *,
    ler_log: Callable[[], tuple[str, ...]],
    desde: int,
    padrao: str,
    timeout_s: float,
    relogio: RelogioMedido,
) -> tuple[bool, str]:
    compilado = re.compile(padrao)
    inicio = relogio.decorrido
    while True:
        linhas = ler_log()[desde:]
        achadas = [linha for linha in linhas if compilado.search(linha)]
        if achadas:
            return True, achadas[-1]
        if relogio.decorrido - inicio >= timeout_s:
            return False, ""
        relogio.dormir(0.25)


def _salvar_evidencia(
    *,
    tela: Tela,
    arquivos: Arquivos,
    ev_dir: Path,
    nome: str,
    salvar: bool,
) -> str:
    if not salvar:
        return ""
    arquivos.garantir_diretorio(ev_dir)
    caminho = ev_dir / f"{nome}.png"
    tela.salvar(tela.capturar_tela(), caminho)
    return str(caminho)


def _entrar_cliente(
    *,
    deps: DependenciasCapturaMundo,
    captura: Captura,
    credenciais: Credenciais,
    log_canal: LogServidor,
    processos: Processos,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    arquivos: Arquivos,
    cron: RelogioMedido,
    sessao: SessaoCaptura,
    svg: list[str],
    ocr: Ocr | None,
) -> tuple[ProcessoJanela, ProcessoJanela, int, int, str]:
    """Abre cliente, seleciona servidor, faz login e entra no personagem."""

    def ler_log() -> tuple[str, ...]:
        return log_canal.linhas()

    ev_dir = deps.evidencias_dir
    launcher, wyd = abrir_cliente(
        processos=processos,
        janela=janela,
        entrada=entrada,
        tela=tela,
        arquivos=arquivos,
        relogio=cron,
        client_dir=deps.client_dir,
        ev_dir=ev_dir,
        salvar=deps.salvar_evidencias,
    )
    handle = wyd.handle
    selecionar_servidor(
        janela=janela,
        entrada=entrada,
        relogio=cron,
        handle=handle,
        canal=deps.canal,
    )
    salvar_tela(
        tela=tela,
        janela=janela,
        relogio=cron,
        handle=handle,
        ev_dir=ev_dir,
        nome="03-login",
        salvar=deps.salvar_evidencias,
        arquivos=arquivos,
    )
    if deps.credencial_invalida:
        cursor = len(ler_log())
        session_dir = Path(sessao.session_dir)
        captura.marcar(sessao, "credencial-enviada", bin_dir=deps.bin_dir)
        svg.append("credencial-enviada")
        focar(janela, cron, handle)
        limpar_campo_cliente(janela, entrada, cron, handle, C_CAMPO_ID)
        entrada.enviar_texto(credenciais.usuario)
        cron.dormir(0.1)
        limpar_campo_cliente(janela, entrada, cron, handle, C_CAMPO_SENHA)
        entrada.enviar_texto(SENHA_INVALIDA)
        cron.dormir(0.1)
        clicar_cliente(janela, entrada, handle, *C_LOGIN)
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
        captura.marcar(sessao, "handshake_end", bin_dir=deps.bin_dir)
        svg.append("handshake_end")
        recusado, linha = _esperar_padrao(
            ler_log=ler_log,
            desde=cursor,
            padrao=r"result=recusado",
            timeout_s=ESPERA_RECUSA_S,
            relogio=cron,
        )
        cron.dormir(0.5)
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle,
            ev_dir=ev_dir,
            nome="03-recusa",
            salvar=deps.salvar_evidencias,
            arquivos=arquivos,
        )
        captura.marcar(sessao, "resposta", bin_dir=deps.bin_dir)
        svg.append("resposta")
        svg.append("recusa_observada" if recusado else "sem_recusa")
        svg.append(f"recusa_linha={linha}")
        return launcher, wyd, 0, 0, ""
    executar_login_canal(
        janela=janela,
        entrada=entrada,
        tela=tela,
        relogio=cron,
        arquivos=arquivos,
        captura=captura,
        sessao=sessao,
        bin_dir=deps.bin_dir,
        handle=handle,
        ev_dir=ev_dir,
        salvar=deps.salvar_evidencias,
        credenciais=credenciais,
        ler_log=ler_log,
    )
    svg.extend(("credencial-enviada", "handshake_end", "resposta"))
    res = entrar_personagem(
        janela=janela,
        entrada=entrada,
        tela=tela,
        relogio=cron,
        arquivos=arquivos,
        captura=captura,
        sessao=sessao,
        bin_dir=deps.bin_dir,
        handle=handle,
        slot=deps.slot,
        modelo_x=deps.modelo_x(),
        ev_dir=ev_dir,
        salvar=deps.salvar_evidencias,
        ler_log=ler_log,
        capturar_painel=deps.cenario.capturar_painel,
        ocr=ocr,
    )
    if res.selecao_ocr:
        svg.append(f"selecao_ocr={res.selecao_ocr}")
    svg.append("cena-carregada")
    return launcher, wyd, res.sessao_servidor, res.personagem, res.linha_em_cena


def _acao_teleporte(
    *,
    deps: DependenciasCapturaMundo,
    captura: Captura,
    sessao: SessaoCaptura,
    log_canal: LogServidor,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    arquivos: Arquivos,
    cron: RelogioMedido,
    handle: int,
    sessao_servidor: int,
    svg: list[str],
) -> bool:
    """Armia (spawn) -> portal -> Noatum, marcando `mapa-trocado` quando observado."""

    def ler_log() -> tuple[str, ...]:
        return log_canal.linhas()

    ev_dir = deps.evidencias_dir
    nav = navegar_rota_visibilidade(
        janela=janela,
        entrada=entrada,
        relogio=cron,
        handle=handle,
        ler_log=ler_log,
        sessao_id=sessao_servidor,
        fase="armia",
        timeout_s=75.0,
        tolerancia_origem=0,
        exigir_origem=True,
        usar_fallback=False,
        espera_ociosa_s=0.05,
        timeout_inicial_s=1.8,
    )
    svg.append(f"navegacao_ok={nav.ok} pos={nav.x},{nav.y}")
    if not nav.ok:
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle,
            ev_dir=ev_dir,
            nome="06-portal-nao-chegou",
            salvar=deps.salvar_evidencias,
            arquivos=arquivos,
        )
        return False
    padrao = (
        rf"result=teleporte sessao={sessao_servidor} pos_x=(-?\d+) pos_y=(-?\d+)"
        r" destino_x=(-?\d+) destino_y=(-?\d+)"
    )
    antes = len(ler_log())
    achado = False
    linha = ""
    for _ in range(3):
        if _dialogo_portal_detectado(tela=tela, janela=janela, handle=handle):
            focar(janela, cron, handle)
            clicar_cliente(janela, entrada, handle, *C_PORTAL_TELEPORTE)
        else:
            focar(janela, cron, handle)
            clicar_cliente(janela, entrada, handle, *_PONTO_FORA_PORTAL)
            cron.dormir(0.4)
            _ = navegar_rota_visibilidade(
                janela=janela,
                entrada=entrada,
                relogio=cron,
                handle=handle,
                ler_log=ler_log,
                sessao_id=sessao_servidor,
                fase="armia",
                timeout_s=6.0,
                usar_fallback=False,
                espera_ociosa_s=0.05,
                timeout_inicial_s=1.8,
            )
            focar(janela, cron, handle)
            clicar_cliente(janela, entrada, handle, *C_PORTAL_TELEPORTE)
        achado, linha = _esperar_padrao(
            ler_log=ler_log,
            desde=antes,
            padrao=padrao,
            timeout_s=ESPERA_TELEPORTE_S,
            relogio=cron,
        )
        if achado:
            break
        antes = len(ler_log())
    if not achado:
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle,
            ev_dir=ev_dir,
            nome="06-sem-teleporte",
            salvar=deps.salvar_evidencias,
            arquivos=arquivos,
        )
        svg.append("teleporte=nao_observado")
        return False
    cron.dormir(1.0)
    salvar_tela(
        tela=tela,
        janela=janela,
        relogio=cron,
        handle=handle,
        ev_dir=ev_dir,
        nome="06-teleporte-noatum",
        salvar=deps.salvar_evidencias,
        arquivos=arquivos,
    )
    pos = ultima_posicao_vis(ler_log(), sessao_servidor)
    captura.marcar(sessao, "mapa-trocado", bin_dir=deps.bin_dir)
    svg.append("mapa-trocado")
    svg.append(f"teleporte='{linha}' pos_depois={pos.x},{pos.y}")
    return True


def _acao_mover(
    *,
    deps: DependenciasCapturaMundo,
    captura: Captura,
    sessao: SessaoCaptura,
    log_canal: LogServidor,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    arquivos: Arquivos,
    cron: RelogioMedido,
    handle: int,
    sessao_servidor: int,
    svg: list[str],
) -> bool:
    """Andar por cliques; marca `andar-inicio` no primeiro passo observado."""

    def ler_log() -> tuple[str, ...]:
        return log_canal.linhas()

    ev_dir = deps.evidencias_dir
    padrao = rf"result=passo sessao={sessao_servidor} pos_x=(-?\d+) pos_y=(-?\d+)"
    posicao = ultima_posicao_vis(ler_log(), sessao_servidor)
    x, y = (posicao.x, posicao.y) if posicao.ok else (2096, 2096)
    marcou = False
    passos: list[str] = []
    for indice, faixa in enumerate(ETAPAS_ARMIA[:4]):
        px, py = ponto_de_clique(x, y, faixa)
        antes = len(ler_log())
        focar(janela, cron, handle)
        clicar_cliente(janela, entrada, handle, px, py)
        ok, linha = _esperar_padrao(
            ler_log=ler_log,
            desde=antes,
            padrao=padrao,
            timeout_s=ESPERA_PASSO_S,
            relogio=cron,
        )
        if ok:
            achado = re.search(padrao, linha)
            if achado is not None:
                x, y = int(achado.group(1)), int(achado.group(2))
            passos.append(linha)
            if not marcou:
                captura.marcar(sessao, "andar-inicio", bin_dir=deps.bin_dir)
                svg.append("andar-inicio")
                marcou = True
            salvar_tela(
                tela=tela,
                janela=janela,
                relogio=cron,
                handle=handle,
                ev_dir=ev_dir,
                nome=f"07-passo-{indice + 1}",
                salvar=deps.salvar_evidencias,
                arquivos=arquivos,
            )
        cron.dormir(0.2)
    svg.append(f"passos={len(passos)}")
    if passos:
        svg.append(f"ultimo_passo='{passos[-1]}'")
    return bool(passos)


def _abrir_menu_esc(
    *,
    deps: DependenciasCapturaMundo,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    arquivos: Arquivos,
    cron: RelogioMedido,
    handle: int,
) -> None:
    focar(janela, cron, handle)
    entrada.tecla("ESC")
    cron.dormir(1.0)
    salvar_tela(
        tela=tela,
        janela=janela,
        relogio=cron,
        handle=handle,
        ev_dir=deps.evidencias_dir,
        nome="06-menu-esc",
        salvar=deps.salvar_evidencias,
        arquivos=arquivos,
    )


def _acao_esc_personagem(
    *,
    deps: DependenciasCapturaMundo,
    log_canal: LogServidor,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    arquivos: Arquivos,
    cron: RelogioMedido,
    handle: int,
    svg: list[str],
) -> bool:
    """ESC -> Personagem: clica a opcao e exige `result=logout_explicito`."""
    desde = len(log_canal.linhas())
    _abrir_menu_esc(
        deps=deps,
        janela=janela,
        entrada=entrada,
        tela=tela,
        arquivos=arquivos,
        cron=cron,
        handle=handle,
    )
    focar(janela, cron, handle)
    clicar_cliente(janela, entrada, handle, *C_MENU_ESC_PERSONAGEM)
    achado, linha = _esperar_padrao(
        ler_log=lambda: log_canal.linhas(),
        desde=desde,
        padrao=r"result=logout_explicito",
        timeout_s=12.0,
        relogio=cron,
    )
    cron.dormir(4.2 if achado else 1.5)
    salvar_tela(
        tela=tela,
        janela=janela,
        relogio=cron,
        handle=handle,
        ev_dir=deps.evidencias_dir,
        nome="07-selecao-apos-logout" if achado else "07-sem-logout",
        salvar=deps.salvar_evidencias,
        arquivos=arquivos,
    )
    if achado:
        svg.append(f"logout_explicito='{linha}'")
    else:
        svg.append("logout_explicito=nao_observado")
    return achado


def _debug_mem_troca(handle: int, svg: list[str], marca: str) -> None:
    import ctypes
    from ctypes import wintypes

    try:
        pid = wintypes.DWORD()
        ctypes.windll.user32.GetWindowThreadProcessId(handle, ctypes.byref(pid))
        k32 = ctypes.windll.kernel32
        k32.OpenProcess.restype = wintypes.HANDLE
        processo = k32.OpenProcess(0x0410, False, pid.value)

        def ler(endereco: int, tamanho: int) -> bytes:
            buf = ctypes.create_string_buffer(tamanho)
            lidos = ctypes.c_size_t()
            ok = k32.ReadProcessMemory(
                processo, ctypes.c_void_p(endereco), buf, tamanho, ctypes.byref(lidos)
            )
            return buf.raw[: lidos.value] if ok else b""

        def dword(endereco: int) -> int | None:
            dados = ler(endereco, 4)
            return int.from_bytes(dados, "little") if len(dados) == 4 else None

        def texto(endereco: int, tamanho: int = 64) -> str:
            return ler(endereco, tamanho).split(b"\0", 1)[0].decode("latin-1", "replace")

        conexao = dword(0x277C01C)
        aberta = dword(conexao) if conexao else None
        objeto = dword(0x6F0AB0)
        fila = dword(objeto + 0x26E58) if objeto else None
        estado = dword(objeto + 0x24) if objeto else None
        quando = dword(objeto + 0x26E54) if objeto else None
        usuario = dword(0x277C024)
        grupo = dword(usuario + 0x2179C) if usuario else None
        canal = dword(usuario + 0x217A0) if usuario else None
        destino_net = dword(0x277C018)
        destino = texto(destino_net + 0x60) if destino_net else ""
        tabela: list[str] = []
        if grupo is not None:
            for g in range(max(0, grupo - 1), min(10, grupo + 2)):
                for c in range(4):
                    valor = texto(0x11D8CB8 + g * 0x2C0 + c * 0x40, 48)
                    tabela.append(f"g{g}c{c}={valor!r}")
        k32.CloseHandle(processo)
        import subprocess

        net = subprocess.run(
            ["netstat", "-ano", "-p", "tcp"], capture_output=True, text=True, timeout=5
        ).stdout
        sockets = [
            " ".join(linha.split()) for linha in net.splitlines() if ":8281" in linha
        ]
        proc = subprocess.run(
            ["tasklist", "/FI", "IMAGENAME eq wyd-capture-endpoint.exe"],
            capture_output=True,
            text=True,
            timeout=5,
        ).stdout
        vivo = "wyd-capture-endpoint.exe" in proc
        svg.append(
            f"{marca}: conn=0x{conexao or 0:x} aberta={aberta} fila={fila} "
            f"estado={estado} quando={quando} grupo={grupo} canal={canal} "
            f"destino={destino!r} tabela={tabela} ecap_vivo={vivo} sockets={sockets}"
        )
    except Exception as erro:  # noqa: BLE001 - diagnostico temporario
        svg.append(f"{marca}: erro={erro}")


def _acao_esc_servidor(
    *,
    deps: DependenciasCapturaMundo,
    log_canal: LogServidor,
    log_canal2: LogServidor | None,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    arquivos: Arquivos,
    cron: RelogioMedido,
    handle: int,
    svg: list[str],
) -> bool:
    """ESC -> Servidor -> WYD-2: troca de sessao para o canal 2 sem login/PIN."""
    if log_canal2 is None or not deps.peer_canal2:
        svg.append("troca_canal=sem_peer_canal2")
        return False

    def ler2() -> tuple[str, ...]:
        return log_canal2.linhas()

    desde = len(log_canal.linhas())
    desde2 = len(ler2())
    apoio = ApoioTrocaCanal(deps.peer_canal2)
    try:
        _abrir_menu_esc(
            deps=deps,
            janela=janela,
            entrada=entrada,
            tela=tela,
            arquivos=arquivos,
            cron=cron,
            handle=handle,
        )
        focar(janela, cron, handle)
        clicar_cliente(janela, entrada, handle, *C_MENU_ESC_SERVIDOR)
        cron.dormir(1.2)
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle,
            ev_dir=deps.evidencias_dir,
            nome="06-menu-servidor",
            salvar=deps.salvar_evidencias,
            arquivos=arquivos,
        )
        focar(janela, cron, handle)
        clicar_cliente(janela, entrada, handle, *C_MENU_SERVIDOR_WYD2)
        cron.dormir(0.8)
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle,
            ev_dir=deps.evidencias_dir,
            nome="07-canal2-selecionado",
            salvar=deps.salvar_evidencias,
            arquivos=arquivos,
        )
        focar(janela, cron, handle)
        clicar_cliente(janela, entrada, handle, *C_MENU_SERVIDOR_WYD2)
        achado, linha = _esperar_padrao(
            ler_log=lambda: log_canal.linhas(),
            desde=desde,
            padrao=r"result=troca_(emitida|recusada)|troca de canal",
            timeout_s=5.0,
            relogio=cron,
        )
        if not achado:
            svg.append("troca_canal=nao_observada")
            return False
        svg.append(f"troca_canal='{linha}'")
        cron.dormir(0.5)
        focar(janela, cron, handle)
        entrada.tecla("ESC")
        cron.dormir(0.8)
        focar(janela, cron, handle)
        entrada.tecla("ESC")
        cron.dormir(0.8)
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle,
            ev_dir=deps.evidencias_dir,
            nome="08a-apos-troca",
            salvar=deps.salvar_evidencias,
            arquivos=arquivos,
        )
        _debug_mem_troca(handle, svg, "mem_esc")
        achado2 = False
        linha2 = ""
        for indice in range(4):
            achado2, linha2 = _esperar_padrao(
                ler_log=ler2,
                desde=desde2,
                padrao=r"result=(token_aceito|troca_recusada)",
                timeout_s=5.0,
                relogio=cron,
            )
            if achado2:
                break
            _debug_mem_troca(handle, svg, f"mem_espera_{indice}")
        cron.dormir(1.0)
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle,
            ev_dir=deps.evidencias_dir,
            nome="08-transicao-canal2",
            salvar=deps.salvar_evidencias,
            arquivos=arquivos,
        )
        _debug_mem_troca(handle, svg, "mem_fim")
        if not achado2:
            svg.append("canal2_transicao=nao_observada")
            return False
        svg.append(f"canal2_transicao='{linha2}'")
        if "token_aceito" not in linha2:
            return False
        cron.dormir(2.0)
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle,
            ev_dir=deps.evidencias_dir,
            nome="09-canal2-selecao-personagem",
            salvar=deps.salvar_evidencias,
            arquivos=arquivos,
        )
        padrao_em_cena = (
            rf"result=em_cena sessao=(\d+) conta=\d+ personagem=(\d+) slot={deps.slot}(?:\s|$)"
        )
        linha_em_cena2 = ""
        modelo_x = deps.modelo_x()
        for _ in range(2):
            focar(janela, cron, handle)
            clicar_cliente(janela, entrada, handle, modelo_x, 404)
            cron.dormir(1.0)
            clicar_cliente(janela, entrada, handle, *C_PAINEL_CONECTAR)
            ok_em, linha_em = _esperar_padrao(
                ler_log=ler2,
                desde=desde2,
                padrao=padrao_em_cena,
                timeout_s=8.0,
                relogio=cron,
            )
            if ok_em:
                linha_em_cena2 = linha_em
                break
            cron.dormir(0.5)
        if not linha_em_cena2:
            svg.append("canal2_em_cena=nao_observado")
            salvar_tela(
                tela=tela,
                janela=janela,
                relogio=cron,
                handle=handle,
                ev_dir=deps.evidencias_dir,
                nome="10-canal2-sem-em-cena",
                salvar=deps.salvar_evidencias,
                arquivos=arquivos,
            )
            return False
        svg.append(f"canal2_em_cena='{linha_em_cena2}'")
        for linha_canal2 in ler2()[desde2:]:
            if "result=logout_explicito" in linha_canal2:
                svg.append(f"canal2_logout='{linha_canal2}'")
        cron.dormir(3.0)
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle,
            ev_dir=deps.evidencias_dir,
            nome="10-canal2-mundo",
            salvar=deps.salvar_evidencias,
            arquivos=arquivos,
        )
        return True
    finally:
        apoio.fechar()


def executar_fluxo_captura(
    *,
    deps: DependenciasCapturaMundo,
    captura: Captura,
    credenciais: Credenciais,
    log_canal: LogServidor,
    log_canal2: LogServidor | None = None,
    processos: Processos,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    arquivos: Arquivos,
    relogio: Relogio,
    ocr: Ocr | None = None,
) -> ResultadoCapturaMundo:
    """Executa uma captura completa de cenario no mundo real."""
    cron = RelogioMedido(relogio)
    ev_dir = deps.evidencias_dir
    arquivos.garantir_diretorio(ev_dir)
    arquivos.garantir_diretorio(deps.logs_dir)
    resumo_json = ev_dir / "resumo.json"
    svg: list[str] = []
    resumo: dict[str, Any] = {
        "ok": False,
        "sessao": deps.sessao_id,
        "cenario": deps.cenario.nome,
        "credencial_invalida": deps.credencial_invalida,
        "etapa": "inicio",
        "acao_ok": False,
        "captura_completa": False,
        "captura_motivo": "",
        "verify_exit": -1,
        "restore_exit": -1,
        "cliente_restaurado": False,
        "arquivos_originais": False,
        "processos_limpos": False,
        "servidor_aceito": False,
        "notas": svg,
        "erro": "",
    }
    sessao: SessaoCaptura | None = None
    fim: Encerramento | None = None
    launcher: ProcessoJanela | None = None
    wyd: ProcessoJanela | None = None
    handle = 0
    sessao_servidor = 0
    linha_em_cena = ""
    try:
        for nome in PROCESSOS_VERIFICADOS:
            if processos.pids_por_nome(nome):
                raise RuntimeError(f"processo ja ativo antes da sessao: {nome}; pare antes")
        if not log_canal.existe():
            raise RuntimeError(f"log do canal ausente: {log_canal}")
        cursor = len(log_canal.linhas())
        sessao = preparar_sessao_canal(
            captura=captura,
            arquivos=arquivos,
            session_id=deps.sessao_id,
            scenario=deps.cenario.nome,
            client_dir=deps.client_dir,
            capture_root=deps.capture_root,
            bin_dir=deps.bin_dir,
            logs_dir=deps.logs_dir,
            originais_dir=deps.originais_dir,
            operator=deps.operador,
            listen=deps.listen,
            peer=deps.peer,
            dois_canais=bool(deps.peer_canal2),
            hashes_originais=deps.hashes_originais,
        )
        resumo["etapa"] = "cliente"
        launcher, wyd, sessao_servidor, _personagem, linha_em_cena = _entrar_cliente(
            deps=deps,
            captura=captura,
            credenciais=credenciais,
            log_canal=log_canal,
            processos=processos,
            janela=janela,
            entrada=entrada,
            tela=tela,
            arquivos=arquivos,
            cron=cron,
            sessao=sessao,
            svg=svg,
            ocr=ocr,
        )
        handle = wyd.handle
        if not deps.credencial_invalida:
            resumo["etapa"] = "mundo"
            resumo["sessao_servidor"] = sessao_servidor
            resumo["linha_em_cena"] = linha_em_cena
            acao_ok = True
            for acao in deps.cenario.acoes:
                resumo["etapa"] = f"acao-{acao}"
                if acao == "teleporte":
                    acao_ok = (
                        _acao_teleporte(
                            deps=deps,
                            captura=captura,
                            sessao=sessao,
                            log_canal=log_canal,
                            janela=janela,
                            entrada=entrada,
                            tela=tela,
                            arquivos=arquivos,
                            cron=cron,
                            handle=handle,
                            sessao_servidor=sessao_servidor,
                            svg=svg,
                        )
                        and acao_ok
                    )
                elif acao == "esc_personagem":
                    acao_ok = (
                        _acao_esc_personagem(
                            deps=deps,
                            log_canal=log_canal,
                            janela=janela,
                            entrada=entrada,
                            tela=tela,
                            arquivos=arquivos,
                            cron=cron,
                            handle=handle,
                            svg=svg,
                        )
                        and acao_ok
                    )
                elif acao == "esc_servidor":
                    acao_ok = (
                        _acao_esc_servidor(
                            deps=deps,
                            log_canal=log_canal,
                            log_canal2=log_canal2,
                            janela=janela,
                            entrada=entrada,
                            tela=tela,
                            arquivos=arquivos,
                            cron=cron,
                            handle=handle,
                            svg=svg,
                        )
                        and acao_ok
                    )
                elif acao == "mover":
                    acao_ok = (
                        _acao_mover(
                            deps=deps,
                            captura=captura,
                            sessao=sessao,
                            log_canal=log_canal,
                            janela=janela,
                            entrada=entrada,
                            tela=tela,
                            arquivos=arquivos,
                            cron=cron,
                            handle=handle,
                            sessao_servidor=sessao_servidor,
                            svg=svg,
                        )
                        and acao_ok
                    )
            resumo["acao_ok"] = acao_ok
        resumo["etapa"] = "encerramento"
    except Exception as exc:
        resumo["erro"] = str(exc)
        if handle:
            with suppress(Exception):
                salvar_tela(
                    tela=tela,
                    janela=janela,
                    relogio=cron,
                    handle=handle,
                    ev_dir=ev_dir,
                    nome="erro-captura",
                    salvar=deps.salvar_evidencias,
                    arquivos=arquivos,
                )
    finally:
        if sessao is not None:
            with suppress(Exception):
                fim = parar_sessao_cliente(
                    captura=captura,
                    processos=processos,
                    janela=janela,
                    arquivos=arquivos,
                    relogio=cron,
                    sessao=sessao,
                    client_dir=deps.client_dir,
                    bin_dir=deps.bin_dir,
                    originais_dir=deps.originais_dir,
                    wyd=wyd,
                    launcher=launcher,
                    hashes_originais=deps.hashes_originais,
                )
        if fim is not None:
            ficha = fim.ficha
            parada = fim.parada
            resumo["captura_completa"] = ficha.completa if ficha is not None else False
            resumo["captura_motivo"] = ficha.motivo if ficha is not None else ""
            resumo["verify_exit"] = parada.verify_exit
            resumo["restore_exit"] = parada.restore_exit
            resumo["cliente_restaurado"] = parada.cliente_restaurado
            resumo["arquivos_originais"] = parada.serverlist_original and parada.sn_original
            resumo["processos_limpos"] = not parada.ecap_ativo and not parada.wyd_ativo
            resumo["ficha"] = _ficha_dict(ficha)
        if sessao is not None:
            with suppress(Exception):
                novas = log_canal.linhas()[cursor:]
                resumo["servidor_aceito"] = any("result=aceito" in linha for linha in novas)
                resumo["recusa_servidor"] = any("result=recusado" in linha for linha in novas)
        troca_encerra_captura = (
            deps.cenario.nome in ("F-esc", "F-servidor")
            and resumo["captura_motivo"] == "peer_eof"
            and bool(resumo["acao_ok"])
        )
        resumo["ok"] = (
            not resumo["erro"]
            and (bool(resumo["captura_completa"]) or troca_encerra_captura)
            and (resumo["captura_motivo"] == "stop" or troca_encerra_captura)
            and (resumo["verify_exit"] == 0 or troca_encerra_captura)
            and resumo["restore_exit"] == 0
            and bool(resumo["cliente_restaurado"])
            and bool(resumo["arquivos_originais"])
            and bool(resumo["processos_limpos"])
            and (bool(resumo["acao_ok"]) or deps.credencial_invalida)
            and (bool(resumo["recusa_servidor"]) if deps.credencial_invalida else True)
        )
        with suppress(Exception):
            arquivos.escrever_atomico(
                resumo_json, json.dumps(resumo, ensure_ascii=True, indent=2) + "\n"
            )
    codigo_saida = 0 if resumo["ok"] else 1
    linhas: tuple[str, ...] = (
        f"RESULTADO ok={resumo['ok']} sessao={deps.sessao_id} cenario={deps.cenario.nome}"
        f" etapa={resumo['etapa']} acao_ok={resumo['acao_ok']}",
        f"CAPTURA completa={resumo['captura_completa']} motivo={resumo['captura_motivo']}"
        f" verify={resumo['verify_exit']} restore={resumo['restore_exit']}"
        f" cliente_restaurado={resumo['cliente_restaurado']}"
        f" arquivos_originais={resumo['arquivos_originais']}"
        f" processos_limpos={resumo['processos_limpos']}",
        f"NOTAS {'; '.join(svg) or '(nenhuma)'}",
        f"EVIDENCIAS {ev_dir}",
    )
    if resumo["erro"]:
        linhas = (*linhas, f"ERRO {resumo['erro']}")
    return ResultadoCapturaMundo(
        ok=bool(resumo["ok"]),
        codigo_saida=codigo_saida,
        linhas=linhas,
        evidencias=ev_dir,
        resumo_json=resumo_json,
        resumo=resumo,
    )
