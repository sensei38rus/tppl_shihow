"""Соединения с сервером: авторизация, опрос, переподключение."""
import select
import socket
import sys
import time

KEY, GRANTED, GET = b"isu_pt", b"granted", b"get"


def time_left(deadline):
    left = deadline - time.monotonic()
    if left <= 0:
        raise TimeoutError("время сбора истекло")
    return left


def read_exact(sock, size, deadline, timeout):
    """Читает до size байт. Меньше вернёт только при обрыве или таймауте."""
    data = bytearray()
    end = min(deadline, time.monotonic() + timeout)
    try:
        while len(data) < size:
            sock.settimeout(time_left(end))
            chunk = sock.recv(size - len(data))
            if not chunk:
                break
            data += chunk
    except OSError:
        pass
    return bytes(data)


def poll_connection(sock, sink, stop, deadline, timeout):
    """Опрашивает сервер по открытому соединению до первого сбоя."""
    while not stop.is_set() and not sink.error and time.monotonic() < deadline:
        sock.settimeout(min(timeout, time_left(deadline)))
        sock.sendall(GET)
        packet = read_exact(sock, sink.size, deadline, timeout)
        if not packet or not sink.add(packet):
            return
        # Лишние байты означают, что границы пакетов в потоке сбились.
        if select.select([sock], [], [], 0)[0]:
            return


def worker(sink, hosts, port, stop, deadline, timeout):
    host_index, delay = 0, 0.1
    while not stop.is_set() and not sink.error and time.monotonic() < deadline:
        host = hosts[host_index % len(hosts)]
        connected = False
        before = sink.valid
        try:
            limit = min(timeout, time_left(deadline))
            with socket.create_connection((host, port), timeout=limit) as sock:
                sock.sendall(KEY)
                if read_exact(sock, len(GRANTED), deadline, timeout) != GRANTED:
                    raise ConnectionError("доступ не подтверждён")
                connected = True
                poll_connection(sock, sink, stop, deadline, timeout)
        except OSError as exc:
            if not stop.is_set() and time.monotonic() < deadline:
                print(f"{sink.name} [{host}]: {exc}", file=sys.stderr)
        except Exception as exc:  # поток не должен умирать из-за неожиданности
            print(f"{sink.name}: непредвиденная ошибка: {exc!r}", file=sys.stderr)
        if not connected:
            host_index += 1       # пробуем резервный адрес
        if sink.valid != before:
            delay = 0.1           # данные идут: переподключаемся быстро
        stop.wait(max(0.0, min(delay, deadline - time.monotonic())))
        delay = min(delay * 2, 2.0)
