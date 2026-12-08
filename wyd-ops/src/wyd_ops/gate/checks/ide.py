"""Gate de configuração do editor: cada chave e cada alvo de `.vscode/` tem dono.

O defeito que esta regra impede é o de IDE que mente: `settings.json` com chave que
nenhuma extensão declarada contribui (o VS Code sublinha a chave), `extensions.json`
recomendando o que o projeto não usa, task apontando para crate que não existe mais e
launch apontando para alvo de teste que o crate não declara. Todos os quatro apareceram
neste repositório e nenhum gate olhava para eles.

O que ele mede nos quatro JSONC de `.vscode/`:

1. **parse** — o arquivo é JSONC (comentário `//` e `/* */` fora de string) e não repete
   chave no mesmo objeto; chave repetida não é erro do VS Code, é silêncio sobre qual
   valor vale.
2. **origem da chave** — cada chave de `settings.json` é nativa documentada do VS Code
   (`debug.allowBreakpointsEverywhere`, `files.watcherExclude`, `search.exclude`),
   configuração de linguagem (`[rust].editor.*`, `[python].editor.*`) ou contribuição de
   uma extensão declarada em `extensions.json`. Chave de extensão que não está na lista é
   reprovada com o nome da extensão que deveria declará-la.
3. **papel das extensões recomendadas** — a extensão que o projeto usa para formatar ou
   depurar precisa da configuração correspondente: `rust-lang.rust-analyzer` formata Rust
   (`cargo fmt --check` no CI), `charliermarsh.ruff` formata Python (hook local e CI) e
   `vadimcn.vscode-lldb` depura Rust (`sourceLanguages`). Recomendar sem configurar deixa
   o formatador implícito — e implícito é empate quando outra extensão também formata.
4. **alvo vivo** — em `tasks.json`: `make <alvo>` existe no `Makefile`, `--manifest-path
   crates/<crate>/Cargo.toml` existe, `bash <script>` existe, `${input:id}` está em
   `inputs`, `dependsOn` casa com `label`. Em `launch.json`: `type` é `lldb` (o único
   depurador recomendado), `cargo.cwd` existe depois de trocar `${workspaceFolder}` e o
   `--test <alvo>` é `[[test]]` do crate. Os `pickString` de crate listam exatamente os
   crates que os alvos portáveis do `Makefile` cobrem — o `Makefile` exclui o
   `wyd-launcher-ui` (`UI_EXCLUIDA`) porque ele só compila no Windows.

O que fica de fora, de propósito: a existência do id no marketplace (o gate é offline e o
id errado aparece como "extension not found" na máquina, não no arquivo) e o valor de
`env` das configs de launch, que depende do container preparado no momento da execução —
esse contrato é de `wyd-docs/docs/sistemas/wyd-ops/devops/depuracao-local.md` §6.

Uso:
    uv run --project wyd-ops wyd-ops gate check layout --root . --details
"""

from __future__ import annotations

import json
import re
from pathlib import Path

ARQUIVOS = ("settings.json", "launch.json", "tasks.json", "extensions.json")

# Chaves nativas do VS Code, com o escopo em que valem. `debug.allowBreakpointsEverywhere`
# é de `debug.` (núcleo), `files.watcherExclude` e `search.exclude` são de `files.`/`search.`.
NATIVAS = {
    "debug.allowBreakpointsEverywhere",
    "files.watcherExclude",
    "search.exclude",
}
SECAO_RE = re.compile(r"^\[([a-z+]+)\]$")
EDITOR_RE = re.compile(r"^editor\.(formatOnSave|defaultFormatter)$")

# Chave de extensão -> id que a contribui. A tabela é a prova do dono da chave: se ela não
# estiver aqui, o gate não sabe de quem é a configuração e reprova.
EXTENSOES = {
    "rust-analyzer.check.command": "rust-lang.rust-analyzer",
    "rust-analyzer.check.allTargets": "rust-lang.rust-analyzer",
    "rust-analyzer.cargo.allTargets": "rust-lang.rust-analyzer",
    "rust-analyzer.showUnlinkedFileNotification": "rust-lang.rust-analyzer",
    "lldb.launch.sourceLanguages": "vadimcn.vscode-lldb",
    # Mitigação: o `vitest.explorer` procura config de Vitest no workspace inteiro e achava
    # as do `deprecated/wyd-portal`. A chave é string (glob) e só age se a extensão estiver
    # instalada; o repositório não tem suíte Vitest e a extensão está em
    # `unwantedRecommendations`.
    "vitest.configSearchPatternExclude": "vitest.explorer",
}

# Quem formata cada linguagem que o repositório usa. Conjunto com mais de um candidato
# exige `editor.defaultFormatter` explícito: sem ele o VS Code pergunta (ou usa o último
# instalado) e o resultado depende da máquina.
FORMATADORES = {
    "rust": {"rust-lang.rust-analyzer"},
    "python": {"charliermarsh.ruff", "ms-python.python"},
}

# Papel que o repositório dá à extensão recomendada -> configuração que ele precisa ter.
PAPEIS = {
    "rust-lang.rust-analyzer": ("rust", "rust-lang.rust-analyzer"),
    "charliermarsh.ruff": ("python", "charliermarsh.ruff"),
}

MAKE_RE = re.compile(r"^([A-Za-z0-9_.-]+):", re.MULTILINE)
MANIFESTO_RE = re.compile(r"--manifest-path\s+[`\"']?(crates/([A-Za-z0-9_-]+)/Cargo\.toml)")
BASH_RE = re.compile(r"^bash\s+(\S+)")
INPUT_RE = re.compile(r"\$\{input:([A-Za-z0-9_-]+)\}")
TESTE_RE = re.compile(r"--test\s+([A-Za-z_][A-Za-z0-9_]*)")
EXCLUSAO_RE = re.compile(r"^UI_EXCLUIDA\s*:=\s*--exclude\s+([A-Za-z0-9_-]+)", re.MULTILINE)
CARGO_TESTE_RE = re.compile(r'^\s*name\s*=\s*"([^"]+)"', re.MULTILINE)


class Erro(Exception):
    """Falha de leitura que impede medir — não é divergência de configuração."""


def _sem_comentario(texto: str) -> str:
    """Remove `//` e `/* */` fora de string; preserva o texto dentro das aspas."""
    saida: list[str] = []
    indice = 0
    dentro = False
    while indice < len(texto):
        char = texto[indice]
        if dentro:
            saida.append(char)
            if char == "\\" and indice + 1 < len(texto):
                saida.append(texto[indice + 1])
                indice += 2
                continue
            if char == '"':
                dentro = False
            indice += 1
            continue
        if char == '"':
            dentro = True
            saida.append(char)
            indice += 1
            continue
        if texto.startswith("//", indice):
            fim = texto.find("\n", indice)
            indice = len(texto) if fim < 0 else fim
            continue
        if texto.startswith("/*", indice):
            fim = texto.find("*/", indice + 2)
            indice = len(texto) if fim < 0 else fim + 2
            continue
        saida.append(char)
        indice += 1
    return "".join(saida)


def carregar(caminho: Path, problemas: list[str]) -> dict | None:
    """JSONC -> objeto, com chave repetida reprovada por caminho."""
    try:
        texto = caminho.read_text(encoding="utf-8")
    except OSError as erro:
        problemas.append(f"{caminho.name}: ilegível ({erro})")
        return None
    duplicadas: list[str] = []

    def objeto(pares: list[tuple[str, object]]) -> dict:
        vistos: set[str] = set()
        for chave, _ in pares:
            if chave in vistos:
                duplicadas.append(chave)
            vistos.add(chave)
        return dict(pares)

    try:
        dados = json.loads(_sem_comentario(texto), object_pairs_hook=objeto)
    except json.JSONDecodeError as erro:
        problemas.append(f"{caminho.name}:{erro.lineno}: JSONC inválido ({erro.msg})")
        return None
    for chave in duplicadas:
        problemas.append(f"{caminho.name}: chave repetida `{chave}` (o VS Code guarda só a última)")
    return dados if isinstance(dados, dict) else None


def _crates(root: Path) -> set[str]:
    pasta = root / "crates"
    if not pasta.is_dir():
        raise Erro("pasta ausente: crates/")
    return {filha.name for filha in pasta.iterdir() if (filha / "Cargo.toml").is_file()}


def _portaveis(root: Path) -> set[str]:
    """Crates que os alvos portáveis do `Makefile` cobrem: todos menos `UI_EXCLUIDA`."""
    makefile = root / "Makefile"
    if not makefile.is_file():
        raise Erro("arquivo ausente: Makefile")
    texto = makefile.read_text(encoding="utf-8")
    excluidos = set(EXCLUSAO_RE.findall(texto))
    return _crates(root) - excluidos


def _alvos_make(root: Path) -> set[str]:
    makefile = root / "Makefile"
    if not makefile.is_file():
        raise Erro("arquivo ausente: Makefile")
    return set(MAKE_RE.findall(makefile.read_text(encoding="utf-8")))


def _alvos_de_teste(root: Path, crate: str) -> set[str]:
    """`[[test]]` declarados no manifesto do crate e arquivos soltos em `tests/`."""
    manifesto = root / "crates" / crate / "Cargo.toml"
    nomes: set[str] = set()
    if manifesto.is_file():
        dentro = False
        for linha in manifesto.read_text(encoding="utf-8").splitlines():
            texto = linha.strip()
            if texto.startswith("[["):
                dentro = texto == "[[test]]"
                continue
            if dentro:
                achado = CARGO_TESTE_RE.match(texto)
                if achado:
                    nomes.add(achado.group(1))
    pasta = root / "crates" / crate / "tests"
    if pasta.is_dir():
        for filha in pasta.iterdir():
            if filha.suffix == ".rs":
                nomes.add(filha.stem)
            elif filha.is_dir() and (filha / "mod.rs").is_file():
                nomes.add(filha.name)
    return nomes


def _conferir_settings(
    root: Path,
    dados: dict,
    recomendadas: set[str],
    declaradas: set[str],
    problemas: list[str],
) -> None:
    for chave, valor in dados.items():
        if chave in NATIVAS:
            continue
        secao = SECAO_RE.match(chave)
        if secao:
            if not isinstance(valor, dict):
                problemas.append(f"settings.json: seção de linguagem `{secao.group(1)}` sem objeto")
                continue
            for filha in valor:
                if not EDITOR_RE.match(filha):
                    problemas.append(
                        f"settings.json: `{filha}` na seção {secao.group(1)} não é ajuste de "
                        "editor (`editor.formatOnSave`, `editor.defaultFormatter`)"
                    )
            continue
        dono = EXTENSOES.get(chave)
        if dono is None:
            problemas.append(
                f"settings.json: chave `{chave}` sem origem — não é nativa do VS Code nem "
                "contribuição declarada em extensions.json"
            )
            continue
        if dono not in declaradas:
            problemas.append(
                f"settings.json: chave `{chave}` é de `{dono}`, que não está em "
                "`recommendations` nem em `unwantedRecommendations`"
            )
    # Papel de cada extensão recomendada: formatar exige `defaultFormatter`.
    for extensao, (linguagem, esperado) in PAPEIS.items():
        if extensao not in recomendadas:
            continue
        secao = dados.get(f"[{linguagem}]") or {}
        if secao.get("editor.defaultFormatter") != esperado:
            problemas.append(
                f"settings.json: `[{linguagem}]` sem `editor.defaultFormatter: "
                f'"{esperado}"` — a extensão `{extensao}` está recomendada para formatar'
            )
    # Empate de formatador: mais de um candidato instalável exige escolha explícita.
    for linguagem, candidatos in FORMATADORES.items():
        secao = dados.get(f"[{linguagem}]") or {}
        if not secao.get("editor.formatOnSave"):
            continue
        disponiveis = candidatos & recomendadas
        if len(disponiveis) > 1 and "editor.defaultFormatter" not in secao:
            problemas.append(
                f"settings.json: `[{linguagem}]` formata ao salvar com {len(disponiveis)} "
                f"candidatos ({', '.join(sorted(disponiveis))}) e nenhum defaultFormatter"
            )


def _conferir_extensoes(dados: dict, problemas: list[str]) -> set[str]:
    recomendadas = set(dados.get("recommendations") or [])
    indesejadas = set(dados.get("unwantedRecommendations") or [])
    conflito = recomendadas & indesejadas
    for extensao in sorted(conflito):
        problemas.append(
            f"extensions.json: `{extensao}` está em recommendations e em unwantedRecommendations"
        )
    for extensao in sorted(recomendadas):
        if "." not in extensao:
            problemas.append(f"extensions.json: `{extensao}` não tem forma `editor.extensão`")
    return recomendadas


def _conferir_tasks(root: Path, dados: dict, problemas: list[str]) -> None:
    alvos_make = _alvos_make(root)
    portaveis = _portaveis(root)
    inputs = {entrada.get("id") for entrada in dados.get("inputs") or []}
    labels = [tarefa.get("label") for tarefa in dados.get("tasks") or []]

    for entrada in dados.get("inputs") or []:
        if entrada.get("type") != "pickString":
            continue
        opcoes = set(entrada.get("options") or [])
        if opcoes != portaveis:
            faltando = ", ".join(sorted(portaveis - opcoes)) or "nenhum"
            sobrando = ", ".join(sorted(opcoes - portaveis)) or "nenhum"
            problemas.append(
                f"tasks.json: input `{entrada.get('id')}` não cobre os crates portáveis "
                f"(falta: {faltando}; sobra: {sobrando})"
            )

    for tarefa in dados.get("tasks") or []:
        label = tarefa.get("label") or "?"
        comando = tarefa.get("command")
        agregada = tarefa.get("dependsOn") and comando is None
        if agregada:
            # Task composta: o alvo é a sequência, provada em cada dependência.
            for dependencia in tarefa.get("dependsOn") or []:
                if dependencia not in labels:
                    problemas.append(
                        f"tasks.json: task `{label}` depende de `{dependencia}`, que não tem `label`"
                    )
            continue
        if tarefa.get("type") != "shell" or not isinstance(comando, str):
            problemas.append(f"tasks.json: task `{label}` não é `shell` com `command`")
            continue
        for identificador in INPUT_RE.findall(comando):
            if identificador not in inputs:
                problemas.append(
                    f"tasks.json: task `{label}` usa `${{input:{identificador}}}`, que não está em `inputs`"
                )
        manifesto = MANIFESTO_RE.search(comando)
        modelo = "${input:crate}" in comando and "crates/${input:crate}/Cargo.toml" in comando
        if comando.startswith("make "):
            alvo = comando.split()[1]
            if alvo not in alvos_make:
                problemas.append(f"tasks.json: task `{label}` chama `make {alvo}`, que o Makefile não tem")
        elif modelo:
            # O modelo já foi provado: o picker cobre exatamente os crates portáteis.
            pass
        elif manifesto:
            if not (root / manifesto.group(1)).is_file():
                problemas.append(
                    f"tasks.json: task `{label}` aponta para `{manifesto.group(1)}`, que não existe"
                )
        elif BASH_RE.match(comando):
            caminho = BASH_RE.match(comando).group(1)
            if not (root / caminho).is_file():
                problemas.append(f"tasks.json: task `{label}` roda `{caminho}`, que não existe")
        else:
            problemas.append(
                f"tasks.json: task `{label}` tem comando fora dos alvos provados pelo gate "
                f"(`make`, `cargo --manifest-path`, `bash`): `{comando}`"
            )
        for dependencia in tarefa.get("dependsOn") or []:
            if dependencia not in labels:
                problemas.append(
                    f"tasks.json: task `{label}` depende de `{dependencia}`, que não tem `label`"
                )


def _conferir_launch(root: Path, dados: dict, problemas: list[str]) -> None:
    inputs = {entrada.get("id") for entrada in dados.get("inputs") or []}
    portaveis = _portaveis(root)
    for entrada in dados.get("inputs") or []:
        if entrada.get("type") != "pickString":
            continue
        opcoes = set(entrada.get("options") or [])
        if opcoes != portaveis:
            faltando = ", ".join(sorted(portaveis - opcoes)) or "nenhum"
            sobrando = ", ".join(sorted(opcoes - portaveis)) or "nenhum"
            problemas.append(
                f"launch.json: input `{entrada.get('id')}` não cobre os crates portáveis "
                f"(falta: {faltando}; sobra: {sobrando})"
            )

    for configuracao in dados.get("configurations") or []:
        nome = configuracao.get("name") or "?"
        if configuracao.get("type") != "lldb":
            problemas.append(
                f"launch.json: `{nome}` usa depurador `{configuracao.get('type')}`; o único "
                "recomendado é `lldb` (vadimcn.vscode-lldb)"
            )
            continue
        cargo = configuracao.get("cargo") or {}
        cwd = str(cargo.get("cwd") or configuracao.get("cwd") or "")
        if "${input:crate}" in cwd:
            template = cwd.replace("${workspaceFolder}", "").replace("${input:crate}", "")
            if not (root / template.strip("/")).is_dir():
                problemas.append(f"launch.json: `{nome}` tem cwd modelo fora do repositório")
            continue
        relativo = cwd.replace("${workspaceFolder}", "").strip("/")
        if not (root / relativo).is_dir():
            problemas.append(f"launch.json: `{nome}` aponta cwd `{cwd}`, que não existe")
            continue
        args = " ".join(str(arg) for arg in cargo.get("args") or [])
        for alvo in TESTE_RE.findall(args):
            crate = Path(relativo).name
            if crate not in _crates(root):
                problemas.append(f"launch.json: `{nome}` roda num diretório que não é crate")
            elif alvo not in _alvos_de_teste(root, crate):
                problemas.append(
                    f"launch.json: `{nome}` usa `--test {alvo}`, que o crate `{crate}` não declara"
                )
    for configuracao in dados.get("configurations") or []:
        for valor in configuracao.get("args") or []:
            for identificador in INPUT_RE.findall(str(valor)):
                if identificador not in inputs:
                    problemas.append(
                        f"launch.json: `{configuracao.get('name')}` usa "
                        f"`${{input:{identificador}}}`, que não está em `inputs`"
                    )


def conferir(root: Path) -> list[str]:
    """Problemas de `.vscode/`; lista vazia quando os quatro arquivos batem com o repo."""
    if not (root / ".vscode").is_dir():
        return [".vscode/: pasta ausente"]
    problemas: list[str] = []
    dados: dict[str, dict] = {}
    for nome in ARQUIVOS:
        caminho = root / ".vscode" / nome
        if not caminho.is_file():
            problemas.append(f".vscode/{nome}: ausente")
            continue
        carregado = carregar(caminho, problemas)
        if carregado is not None:
            dados[nome] = carregado
    if "extensions.json" in dados:
        extensoes = dados["extensions.json"]
        recomendadas = _conferir_extensoes(extensoes, problemas)
        declaradas = recomendadas | set(extensoes.get("unwantedRecommendations") or [])
        if "settings.json" in dados:
            _conferir_settings(root, dados["settings.json"], recomendadas, declaradas, problemas)
    if "tasks.json" in dados:
        _conferir_tasks(root, dados["tasks.json"], problemas)
    if "launch.json" in dados:
        _conferir_launch(root, dados["launch.json"], problemas)
    return problemas
