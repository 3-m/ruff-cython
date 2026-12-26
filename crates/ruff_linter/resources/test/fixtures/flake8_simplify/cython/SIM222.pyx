# SIM222: expr-or-true

# Python case - should trigger
def test1():
    x = False
    y = False
    result = x or True or y  # SIM222

# Python case - correct usage - should not trigger
def test2():
    x = False
    y = False
    result = True

# cdef function
cdef void cdef_func():
    cdef bint x = False
    cdef bint y = False
    result = x or True or y  # SIM222

# cpdef function
cpdef void cpdef_func():
    x = False
    y = False
    result = x or True or y  # SIM222

# cdef class with methods
cdef class ExprChecker:
    def def_method(self):
        x = False
        y = False
        result = x or True or y  # SIM222
    
    cdef void cdef_method(self):
        cdef bint x = False
        cdef bint y = False
        result = x or True or y  # SIM222
    
    cpdef void cpdef_method(self):
        x = False
        y = False
        result = x or True or y  # SIM222
