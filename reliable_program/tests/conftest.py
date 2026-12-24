import socket
import struct
import sys
import threading
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "src"))


def make_packet(body):
    return body + bytes([sum(body) % 256])


def temp_packet(ts=1, temperature=21.5, pressure=1000):
    return make_packet(struct.pack(">Qfh", ts, temperature, pressure))


class FakeServer:
    """Локальный сервер: на каждый get отдаёт следующий ответ из списка.

    Когда список кончается, соединение закрывается.
    """

    def __init__(self, replies, grant=b"granted"):
        self.replies = list(replies)
        self.grant = grant
        self.connections = 0
        self._sock = socket.socket()
        self._sock.bind(("127.0.0.1", 0))
        self._sock.listen()
        self.port = self._sock.getsockname()[1]
        threading.Thread(target=self._accept, daemon=True).start()

    def _accept(self):
        while True:
            try:
                conn, _ = self._sock.accept()
            except OSError:
                return
            self.connections += 1
            threading.Thread(target=self._serve, args=(conn,), daemon=True).start()

    def _serve(self, conn):
        with conn:
            try:
                conn.recv(6)
                conn.sendall(self.grant)
                while conn.recv(3) == b"get" and self.replies:
                    conn.sendall(self.replies.pop(0))
            except OSError:
                pass

    def close(self):
        self._sock.close()


@pytest.fixture
def fake_server():
    servers = []

    def start(replies, **kwargs):
        servers.append(FakeServer(replies, **kwargs))
        return servers[-1]

    yield start
    for server in servers:
        server.close()
