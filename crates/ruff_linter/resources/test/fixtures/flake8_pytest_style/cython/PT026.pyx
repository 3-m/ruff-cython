# pytest use_fixtures without parameters
# not-applicable(cdef, cpdef): cython error "Cdef functions cannot take arbitrary decorators"
import pytest

# Python def - should fire
@pytest.mark.usefixtures()  # PT026
def test_no_params():
    pass

# Python negative case - should not fire
@pytest.mark.usefixtures("my_fixture")
def test_with_params():
    pass

# Cython cdef class with def method - should fire
cdef class TestUsefixuresNoParams:
    @pytest.mark.usefixtures()  # PT026
    def test_method_no_params(self):
        pass
    
    @pytest.mark.usefixtures("my_fixture")
    def test_method_with_params(self):
        pass
