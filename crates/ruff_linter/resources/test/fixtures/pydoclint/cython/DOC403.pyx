# gapcheck: --config "lint.pydocstyle.convention='google'"
# OK
def foo(num: int) -> str:
    """
    Do something

    Args:
        num (int): A number
    """
    print('test')


def foo(num: int) -> str:
    """
    Do something

    Args:
        num (int): A number

    Yields:
        str: A string
    """  # ^8 DOC403
    print('test')


class Bar:

    def foo(self) -> str:
        """
        Do something

        Args:
            num (int): A number

        Yields:
            str: A string
        """  # ^8 DOC403
        print('test')


    # OK
    def bar(self) -> str:
        """
        Do something

        Args:
            num (int): A number
        """
        print('test')


import typing


# OK
def foo() -> typing.Generator[None, None, None]:
    """
    Do something

    Yields:
        When X.
    """
    yield


# OK
def foo() -> typing.Generator[None, None, None]:
    """
    Do something

    Yields:
        When X.
    """
    yield None


# OK
def foo():
    """
    Do something

    Yields:
        When X.
    """
    yield


# OK
def foo():
    """
    Do something

    Yields:
        When X.
    """
    yield None


# Cython cdef function
cdef str cdef_func(int x):
    """A function.

    Args:
        x (int): A number.

    Yields:
        str: A value.
    """  # ^7 DOC403
    print("test")


# Cython cpdef function
cpdef str cpdef_func(int x):
    """A function.

    Args:
        x (int): A number.

    Yields:
        str: A value.
    """  # ^7 DOC403
    print("test")


# Cython cdef class
cdef class CdefClass:
    def method_no_yield(self) -> str:
        """A method.

        Args:
            self: The instance.

        Yields:
            str: Nothing.
        """  # ^7 DOC403
        print("test")
