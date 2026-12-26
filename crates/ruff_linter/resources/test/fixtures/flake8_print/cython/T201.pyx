# T201: print statement
from libc.math cimport *

# Python's builtin `print` remains visible after a bundled Cython wildcard
# import that does not declare it.
print("builtin after cimport *")  # T201

# Python case: should fire
print("Hello, world!")  # T201

# Cython cpdef case: should fire
cpdef void cython_print():
    print("Hello, world!")  # T201

# Cython cdef case: should fire
cdef void cython_cdef_print():
    print("Hello, world!")  # T201

# Negative case: does not trigger
import sys
sys.stdout.write("not a print call\n")

# Cython class case with def method
cdef class PrintClass:
    def print_method(self):
        print("in method")  # T201
    
    cpdef void cpdef_method(self):
        print("cpdef method")  # T201
