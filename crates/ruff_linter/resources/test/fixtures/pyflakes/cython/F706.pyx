# cython-rejects: "Return not inside a function body"
# not-applicable(cdef): rule scope "outside of a function/method"
# not-applicable(cpdef): rule scope "outside of a function/method"
# not-applicable(cdef class): cython error "Return not inside a function body"

cdef int c_function():
    return 1


cpdef int cp_function():
    return 1


def f():
    return 1


class Foo:
    return 2  # F706


cdef class CythonClass:
    pass


return 3  # F706

