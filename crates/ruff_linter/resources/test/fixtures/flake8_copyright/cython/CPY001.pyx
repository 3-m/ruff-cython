# not-applicable(cdef, cpdef, cdef class): rule scope "Checks for the absence of copyright notices within Python files"
# ^ CPY001

import os

# Python baseline: no copyright
def python_func():
    """Python baseline function."""
    pass

cdef int cdef_value

cdef int cdef_func():
    return 42

cpdef int cpdef_func():
    return 42

cdef class CdefClass:
    """A cdef class."""
    cdef int value
    
    def __init__(self):
        self.value = 0
    
    cdef int cdef_method(self):
        return self.value
    
    cpdef int cpdef_method(self):
        return self.value * 2
