# not-applicable(cdef, cpdef, cdef class): RUF067 only reports in `__init__` modules; this file is not one, so no construct is reported.

# Not an `__init__` module, so none of this is flagged.
import os

MY_CONSTANT = 5


def python_function():
    return 1


cdef int cdef_function():
    return 1


cpdef int cpdef_function():
    return 2


cdef class Extension:
    cdef int value
