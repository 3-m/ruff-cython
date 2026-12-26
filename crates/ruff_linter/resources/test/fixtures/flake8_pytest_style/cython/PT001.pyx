# not-applicable(cdef, cpdef): cython error "Cdef functions cannot take arbitrary decorators."

# PT001: incorrect parentheses style
import pytest
from pytest import fixture

# Python context (should fire)
@pytest.fixture
def no_parentheses():
    return 42

@fixture()  # PT001
def imported_with_parentheses():
    return 42

# Cython context: def function
def py_function():
    @pytest.fixture
    def no_paren_nested():
        return 1
    return no_paren_nested

# Cython class context
cdef class CythonClass:
    @pytest.fixture
    def no_parentheses_method(self):
        return 42

    @pytest.fixture()  # PT001
    def with_parentheses_method(self):
        return 42

# Regular Python class
class PythonClass:
    @pytest.fixture
    def no_paren_method(self):
        return 1

    @pytest.fixture()  # PT001
    def with_paren_method(self):
        return 2
