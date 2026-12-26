from typing import overload

# not-applicable(cdef): Cython rejects `@overload`: "Cdef functions cannot take arbitrary decorators"
# not-applicable(cpdef): Cython rejects `@overload`: "Cdef functions cannot take arbitrary decorators"

# Python baseline
@overload
def python_baseline(x: int) -> int:  # D418
    """Return the argument."""


@overload
def python_baseline(x: str) -> str: ...


def python_baseline(x):
    """Return the argument."""
    return x


# Cython: an `@overload` function can use C-typed parameters
@overload
def typed(int x):  # D418
    """Return the argument."""


@overload
def typed(str x): ...


def typed(x):
    return x


# Negative case: the implementation carries the docstring
@overload
def no_docstring(x: int) -> int: ...


@overload
def no_docstring(x: str) -> str: ...


def no_docstring(x):
    """Return the argument."""
    return x


# Negative case: a docstring on a function that isn't overloaded
def plain(x):
    """Return the argument."""
    return x


# Negative cases: `cdef` and `cpdef` functions can't be overloaded, and may have docstrings
cdef int cdef_function(int x):
    """Return the argument."""
    return x


cpdef int cpdef_function(int x):
    """Return the argument."""
    return x


cdef class Calculator:
    # Cython: `@overload` on methods of an extension type
    @overload
    def double(self, x: int) -> int:  # D418
        """Return twice the argument."""

    @overload
    def double(self, x: str) -> str: ...

    def double(self, x):
        return x * 2

    # Negative cases
    @overload
    def triple(self, x: int) -> int: ...

    @overload
    def triple(self, x: str) -> str: ...

    def triple(self, x):
        """Return three times the argument."""
        return x * 3

    cdef int cdef_method(self, int x):
        """Return the argument."""
        return x

    cpdef int cpdef_method(self, int x):
        """Return the argument."""
        return x
