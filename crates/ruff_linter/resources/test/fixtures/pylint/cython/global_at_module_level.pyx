# PLW0604: global-at-module-level
# not-applicable(cdef, cpdef, cdef class): rule scope "Checks for uses of the `global` keyword at the module level"

# Should fire: global at module level is redundant
global unused_var  # PLW0604
unused_var = 42

# Should fire: another module-level global
global another_var  # PLW0604
another_var = "value"

# Valid: global inside function is OK
def func():
    global used_var
    used_var = 100

# Cython-specific: cdef global declarations are different
cdef int c_value = 10
