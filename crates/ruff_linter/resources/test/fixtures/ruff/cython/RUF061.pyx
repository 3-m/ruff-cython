import pytest


def fail():
    raise ValueError


def python_function():
    pytest.raises(ValueError, fail)  # RUF061


cdef void cdef_function():
    pytest.raises(ValueError, fail)  # RUF061

    def closure():
        pytest.raises(ValueError, fail)  # RUF061

    closure()


cpdef void cpdef_function():
    pytest.raises(ValueError, fail)  # RUF061


cdef class CythonClass:
    def method(self):
        pytest.raises(ValueError, fail)  # RUF061
