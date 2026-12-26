# not-applicable(cpdef): Cython doesn't support static `cpdef` methods ("static cpdef methods not yet supported"), and a `cpdef` function outside a class can't be static.

# Python baseline
class PythonClass:
    @staticmethod
    def python_missing():  # ANN205
        pass

    @staticmethod
    def python_annotated() -> int:
        return 1

    @staticmethod
    def python_c_typed_parameter(int x):  # ANN205
        return x


# Not static methods
cdef int cdef_func(int x):
    return x


cpdef int cpdef_func(int x):
    return x


# cdef class
cdef class Counter:
    cdef int total

    @staticmethod
    def python_missing():  # ANN205
        pass

    @staticmethod
    def python_annotated() -> int:
        return 1

    @staticmethod
    cdef cdef_missing(int x):  # ANN205
        return x

    @staticmethod
    cdef int cdef_c_return(int x):
        return x

    @staticmethod
    cdef void cdef_void_return(int x):
        pass

    @staticmethod
    cdef object cdef_object_return(x):
        return x

    # Not a static method
    cdef cdef_method(self):
        pass
