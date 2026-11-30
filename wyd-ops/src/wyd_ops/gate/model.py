"""Contrato de resultado de um domínio do gate."""

from __future__ import annotations

from dataclasses import dataclass, field


@dataclass
class CheckResult:
    """Resultado de um domínio, com resumo curto e detalhes sob demanda."""

    domain: str
    ok: bool
    summary: str
    problems: list[str] = field(default_factory=list)
    details: list[str] = field(default_factory=list)
    duration_ms: int = 0
    # Domínio em adoção: a regra reprova, mas o veredito do gate não. Ligado por
    # `WYD_GATE_AVISO` (nomes separados por vírgula), para comparar o backlog medido com a
    # árvore corrigida antes de o domínio passar a bloquear.
    aviso: bool = False

    @property
    def aprovado(self) -> bool:
        return self.ok or self.aviso

    @property
    def code(self) -> int:
        return 0 if self.aprovado else 1
