"""Restauracao dos arquivos originais do cliente 7662 com conferencia de hash."""

from __future__ import annotations

from collections.abc import Mapping, Sequence
from dataclasses import dataclass, field
from pathlib import Path

from wyd_automacao.dominio.originais import (
    HASHES_ORIGINAIS,
    NOMES_ORIGINAIS,
    EstadoOriginais,
    estado_originais,
)
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.relogio import Relogio

TENTATIVAS_RESTAURACAO = 10
ESPERA_RESTAURACAO = 0.25


@dataclass(frozen=True, slots=True)
class RestauradorCliente:
    """Repoe WYD.exe, serverlist.bin e sn.bin como `Restore-WydEstadoCliente`."""

    arquivos: Arquivos
    originais_dir: Path
    relogio: Relogio
    hashes_originais: Mapping[str, str] = field(default_factory=lambda: HASHES_ORIGINAIS)

    def _hash_de(self, caminho: Path) -> str:
        return self.arquivos.hash_sha256(caminho)

    def estado(self, client_dir: Path) -> EstadoOriginais:
        """Confere os tres hashes atuais do diretorio do cliente."""
        hashes = {nome: self._hash_de(client_dir / nome) for nome in NOMES_ORIGINAIS}
        return estado_originais(hashes, self.hashes_originais)

    def restaurar_arquivo(
        self,
        client_dir: Path,
        nome: str,
        fontes_extras: Sequence[Path] = (),
    ) -> bool:
        """Repoe um arquivo original tentando as fontes na ordem do legado."""
        esperado = self.hashes_originais[nome]
        destino = client_dir / nome
        if self._hash_de(destino) == esperado:
            return True
        fontes: list[Path] = []
        if nome == "WYD.exe":
            fontes.append(client_dir / "WYD.exe.original-wydlauncher")
        fontes.append(self.originais_dir / nome)
        fontes.extend(fontes_extras)
        for fonte in fontes:
            if not self.arquivos.eh_arquivo(fonte):
                continue
            if self._hash_de(fonte) != esperado:
                continue
            for tentativa in range(TENTATIVAS_RESTAURACAO):
                temporario = destino.with_name(destino.name + ".recuperacao.tmp")
                try:
                    self.arquivos.copiar(fonte, temporario)
                    self.arquivos.mover(temporario, destino)
                except OSError:
                    self.arquivos.remover(temporario)
                if self._hash_de(destino) == esperado:
                    return True
                if tentativa + 1 < TENTATIVAS_RESTAURACAO:
                    self.relogio.dormir(ESPERA_RESTAURACAO)
        return False

    def restaurar(
        self,
        client_dir: Path,
        *,
        session_dir: Path | None = None,
        capture_root: Path | None = None,
    ) -> EstadoOriginais:
        """Restaura os tres arquivos e devolve os flags de cada um."""
        fontes_sl: list[Path] = []
        fontes_sn: list[Path] = []
        if session_dir is not None:
            fontes_sl.append(session_dir / "originais" / "serverlist.bin")
            fontes_sn.append(session_dir / "originais" / "sn.bin")
        if capture_root is not None and self.arquivos.eh_diretorio(capture_root):
            for diretorio in self.arquivos.listar_diretorios(capture_root):
                fontes_sl.append(diretorio / "originais" / "serverlist.bin")
                fontes_sn.append(diretorio / "originais" / "sn.bin")
        wyd_ok = self.restaurar_arquivo(client_dir, "WYD.exe")
        serverlist_ok = self.restaurar_arquivo(client_dir, "serverlist.bin", fontes_sl)
        sn_ok = self.restaurar_arquivo(client_dir, "sn.bin", fontes_sn)
        if wyd_ok:
            backup_launcher = client_dir / "WYD.exe.original-wydlauncher"
            if self._hash_de(backup_launcher) == self.hashes_originais["WYD.exe"]:
                self.arquivos.remover(backup_launcher)
        return EstadoOriginais(
            ok=wyd_ok and serverlist_ok and sn_ok,
            wyd_original=wyd_ok,
            serverlist_original=serverlist_ok,
            sn_original=sn_ok,
            cliente_hash=self._hash_de(client_dir / "WYD.exe"),
        )
