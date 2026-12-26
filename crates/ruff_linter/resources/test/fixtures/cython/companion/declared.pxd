# Declarations that `declared.pyx` gets without importing anything.
from libc.stdio cimport printf

cdef int counter

ctypedef unsigned long ulong_t

cdef enum Flavour:
    SWEET
    SOUR

cdef double scale(double value)
