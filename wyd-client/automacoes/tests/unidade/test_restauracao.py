import hashlib
from pathlib import Path

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.aplicacao.restauracao import ESPERA_RESTAURACAO, RestauradorCliente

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


class ArquivosComFalhaNoMover(ArquivosSistema):
    def __init__(self) -> None:
        self.tentativas = 0

    def mover(self, origem: Path, destino: Path) -> None:
        self.tentativas += 1
        if self.tentativas == 1:
            raise OSError("arquivo em uso")
        super().mover(origem, destino)


def _criar_originais(diretorio: Path) -> None:
    diretorio.mkdir(parents=True, exist_ok=True)
    for nome, conteudo in CONTEUDOS.items():
        (diretorio / nome).write_bytes(conteudo)


def _criar_cliente(diretorio: Path, *nomes_corrompidos: str) -> None:
    diretorio.mkdir(parents=True, exist_ok=True)
    for nome in nomes_corrompidos:
        (diretorio / nome).write_bytes(b"alterado")


def test_restaura_do_backup_persistente(tmp_path: Path) -> None:
    client_dir = tmp_path / "client"
    originais_dir = tmp_path / "originais"
    _criar_cliente(client_dir, *CONTEUDOS)
    _criar_originais(originais_dir)
    relogio = RelogioFalso()
    restaurador = RestauradorCliente(ArquivosSistema(), originais_dir, relogio, HASHES)
    estado = restaurador.estado(client_dir)
    assert not estado.ok
    resultado = restaurador.restaurar(client_dir)
    assert resultado.ok
    assert resultado.wyd_original and resultado.serverlist_original and resultado.sn_original
    for nome, conteudo in CONTEUDOS.items():
        assert (client_dir / nome).read_bytes() == conteudo
    assert relogio.dormidas == []


def test_restaura_backup_do_launcher_e_remove_apos_sucesso(tmp_path: Path) -> None:
    client_dir = tmp_path / "client"
    originais_dir = tmp_path / "originais"
    _criar_cliente(client_dir, "WYD.exe", "serverlist.bin")
    (client_dir / "sn.bin").write_bytes(CONTEUDOS["sn.bin"])
    (client_dir / "WYD.exe.original-wydlauncher").write_bytes(CONTEUDOS["WYD.exe"])
    originais_dir.mkdir()
    (originais_dir / "serverlist.bin").write_bytes(CONTEUDOS["serverlist.bin"])
    relogio = RelogioFalso()
    restaurador = RestauradorCliente(ArquivosSistema(), originais_dir, relogio, HASHES)
    resultado = restaurador.restaurar(client_dir)
    assert resultado.ok
    assert not (client_dir / "WYD.exe.original-wydlauncher").exists()


def test_restaura_por_sessao_e_capture_root(tmp_path: Path) -> None:
    client_dir = tmp_path / "client"
    originais_dir = tmp_path / "originais"
    capture_root = tmp_path / "sessoes"
    sessao = capture_root / "sessao-a"
    outra = capture_root / "sessao-b"
    _criar_cliente(client_dir)
    (client_dir / "WYD.exe").write_bytes(CONTEUDOS["WYD.exe"])
    (sessao / "originais").mkdir(parents=True)
    (sessao / "originais" / "serverlist.bin").write_bytes(CONTEUDOS["serverlist.bin"])
    (outra / "originais").mkdir(parents=True)
    (outra / "originais" / "sn.bin").write_bytes(CONTEUDOS["sn.bin"])
    originais_dir.mkdir()
    restaurador = RestauradorCliente(ArquivosSistema(), originais_dir, RelogioFalso(), HASHES)
    resultado = restaurador.restaurar(client_dir, session_dir=sessao, capture_root=capture_root)
    assert resultado.ok
    assert (client_dir / "serverlist.bin").read_bytes() == CONTEUDOS["serverlist.bin"]
    assert (client_dir / "sn.bin").read_bytes() == CONTEUDOS["sn.bin"]


def test_ignora_fonte_com_hash_errado_e_falha(tmp_path: Path) -> None:
    client_dir = tmp_path / "client"
    originais_dir = tmp_path / "originais"
    _criar_cliente(client_dir, *CONTEUDOS)
    originais_dir.mkdir()
    for nome in CONTEUDOS:
        (originais_dir / nome).write_bytes(b"backup corrompido")
    relogio = RelogioFalso()
    restaurador = RestauradorCliente(ArquivosSistema(), originais_dir, relogio, HASHES)
    resultado = restaurador.restaurar(client_dir)
    assert not resultado.ok
    assert not resultado.wyd_original
    assert relogio.dormidas == []
    assert not restaurador.restaurar_arquivo(client_dir, "WYD.exe", [originais_dir / "x"])


def test_repos_arquivo_ja_original_nao_copia(tmp_path: Path) -> None:
    client_dir = tmp_path / "client"
    _criar_cliente(client_dir)
    (client_dir / "WYD.exe").write_bytes(CONTEUDOS["WYD.exe"])
    restaurador = RestauradorCliente(
        ArquivosSistema(), tmp_path / "originais", RelogioFalso(), HASHES
    )
    assert restaurador.restaurar_arquivo(client_dir, "WYD.exe")


def test_tenta_de_novo_quando_mover_falha(tmp_path: Path) -> None:
    client_dir = tmp_path / "client"
    originais_dir = tmp_path / "originais"
    _criar_cliente(client_dir, "serverlist.bin")
    _criar_originais(originais_dir)
    (originais_dir / "WYD.exe").unlink()
    (originais_dir / "sn.bin").unlink()
    (client_dir / "WYD.exe").write_bytes(CONTEUDOS["WYD.exe"])
    (client_dir / "sn.bin").write_bytes(CONTEUDOS["sn.bin"])
    arquivos = ArquivosComFalhaNoMover()
    relogio = RelogioFalso()
    restaurador = RestauradorCliente(arquivos, originais_dir, relogio, HASHES)
    assert restaurador.restaurar_arquivo(client_dir, "serverlist.bin")
    assert arquivos.tentativas == 2
    assert relogio.dormidas == [ESPERA_RESTAURACAO]
    assert not (client_dir / "serverlist.bin.recuperacao.tmp").exists()


def test_capture_root_inexistente_e_ignorado(tmp_path: Path) -> None:
    client_dir = tmp_path / "client"
    originais_dir = tmp_path / "originais"
    _criar_originais(client_dir)
    originais_dir.mkdir()
    restaurador = RestauradorCliente(ArquivosSistema(), originais_dir, RelogioFalso(), HASHES)
    resultado = restaurador.restaurar(client_dir, capture_root=tmp_path / "nao-existe")
    assert resultado.ok
