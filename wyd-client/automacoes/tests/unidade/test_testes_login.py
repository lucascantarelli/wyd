import json
from pathlib import Path

import pytest

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.adaptadores.simulacao_login import SimuladorLogin
from wyd_automacao.aplicacao.testes_login import (
    executar_simulacao_retry,
    executar_suite_login,
)
from wyd_automacao.dominio.casos_login import CasoLogin
from wyd_automacao.dominio.login import ObservacaoCaso
from wyd_automacao.dominio.resultado import StatusTeste

TITULO = "Testes sinteticos do fluxo de login - cliente WYD 7662 (dubles)"


class ExecutorComDesvio:
    def __init__(
        self,
        base: SimuladorLogin,
        *,
        observacoes: dict[str, StatusTeste] | None = None,
        erro_em: str = "",
    ) -> None:
        self.base = base
        self.observacoes = observacoes or {}
        self.erro_em = erro_em

    def executar(self, caso: CasoLogin) -> ObservacaoCaso:
        if caso.id == self.erro_em:
            raise RuntimeError(f"falha sintetica em {caso.id}")
        if caso.id in self.observacoes:
            return ObservacaoCaso(caso.id, "observado de teste", self.observacoes[caso.id])
        return self.base.executar(caso)


def _executar(
    tmp_path: Path,
    *,
    conjunto: str = "todos",
    troca_pin: bool = False,
    executor: object | None = None,
) -> object:
    sim = SimuladorLogin(evidencias_dir=str(tmp_path / "ev"))
    return executar_suite_login(
        interface=sim,
        executor=executor or sim,  # type: ignore[arg-type]
        arquivos=ArquivosSistema(),
        relogio=sim,
        conjunto=conjunto,
        troca_pin=troca_pin,
        saida_dir=tmp_path / "ev",
        titulo=TITULO,
    )


def test_suite_sintetica_completa_tem_contagens_do_legado(tmp_path: Path) -> None:
    resultado = _executar(tmp_path)
    assert len(resultado.resultados) == 52
    assert resultado.resumo.total == 52
    assert resultado.resumo.passou == 49
    assert resultado.resumo.falhou == 0
    assert resultado.resumo.limite == 2
    assert resultado.resumo.bloqueado == 0
    assert resultado.resumo.nao_executado == 1
    assert resultado.resumo.exit_code == 0
    assert resultado.relatorio.exists()
    assert resultado.resultados_json.exists()
    relatorio = resultado.relatorio.read_text(encoding="utf-8")
    assert relatorio.startswith(f"# {TITULO}\n")
    assert "Conjunto: todos | total=52 PASS=49 FALHA=0 LIMITE=2" in relatorio
    assert "| LOG-04 |" in relatorio
    dados = json.loads(resultado.resultados_json.read_text(encoding="utf-8"))
    assert len(dados) == 52
    assert set(dados[0]) == {"Id", "Nome", "Esperado", "Observado", "Status", "Evidencia"}
    por_id = {item["Id"]: item["Status"] for item in dados}
    assert por_id["LOG-04"] == "NAO_EXECUTADO"
    assert por_id["LOG-08"] == "LIMITE"
    assert por_id["LOG-12"] == "LIMITE"


@pytest.mark.parametrize(
    ("conjunto", "total"),
    [("ui", 19), ("recusas", 8), ("pin", 19), ("criacao", 6)],
)
def test_conjuntos_individuais_tem_tamanho_do_legado(
    tmp_path: Path, conjunto: str, total: int
) -> None:
    resultado = _executar(tmp_path, conjunto=conjunto)
    assert resultado.resumo.total == total
    assert resultado.resumo.falhou == 0


def test_troca_pin_em_todos_adiciona_quatro_linhas_e_restaura(tmp_path: Path) -> None:
    sim = SimuladorLogin(evidencias_dir=str(tmp_path / "ev"))
    resultado = executar_suite_login(
        interface=sim,
        executor=sim,
        arquivos=ArquivosSistema(),
        relogio=sim,
        conjunto="todos",
        troca_pin=True,
        saida_dir=tmp_path / "ev",
        titulo=TITULO,
    )
    assert resultado.resumo.total == 56
    ids = [item.id for item in resultado.resultados]
    assert ids.index("PIN-09") < ids.index("PIN-10") < ids.index("CRI-01")
    assert ids.count("PIN-TROCA-TEC") == 1
    assert ids.count("PIN-REST-TEC") == 1
    assert resultado.resumo.falhou == 0
    assert sim.credenciais().pin == "1234"


def test_suite_rejeita_conjunto_invalido_e_troca_pin_fora_do_pin(tmp_path: Path) -> None:
    with pytest.raises(ValueError, match="conjunto deve ser"):
        _executar(tmp_path, conjunto="outro")
    with pytest.raises(ValueError, match="--troca-pin exige"):
        _executar(tmp_path, conjunto="ui", troca_pin=True)


def test_suite_propaga_falha_e_bloqueio_no_codigo_de_saida(tmp_path: Path) -> None:
    sim = SimuladorLogin(evidencias_dir=str(tmp_path / "ev"))
    falha = _executar(
        tmp_path,
        conjunto="ui",
        executor=ExecutorComDesvio(sim, observacoes={"LOG-05": StatusTeste.FALHOU}),
    )
    assert falha.resumo.falhou == 1
    assert falha.resumo.exit_code == 1

    bloqueado = _executar(
        tmp_path,
        conjunto="ui",
        executor=ExecutorComDesvio(sim, observacoes={"SEL-01": StatusTeste.BLOQUEADO}),
    )
    assert bloqueado.resumo.bloqueado == 1
    assert bloqueado.resumo.exit_code == 3


def test_suite_registra_excecao_como_falha(tmp_path: Path) -> None:
    sim = SimuladorLogin(evidencias_dir=str(tmp_path / "ev"))
    resultado = _executar(
        tmp_path,
        conjunto="ui",
        executor=ExecutorComDesvio(sim, erro_em="LOG-05"),
    )
    falhas = [item for item in resultado.resultados if item.status is StatusTeste.FALHOU]
    assert [item.id for item in falhas] == ["LOG-05-ERRO"]
    assert "falha sintetica em LOG-05" in falhas[0].observado

    tec = _executar(
        tmp_path,
        conjunto="ui",
        executor=ExecutorComDesvio(sim, erro_em="UI-TEC"),
    )
    falha_tec = [item for item in tec.resultados if item.status is StatusTeste.FALHOU]
    assert [item.id for item in falha_tec] == ["UI-TEC"]


def test_simulacao_retry_equivalente_aos_dois_cenarios(tmp_path: Path) -> None:
    sim = SimuladorLogin(evidencias_dir=str(tmp_path))
    resultado = executar_simulacao_retry(
        interface=sim,
        relogio=sim,
        cenario=sim,
        arquivos=ArquivosSistema(),
        atraso_ms=3000,
        atraso_controle_ms=300,
        evidencias_dir=tmp_path / "retry",
    )
    assert resultado.ok
    atraso, controle = resultado.cenarios
    assert atraso.nome == "atraso"
    assert atraso.ok
    assert atraso.marcas == ("credencial-enviada", "login-clique-repetido")
    assert atraso.envios == 1
    assert atraso.cliques == 1
    assert (atraso.clique_x, atraso.clique_y) == (357, 330)
    assert atraso.indice_cred < atraso.indice_retry < atraso.indice_proxy
    assert atraso.total_ms == 3000
    assert controle.nome == "controle"
    assert controle.ok
    assert controle.marcas == ("credencial-enviada",)
    assert controle.envios == 1
    assert controle.cliques == 0
    assert (controle.clique_x, controle.clique_y) == (-1, -1)
    assert controle.total_ms == 300
    assert resultado.relatorio.exists()
    assert resultado.resultado_json.exists()
    relatorio = resultado.relatorio.read_text(encoding="utf-8")
    assert "# Checagem focada de retry de login (simulacao de demora)" in relatorio
    assert "- atraso (3000 ms): PASS" in relatorio
    assert "ordem=1/2/3" in relatorio
    assert "- controle (300 ms): PASS" in relatorio
    linha_controle = next(
        linha for linha in relatorio.splitlines() if linha.startswith("- controle")
    )
    assert "clique=" not in linha_controle
    assert "ordem=1/-1/2" in linha_controle
    dados = json.loads(resultado.resultado_json.read_text(encoding="utf-8"))
    assert [item["Cenario"] for item in dados] == ["atraso", "controle"]
    chaves_legado = [
        "Cenario",
        "AtrasoMs",
        "TotalMs",
        "Marcas",
        "MarcasMs",
        "Envios",
        "EnviosMs",
        "Cliques",
        "CliquesMs",
        "CliqueX",
        "CliqueY",
        "Focos",
        "TemCred",
        "TemRetry",
        "TemProxying",
        "IndiceCred",
        "IndiceRetry",
        "IndiceProxy",
        "Eventos",
    ]
    assert all(list(item) == chaves_legado for item in dados)
    assert [item["IndiceCred"] for item in dados] == [1, 1]
    assert [item["IndiceRetry"] for item in dados] == [2, -1]
    assert [item["IndiceProxy"] for item in dados] == [3, 2]
    assert dados[0]["Eventos"][0] == '{"event":"ready","mode":"simulado"}'


def test_simulacao_retry_falha_quando_atraso_nao_dispara_retry(tmp_path: Path) -> None:
    sim = SimuladorLogin(evidencias_dir=str(tmp_path))
    resultado = executar_simulacao_retry(
        interface=sim,
        relogio=sim,
        cenario=sim,
        arquivos=ArquivosSistema(),
        atraso_ms=100,
        atraso_controle_ms=300,
        evidencias_dir=tmp_path / "retry",
    )
    assert not resultado.ok
    assert not resultado.cenarios[0].ok
    assert resultado.cenarios[1].ok
    with pytest.raises(ValueError, match="atraso nao pode ser negativo"):
        executar_simulacao_retry(
            interface=sim,
            relogio=sim,
            cenario=sim,
            arquivos=ArquivosSistema(),
            atraso_ms=-1,
            atraso_controle_ms=300,
            evidencias_dir=tmp_path / "retry",
        )
