# PT015: pytest-assert-always-false
# Error: assert False
def test_error_always_false():
    assert False  # PT015

# OK: assert condition
def test_ok():
    assert True
    assert 1 == 1

# Error with message
def test_error_with_msg():
    assert False, "This will always fail"  # PT015

# Error in Cython cdef function
cdef int cdef_test():
    assert False  # PT015
    return 1

# Error in Cython cpdef function
cpdef int cpdef_test():
    assert False  # PT015
    return 1

# In Cython class
cdef class CythonTests:
    def test_method(self):
        # Error: always false
        assert False  # PT015
        
        # OK
        assert True

# Error in regular function
def py_test():
    assert False  # PT015
