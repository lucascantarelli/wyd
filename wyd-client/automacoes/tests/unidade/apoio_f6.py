"""Dubles compartilhados pelos testes da F6 (sem Windows real)."""

from __future__ import annotations

import hashlib
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

from apoio_f5 import ImagemFalsa, JanelaFalsa, ProcessosFalsos

from wyd_automacao.dominio.login import Credenciais
from wyd_automacao.dominio.sessao import SessaoCaptura
from wyd_automacao.portas.janela import Retangulo

NOMES_CLIENTE = ("WYD.exe", "serverlist.bin", "sn.bin")
SHA_BRUTO = hashlib.sha256(b"bruto").hexdigest()
FICHA_COMPLETA = (
    "| Campo | Valor |\n"
    "| --- | --- |\n"
    "| Completa | true |\n"
    "| Motivo | stop |\n"
    "| client_changed | false |\n"
    "| Registros | 12 |\n"
    "| Bytes C2S | 100 |\n"
    "| Bytes S2C | 200 |\n"
    f"| SHA-256 do bruto | {SHA_BRUTO} |\n"
)


def preparar_cliente(client_dir: Path, originais_dir: Path | None = None) -> dict[str, str]:
    client_dir.mkdir(parents=True, exist_ok=True)
    hashes: dict[str, str] = {}
    for nome in NOMES_CLIENTE:
        conteudo = f"original-{nome}".encode()
        (client_dir / nome).write_bytes(conteudo)
        hashes[nome] = hashlib.sha256(conteudo).hexdigest()
        if originais_dir is not None:
            originais_dir.mkdir(parents=True, exist_ok=True)
            (originais_dir / nome).write_bytes(conteudo)
    (client_dir / "WYDLauncher.exe").write_bytes(b"launcher")
    return hashes


def preparar_bin(bin_dir: Path) -> None:
    bin_dir.mkdir(parents=True, exist_ok=True)
    for nome in ("wyd-captura.exe", "wyd-capture-endpoint.exe"):
        (bin_dir / nome).write_bytes(b"bin")


def imagem_teclado_pin() -> ImagemFalsa:
    imagem = ImagemFalsa(800, 600)
    for indice, digito in enumerate("12345"):
        imagem.desenhar_digito(digito, 280 + indice * 30, 290)
    for indice, digito in enumerate("67890"):
        imagem.desenhar_digito(digito, 280 + indice * 30, 335)
    return imagem


class CredenciaisFalsas:
    def __init__(self, credenciais: Credenciais | None = None) -> None:
        self.credenciais = credenciais or Credenciais(
            usuario="conta", senha="segredo", pin="123678"
        )
        self.chamadas = 0

    def obter(self) -> Credenciais:
        self.chamadas += 1
        return self.credenciais


class LogServidorFalso:
    def __init__(self) -> None:
        self.linhas_lista: list[str] = []

    def linhas(self) -> tuple[str, ...]:
        return tuple(self.linhas_lista)

    def adicionar(self, *linhas: str) -> None:
        self.linhas_lista.extend(linhas)


class CapturaFalsa:
    def __init__(self, *, criar_captura: bool = False, ficha: str = "") -> None:
        self.iniciados: list[dict[str, object]] = []
        self.marcas: list[tuple[str, str]] = []
        self.paradas: list[tuple[str, float]] = []
        self.verificacoes: list[tuple[str, float]] = []
        self.restauracoes: list[tuple[str, float]] = []
        self.finalizados: list[str] = []
        self.criar_captura = criar_captura
        self.ficha = ficha
        self.ao_parar: Callable[[], None] | None = None
        self.ao_restaurar: Callable[[], None] | None = None

    def iniciar(
        self,
        *,
        session_id: str,
        scenario: str,
        client_dir: Path,
        capture_root: Path,
        bin_dir: Path,
        logs_dir: Path,
        operator: str = "Automacao Dev",
        **extras: object,
    ) -> SessaoCaptura:
        self.iniciados.append(
            {
                "session_id": session_id,
                "scenario": scenario,
                "client_dir": client_dir,
                "capture_root": capture_root,
                "bin_dir": bin_dir,
                "logs_dir": logs_dir,
                "operator": operator,
                **extras,
            }
        )
        session_dir = capture_root / session_id
        session_dir.mkdir(parents=True, exist_ok=True)
        return SessaoCaptura(
            session_id=session_id,
            session_dir=str(session_dir),
            capture_root=str(capture_root),
        )

    def marcar(self, sessao: SessaoCaptura, nome: str, *, bin_dir: Path) -> None:
        _ = bin_dir
        self.marcas.append((sessao.session_id, nome))

    def _arquivar(self, sessao: str, capture_root: Path) -> None:
        if not self.criar_captura:
            return
        session_dir = capture_root / sessao
        session_dir.mkdir(parents=True, exist_ok=True)
        (session_dir / "capture.wydcap").write_bytes(b"cap")
        if self.ficha:
            (session_dir / "ficha.md").write_text(self.ficha, encoding="utf-8")

    def parar(
        self,
        executavel: Path,
        capture_root: Path,
        sessao: str,
        timeout_segundos: float,
    ) -> int:
        _ = executavel
        self.paradas.append((sessao, timeout_segundos))
        self._arquivar(sessao, capture_root)
        if self.ao_parar is not None:
            self.ao_parar()
        return 0

    def verificar(
        self,
        executavel: Path,
        capture_root: Path,
        sessao: str,
        timeout_segundos: float,
    ) -> int:
        _ = (executavel, capture_root)
        self.verificacoes.append((sessao, timeout_segundos))
        return 0

    def restaurar(
        self,
        executavel: Path,
        capture_root: Path,
        sessao: str,
        timeout_segundos: float,
    ) -> int:
        _ = (executavel, capture_root)
        self.restauracoes.append((sessao, timeout_segundos))
        if self.ao_restaurar is not None:
            self.ao_restaurar()
        return 0

    def finalizar_inicio(self, sessao: SessaoCaptura) -> None:
        self.finalizados.append(sessao.session_id)


class OcrFalso:
    def __init__(self, texto: str = "") -> None:
        self.texto = texto
        self.chamadas: list[Path] = []

    def ler_linhas(self, caminho_png: Path) -> tuple[str, ...]:
        self.chamadas.append(caminho_png)
        return (self.texto,) if self.texto else ()


class ProcessosComEncerrar(ProcessosFalsos):
    def __init__(self) -> None:
        super().__init__()
        self.encerrados_com_arvore: list[int] = []
        self.encerrados_sem_arvore: list[int] = []

    def _remover(self, pid: int) -> None:
        for nome in list(self.por_nome):
            if pid in self.por_nome[nome]:
                self.por_nome[nome].remove(pid)

    def encerrar(self, pid: int) -> None:
        self.encerrados_com_arvore.append(pid)
        self._remover(pid)

    def encerrar_sem_arvore(self, pid: int) -> None:
        self.encerrados_sem_arvore.append(pid)
        self._remover(pid)

    def encerrar_por_nome(self, nome: str) -> None:
        self.por_nome.pop(nome, None)


class ProcessosAlteradores(ProcessosFalsos):
    """Altera o WYD.exe na primeira consulta, simulando troca durante a sombra."""

    def __init__(self, caminho: Path) -> None:
        super().__init__()
        self._caminho = caminho
        self._alterou = False

    def pids_por_nome(self, nome: str) -> tuple[int, ...]:
        if nome == "WYD" and not self._alterou:
            self._alterou = True
            self._caminho.write_bytes(b"modificado")
        return super().pids_por_nome(nome)


class JanelaQuebrada(JanelaFalsa):
    def area_cliente(self, handle: int) -> Retangulo:
        _ = handle
        raise RuntimeError("area indisponivel")


@dataclass(frozen=True, slots=True)
class CenarioCaptura:
    """Diretorios e hashes sinteticos de uma sessao de captura em teste."""

    raiz: Path
    client_dir: Path
    originais_dir: Path
    bin_dir: Path
    capture_root: Path
    logs_dir: Path
    hashes: dict[str, str]


def cenario_captura(raiz: Path, *, com_bin: bool = True) -> CenarioCaptura:
    client_dir = raiz / "client"
    originais_dir = raiz / "originais"
    bin_dir = raiz / "bin"
    capture_root = raiz / "capturas"
    logs_dir = raiz / "logs"
    capture_root.mkdir(parents=True, exist_ok=True)
    logs_dir.mkdir(parents=True, exist_ok=True)
    hashes = preparar_cliente(client_dir, originais_dir)
    if com_bin:
        preparar_bin(bin_dir)
    return CenarioCaptura(
        raiz=raiz,
        client_dir=client_dir,
        originais_dir=originais_dir,
        bin_dir=bin_dir,
        capture_root=capture_root,
        logs_dir=logs_dir,
        hashes=hashes,
    )
