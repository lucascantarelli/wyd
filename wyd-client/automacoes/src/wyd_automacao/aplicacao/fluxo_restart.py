"""Fluxo real de validacao do Restart/last_city (porte de `validar-restart.ps1`)."""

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
)
from wyd_automacao.aplicacao.leitura_ocr import ler_regiao_ocr
from wyd_automacao.aplicacao.restauracao import RestauradorCliente
from wyd_automacao.aplicacao.sessao_captura import Encerramento
from wyd_automacao.aplicacao.tempo import RelogioMedido
from wyd_automacao.aplicacao.ui import clicar_cliente, focar
from wyd_automacao.aplicacao.validacao import (
    STATUS_FALHA,
    STATUS_PASS,
    ColetorValidacao,
    duracao_s,
    esperar_log,
    host_porta_loopback,
    inicio_legivel,
    ler_log_desde,
)
from wyd_automacao.dominio.coordenadas import C_PORTAL_TELEPORTE
from wyd_automacao.dominio.ocr import texto_contem, texto_esperado
from wyd_automacao.dominio.originais import HASHES_ORIGINAIS
from wyd_automacao.dominio.sessao import SessaoCaptura
from wyd_automacao.dominio.tela import contar_pixels_claros
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.captura import Captura
from wyd_automacao.portas.controle_relay_fluxo import ControleRelayFluxo
from wyd_automacao.portas.credenciais import CredenciaisAmbiente
from wyd_automacao.portas.entrada import Entrada
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.log_servidor import LogServidor
from wyd_automacao.portas.ocr import Ocr
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.rede import Rede
from wyd_automacao.portas.relogio import Relogio
from wyd_automacao.portas.tela import Tela

PROCESSOS_VERIFICADOS = ("WYD", "WYDLauncher", "wyd-capture-endpoint", "wyd-captura")
ARQUIVOS_CLIENTE = ("WYD.exe", "WYDLauncher.exe", "serverlist.bin", "sn.bin")
_PONTOS_DIALOGO = ((400, 250), (400, 300), (420, 280), (380, 280), (400, 220), (400, 340))
_TITULO = "Validacao Restart/last_city"
PONTO_BASE_NOATUM: tuple[int, int] = (1050, 1706)
POSICAO_SALVA_NOATUM: tuple[int, int] = (1060, 1735)


@dataclass(frozen=True, slots=True)
class DependenciasRestart:
    """Configuracao do fluxo de Restart/last_city."""

    client_dir_a: Path
    capture_root: Path
    bin_dir: Path
    logs_dir: Path
    originais_dir: Path
    evidencias_dir: Path
    session_id_base: str
    scenario: str = "F-cena"
    operador: str = "Automacao Dev"
    peer_relay: str = "127.0.0.1:18290"
    peer_real: str = "127.0.0.1:18282"
    ctl_url: str = "http://127.0.0.1:18291"
    health_url: str = "http://127.0.0.1:17102/ready"
    log_canal: str = "/tmp/wyd-server-2.log"  # noqa: S108 - contrato legado
    log_relay: str = "/tmp/relay-restart.log"  # noqa: S108 - contrato legado
    last_city_esperada: int = 0
    spawn_x: int = 2096
    spawn_y: int = 2096
    posicao_salva_x: int = POSICAO_SALVA_NOATUM[0]
    posicao_salva_y: int = POSICAO_SALVA_NOATUM[1]
    noatum_x_min: int = 1036
    noatum_x_max: int = 1072
    noatum_y_min: int = 1700
    noatum_y_max: int = 1760
    salvar_evidencias: bool = True
    hashes_originais: Mapping[str, str] = HASHES_ORIGINAIS

    def id_sessao_a(self) -> str:
        return f"{self.session_id_base}-a"


@dataclass(frozen=True, slots=True)
class ResultadoFluxoRestart:
    """Saida completa do fluxo de Restart."""

    ok: bool
    codigo_saida: int
    linhas: tuple[str, ...]
    relatorio: Path
    resumo_json: Path
    evidencias: Path
    coletor: ColetorValidacao


def _dentro(x: int, y: int, deps: DependenciasRestart) -> bool:
    return (
        deps.noatum_x_min <= x <= deps.noatum_x_max and deps.noatum_y_min <= y <= deps.noatum_y_max
    )


def _posicao_salva(deps: DependenciasRestart) -> tuple[int, int]:
    return (deps.posicao_salva_x, deps.posicao_salva_y)


def _confere_posicao_salva(x: int, y: int, deps: DependenciasRestart) -> bool:
    return (x, y) == _posicao_salva(deps)


def _validar_posicao_salva(deps: DependenciasRestart) -> None:
    x, y = _posicao_salva(deps)
    if not _dentro(x, y, deps):
        raise RuntimeError(
            f"posicao salva ({x},{y}) fora de Noatum"
            f" ({deps.noatum_x_min}..{deps.noatum_x_max} x"
            f" {deps.noatum_y_min}..{deps.noatum_y_max})"
        )
    if (x, y) == PONTO_BASE_NOATUM:
        raise RuntimeError("posicao salva deve diferir do ponto-base de Noatum 1050,1706")


def _dialogo_restart_detectado(*, tela: Tela, janela: Janela, handle: int) -> bool:
    try:
        area = janela.area_cliente(handle)
        imagem = tela.capturar_regiao(area.x + 300, area.y + 354, 78, 31)
        return contar_pixels_claros(imagem) >= 30
    except Exception:
        return False


def executar_fluxo_restart(
    *,
    deps: DependenciasRestart,
    captura: Captura,
    credenciais: CredenciaisAmbiente,
    log_canal: LogServidor,
    log_relay: LogServidor,
    processos: Processos,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    ocr: Ocr,
    arquivos: Arquivos,
    relogio: Relogio,
    rede: Rede,
    controle_relay: ControleRelayFluxo,
) -> ResultadoFluxoRestart:
    """Executa o fluxo de Restart/last_city com capturas e relatorio proprios."""
    cron = RelogioMedido(relogio)
    inicio_utc = relogio.agora_utc()
    ev_root = deps.evidencias_dir
    ev_a = ev_root / "cliente-a"
    estado_arquivo = deps.logs_dir / "restart-ativa.json"
    id_sessao_a = deps.id_sessao_a()
    salvar = deps.salvar_evidencias
    coletor = ColetorValidacao()
    arquivos.garantir_diretorio(ev_a)
    arquivos.garantir_diretorio(deps.logs_dir)
    relatorio = ev_root / "relatorio.md"
    resumo_json = ev_root / "resumo.json"
    restaurador = RestauradorCliente(arquivos, deps.originais_dir, cron, deps.hashes_originais)

    def ler_canal() -> tuple[str, ...]:
        return log_canal.linhas()

    def ler_relay() -> tuple[str, ...]:
        return log_relay.linhas()

    estado_gravado = False
    fluxo_ok = False
    ok_final_calc = False
    erro = ""
    fim_a: Encerramento | None = None
    sessao_a: SessaoCaptura | None = None
    sessao_parada = False
    captura_adicionada = False
    restaurado = False
    sessao_servidor_a = 0
    client_id_a = 0
    cursor_run = 0
    cursor_relay_run = 0
    wyd_a = None
    launcher_a = None
    handle_a = 0

    try:
        # Pre-voo
        _validar_posicao_salva(deps)
        if arquivos.eh_arquivo(estado_arquivo):
            raise RuntimeError(
                f"estado de execucao anterior presente em {estado_arquivo};"
                " rode captura recuperar --fluxo restart antes"
            )
        for nome in PROCESSOS_VERIFICADOS:
            if processos.pids_por_nome(nome):
                raise RuntimeError(
                    f"processo ja ativo antes da sessao: {nome}; feche/recupere antes"
                )
        for nome_arq in ARQUIVOS_CLIENTE:
            if not arquivos.eh_arquivo(deps.client_dir_a / nome_arq):
                raise RuntimeError(f"arquivo ausente em {deps.client_dir_a}: {nome_arq}")
        estado_inicial = restaurador.estado(deps.client_dir_a)
        if not estado_inicial.ok:
            raise RuntimeError(
                f"arquivos originais do cliente nao conferem em {deps.client_dir_a};"
                " restaure antes de iniciar"
            )
        par_relay = host_porta_loopback(deps.peer_relay)
        if par_relay is None:
            raise RuntimeError("PeerRelay deve ser host IPv4 de loopback e porta")
        if not rede.tcp_conecta(par_relay[0], par_relay[1], 700):
            raise RuntimeError(
                f"relay nao escuta em {deps.peer_relay}; suba `wyd-automacao relay servir`"
            )
        par_real = host_porta_loopback(deps.peer_real)
        if par_real is None:
            raise RuntimeError("PeerReal deve ser host IPv4 de loopback e porta")
        if not rede.tcp_conecta(par_real[0], par_real[1], 700):
            raise RuntimeError(f"canal real nao escuta em {deps.peer_real}; suba o canal real")
        if not rede.http_pronto(deps.health_url):
            raise RuntimeError(f"canal real nao respondeu pronto em {deps.health_url}")
        relay_st = controle_relay.status()
        if not relay_st.ok:
            raise RuntimeError(
                f"controle do relay nao respondeu em {deps.ctl_url}/status: {relay_st.erro}"
            )
        if not log_canal.existe():
            raise RuntimeError(f"log do canal ausente: {deps.log_canal}")
        if not log_relay.existe():
            raise RuntimeError(f"log do relay ausente: {deps.log_relay}")
        for porta in (8281, 80):
            if rede.tcp_conecta("127.0.0.1", porta, 300):
                raise RuntimeError(f"porta ocupada antes de iniciar: 127.0.0.1:{porta}")
        coletor.adicionar(
            id="PRE-01",
            nome="Pre-voo de relay, canal, cliente e portas",
            esperado=(
                "relay e canal real ativos, ctl /status ok, cliente original, portas livres,"
                " logs presentes e posicao salva em Noatum diferente do ponto-base 1050,1706"
            ),
            observado=(
                f"peer_relay={deps.peer_relay} peer_real={deps.peer_real} ctl={deps.ctl_url}"
                f" connection={relay_st.connection} health={deps.health_url}"
                f" cliente={deps.client_dir_a} log_canal={deps.log_canal}"
                f" log_relay={deps.log_relay}"
                f" posicao_salva={deps.posicao_salva_x},{deps.posicao_salva_y}"
            ),
            status=STATUS_PASS,
        )

        campos_estado: dict[str, object] = {
            "status": "ativa",
            "inicio_utc": inicio_utc,
            "operador": deps.operador,
            "capture_root": str(deps.capture_root),
            "bin_dir": str(deps.bin_dir),
            "evidencias": str(ev_root),
            "sessao_a": id_sessao_a,
            "cliente_dir_a": str(deps.client_dir_a),
            "peer_relay": deps.peer_relay,
            "peer_real": deps.peer_real,
            "ctl_url": deps.ctl_url,
            "log_canal": deps.log_canal,
            "log_relay": deps.log_relay,
        }
        gravar_estado_ativo(arquivos=arquivos, caminho=estado_arquivo, campos=campos_estado)
        estado_gravado = True

        # Sessao de captura e login do cliente A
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
            peer=deps.peer_relay,
            dois_canais=True,
            hashes_originais=deps.hashes_originais,
        )
        cursor_run = len(ler_canal())
        cursor_relay_run = len(ler_relay())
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
        selecionar_servidor(
            janela=janela,
            entrada=entrada,
            relogio=cron,
            handle=handle_a,
            canal=1,
        )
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
        achado_id = re.search(r"client_id=(\d+)", res_a.linha_em_cena)
        client_id_a = int(achado_id.group(1)) if achado_id is not None else sessao_servidor_a

        # RST-01
        r_relay_con = esperar_log(
            ler_log=ler_relay,
            desde=cursor_relay_run,
            padrao=r"relay conectado peer=",
            timeout_s=8.0,
            relogio=cron,
        )
        r_em_cena = esperar_log(
            ler_log=ler_canal,
            desde=cursor_run,
            padrao=rf"result=em_cena sessao={sessao_servidor_a} ",
            timeout_s=5.0,
            relogio=cron,
        )
        linha_em_cena = r_em_cena.achadas[-1] if r_em_cena.ok else ""
        relay_obs = "relay_conectado=true" if r_relay_con.ok else "relay_conectado=false"
        coletor.adicionar_ou_falhar(
            id="RST-01",
            nome="Entrada em cena pelo relay e em_cena do servidor",
            esperado="relay conectado ao peer real e result=em_cena da sessao A",
            observado=(
                f"{relay_obs} em_cena='{linha_em_cena}' sessao={sessao_servidor_a}"
                f" client_id={client_id_a}"
            ),
            ok=r_relay_con.ok and r_em_cena.ok and sessao_servidor_a > 0,
        )

        # RST-02
        cursor_passo = len(ler_canal())
        focar(janela, cron, handle_a)
        clicar_cliente(janela, entrada, handle_a, 400, 380)
        r_passo = esperar_log(
            ler_log=ler_canal,
            desde=cursor_passo,
            padrao=rf"result=passo sessao={sessao_servidor_a} pos_x=(-?\d+) pos_y=(-?\d+)",
            timeout_s=4.0,
            relogio=cron,
        )
        linha_passo = r_passo.achadas[-1] if r_passo.ok else ""
        passo_ok = False
        passo_obs = "sem result=passo"
        if r_passo.ok:
            achado = re.search(r"pos_x=(-?\d+) pos_y=(-?\d+)", linha_passo)
            if achado is not None:
                px = int(achado.group(1))
                py = int(achado.group(2))
                passo_ok = _confere_posicao_salva(px, py, deps)
                passo_obs = (
                    f"passo='{linha_passo}' pos={px},{py}"
                    f" esperado_salvo={deps.posicao_salva_x},{deps.posicao_salva_y}"
                    f" igual_ao_ponto_base={(px, py) == PONTO_BASE_NOATUM}"
                    f" dentro_noatum={_dentro(px, py, deps)}"
                    f" limites={deps.noatum_x_min}..{deps.noatum_x_max},"
                    f"{deps.noatum_y_min}..{deps.noatum_y_max}"
                )
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle_a,
            ev_dir=ev_a,
            nome="05-mundo-noatum",
            salvar=salvar,
            arquivos=arquivos,
        )
        coletor.adicionar_ou_falhar(
            id="RST-02",
            nome=(
                "Entrada na posicao salva em Noatum, diferente do ponto-base 1050,1706"
                " (seed legado last_city=4 ignorado): primeiro passo no castelo"
            ),
            esperado=(
                f"result=passo da sessao A exatamente na posicao salva"
                f" ({deps.posicao_salva_x},{deps.posicao_salva_y}), diferente do ponto-base"
                f" {PONTO_BASE_NOATUM[0]},{PONTO_BASE_NOATUM[1]}"
            ),
            observado=passo_obs,
            ok=passo_ok,
        )

        # RST-03: injecao letal pelo relay
        cursor_relay_kill = len(ler_relay())
        kill = controle_relay.kill(client_id_a, 999999)
        r_inj_atk = esperar_log(
            ler_log=ler_relay,
            desde=cursor_relay_kill,
            padrao=r"INJECT AttackOne-letal",
            timeout_s=5.0,
            relogio=cron,
        )
        r_inj_rem = esperar_log(
            ler_log=ler_relay,
            desde=cursor_relay_kill,
            padrao=r"INJECT RemoveMob-1",
            timeout_s=5.0,
            relogio=cron,
        )
        cron.dormir(1.2)
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle_a,
            ev_dir=ev_a,
            nome="02-morreu",
            salvar=salvar,
            arquivos=arquivos,
        )
        linha_atk = r_inj_atk.achadas[-1] if r_inj_atk.ok else ""
        linha_rem = r_inj_rem.achadas[-1] if r_inj_rem.ok else ""
        coletor.adicionar_ou_falhar(
            id="RST-03",
            nome="Injecao letal AttackOne + RemoveMob tipo 1 pelo relay",
            esperado=(
                "ctl /kill ok=true, INJECT AttackOne-letal e INJECT RemoveMob-1 no log do relay"
            ),
            observado=(
                f"ctl='{kill.conteudo}' atk='{linha_atk}' remove='{linha_rem}' erro='{kill.erro}'"
            ),
            ok=kill.ok and r_inj_atk.ok and r_inj_rem.ok,
        )

        # RST-04: dialogo Retornar para a cidade?
        dialogo_ok = False
        dialogo_obs = "dialogo nao detectado"
        for _ in range(2):
            for pt_x, pt_y in _PONTOS_DIALOGO:
                if _dialogo_restart_detectado(tela=tela, janela=janela, handle=handle_a):
                    dialogo_ok = True
                    break
                focar(janela, cron, handle_a)
                clicar_cliente(janela, entrada, handle_a, pt_x, pt_y)
                cron.dormir(0.6)
                if _dialogo_restart_detectado(tela=tela, janela=janela, handle=handle_a):
                    dialogo_ok = True
                    break
            if dialogo_ok:
                break
            cron.dormir(0.8)
        ocr_ok = False
        if dialogo_ok:
            salvar_tela(
                tela=tela,
                janela=janela,
                relogio=cron,
                handle=handle_a,
                ev_dir=ev_a,
                nome="03-dialogo",
                salvar=salvar,
                arquivos=arquivos,
            )
            try:
                leitura = ler_regiao_ocr(
                    tela=tela,
                    ocr=ocr,
                    janela=janela,
                    arquivos=arquivos,
                    handle=handle_a,
                    regiao="dialogo",
                    temp_dir=ev_a,
                    evidencias_dir=ev_a if salvar else None,
                    nome_evidencia="dialogo-restart",
                )
                tem_retornar = texto_contem(leitura.texto, "Retornar")
                tem_cidade = texto_contem(leitura.texto, "cidade")
                ocr_ok = (tem_retornar and tem_cidade) or texto_esperado(
                    leitura.texto,
                    leitura.linhas,
                    "Retornar para a cidade?",
                    minimo=0.62,
                )
                dialogo_obs = (
                    f"dialogo=true ocr='{leitura.texto}' retornar={tem_retornar}"
                    f" cidade={tem_cidade}"
                )
            except Exception as exc:
                dialogo_obs = f"dialogo=true ocr_erro='{exc}'"
                ocr_ok = True
        else:
            salvar_tela(
                tela=tela,
                janela=janela,
                relogio=cron,
                handle=handle_a,
                ev_dir=ev_a,
                nome="03-sem-dialogo",
                salvar=salvar,
                arquivos=arquivos,
            )
        coletor.adicionar_ou_falhar(
            id="RST-04",
            nome="Dialogo Retornar para a cidade? detectado apos clique no corpo/campo",
            esperado="dialogo modal visivel com texto Retornar para a cidade?",
            observado=dialogo_obs,
            ok=dialogo_ok and ocr_ok,
        )

        # RST-05..07: confirmar e validar Restart/last_city
        cursor_relay_restart = len(ler_relay())
        cursor_srv_restart = len(ler_canal())
        focar(janela, cron, handle_a)
        clicar_cliente(janela, entrada, handle_a, *C_PORTAL_TELEPORTE)
        r_c2s = esperar_log(
            ler_log=ler_relay,
            desde=cursor_relay_restart,
            padrao=r"C2S_RESTART_FRAME=",
            timeout_s=12.0,
            relogio=cron,
        )
        r_srv_restart = esperar_log(
            ler_log=ler_canal,
            desde=cursor_srv_restart,
            padrao=rf"result=restart sessao={sessao_servidor_a} ",
            timeout_s=8.0,
            relogio=cron,
        )
        r_action = esperar_log(
            ler_log=ler_relay,
            desde=cursor_relay_restart,
            padrao=r"S2C_ACTION pos_x=",
            timeout_s=6.0,
            relogio=cron,
        )
        cron.dormir(1.5)
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=cron,
            handle=handle_a,
            ev_dir=ev_a,
            nome="04-apos-restart",
            salvar=salvar,
            arquivos=arquivos,
        )
        linha_c2s = r_c2s.achadas[-1] if r_c2s.ok else ""
        frame_ok = False
        frame_obs = "sem C2S_RESTART_FRAME"
        if r_c2s.ok:
            linhas_relay = ler_log_desde(ler_relay, cursor_relay_restart)
            planas = [linha for linha in linhas_relay if linha.startswith("C2S_RESTART_PLAIN=")]
            linha_plain = planas[-1] if planas else ""
            achado_plain = re.match(r"^C2S_RESTART_PLAIN=([0-9a-f]+)$", linha_plain)
            if achado_plain is not None:
                hexa = achado_plain.group(1)
                id_hex = int(client_id_a).to_bytes(2, "little", signed=True).hex()
                tam_ok = len(hexa) == 24
                size_ok = tam_ok and hexa[0:4] == "0c00"
                tipo_ok = tam_ok and hexa[8:12] == "8902"
                id_ok = tam_ok and hexa[12:16] == id_hex
                frame_ok = tam_ok and size_ok and tipo_ok and id_ok
                frame_obs = (
                    f"frame='{linha_c2s}' plain='{hexa}' tamanho_bytes={len(hexa) // 2}"
                    f" size_ok={size_ok} tipo_ok={tipo_ok} id_ok={id_ok} id_hex={id_hex}"
                )
            else:
                frame_obs = f"frame='{linha_c2s}' plain='{linha_plain}'"
        coletor.adicionar_ou_falhar(
            id="RST-05",
            nome="Clique Confirmar envia C2S Restart (0x0289, header-only 12 B)",
            esperado="C2S_RESTART_FRAME com plain 0c00..8902.. id=client_id e 12 bytes",
            observado=frame_obs,
            ok=frame_ok,
        )

        linha_restart = r_srv_restart.achadas[-1] if r_srv_restart.ok else ""
        restart_ok = False
        restart_obs = "sem result=restart"
        if r_srv_restart.ok:
            achado = re.search(
                r"result=restart sessao=(\d+) pos_x=(-?\d+) pos_y=(-?\d+)"
                r" destino_x=(-?\d+) destino_y=(-?\d+)",
                linha_restart,
            )
            if achado is not None:
                sess_log = int(achado.group(1))
                pos_x = int(achado.group(2))
                pos_y = int(achado.group(3))
                dst_x = int(achado.group(4))
                dst_y = int(achado.group(5))
                origem_salva = _confere_posicao_salva(pos_x, pos_y, deps)
                restart_ok = (
                    sess_log == sessao_servidor_a
                    and origem_salva
                    and dst_x == deps.spawn_x
                    and dst_y == deps.spawn_y
                )
                restart_obs = (
                    f"linha='{linha_restart}' sessao_ok={sess_log == sessao_servidor_a}"
                    f" pos={pos_x},{pos_y} origem_salva={origem_salva}"
                    f" esperado_salvo={deps.posicao_salva_x},{deps.posicao_salva_y}"
                    f" destino={dst_x},{dst_y} destino_esperado={deps.spawn_x},{deps.spawn_y}"
                )
            else:
                restart_obs = f"linha_inesperada='{linha_restart}'"
        recusados = [
            linha
            for linha in ler_log_desde(ler_canal, cursor_srv_restart)
            if "result=restart_recusado" in linha
        ]
        if recusados:
            restart_ok = False
            restart_obs = restart_obs + " recusado=" + " | ".join(recusados)
        coletor.adicionar_ou_falhar(
            id="RST-06",
            nome="result=restart no servidor com destino na cidade de nascimento",
            esperado=(
                f"result=restart sessao={sessao_servidor_a} origem na posicao salva"
                f" ({deps.posicao_salva_x},{deps.posicao_salva_y}) em Noatum e"
                f" destino_x={deps.spawn_x} destino_y={deps.spawn_y}"
            ),
            observado=restart_obs,
            ok=restart_ok,
        )

        linha_action = r_action.achadas[-1] if r_action.ok else ""
        action_ok = False
        action_obs = "sem S2C_ACTION"
        if r_action.ok:
            achado = re.search(
                r"S2C_ACTION pos_x=(-?\d+) pos_y=(-?\d+) effect=(\d+) speed=(\d+)"
                r" target_x=(-?\d+) target_y=(-?\d+)",
                linha_action,
            )
            if achado is not None:
                apx = int(achado.group(1))
                apy = int(achado.group(2))
                eff = int(achado.group(3))
                spd = int(achado.group(4))
                atx = int(achado.group(5))
                aty = int(achado.group(6))
                origem_action = _confere_posicao_salva(apx, apy, deps)
                action_ok = (
                    eff == 1 and origem_action and atx == deps.spawn_x and aty == deps.spawn_y
                )
                action_obs = (
                    f"{linha_action} effect={eff} speed={spd} pos={apx},{apy}"
                    f" origem_salva={origem_action}"
                    f" esperado_salvo={deps.posicao_salva_x},{deps.posicao_salva_y}"
                    f" target={atx},{aty}"
                    f" destino_esperado={deps.spawn_x},{deps.spawn_y}"
                )
            else:
                action_obs = f"linha_inesperada='{linha_action}'"
        coletor.adicionar_ou_falhar(
            id="RST-07",
            nome="S2C Action Effect=1 com destino na cidade de nascimento",
            esperado=(
                f"S2C_ACTION effect=1 origem na posicao salva"
                f" ({deps.posicao_salva_x},{deps.posicao_salva_y}) em Noatum e"
                f" target_x={deps.spawn_x} target_y={deps.spawn_y}"
            ),
            observado=action_obs,
            ok=action_ok,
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
        if not any(item.status == STATUS_FALHA for item in coletor.resultados):
            coletor.falha(id="ERRO", nome="Execucao da automacao", detalhe=erro)
    finally:
        if sessao_a is not None and not sessao_parada:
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
                sessao_parada = True
            except Exception as exc_fim:
                if not erro:
                    erro = str(exc_fim)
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
                sessao_parada = True
        if sessao_a is not None and not captura_adicionada:
            evidencia_ficha = (
                str(Path(sessao_a.session_dir) / "ficha.md") if fim_a is not None else ""
            )
            resultado_captura_cliente(
                id="CAP-01",
                rotulo="A",
                fim=fim_a,
                coletor=coletor,
                evidencia=evidencia_ficha,
            )
            captura_adicionada = True
        with suppress(Exception):
            restaurado = restaurador.estado(deps.client_dir_a).ok
        restantes = sum(len(processos.pids_por_nome(nome)) for nome in PROCESSOS_VERIFICADOS)
        parada_ok = sessao_a is None or sessao_parada
        ok_enc = parada_ok and restaurado and restantes == 0
        if estado_gravado:
            obs_enc = (
                f"arquivos_originais_A={restaurado} processos_restantes={restantes}"
                f" sessao_A={'parada' if sessao_parada else 'ativa'}"
            )
            if fim_a is not None:
                obs_enc += (
                    f" verify={fim_a.parada.verify_exit} restore={fim_a.parada.restore_exit}"
                    f" cliente_restaurado={fim_a.parada.cliente_restaurado}"
                )
            coletor.adicionar(
                id="ENC-01",
                nome="Restauracao do cliente A e limpeza de processos",
                esperado=(
                    "arquivos originais no diretorio do cliente A, nenhum"
                    " WYD/WYDLauncher/ECAP/CLI ativo e sessao encerrada"
                ),
                observado=obs_enc,
                status=STATUS_PASS if ok_enc else STATUS_FALHA,
            )
        with suppress(Exception):
            linhas_run = ler_log_desde(ler_canal, cursor_run)
            filtradas = [
                linha
                for linha in linhas_run
                if re.search(r"result=(em_cena|passo|restart|restart_recusado|visibilidade)", linha)
            ]
            arquivos.escrever_atomico(
                ev_root / "log-canal-restart.txt", "\n".join(filtradas) + "\n"
            )
        with suppress(Exception):
            linhas_relay_run = ler_log_desde(ler_relay, cursor_relay_run)
            filtradas_relay = [
                linha
                for linha in linhas_relay_run
                if re.search(r"relay |C2S_|S2C_ACTION|INJECT|CTL ", linha)
            ]
            arquivos.escrever_atomico(
                ev_root / "log-relay-restart.txt", "\n".join(filtradas_relay) + "\n"
            )
        falhas_finais = [item for item in coletor.resultados if item.status == STATUS_FALHA]
        limpo = parada_ok and restaurado and restantes == 0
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
                "sessao_servidor_a": sessao_servidor_a,
                "client_id_a": client_id_a,
                "cliente_dir_a": str(deps.client_dir_a),
                "peer_relay": deps.peer_relay,
                "peer_real": deps.peer_real,
                "ctl_url": deps.ctl_url,
                "capture_root": str(deps.capture_root),
                "log_canal": deps.log_canal,
                "log_relay": deps.log_relay,
                "evidencias": str(ev_root),
                "last_city_esperada": deps.last_city_esperada,
                "posicao_salva_x": deps.posicao_salva_x,
                "posicao_salva_y": deps.posicao_salva_y,
                "ponto_base_noatum_x": PONTO_BASE_NOATUM[0],
                "ponto_base_noatum_y": PONTO_BASE_NOATUM[1],
                "spawn_esperado_x": deps.spawn_x,
                "spawn_esperado_y": deps.spawn_y,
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
                    f" | ECAP: 127.0.0.1:8281 | peer relay: {deps.peer_relay}"
                    f" | peer real: {deps.peer_real}"
                ),
                f"- Relay ctl: {deps.ctl_url}",
                f"- Capturas: {deps.capture_root}",
                f"- Log do canal: {deps.log_canal}",
                f"- Log do relay: {deps.log_relay}",
                f"- Evidencias: {ev_root}",
                (
                    f"- Entrada esperada no login: posicao salva em Noatum {deps.posicao_salva_x},"
                    f"{deps.posicao_salva_y}, diferente do ponto-base"
                    f" {PONTO_BASE_NOATUM[0]},{PONTO_BASE_NOATUM[1]} (last_city=4 ignorado)"
                ),
                (
                    f"- Retorno esperado do Restart: last_city={deps.last_city_esperada} (Armia),"
                    f" spawn={deps.spawn_x},{deps.spawn_y}"
                ),
                "",
                "## Como repetir",
                "",
                "```bash",
                (
                    f'wyd-automacao restart validar --client-dir-a "{deps.client_dir_a}"'
                    f" --peer-relay {deps.peer_relay} --peer-real {deps.peer_real}"
                    f" --ctl-url {deps.ctl_url} --health-url {deps.health_url}"
                    f' --log-servidor "{deps.log_canal}" --log-relay "{deps.log_relay}"'
                    f" --session-id-base {deps.session_id_base}"
                    f" --posicao-salva-x {deps.posicao_salva_x}"
                    f" --posicao-salva-y {deps.posicao_salva_y}"
                ),
                "```",
                "",
                (
                    "O fluxo nao altera o banco: o seed legado last_city=4 (ignorado como spawn)"
                    " e a restauracao do banco temporario ficam fora do repositorio. Para"
                    " RST-02/RST-06/RST-07, a posicao salva do personagem deve estar em Noatum"
                    f" em {deps.posicao_salva_x},{deps.posicao_salva_y}, diferente do ponto-base"
                    f" {PONTO_BASE_NOATUM[0]},{PONTO_BASE_NOATUM[1]}; o login deve ignorar"
                    " last_city=4 e entrar nessa posicao; o Restart retorna para Armia."
                    " A execucao real depende do cliente 7662 e do relay dev-only."
                ),
            ]
            markdown = coletor.relatorio_md(
                titulo=f"{_TITULO} - {inicio_legivel(inicio_utc)}",
                resumo=(
                    "Automacao real do cliente 7662 para Restart/last_city com Relay dev-only,"
                    " evidencias fora do repositorio."
                ),
                extras=extras,
            )
            arquivos.escrever_atomico(relatorio, markdown)

    falhas_fluxo = [
        item
        for item in coletor.resultados
        if item.status == STATUS_FALHA and re.match(r"^(RST-|PRE-|ERRO)", item.id)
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
            f" FALHA={coletor.falhou} sessao_a={id_sessao_a}"
            f" sessao_servidor_a={sessao_servidor_a} client_id={client_id_a}"
        ),
    ]
    if fim_a is not None:
        linhas.append(
            f"CAPTURA A=completa={fim_a.parada.completa} motivo={fim_a.parada.motivo}"
            f" verify={fim_a.parada.verify_exit} restore={fim_a.parada.restore_exit}"
        )
    linhas.append(f"EVIDENCIAS {ev_root}")
    if erro:
        linhas.append(f"ERRO {erro}")
    return ResultadoFluxoRestart(
        ok=ok_final,
        codigo_saida=codigo_saida,
        linhas=tuple(linhas),
        relatorio=relatorio,
        resumo_json=resumo_json,
        evidencias=ev_root,
        coletor=coletor,
    )
