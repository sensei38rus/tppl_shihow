"""Отсев выбросов: скользящая медиана и медианное отклонение (фильтр Хэмпеля)."""
import math
from collections import deque
from statistics import median


class OutlierFilter:
    """Значение аномально, если оно далеко от медианы последних измерений.

    floors: для каждого канала минимальный разброс, чтобы на почти постоянном
    сигнале мелкие колебания не считались выбросами.
    """

    def __init__(self, floors, k=8.0, window=101, warmup=30):
        self.floors, self.k, self.warmup = floors, k, warmup
        self._history = [deque(maxlen=window) for _ in floors]

    def learn(self, values):
        """Добавляет измерение в окно. Выбросы тоже нужны: так фильтр
        привыкает к новому уровню, если сигнал действительно изменился."""
        for history, value in zip(self._history, values):
            if math.isfinite(value):
                history.append(value)

    def is_outlier(self, values):
        for history, floor, value in zip(self._history, self.floors, values):
            if not math.isfinite(value):
                return True
            if len(history) < 5:  # слишком мало данных, чтобы судить
                continue
            center = median(history)
            spread = 1.4826 * median(abs(v - center) for v in history)
            if abs(value - center) > self.k * max(spread, floor):
                return True
        return False
