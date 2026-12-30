"""Adaptador de janela via pywin32 (foco, area do cliente e descoberta)."""

from __future__ import annotations

import ctypes
import importlib
from typing import Any, Protocol

from wyd_automacao.portas.janela import Retangulo


class _BackendJanela(Protocol):
    def principal(self, pid: int) -> int | None: ...

    def existe(self, handle: int) -> bool: ...

    def focar(self, handle: int) -> None: ...

    def area_cliente(self, handle: int) -> Retangulo: ...

    def fechar(self, handle: int) -> None: ...


def _importar(nome: str) -> Any:
    try:
        return importlib.import_module(nome)
    except ImportError as exc:
        raise RuntimeError("pywin32 ausente; instale o extra windows") from exc


def _habilitar_dpi() -> None:
    try:
        windll = ctypes.windll  # type: ignore[attr-defined]
    except AttributeError:
        return
    try:
        windll.shcore.SetProcessDpiAwareness(2)
    except AttributeError, OSError:
        try:
            windll.user32.SetProcessDPIAware()
        except AttributeError, OSError:
            return


class _BackendJanelaWin32:
    def __init__(self) -> None:
        self._gui: Any = _importar("win32gui")
        self._processo: Any = _importar("win32process")
        self._const: Any = _importar("win32con")
        _habilitar_dpi()

    def principal(self, pid: int) -> int | None:
        if pid <= 0:
            return None
        encontradas: list[int] = []

        def visitar(handle: int, _extra: object) -> bool:
            if not self._gui.IsWindowVisible(handle):
                return True
            try:
                _thread, pid_janela = self._processo.GetWindowThreadProcessId(handle)
            except Exception:
                return True
            if pid_janela != pid:
                return True
            if self._gui.GetWindow(handle, self._const.GW_OWNER) != 0:
                return True
            encontradas.append(handle)
            return False

        try:
            self._gui.EnumWindows(visitar, None)
        except Exception:
            return None
        return encontradas[0] if encontradas else None

    def existe(self, handle: int) -> bool:
        if handle <= 0:
            return False
        return bool(self._gui.IsWindow(handle))

    def focar(self, handle: int) -> None:
        user32 = ctypes.windll.user32  # type: ignore[attr-defined]
        self._gui.ShowWindow(handle, self._const.SW_RESTORE)
        frente = self._gui.GetForegroundWindow()
        atual = ctypes.windll.kernel32.GetCurrentThreadId()  # type: ignore[attr-defined]
        alvo_tid, _ = self._processo.GetWindowThreadProcessId(handle)
        frente_tid = (
            self._processo.GetWindowThreadProcessId(frente)[0] if frente else 0
        )
        presos: list[int] = []
        for tid in (frente_tid, alvo_tid):
            if (
                tid
                and tid != atual
                and tid not in presos
                and user32.AttachThreadInput(atual, tid, True)
            ):
                presos.append(tid)
        try:
            self._gui.BringWindowToTop(handle)
            self._gui.SetForegroundWindow(handle)
            user32.SetFocus(handle)
            if self._gui.GetForegroundWindow() != handle:
                user32.SwitchToThisWindow(handle, True)
        finally:
            for tid in presos:
                user32.AttachThreadInput(atual, tid, False)

    def area_cliente(self, handle: int) -> Retangulo:
        esquerda, topo, direita, base = self._gui.GetClientRect(handle)
        x, y = self._gui.ClientToScreen(handle, (0, 0))
        return Retangulo(
            x=int(x),
            y=int(y),
            largura=int(direita - esquerda),
            altura=int(base - topo),
        )

    def fechar(self, handle: int) -> None:
        self._gui.PostMessage(handle, self._const.WM_CLOSE, 0, 0)


class JanelaWindows:
    """Implementa `Janela` com Win32; o backend pode ser injetado em testes."""

    def __init__(self, backend: _BackendJanela | None = None) -> None:
        self._backend = backend

    def _efetivo(self) -> _BackendJanela:
        if self._backend is None:
            self._backend = _BackendJanelaWin32()
        return self._backend

    def principal(self, pid: int) -> int | None:
        return self._efetivo().principal(pid)

    def existe(self, handle: int) -> bool:
        return self._efetivo().existe(handle)

    def focar(self, handle: int) -> None:
        self._efetivo().focar(handle)

    def area_cliente(self, handle: int) -> Retangulo:
        return self._efetivo().area_cliente(handle)

    def fechar(self, handle: int) -> None:
        self._efetivo().fechar(handle)
