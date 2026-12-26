# PT009: pytest-unittest-assertion
import unittest

class TestPython(unittest.TestCase):
    def test_method(self):
        # Error: unittest assertion
        self.assertTrue(True)  # PT009
        self.assertFalse(False)  # PT009
        self.assertEqual(1, 1)  # PT009
        
        # OK: pytest assertion
        assert True
        assert 1 == 1

cdef class CythonTestClass:
    def test_method(self):
        # Error: unittest assertion (can call from Cython method)
        self.assertTrue(True)  # PT009
        self.assertEqual(1, 2)  # PT009

class RegularPythonClass:
    def test_method(self):
        # Error
        self.assertTrue(False)  # PT009
        
        # OK
        assert False

# Cython cdef function that uses unittest
cdef test_unittest_assertions_cdef():
    test = None
    # Error
    test.assertIsNone(None)  # PT009
    test.assertIn(1, [1, 2])  # PT009

# Cython cpdef function that uses unittest
cpdef test_unittest_assertions_cpdef():
    test = None
    # Error
    test.assertTrue(True)  # PT009

def py_test_func():
    test = None
    # Error
    test.assertIsNone(None)  # PT009
    test.assertIn(1, [1, 2])  # PT009
