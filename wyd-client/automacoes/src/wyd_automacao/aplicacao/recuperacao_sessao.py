"""Recuperacao de sessao interrompida sem ficha (`Invoke-WydRecuperacaoSessao`/`Pendente`)."""

from __future__ import annotations

import re
from collections.abc import Mapping
from contextlib import suppress
from dataclasses import dataclass, field
from pathlib import Path

from wyd_automacao.aplicacao.restauracao import RestauradorCliente
from wyd_automacao.dominio.estado import EstadoCli, interpretar_estado_cli
from wyd_automacao.dominio.originais import HASHES_ORIGINAIS, EstadoOriginais
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.captura import Captura
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.relogio import Relogio

PROCESSOS_AUTOMACAO = ("WYD", "WYDLauncher", "wyd-capture-endpoint", "wyd-captura", "wyd-peer-a1")
PROCESSOS_RESTANTES = ("WYD", "WYDLauncher", "wyd-capture-endpoint", "wyd-peer-a1")
PROCESSOS_ATIVOS = ("wyd-capture-endpoint", "WYD", "WYDLauncher")
NOME_CLI = "wyd-captura.exe"
TEMPO_PARADA_CAPTURA = 10.0
ESPERA_LIMPEZA = 0.3


@dataclass(frozen=True, slots=True)
class ResultadoRecuperacaoSessao:
    """Resultado de `Invoke-WydRecuperacaoSessao` para uma sessao."""

    session_id: str
    motivo: str
    ok: bool
    wyd_original: bool
    serverlist_original: bool
    sn_original: bool
    processos_limpos: bool
    sessao_final: str
    client_dir: str


@dataclass(frozen=True, slots=True)
class ResultadoRecuperacaoPendente:
    """Sessoes recuperadas e estado final do cliente (`Invoke-WydRecuperacaoPendente`)."""

    recuperadas: tuple[ResultadoRecuperacaoSessao, ...]
    estado: EstadoOriginais

    @property
    def ok(self) -> bool:
        return self.estado.ok and all(item.ok for item in self.recuperadas)


@dataclass(frozen=True, slots=True)
class RecuperadorSessao:
    """Recupera sessoes sem ficha, restaura originais e move a sessao incompleta."""

    arquivos: Arquivos
    processos: Processos
    relogio: Relogio
    captura: Captura | None
    originais_dir: Path
    hashes_originais: Mapping[str, str] = field(default_factory=lambda: HASHES_ORIGINAIS)

    def _registrar(self, logs_dir: Path | None, session_id: str, mensagem: str) -> None:
        if logs_dir is None:
            return
        linha = f"{self.relogio.agora_utc()[:19]} {mensagem}\n"
        with suppress(OSError):
            self.arquivos.anexar_texto(logs_dir / f"{session_id}.recuperacao.log", linha)

    def _ler_estado(self, session_dir: Path) -> EstadoCli | None:
        caminho = session_dir / "cli-state.json"
        if not self.arquivos.eh_arquivo(caminho):
            return None
        try:
            return interpretar_estado_cli(self.arquivos.ler_texto(caminho))
        except OSError, ValueError:
            return None

    def _tem_conteudo(self, session_dir: Path, estado: EstadoCli | None) -> bool:
        return (
            estado is not None
            or self.arquivos.eh_arquivo(session_dir / "originais" / "sha256.txt")
            or self.arquivos.eh_arquivo(session_dir / "capture.wydcap")
        )

    def _encerrar_processos(
        self,
        estado: EstadoCli | None,
        *,
        session_id: str,
        session_dir: Path,
        capture_root: Path,
        bin_dir: Path,
    ) -> None:
        cli = bin_dir / NOME_CLI
        if self.captura is not None and self.arquivos.eh_arquivo(cli) and estado is not None:
            with suppress(Exception):
                self.captura.parar(
                    cli,
                    capture_root,
                    session_id,
                    TEMPO_PARADA_CAPTURA,
                )
        for nome in PROCESSOS_AUTOMACAO:
            self.processos.encerrar_por_nome(nome)
        if estado is not None and estado.peer_pid > 0 and self.processos.vivo(estado.peer_pid):
            self.processos.encerrar(estado.peer_pid)
        if self.arquivos.existe(session_dir):
            self.relogio.dormir(ESPERA_LIMPEZA)

    def _mover_incompleta(
        self,
        session_dir: Path,
        session_id: str,
        capture_root: Path,
        incompletas_root: Path | None,
    ) -> str:
        raiz = incompletas_root or (capture_root.parent / "sessoes-incompletas")
        destino = raiz / session_id
        try:
            self.arquivos.garantir_diretorio(raiz)
            if self.arquivos.existe(destino):
                sufixo = re.sub(r"[^0-9]", "", self.relogio.agora_utc())[:14]
                destino = raiz / f"{session_id}-{sufixo}"
            self.arquivos.mover(session_dir, destino)
        except OSError as exc:
            return f"falha_mover: {exc}"
        return f"movida={destino}"

    def recuperar(
        self,
        session_id: str,
        *,
        capture_root: Path,
        client_dir: Path,
        bin_dir: Path,
        motivo: str = "recuperacao",
        logs_dir: Path | None = None,
        incompletas_root: Path | None = None,
    ) -> ResultadoRecuperacaoSessao:
        """Executa a recuperacao de uma sessao e devolve o resultado tipado."""
        session_dir = capture_root / session_id
        estado = self._ler_estado(session_dir)
        efetivo_client = (
            Path(estado.client_dir) if estado is not None and estado.client_dir else client_dir
        )
        tem_sessao = self.arquivos.existe(session_dir)
        tem_ficha = self.arquivos.eh_arquivo(session_dir / "ficha.md")
        self._registrar(logs_dir, session_id, f"inicio motivo={motivo} ficha={tem_ficha}")
        if not tem_ficha:
            self._encerrar_processos(
                estado,
                session_id=session_id,
                session_dir=session_dir,
                capture_root=capture_root,
                bin_dir=bin_dir,
            )
        restaurador = RestauradorCliente(
            self.arquivos,
            self.originais_dir,
            self.relogio,
            self.hashes_originais,
        )
        restaurado = restaurador.restaurar(
            efetivo_client,
            session_dir=session_dir if tem_sessao else None,
            capture_root=capture_root,
        )
        sessao_final = "inexistente"
        if tem_sessao:
            if self.arquivos.eh_arquivo(session_dir / "ficha.md"):
                sessao_final = "fechada"
            elif self._tem_conteudo(session_dir, estado):
                sessao_final = self._mover_incompleta(
                    session_dir, session_id, capture_root, incompletas_root
                )
            else:
                sessao_final = "sem_estado"
        processos_limpos = not any(
            self.processos.pids_por_nome(nome) for nome in PROCESSOS_RESTANTES
        )
        resultado = ResultadoRecuperacaoSessao(
            session_id=session_id,
            motivo=motivo,
            ok=restaurado.ok and processos_limpos,
            wyd_original=restaurado.wyd_original,
            serverlist_original=restaurado.serverlist_original,
            sn_original=restaurado.sn_original,
            processos_limpos=processos_limpos,
            sessao_final=sessao_final,
            client_dir=str(efetivo_client),
        )
        self._registrar(
            logs_dir,
            session_id,
            f"fim ok={resultado.ok} wyd={resultado.wyd_original}"
            f" serverlist={resultado.serverlist_original} sn={resultado.sn_original}"
            f" processos={resultado.processos_limpos} sessao={resultado.sessao_final}",
        )
        return resultado

    def recuperar_pendentes(
        self,
        *,
        capture_root: Path,
        client_dir: Path,
        bin_dir: Path,
        logs_dir: Path | None = None,
        incompletas_root: Path | None = None,
    ) -> ResultadoRecuperacaoPendente:
        """Recupera sessoes sem ficha sem ECAP vivo e garante os originais do cliente."""
        recuperadas: list[ResultadoRecuperacaoSessao] = []
        ecap_ativo = bool(self.processos.pids_por_nome("wyd-capture-endpoint"))
        for diretorio in self.arquivos.listar_diretorios(capture_root):
            if self.arquivos.eh_arquivo(diretorio / "ficha.md"):
                continue
            estado = self._ler_estado(diretorio)
            if not self._tem_conteudo(diretorio, estado):
                continue
            ativo = bool(
                ecap_ativo
                and estado is not None
                and estado.pid > 0
                and self.processos.vivo(estado.pid)
            )
            if ativo:
                continue
            recuperadas.append(
                self.recuperar(
                    diretorio.name,
                    capture_root=capture_root,
                    client_dir=client_dir,
                    bin_dir=bin_dir,
                    motivo="inicio",
                    logs_dir=logs_dir,
                    incompletas_root=incompletas_root,
                )
            )
        restaurador = RestauradorCliente(
            self.arquivos,
            self.originais_dir,
            self.relogio,
            self.hashes_originais,
        )
        processos_ativos = any(self.processos.pids_por_nome(nome) for nome in PROCESSOS_ATIVOS)
        if processos_ativos:
            estado_final = restaurador.estado(client_dir)
        else:
            estado_final = restaurador.restaurar(client_dir, capture_root=capture_root)
        return ResultadoRecuperacaoPendente(tuple(recuperadas), estado_final)
