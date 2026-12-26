# E112: no-indented-block
#
# This fixture is intentionally invalid Python and Cython, like E11.py: E112 reports a block
# opener whose body is not indented, which the compiler rejects.

# Python baseline
if True:
x = 1  # E112

# cdef function
cdef int cdef_func():
    if True:
    y = 1  # E112
    return 0

# cpdef function
cpdef int cpdef_func():
    if True:
    z = 1  # E112
    return 0

# cdef class
cdef class MyClass:
    cdef int cdef_method(self):
        if True:
        a = 1  # E112
        return 0

    cpdef int cpdef_method(self):
        if True:
        b = 1  # E112
        return 0

# Negative case
if True:
    x = 2
