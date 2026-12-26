# gapcheck: --config "lint.pydocstyle.convention='google'"
def foo(num: int) -> str:
    """
    Do something

    Args:
        num (int): A number
    """  # ^5 DOC402
    yield 'test'


# OK
def foo(num: int) -> str:
    """
    Do something

    Args:
        num (int): A number

    Yields:
        str: A string
    """
    yield 'test'


class Bar:

    # OK
    def foo(self) -> str:
        """
        Do something

        Args:
            num (int): A number

        Yields:
            str: A string
        """
        yield 'test'


    def bar(self) -> str:
        """
        Do something

        Args:
            num (int): A number
        """  # ^5 DOC402
        yield 'test'


# OK
def test():
    """Do something."""
    def nested():
        """Do something nested."""  # DOC402
        yield 5

    print("I never yield")


def test():
    """Do something."""  # DOC402
    yield from range(10)


# OK
def f():
    """Yields 1."""
    yield 1


# OK
def f():
    """Yield 1."""
    yield 1


# OK
def f(num: int):
    """Yields 1.

    Args:
        num (int): A number
    """
    yield 1


import collections.abc


def foo() -> collections.abc.Generator[int | None, None, None]:
    """
    Do something
    """  # ^2 DOC402
    yield


def bar() -> collections.abc.Iterator[int | None]:
    """
    Do something
    """  # ^2 DOC402
    yield


# Cython cdef function
# not-applicable(cdef): cython error "'yield' not supported here" (a cdef function cannot be a generator)
cdef str cdef_func(int x):
    """A function.

    Args:
        x (int): A number.
    """
    return "test"


# Cython cpdef function
# not-applicable(cpdef): cython error "'yield' not supported here" (a cpdef function cannot be a generator)
cpdef str cpdef_func(int x):
    """A function.

    Args:
        x (int): A number.
    """
    return "test"


# Cython cdef class
cdef class CdefClass:
    def method_with_yield(self) -> str:
        """A method.

        Args:
            self: The instance.
        """  # ^4 DOC402
        yield "test"
