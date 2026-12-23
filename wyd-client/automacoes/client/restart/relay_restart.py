#!/usr/bin/env python3
"""Relay dev-only entre ECAP e canal real para validar Restart/last_city.

O cliente A conecta o ECAP em 127.0.0.1:18290; este relay repassa os bytes
para o canal real (127.0.0.1:18282) e expoe um controle HTTP local em
127.0.0.1:18291. O controle /kill injeta AttackOne letal e RemoveMob tipo 1
no lado S2C para reproduzir a morte no campo e o dialogo Restart do cliente
7662. O relay registra somente cabecalhos (tipo, id, tamanho, key_word, tick)
e o frame C2S Restart (0x0289), nunca senha/PIN.

Uso:
  python3 relay_restart.py --listen-port 18290 --peer-port 18282 --ctl-port 18291
  curl http://127.0.0.1:18291/status
  curl 'http://127.0.0.1:18291/kill?id=<client_id>&damage=999999'
"""

import argparse
import asyncio
import json
import re
import struct
import threading
import urllib.parse
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

REPO = Path(__file__).resolve().parents[4]


def carregar_key_table():
    texto = (REPO / "crates/wyd-protocol/src/gerado/palavras.rs").read_text()
    bloco = texto.split("KEY_TABLE: [u8; 512] = [", 1)[1].split("];", 1)[0]
    valores = [int(x, 16) for x in re.findall(r"0x([0-9a-fA-F]{2})", bloco)]
    if len(valores) != 512:
        raise SystemExit("KEY_TABLE com " + str(len(valores)) + " entradas")
    return valores


KEY = carregar_key_table()


def encode_in_place(frame, key_word):
    size = len(frame)
    frame[2] = key_word
    start = KEY[key_word * 2]
    sc = 0
    sf = 0
    for off in range(0, size - 4):
        idx = 4 + off
        claro = frame[idx]
        tr = KEY[((start + off) % 256) * 2 + 1]
        m = idx & 3
        if m == 0:
            cif = (claro + ((tr << 1) & 255)) & 255
        elif m == 1:
            cif = (claro - (tr >> 3)) & 255
        elif m == 2:
            cif = (claro + ((tr << 2) & 255)) & 255
        else:
            cif = (claro - (tr >> 5)) & 255
        frame[idx] = cif
        sc = (sc + cif) & 255
        sf = (sf + claro) & 255
    frame[3] = (sc - sf) & 255


def decode_frame(frame):
    size = struct.unpack_from("<H", frame, 0)[0]
    if size != len(frame):
        return None
    kw = frame[2]
    start = KEY[kw * 2]
    buf = bytearray(frame)
    sc = 0
    sf = 0
    for off in range(0, size - 4):
        idx = 4 + off
        cif = buf[idx]
        tr = KEY[((start + off) % 256) * 2 + 1]
        m = idx & 3
        if m == 0:
            claro = (cif - ((tr << 1) & 255)) & 255
        elif m == 1:
            claro = (cif + (tr >> 3)) & 255
        elif m == 2:
            claro = (cif - ((tr << 2) & 255)) & 255
        else:
            claro = (cif + (tr >> 5)) & 255
        buf[idx] = claro
        sc = (sc + cif) & 255
        sf = (sf + claro) & 255
    return {
        "size": size,
        "key_word": kw,
        "type": struct.unpack_from("<H", buf, 4)[0],
        "id": struct.unpack_from("<H", buf, 6)[0],
        "tick": struct.unpack_from("<I", buf, 8)[0],
        "plain": bytes(buf),
    }


def build_frame(tipo, ident, tick, body, kw):
    size = 12 + len(body)
    frame = bytearray(size)
    struct.pack_into("<HBBHHI", frame, 0, size, kw, 0, tipo, ident, tick)
    frame[12:] = body
    encode_in_place(frame, kw)
    return bytes(frame)


def log(msg):
    print(msg, flush=True)


class Relay:
    def __init__(self, peer_host, peer_port):
        self.peer_host = peer_host
        self.peer_port = peer_port
        self.loop = None
        self.current = None

    async def handle_client(self, reader, writer):
        try:
            peer_r, peer_w = await asyncio.open_connection(self.peer_host, self.peer_port)
        except Exception as exc:
            log("relay erro_peer connect=" + repr(exc))
            writer.close()
            return
        st = {
            "client": writer,
            "peer": peer_w,
            "client_lock": asyncio.Lock(),
            "peer_lock": asyncio.Lock(),
            "last_kw": 35,
            "prefixo_ok": False,
        }
        self.current = st
        log("relay conectado peer=" + self.peer_host + ":" + str(self.peer_port))

        async def pump(src, dst, lock, direcao):
            buf = bytearray()
            try:
                while True:
                    data = await src.read(4096)
                    if not data:
                        return None
                    async with lock:
                        dst.write(data)
                        await dst.drain()
                    buf.extend(data)
                    if direcao == "C2S" and not st["prefixo_ok"]:
                        if len(buf) < 4:
                            continue
                        st["prefixo_ok"] = True
                        primeiro = struct.unpack_from("<H", buf, 0)[0]
                        if primeiro < 12 or primeiro > 8192:
                            log("C2S prefixo INITCODE 4B=" + bytes(buf[:4]).hex())
                            del buf[:4]
                            if len(buf) < 2:
                                continue
                    while True:
                        if len(buf) < 2:
                            break
                        size = struct.unpack_from("<H", buf, 0)[0]
                        if size < 12 or size > 8192:
                            log(direcao + " enquadramento invalido size=" + str(size) + " buf=" + str(len(buf)))
                            buf.clear()
                            continue
                        if len(buf) < size:
                            break
                        frame = bytes(buf[:size])
                        del buf[:size]
                        info = decode_frame(frame)
                        if info is None:
                            log(direcao + " decode_invalido")
                            continue
                        if direcao == "C2S":
                            st["last_kw"] = info["key_word"]
                        log(
                            direcao
                            + " type=0x"
                            + format(info["type"], "04x")
                            + " id="
                            + str(info["id"])
                            + " size="
                            + str(info["size"])
                            + " kw=0x"
                            + format(info["key_word"], "02x")
                            + " tick="
                            + str(info["tick"])
                        )
                        if info["type"] == 0x0289:
                            log("C2S_RESTART_FRAME=" + frame.hex())
                            log("C2S_RESTART_PLAIN=" + info["plain"].hex())
                        if direcao == "S2C" and info["type"] == 0x036C and info["size"] == 52:
                            p = info["plain"]
                            px, py, eff, spd = struct.unpack_from("<hhii", p, 12)
                            tx, ty = struct.unpack_from("<hh", p, 48)
                            log(
                                "S2C_ACTION pos_x=" + str(px)
                                + " pos_y=" + str(py)
                                + " effect=" + str(eff)
                                + " speed=" + str(spd)
                                + " target_x=" + str(tx)
                                + " target_y=" + str(ty)
                            )
            except Exception as exc:
                log(direcao + " erro_pump=" + repr(exc))
                return None

        async def fechar(w):
            try:
                w.close()
                await w.wait_closed()
            except Exception:
                pass

        tasks = [
            asyncio.create_task(pump(reader, peer_w, st["client_lock"], "C2S")),
            asyncio.create_task(pump(peer_r, writer, st["peer_lock"], "S2C")),
        ]
        try:
            done, pending = await asyncio.wait(tasks, return_when=asyncio.FIRST_COMPLETED)
            for t in pending:
                t.cancel()
            await asyncio.gather(*pending, return_exceptions=True)
        finally:
            if self.current is st:
                self.current = None
            await fechar(writer)
            await fechar(peer_w)
            log("relay desconectado")

    async def send_client(self, st, frame, rotulo):
        info = decode_frame(frame)
        async with st["client_lock"]:
            st["client"].write(frame)
            await st["client"].drain()
        log(
            "INJECT "
            + rotulo
            + " wire="
            + frame.hex()
            + " type=0x"
            + format(info["type"], "04x")
            + " id="
            + str(info["id"])
            + " size="
            + str(info["size"])
            + " kw=0x"
            + format(info["key_word"], "02x")
        )

    async def kill(self, client_id, damage):
        st = self.current
        if st is None:
            log("INJECT falhou: sem conexao ativa")
            return False
        kw = st["last_kw"]
        body = bytearray(56)
        struct.pack_into("<i", body, 4, 1000)
        struct.pack_into("<HHHH", body, 22, 2100, 2090, 2100, 2090)
        struct.pack_into("<H", body, 30, 9999)
        struct.pack_into("<H", body, 32, 0)
        body[34] = 4
        struct.pack_into("<i", body, 40, 0)
        struct.pack_into("<h", body, 44, 0)
        struct.pack_into("<h", body, 46, 0)
        struct.pack_into("<i", body, 48, int(client_id))
        struct.pack_into("<i", body, 52, int(damage))
        attack = build_frame(925, 30000, 0, bytes(body), kw)
        await self.send_client(st, attack, "AttackOne-letal")
        await asyncio.sleep(0.5)
        remove = build_frame(357, int(client_id), 0, struct.pack("<i", 1), kw)
        await self.send_client(st, remove, "RemoveMob-1")
        return True


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--listen-host", default="127.0.0.1")
    ap.add_argument("--listen-port", type=int, default=18290)
    ap.add_argument("--peer-host", default="127.0.0.1")
    ap.add_argument("--peer-port", type=int, default=18282)
    ap.add_argument("--ctl-port", type=int, default=18291)
    args = ap.parse_args()

    relay = Relay(args.peer_host, args.peer_port)

    class Ctl(BaseHTTPRequestHandler):
        def do_GET(self):
            parsed = urllib.parse.urlparse(self.path)
            qs = urllib.parse.parse_qs(parsed.query)
            try:
                if parsed.path == "/status":
                    payload = {"connection": relay.current is not None}
                elif parsed.path == "/kill":
                    try:
                        cid = int(qs.get("id", ["0"])[0])
                        dmg = int(qs.get("damage", ["999999"])[0])
                        fut = asyncio.run_coroutine_threadsafe(relay.kill(cid, dmg), relay.loop)
                        try:
                            ok = bool(fut.result(timeout=5))
                        except Exception:
                            ok = False
                        payload = {"ok": ok, "client_id": cid, "damage": dmg}
                    except ValueError:
                        payload = {"ok": False, "erro": "parametros invalidos"}
                else:
                    payload = {"ok": False, "erro": "rota desconhecida"}
            except Exception as exc:
                payload = {"ok": False, "erro": repr(exc)}
            data = json.dumps(payload).encode()
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)
            log("CTL " + self.path + " -> " + str(payload))

        def log_message(self, fmt, *args):
            return None

    def rodar_ctl():
        HTTPServer(("127.0.0.1", args.ctl_port), Ctl).serve_forever()

    threading.Thread(target=rodar_ctl, daemon=True).start()

    async def start():
        relay.loop = asyncio.get_running_loop()
        srv = await asyncio.start_server(relay.handle_client, args.listen_host, args.listen_port)
        log(
            "relay escutando "
            + args.listen_host
            + ":"
            + str(args.listen_port)
            + " peer="
            + args.peer_host
            + ":"
            + str(args.peer_port)
            + " ctl="
            + str(args.ctl_port)
        )
        async with srv:
            await srv.serve_forever()

    asyncio.run(start())


if __name__ == "__main__":
    main()
