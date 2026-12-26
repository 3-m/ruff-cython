# PYI064: Redundant Final[Literal[...]]
# Final[Literal[...]] is redundant, should just use Literal[...]

from typing import Final, Literal

# Python baseline: should fire
x: Final[Literal[42]]  # PYI064

# Python baseline: should NOT fire
y: Literal[42]

# cdef function: should fire
cdef void check_cdef():
    z: Final[Literal["hello"]]  # PYI064

# cpdef function: should fire
cpdef void check_cpdef():
    w: Final[Literal[True]]  # PYI064

# cdef class attribute: should fire
cdef class MyClass:
    attr: Final[Literal["constant"]]  # PYI064

    # cdef class method: should fire
    def method_def(self):
        s: Final[Literal[99]]  # PYI064

# Negative case: just Literal
def negative_case():
    return Literal[1, 2]
