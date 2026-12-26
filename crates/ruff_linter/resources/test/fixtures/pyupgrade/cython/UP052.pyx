# UP052: context-manager-iterator
# not-applicable(cdef): cython error "Cdef functions cannot take arbitrary decorators."
# not-applicable(cpdef): cython error "Cdef functions cannot take arbitrary decorators."

from collections import abc
from contextlib import contextmanager
from typing import Iterator

# Python baseline case
@contextmanager
def python_func() -> Iterator[int]:  # UP052
    yield 1

@contextmanager
def python_func2() -> abc.Iterator[str]:  # UP052
    yield "value"

# Cython context: def method in cdef class
cdef class ContextManager:
    @contextmanager
    def context_method(self) -> Iterator[int]:  # UP052
        yield 1

# Negative case: correct usage
@contextmanager
def correct_generator() -> abc.Generator[int, None, None]:
    yield 1
