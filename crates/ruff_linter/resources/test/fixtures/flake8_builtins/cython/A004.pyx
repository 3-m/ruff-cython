# Python case - should fire
from rich import print  # A004

# cdef function case - import that shadows builtin
cdef void cdef_func():
    from os import type  # A004

# cpdef function case - regular import shadowing builtin
cpdef void cpdef_func():
    import sys as format  # A004

# cdef class case - method with import shadowing builtin
cdef class CdefClass:
    def method(self):
        import math as max  # A004

# Negative case - valid import that does not shadow a builtin
import os as operating_system
