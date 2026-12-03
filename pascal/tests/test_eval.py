import json

import pytest

from .helpers import interpret, run_cli


@pytest.mark.parametrize("expr, expected", [
    ("1 + 2 * 3", 7),
    ("(1 + 2) * 3", 9),
    ("2 * 3 + 4", 10),
    ("10 - 4 - 3", 3),            # левая ассоциативность
    ("10 - (4 - 3)", 9),
    ("8 / 2 / 2", 2.0),           # левая ассоциативность
    ("2 * 3 / 4", 1.5),
    ("-3", -3),
    ("+3", 3),
    ("- -3", 3),
    ("-(2 + 3)", -5),
    ("2 - -3", 5),
    ("2 * -3", -6),
    ("-2 * -3", 6),
    ("-2 + 5", 3),
    ("1 - 2 - 3 - 4", -8),
    ("0", 0),
    ("007", 7),
])
def test_arithmetic_values(expr, expected):
    result = interpret(f"BEGIN x := {expr} END.")["x"]
    assert result == expected


@pytest.mark.parametrize("expr, expected_type", [
    ("1", int),
    ("1.0", float),
    ("0.5", float),
    ("1 + 2", int),
    ("1 + 2.0", float),
    ("1.0 + 2", float),
    ("2 * 3", int),
    ("2 * 3.0", float),
    ("3 - 1", int),
    ("3 - 1.0", float),
    ("-1", int),
    ("-1.0", float),
    ("+1", int),
    ("+1.0", float),
    ("4 / 2", float),             # деление всегда вещественное
    ("2 / 2", float),
    ("1 / 4", float),
    ("-7 / 2", float),
    ("4.0 / 2", float),
    ("2 + 4 / 2", float),         # int + float -> float
])
def test_result_types(expr, expected_type):
    result = interpret(f"BEGIN x := {expr} END.")["x"]
    assert type(result) is expected_type


def test_division_values():
    r = interpret("BEGIN a := 2 / 2; b := 10 / 4; c := -7 / 2; d := 1 / 4 END.")
    assert r == {"a": 1.0, "b": 2.5, "c": -3.5, "d": 0.25}


def test_float_arithmetic_output_formatting(tmp_path):
    rc, out, _ = run_cli(tmp_path, "BEGIN a := 1.0; b := 1.5 * 2; c := 3 END.")
    assert rc == 0
    assert out.strip() == '{"a": 1.0, "b": 3.0, "c": 3}'


def test_output_keys_sorted(tmp_path):
    rc, out, _ = run_cli(tmp_path, "BEGIN z := 1; a := 2; m := 3; b := 4 END.")
    assert rc == 0
    assert out.strip() == '{"a": 2, "b": 4, "m": 3, "z": 1}'
    assert list(json.loads(out)) == ["a", "b", "m", "z"]


def test_output_is_single_line(tmp_path):
    rc, out, _ = run_cli(tmp_path, "BEGIN x := 1; y := 2 END.")
    assert rc == 0
    assert out.count("\n") == 1 and out.endswith("\n")


def test_identifiers_are_case_sensitive():
    assert interpret("BEGIN x := 1; X := 2 END.") == {"x": 1, "X": 2}


def test_keywords_prefix_identifiers_are_variables():
    assert interpret("BEGIN beginx := 1; endx := 2 END.") == {"beginx": 1, "endx": 2}


def test_underscore_identifiers():
    assert interpret("BEGIN _a := 1; _b1 := _a + 1 END.") == {"_a": 1, "_b1": 2}


def test_reassignment_and_self_reference():
    assert interpret("BEGIN x := 1; x := x + 1; x := x * 10 END.") == {"x": 20}


def test_variable_copy():
    assert interpret("BEGIN a := 5; b := a; a := 7 END.") == {"a": 7, "b": 5}


def test_right_side_evaluated_before_assignment():
    assert interpret("BEGIN x := 2; x := x * x + x END.") == {"x": 6}


def test_empty_statements_do_not_affect_result():
    assert interpret("BEGIN ; x := 1; ; ; y := 2; END.") == {"x": 1, "y": 2}


def test_large_integers_are_exact():
    assert interpret("BEGIN x := 123456789012345678901234567890 * 10 END.") == {
        "x": 1234567890123456789012345678900
    }