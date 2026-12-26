from libc.math cimport sqrt
import os

cdef int counter = 0


cdef int c_function(int counter):  # PLW0621
    return counter


cpdef double cp_function(double value):
    cdef double sqrt = value  # PLW0621
    return sqrt


cdef class Extension:
    cdef int size

    cdef void method(self, int size):  # Extension attributes are not module-level names.
        cdef object os  # PLW0621
        os = size


def python_function(int counter):  # PLW0621
    return counter


cdef void loop(int n):
    cdef int i
    for i from 0 <= i < n:
        pass
