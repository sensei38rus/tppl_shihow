class Num:
    def __init__(self, value):
        self.value = value


class Var:
    def __init__(self, name, token):
        self.name = name
        self.line = token.line
        self.col = token.col


class UnOp:
    def __init__(self, op, operand):
        self.op = op
        self.operand = operand


class BinOp:
    def __init__(self, op, left, right, token):
        self.op = op
        self.left = left
        self.right = right
        self.line = token.line
        self.col = token.col


class Assign:
    def __init__(self, name, expr):
        self.name = name
        self.expr = expr

class Print:
    def __init__(self, val,):
        self.val = val

class Block:
    def __init__(self, statements):
        self.statements = statements


class Empty:
    pass