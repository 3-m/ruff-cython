# pytest parameter with default argument
import pytest

# Python def - should fire
@pytest.mark.parametrize("x", [1, 2, 3])
# v PT028
def test_default(x=10):
    pass

# Python negative case - should not fire
@pytest.mark.parametrize("x", [1, 2, 3])
def test_no_default(x):
    pass

# not-applicable(cdef): `cdef` functions are not Python-visible, so Pytest never collects them as tests
# not-applicable(cdef class): pytest does not collect extension types (they define __new__)

# Cython cpdef function - should fire (the Python-visible wrapper is collected)
cpdef void test_cpdef_default(int x=10):  # PT028
    pass

cpdef test_cpdef_untyped(x=10):  # PT028
    pass

cpdef test_cpdef_no_default(x):
    pass

# Cython cdef class with def and cpdef methods - should not fire, as pytest never collects it
cdef class TestParameterDefault:
    @pytest.mark.parametrize("x", [1, 2, 3])
    def test_method_default(self, x=10):
        pass
    
    @pytest.mark.parametrize("x", [1, 2, 3])
    def test_method_no_default(self, x):
        pass

    cpdef void test_cpdef_method_default(self, int x=10):
        pass

    # A `cdef` method is invisible to Python, so Pytest doesn't collect it
    cdef void test_cdef_method_default(self, int x=10):
        pass

