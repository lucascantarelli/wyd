import json
from dataclasses import dataclass, replace
from pathlib import Path
from typing import Any

import pytest
from apoio_f5 import EntradaFalsa, ImagemFalsa, JanelaFalsa, RelogioFalso, TelaFalsa
from apoio_f6 import (
    FICHA_COMPLETA,
    SHA_BRUTO,
    CapturaFalsa,
    CenarioCaptura,
    CredenciaisFalsas,
    LogServidorFalso,
    OcrFalso,
    ProcessosComEncerrar,
    cenario_captura,
    imagem_teclado_pin,
)

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.aplicacao.fluxo_login import (
    DependenciasFluxoLogin,
    ResultadoFluxoLogin,
    executar_fluxo_login,
)
from wyd_automacao.dominio.coordenadas import C_LAUNCHER_JOGAR, C_LOGIN, C_PIN_CONFIRMAR
from wyd_automacao.dominio.login import Credenciais
from wyd_automacao.portas.credenciais import CredenciaisAmbiente


@dataclass(slots=True)
class ContextoFluxo:
    c: CenarioCaptura
    deps: DependenciasFluxoLogin
    captura: CapturaFalsa
    credenciais: CredenciaisAmbiente
    log: LogServidorFalso
    processos: ProcessosComEncerrar
    janela: JanelaFalsa
    entrada: EntradaFalsa
    tela: TelaFalsa
    ocr: OcrFalso
    relogio: RelogioFalso
    arquivos: ArquivosSistema


class CredenciaisQueFalham:
    def __init__(self) -> None:
        self.chamadas = 0

    def obter(self) -> Credenciais:
        self.chamadas += 1
        raise RuntimeError("faltam credenciais")


def _montar_fluxo(
    tmp_path: Path,
    *,
    ate: str = "personagens",
    com_recusa: bool = False,
    sair_do_pin: bool = True,
    com_teclado: bool = True,
    salvar: bool = True,
) -> ContextoFluxo:
    c = cenario_captura(tmp_path)
    relogio = RelogioFalso()
    log = LogServidorFalso()
    tela = TelaFalsa(
        imagem=imagem_teclado_pin() if com_teclado else ImagemFalsa(800, 600),
        ao_capturar=lambda x, y, largura, altura: ImagemFalsa(largura, altura, (255, 255, 255)),
        gravar=True,
    )
    janela = JanelaFalsa()
    janela.principais = {101: 9001, 102: 9002}
    processos = ProcessosComEncerrar()

    def ao_clicar(x: int, y: int) -> None:
        rx = x - janela.retangulo.x
        ry = y - janela.retangulo.y
        if (rx, ry) == C_LAUNCHER_JOGAR:
            pid = processos.iniciar(c.client_dir / "WYD.exe", c.client_dir)
            janela.principais[pid] = 9002
        elif (rx, ry) == C_LOGIN:
            log.adicionar("login result=recusado" if com_recusa else "login result=aceito")
        elif (rx, ry) == C_PIN_CONFIRMAR and sair_do_pin:
            tela.imagem = ImagemFalsa(800, 600)
            log.adicionar("event=pin result=ok mode=conferido")

    entrada = EntradaFalsa(ao_clicar=ao_clicar)
    deps = DependenciasFluxoLogin(
        sessao_id="sessao-1",
        ate=ate,
        scenario="F-login",
        client_dir=c.client_dir,
        capture_root=c.capture_root,
        evidencias_dir=tmp_path / "evidencias",
        bin_dir=c.bin_dir,
        logs_dir=c.logs_dir,
        originais_dir=c.originais_dir,
        salvar_evidencias=salvar,
        hashes_originais=c.hashes,
    )
    return ContextoFluxo(
        c=c,
        deps=deps,
        captura=CapturaFalsa(criar_captura=True, ficha=FICHA_COMPLETA),
        credenciais=CredenciaisFalsas(),
        log=log,
        processos=processos,
        janela=janela,
        entrada=entrada,
        tela=tela,
        ocr=OcrFalso("Conta ou senha invalidos"),
        relogio=relogio,
        arquivos=ArquivosSistema(),
    )


def _executar(ctx: ContextoFluxo) -> ResultadoFluxoLogin:
    return executar_fluxo_login(
        deps=ctx.deps,
        captura=ctx.captura,
        credenciais=ctx.credenciais,
        log_servidor=ctx.log,
        processos=ctx.processos,
        janela=ctx.janela,
        entrada=ctx.entrada,
        tela=ctx.tela,
        ocr=ctx.ocr,
        arquivos=ctx.arquivos,
        relogio=ctx.relogio,
    )


def _png(ctx: ContextoFluxo, nome: str) -> bool:
    return (ctx.deps.evidencias_dir / nome).is_file()


def test_fluxo_completo_ate_personagens(tmp_path: Path) -> None:
    ctx = _montar_fluxo(tmp_path)
    r = _executar(ctx)
    resumo: dict[str, Any] = r.resumo
    assert r.ok is True
    assert r.codigo_saida == 0
    assert resumo["ok"] is True
    assert resumo["etapa"] == "personagens"
    assert resumo["sessao"] == "sessao-1"
    assert resumo["evidencias"] == str(tmp_path / "evidencias")
    assert resumo["teclado_pin_lido"] is True
    assert resumo["login_aceito"] is True
    assert resumo["servidor_aceito"] is True
    assert resumo["servidor_accountsecure"] is True
    assert resumo["personagens"] is True
    assert resumo["captura_completa"] is True
    assert resumo["captura_motivo"] == "stop"
    assert resumo["verify_exit"] == 0
    assert resumo["restore_exit"] == 0
    assert resumo["cliente_restaurado"] is True
    assert resumo["arquivos_originais"] is True
    assert resumo["processos_limpos"] is True
    assert resumo["erro"] == ""
    assert resumo["ficha"] == {
        "Completa": True,
        "Motivo": "stop",
        "ClientChanged": False,
        "Registros": 12,
        "BytesC2S": 100,
        "BytesS2C": 200,
        "ShaBruto": SHA_BRUTO,
    }
    assert resumo["duracao_s"] == 0.0
    assert ctx.captura.marcas == [
        ("sessao-1", "credencial-enviada"),
        ("sessao-1", "handshake_end"),
        ("sessao-1", "resposta"),
    ]
    assert ctx.captura.iniciados[0]["scenario"] == "F-login"
    assert (
        ctx.c.client_dir / "WYDLauncher.exe",
        {"WYD_LAUNCHER_SEM_CANAIS": "1"},
    ) in ctx.processos.ambientes_iniciados
    assert ctx.entrada.textos == ["conta", "segredo"]
    assert ctx.log.linhas_lista == ["login result=aceito", "event=pin result=ok mode=conferido"]
    evidencias = tmp_path / "evidencias"
    assert json.loads((evidencias / "resumo.json").read_text(encoding="utf-8")) == resumo
    for nome in (
        "01-launcher.png",
        "02-selecao-servidor.png",
        "03-grupo-wyd.png",
        "04-login.png",
        "05-login-enviado.png",
        "05-pin.png",
        "06-pin-confirmado.png",
        "07-selecao-personagem.png",
    ):
        assert _png(ctx, nome), nome
    assert r.linhas[0] == (
        "RESULTADO ok=True etapa=personagens teclado_pin_lido=True"
        " login_aceito=True personagens=True"
    )
    assert r.linhas[1] == (
        "CAPTURA completa=True motivo=stop verify=0 restore=0 cliente_restaurado=True"
        " arquivos_originais=True processos_limpos=True"
    )
    assert r.linhas[2] == f"EVIDENCIAS {evidencias}"
    assert len(r.linhas) == 3


def test_fluxo_ate_selecao_servidor_nao_le_credenciais(tmp_path: Path) -> None:
    ctx = _montar_fluxo(tmp_path, ate="selecao-servidor")
    r = _executar(ctx)
    assert r.ok is True
    assert r.codigo_saida == 0
    assert r.resumo["etapa"] == "selecao-servidor"
    assert r.resumo["login_aceito"] is False
    assert r.resumo["personagens"] is False
    assert r.resumo["teclado_pin_lido"] is False
    assert isinstance(ctx.credenciais, CredenciaisFalsas)
    assert ctx.credenciais.chamadas == 0
    assert ctx.log.linhas_lista == []
    assert _png(ctx, "01-launcher.png")
    assert _png(ctx, "02-selecao-servidor.png")
    assert not _png(ctx, "03-grupo-wyd.png")


def test_fluxo_ate_login_para_no_formulario(tmp_path: Path) -> None:
    ctx = _montar_fluxo(tmp_path, ate="login")
    r = _executar(ctx)
    assert r.ok is True
    assert r.codigo_saida == 0
    assert r.resumo["etapa"] == "login"
    assert r.resumo["login_aceito"] is False
    assert r.resumo["teclado_pin_lido"] is False
    assert isinstance(ctx.credenciais, CredenciaisFalsas)
    assert ctx.credenciais.chamadas == 1
    assert ctx.log.linhas_lista == []
    assert _png(ctx, "04-login.png")
    assert not _png(ctx, "05-login-enviado.png")
    assert not _png(ctx, "05-pin.png")


def test_fluxo_ate_pin_le_teclado_e_nao_confirma(tmp_path: Path) -> None:
    ctx = _montar_fluxo(tmp_path, ate="pin")
    r = _executar(ctx)
    assert r.ok is True
    assert r.codigo_saida == 0
    assert r.resumo["etapa"] == "pin"
    assert r.resumo["login_aceito"] is True
    assert r.resumo["teclado_pin_lido"] is True
    assert r.resumo["personagens"] is False
    assert r.resumo["servidor_aceito"] is True
    assert r.resumo["servidor_accountsecure"] is False
    assert r.resumo["ok"] is True
    assert ctx.captura.marcas == [
        ("sessao-1", "credencial-enviada"),
        ("sessao-1", "handshake_end"),
    ]
    assert _png(ctx, "05-pin.png")
    assert not _png(ctx, "06-pin-confirmado.png")


def test_fluxo_recusa_do_servidor_grava_mensagem_e_erro(tmp_path: Path) -> None:
    ctx = _montar_fluxo(tmp_path, com_recusa=True)
    r = _executar(ctx)
    assert r.ok is False
    assert r.codigo_saida == 1
    assert r.resumo["login_aceito"] is False
    assert r.resumo["erro"] == (
        "login recusado pelo servidor; mensagem lida na tela: Conta ou senha invalidos"
    )
    assert r.resumo["etapa"] == "login"
    assert r.resumo["servidor_aceito"] is False
    assert _png(ctx, "05-recusa.png")
    assert _png(ctx, "ocr-recusa.png")
    assert _png(ctx, "erro-login.png")
    assert not _png(ctx, "05-pin.png")
    assert r.linhas[-1].startswith("ERRO login recusado pelo servidor; mensagem lida na tela: ")
    assert r.linhas[0].startswith("RESULTADO ok=False etapa=login ")
    assert ctx.captura.paradas == [("sessao-1", 10.0)]


def test_fluxo_sem_pin_salva_erro_e_para_sessao(tmp_path: Path) -> None:
    ctx = _montar_fluxo(tmp_path, ate="pin", com_teclado=False)
    r = _executar(ctx)
    assert r.ok is False
    assert r.codigo_saida == 1
    assert r.resumo["erro"] == "tela do PIN nao apareceu (teclado lido: 0 digitos)"
    assert r.resumo["teclado_pin_lido"] is False
    assert r.resumo["login_aceito"] is False
    assert r.resumo["captura_completa"] is True
    assert _png(ctx, "05-erro-pin-nao-abriu.png")
    assert _png(ctx, "erro-login.png")
    assert ctx.captura.paradas == [("sessao-1", 10.0)]


def test_fluxo_pin_nao_sai_salva_erro(tmp_path: Path) -> None:
    ctx = _montar_fluxo(tmp_path, sair_do_pin=False)
    r = _executar(ctx)
    assert r.ok is False
    assert r.codigo_saida == 1
    assert r.resumo["erro"] == "tela do PIN continuou aberta depois de Confirmar"
    assert r.resumo["login_aceito"] is True
    assert r.resumo["personagens"] is False
    assert r.resumo["etapa"] == "pin"
    assert _png(ctx, "06-pin-confirmado.png")
    assert _png(ctx, "06-erro-pin-nao-saiu.png")
    assert _png(ctx, "erro-pin.png")


def test_fluxo_erro_antes_da_sessao_grava_resumo(tmp_path: Path) -> None:
    ctx = _montar_fluxo(tmp_path, ate="login")
    falhas = CredenciaisQueFalham()
    ctx.credenciais = falhas
    r = _executar(ctx)
    assert r.ok is False
    assert r.codigo_saida == 1
    assert falhas.chamadas == 1
    assert r.resumo["erro"] == "faltam credenciais"
    assert r.resumo["etapa"] == ""
    assert r.resumo["captura_completa"] is False
    assert r.resumo["verify_exit"] == -1
    assert r.resumo["restore_exit"] == -1
    assert ctx.captura.iniciados == []
    assert ctx.captura.paradas == []
    assert (tmp_path / "evidencias" / "resumo.json").is_file()
    assert r.linhas[-1] == "ERRO faltam credenciais"


def test_fluxo_sem_salvar_evidencias_nao_grava_png(tmp_path: Path) -> None:
    ctx = _montar_fluxo(tmp_path, salvar=False)
    r = _executar(ctx)
    assert r.ok is True
    assert r.codigo_saida == 0
    assert ctx.tela.salvos == []
    assert list((tmp_path / "evidencias").glob("*.png")) == []
    assert (tmp_path / "evidencias" / "resumo.json").is_file()


def test_fluxo_rejeita_etapa_invalida(tmp_path: Path) -> None:
    ctx = _montar_fluxo(tmp_path)
    ctx.deps = replace(ctx.deps, ate="outra")
    with pytest.raises(ValueError, match="etapa invalida"):
        _executar(ctx)
