"""Simulador de UI/OCR/log/relogio para a suite sintetica de login da F4.

Nenhum cliente, ECAP ou `wyd-captura` real e chamado. O duble mantem estado de
tela, campos, dialogos, layout do PIN, log do servidor, banco de personagens e
parada de sessao; os roteiros de `casos_login_simulados` executam acoes nesse
estado e medem as condicoes resultantes em vez de devolver respostas fixas.
"""

from __future__ import annotations

import json
from pathlib import Path

from wyd_automacao.adaptadores.casos_login_simulados import executar_caso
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
from wyd_automacao.dominio.login import (
    Credenciais,
    LayoutPin,
    MetricasRetry,
    ObservacaoCaso,
    ResultadoParada,
)

_LAYOUT_PIN = LayoutPin("12345", "67890")
_LAYOUT_SEPARADO = LayoutPin("123", "45")
_LIMITE_ID = 12
_LIMITE_SENHA = 10
_LIMITE_NOME = 12
_MIN_ID = 4
_MIN_SENHA = 4
_JANELA_ERRO_MS = 30_000


class SimuladorLogin:
    """Implementa as portas de UI/OCR, relogio, executor e cenario de retry."""

    def __init__(
        self,
        *,
        evidencias_dir: str = "",
        credenciais: Credenciais | None = None,
    ) -> None:
        self._credenciais = credenciais or Credenciais("usuario-simulado", "senha-simulada", "1234")
        self._dir_evidencia = Path(evidencias_dir) if evidencias_dir else Path(".")
        self._pin_atual = self._credenciais.pin
        self._reiniciar_estado()

    def _reiniciar_estado(self) -> None:
        self._tempo_ms = 0
        self._atraso_ms = 0
        self._proxying_em_ms: int | None = None
        self._proxying_registrado = False
        self._focos = 0
        self._marcas: list[tuple[str, int]] = []
        self._envios_ms: list[int] = []
        self._cliques: list[tuple[int, int, int]] = []
        self._eventos: list[str] = []
        self._log_servidor: list[str] = []
        self._tela = "selecao"
        self._grupo_aberto = False
        self._canal = ""
        self._dialogo = ""
        self._mensagem = ""
        self._campo_foco = ""
        self._campo_id = ""
        self._campo_senha = ""
        self._campo_nome = ""
        self._campo_senha_exclusao = ""
        self._pin_digitado = ""
        self._pin_nova_escolhido = ""
        self._pin_liberado = False
        self._painel_personagem = False
        self._painel_classe = False
        self._personagem_selecionado = ""
        self._processo_wyd_ativo = True
        self._ecap_ativo = True
        self._servidor_disponivel = True
        self._erro_janela_ate_ms: int | None = None
        self._recusa_pendente: tuple[str, str] | None = None
        self._personagens: dict[str, dict[str, bool]] = {}
        self._sessao_completa = False
        self._mundo_dif = 0.62
        self._mundo_mean = 42.0
        self._mundo_cores = 120
        self._mundo_escuro = 0.18
        self._log_cliente = "WYD.log: mundo carregado"

    # --- Relogio virtual -------------------------------------------------
    def dormir(self, segundos: float) -> None:
        self._tempo_ms += round(segundos * 1000)
        self._atualizar_eventos()

    def agora_utc(self) -> str:
        return "2026-12-24T12:00:00.000Z"

    # --- Cenario de retry ------------------------------------------------
    def preparar(self, *, atraso_ms: int, evidencia_dir: str) -> None:
        self._dir_evidencia = Path(evidencia_dir)
        self._reiniciar_estado()
        self._atraso_ms = atraso_ms

    def metricas(self) -> MetricasRetry:
        self._atualizar_eventos()
        return MetricasRetry(
            marcas=tuple(self._marcas),
            envios_ms=tuple(self._envios_ms),
            cliques=tuple(self._cliques),
            focos=self._focos,
            total_ms=self._tempo_ms,
            eventos=tuple(self._eventos),
        )

    def _atualizar_eventos(self) -> None:
        if (
            self._proxying_em_ms is not None
            and not self._proxying_registrado
            and self._tempo_ms >= self._proxying_em_ms
        ):
            self._proxying_registrado = True
            self._eventos.append(json.dumps({"event": "status", "state": "proxying"}))
        if self._erro_janela_ate_ms is not None and self._tempo_ms >= self._erro_janela_ate_ms:
            if self._recusa_pendente is not None:
                motivo, usuario = self._recusa_pendente
                self._log_servidor.append(
                    f"event=login result=recusado account={usuario} reason={motivo}"
                )
            self._recusa_pendente = None
            self._erro_janela_ate_ms = None
            self._ecap_ativo = False
            self._servidor_disponivel = False

    # --- InterfaceLogin --------------------------------------------------
    def focar(self) -> None:
        self._focos += 1

    def clicar(self, x: int, y: int) -> None:
        ponto = (x, y)
        self._cliques.append((x, y, self._tempo_ms))
        if self._dialogo:
            self._clicar_dialogo(ponto)
            return
        if self._tela == "selecao":
            self._clicar_selecao(ponto)
        elif self._tela == "login":
            self._clicar_login(ponto)
        elif self._tela in ("pin", "nova", "repita"):
            self._clicar_pin(ponto)
        elif self._tela == "personagens":
            self._clicar_personagens(ponto)
        elif self._tela == "criacao":
            self._clicar_criacao(ponto)

    def _clicar_selecao(self, ponto: tuple[int, int]) -> None:
        if ponto == C_GRUPO_WYD:
            self._grupo_aberto = True
        elif ponto == C_CANAL_1 and self._grupo_aberto:
            self._canal = "WYD-1"
        elif ponto == C_CANAL_2 and self._grupo_aberto:
            self._canal = "WYD-2"
        elif ponto == C_CONECTAR_SELECAO and self._grupo_aberto and self._canal:
            self._tela = "login"
            self._campo_id = ""
            self._campo_senha = ""
            self._campo_foco = ""
            self._mensagem = ""
        elif ponto == C_FECHAR_SELECAO:
            self._dialogo = "sair"

    def _clicar_login(self, ponto: tuple[int, int]) -> None:
        if ponto == C_CAMPO_ID:
            self._campo_foco = "id"
        elif ponto == C_CAMPO_SENHA:
            self._campo_foco = "senha"
        elif ponto == C_LOGIN:
            self._submeter_login()
        elif ponto == C_NOVO_ID:
            self._dialogo = "novo_id"
        elif ponto == C_VOLTAR_LOGIN:
            self._dialogo = "voltar"

    def _clicar_pin(self, ponto: tuple[int, int]) -> None:
        if ponto == C_PIN_ALTERAR:
            self._alterar_pin()
        elif ponto == C_PIN_CONFIRMAR:
            self._confirmar_pin()
        elif ponto == C_PIN_CANCELAR and self._tela == "pin":
            self._pin_liberado = False
            self._pin_digitado = ""
            self._tela = "personagens"
        elif ponto == C_VOLTAR_INFERIOR and self._tela == "pin":
            self._dialogo = "selecionar_outro"

    def _alterar_pin(self) -> None:
        if self._tela == "pin":
            if self._pin_digitado == self._pin_atual:
                self._log_servidor.append(
                    f"event=pin result=ok account={self._credenciais.usuario}"
                    " mode=conferido change=0"
                )
                self._tela = "nova"
                self._pin_digitado = ""
            else:
                self._log_servidor.append(
                    f"event=pin result=refused account={self._credenciais.usuario}"
                    " reason=pin_incorreto"
                )
        elif self._tela == "nova":
            self._pin_nova_escolhido = self._pin_digitado
            self._tela = "repita"
            self._pin_digitado = ""
        elif self._tela == "repita":
            if self._pin_digitado == self._pin_nova_escolhido:
                self._log_servidor.append(
                    f"event=pin result=ok account={self._credenciais.usuario}"
                    " mode=alterado change=1"
                )
                self._pin_atual = self._pin_digitado
                self._tela = "personagens"
                self._pin_liberado = True
                self._grupo_aberto = False
            else:
                self._log_servidor.append(
                    f"event=pin result=refused account={self._credenciais.usuario}"
                    " reason=pin_incorreto"
                )

    def _confirmar_pin(self) -> None:
        if self._tela != "pin":
            return
        if not self._pin_digitado:
            self._mensagem = ""
            return
        if self._pin_digitado == self._pin_atual:
            self._log_servidor.append(
                f"event=pin result=ok account={self._credenciais.usuario} mode=cadastrado change=0"
            )
            self._pin_liberado = True
            self._pin_digitado = ""
            self._painel_personagem = False
            self._tela = "personagens"
        else:
            self._log_servidor.append(
                f"event=pin result=refused account={self._credenciais.usuario} reason=pin_incorreto"
            )
            self._pin_liberado = False

    def _clicar_personagens(self, ponto: tuple[int, int]) -> None:
        if self._painel_personagem:
            if ponto == C_PAINEL_VOLTAR:
                self._painel_personagem = False
                self._personagem_selecionado = ""
                self._campo_foco = ""
            elif ponto == C_PAINEL_CONECTAR:
                self._log_servidor.append(
                    f"event=character result=em_cena slot=0 account={self._credenciais.usuario}"
                )
                self._tela = "mundo"
                self._painel_personagem = False
                self._campo_foco = ""
            elif ponto == C_APAGAR:
                self._dialogo = "excluir"
            return
        if ponto == C_PERSONAGEM:
            if self._pin_liberado:
                self._painel_personagem = True
                self._personagem_selecionado = "Aprendiz"
            else:
                self._tela = "pin"
                self._pin_digitado = ""
                self._pin_nova_escolhido = ""
                self._pin_liberado = False
        elif ponto == C_PERSONAGEM_AUTOTESTE:
            dados = self._personagens.get("AutoTeste")
            if dados is not None and dados["vivo"] and self._pin_liberado:
                self._painel_personagem = True
                self._personagem_selecionado = "AutoTeste"
        elif ponto == C_VOLTAR_INFERIOR:
            self._dialogo = "selecionar_outro"
        elif ponto == C_CRIAR:
            self._tela = "criacao"
            self._painel_classe = False
            self._campo_nome = ""
            self._campo_foco = ""

    def _clicar_criacao(self, ponto: tuple[int, int]) -> None:
        if self._painel_classe:
            if ponto == C_CAMPO_NOME:
                self._campo_foco = "nome"
            elif ponto == C_CRIAR_PAINEL:
                self._criar_personagem()
            elif ponto == C_CANCELAR_CLASSE:
                self._painel_classe = False
                self._campo_foco = ""
            return
        if ponto == C_CLASSE_HUNTRESS:
            self._painel_classe = True
            self._campo_nome = ""
            self._campo_foco = ""
        elif ponto == C_VOLTAR_INFERIOR:
            self._tela = "personagens"
            self._painel_classe = False
            self._campo_foco = ""

    def _criar_personagem(self) -> None:
        nome = self._campo_nome.strip()
        if not nome:
            return
        self._personagens[nome] = {"vivo": True, "soft_deleted": False}
        self._log_servidor.append(
            f"event=character result=personagem_criado slot=2"
            f" personagem={nome} account={self._credenciais.usuario}"
        )
        self._painel_classe = False
        self._campo_nome = ""
        self._campo_foco = ""
        self._tela = "personagens"

    def _clicar_dialogo(self, ponto: tuple[int, int]) -> None:
        if self._dialogo == "senha_exclusao":
            if ponto == C_SENHA_EXCLUSAO:
                self._campo_foco = "senha_exclusao"
            elif ponto == C_CONFIRMAR_SENHA_EXCLUSAO:
                self._confirmar_exclusao()
            return
        if ponto == C_CANCELAR_DIALOGO:
            self._dialogo = ""
            self._campo_foco = ""
            return
        if ponto != C_CONFIRMAR_DIALOGO:
            return
        dialogo = self._dialogo
        self._dialogo = ""
        if dialogo == "voltar":
            self._tela = "selecao"
            self._grupo_aberto = True
            self._campo_foco = ""
        elif dialogo == "novo_id":
            self._mensagem = "Cadastro aberto no navegador padrao"
        elif dialogo == "sair":
            self._processo_wyd_ativo = False
            self._tela = "fechado"
            self._campo_foco = ""
        elif dialogo == "selecionar_outro":
            self._tela = "selecao"
            self._grupo_aberto = True
            self._painel_personagem = False
            self._painel_classe = False
            self._pin_digitado = ""
            self._campo_foco = ""
        elif dialogo == "excluir":
            self._dialogo = "senha_exclusao"
            self._campo_senha_exclusao = ""
            self._campo_foco = ""

    def _confirmar_exclusao(self) -> None:
        senha_ok = self._campo_senha_exclusao == self._credenciais.senha
        alvo = self._personagem_selecionado
        dados = self._personagens.get(alvo)
        if (
            senha_ok
            and alvo == "AutoTeste"
            and dados is not None
            and dados["vivo"]
            and not dados["soft_deleted"]
        ):
            dados["vivo"] = False
            dados["soft_deleted"] = True
            self._log_servidor.append(
                f"event=character result=personagem_excluido slot=2"
                f" personagem={alvo} account={self._credenciais.usuario}"
            )
            self._painel_personagem = False
            self._personagem_selecionado = ""
            self._campo_senha_exclusao = ""
            self._campo_foco = ""
            self._dialogo = ""
            self._tela = "personagens"
        else:
            self._mensagem = "Senha incorreta."

    def enviar_login(self, usuario: str, senha: str) -> None:
        self._envios_ms.append(self._tempo_ms)
        self._proxying_em_ms = self._tempo_ms + self._atraso_ms
        self._proxying_registrado = False
        if self._tela == "login":
            self._autenticar(usuario, senha)
        self._atualizar_eventos()

    def _autenticar(self, usuario: str, senha: str) -> None:
        self._campo_id = usuario[:_LIMITE_ID]
        self._campo_senha = senha[:_LIMITE_SENHA]
        self._mensagem = ""
        if usuario == self._credenciais.usuario and senha == self._credenciais.senha:
            self._tela = "pin"
            self._pin_digitado = ""
            self._pin_nova_escolhido = ""
            self._pin_liberado = False
            self._log_servidor.append(f"event=login result=ok account={usuario}")
            return
        motivo = "conta_inexistente" if usuario != self._credenciais.usuario else "senha_incorreta"
        self._mensagem = "Usuário ou senha incorretos."
        self._recusa_pendente = (motivo, usuario)
        self._erro_janela_ate_ms = self._tempo_ms + _JANELA_ERRO_MS
        self._ecap_ativo = True
        self._servidor_disponivel = True

    def _submeter_login(self) -> None:
        self._mensagem = ""
        if len(self._campo_id) < _MIN_ID:
            self._mensagem = "ID muito curto."
            return
        if len(self._campo_id) > _LIMITE_ID:
            self._mensagem = "ID muito longo."
            return
        if len(self._campo_senha) < _MIN_SENHA:
            self._mensagem = "Senha muito curta."
            return
        if len(self._campo_senha) > _LIMITE_SENHA:
            self._mensagem = "Senha muito longa."
            return
        if not self._servidor_disponivel:
            self._mensagem = "Falha ao tentar conectar."
            return
        self._autenticar(self._campo_id, self._campo_senha)

    def pressionar_enter(self) -> None:
        if self._tela == "login":
            self._submeter_login()

    def limpar_campo(self, x: int, y: int) -> None:
        ponto = (x, y)
        self.clicar(x, y)
        if ponto == C_CAMPO_ID:
            self._campo_id = ""
        elif ponto == C_CAMPO_SENHA:
            self._campo_senha = ""
        elif ponto == C_CAMPO_NOME:
            self._campo_nome = ""
        elif ponto == C_SENHA_EXCLUSAO:
            self._campo_senha_exclusao = ""

    def digitar(self, texto: str) -> None:
        if self._dialogo == "senha_exclusao" and self._campo_foco == "senha_exclusao":
            self._campo_senha_exclusao = (self._campo_senha_exclusao + texto)[:64]
            return
        if self._tela == "login":
            if self._campo_foco == "id":
                self._campo_id = (self._campo_id + texto)[:_LIMITE_ID]
            elif self._campo_foco == "senha":
                self._campo_senha = (self._campo_senha + texto)[:_LIMITE_SENHA]
        elif self._tela == "criacao" and self._campo_foco == "nome":
            self._campo_nome = (self._campo_nome + texto)[:_LIMITE_NOME]

    def digitar_campo(self, x: int, y: int, texto: str) -> None:
        self.clicar(x, y)
        self.digitar(texto)

    def enviar_pin(self, pin: str, layout: LayoutPin) -> None:
        digitos = layout.linha1 + layout.linha2
        if layout.completo and len(set(digitos)) == 10:
            self._pin_digitado = pin
        else:
            self._pin_digitado = ""

    def ler_layout_pin(self) -> LayoutPin:
        if self._tela in ("pin", "nova", "repita"):
            return _LAYOUT_PIN
        return _LAYOUT_SEPARADO

    def ler_texto(self, regiao: str) -> str:
        """OCR sintetico da regiao pedida; le sempre o estado atual do duble."""
        if regiao == "lista_servidores":
            if self._tela == "selecao" and self._grupo_aberto:
                return "Servidor WYD Canal WYD-1 WYD-2 Conectar Fechar"
            return "Selecao de servidor"
        if regiao == "dialogo":
            return {
                "voltar": "Selecionar outro servidor? Confirmar Cancelar",
                "selecionar_outro": "Selecionar outro servidor? Confirmar Cancelar",
                "novo_id": (
                    "Novo cadastro somente via website. Gostaria de se cadastrar?"
                    " Confirmar Cancelar"
                ),
                "sair": "Deseja sair do jogo? Confirmar Cancelar",
                "excluir": "Deseja realmente excluir AutoTeste? Confirmar Cancelar",
                "senha_exclusao": "Insira Senha Confirmar Cancelar",
            }.get(self._dialogo, "")
        if regiao == "mensagem":
            return self._mensagem
        if regiao == "campo_id":
            return self._campo_id
        if regiao == "campo_senha":
            return "*" * len(self._campo_senha)
        if regiao == "painel_personagem":
            if not self._painel_personagem:
                return ""
            if self._personagem_selecionado == "AutoTeste":
                return "Personagem AutoTeste Classe Huntress"
            return "Personagem Aprendiz Classe Aprendiz"
        if regiao == "botao_conectar":
            return "Conectar" if self._painel_personagem else ""
        if regiao == "botao_voltar":
            return "Voltar" if self._painel_personagem else ""
        if regiao == "painel_classe":
            if self._painel_classe:
                return "Novo Personagem Huntress Nome Criar"
            return ""
        if regiao == "log_cliente":
            return self._log_cliente
        if regiao == "tela":
            if self._tela == "selecao":
                return "Selecao de servidor"
            if self._tela == "login":
                return "Login ID Senha Login Novo ID Voltar"
            if self._tela == "pin":
                return "PIN Confirmar Cancelar Alterar"
            if self._tela == "nova":
                return "Insira Nova Senha"
            if self._tela == "repita":
                return "Repita Nova Senha"
            if self._tela == "personagens":
                vivos = [
                    nome
                    for nome, dados in self._personagens.items()
                    if dados["vivo"] and not dados["soft_deleted"]
                ]
                return " ".join(["Personagem Aprendiz Classe Aprendiz", *vivos])
            if self._tela == "criacao":
                return "Novo Personagem"
            if self._tela == "mundo":
                return "Mundo"
            return "Cliente encerrado"
        return ""

    def processo_wyd_ativo(self) -> bool:
        return self._processo_wyd_ativo

    def metricas_visuais(self) -> tuple[float, float, int, float]:
        return (self._mundo_dif, self._mundo_mean, self._mundo_cores, self._mundo_escuro)

    def contar_personagens(self, nome: str, *, vivos: bool = True) -> int:
        dados = self._personagens.get(nome)
        if dados is None:
            return 0
        if vivos:
            return int(dados["vivo"] and not dados["soft_deleted"])
        return int(dados["soft_deleted"])

    def salvar_tela(self, nome: str) -> str:
        return str(self._dir_evidencia / f"{nome}.png")

    def caminho_evidencia(self, nome: str) -> str:
        return str(self._dir_evidencia / nome)

    def marcar(self, nome: str) -> None:
        self._marcas.append((nome, self._tempo_ms))
        self._eventos.append(json.dumps({"event": "marked", "name": nome}))

    def tem_proxying(self) -> bool:
        self._atualizar_eventos()
        return self._proxying_registrado

    def linhas_servidor(self) -> tuple[str, ...]:
        self._atualizar_eventos()
        return tuple(self._log_servidor)

    def abrir_contexto_pin(self, nome: str, evidencia: str) -> LayoutPin:
        _ = (nome, evidencia)
        self._tela = "pin"
        self._dialogo = ""
        self._painel_personagem = False
        self._pin_digitado = ""
        self._pin_nova_escolhido = ""
        self._pin_liberado = False
        return self.ler_layout_pin()

    def marcar_sessao_completa(self) -> None:
        self._sessao_completa = True

    def encerrar_sessao(self, motivo: str) -> ResultadoParada:
        completa = self._sessao_completa
        self._sessao_completa = False
        self._tela = "selecao"
        self._dialogo = ""
        self._painel_personagem = False
        self._painel_classe = False
        self._pin_liberado = False
        return ResultadoParada(
            completa=completa,
            motivo=motivo or "stop",
            verify_exit=0,
            restore_exit=0,
            cliente_restaurado=True,
            serverlist_original=True,
            sn_original=True,
            ecap_ativo=False,
            wyd_ativo=False,
        )

    def credenciais(self) -> Credenciais:
        return Credenciais(self._credenciais.usuario, self._credenciais.senha, self._pin_atual)

    # --- ExecutorCasos ---------------------------------------------------
    def executar(self, caso: CasoLogin) -> ObservacaoCaso:
        self._reiniciar_estado()
        return executar_caso(self, caso)
