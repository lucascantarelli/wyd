from pathlib import Path

p = Path("C:/Users/Canta/AppData/Local/Temp/wyd-7662-venv/Lib/site-packages/wyd_automacao/adaptadores/captura.py")
s = p.read_text(encoding="utf-8")
old = '''    def _health_ok(self) -> bool:
        codigo, corpo = _sem_proxy(self._health_url, timeout=3.0)
        if codigo != 200:
            return False
        try:
            dados = json.loads(corpo)
        except ValueError:
            return False
        return isinstance(dados, dict) and (dados.get("ok") is True or dados.get("pronto") is True)
'''
new = '''    def _health_ok(self) -> bool:
        for tentativa in range(10):
            codigo, corpo = _sem_proxy(self._health_url, timeout=3.0)
            if codigo == 200:
                try:
                    dados = json.loads(corpo)
                except ValueError:
                    dados = None
                if isinstance(dados, dict) and (dados.get("ok") is True or dados.get("pronto") is True):
                    return True
            time.sleep(0.5)
        return False
'''
assert old in s
p.write_text(s.replace(old, new, 1), encoding="utf-8")
print("captura health retry patched")
