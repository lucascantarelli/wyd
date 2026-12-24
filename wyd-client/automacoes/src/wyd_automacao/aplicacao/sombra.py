"""Observador passivo de sombra: gera evidencia sem clicar nem digitar."""

from __future__ import annotations

import json
from collections.abc import Mapping
from dataclasses import asdict, dataclass
from pathlib import Path
from typing import Any

from wyd_automacao.aplicacao.leitura_ocr import ler_layout_pin_da_area, ler_regiao_ocr
from wyd_automacao.dominio.originais import HASHES_ORIGINAIS, NOMES_ORIGINAIS, estado_originais
from wyd_automacao.dominio.tela import metricas_cena
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.janela import Janela
from wyd_automacao.portas.ocr import Ocr
from wyd_automacao.portas.processo import Processos
from wyd_automacao.portas.relogio import Relogio
from wyd_automacao.portas.tela import Tela

PROCESSOS_OBSERVADOS = ("WYD", "WYDLauncher", "wyd-capture-endpoint")
OCR_CADA_CICLOS = 5


@dataclass(frozen=True, slots=True)
class ResultadoSombra:
    """Resumo do observador passivo e caminhos gerados."""

    ok: bool
    ciclos: int
    eventos: int
    pngs: int
    saida: Path
    resumo: dict[str, Any]


def _processos_atuais(processos: Processos) -> dict[str, tuple[int, ...]]:
    return {nome: processos.pids_por_nome(nome) for nome in PROCESSOS_OBSERVADOS}


def _primeiro_handle(janela: Janela, pids: tuple[int, ...]) -> int | None:
    for pid in pids:
        handle = janela.principal(pid)
        if handle:
            return handle
    return None


def executar_sombra(
    *,
    processos: Processos,
    janela: Janela,
    tela: Tela,
    ocr: Ocr,
    arquivos: Arquivos,
    relogio: Relogio,
    client_dir: Path,
    saida_dir: Path,
    arquivo_parada: Path | None = None,
    intervalo_s: float = 2.0,
    max_pngs: int = 60,
    timeout_s: float | None = None,
    hashes_originais: Mapping[str, str] = HASHES_ORIGINAIS,
) -> ResultadoSombra:
    """Observa processos, tela, PIN e mensagens gravando `eventos.jsonl`/PNGs."""
    if intervalo_s <= 0:
        raise ValueError("intervalo_s deve ser positivo")
    if max_pngs < 0:
        raise ValueError("max_pngs nao pode ser negativo")
    if timeout_s is not None and timeout_s <= 0:
        raise ValueError("timeout_s deve ser positivo")
    arquivos.garantir_diretorio(saida_dir)
    eventos_path = saida_dir / "eventos.jsonl"
    inicio_utc = relogio.agora_utc()
    hashes_inicio = {nome: arquivos.hash_sha256(client_dir / nome) for nome in NOMES_ORIGINAIS}
    estado_inicio = estado_originais(hashes_inicio, hashes_originais)
    seq = 0
    eventos = 0
    pngs = 0
    ciclos = 0
    ultimo_processos: dict[str, tuple[int, ...]] | None = None
    ultima_assinatura = ""
    max_ciclos = None if timeout_s is None else max(1, round(timeout_s / intervalo_s))
    while True:
        if arquivo_parada is not None and arquivos.existe(arquivo_parada):
            break
        if max_ciclos is not None and ciclos >= max_ciclos:
            break
        seq += 1
        ciclos += 1
        estado_proc = _processos_atuais(processos)
        mudou_processos = estado_proc != ultimo_processos
        evento: dict[str, Any] = {
            "seq": seq,
            "t": relogio.agora_utc(),
            "processos": {chave: list(pids) for chave, pids in estado_proc.items()},
        }
        pids_wyd = estado_proc["WYD"]
        handle = _primeiro_handle(janela, pids_wyd)
        if pids_wyd and handle:
            try:
                area = janela.area_cliente(handle)
                imagem = tela.capturar_regiao(area.x, area.y, area.largura, area.altura)
                cena = metricas_cena(imagem)
                layout = ler_layout_pin_da_area(imagem)
                evento["evento"] = "amostra"
                evento["janela"] = {
                    "pid": pids_wyd[0],
                    "x": area.x,
                    "y": area.y,
                    "largura": area.largura,
                    "altura": area.altura,
                }
                evento["cena"] = {
                    "media": round(cena.media, 3),
                    "escuro": round(cena.escuro, 5),
                    "cores": cena.cores,
                }
                evento["pin_total"] = layout.total
                evento["pin_linha1"] = layout.linha1
                evento["pin_linha2"] = layout.linha2
                assinatura = f"{cena.cores}:{round(cena.media, 1)}:{layout.linha1}:{layout.linha2}"
                if assinatura != ultima_assinatura and pngs < max_pngs:
                    nome_png = f"sombra-{seq:04d}.png"
                    tela.salvar(imagem, saida_dir / nome_png)
                    pngs += 1
                    ultima_assinatura = assinatura
                    evento["png"] = nome_png
                if ciclos % OCR_CADA_CICLOS == 0:
                    try:
                        leitura = ler_regiao_ocr(
                            tela=tela,
                            ocr=ocr,
                            janela=janela,
                            arquivos=arquivos,
                            handle=handle,
                            regiao="mensagem",
                            temp_dir=saida_dir,
                            evidencias_dir=None,
                            nome_evidencia="sombra",
                        )
                        evento["ocr_mensagem"] = leitura.texto
                        if leitura.png:
                            arquivos.remover(Path(leitura.png))
                    except Exception as exc:
                        evento["ocr_erro"] = f"{type(exc).__name__}: {exc}"
            except Exception as exc:
                evento["evento"] = "erro_amostra"
                evento["erro"] = f"{type(exc).__name__}: {exc}"
        elif mudou_processos:
            evento["evento"] = "processos"
        if "evento" in evento:
            arquivos.anexar_texto(
                eventos_path, json.dumps(evento, ensure_ascii=True, sort_keys=True) + "\n"
            )
            eventos += 1
        ultimo_processos = estado_proc
        relogio.dormir(intervalo_s)

    hashes_fim = {nome: arquivos.hash_sha256(client_dir / nome) for nome in NOMES_ORIGINAIS}
    estado_fim = estado_originais(hashes_fim, hashes_originais)
    processos_finais = {chave: list(pids) for chave, pids in _processos_atuais(processos).items()}
    resumo: dict[str, Any] = {
        "ok": True,
        "saida": str(saida_dir),
        "inicio_utc": inicio_utc,
        "fim_utc": relogio.agora_utc(),
        "ciclos": ciclos,
        "eventos": eventos,
        "pngs": pngs,
        "hashes_iniciais": hashes_inicio,
        "hashes_finais": hashes_fim,
        "originais_inicio": asdict(estado_inicio),
        "originais_fim": asdict(estado_fim),
        "processos_finais": processos_finais,
    }
    arquivos.escrever_atomico(
        saida_dir / "resumo.json",
        json.dumps(resumo, ensure_ascii=True, indent=2, sort_keys=True) + "\n",
    )
    return ResultadoSombra(
        ok=True,
        ciclos=ciclos,
        eventos=eventos,
        pngs=pngs,
        saida=saida_dir,
        resumo=resumo,
    )
