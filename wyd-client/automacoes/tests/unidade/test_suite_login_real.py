"""Testes com dubles do executor real da suite de login (`SuiteLoginReal`)."""

from __future__ import annotations

import json
from pathlib import Path

import pytest
from apoio_f5 import EntradaFalsa, ImagemFalsa, JanelaFalsa, RelogioFalso
from apoio_f6 import (
    FICHA_COMPLETA,
    CapturaFalsa,
    CredenciaisFalsas,
    OcrFalso,
    ProcessosComEncerrar,
    cenario_captura,
    imagem_teclado_pin,
)

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.adaptadores.windows.suite_login import SuiteLoginReal, _CtxSuite
from wyd_automacao.dominio.casos_login import CASOS_LOGIN, CASOS_POR_ID, CasoLogin
from wyd_automacao.dominio.coordenadas import (
    C_AREA_SENHA_ALTURA,
    C_AREA_SENHA_LARGURA,
    C_CRIAR_PAINEL,
    C_GRUPO_WYD,
    C_LAUNCHER_JOGAR,
    C_PIN_CONFIRMAR,
)
from wyd_automacao.dominio.criacao_inicial import FICHAS_INICIAIS, FichaInicial
from wyd_automacao.dominio.login import Credenciais
from wyd_automacao.dominio.ocr import REGIOES_OCR, LeituraOcr, RegiaoOcr
from wyd_automacao.dominio.resultado import StatusTeste
from wyd_automacao.dominio.sessao import SessaoCaptura
from wyd_automacao.dominio.tela import metricas_cena

_CHAVES_REGIAO = {(r.x, r.y, r.largura, r.altura): nome for nome, r in REGIOES_OCR.items()}
_CLIQUE_FECHAR = (472, 482)
_CLIQUE_CONFIRMAR = (327, 358)
_CLIQUE_PIN_CANCELAR = (394, 381)
_CLIQUE_PIN_ALTERAR = (476, 381)
_CLIQUE_PERSONAGEM = (654, 404)
_CLIQUE_CONECTAR = (572, 389)

_TODOS_OS_TEXTOS: dict[str, str] = {
    "lista_servidores": "Servidor Canal WYD-1 WYD-2 Conectar Fechar",
    "botoes_selecao": "Conectar Fechar",
    "botoes_selecao_largo": "Conectar Fechar",
    "login": "Login ID Senha Novo ID",
    "dialogo": "Selecionar outro servidor?",
    "mensagem": "ID muito curto.",
    "campo_id": "abcdefghijkl",
    "painel_personagem": "Personagem Classe Voltar Conectar",
    "botao_conectar": "Conectar",
    "botao_voltar": "Voltar",
    "painel_classe": "Novo Personagem Huntress Nome Criar",
    "tela": "Huntress Nome Criar",
    "dialogo_exclusao": "Insira Senha",
}

_TEXTOS_CASO: dict[str, dict[str, str]] = {
    "LOG-03": {"dialogo": "Novo cadastro somente via website. Gostaria de se cadastrar?"},
    "LOG-04": {"dialogo": "Novo cadastro somente via website. Gostaria de se cadastrar?"},
    "LOG-09": {"mensagem": "Senha muito curta."},
    "LOG-10": {"mensagem": "Senha muito curta."},
    "SEL-03": {"dialogo": "Deseja sair do jogo?"},
    "REC-01A": {"mensagem": "Usuário ou senha incorretos."},
    "REC-03A": {"mensagem": "Usuário ou senha incorretos."},
    "REC-01B": {"mensagem": "Falha ao tentar conectar."},
    "REC-03B": {"mensagem": "Falha ao tentar conectar."},
    "CHAR-02": {"painel_personagem": "Personagem Classe Voltar"},
    "CRI-02": {"painel_classe": "Selecao Vazia"},
    "CRI-04": {"tela": "AutoTeste Huntress Nome Criar"},
    "CRI-05": {
        "painel_classe": "AutoTeste Huntress Nome",
        "dialogo": "Deseja realmente excluir",
        "dialogo_exclusao": "Insira Senha",
    },
}

_ESPERADO_STATUS: dict[str, StatusTeste] = {
    "LOG-04": StatusTeste.NAO_EXECUTADO,
    "LOG-08": StatusTeste.LIMITE,
    "LOG-12": StatusTeste.LIMITE,
}


class BancoFalso:
    def __init__(
        self, respostas: list[str] | None = None, *, remanescentes: int | None = 0
    ) -> None:
        self._respostas = list(respostas or ["1"])
        self.consultas: list[str] = []
        self.executados: list[str] = []
        self._remanescentes = remanescentes

    def consultar_texto(self, sql: str) -> str | None:
        self.consultas.append(sql)
        if not self._respostas:
            return None
        return self._respostas.pop(0) if len(self._respostas) > 1 else self._respostas[0]

    def executar(self, sql: str) -> int | None:
        self.executados.append(sql)
        return self._remanescentes


class LogSuite:
    def __init__(self) -> None:
        self.linhas_lista: list[str] = []

    def linhas(self) -> tuple[str, ...]:
        return tuple(self.linhas_lista)

    def adicionar(self, *linhas: str) -> None:
        self.linhas_lista.extend(linhas)


class ProcessosComJanela(ProcessosComEncerrar):
    def __init__(self, janela: JanelaFalsa) -> None:
        super().__init__()
        self._janela = janela

    def iniciar(
        self,
        executavel: Path,
        diretorio: Path,
        *,
        ambiente: dict[str, str] | None = None,
    ) -> int:
        pid = super().iniciar(executavel, diretorio, ambiente=ambiente)
        self._janela.principais[pid] = 9000 + pid
        return pid


def _imagem_cena() -> ImagemFalsa:
    imagem = ImagemFalsa(800, 600)
    for indice in range(64):
        r = (indice % 4) * 64 + 16
        g = ((indice // 4) % 4) * 64 + 16
        b = (indice // 16) * 64 + 16
        imagem.bloco((indice % 8) * 100, (indice // 8) * 75, 100, 75, (r, g, b))
    return imagem


def _imagem_asteriscos(largura: int, altura: int) -> ImagemFalsa:
    imagem = ImagemFalsa(largura, altura)
    for indice in range(10):
        imagem.bloco(4 + indice * 12, 10, 4, 4, (255, 255, 255))
    return imagem


class TelaSuite:
    def __init__(self, estado: dict[str, bool]) -> None:
        self.estado = estado
        self.imagem = imagem_teclado_pin()
        self.regioes: list[tuple[int, int, int, int]] = []
        self.salvos: list[tuple[Path, int]] = []

    def capturar_tela(self) -> ImagemFalsa:
        return self.imagem

    def capturar_regiao(self, x: int, y: int, largura: int, altura: int) -> ImagemFalsa:
        self.regioes.append((x, y, largura, altura))
        if (largura, altura) == (1, 1):
            return ImagemFalsa(1, 1, (255, 255, 255))
        if (largura, altura) == (C_AREA_SENHA_LARGURA, C_AREA_SENHA_ALTURA):
            return _imagem_asteriscos(largura, altura)
        if (largura, altura) == (800, 600):
            return _imagem_cena() if self.estado["conectado"] else ImagemFalsa(800, 600)
        return ImagemFalsa(largura, altura)

    def salvar(self, imagem: ImagemFalsa, caminho: Path, *, escala: int = 1) -> Path:
        self.salvos.append((caminho, escala))
        caminho.parent.mkdir(parents=True, exist_ok=True)
        caminho.write_bytes(b"png")
        return caminho

    def escala_de(self, caminho: Path) -> int:
        for salvo, escala in reversed(self.salvos):
            if salvo == caminho:
                return escala
        raise AssertionError(f"escala nao registrada: {caminho}")


class SuiteMontada:
    def __init__(
        self,
        suite: SuiteLoginReal,
        cenario: object,
        captura: CapturaFalsa,
        banco: BancoFalso,
        log: LogSuite,
        tela: TelaSuite,
        processos: ProcessosComJanela,
        janela: JanelaFalsa,
    ) -> None:
        self.suite = suite
        self.cenario = cenario
        self.captura = captura
        self.banco = banco
        self.log = log
        self.tela = tela
        self.processos = processos
        self.janela = janela


def _chave_regiao(regiao: str | RegiaoOcr) -> str:
    if isinstance(regiao, str):
        return regiao
    return _CHAVES_REGIAO.get((regiao.x, regiao.y, regiao.largura, regiao.altura), "tela")


def _json_banco(ficha: FichaInicial, **extras: object) -> str:
    dados: dict[str, object] = {
        "vivos": 1,
        "classe": ficha.codigo,
        "nivel": 1,
        "exp": 0,
        "ouro": 5_000_000,
        "hp": ficha.hp_max,
        "mp": ficha.mp_max,
        "hp_max": ficha.hp_max,
        "mp_max": ficha.mp_max,
        "ac_base": 4,
        "ac_atual": 4,
        "dano_base": 5,
        "dano_atual": 5,
        "atributos_base": list(ficha.atributos),
        "atributos_atuais": list(ficha.atributos),
        "itens": [list(item) for item in ficha.itens],
    }
    dados.update(extras)
    return json.dumps(dados)


def _montar_suite(
    tmp_path: Path,
    *,
    textos: dict[str, str] | None = None,
    logs_por_clique: dict[tuple[int, int], tuple[str, ...]] | None = None,
    pin_aberto: bool = True,
    fechar_pin_em: set[tuple[int, int]] | None = None,
    abrir_pin_em: set[tuple[int, int]] | None = None,
    respostas_banco: list[str] | None = None,
    remanescentes_autoteste: int | None = 0,
    ficha: str = FICHA_COMPLETA,
    credenciais_admin: Credenciais | None = None,
    classe_painel_dinamica: bool = False,
) -> SuiteMontada:
    c = cenario_captura(tmp_path)
    captura = CapturaFalsa(criar_captura=True, ficha=ficha)
    banco = BancoFalso(respostas_banco, remanescentes=remanescentes_autoteste)
    log = LogSuite()
    janela = JanelaFalsa()
    processos = ProcessosComJanela(janela)
    estado = {
        "conectado": False,
        "pin_aberto": pin_aberto,
        "pin_confirmado": False,
        "dialogo_fechar": False,
    }
    tela = TelaSuite(estado)
    if not pin_aberto:
        tela.imagem = ImagemFalsa(800, 600)
    logos = logs_por_clique or {}
    fecham = fechar_pin_em or set()
    abrem = abrir_pin_em or set()
    textos_ativos = {**_TODOS_OS_TEXTOS, **(textos or {})}
    classes_por_clique = {ficha.clique: ficha.nome for ficha in FICHAS_INICIAIS}
    lancamentos = 0

    def ao_clicar(x: int, y: int) -> None:
        nonlocal lancamentos
        rx = x - janela.retangulo.x
        ry = y - janela.retangulo.y
        if (rx, ry) == C_LAUNCHER_JOGAR:
            if lancamentos > 0 and pin_aberto:
                estado["pin_aberto"] = True
                estado["pin_confirmado"] = False
                estado["dialogo_fechar"] = False
                tela.imagem = imagem_teclado_pin()
            lancamentos += 1
            processos.iniciar(c.client_dir / "WYD.exe", c.client_dir)
            return
        if classe_painel_dinamica and (rx, ry) in classes_por_clique:
            textos_ativos["painel_classe"] = (
                f"Novo Personagem {classes_por_clique[(rx, ry)]} Nome Criar"
            )
        for linha in logos.get((rx, ry), ()):
            log.adicionar(linha)
        if (rx, ry) in fecham:
            estado["pin_aberto"] = False
            tela.imagem = ImagemFalsa(800, 600)
            if (rx, ry) == C_PIN_CONFIRMAR:
                estado["pin_confirmado"] = True
        if (rx, ry) in abrem and not estado["pin_aberto"] and not estado["pin_confirmado"]:
            estado["pin_aberto"] = True
            tela.imagem = imagem_teclado_pin()
        if (rx, ry) == _CLIQUE_FECHAR:
            estado["dialogo_fechar"] = True
        if (rx, ry) == _CLIQUE_CONFIRMAR and estado["dialogo_fechar"]:
            processos.encerrar_por_nome("WYD")
            estado["dialogo_fechar"] = False
        if (rx, ry) == _CLIQUE_CONECTAR:
            estado["conectado"] = True

    entrada = EntradaFalsa(ao_clicar=ao_clicar)
    arquivos = ArquivosSistema()
    suite = SuiteLoginReal(
        captura=captura,
        credenciais=CredenciaisFalsas(),  # type: ignore[arg-type]
        credenciais_admin=credenciais_admin,
        log_canal=log,
        processos=processos,
        janela=janela,
        entrada=entrada,
        tela=tela,  # type: ignore[arg-type]
        ocr=OcrFalso(),
        arquivos=arquivos,
        relogio=RelogioFalso(),
        banco=banco,
        bin_dir=c.bin_dir,
        capture_root=c.capture_root,
        logs_dir=c.logs_dir,
        originais_dir=c.originais_dir,
        client_dir=c.client_dir,
        ev_root=tmp_path / "evidencias",
        salvar_evidencias=True,
        hashes_originais=c.hashes,
    )

    def ler(ctx: _CtxSuite, regiao: str | RegiaoOcr, nome_ev: str) -> LeituraOcr:
        _ = (ctx, nome_ev)
        texto = textos_ativos.get(_chave_regiao(regiao), "")
        return LeituraOcr(texto=texto, linhas=(texto,) if texto else ())

    suite._ler = ler  # type: ignore[method-assign]
    return SuiteMontada(suite, c, captura, banco, log, tela, processos, janela)


def _regras_do_caso(caso_id: str) -> dict[str, object]:
    regras: dict[str, object] = {}
    if caso_id in ("REC-01A", "REC-01S", "REC-01B"):
        regras["logs_por_clique"] = {(357, 330): ("result=recusado reason=conta_inexistente",)}
    elif caso_id in ("REC-03A", "REC-03S", "REC-03B"):
        regras["logs_por_clique"] = {(357, 330): ("result=recusado reason=senha_incorreta",)}
    elif caso_id == "PIN-04":
        regras["logs_por_clique"] = {
            C_PIN_CONFIRMAR: ("event=pin result=refused account=conta reason=pin_incorreto",)
        }
    elif caso_id == "PIN-05":
        regras["fechar_pin_em"] = {C_PIN_CONFIRMAR}
        regras["logs_por_clique"] = {
            C_PIN_CONFIRMAR: ("event=pin result=ok account=conta mode=conferido change=0",)
        }
    elif caso_id == "PIN-06":
        regras["logs_por_clique"] = {
            _CLIQUE_PIN_ALTERAR: ("event=pin result=ok account=conta mode=conferido change=0",)
        }
    elif caso_id == "PIN-07":
        regras["fechar_pin_em"] = {_CLIQUE_PIN_CANCELAR}
    elif caso_id == "PIN-07B":
        regras["abrir_pin_em"] = {_CLIQUE_PERSONAGEM}
        regras["fechar_pin_em"] = {_CLIQUE_PIN_CANCELAR, C_PIN_CONFIRMAR}
    elif caso_id == "PIN-CANC-TEC":
        regras["fechar_pin_em"] = {_CLIQUE_PIN_CANCELAR}
    elif caso_id == "PIN-TEC":
        regras["logs_por_clique"] = {
            C_PIN_CONFIRMAR: ("event=pin result=refused account=conta reason=pin_incorreto",)
        }
        regras["ficha"] = FICHA_COMPLETA.replace("| Motivo | stop |", "| Motivo | peer_eof |")
    elif caso_id in (
        "CHAR-01",
        "CHAR-02",
        "CHAR-03",
        "MUNDO-01",
        "CHAR-04",
        "PIN-SEL-TEC",
        "CRI-01",
        "CRI-02",
        "CRI-03",
        "CRI-04",
        "CRI-05",
        "CRI-TEC",
    ):
        regras["fechar_pin_em"] = {C_PIN_CONFIRMAR}
    if caso_id in ("CHAR-03", "MUNDO-01"):
        regras["logs_por_clique"] = {
            _CLIQUE_CONECTAR: ("result=em_cena sessao=5 conta=7 personagem=9 slot=0",)
        }
    if caso_id == "CRI-04":
        regras["logs_por_clique"] = {C_CRIAR_PAINEL: ("result=personagem_criado",)}
        regras["respostas_banco"] = [_json_banco(ficha) for ficha in FICHAS_INICIAIS]
        regras["classe_painel_dinamica"] = True
    if caso_id == "CRI-05":
        regras["logs_por_clique"] = {
            C_CRIAR_PAINEL: ("result=personagem_criado",),
            (331, 344): ("result=personagem_excluido slot=2 personagem=AutoTeste",),
        }
        regras["respostas_banco"] = ["0", "1"]
    return regras


def _preparar_caso(
    tmp_path: Path, caso: CasoLogin, *, remanescentes_autoteste: int | None = 0
) -> SuiteMontada:
    return _montar_suite(
        tmp_path,
        textos=_TEXTOS_CASO.get(caso.id),
        credenciais_admin=Credenciais("admin", "admin123", "123678"),
        remanescentes_autoteste=remanescentes_autoteste,
        **_regras_do_caso(caso.id),  # type: ignore[arg-type]
    )


@pytest.mark.parametrize(
    "caso",
    [caso for caso in CASOS_LOGIN if not caso.troca_pin],
    ids=lambda caso: caso.id,
)
def test_suite_real_executa_caso_com_dubles(tmp_path: Path, caso: CasoLogin) -> None:
    montada = _preparar_caso(tmp_path, caso)
    assert montada.captura.iniciados == []
    resultado = montada.suite.executar(caso)
    assert resultado.id == caso.id
    esperado = _ESPERADO_STATUS.get(caso.id, StatusTeste.PASSOU)
    assert resultado.status is esperado, resultado.observado
    assert montada.suite._atual is None
    sessoes = 4 if caso.id == "CRI-04" else 1
    assert len(montada.captura.iniciados) == sessoes
    assert len(montada.captura.finalizados) == sessoes
    if caso.id == "CRI-04":
        assert len(montada.banco.executados) == 4
        assert len(montada.banco.consultas) == 4
        assert "classes_ok=4/4" in resultado.observado
        for ficha in FICHAS_INICIAIS:
            assert f"{ficha.chave}:OK(" in resultado.observado
    elif caso.id == "CRI-05":
        assert len(montada.banco.executados) == 1


@pytest.mark.parametrize("caso_id", ["CRI-04", "CRI-05"])
def test_suite_real_trata_autoteste_remanescente_antes_de_criar(
    tmp_path: Path, caso_id: str
) -> None:
    caso = CASOS_POR_ID[caso_id]
    montada = _preparar_caso(tmp_path, caso, remanescentes_autoteste=1)
    resultado = montada.suite.executar(caso)
    assert resultado.status is StatusTeste.PASSOU
    esperadas = 4 if caso_id == "CRI-04" else 1
    assert len(montada.banco.executados) == esperadas
    assert all(
        sql == "update game.character set deleted_at = now()"
        " where name='AutoTeste' and deleted_at is null"
        for sql in montada.banco.executados
    )
    assert f"remanescentes_tratados={esperadas}" in resultado.observado


@pytest.mark.parametrize("caso_id", ["CRI-04", "CRI-05"])
def test_suite_real_falha_ao_tratar_autoteste_remanescente(tmp_path: Path, caso_id: str) -> None:
    caso = CASOS_POR_ID[caso_id]
    montada = _preparar_caso(tmp_path, caso, remanescentes_autoteste=None)
    with pytest.raises(RuntimeError, match="falha ao tratar AutoTeste remanescente"):
        montada.suite.executar(caso)
    assert montada.captura.iniciados == []


@pytest.mark.parametrize("caso_id", ["CRI-04", "CRI-05"])
def test_suite_real_falha_sem_banco_ao_tratar_autoteste(tmp_path: Path, caso_id: str) -> None:
    caso = CASOS_POR_ID[caso_id]
    montada = _preparar_caso(tmp_path, caso)
    montada.suite._banco = None
    with pytest.raises(RuntimeError, match="banco de teste indisponivel para tratar AutoTeste"):
        montada.suite.executar(caso)
    assert montada.banco.executados == []
    assert montada.captura.iniciados == []


def test_suite_real_caso_sem_executor(tmp_path: Path) -> None:
    montada = _montar_suite(tmp_path)
    desconhecido = CasoLogin("ZZ-01", "inexistente", "nada", "ui")
    with pytest.raises(NotImplementedError, match="caso sem executor real"):
        montada.suite.executar(desconhecido)


def test_suite_real_falha_em_um_caso_nao_bloqueia_o_proximo(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    montada = _montar_suite(tmp_path)
    suite = montada.suite

    def levanta(_caso: CasoLogin) -> object:
        raise RuntimeError("falha sintetica")

    monkeypatch.setattr(suite, "_caso_log_05", levanta)
    with pytest.raises(RuntimeError, match="falha sintetica"):
        suite.executar(CASOS_POR_ID["LOG-05"])
    resultado = suite.executar(CASOS_POR_ID["LOG-06"])
    assert resultado.status is StatusTeste.PASSOU


def test_suite_real_salva_erro_quando_caso_levanta(tmp_path: Path) -> None:
    montada = _montar_suite(tmp_path)
    suite = montada.suite
    ctx = suite._iniciar_ctx("ui-validacoes", ate_login=True)

    def levanta(_caso: CasoLogin) -> object:
        raise RuntimeError("falha sintetica")

    suite._caso_log_05 = levanta  # type: ignore[method-assign]
    assert ctx.ev.exists()
    with pytest.raises(RuntimeError, match="falha sintetica"):
        suite.executar(CASOS_POR_ID["LOG-05"])
    assert any(ctx.ev.glob("erro*.png"))


def test_suite_real_ui_tec_abre_e_encerra_sessao_propria(tmp_path: Path) -> None:
    montada = _montar_suite(tmp_path)
    resultado = montada.suite.executar(CASOS_POR_ID["UI-TEC"])
    assert resultado.status is StatusTeste.PASSOU
    assert montada.suite._atual is None
    assert len(montada.captura.iniciados) == 1
    assert len(montada.captura.finalizados) == 1


def test_suite_real_sem_contexto_ativo_e_sem_banco(tmp_path: Path) -> None:
    montada = _montar_suite(tmp_path)
    suite = montada.suite
    with pytest.raises(RuntimeError, match="nenhum contexto ativo"):
        suite.focar()
    with pytest.raises(RuntimeError, match="nenhum contexto ativo"):
        suite.encerrar_sessao("stop")
    assert suite.credenciais().usuario == "conta"
    suite._banco = None
    assert suite._consultar("select 1") is None


def test_suite_real_sessao_sem_saida_ao_parar(tmp_path: Path) -> None:
    montada = _montar_suite(tmp_path)
    suite = montada.suite

    def parada_falha(
        ctx: _CtxSuite, *, motivo_esperado: str, verificar_completa: bool = False
    ) -> tuple:
        _ = (ctx, motivo_esperado, verificar_completa)
        return None, False, "sessao sem parada"

    suite._parar_ctx = parada_falha  # type: ignore[method-assign]
    resultado = suite.executar(CASOS_POR_ID["UI-TEC"])
    assert resultado.status is StatusTeste.FALHOU
    assert "sessao sem parada" in resultado.observado


def test_suite_real_abrir_contexto_pin_sem_teclado_para_sessao(tmp_path: Path) -> None:
    montada = _montar_suite(tmp_path, pin_aberto=False)
    suite = montada.suite
    with pytest.raises(RuntimeError, match="PIN nao abriu"):
        suite.abrir_contexto_pin("pin", "ev")
    assert suite._atual is None


def test_suite_real_encerrar_sessao_sem_parada(tmp_path: Path) -> None:
    montada = _montar_suite(tmp_path)
    suite = montada.suite
    ctx = suite._iniciar_ctx("ui-validacoes")
    suite._atual = ctx
    suite._parar_ctx = lambda ctx, *, motivo_esperado, verificar_completa=False: (  # type: ignore[method-assign]
        None,
        False,
        "sem parada",
    )
    with pytest.raises(RuntimeError, match="sem parada"):
        suite.encerrar_sessao("stop")
    assert suite._atual is None


def test_suite_real_cena_com_area_invalida(tmp_path: Path) -> None:
    montada = _montar_suite(tmp_path)
    suite = montada.suite
    ctx = suite._iniciar_ctx("ui-validacoes")
    from wyd_automacao.portas.janela import Retangulo

    montada.janela.area_cliente = lambda _handle: Retangulo(0, 0, 0, 0)  # type: ignore[method-assign]
    with pytest.raises(RuntimeError, match="area do cliente invalida"):
        suite._cena(ctx, "cena")
    assert ctx.nome == "ui-validacoes"


def test_suite_real_falha_ao_selecionar_servidor_limpa_contexto(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    montada = _montar_suite(tmp_path)
    suite = montada.suite

    def selecionar_falha(**kwargs: object) -> None:
        _ = kwargs
        raise RuntimeError("selecao falhou")

    monkeypatch.setattr(
        "wyd_automacao.adaptadores.windows.suite_login.selecionar_servidor",
        selecionar_falha,
    )
    with pytest.raises(RuntimeError, match="selecao falhou"):
        suite._iniciar_ctx("ui-validacoes", ate_login=True)
    assert suite._atual is None


def test_suite_real_falha_ao_preparar_contexto_para_processo(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    montada = _montar_suite(tmp_path)
    suite = montada.suite

    def iniciar_falha(
        *,
        processos: object,
        janela: object,
        arquivos: object,
        relogio: object,
        client_dir: Path,
        sem_sincronizar_canais: bool = False,
    ) -> object:
        _ = (processos, janela, arquivos, relogio, client_dir, sem_sincronizar_canais)
        raise RuntimeError("launcher falhou")

    monkeypatch.setattr(
        "wyd_automacao.adaptadores.windows.suite_login.iniciar_launcher", iniciar_falha
    )
    with pytest.raises(RuntimeError, match="launcher falhou"):
        suite._iniciar_ctx("ui-validacoes")


def test_suite_real_parada_por_nome_com_erro_conta_como_falha(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    montada = _montar_suite(tmp_path)
    suite = montada.suite
    sessao = SessaoCaptura(
        session_id="s",
        session_dir=str(tmp_path / "s"),
        capture_root=str(tmp_path),
    )

    def parar_falha(**kwargs: object) -> object:
        _ = kwargs
        raise RuntimeError("captura indisponivel")

    monkeypatch.setattr("wyd_automacao.adaptadores.windows.suite_login.parar_sessao", parar_falha)
    parada, ok, obs = suite._parar_ctx_por_nome(sessao, motivo_esperado="")
    assert parada is None
    assert ok is False
    assert obs == "captura indisponivel"


def test_imagem_cena_do_teste_tem_contraste() -> None:
    assert metricas_cena(_imagem_cena()).cores >= 40


def test_ler_botoes_usa_regiao_larga_quando_estreita_nao_tem_todos(tmp_path: Path) -> None:
    montada = _montar_suite(tmp_path)
    suite = montada.suite
    ctx = suite._iniciar_ctx("ui-validacoes")
    leituras = {
        "botoes_selecao": LeituraOcr(texto="Conectar", linhas=("Conectar",)),
        "botoes_selecao_largo": LeituraOcr(texto="Conectar Fechar", linhas=("Conectar Fechar",)),
    }

    def ler(ctx_lido: _CtxSuite, regiao: str | RegiaoOcr, nome_ev: str) -> LeituraOcr:
        _ = (ctx_lido, nome_ev)
        assert isinstance(regiao, str)
        return leituras[regiao]

    suite._ler = ler  # type: ignore[method-assign]
    botoes = suite._ler_botoes(ctx, ("Conectar", "Fechar"), "lista-grupo-botoes")
    assert botoes.texto == "Conectar Fechar"


def test_garantir_grupo_expandido_tenta_tres_vezes_sem_clique_extra(tmp_path: Path) -> None:
    montada = _montar_suite(tmp_path)
    suite = montada.suite
    ctx = suite._iniciar_ctx("ui-validacoes")
    leituras: list[str] = []
    cliques: list[tuple[int, int]] = []

    def ler(ctx_lido: _CtxSuite, regiao: str | RegiaoOcr, nome_ev: str) -> LeituraOcr:
        _ = (ctx_lido, nome_ev)
        assert regiao == "lista_servidores"
        leituras.append("vazio")
        return LeituraOcr(texto="vazio", linhas=("vazio",))

    def clicar(ctx_lido: _CtxSuite, x: int, y: int) -> None:
        _ = ctx_lido
        cliques.append((x, y))

    suite._ler = ler  # type: ignore[method-assign]
    suite._clicar = clicar  # type: ignore[method-assign]
    lista = suite._garantir_grupo_expandido(ctx, "lista-grupo")
    assert len(leituras) == 13
    assert cliques == [C_GRUPO_WYD] * 3
    assert lista.texto == "vazio"


def test_cri_04_repete_clique_quando_primeiro_nao_registra(tmp_path: Path) -> None:
    montada = _preparar_caso(tmp_path, CASOS_POR_ID["CRI-04"])
    suite = montada.suite
    original = suite._clicar
    alvos: list[tuple[int, int]] = []

    def clicar(ctx: _CtxSuite, x: int, y: int) -> None:
        if (x, y) == C_CRIAR_PAINEL:
            alvos.append((x, y))
            if len(alvos) == 1:
                return
        original(ctx, x, y)

    suite._clicar = clicar  # type: ignore[method-assign]
    resultado = suite.executar(CASOS_POR_ID["CRI-04"])
    assert resultado.status is StatusTeste.PASSOU, resultado.observado
    assert alvos == [C_CRIAR_PAINEL] * 5


def test_cri_04_reprova_quando_banco_sem_dados(tmp_path: Path) -> None:
    montada = _preparar_caso(tmp_path, CASOS_POR_ID["CRI-04"])
    montada.suite._consultar = lambda _sql: None  # type: ignore[method-assign]
    resultado = montada.suite.executar(CASOS_POR_ID["CRI-04"])
    assert resultado.status is StatusTeste.FALHOU
    assert "classes_ok=0/4" in resultado.observado
    for ficha in FICHAS_INICIAIS:
        assert f"{ficha.chave}:SEM_DADOS" in resultado.observado


def test_cri_04_falha_quando_personagem_criado_nao_aparece(tmp_path: Path) -> None:
    regras = _regras_do_caso("CRI-04")
    regras["logs_por_clique"] = {}
    montada = _montar_suite(
        tmp_path,
        textos=_TEXTOS_CASO["CRI-04"],
        credenciais_admin=Credenciais("admin", "admin123", "123678"),
        **regras,  # type: ignore[arg-type]
    )
    resultado = montada.suite.executar(CASOS_POR_ID["CRI-04"])
    assert resultado.status is StatusTeste.FALHOU
    assert "criado=False" in resultado.observado
    assert "classes_ok=0/4" in resultado.observado
    assert len(montada.captura.iniciados) == 4


def test_cri_04_falha_quando_painel_da_classe_nao_abre(tmp_path: Path) -> None:
    regras = _regras_do_caso("CRI-04")
    regras["classe_painel_dinamica"] = False
    montada = _montar_suite(
        tmp_path,
        textos=_TEXTOS_CASO["CRI-04"],
        credenciais_admin=Credenciais("admin", "admin123", "123678"),
        **regras,  # type: ignore[arg-type]
    )
    with pytest.raises(RuntimeError, match="painel da classe TK nao abriu"):
        montada.suite.executar(CASOS_POR_ID["CRI-04"])
    assert montada.suite._atual is None
    assert len(montada.captura.iniciados) == 1
    assert len(montada.captura.finalizados) == 1


def test_cri_04_reprova_ficha_inicial_divergente(tmp_path: Path) -> None:
    montada = _preparar_caso(tmp_path, CASOS_POR_ID["CRI-04"])
    respostas = iter(
        [
            _json_banco(FICHAS_INICIAIS[0], dano_atual=9),
            _json_banco(FICHAS_INICIAIS[1]),
            _json_banco(FICHAS_INICIAIS[2]),
            _json_banco(FICHAS_INICIAIS[3]),
        ]
    )
    montada.suite._consultar = lambda _sql: next(respostas)  # type: ignore[method-assign]
    resultado = montada.suite.executar(CASOS_POR_ID["CRI-04"])
    assert resultado.status is StatusTeste.FALHOU
    assert "classes_ok=3/4" in resultado.observado
    assert "TK:FALHA(" in resultado.observado
    assert "dano=5/9" in resultado.observado
