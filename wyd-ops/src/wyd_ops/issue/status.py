"""Estado da issue: a sequência `proposta → aceita → em-andamento → em-revisao` e o espelho no Project.

Fase 2 da migração dos scripts para o CLI. As regras que decidem são puras e testáveis sem rede; a
classe `Transicao` é a única que escreve.

As invariantes são as mesmas do script antigo, e nenhuma delas é opcional:

1. **troca atômica** — o estado vai numa única requisição `PUT /issues/{n}/labels` com o conjunto
   final; remover a antiga e adicionar a nova em duas chamadas abria uma janela sem estado e
   publicava um `unlabeled` que devolvia a issue para `proposta`;
2. **eco do próprio script é ignorado** — a troca usa o `GITHUB_TOKEN` e o GitHub a atribui a
   `github-actions[bot]`; esse evento não é decisão de ninguém;
3. **estado lido da API**, nunca do payload do evento, que pode estar velho quando a execução
   enfileirada começa — e uma leitura só por evento, porque `Transicao` recebe a issue já fresca;
4. **`bloqueada` e `aguardando-decisao` são desvios laterais** — ao sair deles, a issue volta para a
   fila ou retoma o aceite;
5. **issue fechada é terminal**: a label fica como está e o `Status` permanece em Done.
"""

from __future__ import annotations

import json
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from ..github import GitHub, GitHubErro

PROPOSTA = "estado/proposta"
ACEITA = "estado/aceita"
ANDAMENTO = "estado/em-andamento"
REVISAO = "estado/em-revisao"
BLOQUEADA = "estado/bloqueada"
DECISAO = "estado/aguardando-decisao"

ORDER: tuple[str, ...] = (PROPOSTA, ACEITA, ANDAMENTO, REVISAO)
LATERAIS: tuple[str, ...] = (BLOQUEADA, DECISAO)
#: Ordem de precedência quando a issue tem mais de uma label de estado (desvio lateral por último).
ESTADOS: tuple[str, ...] = (*ORDER, *LATERAIS)
PROJECT_STATUS = {
    PROPOSTA: "Backlog",
    ACEITA: "Pronto",
    ANDAMENTO: "Em andamento",
    REVISAO: "Em revisão",
    BLOQUEADA: "Bloqueado",
    DECISAO: "Bloqueado",
}
RANK = {rotulo: ordem for ordem, rotulo in enumerate(ORDER)}

#: Identidade com que o `GITHUB_TOKEN` assina as mudanças que ele mesmo faz.
SELF_LOGINS = frozenset({"github-actions[bot]", "github-actions"})
#: Ações de issue em que o próprio script pode ser o autor da mudança.
ACOES_LABEL = frozenset({"labeled", "unlabeled"})

CONSULTA_FECHAMENTO = """
query($owner: String!, $repo: String!, $number: Int!) {
  repository(owner: $owner, name: $repo) {
    pullRequest(number: $number) {
      closingIssuesReferences(first: 20) { nodes { number } }
    }
  }
}
"""

CONSULTA_PROJECT = """
query($owner: String!, $number: Int!, $cursor: String) {
  user(login: $owner) {
    projectV2(number: $number) {
      id
      field(name: "Status") {
        ... on ProjectV2SingleSelectField { id options { id name } }
      }
      items(first: 100, after: $cursor) {
        pageInfo { hasNextPage endCursor }
        nodes { id content { ... on Issue { number } } }
      }
    }
  }
}
"""

ADICIONAR_ITEM = """
mutation($project: ID!, $content: ID!) {
  addProjectV2ItemById(input: { projectId: $project, contentId: $content }) {
    item { id }
  }
}
"""

GRAVAR_STATUS = """
mutation($project: ID!, $item: ID!, $field: ID!, $option: String!) {
  updateProjectV2ItemFieldValue(input: {
    projectId: $project, itemId: $item, fieldId: $field,
    value: { singleSelectOptionId: $option }
  }) { projectV2Item { id } }
}
"""


def _nome(rotulo: Any) -> str:
    """A API devolve rótulo como objeto; o payload de teste pode trazê-lo como texto."""
    return rotulo if isinstance(rotulo, str) else rotulo["name"]


def _nomes(labels: Sequence[Any] | None) -> list[str]:
    return [_nome(rotulo) for rotulo in labels or []]


def current_state(issue: dict[str, Any]) -> str | None:
    """A label `estado/*` da issue, ou `None` quando ela não tem estado."""
    nomes = set(_nomes(issue.get("labels")))
    return next((rotulo for rotulo in ESTADOS if rotulo in nomes), None)


def is_closed_issue(issue: dict[str, Any] | None) -> bool:
    """Issue fechada é terminal: label e `Status` não são reescritos."""
    return (issue or {}).get("state") == "closed"


def can_advance(current: str | None, desired: str | None) -> bool:
    """Avançar é permitido; voltar só saindo (ou entrando) em um desvio lateral."""
    if not current or not desired:
        return True
    if current in LATERAIS or desired in LATERAIS:
        return True
    return RANK[desired] >= RANK[current]


def is_self_event(event: dict[str, Any]) -> bool:
    """Evento causado pela troca de label que o próprio script fez."""
    login = (event.get("sender") or {}).get("login")
    if login not in SELF_LOGINS:
        return False
    return (event.get("action") or "") in ACOES_LABEL


@dataclass(frozen=True)
class Conjunto:
    """Conjunto final de labels e se a API precisa ser chamada."""

    labels: tuple[str, ...]
    changed: bool


def next_label_set(labels: Sequence[Any] | None, desired: str) -> Conjunto:
    """As labels que não são de estado são preservadas e no máximo uma `estado/*` sobra."""
    nomes = _nomes(labels)
    final = tuple([*(nome for nome in nomes if nome not in ESTADOS), desired])
    return Conjunto(final, sorted(nomes) != sorted(final))


@dataclass(frozen=True)
class Desvio:
    """Destino de um `unlabeled` de estado: outra label presente, ou volta para a fila."""

    desired: str | None
    keep: str | None


def plan_unlabeled(issue: dict[str, Any]) -> Desvio:
    """Só a remoção da última label de estado devolve a issue para a fila."""
    atual = current_state(issue)
    return Desvio(None, atual) if atual else Desvio(PROPOSTA, None)


def retomada(issue: dict[str, Any]) -> str:
    """Estado ao reabrir: o corrente, se não for lateral; senão o aceite; senão a fila."""
    atual = current_state(issue)
    if atual and atual not in LATERAIS:
        return atual
    return ACEITA if ACEITA in _nomes(issue.get("labels")) else PROPOSTA


@dataclass(frozen=True)
class Ambiente:
    """O que o workflow entrega: evento, repositório, token e o Project de espelho."""

    evento: str
    repo: str
    token: str
    project_token: str | None = None
    project_owner: str | None = None
    project_number: int = 10
    dry_run: bool = False

    @property
    def dono(self) -> str:
        return self.repo.partition("/")[0]

    @property
    def nome(self) -> str:
        return self.repo.partition("/")[2]


class Transicao:
    """Aplica a sequência e espelha o `Status`; imprime uma linha por decisão."""

    def __init__(
        self,
        github: GitHub,
        ambiente: Ambiente,
        project: GitHub | None = None,
        saida: Callable[[str], object] = print,
    ) -> None:
        self.github = github
        self.ambiente = ambiente
        self.project = project
        self.saida = saida
        if self.project is None and ambiente.project_token:
            self.project = GitHub(ambiente.project_token, base=github.base)

    # -- leitura e escrita de labels -------------------------------------
    def ler(self, numero: int) -> dict[str, Any]:
        return self.github.get(f"/repos/{self.ambiente.repo}/issues/{numero}")

    def aplicar(self, issue: dict[str, Any], desejada: str | None, force: bool = False) -> str | None:
        """Aplica a transição numa issue que veio da API agora, nunca do payload do evento."""
        if not desejada:
            return None
        numero = issue["number"]
        atual = current_state(issue)
        if not force and not can_advance(atual, desejada):
            self.saida(f"#{numero}: mantém {atual} (não regride para {desejada})")
            return atual
        conjunto = next_label_set(issue.get("labels"), desejada)
        if not conjunto.changed:
            self.saida(f"#{numero}: já está em {desejada}; nenhuma label alterada")
            return desejada
        if self.ambiente.dry_run:
            self.saida(f"#{numero}: {atual or 'sem estado'} → {desejada} (troca atômica, --dry-run)")
            return desejada
        # Uma requisição: o GitHub calcula a diferença e não há janela sem estado. O `PUT` do
        # conjunto inteiro é idempotente, então um 502/429 transitório pode ser repetido.
        self.github.put(
            f"/repos/{self.ambiente.repo}/issues/{numero}/labels",
            {"labels": list(conjunto.labels)},
            idempotente=True,
        )
        self.saida(f"#{numero}: {atual or 'sem estado'} → {desejada} (troca atômica)")
        return desejada

    # -- espelho no Project ----------------------------------------------
    def espelhar(self, issue: dict[str, Any], status: str | None) -> None:
        if not status:
            return
        numero = issue.get("number")
        if self.project is None:
            self.saida("::notice::PROJECT_TOKEN ausente; Status do Project não sincronizado.")
            return
        if self.ambiente.dry_run:
            self.saida(f"#{numero}: Project → {status} (--dry-run)")
            return
        try:
            self._gravar_status(numero, issue.get("node_id"), status)
        except GitHubErro as erro:
            # O Project é espelho; a label não fica refém de um PAT ausente ou sem escopo.
            self.saida(f"::warning::Project não sincronizado para #{numero}: {erro}")

    def _gravar_status(self, numero: int, node_id: str | None, status: str) -> None:
        assert self.project is not None
        project = self._project()
        campo = project.get("field") or {}
        opcao = next((o for o in campo.get("options") or [] if o.get("name") == status), None)
        if opcao is None:
            raise GitHubErro(f'Status "{status}" não existe no Project')
        item = next(
            (no for no in project["items"] if (no.get("content") or {}).get("number") == numero),
            None,
        )
        if item is None:
            dados = self.project.graphql(ADICIONAR_ITEM, {"project": project["id"], "content": node_id})
            item = {"id": dados["addProjectV2ItemById"]["item"]["id"]}
        self.project.graphql(
            GRAVAR_STATUS,
            {
                "project": project["id"],
                "item": item["id"],
                "field": campo["id"],
                "option": opcao["id"],
            },
        )
        self.saida(f"#{numero}: Project → {status}")

    def _project(self) -> dict[str, Any]:
        """O Project com todos os itens, paginados de 100 em 100."""
        assert self.project is not None
        itens: list[dict[str, Any]] = []
        cursor: str | None = None
        while True:
            dados = self.project.graphql(
                CONSULTA_PROJECT,
                {
                    "owner": self.ambiente.project_owner or self.ambiente.dono,
                    "number": self.ambiente.project_number,
                    "cursor": cursor,
                },
            )
            project = ((dados.get("user") or {}).get("projectV2")) or {}
            if not project:
                raise GitHubErro(
                    f"Project {self.ambiente.project_owner or self.ambiente.dono}"
                    f"#{self.ambiente.project_number} não encontrado"
                )
            itens += project["items"]["nodes"]
            pagina = project["items"]["pageInfo"]
            cursor = pagina.get("endCursor") if pagina.get("hasNextPage") else None
            if not cursor:
                return {**project, "items": itens}

    def transicionar(
        self,
        issue: dict[str, Any],
        desejada: str | None,
        force: bool = False,
        status: str | None = None,
    ) -> None:
        aplicado = self.aplicar(issue, desejada, force)
        # O Status segue a label efetiva: evento repetido mantém `em-revisao` e não
        # regride o Project para `Em andamento`.
        self.espelhar(issue, status or PROJECT_STATUS.get(aplicado or ""))

    # -- eventos ---------------------------------------------------------
    def lidar_issue(self, evento: dict[str, Any]) -> None:
        acao = evento.get("action")
        if is_self_event(evento):
            login = (evento.get("sender") or {}).get("login")
            numero = (evento.get("issue") or {}).get("number")
            self.saida(f"#{numero}: {acao} por {login} ignorado (eco do próprio script)")
            return

        fresco = self.ler((evento.get("issue") or {})["number"])

        if is_closed_issue(fresco):
            self.saida(f"#{fresco['number']}: fechada; label preservada e Project mantido em Done")
            self.espelhar(fresco, "Done")
            return

        if acao == "opened":
            self.transicionar(fresco, PROPOSTA, status="Backlog")
        elif acao == "reopened":
            self.transicionar(fresco, retomada(fresco), force=True)
        elif acao in ACOES_LABEL:
            rotulo = (evento.get("label") or {}).get("name")
            if rotulo not in ESTADOS:
                return
            if acao == "labeled":
                self.transicionar(fresco, rotulo)
                return
            plano = plan_unlabeled(fresco)
            if plano.desired:
                self.transicionar(fresco, plano.desired, status="Backlog")
                return
            self.saida(f"#{fresco['number']}: mantém {plano.keep} (outra label de estado presente)")
            self.espelhar(fresco, PROJECT_STATUS.get(plano.keep or ""))

    def issues_fechadas(self, numero: int) -> list[int]:
        """Issues que o PR declara fechar, pelo GraphQL (`Closes #N`)."""
        dados = self.github.graphql(
            CONSULTA_FECHAMENTO,
            {"owner": self.ambiente.dono, "repo": self.ambiente.nome, "number": numero},
        )
        pull = ((dados.get("repository") or {}).get("pullRequest")) or {}
        fechadas = (pull.get("closingIssuesReferences") or {}).get("nodes") or []
        return [no["number"] for no in fechadas]

    def lidar_pull_request(self, evento: dict[str, Any]) -> None:
        pull = evento.get("pull_request") or {}
        acao = evento.get("action")
        for numero in self.issues_fechadas(pull["number"]):
            issue = self.ler(numero)
            if is_closed_issue(issue) and acao != "closed":
                continue
            if acao == "opened":
                self.transicionar(issue, ANDAMENTO)
            elif acao == "ready_for_review":
                self.transicionar(issue, REVISAO)
            elif acao == "reopened":
                self.transicionar(issue, ANDAMENTO, force=True, status="Em andamento")
            elif acao == "closed":
                if pull.get("merged"):
                    self.espelhar(issue, "Done")
                else:
                    self.transicionar(issue, ACEITA, force=True, status="Pronto")

    def lidar_dispatch(self, evento: dict[str, Any]) -> None:
        bruto = str((evento.get("inputs") or {}).get("issue") or "")
        if not bruto.isdigit() or int(bruto) <= 0:
            raise RuntimeError("input issue inválido")
        numero = int(bruto)
        issue = self.ler(numero)
        if is_closed_issue(issue):
            self.saida(f"#{numero}: fechada; label preservada e Project mantido em Done")
            self.espelhar(issue, "Done")
            return
        self.transicionar(issue, current_state(issue) or PROPOSTA, force=True)


def carregar_evento(caminho: Path | str) -> dict[str, Any]:
    """Payload do evento, como o GitHub o grava em `GITHUB_EVENT_PATH`."""
    return json.loads(Path(caminho).read_text(encoding="utf-8"))


def executar(ambiente: Ambiente, evento: dict[str, Any], github: GitHub | None = None) -> None:
    """Despacha pelo nome do evento; evento desconhecido só reporta."""
    transicao = Transicao(github or GitHub(ambiente.token), ambiente)
    if ambiente.evento == "issues":
        transicao.lidar_issue(evento)
    elif ambiente.evento == "pull_request_target":
        transicao.lidar_pull_request(evento)
    elif ambiente.evento == "workflow_dispatch":
        transicao.lidar_dispatch(evento)
    else:
        print(f"evento ignorado: {ambiente.evento}")
