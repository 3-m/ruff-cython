# UP050: useless-class-metaclass-type
# not-applicable(cdef, cpdef): rule scope "Checks for `metaclass=type` in class definitions."
# not-applicable(cdef class): cython error "C classes cannot take keyword bases."

# Python baseline case
class A(metaclass=type):  # UP050
    pass

# Cython context: cdef function (no class definition)
cdef void cdef_func():
    pass

# Cython context: cpdef function (no class definition)
cpdef void cpdef_func():
    pass

# Regular Python class without metaclass (no diagnostic)
class D:
    pass
