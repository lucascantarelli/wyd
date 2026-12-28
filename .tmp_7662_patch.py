from pathlib import Path

base = Path("C:/Users/Canta/AppData/Local/Temp/wyd-7662-venv/Lib/site-packages/wyd_automacao")
r = base / "adaptadores/relay.py"
s = r.read_text(encoding="utf-8")

if "def atacar(" not in s:
    s = s.replace("import threading\nimport contextlib\n", "import threading\nimport time\nimport contextlib\n", 1)
    if "import time\n" not in s:
        s = s.replace("import threading\n", "import threading\nimport time\n", 1)
    s = s.replace("    decodificar_quadro,\n", "    codificar_quadro,\n    decodificar_quadro,\n", 1)
    s = s.replace("        self.ultimo_kw = 35\n", "        self.ultimo_kw = 35\n        self.suprimir_morte_id = 0\n", 1)

    inicio = s.index("    async def _pump(")
    fim = s.index("    async def _tratar_cliente(")
    novo_pump = '''    async def _pump(
        self,
        conexao: _ConexaoRelay,
        origem: asyncio.StreamReader,
        destino: asyncio.StreamWriter,
        trava: asyncio.Lock,
        direcao: str,
    ) -> None:
        buf = bytearray()
        try:
            while True:
                dados = await origem.read(4096)
                if not dados:
                    return
                buf.extend(dados)
                if direcao == "C2S" and not conexao.prefixo_ok:
                    if len(buf) < 4:
                        continue
                    conexao.prefixo_ok = True
                    primeiro = struct.unpack_from("<H", buf, 0)[0]
                    if primeiro < TAMANHO_MIN_QUADRO or primeiro > TAMANHO_MAX_QUADRO:
                        self.emitir("C2S prefixo INITCODE 4B=" + bytes(buf[:4]).hex())
                        del buf[:4]
                        if len(buf) < 2:
                            continue
                while True:
                    if len(buf) < 2:
                        break
                    tamanho = struct.unpack_from("<H", buf, 0)[0]
                    if tamanho < TAMANHO_MIN_QUADRO or tamanho > TAMANHO_MAX_QUADRO:
                        self.emitir(
                            f"{direcao} enquadramento invalido size={tamanho} buf={len(buf)}"
                        )
                        buf.clear()
                        continue
                    if len(buf) < tamanho:
                        break
                    quadro = bytes(buf[:tamanho])
                    del buf[:tamanho]
                    info = decodificar_quadro(quadro, self.tabela)
                    if info is None:
                        self.emitir(f"{direcao} decode_invalido")
                        continue
                    if direcao == "C2S":
                        conexao.ultimo_kw = info.key_word
                    if (
                        direcao == "S2C"
                        and conexao.suprimir_morte_id
                        and info.tipo == 0x0165
                        and info.identificador == conexao.suprimir_morte_id
                        and info.tamanho >= 16
                        and struct.unpack_from("<i", info.claro, 12)[0] == 1
                    ):
                        self.emitir(
                            "S2C SUPRIMIDO RemoveMob morte id=" + str(info.identificador)
                        )
                        continue
                    async with trava:
                        destino.write(quadro)
                        await destino.drain()
                    self.emitir(descrever_direcao(direcao, info))
                    if info.tipo == TIPO_RESTART:
                        self.emitir("C2S_RESTART_FRAME=" + quadro.hex())
                        self.emitir("C2S_RESTART_PLAIN=" + info.claro.hex())
                    if direcao == "S2C":
                        linha_acao = descrever_s2c_action(info)
                        if linha_acao is not None:
                            self.emitir(linha_acao)
        except Exception as exc:
            self.emitir(direcao + " erro_pump=" + repr(exc))

'''
    s = s[:inicio] + novo_pump + s[fim:]

    needle = "    async def kill(self, client_id: int, damage: int) -> bool:\n"
    insert = '''    async def atacar(self, alvo_id: int, atacante_id: int, px: int, py: int, tx: int, ty: int) -> bool:
        conexao = self._atual
        if conexao is None:
            self.emitir("INJECT_C2S falhou: sem conexao ativa")
            return False
        corpo = bytearray(56)
        struct.pack_into("<i", corpo, 4, 1)
        struct.pack_into("<HHHH", corpo, 22, px, py, tx, ty)
        struct.pack_into("<H", corpo, 30, int(atacante_id))
        struct.pack_into("<H", corpo, 32, 0)
        corpo[34] = 4
        struct.pack_into("<i", corpo, 40, 0)
        struct.pack_into("<h", corpo, 44, 0)
        struct.pack_into("<h", corpo, 46, 0)
        struct.pack_into("<i", corpo, 48, int(alvo_id))
        struct.pack_into("<i", corpo, 52, 0)
        quadro = codificar_quadro(
            tipo=925,
            identificador=int(atacante_id),
            tick=int(time.time() * 1000) & 0xFFFFFFFF,
            corpo=bytes(corpo),
            key_word=conexao.ultimo_kw,
            tabela=self.tabela,
        )
        info = decodificar_quadro(quadro, self.tabela)
        if info is None:
            raise ValueError("quadro C2S invalido")
        async with conexao.trava_cliente:
            conexao.peer.write(quadro)
            await conexao.peer.drain()
        self.emitir("INJECT_C2S AttackOne target=" + str(alvo_id) + " attacker=" + str(atacante_id))
        return True

'''
    assert needle in s
    s = s.replace(needle, insert + needle, 1)

    old = '''                    else:
                        payload = {"ok": False, "erro": "rota desconhecida"}'''
    new = '''                    elif parsed.path == "/arm":
                        try:
                            cid = int(consulta.get("id", ["0"])[0])
                            conexao = servidor._atual
                            ok = False
                            if conexao is not None:
                                conexao.suprimir_morte_id = cid
                                ok = True
                            payload = {"ok": ok, "client_id": cid}
                        except ValueError:
                            payload = {"ok": False, "erro": "parametros invalidos"}
                    elif parsed.path == "/attack":
                        try:
                            alvo = int(consulta.get("target", ["0"])[0])
                            atac = int(consulta.get("attacker", ["0"])[0])
                            px = int(consulta.get("px", ["0"])[0])
                            py = int(consulta.get("py", ["0"])[0])
                            tx = int(consulta.get("tx", ["0"])[0])
                            ty = int(consulta.get("ty", ["0"])[0])
                            loop = servidor._loop
                            if loop is None:
                                ok = False
                            else:
                                futuro = asyncio.run_coroutine_threadsafe(
                                    servidor.atacar(alvo, atac, px, py, tx, ty), loop
                                )
                                try:
                                    ok = bool(futuro.result(timeout=5))
                                except Exception:
                                    ok = False
                            payload = {"ok": ok, "target": alvo, "attacker": atac}
                        except ValueError:
                            payload = {"ok": False, "erro": "parametros invalidos"}
                    else:
                        payload = {"ok": False, "erro": "rota desconhecida"}'''
    assert old in s
    s = s.replace(old, new, 1)
    r.write_text(s, encoding="utf-8")
    print("relay patched")

f = base / "aplicacao/fluxo_visibilidade.py"
v = f.read_text(encoding="utf-8")
if "captura pvp concluida" not in v:
    old_a = '''        sessao_a = preparar_sessao_canal(
            captura=captura,
            arquivos=arquivos,
            session_id=id_sessao_a,
            scenario=deps.scenario,
            client_dir=deps.client_dir_a,
            capture_root=deps.capture_root,
            bin_dir=deps.bin_dir,
            logs_dir=deps.logs_dir,
            originais_dir=deps.originais_dir,
            operator=deps.operador,
            listen="127.0.0.1:8281",
            peer=deps.peer,'''
    new_a = old_a.replace("peer=deps.peer", 'peer="127.0.0.1:18290"')
    assert old_a in v
    v = v.replace(old_a, new_a, 1)
    old_b = '''        sessao_b = preparar_sessao_canal(
            captura=captura,
            arquivos=arquivos,
            session_id=id_sessao_b,
            scenario=deps.scenario,
            client_dir=deps.client_dir_b,
            capture_root=deps.capture_root,
            bin_dir=deps.bin_dir,
            logs_dir=deps.logs_dir,
            originais_dir=deps.originais_dir,
            operator=deps.operador,
            listen="127.0.0.2:8281",
            peer=deps.peer,'''
    new_b = old_b.replace("peer=deps.peer", 'peer="127.0.0.1:18300"')
    assert old_b in v
    v = v.replace(old_b, new_b, 1)

    marker = "        # VIS-01: selecao/entrada (CreateMob bilateral entre A e B)"
    block = '''        # Captura PvP em Arena_PvP: B ataca A no servidor; A recebe morte local e reinicia.
        import time as _time
        from urllib.request import urlopen
        from wyd_automacao.dominio.coordenadas import C_PORTAL_TELEPORTE
        from wyd_automacao.dominio.tela import contar_pixels_claros
        from wyd_automacao.aplicacao.ui import clicar_cliente, focar

        id_a = int(re.search(r"client_id=(\\d+)", res_a.linha_em_cena).group(1))
        id_b = int(re.search(r"client_id=(\\d+)", res_b.linha_em_cena).group(1))
        print("IDS", id_a, id_b, "SESSOES", sessao_servidor_a, sessao_servidor_b, flush=True)
        with urlopen("http://127.0.0.1:18291/arm?id=" + str(id_a), timeout=5) as resp:
            print("ARM", resp.read().decode(), flush=True)
        cron.dormir(2.0)
        morreu = False
        padrao_morte = re.compile(
            rf"result=ataque sessao={sessao_servidor_b} .*alvos=1 acertos=1 mortes=1"
        )
        for tentativa in range(8):
            url = (
                "http://127.0.0.1:18301/attack?target=" + str(id_a)
                + "&attacker=" + str(id_b)
                + "&px=2136&py=2147&tx=2135&ty=2147"
            )
            with urlopen(url, timeout=5) as resp:
                print("ATTACK", tentativa, resp.read().decode(), flush=True)
            cron.dormir(1.3)
            ataque_linhas = [l for l in ler_canal() if "result=ataque sessao=" in l]
            print("ATAQUE_LOG", ataque_linhas[-3:], flush=True)
            if any(padrao_morte.search(linha) for linha in ataque_linhas[-3:]):
                morreu = True
                break
        print("MORREU", morreu, "id_a", id_a, "id_b", id_b, flush=True)
        if not morreu:
            salvar_tela(
                tela=tela, janela=janela, relogio=cron, handle=handle_a,
                ev_dir=ev_a, nome="06-nao-morreu", salvar=salvar, arquivos=arquivos,
            )
            raise RuntimeError("A nao morreu pelo ataque de B")
        cron.dormir(1.0)
        salvar_tela(
            tela=tela, janela=janela, relogio=cron, handle=handle_a,
            ev_dir=ev_a, nome="06-pos-kill", salvar=salvar, arquivos=arquivos,
        )
        with urlopen("http://127.0.0.1:18291/kill?id=" + str(id_a) + "&damage=999999", timeout=5) as resp:
            print("KILL_CLIENTE", resp.read().decode(), flush=True)
        cron.dormir(1.5)

        def _dlg() -> bool:
            try:
                area = janela.area_cliente(handle_a)
                img = tela.capturar_regiao(area.x + 300, area.y + 354, 78, 31)
                return contar_pixels_claros(img) >= 30
            except Exception:
                return False

        for _ in range(2):
            for pt_x, pt_y in ((400, 250), (400, 300), (420, 280), (380, 280), (400, 220), (400, 340)):
                if _dlg():
                    break
                focar(janela, cron, handle_a)
                clicar_cliente(janela, entrada, handle_a, pt_x, pt_y)
                cron.dormir(0.6)
                if _dlg():
                    break
            if _dlg():
                break
            cron.dormir(0.8)
        print("DIALOGO", _dlg(), flush=True)
        salvar_tela(
            tela=tela, janela=janela, relogio=cron, handle=handle_a,
            ev_dir=ev_a, nome="07-dialogo", salvar=salvar, arquivos=arquivos,
        )
        cursor_restart = len(ler_canal())
        for _ in range(4):
            focar(janela, cron, handle_a)
            clicar_cliente(janela, entrada, handle_a, *C_PORTAL_TELEPORTE)
            cron.dormir(1.5)
            if any(f"result=restart sessao={sessao_servidor_a}" in linha for linha in ler_canal()[cursor_restart:]):
                break
        print("RESTART", [l for l in ler_canal()[-30:] if "restart" in l], flush=True)
        cron.dormir(2.0)
        salvar_tela(
            tela=tela, janela=janela, relogio=cron, handle=handle_b,
            ev_dir=ev_b, nome="08-pos-restart-b", salvar=salvar, arquivos=arquivos,
        )
        salvar_tela(
            tela=tela, janela=janela, relogio=cron, handle=handle_a,
            ev_dir=ev_a, nome="08-pos-restart", salvar=salvar, arquivos=arquivos,
        )
        raise RuntimeError("captura pvp concluida")

'''
    assert marker in v
    v = v.replace(marker, block + marker, 1)
    f.write_text(v, encoding="utf-8")
    print("flow patched")
else:
    print("flow already patched")
