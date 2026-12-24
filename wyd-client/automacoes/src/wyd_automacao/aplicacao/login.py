"""Casos de uso de login: envio de credenciais com retry e troca de PIN."""

from __future__ import annotations

import contextlib
from collections.abc import Callable
from dataclasses import dataclass

from wyd_automacao.dominio.casos_login import CASOS_POR_ID
from wyd_automacao.dominio.log import tem_pin_ok
from wyd_automacao.dominio.login import (
    ESPERADO_TEC,
    NOME_TEC,
    LayoutPin,
    ResultadoParada,
    pin_deslocado,
)
from wyd_automacao.dominio.resultado import ResultadoTeste, StatusTeste
from wyd_automacao.portas.login import InterfaceLogin
from wyd_automacao.portas.relogio import Relogio

ESPERA_PROXYING = 2.0
INTERVALO_POLL = 0.1
ESPERA_CHANGE = 6.0
INTERVALO_CHANGE = 0.2
ESPERA_TELA = 3.0
ESPERA_SELECAO = 5.0
CLIQUE_LOGIN = (357, 330)
CLIQUE_ALTERAR = (476, 381)


@dataclass(frozen=True, slots=True)
class ResultadoTrocaPin:
    """Linhas geradas e se o PIN novo chegou a ser aceito pelo servidor."""

    resultados: tuple[ResultadoTeste, ...]
    novo_ativo: bool


def _esperar_condicao(
    condicao: Callable[[], bool],
    relogio: Relogio,
    *,
    timeout: float,
    intervalo: float,
) -> bool:
    passos = max(1, round(timeout / intervalo))
    for _ in range(passos):
        if condicao():
            return True
        relogio.dormir(intervalo)
    return bool(condicao())


def _esperar_layout(
    interface: InterfaceLogin,
    relogio: Relogio,
    *,
    timeout: float,
    intervalo: float,
    completo: bool,
) -> LayoutPin:
    layout = interface.ler_layout_pin()
    for _ in range(max(1, round(timeout / intervalo))):
        if (layout.total == 10) if completo else (layout.total < 10):
            return layout
        relogio.dormir(intervalo)
        layout = interface.ler_layout_pin()
    return layout


def enviar_credenciais(
    interface: InterfaceLogin,
    relogio: Relogio,
    *,
    usuario: str = "",
    senha: str = "",
    timeout: float = ESPERA_PROXYING,
    intervalo: float = INTERVALO_POLL,
) -> bool:
    """Envia login uma vez e repete so o clique se `proxying` nao abrir."""
    if not usuario or not senha:
        cred = interface.credenciais()
        usuario = usuario or cred.usuario
        senha = senha or cred.senha
    interface.focar()
    interface.marcar("credencial-enviada")
    interface.enviar_login(usuario, senha)
    if not _esperar_condicao(interface.tem_proxying, relogio, timeout=timeout, intervalo=intervalo):
        interface.focar()
        if not interface.tem_proxying():
            interface.marcar("login-clique-repetido")
            interface.clicar(*CLIQUE_LOGIN)
            _esperar_condicao(interface.tem_proxying, relogio, timeout=timeout, intervalo=intervalo)
    return interface.tem_proxying()


def esperar_char_selection(
    interface: InterfaceLogin,
    relogio: Relogio,
    *,
    timeout: float = ESPERA_SELECAO,
    intervalo: float = 0.3,
) -> bool:
    """Reproduz `Esperar-CharSelection`: teclado do PIN some e espera 800 ms."""
    for _ in range(max(1, round(timeout / intervalo))):
        relogio.dormir(intervalo)
        if interface.ler_layout_pin().total < 10:
            relogio.dormir(0.8)
            return True
    return False


def _resultado_tec(
    interface: InterfaceLogin,
    id_tec: str,
    parada: ResultadoParada | None,
    *,
    verificar_completa: bool,
) -> ResultadoTeste:
    evidencia = interface.caminho_evidencia("ficha.md")
    if parada is None:
        return ResultadoTeste.falha(id_tec, NOME_TEC, "sessao sem resultado de parada")
    status = (
        StatusTeste.PASSOU
        if parada.ok(verificar_completa=verificar_completa)
        else StatusTeste.FALHOU
    )
    return ResultadoTeste(
        id_tec,
        NOME_TEC,
        ESPERADO_TEC,
        parada.observacao(),
        status,
        evidencia,
    )


def trocar_pin(
    interface: InterfaceLogin,
    relogio: Relogio,
    *,
    sessao: str,
    prefixo: str,
    id_teste: str,
    nome_teste: str,
    esperado: str,
    pin_atual: str,
    pin_novo: str,
    id_tec: str,
    evidencia: str | None = None,
) -> ResultadoTrocaPin:
    """Porta de `Invoke-WydTrocaPinReal`: Alterar nas tres telas e TEC no fim."""
    resultados: list[ResultadoTeste] = []
    registrou = False
    novo_ativo = False
    aberto = False
    png_final = interface.caminho_evidencia(f"{prefixo}-nova-senha.png")
    evidencia_abertura = evidencia if evidencia is not None else f"{prefixo}-pin"
    try:
        layout = interface.abrir_contexto_pin(sessao, evidencia_abertura)
        aberto = True
        interface.focar()
        interface.enviar_pin(pin_atual, layout)
        interface.focar()
        baseline = len(interface.linhas_servidor())
        interface.clicar(*CLIQUE_ALTERAR)
        tem_change0 = _esperar_condicao(
            lambda: tem_pin_ok(
                interface.linhas_servidor()[baseline:], modos=("conferido",), change=0
            ),
            relogio,
            timeout=ESPERA_CHANGE,
            intervalo=INTERVALO_CHANGE,
        )
        layout_nova = LayoutPin()
        if tem_change0:
            layout_nova = _esperar_layout(
                interface,
                relogio,
                timeout=ESPERA_TELA,
                intervalo=INTERVALO_CHANGE,
                completo=True,
            )
        tela_nova = tem_change0 and layout_nova.total == 10
        png_final = interface.salvar_tela(f"{prefixo}-nova-senha")

        sem_frame_nova = False
        tela_repita = False
        tem_change1 = False
        selecao_abriu = False
        if tela_nova:
            interface.enviar_pin(pin_novo, layout_nova)
            interface.focar()
            interface.clicar(*CLIQUE_ALTERAR)
            relogio.dormir(0.65)
            layout_repita = interface.ler_layout_pin()
            tem_change1_cedo = tem_pin_ok(
                interface.linhas_servidor()[baseline:], modos=("alterado",), change=1
            )
            sem_frame_nova = not tem_change1_cedo
            tela_repita = layout_repita.total == 10
            interface.salvar_tela(f"{prefixo}-repita-senha")
            if tela_repita and sem_frame_nova:
                interface.enviar_pin(pin_novo, layout_repita)
                interface.focar()
                interface.clicar(*CLIQUE_ALTERAR)
                tem_change1 = _esperar_condicao(
                    lambda: tem_pin_ok(
                        interface.linhas_servidor()[baseline:], modos=("alterado",), change=1
                    ),
                    relogio,
                    timeout=ESPERA_CHANGE,
                    intervalo=INTERVALO_CHANGE,
                )
                if tem_change1:
                    novo_ativo = True
                    selecao_abriu = esperar_char_selection(interface, relogio, timeout=4.0)
                png_final = interface.salvar_tela(f"{prefixo}-concluida")

        ok = (
            tem_change0
            and tela_nova
            and sem_frame_nova
            and tela_repita
            and tem_change1
            and selecao_abriu
        )
        observado = (
            f"Alterar_1_change0={tem_change0} tela_nova_senha={tela_nova}"
            f" Alterar_2_sem_frame={sem_frame_nova} tela_repita={tela_repita}"
            f" Alterar_3_change1={tem_change1} selecao_abriu={selecao_abriu}"
        )
        resultados.append(
            ResultadoTeste(
                id_teste,
                nome_teste,
                esperado,
                observado,
                StatusTeste.PASSOU if ok else StatusTeste.FALHOU,
                png_final,
            )
        )
        registrou = True
    except Exception as exc:
        if not registrou:
            resultados.append(ResultadoTeste.falha(f"{id_teste}-ERRO", nome_teste, str(exc)))
        if aberto:
            with contextlib.suppress(Exception):
                interface.salvar_tela(f"{prefixo}-erro")
    try:
        if aberto:
            parada = interface.encerrar_sessao("")
            resultados.append(_resultado_tec(interface, id_tec, parada, verificar_completa=False))
    except Exception as exc:
        resultados.append(ResultadoTeste.falha(id_tec, NOME_TEC, str(exc)))
    return ResultadoTrocaPin(resultados=tuple(resultados), novo_ativo=novo_ativo)


def executar_troca_e_restauracao(
    interface: InterfaceLogin,
    relogio: Relogio,
) -> tuple[ResultadoTeste, ...]:
    """Executa PIN-09 e sempre tenta PIN-10, preservando o PIN original."""
    resultados: list[ResultadoTeste] = []
    pin_original = ""
    pin_novo = ""
    troca_iniciada = False
    novo_ativo = False
    caso_09 = CASOS_POR_ID["PIN-09"]
    caso_10 = CASOS_POR_ID["PIN-10"]
    try:
        pin_original = interface.credenciais().pin
        pin_novo = pin_deslocado(pin_original)
        troca_iniciada = True
        troca = trocar_pin(
            interface,
            relogio,
            sessao="pin-troca",
            prefixo="troca",
            id_teste="PIN-09",
            nome_teste=caso_09.nome,
            esperado=caso_09.esperado,
            pin_atual=pin_original,
            pin_novo=pin_novo,
            id_tec="PIN-TROCA-TEC",
        )
        resultados.extend(troca.resultados)
        novo_ativo = troca.novo_ativo
    except Exception as exc:
        resultados.append(ResultadoTeste.falha("PIN-TROCA-ERRO", "Troca real de PIN", str(exc)))
    finally:
        if troca_iniciada:
            pin_atual = pin_novo if novo_ativo else pin_original
            try:
                restauracao = trocar_pin(
                    interface,
                    relogio,
                    sessao="pin-restaurar",
                    prefixo="restaurar",
                    id_teste="PIN-10",
                    nome_teste=caso_10.nome,
                    esperado=caso_10.esperado,
                    pin_atual=pin_atual,
                    pin_novo=pin_original,
                    id_tec="PIN-REST-TEC",
                )
                resultados.extend(restauracao.resultados)
            except Exception as exc:
                resultados.append(
                    ResultadoTeste.falha("PIN-10-ERRO", "Restauracao do PIN original", str(exc))
                )
    return tuple(resultados)
