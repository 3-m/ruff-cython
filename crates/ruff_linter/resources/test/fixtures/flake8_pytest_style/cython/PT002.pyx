# not-applicable(cdef, cpdef): cython error "Cdef functions cannot take arbitrary decorators."

# PT002: pytest-fixture-positional-args
import pytest

# OK: no args
@pytest.fixture()
def ok_no_args():
    return 0

# OK: only kwargs
@pytest.fixture(scope="module")
def ok_kwargs():
    return 0

# Error: positional args in Python
@pytest.fixture("module")  # PT002
def error_positional():
    return 0

# Error: positional args in Cython class method
cdef class CythonClass:
    @pytest.fixture("module")  # PT002
    def error_positional_method(self):
        return 0

# Error: positional args
@pytest.fixture("module", autouse=True)  # PT002
def error_mixed():
    return 0
