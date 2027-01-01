import re
from pathlib import Path

import pytest
from apoio_f5 import JanelaFalsa, RelogioFalso
from apoio_f6 import (
    FICHA_COMPLETA,
    CapturaFalsa,
    CenarioCaptura,
    ProcessosComEncerrar,
    cenario_captura,
)

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.aplicacao.sessao_captura import (
    Encerramento,
    fechar_cliente,
    garantir_backup,
    parar_sessao,
    preparar_sessao,
)
from wyd_automacao.dominio.sessao import SessaoCaptura


def _preparar(
    c: CenarioCaptura,
    *,
    captura: CapturaFalsa | None = None,
    processos: ProcessosComEncerrar | None = None,
    relogio: RelogioFalso | None = None,
) -> tuple[SessaoCaptura, CapturaFalsa, ProcessosComEncerrar, RelogioFalso]:
    captura = captura or CapturaFalsa()
    processos = processos or ProcessosComEncerrar()
    relogio = relogio or RelogioFalso()
    sessao = preparar_sessao(
        captura=captura,
        processos=processos,
        arquivos=ArquivosSistema(),
        relogio=relogio,
        session_id="sessao-1",
        scenario="F-login",
        client_dir=c.client_dir,
        capture_root=c.capture_root,
        bin_dir=c.bin_dir,
        logs_dir=c.logs_dir,
        originais_dir=c.originais_dir,
        hashes_originais=c.hashes,
    )
    return sessao, captura, processos, relogio


def _parar(
    c: CenarioCaptura,
    *,
    captura: CapturaFalsa,
    processos: ProcessosComEncerrar,
    relogio: RelogioFalso,
    sessao: SessaoCaptura,
    janela: JanelaFalsa | None = None,
) -> Encerramento:
    return parar_sessao(
        captura=captura,
        processos=processos,
        janela=janela or JanelaFalsa(),
        arquivos=ArquivosSistema(),
        relogio=relogio,
        sessao=sessao,
        client_dir=c.client_dir,
        bin_dir=c.bin_dir,
        originais_dir=c.originais_dir,
        hashes_originais=c.hashes,
    )


def test_garantir_backup_copia_originais_validos(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path, com_bin=False)
    arquivos = ArquivosSistema()
    backup = c.raiz / "backup"
    assert (
        garantir_backup(
            arquivos=arquivos,
            originais_dir=backup,
            client_dir=c.client_dir,
            hashes_originais=c.hashes,
        )
        is True
    )
    for nome, esperado in c.hashes.items():
        assert arquivos.hash_sha256(backup / nome) == esperado


def test_garantir_backup_falha_sem_fonte_valida(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path, com_bin=False)
    (c.client_dir / "serverlist.bin").unlink()
    assert (
        garantir_backup(
            arquivos=ArquivosSistema(),
            originais_dir=c.raiz / "backup",
            client_dir=c.client_dir,
            hashes_originais=c.hashes,
        )
        is False
    )


def test_garantir_backup_nao_sobrescreve_original_valido(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path, com_bin=False)
    arquivos = ArquivosSistema()
    backup = c.raiz / "backup"
    assert garantir_backup(
        arquivos=arquivos,
        originais_dir=backup,
        client_dir=c.client_dir,
        hashes_originais=c.hashes,
    )
    (c.client_dir / "WYD.exe").write_bytes(b"adulterado")
    assert garantir_backup(
        arquivos=arquivos,
        originais_dir=backup,
        client_dir=c.client_dir,
        hashes_originais=c.hashes,
    )
    assert arquivos.hash_sha256(c.client_dir / "WYD.exe") != c.hashes["WYD.exe"]
    assert arquivos.hash_sha256(backup / "WYD.exe") == c.hashes["WYD.exe"]


def test_preparar_sessao_exige_cli_e_ecap(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    (c.bin_dir / "wyd-captura.exe").unlink()
    with pytest.raises(RuntimeError, match="CLI ausente"):
        _preparar(c)
    c = cenario_captura(tmp_path / "outro")
    (c.bin_dir / "wyd-capture-endpoint.exe").unlink()
    with pytest.raises(RuntimeError, match="ECAP ausente"):
        _preparar(c)


@pytest.mark.parametrize(
    ("nome", "esperado"),
    [
        ("WYD", "WYD.exe ja esta aberto; feche antes"),
        ("WYDLauncher", "WYDLauncher.exe ja esta aberto; feche antes"),
        ("wyd-capture-endpoint", "ECAP anterior ainda ativo; pare a sessao antes"),
    ],
)
def test_preparar_sessao_recusa_processos_ativos(tmp_path: Path, nome: str, esperado: str) -> None:
    c = cenario_captura(tmp_path)
    processos = ProcessosComEncerrar()
    processos.por_nome[nome] = [7]
    with pytest.raises(RuntimeError, match=re.escape(esperado)):
        _preparar(c, processos=processos)


def test_preparar_sessao_recusa_sessao_com_captura(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    sessao_dir = c.capture_root / "sessao-1"
    sessao_dir.mkdir(parents=True)
    (sessao_dir / "capture.wydcap").write_bytes(b"cap")
    with pytest.raises(RuntimeError, match="sessao ja existe com captura"):
        _preparar(c)


def test_preparar_sessao_restaura_cliente_e_inicia_captura(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    (c.client_dir / "WYD.exe").write_bytes(b"adulterado")
    captura = CapturaFalsa()
    sessao, captura, _processos, _relogio = _preparar(c, captura=captura)
    arquivos = ArquivosSistema()
    assert arquivos.hash_sha256(c.client_dir / "WYD.exe") == c.hashes["WYD.exe"]
    assert sessao.session_id == "sessao-1"
    assert sessao.session_dir == str(c.capture_root / "sessao-1")
    assert len(captura.iniciados) == 1
    iniciado = captura.iniciados[0]
    assert iniciado["session_id"] == "sessao-1"
    assert iniciado["scenario"] == "F-login"
    assert iniciado["client_dir"] == c.client_dir
    assert iniciado["capture_root"] == c.capture_root
    assert iniciado["bin_dir"] == c.bin_dir
    assert iniciado["logs_dir"] == c.logs_dir
    assert iniciado["operator"] == "Automacao Dev"


def test_fechar_cliente_fecha_janela_e_encerra_processos(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path, com_bin=False)
    processos = ProcessosComEncerrar()
    processos.por_nome = {"WYD": [7], "WYDLauncher": [8]}
    janela = JanelaFalsa()
    janela.principais = {7: 70, 8: 80}
    relogio = RelogioFalso()
    fechar_cliente(
        processos=processos,
        janela=janela,
        arquivos=ArquivosSistema(),
        relogio=relogio,
        client_dir=c.client_dir,
        hashes_originais=c.hashes,
    )
    assert janela.fechadas == [70]
    assert processos.pids_por_nome("WYD") == ()
    assert processos.pids_por_nome("WYDLauncher") == ()
    assert relogio.dormidas == [0.9, 0.3]


def test_fechar_cliente_espera_hash_original_do_wyd(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path, com_bin=False)
    (c.client_dir / "WYD.exe").write_bytes(b"adulterado")
    processos = ProcessosComEncerrar()
    processos.por_nome = {"WYD": [7]}
    janela = JanelaFalsa()
    janela.principais = {7: 70}
    relogio = RelogioFalso()
    fechar_cliente(
        processos=processos,
        janela=janela,
        arquivos=ArquivosSistema(),
        relogio=relogio,
        client_dir=c.client_dir,
        hashes_originais=c.hashes,
    )
    assert relogio.dormidas[0] == 0.9
    assert relogio.dormidas[-1] == 0.3
    assert relogio.dormidas.count(0.15) == 53


def test_parar_sessao_para_captura_verifica_e_limpa(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    captura = CapturaFalsa(criar_captura=True, ficha=FICHA_COMPLETA)
    sessao, captura, processos, relogio = _preparar(c, captura=captura)
    encerramento = _parar(c, captura=captura, processos=processos, relogio=relogio, sessao=sessao)
    assert captura.paradas == [("sessao-1", 10.0)]
    assert captura.finalizados == ["sessao-1"]
    assert captura.verificacoes == [("sessao-1", 10.0)]
    assert captura.restauracoes == [("sessao-1", 10.0)]
    assert encerramento.stop_final_exit == 0
    assert encerramento.ficha is not None
    assert encerramento.ficha.completa is True
    assert encerramento.ficha.motivo == "stop"
    assert encerramento.ficha.registros == 12
    assert encerramento.ficha.bytes_c2s == 100
    assert encerramento.ficha.bytes_s2c == 200
    assert encerramento.parada.completa is True
    assert encerramento.parada.motivo == "stop"
    assert encerramento.parada.verify_exit == 0
    assert encerramento.parada.restore_exit == 0
    assert encerramento.parada.ok(verificar_completa=True) is True
    assert encerramento.launcher_ativo is False


def test_parar_sessao_restaura_originais_depois_do_restore_da_cli(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    captura = CapturaFalsa(criar_captura=True, ficha=FICHA_COMPLETA)
    sessao, captura, processos, relogio = _preparar(c, captura=captura)
    captura.ao_restaurar = lambda: (c.client_dir / "serverlist.bin").write_bytes(
        b"backup-adaptado-antigo"
    )
    encerramento = _parar(c, captura=captura, processos=processos, relogio=relogio, sessao=sessao)
    assert encerramento.parada.serverlist_original is True
    assert encerramento.parada.arquivos_originais is True
    assert (
        ArquivosSistema().hash_sha256(c.client_dir / "serverlist.bin") == c.hashes["serverlist.bin"]
    )


def test_parar_sessao_com_ecap_ativo_para_antes_e_limpa(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    captura = CapturaFalsa(criar_captura=True, ficha=FICHA_COMPLETA)
    sessao, captura, processos, relogio = _preparar(c, captura=captura)
    processos.por_nome["wyd-capture-endpoint"] = [50]
    captura.ao_parar = lambda: processos.encerrar_por_nome("wyd-capture-endpoint")
    encerramento = _parar(c, captura=captura, processos=processos, relogio=relogio, sessao=sessao)
    assert [timeout for _sessao, timeout in captura.paradas] == [5.0, 10.0]
    assert encerramento.parada.processos_limpos is True
    assert encerramento.parada.ok(verificar_completa=True) is True


def test_parar_sessao_com_evento_closed_nao_para_antes(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    sessao_dir = c.capture_root / "sessao-1"
    sessao_dir.mkdir(parents=True)
    (sessao_dir / "events.jsonl").write_text('{"event":"closed"}\n', encoding="utf-8")
    captura = CapturaFalsa(criar_captura=True, ficha=FICHA_COMPLETA)
    sessao, captura, processos, relogio = _preparar(c, captura=captura)
    processos.por_nome["wyd-capture-endpoint"] = [50]
    captura.ao_parar = lambda: processos.encerrar_por_nome("wyd-capture-endpoint")
    encerramento = _parar(c, captura=captura, processos=processos, relogio=relogio, sessao=sessao)
    assert [timeout for _sessao, timeout in captura.paradas] == [10.0]
    assert encerramento.parada.processos_limpos is True


def test_parar_sessao_sem_captura_nao_verifica(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    captura = CapturaFalsa(criar_captura=False)
    sessao, captura, processos, relogio = _preparar(c, captura=captura)
    encerramento = _parar(c, captura=captura, processos=processos, relogio=relogio, sessao=sessao)
    assert captura.verificacoes == []
    assert captura.restauracoes == []
    assert encerramento.ficha is None
    assert encerramento.parada.completa is False
    assert encerramento.parada.motivo == ""
    assert encerramento.parada.verify_exit == -1
    assert encerramento.parada.restore_exit == -1
    assert encerramento.parada.cliente_restaurado is True
    assert encerramento.parada.arquivos_originais is True
    assert encerramento.parada.processos_limpos is True
    assert encerramento.parada.ok() is False
    assert encerramento.parada.ok(verificar_completa=True) is False
