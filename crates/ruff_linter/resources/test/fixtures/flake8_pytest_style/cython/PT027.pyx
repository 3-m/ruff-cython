# PT027: pytest-unittest-raises-assertion
import unittest
import pytest

class TestPython(unittest.TestCase):
    def test_method(self):
        # Error: using unittest raises assertion instead of pytest.raises
        with self.assertRaises(ValueError):  # PT027
            raise ValueError("error")

# Error in cdef function
cdef test_cdef_raises():
    test = None
    # Error
    with test.assertRaises(ValueError):  # PT027
        raise ValueError("error")

# Error in cpdef function
cpdef test_cpdef_raises():
    test = None
    # Error
    with test.assertRaises(TypeError):  # PT027
        raise TypeError("error")

# In Cython class
cdef class CythonTestClass:
    def test_method(self):
        # Error: unittest raises assertion
        with self.assertRaises(TypeError):  # PT027
            raise TypeError("error")

class RegularPythonClass:
    def test_method(self):
        # Error
        with self.assertRaises(RuntimeError):  # PT027
            raise RuntimeError("error")

def py_test_func():
    test = None
    # Error
    with test.assertRaises(ValueError):  # PT027
        raise ValueError("error")
