# not-applicable(cdef, cpdef): Cython rejects `*args` in a `cdef` or `cpdef` signature.

# Python baseline
def python_untyped(*args):  # ANN002
    pass


def python_annotated(*args: int):
    pass


def python_with_c_typed_parameter(int x, *args):  # ANN002
    pass


# The `cdef` and `cpdef` signatures have no `*args`, so there is nothing to report.
cdef int cdef_func(int x, y):
    return x


cpdef int cpdef_func(int x, y):
    return x


# cdef class
cdef class Counter:
    cdef int total

    def __init__(self, *args):  # ANN002
        pass

    def python_method(self, int n, *args):  # ANN002
        pass

    def python_method_annotated(self, int n, *args: int):
        pass

    cdef int cdef_method(self, int n):
        return n
