# not-applicable(cdef, cpdef): Cython requires special methods to be declared with `def`, not `cdef` or `cpdef`.

# Python baseline
class PythonClass:
    def __init__(self):  # ANN204
        pass

    def __str__(self):  # ANN204
        return ""


# Special methods are `def` methods, so a `cdef` or `cpdef` function is not one.
cdef int cdef_func(int x):
    return x


cpdef int cpdef_func(int x):
    return x


# cdef class
cdef class Counter:
    cdef int total

    def __init__(self):  # ANN204
        pass

    def __cinit__(self):  # ANN204
        pass

    def __dealloc__(self):  # ANN204
        pass

    def __len__(self):  # ANN204
        return self.total

    def __str__(self):  # ANN204
        return ""

    def __repr__(self) -> str:
        return ""

    # Not a special method.
    cdef int cdef_method(self, int x):
        return x


cdef class CTypedCounter:
    cdef int total

    # A C-typed parameter doesn't annotate the return value.
    def __init__(self, int x):  # ANN204
        self.total = x
