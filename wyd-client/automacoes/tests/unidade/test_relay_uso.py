from pathlib import Path

from wyd_automacao.adaptadores.arquivo import ArquivosSistema
from wyd_automacao.aplicacao.relay import (
    consultar_pidfile,
    escrever_pidfile,
    ler_pid,
    parar_relay,
    remover_pidfile,
    verificar_pidfile,
)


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
        self.args: dict[int, str | None] = {}
        self.encerrados: list[int] = []
        self.ignorar_encerrar = False

    def vivo(self, pid: int) -> bool:
        return pid in self.vivos

    def nome(self, pid: int) -> str | None:
        return "relay" if pid in self.vivos else None

    def argumentos(self, pid: int) -> str | None:
        return self.args.get(pid)

    def pids_por_nome(self, nome: str) -> tuple[int, ...]:
        _ = nome
        return ()

    def encerrar(self, pid: int) -> None:
        self.encerrados.append(pid)
        if not self.ignorar_encerrar:
            self.vivos.discard(pid)

    def encerrar_por_nome(self, nome: str) -> None:
        _ = nome


def test_ler_pid_valida_arquivo_e_conteudo(tmp_path: Path) -> None:
    arquivos = ArquivosSistema()
    pidfile = tmp_path / "relay.pid"
    assert ler_pid(arquivos, pidfile) is None
    pidfile.write_text("", encoding="utf-8")
    assert ler_pid(arquivos, pidfile) is None
    pidfile.write_text("abc\n", encoding="utf-8")
    assert ler_pid(arquivos, pidfile) is None
    pidfile.write_text("0\n", encoding="utf-8")
    assert ler_pid(arquivos, pidfile) is None
    pidfile.write_text("123\nlixo\n", encoding="utf-8")
    assert ler_pid(arquivos, pidfile) == 123


def test_escrever_e_remover_pidfile(tmp_path: Path) -> None:
    arquivos = ArquivosSistema()
    pidfile = tmp_path / "sub" / "relay.pid"
    escrever_pidfile(pidfile, 42, arquivos=arquivos)
    assert pidfile.read_text(encoding="utf-8") == "42\n"
    remover_pidfile(pidfile, 7, arquivos=arquivos)
    assert pidfile.exists()
    remover_pidfile(pidfile, 42, arquivos=arquivos)
    assert not pidfile.exists()
    remover_pidfile(pidfile, 42, arquivos=arquivos)


def test_parar_relay_quando_ausente_ou_pid_vencido(tmp_path: Path) -> None:
    arquivos = ArquivosSistema()
    relogio = RelogioFalso()
    processos = ProcessosFalsos()
    pidfile = tmp_path / "relay.pid"
    assert parar_relay(pidfile, arquivos=arquivos, processos=processos, relogio=relogio)
    pidfile.write_text("invalido", encoding="utf-8")
    assert parar_relay(pidfile, arquivos=arquivos, processos=processos, relogio=relogio)
    assert not pidfile.exists()
    pidfile.write_text("99\n", encoding="utf-8")
    assert parar_relay(pidfile, arquivos=arquivos, processos=processos, relogio=relogio)
    assert not pidfile.exists()
    assert processos.encerrados == []


def test_parar_relay_ignora_processo_que_nao_e_relay(tmp_path: Path) -> None:
    arquivos = ArquivosSistema()
    processos = ProcessosFalsos()
    processos.vivos.add(99)
    processos.args[99] = "python3 outro_script.py"
    pidfile = tmp_path / "relay.pid"
    pidfile.write_text("99\n", encoding="utf-8")
    assert parar_relay(
        pidfile,
        arquivos=arquivos,
        processos=processos,
        relogio=RelogioFalso(),
    )
    assert processos.encerrados == []
    assert not pidfile.exists()


def test_parar_relay_encerra_e_remove_pidfile(tmp_path: Path) -> None:
    arquivos = ArquivosSistema()
    processos = ProcessosFalsos()
    processos.vivos.add(99)
    processos.args[99] = "python3 -m wyd_automacao relay servir --listen-port 18290"
    relogio = RelogioFalso()
    pidfile = tmp_path / "relay.pid"
    pidfile.write_text("99\n", encoding="utf-8")
    assert parar_relay(pidfile, arquivos=arquivos, processos=processos, relogio=relogio)
    assert processos.encerrados == [99]
    assert relogio.dormidas == [0.3]
    assert not pidfile.exists()


def test_parar_relay_aguarda_saida_lenta(tmp_path: Path) -> None:
    arquivos = ArquivosSistema()
    processos = ProcessosFalsos()
    processos.vivos.add(99)
    processos.args[99] = "python -m wyd_automacao relay servir"
    processos.ignorar_encerrar = True

    class RelogioLento(RelogioFalso):
        def dormir(self, segundos: float) -> None:
            super().dormir(segundos)
            if len(self.dormidas) == 2:
                processos.vivos.discard(99)

    relogio = RelogioLento()
    pidfile = tmp_path / "relay.pid"
    pidfile.write_text("99\n", encoding="utf-8")
    assert parar_relay(pidfile, arquivos=arquivos, processos=processos, relogio=relogio)
    assert relogio.dormidas == [0.3, 0.3]
    assert not pidfile.exists()


def test_parar_relay_falha_mantem_pidfile(tmp_path: Path) -> None:
    arquivos = ArquivosSistema()
    processos = ProcessosFalsos()
    processos.vivos.add(99)
    processos.args[99] = "python -m wyd_automacao relay servir"
    processos.ignorar_encerrar = True
    relogio = RelogioFalso()
    pidfile = tmp_path / "relay.pid"
    pidfile.write_text("99\n", encoding="utf-8")
    assert not parar_relay(
        pidfile,
        arquivos=arquivos,
        processos=processos,
        relogio=relogio,
    )
    assert relogio.dormidas == [0.3] * 10
    assert pidfile.exists()


def test_parar_relay_sem_argumentos_confia_no_pidfile(tmp_path: Path) -> None:
    arquivos = ArquivosSistema()
    processos = ProcessosFalsos()
    processos.vivos.add(99)
    processos.args[99] = None
    pidfile = tmp_path / "relay.pid"
    pidfile.write_text("99\n", encoding="utf-8")
    assert parar_relay(
        pidfile,
        arquivos=arquivos,
        processos=processos,
        relogio=RelogioFalso(),
    )
    assert processos.encerrados == [99]


def test_verificar_e_consultar_pidfile(tmp_path: Path) -> None:
    arquivos = ArquivosSistema()
    processos = ProcessosFalsos()
    pidfile = tmp_path / "relay.pid"
    assert verificar_pidfile(pidfile, arquivos=arquivos, processos=processos) is None
    pidfile.write_text("descarta\n", encoding="utf-8")
    assert verificar_pidfile(pidfile, arquivos=arquivos, processos=processos) is None
    assert not pidfile.exists()
    pidfile.write_text("77\n", encoding="utf-8")
    processos.vivos.add(77)
    processos.args[77] = "python -m wyd_automacao relay servir"
    assert verificar_pidfile(pidfile, arquivos=arquivos, processos=processos) == 77
    status = consultar_pidfile(pidfile, arquivos=arquivos, processos=processos)
    assert (status.presente, status.pid, status.vivo) == (True, 77, True)
    ausente = consultar_pidfile(tmp_path / "outro.pid", arquivos=arquivos, processos=processos)
    assert (ausente.presente, ausente.pid, ausente.vivo) == (False, None, False)
    processos.vivos.clear()
    assert verificar_pidfile(pidfile, arquivos=arquivos, processos=processos) is None
    assert not pidfile.exists()
