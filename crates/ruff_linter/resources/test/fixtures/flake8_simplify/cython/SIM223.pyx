# SIM223: expr-and-false

# Python case - should trigger
def test1():
    x = True
    y = True
    result = x and [] and y  # SIM223

# Python case - correct usage - should not trigger
def test2():
    x = True
    y = True
    result = x and []

# cdef function
cdef void cdef_func():
    cdef bint x = True
    cdef bint y = True
    result = x and [] and y  # SIM223

# cpdef function
cpdef void cpdef_func():
    x = True
    y = True
    result = x and [] and y  # SIM223

# cdef class with methods
cdef class ExprChecker:
    def def_method(self):
        x = True
        y = True
        result = x and [] and y  # SIM223
    
    cdef void cdef_method(self):
        cdef bint x = True
        cdef bint y = True
        result = x and [] and y  # SIM223
    
    cpdef void cpdef_method(self):
        x = True
        y = True
        result = x and [] and y  # SIM223
