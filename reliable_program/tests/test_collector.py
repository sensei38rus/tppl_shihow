import signal
import struct

import pytest

from .conftest import make_packet, temp_packet
from src.collector import main


@pytest.fixture(autouse=True)
def restore_signals():
    old = {s: signal.getsignal(s) for s in (signal.SIGINT, signal.SIGTERM)}
    yield
    for number, handler in old.items():
        signal.signal(number, handler)


def test_collects_from_both_servers(tmp_path, fake_server, capsys):
    first = fake_server([temp_packet(1), temp_packet(2)])
    second = fake_server([make_packet(struct.pack(">Qiii", 7, 1, 2, 3))])
    code = main([
        "--duration", "1", "--timeout", "0.3", "--host", "127.0.0.1",
        "--port1", str(first.port), "--port2", str(second.port),
        "--out-dir", str(tmp_path),
    ])
    assert code == 0
    temp = (tmp_path / "temp_pressure.csv").read_text().splitlines()
    assert sorted(temp[1:]) == ["1,21.5,1000", "2,21.5,1000"]
    assert (tmp_path / "accel.csv").read_text() == "timestamp_us,x,y,z\n7,1,2,3\n"
    out = capsys.readouterr().out
    assert "server1: received=2, valid=2, saved=2" in out
    assert "server2: received=1, valid=1, saved=1" in out


@pytest.mark.parametrize("args", [
    ["--duration", "0"], ["--duration", "nan"], ["--connections", "5"],
])
def test_bad_arguments(args):
    with pytest.raises(SystemExit):
        main(args)
