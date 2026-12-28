from pathlib import Path

p = Path("C:/Users/Canta/AppData/Local/Temp/wyd-7662-venv/Lib/site-packages/wyd_automacao/adaptadores/relay.py")
s = p.read_text(encoding="utf-8")
old = '''                        self.emitir("C2S prefixo INITCODE 4B=" + bytes(buf[:4]).hex())
                        del buf[:4]
'''
new = '''                        self.emitir("C2S prefixo INITCODE 4B=" + bytes(buf[:4]).hex())
                        prefixo = bytes(buf[:4])
                        async with trava:
                            destino.write(prefixo)
                            await destino.drain()
                        del buf[:4]
'''
if new not in s:
    assert old in s
    s = s.replace(old, new, 1)
    p.write_text(s, encoding="utf-8")
    print("initcode fix applied")
else:
    print("initcode fix already present")
