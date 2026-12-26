# PYI059: generic-not-last-base-class
from typing import Generic, TypeVar

T = TypeVar('T')

# Python baseline
class BadClass(Generic[T], int):  # PYI059
    pass

class GoodClass(int, Generic[T]):
    pass

class OnlyGeneric(Generic[T]):
    pass

# Cdef function - reported (rule checks class definitions at all scopes)
cdef void cdef_func():
    class BadClass(Generic[T], int):  # PYI059
        pass

# Cpdef function - not-applicable (closures inside cpdef functions not yet supported)
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Cdef class - not-applicable (cdef classes cannot have nested class definitions)
# not-applicable(cdef class): cython error "class definition not allowed here"
