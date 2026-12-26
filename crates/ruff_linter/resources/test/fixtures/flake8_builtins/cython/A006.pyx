# Python baseline case - should fire
x = lambda list: list  # A006

# Cython module level case
y = lambda type: type  # A006

# Cython cdef function case
cdef void cdef_lambda():
    f = lambda max: max  # A006
    return

# Cython cpdef function case
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Cython cdef class case
cdef class LambdaClass:
    def get_lambda(self):
        return lambda str: str  # A006

# Negative case - no builtin shadowing
g = lambda x: x

