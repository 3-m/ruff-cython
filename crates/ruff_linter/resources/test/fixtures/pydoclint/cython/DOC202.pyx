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

    Returns:
        str: A string
    """  # ^8 DOC202
    print('test')


class Bar:

    def foo(self) -> str:
        """
        Do something

        Args:
            num (int): A number

        Returns:
            str: A string
        """  # ^8 DOC202
        print('test')


    # OK
    def bar(self) -> str:
        """
        Do something

        Args:
            num (int): A number
        """
        print('test')


# See: https://github.com/astral-sh/ruff/issues/12650
class C:
    def foo(self) -> int:
        """Calculate x.

        Returns:
            x
        """
        raise NotImplementedError


import abc


class A(metaclass=abc.abcmeta):
    @abc.abstractmethod
    def f(self):
        """Lorem ipsum

        Returns:
            dict: The values
        """
        return


def foo(s: str, condition: bool):
    """Fooey things.

    Returns:
        None
    """  # ^4 DOC202
    if not condition:
        return
    print(s)


# Cython cdef function
cdef object cdef_func(int x):
    """A function.

    Args:
        x (int): A number.

    Returns:
        int: A value.
    """  # ^7 DOC202
    print("test")


# Cython cpdef function
cpdef object cpdef_func(int x):
    """A function.

    Args:
        x (int): A number.

    Returns:
        int: A value.
    """  # ^7 DOC202
    print("test")


# Cython cdef class
cdef class CdefClass:
    def method_no_return(self):
        """A method.

        Args:
            self: The instance.

        Returns:
            int: Nothing.
        """  # ^7 DOC202
        print("test")
