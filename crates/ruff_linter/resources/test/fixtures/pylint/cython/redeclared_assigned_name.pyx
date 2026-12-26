# Test PLW0128: redeclared-assigned-name
# The rule fires on a single assignment/unpacking target that redeclares the same name,
# e.g. `a, a = ...`, not on two separate sequential assignment statements.

# Plain Python: name repeated within one unpacking target (should fire)
FIRST, FIRST = (1, 2)  # PLW0128
FIRST, (FIRST, SECOND) = (1, (1, 2))  # PLW0128

# OK: no repeated name in the same target
FIRST, SECOND, _, _ignored = (1, 2, 3, 4)

# Cython context: cdef function with the same repeated-unpacking pattern
cdef check_redecl():
    cdef int a
    a, a = (1, 2)  # PLW0128
    return a

# Cython: cpdef function
cpdef check_cpdef():
    b, b = (1, 2)  # PLW0128
    return b

# Cython: cdef class method
cdef class Example:
    def method(self):
        x, x = (1, 2)  # PLW0128
        return x

# Negative: different names
c, d = (1, 2)
