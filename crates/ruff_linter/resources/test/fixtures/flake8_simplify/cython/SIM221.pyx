# SIM221: expr-or-not-expr

# Python case - should trigger
def test1():
    x = True
    result = x or not x  # SIM221

# Python case - correct usage - should not trigger
def test2():
    x = True
    result = True

# cdef function
cdef void cdef_func():
    cdef bint x = True
    result = x or not x  # SIM221

# cpdef function
cpdef void cpdef_func():
    x = True
    result = x or not x  # SIM221

# cdef class with methods
cdef class ExprChecker:
    def def_method(self):
        x = True
        result = x or not x  # SIM221
    
    cdef void cdef_method(self):
        cdef bint x = True
        result = x or not x  # SIM221
    
    cpdef void cpdef_method(self):
        x = True
        result = x or not x  # SIM221
