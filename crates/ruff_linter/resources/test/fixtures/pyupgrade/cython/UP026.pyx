# UP026: deprecated_mock_import
# import mock should be import unittest.mock

# Python baseline: should fire
import mock  # UP026

# Python baseline: should NOT fire
import unittest.mock

# cdef function: should fire
cdef void check_cdef():
    import mock  # UP026

# cpdef function: should fire
cpdef void check_cpdef():
    import mock  # UP026

# cdef class with methods
cdef class MyClass:
    # cdef method: should fire
    cdef void method_cdef(self):
        import mock  # UP026
    
    # cpdef method: should fire
    cpdef void method_cpdef(self):
        import mock  # UP026
    
    # def method: should fire
    def method_def(self):
        import mock  # UP026

# Negative case: correct import
def negative_case():
    import unittest.mock
    return unittest.mock
