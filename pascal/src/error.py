class PascalError(Exception):
    """Базовая ошибка: сообщение + позиция (строка, столбец) + категория."""
    category = "error"

    def __init__(self, message, line, col):
        super().__init__(message)
        self.message = message
        self.line = line
        self.col = col


class Lexical(PascalError):
    category = "lexical"


class Syntax(PascalError):
    category = "syntax"


class Runtime(PascalError):
    category = "runtime"
