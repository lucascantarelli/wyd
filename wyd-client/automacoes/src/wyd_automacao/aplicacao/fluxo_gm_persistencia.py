"""Acoes GM de persistencia: set/move/save e relogin com estado salvo."""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path

from wyd_automacao.aplicacao.comando_gm import (
    aguardar_comando_gm,
    aguardar_teleporte_gm,
    enviar_comando_gm,
    linha_em_cena_em,
)
from wyd_automacao.aplicacao.fluxo_canal import salvar_tela_rotulada
from wyd_automacao.aplicacao.tempo import RelogioMedido
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.entrada import Entrada
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.log_servidor import LogServidor
from wyd_automacao.portas.relogio import Relogio
from wyd_automacao.portas.tela import Tela

DESTINO_PERSISTENCIA = (2145, 2147)
DESTINO_SPAWN = (2096, 2096)
LEVEL_PERSISTENCIA = 399
LEVEL_RESTAURADO = 400
ESPERA_GM_S = 6.0


@dataclass(frozen=True, slots=True)
class _ContextoGm:
    log_canal: LogServidor
    janela: Janela
    entrada: Entrada
    cron: RelogioMedido
    handle: int
    sessao_servidor: int
    ev_dir: Path
    tela: Tela
    arquivos: Arquivos
    salvar: bool
    svg: list[str]

    def anotar_tela(self, *, nome: str, rotulo: str) -> None:
        salvar_tela_rotulada(
            tela=self.tela,
            janela=self.janela,
            relogio=self.cron,
            handle=self.handle,
            ev_dir=self.ev_dir,
            nome=nome,
            salvar=self.salvar,
            arquivos=self.arquivos,
            svg=self.svg,
            rotulo=rotulo,
        )

    def executar(
        self,
        *,
        comando: str,
        nome: str,
        rotulo: str,
        tela_nome: str,
        destino: tuple[int, int] | None = None,
    ) -> bool:
        antes = len(self.log_canal.linhas())
        texto = enviar_comando_gm(
            janela=self.janela,
            entrada=self.entrada,
            relogio=self.cron,
            handle=self.handle,
            comando=comando,
        )
        if destino is None:
            ok, linha = aguardar_comando_gm(
                ler_log=self.log_canal.linhas,
                desde=antes,
                sessao=self.sessao_servidor,
                comando=nome,
                timeout_s=ESPERA_GM_S,
                cron=self.cron,
            )
        else:
            ok, linha = aguardar_teleporte_gm(
                ler_log=self.log_canal.linhas,
                desde=antes,
                sessao=self.sessao_servidor,
                x=destino[0],
                y=destino[1],
                timeout_s=ESPERA_GM_S,
                cron=self.cron,
            )
        self.svg.extend((f"{rotulo}_comando='{texto}'", f"{rotulo}_ok={ok}"))
        if ok:
            self.svg.append(f"{rotulo}_linha='{linha}'")
        self.cron.dormir(0.5)
        self.anotar_tela(
            nome=tela_nome if ok else f"{tela_nome}-sem-confirmacao",
            rotulo=rotulo,
        )
        return ok


def executar_acao_gm_save(
    *,
    log_canal: LogServidor,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    arquivos: Arquivos,
    relogio: Relogio,
    handle: int,
    sessao_servidor: int,
    ev_dir: Path,
    salvar: bool,
    svg: list[str],
) -> bool:
    """Ajusta nivel (visivel), move, confirma teleporte e envia /gm save."""
    cron = RelogioMedido(relogio)
    ctx = _ContextoGm(
        log_canal=log_canal,
        janela=janela,
        entrada=entrada,
        cron=cron,
        handle=handle,
        sessao_servidor=sessao_servidor,
        ev_dir=ev_dir,
        tela=tela,
        arquivos=arquivos,
        salvar=salvar,
        svg=svg,
    )
    x, y = DESTINO_PERSISTENCIA
    ok_set = ctx.executar(
        comando=f"set level {LEVEL_PERSISTENCIA}",
        nome="set",
        rotulo="gm_save_set",
        tela_nome="06-gm-set-persistencia",
    )
    ok_move = ctx.executar(
        comando=f"move {x},{y}",
        nome="move",
        rotulo="gm_save_move",
        tela_nome="07-gm-move-persistencia",
        destino=DESTINO_PERSISTENCIA,
    )
    ok_save = ctx.executar(
        comando="save",
        nome="save",
        rotulo="gm_save_cmd",
        tela_nome="08-gm-save",
    )
    ok = ok_set and ok_move and ok_save
    svg.append(f"gm_save_ok={ok}")
    return ok


def executar_acao_gm_relogin(
    *,
    log_canal: LogServidor,
    janela: Janela,
    entrada: Entrada,
    tela: Tela,
    arquivos: Arquivos,
    relogio: Relogio,
    handle: int,
    sessao_servidor: int,
    linha_em_cena: str,
    ev_dir: Path,
    salvar: bool,
    svg: list[str],
    entrada_esperada: tuple[int, int] | None = None,
) -> bool:
    """Confirma a entrada esperada apos relogin e restaura nivel e posicao."""
    cron = RelogioMedido(relogio)
    ctx = _ContextoGm(
        log_canal=log_canal,
        janela=janela,
        entrada=entrada,
        cron=cron,
        handle=handle,
        sessao_servidor=sessao_servidor,
        ev_dir=ev_dir,
        tela=tela,
        arquivos=arquivos,
        salvar=salvar,
        svg=svg,
    )
    sx, sy = DESTINO_SPAWN
    ex, ey = entrada_esperada or DESTINO_SPAWN
    entrada_ok = linha_em_cena_em(linha_em_cena, sessao=sessao_servidor, x=ex, y=ey)
    svg.append(f"gm_relogin_entrada_esperada={ex},{ey}")
    svg.append(f"gm_relogin_entrada_ok={entrada_ok}")
    svg.append(f"gm_relogin_linha='{linha_em_cena}'")
    if not entrada_ok:
        if (ex, ey) == DESTINO_SPAWN:
            motivo = "entrada fora do spawn de Armia"
        else:
            motivo = f"entrada fora da posicao esperada {ex},{ey}"
        svg.append(f"gm_relogin_motivo='{motivo}'")
    cron.dormir(0.5)
    tela_entrada = "06-relogin-mundo" if entrada_ok else "06-relogin-fora-da-posicao"
    ctx.anotar_tela(nome=tela_entrada, rotulo="gm_relogin")
    ok_level = ctx.executar(
        comando=f"set level {LEVEL_RESTAURADO}",
        nome="set",
        rotulo="gm_relogin_restaurar_level",
        tela_nome="07-restauracao-level",
    )
    ok_move = ctx.executar(
        comando=f"move {sx},{sy}",
        nome="move",
        rotulo="gm_restauracao",
        tela_nome="08-restauracao-spawn",
        destino=DESTINO_SPAWN,
    )
    ok = entrada_ok and ok_level and ok_move
    svg.append(f"gm_relogin_ok={ok}")
    return ok
