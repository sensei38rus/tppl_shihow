import pytest

from .conftest import temp_packet
from src.formats import row_temp_pressure
from src.sink import Sink

HEADER = "timestamp_us,temperature,pressure"


@pytest.fixture
def sink(tmp_path):
    result = Sink("server1", str(tmp_path / "t.csv"), HEADER, 15, row_temp_pressure)
    yield result
    result.close()


def lines(sink):
    with open(sink.path) as file:
        return file.read().splitlines()


def test_valid_packet_is_written_immediately(sink):
    assert sink.add(temp_packet())
    assert lines(sink) == [HEADER, "1,21.5,1000"]
    assert (sink.received, sink.valid, sink.saved) == (1, 1, 1)


@pytest.mark.parametrize("packet", [
    temp_packet()[:-1],
    temp_packet() + b"\0",
    temp_packet()[:-1] + bytes([(temp_packet()[-1] + 1) % 256]),
])
def test_bad_packet_is_rejected(sink, packet):
    assert not sink.add(packet)
    assert lines(sink) == [HEADER]
    assert (sink.received, sink.valid, sink.saved) == (1, 0, 0)


def test_duplicates_saved_once(sink):
    for _ in range(3):
        sink.add(temp_packet())
    sink.add(temp_packet(pressure=999))  # та же метка, другие значения
    assert (sink.received, sink.valid, sink.saved) == (4, 4, 2)


def test_old_file_is_kept(tmp_path):
    path = tmp_path / "t.csv"
    path.write_text("old")
    Sink("server1", str(path), HEADER, 15, row_temp_pressure).close()
    backup, = tmp_path.glob("t.csv.*.bak")
    assert backup.read_text() == "old"


def test_write_error(sink, monkeypatch):
    def fail(_):
        raise OSError("disk full")

    monkeypatch.setattr(sink._file, "write", fail)
    sink.add(temp_packet())
    assert isinstance(sink.error, OSError)
    assert sink.saved == 0
