# not-applicable(cdef, cpdef): cython error "Cdef functions cannot take arbitrary decorators."

# PT021: pytest-fixture-finalizer-callback
import pytest

# OK: fixture with return and no addfinalizer
@pytest.fixture
def ok_fixture():
    return 1

# OK: yield with cleanup
@pytest.fixture
def ok_yield_cleanup():
    resource = None
    yield resource
    # cleanup code

# Error: addfinalizer with return
@pytest.fixture
def error_addfinalizer_return(request):
    resource = None
    request.addfinalizer(lambda: None)  # PT021
    return resource

# Error: addfinalizer with yield
@pytest.fixture
def error_addfinalizer_yield(request):
    resource = None
    request.addfinalizer(lambda: None)  # PT021
    yield resource

# In Cython: can have fixture in method
cdef class CythonTests:
    @pytest.fixture
    def fixture_method(self):
        return 1
    
    @pytest.fixture
    def error_method_addfinalizer(self, request):
        request.addfinalizer(lambda: None)  # PT021
        return 1