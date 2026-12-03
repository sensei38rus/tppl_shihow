from enum import Enum,auto

class Type(Enum):
    BEGIN =  auto()
    END =  auto()
    ID =  auto()
    NUMBER =  auto()
    OP =  auto()
    ASSIGN =  auto()
    SEMI =  auto()
    LPAREN =  auto()
    RPAREN =  auto()
    DOT =  auto()
    EOF = auto()