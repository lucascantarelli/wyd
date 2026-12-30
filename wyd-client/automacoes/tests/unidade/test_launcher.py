from pathlib import Path

import pytest
from apoio_f5 import (
    EntradaFalsa,
    ImagemFalsa,
    JanelaFalsa,
    ProcessosFalsos,
    RelogioFalso,
    TelaFalsa,
)
from apoio_f6 import ProcessosComEncerrar

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.aplicacao.launcher import (
    ProcessoJanela,
    abrir_jogo,
    entrar_selecao_servidor,
    iniciar_launcher,
)


def _launcher(pid: int = 101, handle: int = 10) -> ProcessoJanela:
    return ProcessoJanela(pid=pid, handle=handle)


def test_iniciar_launcher_encontra_janela_e_foca(tmp_path: Path) -> None:
    executavel = tmp_path / "WYDLauncher.exe"
    executavel.write_bytes(b"launcher")
    processos = ProcessosFalsos()
    janela = JanelaFalsa()
    janela.principais[101] = 10
    relogio = RelogioFalso()
    resultado = iniciar_launcher(
        processos=processos,
        janela=janela,
        arquivos=ArquivosSistema(),
        relogio=relogio,
        client_dir=tmp_path,
    )
    assert resultado == ProcessoJanela(pid=101, handle=10)
    assert processos.iniciados == [(executavel, tmp_path)]
    assert janela.focos == [10]
    assert relogio.dormidas == [1.6, 0.2]


def test_iniciar_launcher_preserva_canais_do_ecap(tmp_path: Path) -> None:
    executavel = tmp_path / "WYDLauncher.exe"
    executavel.write_bytes(b"launcher")
    processos = ProcessosFalsos()
    janela = JanelaFalsa()
    janela.principais[101] = 10
    resultado = iniciar_launcher(
        processos=processos,
        janela=janela,
        arquivos=ArquivosSistema(),
        relogio=RelogioFalso(),
        client_dir=tmp_path,
        sem_sincronizar_canais=True,
    )
    assert resultado == ProcessoJanela(pid=101, handle=10)
    assert processos.ambientes_iniciados == [(executavel, {"WYD_LAUNCHER_SEM_CANAIS": "1"})]


def test_iniciar_launcher_falha_sem_executavel(tmp_path: Path) -> None:
    with pytest.raises(RuntimeError, match="launcher nao encontrado"):
        iniciar_launcher(
            processos=ProcessosFalsos(),
            janela=JanelaFalsa(),
            arquivos=ArquivosSistema(),
            relogio=RelogioFalso(),
            client_dir=tmp_path,
        )


def test_iniciar_launcher_falha_sem_janela(tmp_path: Path) -> None:
    (tmp_path / "WYDLauncher.exe").write_bytes(b"launcher")
    processos = ProcessosFalsos()
    janela = JanelaFalsa()
    relogio = RelogioFalso()
    with pytest.raises(RuntimeError, match="processo nao apareceu: WYDLauncher"):
        iniciar_launcher(
            processos=processos,
            janela=janela,
            arquivos=ArquivosSistema(),
            relogio=relogio,
            client_dir=tmp_path,
            timeout_s=0.4,
            intervalo_s=0.2,
        )
    assert relogio.tempo == 0.4
    assert janela.focos == []


def test_abrir_jogo_repete_clique_e_espera_tela_acesa() -> None:
    processos = ProcessosFalsos()
    processos.por_nome = {"WYDLauncher": [101]}
    janela = JanelaFalsa()
    janela.principais[101] = 10
    relogio = RelogioFalso()
    cliques_jogar = 0

    def ao_clicar(x: int, y: int) -> None:
        nonlocal cliques_jogar
        if (x, y) != (3 + 447, 26 + 309):
            return
        cliques_jogar += 1
        if cliques_jogar == 2:
            processos.por_nome["WYD"] = [202]
            janela.principais[202] = 20

    entrada = EntradaFalsa(ao_clicar=ao_clicar)
    tela = TelaFalsa(ao_capturar=lambda x, y, largura, altura: ImagemFalsa(1, 1, (100, 100, 100)))
    resultado = abrir_jogo(
        processos=processos,
        janela=janela,
        entrada=entrada,
        tela=tela,
        relogio=relogio,
        launcher=_launcher(),
    )
    assert resultado == ProcessoJanela(pid=202, handle=20)
    assert cliques_jogar == 2
    assert janela.focos[:2] == [10, 10]
    assert janela.focos[-1] == 20
    assert tela.regioes[0] == (3 + 400, 26 + 300, 1, 1)
    assert janela.fechadas == [10]


def test_abrir_jogo_fecha_launcher_e_encerra_processo_ao_abrir_wyd() -> None:
    processos = ProcessosComEncerrar()
    processos.por_nome = {"WYDLauncher": [101]}
    janela = JanelaFalsa()
    janela.principais = {101: 10, 202: 20}
    relogio = RelogioFalso()

    def ao_clicar(x: int, y: int) -> None:
        if (x, y) == (3 + 447, 26 + 309):
            processos.por_nome["WYD"] = [202]

    resultado = abrir_jogo(
        processos=processos,
        janela=janela,
        entrada=EntradaFalsa(ao_clicar=ao_clicar),
        tela=TelaFalsa(
            ao_capturar=lambda x, y, largura, altura: ImagemFalsa(largura, altura, (100, 100, 100))
        ),
        relogio=relogio,
        launcher=_launcher(),
    )
    assert resultado == ProcessoJanela(pid=202, handle=20)
    assert janela.fechadas == [10]
    assert processos.encerrados_sem_arvore == [101]
    assert processos.encerrados_com_arvore == []
    assert processos.pids_por_nome("WYDLauncher") == ()
    assert processos.pids_por_nome("WYD") == (202,)


def test_iniciar_launcher_ignora_pid_anterior(tmp_path: Path) -> None:
    (tmp_path / "WYDLauncher.exe").write_bytes(b"launcher")
    processos = ProcessosFalsos()
    processos.por_nome = {"WYDLauncher": [50]}
    janela = JanelaFalsa()
    janela.principais = {50: 5, 101: 10}
    resultado = iniciar_launcher(
        processos=processos,
        janela=janela,
        arquivos=ArquivosSistema(),
        relogio=RelogioFalso(),
        client_dir=tmp_path,
        pids_anteriores=(50,),
    )
    assert resultado == ProcessoJanela(pid=101, handle=10)
    assert 5 not in janela.focos


def test_abrir_jogo_ignora_wyd_anterior() -> None:
    processos = ProcessosFalsos()
    processos.por_nome = {"WYDLauncher": [101], "WYD": [50]}
    janela = JanelaFalsa()
    janela.principais = {101: 10, 50: 5, 202: 20}

    def ao_clicar(x: int, y: int) -> None:
        if (x, y) == (3 + 447, 26 + 309):
            processos.por_nome.setdefault("WYD", []).append(202)

    resultado = abrir_jogo(
        processos=processos,
        janela=janela,
        entrada=EntradaFalsa(ao_clicar=ao_clicar),
        tela=TelaFalsa(
            ao_capturar=lambda x, y, largura, altura: ImagemFalsa(largura, altura, (100, 100, 100))
        ),
        relogio=RelogioFalso(),
        launcher=_launcher(),
        pids_anteriores=(50,),
    )
    assert resultado == ProcessoJanela(pid=202, handle=20)


def test_abrir_jogo_reclica_o_launcher_atual_e_ignora_anterior() -> None:
    processos = ProcessosComEncerrar()
    processos.por_nome = {"WYDLauncher": [50, 101]}
    janela = JanelaFalsa()
    janela.principais = {50: 5, 101: 10}
    cliques = 0

    def ao_clicar(x: int, y: int) -> None:
        nonlocal cliques
        if (x, y) != (3 + 447, 26 + 309):
            return
        cliques += 1
        if cliques >= 2:
            processos.por_nome["WYD"] = [202]
            janela.principais[202] = 20

    resultado = abrir_jogo(
        processos=processos,
        janela=janela,
        entrada=EntradaFalsa(ao_clicar=ao_clicar),
        tela=TelaFalsa(
            ao_capturar=lambda x, y, largura, altura: ImagemFalsa(largura, altura, (100, 100, 100))
        ),
        relogio=RelogioFalso(),
        launcher=_launcher(),
        timeout_wyd_s=2.0,
        intervalo_poll_s=0.1,
        intervalo_reclique_s=0.4,
    )
    assert resultado == ProcessoJanela(pid=202, handle=20)
    assert cliques == 2
    assert 5 not in janela.focos


def test_abrir_jogo_aceita_launcher_ja_fechado() -> None:
    processos = ProcessosComEncerrar()
    processos.por_nome = {"WYD": [202]}
    janela = JanelaFalsa()
    janela.principais = {202: 20}
    resultado = abrir_jogo(
        processos=processos,
        janela=janela,
        entrada=EntradaFalsa(),
        tela=TelaFalsa(
            ao_capturar=lambda x, y, largura, altura: ImagemFalsa(largura, altura, (100, 100, 100))
        ),
        relogio=RelogioFalso(),
        launcher=_launcher(),
    )
    assert resultado == ProcessoJanela(pid=202, handle=20)
    assert janela.fechadas == []
    assert processos.encerrados_sem_arvore == []


def test_abrir_jogo_encerra_processo_do_launcher_sem_janela() -> None:
    processos = ProcessosComEncerrar()
    processos.por_nome = {"WYDLauncher": [101], "WYD": [202]}
    janela = JanelaFalsa()
    janela.principais = {202: 20}
    resultado = abrir_jogo(
        processos=processos,
        janela=janela,
        entrada=EntradaFalsa(),
        tela=TelaFalsa(
            ao_capturar=lambda x, y, largura, altura: ImagemFalsa(largura, altura, (100, 100, 100))
        ),
        relogio=RelogioFalso(),
        launcher=_launcher(),
    )
    assert resultado == ProcessoJanela(pid=202, handle=20)
    assert janela.fechadas == []
    assert processos.encerrados_sem_arvore == [101]


def test_abrir_jogo_falha_sem_wyd() -> None:
    processos = ProcessosFalsos()
    processos.por_nome = {"WYDLauncher": [101]}
    janela = JanelaFalsa()
    janela.principais[101] = 10
    entrada = EntradaFalsa()
    with pytest.raises(RuntimeError, match="processo nao apareceu: WYD"):
        abrir_jogo(
            processos=processos,
            janela=janela,
            entrada=entrada,
            tela=TelaFalsa(),
            relogio=RelogioFalso(),
            launcher=_launcher(),
            timeout_wyd_s=1.0,
            intervalo_poll_s=0.1,
            intervalo_reclique_s=0.2,
        )
    assert len(entrada.cliques) >= 2


def test_abrir_jogo_falha_quando_tela_continua_preta() -> None:
    processos = ProcessosFalsos()
    processos.por_nome = {"WYD": [202], "WYDLauncher": [101]}
    janela = JanelaFalsa()
    janela.principais = {202: 20, 101: 10}
    with pytest.raises(RuntimeError, match="cliente WYD nao saiu da tela preta"):
        abrir_jogo(
            processos=processos,
            janela=janela,
            entrada=EntradaFalsa(),
            tela=TelaFalsa(),
            relogio=RelogioFalso(),
            launcher=_launcher(),
            timeout_carregamento_s=0.5,
            intervalo_carregamento_s=0.1,
        )


def test_abrir_jogo_ignora_erro_de_captura_ate_o_prazo() -> None:
    processos = ProcessosFalsos()
    processos.por_nome = {"WYD": [202], "WYDLauncher": [101]}
    janela = JanelaFalsa()
    janela.principais = {202: 20, 101: 10}

    def falhar(x: int, y: int, largura: int, altura: int) -> ImagemFalsa:
        _ = (x, y, largura, altura)
        raise OSError("captura indisponivel")

    with pytest.raises(RuntimeError, match="cliente WYD nao saiu da tela preta"):
        abrir_jogo(
            processos=processos,
            janela=janela,
            entrada=EntradaFalsa(),
            tela=TelaFalsa(ao_capturar=falhar),
            relogio=RelogioFalso(),
            launcher=_launcher(),
            timeout_carregamento_s=0.2,
            intervalo_carregamento_s=0.1,
        )


def test_entrar_selecao_servidor_clica_coordenadas_e_espera() -> None:
    janela = JanelaFalsa()
    entrada = EntradaFalsa()
    relogio = RelogioFalso()
    entrar_selecao_servidor(
        janela=janela,
        entrada=entrada,
        relogio=relogio,
        wyd=_launcher(),
    )
    assert entrada.cliques == [(320, 319), (435, 321), (330, 508)]
    assert janela.focos == [10]
    assert relogio.dormidas == [0.2, 0.9, 0.25, 2.5]
