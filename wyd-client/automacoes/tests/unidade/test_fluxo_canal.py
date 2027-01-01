"""Testes com dubles dos helpers dos fluxos de canal (restart/visibilidade)."""

from __future__ import annotations

import json
from pathlib import Path

import pytest
from apoio_f5 import EntradaFalsa, ImagemFalsa, JanelaFalsa, RelogioFalso, TelaFalsa
from apoio_f6 import (
    FICHA_COMPLETA,
    SHA_BRUTO,
    CapturaFalsa,
    LogServidorFalso,
    ProcessosComEncerrar,
    cenario_captura,
    imagem_teclado_pin,
)

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.aplicacao.fluxo_canal import (
    abrir_cliente,
    entrar_personagem,
    executar_login_canal,
    fechar_cliente_individual,
    gravar_estado_ativo,
    parar_sessao_cliente,
    preparar_sessao_canal,
    remover_estado_ativo,
    resultado_captura_cliente,
    salvar_tela,
    selecionar_servidor,
)
from wyd_automacao.aplicacao.launcher import ProcessoJanela
from wyd_automacao.aplicacao.sessao_captura import Encerramento
from wyd_automacao.aplicacao.validacao import ColetorValidacao
from wyd_automacao.dominio.coordenadas import (
    C_CANAL_1,
    C_GRUPO_WYD,
    C_LAUNCHER_JOGAR,
    C_LOGIN,
    C_PIN_CONFIRMAR,
)
from wyd_automacao.dominio.ficha import FichaCaptura
from wyd_automacao.dominio.login import Credenciais, ResultadoParada
from wyd_automacao.dominio.sessao import SessaoCaptura


def _pin_aberto(tmp_path: Path) -> tuple[TelaFalsa, JanelaFalsa, LogServidorFalso, dict[str, bool]]:
    """Monta tela/janela/log com PIN aberto; o clique em confirmar fecha o PIN."""
    c = cenario_captura(tmp_path)
    _ = c
    estado = {"sair_do_pin": True}
    tela = TelaFalsa(imagem=imagem_teclado_pin(), gravar=True)
    janela = JanelaFalsa()
    log = LogServidorFalso()

    def ao_clicar(x: int, y: int) -> None:
        rx = x - janela.retangulo.x
        ry = y - janela.retangulo.y
        if (rx, ry) == C_LOGIN:
            log.adicionar("login result=aceito")
        elif (rx, ry) == C_PIN_CONFIRMAR and estado["sair_do_pin"]:
            tela.imagem = ImagemFalsa(800, 600)
            log.adicionar("event=pin result=ok mode=conferido")

    return tela, janela, log, estado | {"entrada": EntradaFalsa(ao_clicar=ao_clicar)}  # type: ignore[dict-item]


def test_salvar_tela_salva_ou_ignora_falha(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    _ = c
    arquivos = ArquivosSistema()
    relogio = RelogioFalso()
    tela = TelaFalsa(gravar=True)
    janela = JanelaFalsa()
    ev = tmp_path / "ev"
    caminho = salvar_tela(
        tela=tela,
        janela=janela,
        relogio=relogio,
        handle=1,
        ev_dir=ev,
        nome="01-teste",
        salvar=True,
        arquivos=arquivos,
    )
    assert caminho == str(ev / "01-teste.png")
    assert Path(caminho).is_file()
    assert (
        salvar_tela(
            tela=tela,
            janela=janela,
            relogio=relogio,
            handle=1,
            ev_dir=ev,
            nome="02-x",
            salvar=False,
            arquivos=arquivos,
        )
        == ""
    )

    class TelaQuebrada(TelaFalsa):
        def capturar_tela(self) -> ImagemFalsa:
            raise RuntimeError("sem tela")

    assert (
        salvar_tela(
            tela=TelaQuebrada(),
            janela=janela,
            relogio=relogio,
            handle=1,
            ev_dir=ev,
            nome="03-x",
            salvar=True,
            arquivos=arquivos,
        )
        == ""
    )


def test_preparar_sessao_canal_valida_arquivos_e_backup(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    arquivos = ArquivosSistema()
    captura = CapturaFalsa()
    kwargs: dict[str, object] = {
        "captura": captura,
        "arquivos": arquivos,
        "relogio": RelogioFalso(),
        "session_id": "sessao-a",
        "scenario": "F-cena",
        "client_dir": c.client_dir,
        "capture_root": c.capture_root,
        "bin_dir": c.bin_dir,
        "logs_dir": c.logs_dir,
        "originais_dir": c.originais_dir,
        "operator": "Automacao Dev",
        "listen": "127.0.0.1:8281",
        "peer": "127.0.0.1:18290",
        "hashes_originais": c.hashes,
    }
    sessao = preparar_sessao_canal(**kwargs)  # type: ignore[arg-type]
    assert sessao.session_id == "sessao-a"
    assert captura.iniciados[0]["dois_canais"] is True
    assert captura.iniciados[0]["listen"] == "127.0.0.1:8281"
    assert captura.iniciados[0]["peer"] == "127.0.0.1:18290"

    (c.capture_root / "sessao-a" / "capture.wydcap").write_bytes(b"cap")
    with pytest.raises(RuntimeError, match="ja existe com captura"):
        preparar_sessao_canal(**kwargs)  # type: ignore[arg-type]

    bin_vazio = tmp_path / "bin-vazio"
    bin_vazio.mkdir()
    kwargs["bin_dir"] = bin_vazio
    with pytest.raises(RuntimeError, match="CLI ausente"):
        preparar_sessao_canal(**kwargs)  # type: ignore[arg-type]

    (bin_vazio / "wyd-captura.exe").write_bytes(b"cli")
    with pytest.raises(RuntimeError, match="ECAP ausente"):
        preparar_sessao_canal(**kwargs)  # type: ignore[arg-type]

    kwargs["bin_dir"] = c.bin_dir
    kwargs["session_id"] = "sessao-b"
    (c.client_dir / "WYD.exe").write_bytes(b"corrompido")
    (c.originais_dir / "WYD.exe").write_bytes(b"corrompido")
    with pytest.raises(RuntimeError, match="originais do cliente indisponiveis"):
        preparar_sessao_canal(**kwargs)  # type: ignore[arg-type]


def test_preparar_sessao_canal_restaura_cliente_antes_do_start(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    (c.client_dir / "serverlist.bin").write_bytes(b"serverlist-adaptado-antigo")
    captura = CapturaFalsa()
    preparar_sessao_canal(
        captura=captura,
        arquivos=ArquivosSistema(),
        relogio=RelogioFalso(),
        session_id="sessao-a",
        scenario="F-cena",
        client_dir=c.client_dir,
        capture_root=c.capture_root,
        bin_dir=c.bin_dir,
        logs_dir=c.logs_dir,
        originais_dir=c.originais_dir,
        operator="Automacao Dev",
        listen="127.0.0.1:8281",
        peer="127.0.0.1:18290",
        hashes_originais=c.hashes,
    )
    assert (
        ArquivosSistema().hash_sha256(c.client_dir / "serverlist.bin") == c.hashes["serverlist.bin"]
    )


def test_abrir_cliente_e_selecionar_servidor(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    arquivos = ArquivosSistema()
    processos = ProcessosComEncerrar()
    janela = JanelaFalsa()
    janela.principais = {101: 9001, 102: 9002}
    tela = TelaFalsa(gravar=True, ao_capturar=lambda x, y, w, h: ImagemFalsa(w, h, (255, 255, 255)))
    (c.client_dir / "WYDLauncher.exe").write_bytes(b"launcher")

    def ao_clicar(x: int, y: int) -> None:
        rx = x - janela.retangulo.x
        ry = y - janela.retangulo.y
        if (rx, ry) == C_LAUNCHER_JOGAR:
            pid = processos.iniciar(c.client_dir / "WYD.exe", c.client_dir)
            janela.principais[pid] = 9002

    entrada = EntradaFalsa(ao_clicar=ao_clicar)
    ev = tmp_path / "ev"
    launcher, wyd = abrir_cliente(
        processos=processos,
        janela=janela,
        entrada=entrada,
        tela=tela,
        arquivos=arquivos,
        relogio=RelogioFalso(),
        client_dir=c.client_dir,
        ev_dir=ev,
        salvar=True,
    )
    assert not processos.vivo(launcher.pid)
    assert launcher.handle in janela.fechadas
    assert processos.nome(wyd.pid) == "WYD"
    assert (ev / "01-launcher.png").is_file()
    assert (ev / "02-selecao-servidor.png").is_file()
    selecionar_servidor(
        janela=janela, entrada=entrada, relogio=RelogioFalso(), handle=wyd.handle, canal=1
    )
    relativos = [(x - janela.retangulo.x, y - janela.retangulo.y) for x, y in entrada.cliques]
    assert C_GRUPO_WYD in relativos
    assert C_CANAL_1 in relativos


def test_executar_login_canal_com_pin_e_recusa(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    arquivos = ArquivosSistema()
    relogio = RelogioFalso()
    captura = CapturaFalsa()
    sessao = SessaoCaptura(
        session_id="s1",
        session_dir=str(c.capture_root / "s1"),
        capture_root=str(c.capture_root),
    )
    (c.capture_root / "s1").mkdir(parents=True, exist_ok=True)
    (c.capture_root / "s1" / "events.jsonl").write_text(
        '{"event": "status", "state": "proxying"}\n', encoding="utf-8"
    )
    tela, janela, log, extras = _pin_aberto(tmp_path)
    entrada = extras["entrada"]
    assert isinstance(entrada, EntradaFalsa)
    executar_login_canal(
        janela=janela,
        entrada=entrada,
        tela=tela,
        relogio=relogio,
        arquivos=arquivos,
        captura=captura,
        sessao=sessao,
        bin_dir=c.bin_dir,
        handle=9002,
        ev_dir=tmp_path / "ev",
        salvar=True,
        credenciais=Credenciais("conta", "segredo", "123678"),
        ler_log=log.linhas,
    )
    assert captura.marcas == [
        ("s1", "credencial-enviada"),
        ("s1", "handshake_end"),
        ("s1", "resposta"),
    ]
    assert entrada.textos == ["conta", "segredo"]
    relativos = [(x - janela.retangulo.x, y - janela.retangulo.y) for x, y in entrada.cliques]
    assert C_LOGIN in relativos
    assert C_PIN_CONFIRMAR in relativos
    assert (tmp_path / "ev" / "04-selecao-personagem.png").is_file()

    # Recusa do servidor
    log_recusa = LogServidorFalso()

    def ao_clicar_recusa(x: int, y: int) -> None:
        rx = x - janela.retangulo.x
        ry = y - janela.retangulo.y
        if (rx, ry) == C_LOGIN:
            log_recusa.adicionar("login result=recusado")

    with pytest.raises(RuntimeError, match="login recusado"):
        executar_login_canal(
            janela=janela,
            entrada=EntradaFalsa(ao_clicar=ao_clicar_recusa),
            tela=TelaFalsa(imagem=ImagemFalsa(800, 600)),
            relogio=relogio,
            arquivos=arquivos,
            captura=captura,
            sessao=sessao,
            bin_dir=c.bin_dir,
            handle=9002,
            ev_dir=tmp_path / "ev2",
            salvar=True,
            credenciais=Credenciais("conta", "segredo", "123678"),
            ler_log=log_recusa.linhas,
        )

    # PIN nao abre
    with pytest.raises(RuntimeError, match="tela do PIN nao apareceu"):
        executar_login_canal(
            janela=janela,
            entrada=EntradaFalsa(),
            tela=TelaFalsa(imagem=ImagemFalsa(800, 600)),
            relogio=relogio,
            arquivos=arquivos,
            captura=captura,
            sessao=sessao,
            bin_dir=c.bin_dir,
            handle=9002,
            ev_dir=tmp_path / "ev3",
            salvar=True,
            credenciais=Credenciais("conta", "segredo", "123678"),
            ler_log=lambda: ("login result=aceito",),
        )

    # PIN nao fecha
    tela_pin = TelaFalsa(imagem=imagem_teclado_pin())
    with pytest.raises(RuntimeError, match="PIN nao foi aceito"):
        executar_login_canal(
            janela=janela,
            entrada=EntradaFalsa(),
            tela=tela_pin,
            relogio=relogio,
            arquivos=arquivos,
            captura=captura,
            sessao=sessao,
            bin_dir=c.bin_dir,
            handle=9002,
            ev_dir=tmp_path / "ev4",
            salvar=True,
            credenciais=Credenciais("conta", "segredo", "123678"),
            ler_log=lambda: ("",),
        )


def test_entrar_personagem_em_cena(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    arquivos = ArquivosSistema()
    relogio = RelogioFalso()
    captura = CapturaFalsa()
    sessao = SessaoCaptura(
        session_id="s1",
        session_dir=str(c.capture_root / "s1"),
        capture_root=str(c.capture_root),
    )
    (c.capture_root / "s1").mkdir(parents=True, exist_ok=True)
    janela = JanelaFalsa()
    tela = TelaFalsa(gravar=True)
    log = LogServidorFalso()

    def ao_clicar(x: int, y: int) -> None:
        _ = x
        ry = y - janela.retangulo.y
        if ry == 404:
            log.adicionar("result=em_cena sessao=5 conta=7 personagem=9 slot=0 fim")

    resultado = entrar_personagem(
        janela=janela,
        entrada=EntradaFalsa(ao_clicar=ao_clicar),
        tela=tela,
        relogio=relogio,
        arquivos=arquivos,
        captura=captura,
        sessao=sessao,
        bin_dir=c.bin_dir,
        handle=9002,
        slot=0,
        modelo_x=654,
        ev_dir=tmp_path / "ev",
        salvar=True,
        ler_log=log.linhas,
    )
    assert resultado.sessao_servidor == 5
    assert resultado.personagem == 9
    assert (tmp_path / "ev" / "05-mundo.png").is_file()
    assert captura.marcas == [("s1", "cena-carregada")]

    with pytest.raises(RuntimeError, match="em_cena nao observado"):
        entrar_personagem(
            janela=janela,
            entrada=EntradaFalsa(),
            tela=tela,
            relogio=relogio,
            arquivos=arquivos,
            captura=captura,
            sessao=sessao,
            bin_dir=c.bin_dir,
            handle=9002,
            slot=0,
            modelo_x=654,
            ev_dir=tmp_path / "ev2",
            salvar=True,
            ler_log=lambda: ("nada",),
        )


def test_fechar_cliente_e_parar_sessao_cliente(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    arquivos = ArquivosSistema()
    relogio = RelogioFalso()
    processos = ProcessosComEncerrar()
    pid_wyd = processos.iniciar(c.client_dir / "WYD.exe", c.client_dir)
    pid_launcher = processos.iniciar(c.client_dir / "WYDLauncher.exe", c.client_dir)
    janela = JanelaFalsa()
    fechar_cliente_individual(
        processos=processos,
        janela=janela,
        arquivos=arquivos,
        relogio=relogio,
        client_dir=c.client_dir,
        wyd=ProcessoJanela(pid=pid_wyd, handle=9002),
        launcher=ProcessoJanela(pid=pid_launcher, handle=9001),
        hash_wyd=c.hashes["WYD.exe"],
    )
    assert janela.fechadas == [9002]
    assert not processos.vivo(pid_wyd)
    assert not processos.vivo(pid_launcher)

    session_dir = c.capture_root / "s1"
    session_dir.mkdir(parents=True, exist_ok=True)
    (session_dir / "capture.wydcap").write_bytes(b"cap")
    (session_dir / "ficha.md").write_text(FICHA_COMPLETA, encoding="utf-8")
    (session_dir / "cli-state.json").write_text('{"pid": 0}', encoding="utf-8")
    captura = CapturaFalsa(criar_captura=True, ficha=FICHA_COMPLETA)
    sessao = SessaoCaptura(
        session_id="s1", session_dir=str(session_dir), capture_root=str(c.capture_root)
    )
    encerramento = parar_sessao_cliente(
        captura=captura,
        processos=processos,
        janela=janela,
        arquivos=arquivos,
        relogio=relogio,
        sessao=sessao,
        client_dir=c.client_dir,
        bin_dir=c.bin_dir,
        originais_dir=c.originais_dir,
        wyd=None,
        launcher=None,
        hashes_originais=c.hashes,
        timeout_ecap_s=0.0,
    )
    assert encerramento.parada.motivo == "stop"
    assert encerramento.parada.completa is True
    assert encerramento.parada.verify_exit == 0
    assert encerramento.parada.restore_exit == 0
    assert encerramento.parada.cliente_restaurado is True
    assert encerramento.ficha is not None
    assert encerramento.ficha.sha_bruto == SHA_BRUTO


def test_parar_sessao_cliente_pede_stop_inicial_antes_de_fechar(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    arquivos = ArquivosSistema()
    relogio = RelogioFalso()
    processos = ProcessosComEncerrar()
    pid_wyd = processos.iniciar(c.client_dir / "WYD.exe", c.client_dir)
    pid_launcher = processos.iniciar(c.client_dir / "WYDLauncher.exe", c.client_dir)
    processos.por_nome["wyd-capture-endpoint"] = [50]
    janela = JanelaFalsa()

    session_dir = c.capture_root / "s1"
    session_dir.mkdir(parents=True, exist_ok=True)
    (session_dir / "capture.wydcap").write_bytes(b"cap")
    (session_dir / "ficha.md").write_text(FICHA_COMPLETA, encoding="utf-8")
    (session_dir / "cli-state.json").write_text('{"pid": 0}', encoding="utf-8")
    captura = CapturaFalsa(criar_captura=True, ficha=FICHA_COMPLETA)
    sessao = SessaoCaptura(
        session_id="s1", session_dir=str(session_dir), capture_root=str(c.capture_root)
    )
    wyd_vivo_ao_parar: list[bool] = []

    def ao_parar() -> None:
        wyd_vivo_ao_parar.append(processos.vivo(pid_wyd))
        if len(captura.paradas) == 1:
            processos.encerrar_por_nome("wyd-capture-endpoint")

    captura.ao_parar = ao_parar
    encerramento = parar_sessao_cliente(
        captura=captura,
        processos=processos,
        janela=janela,
        arquivos=arquivos,
        relogio=relogio,
        sessao=sessao,
        client_dir=c.client_dir,
        bin_dir=c.bin_dir,
        originais_dir=c.originais_dir,
        wyd=ProcessoJanela(pid=pid_wyd, handle=9002),
        launcher=ProcessoJanela(pid=pid_launcher, handle=9001),
        hashes_originais=c.hashes,
        timeout_ecap_s=0.0,
    )
    assert captura.paradas == [("s1", 5.0), ("s1", 10.0)]
    assert wyd_vivo_ao_parar == [True, False]
    assert janela.fechadas == [9002]
    assert not processos.vivo(pid_wyd)
    assert not processos.vivo(pid_launcher)
    assert encerramento.parada.completa is True
    assert encerramento.parada.motivo == "stop"
    assert encerramento.parada.verify_exit == 0
    assert encerramento.parada.restore_exit == 0


def test_parar_sessao_cliente_restaura_originais_depois_da_cli(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path)
    session_dir = c.capture_root / "s1"
    session_dir.mkdir(parents=True, exist_ok=True)
    (session_dir / "capture.wydcap").write_bytes(b"cap")
    (session_dir / "ficha.md").write_text(FICHA_COMPLETA, encoding="utf-8")
    (session_dir / "cli-state.json").write_text('{"pid": 0}', encoding="utf-8")
    captura = CapturaFalsa(criar_captura=True, ficha=FICHA_COMPLETA)
    captura.ao_restaurar = lambda: (c.client_dir / "serverlist.bin").write_bytes(
        b"backup-adaptado-antigo"
    )
    sessao = SessaoCaptura(
        session_id="s1", session_dir=str(session_dir), capture_root=str(c.capture_root)
    )
    encerramento = parar_sessao_cliente(
        captura=captura,
        processos=ProcessosComEncerrar(),
        janela=JanelaFalsa(),
        arquivos=ArquivosSistema(),
        relogio=RelogioFalso(),
        sessao=sessao,
        client_dir=c.client_dir,
        bin_dir=c.bin_dir,
        originais_dir=c.originais_dir,
        wyd=None,
        launcher=None,
        hashes_originais=c.hashes,
        timeout_ecap_s=0.0,
    )
    assert encerramento.parada.serverlist_original is True
    assert encerramento.parada.arquivos_originais is True
    assert (
        ArquivosSistema().hash_sha256(c.client_dir / "serverlist.bin") == c.hashes["serverlist.bin"]
    )


def test_gravar_e_remover_estado_ativo(tmp_path: Path) -> None:
    arquivos = ArquivosSistema()
    caminho = tmp_path / "logs" / "restart-ativa.json"
    gravar_estado_ativo(arquivos=arquivos, caminho=caminho, campos={"status": "ativa"})
    assert json.loads(caminho.read_text(encoding="utf-8")) == {"status": "ativa"}
    remover_estado_ativo(arquivos=arquivos, caminho=caminho)
    assert not caminho.exists()
    remover_estado_ativo(arquivos=arquivos, caminho=caminho)


def test_resultado_captura_cliente_classifica() -> None:
    coletor = ColetorValidacao()
    assert resultado_captura_cliente(id="CAP-01", rotulo="A", fim=None, coletor=coletor) is False
    assert coletor.resultados[-1].status == "FALHA"

    ficha_ok = FichaCaptura(
        completa=True,
        motivo="stop",
        client_changed=False,
        registros=12,
        bytes_c2s=100,
        bytes_s2c=200,
        sha_bruto=SHA_BRUTO,
    )
    parada = ResultadoParada(
        completa=True,
        motivo="stop",
        verify_exit=0,
        restore_exit=0,
        cliente_restaurado=True,
        serverlist_original=True,
        sn_original=True,
        ecap_ativo=False,
        wyd_ativo=False,
    )
    fim = Encerramento(parada=parada, ficha=ficha_ok, launcher_ativo=False, stop_final_exit=0)
    assert (
        resultado_captura_cliente(
            id="CAP-02", rotulo="A", fim=fim, coletor=coletor, evidencia="ficha.md"
        )
        is True
    )
    assert coletor.resultados[-1].status == "PASS"
