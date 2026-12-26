# PYI061: redundant-none-literal
# Check if redundant None in Literal detection works in Cython.

from typing import Literal

# Python baseline: redundant None literal (bad)
def func1() -> Literal[None]:  # PYI061
    pass

# Python baseline: Better style (OK)
def func2() -> None:
    pass

# Python baseline: negative case (no violation)
def func3() -> Literal[1, 2]:
    pass

# cdef function with parameter annotation
cdef cdef_func(x: Literal[None]):  # PYI061
    pass

# cpdef function with parameter annotation
cpdef cpdef_func(x: Literal[None]):  # PYI061
    pass

# cdef class with Literal[None] in method
cdef class MyClass:
    def method_def(self) -> Literal[None]:  # PYI061
        pass

    cdef cdef_method(self, x: Literal[None]):  # PYI061
        pass

    cpdef cpdef_method(self, x: Literal[None]):  # PYI061
        pass
