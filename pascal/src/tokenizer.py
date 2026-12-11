from src.type import Type
from src.error import Lexical


class Token:
    def __init__(self, type_, value, line, col):
        self.type = type_
        self.value = value
        self.line = line
        self.col = col

    def __repr__(self):
        return f"({self.type}, {self.value}, {self.line}:{self.col})"


SINGLE_CHARS = {
    "+": Type.OP,
    "-": Type.OP,
    "*": Type.OP,
    "/": Type.OP,
    ";": Type.SEMI,
    "(": Type.LPAREN,
    ")": Type.RPAREN,
    ".": Type.DOT,
}

WHITESPACE = " \t\r\n"
DIGITS = "0123456789"
LETTERS = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"


def is_mod(word: str) -> bool:
    return word.lower() == "mod"

def is_print(word: str) -> bool:
    return word.lower() == "print"

def is_digit(c: str) -> bool:
    return c in DIGITS


def is_ident_start(c: str) -> bool:
    return c in LETTERS or c == "_"


def is_ident_part(c: str) -> bool:
    return is_ident_start(c) or is_digit(c)


def is_keyword(word: str) -> bool:
    # ключевые слова нечувствительны к регистру
    return word.lower() in ("begin", "end")


def define(word: str) -> str:
    """Тип слова (последовательности букв/цифр/_)."""
    if is_keyword(word):
        return Type.BEGIN if word.lower() == "begin" else Type.END
    if is_mod(word) or is_print(word):
        return Type.OP

    return Type.ID


def eof_position(text: str):
    """Позиция конца файла: столбец за последним символом последней строки."""
    lines = text.split("\n")
    if len(lines) > 1 and lines[-1] == "":
        lines.pop()                      # завершающий перевод строки
    return len(lines), len(lines[-1]) + 1


def tokenizer(text: str) -> list:
    res = []
    i, n = 0, len(text)
    line, col = 1, 1

    while i < n:
        ch = text[i]

        if ch == "\n":
            line += 1
            col = 1
            i += 1
            continue
        if ch in WHITESPACE:
            i += 1
            col += 1
            continue

        if is_ident_start(ch):
            j = i + 1
            while j < n and is_ident_part(text[j]):
                j += 1
            word = text[i:j]
            type_ = define(word)

        elif is_digit(ch):
            j = i
            while j < n and is_digit(text[j]):
                j += 1
            # точка входит в число, только если за ней идут цифры
            if j + 1 < n and text[j] == "." and is_digit(text[j + 1]):
                j += 1
                while j < n and is_digit(text[j]):
                    j += 1
            word = text[i:j]
            type_ = Type.NUMBER

        elif ch == ":":
            if i + 1 < n and text[i + 1] == "=":
                word, type_, j = ":=", Type.ASSIGN, i + 2
            else:
                raise Lexical("unexpected character ':'", line, col)

        elif ch in SINGLE_CHARS:
            word, type_, j = ch, SINGLE_CHARS[ch], i + 1

        else:
            raise Lexical(f"unexpected character {ch!r}", line, col)

        res.append(Token(type_, word, line, col))
        col += j - i
        i = j

    eof_line, eof_col = eof_position(text)
    res.append(Token(Type.EOF, "", eof_line, eof_col))
    return res
