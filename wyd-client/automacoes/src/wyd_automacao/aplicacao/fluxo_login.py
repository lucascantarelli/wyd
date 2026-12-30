"""Fluxo real de login do cliente 7662 (porte de `fluxo-login.ps1`)."""

from __future__ import annotations

import json
import re
from collections.abc import Mapping
from contextlib import suppress
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path
from typing import Any

from wyd_automacao.aplicacao.launcher import ProcessoJanela, abrir_jogo, iniciar_launcher
from wyd_automacao.aplicacao.leitura_ocr import ler_layout_pin, ler_regiao_ocr
from wyd_automacao.aplicacao.sessao_captura import Encerramento, parar_sessao, preparar_sessao
from wyd_automacao.aplicacao.ui import (
    clicar_cliente,
    enviar_login_cliente,
    enviar_pin_cliente,
    focar,
)
from wyd_automacao.dominio.coordenadas import (
    C_CANAL_1,
    C_CONECTAR_SELECAO,
    C_GRUPO_WYD,
    C_PIN_CONFIRMAR,
)
from wyd_automacao.dominio.ficha import FichaCaptura
from wyd_automacao.dominio.login import LayoutPin
from wyd_automacao.dominio.ocr import LeituraOcr
from wyd_automacao.dominio.originais import HASHES_ORIGINAIS
from wyd_automacao.dominio.sessao import SessaoCaptura
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.captura import Captura
from wyd_automacao.portas.credenciais import CredenciaisAmbiente
from wyd_automacao.portas.entrada import Entrada
from wyd_automacao.portas.guarda import Guarda
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.log_servidor import LogServidor
from wyd_automacao.portas.ocr import Ocr
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.relogio import Relogio
from wyd_automacao.portas.tela import Tela

ETAPAS = ("selecao-servidor", "login", "pin", "personagens")
ESPERA_PIN_S = 7.0
ESPERA_SAIR_PIN_S = 5.0
INTERVALO_PIN_S = 0.25
INTERVALO_SAIR_PIN_S = 0.3
_PIN_OK = re.compile(r"event=pin result=ok .*mode=(conferido|cadastrado)")


@dataclass(frozen=True, slots=True)
class DependenciasFluxoLogin:
    """Parametros de configuracao do fluxo de login."""

    sessao_id: str
    ate: str
    scenario: str
    client_dir: Path
    capture_root: Path
    evidencias_dir: Path
    bin_dir: Path
    logs_dir: Path
    originais_dir: Path
    operador: str = "Automacao Dev"
    salvar_evidencias: bool = True
    hashes_originais: Mapping[str, str] = HASHES_ORIGINAIS
    guarda: Guarda | None = None


@dataclass(frozen=True, slots=True)
class ResultadoFluxoLogin:
    """Resumo, linhas de saida e codigo de saida do fluxo de login."""

    resumo: dict[str, Any]
    linhas: tuple[str, ...]
    ok: bool
    codigo_saida: int
    evidencias: Path
    resumo_json: Path


def _duracao_s(inicio_utc: str, fim_utc: str) -> float:
    try:
        inicio = datetime.fromisoformat(inicio_utc.replace("Z", "+00:00"))
        fim = datetime.fromisoformat(fim_utc.replace("Z", "+00:00"))
    except ValueError:
        return 0.0
    return round((fim - inicio).total_seconds(), 1)


def _passos(espera_s: float, intervalo_s: float) -> int:
    return max(1, round(espera_s / intervalo_s))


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


def _ler_mensagem_recusa(
    *,
    tela: Tela,
    ocr: Ocr,
    janela: Janela,
    arquivos: Arquivos,
    handle: int,
    evidencias_dir: Path,
    salvar: bool,
) -> LeituraOcr:
    leitura = ler_regiao_ocr(
        tela=tela,
        ocr=ocr,
        janela=janela,
        arquivos=arquivos,
        handle=handle,
        regiao="mensagem",
        temp_dir=evidencias_dir,
        evidencias_dir=evidencias_dir if salvar else None,
        nome_evidencia="recusa",
    )
    if not salvar and leitura.png:
        arquivos.remover(Path(leitura.png))
    return leitura


def _codigo_saida(resumo: dict[str, Any]) -> int:
    if not resumo["ok"]:
        return 1
    if (
        not resumo["captura_completa"]
        or resumo["captura_motivo"] != "stop"
        or resumo["verify_exit"] != 0
        or resumo["restore_exit"] != 0
        or not resumo["cliente_restaurado"]
        or not resumo["arquivos_originais"]
        or not resumo["processos_limpos"]
    ):
        return 2
    return 0


def executar_fluxo_login(
    *,
    deps: DependenciasFluxoLogin,
    captura: Captura,
    credenciais: CredenciaisAmbiente,
    log_servidor: LogServidor,
    processos: Processos,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    ocr: Ocr,
    arquivos: Arquivos,
    relogio: Relogio,
) -> ResultadoFluxoLogin:
    """Executa o fluxo de login com as mesmas etapas e saidas do legado."""
    if deps.ate not in ETAPAS:
        raise ValueError(f"etapa invalida: {deps.ate}")
    evidencias = deps.evidencias_dir
    arquivos.garantir_diretorio(evidencias)
    resumo_json = evidencias / "resumo.json"
    inicio_utc = relogio.agora_utc()
    salvar = deps.salvar_evidencias
    resumo: dict[str, Any] = {
        "ok": False,
        "etapa": "",
        "sessao": deps.sessao_id,
        "evidencias": str(evidencias),
        "teclado_pin_lido": False,
        "login_aceito": False,
        "servidor_aceito": False,
        "servidor_accountsecure": False,
        "personagens": False,
        "captura_completa": False,
        "captura_motivo": "",
        "verify_exit": -1,
        "restore_exit": -1,
        "cliente_restaurado": False,
        "arquivos_originais": False,
        "processos_limpos": False,
        "erro": "",
    }
    etapa_atual = "inicio"
    sessao_ativa: SessaoCaptura | None = None
    linhas_antes = -1
    janela_wyd: ProcessoJanela | None = None
    encerramento: Encerramento | None = None

    def salvar_evidencia(nome: str) -> str:
        if not salvar:
            return ""
        caminho = evidencias / f"{nome}.png"
        imagem = tela.capturar_tela()
        tela.salvar(imagem, caminho)
        return str(caminho)

    try:
        usuario = ""
        senha = ""
        pin = ""
        if deps.ate != "selecao-servidor":
            cred = credenciais.obter()
            usuario, senha, pin = cred.usuario, cred.senha, cred.pin
        sessao_ativa = preparar_sessao(
            captura=captura,
            processos=processos,
            arquivos=arquivos,
            relogio=relogio,
            session_id=deps.sessao_id,
            scenario=deps.scenario,
            client_dir=deps.client_dir,
            capture_root=deps.capture_root,
            bin_dir=deps.bin_dir,
            logs_dir=deps.logs_dir,
            originais_dir=deps.originais_dir,
            operator=deps.operador,
            hashes_originais=deps.hashes_originais,
        )
        if deps.guarda is not None:
            deps.guarda.iniciar(
                session_id=deps.sessao_id,
                capture_root=deps.capture_root,
                client_dir=deps.client_dir,
                bin_dir=deps.bin_dir,
            )
        etapa_atual = "launcher"
        launcher = iniciar_launcher(
            processos=processos,
            janela=janela,
            arquivos=arquivos,
            relogio=relogio,
            client_dir=deps.client_dir,
            sem_sincronizar_canais=True,
        )
        salvar_evidencia("01-launcher")
        etapa_atual = "jogo"
        wyd = abrir_jogo(
            processos=processos,
            janela=janela,
            entrada=entrada,
            tela=tela,
            relogio=relogio,
            launcher=launcher,
        )
        janela_wyd = wyd
        area = janela.area_cliente(wyd.handle)
        if area.largura != 800 or area.altura != 600:
            raise RuntimeError(f"cliente abriu com area inesperada: {area.largura}x{area.altura}")
        salvar_evidencia("02-selecao-servidor")
        resumo["etapa"] = "selecao-servidor"
        resumo["ok"] = deps.ate == "selecao-servidor"

        if deps.ate != "selecao-servidor":
            etapa_atual = "servidor"
            focar(janela, relogio, wyd.handle)
            clicar_cliente(janela, entrada, wyd.handle, *C_GRUPO_WYD)
            relogio.dormir(0.9)
            salvar_evidencia("03-grupo-wyd")
            clicar_cliente(janela, entrada, wyd.handle, *C_CANAL_1)
            relogio.dormir(0.25)
            clicar_cliente(janela, entrada, wyd.handle, *C_CONECTAR_SELECAO)
            relogio.dormir(2.5)
            salvar_evidencia("04-login")
            resumo["etapa"] = "login"
            resumo["ok"] = deps.ate == "login"

            if deps.ate != "login":
                etapa_atual = "login"
                linhas_antes = len(log_servidor.linhas())
                focar(janela, relogio, wyd.handle)
                captura.marcar(sessao_ativa, "credencial-enviada", bin_dir=deps.bin_dir)
                enviar_login_cliente(
                    janela=janela,
                    entrada=entrada,
                    relogio=relogio,
                    handle=wyd.handle,
                    usuario=usuario,
                    senha=senha,
                )
                relogio.dormir(0.4)
                salvar_evidencia("05-login-enviado")

                layout = LayoutPin()
                recusa = False
                for _ in range(_passos(ESPERA_PIN_S, INTERVALO_PIN_S)):
                    relogio.dormir(INTERVALO_PIN_S)
                    linhas_novas = log_servidor.linhas()[linhas_antes:]
                    if any("result=recusado" in linha for linha in linhas_novas):
                        recusa = True
                        break
                    layout = ler_layout_pin(
                        tela=tela,
                        janela=janela,
                        handle=wyd.handle,
                        capturar_png=(evidencias / "05-pin.png") if salvar else None,
                    )
                    if layout.total == 10:
                        resumo["teclado_pin_lido"] = True
                        break

                if recusa:
                    relogio.dormir(0.5)
                    leitura = _ler_mensagem_recusa(
                        tela=tela,
                        ocr=ocr,
                        janela=janela,
                        arquivos=arquivos,
                        handle=wyd.handle,
                        evidencias_dir=evidencias,
                        salvar=salvar,
                    )
                    salvar_evidencia("05-recusa")
                    raise RuntimeError(
                        "login recusado pelo servidor; mensagem lida na tela: " + leitura.texto
                    )
                if layout.total != 10:
                    salvar_evidencia("05-erro-pin-nao-abriu")
                    raise RuntimeError(
                        f"tela do PIN nao apareceu (teclado lido: {layout.total} digitos)"
                    )
                captura.marcar(sessao_ativa, "handshake_end", bin_dir=deps.bin_dir)
                resumo["login_aceito"] = True
                resumo["etapa"] = "pin"
                resumo["ok"] = deps.ate == "pin"

                if deps.ate == "personagens":
                    resumo["ok"] = False
                    etapa_atual = "pin"
                    enviar_pin_cliente(entrada, relogio, pin, layout)
                    clicar_cliente(janela, entrada, wyd.handle, *C_PIN_CONFIRMAR)
                    relogio.dormir(0.5)
                    salvar_evidencia("06-pin-confirmado")
                    saiu = False
                    for _ in range(_passos(ESPERA_SAIR_PIN_S, INTERVALO_SAIR_PIN_S)):
                        relogio.dormir(INTERVALO_SAIR_PIN_S)
                        layout_depois = ler_layout_pin(tela=tela, janela=janela, handle=wyd.handle)
                        if layout_depois.total < 10:
                            saiu = True
                            break
                    if not saiu:
                        salvar_evidencia("06-erro-pin-nao-saiu")
                        raise RuntimeError("tela do PIN continuou aberta depois de Confirmar")
                    relogio.dormir(0.9)
                    captura.marcar(sessao_ativa, "resposta", bin_dir=deps.bin_dir)
                    salvar_evidencia("07-selecao-personagem")
                    resumo["personagens"] = True
                    resumo["etapa"] = "personagens"
                    resumo["ok"] = True
    except Exception as exc:
        resumo["erro"] = str(exc)
        if janela_wyd is not None or processos.pids_por_nome("WYD"):
            with suppress(Exception):
                salvar_evidencia(f"erro-{etapa_atual}")
    finally:
        if sessao_ativa is not None:
            try:
                encerramento = parar_sessao(
                    captura=captura,
                    processos=processos,
                    janela=janela,
                    arquivos=arquivos,
                    relogio=relogio,
                    sessao=sessao_ativa,
                    client_dir=deps.client_dir,
                    bin_dir=deps.bin_dir,
                    originais_dir=deps.originais_dir,
                    hashes_originais=deps.hashes_originais,
                )
                ficha = encerramento.ficha
                resumo["captura_completa"] = ficha.completa if ficha is not None else False
                resumo["captura_motivo"] = ficha.motivo if ficha is not None else ""
                resumo["verify_exit"] = encerramento.parada.verify_exit
                resumo["restore_exit"] = encerramento.parada.restore_exit
                resumo["cliente_restaurado"] = encerramento.parada.cliente_restaurado
                resumo["arquivos_originais"] = encerramento.parada.arquivos_originais
                resumo["processos_limpos"] = (
                    encerramento.parada.processos_limpos and not encerramento.launcher_ativo
                )
                resumo["ficha"] = _ficha_dict(ficha)
                if linhas_antes >= 0:
                    novas = log_servidor.linhas()[linhas_antes:]
                    resumo["servidor_aceito"] = any("result=aceito" in linha for linha in novas)
                    resumo["servidor_accountsecure"] = any(_PIN_OK.search(linha) for linha in novas)
                    if resumo["ok"]:
                        if resumo["etapa"] == "personagens" and not resumo["servidor_aceito"]:
                            resumo["ok"] = False
                            if not resumo["erro"]:
                                resumo["erro"] = "servidor nao registrou result=aceito para o login"
                        elif (
                            resumo["etapa"] == "personagens"
                            and not resumo["servidor_accountsecure"]
                        ):
                            resumo["ok"] = False
                            if not resumo["erro"]:
                                resumo["erro"] = (
                                    "servidor nao registrou event=pin result=ok (PIN aceito)"
                                )
            except Exception as exc:
                if not resumo["erro"]:
                    resumo["erro"] = str(exc)
        if deps.guarda is not None:
            with suppress(Exception):
                deps.guarda.parar(deps.sessao_id)
        resumo["duracao_s"] = _duracao_s(inicio_utc, relogio.agora_utc())
        with suppress(Exception):
            arquivos.escrever_atomico(
                resumo_json,
                json.dumps(resumo, ensure_ascii=True, indent=2) + "\n",
            )

    linhas = [
        "RESULTADO"
        f" ok={resumo['ok']} etapa={resumo['etapa']}"
        f" teclado_pin_lido={resumo['teclado_pin_lido']}"
        f" login_aceito={resumo['login_aceito']} personagens={resumo['personagens']}",
        "CAPTURA"
        f" completa={resumo['captura_completa']} motivo={resumo['captura_motivo']}"
        f" verify={resumo['verify_exit']} restore={resumo['restore_exit']}"
        f" cliente_restaurado={resumo['cliente_restaurado']}"
        f" arquivos_originais={resumo['arquivos_originais']}"
        f" processos_limpos={resumo['processos_limpos']}",
        f"EVIDENCIAS {evidencias}",
    ]
    if resumo["erro"]:
        linhas.append(f"ERRO {resumo['erro']}")
    return ResultadoFluxoLogin(
        resumo=resumo,
        linhas=tuple(linhas),
        ok=bool(resumo["ok"]),
        codigo_saida=_codigo_saida(resumo),
        evidencias=evidencias,
        resumo_json=resumo_json,
    )
