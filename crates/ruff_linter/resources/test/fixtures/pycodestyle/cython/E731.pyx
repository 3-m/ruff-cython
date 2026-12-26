# E731: lambda-assignment
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Python baseline
f = lambda x: 2 * x  # E731

# Negative case
g = [lambda x: 2 * x]

# cdef function
cdef f_cdef():
    cdef_f = lambda x: 2 * x  # E731
    return cdef_f

# cdef class with fields and methods
cdef class C:
    def py_method(self):
        py_f = lambda x: 2 * x  # E731
        return py_f
    
    cdef c_method(self):
        cdef_f = lambda x: 2 * x  # E731
        return cdef_f
