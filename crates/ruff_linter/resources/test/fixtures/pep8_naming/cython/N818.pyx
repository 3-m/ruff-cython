# N818: error suffix on exception name - should fire on both Python and Cython classes
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Python exception classes
class MyException(Exception):  # N818
    pass

class AnotherError(Exception):
    pass

# cdef function - can define Python classes inside
cdef void test_cdef():
    class CythonException(Exception):  # N818
        pass

# cdef class - method inside cdef class
cdef class WrapperClass:
    def method_with_exception(self):
        class InnerException(Exception):  # N818
            pass

# cdef class with Error suffix (should not fire)
cdef class CythonProperError(Exception):
    pass

# Should NOT fire
class ProperError(Exception):
    pass

cdef class AnotherProperError(Exception):
    pass

# Non-exception class (should not fire)
class MyClass:
    pass
