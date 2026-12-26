# parse_options: {"mode": "cython"}
cdef extern from "Python.h":
    ctypedef class __builtin__.bool [object PyLongObject]:
        pass
    ctypedef class array.array [object arrayobject]
    cdef class Thing(bool):
        cdef int field
    class Bare [object BareObject]:
        pass
    @decorator
    cdef class Decorated:
        pass
    int unaffected(int x)
