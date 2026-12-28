from pathlib import Path

p = Path("C:/Users/Canta/AppData/Local/Temp/wyd-7662-venv/Lib/site-packages/wyd_automacao/aplicacao/fluxo_canal.py")
s = p.read_text(encoding="utf-8")
start = s.index("    for tentativa in range(2):\n        focar(janela, cron, handle)\n        clicar_cliente(janela, entrada, handle, modelo_x, 404)")
end = s.index("    if not linha:\n        salvar_tela(", start)
new = '''    for tentativa in range(1):
        focar(janela, cron, handle)
        clicar_cliente(janela, entrada, handle, modelo_x, 404)
        cron.dormir(1.0)
        area = janela.area_cliente(handle)
        print("AREA", area, flush=True)
        acoes = [
            ("normal", [(572, 389)]),
            ("centro", [(572, 393)]),
            ("duplo", [(572, 392), (572, 392)]),
            ("baixo", [(575, 398)]),
            ("enter", []),
            ("conectar_selecao", [(327, 482)]),
        ]
        for nome_acao, pontos in acoes:
            print("ACAO", nome_acao, flush=True)
            focar(janela, cron, handle)
            for px, py in pontos:
                print("CLICK", px, py, "SCREEN", area.x + px, area.y + py, flush=True)
                clicar_cliente(janela, entrada, handle, px, py)
                if len(pontos) > 1:
                    cron.dormir(0.15)
            if not pontos:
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
'''
s = s[:start] + new + s[end:]
p.write_text(s, encoding="utf-8")
print("fluxo_canal patched v4")
