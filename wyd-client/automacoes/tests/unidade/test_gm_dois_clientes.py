from __future__ import annotations

from apoio_f5 import EntradaFalsa, JanelaFalsa, RelogioFalso
from apoio_f6 import LogServidorFalso

from wyd_automacao.aplicacao.gm_dois_clientes_acoes import avisar_notice, goto_alvo_b, mover_b
from wyd_automacao.aplicacao.gm_dois_clientes_apoio import DESTINO_B, TEXTO_NOTICE
from wyd_automacao.aplicacao.tempo import RelogioMedido


class EntradaDoisClientesFalsa(EntradaFalsa):
    def __init__(self, log: LogServidorFalso) -> None:
        super().__init__()
        self._log = log

    def enviar_texto(self, texto: str) -> None:
        super().enviar_texto(texto)
        x, y = DESTINO_B
        if texto == f"/gm move {x},{y}":
            self._log.adicionar(
                f"result=gm_comando sessao=11 conta=2 comando=move resultado=ok x={x} y={y}"
            )
        elif texto == f"/gm notice {TEXTO_NOTICE}":
            self._log.adicionar(
                "result=gm_comando sessao=10 conta=2 comando=notice resultado=ok destinos=2"
            )
        elif texto == "/gm goto Sylph":
            self._log.adicionar(
                f"result=gm_comando sessao=10 conta=2 comando=goto resultado=ok x={x} y={y}"
            )


def test_acoes_gm_dois_clientes_confirmam_e_registram_evidencias() -> None:
    log = LogServidorFalso()
    entrada = EntradaDoisClientesFalsa(log)
    cron = RelogioMedido(RelogioFalso())
    svg: list[str] = []
    x, y = DESTINO_B

    ok_move, linha_move = mover_b(
        log_canal=log,
        janela=JanelaFalsa(),
        entrada=entrada,
        cron=cron,
        handle_b=20,
        sessao_b=11,
        svg=svg,
    )
    ok_notice, linha_notice = avisar_notice(
        log_canal=log,
        janela=JanelaFalsa(),
        entrada=entrada,
        cron=cron,
        handle_a=10,
        sessao_a=10,
        svg=svg,
    )
    ok_goto, linha_goto = goto_alvo_b(
        log_canal=log,
        janela=JanelaFalsa(),
        entrada=entrada,
        cron=cron,
        handle_a=10,
        sessao_a=10,
        alvo_b="Sylph",
        svg=svg,
    )

    assert ok_move and ok_notice and ok_goto
    assert "sessao=11" in linha_move
    assert "destinos=2" in linha_notice
    assert "comando=goto resultado=ok" in linha_goto
    assert entrada.textos == [
        f"/gm move {x},{y}",
        f"/gm notice {TEXTO_NOTICE}",
        "/gm goto Sylph",
    ]
    assert f"b_move_comando='/gm move {x},{y}'" in svg
    assert "b_move_ok=True" in svg
    assert "a_notice_ok=True" in svg
    assert "a_goto_ok=True" in svg
    assert any(linha.startswith("b_move_linha='") for linha in svg)
    assert any(linha.startswith("a_notice_linha='") for linha in svg)
    assert any(linha.startswith("a_goto_linha='") for linha in svg)
