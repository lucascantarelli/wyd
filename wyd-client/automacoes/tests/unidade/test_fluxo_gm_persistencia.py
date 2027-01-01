from __future__ import annotations

from pathlib import Path

from apoio_f5 import EntradaFalsa, JanelaFalsa, RelogioFalso, TelaFalsa
from apoio_f6 import LogServidorFalso

from wyd_automacao.aplicacao.fluxo_gm_persistencia import (
    DESTINO_PERSISTENCIA,
    DESTINO_SPAWN,
    LEVEL_PERSISTENCIA,
    LEVEL_RESTAURADO,
    executar_acao_gm_relogin,
    executar_acao_gm_save,
)


class ArquivosFalsas:
    def garantir_diretorio(self, caminho: Path) -> None:
        _ = caminho


class EntradaSaveFalsa(EntradaFalsa):
    def __init__(self, log: LogServidorFalso) -> None:
        super().__init__()
        self._log = log

    def enviar_texto(self, texto: str) -> None:
        super().enviar_texto(texto)
        x, y = DESTINO_PERSISTENCIA
        if texto == f"/gm set level {LEVEL_PERSISTENCIA}":
            self._log.adicionar(
                "server-canal-1-1  | level=info event=login result=gm_comando "
                "sessao=7 conta=2 comando=set resultado=ok"
            )
        elif texto == f"/gm move {x},{y}":
            self._log.adicionar(
                "server-canal-1-1  | level=info event=login result=gm_comando "
                f"sessao=7 conta=2 comando=move resultado=ok x={x} y={y}"
            )
        elif texto == "/gm save":
            self._log.adicionar(
                "server-canal-1-1  | level=info event=login result=gm_comando "
                "sessao=7 conta=2 comando=save resultado=ok"
            )


class EntradaReloginFalsa(EntradaFalsa):
    def __init__(self, log: LogServidorFalso) -> None:
        super().__init__()
        self._log = log

    def enviar_texto(self, texto: str) -> None:
        super().enviar_texto(texto)
        sx, sy = DESTINO_SPAWN
        if texto == f"/gm set level {LEVEL_RESTAURADO}":
            self._log.adicionar(
                "server-canal-1-1  | level=info event=login result=gm_comando "
                "sessao=9 conta=2 comando=set resultado=ok"
            )
        elif texto == f"/gm move {sx},{sy}":
            self._log.adicionar(
                "server-canal-1-1  | level=info event=login result=gm_comando "
                f"sessao=9 conta=2 comando=move resultado=ok x={sx} y={sy}"
            )


def test_gm_save_ajusta_nivel_move_e_confirma_save_com_telas() -> None:
    log = LogServidorFalso()
    entrada = EntradaSaveFalsa(log)
    tela = TelaFalsa()
    svg: list[str] = []

    ok = executar_acao_gm_save(
        log_canal=log,
        janela=JanelaFalsa(),
        entrada=entrada,
        tela=tela,
        arquivos=ArquivosFalsas(),
        relogio=RelogioFalso(),
        handle=10,
        sessao_servidor=7,
        ev_dir=Path("ev"),
        salvar=True,
        svg=svg,
    )

    assert ok
    x, y = DESTINO_PERSISTENCIA
    assert entrada.textos == [
        f"/gm set level {LEVEL_PERSISTENCIA}",
        f"/gm move {x},{y}",
        "/gm save",
    ]
    assert "gm_save_set_ok=True" in svg
    assert "gm_save_move_ok=True" in svg
    assert "gm_save_cmd_ok=True" in svg
    assert "gm_save_ok=True" in svg
    assert [caminho.name for caminho, _ in tela.salvos] == [
        "06-gm-set-persistencia.png",
        "07-gm-move-persistencia.png",
        "08-gm-save.png",
    ]


def test_gm_save_sem_confirmacao_falha() -> None:
    log = LogServidorFalso()
    svg: list[str] = []

    ok = executar_acao_gm_save(
        log_canal=log,
        janela=JanelaFalsa(),
        entrada=EntradaFalsa(),
        tela=TelaFalsa(),
        arquivos=ArquivosFalsas(),
        relogio=RelogioFalso(),
        handle=10,
        sessao_servidor=7,
        ev_dir=Path("ev"),
        salvar=False,
        svg=svg,
    )

    assert not ok
    assert "gm_save_set_ok=False" in svg
    assert "gm_save_move_ok=False" in svg
    assert "gm_save_cmd_ok=False" in svg
    assert "gm_save_ok=False" in svg


def test_gm_relogin_confirma_spawn_e_restaura_nivel_e_posicao() -> None:
    log = LogServidorFalso()
    entrada = EntradaReloginFalsa(log)
    tela = TelaFalsa()
    svg: list[str] = []
    linha = (
        "server-canal-1-1  | level=info event=login result=em_cena sessao=9 "
        "conta=2 personagem=1 slot=0 pos_x=2096 pos_y=2096"
    )

    ok = executar_acao_gm_relogin(
        log_canal=log,
        janela=JanelaFalsa(),
        entrada=entrada,
        tela=tela,
        arquivos=ArquivosFalsas(),
        relogio=RelogioFalso(),
        handle=10,
        sessao_servidor=9,
        linha_em_cena=linha,
        ev_dir=Path("ev"),
        salvar=True,
        svg=svg,
    )

    assert ok
    assert entrada.textos == [f"/gm set level {LEVEL_RESTAURADO}", "/gm move 2096,2096"]
    assert "gm_relogin_entrada_ok=True" in svg
    assert "gm_relogin_restaurar_level_ok=True" in svg
    assert "gm_restauracao_ok=True" in svg
    assert "gm_relogin_ok=True" in svg
    assert [caminho.name for caminho, _ in tela.salvos] == [
        "06-relogin-mundo.png",
        "07-restauracao-level.png",
        "08-restauracao-spawn.png",
    ]


def test_gm_relogin_aceita_entrada_configurada_fora_do_spawn() -> None:
    log = LogServidorFalso()
    entrada = EntradaReloginFalsa(log)
    tela = TelaFalsa()
    svg: list[str] = []
    linha = (
        "server-canal-1-1  | level=info event=login result=em_cena sessao=9 "
        "conta=2 personagem=1 slot=0 pos_x=2145 pos_y=2147"
    )

    ok = executar_acao_gm_relogin(
        log_canal=log,
        janela=JanelaFalsa(),
        entrada=entrada,
        tela=tela,
        arquivos=ArquivosFalsas(),
        relogio=RelogioFalso(),
        handle=10,
        sessao_servidor=9,
        linha_em_cena=linha,
        ev_dir=Path("ev"),
        salvar=True,
        svg=svg,
        entrada_esperada=(2145, 2147),
    )

    assert ok
    assert entrada.textos == [f"/gm set level {LEVEL_RESTAURADO}", "/gm move 2096,2096"]
    assert "gm_relogin_entrada_esperada=2145,2147" in svg
    assert "gm_relogin_entrada_ok=True" in svg
    assert "gm_relogin_ok=True" in svg
    assert [caminho.name for caminho, _ in tela.salvos] == [
        "06-relogin-mundo.png",
        "07-restauracao-level.png",
        "08-restauracao-spawn.png",
    ]


def test_gm_relogin_falha_se_entrada_nao_e_spawn() -> None:
    log = LogServidorFalso()
    svg: list[str] = []
    linha = (
        "server-canal-1-1  | level=info event=login result=em_cena sessao=9 "
        "conta=2 personagem=1 slot=0 pos_x=2145 pos_y=2147"
    )

    ok = executar_acao_gm_relogin(
        log_canal=log,
        janela=JanelaFalsa(),
        entrada=EntradaFalsa(),
        tela=TelaFalsa(),
        arquivos=ArquivosFalsas(),
        relogio=RelogioFalso(),
        handle=10,
        sessao_servidor=9,
        linha_em_cena=linha,
        ev_dir=Path("ev"),
        salvar=False,
        svg=svg,
    )

    assert not ok
    assert "gm_relogin_entrada_ok=False" in svg
    assert "gm_relogin_motivo='entrada fora do spawn de Armia'" in svg
    assert "gm_relogin_ok=False" in svg
