# Python baseline - blanket type:ignore
x = 1  # type: ignore
# ^ PGH003

# Python baseline - valid type:ignore with code
y = 1  # type: ignore[attr-defined]

# Python negative case - no type:ignore comment
z = 1

# Cython cdef function with blanket type:ignore
cdef int cdef_func():
    cdef int value = 1  # type: ignore
    # ^ PGH003
    return value

# Cython cpdef function with blanket type:ignore
cpdef int cpdef_func():
    cdef int value = 1  # type: ignore
    # ^ PGH003
    return value

# Cython cdef class with type:ignore in methods
cdef class CythonClass:
    cdef int field
    
    def __init__(self):
        self.field = 1  # type: ignore
        # ^ PGH003
    
    cdef cdef_method(self):
        cdef int x = 2  # type: ignore
        # ^ PGH003
        return x
    
    cpdef cpdef_method(self):
        cdef int y = 3  # type: ignore
        # ^ PGH003
        return y
    
    def regular_method(self):
        cdef int z = 4  # type: ignore[assignment]
        return z
