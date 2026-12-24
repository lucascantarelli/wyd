"""Caso de uso de recuperacao de `*-ativa.json` (`Invoke-WydRecuperacaoEstado`)."""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass, field
from pathlib import Path

from wyd_automacao.aplicacao.restauracao import RestauradorCliente
from wyd_automacao.dominio.estado import EstadoExecucao, interpretar_estado_cli
from wyd_automacao.dominio.originais import HASHES_ORIGINAIS
from wyd_automacao.dominio.recuperacao import ResultadoRecuperacaoEstado, ResultadoSessao
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.captura import Captura
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.relay import ControleRelay
from wyd_automacao.portas.relogio import Relogio

PROCESSOS_ANTES = ("WYD", "WYDLauncher")
PROCESSOS_FINAIS = ("wyd-capture-endpoint", "WYD", "WYDLauncher", "wyd-captura")
NOME_ECAP = "wyd-capture-endpoint"
NOME_CLI_CAPTURA = "wyd-captura.exe"
ESPERA_INICIAL = 0.5
ESPERA_FINAL = 0.3
TEMPO_STOP_ECAP = 4.0
TEMPO_STOP_FINAL = 10.0


@dataclass(frozen=True, slots=True)
class Recuperador:
    """Encerra ECAP/cliente, restaura originais e para o relay do estado ativo."""

    arquivos: Arquivos
    processos: Processos
    relogio: Relogio
    captura: Captura
    originais_dir: Path
    relay: ControleRelay
    hashes_originais: Mapping[str, str] = field(default_factory=lambda: HASHES_ORIGINAIS)

    def _restaurador(self) -> RestauradorCliente:
        return RestauradorCliente(
            self.arquivos,
            self.originais_dir,
            self.relogio,
            self.hashes_originais,
        )

    def _encerrar_ecap(
        self,
        session_dir: Path,
        capture_root: Path,
        bin_dir: Path,
        sessao: str,
    ) -> None:
        caminho = session_dir / "cli-state.json"
        pid = 0
        if self.arquivos.eh_arquivo(caminho):
            try:
                estado_cli = interpretar_estado_cli(self.arquivos.ler_texto(caminho))
                pid = estado_cli.pid
            except OSError, ValueError:
                pid = 0
        if pid <= 0 or not self.processos.vivo(pid):
            return
        if (self.processos.nome(pid) or "").lower() != NOME_ECAP:
            return
        cli = bin_dir / NOME_CLI_CAPTURA
        if self.arquivos.eh_arquivo(cli):
            self.captura.parar(cli, capture_root, sessao, TEMPO_STOP_ECAP)
        if self.processos.vivo(pid) and (self.processos.nome(pid) or "").lower() == NOME_ECAP:
            self.processos.encerrar(pid)

    def executar(
        self,
        estado: EstadoExecucao,
        *,
        bin_dir_padrao: Path,
        relay_pidfile: Path,
        parar_relay_em: bool = False,
    ) -> ResultadoRecuperacaoEstado:
        """Executa a recuperacao na mesma ordem de `Invoke-WydRecuperacaoEstado`."""
        capture_root = Path(estado.capture_root)
        bin_dir = Path(estado.bin_dir) if estado.bin_dir else bin_dir_padrao
        cli = bin_dir / NOME_CLI_CAPTURA
        restaurador = self._restaurador()

        for nome in PROCESSOS_ANTES:
            self.processos.encerrar_por_nome(nome)
        self.relogio.dormir(ESPERA_INICIAL)

        resultados: list[ResultadoSessao] = []
        tudo_ok = True
        for sessao in estado.sessoes():
            ok_sessao = True
            session_dir: Path | None = None
            if sessao.sessao:
                candidato = capture_root / sessao.sessao
                if self.arquivos.existe(candidato):
                    session_dir = candidato
            if sessao.sessao and session_dir is not None:
                self._encerrar_ecap(session_dir, capture_root, bin_dir, sessao.sessao)
                if self.arquivos.eh_arquivo(cli):
                    self.captura.parar(cli, capture_root, sessao.sessao, TEMPO_STOP_FINAL)
                if sessao.cliente_dir:
                    restaurado = restaurador.restaurar(
                        Path(sessao.cliente_dir),
                        session_dir=session_dir,
                        capture_root=capture_root,
                    )
                    if not restaurado.ok:
                        ok_sessao = False
            elif sessao.cliente_dir:
                restaurado = restaurador.restaurar(
                    Path(sessao.cliente_dir),
                    session_dir=None,
                    capture_root=capture_root,
                )
                if not restaurado.ok:
                    ok_sessao = False

            if sessao.cliente_dir:
                arquivos_ok = restaurador.estado(Path(sessao.cliente_dir)).ok
            else:
                arquivos_ok = False
            if not arquivos_ok:
                ok_sessao = False
            if not ok_sessao:
                tudo_ok = False
            resultados.append(ResultadoSessao(sessao.nome, sessao.sessao, ok_sessao, arquivos_ok))

        for nome in PROCESSOS_FINAIS:
            self.processos.encerrar_por_nome(nome)
        self.relogio.dormir(ESPERA_FINAL)

        relay_parado = False
        if parar_relay_em:
            relay_parado = self.relay.parar(relay_pidfile)
            if not relay_parado:
                tudo_ok = False

        restantes = sum(len(self.processos.pids_por_nome(nome)) for nome in PROCESSOS_FINAIS)
        if restantes > 0:
            tudo_ok = False
        return ResultadoRecuperacaoEstado(
            resultados=tuple(resultados),
            ok=tudo_ok,
            processos_restantes=restantes,
            relay_parado=relay_parado,
        )
