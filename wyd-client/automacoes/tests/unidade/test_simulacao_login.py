from pathlib import Path

from wyd_automacao.adaptadores.simulacao_login import SimuladorLogin
from wyd_automacao.dominio.casos_login import CASOS_POR_ID
from wyd_automacao.dominio.coordenadas import (
    C_CAMPO_ID,
    C_CAMPO_SENHA,
    C_CANCELAR_DIALOGO,
    C_VOLTAR_INFERIOR,
)
from wyd_automacao.dominio.login import Credenciais, LayoutPin, ResultadoParada
from wyd_automacao.dominio.resultado import StatusTeste


def test_simulador_cobre_estado_de_tela_e_evidencias(tmp_path: Path) -> None:
    sim = SimuladorLogin(evidencias_dir=str(tmp_path), credenciais=Credenciais("u", "s", "1234"))
    assert sim.agora_utc() == "2026-12-24T12:00:00.000Z"
    assert sim.salvar_tela("tela") == str(tmp_path / "tela.png")
    assert sim.caminho_evidencia("ficha.md") == str(tmp_path / "ficha.md")
    sim.focar()
    sim.clicar(1, 2)
    assert sim.ler_layout_pin().total < 10
    layout = sim.abrir_contexto_pin("pin", "ev")
    assert layout.completo
    sim.enviar_pin("0345", layout)
    sim.clicar(476, 381)
    assert "reason=pin_incorreto" in " ".join(sim.linhas_servidor())
    sim.enviar_pin("1234", layout)
    sim.clicar(476, 381)
    assert "mode=conferido change=0" in " ".join(sim.linhas_servidor())
    sim.enviar_pin("2345", layout)
    sim.clicar(476, 381)
    sim.enviar_pin("9999", layout)
    sim.clicar(476, 381)
    assert "reason=pin_incorreto" in sim.linhas_servidor()[-1]
    parada = sim.encerrar_sessao("stop")
    assert parada.motivo == "stop"
    assert parada.ok()
    assert sim.credenciais().pin == "1234"


def test_simulador_executa_todos_os_casos_com_observacoes_explicitas(tmp_path: Path) -> None:
    sim = SimuladorLogin(evidencias_dir=str(tmp_path))
    status = {
        caso.id: sim.executar(caso).status for caso in CASOS_POR_ID.values() if not caso.troca_pin
    }
    assert status["LOG-04"] is StatusTeste.NAO_EXECUTADO
    assert status["LOG-08"] is StatusTeste.LIMITE
    assert status["LOG-12"] is StatusTeste.LIMITE
    assert status["UI-TEC"] is StatusTeste.PASSOU
    observacao = sim.executar(CASOS_POR_ID["SEL-01"])
    assert "OCR='Servidor WYD Canal WYD-1 WYD-2 Conectar Fechar'" in observacao.observado
    assert "canal=True wyd1=True wyd2=True conectar=True fechar=True" in observacao.observado
    assert "simulado" not in observacao.observado
    assert observacao.evidencia.endswith("sel-01.png")


def test_sem_ocr_de_mensagem_falha_validacoes_e_mantem_recuo_limite(tmp_path: Path) -> None:
    class OcrSemMensagem(SimuladorLogin):
        def ler_texto(self, regiao: str) -> str:
            if regiao == "mensagem":
                return ""
            return super().ler_texto(regiao)

    sim = OcrSemMensagem(evidencias_dir=str(tmp_path))
    log05 = sim.executar(CASOS_POR_ID["LOG-05"])
    assert log05.status is StatusTeste.FALHOU
    assert "OCR vazio" in log05.observado
    assert sim.executar(CASOS_POR_ID["LOG-13"]).status is StatusTeste.FALHOU
    assert sim.executar(CASOS_POR_ID["REC-01A"]).status is StatusTeste.FALHOU
    rec_b = sim.executar(CASOS_POR_ID["REC-01B"])
    assert rec_b.status is StatusTeste.LIMITE
    assert "sem mensagem" in rec_b.observado


def test_sem_ocr_de_dialogo_falha_casos_de_dialogo(tmp_path: Path) -> None:
    class SemDialogo(SimuladorLogin):
        def ler_texto(self, regiao: str) -> str:
            if regiao == "dialogo":
                return ""
            return super().ler_texto(regiao)

    sim = SemDialogo(evidencias_dir=str(tmp_path))
    for caso_id in (
        "LOG-02A",
        "LOG-03",
        "LOG-04",
        "LOG-14",
        "SEL-03",
        "PIN-03",
        "PIN-08",
        "CHAR-04",
    ):
        assert sim.executar(CASOS_POR_ID[caso_id]).status is StatusTeste.FALHOU
    assert sim.executar(CASOS_POR_ID["LOG-03"]).observado == "OCR=''"


def test_sem_log_do_servidor_falha_casos_que_dependem_do_log(tmp_path: Path) -> None:
    class SemLog(SimuladorLogin):
        def linhas_servidor(self) -> tuple[str, ...]:
            return ()

    sim = SemLog(evidencias_dir=str(tmp_path))
    for caso_id in (
        "REC-01S",
        "REC-03S",
        "PIN-04",
        "PIN-05",
        "PIN-06",
        "CHAR-03",
        "CRI-04",
        "CRI-05",
    ):
        assert sim.executar(CASOS_POR_ID[caso_id]).status is StatusTeste.FALHOU
    assert sim.executar(CASOS_POR_ID["CHAR-03"]).observado == "em_cena=False slot=None"


def test_layout_de_pin_incompleto_falha_condicoes_de_pin(tmp_path: Path) -> None:
    class LayoutIncompleto(SimuladorLogin):
        def ler_layout_pin(self) -> LayoutPin:
            return LayoutPin("123", "45")

    sim = LayoutIncompleto(evidencias_dir=str(tmp_path))
    pin01 = sim.executar(CASOS_POR_ID["PIN-01"])
    assert pin01.status is StatusTeste.FALHOU
    assert "lidos=5 linhas=3+2" in pin01.observado
    for caso_id in ("PIN-04", "PIN-05", "PIN-06", "CHAR-01", "CRI-01"):
        assert sim.executar(CASOS_POR_ID[caso_id]).status is StatusTeste.FALHOU


def test_clique_ou_enter_ignorados_mudam_o_status(tmp_path: Path) -> None:
    class CliqueIgnorado(SimuladorLogin):
        def clicar(self, x: int, y: int) -> None:
            _ = (x, y)

    sem_clique = CliqueIgnorado(evidencias_dir=str(tmp_path))
    assert sem_clique.executar(CASOS_POR_ID["SEL-01"]).status is StatusTeste.FALHOU
    assert sem_clique.executar(CASOS_POR_ID["LOG-06"]).status is StatusTeste.FALHOU
    assert sem_clique.executar(CASOS_POR_ID["REC-01A"]).status is StatusTeste.FALHOU
    assert sem_clique.executar(CASOS_POR_ID["PIN-07"]).status is StatusTeste.FALHOU

    class EnterIgnorado(SimuladorLogin):
        def pressionar_enter(self) -> None:
            return

    sem_enter = EnterIgnorado(evidencias_dir=str(tmp_path))
    assert sem_enter.executar(CASOS_POR_ID["LOG-13"]).status is StatusTeste.FALHOU
    assert sem_enter.executar(CASOS_POR_ID["LOG-05"]).status is StatusTeste.PASSOU


def test_casos_nao_mascaram_campo_nao_digitado_ou_dialogo_aberto(tmp_path: Path) -> None:
    class SemTextoNoId(SimuladorLogin):
        def digitar_campo(self, x: int, y: int, texto: str) -> None:
            if (x, y) != C_CAMPO_ID:
                super().digitar_campo(x, y, texto)

    log06 = SemTextoNoId(evidencias_dir=str(tmp_path)).executar(CASOS_POR_ID["LOG-06"])
    assert log06.status is StatusTeste.FALHOU
    assert "campo_id=''" in log06.observado

    class SemTextoNaSenha(SimuladorLogin):
        def digitar_campo(self, x: int, y: int, texto: str) -> None:
            if (x, y) != C_CAMPO_SENHA:
                super().digitar_campo(x, y, texto)

    log10 = SemTextoNaSenha(evidencias_dir=str(tmp_path)).executar(CASOS_POR_ID["LOG-10"])
    assert log10.status is StatusTeste.FALHOU
    assert "asteriscos=0" in log10.observado

    class IgnoraCancelarDialogo(SimuladorLogin):
        def clicar(self, x: int, y: int) -> None:
            if (x, y) != C_CANCELAR_DIALOGO:
                super().clicar(x, y)

    sem_cancelar = IgnoraCancelarDialogo(evidencias_dir=str(tmp_path))
    for caso_id in ("PIN-03", "SEL-03"):
        resultado = sem_cancelar.executar(CASOS_POR_ID[caso_id])
        assert resultado.status is StatusTeste.FALHOU
        assert "dialogo_fechado=False" in resultado.observado


def test_cri03_exige_volta_para_selecao_de_personagem(tmp_path: Path) -> None:
    class IgnoraPrimeiroVoltar(SimuladorLogin):
        def __init__(self) -> None:
            super().__init__(evidencias_dir=str(tmp_path))
            self.ignorar = True

        def clicar(self, x: int, y: int) -> None:
            if (x, y) == C_VOLTAR_INFERIOR and self.ignorar:
                self.ignorar = False
                return
            super().clicar(x, y)

    resultado = IgnoraPrimeiroVoltar().executar(CASOS_POR_ID["CRI-03"])
    assert resultado.status is StatusTeste.FALHOU
    assert "voltou=False" in resultado.observado


def test_truncamento_ausente_muda_log07_log08_log11_log12(tmp_path: Path) -> None:
    class SemTruncamento(SimuladorLogin):
        def ler_texto(self, regiao: str) -> str:
            if regiao == "campo_id":
                return "abcdefghijklmnopq"
            if regiao == "campo_senha":
                return "*" * 13
            return super().ler_texto(regiao)

    sim = SemTruncamento(evidencias_dir=str(tmp_path))
    for caso_id in ("LOG-07", "LOG-08", "LOG-11", "LOG-12"):
        assert sim.executar(CASOS_POR_ID[caso_id]).status is StatusTeste.FALHOU


def test_processo_visual_persistencia_e_tec_derivam_do_duble(tmp_path: Path) -> None:
    class ProcessoPreso(SimuladorLogin):
        def processo_wyd_ativo(self) -> bool:
            return True

    preso = ProcessoPreso(evidencias_dir=str(tmp_path))
    assert preso.executar(CASOS_POR_ID["SEL-03"]).status is StatusTeste.PASSOU
    assert preso.executar(CASOS_POR_ID["SEL-04"]).status is StatusTeste.FALHOU

    class SemVisual(SimuladorLogin):
        def metricas_visuais(self) -> tuple[float, float, int, float]:
            return (0.0, 0.0, 0, 0.0)

    sem_visual = SemVisual(evidencias_dir=str(tmp_path))
    mundo = sem_visual.executar(CASOS_POR_ID["MUNDO-01"])
    assert mundo.status is StatusTeste.FALHOU
    assert "visual=False" in mundo.observado
    assert sem_visual.executar(CASOS_POR_ID["CHAR-03"]).status is StatusTeste.PASSOU

    class SemPersistencia(SimuladorLogin):
        def contar_personagens(self, nome: str, *, vivos: bool = True) -> int:
            _ = (nome, vivos)
            return 0

    sem_db = SemPersistencia(evidencias_dir=str(tmp_path))
    assert sem_db.executar(CASOS_POR_ID["CRI-04"]).status is StatusTeste.FALHOU
    assert sem_db.executar(CASOS_POR_ID["CRI-05"]).status is StatusTeste.FALHOU

    class TecFalha(SimuladorLogin):
        def encerrar_sessao(self, motivo: str) -> ResultadoParada:
            return ResultadoParada(restore_exit=1, motivo=motivo or "stop")

    tec = TecFalha(evidencias_dir=str(tmp_path))
    for caso_id in ("UI-TEC", "REC-01TEC", "PIN-TEC"):
        resultado = tec.executar(CASOS_POR_ID[caso_id])
        assert resultado.status is StatusTeste.FALHOU
        assert "restore=1" in resultado.observado


def test_tec_usa_motivo_e_completa_do_legado(tmp_path: Path) -> None:
    sim = SimuladorLogin(evidencias_dir=str(tmp_path))
    esperados = {
        "PIN-TEC": ("peer_eof", False),
        "PIN-SEL-TEC": ("stop", True),
        "CRI-TEC": ("stop", True),
        "UI-TEC": ("stop", False),
    }
    for caso_id, (motivo, completa) in esperados.items():
        observacao = sim.executar(CASOS_POR_ID[caso_id])
        assert observacao.status is StatusTeste.PASSOU
        assert f"completa={completa} motivo={motivo}" in observacao.observado

    class MotivoErrado(SimuladorLogin):
        def encerrar_sessao(self, motivo: str) -> ResultadoParada:
            _ = motivo
            return ResultadoParada(motivo="stop")

    errado = MotivoErrado(evidencias_dir=str(tmp_path))
    assert errado.executar(CASOS_POR_ID["PIN-TEC"]).status is StatusTeste.FALHOU
    assert errado.executar(CASOS_POR_ID["UI-TEC"]).status is StatusTeste.PASSOU

    class SemCompleta(SimuladorLogin):
        def marcar_sessao_completa(self) -> None:
            return

    sem_completa = SemCompleta(evidencias_dir=str(tmp_path))
    assert sem_completa.executar(CASOS_POR_ID["PIN-SEL-TEC"]).status is StatusTeste.FALHOU
    assert sem_completa.executar(CASOS_POR_ID["CRI-TEC"]).status is StatusTeste.FALHOU


def test_simulador_default_usa_credenciais_sinteticas() -> None:
    sim = SimuladorLogin()
    cred = sim.credenciais()
    assert cred.usuario == "usuario-simulado"
    assert cred.pin == "1234"
    sim.preparar(atraso_ms=10, evidencia_dir=str(Path("ev")))
    assert sim.metricas().total_ms == 0
    assert sim.enviar_pin("1234", LayoutPin("12345", "67890")) is None
