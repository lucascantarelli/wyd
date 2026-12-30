"""Captura automatica no mundo: login, entrada, acoes do cenario e encerramento."""

from __future__ import annotations

import json
import re
from collections.abc import Callable, Mapping
from contextlib import suppress
from dataclasses import dataclass
from pathlib import Path
from typing import Any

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
from wyd_automacao.aplicacao.ui import clicar_cliente, focar, limpar_campo_cliente
from wyd_automacao.dominio.coordenadas import (
    C_CAMPO_ID,
    C_CAMPO_SENHA,
    C_LOGIN,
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
    while True:
        linhas = ler_log()[desde:]
        achadas = [linha for linha in linhas if compilado.search(linha)]
        if achadas:
            return True, achadas[-1]
        if relogio.decorrido >= timeout_s:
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
    )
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


def executar_fluxo_captura(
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
    relogio: Relogio,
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
            dois_canais=False,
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
        resumo["ok"] = (
            not resumo["erro"]
            and bool(resumo["captura_completa"])
            and resumo["captura_motivo"] == "stop"
            and resumo["verify_exit"] == 0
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
