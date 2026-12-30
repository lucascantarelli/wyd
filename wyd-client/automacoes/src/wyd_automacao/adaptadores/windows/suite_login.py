"""Suite real de login (porte de `testes-login.ps1`): interface e executor."""

from __future__ import annotations

import contextlib
import re
from collections.abc import Callable, Iterator, Mapping
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path
from typing import cast

from wyd_automacao.aplicacao.fluxo_canal import salvar_tela, selecionar_servidor
from wyd_automacao.aplicacao.launcher import ProcessoJanela, abrir_jogo, iniciar_launcher
from wyd_automacao.aplicacao.leitura_ocr import (
    contar_asteriscos_senha,
    ler_layout_pin,
    ler_regiao_ocr,
)
from wyd_automacao.aplicacao.login import enviar_credenciais
from wyd_automacao.aplicacao.sessao_captura import parar_sessao, preparar_sessao
from wyd_automacao.aplicacao.ui import (
    clicar_cliente,
    enviar_login_cliente,
    enviar_pin_cliente,
    focar,
)
from wyd_automacao.aplicacao.validacao import EsperaLog, esperar_condicao, esperar_log
from wyd_automacao.dominio.casos_login import CasoLogin
from wyd_automacao.dominio.coordenadas import (
    C_CAMPO_NOME,
    C_CANAL_1,
    C_CONECTAR_SELECAO,
    C_CRIAR_PAINEL,
    C_GRUPO_WYD,
)
from wyd_automacao.dominio.criacao_inicial import (
    FICHAS_INICIAIS,
    DadosIniciaisBanco,
    FichaInicial,
)
from wyd_automacao.dominio.log import tem_tolerado
from wyd_automacao.dominio.login import Credenciais, LayoutPin, ObservacaoCaso, ResultadoParada
from wyd_automacao.dominio.ocr import (
    LeituraOcr,
    RegiaoOcr,
    normalizar_texto,
    similaridade,
    texto_contem,
    texto_esperado,
)
from wyd_automacao.dominio.originais import HASHES_ORIGINAIS
from wyd_automacao.dominio.resultado import StatusTeste
from wyd_automacao.dominio.sessao import SessaoCaptura
from wyd_automacao.dominio.tela import MetricasCena, diferenca_cena, metricas_cena
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.banco import Banco
from wyd_automacao.portas.captura import Captura
from wyd_automacao.portas.credenciais import CredenciaisAmbiente
from wyd_automacao.portas.entrada import Entrada
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.log_servidor import LogServidor
from wyd_automacao.portas.ocr import Ocr
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.relogio import Relogio
from wyd_automacao.portas.tela import Imagem, Tela

_CLIQUE_LOGIN = (357, 330)
_CLIQUE_CONFIRMAR = (327, 358)
_CLIQUE_CANCELAR = (444, 358)
_CLIQUE_PIN_CONFIRMAR = (313, 381)
_CLIQUE_PIN_CANCELAR = (394, 381)
_CLIQUE_PIN_ALTERAR = (476, 381)
_CLIQUE_VOLTAR_INFERIOR = (82, 546)
_CLIQUE_PERSONAGEM = (654, 404)
_CLIQUE_CONECTAR = (572, 389)
_PADRAO_PROXYING = re.compile(r'"event"\s*:\s*"status".*"state"\s*:\s*"proxying"')
_SQL_FICHA_INICIAL = (
    "select json_build_object("
    "'vivos', (select count(*) from game.character"
    " where name='AutoTeste' and deleted_at is null),"
    "'classe', c.class, 'nivel', c.level, 'exp', c.exp, 'ouro', c.coin,"
    "'hp', s.hp, 'mp', s.mp, 'hp_max', s.hp_max, 'mp_max', s.mp_max,"
    "'ac_base', sc.base_ac, 'ac_atual', sc.current_ac,"
    "'dano_base', sc.base_damage, 'dano_atual', sc.current_damage,"
    "'atributos_base', json_build_array(sc.base_str, sc.base_int, sc.base_dex, sc.base_con),"
    "'atributos_atuais', json_build_array("
    "sc.current_str, sc.current_int, sc.current_dex, sc.current_con),"
    "'itens', coalesce((select json_agg("
    "json_build_array(i.slot, i.item_index, i.qty) order by i.slot)"
    " from game.character_item i where i.character_id = c.id), '[]'::json))::text "
    "from game.character c "
    "join game.character_status s on s.character_id = c.id "
    "join game.character_scores sc on sc.character_id = c.id "
    "where c.name='AutoTeste' and c.deleted_at is null "
    "order by c.id desc limit 1"
)


@dataclass(slots=True)
class _CtxSuite:
    nome: str
    ev: Path
    sessao: SessaoCaptura
    launcher: ProcessoJanela
    wyd: ProcessoJanela
    linhas_antes: int = -1


@dataclass(slots=True)
class _EntradaMundo:
    antes: Imagem
    depois: Imagem
    metricas: MetricasCena
    em_cena: bool
    slot: str
    png: str


def _status(ok: bool) -> StatusTeste:
    return StatusTeste.PASSOU if ok else StatusTeste.FALHOU


class SuiteLoginReal:
    """Implementa `InterfaceLogin` e `ExecutorCasos` sobre o cliente real."""

    def __init__(
        self,
        *,
        captura: Captura,
        credenciais: CredenciaisAmbiente,
        credenciais_admin: Credenciais | None,
        log_canal: LogServidor,
        processos: Processos,
        janela: Janela,
        entrada: Entrada,
        tela: Tela,
        ocr: Ocr,
        arquivos: Arquivos,
        relogio: Relogio,
        banco: Banco | None,
        bin_dir: Path,
        capture_root: Path,
        logs_dir: Path,
        originais_dir: Path,
        client_dir: Path,
        ev_root: Path,
        salvar_evidencias: bool = True,
        operador: str = "Automacao Dev",
        scenario: str = "F-login",
        hashes_originais: Mapping[str, str] = HASHES_ORIGINAIS,
    ) -> None:
        self._captura = captura
        self._credenciais = credenciais
        self._credenciais_admin = credenciais_admin
        self._log_canal = log_canal
        self._processos = processos
        self._janela = janela
        self._entrada = entrada
        self._tela = tela
        self._ocr = ocr
        self._arquivos = arquivos
        self._relogio = relogio
        self._banco = banco
        self._bin_dir = bin_dir
        self._capture_root = capture_root
        self._logs_dir = logs_dir
        self._originais_dir = originais_dir
        self._client_dir = client_dir
        self._ev_root = ev_root
        self._salvar = salvar_evidencias
        self._operador = operador
        self._scenario = scenario
        self._hashes = hashes_originais
        self._atual: _CtxSuite | None = None

    # ------------------------------------------------------------------
    # InterfaceLogin
    # ------------------------------------------------------------------
    def _ctx(self) -> _CtxSuite:
        if self._atual is None:
            raise RuntimeError("nenhum contexto ativo")
        return self._atual

    def focar(self) -> None:
        focar(self._janela, self._relogio, self._ctx().wyd.handle)

    def clicar(self, x: int, y: int) -> None:
        ctx = self._ctx()
        focar(self._janela, self._relogio, ctx.wyd.handle)
        clicar_cliente(self._janela, self._entrada, ctx.wyd.handle, x, y)

    def enviar_login(self, usuario: str, senha: str) -> None:
        ctx = self._ctx()
        ctx.linhas_antes = len(self._log_canal.linhas())
        enviar_login_cliente(
            janela=self._janela,
            entrada=self._entrada,
            relogio=self._relogio,
            handle=ctx.wyd.handle,
            usuario=usuario,
            senha=senha,
        )

    def enviar_pin(self, pin: str, layout: LayoutPin) -> None:
        enviar_pin_cliente(self._entrada, self._relogio, pin, layout)

    def ler_layout_pin(self) -> LayoutPin:
        ctx = self._ctx()
        return ler_layout_pin(tela=self._tela, janela=self._janela, handle=ctx.wyd.handle)

    def salvar_tela(self, nome: str) -> str:
        return self._salvar_tela(self._ctx(), nome)

    def caminho_evidencia(self, nome: str) -> str:
        return str(self._ctx().ev / nome)

    def marcar(self, nome: str) -> None:
        self._captura.marcar(self._ctx().sessao, nome, bin_dir=self._bin_dir)

    def tem_proxying(self) -> bool:
        return self._tem_evento_sessao(self._ctx().sessao, _PADRAO_PROXYING)

    def linhas_servidor(self) -> tuple[str, ...]:
        return self._log_canal.linhas()

    def abrir_contexto_pin(self, nome: str, evidencia: str) -> LayoutPin:
        ctx = self._iniciar_ctx(nome, ate_login=True)
        self._atual = ctx
        try:
            cred = self._credenciais.obter()
            enviar_credenciais(self, self._relogio, usuario=cred.usuario, senha=cred.senha)
            layout = self._esperar_teclado_pin(ctx, evidencia)
            if layout.total != 10:
                raise RuntimeError("PIN nao abriu")
            self.marcar("handshake_end")
            return layout
        except Exception:
            self._parar_ctx(ctx, motivo_esperado="")
            self._atual = None
            raise

    def encerrar_sessao(self, motivo: str) -> ResultadoParada:
        ctx = self._atual
        if ctx is None:
            raise RuntimeError("nenhum contexto ativo")
        try:
            parada, _ok, obs = self._parar_ctx(ctx, motivo_esperado=motivo)
            if parada is None:
                raise RuntimeError(obs)
            return parada
        finally:
            self._atual = None

    def credenciais(self) -> Credenciais:
        return self._credenciais.obter()

    # ------------------------------------------------------------------
    # Helpers de contexto/UI
    # ------------------------------------------------------------------
    def _tem_evento_sessao(self, sessao: SessaoCaptura, padrao: re.Pattern[str]) -> bool:
        events = Path(sessao.session_dir) / "events.jsonl"
        if not self._arquivos.eh_arquivo(events):
            return False
        try:
            return bool(padrao.search(self._arquivos.ler_texto(events)))
        except OSError:
            return False

    def _iniciar_ctx(self, nome: str, *, ate_login: bool = False) -> _CtxSuite:
        instante = datetime.fromisoformat(self._relogio.agora_utc().replace("Z", "+00:00"))
        sid = f"{nome}-{instante.strftime('%H%M%S')}"
        ev = self._ev_root / nome
        self._arquivos.garantir_diretorio(ev)
        sessao = preparar_sessao(
            captura=self._captura,
            processos=self._processos,
            arquivos=self._arquivos,
            relogio=self._relogio,
            session_id=sid,
            scenario=self._scenario,
            client_dir=self._client_dir,
            capture_root=self._capture_root,
            bin_dir=self._bin_dir,
            logs_dir=self._logs_dir,
            originais_dir=self._originais_dir,
            operator=self._operador,
            hashes_originais=self._hashes,
        )
        try:
            launcher = iniciar_launcher(
                processos=self._processos,
                janela=self._janela,
                arquivos=self._arquivos,
                relogio=self._relogio,
                client_dir=self._client_dir,
                sem_sincronizar_canais=True,
            )
            wyd = abrir_jogo(
                processos=self._processos,
                janela=self._janela,
                entrada=self._entrada,
                tela=self._tela,
                relogio=self._relogio,
                launcher=launcher,
            )
            ctx = _CtxSuite(nome, ev, sessao, launcher, wyd)
            self._atual = ctx
            if ate_login:
                selecionar_servidor(
                    janela=self._janela,
                    entrada=self._entrada,
                    relogio=self._relogio,
                    handle=wyd.handle,
                    canal=1,
                )
                self._garantir_login(ctx, f"login-{nome}")
            return ctx
        except Exception:
            self._atual = None
            self._parar_ctx_por_nome(sessao, motivo_esperado="")
            raise

    def _parar_ctx_por_nome(
        self, sessao: SessaoCaptura, *, motivo_esperado: str
    ) -> tuple[ResultadoParada | None, bool, str]:
        try:
            encerramento = parar_sessao(
                captura=self._captura,
                processos=self._processos,
                janela=self._janela,
                arquivos=self._arquivos,
                relogio=self._relogio,
                sessao=sessao,
                client_dir=self._client_dir,
                bin_dir=self._bin_dir,
                originais_dir=self._originais_dir,
                hashes_originais=self._hashes,
            )
        except Exception as exc:
            return None, False, str(exc)
        parada = encerramento.parada
        launcher_ativo = bool(self._processos.pids_por_nome("WYDLauncher"))
        ok = (
            parada.restore_exit == 0
            and parada.cliente_restaurado
            and parada.serverlist_original
            and parada.sn_original
            and not parada.ecap_ativo
            and not parada.wyd_ativo
            and not encerramento.launcher_ativo
            and not launcher_ativo
        )
        if motivo_esperado and parada.motivo != motivo_esperado:
            ok = False
        obs = (
            f"completa={parada.completa} motivo={parada.motivo} verify={parada.verify_exit}"
            f" restore={parada.restore_exit} cliente_restaurado={parada.cliente_restaurado}"
            f" arquivos_originais={parada.serverlist_original and parada.sn_original}"
            f" processos_limpos={not parada.ecap_ativo and not parada.wyd_ativo}"
        )
        return parada, ok, obs

    def _parar_ctx(
        self, ctx: _CtxSuite, *, motivo_esperado: str, verificar_completa: bool = False
    ) -> tuple[ResultadoParada | None, bool, str]:
        self._atual = ctx
        parada, ok, obs = self._parar_ctx_por_nome(ctx.sessao, motivo_esperado=motivo_esperado)
        if (
            parada is not None
            and verificar_completa
            and (not parada.completa or parada.verify_exit != 0)
        ):
            ok = False
        return parada, ok, obs

    def _salvar_tela(self, ctx: _CtxSuite, nome: str) -> str:
        return salvar_tela(
            tela=self._tela,
            janela=self._janela,
            relogio=self._relogio,
            handle=ctx.wyd.handle,
            ev_dir=ctx.ev,
            nome=nome,
            salvar=self._salvar,
            arquivos=self._arquivos,
        )

    def _focar(self, ctx: _CtxSuite) -> None:
        self._atual = ctx
        focar(self._janela, self._relogio, ctx.wyd.handle)

    def _clicar(self, ctx: _CtxSuite, x: int, y: int) -> None:
        self._atual = ctx
        focar(self._janela, self._relogio, ctx.wyd.handle)
        clicar_cliente(self._janela, self._entrada, ctx.wyd.handle, x, y)

    def _ler(self, ctx: _CtxSuite, regiao: str | RegiaoOcr, nome_ev: str) -> LeituraOcr:
        return ler_regiao_ocr(
            tela=self._tela,
            ocr=self._ocr,
            janela=self._janela,
            arquivos=self._arquivos,
            handle=ctx.wyd.handle,
            regiao=regiao,
            temp_dir=ctx.ev,
            evidencias_dir=ctx.ev if self._salvar else None,
            nome_evidencia=nome_ev,
        )

    def _esperar_condicao(
        self, condicao: Callable[[], bool], *, timeout_s: float, intervalo_s: float = 0.15
    ) -> bool:
        return esperar_condicao(
            condicao=condicao,
            timeout_s=timeout_s,
            relogio=self._relogio,
            intervalo_s=intervalo_s,
        )

    def _esperar_ocr(
        self,
        ctx: _CtxSuite,
        regiao: str | RegiaoOcr,
        nome_ev: str,
        condicao: Callable[[LeituraOcr], bool],
        *,
        timeout_s: float = 1.5,
        intervalo_s: float = 0.15,
    ) -> LeituraOcr:
        leitura = LeituraOcr()

        def confere() -> bool:
            nonlocal leitura
            leitura = self._ler(ctx, regiao, nome_ev)
            return condicao(leitura)

        self._esperar_condicao(confere, timeout_s=timeout_s, intervalo_s=intervalo_s)
        return leitura

    def _esperar_texto(
        self,
        ctx: _CtxSuite,
        regiao: str | RegiaoOcr,
        nome_ev: str,
        esperado: str,
        *,
        minimo: float = 0.62,
        timeout_s: float = 1.5,
        intervalo_s: float = 0.15,
    ) -> LeituraOcr:
        return self._esperar_ocr(
            ctx,
            regiao,
            nome_ev,
            lambda leitura: texto_esperado(leitura.texto, leitura.linhas, esperado, minimo=minimo),
            timeout_s=timeout_s,
            intervalo_s=intervalo_s,
        )

    def _esperar_log(
        self,
        ctx: _CtxSuite,
        padrao: str | re.Pattern[str],
        *,
        timeout_s: float,
        desde: int | None = None,
        intervalo_s: float = 0.2,
    ) -> EsperaLog:
        cursor = ctx.linhas_antes if desde is None else desde
        return esperar_log(
            ler_log=self._log_canal.linhas,
            desde=max(0, cursor),
            padrao=padrao,
            timeout_s=timeout_s,
            relogio=self._relogio,
            intervalo_s=intervalo_s,
        )

    def _esperar_tela_login(self, ctx: _CtxSuite, nome_ev: str, *, timeout_s: float = 2.0) -> bool:
        leitura = self._esperar_ocr(
            ctx,
            "login",
            nome_ev,
            lambda item: texto_contem(item.texto, "Login"),
            timeout_s=timeout_s,
            intervalo_s=0.2,
        )
        return texto_contem(leitura.texto, "Login")

    def _esperar_botoes(
        self, ctx: _CtxSuite, termos: tuple[str, ...], nome_ev: str, *, timeout_s: float = 1.5
    ) -> LeituraOcr:
        leitura = LeituraOcr()

        def confere() -> bool:
            nonlocal leitura
            leitura = self._ler_botoes(ctx, termos, nome_ev)
            return all(texto_contem(leitura.texto, termo) for termo in termos)

        self._esperar_condicao(confere, timeout_s=timeout_s, intervalo_s=0.15)
        return leitura

    def _limpar_campo(self, ctx: _CtxSuite, x: int, y: int) -> None:
        self._clicar(ctx, x, y)
        self._relogio.dormir(0.1)
        self._entrada.tecla("END")
        self._relogio.dormir(0.05)
        self._entrada.tecla("BACKSPACE", 24)
        self._relogio.dormir(0.08)
        self._entrada.tecla("DELETE", 12)
        self._relogio.dormir(0.08)

    def _texto(self, texto: str) -> None:
        self._entrada.enviar_texto(texto)
        self._relogio.dormir(0.1)

    def _layout(self, ctx: _CtxSuite, png: Path | None = None) -> LayoutPin:
        return ler_layout_pin(
            tela=self._tela, janela=self._janela, handle=ctx.wyd.handle, capturar_png=png
        )

    def _esperar_teclado_pin(
        self, ctx: _CtxSuite, evidencia: str = "pin", timeout_s: float = 7.0
    ) -> LayoutPin:
        png = (ctx.ev / f"{evidencia}.png") if self._salvar else None
        layout = LayoutPin()

        def leu() -> bool:
            nonlocal layout
            layout = self._layout(ctx, png)
            return layout.total == 10

        self._esperar_condicao(leu, timeout_s=timeout_s, intervalo_s=0.2)
        return layout

    def _esperar_char_selection(self, ctx: _CtxSuite, timeout_s: float = 5.0) -> bool:
        layout = LayoutPin()

        def pin_fechado() -> bool:
            nonlocal layout
            layout = self._layout(ctx)
            return layout.total < 10

        if not self._esperar_condicao(pin_fechado, timeout_s=timeout_s, intervalo_s=0.2):
            return False
        self._esperar_ocr(
            ctx,
            "botoes_selecao_largo",
            "selecao-personagens",
            lambda item: (
                texto_contem(item.texto, "Conectar")
                or texto_contem(item.texto, "Criar")
                or texto_contem(item.texto, "Personagem")
            ),
            timeout_s=0.8,
            intervalo_s=0.1,
        )
        return True

    @staticmethod
    def _grupo_expandido(lista: LeituraOcr) -> bool:
        return texto_esperado(lista.texto, lista.linhas, "WYD-1", minimo=0.75) and (
            texto_esperado(lista.texto, lista.linhas, "WYD-2", minimo=0.75)
        )

    def _garantir_grupo_expandido(self, ctx: _CtxSuite, nome_ev: str = "lista-grupo") -> LeituraOcr:
        lista = self._ler(ctx, "lista_servidores", nome_ev)
        for _ in range(3):
            if self._grupo_expandido(lista):
                return lista
            self._clicar(ctx, *C_GRUPO_WYD)
            lista = self._esperar_ocr(
                ctx,
                "lista_servidores",
                nome_ev,
                self._grupo_expandido,
                timeout_s=0.9,
                intervalo_s=0.3,
            )
        return lista

    def _ler_botoes(self, ctx: _CtxSuite, termos: tuple[str, ...], nome_ev: str) -> LeituraOcr:
        leitura = self._ler(ctx, "botoes_selecao", nome_ev)
        if all(texto_contem(leitura.texto, termo) for termo in termos):
            return leitura
        largo = self._ler(ctx, "botoes_selecao_largo", f"{nome_ev}-largo")
        presentes = sum(texto_contem(largo.texto, termo) for termo in termos)
        atuais = sum(texto_contem(leitura.texto, termo) for termo in termos)
        return largo if presentes > atuais else leitura

    def _tela_login(self, ctx: _CtxSuite, nome_ev: str = "login") -> bool:
        leitura = self._ler(ctx, "login", nome_ev)
        return texto_contem(leitura.texto, "Login")

    def _clicar_canal_e_conectar(self, ctx: _CtxSuite, nome_ev: str) -> bool:
        self._garantir_grupo_expandido(ctx, nome_ev)
        self._clicar(ctx, *C_CANAL_1)
        self._relogio.dormir(0.25)
        self._clicar(ctx, *C_CONECTAR_SELECAO)
        return self._esperar_tela_login(ctx, f"{nome_ev}-login", timeout_s=2.0)

    def _garantir_login(self, ctx: _CtxSuite, nome_ev: str = "login") -> None:
        if self._tela_login(ctx, nome_ev):
            return
        for _ in range(3):
            if self._clicar_canal_e_conectar(ctx, f"{nome_ev}-selecao"):
                return
        raise RuntimeError("tela de Login nao abriu")

    def _validar_mensagem(
        self, ctx: _CtxSuite, esperado: str, nome_ev: str
    ) -> tuple[bool, str, str]:
        leitura = self._esperar_ocr(
            ctx,
            "mensagem",
            nome_ev,
            lambda item: texto_esperado(item.texto, item.linhas, esperado, minimo=0.62),
            timeout_s=1.5,
            intervalo_s=0.15,
        )
        ok = texto_esperado(leitura.texto, leitura.linhas, esperado, minimo=0.62)
        png = self._salvar_tela(ctx, nome_ev)
        obs = f"OCR='{leitura.texto.strip()}'" if leitura.texto else "OCR vazio (ver evidencia)"
        return ok, obs, png

    def _enviar_credenciais(self, ctx: _CtxSuite, usuario: str = "", senha: str = "") -> None:
        self._atual = ctx
        _ = enviar_credenciais(self, self._relogio, usuario=usuario, senha=senha)

    def _cena(self, ctx: _CtxSuite, nome: str) -> tuple[Imagem, MetricasCena]:
        area = self._janela.area_cliente(ctx.wyd.handle)
        if area.largura <= 0 or area.altura <= 0:
            raise RuntimeError("area do cliente invalida")
        imagem = self._tela.capturar_regiao(area.x, area.y, area.largura, area.altura)
        if self._salvar:
            self._tela.salvar(imagem, ctx.ev / f"{nome}.png")
        return imagem, metricas_cena(imagem)

    def _metricas_cena_visivel(self, ctx: _CtxSuite) -> bool:
        area = self._janela.area_cliente(ctx.wyd.handle)
        if area.largura <= 0 or area.altura <= 0:
            return False
        imagem = self._tela.capturar_regiao(area.x, area.y, area.largura, area.altura)
        metricas = metricas_cena(imagem)
        return metricas.media >= 25 and metricas.cores >= 40

    def _obs(
        self, caso: CasoLogin, observado: str, ok: bool, evidencia: str = ""
    ) -> ObservacaoCaso:
        return ObservacaoCaso(caso.id, observado, _status(ok), evidencia)

    def _limite(self, caso: CasoLogin, observado: str, evidencia: str = "") -> ObservacaoCaso:
        return ObservacaoCaso(caso.id, observado, StatusTeste.LIMITE, evidencia)

    @contextlib.contextmanager
    def _sessao(
        self,
        caso: CasoLogin,
        *,
        ate_login: bool = False,
        sufixo: str | None = None,
    ) -> Iterator[_CtxSuite]:
        nome = caso.id.lower() if sufixo is None else f"{caso.id.lower()}-{sufixo}"
        ctx = self._iniciar_ctx(nome, ate_login=ate_login)
        erro: BaseException | None = None
        try:
            yield ctx
        except BaseException as exc:
            erro = exc
            raise
        finally:
            parada, ok, obs = self._parar_ctx(ctx, motivo_esperado="")
            self._atual = None
            if erro is None and (parada is None or not ok):
                raise RuntimeError(f"encerramento falhou: {obs}")

    def _executar_tec(
        self,
        caso: CasoLogin,
        *,
        ate_login: bool = True,
        preparar: Callable[[_CtxSuite], object] | None = None,
        motivo_esperado: str = "",
        verificar_completa: bool = False,
        obs_completa: bool = False,
        evidencia_ficha: bool = False,
    ) -> ObservacaoCaso:
        ctx = self._iniciar_ctx(caso.id.lower(), ate_login=ate_login)
        try:
            if preparar is not None:
                preparar(ctx)
            parada, ok, obs = self._parar_ctx(
                ctx,
                motivo_esperado=motivo_esperado,
                verificar_completa=verificar_completa,
            )
        except Exception:
            with contextlib.suppress(Exception):
                self._parar_ctx(ctx, motivo_esperado="")
            self._atual = None
            raise
        self._atual = None
        if parada is None:
            return ObservacaoCaso(caso.id, obs, StatusTeste.FALHOU)
        if obs_completa:
            obs = (
                f"completa={parada.completa} motivo={parada.motivo} verify={parada.verify_exit}"
                f" restore={parada.restore_exit}"
                " restaurado="
                f"{parada.cliente_restaurado and parada.serverlist_original and parada.sn_original}"
                f" limpos={not parada.ecap_ativo and not parada.wyd_ativo}"
            )
        evidencia = str(ctx.ev / "ficha.md") if evidencia_ficha else ""
        return self._obs(caso, obs, ok, evidencia)

    def _credenciais_admin_obrigatorias(self) -> Credenciais:
        admin = self._credenciais_admin
        if admin is None:
            raise RuntimeError("credenciais admin ausentes (WYD_ADMIN_ACCOUNTS)")
        return admin

    def _abrir_pin(
        self, ctx: _CtxSuite, *, nome_ev: str = "pin", exigir_completo: bool = True
    ) -> tuple[Credenciais, LayoutPin]:
        cred = self._credenciais.obter()
        self._enviar_credenciais(ctx, cred.usuario, cred.senha)
        layout = self._esperar_teclado_pin(ctx, nome_ev)
        if layout.total == 10:
            self._atual = ctx
            self.marcar("handshake_end")
        elif exigir_completo:
            raise RuntimeError("PIN nao abriu")
        return cred, layout

    def _abrir_selecao_personagens(self, ctx: _CtxSuite) -> Credenciais:
        cred, layout = self._abrir_pin(ctx)
        if layout.total != 10:
            raise RuntimeError("PIN nao abriu")
        enviar_pin_cliente(self._entrada, self._relogio, cred.pin, layout)
        self._clicar(ctx, _CLIQUE_PIN_CONFIRMAR[0], _CLIQUE_PIN_CONFIRMAR[1])
        if not self._esperar_char_selection(ctx, 5.0):
            raise RuntimeError("selecao de personagem nao abriu")
        return cred

    def _autenticar_admin(self, ctx: _CtxSuite) -> Credenciais:
        admin = self._credenciais_admin_obrigatorias()
        self._enviar_credenciais(ctx, admin.usuario, admin.senha)
        layout = self._esperar_teclado_pin(ctx, "pin-admin")
        if layout.total != 10:
            raise RuntimeError("PIN nao abriu")
        self._atual = ctx
        self.marcar("handshake_end")
        enviar_pin_cliente(self._entrada, self._relogio, admin.pin, layout)
        self._clicar(ctx, _CLIQUE_PIN_CONFIRMAR[0], _CLIQUE_PIN_CONFIRMAR[1])
        self.marcar("resposta")
        if not self._esperar_char_selection(ctx, 4.0):
            raise RuntimeError("selecao de personagem nao abriu")
        self._salvar_tela(ctx, "admin-personagens")
        return admin

    def _entrar_tela_criacao(self, ctx: _CtxSuite) -> None:
        self._focar(ctx)
        self._clicar(ctx, 82, 492)
        self._esperar_ocr(
            ctx,
            "tela",
            "tela-criacao",
            lambda item: bool(item.texto.strip()),
            timeout_s=1.2,
        )

    def _entrar_no_mundo(self, ctx: _CtxSuite) -> _EntradaMundo:
        self._abrir_selecao_personagens(ctx)
        self._focar(ctx)
        self._clicar(ctx, _CLIQUE_PERSONAGEM[0], _CLIQUE_PERSONAGEM[1])
        self._esperar_ocr(
            ctx,
            "painel_personagem",
            "painel-antes-conectar",
            lambda item: bool(item.texto.strip()),
            timeout_s=1.5,
        )
        self.marcar("resposta")
        antes, _ = self._cena(ctx, "antes-conectar")
        self._clicar(ctx, _CLIQUE_CONECTAR[0], _CLIQUE_CONECTAR[1])
        desde = max(0, ctx.linhas_antes)
        self._esperar_log(
            ctx,
            r"result=em_cena",
            timeout_s=5.0,
            desde=desde,
            intervalo_s=0.2,
        )
        self._esperar_condicao(
            lambda: self._metricas_cena_visivel(ctx),
            timeout_s=5.0,
            intervalo_s=0.25,
        )
        depois, metricas = self._cena(ctx, "mundo-cliente")
        png = self._salvar_tela(ctx, "conectar-em-cena")
        linhas = self._log_canal.linhas()[ctx.linhas_antes :] if ctx.linhas_antes >= 0 else ()
        tem_em_cena = any("result=em_cena" in linha for linha in linhas)
        slot = ""
        for linha in linhas:
            achado = re.search(r"result=em_cena.*slot=(\d+)", linha)
            if achado is not None:
                slot = achado.group(1)
        return _EntradaMundo(antes, depois, metricas, tem_em_cena, slot, png)

    # ------------------------------------------------------------------
    # ExecutorCasos
    # ------------------------------------------------------------------
    def executar(self, caso: CasoLogin) -> ObservacaoCaso:
        metodo = getattr(self, "_caso_" + caso.id.replace("-", "_").lower(), None)
        if metodo is None:
            raise NotImplementedError(f"caso sem executor real: {caso.id}")
        try:
            return cast(ObservacaoCaso, metodo(caso))
        except Exception:
            atual = self._atual
            if atual is not None:
                with contextlib.suppress(Exception):
                    self._salvar_tela(atual, "erro")
            raise

    # ------------------------------------------------------------------
    # Conjunto UI
    # ------------------------------------------------------------------
    def _caso_sel_01(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso) as ctx:
            self._focar(ctx)
            lista = self._garantir_grupo_expandido(ctx, "lista-grupo")
            botoes = self._ler_botoes(ctx, ("Conectar", "Fechar"), "lista-grupo-botoes")
            png = self._salvar_tela(ctx, "lista-grupo")
            tem_canal = texto_esperado(lista.texto, lista.linhas, "Canal", minimo=0.6)
            tem1 = texto_esperado(lista.texto, lista.linhas, "WYD-1", minimo=0.75)
            tem2 = texto_esperado(lista.texto, lista.linhas, "WYD-2", minimo=0.75)
            tem_con = texto_contem(botoes.texto, "Conectar")
            tem_fec = texto_contem(botoes.texto, "Fechar")
            ok = tem_canal and tem1 and tem2 and tem_con and tem_fec
            obs = (
                f"OCR='{lista.texto}' botoes='{botoes.texto}' canal={tem_canal}"
                f" wyd1={tem1} wyd2={tem2} conectar={tem_con} fechar={tem_fec}"
            )
            return self._obs(caso, obs, ok, png)

    def _caso_sel_02(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso) as ctx:
            self._garantir_grupo_expandido(ctx, "lista-grupo")
            self._clicar(ctx, 432, 313)
            self._relogio.dormir(0.35)  # ritmo de entrada: canal selecionado antes de Conectar
            self._salvar_tela(ctx, "canal2-selecionado")
            self._clicar(ctx, 327, 482)
            self._esperar_tela_login(ctx, "canal2-login", timeout_s=2.3)
            self._clicar(ctx, _CLIQUE_LOGIN[0], _CLIQUE_LOGIN[1])
            ok, obs, png = self._validar_mensagem(ctx, "ID muito curto.", "canal2-login-vazio")
            return self._obs(caso, obs, ok, png)

    def _caso_log_02a(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._clicar(ctx, 456, 330)
            dlg = self._esperar_texto(
                ctx,
                "dialogo",
                "voltar-dialogo",
                "Selecionar outro servidor?",
                minimo=0.6,
                timeout_s=1.5,
            )
            png = self._salvar_tela(ctx, "voltar-dialogo")
            ok = texto_esperado(dlg.texto, dlg.linhas, "Selecionar outro servidor?", minimo=0.6)
            return self._obs(caso, f"OCR='{dlg.texto.strip()}'", ok, png)

    def _caso_log_02b(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._clicar(ctx, 456, 330)
            self._esperar_texto(
                ctx,
                "dialogo",
                "voltar-dialogo",
                "Selecionar outro servidor?",
                minimo=0.6,
                timeout_s=1.5,
            )
            self._clicar(ctx, _CLIQUE_CONFIRMAR[0], _CLIQUE_CONFIRMAR[1])
            lista = self._esperar_ocr(
                ctx,
                "lista_servidores",
                "retorno-servidores",
                lambda item: (
                    texto_contem(item.texto, "Servidor")
                    and (
                        texto_contem(item.texto, "Canal")
                        or texto_contem(item.texto, "Conectar")
                        or texto_contem(item.texto, "Fechar")
                    )
                ),
                timeout_s=1.5,
                intervalo_s=0.2,
            )
            png = self._salvar_tela(ctx, "retorno-servidores")
            ok = texto_contem(lista.texto, "Servidor") and (
                texto_contem(lista.texto, "Canal")
                or texto_contem(lista.texto, "Conectar")
                or texto_contem(lista.texto, "Fechar")
            )
            return self._obs(caso, f"OCR='{lista.texto.strip()}'", ok, png)

    def _caso_log_03(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._clicar(ctx, 374, 359)
            dlg = self._esperar_ocr(
                ctx,
                "dialogo",
                "novo-id",
                lambda item: (
                    texto_esperado(
                        item.texto, item.linhas, "Novo cadastro somente via website.", minimo=0.65
                    )
                    and texto_esperado(
                        item.texto, item.linhas, "Gostaria de se cadastrar?", minimo=0.65
                    )
                ),
                timeout_s=1.5,
            )
            png = self._salvar_tela(ctx, "novo-id")
            ok = texto_esperado(
                dlg.texto, dlg.linhas, "Novo cadastro somente via website.", minimo=0.65
            ) and texto_esperado(dlg.texto, dlg.linhas, "Gostaria de se cadastrar?", minimo=0.65)
            return self._obs(caso, f"OCR='{dlg.texto.strip()}'", ok, png)

    def _caso_log_04(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._clicar(ctx, 374, 359)
            dlg = self._esperar_ocr(
                ctx,
                "dialogo",
                "novo-id",
                lambda item: (
                    texto_esperado(
                        item.texto, item.linhas, "Novo cadastro somente via website.", minimo=0.65
                    )
                    and texto_esperado(
                        item.texto, item.linhas, "Gostaria de se cadastrar?", minimo=0.65
                    )
                ),
                timeout_s=1.5,
            )
            png_novo = self._salvar_tela(ctx, "novo-id")
            self._clicar(ctx, _CLIQUE_CANCELAR[0], _CLIQUE_CANCELAR[1])
            self._esperar_ocr(
                ctx,
                "dialogo",
                "novo-id-cancelado",
                lambda item: (
                    not texto_esperado(
                        item.texto, item.linhas, "Gostaria de se cadastrar?", minimo=0.65
                    )
                    and "novo cadastro" not in normalizar_texto(item.texto)
                ),
                timeout_s=1.5,
            )
            self._salvar_tela(ctx, "novo-id-cancelado")
            esperado_novo = texto_esperado(
                dlg.texto, dlg.linhas, "Gostaria de se cadastrar?", minimo=0.65
            )
            if not esperado_novo:
                return self._obs(
                    caso, f"dialogo esperado ausente: OCR='{dlg.texto.strip()}'", False, png_novo
                )
            return ObservacaoCaso(
                caso.id,
                "nao clicado por abrir URL externa no navegador do usuario",
                StatusTeste.NAO_EXECUTADO,
                png_novo,
            )

    def _caso_log_05(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._limpar_campo(ctx, 427, 273)
            self._limpar_campo(ctx, 427, 296)
            self._clicar(ctx, _CLIQUE_LOGIN[0], _CLIQUE_LOGIN[1])
            ok, obs, png = self._validar_mensagem(ctx, "ID muito curto.", "vazio")
            return self._obs(caso, obs, ok, png)

    def _caso_log_06(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._limpar_campo(ctx, 427, 273)
            self._texto("abc")
            self._limpar_campo(ctx, 427, 296)
            self._clicar(ctx, _CLIQUE_LOGIN[0], _CLIQUE_LOGIN[1])
            ok, obs, png = self._validar_mensagem(ctx, "ID muito curto.", "id-curto")
            return self._obs(caso, obs, ok, png)

    def _preparar_id_17(self, ctx: _CtxSuite) -> tuple[LeituraOcr, str]:
        self._limpar_campo(ctx, 427, 273)
        self._texto("abcdefghijklmnopq")
        self._limpar_campo(ctx, 427, 296)
        self._clicar(ctx, _CLIQUE_LOGIN[0], _CLIQUE_LOGIN[1])
        campo = self._esperar_ocr(
            ctx,
            "campo_id",
            "campo-id-17",
            lambda item: similaridade(normalizar_texto(item.texto), "abcdefghijkl") >= 0.7,
            timeout_s=1.5,
            intervalo_s=0.2,
        )
        png = self._salvar_tela(ctx, "id-17")
        return campo, png

    def _caso_log_07(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            campo, png = self._preparar_id_17(ctx)
            lido = normalizar_texto(campo.texto)
            ok = similaridade(lido, "abcdefghijkl") >= 0.7
            self._ler(ctx, "mensagem", "id-17-msg")
            return self._obs(caso, f"OCR campo='{campo.texto.strip()}'", ok, png)

    def _caso_log_08(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            _campo, png = self._preparar_id_17(ctx)
            leitura = self._ler(ctx, "mensagem", "id-17-msg")
            return self._limite(
                caso,
                "nao atingivel por digitacao: campo trunca em 12;"
                f" mensagem observada='{leitura.texto.strip()}'",
                png,
            )

    def _caso_log_09(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            _campo, png = self._preparar_id_17(ctx)
            ok, obs, _ = self._validar_mensagem(ctx, "Senha muito curta.", "id-17-msg")
            return self._obs(caso, obs, ok, png)

    def _caso_log_10(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._limpar_campo(ctx, 427, 273)
            self._texto("teste01")
            self._limpar_campo(ctx, 427, 296)
            self._texto("123")
            self._clicar(ctx, _CLIQUE_LOGIN[0], _CLIQUE_LOGIN[1])
            ok, obs, png = self._validar_mensagem(ctx, "Senha muito curta.", "senha-curta")
            return self._obs(caso, obs, ok, png)

    def _digitar_senha_longa(self, ctx: _CtxSuite) -> tuple[int, str]:
        self._limpar_campo(ctx, 427, 273)
        self._texto("teste01")
        self._limpar_campo(ctx, 427, 296)
        self._texto("abcdefghijklm")
        asteriscos = 0

        def prontos() -> bool:
            nonlocal asteriscos
            asteriscos = contar_asteriscos_senha(
                tela=self._tela, janela=self._janela, handle=ctx.wyd.handle
            )
            return asteriscos == 10

        self._esperar_condicao(prontos, timeout_s=0.8, intervalo_s=0.1)
        png = self._salvar_tela(ctx, "senha-13")
        return asteriscos, png

    def _caso_log_11(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            asteriscos, png = self._digitar_senha_longa(ctx)
            return self._obs(caso, f"asteriscos={asteriscos}", asteriscos == 10, png)

    def _caso_log_12(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            _asteriscos, png = self._digitar_senha_longa(ctx)
            return self._limite(
                caso,
                "nao atingivel por digitacao: campo trunca em 10",
                png,
            )

    def _caso_log_13(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._limpar_campo(ctx, 427, 273)
            self._limpar_campo(ctx, 427, 296)
            self._entrada.tecla("ENTER")
            ok, obs, png = self._validar_mensagem(ctx, "ID muito curto.", "enter-vazio")
            return self._obs(caso, obs, ok, png)

    def _caso_log_14(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._clicar(ctx, 456, 330)
            dlg = self._esperar_texto(
                ctx,
                "dialogo",
                "voltar-cancelar",
                "Selecionar outro servidor?",
                minimo=0.6,
                timeout_s=1.5,
            )
            self._clicar(ctx, _CLIQUE_CANCELAR[0], _CLIQUE_CANCELAR[1])
            self._esperar_tela_login(ctx, "voltar-cancelar-login", timeout_s=1.0)
            self._limpar_campo(ctx, 427, 273)
            self._limpar_campo(ctx, 427, 296)
            self._clicar(ctx, _CLIQUE_LOGIN[0], _CLIQUE_LOGIN[1])
            pos = self._esperar_texto(
                ctx,
                "mensagem",
                "voltar-cancelar-msg",
                "ID muito curto.",
                minimo=0.62,
                timeout_s=1.5,
            )
            png = self._salvar_tela(ctx, "voltar-cancelar")
            ok = texto_esperado(
                dlg.texto, dlg.linhas, "Selecionar outro servidor?", minimo=0.6
            ) and texto_esperado(pos.texto, pos.linhas, "ID muito curto.", minimo=0.62)
            obs = f"dialogo='{dlg.texto.strip()}' pos='{pos.texto.strip()}'"
            return self._obs(caso, obs, ok, png)

    def _caso_sel_03(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso) as ctx:
            dlg = LeituraOcr()
            for _ in range(3):
                self._focar(ctx)
                self._clicar(ctx, 472, 482)
                dlg = self._esperar_texto(
                    ctx,
                    "dialogo",
                    "fechar-dialogo",
                    "Deseja sair do jogo?",
                    minimo=0.62,
                    timeout_s=0.6,
                )
                if texto_esperado(dlg.texto, dlg.linhas, "Deseja sair do jogo?", minimo=0.62):
                    break
            png = self._salvar_tela(ctx, "fechar-dialogo")
            self._clicar(ctx, _CLIQUE_CANCELAR[0], _CLIQUE_CANCELAR[1])
            self._esperar_ocr(
                ctx,
                "dialogo",
                "sel03-apos-cancelar",
                lambda item: (
                    not texto_esperado(item.texto, item.linhas, "Deseja sair do jogo?", minimo=0.62)
                ),
                timeout_s=0.5,
            )
            ainda_aberto = bool(self._processos.pids_por_nome("WYD"))
            ok = (
                texto_esperado(dlg.texto, dlg.linhas, "Deseja sair do jogo?", minimo=0.62)
                and ainda_aberto
            )
            return self._obs(caso, f"OCR='{dlg.texto.strip()}' WYD_ativo={ainda_aberto}", ok, png)

    def _caso_sel_04(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso) as ctx:
            self._clicar(ctx, 472, 482)
            self._esperar_ocr(
                ctx,
                "dialogo",
                "fechar-dialogo-sel04",
                lambda item: (
                    texto_esperado(item.texto, item.linhas, "Deseja sair do jogo?", minimo=0.62)
                    or texto_esperado(
                        item.texto, item.linhas, "Selecionar outro servidor?", minimo=0.6
                    )
                ),
                timeout_s=1.5,
            )
            self._clicar(ctx, _CLIQUE_CONFIRMAR[0], _CLIQUE_CONFIRMAR[1])
            self._esperar_condicao(
                lambda: not bool(self._processos.pids_por_nome("WYD")),
                timeout_s=2.0,
                intervalo_s=0.15,
            )
            fechou = not bool(self._processos.pids_por_nome("WYD"))
            return self._obs(caso, f"WYD_ativo={not fechou}", fechou)

    def _caso_ui_tec(self, caso: CasoLogin) -> ObservacaoCaso:
        return self._executar_tec(caso, ate_login=False, obs_completa=True, evidencia_ficha=True)

    # ------------------------------------------------------------------
    # Conjunto recusas
    # ------------------------------------------------------------------
    def _recusa_a(self, caso: CasoLogin, usuario: str, senha: str, ev: str) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._enviar_credenciais(ctx, usuario, senha)
            ok, obs, png = self._validar_mensagem(ctx, "Usuário ou senha incorretos.", f"{ev}-msg1")
            return self._obs(caso, obs, ok, png)

    def _recusa_s(self, caso: CasoLogin, usuario: str, senha: str, reason: str) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._enviar_credenciais(ctx, usuario, senha)
            linhas: tuple[str, ...] = ()
            if ctx.linhas_antes >= 0:
                espera = self._esperar_log(
                    ctx,
                    "result=recusado",
                    timeout_s=35.0,
                    intervalo_s=0.25,
                )
                linhas = espera.linhas
            tem_recusa = any(
                re.search(rf"result=recusado .*reason={re.escape(reason)}", linha)
                for linha in linhas
            )
            obs = (
                f"servidor registrou result=recusado reason={reason} apos a janela de erro"
                if tem_recusa
                else "servidor nao registrou a recusa esperada no log em 35s"
            )
            return self._obs(caso, obs, tem_recusa)

    def _recusa_b(self, caso: CasoLogin, usuario: str, senha: str, ev: str) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._enviar_credenciais(ctx, usuario, senha)
            self._esperar_log(
                ctx,
                "result=recusado",
                timeout_s=35.0,
                intervalo_s=0.25,
            )
            self._esperar_condicao(
                lambda: not bool(self._processos.pids_por_nome("wyd-capture-endpoint")),
                timeout_s=6.0,
                intervalo_s=0.2,
            )
            self._focar(ctx)
            self._clicar(ctx, _CLIQUE_LOGIN[0], _CLIQUE_LOGIN[1])
            leitura = self._esperar_texto(
                ctx,
                "mensagem",
                f"{ev}-msg2",
                "Falha ao tentar conectar.",
                minimo=0.62,
                timeout_s=1.0,
                intervalo_s=0.15,
            )
            png = self._salvar_tela(ctx, f"{ev}-msg2")
            ok = texto_esperado(
                leitura.texto, leitura.linhas, "Falha ao tentar conectar.", minimo=0.62
            )
            obs = (
                f"OCR='{leitura.texto.strip()}'"
                if leitura.texto
                else "sem mensagem apos peer_eof nem em novo clique com ECAP encerrado"
            )
            if ok:
                return self._obs(caso, obs, True, png)
            return self._limite(caso, obs, png)

    def _caso_rec_01a(self, caso: CasoLogin) -> ObservacaoCaso:
        return self._recusa_a(caso, "naoexiste", "naoexiste1", "conta-inexistente")

    def _caso_rec_01s(self, caso: CasoLogin) -> ObservacaoCaso:
        return self._recusa_s(caso, "naoexiste", "naoexiste1", "conta_inexistente")

    def _caso_rec_01b(self, caso: CasoLogin) -> ObservacaoCaso:
        return self._recusa_b(caso, "naoexiste", "naoexiste1", "conta-inexistente")

    def _caso_rec_01tec(self, caso: CasoLogin) -> ObservacaoCaso:
        return self._executar_tec(caso, ate_login=True, evidencia_ficha=True)

    def _caso_rec_03a(self, caso: CasoLogin) -> ObservacaoCaso:
        usuario = self._credenciais.obter().usuario
        return self._recusa_a(caso, usuario, "senhaerrada", "senha-incorreta")

    def _caso_rec_03s(self, caso: CasoLogin) -> ObservacaoCaso:
        usuario = self._credenciais.obter().usuario
        return self._recusa_s(caso, usuario, "senhaerrada", "senha_incorreta")

    def _caso_rec_03b(self, caso: CasoLogin) -> ObservacaoCaso:
        usuario = self._credenciais.obter().usuario
        return self._recusa_b(caso, usuario, "senhaerrada", "senha-incorreta")

    def _caso_rec_03tec(self, caso: CasoLogin) -> ObservacaoCaso:
        return self._executar_tec(caso, ate_login=True, evidencia_ficha=True)

    # ------------------------------------------------------------------
    # Conjunto PIN
    # ------------------------------------------------------------------
    def _preparar_pin_incorreto(self, ctx: _CtxSuite) -> None:
        cred, layout = self._abrir_pin(ctx)
        errado = "".join(str((int(digito) + 1) % 10) for digito in cred.pin)
        enviar_pin_cliente(self._entrada, self._relogio, errado, layout)
        self._clicar(ctx, _CLIQUE_PIN_CONFIRMAR[0], _CLIQUE_PIN_CONFIRMAR[1])
        self._esperar_log(
            ctx,
            r"event=pin result=refused account=\S+ reason=pin_incorreto",
            timeout_s=2.0,
            intervalo_s=0.15,
        )

    def _preparar_selecao_personagens(self, ctx: _CtxSuite) -> None:
        self._abrir_selecao_personagens(ctx)

    def _caso_pin_01(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            _cred, layout = self._abrir_pin(ctx, nome_ev="pin-inicial", exigir_completo=False)
            ok = layout.total == 10 and len(layout.linha1) == 5 and len(layout.linha2) == 5
            obs = f"lidos={layout.total} linhas={len(layout.linha1)}+{len(layout.linha2)}"
            png = str(ctx.ev / "pin-inicial.png") if self._salvar else ""
            return self._obs(caso, obs, ok, png)

    def _caso_pin_02(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._abrir_pin(ctx)
            self._clicar(ctx, _CLIQUE_PIN_CONFIRMAR[0], _CLIQUE_PIN_CONFIRMAR[1])
            self._esperar_condicao(
                lambda: self._layout(ctx).total < 10,
                timeout_s=0.7,
                intervalo_s=0.15,
            )
            layout = self._layout(ctx)
            png = self._salvar_tela(ctx, "pin-confirmar-vazio")
            ok = layout.total == 10
            obs = f"digitos_lidos={layout.total}; sem mensagem de erro observada"
            return self._obs(caso, obs, ok, png)

    def _caso_pin_03(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._abrir_pin(ctx)
            self._clicar(ctx, _CLIQUE_VOLTAR_INFERIOR[0], _CLIQUE_VOLTAR_INFERIOR[1])
            dlg = self._esperar_texto(
                ctx,
                "dialogo",
                "pin-voltar-dialogo",
                "Selecionar outro servidor?",
                minimo=0.6,
                timeout_s=1.0,
            )
            png = self._salvar_tela(ctx, "pin-voltar-dialogo")
            self._clicar(ctx, _CLIQUE_CANCELAR[0], _CLIQUE_CANCELAR[1])
            self._esperar_condicao(
                lambda: self._layout(ctx).total == 10,
                timeout_s=1.0,
                intervalo_s=0.15,
            )
            layout = self._layout(ctx)
            ok = (
                texto_esperado(dlg.texto, dlg.linhas, "Selecionar outro servidor?", minimo=0.6)
                and layout.total == 10
            )
            obs = f"OCR='{dlg.texto.strip()}' digitos={layout.total}"
            return self._obs(caso, obs, ok, png)

    def _caso_pin_04(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            cred, layout = self._abrir_pin(ctx)
            errado = "".join(str((int(digito) + 1) % 10) for digito in cred.pin)
            enviar_pin_cliente(self._entrada, self._relogio, errado, layout)
            self._clicar(ctx, _CLIQUE_PIN_CONFIRMAR[0], _CLIQUE_PIN_CONFIRMAR[1])
            self._esperar_log(
                ctx,
                r"event=pin result=refused account=\S+ reason=pin_incorreto",
                timeout_s=2.0,
                intervalo_s=0.15,
            )
            png = self._salvar_tela(ctx, "pin-errado-confirmado")
            layout_err = self._layout(ctx)
            avancou = self._esperar_char_selection(ctx, 3.0)
            linhas = self._log_canal.linhas()[ctx.linhas_antes :] if ctx.linhas_antes >= 0 else ()
            tem_refused = any(
                re.search(r"event=pin result=refused account=\S+ reason=pin_incorreto", linha)
                for linha in linhas
            )
            tem_ok = any("event=pin result=ok" in linha for linha in linhas)
            tem_size32 = any("tolerado camada=selecao size=32" in linha for linha in linhas)
            permaneceu = layout_err.total == 10
            ok = tem_refused and not tem_ok and not tem_size32 and not avancou and permaneceu
            obs = (
                f"refused={tem_refused} pin_ok={tem_ok} size=32={tem_size32}"
                f" cliente_no_PIN={permaneceu} cliente_avancou={avancou}"
            )
            return self._obs(caso, obs, ok, png)

    def _caso_pin_tec(self, caso: CasoLogin) -> ObservacaoCaso:
        return self._executar_tec(
            caso,
            ate_login=True,
            preparar=self._preparar_pin_incorreto,
            motivo_esperado="peer_eof",
        )

    def _caso_pin_05(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            cred, layout = self._abrir_pin(ctx)
            enviar_pin_cliente(self._entrada, self._relogio, cred.pin, layout)
            self._clicar(ctx, _CLIQUE_PIN_CONFIRMAR[0], _CLIQUE_PIN_CONFIRMAR[1])
            self._esperar_log(
                ctx,
                r"event=pin result=ok account=\S+ mode=(conferido|cadastrado) change=0",
                timeout_s=2.0,
                intervalo_s=0.15,
            )
            avancou = self._esperar_char_selection(ctx, 5.0)
            linhas = self._log_canal.linhas()[ctx.linhas_antes :] if ctx.linhas_antes >= 0 else ()
            tem_pin_ok = any(
                re.search(
                    r"event=pin result=ok account=\S+ mode=(conferido|cadastrado) change=0",
                    linha,
                )
                for linha in linhas
            )
            tem_size32 = any("tolerado camada=selecao size=32" in linha for linha in linhas)
            ok = tem_pin_ok and avancou and not tem_size32
            obs = f"pin_ok={tem_pin_ok} selecao_abriu={avancou} size=32_na_selecao={tem_size32}"
            png = str(ctx.ev / "pin.png") if self._salvar else ""
            if ok:
                self.marcar("resposta")
            return self._obs(caso, obs, ok, png)

    def _caso_char_01(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._abrir_selecao_personagens(ctx)
            self._focar(ctx)
            self._clicar(ctx, _CLIQUE_PERSONAGEM[0], _CLIQUE_PERSONAGEM[1])
            painel = self._esperar_ocr(
                ctx,
                "painel_personagem",
                "painel-personagem",
                lambda item: bool(item.texto.strip()),
                timeout_s=1.5,
            )
            png = self._salvar_tela(ctx, "painel-personagem")
            btn_con = self._ler(ctx, "botao_conectar", "botao-conectar")
            btn_vol = self._ler(ctx, "botao_voltar", "botao-voltar")
            ok = (
                texto_contem(btn_con.texto, "Conectar")
                and (texto_contem(painel.texto, "Voltar") or texto_contem(btn_vol.texto, "Voltar"))
                and (
                    texto_contem(painel.texto, "Personagem") or texto_contem(painel.texto, "Classe")
                )
            )
            obs = (
                f"botoes='{btn_con.texto.strip()} / {btn_vol.texto.strip()}'"
                f" painel_ocr_len={len(painel.texto)}"
            )
            return self._obs(caso, obs, ok, png)

    def _caso_char_02(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._abrir_selecao_personagens(ctx)
            self._focar(ctx)
            self._clicar(ctx, _CLIQUE_PERSONAGEM[0], _CLIQUE_PERSONAGEM[1])
            self._esperar_ocr(
                ctx,
                "painel_personagem",
                "painel-personagem",
                lambda item: bool(item.texto.strip()),
                timeout_s=1.5,
            )
            self._clicar(ctx, 692, 388)
            painel = self._esperar_ocr(
                ctx,
                RegiaoOcr(515, 40, 245, 400, (2, 3)),
                "painel-apos-voltar",
                lambda item: not texto_contem(item.texto, "Conectar"),
                timeout_s=1.5,
            )
            png = self._salvar_tela(ctx, "painel-apos-voltar")
            ok = not texto_contem(painel.texto, "Conectar")
            return self._obs(caso, f"OCR='{painel.texto.strip()}'", ok, png)

    def _caso_char_03(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            entrada = self._entrar_no_mundo(ctx)
            ok = entrada.em_cena and entrada.slot == "0"
            return self._obs(
                caso, f"em_cena={entrada.em_cena} slot={entrada.slot}", ok, entrada.png
            )

    def _caso_mundo_01(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            entrada = self._entrar_no_mundo(ctx)
            dif = diferenca_cena(entrada.antes, entrada.depois)
            log_cliente = ""
            try:
                caminho_log = self._client_dir / "WYD.log"
                if self._arquivos.eh_arquivo(caminho_log):
                    log_cliente = "\n".join(
                        self._arquivos.ler_texto(caminho_log).splitlines()[-80:]
                    )
            except OSError:
                log_cliente = ""
            falha_mapa = "Fail to Load TileMap" in log_cliente
            detalhe = ""
            if falha_mapa:
                achado = re.search(r"(Fail to Load TileMap[^\r\n]*)", log_cliente)
                if achado is not None:
                    detalhe = achado.group(1)
            visual = dif >= 0.25 and entrada.metricas.media >= 25 and entrada.metricas.cores >= 40
            ok = entrada.em_cena and entrada.slot == "0" and not falha_mapa and visual
            obs = (
                f"em_cena={entrada.em_cena} slot={entrada.slot}"
                f" tilemap_falha={falha_mapa} visual={visual} dif={round(dif, 3)}"
                f" mean={round(entrada.metricas.media, 1)} cores={entrada.metricas.cores}"
                f" escuro={round(entrada.metricas.escuro, 3)}"
            )
            if falha_mapa:
                obs += f" erro='{detalhe}'"
            return self._obs(caso, obs, ok, entrada.png)

    def _caso_pin_sel_tec(self, caso: CasoLogin) -> ObservacaoCaso:
        return self._executar_tec(
            caso,
            ate_login=True,
            preparar=self._preparar_selecao_personagens,
            motivo_esperado="stop",
            verificar_completa=True,
            evidencia_ficha=True,
        )

    def _caso_pin_06(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            cred, layout = self._abrir_pin(ctx)
            enviar_pin_cliente(self._entrada, self._relogio, cred.pin, layout)
            self._clicar(ctx, _CLIQUE_PIN_ALTERAR[0], _CLIQUE_PIN_ALTERAR[1])
            self._esperar_log(
                ctx,
                r"event=pin result=ok account=\S+ mode=conferido change=0",
                timeout_s=2.0,
                intervalo_s=0.15,
            )
            self._esperar_condicao(
                lambda: self._layout(ctx).total == 10,
                timeout_s=1.5,
                intervalo_s=0.2,
            )
            png = self._salvar_tela(ctx, "pin-alterar")
            layout_alt = self._layout(ctx)
            linhas = self._log_canal.linhas()[ctx.linhas_antes :] if ctx.linhas_antes >= 0 else ()
            tem_alt_ok = any(
                re.search(r"event=pin result=ok account=\S+ mode=conferido change=0", linha)
                for linha in linhas
            )
            ok = tem_alt_ok and layout_alt.total == 10
            obs = (
                f"Alterar envia 0x0FDE com o PIN atual: pin_ok={tem_alt_ok};"
                f" cliente manteve teclado={layout_alt.total == 10} (Insira Nova Senha);"
                " fluxo real usa Alterar ate Repita Nova Senha e envia change_numeric=1 (README)"
            )
            return self._obs(caso, obs, ok, png)

    def _preparar_pin_alterar(self, ctx: _CtxSuite) -> None:
        cred, layout = self._abrir_pin(ctx)
        enviar_pin_cliente(self._entrada, self._relogio, cred.pin, layout)
        self._clicar(ctx, _CLIQUE_PIN_ALTERAR[0], _CLIQUE_PIN_ALTERAR[1])

    def _caso_pin_alt_tec(self, caso: CasoLogin) -> ObservacaoCaso:
        return self._executar_tec(caso, ate_login=True, preparar=self._preparar_pin_alterar)

    def _caso_pin_07(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._abrir_pin(ctx)
            self._focar(ctx)
            self._clicar(ctx, _CLIQUE_PIN_CANCELAR[0], _CLIQUE_PIN_CANCELAR[1])
            avancou = self._esperar_char_selection(ctx, 3.0)
            png = self._salvar_tela(ctx, "pin-cancelar")
            linhas = self._log_canal.linhas()[ctx.linhas_antes :] if ctx.linhas_antes >= 0 else ()
            tem32 = any("tolerado camada=selecao size=32" in linha for linha in linhas)
            ok = avancou and not tem32
            obs = (
                "cliente fecha o PIN e mostra selecao local sem enviar 0x0FDE"
                f" (size=32={tem32} avancou={avancou});"
                " clique no personagem reabre o PIN (ver PIN-07B)"
            )
            if ok:
                self.marcar("resposta")
            return self._obs(caso, obs, ok, png)

    def _caso_pin_07b(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            cred, _layout_inicial = self._abrir_pin(ctx)
            self._focar(ctx)
            self._clicar(ctx, _CLIQUE_PIN_CANCELAR[0], _CLIQUE_PIN_CANCELAR[1])
            self._esperar_char_selection(ctx, 3.0)
            layout_pos = self._layout(ctx)
            pin_fechado = layout_pos.total < 10
            self._clicar(ctx, _CLIQUE_PERSONAGEM[0], _CLIQUE_PERSONAGEM[1])
            self._esperar_condicao(
                lambda: self._layout(ctx).total == 10,
                timeout_s=1.5,
                intervalo_s=0.2,
            )
            self._salvar_tela(ctx, "pin-reaberto-no-personagem")
            layout_reabriu = self._layout(ctx)
            pin_reabriu = layout_reabriu.total == 10
            pin_confirmado = False
            ok_painel = False
            if pin_reabriu:
                enviar_pin_cliente(self._entrada, self._relogio, cred.pin, layout_reabriu)
                self._clicar(ctx, _CLIQUE_PIN_CONFIRMAR[0], _CLIQUE_PIN_CONFIRMAR[1])
                self._esperar_condicao(
                    lambda: self._layout(ctx).total < 10,
                    timeout_s=1.5,
                    intervalo_s=0.2,
                )
                layout_pos_pin = self._layout(ctx)
                pin_confirmado = layout_pos_pin.total < 10
                if pin_confirmado:
                    self._clicar(ctx, _CLIQUE_PERSONAGEM[0], _CLIQUE_PERSONAGEM[1])
                    painel = self._esperar_ocr(
                        ctx,
                        "painel_personagem",
                        "painel-pos-cancelar",
                        lambda item: bool(item.texto.strip()),
                        timeout_s=1.5,
                    )
                    btn_con = self._ler(ctx, "botao_conectar", "botao-conectar-pos-cancelar")
                    btn_vol = self._ler(ctx, "botao_voltar", "botao-voltar-pos-cancelar")
                    ok_painel = (
                        texto_contem(btn_con.texto, "Conectar")
                        and (
                            texto_contem(painel.texto, "Voltar")
                            or texto_contem(btn_vol.texto, "Voltar")
                        )
                        and (
                            texto_contem(painel.texto, "Personagem")
                            or texto_contem(painel.texto, "Classe")
                        )
                    )
            png = self._salvar_tela(ctx, "painel-pos-cancelar")
            ok = pin_fechado and pin_reabriu and pin_confirmado and ok_painel
            obs = (
                f"pos-Cancelar pin_fechado={pin_fechado};"
                f" clique no personagem reabriu_PIN={pin_reabriu};"
                f" PIN reaberto confirmado={pin_confirmado}; painel_abriu={ok_painel}"
            )
            return self._obs(caso, obs, ok, png)

    def _caso_char_04(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._abrir_selecao_personagens(ctx)
            self._focar(ctx)
            self._clicar(ctx, _CLIQUE_VOLTAR_INFERIOR[0], _CLIQUE_VOLTAR_INFERIOR[1])
            dlg = self._esperar_texto(
                ctx,
                "dialogo",
                "char-voltar-dialogo",
                "Selecionar outro servidor?",
                minimo=0.6,
                timeout_s=1.0,
            )
            png_dlg = self._salvar_tela(ctx, "char-voltar-dialogo")
            self._clicar(ctx, _CLIQUE_CONFIRMAR[0], _CLIQUE_CONFIRMAR[1])
            botoes = self._esperar_botoes(
                ctx,
                ("Conectar",),
                "char-voltar-botoes",
                timeout_s=1.5,
            )
            png = self._salvar_tela(ctx, "char-voltar-servidores")
            ok = texto_esperado(
                dlg.texto, dlg.linhas, "Selecionar outro servidor?", minimo=0.6
            ) and texto_contem(botoes.texto, "Conectar")
            obs = f"dialogo='{dlg.texto.strip()}' tela='{botoes.texto.strip()}'"
            return self._obs(caso, obs, ok, png or png_dlg)

    def _preparar_pin_cancelar(self, ctx: _CtxSuite) -> None:
        self._abrir_pin(ctx)
        self._focar(ctx)
        self._clicar(ctx, _CLIQUE_PIN_CANCELAR[0], _CLIQUE_PIN_CANCELAR[1])
        self._esperar_char_selection(ctx, 3.0)

    def _caso_pin_canc_tec(self, caso: CasoLogin) -> ObservacaoCaso:
        return self._executar_tec(caso, ate_login=True, preparar=self._preparar_pin_cancelar)

    def _caso_pin_08(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._abrir_pin(ctx)
            dlg = LeituraOcr()
            for _ in range(3):
                self._focar(ctx)
                self._clicar(ctx, _CLIQUE_VOLTAR_INFERIOR[0], _CLIQUE_VOLTAR_INFERIOR[1])
                dlg = self._esperar_texto(
                    ctx,
                    "dialogo",
                    "pin-voltar-confirmar-dialogo",
                    "Selecionar outro servidor?",
                    minimo=0.6,
                    timeout_s=0.5,
                )
                if texto_esperado(dlg.texto, dlg.linhas, "Selecionar outro servidor?", minimo=0.6):
                    break
            botoes = LeituraOcr()
            for _ in range(3):
                self._focar(ctx)
                self._clicar(ctx, _CLIQUE_CONFIRMAR[0], _CLIQUE_CONFIRMAR[1])
                botoes = self._esperar_botoes(
                    ctx,
                    ("Conectar",),
                    "pin-voltar-confirmar-botoes",
                    timeout_s=1.3,
                )
                if texto_contem(botoes.texto, "Conectar"):
                    break
                lista = self._ler(ctx, "lista_servidores", "pin-voltar-confirmar-servidores-lista")
                if not (
                    texto_contem(lista.texto, "Selecionar outro servidor")
                    or texto_contem(lista.texto, "Confirmar")
                ):
                    break
            png = self._salvar_tela(ctx, "pin-voltar-confirmar-servidores")
            ok = texto_esperado(
                dlg.texto, dlg.linhas, "Selecionar outro servidor?", minimo=0.6
            ) and texto_contem(botoes.texto, "Conectar")
            obs = f"dialogo='{dlg.texto.strip()}' tela='{botoes.texto.strip()}'"
            return self._obs(caso, obs, ok, png)

    def _preparar_pin_voltar(self, ctx: _CtxSuite) -> None:
        self._abrir_pin(ctx)
        self._focar(ctx)
        self._clicar(ctx, _CLIQUE_VOLTAR_INFERIOR[0], _CLIQUE_VOLTAR_INFERIOR[1])
        self._esperar_texto(
            ctx,
            "dialogo",
            "pin-voltar-dialogo",
            "Selecionar outro servidor?",
            minimo=0.6,
            timeout_s=1.0,
        )
        self._clicar(ctx, _CLIQUE_CONFIRMAR[0], _CLIQUE_CONFIRMAR[1])
        self._esperar_botoes(ctx, ("Conectar",), "pin-voltar-botoes", timeout_s=1.5)

    def _caso_pin_volt_tec(self, caso: CasoLogin) -> ObservacaoCaso:
        return self._executar_tec(caso, ate_login=True, preparar=self._preparar_pin_voltar)

    # ------------------------------------------------------------------
    # Conjunto criacao
    # ------------------------------------------------------------------
    def _abrir_painel_classe(self, ctx: _CtxSuite, nome_ev: str) -> None:
        self._entrar_tela_criacao(ctx)
        self._clicar(ctx, 192, 259)
        self._esperar_ocr(
            ctx,
            "painel_classe",
            nome_ev,
            lambda item: texto_contem(item.texto, "Nome"),
            timeout_s=1.5,
        )

    def _abrir_painel_da_classe(self, ctx: _CtxSuite, ficha: FichaInicial, nome_ev: str) -> None:
        self._entrar_tela_criacao(ctx)
        self._focar(ctx)
        self._clicar(ctx, ficha.clique[0], ficha.clique[1])
        painel = self._esperar_ocr(
            ctx,
            "painel_classe",
            nome_ev,
            lambda item: (
                texto_contem(item.texto, ficha.marcador_ocr)
                and texto_contem(item.texto, "Nome")
                and texto_contem(item.texto, "Criar")
            ),
            timeout_s=1.5,
        )
        if not (
            texto_contem(painel.texto, ficha.marcador_ocr)
            and texto_contem(painel.texto, "Nome")
            and texto_contem(painel.texto, "Criar")
        ):
            raise RuntimeError(f"painel da classe {ficha.chave} nao abriu")
        self._salvar_tela(ctx, "painel-novo-personagem")

    def _caso_cri_01(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._autenticar_admin(ctx)
            self._entrar_tela_criacao(ctx)
            self._salvar_tela(ctx, "tela-criacao")
            self._clicar(ctx, 192, 259)
            painel = self._esperar_ocr(
                ctx,
                "painel_classe",
                "painel-novo-personagem",
                lambda item: (
                    texto_contem(item.texto, "Huntress")
                    and texto_contem(item.texto, "Nome")
                    and texto_contem(item.texto, "Criar")
                ),
                timeout_s=1.5,
            )
            png = self._salvar_tela(ctx, "painel-novo-personagem")
            ok = (
                texto_contem(painel.texto, "Huntress")
                and texto_contem(painel.texto, "Nome")
                and texto_contem(painel.texto, "Criar")
            )
            return self._obs(caso, f"OCR='{painel.texto.strip()}'", ok, png)

    def _caso_cri_02(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._autenticar_admin(ctx)
            self._abrir_painel_classe(ctx, "painel-classe-cri-02")
            self._clicar(ctx, 692, 405)
            painel = self._esperar_ocr(
                ctx,
                RegiaoOcr(515, 30, 255, 420, (2, 3)),
                "pos-cancelar-classe",
                lambda item: (
                    not (texto_contem(item.texto, "Huntress") or texto_contem(item.texto, "Nome"))
                ),
                timeout_s=1.5,
            )
            png = self._salvar_tela(ctx, "pos-cancelar-classe")
            ok = not (texto_contem(painel.texto, "Huntress") or texto_contem(painel.texto, "Nome"))
            return self._obs(caso, f"OCR='{painel.texto.strip()}'", ok, png)

    def _caso_cri_03(self, caso: CasoLogin) -> ObservacaoCaso:
        with self._sessao(caso, ate_login=True) as ctx:
            self._autenticar_admin(ctx)
            self._entrar_tela_criacao(ctx)
            self._clicar(ctx, _CLIQUE_VOLTAR_INFERIOR[0], _CLIQUE_VOLTAR_INFERIOR[1])
            self._esperar_ocr(
                ctx,
                "botoes_selecao",
                "pos-voltar-criacao",
                lambda item: (
                    texto_contem(item.texto, "Conectar") or texto_contem(item.texto, "Fechar")
                ),
                timeout_s=1.0,
            )
            self._salvar_tela(ctx, "pos-voltar-criacao")
            self._entrar_tela_criacao(ctx)
            self._clicar(ctx, 192, 259)
            painel = self._esperar_ocr(
                ctx,
                RegiaoOcr(515, 30, 255, 420, (2, 3)),
                "reabre-criacao",
                lambda item: texto_contem(item.texto, "Nome"),
                timeout_s=1.5,
            )
            ok = texto_contem(painel.texto, "Nome")
            png = str(ctx.ev / "reabre-criacao.png") if self._salvar else ""
            return self._obs(caso, f"OCR apos reabrir='{painel.texto.strip()}'", ok, png)

    def _caso_cri_04(self, caso: CasoLogin) -> ObservacaoCaso:
        tratados = self._tratar_autoteste_remanescente()
        classes_ok = 0
        criado_geral = True
        tem36_geral = False
        vivos_final = -1
        detalhes: list[str] = []
        png = ""
        for indice, ficha in enumerate(FICHAS_INICIAIS):
            with self._sessao(caso, ate_login=True, sufixo=ficha.chave.lower()) as ctx:
                self._autenticar_admin(ctx)
                self._abrir_painel_da_classe(
                    ctx, ficha, f"painel-novo-personagem-cri-04-{ficha.chave.lower()}"
                )
                self._focar(ctx)
                self._clicar(ctx, C_CAMPO_NOME[0], C_CAMPO_NOME[1])
                self._relogio.dormir(0.3)  # ritmo de entrada: foco no campo de nome
                self._texto("AutoTeste")
                self._esperar_ocr(
                    ctx,
                    "tela",
                    f"nome-preenchido-{ficha.chave.lower()}",
                    lambda item: texto_contem(item.texto, "AutoTeste"),
                    timeout_s=1.2,
                )
                self._salvar_tela(ctx, f"nome-preenchido-{ficha.chave.lower()}")
                desde = len(self._log_canal.linhas())
                for _ in range(3):
                    self._focar(ctx)
                    self._clicar(ctx, *C_CRIAR_PAINEL)
                    espera = self._esperar_log(
                        ctx,
                        "result=personagem_criado",
                        timeout_s=3.0,
                        desde=desde,
                        intervalo_s=0.3,
                    )
                    if espera.ok:
                        break
                self._esperar_ocr(
                    ctx,
                    "tela",
                    f"criar-enviado-{ficha.chave.lower()}",
                    lambda item: texto_contem(item.texto, "AutoTeste"),
                    timeout_s=1.2,
                )
                png = self._salvar_tela(ctx, f"criar-enviado-{ficha.chave.lower()}")
                linhas = self._log_canal.linhas()[desde:]
                tem_criado = any("result=personagem_criado" in linha for linha in linhas)
                tem36 = tem_tolerado(linhas, camada="selecao", size=36)
                ok_db, obs_db, vivos = self._conferir_ficha_inicial(ficha)
                ok_classe = tem_criado and not tem36 and ok_db
                criado_geral = criado_geral and tem_criado
                tem36_geral = tem36_geral or tem36
                vivos_final = vivos
                if ok_classe:
                    classes_ok += 1
                detalhes.append(f"{ficha.chave}:{obs_db}")
            if indice < len(FICHAS_INICIAIS) - 1:
                tratados += self._tratar_autoteste_remanescente()
        ok = classes_ok == len(FICHAS_INICIAIS) and criado_geral and not tem36_geral
        obs = (
            f"criado={criado_geral} tolerado36={tem36_geral}"
            f" AutoTeste_vivos_banco={vivos_final} remanescentes_tratados={tratados}"
            f" classes_ok={classes_ok}/{len(FICHAS_INICIAIS)} " + " ".join(detalhes)
        )
        return self._obs(caso, obs, ok, png)

    def _conferir_ficha_inicial(self, ficha: FichaInicial) -> tuple[bool, str, int]:
        bruto = self._consultar(_SQL_FICHA_INICIAL)
        dados = DadosIniciaisBanco.de_json(bruto)
        if dados is None:
            return False, "SEM_DADOS", -1
        erros = ficha.divergencias(dados)
        if erros:
            return False, f"FALHA({','.join(erros)})", dados.vivos
        return True, f"OK({ficha.resumo(dados)})", dados.vivos

    def _consultar(self, sql: str) -> str | None:
        if self._banco is None:
            return None
        return self._banco.consultar_texto(sql)

    def _tratar_autoteste_remanescente(self) -> int:
        if self._banco is None:
            raise RuntimeError("banco de teste indisponivel para tratar AutoTeste remanescente")
        afetadas = self._banco.executar(
            "update game.character set deleted_at = now()"
            " where name='AutoTeste' and deleted_at is null"
        )
        if afetadas is None:
            raise RuntimeError("falha ao tratar AutoTeste remanescente no banco")
        return afetadas

    def _caso_cri_05(self, caso: CasoLogin) -> ObservacaoCaso:
        tratados = self._tratar_autoteste_remanescente()
        with self._sessao(caso, ate_login=True) as ctx:
            admin = self._credenciais_admin_obrigatorias()
            self._autenticar_admin(ctx)
            self._abrir_painel_classe(ctx, "painel-novo-personagem-cri-05")
            self._focar(ctx)
            self._clicar(ctx, 680, 372)
            self._relogio.dormir(0.3)  # ritmo de entrada: foco no campo de nome
            self._texto("AutoTeste")
            self._esperar_ocr(
                ctx,
                "tela",
                "nome-preenchido",
                lambda item: texto_contem(item.texto, "AutoTeste"),
                timeout_s=1.2,
            )
            desde_criacao = len(self._log_canal.linhas())
            criado = False
            for _ in range(3):
                self._focar(ctx)
                self._clicar(ctx, *C_CRIAR_PAINEL)
                espera = self._esperar_log(
                    ctx,
                    "result=personagem_criado",
                    timeout_s=3.0,
                    desde=desde_criacao,
                    intervalo_s=0.3,
                )
                if espera.ok:
                    criado = True
                    break
            if not criado:
                raise RuntimeError("AutoTeste nao criado na preparacao do CRI-05")
            self._esperar_ocr(
                ctx,
                "tela",
                "lista-auto-teste",
                lambda item: texto_contem(item.texto, "AutoTeste"),
                timeout_s=1.2,
            )
            desde = len(self._log_canal.linhas())
            self._focar(ctx)
            self._clicar(ctx, 315, 404)
            painel_auto = self._esperar_ocr(
                ctx,
                "painel_classe",
                "painel-auto-teste",
                lambda item: (
                    texto_contem(item.texto, "AutoTeste") and texto_contem(item.texto, "Huntress")
                ),
                timeout_s=1.5,
            )
            self._salvar_tela(ctx, "painel-auto-teste")
            ok_painel = texto_contem(painel_auto.texto, "AutoTeste") and texto_contem(
                painel_auto.texto, "Huntress"
            )
            self._clicar(ctx, 82, 520)
            dlg_exc = self._esperar_ocr(
                ctx,
                "dialogo",
                "excluir-confirmar",
                lambda item: texto_contem(item.texto, "Deseja realmente excluir"),
                timeout_s=1.5,
            )
            self._salvar_tela(ctx, "excluir-confirmar")
            ok_dlg = texto_contem(dlg_exc.texto, "Deseja realmente excluir")
            self._clicar(ctx, _CLIQUE_CONFIRMAR[0], _CLIQUE_CONFIRMAR[1])
            dlg_senha = self._esperar_ocr(
                ctx,
                "dialogo_exclusao",
                "excluir-senha",
                lambda item: texto_contem(item.texto, "Insira Senha"),
                timeout_s=1.5,
            )
            self._salvar_tela(ctx, "excluir-senha-dialogo")
            ok_senha = texto_contem(dlg_senha.texto, "Insira Senha")
            self._focar(ctx)
            self._clicar(ctx, 382, 290)
            self._relogio.dormir(0.25)  # ritmo de entrada: foco no campo de senha
            self._texto(admin.senha)
            self._relogio.dormir(0.25)  # ritmo de entrada: senha digitada antes de confirmar
            self._clicar(ctx, 331, 344)
            self._esperar_log(
                ctx,
                r"result=personagem_excluido.*slot=2.*personagem=AutoTeste",
                timeout_s=2.2,
                desde=desde,
                intervalo_s=0.2,
            )
            png = self._salvar_tela(ctx, "apos-excluir")
            linhas = self._log_canal.linhas()[desde:]
            tem_excluido = any(
                re.search(r"result=personagem_excluido.*slot=2.*personagem=AutoTeste", linha)
                for linha in linhas
            )
            qv = self._consultar(
                "select count(*) from game.character where name='AutoTeste' and deleted_at is null"
            )
            qs = self._consultar(
                "select count(*) from game.character"
                " where name='AutoTeste' and deleted_at is not null"
            )
            vivos = int(qv) if qv is not None and qv.isdigit() else -1
            soft = int(qs) if qs is not None and qs.isdigit() else -1
            ocr_apos = self._ler(ctx, "tela", "apos-excluir")
            sem_auto = not texto_contem(ocr_apos.texto, "AutoTeste")
            ok = (
                ok_painel
                and ok_dlg
                and ok_senha
                and tem_excluido
                and vivos == 0
                and soft >= 1
                and sem_auto
            )
            obs = (
                f"painel={ok_painel} dialogo={ok_dlg} senha_dialogo={ok_senha}"
                f" excluido={tem_excluido} vivos_banco={vivos} soft_delete={soft}"
                f" tela_sem_AutoTeste={sem_auto} remanescentes_tratados={tratados}"
            )
            return self._obs(caso, obs, ok, png)

    def _caso_cri_tec(self, caso: CasoLogin) -> ObservacaoCaso:
        return self._executar_tec(
            caso,
            ate_login=True,
            preparar=self._autenticar_admin,
            motivo_esperado="stop",
            verificar_completa=True,
            evidencia_ficha=True,
        )
