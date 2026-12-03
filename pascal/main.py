import json
import os
import sys
from src.tokenizer import Token, tokenizer
from src.type import Type
from src.error import Lexical, Syntax, Runtime, PascalError
from src.nodes import Num, Var, Block, BinOp, UnOp, Assign, Empty
from src.parser import Parser
from src.interpreter import Interpreter


def main():
    sys.setrecursionlimit(20000)
    args = sys.argv
    if len(args) < 2:
        print("No argument was passed", file=sys.stderr)
        sys.exit(1)
    path = args[1]
    if not os.path.exists(path):
        print(f"{path}: no such file", file=sys.stderr)
        sys.exit(1)
    try:
        with open(path, "r", encoding="utf-8") as f:
            text = f.read()
    except (OSError, UnicodeDecodeError) as e:
        print(f"{path}: cannot read file: {e}", file=sys.stderr)
        sys.exit(1)

    try:
        tokens = tokenizer(text)
        tree = Parser(tokens).program()
        result = Interpreter().run(tree)
    except PascalError as e:
        print(f"{path}:{e.line}:{e.col}: {e.category}: {e.message}", file=sys.stderr)
        sys.exit(1)

    print(json.dumps(result, sort_keys=True))


if __name__ == "__main__":
    main()
