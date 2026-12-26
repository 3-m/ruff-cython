# pytest erroneous use_fixtures on fixture
# not-applicable(cdef, cpdef): cython error "Cdef functions cannot take arbitrary decorators"
import pytest

# Python def - should fire
@pytest.fixture
@pytest.mark.usefixtures("other_fixture")  # PT025
def test_fixture_usefixtures():
    return 42

# Python negative case - should not fire
@pytest.mark.usefixtures("my_fixture")
def test_something():
    pass

# Cython cdef class with def method - should fire
cdef class TestUsefixtures:
    @pytest.fixture
    @pytest.mark.usefixtures("other_fixture")  # PT025
    def test_method_usefixtures(self):
        return 42
    
    @pytest.mark.usefixtures("my_fixture")
    def test_method_no_error(self):
        pass
