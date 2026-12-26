# distutils: language = c++
# A cimport whose only use is inside a C type or a C declarator is used.
from libcpp.vector cimport vector
from libcpp.string cimport string

cdef vector[int] counts
cdef string name


# A cimport nothing mentions is unused, exactly as a Python import would be.
from libcpp.map cimport map  # F401


# Cython keeps the C and the Python namespace apart: when we cimport a name,
# the C side uses it; an import of the same name on the Python side is separate.
cimport cython


# Ordinary Python imports behave as they do in a .py file.
import os  # F401
import sys

print(sys.argv)


# A cimport used only as a decorator is used.
cimport cython


@cython.boundscheck(False)
def f():
    pass


# A C type on a `cdef` parameter counts as a use.
from libcpp.pair cimport pair


cdef g(pair[int, int] p):
    return p


# An import used only by an unevaluated `typeof` operand is still used.
from cython cimport typeof
import math as math_for_typeof


def imported_operand():
    return typeof(math_for_typeof)


# Cython provides names such as `Py_ssize_t` and `size_t` without a declaration, but they may
# also be cimported. A cimported one is used by a declaration that names it.
from cython cimport Py_ssize_t
from libc.stddef cimport size_t

cdef Py_ssize_t index
cdef size_t length


# The same name is unused when nothing declares it, even though Cython would provide it.
from libc.stddef cimport ptrdiff_t  # F401


# Test F401 in cdef function
cdef int cdef_test():
    import json  # F401
    return 0


# Test F401 in cpdef function
cpdef int cpdef_test():
    import csv  # F401
    return 0


# Test F401 in cdef class method
cdef class CdefClass:
    def method(self):
        import unused_method  # F401
        return 0
