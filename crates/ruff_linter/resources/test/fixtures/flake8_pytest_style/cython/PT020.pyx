# pytest deprecated yield_fixture
# not-applicable(cdef, cpdef): cython error "Cdef functions cannot take arbitrary decorators"
import pytest

# Python def - should fire
@pytest.yield_fixture  # PT020
def test_yield_fixture():
    yield 42

# Python negative case - should not fire
@pytest.fixture
def good_fixture():
    yield 100

# Cython cdef class with def method - should fire
cdef class TestYieldFixture:
    @pytest.yield_fixture  # PT020
    def test_method_yield(self):
        yield 42
    
    @pytest.fixture
    def test_fixture_method(self):
        yield 100
