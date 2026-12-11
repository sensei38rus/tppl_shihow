from src.tokenizer import Token
from src.type import Type
from src.error import Syntax
from src.nodes import Num, Var, Block, BinOp, UnOp, Assign, Empty, Print
class Parser:
    def __init__(self, tokens):
        self.tokens = tokens
        self.pos = 0

    @property
    def cur(self) -> Token:
        return self.tokens[self.pos]

    def advance(self) -> Token:
        tok = self.cur
        if tok.type != Type.EOF:
            self.pos += 1
        return tok

    def fail(self, expected=None):
        tok = self.cur
        if tok.type == Type.EOF:
            raise Syntax("unexpected end of file", tok.line, tok.col)
        if expected is not None:
            raise Syntax(f"expected '{expected}'", tok.line, tok.col)
        raise Syntax(f"unexpected token '{tok.value}'", tok.line, tok.col)

    def eat(self, type_, shown):
        if self.cur.type != type_:
            self.fail(shown)
        return self.advance()

    # program ::= complex_statement DOT
    def program(self):
        node = self.complex_statement()
        self.eat(Type.DOT, ".")
        if self.cur.type != Type.EOF:
            self.fail()
        return node

    # complex_statement ::= BEGIN statement_list END
    def complex_statement(self):
        self.eat(Type.BEGIN, "BEGIN")
        stmts = self.statement_list()
        self.eat(Type.END, "END")
        return Block(stmts)

    # statement_list ::= statement { SEMI statement }
    def statement_list(self):
        stmts = [self.statement()]
        while self.cur.type == Type.SEMI:
            self.advance()
            stmts.append(self.statement())
        if self.cur.type in (Type.ID, Type.BEGIN):
            # новый оператор начался без разделителя
            self.fail(";")
        return stmts

    # statement ::= complex_statement | assignment | empty
    def statement(self):
        if self.cur.type == Type.BEGIN:
            return self.complex_statement()
        if self.cur.type == Type.ID:
            return self.assignment()
        if self.cur.type == Type.OP and self.cur.value.lower() == "print":
            return self.print()
        return Empty()

    def print(self):
        self.eat(Type.OP, "print")
        return Print(self.expr())

    # assignment ::= variable ASSIGN expr
    def assignment(self):
        name = self.advance().value
        self.eat(Type.ASSIGN, ":=")
        return Assign(name, self.expr())

    # expr ::= term { ('+' | '-') term }
    def expr(self):
        node = self.term()
        while self.cur.type == Type.OP and self.cur.value in "+-":
            op = self.advance()
            node = BinOp(op.value, node, self.term(), op)
        return node

    # term ::= factor { ('*' | '/') factor }
    def term(self):
        node = self.factor()
        while self.cur.type == Type.OP and self.cur.value in "*/mod":
            op = self.advance()
            node = BinOp(op.value, node, self.factor(), op)
        return node

    # factor ::= ('+' | '-') factor | NUMBER | LPAREN expr RPAREN | variable
    def factor(self):
        tok = self.cur
        if tok.type == Type.OP and tok.value in "+-":
            self.advance()
            return UnOp(tok.value, self.factor())
        # if tok.type == Type.OP and tok.value.lower() == "print":  
        #     self.advance()
        #     return Print(self.factor())
        if tok.type == Type.NUMBER:
            self.advance()
            return Num(float(tok.value) if "." in tok.value else int(tok.value))
        if tok.type == Type.LPAREN:
            self.advance()
            node = self.expr()
            self.eat(Type.RPAREN, ")")
            return node
        if tok.type == Type.ID:
            self.advance()
            return Var(tok.value, tok)
        self.fail()