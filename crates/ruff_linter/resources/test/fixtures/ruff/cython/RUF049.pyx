# not-applicable(cdef, cpdef): cython error "Cdef functions cannot take arbitrary decorators."
# not-applicable(cdef class): cython error "First base of 'CythonClass' is not an extension type"

from dataclasses import dataclass
from enum import Enum

@dataclass  # RUF049
class E(Enum):
    A = 1
    B = 2

# Python dataclass + Enum in .pyx
@dataclass  # RUF049
class CythonE(Enum):
    X = 1
    Y = 2

# OK: Enum without dataclass
class RegularEnum(Enum):
    A = 1
    B = 2

# OK: dataclass without Enum
@dataclass
class RegularDataclass:
    x: int
