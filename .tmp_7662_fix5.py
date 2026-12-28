from pathlib import Path

p = Path("C:/Users/Canta/AppData/Local/Temp/wyd-7662-venv/Lib/site-packages/wyd_automacao/aplicacao/fluxo_canal.py")
s = p.read_text(encoding="utf-8")
start = s.index("    for tentativa in range(1):\n        focar(janela, cron, handle)\n        clicar_cliente(janela, entrada, handle, modelo_x, 404)")
end = s.index("    if not linha:\n        salvar_tela(", start)
new = '''    import time as _time
    import win32api as _wapi
    import win32con as _wcon

    def _raw_click(sx: int, sy: int) -> None:
        _wapi.SetCursorPos((sx, sy))
        _time.sleep(0.3)
        print("RAWPOS", _wapi.GetCursorPos(), "ALVO", (sx, sy), flush=True)
        _wapi.mouse_event(_wcon.MOUSEEVENTF_LEFTDOWN, 0, 0, 0, 0)
        _time.sleep(0.12)
        _wapi.mouse_event(_wcon.MOUSEEVENTF_LEFTUP, 0, 0, 0, 0)
        _time.sleep(0.3)

    def _salvar_diag(nome: str) -> None:
        try:
            from wyd_automacao.aplicacao.fluxo_canal import salvar_tela as _st
            _st(tela=tela, janela=janela, relogio=cron, handle=handle, ev_dir=ev_dir, nome=nome, salvar=salvar, arquivos=arquivos)
        except Exception as exc:
            print("DIAG_ERR", exc, flush=True)

    def _tentar(nome: str, acao) -> bool:
        nonlocal linha
        print("DIAG", nome, flush=True)
        acao()
        espera = esperar_log(ler_log=ler_log, desde=cursor, padrao=padrao, timeout_s=2.0, relogio=cron)
        if espera.ok:
            linha = espera.achadas[-1]
            return True
        return False

    focar(janela, cron, handle)
    clicar_cliente(janela, entrada, handle, modelo_x, 404)
    cron.dormir(1.0)
    area = janela.area_cliente(handle)
    print("AREA", area, flush=True)
    _salvar_diag("diag-painel-aberto")
    acoes = [
        ("raw_centro", lambda: _raw_click(area.x + 564, area.y + 393)),
        ("voltar", lambda: _raw_click(area.x + 692, area.y + 388)),
    ]
    for nome, acao in acoes:
        if _tentar(nome, acao):
            break
        if nome == "raw_centro":
            _salvar_diag("diag-apos-centro")
        elif nome == "voltar":
            _salvar_diag("diag-apos-voltar")
    if not linha:
        # Reabre o painel se Voltar fechou e testa com mouse_event normal.
        clicar_cliente(janela, entrada, handle, modelo_x, 404)
        cron.dormir(1.0)
        for nome, px, py in (("reabre_centro", 564, 393), ("reabre_cima", 564, 385)):
            if _tentar(nome, lambda px=px, py=py: _raw_click(area.x + px, area.y + py)):
                break
        if not linha:
            _salvar_diag("diag-final")
'''
s = s[:start] + new + s[end:]
p.write_text(s, encoding="utf-8")
print("fluxo_canal patched v5")
