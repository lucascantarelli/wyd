from pathlib import Path

p = Path("C:/Users/Canta/AppData/Local/Temp/wyd-7662-venv/Lib/site-packages/wyd_automacao/adaptadores/windows/entrada.py")
s = p.read_text(encoding="utf-8")
old = '''    def posicionar_cursor(self, x: int, y: int) -> None:
        largura = self._api.GetSystemMetrics(self._const.SM_CXSCREEN)
        altura = self._api.GetSystemMetrics(self._const.SM_CYSCREEN)
        absoluto_x = int(round(x * 65535 / max(1, largura - 1)))
        absoluto_y = int(round(y * 65535 / max(1, altura - 1)))
        self._api.mouse_event(
            self._const.MOUSEEVENTF_MOVE | self._const.MOUSEEVENTF_ABSOLUTE,
            absoluto_x,
            absoluto_y,
            0,
            0,
        )
'''
new = '''    def posicionar_cursor(self, x: int, y: int) -> None:
        self._api.SetCursorPos((x, y))
'''
assert old in s
p.write_text(s.replace(old, new, 1), encoding="utf-8")
print("entrada SetCursorPos patched")
