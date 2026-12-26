# A private function is one whose name starts with an underscore.

# Python baseline
def _python_missing():  # ANN202
    pass


def _python_annotated() -> int:
    return 1


def _python_c_typed_parameter(int x):  # ANN202
    return x


def python_public():
    pass


# cdef function
cdef _cdef_missing(int x):  # ANN202
    return x


cdef _cdef_missing_untyped_parameter(x):  # ANN202
    pass


cdef int _cdef_c_return(int x):
    return x


cdef void _cdef_void_return():
    pass


cdef object _cdef_object_return(x):
    return x


cdef cdef_public():
    pass


# cpdef function
cpdef _cpdef_missing(int x):  # ANN202
    return x


cpdef int _cpdef_c_return(int x):
    return x


cpdef object _cpdef_object_return(x):
    return x


cpdef cpdef_public():
    pass


# cdef class
cdef class Counter:
    cdef int total

    def _python_method(self):  # ANN202
        pass

    def _python_method_annotated(self) -> int:
        return 1

    cdef _cdef_method(self, int n):  # ANN202
        return n

    cdef int _cdef_method_c_return(self, int n):
        return n

    cpdef _cpdef_method(self):  # ANN202
        return 1

    cpdef int _cpdef_method_c_return(self):
        return 1

    cdef cdef_public_method(self):
        pass
