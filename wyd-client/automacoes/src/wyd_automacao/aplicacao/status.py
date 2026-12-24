"""Consulta de estados ativos e pidfile do relay para `captura status`."""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path

from wyd_automacao.dominio.estado import SessaoEstado, interpretar_estado_execucao
from wyd_automacao.dominio.recuperacao import PidfileRelay
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.relay import ControleRelay

ARQUIVOS_DE_ESTADO: tuple[tuple[str, str], ...] = (
    ("restart", "restart-ativa.json"),
    ("visibilidade", "visibilidade-ativa.json"),
)


@dataclass(frozen=True, slots=True)
class FluxoStatus:
    fluxo: str
    arquivo: str
    presente: bool
    valido: bool
    inicio_utc: str
    sessoes: tuple[SessaoEstado, ...]
    erro: str


@dataclass(frozen=True, slots=True)
class StatusCaptura:
    logs_dir: str
    fluxos: tuple[FluxoStatus, ...]
    relay: PidfileRelay

    def para_dict(self) -> dict[str, object]:
        """Converte o status para o formato `--json`."""
        return {
            "logs_dir": self.logs_dir,
            "fluxos": [
                {
                    "fluxo": fluxo.fluxo,
                    "arquivo": fluxo.arquivo,
                    "presente": fluxo.presente,
                    "valido": fluxo.valido,
                    "inicio_utc": fluxo.inicio_utc,
                    "erro": fluxo.erro,
                    "sessoes": [
                        {
                            "nome": sessao.nome,
                            "sessao": sessao.sessao,
                            "cliente_dir": sessao.cliente_dir,
                        }
                        for sessao in fluxo.sessoes
                    ],
                }
                for fluxo in self.fluxos
            ],
            "relay": {
                "pidfile": self.relay.caminho,
                "presente": self.relay.presente,
                "pid": self.relay.pid,
                "vivo": self.relay.vivo,
            },
        }


def consultar_status_captura(
    *,
    arquivos: Arquivos,
    relay: ControleRelay,
    logs_dir: Path,
    pidfile: Path,
) -> StatusCaptura:
    """Le os `*-ativa.json` e o pidfile do relay sem alterar nada."""
    fluxos: list[FluxoStatus] = []
    for fluxo, nome in ARQUIVOS_DE_ESTADO:
        arquivo = logs_dir / nome
        if not arquivos.eh_arquivo(arquivo):
            fluxos.append(FluxoStatus(fluxo, str(arquivo), False, False, "", (), ""))
            continue
        try:
            estado = interpretar_estado_execucao(arquivos.ler_texto(arquivo))
        except (OSError, ValueError) as exc:
            fluxos.append(FluxoStatus(fluxo, str(arquivo), True, False, "", (), str(exc)))
            continue
        fluxos.append(
            FluxoStatus(
                fluxo,
                str(arquivo),
                True,
                True,
                estado.inicio_utc,
                estado.sessoes(),
                "",
            )
        )
    return StatusCaptura(
        logs_dir=str(logs_dir),
        fluxos=tuple(fluxos),
        relay=relay.consultar_pidfile(pidfile),
    )
