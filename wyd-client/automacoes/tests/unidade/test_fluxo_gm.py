from __future__ import annotations

from pathlib import Path

from apoio_f5 import EntradaFalsa, JanelaFalsa, RelogioFalso, TelaFalsa
from apoio_f6 import LogServidorFalso

from wyd_automacao.aplicacao.fluxo_gm import (
    ALVO_GOTO_PADRAO,
    COMANDOS_GM_CAPTURA,
    executar_acao_gm_comandos,
    executar_acao_gm_recusa,
)


class ArquivosFalsas:
    def garantir_diretorio(self, caminho: Path) -> None:
        _ = caminho


class EntradaGmFalsa(EntradaFalsa):
    def __init__(self, log: LogServidorFalso) -> None:
        super().__init__()
        self._log = log

    def enviar_texto(self, texto: str) -> None:
        super().enviar_texto(texto)
        comando = texto.removeprefix("/gm ").split()[0]
        self._log.adicionar(
            "server-canal-1-1  | level=info event=login result=gm_comando "
            f"sessao=7 conta=2 comando={comando} resultado=ok"
        )


def _executar(
    *,
    log: LogServidorFalso,
    entrada: EntradaFalsa,
    tela: TelaFalsa,
    salvar: bool,
    svg: list[str],
) -> bool:
    return executar_acao_gm_comandos(
        log_canal=log,
        janela=JanelaFalsa(),
        entrada=entrada,
        tela=tela,
        arquivos=ArquivosFalsas(),
        relogio=RelogioFalso(),
        handle=10,
        sessao_servidor=7,
        ev_dir=Path("ev"),
        salvar=salvar,
        svg=svg,
    )


def test_acao_gm_comandos_exercita_os_seis_e_registra_evidencias() -> None:
    log = LogServidorFalso()
    entrada = EntradaGmFalsa(log)
    tela = TelaFalsa()
    svg: list[str] = []

    ok = _executar(log=log, entrada=entrada, tela=tela, salvar=True, svg=svg)

    assert ok
    assert entrada.textos == [
        "/gm set hp 1",
        "/gm heal",
        "/gm notice captura gm",
        "/gm item 3003 2",
        "/gm save",
        f"/gm goto {ALVO_GOTO_PADRAO}",
    ]
    assert "gm_comandos_ok=True" in svg
    for passo in COMANDOS_GM_CAPTURA:
        assert f"gm_{passo.nome}_comando='/gm {passo.comando}'" in svg
        assert f"gm_{passo.nome}_ok=True" in svg
        assert any(
            linha.startswith(f"gm_{passo.nome}_linha='")
            and f"comando={passo.nome} resultado=ok" in linha
            for linha in svg
        )
        assert f"gm_{passo.nome}_tela='{passo.tela}.png'" in svg
    assert [caminho.name for caminho, _ in tela.salvos] == [
        f"{passo.tela}.png" for passo in COMANDOS_GM_CAPTURA
    ]


def test_acao_gm_comandos_registra_falha_quando_log_nao_confirma() -> None:
    log = LogServidorFalso()
    svg: list[str] = []

    ok = _executar(log=log, entrada=EntradaFalsa(), tela=TelaFalsa(), salvar=False, svg=svg)

    assert not ok
    for passo in COMANDOS_GM_CAPTURA:
        assert f"gm_{passo.nome}_ok=False" in svg
        assert f"gm_{passo.nome}_motivo='sem confirmacao no log'" in svg
    assert "gm_comandos_ok=False" in svg


class EntradaRecusaFalsa(EntradaFalsa):
    def __init__(self, log: LogServidorFalso, linha: str) -> None:
        super().__init__()
        self._log = log
        self._linha = linha

    def enviar_texto(self, texto: str) -> None:
        super().enviar_texto(texto)
        if texto == "/gm heal":
            self._log.adicionar(self._linha)


def _executar_recusa(
    *, linha: str, salvar: bool, svg: list[str]
) -> tuple[bool, TelaFalsa, EntradaRecusaFalsa]:
    log = LogServidorFalso()
    entrada = EntradaRecusaFalsa(log, linha)
    tela = TelaFalsa()
    ok = executar_acao_gm_recusa(
        log_canal=log,
        janela=JanelaFalsa(),
        entrada=entrada,
        tela=tela,
        arquivos=ArquivosFalsas(),
        relogio=RelogioFalso(),
        handle=10,
        sessao_servidor=7,
        ev_dir=Path("ev"),
        salvar=salvar,
        svg=svg,
    )
    return ok, tela, entrada


def test_acao_gm_recusa_confirma_flag_desligada() -> None:
    svg: list[str] = []
    ok, tela, entrada = _executar_recusa(
        linha=(
            "server-canal-1-1  | level=info event=login result=gm_recusado "
            "sessao=7 motivo=flag_desligada"
        ),
        salvar=True,
        svg=svg,
    )
    assert ok
    assert entrada.textos == ["/gm heal"]
    assert "gm_recusa_motivo='flag_desligada'" in svg
    assert "gm_recusa_tela='06-gm-recusa.png'" in svg
    assert [caminho.name for caminho, _ in tela.salvos] == ["06-gm-recusa.png"]


def test_acao_gm_recusa_confirma_sem_permissao() -> None:
    svg: list[str] = []
    ok, _, _ = _executar_recusa(
        linha=(
            "server-canal-1-1  | level=info event=login result=gm_recusado "
            "sessao=7 conta=2 personagem=1 motivo=sem_permissao"
        ),
        salvar=False,
        svg=svg,
    )
    assert ok
    assert "gm_recusa_motivo='sem_permissao'" in svg
    assert "gm_recusa_ok=True" in svg


def test_acao_gm_recusa_falha_sem_linha() -> None:
    svg: list[str] = []
    log = LogServidorFalso()
    ok = executar_acao_gm_recusa(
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
    assert "gm_recusa_ok=False" in svg
    assert "gm_recusa_motivo='sem confirmacao no log'" in svg
