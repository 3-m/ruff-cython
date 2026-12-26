# Python-style usage (should fire)
def f():
    import os  # PLC0415

# Cython: cdef function (should fire)
cdef void cdef_func():
    import sys  # PLC0415

# cpdef function (should fire)
cpdef cpdef_func():
    import json  # PLC0415

# Cython: cdef class method (should fire)
cdef class MyClass:
    def method(self):
        import os  # PLC0415
