"""Comando GM pelo chat do cliente 7662 (`/gm comando ...`)."""

from __future__ import annotations

import re
from collections.abc import Callable

from wyd_automacao.aplicacao.tempo import RelogioMedido
from wyd_automacao.aplicacao.ui import focar
from wyd_automacao.portas.entrada import Entrada
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.relogio import Relogio

LIMITE_COMANDO_GM = 120


def formatar_comando_gm(comando: str) -> str:
    """Monta `/gm <comando>` e recusa texto vazio, controle ou nao ASCII."""
    comando = comando.strip()
    if not comando:
        raise ValueError("comando GM vazio")
    if comando.startswith("/"):
        raise ValueError("comando GM nao deve iniciar com '/'")
    if comando.startswith("+"):
        raise ValueError("comando GM nao usa prefixo '+'")
    if any(caractere in comando for caractere in "\r\n\x00"):
        raise ValueError("comando GM contem caractere de controle")
    texto = f"/gm {comando}"
    if not texto.isascii():
        raise ValueError("comando GM precisa usar apenas ASCII")
    if len(texto) > LIMITE_COMANDO_GM:
        raise ValueError("comando GM excede o limite do campo")
    return texto


def enviar_comando_gm(
    *,
    janela: Janela,
    entrada: Entrada,
    relogio: Relogio,
    handle: int,
    comando: str,
) -> str:
    """Abre o chat, limpa prefixo residual, digita `/gm comando` e envia com ENTER."""
    texto = formatar_comando_gm(comando)
    focar(janela, relogio, handle)
    entrada.tecla("ENTER")
    relogio.dormir(0.4)
    entrada.tecla("BACKSPACE", 8)
    relogio.dormir(0.1)
    entrada.enviar_texto(texto)
    relogio.dormir(0.3)
    entrada.tecla("ENTER")
    relogio.dormir(0.8)
    return texto


def _primeira_linha(linhas: tuple[str, ...], desde: int, padrao: re.Pattern[str]) -> str:
    for linha in linhas[desde:]:
        if padrao.search(linha):
            return linha
    return ""


def _aguardar(
    procurar: Callable[[], str],
    *,
    timeout_s: float,
    cron: RelogioMedido,
) -> tuple[bool, str]:
    inicio = cron.decorrido
    while True:
        achada = procurar()
        if achada:
            return True, achada
        if cron.decorrido - inicio >= timeout_s:
            return False, ""
        cron.dormir(0.25)


def linha_confirmacao_gm(
    linhas: tuple[str, ...],
    *,
    desde: int,
    sessao: int,
    comando: str,
) -> str:
    """Devolve a linha de auditoria de um comando GM com resultado `ok`, ou vazio."""
    padrao = re.compile(
        rf"result=gm_comando sessao={int(sessao)}\b.*\bcomando={re.escape(comando)}"
        r" resultado=ok(?:\s|$)"
    )
    return _primeira_linha(linhas, desde, padrao)


def aguardar_comando_gm(
    *,
    ler_log: Callable[[], tuple[str, ...]],
    desde: int,
    sessao: int,
    comando: str,
    timeout_s: float,
    cron: RelogioMedido,
) -> tuple[bool, str]:
    """Espera a confirmacao de um comando GM no log do canal."""
    return _aguardar(
        lambda: linha_confirmacao_gm(ler_log(), desde=desde, sessao=sessao, comando=comando),
        timeout_s=timeout_s,
        cron=cron,
    )


def linha_confirmacao_teleporte(
    linhas: tuple[str, ...],
    *,
    desde: int,
    sessao: int,
    x: int,
    y: int,
    comando: str = "move",
) -> str:
    """Devolve a linha de auditoria do teleporte GM exato, ou vazio."""
    padrao = re.compile(
        rf"result=gm_comando sessao={int(sessao)}\b.*\bcomando={re.escape(comando)}"
        r" resultado=ok"
        rf" x={int(x)} y={int(y)}(?:\s|$)"
    )
    return _primeira_linha(linhas, desde, padrao)


def aguardar_teleporte_gm(
    *,
    ler_log: Callable[[], tuple[str, ...]],
    desde: int,
    sessao: int,
    x: int,
    y: int,
    timeout_s: float,
    cron: RelogioMedido,
    comando: str = "move",
) -> tuple[bool, str]:
    """Espera a confirmacao do teleporte GM no log do canal."""
    return _aguardar(
        lambda: linha_confirmacao_teleporte(
            ler_log(), desde=desde, sessao=sessao, x=x, y=y, comando=comando
        ),
        timeout_s=timeout_s,
        cron=cron,
    )


def linha_recusa_gm(
    linhas: tuple[str, ...],
    *,
    desde: int,
    sessao: int,
) -> str:
    """Devolve a linha de recusa GM da sessao (flag desligada ou sem permissao)."""
    padrao = re.compile(
        rf"result=gm_recusado sessao={int(sessao)}\b"
        r".*\bmotivo=(?:flag_desligada|sem_permissao)(?:\s|$)"
    )
    return _primeira_linha(linhas, desde, padrao)


def motivo_recusa_gm(linha: str) -> str:
    """Extrai `motivo=` de uma linha de recusa GM, ou vazio."""
    achado = re.search(r"\bmotivo=([a-z_]+)", linha)
    return achado.group(1) if achado is not None else ""


def aguardar_recusa_gm(
    *,
    ler_log: Callable[[], tuple[str, ...]],
    desde: int,
    sessao: int,
    timeout_s: float,
    cron: RelogioMedido,
) -> tuple[bool, str]:
    """Espera a recusa do comando GM no log do canal."""
    return _aguardar(
        lambda: linha_recusa_gm(ler_log(), desde=desde, sessao=sessao),
        timeout_s=timeout_s,
        cron=cron,
    )


def destinos_notice_gm(linha: str) -> int:
    """Extrai `destinos=N` de uma linha de confirmacao de notice, ou 0."""
    achado = re.search(r"\bdestinos=(\d+)", linha)
    return int(achado.group(1)) if achado is not None else 0


def linha_em_cena_em(linha: str, *, sessao: int, x: int, y: int) -> bool:
    """Confere se a linha `em_cena` da sessao traz a posicao esperada."""
    padrao = re.compile(
        rf"result=em_cena sessao={int(sessao)}\b.*\bpos_x={int(x)} pos_y={int(y)}(?:\s|$)"
    )
    return bool(padrao.search(linha))
