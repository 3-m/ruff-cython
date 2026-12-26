# Test: RUF038 - redundant-bool-literal

from typing import Literal

# Should fire: both True and False in Literal (Python baseline)
def func1(arg1: Literal[True, False]):  # RUF038
    ...

# Python-like function in .pyx file
def func_py_in_pyx(arg1: Literal[True, False]):  # RUF038
    return arg1

# OK: single bool value
def good_func1(arg1: Literal[True]):
    ...

# OK: non-bool values
def good_func2(arg1: Literal["hello", "world"]):
    ...

# Negative case: no diagnostic
def good_func3(arg1: Literal[True, 1]):
    ...

# Cython: cdef function with Literal annotation
cdef void c_func(x: Literal[True, False]):  # RUF038
    pass

# Cython: cpdef function with Literal annotation
cpdef void cp_func(y: Literal[True, False]):  # RUF038
    pass

# Cython: cdef class method
cdef class BoolLiteralClass:
    def method(self, z: Literal[True, False]):  # RUF038
        """Method in cdef class"""
        pass