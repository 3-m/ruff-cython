# Python baseline - blanket noqa
x = 1  # noqa
# ^ PGH004

# Python baseline - valid noqa with code
y = 1  # noqa: F401

# Python negative case - no noqa comment
z = 1

# Cython cdef function with blanket noqa
cdef int cdef_func():
    cdef int value = 1  # noqa
    # ^ PGH004
    return value

# Cython cpdef function with blanket noqa
cpdef int cpdef_func():
    cdef int value = 1  # noqa
    # ^ PGH004
    return value

# Cython cdef class with noqa in methods
cdef class CythonClass:
    cdef int field
    
    def __init__(self):
        self.field = 1  # noqa
        # ^ PGH004
    
    cdef cdef_method(self):
        cdef int x = 2  # noqa
        # ^ PGH004
        return x
    
    cpdef cpdef_method(self):
        cdef int y = 3  # noqa
        # ^ PGH004
        return y
    
    def regular_method(self):
        cdef int z = 4  # noqa: F841
        return z
