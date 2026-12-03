import pytest

from .helpers import Type, error_of, pas, toks


def test_lexer_all_token_kinds():
    assert toks("BEGIN x := (1 + 2.5) * y / 3 - 4; END.") == [
        (Type.BEGIN, "BEGIN"), (Type.ID, "x"), (Type.ASSIGN, ":="), (Type.LPAREN, "("),
        (Type.NUMBER, "1"), (Type.OP, "+"), (Type.NUMBER, "2.5"), (Type.RPAREN, ")"),
        (Type.OP, "*"), (Type.ID, "y"), (Type.OP, "/"), (Type.NUMBER, "3"), (Type.OP, "-"),
        (Type.NUMBER, "4"), (Type.SEMI, ";"), (Type.END, "END"), (Type.DOT, "."),
    ]


def test_lexer_no_spaces_needed():
    assert toks("x:=1;y:=(x)") == [
        (Type.ID, "x"), (Type.ASSIGN, ":="), (Type.NUMBER, "1"), (Type.SEMI, ";"),
        (Type.ID, "y"), (Type.ASSIGN, ":="), (Type.LPAREN, "("), (Type.ID, "x"), (Type.RPAREN, ")"),
    ]


@pytest.mark.parametrize("word", ["BEGIN", "Begin", "begin", "bEgIn"])
def test_lexer_begin_case_insensitive(word):
    assert toks(word) == [(Type.BEGIN, word)]


@pytest.mark.parametrize("word", ["END", "End", "end", "eNd"])
def test_lexer_end_case_insensitive(word):
    assert toks(word) == [(Type.END, word)]


@pytest.mark.parametrize("word", ["beginx", "endx", "_begin", "begin1", "x_1", "_", "_a1B"])
def test_lexer_identifiers(word):
    assert toks(word) == [(Type.ID, word)]


def test_lexer_number_forms():
    assert toks("12 0.5 12.75") == [(Type.NUMBER, "12"), (Type.NUMBER, "0.5"), (Type.NUMBER, "12.75")]


def test_lexer_leading_dot_is_dot_then_number():
    assert toks(".5") == [(Type.DOT, "."), (Type.NUMBER, "5")]


def test_lexer_trailing_dot_is_number_then_dot():
    assert toks("5.") == [(Type.NUMBER, "5"), (Type.DOT, ".")]


def test_lexer_second_dot_not_part_of_number():
    assert toks("1.5.2") == [(Type.NUMBER, "1.5"), (Type.DOT, "."), (Type.NUMBER, "2")]


def test_lexer_exponent_not_supported():
    assert toks("1e3") == [(Type.NUMBER, "1"), (Type.ID, "e3")]


def test_lexer_sign_is_separate_token():
    assert toks("-5") == [(Type.OP, "-"), (Type.NUMBER, "5")]


def test_lexer_positions():
    tokens = pas.tokenizer("BEGIN\n  x := 1\nEND.")
    pos = [(t.type, t.line, t.col) for t in tokens]
    assert pos == [
        (Type.BEGIN, 1, 1), (Type.ID, 2, 3), (Type.ASSIGN, 2, 5), (Type.NUMBER, 2, 8),
        (Type.END, 3, 1), (Type.DOT, 3, 4), (Type.EOF, 3, 5),
    ]


def test_lexer_tabs_and_newlines_are_whitespace():
    assert toks("x\t:=\n1") == [(Type.ID, "x"), (Type.ASSIGN, ":="), (Type.NUMBER, "1")]


def test_lexer_eof_position_with_trailing_newline():
    tokens = pas.tokenizer("BEGIN\n  x := 1\n")
    assert (tokens[-1].type, tokens[-1].line, tokens[-1].col) == (Type.EOF, 2, 9)


def test_lexer_eof_position_empty_text():
    tokens = pas.tokenizer("")
    assert [(t.type, t.line, t.col) for t in tokens] == [(Type.EOF, 1, 1)]


@pytest.mark.parametrize("source, line, col", [
    ("BEGIN x := 1 : 2 END.", 1, 14),     # одиночное ':'
    ("BEGIN x : = 1 END.", 1, 9),         # ':' и '=' раздельно
    ("BEGIN x := 1 @ END.", 1, 14),
    ("BEGIN\n  x := 1 \\ 2\nEND.", 2, 10),  # '\' не входит в таблицу токенов
    ("BEGIN x := 1 { c } END.", 1, 14),   # комментарии не поддерживаются
    ("BEGIN x := 'a' END.", 1, 12),
    ("BEGIN x := 1; y := 2 # c\nEND.", 1, 22),
])
def test_lexical_errors(source, line, col):
    category, l, c, _ = error_of(source)
    assert (category, l, c) == ("lexical", line, col)


def test_lexical_error_reported_before_syntax_error():
    # токенизация завершается до разбора
    category, line, col, _ = error_of("BEGIN x := := 1 @ END.")
    assert category == "lexical"