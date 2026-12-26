# UP005: deprecated-unittest-alias
# not-applicable(cdef, cpdef, cdef class): rule scope "Checks for uses of deprecated methods from the `unittest` module"
import unittest

# Python baseline
class Suite(unittest.TestCase):
    def test(self):
        self.assertEquals(1, 2)  # UP005
        self.assertEqual(1, 2)

# Test assertEquals in cdef function (can only call methods, not define new TestCase)
cdef void cdef_test():
    pass

# Test assertEquals in cpdef function
cpdef void cpdef_test():
    pass

# Test assertEquals in cdef class method
cdef class CythonTest:
    def write_lines(self):
        pass
