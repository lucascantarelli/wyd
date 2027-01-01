"""Modelo e helpers do fluxo de GM com dois clientes."""

from __future__ import annotations

from collections.abc import Mapping
from contextlib import suppress
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from wyd_automacao.aplicacao.fluxo_canal import (
    fechar_cliente_individual,
    parar_sessao_cliente,
    preparar_sessao_canal,
)
from wyd_automacao.aplicacao.launcher import ProcessoJanela
from wyd_automacao.aplicacao.restauracao import RestauradorCliente
from wyd_automacao.aplicacao.sessao_captura import Encerramento
from wyd_automacao.dominio.originais import HASHES_ORIGINAIS
from wyd_automacao.dominio.sessao import SessaoCaptura
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.captura import Captura
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.relogio import Relogio

PROCESSOS_VERIFICADOS = ("WYD", "WYDLauncher", "wyd-capture-endpoint", "wyd-captura")
LISTEN_A = "127.0.0.2:8281"
LISTEN_B = "127.0.0.3:8281"
DESTINO_B = (2135, 2147)
TEXTO_NOTICE = "aviso dois clientes"
ESPERA_GM_S = 6.0
ESPERA_GOTO_S = 8.0
MODELO_X_SLOT0 = 654
SCENARIO = "F-gm-dois-clientes"


@dataclass(frozen=True, slots=True)
class DependenciasGmDoisClientes:
    """Configuracao do fluxo de GM com dois clientes."""

    client_dir_a: Path
    client_dir_b: Path
    capture_root: Path
    bin_dir: Path
    logs_dir: Path
    originais_dir: Path
    evidencias_dir: Path
    session_id_base: str
    alvo_b: str
    operador: str = "Automacao Dev"
    peer: str = "127.0.0.1:8281"
    salvar_evidencias: bool = True
    hashes_originais: Mapping[str, str] = HASHES_ORIGINAIS

    def id_sessao_a(self) -> str:
        return f"{self.session_id_base}-a"

    def id_sessao_b(self) -> str:
        return f"{self.session_id_base}-b"


@dataclass(frozen=True, slots=True)
class ResultadoGmDoisClientes:
    """Saida completa do fluxo de GM com dois clientes."""

    ok: bool
    codigo_saida: int
    linhas: tuple[str, ...]
    evidencias: Path
    resumo_json: Path


def preparar_cliente(
    *,
    deps: DependenciasGmDoisClientes,
    captura: Captura,
    arquivos: Arquivos,
    relogio: Relogio,
    session_id: str,
    client_dir: Path,
    listen: str,
) -> SessaoCaptura:
    return preparar_sessao_canal(
        captura=captura,
        arquivos=arquivos,
        relogio=relogio,
        session_id=session_id,
        scenario=SCENARIO,
        client_dir=client_dir,
        capture_root=deps.capture_root,
        bin_dir=deps.bin_dir,
        logs_dir=deps.logs_dir,
        originais_dir=deps.originais_dir,
        operator=deps.operador,
        listen=listen,
        peer=deps.peer,
        dois_canais=False,
        hashes_originais=deps.hashes_originais,
    )


def encerrar_cliente(
    *,
    captura: Captura,
    processos: Processos,
    janela: Janela,
    arquivos: Arquivos,
    relogio: Relogio,
    sessao: SessaoCaptura,
    client_dir: Path,
    deps: DependenciasGmDoisClientes,
    wyd: ProcessoJanela | None,
    launcher: ProcessoJanela | None,
) -> tuple[Encerramento | None, str]:
    try:
        fim = parar_sessao_cliente(
            captura=captura,
            processos=processos,
            janela=janela,
            arquivos=arquivos,
            relogio=relogio,
            sessao=sessao,
            client_dir=client_dir,
            bin_dir=deps.bin_dir,
            originais_dir=deps.originais_dir,
            wyd=wyd,
            launcher=launcher,
            hashes_originais=deps.hashes_originais,
        )
        return fim, ""
    except Exception as exc:
        with suppress(Exception):
            fechar_cliente_individual(
                processos=processos,
                janela=janela,
                arquivos=arquivos,
                relogio=relogio,
                client_dir=client_dir,
                wyd=wyd,
                launcher=launcher,
                hash_wyd=deps.hashes_originais["WYD.exe"],
            )
        return None, str(exc)


def captura_cliente_ok(fim: Encerramento | None) -> bool:
    if fim is None or fim.ficha is None:
        return False
    ficha, parada = fim.ficha, fim.parada
    return (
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


def fim_dict(fim: Encerramento | None) -> dict[str, Any] | None:
    if fim is None or fim.ficha is None:
        return None
    ficha, parada = fim.ficha, fim.parada
    return {
        "completa": ficha.completa,
        "motivo": ficha.motivo,
        "client_changed": ficha.client_changed,
        "verify_exit": parada.verify_exit,
        "restore_exit": parada.restore_exit,
        "cliente_restaurado": parada.cliente_restaurado,
        "arquivos_originais": parada.serverlist_original and parada.sn_original,
        "processos_limpos": not parada.ecap_ativo and not parada.wyd_ativo,
    }


def restaurar_cliente(
    *,
    restaurador: RestauradorCliente,
    client_dir: Path,
    sessao: SessaoCaptura | None,
    capture_root: Path,
) -> bool:
    with suppress(Exception):
        restaurador.restaurar(
            client_dir,
            session_dir=Path(sessao.session_dir) if sessao is not None else None,
            capture_root=capture_root,
        )
        return restaurador.estado(client_dir).ok
    return False


def limpar_processos_residuais(processos: Processos) -> int:
    for nome in PROCESSOS_VERIFICADOS:
        if processos.pids_por_nome(nome):
            processos.encerrar_por_nome(nome)
    return sum(len(processos.pids_por_nome(nome)) for nome in PROCESSOS_VERIFICADOS)


def resumo_inicial(
    *,
    deps: DependenciasGmDoisClientes,
    svg: list[str],
) -> dict[str, Any]:
    return {
        "ok": False,
        "sessao_base": deps.session_id_base,
        "sessao_a": deps.id_sessao_a(),
        "sessao_b": deps.id_sessao_b(),
        "alvo_b": deps.alvo_b,
        "etapa": "inicio",
        "acao_ok": False,
        "sessao_servidor_a": 0,
        "sessao_servidor_b": 0,
        "notice_destinos": 0,
        "a_notice_ok": False,
        "a_goto_ok": False,
        "captura_a": None,
        "captura_b": None,
        "arquivos_originais_a": False,
        "arquivos_originais_b": False,
        "processos_limpos": False,
        "notas": svg,
        "erro": "",
    }


def montar_linhas_resultado(
    *,
    resumo: dict[str, Any],
    deps: DependenciasGmDoisClientes,
    fim_a: Encerramento | None,
    fim_b: Encerramento | None,
    ev_root: Path,
    svg: list[str],
) -> tuple[str, ...]:
    linhas = [
        f"RESULTADO ok={resumo['ok']} sessao_base={deps.session_id_base}"
        f" sessao_a={deps.id_sessao_a()} sessao_b={deps.id_sessao_b()}"
        f" etapa={resumo['etapa']}",
        f"GM a_notice_ok={resumo['a_notice_ok']} destinos={resumo['notice_destinos']}"
        f" a_goto_ok={resumo['a_goto_ok']} acao_ok={resumo['acao_ok']}",
        f"CAPTURAS A={captura_cliente_ok(fim_a)} B={captura_cliente_ok(fim_b)}"
        f" originais_a={resumo['arquivos_originais_a']}"
        f" originais_b={resumo['arquivos_originais_b']}"
        f" processos_limpos={resumo['processos_limpos']}",
        f"NOTAS {'; '.join(svg) or '(nenhuma)'}",
        f"EVIDENCIAS {ev_root}",
    ]
    if resumo["erro"]:
        linhas.append(f"ERRO {resumo['erro']}")
    return tuple(linhas)
