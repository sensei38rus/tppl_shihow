import pytest

from .helpers import error_of, interpret, pas


@pytest.mark.parametrize("source", [
    "BEGIN END.",
    "BEGIN ; END.",
    "BEGIN ; ; END.",
    "BEGIN ;;; END.",
    "BEGIN BEGIN END END.",
    "BEGIN BEGIN END; END.",
    "BEGIN BEGIN END; BEGIN END END.",
    "BEGIN BEGIN BEGIN END END END.",
    "begin end.",
    "BEGIN\n\n\n END\n.\n",
])
def test_valid_programs_without_variables(source):
    assert interpret(source) == {}


@pytest.mark.parametrize("source, expected", [
    ("BEGIN x := 1; END.", {"x": 1}),
    ("BEGIN x := 1;; END.", {"x": 1}),
    ("BEGIN ; x := 1 END.", {"x": 1}),
])
def test_valid_programs_with_empty_statements(source, expected):
    assert interpret(source) == expected


def test_valid_nested_parentheses_and_unary():
    assert interpret("BEGIN x := ((((1)))); y := -(-(-1)); z := +-+-2 END.") == {
        "x": 1, "y": -1, "z": 2
    }


@pytest.mark.parametrize("source, line, col, message", [
    # нет разделителя между операторами
    ("BEGIN\n  x := 1\n  y := 2\nEND.", 3, 3, "expected ';'"),
    ("BEGIN x := 1 BEGIN END END.", 1, 14, "expected ';'"),
    ("BEGIN BEGIN END x := 1 END.", 1, 17, "expected ';'"),
    # программа закончилась раньше времени
    ("BEGIN x := 1", 1, 13, "unexpected end of file"),
    ("BEGIN", 1, 6, "unexpected end of file"),
    ("BEGIN x :=", 1, 11, "unexpected end of file"),
    ("BEGIN END", 1, 10, "unexpected end of file"),
    ("BEGIN\n  x := 1\n", 2, 9, "unexpected end of file"),
    ("BEGIN x := (1 + 2", 1, 18, "unexpected end of file"),
    ("", 1, 1, "unexpected end of file"),
    # нет точки / лишнее после точки
    ("BEGIN END. x", 1, 12, "unexpected token 'x'"),
    ("BEGIN END..", 1, 11, "unexpected token '.'"),
    ("BEGIN END. BEGIN END.", 1, 12, "unexpected token 'BEGIN'"),
    # нет := , нет ')'
    ("BEGIN x 1 END.", 1, 9, "expected ':='"),
    ("BEGIN x := (1 + 2 END.", 1, 19, "expected ')'"),
    # ошибки в выражениях
    ("BEGIN x := ; END.", 1, 12, "unexpected token ';'"),
    ("BEGIN x := 1 + * 2 END.", 1, 16, "unexpected token '*'"),
    ("BEGIN x := 1 + END.", 1, 16, "unexpected token 'END'"),
    ("BEGIN x := () END.", 1, 13, "unexpected token ')'"),
    ("BEGIN x := 1 2 END.", 1, 14, "expected 'END'"),
    # BEGIN/END в неверных местах
    ("BEGIN := 1 END.", 1, 7, "expected 'END'"),
    ("BEGIN x := BEGIN END END.", 1, 12, "unexpected token 'BEGIN'"),
    ("END.", 1, 1, "expected 'BEGIN'"),
    ("x := 1.", 1, 1, "expected 'BEGIN'"),
    ("BEGIN END END.", 1, 11, "expected '.'"),
])
def test_syntax_errors(source, line, col, message):
    assert error_of(source) == ("syntax", line, col, message)


def test_program_must_end_with_dot():
    category, *_ = error_of("BEGIN x := 1 END")
    assert category == "syntax"


def test_number_cannot_be_assignment_target():
    category, *_ = error_of("BEGIN 1 := 2 END.")
    assert category == "syntax"


def test_missing_semicolon_between_blocks():
    assert error_of("BEGIN BEGIN END BEGIN END END.")[0] == "syntax"


def test_parser_builds_tree_nodes():
    tree = pas.Parser(pas.tokenizer("BEGIN x := 1 + 2 * 3 END.")).program()
    assert isinstance(tree, pas.Block)
    assign = tree.statements[0]
    assert isinstance(assign, pas.Assign) and assign.name == "x"
    plus = assign.expr
    assert isinstance(plus, pas.BinOp) and plus.op == "+"
    assert isinstance(plus.left, pas.Num) and plus.left.value == 1
    assert isinstance(plus.right, pas.BinOp) and plus.right.op == "*"


def test_parser_left_associativity():
    tree = pas.Parser(pas.tokenizer("BEGIN x := 1 - 2 - 3 END.")).program()
    top = tree.statements[0].expr
    assert top.op == "-" and isinstance(top.left, pas.BinOp) and top.left.op == "-"
    assert isinstance(top.right, pas.Num) and top.right.value == 3


def test_parser_empty_statement_nodes():
    tree = pas.Parser(pas.tokenizer("BEGIN ; END.")).program()
    assert len(tree.statements) == 2
    assert all(isinstance(s, pas.Empty) for s in tree.statements)


def test_parser_literals_int_and_float():
    tree = pas.Parser(pas.tokenizer("BEGIN a := 1; b := 1.0 END.")).program()
    a, b = (s.expr.value for s in tree.statements)
    assert type(a) is int and type(b) is float