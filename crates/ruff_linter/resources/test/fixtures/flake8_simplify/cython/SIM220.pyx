# SIM220: expr-and-not-expr

# Python case - should trigger
def test1():
    x = True
    result = x and not x  # SIM220

# Python case - correct usage - should not trigger
def test2():
    x = True
    result = False

# cdef function
cdef void cdef_func():
    cdef bint x = True
    result = x and not x  # SIM220

# cpdef function
cpdef void cpdef_func():
    x = True
    result = x and not x  # SIM220

# cdef class with methods
cdef class ExprChecker:
    def def_method(self):
        x = True
        result = x and not x  # SIM220
    
    cdef void cdef_method(self):
        cdef bint x = True
        result = x and not x  # SIM220
    
    cpdef void cpdef_method(self):
        x = True
        result = x and not x  # SIM220
