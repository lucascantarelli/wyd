"""Fluxo real de validacao de visibilidade com dois clientes (rota fixa)."""

from __future__ import annotations

import json
import re
from collections.abc import Mapping
from contextlib import suppress
from dataclasses import dataclass
from pathlib import Path

from wyd_automacao.aplicacao.fluxo_canal import (
    abrir_cliente,
    entrar_personagem,
    executar_login_canal,
    fechar_cliente_individual,
    gravar_estado_ativo,
    parar_sessao_cliente,
    preparar_sessao_canal,
    remover_estado_ativo,
    resultado_captura_cliente,
    salvar_tela,
    selecionar_servidor,
    solicitar_parada_sessao,
)
from wyd_automacao.aplicacao.navegacao import navegar_rota_visibilidade
from wyd_automacao.aplicacao.restauracao import RestauradorCliente
from wyd_automacao.aplicacao.sessao_captura import Encerramento
from wyd_automacao.aplicacao.tempo import RelogioMedido
from wyd_automacao.aplicacao.ui import clicar_cliente, focar
from wyd_automacao.aplicacao.validacao import (
    STATUS_FALHA,
    STATUS_PASS,
    ColetorValidacao,
    campo_log,
    duracao_s,
    esperar_log,
    falhas_construcao,
    falhas_visibilidade,
    host_porta_loopback,
    inicio_legivel,
    ler_log_desde,
    resumir_linhas,
)
from wyd_automacao.dominio.coordenadas import C_PORTAL_TELEPORTE
from wyd_automacao.dominio.login import Credenciais
from wyd_automacao.dominio.originais import HASHES_ORIGINAIS
from wyd_automacao.dominio.rota_visibilidade import SPAWN_ARMIA
from wyd_automacao.dominio.sessao import SessaoCaptura
from wyd_automacao.dominio.tela import pixel_portal_claro
from wyd_automacao.dominio.teleporte import ultima_posicao_vis
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.captura import Captura
from wyd_automacao.portas.credenciais import CredenciaisAmbiente
from wyd_automacao.portas.entrada import Entrada
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.log_servidor import LogServidor
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.rede import Rede
from wyd_automacao.portas.relogio import Relogio
from wyd_automacao.portas.tela import Tela

PROCESSOS_VERIFICADOS = ("WYD", "WYDLauncher", "wyd-capture-endpoint", "wyd-captura")
ARQUIVOS_CLIENTE = ("WYD.exe", "WYDLauncher.exe", "serverlist.bin", "sn.bin")
LIMITE_TELEPORTE_S = 30.0
_PONTO_FORA_PORTAL = (520, 300)


@dataclass(frozen=True, slots=True)
class DependenciasVisibilidade:
    """Configuracao do fluxo de visibilidade com dois clientes."""

    client_dir_a: Path
    client_dir_b: Path
    capture_root: Path
    bin_dir: Path
    logs_dir: Path
    originais_dir: Path
    evidencias_dir: Path
    session_id_base: str
    scenario: str = "F-cena"
    operador: str = "Automacao Dev"
    peer: str = "127.0.0.1:18282"
    health_url: str = "http://127.0.0.1:17102/ready"
    log_canal: str = "/tmp/wyd-server-2.log"  # noqa: S108 - contrato legado
    salvar_evidencias: bool = True
    hashes_originais: Mapping[str, str] = HASHES_ORIGINAIS

    def id_sessao_a(self) -> str:
        return f"{self.session_id_base}-a"

    def id_sessao_b(self) -> str:
        return f"{self.session_id_base}-b"


@dataclass(frozen=True, slots=True)
class ResultadoTeleporte:
    ok: bool
    motivo: str
    linha_tele: str
    linha_vis: str
    linha_mover: str
    linhas: tuple[str, ...]


@dataclass(frozen=True, slots=True)
class ResultadoFluxoVisibilidade:
    """Saida completa do fluxo de visibilidade."""

    ok: bool
    codigo_saida: int
    linhas: tuple[str, ...]
    relatorio: Path
    resumo_json: Path
    evidencias: Path
    coletor: ColetorValidacao


def _dialogo_portal_detectado(*, tela: Tela, janela: Janela, handle: int) -> bool:
    try:
        area = janela.area_cliente(handle)
        imagem = tela.capturar_regiao(
            area.x + C_PORTAL_TELEPORTE[0], area.y + C_PORTAL_TELEPORTE[1], 1, 1
        )
        return pixel_portal_claro(imagem, 0, 0)
    except Exception:
        return False


def _posicao_spawn_vis(linhas: tuple[str, ...], sessao_id: int, rotulo: str) -> tuple[bool, str]:
    pos = ultima_posicao_vis(linhas, sessao_id)
    if not pos.ok:
        return False, f"{rotulo}.pos=ausente (em_cena sem pos_x/pos_y)"
    return (pos.x, pos.y) == SPAWN_ARMIA, f"{rotulo}.pos={pos.x},{pos.y}"


def executar_fluxo_visibilidade(
    *,
    deps: DependenciasVisibilidade,
    captura: Captura,
    credenciais: CredenciaisAmbiente,
    credenciais_b: Credenciais,
    log_canal: LogServidor,
    processos: Processos,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    arquivos: Arquivos,
    relogio: Relogio,
    rede: Rede,
) -> ResultadoFluxoVisibilidade:
    """Executa a validacao de visibilidade com a rota fixa de Armia/Noatum."""
    cron = RelogioMedido(relogio)
    inicio_utc = relogio.agora_utc()
    ev_root = deps.evidencias_dir
    ev_a = ev_root / "cliente-a"
    ev_b = ev_root / "cliente-b"
    estado_arquivo = deps.logs_dir / "visibilidade-ativa.json"
    id_sessao_a = deps.id_sessao_a()
    id_sessao_b = deps.id_sessao_b()
    salvar = deps.salvar_evidencias
    coletor = ColetorValidacao()
    arquivos.garantir_diretorio(ev_a)
    arquivos.garantir_diretorio(ev_b)
    arquivos.garantir_diretorio(deps.logs_dir)
    relatorio = ev_root / "relatorio.md"
    resumo_json = ev_root / "resumo.json"
    restaurador = RestauradorCliente(arquivos, deps.originais_dir, cron, deps.hashes_originais)

    def ler_canal() -> tuple[str, ...]:
        return log_canal.linhas()

    estado_gravado = False
    fluxo_ok = False
    ok_final_calc = False
    erro = ""
    evidencia_a = ""
    evidencia_b = ""
    sessao_a: SessaoCaptura | None = None
    sessao_b: SessaoCaptura | None = None
    sessao_a_parada = False
    sessao_b_parada = False
    captura_a_adicionada = False
    captura_b_adicionada = False
    restaurado_a = False
    restaurado_b = False
    fim_a: Encerramento | None = None
    fim_b: Encerramento | None = None
    sessao_servidor_a = 0
    sessao_servidor_b = 0
    cursor_run = 0
    cursor_b_entrada = 0
    wyd_a = launcher_a = None
    wyd_b = launcher_b = None
    handle_a = 0
    handle_b = 0

    def teleportar(
        *,
        fase: str,
        origem: tuple[int, int, int, int],
        destino: tuple[int, int],
        padrao_vis: str,
        padrao_mover: str,
        nome_evidencia: str,
        marcar_mapa: bool,
        prazo: float,
    ) -> ResultadoTeleporte:
        sessao_id = sessao_servidor_a
        o_x_min, o_x_max, o_y_min, o_y_max = origem
        padrao_tele_ou_recusa = (
            rf"result=(teleporte sessao={sessao_id} |teleporte_recusado sessao={sessao_id} )"
        )
        ultimo_toque_b: float | None = None
        par_toque_b = 0

        def manter_b_vivo() -> None:
            nonlocal ultimo_toque_b, par_toque_b
            if handle_b == 0:
                return
            agora = cron.decorrido
            if ultimo_toque_b is None:
                ultimo_toque_b = agora
                return
            if agora - ultimo_toque_b < 30.0:
                return
            ultimo_toque_b = agora
            ponto = (405, 310) if par_toque_b == 0 else (400, 140)
            par_toque_b = 1 - par_toque_b
            focar(janela, cron, handle_b)
            clicar_cliente(janela, entrada, handle_b, ponto[0], ponto[1])
            cron.dormir(0.3)

        def restante() -> float:
            return max(0.0, prazo - cron.decorrido)

        nav = navegar_rota_visibilidade(
            janela=janela,
            entrada=entrada,
            relogio=cron,
            handle=handle_a,
            ler_log=ler_canal,
            sessao_id=sessao_id,
            fase=fase,
            timeout_s=restante(),
            tolerancia_origem=0,
            exigir_origem=fase == "armia",
            ao_ciclo=manter_b_vivo,
            usar_fallback=False,
            espera_ociosa_s=0.05,
            timeout_inicial_s=1.8,
        )
        if not nav.ok:
            motivo = f"navegacao automatica nao chegou ao portal ({nav.motivo})"
            if restante() <= 0:
                motivo = f"limite de {LIMITE_TELEPORTE_S:.0f}s esgotado ({nav.motivo})"
            return ResultadoTeleporte(
                False,
                motivo,
                "",
                "",
                "",
                ler_log_desde(ler_canal, 0)[-5:],
            )
        antes = len(ler_canal())
        linha_tele = ""
        recusado = ""
        padrao_tele = (
            rf"result=teleporte sessao={sessao_id} pos_x=(-?\d+) pos_y=(-?\d+)"
            r" destino_x=(-?\d+) destino_y=(-?\d+)"
        )
        espera_inicial = esperar_log(
            ler_log=ler_canal,
            desde=antes,
            padrao=padrao_tele_ou_recusa,
            timeout_s=min(0.3, restante()),
            relogio=cron,
        )
        if espera_inicial.ok:
            achado = espera_inicial.achadas[-1]
            if "teleporte_recusado" in achado:
                recusado = achado
            else:
                linha_tele = achado
        for _tentativa in range(1, 4):
            if linha_tele or recusado or restante() <= 0:
                break
            manter_b_vivo()
            pos = ultima_posicao_vis(ler_canal(), sessao_id)
            no_alvo = pos.ok and o_x_min <= pos.x <= o_x_max and o_y_min <= pos.y <= o_y_max
            dialogo = _dialogo_portal_detectado(tela=tela, janela=janela, handle=handle_a)
            if dialogo:
                focar(janela, cron, handle_a)
                clicar_cliente(janela, entrada, handle_a, *C_PORTAL_TELEPORTE)
            elif no_alvo:
                cursor_fora = len(ler_canal())
                focar(janela, cron, handle_a)
                clicar_cliente(janela, entrada, handle_a, *_PONTO_FORA_PORTAL)
                _ = esperar_log(
                    ler_log=ler_canal,
                    desde=cursor_fora,
                    padrao=rf"result=passo sessao={sessao_id} ",
                    timeout_s=min(0.8, restante()),
                    relogio=cron,
                )
                _ = navegar_rota_visibilidade(
                    janela=janela,
                    entrada=entrada,
                    relogio=cron,
                    handle=handle_a,
                    ler_log=ler_canal,
                    sessao_id=sessao_id,
                    fase=fase,
                    timeout_s=min(8.0, restante()),
                    ao_ciclo=manter_b_vivo,
                    usar_fallback=False,
                    espera_ociosa_s=0.05,
                    timeout_inicial_s=1.8,
                )
                pausa = min(0.5, restante())
                if pausa > 0:
                    cron.dormir(pausa)
                focar(janela, cron, handle_a)
                clicar_cliente(janela, entrada, handle_a, *C_PORTAL_TELEPORTE)
            else:
                _ = navegar_rota_visibilidade(
                    janela=janela,
                    entrada=entrada,
                    relogio=cron,
                    handle=handle_a,
                    ler_log=ler_canal,
                    sessao_id=sessao_id,
                    fase=fase,
                    timeout_s=min(4.0, restante()),
                    ao_ciclo=manter_b_vivo,
                    usar_fallback=False,
                    espera_ociosa_s=0.05,
                    timeout_inicial_s=1.8,
                )
                pausa = min(0.5, restante())
                if pausa > 0:
                    cron.dormir(pausa)
                focar(janela, cron, handle_a)
                clicar_cliente(janela, entrada, handle_a, *C_PORTAL_TELEPORTE)
            r_tele = esperar_log(
                ler_log=ler_canal,
                desde=antes,
                padrao=padrao_tele_ou_recusa,
                timeout_s=min(5.0, restante()),
                relogio=cron,
            )
            if r_tele.ok:
                achado = r_tele.achadas[-1]
                if "teleporte_recusado" in achado:
                    recusado = achado
                else:
                    linha_tele = achado
                break
            pausa = min(0.5, restante())
            if pausa > 0:
                cron.dormir(pausa)
        if recusado:
            salvar_tela(
                tela=tela,
                janela=janela,
                relogio=cron,
                handle=handle_a,
                ev_dir=ev_a,
                nome=f"{nome_evidencia}-recusado",
                salvar=salvar,
                arquivos=arquivos,
            )
            return ResultadoTeleporte(
                False,
                recusado,
                "",
                "",
                "",
                ler_log_desde(ler_canal, antes),
            )
        if not linha_tele:
            salvar_tela(
                tela=tela,
                janela=janela,
                relogio=cron,
                handle=handle_a,
                ev_dir=ev_a,
                nome=f"{nome_evidencia}-sem-teleporte",
                salvar=salvar,
                arquivos=arquivos,
            )
            motivo = (
                f"limite de {LIMITE_TELEPORTE_S:.0f}s esgotado"
                if restante() <= 0
                else "result=teleporte nao observado no log do servidor"
            )
            return ResultadoTeleporte(
                False,
                motivo,
                "",
                "",
                "",
                ler_log_desde(ler_canal, antes),
            )
        achado_tele = re.search(padrao_tele, linha_tele)
        if achado_tele is None:
            return ResultadoTeleporte(
                False, f"linha de teleporte inesperada: {linha_tele}", linha_tele, "", "", ()
            )
        px = int(achado_tele.group(1))
        py = int(achado_tele.group(2))
        dx = int(achado_tele.group(3))
        dy = int(achado_tele.group(4))
        if (
            px < o_x_min
            or px > o_x_max
            or py < o_y_min
            or py > o_y_max
            or dx != destino[0]
            or dy != destino[1]
        ):
            return ResultadoTeleporte(
                False,
                f"origem/destino fora da rota esperada: {linha_tele}",
                linha_tele,
                "",
                "",
                (),
            )
        r_vis = esperar_log(
            ler_log=ler_canal,
            desde=antes,
            padrao=padrao_vis,
            timeout_s=min(4.0, restante()),
            relogio=cron,
        )
        r_mov = esperar_log(
            ler_log=ler_canal,
            desde=antes,
            padrao=padrao_mover,
            timeout_s=min(2.0, restante()),
            relogio=cron,
        )
        linha_vis = r_vis.achadas[-1] if r_vis.ok else ""
        linha_mover = r_mov.achadas[-1] if r_mov.ok else ""
        pausa = min(1.0, restante())
        if pausa > 0:
            cron.dormir(pausa)
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle_a,
            ev_dir=ev_a,
            nome=nome_evidencia,
            salvar=salvar,
            arquivos=arquivos,
        )
        if marcar_mapa and sessao_a is not None:
            captura.marcar(sessao_a, "mapa-trocado", bin_dir=deps.bin_dir)
        dentro_prazo = cron.decorrido <= prazo + 0.05
        motivo = "" if dentro_prazo else f"limite de {LIMITE_TELEPORTE_S:.0f}s esgotado"
        return ResultadoTeleporte(
            r_vis.ok and r_mov.ok and dentro_prazo,
            motivo,
            linha_tele,
            linha_vis,
            linha_mover,
            ler_log_desde(ler_canal, antes),
        )

    try:
        # Pre-voo
        if arquivos.eh_arquivo(estado_arquivo):
            raise RuntimeError(
                f"estado de execucao anterior presente em {estado_arquivo};"
                " rode captura recuperar --fluxo visibilidade antes"
            )
        for nome in PROCESSOS_VERIFICADOS:
            if processos.pids_por_nome(nome):
                raise RuntimeError(
                    f"processo ja ativo antes da sessao: {nome}; feche/recupere antes"
                )
        for diretorio in (deps.client_dir_a, deps.client_dir_b):
            for nome_arq in ARQUIVOS_CLIENTE:
                if not arquivos.eh_arquivo(diretorio / nome_arq):
                    raise RuntimeError(f"arquivo ausente em {diretorio}: {nome_arq}")
            estado = restaurador.estado(diretorio)
            if not estado.ok:
                raise RuntimeError(
                    f"arquivos originais do cliente nao conferem em {diretorio};"
                    " restaure antes de iniciar"
                )
        par_peer = host_porta_loopback(deps.peer)
        if par_peer is None:
            raise RuntimeError("Peer deve ser host IPv4 de loopback e porta")
        if not rede.tcp_conecta(par_peer[0], par_peer[1], 700):
            raise RuntimeError(f"canal real nao escuta em {deps.peer}; suba os canais reais")
        if not rede.http_pronto(deps.health_url):
            raise RuntimeError(f"canal real nao respondeu pronto em {deps.health_url}")
        for host, porta in (
            ("127.0.0.1", 8281),
            ("127.0.0.2", 8281),
            ("127.0.0.1", 80),
            ("127.0.0.2", 80),
        ):
            if rede.tcp_conecta(host, porta, 300):
                raise RuntimeError(f"porta ocupada antes de iniciar: {host}:{porta}")
        if not log_canal.existe():
            raise RuntimeError(f"log do canal ausente: {deps.log_canal}")
        coletor.adicionar(
            id="PRE-01",
            nome="Pre-voo de ambiente, clientes, portas, canal e log",
            esperado=(
                "sem WYD/ECAP ativos, dois clientes originais distintos, canal pronto,"
                " portas livres e log presente"
            ),
            observado=(
                f"clientes=A:{deps.client_dir_a} B:{deps.client_dir_b} peer={deps.peer}"
                f" health={deps.health_url} log={deps.log_canal}"
            ),
            status=STATUS_PASS,
        )
        gravar_estado_ativo(
            arquivos=arquivos,
            caminho=estado_arquivo,
            campos={
                "status": "ativa",
                "inicio_utc": inicio_utc,
                "operador": deps.operador,
                "capture_root": str(deps.capture_root),
                "bin_dir": str(deps.bin_dir),
                "evidencias": str(ev_root),
                "sessao_a": id_sessao_a,
                "cliente_dir_a": str(deps.client_dir_a),
                "sessao_b": id_sessao_b,
                "cliente_dir_b": str(deps.client_dir_b),
                "log_canal": deps.log_canal,
            },
        )
        estado_gravado = True

        sessao_a = preparar_sessao_canal(
            captura=captura,
            arquivos=arquivos,
            relogio=cron,
            session_id=id_sessao_a,
            scenario=deps.scenario,
            client_dir=deps.client_dir_a,
            capture_root=deps.capture_root,
            bin_dir=deps.bin_dir,
            logs_dir=deps.logs_dir,
            originais_dir=deps.originais_dir,
            operator=deps.operador,
            listen="127.0.0.1:8281",
            peer=deps.peer,
            dois_canais=True,
            hashes_originais=deps.hashes_originais,
        )
        sessao_b = preparar_sessao_canal(
            captura=captura,
            arquivos=arquivos,
            relogio=cron,
            session_id=id_sessao_b,
            scenario=deps.scenario,
            client_dir=deps.client_dir_b,
            capture_root=deps.capture_root,
            bin_dir=deps.bin_dir,
            logs_dir=deps.logs_dir,
            originais_dir=deps.originais_dir,
            operator=deps.operador,
            listen="127.0.0.2:8281",
            peer=deps.peer,
            dois_canais=True,
            hashes_originais=deps.hashes_originais,
        )
        cursor_run = len(ler_canal())

        # Cliente A
        launcher_a, wyd_a = abrir_cliente(
            processos=processos,
            janela=janela,
            entrada=entrada,
            tela=tela,
            arquivos=arquivos,
            relogio=cron,
            client_dir=deps.client_dir_a,
            ev_dir=ev_a,
            salvar=salvar,
        )
        handle_a = wyd_a.handle
        selecionar_servidor(janela=janela, entrada=entrada, relogio=cron, handle=handle_a, canal=1)
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle_a,
            ev_dir=ev_a,
            nome="03-login",
            salvar=salvar,
            arquivos=arquivos,
        )
        cred_a = credenciais.obter()
        executar_login_canal(
            janela=janela,
            entrada=entrada,
            tela=tela,
            relogio=cron,
            arquivos=arquivos,
            captura=captura,
            sessao=sessao_a,
            bin_dir=deps.bin_dir,
            handle=handle_a,
            ev_dir=ev_a,
            salvar=salvar,
            credenciais=cred_a,
            ler_log=ler_canal,
        )
        res_a = entrar_personagem(
            janela=janela,
            entrada=entrada,
            tela=tela,
            relogio=cron,
            arquivos=arquivos,
            captura=captura,
            sessao=sessao_a,
            bin_dir=deps.bin_dir,
            handle=handle_a,
            slot=0,
            modelo_x=654,
            ev_dir=ev_a,
            salvar=salvar,
            ler_log=ler_canal,
        )
        sessao_servidor_a = res_a.sessao_servidor
        if sessao_servidor_a <= 0:
            raise RuntimeError("sessao do servidor nao identificada para o cliente A")
        ok_spawn_a, obs_spawn_a = _posicao_spawn_vis(ler_canal(), sessao_servidor_a, "A")
        if not ok_spawn_a:
            coletor.adicionar_ou_falhar(
                id="VIS-01",
                nome="Selecao/entrada no spawn oficial: CreateMob bilateral entre A e B",
                esperado=(f"A e B em {SPAWN_ARMIA[0]},{SPAWN_ARMIA[1]} e CreateMob bilateral"),
                observado=obs_spawn_a,
                ok=False,
                evidencia=str(ev_a / "05-mundo.png"),
            )
            raise RuntimeError(obs_spawn_a)

        # Cliente B
        launcher_b, wyd_b = abrir_cliente(
            processos=processos,
            janela=janela,
            entrada=entrada,
            tela=tela,
            arquivos=arquivos,
            relogio=cron,
            client_dir=deps.client_dir_b,
            ev_dir=ev_b,
            salvar=salvar,
        )
        handle_b = wyd_b.handle
        selecionar_servidor(janela=janela, entrada=entrada, relogio=cron, handle=handle_b, canal=2)
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle_b,
            ev_dir=ev_b,
            nome="03-login",
            salvar=salvar,
            arquivos=arquivos,
        )
        executar_login_canal(
            janela=janela,
            entrada=entrada,
            tela=tela,
            relogio=cron,
            arquivos=arquivos,
            captura=captura,
            sessao=sessao_b,
            bin_dir=deps.bin_dir,
            handle=handle_b,
            ev_dir=ev_b,
            salvar=salvar,
            credenciais=credenciais_b,
            ler_log=ler_canal,
        )
        cursor_b_entrada = len(ler_canal())
        res_b = entrar_personagem(
            janela=janela,
            entrada=entrada,
            tela=tela,
            relogio=cron,
            arquivos=arquivos,
            captura=captura,
            sessao=sessao_b,
            bin_dir=deps.bin_dir,
            handle=handle_b,
            slot=1,
            modelo_x=485,
            ev_dir=ev_b,
            salvar=salvar,
            ler_log=ler_canal,
        )
        sessao_servidor_b = res_b.sessao_servidor
        if sessao_servidor_b <= 0:
            raise RuntimeError("sessao do servidor nao identificada para o cliente B")
        ok_spawn_b, obs_spawn_b = _posicao_spawn_vis(ler_canal(), sessao_servidor_b, "B")
        if not ok_spawn_b:
            coletor.adicionar_ou_falhar(
                id="VIS-01",
                nome="Selecao/entrada no spawn oficial: CreateMob bilateral entre A e B",
                esperado=(f"A e B em {SPAWN_ARMIA[0]},{SPAWN_ARMIA[1]} e CreateMob bilateral"),
                observado=obs_spawn_b,
                ok=False,
                evidencia=str(ev_b / "05-mundo.png"),
            )
            raise RuntimeError(obs_spawn_b)

        # VIS-01: selecao/entrada (CreateMob bilateral entre A e B)
        linhas_sel = ler_log_desde(ler_canal, cursor_b_entrada)
        falhas_sel = falhas_visibilidade(linhas_sel)
        padrao_ent = (
            rf"result=visibilidade_entrada sessao={sessao_servidor_b}"
            r" criacoes=\d+ pk_infos=\d+ falhas_construcao=\d+"
        )
        padrao_pres = (
            rf"result=visibilidade_presentes sessao={sessao_servidor_b}"
            r" criacoes=\d+ pk_infos=\d+ falhas_construcao=\d+"
        )
        achadas_ent = [linha for linha in linhas_sel if re.search(padrao_ent, linha)]
        achadas_pres = [linha for linha in linhas_sel if re.search(padrao_pres, linha)]
        obs_sel = ""
        ok_sel = False
        if achadas_ent and achadas_pres:
            l_ent = achadas_ent[-1]
            l_pres = achadas_pres[-1]
            cri_ent = int(campo_log(l_ent, "criacoes") or 0)
            pk_ent = int(campo_log(l_ent, "pk_infos") or 0)
            fc_ent = int(campo_log(l_ent, "falhas_construcao") or 0)
            cri_pres = int(campo_log(l_pres, "criacoes") or 0)
            fc_pres = int(campo_log(l_pres, "falhas_construcao") or 0)
            ok_sel = (
                cri_ent >= 1
                and pk_ent >= 1
                and fc_ent == 0
                and cri_pres >= 1
                and fc_pres == 0
                and not falhas_sel
            )
            obs_sel = (
                f"{obs_spawn_a} {obs_spawn_b}"
                f" A.em_cena={sessao_servidor_a} B.em_cena={sessao_servidor_b}"
                f" entrada='{l_ent}' presentes='{l_pres}' falhas_log={len(falhas_sel)}"
            )
        else:
            obs_sel = (
                f"sem linha de visibilidade da entrada de B; entrada={len(achadas_ent)}"
                f" presentes={len(achadas_pres)} falhas_log={len(falhas_sel)}"
                f" linhas='{resumir_linhas(linhas_sel, 2)}'"
            )
        coletor.adicionar_ou_falhar(
            id="VIS-01",
            nome="Selecao/entrada no spawn oficial: CreateMob bilateral entre A e B",
            esperado=(
                f"A e B em {SPAWN_ARMIA[0]},{SPAWN_ARMIA[1]};"
                " result=visibilidade_entrada de B com criacoes>=1 e"
                " result=visibilidade_presentes de B com criacoes>=1,"
                " falhas_construcao=0"
            ),
            observado=obs_sel,
            ok=ok_sel,
            evidencia=str(ev_a / "05-mundo.png"),
        )

        # Teleporte direto ao portal de Armia, ida e volta em ate 30 s.
        inicio_teleporte = cron.decorrido
        prazo_teleporte = inicio_teleporte + LIMITE_TELEPORTE_S

        # Aproximacao de B do portal de Armia (B_APROXIMADO)
        pos_b = ultima_posicao_vis(ler_canal(), sessao_servidor_b)
        for _ in range(6):
            if cron.decorrido >= prazo_teleporte:
                break
            if pos_b.ok and (pos_b.x >= 2104 or pos_b.x > 2112 or pos_b.y > 2104):
                break
            cursor_b = len(ler_canal())
            focar(janela, cron, handle_b)
            clicar_cliente(janela, entrada, handle_b, 400, 140)
            _ = esperar_log(
                ler_log=ler_canal,
                desde=cursor_b,
                padrao=rf"result=passo sessao={sessao_servidor_b} ",
                timeout_s=min(2.0, max(0.0, prazo_teleporte - cron.decorrido)),
                relogio=cron,
            )
            pausa = min(0.2, max(0.0, prazo_teleporte - cron.decorrido))
            if pausa > 0:
                cron.dormir(pausa)
            pos_b = ultima_posicao_vis(ler_canal(), sessao_servidor_b)

        # VIS-05: teleporte Armia -> Noatum (rota fixa)
        r_ida = teleportar(
            fase="armia",
            origem=(2116, 2119, 2100, 2103),
            destino=(1044, 1724),
            padrao_vis=(
                rf"result=visibilidade sessao={sessao_servidor_a} acoes=[1-9]\d*"
                r" remocoes=[1-9]\d* criacoes=0 falhas_construcao=0"
            ),
            padrao_mover=(
                rf"result=visibilidade_mover sessao={sessao_servidor_a} remocoes=[1-9]\d*"
                r" criacoes=0 pk_infos=0 falhas_construcao=0"
            ),
            nome_evidencia="06-teleporte-ida",
            marcar_mapa=True,
            prazo=prazo_teleporte,
        )
        falhas_ida = falhas_visibilidade(r_ida.linhas)
        falhas_const_ida = falhas_construcao(r_ida.linhas)
        duracao_ida = cron.decorrido - inicio_teleporte
        ok_ida = bool(
            r_ida.ok
            and r_ida.linha_tele
            and r_ida.linha_vis
            and r_ida.linha_mover
            and not falhas_ida
            and not falhas_const_ida
            and duracao_ida <= LIMITE_TELEPORTE_S + 0.05
        )
        obs_ida = (
            f"teleporte='{r_ida.linha_tele}' visibilidade='{r_ida.linha_vis}'"
            f" mover='{r_ida.linha_mover}' falhas_log={len(falhas_ida)}"
            f" falhas_construcao={len(falhas_const_ida)} duracao_s={duracao_ida:.1f}"
        )
        if r_ida.motivo:
            obs_ida += f" motivo='{r_ida.motivo}'"
        coletor.adicionar_ou_falhar(
            id="VIS-05",
            nome="Teleporte Armia->Noatum: Action Effect=1 e B recebe RemoveMob",
            esperado=(
                "result=teleporte de A em 2116..2119,2100..2103 -> 1044,1724;"
                " visibilidade de A com acoes>=1, remocoes>=1, criacoes=0;"
                " mover com remocoes>=1, criacoes=0; sem falhas; ida e volta em ate 30s"
            ),
            observado=obs_ida,
            ok=ok_ida,
            evidencia=str(ev_a / "06-teleporte-ida.png"),
        )

        # VIS-06: teleporte Noatum -> Armia (rota fixa)
        r_volta = teleportar(
            fase="noatum",
            origem=(1044, 1047, 1724, 1727),
            destino=(2116, 2100),
            padrao_vis=(
                rf"result=visibilidade sessao={sessao_servidor_a} acoes=[1-9]\d*"
                r" remocoes=0 criacoes=[1-9]\d* falhas_construcao=0"
            ),
            padrao_mover=(
                rf"result=visibilidade_mover sessao={sessao_servidor_a} remocoes=0"
                r" criacoes=[1-9]\d* pk_infos=[1-9]\d* falhas_construcao=0"
            ),
            nome_evidencia="07-teleporte-volta",
            marcar_mapa=False,
            prazo=prazo_teleporte,
        )
        falhas_volta = falhas_visibilidade(r_volta.linhas)
        falhas_const_volta = falhas_construcao(r_volta.linhas)
        duracao_volta = cron.decorrido - inicio_teleporte
        ok_volta = bool(
            r_volta.ok
            and r_volta.linha_tele
            and r_volta.linha_vis
            and r_volta.linha_mover
            and not falhas_volta
            and not falhas_const_volta
            and duracao_volta <= LIMITE_TELEPORTE_S + 0.05
        )
        obs_volta = (
            f"teleporte='{r_volta.linha_tele}' visibilidade='{r_volta.linha_vis}'"
            f" mover='{r_volta.linha_mover}' falhas_log={len(falhas_volta)}"
            f" falhas_construcao={len(falhas_const_volta)} duracao_s={duracao_volta:.1f}"
        )
        if r_volta.motivo:
            obs_volta += f" motivo='{r_volta.motivo}'"
        coletor.adicionar_ou_falhar(
            id="VIS-06",
            nome="Teleporte Noatum->Armia: Action Effect=1 e B volta a ver A",
            esperado=(
                "result=teleporte de A em 1044..1047,1724..1727 -> 2116,2100;"
                " visibilidade de A com acoes>=1, remocoes=0, criacoes>=1;"
                " mover com criacoes>=1, remocoes=0; sem falhas; ida e volta em ate 30s"
            ),
            observado=obs_volta,
            ok=ok_volta,
            evidencia=str(ev_a / "07-teleporte-volta.png"),
        )

        # Renova atividade de B antes do logout para evitar timeout ocioso do servidor.
        if handle_b:
            focar(janela, cron, handle_b)
            clicar_cliente(janela, entrada, handle_b, 405, 310)
            cron.dormir(0.5)

        # VIS-07: logout de A com B ainda em cena
        cursor_logout = len(ler_canal())
        if sessao_a is None:
            raise RuntimeError("sessao A nao iniciada")
        solicitar_parada_sessao(
            captura=captura,
            processos=processos,
            arquivos=arquivos,
            sessao=sessao_a,
            bin_dir=deps.bin_dir,
        )
        if wyd_a is not None:
            fechar_cliente_individual(
                processos=processos,
                janela=janela,
                arquivos=arquivos,
                relogio=cron,
                client_dir=deps.client_dir_a,
                wyd=wyd_a,
                launcher=launcher_a,
                hash_wyd=deps.hashes_originais["WYD.exe"],
            )
        r_logout = esperar_log(
            ler_log=ler_canal,
            desde=cursor_logout,
            padrao=rf"result=visibilidade_saida sessao={sessao_servidor_a} remocoes=(\d+)",
            timeout_s=12.0,
            relogio=cron,
        )
        linhas_logout = ler_log_desde(ler_canal, cursor_logout)
        falhas_logout = falhas_visibilidade(linhas_logout)
        linha_logout = r_logout.achadas[-1] if r_logout.ok else ""
        rem_logout = int(campo_log(linha_logout, "remocoes") or 0)
        ok_logout = bool(r_logout.ok and rem_logout >= 1 and not falhas_logout)
        if sessao_a is None:
            raise RuntimeError("sessao A nao iniciada")
        fim_a = parar_sessao_cliente(
            captura=captura,
            processos=processos,
            janela=janela,
            arquivos=arquivos,
            relogio=cron,
            sessao=sessao_a,
            client_dir=deps.client_dir_a,
            bin_dir=deps.bin_dir,
            originais_dir=deps.originais_dir,
            wyd=wyd_a,
            launcher=launcher_a,
            hashes_originais=deps.hashes_originais,
        )
        sessao_a_parada = True
        evidencia_a = str(Path(sessao_a.session_dir) / "ficha.md")
        obs_logout = (
            f"result='{linha_logout}' remocoes={rem_logout} falhas_log={len(falhas_logout)}"
        )
        if not ok_logout and linhas_logout:
            obs_logout += f" linhas='{resumir_linhas(linhas_logout, 2)}'"
        coletor.adicionar_ou_falhar(
            id="VIS-07",
            nome="Logout de A: B recebe RemoveMob LOGOUT",
            esperado=(
                "result=visibilidade_saida de A com remocoes>=1 (B ainda em cena) e"
                " sem falha de entrega"
            ),
            observado=obs_logout,
            ok=ok_logout,
            evidencia=str(ev_a / "ficha.md"),
        )
        captura_a_adicionada = True
        if not resultado_captura_cliente(
            id="CAP-01", rotulo="A", fim=fim_a, coletor=coletor, evidencia=evidencia_a
        ):
            raise RuntimeError("CAP-01 falhou")

        # Encerrando B
        if sessao_b is None:
            raise RuntimeError("sessao B nao iniciada")
        fim_b = parar_sessao_cliente(
            captura=captura,
            processos=processos,
            janela=janela,
            arquivos=arquivos,
            relogio=cron,
            sessao=sessao_b,
            client_dir=deps.client_dir_b,
            bin_dir=deps.bin_dir,
            originais_dir=deps.originais_dir,
            wyd=wyd_b,
            launcher=launcher_b,
            hashes_originais=deps.hashes_originais,
        )
        sessao_b_parada = True
        evidencia_b = str(Path(sessao_b.session_dir) / "ficha.md")
        captura_b_adicionada = True
        if not resultado_captura_cliente(
            id="CAP-02", rotulo="B", fim=fim_b, coletor=coletor, evidencia=evidencia_b
        ):
            raise RuntimeError("CAP-02 falhou")

        # VIS-08: logs do canal sem falhas de entrega/construcao
        linhas_run = ler_log_desde(ler_canal, cursor_run)
        falhas_run = falhas_visibilidade(linhas_run)
        construcao_run = falhas_construcao(linhas_run)
        coletor.adicionar_ou_falhar(
            id="VIS-08",
            nome="Logs do canal sem falhas de entrega/construcao",
            esperado=(
                "nenhuma linha result=visibilidade_entrega_falhou,"
                " result=visibilidade_construcao_falhou ou falhas_construcao>0 no canal"
            ),
            observado=(
                f"falhas_entrega_ou_construcao={len(falhas_run)}"
                f" falhas_construcao={len(construcao_run)} linhas_novas={len(linhas_run)}"
            ),
            ok=not falhas_run and not construcao_run,
        )
        fluxo_ok = True
    except Exception as exc:
        erro = str(exc)
        if handle_a:
            salvar_tela(
                tela=tela,
                janela=janela,
                relogio=cron,
                handle=handle_a,
                ev_dir=ev_a,
                nome="erro-cliente-a",
                salvar=salvar,
                arquivos=arquivos,
            )
        if handle_b:
            salvar_tela(
                tela=tela,
                janela=janela,
                relogio=cron,
                handle=handle_b,
                ev_dir=ev_b,
                nome="erro-cliente-b",
                salvar=salvar,
                arquivos=arquivos,
            )
        if not any(item.status == STATUS_FALHA for item in coletor.resultados):
            coletor.falha(id="ERRO", nome="Execucao da automacao", detalhe=erro)
    finally:
        if sessao_a is not None and not sessao_a_parada:
            try:
                fim_a = parar_sessao_cliente(
                    captura=captura,
                    processos=processos,
                    janela=janela,
                    arquivos=arquivos,
                    relogio=cron,
                    sessao=sessao_a,
                    client_dir=deps.client_dir_a,
                    bin_dir=deps.bin_dir,
                    originais_dir=deps.originais_dir,
                    wyd=wyd_a,
                    launcher=launcher_a,
                    hashes_originais=deps.hashes_originais,
                )
                sessao_a_parada = True
            except Exception as exc_a:
                if not erro:
                    erro = str(exc_a)
                with suppress(Exception):
                    fechar_cliente_individual(
                        processos=processos,
                        janela=janela,
                        arquivos=arquivos,
                        relogio=cron,
                        client_dir=deps.client_dir_a,
                        wyd=wyd_a,
                        launcher=launcher_a,
                    )
                sessao_a_parada = True
        if sessao_b is not None and not sessao_b_parada:
            try:
                fim_b = parar_sessao_cliente(
                    captura=captura,
                    processos=processos,
                    janela=janela,
                    arquivos=arquivos,
                    relogio=cron,
                    sessao=sessao_b,
                    client_dir=deps.client_dir_b,
                    bin_dir=deps.bin_dir,
                    originais_dir=deps.originais_dir,
                    wyd=wyd_b,
                    launcher=launcher_b,
                    hashes_originais=deps.hashes_originais,
                )
                sessao_b_parada = True
            except Exception as exc_b:
                if not erro:
                    erro = str(exc_b)
                with suppress(Exception):
                    fechar_cliente_individual(
                        processos=processos,
                        janela=janela,
                        arquivos=arquivos,
                        relogio=cron,
                        client_dir=deps.client_dir_b,
                        wyd=wyd_b,
                        launcher=launcher_b,
                    )
                sessao_b_parada = True
        if sessao_a is not None or sessao_b is not None:
            for nome in PROCESSOS_VERIFICADOS:
                if processos.pids_por_nome(nome):
                    processos.encerrar_por_nome(nome)
            cron.dormir(0.3)
        rest_err_a = ""
        rest_err_b = ""
        try:
            restaurador.restaurar(
                deps.client_dir_a,
                session_dir=Path(sessao_a.session_dir) if sessao_a is not None else None,
                capture_root=deps.capture_root,
            )
            restaurado_a = restaurador.estado(deps.client_dir_a).ok
        except Exception as exc_rest_a:
            rest_err_a = str(exc_rest_a)
        try:
            restaurador.restaurar(
                deps.client_dir_b,
                session_dir=Path(sessao_b.session_dir) if sessao_b is not None else None,
                capture_root=deps.capture_root,
            )
            restaurado_b = restaurador.estado(deps.client_dir_b).ok
        except Exception as exc_rest_b:
            rest_err_b = str(exc_rest_b)
        if sessao_a is not None and not captura_a_adicionada:
            captura_a_adicionada = True
            resultado_captura_cliente(
                id="CAP-01",
                rotulo="A",
                fim=fim_a,
                coletor=coletor,
                evidencia=evidencia_a,
            )
        if sessao_b is not None and not captura_b_adicionada:
            captura_b_adicionada = True
            resultado_captura_cliente(
                id="CAP-02",
                rotulo="B",
                fim=fim_b,
                coletor=coletor,
                evidencia=evidencia_b,
            )
        restantes = sum(len(processos.pids_por_nome(n)) for n in PROCESSOS_VERIFICADOS)
        parada_ok_a = sessao_a is None or sessao_a_parada
        parada_ok_b = sessao_b is None or sessao_b_parada
        ok_enc = restaurado_a and restaurado_b and restantes == 0 and parada_ok_a and parada_ok_b
        if estado_gravado:
            obs_enc = (
                f"arquivos_originais_A={restaurado_a} arquivos_originais_B={restaurado_b}"
                f" processos_restantes={restantes}"
                f" sessoes=A:{'parada' if sessao_a_parada else 'ativa'}"
                f" B:{'parada' if sessao_b_parada else 'ativa'}"
            )
            if rest_err_a:
                obs_enc += f" erro_restore_a='{rest_err_a}'"
            if rest_err_b:
                obs_enc += f" erro_restore_b='{rest_err_b}'"
            coletor.adicionar(
                id="ENC-01",
                nome="Restauracao dos dois clientes e limpeza de processos",
                esperado=(
                    "arquivos originais nos dois diretorios, nenhum"
                    " WYD/WYDLauncher/ECAP/CLI ativo e as sessoes iniciadas encerradas"
                ),
                observado=obs_enc,
                status=STATUS_PASS if ok_enc else STATUS_FALHA,
            )
        with suppress(Exception):
            linhas_run_final = ler_log_desde(ler_canal, cursor_run)
            filtradas = [
                linha
                for linha in linhas_run_final
                if re.search(r"result=(visibilidade|passo|teleporte|em_cena)", linha)
            ]
            arquivos.escrever_atomico(
                ev_root / "log-canal-visibilidade.txt", "\n".join(filtradas) + "\n"
            )
        falhas_finais = [item for item in coletor.resultados if item.status == STATUS_FALHA]
        limpo = parada_ok_a and parada_ok_b and restaurado_a and restaurado_b and restantes == 0
        ok_final_calc = fluxo_ok and not falhas_finais and not erro and ok_enc
        if estado_gravado and (ok_final_calc or limpo):
            remover_estado_ativo(arquivos=arquivos, caminho=estado_arquivo)
        resumo = coletor.resumo_dict(
            ok=ok_final_calc,
            erro=erro,
            duracao_s=duracao_s(inicio_utc, cron.agora_utc()),
            cabecalho={
                "inicio_utc": inicio_utc,
                "operador": deps.operador,
                "sessao_a": id_sessao_a,
                "sessao_b": id_sessao_b,
                "cliente_dir_a": str(deps.client_dir_a),
                "cliente_dir_b": str(deps.client_dir_b),
                "capture_root": str(deps.capture_root),
                "log_canal": deps.log_canal,
                "evidencias": str(ev_root),
            },
        )
        with suppress(Exception):
            arquivos.escrever_atomico(
                resumo_json, json.dumps(resumo, ensure_ascii=True, indent=2) + "\n"
            )
        with suppress(Exception):
            extras = [
                "## Sessoes e caminhos (fora do repositorio)",
                "",
                (
                    f"- Sessao A: {id_sessao_a} | cliente: {deps.client_dir_a}"
                    f" | ECAP: 127.0.0.1:8281 | peer: {deps.peer}"
                ),
                (
                    f"- Sessao B: {id_sessao_b} | cliente: {deps.client_dir_b}"
                    f" | ECAP: 127.0.0.2:8281 | peer: {deps.peer}"
                ),
                "- Rota fixa: spawn oficial de Armia (2096,2096) -> portal de Armia"
                " (2116..2119,2100..2103) -> Noatum (1044,1724) -> faixa"
                " (1044..1047,1724..1727), ida e volta em ate 30s, sem checagens de"
                " saida/retorno da vista; falha imediata fora do spawn."
                f"- Capturas: {deps.capture_root}",
                f"- Log do canal: {deps.log_canal}",
                f"- Evidencias: {ev_root}",
                "",
                "## Como repetir",
                "",
                "```bash",
                (
                    f"wyd-automacao visibilidade validar --client-dir-a"
                    f' "{deps.client_dir_a}" --client-dir-b "{deps.client_dir_b}"'
                    f" --peer {deps.peer} --health-url {deps.health_url}"
                    f' --log-servidor "{deps.log_canal}" --session-id-base {deps.session_id_base}'
                ),
                "```",
                "",
                (
                    "A execucao real depende do cliente 7662; este relatorio e registro de"
                    " validacao, nao substitui segunda leitura/golden."
                ),
            ]
            markdown = coletor.relatorio_md(
                titulo=(
                    f"Validacao de visibilidade com dois clientes - {inicio_legivel(inicio_utc)}"
                ),
                resumo=(
                    "Automacao assistida de visibilidade com dois clientes reais. Evidencias e"
                    " capturas fora do repositorio."
                ),
                extras=extras,
            )
            arquivos.escrever_atomico(relatorio, markdown)

    falhas_fluxo = [
        item
        for item in coletor.resultados
        if item.status == STATUS_FALHA and re.match(r"^(VIS-|PRE-|ERRO)", item.id)
    ]
    ok_final = ok_final_calc
    if ok_final:
        codigo_saida = 0
    elif falhas_fluxo:
        codigo_saida = 1
    else:
        codigo_saida = 2
    linhas = [
        *coletor.linhas_console(),
        (
            f"RESULTADO ok={ok_final} total={coletor.total} PASS={coletor.passou}"
            f" FALHA={coletor.falhou} sessao_a={id_sessao_a} sessao_b={id_sessao_b}"
            f" sessoes_servidor_a={sessao_servidor_a} sessoes_servidor_b={sessao_servidor_b}"
        ),
    ]
    if fim_a is not None or fim_b is not None:
        linhas.append(f"CAPTURAS A={fim_a is not None} B={fim_b is not None}")
    linhas.append(f"EVIDENCIAS {ev_root}")
    if erro:
        linhas.append(f"ERRO {erro}")
    return ResultadoFluxoVisibilidade(
        ok=ok_final,
        codigo_saida=codigo_saida,
        linhas=tuple(linhas),
        relatorio=relatorio,
        resumo_json=resumo_json,
        evidencias=ev_root,
        coletor=coletor,
    )
