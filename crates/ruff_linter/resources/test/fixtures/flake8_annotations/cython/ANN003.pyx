# not-applicable(cdef, cpdef): Cython rejects `**kwargs` in a `cdef` or `cpdef` signature.

# Python baseline
def python_untyped(**kwargs):  # ANN003
    pass


def python_annotated(**kwargs: int):
    pass


def python_with_c_typed_parameter(int x, **kwargs):  # ANN003
    pass


# The `cdef` and `cpdef` signatures have no `**kwargs`, so there is nothing to report.
cdef int cdef_func(int x, y):
    return x


cpdef int cpdef_func(int x, y):
    return x


# cdef class
cdef class Counter:
    cdef int total

    def __init__(self, **kwargs):  # ANN003
        pass

    def python_method(self, int n, **kwargs):  # ANN003
        pass

    def python_method_annotated(self, int n, **kwargs: int):
        pass

    cdef int cdef_method(self, int n):
        return n
