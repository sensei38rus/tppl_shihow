"""Разбор пакетов и преобразование их в строки CSV."""
import math
import struct


def format_float32(value):
    """Кратчайшая запись, которая восстанавливает ровно тот же float32."""
    if not math.isfinite(value):
        return repr(value)
    raw = struct.pack(">f", value)
    for precision in range(6, 10):
        text = f"{value:.{precision}g}"
        if struct.pack(">f", float(text)) == raw:
            break
    return text


def row_temp_pressure(body):
    ts, temperature, pressure = struct.unpack(">Qfh", body)
    return f"{ts},{format_float32(temperature)},{pressure}\n"


def row_accel(body):
    return "%d,%d,%d,%d\n" % struct.unpack(">Qiii", body)
