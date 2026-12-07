#!/usr/bin/env python3
r"""Gate de skills: a página de issue é dona do valor e o roadmap só cita o bloco §Skills.

Medida (fonte: os arquivos de `planejamento-0.1.0/<sistema>/docs/roadmap/`, lidos como texto):

1. **roadmap não declara skill por nome** — nenhuma linha de roadmap pode ter a célula
   `Skill principal` / `Skills complementares` (ou o cabeçalho com essas colunas). O roadmap cita o
   link para `§Skills` da página; o nome da skill vive só lá.
2. **citação resolve** — cada `[<ID>](ID.md) §Skills` aponta para arquivo existente na mesma pasta,
   o arquivo tem `## Skills`, o ID do título do alvo é o mesmo do link e, se a citação trouxer um
   segundo identificador em `código` (o valor), esse valor existe no bloco da página.
3. **página de issue segue o padrão único** — todo `WYD*.md` da pasta de roadmap tem o cabeçalho de
   cinco campos, `**Estado:**`, o campo `**Gate de verificação:**`, uma fase ou fatia, as sete seções
   do template, `## Skills` com skills da lista fechada e, depois dele, a linha `**Dono do valor:**`.
   A explicação das skills não pode ser repetida na página; ela vive no template.
4. **lista fechada é uma só** — a §3 de `template-de-issue.md` é a dona da lista; o campo
   `skill_principal` de cada formulário de `.github/ISSUE_TEMPLATE/` tem de oferecer exatamente os
   mesmos nomes, nas duas direções. Skill válida no formulário e ausente do template reprova, e
   vice-versa, para que o formulário não ofereça o que a página não pode declarar.
5. **arquivo de IA cita o fato normativo, não o publica** — AGENTS.md e as skills não repetem o
   comando do gate, a lista/contagem de sistemas, contagem de ADR, de migration/tabela/seed, o
   limiar de cobertura nem o formato do cabeçalho: cada um tem dono em documento de planejamento e
   a linha que o republicar com valor reprova aqui.
6. **roadmap não repete o detalhe da fatia** — fase, requisitos, dependência, entregável, DoD e
   fora de escopo são da página da issue; nenhuma linha de `roadmap.md` ou `fases.md` pode ter a
   célula `Fase`, `Requisitos`, `Depende de`, `Entrega`, `DoD` ou `Fora` com valor ao lado. O
   `roadmap.md` cita a página de cada fatia na tabela de ordem, com `§Skills`, e toda página
   `WYD*-F<numero>.md` da pasta aparece nessa citação. `index.md` é catálogo: não repete fila, fase,
   prioridade, bloqueio nem estado — aponta o campo da página.
7. **caminho citado existe** — todo caminho de arquivo citado em crase num `SKILL.md` e ancorado numa
   pasta de topo do repositório (`.agents/`, `planejamento-0.1.0/`, `crates/`, `wyd-docs/`…) tem de
   existir no disco; skill que aponta para arquivo movido mente para o agente. Ficam fora da medida:
   caminho com placeholder (`<crate>`, `NNNN_slug`, `*`, `...`), pasta (termina em `/`, que o
   planejamento prevê antes de existir) e token relativo à pasta do sistema (`docs/convencoes.md`),
   que não tem raiz única no repositório.
8. **recurso interno tem carregador** — a tabela `Skill | Carregador nomeado` da §2.1 de
   `verificacao-de-skills-e-integracoes.md` é a classificação da decisão `Q-SKILL-1`: toda skill de
   disco fora da lista fechada é recurso interno, tem de existir em `.agents/skills/` e tem de citar
   quem a carrega. As três direções reprovam: nome classificado que não existe no disco; nome de
   disco fora da lista fechada e ausente da tabela; linha sem carregador ou com carregador que não é
   skill (nem em disco, nem na lista fechada); e o **carregador tem de citar** a skill que carrega,
   por nome ou apontando o roteador `.agents/skills/README.md`. Carregador que não nomeia a skill é
   promessa, não caminho: a tabela afirmaria uma carga que o texto do `SKILL.md` não faz.
   Página ausente também reprova: sem ela a classificação fica sem dono e a tabela não tem como ser
   conferida. Pasta `.agents/skills/` ausente **não** desliga a regra — o disco é tomado como vazio e
   cada nome da tabela reprova por inexistente.
9. **skill em disco está no roteador** — `.agents/skills/README.md` é o catálogo que o agente lê
   antes de escolher skill. Toda skill em disco tem linha nele, toda linha aponta o `SKILL.md` da
   skill que nomeia e nenhum link é órfão. Skill em disco sem linha não chega a agente nenhum, e
   linha quebrada ou que leva a outra skill manda o agente para o lugar errado — as três reprovam.
   Roteador ausente também reprova: sem catálogo, a exigência de entrar nele não tem como ser
   conferida.
10. **nome solto resolve ou reprova** — citação em crase de um segmento só, com extensão de arquivo
   do repositório (`plano-migrations.md`), também é caminho, mesmo sem barra: o nome é resolvido no
   índice da árvore e **reprova quando nenhum arquivo com aquele nome existe** — é assim que página
   renomeada vira erro em vez de ponteiro morto na prosa. Vale para **AGENTS.md e as páginas de
   `.agents/skills/`**, não só para `SKILL.md`: é o mesmo agente lendo o mesmo tipo de instrução.
   Duas ausências legítimas: nome homônimo (mais de um arquivo com o mesmo nome, como `lacunas.md` ou
   `SKILL.md`) não tem alvo único sem contexto e fica fora da medida, contado no resumo; e nome cujo
   item de lista, linha de tabela ou parágrafo **declara a ausência** (`não existe`, `planejado`,
   `removido`) é aviso, não ponteiro — contado à parte. Placeholder (`NNNN`, `*`), nome sem extensão,
   payload e trava de runtime (`.bin`, `.lock`) também ficam fora: não são arquivo do repositório.

O que estiver fora de `docs/roadmap/` não é medido: `lacunas.md`, `proposta-*` e as páginas de
sistema continuam livres para narrar a decisão. Não há número de planejamento aqui — só a regra de
propriedade do bloco de skills.

Falha (exit 1) listando `arquivo:linha: motivo`; exit 2 quando a pasta de planejamento não existe.

Uso:
    uv run --project wyd-ops wyd-ops gate check skills --root .
"""

from __future__ import annotations

import json
import re
from pathlib import Path

from ..documentacao import PLANEJAMENTO
from ..model import CheckResult
from ..workspace import Workspace

PASTA_ROADMAP = "docs/roadmap"

_WS: Workspace | None = None


def _ws() -> Workspace:
    if _WS is None:
        raise RuntimeError("skills: Workspace não inicializado")
    return _WS


# Célula de skill declarada por nome no roadmap: é exatamente o que a regra proíbe.
CELULA_SKILL = re.compile(r"^\s*\|\s*Skills? (?:principal|complementares)\s*\|", re.IGNORECASE)
# Cabeçalho de tabela com a coluna de skill por nome.
COLUNA_SKILL = re.compile(r"\|\s*Skills? (?:principal|complementares)\s*\|", re.IGNORECASE)
# Célula que repete o detalhe da fatia: o dono é a página da issue.
CELULA_DETALHE = re.compile(
    r"^\s*\|\s*(Fase|Requisitos|Depende de|Entrega|DoD|Fora)\s*\|\s*[^|]+\|\s*$",
    re.IGNORECASE,
)
# Link para outra página da mesma pasta.
LINK = re.compile(r"\]\(([^)\s#]+\.md)\)")
PAGINA_FATIA = re.compile(r"^WYD.*-F\d+\.md$")
# Arquivos que são o roteiro do sistema; `index.md` é catálogo e não entra na regra de detalhe.
ROTEIROS = {"roadmap.md", "fases.md"}
# Arquivos de IA: instrução de operação do agente, não cópia do fato normativo.
ARQUIVOS_DE_IA = ["AGENTS.md"]
PASTA_SKILLS = ".agents/skills"
# O PR registra skill/MCP/integração usados; o template é o dono dessa seção (§7 Etapa 2.1).
TEMPLATE_PR = ".github/pull_request_template.md"
SECAO_PR = "## Skills carregadas"
CAMPOS_PR = (
    "Skill obrigatória da issue",
    "Complementares usadas",
    "MCP usado",
    "Memória lida/gravada",
    "Integrações usadas",
    "Como foi verificado",
)
# A classificação da decisão B (`Q-SKILL-1`) mora na §2.1; o gate confere a tabela contra o disco.
VERIFICACAO = "planejamento-0.1.0/wyd-ops/docs/planos/verificacao-de-skills-e-integracoes.md"
SECAO_COBERTURA = "### 2.1"
COLUNA_CARREGADOR = re.compile(r"^\|\s*Skill\s*\|\s*Carregador nomeado\s*\|$", re.IGNORECASE)
LINHA_DE_TABELA = re.compile(r"^\s*\|")
# Carregador que aponta o catálogo em vez de nomear cada skill que carrega.
CITA_ROTEADOR = re.compile(r"\.agents/skills/README\.md|\broteador\b", re.IGNORECASE)
# Linha do roteador: `nome` como texto do link e o SKILL.md como destino.
LINK_ROTEADOR = re.compile(r"\[`([^`]+)`\]\(([^)]+SKILL\.md)\)")
# A lista fechada tem um dono: a §3 do template. Os formulários a oferecem e o gate confere a igualdade.
TEMPLATE = "planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md"
PASTA_FORMULARIOS = ".github/ISSUE_TEMPLATE"
SECAO_LISTA = "## 3. Skills"
FIM_LISTA = "## 4."
LINHA_LISTA = re.compile(r"^\|\s*`([^`]+)`\s*\|", re.M)
CAMPO_SKILL = "id: skill_principal"
# Campos que fazem o formulário ser entrada acionável, não texto solto: skill obrigatória,
# MCP/serviços tocados, integrações e evidência de verificação.
CAMPOS_ACIONAVEIS = ("skill_principal", "mcp", "integracoes", "evidencia")
OPCAO = re.compile(r"^\s*-\s+(\S+)\s*$", re.M)
# Fato com dono: (padrão que republica o valor, dono, motivo curto).
FATOS_COM_DONO = [
    (
        re.compile(r"docker compose --profile gate run --rm gate"),
        "wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md \u00a76",
        "comando do gate",
    ),
    (
        re.compile(r"\b1[13-5]\s+ADRs?\b|\bdois\s+ADRs?\b"),
        "wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md \u00a72",
        "contagem de ADRs",
    ),
    (
        re.compile(r"\b13\s+sistemas\b"),
        "planejamento-0.1.0/wyd-0.1.0.md \u00a71",
        "lista/contagem de sistemas",
    ),
    (
        re.compile(r"\b\d+\s+(?:migrations?|tabelas?|seeds?)\b"),
        "planejamento-0.1.0/wyd-db/plano-migrations.md \u00a73",
        "contagem de migration/tabela/seed",
    ),
    (
        re.compile(r"\b85\s*%"),
        "planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md \u00a76",
        "limiar de cobertura",
    ),
    (
        re.compile(r"cabe\u00E7alho de (?:cinco|5) linhas|cinco linhas do cabe\u00E7alho"),
        "wyd-docs/docs/sistemas/wyd-db/convencoes.md \u00a7Cabe\u00e7alho de p\u00e1gina",
        "formato do cabe\u00e7alho",
    ),
]
# Caminho de arquivo citado em crase dentro de um SKILL.md.
CITACAO_CAMINHO = re.compile(r"`([^`\n]+)`")
# Só o que tem cara de caminho: duas ou mais partes separadas por barra.
CARA_DE_CAMINHO = re.compile(r"^[\w.\-]+(?:/[\w.\-]+)+/?$")
# Placeholder do plano não é caminho real e não entra na conferência.
PLACEHOLDER = re.compile(r"[<>*{}]|\.\.\.|N{3,}")
# Nome solto: um segmento só, com extensão de arquivo que o repositório usa — documento, código,
# config ou script. Payload e trava de runtime (`.bin`, `.lock`) ficam fora: não são arquivo do
# repositório, e nome sem extensão (`Makefile`) é ambíguo demais para resolver.
NOME_SOLTO = re.compile(
    r"^[\w][\w.-]*\.(?:md|ya?ml|toml|rs|py|sql|json|sh|js|ts|tsx|html|css)$", re.IGNORECASE
)
# Marca de ausência declarada: o aviso de que o arquivo citado não existe, é planejado ou foi
# removido. Sem ela, nome solto que não resolve é ponteiro morto — com ela, é aviso legítimo.
SEM_ARQUIVO = re.compile(
    r"não existe|não existem|não está versionad|não versionad|sem arquivo|planejad|removid|apagad|"
    r"não se configura",
    re.IGNORECASE,
)
# Início de item de lista, cabeçalho ou linha de tabela: o limite do trecho que uma citação governa.
MARCA_ITEM = re.compile(r"\n(?=[-*#]|\d+\.\s|\|)")
# Citação: [texto](alvo.md) §Skills
CITACAO = re.compile(r"\[([^\]]*)\]\(([^)\s#]+\.md)\)\s*((?:`[^`]+`\s*)*)§Skills")
CODIGO = re.compile(r"`([^`]+)`")
TITULO = re.compile(r"^#\s+([^\s—]+)\s+—")
SECAO_SKILLS = "## Skills"
PRINCIPAL = re.compile(r"\|\s*`skill_principal`\s*\|\s*`([^`]+)`\s*\|")
COMPLEMENTARES = re.compile(r"\|\s*`skills_complementares`\s*\|\s*(.+?)\s*\|")
DONO = "**Dono do valor:**"
GATE = "**Gate de verificação:**"
CABECALHO = (
    r"^> Pergunta:",
    r"^> Público:",
    r"^> Dono:",
    r"^> Base:",
    r"^> Revisado em:",
)
SECOES = (
    "## Contexto",
    "## Entregável",
    "## DoD",
    "## Fora de escopo",
    "## Depende de",
    SECAO_SKILLS,
    "## Evidência ao fechar",
)
EXPLICACAO_REPETIDA = "A skill principal é a que o agente carrega"
# Referência de skill: token em crase com prefixo de verbo de skill. O prefixo é o que separa
# `revisar-codigo` de jargão técnico (`gate-fast`, `continue-on-error`) sem precisar de lista
# manual: renomear uma skill mantém o prefixo e passa a não resolver.
FAMILIAS_SKILL = (
    "executar-",
    "entregar-",
    "avaliar-",
    "planejar-",
    "projetar-",
    "escrever-",
    "revisar-",
    "auditar-",
    "manter-",
    "implementar-",
    "provar-",
    "publicar-",
    "operar-",
    "provisionar-",
    "levantar-",
    "decodificar-",
    "medir-",
    "atualizar-",
    "usar-",
    "pensar-",
)
CRASE_SKILL = re.compile(r"`([a-z][a-z0-9-]+)`")
# Artefato único dos nomes aposentados: `nome -> atual` + evidência versionada. Não há isenção
# textual: o checador só aceita o nome se ele estiver aqui e `atual` existir em disco agora.
ARTEFATO_APOSENTADAS = ".agents/skills/aposentadas.md"
# Extensões que carregam instrução, índice, comando ou configuração de skill.
SUFIXOS_REFERENCIA = {".md", ".yml", ".yaml", ".toml", ".json"}
PASTAS_REFERENCIA_FORA = {
    ".git",
    "deprecated",
    "node_modules",
    ".venv",
    "dist",
    "build",
    ".build",
    "site",
    "__pycache__",
}
# Superfícies onde uma referência de skill é instrução: o agente, o catálogo, a issue e a norma.
# Varrer o disco inteiro entra em `.git` e em cache; estas raízes são o que o agente lê.
RAIZES_REFERENCIA = (
    "AGENTS.md",
    "README.md",
    "Makefile",
    ".agents",
    ".github",
    "planejamento-0.1.0",
    "wyd-docs",
)
PLACEHOLDER_SKILL = re.compile(r"[<>*{}]|\.\.\.|\*$")


def _linha(texto: str, posicao: int) -> int:
    return texto.count("\n", 0, posicao) + 1


def lista_fechada(ws: Workspace, problemas: list[str]) -> set[str]:
    """Mede a lista da §3 do template e confere a igualdade com cada formulário."""
    caminho = ws.root / TEMPLATE
    if not ws.exists(caminho) or not caminho.is_file():
        problemas.append(
            f"{TEMPLATE}:1: dono da lista fechada não existe; sem ele não há skill válida "
            "para página de issue nem para formulário"
        )
        return set()
    texto = ws.read(caminho)
    if SECAO_LISTA not in texto:
        problemas.append(f"{TEMPLATE}:1: template sem a seção `{SECAO_LISTA}` da lista fechada")
        return set()
    nomes = set(LINHA_LISTA.findall(texto.split(SECAO_LISTA, 1)[1].split(FIM_LISTA, 1)[0]))
    if not nomes:
        problemas.append(f"{TEMPLATE}:1: `{SECAO_LISTA}` não lista nenhuma skill")

    pasta = ws.root / PASTA_FORMULARIOS
    formularios = [a for a in ws.files(pasta, "*.yml") if a.name != "config.yml"] if ws.is_dir(pasta) else []
    if not formularios:
        problemas.append(f"{PASTA_FORMULARIOS}:1: nenhum formulário para conferir a lista fechada da §3")
    for formulario in formularios:
        nome = ws.relative(formulario)
        conteudo = ws.read(formulario)
        for campo in CAMPOS_ACIONAVEIS:
            if f"id: {campo}" not in conteudo:
                problemas.append(
                    f"{nome}:1: formulário sem o campo `{campo}`; o padrão da §4 de {TEMPLATE} "
                    "exige skill, MCP, integrações e evidência"
                )
        if not re.search(r"^labels:\s*\[.+\]\s*$", conteudo, re.M):
            problemas.append(
                f"{nome}:1: formulário sem `labels:` não vazio; a issue nasce sem tipo nem estado"
            )
        if not re.search(r"^title:\s*\S", conteudo, re.M):
            problemas.append(f"{nome}:1: formulário sem `title:`; o padrão de nome se perde")
        if CAMPO_SKILL not in conteudo:
            problemas.append(f"{nome}:1: formulário sem o campo `skill_principal`")
            continue
        bloco = conteudo.split(CAMPO_SKILL, 1)[1].split("validations:", 1)[0]
        oferecidas = set(OPCAO.findall(bloco))
        faltando = sorted(nomes - oferecidas)
        sobrando = sorted(oferecidas - nomes)
        if faltando:
            problemas.append(
                f"{nome}:1: `skill_principal` não oferece {', '.join(f'`{s}`' for s in faltando)}; "
                f"a lista fechada é a da §3 de {TEMPLATE}"
            )
        if sobrando:
            problemas.append(
                f"{nome}:1: `skill_principal` oferece {', '.join(f'`{s}`' for s in sobrando)} "
                f"fora da lista fechada da §3 de {TEMPLATE}"
            )
    return nomes


def _checar_roadmap(caminho: Path, nome: str, problemas: list[str], detalhe: bool = True) -> int:
    texto = _ws().read(caminho)
    linhas = texto.splitlines()
    citacoes = 0
    for numero, linha in enumerate(linhas, start=1):
        repetido = CELULA_DETALHE.match(linha) if detalhe else None
        if repetido:
            problemas.append(
                f"{nome}:{numero}: roadmap repete `{repetido.group(1)}` da fatia; "
                "a página da issue é dona do valor e o roadmap cita o link"
            )
        if CELULA_SKILL.match(linha) or (COLUNA_SKILL.search(linha) and not CITACAO.search(linha)):
            problemas.append(
                f"{nome}:{numero}: roadmap declara a skill por nome; cite o link para §Skills da página"
            )
        for achado in CITACAO.finditer(linha):
            citacoes += 1
            etiqueta, alvo = achado.group(1), achado.group(2)
            destino = (caminho.parent / alvo).resolve()
            if not _ws().exists(destino) or not destino.is_file():
                problemas.append(f"{nome}:{numero}: citação para página inexistente {alvo}")
                continue
            pagina = _ws().read(destino)
            if SECAO_SKILLS not in pagina:
                problemas.append(f"{nome}:{numero}: {alvo} não tem bloco {SECAO_SKILLS}")
                continue
            tokens = CODIGO.findall(etiqueta)
            if not tokens:
                problemas.append(f"{nome}:{numero}: citação sem o ID da página em `código`")
                continue
            titulo = TITULO.search(pagina)
            if not titulo:
                problemas.append(f"{nome}:{numero}: {alvo} não tem título `# ID — nome`")
                continue
            if tokens[0] != titulo.group(1):
                problemas.append(
                    f"{nome}:{numero}: citação de `{tokens[0]}` aponta para {alvo}, "
                    f"cujo título é `{titulo.group(1)}`"
                )
            bloco = pagina.split(SECAO_SKILLS, 1)[1]
            aceitos: set[str] = set()
            principal = PRINCIPAL.search(bloco)
            if principal:
                aceitos.add(principal.group(1))
            complementares = COMPLEMENTARES.search(bloco)
            if complementares:
                aceitos.update(CODIGO.findall(complementares.group(1)))
            for valor in tokens[1:] + CODIGO.findall(achado.group(3)):
                if valor not in aceitos:
                    problemas.append(
                        f"{nome}:{numero}: valor `{valor}` não é a skill do bloco {SECAO_SKILLS} de {alvo}"
                    )
    return citacoes


def _checar_paginas(caminho: Path, nome: str, problemas: list[str], nomes: set[str]) -> int:
    texto = _ws().read(caminho)
    for padrao in CABECALHO:
        if not re.search(padrao, texto, re.M):
            problemas.append(f"{nome}:1: página de issue sem o campo de cabeçalho `{padrao[2:-1]}`")
    if "**Estado:**" not in texto:
        problemas.append(f"{nome}:1: página de issue sem `**Estado:**`")
    if GATE not in texto:
        problemas.append(f"{nome}:1: página de issue sem `{GATE}`")
    if "**Fase:**" not in texto and "**Fatia:**" not in texto:
        problemas.append(f"{nome}:1: página de issue sem `**Fase:**` ou `**Fatia:**`")
    for secao in SECOES:
        if secao not in texto:
            problemas.append(f"{nome}:1: página de issue sem a seção `{secao}`")
    if SECAO_SKILLS not in texto:
        return 0
    if DONO not in texto:
        linha = _linha(texto, texto.index(SECAO_SKILLS))
        problemas.append(f"{nome}:{linha}: página de issue sem a linha {DONO} do bloco de skills")
    if EXPLICACAO_REPETIDA in texto:
        linha = _linha(texto, texto.index(EXPLICACAO_REPETIDA))
        problemas.append(
            f"{nome}:{linha}: página de issue repete a explicação das skills; "
            "o padrão e a lista fechada são do template-de-issue §3"
        )
    principal = PRINCIPAL.search(texto)
    if not principal:
        problemas.append(f"{nome}:1: página de issue sem `skill_principal`")
    elif nomes and principal.group(1) not in nomes:
        problemas.append(
            f"{nome}:{_linha(texto, principal.start())}: skill principal "
            f"`{principal.group(1)}` fora da lista fechada"
        )
    complementares = COMPLEMENTARES.search(texto)
    if complementares:
        for valor in CODIGO.findall(complementares.group(1)):
            if nomes and valor not in nomes:
                problemas.append(
                    f"{nome}:{_linha(texto, complementares.start())}: skill complementar "
                    f"`{valor}` fora da lista fechada"
                )
    return 1


def _arquivos_de_ia(raiz: Path) -> list[Path]:
    """AGENTS.md e as páginas de `.agents/skills/` — o que o agente lê antes de agir."""
    arquivos: list[Path] = []
    for nome in ARQUIVOS_DE_IA:
        caminho = raiz / nome
        if _ws().exists(caminho) and caminho.is_file():
            arquivos.append(caminho)
    pasta = raiz / PASTA_SKILLS
    if _ws().is_dir(pasta):
        arquivos.extend(_ws().files(pasta, "*.md"))
    return arquivos


def _item(texto: str, posicao: int) -> str:
    """Trecho que a citação governa: o item de lista, a linha de tabela ou o parágrafo."""
    bloco = texto.rfind("\n\n", 0, posicao) + 2
    marcas = list(MARCA_ITEM.finditer(texto, bloco, posicao))
    inicio = marcas[-1].start() + 1 if marcas else bloco
    resto = texto[posicao:]
    fim = re.search(r"\n\n|\n(?=[-\d*#|])", resto)
    return texto[inicio : posicao + (fim.start() if fim else len(resto))]


def _checar_arquivos_de_ia(raiz: Path, problemas: list[str]) -> int:
    arquivos = _arquivos_de_ia(raiz)
    for arquivo in arquivos:
        texto = _ws().read(arquivo)
        rel = arquivo.relative_to(raiz).as_posix()
        for padrao, dono, motivo in FATOS_COM_DONO:
            for achado in padrao.finditer(texto):
                problemas.append(
                    f"{rel}:{_linha(texto, achado.start())}: arquivo de IA publica {motivo} "
                    f'("{achado.group(0)}") com valor; o dono é {dono} e aqui se cita, não se repete'
                )
    return len(arquivos)


def recursos_internos(ws: Workspace, problemas: list[str], declaraveis: set[str]) -> int:
    """Confere a tabela dos carregadores da §2.1 contra o disco (decisão `Q-SKILL-1`).

    Quatro direções, na ordem em que a classificação pode mentir: nome interno que não existe no
    disco; nome de disco fora da lista fechada e fora da tabela; linha sem carregador nomeado ou
    com carregador que não é skill; carregador de disco que não cita a skill que carrega, por nome
    ou pelo roteador. O carregador pode ser de disco ou da lista fechada (cloud), e o de cloud não
    tem texto para conferir.
    """
    raiz = ws.root
    pasta = raiz / PASTA_SKILLS
    pagina = raiz / VERIFICACAO
    if not ws.exists(pagina) or not pagina.is_file():
        problemas.append(
            f"{VERIFICACAO}:1: página dona da classificação do recurso interno não existe; sem ela a "
            "tabela dos carregadores não tem como ser conferida e a decisão `Q-SKILL-1` fica solta"
        )
        return 0
    texto = ws.read(pagina)
    inicio = texto.find(SECAO_COBERTURA)
    if inicio < 0:
        problemas.append(
            f"{VERIFICACAO}:1: sem a seção `{SECAO_COBERTURA}` que classifica o recurso interno; "
            "a decisão `Q-SKILL-1` fica sem tabela para conferir"
        )
        return 0
    corpo = texto[inicio:]
    fim = re.search(r"^## ", corpo, re.M)
    if fim:
        corpo = corpo[: fim.start()]
    linhas = corpo.splitlines()
    cabecalho = next((i for i, linha in enumerate(linhas) if COLUNA_CARREGADOR.match(linha.strip())), None)
    if cabecalho is None:
        problemas.append(
            f"{VERIFICACAO}:{texto[:inicio].count(chr(10)) + 1}: `{SECAO_COBERTURA}` sem a tabela "
            "`Skill | Carregador nomeado`; sem ela nenhuma skill de sistema tem carregador medido"
        )
        return 0

    # Pasta ausente não é passe livre: o disco vira conjunto vazio e cada nome da tabela reprova
    # por inexistente. É o fallback — a falta da pasta aparece como reprovação com nome, não em
    # silêncio, e um repositório sem skill de projeto (tabela vazia) continua válido.
    disco = (
        {arquivo.parent.name: arquivo for arquivo in ws.files(pasta, "SKILL.md")} if ws.is_dir(pasta) else {}
    )
    classificados: dict[str, int] = {}
    carregadores: dict[str, int] = {}
    pares: list[tuple[str, str, int]] = []
    base = texto[:inicio].count("\n") + cabecalho + 1
    for deslocamento, linha in enumerate(linhas[cabecalho + 1 :], start=1):
        if not LINHA_DE_TABELA.match(linha):
            break
        celulas = [celula.strip() for celula in linha.strip().strip("|").split("|")]
        if not celulas or set(celulas[0]) <= set("-: "):
            continue
        numero = base + deslocamento
        nomes = CODIGO.findall(celulas[0])
        cargas = CODIGO.findall(celulas[1]) if len(celulas) > 1 else []
        if not nomes:
            problemas.append(f"{VERIFICACAO}:{numero}: linha da tabela sem nome de skill em `crase`")
            continue
        if not cargas:
            problemas.append(
                f"{VERIFICACAO}:{numero}: {', '.join(f'`{n}`' for n in nomes)} sem carregador "
                "nomeado; a decisão `Q-SKILL-1` exige carregador para todo recurso interno"
            )
        for carga in cargas:
            carregadores.setdefault(carga, numero)
        for nome in nomes:
            classificados.setdefault(nome, numero)
            for carga in cargas:
                pares.append((nome, carga, numero))

    for nome, numero in sorted(classificados.items(), key=lambda par: par[1]):
        if nome not in disco:
            problemas.append(
                f"{VERIFICACAO}:{numero}: `{nome}` está classificado como recurso interno e não "
                f"existe em {PASTA_SKILLS}/"
            )
        elif nome in declaraveis:
            problemas.append(
                f"{VERIFICACAO}:{numero}: `{nome}` é da lista fechada e está na tabela como recurso "
                "interno; declarável e interno são estados exclusivos"
            )
    for carga, numero in sorted(carregadores.items(), key=lambda par: par[1]):
        if carga not in disco and carga not in declaraveis:
            problemas.append(
                f"{VERIFICACAO}:{numero}: carregador `{carga}` não existe em {PASTA_SKILLS}/ nem na "
                "lista fechada; carregador inventado não carrega nada"
            )
    for nome, carga, numero in pares:
        arquivo = disco.get(carga)
        if arquivo is None:
            continue  # carregador de cloud não tem texto aqui; inventado já reprovou acima
        corpo = ws.read(arquivo)
        if re.search(rf"\b{re.escape(nome)}\b", corpo) or CITA_ROTEADOR.search(corpo):
            continue
        problemas.append(
            f"{VERIFICACAO}:{numero}: `{nome}` é carregada por `{carga}`, mas o `SKILL.md` de "
            f"`{carga}` não cita nem a skill nem o roteador; carregador que não nomeia a skill é "
            "promessa, não caminho"
        )
    internos = set(disco) - declaraveis
    faltando = sorted(internos - set(classificados))
    if faltando:
        problemas.append(
            f"{VERIFICACAO}:1: {', '.join(f'`{n}`' for n in faltando)} estão em {PASTA_SKILLS}/ fora "
            "da lista fechada e não aparecem na tabela dos carregadores"
        )
    return len(classificados)


def roteador(ws: Workspace, problemas: list[str]) -> int:
    """Confere o catálogo contra o disco: uma linha por skill, e cada linha apontando a sua.

    O contrato do `.agents/skills/README.md` exige a entrada no mesmo commit em que a pasta nasce.
    Sem esta conferência, a exigência era promessa: uma skill nova entrava no disco e ficava fora
    do catálogo, sem agente nenhum chegando nela.
    """
    raiz = ws.root
    pasta = raiz / PASTA_SKILLS
    arquivo = pasta / "README.md"
    if not arquivo.is_file():
        problemas.append(
            f"{PASTA_SKILLS}/README.md:1: o roteador das skills não existe; sem ele nenhuma skill de "
            "sistema tem catálogo e a exigência de entrar no roteador não tem como ser conferida"
        )
        return 0
    texto = ws.read(arquivo)
    disco = {achado.parent.name for achado in ws.files(pasta, "SKILL.md")}
    linhas: dict[str, int] = {}
    for achado in LINK_ROTEADOR.finditer(texto):
        nome, alvo = achado.group(1), achado.group(2)
        numero = _linha(texto, achado.start())
        linhas.setdefault(nome, numero)
        destino = pasta / alvo
        if not ws.exists(destino):
            problemas.append(
                f"{PASTA_SKILLS}/README.md:{numero}: `{nome}` aponta `{alvo}`, que não existe; "
                "roteador com link quebrado manda o agente para arquivo morto"
            )
        elif destino.parent.name != nome:
            problemas.append(
                f"{PASTA_SKILLS}/README.md:{numero}: `{nome}` aponta `{alvo}`, que é a skill "
                f"`{destino.parent.name}`; linha que leva a outra skill troca a tarefa do agente"
            )
    fora = sorted(disco - set(linhas))
    if fora:
        problemas.append(
            f"{PASTA_SKILLS}/README.md:1: {', '.join(f'`{nome}`' for nome in fora)} estão em "
            f"{PASTA_SKILLS}/ sem linha no roteador; skill fora do catálogo não chega a agente nenhum"
        )
    return len(linhas)


def template_de_pr(ws: Workspace, problemas: list[str]) -> int:
    """Confere que o template de PR pede o registro de skill, MCP e integração.

    A prova de carga de skill é o registro no PR; sem a seção no template, a entrega não tem
    onde declarar o que foi carregado e a revisão não sabe se a regra foi aplicada.
    """
    arquivo = ws.root / TEMPLATE_PR
    if not arquivo.is_file():
        problemas.append(
            f"{TEMPLATE_PR}:1: o template de PR não existe; sem ele a entrega não registra "
            "skill, MCP e integração usados e a regra da Etapa 2.1 fica sem caminho"
        )
        return 0
    texto = ws.read(arquivo)
    numero = _linha(texto, texto.find(SECAO_PR)) if SECAO_PR in texto else 1
    encontrados = 0
    for campo in CAMPOS_PR:
        if campo not in texto:
            problemas.append(f'{TEMPLATE_PR}:{numero}: falta o campo "{campo}" na seção "{SECAO_PR}"')
        else:
            encontrados += 1
    return encontrados


def caminhos_citados(ws: Workspace, problemas: list[str]) -> int:
    """Confere que todo caminho de arquivo citado num SKILL.md existe no disco."""
    raiz = ws.root
    pasta = raiz / PASTA_SKILLS
    if not ws.is_dir(pasta):
        return 0
    topo = {filho.name for filho in raiz.iterdir() if filho.is_dir()}
    medidos = 0
    for arquivo in ws.files(pasta, "*.md"):
        if arquivo.name != "SKILL.md":
            continue
        texto = ws.read(arquivo)
        rel = ws.relative(arquivo)
        for achado in CITACAO_CAMINHO.finditer(texto):
            citado = achado.group(1).strip()
            if not CARA_DE_CAMINHO.match(citado) or PLACEHOLDER.search(citado):
                continue
            if citado.endswith("/"):
                continue
            if citado.split("/", 1)[0] not in topo:
                continue
            medidos += 1
            if not ws.exists(raiz / citado):
                problemas.append(
                    f"{rel}:{_linha(texto, achado.start())}: cita o caminho `{citado}`, "
                    "que não existe no disco; caminho inexistente na skill é orientação podre"
                )
    return medidos


def nomes_soltos(ws: Workspace, problemas: list[str]) -> tuple[int, int, int]:
    """Confere citação por nome de arquivo, sem barra, nas páginas de IA.

    A forma existia declarada como lacuna em `OPS-06`: o extrator de caminho exige duas partes
    separadas por barra, então `arquivo.md` solto passava sem conferência. A resolução distingue o que
    a prosa produz: nome único no repositório (citação real, medida), homônimo (sem alvo único,
    contado), nome ausente que o texto declara ausente (aviso, contado) e nome ausente sem aviso
    (ponteiro morto, reprovado).
    """
    indice = ws.index_all()
    conferidos = 0
    ambiguos = 0
    ausentes = 0
    for arquivo in _arquivos_de_ia(ws.root):
        texto = ws.read(arquivo)
        rel = ws.relative(arquivo)
        for achado in CITACAO_CAMINHO.finditer(texto):
            citado = achado.group(1).strip()
            if not NOME_SOLTO.match(citado) or PLACEHOLDER.search(citado):
                continue
            caminhos = indice.get(citado, ())
            if len(caminhos) > 1:
                ambiguos += 1
                continue
            if not caminhos:
                if SEM_ARQUIVO.search(_item(texto, achado.start())):
                    ausentes += 1
                    continue
                problemas.append(
                    f"{rel}:{_linha(texto, achado.start())}: cita `{citado}` sem pasta, e nenhum "
                    "arquivo com esse nome existe no repositório; nome que não resolve é orientação "
                    "podre para o agente — se é arquivo ausente, diga isso no próprio trecho"
                )
                continue
            conferidos += 1
    return conferidos, ambiguos, ausentes


def clouds(ws: Workspace) -> set[str]:
    """Nomes cloud declarados na §2.1: existem fora do disco e não podem ser cobrados dele."""
    caminho = ws.root / VERIFICACAO
    if not ws.exists(caminho) or not caminho.is_file():
        return set()
    for linha in ws.read(caminho).splitlines():
        if "declarável, cloud" not in linha:
            continue
        celulas = [celula.strip() for celula in linha.strip().strip("|").split("|")]
        return set(CODIGO.findall(celulas[2])) if len(celulas) > 2 else set()
    return set()


def _checar_lista_fechada(nomes: set[str], disco: set[str], na_cloud: set[str], problemas: list[str]) -> None:
    """Todo nome declarável existe em disco ou é cloud declarada; lista não é inventário."""
    for nome in sorted(nomes - disco - na_cloud):
        problemas.append(
            f"{TEMPLATE}:1: a lista fechada cita `{nome}`, que não existe em {PASTA_SKILLS}/ "
            "nem na tabela de cloud da §2.1; nome renomeado na lista manda a issue pedir skill morta"
        )


def _linha_json(texto: str, agulha: str) -> int:
    posicao = texto.find(agulha)
    return texto.count("\n", 0, posicao) + 1 if posicao >= 0 else 1


def mapa_aposentadas(ws: Workspace, problemas: list[str], disco: set[str]) -> dict[str, str]:
    """Lê o artefato único `nome aposentado -> skill atual` e confere a resolução ao vivo.

    Cada entrada precisa de `nome`, `atual` e `evidencia`; `atual` tem de existir em disco agora e a
    evidência tem de ser um caminho real do repositório que registra a aposentadoria. Nome aposentado
    que ainda existe em disco, duplicata ou mapa para skill inexistente reprovam: o artefato não pode
    ser uma lista de desejos, tem de apontar para o que o agente carrega hoje.
    """
    caminho = ws.root / ARTEFATO_APOSENTADAS
    if not ws.exists(caminho) or not caminho.is_file():
        problemas.append(
            f"{ARTEFATO_APOSENTADAS}:1: artefato das skills aposentadas não existe; sem ele, "
            "referência a nome removido não tem resolução versionada e não pode ser aceita"
        )
        return {}
    texto = ws.read(caminho)
    try:
        dados = json.loads(texto)
    except json.JSONDecodeError as erro:
        problemas.append(
            f"{ARTEFATO_APOSENTADAS}:{erro.lineno}: JSON inválido ({erro.msg}); "
            "o mapa de aposentadas não tem como ser lido"
        )
        return {}
    itens = dados.get("aposentadas") if isinstance(dados, dict) else None
    if not isinstance(itens, list):
        problemas.append(
            f"{ARTEFATO_APOSENTADAS}:1: o artefato precisa da lista `aposentadas`; "
            "sem ela nenhum nome removido tem mapa"
        )
        return {}
    mapa: dict[str, str] = {}
    for item in itens:
        if not isinstance(item, dict):
            problemas.append(f"{ARTEFATO_APOSENTADAS}:1: entrada de aposentada não é objeto")
            continue
        nome = item.get("nome")
        atual = item.get("atual")
        evidencia = item.get("evidencia")
        linha = _linha_json(texto, f'"nome": "{nome}"') if isinstance(nome, str) else 1
        if not isinstance(nome, str) or not isinstance(atual, str) or not isinstance(evidencia, str):
            problemas.append(
                f"{ARTEFATO_APOSENTADAS}:{linha}: entrada sem `nome`, `atual` e `evidencia` "
                "(três campos de texto obrigatórios)"
            )
            continue
        if nome in mapa:
            problemas.append(f"{ARTEFATO_APOSENTADAS}:{linha}: `{nome}` aparece mais de uma vez")
            continue
        if nome in disco:
            problemas.append(
                f"{ARTEFATO_APOSENTADAS}:{linha}: `{nome}` está marcado como aposentado e existe "
                f"em {PASTA_SKILLS}/; nome atual não é nome aposentado"
            )
        if atual not in disco:
            problemas.append(
                f"{ARTEFATO_APOSENTADAS}:{linha}: `{nome}` aponta para `{atual}`, que não existe "
                f"em {PASTA_SKILLS}/; mapa para skill morta não resolve a referência"
            )
        caminho_evidencia = evidencia.split()[0] if evidencia.split() else ""
        if not caminho_evidencia or not ws.exists(ws.root / caminho_evidencia):
            problemas.append(
                f"{ARTEFATO_APOSENTADAS}:{linha}: a evidência `{evidencia}` de `{nome}` não é um "
                "caminho real do repositório; aposentadoria sem registro não é verificável"
            )
        mapa[nome] = atual
    return mapa


def referencias(
    ws: Workspace,
    problemas: list[str],
    disco: set[str],
    na_cloud: set[str],
    aposentadas: dict[str, str],
) -> tuple[int, int, int, int]:
    """Resolve toda referência de skill em documento, índice, comando ou configuração.

    A referência é o token em crase com prefixo de verbo de skill (``revisar-``, ``escrever-``…).
    Ela tem de ser exatamente o nome de uma skill em disco, de uma cloud declarada ou de um nome
    aposentado do artefato versionado — e, nesse último caso, o `atual` do mapa tem de existir em
    disco na hora da leitura. Não há região de isenção: comentário no texto não muda a resolução.
    """
    raiz = ws.root
    medidas = 0
    vivas = 0
    mapeadas = 0
    arquivos: list[Path] = []
    for nome in RAIZES_REFERENCIA:
        caminho = raiz / nome
        if caminho.is_file():
            arquivos.append(caminho)
        elif caminho.is_dir():
            arquivos.extend(caminho.rglob("*"))
    for arquivo in sorted(arquivos):
        if not arquivo.is_file() or any(parte in PASTAS_REFERENCIA_FORA for parte in arquivo.parts):
            continue
        if arquivo.suffix not in SUFIXOS_REFERENCIA and arquivo.name != "Makefile":
            continue
        try:
            texto = ws.read(arquivo)
        except UnicodeDecodeError, OSError:
            continue
        rel = ws.relative(arquivo)
        for numero, linha in enumerate(texto.splitlines(), start=1):
            for achado in CRASE_SKILL.finditer(linha):
                token = achado.group(1)
                if not token.startswith(FAMILIAS_SKILL) or PLACEHOLDER_SKILL.search(token):
                    continue
                medidas += 1
                if token in disco or token in na_cloud:
                    vivas += 1
                    continue
                atual = aposentadas.get(token)
                if atual is None:
                    problemas.append(
                        f"{rel}:{numero}: cita a skill `{token}`, que não existe em {PASTA_SKILLS}/, "
                        "não é cloud declarada e não está no artefato de aposentadas; "
                        "referência que não resolve manda o agente para skill morta"
                    )
                    continue
                if atual not in disco:
                    problemas.append(
                        f"{rel}:{numero}: a skill aposentada `{token}` resolve para `{atual}`, que "
                        "não existe em disco; o mapa não pode apontar para skill morta"
                    )
                    continue
                mapeadas += 1
    return medidas, vivas, mapeadas, 0


def run(ws: Workspace) -> CheckResult:
    global _WS
    _WS = ws
    raiz = ws.root
    base = raiz / PLANEJAMENTO
    if not base.is_dir():
        return CheckResult("skills", False, f"não encontrei {PLANEJAMENTO}/ em {raiz}")

    problemas: list[str] = []
    arquivos_ia = _checar_arquivos_de_ia(raiz, problemas)
    caminhos = caminhos_citados(ws, problemas)
    nomes = lista_fechada(ws, problemas)
    disco = (
        {arquivo.parent.name for arquivo in ws.files(raiz / PASTA_SKILLS, "SKILL.md")}
        if ws.is_dir(raiz / PASTA_SKILLS)
        else set()
    )
    na_cloud = clouds(ws)
    _checar_lista_fechada(nomes, disco, na_cloud, problemas)
    mapa = mapa_aposentadas(ws, problemas, disco)
    medidas, vivas, mapeadas, isentas = referencias(ws, problemas, disco, na_cloud, mapa)
    internas = recursos_internos(ws, problemas, nomes)
    no_roteador = roteador(ws, problemas)
    campos_pr = template_de_pr(ws, problemas)
    soltos, ambiguos, ausentes = nomes_soltos(ws, problemas)
    roadmaps = 0
    citacoes = 0
    paginas = 0
    for sistema in sorted(p for p in base.iterdir() if p.is_dir()):
        pasta = sistema / PASTA_ROADMAP
        if not pasta.is_dir():
            continue
        for arquivo in sorted(pasta.glob("*.md")):
            nome = f"{PLANEJAMENTO}/{sistema.name}/{PASTA_ROADMAP}/{arquivo.name}"
            if arquivo.name.startswith("WYD"):
                paginas += _checar_paginas(arquivo, nome, problemas, nomes)
            else:
                roadmaps += 1
                citacoes += _checar_roadmap(arquivo, nome, problemas, arquivo.name in ROTEIROS)
                if arquivo.name == "roadmap.md":
                    texto = ws.read(arquivo)
                    ligados = {alvo for alvo in LINK.findall(texto)}
                    for fatia in sorted(pasta.glob("*.md")):
                        if not PAGINA_FATIA.match(fatia.name):
                            continue
                        if fatia.name not in ligados:
                            problemas.append(
                                f"{nome}:1: página de fatia {fatia.name} não é citada pelo roadmap"
                            )

    resumo = (
        f"{roadmaps} roadmap(s) e {paginas} página(s) de issue "
        f"({citacoes} citações de §Skills; {len(nomes)} skill(s) na lista fechada; "
        f"{internas} recurso(s) interno(s) com carregador nomeado; {no_roteador} skill(s) no roteador; "
        f"{medidas} referência(s) de skill medida(s): {vivas} ao vivo, "
        f"{mapeadas} aposentada(s) mapeada(s), {isentas} isenta(s) por marcador; "
        f"{len(mapa)} nome(s) aposentado(s) no artefato; "
        f"{arquivos_ia} arquivo(s) de IA; {campos_pr} campo(s) de registro no template de PR; "
        f"{caminhos} citação(ões) de caminho e {soltos} de nome "
        f"solto conferidas ({ambiguos} homônima(s) e {ausentes} ausente(s) declarada(s) fora da medida)"
    )
    if problemas:
        return CheckResult("skills", False, resumo, problems=problemas)
    return CheckResult("skills", True, resumo)
