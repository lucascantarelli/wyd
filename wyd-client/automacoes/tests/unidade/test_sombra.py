import json
from pathlib import Path
from typing import Any

import pytest
from apoio_f5 import ImagemFalsa, JanelaFalsa, ProcessosFalsos, RelogioFalso, TelaFalsa
from apoio_f6 import (
    CenarioCaptura,
    JanelaQuebrada,
    OcrFalso,
    ProcessosAlteradores,
    cenario_captura,
    imagem_teclado_pin,
)

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.aplicacao.sombra import ResultadoSombra, executar_sombra


def _executar(
    c: CenarioCaptura,
    *,
    processos: ProcessosFalsos | None = None,
    janela: JanelaFalsa | None = None,
    tela: TelaFalsa | None = None,
    ocr: OcrFalso | None = None,
    intervalo_s: float = 0.01,
    timeout_s: float | None = 0.05,
    max_pngs: int = 60,
    parada: Path | None = None,
) -> ResultadoSombra:
    return executar_sombra(
        processos=processos or ProcessosFalsos(),
        janela=janela or JanelaFalsa(),
        tela=tela or TelaFalsa(),
        ocr=ocr or OcrFalso(),
        arquivos=ArquivosSistema(),
        relogio=RelogioFalso(),
        client_dir=c.client_dir,
        saida_dir=c.raiz / "sombra",
        arquivo_parada=parada,
        intervalo_s=intervalo_s,
        max_pngs=max_pngs,
        timeout_s=timeout_s,
        hashes_originais=c.hashes,
    )


def _eventos(r: ResultadoSombra) -> list[dict[str, Any]]:
    texto = (r.saida / "eventos.jsonl").read_text(encoding="utf-8")
    return [json.loads(linha) for linha in texto.splitlines() if linha.strip()]


def test_sombra_sem_cliente_pula_ciclos_ociosos(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path, com_bin=False)
    r = _executar(c, timeout_s=0.03)
    assert r.ok is True
    assert r.saida == tmp_path / "sombra"
    assert r.ciclos == 3
    assert r.eventos == 1
    assert r.pngs == 0
    resumo = r.resumo
    assert resumo["ciclos"] == 3
    assert resumo["eventos"] == 1
    assert resumo["pngs"] == 0
    assert resumo["processos_finais"] == {
        "WYD": [],
        "WYDLauncher": [],
        "wyd-capture-endpoint": [],
    }
    assert resumo["originais_inicio"]["ok"] is True
    assert resumo["originais_fim"]["ok"] is True
    assert resumo["hashes_iniciais"] == c.hashes
    assert resumo["hashes_finais"] == c.hashes
    assert json.loads((r.saida / "resumo.json").read_text(encoding="utf-8")) == resumo
    eventos = _eventos(r)
    assert len(eventos) == 1
    assert eventos[0]["evento"] == "processos"
    assert eventos[0]["processos"] == {
        "WYD": [],
        "WYDLauncher": [],
        "wyd-capture-endpoint": [],
    }


def test_sombra_com_cliente_grava_png_layout_e_ocr(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path, com_bin=False)
    processos = ProcessosFalsos()
    processos.por_nome["WYD"] = [7]
    janela = JanelaFalsa()
    janela.principais = {7: 70}

    def capturar(x: int, y: int, largura: int, altura: int) -> ImagemFalsa:
        _ = (x, y)
        if largura == 800 and altura == 600:
            return imagem_teclado_pin()
        return ImagemFalsa(largura, altura, (50, 50, 50))

    tela = TelaFalsa(imagem=imagem_teclado_pin(), ao_capturar=capturar, gravar=True)
    ocr = OcrFalso("Servidor cheio")
    r = _executar(
        c,
        processos=processos,
        janela=janela,
        tela=tela,
        ocr=ocr,
        timeout_s=0.05,
        max_pngs=10,
    )
    assert r.ciclos == 5
    assert r.eventos == 5
    assert r.pngs == 1
    eventos = _eventos(r)
    assert len(eventos) == 5
    primeiro = eventos[0]
    assert primeiro["evento"] == "amostra"
    assert primeiro["janela"] == {
        "pid": 7,
        "x": 3,
        "y": 26,
        "largura": 800,
        "altura": 600,
    }
    assert primeiro["pin_total"] == 10
    assert primeiro["pin_linha1"] == "12345"
    assert primeiro["pin_linha2"] == "67890"
    assert primeiro["png"] == "sombra-0001.png"
    assert primeiro["cena"] == {"media": 0.0, "escuro": 1.0, "cores": 1}
    assert eventos[-1]["ocr_mensagem"] == "Servidor cheio"
    assert len(ocr.chamadas) >= 1
    assert (r.saida / "sombra-0001.png").is_file()
    assert not (r.saida / "sombra-0002.png").exists()
    assert list(r.saida.glob("wyd-ocr-*.png")) == []
    assert r.resumo["pngs"] == 1
    assert r.resumo["processos_finais"]["WYD"] == [7]
    assert r.resumo["originais_fim"]["ok"] is True


def test_sombra_para_por_arquivo_sentinela(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path, com_bin=False)
    parada = tmp_path / "parar"
    parada.write_text("parar\n", encoding="utf-8")
    r = _executar(c, timeout_s=0.03, parada=parada)
    assert r.ok is True
    assert r.ciclos == 0
    assert r.eventos == 0
    assert r.pngs == 0
    assert not (r.saida / "eventos.jsonl").exists()
    assert (r.saida / "resumo.json").is_file()
    assert r.resumo["processos_finais"] == {
        "WYD": [],
        "WYDLauncher": [],
        "wyd-capture-endpoint": [],
    }


def test_sombra_registra_erro_de_amostra_sem_parar(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path, com_bin=False)
    processos = ProcessosFalsos()
    processos.por_nome["WYD"] = [7]
    janela = JanelaQuebrada()
    janela.principais = {7: 70}
    r = _executar(c, processos=processos, janela=janela, timeout_s=0.01)
    assert r.ok is True
    assert r.ciclos == 1
    assert r.eventos == 1
    assert r.pngs == 0
    eventos = _eventos(r)
    assert eventos[0]["evento"] == "erro_amostra"
    assert "RuntimeError: area indisponivel" in eventos[0]["erro"]


def test_sombra_detecta_alteracao_nos_hashes_originais(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path, com_bin=False)
    processos = ProcessosAlteradores(c.client_dir / "WYD.exe")
    r = _executar(c, processos=processos, timeout_s=0.01)
    resumo = r.resumo
    assert resumo["hashes_iniciais"] == c.hashes
    assert resumo["hashes_finais"]["WYD.exe"] != c.hashes["WYD.exe"]
    assert resumo["hashes_finais"]["serverlist.bin"] == c.hashes["serverlist.bin"]
    assert resumo["originais_inicio"]["ok"] is True
    assert resumo["originais_fim"]["ok"] is False
    assert resumo["originais_fim"]["wyd_original"] is False
    assert resumo["originais_fim"]["serverlist_original"] is True
    assert resumo["originais_fim"]["sn_original"] is True


def test_sombra_max_pngs_zero_nao_salva_png(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path, com_bin=False)
    processos = ProcessosFalsos()
    processos.por_nome["WYD"] = [7]
    janela = JanelaFalsa()
    janela.principais = {7: 70}
    r = _executar(c, processos=processos, janela=janela, timeout_s=0.02, max_pngs=0)
    assert r.ciclos == 2
    assert r.eventos == 2
    assert r.pngs == 0
    eventos = _eventos(r)
    assert all("png" not in evento for evento in eventos)
    assert list(r.saida.glob("*.png")) == []


def test_sombra_valida_parametros(tmp_path: Path) -> None:
    c = cenario_captura(tmp_path, com_bin=False)
    with pytest.raises(ValueError, match="intervalo_s deve ser positivo"):
        _executar(c, intervalo_s=0)
    with pytest.raises(ValueError, match="max_pngs nao pode ser negativo"):
        _executar(c, max_pngs=-1)
    with pytest.raises(ValueError, match="timeout_s deve ser positivo"):
        _executar(c, timeout_s=0)
