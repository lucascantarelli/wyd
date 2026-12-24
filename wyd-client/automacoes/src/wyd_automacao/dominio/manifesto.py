"""Manifesto de evidencias com hash SHA-256 e tamanho dos artefatos."""

from __future__ import annotations

import hashlib
from collections.abc import Iterable, Mapping

from pydantic import BaseModel, ConfigDict, Field, field_validator

from wyd_automacao.dominio.validacao import sem_bom, validar_sha256, validar_utc


def sha256_de_bytes(dados: bytes) -> str:
    """Calcula o SHA-256 em hexadecimal minusculo."""
    return hashlib.sha256(dados).hexdigest()


def normalizar_caminho(caminho: str) -> str:
    """Normaliza para caminho relativo POSIX e recusa absolutos ou `..`."""
    bruto = caminho.strip().replace("\\", "/")
    if not bruto:
        raise ValueError("caminho do artefato nao pode ser vazio")
    if bruto.startswith("/") or (len(bruto) >= 2 and bruto[1] == ":"):
        raise ValueError("caminho do artefato deve ser relativo")
    partes = [parte for parte in bruto.split("/") if parte not in ("", ".")]
    if not partes or any(parte == ".." for parte in partes):
        raise ValueError("caminho do artefato nao pode sair da raiz")
    return "/".join(partes)


class ArtefatoManifesto(BaseModel):
    """Um artefato medido: caminho relativo, SHA-256 e tamanho em bytes."""

    model_config = ConfigDict(extra="forbid", frozen=True)

    caminho: str = Field(min_length=1)
    sha256: str
    tamanho: int = Field(ge=0)

    @field_validator("caminho")
    @classmethod
    def caminho_normalizado(cls, valor: str) -> str:
        return normalizar_caminho(valor)

    @field_validator("sha256")
    @classmethod
    def hash_valido(cls, valor: str) -> str:
        return validar_sha256(valor)

    @classmethod
    def de_bytes(cls, caminho: str, conteudo: bytes) -> ArtefatoManifesto:
        """Mede o conteudo e cria o artefato com hash e tamanho reais."""
        return cls(caminho=caminho, sha256=sha256_de_bytes(conteudo), tamanho=len(conteudo))

    def confere(self, conteudo: bytes) -> bool:
        """Confere tamanho e SHA-256 contra os bytes fornecidos."""
        return self.tamanho == len(conteudo) and self.sha256 == sha256_de_bytes(conteudo)


class Manifesto(BaseModel):
    """Manifesto de evidencia: identificacao da execucao e artefatos medidos."""

    model_config = ConfigDict(extra="forbid", frozen=True)

    versao: int = Field(default=1, ge=1)
    run_id: str = Field(min_length=1)
    gerado_em_utc: str
    artefatos: tuple[ArtefatoManifesto, ...] = ()

    @field_validator("run_id")
    @classmethod
    def run_id_sem_espacos_nas_bordas(cls, valor: str) -> str:
        if valor != valor.strip():
            raise ValueError("run_id nao pode ter espacos nas bordas")
        return valor

    @field_validator("gerado_em_utc")
    @classmethod
    def gerado_em_utc_valido(cls, valor: str) -> str:
        return validar_utc(valor, "gerado_em_utc")

    @field_validator("artefatos")
    @classmethod
    def caminhos_unicos_e_ordenados(
        cls, valores: tuple[ArtefatoManifesto, ...]
    ) -> tuple[ArtefatoManifesto, ...]:
        caminhos = [item.caminho for item in valores]
        if len(set(caminhos)) != len(caminhos):
            raise ValueError("manifesto contem caminhos duplicados")
        return tuple(sorted(valores, key=lambda item: item.caminho))

    @classmethod
    def de_arquivos(
        cls,
        *,
        run_id: str,
        gerado_em_utc: str,
        arquivos: Iterable[tuple[str, bytes]],
    ) -> Manifesto:
        """Monta o manifesto; a validacao ordena os artefatos por caminho."""
        itens = tuple(
            ArtefatoManifesto.de_bytes(caminho, conteudo) for caminho, conteudo in arquivos
        )
        return cls(run_id=run_id, gerado_em_utc=gerado_em_utc, artefatos=itens)

    def artefato(self, caminho: str) -> ArtefatoManifesto | None:
        """Devolve o artefato do caminho normalizado, ou None."""
        alvo = normalizar_caminho(caminho)
        for item in self.artefatos:
            if item.caminho == alvo:
                return item
        return None

    def conferir(self, arquivos: Mapping[str, bytes]) -> tuple[str, ...]:
        """Devolve os caminhos ausentes ou divergentes do manifesto."""
        normalizados = {
            normalizar_caminho(caminho): conteudo for caminho, conteudo in arquivos.items()
        }
        return tuple(
            item.caminho
            for item in self.artefatos
            if item.caminho not in normalizados or not item.confere(normalizados[item.caminho])
        )

    def para_json(self) -> str:
        """Serializa o manifesto em JSON determinístico."""
        return self.model_dump_json(indent=2)

    @classmethod
    def de_json(cls, texto: str) -> Manifesto:
        """Interpreta um manifesto JSON com validacao estrita."""
        return cls.model_validate_json(sem_bom(texto))
