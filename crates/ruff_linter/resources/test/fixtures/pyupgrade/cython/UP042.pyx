# UP042: replace-str-enum

from enum import Enum

# Python baseline: Simple Python class inheriting from str and Enum (should fire)
class StrEnumPython(str, Enum):  # UP042
    pass

# Python class with nested definition inside def function
def process_enums_def() -> None:
    class LocalStrEnumDef(str, Enum):  # UP042
        X = "x"

# Cython: class definition inside cdef function
cdef void process_enums_cdef():
    class LocalStrEnumCdef(str, Enum):  # UP042
        X = "x"

# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"
# not-applicable(cdef class): cython error "class definition not allowed here"

# No diagnostic - regular Enum (not inheriting from str)
class RegularEnum(Enum):
    X = 1
