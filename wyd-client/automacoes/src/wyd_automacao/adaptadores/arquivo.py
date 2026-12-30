"""Adaptador de arquivos com `pathlib`, `hashlib` e escrita atomica."""

from __future__ import annotations

import hashlib
import os
import shutil
from pathlib import Path


class ArquivosSistema:
    """Operacoes reais de arquivo usadas pela aplicacao."""

    def existe(self, caminho: Path) -> bool:
        return caminho.exists()

    def eh_arquivo(self, caminho: Path) -> bool:
        return caminho.is_file()

    def eh_diretorio(self, caminho: Path) -> bool:
        return caminho.is_dir()

    def ler_texto(self, caminho: Path) -> str:
        return caminho.read_text(encoding="utf-8")

    def ler_bytes(self, caminho: Path) -> bytes:
        return caminho.read_bytes()

    def escrever_atomico(self, caminho: Path, texto: str) -> None:
        caminho.parent.mkdir(parents=True, exist_ok=True)
        temporario = caminho.with_name(caminho.name + f".{os.getpid()}.tmp")
        try:
            temporario.write_text(texto, encoding="utf-8", newline="\n")
            temporario.replace(caminho)
        finally:
            if temporario.exists():
                temporario.unlink(missing_ok=True)

    def anexar_texto(self, caminho: Path, texto: str) -> None:
        caminho.parent.mkdir(parents=True, exist_ok=True)
        with caminho.open("a", encoding="utf-8", newline="\n") as arquivo:
            arquivo.write(texto)

    def garantir_diretorio(self, caminho: Path) -> None:
        caminho.mkdir(parents=True, exist_ok=True)

    def remover(self, caminho: Path) -> None:
        try:
            caminho.unlink(missing_ok=True)
        except OSError:
            return

    def listar_diretorios(self, caminho: Path) -> tuple[Path, ...]:
        if not caminho.is_dir():
            return ()
        try:
            return tuple(sorted(item for item in caminho.iterdir() if item.is_dir()))
        except OSError:
            return ()

    def hash_sha256(self, caminho: Path) -> str:
        if not caminho.is_file():
            return ""
        digest = hashlib.sha256()
        try:
            with caminho.open("rb") as arquivo:
                for bloco in iter(lambda: arquivo.read(1024 * 1024), b""):
                    digest.update(bloco)
        except OSError:
            return ""
        return digest.hexdigest()

    def copiar(self, origem: Path, destino: Path) -> None:
        shutil.copyfile(origem, destino)

    def mover(self, origem: Path, destino: Path) -> None:
        os.replace(origem, destino)
