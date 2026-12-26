from typing import Any


# A C return type can't be `Any`, and a `cdef` or `cpdef` signature takes no `->` annotation, so
# only a Python-style parameter annotation can be dynamically typed there.

# Python baseline
def python_parameter(x: Any):  # ANN401
    pass


def python_return() -> Any:  # ANN401
    pass


def python_c_typed_parameter(int x, y: Any) -> int:  # ANN401
    return x


def python_object(x: object, int n) -> object:
    return x


# cdef function
cdef int cdef_any(x: Any):  # ANN401
    return 0


cdef int cdef_object(x: object, object o):
    return 0


cdef int cdef_c_typed(int x, double* p, list items):
    return x


# cpdef function
cpdef int cpdef_any(x: Any):  # ANN401
    return 0


cpdef int cpdef_object(x: object, object o):
    return 0


cpdef int cpdef_c_typed(int x, double d):
    return x


# cdef class
cdef class Counter:
    cdef int total

    def python_parameter(self, x: Any):  # ANN401
        pass

    def python_return(self) -> Any:  # ANN401
        pass

    cdef int cdef_any(self, x: Any):  # ANN401
        return 0

    cpdef int cpdef_any(self, x: Any):  # ANN401
        return 0

    cdef int cdef_c_typed(self, int x, object o):
        return x
