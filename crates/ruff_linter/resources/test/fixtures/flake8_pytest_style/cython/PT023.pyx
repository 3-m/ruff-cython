# not-applicable(cdef, cpdef): cython error "Cdef functions cannot take arbitrary decorators."

import pytest


@pytest.mark.foo()  # PT023
def module_function(): ...


class PythonClass:
    @pytest.mark.foo()  # PT023
    def method(self): ...


cdef class CythonClass:
    @pytest.mark.foo()  # PT023
    def method(self): ...
