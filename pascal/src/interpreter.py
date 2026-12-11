from src.error import Runtime
from src.nodes import Num, Var, Block, BinOp, UnOp, Assign, Empty, Print
class Interpreter:
    def __init__(self):
        self.scopes = []     # стек областей видимости
        self.root = {}

    def run(self, program) -> dict:
        self.exec_stmt(program)
        return self.root

    def exec_stmt(self, node):
        if isinstance(node, Block):
            scope = {}
            if not self.scopes:
                self.root = scope
            self.scopes.append(scope)
            for stmt in node.statements:
                self.exec_stmt(stmt)
            self.scopes.pop()
        elif isinstance(node, Assign):
            value = self.eval(node.expr)
            for scope in reversed(self.scopes):
                if node.name in scope:
                    scope[node.name] = value
                    return
            self.scopes[-1][node.name] = value
        elif isinstance(node, Print):
            value = self.eval(node.val)
            print(f"Print: {value}")
        # Empty: ничего не делаем

    def eval(self, node):
        if isinstance(node, Num):
            return node.value
        if isinstance(node, Var):
            for scope in reversed(self.scopes):
                if node.name in scope:
                    return scope[node.name]
            raise Runtime(f"undefined variable '{node.name}'", node.line, node.col)
        if isinstance(node, UnOp):
            value = self.eval(node.operand)
            return -value if node.op == "-" else +value
        if isinstance(node, BinOp):
            left = self.eval(node.left)
            right = self.eval(node.right)
            if node.op == "+":
                return left + right
            if node.op == "-":
                return left - right
            if node.op == "*":
                return left * right
            if right == 0:
                raise Runtime("division by zero", node.line, node.col)
            
            if node.op == "mod":
                return left % right
            
            return left / right          # деление всегда вещественное
        raise RuntimeError(f"unknown node {node!r}")