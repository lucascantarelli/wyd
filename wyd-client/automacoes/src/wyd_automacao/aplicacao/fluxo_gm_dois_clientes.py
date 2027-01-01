"""Fluxo real de GM com dois clientes: notice e goto para outro personagem."""

from __future__ import annotations

import json
from contextlib import suppress
from pathlib import Path

from wyd_automacao.aplicacao.comando_gm import destinos_notice_gm
from wyd_automacao.aplicacao.fluxo_canal import salvar_tela_rotulada
from wyd_automacao.aplicacao.gm_dois_clientes_acoes import (
    abrir_e_entrar,
    avisar_notice,
    goto_alvo_b,
    mover_b,
)
from wyd_automacao.aplicacao.gm_dois_clientes_apoio import (
    LISTEN_A,
    LISTEN_B,
    PROCESSOS_VERIFICADOS,
    DependenciasGmDoisClientes,
    ResultadoGmDoisClientes,
    captura_cliente_ok,
    encerrar_cliente,
    fim_dict,
    limpar_processos_residuais,
    montar_linhas_resultado,
    preparar_cliente,
    restaurar_cliente,
    resumo_inicial,
)
from wyd_automacao.aplicacao.restauracao import RestauradorCliente
from wyd_automacao.aplicacao.sessao_captura import Encerramento
from wyd_automacao.aplicacao.tempo import RelogioMedido
from wyd_automacao.dominio.login import Credenciais
from wyd_automacao.dominio.sessao import SessaoCaptura
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.captura import Captura
from wyd_automacao.portas.entrada import Entrada
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.log_servidor import LogServidor
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.relogio import Relogio
from wyd_automacao.portas.tela import Tela


def executar_fluxo_gm_dois_clientes(
    *,
    deps: DependenciasGmDoisClientes,
    captura: Captura,
    credenciais_a: Credenciais,
    credenciais_b: Credenciais,
    log_canal: LogServidor,
    processos: Processos,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    arquivos: Arquivos,
    relogio: Relogio,
) -> ResultadoGmDoisClientes:
    """Abre dois clientes reais e valida notice e goto de A para B."""
    cron = RelogioMedido(relogio)
    ev_root = deps.evidencias_dir
    ev_a, ev_b = ev_root / "cliente-a", ev_root / "cliente-b"
    id_a, id_b = deps.id_sessao_a(), deps.id_sessao_b()
    svg: list[str] = []
    resumo = resumo_inicial(deps=deps, svg=svg)
    resumo_json = ev_root / "resumo.json"
    sessao_a: SessaoCaptura | None = None
    sessao_b: SessaoCaptura | None = None
    launcher_a = launcher_b = wyd_a = wyd_b = None
    handle_a = handle_b = 0
    fim_a: Encerramento | None = None
    fim_b: Encerramento | None = None
    fluxo_ok = False
    restaurador = RestauradorCliente(arquivos, deps.originais_dir, cron, deps.hashes_originais)
    for caminho in (ev_a, ev_b, deps.logs_dir):
        arquivos.garantir_diretorio(caminho)

    def tela_em(handle: int, ev_dir: Path, nome: str) -> None:
        salvar_tela_rotulada(
            tela=tela,
            janela=janela,
            relogio=cron,
            arquivos=arquivos,
            handle=handle,
            ev_dir=ev_dir,
            nome=nome,
            salvar=deps.salvar_evidencias,
            svg=svg,
            rotulo=f"tela_{nome}",
        )

    try:
        if deps.client_dir_a.resolve() == deps.client_dir_b.resolve():
            raise RuntimeError("client_dir_a e client_dir_b precisam ser distintos")
        for nome in PROCESSOS_VERIFICADOS:
            if processos.pids_por_nome(nome):
                raise RuntimeError(f"processo ja ativo antes da sessao: {nome}; pare antes")
        if not log_canal.existe():
            raise RuntimeError(f"log do canal ausente: {log_canal}")
        sessao_a = preparar_cliente(
            deps=deps,
            captura=captura,
            arquivos=arquivos,
            relogio=cron,
            session_id=id_a,
            client_dir=deps.client_dir_a,
            listen=LISTEN_A,
        )
        sessao_b = preparar_cliente(
            deps=deps,
            captura=captura,
            arquivos=arquivos,
            relogio=cron,
            session_id=id_b,
            client_dir=deps.client_dir_b,
            listen=LISTEN_B,
        )
        resumo["etapa"] = "cliente-a"
        launcher_a, wyd_a, servidor_a = abrir_e_entrar(
            deps=deps,
            captura=captura,
            credenciais=credenciais_a,
            log_canal=log_canal,
            processos=processos,
            janela=janela,
            entrada=entrada,
            tela=tela,
            arquivos=arquivos,
            cron=cron,
            sessao=sessao_a,
            client_dir=deps.client_dir_a,
            ev_dir=ev_a,
            rotulo="a",
            svg=svg,
        )
        handle_a = wyd_a.handle
        resumo["sessao_servidor_a"] = servidor_a
        resumo["etapa"] = "cliente-b"
        launcher_b, wyd_b, servidor_b = abrir_e_entrar(
            deps=deps,
            captura=captura,
            credenciais=credenciais_b,
            log_canal=log_canal,
            processos=processos,
            janela=janela,
            entrada=entrada,
            tela=tela,
            arquivos=arquivos,
            cron=cron,
            sessao=sessao_b,
            client_dir=deps.client_dir_b,
            ev_dir=ev_b,
            rotulo="b",
            svg=svg,
        )
        handle_b = wyd_b.handle
        resumo["sessao_servidor_b"] = servidor_b
        cron.dormir(2.0)
        tela_em(handle_a, ev_a, "06-a-mundo")
        tela_em(handle_b, ev_b, "06-b-mundo")

        resumo["etapa"] = "b-move"
        ok_move_b, _ = mover_b(
            log_canal=log_canal,
            janela=janela,
            entrada=entrada,
            cron=cron,
            handle_b=handle_b,
            sessao_b=servidor_b,
            svg=svg,
        )
        cron.dormir(1.0)
        tela_em(handle_b, ev_b, "07-b-move")
        tela_em(handle_a, ev_a, "07-a-apos-move-b")

        resumo["etapa"] = "a-notice"
        ok_notice, linha_notice = avisar_notice(
            log_canal=log_canal,
            janela=janela,
            entrada=entrada,
            cron=cron,
            handle_a=handle_a,
            sessao_a=servidor_a,
            svg=svg,
        )
        destinos = destinos_notice_gm(linha_notice) if ok_notice else 0
        resumo["notice_destinos"] = destinos
        resumo["a_notice_ok"] = ok_notice
        cron.dormir(1.0)
        tela_em(handle_a, ev_a, "08-a-notice")
        tela_em(handle_b, ev_b, "08-b-notice")

        resumo["etapa"] = "a-goto"
        ok_goto, _ = goto_alvo_b(
            log_canal=log_canal,
            janela=janela,
            entrada=entrada,
            cron=cron,
            handle_a=handle_a,
            sessao_a=servidor_a,
            alvo_b=deps.alvo_b,
            svg=svg,
        )
        resumo["a_goto_ok"] = ok_goto
        cron.dormir(1.0)
        tela_em(handle_a, ev_a, "09-a-goto")
        tela_em(handle_b, ev_b, "09-b-goto")
        fluxo_ok = ok_move_b and ok_notice and destinos >= 2 and ok_goto
        resumo["acao_ok"] = fluxo_ok
        resumo["etapa"] = "encerramento"
    except Exception as exc:
        resumo["erro"] = str(exc)
        for handle, ev_dir, rotulo in ((handle_a, ev_a, "a"), (handle_b, ev_b, "b")):
            if handle:
                with suppress(Exception):
                    tela_em(handle, ev_dir, f"erro-cliente-{rotulo}")
    finally:
        if sessao_a is not None:
            fim_a, err_a = encerrar_cliente(
                captura=captura,
                processos=processos,
                janela=janela,
                arquivos=arquivos,
                relogio=cron,
                sessao=sessao_a,
                client_dir=deps.client_dir_a,
                deps=deps,
                wyd=wyd_a,
                launcher=launcher_a,
            )
            resumo["erro"] = resumo["erro"] or err_a
        if sessao_b is not None:
            fim_b, err_b = encerrar_cliente(
                captura=captura,
                processos=processos,
                janela=janela,
                arquivos=arquivos,
                relogio=cron,
                sessao=sessao_b,
                client_dir=deps.client_dir_b,
                deps=deps,
                wyd=wyd_b,
                launcher=launcher_b,
            )
            resumo["erro"] = resumo["erro"] or err_b
        restantes = 0
        if sessao_a is not None or sessao_b is not None:
            restantes = limpar_processos_residuais(processos)
            cron.dormir(0.3)
        restaurado_a = restaurar_cliente(
            restaurador=restaurador,
            client_dir=deps.client_dir_a,
            sessao=sessao_a,
            capture_root=deps.capture_root,
        )
        restaurado_b = restaurar_cliente(
            restaurador=restaurador,
            client_dir=deps.client_dir_b,
            sessao=sessao_b,
            capture_root=deps.capture_root,
        )
        resumo["captura_a"] = fim_dict(fim_a)
        resumo["captura_b"] = fim_dict(fim_b)
        resumo["arquivos_originais_a"] = restaurado_a
        resumo["arquivos_originais_b"] = restaurado_b
        resumo["processos_limpos"] = restantes == 0
        resumo["ok"] = bool(
            not resumo["erro"]
            and fluxo_ok
            and captura_cliente_ok(fim_a)
            and captura_cliente_ok(fim_b)
            and restaurado_a
            and restaurado_b
            and restantes == 0
        )
        with suppress(Exception):
            arquivos.escrever_atomico(
                resumo_json, json.dumps(resumo, ensure_ascii=True, indent=2) + "\n"
            )

    linhas = montar_linhas_resultado(
        resumo=resumo,
        deps=deps,
        fim_a=fim_a,
        fim_b=fim_b,
        ev_root=ev_root,
        svg=svg,
    )
    return ResultadoGmDoisClientes(
        ok=bool(resumo["ok"]),
        codigo_saida=0 if resumo["ok"] else 1,
        linhas=linhas,
        evidencias=ev_root,
        resumo_json=resumo_json,
    )
