# PT013: pytest-incorrect-pytest-import
# OK: standard import
import pytest
import pytest as pytest
from notpytest import fixture
from . import fixture

# Error: alias that hides pytest
import pytest as other_name  # PT013

# Error: alias on fixture import
from pytest import fixture as other_name  # PT013

# In Cython: import still works at module level and inside cdef functions
cdef void cdef_function():
    from pytest import fixture as f  # PT013
    pass

# In Cython: import inside cpdef
cpdef void cpdef_function():
    from pytest import fixture as f  # PT013
    pass

# In Cython class method
cdef class CythonClass:
    def method(self):
        # Error: import alias inside cdef class method
        from pytest import fixture as f  # PT013
        return f

# Cython function can import
def py_function():
    from pytest import fixture  # PT013
    # Error: alias
    from pytest import fixture as f  # PT013
    return fixture
