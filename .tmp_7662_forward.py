import socket
import sys
import threading

target_ip = sys.argv[1]
ports = [int(p) for p in sys.argv[2:]]


def forward(src, dst):
    try:
        while True:
            data = src.recv(65536)
            if not data:
                break
            dst.sendall(data)
    except OSError:
        pass
    finally:
        for s in (src, dst):
            try:
                s.close()
            except OSError:
                pass


def handle(client, port):
    try:
        remote = socket.create_connection((target_ip, port), timeout=5)
    except OSError:
        client.close()
        return
    threading.Thread(target=forward, args=(client, remote), daemon=True).start()
    threading.Thread(target=forward, args=(remote, client), daemon=True).start()


def accept_loop(server, port):
    while True:
        try:
            client, _ = server.accept()
        except OSError:
            return
        threading.Thread(target=handle, args=(client, port), daemon=True).start()


for port in ports:
    srv = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    srv.bind(("127.0.0.1", port))
    srv.listen(50)
    threading.Thread(target=accept_loop, args=(srv, port), daemon=True).start()

print("forwarding", ports, "to", target_ip, flush=True)
threading.Event().wait()
