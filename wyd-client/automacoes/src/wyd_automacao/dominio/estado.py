"""Estados ativos e de sessao da automacao (snapshots para recuperacao)."""

from __future__ import annotations

from dataclasses import dataclass

from pydantic import BaseModel, ConfigDict, Field, field_validator, model_validator

from wyd_automacao.dominio.validacao import sem_bom, validar_sha256, validar_utc


@dataclass(frozen=True, slots=True)
class SessaoEstado:
    """Sessao de captura referenciada por um estado ativo legado."""

    nome: str
    sessao: str
    cliente_dir: str


class EstadoAtivo(BaseModel):
    """Snapshot validado de uma execucao em andamento.

    O estado e gravado de forma atomica fora do repositorio e serve apenas para
    recuperar/limpar os recursos criados por esta execucao; nao e fonte de verdade
    de jogo nem diario de eventos.
    """

    model_config = ConfigDict(extra="forbid", frozen=True)

    versao: int = Field(default=1, ge=1)
    sessao: str = Field(min_length=1)
    run_id: str = Field(min_length=1)
    pids: tuple[int, ...] = ()
    relay_pid: int | None = Field(default=None, ge=1)
    arquivos: tuple[str, ...] = ()

    @field_validator("sessao", "run_id")
    @classmethod
    def sem_espacos_nas_bordas(cls, valor: str) -> str:
        if valor != valor.strip():
            raise ValueError("campo nao pode ter espacos nas bordas")
        return valor

    @field_validator("pids")
    @classmethod
    def pids_positivos(cls, valores: tuple[int, ...]) -> tuple[int, ...]:
        if any(pid <= 0 for pid in valores):
            raise ValueError("pid deve ser positivo")
        return valores


class EstadoExecucao(BaseModel):
    """Estado legado de execucao ativa (`restart-ativa.json`/`visibilidade-ativa.json`).

    Reproduz os campos gravados por `Write-EstadoRestart` e `Write-EstadoVisibilidade`;
    campos de relay sao opcionais porque so o fluxo de Restart os preenche.
    """

    model_config = ConfigDict(extra="forbid", frozen=True)

    status: str = Field(default="ativa", min_length=1)
    inicio_utc: str
    operador: str = ""
    capture_root: str = Field(min_length=1)
    bin_dir: str = ""
    evidencias: str = ""
    sessao_a: str = ""
    cliente_dir_a: str = ""
    sessao_b: str = ""
    cliente_dir_b: str = ""
    log_canal: str = ""
    peer_relay: str = ""
    peer_real: str = ""
    ctl_url: str = ""
    log_relay: str = ""

    @field_validator("inicio_utc")
    @classmethod
    def inicio_em_utc(cls, valor: str) -> str:
        return validar_utc(valor, "inicio_utc")

    def sessoes(self) -> tuple[SessaoEstado, ...]:
        """Lista as sessoes A/B presentes no estado, na ordem de recuperacao."""
        itens: list[SessaoEstado] = []
        if self.sessao_a or self.cliente_dir_a:
            itens.append(SessaoEstado("A", self.sessao_a, self.cliente_dir_a))
        if self.sessao_b or self.cliente_dir_b:
            itens.append(SessaoEstado("B", self.sessao_b, self.cliente_dir_b))
        return tuple(itens)


class EstadoCli(BaseModel):
    """Conteudo de `cli-state.json` publicado por `wyd-captura start`."""

    model_config = ConfigDict(extra="forbid", frozen=True)

    pid: int = Field(ge=1)
    listen: str = ""
    control: str = ""
    capture: str = ""
    events: str = ""
    session_id: str = Field(min_length=1)
    client: str = ""
    client_sha256: str
    client_size: int = Field(ge=0)
    peer: str = ""
    peer_pid: int = Field(default=0, ge=0)
    peer_spawned: bool = False
    operator: str = ""
    scenario: str = ""
    started_at_utc: str = ""
    adapter: str = ""
    client_dir: str = ""
    backup: str = ""
    serverlist_sha256_antes: str = ""
    serverlist_sha256_depois: str = ""
    sn_sha256_antes: str = ""
    sn_sha256_depois: str = ""

    @field_validator("session_id")
    @classmethod
    def sessao_sem_espacos_nas_bordas(cls, valor: str) -> str:
        if valor != valor.strip():
            raise ValueError("session_id nao pode ter espacos nas bordas")
        return valor

    @field_validator("client_sha256")
    @classmethod
    def hash_cliente_valido(cls, valor: str) -> str:
        return validar_sha256(valor)

    @field_validator(
        "serverlist_sha256_antes",
        "serverlist_sha256_depois",
        "sn_sha256_antes",
        "sn_sha256_depois",
    )
    @classmethod
    def hash_adaptador_valido_ou_vazio(cls, valor: str) -> str:
        return validar_sha256(valor, permitir_vazio=True)

    @field_validator("started_at_utc")
    @classmethod
    def inicio_em_utc(cls, valor: str) -> str:
        return validar_utc(valor, "started_at_utc") if valor else valor

    @model_validator(mode="after")
    def peer_coerente(self) -> EstadoCli:
        if self.peer_spawned and self.peer_pid <= 0:
            raise ValueError("peer_pid deve ser positivo quando peer_spawned e true")
        if not self.peer_spawned and self.peer_pid != 0:
            raise ValueError("peer_pid deve ser zero quando peer_spawned e false")
        return self


def interpretar_estado_execucao(texto: str) -> EstadoExecucao:
    """Interpreta o JSON de `*-ativa.json` com validacao estrita."""
    return EstadoExecucao.model_validate_json(sem_bom(texto))


def interpretar_estado_cli(texto: str) -> EstadoCli:
    """Interpreta o JSON de `cli-state.json` com validacao estrita."""
    return EstadoCli.model_validate_json(sem_bom(texto))
