# E113: unexpected-indentation
#
# This fixture is intentionally invalid Python and Cython, like E11.py: E113 reports a statement
# that is indented without a block opener, which the compiler rejects.

# Python baseline
x = 1
    y = 2  # E113

# cdef function
cdef int cdef_func():
    a = 1
        b = 2  # E113
    return 0

# cpdef function
cpdef int cpdef_func():
    c = 1
        d = 2  # E113
    return 0

# cdef class
cdef class MyClass:
    cdef int cdef_method(self):
        e = 1
            f = 2  # E113
        return 0

    cpdef int cpdef_method(self):
        g = 1
            h = 2  # E113
        return 0

# Negative case
z = 1
w = 2
