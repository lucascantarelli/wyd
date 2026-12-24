from pathlib import Path

from wyd_automacao.adaptadores.simulacao_login import SimuladorLogin
from wyd_automacao.aplicacao.login import (
    enviar_credenciais,
    esperar_char_selection,
    executar_troca_e_restauracao,
    trocar_pin,
)
from wyd_automacao.dominio.login import Credenciais, LayoutPin
from wyd_automacao.dominio.resultado import StatusTeste


def test_enviar_credenciais_sem_atraso_nao_repete_clique(tmp_path: Path) -> None:
    sim = SimuladorLogin(evidencias_dir=str(tmp_path))
    sim.preparar(atraso_ms=0, evidencia_dir=str(tmp_path / "controle"))
    assert enviar_credenciais(sim, sim, usuario="u", senha="s")
    metricas = sim.metricas()
    assert metricas.marcas == (("credencial-enviada", 0),)
    assert len(metricas.envios_ms) == 1
    assert metricas.cliques == ()
    assert metricas.focos == 1
    assert metricas.total_ms == 0


def test_enviar_credenciais_com_atraso_curto_aguarda_sem_retry(tmp_path: Path) -> None:
    sim = SimuladorLogin(evidencias_dir=str(tmp_path))
    sim.preparar(atraso_ms=300, evidencia_dir=str(tmp_path / "controle"))
    assert enviar_credenciais(sim, sim)
    metricas = sim.metricas()
    assert [nome for nome, _ in metricas.marcas] == ["credencial-enviada"]
    assert len(metricas.envios_ms) == 1
    assert metricas.cliques == ()
    assert metricas.total_ms == 300


def test_enviar_credenciais_com_atraso_longo_repete_so_clique(tmp_path: Path) -> None:
    sim = SimuladorLogin(evidencias_dir=str(tmp_path))
    sim.preparar(atraso_ms=3000, evidencia_dir=str(tmp_path / "atraso"))
    assert enviar_credenciais(sim, sim)
    metricas = sim.metricas()
    assert [nome for nome, _ in metricas.marcas] == [
        "credencial-enviada",
        "login-clique-repetido",
    ]
    assert len(metricas.envios_ms) == 1
    assert metricas.cliques == ((357, 330, 2000),)
    assert metricas.focos == 2
    assert metricas.total_ms == 3000


def test_enviar_credenciais_sem_proxying_retorna_falso(tmp_path: Path) -> None:
    sim = SimuladorLogin(evidencias_dir=str(tmp_path))
    sim.preparar(atraso_ms=10000, evidencia_dir=str(tmp_path / "sem"))
    assert not enviar_credenciais(sim, sim, usuario="u", senha="s")
    metricas = sim.metricas()
    assert len(metricas.cliques) == 1
    assert len(metricas.envios_ms) == 1


def test_enviar_credenciais_usa_credenciais_da_interface() -> None:
    class Registro(SimuladorLogin):
        def __init__(self) -> None:
            super().__init__(credenciais=Credenciais("alice", "segredo-sintetico", "1234"))
            self.chamada: tuple[str, str] | None = None

        def enviar_login(self, usuario: str, senha: str) -> None:
            self.chamada = (usuario, senha)
            super().enviar_login(usuario, senha)

    sim = Registro()
    sim.preparar(atraso_ms=0, evidencia_dir=str(Path("ev")))
    assert enviar_credenciais(sim, sim)
    assert sim.chamada == ("alice", "segredo-sintetico")


def test_trocar_pin_sucesso_em_tres_telas(tmp_path: Path) -> None:
    sim = SimuladorLogin(evidencias_dir=str(tmp_path))
    resultado = trocar_pin(
        sim,
        sim,
        sessao="pin-troca",
        prefixo="troca",
        id_teste="PIN-09",
        nome_teste="Troca",
        esperado="Alterar nas tres telas",
        pin_atual="1234",
        pin_novo="2345",
        id_tec="PIN-TROCA-TEC",
    )
    assert resultado.novo_ativo
    ids = [item.id for item in resultado.resultados]
    assert ids == ["PIN-09", "PIN-TROCA-TEC"]
    assert all(item.status is StatusTeste.PASSOU for item in resultado.resultados)
    observado = resultado.resultados[0].observado
    assert "Alterar_1_change0=True" in observado
    assert "Alterar_2_sem_frame=True" in observado
    assert "Alterar_3_change1=True" in observado
    assert "selecao_abriu=True" in observado
    assert "1234" not in observado
    assert "2345" not in observado
    assert sim.credenciais().pin == "2345"


def test_trocar_pin_com_pin_atual_errado_falha_mas_encerra(tmp_path: Path) -> None:
    sim = SimuladorLogin(evidencias_dir=str(tmp_path))
    resultado = trocar_pin(
        sim,
        sim,
        sessao="pin-troca",
        prefixo="troca",
        id_teste="PIN-09",
        nome_teste="Troca",
        esperado="Alterar",
        pin_atual="0000",
        pin_novo="2345",
        id_tec="PIN-TROCA-TEC",
    )
    assert not resultado.novo_ativo
    assert [item.id for item in resultado.resultados] == ["PIN-09", "PIN-TROCA-TEC"]
    assert resultado.resultados[0].status is StatusTeste.FALHOU
    assert resultado.resultados[1].status is StatusTeste.PASSOU
    assert sim.credenciais().pin == "1234"


def test_trocar_pin_erro_antes_de_abrir_nao_gera_tec() -> None:
    class SemContexto(SimuladorLogin):
        def abrir_contexto_pin(self, nome: str, evidencia: str) -> LayoutPin:
            _ = (nome, evidencia)
            raise RuntimeError("processo nao apareceu")

    sim = SemContexto()
    resultado = trocar_pin(
        sim,
        sim,
        sessao="pin-troca",
        prefixo="troca",
        id_teste="PIN-09",
        nome_teste="Troca",
        esperado="Alterar",
        pin_atual="1234",
        pin_novo="2345",
        id_tec="PIN-TROCA-TEC",
    )
    assert not resultado.novo_ativo
    assert [item.id for item in resultado.resultados] == ["PIN-09-ERRO"]
    assert resultado.resultados[0].status is StatusTeste.FALHOU
    assert "processo nao apareceu" in resultado.resultados[0].observado


def test_trocar_pin_erro_com_contexto_aberto_gera_tec(tmp_path: Path) -> None:
    class FalhaAoDigitar(SimuladorLogin):
        def enviar_pin(self, pin: str, layout: LayoutPin) -> None:
            _ = (pin, layout)
            raise RuntimeError("falha de entrada")

    sim = FalhaAoDigitar(evidencias_dir=str(tmp_path))
    resultado = trocar_pin(
        sim,
        sim,
        sessao="pin-troca",
        prefixo="troca",
        id_teste="PIN-09",
        nome_teste="Troca",
        esperado="Alterar",
        pin_atual="1234",
        pin_novo="2345",
        id_tec="PIN-TROCA-TEC",
    )
    assert [item.id for item in resultado.resultados] == ["PIN-09-ERRO", "PIN-TROCA-TEC"]
    assert resultado.resultados[1].status is StatusTeste.PASSOU


def test_trocar_pin_falha_no_encerramento_reporta_tec(tmp_path: Path) -> None:
    class FalhaTec(SimuladorLogin):
        def encerrar_sessao(self, motivo: str) -> object:
            _ = motivo
            raise RuntimeError("restore falhou")

    sim = FalhaTec(evidencias_dir=str(tmp_path))
    resultado = trocar_pin(
        sim,
        sim,
        sessao="pin-troca",
        prefixo="troca",
        id_teste="PIN-09",
        nome_teste="Troca",
        esperado="Alterar",
        pin_atual="1234",
        pin_novo="2345",
        id_tec="PIN-TROCA-TEC",
    )
    assert resultado.resultados[0].status is StatusTeste.PASSOU
    assert resultado.resultados[1].status is StatusTeste.FALHOU
    assert resultado.resultados[1].id == "PIN-TROCA-TEC"
    assert "restore falhou" in resultado.resultados[1].observado


def test_troca_e_restauracao_preserva_pin_original(tmp_path: Path) -> None:
    sim = SimuladorLogin(evidencias_dir=str(tmp_path))
    resultados = executar_troca_e_restauracao(sim, sim)
    assert [item.id for item in resultados] == [
        "PIN-09",
        "PIN-TROCA-TEC",
        "PIN-10",
        "PIN-REST-TEC",
    ]
    assert all(item.status is StatusTeste.PASSOU for item in resultados)
    assert sim.credenciais().pin == "1234"


def test_troca_e_restauracao_restaura_quando_troca_falha(tmp_path: Path) -> None:
    class IgnoraPrimeiroAlterar(SimuladorLogin):
        def __init__(self, **kwargs: object) -> None:
            super().__init__(**kwargs)  # type: ignore[arg-type]
            self.aberturas = 0

        def abrir_contexto_pin(self, nome: str, evidencia: str) -> LayoutPin:
            self.aberturas += 1
            return super().abrir_contexto_pin(nome, evidencia)

        def clicar(self, x: int, y: int) -> None:
            if self.aberturas == 1 and x == 476 and y == 381:
                self.focar()
                return
            super().clicar(x, y)

    sim = IgnoraPrimeiroAlterar(evidencias_dir=str(tmp_path))
    resultados = executar_troca_e_restauracao(sim, sim)
    assert [item.id for item in resultados] == [
        "PIN-09",
        "PIN-TROCA-TEC",
        "PIN-10",
        "PIN-REST-TEC",
    ]
    assert [item.status for item in resultados] == [
        StatusTeste.FALHOU,
        StatusTeste.PASSOU,
        StatusTeste.PASSOU,
        StatusTeste.PASSOU,
    ]
    assert sim.credenciais().pin == "1234"


def test_troca_recusa_pin_fora_da_politica() -> None:
    sim = SimuladorLogin(credenciais=Credenciais("u", "s", "12"))
    resultados = executar_troca_e_restauracao(sim, sim)
    assert [item.id for item in resultados] == ["PIN-TROCA-ERRO"]
    assert resultados[0].status is StatusTeste.FALHOU


def test_esperar_char_selection_retorna_falso_sem_sair_do_pin() -> None:
    class SemSelecao(SimuladorLogin):
        def ler_layout_pin(self) -> LayoutPin:
            return LayoutPin("12345", "67890")

    sim = SemSelecao()
    assert not esperar_char_selection(sim, sim, timeout=0.6, intervalo=0.3)


def test_esperar_char_selection_usa_timeout_padrao_de_cinco_segundos() -> None:
    class SelecaoApos4s(SimuladorLogin):
        def __init__(self) -> None:
            super().__init__()
            self.ms = 0

        def dormir(self, segundos: float) -> None:
            self.ms += round(segundos * 1000)

        def ler_layout_pin(self) -> LayoutPin:
            if self.ms >= 4200:
                return LayoutPin("123", "45")
            return LayoutPin("12345", "67890")

    sim = SelecaoApos4s()
    assert esperar_char_selection(sim, sim)
    assert sim.ms == 5000
