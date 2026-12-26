from B018_api cimport initialize
import sys

initialize

sys  # B018

cdef int value = 1
value  # B018

# Naming a C function without parentheses calls it, as C API import macros do. A
# C variable named on its own is still a useless expression.
cdef extern from "api.h":
    void import_api()
    int api_version

import_api
api_version  # B018

# Test inside cdef function
cdef void cdef_func():
    cdef int x = 1
    x  # B018

# Test inside cpdef function
cpdef void cpdef_func():
    cdef int y = 2
    y  # B018

# Test inside cdef class
cdef class MyClass:
    def method(self):
        z = 3
        z  # B018
