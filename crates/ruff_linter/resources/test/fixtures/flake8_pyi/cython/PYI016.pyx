# PYI016: duplicate-union-member
# The fix is withheld in Cython: `int` and `float` annotations are type-tested or C-typed, so
# collapsing `int | int` to `int` would change how the argument is converted.
from typing import Union

# Python baseline - reported
def py_func(x: int | int):  # PYI016
    pass

def py_func_typing_union(x: Union[str, str]):  # PYI016
    pass

# Cdef function - reported
cdef void cdef_func(x: int | int):  # PYI016
    pass

# Cpdef function - reported
cpdef void cpdef_func(x: Union[float, float]):  # PYI016
    pass

# Cdef class - reported
cdef class Holder:
    def method(self, x: str | int | str):  # PYI016
        pass

    cdef void c_method(self, x: int | int):  # PYI016
        pass

# Module-level - reported
field: str | str  # PYI016

# Negative cases
def no_duplicates(x: int | str, y: Union[int, str]):
    pass
