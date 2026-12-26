# RUF102: invalid-rule-code

# Python case - invalid code should be flagged
import os  # noqa: XYZ999
# ^ RUF102

# Valid noqa should not fire
import sys  # noqa: E402


# Cython: cdef function - should report invalid code
cdef int foo():
    import re  # noqa: X0001
    # ^ RUF102
    return 0


# Cython: cpdef function - should report invalid code
cpdef int bar():
    import json  # noqa: Y0002
    # ^ RUF102
    return 1


# Cython: cdef class method - should report invalid code
cdef class MyClass:
    def method(self):
        import math  # noqa: Z0003
        # ^ RUF102
        return 2
