from pathlib import Path

p = Path("C:/Users/Canta/AppData/Local/Temp/wyd-7662-venv/Lib/site-packages/wyd_automacao/aplicacao/fluxo_canal.py")
s = p.read_text(encoding="utf-8")
old = '''    for _ in range(2):
        focar(janela, cron, handle)
        clicar_cliente(janela, entrada, handle, modelo_x, 404)
        cron.dormir(1.0)
        clicar_cliente(janela, entrada, handle, *C_PAINEL_CONECTAR)
        espera = esperar_log(
            ler_log=ler_log,
            desde=cursor,
            padrao=padrao,
            timeout_s=ESPERA_EM_CENA_S,
            relogio=cron,
        )
        if espera.ok:
            linha = espera.achadas[-1]
            break
        cron.dormir(0.5)
'''
new = '''    for tentativa in range(2):
        focar(janela, cron, handle)
        clicar_cliente(janela, entrada, handle, modelo_x, 404)
        cron.dormir(1.0)
        area = janela.area_cliente(handle)
        print("AREA", area, "TENTATIVA", tentativa, flush=True)
        for px, py in (C_PAINEL_CONECTAR, (572, 380), (572, 398), (575, 390)):
            print("CLICK_CONECTAR", px, py, "SCREEN", area.x + px, area.y + py, flush=True)
            focar(janela, cron, handle)
            clicar_cliente(janela, entrada, handle, px, py)
            espera = esperar_log(
                ler_log=ler_log,
                desde=cursor,
                padrao=padrao,
                timeout_s=2.5,
                relogio=cron,
            )
            if espera.ok:
                linha = espera.achadas[-1]
                break
        if linha:
            break
        focar(janela, cron, handle)
        entrada.tecla("ENTER")
        espera = esperar_log(
            ler_log=ler_log,
            desde=cursor,
            padrao=padrao,
            timeout_s=2.0,
            relogio=cron,
        )
        if espera.ok:
            linha = espera.achadas[-1]
            break
        cron.dormir(0.5)
'''
assert old in s
s = s.replace(old, new, 1)
p.write_text(s, encoding="utf-8")
print("fluxo_canal patched")
