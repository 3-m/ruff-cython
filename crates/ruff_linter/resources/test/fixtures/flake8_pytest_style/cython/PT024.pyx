# pytest unnecessary asyncio mark on fixture
# not-applicable(cdef, cpdef): cython error "Cdef functions cannot take arbitrary decorators"
import pytest

# Python def - should fire
@pytest.fixture
@pytest.mark.asyncio  # PT024
def test_fixture_asyncio():
    return 42

# Python case - also fires (asyncio on fixture is always unnecessary)
@pytest.fixture
@pytest.mark.asyncio  # PT024
async def async_test_fixture():
    return 100

# Cython cdef class with def method - not applicable
# Cython 3.1 has a compiler crash with @pytest.fixture on cdef class methods
# not-applicable(cdef class): cython error "Compiler crash in DecoratorTransform"

