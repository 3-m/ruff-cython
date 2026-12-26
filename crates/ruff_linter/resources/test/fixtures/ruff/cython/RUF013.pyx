from typing import Optional


# Python case - should fire
def python_implicit(param: int = None):  # RUF013
    return param


# Cython cdef function - should fire
cdef object cdef_implicit(implicit: int = None):  # RUF013
    return implicit


# Cython cpdef function - should fire
cpdef object cpdef_implicit(implicit: int = None):  # RUF013
    return implicit


cpdef object cpdef_with_explicit(implicit: int = None, explicit: Optional[str] = None):  # RUF013
    return implicit


cdef object cdef_with_optional(first: int = None, second: Optional[str] = None):  # RUF013
    return first


cdef class Widget:
    cdef int value
    
    def method(self, implicit: int = None):  # RUF013
        return implicit


# Negative case - should not fire
def negative_case(x: int = 0):
    return x
