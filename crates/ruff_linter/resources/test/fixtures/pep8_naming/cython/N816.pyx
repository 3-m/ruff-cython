# N816: Mixed-case variable in global scope (should use lowercase or UPPERCASE)
# not-applicable(cdef, cpdef, cdef class): rule scope "Checks for global variable names that follow the `mixedCase` convention."

# Python case: mixedCase global (should fire)
myGlobal = 1  # N816
anotherMixed = 2  # N816

# Python case: correct lowercase (should not fire)
lowercase_global = 1
another_global = 2

# Negative case: UPPERCASE constants OK
CONSTANT_GLOBAL = 1
ANOTHER_CONST = 2

# cdef global variables with mixed case
cdef int globalMixed = 5
cdef int another_bad = 10
cdef int ok_global = 15

# cpdef at module level with mixed case name
cpdef int mixedFunc():
    return 0

# cdef class at module level with mixed case name
cdef class MixedClassName:
    pass

cdef class GoodClassName:
    pass

