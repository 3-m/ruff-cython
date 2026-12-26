# A C type counts as an annotation, so only a parameter that is a bare name is reported.

# Python baseline
def python_untyped(x):  # ANN001
    pass


def python_annotated(x: int):
    pass


# A `def` function may give its parameters C types.
def python_c_typed(int x, double d, char *s, object o, list items):
    pass


def python_partly_typed(
    int x,
    y,  # ANN001
):
    pass


# cdef function
cdef int cdef_untyped(int x, y):  # ANN001
    return x


cdef int cdef_default(x=1):  # ANN001
    return 0


# An untyped parameter is a Python object, even if the return type is a C type.
cdef cdef_object_return(x):  # ANN001
    pass


cdef int cdef_c_typed(int x, double* p, char *s, unsigned long n):
    return x


cdef int cdef_object_typed(object o, list items, dict d):
    return 0


cdef int cdef_annotated(x: int, y: float):
    return 0


cdef void cdef_no_parameters():
    pass


# cpdef function
cpdef int cpdef_untyped(int x, y):  # ANN001
    return x


cpdef int cpdef_c_typed(int x, double d, object o):
    return x


cpdef int cpdef_annotated(x: int):
    return x


# cdef class
cdef class Counter:
    cdef int total

    def __init__(self, x):  # ANN001
        pass

    def python_method(self, int n, m):  # ANN001
        pass

    def python_method_typed(self, int n, double d):
        pass

    # `self` is never reported.
    cdef int cdef_method(self, int n, m):  # ANN001
        return n

    cdef int cdef_method_typed(self, int n):
        return n

    cpdef int cpdef_method(self, k):  # ANN001
        return 0

    cpdef int cpdef_method_typed(self, int k, object o):
        return k

    @staticmethod
    cdef int cdef_static(x):  # ANN001
        return 0

    @staticmethod
    cdef int cdef_static_typed(int x):
        return x
