# gapcheck: --config "lint.pydocstyle.convention='google'"
import something
from somewhere import AnotherError
from libc.math cimport *


class FasterThanLightError(Exception):
    ...


_some_error = Exception


# OK
def calculate_speed(distance: float, time: float) -> float:
    """Calculate speed as distance divided by time.

    Args:
        distance: Distance traveled.
        time: Time spent traveling.

    Returns:
        Speed as distance divided by time.

    Raises:
        FasterThanLightError: If speed is greater than the speed of light.
    """
    try:
        return distance / time
    except ZeroDivisionError as exc:
        raise FasterThanLightError from exc


def calculate_speed(distance: float, time: float) -> float:
    """Calculate speed as distance divided by time.

    Args:
        distance: Distance traveled.
        time: Time spent traveling.

    Returns:
        Speed as distance divided by time.
    """  # ^8 DOC501
    try:
        return distance / time
    except ZeroDivisionError as exc:
        raise FasterThanLightError from exc


def calculate_speed(distance: float, time: float) -> float:
    """Calculate speed as distance divided by time.

    Args:
        distance: Distance traveled.
        time: Time spent traveling.

    Returns:
        Speed as distance divided by time.
    """  # ^8 DOC501
    try:
        return distance / time
    except ZeroDivisionError as exc:
        raise FasterThanLightError from exc
    except:
        raise ValueError


def calculate_speed(distance: float, time: float) -> float:
    """Calculate speed as distance divided by time.

    Args:
        distance: Distance traveled.
        time: Time spent traveling.

    Returns:
        Speed as distance divided by time.
    """  # ^8 DOC501
    try:
        return distance / time
    except ZeroDivisionError as exc:
        print('oops')
        raise exc


def calculate_speed(distance: float, time: float) -> float:
    """Calculate speed as distance divided by time.

    Args:
        distance: Distance traveled.
        time: Time spent traveling.

    Returns:
        Speed as distance divided by time.
    """  # ^8 DOC501
    try:
        return distance / time
    except (ZeroDivisionError, ValueError) as exc:
        print('oops')
        raise exc


def calculate_speed(distance: float, time: float) -> float:
    """Calculate speed as distance divided by time.

    Args:
        distance: Distance traveled.
        time: Time spent traveling.

    Returns:
        Speed as distance divided by time.
    """  # ^8 DOC501
    raise AnotherError


def calculate_speed(distance: float, time: float) -> float:
    """Calculate speed as distance divided by time.

    Args:
        distance: Distance traveled.
        time: Time spent traveling.

    Returns:
        Speed as distance divided by time.
    """  # ^8 DOC501
    raise AnotherError()


def foo(bar: int):
    """Foo.

    Args:
        bar: Bar.
    """  # ^4 DOC501
    raise something.SomeError


def calculate_speed(distance: float, time: float) -> float:
    """Calculate speed as distance divided by time.

    Args:
        distance: Distance traveled.
        time: Time spent traveling.

    Returns:
        Speed as distance divided by time.
    """
    raise _some_error


# OK
def calculate_speed(distance: float, time: float) -> float:
    try:
        return distance / time
    except ZeroDivisionError as exc:
        raise FasterThanLightError from exc


# OK
def calculate_speed(distance: float, time: float) -> float:
    raise NotImplementedError


# OK
def foo(bar: int):
    """Foo.

    Args:
        bar: Bar.

    Raises:
        SomeError: Wow.
    """
    raise something.SomeError


# OK
def foo(bar: int):
    """Foo.

    Args:
        bar: Bar.

    Raises:
        something.SomeError: Wow.
    """
    raise something.SomeError


def calculate_speed(distance: float, time: float) -> float:
    """Calculate speed as distance divided by time.

    Args:
        distance: Distance traveled.
        time: Time spent traveling.

    Returns:
        Speed as distance divided by time.

    Raises:
        TypeError: if you didn't pass a number for both parameters
    """  # ^11 DOC501
    try:
        return distance / time
    except ZeroDivisionError:
        print("Oh no, why would you divide something by zero?")
        raise
    except TypeError:
        print("Not a number? Shame on you!")
        raise


# This is fine
def calculate_speed(distance: float, time: float) -> float:
    """Calculate speed as distance divided by time.

    Args:
        distance: Distance traveled.
        time: Time spent traveling.

    Returns:
        Speed as distance divided by time.
    """
    try:
        return distance / time
    except Exception as e:
        print(f"Oh no, we encountered {e}")
        raise


def foo():
    """Foo.

    Returns:
        42: int.
    """  # ^4 DOC501
    if True:
        raise TypeError
    else:
        raise TypeError
    raise ValueError
    return 42


# Cython cdef function
cdef object cdef_func(int x):
    """A function.

    Args:
        x (int): A number.
    """  # ^4 DOC501
    raise ValueError


# Cython cpdef function
cpdef object cpdef_func(int x):
    """A function.

    Args:
        x (int): A number.
    """  # ^4 DOC501
    raise ValueError


# Builtin exception names remain resolvable after a bundled Cython wildcard
# import, so the missing-exception check can inspect the raised exception.
def builtin_exception_after_cimport():
    """
    A function.
    """  # ^2 DOC501
    raise ValueError


# Cython cdef class
cdef class CdefClass:
    def method_raises(self):
        """A method.

        Args:
            self: The instance.
        """  # ^4 DOC501
        raise ValueError
