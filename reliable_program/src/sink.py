"""Проверка пакетов, удаление дубликатов и запись в CSV."""
import os
import sys
import threading
import time
from datetime import datetime


class Sink:
    """CSV-файл и статистика одного сервера, общие для всех его соединений."""

    def __init__(self, name, path, header, size, to_row):
        self.name, self.path, self.size, self.to_row = name, path, size, to_row
        self.received = self.valid = self.saved = 0
        self.error = None
        self._seen = set()          # метка времени + данные в сыром виде
        self._lock = threading.Lock()
        self._last_sync = time.monotonic()
        if os.path.exists(path):    # не затираем результаты прошлого запуска
            backup = f"{path}.{datetime.now():%Y%m%d-%H%M%S-%f}.bak"
            os.replace(path, backup)
        self._file = open(path, "x", encoding="ascii", newline="")
        self._file.write(header + "\n")
        self._file.flush()

    def add(self, packet):
        """Учитывает прочитанный пакет. Возвращает False, если он повреждён."""
        with self._lock:
            self.received += 1
            if len(packet) != self.size or sum(packet[:-1]) % 256 != packet[-1]:
                return False
            self.valid += 1
            body = packet[:-1]
            if body in self._seen or self.error:
                return True
            try:
                self._file.write(self.to_row(body))
                self._file.flush()
                self._seen.add(body)
                self.saved += 1
                if time.monotonic() - self._last_sync >= 1.0:
                    os.fsync(self._file.fileno())
                    self._last_sync = time.monotonic()
            except OSError as exc:
                self.error = exc
                print(f"{self.name}: ошибка записи: {exc}", file=sys.stderr)
            return True

    def close(self):
        with self._lock:
            try:
                self._file.flush()
                os.fsync(self._file.fileno())
                self._file.close()
            except OSError as exc:
                self.error = self.error or exc
                print(f"{self.name}: ошибка записи: {exc}", file=sys.stderr)
