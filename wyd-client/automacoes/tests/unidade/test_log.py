from collections.abc import Mapping
from pathlib import Path

from hypothesis import given
from hypothesis import strategies as st

from wyd_automacao.dominio.log import (
    EventoCaptura,
    RegistroLog,
    ler_eventos_jsonl,
    ler_registros,
    linhas_com_falhas_construcao,
    linhas_desde,
    linhas_falha_visibilidade,
    resumir_linhas,
    slot_em_cena,
    tem_em_cena,
    tem_evento,
    tem_pin_ok,
    tem_pin_recusado,
    tem_recusa,
    tem_status_proxying,
    tem_tolerado,
)

FIXTURES = Path(__file__).resolve().parents[1] / "fixtures"


def _linhas(nome: str) -> tuple[str, ...]:
    return tuple((FIXTURES / nome).read_text(encoding="utf-8").splitlines())


def test_registro_log_extrai_campos_e_inteiros() -> None:
    registro = RegistroLog.de_linha(
        "2026-12-23 INFO concedeu result=passo sessao=268 pos_x=-1 extra=1 result=outro"
    )
    assert registro.campos["result"] == "passo"
    assert registro.campos["sessao"] == "268"
    assert registro.resultado == "passo"
    assert registro.evento == ""
    assert registro.campo("ausente", "padrao") == "padrao"
    assert registro.inteiro("pos_x") == -1
    assert registro.inteiro("ausente") is None
    assert registro.inteiro("ausente", 7) == 7
    assert registro.inteiro("sessao", 99) == 268
    assert RegistroLog.de_linha("result=x abc=1").inteiro("abc") == 1
    assert RegistroLog.de_linha("abc=xyz").inteiro("abc", 5) == 5
    assert RegistroLog.de_linha("texto sem campos").campos == {}
    cru = RegistroLog.de_linha("level=info event=pin result=ok account=teste01 mode=conferido")
    assert cru.evento == "pin" and cru.resultado == "ok"
    assert RegistroLog.de_linha("change=0\r").inteiro("change") == 0


def test_ler_registros_ignora_linhas_vazias() -> None:
    registros = ler_registros((*_linhas("log-servidor-20261221.log"), "", "   "))
    assert len(registros) == 8
    assert registros[0].evento == "pin"
    assert registros[0].resultado == "refused"
    assert registros[2].resultado == "aceito"


def test_predicados_pin_e_recusa_20261221() -> None:
    linhas = _linhas("log-servidor-20261221.log")
    assert tem_pin_recusado(linhas)
    assert tem_pin_recusado(linhas, motivo="pin_incorreto")
    assert not tem_pin_recusado(linhas, motivo="outro")
    assert tem_pin_ok(linhas)
    assert tem_recusa(linhas, "conta_inexistente")
    assert tem_recusa(linhas, "senha_incorreta")
    assert tem_recusa(linhas)
    assert tem_recusa(["INFO result=recusado account=teste01"])
    assert not tem_recusa(["INFO result=recusado account=teste01"], "conta_inexistente")
    assert not tem_recusa(linhas, "pin_incorreto")
    assert not tem_pin_ok(linhas, modos=("alterado",), change=1)


def test_predicados_pin_e_web_20261223() -> None:
    linhas = _linhas("log-servidor-20261223.log")
    assert tem_pin_ok(linhas)
    assert tem_pin_ok(linhas, modos=("conferido",), change=0)
    assert not tem_pin_ok(linhas, modos=("cadastrado",), change=0)
    assert not tem_pin_ok(linhas, change=1)
    assert tem_tolerado(_linhas("log-servidor-20261221.log"), camada="selecao", size=16)
    assert not tem_tolerado(linhas, camada="selecao", size=16)
    assert tem_em_cena(linhas)
    assert tem_em_cena(linhas, slot=0)
    assert not tem_em_cena(linhas, slot=2)
    assert slot_em_cena(linhas) == 0


def test_predicados_de_pin_edge_cases() -> None:
    assert not tem_pin_ok(["event=pin result=ok mode=conferido change=0"])
    assert tem_pin_ok(
        ["event=pin result=ok account=teste01 mode=alterado change=1"],
        modos=("alterado",),
        change=1,
    )
    assert not tem_pin_ok(["event=pin result=refused account=teste01 mode=conferido change=0"])
    assert not tem_pin_recusado(["event=pin result=refused reason=pin_incorreto"])
    assert not tem_pin_recusado(["event=pin result=ok account=teste01 reason=pin_incorreto"])
    assert not tem_em_cena(["result=passo slot=0"])
    assert slot_em_cena(["result=em_cena sessao=1"]) is None
    assert slot_em_cena(["result=em_cena sessao=1 slot=x", "result=em_cena sessao=2 slot=3"]) == 3
    assert not tem_tolerado(["result=tolerado camada=selecao size=x"], camada="selecao", size=16)
    assert not tem_tolerado(["result=tolerado camada=outra size=16"], camada="selecao", size=16)


def test_linhas_desde_e_resumo() -> None:
    linhas = ("a=", "b=", "c=")
    fatia = linhas_desde(linhas, 1)
    assert (fatia.total, fatia.linhas) == (3, ("b=", "c="))
    assert linhas_desde(linhas, 0).linhas == linhas
    assert linhas_desde(linhas, -5).linhas == linhas
    assert linhas_desde(linhas, 99).linhas == ()
    assert linhas_desde(()).total == 0

    assert resumir_linhas([]) == "(sem linhas)"
    assert resumir_linhas(["", ""]) == "(sem linhas)"
    assert resumir_linhas(linhas, max_linhas=0) == "(sem linhas)"
    assert resumir_linhas(linhas, max_linhas=2) == "b= | c="
    assert resumir_linhas(["x" * 10], limite=5) == "xxxxx..."
    assert resumir_linhas(["curta"], limite=700) == "curta"


def test_falhas_visibilidade_e_construcao() -> None:
    linhas = (
        "INFO result=visibilidade sessao=1 acoes=2 remocoes=1 criacoes=1 falhas_construcao=0",
        "INFO result=visibilidade_entrega_falhou sessao=1 falhas_entrega=2 erro=x",
        "INFO result=visibilidade_construcao_falhou erro=criar_mob_ausente",
        "INFO result=visibilidade_mover sessao=1 criacoes=2 falhas_construcao=2",
        "INFO result=outro falhas_construcao=1",
        "INFO result=visibilidade falhas_construcao=x",
    )
    falhas = linhas_falha_visibilidade(linhas)
    assert len(falhas) == 2
    assert "visibilidade_entrega_falhou" in falhas[0]
    assert "visibilidade_construcao_falhou" in falhas[1]
    construcao = linhas_com_falhas_construcao(linhas)
    assert len(construcao) == 2
    assert construcao[0].endswith("falhas_construcao=2")
    assert construcao[1].endswith("falhas_construcao=1")


def test_eventos_jsonl_20261221() -> None:
    recusa = ler_eventos_jsonl(
        (FIXTURES / "events-recusa-conta-20261221.jsonl").read_text(encoding="utf-8")
    )
    assert tem_evento(recusa, "ready")
    assert tem_evento(recusa, "closed")
    assert tem_evento(recusa, "status")
    assert not tem_status_proxying(recusa)
    assert recusa[0].dados["listen"] == "127.0.0.1:8281"
    assert recusa[0].dados["session_id"] == "recusa-conta-001025"
    assert recusa[1].nome == "capture_start"
    assert recusa[2].estado == "closed"
    assert recusa[-1].completo is False
    assert recusa[-1].motivo == "stop"

    pin = ler_eventos_jsonl((FIXTURES / "events-pin-20261221.jsonl").read_text(encoding="utf-8"))
    assert tem_status_proxying(pin)
    assert tem_evento(pin, "marked")
    assert pin[-1].completo is True


def test_eventos_jsonl_ignora_linhas_invalidas() -> None:
    texto = '\n{invalido}\n{"sem":"evento"}\n{"event":"ready"}\n'
    eventos = ler_eventos_jsonl(texto)
    assert len(eventos) == 1
    assert eventos[0] == EventoCaptura(event="ready")
    assert eventos[0].dados == {}
    assert ler_eventos_jsonl('\ufeff{"event":"ready"}\n')[0].evento == "ready"


@given(st.text(max_size=200))
def test_ler_registros_tolera_texto_arbitrario(texto: str) -> None:
    registros = ler_registros(texto.splitlines())
    assert all(isinstance(registro.campos, Mapping) for registro in registros)
