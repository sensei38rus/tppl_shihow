#!/usr/bin/env python3
"""Сбор измерений с двух сетевых датчиков в CSV: запуск и аргументы."""
import argparse
import math
import os
import signal
import sys
import threading
import time

from src.formats import row_accel, row_temp_pressure
from src.network import worker
from src.sink import Sink

HOSTS = ["84.237.21.36"]


def positive(text):
    value = float(text)
    if not (math.isfinite(value) and value > 0):
        raise argparse.ArgumentTypeError("нужно положительное число")
    return value


def main(argv=None):
    parser = argparse.ArgumentParser(description="Сбор измерений с двух датчиков")
    parser.add_argument("--duration", type=positive, default=60, help="секунды (60)")
    parser.add_argument("--connections", type=int, choices=range(1, 5), default=4,
                        help="соединений на сервер (4)")
    parser.add_argument("--timeout", type=positive, default=10,
                        help="ожидание ответа, секунды (10)")
    parser.add_argument("--host", action="append", help="адрес (можно повторять)")
    parser.add_argument("--port1", type=int, default=5123)
    parser.add_argument("--port2", type=int, default=5124)
    parser.add_argument("--out-dir", default=".")
    args = parser.parse_args(argv)
    hosts = args.host or HOSTS

    os.makedirs(args.out_dir, exist_ok=True)
    sinks = [
        (Sink("server1", os.path.join(args.out_dir, "temp_pressure.csv"),
              "timestamp_us,temperature,pressure", 15, row_temp_pressure), args.port1),
        (Sink("server2", os.path.join(args.out_dir, "accel.csv"),
              "timestamp_us,x,y,z", 21, row_accel), args.port2),
    ]

    stop = threading.Event()
    for name in ("SIGINT", "SIGTERM"):
        signal.signal(getattr(signal, name), lambda *_: stop.set())

    deadline = time.monotonic() + args.duration
    threads = [
        threading.Thread(target=worker, daemon=True,
                         args=(sink, hosts, port, stop, deadline, args.timeout))
        for sink, port in sinks for _ in range(args.connections)
    ]
    for thread in threads:
        thread.start()
    # Ждём короткими шагами, чтобы Ctrl+C обрабатывался и в Windows.
    while not stop.is_set() and time.monotonic() < deadline:
        time.sleep(min(0.2, max(0.0, deadline - time.monotonic())))
    stop.set()
    for thread in threads:
        thread.join(args.timeout + 1)
    for sink, _ in sinks:
        sink.close()
    for sink, _ in sinks:
        print(f"{sink.name}: received={sink.received}, "
              f"valid={sink.valid}, saved={sink.saved}")
    return 1 if any(sink.error for sink, _ in sinks) else 0


# if __name__ == "__main__":
#     sys.exit(main())
