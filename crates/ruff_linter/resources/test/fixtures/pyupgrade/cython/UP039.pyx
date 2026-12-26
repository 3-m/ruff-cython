# UP039: unnecessary-class-parentheses
# not-applicable(cdef, cpdef): rule scope "Checks for class definitions that include unnecessary parentheses after"

# Python baseline case
class A():  # UP039
    pass

# Cython context: cdef function (no class definition)
cdef void cdef_func():
    pass

# Cython context: cpdef function (no class definition)
cpdef void cpdef_func():
    pass

# Cython context: cdef class with unnecessary parentheses
cdef class CythonA():  # UP039
    pass

# Cython context: cdef class without parentheses (no diagnostic)
cdef class CythonB:
    pass

# Regular Python class without parentheses (no diagnostic)
class C:
    pass
