# pytest.mark.parametrize duplicate test cases
# not-applicable(cdef, cpdef): cython error "Cdef functions cannot take arbitrary decorators"
import pytest

# Python def - should fire
@pytest.mark.parametrize("value", [1, 2, 1])  # PT014
def test_duplicate_params(value):
    pass

# Python negative case - should not fire
@pytest.mark.parametrize("value", [1, 2, 3])
def test_unique_params(value):
    pass

# Cython cdef class with def method - should fire
cdef class TestParametrize:
    @pytest.mark.parametrize("value", [1, 1])  # PT014
    def test_method_dup(self, value):
        pass
    
    @pytest.mark.parametrize("x,y", [(1, 2), (1, 2)])  # PT014
    def test_method_dup2(self, x, y):
        pass
