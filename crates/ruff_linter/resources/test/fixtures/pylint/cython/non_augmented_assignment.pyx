# Use augmented assignment
x = 1
x = x + 1  # PLR6104

# Cython cdef
cdef aug_assign():
    cdef int x = 1
    x = x + 1  # PLR6104

# Cython cpdef
cpdef aug_assign_cpdef():
    cdef int x = 1
    x = x + 1  # PLR6104

# Cython cdef class
cdef class AugAssigner:
    def aug_method(self):
        cdef int x = 1
        x = x + 1  # PLR6104
        return x

# Cdef function with aug assign
cdef aug_in_cdef():
    cdef int y = 5
    y = y + 2  # PLR6104

# Cpdef function with aug assign
cpdef aug_in_cpdef():
    cdef int z = 10
    z = z - 3  # PLR6104

# Cdef class with aug assign
cdef class AugClass:
    def update(self):
        cdef int val = 7
        val = val * 2  # PLR6104

# An in-place operator inside a `prange` body makes the variable a reduction, so the
# non-augmented form is deliberate there.
from cython.parallel cimport prange
import cython


cdef double prange_private(double[:] data, Py_ssize_t n) nogil:
    cdef Py_ssize_t i, j = 0
    cdef double d = 0
    for i in prange(n):
        d = d + data[i]  # OK
        while j < n:
            j = j + 1  # OK
    d = d + 1  # PLR6104
    return d


def pure_prange(n):
    total = 0
    for i in cython.parallel.prange(n, nogil=True):
        total = total + i  # OK
    for i in range(n):
        total = total + i  # PLR6104
    return total
