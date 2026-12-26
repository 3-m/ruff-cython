# PT012: pytest-raises-with-multiple-statements
import pytest

# OK: single statement
def test_ok_single():
    with pytest.raises(AttributeError):
        [].size

# Error: multiple statements
def test_error_multiple():
    with pytest.raises(AttributeError):  # PT012
        len([])
        [].size

# Error: if statement (not just single expression)
def test_error_if():
    with pytest.raises(AttributeError):  # PT012
        if True:
            [].size

# Error: for loop
def test_error_for():
    with pytest.raises(AttributeError):  # PT012
        for i in []:
            [].size

# Error in cdef function
cdef test_cdef_multiple_statements():
    # Error
    with pytest.raises(ValueError):  # PT012
        x = 1
        y = 2

# Error in cpdef function
cpdef test_cpdef_multiple_statements():
    # Error
    with pytest.raises(RuntimeError):  # PT012
        a = 1
        b = 2

# In Cython class
cdef class CythonTests:
    def test_method(self):
        # Error
        with pytest.raises(ValueError):  # PT012
            x = 1
            y = 2

# Error in regular Python function body
def py_test():
    # Error
    with pytest.raises(RuntimeError):  # PT012
        a = 1
        b = 2
