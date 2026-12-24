import struct

import pytest

from src.formats import format_float32, row_accel, row_temp_pressure


@pytest.mark.parametrize("value", [0.0, -0.0, 21.37, -40.125, 1e-30, 3.4e38, 16777216.0])
def test_float32_round_trip(value):
    raw = struct.pack(">f", value)
    assert struct.pack(">f", float(format_float32(struct.unpack(">f", raw)[0]))) == raw


def test_float32_is_short():
    assert format_float32(struct.unpack(">f", struct.pack(">f", 21.37))[0]) == "21.37"


@pytest.mark.parametrize("value, text", [(float("inf"), "inf"), (float("nan"), "nan")])
def test_non_finite(value, text):
    assert format_float32(value) == text


def test_rows():
    assert row_temp_pressure(struct.pack(">Qfh", 5, 1.5, -3)) == "5,1.5,-3\n"
    assert row_accel(struct.pack(">Qiii", 5, -1, 0, 2**31 - 1)) == "5,-1,0,2147483647\n"
