# `cdef` and `cpdef` functions and extension types are definitions, so they need the
# same blank lines as `def` and `class`.
cimport cython


@cython.boundscheck(False)
cdef int first(int[:] values):
    return values[0]


cdef class Point:
    cdef double x

    cdef double norm(self):
        return self.x

    cpdef void scale(self, double factor):
        self.x *= factor


cdef public api int exported(int value) except? -1 nogil:
    return value


# Declarations are not definitions, so they need no blank lines around them.
cdef int count = 0
cdef object callback = lambda: 0
cdef int[:] view = None
cdef struct Size:
    int width
cdef extern from "math.h":
    double cos(double)
ctypedef double real


before = 1
# v E302
cdef int missing_before():
    return 0
# v E305
after = 1


cdef class Methods:
    cdef int a(self):
        return 1
    # v E301
    cdef int b(self):
        return 2


@cython.cdivision(True)
# v2 E304

cdef int after_decorator():
    return 0
