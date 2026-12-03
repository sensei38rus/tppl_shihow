"""Общие вспомогательные функции для тестов."""
import os
import subprocess
import sys

import pytest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MAIN = os.path.join(ROOT, "main.py")
if ROOT not in sys.path:
    sys.path.insert(0, ROOT)

import main as pas  
from main import Type 

def run_cli(tmp_path, source, name="input.txt", raw=False):
    """Запускает интерпретатор как отдельный процесс."""
    path = tmp_path / name
    if raw:
        path.write_bytes(source)
    else:
        path.write_text(source, encoding="utf-8")
    proc = subprocess.run(
        [sys.executable, MAIN, name],
        cwd=tmp_path, capture_output=True, text=True,
    )
    return proc.returncode, proc.stdout, proc.stderr


def interpret(source):
    """Весь конвейер в процессе: возвращает словарь корневой области."""
    tokens = pas.tokenizer(source)
    tree = pas.Parser(tokens).program()
    return pas.Interpreter().run(tree)


def error_of(source):
    with pytest.raises(pas.PascalError) as exc:
        interpret(source)
    e = exc.value
    return e.category, e.line, e.col, e.message


def toks(source):
    return [(t.type, t.value) for t in pas.tokenizer(source)][:-1]  # без EOF