# F823 - undefined-local
# not-applicable(cdef, cpdef, cdef class): cython error "local variable 'b' referenced before assignment"

# Baseline Python case: defined local (should not fire)
def python_defined_local():
    a = 1
    a += 1

# Negative case: using global declaration
g = 1

def uses_global():
    global g
    g += 1
