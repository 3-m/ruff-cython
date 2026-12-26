# UP043: unnecessary-default-type-args
from collections.abc import Generator, AsyncGenerator

# Python baseline: Generator with unnecessary defaults (should fire)
def func1() -> Generator[int, None, None]:  # UP043
    yield 42

# Python baseline: AsyncGenerator with unnecessary defaults (should fire)
async def func2() -> AsyncGenerator[int, None]:  # UP043
    yield 42

# Cython: def function inside cdef with Generator type hint
cdef void wrapper_cdef():
    def inner_func() -> Generator[int, None, None]:  # UP043
        yield 42

# cpdef function with local variable annotation (no nested def)
cpdef void wrapper_cpdef():
    g: Generator[int, None, None]  # UP043

# Cython: cdef class method with AsyncGenerator type hint
cdef class GeneratorClass:
    def method(self) -> AsyncGenerator[int, None]:  # UP043
        yield 42

# No diagnostic - already using simplified form
def func3() -> Generator[int]:
    yield 42

# Has unnecessary defaults - should fire
def func4() -> Generator[int, str, None]:  # UP043
    s = yield 42
    return None
