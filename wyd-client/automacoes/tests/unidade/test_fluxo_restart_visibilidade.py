"""Testes com dubles do pre-voo e do encerramento dos fluxos de Restart e visibilidade."""

from __future__ import annotations

import json
from dataclasses import replace
from pathlib import Path

import pytest
from apoio_f5 import EntradaFalsa, JanelaFalsa, RelogioFalso, TelaFalsa
from apoio_f6 import (
    CapturaFalsa,
    CredenciaisFalsas,
    OcrFalso,
    ProcessosComEncerrar,
    cenario_captura,
    preparar_cliente,
)

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.aplicacao.fluxo_restart import (
    ARQUIVOS_CLIENTE,
    PONTO_BASE_NOATUM,
    POSICAO_SALVA_NOATUM,
    PROCESSOS_VERIFICADOS,
    DependenciasRestart,
    ResultadoFluxoRestart,
    _confere_posicao_salva,
    executar_fluxo_restart,
)
from wyd_automacao.aplicacao.fluxo_visibilidade import (
    DependenciasVisibilidade,
    ResultadoFluxoVisibilidade,
    executar_fluxo_visibilidade,
)
from wyd_automacao.dominio.login import Credenciais
from wyd_automacao.portas.controle_relay_fluxo import ResultadoControleRelay
from wyd_automacao.portas.log_servidor import LogServidor


class LogFluxo:
    """Log de canal/relay em memoria, com controle de existencia do arquivo."""

    def __init__(self, *, existe: bool = True, linhas: tuple[str, ...] = ()) -> None:
        self._existe = existe
        self._linhas = list(linhas)

    def existe(self) -> bool:
        return self._existe

    def linhas(self) -> tuple[str, ...]:
        return tuple(self._linhas)

    def adicionar(self, *linhas: str) -> None:
        self._linhas.extend(linhas)


class RedeFalsa:
    """Respostas enfileiradas para TCP; HTTP devolve o valor configurado."""

    def __init__(self, *, tcp: list[bool] | None = None, http: bool = True) -> None:
        self._tcp = list(tcp or [])
        self._http = http
        self.tcp_chamadas: list[tuple[str, int, int]] = []
        self.http_chamadas: list[str] = []

    def tcp_conecta(self, host: str, porta: int, timeout_ms: int = 700) -> bool:
        self.tcp_chamadas.append((host, porta, timeout_ms))
        return self._tcp.pop(0) if self._tcp else False

    def http_pronto(self, url: str, timeout_s: float = 3.0) -> bool:
        _ = timeout_s
        self.http_chamadas.append(url)
        return self._http


class ControleRelayFalso:
    def __init__(self, *, ok: bool = True, conexao: bool = False, erro: str = "") -> None:
        self.ok = ok
        self.conexao = conexao
        self.erro = erro
        self.status_chamadas = 0
        self.kills: list[tuple[int, int]] = []

    def status(self) -> ResultadoControleRelay:
        self.status_chamadas += 1
        return ResultadoControleRelay(ok=self.ok, connection=self.conexao, erro=self.erro)

    def kill(self, client_id: int, dano: int = 999999) -> ResultadoControleRelay:
        self.kills.append((client_id, dano))
        return ResultadoControleRelay(ok=self.ok, conteudo="ok", erro=self.erro)


class CapturaQueFalhaNoParar(CapturaFalsa):
    def parar(
        self,
        executavel: Path,
        capture_root: Path,
        sessao: str,
        timeout_segundos: float,
    ) -> int:
        _ = (executavel, capture_root, sessao, timeout_segundos)
        raise RuntimeError("parada da captura falhou")


def _cenario_restart(tmp_path: Path) -> tuple[Path, DependenciasRestart]:
    c = cenario_captura(tmp_path)
    deps = DependenciasRestart(
        client_dir_a=c.client_dir,
        capture_root=c.capture_root,
        bin_dir=c.bin_dir,
        logs_dir=c.logs_dir,
        originais_dir=c.originais_dir,
        evidencias_dir=tmp_path / "ev",
        session_id_base="sessao",
        peer_relay="127.0.0.1:18290",
        peer_real="127.0.0.1:18282",
        ctl_url="http://127.0.0.1:18291",
        health_url="http://127.0.0.1:17102/ready",
        log_canal=str(tmp_path / "canal.log"),
        log_relay=str(tmp_path / "relay.log"),
        salvar_evidencias=True,
        hashes_originais=c.hashes,
    )
    return c.raiz, deps


def _executar_restart(
    deps: DependenciasRestart,
    *,
    rede: RedeFalsa | None = None,
    controle_relay: ControleRelayFalso | None = None,
    log_canal: LogServidor | None = None,
    log_relay: LogServidor | None = None,
    processos: ProcessosComEncerrar | None = None,
    captura: CapturaFalsa | None = None,
) -> ResultadoFluxoRestart:
    return executar_fluxo_restart(
        deps=deps,
        captura=captura or CapturaFalsa(),
        credenciais=CredenciaisFalsas(),  # type: ignore[arg-type]
        log_canal=log_canal or LogFluxo(),
        log_relay=log_relay or LogFluxo(),
        processos=processos or ProcessosComEncerrar(),
        janela=JanelaFalsa(),
        entrada=EntradaFalsa(),
        tela=TelaFalsa(),
        ocr=OcrFalso(),
        arquivos=ArquivosSistema(),
        relogio=RelogioFalso(),
        rede=rede or RedeFalsa(tcp=[True, True]),
        controle_relay=controle_relay or ControleRelayFalso(),
    )


def _cenario_visibilidade(
    tmp_path: Path,
) -> tuple[Path, DependenciasVisibilidade, Path]:
    c = cenario_captura(tmp_path)
    client_dir_b = tmp_path / "client-b"
    preparar_cliente(client_dir_b)
    deps = DependenciasVisibilidade(
        client_dir_a=c.client_dir,
        client_dir_b=client_dir_b,
        capture_root=c.capture_root,
        bin_dir=c.bin_dir,
        logs_dir=c.logs_dir,
        originais_dir=c.originais_dir,
        evidencias_dir=tmp_path / "ev",
        session_id_base="sessao",
        peer="127.0.0.1:18282",
        health_url="http://127.0.0.1:17102/ready",
        log_canal=str(tmp_path / "canal.log"),
        salvar_evidencias=True,
        hashes_originais=c.hashes,
    )
    return c.raiz, deps, client_dir_b


def _executar_visibilidade(
    deps: DependenciasVisibilidade,
    *,
    rede: RedeFalsa | None = None,
    log_canal: LogServidor | None = None,
    processos: ProcessosComEncerrar | None = None,
    captura: CapturaFalsa | None = None,
) -> ResultadoFluxoVisibilidade:
    return executar_fluxo_visibilidade(
        deps=deps,
        captura=captura or CapturaFalsa(),
        credenciais=CredenciaisFalsas(),  # type: ignore[arg-type]
        credenciais_b=Credenciais("conta-b", "segredo-b", "123678"),
        log_canal=log_canal or LogFluxo(),
        processos=processos or ProcessosComEncerrar(),
        janela=JanelaFalsa(),
        entrada=EntradaFalsa(),
        tela=TelaFalsa(),
        arquivos=ArquivosSistema(),
        relogio=RelogioFalso(),
        rede=rede or RedeFalsa(tcp=[True]),
    )


def _assert_falha_por_erro(
    resultado: ResultadoFluxoRestart | ResultadoFluxoVisibilidade,
    trecho: str,
) -> dict[str, object]:
    resumo = json.loads(resultado.resumo_json.read_text(encoding="utf-8"))
    assert resultado.ok is False
    assert resultado.codigo_saida == 1
    assert resumo["ok"] is False
    assert trecho in str(resumo["erro"])
    assert any(
        item.id == "ERRO" and item.status == "FALHA" for item in resultado.coletor.resultados
    )
    assert resultado.relatorio.is_file()
    return dict(resumo)


def _ids_por_status(
    resultado: ResultadoFluxoRestart | ResultadoFluxoVisibilidade,
) -> dict[str, str]:
    return {item.id: item.status for item in resultado.coletor.resultados}


# --- fluxo_restart: pre-voo -------------------------------------------------


def test_restart_pre_voo_recusa_estado_anterior(tmp_path: Path) -> None:
    raiz, deps = _cenario_restart(tmp_path)
    estado = deps.logs_dir / "restart-ativa.json"
    estado.write_text('{"status": "ativa"}\n', encoding="utf-8")
    resultado = _executar_restart(deps)
    _assert_falha_por_erro(resultado, "estado de execucao anterior presente")
    assert estado.exists()
    assert "ENC-01" not in _ids_por_status(resultado)
    assert raiz.exists()


@pytest.mark.parametrize("nome", PROCESSOS_VERIFICADOS)
def test_restart_pre_voo_recusa_processo_ativo(tmp_path: Path, nome: str) -> None:
    _, deps = _cenario_restart(tmp_path)
    processos = ProcessosComEncerrar()
    processos.por_nome[nome] = [555]
    resultado = _executar_restart(deps, processos=processos)
    _assert_falha_por_erro(resultado, f"processo ja ativo antes da sessao: {nome}")


def test_restart_espera_retorno_em_cidade_de_nascimento(tmp_path: Path) -> None:
    _, deps = _cenario_restart(tmp_path)
    assert deps.last_city_esperada == 0
    assert (deps.spawn_x, deps.spawn_y) == (2096, 2096)
    assert (deps.posicao_salva_x, deps.posicao_salva_y) == POSICAO_SALVA_NOATUM
    assert (deps.posicao_salva_x, deps.posicao_salva_y) != PONTO_BASE_NOATUM


def test_restart_confere_somente_posicao_salva_diferente_do_ponto_base(
    tmp_path: Path,
) -> None:
    _, deps = _cenario_restart(tmp_path)
    assert _confere_posicao_salva(deps.posicao_salva_x, deps.posicao_salva_y, deps)
    assert not _confere_posicao_salva(*PONTO_BASE_NOATUM, deps)
    assert not _confere_posicao_salva(deps.posicao_salva_x + 1, deps.posicao_salva_y, deps)


def test_restart_pre_voo_recusa_posicao_salva_no_ponto_base(tmp_path: Path) -> None:
    _, deps = _cenario_restart(tmp_path)
    deps_base = replace(
        deps, posicao_salva_x=PONTO_BASE_NOATUM[0], posicao_salva_y=PONTO_BASE_NOATUM[1]
    )
    resultado = _executar_restart(deps_base)
    _assert_falha_por_erro(
        resultado, "posicao salva deve diferir do ponto-base de Noatum 1050,1706"
    )


def test_restart_pre_voo_recusa_posicao_salva_fora_de_noatum(tmp_path: Path) -> None:
    _, deps = _cenario_restart(tmp_path)
    deps_fora = replace(deps, posicao_salva_x=2104, posicao_salva_y=2080)
    resultado = _executar_restart(deps_fora)
    _assert_falha_por_erro(resultado, "posicao salva (2104,2080) fora de Noatum")


def test_restart_pre_voo_exige_arquivos_do_cliente(tmp_path: Path) -> None:
    _, deps = _cenario_restart(tmp_path)
    alvo = ARQUIVOS_CLIENTE[-1]
    (deps.client_dir_a / alvo).unlink()
    resultado = _executar_restart(deps)
    _assert_falha_por_erro(resultado, f"arquivo ausente em {deps.client_dir_a}: {alvo}")


def test_restart_pre_voo_exige_originais_intactos(tmp_path: Path) -> None:
    _, deps = _cenario_restart(tmp_path)
    (deps.client_dir_a / "WYD.exe").write_bytes(b"alterado")
    resultado = _executar_restart(deps)
    _assert_falha_por_erro(
        resultado, f"arquivos originais do cliente nao conferem em {deps.client_dir_a}"
    )


def test_restart_pre_voo_valida_peer_relay(tmp_path: Path) -> None:
    _, deps = _cenario_restart(tmp_path)
    deps_invalido = replace(deps, peer_relay="localhost:18290")
    resultado = _executar_restart(deps_invalido)
    _assert_falha_por_erro(resultado, "PeerRelay deve ser host IPv4 de loopback e porta")

    resultado = _executar_restart(deps, rede=RedeFalsa(tcp=[False]))
    _assert_falha_por_erro(resultado, f"relay nao escuta em {deps.peer_relay}")


def test_restart_pre_voo_valida_peer_real_e_health(tmp_path: Path) -> None:
    _, deps = _cenario_restart(tmp_path)
    deps_invalido = replace(deps, peer_real="127.0.0.1:abc")
    resultado = _executar_restart(deps_invalido, rede=RedeFalsa(tcp=[True]))
    _assert_falha_por_erro(resultado, "PeerReal deve ser host IPv4 de loopback e porta")

    resultado = _executar_restart(deps, rede=RedeFalsa(tcp=[True, False]))
    _assert_falha_por_erro(resultado, f"canal real nao escuta em {deps.peer_real}")

    resultado = _executar_restart(deps, rede=RedeFalsa(tcp=[True, True], http=False))
    _assert_falha_por_erro(resultado, f"canal real nao respondeu pronto em {deps.health_url}")


def test_restart_pre_voo_exige_controle_e_logs(tmp_path: Path) -> None:
    _, deps = _cenario_restart(tmp_path)
    controle = ControleRelayFalso(ok=False, erro="http 500")
    resultado = _executar_restart(deps, controle_relay=controle)
    _assert_falha_por_erro(
        resultado, f"controle do relay nao respondeu em {deps.ctl_url}/status: http 500"
    )
    assert controle.status_chamadas == 1

    resultado = _executar_restart(deps, log_canal=LogFluxo(existe=False))
    _assert_falha_por_erro(resultado, f"log do canal ausente: {deps.log_canal}")

    resultado = _executar_restart(deps, log_relay=LogFluxo(existe=False))
    _assert_falha_por_erro(resultado, f"log do relay ausente: {deps.log_relay}")


@pytest.mark.parametrize(
    ("tcp", "porta"),
    [
        ([True, True, True], 8281),
        ([True, True, False, True], 80),
    ],
)
def test_restart_pre_voo_recusa_porta_ocupada(tmp_path: Path, tcp: list[bool], porta: int) -> None:
    _, deps = _cenario_restart(tmp_path)
    resultado = _executar_restart(deps, rede=RedeFalsa(tcp=tcp))
    _assert_falha_por_erro(resultado, f"porta ocupada antes de iniciar: 127.0.0.1:{porta}")


# --- fluxo_restart: encerramento -------------------------------------------


def test_restart_remove_estado_quando_falha_antes_da_sessao(tmp_path: Path) -> None:
    _, deps = _cenario_restart(tmp_path)
    bin_vazio = tmp_path / "bin-vazio"
    bin_vazio.mkdir()
    deps_sem_bin = replace(deps, bin_dir=bin_vazio)
    resultado = _executar_restart(deps_sem_bin)
    resumo = _assert_falha_por_erro(resultado, "CLI ausente")
    status = _ids_por_status(resultado)
    assert status["PRE-01"] == "PASS"
    assert status["ENC-01"] == "PASS"
    assert not (deps.logs_dir / "restart-ativa.json").exists()
    assert resumo["sessao_a"] == "sessao-a"


def test_restart_encerra_sessao_quando_launcher_nao_abre(tmp_path: Path) -> None:
    _, deps = _cenario_restart(tmp_path)
    captura = CapturaFalsa()
    processos = ProcessosComEncerrar()
    resultado = _executar_restart(deps, processos=processos, captura=captura)
    _assert_falha_por_erro(resultado, "processo nao apareceu: WYDLauncher")
    status = _ids_por_status(resultado)
    assert status["PRE-01"] == "PASS"
    assert status["CAP-01"] == "FALHA"
    assert status["ENC-01"] == "FALHA"
    assert captura.paradas == [("sessao-a", 10.0)]
    assert captura.finalizados == ["sessao-a"]
    assert (deps.logs_dir / "restart-ativa.json").exists()


def test_restart_trata_erro_na_parada_da_sessao(tmp_path: Path) -> None:
    _, deps = _cenario_restart(tmp_path)
    captura = CapturaQueFalhaNoParar()
    resultado = _executar_restart(deps, captura=captura)
    resumo = _assert_falha_por_erro(resultado, "processo nao apareceu: WYDLauncher")
    status = _ids_por_status(resultado)
    assert status["CAP-01"] == "FALHA"
    assert resumo["erro"] == "processo nao apareceu: WYDLauncher"
    assert (deps.logs_dir / "restart-ativa.json").exists()


# --- fluxo_visibilidade: pre-voo -------------------------------------------


def test_visibilidade_pre_voo_recusa_estado_anterior(tmp_path: Path) -> None:
    _, deps, _ = _cenario_visibilidade(tmp_path)
    estado = deps.logs_dir / "visibilidade-ativa.json"
    estado.write_text('{"status": "ativa"}\n', encoding="utf-8")
    resultado = _executar_visibilidade(deps)
    _assert_falha_por_erro(resultado, "estado de execucao anterior presente")
    assert estado.exists()
    assert "ENC-01" not in _ids_por_status(resultado)


@pytest.mark.parametrize("nome", PROCESSOS_VERIFICADOS)
def test_visibilidade_pre_voo_recusa_processo_ativo(tmp_path: Path, nome: str) -> None:
    _, deps, _ = _cenario_visibilidade(tmp_path)
    processos = ProcessosComEncerrar()
    processos.por_nome[nome] = [555]
    resultado = _executar_visibilidade(deps, processos=processos)
    _assert_falha_por_erro(resultado, f"processo ja ativo antes da sessao: {nome}")


@pytest.mark.parametrize("lado", ["a", "b"])
def test_visibilidade_pre_voo_exige_arquivos_dos_clientes(tmp_path: Path, lado: str) -> None:
    _, deps, client_dir_b = _cenario_visibilidade(tmp_path)
    diretorio = deps.client_dir_a if lado == "a" else client_dir_b
    alvo = ARQUIVOS_CLIENTE[-1]
    (diretorio / alvo).unlink()
    resultado = _executar_visibilidade(deps)
    _assert_falha_por_erro(resultado, f"arquivo ausente em {diretorio}: {alvo}")


@pytest.mark.parametrize("lado", ["a", "b"])
def test_visibilidade_pre_voo_exige_originais_intactos(tmp_path: Path, lado: str) -> None:
    _, deps, client_dir_b = _cenario_visibilidade(tmp_path)
    diretorio = deps.client_dir_a if lado == "a" else client_dir_b
    (diretorio / "WYD.exe").write_bytes(b"alterado")
    resultado = _executar_visibilidade(deps)
    _assert_falha_por_erro(resultado, f"arquivos originais do cliente nao conferem em {diretorio}")


def test_visibilidade_pre_voo_valida_peer(tmp_path: Path) -> None:
    _, deps, _ = _cenario_visibilidade(tmp_path)
    deps_invalido = replace(deps, peer="localhost:18282")
    resultado = _executar_visibilidade(deps_invalido)
    _assert_falha_por_erro(resultado, "Peer deve ser host IPv4 de loopback e porta")

    resultado = _executar_visibilidade(deps, rede=RedeFalsa(tcp=[False]))
    _assert_falha_por_erro(resultado, f"canal real nao escuta em {deps.peer}")

    resultado = _executar_visibilidade(deps, rede=RedeFalsa(tcp=[True], http=False))
    _assert_falha_por_erro(resultado, f"canal real nao respondeu pronto em {deps.health_url}")


@pytest.mark.parametrize(
    ("tcp", "host", "porta"),
    [
        ([True, True], "127.0.0.1", 8281),
        ([True, False, True], "127.0.0.2", 8281),
        ([True, False, False, False, True], "127.0.0.2", 80),
    ],
)
def test_visibilidade_pre_voo_recusa_porta_ocupada(
    tmp_path: Path, tcp: list[bool], host: str, porta: int
) -> None:
    _, deps, _ = _cenario_visibilidade(tmp_path)
    resultado = _executar_visibilidade(deps, rede=RedeFalsa(tcp=tcp))
    _assert_falha_por_erro(resultado, f"porta ocupada antes de iniciar: {host}:{porta}")


def test_visibilidade_pre_voo_exige_log_do_canal(tmp_path: Path) -> None:
    _, deps, _ = _cenario_visibilidade(tmp_path)
    resultado = _executar_visibilidade(deps, log_canal=LogFluxo(existe=False))
    _assert_falha_por_erro(resultado, f"log do canal ausente: {deps.log_canal}")


# --- fluxo_visibilidade: encerramento --------------------------------------


def test_visibilidade_remove_estado_quando_falha_antes_das_sessoes(tmp_path: Path) -> None:
    _, deps, _ = _cenario_visibilidade(tmp_path)
    bin_vazio = tmp_path / "bin-vazio"
    bin_vazio.mkdir()
    deps_sem_bin = replace(deps, bin_dir=bin_vazio)
    resultado = _executar_visibilidade(deps_sem_bin)
    resumo = _assert_falha_por_erro(resultado, "CLI ausente")
    status = _ids_por_status(resultado)
    assert status["PRE-01"] == "PASS"
    assert status["ENC-01"] == "PASS"
    assert not (deps.logs_dir / "visibilidade-ativa.json").exists()
    assert resumo["sessao_a"] == "sessao-a"
    assert resumo["sessao_b"] == "sessao-b"


def test_visibilidade_encerra_sessoes_quando_launcher_nao_abre(tmp_path: Path) -> None:
    _, deps, _ = _cenario_visibilidade(tmp_path)
    captura = CapturaFalsa()
    processos = ProcessosComEncerrar()
    resultado = _executar_visibilidade(deps, processos=processos, captura=captura)
    _assert_falha_por_erro(resultado, "processo nao apareceu: WYDLauncher")
    status = _ids_por_status(resultado)
    assert status["PRE-01"] == "PASS"
    assert status["CAP-01"] == "FALHA"
    assert status["CAP-02"] == "FALHA"
    assert status["ENC-01"] == "PASS"
    assert captura.paradas == [("sessao-a", 10.0), ("sessao-b", 10.0)]
    assert captura.finalizados == ["sessao-a", "sessao-b"]
    assert processos.por_nome == {}
    assert not (deps.logs_dir / "visibilidade-ativa.json").exists()


def test_visibilidade_trata_erro_na_parada_das_sessoes(tmp_path: Path) -> None:
    _, deps, _ = _cenario_visibilidade(tmp_path)
    captura = CapturaQueFalhaNoParar()
    processos = ProcessosComEncerrar()
    resultado = _executar_visibilidade(deps, processos=processos, captura=captura)
    resumo = _assert_falha_por_erro(resultado, "processo nao apareceu: WYDLauncher")
    status = _ids_por_status(resultado)
    assert status["CAP-01"] == "FALHA"
    assert status["CAP-02"] == "FALHA"
    assert status["ENC-01"] == "PASS"
    assert resumo["erro"] == "processo nao apareceu: WYDLauncher"
    assert processos.por_nome == {}
    assert not (deps.logs_dir / "visibilidade-ativa.json").exists()
