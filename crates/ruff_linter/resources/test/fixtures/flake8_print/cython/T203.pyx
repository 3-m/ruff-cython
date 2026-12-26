# T203: pprint statement

from pprint import pprint

# Python case: should fire
pprint("Hello, world!")  # T203

# Cython cpdef case: should fire
cpdef void cython_pprint():
    pprint("Hello, world!")  # T203

# Cython cdef case: should fire
cdef void cython_cdef_pprint():
    pprint("Hello, world!")  # T203

# Negative case: does not trigger
import sys
sys.stdout.write("not a pprint call\n")

# Cython class case with def method
cdef class PPrintClass:
    def pprint_method(self):
        pprint("in method")  # T203
    
    cpdef void cpdef_method(self):
        pprint("cpdef method")  # T203
