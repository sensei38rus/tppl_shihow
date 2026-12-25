"""Проверка пакетов, удаление дубликатов и запись в CSV."""
import os
import sys
import threading
import time
from datetime import datetime


class Sink:
    """CSV-файл и статистика одного сервера, общие для всех его соединений."""

    def __init__(self, name, path, header, size, to_row,
                 outlier_filter=None, values=None):
        self.name, self.path, self.size, self.to_row = name, path, size, to_row
        self.filter, self.values = outlier_filter, values
        self.received = self.valid = self.saved = self.outliers = 0
        self._pending = []          # первые измерения, пока фильтр набирает окно
        self.error = None
        self._seen = set()          # метка времени + данные в сыром виде
        self._lock = threading.Lock()
        self._last_sync = time.monotonic()
        self._file = self._open(path, header)
        self._rejected = None
        if outlier_filter:
            root, ext = os.path.splitext(path)
            self._rejected = self._open(f"{root}_outliers{ext}", header)

    @staticmethod
    def _open(path, header):
        if os.path.exists(path):    # не затираем результаты прошлого запуска
            backup = f"{path}.{datetime.now():%Y%m%d-%H%M%S-%f}.bak"
            os.replace(path, backup)
        file = open(path, "x", encoding="ascii", newline="")
        file.write(header + "\n")
        file.flush()
        return file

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
            self._seen.add(body)
            if not self.filter:
                self._write(body, False)
            elif self._pending is None:
                values = self.values(body)
                self._write(body, self.filter.is_outlier(values))
                self.filter.learn(values)
            else:
                self.filter.learn(self.values(body))
                self._pending.append(body)
                if len(self._pending) >= self.filter.warmup:
                    self._flush_pending()
            return True

    def _flush_pending(self):
        for body in self._pending or []:
            self._write(body, self.filter.is_outlier(self.values(body)))
        self._pending = None

    def _write(self, body, outlier):
        if self.error:
            return
        file = self._rejected if outlier else self._file
        try:
            file.write(self.to_row(body))
            file.flush()
            if outlier:
                self.outliers += 1
            else:
                self.saved += 1
            if time.monotonic() - self._last_sync >= 1.0:
                self._sync()
        except OSError as exc:
            self._fail(exc)

    def _sync(self):
        for file in (self._file, self._rejected):
            if file:
                file.flush()
                os.fsync(file.fileno())
        self._last_sync = time.monotonic()

    def _fail(self, exc):
        self.error = self.error or exc
        print(f"{self.name}: ошибка записи: {exc}", file=sys.stderr)

    def close(self):
        with self._lock:
            if self.filter:
                self._flush_pending()
            try:
                self._sync()
                self._file.close()
                if self._rejected:
                    self._rejected.close()
            except OSError as exc:
                self._fail(exc)
