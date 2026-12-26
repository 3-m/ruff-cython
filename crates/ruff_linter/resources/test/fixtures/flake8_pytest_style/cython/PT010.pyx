# pytest.raises without exception
import pytest

# Python def - should fire
def test_no_exception():
    with pytest.raises():  # PT010
        pass

# Python negative case - should not fire
def test_with_exception():
    with pytest.raises(ValueError):
        pass

# Cython cdef - should fire
cdef void test_cdef_no_exception():
    with pytest.raises():  # PT010
        pass

# Cython cpdef - should fire
cpdef void test_cpdef_no_exception():
    with pytest.raises():  # PT010
        pass

# Cython cdef class with def method - should fire
cdef class TestClass:
    def test_method_no_exception(self):
        with pytest.raises():  # PT010
            pass
    
    # def methods in cdef class can use pytest decorators
    @pytest.fixture
    def test_fixture_method(self):
        with pytest.raises():  # PT010
            pass
