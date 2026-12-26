# pytest warns with multiple statements
import pytest
import warnings

# Python def - should fire
def test_warns_multiple():
    with pytest.warns(UserWarning):  # PT031
        warnings.warn("test", UserWarning)
        x = 1

# Python negative case - should not fire
def test_warns_single():
    with pytest.warns(UserWarning):
        warnings.warn("test", UserWarning)

# Cython cdef - should fire
cdef void test_cdef_warns_multiple():
    with pytest.warns(UserWarning):  # PT031
        warnings.warn("test", UserWarning)
        x = 1

# Cython cpdef - should fire
cpdef void test_cpdef_warns_multiple():
    with pytest.warns(UserWarning):  # PT031
        warnings.warn("test", UserWarning)
        x = 1

# Cython cdef class with def method - should fire
cdef class TestWarns:
    def test_method_warns_multiple(self):
        with pytest.warns(UserWarning):  # PT031
            warnings.warn("test", UserWarning)
            x = 1
    
    @pytest.fixture
    def test_fixture_method(self):
        with pytest.warns(UserWarning):  # PT031
            warnings.warn("test", UserWarning)
            x = 1
