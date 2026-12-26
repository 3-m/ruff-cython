# PYI045: iter-method-return-iterable
# __iter__ method should return Iterator, not Iterable

import collections.abc
from collections.abc import Iterator, Iterable

# Python baseline: should fire
class PyIterableReturn:
    def __iter__(self) -> Iterable:  # PYI045
        pass

# Python baseline: should NOT fire
class PyIteratorReturn:
    def __iter__(self) -> Iterator:
        pass

# cdef class with __iter__ returning Iterable: should fire
cdef class CythonIterableReturn:
    def __iter__(self) -> Iterable:  # PYI045
        return iter([])

# cdef class with correct __iter__: should NOT fire
cdef class CythonIteratorReturn:
    def __iter__(self) -> Iterator:
        return iter([])

# Python class in Cython file with __iter__ returning Iterable: should fire
class NestedIterableInCython:
    def __iter__(self) -> collections.abc.Iterable:  # PYI045
        pass

# not-applicable(cdef): cython error "Special methods must be declared with 'def', not 'cdef'"
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Negative case: correct Iterator return
class NegativeCase:
    def __iter__(self) -> Iterator:
        pass
