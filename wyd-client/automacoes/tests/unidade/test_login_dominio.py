import pytest

from wyd_automacao.dominio.casos_login import (
    CASOS_LOGIN,
    CASOS_POR_ID,
    casos_do_conjunto,
)
from wyd_automacao.dominio.login import (
    ERRO_TROCA_PIN,
    LayoutPin,
    ResultadoCenarioRetry,
    ResultadoParada,
    normalizar_conjunto,
    pin_deslocado,
    quer_conjunto,
    validar_troca_pin,
)


def test_conjuntos_e_troca_pin_validam_como_legado() -> None:
    assert normalizar_conjunto(" PIN ") == "pin"
    assert quer_conjunto("todos", "ui")
    assert quer_conjunto("ui", "ui")
    assert not quer_conjunto("ui", "recusas")
    with pytest.raises(ValueError, match="conjunto deve ser"):
        normalizar_conjunto("outro")
    validar_troca_pin("todos", True)
    validar_troca_pin("pin", True)
    with pytest.raises(ValueError, match=ERRO_TROCA_PIN):
        validar_troca_pin("ui", True)


def test_pin_deslocado_desloca_digitos_e_valida_politica() -> None:
    assert pin_deslocado("1234") == "2345"
    assert pin_deslocado("999999") == "000000"
    for invalido in ("123", "1234567", "12a4", ""):
        with pytest.raises(ValueError, match="4 a 6 digitos"):
            pin_deslocado(invalido)


def test_layout_pin_e_resultado_parada() -> None:
    assert not LayoutPin().completo
    assert LayoutPin("12345", "67890").total == 10
    assert LayoutPin("12345", "67890").completo
    assert not LayoutPin("1234", "67890").completo

    parada = ResultadoParada()
    assert parada.ok()
    assert not parada.ok(verificar_completa=True)
    assert (
        parada.observacao()
        == "completa=False motivo=stop verify=0 restore=0 cliente_restaurado=True"
        " arquivos_originais=True processos_limpos=True"
    )
    completa = ResultadoParada(completa=True, verify_exit=0)
    assert completa.ok(verificar_completa=True)
    quebrada = ResultadoParada(
        motivo="stop",
        restore_exit=1,
        cliente_restaurado=False,
        serverlist_original=False,
        ecap_ativo=True,
    )
    assert not quebrada.ok()
    assert not quebrada.processos_limpos
    assert not quebrada.arquivos_originais


def test_catalogo_tem_as_contagens_do_legado() -> None:
    assert len(CASOS_LOGIN) == 56
    assert len(casos_do_conjunto("ui")) == 19
    assert len(casos_do_conjunto("recusas")) == 8
    assert len(casos_do_conjunto("pin")) == 19
    assert len(casos_do_conjunto("pin", troca_pin=True)) == 23
    assert len(casos_do_conjunto("criacao")) == 6
    assert len(casos_do_conjunto("todos")) == 52
    assert len(casos_do_conjunto("todos", troca_pin=True)) == 56
    assert set(CASOS_POR_ID) == {caso.id for caso in CASOS_LOGIN}


def test_resultado_cenario_retry_formata_linhas() -> None:
    cenario = ResultadoCenarioRetry(
        nome="atraso",
        atraso_ms=3000,
        total_ms=3000,
        ok=True,
        marcas=("credencial-enviada", "login-clique-repetido"),
        marcas_ms=(0, 2000),
        envios=1,
        envios_ms=(0,),
        cliques=1,
        cliques_ms=(2000,),
        clique_x=357,
        clique_y=330,
        focos=2,
        tem_cred=True,
        tem_retry=True,
        tem_proxying=True,
        indice_cred=0,
        indice_retry=1,
        indice_proxy=2,
    )
    assert cenario.linha_relatorio() == (
        "- atraso (3000 ms): PASS marcas=credencial-enviada,login-clique-repetido"
        " marcas_ms=0,2000 envios=1 envios_ms=0 cliques=1 cliques_ms=2000"
        " clique=357,330 proxying=True ordem=0/1/2 total_ms=3000"
    )
    assert cenario.linha_console() == (
        "CENARIO atraso ms=3000 status=PASS"
        " marcas=credencial-enviada,login-clique-repetido envios=1 cliques=1 total_ms=3000"
    )
