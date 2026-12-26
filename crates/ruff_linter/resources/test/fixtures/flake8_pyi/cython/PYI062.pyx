# PYI062: duplicate-literal-member
from typing import Literal

# Python baseline: should fire
x: Literal["a", "b", "a"]  # PYI062

# Python baseline: should NOT fire
y: Literal["a", "b"]

# cdef function: should fire
cdef void check_cdef():
    z: Literal[1, 2, 1]  # PYI062

# cpdef function: should fire
cpdef void check_cpdef():
    w: Literal[True, False, True]  # PYI062

# cdef class with attribute: should fire
cdef class MyClass:
    attr: Literal[1, 2, 1]  # PYI062

# cdef class method: should fire
    def method_def(self):
        s: Literal["x", "y", "x"]  # PYI062

# Negative case: no duplicates
def negative_case():
    return Literal[1, 2, 3]
