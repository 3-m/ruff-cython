# PT030: pytest-warns-too-broad
import pytest
import warnings

# Error: UserWarning is too broad by default
def test_ok():
    with pytest.warns(UserWarning):  # PT030
        warnings.warn("test", UserWarning)

# Error: too broad (Warning class)
def test_error():
    with pytest.warns(Warning):  # PT030
        warnings.warn("test", UserWarning)

# Error: too broad (using match doesn't help)
def test_error_match():
    with pytest.warns(Warning, match="pattern"):
        warnings.warn("test", UserWarning)

# Error in cdef function
cdef test_cdef_warns():
    # Error: too broad
    with pytest.warns(Warning):  # PT030
        warnings.warn("test", UserWarning)

# Error in cpdef function
cpdef test_cpdef_warns():
    # Error: too broad
    with pytest.warns(Warning):  # PT030
        warnings.warn("test", UserWarning)

# In Cython context
cdef class CythonTests:
    def test_method(self):
        # Error: too broad
        with pytest.warns(Warning):  # PT030
            warnings.warn("test", UserWarning)
        
        # Error: UserWarning is too broad by default
        with pytest.warns(UserWarning):  # PT030
            warnings.warn("test", UserWarning)

def py_test():
    # Error
    with pytest.warns(Warning):  # PT030
        warnings.warn("test", UserWarning)
