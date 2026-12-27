import hashlib
from pathlib import Path

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.adaptadores.relay_sistema import ControleRelaySistema
from wyd_automacao.aplicacao.recuperacao import Recuperador
from wyd_automacao.dominio.estado import EstadoExecucao

CONTEUDOS = {
    "WYD.exe": b"wyd-original",
    "serverlist.bin": b"serverlist-original",
    "sn.bin": b"sn-original",
}
HASHES = {nome: hashlib.sha256(conteudo).hexdigest() for nome, conteudo in CONTEUDOS.items()}


class RelogioFalso:
    def __init__(self) -> None:
        self.dormidas: list[float] = []

    def dormir(self, segundos: float) -> None:
        self.dormidas.append(segundos)

    def agora_utc(self) -> str:
        return "2026-12-24T12:00:00.000Z"


class ProcessosFalsos:
    def __init__(self) -> None:
        self.vivos: set[int] = set()
        self.nomes: dict[int, str] = {}
        self.args: dict[int, str | None] = {}
        self.por_nome: dict[str, list[int]] = {}
        self.encerrados: list[int] = []
        self.encerrados_nomes: list[str] = []
        self.ignorar_encerrar: set[int] = set()
        self.manter_restantes: set[str] = set()

    def vivo(self, pid: int) -> bool:
        return pid in self.vivos

    def nome(self, pid: int) -> str | None:
        return self.nomes.get(pid)

    def argumentos(self, pid: int) -> str | None:
        return self.args.get(pid)

    def pids_por_nome(self, nome: str) -> tuple[int, ...]:
        if nome in self.manter_restantes:
            return (999,)
        return tuple(self.por_nome.get(nome, ()))

    def encerrar(self, pid: int) -> None:
        self.encerrados.append(pid)
        if pid in self.ignorar_encerrar:
            return
        self.vivos.discard(pid)

    def encerrar_por_nome(self, nome: str) -> None:
        self.encerrados_nomes.append(nome)
        if nome in self.manter_restantes:
            return
        for pid in list(self.por_nome.get(nome, ())):
            self.encerrar(pid)
        self.por_nome.pop(nome, None)


class CapturaFalsa:
    def __init__(self) -> None:
        self.chamadas: list[tuple[Path, Path, str, float]] = []
        self.ao_parar = None

    def parar(
        self,
        executavel: Path,
        capture_root: Path,
        sessao: str,
        timeout_segundos: float,
    ) -> int:
        self.chamadas.append((executavel, capture_root, sessao, timeout_segundos))
        if self.ao_parar is not None:
            self.ao_parar(sessao, timeout_segundos)
        return 0


def _criar_cliente(diretorio: Path, *corrompidos: str) -> None:
    diretorio.mkdir(parents=True, exist_ok=True)
    for nome in CONTEUDOS:
        conteudo = b"alterado" if nome in corrompidos else CONTEUDOS[nome]
        (diretorio / nome).write_bytes(conteudo)


def _criar_originais(diretorio: Path) -> None:
    diretorio.mkdir(parents=True, exist_ok=True)
    for nome, conteudo in CONTEUDOS.items():
        (diretorio / nome).write_bytes(conteudo)


def _estado(
    capture_root: Path,
    bin_dir: Path,
    *sessoes: tuple[str, str, str],
) -> EstadoExecucao:
    dados: dict[str, object] = {
        "inicio_utc": "2026-12-23T20:41:24Z",
        "capture_root": str(capture_root),
        "bin_dir": str(bin_dir),
    }
    for nome, sessao, cliente_dir in sessoes:
        sufixo = nome.lower()
        dados[f"sessao_{sufixo}"] = sessao
        dados[f"cliente_dir_{sufixo}"] = cliente_dir
    return EstadoExecucao.model_validate(dados)


def _recuperador(
    tmp_path: Path,
    processos: ProcessosFalsos,
    captura: CapturaFalsa,
    relogio: RelogioFalso | None = None,
) -> Recuperador:
    originais_dir = tmp_path / "originais"
    _criar_originais(originais_dir)
    arquivos = ArquivosSistema()
    relogio_efetivo = relogio or RelogioFalso()
    return Recuperador(
        arquivos=arquivos,
        processos=processos,
        relogio=relogio_efetivo,
        captura=captura,
        originais_dir=originais_dir,
        relay=ControleRelaySistema(
            arquivos=arquivos,
            processos=processos,
            relogio=relogio_efetivo,
        ),
        hashes_originais=HASHES,
    )


def test_recupera_visibilidade_com_duas_sessoes(tmp_path: Path) -> None:
    capture_root = tmp_path / "sessoes"
    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    client_a = tmp_path / "client-a"
    client_b = tmp_path / "client-b"
    _criar_cliente(client_a, *CONTEUDOS)
    _criar_cliente(client_b, *CONTEUDOS)
    for nome in ("vis-a", "vis-b"):
        (capture_root / nome).mkdir(parents=True)
    processos = ProcessosFalsos()
    processos.por_nome = {"WYD": [100], "WYDLauncher": [101]}
    relogio = RelogioFalso()
    captura = CapturaFalsa()
    recuperador = _recuperador(tmp_path, processos, captura, relogio)
    estado = _estado(
        capture_root,
        bin_dir,
        ("A", "vis-a", str(client_a)),
        ("B", "vis-b", str(client_b)),
    )
    resultado = recuperador.executar(
        estado,
        bin_dir_padrao=bin_dir,
        relay_pidfile=tmp_path / "relay.pid",
    )
    assert resultado.ok
    assert resultado.relay_parado is False
    assert resultado.processos_restantes == 0
    assert [
        (item.nome, item.sessao, item.ok, item.arquivos_originais) for item in resultado.resultados
    ] == [
        ("A", "vis-a", True, True),
        ("B", "vis-b", True, True),
    ]
    assert processos.encerrados_nomes[:2] == ["WYD", "WYDLauncher"]
    assert processos.encerrados_nomes[2:] == [
        "wyd-capture-endpoint",
        "WYD",
        "WYDLauncher",
        "wyd-captura",
    ]
    assert relogio.dormidas == [0.5, 0.3]
    assert captura.chamadas == []
    for diretorio in (client_a, client_b):
        for nome, conteudo in CONTEUDOS.items():
            assert (diretorio / nome).read_bytes() == conteudo


def test_recupera_restart_com_ecap_e_relay(tmp_path: Path) -> None:
    capture_root = tmp_path / "sessoes"
    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    cli = bin_dir / "wyd-captura.exe"
    cli.write_text("cli", encoding="utf-8")
    sessao_dir = capture_root / "restart-a"
    sessao_dir.mkdir(parents=True)
    (sessao_dir / "cli-state.json").write_text(
        '{"pid": 555, "session_id": "restart-a", "client_sha256": "'
        + "a" * 64
        + '", "client_size": 1}',
        encoding="utf-8",
    )
    client_dir = tmp_path / "client"
    _criar_cliente(client_dir, *CONTEUDOS)
    processos = ProcessosFalsos()
    processos.vivos.add(555)
    processos.nomes[555] = "wyd-capture-endpoint"
    pidfile = tmp_path / "relay.pid"
    pidfile.write_text("777\n", encoding="utf-8")
    processos.vivos.add(777)
    processos.args[777] = "python3 -m wyd_automacao relay servir --listen-port 18290"
    captura = CapturaFalsa()
    captura.ao_parar = lambda _sessao, timeout: processos.encerrar(555) if timeout == 4.0 else None
    recuperador = _recuperador(tmp_path, processos, captura)
    estado = _estado(capture_root, bin_dir, ("A", "restart-a", str(client_dir)))
    resultado = recuperador.executar(
        estado,
        bin_dir_padrao=bin_dir,
        relay_pidfile=pidfile,
        parar_relay_em=True,
    )
    assert resultado.ok
    assert resultado.relay_parado
    assert resultado.processos_restantes == 0
    assert [chamada[3] for chamada in captura.chamadas] == [4.0, 10.0]
    assert captura.chamadas[0][2] == "restart-a"
    assert processos.encerrados == [555, 777]
    assert not pidfile.exists()


def test_ecap_permanece_vivo_e_e_encerrado_a_forca(tmp_path: Path) -> None:
    capture_root = tmp_path / "sessoes"
    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    (bin_dir / "wyd-captura.exe").write_text("cli", encoding="utf-8")
    sessao_dir = capture_root / "restart-a"
    sessao_dir.mkdir(parents=True)
    (sessao_dir / "cli-state.json").write_text(
        '{"pid": 555, "session_id": "restart-a", "client_sha256": "'
        + "a" * 64
        + '", "client_size": 1}',
        encoding="utf-8",
    )
    client_dir = tmp_path / "client"
    _criar_cliente(client_dir)
    processos = ProcessosFalsos()
    processos.vivos.add(555)
    processos.nomes[555] = "wyd-capture-endpoint"
    captura = CapturaFalsa()
    recuperador = _recuperador(tmp_path, processos, captura)
    estado = _estado(capture_root, bin_dir, ("A", "restart-a", str(client_dir)))
    resultado = recuperador.executar(
        estado,
        bin_dir_padrao=bin_dir,
        relay_pidfile=tmp_path / "relay.pid",
    )
    assert resultado.ok
    assert 555 in processos.encerrados


def test_recuperacao_ignora_ecap_com_nome_diferente_e_cli_state_invalido(
    tmp_path: Path,
) -> None:
    capture_root = tmp_path / "sessoes"
    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    (bin_dir / "wyd-captura.exe").write_text("cli", encoding="utf-8")
    sessao_invalida = capture_root / "restart-a"
    sessao_invalida.mkdir(parents=True)
    (sessao_invalida / "cli-state.json").write_text("{invalido", encoding="utf-8")
    sessao_outro_nome = capture_root / "restart-b"
    sessao_outro_nome.mkdir(parents=True)
    (sessao_outro_nome / "cli-state.json").write_text(
        '{"pid": 555, "session_id": "restart-b", "client_sha256": "'
        + "a" * 64
        + '", "client_size": 1}',
        encoding="utf-8",
    )
    client_dir = tmp_path / "client"
    _criar_cliente(client_dir)
    processos = ProcessosFalsos()
    processos.vivos.add(555)
    processos.nomes[555] = "outro-processo"
    recuperador = _recuperador(tmp_path, processos, CapturaFalsa())
    estado = _estado(
        capture_root,
        bin_dir,
        ("A", "restart-a", str(client_dir)),
        ("B", "restart-b", str(client_dir)),
    )
    resultado = recuperador.executar(
        estado,
        bin_dir_padrao=bin_dir,
        relay_pidfile=tmp_path / "relay.pid",
    )
    assert resultado.ok
    assert not processos.encerrados


def test_parada_do_relay_falha_e_preserva_estado(tmp_path: Path) -> None:
    capture_root = tmp_path / "sessoes"
    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    client_dir = tmp_path / "client"
    _criar_cliente(client_dir)
    pidfile = tmp_path / "relay.pid"
    pidfile.write_text("777\n", encoding="utf-8")
    processos = ProcessosFalsos()
    processos.vivos.add(777)
    processos.args[777] = "python3 -m wyd_automacao relay servir"
    processos.ignorar_encerrar.add(777)
    recuperador = _recuperador(tmp_path, processos, CapturaFalsa())
    estado = _estado(capture_root, bin_dir, ("A", "", str(client_dir)))
    resultado = recuperador.executar(
        estado,
        bin_dir_padrao=bin_dir,
        relay_pidfile=pidfile,
        parar_relay_em=True,
    )
    assert not resultado.relay_parado
    assert not resultado.ok
    assert pidfile.exists()


def test_processos_restantes_e_sessao_sem_cliente_falham(tmp_path: Path) -> None:
    capture_root = tmp_path / "sessoes"
    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    processos = ProcessosFalsos()
    processos.manter_restantes.add("WYD")
    recuperador = _recuperador(tmp_path, processos, CapturaFalsa())
    estado = _estado(
        capture_root,
        bin_dir,
        ("A", "sem-diretorio", ""),
    )
    resultado = recuperador.executar(
        estado,
        bin_dir_padrao=bin_dir,
        relay_pidfile=tmp_path / "relay.pid",
    )
    assert not resultado.ok
    assert resultado.processos_restantes == 1
    assert resultado.resultados[0].arquivos_originais is False


def test_sessao_sem_restauracao_possivel_falha(tmp_path: Path) -> None:
    capture_root = tmp_path / "sessoes"
    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    client_dir = tmp_path / "client"
    _criar_cliente(client_dir, *CONTEUDOS)
    originais_vazio = tmp_path / "vazio"
    originais_vazio.mkdir()
    processos = ProcessosFalsos()
    arquivos = ArquivosSistema()
    relogio = RelogioFalso()
    recuperador = Recuperador(
        arquivos=arquivos,
        processos=processos,
        relogio=relogio,
        captura=CapturaFalsa(),
        originais_dir=originais_vazio,
        relay=ControleRelaySistema(arquivos=arquivos, processos=processos, relogio=relogio),
        hashes_originais=HASHES,
    )
    estado = _estado(capture_root, bin_dir, ("A", "", str(client_dir)))
    resultado = recuperador.executar(
        estado,
        bin_dir_padrao=bin_dir,
        relay_pidfile=tmp_path / "relay.pid",
    )
    assert not resultado.ok
    assert resultado.resultados[0].ok is False


def test_estado_sem_sessoes_apenas_limpa_processos(tmp_path: Path) -> None:
    capture_root = tmp_path / "sessoes"
    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    processos = ProcessosFalsos()
    recuperador = _recuperador(tmp_path, processos, CapturaFalsa())
    estado = EstadoExecucao(
        inicio_utc="2026-12-23T20:41:24Z",
        capture_root=str(capture_root),
    )
    resultado = recuperador.executar(
        estado,
        bin_dir_padrao=bin_dir,
        relay_pidfile=tmp_path / "relay.pid",
    )
    assert resultado.ok
    assert resultado.resultados == ()
