# not-applicable(cdef, cpdef): cython error "Cdef functions cannot take arbitrary decorators."

# PT022: pytest-useless-yield-fixture
import pytest

# Error: yield fixture without using it
@pytest.fixture
def error_yield_fixture():
    yield 1  # PT022

# OK: fixture with return
@pytest.fixture
def ok_fixture():
    return 1

# Error: yield fixture needs cleanup
@pytest.fixture
def ok_yield():
    yield 1  # PT022

# In Cython class
cdef class CythonTests:
    @pytest.fixture
    def error_method_yield(self):
        yield 1  # PT022
    
    @pytest.fixture
    def ok_method(self):
        return 1

def py_fixture():
    # Error
    @pytest.fixture
    def inner_error():
        yield 1  # PT022
