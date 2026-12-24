"""Runner da suite de login e simulacao do retry de credenciais."""

from __future__ import annotations

import json
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path

from wyd_automacao.aplicacao.login import (
    enviar_credenciais,
    executar_troca_e_restauracao,
)
from wyd_automacao.dominio.casos_login import casos_do_conjunto
from wyd_automacao.dominio.log import EventoCaptura, ler_eventos_jsonl
from wyd_automacao.dominio.login import (
    MetricasRetry,
    ResultadoCenarioRetry,
    normalizar_conjunto,
    validar_troca_pin,
)
from wyd_automacao.dominio.relatorio import (
    relatorio_markdown,
    resultados_json,
)
from wyd_automacao.dominio.resultado import (
    ResultadoTeste,
    ResumoResultados,
)
from wyd_automacao.portas.arquivo import Arquivos
from wyd_automacao.portas.login import CenarioRetry, ExecutorCasos, InterfaceLogin
from wyd_automacao.portas.relogio import Relogio


@dataclass(frozen=True, slots=True)
class ResultadoSuiteLogin:
    """Resultado completo do runner, com caminhos de relatorio e evidencias."""

    conjunto: str
    troca_pin: bool
    resultados: tuple[ResultadoTeste, ...]
    resumo: ResumoResultados
    relatorio: Path
    resultados_json: Path
    evidencias: Path


@dataclass(frozen=True, slots=True)
class ResultadoSimulacaoRetry:
    """Resultado dos cenarios atraso/controle do retry de login."""

    cenarios: tuple[ResultadoCenarioRetry, ...]
    relatorio: Path
    resultado_json: Path
    evidencias: Path

    @property
    def ok(self) -> bool:
        return all(cenario.ok for cenario in self.cenarios)


def _execucao_legivel(agora_utc: str) -> str:
    instante = datetime.fromisoformat(agora_utc.replace("Z", "+00:00"))
    return instante.strftime("%Y-%m-%d %H:%M:%S")


def executar_suite_login(
    *,
    interface: InterfaceLogin,
    executor: ExecutorCasos,
    arquivos: Arquivos,
    relogio: Relogio,
    conjunto: str,
    troca_pin: bool,
    saida_dir: Path,
    titulo: str,
) -> ResultadoSuiteLogin:
    """Executa o conjunto selecionado e grava `relatorio.md`/`resultados.json`."""
    conjunto_norm = normalizar_conjunto(conjunto)
    validar_troca_pin(conjunto_norm, troca_pin)
    resultados: list[ResultadoTeste] = []
    for caso in casos_do_conjunto(conjunto_norm, troca_pin=troca_pin):
        if caso.troca_pin:
            if caso.id == "PIN-09":
                resultados.extend(executar_troca_e_restauracao(interface, relogio))
            continue
        try:
            observacao = executor.executar(caso)
        except Exception as exc:
            id_erro = caso.id if caso.id.endswith("TEC") else f"{caso.id}-ERRO"
            resultados.append(ResultadoTeste.falha(id_erro, caso.nome, str(exc)))
            continue
        resultados.append(
            ResultadoTeste(
                caso.id,
                caso.nome,
                caso.esperado,
                observacao.observado,
                observacao.status,
                observacao.evidencia,
            )
        )
    resumo = ResumoResultados.de_resultados(resultados)
    markdown = relatorio_markdown(
        titulo=titulo,
        execucao=_execucao_legivel(relogio.agora_utc()),
        conjunto=conjunto_norm,
        resultados=resultados,
    )
    relatorio = saida_dir / "relatorio.md"
    resultados_path = saida_dir / "resultados.json"
    arquivos.escrever_atomico(relatorio, markdown)
    arquivos.escrever_atomico(resultados_path, resultados_json(resultados))
    return ResultadoSuiteLogin(
        conjunto=conjunto_norm,
        troca_pin=troca_pin,
        resultados=tuple(resultados),
        resumo=resumo,
        relatorio=relatorio,
        resultados_json=resultados_path,
        evidencias=saida_dir,
    )


def _indices_eventos(eventos: tuple[EventoCaptura, ...]) -> tuple[int, int, int]:
    indice_cred = -1
    indice_retry = -1
    indice_proxy = -1
    for indice, evento in enumerate(eventos):
        if indice_cred < 0 and evento.evento == "marked" and evento.nome == "credencial-enviada":
            indice_cred = indice
        if (
            indice_retry < 0
            and evento.evento == "marked"
            and evento.nome == "login-clique-repetido"
        ):
            indice_retry = indice
        if indice_proxy < 0 and evento.evento == "status" and evento.estado == "proxying":
            indice_proxy = indice
    return indice_cred, indice_retry, indice_proxy


_EVENTO_READY = '{"event":"ready","mode":"simulado"}'


def _resultado_cenario(nome: str, atraso_ms: int, metricas: MetricasRetry) -> ResultadoCenarioRetry:
    linhas_eventos = (_EVENTO_READY, *metricas.eventos)
    eventos = ler_eventos_jsonl("\n".join(linhas_eventos))
    indice_cred, indice_retry, indice_proxy = _indices_eventos(eventos)
    marcas = tuple(nome_marca for nome_marca, _ in metricas.marcas)
    marcas_ms = tuple(ms for _, ms in metricas.marcas)
    cliques = metricas.cliques
    clique_x = cliques[0][0] if len(cliques) == 1 else -1
    clique_y = cliques[0][1] if len(cliques) == 1 else -1
    envios = len(metricas.envios_ms)
    tem_cred = indice_cred >= 0
    tem_retry = indice_retry >= 0
    tem_proxying = indice_proxy >= 0
    if nome == "atraso":
        ok = (
            marcas == ("credencial-enviada", "login-clique-repetido")
            and tem_cred
            and tem_retry
            and tem_proxying
            and indice_cred < indice_retry < indice_proxy
            and envios == 1
            and len(cliques) == 1
            and clique_x == 357
            and clique_y == 330
        )
    else:
        ok = (
            marcas == ("credencial-enviada",)
            and tem_cred
            and (not tem_retry)
            and tem_proxying
            and indice_cred < indice_proxy
            and envios == 1
            and len(cliques) == 0
        )
    return ResultadoCenarioRetry(
        nome=nome,
        atraso_ms=atraso_ms,
        total_ms=metricas.total_ms,
        ok=ok,
        marcas=marcas,
        marcas_ms=marcas_ms,
        envios=envios,
        envios_ms=metricas.envios_ms,
        cliques=len(cliques),
        cliques_ms=tuple(ms for _, _, ms in cliques),
        clique_x=clique_x,
        clique_y=clique_y,
        focos=metricas.focos,
        tem_cred=tem_cred,
        tem_retry=tem_retry,
        tem_proxying=tem_proxying,
        indice_cred=indice_cred,
        indice_retry=indice_retry,
        indice_proxy=indice_proxy,
        eventos=linhas_eventos,
    )


def _cenario_para_json(cenario: ResultadoCenarioRetry) -> dict[str, object]:
    return {
        "Cenario": cenario.nome,
        "AtrasoMs": cenario.atraso_ms,
        "TotalMs": cenario.total_ms,
        "Marcas": list(cenario.marcas),
        "MarcasMs": list(cenario.marcas_ms),
        "Envios": cenario.envios,
        "EnviosMs": list(cenario.envios_ms),
        "Cliques": cenario.cliques,
        "CliquesMs": list(cenario.cliques_ms),
        "CliqueX": cenario.clique_x,
        "CliqueY": cenario.clique_y,
        "Focos": cenario.focos,
        "TemCred": cenario.tem_cred,
        "TemRetry": cenario.tem_retry,
        "TemProxying": cenario.tem_proxying,
        "IndiceCred": cenario.indice_cred,
        "IndiceRetry": cenario.indice_retry,
        "IndiceProxy": cenario.indice_proxy,
        "Eventos": list(cenario.eventos),
    }


def executar_simulacao_retry(
    *,
    interface: InterfaceLogin,
    relogio: Relogio,
    cenario: CenarioRetry,
    arquivos: Arquivos,
    atraso_ms: int,
    atraso_controle_ms: int,
    evidencias_dir: Path,
) -> ResultadoSimulacaoRetry:
    """Executa os cenarios atraso/controle com o mesmo retry de `enviar_credenciais`."""
    if atraso_ms < 0 or atraso_controle_ms < 0:
        raise ValueError("atraso nao pode ser negativo")
    resultados: list[ResultadoCenarioRetry] = []
    for nome, atraso in (("atraso", atraso_ms), ("controle", atraso_controle_ms)):
        cenario.preparar(atraso_ms=atraso, evidencia_dir=str(evidencias_dir / nome))
        enviar_credenciais(
            interface,
            relogio,
            usuario="usuario-simulado",
            senha="senha-simulada",
        )
        resultados.append(_resultado_cenario(nome, atraso, cenario.metricas()))
    linhas = [
        "# Checagem focada de retry de login (simulacao de demora)",
        "",
        "Funcao real: enviar_credenciais (porte de Enviar-Credenciais de login/testes-login.ps1).",
        "UI/OCR, marcas e eventos: dubles com relogio virtual; nenhum cliente/ECAP real.",
        "",
        *(item.linha_relatorio() for item in resultados),
    ]
    relatorio = evidencias_dir / "relatorio.md"
    resultado_json = evidencias_dir / "resultado.json"
    arquivos.escrever_atomico(relatorio, "\n".join(linhas) + "\n")
    arquivos.escrever_atomico(
        resultado_json,
        json.dumps(
            [_cenario_para_json(item) for item in resultados],
            ensure_ascii=True,
            indent=2,
        )
        + "\n",
    )
    return ResultadoSimulacaoRetry(
        cenarios=tuple(resultados),
        relatorio=relatorio,
        resultado_json=resultado_json,
        evidencias=evidencias_dir,
    )
