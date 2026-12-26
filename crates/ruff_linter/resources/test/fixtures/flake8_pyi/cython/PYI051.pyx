# PYI051: redundant-literal-union
from typing import Literal, Union

# Python baseline - reported
def py_func(x: Literal["a"] | str):  # PYI051
    pass

def py_func_typing_union(x: Union[Literal[1], int]):  # PYI051
    pass

# Cdef function - reported
cdef void cdef_func(x: Literal["a"] | str):  # PYI051
    pass

# Cpdef function - reported
cpdef void cpdef_func(x: Union[Literal[b"a"], bytes]):  # PYI051
    pass

# Cdef class - reported
cdef class Holder:
    def method(self, x: Literal[1] | int):  # PYI051
        pass

    cdef void c_method(self, x: Literal["a"] | str):  # PYI051
        pass

# Module-level - reported
field: Literal["a"] | str  # PYI051

# Negative cases: the literal and builtin types don't overlap
def no_overlap(x: Literal["a"] | int, y: Literal["a", "b"]):
    pass
