# cython-rejects: "no binding for nonlocal 'x' found"
# not-applicable(cdef): cython error "no binding for nonlocal 'x' found"
# not-applicable(cpdef): cython error "no binding for nonlocal 'x' found"
# not-applicable(cdef class): cython error "no binding for nonlocal 'x' found"

# PLE0117: nonlocal-without-binding

# Python baseline - this is a syntax error but Ruff reports it before parsing fails
def f():
    nonlocal x  # PLE0117
