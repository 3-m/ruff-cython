# PT016: pytest-fail-without-message
import pytest

# OK: fail with message
def test_ok():
    pytest.fail("message")

# Error: fail without message
def test_error():
    pytest.fail()  # PT016

# Error: fail with empty message
def test_error_empty():
    pytest.fail("")  # PT016

# Error in cdef function
cdef void cdef_test():
    pytest.fail()  # PT016
    pytest.fail("ok")  # OK

# Error in cpdef function
cpdef void cpdef_test():
    pytest.fail()  # PT016
    pytest.fail("ok")  # OK

# In Cython class
cdef class CythonTests:
    def test_method(self):
        # Error
        pytest.fail()  # PT016
        
        # OK
        pytest.fail("test failed")

def py_test():
    # Error
    pytest.fail()  # PT016
