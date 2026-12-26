cimport cython


# Function declarations without a body are not definitions, so they need no blank lines.
cdef int first(int n)
cdef int second(int n)


# A decorated declaration is separated like a definition.
@cython.locals(total=cython.int)
cpdef int summed(int n)
cdef int third(int n)  # E305
@cython.locals(total=cython.int)  # E302
cpdef int fourth(int n)
