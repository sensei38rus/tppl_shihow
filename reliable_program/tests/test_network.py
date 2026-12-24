import socket
import threading
import time

import pytest

from .conftest import temp_packet
from src.formats import row_temp_pressure
from src.network import read_exact, worker
from src.sink import Sink


@pytest.fixture
def sink(tmp_path):
    result = Sink("server1", str(tmp_path / "t.csv"), "h", 15, row_temp_pressure)
    yield result
    result.close()


def run(sink, port, seconds=1.0, hosts=("127.0.0.1",)):
    worker(sink, list(hosts), port, threading.Event(),
           time.monotonic() + seconds, 0.3)


def test_read_exact_joins_parts():
    left, right = socket.socketpair()
    with left, right:
        right.sendall(b"abc")
        timer = threading.Timer(0.05, right.sendall, args=(b"def",))
        timer.start()
        assert read_exact(left, 6, time.monotonic() + 1, 1) == b"abcdef"
        timer.join()


def test_read_exact_returns_partial_on_timeout():
    left, right = socket.socketpair()
    with left, right:
        right.sendall(b"abc")
        assert read_exact(left, 6, time.monotonic() + 1, 0.1) == b"abc"


def test_reconnects_after_bad_packet(sink, fake_server):
    bad = temp_packet(2)[:-1] + bytes([(temp_packet(2)[-1] + 1) % 256])
    server = fake_server([temp_packet(1), bad, temp_packet(3)])
    run(sink, server.port)
    assert (sink.received, sink.valid, sink.saved) == (3, 2, 2)
    assert server.connections >= 2


def test_truncated_packet_counted_as_received(sink, fake_server):
    server = fake_server([temp_packet()[:7]])
    run(sink, server.port)
    assert sink.received >= 1
    assert sink.valid == 0


def test_access_denied(sink, fake_server):
    server = fake_server([temp_packet()], grant=b"denied!")
    run(sink, server.port, seconds=0.5)
    assert sink.received == 0


def test_fallback_host(sink, fake_server, monkeypatch):
    server = fake_server([temp_packet()])
    connect = socket.create_connection

    def fake_connect(address, **kwargs):
        if address[0] == "primary.invalid":
            raise ConnectionRefusedError
        return connect(address, **kwargs)

    monkeypatch.setattr(socket, "create_connection", fake_connect)
    run(sink, server.port, hosts=("primary.invalid", "127.0.0.1"))
    assert sink.saved == 1
