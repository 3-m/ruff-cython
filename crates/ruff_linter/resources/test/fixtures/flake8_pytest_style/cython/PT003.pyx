# not-applicable(cdef, cpdef): cython error "Cdef functions cannot take arbitrary decorators."

# PT003: pytest-extraneous-scope-function
import pytest

# OK: no scope
@pytest.fixture()
def ok_no_scope():
    return 1

# OK: other scope
@pytest.fixture(scope="module")
def ok_module_scope():
    return 2

# Error: default scope="function"
@pytest.fixture(scope="function")  # PT003
def error_default_scope():
    return 3

# Error in Cython class
cdef class CythonClass:
    @pytest.fixture(scope="function")  # PT003
    def error_in_cdef_class(self):
        return 4

# Error with multiple args
@pytest.fixture(scope="function", name="my_fixture")  # PT003
def error_multiple(self):
    return 5

# Error multiline
@pytest.fixture(
    scope="function",  # PT003
    name="my_fixture",
)
def error_multiline(self):
    return 6
