# not-applicable(cdef, cpdef): Cython rejects `@classmethod` on a `cdef` or `cpdef` function ("Cdef functions cannot take arbitrary decorators").

# Python baseline
class PythonClass:
    @classmethod
    def python_missing(cls):  # ANN206
        pass

    @classmethod
    def python_annotated(cls) -> int:
        return 1

    @classmethod
    def python_c_typed_parameter(cls, int x):  # ANN206
        return x


# Not class methods
cdef int cdef_func(int x):
    return x


cpdef int cpdef_func(int x):
    return x


# cdef class
cdef class Counter:
    cdef int total

    @classmethod
    def python_missing(cls):  # ANN206
        pass

    @classmethod
    def python_annotated(cls) -> int:
        return 1

    @classmethod
    def python_c_typed_parameter(cls, int x):  # ANN206
        return x

    # Not class methods
    cdef cdef_method(self):
        pass

    cpdef cpdef_method(self):
        pass
