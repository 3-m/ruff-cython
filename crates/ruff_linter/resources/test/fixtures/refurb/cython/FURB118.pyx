# FURB118: reimplemented-operator
import cython

# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Python baseline - should fire
def reimplemented_ops():
    op_add = lambda x, y: x + y  # FURB118
    op_not = lambda x: not x  # FURB118
    result = op_add(1, 2)
    return result

# Cython coerces `a` to a C int; replacing this function with `operator.mul` would lose that
# coercion. The untyped parameter keeps the regular Python diagnostic.
def typed_ops(int a, b):
    return a * b

# A C type in a Python-style annotation has the same constraint.
def annotated_ops(a: cython.int, b):
    return a * b

# cdef function
cdef void cdef_ops():
    op_sub = lambda x, y: x - y  # FURB118
    op_mul = lambda x, y: x * y  # FURB118

# cpdef function - lambdas not supported due to closure limitations
cpdef int cpdef_ops():
    return 0

# cdef class with methods
cdef class OpClass:
    def def_method(self):
        op_eq = lambda x, y: x == y  # FURB118
        return op_eq(1, 1)

    cdef void cdef_method(self):
        op_ne = lambda x, y: x != y  # FURB118

    cpdef int cpdef_method(self):
        return 0

# Negative case - should not fire
def ops_ok():
    op_add = lambda x, y=1: x + y
    normal_func = lambda x: x
