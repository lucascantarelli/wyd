"""Utilitarios comuns dos fluxos de validacao real (login, Restart e Visibilidade)."""

from __future__ import annotations

import json
import re
from collections.abc import Callable, Iterable
from dataclasses import dataclass, field
from datetime import datetime
from pathlib import Path

from wyd_automacao.aplicacao.tempo import RelogioMedido
from wyd_automacao.dominio.log import linhas_desde
from wyd_automacao.portas.relogio import Relogio

STATUS_PASS = "PASS"  # noqa: S105 - status de relatorio, nao credencial
STATUS_FALHA = "FALHA"
STATUS_LIMITE = "LIMITE"
_PEER_LOOPBACK = re.compile(r"^127\.\d+\.\d+\.\d+:\d+$")


def duracao_s(inicio_utc: str, fim_utc: str) -> float:
    """Duracao em segundos entre dois instantes UTC ISO-8601 (0.0 se invalido)."""
    try:
        inicio = datetime.fromisoformat(inicio_utc.replace("Z", "+00:00"))
        fim = datetime.fromisoformat(fim_utc.replace("Z", "+00:00"))
    except ValueError:
        return 0.0
    return round((fim - inicio).total_seconds(), 1)


def inicio_legivel(inicio_utc: str) -> str:
    """Formata um instante UTC para o titulo dos relatorios."""
    try:
        instante = datetime.fromisoformat(inicio_utc.replace("Z", "+00:00"))
    except ValueError:
        return inicio_utc
    return instante.strftime("%Y-%m-%d %H:%M:%S")


def host_porta_loopback(valor: str) -> tuple[str, int] | None:
    """Aceita `127.x.x.x:porta`; devolve None para host/porta fora do contrato."""
    if not _PEER_LOOPBACK.match(valor):
        return None
    host, _, porta = valor.rpartition(":")
    try:
        return host, int(porta)
    except ValueError:
        return None


@dataclass(frozen=True, slots=True)
class ResultadoValidacao:
    """Linha da tabela de resultados dos relatorios de validacao."""

    id: str
    nome: str
    esperado: str
    observado: str
    status: str
    evidencia: str = ""


@dataclass(slots=True)
class ColetorValidacao:
    """Acumula resultados e gera `relatorio.md`/`resumo.json` no formato legado."""

    resultados: list[ResultadoValidacao] = field(default_factory=list)

    def adicionar(
        self,
        *,
        id: str,
        nome: str,
        esperado: str,
        observado: str,
        status: str,
        evidencia: str = "",
    ) -> ResultadoValidacao:
        resultado = ResultadoValidacao(id, nome, esperado, observado, status, evidencia)
        self.resultados.append(resultado)
        return resultado

    def adicionar_ou_falhar(
        self,
        *,
        id: str,
        nome: str,
        esperado: str,
        observado: str,
        ok: bool,
        evidencia: str = "",
    ) -> ResultadoValidacao:
        resultado = self.adicionar(
            id=id,
            nome=nome,
            esperado=esperado,
            observado=observado,
            status=STATUS_PASS if ok else STATUS_FALHA,
            evidencia=evidencia,
        )
        if not ok:
            raise RuntimeError(f"{id} falhou: {observado}")
        return resultado

    def falha(self, *, id: str, nome: str, detalhe: str) -> ResultadoValidacao:
        return self.adicionar(
            id=id,
            nome=nome,
            esperado="execucao sem erro",
            observado=detalhe,
            status=STATUS_FALHA,
        )

    @property
    def total(self) -> int:
        return len(self.resultados)

    @property
    def passou(self) -> int:
        return sum(1 for item in self.resultados if item.status == STATUS_PASS)

    @property
    def falhou(self) -> int:
        return sum(1 for item in self.resultados if item.status == STATUS_FALHA)

    def linhas_console(self) -> tuple[str, ...]:
        linhas: list[str] = []
        for item in self.resultados:
            sufixo = f" evidencia={Path(item.evidencia).name}" if item.evidencia else ""
            linhas.append(f"[{item.status}] {item.id} {item.nome} :: {item.observado}{sufixo}")
        return tuple(linhas)

    def relatorio_md(self, *, titulo: str, resumo: str, extras: Iterable[str]) -> str:
        linhas = [
            f"# {titulo}",
            "",
            resumo,
            "",
            "## Resultados",
            "",
            "| Id | Status | Nome | Esperado | Observado |",
            "|---|---|---|---|---|",
        ]
        for item in self.resultados:
            observado = item.observado.replace("|", "/")
            esperado = item.esperado.replace("|", "/")
            linhas.append(f"| {item.id} | {item.status} | {item.nome} | {esperado} | {observado} |")
        linhas.extend(["", *extras, ""])
        return "\n".join(linhas)

    def resumo_dict(
        self,
        *,
        ok: bool,
        erro: str,
        duracao_s: float,
        cabecalho: dict[str, object],
    ) -> dict[str, object]:
        dados: dict[str, object] = {
            "ok": ok,
            "duracao_s": duracao_s,
            "erro": erro,
            **cabecalho,
            "total": self.total,
            "pass": self.passou,
            "falha": self.falhou,
            "resultados": [
                {
                    "Id": item.id,
                    "Nome": item.nome,
                    "Esperado": item.esperado,
                    "Observado": item.observado,
                    "Status": item.status,
                    "Evidencia": item.evidencia,
                }
                for item in self.resultados
            ],
        }
        return dados


def campo_log(linha: str, campo: str) -> str:
    """Extrai `campo=valor` de uma linha de log (equivalente a `Get-CampoLog`)."""
    achado = re.search(rf"(?:^|\s){re.escape(campo)}=([^\s]+)", linha)
    return achado.group(1) if achado else ""


def resumir_linhas(linhas: Iterable[str], maximo: int = 3) -> str:
    """Resume as ultimas linhas nao vazias, cortando em 700 caracteres."""
    itens = [linha for linha in linhas if linha][-maximo:]
    if not itens:
        return "(sem linhas)"
    texto = " | ".join(itens)
    return texto[:700] + "..." if len(texto) > 700 else texto


def falhas_visibilidade(linhas: Iterable[str]) -> tuple[str, ...]:
    """Linhas de falha de entrega/construcao do canal."""
    padrao = re.compile(r"result=visibilidade_entrega_falhou|result=visibilidade_construcao_falhou")
    return tuple(linha for linha in linhas if padrao.search(linha))


def falhas_construcao(linhas: Iterable[str]) -> tuple[str, ...]:
    """Linhas com `falhas_construcao>0`."""
    ruins: list[str] = []
    for linha in linhas:
        achado = re.search(r"falhas_construcao=(\d+)", linha)
        if achado is not None and int(achado.group(1)) > 0:
            ruins.append(linha)
    return tuple(ruins)


@dataclass(frozen=True, slots=True)
class EsperaLog:
    """Resultado de esperar um padrao no log do canal/relay."""

    ok: bool
    linhas: tuple[str, ...]
    achadas: tuple[str, ...]


def ler_log_desde(ler_log: Callable[[], tuple[str, ...]], desde: int) -> tuple[str, ...]:
    """Linhas novas a partir do cursor `desde`."""
    return tuple(linhas_desde(tuple(ler_log()), max(0, desde)).linhas)


def esperar_condicao(
    *,
    condicao: Callable[[], bool],
    timeout_s: float,
    relogio: Relogio,
    intervalo_s: float = 0.15,
) -> bool:
    """Espera a condicao ficar verdadeira, checando antes de cada espera."""
    if condicao():
        return True
    cron = RelogioMedido(relogio)
    intervalo = intervalo_s if intervalo_s > 0 else 0.05
    while cron.decorrido + 1e-9 < timeout_s:
        restante = timeout_s - cron.decorrido
        pausa = min(intervalo, restante)
        if pausa > 0:
            cron.dormir(pausa)
        if condicao():
            return True
    return False


def esperar_log(
    *,
    ler_log: Callable[[], tuple[str, ...]],
    desde: int,
    padrao: str | re.Pattern[str],
    timeout_s: float,
    relogio: Relogio,
    intervalo_s: float = 0.25,
) -> EsperaLog:
    """Espera uma linha que case com `padrao` nas linhas novas do log."""
    regex = re.compile(padrao) if isinstance(padrao, str) else padrao
    cron = RelogioMedido(relogio)
    inicio = cron.decorrido
    while True:
        linhas = ler_log_desde(ler_log, desde)
        achadas = tuple(linha for linha in linhas if regex.search(linha))
        if achadas:
            return EsperaLog(ok=True, linhas=linhas, achadas=achadas)
        if cron.decorrido - inicio >= timeout_s:
            return EsperaLog(ok=False, linhas=linhas, achadas=())
        cron.dormir(intervalo_s)


def ler_estado_json(arquivos_texto: str) -> dict[str, object]:
    """Interpreta um JSON de estado para o cabecalho do relatorio."""
    try:
        dados = json.loads(arquivos_texto)
    except ValueError:
        return {}
    return dados if isinstance(dados, dict) else {}
