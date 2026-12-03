import pytest

from .helpers import error_of, run_cli


def test_undefined_variable_position_and_message():
    assert error_of("BEGIN\n    x := y + 1\nEND.") == (
        "runtime", 2, 10, "undefined variable 'y'"
    )


def test_self_reference_of_undefined_variable():
    assert error_of("BEGIN x := x + 1 END.") == (
        "runtime", 1, 12, "undefined variable 'x'"
    )


def test_undefined_variable_in_unary_and_parens():
    assert error_of("BEGIN x := -(1 + q) END.")[3] == "undefined variable 'q'"


@pytest.mark.parametrize("expr, col", [
    ("1 / 0", 14),
    ("1 / 0.0", 14),
    ("1.5 / 0", 16),
    ("0 / 0", 14),
    ("1 / (2 - 2)", 14),
    ("1 / (1.5 - 1.5)", 14),
    ("1 / -0", 14),
])
def test_division_by_zero(expr, col):
    assert error_of(f"BEGIN x := {expr} END.") == ("runtime", 1, col, "division by zero")


def test_division_by_zero_position_points_to_operator_on_later_line():
    assert error_of("BEGIN\n    x := 1 / 0\nEND.") == ("runtime", 2, 12, "division by zero")


def test_division_by_zero_via_variable():
    assert error_of("BEGIN z := 0; x := 5 / z END.")[3] == "division by zero"


def test_division_by_zero_in_nested_block():
    assert error_of("BEGIN BEGIN x := 1 / 0 END END.")[0] == "runtime"


def test_runtime_error_stops_execution(tmp_path):
    rc, out, err = run_cli(tmp_path, "BEGIN x := 1; y := 1 / 0; z := 3 END.")
    assert rc == 1
    assert out == ""
    assert "runtime: division by zero" in err


def test_error_message_format_in_stderr(tmp_path):
    rc, out, err = run_cli(tmp_path, "BEGIN x := 1 @ END.", name="prog.pas")
    assert rc == 1
    assert out == ""
    assert err.strip() == "prog.pas:1:14: lexical: unexpected character '@'"