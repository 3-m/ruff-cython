# not-applicable(cdef, cpdef, cdef class): cython error "'yield' not supported here"
# F704 checks for yield outside of function. In Cython, yield cannot be used
# in cdef/cpdef functions or cdef class bodies at all, so these constructs are not applicable.


def f():
    pass

