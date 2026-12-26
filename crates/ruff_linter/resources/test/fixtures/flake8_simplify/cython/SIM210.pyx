# SIM210: if-expr-with-true-false

# Python case - should trigger
def test1():
    a = 1
    result = True if a else False  # SIM210

# Python case - correct usage - should not trigger
def test2():
    a = 1
    result = bool(a)

# cdef function
cdef void cdef_func():
    cdef int a = 1
    result = True if a else False  # SIM210

# cpdef function
cpdef void cpdef_func():
    a = 1
    result = True if a else False  # SIM210

# cdef class with methods
cdef class IfExprChecker:
    def def_method(self):
        a = 1
        result = True if a else False  # SIM210
    
    cdef void cdef_method(self):
        cdef int a = 1
        result = True if a else False  # SIM210
    
    cpdef void cpdef_method(self):
        a = 1
        result = True if a else False  # SIM210
