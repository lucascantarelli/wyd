from pathlib import Path

RAIZ = Path(__file__).resolve().parents[2] / "src" / "wyd_automacao"
TETO_DE_LINHAS = 300

# Arquivos legados acima do teto; cada um sai desta lista quando for dividido.
LEGADOS_ACIMA_DO_TETO = {
    "adaptadores/captura.py",
    "adaptadores/casos_login_simulados.py",
    "adaptadores/relay.py",
    "adaptadores/simulacao_login.py",
    "adaptadores/windows/suite_login.py",
    "aplicacao/fluxo_canal.py",
    "aplicacao/fluxo_captura.py",
    "aplicacao/fluxo_login.py",
    "aplicacao/fluxo_restart.py",
    "aplicacao/fluxo_visibilidade.py",
    "aplicacao/login.py",
    "aplicacao/navegacao.py",
    "cli/captura.py",
    "cli/login.py",
    "dominio/casos_login.py",
}


def violacoes_de_teto(raiz: Path, teto: int) -> dict[str, int]:
    violacoes: dict[str, int] = {}
    for arquivo in sorted(raiz.rglob("*.py")):
        linhas = len(arquivo.read_text(encoding="utf-8").splitlines())
        if linhas > teto:
            violacoes[arquivo.relative_to(raiz).as_posix()] = linhas
    return violacoes


def test_dominio_nao_importa_adaptadores_windows() -> None:
    proibidos = (
        "pywin32",
        "win32",
        "mss",
        "PIL",
        "typer",
        "structlog",
        "subprocess",
        "pathlib",
    )
    for arquivo in (RAIZ / "dominio").rglob("*.py"):
        texto = arquivo.read_text(encoding="utf-8")
        for proibido in proibidos:
            assert proibido not in texto, f"{arquivo.relative_to(RAIZ)} importa {proibido}"


def test_aplicacao_nao_importa_adaptadores_nem_cli() -> None:
    proibidos = (
        "wyd_automacao.adaptadores",
        "wyd_automacao.cli",
        "typer",
        "subprocess",
        "structlog",
        "http.server",
        "socket",
    )
    for arquivo in (RAIZ / "aplicacao").rglob("*.py"):
        texto = arquivo.read_text(encoding="utf-8")
        for proibido in proibidos:
            assert proibido not in texto, f"{arquivo.relative_to(RAIZ)} importa {proibido}"


def test_portas_nao_importam_adaptadores() -> None:
    for arquivo in (RAIZ / "portas").rglob("*.py"):
        texto = arquivo.read_text(encoding="utf-8")
        assert "wyd_automacao.adaptadores" not in texto
        assert "subprocess" not in texto


def test_camadas_puras_existem() -> None:
    assert (RAIZ / "dominio").is_dir()
    assert (RAIZ / "aplicacao").is_dir()
    assert (RAIZ / "portas").is_dir()
    assert (RAIZ / "observabilidade.py").is_file()


def test_src_fica_no_teto_de_300_linhas() -> None:
    violacoes = violacoes_de_teto(RAIZ, TETO_DE_LINHAS)
    assert set(violacoes) == LEGADOS_ACIMA_DO_TETO, (
        f"módulos acima de {TETO_DE_LINHAS} linhas mudaram: {violacoes}"
    )


def test_guarda_de_teto_reprova_pelo_nome_do_modulo(tmp_path: Path) -> None:
    src = tmp_path / "src"
    (src / "dominio").mkdir(parents=True)
    (src / "dominio" / "ok.py").write_text("# ok\n" * TETO_DE_LINHAS, encoding="utf-8")
    (src / "dominio" / "grande.py").write_text("# linha\n" * (TETO_DE_LINHAS + 1), encoding="utf-8")

    assert violacoes_de_teto(src, TETO_DE_LINHAS) == {
        "dominio/grande.py": TETO_DE_LINHAS + 1,
    }
