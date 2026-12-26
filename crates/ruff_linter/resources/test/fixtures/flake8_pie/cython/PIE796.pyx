# PIE796: non-unique-enums - enum members with same value

from enum import Enum

# Python baseline
class Colors(Enum):
    RED = 1
    BLUE = 1  # PIE796

# Negative: different values
class UniqueColors(Enum):
    RED = 1
    BLUE = 2
    GREEN = 3

# cdef function
cdef int cdef_fn():
    class LocalEnum(Enum):
        A = 1
        B = 1  # PIE796
    return 1

# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# not-applicable(cdef class): cython error "First base of 'MyEnum' is not an extension type"





