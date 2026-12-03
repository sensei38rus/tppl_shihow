import json
import subprocess
import sys

import pytest

from .helpers import MAIN, run_cli


SUCCESS_EXAMPLES = [
    ("BEGIN\nEND.", "{}"),
    (
        "BEGIN\n  x := 2 + 3 * (2 + 3);\n"
        "  y := 2 / 2 - 2 + 3 * ((1 + 1) + (1 + 1));\nEND.",
        '{"x": 17, "y": 11.0}',
    ),
    (
        "BEGIN\n  y := 2;\n  BEGIN\n    a := 3;\n    a := a;\n"
        "    b := 10 + a + 10 * y / 4;\n    c := a - b\n  END;\n  x := 11;\nEND.",
        '{"x": 11, "y": 2}',
    ),
    ("BEGIN\n  a := -7 / 2;\n  b := +3 * -2;\nEND.", '{"a": -3.5, "b": -6}'),
    (
        "BEGIN\n  a := 1.5;\n  b := a * 2;\n  c := 1 / 4;\n  d := a + 1;\n  e := 4 / 2\nEND.",
        '{"a": 1.5, "b": 3.0, "c": 0.25, "d": 2.5, "e": 2.0}',
    ),
    (
        "BEGIN\n  x := 1;\n  BEGIN\n    x := x + 1;\n    y := 10\n  END;\n  z := x\nEND.",
        '{"x": 2, "z": 2}',
    ),
]


@pytest.mark.parametrize("source, expected", SUCCESS_EXAMPLES)
def test_cli_success_examples(tmp_path, source, expected):
    rc, out, err = run_cli(tmp_path, source)
    assert rc == 0
    assert out == expected + "\n"
    assert err == ""


ERROR_EXAMPLES = [
    ("BEGIN\n    x := y + 1\nEND.", "input.txt:2:10: runtime: undefined variable 'y'"),
    ("BEGIN\n    x := 1 / 0\nEND.", "input.txt:2:12: runtime: division by zero"),
    ("BEGIN\n  x := 1\n    y := 2\nEND.", "input.txt:3:5: syntax: expected ';'"),
]


@pytest.mark.parametrize("source, expected_err", ERROR_EXAMPLES)
def test_cli_error_examples(tmp_path, source, expected_err):
    rc, out, err = run_cli(tmp_path, source)
    assert rc == 1
    assert out == ""
    assert err.strip() == expected_err


def test_cli_missing_file(tmp_path):
    proc = subprocess.run(
        [sys.executable, MAIN, "nope.pas"], cwd=tmp_path, capture_output=True, text=True
    )
    assert proc.returncode == 1
    assert proc.stdout == ""
    assert proc.stderr.strip() != ""


def test_cli_no_arguments(tmp_path):
    proc = subprocess.run([sys.executable, MAIN], cwd=tmp_path, capture_output=True, text=True)
    assert proc.returncode == 1
    assert proc.stdout == ""
    assert proc.stderr.strip() != ""


def test_cli_unreadable_file(tmp_path):
    rc, out, err = run_cli(tmp_path, b"\xff\xfe\x00BEGIN END.", raw=True)
    assert rc == 1
    assert out == ""
    assert err.strip() != ""


def test_cli_crlf_line_endings(tmp_path):
    src = b"BEGIN\r\n  x := 1;\r\n  y := x + 1\r\nEND.\r\n"
    rc, out, err = run_cli(tmp_path, src, raw=True)
    assert rc == 0
    assert json.loads(out) == {"x": 1, "y": 2}


def test_cli_crlf_error_position(tmp_path):
    src = b"BEGIN\r\n  x := 1\r\n  y := 2\r\nEND.\r\n"
    rc, out, err = run_cli(tmp_path, src, raw=True)
    assert rc == 1
    assert err.strip() == "input.txt:3:3: syntax: expected ';'"