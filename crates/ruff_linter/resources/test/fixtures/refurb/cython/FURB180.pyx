# FURB180: meta-class-abc-meta
# Use ABC instead of ABCMeta as metaclass
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"
# not-applicable(cdef class): cython error "C classes cannot take keyword bases."

from abc import ABCMeta, ABC

# Python baseline - should fire
class PyClass(metaclass=ABCMeta):  # FURB180
    pass

# cdef function with inner class - should fire
cdef int cdef_with_metaclass():
    class CdefInner(metaclass=ABCMeta):  # FURB180
        pass
    return 0

# Negative case - should not fire
class OkClass(ABC):
    pass


