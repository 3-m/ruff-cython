import asyncio
import unittest
import pytest

# Python case: assertRaises with Exception
class Foobar(unittest.TestCase):
    def evil_raises(self) -> None:
        with self.assertRaises(Exception):  # B017
            raise Exception("Evil!")

    def evil_base_exception(self) -> None:
        with self.assertRaises(BaseException):  # B017
            raise Exception("Evil!")

# Cython case: assertRaises in a cdef class method
cdef class CythonClass:
    def python_method(self) -> None:
        with self.assertRaises(Exception):  # B017
            raise Exception("Cython context")

# Cython cpdef function calling pytest
cpdef void check_pytest():
    with pytest.raises(Exception):  # B017
        raise ValueError("pytest context")

# Cython cdef function
cdef void check_cdef():
    with pytest.raises(Exception):  # B017
        raise ValueError("cdef context")

# OK case: with match parameter
def test_with_match() -> None:
    with pytest.raises(Exception, match="hello"):  # OK
        raise ValueError("This is fine")
