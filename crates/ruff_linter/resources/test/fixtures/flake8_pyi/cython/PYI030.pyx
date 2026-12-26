# PYI030: unnecessary-literal-union
from typing import Literal

# Python baseline: should fire
x: Literal[1] | Literal[2]  # PYI030

# Python baseline: should NOT fire
y: Literal[1, 2]

# cdef function: should fire
cdef void check_cdef():
    z: Literal["a"] | Literal["b"]  # PYI030

# cpdef function: should fire
cpdef void check_cpdef():
    w: Literal[10] | Literal[20]  # PYI030

# cdef class with annotation: should fire
cdef class MyClass:
    attr: Literal[True] | Literal[False]  # PYI030

# Negative case: merged literals (correct)
def negative_case():
    return Literal[1, 2]
