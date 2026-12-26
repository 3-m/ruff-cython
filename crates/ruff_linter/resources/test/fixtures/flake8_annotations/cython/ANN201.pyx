# A `cdef` or `cpdef` function is annotated by the C type before its name, so `cdef f()`, with no
# return type, is the one that returns an implicit Python object.

# Python baseline
def python_missing():  # ANN201
    pass


def python_annotated() -> int:
    return 1


# A `def` function's C-typed parameters don't annotate its return value.
def python_c_typed_parameter(int x):  # ANN201
    return x


def _python_private():
    pass


# cdef function
cdef cdef_missing(int x):  # ANN201
    return x


cdef cdef_missing_untyped_parameter(x):  # ANN201
    pass


cdef int cdef_c_return(int x):
    return x


cdef void cdef_void_return():
    pass


cdef double* cdef_pointer_return(double* p):
    return p


cdef object cdef_object_return(x):
    return x


cdef _cdef_private():
    pass


# cpdef function
cpdef cpdef_missing(int x):  # ANN201
    return x


cpdef int cpdef_c_return(int x):
    return x


cpdef object cpdef_object_return(x):
    return x


cpdef _cpdef_private():
    pass


# cdef class
cdef class Counter:
    cdef int total

    def python_method(self):  # ANN201
        pass

    def python_method_annotated(self) -> int:
        return 1

    cdef cdef_method(self, int n):  # ANN201
        return n

    cdef int cdef_method_c_return(self, int n):
        return n

    cpdef cpdef_method(self):  # ANN201
        return 1

    cpdef int cpdef_method_c_return(self):
        return 1

    cdef _cdef_private_method(self):
        pass
