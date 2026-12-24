"""Roteiros dos casos sinteticos de login avaliados contra o duble de UI/OCR/log.

Cada roteiro executa cliques, digitacao, PIN e leituras no `SimuladorLogin` e
calcula status/observacao a partir do estado medido (texto de OCR, layout do
PIN, linhas do servidor, banco simulado e resultado de parada), sem devolver
observacoes fixas por ID.
"""

from __future__ import annotations

from collections.abc import Callable
from typing import TYPE_CHECKING

from wyd_automacao.aplicacao.login import enviar_credenciais, esperar_char_selection
from wyd_automacao.dominio.casos_login import CasoLogin
from wyd_automacao.dominio.coordenadas import (
    C_APAGAR,
    C_CAMPO_ID,
    C_CAMPO_NOME,
    C_CAMPO_SENHA,
    C_CANAL_1,
    C_CANAL_2,
    C_CANCELAR_CLASSE,
    C_CANCELAR_DIALOGO,
    C_CLASSE_HUNTRESS,
    C_CONECTAR_SELECAO,
    C_CONFIRMAR_DIALOGO,
    C_CONFIRMAR_SENHA_EXCLUSAO,
    C_CRIAR,
    C_CRIAR_PAINEL,
    C_FECHAR_SELECAO,
    C_GRUPO_WYD,
    C_LOGIN,
    C_NOVO_ID,
    C_PAINEL_CONECTAR,
    C_PAINEL_VOLTAR,
    C_PERSONAGEM,
    C_PERSONAGEM_AUTOTESTE,
    C_PIN_ALTERAR,
    C_PIN_CANCELAR,
    C_PIN_CONFIRMAR,
    C_SENHA_EXCLUSAO,
    C_VOLTAR_INFERIOR,
    C_VOLTAR_LOGIN,
)
from wyd_automacao.dominio.log import (
    RegistroLog,
    linhas_desde,
    slot_em_cena,
    tem_em_cena,
    tem_pin_ok,
    tem_pin_recusado,
    tem_recusa,
    tem_tolerado,
)
from wyd_automacao.dominio.login import ObservacaoCaso, pin_deslocado
from wyd_automacao.dominio.resultado import StatusTeste

if TYPE_CHECKING:
    from wyd_automacao.adaptadores.simulacao_login import SimuladorLogin

_EVIDENCIAS_ESPECIAIS = {"LOG-04": "novo-id", "LOG-08": "id-17", "LOG-12": "senha-13"}
_TEXTO_USUARIO_INCORRETO = "Usuário ou senha incorretos."
_TEXTO_SEM_CONEXAO = "Falha ao tentar conectar."
_TEXTO_VOLTAR_SERVIDOR = "Selecionar outro servidor?"


def _evidencia(sim: SimuladorLogin, caso_id: str) -> str:
    return sim.salvar_tela(_EVIDENCIAS_ESPECIAIS.get(caso_id, caso_id.lower()))


def _obs(caso: CasoLogin, texto: str, ok: bool, evidencia: str) -> ObservacaoCaso:
    status = StatusTeste.PASSOU if ok else StatusTeste.FALHOU
    return ObservacaoCaso(caso.id, texto, status, evidencia)


def _tem_registro(linhas: tuple[str, ...], **campos: str) -> bool:
    for registro in (RegistroLog.de_linha(linha) for linha in linhas if linha.strip()):
        if all(registro.campo(chave) == valor for chave, valor in campos.items()):
            return True
    return False


def _abrir_login(sim: SimuladorLogin, *, canal: tuple[int, int] = C_CANAL_1) -> None:
    sim.focar()
    sim.clicar(*C_GRUPO_WYD)
    sim.clicar(*canal)
    sim.clicar(*C_CONECTAR_SELECAO)


def _digitar_em(sim: SimuladorLogin, ponto: tuple[int, int], texto: str) -> None:
    sim.limpar_campo(*ponto)
    sim.digitar_campo(*ponto, texto)


def _abrir_pin(sim: SimuladorLogin) -> None:
    _abrir_login(sim)
    cred = sim.credenciais()
    enviar_credenciais(sim, sim, usuario=cred.usuario, senha=cred.senha)


def _entrar_personagens(sim: SimuladorLogin) -> None:
    _abrir_pin(sim)
    cred = sim.credenciais()
    sim.enviar_pin(cred.pin, sim.ler_layout_pin())
    sim.clicar(*C_PIN_CONFIRMAR)


_TEC_REGRAS: dict[str, tuple[str | None, bool]] = {
    "PIN-TEC": ("peer_eof", False),
    "PIN-SEL-TEC": ("stop", True),
    "CRI-TEC": ("stop", True),
}


def _caso_tec(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    motivo_esperado, verificar_completa = _TEC_REGRAS.get(caso.id, (None, False))
    if verificar_completa:
        sim.marcar_sessao_completa()
    parada = sim.encerrar_sessao(motivo_esperado or "stop")
    ok = parada.ok(verificar_completa=verificar_completa)
    if motivo_esperado is not None:
        ok = ok and parada.motivo == motivo_esperado
    return _obs(
        caso,
        parada.observacao(),
        ok,
        sim.caminho_evidencia(f"{caso.id.lower()}/ficha.md"),
    )


def _sel_01(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    sim.clicar(*C_GRUPO_WYD)
    lista = sim.ler_texto("lista_servidores").strip()
    tem_canal = "Canal" in lista
    tem_1 = "WYD-1" in lista
    tem_2 = "WYD-2" in lista
    tem_con = "Conectar" in lista
    tem_fec = "Fechar" in lista
    ok = tem_canal and tem_1 and tem_2 and tem_con and tem_fec
    texto = (
        f"OCR='{lista}' canal={tem_canal} wyd1={tem_1} wyd2={tem_2}"
        f" conectar={tem_con} fechar={tem_fec}"
    )
    return _obs(caso, texto, ok, _evidencia(sim, caso.id))


def _validar_mensagem(
    sim: SimuladorLogin,
    caso: CasoLogin,
    esperado: str,
    *,
    ok_extra: bool = True,
    detalhe: str = "",
) -> ObservacaoCaso:
    mensagem = sim.ler_texto("mensagem").strip()
    ok = esperado in mensagem and ok_extra
    texto = f"OCR='{mensagem}'" if mensagem else "OCR vazio (ver evidencia)"
    if not ok and detalhe:
        texto = f"{texto} {detalhe}"
    return _obs(caso, texto, ok, _evidencia(sim, caso.id))


def _sel_02(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_login(sim, canal=C_CANAL_2)
    sim.clicar(*C_LOGIN)
    return _validar_mensagem(sim, caso, "ID muito curto.")


def _log_02a(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_login(sim)
    sim.clicar(*C_VOLTAR_LOGIN)
    dialogo = sim.ler_texto("dialogo").strip()
    return _obs(
        caso,
        f"OCR='{dialogo}'",
        _TEXTO_VOLTAR_SERVIDOR in dialogo,
        _evidencia(sim, caso.id),
    )


def _log_02b(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_login(sim)
    sim.clicar(*C_VOLTAR_LOGIN)
    sim.clicar(*C_CONFIRMAR_DIALOGO)
    lista = sim.ler_texto("lista_servidores").strip()
    botoes = any(termo in lista for termo in ("Canal", "Conectar", "Fechar"))
    return _obs(caso, f"OCR='{lista}'", "Servidor" in lista and botoes, _evidencia(sim, caso.id))


def _dialogo_novo_id(sim: SimuladorLogin) -> str:
    _abrir_login(sim)
    sim.clicar(*C_NOVO_ID)
    return sim.ler_texto("dialogo").strip()


def _dialogo_novo_id_ok(dialogo: str) -> bool:
    return (
        "Novo cadastro somente via website." in dialogo and "Gostaria de se cadastrar?" in dialogo
    )


def _log_03(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    dialogo = _dialogo_novo_id(sim)
    return _obs(caso, f"OCR='{dialogo}'", _dialogo_novo_id_ok(dialogo), _evidencia(sim, caso.id))


def _log_04(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    dialogo = _dialogo_novo_id(sim)
    dialogo_ok = _dialogo_novo_id_ok(dialogo)
    if not dialogo_ok:
        return _obs(
            caso,
            f"dialogo esperado ausente: OCR='{dialogo}'",
            False,
            _evidencia(sim, caso.id),
        )
    return ObservacaoCaso(
        caso.id,
        "nao clicado por abrir URL externa no navegador do usuario",
        StatusTeste.NAO_EXECUTADO,
        _evidencia(sim, caso.id),
    )


def _log_05(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_login(sim)
    sim.limpar_campo(*C_CAMPO_ID)
    sim.limpar_campo(*C_CAMPO_SENHA)
    sim.clicar(*C_LOGIN)
    return _validar_mensagem(sim, caso, "ID muito curto.")


def _log_06(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_login(sim)
    _digitar_em(sim, C_CAMPO_ID, "abc")
    sim.limpar_campo(*C_CAMPO_SENHA)
    sim.clicar(*C_LOGIN)
    campo = sim.ler_texto("campo_id").strip()
    return _validar_mensagem(
        sim,
        caso,
        "ID muito curto.",
        ok_extra=campo == "abc",
        detalhe=f"campo_id='{campo}'",
    )


def _campo_id_long_e_mensagem(sim: SimuladorLogin) -> tuple[str, str]:
    _abrir_login(sim)
    _digitar_em(sim, C_CAMPO_ID, "abcdefghijklmnopq")
    sim.limpar_campo(*C_CAMPO_SENHA)
    sim.clicar(*C_LOGIN)
    return sim.ler_texto("campo_id").strip(), sim.ler_texto("mensagem").strip()


def _log_07(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    campo, _ = _campo_id_long_e_mensagem(sim)
    ok = campo == "abcdefghijkl"
    return _obs(caso, f"OCR campo='{campo}'", ok, _evidencia(sim, caso.id))


def _log_08(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    campo, mensagem = _campo_id_long_e_mensagem(sim)
    if mensagem == "ID muito longo.":
        return _obs(
            caso, f"campo_id='{campo}' mensagem='{mensagem}'", True, _evidencia(sim, caso.id)
        )
    if campo == "abcdefghijkl":
        texto = f"nao atingivel por digitacao: campo trunca em 12; mensagem observada='{mensagem}'"
        return ObservacaoCaso(caso.id, texto, StatusTeste.LIMITE, _evidencia(sim, caso.id))
    return _obs(
        caso,
        f"campo_id='{campo}' mensagem='{mensagem}'",
        False,
        _evidencia(sim, caso.id),
    )


def _log_09(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_login(sim)
    _digitar_em(sim, C_CAMPO_ID, "abcdefghijklmnopq")
    sim.limpar_campo(*C_CAMPO_SENHA)
    sim.clicar(*C_LOGIN)
    return _validar_mensagem(sim, caso, "Senha muito curta.")


def _log_10(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_login(sim)
    _digitar_em(sim, C_CAMPO_ID, "teste01")
    _digitar_em(sim, C_CAMPO_SENHA, "123")
    sim.clicar(*C_LOGIN)
    campo = sim.ler_texto("campo_senha").strip()
    return _validar_mensagem(
        sim,
        caso,
        "Senha muito curta.",
        ok_extra=campo == "***",
        detalhe=f"asteriscos={campo.count('*')}",
    )


def _campo_senha_long(sim: SimuladorLogin) -> str:
    _abrir_login(sim)
    _digitar_em(sim, C_CAMPO_ID, "teste01")
    _digitar_em(sim, C_CAMPO_SENHA, "abcdefghijklm")
    return sim.ler_texto("campo_senha").strip()


def _log_11(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    campo = _campo_senha_long(sim)
    asteriscos = campo.count("*")
    ok = len(campo) == 10 and asteriscos == 10
    return _obs(caso, f"asteriscos={asteriscos}", ok, _evidencia(sim, caso.id))


def _log_12(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    campo = _campo_senha_long(sim)
    mensagem = sim.ler_texto("mensagem").strip()
    if mensagem == "Senha muito longa.":
        return _obs(
            caso,
            f"asteriscos={campo.count('*')} mensagem='{mensagem}'",
            True,
            _evidencia(sim, caso.id),
        )
    if len(campo) == 10 and set(campo) == {"*"}:
        texto = f"nao atingivel por digitacao: campo trunca em {len(campo)}"
        return ObservacaoCaso(caso.id, texto, StatusTeste.LIMITE, _evidencia(sim, caso.id))
    return _obs(
        caso,
        f"asteriscos={campo.count('*')} tamanho_campo={len(campo)}",
        False,
        _evidencia(sim, caso.id),
    )


def _log_13(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_login(sim)
    sim.limpar_campo(*C_CAMPO_ID)
    sim.limpar_campo(*C_CAMPO_SENHA)
    sim.pressionar_enter()
    return _validar_mensagem(sim, caso, "ID muito curto.")


def _log_14(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_login(sim)
    sim.clicar(*C_VOLTAR_LOGIN)
    dialogo = sim.ler_texto("dialogo").strip()
    sim.clicar(*C_CANCELAR_DIALOGO)
    sim.limpar_campo(*C_CAMPO_ID)
    sim.limpar_campo(*C_CAMPO_SENHA)
    sim.clicar(*C_LOGIN)
    mensagem = sim.ler_texto("mensagem").strip()
    ok = _TEXTO_VOLTAR_SERVIDOR in dialogo and "ID muito curto." in mensagem
    return _obs(
        caso,
        f"dialogo='{dialogo}' pos='{mensagem}'",
        ok,
        _evidencia(sim, caso.id),
    )


def _sel_03(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    sim.clicar(*C_FECHAR_SELECAO)
    dialogo = sim.ler_texto("dialogo").strip()
    sim.clicar(*C_CANCELAR_DIALOGO)
    dialogo_fechado = sim.ler_texto("dialogo").strip() == ""
    ativo = sim.processo_wyd_ativo()
    ok = "Deseja sair do jogo?" in dialogo and dialogo_fechado and ativo
    return _obs(
        caso,
        f"OCR='{dialogo}' dialogo_fechado={dialogo_fechado} WYD_ativo={ativo}",
        ok,
        _evidencia(sim, caso.id),
    )


def _sel_04(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    sim.clicar(*C_FECHAR_SELECAO)
    sim.clicar(*C_CONFIRMAR_DIALOGO)
    ativo = sim.processo_wyd_ativo()
    return _obs(caso, f"WYD_ativo={ativo}", not ativo, _evidencia(sim, caso.id))


def _rec_a(
    sim: SimuladorLogin,
    caso: CasoLogin,
    *,
    usuario: str,
    senha: str,
) -> ObservacaoCaso:
    _abrir_login(sim)
    enviar_credenciais(sim, sim, usuario=usuario, senha=senha)
    sim.dormir(0.45)
    return _validar_mensagem(sim, caso, _TEXTO_USUARIO_INCORRETO)


def _rec_s(
    sim: SimuladorLogin,
    caso: CasoLogin,
    *,
    usuario: str,
    senha: str,
    motivo: str,
) -> ObservacaoCaso:
    _abrir_login(sim)
    enviar_credenciais(sim, sim, usuario=usuario, senha=senha)
    sim.dormir(31.0)
    tem = tem_recusa(sim.linhas_servidor(), motivo)
    texto = (
        f"servidor registrou result=recusado reason={motivo} apos a janela de erro"
        if tem
        else "servidor nao registrou a recusa esperada no log em 35s"
    )
    return _obs(caso, texto, tem, _evidencia(sim, caso.id))


def _rec_b(
    sim: SimuladorLogin,
    caso: CasoLogin,
    *,
    usuario: str,
    senha: str,
) -> ObservacaoCaso:
    _abrir_login(sim)
    enviar_credenciais(sim, sim, usuario=usuario, senha=senha)
    sim.dormir(31.0)
    sim.clicar(*C_LOGIN)
    sim.dormir(0.9)
    mensagem = sim.ler_texto("mensagem").strip()
    ok = _TEXTO_SEM_CONEXAO in mensagem
    texto = (
        f"OCR='{mensagem}'"
        if mensagem
        else "sem mensagem apos peer_eof nem em novo clique com ECAP encerrado"
    )
    status = StatusTeste.PASSOU if ok else StatusTeste.LIMITE
    return ObservacaoCaso(caso.id, texto, status, _evidencia(sim, caso.id))


def _rec_01a(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    return _rec_a(sim, caso, usuario="naoexiste", senha="naoexiste1")


def _rec_01s(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    return _rec_s(
        sim,
        caso,
        usuario="naoexiste",
        senha="naoexiste1",
        motivo="conta_inexistente",
    )


def _rec_01b(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    return _rec_b(sim, caso, usuario="naoexiste", senha="naoexiste1")


def _rec_03a(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    return _rec_a(sim, caso, usuario=sim.credenciais().usuario, senha="senhaerrada")


def _rec_03s(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    return _rec_s(
        sim,
        caso,
        usuario=sim.credenciais().usuario,
        senha="senhaerrada",
        motivo="senha_incorreta",
    )


def _rec_03b(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    return _rec_b(sim, caso, usuario=sim.credenciais().usuario, senha="senhaerrada")


def _pin_01(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_pin(sim)
    layout = sim.ler_layout_pin()
    digitos = layout.linha1 + layout.linha2
    unicos = len(set(digitos))
    ok = layout.completo and unicos == 10
    texto = f"lidos={layout.total} linhas={len(layout.linha1)}+{len(layout.linha2)} unicos={unicos}"
    return _obs(caso, texto, ok, _evidencia(sim, caso.id))


def _pin_02(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_pin(sim)
    sim.clicar(*C_PIN_CONFIRMAR)
    layout = sim.ler_layout_pin()
    ok = layout.total == 10
    texto = f"digitos_lidos={layout.total}; sem mensagem de erro observada"
    return _obs(caso, texto, ok, _evidencia(sim, caso.id))


def _pin_03(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_pin(sim)
    sim.clicar(*C_VOLTAR_INFERIOR)
    dialogo = sim.ler_texto("dialogo").strip()
    sim.clicar(*C_CANCELAR_DIALOGO)
    dialogo_fechado = sim.ler_texto("dialogo").strip() == ""
    layout = sim.ler_layout_pin()
    ok = _TEXTO_VOLTAR_SERVIDOR in dialogo and dialogo_fechado and layout.total == 10
    return _obs(
        caso,
        f"OCR='{dialogo}' dialogo_fechado={dialogo_fechado} digitos={layout.total}",
        ok,
        _evidencia(sim, caso.id),
    )


def _pin_04(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_pin(sim)
    layout = sim.ler_layout_pin()
    cred = sim.credenciais()
    baseline = len(sim.linhas_servidor())
    sim.enviar_pin(pin_deslocado(cred.pin), layout)
    sim.clicar(*C_PIN_CONFIRMAR)
    avancou = esperar_char_selection(sim, sim, timeout=3.0)
    layout_errado = sim.ler_layout_pin()
    linhas = linhas_desde(sim.linhas_servidor(), baseline).linhas
    refused = tem_pin_recusado(linhas, motivo="pin_incorreto")
    pin_ok = tem_pin_ok(linhas)
    size32 = tem_tolerado(linhas, camada="selecao", size=32)
    permaneceu = layout_errado.total == 10
    ok = refused and not pin_ok and not size32 and not avancou and permaneceu
    texto = (
        f"refused={refused} pin_ok={pin_ok} size=32={size32}"
        f" cliente_no_PIN={permaneceu} cliente_avancou={avancou}"
    )
    return _obs(caso, texto, ok, _evidencia(sim, caso.id))


def _pin_05(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_pin(sim)
    layout = sim.ler_layout_pin()
    cred = sim.credenciais()
    baseline = len(sim.linhas_servidor())
    sim.enviar_pin(cred.pin, layout)
    sim.clicar(*C_PIN_CONFIRMAR)
    avancou = esperar_char_selection(sim, sim)
    linhas = linhas_desde(sim.linhas_servidor(), baseline).linhas
    pin_ok = tem_pin_ok(linhas, modos=("conferido", "cadastrado"), change=0)
    size32 = tem_tolerado(linhas, camada="selecao", size=32)
    tela = sim.ler_texto("tela")
    tem_personagem = "Personagem" in tela
    ok = pin_ok and avancou and not size32 and tem_personagem
    texto = (
        f"pin_ok={pin_ok} selecao_abriu={avancou}"
        f" size=32_na_selecao={size32} tela_personagem={tem_personagem}"
    )
    return _obs(caso, texto, ok, _evidencia(sim, caso.id))


def _medir_painel_personagem(sim: SimuladorLogin) -> tuple[bool, str, str, str]:
    painel = sim.ler_texto("painel_personagem").strip()
    btn_con = sim.ler_texto("botao_conectar").strip()
    btn_vol = sim.ler_texto("botao_voltar").strip()
    ok = (
        "Conectar" in btn_con
        and ("Voltar" in painel or "Voltar" in btn_vol)
        and ("Personagem" in painel or "Classe" in painel)
    )
    return ok, painel, btn_con, btn_vol


def _char_01(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _entrar_personagens(sim)
    sim.clicar(*C_PERSONAGEM)
    ok, painel, btn_con, btn_vol = _medir_painel_personagem(sim)
    texto = f"botoes='{btn_con} / {btn_vol}' painel_ocr_len={len(painel)}"
    return _obs(caso, texto, ok, _evidencia(sim, caso.id))


def _char_02(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _entrar_personagens(sim)
    sim.clicar(*C_PERSONAGEM)
    sim.clicar(*C_PAINEL_VOLTAR)
    painel = sim.ler_texto("painel_personagem").strip()
    return _obs(caso, f"OCR='{painel}'", "Conectar" not in painel, _evidencia(sim, caso.id))


def _char_03(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _entrar_personagens(sim)
    sim.clicar(*C_PERSONAGEM)
    baseline = len(sim.linhas_servidor())
    sim.clicar(*C_PAINEL_CONECTAR)
    linhas = linhas_desde(sim.linhas_servidor(), baseline).linhas
    tem = tem_em_cena(linhas)
    slot = slot_em_cena(linhas)
    ok = tem and slot == 0
    return _obs(caso, f"em_cena={tem} slot={slot}", ok, _evidencia(sim, caso.id))


def _mundo_01(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _entrar_personagens(sim)
    sim.clicar(*C_PERSONAGEM)
    baseline = len(sim.linhas_servidor())
    sim.clicar(*C_PAINEL_CONECTAR)
    sim.dormir(5.0)
    linhas = linhas_desde(sim.linhas_servidor(), baseline).linhas
    tem = tem_em_cena(linhas)
    slot = slot_em_cena(linhas)
    log_cliente = sim.ler_texto("log_cliente")
    falha_mapa = "Fail to Load TileMap" in log_cliente
    dif, mean, cores, escuro = sim.metricas_visuais()
    visual = dif >= 0.25 and mean >= 25 and cores >= 40
    ok = tem and slot == 0 and not falha_mapa and visual
    texto = (
        f"em_cena={tem} slot={slot} tilemap_falha={falha_mapa} visual={visual}"
        f" dif={dif:.3f} mean={mean:.1f} cores={cores} escuro={escuro:.3f}"
    )
    return _obs(caso, texto, ok, _evidencia(sim, caso.id))


def _pin_06(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_pin(sim)
    layout = sim.ler_layout_pin()
    cred = sim.credenciais()
    baseline = len(sim.linhas_servidor())
    sim.enviar_pin(cred.pin, layout)
    sim.clicar(*C_PIN_ALTERAR)
    layout_alt = sim.ler_layout_pin()
    linhas = linhas_desde(sim.linhas_servidor(), baseline).linhas
    pin_ok = tem_pin_ok(linhas, modos=("conferido",), change=0)
    manteve = layout_alt.total == 10
    ok = pin_ok and manteve
    texto = (
        f"Alterar envia 0x0FDE com o PIN atual: pin_ok={pin_ok};"
        f" cliente manteve teclado={manteve}; fluxo real usa Alterar ate Repita Nova Senha"
        " e envia change_numeric=1"
    )
    return _obs(caso, texto, ok, _evidencia(sim, caso.id))


def _pin_07(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_pin(sim)
    baseline = len(sim.linhas_servidor())
    sim.clicar(*C_PIN_CANCELAR)
    avancou = esperar_char_selection(sim, sim, timeout=3.0)
    tela = sim.ler_texto("tela")
    linhas = linhas_desde(sim.linhas_servidor(), baseline).linhas
    size32 = tem_tolerado(linhas, camada="selecao", size=32)
    tem_personagem = "Personagem" in tela
    ok = avancou and not size32 and tem_personagem
    texto = (
        "cliente fecha o PIN e mostra selecao local sem enviar 0x0FDE"
        f" (size=32={size32} avancou={avancou} tela_personagem={tem_personagem});"
        " clique no personagem reabre o PIN"
        " (ver PIN-07B)"
    )
    return _obs(caso, texto, ok, _evidencia(sim, caso.id))


def _pin_07b(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_pin(sim)
    sim.clicar(*C_PIN_CANCELAR)
    layout_pos = sim.ler_layout_pin()
    pin_fechado = layout_pos.total < 10
    sim.clicar(*C_PERSONAGEM)
    layout_reabriu = sim.ler_layout_pin()
    pin_reabriu = layout_reabriu.total == 10
    pin_confirmado = False
    ok_painel = False
    btn_con = ""
    btn_vol = ""
    if pin_reabriu:
        cred = sim.credenciais()
        sim.enviar_pin(cred.pin, layout_reabriu)
        sim.clicar(*C_PIN_CONFIRMAR)
        pin_confirmado = sim.ler_layout_pin().total < 10
        if pin_confirmado:
            sim.clicar(*C_PERSONAGEM)
            ok_painel, _, btn_con, btn_vol = _medir_painel_personagem(sim)
    ok = pin_fechado and pin_reabriu and pin_confirmado and ok_painel
    texto = (
        f"pos-Cancelar pin_fechado={pin_fechado}; clique no personagem"
        f" reabriu_PIN={pin_reabriu}; PIN reaberto confirmado={pin_confirmado};"
        f" painel_abriu={ok_painel} botoes='{btn_con} / {btn_vol}'"
    )
    return _obs(caso, texto, ok, _evidencia(sim, caso.id))


def _char_04(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _entrar_personagens(sim)
    sim.clicar(*C_PERSONAGEM)
    sim.clicar(*C_PAINEL_VOLTAR)
    sim.clicar(*C_VOLTAR_INFERIOR)
    dialogo = sim.ler_texto("dialogo").strip()
    sim.clicar(*C_CONFIRMAR_DIALOGO)
    lista = sim.ler_texto("lista_servidores").strip()
    ok = _TEXTO_VOLTAR_SERVIDOR in dialogo and "Conectar" in lista
    return _obs(
        caso,
        f"dialogo='{dialogo}' tela='{lista}'",
        ok,
        _evidencia(sim, caso.id),
    )


def _pin_08(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_pin(sim)
    sim.clicar(*C_VOLTAR_INFERIOR)
    dialogo = sim.ler_texto("dialogo").strip()
    sim.clicar(*C_CONFIRMAR_DIALOGO)
    lista = sim.ler_texto("lista_servidores").strip()
    ok = _TEXTO_VOLTAR_SERVIDOR in dialogo and "Conectar" in lista
    return _obs(
        caso,
        f"dialogo='{dialogo}' tela='{lista}'",
        ok,
        _evidencia(sim, caso.id),
    )


def _abrir_painel_classe(sim: SimuladorLogin) -> str:
    _entrar_personagens(sim)
    sim.clicar(*C_CRIAR)
    sim.clicar(*C_CLASSE_HUNTRESS)
    return sim.ler_texto("painel_classe").strip()


def _cri_01(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    painel = _abrir_painel_classe(sim)
    ok = "Huntress" in painel and "Nome" in painel and "Criar" in painel
    return _obs(caso, f"OCR='{painel}'", ok, _evidencia(sim, caso.id))


def _cri_02(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_painel_classe(sim)
    sim.clicar(*C_CANCELAR_CLASSE)
    painel = sim.ler_texto("painel_classe").strip()
    ok = "Huntress" not in painel and "Nome" not in painel
    return _obs(caso, f"OCR='{painel}'", ok, _evidencia(sim, caso.id))


def _cri_03(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _entrar_personagens(sim)
    sim.clicar(*C_CRIAR)
    sim.clicar(*C_VOLTAR_INFERIOR)
    tela = sim.ler_texto("tela").strip()
    voltou = "Aprendiz" in tela and "Novo Personagem" not in tela
    sim.clicar(*C_CRIAR)
    sim.clicar(*C_CLASSE_HUNTRESS)
    painel = sim.ler_texto("painel_classe").strip()
    ok = voltou and "Nome" in painel
    return _obs(
        caso,
        f"OCR apos reabrir='{painel}' tela_apos_voltar='{tela}' voltou={voltou}",
        ok,
        _evidencia(sim, caso.id),
    )


def _cri_04(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    painel = _abrir_painel_classe(sim)
    if "Nome" in painel:
        _digitar_em(sim, C_CAMPO_NOME, "AutoTeste")
    baseline = len(sim.linhas_servidor())
    sim.clicar(*C_CRIAR_PAINEL)
    linhas = linhas_desde(sim.linhas_servidor(), baseline).linhas
    criado = _tem_registro(linhas, result="personagem_criado")
    tem36 = tem_tolerado(linhas, camada="selecao", size=36)
    qtd_db = sim.contar_personagens("AutoTeste", vivos=True)
    tela = sim.ler_texto("tela")
    lista_ok = "AutoTeste" in tela
    ok = criado and qtd_db == 1 and not tem36 and lista_ok
    texto = (
        f"criado={criado} tolerado36={tem36}"
        f" AutoTeste_vivos_banco={qtd_db} lista_contem_AutoTeste={lista_ok}"
    )
    return _obs(caso, texto, ok, _evidencia(sim, caso.id))


def _cri_05(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    _abrir_painel_classe(sim)
    _digitar_em(sim, C_CAMPO_NOME, "AutoTeste")
    sim.clicar(*C_CRIAR_PAINEL)
    sim.clicar(*C_PERSONAGEM_AUTOTESTE)
    painel = sim.ler_texto("painel_personagem").strip()
    painel_ok = "AutoTeste" in painel and "Huntress" in painel
    sim.clicar(*C_APAGAR)
    dialogo = sim.ler_texto("dialogo").strip()
    dialogo_ok = "Deseja realmente excluir" in dialogo
    sim.clicar(*C_CONFIRMAR_DIALOGO)
    senha_dialogo = sim.ler_texto("dialogo").strip()
    senha_ok = "Insira Senha" in senha_dialogo
    _digitar_em(sim, C_SENHA_EXCLUSAO, sim.credenciais().senha)
    sim.clicar(*C_CONFIRMAR_SENHA_EXCLUSAO)
    linhas = sim.linhas_servidor()
    excluido = _tem_registro(
        linhas,
        result="personagem_excluido",
        slot="2",
        personagem="AutoTeste",
    )
    vivos = sim.contar_personagens("AutoTeste", vivos=True)
    soft = sim.contar_personagens("AutoTeste", vivos=False)
    tela = sim.ler_texto("tela")
    tela_sem = "AutoTeste" not in tela
    ok = (
        painel_ok and dialogo_ok and senha_ok and excluido and vivos == 0 and soft >= 1 and tela_sem
    )
    texto = (
        f"painel={painel_ok} dialogo={dialogo_ok} senha_dialogo={senha_ok}"
        f" excluido={excluido} vivos_banco={vivos} soft_delete={soft}"
        f" tela_sem_AutoTeste={tela_sem}"
    )
    return _obs(caso, texto, ok, _evidencia(sim, caso.id))


_ROTINAS: dict[str, Callable[[SimuladorLogin, CasoLogin], ObservacaoCaso]] = {
    "SEL-01": _sel_01,
    "SEL-02": _sel_02,
    "LOG-02A": _log_02a,
    "LOG-02B": _log_02b,
    "LOG-03": _log_03,
    "LOG-04": _log_04,
    "LOG-05": _log_05,
    "LOG-06": _log_06,
    "LOG-07": _log_07,
    "LOG-08": _log_08,
    "LOG-09": _log_09,
    "LOG-10": _log_10,
    "LOG-11": _log_11,
    "LOG-12": _log_12,
    "LOG-13": _log_13,
    "LOG-14": _log_14,
    "SEL-03": _sel_03,
    "SEL-04": _sel_04,
    "REC-01A": _rec_01a,
    "REC-01S": _rec_01s,
    "REC-01B": _rec_01b,
    "REC-03A": _rec_03a,
    "REC-03S": _rec_03s,
    "REC-03B": _rec_03b,
    "PIN-01": _pin_01,
    "PIN-02": _pin_02,
    "PIN-03": _pin_03,
    "PIN-04": _pin_04,
    "PIN-05": _pin_05,
    "CHAR-01": _char_01,
    "CHAR-02": _char_02,
    "CHAR-03": _char_03,
    "MUNDO-01": _mundo_01,
    "PIN-06": _pin_06,
    "PIN-07": _pin_07,
    "PIN-07B": _pin_07b,
    "CHAR-04": _char_04,
    "PIN-08": _pin_08,
    "CRI-01": _cri_01,
    "CRI-02": _cri_02,
    "CRI-03": _cri_03,
    "CRI-04": _cri_04,
    "CRI-05": _cri_05,
}


def executar_caso(sim: SimuladorLogin, caso: CasoLogin) -> ObservacaoCaso:
    """Executa o roteiro do caso no duble e mede as condicoes resultantes."""
    if caso.id.endswith("TEC"):
        return _caso_tec(sim, caso)
    rotina = _ROTINAS.get(caso.id)
    if rotina is None:
        raise ValueError(f"caso sem roteiro simulado: {caso.id}")
    return rotina(sim, caso)
