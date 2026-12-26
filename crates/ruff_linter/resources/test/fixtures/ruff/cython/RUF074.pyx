from abc import abstractmethod
import functools

# not-applicable(cdef): cython error "Cdef functions cannot take arbitrary decorators."
# not-applicable(cpdef): cython error "Cdef functions cannot take arbitrary decorators."
# not-applicable(cdef class): cython error "Cdef functions/classes cannot take arbitrary decorators."

# Python baseline - incorrect order
class AbstractAboveProperty:
    @abstractmethod  # RUF074
    @property
    def foo(self): ...

# Correct order
class CorrectOrder:
    @property
    @abstractmethod
    def foo(self): ...
