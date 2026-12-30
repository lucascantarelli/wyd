"""Dubles compartilhados pelos testes da F5 (sem Windows real)."""

from __future__ import annotations

from collections.abc import Callable, Mapping
from pathlib import Path

from wyd_automacao.dominio.pin_tela import GLIFOS_PIN
from wyd_automacao.portas.janela import Retangulo

_ASSINATURAS = {digito: assinatura for assinatura, digito in GLIFOS_PIN.items()}


class RelogioFalso:
    def __init__(self) -> None:
        self.dormidas: list[float] = []
        self.tempo = 0.0

    def dormir(self, segundos: float) -> None:
        self.dormidas.append(segundos)
        self.tempo += segundos

    def agora_utc(self) -> str:
        return "2026-12-24T12:00:00.000Z"


class ImagemFalsa:
    def __init__(
        self,
        largura: int,
        altura: int,
        cor: tuple[int, int, int] = (0, 0, 0),
    ) -> None:
        self._largura = largura
        self._altura = altura
        self._pixels = [[cor for _ in range(largura)] for _ in range(altura)]

    @property
    def largura(self) -> int:
        return self._largura

    @property
    def altura(self) -> int:
        return self._altura

    def pixel(self, x: int, y: int) -> tuple[int, int, int]:
        return self._pixels[y][x]

    def definir(self, x: int, y: int, cor: tuple[int, int, int]) -> None:
        self._pixels[y][x] = cor

    def bloco(self, x: int, y: int, largura: int, altura: int, cor: tuple[int, int, int]) -> None:
        for py in range(y, y + altura):
            for px in range(x, x + largura):
                self._pixels[py][px] = cor

    def desenhar_digito(self, digito: str, x: int, y: int) -> None:
        linhas = _ASSINATURAS[digito].split("/")
        for dy, linha in enumerate(linhas):
            for dx, caractere in enumerate(linha):
                if caractere == "#":
                    self._pixels[y + dy][x + dx] = (255, 255, 255)


class JanelaFalsa:
    def __init__(self) -> None:
        self.retangulo = Retangulo(x=3, y=26, largura=800, altura=600)
        self.principais: dict[int, int] = {}
        self.focos: list[int] = []
        self.fechadas: list[int] = []
        self.existentes: set[int] = set()

    def principal(self, pid: int) -> int | None:
        return self.principais.get(pid)

    def existe(self, handle: int) -> bool:
        return handle in self.existentes or handle in self.principais.values()

    def focar(self, handle: int) -> None:
        self.focos.append(handle)

    def area_cliente(self, handle: int) -> Retangulo:
        _ = handle
        return self.retangulo

    def fechar(self, handle: int) -> None:
        self.fechadas.append(handle)


class EntradaFalsa:
    def __init__(self, ao_clicar: Callable[[int, int], None] | None = None) -> None:
        self.cliques: list[tuple[int, int]] = []
        self.textos: list[str] = []
        self.teclas: list[tuple[str, int]] = []
        self._ao_clicar = ao_clicar

    def clicar(self, x: int, y: int) -> None:
        self.cliques.append((x, y))
        if self._ao_clicar is not None:
            self._ao_clicar(x, y)

    def enviar_texto(self, texto: str) -> None:
        self.textos.append(texto)

    def tecla(self, nome: str, repeticoes: int = 1) -> None:
        self.teclas.append((nome, repeticoes))


class TelaFalsa:
    def __init__(
        self,
        imagem: ImagemFalsa | None = None,
        ao_capturar: Callable[[int, int, int, int], ImagemFalsa] | None = None,
        *,
        gravar: bool = False,
    ) -> None:
        self.imagem = imagem or ImagemFalsa(800, 600)
        self.ao_capturar = ao_capturar
        self.regioes: list[tuple[int, int, int, int]] = []
        self.salvos: list[tuple[Path, int]] = []
        self._gravar = gravar

    def capturar_tela(self) -> ImagemFalsa:
        return self.imagem

    def capturar_regiao(self, x: int, y: int, largura: int, altura: int) -> ImagemFalsa:
        self.regioes.append((x, y, largura, altura))
        if self.ao_capturar is not None:
            return self.ao_capturar(x, y, largura, altura)
        return ImagemFalsa(largura, altura)

    def salvar(self, imagem: ImagemFalsa, caminho: Path, *, escala: int = 1) -> Path:
        self.salvos.append((caminho, escala))
        if self._gravar:
            caminho.parent.mkdir(parents=True, exist_ok=True)
            caminho.write_bytes(b"png")
        return caminho

    def escala_de(self, caminho: Path) -> int:
        for salvo, escala in reversed(self.salvos):
            if salvo == caminho:
                return escala
        raise AssertionError(f"escala nao registrada: {caminho}")


class ProcessosFalsos:
    def __init__(self) -> None:
        self.por_nome: dict[str, list[int]] = {}
        self.iniciados: list[tuple[Path, Path]] = []
        self.ambientes_iniciados: list[tuple[Path, Mapping[str, str] | None]] = []
        self.proximo_pid = 101

    def iniciar(
        self,
        executavel: Path,
        diretorio: Path,
        *,
        ambiente: Mapping[str, str] | None = None,
    ) -> int:
        self.iniciados.append((executavel, diretorio))
        self.ambientes_iniciados.append((executavel, ambiente))
        pid = self.proximo_pid
        self.proximo_pid += 1
        self.por_nome.setdefault(executavel.stem, []).append(pid)
        return pid

    def vivo(self, pid: int) -> bool:
        return any(pid in pids for pids in self.por_nome.values())

    def nome(self, pid: int) -> str | None:
        for nome, pids in self.por_nome.items():
            if pid in pids:
                return nome
        return None

    def argumentos(self, pid: int) -> str | None:
        _ = pid
        return None

    def pids_por_nome(self, nome: str) -> tuple[int, ...]:
        return tuple(self.por_nome.get(nome, ()))

    def encerrar(self, pid: int) -> None:
        _ = pid

    def encerrar_sem_arvore(self, pid: int) -> None:
        _ = pid

    def encerrar_por_nome(self, nome: str) -> None:
        _ = nome
