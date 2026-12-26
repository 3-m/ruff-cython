# E221: multiple-spaces-before-operator

# Python baseline
x  = 1  # E221

# cdef function
cdef int cdef_func():
    y  = 1  # E221
    return 0

# cpdef function
cpdef int cpdef_func():
    z  = 1  # E221
    return 0

# cdef class
cdef class MyClass:
    def method(self):
        a  = 1  # E221
    cdef int cdef_method(self):
        b  = 1  # E221
        return 0

# Negative case
x = 1
