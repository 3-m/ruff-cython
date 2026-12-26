# cython-rejects: "no binding for nonlocal 'counter' found"
# not-applicable(cdef): cython error "no binding for nonlocal 'counter' found"
# not-applicable(cpdef): cython error "no binding for nonlocal 'counter' found"
# not-applicable(cdef class): cython error "no binding for nonlocal 'counter' found"

# PLE0115: nonlocal-and-global

counter = 0

# Python baseline (should fire)
def outer():
    def increment():
        global counter  # PLE0115
        nonlocal counter
        counter += 1
