# PT011: pytest-raises-too-broad
import pytest

# Error: ValueError is too broad by default
def test_ok():
    with pytest.raises(ValueError):  # PT011
        raise ValueError("error")

# Error: base exception class (too broad)
def test_error():
    with pytest.raises(Exception):  # PT011
        raise ValueError("error")

# OK: ValueError with match parameter is not reported
def test_ok_match():
    with pytest.raises(ValueError, match="error"):
        raise ValueError("error")

# OK: base exception with match is not reported
def test_error_match():
    with pytest.raises(Exception, match="error"):
        raise ValueError("error")

# In Cython cdef function
cdef test_cdef_raises():
    # Error
    with pytest.raises(Exception):  # PT011
        raise ValueError("error")
    # Error
    with pytest.raises(ValueError):  # PT011
        raise ValueError("error")

# In Cython cpdef function
cpdef test_cpdef_raises():
    # Error
    with pytest.raises(BaseException):  # PT011
        raise ValueError("error")

# In Cython context
cdef class CythonTests:
    def test_method(self):
        # Error
        with pytest.raises(Exception):  # PT011
            raise ValueError("error")
        
        # Error
        with pytest.raises(ValueError):  # PT011
            raise ValueError("error")

def py_test_function():
    # Error
    with pytest.raises(BaseException):  # PT011
        raise ValueError("error")
    
    # Error
    with pytest.raises(ValueError):  # PT011
        raise ValueError("error")
